//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The SHT45 in its slot beside the electronics, at 0x44: the room's
//! temperature and humidity (doc/pinmap.md, "The AHT20, the BMP280 and the
//! SHT45").

use std::time::Duration;

use esp_idf_svc::sys::EspError;

use super::bus::Bus;
use super::crc8::crc8;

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
/// measurement does. The problem, `None` when all is well, and the
/// measurement, its temperature in °C and its relative humidity in %, when it
/// read one: the SHT45's own, before any offset.
pub fn probe(bus: &mut Bus) -> (Option<String>, Option<(f32, f32)>) {
    if let Err(error) = bus.write(ADDRESS, &[READ_SERIAL]) {
        return (Some(format!("not answering at 0x44: {error}")), None);
    }
    std::thread::sleep(Duration::from_millis(2));
    let mut serial = [0u8; 6];
    if let Err(error) = bus.read(ADDRESS, &mut serial) {
        return (Some(format!("serial number unread: {error}")), None);
    }
    if crc8(&serial[0..2]) != serial[2] || crc8(&serial[3..5]) != serial[5] {
        return (Some("serial number fails its checksum".to_string()), None);
    }
    if let Err(error) = start(bus) {
        return (Some(format!("measurement not started: {error}")), None);
    }
    std::thread::sleep(MEASURE_TIME);
    match fetch(bus) {
        Ok(Fetched::Air { temperature_c, humidity_percent }) => (None, Some((temperature_c, humidity_percent))),
        Ok(Fetched::BadChecksum) => (Some("measurement fails its checksum".to_string()), None),
        Err(error) => (Some(format!("measurement unread: {error}")), None),
    }
}
