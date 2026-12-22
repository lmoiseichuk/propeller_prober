//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/aht20_frame.rs and drivers/crc8.rs on the desktop**: the CRC-8 the
//! SHT45 and the AHT20 send, against two published vectors; the seven bytes of the AHT20's
//! measurement -- busy, a bad CRC, the 20-bit humidity and temperature taken apart at the byte
//! they share, and the datasheet's two conversions (Aosong's AHT20, version 1.1, 5.4 and 6); the
//! self-test's verdict on them; and how often the part may measure, an experiment's cadence.

use firmware_host::aht20_frame::{
    decode, humidity_percent, judge, temperature_c, Fetched, Frame, BUSY, CALIBRATED,
    LEAST_INTERVAL_US, MEASURE_US, PLAUSIBLE_C,
};
use firmware_host::crc8::crc8;

/// A status byte as an idle, calibrated AHT20 sends it: bit 3, the calibration, set, bit 7, busy,
/// clear (the other set bits are the part's own and not read).
const IDLE: u8 = 0x1C;

// --- the CRC-8 -----------------------------------------------------------------------------------

#[test]
fn the_crc_gives_the_catalogued_check_value() {
    // CRC-8/NRSC-5, polynomial 0x31 from 0xFF, no reflection, no final XOR: its check value, the
    // CRC of the ASCII digits 1 to 9, is 0xF7.
    assert_eq!(crc8(b"123456789"), 0xF7);
}

#[test]
fn the_crc_gives_sensirions_example() {
    // The example in Sensirion's datasheets: the CRC of 0xBEEF is 0x92.
    assert_eq!(crc8(&[0xBE, 0xEF]), 0x92);
}

#[test]
fn the_crc_of_nothing_is_its_start() {
    assert_eq!(crc8(&[]), 0xFF);
}

// --- how often it measures -------------------------------------------------------------------------

/// **A measurement takes 80 ms, and the next comes 2 s on at the soonest**: the datasheet's 5.4,
/// step 3, and its 2.4, "it is recommended to measure data every 2 seconds", so that the part
/// warms itself by under 0.1 °C. `sensor command=get` asks no sooner, and an experiment measures
/// it on every other read of the room's air, once a second.
#[test]
fn a_measurement_takes_80_ms_and_comes_every_2_s() {
    assert_eq!(MEASURE_US, 80_000);
    assert_eq!(LEAST_INTERVAL_US, 2_000_000);
}

/// **The part measures 4 % of the time**, under the 10 % its datasheet allows (2.4): once a second
/// would be 8 %, inside the bound but twice the advice.
#[test]
fn the_part_measures_under_a_tenth_of_the_time() {
    let share = MEASURE_US as f64 / LEAST_INTERVAL_US as f64;
    assert_eq!(share, 0.04);
    assert!(share <= 0.1, "{share}");
    assert_eq!(MEASURE_US as f64 / 1_000_000.0, 0.08);
}

// --- the frame -----------------------------------------------------------------------------------

#[test]
fn the_status_bits_are_the_datasheets() {
    assert_eq!(BUSY, 1 << 7);
    assert_eq!(CALIBRATED, 1 << 3);
}

#[test]
fn a_frame_takes_the_shared_byte_apart() {
    // Humidity 0x12345 and temperature 0x6789A: the fourth byte, 0x56, carries the humidity's last
    // four bits, 5, at its top and the temperature's first four, 6, at its bottom. The CRC, 0xE8,
    // worked out apart from the firmware's code, by a table.
    let bytes = [IDLE, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xE8];
    assert_eq!(
        decode(&bytes),
        Frame::Air {
            temperature_c: temperature_c(0x6789A),
            humidity_percent: humidity_percent(0x12345),
        }
    );
}

#[test]
fn a_frame_at_half_humidity_and_25_c() {
    // Humidity 0x80000, half of 2^20; temperature 0x60000, three eighths: 75 of the 200 degrees
    // above -50. The CRC, 0x4E, by the same table.
    let bytes = [IDLE, 0x80, 0x00, 0x06, 0x00, 0x00, 0x4E];
    assert_eq!(
        decode(&bytes),
        Frame::Air {
            temperature_c: 25.0,
            humidity_percent: 50.0,
        }
    );
}

#[test]
fn a_wrong_crc_is_a_bad_checksum_naming_both_bytes() {
    let mut bytes = [IDLE, 0x80, 0x00, 0x06, 0x00, 0x00, 0x4E];
    bytes[6] ^= 0x01;
    assert_eq!(
        decode(&bytes),
        Frame::BadChecksum {
            sent: 0x4F,
            computed: 0x4E
        }
    );
    // A data bit flipped in the transfer, the CRC as sent: the one worked out here differs.
    let mut bytes = [IDLE, 0x80, 0x00, 0x06, 0x00, 0x00, 0x4E];
    bytes[4] ^= 0x10;
    let computed = crc8(&bytes[0..6]);
    assert_ne!(computed, 0x4E);
    assert_eq!(
        decode(&bytes),
        Frame::BadChecksum {
            sent: 0x4E,
            computed
        }
    );
}

#[test]
fn a_busy_status_is_busy_whatever_follows() {
    // Still measuring: the bytes after the status are no measurement, so even a CRC that agrees
    // with them does not make one.
    let mut bytes = [IDLE | BUSY, 0x80, 0x00, 0x06, 0x00, 0x00, 0x00];
    bytes[6] = crc8(&bytes[0..6]);
    assert_eq!(decode(&bytes), Frame::Busy);
    assert_eq!(decode(&[IDLE | BUSY, 0, 0, 0, 0, 0, 0]), Frame::Busy);
}

// --- the conversions -----------------------------------------------------------------------------

#[test]
fn the_humidity_is_its_fraction_of_2_to_the_20() {
    assert_eq!(humidity_percent(0), 0.0);
    assert_eq!(humidity_percent(0x80000), 50.0);
    assert_eq!(humidity_percent(0x40000), 25.0);
    // The largest 20-bit value stays under 100 %.
    let top = humidity_percent(0xFFFFF);
    assert!(top < 100.0 && top > 99.999, "{top}");
}

#[test]
fn the_temperature_spans_minus_50_to_150_c() {
    assert_eq!(temperature_c(0), -50.0);
    assert_eq!(temperature_c(0x40000), 0.0);
    assert_eq!(temperature_c(0x60000), 25.0);
    assert_eq!(temperature_c(0x80000), 50.0);
    let top = temperature_c(0xFFFFF);
    assert!(top < 150.0 && top > 149.999, "{top}");
}

// --- the self-test's verdict ---------------------------------------------------------------------

/// The seven bytes of a calibrated, idle part's measurement: humidity 50 %, the temperature's
/// 20 bits as given, and their CRC.
fn measurement(temperature_raw: u32) -> [u8; 7] {
    let mut bytes = [
        IDLE,
        0x80,
        0x00,
        (temperature_raw >> 16) as u8 & 0x0F,
        (temperature_raw >> 8) as u8,
        temperature_raw as u8,
        0,
    ];
    bytes[6] = crc8(&bytes[0..6]);
    bytes
}

/// The raw value of a temperature in °C, the datasheet's conversion turned round.
fn raw_of(celsius: f32) -> u32 {
    ((celsius + 50.0) / 200.0 * 1_048_576.0).round() as u32
}

#[test]
fn a_room_temperature_passes() {
    assert_eq!(judge(&measurement(0x60000)), Fetched::Done(None));
}

#[test]
fn the_plausible_bounds_pass_and_beyond_them_fails() {
    assert_eq!(*PLAUSIBLE_C.start(), -10.0);
    assert_eq!(*PLAUSIBLE_C.end(), 60.0);
    // Neither bound is a whole raw value -- -10 and 60 °C fall at 0x33333.33 and 0x8CCCC.CC -- so
    // the raw values one step inside each are taken.
    let inside_low = raw_of(-10.0) + 1;
    let inside_high = raw_of(60.0) - 1;
    assert_eq!(judge(&measurement(inside_low)), Fetched::Done(None));
    assert_eq!(judge(&measurement(inside_high)), Fetched::Done(None));
    // A degree beyond each, said with the bounds.
    assert_eq!(
        judge(&measurement(raw_of(-11.0))),
        Fetched::Done(Some("temperature -11.0 C, outside -10 to 60 C".to_string()))
    );
    assert_eq!(
        judge(&measurement(raw_of(61.0))),
        Fetched::Done(Some("temperature 61.0 C, outside -10 to 60 C".to_string()))
    );
}

#[test]
fn a_busy_part_is_still_measuring() {
    let mut bytes = measurement(0x60000);
    bytes[0] |= BUSY;
    assert_eq!(judge(&bytes), Fetched::Measuring);
}

#[test]
fn a_failed_checksum_names_the_byte_sent_and_the_one_computed() {
    // A part whose last byte is no CRC, always 0xFF: the text says so, so that a constant byte,
    // the part's, shows apart from changing ones, the bus's.
    let mut bytes = measurement(0x60000);
    let computed = bytes[6];
    bytes[6] = 0xFF;
    assert_ne!(computed, 0xFF);
    assert_eq!(
        judge(&bytes),
        Fetched::Done(Some(format!(
            "measurement fails its checksum: sent 0xFF, computed 0x{computed:02X}"
        )))
    );
}
