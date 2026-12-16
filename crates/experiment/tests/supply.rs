//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply from the voltage the INA226 measures, the watch on the trigger's switches, and an
//! experiment's guard on its voltage** (protocol.md, "The supply"): a voltage within 10 % of 5, 9,
//! 12, 15 or 20 V matches that setting, the trigger's guide and the voltage's label; an arming
//! takes any voltage from 4 V to 21 V, its upper stop 5 % above the voltage at rest, at least
//! 0.5 V, and its lower stop under it by 0.5 V and 0.54 Ω × the current, so that 15 V turned to
//! 12 V stops the motor at any load. The switches' map shows from a change between two levels the
//! supply held at rest, a second each, until 30 s after the last; never for the supply's coming or
//! going, nor for its sag while the motor is armed. An experiment's guard answers once the supply
//! holds, at rest, a voltage more than 10 % from the experiment's, near a setting or not, and never
//! for its sag while the motor is driven, nor for its going. A second with a reading under 4 V is
//! the supply gone, so no outage, however short, leaves a level or a voltage behind; a second whose
//! lowest reading is more than 2 % under its mean holds a step, and no voltage. Start takes a
//! voltage only when the supply holds it steadily, and Retry by id goes on only within 10 % of the
//! voltage it ran at.
//!
//! The readings are fed as the board's main loop feeds them: every pass, here every 10 ms, the
//! INA226's bus voltage over the second before, its mean and its lowest -- so a step in the supply
//! reaches the watch as a ramp a second long ([`MeanOfSecond`]).

use std::collections::VecDeque;

use experiment::supply::{self, Level, Moved, Second, SwitchWatch, VoltageGuard};

/// The main loop's pass, as fed here: 10 ms.
const PASS_US: i64 = 10_000;

/// One second, in microseconds.
const SECOND_US: i64 = 1_000_000;

/// **The supply's last second as the board has it**: what the INA226 measured over the second
/// before each pass, its mean and its lowest, as readings.rs's `supply_second` gives them. `None`
/// before any reading.
struct MeanOfSecond {
    /// The readings of the last second, with their times.
    readings: VecDeque<(i64, f32)>,
}

impl MeanOfSecond {
    fn new() -> MeanOfSecond {
        MeanOfSecond {
            readings: VecDeque::new(),
        }
    }

    /// The INA226 reads `millivolts` at `now_us`; the second before is answered, its mean and its
    /// lowest.
    fn read(&mut self, now_us: i64, millivolts: f32) -> Option<Second> {
        self.readings.push_back((now_us, millivolts));
        while let Some(&(oldest_us, _)) = self.readings.front() {
            match now_us - oldest_us > SECOND_US {
                true => {
                    self.readings.pop_front();
                }
                false => break,
            }
        }
        let mut sum = 0.0;
        let mut lowest_mv = f32::INFINITY;
        for (_, reading) in &self.readings {
            sum += reading;
            lowest_mv = lowest_mv.min(*reading);
        }
        Some(Second {
            mean_mv: sum / self.readings.len() as f32,
            lowest_mv,
        })
    }
}

/// **A stand fed pass by pass**: the watch, the supply's mean, the time.
struct Stand {
    watch: SwitchWatch,
    mean: MeanOfSecond,
    now_us: i64,
}

impl Stand {
    fn new() -> Stand {
        Stand {
            watch: SwitchWatch::new(),
            mean: MeanOfSecond::new(),
            now_us: 0,
        }
    }

    /// **The supply at `millivolts` for `seconds`**, the motor at rest unless `armed`: a pass
    /// every 10 ms. Answers whether the map was up at any pass in that time.
    fn supply(&mut self, millivolts: f32, seconds: f64, armed: bool) -> bool {
        let passes = (seconds * 1e6 / PASS_US as f64).round() as i64;
        let mut shown = false;
        for _ in 0..passes {
            self.now_us += PASS_US;
            let second = self.mean.read(self.now_us, millivolts);
            self.watch.observe(self.now_us, second, armed);
            if self.watch.showing(self.now_us) {
                shown = true;
            }
        }
        shown
    }

    /// The INA226 silent for `seconds`: no reading, and the board's mean ages out of it.
    fn silent(&mut self, seconds: f64) {
        let passes = (seconds * 1e6 / PASS_US as f64).round() as i64;
        for _ in 0..passes {
            self.now_us += PASS_US;
            self.mean = MeanOfSecond::new();
            self.watch.observe(self.now_us, None, false);
        }
    }

    fn showing(&self) -> bool {
        self.watch.showing(self.now_us)
    }
}

/// The protocol's numbers are the module's, with their types.
#[test]
fn the_numbers_are_the_protocols() {
    let settings: [u32; 5] = supply::SETTINGS_V;
    assert_eq!(settings, [5, 9, 12, 15, 20]);
    let present: f32 = supply::PRESENT_MV;
    assert_eq!(present, 4_000.0);
    let hold: i64 = supply::HOLD_US;
    assert_eq!(hold, 1_000_000);
    let rest: i64 = supply::REST_US;
    assert_eq!(rest, 2_000_000);
    let shown: i64 = supply::SHOWN_FOR_US;
    assert_eq!(shown, 30_000_000);
    let stand_max: f32 = supply::STAND_MAX_MV;
    assert_eq!(stand_max, 21_000.0);
    let leads: f32 = supply::LEADS_OHM;
    assert_eq!(leads, 0.27);
    // Twice the leads' estimate, to the last bit: doubling a float is exact.
    let floor: f32 = supply::FLOOR_OHM;
    assert_eq!(floor, 2.0 * supply::LEADS_OHM);
    assert_eq!(floor, 0.54);
    let high: f32 = supply::HIGH_PERCENT;
    assert_eq!(high, 5.0);
    let high_least: f32 = supply::HIGH_LEAST_MV;
    assert_eq!(high_least, 500.0);
    let floor_margin: f32 = supply::FLOOR_MARGIN_MV;
    assert_eq!(floor_margin, 500.0);
    let step: f32 = supply::LIMIT_STEP_MV;
    assert_eq!(step, 100.0);
    let moved: f32 = supply::MOVED_PERCENT;
    assert_eq!(moved, 10.0);
    let steady: f32 = supply::STEADY_PERCENT;
    assert_eq!(steady, 2.0);
    let above_9v: f32 = supply::ABOVE_9V_MV;
    assert_eq!(above_9v, 9_900.0);
}

/// **Within 10 % of a setting, both edges in**, and nothing between two settings' bands.
#[test]
fn a_voltage_matches_the_setting_it_is_within_ten_percent_of() {
    let cases: [(f32, Option<u32>); 16] = [
        (4_499.0, None),
        (4_500.0, Some(5)),
        (5_500.0, Some(5)),
        (5_501.0, None),
        (8_100.0, Some(9)),
        (8_986.0, Some(9)),
        (9_900.0, Some(9)),
        (9_901.0, None),
        (10_800.0, Some(12)),
        (13_200.0, Some(12)),
        (13_350.0, None),
        (13_500.0, Some(15)),
        (16_500.0, Some(15)),
        (18_000.0, Some(20)),
        (22_000.0, Some(20)),
        (22_001.0, None),
    ];
    for (millivolts, expected) in cases {
        assert_eq!(
            supply::matching_setting(millivolts),
            expected,
            "{millivolts} mV"
        );
    }
}

/// **Absent under 4 V, a setting within its band, near none between.**
#[test]
fn a_voltage_has_a_level() {
    assert_eq!(supply::level(0.0), Level::Absent);
    assert_eq!(supply::level(3_999.0), Level::Absent);
    assert_eq!(supply::level(4_000.0), Level::NearNone);
    assert_eq!(supply::level(4_500.0), Level::Setting(5));
    assert_eq!(supply::level(7_000.0), Level::NearNone);
    assert_eq!(supply::level(8_986.0), Level::Setting(9));
    assert_eq!(supply::level(20_050.0), Level::Setting(20));
    assert_eq!(supply::level(23_000.0), Level::NearNone);
}

/// **No map before any change**, and none for the board starting on a supply already there.
#[test]
fn the_board_starting_on_a_supply_shows_no_map() {
    let mut stand = Stand::new();
    assert!(!stand.showing());
    assert!(!stand.supply(8_986.0, 5.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(9)));
}

/// **The charger plugged in is no change**: from nothing to a level.
#[test]
fn the_charger_plugged_in_shows_no_map() {
    let mut stand = Stand::new();
    assert!(!stand.supply(0.0, 3.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Absent));
    assert!(!stand.supply(12_020.0, 5.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(12)));
}

/// **The switches moved from 9 to 12 V**: the map from the second the new level has held -- the
/// mean's second to cross the step, then the hold's -- until 30 s after.
#[test]
fn a_change_between_two_settings_shows_the_map_for_thirty_seconds() {
    let mut stand = Stand::new();
    assert!(!stand.supply(9_010.0, 5.0, false));
    let moved_us = stand.now_us;
    // The mean leaves the 9 V band after 0.3 s and reaches the 12 V band after about 0.6 s; the
    // new level holds its second after that, so the map is up within two seconds of the switch.
    assert!(stand.supply(12_020.0, 2.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(12)));
    // Find when it came up: the first pass after the move whose answer is yes.
    let mut first_us = None;
    let mut probe = moved_us;
    while probe <= stand.now_us {
        if stand.watch.showing(probe) && first_us.is_none() {
            first_us = Some(probe);
        }
        probe += PASS_US;
    }
    let first_us = match first_us {
        Some(first_us) => first_us,
        None => panic!("never shown"),
    };
    assert!(
        first_us - moved_us >= supply::HOLD_US,
        "{} us",
        first_us - moved_us
    );
    assert!(
        first_us - moved_us <= 2 * SECOND_US,
        "{} us",
        first_us - moved_us
    );
    // Up for 30 s from then, to the microsecond, and down after.
    assert!(stand.watch.showing(first_us + supply::SHOWN_FOR_US - 1));
    assert!(!stand.watch.showing(first_us + supply::SHOWN_FOR_US));
}

/// **The mean's ramp through a setting between is no level**: from 9 to 15 V the second's mean
/// crosses the 12 V band in 0.4 s, which holds nothing; 15 V is the level held next.
#[test]
fn a_setting_crossed_on_the_way_is_not_held() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    // Watch every pass: 12 V must never be the level held.
    for _ in 0..300 {
        stand.supply(15_000.0, 0.01, false);
        assert_ne!(stand.watch.held(), Some(Level::Setting(12)));
    }
    assert_eq!(stand.watch.held(), Some(Level::Setting(15)));
    assert!(stand.showing());
}

/// **The charger out is no change**: the falling mean crosses 5 V and the bands between, holding
/// none of them a second, and comes to nothing; plugged in again, at another setting or the same,
/// the supply came from nothing.
#[test]
fn the_charger_out_and_in_again_shows_no_map() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    assert!(!stand.supply(0.0, 5.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Absent));
    assert!(!stand.supply(9_000.0, 5.0, false));
    assert!(!stand.supply(0.0, 5.0, false));
    assert!(!stand.supply(15_000.0, 5.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(15)));
}

/// **The charger out and straight back in is no change either**, however quick: a reading under
/// 4 V in the second is the supply gone at once. Outages of 0.6, 0.8 and 1.2 s, a quick unplug and
/// plug, with the trigger at 12 V after them, show no map.
#[test]
fn a_quick_unplug_and_plug_at_another_setting_shows_no_map() {
    for outage in [0.6, 0.8, 1.2] {
        let mut stand = Stand::new();
        stand.supply(9_000.0, 5.0, false);
        stand.supply(0.0, outage, false);
        assert_eq!(stand.watch.held(), Some(Level::Absent), "{outage} s");
        assert!(!stand.supply(12_000.0, 5.0, false), "{outage} s");
        assert_eq!(stand.watch.held(), Some(Level::Setting(12)), "{outage} s");
    }
}

/// **A level near no setting is a level**: from 9 V to a charger giving 7.2 V, the map shows, and
/// again back to a setting.
#[test]
fn near_no_setting_is_a_level_of_its_own() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    assert!(stand.supply(7_200.0, 3.0, false));
    assert_eq!(stand.watch.held(), Some(Level::NearNone));
    // 40 s on, the map is down; back to 9 V, up again.
    stand.supply(7_200.0, 40.0, false);
    assert!(!stand.showing());
    assert!(stand.supply(9_000.0, 3.0, false));
}

/// **Under load nothing is judged**: the supply sagging while the motor is armed, and back after,
/// shows no map; the first reading judged is REST_US after the motor was disarmed.
#[test]
fn a_sag_under_load_shows_no_map() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    // Armed: a sag to 7 V, near no setting, for 10 s.
    assert!(!stand.supply(7_000.0, 10.0, true));
    // Disarmed: the voltage recovers at once, but the mean still holds the sag for a second.
    assert!(!stand.supply(9_000.0, 5.0, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(9)));
}

/// **A change while the motor was armed shows once it is disarmed**: the switches moved under a
/// run, its limits stopped it, and the map follows the rest.
#[test]
fn a_change_made_while_armed_shows_after_the_rest() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    assert!(!stand.supply(12_000.0, 5.0, true));
    let disarmed_us = stand.now_us;
    assert!(stand.supply(12_000.0, 5.0, false));
    // Not before REST_US and a held second after the disarm.
    let mut first_us = None;
    let mut probe = disarmed_us;
    while probe <= stand.now_us {
        if stand.watch.showing(probe) && first_us.is_none() {
            first_us = Some(probe);
        }
        probe += PASS_US;
    }
    let first_us = match first_us {
        Some(first_us) => first_us,
        None => panic!("never shown"),
    };
    assert!(first_us - disarmed_us >= supply::REST_US + supply::HOLD_US);
}

/// **A silent INA226 starts the level's second afresh**: 12 V for 0.6 s, a gap, 12 V for 0.6 s
/// more holds nothing; a whole second after the gap does.
#[test]
fn a_gap_in_the_readings_restarts_the_hold() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    // The mean crosses to 12 V after about 0.6 s; then 0.6 s at 12 V, a gap, 0.6 s more.
    stand.supply(12_000.0, 1.2, false);
    assert_eq!(stand.watch.held(), Some(Level::Setting(9)));
    stand.silent(0.1);
    assert!(!stand.supply(12_000.0, 0.6, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(9)));
    assert!(stand.supply(12_000.0, 0.6, false));
    assert_eq!(stand.watch.held(), Some(Level::Setting(12)));
}

/// **Each change starts the 30 s again**: 9 to 12, then 12 to 15 twenty seconds on, shown until
/// 30 s after the second.
#[test]
fn each_change_starts_the_thirty_seconds_again() {
    let mut stand = Stand::new();
    stand.supply(9_000.0, 5.0, false);
    stand.supply(12_000.0, 3.0, false);
    assert!(stand.showing());
    stand.supply(12_000.0, 20.0, false);
    stand.supply(15_000.0, 3.0, false);
    assert!(stand.showing());
    // 25 s on from there: past 30 s since the first change, inside 30 s since the second.
    assert!(stand.supply(15_000.0, 25.0, false));
    assert!(stand.showing());
    stand.supply(15_000.0, 10.0, false);
    assert!(!stand.showing());
}

// --- the stand's range, and an arming's limits ---------------------------------------------------

/// Two voltages the same to a hundredth of a millivolt: a floor worked in `f32` may differ from
/// the decimal sum in its last bit.
fn close(millivolts: f32, expected_mv: f32) -> bool {
    (millivolts - expected_mv).abs() < 0.01
}

/// **An arming waits for a settled supply**: the newest reading within 2 % of the second's mean,
/// both edges in; a load just ended (11,330 mV in the mean, 12,000 mV now) or a charger just
/// plugged in (7,500 mV in the mean) waits, as does a moment with no reading.
#[test]
fn an_arming_waits_until_the_newest_reading_agrees_with_the_mean() {
    assert_eq!(supply::settling_refusal(12_000.0, Some(12_100.0)), None);
    assert_eq!(supply::settling_refusal(10_000.0, Some(10_200.0)), None);
    assert_eq!(supply::settling_refusal(10_000.0, Some(9_800.0)), None);
    assert!(supply::settling_refusal(10_000.0, Some(10_201.0)).is_some());
    assert!(supply::settling_refusal(10_000.0, Some(9_799.0)).is_some());
    assert_eq!(
        supply::settling_refusal(11_330.0, Some(12_000.0)),
        Some(
            "the supply is still settling, its second's mean 11330 mV against 12000 mV now: arm \
             again in a second"
                .to_string()
        )
    );
    assert!(supply::settling_refusal(7_500.0, Some(12_000.0)).is_some());
    assert_eq!(
        supply::settling_refusal(9_000.0, None),
        Some("no INA226 reading now: the supply is unknown".to_string())
    );
}

/// **An arming takes any voltage from 4 V to 21 V**, both edges in, near a setting or not: under
/// 4 V there is no supply, above 21 V the stand does not go.
#[test]
fn an_arming_is_refused_only_without_a_supply_or_above_the_stands_most() {
    assert_eq!(
        supply::arming_refusal(0.0),
        Some("0 mV: no supply".to_string())
    );
    assert_eq!(
        supply::arming_refusal(3_999.0),
        Some("3999 mV: no supply".to_string())
    );
    assert_eq!(supply::arming_refusal(4_000.0), None);
    assert_eq!(supply::arming_refusal(21_000.0), None);
    assert_eq!(
        supply::arming_refusal(21_001.0),
        Some("21001 mV is above the stand's 21000 mV".to_string())
    );
    // 10.5 V, between the 9 V and the 12 V settings: near none, and armed all the same.
    assert_eq!(supply::matching_setting(10_500.0), None);
    assert_eq!(supply::arming_refusal(10_500.0), None);
}

/// **The upper stop**: the voltage at rest plus 5 % of it, at least 500 mV, rounded up to 100 mV;
/// a whole number of 100 mV stays as it is.
#[test]
fn the_upper_stop_is_five_percent_above_the_voltage_at_rest_at_least_half_a_volt() {
    let cases: [(f32, u32); 8] = [
        // 5 % is 250 mV: the 500 mV least.
        (5_000.0, 5_500),
        // 450 mV: the least again.
        (9_000.0, 9_500),
        // 5 % is exactly 500 mV.
        (10_000.0, 10_500),
        (12_000.0, 12_600),
        // 12,631.5 mV, rounded up.
        (12_030.0, 12_700),
        // 15,750 mV, rounded up.
        (15_000.0, 15_800),
        (20_000.0, 21_000),
        (21_000.0, 22_100),
    ];
    for (rest_mv, expected_mv) in cases {
        assert_eq!(supply::high_limit_mv(rest_mv), expected_mv, "{rest_mv} mV");
    }
}

/// **The lower stop falls with the current**: armed at 15.00 V, 14.50 V at no current, 13.96 V
/// at 1 A, 12.88 V at 3 A; at 9.00 V and 3 A, 6.88 V, where the old 9 V floor was 7.0 V. A
/// negative current counts as none.
#[test]
fn the_floor_falls_by_twice_the_leads_drop_at_the_current() {
    let cases: [(f32, f32, f32); 6] = [
        (15_000.0, 0.0, 14_500.0),
        (15_000.0, 1_000.0, 13_960.0),
        (15_000.0, 3_000.0, 12_880.0),
        (9_000.0, 3_000.0, 6_880.0),
        (15_000.0, -200.0, 14_500.0),
        (10_500.0, 2_000.0, 8_920.0),
    ];
    for (rest_mv, current_ma, expected_mv) in cases {
        let floor_mv = supply::floor_mv(rest_mv, current_ma);
        assert!(
            close(floor_mv, expected_mv),
            "{rest_mv} mV at {current_ma} mA: {floor_mv}, not {expected_mv}"
        );
    }
}

/// **15 V turned to 12 V stops the motor at once, at any load**: a 12 V charger gives at most
/// 12.6 V, its own setting's +5 %, less its leads' drop, and that is under the 15 V arming's floor
/// at every current up to the charger's 3 A. The 12 V setting's own floor, armed there, is under
/// it at every current too: the motor runs.
#[test]
fn fifteen_volts_turned_to_twelve_is_under_the_floor_at_any_load() {
    let mut current_ma = 0.0;
    while current_ma <= 3_000.0 {
        let twelve_volt_charger_mv = 12_600.0 - current_ma * supply::LEADS_OHM;
        assert!(
            twelve_volt_charger_mv < supply::floor_mv(15_000.0, current_ma),
            "{current_ma} mA"
        );
        // A 12 V charger at its lowest, 5 % low, less its leads' drop: above its own floor.
        let low_twelve_volts_mv = 11_400.0 - current_ma * supply::LEADS_OHM;
        assert!(
            low_twelve_volts_mv > supply::floor_mv(11_400.0, current_ma),
            "{current_ma} mA"
        );
        current_ma += 100.0;
    }
}

/// **`supply_min_mv`, the floor at no current**: the voltage at rest less 500 mV, rounded down to
/// 100 mV, never under 0.
#[test]
fn the_floor_at_no_current_is_half_a_volt_under_rounded_down() {
    let cases: [(f32, u32); 6] = [
        (15_000.0, 14_500),
        (12_030.0, 11_500),
        (9_000.0, 8_500),
        (10_520.0, 10_000),
        (4_000.0, 3_500),
        (300.0, 0),
    ];
    for (rest_mv, expected_mv) in cases {
        assert_eq!(supply::low_limit_mv(rest_mv), expected_mv, "{rest_mv} mV");
    }
}

/// **The `above_9v` alarm, from the voltage held at rest**: above 9.9 V, the top of the 9 V
/// setting's band -- 10.5 V, near no setting, included; nothing held, no alarm.
#[test]
fn the_alarm_stands_above_nine_point_nine_volts_at_rest() {
    assert!(!supply::above_9v(None));
    assert!(!supply::above_9v(Some(9_000.0)));
    assert!(!supply::above_9v(Some(9_900.0)));
    assert!(supply::above_9v(Some(9_901.0)));
    assert!(supply::above_9v(Some(10_500.0)));
    assert!(supply::above_9v(Some(15_000.0)));
}

/// **A voltage's label**: the setting it is within 10 % of, or near none.
#[test]
fn a_voltage_is_labelled_by_the_setting_it_is_near() {
    assert_eq!(supply::setting_words(9_012.4), "the 9 V setting");
    assert_eq!(supply::setting_words(12_030.0), "the 12 V setting");
    assert_eq!(supply::setting_words(10_520.0), "near no setting");
    assert_eq!(
        supply::rest_moved_words(12_030.0, 9_012.4),
        "the supply at rest moved from 12030 mV to 9012 mV, the 9 V setting"
    );
    assert_eq!(
        supply::rest_moved_words(12_030.0, 10_520.0),
        "the supply at rest moved from 12030 mV to 10520 mV, near no setting"
    );
}

// --- moved, and steady ---------------------------------------------------------------------------

/// **Moved is more than 10 % of the experiment's voltage either way**; exactly 10 % is not.
/// Every switch between two adjacent settings is a move, both ways, and a charger's drift of 1 %
/// never is.
#[test]
fn moved_is_more_than_ten_percent_from_the_kept_voltage() {
    let cases: [(f32, f32, bool); 8] = [
        (12_000.0, 12_000.0, false),
        (12_000.0, 13_200.0, false),
        (12_000.0, 13_201.0, true),
        (12_000.0, 10_800.0, false),
        (12_000.0, 10_799.0, true),
        (9_000.0, 9_900.0, false),
        (9_000.0, 9_901.0, true),
        (10_500.0, 12_000.0, true),
    ];
    for (kept_mv, now_mv, expected) in cases {
        assert_eq!(
            supply::moved(kept_mv, now_mv),
            expected,
            "{kept_mv} mV to {now_mv} mV"
        );
    }
    // `windows(2)` hands each pair of neighbours in turn: 5 and 9, 9 and 12, and so on.
    for pair in supply::SETTINGS_V.windows(2) {
        let lower_mv = pair[0] as f32 * 1000.0;
        let upper_mv = pair[1] as f32 * 1000.0;
        assert!(supply::moved(lower_mv, upper_mv), "{pair:?}");
        assert!(supply::moved(upper_mv, lower_mv), "{pair:?}");
    }
    for setting in supply::SETTINGS_V {
        let setting_mv = setting as f32 * 1000.0;
        assert!(!supply::moved(setting_mv, setting_mv * 1.01), "{setting} V");
        assert!(!supply::moved(setting_mv, setting_mv * 0.99), "{setting} V");
    }
}

/// **Steady is within 2 %, both edges in**: a voltage against another, and a second's lowest
/// reading against its mean.
#[test]
fn steady_is_within_two_percent() {
    assert!(supply::within_steady(10_000.0, 10_200.0));
    assert!(supply::within_steady(10_000.0, 9_800.0));
    assert!(!supply::within_steady(10_000.0, 10_201.0));
    assert!(!supply::within_steady(10_000.0, 9_799.0));
    let second = |mean_mv: f32, lowest_mv: f32| Second { mean_mv, lowest_mv };
    assert!(Second::steady(9_000.0).is_steady());
    assert!(second(10_000.0, 9_800.0).is_steady());
    assert!(!second(10_000.0, 9_799.0).is_steady());
    // A step from 9 V to 12 V still in the second: its lowest is the 9 V readings'.
    assert!(!second(10_500.0, 9_000.0).is_steady());
}

// --- an experiment's guard on its voltage --------------------------------------------------------

/// **An experiment's guard fed pass by pass**: the guard, the supply's mean, the time.
struct Guarded {
    guard: VoltageGuard,
    mean: MeanOfSecond,
    now_us: i64,
}

impl Guarded {
    /// The guard of an experiment whose voltage is `voltage_mv`, at 0.
    fn new(voltage_mv: Option<f32>) -> Guarded {
        Guarded {
            guard: VoltageGuard::new(voltage_mv),
            mean: MeanOfSecond::new(),
            now_us: 0,
        }
    }

    /// **The supply at `millivolts` for `seconds`**, the motor driven or not: a pass every 10 ms.
    /// Answers the guard's first answer in that time, and when it came.
    fn supply(&mut self, millivolts: f32, seconds: f64, driven: bool) -> Option<(i64, Moved)> {
        let passes = (seconds * 1e6 / PASS_US as f64).round() as i64;
        let mut first = None;
        for _ in 0..passes {
            self.now_us += PASS_US;
            let second = self.mean.read(self.now_us, millivolts);
            let answer = self.guard.observe(self.now_us, second, driven);
            if let (None, Some(moved)) = (first, answer) {
                first = Some((self.now_us, moved));
            }
        }
        first
    }

    /// **The same second at every pass for `seconds`**, the motor at rest: a second a test makes
    /// by hand, steady or not, or none at all -- the INA226 silent.
    fn feed(&mut self, second: Option<Second>, seconds: f64) -> Option<(i64, Moved)> {
        let passes = (seconds * 1e6 / PASS_US as f64).round() as i64;
        let mut first = None;
        for _ in 0..passes {
            self.now_us += PASS_US;
            let answer = self.guard.observe(self.now_us, second, false);
            if let (None, Some(moved)) = (first, answer) {
                first = Some((self.now_us, moved));
            }
        }
        first
    }

    /// The INA226 silent for `seconds`, the motor at rest: no reading, and the board's mean ages
    /// out of it.
    fn silent(&mut self, seconds: f64) -> Option<(i64, Moved)> {
        self.mean = MeanOfSecond::new();
        self.feed(None, seconds)
    }
}

/// **The experiment's own voltage ends nothing**: at rest, under load, sagging under it by far
/// more than 10 %, at rest again, and drifting at rest within 10 % of it.
#[test]
fn the_experiments_own_voltage_ends_nothing() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 60.0, false), None);
    assert_eq!(run.supply(11_200.0, 20.0, true), None);
    assert_eq!(run.supply(10_300.0, 20.0, true), None);
    assert_eq!(run.supply(12_050.0, 20.0, false), None);
    // 9 % low at rest, a charger far off its own voltage: still the experiment's.
    assert_eq!(run.supply(10_970.0, 20.0, false), None);
    assert_eq!(run.supply(12_050.0, 20.0, false), None);
    assert_eq!(run.guard.voltage_mv(), Some(12_050.0));
}

/// **A switch turned down at rest is answered two seconds after it**: the second's lowest is the
/// new voltage at once, so the second is steady only once the old readings are under 2 % of its
/// mean -- 0.95 s on, 6 of its 101 readings -- and the new voltage then holds its second. The
/// answer's voltage is the latest steady second's mean, the new voltage alone.
#[test]
fn a_switch_turned_down_at_rest_answers_two_seconds_after() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 5.0, false), None);
    let switched_us = run.now_us;
    let (seen_us, moved) = run.supply(9_010.0, 5.0, false).expect("the switches moved");
    let after_us = seen_us - switched_us;
    assert_eq!(after_us, 1_950_000);
    assert_eq!(moved.voltage_mv, 12_050.0);
    assert!(close(moved.supply_mv, 9_010.0), "{}", moved.supply_mv);
    assert_eq!(
        moved.words(),
        "it moved from 12050 mV to 9010 mV at rest, the 9 V setting"
    );
}

/// **A switch turned up at rest likewise**: the old, lower readings are the second's lowest until
/// the last of them has left it, a second after the switch -- the few passes just after it, the
/// mean then within 2 % of the old voltage, hold nothing -- then the new voltage's second.
#[test]
fn a_switch_turned_up_at_rest_answers_two_seconds_after() {
    let mut run = Guarded::new(Some(9_010.0));
    assert_eq!(run.supply(9_010.0, 5.0, false), None);
    let switched_us = run.now_us;
    let (seen_us, moved) = run
        .supply(12_050.0, 5.0, false)
        .expect("the switches moved");
    assert_eq!(seen_us - switched_us, 2 * SECOND_US + PASS_US);
    assert_eq!(moved.voltage_mv, 9_010.0);
    assert!(close(moved.supply_mv, 12_050.0), "{}", moved.supply_mv);
}

/// **Within 10 % nothing, beyond it an answer**, at the band's edges: 12,000 mV to 13,200 mV is
/// the experiment's voltage still, 13,300 mV is a move.
#[test]
fn within_ten_percent_is_the_experiments_voltage_still() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.supply(13_200.0, 10.0, false), None);
    assert_eq!(run.supply(10_800.0, 10.0, false), None);
    assert!(run.supply(13_300.0, 5.0, false).is_some());
}

/// **A voltage near no setting is a voltage like any other**: an experiment at 10.5 V, between
/// the 9 V and the 12 V settings, runs at it; moved to 12 V, it is answered, the words naming the
/// setting it moved to.
#[test]
fn an_experiment_near_no_setting_runs_and_a_move_ends_it() {
    let mut run = Guarded::new(Some(10_500.0));
    assert_eq!(run.supply(10_500.0, 30.0, false), None);
    assert_eq!(run.supply(9_800.0, 10.0, true), None);
    assert_eq!(run.supply(10_480.0, 30.0, false), None);
    let (_, moved) = run.supply(12_000.0, 5.0, false).expect("moved to 12 V");
    assert_eq!(
        moved.words(),
        "it moved from 10500 mV to 12000 mV at rest, the 12 V setting"
    );
}

/// **Nothing is judged while the motor is driven, nor for two seconds after**: a sag far more
/// than 10 % under the experiment's voltage ends nothing, and neither does the second's mean still
/// holding it at rest for 1.5 s, as a mean holds the readings of its second.
#[test]
fn a_sag_while_driven_is_never_judged() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(9_500.0, 20.0, true), None);
    assert_eq!(run.supply(9_500.0, 1.5, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
    assert_eq!(run.supply(10_300.0, 20.0, true), None);
    assert_eq!(run.supply(10_300.0, 1.5, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
}

/// **A switch turned while the motor is driven is seen at rest after it**: the arming's limits
/// stop the motor at once (motor.rs), and the guard answers once it has rested two seconds and the
/// new voltage has held a second -- three seconds after the last driven pass.
#[test]
fn a_switch_turned_while_driven_is_seen_three_seconds_into_the_rest() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(11_500.0, 5.0, true), None);
    assert_eq!(run.supply(9_010.0, 0.2, true), None);
    let rested_us = run.now_us;
    let (seen_us, moved) = run.supply(9_010.0, 5.0, false).expect("seen at rest");
    assert!(close(moved.supply_mv, 9_010.0), "{}", moved.supply_mv);
    let after_us = seen_us - rested_us;
    assert!(
        (3 * SECOND_US..=3 * SECOND_US + 2 * PASS_US).contains(&after_us),
        "{after_us}"
    );
}

/// **The supply gone ends nothing, and back at its voltage neither**: the charger out, then in
/// again at 12 V; a dip to 0.3 V too.
#[test]
fn the_supply_gone_and_back_at_its_voltage_answers_nothing() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(0.0, 5.0, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
    assert_eq!(run.supply(300.0, 0.5, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
}

/// **Back at another voltage after the supply was gone, it answers**: the experiment's voltage is
/// what it is compared with, not the one before the gap.
#[test]
fn back_at_another_voltage_after_the_supply_was_gone_answers() {
    let mut run = Guarded::new(Some(12_050.0));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(0.0, 2.0, false), None);
    let (_, moved) = run.supply(15_020.0, 5.0, false).expect("back at 15 V");
    assert!(close(moved.supply_mv, 15_020.0), "{}", moved.supply_mv);
}

/// **A drive starts the hold again**: a moved voltage 0.5 s into its hold when the motor is driven
/// for 0.2 s (the arming's floor stops it) is answered only once the rest has lasted `REST_US` and
/// the voltage has then held a whole second: three seconds after the last driven pass, never
/// sooner. Without the reset under load the hold begun before the drive would count, and the
/// answer would come a second early.
#[test]
fn a_drive_starts_the_hold_again() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.feed(Some(Second::steady(9_010.0)), 0.5), None);
    assert_eq!(run.supply(9_010.0, 0.2, true), None);
    let last_driven_us = run.now_us;
    let (seen_us, moved) = run
        .feed(Some(Second::steady(9_010.0)), 5.0)
        .expect("seen at rest");
    assert_eq!(moved.supply_mv, 9_010.0);
    assert_eq!(seen_us - last_driven_us, supply::REST_US + supply::HOLD_US);
}

/// **The supply gone answers nothing, and starts the hold again**: a moved voltage 0.9 s into its
/// hold, then a second with a reading under 4 V -- nothing answered, and the voltage held before it
/// forgotten -- and the same voltage answers only once it has held a whole second after it.
#[test]
fn the_supply_gone_answers_nothing_and_starts_the_hold_again() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.9), None);
    let gone = Second {
        mean_mv: 8_100.0,
        lowest_mv: 0.0,
    };
    assert_eq!(run.feed(Some(gone), 0.01), None);
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.99), None);
    assert!(run.feed(Some(Second::steady(9_000.0)), 0.02).is_some());
    // Held now, and answered in every pass it stays so -- until the supply goes again.
    assert!(run.feed(Some(Second::steady(9_000.0)), 0.01).is_some());
    assert_eq!(run.feed(Some(gone), 0.01), None);
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.99), None);
}

/// **An unsteady second starts the hold again**: a voltage 0.9 s into its hold, then one second
/// whose lowest reading is 3 % under its mean -- a step in it -- and the hold begins again with
/// the next steady second, a whole second before it answers.
#[test]
fn an_unsteady_second_starts_the_hold_again() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.9), None);
    let unsteady = Second {
        mean_mv: 9_000.0,
        lowest_mv: 8_730.0,
    };
    assert_eq!(run.feed(Some(unsteady), 0.01), None);
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.99), None);
    let (_, moved) = run
        .feed(Some(Second::steady(9_000.0)), 0.02)
        .expect("held a second after the unsteady one");
    assert_eq!(moved.supply_mv, 9_000.0);
}

/// **A steady second outside the band starts the hold again**: 9,000 mV for 0.9 s, then 9,300 mV,
/// 3.3 % from it -- a voltage of its own, which holds a second later.
#[test]
fn a_second_outside_the_band_starts_the_hold_again() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.feed(Some(Second::steady(9_000.0)), 0.9), None);
    assert_eq!(run.feed(Some(Second::steady(9_300.0)), 0.99), None);
    let (_, moved) = run
        .feed(Some(Second::steady(9_300.0)), 0.02)
        .expect("held a second after it began");
    assert_eq!(moved.supply_mv, 9_300.0);
}

/// **The voltage held follows the latest steady second**: moved to 9,010 mV, then drifting to
/// 9,100 mV within 2 % of it, the answer says 9,100.
#[test]
fn the_voltage_held_is_the_latest_steady_seconds_mean() {
    let mut run = Guarded::new(Some(12_000.0));
    assert!(run.feed(Some(Second::steady(9_010.0)), 1.1).is_some());
    let (_, moved) = run
        .feed(Some(Second::steady(9_100.0)), 0.01)
        .expect("still moved");
    assert_eq!(moved.supply_mv, 9_100.0);
}

/// **With no voltage at Start, the first held at rest is the experiment's**: the supply gone
/// first, which gives none; under load nothing is taken either; then 10.4 V held at rest -- near no
/// setting, the experiment's all the same -- then the switches to 9 V.
#[test]
fn with_no_voltage_at_start_the_first_held_is_the_experiments() {
    let mut run = Guarded::new(None);
    assert_eq!(run.guard.voltage_mv(), None);
    assert_eq!(run.supply(0.0, 2.0, false), None);
    assert_eq!(run.guard.voltage_mv(), None);
    assert_eq!(run.supply(9_010.0, 5.0, true), None);
    assert_eq!(run.guard.voltage_mv(), None);
    assert_eq!(run.supply(10_400.0, 5.0, false), None);
    let adopted_mv = run.guard.voltage_mv().expect("adopted");
    assert!(close(adopted_mv, 10_400.0), "{adopted_mv}");
    let (_, moved) = run.supply(9_010.0, 5.0, false).expect("then moved");
    assert!(close(moved.voltage_mv, 10_400.0), "{}", moved.voltage_mv);
    assert!(close(moved.supply_mv, 9_010.0), "{}", moved.supply_mv);
}

/// **A gap in the INA226's readings starts a voltage's hold again**: the new voltage 0.9 s into
/// its hold, a second's silence, then it answers only once it has held a whole second after the
/// gap.
#[test]
fn a_gap_in_the_readings_holds_no_voltage_across_it() {
    let mut run = Guarded::new(Some(12_000.0));
    assert_eq!(run.feed(Some(Second::steady(9_010.0)), 0.9), None);
    assert_eq!(run.silent(1.0), None);
    assert_eq!(run.feed(Some(Second::steady(9_010.0)), 0.99), None);
    assert!(run.feed(Some(Second::steady(9_010.0)), 0.02).is_some());
}

/// **What the supply did, in words**: from the experiment's voltage to the one held at rest, and
/// that one's label.
#[test]
fn the_words_say_what_the_supply_did() {
    let moved = |voltage_mv: f32, supply_mv: f32| Moved {
        voltage_mv,
        supply_mv,
    };
    assert_eq!(
        moved(12_030.0, 9_012.4).words(),
        "it moved from 12030 mV to 9012 mV at rest, the 9 V setting"
    );
    assert_eq!(
        moved(12_030.0, 10_520.0).words(),
        "it moved from 12030 mV to 10520 mV at rest, near no setting"
    );
}

/// The guard's calls keep their signatures.
#[test]
fn the_guard_keeps_its_signatures() {
    let _: fn(Option<f32>) -> VoltageGuard = VoltageGuard::new;
    let _: fn(&VoltageGuard) -> Option<f32> = VoltageGuard::voltage_mv;
    let _: fn(&mut VoltageGuard, i64, Option<Second>, bool) -> Option<Moved> =
        VoltageGuard::observe;
    let _: fn(&Moved) -> String = Moved::words;
    let _ = Moved {
        voltage_mv: 12_030f32,
        supply_mv: 9_012f32,
    };
}

// --- the second's lowest, the voltage held steadily, and Retry by id -----------------------------

/// **A second with a reading under 4 V is the supply gone**, whatever its mean; at 4 V and above,
/// its mean's level.
#[test]
fn a_second_with_a_reading_under_four_volts_is_the_supply_gone() {
    let second = |mean_mv: f32, lowest_mv: f32| Second { mean_mv, lowest_mv };
    assert_eq!(supply::level_of(second(7_300.0, 0.0)), Level::Absent);
    assert_eq!(supply::level_of(second(9_000.0, 3_999.0)), Level::Absent);
    assert_eq!(
        supply::level_of(second(9_000.0, 4_000.0)),
        Level::Setting(9)
    );
    assert_eq!(supply::level_of(second(7_300.0, 6_000.0)), Level::NearNone);
    assert_eq!(
        supply::level_of(Second::steady(12_050.0)),
        Level::Setting(12)
    );
    assert_eq!(supply::level_of(Second::steady(3_000.0)), Level::Absent);
}

/// **Outages short enough to leave the second's mean above 4 V.** With these 10 ms readings, the
/// mean alone would hold a level a second after about 0.21 to 0.39 s from 9 V, near no setting,
/// and 0.25 to 0.28 s from 15 V, in the 12 V band; 0.15, 0.2 and 0.4 s from 9 V and 0.21 s from
/// 15 V are the edges, where it holds none.
const SHORT_OUTAGES: [(f32, f64); 9] = [
    (9_000.0, 0.15),
    (9_000.0, 0.2),
    (9_000.0, 0.25),
    (9_000.0, 0.3),
    (9_000.0, 0.35),
    (9_000.0, 0.4),
    (15_000.0, 0.21),
    (15_000.0, 0.25),
    (15_000.0, 0.28),
];

/// **A short outage shows no map**: its readings under 4 V make the second it stays in the mean
/// the supply's going, so the mean's dip is never a level, and the supply comes back from nothing.
#[test]
fn a_short_outage_shows_no_map() {
    for (millivolts, outage) in SHORT_OUTAGES {
        let mut stand = Stand::new();
        stand.supply(millivolts, 5.0, false);
        assert!(
            !stand.supply(0.0, outage, false),
            "{millivolts} mV, {outage} s"
        );
        assert!(
            !stand.supply(millivolts, 5.0, false),
            "{millivolts} mV, {outage} s"
        );
        assert_eq!(
            stand.watch.held(),
            Some(supply::level(millivolts)),
            "{millivolts} mV, {outage} s"
        );
    }
}

/// **A short outage answers nothing either**: the experiment's supply went and came back at its
/// voltage.
#[test]
fn a_short_outage_answers_nothing() {
    for (millivolts, outage) in SHORT_OUTAGES {
        let mut run = Guarded::new(Some(millivolts));
        assert_eq!(run.supply(millivolts, 5.0, false), None);
        assert_eq!(
            run.supply(0.0, outage, false),
            None,
            "{millivolts} mV, {outage} s"
        );
        assert_eq!(
            run.supply(millivolts, 5.0, false),
            None,
            "{millivolts} mV, {outage} s"
        );
    }
}

/// **One case of the steady voltage**: motor.rs's voltage held at rest, the second, the newest
/// reading, and the voltage expected. A `type` alias names the tuple once.
type SteadyCase = (Option<f32>, Option<Second>, Option<f32>, Option<f32>);

/// **The voltage held steadily**: the second there and steady, and motor.rs's voltage held at rest
/// and the newest reading each within 2 % of its mean -- near a setting or not; any of them
/// further, or missing, none.
#[test]
fn the_supply_holds_a_voltage_steadily_only_when_all_three_agree() {
    let at = Second::steady;
    let second = |mean_mv: f32, lowest_mv: f32| Some(Second { mean_mv, lowest_mv });
    let cases: [SteadyCase; 14] = [
        (
            Some(12_040.0),
            Some(at(12_050.0)),
            Some(12_060.0),
            Some(12_050.0),
        ),
        // 10.5 V, near no setting: steady all the same.
        (
            Some(10_500.0),
            Some(at(10_510.0)),
            Some(10_490.0),
            Some(10_510.0),
        ),
        // The switch just turned: the newest reading at 9 V, the mean still near 12 V.
        (Some(12_050.0), Some(at(11_900.0)), Some(9_010.0), None),
        // The step in the second: its lowest at 9 V, its mean between.
        (
            Some(12_050.0),
            second(10_400.0, 9_010.0),
            Some(9_010.0),
            None,
        ),
        // The second at 9 V, motor.rs's voltage not yet held again.
        (Some(12_050.0), Some(at(9_010.0)), Some(9_010.0), None),
        // An outage in the second, its mean still at 8.2 V.
        (Some(9_010.0), second(8_200.0, 0.0), Some(9_010.0), None),
        // The edges: 2 % of 10,000 mV is 200 mV, both edges in.
        (
            Some(10_200.0),
            Some(at(10_000.0)),
            Some(9_800.0),
            Some(10_000.0),
        ),
        (Some(10_201.0), Some(at(10_000.0)), Some(10_000.0), None),
        (
            Some(10_000.0),
            second(10_000.0, 9_800.0),
            Some(10_000.0),
            Some(10_000.0),
        ),
        (
            Some(10_000.0),
            second(10_000.0, 9_799.0),
            Some(10_000.0),
            None,
        ),
        (None, Some(at(9_010.0)), Some(9_010.0), None),
        (Some(9_010.0), None, Some(9_010.0), None),
        (Some(9_010.0), Some(at(9_010.0)), None, None),
        (None, None, None, None),
    ];
    for (held_mv, second, newest_mv, expected) in cases {
        assert_eq!(
            supply::steady_voltage(held_mv, second, newest_mv),
            expected,
            "{held_mv:?} {second:?} {newest_mv:?}"
        );
    }
}

/// **The voltage config.json keeps**: `voltage_mv`; for an experiment written before it was kept,
/// `setting_v` × 1000; neither, none.
#[test]
fn the_kept_voltage_falls_back_to_the_setting() {
    assert_eq!(
        supply::kept_voltage_mv(Some(12_030), Some(12)),
        Some(12_030.0)
    );
    assert_eq!(supply::kept_voltage_mv(Some(10_500), None), Some(10_500.0));
    assert_eq!(supply::kept_voltage_mv(None, Some(12)), Some(12_000.0));
    assert_eq!(supply::kept_voltage_mv(None, None), None);
}

/// **Retry by id goes on only within 10 % of the voltage the run kept**: there, or with none kept,
/// nothing to refuse; further, or with the supply holding none steadily, the words say what to do.
#[test]
fn a_run_resumes_only_within_ten_percent_of_its_voltage() {
    assert_eq!(supply::resume_refusal(Some(12_030.0), Some(12_100.0)), None);
    assert_eq!(supply::resume_refusal(Some(12_000.0), Some(13_200.0)), None);
    assert_eq!(supply::resume_refusal(None, Some(9_000.0)), None);
    assert_eq!(supply::resume_refusal(None, None), None);
    assert_eq!(
        supply::resume_refusal(Some(12_030.0), Some(9_012.0)),
        Some(
            "it ran at 12030 mV and the supply is at 9012 mV: set the trigger's switches back, \
             then retry"
                .to_string()
        )
    );
    assert_eq!(
        supply::resume_refusal(Some(12_030.0), None),
        Some(
            "it ran at 12030 mV and the supply holds no voltage steadily: set the trigger's \
             switches back and let the supply settle a few seconds, then retry"
                .to_string()
        )
    );
}

/// **An older experiment resumes as before**: its `setting_v` × 1000 kept, the 10 % band around
/// it is the setting's own band, so Retry by id goes on exactly where the supply matched its
/// setting, at every setting and every edge.
#[test]
fn an_older_experiment_resumes_where_its_setting_matched() {
    let kept = supply::kept_voltage_mv(None, Some(12));
    assert_eq!(supply::resume_refusal(kept, Some(13_150.0)), None);
    assert_eq!(
        supply::resume_refusal(kept, Some(13_201.0)),
        Some(
            "it ran at 12000 mV and the supply is at 13201 mV: set the trigger's switches back, \
             then retry"
                .to_string()
        )
    );
    for setting in supply::SETTINGS_V {
        let setting_mv = setting as f32 * 1000.0;
        let band_mv = setting as f32 * 100.0;
        let kept = supply::kept_voltage_mv(None, Some(setting));
        for now_mv in [
            setting_mv - band_mv - 1.0,
            setting_mv - band_mv,
            setting_mv,
            setting_mv + band_mv,
            setting_mv + band_mv + 1.0,
        ] {
            let resumes = supply::resume_refusal(kept, Some(now_mv)).is_none();
            let matched = supply::matching_setting(now_mv) == Some(setting);
            assert_eq!(resumes, matched, "{setting} V at {now_mv} mV");
        }
    }
}

/// The second's calls, Start's and Retry's keep their signatures.
#[test]
fn the_second_keeps_its_signatures() {
    let _: fn(Second) -> Level = supply::level_of;
    let _: fn(f32) -> Second = Second::steady;
    let _: fn(Second) -> bool = Second::is_steady;
    let _: fn(Option<f32>, Option<Second>, Option<f32>) -> Option<f32> = supply::steady_voltage;
    let _: fn(Option<f32>, Option<f32>) -> Option<String> = supply::resume_refusal;
    let _: fn(Option<u32>, Option<u32>) -> Option<f32> = supply::kept_voltage_mv;
    let _: fn(f32) -> Option<String> = supply::arming_refusal;
    let _: fn(f32) -> u32 = supply::high_limit_mv;
    let _: fn(f32, f32) -> f32 = supply::floor_mv;
    let _: fn(f32) -> u32 = supply::low_limit_mv;
    let _: fn(f32, f32) -> bool = supply::moved;
    let _: fn(f32, f32) -> bool = supply::within_steady;
    let _: fn(Option<f32>) -> bool = supply::above_9v;
    let _: fn(f32) -> String = supply::setting_words;
    let _: fn(f32, f32) -> String = supply::rest_moved_words;
    let _: fn(&mut SwitchWatch, i64, Option<Second>, bool) = SwitchWatch::observe;
    let _ = Second {
        mean_mv: 9_012f32,
        lowest_mv: 8_990f32,
    };
}

// --- the speed cap, the throttle ceiling and the charger's current -------------------------------

/// **The speed cap an arming sets**: the ordered cap rounded up to a whole RPM, never down, never
/// below 0: protocol.md's 7,000 RPM top × 1.03 is 7,210; a top of 7,001 gives 7,211.03, so 7,212.
#[test]
fn the_speed_cap_is_rounded_up() {
    assert_eq!(supply::rounded_speed_cap_rpm(7000.0 * 1.03), 7210);
    assert_eq!(supply::rounded_speed_cap_rpm(7001.0 * 1.03), 7212);
    assert_eq!(supply::rounded_speed_cap_rpm(14_000.0 * 1.03), 14_420);
    assert_eq!(supply::rounded_speed_cap_rpm(7210.0), 7210);
    assert_eq!(supply::rounded_speed_cap_rpm(7210.001), 7211);
    assert_eq!(supply::rounded_speed_cap_rpm(0.0), 0);
    assert_eq!(supply::rounded_speed_cap_rpm(-5.0), 0);
    assert_eq!(supply::rounded_speed_cap_rpm(f32::NAN), 0);
    assert_eq!(supply::rounded_speed_cap_rpm(1e20), u32::MAX);
}

/// **The throttle ceiling**, motor.rs's: protocol.md's example, 1999 × 7,210 × 1.2 ÷ (2,900 ×
/// 8.986) = 663.69, so 664; 1999 without a cap or at no voltage, 0 V included, even where the
/// margin 0 would make 0 ÷ 0; held within 1 and 1999; a volt is a voltage, 1999 × 10 × 1.2 ÷
/// (2,900 × 1) = 8.27, so 8; half a step rounded away from zero, 2.5 to 3.
#[test]
fn the_throttle_ceiling() {
    assert_eq!(supply::throttle_ceiling(7210.0, 1.2, 2900.0, 8.986), 664);
    assert_eq!(supply::throttle_ceiling(0.0, 1.2, 2900.0, 8.986), 1999);
    assert_eq!(supply::throttle_ceiling(7210.0, 1.2, 2900.0, 0.0), 1999);
    assert_eq!(supply::throttle_ceiling(7210.0, 0.0, 2900.0, 0.0), 1999);
    assert_eq!(supply::throttle_ceiling(7210.0, 1.2, 2900.0, -1.0), 1999);
    assert_eq!(supply::throttle_ceiling(10.0, 1.2, 2900.0, 1.0), 8);
    assert_eq!(supply::throttle_ceiling(1.0, 0.001, 2900.0, 20.0), 1);
    assert_eq!(supply::throttle_ceiling(100_000.0, 1.2, 2900.0, 5.0), 1999);
    // 1999 × 5 × 1 ÷ (1999 × 2) = 2.5 exactly, which `round` takes away from zero.
    assert_eq!(supply::throttle_ceiling(5.0, 1.0, 1999.0, 2.0), 3);
    // kv 0 divides by 0: an infinite ceiling, held at 1999; a negative one at 1.
    assert_eq!(supply::throttle_ceiling(7210.0, 1.2, 0.0, 9.0), 1999);
    assert_eq!(supply::throttle_ceiling(7210.0, 1.2, -2900.0, 9.0), 1);
}

/// **Exactly as motor.rs wrote it**, operation for operation in `f32`: over a sweep of caps,
/// margins, kv and voltages, the rule gives what motor.rs's own expression, written out here,
/// gave, to the step.
#[test]
fn the_throttle_ceiling_is_motor_rs_s_to_the_step() {
    let mut compared = 0;
    for cap in [1u32, 999, 3_090, 7_210, 14_420, 23_690] {
        for margin in [0.5f32, 1.0, 1.15, 1.2, 1.5] {
            for kv in [800.0f32, 2_503.6, 2_900.0, 3_100.7] {
                for millivolts in [4_000u32, 5_001, 8_986, 9_000, 12_030, 15_000, 20_950] {
                    let volts = millivolts as f32 / 1000.0;
                    let written = ((1999.0 * cap as f32 * margin / (kv * volts)).round() as u32)
                        .clamp(1, 1999);
                    assert_eq!(
                        supply::throttle_ceiling(cap as f32, margin, kv, volts),
                        written,
                        "{cap} {margin} {kv} {millivolts}"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, 6 * 5 * 4 * 7);
}

/// A config.json's top-level object's member, for the charger's table.
fn table(text: &str) -> Vec<(String, experiment::json::Json)> {
    match experiment::json::parse(text) {
        Ok(experiment::json::Json::Object(members)) => members,
        other => panic!("{other:?}"),
    }
}

/// **The charger's current**, config.rs's rule: the setting's whole entry; else the table's
/// smallest whole entry, a voltage near no setting a charger the label does not describe; none for
/// a table without one. A number that is not whole, or a text, is no entry.
#[test]
fn the_chargers_current_by_setting_else_the_smallest() {
    let label = table(r#"{"5": 3000, "9": 2000, "12": 1500, "15": 3000, "20": 2250}"#);
    assert_eq!(supply::charger_current_ma(&label, Some(9)), Some(2000));
    assert_eq!(supply::charger_current_ma(&label, Some(20)), Some(2250));
    assert_eq!(supply::charger_current_ma(&label, None), Some(1500));
    assert_eq!(supply::charger_current_ma(&label, Some(7)), Some(1500));
    let odd = table(r#"{"5": 3000.0, "9": "2000", "12": -1, "15": null, "20": 2800}"#);
    assert_eq!(supply::charger_current_ma(&odd, Some(9)), Some(2800));
    assert_eq!(supply::charger_current_ma(&odd, Some(20)), Some(2800));
    assert_eq!(
        supply::charger_current_ma(&table(r#"{"9": 2.5e3}"#), Some(9)),
        None
    );
    assert_eq!(supply::charger_current_ma(&[], Some(9)), None);
    // At a voltage at rest, as config.rs asks it: the setting matched within 10 %.
    assert_eq!(
        supply::charger_current_ma(&label, supply::matching_setting(9_012.0)),
        Some(2000)
    );
    assert_eq!(
        supply::charger_current_ma(&label, supply::matching_setting(10_500.0)),
        Some(1500)
    );
}

/// The moved rules keep their signatures, the table's type spelled out whole on purpose, as the
/// signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn the_moved_rules_keep_their_signatures() {
    let _: fn(f32) -> u32 = supply::rounded_speed_cap_rpm;
    let _: fn(f32, f32, f32, f32) -> u32 = supply::throttle_ceiling;
    let _: fn(&[(String, experiment::json::Json)], Option<u32>) -> Option<u32> =
        supply::charger_current_ma;
}
