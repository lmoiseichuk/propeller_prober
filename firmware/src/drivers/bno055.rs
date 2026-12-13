//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The SEN0253's BNO055, at 0x28, which the stand does not use: it is put to
//! suspend at boot, so that it neither draws its current nor warms the BMP280
//! beside it (protocol.md, "Analysis", the room's air row).

use esp_idf_svc::sys::EspError;

use super::bus::Bus;

pub const ADDRESS: u8 = 0x28;

const CHIP_ID: u8 = 0x00;
const PAGE_ID: u8 = 0x07;
const POWER_MODE: u8 = 0x3E;

/// What a BNO055 answers from its chip id register.
const BNO055_CHIP: u8 = 0xA0;
/// POWER_MODE's suspend: the sensors and its MCU asleep, its registers still
/// answering.
const SUSPEND: u8 = 0x02;

/// Its start-up from power-on, 650 ms in its datasheet, before it answers.
pub const START_UP_US: i64 = 650_000;

/// Put it to suspend. `Ok(false)` when something else answers at 0x28.
///
/// The write to POWER_MODE may be stretched by up to 20 ms, which the bus's
/// controller allows ([`super::bus`]).
pub fn suspend(bus: &mut Bus) -> Result<bool, EspError> {
    let chip = bus.register8(ADDRESS, CHIP_ID)?;
    if chip != BNO055_CHIP {
        return Ok(false);
    }
    bus.set_register8(ADDRESS, PAGE_ID, 0)?;
    bus.set_register8(ADDRESS, POWER_MODE, SUSPEND)?;
    Ok(true)
}

/// The self-test: a BNO055 answers at 0x28 and, once `asleep_due` (the board
/// has put it to sleep after its start-up), is still in suspend. `None` when
/// all is well.
pub fn probe(bus: &mut Bus, asleep_due: bool) -> Option<String> {
    match bus.register8(ADDRESS, CHIP_ID) {
        Ok(BNO055_CHIP) => {}
        Ok(other) => return Some(format!("chip id 0x{other:02X}, not a BNO055's 0xA0")),
        Err(error) => return Some(format!("not answering at 0x28: {error}")),
    }
    if !asleep_due {
        return None;
    }
    match bus.register8(ADDRESS, POWER_MODE) {
        Ok(SUSPEND) => None,
        Ok(other) => Some(format!("power mode 0x{other:02X}: awake, not in suspend")),
        Err(error) => Some(format!("power mode unread: {error}")),
    }
}
