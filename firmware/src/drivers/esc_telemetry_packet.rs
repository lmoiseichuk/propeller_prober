//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The ESC's telemetry packet as it arrives**: the part of the telemetry
//! pad's driver (esc_telemetry.rs) that needs no UART -- the bytes gathered
//! into a packet, its checksum, and its fields.
//!
//! ## The packet, as AM32 sends it
//!
//! AM32 sends one packet whenever a DShot frame sets its telemetry bit: ten
//! bytes in the KISS format, each word big-endian, high byte first, built in
//! its kiss_telemetry.c (`makeTelemPackage`, the layout `kiss_telem_pkt_t`):
//!
//! | bytes | holds |
//! |---|---|
//! | 0 | the temperature, °C, signed |
//! | 1-2 | the voltage, 10 mV steps |
//! | 3-4 | the current, 10 mA steps |
//! | 5-6 | the consumption, mAh |
//! | 7-8 | the electrical speed, 100 eRPM steps |
//! | 9 | CRC-8 of bytes 0-8 |
//!
//! The CRC is AM32's `get_crc8`: polynomial 0x07, starting from zero, most
//! significant bit first, no final XOR -- the catalogued CRC-8/SMBUS, whose
//! check value, the CRC of the nine ASCII bytes "123456789", is 0xF4. Not the
//! SHT45's and AHT20's CRC-8 (crc8.rs), which starts from 0xFF with 0x31.
//!
//! ## What the board takes from it
//!
//! **The temperature alone.** The voltage and current are two of the ESC's
//! analogue inputs, scaled as its firmware's build says, and the stand's ESC
//! sends numbers that are neither. At no load: a voltage of 0 with the supply
//! at 9.13 V, and as its current about 41,500 mA while the INA226 reads tens
//! of mA, in steps of 40 mA. Those steps are AM32's default arithmetic (20 mV
//! per A, no offset) on its 12-bit converter, and they put that input at
//! 0.83 V -- the 9.13 V supply through AM32's default 1:11 voltage divider,
//! to 0.3 %. Under load the voltage rises with the INA226's current, to
//! 310 mV at about 0.45 A, as a current sensor's output would, and the
//! current, noisily, to as much as 52,000 mA. So the ESC's build most likely
//! reads its divider as its current and its current sensor as its voltage.
//! The INA226 measures both, finer, so the board
//! keeps these two out of its records (protocol.md, "Telemetry and status
//! lines"), and `get esc_voltage_mv` and `get esc_current_ma` say what the
//! ESC sent. The consumption is that current's sum, and the speed is what the
//! DShot replies give finer.
//!
//! ## Finding a packet's start
//!
//! Packets come only when asked for, so the line is silent between them, and
//! a silence ends any partial packet ([`Assembler::clear`]); a packet whose
//! checksum fails is slid along by a byte until one passes, which finds the
//! next packet's start.
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this
//! file on the desktop and tests it there.

/// The packet's length in bytes.
pub const PACKET_LENGTH: usize = 10;

/// One packet's fields, in the units the ESC sends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packet {
    /// °C, as the byte comes: AM32 sends it signed (`int8_t`), so a value
    /// above 127 is a temperature below zero, which the stand's records,
    /// unsigned, do not hold; its MCU's die on a bench indoors is never there.
    pub temperature_c: u8,
    /// 10 mV steps.
    pub voltage_centivolts: u16,
    /// 10 mA steps.
    pub current_centiamps: u16,
    /// mAh. The consumption and the speed are in every packet, and unused:
    /// the module's comment says why. `allow(dead_code)` keeps the firmware's
    /// build, which reads neither, from warning of them.
    #[allow(dead_code)]
    pub consumption_mah: u16,
    /// 100 eRPM steps.
    #[allow(dead_code)]
    pub electrical_rpm_hundreds: u16,
}

/// What one look at the line found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Received {
    Packet(Packet),
    /// Ten bytes whose checksum failed: noise, or a packet's start missed.
    BadChecksum,
    /// Nothing complete yet.
    Nothing,
}

/// **The ten bytes as a packet**, `None` when the last is not the CRC of
/// the nine before it.
pub fn decode(bytes: &[u8; PACKET_LENGTH]) -> Option<Packet> {
    if kiss_crc8(&bytes[..PACKET_LENGTH - 1]) != bytes[PACKET_LENGTH - 1] {
        return None;
    }
    // `from_be_bytes`: the first byte the high one, as AM32 sends each word.
    let word = |index: usize| u16::from_be_bytes([bytes[index], bytes[index + 1]]);
    Some(Packet {
        temperature_c: bytes[0],
        voltage_centivolts: word(1),
        current_centiamps: word(3),
        consumption_mah: word(5),
        electrical_rpm_hundreds: word(7),
    })
}

/// **The KISS telemetry's CRC-8**, as AM32's `update_crc8` computes it: each
/// byte folded in at the top, then eight shifts, the polynomial 0x07 added
/// (XOR) whenever a set bit falls off the top, starting from zero.
pub fn kiss_crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = match crc & 0x80 != 0 {
                true => (crc << 1) ^ 0x07,
                false => crc << 1,
            };
        }
    }
    crc
}

/// **The bytes of the packet being received**, gathered across reads.
pub struct Assembler {
    pending: Vec<u8>,
}

impl Assembler {
    pub fn new() -> Assembler {
        Assembler { pending: Vec::with_capacity(2 * PACKET_LENGTH) }
    }

    /// **How many bytes would complete a packet**, at least one: the reader
    /// asks for exactly these, so that its read returns as soon as a packet's
    /// last byte is in, and the time it is taken at is the time the packet
    /// arrived, not the end of a timeout.
    pub fn missing(&self) -> usize {
        PACKET_LENGTH - self.pending.len().min(PACKET_LENGTH - 1)
    }

    /// A silence on the line: a partial packet ends here.
    pub fn clear(&mut self) {
        self.pending.clear();
    }

    /// **Take the bytes just read**, at most [`Assembler::missing`] of them,
    /// and look at the ten gathered: a packet, taken off; ten whose checksum
    /// fails, slid by one byte so that the next look tries the packet
    /// starting there; or not ten yet.
    pub fn take(&mut self, bytes: &[u8]) -> Received {
        self.pending.extend_from_slice(bytes);
        if self.pending.len() < PACKET_LENGTH {
            return Received::Nothing;
        }
        let mut candidate = [0u8; PACKET_LENGTH];
        candidate.copy_from_slice(&self.pending[..PACKET_LENGTH]);
        match decode(&candidate) {
            Some(packet) => {
                // `drain` removes the range and hands it back; `..` lets it go.
                self.pending.drain(..PACKET_LENGTH);
                Received::Packet(packet)
            }
            None => {
                self.pending.remove(0);
                Received::BadChecksum
            }
        }
    }
}
