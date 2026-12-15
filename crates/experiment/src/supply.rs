//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply's settings, and the watch on the trigger's switches** (protocol.md, "The
//! supply"). The PD trigger asks the charger for one of five voltages, chosen by its three
//! switches (doc/usb_pd.png, the trigger's guide); at rest the board matches the supply's voltage
//! to the setting it is within 10 % of.
//!
//! **Someone turning the switches** moves the supply from one level to another, and the screen
//! then shows which switches ask for which voltage, beside the voltage now, until 30 s after the
//! last change ([`SwitchWatch`]). A *level* is what the supply holds for a second at rest: a
//! setting, or near none. A *change* is one level held, then a different one held, with the supply
//! there all along: **the supply under 4 V is gone at once**, with no second's hold, so neither
//! its coming -- the charger plugged in, the board starting -- nor its going is a change, however
//! quickly the charger goes back in, at whatever setting. Only an outage too short to take the
//! second's mean under 4 V -- about half a second from 9 V -- passes unseen, and no switch is
//! moved in that. Under load the voltage sags, so nothing is judged while the motor is armed, nor
//! for [`REST_US`] after, until the second's mean holds readings at rest only.
//!
//! **What the watch reads** is the supply's voltage as the board has it, the INA226's bus voltage
//! averaged over the second before (the firmware's readings.rs): a step in the supply takes that
//! mean a second to cross, which is why a level must hold a second before it counts, and a whole
//! change is seen one to two seconds after the switch moved.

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

/// **How long after the motor was last armed a reading is first judged**: the second's mean then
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

/// **What the supply is at a moment**, as the watch sorts it.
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

/// **The watch on the trigger's switches**: fed every pass of the board's main loop, it says
/// whether the switches' map is up ([`showing`](SwitchWatch::showing)).
///
/// `Default` builds the state before any reading: nothing held, nothing seen, no change.
#[derive(Clone, Debug, Default)]
pub struct SwitchWatch {
    /// The level the supply last held for [`HOLD_US`] at rest, or [`Level::Absent`] from its
    /// first reading under 4 V; `None` before the first.
    held: Option<Level>,
    /// The level the latest readings show, and since when; `None` once the motor is armed or the
    /// INA226 is silent, so that a level starts its second afresh.
    candidate: Option<(Level, i64)>,
    /// No reading before this time is judged: the motor was armed until [`REST_US`] before it.
    judged_from_us: i64,
    /// When the last change was held; `None` before any.
    changed_us: Option<i64>,
}

impl SwitchWatch {
    /// The watch before any reading.
    pub fn new() -> SwitchWatch {
        SwitchWatch::default()
    }

    /// **One pass**: the supply's voltage now, the second's mean in mV (`None` while the INA226
    /// gives none), and whether the motor is armed -- frames going to the ESC, which may turn it.
    pub fn observe(&mut self, now_us: i64, supply_mv: Option<f32>, armed: bool) {
        // Armed: the voltage may sag under load. Nothing is judged now, nor for REST_US after.
        if armed {
            self.candidate = None;
            self.judged_from_us = now_us + REST_US;
            return;
        }
        if now_us < self.judged_from_us {
            return;
        }
        // The INA226 silent: no reading, so no level holds across the gap.
        let millivolts = match supply_mv {
            Some(millivolts) => millivolts,
            None => {
                self.candidate = None;
                return;
            }
        };
        let now_level = level(millivolts);
        // Gone at once: the supply's going needs no second to count, so a charger put back in
        // quickly, at another setting, still comes from nothing.
        if now_level == Level::Absent {
            self.held = Some(Level::Absent);
            self.candidate = Some((Level::Absent, now_us));
            return;
        }
        match self.candidate {
            Some((candidate, since_us)) if candidate == now_level => {
                let holding = now_us - since_us >= HOLD_US;
                let new_level = self.held != Some(now_level);
                if holding && new_level {
                    if is_change(self.held) {
                        self.changed_us = Some(now_us);
                    }
                    self.held = Some(now_level);
                }
            }
            // A level of its own: its second starts now.
            _ => self.candidate = Some((now_level, now_us)),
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
        self.held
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
