//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The supply, from the voltage the INA226 measures** (protocol.md, "The supply"): the stand's
//! range and the limits an arming takes from the voltage at rest, the watch on the PD trigger's
//! switches, and an experiment's guard on its voltage. The PD trigger asks the charger for one of
//! five voltages, chosen by its three switches (doc/usb_pd.png, the trigger's guide) -- but a
//! charger need not offer every one of them, so nothing here assumes the supply is at one: the
//! stand works from the voltage it measures. **The five settings remain the trigger's guide**,
//! which the switches' map shows, and a *label* -- "the 12 V setting" -- where a voltage happens to
//! be within 10 % of one ([`matching_setting`]).
//!
//! **The limits come from the voltage at rest when the ESC is armed**, the second's mean then (the
//! firmware's motor.rs): an arming is refused only without a supply or above [`STAND_MAX_MV`]
//! ([`arming_refusal`]); the upper stop is 5 % above that voltage, at least 0.5 V
//! ([`high_limit_mv`]); the lower stop, while the motor is driven, is that voltage less twice the
//! leads' drop at the INA226's own current and 0.5 V more ([`floor_mv`]). Armed at 15.00 V, the
//! floor is 14.50 V at no current, 13.96 V at 1 A and 12.88 V at 3 A; a 12 V charger gives at most
//! 12.6 V, less its own leads' drop, so 15 V turned to 12 V stops the motor at once at any load.
//!
//! **The watch and the guard read the supply's last second** ([`Second`]): the INA226's results
//! of the second before, their mean and the lowest of them (the firmware's readings.rs). **A second
//! with a reading under 4 V is the supply gone, at once**, with no second's hold: so an outage long
//! enough to take a reading under 4 V -- each of the INA226's readings averages tens of
//! milliseconds -- is the supply's going, never the dip it leaves in the mean for the second after
//! it, which could otherwise sit a second where no voltage was and be taken for one; a shorter one
//! leaves a dip too small and too brief to hold anything; and a charger put back in quickly comes
//! from nothing. Under load the voltage sags, so nothing is judged while the motor may draw, nor
//! for [`REST_US`] after, until the second holds readings at rest only; each reader says what a
//! load is.
//!
//! **Someone turning the switches while setting up** moves the supply from one level -- a setting,
//! or near none -- to another, and the screen then shows which switches ask for which voltage,
//! beside the voltage now, until 30 s after the last change ([`SwitchWatch`]). A *change* is one
//! level held a second, then a different one held, with the supply there all along: neither its
//! coming -- the charger plugged in, the board starting -- nor its going is a change, however
//! quickly the charger goes back in, at whatever setting. Its load is the ESC armed: the map is the
//! setting up's, drawn with the motor disarmed. The map is the trigger's guide, so the watch alone
//! still sorts the supply by setting.
//!
//! **An experiment keeps its voltage** ([`VoltageGuard`]): the one the supply holds steadily at
//! Start ([`steady_voltage`]), or, with none then, the first it holds at rest after. **The supply
//! held at rest more than 10 % from it** ([`moved`]) -- the switches turned: adjacent settings are
//! 20 % or more apart, while a charger drifts at rest by well under 1 % -- ends the experiment at
//! once (crate::sequence), and Retry by id is refused while the supply is so far from it
//! ([`resume_refusal`]). A voltage is *held at rest* once the second is steady -- its lowest
//! reading within 2 % of its mean, [`STEADY_PERCENT`], so that a step still in the second is never
//! taken for a voltage -- and every steady second for [`HOLD_US`] stays within 2 % of the first.
//! The guard's load is the throttle above zero, the motor's `run`: armed at zero throttle the ESC
//! draws next to nothing. So, as the board meets a switch turned:
//!
//! - **the ESC unarmed, in a silence, or stopped, the run waiting**: the guard ends the run about
//!   two seconds after the switch -- a second for the step to leave the second's readings, a
//!   second for the new voltage to hold;
//! - **the ESC armed at zero throttle** -- the arming, a zero, a turn's coast, a whole dry run --
//!   turned up, an INA226 reading passes the arming's `supply_max_mv` at once, a `supply_high` stop
//!   of motor.rs's that asks for the inspection, the run waits, and the guard ends it about two
//!   seconds after the switch; turned down, no stop acts at zero throttle, and the guard alone
//!   ends the run about two seconds after;
//! - **the motor driven**: the arming's limits stop it at once, `supply_high` turned up,
//!   `supply_low` turned down -- the floor is judged at the INA226's own current, so no load is too
//!   light for it -- and the guard ends the run three seconds into the rest.
//!
//! In every case never sooner than three seconds after the throttle last fell to zero: the guard
//! judges nothing for [`REST_US`] after its last driven pass, a stop's included, and a voltage then
//! holds its second.

// config.json's `charger_current_ma` table is read here as the JSON reader keeps it: `json` for
// its `member`, and `Json`, the value, by its own name.
use crate::json::{self, Json};

/// The settings a PD trigger can ask for, in volts: its guide, and a voltage's label.
pub const SETTINGS_V: [u32; 5] = [5, 9, 12, 15, 20];

/// **Below this the supply is not there**: no charger, or its voltage dying away after one was
/// unplugged. A PD charger's lowest voltage, 5 V, is never under 4.75 V, and the 5 V setting's
/// match starts at 4.5 V.
pub const PRESENT_MV: f32 = 4_000.0;

/// **How long a level, or a voltage at rest, must hold to count**: a second, the time the
/// second's mean takes to cross a step -- as motor.rs's voltage at rest must too. The supply's
/// absence needs none: it counts at once.
pub const HOLD_US: i64 = 1_000_000;

/// **How long after the load last ended a reading is first judged** -- the ESC armed, for the
/// switches' watch; the throttle above zero, for an experiment's guard: the second's mean then
/// holds readings at rest only, with a second to spare for the ESC's capacitors.
pub const REST_US: i64 = 2_000_000;

/// **How long the switches' map stays after the last change**: 30 s.
pub const SHOWN_FOR_US: i64 = 30_000_000;

/// **The most the stand arms at**, in mV: the 20 V setting's +5 %. Above it an arming is refused.
pub const STAND_MAX_MV: f32 = 21_000.0;

/// **The leads' resistance between the charger and the INA226**, in Ω: an estimate.
pub const LEADS_OHM: f32 = 0.27;

/// **The lower stop's resistance**, in Ω: twice the leads' estimate, which covers the estimate's
/// error and the charger's own droop under load. A `const` may be worked from another: the
/// compiler does the multiplication once, at build time.
pub const FLOOR_OHM: f32 = 2.0 * LEADS_OHM;

/// **The upper stop's margin above the voltage at rest**: 5 % of it ...
pub const HIGH_PERCENT: f32 = 5.0;

/// ... and never less than 500 mV, which at the lower settings is the larger.
pub const HIGH_LEAST_MV: f32 = 500.0;

/// **The lower stop's margin under the voltage at rest**, before the drop the current makes:
/// 500 mV.
pub const FLOOR_MARGIN_MV: f32 = 500.0;

/// **The step `supply_max_mv` and `supply_min_mv` are rounded to**, outwards: 100 mV.
pub const LIMIT_STEP_MV: f32 = 100.0;

/// **How far from an experiment's voltage the supply has moved**, in percent of that voltage:
/// adjacent PD settings are 20 % or more apart, so every switch turned is a move, and a charger's
/// drift at rest, well under 1 %, never is.
pub const MOVED_PERCENT: f32 = 10.0;

/// **How steady a second must be, and a voltage at rest within it**, in percent: a second's lowest
/// reading within 2 % of its mean, and a voltage held within 2 % of the second that began it.
pub const STEADY_PERCENT: f32 = 2.0;

/// **The voltage at rest above which the `above_9v` alarm stands**, in mV: the top of the 9 V
/// setting's band, 9 V + 10 %.
pub const ABOVE_9V_MV: f32 = 9_900.0;

/// **The setting a voltage is within 10 % of**, if any: room for a charger 5 % low under load. Its
/// label, and the row the switches' map marks; the stand's rules no longer need one.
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

/// **A voltage's label, in words**: "the 9 V setting" when it is within 10 % of one, "near no
/// setting" otherwise -- for the words that end an experiment and motor.rs's `supply` warning.
pub fn setting_words(supply_mv: f32) -> String {
    match matching_setting(supply_mv) {
        Some(volts) => format!("the {volts} V setting"),
        None => "near no setting".to_string(),
    }
}

// --- the stand's range and an arming's limits ----------------------------------------------------

/// **Why the supply's voltage refuses an arming**, if it does: under [`PRESENT_MV`] there is no
/// supply; above [`STAND_MAX_MV`] the stand does not go. Any voltage between arms, whether or not
/// it is near a setting: a charger need not offer every setting, and the limits follow the voltage
/// itself.
pub fn arming_refusal(supply_mv: f32) -> Option<String> {
    // Guard clauses, each answering at once: the first that applies is the refusal.
    if supply_mv < PRESENT_MV {
        return Some(format!("{supply_mv:.0} mV: no supply"));
    }
    if supply_mv > STAND_MAX_MV {
        return Some(format!(
            "{supply_mv:.0} mV is above the stand's {STAND_MAX_MV:.0} mV"
        ));
    }
    None
}

/// **Why an arming must wait for the supply to settle**: the second's mean, `mean_mv`, still holds
/// readings from before -- a load just ended, its sag still in the mean; a charger just plugged in,
/// its rise still in it -- unless the newest INA226 reading is there and within [`STEADY_PERCENT`]
/// of the mean. Limits taken from such a mean would sit below the voltage the supply then holds,
/// and the very next reading would stop the motor as `supply_high`, asking for an inspection
/// nothing called for; or, after a step down, the floor would sit above it and no frame would go.
/// Within 2 % neither can happen: the newest reading is then under `high_limit_mv(mean_mv)`, which
/// is at least 5 % above the mean, and above `mean_mv` less 500 mV, the floor at no current.
/// `None` when the arming may go on.
pub fn settling_refusal(mean_mv: f32, newest_mv: Option<f32>) -> Option<String> {
    match newest_mv {
        Some(newest_mv) if within_steady(mean_mv, newest_mv) => None,
        Some(newest_mv) => Some(format!(
            "the supply is still settling, its second's mean {mean_mv:.0} mV against {newest_mv:.0} mV \
             now: arm again in a second"
        )),
        None => Some("no INA226 reading now: the supply is unknown".to_string()),
    }
}

/// **The upper stop, `supply_max_mv`**, from the voltage at rest when the ESC is armed: that
/// voltage plus 5 % of it, at least 500 mV, rounded up to 100 mV. 9.00 V gives 9.5 V, 15.00 V
/// gives 15.8 V.
pub fn high_limit_mv(rest_mv: f32) -> u32 {
    // `max` on an `f32` is the larger of the two numbers: a method of the number itself, not a
    // chain of steps on an `Option`.
    let margin_mv = (rest_mv * HIGH_PERCENT / 100.0).max(HIGH_LEAST_MV);
    round_up_to_step(rest_mv + margin_mv)
}

/// **The lower stop while the motor is driven**, judged against each INA226 result at that
/// result's own current: the voltage at rest when the ESC was armed, less [`FLOOR_OHM`] × the
/// current and [`FLOOR_MARGIN_MV`]. A negative current -- the shunt's offset at rest -- counts as
/// none, so the floor never rises above the voltage at rest less 500 mV. Unrounded: a limit judged
/// at every result, never shown.
///
/// Milliamperes times ohms are millivolts, so the drop needs no conversion.
pub fn floor_mv(rest_mv: f32, current_ma: f32) -> f32 {
    let current_ma = current_ma.max(0.0);
    rest_mv - current_ma * FLOOR_OHM - FLOOR_MARGIN_MV
}

/// **`supply_min_mv`**, the floor at no current for `get` and the pages: the voltage at rest less
/// 500 mV, rounded down to 100 mV. The floor itself also falls by [`FLOOR_OHM`] × the current
/// ([`floor_mv`]).
pub fn low_limit_mv(rest_mv: f32) -> u32 {
    round_down_to_step(floor_mv(rest_mv, 0.0))
}

/// A voltage rounded up to [`LIMIT_STEP_MV`]. `as u32` turns the float into a whole number, and
/// would turn a negative one into 0.
fn round_up_to_step(millivolts: f32) -> u32 {
    ((millivolts / LIMIT_STEP_MV).ceil() * LIMIT_STEP_MV) as u32
}

/// A voltage rounded down to [`LIMIT_STEP_MV`], never below 0.
fn round_down_to_step(millivolts: f32) -> u32 {
    ((millivolts.max(0.0) / LIMIT_STEP_MV).floor() * LIMIT_STEP_MV) as u32
}

/// **Whether the `above_9v` alarm stands**: the voltage held at rest above [`ABOVE_9V_MV`], 9.9 V.
/// No voltage held -- before the first, or the supply gone -- is no alarm.
pub fn above_9v(rest_mv: Option<f32>) -> bool {
    match rest_mv {
        Some(rest_mv) => rest_mv > ABOVE_9V_MV,
        None => false,
    }
}

// --- the supply's levels, for the switches' watch ------------------------------------------------

/// **What the supply is at a moment**, as the switches' watch sorts it.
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

    /// **Whether the second is steady**: its lowest reading within [`STEADY_PERCENT`] of its mean.
    /// A step in the supply leaves readings of both voltages in the second, the lowest far from
    /// the mean, until the step has left it. `self` by value: a `Second` is `Copy`.
    pub fn is_steady(self) -> bool {
        within_steady(self.mean_mv, self.lowest_mv)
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

// --- the voltage at rest, for an experiment ------------------------------------------------------

/// **Whether `millivolts` is within [`STEADY_PERCENT`] of `reference_mv`**, both edges in: the
/// one measure of steadiness, for a second's lowest reading against its mean, a voltage against
/// the one that began its hold, and Start's readings against each other.
pub fn within_steady(reference_mv: f32, millivolts: f32) -> bool {
    (millivolts - reference_mv).abs() <= reference_mv * STEADY_PERCENT / 100.0
}

/// **Whether the supply has moved from an experiment's voltage**: `now_mv` more than
/// [`MOVED_PERCENT`] of `kept_mv` from it, either way; exactly 10 % is not a move.
pub fn moved(kept_mv: f32, now_mv: f32) -> bool {
    (now_mv - kept_mv).abs() > kept_mv * MOVED_PERCENT / 100.0
}

/// **The voltage the supply holds steadily now**, for Start and Retry by id: the second's mean,
/// `Some`, when the second is there and steady -- no reading under 4 V, the lowest within 2 % of
/// the mean -- and the voltage motor.rs holds at rest (`held_mv`) and the newest reading are each
/// within 2 % of that mean; `None` while the supply moves -- a switch just turned, its step still
/// in the second, motor.rs's voltage not yet held again, the newest reading already elsewhere --
/// or while any of the three is missing. The guard then takes the first voltage held at rest.
pub fn steady_voltage(
    held_mv: Option<f32>,
    second: Option<Second>,
    newest_mv: Option<f32>,
) -> Option<f32> {
    let second = match second {
        Some(second) => second,
        None => return None,
    };
    // Guard clauses: the supply gone in the second, or a step in it, is no steady voltage.
    if second.lowest_mv < PRESENT_MV {
        return None;
    }
    if !second.is_steady() {
        return None;
    }
    let mean_mv = second.mean_mv;
    // A `match` on the pair, with a guard after `if`: the arm is taken only when both are there
    // and both within 2 % of the mean.
    match (held_mv, newest_mv) {
        (Some(held_mv), Some(newest_mv))
            if within_steady(mean_mv, held_mv) && within_steady(mean_mv, newest_mv) =>
        {
            Some(mean_mv)
        }
        _ => None,
    }
}

/// **The voltage an experiment's config.json keeps**, in mV: `supply.voltage_mv`; or, for an
/// experiment written before it was kept, its `supply.setting_v` × 1000 -- the setting's own
/// voltage, whose 10 % [`moved`] draws exactly as [`matching_setting`] drew the setting's band,
/// so that an older run resumes, and compares as a base, as it did.
pub fn kept_voltage_mv(voltage_mv: Option<u32>, setting_v: Option<u32>) -> Option<f32> {
    match (voltage_mv, setting_v) {
        (Some(voltage_mv), _) => Some(voltage_mv as f32),
        (None, Some(setting_v)) => Some(setting_v as f32 * 1000.0),
        (None, None) => None,
    }
}

/// **Why an experiment that ran at `kept_mv` may not be resumed now**, for Retry by id: the
/// supply's steady voltage now, `now_mv` ([`steady_voltage`]), has [`moved`] from it, or there is
/// none. Resumed there, a run with sweeps or its silence after left would be ended by its guard a
/// couple of seconds in, that part lost, and one with nothing left would be done at once, its end
/// voltage read elsewhere; refused, it stays interrupted until the switches are set back. `None`
/// when it may go on: within 10 % of its voltage, or with none kept, which the first voltage held
/// at rest then gives.
pub fn resume_refusal(kept_mv: Option<f32>, now_mv: Option<f32>) -> Option<String> {
    let kept_mv = match kept_mv {
        Some(kept_mv) => kept_mv,
        None => return None,
    };
    match now_mv {
        None => Some(format!(
            "it ran at {kept_mv:.0} mV and the supply holds no voltage steadily: set the trigger's \
             switches back and let the supply settle a few seconds, then retry"
        )),
        Some(now_mv) if moved(kept_mv, now_mv) => Some(format!(
            "it ran at {kept_mv:.0} mV and the supply is at {now_mv:.0} mV: set the trigger's \
             switches back, then retry"
        )),
        Some(_) => None,
    }
}

/// **The `supply` warning's words** when motor.rs holds a voltage at rest that has [`moved`] from
/// the one it held before: "the supply at rest moved from 12030 mV to 9012 mV, the 9 V setting",
/// or "..., near no setting".
pub fn rest_moved_words(from_mv: f32, to_mv: f32) -> String {
    format!(
        "the supply at rest moved from {from_mv:.0} mV to {to_mv:.0} mV, {}",
        setting_words(to_mv)
    )
}

// --- an arming's speed cap and throttle ceiling, and the charger's current -----------------------

/// **The throttle's full scale**: DShot's throttle runs from 0 to 1999.
const THROTTLE_FULL_SCALE: u32 = 1999;

/// **The speed cap an arming sets**, `speed_cap_rpm`, from the one the sequence orders -- the
/// experiment's top × 1.03 (sequence.rs, `SPEED_CAP_SHARE`): rounded up to a whole RPM, never down,
/// or the top's own target would be refused as above the cap, and never below 0. motor.rs sets the
/// cap so at each arming, and the host analyzer's head works the throttle ceiling from it.
///
/// `max(0.0)` answers 0 for a negative cap, and for one that is not a number, as `max` takes the
/// number when one of the two is not; `as u32` turns the float into a whole number, saturating, so
/// that a cap past `u32`'s range becomes its largest rather than wrapping round.
pub fn rounded_speed_cap_rpm(speed_cap_rpm: f32) -> u32 {
    speed_cap_rpm.max(0.0).ceil() as u32
}

/// **The throttle ceiling** (protocol.md, "The supply"), motor.rs's at an arming and at each INA226
/// result while armed: 1999 × `speed_cap_rpm` × `throttle_margin` ÷ (kv × the voltage), rounded,
/// held within 1 and 1999 -- the throttle at which the motor, unloaded, would turn at the speed cap
/// times the margin, which leaves room for the drop a load makes. 1999 without a speed cap, when
/// only `throttle` turns the motor, and at no voltage.
///
/// **In `f32`, exactly as motor.rs works it**, operation for operation: the full scale times the
/// cap, times the margin, over kv × V, so the board's own number comes out to the last bit.
/// `round` takes half away from zero, and `as u32` saturates -- a negative ceiling, or one that is
/// not a number, becomes 0, an infinite one `u32`'s largest -- which the clamp then holds.
pub fn throttle_ceiling(speed_cap_rpm: f32, throttle_margin: f32, kv: f32, volts: f32) -> u32 {
    if speed_cap_rpm == 0.0 || volts <= 0.0 {
        return THROTTLE_FULL_SCALE;
    }
    let ceiling = THROTTLE_FULL_SCALE as f32 * speed_cap_rpm * throttle_margin / (kv * volts);
    // At least 1: the speed loop holds the throttle between 1 and the ceiling.
    (ceiling.round() as u32).clamp(1, THROTTLE_FULL_SCALE)
}

/// **The charger's current**, in mA, from config.json's `charger_current_ma` table, whose members
/// are named by the setting in volts, `"9": 3000`, as the charger's label gives them (protocol.md,
/// "The supply"): the entry of `setting_v` when the table holds a whole number for it; else the
/// table's smallest whole number, the safe one for a voltage near no setting, a charger the label
/// does not describe; `None` when it holds none, and the parameter keeps its own, 3,000 mA by
/// default. The firmware's config.rs asks it at the setting the voltage at rest is near
/// ([`matching_setting`]), and the host analyzer's head at the experiment's `supply.setting_v`.
///
/// A whole number is a JSON number whose text `parse::<u32>` reads: `3000`, never `3000.0` or
/// `-1`.
pub fn charger_current_ma(table: &[(String, Json)], setting_v: Option<u32>) -> Option<u32> {
    // `if let` takes the arm it names and passes over everything else: here a setting, then its
    // entry, each only when it is there.
    if let Some(setting_v) = setting_v {
        if let Some(current_ma) = whole_entry(json::member(table, &setting_v.to_string())) {
            return Some(current_ma);
        }
    }
    // A search kept as a running least: each whole entry compared with the least so far.
    let mut smallest: Option<u32> = None;
    for (_setting, value) in table {
        let current_ma = match whole_entry(Some(value)) {
            Some(current_ma) => current_ma,
            None => continue,
        };
        smallest = match smallest {
            Some(least) if least <= current_ma => Some(least),
            _ => Some(current_ma),
        };
    }
    smallest
}

/// **An entry of the table as a whole number of mA**: `None` for anything that is not a JSON
/// number `parse::<u32>` reads.
fn whole_entry(value: Option<&Json>) -> Option<u32> {
    let text = match value {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<u32>() {
        Ok(current_ma) => Some(current_ma),
        Err(_) => None,
    }
}

// --- what the supply holds at rest, for its two readers ------------------------------------------

/// **The level the supply holds at rest**, kept for the switches' watch, fed every pass with what
/// it takes for a load.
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

/// **The voltage the supply holds at rest**, kept for an experiment's guard, fed every pass with
/// the throttle above zero taken for a load.
///
/// `Default` builds the state before any reading: nothing held, no candidate, every pass judged.
#[derive(Clone, Debug, Default)]
struct RestVoltage {
    /// The voltage held at rest, the latest steady second's mean once it has held; `None` before
    /// the first, and again from a second with a reading under 4 V -- the supply gone -- until a
    /// voltage holds once more.
    held_mv: Option<f32>,
    /// The steady second's mean that began the latest candidate, and since when; `None` while
    /// loaded, while the INA226 is silent, from the supply's going and after an unsteady second,
    /// so that a voltage starts its hold afresh.
    candidate: Option<(f32, i64)>,
    /// No reading before this time is judged: the load ended [`REST_US`] before it.
    judged_from_us: i64,
}

impl RestVoltage {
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
        // The INA226 silent: no reading, so no voltage holds across the gap. What was held stays.
        let second = match supply {
            Some(second) => second,
            None => {
                self.candidate = None;
                return;
            }
        };
        // Gone at once: a reading under 4 V in the second, whatever its mean. Nothing is held
        // until a voltage has held again, so a charger put back in comes from nothing.
        if second.lowest_mv < PRESENT_MV {
            self.held_mv = None;
            self.candidate = None;
            return;
        }
        // A step still in the second, or readings spread wider than 2 %: no voltage begins here,
        // and the one that had begun begins again.
        if !second.is_steady() {
            self.candidate = None;
            return;
        }
        match self.candidate {
            // Within 2 % of the second that began it: held once it has stayed so for HOLD_US, and
            // the held voltage follows each later second's mean.
            Some((candidate_mv, since_us)) if within_steady(candidate_mv, second.mean_mv) => {
                if now_us - since_us >= HOLD_US {
                    self.held_mv = Some(second.mean_mv);
                }
            }
            // The first steady second, or one outside the band: a candidate of its own, from now.
            _ => self.candidate = Some((second.mean_mv, now_us)),
        }
    }

    /// The voltage held at rest, `None` before the first and while the supply is gone.
    fn held_mv(&self) -> Option<f32> {
        self.held_mv
    }
}

// --- the switches' watch -------------------------------------------------------------------------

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

// --- an experiment's guard on its voltage --------------------------------------------------------

/// **The supply moved from an experiment's voltage**, as [`VoltageGuard`] saw it: the
/// experiment's voltage, and the voltage the supply held at rest instead, more than 10 % from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    /// The experiment's voltage, in mV.
    pub voltage_mv: f32,
    /// What the supply held at rest instead, in mV: the latest steady second's mean.
    pub supply_mv: f32,
}

impl Moved {
    /// **What the supply did, in words**, for the event that ends the experiment: "it moved from
    /// 12030 mV to 9012 mV at rest, the 9 V setting", or "it moved from 12030 mV to 10520 mV at
    /// rest, near no setting".
    pub fn words(&self) -> String {
        format!(
            "it moved from {:.0} mV to {:.0} mV at rest, {}",
            self.voltage_mv,
            self.supply_mv,
            setting_words(self.supply_mv)
        )
    }
}

/// **An experiment's voltage, and the guard that ends the experiment when the supply moves from
/// it** (protocol.md, "The supply"): fed every pass of the experiment, running or waiting, it
/// answers [`Moved`] while the voltage the supply holds at rest is more than 10 % from the
/// experiment's.
#[derive(Clone, Debug)]
pub struct VoltageGuard {
    /// The experiment's voltage, in mV: Start's, or the first the supply held at rest after a
    /// Start that had none; `None` until one is known.
    voltage_mv: Option<f32>,
    /// The voltage the supply holds at rest, the throttle above zero taken for a load.
    rest: RestVoltage,
}

impl VoltageGuard {
    /// **The guard for an experiment whose voltage is `voltage_mv`**: the one config.json keeps,
    /// `None` when the supply held none steadily at Start.
    pub fn new(voltage_mv: Option<f32>) -> VoltageGuard {
        VoltageGuard {
            voltage_mv,
            rest: RestVoltage::default(),
        }
    }

    /// The experiment's voltage, in mV, once known: config.json's.
    pub fn voltage_mv(&self) -> Option<f32> {
        self.voltage_mv
    }

    /// **One pass**: the supply's last second (`None` while the INA226 gives none), and whether
    /// the motor is driven, its throttle above zero. [`Moved`] in every pass the voltage last held
    /// at rest has [`moved`] from the experiment's; the supply gone answers nothing until a voltage
    /// holds again, near the experiment's or not. With no voltage known, the first held at rest
    /// becomes the experiment's, and answers nothing.
    pub fn observe(&mut self, now_us: i64, supply: Option<Second>, driven: bool) -> Option<Moved> {
        self.rest.observe(now_us, supply, driven);
        let supply_mv = match self.rest.held_mv() {
            Some(held_mv) => held_mv,
            // Nothing held at rest yet, or the supply gone since: nothing to judge.
            None => return None,
        };
        let voltage_mv = match self.voltage_mv {
            Some(voltage_mv) => voltage_mv,
            // No voltage at Start: the first held at rest is the experiment's.
            None => {
                self.voltage_mv = Some(supply_mv);
                return None;
            }
        };
        match moved(voltage_mv, supply_mv) {
            true => Some(Moved {
                voltage_mv,
                supply_mv,
            }),
            false => None,
        }
    }
}
