//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The tower's I2C bus: the P4's controller 1 on GPIO22 (SDA) and GPIO23
//! (SCL) in fast mode, at 384 kHz ([`WIRING`] says why not 400), with the
//! SDP810 at 0x25 and the QMI8658C at 0x6B or 0x6A (doc/pinmap.md, "The
//! SDP810" and "The QMI8658C"). The 2.2 kΩ at TOWER_I2C_SOCKET pull the
//! lines up.
//!
//! The bus itself is [`super::bus`]'s, the same [`Bus`] as the internal
//! bus's, on this file's [`WIRING`]: made the same way, clocked free the same
//! way at its start, failing with the same errors. [`TowerBus`] is only its
//! name here, so that a driver's signature says which bus it speaks on.
//!
//! ## Why the master driver: the time between transfers
//!
//! The vibration sensor is polled thousands of times a second, and every
//! microsecond between two transfers comes out of the margin that keeps each
//! sample read once and whole (protocol.md, "Analysis", the vibration row).
//! ESP-IDF's master driver writes a short transfer into the controller's
//! eight command registers at once and takes one interrupt at its end, with
//! no allocation. The legacy driver, which esp-idf-hal 0.47's `I2cDriver`
//! wraps, allocated each command on the heap and fed the controller a
//! segment at a time, with an interrupt and SCL held low between segments.
//! That is why both buses are on the master driver ([`super::bus`], "The
//! master driver, not the legacy one").
//!
//! ## Made on the tower's thread
//!
//! The bus is made on the tower's own thread, pinned to its core, core 1
//! ([`crate::tower`]), for the reason [`super::bus`] gives in "Made on its
//! owner's thread, pinned to its core".

use super::bus::{Bus, Wiring};

/// The bus's pins, by number (pinmap.md, "The P4's pins").
pub const SDA_GPIO: i32 = 22;
pub const SCL_GPIO: i32 = 23;

/// **The tower's bus**: controller 1, in fast mode (pinmap.md, "The
/// QMI8658C"). A `static`, as [`super::bus::INTERNAL`] is.
pub static WIRING: Wiring = Wiring {
    port: 1,
    sda_gpio: SDA_GPIO,
    scl_gpio: SCL_GPIO,
    // **384 kHz, not 400.** ESP-IDF makes each half of SCL's cycle a whole
    // number of its 40 MHz clock's cycles, 40 MHz ÷ the speed ÷ 2, rounded
    // down, and holds SCL low for one half: 50 cycles at 400 kHz, 1.25 µs,
    // under the 1.3 µs the QMI8658C's datasheet asks for, as fast mode does;
    // and its bursts carry no CRC, so a misread bit would go unseen. At
    // 384 kHz a half is 52 cycles: SCL low 1.3 µs, a bit 2.6 µs, 384.6 kHz
    // on the wire. The SDP810 runs to 1 MHz.
    frequency_hz: 384_000,
    // Neither part stretches the clock in the modes used here, so a held
    // line is a fault: 2 ms asked, which the controller rounds up to 2^17
    // cycles of its 40 MHz clock, 3.3 ms.
    stretch_limit_us: 2_000,
    // A healthy transfer here takes under half a millisecond.
    transfer_ms: 10,
};

/// The tower's bus: [`Bus`] made on [`WIRING`], `TowerBus::new(&WIRING)`. A
/// type alias, `type`, gives an existing type a second name; it makes no
/// new type, so everything [`Bus`] has, this has.
pub type TowerBus = Bus;
