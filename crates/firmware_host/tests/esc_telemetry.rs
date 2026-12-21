//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/esc_telemetry_packet.rs on the desktop**: the ESC's telemetry packet
//! built as AM32 builds it -- its kiss_telemetry.c, `makeTelemPackage`, each word high byte first,
//! and its `get_crc8` -- read back field by field; the CRC against its catalogued check value and
//! against AM32's own loop; the packet bring-up saw, rebuilt from AM32's arithmetic; and the
//! finding of a packet's start in what the UART hands over.

use firmware_host::esc_telemetry_packet::{
    decode, kiss_crc8, Assembler, Packet, Received, PACKET_LENGTH,
};

// --- AM32's side ---------------------------------------------------------------------------------

/// **AM32's CRC-8**, as its `get_crc8` calls `update_crc8(Buf[i], crc)` for each byte: the byte
/// XORed with the CRC so far, then eight shifts with 0x07. A second copy, written from AM32's
/// source, so that the board's is checked against it and not against itself.
fn am32_crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in bytes {
        let mut crc_u = byte ^ crc;
        for _ in 0..8 {
            crc_u = match crc_u & 0x80 != 0 {
                true => 0x07 ^ (crc_u << 1),
                false => crc_u << 1,
            };
        }
        crc = crc_u;
    }
    crc
}

/// **`makeTelemPackage`**, byte by byte: the temperature, signed; the voltage in 10 mV, the
/// current in 10 mA, the consumption in mAh and the speed in 100 eRPM, each high byte first; the
/// CRC of the nine.
fn am32_packet(
    temperature: i8,
    voltage: u16,
    current: u16,
    consumption: u16,
    e_rpm: u16,
) -> [u8; 10] {
    let mut packet = [0u8; 10];
    // `as u8` keeps the two's-complement bits, as AM32's `int8_t` field does.
    packet[0] = temperature as u8;
    packet[1] = (voltage >> 8) as u8;
    packet[2] = (voltage & 0xFF) as u8;
    packet[3] = (current >> 8) as u8;
    packet[4] = (current & 0xFF) as u8;
    packet[5] = (consumption >> 8) as u8;
    packet[6] = (consumption & 0xFF) as u8;
    packet[7] = (e_rpm >> 8) as u8;
    packet[8] = (e_rpm & 0xFF) as u8;
    packet[9] = am32_crc8(&packet[..9]);
    packet
}

// --- the CRC -------------------------------------------------------------------------------------

#[test]
fn the_crc_gives_the_catalogued_check_value() {
    // CRC-8/SMBUS, polynomial 0x07 from zero, no reflection, no final XOR: its check value, the CRC
    // of the ASCII digits 1 to 9, is 0xF4.
    assert_eq!(kiss_crc8(b"123456789"), 0xF4);
}

#[test]
fn the_crc_is_am32s() {
    // Every one- and two-byte string, then longer ones of a running pattern.
    for first in 0..=255u8 {
        assert_eq!(kiss_crc8(&[first]), am32_crc8(&[first]));
        for second in 0..=255u8 {
            assert_eq!(kiss_crc8(&[first, second]), am32_crc8(&[first, second]));
        }
    }
    let mut bytes = Vec::new();
    for index in 0..64u32 {
        bytes.push((index.wrapping_mul(97) ^ 0x5A) as u8);
        assert_eq!(kiss_crc8(&bytes), am32_crc8(&bytes));
    }
}

// --- the packet ----------------------------------------------------------------------------------

#[test]
fn a_packet_reads_back_field_by_field() {
    // Each word's high byte first: 9.13 V is 913 = 0x0391, read as 913, not 0x9103.
    let bytes = am32_packet(27, 913, 33, 120, 560);
    assert_eq!(&bytes[1..3], &[0x03, 0x91]);
    let expected = Packet {
        temperature_c: 27,
        voltage_centivolts: 913,
        current_centiamps: 33,
        consumption_mah: 120,
        electrical_rpm_hundreds: 560,
    };
    assert_eq!(decode(&bytes), Some(expected));
}

#[test]
fn every_byte_lands_in_its_field() {
    // Distinct bytes everywhere, so that a field read from the wrong place would show.
    let bytes = am32_packet(0x11, 0x2233, 0x4455, 0x6677, 0x8899);
    let packet = decode(&bytes).expect("the CRC is AM32's");
    assert_eq!(packet.temperature_c, 0x11);
    assert_eq!(packet.voltage_centivolts, 0x2233);
    assert_eq!(packet.current_centiamps, 0x4455);
    assert_eq!(packet.consumption_mah, 0x6677);
    assert_eq!(packet.electrical_rpm_hundreds, 0x8899);
}

#[test]
fn bring_ups_packet_is_what_am32_computes() {
    // The stand's ESC at 9.13 V and no load, as AM32 works its numbers out on a 12-bit converter
    // with its defaults, 20 mV per A, no current offset, a 1:11 divider (110): an input at 0 V for
    // its voltage, and the supply through 1:11, 0.83 V, count 1,033, for its current.
    let voltage_count: u32 = 0;
    let current_count: u32 = 1_033;
    // `battery_voltage = ((7 * battery_voltage) + ((ADC_raw_volts * 3300 / 4095 * VOLTAGE_DIVIDER)
    // / 100)) >> 3`, from 0, and `actual_current = ((smoothed_raw_current * 3300 / 41) -
    // (CURRENT_OFFSET * 100)) / MILLIVOLT_PER_AMP`.
    let battery_voltage = (voltage_count * 3300 / 4095 * 110 / 100) >> 3;
    let actual_current = (current_count * 3300 / 41) / 20;
    assert_eq!((battery_voltage, actual_current), (0, 4_157));
    let bytes = am32_packet(35, battery_voltage as u16, actual_current as u16, 0, 0);
    let packet = decode(&bytes).expect("the CRC is AM32's");
    // What the telemetry line printed, the steps times 10: the board read what the ESC sent.
    assert_eq!(packet.temperature_c, 35);
    assert_eq!(packet.voltage_centivolts as u32 * 10, 0);
    assert_eq!(packet.current_centiamps as u32 * 10, 41_570);
    // One count more or less moves the current 40 mA, the steps bring-up's values came in.
    assert_eq!(((current_count + 1) * 3300 / 41) / 20 * 10, 41_610);
    assert_eq!(((current_count - 1) * 3300 / 41) / 20 * 10, 41_530);
}

#[test]
fn a_damaged_packet_is_refused() {
    let good = am32_packet(30, 913, 33, 120, 560);
    for index in 0..PACKET_LENGTH {
        let mut bytes = good;
        bytes[index] ^= 0x01;
        assert_eq!(decode(&bytes), None, "byte {index} changed");
    }
}

// --- finding a packet's start --------------------------------------------------------------------

#[test]
fn a_packet_in_pieces_is_put_together() {
    let bytes = am32_packet(30, 913, 33, 120, 560);
    let mut assembler = Assembler::new();
    assert_eq!(assembler.missing(), PACKET_LENGTH);
    assert_eq!(assembler.take(&bytes[..3]), Received::Nothing);
    assert_eq!(assembler.missing(), 7);
    assert_eq!(
        assembler.take(&bytes[3..]),
        Received::Packet(decode(&bytes).unwrap())
    );
    // Taken off: the next packet starts from nothing.
    assert_eq!(assembler.missing(), PACKET_LENGTH);
}

#[test]
fn a_byte_ahead_of_a_packet_is_slid_off() {
    // A stray byte, then a packet: the first ten fail their CRC and slide by one, and the byte that
    // completes the packet is then all that is asked for.
    let packet = am32_packet(30, 913, 33, 120, 560);
    let mut stream = vec![0x55u8];
    stream.extend_from_slice(&packet);
    assert_eq!(
        decode(stream[..PACKET_LENGTH].try_into().unwrap()),
        None,
        "the stray byte must fail"
    );
    let mut assembler = Assembler::new();
    assert_eq!(
        assembler.take(&stream[..PACKET_LENGTH]),
        Received::BadChecksum
    );
    assert_eq!(assembler.missing(), 1);
    assert_eq!(
        assembler.take(&stream[PACKET_LENGTH..]),
        Received::Packet(decode(&packet).unwrap())
    );
}

#[test]
fn a_silence_ends_a_partial_packet() {
    // Four bytes of a packet cut short, a silence, then a whole one.
    let first = am32_packet(30, 913, 33, 120, 560);
    let second = am32_packet(31, 912, 40, 121, 561);
    let mut assembler = Assembler::new();
    assert_eq!(assembler.take(&first[..4]), Received::Nothing);
    assembler.clear();
    assert_eq!(assembler.missing(), PACKET_LENGTH);
    assert_eq!(
        assembler.take(&second),
        Received::Packet(decode(&second).unwrap())
    );
}

#[test]
fn packets_in_a_row_each_come_out() {
    let mut assembler = Assembler::new();
    for temperature in 20..30i8 {
        let bytes = am32_packet(temperature, 913, 33, 120, 560);
        assert_eq!(assembler.take(&bytes[..5]), Received::Nothing);
        match assembler.take(&bytes[5..]) {
            Received::Packet(packet) => assert_eq!(packet.temperature_c, temperature as u8),
            other => panic!("{other:?} for the packet at {temperature} °C"),
        }
    }
}
