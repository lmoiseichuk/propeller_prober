//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The settle test** (protocol.md, "Steps", step 3): a point is settled once the 0.5 s mean
//! speed has stayed within ±0.5 % of its target for 2 s, which is 2.5 s after the ramp's end at
//! the soonest; a wobble out of the band starts the 2 s again; not settled in 15 s, the point is
//! `unsettled`; and the mean counts each sample as often as the ESC's good replies behind it.

use experiment::settle::{self, SettleTest, SettleVerdict};
use experiment::SpeedSample;

/// The telemetry line's period, 50 ms by default (protocol.md, "Parameters"): a speed sample
/// each.
const PERIOD_US: i64 = 50_000;

/// The point of these tests: its target, and when its ramp ended.
const TARGET_RPM: f32 = 10_000.0;
const RAMP_END_US: i64 = 1_000_000;

/// A speed sample behind 50 good replies, a period's at 1,000 frames a second.
fn sample(time_us: i64, rpm: f32) -> SpeedSample {
    SpeedSample {
        time_us,
        rpm,
        weight: 50,
    }
}

/// **Samples every period** from `first_us` to `last_us`, each at `rpm`, with the verdict after
/// each one checked to be `expected`.
fn feed(test: &mut SettleTest, first_us: i64, last_us: i64, rpm: f32, expected: SettleVerdict) {
    let mut time_us = first_us;
    while time_us <= last_us {
        test.add(&sample(time_us, rpm));
        assert_eq!(test.verdict(time_us), expected, "at {time_us} us");
        time_us += PERIOD_US;
    }
}

/// The protocol's numbers are the module's.
#[test]
fn the_numbers_are_protocol_md_s() {
    assert_eq!(settle::MEAN_US, 500_000);
    assert_eq!(settle::BAND_FRACTION, 0.005);
    assert_eq!(settle::HOLD_US, 2_000_000);
    assert_eq!(settle::GIVE_UP_US, 15_000_000);
}

/// **Settled 2 s after the 0.5 s mean enters ±0.5 %**: on target from the ramp's end, the first
/// whole mean is 0.5 s after it, and the point settles 2 s later, 2.5 s after the ramp.
#[test]
fn settled_2_s_after_the_mean_enters_the_band() {
    let mut test = SettleTest::new(TARGET_RPM, RAMP_END_US);
    assert_eq!(test.mean_rpm(), None);
    assert_eq!(test.verdict(RAMP_END_US), SettleVerdict::Waiting);
    // The first 0.5 s: no whole mean yet.
    let mut time_us = RAMP_END_US + PERIOD_US;
    while time_us < RAMP_END_US + 500_000 {
        test.add(&sample(time_us, TARGET_RPM));
        assert_eq!(test.mean_rpm(), None, "at {time_us} us");
        time_us += PERIOD_US;
    }
    // The first whole mean, in the band, then 2 s less one period of waiting.
    test.add(&sample(RAMP_END_US + 500_000, TARGET_RPM));
    assert_eq!(test.mean_rpm(), Some(TARGET_RPM));
    feed(
        &mut test,
        RAMP_END_US + 550_000,
        RAMP_END_US + 2_450_000,
        TARGET_RPM,
        SettleVerdict::Waiting,
    );
    test.add(&sample(RAMP_END_US + 2_500_000, TARGET_RPM));
    assert_eq!(
        test.verdict(RAMP_END_US + 2_500_000),
        SettleVerdict::Settled
    );
    // A pass with no new sample neither settles nor unsettles anything by itself.
    assert_eq!(
        test.verdict(RAMP_END_US + 2_510_000),
        SettleVerdict::Settled
    );
}

/// **The band is ±0.5 %, its edge included**: 0.5 % over 10,000 RPM settles, a little more never
/// does, and 15 s after the ramp the point is `unsettled`.
#[test]
fn the_band_is_half_a_percent_and_its_edge_is_in_it() {
    let mut on_the_edge = SettleTest::new(TARGET_RPM, RAMP_END_US);
    feed(
        &mut on_the_edge,
        RAMP_END_US + PERIOD_US,
        RAMP_END_US + 2_450_000,
        10_050.0,
        SettleVerdict::Waiting,
    );
    on_the_edge.add(&sample(RAMP_END_US + 2_500_000, 10_050.0));
    assert_eq!(
        on_the_edge.verdict(RAMP_END_US + 2_500_000),
        SettleVerdict::Settled
    );
    for rpm in [10_051.0, 9_949.0] {
        let mut past_it = SettleTest::new(TARGET_RPM, RAMP_END_US);
        feed(
            &mut past_it,
            RAMP_END_US + PERIOD_US,
            RAMP_END_US + 14_950_000,
            rpm,
            SettleVerdict::Waiting,
        );
        past_it.add(&sample(RAMP_END_US + 15_000_000, rpm));
        assert_eq!(
            past_it.verdict(RAMP_END_US + 15_000_000),
            SettleVerdict::Unsettled,
            "{rpm} RPM"
        );
    }
}

/// **A wobble restarts the 2 s**: one sample 10 % high, 1 s into the band, takes the 0.5 s mean
/// to +1 % for as long as it is among the mean's samples. The mean comes back 0.5 s later, and the
/// point settles 2 s after that, not 1 s after the wobble.
#[test]
fn a_wobble_restarts_the_2_s() {
    let mut test = SettleTest::new(TARGET_RPM, RAMP_END_US);
    // In the band from 1.5 s, the first whole mean, for 1 s.
    feed(
        &mut test,
        RAMP_END_US + PERIOD_US,
        RAMP_END_US + 1_450_000,
        TARGET_RPM,
        SettleVerdict::Waiting,
    );
    // The wobble at 2.5 s: (9 × 10,000 + 11,000) ÷ 10 = 10,100 RPM, 1 % over.
    test.add(&sample(RAMP_END_US + 1_500_000, 11_000.0));
    assert_eq!(test.mean_rpm(), Some(10_100.0));
    // Back on target; the wobble leaves the mean at 3.0 s, which starts the 2 s again there.
    feed(
        &mut test,
        RAMP_END_US + 1_550_000,
        RAMP_END_US + 1_950_000,
        TARGET_RPM,
        SettleVerdict::Waiting,
    );
    assert_eq!(test.mean_rpm(), Some(10_100.0));
    test.add(&sample(RAMP_END_US + 2_000_000, TARGET_RPM));
    assert_eq!(test.mean_rpm(), Some(TARGET_RPM));
    // Without the wobble it would have settled at 2.5 s from the ramp's end; it waits to 4 s.
    feed(
        &mut test,
        RAMP_END_US + 2_050_000,
        RAMP_END_US + 3_950_000,
        TARGET_RPM,
        SettleVerdict::Waiting,
    );
    test.add(&sample(RAMP_END_US + 4_000_000, TARGET_RPM));
    assert_eq!(
        test.verdict(RAMP_END_US + 4_000_000),
        SettleVerdict::Settled
    );
}

/// **15 s gives `unsettled`**: a speed 1 % short of the target, as at the throttle ceiling, waits
/// until 15 s after the ramp's end, and so does a point with no speed at all.
#[test]
fn fifteen_seconds_give_unsettled() {
    let mut short = SettleTest::new(TARGET_RPM, RAMP_END_US);
    feed(
        &mut short,
        RAMP_END_US + PERIOD_US,
        RAMP_END_US + 14_950_000,
        9_900.0,
        SettleVerdict::Waiting,
    );
    assert_eq!(
        short.verdict(RAMP_END_US + 14_999_999),
        SettleVerdict::Waiting
    );
    assert_eq!(
        short.verdict(RAMP_END_US + 15_000_000),
        SettleVerdict::Unsettled
    );
    let silent = SettleTest::new(TARGET_RPM, RAMP_END_US);
    assert_eq!(
        silent.verdict(RAMP_END_US + 14_999_999),
        SettleVerdict::Waiting
    );
    assert_eq!(
        silent.verdict(RAMP_END_US + 15_000_000),
        SettleVerdict::Unsettled
    );
}

/// **The mean is weighted by good replies**: by turns 9,900 RPM behind 10 replies and 10,100
/// behind 40. Counted once each the samples average the target, 10,000; weighted, the mean is
/// (5 × 9,900 × 10 + 5 × 10,100 × 40) ÷ 250 = 10,060, 0.6 % over, and the point never settles.
#[test]
fn the_mean_is_weighted_by_good_replies() {
    let mut test = SettleTest::new(TARGET_RPM, RAMP_END_US);
    let mut time_us = RAMP_END_US + PERIOD_US;
    let mut high = false;
    while time_us <= RAMP_END_US + 14_950_000 {
        // A sample's `weight` is its line's good replies.
        let sample = match high {
            true => SpeedSample {
                time_us,
                rpm: 10_100.0,
                weight: 40,
            },
            false => SpeedSample {
                time_us,
                rpm: 9_900.0,
                weight: 10,
            },
        };
        test.add(&sample);
        assert_eq!(test.verdict(time_us), SettleVerdict::Waiting);
        high = !high;
        time_us += PERIOD_US;
    }
    assert_eq!(test.mean_rpm(), Some(10_060.0));
    assert_eq!(
        test.verdict(RAMP_END_US + 15_000_000),
        SettleVerdict::Unsettled
    );
}

/// **A line with no good reply has no speed**: it adds nothing to the mean, and a 0.5 s of them
/// has no mean at all.
#[test]
fn a_line_without_good_replies_adds_nothing() {
    let mut test = SettleTest::new(TARGET_RPM, RAMP_END_US);
    let mut time_us = RAMP_END_US + PERIOD_US;
    while time_us <= RAMP_END_US + 500_000 {
        test.add(&SpeedSample {
            time_us,
            rpm: 0.0,
            weight: 0,
        });
        time_us += PERIOD_US;
    }
    assert_eq!(test.mean_rpm(), None);
    test.add(&sample(RAMP_END_US + 550_000, TARGET_RPM));
    assert_eq!(test.mean_rpm(), Some(TARGET_RPM));
}

/// **The ramp's samples are not the settle's**: a sample timed at the ramp's end or before
/// measured the ramp, and is left out of every mean.
#[test]
fn the_ramp_s_samples_are_left_out() {
    let mut test = SettleTest::new(TARGET_RPM, RAMP_END_US);
    let mut time_us = RAMP_END_US - 500_000;
    while time_us <= RAMP_END_US {
        test.add(&sample(time_us, 5_000.0));
        time_us += PERIOD_US;
    }
    assert_eq!(test.mean_rpm(), None);
    feed(
        &mut test,
        RAMP_END_US + PERIOD_US,
        RAMP_END_US + 2_450_000,
        TARGET_RPM,
        SettleVerdict::Waiting,
    );
    assert_eq!(test.mean_rpm(), Some(TARGET_RPM));
    test.add(&sample(RAMP_END_US + 2_500_000, TARGET_RPM));
    assert_eq!(
        test.verdict(RAMP_END_US + 2_500_000),
        SettleVerdict::Settled
    );
}

/// **settle.rs's interface, held still** (tests/types.rs says how): the settle test.
#[test]
fn settle_keeps_its_signatures() {
    use experiment::settle::{self, SettleTest, SettleVerdict};
    use experiment::SpeedSample;
    let _: [i64; 3] = [settle::MEAN_US, settle::HOLD_US, settle::GIVE_UP_US];
    let _: f32 = settle::BAND_FRACTION;
    let _: fn(f32, i64) -> SettleTest = SettleTest::new;
    let _: fn(&mut SettleTest, &SpeedSample) = SettleTest::add;
    let _: fn(&SettleTest, i64) -> SettleVerdict = SettleTest::verdict;
    let _: fn(&SettleTest) -> Option<f32> = SettleTest::mean_rpm;
    match SettleVerdict::Waiting {
        SettleVerdict::Waiting | SettleVerdict::Settled | SettleVerdict::Unsettled => {}
    }
}
