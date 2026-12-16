//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The three rules that end an up leg early** (protocol.md, "The range rule"; "The supply"):
//! the range rule on two samples running and not on one, with the moving mass in the cell's net
//! load; the soft limit at each setting of the supply's table, 11.25, 20.25, 27, 33.75 and 36 W,
//! the last one capped at 90 % of the hard limit; the power rule on a dwell's means; two
//! unsettled points in a row; and each rule's flag and event.

mod fixtures;

use experiment::turning::{self, TurnReason, Turning};
use experiment::{EventKind, Flag, Means, RunParameters};

/// **A dwell's means** as the power rule reads them: its mean voltage and its mean V × I.
fn dwell(supply_v: f64, power_w: f64) -> Means {
    Means {
        supply_v: Some(supply_v),
        power_w: Some(power_w),
        ..Means::default()
    }
}

/// The protocol's numbers are the module's.
#[test]
fn the_numbers_are_protocol_md_s() {
    assert_eq!(turning::RANGE_SAMPLES, 2);
    assert_eq!(turning::SOFT_CAP_SHARE, 0.9);
    assert_eq!(turning::UNSETTLED_IN_A_ROW, 2);
}

/// **The range rule on two samples running, not on one**: with the defaults the cell's range is
/// 90 % of 100 g, so with the fixtures' 45 g moving mass it acts past 135 g of thrust. Exactly
/// on it is not past; one sample past it is not two; a sample back inside starts the count again.
#[test]
fn the_range_rule_fires_on_two_samples_running_not_on_one() {
    let mut turning = Turning::new(&fixtures::calibrated());
    assert_eq!(turning.thrust(135.0, 0.0), None);
    assert_eq!(turning.thrust(135.0, 0.0), None);
    assert_eq!(turning.thrust(135.5, 0.0), None);
    assert_eq!(turning.thrust(120.0, 0.0), None);
    assert_eq!(turning.thrust(135.5, 0.0), None);
    assert_eq!(turning.thrust(135.5, 0.0), Some(TurnReason::Range));
}

/// **The net load is |thrust − `moving_mass_g`|**: the moving parts press on the cell and thrust
/// lifts them. 91 g of thrust alone would be past 90 g; it leaves 46 g on the cell. A pull the
/// other way, −46 g of thrust, loads the cell with 91 g, and that is past the range too.
#[test]
fn the_net_load_counts_the_moving_mass() {
    let mut turning = Turning::new(&fixtures::calibrated());
    for _ in 0..5 {
        assert_eq!(turning.thrust(91.0, 0.0), None);
    }
    assert_eq!(turning.thrust(-46.0, 0.0), None);
    assert_eq!(turning.thrust(-46.0, 0.0), Some(TurnReason::Range));
}

/// **A pushing propeller's own weight counts**: the cell is pressed by the moving mass, the
/// propeller and the push. With a 5 g propeller, −41 g of thrust presses it with 91 g, past the
/// range; without the propeller's weight it would be 86 g and the rule would not act. Lifting, the
/// weight is left out, so a pull of 136 g against the 45 g moving mass is past the range with or
/// without a propeller.
#[test]
fn a_pushing_propellers_weight_counts_on_the_pressing_side() {
    let mut weighed = Turning::new(&fixtures::calibrated());
    assert_eq!(weighed.thrust(-41.0, 5.0), None);
    assert_eq!(weighed.thrust(-41.0, 5.0), Some(TurnReason::Range));
    let mut unweighed = Turning::new(&fixtures::calibrated());
    for _ in 0..5 {
        assert_eq!(unweighed.thrust(-41.0, 0.0), None);
    }
    let mut lifting = Turning::new(&fixtures::calibrated());
    assert_eq!(lifting.thrust(136.0, 5.0), None);
    assert_eq!(lifting.thrust(136.0, 5.0), Some(TurnReason::Range));
    assert_eq!(turning::net_load_g(0.0, 45.0, 5.0), 50.0);
    assert_eq!(turning::net_load_g(136.0, 45.0, 5.0), 91.0);
    assert_eq!(turning::net_load_g(-41.0, 45.0, 5.0), 91.0);
}

/// **Without the cell's calibration the range rule cannot act**: no moving mass, no net load.
#[test]
fn without_the_calibration_the_range_rule_cannot_act() {
    let mut turning = Turning::new(&RunParameters::default());
    for _ in 0..5 {
        assert_eq!(turning.thrust(500.0, 0.0), None);
    }
}

/// **The soft limit at each setting** (protocol.md, "The supply", its table): 75 % of the
/// charger's 3,000 mA times the voltage, 11.25 W at 5 V up to 33.75 W at 15 V; at 20 V the 45 W
/// this gives is capped at 90 % of the 40 W hard limit, 36 W.
#[test]
fn the_soft_limit_at_each_setting() {
    let parameters = RunParameters::default();
    for (setting_v, soft_w) in [
        (5.0, 11.25),
        (9.0, 20.25),
        (12.0, 27.0),
        (15.0, 33.75),
        (20.0, 36.0),
    ] {
        let limit_w = turning::soft_limit_w(&parameters, setting_v);
        assert!(
            (limit_w - soft_w).abs() < 1e-9,
            "{setting_v} V: {limit_w} W, not {soft_w} W"
        );
    }
}

/// **The soft limit follows the dwell's own voltage and the charger's current**: a 9 V charger
/// sagging to 8.6 V gives 19.35 W, and one of 2,000 mA at 9 V gives 13.5 W.
#[test]
fn the_soft_limit_follows_the_voltage_and_the_charger() {
    let parameters = RunParameters::default();
    assert!((turning::soft_limit_w(&parameters, 8.6) - 19.35).abs() < 1e-9);
    let small_charger = RunParameters {
        charger_current_ma: 2000,
        ..RunParameters::default()
    };
    assert!((turning::soft_limit_w(&small_charger, 9.0) - 13.5).abs() < 1e-9);
}

/// **The power rule on a dwell's means**: at a mean of 9 V the soft limit is 20.25 W. A dwell
/// on it turns nothing, one past it turns the leg; a dwell without the INA226's means cannot be
/// judged.
#[test]
fn the_power_rule_on_a_dwell_s_means() {
    let mut turning = Turning::new(&fixtures::calibrated());
    assert_eq!(turning.dwell_done(&dwell(9.0, 20.25), false), None);
    assert_eq!(turning.dwell_done(&Means::default(), false), None);
    assert_eq!(
        turning.dwell_done(&dwell(9.0, 20.3), false),
        Some(TurnReason::Power)
    );
}

/// **Two unsettled points in a row turn the leg**, as at the throttle ceiling; a settled point
/// between two unsettled ones starts the count again.
#[test]
fn two_unsettled_points_in_a_row_turn_the_leg() {
    let mut turning = Turning::new(&fixtures::calibrated());
    let quiet = dwell(9.0, 5.0);
    assert_eq!(turning.dwell_done(&quiet, true), None);
    assert_eq!(turning.dwell_done(&quiet, false), None);
    assert_eq!(turning.dwell_done(&quiet, true), None);
    assert_eq!(
        turning.dwell_done(&quiet, true),
        Some(TurnReason::Unsettled)
    );
}

/// **A leg turns once, and a new leg starts the counts again**: after the range rule turned the
/// leg, a dwell past the soft limit says nothing more; the next leg hears it, and a sample over
/// the range before `new_leg` does not count with one after it.
#[test]
fn a_leg_turns_once_and_a_new_leg_starts_again() {
    let mut turning = Turning::new(&fixtures::calibrated());
    assert_eq!(turning.thrust(140.0, 0.0), None);
    assert_eq!(turning.thrust(140.0, 0.0), Some(TurnReason::Range));
    assert_eq!(turning.thrust(140.0, 0.0), None);
    assert_eq!(turning.dwell_done(&dwell(9.0, 25.0), true), None);
    turning.new_leg();
    assert_eq!(
        turning.dwell_done(&dwell(9.0, 25.0), false),
        Some(TurnReason::Power)
    );
    turning.new_leg();
    assert_eq!(turning.thrust(140.0, 0.0), None);
    assert_eq!(turning.dwell_done(&dwell(9.0, 5.0), true), None);
    turning.new_leg();
    assert_eq!(turning.thrust(140.0, 0.0), None);
    assert_eq!(turning.dwell_done(&dwell(9.0, 5.0), true), None);
}

/// **Each reason's flag and event**: `in_range` and `range`, `near_power` and `power`, and
/// `unsettled` with no event, as protocol.md lists none for it.
#[test]
fn each_reason_s_flag_and_event() {
    assert_eq!(TurnReason::Range.flag(), Flag::InRange);
    assert_eq!(TurnReason::Range.event_kind(), Some(EventKind::Range));
    assert_eq!(TurnReason::Power.flag(), Flag::NearPower);
    assert_eq!(TurnReason::Power.event_kind(), Some(EventKind::Power));
    assert_eq!(TurnReason::Unsettled.flag(), Flag::Unsettled);
    assert_eq!(TurnReason::Unsettled.event_kind(), None);
}

/// **The soft limit's two forms agree within `f32` precision**: the run's, from the firmware's
/// `f32` parameters, and the report's, from config.json's text read as `f64`s, over a sweep of
/// typed values and voltages -- each input read from the same text both ways, as the board keeps
/// one and the report the other.
#[test]
fn the_soft_limits_two_forms_agree() {
    let mut compared = 0;
    for current in ["3000", "2250", "1500", "4999"] {
        for soft in ["75", "62.5", "80.3", "100"] {
            for hard in ["40", "35.7", "12.1"] {
                for volts in [5.012, 8.986, 12.03, 20.95] {
                    let parameters = RunParameters {
                        charger_current_ma: current.parse().expect("whole"),
                        power_soft_percent: soft.parse().expect("a number"),
                        power_hard_limit_w: hard.parse().expect("a number"),
                        ..RunParameters::default()
                    };
                    let as_f32 = turning::soft_limit_w(&parameters, volts);
                    let as_f64 = turning::soft_limit_w_f64(
                        current.parse().expect("a number"),
                        soft.parse().expect("a number"),
                        hard.parse().expect("a number"),
                        volts,
                    );
                    // Each input rounded to an `f32` moves the answer by at most its own share.
                    assert!(
                        (as_f32 - as_f64).abs() <= as_f64.abs() * 3.0 * f32::EPSILON as f64,
                        "{current} {soft} {hard} {volts}: {as_f32} {as_f64}"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, 4 * 4 * 3 * 4);
    // Inputs an `f32` holds exactly give the very same number: one formula.
    let parameters = RunParameters::default();
    assert_eq!(
        turning::soft_limit_w(&parameters, 8.986),
        turning::soft_limit_w_f64(3000.0, 75.0, 40.0, 8.986)
    );
}

/// **turning.rs's interface, held still** (tests/types.rs says how): the three rules that turn
/// an up leg.
#[test]
fn turning_keeps_its_signatures() {
    use experiment::turning::{self, TurnReason, Turning};
    use experiment::{EventKind, Flag, Means, RunParameters};
    let _: u32 = turning::RANGE_SAMPLES;
    let _: f64 = turning::SOFT_CAP_SHARE;
    let _: u32 = turning::UNSETTLED_IN_A_ROW;
    let _: fn(&RunParameters, f64) -> f64 = turning::soft_limit_w;
    let _: fn(f64, f64, f64, f64) -> f64 = turning::soft_limit_w_f64;
    let _: fn(TurnReason) -> Flag = TurnReason::flag;
    let _: fn(TurnReason) -> Option<EventKind> = TurnReason::event_kind;
    let _: fn(&RunParameters) -> Turning = Turning::new;
    let _: fn(&mut Turning, f64, f64) -> Option<TurnReason> = Turning::thrust;
    let _: fn(f64, f32, f64) -> f64 = turning::net_load_g;
    let _: fn(&mut Turning, &Means, bool) -> Option<TurnReason> = Turning::dwell_done;
    let _: fn(&mut Turning) = Turning::new_leg;
    match TurnReason::Range {
        TurnReason::Range | TurnReason::Power | TurnReason::Unsettled => {}
    }
}
