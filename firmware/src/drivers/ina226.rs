//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The INA226 on the ESC's supply, at 0x40 (doc/pinmap.md, "The INA226").
//!
//! Its registers are read raw and printed raw: the telemetry line carries them
//! as read, and the voltage and current are computed from them where they are
//! used (protocol.md, "Analysis"). The calibration register is never used, so
//! nothing here depends on it surviving.

use std::time::Duration;

use esp_idf_svc::sys::EspError;

use super::bus::Bus;

pub const ADDRESS: u8 = 0x40;

/// **A result every 67.712 ms**, in µs, at the board's configuration (below):
/// `sensor` gives its rate from it.
pub const RESULT_PERIOD_US: f32 = 67_712.0;

const CONFIGURATION: u8 = 0x00;
const SHUNT_VOLTAGE: u8 = 0x01;
const BUS_VOLTAGE: u8 = 0x02;
const MASK_ENABLE: u8 = 0x06;
const MANUFACTURER_ID: u8 = 0xFE;
const DIE_ID: u8 = 0xFF;

/// "TI" in ASCII, which every INA226 answers from its manufacturer register.
const TEXAS_INSTRUMENTS: u16 = 0x5449;

/// What every INA226 answers from its die id register.
const INA226_DIE: u16 = 0x2260;

/// The configuration register's reset bit.
const RESET: u16 = 0x8000;

/// 16 averages (AVG 010), bus and shunt conversions of 2.116 ms each (VBUSCT
/// and VSHCT 101), both continuously (MODE 111), over the register's fixed
/// 0x4000: a result every 16 × 2 × 2.116 ms = 67.7 ms (protocol.md, "Analysis").
const SETTING: u16 = 0x4000 | (0b010 << 9) | (0b101 << 6) | (0b101 << 3) | 0b111;

/// Mask/Enable's Conversion Ready Flag, set when a result is complete and
/// cleared by reading that register.
const CONVERSION_READY: u16 = 1 << 3;

/// What starting the INA226 found.
pub enum Start {
    Running,
    /// Something answered at 0x40 that is not an INA226: its manufacturer register.
    WrongPart(u16),
}

/// Reset it and set it running.
pub fn start(bus: &mut Bus) -> Result<Start, EspError> {
    bus.set_register16(ADDRESS, CONFIGURATION, RESET)?;
    std::thread::sleep(Duration::from_millis(2));
    let manufacturer = bus.register16(ADDRESS, MANUFACTURER_ID)?;
    if manufacturer != TEXAS_INSTRUMENTS {
        return Ok(Start::WrongPart(manufacturer));
    }
    bus.set_register16(ADDRESS, CONFIGURATION, SETTING)?;
    Ok(Start::Running)
}

/// Whether it still runs with the board's configuration: a power cut of its
/// own, or a general call, puts it back to its defaults.
pub fn configured(bus: &mut Bus) -> Result<bool, EspError> {
    Ok(bus.register16(ADDRESS, CONFIGURATION)? == SETTING)
}

/// Give it the board's configuration again, without a reset: the conversion
/// starts over and the next result comes 67.7 ms later.
pub fn configure(bus: &mut Bus) -> Result<(), EspError> {
    bus.set_register16(ADDRESS, CONFIGURATION, SETTING)
}

/// Whether a new result is ready. Reading clears the flag, so a `true` here
/// is answered once per result.
pub fn ready(bus: &mut Bus) -> Result<bool, EspError> {
    let mask_enable = bus.register16(ADDRESS, MASK_ENABLE)?;
    Ok(mask_enable & CONVERSION_READY != 0)
}

/// The result's two registers: the bus voltage's, then the shunt voltage's,
/// which is signed (two's complement), so the bits are taken as an `i16`.
pub fn result(bus: &mut Bus) -> Result<(u16, i16), EspError> {
    let shunt = bus.register16(ADDRESS, SHUNT_VOLTAGE)? as i16;
    let voltage = bus.register16(ADDRESS, BUS_VOLTAGE)?;
    Ok((voltage, shunt))
}

/// The self-test: what answers at 0x40 is an INA226, and it still runs with
/// the board's configuration (a general call, or a power cut of its own,
/// would have reset it). `None` when all is well.
pub fn probe(bus: &mut Bus) -> Option<String> {
    let manufacturer = match bus.register16(ADDRESS, MANUFACTURER_ID) {
        Ok(value) => value,
        Err(error) => return Some(format!("not answering at 0x40: {error}")),
    };
    if manufacturer != TEXAS_INSTRUMENTS {
        return Some(format!("0x40 answers manufacturer 0x{manufacturer:04X}, not an INA226's 0x5449"));
    }
    // The die id's low nibble is the silicon's revision (0x2260 and 0x2261
    // are both INA226s): the device is the top twelve bits.
    match bus.register16(ADDRESS, DIE_ID) {
        Ok(die) if die >> 4 == INA226_DIE >> 4 => {}
        Ok(other) => return Some(format!("die id 0x{other:04X}, not an INA226's 0x226x")),
        Err(error) => return Some(format!("die id unread: {error}")),
    }
    match bus.register16(ADDRESS, CONFIGURATION) {
        Ok(SETTING) => None,
        Ok(other) => Some(format!("configuration 0x{other:04X}, not the board's 0x{SETTING:04X}: it was reset")),
        Err(error) => Some(format!("configuration unread: {error}")),
    }
}
