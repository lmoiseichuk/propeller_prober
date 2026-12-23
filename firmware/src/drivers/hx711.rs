//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The HX711 reading the TAL221 load cell on channel A at a gain of 128, its
//! RATE pin low for 10 samples a second: DT on GPIO20, SCK on GPIO21,
//! pinmap.rs's `HX711_DATA` and `HX711_CLOCK` (doc/pinmap.md, "The HX711 and
//! the load cell"), which the cell's thread makes ([`crate::cell`]).
//!
//! ## Its two wires (the Avia datasheet)
//!
//! - **DT high: converting.** DT falls when a result is ready and stays low
//!   until it is read; the board's pull-up holds it high with no module, which
//!   reads as a result that never comes (`hx711_late`).
//! - **24 clocks on SCK read it**, most significant bit first, each bit valid
//!   0.1 µs after a rising edge; **a 25th** selects channel A at a gain of 128
//!   for the next conversion and sends DT high again. (26 or 27 would select
//!   the others: never more than 25 here.)
//! - **SCK high for more than 60 µs powers it down** (the datasheet asks for
//!   the high phase to stay under 50 µs), and low again resets it to channel
//!   A at 128. [`Hx711::reset`] does it on purpose; a clock's high phase must
//!   never come near it, so each runs in a critical section, this core's
//!   interrupts off, about 1.5 µs once its code is in the cache
//!   ([`CLOCK_HIGH`] says what a read's first pulse may take). The low
//!   phases have no limit, and run with interrupts on.
//! - After power-up or a reset its results settle in 400 ms (RATE low).
//!
//! A result is 24 bits of two's complement, saturating at 0x800000 and
//! 0x7FFFFF ([`value_of`]). The cell's thread, its timing and what is made of
//! the results are [`crate::cell`]'s.

use std::time::Duration;

use esp_idf_svc::hal::gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull};
use esp_idf_svc::hal::interrupt::IsrCriticalSection;
use esp_idf_svc::sys::{self, EspError};

use crate::pinmap;

/// The lowest and highest results: a reading at either is a bound.
pub const RAIL_LOW: i32 = -0x80_0000;
pub const RAIL_HIGH: i32 = 0x7F_FFFF;

/// How long its results take to settle after a reset, RATE low.
pub const SETTLING_US: i64 = 400_000;

/// Its results' nominal interval at 10 samples a second; its own oscillator
/// sets the real one, which [`crate::cell`] measures.
pub const NOMINAL_INTERVAL_US: i64 = 100_000;

/// The rates the probe accepts: "typically 10" from its own oscillator. With
/// RATE high it would give 80.
const RATE_LOWEST_HZ: f32 = 8.0;
const RATE_HIGHEST_HZ: f32 = 12.5;

/// **The critical section around each clock's high phase**, esp-idf-hal's
/// `IsrCriticalSection`: on the P4's two cores, FreeRTOS's dual-core one
/// (`xPortEnterCriticalTimeout` and `vPortExitCriticalMultiCore`), which
/// turns this core's interrupts off and takes a spinlock, a `portMUX_TYPE`,
/// of its own. Nothing else takes this one, so the other core never waits on
/// it and entering it never waits either. Nor can the other core stall this
/// one inside it: a flash write there holds this core through ESP-IDF's IPC
/// task, which an interrupt starts, and this core's interrupts wait for the
/// section's end.
///
/// **The high phase is about 1.5 µs once its code is in the cache.** That
/// code runs from flash: [`Hx711::clock_pulse`], and the pins' writes and
/// read, which esp-idf-hal makes through ESP-IDF's `gpio_set_level` and
/// `gpio_get_level` (`CONFIG_GPIO_CTRL_FUNC_IN_IRAM` is off). A read comes
/// every 100 ms, so its first pulse may find a line of that code gone from
/// the cache and wait inside the section for it to be fetched from flash, a
/// few microseconds each, and longer while core 0's work shares the same
/// cache and flash. A few such fetches still stay far inside the
/// datasheet's 50 µs, but how long that first pulse takes is not measured on
/// the board: the cell's lost results and `hx711_late` in the Wi-Fi soak and
/// the dry run are what would show a pulse that came near it. esp-idf-hal's
/// `task::CriticalSection` would not do: that is a mutex, which an interrupt
/// ignores.
static CLOCK_HIGH: IsrCriticalSection = IsrCriticalSection::new();

/// The HX711's two pins.
pub struct Hx711 {
    clock: PinDriver<'static, Output>,
    data: PinDriver<'static, Input>,
}

impl Health {
    /// Nothing seen yet; a `const fn`, for a status built at compile time.
    pub const fn new() -> Health {
        Health { started_us: None, last_ready_us: None, interval_us: None, raw: None, lost: 0, problem: None }
    }
}

impl Hx711 {
    /// SCK an output, low; DT an input, its pull-up on.
    pub fn new(clock: impl OutputPin + 'static, data: impl InputPin + 'static) -> Result<Hx711, EspError> {
        let mut clock = PinDriver::output(clock)?;
        clock.set_low()?;
        let data = PinDriver::input(data, Pull::Up)?;
        Ok(Hx711 { clock, data })
    }

    /// **Reset it on purpose**: SCK high for a millisecond or two, far past
    /// the 60 µs that power it down, then low, which starts it again at
    /// channel A, gain 128. Its results then take [`SETTLING_US`] to settle.
    pub fn reset(&mut self) -> Result<(), EspError> {
        self.clock.set_high()?;
        // Two ticks: at least one whole millisecond, where one tick could
        // end at once.
        std::thread::sleep(Duration::from_millis(2));
        self.clock.set_low()
    }

    /// Whether a result is ready: DT low.
    pub fn ready(&self) -> bool {
        self.data.is_low()
    }

    /// **Read the ready result**: 24 clocks, then the 25th. Each clock's high
    /// phase, 1 µs and the reads around it, runs with interrupts off; about
    /// 50-75 µs in all.
    pub fn read(&mut self) -> i32 {
        let mut bits: u32 = 0;
        for _ in 0..24 {
            let high = self.clock_pulse();
            // Shift in from the right: the first bit read ends up the top one.
            bits = (bits << 1) | high as u32;
        }
        // The 25th: channel A at 128 for the next conversion; DT goes high.
        self.clock_pulse();
        value_of(bits)
    }

    /// One clock: SCK high, 1 µs, DT read, SCK low, interrupts off meanwhile;
    /// then 1 µs low with them on. Answers DT's level.
    fn clock_pulse(&mut self) -> bool {
        let level = {
            // The guard turns the interrupts back on when it is dropped, at
            // the end of this block.
            let _interrupts_off = CLOCK_HIGH.enter();
            // A pin the driver owns cannot fail to change: the results are
            // ignored rather than unwound with interrupts off.
            let _ = self.clock.set_high();
            // SAFETY: a busy-wait in ROM, safe anywhere.
            unsafe { sys::esp_rom_delay_us(1) };
            let level = self.data.is_high();
            let _ = self.clock.set_low();
            level
        };
        // SAFETY: as above.
        unsafe { sys::esp_rom_delay_us(1) };
        level
    }

    /// DT's driver, for the cell's thread to take its falling edge.
    pub fn data_pin(&mut self) -> &mut PinDriver<'static, Input> {
        &mut self.data
    }
}

/// **24 bits of two's complement as an `i32`**: moved to the top of a 32-bit
/// word, then shifted back down arithmetically, which copies the sign bit
/// into the top eight (`>>` on a signed number keeps its sign).
pub fn value_of(bits: u32) -> i32 {
    ((bits << 8) as i32) >> 8
}

/// **The cell as its thread last saw it**, for [`probe`].
#[derive(Clone, Default)]
pub struct Health {
    /// When its thread started and reset it, in µs since boot: `None` before.
    pub started_us: Option<i64>,
    /// When its last result was ready, in µs since boot.
    pub last_ready_us: Option<i64>,
    /// The mean interval between its results, in µs.
    pub interval_us: Option<i64>,
    /// Its last result.
    pub raw: Option<i32>,
    /// Results missed since boot: ready, then replaced unread.
    pub lost: u32,
    /// Why it does not run, when it does not.
    pub problem: Option<String>,
}

/// **The self-test**, from what the cell's thread has seen: results arriving,
/// at about 10 a second, off the rails. `None` when all is well.
pub fn probe(health: &Health, now_us: i64) -> Option<String> {
    let Some(started) = health.started_us else {
        return match &health.problem {
            Some(problem) => Some(problem.clone()),
            None => Some("its thread is not running".to_string()),
        };
    };
    // The pins' rows from pinmap.rs, `row 20` and `row 21`.
    let rows = format!("DT on {}, SCK on {}", pinmap::row_words(pinmap::HX711_DATA), pinmap::row_words(pinmap::HX711_CLOCK));
    match health.last_ready_us {
        Some(last) if now_us - last <= 300_000 => {}
        Some(last) => return Some(format!("no result for {} ms: {rows}, or the module's 3V3", (now_us - last) / 1000)),
        None if now_us - started <= SETTLING_US + 300_000 => return Some("settling after its reset: probe again in a second".to_string()),
        None => return Some(format!("no result since boot: {rows}, or the module's 3V3")),
    }
    if let Some(raw) = health.raw {
        if raw == RAIL_LOW || raw == RAIL_HIGH {
            return Some(format!("reads {raw}, its rail: a cell lead open, or LOAD_CELL_SOCKET's plug out"));
        }
    }
    if let Some(interval) = health.interval_us {
        let rate = 1.0e6 / interval as f32;
        if !(RATE_LOWEST_HZ..=RATE_HIGHEST_HZ).contains(&rate) {
            return Some(format!("{rate:.1} results a second, not about 10: its RATE pin not low?"));
        }
    }
    // Results arriving well, but a problem its thread noted on the way: DT's
    // interrupt refused, the results timed by polling.
    if let Some(problem) = &health.problem {
        return Some(problem.clone());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The sign extension**: the rails, −1, and protocol.md's example
    /// count, 104,125.
    #[test]
    fn values() {
        assert_eq!(value_of(0x7F_FFFF), RAIL_HIGH);
        assert_eq!(value_of(0x80_0000), RAIL_LOW);
        assert_eq!(value_of(0xFF_FFFF), -1);
        assert_eq!(value_of(0x00_0000), 0);
        assert_eq!(value_of(0x01_96BD), 104_125);
        assert_eq!(value_of(0xFE_6943), -104_125);
    }

    /// **The probe**: well with results at 10 a second; each problem named.
    #[test]
    fn the_probe() {
        let well = Health {
            started_us: Some(100_000),
            last_ready_us: Some(2_000_000),
            interval_us: Some(100_500),
            raw: Some(104_125),
            lost: 0,
            problem: None,
        };
        assert_eq!(probe(&well, 2_050_000), None);
        assert!(probe(&well, 2_400_000).is_some_and(|text| text.contains("no result for 400 ms")));
        let railed = Health { raw: Some(RAIL_HIGH), ..well.clone() };
        assert!(probe(&railed, 2_050_000).is_some_and(|text| text.contains("rail")));
        let fast = Health { interval_us: Some(12_500), ..well.clone() };
        assert!(probe(&fast, 2_050_000).is_some_and(|text| text.contains("80.0 results")));
        let stopped = Health { problem: Some("GPIO21 refused".to_string()), ..Health::new() };
        assert_eq!(probe(&stopped, 0), Some("GPIO21 refused".to_string()));
        // Running by polling: the results are well, and the probe says how
        // they are timed.
        let polling = Health { problem: Some("results timed by polling".to_string()), ..well.clone() };
        assert_eq!(probe(&polling, 2_050_000), Some("results timed by polling".to_string()));
        let settling = Health { started_us: Some(100_000), ..Health::new() };
        assert!(probe(&settling, 500_000).is_some_and(|text| text.contains("settling")));
        assert!(probe(&settling, 1_500_000).is_some_and(|text| text.contains("no result since boot")));
    }
}
