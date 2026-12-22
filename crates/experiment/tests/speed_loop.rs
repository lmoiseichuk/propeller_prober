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
//! hands over at the speed held, with no bump; it gives up at 2 s; a reply of no speed, none at
//! all, or AM32's open-loop speed is never taken for a start; and the loop then ramps and
//! regulates as it always did. A heavy propeller's starts, a printed toroid of 6 g on the same
//! bench, add the zeros: every reply zero for 0.5 s steps the spin-up's throttle, twice at most
//! and never past 252, and motor.rs's zero-reply rule, modelled here in motor.rs's order of a
//! pass, leaves those zeros to the spin-up and its 2 s.

use experiment::speed_loop::{self, LoopParameters, SpeedLoop, Step};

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

/// The module's numbers.
#[test]
fn the_numbers_are_the_modules() {
    assert_eq!(speed_loop::FLOOR_SHARE, 0.5);
    assert_eq!(speed_loop::FLOOR_ELECTRICAL_RPM, 3_000.0);
    assert_eq!(speed_loop::CEILING_SHARE, 2.0);
    assert_eq!(speed_loop::HOLD_US, 100_000);
    assert_eq!(speed_loop::TIMEOUT_US, 2_000_000);
    assert_eq!(speed_loop::MEDIAN_OF, 5);
    assert_eq!(speed_loop::STILL_LIMIT_MS, 500);
    assert_eq!(speed_loop::STILL_US, 500_000);
    assert_eq!(speed_loop::STEP_SHARE, 0.5);
    assert_eq!(speed_loop::MAX_STEPS, 2);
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
    let _: fn() -> SpeedLoop = SpeedLoop::off;
    let _: fn(Option<f32>, f32, f32, u32, u32) -> SpeedLoop = SpeedLoop::from_open_loop;
    let _: fn(&SpeedLoop) -> f32 = SpeedLoop::set_point_rpm;
    let _: fn(&SpeedLoop) -> bool = SpeedLoop::spinning_up;
    let _: fn(&mut SpeedLoop, i64, Option<f32>, f32, f32, &LoopParameters) -> Step =
        SpeedLoop::pass;
    match Step::Keep {
        Step::Throttle { throttle, limited } => {
            let _: (u16, bool) = (throttle, limited);
        }
        Step::Keep => {}
        Step::GiveUp { waited_ms } => {
            let _: i64 = waited_ms;
        }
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
    let mut mistyped =
        SpeedLoop::from_open_loop(Some(0.0), TARGET_RPM, 18_000.0, POLE_PAIRS, SPEED_CAP_RPM);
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
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(!turning.spinning_up());
    assert_eq!(turning.set_point_rpm(), 3_000.0);
    let garbled = SpeedLoop::from_open_loop(
        Some(5_000_000.0),
        6_000.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    assert!(garbled.spinning_up());
    assert_eq!(garbled.set_point_rpm(), 0.0);
    let unknown =
        SpeedLoop::from_open_loop(None, 6_000.0, LOWEST_STEADY_RPM, POLE_PAIRS, SPEED_CAP_RPM);
    assert!(unknown.spinning_up());
}

/// **The failing ramp cannot happen**: through the loop's failed start -- AM32's open loop at
/// 1,000 to 1,500 electrical RPM, the motor lost, its last reply above zero at 399 ms, then zeros
/// -- the spin-up sends 136 while AM32 reports a speed and for 0.5 s of zeros after, where the
/// loop climbed 1, 14, 32 ... 161 and wound up to 572; then its two steps, 204 at 899 ms and 252
/// at 1,399 ms, and nothing else; the set point stays 0, no motor still in AM32's open loop is
/// handed to the loop, and the timeout ends it at 2 s.
#[test]
fn the_failing_ramp_cannot_happen() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        Some(trace_rpm(&FAILED_START, time_us))
    });
    assert_eq!(passes.len(), 2_001);
    for pass in &passes[..2_000] {
        let throttle = match pass.time_us {
            0..=898_999 => 136,
            899_000..=1_398_999 => 204,
            _ => 252,
        };
        assert_eq!(
            pass.step,
            Step::Throttle {
                throttle,
                limited: false
            },
            "at {} us",
            pass.time_us
        );
        assert_eq!(pass.set_point_rpm, 0.0);
        assert!(pass.spinning_up);
    }
    let last = passes[2_000];
    assert_eq!(last.time_us, 2_000_000);
    assert_eq!(last.step, Step::GiveUp { waited_ms: 2_000 });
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

/// **The timeout**: the speeds manual throttle 60 gave, AM32's open loop at about 1,300
/// electrical RPM for 2.45 s, below the band all along. The spin-up holds its throttle to 1.999 s
/// and gives up at 2 s, before AM32 gives up its own open loop, its value the 2,000 ms waited.
/// Every reply reads a speed, so it never steps: a throttle that moves while AM32 turns the
/// motor in its open loop can lose it.
#[test]
fn a_motor_left_in_am32_s_open_loop_times_out_at_2_s() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        Some(trace_rpm(&THROTTLE_60, time_us))
    });
    assert_eq!(spinning(&passes).len(), 2_001);
    for pass in &passes[..2_000] {
        assert_eq!(throttle_of(pass.step), 136, "at {} us", pass.time_us);
    }
    let last = passes[passes.len() - 1];
    assert_eq!(last.time_us, 2_000_000);
    assert_eq!(last.step, Step::GiveUp { waited_ms: 2_000 });
}

/// **AM32's open loop is never a start, whatever the lowest steady speed**: the band's floor is
/// never below 3,000 electrical RPM, 500 RPM at 6 pole pairs, so with a lowest steady speed of
/// 300 or 400 RPM -- in the member's range -- manual throttle 60's open loop, 200 to 240 RPM,
/// still times out at 2 s; at the bench's 1,800 the floor is half of it, 900 RPM.
#[test]
fn am32_s_open_loop_is_never_a_start_whatever_the_lowest_steady_speed() {
    assert_eq!(speed_loop::band(300.0, POLE_PAIRS), (500.0, 600.0));
    assert_eq!(speed_loop::band(400.0, POLE_PAIRS), (500.0, 800.0));
    assert_eq!(speed_loop::band(1_800.0, POLE_PAIRS), (900.0, 3_600.0));
    for lowest_steady_rpm in [300.0, 400.0] {
        let mut speed_loop = SpeedLoop::from_open_loop(
            Some(0.0),
            TARGET_RPM,
            lowest_steady_rpm,
            POLE_PAIRS,
            SPEED_CAP_RPM,
        );
        let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
            Some(trace_rpm(&THROTTLE_60, time_us))
        });
        assert!(hand_over(&passes).is_none(), "at {lowest_steady_rpm} RPM");
        let last = passes[passes.len() - 1];
        assert_eq!(
            (last.time_us, last.step),
            (2_000_000, Step::GiveUp { waited_ms: 2_000 }),
            "at {lowest_steady_rpm} RPM"
        );
    }
}

/// **The timeout and the steps count from the spin-up's first pass**, not from any clock before
/// it: a spin-up that begins at 5 s, every reply zero, steps at 5.5 s and 6 s and gives up at 7 s.
#[test]
fn the_timeout_counts_from_the_first_pass() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let mut pass = |time_us| speed_loop.pass(time_us, Some(0.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(pass(5_000_000)), 136);
    assert_eq!(throttle_of(pass(5_499_000)), 136);
    assert_eq!(throttle_of(pass(5_500_000)), 204);
    assert_eq!(throttle_of(pass(5_999_000)), 204);
    assert_eq!(throttle_of(pass(6_000_000)), 252);
    assert_eq!(throttle_of(pass(6_999_000)), 252);
    assert_eq!(pass(7_000_000), Step::GiveUp { waited_ms: 2_000 });
}

/// **No rotation**: every reply reads zero -- a phase lead open, a jammed propeller. The spin-up
/// never hands over: 136 for 0.5 s, 204 for 0.5 s, 252 for 1 s, never more, and it gives up at
/// 2 s, `no_rotation`, before motor.rs's zero-reply rule, whose limit during a spin-up is the
/// same 2 s, counted from the same first pass, and passed only after it.
#[test]
fn no_rotation_is_never_a_start() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |_| Some(0.0));
    assert_eq!(passes.len(), 2_001);
    for pass in &passes[..2_000] {
        assert!(pass.spinning_up);
        let throttle = match pass.time_us {
            0..=499_999 => 136,
            500_000..=999_999 => 204,
            _ => 252,
        };
        assert_eq!(throttle_of(pass.step), throttle, "at {} us", pass.time_us);
    }
    assert_eq!(passes[2_000].step, Step::GiveUp { waited_ms: 2_000 });
    let (ending, _) = start_under_motor_rules(|_| Some(0.0), SpeedLoop::still_too_long);
    assert_eq!(
        ending,
        Ending::GaveUp {
            at_us: 2_000_000,
            waited_ms: 2_000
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
/// ring, which would make the median 3,000 were they counted.
#[test]
fn the_hand_overs_median_is_the_new_runs_alone() {
    let mut speed_loop = from_rest(TARGET_RPM);
    for time_us in [0, 20_000, 40_000, 60_000, 80_000] {
        assert!(speed_loop.spinning_up());
        speed_loop.pass(time_us, Some(3_000.0), 0.02, TARGET_RPM, &bench());
    }
    speed_loop.pass(90_000, None, 0.01, TARGET_RPM, &bench());
    speed_loop.pass(100_000, Some(1_700.0), 0.01, TARGET_RPM, &bench());
    assert!(speed_loop.spinning_up());
    speed_loop.pass(200_000, Some(1_700.0), 0.1, TARGET_RPM, &bench());
    assert!(!speed_loop.spinning_up());
    assert_eq!(speed_loop.set_point_rpm(), 1_700.0);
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

// --- a heavy propeller: the zeros and the steps ----------------------------------------------

/// **How a start from rest ends**, in motor.rs's order of a pass.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ending {
    /// motor.rs's zero-reply rule stopped the motor, `no_rotation`, its value the ms still.
    ZeroReplyRule { at_us: i64, still_ms: i64 },
    /// The spin-up gave up, `no_rotation`, its value the ms since it began.
    GaveUp { at_us: i64, waited_ms: i64 },
    /// The loop took the motor, at the throttle the spin-up held.
    HandedOver { at_us: i64, throttle: u16 },
}

/// **A start from rest toward 2,200 RPM, a run's first point, in motor.rs's order of a pass**: its
/// limits first, the zero-reply rule among them -- the ms since the throttle's rise in the first
/// pass, or since the last reply above zero, handed to `stops` with the loop, as motor.rs hands
/// them to [`SpeedLoop::still_too_long`] -- then the loop's pass. A reply above zero stamps the
/// time first, as the DShot thread does before the pass reads it. `stops` is that method, or a
/// stand-in for the rule as it was, 500 ms whatever the loop does. Bounded at 10 s, so that a
/// start that never ends fails the test rather than hanging it.
fn start_under_motor_rules(
    speed_at: impl Fn(i64) -> Option<f32>,
    stops: impl Fn(&SpeedLoop, u32) -> bool,
) -> (Ending, Vec<Pass>) {
    let target_rpm = 2_200.0;
    let mut speed_loop = from_rest(target_rpm);
    let mut passes = Vec::new();
    let mut last_turning_us: Option<i64> = None;
    let mut time_us = 0;
    while time_us <= 10_000_000 {
        let rpm = speed_at(time_us);
        match rpm {
            Some(rpm) if rpm > 0.0 => last_turning_us = Some(time_us),
            _ => {}
        }
        // The throttle rises in the first pass, after its limits: the rule judges from the next.
        if time_us > 0 {
            let still_us = match last_turning_us {
                Some(last_turning_us) => time_us - last_turning_us,
                None => time_us,
            };
            let still_ms = still_us / 1_000;
            // `try_from`: the ms still, at most 10,000 here, fit a `u32`, as motor.rs's do.
            let still_ms_u32 = u32::try_from(still_ms).expect("the ms still fit a u32");
            if stops(&speed_loop, still_ms_u32) {
                return (
                    Ending::ZeroReplyRule {
                        at_us: time_us,
                        still_ms,
                    },
                    passes,
                );
            }
        }
        let step = speed_loop.pass(time_us, rpm, PASS_S, target_rpm, &bench());
        passes.push(Pass {
            time_us,
            step,
            set_point_rpm: speed_loop.set_point_rpm(),
            spinning_up: speed_loop.spinning_up(),
        });
        match step {
            Step::GiveUp { waited_ms } => {
                return (
                    Ending::GaveUp {
                        at_us: time_us,
                        waited_ms,
                    },
                    passes,
                )
            }
            Step::Throttle { throttle, .. } if !speed_loop.spinning_up() => {
                return (
                    Ending::HandedOver {
                        at_us: time_us,
                        throttle,
                    },
                    passes,
                )
            }
            _ => {}
        }
        time_us += PASS_US;
    }
    panic!("no ending in 10 s");
}

/// The zero-reply rule as it was: more than 0.5 s, whatever the loop does.
fn the_old_rule(_speed_loop: &SpeedLoop, still_ms: u32) -> bool {
    still_ms > 500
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

/// **The zero-reply rule, as the loop decides it for motor.rs**: during a spin-up it waits the
/// spin-up's own 2 s, stopping at 2,001 ms and not at 2,000; outside one -- the loop off, as at
/// arming, a stop or under `throttle`; the loop entered at a turning motor; and after a spin-up's
/// hand-over -- it stops at 501 ms and not at 500.
#[test]
fn the_zero_reply_rule_waits_for_the_spin_up() {
    let spinning_up = from_rest(TARGET_RPM);
    assert!(spinning_up.spinning_up());
    assert!(!spinning_up.still_too_long(2_000));
    assert!(spinning_up.still_too_long(2_001));

    let mut handed_over = from_rest(TARGET_RPM);
    let passes = run(&mut handed_over, TARGET_RPM, 100_000, |_| Some(3_000.0));
    assert!(hand_over(&passes).is_some());
    let turning = SpeedLoop::from_open_loop(
        Some(3_000.0),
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
        assert!(speed_loop.still_too_long(2_001));
    }
}

/// **The heavy propeller's two failed starts, reproduced, and what they get now**: under the rule
/// as it was, the zero-reply rule stops them 784 and 828 ms after the rise, both at 501 ms -- the
/// bench's stop lines, to the millisecond from the point's event. Now that rule waits, and the
/// spin-up steps where it stopped: 204 at 783 and 827 ms, 252 0.5 s later; with no reply above
/// zero after, it gives up at 2 s, `no_rotation`.
#[test]
fn the_heavy_propellers_failed_starts_get_the_spin_ups_2_s() {
    for (last_us, stopped_us, first_step_us) in
        [(283_000, 784_000, 783_000), (327_000, 828_000, 827_000)]
    {
        let (ending, _) = start_under_motor_rules(heavy_lost(last_us), the_old_rule);
        assert_eq!(
            ending,
            Ending::ZeroReplyRule {
                at_us: stopped_us,
                still_ms: 501
            }
        );

        let (ending, passes) =
            start_under_motor_rules(heavy_lost(last_us), SpeedLoop::still_too_long);
        assert_eq!(
            ending,
            Ending::GaveUp {
                at_us: 2_000_000,
                waited_ms: 2_000
            }
        );
        for pass in &passes[..2_000] {
            let throttle = match pass.time_us {
                time_us if time_us < first_step_us => 136,
                time_us if time_us < first_step_us + 500_000 => 204,
                _ => 252,
            };
            assert_eq!(throttle_of(pass.step), throttle, "at {} us", pass.time_us);
        }
    }
}

/// **The heavy propeller's good start, as a model, under both rules**: its first reply above
/// zero at 334 ms, in the band from 936 ms, handed over 100 ms later at 136, no step taken -- a
/// start both rules let through. The same start 0.2 s later, its first reply at 534 ms, is the
/// one the rule as it was cut: stopped at 501 ms, nothing reported yet. Now it gets its first
/// step at 500 ms and is handed over at 1,236 ms at 204 (the model ignoring the step's torque).
/// That step lands on a rotor the model has caught at 410 ms but whose replies still read zero,
/// below the 153 RPM AM32's reply carries: the risk the steps take where they cannot see it,
/// which the bench has not yet shown either way.
#[test]
fn a_heavy_start_two_tenths_slower_is_no_longer_stopped() {
    // The two fn items, of two types, made one fn pointer type so that an array holds both.
    let rules: [fn(&SpeedLoop, u32) -> bool; 2] = [the_old_rule, SpeedLoop::still_too_long];
    for stops in rules {
        let (ending, passes) = start_under_motor_rules(heavy_good_start(0), stops);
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
    }

    let (ending, _) = start_under_motor_rules(heavy_good_start(200_000), the_old_rule);
    assert_eq!(
        ending,
        Ending::ZeroReplyRule {
            at_us: 501_000,
            still_ms: 501
        }
    );
    let (ending, _) = start_under_motor_rules(heavy_good_start(200_000), SpeedLoop::still_too_long);
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 1_236_000,
            throttle: 204
        }
    );
}

/// **A heavy propeller caught after its first step, as a model**: the first failed start's
/// zeros, the step to 204 at 783 ms, the rotor caught 0.2 s later and speeding up at 1.5 times
/// the good start's 1,240 RPM/s, as 204 is 1.5 times 136. Handed over inside the 2 s, at 204,
/// with no bump: the loop's throttle at its set point is the 204 held.
#[test]
fn a_heavy_propeller_caught_after_a_step_hands_over_with_no_bump() {
    let speed_at = |time_us: i64| match time_us {
        264_000..=283_000 => Some(300.0),
        0..=983_000 => Some(0.0),
        _ => am32_reply(1_860.0 * (time_us - 983_000) as f32 / 1.0e6),
    };
    let (ending, passes) = start_under_motor_rules(speed_at, SpeedLoop::still_too_long);
    assert_eq!(
        ending,
        Ending::HandedOver {
            at_us: 1_567_000,
            throttle: 204
        }
    );
    let handed = passes[passes.len() - 1];
    // The median of the last five replies, the speed at 1,565 ms.
    assert_eq!(handed.set_point_rpm, speed_at(1_565_000).expect("a reply"));
    // The speed loop again, the motor at the set point: the ramp's first step, 2 RPM, asks its
    // feed-forward, 0.15, and kp × 2, 0.14, above the 204 held, which rounds to 204.
    let mut speed_loop = SpeedLoop::from_open_loop(
        Some(0.0),
        2_200.0,
        LOWEST_STEADY_RPM,
        POLE_PAIRS,
        SPEED_CAP_RPM,
    );
    for pass in &passes {
        speed_loop.pass(
            pass.time_us,
            speed_at(pass.time_us),
            PASS_S,
            2_200.0,
            &bench(),
        );
    }
    assert!(!speed_loop.spinning_up());
    let next = speed_loop.pass(
        1_568_000,
        Some(handed.set_point_rpm),
        PASS_S,
        2_200.0,
        &bench(),
    );
    assert_eq!(throttle_of(next), 204);
}

/// **A step's hand-over has no bump**: every reply zero for 0.5 s, the step to 204, then a steady
/// 1,700 RPM from the next pass: the loop takes over 100 ms later at 1,700 and 204, its integral
/// 204 less `feed_forward` × 1,700, so that its throttle there is 204.
#[test]
fn a_hand_over_after_a_step_takes_the_stepped_throttle() {
    let mut speed_loop = from_rest(TARGET_RPM);
    // Run to the hand-over's pass, and no further, so that the next pass is the loop's first.
    let passes = run(
        &mut speed_loop,
        TARGET_RPM,
        601_000,
        |time_us| match time_us {
            0..=500_000 => Some(0.0),
            _ => Some(1_700.0),
        },
    );
    let handed = hand_over(&passes).expect("handed over");
    assert_eq!(handed.time_us, 601_000);
    assert_eq!(throttle_of(handed.step), 204);
    assert_eq!(handed.set_point_rpm, 1_700.0);
    let next = speed_loop.pass(602_000, Some(1_700.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(next), 204);
}

/// **What counts as still**: no fresh reply, and a speed that is not a number, count as zero; a
/// single reply above zero, however small or garbled, starts the half second again.
#[test]
fn a_reply_above_zero_starts_the_half_second_again() {
    let throttle_at = |speed_at: &dyn Fn(i64) -> Option<f32>, at_us: i64| {
        let mut speed_loop = from_rest(TARGET_RPM);
        let passes = run(&mut speed_loop, TARGET_RPM, at_us, speed_at);
        throttle_of(passes[passes.len() - 1].step)
    };
    let none = |_: i64| None;
    assert_eq!(throttle_at(&none, 499_000), 136);
    assert_eq!(throttle_at(&none, 500_000), 204);
    let not_a_number = |_: i64| Some(f32::NAN);
    assert_eq!(throttle_at(&not_a_number, 500_000), 204);
    let one_reply = |time_us: i64| match time_us {
        400_000 => Some(1.0),
        _ => Some(0.0),
    };
    assert_eq!(throttle_at(&one_reply, 899_000), 136);
    assert_eq!(throttle_at(&one_reply, 900_000), 204);
    assert_eq!(throttle_at(&one_reply, 1_399_000), 204);
    assert_eq!(throttle_at(&one_reply, 1_400_000), 252);
}

/// **The steps' throttles**: half the start throttle a step, twice at most, so at most twice the
/// start throttle -- `feed_forward` × the band's ceiling, 3,600 RPM; never past 252, whose DShot
/// value, 299, is the last under AM32's 300; a start throttle above 252, a supply under about
/// 5 V, kept as it is; and the ceiling of the pass over all. 136, 204 and 252 at 9.132 V; 83, 125
/// and 166 at 15 V; 248 and 252 at 5 V; 276, unstepped, at 4.5 V.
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

/// **A ceiling below a step holds it**, `throttle_limited`: every reply zero, the ceiling 200,
/// the first step's 204 sent as 200, limited, and 252 too.
#[test]
fn the_ceiling_holds_the_steps() {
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
    for time_us in [500_000, 1_000_000] {
        assert_eq!(
            speed_loop.pass(time_us, Some(0.0), PASS_S, TARGET_RPM, &low),
            Step::Throttle {
                throttle: 200,
                limited: true
            },
            "at {time_us} us"
        );
    }
}

// --- after the hand-over: 252 at most until AM32 has forgotten its blind steps -------------

/// **A stepped hand-over at a steady 2,000 RPM, then the loop toward 6,000**: every reply zero
/// for 0.5 s, the step to 204, then 2,000 RPM from the next pass, in the band, handed over 100 ms
/// later, at 601 ms, at 204 and a set point of 2,000. Then one loop pass a millisecond, the reply
/// whatever `after` answers for the pass's count since the hand-over, 1 the first, up to `passes`;
/// the loop's steps, the first the loop's own, at index 0.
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
    let handed = run(&mut speed_loop, 6_000.0, 601_000, |time_us| match time_us {
        0..=500_000 => Some(0.0),
        _ => Some(2_000.0),
    });
    let handed = hand_over(&handed).expect("handed over");
    assert_eq!(handed.time_us, 601_000);
    assert_eq!(throttle_of(handed.step), 204);
    assert_eq!(handed.set_point_rpm, 2_000.0);
    let mut steps = Vec::new();
    // `as f32` then a division: the pass's time in seconds, as motor.rs hands it over.
    let elapsed_s = pass_us as f32 / 1.0e6;
    for count in 1..=passes {
        let time_us = 601_000 + count * pass_us;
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
/// every reply zero for 0.5 s and the step to 204, the rotor caught 0.1 s later and following the
/// throttle sent from there, AM32 replying zero below 153 RPM. It is handed over at 204 near
/// 1,000 RPM, and the loop, its integral 204 less `feed_forward` × that slow set point, asks more
/// than 252 within 0.25 s -- where AM32, its count of 20 blind steps or more not yet forgotten,
/// would cut the motor -- and is held at 252, `throttle_limited`, until the rotor has made the
/// 1,000 zero crosses, 28 revolutions, 1 s after the hand-over; past 252 only after that. The
/// same integral then carries the motor about 8 % past 2,200 -- 12 % on this model with no hold,
/// the loop climbing past 252 at once -- and it is within 0.5 % of 2,200 from 5 s on.
#[test]
fn a_heavy_rotor_caught_after_a_step_is_held_at_252_for_28_revolutions() {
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
        let (throttle, limited) = match step {
            Step::Throttle { throttle, limited } => (throttle, limited),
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
        if time_us >= 600_000 {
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
