//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply's settings, the watch on the trigger's switches, and an experiment's guard on its
//! setting** (protocol.md, "The supply"): a voltage within 10 % of 5, 9, 12, 15 or 20 V matches
//! that setting; the switches' map shows from a change between two levels the supply held at rest,
//! a second each, until 30 s after the last; never for the supply's coming or going, nor for its
//! sag while the motor is armed. An experiment's guard answers once the supply holds, at rest,
//! another level than the experiment's setting -- another setting, or near none -- and never for
//! its sag while the motor is driven, nor for its going. A second with a reading under 4 V is the
//! supply gone, so no outage, however short, leaves a level behind. Start takes a setting only
//! when the supply holds it steadily, and Retry by id goes on only at the setting it ran at.
//!
//! The readings are fed as the board's main loop feeds them: every pass, here every 10 ms, the
//! INA226's bus voltage over the second before, its mean and its lowest -- so a step in the supply
//! reaches the watch as a ramp a second long ([`MeanOfSecond`]).

use std::collections::VecDeque;

use experiment::supply::{self, Level, Moved, Second, SettingGuard, SwitchWatch};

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

// --- an experiment's guard on its setting ---------------------------------------------------------

/// **An experiment's guard fed pass by pass**: the guard, the supply's mean, the time.
struct Guarded {
    guard: SettingGuard,
    mean: MeanOfSecond,
    now_us: i64,
}

impl Guarded {
    /// The guard of an experiment whose setting is `setting_v`, at 0.
    fn new(setting_v: Option<u32>) -> Guarded {
        Guarded {
            guard: SettingGuard::new(setting_v),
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

    /// The INA226 silent for `seconds`, the motor at rest: no reading, and the board's mean ages
    /// out of it.
    fn silent(&mut self, seconds: f64) -> Option<(i64, Moved)> {
        let passes = (seconds * 1e6 / PASS_US as f64).round() as i64;
        let mut first = None;
        for _ in 0..passes {
            self.now_us += PASS_US;
            self.mean = MeanOfSecond::new();
            let answer = self.guard.observe(self.now_us, None, false);
            if let (None, Some(moved)) = (first, answer) {
                first = Some((self.now_us, moved));
            }
        }
        first
    }
}

/// **The experiment's own setting ends nothing**: at rest, under load, sagging under it below the
/// setting's band, and at rest again.
#[test]
fn the_experiments_own_setting_ends_nothing() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 60.0, false), None);
    assert_eq!(run.supply(11_200.0, 20.0, true), None);
    assert_eq!(run.supply(10_300.0, 20.0, true), None);
    assert_eq!(run.supply(12_050.0, 20.0, false), None);
    assert_eq!(run.guard.setting_v(), Some(12));
}

/// **Another setting held at rest ends it, one to two seconds after the switch**: the second's
/// mean crosses into the 9 V band 0.71 s after the step, through near none for 0.3 s, which is
/// never held, and holds there a second.
#[test]
fn another_setting_held_at_rest_answers_within_two_seconds() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 5.0, false), None);
    let switched_us = run.now_us;
    let (seen_us, moved) = run.supply(9_010.0, 5.0, false).expect("the switches moved");
    let after_us = seen_us - switched_us;
    assert!(
        after_us > SECOND_US && after_us <= 2 * SECOND_US,
        "{after_us}"
    );
    assert_eq!(moved.setting_v, 12);
    assert_eq!(moved.to, Level::Setting(9));
    // The mean then holds the new setting's readings alone: the step was 1.7 s before.
    let millivolts = moved.supply_mv.expect("a reading");
    assert!((millivolts - 9_010.0).abs() < 1.0, "{millivolts}");
}

/// **Near no setting held at rest ends it too**: between two settings, or a charger far from what
/// was asked, the experiment is no longer at its setting.
#[test]
fn near_no_setting_held_at_rest_answers() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 5.0, false), None);
    let (_, moved) = run.supply(10_400.0, 5.0, false).expect("near none");
    assert_eq!(moved.to, Level::NearNone);
    assert_eq!(moved.setting_v, 12);
}

/// **Nothing is judged while the motor is driven, nor for two seconds after**: a sag that would
/// read as the 9 V setting, or as near none, ends nothing, and neither does the second's mean
/// still holding it at rest for 1.5 s, as a mean holds the readings of its second.
#[test]
fn a_sag_while_driven_is_never_judged() {
    let mut run = Guarded::new(Some(12));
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
/// new level has held a second -- three seconds after the last driven pass.
#[test]
fn a_switch_turned_while_driven_is_seen_three_seconds_into_the_rest() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(11_500.0, 5.0, true), None);
    assert_eq!(run.supply(9_010.0, 0.2, true), None);
    let rested_us = run.now_us;
    let (seen_us, moved) = run.supply(9_010.0, 5.0, false).expect("seen at rest");
    assert_eq!(moved.to, Level::Setting(9));
    let after_us = seen_us - rested_us;
    assert!(
        (3 * SECOND_US..=3 * SECOND_US + 2 * PASS_US).contains(&after_us),
        "{after_us}"
    );
}

/// **The supply gone ends nothing, and back at its setting neither**: the charger out, then in
/// again at 12 V.
#[test]
fn the_supply_gone_and_back_at_its_setting_answers_nothing() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(0.0, 5.0, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
    assert_eq!(run.supply(300.0, 0.5, false), None);
    assert_eq!(run.supply(12_050.0, 10.0, false), None);
}

/// **Back at another setting after the supply was gone, it answers**: the experiment's setting is
/// what it is compared with, not the level before the gap.
#[test]
fn back_at_another_setting_after_the_supply_was_gone_answers() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(0.0, 2.0, false), None);
    let (_, moved) = run.supply(15_020.0, 5.0, false).expect("back at 15 V");
    assert_eq!(moved.to, Level::Setting(15));
}

/// **With no setting at Start, the first held at rest is the experiment's**: near none first,
/// which sets nothing, then 12 V, then the switches to 9 V.
#[test]
fn with_no_setting_at_start_the_first_held_is_the_experiments() {
    let mut run = Guarded::new(None);
    assert_eq!(run.guard.setting_v(), None);
    assert_eq!(run.supply(10_400.0, 5.0, false), None);
    assert_eq!(run.guard.setting_v(), None);
    assert_eq!(run.supply(0.0, 2.0, false), None);
    assert_eq!(run.guard.setting_v(), None);
    // Under load nothing is taken either.
    assert_eq!(run.supply(9_010.0, 5.0, true), None);
    assert_eq!(run.guard.setting_v(), None);
    assert_eq!(run.supply(12_050.0, 5.0, false), None);
    assert_eq!(run.guard.setting_v(), Some(12));
    let (_, moved) = run.supply(9_010.0, 5.0, false).expect("then moved");
    assert_eq!(moved.setting_v, 12);
    assert_eq!(moved.to, Level::Setting(9));
}

/// **A gap in the INA226's readings starts a level's second again**: 0.9 s at the new setting,
/// a second's silence, then the new setting answers only once it has held a whole second after
/// the gap.
#[test]
fn a_gap_in_the_readings_holds_no_level_across_it() {
    let mut run = Guarded::new(Some(12));
    assert_eq!(run.supply(12_050.0, 3.0, false), None);
    assert_eq!(run.supply(9_010.0, 0.9, false), None);
    assert_eq!(run.silent(1.0), None);
    assert_eq!(run.supply(9_010.0, 0.9, false), None);
    assert!(run.supply(9_010.0, 0.2, false).is_some());
}

/// **What the supply did, in words**, with its voltage at rest and without it.
#[test]
fn the_words_say_what_the_supply_did() {
    let moved = |to: Level, supply_mv: Option<f32>| Moved {
        setting_v: 12,
        to,
        supply_mv,
    };
    assert_eq!(
        moved(Level::Setting(9), Some(9_012.4)).words(),
        "its setting moved from 12 V to 9 V, 9012 mV at rest"
    );
    assert_eq!(
        moved(Level::Setting(15), None).words(),
        "its setting moved from 12 V to 15 V"
    );
    assert_eq!(
        moved(Level::NearNone, Some(10_520.0)).words(),
        "it left its 12 V setting for 10520 mV at rest, near no setting"
    );
    assert_eq!(
        moved(Level::NearNone, None).words(),
        "it left its 12 V setting for near no setting"
    );
    assert_eq!(
        moved(Level::Absent, Some(120.0)).words(),
        "it left its 12 V setting: no supply"
    );
}

/// The guard's calls keep their signatures.
#[test]
fn the_guard_keeps_its_signatures() {
    let _: fn(Option<u32>) -> SettingGuard = SettingGuard::new;
    let _: fn(&SettingGuard) -> Option<u32> = SettingGuard::setting_v;
    let _: fn(&mut SettingGuard, i64, Option<Second>, bool) -> Option<Moved> =
        SettingGuard::observe;
    let _: fn(&Moved) -> String = Moved::words;
    let _ = Moved {
        setting_v: 12u32,
        to: Level::NearNone,
        supply_mv: Some(10_520f32),
    };
}

// --- the second's lowest, and the setting held steadily -------------------------------------------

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
/// setting.
#[test]
fn a_short_outage_answers_nothing() {
    for (millivolts, outage) in SHORT_OUTAGES {
        let setting_v = supply::matching_setting(millivolts);
        let mut run = Guarded::new(setting_v);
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

/// **One case of the steady setting**: motor.rs's setting held at rest, the second, the newest
/// reading, and the setting expected. A `type` alias names the tuple once.
type SteadyCase = (Option<u32>, Option<Second>, Option<f32>, Option<u32>);

/// **The setting held steadily**: motor.rs's setting held at rest, the second's level and the
/// newest reading's match all the same; any of them different, or missing, none.
#[test]
fn the_supply_holds_a_setting_steadily_only_when_all_three_agree() {
    let at = Second::steady;
    let cases: [SteadyCase; 9] = [
        (Some(12), Some(at(12_050.0)), Some(12_040.0), Some(12)),
        // The switch just turned: the newest reading at 9 V, the mean still in the 12 V band.
        (Some(12), Some(at(11_900.0)), Some(9_010.0), None),
        // The mean between the two, near no setting.
        (Some(12), Some(at(10_400.0)), Some(9_010.0), None),
        // The mean at 9 V, motor.rs's match not yet moved: it holds a second more.
        (Some(12), Some(at(9_010.0)), Some(9_010.0), None),
        // An outage in the second, its mean still at 9 V.
        (
            Some(9),
            Some(Second {
                mean_mv: 8_200.0,
                lowest_mv: 0.0,
            }),
            Some(9_010.0),
            None,
        ),
        (None, Some(at(9_010.0)), Some(9_010.0), None),
        (Some(9), None, Some(9_010.0), None),
        (Some(9), Some(at(9_010.0)), None, None),
        (None, None, None, None),
    ];
    for (held_v, second, newest_mv, expected) in cases {
        assert_eq!(
            supply::steady_setting(held_v, second, newest_mv),
            expected,
            "{held_v:?} {second:?} {newest_mv:?}"
        );
    }
}

/// **Retry by id goes on only at the setting the run kept**: at it, or with none kept, nothing to
/// refuse; elsewhere, or with the supply holding none steadily, the words say what to do.
#[test]
fn a_run_resumes_only_at_the_setting_it_ran_at() {
    assert_eq!(supply::resume_refusal(Some(12), Some(12)), None);
    assert_eq!(supply::resume_refusal(None, Some(9)), None);
    assert_eq!(supply::resume_refusal(None, None), None);
    assert_eq!(
        supply::resume_refusal(Some(12), Some(9)),
        Some(
            "it ran at 12 V and the supply is at 9 V: set the trigger's switches to 12 V, then retry"
                .to_string()
        )
    );
    assert_eq!(
        supply::resume_refusal(Some(12), None),
        Some(
            "it ran at 12 V and the supply holds no setting steadily: set the trigger's switches to \
             12 V and let the supply settle a few seconds, then retry"
                .to_string()
        )
    );
}

/// The second's calls keep their signatures.
#[test]
fn the_second_keeps_its_signatures() {
    let _: fn(Second) -> Level = supply::level_of;
    let _: fn(f32) -> Second = Second::steady;
    let _: fn(Option<u32>, Option<Second>, Option<f32>) -> Option<u32> = supply::steady_setting;
    let _: fn(Option<u32>, Option<u32>) -> Option<String> = supply::resume_refusal;
    let _: fn(&mut SwitchWatch, i64, Option<Second>, bool) = SwitchWatch::observe;
    let _ = Second {
        mean_mv: 9_012f32,
        lowest_mv: 8_990f32,
    };
}
