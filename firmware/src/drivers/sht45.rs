//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The SHT45 in its slot beside the electronics, at 0x44: the room's
//! temperature and humidity (doc/pinmap.md, "The SEN0253 and the SHT45").

use std::time::Duration;

use esp_idf_svc::sys::EspError;

use super::bus::Bus;

pub const ADDRESS: u8 = 0x44;

/// Measure temperature and humidity with high repeatability.
const MEASURE_HIGH_PRECISION: u8 = 0xFD;
const SOFT_RESET: u8 = 0x94;
const READ_SERIAL: u8 = 0x89;

/// The high-repeatability measurement's longest duration, 8.2 ms in the
/// SHT4x datasheet, with a margin: the result is fetched this long after the
/// measurement is started.
pub const MEASURE_TIME: Duration = Duration::from_millis(10);

/// Reset it, as at power-on: it is ready again within 1 ms.
pub fn reset(bus: &mut Bus) -> Result<(), EspError> {
    bus.write(ADDRESS, &[SOFT_RESET])?;
    std::thread::sleep(Duration::from_millis(2));
    Ok(())
}

/// Start a measurement; [`fetch`] it [`MEASURE_TIME`] later.
pub fn start(bus: &mut Bus) -> Result<(), EspError> {
    bus.write(ADDRESS, &[MEASURE_HIGH_PRECISION])
}

/// What a fetch read.
pub enum Fetched {
    /// The temperature in °C and the relative humidity in %.
    Air { temperature_c: f32, humidity_percent: f32 },
    /// A word failed its checksum: a disturbed transfer.
    BadChecksum,
}

/// Read the measurement started last: six bytes, the temperature's word and
/// its CRC, then the humidity's.
pub fn fetch(bus: &mut Bus) -> Result<Fetched, EspError> {
    let mut data = [0u8; 6];
    bus.read(ADDRESS, &mut data)?;
    if crc8(&data[0..2]) != data[2] || crc8(&data[3..5]) != data[5] {
        return Ok(Fetched::BadChecksum);
    }
    let temperature_raw = u16::from_be_bytes([data[0], data[1]]) as f32;
    let humidity_raw = u16::from_be_bytes([data[3], data[4]]) as f32;
    // The datasheet's conversions; the humidity's can stray outside 0-100 %
    // by its own definition and is clamped, as Sensirion advises.
    let temperature_c = -45.0 + 175.0 * temperature_raw / 65535.0;
    let humidity_percent = (-6.0 + 125.0 * humidity_raw / 65535.0).clamp(0.0, 100.0);
    Ok(Fetched::Air { temperature_c, humidity_percent })
}

/// The self-test: its serial number reads with good checksums, then a
/// measurement does. `None` when all is well.
pub fn probe(bus: &mut Bus) -> Option<String> {
    if let Err(error) = bus.write(ADDRESS, &[READ_SERIAL]) {
        return Some(format!("not answering at 0x44: {error}"));
    }
    std::thread::sleep(Duration::from_millis(2));
    let mut serial = [0u8; 6];
    if let Err(error) = bus.read(ADDRESS, &mut serial) {
        return Some(format!("serial number unread: {error}"));
    }
    if crc8(&serial[0..2]) != serial[2] || crc8(&serial[3..5]) != serial[5] {
        return Some("serial number fails its checksum".to_string());
    }
    if let Err(error) = start(bus) {
        return Some(format!("measurement not started: {error}"));
    }
    std::thread::sleep(MEASURE_TIME);
    match fetch(bus) {
        Ok(Fetched::Air { .. }) => None,
        Ok(Fetched::BadChecksum) => Some("measurement fails its checksum".to_string()),
        Err(error) => Some(format!("measurement unread: {error}")),
    }
}

/// Sensirion's CRC-8: polynomial 0x31, starting from 0xFF.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = match crc & 0x80 != 0 {
                true => (crc << 1) ^ 0x31,
                false => crc << 1,
            };
        }
    }
    crc
}
