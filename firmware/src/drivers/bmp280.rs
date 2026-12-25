//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The BMP280 of the AHT20 and BMP280 module, under the display's stand: the
//! room's pressure (doc/pinmap.md, "The AHT20, the BMP280 and the SHT45").
//! Its own temperature, its die's among the electronics, serves its
//! compensation and is shown by `sensor` beside the others; the room's
//! temperature is the SHT45's.
//!
//! **It answers at 0x76 or 0x77**, as the module's strap on its SDO pin
//! sets: to ground 0x76, to its supply 0x77 (the BMP280 datasheet, 5.2). The
//! board looks at both, in that order, takes the first whose chip id is a
//! BMP280's, and keeps that address for every later transfer; `scan` shows
//! which it is, and each problem the board names says it. That choice is
//! bmp280_search.rs's, which the desktop tests.

use std::time::Duration;

use esp_idf_svc::sys::EspError;

use super::bmp280_search::{self, Search, CHIP as BMP280_CHIP};
use super::bus::Bus;

const CALIBRATION: u8 = 0x88;
const CHIP_ID: u8 = 0xD0;
const RESET: u8 = 0xE0;
const CONTROL_MEASUREMENT: u8 = 0xF4;
const CONFIG: u8 = 0xF5;
const DATA: u8 = 0xF7;

/// The word that resets it, written to RESET.
const RESET_WORD: u8 = 0xB6;

/// Normal mode (11), the pressure oversampled 16 times (101) and the
/// temperature twice (010): the datasheet's "ultra high resolution" setting.
const MEASUREMENT: u8 = (0b010 << 5) | (0b101 << 2) | 0b11;

/// A measurement every 500 ms (t_sb 100) through its IIR filter at 4 (010);
/// the board reads it once a second, the latest each time.
const CONFIGURATION: u8 = (0b100 << 5) | (0b010 << 2);

/// The data registers' content before the first measurement, or for a
/// measurement it skipped.
const SKIPPED: i32 = 0x80000;

/// A BMP280 that answered, with its address and its factory calibration.
pub struct Bmp280 {
    address: u8,
    t1: f64,
    t2: f64,
    t3: f64,
    p: [f64; 9],
}

/// **One measurement**: the pressure, and the BMP280's own temperature, which
/// its compensation works out first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub pressure_pa: f32,
    pub temperature_c: f32,
}

/// What starting it found.
pub enum Start {
    Running(Bmp280),
    /// Something answered at one of [`bmp280_search::ADDRESSES`] that is not
    /// a BMP280, and no BMP280 at the other: the address and its chip id.
    WrongPart { address: u8, chip: u8 },
}

impl Bmp280 {
    /// Find it, at 0x76 or 0x77, then reset and calibrate it, and set it
    /// measuring. An error when neither address answers: the last one's.
    pub fn start(bus: &mut Bus) -> Result<Start, EspError> {
        // The closure reads one address's chip id; it borrows `bus` until
        // the search returns, and the start goes on with it after.
        let address = match bmp280_search::search(|address| bus.register8(address, CHIP_ID)) {
            Search::Found(address) => address,
            Search::WrongPart { address, chip } => return Ok(Start::WrongPart { address, chip }),
            Search::Silent(error) => return Err(error),
        };
        bus.set_register8(address, RESET, RESET_WORD)?;
        // Its start-up after a reset is 2 ms.
        std::thread::sleep(Duration::from_millis(5));

        // The calibration: 24 bytes, little-endian words, T1 and P1 unsigned.
        let mut bytes = [0u8; 24];
        bus.write_read(address, &[CALIBRATION], &mut bytes)?;
        let unsigned = |index: usize| u16::from_le_bytes([bytes[index], bytes[index + 1]]) as f64;
        let signed = |index: usize| i16::from_le_bytes([bytes[index], bytes[index + 1]]) as f64;
        let device = Bmp280 {
            address,
            t1: unsigned(0),
            t2: signed(2),
            t3: signed(4),
            p: [
                unsigned(6),
                signed(8),
                signed(10),
                signed(12),
                signed(14),
                signed(16),
                signed(18),
                signed(20),
                signed(22),
            ],
        };

        // CONFIG first, while it still sleeps after the reset: the datasheet
        // says a write to it in normal mode may be ignored.
        bus.set_register8(address, CONFIG, CONFIGURATION)?;
        bus.set_register8(address, CONTROL_MEASUREMENT, MEASUREMENT)?;
        Ok(Start::Running(device))
    }

    /// The address it answered at, 0x76 or 0x77.
    pub fn address(&self) -> u8 {
        self.address
    }

    /// The latest measurement, or `None` while it has none yet.
    pub fn read(&self, bus: &mut Bus) -> Result<Option<Measured>, EspError> {
        let mut data = [0u8; 6];
        bus.write_read(self.address, &[DATA], &mut data)?;
        // Each value is 20 bits: a most significant byte, a byte, and four
        // bits at the top of the third.
        let pressure_raw = ((data[0] as i32) << 12) | ((data[1] as i32) << 4) | ((data[2] as i32) >> 4);
        let temperature_raw = ((data[3] as i32) << 12) | ((data[4] as i32) << 4) | ((data[5] as i32) >> 4);
        if pressure_raw == SKIPPED || temperature_raw == SKIPPED {
            return Ok(None);
        }
        Ok(self.compensate(pressure_raw as f64, temperature_raw as f64))
    }

    /// The self-test: what answers at its address is a BMP280, it still
    /// measures as set, and its pressure is one a room can have. The problem,
    /// `None` when all is well, each naming the address; and the measurement
    /// it read, when it read one.
    pub fn probe(&self, bus: &mut Bus) -> (Option<String>, Option<Measured>) {
        let address = self.address;
        match bus.register8(address, CHIP_ID) {
            Ok(BMP280_CHIP) => {}
            Ok(other) => return (Some(format!("chip id 0x{other:02X} at 0x{address:02X}, not a BMP280's 0x58")), None),
            Err(error) => return (Some(format!("not answering at 0x{address:02X}: {error}")), None),
        }
        match bus.register8(address, CONTROL_MEASUREMENT) {
            Ok(MEASUREMENT) => {}
            Ok(other) => {
                return (
                    Some(format!("control 0x{other:02X} at 0x{address:02X}, not the board's 0x{MEASUREMENT:02X}: it was reset")),
                    None,
                )
            }
            Err(error) => return (Some(format!("control unread at 0x{address:02X}: {error}")), None),
        }
        match self.read(bus) {
            Ok(Some(measured)) if (30_000.0..=110_000.0).contains(&measured.pressure_pa) => (None, Some(measured)),
            Ok(Some(measured)) => (
                Some(format!("pressure {:.0} Pa at 0x{address:02X}, outside 30-110 kPa", measured.pressure_pa)),
                Some(measured),
            ),
            Ok(None) => (Some(format!("no measurement yet at 0x{address:02X}")), None),
            Err(error) => (Some(format!("data unread at 0x{address:02X}: {error}")), None),
        }
    }

    /// The datasheet's compensation in floating point (its section 8.1), the
    /// temperature first, as the pressure's needs its `t_fine`: the
    /// temperature is `t_fine` ÷ 5120 °C.
    fn compensate(&self, pressure_raw: f64, temperature_raw: f64) -> Option<Measured> {
        let first = (temperature_raw / 16384.0 - self.t1 / 1024.0) * self.t2;
        let second = (temperature_raw / 131072.0 - self.t1 / 8192.0).powi(2) * self.t3;
        let t_fine = first + second;
        let temperature_c = (t_fine / 5120.0) as f32;

        let p = &self.p;
        let mut var1 = t_fine / 2.0 - 64000.0;
        let mut var2 = var1 * var1 * p[5] / 32768.0;
        var2 += var1 * p[4] * 2.0;
        var2 = var2 / 4.0 + p[3] * 65536.0;
        var1 = (p[2] * var1 * var1 / 524288.0 + p[1] * var1) / 524288.0;
        var1 = (1.0 + var1 / 32768.0) * p[0];
        // A zero here would divide by zero: the datasheet returns nothing.
        if var1 == 0.0 {
            return None;
        }
        let mut pressure = 1048576.0 - pressure_raw;
        pressure = (pressure - var2 / 4096.0) * 6250.0 / var1;
        var1 = p[8] * pressure * pressure / 2147483648.0;
        var2 = pressure * p[7] / 32768.0;
        pressure += (var1 + var2 + p[6]) / 16.0;
        Some(Measured { pressure_pa: pressure as f32, temperature_c })
    }
}
