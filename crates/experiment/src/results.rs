//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report: results.json, format 1** (protocol.md, "The report"), made from an
//! experiment's points.csv and config.json, and its base's, and from nothing else: no telemetry
//! line and no recording, as the board keeps no row in memory after it is written, and a report
//! made again by `report id=` can only come from the card. The host's analyzer (tools/analyze.py,
//! `expected_results`) works the same document out from the same two files with functions of its
//! own, and checks every number the board wrote against them; each rule here names the one of the
//! analyzer's it must agree with.
//!
//! **What it holds**, in this order, so that it can be written as it is read:
//!
//! | Member | What, and the rule |
//! |---|---|
//! | `format`, `made`, `made_by` | [`FORMAT`]; when and by what it was made |
//! | `experiment` | config.json's members copied one by one ([`Facts`]) |
//! | `head` | the supply and the limits at the experiment's voltage ([`head`]) |
//! | `base` | which base, found or not ([`Base`]), both experiments' conditions and the codes in which they differ (`check::differing_conditions`), and the base's dwells |
//! | `dwells` | every dwell row of points.csv, in file order, thrust and the power less idle from the zero line ([`ZeroLine`]) |
//! | `points` | each quantity's settled points with their range across the sweeps ([`Settled`]) |
//! | `deltas` | each settled point against the base, at its mean speed ([`deltas`]) |
//! | `zeros` | each sweep's zeros, how far apart, and whether they drifted ([`ZeroSpreads`]) |
//! | `room` | the two silences and the room's floor ([`room`]) |
//! | `flagged` | the rows a leg turned at, `in_range` or `near_power` ([`flagged`]) |
//! | `notes` | what the report could not read, or left out, in words |
//!
//! **Read once, written as it goes** (protocol.md, "The report"; the memory the board can spare):
//! the base is read first and its dwells written as they come; then the experiment's. Each
//! points.csv is read a line at a time ([`write()`]), and the report holds only one segment of rows
//! -- the dwells since the last zero, which wait for the zero after them -- the sums of each settled
//! target, and the base's settled points, never a whole file.
//!
//! - **The zero line pairs zeros with a dwell in file order**: the last zero row with a window
//!   above the dwell, and the first below it, taken only when it is of the dwell's sweep and
//!   attempt. File order is time order within a boot, and each boot's rows begin with the silence,
//!   a zero before of a new attempt or the silence after (sequence.rs, `resumes_at`), so this is
//!   the analyzer's pairing by time within each boot, for every file the board writes.
//! - **Each sweep's rows come in order**, as the board writes them: a sweep's values at its targets
//!   are final once a settled dwell of a later sweep comes. One of a sweep already finished drops
//!   every range's low, high and count of sweeps to `null`, and `notes` says why: holding every
//!   sweep apart would cost the memory the report does not have.
//! - **At most [`TARGETS_MOST`] distinct targets** are kept: a leg turned early starts its down leg
//!   at the turn, so turns at many points with unequal steps add a set of down targets each. Past
//!   the bound, the further targets' points, ranges and deltas are left out, with a note.
//!
//! **Numbers** have six significant digits, as points.csv's means have
//! ([`window::six_significant_digits`]), worked in full `f64` and rounded only as they are
//! printed; whole ones are printed as integers, members copied from config.json as the shortest
//! text that reads back as the same number, and a value that is missing is `null`, never NaN.
//! **Every number from its JSON text as an `f64`**: config.json's numbers are read from their text
//! here, never through the firmware's `f32` parameters, so that kv × V or a thrust over
//! `counts_per_gram` is the analyzer's to its sixth digit. **Every text goes through
//! [`json::quoted`]**, in plain ASCII, and the file has LF line ends, each table row on a line of
//! its own.
//!
//! **Every expression follows the analyzer's order of operations** -- `first + (second - first) ×
//! share`, `sum ÷ count` -- so that the two sides differ by no more than the last bits of their
//! sums, which Python adds with compensation; the check's half unit in the sixth digit covers it.

use std::fmt::Display;
use std::io::{self, BufRead, Write};

use crate::check::{self, Conditions};
use crate::files;
use crate::json::{self, Json};
use crate::points::MOST_POINTS_IN_A_LEG;
use crate::points_csv::{self, Header, Row};
use crate::sequence::SPEED_CAP_SHARE;
use crate::supply;
use crate::turning;
use crate::types::{Flag, Flags, Leg, Position, RowKind};
use crate::window::{self, six_significant_digits};

/// **The format results.json names**: a page or a tool that reads another refuses it, never
/// guessing what its members mean.
pub const FORMAT: &str = "propeller_prober results 1";

/// **The most distinct targets the report keeps**: above the 120 of the largest sweep the check
/// allows untuned -- 60 points a leg, a down leg offset by half a step -- with room for some
/// turns; each target costs its sums, about 300 bytes.
pub const TARGETS_MOST: usize = 160;

/// **The columns of results.json's tables**, as the analyzer's `DWELL_COLUMNS`, `POINT_COLUMNS`
/// and `DELTA_COLUMNS` name them: a dwell row of `dwells` and `base.dwells`, a settled point of
/// `points`, a row of `deltas`.
pub const DWELL_COLUMNS: [&str; 14] = [
    "sweep",
    "attempt",
    "leg",
    "index",
    "target_rpm",
    "rpm",
    "thrust_g",
    "power_w",
    "power_less_idle_w",
    "sound_top_dba",
    "sound_plane_dba",
    "sound_bottom_dba",
    "grams_per_watt",
    "flags",
];
pub const POINT_COLUMNS: [&str; 7] = [
    "target_rpm",
    "rpm",
    "value",
    "low",
    "high",
    "sweeps",
    "dwells",
];
pub const DELTA_COLUMNS: [&str; 8] = [
    "target_rpm",
    "rpm",
    "quantity",
    "value",
    "base_value",
    "delta",
    "delta_percent",
    "note",
];

/// **The most entries of `notes`, `zeros` and `flagged` kept**, each list on its own: a file the
/// board writes has a few, and a damaged one must not fill the memory; past it, a note counts
/// the rest.
const LISTED_MOST: usize = 64;

/// **The longest row read**, in bytes: points.csv's rows are about 200, and a longer line is no
/// row the board wrote, passed over with a note rather than held whole.
const LONGEST_ROW: usize = 4096;

/// **The charger's current when config.json's table has no whole entry at all**: the parameter's
/// default (types.rs, `RunParameters::default`), as config.rs writes each setting's entry until
/// the charger's label says otherwise.
const DEFAULT_CHARGER_CURRENT_MA: u32 = 3_000;

// --- the quantities ------------------------------------------------------------------------------

/// **A quantity of the settled points and the deltas** (protocol.md, "Analysis", Deltas): thrust,
/// the electrical power, the power less the ESC's idle draw, and each microphone's level -- the
/// analyzer's `DELTA_QUANTITIES`, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    /// Thrust, in g, from the zero line.
    Thrust,
    /// The electrical power, the mean of V × I, in W.
    Power,
    /// The power less the ESC's idle draw, in W, from the zero line.
    PowerLessIdle,
    /// A microphone's A-weighted level, in dB(A).
    Sound(Position),
}

impl Quantity {
    /// The six, in results.json's order.
    pub const ALL: [Quantity; 6] = [
        Quantity::Thrust,
        Quantity::Power,
        Quantity::PowerLessIdle,
        Quantity::Sound(Position::Top),
        Quantity::Sound(Position::Plane),
        Quantity::Sound(Position::Bottom),
    ];

    /// **Its word**, results.json's and points.csv's column: `thrust_g`, `power_w`,
    /// `power_less_idle_w`, `sound_top_dba`, `sound_plane_dba`, `sound_bottom_dba`.
    pub fn word(self) -> &'static str {
        match self {
            Quantity::Thrust => "thrust_g",
            Quantity::Power => "power_w",
            Quantity::PowerLessIdle => "power_less_idle_w",
            Quantity::Sound(Position::Top) => "sound_top_dba",
            Quantity::Sound(Position::Plane) => "sound_plane_dba",
            Quantity::Sound(Position::Bottom) => "sound_bottom_dba",
        }
    }

    /// **Its unit**, as a delta is in: `g`, `W`, or `dB`, a level's difference.
    pub fn unit(self) -> &'static str {
        match self {
            Quantity::Thrust => "g",
            Quantity::Power | Quantity::PowerLessIdle => "W",
            Quantity::Sound(_) => "dB",
        }
    }

    /// **Whether a delta of it takes a percentage**: thrust and the two powers do; a level's
    /// difference is already a ratio.
    pub fn takes_percent(self) -> bool {
        match self {
            Quantity::Thrust | Quantity::Power | Quantity::PowerLessIdle => true,
            Quantity::Sound(_) => false,
        }
    }

    /// **Its place in [`Quantity::ALL`]**, 0 to 5, for an array kept per quantity.
    pub fn index(self) -> usize {
        match self {
            Quantity::Thrust => 0,
            Quantity::Power => 1,
            Quantity::PowerLessIdle => 2,
            Quantity::Sound(position) => 3 + position.index(),
        }
    }
}

// --- config.json's facts -------------------------------------------------------------------------

/// **What the report takes from an experiment's config.json** (protocol.md, "config.json"), read
/// member by member ([`facts`]): each `None` where the member is missing or of another type, never
/// an error, as a report must come out of any saved experiment. The tree itself is dropped once
/// these are taken: the board reads one config.json at a time.
///
/// **Numbers are `f64`s read from their text**, as the analyzer's `json_number` reads them; a
/// member results.json copies keeps its value exactly, and prints as the shortest text that reads
/// back as it.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    /// `"yes"` true, `"no"` false, as the board writes it; a JSON `true` or `false` as itself;
    /// anything else `None`.
    pub dry_run: Option<bool>,
    pub state: Option<String>,
    pub direction: Option<String>,
    pub firmware: Option<String>,
    pub started: Option<String>,
    pub finished: Option<String>,
    pub propeller: PropellerFacts,
    pub sweep: SweepFacts,
    /// `stops`, the list whole, as config.json holds it.
    pub stops: Option<Json>,
    /// The base the experiment names, its `base`.
    pub base: Option<String>,
    /// `supply.voltage_mv` and `supply.setting_v`, whole numbers.
    pub supply_voltage_mv: Option<u32>,
    pub supply_setting_v: Option<u32>,
    /// The parameters it ran with, `parameters.<name>`.
    pub kv: Option<f64>,
    pub throttle_margin: Option<f64>,
    pub cell_rating_g: Option<f64>,
    pub counts_per_gram: Option<f64>,
    pub moving_mass_g: Option<f64>,
    pub range_percent: Option<f64>,
    pub force_limit_percent: Option<f64>,
    pub power_soft_percent: Option<f64>,
    pub power_hard_limit_w: Option<f64>,
    /// **The charger's current at `supply.setting_v`**, from the file's `charger_current_ma` table
    /// by config.rs's rule (`supply::charger_current_ma`): the setting's entry, else the smallest;
    /// `None` when the table has no whole entry.
    pub charger_current_ma: Option<u32>,
    /// **The experiment's conditions**, as the setup's check reads a base's
    /// (`check::base_conditions`): its date, room, supply, firmware, `pole_pairs`, kv and the
    /// ESC's settings; why not, for a file that is not an experiment's.
    pub conditions: Result<Conditions, String>,
}

/// **config.json's `propeller`**, the members results.json copies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropellerFacts {
    pub id: Option<String>,
    pub diameter_mm: Option<f64>,
    pub blades: Option<f64>,
    pub material: Option<String>,
    pub weighed_mass_g: Option<f64>,
    pub strength_limit_rpm: Option<f64>,
}

/// **config.json's `sweep`**, the members results.json copies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweepFacts {
    pub start_rpm: Option<f64>,
    pub top_rpm: Option<f64>,
    pub step_up_rpm: Option<f64>,
    pub step_down_rpm: Option<f64>,
    pub down_offset_rpm: Option<f64>,
    pub dwell_s: Option<f64>,
    pub sweeps: Option<f64>,
    pub speed_cap_rpm: Option<f64>,
}

/// **The facts of a config.json's top-level members**, each read on its own: a member missing,
/// `null` or of another type is `None`, and an object member that is not an object has each of
/// its own members `None`. `facts(&[])` is a file of which nothing is known.
pub fn facts(top: &[(String, Json)]) -> Facts {
    let propeller = object(top, "propeller");
    let sweep = object(top, "sweep");
    let supply = object(top, "supply");
    let parameters = object(top, "parameters");
    let supply_setting_v = whole_member(json::member(supply, "setting_v"));
    let stops = match json::member(top, "stops") {
        // `clone` copies the list out of the tree, which is dropped once the facts are taken.
        Some(Json::Array(stops)) => Some(Json::Array(stops.clone())),
        _ => None,
    };
    Facts {
        id: text_member(top, "id"),
        kind: text_member(top, "kind"),
        name: text_member(top, "name"),
        description: text_member(top, "description"),
        dry_run: dry_run_member(json::member(top, "dry_run")),
        state: text_member(top, "state"),
        direction: text_member(top, "direction"),
        firmware: text_member(top, "firmware"),
        started: text_member(top, "started"),
        finished: text_member(top, "finished"),
        propeller: PropellerFacts {
            id: text_member(propeller, "id"),
            diameter_mm: number_member(propeller, "diameter_mm"),
            blades: number_member(propeller, "blades"),
            material: text_member(propeller, "material"),
            weighed_mass_g: number_member(propeller, "weighed_mass_g"),
            strength_limit_rpm: number_member(propeller, "strength_limit_rpm"),
        },
        sweep: SweepFacts {
            start_rpm: number_member(sweep, "start_rpm"),
            top_rpm: number_member(sweep, "top_rpm"),
            step_up_rpm: number_member(sweep, "step_up_rpm"),
            step_down_rpm: number_member(sweep, "step_down_rpm"),
            down_offset_rpm: number_member(sweep, "down_offset_rpm"),
            dwell_s: number_member(sweep, "dwell_s"),
            sweeps: number_member(sweep, "sweeps"),
            speed_cap_rpm: number_member(sweep, "speed_cap_rpm"),
        },
        stops,
        base: text_member(top, "base"),
        supply_voltage_mv: whole_member(json::member(supply, "voltage_mv")),
        supply_setting_v,
        kv: number_member(parameters, "kv"),
        throttle_margin: number_member(parameters, "throttle_margin"),
        cell_rating_g: number_member(parameters, "cell_rating_g"),
        counts_per_gram: number_member(parameters, "counts_per_gram"),
        moving_mass_g: number_member(parameters, "moving_mass_g"),
        range_percent: number_member(parameters, "range_percent"),
        force_limit_percent: number_member(parameters, "force_limit_percent"),
        power_soft_percent: number_member(parameters, "power_soft_percent"),
        power_hard_limit_w: number_member(parameters, "power_hard_limit_w"),
        charger_current_ma: supply::charger_current_ma(
            object(top, "charger_current_ma"),
            supply_setting_v,
        ),
        conditions: check::base_conditions(top),
    }
}

/// **An object member's own members**; none for a member missing or not an object, so that each
/// of them reads as missing. The answer borrows from `members`, which the lifetime `'a` says.
fn object<'a>(members: &'a [(String, Json)], name: &str) -> &'a [(String, Json)] {
    match json::member(members, name) {
        Some(Json::Object(inner)) => inner,
        _ => &[],
    }
}

/// A text member; `None` for anything else.
fn text_member(members: &[(String, Json)], name: &str) -> Option<String> {
    match json::member(members, name) {
        Some(Json::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

/// **A number member as an `f64`, read from its text**: `None` for anything that is not a JSON
/// number, and for one past a double's range, which reads as infinite -- as the analyzer's
/// `json_number` has it.
fn number_member(members: &[(String, Json)], name: &str) -> Option<f64> {
    let text = match json::member(members, name) {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// **A whole-number member**, as the board reads a `u32`: a JSON number whose text `parse::<u32>`
/// takes, `9`, never `9.0` or `-1` -- the analyzer's `json_whole`.
fn whole_member(value: Option<&Json>) -> Option<u32> {
    match value {
        Some(Json::Number(text)) => match text.parse::<u32>() {
            Ok(whole) => Some(whole),
            Err(_) => None,
        },
        _ => None,
    }
}

/// **`dry_run` as a boolean**: `"yes"` true and `"no"` false, as the board writes them, a JSON
/// boolean as itself, anything else none -- the analyzer's `dry_run_member`.
fn dry_run_member(value: Option<&Json>) -> Option<bool> {
    match value {
        Some(Json::Bool(dry_run)) => Some(*dry_run),
        Some(Json::Text(text)) if text == "yes" => Some(true),
        Some(Json::Text(text)) if text == "no" => Some(false),
        _ => None,
    }
}

// --- the head ------------------------------------------------------------------------------------

/// **results.json's head** (protocol.md, "The report"): the supply and the limits **at the
/// experiment's voltage** V -- `supply.voltage_mv`, or an older file's `setting_v` × 1000
/// (`supply::kept_voltage_mv`) -- from its own config.json alone, each `None` where it cannot be
/// known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    /// V, in mV, and the setting it is near.
    pub supply_voltage_mv: Option<u64>,
    pub supply_setting_v: Option<u32>,
    /// kv × V: the motor's unloaded speed at full throttle.
    pub supply_top_rpm: Option<f64>,
    /// As config.json holds it.
    pub cell_rating_g: Option<f64>,
    /// **The throttle ceiling at V** (`supply::throttle_ceiling`, motor.rs's), with the speed cap
    /// the arming sets, the top × 1.03 rounded up to a whole RPM. While armed, motor.rs works the
    /// ceiling out again at each INA226 reading from the loaded voltage, so under load it was
    /// higher by the supply's sag: no file records it.
    pub throttle_max: Option<u32>,
    /// The charger's current, config.rs's rule: the setting's entry, else the table's smallest,
    /// else 3,000 mA.
    pub charger_current_ma: u32,
    /// The power rule's soft limit at V (`turning::soft_limit_w_f64`).
    pub soft_limit_w: Option<f64>,
    /// The propeller as the cell weighed it, as config.json holds it.
    pub weighed_mass_g: Option<f64>,
    /// The thrusts at which the range rule and the force stop act, lifting and pushing
    /// (`check::thrust_limits_f64`).
    pub range_thrust_g: Option<f64>,
    pub force_thrust_g: Option<f64>,
    pub range_push_g: Option<f64>,
    pub force_push_g: Option<f64>,
}

/// **The head from an experiment's facts**, as the analyzer's `head_numbers` works it.
pub fn head(facts: &Facts) -> Head {
    // The voltage config.json keeps, as `supply::kept_voltage_mv` reads it, in whole mV: a `u64`,
    // as a setting × 1000 may pass a `u32`'s range in a damaged file.
    let kept_mv = match (facts.supply_voltage_mv, facts.supply_setting_v) {
        (Some(voltage_mv), _) => Some(voltage_mv as u64),
        (None, Some(setting_v)) => Some(setting_v as u64 * 1000),
        (None, None) => None,
    };
    let volts = match kept_mv {
        Some(kept_mv) => Some(kept_mv as f64 / 1000.0),
        None => None,
    };
    let supply_top_rpm = match (facts.kv, volts) {
        (Some(kv), Some(volts)) => Some(kv * volts),
        _ => None,
    };
    let charger_current_ma = match facts.charger_current_ma {
        Some(current_ma) => current_ma,
        None => DEFAULT_CHARGER_CURRENT_MA,
    };
    let soft_limit_w = match (facts.power_soft_percent, facts.power_hard_limit_w, volts) {
        (Some(soft_percent), Some(hard_limit_w), Some(volts)) => Some(turning::soft_limit_w_f64(
            charger_current_ma as f64,
            soft_percent,
            hard_limit_w,
            volts,
        )),
        _ => None,
    };
    let thrusts = check::thrust_limits_f64(
        facts.range_percent,
        facts.force_limit_percent,
        facts.cell_rating_g,
        facts.moving_mass_g,
        facts.propeller.weighed_mass_g,
    );
    Head {
        supply_voltage_mv: kept_mv,
        supply_setting_v: facts.supply_setting_v,
        supply_top_rpm,
        cell_rating_g: facts.cell_rating_g,
        throttle_max: throttle_max(facts, kept_mv),
        charger_current_ma,
        soft_limit_w,
        weighed_mass_g: facts.propeller.weighed_mass_g,
        range_thrust_g: thrusts.range_thrust_g,
        force_thrust_g: thrusts.force_thrust_g,
        range_push_g: thrusts.range_push_g,
        force_push_g: thrusts.force_push_g,
    }
}

/// **The throttle ceiling at the kept voltage**, worked as the board works it at an arming: the
/// speed cap the top × 1.03 in `f32` rounded up (`supply::rounded_speed_cap_rpm`), V in `f32`, and
/// motor.rs's ceiling in `f32` (`supply::throttle_ceiling`), which the analyzer's check, working
/// in `f64`, allows a step for. 1999 with no speed cap, when no top is known, as motor.rs's
/// ceiling is without one, and at no voltage; `None` without the voltage, kv or the margin, or
/// with kv not above 0, as no ceiling can then be worked out -- the analyzer's `throttle_ceiling`.
fn throttle_max(facts: &Facts, kept_mv: Option<u64>) -> Option<u32> {
    // `as f32` narrows each `f64` to the `f32` the board held: config.json printed it from one.
    let speed_cap_rpm = match facts.sweep.top_rpm {
        Some(top_rpm) if top_rpm > 0.0 => {
            supply::rounded_speed_cap_rpm(top_rpm as f32 * SPEED_CAP_SHARE)
        }
        _ => 0,
    };
    // Without a speed cap motor.rs's ceiling is 1999, whatever the margin, kv and the voltage.
    if speed_cap_rpm == 0 {
        return Some(supply::throttle_ceiling(0.0, 0.0, 0.0, 0.0));
    }
    let (kept_mv, kv, margin) = match (kept_mv, facts.kv, facts.throttle_margin) {
        (Some(kept_mv), Some(kv), Some(margin)) => (kept_mv, kv, margin),
        _ => return None,
    };
    // motor.rs's V: the voltage at rest in mV, an `f32`, over 1000; at no voltage, 1999.
    let volts = kept_mv as f32 / 1000.0;
    if volts <= 0.0 {
        return Some(supply::throttle_ceiling(
            speed_cap_rpm as f32,
            margin as f32,
            kv as f32,
            volts,
        ));
    }
    // A kv that is not above 0 gives no ceiling that means anything.
    if kv <= 0.0 {
        return None;
    }
    Some(supply::throttle_ceiling(
        speed_cap_rpm as f32,
        margin as f32,
        kv as f32,
        volts,
    ))
}

// --- the base ------------------------------------------------------------------------------------

/// **Which base the deltas are against** (protocol.md, "The base"): the one the experiment's
/// config.json names, as the report at a run's end takes it; one named for this report, as
/// `report id=<id> base=<id>` names one; or none, `base=-`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    Recorded,
    Named(String),
    None,
}

/// **The id of the base to read**, if any: the one config.json names, or the one named, only when
/// it is an experiment's id (`files::is_experiment_id`) -- a text that is not one is never opened
/// as a path -- and never the experiment's own id, as an experiment is not its own base. Its own
/// id in any case of its letters, too: the card's FAT tells no case apart, so that
/// `..._P08A` opens the folder `..._p08a`.
pub fn base_id(base: &Base, facts: &Facts) -> Option<String> {
    let id = match base {
        Base::Recorded => match &facts.base {
            Some(id) => id,
            None => return None,
        },
        Base::Named(id) => id,
        Base::None => return None,
    };
    if !files::is_experiment_id(id) {
        return None;
    }
    // `eq_ignore_ascii_case` compares two texts with A to Z taken as a to z, as FAT does; an
    // experiment's id is ASCII alone.
    match &facts.id {
        Some(own) if own.eq_ignore_ascii_case(id) => return None,
        _ => {}
    }
    Some(id.clone())
}

// --- the zero line -------------------------------------------------------------------------------

/// **A dwell as results.json writes it** (protocol.md, "The report"; the analyzer's
/// `results_dwell_rows`): its keys and flags as points.csv printed them, its speed, power and
/// levels as printed, and thrust and the power less idle from the zero line, else as printed;
/// g/W from the zero line alone.
#[derive(Clone, Debug, PartialEq)]
pub struct Dwell {
    pub sweep: Option<u32>,
    pub attempt: Option<u32>,
    pub leg: Option<Leg>,
    pub index: Option<u32>,
    pub target_rpm: Option<f64>,
    pub rpm: Option<f64>,
    pub thrust_g: Option<f64>,
    pub power_w: Option<f64>,
    pub power_less_idle_w: Option<f64>,
    /// Each microphone's level, in `Position::ALL`'s order.
    pub sound_dba: [Option<f64>; 3],
    /// **Thrust per watt**, g/W: the zero line's thrust over the zero line's power less the ESC's
    /// idle draw (readme.md, "Comparing propellers"), only where both exist and that power is
    /// above 0.
    pub grams_per_watt: Option<f64>,
    pub flags: Flags,
    pub flags_text: String,
}

impl Dwell {
    /// **The dwell's value of a quantity**, as the settled points and the deltas take it.
    pub fn value(&self, quantity: Quantity) -> Option<f64> {
        match quantity {
            Quantity::Thrust => self.thrust_g,
            Quantity::Power => self.power_w,
            Quantity::PowerLessIdle => self.power_less_idle_w,
            Quantity::Sound(position) => self.sound_dba[position.index()],
        }
    }

    /// **Whether it is a settled dwell** (protocol.md, "The base"; the analyzer's `is_settled`):
    /// on the up or the down leg, with a target, and flagged neither `unsettled` nor `aborted`. A
    /// stopped attempt's completed dwells were measured, and count.
    pub fn is_settled(&self) -> bool {
        match (self.leg, self.target_rpm) {
            (Some(_), Some(_)) => {
                !self.flags.contains(Flag::Unsettled) && !self.flags.contains(Flag::Aborted)
            }
            _ => false,
        }
    }
}

/// **The zero line** (protocol.md, "Steps"; the analyzer's `zero_line`): a dwell's thrust and the
/// ESC's idle draw reckoned from the zeros either side of it, interpolated at the windows' middles,
/// `(start_us + end_us) ÷ 2`. points.csv's own `thrust_g` and `power_less_idle_w` are reckoned from
/// the last zero alone, as each row is written at once so that a reset loses none (types.rs,
/// `ZeroReading`), and serve only where the line gives nothing.
///
/// **Zeros are paired with a dwell in file order**: its zero before is the last zero row with a
/// window above it; its zero after the first zero row with a window below it, taken only when it
/// is of the dwell's sweep and attempt, so that no line runs across a stop. Without a zero after,
/// the zero before's value holds; with no zero before, there is none. A zero whose cell mean or
/// current is empty is taken as the analyzer's `at_middle` takes it: an empty zero before gives
/// none, an empty zero after the zero before's value.
///
/// **It holds the dwells since the last zero**, which wait for the next: [`ZeroLine::push`] hands
/// them out, finished, when a zero after them comes, and [`ZeroLine::finish`] the last ones. A
/// segment is held once: its dwells are finished where they lie and their list is handed out
/// whole, so the line never holds a segment beside its copy. Room for a whole leg,
/// [`MOST_POINTS_IN_A_LEG`] and one, is set aside at a segment's first dwell, so that the list
/// never grows by doubling, which would hold the old room beside the new while it moves. A
/// damaged file with more dwells between two zeros than `HELD_MOST` has its oldest handed out
/// with no zero after, so that no file, however long, is held whole.
#[derive(Clone, Debug)]
pub struct ZeroLine {
    /// `counts_per_gram` when it is usable: set, not 0, finite.
    counts_per_gram: Option<f64>,
    /// The last zero with a window: the zero before of every dwell held.
    before: Option<Zero>,
    /// The dwells since it, in file order, as results.json will write them ...
    held: Vec<Dwell>,
    /// ... and beside each, in the same order, the numbers the line reckons it from.
    numbers: Vec<Reckoned>,
}

/// **The most dwells held between two zeros**: twice a leg's most and one, more than any file the
/// board writes holds -- a leg's dwells, or a stopped attempt's.
const HELD_MOST: usize = 2 * (MOST_POINTS_IN_A_LEG + 1);

/// **A zero row with a window**, as the line needs it.
#[derive(Clone, Copy, Debug)]
struct Zero {
    middle_us: f64,
    cell_mean: Option<f64>,
    current_a: Option<f64>,
    sweep: Option<u32>,
    attempt: Option<u32>,
}

/// **What a held dwell's line is reckoned from**: its window's middle, its cell's mean, its
/// voltage.
#[derive(Clone, Copy, Debug)]
struct Reckoned {
    middle_us: Option<f64>,
    cell_mean: Option<f64>,
    supply_v: Option<f64>,
}

impl ZeroLine {
    /// **A zero line with `counts_per_gram`**, config.json's: none, 0 or not finite gives no
    /// thrust, as no calibration does.
    pub fn new(counts_per_gram: Option<f64>) -> ZeroLine {
        let counts_per_gram = match counts_per_gram {
            Some(counts_per_gram) if counts_per_gram != 0.0 && counts_per_gram.is_finite() => {
                Some(counts_per_gram)
            }
            _ => None,
        };
        ZeroLine {
            counts_per_gram,
            before: None,
            held: Vec::new(),
            numbers: Vec::new(),
        }
    }

    /// **The next row of points.csv, in file order.** A dwell is held; a zero with a window
    /// finishes every dwell held, as their zero after when it is of their sweep and attempt, and
    /// is then the zero before of those to come; the finished dwells are added to `out`, in file
    /// order -- when `out` is empty, as the writer leaves it, the held list itself becomes `out`.
    /// Any other row is not the line's.
    pub fn push(&mut self, row: &Row, out: &mut Vec<Dwell>) {
        let kind = match row.kind {
            Some(kind) => kind,
            None => return,
        };
        if kind == RowKind::Dwell {
            self.hold(row, out);
            return;
        }
        if !kind.is_zero() {
            return;
        }
        // A zero without a window is no point of the line.
        let middle_us = match row.middle_us() {
            Some(middle_us) => middle_us,
            None => return,
        };
        let zero = Zero {
            middle_us,
            cell_mean: row.cell_mean,
            current_a: row.current_a,
            sweep: row.sweep,
            attempt: row.attempt,
        };
        self.release(Some(&zero), out);
        self.before = Some(zero);
    }

    /// **The dwells still held, finished** with no zero after, as after the last zero of a cut
    /// experiment: each keeps its zero before's value. The line is then empty, its room given
    /// back.
    pub fn finish(&mut self, out: &mut Vec<Dwell>) {
        self.release(None, out);
        self.held = Vec::new();
        self.numbers = Vec::new();
    }

    /// **A dwell's row held** for its zero after: as results.json will write it, with points.csv's
    /// own thrust and power less idle until the line gives its own.
    fn hold(&mut self, row: &Row, out: &mut Vec<Dwell>) {
        // Room for a leg, set aside once at a segment's first dwell: `reserve_exact` asks for no
        // more than that.
        if self.held.capacity() == 0 {
            self.held.reserve_exact(MOST_POINTS_IN_A_LEG + 1);
        }
        if self.numbers.capacity() == 0 {
            self.numbers.reserve_exact(MOST_POINTS_IN_A_LEG + 1);
        }
        // A damaged file: the oldest held dwell out at once, its zero before's value kept.
        if self.held.len() >= HELD_MOST {
            let mut oldest = self.held.remove(0);
            let reckoned = self.numbers.remove(0);
            finish_dwell(
                &mut oldest,
                &reckoned,
                self.before.as_ref(),
                None,
                self.counts_per_gram,
            );
            out.push(oldest);
        }
        self.held.push(Dwell {
            sweep: row.sweep,
            attempt: row.attempt,
            leg: row.leg,
            index: row.index,
            target_rpm: row.target_rpm,
            rpm: row.rpm,
            thrust_g: row.thrust_g,
            power_w: row.power_w,
            power_less_idle_w: row.power_less_idle_w,
            sound_dba: row.sound_dba,
            grams_per_watt: None,
            flags: row.flags,
            flags_text: row.flags_text.clone(),
        });
        self.numbers.push(Reckoned {
            middle_us: row.middle_us(),
            cell_mean: row.cell_mean,
            supply_v: row.supply_v,
        });
    }

    /// **Every dwell held, finished against `after`**, handed to `out`.
    fn release(&mut self, after: Option<&Zero>, out: &mut Vec<Dwell>) {
        // Each dwell finished where it lies: `iter_mut` lends each in turn to change, and `zip`
        // walks its numbers beside it.
        for (dwell, reckoned) in self.held.iter_mut().zip(self.numbers.iter()) {
            finish_dwell(
                dwell,
                reckoned,
                self.before.as_ref(),
                after,
                self.counts_per_gram,
            );
        }
        self.numbers.clear();
        // **Handed out whole**: with `out` empty, the two lists trade places (`mem::swap`), so
        // the segment is never held twice; else its dwells are moved onto the end of `out`.
        match out.is_empty() {
            true => std::mem::swap(out, &mut self.held),
            false => out.append(&mut self.held),
        }
    }
}

/// **A held dwell given its zero line**: thrust and the power less idle from the line where it
/// gives them, else as points.csv printed them; g/W from the line alone.
fn finish_dwell(
    dwell: &mut Dwell,
    reckoned: &Reckoned,
    before: Option<&Zero>,
    after: Option<&Zero>,
    counts_per_gram: Option<f64>,
) {
    // A dwell without a window lies nowhere on the line: points.csv's numbers, and no g/W.
    let middle_us = match reckoned.middle_us {
        Some(middle_us) => middle_us,
        None => return,
    };
    // The zero after counts only when it is of the dwell's own sweep and attempt.
    let after = match after {
        Some(zero) if zero.sweep == dwell.sweep && zero.attempt == dwell.attempt => Some(zero),
        _ => None,
    };
    let zero_cell = at_middle(middle_us, before, after, zero_cell_mean);
    let idle_a = at_middle(middle_us, before, after, zero_current_a);
    let thrust_line_g = match (reckoned.cell_mean, zero_cell, counts_per_gram) {
        (Some(cell_mean), Some(zero_cell), Some(counts_per_gram)) => {
            Some((zero_cell - cell_mean) / counts_per_gram)
        }
        _ => None,
    };
    let less_idle_line_w = match (dwell.power_w, reckoned.supply_v, idle_a) {
        (Some(power_w), Some(supply_v), Some(idle_a)) => Some(power_w - supply_v * idle_a),
        _ => None,
    };
    if let Some(thrust_g) = thrust_line_g {
        dwell.thrust_g = Some(thrust_g);
    }
    if let Some(less_idle_w) = less_idle_line_w {
        dwell.power_less_idle_w = Some(less_idle_w);
    }
    dwell.grams_per_watt = match (thrust_line_g, less_idle_line_w) {
        (Some(thrust_g), Some(less_idle_w)) if less_idle_w > 0.0 => Some(thrust_g / less_idle_w),
        _ => None,
    };
}

/// A zero's cell mean, for [`at_middle`].
fn zero_cell_mean(zero: &Zero) -> Option<f64> {
    zero.cell_mean
}

/// A zero's current, for [`at_middle`].
fn zero_current_a(zero: &Zero) -> Option<f64> {
    zero.current_a
}

/// **The line's value at a dwell's middle**, the analyzer's `at_middle`: none without a zero
/// before or its value; the zero before's alone without a zero after or its value; else straight
/// between the two, `first + (second - first) × share`. `value_of` is a function passed in as a
/// value, which picks the number of a zero.
fn at_middle(
    middle_us: f64,
    before: Option<&Zero>,
    after: Option<&Zero>,
    value_of: fn(&Zero) -> Option<f64>,
) -> Option<f64> {
    let before = match before {
        Some(before) => before,
        None => return None,
    };
    let first = match value_of(before) {
        Some(first) => first,
        None => return None,
    };
    let after = match after {
        Some(after) => after,
        None => return Some(first),
    };
    let second = match value_of(after) {
        Some(second) => second,
        None => return Some(first),
    };
    // Two zeros at one middle hold no line between them: the zero before's value.
    if after.middle_us == before.middle_us {
        return Some(first);
    }
    let share = (middle_us - before.middle_us) / (after.middle_us - before.middle_us);
    Some(first + (second - first) * share)
}

// --- the settled points and their ranges ---------------------------------------------------------

/// **A settled point of one quantity** (protocol.md, "The base"; the analyzer's `settled_points`):
/// a target, the mean speed of its settled dwells that have the quantity, and their mean value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettledPoint {
    pub target_rpm: f64,
    pub rpm: f64,
    pub value: f64,
}

/// **A settled point's range across the sweeps** (protocol.md, "Analysis", Deltas; the analyzer's
/// `settled_ranges`): each sweep's value at the target is the mean of that sweep's settled dwells
/// there, its legs and attempts pooled; `low` and `high` are the least and the greatest of those,
/// given only when two or more sweeps have one. `sweeps` counts the sweeps with a value, `dwells`
/// the settled dwells pooled.
///
/// **Sweeps out of order** leave `low`, `high` and `sweeps` all `None`: a dwell of a sweep already
/// finished is pooled with the running sweep's, so neither the sweeps' values nor how many sweeps
/// have one is known; `dwells` still counts every settled dwell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub sweeps: Option<u32>,
    pub dwells: u32,
}

/// **The sums of every settled target** (protocol.md, "Analysis", Deltas; "The base"): legs,
/// sweeps and attempts pooled, each quantity with its own mean speed over the dwells that have it,
/// and the running sweep's values beside the finished sweeps' least and greatest.
///
/// **Each target's sums live in a box of their own** (`Box`, one allocation on the heap): the list
/// of targets grows by a pointer each, never moving the sums themselves, so it never holds two
/// copies of them while it grows. A list of the sums themselves would double its room as it
/// grows, to 256 targets' worth past 128, about 90 KB, and hold the old room beside the new while
/// it moves them: more than the board has to spare.
#[derive(Clone, Debug, Default)]
pub struct Settled {
    // Clippy would have the sums kept in the list itself; the boxes are on purpose, as above.
    #[allow(clippy::vec_box)]
    targets: Vec<Box<TargetSums>>,
    /// The sweep whose values are running; `None` before the first settled dwell.
    sweep: Option<u32>,
    /// Set once a settled dwell came out of order, or without its sweep: no range is then known.
    disorder: bool,
    /// Settled dwells at targets past [`TARGETS_MOST`], left out.
    left_out: u32,
}

/// **One target's sums**, each quantity's in [`Quantity::ALL`]'s order. The targets are kept in
/// the order their first settled dwells came, which breaks a tie in the mean speed.
#[derive(Clone, Debug)]
struct TargetSums {
    target_rpm: f64,
    quantities: [Sums; 6],
}

/// **One quantity's sums at a target**: 48 bytes, the running sweep's count and the finished
/// sweeps' in 16 bits each, as no sweep has more than its two legs' dwells at a target, nor an
/// experiment ten sweeps -- counted without passing the most a `u16` holds, whatever a file says.
#[derive(Clone, Copy, Debug, Default)]
struct Sums {
    /// Pooled: the speeds and the values of the settled dwells that have the quantity.
    speed_sum: f64,
    value_sum: f64,
    /// The running sweep's values.
    sweep_sum: f64,
    /// The finished sweeps' least and greatest mean, while `sweeps` is above 0.
    low: f64,
    high: f64,
    count: u32,
    sweep_count: u16,
    /// The finished sweeps with a value here.
    sweeps: u16,
}

impl Sums {
    /// One settled dwell's speed and value. `saturating_add` stops at a number's most rather
    /// than wrapping round.
    fn add(&mut self, speed: f64, value: f64) {
        self.count = self.count.saturating_add(1);
        self.speed_sum += speed;
        self.value_sum += value;
        self.sweep_count = self.sweep_count.saturating_add(1);
        self.sweep_sum += value;
    }

    /// **The running sweep's mean, folded into the least and the greatest** as its sweep ends.
    fn finish_sweep(&mut self) {
        if self.sweep_count == 0 {
            return;
        }
        let mean = self.sweep_sum / self.sweep_count as f64;
        match self.sweeps {
            0 => {
                self.low = mean;
                self.high = mean;
            }
            _ => {
                if mean < self.low {
                    self.low = mean;
                }
                if mean > self.high {
                    self.high = mean;
                }
            }
        }
        self.sweeps = self.sweeps.saturating_add(1);
        self.sweep_count = 0;
        self.sweep_sum = 0.0;
    }
}

impl Settled {
    /// No dwell yet.
    pub fn new() -> Settled {
        Settled::default()
    }

    /// **A finished dwell, in file order**: pooled into its target's sums when it is settled
    /// ([`Dwell::is_settled`]), each quantity it has with its speed; anything else passed over.
    pub fn add(&mut self, dwell: &Dwell) {
        if !dwell.is_settled() {
            return;
        }
        let (target_rpm, speed) = match (dwell.target_rpm, dwell.rpm) {
            (Some(target_rpm), speed) => (target_rpm, speed),
            (None, _) => return,
        };
        // **The sweeps in order**: a later sweep finishes the running one's values; an earlier
        // one, or none, leaves no range that can be known.
        match (self.sweep, dwell.sweep) {
            (_, None) => self.disorder = true,
            (None, Some(sweep)) => self.sweep = Some(sweep),
            (Some(running), Some(sweep)) if sweep == running => {}
            (Some(running), Some(sweep)) if sweep > running => {
                for target in self.targets.iter_mut() {
                    for sums in target.quantities.iter_mut() {
                        sums.finish_sweep();
                    }
                }
                self.sweep = Some(sweep);
            }
            (Some(_), Some(_)) => self.disorder = true,
        }
        let place = match self.place_of(target_rpm) {
            Some(place) => place,
            None if self.targets.len() < TARGETS_MOST => {
                self.targets.push(Box::new(TargetSums {
                    target_rpm,
                    quantities: [Sums::default(); 6],
                }));
                self.targets.len() - 1
            }
            None => {
                self.left_out += 1;
                return;
            }
        };
        // Each quantity takes the dwells that have both a speed and its value.
        let speed = match speed {
            Some(speed) => speed,
            None => return,
        };
        for quantity in Quantity::ALL {
            if let Some(value) = dwell.value(quantity) {
                self.targets[place].quantities[quantity.index()].add(speed, value);
            }
        }
    }

    /// **One quantity's settled points**, sorted by their mean speed, a tie in the order the
    /// targets first came, as the analyzer's stable sort over its dict keeps them; a target with
    /// no dwell that has the quantity has no point.
    pub fn points(&self, quantity: Quantity) -> Vec<SettledPoint> {
        // Room for every target at once, so the list never grows while it is filled.
        let mut points = Vec::with_capacity(self.targets.len());
        for target in &self.targets {
            if let Some(point) = point_of(target, quantity) {
                points.push(point);
            }
        }
        sort_by_speed(&mut points);
        points
    }

    /// **Every quantity's settled points**, in [`Quantity::ALL`]'s order, each as
    /// [`Settled::points`] gives it; the sums given back as they are read. `self` is taken by
    /// value: the sums are used up, each target's box freed once its points are taken, so that
    /// the report never holds every target's sums beside every point -- the deltas need the
    /// points alone.
    pub fn into_points(self) -> [Vec<SettledPoint>; 6] {
        // `Default::default()` makes the array of six empty lists.
        let mut points: [Vec<SettledPoint>; 6] = Default::default();
        // `into_iter` hands each box over by value: dropped at the end of its turn of the loop.
        for target in self.targets.into_iter() {
            for quantity in Quantity::ALL {
                if let Some(point) = point_of(&target, quantity) {
                    points[quantity.index()].push(point);
                }
            }
        }
        for list in points.iter_mut() {
            sort_by_speed(list);
            // The room each list took growing, beyond its points, given back.
            list.shrink_to_fit();
        }
        points
    }

    /// **A target's range across the sweeps** for one quantity; `None` for a target with no
    /// settled dwell that has it. `low` and `high` are `None` with fewer than two sweeps; they and
    /// `sweeps` are `None` when the sweeps came out of order.
    pub fn range(&self, quantity: Quantity, target_rpm: f64) -> Option<Range> {
        let place = match self.place_of(target_rpm) {
            Some(place) => place,
            None => return None,
        };
        // A copy of the sums, its running sweep finished as the file's end finishes it.
        let mut sums = self.targets[place].quantities[quantity.index()];
        if sums.count == 0 {
            return None;
        }
        sums.finish_sweep();
        // Out of order, the finished sweeps counted are runs of sweeps in the file, not sweeps.
        let sweeps = match self.disorder {
            true => None,
            false => Some(sums.sweeps as u32),
        };
        let (low, high) = match (sums.sweeps >= 2, self.disorder) {
            (true, false) => (Some(sums.low), Some(sums.high)),
            _ => (None, None),
        };
        Some(Range {
            low,
            high,
            sweeps,
            dwells: sums.count,
        })
    }

    /// **Whether every settled dwell's sweep came in order**: else no range is known.
    pub fn in_order(&self) -> bool {
        !self.disorder
    }

    /// **The settled dwells left out**, at targets past [`TARGETS_MOST`].
    pub fn left_out(&self) -> u32 {
        self.left_out
    }

    /// The place of a target's sums, if it has them: a search kept as a `for` loop.
    fn place_of(&self, target_rpm: f64) -> Option<usize> {
        for (place, target) in self.targets.iter().enumerate() {
            if target.target_rpm == target_rpm {
                return Some(place);
            }
        }
        None
    }
}

/// **A target's settled point of one quantity**: the mean speed and the mean value of its settled
/// dwells that have it, `sum ÷ count` as the analyzer divides; none without one.
fn point_of(target: &TargetSums, quantity: Quantity) -> Option<SettledPoint> {
    let sums = &target.quantities[quantity.index()];
    match sums.count {
        0 => None,
        count => Some(SettledPoint {
            target_rpm: target.target_rpm,
            rpm: sums.speed_sum / count as f64,
            value: sums.value_sum / count as f64,
        }),
    }
}

/// **Points sorted by their mean speed**: `sort_by` is a stable sort, so points of one speed keep
/// the order the targets first came in. `partial_cmp` answers `None` only for a NaN, which no
/// mean here is: taken as equal.
fn sort_by_speed(points: &mut [SettledPoint]) {
    points.sort_by(|first, second| match first.rpm.partial_cmp(&second.rpm) {
        Some(ordering) => ordering,
        None => std::cmp::Ordering::Equal,
    });
}

// --- the deltas ----------------------------------------------------------------------------------

/// **The base's value at a speed** (protocol.md, "The base"), line for line the analyzer's
/// `interpolated`: none outside the base's settled range, as nothing is extrapolated; straight
/// between the first pair of its points that holds the speed, both ends of a pair included, `below
/// + share × (above - below)`; a pair at one speed gives the lower's value; a base of one point
/// answers only at its own speed. `points` are sorted by speed, as [`Settled::points`] gives them.
pub fn interpolated(points: &[SettledPoint], rpm: f64) -> Option<f64> {
    // `first` and `last` lend the slice's ends, `None` for an empty one.
    let (first, last) = match (points.first(), points.last()) {
        (Some(first), Some(last)) => (first, last),
        _ => return None,
    };
    if rpm < first.rpm || rpm > last.rpm {
        return None;
    }
    // `windows(2)` hands out each pair of neighbours in turn: [0, 1], [1, 2], ...
    for pair in points.windows(2) {
        let (below, above) = (&pair[0], &pair[1]);
        if below.rpm <= rpm && rpm <= above.rpm {
            if above.rpm == below.rpm {
                return Some(below.value);
            }
            let share = (rpm - below.rpm) / (above.rpm - below.rpm);
            return Some(below.value + share * (above.value - below.value));
        }
    }
    // A base of one point: the speed can only be that point's.
    Some(first.value)
}

/// **A settled point against the base** (protocol.md, "The base"; the analyzer's `base_deltas`):
/// the base's value at the point's mean speed, the difference, and for thrust and the powers the
/// difference as a percentage of the base's magnitude, 100 × (value − base) ÷ |base|, none at a
/// base value of 0. No base value outside the base's range: [`Delta::note`] says `no_base`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delta {
    pub target_rpm: f64,
    pub rpm: f64,
    pub quantity: Quantity,
    pub value: f64,
    pub base_value: Option<f64>,
    pub delta: Option<f64>,
    pub delta_percent: Option<f64>,
}

impl Delta {
    /// **The row's note**: `no_base` where the point is outside the base's range, else nothing.
    pub fn note(&self) -> &'static str {
        match self.base_value {
            Some(_) => "",
            None => "no_base",
        }
    }
}

/// **Every quantity's deltas, in results.json's order**: sorted by the point's mean speed, then
/// by quantity in [`Quantity::ALL`]'s order, as the analyzer sorts its rows. An *iterator* that
/// merges the six lists of points as it goes, so the rows are never all held at once: each call
/// of `next` gives the row of the lowest speed left.
#[derive(Clone, Debug)]
pub struct Deltas<'a> {
    points: &'a [Vec<SettledPoint>; 6],
    base: &'a [Vec<SettledPoint>; 6],
    /// Each quantity's next point.
    next: [usize; 6],
}

/// **The deltas of an experiment's settled points against its base's**, each quantity's list in
/// [`Quantity::ALL`]'s order, each sorted by speed ([`Settled::points`]).
pub fn deltas<'a>(
    points: &'a [Vec<SettledPoint>; 6],
    base: &'a [Vec<SettledPoint>; 6],
) -> Deltas<'a> {
    Deltas {
        points,
        base,
        next: [0; 6],
    }
}

// `Iterator` is the standard trait a `for` loop walks: `next` hands out one row at a time, and
// `None` ends it.
impl Iterator for Deltas<'_> {
    type Item = Delta;

    fn next(&mut self) -> Option<Delta> {
        // The quantity whose next point has the lowest speed; on a tie, the first quantity.
        let mut chosen: Option<(usize, f64)> = None;
        for (place, points) in self.points.iter().enumerate() {
            let point = match points.get(self.next[place]) {
                Some(point) => point,
                None => continue,
            };
            chosen = match chosen {
                Some((_, rpm)) if rpm <= point.rpm => chosen,
                _ => Some((place, point.rpm)),
            };
        }
        let place = match chosen {
            Some((place, _)) => place,
            None => return None,
        };
        let point = self.points[place][self.next[place]];
        self.next[place] += 1;
        let quantity = Quantity::ALL[place];
        let base_value = interpolated(&self.base[place], point.rpm);
        let (delta, delta_percent) = match base_value {
            Some(base_value) => {
                let percent = match quantity.takes_percent() && base_value != 0.0 {
                    true => Some(100.0 * (point.value - base_value) / base_value.abs()),
                    false => None,
                };
                (Some(point.value - base_value), percent)
            }
            None => (None, None),
        };
        Some(Delta {
            target_rpm: point.target_rpm,
            rpm: point.rpm,
            quantity,
            value: point.value,
            base_value,
            delta,
            delta_percent,
        })
    }
}

// --- the room ------------------------------------------------------------------------------------

/// **One microphone's room** (protocol.md, "Steps", the silence after; the analyzer's
/// `room_floor`): its level in the silence and in the silence after, the room's floor -- their
/// energy mean, or the one level alone -- and, with both, after less before and whether that is
/// strictly over 3 dB either way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomPosition {
    pub position: Position,
    pub before_dba: Option<f64>,
    pub after_dba: Option<f64>,
    pub floor_dba: f64,
    pub change_db: Option<f64>,
    pub changed: Option<bool>,
}

/// **The room over the experiment**: how many of the two silences points.csv has, each
/// microphone with a level in either, and those whose room changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub silences: u32,
    pub positions: Vec<RoomPosition>,
    pub changed: Vec<Position>,
}

/// **The room from the two silences' levels**, in `Position::ALL`'s order: the first `silence`
/// row with a window, and the last `silence_after` row with a window, as a retry records again a
/// silence after a reset lost; either `None` when points.csv has none. A microphone with a level in
/// neither is left out; one with a level in one silence alone has that level as its floor
/// (`window::energy_mean_db` of the one), and no change.
pub fn room(before: Option<&[Option<f64>; 3]>, after: Option<&[Option<f64>; 3]>) -> Room {
    let mut silences = 0;
    if before.is_some() {
        silences += 1;
    }
    if after.is_some() {
        silences += 1;
    }
    let mut positions = Vec::new();
    let mut changed = Vec::new();
    for position in Position::ALL {
        let before_dba = match before {
            Some(levels) => levels[position.index()],
            None => None,
        };
        let after_dba = match after {
            Some(levels) => levels[position.index()],
            None => None,
        };
        let levels: Vec<f64> = match (before_dba, after_dba) {
            (Some(before_dba), Some(after_dba)) => vec![before_dba, after_dba],
            (Some(level), None) | (None, Some(level)) => vec![level],
            (None, None) => continue,
        };
        // One level or two always have an energy mean; the `None` arm only completes the match.
        let floor_dba = match window::energy_mean_db(&levels) {
            Some(floor_dba) => floor_dba,
            None => continue,
        };
        let (change_db, position_changed) = match (before_dba, after_dba) {
            (Some(before_dba), Some(after_dba)) => {
                let change_db = after_dba - before_dba;
                // Strictly more: exactly 3 dB is not a change.
                (
                    Some(change_db),
                    Some(change_db.abs() > window::ROOM_CHANGE_DB),
                )
            }
            _ => (None, None),
        };
        if position_changed == Some(true) {
            changed.push(position);
        }
        positions.push(RoomPosition {
            position,
            before_dba,
            after_dba,
            floor_dba,
            change_db,
            changed: position_changed,
        });
    }
    Room {
        silences,
        positions,
        changed,
    }
}

// --- the zeros -----------------------------------------------------------------------------------

/// **How far apart a sweep's zeros were** (protocol.md, "Steps"; the analyzer's `zero_spreads`): at
/// its zero after, the greatest less the least of its zero cell means, ÷ |`counts_per_gram`|, in
/// g; `None` when no zero of the sweep has a cell mean, which drifted nowhere. `drift` is a spread
/// strictly over 0.1 g ([`window::ZERO_DRIFT_G`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZeroSpread {
    pub sweep: Option<u32>,
    pub attempt: Option<u32>,
    pub spread_g: Option<f64>,
    pub drift: bool,
}

/// **The zeros' spreads, fed row by row**: zero rows with a window only, the list begun again at
/// a zero before and at each zero after, which both ends one sweep's list and begins the next's.
/// Without a usable `counts_per_gram` there is no entry at all, as no spread in grams can be
/// made. The first 64 are kept, more than any file the board writes has, the rest counted.
#[derive(Clone, Debug)]
pub struct ZeroSpreads {
    counts_per_gram: Option<f64>,
    /// The least and the greatest cell mean of the running list.
    lowest: Option<f64>,
    highest: Option<f64>,
    spreads: Vec<ZeroSpread>,
    /// The spreads past the 64 kept.
    left_out: u32,
}

impl ZeroSpreads {
    /// **None yet**, with config.json's `counts_per_gram`: none, 0 or not finite gives no entry.
    pub fn new(counts_per_gram: Option<f64>) -> ZeroSpreads {
        let counts_per_gram = match counts_per_gram {
            Some(counts_per_gram) if counts_per_gram != 0.0 && counts_per_gram.is_finite() => {
                Some(counts_per_gram)
            }
            _ => None,
        };
        ZeroSpreads {
            counts_per_gram,
            lowest: None,
            highest: None,
            spreads: Vec::new(),
            left_out: 0,
        }
    }

    /// **The next row of points.csv**: a zero with a window joins its sweep's list, and a zero
    /// after gives the sweep's spread.
    pub fn push(&mut self, row: &Row) {
        let counts_per_gram = match self.counts_per_gram {
            Some(counts_per_gram) => counts_per_gram,
            None => return,
        };
        let kind = match row.kind {
            Some(kind) if kind.is_zero() => kind,
            _ => return,
        };
        if row.window().is_none() {
            return;
        }
        if kind == RowKind::ZeroBefore {
            self.lowest = None;
            self.highest = None;
        }
        if let Some(cell_mean) = row.cell_mean {
            self.include(cell_mean);
        }
        if kind != RowKind::ZeroAfter {
            return;
        }
        let spread_g = match (self.lowest, self.highest) {
            (Some(lowest), Some(highest)) => Some((highest - lowest) / counts_per_gram.abs()),
            _ => None,
        };
        let drift = match spread_g {
            Some(spread_g) => spread_g > window::ZERO_DRIFT_G,
            None => false,
        };
        match self.spreads.len() < LISTED_MOST {
            true => self.spreads.push(ZeroSpread {
                sweep: row.sweep,
                attempt: row.attempt,
                spread_g,
                drift,
            }),
            false => self.left_out += 1,
        }
        // The zero after begins the next sweep's list, as the next sweep starts from it.
        self.lowest = row.cell_mean;
        self.highest = row.cell_mean;
    }

    /// **The spreads so far**, one for each zero after, in file order, the first 64.
    pub fn spreads(&self) -> &[ZeroSpread] {
        &self.spreads
    }

    /// **The spreads past the first 64**, counted, not kept.
    pub fn left_out(&self) -> u32 {
        self.left_out
    }

    /// A cell mean into the running least and greatest.
    fn include(&mut self, cell_mean: f64) {
        self.lowest = match self.lowest {
            Some(lowest) if lowest <= cell_mean => Some(lowest),
            _ => Some(cell_mean),
        };
        self.highest = match self.highest {
            Some(highest) if highest >= cell_mean => Some(highest),
            _ => Some(cell_mean),
        };
    }
}

/// **The zeros' spreads of rows held whole**, in file order, as [`ZeroSpreads`] gives them fed row
/// by row: for a caller that has the rows, where the report, which never holds them, feeds them as
/// they are read.
pub fn zero_spreads(rows: &[Row], counts_per_gram: Option<f64>) -> Vec<ZeroSpread> {
    let mut spreads = ZeroSpreads::new(counts_per_gram);
    for row in rows {
        spreads.push(row);
    }
    spreads.spreads
}

// --- the rows a leg turned at --------------------------------------------------------------------

/// **A row a leg turned at** (protocol.md, "The range rule"; the analyzer's `results_flagged`): one
/// entry for each `in_range` or `near_power` among its flags, as printed, with the row's place.
/// A zero row carries `in_range` when the leg turned outside a dwell, on a ramp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flagged {
    pub flag: Flag,
    pub kind: RowKind,
    pub sweep: Option<u32>,
    pub attempt: Option<u32>,
    pub leg: Option<Leg>,
    pub index: Option<u32>,
    pub target_rpm: Option<f64>,
}

/// **The entries a row adds to `flagged`**, into `out`, in the order its flags were printed; none
/// for a row of a kind points.csv never holds.
pub fn flagged(row: &Row, out: &mut Vec<Flagged>) {
    let kind = match row.kind {
        Some(kind) => kind,
        None => return,
    };
    for word in row.flags_text.split(';') {
        let flag = match Flag::from_word(word) {
            Some(Flag::InRange) => Flag::InRange,
            Some(Flag::NearPower) => Flag::NearPower,
            _ => continue,
        };
        out.push(Flagged {
            flag,
            kind,
            sweep: row.sweep,
            attempt: row.attempt,
            leg: row.leg,
            index: row.index,
            target_rpm: row.target_rpm,
        });
    }
}

// --- writing results.json ------------------------------------------------------------------------

/// **One experiment's files as the report reads them**: its id, the folder's name; its
/// config.json's facts, or why the file could not be read, which `notes` then says; its points.csv,
/// any reader of lines (`BufRead`, the standard trait of a reader with a buffer, which a file
/// behind a `BufReader` is, and a slice of bytes too); and, for the experiment reported, the base
/// it is reported against -- a base's own `Source` leaves it `Base::None`.
pub struct Source<R> {
    pub id: String,
    pub facts: Result<Facts, String>,
    pub points: R,
    pub base: Base,
}

/// **Whose points.csv**: the experiment's, or its base's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Experiment,
    Base,
}

/// **Why no results.json could be written.**
#[derive(Debug)]
pub enum Problem {
    /// A points.csv could not be read: whose, and the error, for a `card_error` with its path.
    Read(Side, io::Error),
    /// The experiment's points.csv has no header the report can read: `points.csv lacks the
    /// column kind`, for a refusal in those words.
    Header(String),
    /// results.json could not be written.
    Write(io::Error),
}

impl Problem {
    /// **The problem in words**, for a reply's `text=` or a tool's message.
    pub fn words(&self) -> String {
        match self {
            Problem::Read(Side::Experiment, error) => {
                format!("points.csv could not be read: {error}")
            }
            Problem::Read(Side::Base, error) => {
                format!("the base's points.csv could not be read: {error}")
            }
            Problem::Header(why) => why.clone(),
            Problem::Write(error) => format!("results.json could not be written: {error}"),
        }
    }
}

/// **What [`write()`] wrote**: its counts, for the reply and the event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The rows of `dwells` and of `base.dwells`.
    pub dwells: u32,
    pub base_dwells: u32,
    /// The rows of `points`, every quantity's, and of `deltas`.
    pub points: u32,
    pub deltas: u32,
    /// The notes.
    pub notes: u32,
    /// The base the deltas are against, when it was found; and the one named that was not.
    pub base: Option<String>,
    pub base_missing: Option<String>,
    /// **The base named that was not read**, the notes saying why: one on the card whose
    /// points.csv has no header the report can read, or a recorded text that is not an
    /// experiment's id, never opened, as it is.
    pub base_unread: Option<String>,
    /// results.json's length.
    pub bytes: u64,
}

/// **results.json, written to `out`** from the experiment's files and its base's, as they are
/// read (protocol.md, "The report"; the module's comment says how).
///
/// `experiment.base` says which base: `Recorded`, the one its config.json names, is found when
/// `base` holds it; `Named`, a base named for this report, likewise -- a named base not on the card
/// is the caller's `not_found`, before anything is written; `None` is none. A recorded base that
/// is missing gives a report without deltas, `base.found` false, as does a recorded text that is
/// not an experiment's id, which is never opened. `made` is when, ISO 8601, `None` for no clock;
/// `made_by` the firmware's version, or `host`.
///
/// Refused before a byte is written when the experiment's points.csv has no header the report can
/// read ([`Problem::Header`]); a base whose header cannot be read is not found instead, with a
/// note, and named in [`Written::base_unread`], as a text that is not an id is. `W: Write` is any
/// writer of bytes: the board's file behind a `BufWriter`, a `Vec<u8>` in a test,
/// `std::io::sink()` that keeps nothing.
pub fn write<W: Write, R: BufRead, S: BufRead>(
    out: W,
    experiment: Source<R>,
    base: Option<Source<S>>,
    made: Option<&str>,
    made_by: &str,
) -> Result<Written, Problem> {
    let mut notes = Notes::new();
    // A struct taken apart into its fields, each its own variable from here.
    let Source {
        id: folder_id,
        facts: read_facts,
        points: experiment_points,
        base: wanted,
    } = experiment;

    // The experiment's header first: a points.csv the report cannot read is refused before
    // anything is written.
    let mut experiment_lines = Lines::new(experiment_points);
    let experiment_header = match experiment_lines.next() {
        Ok(Some(line)) => match Header::read(line) {
            Ok(header) => header,
            Err(why) => return Err(Problem::Header(why)),
        },
        Ok(None) => {
            return Err(Problem::Header(
                "points.csv has no whole line, not even its header".to_string(),
            ))
        }
        Err(error) => return Err(Problem::Read(Side::Experiment, error)),
    };
    // Whether config.json was read, so that what it lacks is said once, as it is unreadable.
    let (facts, config_read) = match read_facts {
        Ok(facts) => (facts, true),
        Err(why) => {
            notes.add(why);
            (nothing_known(), false)
        }
    };
    // The experiment's own id, never its own base: config.json's, else its folder's, as the
    // analyzer names an experiment.
    let own_id = match &facts.id {
        Some(id) if !id.is_empty() => id.clone(),
        _ => folder_id,
    };

    // **The base**: which one results.json names, and whether it is read.
    let (named, source) = match &wanted {
        Base::Recorded => match &facts.base {
            Some(id) if !id.is_empty() && *id != own_id => (Some(id.clone()), "config.json"),
            Some(id) if *id == own_id => {
                notes.add("config.json names the experiment itself as its base: none".to_string());
                (None, "config.json")
            }
            _ => (None, "config.json"),
        },
        Base::Named(id) if *id != own_id => (Some(id.clone()), "command"),
        Base::Named(_) | Base::None => (None, "command"),
    };
    // A base named but not read, for the event's words: a text that is not an id, here, or a
    // points.csv whose header cannot be read, below.
    let mut base_unread = None;
    let wanted_id = match &named {
        Some(id) if files::is_experiment_id(id) => Some(id.clone()),
        Some(id) => {
            notes.add(format!(
                "the base {} is not an experiment's id: it is never opened, and there are no \
                 deltas",
                json::quoted(id)
            ));
            base_unread = Some(id.clone());
            None
        }
        None => None,
    };
    let mut base_read: Option<(Facts, bool, Header, Lines<S>)> = None;
    let mut base_missing = None;
    match (&wanted_id, base) {
        (Some(id), Some(base)) if base.id == *id => {
            let Source {
                facts: base_facts,
                points: base_csv,
                ..
            } = base;
            let mut lines = Lines::new(base_csv);
            // The header read into a value of its own first: the line it is read from is lent
            // by `lines`, which can then be kept.
            let header = match lines.next() {
                Ok(Some(line)) => Some(Header::read(line)),
                Ok(None) => None,
                Err(error) => return Err(Problem::Read(Side::Base, error)),
            };
            match header {
                Some(Ok(header)) => {
                    let (base_facts, base_config_read) = match base_facts {
                        Ok(base_facts) => (base_facts, true),
                        Err(why) => {
                            notes.add(format!("the base's {why}"));
                            (nothing_known(), false)
                        }
                    };
                    base_read = Some((base_facts, base_config_read, header, lines));
                }
                Some(Err(why)) => {
                    notes.add(format!("the base's {why}: no deltas"));
                    base_unread = Some(id.clone());
                }
                None => {
                    notes.add(
                        "the base's points.csv has no whole line, not even its header: no deltas"
                            .to_string(),
                    );
                    base_unread = Some(id.clone());
                }
            }
        }
        (Some(id), _) => {
            notes.add(format!("the base {id} is not on the card: no deltas"));
            base_missing = Some(id.clone());
        }
        (None, _) => {}
    }

    let mut out = Out::new(out);
    // **The document's head**: the format, the experiment, the head.
    out.text("{")?;
    out.text(&format!(
        "{}: {}, {}: {}, {}: {},\n",
        json::quoted("format"),
        json::quoted(FORMAT),
        json::quoted("made"),
        text_value(made),
        json::quoted("made_by"),
        json::quoted(made_by)
    ))?;
    out.text(&format!(
        " {}: {},\n",
        json::quoted("experiment"),
        experiment_object(&facts)
    ))?;
    out.text(&format!(
        " {}: {},\n",
        json::quoted("head"),
        head_object(&head(&facts))
    ))?;

    // **The base**: who, its conditions beside the experiment's, then its dwells as they come.
    // The conditions of a config.json that was read but is not an experiment's are noted; one
    // that could not be read is noted already.
    let experiment_conditions = match (&facts.conditions, config_read) {
        (Ok(conditions), _) => Some(conditions),
        (Err(why), true) => {
            notes.add(format!("the conditions were not read: {why}"));
            None
        }
        (Err(_), false) => None,
    };
    let base_conditions = match &base_read {
        Some((base_facts, base_config_read, _, _)) => {
            match (&base_facts.conditions, *base_config_read) {
                (Ok(conditions), _) => Some(conditions),
                (Err(why), true) => {
                    notes.add(format!("the base's conditions were not read: {why}"));
                    None
                }
                (Err(_), false) => None,
            }
        }
        None => None,
    };
    let warnings = match (experiment_conditions, base_conditions) {
        (Some(experiment), Some(base)) => check::differing_conditions(experiment, base),
        _ => Vec::new(),
    };
    let mut base_object = Members::new();
    base_object.member("id", &text_value(named.as_deref()));
    base_object.member("source", &json::quoted(source));
    base_object.member("found", boolean(Some(base_read.is_some())));
    let (base_kind, base_name, base_dry_run) = match &base_read {
        Some((base_facts, _, _, _)) => (
            text_value(base_facts.kind.as_deref()),
            text_value(base_facts.name.as_deref()),
            boolean(base_facts.dry_run),
        ),
        None => ("null".to_string(), "null".to_string(), "null"),
    };
    base_object.member("kind", &base_kind);
    base_object.member("name", &base_name);
    base_object.member("dry_run", base_dry_run);
    let mut conditions = Members::new();
    conditions.member("experiment", &conditions_value(experiment_conditions));
    conditions.member("base", &conditions_value(base_conditions));
    base_object.member("conditions", &conditions.end());
    let mut codes = Vec::new();
    for code in &warnings {
        codes.push(json::quoted(code));
    }
    base_object.member("warnings", &format!("[{}]", codes.join(", ")));
    out.text(&format!(
        " {}: {}\n   {}: {{{}: {}, {}: [",
        json::quoted("base"),
        base_object.open(),
        json::quoted("dwells"),
        json::quoted("columns"),
        words_list(&DWELL_COLUMNS),
        json::quoted("rows")
    ))?;
    let mut base_points: Option<[Vec<SettledPoint>; 6]> = None;
    let mut base_dwells = 0;
    let mut base_found = None;
    if let Some((base_facts, _, header, mut lines)) = base_read {
        let mut pass = Pass::new(base_facts.counts_per_gram);
        read_rows(&mut lines, &header, Side::Base, &mut out, &mut pass, None)?;
        pass.notes("the base's ", &lines, &mut notes);
        base_dwells = pass.dwells;
        // The base's settled points, all that is kept of it for the deltas: its sums used up.
        base_points = Some(std::mem::take(&mut pass.settled).into_points());
        base_found = wanted_id.clone();
    }
    out.text("\n]}},\n")?;

    // **The experiment's dwells**, as they come, with the zeros, the room and the turned rows.
    out.text(&format!(
        " {}: {{{}: {}, {}: [",
        json::quoted("dwells"),
        json::quoted("columns"),
        words_list(&DWELL_COLUMNS),
        json::quoted("rows")
    ))?;
    let mut pass = Pass::new(facts.counts_per_gram);
    let mut extras = Extras {
        spreads: ZeroSpreads::new(facts.counts_per_gram),
        silence: None,
        silence_after: None,
        flagged: Vec::new(),
        flagged_left_out: 0,
    };
    read_rows(
        &mut experiment_lines,
        &experiment_header,
        Side::Experiment,
        &mut out,
        &mut pass,
        Some(&mut extras),
    )?;
    pass.notes("", &experiment_lines, &mut notes);
    out.text("\n]},\n")?;

    // **The settled points**, each quantity's sorted by speed, with their ranges: one list at a
    // time, beside the sums.
    out.text(&format!(
        " {}: {{{}: {}",
        json::quoted("points"),
        json::quoted("columns"),
        words_list(&POINT_COLUMNS)
    ))?;
    let mut point_rows = 0;
    for quantity in Quantity::ALL {
        out.text(&format!(",\n   {}: [", json::quoted(quantity.word())))?;
        let mut first = true;
        for point in &pass.settled.points(quantity) {
            // Every point has its range, from the same sums: the `None` arm only completes the
            // match.
            let range = match pass.settled.range(quantity, point.target_rpm) {
                Some(range) => range,
                None => Range {
                    low: None,
                    high: None,
                    sweeps: None,
                    dwells: 0,
                },
            };
            out.row(
                &mut first,
                &format!(
                    "[{}, {}, {}, {}, {}, {}, {}]",
                    copied(Some(point.target_rpm)),
                    number(Some(point.rpm)),
                    number(Some(point.value)),
                    number(range.low),
                    number(range.high),
                    whole(range.sweeps),
                    range.dwells
                ),
            )?;
            point_rows += 1;
        }
        out.text(match first {
            true => "]",
            false => "\n]",
        })?;
    }
    out.text("},\n")?;

    // **The deltas**, against the base's settled points when it was read. They need every
    // quantity's points at once, and the sums no more: the sums are used up as the points are
    // taken (`mem::take` leaves an empty `Settled` in their place).
    let points = std::mem::take(&mut pass.settled).into_points();
    out.text(&format!(
        " {}: {{{}: {}, {}: [",
        json::quoted("deltas"),
        json::quoted("columns"),
        words_list(&DELTA_COLUMNS),
        json::quoted("rows")
    ))?;
    let mut delta_rows = 0;
    if let Some(base_points) = &base_points {
        let mut first = true;
        for delta in deltas(&points, base_points) {
            out.row(
                &mut first,
                &format!(
                    "[{}, {}, {}, {}, {}, {}, {}, {}]",
                    copied(Some(delta.target_rpm)),
                    number(Some(delta.rpm)),
                    json::quoted(delta.quantity.word()),
                    number(Some(delta.value)),
                    number(delta.base_value),
                    number(delta.delta),
                    number(delta.delta_percent),
                    json::quoted(delta.note())
                ),
            )?;
            delta_rows += 1;
        }
        if !first {
            out.text("\n")?;
        }
    }
    out.text("]},\n")?;

    // **The zeros**, the room, the turned rows.
    out.text(&format!(" {}: [", json::quoted("zeros")))?;
    let mut first = true;
    for spread in extras.spreads.spreads() {
        let mut entry = Members::new();
        entry.member("sweep", &whole(spread.sweep));
        entry.member("attempt", &whole(spread.attempt));
        entry.member("spread_g", &number(spread.spread_g));
        entry.member("drift", boolean(Some(spread.drift)));
        out.row(&mut first, &entry.end())?;
    }
    if extras.spreads.left_out() > 0 {
        notes.add(format!(
            "{} more zeros after past the first {LISTED_MOST} are left out of zeros",
            extras.spreads.left_out()
        ));
    }
    out.text(match first {
        true => "],\n",
        false => "\n],\n",
    })?;
    out.text(&format!(
        " {}: {},\n",
        json::quoted("room"),
        room_object(&room(
            extras.silence.as_ref(),
            extras.silence_after.as_ref()
        ))
    ))?;
    out.text(&format!(" {}: [", json::quoted("flagged")))?;
    let mut first = true;
    for entry in &extras.flagged {
        out.row(&mut first, &flagged_object(entry))?;
    }
    if extras.flagged_left_out > 0 {
        notes.add(format!(
            "{} more flagged rows past the first {LISTED_MOST} are left out of flagged",
            extras.flagged_left_out
        ));
    }
    out.text(match first {
        true => "],\n",
        false => "\n],\n",
    })?;

    // **The notes**, last: a streamed file cannot add to a member it has closed.
    out.text(&format!(" {}: [", json::quoted("notes")))?;
    let mut first = true;
    for note in &notes.list {
        out.row(&mut first, &json::quoted(note))?;
    }
    if notes.left_out > 0 {
        out.row(
            &mut first,
            &json::quoted(&format!("and {} more notes", notes.left_out)),
        )?;
    }
    out.text(match first {
        true => "]}\n",
        false => "\n]}\n",
    })?;
    out.flush()?;
    Ok(Written {
        dwells: pass.dwells,
        base_dwells,
        points: point_rows,
        deltas: delta_rows,
        notes: notes.count(),
        base: base_found,
        base_missing,
        base_unread,
        bytes: out.bytes,
    })
}

/// **Facts of a config.json of which nothing is known**, for one that could not be read.
fn nothing_known() -> Facts {
    facts(&[])
}

/// **One points.csv read through**: its zero line, its settled sums, and its counts.
struct Pass {
    zero_line: ZeroLine,
    settled: Settled,
    /// The dwells the zero line finished, written and pooled at once.
    finished: Vec<Dwell>,
    dwells: u32,
    /// Rows of a kind points.csv never holds, and rows the reader refused: passed over.
    unknown_kinds: u32,
    refused: u32,
}

impl Pass {
    fn new(counts_per_gram: Option<f64>) -> Pass {
        Pass {
            zero_line: ZeroLine::new(counts_per_gram),
            settled: Settled::new(),
            finished: Vec::new(),
            dwells: 0,
            unknown_kinds: 0,
            refused: 0,
        }
    }

    /// **The dwells the zero line finished**, each a row of the table and pooled into the
    /// settled points; the list then empty, its room given back, so that a segment's room is
    /// held once, by the zero line, while the next segment comes.
    fn write_finished<W: Write>(&mut self, out: &mut Out<W>) -> Result<(), Problem> {
        // `drain(..)` hands each dwell over and leaves the list empty.
        for dwell in self.finished.drain(..) {
            let mut first = self.dwells == 0;
            out.row(&mut first, &dwell_row(&dwell))?;
            self.settled.add(&dwell);
            self.dwells += 1;
        }
        // `shrink_to_fit` on an empty list gives all its room back.
        self.finished.shrink_to_fit();
        Ok(())
    }

    /// **What the read left out, in notes**, `whose` naming the file's experiment.
    fn notes<R>(&self, whose: &str, lines: &Lines<R>, notes: &mut Notes) {
        if lines.cut {
            notes.add(format!(
                "{whose}points.csv's last line is cut short, without its line end: left out"
            ));
        }
        if lines.too_long > 0 {
            notes.add(format!(
                "{whose}points.csv holds {} longer than {LONGEST_ROW} bytes: left out",
                counted(lines.too_long, "a line", "lines")
            ));
        }
        if self.refused > 0 {
            notes.add(format!(
                "{whose}points.csv holds {} whose quoted cell runs past the line's end: left out",
                counted(self.refused, "a row", "rows")
            ));
        }
        if self.unknown_kinds > 0 {
            notes.add(format!(
                "{whose}points.csv holds {} of no kind it knows: left out",
                counted(self.unknown_kinds, "a row", "rows")
            ));
        }
        if !self.settled.in_order() {
            notes.add(format!(
                "{whose}points.csv's sweeps are not in order: every range's low, high and \
                 sweeps are left null"
            ));
        }
        if self.settled.left_out() > 0 {
            notes.add(format!(
                "{whose}settled dwells at more than {TARGETS_MOST} distinct targets: the {} past \
                 them are left out of the points, the ranges and the deltas",
                self.settled.left_out()
            ));
        }
    }
}

/// **A count in words**: `a row` for one, `3 rows` for more.
fn counted(count: u32, one: &str, many: &str) -> String {
    match count {
        1 => one.to_string(),
        _ => format!("{count} {many}"),
    }
}

/// **What the experiment's read keeps beside its dwells**: the zeros' spreads, the two silences'
/// levels, and the turned rows.
struct Extras {
    spreads: ZeroSpreads,
    silence: Option<[Option<f64>; 3]>,
    silence_after: Option<[Option<f64>; 3]>,
    flagged: Vec<Flagged>,
    flagged_left_out: u32,
}

impl Extras {
    /// The next row, as the zeros, the room and the turned rows take it.
    fn take(&mut self, row: &Row) {
        self.spreads.push(row);
        if row.window().is_some() {
            match row.kind {
                // The first silence with a window, and the last silence after with one.
                Some(RowKind::Silence) if self.silence.is_none() => {
                    self.silence = Some(row.sound_dba)
                }
                Some(RowKind::SilenceAfter) => self.silence_after = Some(row.sound_dba),
                _ => {}
            }
        }
        let mut found = Vec::new();
        flagged(row, &mut found);
        for entry in found {
            match self.flagged.len() < LISTED_MOST {
                true => self.flagged.push(entry),
                false => self.flagged_left_out += 1,
            }
        }
    }
}

/// **Every row after the header**, through the zero line into the table, blank lines passed over;
/// the experiment's also through its `extras`.
fn read_rows<R: BufRead, W: Write>(
    lines: &mut Lines<R>,
    header: &Header,
    side: Side,
    out: &mut Out<W>,
    pass: &mut Pass,
    mut extras: Option<&mut Extras>,
) -> Result<(), Problem> {
    loop {
        let line = match lines.next() {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => return Err(Problem::Read(side, error)),
        };
        if points_csv::is_blank(line) {
            continue;
        }
        let row = match header.row(line) {
            Ok(row) => row,
            Err(_) => {
                pass.refused += 1;
                continue;
            }
        };
        if row.kind.is_none() {
            pass.unknown_kinds += 1;
            continue;
        }
        // `as_deref_mut` lends the `&mut Extras` inside the `Option` again for this row, keeping
        // it for the next.
        if let Some(extras) = extras.as_deref_mut() {
            extras.take(&row);
        }
        pass.zero_line.push(&row, &mut pass.finished);
        pass.write_finished(out)?;
    }
    pass.zero_line.finish(&mut pass.finished);
    pass.write_finished(out)
}

/// **The notes, kept up to [`LISTED_MOST`]**, the rest counted.
struct Notes {
    list: Vec<String>,
    left_out: u32,
}

impl Notes {
    fn new() -> Notes {
        Notes {
            list: Vec::new(),
            left_out: 0,
        }
    }

    fn add(&mut self, note: String) {
        match self.list.len() < LISTED_MOST {
            true => self.list.push(note),
            false => self.left_out += 1,
        }
    }

    /// The notes written, the line that counts the rest among them.
    fn count(&self) -> u32 {
        let counted = match self.left_out {
            0 => 0,
            _ => 1,
        };
        self.list.len() as u32 + counted
    }
}

// --- reading lines -------------------------------------------------------------------------------

/// **A points.csv read a line at a time**, through any `BufRead`: each whole line, without its
/// line end, LF or CR LF; a last line without its LF is one a reset cut while it was written,
/// left out as the analyzer leaves it out (`cut`); a line longer than [`LONGEST_ROW`] is passed
/// over whole and counted, so that no line, however long, is held.
struct Lines<R> {
    reader: R,
    bytes: Vec<u8>,
    text: String,
    cut: bool,
    too_long: u32,
}

impl<R: BufRead> Lines<R> {
    fn new(reader: R) -> Lines<R> {
        Lines {
            reader,
            bytes: Vec::new(),
            text: String::new(),
            cut: false,
            too_long: 0,
        }
    }

    /// **The next whole line**, lent until the next call; `None` at the end.
    fn next(&mut self) -> io::Result<Option<&str>> {
        loop {
            self.bytes.clear();
            let mut long = false;
            let mut ended = false;
            while !ended {
                // `fill_buf` lends the reader's buffered bytes, reading more when it is empty;
                // `consume` then says how many of them were used.
                let available = self.reader.fill_buf()?;
                if available.is_empty() {
                    break;
                }
                let (taken, used) = match line_end(available) {
                    Some(at) => {
                        ended = true;
                        (at, at + 1)
                    }
                    None => (available.len(), available.len()),
                };
                if self.bytes.len() + taken > LONGEST_ROW {
                    long = true;
                }
                if !long {
                    self.bytes.extend_from_slice(&available[..taken]);
                }
                self.reader.consume(used);
            }
            if !ended {
                // The end of the file: what is left, if anything, had no line end.
                if long || !self.bytes.is_empty() {
                    self.cut = true;
                }
                return Ok(None);
            }
            if long {
                self.too_long += 1;
                continue;
            }
            if self.bytes.last() == Some(&b'\r') {
                self.bytes.pop();
            }
            // **Text from bytes**: points.csv is plain ASCII; a byte that is not UTF-8 becomes
            // the replacement character, as the analyzer decodes it, never an error.
            self.text.clear();
            self.text.push_str(&String::from_utf8_lossy(&self.bytes));
            return Ok(Some(&self.text));
        }
    }
}

/// The place of the first LF in `bytes`, if any: a search kept as a `for` loop.
fn line_end(bytes: &[u8]) -> Option<usize> {
    for (place, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            return Some(place);
        }
    }
    None
}

// --- printing JSON -------------------------------------------------------------------------------

/// **The writer, counting what it wrote**: every write's error becomes [`Problem::Write`].
struct Out<W> {
    out: W,
    bytes: u64,
}

impl<W: Write> Out<W> {
    fn new(out: W) -> Out<W> {
        Out { out, bytes: 0 }
    }

    fn text(&mut self, text: &str) -> Result<(), Problem> {
        match self.out.write_all(text.as_bytes()) {
            Ok(()) => {
                self.bytes += text.len() as u64;
                Ok(())
            }
            Err(error) => Err(Problem::Write(error)),
        }
    }

    /// **A row of a table, on a line of its own**: a comma after the row before, none before the
    /// first.
    fn row(&mut self, first: &mut bool, row: &str) -> Result<(), Problem> {
        match *first {
            true => self.text("\n")?,
            false => self.text(",\n")?,
        }
        *first = false;
        self.text(row)
    }

    fn flush(&mut self) -> Result<(), Problem> {
        match self.out.flush() {
            Ok(()) => Ok(()),
            Err(error) => Err(Problem::Write(error)),
        }
    }
}

/// **A JSON object on one line**, its members added one at a time: each name through
/// [`json::quoted`], each value already JSON.
struct Members {
    text: String,
}

impl Members {
    fn new() -> Members {
        Members {
            text: String::from("{"),
        }
    }

    fn member(&mut self, name: &str, value: &str) {
        if self.text.len() > 1 {
            self.text.push_str(", ");
        }
        self.text.push_str(&json::quoted(name));
        self.text.push_str(": ");
        self.text.push_str(value);
    }

    /// The object, closed.
    fn end(mut self) -> String {
        self.text.push('}');
        self.text
    }

    /// The object left open, for a member written after it, with a comma ready.
    fn open(self) -> String {
        let mut text = self.text;
        text.push(',');
        text
    }
}

/// **A number to six significant digits**, as points.csv prints its means; `null` for none, and
/// for one that is not finite, which no JSON may hold.
fn number(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() => six_significant_digits(value),
        _ => "null".to_string(),
    }
}

/// **A number copied as it was**: the shortest text that reads back as the same `f64` -- Rust's
/// `{}` printing, which never writes an exponent -- so that config.json's `14853.07` stays
/// `14853.07` and a target printed `3412.5` stays `3412.5`; `null` for none.
fn copied(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value}"),
        _ => "null".to_string(),
    }
}

/// **An `f32` as config.json keeps one**, the shortest text that reads back as it; `null` for
/// none.
fn short_f32(value: Option<f32>) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value}"),
        _ => "null".to_string(),
    }
}

/// **A whole number**, or `null`. `T: Display` is any type that prints itself, as every integer
/// type does.
fn whole<T: Display>(value: Option<T>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => "null".to_string(),
    }
}

/// **A text through [`json::quoted`]**, or `null`.
fn text_value(value: Option<&str>) -> String {
    match value {
        Some(text) => json::quoted(text),
        None => "null".to_string(),
    }
}

/// `true`, `false` or `null`.
fn boolean(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    }
}

/// **A list of words**, `["sweep", "attempt", ...]`.
fn words_list(words: &[&str]) -> String {
    let mut quoted = Vec::new();
    for word in words {
        quoted.push(json::quoted(word));
    }
    format!("[{}]", quoted.join(", "))
}

/// **A dwell's row**, in [`DWELL_COLUMNS`]' order.
fn dwell_row(dwell: &Dwell) -> String {
    let leg = match dwell.leg {
        Some(leg) => json::quoted(leg.word()),
        None => "null".to_string(),
    };
    format!(
        "[{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}]",
        whole(dwell.sweep),
        whole(dwell.attempt),
        leg,
        whole(dwell.index),
        copied(dwell.target_rpm),
        number(dwell.rpm),
        number(dwell.thrust_g),
        number(dwell.power_w),
        number(dwell.power_less_idle_w),
        number(dwell.sound_dba[0]),
        number(dwell.sound_dba[1]),
        number(dwell.sound_dba[2]),
        number(dwell.grams_per_watt),
        json::quoted(&dwell.flags_text)
    )
}

/// **results.json's `experiment`**: config.json's members, copied one by one.
fn experiment_object(facts: &Facts) -> String {
    let mut object = Members::new();
    object.member("id", &text_value(facts.id.as_deref()));
    object.member("kind", &text_value(facts.kind.as_deref()));
    object.member("name", &text_value(facts.name.as_deref()));
    object.member("description", &text_value(facts.description.as_deref()));
    object.member("dry_run", boolean(facts.dry_run));
    object.member("state", &text_value(facts.state.as_deref()));
    object.member("direction", &text_value(facts.direction.as_deref()));
    object.member("firmware", &text_value(facts.firmware.as_deref()));
    object.member("started", &text_value(facts.started.as_deref()));
    object.member("finished", &text_value(facts.finished.as_deref()));
    let propeller = &facts.propeller;
    let mut inner = Members::new();
    inner.member("id", &text_value(propeller.id.as_deref()));
    inner.member("diameter_mm", &copied(propeller.diameter_mm));
    inner.member("blades", &copied(propeller.blades));
    inner.member("material", &text_value(propeller.material.as_deref()));
    inner.member("weighed_mass_g", &copied(propeller.weighed_mass_g));
    inner.member("strength_limit_rpm", &copied(propeller.strength_limit_rpm));
    object.member("propeller", &inner.end());
    let sweep = &facts.sweep;
    let mut inner = Members::new();
    inner.member("start_rpm", &copied(sweep.start_rpm));
    inner.member("top_rpm", &copied(sweep.top_rpm));
    inner.member("step_up_rpm", &copied(sweep.step_up_rpm));
    inner.member("step_down_rpm", &copied(sweep.step_down_rpm));
    inner.member("down_offset_rpm", &copied(sweep.down_offset_rpm));
    inner.member("dwell_s", &copied(sweep.dwell_s));
    inner.member("sweeps", &copied(sweep.sweeps));
    inner.member("speed_cap_rpm", &copied(sweep.speed_cap_rpm));
    object.member("sweep", &inner.end());
    let stops = match &facts.stops {
        // `compact` writes the list on one line, its texts through the same escaping as
        // `quoted`.
        Some(stops) => json::compact(stops),
        None => "null".to_string(),
    };
    object.member("stops", &stops);
    object.end()
}

/// **results.json's `head`.**
fn head_object(head: &Head) -> String {
    let mut object = Members::new();
    object.member("supply_voltage_mv", &whole(head.supply_voltage_mv));
    object.member("supply_setting_v", &whole(head.supply_setting_v));
    object.member("supply_top_rpm", &number(head.supply_top_rpm));
    object.member("cell_rating_g", &copied(head.cell_rating_g));
    object.member("throttle_max", &whole(head.throttle_max));
    object.member("charger_current_ma", &head.charger_current_ma.to_string());
    object.member("soft_limit_w", &number(head.soft_limit_w));
    object.member("weighed_mass_g", &copied(head.weighed_mass_g));
    object.member("range_thrust_g", &number(head.range_thrust_g));
    object.member("force_thrust_g", &number(head.force_thrust_g));
    object.member("range_push_g", &number(head.range_push_g));
    object.member("force_push_g", &number(head.force_push_g));
    object.end()
}

/// **An experiment's conditions** as the setup's check compares them, each as config.json keeps
/// it; `null` for conditions that were not read.
fn conditions_value(conditions: Option<&Conditions>) -> String {
    let conditions = match conditions {
        Some(conditions) => conditions,
        None => return "null".to_string(),
    };
    let mut object = Members::new();
    object.member("date_unix_ms", &whole(conditions.date_unix_ms));
    object.member(
        "room_temperature_c",
        &short_f32(conditions.room_temperature_c),
    );
    object.member("supply_rest_mv", &short_f32(conditions.supply_rest_mv));
    object.member("firmware", &text_value(conditions.firmware.as_deref()));
    object.member("pole_pairs", &whole(conditions.pole_pairs));
    object.member("kv", &short_f32(conditions.kv));
    object.member(
        "esc_settings",
        &text_value(conditions.esc_settings.as_deref()),
    );
    object.member(
        "esc_rpm_range",
        &text_value(conditions.esc_rpm_range.as_deref()),
    );
    object.end()
}

/// **results.json's `room`.**
fn room_object(room: &Room) -> String {
    let mut positions = Members::new();
    for position in &room.positions {
        let mut levels = Members::new();
        levels.member("before_dba", &number(position.before_dba));
        levels.member("after_dba", &number(position.after_dba));
        levels.member("floor_dba", &number(Some(position.floor_dba)));
        levels.member("change_db", &number(position.change_db));
        levels.member("changed", boolean(position.changed));
        positions.member(position.position.word(), &levels.end());
    }
    let mut changed = Vec::new();
    for position in &room.changed {
        changed.push(json::quoted(position.word()));
    }
    let mut object = Members::new();
    object.member("silences", &room.silences.to_string());
    object.member("positions", &positions.end());
    object.member("changed", &format!("[{}]", changed.join(", ")));
    object.end()
}

/// **An entry of `flagged`.**
fn flagged_object(entry: &Flagged) -> String {
    let leg = match entry.leg {
        Some(leg) => json::quoted(leg.word()),
        None => "null".to_string(),
    };
    let mut object = Members::new();
    object.member("flag", &json::quoted(entry.flag.word()));
    object.member("kind", &json::quoted(entry.kind.word()));
    object.member("sweep", &whole(entry.sweep));
    object.member("attempt", &whole(entry.attempt));
    object.member("leg", &leg);
    object.member("index", &whole(entry.index));
    object.member("target_rpm", &copied(entry.target_rpm));
    object.end()
}
