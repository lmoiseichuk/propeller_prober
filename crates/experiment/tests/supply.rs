//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply's settings, and the watch on the trigger's switches** (protocol.md, "The
//! supply"): a voltage within 10 % of 5, 9, 12, 15 or 20 V matches that setting; the switches' map
//! shows from a change between two levels the supply held at rest, a second each, until 30 s after
//! the last; never for the supply's coming or going, nor for its sag while the motor is armed.
//!
//! The readings are fed as the board's main loop feeds them: every pass, here every 10 ms, the
//! INA226's bus voltage averaged over the second before -- so a step in the supply reaches the
//! watch as a ramp a second long ([`MeanOfSecond`]).

use std::collections::VecDeque;

use experiment::supply::{self, Level, SwitchWatch};

/// The main loop's pass, as fed here: 10 ms.
const PASS_US: i64 = 10_000;

/// One second, in microseconds.
const SECOND_US: i64 = 1_000_000;

/// **The supply's voltage as the board has it**: what the INA226 measured, averaged over the
/// second before each pass, as readings.rs's `supply_mv` does. `None` before any reading.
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

    /// The INA226 reads `millivolts` at `now_us`; the mean of the second before is answered.
    fn read(&mut self, now_us: i64, millivolts: f32) -> Option<f32> {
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
        for (_, reading) in &self.readings {
            sum += reading;
        }
        Some(sum / self.readings.len() as f32)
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
            let mean = self.mean.read(self.now_us, millivolts);
            self.watch.observe(self.now_us, mean, armed);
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

/// **The charger out and straight back in is no change either**, however quick: the second's mean
/// under 4 V is the supply gone at once. From 9 V, an outage of 0.6 s takes the mean there; one of
/// 0.8 s, a quick unplug and plug, with the trigger at 12 V after it, shows no map.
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
