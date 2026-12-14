//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The simulated motor** (src/plant.rs), for the tests and the dry run: it ramps as motor.rs's
//! speed loop does, at protocol.md's default 2,000 RPM/s up and 1,000 RPM/s down ("Parameters"),
//! stopping exactly on the target; its shaft trails the set point by a first-order lag; a target
//! of 0 or a stop coasts, halving the speed in about a third of a second ("A stop": 0.29-0.37 s),
//! and it then reads exactly 0, as AM32 does for a motor it is not turning; its noise is small and
//! the same for the same seed. Every number expected here is worked from those rules by hand.

use experiment::plant::{
    Plant, COAST_HALF_LIFE_US, LAG_US, NOISE_SHARE, REPLIES_PER_SAMPLE, STILL_BELOW_RPM,
};
use experiment::RunParameters;

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **A plant at rest at 0**, with protocol.md's default ramps.
fn a_plant(seed: u64) -> Plant {
    Plant::new(&RunParameters::default(), seed, 0)
}

/// **A plant driven at 8,000 RPM until it is steady**: the ramp takes 4 s at 2,000 RPM/s, and 2 s
/// more leave the lag's gap at 300 × e^(−2 ÷ 0.15) RPM, nothing.
fn steady_at_8000(seed: u64) -> Plant {
    let mut plant = a_plant(seed);
    plant.speed(8000.0);
    plant.advance(6 * SECOND_US);
    plant
}

/// Whether `speed` is `expected` within the plant's noise and `slack_rpm` more.
fn near(speed: f32, expected: f32, slack_rpm: f32) -> bool {
    (speed - expected).abs() <= expected * NOISE_SHARE + slack_rpm
}

/// **At rest it reads exactly 0**, each sample timed and weighted as a telemetry record's.
#[test]
fn at_rest_it_reads_exactly_zero() {
    let mut plant = a_plant(1);
    let sample = plant.advance(SECOND_US);
    assert_eq!(sample.rpm, 0.0);
    assert_eq!(sample.time_us, SECOND_US);
    assert_eq!(sample.weight, REPLIES_PER_SAMPLE);
    assert_eq!(plant.target_rpm(), 0.0);
    assert_eq!(plant.set_point_rpm(), 0.0);
    assert_eq!(plant.speed_rpm(), 0.0);
}

/// **The set point ramps at the parameters' rates and stops exactly on the target**: 2,000 RPM/s
/// up, so 8,000 RPM is reached 4 s after the order; then 1,000 RPM/s down, so 3,000 RPM 5 s after
/// the next.
#[test]
fn the_set_point_ramps_at_the_parameters_rates() {
    let mut plant = a_plant(1);
    plant.speed(8000.0);
    assert_eq!(plant.target_rpm(), 8000.0);
    plant.advance(SECOND_US);
    assert!(
        (plant.set_point_rpm() - 2000.0).abs() < 0.01,
        "{}",
        plant.set_point_rpm()
    );
    plant.advance(3 * SECOND_US + SECOND_US / 2);
    assert!(plant.set_point_rpm() < 8000.0);
    plant.advance(4 * SECOND_US);
    // Exactly the target: the sequence's ramp ends when the set point reaches it.
    assert_eq!(plant.set_point_rpm(), 8000.0);

    plant.speed(3000.0);
    plant.advance(5 * SECOND_US);
    assert!(
        (plant.set_point_rpm() - 7000.0).abs() < 0.01,
        "{}",
        plant.set_point_rpm()
    );
    plant.advance(9 * SECOND_US);
    assert_eq!(plant.set_point_rpm(), 3000.0);
}

/// **The shaft trails a ramp by the lag**: a first-order lag following a ramp of r RPM/s settles
/// r × τ behind it, 2,000 × 0.15 = 300 RPM, so 3 s into a climb the set point is at 6,000 and the
/// shaft near 5,700.
#[test]
fn the_shaft_trails_a_ramp_by_the_lag() {
    let mut plant = a_plant(1);
    plant.speed(14_000.0);
    let sample = plant.advance(3 * SECOND_US);
    assert!((plant.set_point_rpm() - 6000.0).abs() < 0.01);
    let behind_rpm = 2000.0 * LAG_US as f32 / SECOND_US as f32;
    assert_eq!(behind_rpm, 300.0);
    assert!(near(sample.rpm, 6000.0 - behind_rpm, 1.0), "{}", sample.rpm);
}

/// **It settles inside the settle test's band soon after the ramp**: half a second after the ramp
/// to 8,000 ends, the lag's 300 RPM have shrunk to 300 × e^(−0.5 ÷ 0.15), about 11 RPM, inside
/// ±0.5 % (40 RPM), so the settle test can pass.
#[test]
fn it_settles_inside_the_settle_band_soon_after_the_ramp() {
    let mut plant = a_plant(1);
    plant.speed(8000.0);
    plant.advance(4 * SECOND_US);
    assert_eq!(plant.set_point_rpm(), 8000.0);
    let sample = plant.advance(4 * SECOND_US + SECOND_US / 2);
    assert!(
        (sample.rpm - 8000.0).abs() < 8000.0 * 0.005,
        "{}",
        sample.rpm
    );
    assert!(near(
        sample.rpm,
        8000.0 - 300.0 * (-0.5f32 / 0.15).exp(),
        1.0
    ));
}

/// **A target of 0 coasts**: target and set point 0 at once, the speed halved in
/// [`COAST_HALF_LIFE_US`], 0.33 s, as protocol.md computes 0.29-0.37 s.
#[test]
fn a_target_of_zero_coasts_and_halves_the_speed() {
    let mut plant = steady_at_8000(1);
    assert!(near(plant.speed_rpm(), 8000.0, 0.5));
    plant.speed(0.0);
    assert_eq!(plant.target_rpm(), 0.0);
    assert_eq!(plant.set_point_rpm(), 0.0);
    let sample = plant.advance(6 * SECOND_US + COAST_HALF_LIFE_US);
    assert!(near(sample.rpm, 4000.0, 1.0), "{}", sample.rpm);
}

// **The half-life inside protocol.md's 0.29-0.37 s**, checked when the test is compiled: a
// `const` item is worked out by the compiler, and an `assert!` in it that fails is a compile
// error, so the check costs no test at all.
const _: () = assert!(COAST_HALF_LIFE_US >= 290_000 && COAST_HALF_LIFE_US <= 370_000);

/// **It reads exactly 0 once nearly still**: from 8,000 RPM the speed passes [`STILL_BELOW_RPM`]
/// after log₂(80) = 6.3 half-lives, 2.09 s: 148 RPM at 1.9 s, read; 79 RPM at 2.2 s, read as 0.
#[test]
fn a_coast_reads_exactly_zero_once_nearly_still() {
    let mut plant = steady_at_8000(1);
    plant.speed(0.0);
    let moving = plant.advance(6 * SECOND_US + 1_900_000);
    assert!(moving.rpm > STILL_BELOW_RPM, "{}", moving.rpm);
    let still = plant.advance(6 * SECOND_US + 2_200_000);
    assert_eq!(still.rpm, 0.0);
    let later = plant.advance(20 * SECOND_US);
    assert_eq!(later.rpm, 0.0);
    assert_eq!(plant.speed_rpm(), 0.0);
}

/// **A stop coasts as zero throttle does**: the same seed, the same readings.
#[test]
fn a_stop_coasts_as_zero_throttle_does() {
    let mut zeroed = steady_at_8000(7);
    let mut stopped = steady_at_8000(7);
    zeroed.speed(0.0);
    stopped.stop();
    assert_eq!(stopped.target_rpm(), 0.0);
    assert_eq!(stopped.set_point_rpm(), 0.0);
    for tenth in 1..=30 {
        let now_us = 6 * SECOND_US + tenth * SECOND_US / 10;
        assert_eq!(zeroed.advance(now_us).rpm, stopped.advance(now_us).rpm);
    }
}

/// **Its noise is small, varies, and is the same for the same seed**: within ±0.1 % of the
/// shaft's speed, never two readings in a row alike, and another seed another series.
#[test]
fn the_noise_is_small_and_the_same_for_the_same_seed() {
    let mut first = steady_at_8000(42);
    let mut again = steady_at_8000(42);
    let mut other = steady_at_8000(43);
    let mut readings = Vec::new();
    let mut differs = false;
    for millisecond in 1..=200 {
        let now_us = 6 * SECOND_US + millisecond * 1000;
        let reading = first.advance(now_us).rpm;
        assert!(near(reading, 8000.0, 0.5), "{reading}");
        assert_eq!(again.advance(now_us).rpm, reading);
        if other.advance(now_us).rpm != reading {
            differs = true;
        }
        readings.push(reading);
    }
    assert!(differs, "another seed gave the same series");
    for pair in readings.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
    // A seed of 0 works too: the generator does not stick at 0.
    let mut zero_seed = steady_at_8000(0);
    let a = zero_seed.advance(6 * SECOND_US + 1000).rpm;
    let b = zero_seed.advance(6 * SECOND_US + 2000).rpm;
    assert_ne!(a, b);
}

/// **A new target while coasting starts the set point at the shaft's speed**, as motor.rs does
/// when its loop takes over: no jump down to 0, nor back up to the old target.
#[test]
fn a_new_target_while_coasting_starts_from_the_shaft_speed() {
    let mut plant = steady_at_8000(1);
    plant.speed(0.0);
    plant.advance(6 * SECOND_US + COAST_HALF_LIFE_US);
    plant.speed(6000.0);
    assert!(
        near(plant.set_point_rpm(), 4000.0, 1.0),
        "{}",
        plant.set_point_rpm()
    );
    plant.advance(6 * SECOND_US + COAST_HALF_LIFE_US + SECOND_US / 2);
    assert!(
        near(plant.set_point_rpm(), 5000.0, 1.0),
        "{}",
        plant.set_point_rpm()
    );
    plant.advance(9 * SECOND_US);
    assert_eq!(plant.set_point_rpm(), 6000.0);
}

/// **The caller's pace does not change the motion**: advanced every millisecond or every 50 ms,
/// the shaft is where it is; only the noise's draws differ.
#[test]
fn the_callers_pace_does_not_change_the_motion() {
    let mut fine = a_plant(3);
    let mut coarse = a_plant(3);
    fine.speed(9000.0);
    coarse.speed(9000.0);
    let mut now_us = 0;
    while now_us < 8 * SECOND_US {
        now_us += 1000;
        let fine_rpm = fine.advance(now_us).rpm;
        if now_us % 50_000 == 0 {
            let coarse_rpm = coarse.advance(now_us).rpm;
            let slack = 2.0 * NOISE_SHARE * fine_rpm + 0.5;
            assert!(
                (fine_rpm - coarse_rpm).abs() <= slack,
                "{fine_rpm} {coarse_rpm}"
            );
            assert_eq!(fine.set_point_rpm(), coarse.set_point_rpm());
        }
    }
}

/// **The model never runs backwards**: a moment before the last moves nothing.
#[test]
fn an_earlier_moment_moves_nothing() {
    let mut plant = a_plant(1);
    plant.speed(8000.0);
    plant.advance(2 * SECOND_US);
    let set_point = plant.set_point_rpm();
    plant.advance(SECOND_US);
    assert_eq!(plant.set_point_rpm(), set_point);
}

/// **plant.rs's interface, held still** (tests/types.rs says how): the simulated motor.
#[test]
fn plant_keeps_its_signatures() {
    use experiment::plant::{self, Plant};
    use experiment::{RunParameters, SpeedSample};
    let _: [i64; 2] = [plant::LAG_US, plant::COAST_HALF_LIFE_US];
    let _: [f32; 2] = [plant::STILL_BELOW_RPM, plant::NOISE_SHARE];
    let _: u32 = plant::REPLIES_PER_SAMPLE;
    let _: fn(&RunParameters, u64, i64) -> Plant = Plant::new;
    let _: fn(&mut Plant, f32) = Plant::speed;
    let _: fn(&mut Plant) = Plant::stop;
    let _: fn(&mut Plant, i64) -> SpeedSample = Plant::advance;
    let _: fn(&Plant) -> f32 = Plant::target_rpm;
    let _: fn(&Plant) -> f32 = Plant::set_point_rpm;
    let _: fn(&Plant) -> f32 = Plant::speed_rpm;
}
