//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The AHT20's measurement as it arrives**: the part of its driver
//! (aht20.rs) that needs no bus -- the status byte's two bits the board
//! reads, the seven bytes a measurement is read as, checked and converted
//! (Aosong's AHT20 datasheet, version 1.1, 5.4 and 6), and what its
//! self-test makes of them.
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this
//! file on the desktop and tests it there.

use std::ops::RangeInclusive;

use super::crc8::crc8;

/// The status byte's bit 7: a measurement is still running.
pub const BUSY: u8 = 0x80;

/// The status byte's bit 3, its calibration enable: the part has its factory
/// calibration loaded.
pub const CALIBRATED: u8 = 0x08;

/// Each value is 20 bits, a fraction of 2^20.
const FULL_SCALE: f32 = 1_048_576.0;

/// What the seven bytes read after a measurement say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frame {
    /// The temperature in °C and the relative humidity in %.
    Air { temperature_c: f32, humidity_percent: f32 },
    /// The status still says busy: the measurement is not done, and the
    /// bytes after the status are not one yet. Read again later.
    Busy,
    /// The last byte is not the CRC of the six before it: the byte the part
    /// sent and the CRC worked out here. Changing from one read to the next,
    /// a disturbed transfer; the same every time, a part whose last byte is
    /// no CRC.
    BadChecksum { sent: u8, computed: u8 },
}

/// **The seven bytes read after a measurement**: the status; 20 bits of
/// humidity and 20 of temperature, most significant first, sharing the
/// fourth byte -- the humidity's last four bits at its top, the
/// temperature's first four at its bottom; and the CRC of the six before it.
pub fn decode(bytes: &[u8; 7]) -> Frame {
    // Busy first: while the part measures, what follows the status is no
    // measurement, so its CRC says nothing.
    if bytes[0] & BUSY != 0 {
        return Frame::Busy;
    }
    let computed = crc8(&bytes[0..6]);
    if computed != bytes[6] {
        return Frame::BadChecksum { sent: bytes[6], computed };
    }
    // `as u32` widens each byte without loss; the shifts then place it.
    let humidity_raw = ((bytes[1] as u32) << 12) | ((bytes[2] as u32) << 4) | ((bytes[3] as u32) >> 4);
    let temperature_raw = (((bytes[3] & 0x0F) as u32) << 16) | ((bytes[4] as u32) << 8) | (bytes[5] as u32);
    Frame::Air {
        temperature_c: temperature_c(temperature_raw),
        humidity_percent: humidity_percent(humidity_raw),
    }
}

/// The datasheet's humidity (6.1): RH = S_RH ÷ 2^20 × 100 %. A 20-bit value
/// is exact in an `f32`, whose mantissa holds 24 bits.
pub fn humidity_percent(raw: u32) -> f32 {
    raw as f32 / FULL_SCALE * 100.0
}

/// The datasheet's temperature (6.2): T = S_T ÷ 2^20 × 200 − 50 °C.
pub fn temperature_c(raw: u32) -> f32 {
    raw as f32 / FULL_SCALE * 200.0 - 50.0
}

/// The temperatures the self-test takes for a bench indoors, in °C: the
/// room's, and the electronics' warmth under the display's stand.
pub const PLAUSIBLE_C: RangeInclusive<f32> = -10.0..=60.0;

/// What the self-test's second half found.
#[derive(Debug, PartialEq)]
pub enum Fetched {
    /// The measurement read: `None` when it is one a bench indoors can
    /// have, else what is wrong.
    Done(Option<String>),
    /// The part still measures: look again.
    Measuring,
}

/// **The self-test's verdict on the seven bytes read**: still measuring; or
/// done, well, or with what is wrong -- a failed CRC, with both bytes, or a
/// temperature outside [`PLAUSIBLE_C`]. Line texts are ASCII, so "C", not
/// "°C".
pub fn judge(bytes: &[u8; 7]) -> Fetched {
    match decode(bytes) {
        Frame::Busy => Fetched::Measuring,
        Frame::BadChecksum { sent, computed } => Fetched::Done(Some(format!(
            "measurement fails its checksum: sent 0x{sent:02X}, computed 0x{computed:02X}"
        ))),
        Frame::Air { temperature_c, .. } if PLAUSIBLE_C.contains(&temperature_c) => Fetched::Done(None),
        Frame::Air { temperature_c, .. } => Fetched::Done(Some(format!(
            "temperature {temperature_c:.1} C, outside {} to {} C",
            PLAUSIBLE_C.start(),
            PLAUSIBLE_C.end()
        ))),
    }
}
