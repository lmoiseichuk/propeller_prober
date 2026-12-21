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
//! regulates as it always did.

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
}

/// The public items with their exact types, so that a change to one stops this file from
/// compiling.
#[test]
fn the_interface() {
    let _: fn(Option<f32>, f32, u32) -> bool = speed_loop::needs_spin_up;
    let _: fn(f32, f32, u32) -> u16 = speed_loop::start_throttle;
    let _: fn(f32, u32) -> (f32, f32) = speed_loop::band;
    let _: fn(f32, f32, f32) -> bool = speed_loop::integrates;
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
/// 1,000 to 1,500 electrical RPM, the motor lost, then zeros -- the spin-up sends 136 in every
/// pass, where the loop climbed 1, 14, 32 ... 161 and wound up to 572; the set point stays 0, no
/// motor still in AM32's open loop is handed to the loop, and the timeout ends it at 2 s if
/// `no_rotation`, 0.5 s after the zeros begin, has not.
#[test]
fn the_failing_ramp_cannot_happen() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        Some(trace_rpm(&FAILED_START, time_us))
    });
    assert_eq!(passes.len(), 2_001);
    for pass in &passes[..2_000] {
        assert_eq!(
            pass.step,
            Step::Throttle {
                throttle: 136,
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
#[test]
fn a_motor_left_in_am32_s_open_loop_times_out_at_2_s() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 3_000_000, |time_us| {
        Some(trace_rpm(&THROTTLE_60, time_us))
    });
    assert_eq!(spinning(&passes).len(), 2_001);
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

/// **The timeout counts from the spin-up's first pass**, not from any clock before it: a
/// spin-up that begins at 5 s gives up at 7 s.
#[test]
fn the_timeout_counts_from_the_first_pass() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let mut pass = |time_us| speed_loop.pass(time_us, Some(0.0), PASS_S, TARGET_RPM, &bench());
    assert_eq!(throttle_of(pass(5_000_000)), 136);
    assert_eq!(throttle_of(pass(6_999_000)), 136);
    assert_eq!(pass(7_000_000), Step::GiveUp { waited_ms: 2_000 });
}

/// **No rotation**: every reply reads zero -- a phase lead open, a jammed propeller. The spin-up
/// holds its one throttle and never hands over, so the motor's `no_rotation` rule, which counts
/// from the throttle's rise, stops it at 0.5 s.
#[test]
fn no_rotation_is_never_a_start() {
    let mut speed_loop = from_rest(TARGET_RPM);
    let passes = run(&mut speed_loop, TARGET_RPM, 1_999_000, |_| Some(0.0));
    assert_eq!(passes.len(), 2_000);
    for pass in &passes {
        assert!(pass.spinning_up);
        assert_eq!(throttle_of(pass.step), 136);
    }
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
