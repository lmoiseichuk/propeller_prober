//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The AHT20 of the AHT20 and BMP280 module, at 0x38, under the display's
//! stand among the electronics (doc/pinmap.md, "The AHT20, the BMP280 and the
//! SHT45"). **The board never reads it for the room**: where it sits it reads
//! the electronics' warm air, and the room's temperature and humidity are the
//! SHT45's alone (protocol.md, "Analysis", the room's air row). It is reset at
//! boot and measured for its self-test, when `sensor command=get` asks for it,
//! and every 2 s while an experiment runs, windows included, for points.csv's
//! own columns, so that its temperature shows beside the SHT45's and the
//! BMP280's ([`LEAST_INTERVAL_US`], sensors.rs).
//!
//! What its datasheet asks (Aosong's AHT20, version 1.1, 5.4 and 5.5):
//!
//! - **the status** is one byte read from the part: the "0x71" the datasheet
//!   sends for it is the part's address, 0x38, with the read bit. Bit 3 set
//!   says its calibration is loaded; without it the board sends the
//!   initialisation, 0xBE 0x08 0x00, and waits 10 ms.
//! - **a measurement** starts with 0xAC 0x33 0x00 and takes 80 ms, bit 7 of
//!   the status set until it is done; then seven bytes are read, the status,
//!   the humidity and the temperature and their CRC (aht20_frame.rs).
//! - **the soft reset**, 0xBA, restarts it as at power-on, within 20 ms: its
//!   own command, as every part on the bus is reset by its own and never by
//!   a general call (doc/pinmap.md).
//!
//! A measurement, the self-test's, a read's or a run's, comes in two halves,
//! [`start`] -- [`begin`] for a run's -- and, [`MEASURE_US`] later, [`fetch`],
//! so that the bus's owner goes on with the INA226 while the part measures,
//! rather than wait 80 ms for it. **A run's never waits on the bus's thread**:
//! a part without its calibration gets its initialisation alone, and its
//! measurement at the next turn, rather than the 10 ms sleep [`start`] gives
//! it, which would hold the INA226's next look back as long.

use std::time::Duration;

use esp_idf_svc::sys::EspError;

use super::aht20_frame;
use super::bus::Bus;

// The self-test's verdict, the measurement's time and the least interval
// between two are the frame's file's, where the desktop tests them; `pub use`
// makes them this module's names too, `aht20::Fetched`, `aht20::MEASURE_US`.
pub use super::aht20_frame::{Fetched, LEAST_INTERVAL_US, MEASURE_US};

pub const ADDRESS: u8 = 0x38;

const SOFT_RESET: u8 = 0xBA;
const INITIALISE: [u8; 3] = [0xBE, 0x08, 0x00];
const MEASURE: [u8; 3] = [0xAC, 0x33, 0x00];

/// A measurement still running this long after its start is a problem, in
/// µs: two and a half times its duration.
pub const MEASURE_LIMIT_US: i64 = 200_000;

/// Reset it by its own command, as at power-on: ready again within 20 ms.
///
/// Called at boot, which the board reaches long after the 40 ms the part
/// needs from power-on before its first command (5.4).
pub fn reset(bus: &mut Bus) -> Result<(), EspError> {
    bus.write(ADDRESS, &[SOFT_RESET])?;
    std::thread::sleep(Duration::from_millis(20));
    Ok(())
}

/// Its status byte.
fn status(bus: &mut Bus) -> Result<u8, EspError> {
    let mut byte = [0u8; 1];
    bus.read(ADDRESS, &mut byte)?;
    Ok(byte[0])
}

/// **What a measurement's first half did**, without waiting ([`begin`]).
pub enum Begun {
    /// The measurement runs, this one or one the part was already busy with:
    /// [`fetch`] it [`MEASURE_US`] later.
    Measuring,
    /// The part had no calibration loaded: its initialisation is sent, which
    /// it takes 10 ms over, and no measurement started.
    Initialising,
    /// What is wrong.
    Problem(String),
}

/// **A measurement's first half, never waiting**, a run's: the part answers
/// and has its calibration loaded, and a measurement is started; a part
/// without its calibration is sent the initialisation alone, and measured at
/// the next turn. Two or three short transfers, no sleep.
///
/// **A part still measuring is let finish**: a measurement begun before and
/// left unread -- a `get` whose window began between its two halves
/// (sensors.rs) -- has its result read as this one's, [`MEASURE_US`] on,
/// rather than a command sent to a busy part, which its datasheet does not
/// define. That result is under 80 ms old, and the part measures once, not
/// twice.
pub fn begin(bus: &mut Bus) -> Begun {
    let first = match status(bus) {
        Ok(byte) => byte,
        Err(error) => return Begun::Problem(format!("not answering at 0x38: {error}")),
    };
    if first & aht20_frame::BUSY != 0 {
        return Begun::Measuring;
    }
    if first & aht20_frame::CALIBRATED == 0 {
        return match bus.write(ADDRESS, &INITIALISE) {
            Ok(()) => Begun::Initialising,
            Err(error) => Begun::Problem(format!("status 0x{first:02X} without its calibration, and the initialisation refused: {error}")),
        };
    }
    match bus.write(ADDRESS, &MEASURE) {
        Ok(()) => Begun::Measuring,
        Err(error) => Begun::Problem(format!("measurement not started: {error}")),
    }
}

/// **A measurement's first half**, the self-test's or a read's: [`begin`]'s,
/// and for a part without its calibration, the datasheet's 10 ms after its
/// initialisation (5.4, step 1), its status read again and the measurement
/// started then. `None` when the measurement runs: [`fetch`] it
/// [`MEASURE_US`] later. Else what is wrong.
pub fn start(bus: &mut Bus) -> Option<String> {
    match begin(bus) {
        Begun::Measuring => return None,
        Begun::Problem(problem) => return Some(problem),
        Begun::Initialising => {}
    }
    std::thread::sleep(Duration::from_millis(10));
    match status(bus) {
        Ok(again) if again & aht20_frame::CALIBRATED != 0 => {}
        Ok(again) => return Some(format!("status 0x{again:02X}: no calibration, even after its initialisation")),
        Err(error) => return Some(format!("status unread after its initialisation: {error}")),
    }
    match bus.write(ADDRESS, &MEASURE) {
        Ok(()) => None,
        Err(error) => Some(format!("measurement not started: {error}")),
    }
}

/// **The measurement's second half**: its seven bytes read, for the self-test
/// to judge ([`aht20_frame::judge`]: its CRC checked, and its temperature one a
/// bench indoors can have, the electronics' warmth included) and for a read to
/// decode ([`aht20_frame::decode`]). `Err` holds the problem's words.
pub fn fetch(bus: &mut Bus) -> Result<[u8; 7], String> {
    let mut bytes = [0u8; 7];
    match bus.read(ADDRESS, &mut bytes) {
        Ok(()) => Ok(bytes),
        Err(error) => Err(format!("measurement unread: {error}")),
    }
}
