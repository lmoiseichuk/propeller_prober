//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's config.rs on the desktop** (protocol.md, "config.json"; "After a stop or a
//! reset"). An experiment's config.json is the device's as a `save` would write it -- the
//! parameters in use, `kv_source`, protocol.md's defaults, in a save's order -- with the values the
//! board used put where it could not take the file's; read back by the board's rule, it gives the
//! very buses, offsets and axes the device's file gave, so that Retry by id resumes the experiment
//! -- for a file empty, valid, or wrong in each way a hand can make it -- and every one of the
//! three the board took is in it as the device's file had it. `apply` takes a `kv_source` of null
//! as none set, with nothing to say. A first `save` writes the board's fallbacks as the defaults.
//! `config set`'s writer puts one member at its dotted path, making the objects missing on the
//! way, replaces a value in its place, keeps every other member in the file's order, refuses a
//! path through something that is not an object and a file past its bound, and reads the file
//! again before each whole write, which replaces the file rather than writing into it, so that a
//! second write keeps the first and a power cut leaves one of the two whole. `esc.settings` is
//! read by `config set`'s rule, as the check reads a base's. The three room sensors' temperature
//! offsets, the SHT45's, the BMP280's and the AHT20's, are read by `config set`'s rule too, one rule
//! for the three: 0 °C where none is set, written out as 0 beside the pressure's offset, and null in
//! the copy where the board refused the file's, which leaves the other two as they were.

// **The crates' own style, as crates/experiment's src/lib.rs explains it**: an `Option`'s two
// outcomes spelled out in a `match`, rather than folded into `?`. A test file is a crate of its
// own, so it allows the lint again.
#![allow(clippy::question_mark)]

use std::fs;

use experiment::axes::FIXED_AXES;
use experiment::json::{self, Json};
use experiment::members::{self, InUse, Value, FIXED_BUSES};
use experiment::{Position, VibrationLimits};
use firmware_host::config::{self, Config, Taken};
use firmware_host::drivers::card::TestCard;
use firmware_host::parameters::Parameters;

// --- reading the files ---------------------------------------------------------------------------

/// The device's config.json, read as the board reads it from the card.
fn device(text: &str) -> Config {
    match Config::from_bytes(text.as_bytes()) {
        Ok(config) => config,
        Err(why) => panic!("{text}: {why}"),
    }
}

/// A JSON text's top-level members, by the crate's reader.
fn members_of(text: &str) -> Vec<(String, Json)> {
    match json::parse(text) {
        Ok(Json::Object(top)) => top,
        other => panic!("not a JSON object: {other:?}\n{text}"),
    }
}

/// **A member by its dotted name**, each part a member of the object before it; `None` where one
/// on the way is missing or is not an object.
fn at<'a>(top: &'a [(String, Json)], name: &str) -> Option<&'a Json> {
    let parts: Vec<&str> = name.split('.').collect();
    let mut members = top;
    for (index, part) in parts.iter().enumerate() {
        let value = match json::member(members, part) {
            Some(value) => value,
            None => return None,
        };
        if index + 1 == parts.len() {
            return Some(value);
        }
        members = match value {
            Json::Object(inner) => inner,
            _ => return None,
        };
    }
    None
}

/// A number's value as the file keeps it: its text.
fn number(text: &str) -> Json {
    Json::Number(text.to_string())
}

/// A string's value.
fn text(words: &str) -> Json {
    Json::Text(words.to_string())
}

/// **The fixed buses as an experiment's config.json writes them**, all three, in their order.
fn fixed_buses() -> Json {
    Json::Object(vec![
        ("top".to_string(), number("1")),
        ("plane".to_string(), number("0")),
        ("bottom".to_string(), number("2")),
    ])
}

/// The bus member of a position, `microphone_buses.top`.
fn bus(position: Position) -> String {
    format!("microphone_buses.{}", position.word())
}

/// The offset member of a position, `calibration.microphone_offsets_db.top`.
fn offset(position: Position) -> String {
    format!("calibration.microphone_offsets_db.{}", position.word())
}

/// The axes' member.
const AXES: &str = "stand.vibration_axes";

// --- an experiment's copy ------------------------------------------------------------------------

/// What a case looks at once [`the_copy_resumes`] has passed.
struct Copied {
    /// The device's file, as the board takes the three members from it.
    device: Taken,
    /// The experiment's copy, as Retry by id takes them from it.
    copy: Taken,
    /// The copy's members, as written.
    members: Vec<(String, Json)>,
}

/// **An experiment's config.json, as Start writes it** and Retry by id reads it: journal.rs's
/// `config_text` -- the device's `experiment_base`, read and rendered again by the crate's JSON --
/// with none of the experiment's own members, which lie beside the device's and never among them;
/// then the text read back as the board reads an experiment's.
fn experiment_copy(device: &Config) -> (Vec<(String, Json)>, Config) {
    let base = device.experiment_base(&Parameters::new(), &device.kv_source());
    let top = members_of(&base);
    let rendered = json::render(&top);
    let copy = match Config::from_bytes(rendered.as_bytes()) {
        Ok(copy) => copy,
        Err(why) => panic!("the copy does not read back: {why}\n{rendered}"),
    };
    (top, copy)
}

/// **What Retry by id needs of the copy**, for a device's config.json given as `file`: read back
/// by the board's rule (`Config::taken`), the copy gives the very buses, offsets and axes the
/// device's file gave, fallbacks and all, so `members::resume_refusal` finds nothing to refuse;
/// and each of the three the board took from the device's file -- the buses, each offset, the
/// axes -- is in the copy exactly as the file had it, a member missing there missing here.
fn the_copy_resumes(file: &str) -> Copied {
    let device = device(file);
    let taken = device.taken();
    let (top, copy) = experiment_copy(&device);
    let copy_taken = copy.taken();
    assert_eq!(copy_taken.in_use(), taken.in_use(), "{file}");
    assert_eq!(
        members::resume_refusal(&copy_taken.in_use(), &taken.in_use()),
        None,
        "{file}"
    );
    let original = members_of(file);
    if taken.buses_refusal.is_none() {
        for position in Position::ALL {
            let name = bus(position);
            assert_eq!(at(&top, &name), at(&original, &name), "{file}: {name}");
        }
    }
    for position in Position::ALL {
        if taken.offsets_refusals[position.index()].is_none() {
            let name = offset(position);
            assert_eq!(at(&top, &name), at(&original, &name), "{file}: {name}");
        }
    }
    if taken.axes_refusal.is_none() {
        assert_eq!(at(&top, AXES), at(&original, AXES), "{file}: {AXES}");
    }
    Copied {
        device: taken,
        copy: copy_taken,
        members: top,
    }
}

/// **An empty file**: the board records on the fixed buses, with no offsets, in stand.md's axes;
/// the copy writes those buses and axes out, and reads back with nothing to fall back on. It is
/// laid out as a `save` lays a file out -- `parameters` first, then protocol.md's sections in
/// their order, each default in its place -- the values the board used written over the defaults
/// where they stand, never added after them.
#[test]
fn an_empty_file_has_its_fallbacks_written_out() {
    let copied = the_copy_resumes("{}");
    assert_eq!(copied.device.buses, FIXED_BUSES);
    assert_eq!(
        copied.device.buses_refusal,
        Some("microphone_buses.top is not set".to_string())
    );
    assert_eq!(copied.device.offsets_db, [0.0; 3]);
    assert_eq!(copied.device.offsets_refusals, [None, None, None]);
    assert_eq!(copied.device.axes, FIXED_AXES);
    assert_eq!(
        copied.device.axes_refusal,
        Some("stand.vibration_axes is not set".to_string())
    );
    assert_eq!(
        at(&copied.members, "microphone_buses"),
        Some(&fixed_buses())
    );
    assert_eq!(at(&copied.members, AXES), Some(&text("-x,y,-z")));
    assert_eq!(
        at(&copied.members, "calibration.microphone_offsets_db"),
        None
    );
    assert_eq!(copied.copy.buses_refusal, None);
    assert_eq!(copied.copy.axes_refusal, None);

    // The copy's top-level names in its order, each lent out of the copy as a `&str`.
    let mut names = Vec::new();
    for (name, _) in &copied.members {
        names.push(name.as_str());
    }
    assert_eq!(
        names,
        [
            "parameters",
            "microphone_buses",
            "charger_current_ma",
            "calibration",
            "stand"
        ]
    );
    assert_eq!(
        at(&copied.members, "stand"),
        Some(&Json::Object(vec![
            ("wake_radius_mm".to_string(), number("15")),
            ("wake_height_mm".to_string(), number("102")),
            ("vibration_axes".to_string(), text("-x,y,-z")),
        ]))
    );
}

/// **Valid members**, the buses moved, two offsets set, the axes turned: taken, and copied as the
/// file has them. The values Retry by id compares, `in_use`, are the file's own, each of the
/// three: none of them the fallback's.
#[test]
fn valid_members_are_copied_as_they_are() {
    let file = r#"{"microphone_buses": {"top": 2, "plane": 0, "bottom": 1},
        "calibration": {"microphone_offsets_db": {"top": 2.5, "plane": -1.25, "bottom": 0}},
        "stand": {"vibration_axes": "y,-x,z", "modes_hz": [212.5, 498]}}"#;
    let copied = the_copy_resumes(file);
    assert_eq!(copied.device.buses, [2, 0, 1]);
    assert_eq!(copied.device.offsets_db, [2.5, -1.25, 0.0]);
    assert_eq!(copied.device.axes.text(), "y,-x,z");
    assert_eq!(copied.device.buses_refusal, None);
    assert_eq!(copied.device.offsets_refusals, [None, None, None]);
    assert_eq!(copied.device.axes_refusal, None);
    assert_eq!(
        copied.device.in_use(),
        InUse {
            buses: [2, 0, 1],
            offsets_db: [2.5, -1.25, 0.0],
            axes: "y,-x,z".to_string(),
            room_temperature_offset_c: 0.0,
            bmp280_temperature_offset_c: 0.0,
            aht20_temperature_offset_c: 0.0,
        }
    );
    assert_eq!(
        at(&copied.members, "microphone_buses.top"),
        Some(&number("2"))
    );
    assert_eq!(
        at(&copied.members, "calibration.microphone_offsets_db.plane"),
        Some(&number("-1.25"))
    );
    assert_eq!(at(&copied.members, AXES), Some(&text("y,-x,z")));
    assert_eq!(
        at(&copied.members, "stand.modes_hz"),
        Some(&Json::Array(vec![number("212.5"), number("498")]))
    );
}

/// **An offset the board refused is null in the copy**, as 0 dB was taken off: one out of range,
/// one not a number, then one beyond `f32`'s reach, a boolean and a list -- and the offset the
/// board took between them stays as it was.
#[test]
fn a_refused_offset_is_null_in_the_copy() {
    let file = r#"{"calibration": {"microphone_offsets_db": {"top": 25, "plane": -1.25, "bottom": "abc"}}}"#;
    let copied = the_copy_resumes(file);
    assert_eq!(copied.device.offsets_db, [0.0, -1.25, 0.0]);
    assert_eq!(
        copied.device.offsets_refusals,
        [
            Some("calibration.microphone_offsets_db.top takes a number from -20 to 20, or - to clear it, not 25".to_string()),
            None,
            Some("calibration.microphone_offsets_db.bottom takes a number from -20 to 20, or - to clear it, not abc".to_string()),
        ]
    );
    assert_eq!(
        at(&copied.members, &offset(Position::Top)),
        Some(&Json::Null)
    );
    assert_eq!(
        at(&copied.members, &offset(Position::Plane)),
        Some(&number("-1.25"))
    );
    assert_eq!(
        at(&copied.members, &offset(Position::Bottom)),
        Some(&Json::Null)
    );
    assert_eq!(copied.copy.offsets_refusals, [None, None, None]);

    let file = r#"{"calibration": {"microphone_offsets_db": {"top": 1e999, "plane": true, "bottom": [1]}}}"#;
    let copied = the_copy_resumes(file);
    assert_eq!(copied.device.offsets_db, [0.0; 3]);
    for position in Position::ALL {
        assert!(copied.device.offsets_refusals[position.index()].is_some());
        assert_eq!(at(&copied.members, &offset(position)), Some(&Json::Null));
    }
    assert_eq!(copied.copy.offsets_refusals, [None, None, None]);
}

/// **Buses the board could not take become the fixed buses in the copy, all three**: two of them
/// set, two alike, one null -- each refused with its words, and the copy reading back the fixed
/// buses with nothing to fall back on.
#[test]
fn buses_refused_are_the_fixed_buses_in_the_copy() {
    for (file, refusal) in [
        (
            r#"{"microphone_buses": {"top": 0, "plane": 1}}"#,
            "microphone_buses.bottom is not set",
        ),
        (
            r#"{"microphone_buses": {"top": 2, "plane": 2, "bottom": 0}}"#,
            "microphone_buses puts both the top and the plane microphone on bus 2",
        ),
        (
            r#"{"microphone_buses": {"top": null, "plane": 0, "bottom": 2}}"#,
            "microphone_buses.top is not set",
        ),
    ] {
        let copied = the_copy_resumes(file);
        assert_eq!(copied.device.buses, FIXED_BUSES, "{file}");
        assert_eq!(
            copied.device.buses_refusal,
            Some(refusal.to_string()),
            "{file}"
        );
        assert_eq!(
            at(&copied.members, "microphone_buses"),
            Some(&fixed_buses()),
            "{file}"
        );
        assert_eq!(copied.copy.buses, FIXED_BUSES, "{file}");
        assert_eq!(copied.copy.buses_refusal, None, "{file}");
    }
}

/// **Axes the board could not take are stand.md's in the copy**, `-x,y,-z`: a left-handed set,
/// none at all, a null, a `-` -- the stand's other members kept.
#[test]
fn axes_refused_are_stand_mds_in_the_copy() {
    for (file, refusal) in [
        (
            r#"{"stand": {"vibration_axes": "x,y,-z"}}"#,
            "stand.vibration_axes takes a right-handed set, and x,y,-z is left-handed, a mirror: turn one axis round, or swap two",
        ),
        (
            r#"{"stand": {"modes_hz": [212.5, 498]}}"#,
            "stand.vibration_axes is not set",
        ),
        (
            r#"{"stand": {"vibration_axes": null}}"#,
            "stand.vibration_axes is not set",
        ),
        (
            r#"{"stand": {"vibration_axes": "-"}}"#,
            "stand.vibration_axes is not set",
        ),
    ] {
        let copied = the_copy_resumes(file);
        assert_eq!(copied.device.axes, FIXED_AXES, "{file}");
        assert_eq!(copied.device.axes_refusal, Some(refusal.to_string()), "{file}");
        assert_eq!(at(&copied.members, AXES), Some(&text("-x,y,-z")), "{file}");
        assert_eq!(copied.copy.axes, FIXED_AXES, "{file}");
        assert_eq!(copied.copy.axes_refusal, None, "{file}");
    }
    let copied = the_copy_resumes(r#"{"stand": {"modes_hz": [212.5, 498]}}"#);
    assert_eq!(
        at(&copied.members, "stand.modes_hz"),
        Some(&Json::Array(vec![number("212.5"), number("498")]))
    );
}

/// **Values a hand wrote another way, which the board takes**: offsets as texts, a `+`, spaces and
/// a `-`; the buses as texts, a `+` and a leading zero; the axes with spaces around each word. Each
/// is taken, and copied as the file has it, not as the board reads it.
#[test]
fn values_written_as_text_are_taken_and_copied_as_written() {
    let copied = the_copy_resumes(
        r#"{"calibration": {"microphone_offsets_db": {"top": "+2.5", "plane": " .5 ", "bottom": "-"}}}"#,
    );
    assert_eq!(copied.device.offsets_db, [2.5, 0.5, 0.0]);
    assert_eq!(copied.device.offsets_refusals, [None, None, None]);
    assert_eq!(
        at(&copied.members, &offset(Position::Top)),
        Some(&text("+2.5"))
    );
    assert_eq!(
        at(&copied.members, &offset(Position::Plane)),
        Some(&text(" .5 "))
    );
    assert_eq!(
        at(&copied.members, &offset(Position::Bottom)),
        Some(&text("-"))
    );

    let copied =
        the_copy_resumes(r#"{"microphone_buses": {"top": "1", "plane": "+0", "bottom": "02"}}"#);
    assert_eq!(copied.device.buses, [1, 0, 2]);
    assert_eq!(copied.device.buses_refusal, None);
    assert_eq!(
        at(&copied.members, &bus(Position::Plane)),
        Some(&text("+0"))
    );
    assert_eq!(
        at(&copied.members, &bus(Position::Bottom)),
        Some(&text("02"))
    );

    let copied = the_copy_resumes(r#"{"stand": {"vibration_axes": " -x , y , -z "}}"#);
    assert_eq!(copied.device.axes, FIXED_AXES);
    assert_eq!(copied.device.axes_refusal, None);
    assert_eq!(at(&copied.members, AXES), Some(&text(" -x , y , -z ")));
}

/// **A section a hand made something other than an object**: the buses as a list and the stand as
/// a word, which the board cannot read the members from, so it falls back, and cannot write them
/// into, so they stay as the hand wrote them -- the copy then falling back alike; the offsets as
/// a number, which leaves each position with none set, 0 dB, copied as it is.
#[test]
fn a_section_that_is_not_an_object_stays_as_written() {
    let copied = the_copy_resumes(r#"{"microphone_buses": [1, 0, 2], "stand": "upright"}"#);
    assert_eq!(copied.device.buses, FIXED_BUSES);
    assert_eq!(
        copied.device.buses_refusal,
        Some("microphone_buses.top is not set".to_string())
    );
    assert_eq!(copied.device.axes, FIXED_AXES);
    assert_eq!(
        at(&copied.members, "microphone_buses"),
        Some(&Json::Array(vec![number("1"), number("0"), number("2")]))
    );
    assert_eq!(at(&copied.members, "stand"), Some(&text("upright")));
    assert_eq!(copied.copy.buses_refusal, copied.device.buses_refusal);
    assert_eq!(copied.copy.axes_refusal, copied.device.axes_refusal);

    let copied = the_copy_resumes(r#"{"calibration": {"microphone_offsets_db": 3}}"#);
    assert_eq!(copied.device.offsets_db, [0.0; 3]);
    assert_eq!(copied.device.offsets_refusals, [None, None, None]);
    assert_eq!(
        at(&copied.members, "calibration.microphone_offsets_db"),
        Some(&number("3"))
    );
}

/// **The copy holds the parameters the experiment ran with**, as a `save` would write them: the
/// file's kv as `apply` took it, a dwell `set` since boot that the file does not hold yet, and the
/// baseline's `kv_source` beside kv, never `nominal` in its place; and protocol.md's defaults where
/// the file has none, the charger's currents among them.
#[test]
fn the_copy_holds_the_parameters_in_use_and_the_defaults() {
    let file = device(r#"{"parameters": {"kv": 3100, "kv_source": "2026-12-20_1010_base1"}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(
        file.apply(&mut parameters, false, &[]),
        Vec::<String>::new()
    );
    // A client's `set` since boot, not saved: in use, and in no file yet.
    if let Err((code, why)) = parameters.set("dwell_s", "12", false) {
        panic!("dwell_s: {code} {why}");
    }
    let top = members_of(&file.experiment_base(&parameters, &file.kv_source()));
    assert_eq!(at(&top, "parameters.kv"), Some(&number("3100")));
    assert_eq!(at(&top, "parameters.dwell_s"), Some(&number("12")));
    assert_eq!(
        at(&top, "parameters.kv_source"),
        Some(&text("2026-12-20_1010_base1"))
    );
    assert_eq!(at(&top, "charger_current_ma.5"), Some(&number("3000")));
}

// --- the kept parameters ----------------------------------------------------------------------

/// **The watch on power's floor is a kept parameter**: 1 W by default, `get` to the hundredth,
/// `set` from 0 to 10 W while armed too -- no higher, a quarter of the 40 W hard limit, as a
/// floor near a point's whole power leaves it unwatched -- read from a config.json and written
/// into an experiment's copy; a value out of its range is said and the default kept.
#[test]
fn the_power_watch_s_floor_is_kept() {
    let mut parameters = Parameters::new();
    assert_eq!(parameters.get("watch_power_floor_w"), Some("1".to_string()));
    assert_eq!(parameters.set("watch_power_floor_w", "0.75", true), Ok(()));
    assert_eq!(
        parameters.get("watch_power_floor_w"),
        Some("0.75".to_string())
    );
    assert_eq!(parameters.set("watch_power_floor_w", "10", false), Ok(()));
    assert_eq!(parameters.set("watch_power_floor_w", "0", false), Ok(()));
    assert!(parameters
        .set("watch_power_floor_w", "10.5", false)
        .is_err());
    assert!(parameters.set("watch_power_floor_w", "-1", false).is_err());
    assert_eq!(parameters.get("watch_power_floor_w"), Some("0".to_string()));
    assert!(config::KEPT.contains(&"watch_power_floor_w"));

    let file = device(r#"{"parameters": {"watch_power_floor_w": 1.5}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(
        file.apply(&mut parameters, false, &[]),
        Vec::<String>::new()
    );
    assert_eq!(parameters.watch_power_floor_w, 1.5);
    let top = members_of(&file.experiment_base(&parameters, &file.kv_source()));
    assert_eq!(
        at(&top, "parameters.watch_power_floor_w"),
        Some(&number("1.5"))
    );

    let wrong = device(r#"{"parameters": {"watch_power_floor_w": 50}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(wrong.apply(&mut parameters, false, &[]).len(), 1);
    assert_eq!(parameters.watch_power_floor_w, 1.0);
}

/// **The watch on thrust's floor is a kept parameter**: 0.1 g by default, `get` to the
/// thousandth, `set` from 0 to 10 g while armed too, read from a config.json and written into an
/// experiment's copy; a value out of its range is said and the default kept.
#[test]
fn the_thrust_watch_s_floor_is_kept() {
    let mut parameters = Parameters::new();
    assert_eq!(
        parameters.get("watch_thrust_floor_g"),
        Some("0.1".to_string())
    );
    assert_eq!(parameters.set("watch_thrust_floor_g", "0.05", true), Ok(()));
    assert_eq!(
        parameters.get("watch_thrust_floor_g"),
        Some("0.05".to_string())
    );
    assert_eq!(parameters.set("watch_thrust_floor_g", "10", false), Ok(()));
    assert_eq!(parameters.set("watch_thrust_floor_g", "0", false), Ok(()));
    assert!(parameters
        .set("watch_thrust_floor_g", "10.5", false)
        .is_err());
    assert!(parameters
        .set("watch_thrust_floor_g", "-0.1", false)
        .is_err());
    assert_eq!(
        parameters.get("watch_thrust_floor_g"),
        Some("0".to_string())
    );
    assert!(config::KEPT.contains(&"watch_thrust_floor_g"));

    let file = device(r#"{"parameters": {"watch_thrust_floor_g": 0.25}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(
        file.apply(&mut parameters, false, &[]),
        Vec::<String>::new()
    );
    assert_eq!(parameters.watch_thrust_floor_g, 0.25);
    let top = members_of(&file.experiment_base(&parameters, &file.kv_source()));
    assert_eq!(
        at(&top, "parameters.watch_thrust_floor_g"),
        Some(&number("0.25"))
    );

    let wrong = device(r#"{"parameters": {"watch_thrust_floor_g": 50}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(wrong.apply(&mut parameters, false, &[]).len(), 1);
    assert_eq!(parameters.watch_thrust_floor_g, 0.1);
}

/// **The vibration's watch and ceiling are kept parameters**, the defaults a new experiment's
/// draft starts from: 100 %, 1 g and 11 g, the experiment crate's own defaults, `set` within the
/// draft's ranges while armed too -- 0 to 1,000 %, 0 to 16 g, 0 to 16 g -- read from a config.json,
/// written into an experiment's copy, and handed to a draft whole; a value out of its range is said
/// and the default kept.
#[test]
fn the_vibration_s_watch_and_ceiling_are_kept() {
    let mut parameters = Parameters::new();
    assert_eq!(
        parameters.get("watch_vibration_percent"),
        Some("100".to_string())
    );
    assert_eq!(
        parameters.get("watch_vibration_floor_g"),
        Some("1".to_string())
    );
    assert_eq!(parameters.get("vibration_limit_g"), Some("11".to_string()));
    assert_eq!(parameters.vibration_limits(), VibrationLimits::default());
    for name in [
        "watch_vibration_percent",
        "watch_vibration_floor_g",
        "vibration_limit_g",
    ] {
        assert!(config::KEPT.contains(&name), "{name}");
        assert_eq!(parameters.set(name, "0", true), Ok(()), "{name}");
        assert!(parameters.set(name, "-1", false).is_err(), "{name}");
    }
    assert_eq!(
        parameters.set("watch_vibration_percent", "1000", false),
        Ok(())
    );
    assert!(parameters
        .set("watch_vibration_percent", "1000.5", false)
        .is_err());
    assert_eq!(
        parameters.set("watch_vibration_floor_g", "16", false),
        Ok(())
    );
    assert!(parameters
        .set("watch_vibration_floor_g", "16.5", false)
        .is_err());
    assert_eq!(parameters.set("vibration_limit_g", "15.5", false), Ok(()));
    assert!(parameters.set("vibration_limit_g", "17", false).is_err());
    assert_eq!(
        parameters.vibration_limits(),
        VibrationLimits {
            watch_percent: 1000.0,
            watch_floor_g: 16.0,
            limit_g: 15.5,
        }
    );

    let file = device(
        r#"{"parameters": {"watch_vibration_percent": 150, "watch_vibration_floor_g": 0.5, "vibration_limit_g": 14}}"#,
    );
    let mut parameters = Parameters::new();
    assert_eq!(
        file.apply(&mut parameters, false, &[]),
        Vec::<String>::new()
    );
    assert_eq!(
        parameters.vibration_limits(),
        VibrationLimits {
            watch_percent: 150.0,
            watch_floor_g: 0.5,
            limit_g: 14.0,
        }
    );
    let top = members_of(&file.experiment_base(&parameters, &file.kv_source()));
    assert_eq!(
        at(&top, "parameters.vibration_limit_g"),
        Some(&number("14"))
    );
    assert_eq!(
        at(&top, "parameters.watch_vibration_floor_g"),
        Some(&number("0.5"))
    );

    let wrong = device(r#"{"parameters": {"vibration_limit_g": 40}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(wrong.apply(&mut parameters, false, &[]).len(), 1);
    assert_eq!(parameters.vibration_limit_g, 11.0);
}

/// **`kv_source` set to null** is none set, as `config set` with `-` leaves it: `nominal`, with
/// nothing to say, the kept parameters beside it taken; one that is not one word is said.
#[test]
fn a_kv_source_of_null_is_none_set_with_nothing_to_say() {
    let file = device(r#"{"parameters": {"kv": 3100, "kv_source": null}}"#);
    let mut parameters = Parameters::new();
    assert_eq!(
        file.apply(&mut parameters, false, &[]),
        Vec::<String>::new()
    );
    assert_eq!(file.kv_source(), config::NOMINAL);
    assert_eq!(parameters.get("kv"), Some("3100".to_string()));
    let wrong = device(r#"{"parameters": {"kv_source": "my base"}}"#);
    assert_eq!(
        wrong.apply(&mut Parameters::new(), false, &[]),
        vec!["kv_source=\"my base\" is not one word: nominal in use".to_string()]
    );
}

/// **The ESC's settings as the check reads today's**: held to the rule `config set` holds a typed
/// one to -- 1 to 160 characters of printable ASCII, no `"` or `\`, trimmed -- as the experiment
/// crate's `check::base_conditions` holds a base's, so that a file edited by hand reads the same on
/// both sides; any other value, `-` included, is none.
#[test]
fn the_escs_settings_are_read_by_config_sets_rule() {
    let settings =
        |value: &str| device(&format!(r#"{{"esc": {{"settings": {value}}}}}"#)).esc_settings();
    let longest = "x".repeat(160);
    assert_eq!(
        settings(r#""coast, 30% start""#),
        Some("coast, 30% start".to_string())
    );
    assert_eq!(settings(r#"" brake ""#), Some("brake".to_string()));
    assert_eq!(settings(&format!("\"{longest}\"")), Some(longest.clone()));
    for refused in [
        format!("\"{longest}x\""),
        r#""say \"hi\"""#.to_string(),
        r#""two\nlines""#.to_string(),
        r#""-""#.to_string(),
        r#""""#.to_string(),
        "5".to_string(),
        "null".to_string(),
    ] {
        assert_eq!(settings(&refused), None, "{refused}");
    }
    assert_eq!(device("{}").esc_settings(), None);
}

/// **The motor's lowest steady speed is read by `config set`'s rule**, 100 to 50,000 RPM: the
/// speed loop's spin-up from rest aims at it, and a file edited by hand to 0, a negative speed
/// or one out of range would otherwise reach the motor -- 0 turns the spin-up off, and the loop
/// would ramp from rest as it did before there was one. Any such value, a text or a value not
/// set, is none, and `speed` above zero is refused.
#[test]
fn the_lowest_steady_speed_is_read_by_config_sets_rule() {
    let lowest = |value: &str| {
        device(&format!(r#"{{"motor": {{"lowest_steady_rpm": {value}}}}}"#)).lowest_steady_rpm()
    };
    assert_eq!(lowest("1800"), Some(1_800.0));
    assert_eq!(lowest("100"), Some(100.0));
    assert_eq!(lowest("50000"), Some(50_000.0));
    assert_eq!(lowest("1.8e3"), Some(1_800.0));
    for refused in ["0", "-1800", "99.9", "50001", "1e999", r#""1800""#, "null"] {
        assert_eq!(lowest(refused), None, "{refused}");
    }
    assert_eq!(device("{}").lowest_steady_rpm(), None);
    assert_eq!(device(r#"{"motor": 5}"#).lowest_steady_rpm(), None);
}

// --- config set's writer ------------------------------------------------------------------------

/// Put a file on the test's card.
fn put(card: &TestCard, name: &str, contents: &str) {
    if let Err(error) = fs::write(card.file(name), contents) {
        panic!("{name} not written: {error}");
    }
}

/// A file on the test's card, as text.
fn read(card: &TestCard, name: &str) -> String {
    match fs::read_to_string(card.file(name)) {
        Ok(contents) => contents,
        Err(error) => panic!("{name} not read: {error}"),
    }
}

/// `config set`'s write, which must be taken.
fn write(name: &str, value: Value) -> Config {
    match config::write_member(name, &value) {
        Ok(written) => written,
        Err((code, why)) => panic!("{name}: {code} {why}"),
    }
}

/// **`set_member` makes every object missing on the way**, and puts the member at the end of the
/// one it lies in.
#[test]
fn set_member_makes_the_objects_missing_on_the_way() {
    let mut file = Config::empty();
    let value = Value::Number("-81234.5".to_string());
    assert_eq!(
        file.set_member("calibration.averages_counts.pan", &value),
        Ok(())
    );
    assert_eq!(
        file.member_text("calibration.averages_counts.pan"),
        "-81234.5"
    );
    assert_eq!(
        file.set_member("calibration.averages_counts.weight", &Value::Null),
        Ok(())
    );
    assert_eq!(
        file.member_text("calibration.averages_counts"),
        "{\"pan\":%20-81234.5,%20\"weight\":%20null}"
    );
}

/// **`set_member` replaces a value in its place**, never adding a second member of its name, and
/// keeps the members beside it.
#[test]
fn set_member_replaces_a_value_in_its_place() {
    let mut file =
        device(r#"{"stand": {"vibration_axes": "-x,y,-z", "modes_hz": [212.5]}, "note": "kept"}"#);
    let value = Value::Text("y,-x,z".to_string());
    assert_eq!(file.set_member(AXES, &value), Ok(()));
    assert_eq!(file.member_text(AXES), "y,-x,z");
    assert_eq!(file.member_text("stand.modes_hz"), "212.5");
    assert_eq!(file.member_text("note"), "kept");
    // The whole object, which shows the order and each name once: the value where the old one
    // was, still before `modes_hz`, and no second `vibration_axes` after it.
    assert_eq!(
        file.member_text("stand"),
        "{\"vibration_axes\":%20\"y,-x,z\",%20\"modes_hz\":%20[212.5]}"
    );
}

/// **A path through something that is not an object is refused**, which only a hand could have
/// made, and the file is left as it is.
#[test]
fn set_member_refuses_a_path_through_a_value_that_is_not_an_object() {
    let mut file = device(r#"{"stand": "upright", "calibration": {"microphone_offsets_db": 3}}"#);
    assert_eq!(
        file.set_member(AXES, &Value::Text("-x,y,-z".to_string())),
        Err("config.json's stand is not an object, so stand.vibration_axes cannot go in it: correct the file on a computer".to_string())
    );
    assert_eq!(
        file.set_member(&offset(Position::Top), &Value::Number("2.5".to_string())),
        Err("config.json's calibration.microphone_offsets_db is not an object, so calibration.microphone_offsets_db.top cannot go in it: correct the file on a computer".to_string())
    );
    assert_eq!(file.member_text("stand"), "upright");
    assert_eq!(file.member_text("calibration.microphone_offsets_db"), "3");
}

/// **One member written, every other kept in the file's order**: the card's file read, the member
/// put in its place, the file written whole, with no `.new` left behind; set again, still one.
#[test]
fn write_member_keeps_every_other_member_in_the_files_order() {
    let card = TestCard::new("write_member_keeps_every_other_member_in_the_files_order");
    put(
        &card,
        config::NAME,
        r#"{"parameters": {"kv": 2900, "kv_source": "nominal"}, "note": "kept", "stand": {"modes_hz": [212.5, 498], "vibration_axes": "-x,y,-z", "wake_radius_mm": 15}, "zeta": [1, 2]}"#,
    );
    let expected = r#"{
  "parameters": {"kv": 2900, "kv_source": "nominal"},
  "note": "kept",
  "stand": {
    "modes_hz": [212.5, 498],
    "vibration_axes": "y,-x,z",
    "wake_radius_mm": 15
  },
  "zeta": [1, 2]
}
"#;
    let written = write(AXES, Value::Text("y,-x,z".to_string()));
    assert_eq!(read(&card, config::NAME), expected);
    assert_eq!(written.member_text(AXES), "y,-x,z");
    assert!(!card.file("config.json.new").exists());
    // The same member again: replaced again, the file as before.
    write(AXES, Value::Text("x,y,z".to_string()));
    write(AXES, Value::Text("y,-x,z".to_string()));
    assert_eq!(read(&card, config::NAME), expected);
}

/// **The write replaces the file rather than writing into it**: the whole text goes to
/// `config.json.new`, which is renamed over the old file once synced, so that a power cut at any
/// moment leaves the old file or the new one whole, never one cut short. A second name for the
/// old file shows it -- a hard link, which the desktop's file system has and the card's has not:
/// once the write is done it still reads the old text, which a write into the file itself would
/// have changed under both names.
#[test]
fn write_member_replaces_the_file_rather_than_writing_into_it() {
    let card = TestCard::new("write_member_replaces_the_file_rather_than_writing_into_it");
    put(&card, config::NAME, r#"{"note": "old"}"#);
    // `hard_link` makes `old.json` a second name for the same contents: both read alike until one
    // of the names is removed or has another file renamed onto it.
    if let Err(error) = fs::hard_link(card.file(config::NAME), card.file("old.json")) {
        panic!("no second name for the old file: {error}");
    }
    write(AXES, Value::Text("-x,y,-z".to_string()));
    assert_eq!(read(&card, "old.json"), r#"{"note": "old"}"#);
    assert_eq!(
        read(&card, config::NAME),
        "{\n  \"note\": \"old\",\n  \"stand\": {\"vibration_axes\": \"-x,y,-z\"}\n}\n"
    );
}

/// **Each write reads the file again**, so a second write keeps the first, and a file edited on
/// a computer between them keeps the edit: the objects made where none were, `parameters` first
/// as `save` puts it, the path's own as they come; and the file the board's path names.
#[test]
fn a_second_write_keeps_the_first() {
    let card = TestCard::new("a_second_write_keeps_the_first");
    assert_eq!(
        config::path(),
        card.file(config::NAME).display().to_string()
    );
    // No file yet: one is made, holding this member alone.
    write(&offset(Position::Top), Value::Number("2.5".to_string()));
    assert_eq!(
        read(&card, config::NAME),
        "{\n  \"calibration\": {\n    \"microphone_offsets_db\": {\"top\": 2.5}\n  }\n}\n"
    );
    write(AXES, Value::Text("y,-x,z".to_string()));
    // Edited on a computer, the card ejected and mounted again.
    let edited = read(&card, config::NAME).replace(
        "\n  \"stand\"",
        "\n  \"note\": \"edited on a computer\",\n  \"stand\"",
    );
    put(&card, config::NAME, &edited);
    let written = write(
        "parameters.kv_source",
        Value::Text("2026-12-20_1010_base1".to_string()),
    );
    let expected = r#"{
  "parameters": {"kv_source": "2026-12-20_1010_base1"},
  "calibration": {
    "microphone_offsets_db": {"top": 2.5}
  },
  "note": "edited on a computer",
  "stand": {"vibration_axes": "y,-x,z"}
}
"#;
    assert_eq!(read(&card, config::NAME), expected);
    assert_eq!(written.member_text("note"), "edited%20on%20a%20computer");
    assert_eq!(written.member_text(&offset(Position::Top)), "2.5");
    assert!(!card.file("config.json.new").exists());
}

/// **A write a power cut interrupted is finished before the next**, as at boot: a whole `.new`
/// becomes the file, and the member goes into it; one cut short goes, and the member goes into the
/// old file, which was kept.
#[test]
fn an_interrupted_write_is_finished_first() {
    let card = TestCard::new("an_interrupted_write_is_finished_first");
    put(&card, config::NAME, r#"{"note": "old"}"#);
    put(&card, "config.json.new", r#"{"note": "new"}"#);
    write(AXES, Value::Text("-x,y,-z".to_string()));
    assert_eq!(
        read(&card, config::NAME),
        "{\n  \"note\": \"new\",\n  \"stand\": {\"vibration_axes\": \"-x,y,-z\"}\n}\n"
    );
    assert!(!card.file("config.json.new").exists());

    put(&card, config::NAME, r#"{"note": "old"}"#);
    put(&card, "config.json.new", r#"{"note": "ne"#);
    write(AXES, Value::Text("-x,y,-z".to_string()));
    assert_eq!(
        read(&card, config::NAME),
        "{\n  \"note\": \"old\",\n  \"stand\": {\"vibration_axes\": \"-x,y,-z\"}\n}\n"
    );
    assert!(!card.file("config.json.new").exists());
}

/// **A file the writer cannot use is left alone**: one that is not JSON, refused with its line and
/// column, as `save` is the one that sets an unreadable file aside; one whose path runs through
/// something that is not an object, refused with set_member's words.
#[test]
fn write_member_leaves_a_file_it_cannot_use_alone() {
    let card = TestCard::new("write_member_leaves_a_file_it_cannot_use_alone");
    put(&card, config::NAME, "not json");
    match config::write_member(AXES, &Value::Text("-x,y,-z".to_string())) {
        Ok(_) => panic!("an unreadable file was written"),
        Err((code, why)) => {
            assert_eq!(code, "refused");
            assert_eq!(why, "config.json is unreadable, line 1, column 1: expected a value: Save writes a new one, this one kept as config.json.bad");
        }
    }
    assert_eq!(read(&card, config::NAME), "not json");

    put(&card, config::NAME, r#"{"stand": "upright"}"#);
    match config::write_member(AXES, &Value::Text("-x,y,-z".to_string())) {
        Ok(_) => panic!("a member was written through a word"),
        Err((code, why)) => {
            assert_eq!(code, "refused");
            assert!(
                why.starts_with("config.json's stand is not an object"),
                "{why}"
            );
        }
    }
    assert_eq!(read(&card, config::NAME), r#"{"stand": "upright"}"#);
}

/// **A write that would take the file past its bound is refused**, as the next boot would refuse
/// the file as no config.json at all; nothing is written, the old file kept.
#[test]
fn write_member_refuses_a_file_past_the_bound() {
    let card = TestCard::new("write_member_refuses_a_file_past_the_bound");
    put(&card, config::NAME, r#"{"note": "kept"}"#);
    let long = Value::Text("x".repeat(config::LARGEST_FILE));
    match config::write_member("note", &long) {
        Ok(_) => panic!("a file past the bound was written"),
        Err((code, why)) => {
            assert_eq!(code, "refused");
            assert_eq!(
                why,
                "config.json would pass the 16384 bytes a config.json may have"
            );
        }
    }
    assert_eq!(read(&card, config::NAME), r#"{"note": "kept"}"#);
    assert!(!card.file("config.json.new").exists());
}

// --- save ----------------------------------------------------------------------------------------

/// **A first `save` writes the board's fallbacks as the defaults**: on a card with no config.json,
/// the file it writes holds `microphone_buses` as the fixed buses and `stand.vibration_axes` as
/// stand.md's axes, so that the board takes them with nothing to say and records as it did before
/// there was a file -- no microphone moved to another bus, no axis turned.
#[test]
fn a_first_save_writes_the_fallbacks_as_the_defaults() {
    let card = TestCard::new("a_first_save_writes_the_fallbacks_as_the_defaults");
    if let Err(why) = config::save(&Parameters::new(), config::NOMINAL) {
        panic!("not saved: {why}");
    }
    let taken = device(&read(&card, config::NAME)).taken();
    assert_eq!(taken.buses, FIXED_BUSES);
    assert_eq!(taken.buses_refusal, None);
    assert_eq!(taken.axes, FIXED_AXES);
    assert_eq!(taken.axes_refusal, None);
    assert_eq!(taken.room_temperature_offset_c, 0.0);
    assert_eq!(taken.room_temperature_offset_refusal, None);
    assert_eq!(taken.bmp280_temperature_offset_c, 0.0);
    assert_eq!(taken.bmp280_temperature_offset_refusal, None);
    assert_eq!(taken.aht20_temperature_offset_c, 0.0);
    assert_eq!(taken.aht20_temperature_offset_refusal, None);
    // Each written out as 0, a whole number, as the room's always has been.
    let saved = members_of(&read(&card, config::NAME));
    for name in [
        config::ROOM_TEMPERATURE_OFFSET,
        config::BMP280_TEMPERATURE_OFFSET,
        config::AHT20_TEMPERATURE_OFFSET,
    ] {
        assert_eq!(at(&saved, name), Some(&number("0")), "{name}");
    }
}

/// **The room's temperature offset, by `config set`'s rule** (crates/experiment's members.rs and
/// air.rs): none set is 0 °C, the SHT45's own temperature, and the copy writes it out as 0 beside
/// the pressure's offset, as a `save` adds both; one set is taken and copied as the file has it,
/// a text a hand wrote too; a null is none set, with nothing to say; one the rule refuses -- out
/// of its -10 to 10 °C, a word, a boolean -- is 0 °C with why, and null in the copy, as the 0 °C
/// the board added, which Retry by id then reads back with nothing to refuse.
#[test]
fn the_rooms_temperature_offset_is_read_by_config_sets_rule() {
    let offset_member = config::ROOM_TEMPERATURE_OFFSET;
    assert_eq!(offset_member, "calibration.room_temperature_offset_c");
    let copied = the_copy_resumes("{}");
    assert_eq!(copied.device.room_temperature_offset_c, 0.0);
    assert_eq!(copied.device.room_temperature_offset_refusal, None);
    assert_eq!(at(&copied.members, offset_member), Some(&number("0")));
    assert_eq!(
        at(&copied.members, "calibration.room_pressure_offset_pa"),
        Some(&number("0"))
    );

    let copied = the_copy_resumes(r#"{"calibration": {"room_temperature_offset_c": -3}}"#);
    assert_eq!(copied.device.room_temperature_offset_c, -3.0);
    assert_eq!(copied.device.room_temperature_offset_refusal, None);
    assert_eq!(copied.device.in_use().room_temperature_offset_c, -3.0);
    assert_eq!(at(&copied.members, offset_member), Some(&number("-3")));

    let copied = the_copy_resumes(r#"{"calibration": {"room_temperature_offset_c": " -2.5 "}}"#);
    assert_eq!(copied.device.room_temperature_offset_c, -2.5);
    assert_eq!(at(&copied.members, offset_member), Some(&text(" -2.5 ")));

    let copied = the_copy_resumes(r#"{"calibration": {"room_temperature_offset_c": null}}"#);
    assert_eq!(copied.device.room_temperature_offset_c, 0.0);
    assert_eq!(copied.device.room_temperature_offset_refusal, None);
    assert_eq!(at(&copied.members, offset_member), Some(&Json::Null));

    for (file, typed) in [
        (
            r#"{"calibration": {"room_temperature_offset_c": 12}}"#,
            "12",
        ),
        (
            r#"{"calibration": {"room_temperature_offset_c": -10.5}}"#,
            "-10.5",
        ),
        (
            r#"{"calibration": {"room_temperature_offset_c": "warm"}}"#,
            "warm",
        ),
        (
            r#"{"calibration": {"room_temperature_offset_c": true}}"#,
            "true",
        ),
    ] {
        let copied = the_copy_resumes(file);
        assert_eq!(copied.device.room_temperature_offset_c, 0.0, "{file}");
        assert_eq!(
            copied.device.room_temperature_offset_refusal,
            Some(format!(
                "calibration.room_temperature_offset_c takes a number from -10 to 10, or - to clear it, not {typed}"
            )),
            "{file}"
        );
        assert_eq!(
            at(&copied.members, offset_member),
            Some(&Json::Null),
            "{file}"
        );
        assert_eq!(copied.copy.room_temperature_offset_refusal, None, "{file}");
    }
}

/// **A room sensor's offset as a test looks at it**: its value and its refusal in a [`Taken`].
type OffsetOf = fn(&Taken) -> (f32, Option<String>);

/// The BMP280's, from a `Taken`.
fn bmp280_offset(taken: &Taken) -> (f32, Option<String>) {
    (
        taken.bmp280_temperature_offset_c,
        taken.bmp280_temperature_offset_refusal.clone(),
    )
}

/// The AHT20's, from a `Taken`.
fn aht20_offset(taken: &Taken) -> (f32, Option<String>) {
    (
        taken.aht20_temperature_offset_c,
        taken.aht20_temperature_offset_refusal.clone(),
    )
}

/// **The BMP280's and the AHT20's temperature offsets, by the room's rule**, each case of
/// [`the_rooms_temperature_offset_is_read_by_config_sets_rule`] again for each: none set is 0 °C,
/// the part's own temperature, written out as 0 in the copy; the bench's -3 taken, in `in_use` too,
/// and copied as the file has it, a text a hand wrote too; a null none set, with nothing to say;
/// one the rule refuses -- out of its -10 to 10 °C, a word, a boolean -- 0 °C with why, null in the
/// copy, and read back with nothing to refuse. Neither touches the other two.
#[test]
fn the_bmp280s_and_the_aht20s_offsets_are_read_by_config_sets_rule() {
    let parts: [(&str, &str, OffsetOf); 2] = [
        (
            config::BMP280_TEMPERATURE_OFFSET,
            "bmp280_temperature_offset_c",
            bmp280_offset,
        ),
        (
            config::AHT20_TEMPERATURE_OFFSET,
            "aht20_temperature_offset_c",
            aht20_offset,
        ),
    ];
    assert_eq!(parts[0].0, "calibration.bmp280_temperature_offset_c");
    assert_eq!(parts[1].0, "calibration.aht20_temperature_offset_c");
    for (member, key, offset_of) in parts {
        let copied = the_copy_resumes("{}");
        assert_eq!(offset_of(&copied.device), (0.0, None), "{member}");
        assert_eq!(at(&copied.members, member), Some(&number("0")), "{member}");

        let file = format!(r#"{{"calibration": {{"{key}": -3}}}}"#);
        let copied = the_copy_resumes(&file);
        assert_eq!(offset_of(&copied.device), (-3.0, None), "{member}");
        assert_eq!(at(&copied.members, member), Some(&number("-3")), "{member}");
        // The SHT45's untouched beside it.
        assert_eq!(copied.device.room_temperature_offset_c, 0.0, "{member}");
        let in_use = copied.device.in_use();
        let in_use_offset = match key {
            "bmp280_temperature_offset_c" => in_use.bmp280_temperature_offset_c,
            _ => in_use.aht20_temperature_offset_c,
        };
        assert_eq!(in_use_offset, -3.0, "{member}");

        // A hundredth, as a later calibration may set: kept as typed, read as an `f32`.
        let file = format!(r#"{{"calibration": {{"{key}": -2.65}}}}"#);
        let copied = the_copy_resumes(&file);
        assert_eq!(offset_of(&copied.device), (-2.65, None), "{member}");

        let file = format!(r#"{{"calibration": {{"{key}": " -2.5 "}}}}"#);
        let copied = the_copy_resumes(&file);
        assert_eq!(offset_of(&copied.device), (-2.5, None), "{member}");
        assert_eq!(
            at(&copied.members, member),
            Some(&text(" -2.5 ")),
            "{member}"
        );

        let file = format!(r#"{{"calibration": {{"{key}": null}}}}"#);
        let copied = the_copy_resumes(&file);
        assert_eq!(offset_of(&copied.device), (0.0, None), "{member}");
        assert_eq!(at(&copied.members, member), Some(&Json::Null), "{member}");

        for (value, typed) in [
            ("12", "12"),
            ("-10.5", "-10.5"),
            (r#""warm""#, "warm"),
            ("true", "true"),
        ] {
            // The SHT45's set beside it, -3, stays as the file has it whatever this one is.
            let file = format!(
                r#"{{"calibration": {{"room_temperature_offset_c": -3, "{key}": {value}}}}}"#
            );
            let copied = the_copy_resumes(&file);
            assert_eq!(
                offset_of(&copied.device),
                (
                    0.0,
                    Some(format!(
                        "{member} takes a number from -10 to 10, or - to clear it, not {typed}"
                    ))
                ),
                "{file}"
            );
            assert_eq!(at(&copied.members, member), Some(&Json::Null), "{file}");
            assert_eq!(offset_of(&copied.copy), (0.0, None), "{file}");
            assert_eq!(copied.device.room_temperature_offset_c, -3.0, "{file}");
            assert_eq!(
                at(&copied.members, config::ROOM_TEMPERATURE_OFFSET),
                Some(&number("-3")),
                "{file}"
            );
        }
    }
}

/// **Each refused offset named with its member**, in the members' order, for the `config` warning
/// and the copy's nulls: the SHT45's, the BMP280's, the AHT20's.
#[test]
fn each_offsets_refusal_is_named_with_its_member() {
    let file = r#"{"calibration": {"room_temperature_offset_c": 11,
        "bmp280_temperature_offset_c": -3, "aht20_temperature_offset_c": "cold"}}"#;
    let taken = device(file).taken();
    let refusals = taken.temperature_offset_refusals();
    assert_eq!(refusals[0].0, config::ROOM_TEMPERATURE_OFFSET);
    assert_eq!(refusals[1].0, config::BMP280_TEMPERATURE_OFFSET);
    assert_eq!(refusals[2].0, config::AHT20_TEMPERATURE_OFFSET);
    assert_eq!(
        refusals[0].1,
        &Some(
            "calibration.room_temperature_offset_c takes a number from -10 to 10, or - to clear it, not 11"
                .to_string()
        )
    );
    assert_eq!(refusals[1].1, &None);
    assert_eq!(
        refusals[2].1,
        &Some(
            "calibration.aht20_temperature_offset_c takes a number from -10 to 10, or - to clear it, not cold"
                .to_string()
        )
    );
    assert_eq!(taken.bmp280_temperature_offset_c, -3.0);
}
