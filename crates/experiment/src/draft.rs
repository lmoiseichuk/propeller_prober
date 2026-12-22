//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The setup's draft**: `experiment new` makes it, `experiment set` changes it, `experiment
//! show` reads it back as `item draft <field>=<value>` lines, so that a page reloaded mid-setup
//! gets it back from the board, the one copy (protocol.md, "Commands"; `experiment show` and
//! `item draft` proposed beside them). Each field is checked as it is set, and **a `set` is all
//! or none**, as the parameters' `set` is: one field out of range and nothing changes.
//!
//! The fields and their ranges (protocol.md, "Commands" and "Steps"): the sweep's five numbers,
//! `dwell_s` 5 to 30 s, `sweeps` 1 to 10, `top_turn_zero=yes|no`, whether the motor stops for a
//! zero at the top's turn, yes unless set; `name`, 1 to 40 letters, digits, `-` and `_`; a
//! `description` in printable ASCII that fits a client's 200-byte line; `room_temperature_c`;
//! the propeller's `propeller`, `diameter_mm`, `blades`, `mass_g`, `material`,
//! `layer_strength_mpa` and `density_g_cm3`; the vibration's watch and ceiling for this
//! experiment, `watch_vibration_percent` 0 to 1,000 %, `watch_vibration_floor_g` 0 to 16 g and
//! `vibration_limit_g` 0 to 16 g, a new draft's from the kept parameters of the same names, as
//! its dwell is from `dwell_s`, the same ranges as theirs; `base`, and `copy_points=yes`, which
//! puts the base's five numbers into the draft once the firmware has read its config.json
//! (protocol.md, "The base"); `dry_run=yes|no`, proposed beside them: a rehearsal in which
//! the motor never turns; `kind`, what is on the shaft, a propeller or nothing in a baseline,
//! so that one draft serves both and a page needs no second "new" for a baseline; and
//! `direction`, the motor's spin, the ESC's own or reversed, for a mirrored propeller.
//!
//! **Where protocol.md gives no range, this module chooses one**, written once below, each with
//! its reason: the five numbers are whole RPM, as the speed cap is (parameters.rs takes
//! `speed_cap_rpm` from 0 to 100,000); the propeller's numbers keep a typing slip that would
//! raise its strength limit out of range (a diameter of 10 typed for 100, a density of 0.124 for
//! 1.24). A field that may be empty takes `-`, a line's "no value", to clear it.
//!
//! **What is shown is what `set` takes back**: [`value`] prints each field so that `set` accepts
//! it again and sets it to the very same value -- a number as the shortest text that reads back
//! as the same `f32`, never rounded -- and the check (check.rs) holds a draft read back from a
//! config.json to the same ranges by doing exactly that, so each range is written once, here. A
//! rounded number would let a value just outside its range pass the check, and a page that sends
//! the fields it was shown back would change the draft.
//!
//! **A name never begins with `dry_`**, in any case: a dry run's id is
//! `<YYYY-MM-DD>_<HHMM>_dry_<name>`, the mark that keeps its folder from being taken for data,
//! and a real experiment named `dry_p08a` would carry that mark -- or, the card's FAT names not
//! telling case apart, share a folder with a dry run of `p08a` started in the same minute.

use std::ops::RangeInclusive;

use crate::files;
use crate::strength::{Material, PLA};
use crate::types::{Direction, Kind, PointNumbers, Propeller, Refusal, Setup, VibrationLimits};

/// **Every field `experiment set` takes**, in protocol.md's order, then `dry_run`, `kind` and
/// `direction`.
pub const SETTABLE: [&str; 26] = [
    "start_rpm",
    "top_rpm",
    "step_up_rpm",
    "step_down_rpm",
    "down_offset_rpm",
    "dwell_s",
    "sweeps",
    "top_turn_zero",
    "base",
    "copy_points",
    "name",
    "room_temperature_c",
    "description",
    "propeller",
    "diameter_mm",
    "blades",
    "mass_g",
    "material",
    "layer_strength_mpa",
    "density_g_cm3",
    "watch_vibration_percent",
    "watch_vibration_floor_g",
    "vibration_limit_g",
    "dry_run",
    "kind",
    "direction",
];

/// The dwell, in seconds: 5 to 30, the microphones' buffers holding 30 s.
pub const DWELL_S: RangeInclusive<u32> = 5..=30;

/// Sweeps in an experiment.
pub const SWEEPS: RangeInclusive<u32> = 1..=10;

/// **The vibration rule's band**, in % of an axis's running median above it: 100 doubles it; 0
/// turns the rule off. The kept parameter `watch_vibration_percent` takes the same range.
pub const VIBRATION_PERCENT: RangeInclusive<f32> = 0.0..=1000.0;

/// **The vibration rule's floor**, in g above the median: the sensor's full scale at most.
pub const VIBRATION_FLOOR_G: RangeInclusive<f32> = 0.0..=16.0;

/// **The vibration ceiling**, in g RMS: 0 turns it off; the sensor clips at ±16 g, so no RMS it
/// reads is above 16 g, and a ceiling there is never reached.
pub const VIBRATION_LIMIT_G: RangeInclusive<f32> = 0.0..=16.0;

/// The longest name.
pub const NAME_LONGEST: usize = 40;

/// **What a name may not begin with**, in any case: a dry run's id carries it after the time.
pub const DRY_RUN_MARK: &str = "dry_";

/// The longest line a client may send (protocol.md, "Transport", Lines): a description must fit
/// in `experiment set description=` within it.
pub const LINE_LONGEST: usize = 200;

/// **A line's "no value"** (protocol.md, "Transport", Lines): it clears a field that may be empty.
const NONE: &str = "-";

/// The command a description is set with: the description must fit after it in one line.
const DESCRIPTION_COMMAND: &str = "experiment set description=";

/// **The five numbers, in whole RPM**: the speed cap's own range, a point at 0 being no point.
const RPM: RangeInclusive<u32> = 1..=100_000;

/// The down offset, in whole RPM: 0 measures the top again.
const OFFSET_RPM: RangeInclusive<u32> = 0..=100_000;

/// A room's temperature as typed, in °C: the range the room's sensors work in.
const ROOM_TEMPERATURE_C: RangeInclusive<f32> = -40.0..=85.0;

/// A propeller's diameter, in mm: readme.md's 50 to 100 mm, up to 200 mm a future option, with
/// room either side.
const DIAMETER_MM: RangeInclusive<f32> = 20.0..=250.0;

/// A propeller's blades: readme.md's 2 or 3, with room either side.
const BLADES: RangeInclusive<u32> = 1..=8;

/// A propeller's mass from a scale, in g: the cell warns over 20 g.
const MASS_G: RangeInclusive<f32> = 0.0..=100.0;

/// A print's strength across its layers, in MPa: PLA's is about 15.
const LAYER_STRENGTH_MPA: RangeInclusive<f32> = 1.0..=100.0;

/// A print's density, in g/cm³: plastics are about 1 to 1.5, filled ones up to 2 or so.
const DENSITY_G_CM3: RangeInclusive<f32> = 0.5..=3.0;

/// **A new draft's points without a last setup**: protocol.md's 100 mm example, 3,000 to
/// 14,000 RPM in steps of 1,000, the down offset left to the down step.
const DEFAULT_POINTS: PointNumbers = PointNumbers {
    start_rpm: 3000.0,
    top_rpm: 14000.0,
    step_up_rpm: 1000.0,
    step_down_rpm: 1000.0,
    down_offset_rpm: None,
};

/// The propeller's fields, which a baseline does not take.
const PROPELLER_FIELDS: [&str; 7] = [
    "propeller",
    "diameter_mm",
    "blades",
    "mass_g",
    "material",
    "layer_strength_mpa",
    "density_g_cm3",
];

/// **What a `set` asks of the firmware beyond the draft.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetOutcome {
    /// `copy_points=yes` was given: read the base's config.json, then [`copy_points`].
    pub copy_points: bool,
}

/// **A new draft** of `kind`: the dwell from the parameter `dwell_s` and the vibration's three from
/// the kept parameters of their names, the rest from the last setup when there is one (the newest
/// folder's config.json), else the defaults.
///
/// From the last setup come the points, the sweeps, the zero at the top's turn, the base and the
/// points copied, the dry run, and -- for the same kind -- the name and the propeller; its
/// description and its typed room temperature are its own and stay with it. A baseline has no
/// propeller, and a draft of the other kind starts from that kind's defaults for its name and its
/// propeller. The zero at the turn goes with the sweep whatever the kind: a propeller's draft
/// that carries a baseline's no is warned of by the check (`no_turn_zero`).
pub fn new(kind: Kind, dwell_s: u32, vibration: VibrationLimits, last: Option<&Setup>) -> Setup {
    let mut setup = match last {
        // `clone` makes a copy the new draft owns, as `last` is only lent to this function.
        Some(last) => last.clone(),
        None => Setup {
            kind,
            direction: Direction::Normal,
            name: kind.word().to_string(),
            description: String::new(),
            room_temperature_c: None,
            propeller: fresh_propeller(kind),
            points: DEFAULT_POINTS,
            dwell_s,
            sweeps: *SWEEPS.start(),
            // A zero at the turn unless the operator says otherwise: it catches a mount that
            // moved in the up leg before the down leg is measured against it.
            top_turn_zero: true,
            base: None,
            points_from: None,
            dry_run: false,
            vibration,
        },
    };
    if setup.kind != kind {
        setup.kind = kind;
        setup.name = kind.word().to_string();
        setup.propeller = fresh_propeller(kind);
    }
    // A baseline never carries a propeller, whatever the last setup held.
    if kind == Kind::Baseline {
        setup.propeller = fresh_propeller(kind);
    }
    setup.dwell_s = dwell_s;
    setup.vibration = vibration;
    setup.description = String::new();
    setup.room_temperature_c = None;
    setup
}

/// **`experiment set`**: each `(field, value)` checked, then all of them set, or none and the
/// first refusal, `bad_argument` with its words.
pub fn set(setup: &mut Setup, assignments: &[(&str, &str)]) -> Result<SetOutcome, Refusal> {
    // **All or none**: every field is set on a copy, and the copy takes the draft's place only
    // once every field has been taken. On the first refusal the function returns, the copy is
    // dropped, and the draft is as it was.
    let mut draft = setup.clone();
    let mut outcome = SetOutcome { copy_points: false };
    // `&(field, text)` takes each pair apart as it is handed over by reference; both halves are
    // `&str`, which are copied freely, so the pattern can take them out of the borrowed pair.
    for &(field, text) in assignments {
        // `copy_points` is an action, not a field: it asks the firmware for the base's numbers.
        if field == "copy_points" {
            match yes_or_no(field, text) {
                Ok(asked) => outcome.copy_points = asked,
                Err(refusal) => return Err(refusal),
            }
            continue;
        }
        if let Err(refusal) = set_field(&mut draft, field, text) {
            return Err(refusal);
        }
    }
    // The base's numbers need a base: named in this `set`, or before it.
    if outcome.copy_points && draft.base.is_none() {
        return Err(bad_argument(
            "copy_points=yes needs a base: set base=<id> first, or in the same set".to_string(),
        ));
    }
    // `*setup = draft` writes the whole copy through the mutable reference, in one move.
    *setup = draft;
    Ok(outcome)
}

/// **A field's value as `item draft` and the `ok` reply show it**; `-` for none, `None` for a name
/// that is not a field.
///
/// `points_from` is a field here though `set` does not take it: `copy_points` sets it.
/// `copy_points` is an action, and has no value.
pub fn value(setup: &Setup, field: &str) -> Option<String> {
    let points = &setup.points;
    let propeller = &setup.propeller;
    let shown = match field {
        "kind" => setup.kind.word().to_string(),
        "direction" => setup.direction.word().to_string(),
        "start_rpm" => number(points.start_rpm),
        "top_rpm" => number(points.top_rpm),
        "step_up_rpm" => number(points.step_up_rpm),
        "step_down_rpm" => number(points.step_down_rpm),
        "down_offset_rpm" => optional_number(points.down_offset_rpm),
        "dwell_s" => setup.dwell_s.to_string(),
        "sweeps" => setup.sweeps.to_string(),
        "top_turn_zero" => yes_no(setup.top_turn_zero),
        "base" => optional_text(&setup.base),
        "name" => text_or_none(&setup.name),
        "room_temperature_c" => optional_number(setup.room_temperature_c),
        "description" => text_or_none(&setup.description),
        "propeller" => text_or_none(&propeller.id),
        "diameter_mm" => optional_number(propeller.diameter_mm),
        "blades" => match propeller.blades {
            Some(blades) => blades.to_string(),
            None => NONE.to_string(),
        },
        "mass_g" => optional_number(propeller.mass_g),
        "material" => text_or_none(&propeller.material),
        "layer_strength_mpa" => optional_number(propeller.layer_strength_mpa),
        "density_g_cm3" => optional_number(propeller.density_g_cm3),
        "watch_vibration_percent" => number(setup.vibration.watch_percent),
        "watch_vibration_floor_g" => number(setup.vibration.watch_floor_g),
        "vibration_limit_g" => number(setup.vibration.limit_g),
        "dry_run" => yes_no(setup.dry_run),
        "points_from" => optional_text(&setup.points_from),
        // An action, not a field: nothing to show.
        "copy_points" => return None,
        _ => return None,
    };
    Some(shown)
}

/// **`experiment show`**: an `item draft <field>=<value>` line for each field -- `kind`, then
/// [`SETTABLE`]'s but `copy_points`, which is an action, and `kind`, already first, then
/// `points_from`.
pub fn show(setup: &Setup) -> Vec<String> {
    let mut fields = vec!["kind"];
    for field in SETTABLE {
        if field != "copy_points" && field != "kind" {
            fields.push(field);
        }
    }
    fields.push("points_from");

    let mut lines = Vec::new();
    for field in fields {
        let shown = match value(setup, field) {
            Some(shown) => shown,
            None => NONE.to_string(),
        };
        lines.push(format!("item draft {field}={shown}"));
    }
    lines
}

/// **The base's five numbers into the draft**, still editable, and `points_from` set to the base.
pub fn copy_points(setup: &mut Setup, base_id: &str, numbers: &PointNumbers) {
    // `*numbers` copies the five numbers out of the borrowed value: `PointNumbers` is `Copy`.
    setup.points = *numbers;
    setup.points_from = Some(base_id.to_string());
}

/// Whether `text` is a name: 1 to 40 letters, digits, `-` and `_`.
///
/// `-` alone is not one: it is a line's "no value", and a name shown as `-` would read as none.
pub fn is_name(text: &str) -> bool {
    if text.is_empty() || text.len() > NAME_LONGEST || text == NONE {
        return false;
    }
    for character in text.chars() {
        let allowed = character.is_ascii_alphanumeric() || character == '-' || character == '_';
        if !allowed {
            return false;
        }
    }
    true
}

/// **Whether a name begins with [`DRY_RUN_MARK`]**, in upper or lower case, as the card's FAT
/// names do not tell them apart.
pub fn has_dry_run_mark(name: &str) -> bool {
    // `get(..4)` answers `None` for a text shorter than the mark, or cut inside a character,
    // where slicing with `[..4]` would panic.
    match name.get(..DRY_RUN_MARK.len()) {
        Some(start) => start.eq_ignore_ascii_case(DRY_RUN_MARK),
        None => false,
    }
}

/// **The propeller's material for its strength limit**: the typed layer strength and density when
/// both are there, else PLA's.
pub fn material(propeller: &Propeller) -> Material {
    // A tuple of the two `Option`s is matched at once: only both present gives typed numbers.
    match (propeller.layer_strength_mpa, propeller.density_g_cm3) {
        (Some(layer_strength_mpa), Some(density_g_cm3)) => Material {
            layer_strength_mpa,
            density_g_cm3,
        },
        _ => PLA,
    }
}

/// **One field set on the draft's copy**, or why not.
fn set_field(draft: &mut Setup, field: &str, text: &str) -> Result<(), Refusal> {
    // The kind first, apart: it changes the propeller's fields as a whole, which the arms
    // below each borrow a part of.
    if field == "kind" {
        return set_kind(draft, text);
    }
    // The spin direction, a propeller's or the motor's alone: a baseline may turn either way,
    // to be the base of an experiment that does.
    if field == "direction" {
        draft.direction = match Direction::from_word(text) {
            Some(direction) => direction,
            None => {
                return Err(bad_argument(format!(
                    "direction is normal or reversed, not {text}"
                )))
            }
        };
        return Ok(());
    }
    // A baseline measures the motor alone: a propeller's field may be cleared, never given.
    if draft.kind == Kind::Baseline && PROPELLER_FIELDS.contains(&field) && text != NONE {
        return Err(bad_argument(format!(
            "{field} is a propeller's: a baseline has no propeller"
        )));
    }
    let points = &mut draft.points;
    let propeller = &mut draft.propeller;
    // Each arm reads its text as its field takes it and either stores the value or hands the
    // refusal back with `return`: written out, field by field, rather than hidden in `?`.
    match field {
        "start_rpm" => match whole(field, text, &RPM) {
            Ok(rpm) => points.start_rpm = rpm as f32,
            Err(refusal) => return Err(refusal),
        },
        "top_rpm" => match whole(field, text, &RPM) {
            Ok(rpm) => points.top_rpm = rpm as f32,
            Err(refusal) => return Err(refusal),
        },
        "step_up_rpm" => match whole(field, text, &RPM) {
            Ok(rpm) => points.step_up_rpm = rpm as f32,
            Err(refusal) => return Err(refusal),
        },
        "step_down_rpm" => match whole(field, text, &RPM) {
            Ok(rpm) => points.step_down_rpm = rpm as f32,
            Err(refusal) => return Err(refusal),
        },
        "down_offset_rpm" => match optional_whole(field, text, &OFFSET_RPM) {
            Ok(Some(rpm)) => points.down_offset_rpm = Some(rpm as f32),
            Ok(None) => points.down_offset_rpm = None,
            Err(refusal) => return Err(refusal),
        },
        "dwell_s" => match whole(field, text, &DWELL_S) {
            Ok(seconds) => draft.dwell_s = seconds,
            Err(refusal) => return Err(refusal),
        },
        "sweeps" => match whole(field, text, &SWEEPS) {
            Ok(sweeps) => draft.sweeps = sweeps,
            Err(refusal) => return Err(refusal),
        },
        "top_turn_zero" => match yes_or_no(field, text) {
            Ok(zero) => draft.top_turn_zero = zero,
            Err(refusal) => return Err(refusal),
        },
        "base" => match experiment_id(field, text) {
            Ok(base) => draft.base = base,
            Err(refusal) => return Err(refusal),
        },
        "name" => match (is_name(text), has_dry_run_mark(text)) {
            (true, false) => draft.name = text.to_string(),
            (true, true) => {
                return Err(bad_argument(format!(
                    "name may not begin with {DRY_RUN_MARK}, which marks a dry run's id, not {text}"
                )))
            }
            (false, _) => {
                return Err(bad_argument(format!(
                    "name takes 1 to {NAME_LONGEST} letters, digits, - and _, not {text}"
                )))
            }
        },
        "room_temperature_c" => match optional_real(field, text, &ROOM_TEMPERATURE_C) {
            Ok(temperature) => draft.room_temperature_c = temperature,
            Err(refusal) => return Err(refusal),
        },
        "description" => match description(text) {
            Ok(description) => draft.description = description,
            Err(refusal) => return Err(refusal),
        },
        "propeller" => match optional_word(field, text) {
            Ok(id) => propeller.id = id,
            Err(refusal) => return Err(refusal),
        },
        "diameter_mm" => match optional_real(field, text, &DIAMETER_MM) {
            Ok(diameter) => propeller.diameter_mm = diameter,
            Err(refusal) => return Err(refusal),
        },
        "blades" => match optional_whole(field, text, &BLADES) {
            Ok(blades) => propeller.blades = blades,
            Err(refusal) => return Err(refusal),
        },
        "mass_g" => match optional_real(field, text, &MASS_G) {
            Ok(mass) => propeller.mass_g = mass,
            Err(refusal) => return Err(refusal),
        },
        "material" => match optional_word(field, text) {
            Ok(material) => propeller.material = material,
            Err(refusal) => return Err(refusal),
        },
        "layer_strength_mpa" => match optional_real(field, text, &LAYER_STRENGTH_MPA) {
            Ok(strength) => propeller.layer_strength_mpa = strength,
            Err(refusal) => return Err(refusal),
        },
        "density_g_cm3" => match optional_real(field, text, &DENSITY_G_CM3) {
            Ok(density) => propeller.density_g_cm3 = density,
            Err(refusal) => return Err(refusal),
        },
        "watch_vibration_percent" => match real(field, text, &VIBRATION_PERCENT) {
            Ok(percent) => draft.vibration.watch_percent = percent,
            Err(refusal) => return Err(refusal),
        },
        "watch_vibration_floor_g" => match real(field, text, &VIBRATION_FLOOR_G) {
            Ok(floor_g) => draft.vibration.watch_floor_g = floor_g,
            Err(refusal) => return Err(refusal),
        },
        "vibration_limit_g" => match real(field, text, &VIBRATION_LIMIT_G) {
            Ok(limit_g) => draft.vibration.limit_g = limit_g,
            Err(refusal) => return Err(refusal),
        },
        "dry_run" => match yes_or_no(field, text) {
            Ok(dry_run) => draft.dry_run = dry_run,
            Err(refusal) => return Err(refusal),
        },
        "points_from" => {
            return Err(bad_argument(
                "points_from is set by copy_points=yes, not by set".to_string(),
            ))
        }
        _ => return Err(bad_argument(format!("no field {field}"))),
    }
    Ok(())
}

/// **`kind`: what is on the shaft**, a propeller, or nothing in a baseline, which measures the
/// motor alone. A change of kind starts the propeller's fields afresh, as a new draft of that kind
/// does -- a baseline carries none, a propeller is PLA until told otherwise -- and a name still
/// the old kind's word takes the new one's. The same kind again changes nothing, so that the
/// check, which sets every shown field back on a copy, finds the draft as it was.
fn set_kind(draft: &mut Setup, text: &str) -> Result<(), Refusal> {
    let kind = match Kind::from_word(text) {
        Some(kind) => kind,
        None => {
            return Err(bad_argument(format!(
                "kind is propeller or baseline, not {text}"
            )))
        }
    };
    // A guard clause: nothing changes for the kind the draft has.
    if kind == draft.kind {
        return Ok(());
    }
    if draft.name == draft.kind.word() {
        draft.name = kind.word().to_string();
    }
    draft.propeller = fresh_propeller(kind);
    draft.kind = kind;
    Ok(())
}

/// The propeller's fields a new draft of `kind` starts with: none, and PLA for a propeller.
fn fresh_propeller(kind: Kind) -> Propeller {
    let material = match kind {
        Kind::Propeller => "PLA".to_string(),
        Kind::Baseline => String::new(),
    };
    Propeller {
        id: String::new(),
        diameter_mm: None,
        blades: None,
        mass_g: None,
        material,
        layer_strength_mpa: None,
        density_g_cm3: None,
    }
}

/// `bad_argument` with its words: every refusal of a `set`.
fn bad_argument(text: String) -> Refusal {
    Refusal {
        code: "bad_argument",
        text,
    }
}

/// **A whole number in a range**, as parameters.rs reads one. `range: &RangeInclusive<u32>`
/// borrows the constant, `5..=30`, which `contains` then asks.
fn whole(field: &str, text: &str, range: &RangeInclusive<u32>) -> Result<u32, Refusal> {
    // `str::parse::<u32>` reads digits only: `3000.5`, `-1` and `abc` are all errors.
    match text.parse::<u32>() {
        Ok(value) if range.contains(&value) => Ok(value),
        _ => Err(bad_argument(format!(
            "{field} takes a whole number from {} to {}, not {text}",
            range.start(),
            range.end()
        ))),
    }
}

/// A whole number in a range, or `-` for none.
fn optional_whole(
    field: &str,
    text: &str,
    range: &RangeInclusive<u32>,
) -> Result<Option<u32>, Refusal> {
    if text == NONE {
        return Ok(None);
    }
    match text.parse::<u32>() {
        Ok(value) if range.contains(&value) => Ok(Some(value)),
        _ => Err(bad_argument(format!(
            "{field} takes a whole number from {} to {}, or -, not {text}",
            range.start(),
            range.end()
        ))),
    }
}

/// **A number in a range, or `-` for none.** `is_finite` turns away `inf` and `NaN`, which
/// `parse` would otherwise read.
fn optional_real(
    field: &str,
    text: &str,
    range: &RangeInclusive<f32>,
) -> Result<Option<f32>, Refusal> {
    if text == NONE {
        return Ok(None);
    }
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() && range.contains(&value) => Ok(Some(value)),
        _ => Err(bad_argument(format!(
            "{field} takes a number from {} to {}, or -, not {text}",
            number(*range.start()),
            number(*range.end())
        ))),
    }
}

/// **A number in a range**, never empty: the vibration's three, whose 0 is a value, turning the
/// rule off, not "none".
fn real(field: &str, text: &str, range: &RangeInclusive<f32>) -> Result<f32, Refusal> {
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() && range.contains(&value) => Ok(value),
        _ => Err(bad_argument(format!(
            "{field} takes a number from {} to {}, not {text}",
            number(*range.start()),
            number(*range.end())
        ))),
    }
}

/// A word, as a name is made (a propeller's id, a material), or `-` for none.
fn optional_word(field: &str, text: &str) -> Result<String, Refusal> {
    if text == NONE {
        return Ok(String::new());
    }
    match is_name(text) {
        true => Ok(text.to_string()),
        false => Err(bad_argument(format!(
            "{field} takes 1 to {NAME_LONGEST} letters, digits, - and _, or -, not {text}"
        ))),
    }
}

/// `yes` or `no`.
fn yes_or_no(field: &str, text: &str) -> Result<bool, Refusal> {
    match text {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => Err(bad_argument(format!("{field} takes yes or no, not {text}"))),
    }
}

/// **A description**: printable ASCII, short enough that `experiment set description=` and it fit
/// a client's 200-byte line, or `-` for none.
fn description(text: &str) -> Result<String, Refusal> {
    if text == NONE {
        return Ok(String::new());
    }
    let longest = LINE_LONGEST - DESCRIPTION_COMMAND.len();
    if text.len() > longest {
        return Err(bad_argument(format!(
            "description takes at most {longest} characters, to fit a {LINE_LONGEST}-byte line, not {}",
            text.len()
        )));
    }
    for character in text.chars() {
        // `' '..='~'` is printable ASCII, the space to the tilde: no tab, no line end, no
        // character outside ASCII, which the lines and the files never carry.
        if !(' '..='~').contains(&character) {
            return Err(bad_argument(
                "description takes printable ASCII only".to_string(),
            ));
        }
    }
    Ok(text.to_string())
}

/// **An experiment's id, or `-` for none**: `<YYYY-MM-DD>_<HHMM>_<name>` (protocol.md, "Data
/// files"), or `<YYYY-MM-DD>_<HHMM>_dry_<name>` for a dry run.
fn experiment_id(field: &str, text: &str) -> Result<Option<String>, Refusal> {
    if text == NONE {
        return Ok(None);
    }
    match files::is_experiment_id(text) {
        true => Ok(Some(text.to_string())),
        false => Err(bad_argument(format!(
            "{field} takes an experiment's id, <YYYY-MM-DD>_<HHMM>_<name>, or -, not {text}"
        ))),
    }
}

/// **A number as the shortest text that reads back as the same `f32`**: `3000`, `1.24`, `21.5`,
/// `19.999`, never rounded. Rust's `{}` printing of a float does exactly that, with no exponent
/// and no `.0` on a whole number, as json.rs writes config.json's numbers.
fn number(value: f32) -> String {
    format!("{value}")
}

/// A number that may not be set: `-` until it is.
fn optional_number(value: Option<f32>) -> String {
    match value {
        Some(value) => number(value),
        None => NONE.to_string(),
    }
}

/// A text that may not be set: `-` until it is.
fn optional_text(text: &Option<String>) -> String {
    match text {
        Some(text) => text.clone(),
        None => NONE.to_string(),
    }
}

/// A text kept empty for none: `-` while it is.
fn text_or_none(text: &str) -> String {
    match text.is_empty() {
        true => NONE.to_string(),
        false => text.to_string(),
    }
}

/// `yes` or `no`.
fn yes_no(flag: bool) -> String {
    match flag {
        true => "yes".to_string(),
        false => "no".to_string(),
    }
}
