//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply's settings, the watch on the trigger's switches, and an experiment's guard on its
//! setting** (protocol.md, "The supply"). The PD trigger asks the charger for one of five voltages,
//! chosen by its three switches (doc/usb_pd.png, the trigger's guide); at rest the board matches
//! the supply's voltage to the setting it is within 10 % of.
//!
//! **Both read the supply's last second** ([`Second`]): the INA226's results of the second before,
//! their mean and the lowest of them (the firmware's readings.rs). What the supply holds at rest
//! is a *level*: a setting, or near none, held for a second. **A second with a reading under 4 V
//! is the supply gone, at once**, with no second's hold: so an outage long enough to take a reading
//! under 4 V -- each of the INA226's readings averages tens of milliseconds -- is the supply's
//! going, never the dip it leaves in the mean for the second after it, which could otherwise sit a
//! second between two settings and be taken for a level; a shorter one leaves a dip too small and
//! too brief to hold a level; and a charger put back in quickly comes from nothing. Under load the voltage sags, so nothing is judged while the motor may draw, nor
//! for [`REST_US`] after, until the second holds readings at rest only; each reader says what a
//! load is.
//!
//! **Someone turning the switches while setting up** moves the supply from one level to another,
//! and the screen then shows which switches ask for which voltage, beside the voltage now, until
//! 30 s after the last change ([`SwitchWatch`]). A *change* is one level held, then a different one
//! held, with the supply there all along: neither its coming -- the charger plugged in, the board
//! starting -- nor its going is a change, however quickly the charger goes back in, at whatever
//! setting. Its load is the ESC armed: the map is the setting up's, drawn with the motor disarmed.
//!
//! **An experiment keeps its setting** ([`SettingGuard`]): the one the supply holds steadily at
//! Start ([`steady_setting`]), or, with none then, the first it holds at rest after. The supply held
//! at rest at another level -- another setting, or near none: the switches turned -- ends the
//! experiment at once (crate::sequence), and Retry by id is refused while the supply is off it
//! ([`resume_refusal`]). The guard's load is the throttle above zero, the motor's `run`: armed at
//! zero throttle the ESC draws next to nothing. So, as the board meets a switch turned:
//!
//! - **the ESC unarmed, in a silence, or stopped, the run waiting**: the guard ends the run one to
//!   two seconds after the switch;
//! - **the ESC armed at zero throttle** -- the arming, a zero, a turn's coast, a whole dry run --
//!   turned up, an INA226 reading passes the arming's `supply_max_mv` at once, a `supply_high` stop
//!   of motor.rs's that asks for the inspection, the run waits, and the guard ends it one to two
//!   seconds after the switch; turned down, no limit acts at zero throttle, and the guard alone
//!   ends the run one to two seconds after;
//! - **the motor driven**: the arming's limits stop it at once, `supply_high` or `supply_low` --
//!   but for 15 V turned to 12 V at a light load, which may stay above the 15 V setting's
//!   `supply_min_mv` until the throttle next falls to zero -- and the guard ends the run three
//!   seconds into the rest.
//!
//! In every case never sooner than three seconds after the throttle last fell to zero: the guard
//! judges nothing for [`REST_US`] after its last driven pass, a stop's included, and a level then
//! holds its second.
//!
//! **What both read**, the second's mean, takes a second to cross a step in the supply, which is
//! why a level must hold a second before it counts, and a whole change is seen one to two seconds
//! after the switch moved.

/// The settings a PD trigger can ask for, in volts.
pub const SETTINGS_V: [u32; 5] = [5, 9, 12, 15, 20];

/// **Below this the supply is not there**: no charger, or its voltage dying away after one was
/// unplugged. A PD charger's lowest voltage, 5 V, is never under 4.75 V, and the 5 V setting's
/// match starts at 4.5 V.
pub const PRESENT_MV: f32 = 4_000.0;

/// **How long a level must hold to count**: a second, as the supply's setting must (the
/// firmware's motor.rs), the time the second's mean takes to cross a step. The supply's absence
/// needs none: it counts at once.
pub const HOLD_US: i64 = 1_000_000;

/// **How long after the load last ended a reading is first judged** -- the ESC armed, for the
/// switches' watch; the throttle above zero, for an experiment's guard: the second's mean then
/// holds readings at rest only, with a second to spare for the ESC's capacitors.
pub const REST_US: i64 = 2_000_000;

/// **How long the switches' map stays after the last change**: 30 s.
pub const SHOWN_FOR_US: i64 = 30_000_000;

/// **The setting a voltage is within 10 % of**, if any: room for a charger 5 % low under load.
///
/// A search written as a `for` loop that returns what it finds: no two settings' bands meet, so
/// at most one can match.
pub fn matching_setting(supply_mv: f32) -> Option<u32> {
    for setting in SETTINGS_V {
        // 10 % of the setting, in millivolts: the setting in volts times 100.
        let tolerance_mv = setting as f32 * 100.0;
        if (supply_mv - setting as f32 * 1000.0).abs() <= tolerance_mv {
            return Some(setting);
        }
    }
    None
}

/// **What the supply is at a moment**, as the switches' watch and an experiment's guard sort it.
///
/// `Copy` and `Eq`: a level is a tag and at most one number, compared whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Under [`PRESENT_MV`]: no charger, or its voltage going. It needs no second's hold.
    Absent,
    /// Within 10 % of this setting, in volts.
    Setting(u32),
    /// There, but near no setting: between two, or a charger far from what was asked.
    NearNone,
}

/// The level of a voltage, in millivolts.
pub fn level(supply_mv: f32) -> Level {
    // A guard clause: under the floor nothing else is asked.
    if supply_mv < PRESENT_MV {
        return Level::Absent;
    }
    match matching_setting(supply_mv) {
        Some(setting) => Level::Setting(setting),
        None => Level::NearNone,
    }
}

/// **The supply's last second as the board has it** (the firmware's readings.rs): the INA226's
/// results of the second before, their mean and the lowest of them, in mV.
///
/// `Copy`: two numbers, handed on by value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Second {
    /// The results' mean: the supply's voltage.
    pub mean_mv: f32,
    /// The lowest result: under [`PRESENT_MV`], the supply went in that second.
    pub lowest_mv: f32,
}

impl Second {
    /// **A second steady at `millivolts`**: its mean and its lowest the same.
    pub fn steady(millivolts: f32) -> Second {
        Second {
            mean_mv: millivolts,
            lowest_mv: millivolts,
        }
    }
}

/// **The level of a second**: gone when any of its readings is under [`PRESENT_MV`], so that an
/// outage, however short, never leaves its dip in the mean to be taken for a level; else the level
/// of its mean.
pub fn level_of(second: Second) -> Level {
    // A guard clause: a reading under the floor is the supply's going, whatever the mean.
    if second.lowest_mv < PRESENT_MV {
        return Level::Absent;
    }
    level(second.mean_mv)
}

/// **The setting the supply holds steadily now**, for Start and Retry by id: `Some` when the
/// setting the firmware's motor.rs holds at rest (`held_v`, its match once that has held a second),
/// the second's level and the newest reading's match all agree; `None` while the supply moves
/// between settings -- the second's mean takes a second to cross a step, motor.rs's match a second
/// more, the newest reading none -- or holds none.
pub fn steady_setting(
    held_v: Option<u32>,
    second: Option<Second>,
    newest_mv: Option<f32>,
) -> Option<u32> {
    let second_v = match second {
        Some(second) => match level_of(second) {
            Level::Setting(volts) => Some(volts),
            Level::Absent | Level::NearNone => None,
        },
        None => None,
    };
    let newest_v = match newest_mv {
        Some(millivolts) => matching_setting(millivolts),
        None => None,
    };
    match (held_v, second_v, newest_v) {
        (Some(held), Some(mean), Some(newest)) if held == mean && mean == newest => Some(held),
        _ => None,
    }
}

/// **Why an experiment that ran at `kept_v` may not be resumed now**, for Retry by id: the
/// supply's steady setting now, `now_v` ([`steady_setting`]), is not the one it ran at. Resumed
/// there, a run with sweeps or its silence after left would be ended by its guard a second or two
/// in, that part lost, and one with nothing left would be done at once, its end voltage read at
/// the other setting; refused, it stays interrupted until the switches are set back. `None` when
/// it may go on: at its setting, or with none kept, which the first setting held at rest then
/// gives.
pub fn resume_refusal(kept_v: Option<u32>, now_v: Option<u32>) -> Option<String> {
    let kept_v = match kept_v {
        Some(kept_v) => kept_v,
        None => return None,
    };
    match now_v {
        Some(now_v) if now_v == kept_v => None,
        Some(now_v) => Some(format!(
            "it ran at {kept_v} V and the supply is at {now_v} V: set the trigger's switches to \
             {kept_v} V, then retry"
        )),
        None => Some(format!(
            "it ran at {kept_v} V and the supply holds no setting steadily: set the trigger's \
             switches to {kept_v} V and let the supply settle a few seconds, then retry"
        )),
    }
}

/// **The level the supply holds at rest**, kept for its readers: the switches' watch and an
/// experiment's guard each feed one every pass, with what each takes for a load.
///
/// `Default` builds the state before any reading: nothing held.
#[derive(Clone, Debug, Default)]
struct RestLevel {
    /// The level the supply last held for [`HOLD_US`] at rest, or [`Level::Absent`] from its
    /// first second with a reading under 4 V; `None` before the first.
    held: Option<Level>,
    /// The level the latest seconds show, and since when; `None` while loaded or while the
    /// INA226 is silent, so that a level starts its second afresh.
    candidate: Option<(Level, i64)>,
    /// No reading before this time is judged: the load ended [`REST_US`] before it.
    judged_from_us: i64,
}

impl RestLevel {
    /// **One pass**: the supply's last second (`None` while the INA226 gives none), and whether the
    /// motor may draw from it now, its voltage then sagging.
    fn observe(&mut self, now_us: i64, supply: Option<Second>, loaded: bool) {
        // Loaded: the voltage may sag. Nothing is judged now, nor for REST_US after.
        if loaded {
            self.candidate = None;
            self.judged_from_us = now_us + REST_US;
            return;
        }
        if now_us < self.judged_from_us {
            return;
        }
        // The INA226 silent: no reading, so no level holds across the gap.
        let second = match supply {
            Some(second) => second,
            None => {
                self.candidate = None;
                return;
            }
        };
        let now_level = level_of(second);
        // Gone at once: the supply's going needs no second to count, so a charger put back in
        // quickly, at another setting, still comes from nothing.
        if now_level == Level::Absent {
            self.held = Some(Level::Absent);
            self.candidate = Some((Level::Absent, now_us));
            return;
        }
        match self.candidate {
            Some((candidate, since_us)) if candidate == now_level => {
                if now_us - since_us >= HOLD_US {
                    self.held = Some(now_level);
                }
            }
            // A level of its own: its second starts now.
            _ => self.candidate = Some((now_level, now_us)),
        }
    }

    /// The level held, `None` before the first.
    fn held(&self) -> Option<Level> {
        self.held
    }
}

/// **The watch on the trigger's switches**: fed every pass of the board's main loop, it says
/// whether the switches' map is up ([`showing`](SwitchWatch::showing)).
///
/// `Default` builds the state before any reading: nothing held, nothing seen, no change.
#[derive(Clone, Debug, Default)]
pub struct SwitchWatch {
    /// The level the supply holds at rest, the ESC armed taken for a load.
    rest: RestLevel,
    /// When the last change was held; `None` before any.
    changed_us: Option<i64>,
}

impl SwitchWatch {
    /// The watch before any reading.
    pub fn new() -> SwitchWatch {
        SwitchWatch::default()
    }

    /// **One pass**: the supply's last second (`None` while the INA226 gives none), and whether
    /// the motor is armed -- frames going to the ESC, which may turn it.
    pub fn observe(&mut self, now_us: i64, supply: Option<Second>, armed: bool) {
        let before = self.rest.held();
        self.rest.observe(now_us, supply, armed);
        let after = self.rest.held();
        // A level held in this pass for the first time, the supply there: the absence is never
        // a change, and counts at once.
        let newly_held = match after {
            None | Some(Level::Absent) => false,
            Some(_) => after != before,
        };
        if newly_held && is_change(before) {
            self.changed_us = Some(now_us);
        }
    }

    /// **Whether the switches' map is up**: a change was held less than [`SHOWN_FOR_US`] ago --
    /// at or after it, as a time before the change has no map yet.
    pub fn showing(&self, now_us: i64) -> bool {
        match self.changed_us {
            Some(changed_us) => now_us >= changed_us && now_us - changed_us < SHOWN_FOR_US,
            None => false,
        }
    }

    /// The level the supply last held at rest, `None` before the first: for the tests, and for a
    /// console that would print it.
    pub fn held(&self) -> Option<Level> {
        self.rest.held()
    }
}

/// **Whether a level newly held after `before` is a change of the switches**: the supply there
/// before it too. The new level is never the absence, which `observe` takes at once, and the
/// caller has made sure the two differ.
fn is_change(before: Option<Level>) -> bool {
    match before {
        // The first level since the board started: it came from nothing.
        None => false,
        // From nothing: the charger plugged in.
        Some(Level::Absent) => false,
        // One level there, then another: a setting to a setting, or to or from near none.
        Some(_) => true,
    }
}

/// **The supply off an experiment's setting**, as [`SettingGuard`] saw it: the experiment's
/// setting, the level the supply held at rest instead -- another setting, or near none, never the
/// absence -- and its voltage then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    /// The experiment's setting, in volts.
    pub setting_v: u32,
    /// What the supply held at rest instead.
    pub to: Level,
    /// The second's mean in the pass the guard saw it, in mV.
    pub supply_mv: Option<f32>,
}

impl Moved {
    /// **What the supply did, in words**, for the event that ends the experiment: "its setting
    /// moved from 12 V to 9 V, 9012 mV at rest", or "it left its 12 V setting for 10520 mV at
    /// rest, near no setting".
    pub fn words(&self) -> String {
        let from_v = self.setting_v;
        match (self.to, self.supply_mv) {
            (Level::Setting(volts), Some(millivolts)) => {
                format!(
                    "its setting moved from {from_v} V to {volts} V, {millivolts:.0} mV at rest"
                )
            }
            (Level::Setting(volts), None) => {
                format!("its setting moved from {from_v} V to {volts} V")
            }
            (Level::NearNone, Some(millivolts)) => {
                format!("it left its {from_v} V setting for {millivolts:.0} mV at rest, near no setting")
            }
            (Level::NearNone, None) => {
                format!("it left its {from_v} V setting for near no setting")
            }
            // Never answered by the guard, which waits for the supply to come back: said all the
            // same, in case.
            (Level::Absent, _) => format!("it left its {from_v} V setting: no supply"),
        }
    }
}

/// **An experiment's setting, and the guard that ends the experiment when the supply leaves it**
/// (protocol.md, "The supply"): fed every pass of the experiment, running or waiting, it answers
/// [`Moved`] while the supply holds, at rest, a level other than the experiment's setting.
#[derive(Clone, Debug)]
pub struct SettingGuard {
    /// The experiment's setting, in volts: Start's, or the first the supply held at rest after
    /// a Start that had none; `None` until one is known.
    setting_v: Option<u32>,
    /// The level the supply holds at rest, the throttle above zero taken for a load.
    rest: RestLevel,
}

impl SettingGuard {
    /// **The guard for an experiment whose setting is `setting_v`**: the one config.json keeps,
    /// `None` when the supply held none steadily at Start.
    pub fn new(setting_v: Option<u32>) -> SettingGuard {
        SettingGuard {
            setting_v,
            rest: RestLevel::default(),
        }
    }

    /// The experiment's setting, in volts, once known: config.json's.
    pub fn setting_v(&self) -> Option<u32> {
        self.setting_v
    }

    /// **One pass**: the supply's last second (`None` while the INA226 gives none), and whether
    /// the motor is driven, its throttle above zero. [`Moved`] in every pass the level last held
    /// at rest is not the experiment's setting; the supply gone answers nothing until it is back,
    /// at its setting or not.
    pub fn observe(&mut self, now_us: i64, supply: Option<Second>, driven: bool) -> Option<Moved> {
        self.rest.observe(now_us, supply, driven);
        let held = match self.rest.held() {
            Some(held) => held,
            None => return None,
        };
        let supply_mv = match supply {
            Some(second) => Some(second.mean_mv),
            None => None,
        };
        match (self.setting_v, held) {
            // Gone: the charger out, which is no setting. Judged once it is back.
            (_, Level::Absent) => None,
            // No setting known at Start: the first one held at rest is the experiment's.
            (None, Level::Setting(volts)) => {
                self.setting_v = Some(volts);
                None
            }
            (None, Level::NearNone) => None,
            (Some(setting_v), Level::Setting(volts)) if volts == setting_v => None,
            // Another setting, or near none: the switches turned, or the charger strayed.
            (Some(setting_v), to) => Some(Moved {
                setting_v,
                to,
                supply_mv,
            }),
        }
    }
}
