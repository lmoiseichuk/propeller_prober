//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The watch** (protocol.md, "The watch"): the median and the
//! median absolute deviation; the running median the dwell's samples move; no band narrower than
//! six robust standard deviations; a 48 % thrust drop over two samples fires with its signed
//! excursion and one sample does not; sound 10 dB up for 200 ms at two of three microphones fires,
//! at one of three does not, at the only one kept does; speed 5 % and at least 150 RPM off its set
//! point for 50 ms, and at an unsettled point off the settle's median instead; power 12 % and at
//! least its floor, 1 W, so that the motor alone's scatter stops nothing, the band the larger of
//! the two either side of 8.3 W; thrust 15 % and at least its floor, 0.1 g, so that a dry run's
//! load cell noise -- replayed from the stand's own -- stops nothing; vibration twice an axis's
//! median and at least 1 g above it for 0.5 s fires, naming the axis, the first when two hold
//! together, and one wild block, two raised blocks across a gap, a block timed before the arming,
//! a rise under the floor or a fall does not, nor is a fall ever the nearest rule; the seed from the
//! settle's last 2 s; thrust off in a baseline and a threshold of 0 off; each rule's largest
//! excursion as a share of its band, and the nearest rule.
//!
//! **Every test settles for 5 s, from 10 s to 15 s, and dwells from 15 s**: the seed is then the
//! samples timed after 13 s, the settle's last 2 s.

mod fixtures;

use experiment::watch::{self, Watch};
use experiment::{
    Axis, Fired, Kind, Microphone, Position, RunParameters, SoundBlock, SpeedSample,
    VibrationBlock, WatchRule,
};

/// When the settle begins, and when the dwell does.
const SETTLE_US: i64 = 10_000_000;
const DWELL_US: i64 = 15_000_000;

/// The HX711's period: 10 samples a second.
const CELL_PERIOD_US: i64 = 100_000;

/// The INA226's: a result every 67.7 ms, about 68.
const INA226_PERIOD_US: i64 = 68_000;

/// The telemetry line's, 50 ms by default, and a sound block's.
const LINE_PERIOD_US: i64 = 50_000;

/// **A share to the precision it is kept in**, `f32`.
fn about(actual: Option<f32>, expected: f32) -> bool {
    match actual {
        Some(actual) => (actual - expected).abs() <= 1e-5 * expected.abs().max(1.0),
        None => false,
    }
}

/// **A watch settling**, from [`SETTLE_US`], with the fixtures' parameters or others.
fn settling(parameters: &RunParameters, kind: Kind) -> Watch {
    let mut watch = Watch::new(parameters, kind);
    watch.settling(SETTLE_US);
    watch
}

/// **Thrust every 100 ms** from `first_us` to `last_us`, each `thrust_g`: nothing fires.
fn thrust_steady(watch: &mut Watch, first_us: i64, last_us: i64, thrust_g: f64) {
    let mut time_us = first_us;
    while time_us <= last_us {
        assert_eq!(watch.thrust(time_us, thrust_g), None, "thrust at {time_us}");
        time_us += CELL_PERIOD_US;
    }
}

/// **Power every 68 ms**, each `power_w`: nothing fires.
fn power_steady(watch: &mut Watch, first_us: i64, last_us: i64, power_w: f64) {
    let mut time_us = first_us;
    while time_us <= last_us {
        assert_eq!(watch.power(time_us, power_w), None, "power at {time_us}");
        time_us += INA226_PERIOD_US;
    }
}

/// A microphone's 50 ms block ending at `time_us`.
fn block(position: Position, time_us: i64, level_db: f32) -> SoundBlock {
    SoundBlock {
        position,
        time_us,
        level_db,
    }
}

/// **A block every 50 ms from each microphone**, each at its level: nothing fires.
fn sound_steady(watch: &mut Watch, levels: &[(Position, f32)], first_us: i64, last_us: i64) {
    let mut time_us = first_us;
    while time_us <= last_us {
        for &(position, level_db) in levels {
            let answer = watch.sound(&block(position, time_us, level_db));
            assert_eq!(answer, None, "{position:?} at {time_us}");
        }
        time_us += LINE_PERIOD_US;
    }
}

/// A speed sample behind 50 good replies.
fn speed_at(time_us: i64, rpm: f32) -> SpeedSample {
    SpeedSample {
        time_us,
        rpm,
        weight: 50,
    }
}

/// **A speed sample every `period_us`**, each `rpm`: nothing fires.
fn speed_steady(watch: &mut Watch, first_us: i64, last_us: i64, period_us: i64, rpm: f32) {
    let mut time_us = first_us;
    while time_us <= last_us {
        assert_eq!(watch.speed(&speed_at(time_us, rpm)), None, "at {time_us}");
        time_us += period_us;
    }
}

/// A vibration block ending at `time_us`, each axis's level in mg.
fn vibration_block(time_us: i64, levels_mg: [f32; 3]) -> VibrationBlock {
    VibrationBlock { time_us, levels_mg }
}

/// **A vibration block every 50 ms**, each at `levels_mg`: nothing fires.
fn vibration_steady(watch: &mut Watch, first_us: i64, last_us: i64, levels_mg: [f32; 3]) {
    let mut time_us = first_us;
    while time_us <= last_us {
        let answer = watch.vibration(&vibration_block(time_us, levels_mg));
        assert_eq!(answer, None, "vibration at {time_us}");
        time_us += LINE_PERIOD_US;
    }
}

/// The motor alone at 18,700 RPM on the stand: x 1.4 g, y 5.3 g, z 1.0 g RMS.
const MOTOR_ALONE_MG: [f32; 3] = [1_400.0, 5_300.0, 1_000.0];

/// The protocol's numbers are the module's.
#[test]
fn the_numbers_are_protocol_md_s() {
    assert_eq!(watch::SEED_US, 2_000_000);
    assert_eq!(watch::ROBUST_FACTOR, 1.4826);
    assert_eq!(watch::BAND_DEVIATIONS, 6.0);
    assert_eq!(watch::SPEED_FLOOR_RPM, 150.0);
    assert_eq!(watch::THRUST_SAMPLES, 2);
    assert_eq!(watch::POWER_RESULTS, 2);
    assert_eq!(watch::SOUND_MICROPHONES, 2);
    assert_eq!(watch::SOUND_BLOCK_US, 50_000);
    assert_eq!(watch::VIBRATION_HOLD_US, 500_000);
    assert_eq!(experiment::vibration::BLOCK_US, 50_000);
}

/// **The median and the median absolute deviation**: the middle value, or the mean of the middle
/// two; the median of the distances from it. One wild value moves neither, which is why the
/// watch reads them: 1, 1, 2, 2, 4, 6, 9 has a median of 2 and distances 1, 1, 0, 0, 2, 4, 7,
/// whose median is 1.
#[test]
fn the_median_and_the_median_absolute_deviation() {
    assert_eq!(watch::median(&[]), None);
    assert_eq!(watch::median(&[3.0]), Some(3.0));
    assert_eq!(watch::median(&[5.0, 1.0, 3.0]), Some(3.0));
    assert_eq!(watch::median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
    assert_eq!(watch::median(&[50.0, 50.0, 50.0, 50.0, 0.0]), Some(50.0));
    assert_eq!(watch::median_absolute_deviation(&[]), None);
    assert_eq!(
        watch::median_absolute_deviation(&[1.0, 1.0, 2.0, 2.0, 4.0, 6.0, 9.0]),
        Some(1.0)
    );
    assert_eq!(
        watch::median_absolute_deviation(&[7.0, 7.0, 7.0]),
        Some(0.0)
    );
    assert_eq!(
        watch::median_absolute_deviation(&[50.0, 50.0, 50.0, 50.0, 0.0]),
        Some(0.0)
    );
}

/// **A 48 % thrust drop over two samples fires**, with its signed excursion: 50 g through the
/// settle, then 26 g twice. The first is not enough; the second fires 200 ms after the last
/// sample inside the band, the seed's last, and the stop line's value is `-48.0`. **A rule fires
/// once**: the watch is then no longer armed, and the coast that follows fires nothing.
#[test]
fn a_48_percent_thrust_drop_over_two_samples_fires() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    assert!(watch.armed());
    assert_eq!(watch.thrust(DWELL_US + 100_000, 26.0), None);
    let fired = watch.thrust(DWELL_US + 200_000, 26.0);
    assert_eq!(
        fired,
        Some(Fired {
            rule: WatchRule::Thrust,
            excursion: -48.0,
            over_us: 200_000,
            time_us: DWELL_US + 200_000,
            axis: None,
        })
    );
    // `if let` takes the value out of the `Some` that the assertion above has just checked.
    if let Some(fired) = fired {
        assert_eq!(watch::stop_value(&fired), "-48.0");
    }
    assert!(!watch.armed());
    assert_eq!(watch.thrust(DWELL_US + 300_000, 0.0), None);
    assert_eq!(watch.thrust(DWELL_US + 400_000, 0.0), None);
    // The excursions stay as they were when it fired: 24 g below a 7.5 g band, −3.2 of it.
    assert!(about(watch.disarm().thrust, -3.2));
}

/// **One sample out of the band does not fire**: 26 g, then 50 g again, then 26 g. The point's
/// largest excursion is kept all the same, for points.csv.
#[test]
fn one_thrust_sample_out_of_the_band_does_not_fire() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 26.0), None);
    assert_eq!(watch.thrust(DWELL_US + 200_000, 50.0), None);
    assert_eq!(watch.thrust(DWELL_US + 300_000, 26.0), None);
    assert!(watch.armed());
    assert!(about(watch.excursions().thrust, -3.2));
}

/// **No band is narrower than six robust standard deviations**: a settle scattered between 9 and
/// 11 g has a median of 10 g and a median absolute deviation of 1 g. ±15 % would be 1.5 g; six
/// robust deviations, 6 × 1.4826 × 1 = 8.8956 g, are the band. 12 g, 20 % over, is well inside
/// it, at 2 ÷ 8.8956 of it; 0 g twice, 10 g and more below the median, fires, at −100 %.
#[test]
fn no_band_is_narrower_than_six_robust_deviations() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    let mut time_us = SETTLE_US + CELL_PERIOD_US;
    let mut high = false;
    while time_us <= DWELL_US {
        let thrust_g = match high {
            true => 11.0,
            false => 9.0,
        };
        assert_eq!(watch.thrust(time_us, thrust_g), None);
        high = !high;
        time_us += CELL_PERIOD_US;
    }
    watch.arm(DWELL_US, 5_000.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 12.0), None);
    let band_g = 6.0 * 1.4826 * 1.0;
    assert!(about(watch.excursions().thrust, (2.0 / band_g) as f32));
    assert_eq!(watch.thrust(DWELL_US + 200_000, 0.0), None);
    let fired = watch
        .thrust(DWELL_US + 300_000, 0.0)
        .expect("past the band twice");
    assert_eq!(fired.rule, WatchRule::Thrust);
    assert_eq!(fired.excursion, -100.0);
}

/// **The median runs with the dwell**: seeded at 50 g, a dwell that sits at 56 g, 12 % up and
/// inside the band, outnumbers the seed after 21 samples, and the median is then 56 g. 62 g is
/// 24 % over the seed's median but 10.7 % over the running one: it fires nothing.
#[test]
fn the_running_median_follows_the_dwell() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    thrust_steady(&mut watch, DWELL_US + 100_000, DWELL_US + 2_100_000, 56.0);
    assert_eq!(watch.thrust(DWELL_US + 2_200_000, 62.0), None);
    assert_eq!(watch.thrust(DWELL_US + 2_300_000, 62.0), None);
    assert!(watch.armed());
}

/// **The seed is the settle's last 2 s**: 3 s at 100 g, then 2 s at 50 g. Only the 50 g seed the
/// median, so 50 g in the dwell is exactly on it. Over the whole settle, 30 samples of 100 g to
/// 20 of 50, the median would be 100 g and 50 g a 50 % drop, which would fire. A sample from
/// before the settle began is not part of it.
#[test]
fn the_seed_is_the_settle_s_last_2_s() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    assert_eq!(watch.thrust(SETTLE_US - 100_000, 0.0), None);
    thrust_steady(
        &mut watch,
        SETTLE_US + CELL_PERIOD_US,
        SETTLE_US + 3_000_000,
        100.0,
    );
    thrust_steady(&mut watch, SETTLE_US + 3_100_000, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 50.0), None);
    assert_eq!(watch.thrust(DWELL_US + 200_000, 50.0), None);
    assert!(watch.armed());
    assert_eq!(watch.excursions().thrust, Some(0.0));
}

/// **A new settle forgets the last point**: the seed of the point before does not reach into the
/// next one's medians.
#[test]
fn a_new_settle_forgets_the_last_point() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    thrust_steady(&mut watch, DWELL_US + 100_000, DWELL_US + 10_000_000, 50.0);
    watch.disarm();
    // The next point lifts 80 g: compared with the last point's 50 g it would be 60 % up.
    let next_settle_us = DWELL_US + 11_000_000;
    let next_dwell_us = next_settle_us + 5_000_000;
    watch.settling(next_settle_us);
    thrust_steady(
        &mut watch,
        next_settle_us + CELL_PERIOD_US,
        next_dwell_us,
        80.0,
    );
    watch.arm(next_dwell_us, 14_000.0, true);
    assert_eq!(watch.thrust(next_dwell_us + 100_000, 80.0), None);
    assert_eq!(watch.thrust(next_dwell_us + 200_000, 80.0), None);
    assert_eq!(watch.excursions().thrust, Some(0.0));
}

/// **Power: ±12 % for two results**: 10 W through the settle, then 8.5 W, 15 % down, twice.
#[test]
fn power_twelve_percent_off_for_two_results_fires() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    power_steady(&mut watch, SETTLE_US + INA226_PERIOD_US, DWELL_US, 10.0);
    watch.arm(DWELL_US, 13_000.0, true);
    // 11.2 W is 12 % up, on the edge: inside.
    assert_eq!(watch.power(DWELL_US + 68_000, 11.2), None);
    assert_eq!(watch.power(DWELL_US + 136_000, 8.5), None);
    let fired = watch
        .power(DWELL_US + 204_000, 8.5)
        .expect("two results past 12 %");
    assert_eq!(fired.rule, WatchRule::Power);
    assert!(
        (fired.excursion - -15.0).abs() < 1e-4,
        "{}",
        fired.excursion
    );
    assert_eq!(fired.over_us, 136_000);
}

/// **Power's floor, 1 W: the motor alone's scatter stops nothing**. At 2 W, a baseline's level,
/// two results 0.6 W up -- +30 %, as the bench's +27 % at 2.28 W, which stopped a baseline on
/// 12 % alone -- are inside: 0.6 W of a 1 W band, +0.6 as points.csv and the status line give
/// it. Two results 1.1 W up, past both the floor and 12 %, fire with their +55 %.
#[test]
fn power_s_floor_lets_the_motor_alone_s_scatter_pass() {
    assert_eq!(fixtures::calibrated().watch_power_floor_w, 1.0);
    let mut watch = settling(&fixtures::calibrated(), Kind::Baseline);
    power_steady(&mut watch, SETTLE_US + INA226_PERIOD_US, DWELL_US, 2.0);
    watch.arm(DWELL_US, 12_700.0, true);
    assert_eq!(watch.power(DWELL_US + 68_000, 2.6), None);
    assert_eq!(watch.power(DWELL_US + 136_000, 2.6), None);
    assert!(about(watch.excursions().power, 0.6));
    let nearest = watch.nearest().expect("armed, with a power share");
    assert_eq!(nearest.rule, WatchRule::Power);
    assert!(about(Some(nearest.percent), 60.0));
    // On the floor's edge: inside, as on the percentage's.
    assert_eq!(watch.power(DWELL_US + 204_000, 3.0), None);
    assert_eq!(watch.power(DWELL_US + 272_000, 3.1), None);
    let fired = watch
        .power(DWELL_US + 340_000, 3.1)
        .expect("two results past 1 W and 12 %");
    assert_eq!(fired.rule, WatchRule::Power);
    assert!((fired.excursion - 55.0).abs() < 1e-3, "{}", fired.excursion);
}

/// **Both the floor and the percentage must be passed**: at 4 W, 0.9 W is 22.5 %, past 12 % but
/// not past 1 W, and fires nothing; 1.05 W, past both, fires. At 10 W, 12 % is 1.2 W and the
/// floor no longer counts: 1.1 W, past the floor but 11 %, fires nothing, as it did before.
#[test]
fn power_needs_both_its_floor_and_its_percentage_passed() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    power_steady(&mut watch, SETTLE_US + INA226_PERIOD_US, DWELL_US, 4.0);
    watch.arm(DWELL_US, 6_000.0, true);
    assert_eq!(watch.power(DWELL_US + 68_000, 4.9), None);
    assert_eq!(watch.power(DWELL_US + 136_000, 4.9), None);
    assert_eq!(watch.power(DWELL_US + 204_000, 5.05), None);
    let fired = watch
        .power(DWELL_US + 272_000, 5.05)
        .expect("two results past 1 W and 12 %");
    assert!(
        (fired.excursion - 26.25).abs() < 1e-3,
        "{}",
        fired.excursion
    );

    let mut above_the_floor = settling(&fixtures::calibrated(), Kind::Propeller);
    power_steady(
        &mut above_the_floor,
        SETTLE_US + INA226_PERIOD_US,
        DWELL_US,
        10.0,
    );
    above_the_floor.arm(DWELL_US, 13_000.0, true);
    power_steady(
        &mut above_the_floor,
        DWELL_US + 68_000,
        DWELL_US + 680_000,
        11.1,
    );
    assert!(about(above_the_floor.excursions().power, 1.1 / 1.2));
}

/// **The band is the larger of the floor and the percentage, right up to where they cross**, at
/// 8.3 W: at 6 W, 12 % is 0.72 W, under the 1 W floor, so two results 0.9 W up (+15 %) fire
/// nothing; at 9 W, 12 % is 1.08 W, over it, so two results 1.05 W up (+11.7 %) fire nothing
/// either, and two 1.2 W up (+13.3 %) fire.
#[test]
fn power_s_band_is_the_larger_of_its_floor_and_its_percentage() {
    let mut below = settling(&fixtures::calibrated(), Kind::Propeller);
    power_steady(&mut below, SETTLE_US + INA226_PERIOD_US, DWELL_US, 6.0);
    below.arm(DWELL_US, 9_000.0, true);
    assert_eq!(below.power(DWELL_US + 68_000, 6.9), None);
    assert_eq!(below.power(DWELL_US + 136_000, 6.9), None);
    assert!(about(below.excursions().power, 0.9));

    let mut above = settling(&fixtures::calibrated(), Kind::Propeller);
    power_steady(&mut above, SETTLE_US + INA226_PERIOD_US, DWELL_US, 9.0);
    above.arm(DWELL_US, 12_000.0, true);
    assert_eq!(above.power(DWELL_US + 68_000, 10.05), None);
    assert_eq!(above.power(DWELL_US + 136_000, 10.05), None);
    assert_eq!(above.power(DWELL_US + 204_000, 10.2), None);
    let fired = above
        .power(DWELL_US + 272_000, 10.2)
        .expect("two results past 12 % of 9 W");
    assert_eq!(fired.rule, WatchRule::Power);
}

/// **A floor of 0 leaves the percentage alone**: the baseline's stop comes back, 0.6 W at 2 W
/// firing at +30 %, as the 12 % band alone judged it.
#[test]
fn a_power_floor_of_0_leaves_the_percentage_alone() {
    let parameters = RunParameters {
        watch_power_floor_w: 0.0,
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Baseline);
    power_steady(&mut watch, SETTLE_US + INA226_PERIOD_US, DWELL_US, 2.0);
    watch.arm(DWELL_US, 12_700.0, true);
    assert_eq!(watch.power(DWELL_US + 68_000, 2.6), None);
    let fired = watch
        .power(DWELL_US + 136_000, 2.6)
        .expect("two results past 12 %");
    assert!((fired.excursion - 30.0).abs() < 1e-3, "{}", fired.excursion);
}

/// **Power's floor is power's alone**: thrust keeps its 15 %, whatever `watch_power_floor_w`
/// says -- at 4 g, 1 g down is 25 %, past 0.6 g and past thrust's own 0.1 g floor, and fires on
/// the second sample.
#[test]
fn thrust_takes_power_s_floor_not() {
    let parameters = RunParameters {
        watch_power_floor_w: 5.0,
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 4.0);
    watch.arm(DWELL_US, 3_000.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 3.0), None);
    let fired = watch
        .thrust(DWELL_US + 200_000, 3.0)
        .expect("two samples past 15 %");
    assert_eq!(fired.rule, WatchRule::Thrust);
    assert!(
        (fired.excursion - -25.0).abs() < 1e-3,
        "{}",
        fired.excursion
    );
}

/// **The dry dwell through a propeller's watch** with `floor_g`: whether the thrust rule fired,
/// and its largest share of the band.
fn replay_the_dry_dwell(floor_g: f32) -> (Option<Fired>, f32) {
    let parameters = RunParameters {
        watch_thrust_floor_g: floor_g,
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Propeller);
    let mut time_us = DWELL_US - fixtures::DRY_PERIOD_US * fixtures::DRY_SEED.len() as i64;
    for tenths_of_mg in fixtures::DRY_SEED {
        assert_eq!(watch.thrust(time_us, tenths_of_mg as f64 / 10_000.0), None);
        time_us += fixtures::DRY_PERIOD_US;
    }
    watch.arm(DWELL_US, 12_700.0, true);
    let mut fired = None;
    for tenths_of_mg in fixtures::DRY_DWELL {
        time_us += fixtures::DRY_PERIOD_US;
        if let Some(found) = watch.thrust(time_us, tenths_of_mg as f64 / 10_000.0) {
            fired = Some(found);
            break;
        }
    }
    let largest = match watch.excursions().thrust {
        Some(share) => share.abs(),
        None => panic!("the thrust rule judged nothing"),
    };
    (fired, largest)
}

/// **A dry run's noise stops nothing at thrust's floor**: the stand's noisiest dry dwell, replayed,
/// reaches past its band with no floor -- a sample over six robust deviations of the samples
/// before it, one sample from a stop on noise, as a propeller's dry run was stopped at "thrust
/// fell 8,757 %" with the motor never driven -- and at the default 0.1 g floor stays under a
/// tenth of the band.
#[test]
fn thrust_s_floor_lets_a_dry_run_s_noise_pass() {
    assert_eq!(RunParameters::default().watch_thrust_floor_g, 0.1);
    let (_, largest) = replay_the_dry_dwell(0.0);
    assert!(largest > 1.0, "{largest}");
    let (fired, largest) = replay_the_dry_dwell(0.1);
    assert_eq!(fired, None);
    assert!(largest < 0.1, "{largest}");
}

/// **Thrust needs both its floor and its percentage passed**: at 0.5 g, 15 % is 0.075 g and the
/// floor 0.1 g, so 0.09 g down twice (18 %) fires nothing, and 0.15 g down twice (30 %) fires; with
/// the floor at 0 the 18 % fires, as before the floor.
#[test]
fn thrust_needs_both_its_floor_and_its_percentage_passed() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 0.5);
    watch.arm(DWELL_US, 2_200.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 0.41), None);
    assert_eq!(watch.thrust(DWELL_US + 200_000, 0.41), None);
    assert!(about(watch.excursions().thrust, -0.9));
    assert_eq!(watch.thrust(DWELL_US + 300_000, 0.35), None);
    let fired = watch
        .thrust(DWELL_US + 400_000, 0.35)
        .expect("two samples past the floor");
    assert!(
        (fired.excursion - -30.0).abs() < 1e-3,
        "{}",
        fired.excursion
    );

    let parameters = RunParameters {
        watch_thrust_floor_g: 0.0,
        ..fixtures::calibrated()
    };
    let mut no_floor = settling(&parameters, Kind::Propeller);
    thrust_steady(&mut no_floor, SETTLE_US + CELL_PERIOD_US, DWELL_US, 0.5);
    no_floor.arm(DWELL_US, 2_200.0, true);
    assert_eq!(no_floor.thrust(DWELL_US + 100_000, 0.41), None);
    assert!(no_floor.thrust(DWELL_US + 200_000, 0.41).is_some());
}

/// **A doubling of vibration held 0.5 s fires**, on its axis: the motor alone's 5.3 g on y through
/// the settle, then 12.72 g, +140 %, past its 5.3 g band, for ten blocks. The ninth, 0.45 s, is not
/// enough; the tenth fires, `+140.0`, 0.5 s after the seed's last block, naming y.
#[test]
fn a_doubling_of_vibration_held_half_a_second_fires() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    let rising = [1_400.0, 12_720.0, 1_000.0];
    for block in 1..10 {
        let time_us = DWELL_US + block * LINE_PERIOD_US;
        assert_eq!(
            watch.vibration(&vibration_block(time_us, rising)),
            None,
            "block {block}"
        );
    }
    let time_us = DWELL_US + 500_000;
    let fired = watch
        .vibration(&vibration_block(time_us, rising))
        .expect("0.5 s past the band");
    assert_eq!(fired.rule, WatchRule::Vibration);
    assert_eq!(fired.axis, Some(Axis::Y));
    assert_eq!(fired.over_us, 500_000);
    assert_eq!(fired.time_us, time_us);
    assert!(
        (fired.excursion - 140.0).abs() < 1e-3,
        "{}",
        fired.excursion
    );
    assert_eq!(watch::stop_value(&fired), "+140.0");
    // A rule fires once: the watch is no longer armed.
    assert!(!watch.armed());
    assert_eq!(
        watch.vibration(&vibration_block(time_us + LINE_PERIOD_US, rising)),
        None
    );
    assert!(about(watch.excursions().vibration, 7_420.0 / 5_300.0));
}

/// **0.45 s, a block back inside, then 0.45 s again fires nothing**: the run outside the band
/// starts again from the block that falls back, as a speed's or a sound's does.
#[test]
fn a_rise_broken_before_half_a_second_does_not_fire() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    let rising = [1_400.0, 12_720.0, 1_000.0];
    let mut time_us = DWELL_US;
    for _ in 0..2 {
        for _ in 0..9 {
            time_us += LINE_PERIOD_US;
            assert_eq!(watch.vibration(&vibration_block(time_us, rising)), None);
        }
        time_us += LINE_PERIOD_US;
        assert_eq!(
            watch.vibration(&vibration_block(time_us, MOTOR_ALONE_MG)),
            None
        );
    }
    assert!(watch.armed());
}

/// **One wild sample never fires the vibration rule**: it raises the one 50 ms block it is in --
/// a sample of -16 g among 94 adds about 1.7 g RMS to a still axis -- and the rule needs ten
/// blocks running. Here the block reads 16 g on x, far past its band, and the next falls back.
#[test]
fn one_wild_block_does_not_fire() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    vibration_steady(
        &mut watch,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 2_000_000,
        MOTOR_ALONE_MG,
    );
    let wild = [16_000.0, 5_300.0, 1_000.0];
    let time_us = DWELL_US + 2_050_000;
    assert_eq!(watch.vibration(&vibration_block(time_us, wild)), None);
    vibration_steady(
        &mut watch,
        time_us + LINE_PERIOD_US,
        time_us + 3_000_000,
        MOTOR_ALONE_MG,
    );
    assert!(watch.armed());
    // Its excursion is kept, as a share of x's band: 14.6 g over a 1.4 g median, past it.
    match watch.excursions().vibration {
        Some(share) => assert!(share > 1.0, "{share}"),
        None => panic!("no vibration excursion"),
    }
}

/// **A gap breaks the hold**: two raised blocks with none between them for 0.45 s -- the stream
/// begun again, or the main loop away longer than the blocks kept -- are two blocks, not 0.55 s
/// running, and fire nothing: one wild sample on each side of a gap never stops a run. The run
/// begins again at the block after the gap, and fires once ten blocks have run from it.
#[test]
fn two_raised_blocks_across_a_gap_do_not_fire() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    let wild = [16_000.0, 5_300.0, 1_000.0];
    let first_us = DWELL_US + LINE_PERIOD_US;
    assert_eq!(watch.vibration(&vibration_block(first_us, wild)), None);
    let second_us = first_us + 10 * LINE_PERIOD_US;
    assert_eq!(watch.vibration(&vibration_block(second_us, wild)), None);
    assert!(watch.armed());
    // Eight more blocks after the second, 0.45 s from its start, still hold nothing; the ninth,
    // the run's tenth, fires 0.5 s from the second's start.
    let mut time_us = second_us;
    for _ in 0..8 {
        time_us += LINE_PERIOD_US;
        assert_eq!(watch.vibration(&vibration_block(time_us, wild)), None);
    }
    time_us += LINE_PERIOD_US;
    let fired = watch
        .vibration(&vibration_block(time_us, wild))
        .expect("ten blocks running after the gap");
    assert_eq!(fired.axis, Some(Axis::X));
    assert_eq!(fired.over_us, time_us - DWELL_US);
}

/// **A block timed before the arming is not judged**, though it comes after it: the main loop
/// takes the tower's blocks a pass at a time, so one that closed in the settle may come in the
/// pass that arms. Ten raised blocks timed in the settle's last 0.5 s, handed over after the
/// arming, fire nothing and leave no excursion; the dwell's own blocks are judged as ever.
#[test]
fn blocks_timed_before_the_arming_are_not_judged() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US - 550_000,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    let rising = [1_400.0, 12_720.0, 1_000.0];
    for block in 0..10 {
        let time_us = DWELL_US - 500_000 + block * LINE_PERIOD_US;
        assert_eq!(watch.vibration(&vibration_block(time_us, rising)), None);
    }
    assert!(watch.armed());
    assert_eq!(watch.excursions().vibration, None);
    let first_us = DWELL_US + LINE_PERIOD_US;
    assert_eq!(
        watch.vibration(&vibration_block(first_us, MOTOR_ALONE_MG)),
        None
    );
    assert!(about(watch.excursions().vibration, 0.0));
}

/// **Two axes holding in the same block: the first, in x, y, z order, is named**, with its own
/// excursion: x from 1.4 g to 3.5 g, +150 %, 2.1 g over its 1.4 g band, and y from 5.3 g to
/// 12.72 g, +140 %, both for 0.5 s.
#[test]
fn two_axes_holding_together_name_the_first() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    let rising = [3_500.0, 12_720.0, 1_000.0];
    let mut time_us = DWELL_US;
    for _ in 0..9 {
        time_us += LINE_PERIOD_US;
        assert_eq!(watch.vibration(&vibration_block(time_us, rising)), None);
    }
    time_us += LINE_PERIOD_US;
    let fired = watch
        .vibration(&vibration_block(time_us, rising))
        .expect("both axes 0.5 s past their bands");
    assert_eq!(fired.axis, Some(Axis::X));
    assert!(
        (fired.excursion - 150.0).abs() < 1e-3,
        "{}",
        fired.excursion
    );
}

/// **A fall of vibration is never the nearest rule**: every axis at a tenth of its median, 0.9 of
/// its band below it, is no nearer to firing than a level on its median, as the rule watches
/// upwards only; thrust at +0.5 of its band stays the nearest.
#[test]
fn a_fall_of_vibration_is_never_the_nearest_rule() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 53.75), None);
    let fallen = vibration_block(DWELL_US + 150_000, [140.0, 530.0, 100.0]);
    assert_eq!(watch.vibration(&fallen), None);
    assert!(about(watch.excursions().vibration, -0.9));
    let nearest = watch.nearest().expect("armed");
    assert_eq!(nearest.rule, WatchRule::Thrust);
    assert!(about(Some(nearest.percent), 50.0));
}

/// **The floor keeps a doubling of nothing from firing**: the motor alone at 2,200 RPM, 0.1 g on
/// y, rising to 0.9 g -- nine times its median, but 0.8 g above it, under the 1 g floor -- fires
/// nothing in a whole second; 1.2 g, 1.1 g above it, fires after 0.5 s. With the floor at 0 the
/// 0.9 g fires too.
#[test]
fn a_rise_under_the_floor_does_not_fire() {
    let low = [30.0, 100.0, 50.0];
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    vibration_steady(&mut watch, SETTLE_US + LINE_PERIOD_US, DWELL_US, low);
    watch.arm(DWELL_US, 2_200.0, true);
    vibration_steady(
        &mut watch,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 1_000_000,
        [30.0, 900.0, 50.0],
    );
    assert!(watch.armed());
    let mut fired = None;
    let mut time_us = DWELL_US + 1_000_000;
    while fired.is_none() && time_us < DWELL_US + 3_000_000 {
        time_us += LINE_PERIOD_US;
        fired = watch.vibration(&vibration_block(time_us, [30.0, 1_200.0, 50.0]));
    }
    match fired {
        Some(found) => {
            assert_eq!(found.axis, Some(Axis::Y));
            assert_eq!(found.over_us, 500_000);
        }
        None => panic!("1.1 g above the median for 2 s did not fire"),
    }

    let parameters = RunParameters {
        watch_vibration_floor_g: 0.0,
        ..fixtures::calibrated()
    };
    let mut no_floor = settling(&parameters, Kind::Propeller);
    vibration_steady(&mut no_floor, SETTLE_US + LINE_PERIOD_US, DWELL_US, low);
    no_floor.arm(DWELL_US, 2_200.0, true);
    let mut fired = None;
    let mut time_us = DWELL_US;
    while fired.is_none() && time_us < DWELL_US + 1_000_000 {
        time_us += LINE_PERIOD_US;
        fired = no_floor.vibration(&vibration_block(time_us, [30.0, 900.0, 50.0]));
    }
    assert!(fired.is_some(), "no floor: a ninefold rise did not fire");
}

/// **Vibration is watched upwards only**: every axis falling to a tenth of its level for 2 s -- a
/// propeller that stopped shaking the stand -- fires nothing, its excursion below zero. With the
/// band at 100 % a fall could never pass it, a level being no less than 0; at 50 % and a 0.5 g
/// floor, the fall is past the band on every axis, which a rule watched both ways would fire on.
#[test]
fn a_fall_of_vibration_does_not_fire() {
    let parameters = RunParameters {
        watch_vibration_percent: 50.0,
        watch_vibration_floor_g: 0.5,
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Propeller);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    vibration_steady(
        &mut watch,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 2_000_000,
        [140.0, 530.0, 100.0],
    );
    assert!(watch.armed());
    match watch.excursions().vibration {
        Some(share) => assert!(share < -1.0, "{share}"),
        None => panic!("no vibration excursion"),
    }
}

/// **The vibration rule's share, its nearest, and 0 turning it off**: y at 9.275 g over a 5.3 g
/// median is 3.975 g of a 5.3 g band, +0.75, the highest axis's, and the nearest rule with thrust
/// steady; with `watch_vibration_percent` 0 nothing is judged and no excursion is kept.
#[test]
fn vibration_s_share_its_nearest_and_0_off() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    vibration_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    watch.arm(DWELL_US, 18_700.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 50.0), None);
    let block = vibration_block(DWELL_US + 50_000, [1_400.0, 9_275.0, 1_000.0]);
    assert_eq!(watch.vibration(&block), None);
    assert!(about(watch.excursions().vibration, 0.75));
    let nearest = watch.nearest().expect("armed");
    assert_eq!(nearest.rule, WatchRule::Vibration);
    assert!(about(Some(nearest.percent), 75.0));
    assert!(about(watch.disarm().vibration, 0.75));

    let parameters = RunParameters {
        watch_vibration_percent: 0.0,
        ..fixtures::calibrated()
    };
    let mut off = settling(&parameters, Kind::Propeller);
    vibration_steady(
        &mut off,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        MOTOR_ALONE_MG,
    );
    off.arm(DWELL_US, 18_700.0, true);
    vibration_steady(
        &mut off,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 2_000_000,
        [16_000.0, 16_000.0, 16_000.0],
    );
    assert!(off.armed());
    assert_eq!(off.excursions().vibration, None);
}

/// **Sound 10 dB up for 200 ms at two of three microphones fires.** The top and the plane both
/// rise 11 dB over their medians, the bottom stays. At the top's fourth block its run has lasted
/// 200 ms but the plane's only 150; the plane's fourth fires, `+11.0` dB.
#[test]
fn sound_at_two_of_three_microphones_fires() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    let quiet = [
        (Position::Top, 60.0),
        (Position::Plane, 62.0),
        (Position::Bottom, 58.0),
    ];
    sound_steady(&mut watch, &quiet, SETTLE_US + LINE_PERIOD_US, DWELL_US);
    watch.arm(DWELL_US, 13_000.0, true);
    for count in 1..=3 {
        let time_us = DWELL_US + count * LINE_PERIOD_US;
        assert_eq!(watch.sound(&block(Position::Top, time_us, 71.0)), None);
        assert_eq!(watch.sound(&block(Position::Plane, time_us, 73.0)), None);
        assert_eq!(watch.sound(&block(Position::Bottom, time_us, 58.0)), None);
    }
    let time_us = DWELL_US + 200_000;
    assert_eq!(watch.sound(&block(Position::Top, time_us, 71.0)), None);
    let fired = watch.sound(&block(Position::Plane, time_us, 73.0));
    assert_eq!(
        fired,
        Some(Fired {
            rule: WatchRule::Sound,
            excursion: 11.0,
            over_us: 200_000,
            time_us,
            axis: None,
        })
    );
    if let Some(fired) = fired {
        assert_eq!(watch::stop_value(&fired), "+11.0");
    }
}

/// **At one of three it does not**: the top alone 11 dB up for half a second. And a rise of
/// exactly 10 dB at all three is on the band's edge, inside it.
#[test]
fn sound_at_one_of_three_microphones_does_not_fire() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    let quiet = [
        (Position::Top, 60.0),
        (Position::Plane, 62.0),
        (Position::Bottom, 58.0),
    ];
    sound_steady(&mut watch, &quiet, SETTLE_US + LINE_PERIOD_US, DWELL_US);
    watch.arm(DWELL_US, 13_000.0, true);
    let rattle = [
        (Position::Top, 71.0),
        (Position::Plane, 62.0),
        (Position::Bottom, 58.0),
    ];
    sound_steady(
        &mut watch,
        &rattle,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 500_000,
    );
    let edge = [
        (Position::Top, 70.0),
        (Position::Plane, 72.0),
        (Position::Bottom, 68.0),
    ];
    sound_steady(&mut watch, &edge, DWELL_US + 550_000, DWELL_US + 1_000_000);
    assert!(watch.armed());
    // The highest of the microphones: the top's 11 dB over a 10 dB band.
    assert!(about(watch.excursions().sound, 1.1));
}

/// **Two microphones at once, not one after the other**: the top rattles for 200 ms and its
/// blocks then stop coming, as from a bus whose thread has died; the plane rises later for as
/// long. The top's last block is more than one block old by then, so it no longer counts, and
/// the plane alone is one of three.
#[test]
fn a_microphone_whose_blocks_stopped_no_longer_counts() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    let quiet = [
        (Position::Top, 60.0),
        (Position::Plane, 62.0),
        (Position::Bottom, 58.0),
    ];
    sound_steady(&mut watch, &quiet, SETTLE_US + LINE_PERIOD_US, DWELL_US);
    watch.arm(DWELL_US, 13_000.0, true);
    let top_rattles = [
        (Position::Top, 71.0),
        (Position::Plane, 62.0),
        (Position::Bottom, 58.0),
    ];
    sound_steady(
        &mut watch,
        &top_rattles,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 200_000,
    );
    let plane_rattles = [(Position::Plane, 73.0), (Position::Bottom, 58.0)];
    sound_steady(
        &mut watch,
        &plane_rattles,
        DWELL_US + 250_000,
        DWELL_US + 600_000,
    );
    assert!(watch.armed());
}

/// **At the only microphone kept it does**: the plane and the bottom silent through the silence
/// are left out, and the top alone, 11 dB up for 200 ms, fires. Their blocks are not
/// watched at all.
#[test]
fn sound_at_the_only_microphone_kept_fires() {
    let mut watch = Watch::new(&fixtures::calibrated(), Kind::Propeller);
    watch.leave_out(Position::Plane);
    watch.leave_out(Position::Bottom);
    watch.settling(SETTLE_US);
    let quiet = [
        (Position::Top, 60.0),
        (Position::Plane, 0.0),
        (Position::Bottom, 0.0),
    ];
    sound_steady(&mut watch, &quiet, SETTLE_US + LINE_PERIOD_US, DWELL_US);
    watch.arm(DWELL_US, 13_000.0, true);
    let rattle = [
        (Position::Top, 71.0),
        (Position::Plane, 90.0),
        (Position::Bottom, 90.0),
    ];
    sound_steady(
        &mut watch,
        &rattle,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 150_000,
    );
    let fired = watch
        .sound(&block(Position::Top, DWELL_US + 200_000, 71.0))
        .expect("the only one kept held 200 ms");
    assert_eq!(fired.rule, WatchRule::Sound);
    assert_eq!(fired.excursion, 11.0);
}

/// **A run recording one microphone** watches it alone, as the bench's single bottom microphone:
/// the parameters' `microphones` name it, and it is the only one kept.
#[test]
fn a_run_with_one_microphone_watches_it_alone() {
    let parameters = RunParameters {
        microphones: vec![Microphone {
            position: Position::Bottom,
            offset_db: 0.0,
        }],
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Propeller);
    sound_steady(
        &mut watch,
        &[(Position::Bottom, 55.0)],
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
    );
    watch.arm(DWELL_US, 13_000.0, true);
    sound_steady(
        &mut watch,
        &[(Position::Bottom, 66.0)],
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 150_000,
    );
    let fired = watch.sound(&block(Position::Bottom, DWELL_US + 200_000, 66.0));
    assert!(fired.is_some());
}

/// **Speed: ±5 % of the set point for 50 ms**: at 10,000 RPM the band is 500 RPM, wider than the
/// 150 RPM floor. 10,500 is on its edge, inside; 10,600 is 6 % over, and one line, which covers
/// the 50 ms before it at the default period, fires.
#[test]
fn speed_five_percent_off_its_set_point_for_50_ms_fires() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    speed_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        LINE_PERIOD_US,
        10_000.0,
    );
    watch.arm(DWELL_US, 10_000.0, true);
    assert_eq!(watch.speed(&speed_at(DWELL_US + 50_000, 10_500.0)), None);
    let fired = watch.speed(&speed_at(DWELL_US + 100_000, 10_600.0));
    assert_eq!(
        fired,
        Some(Fired {
            rule: WatchRule::Speed,
            excursion: 6.0,
            over_us: 50_000,
            time_us: DWELL_US + 100_000,
            axis: None,
        })
    );
}

/// **At least 150 RPM**: at 2,000 RPM, 5 % is only 100 RPM, so the band is 150. 2,140, 7 % over,
/// is inside; 1,849, 151 RPM under, fires.
#[test]
fn speed_s_band_is_at_least_150_rpm() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    speed_steady(
        &mut watch,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        LINE_PERIOD_US,
        2000.0,
    );
    watch.arm(DWELL_US, 2000.0, true);
    assert_eq!(watch.speed(&speed_at(DWELL_US + 50_000, 2140.0)), None);
    assert_eq!(watch.speed(&speed_at(DWELL_US + 100_000, 2150.0)), None);
    let fired = watch
        .speed(&speed_at(DWELL_US + 150_000, 1849.0))
        .expect("151 RPM under");
    assert!(
        (fired.excursion - -7.55).abs() < 1e-4,
        "{}",
        fired.excursion
    );
}

/// **"For 50 ms" is time, not lines**: at a 25 ms telemetry period one line out of the band
/// covers only 25 ms, and the second fires.
#[test]
fn speed_must_hold_50_ms_at_a_shorter_period() {
    let parameters = RunParameters {
        telemetry_period_ms: 25,
        ..fixtures::calibrated()
    };
    let mut watch = settling(&parameters, Kind::Propeller);
    speed_steady(&mut watch, SETTLE_US + 25_000, DWELL_US, 25_000, 10_000.0);
    watch.arm(DWELL_US, 10_000.0, true);
    assert_eq!(watch.speed(&speed_at(DWELL_US + 25_000, 11_000.0)), None);
    let fired = watch
        .speed(&speed_at(DWELL_US + 50_000, 11_000.0))
        .expect("50 ms out of the band");
    assert_eq!(fired.excursion, 10.0);
    assert_eq!(fired.over_us, 50_000);
}

/// **At an unsettled point the speed is compared with the settle's median**: the throttle
/// ceiling holds 9,000 RPM, 10 % short of a 10,000 RPM set point. Taken as unsettled, the dwell
/// watches 9,000 and a little about it; taken as settled, the same speed stops the run.
#[test]
fn an_unsettled_point_compares_speed_with_the_settle_s_median() {
    let mut unsettled = settling(&fixtures::calibrated(), Kind::Propeller);
    speed_steady(
        &mut unsettled,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        LINE_PERIOD_US,
        9000.0,
    );
    unsettled.arm(DWELL_US, 10_000.0, false);
    speed_steady(
        &mut unsettled,
        DWELL_US + LINE_PERIOD_US,
        DWELL_US + 1_000_000,
        LINE_PERIOD_US,
        9000.0,
    );
    assert_eq!(
        unsettled.speed(&speed_at(DWELL_US + 1_050_000, 9200.0)),
        None
    );
    assert!(unsettled.armed());

    let mut settled = settling(&fixtures::calibrated(), Kind::Propeller);
    speed_steady(
        &mut settled,
        SETTLE_US + LINE_PERIOD_US,
        DWELL_US,
        LINE_PERIOD_US,
        9000.0,
    );
    settled.arm(DWELL_US, 10_000.0, true);
    let fired = settled
        .speed(&speed_at(DWELL_US + LINE_PERIOD_US, 9000.0))
        .expect("10 % short of the set point");
    assert_eq!(fired.excursion, -10.0);
}

/// **Thrust is off in a baseline**, where nothing lifts, and **a threshold of 0 turns a rule
/// off**: neither fires, and neither has an excursion for points.csv.
#[test]
fn thrust_off_in_a_baseline_and_a_zero_threshold_off() {
    let mut baseline = settling(&fixtures::calibrated(), Kind::Baseline);
    thrust_steady(&mut baseline, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    baseline.arm(DWELL_US, 13_000.0, true);
    thrust_steady(&mut baseline, DWELL_US + 100_000, DWELL_US + 500_000, 0.0);
    assert!(baseline.armed());
    assert_eq!(baseline.excursions().thrust, None);

    let parameters = RunParameters {
        watch_power_percent: 0.0,
        ..fixtures::calibrated()
    };
    let mut no_power = settling(&parameters, Kind::Propeller);
    power_steady(&mut no_power, SETTLE_US + INA226_PERIOD_US, DWELL_US, 10.0);
    no_power.arm(DWELL_US, 13_000.0, true);
    power_steady(&mut no_power, DWELL_US + 68_000, DWELL_US + 680_000, 1.0);
    assert!(no_power.armed());
    assert_eq!(no_power.excursions().power, None);
}

/// **Each rule's excursion as a share of its band, and the nearest rule**: thrust 53.75 g over a
/// 50 g median is 3.75 g of a 7.5 g band, +0.5; power 9.16 W under a 10 W median is 0.84 W of a
/// 1.2 W band, −0.7, so power is the nearest, at −70 %. The largest excursion is kept by size and
/// sign; the nearest is the latest samples'. Disarmed, there is no nearest rule.
#[test]
fn the_excursion_as_a_share_of_the_band_and_the_nearest_rule() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    assert_eq!(watch.nearest(), None);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    power_steady(&mut watch, SETTLE_US + INA226_PERIOD_US, DWELL_US, 10.0);
    watch.arm(DWELL_US, 13_000.0, true);
    assert_eq!(watch.nearest(), None);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 53.75), None);
    let nearest = watch.nearest().expect("armed, with a thrust share");
    assert_eq!(nearest.rule, WatchRule::Thrust);
    assert!(about(Some(nearest.percent), 50.0));
    assert_eq!(watch.power(DWELL_US + 68_000, 9.16), None);
    let excursions = watch.excursions();
    assert!(about(excursions.thrust, 0.5));
    assert!(about(excursions.power, -0.7));
    assert_eq!(excursions.sound, None);
    assert_eq!(excursions.speed, None);
    let nearest = watch.nearest().expect("armed");
    assert_eq!(nearest.rule, WatchRule::Power);
    assert!(about(Some(nearest.percent), -70.0));
    // Power back on its median: thrust, still at +0.5, is the nearest now, while the power's
    // largest excursion stays −0.7.
    assert_eq!(watch.power(DWELL_US + 136_000, 10.0), None);
    assert_eq!(watch.nearest().expect("armed").rule, WatchRule::Thrust);
    let at_the_end = watch.disarm();
    assert!(about(at_the_end.power, -0.7));
    assert!(about(at_the_end.thrust, 0.5));
    assert!(!watch.armed());
    assert_eq!(watch.nearest(), None);
}

/// **Disarmed, nothing is judged**: after the dwell, samples change no excursion and fire
/// nothing, until the next settle and arm.
#[test]
fn disarmed_nothing_is_judged() {
    let mut watch = settling(&fixtures::calibrated(), Kind::Propeller);
    thrust_steady(&mut watch, SETTLE_US + CELL_PERIOD_US, DWELL_US, 50.0);
    watch.arm(DWELL_US, 13_000.0, true);
    assert_eq!(watch.thrust(DWELL_US + 100_000, 50.0), None);
    watch.disarm();
    assert_eq!(watch.thrust(DWELL_US + 200_000, 0.0), None);
    assert_eq!(watch.thrust(DWELL_US + 300_000, 0.0), None);
    assert_eq!(watch.excursions().thrust, Some(0.0));
    // Nor before the first settle.
    let mut fresh = Watch::new(&fixtures::calibrated(), Kind::Propeller);
    assert_eq!(fresh.thrust(100_000, 0.0), None);
    assert!(!fresh.armed());
    assert_eq!(fresh.excursions().thrust, None);
}

/// **The stop line's value**: the excursion to a tenth, its sign always written.
#[test]
fn the_stop_line_s_value() {
    let fired = |rule, excursion| Fired {
        rule,
        excursion,
        over_us: 300_000,
        time_us: 1,
        axis: None,
    };
    assert_eq!(watch::stop_value(&fired(WatchRule::Thrust, -48.0)), "-48.0");
    assert_eq!(watch::stop_value(&fired(WatchRule::Sound, 10.44)), "+10.4");
    assert_eq!(watch::stop_value(&fired(WatchRule::Speed, 6.0)), "+6.0");
    assert_eq!(watch::stop_value(&fired(WatchRule::Power, -15.04)), "-15.0");
}

/// **watch.rs's interface, held still** (tests/types.rs says how): the five rules.
#[test]
fn watch_keeps_its_signatures() {
    use experiment::watch::{self, Nearest, Watch};
    use experiment::{
        Excursions, Fired, Kind, Position, RunParameters, SoundBlock, SpeedSample, VibrationBlock,
        WatchRule,
    };
    let _: i64 = watch::SEED_US;
    let _: i64 = watch::VIBRATION_HOLD_US;
    let _: [f64; 2] = [watch::ROBUST_FACTOR, watch::BAND_DEVIATIONS];
    let _: f32 = watch::SPEED_FLOOR_RPM;
    let _: [u32; 2] = [watch::THRUST_SAMPLES, watch::POWER_RESULTS];
    let _: usize = watch::SOUND_MICROPHONES;
    let _: i64 = watch::SOUND_BLOCK_US;
    let _: fn(&RunParameters, Kind) -> Watch = Watch::new;
    let _: fn(&mut Watch, Position) = Watch::leave_out;
    let _: fn(&mut Watch, i64) = Watch::settling;
    let _: fn(&mut Watch, i64, f32, bool) = Watch::arm;
    let _: fn(&mut Watch) -> Excursions = Watch::disarm;
    let _: fn(&Watch) -> bool = Watch::armed;
    let _: fn(&mut Watch, i64, f64) -> Option<Fired> = Watch::thrust;
    let _: fn(&mut Watch, i64, f64) -> Option<Fired> = Watch::power;
    let _: fn(&mut Watch, &SoundBlock) -> Option<Fired> = Watch::sound;
    let _: fn(&mut Watch, &SpeedSample) -> Option<Fired> = Watch::speed;
    let _: fn(&mut Watch, &VibrationBlock) -> Option<Fired> = Watch::vibration;
    let _: fn(&Watch) -> Excursions = Watch::excursions;
    let _: fn(&Watch) -> Option<Nearest> = Watch::nearest;
    let _: fn(&Fired) -> String = watch::stop_value;
    let _: fn(&[f64]) -> Option<f64> = watch::median;
    let _: fn(&[f64]) -> Option<f64> = watch::median_absolute_deviation;
    let _ = Nearest {
        rule: WatchRule::Power,
        percent: 18f32,
    };
}
