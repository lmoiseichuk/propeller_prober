//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The speed loop: its spin-up from rest, the hand-over and the loop** (protocol.md, "States",
//! the spin-up; "Limits", `no_rotation`), driven through [`SpeedLoop`] as motor.rs drives it --
//! entered from the open loop, then one pass a millisecond -- on the bench's own numbers: the
//! motor alone, 2,900 kv, 6 pole pairs, its lowest steady speed 1,800 RPM, the supply at 9.132 V,
//! `kp` 0.07, `ki` 0.5, the ramps 2,000 and 1,000 RPM/s. Each trace is the electrical RPM of the
//! `telemetry` lines the bench printed, a 50 ms mean each, from the pass the throttle rose: the
//! loop's failed start from rest, and AM32's starts at manual throttles 60, 100 and 140. The
//! spin-up holds one throttle while AM32 is in its open-loop start, never the loop's climb; it
//! hands over at the speed held, with no bump; a reply of no speed, none at all, or AM32's
//! open-loop speed is never taken for a start; and the loop then ramps and regulates as it always
//! did. A heavy propeller's starts, a printed toroid of 6 g on the same bench, add the ladder: AM32
//! gives a failed start up and tries again only after zero throttle, so an attempt judged failed --
//! its replies zero for 0.25 s after its first 0.25 s and since its last sign of turning, or no
//! speed held in 2 s and none holding then -- is followed by 0.3 s at zero throttle and the next, a
//! step higher, three in all and never past 252, then the stop with words that name them; after
//! `throttle`, 0.3 s at zero comes before the first attempt too. The toroid's own traces are
//! replayed through a model of AM32 that plays a start at each rise from zero, and motor.rs's
//! zero-reply rule and its limits, modelled here in motor.rs's order of a pass, leave the attempts'
//! zeros to the ladder and act in any attempt or pause.

use experiment::speed_loop::{
    self, FailedAttempt, Failure, LoopParameters, SpeedLoop, Step, ATTEMPTS,
};

/// The motor's lowest steady speed, config.json's `motor.lowest_steady_rpm` on the bench.
const LOWEST_STEADY_RPM: f32 = 1_800.0;

/// The motor's pole pairs: the replies' electrical RPM ÷ 6 is the speed in RPM.
const POLE_PAIRS: u32 = 6;

/// The speed cap the bench ran under.
const SPEED_CAP_RPM: u32 = 23_000;

/// The throttle ceiling: none below the top, as at the bench's 23,000 RPM cap.
const THROTTLE_MAX: u32 = 1_999;

/// The target of the bench's `speed rpm=3000`.
const TARGET_RPM: f32 = 3_000.0;

/// A pass of the main loop, about once a millisecond.
const PASS_US: i64 = 1_000;
const PASS_S: f32 = 0.001;

/// A telemetry line's period, 50 ms: the traces' step.
const LINE_US: i64 = 50_000;

/// **`feed_forward` as the bench's arming set it**: 1999 ÷ (kv × V), at 2,900 kv and the 9.132 V
/// the supply held at rest.
fn feed_forward() -> f32 {
    1999.0 / (2_900.0 * 9.132)
}

/// **The loop's parameters on the bench**: its feed-forward, `kp` 0.07, `ki` 0.5, the ramps'
/// defaults, the ceiling at the top.
fn bench() -> LoopParameters {
    LoopParameters {
        feed_forward: feed_forward(),
        kp: 0.07,
        ki: 0.5,
        ramp_up_rpm_per_s: 2_000.0,
        ramp_down_rpm_per_s: 1_000.0,
        throttle_max: THROTTLE_MAX,
    }
}

/// **`speed rpm=<target>` from rest on the bench**: the motor's latest reply at zero.
fn from_rest(target_rpm: f32) -> SpeedLoop {
    SpeedLoop::from_open_loop(
        Some(0.0),
        0,
        target_rpm,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    )
}

/// **The loop's failed start from rest**: `speed rpm=3000`, the throttle climbing 1, 14, 32, 50,
/// 65, 86, 115, 161, 197 with the set point; AM32's open-loop start at about 1,000 to 1,500
/// electrical RPM, lost at 248, then nothing but zeros until `no_rotation`. The first line's
/// mean holds one garbled reply, a period of a few µs.
const FAILED_START: [u32; 18] = [
    618_651, 1_375, 1_002, 1_107, 1_391, 1_573, 1_464, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// **Manual throttle 140 from rest**: out of AM32's open loop in under 0.1 s, then a steady
/// 10,300 to 10,500 electrical RPM, about 1,730 RPM.
const THROTTLE_140: [u32; 20] = [
    0, 4_167, 9_293, 10_039, 10_151, 10_490, 10_395, 10_474, 10_374, 10_297, 10_269, 10_442,
    10_345, 10_458, 10_428, 10_401, 10_372, 10_402, 10_309, 10_229,
];

/// **Manual throttle 100 from rest**: AM32's open loop for 0.3 s at about 1,400 electrical RPM,
/// a line with a garbled reply in it, then the climb to 6,000: the slowest clean start seen.
const THROTTLE_100: [u32; 24] = [
    602_089, 1_383, 1_389, 1_479, 1_425, 1_338, 11_048, 2_212, 2_989, 4_072, 4_719, 5_213, 5_026,
    5_217, 5_398, 5_512, 5_600, 5_692, 5_808, 5_874, 5_911, 5_911, 5_922, 6_003,
];

/// **Manual throttle 60 from rest**: AM32's open loop at about 1,300 electrical RPM for 2.45 s,
/// never leaving it, then zeros once AM32 gives up.
const THROTTLE_60: [u32; 52] = [
    604_108, 1_352, 1_210, 1_283, 1_274, 1_242, 1_292, 1_304, 1_303, 1_304, 1_305, 1_254, 1_279,
    1_300, 1_302, 1_302, 1_287, 1_247, 1_290, 1_303, 1_265, 1_243, 1_292, 1_302, 1_258, 1_268,
    1_298, 1_303, 1_295, 1_229, 1_265, 1_229, 1_431, 1_347, 1_277, 1_246, 1_260, 1_261, 1_296,
    1_302, 1_302, 1_302, 1_303, 1_305, 1_305, 1_304, 1_271, 1_291, 0, 0, 0, 0,
];

/// **The toroid at manual throttle 136 from rest**: AM32 turned it for about 0.25 s, near 1,300
/// electrical RPM and 113 mA, then gave the start up with 136 still held -- the line of 418 half
/// way -- and replied zero at the ESC's idle current, 24 mA.
const TOROID_136: [u32; 12] = [2_618, 1_086, 1_240, 1_295, 1_307, 418, 0, 0, 0, 0, 0, 0];

/// **The toroid at 136 again, after 2 s at zero throttle**: AM32 tried again, 0.35 s of replies
/// above zero -- a garbled line among them, 59,267, and one in the band, 9,700 -- and gave up
/// again.
const TOROID_136_AGAIN: [u32; 12] = [553, 1_042, 59_267, 9_700, 968, 1_027, 981, 0, 0, 0, 0, 0];

/// **The toroid at manual throttle 200 from rest, a start**: AM32's open loop for about 0.7 s,
/// scattered replies -- a garbled line, 133,873, and two single lines in the band, 12,147 and
/// 8,259 -- then a clean climb, in the band from 1.35 s.
const TOROID_200: [u32; 40] = [
    1_544, 3_481, 1_198, 12_147, 133_873, 1_364, 1_635, 1_471, 1_272, 975, 5_210, 8_259, 1_307,
    2_502, 2_155, 1_911, 2_044, 2_288, 2_323, 2_449, 2_698, 2_976, 3_376, 3_688, 4_138, 4_596,
    5_142, 5_536, 6_090, 6_599, 7_057, 7_509, 7_907, 8_238, 8_557, 8_858, 9_059, 9_285, 9_468,
    9_627,
];

/// **The speed in RPM at a moment of a trace**: its line's electrical RPM, held for the line's
/// 50 ms, over the pole pairs; the trace's last line held after its end.
fn trace_rpm(trace: &[u32], time_us: i64) -> f32 {
    let line = (time_us / LINE_US) as usize;
    let electrical_rpm = match trace.get(line) {
        Some(electrical_rpm) => *electrical_rpm,
        None => trace[trace.len() - 1],
    };
    electrical_rpm as f32 / POLE_PAIRS as f32
}

/// **One pass as a test sees it**: its time, what the loop answered, and the set point and the
/// spin-up after it.
#[derive(Clone, Copy, Debug)]
struct Pass {
    time_us: i64,
    step: Step,
    set_point_rpm: f32,
    spinning_up: bool,
}

/// **The loop run through a trace**, one pass a millisecond from 0 to `until_us`, each pass
/// given the speed `speed_at` answers for its time, until it gives up.
fn run(
    speed_loop: &mut SpeedLoop,
    target_rpm: f32,
    until_us: i64,
    speed_at: impl Fn(i64) -> Option<f32>,
) -> Vec<Pass> {
    let mut passes = Vec::new();
    let mut time_us = 0;
    while time_us <= until_us {
        let step = speed_loop.pass(time_us, speed_at(time_us), PASS_S, target_rpm, &bench());
        passes.push(Pass {
            time_us,
            step,
            set_point_rpm: speed_loop.set_point_rpm(),
            spinning_up: speed_loop.spinning_up(),
        });
        if let Step::GiveUp { .. } = step {
            break;
        }
        time_us += PASS_US;
    }
    passes
}

/// **The pass that handed the motor to the loop**: the first after which no spin-up is under
/// way; `None` if none did.
fn hand_over(passes: &[Pass]) -> Option<Pass> {
    for pass in passes {
        if !pass.spinning_up {
            return Some(*pass);
        }
    }
    None
}

/// **The passes while the spin-up was under way**, up to the hand-over or the end.
fn spinning(passes: &[Pass]) -> Vec<Pass> {
    let mut spinning = Vec::new();
    for pass in passes {
        if !pass.spinning_up {
            break;
        }
        spinning.push(*pass);
    }
    spinning
}

/// The throttle a pass sent; a test fails on any other step.
fn throttle_of(step: Step) -> u16 {
    match step {
        Step::Throttle { throttle, .. } => throttle,
        other => panic!("not a throttle: {other:?}"),
    }
}

/// **The throttle a pass sends**: a throttle as it is; a failed attempt's zero, which its pause
/// then holds; and the zero of the stop that a give-up is. `Keep` comes only after a hand-over,
/// with no fresh reply, and a test that meets it here fails.
fn sent(step: Step) -> u16 {
    match step {
        Step::Throttle { throttle, .. } => throttle,
        Step::AttemptFailed { .. } | Step::GiveUp { .. } => 0,
        Step::Keep => panic!("no throttle kept in a spin-up"),
    }
}

/// **The failed attempts of a run of passes**, in order, each with the pass that judged it.
fn failures(passes: &[Pass]) -> Vec<(i64, FailedAttempt)> {
    let mut failed = Vec::new();
    for pass in passes {
        match pass.step {
            Step::AttemptFailed {
                failed: attempt, ..
            }
            | Step::GiveUp {
                failed: attempt, ..
            } => failed.push((pass.time_us, attempt)),
            _ => {}
        }
    }
    failed
}

/// The module's numbers; the ladder at its longest, three attempts of 2 s and two pauses, 6.6 s.
#[test]
fn the_numbers_are_the_modules() {
    assert_eq!(speed_loop::FLOOR_SHARE, 0.5);
    assert_eq!(speed_loop::FLOOR_ELECTRICAL_RPM, 3_000.0);
    assert_eq!(speed_loop::CEILING_SHARE, 2.0);
    assert_eq!(speed_loop::HOLD_US, 100_000);
    assert_eq!(speed_loop::MEDIAN_OF, 5);
    assert_eq!(speed_loop::STILL_LIMIT_MS, 500);
    assert_eq!(speed_loop::STEP_SHARE, 0.5);
    assert_eq!(speed_loop::MAX_STEPS, 2);
    assert_eq!(ATTEMPTS, 3);
    assert_eq!(speed_loop::ATTEMPT_GRACE_US, 250_000);
    assert_eq!(speed_loop::GIVEN_UP_US, 250_000);
    assert_eq!(speed_loop::TURNING_RUN_US, 5_000);
    assert_eq!(speed_loop::ATTEMPT_US, 2_000_000);
    assert_eq!(speed_loop::PAUSE_US, 300_000);
    assert_eq!(speed_loop::LADDER_US, 6_600_000);
    assert_eq!(speed_loop::STEP_CEILING_THROTTLE, 252);
    assert_eq!(speed_loop::CLEARING_CROSSES, 1_000.0);
    assert_eq!(speed_loop::CROSSES_PER_ELECTRICAL_TURN, 6.0);
}

/// The public items with their exact types, so that a change to one stops this file from
/// compiling.
#[test]
fn the_interface() {
    let _: fn(Option<f32>, f32, u32) -> bool = speed_loop::needs_spin_up;
    let _: fn(f32, f32, u32) -> u16 = speed_loop::start_throttle;
    let _: fn(f32, u32) -> (f32, f32) = speed_loop::band;
    let _: fn(f32, f32, f32) -> bool = speed_loop::integrates;
    let _: fn(&SpeedLoop, u32) -> bool = SpeedLoop::still_too_long;
    let _: fn(u16, u32, u32) -> u16 = speed_loop::spin_up_throttle;
    let _: fn(FailedAttempt, u16) -> String = speed_loop::attempt_failed_words;
    let _: fn(FailedAttempt, [u16; ATTEMPTS]) -> String = speed_loop::gave_up_words;
    let _: fn() -> SpeedLoop = SpeedLoop::off;
    let _: fn(Option<f32>, u16, f32, f32, u32, u32) -> SpeedLoop = SpeedLoop::from_open_loop;
    let _: fn(&SpeedLoop) -> f32 = SpeedLoop::set_point_rpm;
    let _: fn(&SpeedLoop) -> bool = SpeedLoop::spinning_up;
    let _: fn(&mut SpeedLoop, i64, Option<f32>, f32, f32, &LoopParameters) -> Step =
        SpeedLoop::pass;
    let failed = FailedAttempt {
        attempt: 1,
        throttle: 136,
        ran_us: 500_000,
        turned_us: None,
        why: Failure::GivenUp,
    };
    let _: (usize, u16, i64, Option<i64>, Failure) = (
        failed.attempt,
        failed.throttle,
        failed.ran_us,
        failed.turned_us,
        failed.why,
    );
    match Step::Keep {
        Step::Throttle { throttle, limited } => {
            let _: (u16, bool) = (throttle, limited);
        }
        Step::Keep => {}
        Step::AttemptFailed {
            failed,
            next_throttle,
        } => {
            let _: (FailedAttempt, u16) = (failed, next_throttle);
        }
        Step::GiveUp {
            waited_ms,
            failed,
            throttles,
        } => {
            let _: (i64, FailedAttempt, [u16; ATTEMPTS]) = (waited_ms, failed, throttles);
        }
    }
    match Failure::GivenUp {
        Failure::GivenUp | Failure::NotHeld => {}
    }
    let off = SpeedLoop::off();
    assert_eq!(off.set_point_rpm(), 0.0);
    assert!(!off.spinning_up());
}

/// **The start throttle is `feed_forward` × the lowest steady speed**: 136 at the bench's
/// 9.132 V, between the 100 that started the motor and the 140 that held 1,795 RPM; 83 at 15 V,
/// the same voltage on the motor, 136 × 9.132 and 83 × 15 both about 1,245 throttle-volts. The
/// first pass from rest sends it.
#[test]
fn the_start_throttle_is_feed_forward_times_the_lowest_steady_speed() {
    assert_eq!(
        speed_loop::start_throttle(feed_forward(), LOWEST_STEADY_RPM, THROTTLE_MAX),
        136
    );
    let at_15_v = 1999.0 / (2_900.0 * 15.0);
    assert_eq!(
        speed_loop::start_throttle(at_15_v, LOWEST_STEADY_RPM, THROTTLE_MAX),
        83
    );
    let mut speed_loop = from_rest(TARGET_RPM);
    assert!(speed_loop.spinning_up());
    assert_eq!(speed_loop.set_point_rpm(), 0.0);
    assert_eq!(
        speed_loop.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench()),
        Step::Throttle {
            throttle: 136,
            limited: false
        }
    );
}

/// **The spin-up aims no higher than the target**: a lowest steady speed mistyped as 18,000
/// sends 226, `feed_forward` × the 3,000 target, never 1,359; a target of 1,500 under the lowest
/// steady speed starts at 113 and is held between 750 and 3,000 RPM, so that 1,450 RPM, about
/// where 113 turns the motor, hands over.
#[test]
fn the_spin_up_aims_no_higher_than_the_target() {
    let mut mistyped = SpeedLoop::from_open_loop(
        Some(0.0),
        0,
        TARGET_RPM,
        18_000.0,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert_eq!(
        throttle_of(mistyped.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench())),
        226
    );

    let mut slow = from_rest(1_500.0);
    assert_eq!(
        throttle_of(slow.pass(0, Some(0.0), PASS_S, 1_500.0, &bench())),
        113
    );
    assert_eq!(speed_loop::band(1_500.0, POLE_PAIRS), (750.0, 3_000.0));
    let mut slow = from_rest(1_500.0);
    let passes = run(&mut slow, 1_500.0, 1_000_000, |_| Some(1_450.0));
    for pass in spinning(&passes) {
        assert_eq!(throttle_of(pass.step), 113);
    }
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 100_000);
    assert_eq!(handed.set_point_rpm, 1_450.0);
}

/// **The start throttle stays under the ceiling and above zero**: a ceiling below it holds it
/// there; a `feed_forward` too small to round to a step, or not a number, still turns the motor
/// with 1, never 0, which no throttle at all would be.
#[test]
fn the_start_throttle_stays_between_1_and_the_ceiling() {
    assert_eq!(
        speed_loop::start_throttle(feed_forward(), LOWEST_STEADY_RPM, 120),
        120
    );
    assert_eq!(
        speed_loop::start_throttle(feed_forward(), LOWEST_STEADY_RPM, 0),
        1
    );
    assert_eq!(
        speed_loop::start_throttle(0.0001, LOWEST_STEADY_RPM, THROTTLE_MAX),
        1
    );
    assert_eq!(
        speed_loop::start_throttle(f32::NAN, LOWEST_STEADY_RPM, THROTTLE_MAX),
        1
    );
}

/// **The ceiling of every pass holds the spin-up**: an INA226 result that lowers `throttle_max`
/// to 120 mid-spin-up lowers the throttle at once, `throttle_limited`; the hand-over then takes
/// the 120 actually held, so that with the ceiling back at the top the loop's throttle at the
/// speed held is 120, not 136.
#[test]
fn the_ceiling_of_every_pass_holds_the_spin_up() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let mut low = bench();
    low.throttle_max = 120;
    assert_eq!(
        speed_loop.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench()),
        Step::Throttle {
            throttle: 136,
            limited: false
        }
    );
    let mut time_us = PASS_US;
    let mut step = speed_loop.pass(time_us, Some(1_700.0), PASS_S, TARGET_RPM, &low);
    assert_eq!(
        step,
        Step::Throttle {
            throttle: 120,
            limited: true
        }
    );
    // Bounded, so that a spin-up that never hands over fails the test rather than hanging it.
    while speed_loop.spinning_up() && time_us < 3_000_000 {
        time_us += PASS_US;
        step = speed_loop.pass(time_us, Some(1_700.0), PASS_S, TARGET_RPM, &low);
    }
    assert_eq!(time_us, 101_000);
    assert_eq!(
        step,
        Step::Throttle {
            throttle: 120,
            limited: true
        }
    );
    assert_eq!(speed_loop.set_point_rpm(), 1_700.0);
    // The motor at the set point, the ceiling back at the top: the loop asks the throttle held,
    // plus the ramp's first step's feed-forward, 0.15, and `kp` × that step, 0.14.
    let next = speed_loop.pass(
        time_us + PASS_US,
        Some(1_700.0),
        PASS_S,
        TARGET_RPM,
        &bench(),
    );
    assert_eq!(throttle_of(next), 120);
}

/// **A spin-up from the open loop is needed below the lowest steady speed**, with no speed
/// known, and above the speed cap: at rest, with no fresh reply, at the 1,703 RPM manual throttle
/// 140 held when the good run handed it to `speed`, and at AM32's garbled 30,000,000 electrical
/// RPM; not from the lowest steady speed to the cap, where the loop takes the motor at its speed.
#[test]
fn a_spin_up_is_needed_below_the_lowest_steady_speed_and_above_the_cap() {
    let needs = |rpm| speed_loop::needs_spin_up(rpm, LOWEST_STEADY_RPM, SPEED_CAP_RPM);
    assert!(needs(None));
    assert!(needs(Some(0.0)));
    assert!(needs(Some(10_222.0 / POLE_PAIRS as f32)));
    assert!(!needs(Some(1_800.0)));
    assert!(!needs(Some(3_000.0)));
    assert!(!needs(Some(23_000.0)));
    assert!(needs(Some(23_001.0)));
    assert!(needs(Some(30_000_000.0 / POLE_PAIRS as f32)));

    let turning = SpeedLoop::from_open_loop(
        Some(3_000.0),
        0,
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(!turning.spinning_up());
    assert_eq!(turning.set_point_rpm(), 3_000.0);
    let garbled = SpeedLoop::from_open_loop(
        Some(5_000_000.0),
        0,
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(garbled.spinning_up());
    assert_eq!(garbled.set_point_rpm(), 0.0);
    let unknown = SpeedLoop::from_open_loop(
        None,
        0,
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(unknown.spinning_up());
}

/// **The failing ramp cannot happen**: through the loop's failed start -- AM32's open loop at
/// 1,000 to 1,500 electrical RPM, the motor lost, its last reply above zero at 399 ms, then zeros
/// -- the spin-up sends 136 while AM32 reports a speed and for 0.25 s of zeros after, where the
/// loop climbed 1, 14, 32 ... 161 and wound up to 572; the attempt fails at 649 ms, and the trace's
/// zeros, replayed by the time alone, fail the next two at 204 and 252 after 0.5 s each, with
/// 0.3 s at zero throttle before each; nothing else is sent, the set point stays 0, no motor still
/// in AM32's open loop is handed to the loop, and the ladder gives up at 2,249 ms.
#[test]
fn the_failing_ramp_cannot_happen() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 10_000_000, |time_us| {
        Some(trace_rpm(&FAILED_START, time_us))
    });
    assert_eq!(passes.len(), 2_250);
    for pass in &passes {
        let throttle = match pass.time_us {
            0..=648_999 => 136,
            949_000..=1_448_999 => 204,
            1_749_000..=2_248_999 => 252,
            _ => 0,
        };
        assert_eq!(sent(pass.step), throttle, "at {} us", pass.time_us);
        assert_eq!(pass.set_point_rpm, 0.0);
        assert!(pass.spinning_up);
    }
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((
            time_us,
            failed.attempt,
            failed.throttle,
            failed.ran_us,
            failed.turned_us,
        ));
    }
    assert_eq!(
        judged,
        vec![
            (649_000, 1, 136, 649_000, Some(399_000)),
            (1_449_000, 2, 204, 500_000, None),
            (2_249_000, 3, 252, 500_000, None),
        ]
    );
    assert_eq!(
        passes[2_249].step,
        Step::GiveUp {
            waited_ms: 2_249,
            failed: FailedAttempt {
                attempt: 3,
                throttle: 252,
                ran_us: 500_000,
                turned_us: None,
                why: Failure::GivenUp,
            },
            throttles: [136, 204, 252],
        }
    );
}

/// **The good manual start, reproduced, with no bump**: the speeds manual throttle 140 gave from
/// rest, which the spin-up's 136 approaches. 9,293 electrical RPM at 100 ms is the first line in
/// the band, 900 to 3,600 RPM; held 100 ms, the loop takes over at 200 ms, its set point the
/// median of the last five replies, four of them the line's 10,039 and the newest the next
/// line's 10,151; its integral the start throttle less `feed_forward` × that. With the motor at
/// the set point the loop's throttle is the start throttle; on the trace itself, the motor 19 RPM
/// above the set point -- the trace's own 50 ms step -- it is 1 lower, and rises again as the set
/// point ramps.
#[test]
fn the_good_manual_start_hands_over_with_no_bump() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 200_000, |time_us| {
        Some(trace_rpm(&THROTTLE_140, time_us))
    });
    for pass in spinning(&passes) {
        assert_eq!(throttle_of(pass.step), 136);
    }
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 200_000);
    assert_eq!(throttle_of(handed.step), 136);
    let set_point_rpm = 10_039.0 / POLE_PAIRS as f32;
    assert_eq!(handed.set_point_rpm, set_point_rpm);

    // The motor at the set point, which the ramp's first step has moved on by 2 RPM: the
    // throttle held, plus that step's feed-forward, 0.15.
    let mut at_the_set_point = speed_loop.clone();
    let next = at_the_set_point.pass(
        201_000,
        Some(set_point_rpm + 2.0),
        PASS_S,
        TARGET_RPM,
        &bench(),
    );
    assert_eq!(throttle_of(next), 136);

    // On the trace: lower by kp × (the latest less the set point), 1, never under 130, and
    // above the start throttle 0.2 s on, as the set point ramps.
    let latest = 10_151.0 / POLE_PAIRS as f32;
    let next = speed_loop.pass(201_000, Some(latest), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(next), 135);
    let mut throttle = 135;
    for time_us in (202_000..=400_000).step_by(PASS_US as usize) {
        throttle = throttle_of(speed_loop.pass(
            time_us,
            Some(trace_rpm(&THROTTLE_140, time_us)),
            PASS_S,
            TARGET_RPM,
            &bench(),
        ));
        assert!(throttle >= 130, "at {time_us} us: {throttle}");
    }
    assert!(throttle > 136, "{throttle}");
}

/// **A garbled reply in the band at the hand-over does not set the set point**: a steady 1,700
/// RPM, and 3,500 in the hand-over's pass and the one before it, a garbled reply read twice. The
/// median of the last five is 1,700, and the loop's throttle at the true 1,700 is the start
/// throttle, 136, not the 262 a set point at 3,500 would ask.
#[test]
fn a_garbled_reply_at_the_hand_over_does_not_set_the_set_point() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        100_000,
        |time_us| match time_us {
            99_000 | 100_000 => Some(3_500.0),
            _ => Some(1_700.0),
        },
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 100_000);
    assert_eq!(handed.set_point_rpm, 1_700.0);
    let next = speed_loop.pass(101_000, Some(1_700.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(next), 136);
}

/// **The slowest clean start seen hands over too, well inside the timeout**: manual throttle
/// 100's start. Its line with a garbled reply, 11,048 electrical RPM at 300 ms, is in the band
/// for one line, 50 ms, and the next line falls out of it: the hold starts again, and no
/// hand-over comes of it. The band's floor, 5,400 electrical RPM, is first passed at 750 ms, and
/// the loop takes over 100 ms later, at the median of the last five replies, 5,600 ÷ 6 = 933 RPM.
#[test]
fn the_slowest_start_seen_hands_over_inside_the_timeout() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        Some(trace_rpm(&THROTTLE_100, time_us))
    });
    for pass in spinning(&passes) {
        assert_eq!(throttle_of(pass.step), 136);
    }
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 850_000);
    assert_eq!(handed.set_point_rpm, 5_600.0 / POLE_PAIRS as f32);
}

/// **An attempt left in AM32's open loop fails at 2 s**: the speeds manual throttle 60 gave, AM32's
/// open loop at about 1,300 electrical RPM for 2.45 s, below the band all along. The attempt holds
/// 136 to 1.999 s -- every reply reads a speed, a sign of turning, so it is never taken for a
/// start given up, and its throttle never moves while AM32 turns the motor -- and fails at 2 s, no
/// speed held, before AM32 gives up its own open loop. Replayed at every start, as AM32 would if
/// each attempt left it in its open loop, the ladder runs to its longest, three attempts of 2 s
/// and two pauses, and gives up at 6.6 s, its value the 6,600 ms waited.
#[test]
fn an_attempt_left_in_am32_s_open_loop_fails_at_2_s() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 2_000_000, |time_us| {
        Some(trace_rpm(&THROTTLE_60, time_us))
    });
    for pass in &passes[..2_000] {
        assert_eq!(throttle_of(pass.step), 136, "at {} us", pass.time_us);
    }
    assert_eq!(
        passes[2_000].step,
        Step::AttemptFailed {
            failed: FailedAttempt {
                attempt: 1,
                throttle: 136,
                ran_us: 2_000_000,
                turned_us: Some(2_000_000),
                why: Failure::NotHeld,
            },
            next_throttle: 204,
        }
    );

    let mut am32 = Am32::new(vec![trace(&THROTTLE_60)]);
    let (ending, passes, _) = start_under_motor_rules(&mut am32, rules());
    assert_eq!(
        ending,
        Ending::GaveUp {
            at_us: 6_600_000,
            waited_ms: 6_600
        }
    );
    assert_eq!(
        6_600_000,
        speed_loop::LADDER_US,
        "the longest ladder is LADDER_US"
    );
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((time_us, failed.throttle, failed.why));
    }
    assert_eq!(
        judged,
        vec![
            (2_000_000, 136, Failure::NotHeld),
            (4_300_000, 204, Failure::NotHeld),
            (6_600_000, 252, Failure::NotHeld),
        ]
    );
}

/// **AM32's open loop is never a start, whatever the lowest steady speed**: the band's floor is
/// never below 3,000 electrical RPM, 500 RPM at 6 pole pairs, so with a lowest steady speed of
/// 300 or 400 RPM -- in the member's range -- manual throttle 60's open loop, 200 to 240 RPM,
/// replayed at every start, is never handed over, and every attempt fails at 2 s; at the bench's
/// 1,800 the floor is half of it, 900 RPM.
#[test]
fn am32_s_open_loop_is_never_a_start_whatever_the_lowest_steady_speed() {
    assert_eq!(speed_loop::band(300.0, POLE_PAIRS), (500.0, 600.0));
    assert_eq!(speed_loop::band(400.0, POLE_PAIRS), (500.0, 800.0));
    assert_eq!(speed_loop::band(1_800.0, POLE_PAIRS), (900.0, 3_600.0));
    for lowest_steady_rpm in [300.0, 400.0] {
        let speed_loop = SpeedLoop::from_open_loop(
            Some(0.0),
            0,
            TARGET_RPM,
            lowest_steady_rpm,
            POLE_PAIRS,
            SPEED_CAP_RPM,
        );
        let mut am32 = Am32::new(vec![trace(&THROTTLE_60)]);
        let (ending, _, _) = under_motor_rules(speed_loop, TARGET_RPM, &mut am32, rules());
        assert_eq!(
            ending,
            Ending::GaveUp {
                at_us: 6_600_000,
                waited_ms: 6_600
            },
            "at {lowest_steady_rpm} RPM"
        );
    }
}

/// **The ladder counts from the spin-up's first pass**, not from any clock before it: a spin-up
/// that begins at 5 s, every reply zero, sends 136 to 5.499 s, fails at 5.5 s, sends 0 to
/// 5.799 s, 204 from 5.8 s, fails at 6.3 s, 252 from 6.6 s, and gives up at 7.1 s, 2,100 ms after
/// it began.
#[test]
fn the_ladder_counts_from_the_first_pass() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let mut pass = |time_us| speed_loop.pass(time_us, Some(0.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(pass(5_000_000)), 136);
    assert_eq!(throttle_of(pass(5_499_000)), 136);
    assert!(matches!(pass(5_500_000), Step::AttemptFailed { .. }));
    assert_eq!(throttle_of(pass(5_799_000)), 0);
    assert_eq!(throttle_of(pass(5_800_000)), 204);
    assert_eq!(throttle_of(pass(6_299_000)), 204);
    assert!(matches!(pass(6_300_000), Step::AttemptFailed { .. }));
    assert_eq!(throttle_of(pass(6_599_000)), 0);
    assert_eq!(throttle_of(pass(6_600_000)), 252);
    assert_eq!(throttle_of(pass(7_099_000)), 252);
    match pass(7_100_000) {
        Step::GiveUp { waited_ms, .. } => assert_eq!(waited_ms, 2_100),
        other => panic!("not a give-up: {other:?}"),
    }
}

/// **No rotation**: every reply reads zero -- a phase lead open, a jammed propeller. The spin-up
/// never hands over: 136 for 0.5 s, zero throttle for 0.3 s, 204 for 0.5 s, zero for 0.3 s, 252
/// for 0.5 s, never more, and it gives up 2.1 s after it began, `no_rotation`, with words that
/// name the three throttles; motor.rs's zero-reply rule, which waits the whole ladder during a
/// spin-up, never acts first.
#[test]
fn no_rotation_is_never_a_start() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 10_000_000, |_| Some(0.0));
    assert_eq!(passes.len(), 2_101);
    for pass in &passes {
        assert!(pass.spinning_up);
        let throttle = match pass.time_us {
            0..=499_999 => 136,
            800_000..=1_299_999 => 204,
            1_600_000..=2_099_999 => 252,
            _ => 0,
        };
        assert_eq!(sent(pass.step), throttle, "at {} us", pass.time_us);
    }
    let (failed, throttles) = match passes[2_100].step {
        Step::GiveUp {
            waited_ms,
            failed,
            throttles,
        } => {
            assert_eq!(waited_ms, 2_100);
            (failed, throttles)
        }
        other => panic!("not a give-up: {other:?}"),
    };
    assert_eq!(
        speed_loop::gave_up_words(failed, throttles),
        "start attempt 3 of 3 at throttle 252 failed after 0.50 s, its replies zero throughout: \
         the motor did not start in 3 attempts, at throttle 136, 204 and 252"
    );
    let (ending, _, _) = start_under_motor_rules(&mut ByTime(|_| Some(0.0)), rules());
    assert_eq!(
        ending,
        Ending::GaveUp {
            at_us: 2_100_000,
            waited_ms: 2_100
        }
    );
}

/// **No reply is no speed**: 3,000 RPM, in the band, held 60 ms, then a pass with no fresh
/// reply, then 1,700 RPM: the hold starts again, so the hand-over comes 100 ms after the replies
/// come back, at 1,700.
#[test]
fn a_pass_with_no_reply_starts_the_hold_again() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        3_000_000,
        |time_us| match time_us {
            0..=59_999 => Some(3_000.0),
            60_000 => None,
            _ => Some(1_700.0),
        },
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 161_000);
    assert_eq!(handed.set_point_rpm, 1_700.0);
}

/// **The hand-over's median is the new run's alone**, however slow the main loop: passes 20 ms
/// apart at 3,000 RPM for 80 ms, a pass with no reply, then passes 100 ms apart at 1,700 RPM --
/// two replies in the new run when it hands over, and three of the old run's 3,000 still in the
/// ring, which would make the median 3,000 were they counted. The old run of four replies too,
/// 60 ms, which leaves the ring's next slot its last: the new run fills it from its first slot,
/// the one its median reads first.
#[test]
fn the_hand_overs_median_is_the_new_runs_alone() {
    for old_run in [
        &[0, 20_000, 40_000, 60_000, 80_000][..],
        &[0, 20_000, 40_000, 60_000][..],
    ] {
        let mut speed_loop = from_rest(TARGET_RPM);
        for time_us in old_run {
            assert!(speed_loop.spinning_up());
            speed_loop.pass(*time_us, Some(3_000.0), 0.02, TARGET_RPM, &bench());
        }
        speed_loop.pass(90_000, None, 0.01, TARGET_RPM, &bench());
        speed_loop.pass(100_000, Some(1_700.0), 0.01, TARGET_RPM, &bench());
        assert!(speed_loop.spinning_up());
        speed_loop.pass(200_000, Some(1_700.0), 0.1, TARGET_RPM, &bench());
        assert!(!speed_loop.spinning_up());
        assert_eq!(
            speed_loop.set_point_rpm(),
            1_700.0,
            "after {} replies",
            old_run.len()
        );
    }
}

/// **A garbled reply out of the band is never taken for the speed**: AM32's 2 µs period,
/// 30,000,000 electrical RPM, in the middle of a steady 1,700 RPM, is above the band's ceiling;
/// it starts the hold again, so the hand-over comes 100 ms after it, at 1,700 RPM.
#[test]
fn a_garbled_reply_starts_the_hold_again() {
    let garbled_rpm = 30_000_000.0 / POLE_PAIRS as f32;
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        3_000_000,
        |time_us| match time_us {
            99_000 => Some(garbled_rpm),
            _ => Some(1_700.0),
        },
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 200_000);
    assert_eq!(handed.set_point_rpm, 1_700.0);
}

/// **The band's edges**: half and twice the lowest steady speed, 900 and 3,600 RPM, are in it;
/// a speed just below the floor or just above the ceiling held all along never hands over.
#[test]
fn the_band_is_half_to_twice_the_speed_aimed_at() {
    for (rpm, hands_over) in [
        (899.0, false),
        (900.0, true),
        (3_600.0, true),
        (3_601.0, false),
    ] {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, 1_999_000, |_| Some(rpm));
        match hand_over(&passes) {
            Some(handed) => {
                assert!(hands_over, "at {rpm} RPM");
                assert_eq!(handed.time_us, 100_000);
                assert_eq!(handed.set_point_rpm, rpm);
            }
            None => assert!(!hands_over, "at {rpm} RPM"),
        }
    }
}

/// **The integral grows only inside the throttle's limits and with the motor turning**: not at
/// the ceiling, not at 1, and not while the replies read zero, as after the failed start, where
/// it wound the throttle up to 572. Through the loop: a motor that stalls at 3,000 RPM's set
/// point gets the same throttle in every pass, never a climb.
#[test]
fn the_integral_grows_only_while_the_motor_reports_a_speed() {
    let ceiling = THROTTLE_MAX as f32;
    assert!(speed_loop::integrates(217.0, ceiling, 3_000.0));
    assert!(!speed_loop::integrates(572.0, ceiling, 0.0));
    assert!(!speed_loop::integrates(ceiling, ceiling, 3_000.0));
    assert!(!speed_loop::integrates(1.0, ceiling, 3_000.0));

    let mut stalled = SpeedLoop::from_open_loop(
        Some(TARGET_RPM),
        0,
        TARGET_RPM,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    let passes = run(&mut stalled, TARGET_RPM, 100_000, |_| Some(0.0));
    // feed_forward × 3,000 + kp × 3,000, the integral 0 throughout.
    for pass in &passes {
        assert_eq!(throttle_of(pass.step), 436);
    }
}

/// **The loop ramps and regulates as it always did**, entered at a motor turning at 3,000 RPM:
/// the set point 2 RPM a pass up toward 6,000, 1 RPM down toward 1,000; the throttle
/// `feed_forward` × the set point + `kp` × the error, 227; no fresh reply, the throttle kept and
/// the set point still ramping; a ceiling of 200 holds it, `throttle_limited`; a motor far above
/// the set point gets 1, never 0.
#[test]
fn the_loop_ramps_and_regulates_as_it_always_did() {
    let turning = || {
        SpeedLoop::from_open_loop(
            Some(3_000.0),
            0,
            6_000.0,
            LOWEST_STEADY_RPM,
            POLE_PAIRS,
            SPEED_CAP_RPM,
        )
    };
    let mut up = turning();
    assert_eq!(
        up.pass(0, Some(3_000.0), PASS_S, 6_000.0, &bench()),
        Step::Throttle {
            throttle: 227,
            limited: false
        }
    );
    assert_eq!(up.set_point_rpm(), 3_002.0);
    assert_eq!(up.pass(1_000, None, PASS_S, 6_000.0, &bench()), Step::Keep);
    assert_eq!(up.set_point_rpm(), 3_004.0);

    let mut down = turning();
    down.pass(0, Some(3_000.0), PASS_S, 1_000.0, &bench());
    assert_eq!(down.set_point_rpm(), 2_999.0);

    let mut low = bench();
    low.throttle_max = 200;
    let mut held = turning();
    assert_eq!(
        held.pass(0, Some(3_000.0), PASS_S, 6_000.0, &low),
        Step::Throttle {
            throttle: 200,
            limited: true
        }
    );

    let mut far_above = turning();
    assert_eq!(
        far_above.pass(0, Some(20_000.0), PASS_S, 6_000.0, &bench()),
        Step::Throttle {
            throttle: 1,
            limited: false
        }
    );
}

/// **A whole start, on a model of the bench's motor**: AM32's open loop at 1,300 electrical RPM
/// for its first 0.1 s, then a first-order lag of 0.15 s toward 16.5 × (throttle − 35) RPM -- the
/// steady speeds the bench showed, 1,072 at 100 (about 1,000 seen), 1,733 at 140 (1,730 to 1,795)
/// and 3,000 at 217 (the good run's throttle at 3,000). From rest, `speed rpm=3000`: the spin-up
/// holds 136; the loop takes over inside 0.5 s with no bump -- for the next 0.1 s the throttle
/// never below 136 and never more than 1 from the pass before -- and by 3 s the motor is within
/// 0.5 % of 3,000 RPM at a throttle of about 217.
#[test]
fn a_whole_start_on_a_model_of_the_bench_motor() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let mut rpm: f32 = 0.0;
    let mut throttle: f32 = 0.0;
    let mut handed_at_us = None;
    let mut before: f32 = 0.0;
    let mut time_us = 0;
    while time_us <= 3_000_000 {
        // The motor's reply in this pass, then the loop's answer, then the motor's motion.
        let reply = match time_us < 100_000 {
            true => 1_300.0 / POLE_PAIRS as f32,
            false => rpm,
        };
        let step = speed_loop.pass(time_us, Some(reply), PASS_S, TARGET_RPM, &bench());
        throttle = match step {
            Step::Throttle { throttle, .. } => throttle as f32,
            Step::Keep => throttle,
            Step::AttemptFailed { .. } => panic!("an attempt failed at {time_us} us"),
            Step::GiveUp { .. } => panic!("gave up at {time_us} us"),
        };
        match (handed_at_us, speed_loop.spinning_up()) {
            (None, true) => assert_eq!(throttle, 136.0, "at {time_us} us"),
            (None, false) => handed_at_us = Some(time_us),
            (Some(handed_at_us), false) if time_us - handed_at_us <= 100_000 => {
                assert!(throttle >= 136.0, "at {time_us} us: {throttle}");
                assert!(
                    (throttle - before).abs() <= 1.0,
                    "at {time_us} us: {throttle}"
                );
            }
            _ => {}
        }
        before = throttle;
        if time_us >= 100_000 {
            let steady_rpm = (16.5 * (throttle - 35.0)).max(0.0);
            rpm += (steady_rpm - rpm) * PASS_S / 0.15;
        } else {
            rpm = 1_300.0 / POLE_PAIRS as f32;
        }
        time_us += PASS_US;
    }
    let handed_at_us = handed_at_us.expect("handed over");
    assert!(handed_at_us <= 500_000, "{handed_at_us}");
    assert!((rpm - TARGET_RPM).abs() <= 0.005 * TARGET_RPM, "{rpm}");
    assert!((throttle - 217.0).abs() <= 2.0, "{throttle}");
}

// --- a heavy propeller: the ladder, in motor.rs's order of a pass ----------------------------

/// **What answers the loop's passes in a test**: the ESC's reply in a pass, and the throttle the
/// pass sent, which a model of AM32 may act on.
trait Esc {
    fn reply(&mut self, time_us: i64) -> Option<f32>;
    fn sent(&mut self, time_us: i64, throttle: u16);
}

/// **Replies by the time alone**, whatever the throttle: a trace from the first pass, or a model
/// of a rotor caught at a moment.
struct ByTime<F>(F);

/// `impl<F: ...>` implements the trait for every closure type `F` of that shape at once.
impl<F: Fn(i64) -> Option<f32>> Esc for ByTime<F> {
    fn reply(&mut self, time_us: i64) -> Option<f32> {
        (self.0)(time_us)
    }

    fn sent(&mut self, _time_us: i64, _throttle: u16) {}
}

/// **A start's replies, by the time since the throttle rose**: a closure on the heap, `dyn` so
/// that starts made by different closures fit one `Vec`.
type Start = Box<dyn Fn(i64) -> Option<f32>>;

/// **A trace as a start**: its lines from the rise.
fn trace(lines: &'static [u32]) -> Start {
    Box::new(move |since_us| Some(trace_rpm(lines, since_us)))
}

/// **AM32 as the toroid showed it**: each rise of the throttle from zero plays the next of
/// `starts`, the last again once they are played, from the pass that sent it; a throttle that
/// rises with no zero between plays on where it was -- AM32 does not try again -- and at zero
/// throttle every reply reads zero, the rotor coasting below what a reply carries.
struct Am32 {
    starts: Vec<Start>,
    /// How many starts have been played: 0 before the first rise.
    played: usize,
    rose_us: i64,
    throttle: u16,
}

impl Am32 {
    fn new(starts: Vec<Start>) -> Am32 {
        Am32 {
            starts,
            played: 0,
            rose_us: 0,
            throttle: 0,
        }
    }
}

impl Esc for Am32 {
    fn reply(&mut self, time_us: i64) -> Option<f32> {
        match (self.throttle, self.played) {
            (0, _) | (_, 0) => Some(0.0),
            (_, played) => {
                let start = &self.starts[(played - 1).min(self.starts.len() - 1)];
                start(time_us - self.rose_us)
            }
        }
    }

    fn sent(&mut self, time_us: i64, throttle: u16) {
        if self.throttle == 0 && throttle > 0 {
            self.played += 1;
            self.rose_us = time_us;
        }
        self.throttle = throttle;
    }
}

/// **How a start ends**, in motor.rs's order of a pass.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ending {
    /// motor.rs's zero-reply rule stopped the motor, `no_rotation`, its value the ms still.
    ZeroReplyRule { at_us: i64, still_ms: i64 },
    /// The ladder gave up, `no_rotation`, its value the ms since it began.
    GaveUp { at_us: i64, waited_ms: i64 },
    /// The loop took the motor, at the throttle the spin-up held.
    HandedOver { at_us: i64, throttle: u16 },
    /// Another limit stopped the motor, the throttle sent before it then.
    Limit { at_us: i64, throttle: u16 },
}

/// **The rules of motor.rs a test models**: the zero-reply rule's decision -- the loop's
/// [`SpeedLoop::still_too_long`], or the rule as it was -- how many ms the rule's clock runs ahead
/// of the passes' (motor.rs reads the ms since boot, the loop the pass's µs), and a limit -- any
/// of the current, the power, the force or the heartbeat -- that stops the motor from a moment on.
#[derive(Clone, Copy)]
struct Rules {
    still_too_long: fn(&SpeedLoop, u32) -> bool,
    ahead_ms: i64,
    limit_from_us: Option<i64>,
}

/// motor.rs's rules as they are: the loop's decision, one clock, no other limit.
fn rules() -> Rules {
    Rules {
        still_too_long: SpeedLoop::still_too_long,
        ahead_ms: 0,
        limit_from_us: None,
    }
}

/// The zero-reply rule as it was: more than 0.5 s, whatever the loop does.
fn the_old_rule(_speed_loop: &SpeedLoop, still_ms: u32) -> bool {
    still_ms > 500
}

/// **A start in motor.rs's order of a pass**, one a millisecond: the reply, stamped by the DShot
/// thread first; the limits, any of them at once, in an attempt or a pause; the zero-reply rule,
/// judged only with the throttle above zero, its ms counted from the throttle's rise from zero or
/// from the last reply above zero since, handed to `rules.still_too_long`; then the loop's pass,
/// and the throttle it answers, which starts the rule's count afresh when it rises from zero and
/// ends it at zero, as motor.rs's `set_throttle` does. Bounded at 10 s, so that a start that never
/// ends fails the test rather than hanging it. Answers how it ended, every pass, and the loop.
fn under_motor_rules(
    mut speed_loop: SpeedLoop,
    target_rpm: f32,
    esc: &mut dyn Esc,
    rules: Rules,
) -> (Ending, Vec<Pass>, SpeedLoop) {
    let mut passes = Vec::new();
    let mut throttle: u16 = 0;
    let mut rose_us: Option<i64> = None;
    let mut turned_since_rise_us: Option<i64> = None;
    let mut time_us = 0;
    while time_us <= 10_000_000 {
        let rpm = esc.reply(time_us);
        match rpm {
            Some(rpm) if rpm > 0.0 => turned_since_rise_us = Some(time_us),
            _ => {}
        }
        match rules.limit_from_us {
            Some(from_us) if time_us >= from_us => {
                return (
                    Ending::Limit {
                        at_us: time_us,
                        throttle,
                    },
                    passes,
                    speed_loop,
                )
            }
            _ => {}
        }
        if let Some(rose_us) = rose_us {
            let from_us = match turned_since_rise_us {
                Some(turned_us) => turned_us,
                None => rose_us,
            };
            let still_ms = (time_us - from_us) / 1_000 + rules.ahead_ms;
            // `try_from`: the ms still, at most 10,000 here, fit a `u32`, as motor.rs's do.
            let still_ms_u32 = u32::try_from(still_ms).expect("the ms still fit a u32");
            if (rules.still_too_long)(&speed_loop, still_ms_u32) {
                let ending = Ending::ZeroReplyRule {
                    at_us: time_us,
                    still_ms,
                };
                return (ending, passes, speed_loop);
            }
        }
        let step = speed_loop.pass(time_us, rpm, PASS_S, target_rpm, &bench());
        passes.push(Pass {
            time_us,
            step,
            set_point_rpm: speed_loop.set_point_rpm(),
            spinning_up: speed_loop.spinning_up(),
        });
        let next = match step {
            Step::Throttle { throttle, .. } => throttle,
            Step::Keep => throttle,
            Step::AttemptFailed { .. } => 0,
            Step::GiveUp { waited_ms, .. } => {
                let ending = Ending::GaveUp {
                    at_us: time_us,
                    waited_ms,
                };
                return (ending, passes, speed_loop);
            }
        };
        // motor.rs's `set_throttle`: a rise from zero starts the rule's count afresh, and zero
        // ends it.
        match (throttle, next) {
            (_, 0) => rose_us = None,
            (0, _) => {
                rose_us = Some(time_us);
                turned_since_rise_us = None;
            }
            _ => {}
        }
        throttle = next;
        esc.sent(time_us, throttle);
        if !speed_loop.spinning_up() {
            let ending = Ending::HandedOver {
                at_us: time_us,
                throttle,
            };
            return (ending, passes, speed_loop);
        }
        time_us += PASS_US;
    }
    panic!("no ending in 10 s");
}

/// **A start from rest toward 2,200 RPM, a run's first point, under motor.rs's rules**.
fn start_under_motor_rules(esc: &mut dyn Esc, rules: Rules) -> (Ending, Vec<Pass>, SpeedLoop) {
    under_motor_rules(from_rest(2_200.0), 2_200.0, esc, rules)
}

/// **The slowest speed AM32's reply carries**, in RPM: a period of 65,408 µs, the longest its
/// 12 bits hold below the all-ones of a still motor, 917 electrical RPM; anything slower it sends
/// as still.
fn slowest_reply_rpm() -> f32 {
    60_000_000.0 / 65_408.0 / POLE_PAIRS as f32
}

/// **AM32's reply for a motor turning at `rpm`**: the speed, or zero below the slowest it carries.
fn am32_reply(rpm: f32) -> Option<f32> {
    match rpm >= slowest_reply_rpm() {
        true => Some(rpm),
        false => Some(0.0),
    }
}

/// **The heavy propeller's good start at 136, as a model**: its status lines read 260 RPM at
/// 0.42 s and 880 at 0.92 s, a steady 1,240 RPM/s from 0.21 s on; `delay_us` later for a start
/// that catches later.
fn heavy_good_start(delay_us: i64) -> impl Fn(i64) -> Option<f32> {
    move |time_us| {
        let caught_us = 210_000 + delay_us;
        match time_us > caught_us {
            true => am32_reply(1_240.0 * (time_us - caught_us) as f32 / 1.0e6),
            false => Some(0.0),
        }
    }
}

/// **The heavy propeller's failed starts**: replies above zero for 20 ms up to `last_us` after the
/// throttle rose, then zeros. The stop lines give only the last, 283 and 327 ms after the rise
/// (each stop's time less its 501 ms, from the point's event); 300 RPM, below the band, stands for
/// the speed those replies read, which no line kept.
fn heavy_lost(last_us: i64) -> impl Fn(i64) -> Option<f32> {
    move |time_us| match time_us > last_us - 20_000 && time_us <= last_us {
        true => Some(300.0),
        false => Some(0.0),
    }
}

/// **The zero-reply rule, as the loop decides it for motor.rs**: during a spin-up, in an attempt
/// or a pause, it waits the whole ladder, 6.6 s, stopping at 6,601 ms and not at 6,600; outside
/// one -- the loop off, as at arming, a stop or under `throttle`; the loop entered at a turning
/// motor; and after a spin-up's hand-over -- it stops at 501 ms and not at 500. **Why the wait**:
/// a jammed rotor's attempt fails at 0.5 s of zeros, and the rule as it was, 0.5 s, judged on
/// motor.rs's ms clock a millisecond ahead of the passes', stops the motor in that same pass, at
/// 501 ms still, before the ladder can try again; the loop's decision lets the ladder give up
/// at 2.1 s.
#[test]
fn the_zero_reply_rule_waits_for_the_whole_ladder() {
    let spinning_up = from_rest(TARGET_RPM);
    assert!(spinning_up.spinning_up());
    assert!(!spinning_up.still_too_long(6_600));
    assert!(spinning_up.still_too_long(6_601));
    let mut pausing = from_rest(TARGET_RPM);
    let passes = run(&mut pausing, TARGET_RPM, 600_000, |_| Some(0.0));
    assert_eq!(throttle_of(passes[600].step), 0);
    assert!(pausing.spinning_up());
    assert!(!pausing.still_too_long(6_600));
    assert!(pausing.still_too_long(6_601));

    let mut handed_over = from_rest(TARGET_RPM);
    let passes = run(&mut handed_over, TARGET_RPM, 100_000, |_| Some(3_000.0));
    assert!(hand_over(&passes).is_some());
    let turning = SpeedLoop::from_open_loop(
        Some(3_000.0),
        0,
        TARGET_RPM,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    for speed_loop in [SpeedLoop::off(), turning, handed_over] {
        assert!(!speed_loop.spinning_up());
        assert!(!speed_loop.still_too_long(0));
        assert!(!speed_loop.still_too_long(500));
        assert!(speed_loop.still_too_long(501));
        assert!(speed_loop.still_too_long(6_601));
    }

    let ahead = |still_too_long| Rules {
        still_too_long,
        ahead_ms: 1,
        limit_from_us: None,
    };
    let (ending, _, _) = start_under_motor_rules(&mut ByTime(|_| Some(0.0)), ahead(the_old_rule));
    assert_eq!(
        ending,
        Ending::ZeroReplyRule {
            at_us: 500_000,
            still_ms: 501
        }
    );
    let (ending, _, _) =
        start_under_motor_rules(&mut ByTime(|_| Some(0.0)), ahead(SpeedLoop::still_too_long));
    assert_eq!(
        ending,
        Ending::GaveUp {
            at_us: 2_100_000,
            waited_ms: 2_100
        }
    );
}

/// **The toroid's failed starts at 136 are judged failed**, replayed from the bench's lines: from
/// rest, the replies above zero to 0.3 s, then zero, judged at 549 ms, 0.25 s after the last sign
/// of turning; after 2 s at zero, 0.35 s of replies above zero, a garbled line and a line in the
/// band among them -- 50 ms in the band, never the 0.1 s of a hand-over -- judged at 599 ms. Each
/// warning names the attempt, its throttle, when it was judged and from when its replies read
/// zero, the pause and the next throttle.
#[test]
fn the_toroids_failed_starts_at_136_are_judged_failed() {
    for (lines, judged_us, turned_us, words) in [
        (
            &TOROID_136,
            549_000,
            299_000,
            "start attempt 1 of 3 at throttle 136 failed after 0.55 s, its replies zero from \
             0.30 s on: zero throttle for 0.3 s, then attempt 2 at 204",
        ),
        (
            &TOROID_136_AGAIN,
            599_000,
            349_000,
            "start attempt 1 of 3 at throttle 136 failed after 0.60 s, its replies zero from \
             0.35 s on: zero throttle for 0.3 s, then attempt 2 at 204",
        ),
    ] {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, judged_us, |time_us| {
            Some(trace_rpm(lines, time_us))
        });
        assert!(hand_over(&passes).is_none());
        for pass in &passes[..passes.len() - 1] {
            assert_eq!(throttle_of(pass.step), 136, "at {} us", pass.time_us);
        }
        let failed = FailedAttempt {
            attempt: 1,
            throttle: 136,
            ran_us: judged_us,
            turned_us: Some(turned_us),
            why: Failure::GivenUp,
        };
        assert_eq!(
            passes[passes.len() - 1].step,
            Step::AttemptFailed {
                failed,
                next_throttle: 204
            }
        );
        assert_eq!(speed_loop::attempt_failed_words(failed, 204), words);
    }
}

/// **The toroid's start at 200 is a start, not a failure**, replayed from the bench's lines: 0.7 s
/// of scattered replies, a garbled line and two single lines in the band among them, never 0.25 s
/// without a sign of turning; in the band from 1.35 s, handed over at 1.45 s at the median of the
/// last five replies, inside the attempt's 2 s. **Single wild replies both ways**: a single zero
/// every 20 ms through its first 1.3 s changes nothing, as each breaks a run of replies above zero
/// for a pass and the next run is a sign of turning again 5 ms on.
#[test]
fn the_toroids_start_at_200_is_a_start() {
    let gappy = |time_us: i64| match time_us < 1_300_000 && time_us % 20_000 == 10_000 {
        true => Some(0.0),
        false => Some(trace_rpm(&TOROID_200, time_us)),
    };
    let plain = |time_us: i64| Some(trace_rpm(&TOROID_200, time_us));
    // Two closures of two types, made one `dyn Fn` reference type so that an array holds both.
    let replies: [&dyn Fn(i64) -> Option<f32>; 2] = [&plain, &gappy];
    for speed_at in replies {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, speed_at);
        assert!(failures(&passes).is_empty());
        let handed = hand_over(&passes).expect("handed over");
        assert_eq!(handed.time_us, 1_450_000);
        assert_eq!(throttle_of(handed.step), 136);
        assert_eq!(handed.set_point_rpm, 6_090.0 / POLE_PAIRS as f32);
    }
}

/// **A single wild reply among the zeros keeps no start alive**: the toroid's failed start at 136
/// with a garbled reply of 600,000 electrical RPM in one pass at 450 ms, or in five running, 4 ms,
/// is still judged at 549 ms; six running, 5 ms, are a sign of turning, and the zeros count from
/// there, judged at 705 ms.
#[test]
fn a_single_wild_reply_keeps_no_start_alive() {
    let judged_at = |wild_until_us: i64| {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, 1_000_000, |time_us| {
            match time_us >= 450_000 && time_us <= wild_until_us {
                true => Some(600_000.0 / POLE_PAIRS as f32),
                false => Some(trace_rpm(&TOROID_136, time_us)),
            }
        });
        let (time_us, _) = failures(&passes)[0];
        time_us
    };
    assert_eq!(judged_at(450_000), 549_000);
    assert_eq!(judged_at(454_000), 549_000);
    assert_eq!(judged_at(455_000), 705_000);
}

/// **A failed start at 136, then zero, then 204, starts on the second attempt**: AM32 replayed as
/// the toroid showed it -- its failed start at 136, then its start at 200 after a zero. The model
/// first shows the bench's experiment starts: a throttle raised from 136 to 204 with no zero
/// between plays nothing new, the replies zero on. Through the loop the first attempt is judged
/// at 549 ms, the pause sends 0 for 0.3 s, the second attempt sends 204 from 849 ms and is handed
/// over at 2,299 ms, 1.45 s into it, with no bump: the loop's throttle at its set point is the
/// 204 held, and from the hand-over it stays at 252 or below.
#[test]
fn a_failed_start_then_zero_then_204_starts_on_the_second_attempt() {
    let mut am32 = Am32::new(vec![trace(&TOROID_136), trace(&TOROID_200)]);
    am32.sent(0, 136);
    assert!(am32.reply(100_000) > Some(0.0));
    assert_eq!(am32.reply(600_000), Some(0.0));
    am32.sent(600_000, 204);
    assert_eq!(am32.reply(1_000_000), Some(0.0));

    let mut am32 = Am32::new(vec![trace(&TOROID_136), trace(&TOROID_200)]);
    let (ending, passes, mut speed_loop) = start_under_motor_rules(&mut am32, rules());
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 2_299_000,
            throttle: 204
        }
    );
    for pass in &passes {
        let throttle = match pass.time_us {
            0..=548_999 => 136,
            549_000..=848_999 => 0,
            _ => 204,
        };
        assert_eq!(sent(pass.step), throttle, "at {} us", pass.time_us);
    }
    let judged = failures(&passes);
    assert_eq!(judged.len(), 1);
    assert_eq!(
        passes[549].step,
        Step::AttemptFailed {
            failed: FailedAttempt {
                attempt: 1,
                throttle: 136,
                ran_us: 549_000,
                turned_us: Some(299_000),
                why: Failure::GivenUp,
            },
            next_throttle: 204
        }
    );
    let set_point_rpm = 6_090.0 / POLE_PAIRS as f32;
    assert_eq!(speed_loop.set_point_rpm(), set_point_rpm);
    let next = speed_loop.pass(2_300_000, Some(set_point_rpm), PASS_S, 2_200.0, &bench());
    assert_eq!(throttle_of(next), 204);
}

/// **The motor alone still starts at once, at 136**: manual throttle 140's start replayed through
/// the model of AM32 under motor.rs's rules, handed over at 200 ms, no attempt failed.
#[test]
fn the_motor_alone_still_starts_at_136_at_once() {
    let mut am32 = Am32::new(vec![trace(&THROTTLE_140)]);
    let (ending, passes, _) = start_under_motor_rules(&mut am32, rules());
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 200_000,
            throttle: 136
        }
    );
    assert!(failures(&passes).is_empty());
}

/// **Three failed attempts stop the motor, and the words name them**: AM32 giving up each start
/// as the toroid's at 136 did, 0.25 s after its last reply above zero at 0.3 s. Attempts at 136,
/// 204 and 252, each judged 549 ms in, 0.3 s at zero between, and the give-up at 2,247 ms, its
/// value the ms since the first attempt began; three `no_rotation` warnings, the last naming every
/// throttle.
#[test]
fn three_failed_attempts_stop_the_motor_and_name_their_throttles() {
    let mut am32 = Am32::new(vec![trace(&TOROID_136)]);
    let (ending, passes, _) = start_under_motor_rules(&mut am32, rules());
    assert_eq!(
        ending,
        Ending::GaveUp {
            at_us: 2_247_000,
            waited_ms: 2_247
        }
    );
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((time_us, failed.attempt, failed.throttle, failed.ran_us));
    }
    assert_eq!(
        judged,
        vec![
            (549_000, 1, 136, 549_000),
            (1_398_000, 2, 204, 549_000),
            (2_247_000, 3, 252, 549_000),
        ]
    );
    let words = match passes[passes.len() - 1].step {
        Step::GiveUp {
            failed, throttles, ..
        } => speed_loop::gave_up_words(failed, throttles),
        other => panic!("not a give-up: {other:?}"),
    };
    assert_eq!(
        words,
        "start attempt 3 of 3 at throttle 252 failed after 0.55 s, its replies zero from 0.30 s \
         on: the motor did not start in 3 attempts, at throttle 136, 204 and 252"
    );
    let words = match passes[1_398].step {
        Step::AttemptFailed {
            failed,
            next_throttle,
        } => speed_loop::attempt_failed_words(failed, next_throttle),
        other => panic!("not a failed attempt: {other:?}"),
    };
    assert_eq!(
        words,
        "start attempt 2 of 3 at throttle 204 failed after 0.55 s, its replies zero from 0.30 s \
         on: zero throttle for 0.3 s, then attempt 3 at 252"
    );
}

/// **The words of an attempt that held no speed**: "no speed held", after its 2 s.
#[test]
fn the_words_of_an_attempt_that_held_no_speed() {
    let failed = FailedAttempt {
        attempt: 1,
        throttle: 136,
        ran_us: 2_000_000,
        turned_us: Some(2_000_000),
        why: Failure::NotHeld,
    };
    assert_eq!(
        speed_loop::attempt_failed_words(failed, 204),
        "start attempt 1 of 3 at throttle 136 failed after 2.00 s, no speed held: zero throttle \
         for 0.3 s, then attempt 2 at 204"
    );
}

/// **A limit acts in any attempt and in any pause**, judged first in each pass as motor.rs judges
/// it: through the toroid's failed starts, a limit from 700 ms stops the motor in the pause after
/// the first attempt, the throttle already 0; one from 900 ms in the second attempt, at 204; and
/// the loop motor.rs then sets off holds nothing of the ladder: a `speed` from rest after a new
/// arming starts again at attempt 1, 136.
#[test]
fn a_limit_acts_in_any_attempt_and_in_any_pause() {
    for (limit_from_us, throttle) in [(700_000, 0), (900_000, 204), (100_000, 136)] {
        let mut am32 = Am32::new(vec![trace(&TOROID_136)]);
        let limited = Rules {
            limit_from_us: Some(limit_from_us),
            ..rules()
        };
        let (ending, passes, _) = start_under_motor_rules(&mut am32, limited);
        assert_eq!(
            ending,
            Ending::Limit {
                at_us: limit_from_us,
                throttle
            }
        );
        assert!(passes[passes.len() - 1].spinning_up);
    }
    let mut again = from_rest(TARGET_RPM);
    assert_eq!(
        throttle_of(again.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench())),
        136
    );
}

/// **The heavy propeller's two failed starts, reproduced, and what they get now**: the rule as it
/// was stopped them 784 and 828 ms after the rise, 501 ms after their last reply above zero, as
/// the bench's stop lines say, while AM32 had given them up. Now each attempt is judged 0.25 s
/// after that last reply, at 533 and 577 ms, under the loop's rule and the old one alike, as its
/// throttle then drops to zero, and the ladder tries 204 and 252, each a start AM32 makes again;
/// these give them up as the first, and the ladder gives up at 2,199 and 2,331 ms.
#[test]
fn the_heavy_propellers_failed_starts_get_the_ladder() {
    for (last_us, judged_us, gave_up_us) in
        [(283_000, 533_000, 2_199_000), (327_000, 577_000, 2_331_000)]
    {
        let rules_both: [fn(&SpeedLoop, u32) -> bool; 2] =
            [the_old_rule, SpeedLoop::still_too_long];
        for still_too_long in rules_both {
            let mut am32 = Am32::new(vec![Box::new(heavy_lost(last_us))]);
            let chosen = Rules {
                still_too_long,
                ..rules()
            };
            let (ending, passes, _) = start_under_motor_rules(&mut am32, chosen);
            assert_eq!(
                ending,
                Ending::GaveUp {
                    at_us: gave_up_us,
                    waited_ms: gave_up_us / 1_000
                }
            );
            let (first_us, first) = failures(&passes)[0];
            assert_eq!(first_us, judged_us);
            assert_eq!(first.turned_us, Some(last_us));
        }
    }
}

/// **The heavy propeller's good start, as a model, under both rules**: its first reply above
/// zero at 334 ms, in the band from 936 ms, handed over 100 ms later at 136, no attempt failed --
/// a start both rules let through. The same start 0.2 s later, its first reply at 534 ms, is the
/// one the rule as it was cut at 501 ms: now its first attempt is judged at 500 ms with no sign of
/// turning, and the second, 0.3 s later at 204, finds the rotor the model caught at 410 ms turning
/// and is handed over at 1,236 ms (the model ignoring the throttle, its pause and its raise
/// alike). That judgment lands on a rotor the model has caught but whose replies still read zero,
/// below the 153 RPM AM32's reply carries: the risk the failures take where they cannot see it,
/// which the bench has not yet shown either way.
#[test]
fn a_heavy_start_two_tenths_slower_is_no_longer_stopped() {
    // The two fn items, of two types, made one fn pointer type so that an array holds both.
    let rules_both: [fn(&SpeedLoop, u32) -> bool; 2] = [the_old_rule, SpeedLoop::still_too_long];
    for still_too_long in rules_both {
        let chosen = Rules {
            still_too_long,
            ..rules()
        };
        let (ending, passes, _) = start_under_motor_rules(&mut ByTime(heavy_good_start(0)), chosen);
        assert_eq!(
            ending,
            Ending::HandedOver {
                at_us: 1_036_000,
                throttle: 136
            }
        );
        for pass in &passes {
            assert_eq!(throttle_of(pass.step), 136, "at {} us", pass.time_us);
        }
        let (ending, passes, _) =
            start_under_motor_rules(&mut ByTime(heavy_good_start(200_000)), chosen);
        assert_eq!(
            ending,
            Ending::HandedOver {
                at_us: 1_236_000,
                throttle: 204
            }
        );
        let (judged_us, failed) = failures(&passes)[0];
        assert_eq!((judged_us, failed.turned_us), (500_000, None));
    }
}

/// **A heavy propeller caught by its second attempt, as a model**: the first failed start's
/// zeros, its attempt judged at 533 ms, 204 from 833 ms, the rotor caught 983 ms in and speeding
/// up at 1.5 times the good start's 1,240 RPM/s, as 204 is 1.5 times 136. Handed over inside the
/// attempt's 2 s, at 204, with no bump: the loop's throttle at its set point is the 204 held.
#[test]
fn a_heavy_propeller_caught_by_its_second_attempt_hands_over_with_no_bump() {
    let speed_at = |time_us: i64| match time_us {
        264_000..=283_000 => Some(300.0),
        0..=983_000 => Some(0.0),
        _ => am32_reply(1_860.0 * (time_us - 983_000) as f32 / 1.0e6),
    };
    let (ending, passes, mut speed_loop) = start_under_motor_rules(&mut ByTime(speed_at), rules());
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 1_567_000,
            throttle: 204
        }
    );
    let (judged_us, _) = failures(&passes)[0];
    assert_eq!(judged_us, 533_000);
    // The median of the last five replies, the speed at 1,565 ms.
    let set_point_rpm = speed_at(1_565_000).expect("a reply");
    assert_eq!(speed_loop.set_point_rpm(), set_point_rpm);
    // The speed loop again, the motor at the set point: the ramp's first step, 2 RPM, asks its
    // feed-forward, 0.15, and kp × 2, 0.14, above the 204 held, which rounds to 204.
    let next = speed_loop.pass(1_568_000, Some(set_point_rpm), PASS_S, 2_200.0, &bench());
    assert_eq!(throttle_of(next), 204);
}

/// **A hand-over at the second attempt has no bump**: every reply zero for 0.5 s, the attempt
/// failed, 0.3 s at zero, then 204 and a steady 1,700 RPM: the loop takes over 100 ms later at
/// 1,700 and 204, its integral 204 less `feed_forward` × 1,700, so that its throttle there is 204.
#[test]
fn a_hand_over_at_the_second_attempt_takes_its_throttle() {
    let mut speed_loop = from_rest(TARGET_RPM);
    // Run to the hand-over's pass, and no further, so that the next pass is the loop's first.
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        900_000,
        |time_us| match time_us {
            0..=500_000 => Some(0.0),
            _ => Some(1_700.0),
        },
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 900_000);
    assert_eq!(throttle_of(handed.step), 204);
    assert_eq!(handed.set_point_rpm, 1_700.0);
    let next = speed_loop.pass(901_000, Some(1_700.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(next), 204);
}

/// **What counts as a sign of turning, and what does not**: no fresh reply and a speed that is not
/// a number count as zero, and an attempt with nothing else is judged at 500 ms; a single reply
/// above zero, however small, or a run of five passes, 4 ms, is no sign; a run of six, 5 ms, is
/// one, and the zeros count from its last pass, 405 ms, judged at 655 ms; a sign inside the
/// attempt's first 0.25 s puts nothing off, judged at 500 ms; one at 300 to 305 ms, at 555 ms.
#[test]
fn what_counts_as_a_sign_of_turning() {
    let judged_at = |speed_at: &dyn Fn(i64) -> Option<f32>| {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, 1_000_000, speed_at);
        let (time_us, _) = failures(&passes)[0];
        time_us
    };
    let run_of = |from_us: i64, to_us: i64| {
        move |time_us: i64| match time_us >= from_us && time_us <= to_us {
            true => Some(1.0),
            false => Some(0.0),
        }
    };
    assert_eq!(judged_at(&|_| None), 500_000);
    assert_eq!(judged_at(&|_| Some(f32::NAN)), 500_000);
    assert_eq!(judged_at(&run_of(400_000, 400_000)), 500_000);
    assert_eq!(judged_at(&run_of(400_000, 404_000)), 500_000);
    assert_eq!(judged_at(&run_of(400_000, 405_000)), 655_000);
    assert_eq!(judged_at(&run_of(100_000, 105_000)), 500_000);
    assert_eq!(judged_at(&run_of(300_000, 305_000)), 555_000);
}

/// **Each attempt starts afresh**: nothing of the last one's hold or signs of turning carries
/// over the pause. Every reply zero but a single one in the band, 1,700 RPM, in the pass at 500 ms
/// that judges the first attempt given up -- one pass, no sign of turning -- and 1,700 again from
/// 800 ms: the hold that single reply began does not carry over, and the second attempt, at 204
/// from 800 ms, holds the band from its own first pass and is handed over 0.1 s later, not at once.
/// And replies at 300 RPM to the second attempt's first pass, zeros after: that pass begins a run
/// of its own, no sign, and the attempt is judged at 0.5 s with its replies zero throughout.
#[test]
fn each_attempt_starts_afresh() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        1_000_000,
        |time_us| match time_us {
            500_000 => Some(1_700.0),
            0..=799_999 => Some(0.0),
            _ => Some(1_700.0),
        },
    );
    let (failed_us, failed) = failures(&passes)[0];
    assert_eq!(
        (failed_us, failed.why, failed.turned_us),
        (500_000, Failure::GivenUp, None)
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 900_000);
    assert_eq!(throttle_of(handed.step), 204);
    assert_eq!(handed.set_point_rpm, 1_700.0);

    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 2_800_000, |time_us| {
        match time_us <= 2_300_000 {
            true => Some(300.0),
            false => Some(0.0),
        }
    });
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((time_us, failed.why, failed.turned_us));
    }
    assert_eq!(
        judged,
        vec![
            (2_000_000, Failure::NotHeld, Some(2_000_000)),
            (2_800_000, Failure::GivenUp, None),
        ]
    );
}

/// **A hold under way at 2 s gets its 0.1 s**: replies at 300 RPM, turning but below the band,
/// then from 1.95 s in it, 1,700 RPM: the first attempt is 50 ms into its hold at 2 s, and is
/// handed over at 2.05 s at 136, no attempt failed, rather than cut to zero throttle and started
/// again a step higher. The same with a reply out of the band at 2.03 s, 300 RPM: the hold ends
/// there, and the attempt with it, no speed held, after 2.03 s; then the pause and 204.
#[test]
fn a_hold_under_way_at_2_s_gets_its_tenth_of_a_second() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        match time_us < 1_950_000 {
            true => Some(300.0),
            false => Some(1_700.0),
        }
    });
    assert!(failures(&passes).is_empty());
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 2_050_000);
    assert_eq!(throttle_of(handed.step), 136);
    assert_eq!(handed.set_point_rpm, 1_700.0);

    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 2_400_000, |time_us| {
        match time_us < 1_950_000 || time_us == 2_030_000 {
            true => Some(300.0),
            false => Some(1_700.0),
        }
    });
    let (failed_us, failed) = failures(&passes)[0];
    assert_eq!(
        (failed_us, failed.ran_us, failed.why),
        (2_030_000, 2_030_000, Failure::NotHeld)
    );
    assert_eq!(sent(passes[2_329].step), 0);
    assert_eq!(sent(passes[2_330].step), 204);
}

/// **After `throttle`, the first attempt too rises from zero**: `speed` with the open loop's
/// throttle at 136 and every reply zero -- the toroid's manual start that AM32 gave up, 136 still
/// held -- sends zero for 0.3 s, then 136, 204 and 252 as from rest, and gives up 2.1 s after the
/// first attempt began, the zero before it not counted; the zero-reply rule waits the ladder's
/// 6.6 s in that first pause too. Any throttle above zero, 1 as well, is ended so; from rest, the
/// open loop's throttle 0, the first pass sends 136, with no wait; a motor turning between the
/// lowest steady speed and the cap is taken by the loop at its speed, whatever the throttle.
///
/// **Why**, on the model of AM32: manual throttle 136 from rest, the toroid's failed start, given
/// up by 0.3 s; `speed` at 0.6 s, 136 still held. Zero first, AM32 hears the first attempt and
/// tries again, as it did on the bench after a zero -- the attempt's replies read above zero to
/// 0.35 s -- and the second attempt's start at 204 is handed over, at 2.65 s. Taken as from zero,
/// as when the first attempt kept the throttle the open loop left, AM32 hears nothing at the first
/// attempt, its replies zero throughout, and the start needs the third, at 252, handed over at
/// 3.15 s: an attempt lost, and the start 0.5 s later.
#[test]
fn after_throttle_the_first_attempt_too_rises_from_zero() {
    let after_throttle = |throttle| {
        SpeedLoop::from_open_loop(
            Some(0.0),
            throttle,
            TARGET_RPM,
            LOWEST_STEADY_RPM,
            POLE_PAIRS,
            SPEED_CAP_RPM,
        )
    };
    let mut speed_loop = after_throttle(136);
    assert!(speed_loop.spinning_up());
    assert_eq!(speed_loop.set_point_rpm(), 0.0);
    let mut first_pause = speed_loop.clone();
    assert_eq!(
        throttle_of(first_pause.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench())),
        0
    );
    assert!(!first_pause.still_too_long(6_600));
    assert!(first_pause.still_too_long(6_601));
    let passes = run(&mut speed_loop, TARGET_RPM, 10_000_000, |_| Some(0.0));
    assert_eq!(passes.len(), 2_401);
    for pass in &passes {
        assert!(pass.spinning_up);
        let throttle = match pass.time_us {
            300_000..=799_999 => 136,
            1_100_000..=1_599_999 => 204,
            1_900_000..=2_399_999 => 252,
            _ => 0,
        };
        assert_eq!(sent(pass.step), throttle, "at {} us", pass.time_us);
    }
    match passes[2_400].step {
        Step::GiveUp {
            waited_ms,
            throttles,
            ..
        } => assert_eq!((waited_ms, throttles), (2_100, [136, 204, 252])),
        other => panic!("not a give-up: {other:?}"),
    }
    for (throttle, first) in [(1, 0), (0, 136)] {
        let mut speed_loop = after_throttle(throttle);
        assert_eq!(
            throttle_of(speed_loop.pass(0, Some(0.0), PASS_S, TARGET_RPM, &bench())),
            first,
            "after throttle {throttle}"
        );
    }
    let turning = SpeedLoop::from_open_loop(
        Some(3_000.0),
        217,
        TARGET_RPM,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(!turning.spinning_up());
    assert_eq!(turning.set_point_rpm(), 3_000.0);

    let replayed = |throttle| {
        let mut am32 = Am32::new(vec![
            trace(&TOROID_136),
            trace(&TOROID_136_AGAIN),
            trace(&TOROID_200),
        ]);
        am32.sent(-600_000, 136);
        assert_eq!(am32.reply(0), Some(0.0));
        under_motor_rules(after_throttle(throttle), TARGET_RPM, &mut am32, rules())
    };
    let (ending, passes, _) = replayed(136);
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 2_649_000,
            throttle: 204
        }
    );
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((time_us, failed.throttle, failed.turned_us));
    }
    assert_eq!(judged, vec![(899_000, 136, Some(349_000))]);

    let (ending, passes, _) = replayed(0);
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 3_149_000,
            throttle: 252
        }
    );
    let mut judged = Vec::new();
    for (time_us, failed) in failures(&passes) {
        judged.push((time_us, failed.throttle, failed.turned_us));
    }
    assert_eq!(
        judged,
        vec![(500_000, 136, None), (1_399_000, 204, Some(349_000))]
    );
}

/// **An attempt given up at its last moment is named given up**: replies above zero to 1.75 s,
/// zeros after, so that its 0.25 s of zeros and its 2 s end in the same pass; the warning says
/// what AM32 did, its replies zero from 1.75 s on, rather than that no speed was held.
#[test]
fn an_attempt_given_up_at_its_last_moment_is_named_given_up() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 2_000_000, |time_us| {
        match time_us <= 1_750_000 {
            true => Some(300.0),
            false => Some(0.0),
        }
    });
    let (failed_us, failed) = failures(&passes)[0];
    assert_eq!(failed_us, 2_000_000);
    assert_eq!(
        speed_loop::attempt_failed_words(failed, 204),
        "start attempt 1 of 3 at throttle 136 failed after 2.00 s, its replies zero from 1.75 s \
         on: zero throttle for 0.3 s, then attempt 2 at 204"
    );
}

/// **The attempts' throttles**: half the start throttle a step, twice at most, so at most twice
/// the start throttle -- `feed_forward` × the band's ceiling, 3,600 RPM; never past 252, whose
/// DShot value, 299, is the last under AM32's 300; a start throttle above 252, a supply under
/// about 5 V, kept as it is; and the ceiling of the pass over all. 136, 204 and 252 at 9.132 V;
/// 83, 125 and 166 at 15 V; 248 and 252 at 5 V; 276, three times, at 4.5 V.
#[test]
fn the_steps_are_half_the_start_throttle_twice_and_never_past_252() {
    let step = |start, steps| speed_loop::spin_up_throttle(start, steps, THROTTLE_MAX);
    assert_eq!(
        (step(136, 0), step(136, 1), step(136, 2), step(136, 3)),
        (136, 204, 252, 252)
    );
    assert_eq!(
        speed_loop::start_throttle(feed_forward(), 2.0 * LOWEST_STEADY_RPM, THROTTLE_MAX),
        272
    );
    assert_eq!(speed_loop::STEP_SHARE * speed_loop::MAX_STEPS as f32, 1.0);
    assert_eq!(speed_loop::STEP_CEILING_THROTTLE + 47, 299);

    let at = |volts: f32| {
        speed_loop::start_throttle(1999.0 / (2_900.0 * volts), LOWEST_STEADY_RPM, THROTTLE_MAX)
    };
    assert_eq!(at(15.0), 83);
    assert_eq!(
        (step(83, 0), step(83, 1), step(83, 2), step(83, 9)),
        (83, 125, 166, 166)
    );
    assert_eq!(at(5.0), 248);
    assert_eq!((step(248, 1), step(248, 2)), (252, 252));
    assert_eq!(at(4.5), 276);
    assert_eq!((step(276, 1), step(276, 2)), (276, 276));

    assert_eq!(speed_loop::spin_up_throttle(136, 2, 150), 150);
    assert_eq!(speed_loop::spin_up_throttle(136, 1, 0), 1);
    assert_eq!(speed_loop::spin_up_throttle(1, 2, THROTTLE_MAX), 2);
}

/// **A ceiling below an attempt's throttle holds it**, `throttle_limited`: every reply zero, the
/// ceiling 200, the second attempt's 204 sent as 200, limited, and named so in the first's
/// warning, and the third's 252 too.
#[test]
fn the_ceiling_holds_every_attempt() {
    let mut low = bench();
    low.throttle_max = 200;
    let mut speed_loop = from_rest(TARGET_RPM);
    assert_eq!(
        speed_loop.pass(0, Some(0.0), PASS_S, TARGET_RPM, &low),
        Step::Throttle {
            throttle: 136,
            limited: false
        }
    );
    for (failed_us, next_us) in [(500_000, 800_000), (1_300_000, 1_600_000)] {
        match speed_loop.pass(failed_us, Some(0.0), PASS_S, TARGET_RPM, &low) {
            Step::AttemptFailed { next_throttle, .. } => assert_eq!(next_throttle, 200),
            other => panic!("at {failed_us} us: {other:?}"),
        }
        assert_eq!(
            speed_loop.pass(next_us, Some(0.0), PASS_S, TARGET_RPM, &low),
            Step::Throttle {
                throttle: 200,
                limited: true
            },
            "at {next_us} us"
        );
    }
}

// --- after the hand-over: 252 at most until AM32 has forgotten its blind steps -------------

/// **A hand-over at the second attempt, at a steady 2,000 RPM, then the loop toward 6,000**: every
/// reply zero for 0.5 s, the first attempt failed, 0.3 s at zero, the second at 204, then
/// 2,000 RPM, in the band, handed over 100 ms later, at 900 ms, at 204 and a set point of 2,000.
/// Then one loop pass a millisecond, the reply whatever `after` answers for the pass's count since
/// the hand-over, 1 the first, up to `passes`; the loop's steps, the first the loop's own, at
/// index 0.
fn after_a_stepped_hand_over(after: impl Fn(i64) -> Option<f32>, passes: i64) -> Vec<Step> {
    after_a_stepped_hand_over_with(after, passes, PASS_US, &bench())
}

/// **The same, the loop's passes `pass_us` apart and under `parameters`**: the spin-up's passes
/// still a millisecond apart, on the bench's parameters.
fn after_a_stepped_hand_over_with(
    after: impl Fn(i64) -> Option<f32>,
    passes: i64,
    pass_us: i64,
    parameters: &LoopParameters,
) -> Vec<Step> {
    let mut speed_loop = from_rest(6_000.0);
    let handed = run(&mut speed_loop, 6_000.0, 900_000, |time_us| match time_us {
        0..=500_000 => Some(0.0),
        _ => Some(2_000.0),
    });
    let handed = hand_over(&handed).expect("handed over");
    assert_eq!(handed.time_us, 900_000);
    assert_eq!(throttle_of(handed.step), 204);
    assert_eq!(handed.set_point_rpm, 2_000.0);
    let mut steps = Vec::new();
    // `as f32` then a division: the pass's time in seconds, as motor.rs hands it over.
    let elapsed_s = pass_us as f32 / 1.0e6;
    for count in 1..=passes {
        let time_us = 900_000 + count * pass_us;
        steps.push(speed_loop.pass(time_us, after(count), elapsed_s, 6_000.0, parameters));
    }
    steps
}

/// **After a stepped hand-over the loop stays at 252 or below for 1,000 zero crosses**: the
/// motor held at 2,000 RPM, 6 pole pairs, makes 6 × 6 × 2,000 ÷ 60 = 1,200 crosses a second, 1.2
/// a pass; the set point ramps on toward 6,000, so the loop asks more than 252 from its 135th
/// pass and is held there, `throttle_limited`, its integral waiting, until its 834th, where the
/// crosses pass 1,000: then it sends what it asks, 456, which is `feed_forward` × 3,668, plus
/// `kp` × 1,668, plus the integral as it stood when the hold began, 62; an integral wound up
/// meanwhile would have asked about 790.
#[test]
fn a_stepped_hand_over_holds_the_loop_at_252_for_1_000_zero_crosses() {
    let steps = after_a_stepped_hand_over(|_| Some(2_000.0), 900);
    let mut first_held = None;
    for (index, step) in steps[..833].iter().enumerate() {
        let throttle = throttle_of(*step);
        assert!(throttle <= 252, "pass {}: {throttle}", index + 1);
        match (first_held, step) {
            (None, Step::Throttle { limited: true, .. }) => first_held = Some(index + 1),
            (Some(_), _) => assert_eq!(
                *step,
                Step::Throttle {
                    throttle: 252,
                    limited: true
                },
                "pass {}",
                index + 1
            ),
            _ => {}
        }
    }
    assert_eq!(first_held, Some(135));
    assert_eq!(
        steps[833],
        Step::Throttle {
            throttle: 456,
            limited: false
        }
    );
    for step in &steps[833..] {
        assert!(throttle_of(*step) > 252);
    }
}

/// **The crosses count only what the motor can have made**: a garbled reply of 5,000,000 RPM in
/// the 100th pass counts as the set point, 2,200, not as the 3,000 crosses it would make, so the
/// hold still ends in the 834th pass; passes with no fresh reply count nothing, so 100 of them
/// put it off by 100 passes, to the 934th; and passes 2 ms apart count twice as many, 2.4 each,
/// so that it ends in the 417th, after the same 0.83 s.
#[test]
fn the_crosses_count_no_garbled_reply_and_no_silence() {
    let garbled = after_a_stepped_hand_over(
        |count| match count {
            100 => Some(5_000_000.0),
            _ => Some(2_000.0),
        },
        834,
    );
    assert_eq!(throttle_of(garbled[832]), 252);
    assert!(throttle_of(garbled[833]) > 252);

    let silent = after_a_stepped_hand_over(
        |count| match count {
            200..=299 => None,
            _ => Some(2_000.0),
        },
        934,
    );
    for step in &silent[199..299] {
        assert_eq!(*step, Step::Keep);
    }
    assert_eq!(throttle_of(silent[932]), 252);
    assert!(throttle_of(silent[933]) > 252);

    let slower = after_a_stepped_hand_over_with(|_| Some(2_000.0), 417, 2_000, &bench());
    assert_eq!(throttle_of(slower[415]), 252);
    assert!(throttle_of(slower[416]) > 252);
}

/// **The hold is a ceiling over the ceiling, never under it**: with `throttle_max` at 230, below
/// 252, the loop after a stepped hand-over is held at 230, `throttle_limited`, through the hold and
/// after it alike.
#[test]
fn the_hold_never_lifts_a_lower_ceiling() {
    let mut low = bench();
    low.throttle_max = 230;
    let steps = after_a_stepped_hand_over_with(|_| Some(2_000.0), 1_000, PASS_US, &low);
    for count in [400, 833, 834, 1_000] {
        assert_eq!(
            steps[count - 1],
            Step::Throttle {
                throttle: 230,
                limited: true
            },
            "pass {count}"
        );
    }
}

/// **No hold without a spin-up, nor after one held above 252**: the loop entered at a motor
/// already turning at 4,000 RPM sends `feed_forward` × 4,002 + `kp` × 2, 302, at once; and at
/// 4.5 V, the start throttle 276 -- AM32's input 323, where a start with more than 10 blind steps
/// would already have been cut -- is handed over at 100 ms and the loop's next throttle, 276, is
/// no ceiling's.
#[test]
fn no_hold_without_a_spin_up_nor_after_one_above_252() {
    let mut turning = SpeedLoop::from_open_loop(
        Some(4_000.0),
        0,
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert_eq!(
        turning.pass(0, Some(4_000.0), PASS_S, 6_000.0, &bench()),
        Step::Throttle {
            throttle: 302,
            limited: false
        }
    );

    let mut low = bench();
    low.feed_forward = 1999.0 / (2_900.0 * 4.5);
    let mut speed_loop = from_rest(3_000.0);
    let mut handed_at_us = None;
    let mut time_us = 0;
    while handed_at_us.is_none() {
        let step = speed_loop.pass(time_us, Some(2_000.0), PASS_S, 3_000.0, &low);
        assert_eq!(throttle_of(step), 276, "at {time_us} us");
        if !speed_loop.spinning_up() {
            handed_at_us = Some(time_us);
        }
        time_us += PASS_US;
    }
    assert_eq!(handed_at_us, Some(100_000));
    for pass in 1..=200 {
        let step = speed_loop.pass(
            100_000 + pass * PASS_US,
            Some(2_000.0),
            PASS_S,
            3_000.0,
            &low,
        );
        match step {
            Step::Throttle {
                throttle,
                limited: false,
            } => assert!(throttle >= 276, "pass {pass}: {throttle}"),
            other => panic!("pass {pass}: {other:?}"),
        }
    }
}

/// **The motor alone never feels the hold**: on the model of the bench's motor of
/// [`a_whole_start_on_a_model_of_the_bench_motor`], from rest toward 5,950 RPM, a down leg's
/// first point after a zero at the turn, the loop asks more than 252 only after the motor has made
/// the 1,000 zero crosses, about 28 revolutions, so no pass is `throttle_limited`, and the motor
/// is within 0.5 % of 5,950 by 4 s, as with no hold.
#[test]
fn the_motor_alone_never_feels_the_hold() {
    let target_rpm = 5_950.0;
    let mut speed_loop = from_rest(target_rpm);
    let mut rpm: f32 = 0.0;
    let mut revolutions = None;
    let mut first_above_252 = None;
    let mut time_us = 0;
    while time_us <= 4_000_000 {
        let reply = match time_us < 100_000 {
            true => 1_300.0 / POLE_PAIRS as f32,
            false => rpm,
        };
        let step = speed_loop.pass(time_us, Some(reply), PASS_S, target_rpm, &bench());
        let throttle = match step {
            Step::Throttle { throttle, limited } => {
                assert!(!limited, "at {time_us} us");
                f32::from(throttle)
            }
            other => panic!("at {time_us} us: {other:?}"),
        };
        // Revolutions from the pass after the hand-over, as the loop counts its crosses.
        revolutions = match (revolutions, speed_loop.spinning_up()) {
            (None, false) => Some(0.0),
            (Some(made), _) => Some(made + rpm / 60.0 * PASS_S),
            (None, true) => None,
        };
        if throttle > 252.0 && first_above_252.is_none() {
            first_above_252 = revolutions;
        }
        if time_us >= 100_000 {
            let steady_rpm = (16.5 * (throttle - 35.0)).max(0.0);
            rpm += (steady_rpm - rpm) * PASS_S / 0.15;
        } else {
            rpm = 1_300.0 / POLE_PAIRS as f32;
        }
        time_us += PASS_US;
    }
    let made = first_above_252.expect("past 252");
    let needed = speed_loop::CLEARING_CROSSES / (6.0 * POLE_PAIRS as f32);
    assert!(made > needed, "{made} revolutions, {needed} needed");
    assert!((rpm - target_rpm).abs() <= 0.005 * target_rpm, "{rpm}");
}

/// **The heavy propeller as a rotor, fitted to its run** (estimates): 2,900 kv at 9.132 V;
/// 0.66 Ω, the effective resistance at its 6,700 RPM point, throttle 1,184 and 2.76 A from the
/// supply, 4.7 A in the motor; a drag torque growing as the speed's square, all the motor's
/// 15.5 mN·m there; an inertia that gives the good start's 1,240 RPM/s at 136 near 500 RPM. No
/// braking, as complementary PWM is off: a current below zero is none. Its speed one pass of
/// `PASS_S` on, from `rpm` at `throttle`.
fn heavy_rotor(rpm: f32, throttle: f32) -> f32 {
    let torque_per_amp = 60.0 / (2.0 * std::f32::consts::PI * 2_900.0);
    let amps = |rpm: f32, throttle: f32| {
        let volts = throttle / 1999.0 * 9.132 - rpm / 2_900.0;
        (volts / 0.66).max(0.0)
    };
    let drag_per_rpm_squared = torque_per_amp * amps(6_700.0, 1_184.0) / (6_700.0 * 6_700.0);
    let torque = |rpm: f32, throttle: f32| {
        torque_per_amp * amps(rpm, throttle) - drag_per_rpm_squared * rpm * rpm
    };
    // kg·m²: the torque at 136 and 500 RPM over 1,240 RPM/s in rad/s².
    let rad_per_s_per_rpm = 2.0 * std::f32::consts::PI / 60.0;
    let inertia = torque(500.0, 136.0) / (1_240.0 * rad_per_s_per_rpm);
    (rpm + torque(rpm, throttle) / inertia * PASS_S / rad_per_s_per_rpm).max(0.0)
}

/// **The case the hold is for, on that rotor**: from rest toward 2,200 RPM, a run's first point,
/// every reply zero for 0.5 s and the first attempt failed, the rotor never caught by it; the
/// second at 204 from 0.8 s, the rotor caught 0.1 s later and following the throttle sent from
/// there, AM32 replying zero below 153 RPM. It is handed over at 204 near 1,000 RPM, and the
/// loop, its integral 204 less `feed_forward` × that slow set point, asks more than 252 within
/// 0.25 s -- where AM32, its count of blind steps not yet forgotten, would cut the motor -- and is
/// held at 252, `throttle_limited`, until the rotor has made the 1,000 zero crosses,
/// 28 revolutions, 1 s after the hand-over; past 252 only after that. The same integral then
/// carries the motor about 8 % past 2,200 -- 12 % on this model with no hold, the loop climbing
/// past 252 at once -- and it is within 0.5 % of 2,200 from 5 s on.
#[test]
fn a_heavy_rotor_caught_by_a_second_attempt_is_held_at_252_for_28_revolutions() {
    let target_rpm = 2_200.0;
    let needed = speed_loop::CLEARING_CROSSES / (6.0 * POLE_PAIRS as f32);
    let mut speed_loop = from_rest(target_rpm);
    let mut rpm: f32 = 0.0;
    let mut handed = None;
    let mut revolutions: Option<f32> = None;
    let mut held_passes = 0;
    let mut first_above_252 = None;
    let mut highest_rpm: f32 = 0.0;
    let mut time_us = 0;
    while time_us <= 6_000_000 {
        let step = speed_loop.pass(time_us, am32_reply(rpm), PASS_S, target_rpm, &bench());
        // The failed attempt's pass sends zero, as its pause does.
        let (throttle, limited) = match step {
            Step::Throttle { throttle, limited } => (throttle, limited),
            Step::AttemptFailed { .. } => (0, false),
            other => panic!("at {time_us} us: {other:?}"),
        };
        // Revolutions from the pass after the hand-over, as the loop counts its crosses.
        revolutions = match (revolutions, speed_loop.spinning_up()) {
            (None, false) => {
                handed = Some((time_us, throttle));
                Some(0.0)
            }
            (Some(made), _) => Some(made + rpm / 60.0 * PASS_S),
            (None, true) => None,
        };
        if let Some(made) = revolutions {
            if made < needed && limited {
                assert_eq!(throttle, 252, "at {time_us} us");
                held_passes += 1;
            }
            if throttle > 252 && first_above_252.is_none() {
                assert!(made >= needed, "at {time_us} us: {made} revolutions");
                first_above_252 = Some(time_us);
            }
        }
        if time_us >= 900_000 {
            rpm = heavy_rotor(rpm, f32::from(throttle));
        }
        highest_rpm = highest_rpm.max(rpm);
        if time_us >= 5_000_000 {
            assert!(
                (rpm - target_rpm).abs() <= 0.005 * target_rpm,
                "at {time_us} us: {rpm}"
            );
        }
        time_us += PASS_US;
    }
    let (handed_at_us, handed_throttle) = handed.expect("handed over");
    assert_eq!(handed_throttle, 204, "handed over at {handed_at_us} us");
    assert!(held_passes >= 500, "held in {held_passes} passes");
    let first_above_252 = first_above_252.expect("past 252 after the hold");
    assert!(
        first_above_252 - handed_at_us >= 900_000,
        "{first_above_252}"
    );
    assert!(highest_rpm < 1.1 * target_rpm, "{highest_rpm}");
}
