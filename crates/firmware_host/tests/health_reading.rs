//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's health_reading.rs on the desktop**: the core's load from two readings of
//! FreeRTOS's 32-bit idle counter -- an idle second, a busy one, a share between, across the
//! counter's wrap, and the readings it refuses -- a heap's bytes as whole KB, and which of the
//! temperature sensor's answers are kept. health.csv and the status line print what these give
//! (crates/experiment's record.rs).

use firmware_host::health_reading::{
    chip_celsius, kilobytes, load_percent, IdleReading, IDLE_OVER_SPAN_US, LONGEST_SPAN_US,
};

/// A reading at `time_us`, the idle counter at `idle_us`.
fn reading(time_us: i64, idle_us: u32) -> IdleReading {
    IdleReading { time_us, idle_us }
}

/// The load between two readings a second apart, the idle task running `idle_us` of it, the
/// counter starting at `from`.
fn second_from(from: u32, idle_us: u32) -> Option<f32> {
    let earlier = reading(5_000_000, from);
    let later = reading(6_000_000, from.wrapping_add(idle_us));
    load_percent(earlier, later)
}

/// **A second the idle task had whole is 0 %, one it never ran is 100 %**, and a share between
/// is the rest: 100 less the idle task's share.
#[test]
fn the_load_is_the_share_the_idle_task_did_not_have() {
    assert_eq!(second_from(123_456, 1_000_000), Some(0.0));
    assert_eq!(second_from(123_456, 0), Some(100.0));
    assert_eq!(second_from(123_456, 750_000), Some(25.0));
    // 37.4 % busy: 626,000 µs idle of the 1,000,000.
    let load = second_from(0, 626_000).unwrap_or(f32::NAN);
    assert!((load - 37.4).abs() < 1e-4, "{load}");
    // Over a span that is not a whole second, the share of that span.
    let load = load_percent(reading(0, 0), reading(1_250_000, 1_000_000)).unwrap_or(f32::NAN);
    assert!((load - 20.0).abs() < 1e-4, "{load}");
}

/// **Across the counter's wrap** the difference is still the time the idle task ran: the counter
/// read 10 µs before the wrap, and 990,000 µs after it, ran 990,010 µs.
#[test]
fn the_load_across_the_counters_wrap() {
    let before_wrap = u32::MAX - 9;
    assert_eq!(before_wrap.wrapping_add(990_010), 990_000);
    let load = second_from(before_wrap, 990_010).unwrap_or(f32::NAN);
    assert!((load - 0.999).abs() < 1e-4, "{load}");
    // The wrap exactly between the two: from the counter's greatest value to 0 is 1 µs.
    let load = load_percent(reading(0, u32::MAX), reading(1_000_000, 0)).unwrap_or(f32::NAN);
    assert!((load - 99.9999).abs() < 1e-3, "{load}");
    // Readings an hour apart, the counter wrapped once in between: still the time it ran.
    let hour_us: i64 = 3_600_000_000;
    let idle_us: u32 = 3_000_000_000;
    let earlier = reading(10_000_000, 4_000_000_000);
    let later = reading(
        10_000_000 + hour_us,
        4_000_000_000_u32.wrapping_add(idle_us),
    );
    let load = load_percent(earlier, later).unwrap_or(f32::NAN);
    let expected = 100.0 * (hour_us - i64::from(idle_us)) as f64 / hour_us as f64;
    assert!(
        (f64::from(load) - expected).abs() < 1e-3,
        "{load} against {expected}"
    );
}

/// **Readings that cannot give a load give none**, never a wrong one: the later one not later,
/// more than one wrap apart, or an idle time well past the span.
#[test]
fn readings_that_say_nothing_give_no_load() {
    // The same moment, or the later reading earlier: a reset, or the readings swapped.
    assert_eq!(
        load_percent(reading(5_000_000, 10), reading(5_000_000, 10)),
        None
    );
    assert_eq!(
        load_percent(reading(6_000_000, 10), reading(5_000_000, 20)),
        None
    );
    // A span of a whole wrap or more: an idle task that ran all of it would read as a
    // difference of 0, a busy core. One wrap less a microsecond is the longest span taken.
    assert_eq!(LONGEST_SPAN_US, 4_294_967_295);
    assert_eq!(
        load_percent(reading(0, 0), reading(LONGEST_SPAN_US, 0)),
        Some(100.0)
    );
    assert_eq!(
        load_percent(reading(0, 0), reading(LONGEST_SPAN_US + 1, 0)),
        None
    );
    assert_eq!(
        load_percent(reading(0, 0), reading(2 * LONGEST_SPAN_US, 0)),
        None
    );
    // An idle time over the span: within the allowance a load of 0, past it none.
    assert_eq!(
        second_from(0, 1_000_000 + IDLE_OVER_SPAN_US as u32),
        Some(0.0)
    );
    assert_eq!(
        second_from(0, 1_000_000 + IDLE_OVER_SPAN_US as u32 + 1),
        None
    );
    // A counter that went back by a microsecond reads as nearly a whole wrap of idle time: none.
    assert_eq!(second_from(500, u32::MAX), None);
}

/// **A load is never below 0 or above 100**, whatever two sensible readings give.
#[test]
fn a_load_stays_within_0_and_100() {
    for idle_us in [0_u32, 1, 499_999, 500_000, 999_999, 1_000_000, 1_000_500] {
        let load = second_from(77, idle_us);
        match load {
            Some(load) => assert!((0.0..=100.0).contains(&load), "{idle_us}: {load}"),
            None => panic!("{idle_us}: no load"),
        }
    }
}

/// **Bytes as whole KB of 1,024**, rounded down, as the board's warnings print them.
#[test]
fn bytes_as_whole_kilobytes() {
    assert_eq!(kilobytes(0), 0);
    assert_eq!(kilobytes(1023), 0);
    assert_eq!(kilobytes(1024), 1);
    assert_eq!(kilobytes(65_535), 63);
    assert_eq!(kilobytes(65_536), 64);
    assert_eq!(kilobytes(71_000), 69);
    // The P4's 32 MB of PSRAM, whole.
    assert_eq!(kilobytes(32 * 1024 * 1024), 32_768);
}

/// **A temperature is kept only when the driver answered with a number in the sensor's range.**
#[test]
fn which_temperatures_are_kept() {
    assert_eq!(chip_celsius(Some(45.3)), Some(45.3));
    assert_eq!(chip_celsius(Some(-40.0)), Some(-40.0));
    assert_eq!(chip_celsius(Some(125.0)), Some(125.0));
    assert_eq!(chip_celsius(Some(125.5)), None);
    assert_eq!(chip_celsius(Some(-40.5)), None);
    assert_eq!(chip_celsius(Some(f32::NAN)), None);
    assert_eq!(chip_celsius(Some(f32::INFINITY)), None);
    assert_eq!(chip_celsius(None), None);
}
