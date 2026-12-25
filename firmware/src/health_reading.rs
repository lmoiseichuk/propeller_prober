//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What the board's health readings come to** (protocol.md, "The board's health"): the part of
//! health.rs that needs no ESP-IDF -- each core's load from two readings of its FreeRTOS idle
//! task's counter, the busier core's of the two, a heap's bytes as whole KB, and whether a reading
//! of the chip's temperature sensor is one to keep.
//!
//! Plain arithmetic, so crates/firmware_host compiles this file on the desktop and tests it there.
//!
//! ## The load from the idle task's counter
//!
//! With FreeRTOS's run-time statistics on (sdkconfig.defaults), the scheduler adds to each task's
//! counter, at every switch away from it, the microseconds it ran, read from esp_timer's clock,
//! the clock of `lines::now_us`, one for both cores. **Each core has its own idle task**, which
//! runs only when nothing else on that core can, so over a span the time it did not run is that
//! core's load: 100 % less its idle task's share. The P4 runs two cores (crate::cores), so a
//! reading is one per core, and the board's `cpu_percent` is the busier core's ([`busier`]):
//! the one with the less room, core 1 when the measurement fills it, core 0 when the Wi-Fi does.
//!
//! **The counter is 32 bits of microseconds**, ESP-IDF's `configRUN_TIME_COUNTER_TYPE` by default:
//! it wraps every 2³² µs, about 71.6 minutes. The difference of two readings, taken with
//! `wrapping_sub`, is right across a wrap as long as they are less than one wrap apart, which a
//! reading a second is by far. A span longer than that, or one that does not run forward, gives
//! no load at all, never a wrong one.
//!
//! **Each core's counter is read on that core**, by a task running there in place of its idle
//! task, each timed by a read of the clock right before the counter's (health.rs): core 1's on the
//! main loop, core 0's by ESP-IDF's IPC task there, which the main loop asks and waits for. The
//! counter then holds every microsecond the idle task ran up to its last switch away, which came
//! before that time: read from the other core while its idle task ran, it would lack the idle
//! time since that task's last switch in, up to the whole second, and give that time to the
//! next. So the idle time between two readings lies wholly inside their span and can never
//! exceed it; an idle time over the span by more than [`IDLE_OVER_SPAN_US`] is a counter that is
//! not the idle task's own, and gives no load.

/// **One reading of a core's idle task's counter**, and the moment on the same clock it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdleReading {
    /// When the counter was read, µs since boot (`lines::now_us`, esp_timer's clock).
    pub time_us: i64,
    /// FreeRTOS's idle task's run time so far, in µs, as its 32-bit counter holds it.
    pub idle_us: u32,
}

/// **The longest span two readings may be apart**: one wrap of the 32-bit counter less a
/// microsecond. Further apart, the counter may have wrapped more than once between them, and the
/// difference says nothing.
pub const LONGEST_SPAN_US: i64 = u32::MAX as i64;

/// **How far the idle time may pass the span** before the readings are taken for wrong: a
/// millisecond, far above the microsecond the two clocks' rounding could give.
pub const IDLE_OVER_SPAN_US: i64 = 1_000;

/// **A core's load between two readings of its idle task's counter, in %**: 100 less the idle
/// task's share of the span, from 0 to 100. `None` when the later reading is not later, when they
/// are more than [`LONGEST_SPAN_US`] apart, or when the idle time passes the span by more than
/// [`IDLE_OVER_SPAN_US`].
pub fn load_percent(earlier: IdleReading, later: IdleReading) -> Option<f32> {
    let span_us = later.time_us - earlier.time_us;
    if span_us <= 0 {
        return None;
    }
    if span_us > LONGEST_SPAN_US {
        return None;
    }
    // `wrapping_sub` subtracts modulo 2³²: a counter that wrapped between the two readings, 10 µs
    // after the earlier and 4,294,967,290 µs at it, still gives the 16 µs it ran.
    let idle_us = i64::from(later.idle_us.wrapping_sub(earlier.idle_us));
    if idle_us > span_us + IDLE_OVER_SPAN_US {
        return None;
    }
    // An idle time a hair over the span, the clocks' rounding, is a load of 0, never below it.
    let busy_us = span_us - idle_us.min(span_us);
    // In f64, whose 53 bits hold every microsecond of a span exactly; the share as an f32 then,
    // which the status line and health.csv print to 0.1.
    Some((100.0 * busy_us as f64 / span_us as f64) as f32)
}

/// **The busier core's load, in %**: the greater of the two cores' loads, `cpu_percent` (the
/// module's notes); `None` unless both were read, as a core with no load could be the busier.
/// Each core's own goes to `cpu0_percent` and `cpu1_percent` as it is.
pub fn busier(loads: [Option<f32>; 2]) -> Option<f32> {
    match loads {
        [Some(core_0), Some(core_1)] => Some(core_0.max(core_1)),
        _ => None,
    }
}

/// Bytes in a KB, as health.csv counts them.
pub const BYTES_PER_KB: usize = 1024;

/// **A heap's bytes as whole KB**, rounded down, as wifi.rs's warnings print them; past what a
/// `u32` holds, its greatest, which no heap of this board comes near.
pub fn kilobytes(bytes: usize) -> u32 {
    let kilobytes = bytes / BYTES_PER_KB;
    match u32::try_from(kilobytes) {
        Ok(kilobytes) => kilobytes,
        Err(_) => u32::MAX,
    }
}

/// **The temperature sensor's whole range**, in °C: ESP-IDF's driver for the P4 reads from -40 to
/// 125 and refuses a reading outside, so a value outside is none.
pub const SENSOR_LOWEST_C: f32 = -40.0;
pub const SENSOR_HIGHEST_C: f32 = 125.0;

/// **A reading of the chip's temperature to keep**: the driver's degrees when it answered and the
/// value is a number within the sensor's range; `None` otherwise, so that a NaN, which a missing
/// calibration could give, never reaches a line or a file.
pub fn chip_celsius(answered: Option<f32>) -> Option<f32> {
    match answered {
        Some(celsius) if celsius.is_finite() && (SENSOR_LOWEST_C..=SENSOR_HIGHEST_C).contains(&celsius) => {
            Some(celsius)
        }
        _ => None,
    }
}
