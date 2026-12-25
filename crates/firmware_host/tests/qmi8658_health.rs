//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/qmi8658_health.rs on the desktop**: the vibration sensor's self-test
//! from what the tower's thread last saw of its stream, never the bus: well while it streams at its
//! rate with nothing lost; a stream that has stopped, a rate out of range and samples lost said in
//! words, the last with the longest and the mean times of the bus; a part not found, its problem.

use firmware_host::qmi8658_health::{probe, Health};

/// A stream as it should be: at 0x6B, past its turn-on, at revision A's rate, its counter last
/// stepped at 5 s.
fn well() -> Health {
    Health {
        address: Some(0x6B),
        revision: Some(0x7C),
        streaming: true,
        rate_hz: Some(1_793.6),
        last_step_us: Some(5_000_000),
        ..Health::new()
    }
}

#[test]
fn a_stream_at_its_rate_with_nothing_lost_is_well() {
    assert_eq!(probe(&well(), 5_000_400), None);
    assert_eq!(probe(&well(), 5_900_000), None);
}

#[test]
fn a_counter_that_stands_still_says_how_long() {
    assert!(probe(&well(), 7_500_000).is_some_and(|text| text.contains("2500 ms")));
}

#[test]
fn a_rate_out_of_range_is_said() {
    let fast = Health {
        rate_hz: Some(2_000.0),
        ..well()
    };
    assert!(probe(&fast, 5_000_400).is_some_and(|text| text.contains("2000.0")));
}

/// **Samples lost**: how many, how many overtaken, the longest of each time, then the means, each
/// a `-` when none was counted in the last 10 s.
#[test]
fn samples_lost_are_said_with_the_longest_and_the_mean_times() {
    let lossy = Health {
        lost: 4,
        overtaken: 1,
        longest_poll_us: 180,
        longest_burst_us: 290,
        longest_gap_us: 80,
        mean_poll_us: Some(121),
        ..well()
    };
    assert_eq!(
        probe(&lossy, 5_000_400),
        Some(
            "4 samples lost in the last 10 s, 1 of them dropped as overtaken: the longest poll took 180 µs, \
             the longest burst 290 µs, the longest gap between transactions 80 µs; the mean poll 121 µs, \
             burst - µs and gap - µs"
                .to_string()
        )
    );
    let measured = Health {
        mean_burst_us: Some(238),
        mean_gap_us: Some(9),
        ..lossy
    };
    assert!(probe(&measured, 5_000_400)
        .is_some_and(|text| text.ends_with("the mean poll 121 µs, burst 238 µs and gap 9 µs")));
}

#[test]
fn a_part_not_found_gives_its_problem() {
    let absent = Health {
        problem: Some("not answering at 0x6B or 0x6A".to_string()),
        ..Health::new()
    };
    assert_eq!(
        probe(&absent, 0),
        Some("not answering at 0x6B or 0x6A".to_string())
    );
    assert_eq!(
        probe(&Health::new(), 0),
        Some("starting: probe again in a second".to_string())
    );
}
