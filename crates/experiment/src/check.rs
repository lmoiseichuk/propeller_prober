//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **`experiment check`: every finding on a draft**, each rated a refusal, a warning or a note
//! (protocol.md, "Points", the findings table; "Commands"). A refusal disables Start; `experiment
//! start` checks again and answers `refused` while one stands.
//!
//! **Refused:** a top above the propeller's strength limit; in a baseline, a top above 23,000
//! RPM, the highest a planned propeller uses, or above 90 % of `supply_top_rpm`; no clock; no
//! card; less free space than the experiment plus 64 MB; `pole_pairs` or the calibration not set;
//! the motor's lowest steady speed not set, from which the speed loop's spin-up starts the motor;
//! over 60 points in a leg; a field out of range.
//!
//! **Warned:** a top above `supply_top_rpm`; a start below 1.2 times the motor's lowest steady
//! speed; a point whose rotation frequency, or one of its first three blade-passing harmonics, is
//! within 5 % of a mode of the stand; a base whose conditions differ -- the date by over 30 days,
//! the room temperature by over 5 °C when both were measured or typed, the supply's voltage at rest
//! by over 10 %, the firmware, `pole_pairs`, kv, the ESC's settings and its RPM range; a base whose
//! conditions could not be read; a microphone reading only zeros; the SDP810, the vibration sensor
//! or a room sensor not answering; a weighed mass under −0.5 g or over 20 g, over 0.5 g in a
//! baseline or under 0.3 g with a propeller.
//!
//! **A dry run** -- a rehearsal in which the motor never turns, proposed beside protocol.md --
//! **waives three refusals, each then a note**: the calibration, `pole_pairs` and the lowest
//! steady speed, which bring-up has not set before the cell and the motor are in. Every other
//! refusal stands.
//!
//! **Where protocol.md's table is silent, the check says so in its own words**, each a proposal:
//! a propeller without a diameter has no strength limit, and is refused (`no_diameter`); a start
//! above the top is refused (`start_above_top`), each in its range, the two together not; a supply
//! the INA226 does not read is warned (`no_supply`), as the top cannot then be compared with it;
//! and two notes: a down leg with no point (`no_down_points`), and a material named but its
//! numbers not both typed, whose limit is then PLA's (`material_as_pla`).
//!
//! **No zero at the top's turn** (`top_turn_zero=no`), with a down leg to run on into, is warned
//! (`no_turn_zero`): the down leg's thrust then rests on the zero before the up leg, and the zero
//! line on two zeros a whole sweep apart, so a mount that settles or a cell that drifts in the
//! sweep is spread over all of it. In a baseline, whose thrust is the motor's alone, it is a note
//! under the same code.
//!
//! **Each field's range is draft.rs's**: the check shows every field as `item draft` would and
//! hands it back to `draft::set` on a copy, so that a draft read back from a config.json is held
//! to exactly the ranges a typed one is, written once.
//!
//! **The setup page's limits** ([`limits`]) travel in the same reply, after the counts: the
//! supply's unloaded top speed, the propeller's strength limit, the unloaded speed the throttle
//! ceiling allows, and the thrusts at which the range rule and the force stop act (protocol.md,
//! "The pages", `/setup`). They are worked here so that the page holds none of the rules behind
//! them: the speed cap's 1.03, the throttle's margin, the two percentages of the cell's rating.
//!
//! **The base's conditions** (protocol.md, "The base") come from its config.json
//! ([`base_conditions`]), which the firmware reads on the card's thread whenever a `set` names the
//! base. While that read is under way the check notes it (`base_reading`); a read that failed is
//! warned, saying why (`base_unread`), and the rest of the check goes on as without a base. Read,
//! they are compared with today's, a warning for each that differs, and set beside today's in an
//! `item condition` line each ([`condition_lines`]), for the setup page's table.
//!
//! The texts are plain ASCII, as every line is: "C" for °C, "g/cm3" for g/cm³.

use std::fmt::Display;

use crate::draft;
use crate::files;
use crate::json::{self, Json};
use crate::members;
use crate::plan::{self, Plan};
use crate::points::{self, Legs};
use crate::sequence::SPEED_CAP_SHARE;
use crate::strength;
use crate::supply;
use crate::types::{Clock, Kind, Position, Refusal, RunParameters, Setup};

/// The highest top a baseline may climb to: the highest a planned propeller uses.
pub const BASELINE_TOP_RPM: f32 = 23_000.0;

/// A baseline's top is refused above this share of `supply_top_rpm`.
pub const BASELINE_SUPPLY_SHARE: f32 = 0.9;

/// The start is warned below this many times the motor's lowest steady speed.
pub const START_OVER_LOWEST_STEADY: f32 = 1.2;

/// A point's frequencies within this share of a mode of the stand are warned.
pub const MODE_NEARNESS: f32 = 0.05;

/// The blade-passing harmonics compared with the modes: the first three.
pub const BLADE_HARMONICS: u32 = 3;

/// A base older than this, in days, is warned.
pub const BASE_DAYS: i64 = 30;

/// A base whose room was warmer or cooler than today's by more than this, in °C, is warned.
pub const BASE_ROOM_C: f32 = 5.0;

/// The weighed mass's warnings, in g: under the first or over the second in any experiment, over
/// the third in a baseline, under the fourth with a propeller.
pub const MASS_LOWEST_G: f32 = -0.5;
pub const MASS_HIGHEST_G: f32 = 20.0;
pub const BASELINE_MASS_HIGHEST_G: f32 = 0.5;
pub const PROPELLER_MASS_LOWEST_G: f32 = 0.3;

/// Milliseconds in a day, for the base's age.
const MILLISECONDS_PER_DAY: i64 = 86_400_000;

/// **The longest firmware a base's config.json is read with**, in characters: as long as
/// config.json's longest text, `esc.settings`' 160 (members.rs), and far longer than a version.
const FIRMWARE_LONGEST: usize = 160;

/// Seconds in a minute: a speed in RPM over this is turns a second, in Hz.
const SECONDS_PER_MINUTE: f32 = 60.0;

/// **A finding's rating**: the `check` line's `level`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Refusal,
    Warning,
    Note,
}

impl Level {
    /// `refusal`, `warning` or `note`.
    pub fn word(self) -> &'static str {
        match self {
            Level::Refusal => "refusal",
            Level::Warning => "warning",
            Level::Note => "note",
        }
    }
}

/// **One finding**: `check level=<level> code=<code> text=<words>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub level: Level,
    /// One word, for the page to tell findings apart: `strength`, `no_clock`, `card_full` ...
    pub code: &'static str,
    pub text: String,
}

impl Finding {
    /// The `check` line, without its end of line.
    pub fn line(&self) -> String {
        format!(
            "check level={} code={} text={}",
            self.level.word(),
            self.code,
            self.text
        )
    }
}

/// **The conditions an experiment ran in**, today's and the base's, compared field by field: the
/// date as the wall clock's milliseconds, the room's temperature, the supply's voltage at rest, the
/// firmware, `pole_pairs`, kv, the ESC's settings and its RPM range, as config.json words them.
/// `None` where it was not known; an unknown value is never a difference.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conditions {
    pub date_unix_ms: Option<i64>,
    pub room_temperature_c: Option<f32>,
    /// **The supply's voltage at rest**, in mV: today's, the voltage the firmware's motor.rs holds
    /// at rest; the base's, the experiment's voltage its config.json keeps -- `supply.voltage_mv`,
    /// or an older one's `setting_v` × 1000 ([`supply::kept_voltage_mv`]).
    pub supply_rest_mv: Option<f32>,
    pub firmware: Option<String>,
    pub pole_pairs: Option<u32>,
    pub kv: Option<f32>,
    pub esc_settings: Option<String>,
    pub esc_rpm_range: Option<String>,
}

/// **The base's conditions as the board holds them**, for the draft's base: read from its
/// config.json on the card's thread whenever a `set` names it (the firmware's sequencer.rs).
#[derive(Clone, Debug, PartialEq)]
pub enum BaseConditions {
    /// The read is under way: noted (`base_reading`), and Start waits for it.
    Reading,
    /// Read, and compared with today's: a warning for each condition that differs.
    Read(Conditions),
    /// Not read, and why, in words -- no such folder, no config.json, a file that is not an
    /// experiment's, the card's thread too busy to read it in time: warned (`base_unread`), the
    /// rest of the check as without a base.
    Unread(String),
}

/// **What the check needs from the board**, gathered by sequencer.rs.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    /// A `time` line has set the clock.
    pub clock_set: bool,
    /// The card's free space; `None` without a card.
    pub card_free_bytes: Option<u64>,
    /// kv × the supply's voltage: the unloaded top speed; `None` while the INA226 reads nothing.
    pub supply_top_rpm: Option<f32>,
    /// config.json's `motor.lowest_steady_rpm`.
    pub lowest_steady_rpm: Option<f32>,
    /// config.json's `stand.modes_hz`.
    pub modes_hz: Vec<f32>,
    /// The propeller as the cell weighs it.
    pub weighed_mass_g: Option<f32>,
    /// Microphones in use that read only zeros.
    pub silent_microphones: Vec<Position>,
    /// The SDP810 answers.
    pub wake_sensor: bool,
    /// The vibration sensor answers.
    pub vibration_sensor: bool,
    /// The room's sensors not answering: `BMP280`, `SHT45`.
    pub room_sensors_missing: Vec<String>,
    /// Today's conditions; the room's temperature measured, else the draft's typed one is used.
    pub today: Conditions,
    /// The base's, from its config.json: being read, read, or not read and why; `None` without a
    /// base.
    pub base: Option<BaseConditions>,
}

/// **The check's answer**: every finding, the plan when the points make one, and the weighed mass.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub findings: Vec<Finding>,
    pub plan: Option<Plan>,
    pub weighed_mass_g: Option<f32>,
}

impl Checked {
    /// The findings rated a refusal.
    pub fn refusals(&self) -> usize {
        self.count(Level::Refusal)
    }

    /// The findings rated a warning.
    pub fn warnings(&self) -> usize {
        self.count(Level::Warning)
    }

    /// **The `check` lines**, one a finding, refusals first.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        // Refusals, then warnings, then notes, each kept in the order the check found them.
        for level in [Level::Refusal, Level::Warning, Level::Note] {
            for finding in &self.findings {
                if finding.level == level {
                    lines.push(finding.line());
                }
            }
        }
        lines
    }

    /// **The reply's fields** after `ok experiment check`: `refusals=<n> warnings=<n>
    /// up_points=<n> down_points=<n> minutes=<n> card_mb=<n> weighed_mass_g=<x>`, `-` for a value
    /// not known.
    ///
    /// `<n>` is a whole number, as protocol.md writes it, and `<x>` a decimal: the minutes and
    /// the megabytes are rounded to the nearest whole, the weighed mass is given to 0.01 g.
    pub fn reply_fields(&self) -> String {
        let (up_points, down_points, minutes, card_mb) = match &self.plan {
            Some(plan) => (
                plan.up_points.to_string(),
                plan.down_points.to_string(),
                whole(plan.minutes()),
                whole(plan.megabytes()),
            ),
            None => (
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
            ),
        };
        let weighed_mass_g = match self.weighed_mass_g {
            Some(mass) => format!("{mass:.2}"),
            None => "-".to_string(),
        };
        format!(
            "refusals={} warnings={} up_points={up_points} down_points={down_points} \
             minutes={minutes} card_mb={card_mb} weighed_mass_g={weighed_mass_g}",
            self.refusals(),
            self.warnings()
        )
    }

    /// **Why `experiment start` is refused**, if it is: `no_clock`, `no_card`, `card_full`, or
    /// `refused` for any other refusal; `None` when Start may go.
    ///
    /// The three named ones come first, in that order, as each says what to do; the `check` lines
    /// sent before the error list every refusal.
    pub fn start_refusal(&self) -> Option<Refusal> {
        for code in ["no_clock", "no_card", "card_full"] {
            for finding in &self.findings {
                if finding.level == Level::Refusal && finding.code == code {
                    return Some(Refusal {
                        code,
                        text: finding.text.clone(),
                    });
                }
            }
        }
        let refusals = self.refusals();
        for finding in &self.findings {
            if finding.level == Level::Refusal {
                let text = match refusals {
                    1 => finding.text.clone(),
                    _ => format!("{refusals} refusals, the first: {}", finding.text),
                };
                return Some(Refusal {
                    code: "refused",
                    text,
                });
            }
        }
        None
    }

    /// The findings at `level`.
    fn count(&self, level: Level) -> usize {
        let mut count = 0;
        for finding in &self.findings {
            if finding.level == level {
                count += 1;
            }
        }
        count
    }
}

/// **The limits the setup page shows beside the findings**, each `None` where it cannot be known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// kv × the supply's voltage, the unloaded top speed, as [`Board::supply_top_rpm`] has it;
    /// `None` while the INA226 reads nothing.
    pub supply_top_rpm: Option<f32>,
    /// The propeller's strength limit (readme.md, "Printed-propeller strength"); `None` in a
    /// baseline, or for a propeller whose diameter is not set.
    pub strength_limit_rpm: Option<f32>,
    /// **The unloaded speed the throttle ceiling allows**, `speed_cap_rpm` × `throttle_margin`
    /// (protocol.md, "The pages", `/setup`), with the speed cap Start will set: the top × 1.03.
    pub ceiling_rpm: f32,
    /// **The thrust at which the range rule turns an up leg**: the cell's net load, |thrust −
    /// `moving_mass_g`|, passes `range_percent` of `cell_rating_g` (protocol.md, "The range
    /// rule"), so the thrust is that share plus the moving mass. `None` without the calibration,
    /// which gives the moving mass.
    pub range_thrust_g: Option<f64>,
    /// **The thrust at which the force stop stops the motor**: the same net load past
    /// `force_limit_percent` of `cell_rating_g` (protocol.md, "Limits").
    pub force_thrust_g: Option<f64>,
    /// **The same two for a propeller that pushes**, below zero: the cell is then pressed by the
    /// moving parts, the propeller's own weight and the push, so each rule acts at its share less
    /// both weights, negated. The propeller's weight counts on this side, the safe one, as the
    /// weighing gives it; none before it is weighed. `None` without the calibration.
    pub range_push_g: Option<f64>,
    pub force_push_g: Option<f64>,
}

impl Limits {
    /// **The reply's fields** after [`Checked::reply_fields`]: `supply_top_rpm=<n>
    /// strength_limit_rpm=<n> ceiling_rpm=<n> range_thrust_g=<x> force_thrust_g=<x>
    /// range_push_g=<x> force_push_g=<x>`, `-` for a value not known.
    ///
    /// The speeds are whole RPM: `supply_top_rpm` and the ceiling rounded to the nearest, as `get
    /// supply_top_rpm` gives the one, and the strength limit rounded down, the side of it the top
    /// must stay on, as the `strength` refusal words it. The thrusts are given to 0.01 g, as the
    /// weighed mass is in the same reply.
    pub fn reply_fields(&self) -> String {
        let supply_top_rpm = match self.supply_top_rpm {
            Some(rpm) => whole(rpm),
            None => "-".to_string(),
        };
        let strength_limit_rpm = match self.strength_limit_rpm {
            Some(rpm) => format!("{}", rpm.floor() as i64),
            None => "-".to_string(),
        };
        format!(
            "supply_top_rpm={supply_top_rpm} strength_limit_rpm={strength_limit_rpm} \
             ceiling_rpm={} range_thrust_g={} force_thrust_g={} range_push_g={} force_push_g={}",
            whole(self.ceiling_rpm),
            hundredths(self.range_thrust_g),
            hundredths(self.force_thrust_g),
            hundredths(self.range_push_g),
            hundredths(self.force_push_g)
        )
    }
}

/// **The setup page's limits** for `setup`, with the parameters in use and the board as it is.
pub fn limits(setup: &Setup, parameters: &RunParameters, board: &Board) -> Limits {
    // The limit only a propeller has, and only once its diameter is known.
    let strength_limit_rpm = match (setup.kind, setup.propeller.diameter_mm) {
        (Kind::Propeller, Some(diameter_mm)) => Some(strength::speed_limit_rpm(
            diameter_mm,
            draft::material(&setup.propeller),
        )),
        _ => None,
    };
    // The speed cap as Start sets it (sequence.rs, the arming), times the margin the throttle
    // ceiling allows for the load's I × R drop (protocol.md, "The supply").
    let speed_cap_rpm = setup.points.top_rpm * SPEED_CAP_SHARE;
    let ceiling_rpm = speed_cap_rpm * parameters.throttle_margin;
    // The thrusts at which the range rule and the force stop act, with the propeller as the cell
    // weighs it.
    let thrusts = thrust_limits(parameters, board.weighed_mass_g);
    Limits {
        supply_top_rpm: board.supply_top_rpm,
        strength_limit_rpm,
        ceiling_rpm,
        range_thrust_g: thrusts.range_thrust_g,
        force_thrust_g: thrusts.force_thrust_g,
        range_push_g: thrusts.range_push_g,
        force_push_g: thrusts.force_push_g,
    }
}

/// **The thrusts at which the range rule turns an up leg and the force stop stops the motor**,
/// lifting and pushing, each `None` where it cannot be known: [`Limits`]' four, which the setup
/// page shows and the host analyzer's head gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrustLimits {
    pub range_thrust_g: Option<f64>,
    pub force_thrust_g: Option<f64>,
    pub range_push_g: Option<f64>,
    pub force_push_g: Option<f64>,
}

/// **The four thrusts from the firmware's parameters** and the propeller as the cell weighs it
/// (protocol.md, "The range rule", "Limits"). Lifting, the thrust at which the cell's net load
/// passes `range_percent`, or `force_limit_percent`, of `cell_rating_g` is that share plus
/// `moving_mass_g`; pushing, the share less the moving mass and the propeller's weight, negated
/// (turning.rs, `net_load_g`), the weight counted only once it is above 0 -- the safe side. No
/// thrust is known without the calibration, which gives the moving mass: neither rule can then act
/// (turning.rs; motor.rs's force stop).
///
/// The parameters are `f32`s, each widened to `f64` exactly, and the rule is
/// [`thrust_limits_f64`]'s: one formula for both.
pub fn thrust_limits(parameters: &RunParameters, weighed_mass_g: Option<f32>) -> ThrustLimits {
    let moving_mass_g = match parameters.moving_mass_g {
        Some(mass_g) => Some(mass_g as f64),
        None => None,
    };
    let weighed_mass_g = match weighed_mass_g {
        Some(mass_g) => Some(mass_g as f64),
        None => None,
    };
    thrust_limits_f64(
        Some(parameters.range_percent as f64),
        Some(parameters.force_limit_percent as f64),
        Some(parameters.cell_rating_g as f64),
        moving_mass_g,
        weighed_mass_g,
    )
}

/// **The four thrusts from `f64` numbers**, as config.json's text gives each parameter, any of
/// them possibly missing, the form the host analyzer's head follows: a rule without its
/// percentage, the rating or the moving mass has neither of its thrusts. The share of the rating
/// is multiplied before it is divided, as turning.rs works the range rule's load, so that the
/// defaults' 90 % of 100 g is exactly 90 g; the two forms differ only by the `f32` rounding of
/// their inputs.
pub fn thrust_limits_f64(
    range_percent: Option<f64>,
    force_limit_percent: Option<f64>,
    cell_rating_g: Option<f64>,
    moving_mass_g: Option<f64>,
    weighed_mass_g: Option<f64>,
) -> ThrustLimits {
    // The propeller's weight counts when pushing once it is weighed above 0, the safe side.
    let propeller_g = match weighed_mass_g {
        Some(mass_g) if mass_g > 0.0 => mass_g,
        _ => 0.0,
    };
    let (range_thrust_g, range_push_g) =
        thrusts_at(range_percent, cell_rating_g, moving_mass_g, propeller_g);
    let (force_thrust_g, force_push_g) = thrusts_at(
        force_limit_percent,
        cell_rating_g,
        moving_mass_g,
        propeller_g,
    );
    ThrustLimits {
        range_thrust_g,
        force_thrust_g,
        range_push_g,
        force_push_g,
    }
}

/// **One rule's two thrusts**, lifting and pushing, at `percent` of the rating; neither without
/// all three numbers.
fn thrusts_at(
    percent: Option<f64>,
    cell_rating_g: Option<f64>,
    moving_mass_g: Option<f64>,
    propeller_g: f64,
) -> (Option<f64>, Option<f64>) {
    match (percent, cell_rating_g, moving_mass_g) {
        (Some(percent), Some(cell_rating_g), Some(moving_mass_g)) => {
            let share_g = percent * cell_rating_g / 100.0;
            (
                Some(share_g + moving_mass_g),
                Some(-(share_g - moving_mass_g - propeller_g)),
            )
        }
        _ => (None, None),
    }
}

/// A thrust to 0.01 g, or `-`.
fn hundredths(value: Option<f64>) -> String {
    match value {
        Some(value) => format!("{value:.2}"),
        None => "-".to_string(),
    }
}

/// **Check `setup`** with the parameters in use and the board as it is.
pub fn check(setup: &Setup, parameters: &RunParameters, board: &Board) -> Checked {
    let mut findings = Vec::new();

    // Refusals first, close to the table's order; then the warnings, in theirs; the notes as they
    // fall. Each function adds its findings to the list it is lent (`&mut Vec<Finding>`).
    strength_findings(setup, &mut findings);
    baseline_findings(setup, board, &mut findings);

    // **The plan**: its size for the card's refusal, its points and minutes for the reply. It
    // counts its files from the parameters' microphones, those that read only zeros included --
    // the larger figure -- and the vibration sensor's when it answers. A leg of over 60 points
    // makes no plan, and is refused.
    let plan = match plan::plan(setup, parameters, board.vibration_sensor) {
        Ok(plan) => Some(plan),
        Err(too_many) => {
            findings.push(refusal(
                "too_many_points",
                format!(
                    "the {} leg would have over {} points: at least {}",
                    too_many.leg.word(),
                    points::MOST_POINTS_IN_A_LEG,
                    too_many.at_least
                ),
            ));
            None
        }
    };

    board_findings(board, &plan, &mut findings);
    parameter_findings(setup, parameters, &mut findings);
    field_findings(setup, &mut findings);
    supply_findings(setup, board, &mut findings);
    steady_findings(setup, board, &mut findings);
    // The legs, for the modes and the down leg's note. `if let Ok(legs) = ...` runs its block
    // only when the legs were made; when they were not, the plan's refusal above says why.
    if let Ok(legs) = points::legs(&setup.points) {
        mode_findings(setup, &legs, &board.modes_hz, &mut findings);
        down_leg_findings(setup, &legs, &mut findings);
        turn_zero_findings(setup, &legs, &mut findings);
    }
    base_findings(setup, board, &mut findings);
    sensor_findings(board, &mut findings);
    mass_findings(setup.kind, board.weighed_mass_g, &mut findings);
    material_findings(setup, &mut findings);

    Checked {
        findings,
        plan,
        weighed_mass_g: board.weighed_mass_g,
    }
}

/// **A propeller's strength limit** (readme.md, "Printed-propeller strength"): a top above it is
/// refused, and so is a propeller whose diameter is not known, as its limit cannot be worked out.
fn strength_findings(setup: &Setup, findings: &mut Vec<Finding>) {
    if setup.kind != Kind::Propeller {
        return;
    }
    let diameter_mm = match setup.propeller.diameter_mm {
        Some(diameter_mm) => diameter_mm,
        None => {
            findings.push(refusal(
                "no_diameter",
                "the propeller's diameter is not set, so its strength limit is not known"
                    .to_string(),
            ));
            return;
        }
    };
    let material = draft::material(&setup.propeller);
    let limit_rpm = strength::speed_limit_rpm(diameter_mm, material);
    let top_rpm = setup.points.top_rpm;
    if top_rpm > limit_rpm {
        findings.push(refusal(
            "strength",
            format!(
                "the top, {} RPM, is above the strength limit of a {} mm propeller, {} RPM \
                 ({} MPa across its layers, {} g/cm3)",
                whole(top_rpm),
                short(diameter_mm),
                // Shown rounded down, the side of the limit the top must stay on.
                limit_rpm.floor(),
                short(material.layer_strength_mpa),
                short(material.density_g_cm3)
            ),
        ));
    }
}

/// **A baseline's two tops**: no higher than 23,000 RPM, the highest a planned propeller uses,
/// nor than 90 % of `supply_top_rpm`.
fn baseline_findings(setup: &Setup, board: &Board, findings: &mut Vec<Finding>) {
    if setup.kind != Kind::Baseline {
        return;
    }
    let top_rpm = setup.points.top_rpm;
    if top_rpm > BASELINE_TOP_RPM {
        findings.push(refusal(
            "baseline_top",
            format!(
                "a baseline's top, {} RPM, is above {} RPM, the highest a planned propeller uses",
                whole(top_rpm),
                whole(BASELINE_TOP_RPM)
            ),
        ));
    }
    if let Some(supply_top_rpm) = board.supply_top_rpm {
        let highest_rpm = BASELINE_SUPPLY_SHARE * supply_top_rpm;
        if top_rpm > highest_rpm {
            findings.push(refusal(
                "baseline_supply",
                format!(
                    "a baseline's top, {} RPM, is above {} % of supply_top_rpm, {} RPM",
                    whole(top_rpm),
                    whole(BASELINE_SUPPLY_SHARE * 100.0),
                    whole(highest_rpm)
                ),
            ));
        }
    }
}

/// **The clock and the card**: Start needs a clock to date the folder, a card, and room for the
/// experiment and 64 MB more.
fn board_findings(board: &Board, plan: &Option<Plan>, findings: &mut Vec<Finding>) {
    if !board.clock_set {
        findings.push(refusal(
            "no_clock",
            "the clock is not set: a page or the Python tool sends the time when it connects"
                .to_string(),
        ));
    }
    let free_bytes = match board.card_free_bytes {
        Some(free_bytes) => free_bytes,
        None => {
            findings.push(refusal("no_card", "no card is mounted".to_string()));
            return;
        }
    };
    // Without a plan -- a leg of over 60 points, refused already -- the size is not known.
    if let Some(plan) = plan {
        let needed_bytes = plan.needed_bytes();
        if free_bytes < needed_bytes {
            // The free space rounded down and the need rounded up, so that the words never show
            // the two equal when the card is short by less than a megabyte. `div_ceil` divides
            // rounding up, where `/` on integers rounds down.
            let free_megabytes = free_bytes / plan::BYTES_PER_MEGABYTE;
            let needed_megabytes = needed_bytes.div_ceil(plan::BYTES_PER_MEGABYTE);
            findings.push(refusal(
                "card_full",
                format!(
                    "the card has {free_megabytes} MB free, and the experiment needs \
                     {needed_megabytes} MB: its {} MB and {} MB more",
                    whole(plan.megabytes()),
                    plan::MARGIN_BYTES / plan::BYTES_PER_MEGABYTE
                ),
            ));
        }
    }
}

/// **`pole_pairs` and the calibration**: refused unset, as the speed and the thrust rest on them;
/// in a dry run each is a note instead, the speed being simulated and the cell not read for it.
fn parameter_findings(setup: &Setup, parameters: &RunParameters, findings: &mut Vec<Finding>) {
    let level = match setup.dry_run {
        true => Level::Note,
        false => Level::Refusal,
    };
    let waived = match setup.dry_run {
        true => ": waived in a dry run, whose speed is simulated",
        false => "",
    };
    if parameters.pole_pairs.is_none() {
        findings.push(Finding {
            level,
            code: "no_pole_pairs",
            text: format!("pole_pairs is not set{waived}"),
        });
    }
    if !parameters.calibrated() {
        findings.push(Finding {
            level,
            code: "not_calibrated",
            text: format!("the cell is not calibrated{waived}"),
        });
    }
}

/// **A field out of range**: every field shown as `item draft` shows it and handed back to
/// `draft::set` on a copy, so that draft.rs's ranges are the only ones; and a start above the top.
fn field_findings(setup: &Setup, findings: &mut Vec<Finding>) {
    for field in draft::SETTABLE {
        // An action, not a field.
        if field == "copy_points" {
            continue;
        }
        let shown = match draft::value(setup, field) {
            Some(shown) => shown,
            None => continue,
        };
        let mut copy = setup.clone();
        // `shown.as_str()` lends the `String` as the `&str` the pair holds.
        if let Err(refused) = draft::set(&mut copy, &[(field, shown.as_str())]) {
            findings.push(refusal("out_of_range", refused.text));
        }
    }
    let numbers = &setup.points;
    if numbers.start_rpm > numbers.top_rpm {
        findings.push(refusal(
            "start_above_top",
            format!(
                "the start, {} RPM, is above the top, {} RPM",
                whole(numbers.start_rpm),
                whole(numbers.top_rpm)
            ),
        ));
    }
}

/// **The top and the supply**: a propeller's top above `supply_top_rpm`, the unloaded top speed,
/// is warned (a baseline's is refused already, above 90 % of it); a supply not read is warned, as
/// the top cannot then be compared with it.
fn supply_findings(setup: &Setup, board: &Board, findings: &mut Vec<Finding>) {
    let top_rpm = setup.points.top_rpm;
    match board.supply_top_rpm {
        Some(supply_top_rpm) => {
            if setup.kind == Kind::Propeller && top_rpm > supply_top_rpm {
                findings.push(warning(
                    "above_supply",
                    format!(
                        "the top, {} RPM, is above supply_top_rpm, {} RPM, the unloaded top speed",
                        whole(top_rpm),
                        whole(supply_top_rpm)
                    ),
                ));
            }
        }
        None => findings.push(warning(
            "no_supply",
            "the INA226 reads no supply, so the top is not compared with supply_top_rpm"
                .to_string(),
        )),
    }
}

/// **The start and the motor's lowest steady speed**: not set, refused, as the speed loop's
/// spin-up starts the motor from rest toward it and `speed` is refused without it -- a run would
/// arm, zero, and stop at its first point; a note in a dry run, whose speed is simulated, as
/// `pole_pairs` is. Set, a start below 1.2 times it is warned.
fn steady_findings(setup: &Setup, board: &Board, findings: &mut Vec<Finding>) {
    let lowest_steady_rpm = match board.lowest_steady_rpm {
        Some(lowest_steady_rpm) => lowest_steady_rpm,
        None => {
            let (level, waived) = match setup.dry_run {
                true => (
                    Level::Note,
                    ": waived in a dry run, whose speed is simulated",
                ),
                false => (Level::Refusal, ""),
            };
            findings.push(Finding {
                level,
                code: "no_lowest_steady",
                text: format!(
                    "motor.lowest_steady_rpm is not set, and the motor's start from rest needs \
                     it{waived}"
                ),
            });
            return;
        }
    };
    let lowest_start_rpm = START_OVER_LOWEST_STEADY * lowest_steady_rpm;
    let start_rpm = setup.points.start_rpm;
    if start_rpm < lowest_start_rpm {
        findings.push(warning(
            "below_steady",
            format!(
                "the start, {} RPM, is below {} times the motor's lowest steady speed, {} RPM",
                whole(start_rpm),
                short(START_OVER_LOWEST_STEADY),
                whole(lowest_start_rpm)
            ),
        ));
    }
}

/// **A point near a mode of the stand**: its rotation frequency, or one of its first three
/// blade-passing harmonics, within 5 % of a mode. One warning a point, each target once, up leg
/// first; a baseline, or a propeller whose blades are not known, compares the rotation alone.
fn mode_findings(setup: &Setup, legs: &Legs, modes_hz: &[f32], findings: &mut Vec<Finding>) {
    if modes_hz.is_empty() {
        return;
    }
    let blades = match setup.kind {
        Kind::Propeller => setup.propeller.blades,
        Kind::Baseline => None,
    };
    let mut seen: Vec<f32> = Vec::new();
    // `chain` joins two iterators end to end: every up target, then every down target.
    for &target_rpm in legs.up.iter().chain(legs.down.iter()) {
        // offset 0 measures the top twice: one warning for it.
        if seen.contains(&target_rpm) {
            continue;
        }
        seen.push(target_rpm);
        if let Some(text) = near_a_mode(target_rpm, blades, modes_hz) {
            findings.push(warning("near_mode", text));
        }
    }
}

/// The first of a point's frequencies within 5 % of a mode, in words; `None` when none is.
fn near_a_mode(target_rpm: f32, blades: Option<u32>, modes_hz: &[f32]) -> Option<String> {
    let rotation_hz = target_rpm / SECONDS_PER_MINUTE;
    let mut frequencies = vec![("the rotation frequency".to_string(), rotation_hz)];
    if let Some(blades) = blades {
        let blade_passing_hz = blades as f32 * rotation_hz;
        for harmonic in 1..=BLADE_HARMONICS {
            let name = match harmonic {
                1 => "the blade-passing frequency".to_string(),
                2 => "the blade-passing frequency's 2nd harmonic".to_string(),
                3 => "the blade-passing frequency's 3rd harmonic".to_string(),
                _ => format!("the blade-passing frequency's {harmonic}th harmonic"),
            };
            frequencies.push((name, harmonic as f32 * blade_passing_hz));
        }
    }
    // `in frequencies`, not `in &frequencies`: the loop takes the list over, each pair by value.
    for (name, frequency_hz) in frequencies {
        for &mode_hz in modes_hz {
            if (frequency_hz - mode_hz).abs() <= MODE_NEARNESS * mode_hz {
                return Some(format!(
                    "{} RPM: {name}, {frequency_hz:.1} Hz, is within {} % of the stand's mode \
                     at {mode_hz:.1} Hz",
                    whole(target_rpm),
                    whole(MODE_NEARNESS * 100.0)
                ));
            }
        }
    }
    None
}

/// **A down leg with no point**: the top less the down offset below the start, as a start equal
/// to the top makes with the offset left to the step. A note: the sweep then turns and ends.
fn down_leg_findings(setup: &Setup, legs: &Legs, findings: &mut Vec<Finding>) {
    if !legs.down.is_empty() {
        return;
    }
    let numbers = &setup.points;
    let first_rpm = numbers.top_rpm - points::down_offset_rpm(numbers);
    findings.push(note(
        "no_down_points",
        format!(
            "the down leg has no point: the top less the down offset, {} RPM, is below the \
             start, {} RPM",
            whole(first_rpm),
            whole(numbers.start_rpm)
        ),
    ));
}

/// **No zero at the top's turn** (`top_turn_zero=no`): the motor runs from the up leg straight
/// into the down leg, whose thrust then rests on the zero before the up leg. A warning, as the
/// turn's zero is what catches a mount that moved in the up leg -- the first baseline's caught one
/// that had shifted 1.68 g; a note in a baseline, whose thrust is the motor's alone. Nothing with
/// no down leg, where there is no turn to run on from: the leg comes down to the zero after.
fn turn_zero_findings(setup: &Setup, legs: &Legs, findings: &mut Vec<Finding>) {
    // Two guard clauses: a zero at the turn, or no down leg, and there is nothing to say.
    if setup.top_turn_zero || legs.down.is_empty() {
        return;
    }
    let words = "no zero at the top's turn: the motor runs from the up leg straight into the down \
                 leg, so the down leg's thrust rests on the zero before the up leg, and the zero \
                 line on two zeros a whole sweep apart";
    match setup.kind {
        Kind::Propeller => findings.push(warning(
            "no_turn_zero",
            format!(
                "{words}: a mount that settles or a cell that drifts in the sweep is spread over \
                 all of it; top_turn_zero=yes stops for a zero at the turn"
            ),
        )),
        Kind::Baseline => findings.push(note(
            "no_turn_zero",
            format!(
                "{words}, which in a baseline is the motor's alone; the analyzer warns where the \
                 zeros either side are more than 0.1 g apart"
            ),
        )),
    }
}

/// **A base whose conditions differ from today's**: each condition a warning of its own, so that
/// the page marks it; compared only where both are known, by [`differing_conditions`]. While the
/// board still reads them, a note says so; when it could not
/// read them, a warning says why, and nothing is compared.
fn base_findings(setup: &Setup, board: &Board, findings: &mut Vec<Finding>) {
    // The draft names a base and the board holds its read: both, or nothing to say.
    let read = match (&setup.base, &board.base) {
        (Some(_), Some(read)) => read,
        _ => return,
    };
    let base = match read {
        BaseConditions::Read(base) => base,
        BaseConditions::Reading => {
            findings.push(note(
                "base_reading",
                "the base's conditions are still being read from its config.json: check again \
                 in a moment; Start waits for them"
                    .to_string(),
            ));
            return;
        }
        BaseConditions::Unread(why) => {
            findings.push(warning(
                "base_unread",
                format!(
                    "the base's conditions were not read, so none is compared with today's: {why}"
                ),
            ));
            return;
        }
    };
    // Today's conditions as the base's are compared with them: the room measured, else typed.
    // `clone` makes a copy to change; the board's own stay as they were.
    let mut today = board.today.clone();
    today.room_temperature_c = today_room_c(setup, board);
    for code in differing_conditions(&today, base) {
        findings.push(warning(code, base_warning_words(code, &today, base)));
    }
}

/// **The conditions in which an experiment differs from its base** (protocol.md, "The base"), as
/// their warnings' codes, in [`Conditions`]' order: `base_date` over [`BASE_DAYS`] apart,
/// `base_room` over [`BASE_ROOM_C`], `base_supply` the voltage at rest over 10 % from the base's
/// ([`supply::moved`], as an experiment's guard compares them, not for equality: a charger's drift,
/// well under 1 %, is no difference), and the firmware, `pole_pairs`, kv, the ESC's settings and
/// its RPM range when they are not the same. A condition either side does not know is never a
/// difference.
///
/// **The rule of the setup's check**, apart from its words: the check sets today's conditions
/// against the base's and words each code, saying "today"; any other caller may set a past
/// experiment's against its base's and keep the codes alone.
pub fn differing_conditions(experiment: &Conditions, base: &Conditions) -> Vec<&'static str> {
    let mut codes = Vec::new();
    if let (Some(experiment_ms), Some(base_ms)) = (experiment.date_unix_ms, base.date_unix_ms) {
        // `abs_diff` gives the distance between the two as a `u64`, which cannot overflow as a
        // subtraction of two far-apart `i64`s could: a damaged config.json must not stop the board.
        if experiment_ms.abs_diff(base_ms) > (BASE_DAYS * MILLISECONDS_PER_DAY) as u64 {
            codes.push("base_date");
        }
    }
    if let (Some(experiment_c), Some(base_c)) =
        (experiment.room_temperature_c, base.room_temperature_c)
    {
        if (experiment_c - base_c).abs() > BASE_ROOM_C {
            codes.push("base_room");
        }
    }
    if let (Some(experiment_mv), Some(base_mv)) = (experiment.supply_rest_mv, base.supply_rest_mv) {
        if supply::moved(base_mv, experiment_mv) {
            codes.push("base_supply");
        }
    }
    if differ(&experiment.firmware, &base.firmware) {
        codes.push("base_firmware");
    }
    if differ(&experiment.pole_pairs, &base.pole_pairs) {
        codes.push("base_pole_pairs");
    }
    if differ(&experiment.kv, &base.kv) {
        codes.push("base_kv");
    }
    if differ(&experiment.esc_settings, &base.esc_settings) {
        codes.push("base_esc_settings");
    }
    if differ(&experiment.esc_rpm_range, &base.esc_rpm_range) {
        codes.push("base_esc_rpm_range");
    }
    codes
}

/// **Whether two conditions are both known and not the same.**
///
/// `<T: PartialEq>` makes this one function serve every condition's type -- a `u32`, an `f32`, a
/// `String` -- as long as two values of it can be compared. The compiler writes a copy for each
/// type it is called with.
fn differ<T: PartialEq>(experiment: &Option<T>, base: &Option<T>) -> bool {
    match (experiment, base) {
        (Some(experiment), Some(base)) => experiment != base,
        _ => false,
    }
}

/// **A base warning's words**, the check's, for a code [`differing_conditions`] gave: each with
/// today's value and the base's.
fn base_warning_words(code: &str, today: &Conditions, base: &Conditions) -> String {
    match code {
        "base_date" => {
            let apart_milliseconds = match (today.date_unix_ms, base.date_unix_ms) {
                (Some(today_ms), Some(base_ms)) => today_ms.abs_diff(base_ms),
                _ => 0,
            };
            // `div_ceil` divides rounding up: a part of a day counts as a day, so that a base a
            // second past the 30 days is said to be 31 days away, never "30 days, over 30".
            format!(
                "the base is {} days from today, over {BASE_DAYS}",
                apart_milliseconds.div_ceil(MILLISECONDS_PER_DAY as u64)
            )
        }
        "base_room" => format!(
            "the room is {} C today and was {} C at the base, over {} C apart",
            dash_for_none(shown(today.room_temperature_c, short)),
            dash_for_none(shown(base.room_temperature_c, short)),
            short(BASE_ROOM_C)
        ),
        "base_supply" => format!(
            "the supply is at {} mV today and was {} mV at the base, over {} % apart",
            dash_for_none(shown(today.supply_rest_mv, whole)),
            dash_for_none(shown(base.supply_rest_mv, whole)),
            whole(supply::MOVED_PERCENT)
        ),
        "base_firmware" => differs("the firmware differs", &today.firmware, &base.firmware),
        "base_pole_pairs" => differs("pole_pairs differs", &today.pole_pairs, &base.pole_pairs),
        "base_kv" => differs("kv differs", &today.kv, &base.kv),
        "base_esc_settings" => differs(
            "the ESC's settings differ",
            &today.esc_settings,
            &base.esc_settings,
        ),
        "base_esc_rpm_range" => differs(
            "the ESC's RPM range differs",
            &today.esc_rpm_range,
            &base.esc_rpm_range,
        ),
        _ => String::new(),
    }
}

/// **A condition that differs from the base's, in words**: `what_differs` is the condition with
/// its verb, "the firmware differs", "the ESC's settings differ", so that a plural takes its own.
///
/// `<T: Display>` makes this one function serve every condition's type, as long as a value of it
/// can be printed.
fn differs<T: Display>(what_differs: &str, today: &Option<T>, base: &Option<T>) -> String {
    format!(
        "{what_differs} from the base's: {} today, {} then",
        dash_for_none(printed(today.as_ref())),
        dash_for_none(printed(base.as_ref()))
    )
}

/// **Today's room, as the base's is compared with it**: the board's, the SHT45's made the room's,
/// or while the SHT45 is silent the BMP280's; else the draft's typed temperature, which is used
/// only when neither answers.
fn today_room_c(setup: &Setup, board: &Board) -> Option<f32> {
    match board.today.room_temperature_c {
        Some(measured) => Some(measured),
        None => setup.room_temperature_c,
    }
}

// --- the base's conditions from its config.json ---------------------------------------------------

/// **A base's conditions from its config.json's top-level members** (protocol.md, "The base",
/// "config.json"), for the check to compare with today's: the date it started, from `started`; the
/// room's temperature, `room_temperature_c`; the supply's voltage at rest, the voltage it kept
/// (`supply.voltage_mv`, or an older file's `setting_v` × 1000: [`supply::kept_voltage_mv`]); the
/// firmware; `parameters.pole_pairs` and `parameters.kv`; and `esc.settings`. No member holds the
/// ESC's RPM range, which stays `None`.
///
/// **Member by member, and forgiving**, as `copy_points` reads a base's points: protocol.md lets
/// any saved experiment be a base, so a member missing, or not the value it should be, gives
/// `None` for its condition, which is then compared with nothing; a voltage that does not read
/// leaves the setting to stand in for it, as in an older file. Only a file that is not an
/// experiment's config.json -- without a `kind` of `propeller` or `baseline`, the first member an
/// experiment adds to the device's keys, which the device's own file lacks -- is an `Err`, its
/// words for the check's `base_unread` warning.
pub fn base_conditions(top: &[(String, Json)]) -> Result<Conditions, String> {
    // A guard on the arm: a text that is one of `Kind`'s words. The value itself is never quoted
    // back, as a file a person edited may hold a text too long for a line.
    match json::member(top, "kind") {
        Some(Json::Text(word)) if Kind::from_word(word).is_some() => {}
        Some(_) => {
            return Err(
                "its config.json's kind is neither propeller nor baseline, so it is not an \
                 experiment's"
                    .to_string(),
            )
        }
        None => return Err("its config.json has no kind, so it is not an experiment's".to_string()),
    }
    let date_unix_ms = match json::member(top, "started") {
        Some(Json::Text(started)) => files::unix_ms_from_iso_8601(started),
        _ => None,
    };
    let supply_rest_mv = match json::member(top, "supply") {
        Some(Json::Object(supply)) => supply::kept_voltage_mv(
            whole_number(json::member(supply, "voltage_mv")),
            whole_number(json::member(supply, "setting_v")),
        ),
        _ => None,
    };
    // `parameters` holds the device's parameters as the experiment ran with them.
    let (pole_pairs, kv) = match json::member(top, "parameters") {
        Some(Json::Object(parameters)) => (
            whole_number(json::member(parameters, "pole_pairs")),
            finite_number(json::member(parameters, "kv")),
        ),
        _ => (None, None),
    };
    let esc_settings = match json::member(top, "esc") {
        Some(Json::Object(esc)) => esc_settings_value(json::member(esc, "settings")),
        _ => None,
    };
    Ok(Conditions {
        date_unix_ms,
        room_temperature_c: finite_number(json::member(top, "room_temperature_c")),
        supply_rest_mv,
        firmware: firmware_value(json::member(top, "firmware")),
        pole_pairs,
        kv,
        esc_settings,
        esc_rpm_range: None,
    })
}

/// **A member's number as an `f32`**, when it is one: `None` for no member, `null`, any other
/// value, and a number too large for an `f32`, such as `1e99`, which `parse` reads as infinity.
fn finite_number(value: Option<&Json>) -> Option<f32> {
    let text = match value {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<f32>() {
        Ok(number) if number.is_finite() => Some(number),
        _ => None,
    }
}

/// **A member's whole number from 0**: `None` for a fraction, a number below 0, or anything that
/// is not a number, which `parse::<u32>` refuses.
fn whole_number(value: Option<&Json>) -> Option<u32> {
    let text = match value {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<u32>() {
        Ok(number) => Some(number),
        Err(_) => None,
    }
}

/// **The firmware a base ran**: a text of 1 to [`FIRMWARE_LONGEST`] characters of printable ASCII,
/// trimmed, as `config set` trims the ESC's settings. `-` is none: on a line it means "no value",
/// so the base's side would read as unknown beside a warning that it differs. A longer one, or one
/// holding a character beyond printable ASCII -- a line's end among them -- which only a hand
/// could have written, is no condition: the check's lines quote it, and a line from the board is
/// one line of at most 4,200 bytes (protocol.md, "Transport", Lines).
fn firmware_value(value: Option<&Json>) -> Option<String> {
    // `trim` lends the text without the white space at either end: a `&str` into the member's own
    // `String`, copied only once it is known to be kept.
    let text = match value {
        Some(Json::Text(text)) => text.trim(),
        _ => return None,
    };
    if text.is_empty() || text == "-" || text.chars().count() > FIRMWARE_LONGEST {
        return None;
    }
    for character in text.chars() {
        // `' '..='~'` is printable ASCII, the space to the tilde.
        if !(' '..='~').contains(&character) {
            return None;
        }
    }
    Some(text.to_string())
}

/// **The ESC's settings a base kept, held to the rule `config set` holds the device's to**
/// (members.rs: 1 to 160 characters of printable ASCII, no `"` or `\`), as the board reads today's
/// (firmware/src/config.rs): one rule for both sides, and none that a line cannot carry.
fn esc_settings_value(value: Option<&Json>) -> Option<String> {
    let text = match value {
        Some(Json::Text(text)) => text,
        _ => return None,
    };
    // `-` clears the member, `Value::Null`: no settings, as an empty text.
    match members::check("esc.settings", text) {
        Ok(members::Value::Text(settings)) => Some(settings),
        _ => None,
    }
}

/// **The base's conditions beside today's**, for the setup page's table (protocol.md, "The
/// base"): an `item condition code=<code> today=<value> base=<value>` line for each condition
/// either side knows, in [`Conditions`]' order, `code` the warning the check gives when the two
/// differ and `-` for a side not known; none unless the draft names a base whose conditions are
/// read. Each value is the one compared: the dates as days at `utc_offset_min` east of UTC,
/// `YYYY-MM-DD`; today's room measured, else typed; the room as the warning words it, the supply
/// in whole mV; a text one word, its spaces as `%20` ([`members::line_value`]).
pub fn condition_lines(setup: &Setup, board: &Board, utc_offset_min: i32) -> Vec<String> {
    let base = match (&setup.base, &board.base) {
        (Some(_), Some(BaseConditions::Read(base))) => base,
        _ => return Vec::new(),
    };
    let today = &board.today;
    // Each condition's code and its two sides, each a text or `None` where it is not known.
    let sides = [
        (
            "base_date",
            day(today.date_unix_ms, utc_offset_min),
            day(base.date_unix_ms, utc_offset_min),
        ),
        (
            "base_room",
            shown(today_room_c(setup, board), short),
            shown(base.room_temperature_c, short),
        ),
        (
            "base_supply",
            shown(today.supply_rest_mv, whole),
            shown(base.supply_rest_mv, whole),
        ),
        (
            "base_firmware",
            one_word(&today.firmware),
            one_word(&base.firmware),
        ),
        (
            "base_pole_pairs",
            printed(today.pole_pairs),
            printed(base.pole_pairs),
        ),
        ("base_kv", printed(today.kv), printed(base.kv)),
        (
            "base_esc_settings",
            one_word(&today.esc_settings),
            one_word(&base.esc_settings),
        ),
        (
            "base_esc_rpm_range",
            one_word(&today.esc_rpm_range),
            one_word(&base.esc_rpm_range),
        ),
    ];
    let mut lines = Vec::new();
    for (code, today_side, base_side) in sides {
        // Neither side knows it -- the ESC's RPM range, which no member holds: nothing to show.
        if today_side.is_none() && base_side.is_none() {
            continue;
        }
        lines.push(format!(
            "item condition code={code} today={} base={}",
            dash_for_none(today_side),
            dash_for_none(base_side)
        ));
    }
    lines
}

/// **A moment's day**, `YYYY-MM-DD`, at `utc_offset_min` east of UTC; `None` for none.
fn day(unix_ms: Option<i64>, utc_offset_min: i32) -> Option<String> {
    let unix_ms = match unix_ms {
        Some(unix_ms) => unix_ms,
        None => return None,
    };
    // A clock set to that moment at the board's microsecond 0 dates it as files.rs dates any.
    let clock = Clock {
        set_time_us: 0,
        unix_ms,
        utc_offset_min,
        by: String::new(),
    };
    let local = files::local_time(&clock, 0);
    Some(format!(
        "{:04}-{:02}-{:02}",
        local.year, local.month, local.day
    ))
}

/// **A number as `show` words it**, or `None` for none. `show: fn(f32) -> String` is a plain
/// function passed in as a value: [`short`] or [`whole`].
fn shown(value: Option<f32>, show: fn(f32) -> String) -> Option<String> {
    match value {
        Some(value) => Some(show(value)),
        None => None,
    }
}

/// **A value as Rust prints it**, or `None` for none: a count, or kv as the shortest text that
/// reads back as the same `f32`.
fn printed<T: Display>(value: Option<T>) -> Option<String> {
    match value {
        Some(value) => Some(format!("{value}")),
        None => None,
    }
}

/// **A text as one word of a line**, its spaces as `%20`, or `None` for none.
fn one_word(text: &Option<String>) -> Option<String> {
    match text {
        Some(text) => Some(members::line_value(text)),
        None => None,
    }
}

/// A side's text, or `-`, a line's "no value".
fn dash_for_none(side: Option<String>) -> String {
    match side {
        Some(text) => text,
        None => "-".to_string(),
    }
}

/// **The sensors**: a microphone reading only zeros, the SDP810, the vibration sensor, a room
/// sensor not answering -- the experiment then runs without them. The codes are the `warning`
/// lines' own (protocol.md, "Other lines").
fn sensor_findings(board: &Board, findings: &mut Vec<Finding>) {
    for position in &board.silent_microphones {
        findings.push(warning(
            "microphone_silent",
            format!(
                "the {} microphone reads only zeros, as an unplugged one does: the experiment \
                 goes on without it",
                position.word()
            ),
        ));
    }
    if !board.wake_sensor {
        findings.push(warning(
            "wake_silent",
            "the SDP810 does not answer: the experiment runs without the wake's pressure"
                .to_string(),
        ));
    }
    if !board.vibration_sensor {
        findings.push(warning(
            "vibration_silent",
            "the vibration sensor does not answer: the experiment runs without vibration"
                .to_string(),
        ));
    }
    // The SHT45 silent names what stands in for it while the BMP280 answers: the BMP280's
    // temperature plus its own offset, which an offset still at the template's 0 leaves a few
    // degrees warm, and no humidity at all. With both silent, the typed temperature stands in,
    // as the setup asks for it.
    let mut bmp280_missing = false;
    for sensor in &board.room_sensors_missing {
        if sensor == "BMP280" {
            bmp280_missing = true;
        }
    }
    for sensor in &board.room_sensors_missing {
        // A `match` on the name as a `&str`, its first arm guarded: taken only for the SHT45 and
        // only while the BMP280 answers; every other case falls to the plain words.
        let text = match sensor.as_str() {
            "SHT45" if !bmp280_missing => SHT45_SILENT_WORDS.to_string(),
            _ => format!("the {sensor} does not answer: the experiment runs without it"),
        };
        findings.push(warning("room_silent", text));
    }
}

/// **The `room_silent` words for the SHT45 while the BMP280 answers.** A `\` at a line's end inside
/// a string literal joins the next line to it, its leading spaces dropped.
const SHT45_SILENT_WORDS: &str = "the SHT45 does not answer: the experiment runs without it, the \
    room's temperature the BMP280's plus calibration.bmp280_temperature_offset_c, and no humidity";

/// **The weighed mass**: under −0.5 g or over 20 g in any experiment -- a foreign object, a lead
/// caught, a stale calibration -- over 0.5 g in a baseline, under 0.3 g with a propeller. One
/// warning at most, the first that holds.
fn mass_findings(kind: Kind, weighed_mass_g: Option<f32>, findings: &mut Vec<Finding>) {
    let mass_g = match weighed_mass_g {
        Some(mass_g) => mass_g,
        // No cell, or not weighed yet.
        None => return,
    };
    // A `match` on the kind whose arms are guarded by the mass: the first arm whose pattern and
    // `if` both hold is taken, so the order below is the order the rules are tried in.
    let text = match kind {
        _ if mass_g < MASS_LOWEST_G => format!(
            "the weighed mass, {mass_g:.2} g, is under {} g: a lead caught, or a stale calibration",
            short(MASS_LOWEST_G)
        ),
        _ if mass_g > MASS_HIGHEST_G => format!(
            "the weighed mass, {mass_g:.2} g, is over {} g: a foreign object, a lead caught, or \
             a stale calibration",
            short(MASS_HIGHEST_G)
        ),
        Kind::Baseline if mass_g > BASELINE_MASS_HIGHEST_G => format!(
            "the weighed mass, {mass_g:.2} g, is over {} g in a baseline: something is on the motor",
            short(BASELINE_MASS_HIGHEST_G)
        ),
        Kind::Propeller if mass_g < PROPELLER_MASS_LOWEST_G => format!(
            "the weighed mass, {mass_g:.2} g, is under {} g with a propeller: is it mounted?",
            short(PROPELLER_MASS_LOWEST_G)
        ),
        _ => return,
    };
    findings.push(warning("weighed_mass", text));
}

/// **A material named but its numbers not both typed**: the strength limit is then PLA's
/// (protocol.md, "The pages": "PLA unless another's layer strength and density are typed"). A
/// note, so that a PETG or ASA print is not taken for one with its own limit.
fn material_findings(setup: &Setup, findings: &mut Vec<Finding>) {
    if setup.kind != Kind::Propeller {
        return;
    }
    let propeller = &setup.propeller;
    let both_typed = propeller.layer_strength_mpa.is_some() && propeller.density_g_cm3.is_some();
    let one_typed = propeller.layer_strength_mpa.is_some() || propeller.density_g_cm3.is_some();
    let named_other =
        !propeller.material.is_empty() && !propeller.material.eq_ignore_ascii_case("PLA");
    if both_typed {
        return;
    }
    if one_typed {
        findings.push(note(
            "material_as_pla",
            "only one of layer_strength_mpa and density_g_cm3 is typed: the strength limit is PLA's"
                .to_string(),
        ));
    } else if named_other {
        findings.push(note(
            "material_as_pla",
            format!(
                "{}: its layer strength and density are not typed, so the strength limit is PLA's",
                propeller.material
            ),
        ));
    }
}

/// A refusal finding.
fn refusal(code: &'static str, text: String) -> Finding {
    Finding {
        level: Level::Refusal,
        code,
        text,
    }
}

/// A warning finding.
fn warning(code: &'static str, text: String) -> Finding {
    Finding {
        level: Level::Warning,
        code,
        text,
    }
}

/// A note finding.
fn note(code: &'static str, text: String) -> Finding {
    Finding {
        level: Level::Note,
        code,
        text,
    }
}

/// An RPM, a count or a figure as a whole number, rounded to the nearest: `14000`.
fn whole(value: f32) -> String {
    format!("{}", value.round() as i64)
}

/// A number with no more decimals than it needs, up to two: `1.24`, `15`, `5.5`.
fn short(value: f32) -> String {
    let text = format!("{value:.2}");
    match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => text,
    }
}
