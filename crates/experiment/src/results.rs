//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report: results.json, format 2** (protocol.md, "The report"): a run's summary --
//! how long it ran, its points planned and recorded, its flags, the card space it takes, each
//! quantity's least and greatest, the best thrust per watt, the room, the stops and the warnings
//! -- and every dwell as points.csv printed it. It is made from the experiment's points.csv,
//! config.json and events.csv and its folder's size, and from nothing else: no telemetry line and
//! no recording, as the board keeps no row in memory after it is written, and a report made again
//! by `report id=` can only come from the card. Everything deeper -- deltas to a base, the settled
//! points and their ranges across the sweeps, the zero line, spectra -- is the host analyzer's
//! alone (tools/analyze.py), which also works this whole document out again from the same files
//! and checks every member of it (`check_results`).
//!
//! **What it holds**, in this order:
//!
//! | Member | What, and the rule |
//! |---|---|
//! | `format`, `made`, `made_by` | [`FORMAT`]; when and by what it was made |
//! | `experiment` | config.json's members copied one by one ([`Facts`]), the base it names among them, never read |
//! | `summary` | `duration_s` ([`duration_s`]); `points`, planned ([`planned_dwells`]) and recorded, settled, unsettled and aborted; `flags`, the dwell rows carrying each of [`COUNTED_FLAGS`] and any other word; `card_bytes`, the folder's files but the report's own ([`counted_on_card`]); `ranges`, each [`Quantity`]'s least and greatest ([`Range`]); `best_grams_per_watt` ([`Best`]); `room` ([`room_position`]); `stops` and `warnings` ([`Codes`]) |
//! | `dwells` | every dwell row of points.csv, in file order, its numbers copied, g/W worked out ([`grams_per_watt`]) |
//! | `notes` | what the report could not read, or left out, in words |
//!
//! **Read as it is written, and nothing grows with the rows** (protocol.md, "The report"; the
//! memory the board can spare): the summary comes before the dwells, so points.csv is read twice,
//! a line at a time -- once for the summary, its counts, least and greatest kept as they run
//! ([`Summary`]), then again from its start for the dwells, each row written as it is read -- and
//! events.csv once, between the two, for the stops and the warnings. Only the notes and the codes
//! of the stops and the warnings are kept in lists, each at most [`LISTED_MOST`], a note counting
//! the rest.
//!
//! **Numbers**: one **copied** from points.csv or config.json is printed as the shortest text that
//! reads back as the same `f64` (Rust's `{}`; Python's `repr`), so that the analyzer finds it equal
//! to its own reading of the same text; one **worked out** -- the duration, g/W, the room's floor
//! -- has six significant digits ([`window::six_significant_digits`]), from full `f64` arithmetic
//! rounded only as it is printed, which the analyzer holds within half a unit in its sixth digit; a
//! whole number is an integer; a value that is missing is `null`, never NaN. **Every text goes
//! through [`json::quoted`]**, in plain ASCII, and the file has LF line ends, each dwell on a line
//! of its own.

use std::fmt::Display;
use std::fs;
use std::io::{self, BufRead, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::files;
use crate::json::{self, Json};
use crate::points;
use crate::points_csv::{self, Header, Row};
use crate::record;
use crate::types::{EventsRowKind, Flag, Leg, PointNumbers, Position, RowKind};
use crate::window::{self, six_significant_digits};

/// **The format results.json names**: a page or a tool that reads another refuses it, never
/// guessing what its members mean.
pub const FORMAT: &str = "propeller_prober results 2";

/// **The columns of `dwells`**, as the analyzer's `DWELL_COLUMNS` names them: a dwell's keys, its
/// target, its speed, thrust, power, power less the ESC's idle draw, current and levels as
/// points.csv printed them, its g/W, and its flags.
pub const DWELL_COLUMNS: [&str; 15] = [
    "sweep",
    "attempt",
    "leg",
    "index",
    "target_rpm",
    "rpm",
    "thrust_g",
    "power_w",
    "power_less_idle_w",
    "current_a",
    "sound_top_dba",
    "sound_plane_dba",
    "sound_bottom_dba",
    "grams_per_watt",
    "flags",
];

/// **points.csv's flags, in protocol.md's order** ("The CSV files", the `flags` row): the summary
/// counts the dwell rows carrying each, and any other word -- `dry_run` on every row of a dry run,
/// a word another firmware wrote -- under `other`.
pub const COUNTED_FLAGS: [Flag; 8] = [
    Flag::Unsettled,
    Flag::Aborted,
    Flag::ThrottleLimited,
    Flag::InRange,
    Flag::NearPower,
    Flag::ZeroDrift,
    Flag::CardError,
    Flag::RoomChanged,
];

/// **The most entries kept of a list that a file decides the length of**: the notes, and the codes
/// of the stops and of the warnings, each list on its own. A run the board writes has a few; a
/// damaged file must not fill the memory, so a note counts the rest.
pub const LISTED_MOST: usize = 64;

/// **The longest stop reason or warning code kept**, in bytes: the board's are words of under 32
/// letters; a longer one is no code the board wrote, counted with the rest left out rather than
/// held.
pub const CODE_LONGEST: usize = 64;

/// **The longest row read**, in bytes: points.csv's rows are about 200; an events.csv row holds a
/// line the board said, at most 4,200 bytes (protocol.md, "Transport", Lines), which its quoting
/// can double -- every `"` written twice, as the firmware's journal.rs reckons a row's tail at
/// 8 KB -- with 256 bytes more for its time, its client and its kind. A `config` warning that
/// names every parameter refused is such a long line. A longer line is no row the board writes,
/// passed over with a note rather than held whole; the analyzer passes over the same lines.
pub const LONGEST_ROW: usize = 8 * 1024 + 256;

/// **The code of a stop or a warning whose line names none**: protocol.md's word for no value.
const NO_CODE: &str = "-";

// --- the quantities a range is given for ----------------------------------------------------------

/// **A quantity of the summary's `ranges`** (protocol.md, "The CSV files", points.csv's columns):
/// the measured speed, thrust, the electrical power, the power less the ESC's idle draw, the
/// current, the supply's voltage, each microphone's level and the ESC's temperature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    Rpm,
    Thrust,
    Power,
    PowerLessIdle,
    Current,
    Supply,
    /// A microphone's A-weighted level, in dB(A).
    Sound(Position),
    EscTemperature,
}

impl Quantity {
    /// The ten, in results.json's order.
    pub const ALL: [Quantity; 10] = [
        Quantity::Rpm,
        Quantity::Thrust,
        Quantity::Power,
        Quantity::PowerLessIdle,
        Quantity::Current,
        Quantity::Supply,
        Quantity::Sound(Position::Top),
        Quantity::Sound(Position::Plane),
        Quantity::Sound(Position::Bottom),
        Quantity::EscTemperature,
    ];

    /// **Its word**, points.csv's column and results.json's member.
    pub fn word(self) -> &'static str {
        match self {
            Quantity::Rpm => "rpm",
            Quantity::Thrust => "thrust_g",
            Quantity::Power => "power_w",
            Quantity::PowerLessIdle => "power_less_idle_w",
            Quantity::Current => "current_a",
            Quantity::Supply => "supply_v",
            Quantity::Sound(Position::Top) => "sound_top_dba",
            Quantity::Sound(Position::Plane) => "sound_plane_dba",
            Quantity::Sound(Position::Bottom) => "sound_bottom_dba",
            Quantity::EscTemperature => "esc_temperature_c",
        }
    }

    /// **A row's value of it**, as points.csv printed it; none where its cell is empty.
    pub fn of(self, row: &Row) -> Option<f64> {
        match self {
            Quantity::Rpm => row.rpm,
            Quantity::Thrust => row.thrust_g,
            Quantity::Power => row.power_w,
            Quantity::PowerLessIdle => row.power_less_idle_w,
            Quantity::Current => row.current_a,
            Quantity::Supply => row.supply_v,
            Quantity::Sound(position) => row.sound_dba[position.index()],
            Quantity::EscTemperature => row.esc_temperature_c,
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
    /// When the run started and finished, ISO 8601 with the offset, as config.json holds them.
    pub started: Option<String>,
    pub finished: Option<String>,
    pub propeller: PropellerFacts,
    pub sweep: SweepFacts,
    /// **The base the experiment names**, its `base`, as it is: the report copies it for the
    /// results page to link, and never reads that experiment.
    pub base: Option<String>,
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

/// **config.json's `sweep`**, the members results.json copies, from which [`planned_dwells`]
/// counts the dwells planned.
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

/// **The top-level members of config.json that [`facts`] reads**, and no other: [`read_facts`]
/// keeps these alone. Not `stops`, the one member the board writes with no bound, a record for
/// each stop of the run: the summary counts the stops by their reason from events.csv instead.
pub const FACT_MEMBERS: [&str; 13] = [
    "id",
    "kind",
    "name",
    "description",
    "dry_run",
    "state",
    "direction",
    "firmware",
    "started",
    "finished",
    "propeller",
    "sweep",
    "base",
];

/// **The most values [`read_facts`] keeps** of [`FACT_MEMBERS`], each value counted as
/// `json::parse` counts it, an object's and a list's own among them, and a name given twice
/// counted each time. The board's own config.json keeps 31 -- ten texts, the propeller's ten and
/// the sweep's ten with their objects, and the base -- so that only a hand-edited file comes near
/// it: without the bound, one whose `propeller` held thousands of small members would build a tree
/// some ten times its text, more internal RAM than a report may take beside the Wi-Fi.
pub const FACTS_MOST_VALUES: usize = 128;

/// **config.json's facts from its text**, as the board's report reads them: the file read by
/// `json::parse_members`, which keeps [`FACT_MEMBERS`] alone, at most [`FACTS_MOST_VALUES`] of
/// them, and reads every other member through, by the same rules as `json::parse` -- the device's
/// members can make the file 16 KB, and its whole tree would hold several times that -- then
/// [`facts`]. Why not, in the words that follow `config.json unreadable: ` in a note: the reader's
/// mistake, or `not a JSON object`.
pub fn read_facts(text: &str) -> Result<Facts, String> {
    match json::parse_members(text, &FACT_MEMBERS, FACTS_MOST_VALUES) {
        Ok(Some(members)) => Ok(facts(&members)),
        Ok(None) => Err("not a JSON object".to_string()),
        Err(why) => Err(why),
    }
}

/// **The facts of a config.json's top-level members**, each read on its own: a member missing,
/// `null` or of another type is `None`, and an object member that is not an object has each of
/// its own members `None`. `facts(&[])` is a file of which nothing is known.
pub fn facts(top: &[(String, Json)]) -> Facts {
    let propeller = object(top, "propeller");
    let sweep = object(top, "sweep");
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
        base: text_member(top, "base"),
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

// --- the summary's rules ---------------------------------------------------------------------------

/// **The dwells the sweep in config.json plans** (protocol.md, "Points"): the up and the down
/// leg's points by the crate's own rule (`points::legs`, as `Plan::dwells` counts them), times the
/// sweeps. Each of the five numbers is narrowed to the `f32` the board's sweep holds (`as f32`); a
/// down offset that is not a number is unset, the down step. `None` when the sweep cannot be read:
/// the start, the top or a step is not a number, the sweeps not a whole number from 0, or a leg
/// past the 60 points the check allows (`points::legs`'s refusal). The product stops at a `u32`'s
/// largest, as `Plan::dwells`'s does, rather than wrapping round.
pub fn planned_dwells(sweep: &SweepFacts) -> Option<u32> {
    let (start_rpm, top_rpm, step_up_rpm, step_down_rpm) = match (
        sweep.start_rpm,
        sweep.top_rpm,
        sweep.step_up_rpm,
        sweep.step_down_rpm,
    ) {
        (Some(start), Some(top), Some(up), Some(down)) => (start, top, up, down),
        _ => return None,
    };
    let sweeps = match sweep.sweeps {
        // `fract` is the part after the point: none for a whole number. `as u32` is exact for a
        // whole number in range, which the guard checks first.
        Some(sweeps) if sweeps.fract() == 0.0 && sweeps >= 0.0 && sweeps <= u32::MAX as f64 => {
            sweeps as u32
        }
        _ => return None,
    };
    // `as f32` narrows an `f64` to the nearest `f32`, as the board read each number into its
    // draft: the legs are worked out from those, exactly as the board's are.
    let numbers = PointNumbers {
        start_rpm: start_rpm as f32,
        top_rpm: top_rpm as f32,
        step_up_rpm: step_up_rpm as f32,
        step_down_rpm: step_down_rpm as f32,
        down_offset_rpm: match sweep.down_offset_rpm {
            Some(offset) => Some(offset as f32),
            None => None,
        },
    };
    let legs = match points::legs(&numbers) {
        Ok(legs) => legs,
        Err(_) => return None,
    };
    let in_a_sweep = (legs.up.len() + legs.down.len()) as u32;
    Some(in_a_sweep.saturating_mul(sweeps))
}

/// **How long the run took**, in s: config.json's `finished` less its `started`, each read back by
/// `files::unix_ms_from_iso_8601`, so that the zones they were written in cancel; `None` when
/// either is missing or is not such a moment.
pub fn duration_s(started: Option<&str>, finished: Option<&str>) -> Option<f64> {
    let (started, finished) = match (started, finished) {
        (Some(started), Some(finished)) => (started, finished),
        _ => return None,
    };
    let started_ms = match files::unix_ms_from_iso_8601(started) {
        Some(started_ms) => started_ms,
        None => return None,
    };
    let finished_ms = match files::unix_ms_from_iso_8601(finished) {
        Some(finished_ms) => finished_ms,
        None => return None,
    };
    // The difference is whole milliseconds, far inside the 2⁵³ an `f64` holds exactly, so it is
    // divided once, as the analyzer divides Python's whole number.
    Some((finished_ms - started_ms) as f64 / 1000.0)
}

/// **Thrust per watt**, g/W (readme.md, "Comparing propellers"): a dwell's thrust over its power
/// less the ESC's idle draw, both as points.csv printed them, only where that power is above 0 and
/// the quotient a number; `None` else.
pub fn grams_per_watt(thrust_g: Option<f64>, power_less_idle_w: Option<f64>) -> Option<f64> {
    match (thrust_g, power_less_idle_w) {
        (Some(thrust_g), Some(less_idle_w)) if less_idle_w > 0.0 => {
            let ratio = thrust_g / less_idle_w;
            // A huge thrust over a power near 0 can pass a double's range: no number then.
            match ratio.is_finite() {
                true => Some(ratio),
                false => None,
            }
        }
        _ => None,
    }
}

/// **Whether a file counts in `card_bytes`**, by its path inside the experiment's folder, `/`
/// between its parts: every file does, its subfolders' too, but the report's own at the folder's
/// top -- results.json, report.html and their `.new` -- which the report would otherwise count as
/// it writes them. The board's walk of the card and the desktop's of a folder both ask this.
pub fn counted_on_card(path: &str) -> bool {
    for report in [files::RESULTS_JSON, files::REPORT_HTML] {
        if path == report {
            return false;
        }
        // A `.new` a reset left, or the one being written: `strip_prefix` answers what follows
        // the name, if the path begins with it.
        if let Some(rest) = path.strip_prefix(report) {
            if rest == files::NEW_SUFFIX {
                return false;
            }
        }
    }
    true
}

/// **The bytes of a folder's files on the desktop**, its subfolders' too, each counted when
/// `counted` takes its path inside the folder, `/` between the parts ([`counted_on_card`] for
/// `card_bytes`): `std::fs`'s listing of each folder and each file's size from its directory entry,
/// a list of the folders still to list rather than a call for each, so that no depth of folders
/// deepens the stack. The crate's example and crates/firmware_host's stand-in for the card use it;
/// **the board lists the card through FatFs itself** (the firmware's drivers/card.rs,
/// `folder_bytes`), as `std::fs` there asks FatFs for each file's size by its path, and FatFs reads
/// its folder from the start for each, which grows as the square of the files. Why not, in words
/// that name the path.
pub fn folder_bytes(folder: &Path, counted: fn(&str) -> bool) -> Result<u64, String> {
    let mut total: u64 = 0;
    // Each folder still to list, with its path inside `folder`, empty for `folder` itself.
    let mut pending: Vec<(PathBuf, String)> = vec![(folder.to_path_buf(), String::new())];
    // `while let` runs while `pop` answers a folder, the last one pushed.
    while let Some((path, inside)) = pending.pop() {
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => return Err(format!("{}: {error}", path.display())),
            };
            // A name that is not UTF-8 is read with the replacement character, as the analyzer
            // reads it; no name the board writes is one.
            let name = entry.file_name().to_string_lossy().to_string();
            let named = match inside.is_empty() {
                true => name,
                false => format!("{inside}/{name}"),
            };
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) => return Err(format!("{}: {error}", entry.path().display())),
            };
            if metadata.is_dir() {
                pending.push((entry.path(), named));
                continue;
            }
            if counted(&named) {
                total = total.saturating_add(metadata.len());
            }
        }
    }
    Ok(total)
}

/// **A quantity's least and greatest value over the dwells**, and how many dwells held one: each
/// value copied as points.csv printed it, so the two are numbers the file holds; `None` with 0
/// dwells.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub dwells: u32,
}

impl Range {
    /// **One more value**: the least and the greatest kept as they run, the first of two equal
    /// ones kept; the count stops at a `u32`'s largest rather than wrapping round.
    pub fn include(&mut self, value: f64) {
        self.min = match self.min {
            Some(min) if min <= value => Some(min),
            _ => Some(value),
        };
        self.max = match self.max {
            Some(max) if max >= value => Some(max),
            _ => Some(value),
        };
        self.dwells = self.dwells.saturating_add(1);
    }
}

/// **The best thrust per watt** (readme.md, "Comparing propellers"): over the settled dwells -- not
/// flagged `unsettled` nor `aborted` -- holding a thrust and a power less idle above 0, the greatest
/// [`grams_per_watt`], the first in file order on a tie; with that dwell's place, and its speed,
/// thrust and power less idle as points.csv printed them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Best {
    pub grams_per_watt: f64,
    pub sweep: Option<u32>,
    pub attempt: Option<u32>,
    pub leg: Option<Leg>,
    pub index: Option<u32>,
    pub rpm: Option<f64>,
    pub thrust_g: f64,
    pub power_less_idle_w: f64,
}

/// **One microphone's room** (protocol.md, "Steps", the silence after; the analyzer's
/// `room_floor`): its level in the silence and in the silence after, copied; the room's floor,
/// the energy mean of those present (`window::energy_mean_db`), `None` with neither; and, with
/// both, whether they are more than 3.0 dB apart either way, `None` without both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomPosition {
    pub before_dba: Option<f64>,
    pub after_dba: Option<f64>,
    pub floor_dba: Option<f64>,
    pub changed: Option<bool>,
}

/// **A microphone's room from its two levels**, each `None` where that silence has none.
pub fn room_position(before_dba: Option<f64>, after_dba: Option<f64>) -> RoomPosition {
    let floor_dba = match (before_dba, after_dba) {
        (Some(before), Some(after)) => window::energy_mean_db(&[before, after]),
        // `|` joins two patterns that bind the same name: one level alone, whichever it is.
        (Some(level), None) | (None, Some(level)) => window::energy_mean_db(&[level]),
        (None, None) => None,
    };
    let changed = match (before_dba, after_dba) {
        // Strictly more: exactly 3 dB is not a change (window.rs, `ROOM_CHANGE_DB`).
        (Some(before), Some(after)) => Some((after - before).abs() > window::ROOM_CHANGE_DB),
        _ => None,
    };
    RoomPosition {
        before_dba,
        after_dba,
        floor_dba,
        changed,
    }
}

/// **The summary of points.csv, fed row by row** ([`Summary::add`]): what results.json's
/// `summary` says of the rows, kept as they run, so that nothing grows with them.
///
/// - `recorded`: the `dwell` rows, every attempt's; `settled`, those flagged neither `unsettled`
///   nor `aborted`; `unsettled` and `aborted`, those carrying each.
/// - `flags`: the dwell rows carrying each of [`COUNTED_FLAGS`], in its order; `other`, those
///   carrying any other word.
/// - `ranges`: each [`Quantity`]'s range over the dwell rows not flagged `aborted`, in
///   [`Quantity::ALL`]'s order.
/// - `best`: the best thrust per watt ([`Best`]).
/// - `silence`, `silence_after`: the three levels of the first `silence` row with a window and of
///   the last `silence_after` row with one, as a retry records again a silence after a reset lost;
///   `None` without such a row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub recorded: u32,
    pub settled: u32,
    pub unsettled: u32,
    pub aborted: u32,
    pub flags: [u32; 8],
    pub other: u32,
    pub ranges: [Range; 10],
    pub best: Option<Best>,
    pub silence: Option<[Option<f64>; 3]>,
    pub silence_after: Option<[Option<f64>; 3]>,
}

impl Summary {
    /// Nothing read yet.
    pub fn new() -> Summary {
        Summary::default()
    }

    /// **The next row of points.csv**, in file order: a silence's levels kept, a dwell counted;
    /// a zero, or a row of no kind, passed over.
    pub fn add(&mut self, row: &Row) {
        let kind = match row.kind {
            Some(kind) => kind,
            None => return,
        };
        match kind {
            RowKind::Silence => {
                if row.window().is_some() && self.silence.is_none() {
                    self.silence = Some(row.sound_dba);
                }
            }
            RowKind::SilenceAfter => {
                if row.window().is_some() {
                    self.silence_after = Some(row.sound_dba);
                }
            }
            RowKind::Dwell => self.dwell(row),
            RowKind::ZeroBefore | RowKind::ZeroTurn | RowKind::ZeroAfter => {}
        }
    }

    /// **The room at each microphone**, in `Position::ALL`'s order, from the two silences kept.
    pub fn room(&self) -> [RoomPosition; 3] {
        let mut room = [room_position(None, None); 3];
        for position in Position::ALL {
            let before = match self.silence {
                Some(levels) => levels[position.index()],
                None => None,
            };
            let after = match self.silence_after {
                Some(levels) => levels[position.index()],
                None => None,
            };
            room[position.index()] = room_position(before, after);
        }
        room
    }

    /// **A dwell row counted**: its flags, its values into the ranges unless it was aborted, and
    /// its g/W against the best so far when it is settled. `saturating_add` stops a count at a
    /// `u32`'s largest rather than wrapping round.
    fn dwell(&mut self, row: &Row) {
        self.recorded = self.recorded.saturating_add(1);
        let unsettled = row.flags.contains(Flag::Unsettled);
        let aborted = row.flags.contains(Flag::Aborted);
        if unsettled {
            self.unsettled = self.unsettled.saturating_add(1);
        }
        if aborted {
            self.aborted = self.aborted.saturating_add(1);
        }
        let settled = !unsettled && !aborted;
        if settled {
            self.settled = self.settled.saturating_add(1);
        }
        for (place, flag) in COUNTED_FLAGS.iter().enumerate() {
            if row.flags.contains(*flag) {
                self.flags[place] = self.flags[place].saturating_add(1);
            }
        }
        if has_other_word(&row.flags_text) {
            self.other = self.other.saturating_add(1);
        }
        // An aborted dwell's window was cut short by a stop: its numbers are no dwell's.
        if !aborted {
            for (place, quantity) in Quantity::ALL.iter().enumerate() {
                if let Some(value) = quantity.of(row) {
                    self.ranges[place].include(value);
                }
            }
        }
        if !settled {
            return;
        }
        let ratio = match grams_per_watt(row.thrust_g, row.power_less_idle_w) {
            Some(ratio) => ratio,
            None => return,
        };
        // Strictly greater: on a tie the first in file order stays.
        let better = match &self.best {
            Some(best) => ratio > best.grams_per_watt,
            None => true,
        };
        if !better {
            return;
        }
        // Both are there, as the ratio is: the `None` arms only complete the matches.
        let (thrust_g, power_less_idle_w) = match (row.thrust_g, row.power_less_idle_w) {
            (Some(thrust_g), Some(less_idle_w)) => (thrust_g, less_idle_w),
            _ => return,
        };
        self.best = Some(Best {
            grams_per_watt: ratio,
            sweep: row.sweep,
            attempt: row.attempt,
            leg: row.leg,
            index: row.index,
            rpm: row.rpm,
            thrust_g,
            power_less_idle_w,
        });
    }
}

/// **Whether a flags cell carries a word outside [`COUNTED_FLAGS`]**: each word separated by `;`
/// as points.csv prints them, compared as printed, a word of nothing but white space no word.
fn has_other_word(text: &str) -> bool {
    for word in text.split(';') {
        if word.trim().is_empty() {
            continue;
        }
        let counted = match Flag::from_word(word) {
            Some(flag) => COUNTED_FLAGS.contains(&flag),
            None => false,
        };
        if !counted {
            return true;
        }
    }
    false
}

// --- the stops and the warnings --------------------------------------------------------------------

/// **The codes of the stops, or of the warnings, with their counts** ([`Codes::add`]): in the order
/// each first appeared. At most [`LISTED_MOST`] codes are kept, each at most [`CODE_LONGEST`]
/// bytes; a row with a further code, or a longer one, is counted in [`Codes::left_out`], which a
/// note says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Codes {
    counts: Vec<(String, u32)>,
    left_out: u32,
}

impl Codes {
    /// None yet.
    pub fn new() -> Codes {
        Codes::default()
    }

    /// **One more row of a code**: its count one higher, or the code kept at the end of the list.
    pub fn add(&mut self, code: &str) {
        // `iter_mut` lends each kept pair to change in place; a search kept as a `for` loop.
        for (kept, count) in self.counts.iter_mut() {
            if kept.as_str() == code {
                *count = count.saturating_add(1);
                return;
            }
        }
        if code.len() > CODE_LONGEST || self.counts.len() >= LISTED_MOST {
            self.left_out = self.left_out.saturating_add(1);
            return;
        }
        self.counts.push((code.to_string(), 1));
    }

    /// **Each code kept with its count**, in the order the codes first appeared.
    pub fn counts(&self) -> &[(String, u32)] {
        &self.counts
    }

    /// **The rows whose code was not kept**: past [`LISTED_MOST`] codes, or longer than
    /// [`CODE_LONGEST`] bytes.
    pub fn left_out(&self) -> u32 {
        self.left_out
    }
}

/// **A stop's reason or a warning's code from an events.csv row** (protocol.md, "The CSV files";
/// "Other lines"): for a row of kind `stop`, its line's `reason=`; for one of kind `warning`, its
/// line's `code=`, each read by the rule events.csv's rows are made with (`record::field`), `-`
/// when the line has none; `None` for a row of any other kind. The kind is trimmed, as points.csv's
/// words are; the code is a slice of `text`, which the lifetime `'a` says.
pub fn event_code<'a>(kind: &str, text: &'a str) -> Option<(EventsRowKind, &'a str)> {
    let (kind, key) = match EventsRowKind::from_word(kind.trim()) {
        Some(EventsRowKind::Stop) => (EventsRowKind::Stop, "reason"),
        Some(EventsRowKind::Warning) => (EventsRowKind::Warning, "code"),
        _ => return None,
    };
    match record::field(text, key) {
        Some(code) => Some((kind, code)),
        None => Some((kind, NO_CODE)),
    }
}

// --- writing results.json ------------------------------------------------------------------------

/// **One experiment's files as the report reads them**: its config.json's facts, or why the file
/// could not be read, in the words of a note; its points.csv, read twice, so any reader of lines
/// that can go back to its start (`BufRead + Seek`: a file behind a `BufReader`, a `Cursor` over
/// bytes in a test); its events.csv, or why it could not be opened, in the words of a note; and the
/// bytes of the folder's files that count ([`counted_on_card`]), or why they could not be counted.
pub struct Inputs<P, E> {
    pub facts: Result<Facts, String>,
    pub points: P,
    pub events: Result<E, String>,
    pub card_bytes: Result<u64, String>,
}

/// **Which file a problem was in.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Points,
    Events,
}

/// **Why no results.json could be written.**
#[derive(Debug)]
pub enum Problem {
    /// A file could not be read: which, and the error, for a `card_error` with its path.
    Read(Input, io::Error),
    /// points.csv has no header the report can read: `points.csv lacks the column kind`, for a
    /// refusal in those words.
    Header(String),
    /// results.json could not be written.
    Write(io::Error),
}

impl Problem {
    /// **The problem in words**, for a reply's `text=` or a tool's message.
    pub fn words(&self) -> String {
        match self {
            Problem::Read(Input::Points, error) => {
                format!("points.csv could not be read: {error}")
            }
            Problem::Read(Input::Events, error) => {
                format!("events.csv could not be read: {error}")
            }
            Problem::Header(why) => why.clone(),
            Problem::Write(error) => format!("results.json could not be written: {error}"),
        }
    }
}

/// **What [`write()`] wrote**: its counts, for the reply and the event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    /// The rows of `dwells`.
    pub dwells: u32,
    /// The notes, the one counting the rest among them.
    pub notes: u32,
    /// results.json's length.
    pub bytes: u64,
}

/// **results.json, written to `out`** from an experiment's files, as they are read (protocol.md,
/// "The report"; the module's comment says how). `made` is when, ISO 8601, `None` for no clock;
/// `made_by` the firmware's version, or `host`.
///
/// Refused before a byte is written when points.csv has no header the report can read
/// ([`Problem::Header`]). A read that fails is [`Problem::Read`], a write [`Problem::Write`]. `W:
/// Write` is any writer of bytes: the board's file behind a `BufWriter`, a `Vec<u8>` in a test,
/// `std::io::sink()` that keeps nothing.
pub fn write<W: Write, P: BufRead + Seek, E: BufRead>(
    out: W,
    inputs: Inputs<P, E>,
    made: Option<&str>,
    made_by: &str,
) -> Result<Written, Problem> {
    let mut notes = Notes::new();
    // A struct taken apart into its fields, each its own variable from here.
    let Inputs {
        facts: read_facts,
        mut points,
        events,
        card_bytes,
    } = inputs;

    let facts = match read_facts {
        Ok(facts) => facts,
        Err(why) => {
            notes.add(why);
            nothing_known()
        }
    };
    // **The summary first**, from points.csv read through once: a file the report cannot read is
    // refused before anything is written.
    let (header, summary) = match summarize(&mut points, &mut notes) {
        Ok(read) => read,
        Err(problem) => return Err(problem),
    };
    // A note is shown on the results page as it is, so it says what was not counted in words,
    // never with JSON's `null`.
    let card_bytes = match card_bytes {
        Ok(bytes) => Some(bytes),
        Err(why) => {
            notes.add(format!("card_bytes not counted: {why}"));
            None
        }
    };
    // **The stops and the warnings**, from events.csv read through once; `None` for a file that
    // could not be opened or has no columns to read them from, which a note says.
    let codes = match events {
        Ok(reader) => match read_events(reader, &mut notes) {
            Ok(codes) => codes,
            Err(problem) => return Err(problem),
        },
        Err(why) => {
            notes.add(format!("{why}: stops and warnings not counted"));
            None
        }
    };

    let mut out = Out::new(out);
    write_head(&mut out, &facts, made, made_by)?;
    write_summary(&mut out, &facts, &summary, card_bytes, codes.as_ref())?;

    // **The dwells**, from points.csv read again from its start, each written as it is read.
    out.text(&format!(
        " {}: {{{}: {}, {}: [",
        json::quoted("dwells"),
        json::quoted("columns"),
        words_list(&DWELL_COLUMNS),
        json::quoted("rows")
    ))?;
    let dwells = write_dwells(&mut points, &header, &mut out)?;
    out.text(match dwells {
        0 => "]},\n",
        _ => "\n]},\n",
    })?;

    // **The notes**, last: what the report could not read is known only once it has read.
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
        dwells,
        notes: notes.count(),
        bytes: out.bytes,
    })
}

/// **Facts of a config.json of which nothing is known**, for one that could not be read.
fn nothing_known() -> Facts {
    facts(&[])
}

/// **points.csv read through for the summary**: its header, then every row into a [`Summary`],
/// what was passed over in the notes. A header the report cannot read is [`Problem::Header`].
fn summarize<P: BufRead>(points: &mut P, notes: &mut Notes) -> Result<(Header, Summary), Problem> {
    // `Lines` borrows the reader (`&mut P` is itself a reader of lines), which stays the caller's
    // for the second reading.
    let mut lines = Lines::new(points);
    let header = match lines.next() {
        Ok(Some(line)) => match Header::read(line) {
            Ok(header) => header,
            Err(why) => return Err(Problem::Header(why)),
        },
        Ok(None) => {
            return Err(Problem::Header(
                "points.csv has no whole line, not even its header".to_string(),
            ))
        }
        Err(error) => return Err(Problem::Read(Input::Points, error)),
    };
    let mut summary = Summary::new();
    let mut refused = 0;
    let mut unknown_kinds = 0;
    loop {
        let line = match lines.next() {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => return Err(Problem::Read(Input::Points, error)),
        };
        if points_csv::is_blank(line) {
            continue;
        }
        let row = match header.row(line) {
            Ok(row) => row,
            Err(_) => {
                refused += 1;
                continue;
            }
        };
        if row.kind.is_none() {
            unknown_kinds += 1;
            continue;
        }
        summary.add(&row);
    }
    lines.notes("points.csv", notes);
    if refused > 0 {
        notes.add(format!(
            "points.csv holds {} whose quoted cell runs past the line's end: left out",
            counted(refused, "a row", "rows")
        ));
    }
    if unknown_kinds > 0 {
        notes.add(format!(
            "points.csv holds {} of no kind it knows: left out",
            counted(unknown_kinds, "a row", "rows")
        ));
    }
    if !header.has_column(Quantity::EscTemperature.word()) {
        notes.add(format!(
            "points.csv has no column {}: no range of it",
            Quantity::EscTemperature.word()
        ));
    }
    Ok((header, summary))
}

/// **events.csv's columns the report reads**: `kind` and `text`, by name, as points.csv's are.
struct EventsColumns {
    kind: usize,
    text: usize,
}

/// **events.csv read through**: each `stop` row's reason and each `warning` row's code counted
/// ([`event_code`]), what was passed over in the notes. `Ok(None)` for a file with no header to read
/// them by, which a note says.
fn read_events<E: BufRead>(
    events: E,
    notes: &mut Notes,
) -> Result<Option<(Codes, Codes)>, Problem> {
    let mut lines = Lines::new(events);
    let columns = match lines.next() {
        Ok(Some(line)) => events_columns(line),
        Ok(None) => Err("events.csv has no whole line, not even its header".to_string()),
        Err(error) => return Err(Problem::Read(Input::Events, error)),
    };
    let columns = match columns {
        Ok(columns) => columns,
        Err(why) => {
            notes.add(format!("{why}: stops and warnings not counted"));
            return Ok(None);
        }
    };
    let mut stops = Codes::new();
    let mut warnings = Codes::new();
    let mut refused = 0;
    loop {
        let line = match lines.next() {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => return Err(Problem::Read(Input::Events, error)),
        };
        if points_csv::is_blank(line) {
            continue;
        }
        // The row's two cells, borrowed from the line where they needed no unquoting.
        let mut kind = None;
        let mut text = None;
        let mut readable = true;
        for (place, cell) in points_csv::cells(line).enumerate() {
            let cell = match cell {
                Ok(cell) => cell,
                Err(_) => {
                    readable = false;
                    break;
                }
            };
            if place == columns.kind {
                kind = Some(cell);
            } else if place == columns.text {
                text = Some(cell);
            }
        }
        if !readable {
            refused += 1;
            continue;
        }
        // A row cut short has its missing cells empty. `as_deref` lends the text inside each
        // `Option<Cow<str>>` as an `Option<&str>`.
        let kind = match kind.as_deref() {
            Some(kind) => kind,
            None => "",
        };
        let text = match text.as_deref() {
            Some(text) => text,
            None => "",
        };
        match event_code(kind, text) {
            Some((EventsRowKind::Stop, code)) => stops.add(code),
            Some((_, code)) => warnings.add(code),
            None => {}
        }
    }
    lines.notes("events.csv", notes);
    if refused > 0 {
        notes.add(format!(
            "events.csv holds {} whose quoted cell runs past the line's end: left out",
            counted(refused, "a row", "rows")
        ));
    }
    // Each list's rows left out, in words: `[(a, b, c, d), ...]` is an array of tuples, each
    // taken apart into its four names as the loop hands it out.
    for (codes, kind, code, member) in [
        (&stops, "stop", "reason", "stops"),
        (&warnings, "warning", "code", "warnings"),
    ] {
        if codes.left_out() > 0 {
            notes.add(format!(
                "events.csv holds {} whose {code} is past the first {LISTED_MOST} kept or longer \
                 than {CODE_LONGEST} bytes: left out of {member}",
                counted(
                    codes.left_out(),
                    &format!("a {kind} row"),
                    &format!("{kind} rows")
                )
            ));
        }
    }
    Ok(Some((stops, warnings)))
}

/// **events.csv's header**: the places of `kind` and `text`, each name trimmed, the later of a name
/// given twice; why not, naming the columns missing.
fn events_columns(line: &str) -> Result<EventsColumns, String> {
    let mut kind = None;
    let mut text = None;
    for (place, cell) in points_csv::cells(line).enumerate() {
        let name = match cell {
            Ok(name) => name,
            Err(_) => continue,
        };
        match name.trim() {
            "kind" => kind = Some(place),
            "text" => text = Some(place),
            _ => {}
        }
    }
    match (kind, text) {
        (Some(kind), Some(text)) => Ok(EventsColumns { kind, text }),
        (None, Some(_)) => Err("events.csv lacks the column kind".to_string()),
        (Some(_), None) => Err("events.csv lacks the column text".to_string()),
        (None, None) => Err("events.csv lacks the columns kind, text".to_string()),
    }
}

/// **points.csv read again, its dwells written**: back to the file's start, the header passed
/// over, each `dwell` row a row of the table as it is read. Answers how many.
fn write_dwells<P: BufRead + Seek, W: Write>(
    points: &mut P,
    header: &Header,
    out: &mut Out<W>,
) -> Result<u32, Problem> {
    if let Err(error) = points.seek(SeekFrom::Start(0)) {
        return Err(Problem::Read(Input::Points, error));
    }
    let mut lines = Lines::new(points);
    // The header, already read.
    if let Err(error) = lines.next() {
        return Err(Problem::Read(Input::Points, error));
    }
    let mut dwells: u32 = 0;
    loop {
        let line = match lines.next() {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => return Err(Problem::Read(Input::Points, error)),
        };
        if points_csv::is_blank(line) {
            continue;
        }
        let row = match header.row(line) {
            Ok(row) => row,
            Err(_) => continue,
        };
        if row.kind != Some(RowKind::Dwell) {
            continue;
        }
        let mut first = dwells == 0;
        out.row(&mut first, &dwell_row(&row))?;
        dwells = dwells.saturating_add(1);
    }
    Ok(dwells)
}

/// **The document's head**: the format, when and by what, and the experiment's facts.
fn write_head<W: Write>(
    out: &mut Out<W>,
    facts: &Facts,
    made: Option<&str>,
    made_by: &str,
) -> Result<(), Problem> {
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
        experiment_object(facts)
    ))
}

/// **results.json's `summary`**, a member to a line, each range on a line of its own.
fn write_summary<W: Write>(
    out: &mut Out<W>,
    facts: &Facts,
    summary: &Summary,
    card_bytes: Option<u64>,
    codes: Option<&(Codes, Codes)>,
) -> Result<(), Problem> {
    let mut points = Members::new();
    points.member("planned", &whole(planned_dwells(&facts.sweep)));
    points.member("recorded", &summary.recorded.to_string());
    points.member("settled", &summary.settled.to_string());
    points.member("unsettled", &summary.unsettled.to_string());
    points.member("aborted", &summary.aborted.to_string());
    let mut flags = Members::new();
    for (place, flag) in COUNTED_FLAGS.iter().enumerate() {
        flags.member(flag.word(), &summary.flags[place].to_string());
    }
    flags.member("other", &summary.other.to_string());
    out.text(&format!(
        " {}: {{{}: {}, {}: {},\n  {}: {},\n  {}: {},\n  {}: {{",
        json::quoted("summary"),
        json::quoted("duration_s"),
        number(duration_s(
            facts.started.as_deref(),
            facts.finished.as_deref()
        )),
        json::quoted("points"),
        points.end(),
        json::quoted("flags"),
        flags.end(),
        json::quoted("card_bytes"),
        whole(card_bytes),
        json::quoted("ranges")
    ))?;
    let mut first = true;
    for (place, quantity) in Quantity::ALL.iter().enumerate() {
        let range = &summary.ranges[place];
        let mut object = Members::new();
        object.member("min", &copied(range.min));
        object.member("max", &copied(range.max));
        object.member("dwells", &range.dwells.to_string());
        out.text(match first {
            true => "\n   ",
            false => ",\n   ",
        })?;
        first = false;
        out.text(&format!(
            "{}: {}",
            json::quoted(quantity.word()),
            object.end()
        ))?;
    }
    let mut room = Members::new();
    for (place, position) in summary.room().iter().enumerate() {
        let mut levels = Members::new();
        levels.member("before_dba", &copied(position.before_dba));
        levels.member("after_dba", &copied(position.after_dba));
        levels.member("floor_dba", &number(position.floor_dba));
        levels.member("changed", boolean(position.changed));
        room.member(Position::ALL[place].word(), &levels.end());
    }
    let (stops, warnings) = match codes {
        Some((stops, warnings)) => (codes_object(stops), codes_object(warnings)),
        None => ("null".to_string(), "null".to_string()),
    };
    out.text(&format!(
        "}},\n  {}: {},\n  {}: {},\n  {}: {}, {}: {}}},\n",
        json::quoted("best_grams_per_watt"),
        best_object(summary.best.as_ref()),
        json::quoted("room"),
        room.end(),
        json::quoted("stops"),
        stops,
        json::quoted("warnings"),
        warnings
    ))
}

/// **A count in words**: `a row` for one, `3 rows` for more.
fn counted(count: u32, one: &str, many: &str) -> String {
    match count {
        1 => one.to_string(),
        _ => format!("{count} {many}"),
    }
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
            false => self.left_out = self.left_out.saturating_add(1),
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

/// **A CSV file read a line at a time**, through any `BufRead`: each whole line, without its line
/// end, LF or CR LF; a last line without its LF is one a reset cut while it was written, left out
/// as the analyzer leaves it out (`cut`); a line longer than [`LONGEST_ROW`] is passed over whole
/// and counted, so that no line, however long, is held.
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
                self.too_long = self.too_long.saturating_add(1);
                continue;
            }
            if self.bytes.last() == Some(&b'\r') {
                self.bytes.pop();
            }
            // **Text from bytes**: the files are plain ASCII; a byte that is not UTF-8 becomes the
            // replacement character, as the analyzer decodes it, never an error.
            self.text.clear();
            self.text.push_str(&String::from_utf8_lossy(&self.bytes));
            return Ok(Some(&self.text));
        }
    }

    /// **What the reading left out, in notes**, `file` naming the file.
    fn notes(&self, file: &str, notes: &mut Notes) {
        if self.cut {
            notes.add(format!(
                "{file}'s last line is cut short, without its line end: left out"
            ));
        }
        if self.too_long > 0 {
            notes.add(format!(
                "{file} holds {} longer than {LONGEST_ROW} bytes: left out",
                counted(self.too_long, "a line", "lines")
            ));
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
}

/// **A number worked out, to six significant digits**, as points.csv prints its means; `null` for
/// none, and for one that is not finite, which no JSON may hold.
fn number(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() => six_significant_digits(value),
        _ => "null".to_string(),
    }
}

/// **A number copied as it was read**: the shortest text that reads back as the same `f64` --
/// Rust's `{}` printing, which never writes an exponent -- so that config.json's `14853.07` stays
/// `14853.07`, points.csv's `3000.00` is `3000` and its `4.49939` stays `4.49939`; `null` for none.
fn copied(value: Option<f64>) -> String {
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

/// **A leg's word**, or `null`.
fn leg_value(leg: Option<Leg>) -> String {
    match leg {
        Some(leg) => json::quoted(leg.word()),
        None => "null".to_string(),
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

/// **A dwell's row**, in [`DWELL_COLUMNS`]' order: its keys whole, its numbers copied, its g/W
/// worked out, its flags as printed.
fn dwell_row(row: &Row) -> String {
    format!(
        "[{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}]",
        whole(row.sweep),
        whole(row.attempt),
        leg_value(row.leg),
        whole(row.index),
        copied(row.target_rpm),
        copied(row.rpm),
        copied(row.thrust_g),
        copied(row.power_w),
        copied(row.power_less_idle_w),
        copied(row.current_a),
        copied(row.sound_dba[0]),
        copied(row.sound_dba[1]),
        copied(row.sound_dba[2]),
        number(grams_per_watt(row.thrust_g, row.power_less_idle_w)),
        json::quoted(&row.flags_text)
    )
}

/// **results.json's `best_grams_per_watt`**, or `null` for none.
fn best_object(best: Option<&Best>) -> String {
    let best = match best {
        Some(best) => best,
        None => return "null".to_string(),
    };
    let mut object = Members::new();
    object.member("grams_per_watt", &number(Some(best.grams_per_watt)));
    object.member("sweep", &whole(best.sweep));
    object.member("attempt", &whole(best.attempt));
    object.member("leg", &leg_value(best.leg));
    object.member("index", &whole(best.index));
    object.member("rpm", &copied(best.rpm));
    object.member("thrust_g", &copied(Some(best.thrust_g)));
    object.member("power_less_idle_w", &copied(Some(best.power_less_idle_w)));
    object.end()
}

/// **The codes with their counts**, as an object in the order they first appeared.
fn codes_object(codes: &Codes) -> String {
    let mut object = Members::new();
    for (code, count) in codes.counts() {
        object.member(code, &count.to_string());
    }
    object.end()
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
    object.member("base", &text_value(facts.base.as_deref()));
    object.end()
}
