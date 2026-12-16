//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report, results.json** (src/results.rs; protocol.md, "The report"), made from
//! points.csv and config.json alone: the zero line through the zeros either side of a dwell,
//! paired in file order; the settled points, each quantity with its own mean speed, and their
//! range across the sweeps, which assumes the sweeps in order; the base's value at a point's speed,
//! the deltas and their percentages; g/W over the power less the idle draw; the room between the
//! two silences; the zeros' spreads; the rows a leg turned at; the head at the experiment's
//! voltage; config.json's facts, forgiving; and the whole document: its members' order, the
//! operator's text read back the same, no NaN, the base found, named, refused or missing, and a
//! note for what the report could not read. Numbers worked by hand are written out with the
//! formula they come from.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s and a `Result`'s outcomes
// spelled out in a `match`, rather than folded into `map` or `ok()`. A test file is a crate of its
// own, so it allows the same lints again.
#![allow(clippy::manual_map, clippy::manual_ok_err)]

use std::io::BufReader;

use experiment::check::Conditions;
use experiment::json::{self, Json};
use experiment::points::MOST_POINTS_IN_A_LEG;
use experiment::points_csv::Row;
use experiment::results::{
    self, Base, Delta, Deltas, Dwell, Facts, Flagged, Head, Problem, PropellerFacts, Quantity,
    Range, Room, RoomPosition, Settled, SettledPoint, Side, Source, SweepFacts, Written, ZeroLine,
    ZeroSpread, ZeroSpreads,
};
use experiment::{
    Excursions, Flag, Flags, Leg, Means, Point, PointsRow, Position, RowKind, Window, WindowKind,
};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id, and its base's.
const ID: &str = "2026-12-06_1510_p08a";
const BASE_ID: &str = "2026-12-06_1420_base01";

// --- rows by hand --------------------------------------------------------------------------------

/// **A row as points_csv.rs reads one**, every value none: each test sets what it needs.
fn empty_row(kind: RowKind) -> Row {
    Row {
        kind: Some(kind),
        sweep: None,
        attempt: None,
        leg: None,
        index: None,
        target_rpm: None,
        target_text: String::new(),
        start_us: None,
        end_us: None,
        flags: Flags::none(),
        flags_text: String::new(),
        thrust_g: None,
        cell_mean: None,
        rpm: None,
        supply_v: None,
        current_a: None,
        power_w: None,
        power_less_idle_w: None,
        sound_dba: [None; 3],
    }
}

/// **A zero's row**: of `sweep` and `attempt`, its window 5 s from `start_s`, its cell's mean and
/// the ESC's idle current.
fn zero_row(
    kind: RowKind,
    sweep: u32,
    attempt: u32,
    start_s: i64,
    cell_mean: Option<f64>,
    current_a: Option<f64>,
) -> Row {
    Row {
        sweep: Some(sweep),
        attempt: Some(attempt),
        start_us: Some(start_s * SECOND_US),
        end_us: Some((start_s + 5) * SECOND_US),
        cell_mean,
        current_a,
        supply_v: Some(9.0),
        ..empty_row(kind)
    }
}

/// **A dwell's row**: its place, its window 5 s from `start_s`, the cell's mean, 9 V and its
/// power; points.csv's own thrust and power less idle, from the last zero, set apart so that a
/// test sees which one the report takes. Eight numbers, each named where a test calls it, as a
/// row has them: Clippy would have fewer.
#[allow(clippy::too_many_arguments)]
fn dwell_row(
    sweep: u32,
    attempt: u32,
    leg: Leg,
    index: u32,
    target_rpm: f64,
    start_s: i64,
    cell_mean: f64,
    power_w: f64,
) -> Row {
    Row {
        sweep: Some(sweep),
        attempt: Some(attempt),
        leg: Some(leg),
        index: Some(index),
        target_rpm: Some(target_rpm),
        target_text: format!("{target_rpm}"),
        start_us: Some(start_s * SECOND_US),
        end_us: Some((start_s + 5) * SECOND_US),
        rpm: Some(target_rpm + 1.0),
        cell_mean: Some(cell_mean),
        supply_v: Some(9.0),
        power_w: Some(power_w),
        thrust_g: Some(-1.0),
        power_less_idle_w: Some(-2.0),
        ..empty_row(RowKind::Dwell)
    }
}

/// **The rows through a zero line**, in order, every dwell finished.
fn through_the_line(counts_per_gram: Option<f64>, rows: &[Row]) -> Vec<Dwell> {
    let mut line = ZeroLine::new(counts_per_gram);
    let mut dwells = Vec::new();
    for row in rows {
        line.push(row, &mut dwells);
    }
    line.finish(&mut dwells);
    dwells
}

/// **A dwell as the settled points take one**: settled unless its flags say otherwise.
fn settled_dwell(
    sweep: u32,
    attempt: u32,
    leg: Leg,
    target_rpm: f64,
    rpm: f64,
    value: f64,
) -> Dwell {
    Dwell {
        sweep: Some(sweep),
        attempt: Some(attempt),
        leg: Some(leg),
        index: Some(1),
        target_rpm: Some(target_rpm),
        rpm: Some(rpm),
        thrust_g: Some(value),
        power_w: Some(value),
        power_less_idle_w: Some(value),
        sound_dba: [Some(value), Some(value), Some(value)],
        grams_per_watt: None,
        flags: Flags::none(),
        flags_text: String::new(),
    }
}

/// A settled point, as [`Settled::points`] gives one.
fn point(target_rpm: f64, rpm: f64, value: f64) -> SettledPoint {
    SettledPoint {
        target_rpm,
        rpm,
        value,
    }
}

// --- the zero line -------------------------------------------------------------------------------

/// **Between two zeros, worked by hand**: the zero before's window from 0 s, its middle 2.5 s; the
/// dwell's from 10 s, 12.5 s; the zero at the turn's from 20 s, 22.5 s. share = (12.5 − 2.5) ÷
/// (22.5 − 2.5) = 0.5, so the zero's cell mean there is 100,000 + (100,100 − 100,000) × 0.5 =
/// 100,050 counts and thrust (100,050 − 95,000) ÷ 1,000 = 5.05 g; the idle current 0.5 + (0.6 −
/// 0.5) × 0.5 = 0.55 A, the power less idle 6.0 − 9.0 × 0.55 = 1.05 W, and g/W 5.05 ÷ 1.05.
#[test]
fn the_zero_line_between_two_zeros() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            zero_row(RowKind::ZeroTurn, 1, 1, 20, Some(100_100.0), Some(0.6)),
        ],
    );
    assert_eq!(dwells.len(), 1);
    let thrust_g = (100_000.0 + (100_100.0 - 100_000.0) * 0.5 - 95_000.0) / 1000.0;
    let less_idle_w = 6.0 - 9.0 * (0.5 + (0.6 - 0.5) * 0.5);
    assert_eq!(dwells[0].thrust_g, Some(thrust_g));
    assert!((thrust_g - 5.05).abs() < 1e-12);
    assert_eq!(dwells[0].power_less_idle_w, Some(less_idle_w));
    assert!((less_idle_w - 1.05).abs() < 1e-12);
    assert_eq!(dwells[0].grams_per_watt, Some(thrust_g / less_idle_w));
    // The rest as points.csv printed it.
    assert_eq!(dwells[0].power_w, Some(6.0));
    assert_eq!(dwells[0].rpm, Some(3001.0));
}

/// **After the last zero**, as a cut experiment's last dwells are: the zero before's value holds.
#[test]
fn the_zero_line_after_the_last_zero_holds_its_value() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            dwell_row(1, 1, Leg::Up, 2, 4000.0, 20, 90_000.0, 6.0),
        ],
    );
    assert_eq!(dwells.len(), 2);
    assert_eq!(dwells[0].thrust_g, Some(5.0));
    assert_eq!(dwells[1].thrust_g, Some(10.0));
    assert_eq!(dwells[1].power_less_idle_w, Some(6.0 - 9.0 * 0.5));
}

/// **A zero after of the next attempt**, as after a stop: the stopped attempt's dwell keeps its
/// zero before's value, no line running across the stop; the retry's dwells take their own zeros.
#[test]
fn a_zero_of_the_next_attempt_is_no_zero_after() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            zero_row(RowKind::ZeroBefore, 1, 2, 60, Some(100_200.0), Some(0.7)),
            dwell_row(1, 2, Leg::Up, 1, 3000.0, 70, 95_000.0, 6.0),
            zero_row(RowKind::ZeroTurn, 1, 2, 80, Some(100_300.0), Some(0.7)),
        ],
    );
    assert_eq!(dwells[0].thrust_g, Some(5.0));
    // Attempt 2's dwell, its middle 72.5 s between 62.5 s and 82.5 s: half way.
    let zero_cell = 100_200.0 + (100_300.0 - 100_200.0) * 0.5;
    assert_eq!(dwells[1].thrust_g, Some((zero_cell - 95_000.0) / 1000.0));
}

/// **A new boot's zero before**: a reset cut boot 1 after a dwell, and boot 2's clock starts again
/// at 0, its first row Retry by id's zero before of the next attempt. File order pairs each dwell
/// with its own boot's zeros, as the analyzer's placement in boots does.
#[test]
fn a_new_boots_zero_before_begins_its_line() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 100, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 110, 95_000.0, 6.0),
            // Boot 2, its clock from 0: the zero before at 30 s, earlier than boot 1's rows.
            zero_row(RowKind::ZeroBefore, 1, 2, 30, Some(100_400.0), Some(0.5)),
            dwell_row(1, 2, Leg::Up, 1, 3000.0, 40, 95_000.0, 6.0),
            zero_row(RowKind::ZeroTurn, 1, 2, 50, Some(100_400.0), Some(0.5)),
        ],
    );
    assert_eq!(dwells[0].thrust_g, Some(5.0));
    assert_eq!(dwells[1].thrust_g, Some(5.4));
}

/// **An empty zero mean**: an empty zero after gives the zero before's value; an empty zero before
/// gives none, and points.csv's own thrust stands.
#[test]
fn an_empty_zero_mean() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            zero_row(RowKind::ZeroTurn, 1, 1, 20, None, None),
            dwell_row(1, 1, Leg::Down, 1, 3500.0, 30, 95_000.0, 6.0),
            zero_row(RowKind::ZeroAfter, 1, 1, 40, Some(100_000.0), Some(0.5)),
        ],
    );
    assert_eq!(dwells[0].thrust_g, Some(5.0));
    assert_eq!(dwells[0].power_less_idle_w, Some(6.0 - 9.0 * 0.5));
    assert_eq!(dwells[1].thrust_g, Some(-1.0));
    assert_eq!(dwells[1].power_less_idle_w, Some(-2.0));
    assert_eq!(dwells[1].grams_per_watt, None);
}

/// **A dwell without a window** is nowhere on the line: points.csv's numbers and no g/W, its place
/// in the file kept; and a zero without a window is no zero of the line.
#[test]
fn a_windowless_dwell_and_a_windowless_zero() {
    let mut windowless = dwell_row(1, 1, Leg::Up, 2, 4000.0, 20, 90_000.0, 6.0);
    windowless.end_us = None;
    let mut windowless_zero = zero_row(RowKind::ZeroTurn, 1, 1, 30, Some(0.0), Some(0.0));
    windowless_zero.start_us = None;
    let dwells = through_the_line(
        Some(1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            windowless,
            windowless_zero,
            dwell_row(1, 1, Leg::Up, 3, 5000.0, 40, 85_000.0, 6.0),
        ],
    );
    assert_eq!(dwells.len(), 3);
    assert_eq!(dwells[1].index, Some(2));
    assert_eq!(dwells[1].thrust_g, Some(-1.0));
    assert_eq!(dwells[1].grams_per_watt, None);
    // The windowless zero moved nothing: the third dwell is still reckoned from the zero before.
    assert_eq!(dwells[2].thrust_g, Some(15.0));
}

/// **No zero before**: no line, points.csv's own numbers, no g/W. And without a usable
/// `counts_per_gram` there is no thrust from the line either, while the power less idle has one.
#[test]
fn no_zero_before_and_no_calibration() {
    let dwells = through_the_line(
        Some(1000.0),
        &[
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            zero_row(RowKind::ZeroTurn, 1, 1, 20, Some(100_000.0), Some(0.5)),
        ],
    );
    assert_eq!(dwells[0].thrust_g, Some(-1.0));
    assert_eq!(dwells[0].power_less_idle_w, Some(-2.0));
    assert_eq!(dwells[0].grams_per_watt, None);
    for counts_per_gram in [None, Some(0.0), Some(f64::INFINITY), Some(f64::NAN)] {
        let dwells = through_the_line(
            counts_per_gram,
            &[
                zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
                dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, 6.0),
            ],
        );
        assert_eq!(dwells[0].thrust_g, Some(-1.0), "{counts_per_gram:?}");
        assert_eq!(dwells[0].power_less_idle_w, Some(6.0 - 9.0 * 0.5));
        assert_eq!(dwells[0].grams_per_watt, None);
    }
}

/// **The line holds at most twice a leg's most dwells and one**, 122, more than any file the board
/// writes has between two zeros: a damaged file's longer segment hands its oldest out at once with
/// its zero before's value, so that no file, however long, is held whole, and the rest stay on the
/// line, all in file order. Here 123 dwells between a zero before at 100,000 counts, its middle at
/// 2.5 s, and a zero after at 100,124 counts, its middle at 1,242.5 s; dwell i's middle is at 10 ×
/// i + 2.5 s, where the line is 100,000 + 124 × 10 × i ÷ 1,240 = 100,000 + i counts, so its thrust
/// is 5 + i ÷ 1,000 g: but dwell 1's 5 g, handed out before the zero after came.
#[test]
fn the_line_holds_at_most_two_legs_of_dwells() {
    let held_most = 2 * (MOST_POINTS_IN_A_LEG + 1);
    let count = held_most + 1;
    assert_eq!(count, 123);
    let mut rows = vec![zero_row(
        RowKind::ZeroBefore,
        1,
        1,
        0,
        Some(100_000.0),
        Some(0.5),
    )];
    for index in 1..=count as u32 {
        rows.push(dwell_row(
            1,
            1,
            Leg::Up,
            index,
            3000.0 + index as f64,
            10 * index as i64,
            95_000.0,
            6.0,
        ));
    }
    rows.push(zero_row(
        RowKind::ZeroAfter,
        1,
        1,
        1240,
        Some(100_124.0),
        Some(0.5),
    ));
    let dwells = through_the_line(Some(1000.0), &rows);
    let mut indexes = Vec::new();
    for dwell in &dwells {
        indexes.push(dwell.index);
    }
    let mut expected = Vec::new();
    for index in 1..=count as u32 {
        expected.push(Some(index));
    }
    assert_eq!(indexes, expected);
    assert_eq!(dwells[0].thrust_g, Some(5.0));
    for (place, thrust_g) in [(1, 5.002), (count - 1, 5.123)] {
        match dwells[place].thrust_g {
            Some(found) => assert!((found - thrust_g).abs() < 1e-9, "{place}: {found}"),
            None => panic!("no thrust at {place}"),
        }
    }
}

/// **A negative calibration**, as bring-up allows either sign: thrust divides by it, signed.
#[test]
fn a_negative_calibration_divides_signed() {
    let dwells = through_the_line(
        Some(-1000.0),
        &[
            zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
            dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 105_000.0, 6.0),
        ],
    );
    assert_eq!(dwells[0].thrust_g, Some(5.0));
}

/// **g/W only where the power less idle is above 0**: at 0 and below, none.
#[test]
fn grams_per_watt_needs_a_power_above_zero() {
    for (power_w, expected) in [(4.5, None), (4.0, None), (5.5, Some(5.0 / (5.5 - 4.5)))] {
        let dwells = through_the_line(
            Some(1000.0),
            &[
                zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), Some(0.5)),
                dwell_row(1, 1, Leg::Up, 1, 3000.0, 10, 95_000.0, power_w),
            ],
        );
        assert_eq!(dwells[0].grams_per_watt, expected, "{power_w} W");
        assert_eq!(dwells[0].power_less_idle_w, Some(power_w - 9.0 * 0.5));
    }
}

// --- the settled points and their ranges ---------------------------------------------------------

/// **Unsettled and aborted dwells are left out; legs, sweeps and attempts are pooled**: 3,000 RPM
/// on the up leg of sweep 1's two attempts and of sweep 2, and 3,500 down; an unsettled and an
/// aborted dwell at 3,000 too, which change nothing.
#[test]
fn settled_points_pool_legs_and_attempts_and_leave_out_the_unsettled() {
    let mut settled = Settled::new();
    let mut unsettled = settled_dwell(1, 1, Leg::Up, 3000.0, 3500.0, 99.0);
    unsettled.flags = Flags::of(&[Flag::Unsettled]);
    let mut aborted = settled_dwell(2, 1, Leg::Up, 3000.0, 3500.0, 99.0);
    aborted.flags = Flags::of(&[Flag::Aborted, Flag::InRange]);
    for dwell in [
        settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0),
        unsettled,
        settled_dwell(1, 1, Leg::Down, 3500.0, 3500.0, 4.0),
        settled_dwell(1, 2, Leg::Up, 3000.0, 3002.0, 2.0),
        aborted,
        settled_dwell(2, 1, Leg::Up, 3000.0, 3004.0, 6.0),
    ] {
        settled.add(&dwell);
    }
    let points = settled.points(Quantity::Thrust);
    assert_eq!(
        points,
        vec![
            point(
                3000.0,
                (3000.0 + 3002.0 + 3004.0) / 3.0,
                (1.0 + 2.0 + 6.0) / 3.0
            ),
            point(3500.0, 3500.0, 4.0)
        ]
    );
    // Sweep 1's value at 3,000 RPM pools its two attempts, (1 + 2) ÷ 2; sweep 2's is 6.
    assert_eq!(
        settled.range(Quantity::Thrust, 3000.0),
        Some(Range {
            low: Some(1.5),
            high: Some(6.0),
            sweeps: Some(2),
            dwells: 3
        })
    );
    // One sweep: no range, its count still given.
    assert_eq!(
        settled.range(Quantity::Thrust, 3500.0),
        Some(Range {
            low: None,
            high: None,
            sweeps: Some(1),
            dwells: 1
        })
    );
    assert_eq!(settled.range(Quantity::Thrust, 7000.0), None);
    assert!(settled.in_order());
    // A dwell without a leg or a target is no settled dwell.
    let mut no_leg = settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0);
    no_leg.leg = None;
    assert!(!no_leg.is_settled());
    let mut no_target = settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0);
    no_target.target_rpm = None;
    assert!(!no_target.is_settled());
}

/// **Each quantity takes its own mean speed**: a dwell without the top microphone's level is left
/// out of that quantity alone, so its mean speed is the other dwell's.
#[test]
fn a_dwell_without_a_level_leaves_that_quantity_its_own_speed() {
    let mut settled = Settled::new();
    let mut quiet = settled_dwell(1, 1, Leg::Up, 3000.0, 3010.0, 2.0);
    quiet.sound_dba[0] = None;
    settled.add(&settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0));
    settled.add(&quiet);
    assert_eq!(
        settled.points(Quantity::Sound(Position::Top)),
        vec![point(3000.0, 3000.0, 1.0)]
    );
    assert_eq!(
        settled.points(Quantity::Sound(Position::Plane)),
        vec![point(3000.0, 3005.0, 1.5)]
    );
    // A dwell without a speed counts for no quantity.
    let mut no_speed = settled_dwell(1, 1, Leg::Up, 4000.0, 0.0, 9.0);
    no_speed.rpm = None;
    settled.add(&no_speed);
    assert_eq!(settled.points(Quantity::Thrust).len(), 1);
}

/// **Points sorted by their mean speed, a tie in the order their targets first came**: 4,000 RPM's
/// first dwell came before 3,000's, and their mean speeds are one.
#[test]
fn ties_keep_the_order_of_first_appearance() {
    let mut settled = Settled::new();
    settled.add(&settled_dwell(1, 1, Leg::Up, 5000.0, 5000.0, 5.0));
    settled.add(&settled_dwell(1, 1, Leg::Up, 4000.0, 3500.0, 4.0));
    settled.add(&settled_dwell(1, 1, Leg::Up, 3000.0, 3500.0, 3.0));
    settled.add(&settled_dwell(1, 1, Leg::Up, 2000.0, 2000.0, 2.0));
    let targets: Vec<f64> = settled
        .points(Quantity::Power)
        .iter()
        .map(|point| point.target_rpm)
        .collect();
    assert_eq!(targets, [2000.0, 4000.0, 3000.0, 5000.0]);
}

/// **Every quantity's points at once**, the sums used up: each list the one `points` gives.
#[test]
fn into_points_gives_each_quantitys_points() {
    let mut settled = Settled::new();
    let mut quiet = settled_dwell(1, 1, Leg::Down, 4500.0, 4510.0, 2.0);
    quiet.sound_dba[2] = None;
    for dwell in [
        settled_dwell(1, 1, Leg::Up, 5000.0, 5000.0, 5.0),
        settled_dwell(1, 1, Leg::Up, 4000.0, 4002.0, 4.0),
        quiet,
        settled_dwell(2, 1, Leg::Up, 4000.0, 3998.0, 4.5),
    ] {
        settled.add(&dwell);
    }
    let mut each = Vec::new();
    for quantity in Quantity::ALL {
        each.push(settled.points(quantity));
    }
    let all = settled.into_points();
    for quantity in Quantity::ALL {
        assert_eq!(
            all[quantity.index()],
            each[quantity.index()],
            "{quantity:?}"
        );
    }
    assert_eq!(all[Quantity::Sound(Position::Bottom).index()].len(), 2);
    assert_eq!(all[Quantity::Thrust.index()].len(), 3);
}

/// **A range is the least and the greatest sweep, in whatever order they came**: sweeps 1, 2 and 3
/// at 5, 3 and 4 g, the first the greatest and the second the least.
#[test]
fn a_range_is_the_least_and_the_greatest_sweep() {
    let mut settled = Settled::new();
    for (sweep, value) in [(1, 5.0), (2, 3.0), (3, 4.0)] {
        settled.add(&settled_dwell(sweep, 1, Leg::Up, 3000.0, 3000.0, value));
    }
    assert!(settled.in_order());
    assert_eq!(
        settled.range(Quantity::Thrust, 3000.0),
        Some(Range {
            low: Some(3.0),
            high: Some(5.0),
            sweeps: Some(3),
            dwells: 3
        })
    );
}

/// **Sweeps out of order** drop every range's low, high and count of sweeps to none -- a dwell of
/// a sweep already finished is pooled with the running sweep's, so neither is known -- the points
/// and the count of dwells still pooled, and the report's notes say why. Order 2, 1 is one run of
/// sweeps after another, which would have counted as one sweep; and a settled dwell without a
/// sweep is out of order too.
#[test]
fn sweeps_out_of_order_leave_no_range() {
    let mut settled = Settled::new();
    settled.add(&settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0));
    settled.add(&settled_dwell(2, 1, Leg::Up, 3000.0, 3000.0, 3.0));
    settled.add(&settled_dwell(1, 1, Leg::Down, 3000.0, 3000.0, 2.0));
    assert!(!settled.in_order());
    assert_eq!(
        settled.range(Quantity::Thrust, 3000.0),
        Some(Range {
            low: None,
            high: None,
            sweeps: None,
            dwells: 3
        })
    );
    assert_eq!(
        settled.points(Quantity::Thrust),
        vec![point(3000.0, 3000.0, 2.0)]
    );
    let mut backwards = Settled::new();
    backwards.add(&settled_dwell(2, 1, Leg::Up, 3000.0, 3000.0, 3.0));
    backwards.add(&settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0));
    assert_eq!(
        backwards.range(Quantity::Thrust, 3000.0),
        Some(Range {
            low: None,
            high: None,
            sweeps: None,
            dwells: 2
        })
    );
    let mut no_sweep = Settled::new();
    let mut without = settled_dwell(1, 1, Leg::Up, 3000.0, 3000.0, 1.0);
    without.sweep = None;
    no_sweep.add(&without);
    assert!(!no_sweep.in_order());
    assert_eq!(
        no_sweep.range(Quantity::Thrust, 3000.0),
        Some(Range {
            low: None,
            high: None,
            sweeps: None,
            dwells: 1
        })
    );

    // The same rows as points.csv: the note, and no range in results.json.
    let rows = vec![
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            0,
            100_000.0,
        ),
        printed_dwell(1, 1, Leg::Up, 1, 3000.0, 10, 99_000.0),
        printed_zero(
            WindowKind::ZeroAfter {
                sweep: 1,
                attempt: 1,
            },
            20,
            100_000.0,
        ),
        printed_dwell(2, 1, Leg::Up, 1, 3000.0, 30, 98_000.0),
        printed_zero(
            WindowKind::ZeroAfter {
                sweep: 2,
                attempt: 1,
            },
            40,
            100_000.0,
        ),
        printed_dwell(1, 1, Leg::Up, 1, 3000.0, 50, 97_000.0),
    ];
    let document = parsed(&report(&csv(&rows), &a_config(), None, Base::None).1);
    let notes = texts(member(&document, &["notes"]));
    assert_eq!(
        notes,
        ["points.csv's sweeps are not in order: every range's low, high and sweeps are left null"]
    );
    let thrust = items(member(&document, &["points", "thrust_g"]));
    // Low, high and sweeps `null`, the three dwells counted.
    assert_eq!(numbers(&thrust[0])[3..], [None, None, None, Some(3.0)]);
    assert_eq!(items(&thrust[0])[5], Json::Null);
}

/// **At most `TARGETS_MOST` distinct targets**: the dwells at further targets are left out and
/// counted, the points the bound keeps unchanged.
#[test]
fn the_targets_past_the_bound_are_left_out() {
    let mut settled = Settled::new();
    for place in 0..results::TARGETS_MOST + 5 {
        let target = 1000.0 + place as f64;
        settled.add(&settled_dwell(1, 1, Leg::Up, target, target, 1.0));
    }
    // A kept target still takes its dwells.
    settled.add(&settled_dwell(1, 1, Leg::Down, 1000.0, 1000.0, 3.0));
    assert_eq!(
        settled.points(Quantity::Thrust).len(),
        results::TARGETS_MOST
    );
    assert_eq!(settled.left_out(), 5);
    assert_eq!(
        settled.points(Quantity::Thrust)[0],
        point(1000.0, 1000.0, 2.0)
    );
    // The bound itself: above the 120 targets of the largest sweep the check allows untuned.
    assert_eq!(results::TARGETS_MOST, 160);
}

// --- the base's value and the deltas -------------------------------------------------------------

/// **The base's value at a speed**: none outside its range, its own at each edge, straight between
/// the pair either side, a pair at one speed the lower's, and a base of one point only at its own
/// speed.
#[test]
fn interpolation_at_each_edge_and_with_one_point() {
    let base = [
        point(3500.0, 3500.0, 1.0),
        point(5000.0, 5000.0, 4.0),
        point(6500.0, 6500.0, 7.0),
    ];
    assert_eq!(results::interpolated(&base, 3499.9), None);
    assert_eq!(results::interpolated(&base, 3500.0), Some(1.0));
    assert_eq!(
        results::interpolated(&base, 4000.0),
        Some(1.0 + (4000.0 - 3500.0) / (5000.0 - 3500.0) * (4.0 - 1.0))
    );
    assert_eq!(results::interpolated(&base, 5000.0), Some(4.0));
    assert_eq!(results::interpolated(&base, 6500.0), Some(7.0));
    assert_eq!(results::interpolated(&base, 6500.1), None);
    assert_eq!(results::interpolated(&[], 5000.0), None);
    let one = [point(5000.0, 5000.0, 4.0)];
    assert_eq!(results::interpolated(&one, 5000.0), Some(4.0));
    assert_eq!(results::interpolated(&one, 5000.5), None);
    // Two points at one speed: the first pair that holds it, which gives the lower's value.
    let tied = [point(3000.0, 4000.0, 1.0), point(3100.0, 4000.0, 9.0)];
    assert_eq!(results::interpolated(&tied, 4000.0), Some(1.0));
    // Points off one straight line: 6,000 RPM lies between the second and the third alone, 4 +
    // (6,000 − 5,000) ÷ (6,500 − 5,000) × (5 − 4), never on the first pair carried on past it.
    let bent = [
        point(3500.0, 3500.0, 1.0),
        point(5000.0, 5000.0, 4.0),
        point(6500.0, 6500.0, 5.0),
    ];
    let at_6000 = match results::interpolated(&bent, 6000.0) {
        Some(value) => value,
        None => panic!("no value at 6,000 RPM"),
    };
    assert!(
        (at_6000 - (4.0 + 1000.0 / 1500.0 * 1.0)).abs() < 1e-12,
        "{at_6000}"
    );
}

/// Six lists of points, every quantity's the same.
fn every_quantity(points: Vec<SettledPoint>) -> [Vec<SettledPoint>; 6] {
    [
        points.clone(),
        points.clone(),
        points.clone(),
        points.clone(),
        points.clone(),
        points,
    ]
}

/// **The deltas**: sorted by speed, then by quantity; the base's value, the difference, and the
/// percentage for thrust and the powers alone, none at a base value of 0; `no_base` outside.
#[test]
fn the_deltas_by_speed_then_quantity() {
    let points = every_quantity(vec![point(3000.0, 3000.0, 2.0), point(5000.0, 5000.0, 6.0)]);
    let base = every_quantity(vec![point(4000.0, 4000.0, 3.0), point(5000.0, 5000.0, 4.0)]);
    let rows: Vec<Delta> = results::deltas(&points, &base).collect();
    assert_eq!(rows.len(), 12);
    let order: Vec<(f64, Quantity)> = rows.iter().map(|row| (row.rpm, row.quantity)).collect();
    let mut expected = Vec::new();
    for rpm in [3000.0, 5000.0] {
        for quantity in Quantity::ALL {
            expected.push((rpm, quantity));
        }
    }
    assert_eq!(order, expected);
    // Below the base's range: no base value, `no_base`.
    assert_eq!(rows[0].base_value, None);
    assert_eq!((rows[0].delta, rows[0].delta_percent), (None, None));
    assert_eq!(rows[0].note(), "no_base");
    // At 5,000 RPM: 6 against 4, +2, and +50 % for g and W only.
    for row in &rows[6..] {
        assert_eq!(row.base_value, Some(4.0));
        assert_eq!(row.delta, Some(2.0));
        assert_eq!(row.note(), "");
        match row.quantity.takes_percent() {
            true => assert_eq!(row.delta_percent, Some(50.0)),
            false => assert_eq!(row.delta_percent, None),
        }
    }
    // A base value of 0: a difference, no percentage.
    let zero_base = every_quantity(vec![point(5000.0, 5000.0, 0.0)]);
    for row in results::deltas(
        &every_quantity(vec![point(5000.0, 5000.0, 1.5)]),
        &zero_base,
    ) {
        assert_eq!((row.delta, row.delta_percent), (Some(1.5), None));
    }
}

/// **A pushing propeller's base**, a negative thrust: the percentage over the base's magnitude,
/// so that a thrust further below zero is a negative change: (−3 − −2) ÷ 2 = −50 %.
#[test]
fn a_negative_base_takes_its_magnitude() {
    let rows: Vec<Delta> = results::deltas(
        &every_quantity(vec![point(5000.0, 5000.0, -3.0)]),
        &every_quantity(vec![point(5000.0, 5000.0, -2.0)]),
    )
    .collect();
    assert_eq!(rows[0].quantity, Quantity::Thrust);
    assert_eq!(rows[0].delta, Some(-1.0));
    assert_eq!(rows[0].delta_percent, Some(-50.0));
}

/// The quantities' words, units and percentages, in the analyzer's order.
#[test]
fn the_quantities_are_the_analyzers() {
    let words: Vec<&str> = Quantity::ALL
        .iter()
        .map(|quantity| quantity.word())
        .collect();
    assert_eq!(
        words,
        [
            "thrust_g",
            "power_w",
            "power_less_idle_w",
            "sound_top_dba",
            "sound_plane_dba",
            "sound_bottom_dba"
        ]
    );
    let units: Vec<&str> = Quantity::ALL
        .iter()
        .map(|quantity| quantity.unit())
        .collect();
    assert_eq!(units, ["g", "W", "W", "dB", "dB", "dB"]);
    for (place, quantity) in Quantity::ALL.iter().enumerate() {
        assert_eq!(quantity.index(), place);
        assert_eq!(quantity.takes_percent(), place < 3);
    }
}

// --- the room, the zeros, the turned rows --------------------------------------------------------

/// **The room**: two silences, their floor and change; one silence alone its floor; none nothing;
/// exactly 3.0 dB no change; 4 dB quieter a change, after less before, signed.
#[test]
fn the_room_between_the_two_silences() {
    let before = [Some(40.0), Some(41.0), None];
    let after = [Some(43.0), Some(37.0), Some(39.0)];
    let room = results::room(Some(&before), Some(&after));
    assert_eq!(room.silences, 2);
    assert_eq!(room.positions.len(), 3);
    let top = room.positions[0];
    assert_eq!(top.position, Position::Top);
    assert_eq!((top.before_dba, top.after_dba), (Some(40.0), Some(43.0)));
    assert_eq!(top.change_db, Some(3.0));
    assert_eq!(top.changed, Some(false));
    // 40 and 43 dB: 41.754 dB, nearer the louder (window.rs's energy mean).
    assert!((top.floor_dba - 41.754).abs() < 0.0005);
    let plane = room.positions[1];
    assert_eq!(plane.change_db, Some(-4.0));
    assert_eq!(plane.changed, Some(true));
    // The bottom microphone in the silence after alone: that level its floor, no change.
    let bottom = room.positions[2];
    assert_eq!((bottom.before_dba, bottom.after_dba), (None, Some(39.0)));
    assert!((bottom.floor_dba - 39.0).abs() < 1e-9);
    assert_eq!((bottom.change_db, bottom.changed), (None, None));
    assert_eq!(room.changed, [Position::Plane]);

    let alone = results::room(Some(&before), None);
    assert_eq!(alone.silences, 1);
    assert_eq!(alone.positions.len(), 2);
    assert_eq!(alone.positions[0].changed, None);
    assert!((alone.positions[0].floor_dba - 40.0).abs() < 1e-9);
    assert_eq!(alone.changed, []);

    let none = results::room(None, None);
    assert_eq!(
        none,
        Room {
            silences: 0,
            positions: Vec::new(),
            changed: Vec::new()
        }
    );
}

/// **The zeros' spreads**: at each zero after, the greatest less the least of its sweep's zero
/// cell means over |`counts_per_gram`|; the list begun again at a zero before and at each zero
/// after; exactly 0.1 g no drift, over it a drift.
#[test]
fn the_zeros_spread_and_drift() {
    let mut spreads = ZeroSpreads::new(Some(-412.5));
    let mut rows = Vec::new();
    for row in [
        zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), None),
        zero_row(RowKind::ZeroTurn, 1, 1, 10, Some(100_004.0), None),
        zero_row(RowKind::ZeroAfter, 1, 1, 20, Some(100_009.0), None),
        // Sweep 2 begins from sweep 1's zero after: 100,009, then 100,009 + 41.25, exactly 0.1 g.
        zero_row(RowKind::ZeroTurn, 2, 1, 30, Some(100_050.25), None),
        zero_row(RowKind::ZeroAfter, 2, 1, 40, Some(100_009.0), None),
        // A retry's zero before begins the list again.
        zero_row(RowKind::ZeroBefore, 3, 2, 50, Some(200_000.0), None),
        zero_row(RowKind::ZeroAfter, 3, 2, 60, Some(200_042.0), None),
    ] {
        spreads.push(&row);
        rows.push(row);
        // A dwell and a silence are none of the zeros'.
        spreads.push(&dwell_row(1, 1, Leg::Up, 1, 3000.0, 5, 0.0, 1.0));
        rows.push(dwell_row(1, 1, Leg::Up, 1, 3000.0, 5, 0.0, 1.0));
    }
    // The rows held whole give the same.
    assert_eq!(
        results::zero_spreads(&rows, Some(-412.5)),
        spreads.spreads()
    );
    assert_eq!(
        spreads.spreads(),
        [
            ZeroSpread {
                sweep: Some(1),
                attempt: Some(1),
                spread_g: Some(9.0 / 412.5),
                drift: false
            },
            ZeroSpread {
                sweep: Some(2),
                attempt: Some(1),
                spread_g: Some(41.25 / 412.5),
                drift: false
            },
            ZeroSpread {
                sweep: Some(3),
                attempt: Some(2),
                spread_g: Some(42.0 / 412.5),
                drift: true
            },
        ]
    );
}

/// **The list begun again, whatever came before it**: at a retry's zero before, though the zeros
/// before it were 1,000 counts higher, which would make a false drift; and at each zero after,
/// which the next sweep starts from, though an earlier zero of its sweep was higher. At 100 counts
/// a gram: sweep 1's zeros from 100,000 to 100,050, 0.5 g; sweep 2's from its start, sweep 1's
/// zero after, 100,010, to 100,012, 0.02 g; the retry's from 99,000 to 99,010, 0.1 g.
#[test]
fn the_zeros_list_begins_again_whatever_came_before() {
    let mut spreads = ZeroSpreads::new(Some(100.0));
    for row in [
        zero_row(RowKind::ZeroBefore, 1, 1, 0, Some(100_000.0), None),
        zero_row(RowKind::ZeroTurn, 1, 1, 10, Some(100_050.0), None),
        zero_row(RowKind::ZeroAfter, 1, 1, 20, Some(100_010.0), None),
        zero_row(RowKind::ZeroTurn, 2, 1, 30, Some(100_012.0), None),
        zero_row(RowKind::ZeroAfter, 2, 1, 40, Some(100_011.0), None),
        zero_row(RowKind::ZeroBefore, 3, 2, 50, Some(99_000.0), None),
        zero_row(RowKind::ZeroAfter, 3, 2, 60, Some(99_010.0), None),
    ] {
        spreads.push(&row);
    }
    let mut spread_g = Vec::new();
    for spread in spreads.spreads() {
        spread_g.push(spread.spread_g);
    }
    assert_eq!(spread_g, [Some(0.5), Some(0.02), Some(0.1)]);
}

/// **At most 64 spreads are kept**, the rest counted: a damaged file's thousands of zeros never
/// fill the memory.
#[test]
fn the_zeros_kept_are_at_most_64() {
    let mut spreads = ZeroSpreads::new(Some(412.5));
    for sweep in 0..70 {
        spreads.push(&zero_row(
            RowKind::ZeroAfter,
            sweep + 1,
            1,
            sweep as i64 * 10,
            Some(1.0),
            None,
        ));
    }
    assert_eq!(spreads.spreads().len(), 64);
    assert_eq!(spreads.left_out(), 6);
    assert_eq!(spreads.spreads()[63].sweep, Some(64));
}

/// **No zeros at all without a usable calibration**; with one and no zero mean in the sweep, a
/// spread of none and no drift.
#[test]
fn the_zeros_without_a_calibration_or_a_mean() {
    for counts_per_gram in [None, Some(0.0), Some(f64::NAN)] {
        let mut spreads = ZeroSpreads::new(counts_per_gram);
        spreads.push(&zero_row(RowKind::ZeroAfter, 1, 1, 0, Some(1.0), None));
        assert_eq!(spreads.spreads(), [], "{counts_per_gram:?}");
    }
    let mut spreads = ZeroSpreads::new(Some(412.5));
    spreads.push(&zero_row(RowKind::ZeroBefore, 1, 1, 0, None, None));
    spreads.push(&zero_row(RowKind::ZeroAfter, 1, 1, 10, None, None));
    assert_eq!(
        spreads.spreads(),
        [ZeroSpread {
            sweep: Some(1),
            attempt: Some(1),
            spread_g: None,
            drift: false
        }]
    );
}

/// **`flagged`**: a zero at the turn carrying `in_range`, as when the leg turned on a ramp; a
/// dwell's `near_power`; each word as printed, none for the other flags.
#[test]
fn flagged_rows_in_range_on_a_zero_turn() {
    let mut entries = Vec::new();
    let mut turn = zero_row(RowKind::ZeroTurn, 2, 1, 0, None, None);
    turn.flags_text = "in_range;dry_run".to_string();
    results::flagged(&turn, &mut entries);
    let mut dwell = dwell_row(2, 1, Leg::Up, 8, 10_000.0, 10, 0.0, 1.0);
    dwell.flags_text = "unsettled;near_power;in_range".to_string();
    results::flagged(&dwell, &mut entries);
    results::flagged(
        &dwell_row(2, 1, Leg::Up, 9, 11_000.0, 20, 0.0, 1.0),
        &mut entries,
    );
    assert_eq!(
        entries,
        [
            Flagged {
                flag: Flag::InRange,
                kind: RowKind::ZeroTurn,
                sweep: Some(2),
                attempt: Some(1),
                leg: None,
                index: None,
                target_rpm: None
            },
            Flagged {
                flag: Flag::NearPower,
                kind: RowKind::Dwell,
                sweep: Some(2),
                attempt: Some(1),
                leg: Some(Leg::Up),
                index: Some(8),
                target_rpm: Some(10_000.0)
            },
            Flagged {
                flag: Flag::InRange,
                kind: RowKind::Dwell,
                sweep: Some(2),
                attempt: Some(1),
                leg: Some(Leg::Up),
                index: Some(8),
                target_rpm: Some(10_000.0)
            },
        ]
    );
}

// --- config.json's facts and the head ------------------------------------------------------------

/// **The config.json of protocol.md's example**, at 8,986 mV near the 9 V setting, the charger's
/// 3,000 mA, kv 2,900, a 3.021 g propeller and the bench's calibration, 7,000 RPM its top.
fn a_config() -> String {
    format!(
        r#"{{"kind": "propeller", "direction": "normal", "id": "{ID}", "name": "p08a",
  "state": "done", "dry_run": "no", "firmware": "0.9.0",
  "description": "the propeller's \"first\" print, \\ <b>bold</b> </script> 21 °C",
  "room_temperature_c": 21.5, "started": "2026-12-06T15:10:00+01:00",
  "finished": "2026-12-06T15:20:00+01:00",
  "supply": {{"voltage_mv": 8986, "setting_v": 9, "start_mv": 8986, "end_mv": null}},
  "parameters": {{"pole_pairs": 7, "kv": 2900, "throttle_margin": 1.2, "cell_rating_g": 100,
    "counts_per_gram": 1000, "moving_mass_g": 45, "range_percent": 90, "force_limit_percent": 110,
    "power_soft_percent": 75, "power_hard_limit_w": 40}},
  "charger_current_ma": {{"5": 3000, "9": 3000, "12": 3000, "15": 3000, "20": 3000}},
  "propeller": {{"id": "p08a", "diameter_mm": 100, "blades": 2, "material": "PLA",
    "weighed_mass_g": 3.021, "strength_limit_rpm": 14853.07}},
  "sweep": {{"start_rpm": 3000, "top_rpm": 7000, "step_up_rpm": 1000, "step_down_rpm": 1000,
    "down_offset_rpm": 500, "dwell_s": 5, "sweeps": 1, "speed_cap_rpm": 7210}},
  "base": "{BASE_ID}",
  "stops": [{{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}}]}}"#
    )
}

/// A config.json's facts.
fn facts_of(text: &str) -> Facts {
    match json::parse(text) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    }
}

/// A config.json with one member's text replaced, as a hand-edited one might be.
fn a_config_with(old: &str, new: &str) -> String {
    let config = a_config();
    assert!(config.contains(old), "{old}");
    config.replacen(old, new, 1)
}

/// **The head's formulas, worked by hand**: V = 8.986 V; kv × V = 26,059.4 RPM; the ceiling 1999 ×
/// 7,210 × 1.2 ÷ (2,900 × 8.986) = 663.69, so 664, the cap 7,000 × 1.03 rounded up; the soft limit
/// 75 % of 3,000 mA × 8.986 V, 20.2185 W, under 90 % of 40 W; the range rule at 90 % of 100 g plus
/// 45 g, 135 g, the force stop at 110 % plus 45, 155 g; pushing, −(90 − 45 − 3.021) = −41.979 g
/// and −(110 − 45 − 3.021) = −61.979 g.
#[test]
fn the_heads_formulas() {
    let head = results::head(&facts_of(&a_config()));
    assert_eq!(head.supply_voltage_mv, Some(8986));
    assert_eq!(head.supply_setting_v, Some(9));
    assert_eq!(head.supply_top_rpm, Some(2900.0 * 8.986));
    assert_eq!(head.cell_rating_g, Some(100.0));
    assert_eq!(head.throttle_max, Some(664));
    assert_eq!(head.charger_current_ma, 3000);
    assert_eq!(
        head.soft_limit_w,
        Some(75.0 * (3000.0 * 8.986 / 1000.0) / 100.0)
    );
    assert_eq!(head.weighed_mass_g, Some(3.021));
    assert_eq!(head.range_thrust_g, Some(90.0 * 100.0 / 100.0 + 45.0));
    assert_eq!(head.force_thrust_g, Some(110.0 * 100.0 / 100.0 + 45.0));
    assert_eq!(head.range_push_g, Some(-(90.0 - 45.0 - 3.021)));
    assert_eq!(head.force_push_g, Some(-(110.0 - 45.0 - 3.021)));
    // The soft limit capped: 75 % of 3,000 mA at 20 V is 45 W, over 90 % of 40 W.
    let head = results::head(&facts_of(&a_config_with(
        r#""voltage_mv": 8986, "setting_v": 9"#,
        r#""voltage_mv": 20000, "setting_v": 20"#,
    )));
    assert_eq!(head.soft_limit_w, Some(0.9 * 40.0));
}

/// **The charger's three cases**: the setting's entry; else the table's smallest whole entry;
/// else 3,000 mA.
#[test]
fn the_chargers_three_cases() {
    let table = r#"{"5": 3000, "9": 3000, "12": 3000, "15": 3000, "20": 3000}"#;
    let cases = [
        (r#"{"5": 2000, "9": 2500}"#, 2500),
        (
            r#"{"5": 2000, "12": 1500.5, "15": 1800, "20": "1000"}"#,
            1800,
        ),
        (r#"{"9": null}"#, 3000),
        ("null", 3000),
    ];
    for (charger, expected) in cases {
        let head = results::head(&facts_of(&a_config_with(table, charger)));
        assert_eq!(head.charger_current_ma, expected, "{charger}");
        // The soft limit follows the current.
        assert_eq!(
            head.soft_limit_w,
            Some(75.0 * (expected as f64 * 8.986 / 1000.0) / 100.0)
        );
    }
}

/// **No moving mass, no thrusts**: a cell never calibrated has none. A rule without its percentage
/// has neither of its thrusts, the other rule's kept.
#[test]
fn the_head_without_a_moving_mass() {
    let head = results::head(&facts_of(&a_config_with(
        r#""moving_mass_g": 45"#,
        r#""moving_mass_g": null"#,
    )));
    assert_eq!(
        (
            head.range_thrust_g,
            head.force_thrust_g,
            head.range_push_g,
            head.force_push_g
        ),
        (None, None, None, None)
    );
    let head = results::head(&facts_of(&a_config_with(r#""range_percent": 90, "#, "")));
    assert_eq!((head.range_thrust_g, head.range_push_g), (None, None));
    assert_eq!(head.force_thrust_g, Some(155.0));
    // A propeller weighed at 0 or less counts for nothing pushing.
    let head = results::head(&facts_of(&a_config_with(
        r#""weighed_mass_g": 3.021"#,
        r#""weighed_mass_g": -0.2"#,
    )));
    assert_eq!(head.range_push_g, Some(-(90.0 - 45.0)));
}

/// **An older file with `setting_v` only**: its setting × 1000 is the voltage; with neither, no
/// voltage and nothing worked from it, the ceiling none but without a top.
#[test]
fn an_older_file_with_setting_v_only() {
    let head = results::head(&facts_of(&a_config_with(r#""voltage_mv": 8986, "#, "")));
    assert_eq!(head.supply_voltage_mv, Some(9000));
    assert_eq!(head.supply_top_rpm, Some(2900.0 * 9.0));
    let head = results::head(&facts_of(&a_config_with(
        r#""voltage_mv": 8986, "setting_v": 9, "#,
        "",
    )));
    assert_eq!(head.supply_voltage_mv, None);
    assert_eq!(
        (head.supply_top_rpm, head.soft_limit_w, head.throttle_max),
        (None, None, None)
    );
    let no_top = a_config_with(r#""voltage_mv": 8986, "setting_v": 9, "#, "")
        .replace(r#""top_rpm": 7000, "#, "");
    assert_eq!(results::head(&facts_of(&no_top)).throttle_max, Some(1999));
}

/// **The speed cap rounded up, and the ceiling at the voltage**: a top of 6,998 RPM is a cap of
/// 7,207.94, so 7,208, and a ceiling of 1999 × 7,208 × 1.2 ÷ (2,900 × 8.986) = 663.51, so 664,
/// where a cap cut down to 7,207 would give 663.41, so 663. At 0 mV the ceiling is the full scale,
/// whatever kv, as motor.rs's is at no voltage: the voltage is looked at before kv. kv 0 gives
/// none at a voltage, however small; kv 0.5, above 0, a ceiling held at 1999; and a top of 0.5
/// RPM a cap of 1 RPM, whose ceiling, 0.09, is held at 1.
#[test]
fn the_throttle_ceiling_at_the_kept_voltage() {
    let head = results::head(&facts_of(&a_config_with(
        r#""top_rpm": 7000"#,
        r#""top_rpm": 6998"#,
    )));
    let ceiling: f64 = 1999.0 * 7208.0 * 1.2 / (2900.0 * 8.986);
    assert_eq!(ceiling.round(), 664.0);
    assert_eq!(head.throttle_max, Some(664));
    let head = results::head(&facts_of(&a_config_with(
        r#""voltage_mv": 8986"#,
        r#""voltage_mv": 0"#,
    )));
    assert_eq!(head.throttle_max, Some(1999));
    let no_voltage_no_kv = a_config_with(r#""voltage_mv": 8986"#, r#""voltage_mv": 0"#)
        .replace(r#""kv": 2900"#, r#""kv": 0"#);
    assert_eq!(
        results::head(&facts_of(&no_voltage_no_kv)).throttle_max,
        Some(1999)
    );
    let head = results::head(&facts_of(&a_config_with(r#""kv": 2900"#, r#""kv": 0"#)));
    assert_eq!(head.throttle_max, None);
    let half_a_volt_no_kv = a_config_with(r#""voltage_mv": 8986"#, r#""voltage_mv": 500"#)
        .replace(r#""kv": 2900"#, r#""kv": 0"#);
    assert_eq!(
        results::head(&facts_of(&half_a_volt_no_kv)).throttle_max,
        None
    );
    let head = results::head(&facts_of(&a_config_with(r#""kv": 2900"#, r#""kv": 0.5"#)));
    assert_eq!(head.throttle_max, Some(1999));
    let head = results::head(&facts_of(&a_config_with(
        r#""top_rpm": 7000"#,
        r#""top_rpm": 0.5"#,
    )));
    assert_eq!(head.throttle_max, Some(1));
}

/// **Every number from its text as an `f64`**: kv 2,503.6 at 8,986 mV is 22,497.3496 RPM, which
/// six significant digits print 22497.3; worked from `f32`s it would be 22,497.352 and print
/// 22497.4. And a thrust over `counts_per_gram` 412.0703, cell means 153,152.5 and 134,707.1:
/// 44.76275043 g, printed 44.7628, where an `f32` calibration gives 44.762749, printed 44.7627.
#[test]
fn every_number_from_its_text_as_an_f64() {
    let config = a_config_with(r#""kv": 2900"#, r#""kv": 2503.6"#).replace(
        r#""counts_per_gram": 1000"#,
        r#""counts_per_gram": 412.0703"#,
    );
    let rows = vec![
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            0,
            153_152.5,
        ),
        printed_dwell(1, 1, Leg::Up, 1, 3000.0, 10, 134_707.1),
    ];
    let text = report(&csv(&rows), &config, None, Base::None).1;
    let document = parsed(&text);
    assert_eq!(
        member(&document, &["head", "supply_top_rpm"]),
        &Json::Number("22497.3".to_string())
    );
    let dwell = items(member(&document, &["dwells", "rows"]));
    assert_eq!(items(&dwell[0])[6], Json::Number("44.7628".to_string()));
    let f32_thrust = (153_152.5 - 134_707.1) / 412.0703f32 as f64;
    assert_eq!(
        experiment::window::six_significant_digits(f32_thrust),
        "44.7627"
    );
}

/// **`facts` forgives**: a member missing, `null` or of another type is none; an object member
/// that is not an object has each of its members none; a number past a double's range none; a
/// whole member written `9.0` or `-1` none.
#[test]
fn facts_forgive_missing_members_and_other_types() {
    let empty = results::facts(&[]);
    assert_eq!(empty.id, None);
    assert_eq!(empty.propeller, PropellerFacts::default());
    assert_eq!(empty.sweep, SweepFacts::default());
    assert_eq!(empty.stops, None);
    assert!(empty.conditions.is_err());
    let odd = facts_of(
        r#"{"kind": "propeller", "id": 7, "name": ["p08a"], "propeller": "PLA", "sweep": null,
            "supply": {"voltage_mv": 9000.0, "setting_v": -1}, "stops": {},
            "parameters": {"kv": "2900", "counts_per_gram": 1e999, "throttle_margin": true},
            "charger_current_ma": [3000]}"#,
    );
    assert_eq!((odd.id, odd.name), (None, None));
    assert_eq!(odd.propeller, PropellerFacts::default());
    assert_eq!(odd.sweep, SweepFacts::default());
    assert_eq!((odd.supply_voltage_mv, odd.supply_setting_v), (None, None));
    assert_eq!(
        (odd.kv, odd.counts_per_gram, odd.throttle_margin),
        (None, None, None)
    );
    assert_eq!(odd.charger_current_ma, None);
    assert_eq!(odd.stops, None);
    assert!(odd.conditions.is_ok());
    let facts = facts_of(&a_config());
    assert_eq!(facts.id.as_deref(), Some(ID));
    assert_eq!(facts.propeller.strength_limit_rpm, Some(14853.07));
    assert_eq!(facts.sweep.speed_cap_rpm, Some(7210.0));
    assert_eq!(facts.counts_per_gram, Some(1000.0));
    assert_eq!(facts.base.as_deref(), Some(BASE_ID));
    assert_eq!(facts.charger_current_ma, Some(3000));
}

/// **`dry_run`**: `"yes"` true, `"no"` false, a JSON boolean itself, anything else -- missing,
/// `"YES"`, `null` -- none.
#[test]
fn dry_run_is_yes_no_or_none() {
    let cases = [
        (r#""dry_run": "yes""#, Some(true)),
        (r#""dry_run": "no""#, Some(false)),
        (r#""dry_run": true"#, Some(true)),
        (r#""dry_run": false"#, Some(false)),
        (r#""dry_run": "YES""#, None),
        (r#""dry_run": null"#, None),
        (r#""dry_run_missing": "no""#, None),
    ];
    for (member, expected) in cases {
        let facts = facts_of(&a_config_with(r#""dry_run": "no""#, member));
        assert_eq!(facts.dry_run, expected, "{member}");
    }
}

// --- the whole document --------------------------------------------------------------------------

/// **A zero's row as the board prints it**: 5 s from `start_s`, its cell mean, 9 V and 0.5 A.
fn printed_zero(kind: WindowKind, start_s: i64, cell_mean: f64) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: None,
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            cell_mean: Some(cell_mean),
            supply_v: Some(9.0),
            current_a: Some(0.5),
            power_w: Some(4.5),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A dwell's row as the board prints it**: 5 s from `start_s`, its cell mean, its speed the
/// target's, 9 V and 6 W, the levels 50, 51 and 52 dB.
fn printed_dwell(
    sweep: u32,
    attempt: u32,
    leg: Leg,
    index: u32,
    target_rpm: f32,
    start_s: i64,
    cell_mean: f64,
) -> PointsRow {
    PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep,
                attempt,
                leg,
                index,
                target_rpm,
            }),
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: Some(index + 1),
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            thrust_g: Some(1.5),
            cell_mean: Some(cell_mean),
            rpm: Some(target_rpm as f64),
            supply_v: Some(9.0),
            current_a: Some(0.7),
            power_w: Some(6.0),
            power_less_idle_w: Some(1.5),
            sound_top_dba: Some(50.0),
            sound_plane_dba: Some(51.0),
            sound_bottom_dba: Some(52.0),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A silence's row as the board prints it**, with its three levels.
fn printed_silence(kind: WindowKind, start_s: i64, levels: [f64; 3]) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: Some(1),
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            sound_top_dba: Some(levels[0]),
            sound_plane_dba: Some(levels[1]),
            sound_bottom_dba: Some(levels[2]),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **points.csv's text**, as the journal writes it: the header, then each row, LF ends.
fn csv(rows: &[PointsRow]) -> String {
    let mut text = PointsRow::csv_header();
    text.push('\n');
    for row in rows {
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **An experiment of one sweep, three points up and two down**, the silence and the silence after
/// about it: 1,000 counts a gram less on the cell for each 1,000 RPM, so 3 g at 3,000 RPM.
fn one_sweep() -> Vec<PointsRow> {
    let mut rows = vec![
        printed_silence(WindowKind::Silence, 0, [36.0, 37.0, 38.0]),
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            10,
            100_000.0,
        ),
    ];
    for (index, target) in [3000.0, 4000.0, 5000.0].iter().enumerate() {
        rows.push(printed_dwell(
            1,
            1,
            Leg::Up,
            index as u32 + 1,
            *target,
            20 + 10 * index as i64,
            100_000.0 - *target as f64,
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroTurn {
            sweep: 1,
            attempt: 1,
        },
        50,
        100_000.0,
    ));
    for (index, target) in [4500.0, 3500.0].iter().enumerate() {
        rows.push(printed_dwell(
            1,
            1,
            Leg::Down,
            index as u32 + 1,
            *target,
            60 + 10 * index as i64,
            100_000.0 - *target as f64,
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroAfter {
            sweep: 1,
            attempt: 1,
        },
        80,
        100_000.0,
    ));
    rows.push(printed_silence(
        WindowKind::SilenceAfter,
        90,
        [36.5, 37.0, 38.0],
    ));
    rows
}

/// **results.json for these files**, as the board writes it: (what `write` answered, the text).
fn report(
    points: &str,
    config: &str,
    base: Option<(&str, &str)>,
    wanted: Base,
) -> (Written, String) {
    let base = match base {
        Some((base_points, base_config)) => Some((base_points, Ok(facts_of(base_config)))),
        None => None,
    };
    report_of(ID, points, Ok(facts_of(config)), base, wanted)
}

/// **results.json for an experiment's folder of that name**, its config.json's facts or why they
/// could not be read, and its base's, as the board writes it: (what `write` answered, the text).
fn report_of(
    folder: &str,
    points: &str,
    facts: Result<Facts, String>,
    base: Option<(&str, Result<Facts, String>)>,
    wanted: Base,
) -> (Written, String) {
    let experiment = Source {
        id: folder.to_string(),
        facts,
        points: points.as_bytes(),
        base: wanted,
    };
    let base = match base {
        Some((base_points, base_facts)) => Some(Source {
            id: BASE_ID.to_string(),
            facts: base_facts,
            points: base_points.as_bytes(),
            base: Base::None,
        }),
        None => None,
    };
    let mut out: Vec<u8> = Vec::new();
    let written = match results::write(
        &mut out,
        experiment,
        base,
        Some("2026-12-06T15:52:10+01:00"),
        "0.9.0",
    ) {
        Ok(written) => written,
        Err(problem) => panic!("{}", problem.words()),
    };
    match String::from_utf8(out) {
        Ok(text) => (written, text),
        Err(error) => panic!("{error}"),
    }
}

/// **The base's config.json**: a baseline of the same day, the room 6 °C warmer, and its cell
/// calibrated apart, at 500 counts a gram, as a baseline taken before a calibration is.
fn a_base_config() -> String {
    a_config()
        .replace(ID, BASE_ID)
        .replace(r#""kind": "propeller""#, r#""kind": "baseline""#)
        .replace(r#""name": "p08a""#, r#""name": "base01""#)
        .replace(r#""base": "2026-12-06_1420_base01""#, r#""base": null"#)
        .replace("21.5", "27.5")
        .replace(r#""counts_per_gram": 1000"#, r#""counts_per_gram": 500"#)
}

/// **An object's member names**, in the order results.json wrote them.
fn names(value: &Json) -> Vec<String> {
    let mut names = Vec::new();
    match value {
        Json::Object(members) => {
            for (name, _) in members {
                names.push(name.clone());
            }
        }
        other => panic!("not an object: {other:?}"),
    }
    names
}

/// **One of results.json's members read alone**, from its text: each member of the document
/// begins a line, ` "name": `, and runs to the comma before the next, or, for the last, `notes`,
/// to the document's closing brace. A large document holds more values than `json::parse` takes,
/// 4,096, so a test of a list in one reads that list alone.
fn top_member(text: &str, name: &str) -> Json {
    let opening = format!("\n {}: ", json::quoted(name));
    let start = match text.find(&opening) {
        Some(at) => at + opening.len(),
        None => panic!("no {name} in {text}"),
    };
    // A line that opens the next member: a space, then a name's quote. A row opens with `[`, an
    // entry with `{` or a note's quote, a member of the base with more spaces.
    let rest = &text[start..];
    let end = match rest.find("\n \"") {
        Some(at) => at,
        None => rest.len(),
    };
    let value = rest[..end].trim_end();
    let value = match (value.strip_suffix(','), value.strip_suffix('}')) {
        (Some(before_comma), _) => before_comma,
        (None, Some(before_brace)) => before_brace,
        (None, None) => panic!("{name} ends neither with a comma nor the document: {value}"),
    };
    parsed(value)
}

/// **The notes of results.json's text.**
fn notes_of(text: &str) -> Vec<String> {
    texts(&top_member(text, "notes"))
}

/// A document read back by the crate's own reader.
fn parsed(text: &str) -> Json {
    match json::parse(text) {
        Ok(document) => document,
        Err(why) => panic!("{why}\n{text}"),
    }
}

/// **A member by its path of names**, or the test stops.
fn member<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    let mut here = value;
    for name in path {
        here = match here {
            Json::Object(members) => match json::member(members, name) {
                Some(found) => found,
                None => panic!("no {name} in {path:?}"),
            },
            other => panic!("{name}: not an object, {other:?}"),
        };
    }
    here
}

/// An array's items.
fn items(value: &Json) -> Vec<Json> {
    match value {
        Json::Array(items) => items.clone(),
        other => panic!("not an array: {other:?}"),
    }
}

/// An array's texts.
fn texts(value: &Json) -> Vec<String> {
    let mut texts = Vec::new();
    for item in items(value) {
        match item {
            Json::Text(text) => texts.push(text),
            other => panic!("not a text: {other:?}"),
        }
    }
    texts
}

/// A row's numbers, `None` for `null` or anything else.
fn numbers(row: &Json) -> Vec<Option<f64>> {
    let mut numbers = Vec::new();
    for cell in items(row) {
        let number = match cell {
            Json::Number(text) => match text.parse::<f64>() {
                Ok(number) => Some(number),
                Err(_) => None,
            },
            _ => None,
        };
        numbers.push(number);
    }
    numbers
}

/// **The document's members in the format's order**, the notes last, as a streamed file must
/// close each member before the next; every table row on a line of its own; plain ASCII; LF ends.
#[test]
fn the_document_in_the_formats_order() {
    let (written, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&csv(&one_sweep()), &a_base_config())),
        Base::Recorded,
    );
    let document = parsed(&text);
    let mut names: Vec<&str> = Vec::new();
    match &document {
        Json::Object(members) => {
            for (name, _) in members {
                names.push(name);
            }
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        names,
        [
            "format",
            "made",
            "made_by",
            "experiment",
            "head",
            "base",
            "dwells",
            "points",
            "deltas",
            "zeros",
            "room",
            "flagged",
            "notes"
        ]
    );
    assert_eq!(
        member(&document, &["format"]),
        &Json::Text(results::FORMAT.to_string())
    );
    assert!(text.is_ascii());
    assert!(!text.contains('\r'));
    assert!(text.ends_with("}\n"));
    // Each dwell, point and delta row on a line of its own, opening with `[`.
    let row_lines = text.lines().filter(|line| line.starts_with('[')).count();
    assert_eq!(
        row_lines as u32,
        written.dwells + written.base_dwells + written.points + written.deltas
    );
    assert_eq!((written.dwells, written.base_dwells), (5, 5));
    assert_eq!(written.points, 6 * 5);
    assert_eq!(written.deltas, 6 * 5);
    assert_eq!(written.notes, 0);
    assert_eq!(written.base.as_deref(), Some(BASE_ID));
    assert_eq!(written.bytes, text.len() as u64);
    // The columns are the format's.
    let columns = texts(member(&document, &["dwells", "columns"]));
    assert_eq!(columns, results::DWELL_COLUMNS);
    let columns = texts(member(&document, &["points", "columns"]));
    assert_eq!(columns, results::POINT_COLUMNS);
    let columns = texts(member(&document, &["deltas", "columns"]));
    assert_eq!(columns, results::DELTA_COLUMNS);
    // The experiment copied, the head worked out: the stop's thirteen-digit time whole.
    assert_eq!(
        member(&document, &["experiment", "stops"]),
        &parsed(r#"[{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}]"#)
    );
    assert_eq!(
        member(
            &document,
            &["experiment", "propeller", "strength_limit_rpm"]
        ),
        &Json::Number("14853.07".to_string())
    );
    assert_eq!(
        member(&document, &["experiment", "dry_run"]),
        &Json::Bool(false)
    );
    assert_eq!(
        member(&document, &["head", "throttle_max"]),
        &Json::Number("664".to_string())
    );
    assert_eq!(
        member(&document, &["head", "range_push_g"]),
        &Json::Number("-41.9790".to_string())
    );
    // The thrust at 3,000 RPM from the zero line: (100,000 − 97,000) ÷ 1,000 = 3 g.
    let dwells = items(member(&document, &["dwells", "rows"]));
    assert_eq!(
        items(&dwells[0])[..7].to_vec(),
        items(&parsed(r#"[1, 1, "up", 1, 3000, 3000.00, 3.00000]"#))
    );
    // The room: the top microphone 0.5 dB louder after.
    assert_eq!(
        member(&document, &["room", "positions", "top", "change_db"]),
        &Json::Number("0.500000".to_string())
    );
    assert_eq!(
        member(&document, &["room", "silences"]),
        &Json::Number("2".to_string())
    );
    assert_eq!(items(member(&document, &["zeros"])).len(), 1);
    // The deltas' last row ends its line, and the table closes on a line of its own.
    assert!(text.contains("\n]},\n \"zeros\": ["), "{text}");
}

/// **Every member in its place**, by name and in the format's order, with its value: the
/// experiment's copied from config.json, the head's worked out, the base's conditions, the room's,
/// a turned row's entry, a sweep's zeros 150 counts apart at 1,000 counts a gram -- 0.15 g, a
/// drift -- and a dwell's three levels each in its own column, the plane's between the top's and
/// the bottom's.
#[test]
fn every_member_in_its_place() {
    let mut turned = printed_dwell(1, 1, Leg::Up, 1, 3000.0, 20, 97_000.0);
    turned.flags = Flags::of(&[Flag::InRange]);
    let rows = vec![
        printed_silence(WindowKind::Silence, 0, [36.0, 37.0, 38.0]),
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            10,
            100_000.0,
        ),
        turned,
        printed_zero(
            WindowKind::ZeroAfter {
                sweep: 1,
                attempt: 1,
            },
            30,
            100_150.0,
        ),
        printed_silence(WindowKind::SilenceAfter, 40, [36.5, 37.0, 38.0]),
    ];
    let (_, text) = report(
        &csv(&rows),
        &a_config(),
        Some((&csv(&rows), &a_base_config())),
        Base::Recorded,
    );
    let document = parsed(&text);
    assert_eq!(
        member(&document, &["experiment"]),
        &parsed(
            r#"{"id": "2026-12-06_1510_p08a", "kind": "propeller", "name": "p08a",
                "description": "the propeller's \"first\" print, \\ <b>bold</b> </script> 21 °C",
                "dry_run": false, "state": "done", "direction": "normal", "firmware": "0.9.0",
                "started": "2026-12-06T15:10:00+01:00", "finished": "2026-12-06T15:20:00+01:00",
                "propeller": {"id": "p08a", "diameter_mm": 100, "blades": 2, "material": "PLA",
                    "weighed_mass_g": 3.021, "strength_limit_rpm": 14853.07},
                "sweep": {"start_rpm": 3000, "top_rpm": 7000, "step_up_rpm": 1000,
                    "step_down_rpm": 1000, "down_offset_rpm": 500, "dwell_s": 5, "sweeps": 1,
                    "speed_cap_rpm": 7210},
                "stops": [{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}]}"#
        )
    );
    assert_eq!(
        member(&document, &["head"]),
        &parsed(
            r#"{"supply_voltage_mv": 8986, "supply_setting_v": 9, "supply_top_rpm": 26059.4,
                "cell_rating_g": 100, "throttle_max": 664, "charger_current_ma": 3000,
                "soft_limit_w": 20.2185, "weighed_mass_g": 3.021, "range_thrust_g": 135.000,
                "force_thrust_g": 155.000, "range_push_g": -41.9790, "force_push_g": -61.9790}"#
        )
    );
    assert_eq!(
        names(member(&document, &["base"])),
        [
            "id",
            "source",
            "found",
            "kind",
            "name",
            "dry_run",
            "conditions",
            "warnings",
            "dwells"
        ]
    );
    assert_eq!(member(&document, &["base", "dry_run"]), &Json::Bool(false));
    assert_eq!(
        names(member(&document, &["base", "conditions"])),
        ["experiment", "base"]
    );
    // 2026-12-06T15:10:00+01:00 is 1,796,566,200,000 ms after 1970.
    assert_eq!(
        member(&document, &["base", "conditions", "experiment"]),
        &parsed(
            r#"{"date_unix_ms": 1796566200000, "room_temperature_c": 21.5,
                "supply_rest_mv": 8986, "firmware": "0.9.0", "pole_pairs": 7, "kv": 2900,
                "esc_settings": null, "esc_rpm_range": null}"#
        )
    );
    assert_eq!(
        names(member(&document, &["room"])),
        ["silences", "positions", "changed"]
    );
    assert_eq!(
        names(member(&document, &["room", "positions"])),
        ["top", "plane", "bottom"]
    );
    let top = member(&document, &["room", "positions", "top"]);
    assert_eq!(
        names(top),
        [
            "before_dba",
            "after_dba",
            "floor_dba",
            "change_db",
            "changed"
        ]
    );
    assert_eq!(
        (
            member(top, &["before_dba"]),
            member(top, &["after_dba"]),
            member(top, &["changed"])
        ),
        (
            &Json::Number("36.0000".to_string()),
            &Json::Number("36.5000".to_string()),
            &Json::Bool(false)
        )
    );
    assert_eq!(
        items(member(&document, &["flagged"])),
        [parsed(
            r#"{"flag": "in_range", "kind": "dwell", "sweep": 1, "attempt": 1, "leg": "up",
                "index": 1, "target_rpm": 3000}"#
        )]
    );
    assert_eq!(
        items(member(&document, &["zeros"])),
        [parsed(
            r#"{"sweep": 1, "attempt": 1, "spread_g": 0.150000, "drift": true}"#
        )]
    );
    let dwells = items(member(&document, &["dwells", "rows"]));
    assert_eq!(
        items(&dwells[0])[9..12],
        [
            Json::Number("50.0000".to_string()),
            Json::Number("51.0000".to_string()),
            Json::Number("52.0000".to_string())
        ]
    );
}

/// **The base's warnings**, the codes of the conditions in which the two experiments differ, as
/// the setup's check compares them, with both experiments' conditions beside: here the room, 6 °C
/// warmer at the base. And the base's dwells reckoned with the base's own calibration, never the
/// experiment's.
#[test]
fn the_bases_conditions_and_warnings() {
    let (_, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&csv(&one_sweep()), &a_base_config())),
        Base::Recorded,
    );
    let document = parsed(&text);
    assert_eq!(
        texts(member(&document, &["base", "warnings"])),
        ["base_room"]
    );
    assert_eq!(
        member(
            &document,
            &["base", "conditions", "experiment", "room_temperature_c"]
        ),
        &Json::Number("21.5".to_string())
    );
    assert_eq!(
        member(
            &document,
            &["base", "conditions", "base", "room_temperature_c"]
        ),
        &Json::Number("27.5".to_string())
    );
    assert_eq!(
        member(&document, &["base", "conditions", "base", "kv"]),
        &Json::Number("2900".to_string())
    );
    assert_eq!(
        member(&document, &["base", "kind"]),
        &Json::Text("baseline".to_string())
    );
    assert_eq!(
        member(&document, &["base", "name"]),
        &Json::Text("base01".to_string())
    );
    // The base's dwells reckoned with its own calibration, 500 counts a gram: (100,000 − 97,000)
    // ÷ 500 = 6 g at 3,000 RPM, where the experiment's 1,000 counts a gram make 3 g of the same
    // counts.
    let base_dwells = items(member(&document, &["base", "dwells", "rows"]));
    assert_eq!(
        items(&base_dwells[0])[6],
        Json::Number("6.00000".to_string())
    );
    let dwells = items(member(&document, &["dwells", "rows"]));
    assert_eq!(items(&dwells[0])[6], Json::Number("3.00000".to_string()));
}

/// **The base, each way**: recorded and found; named, `command` as its source; `base=-`, none;
/// the experiment itself, none; recorded but not on the card, not found with a note; and a
/// recorded text that is not an experiment's id, never opened.
#[test]
fn the_base_recorded_named_none_itself_and_missing() {
    let base_csv = csv(&one_sweep());
    let base_config = a_base_config();
    let found = |text: &str| -> (Json, Json, Json, usize) {
        let document = parsed(text);
        (
            member(&document, &["base", "id"]).clone(),
            member(&document, &["base", "source"]).clone(),
            member(&document, &["base", "found"]).clone(),
            items(member(&document, &["deltas", "rows"])).len(),
        )
    };
    let base_text = Json::Text(BASE_ID.to_string());
    let config_json = Json::Text("config.json".to_string());
    let command = Json::Text("command".to_string());

    let (_, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&base_csv, &base_config)),
        Base::Recorded,
    );
    assert_eq!(
        found(&text),
        (base_text.clone(), config_json.clone(), Json::Bool(true), 30)
    );

    let named = Base::Named(BASE_ID.to_string());
    let (_, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&base_csv, &base_config)),
        named,
    );
    assert_eq!(
        found(&text),
        (base_text.clone(), command.clone(), Json::Bool(true), 30)
    );

    let (written, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&base_csv, &base_config)),
        Base::None,
    );
    assert_eq!(
        found(&text),
        (Json::Null, command.clone(), Json::Bool(false), 0)
    );
    assert_eq!((written.base_dwells, written.dwells), (0, 5));

    // A base config.json names that the card lacks: not found, no deltas, a note.
    let (written, text) = report(&csv(&one_sweep()), &a_config(), None, Base::Recorded);
    assert_eq!(
        found(&text),
        (base_text, config_json.clone(), Json::Bool(false), 0)
    );
    assert_eq!(written.base_missing.as_deref(), Some(BASE_ID));
    let notes = texts(member(&parsed(&text), &["notes"]));
    assert_eq!(
        notes,
        [format!("the base {BASE_ID} is not on the card: no deltas")]
    );
    assert_eq!(member(&parsed(&text), &["base", "kind"]), &Json::Null);

    // The experiment named as its own base, recorded or named: none.
    let itself = a_config_with(
        &format!(r#""base": "{BASE_ID}""#),
        &format!(r#""base": "{ID}""#),
    );
    let (_, text) = report(&csv(&one_sweep()), &itself, None, Base::Recorded);
    assert_eq!(
        found(&text),
        (Json::Null, config_json.clone(), Json::Bool(false), 0)
    );
    let (_, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        None,
        Base::Named(ID.to_string()),
    );
    assert_eq!(found(&text), (Json::Null, command, Json::Bool(false), 0));

    // A recorded text that is not an experiment's id: named as it is, never opened, a note, and
    // named as the base not read.
    let odd = a_config_with(&format!(r#""base": "{BASE_ID}""#), r#""base": "../config""#);
    let (written, text) = report(
        &csv(&one_sweep()),
        &odd,
        Some((&base_csv, &base_config)),
        Base::Recorded,
    );
    assert_eq!(
        (written.base, written.base_missing, written.base_unread),
        (None, None, Some("../config".to_string()))
    );
    assert_eq!(
        found(&text),
        (
            Json::Text("../config".to_string()),
            config_json,
            Json::Bool(false),
            0
        )
    );
    let notes = texts(member(&parsed(&text), &["notes"]));
    assert!(notes[0].contains("is not an experiment's id"), "{notes:?}");

    // `base_id` agrees: the id to open, never a path, never the experiment's own.
    let facts = facts_of(&a_config());
    assert_eq!(
        results::base_id(&Base::Recorded, &facts),
        Some(BASE_ID.to_string())
    );
    assert_eq!(results::base_id(&Base::None, &facts), None);
    assert_eq!(results::base_id(&Base::Named(ID.to_string()), &facts), None);
    assert_eq!(
        results::base_id(&Base::Named("../x".to_string()), &facts),
        None
    );
    assert_eq!(results::base_id(&Base::Recorded, &facts_of(&odd)), None);
    // Its own id in other letters is its own folder on the card's FAT, named or recorded.
    assert_eq!(
        results::base_id(&Base::Named(ID.to_uppercase()), &facts),
        None
    );
    let shouted = a_config_with(
        &format!(r#""base": "{BASE_ID}""#),
        &format!(r#""base": "{}""#, ID.to_uppercase()),
    );
    assert_eq!(results::base_id(&Base::Recorded, &facts_of(&shouted)), None);
    // Another experiment's id in other letters is still that one's.
    assert_eq!(
        results::base_id(&Base::Named(BASE_ID.to_uppercase()), &facts),
        Some(BASE_ID.to_uppercase())
    );
}

/// **A base whose points.csv the report cannot read** is not found, its deltas none, a note
/// saying why, and named as the base not read, for the event: a header without a column the
/// report reads, and a file without a whole line.
#[test]
fn a_base_whose_points_csv_cannot_be_read_is_named_unread() {
    let without = csv(&one_sweep()).replacen("cell_mean,", "", 1);
    for (base_points, note) in [
        (
            without.as_str(),
            "the base's points.csv lacks the column cell_mean: no deltas",
        ),
        (
            "",
            "the base's points.csv has no whole line, not even its header: no deltas",
        ),
    ] {
        let (written, text) = report(
            &csv(&one_sweep()),
            &a_config(),
            Some((base_points, &a_base_config())),
            Base::Recorded,
        );
        assert_eq!(notes_of(&text), [note]);
        assert_eq!(
            (written.base, written.base_missing, written.base_unread),
            (None, None, Some(BASE_ID.to_string()))
        );
        assert_eq!(
            member(&parsed(&text), &["base", "found"]),
            &Json::Bool(false)
        );
        assert_eq!(written.deltas, 0);
    }
}

/// **The operator's text read back as it was typed**: a quote, a backslash, `<`, `</script>` and
/// characters beyond ASCII, written through `json::quoted` in plain ASCII and read back by the
/// crate's own reader as the same text.
#[test]
fn the_operators_text_reads_back_the_same() {
    let typed = "the propeller's \"first\" print, \\ <b>bold</b> </script> 21 °C";
    let (_, text) = report(&csv(&one_sweep()), &a_config(), None, Base::None);
    assert!(text.is_ascii());
    let document = parsed(&text);
    assert_eq!(
        member(&document, &["experiment", "description"]),
        &Json::Text(typed.to_string())
    );
    // A flags cell quoted, holding a comma, quotes and a `<`: the same text in the dwell's row.
    // The cell is the tenth, empty in the board's row of the first dwell.
    let printed = csv(&one_sweep());
    let mut lines: Vec<String> = Vec::new();
    for line in printed.lines() {
        match line.contains(",dwell,3000,") {
            true => {
                let mut cells: Vec<&str> = line.split(',').collect();
                cells[9] = "\"a,\"\"b\"\"<\"";
                lines.push(cells.join(","));
            }
            false => lines.push(line.to_string()),
        }
    }
    let changed = format!("{}\n", lines.join("\n"));
    let (_, text) = report(&changed, &a_config(), None, Base::None);
    let dwells = items(member(&parsed(&text), &["dwells", "rows"]));
    assert_eq!(items(&dwells[0])[13], Json::Text("a,\"b\"<".to_string()));
}

/// **No NaN and no infinity is ever printed**: a number that is not finite in points.csv reads as
/// none, and every none prints `null`.
#[test]
fn no_nan_or_infinity_is_printed() {
    let printed = csv(&one_sweep())
        .replacen("3000.00", "NaN", 1)
        .replacen("6.00000", "inf", 1)
        .replacen("50.000", "-inf", 1);
    let (_, text) = report(&printed, &a_config(), None, Base::None);
    for word in ["NaN", "nan", "inf", "Infinity"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
    let dwells = items(member(&parsed(&text), &["dwells", "rows"]));
    assert_eq!(items(&dwells[0])[5], Json::Null);
    assert_eq!(items(&dwells[0])[7], Json::Null);
    assert_eq!(items(&dwells[0])[9], Json::Null);
}

/// **What the report could not read is noted**, at the end: a config.json it could not read, every
/// member then `null`; a last line without its line end, left out; a row of no kind; and a
/// points.csv without a column, refused before anything is written.
#[test]
fn notes_for_what_could_not_be_read() {
    let experiment = Source {
        id: ID.to_string(),
        facts: Err("config.json unreadable: line 1, column 1: expected a value".to_string()),
        points: b"".as_slice(),
        base: Base::Recorded,
    };
    let refused = results::write(Vec::new(), experiment, None::<Source<&[u8]>>, None, "host");
    match refused {
        Err(Problem::Header(why)) => assert!(why.contains("not even its header"), "{why}"),
        other => panic!("{other:?}"),
    }
    let without = csv(&one_sweep()).replacen("cell_mean,", "", 1);
    let experiment = Source {
        id: ID.to_string(),
        facts: Ok(facts_of(&a_config())),
        points: without.as_bytes(),
        base: Base::None,
    };
    match results::write(Vec::new(), experiment, None::<Source<&[u8]>>, None, "host") {
        Err(Problem::Header(why)) => assert_eq!(why, "points.csv lacks the column cell_mean"),
        other => panic!("{other:?}"),
    }

    let mut printed = csv(&one_sweep());
    printed = printed.replacen(",silence_after,", ",silence_later,", 1);
    printed.push_str("1,1,up,9,dwell,9000");
    let experiment = Source {
        id: ID.to_string(),
        facts: Err("config.json unreadable: not a JSON object".to_string()),
        points: printed.as_bytes(),
        base: Base::Recorded,
    };
    let mut out = Vec::new();
    let written = match results::write(&mut out, experiment, None::<Source<&[u8]>>, None, "host") {
        Ok(written) => written,
        Err(problem) => panic!("{}", problem.words()),
    };
    let document = parsed(&String::from_utf8(out).expect("ASCII"));
    let notes = texts(member(&document, &["notes"]));
    assert_eq!(
        notes,
        [
            "config.json unreadable: not a JSON object",
            "points.csv's last line is cut short, without its line end: left out",
            "points.csv holds a row of no kind it knows: left out",
        ]
    );
    assert_eq!(written.notes, 3);
    assert_eq!(written.dwells, 5);
    assert_eq!(member(&document, &["experiment", "id"]), &Json::Null);
    assert_eq!(member(&document, &["made"]), &Json::Null);
    assert_eq!(
        member(&document, &["head", "charger_current_ma"]),
        &Json::Number("3000".to_string())
    );
    // Without a calibration, no thrust from the line and no zeros: points.csv's own thrust.
    assert_eq!(items(member(&document, &["zeros"])), []);
    let dwells = items(member(&document, &["dwells", "rows"]));
    assert_eq!(items(&dwells[0])[6], Json::Number("1.50000".to_string()));
    assert_eq!(
        member(&document, &["room", "silences"]),
        &Json::Number("1".to_string())
    );
}

/// **Conditions that could not be read are noted**, the experiment's and the base's, from a
/// config.json read whole but with no kind, so no experiment's; and a base's config.json that
/// could not be read at all is noted once, in its own words, its conditions not again, the base
/// still found and its dwells written.
#[test]
fn notes_for_conditions_and_for_a_bases_config_json() {
    let no_kind = a_config_with(r#""kind": "propeller", "#, "");
    let (_, text) = report(&csv(&one_sweep()), &no_kind, None, Base::None);
    assert_eq!(
        notes_of(&text),
        ["the conditions were not read: its config.json has no kind, so it is not an experiment's"]
    );
    let base_no_kind = a_base_config().replace(r#""kind": "baseline", "#, "");
    let (_, text) = report(
        &csv(&one_sweep()),
        &a_config(),
        Some((&csv(&one_sweep()), &base_no_kind)),
        Base::Recorded,
    );
    assert_eq!(
        notes_of(&text),
        [
            "the base's conditions were not read: its config.json has no kind, so it is not an \
             experiment's"
        ]
    );
    let points = csv(&one_sweep());
    let (written, text) = report_of(
        ID,
        &points,
        Ok(facts_of(&a_config())),
        Some((&points, Err("config.json unreadable: x".to_string()))),
        Base::Recorded,
    );
    assert_eq!(notes_of(&text), ["the base's config.json unreadable: x"]);
    assert_eq!(written.base.as_deref(), Some(BASE_ID));
    assert_eq!(written.base_dwells, 5);
    assert_eq!(member(&parsed(&text), &["base", "kind"]), &Json::Null);
}

/// **An experiment is never its own base, known by config.json's id** in a folder of any name:
/// one note, and no base looked for. An empty `base` names none, with no note at all.
#[test]
fn the_experiment_named_as_its_own_base_by_its_id() {
    let itself = a_config_with(
        &format!(r#""base": "{BASE_ID}""#),
        &format!(r#""base": "{ID}""#),
    );
    let (written, text) = report_of(
        "folder",
        &csv(&one_sweep()),
        Ok(facts_of(&itself)),
        None,
        Base::Recorded,
    );
    assert_eq!(
        notes_of(&text),
        ["config.json names the experiment itself as its base: none"]
    );
    assert_eq!((written.base, written.base_missing), (None, None));
    assert_eq!(member(&parsed(&text), &["base", "id"]), &Json::Null);
    let empty = a_config_with(&format!(r#""base": "{BASE_ID}""#), r#""base": """#);
    let (written, text) = report_of(
        "folder",
        &csv(&one_sweep()),
        Ok(facts_of(&empty)),
        None,
        Base::Recorded,
    );
    assert_eq!(notes_of(&text), Vec::<String>::new());
    assert_eq!(written.base_missing, None);
    assert_eq!(member(&parsed(&text), &["base", "id"]), &Json::Null);
}

/// **A zero before and a dwell, as the board prints them**: the rows the notes' tests build on.
fn a_zero_and_a_dwell() -> Vec<PointsRow> {
    vec![
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            0,
            100_000.0,
        ),
        printed_dwell(1, 1, Leg::Up, 1, 3000.0, 10, 97_000.0),
    ]
}

/// **Blank lines are passed over without a word**, an empty one and one of commas alone, after
/// the header and at the end; **a row whose quoted cell runs past the line's end is refused**, with
/// a note, the rows before it kept.
#[test]
fn blank_lines_pass_and_a_refused_row_is_noted() {
    let printed = csv(&a_zero_and_a_dwell());
    let header_end = match printed.find('\n') {
        Some(at) => at + 1,
        None => panic!("no header line"),
    };
    let blank = format!(
        "{}\n,,,\n{}\n",
        &printed[..header_end],
        &printed[header_end..]
    );
    let (written, text) = report(&blank, &a_config(), None, Base::None);
    assert_eq!(notes_of(&text), Vec::<String>::new());
    assert_eq!(written.dwells, 1);
    let refused = format!("{printed}1,1,up,2,dwell,4000,\"unclosed\n");
    let (written, text) = report(&refused, &a_config(), None, Base::None);
    assert_eq!(
        notes_of(&text),
        ["points.csv holds a row whose quoted cell runs past the line's end: left out"]
    );
    assert_eq!(written.dwells, 1);
}

/// **One past each bound is counted, with a note**: 65 dwells flagged `in_range` keep 64 entries
/// of `flagged`; 65 zeros after keep 64 of `zeros`; settled dwells at 161 distinct targets keep
/// the first 160 targets' points.
#[test]
fn one_past_each_bound_is_counted() {
    let mut rows = vec![a_zero_and_a_dwell()[0]];
    for index in 1..=65u32 {
        let mut dwell = printed_dwell(
            1,
            1,
            Leg::Up,
            index,
            3000.0 + index as f32,
            10 * index as i64,
            97_000.0,
        );
        dwell.flags = Flags::of(&[Flag::InRange]);
        rows.push(dwell);
    }
    let (_, text) = report(&csv(&rows), &a_config(), None, Base::None);
    assert_eq!(items(&top_member(&text, "flagged")).len(), 64);
    assert_eq!(
        notes_of(&text),
        ["1 more flagged rows past the first 64 are left out of flagged"]
    );

    let mut rows = Vec::new();
    for sweep in 1..=65u32 {
        rows.push(printed_zero(
            WindowKind::ZeroAfter { sweep, attempt: 1 },
            10 * sweep as i64,
            100_000.0,
        ));
    }
    let (_, text) = report(&csv(&rows), &a_config(), None, Base::None);
    assert_eq!(items(&top_member(&text, "zeros")).len(), 64);
    assert_eq!(
        notes_of(&text),
        ["1 more zeros after past the first 64 are left out of zeros"]
    );

    let mut rows = vec![a_zero_and_a_dwell()[0]];
    for index in 1..=161u32 {
        rows.push(printed_dwell(
            1,
            1,
            Leg::Up,
            index,
            3000.0 + index as f32,
            10 * index as i64,
            97_000.0,
        ));
    }
    let (written, text) = report(&csv(&rows), &a_config(), None, Base::None);
    assert_eq!(written.points, 6 * 160);
    assert_eq!(
        notes_of(&text),
        [
            "settled dwells at more than 160 distinct targets: the 1 past them are left out of the \
             points, the ranges and the deltas"
        ]
    );
}

/// **A line longer than 4,096 bytes is passed over, and one of 4,096 read**: a dwell's row, its
/// flags cell padded to that length, read through a reader whose buffer holds 4,096 bytes, so that
/// the line comes in two pieces; the row after it read as ever.
#[test]
fn a_line_longer_than_4096_bytes_is_passed_over() {
    let rows = a_zero_and_a_dwell();
    let zero = rows[0].csv_row();
    let dwell = rows[1].csv_row();
    let after = printed_dwell(1, 1, Leg::Up, 2, 4000.0, 20, 96_000.0).csv_row();
    let too_long = vec!["points.csv holds a line longer than 4096 bytes: left out".to_string()];
    for (length, dwells, notes) in [(4096, 2, Vec::new()), (4097, 1, too_long)] {
        // The flags cell, the tenth, empty in the board's row: padded so the line is `length`.
        let mut cells: Vec<String> = Vec::new();
        for cell in dwell.split(',') {
            cells.push(cell.to_string());
        }
        cells[9] = "x".repeat(length - dwell.len());
        let long = cells.join(",");
        assert_eq!(long.len(), length);
        let text = format!("{}\n{zero}\n{long}\n{after}\n", PointsRow::csv_header());
        let experiment = Source {
            id: ID.to_string(),
            facts: Ok(facts_of(&a_config())),
            points: BufReader::with_capacity(4096, text.as_bytes()),
            base: Base::None,
        };
        let mut out = Vec::new();
        let written =
            match results::write(&mut out, experiment, None::<Source<&[u8]>>, None, "host") {
                Ok(written) => written,
                Err(problem) => panic!("{}", problem.words()),
            };
        let text = match String::from_utf8(out) {
            Ok(text) => text,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(written.dwells, dwells, "{length} bytes");
        assert_eq!(notes_of(&text), notes, "{length} bytes");
    }
}

/// **A write that fails** is the caller's `card_error`, with its words.
#[test]
fn a_write_that_fails_is_a_problem() {
    /// A writer that refuses every byte.
    struct Refusing;
    impl std::io::Write for Refusing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("the card is full"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let points = csv(&one_sweep());
    let experiment = Source {
        id: ID.to_string(),
        facts: Ok(facts_of(&a_config())),
        points: points.as_bytes(),
        base: Base::None,
    };
    match results::write(Refusing, experiment, None::<Source<&[u8]>>, None, "host") {
        Err(Problem::Write(error)) => assert_eq!(
            Problem::Write(error).words(),
            "results.json could not be written: the card is full"
        ),
        Err(problem) => panic!("{}", problem.words()),
        Ok(written) => panic!("{written:?}"),
    }
    let read = Problem::Read(Side::Base, std::io::Error::other("no card"));
    assert_eq!(
        read.words(),
        "the base's points.csv could not be read: no card"
    );
}

/// **results.rs's interface, held still** (tests/types.rs says how). A signature whose answer
/// borrows from an argument is written with `for<'a>`. Clippy would have the long types named
/// with a `type` alias, but here they are spelled out whole on purpose, as the signatures they
/// hold still.
#[test]
#[allow(clippy::type_complexity)]
fn results_keeps_its_signatures() {
    let _: &str = results::FORMAT;
    let _: usize = results::TARGETS_MOST;
    let _: [&str; 14] = results::DWELL_COLUMNS;
    let _: [&str; 7] = results::POINT_COLUMNS;
    let _: [&str; 8] = results::DELTA_COLUMNS;
    let _: [Quantity; 6] = Quantity::ALL;
    let _: fn(Quantity) -> &'static str = Quantity::word;
    let _: fn(Quantity) -> &'static str = Quantity::unit;
    let _: fn(Quantity) -> bool = Quantity::takes_percent;
    let _: fn(Quantity) -> usize = Quantity::index;
    let _: fn(&[(String, Json)]) -> Facts = results::facts;
    let _: fn(&Facts) -> Head = results::head;
    let _: fn(&Base, &Facts) -> Option<String> = results::base_id;
    let _: fn(&Dwell, Quantity) -> Option<f64> = Dwell::value;
    let _: fn(&Dwell) -> bool = Dwell::is_settled;
    let _: fn(Option<f64>) -> ZeroLine = ZeroLine::new;
    let _: fn(&mut ZeroLine, &Row, &mut Vec<Dwell>) = ZeroLine::push;
    let _: fn(&mut ZeroLine, &mut Vec<Dwell>) = ZeroLine::finish;
    let _: fn() -> Settled = Settled::new;
    let _: fn(&mut Settled, &Dwell) = Settled::add;
    let _: fn(&Settled, Quantity) -> Vec<SettledPoint> = Settled::points;
    let _: fn(&Settled, Quantity, f64) -> Option<Range> = Settled::range;
    let _: fn(&Settled) -> bool = Settled::in_order;
    let _: fn(&Settled) -> u32 = Settled::left_out;
    let _: fn(Settled) -> [Vec<SettledPoint>; 6] = Settled::into_points;
    let _: fn(&[SettledPoint], f64) -> Option<f64> = results::interpolated;
    let _: for<'a> fn(&'a [Vec<SettledPoint>; 6], &'a [Vec<SettledPoint>; 6]) -> Deltas<'a> =
        results::deltas;
    let _: fn(&Delta) -> &'static str = Delta::note;
    let _: for<'a, 'b> fn(Option<&'a [Option<f64>; 3]>, Option<&'b [Option<f64>; 3]>) -> Room =
        results::room;
    let _: fn(Option<f64>) -> ZeroSpreads = ZeroSpreads::new;
    let _: fn(&mut ZeroSpreads, &Row) = ZeroSpreads::push;
    let _: for<'a> fn(&'a ZeroSpreads) -> &'a [ZeroSpread] = ZeroSpreads::spreads;
    let _: fn(&ZeroSpreads) -> u32 = ZeroSpreads::left_out;
    let _: fn(&[Row], Option<f64>) -> Vec<ZeroSpread> = results::zero_spreads;
    let _: fn(&Row, &mut Vec<Flagged>) = results::flagged;
    let _: fn(&Problem) -> String = Problem::words;
    let _: for<'a, 'b> fn(
        Vec<u8>,
        Source<&'static [u8]>,
        Option<Source<&'static [u8]>>,
        Option<&'a str>,
        &'b str,
    ) -> Result<Written, Problem> = results::write;
    let _ = Head {
        supply_voltage_mv: Some(8_986u64),
        supply_setting_v: Some(9u32),
        supply_top_rpm: Some(26_059.4f64),
        cell_rating_g: Some(100f64),
        throttle_max: Some(664u32),
        charger_current_ma: 3_000u32,
        soft_limit_w: Some(20.2185f64),
        weighed_mass_g: Some(3.021f64),
        range_thrust_g: Some(135f64),
        force_thrust_g: Some(155f64),
        range_push_g: Some(-41.979f64),
        force_push_g: Some(-61.979f64),
    };
    let _ = Facts {
        id: Some(ID.to_string()),
        kind: None::<String>,
        name: None::<String>,
        description: None::<String>,
        dry_run: Some(false),
        state: None::<String>,
        direction: None::<String>,
        firmware: None::<String>,
        started: None::<String>,
        finished: None::<String>,
        propeller: PropellerFacts {
            id: None::<String>,
            diameter_mm: None::<f64>,
            blades: None::<f64>,
            material: None::<String>,
            weighed_mass_g: None::<f64>,
            strength_limit_rpm: None::<f64>,
        },
        sweep: SweepFacts {
            start_rpm: None::<f64>,
            top_rpm: None::<f64>,
            step_up_rpm: None::<f64>,
            step_down_rpm: None::<f64>,
            down_offset_rpm: None::<f64>,
            dwell_s: None::<f64>,
            sweeps: None::<f64>,
            speed_cap_rpm: None::<f64>,
        },
        stops: None::<Json>,
        base: None::<String>,
        supply_voltage_mv: Some(8_986u32),
        supply_setting_v: Some(9u32),
        kv: None::<f64>,
        throttle_margin: None::<f64>,
        cell_rating_g: None::<f64>,
        counts_per_gram: None::<f64>,
        moving_mass_g: None::<f64>,
        range_percent: None::<f64>,
        force_limit_percent: None::<f64>,
        power_soft_percent: None::<f64>,
        power_hard_limit_w: None::<f64>,
        charger_current_ma: Some(3_000u32),
        conditions: Ok::<Conditions, String>(Conditions::default()),
    };
    let _ = Range {
        low: None::<f64>,
        high: None::<f64>,
        sweeps: Some(1u32),
        dwells: 1u32,
    };
    let _ = Delta {
        target_rpm: 3000f64,
        rpm: 3000f64,
        quantity: Quantity::Thrust,
        value: 1f64,
        base_value: None::<f64>,
        delta: None::<f64>,
        delta_percent: None::<f64>,
    };
    let _ = RoomPosition {
        position: Position::Top,
        before_dba: None::<f64>,
        after_dba: None::<f64>,
        floor_dba: 36f64,
        change_db: None::<f64>,
        changed: None::<bool>,
    };
    let _ = Written {
        dwells: 1u32,
        base_dwells: 0u32,
        points: 6u32,
        deltas: 0u32,
        notes: 0u32,
        base: None::<String>,
        base_missing: None::<String>,
        base_unread: None::<String>,
        bytes: 1u64,
    };
    match Base::None {
        Base::Recorded | Base::Named(_) | Base::None => {}
    }
    match Side::Base {
        Side::Experiment | Side::Base => {}
    }
    match Quantity::Thrust {
        Quantity::Thrust | Quantity::Power | Quantity::PowerLessIdle | Quantity::Sound(_) => {}
    }
}
