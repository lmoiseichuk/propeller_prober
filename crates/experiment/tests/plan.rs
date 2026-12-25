//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **An experiment's size, duration and time left** (protocol.md, "Points", "Audio",
//! "Vibration"): one recording's bytes from the byte rules, the 100 mm example's WAV files and
//! telemetry, its duration worked by hand from protocol.md's steps, each leg's end coming down to
//! the start at the down ramp, fewer microphones and no vibration, two sweeps, the 64 MB margin,
//! and `remaining_s`.

mod fixtures;

use experiment::plan::{self, Plan, MARGIN_BYTES};
use experiment::points::TooManyPoints;
use experiment::{Leg, Microphone, Position, RunParameters};

/// The parameters with the microphones at `positions` only.
fn with_microphones(positions: &[Position]) -> RunParameters {
    let mut microphones = Vec::new();
    for &position in positions {
        microphones.push(Microphone {
            position,
            offset_db: 0.0,
        });
    }
    RunParameters {
        microphones,
        ..fixtures::calibrated()
    }
}

/// Rounded to one decimal, as the megabytes are quoted.
fn to_a_tenth(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}

/// **One recording's files**: protocol.md's 1,440,512 bytes for a microphone's 10 s, 4.32 MB for
/// three, 12.96 MB at 30 s; the vibration file's 150,912 and 451,712 bytes.
#[test]
fn one_recording_counts_its_headers_and_samples() {
    assert_eq!(plan::recording_bytes(10, 1, false), 1_440_512);
    assert_eq!(plan::recording_bytes(10, 3, false), 4_321_536);
    assert_eq!(plan::recording_bytes(10, 0, true), 150_912);
    assert_eq!(plan::recording_bytes(10, 3, true), 4_472_448);
    assert_eq!(plan::recording_bytes(30, 3, false), 12_961_536);
    assert_eq!(plan::recording_bytes(30, 0, true), 451_712);
    assert_eq!(plan::recording_bytes(30, 3, true), 13_413_248);
    assert_eq!(plan::recording_bytes(10, 0, false), 0);
}

/// **The example's WAV files**: the two silences and 23 dwells, three microphones and the
/// vibration sensor each, 25 × 4,472,448 = 111,811,200 bytes, 111.8 MB -- protocol.md's "112 MB".
#[test]
fn the_examples_wav_files_are_111_8_mb() {
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    assert_eq!(planned.up_points, 12);
    assert_eq!(planned.down_points, 11);
    assert_eq!(planned.sweeps, 1);
    assert_eq!(planned.dwells(), 23);
    assert_eq!(planned.wav_bytes, 25 * 4_472_448);
    assert_eq!(planned.wav_bytes, 111_811_200);
    let wav_megabytes = planned.wav_bytes as f32 / plan::BYTES_PER_MEGABYTE as f32;
    assert_eq!(to_a_tenth(wav_megabytes), 111.8);
    assert_eq!(wav_megabytes.round(), 112.0);
}

/// **The example's duration, worked by hand** from protocol.md's steps and the default
/// parameters (ramps 2,000 RPM/s up, 1,000 down; `arm_ms` 1,500):
///
/// | Step | Seconds |
/// |---|---|
/// | the silence, a dwell long | 10 |
/// | the arming | 1.5 |
/// | the zero before: 3 still, 5 averaged | 8 |
/// | the up leg: ramps 3,000 ÷ 2,000 + 11 × 1,000 ÷ 2,000 = 7; 12 settles of 5; 12 dwells of 10 | 187 |
/// | the turn: down from 14,000 RPM to the start, 3,000, at 1,000 RPM/s, then a coast from there, 3 still and 5 averaged | 11 + 8 + coast |
/// | the down leg: ramps 13,500 ÷ 2,000 + 10 × 1,000 ÷ 1,000 = 16.75; 11 settles; 11 dwells | 181.75 |
/// | the zero after: down from 3,500 RPM to 3,000, then a coast from there, 3 still, 5 averaged | 0.5 + 8 + coast |
/// | the silence after: the ESC idle 3 s, then a dwell long | 13 |
///
/// 428.75 s and the two coasts from the start, each a halving every 0.33 s down to 100 RPM:
/// 0.33 × log2(30) twice, 3.24 s together. 432.0 s, 7.2 minutes: protocol.md's "about 7
/// minutes".
#[test]
fn the_examples_duration_is_near_seven_minutes() {
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    let coasts_seconds = 0.33 * (30.0f64.log2() + 30.0f64.log2());
    let by_hand_seconds = 10.0
        + 1.5
        + 8.0
        + 187.0
        + (11.0 + 8.0)
        + 181.75
        + (0.5 + 8.0)
        + coasts_seconds
        + 3.0
        + 10.0;
    assert!(
        (planned.duration_s as f64 - by_hand_seconds).abs() < 0.001,
        "{} s against {by_hand_seconds} s worked by hand",
        planned.duration_s
    );
    assert!(
        (by_hand_seconds - 431.9885).abs() < 0.0001,
        "{by_hand_seconds}"
    );
    assert_eq!(to_a_tenth(planned.minutes()), 7.2);
    assert!(
        (planned.minutes() - 7.0).abs() < 0.5,
        "{} minutes",
        planned.minutes()
    );
}

/// **A leg's end comes down to the start first**: a top of 22,000 RPM over a start of 2,200 adds
/// 19.8 s at the default 1,000 RPM/s to the turn, and a down leg that ends on the start adds
/// nothing to the zero after; a slower `ramp_down_rpm_per_s` lengthens the turn alone.
#[test]
fn a_legs_end_comes_down_to_the_start_at_the_down_ramp() {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.start_rpm = 2200.0;
    setup.points.top_rpm = 22_000.0;
    setup.points.step_up_rpm = 19_800.0;
    setup.points.step_down_rpm = 19_800.0;
    setup.points.down_offset_rpm = Some(19_800.0);
    // Up: 2,200 and 22,000; down: 2,200 alone.
    let at_1000 = plan::plan(&setup, &fixtures::calibrated(), true).unwrap();
    assert_eq!((at_1000.up_points, at_1000.down_points), (2, 1));
    let at_500 = plan::plan(
        &setup,
        &experiment::RunParameters {
            ramp_down_rpm_per_s: 500.0,
            ..fixtures::calibrated()
        },
        true,
    )
    .unwrap();
    // The turn's slow-down alone moves: 19.8 s at 1,000 RPM/s, 39.6 s at 500; the down leg
    // starts from rest, and its last point is the start.
    let longer = at_500.duration_s as f64 - at_1000.duration_s as f64;
    assert!((longer - 19.8).abs() < 0.001, "{longer}");
    // By hand: the silence 10, the arming 1.5, the zero before 8; up, 2,200 ÷ 2,000 + 19,800 ÷
    // 2,000 = 11 s of ramps, 2 settles, 2 dwells, 41 s; the turn 19.8 + 8 and a coast from
    // 2,200; down, 2,200 ÷ 2,000 = 1.1 s, a settle and a dwell, 16.1 s; the zero after 8 and a
    // coast from 2,200; the silence after 13.
    let coasts_seconds = 2.0 * 0.33 * 22.0f64.log2();
    let by_hand_seconds =
        10.0 + 1.5 + 8.0 + 41.0 + (19.8 + 8.0) + 16.1 + 8.0 + coasts_seconds + 13.0;
    assert!(
        (at_1000.duration_s as f64 - by_hand_seconds).abs() < 0.001,
        "{} s against {by_hand_seconds} s worked by hand",
        at_1000.duration_s
    );
}

/// **No zero at the turn** (`top_turn_zero=no`): the example's turn costs nothing of its own,
/// and its down leg's first ramp comes from the top, 14,000 down to 13,500 RPM at 1,000 RPM/s,
/// instead of from rest. Worked by hand against the example's table above: the turn's 11 s down
/// to the start, its 8 s and its coast from 3,000 RPM go, and so does the down leg's 6.75 s
/// climb from rest, while 0.5 s of ramp down comes in -- 25.25 s and one coast fewer, 405.1 s.
/// The WAV files are the same, a zero recording nothing; the telemetry follows the duration.
#[test]
fn with_no_zero_at_the_turn_the_plan_counts_no_turn() {
    let with = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    let mut setup = fixtures::the_100_mm_example();
    setup.top_turn_zero = false;
    let without = plan::plan(&setup, &fixtures::calibrated(), true).unwrap();
    let coast_seconds = 0.33 * 30.0f64.log2();
    let by_hand_seconds = 10.0
        + 1.5
        + 8.0
        + 187.0
        + (0.5 + 10.0 * 1.0 + 11.0 * 5.0 + 11.0 * 10.0)
        + (0.5 + 8.0)
        + coast_seconds
        + 3.0
        + 10.0;
    assert!(
        (without.duration_s as f64 - by_hand_seconds).abs() < 0.001,
        "{} s against {by_hand_seconds} s worked by hand",
        without.duration_s
    );
    let saved = with.duration_s as f64 - without.duration_s as f64;
    assert!((saved - (25.25 + coast_seconds)).abs() < 0.001, "{saved}");
    assert_eq!(
        (without.up_points, without.down_points),
        (with.up_points, with.down_points)
    );
    assert_eq!(without.wav_bytes, with.wav_bytes);
    assert_eq!(
        without.telemetry_bytes,
        (by_hand_seconds * 2000.0).round() as u64
    );
    assert!(without.bytes() < with.bytes());
}

/// **A sweep whose down leg has no point has no turn**, whatever `top_turn_zero` says: the up leg
/// comes down to the zero after, its one zero, so the plan is the same either way -- the up leg,
/// its end from the top to the start, and that zero.
#[test]
fn a_sweep_with_no_down_leg_plans_one_zero_either_way() {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 3000.0;
    let with = plan::plan(&setup, &fixtures::calibrated(), true).unwrap();
    assert_eq!((with.up_points, with.down_points), (1, 0));
    setup.top_turn_zero = false;
    let without = plan::plan(&setup, &fixtures::calibrated(), true).unwrap();
    assert_eq!(with, without);
    // By hand: the silence 10, the arming 1.5, the zero before 8; up, 3,000 ÷ 2,000 = 1.5 s of
    // ramp, a settle and a dwell, 16.5 s; the top is the start, so the zero after is 8 and a
    // coast from 3,000; the silence after 13.
    let by_hand_seconds = 10.0 + 1.5 + 8.0 + 16.5 + 8.0 + 0.33 * 30.0f64.log2() + 13.0;
    assert!(
        (with.duration_s as f64 - by_hand_seconds).abs() < 0.001,
        "{} s against {by_hand_seconds} s worked by hand",
        with.duration_s
    );
}

/// **With telemetry at 2 kB/s**: 432.0 s add 863,977 bytes, and the example comes to
/// 112,675,177 bytes, 112.7 MB.
#[test]
fn the_example_with_telemetry_is_112_7_mb() {
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    let telemetry_by_hand = (planned.duration_s as f64 * 2000.0).round() as u64;
    assert!(telemetry_by_hand.abs_diff(planned.telemetry_bytes) <= 1);
    assert_eq!(planned.telemetry_bytes, 863_977);
    assert_eq!(planned.bytes(), 111_811_200 + 863_977);
    assert_eq!(planned.bytes(), 112_675_177);
    assert_eq!(to_a_tenth(planned.megabytes()), 112.7);
    assert_eq!(planned.megabytes().round(), 113.0);
}

/// **Fewer microphones, no vibration**: the files shrink with them, the duration does not move.
#[test]
fn fewer_microphones_and_no_vibration_make_fewer_bytes() {
    let example = fixtures::the_100_mm_example();
    let all = plan::plan(&example, &fixtures::calibrated(), true).unwrap();

    let one = plan::plan(&example, &with_microphones(&[Position::Bottom]), false).unwrap();
    assert_eq!(one.wav_bytes, 25 * 1_440_512);
    assert_eq!(one.wav_bytes, 36_012_800);
    assert_eq!(one.duration_s, all.duration_s);

    let three_without_vibration = plan::plan(&example, &fixtures::calibrated(), false).unwrap();
    assert_eq!(three_without_vibration.wav_bytes, 25 * 4_321_536);

    let vibration_alone = plan::plan(&example, &with_microphones(&[]), true).unwrap();
    assert_eq!(vibration_alone.wav_bytes, 25 * 150_912);
}

/// **Two sweeps**: twice the dwells, one silence, one arming, one zero before and one silence
/// after; each sweep its own legs, turn and zero after.
#[test]
fn a_second_sweep_adds_its_legs_and_zeros_but_no_silence() {
    let one_sweep = fixtures::the_100_mm_example();
    let two_sweeps = experiment::Setup {
        sweeps: 2,
        ..fixtures::the_100_mm_example()
    };
    let once = plan::plan(&one_sweep, &fixtures::calibrated(), true).unwrap();
    let twice = plan::plan(&two_sweeps, &fixtures::calibrated(), true).unwrap();
    assert_eq!(twice.dwells(), 46);
    assert_eq!(twice.wav_bytes, 48 * 4_472_448);
    // The silence, the arming, the zero before and the silence after, 10 + 1.5 + 8 + 13 =
    // 32.5 s, are counted once.
    let one_sweep_seconds = once.duration_s - 32.5;
    assert!((twice.duration_s - (32.5 + 2.0 * one_sweep_seconds)).abs() < 0.01);
}

/// **The 64 MB margin**: Start needs the experiment's bytes and 64,000,000 more.
#[test]
fn start_needs_the_experiment_and_64_mb_more() {
    assert_eq!(MARGIN_BYTES, 64_000_000);
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    assert_eq!(planned.needed_bytes(), planned.bytes() + 64_000_000);
    assert_eq!(planned.needed_bytes(), 176_675_177);
}

/// **A leg of over 60 points makes no plan**, as `points::legs` refuses it.
#[test]
fn a_leg_of_over_60_points_makes_no_plan() {
    let too_fine = experiment::Setup {
        points: experiment::PointNumbers {
            step_up_rpm: 100.0,
            ..fixtures::the_100_mm_example().points
        },
        ..fixtures::the_100_mm_example()
    };
    assert_eq!(
        plan::plan(&too_fine, &fixtures::calibrated(), true),
        Err(TooManyPoints {
            leg: Leg::Up,
            at_least: 61,
        })
    );
}

/// **`remaining_s`**: before any point, the plan's own estimate -- its whole duration at the
/// start; after, the points to come at the mean time a point has taken.
#[test]
fn remaining_s_counts_the_points_to_come_at_the_mean_time_a_point_has_taken() {
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .unwrap();
    // At the start, all 23 to come: the plan's duration, 432 s.
    assert_eq!(plan::remaining_s(&planned, 23, 0, 0), 432);
    // Five points done in 100 s, 20 s each: 18 to come take 360 s.
    assert_eq!(plan::remaining_s(&planned, 18, 5, 100_000_000), 360);
    // Slower points stretch it: 5 in 150 s, 30 s each.
    assert_eq!(plan::remaining_s(&planned, 18, 5, 150_000_000), 540);
    // None to come.
    assert_eq!(plan::remaining_s(&planned, 0, 23, 400_000_000), 0);
    // A time from before the first point counts as none.
    assert_eq!(plan::remaining_s(&planned, 10, 2, -5), 0);
}

/// **A plan without dwells** gives no time left rather than a division by zero.
#[test]
fn a_plan_without_dwells_has_no_time_left() {
    let empty = Plan {
        up_points: 0,
        down_points: 0,
        sweeps: 1,
        wav_bytes: 0,
        telemetry_bytes: 0,
        duration_s: 0.0,
    };
    assert_eq!(empty.dwells(), 0);
    assert_eq!(plan::remaining_s(&empty, 5, 0, 0), 0);
}

/// **plan.rs's interface, held still** (tests/types.rs says how): size, duration, time left.
#[test]
fn plan_keeps_its_signatures() {
    use experiment::plan::{self, Plan};
    use experiment::points::TooManyPoints;
    use experiment::{RunParameters, Setup};
    let _: [u64; 5] = [
        plan::WAV_HEADER_BYTES,
        plan::AUDIO_BYTES_PER_SECOND,
        plan::VIBRATION_BYTES_PER_SECOND,
        plan::TELEMETRY_BYTES_PER_SECOND,
        plan::MARGIN_BYTES,
    ];
    let _: u64 = plan::BYTES_PER_MEGABYTE;
    let _: [f32; 4] = [
        plan::SETTLE_ESTIMATE_S,
        plan::STILL_S,
        plan::ZERO_S,
        plan::AFTER_DISARM_S,
    ];
    let _: fn(&Setup, &RunParameters, bool) -> Result<Plan, TooManyPoints> = plan::plan;
    let _: fn(u32, usize, bool) -> u64 = plan::recording_bytes;
    let _: fn(&Plan, u32, u32, i64) -> u32 = plan::remaining_s;
    let _: fn(&Plan) -> u64 = Plan::bytes;
    let _: fn(&Plan) -> u64 = Plan::needed_bytes;
    let _: fn(&Plan) -> f32 = Plan::megabytes;
    let _: fn(&Plan) -> f32 = Plan::minutes;
    let _: fn(&Plan) -> u32 = Plan::dwells;
    let _ = Plan {
        up_points: 12usize,
        down_points: 11usize,
        sweeps: 1u32,
        wav_bytes: 107_338_752u64,
        telemetry_bytes: 780_000u64,
        duration_s: 390f32,
    };
}
