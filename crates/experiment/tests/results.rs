//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report, results.json, format 2** (src/results.rs; protocol.md, "The report"): a
//! run's summary and every dwell, made from points.csv, config.json, events.csv and the folder's
//! size alone. Each rule on its own: the dwells the sweep plans, the run's duration, g/W, which
//! files count on the card and the desktop's count of them, a range's least and greatest, the
//! room, the summary's counts and its best g/W, the codes of the stops and the warnings, config.json's
//! facts; then the whole document: its members' order, a run worked by hand, a run of its silence
//! alone, the refusals, a note for each thing the report could not read, blank lines and spaced
//! names read past, a row up to the longest read, the operator's text read back the same, no NaN,
//! and every public item's signature. Numbers worked by hand are written out with the formula they
//! come from.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s and a `Result`'s outcomes
// spelled out in a `match`, rather than folded into `map` or `ok()`. A test file is a crate of its
// own, so it allows the same lints again.
#![allow(clippy::manual_map, clippy::manual_ok_err)]

use std::fs;
use std::io::{self, BufRead, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use experiment::json::{self, Json};
use experiment::points_csv::Row;
use experiment::results::{
    self, Best, Codes, Facts, Input, Inputs, Problem, PropellerFacts, Quantity, Range,
    RoomPosition, Summary, SweepFacts, Written,
};
use experiment::{
    EventsRow, EventsRowKind, Excursions, Flag, Flags, Leg, Means, Point, PointsRow, Position,
    RowKind, Window, WindowKind,
};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id, and the base its config.json names.
const ID: &str = "2026-12-06_1510_p08a";
const BASE_ID: &str = "2026-12-06_1420_base01";

/// When the test says the report was made, and by what.
const MADE: &str = "2026-12-06T15:52:10+01:00";
const MADE_BY: &str = "0.9.0";

// --- rows by hand --------------------------------------------------------------------------------

/// **A row as points_csv.rs reads one**, every value none: each test sets what it needs.
fn empty_row(kind: RowKind) -> Row {
    Row {
        kind: Some(kind),
        sweep: None,
        attempt: None,
        leg: None,
        index: None,
        target_rpm: None,
        target_text: String::new(),
        start_us: None,
        end_us: None,
        flags: Flags::none(),
        flags_text: String::new(),
        thrust_g: None,
        cell_mean: None,
        rpm: None,
        supply_v: None,
        current_a: None,
        power_w: None,
        power_less_idle_w: None,
        sound_dba: [None; 3],
        esc_temperature_c: None,
    }
}

/// **A dwell's row read**: its place, its thrust and power less idle, its speed the target, its
/// flags as the board prints them, a window.
fn dwell(index: u32, thrust_g: f64, less_idle_w: f64, flags: &[Flag]) -> Row {
    let mut row = empty_row(RowKind::Dwell);
    row.sweep = Some(1);
    row.attempt = Some(1);
    row.leg = Some(Leg::Up);
    row.index = Some(index);
    row.target_rpm = Some(1000.0 * index as f64);
    row.rpm = Some(1000.0 * index as f64);
    row.start_us = Some(index as i64 * 10 * SECOND_US);
    row.end_us = Some(index as i64 * 10 * SECOND_US + 5 * SECOND_US);
    row.thrust_g = Some(thrust_g);
    row.power_less_idle_w = Some(less_idle_w);
    row.flags = Flags::of(flags);
    row.flags_text = Flags::of(flags).words(";");
    row
}

/// **A silence's row read**, with its three levels and a window, or none.
fn silence(kind: RowKind, levels: [Option<f64>; 3], windowed: bool) -> Row {
    let mut row = empty_row(kind);
    if windowed {
        row.start_us = Some(0);
        row.end_us = Some(5 * SECOND_US);
    }
    row.sound_dba = levels;
    row
}

// --- rows as the board prints them ---------------------------------------------------------------

/// **A dwell's row as the board prints it**: sweep 1's point `index` of its `attempt`, 5 s from
/// `start_s`, its speed the target's, 9 V, its current, power and power less idle, its levels, and
/// the ESC at 30 °C. Eight values, each named where a test calls it, as a row has them: Clippy
/// would have fewer.
#[allow(clippy::too_many_arguments)]
fn printed_dwell(
    attempt: u32,
    leg: Leg,
    index: u32,
    target_rpm: f32,
    start_s: i64,
    thrust_g: f64,
    less_idle_w: f64,
    flags: Flags,
) -> PointsRow {
    PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep: 1,
                attempt,
                leg,
                index,
                target_rpm,
            }),
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: Some(index + 1),
        },
        flags,
        means: Means {
            samples: 49,
            thrust_g: Some(thrust_g),
            cell_mean: Some(100_000.0),
            rpm: Some(target_rpm as f64 + 1.5),
            supply_v: Some(9.0),
            current_a: Some(less_idle_w / 9.0 + 0.05),
            power_w: Some(less_idle_w + 0.45),
            power_less_idle_w: Some(less_idle_w),
            sound_top_dba: Some(50.0 + index as f64),
            sound_plane_dba: Some(51.0 + index as f64),
            sound_bottom_dba: Some(52.0 + index as f64),
            esc_temperature_c: Some(30.0 + index as f64),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A zero's row as the board prints it**: 5 s from `start_s`.
fn printed_zero(kind: WindowKind, start_s: i64) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: None,
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            cell_mean: Some(100_000.0),
            supply_v: Some(9.0),
            current_a: Some(0.05),
            power_w: Some(0.45),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A silence's row as the board prints it**, with its three levels.
fn printed_silence(kind: WindowKind, start_s: i64, levels: [f64; 3]) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: Some(1),
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            sound_top_dba: Some(levels[0]),
            sound_plane_dba: Some(levels[1]),
            sound_bottom_dba: Some(levels[2]),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **One sweep, three points up and two down**, between the silence and the silence after: the
/// second up point `unsettled`, the last down one `aborted` by a stop, the top `in_range`; thrust
/// over power less idle 4.5 ÷ 1.5 = 3, 8 ÷ 2 = 4 (unsettled), 12.5 ÷ 2.5 = 5, 10 ÷ 2 = 5 (a tie,
/// later), 6 ÷ 1 = 6 (aborted).
fn one_sweep() -> Vec<PointsRow> {
    let zero = |kind| printed_zero(kind, 10);
    vec![
        printed_silence(WindowKind::Silence, 0, [40.0, 41.0, 42.0]),
        zero(WindowKind::ZeroBefore {
            sweep: 1,
            attempt: 1,
        }),
        printed_dwell(1, Leg::Up, 1, 3000.0, 20, 4.5, 1.5, Flags::none()),
        printed_dwell(
            1,
            Leg::Up,
            2,
            4000.0,
            30,
            8.0,
            2.0,
            Flags::of(&[Flag::Unsettled]),
        ),
        printed_dwell(
            1,
            Leg::Up,
            3,
            5000.0,
            40,
            12.5,
            2.5,
            Flags::of(&[Flag::InRange]),
        ),
        printed_zero(
            WindowKind::ZeroTurn {
                sweep: 1,
                attempt: 1,
            },
            50,
        ),
        printed_dwell(1, Leg::Down, 1, 4500.0, 60, 10.0, 2.0, Flags::none()),
        printed_dwell(
            1,
            Leg::Down,
            2,
            3500.0,
            70,
            6.0,
            1.0,
            Flags::of(&[Flag::Aborted]),
        ),
        printed_silence(WindowKind::SilenceAfter, 90, [44.0, 41.0, 43.0]),
    ]
}

/// **points.csv's text**, as the journal writes it: the header, then each row, LF ends.
fn csv(rows: &[PointsRow]) -> String {
    let mut text = PointsRow::csv_header();
    text.push('\n');
    for row in rows {
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **events.csv's text**, as the journal writes it: its header, then a row for each line the
/// board said, its kind and its text, the text quoted where it holds a comma.
fn events_csv(lines: &[(EventsRowKind, &str)]) -> String {
    let mut text = EventsRow::csv_header();
    text.push('\n');
    for (number, (kind, line)) in lines.iter().enumerate() {
        let row = EventsRow {
            time_us: number as i64 * SECOND_US,
            client: None,
            kind: *kind,
            text: line.to_string(),
        };
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **A run's events**: its start, a stop, the same warning twice and another, a note.
fn some_events() -> String {
    events_csv(&[
        (
            EventsRowKind::Event,
            "event time_us=1 kind=start text=2026-12-06_1510_p08a",
        ),
        (
            EventsRowKind::Warning,
            "warning time_us=2 code=bad_replies text=12 % of the replies failed, in the last second",
        ),
        (
            EventsRowKind::Stop,
            "stop time_us=3 reason=watch_thrust value=-48",
        ),
        (
            EventsRowKind::Warning,
            "warning time_us=4 code=card_slow text=a write took 612 ms",
        ),
        (
            EventsRowKind::Warning,
            "warning time_us=5 code=bad_replies text=11 % of the replies failed",
        ),
        (
            EventsRowKind::Note,
            "experiment note text=a stop, code=nothing, reason=none",
        ),
    ])
}

/// **The experiment's config.json**, as the board writes the members the report copies: the sweep
/// of [`one_sweep`], three up and two down, started 14 min 47 s before it finished.
fn a_config() -> String {
    format!(
        r#"{{"parameters": {{"counts_per_gram": 1000}},
 "kind": "propeller", "id": "{ID}", "name": "p08a", "state": "done", "dry_run": "no",
 "direction": "normal", "firmware": "0.9.0", "description": "a test",
 "started": "2026-12-06T15:10:02+01:00", "finished": "2026-12-06T15:24:49+01:00",
 "propeller": {{"id": "p08a", "diameter_mm": 100, "blades": 2, "material": "PLA", "weighed_mass_g": 3.021,
                "strength_limit_rpm": 14853.07}},
 "sweep": {{"start_rpm": 3000, "top_rpm": 5000, "step_up_rpm": 1000, "step_down_rpm": 1000,
            "down_offset_rpm": 500, "dwell_s": 5, "sweeps": 1, "speed_cap_rpm": 5150}},
 "base": "{BASE_ID}",
 "stops": [{{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}}]}}"#
    )
}

/// A config.json's facts, or the test stops.
fn facts_of(config: &str) -> Facts {
    match json::parse(config) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    }
}

/// **results.json for these files**, as the board writes it: (what `write` answered, the text).
fn report(
    points: &str,
    events: Result<&str, &str>,
    facts: Result<Facts, String>,
    card_bytes: Result<u64, String>,
) -> (Written, String) {
    let events = match events {
        Ok(text) => Ok(Cursor::new(text.as_bytes())),
        Err(why) => Err(why.to_string()),
    };
    let inputs = Inputs {
        facts,
        points: Cursor::new(points.as_bytes()),
        events,
        card_bytes,
    };
    let mut out: Vec<u8> = Vec::new();
    let written = match results::write(&mut out, inputs, Some(MADE), MADE_BY) {
        Ok(written) => written,
        Err(problem) => panic!("{}", problem.words()),
    };
    match String::from_utf8(out) {
        Ok(text) => (written, text),
        Err(error) => panic!("{error}"),
    }
}

/// **The run of [`one_sweep`], [`some_events`] and [`a_config`]**, its folder 412 MB.
fn the_run() -> (Written, String) {
    report(
        &csv(&one_sweep()),
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(431_980_544),
    )
}

// --- reading the document back -------------------------------------------------------------------

/// A document read back by the crate's own reader.
fn parsed(text: &str) -> Json {
    match json::parse(text) {
        Ok(document) => document,
        Err(why) => panic!("{why}\n{text}"),
    }
}

/// **A member by its path of names**, or the test stops.
fn member<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    let mut here = value;
    for name in path {
        here = match here {
            Json::Object(members) => match json::member(members, name) {
                Some(found) => found,
                None => panic!("no {name} in {path:?}"),
            },
            other => panic!("{name}: not an object, {other:?}"),
        };
    }
    here
}

/// **An object's member names**, in the order results.json wrote them.
fn names(value: &Json) -> Vec<String> {
    let mut names = Vec::new();
    match value {
        Json::Object(members) => {
            for (name, _) in members {
                names.push(name.clone());
            }
        }
        other => panic!("not an object: {other:?}"),
    }
    names
}

/// An array's items.
fn items(value: &Json) -> Vec<Json> {
    match value {
        Json::Array(items) => items.clone(),
        other => panic!("not an array: {other:?}"),
    }
}

/// An array's texts.
fn texts(value: &Json) -> Vec<String> {
    let mut texts = Vec::new();
    for item in items(value) {
        match item {
            Json::Text(text) => texts.push(text),
            other => panic!("not a text: {other:?}"),
        }
    }
    texts
}

/// A number's text as printed, or the test stops.
fn printed(value: &Json) -> &str {
    match value {
        Json::Number(text) => text,
        other => panic!("not a number: {other:?}"),
    }
}

/// The notes of a document.
fn notes(document: &Json) -> Vec<String> {
    texts(member(document, &["notes"]))
}

// --- the rules ---------------------------------------------------------------------------------------

/// A sweep's five numbers and its sweeps, as config.json holds them.
fn sweep(numbers: [f64; 5], sweeps: f64) -> SweepFacts {
    SweepFacts {
        start_rpm: Some(numbers[0]),
        top_rpm: Some(numbers[1]),
        step_up_rpm: Some(numbers[2]),
        step_down_rpm: Some(numbers[3]),
        down_offset_rpm: Some(numbers[4]),
        dwell_s: Some(10.0),
        sweeps: Some(sweeps),
        speed_cap_rpm: None,
    }
}

/// **The dwells planned**: protocol.md's 100 mm example, 12 up and 11 down, times its sweeps, by
/// `points::legs`; an unset down offset is the down step; none when the sweep cannot be read.
#[test]
fn the_dwells_planned() {
    let example = [3000.0, 14000.0, 1000.0, 1000.0, 500.0];
    assert_eq!(results::planned_dwells(&sweep(example, 1.0)), Some(23));
    assert_eq!(results::planned_dwells(&sweep(example, 3.0)), Some(69));
    assert_eq!(results::planned_dwells(&sweep(example, 0.0)), Some(0));
    // Without a down offset, the down step: 13,000 ... 3,000, eleven down points.
    let mut unset = sweep(example, 1.0);
    unset.down_offset_rpm = None;
    assert_eq!(results::planned_dwells(&unset), Some(12 + 11));
    // A top off the step's grid is still the last up point: 3,000 ... 13,000, then 13,500.
    let off_grid = sweep([3000.0, 13500.0, 1000.0, 1000.0, 500.0], 1.0);
    assert_eq!(results::planned_dwells(&off_grid), Some(12 + 11));
    // Narrowed to an f32 first: 3,000.0000001 is 3,000 there.
    let narrowed = sweep([3_000.000_000_1, 14000.0, 1000.0, 1000.0, 500.0], 1.0);
    assert_eq!(results::planned_dwells(&narrowed), Some(23));
    // A down step unlike the up step, each leg by its own: 3,000 ... 7,000 up in steps of 1,000,
    // five points; 6,750 ... 3,250 down in steps of 500, eight.
    assert_eq!(
        results::planned_dwells(&sweep([3000.0, 7000.0, 1000.0, 500.0, 250.0], 1.0)),
        Some(5 + 8)
    );
    // A sweep that cannot be read: a number missing, a part of a sweep, a negative count, a leg
    // past the 60 points the check allows, a step of nothing.
    let mut missing = sweep(example, 1.0);
    missing.step_up_rpm = None;
    for unreadable in [
        missing,
        sweep(example, 2.5),
        sweep(example, -1.0),
        sweep([1000.0, 14000.0, 100.0, 1000.0, 500.0], 1.0),
        sweep([3000.0, 14000.0, 0.0, 1000.0, 500.0], 1.0),
    ] {
        assert_eq!(results::planned_dwells(&unreadable), None, "{unreadable:?}");
    }
    // As many as a u32 holds, rather than wrapping round.
    assert_eq!(
        results::planned_dwells(&sweep(example, u32::MAX as f64)),
        Some(u32::MAX)
    );
}

/// **The run's duration**: 14 min 47 s; the same moments in other zones; none without both, or
/// with one that is no moment; less than none when it finished before it started.
#[test]
fn the_runs_duration() {
    let started = "2026-12-06T15:10:02+01:00";
    assert_eq!(
        results::duration_s(Some(started), Some("2026-12-06T15:24:49+01:00")),
        Some(887.0)
    );
    assert_eq!(
        results::duration_s(Some(started), Some("2026-12-06T09:24:49-05:00")),
        Some(887.0)
    );
    assert_eq!(
        results::duration_s(Some(started), Some("2026-12-06T14:24:49Z")),
        Some(887.0)
    );
    assert_eq!(results::duration_s(Some(started), None), None);
    assert_eq!(results::duration_s(None, Some(started)), None);
    assert_eq!(
        results::duration_s(Some(started), Some("2026-12-06 15:24:49")),
        None
    );
    assert_eq!(
        results::duration_s(Some(started), Some("2026-02-30T15:24:49+01:00")),
        None
    );
    assert_eq!(
        results::duration_s(Some("2026-12-06T15:24:49+01:00"), Some(started)),
        Some(-887.0)
    );
}

/// **g/W**: thrust over the power less idle, only where that power is above 0 and the quotient a
/// number.
#[test]
fn grams_per_watt_needs_a_power_above_zero() {
    assert_eq!(results::grams_per_watt(Some(4.5), Some(1.5)), Some(3.0));
    assert_eq!(results::grams_per_watt(Some(-3.0), Some(1.5)), Some(-2.0));
    assert_eq!(results::grams_per_watt(Some(4.5), Some(0.0)), None);
    assert_eq!(results::grams_per_watt(Some(4.5), Some(-0.5)), None);
    assert_eq!(results::grams_per_watt(None, Some(1.5)), None);
    assert_eq!(results::grams_per_watt(Some(4.5), None), None);
    assert_eq!(results::grams_per_watt(Some(1e308), Some(1e-308)), None);
}

/// **Which files count on the card**: every one but the report's own at the folder's top,
/// results.json and its `.new`; a report.html, which this firmware never writes, like any other.
#[test]
fn the_reports_own_files_do_not_count() {
    for own in ["results.json", "results.json.new"] {
        assert!(!results::counted_on_card(own), "{own}");
    }
    for counted in [
        "report.html",
        "report.html.new",
        "points.csv",
        "config.json",
        "config.json.new",
        "audio/silence_top.wav",
        "audio/results.json",
        "results.json.newer",
        "results.json.bak",
        "Results.json",
    ] {
        assert!(results::counted_on_card(counted), "{counted}");
    }
}

/// A folder of the test's own under the system's temporary folder, emptied first.
fn scratch(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("experiment_results_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    if let Err(error) = fs::create_dir_all(&folder) {
        panic!("{}: {error}", folder.display());
    }
    folder
}

/// A file of `bytes` bytes, its folders made.
fn put(path: &Path, bytes: usize) {
    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            panic!("{}: {error}", parent.display());
        }
    }
    if let Err(error) = fs::write(path, vec![b'x'; bytes]) {
        panic!("{}: {error}", path.display());
    }
}

/// **The desktop's count of a folder's bytes**: its files and its subfolders', the report's own
/// left out; a folder that is not there named.
#[test]
fn a_folders_bytes_on_the_desktop() {
    let folder = scratch("bytes");
    put(&folder.join("points.csv"), 1000);
    put(&folder.join("config.json"), 200);
    put(&folder.join("audio/silence_top.wav"), 30_000);
    put(&folder.join("audio/deeper/still/a.wav"), 7);
    put(&folder.join("audio/results.json"), 5);
    put(&folder.join("results.json"), 99_999);
    put(&folder.join("results.json.new"), 99_999);
    put(&folder.join("report.html"), 11);
    if let Err(error) = fs::create_dir_all(folder.join("empty")) {
        panic!("{error}");
    }
    assert_eq!(
        results::folder_bytes(&folder, results::counted_on_card),
        Ok(1000 + 200 + 30_000 + 7 + 5 + 11)
    );
    // Any rule: here every file.
    fn every(_: &str) -> bool {
        true
    }
    assert_eq!(
        results::folder_bytes(&folder, every),
        Ok(1000 + 200 + 30_000 + 7 + 5 + 2 * 99_999 + 11)
    );
    let missing = folder.join("not_there");
    match results::folder_bytes(&missing, results::counted_on_card) {
        Err(why) => assert!(why.starts_with(&missing.display().to_string()), "{why}"),
        Ok(bytes) => panic!("{bytes}"),
    }
    let _ = fs::remove_dir_all(&folder);
}

/// **A range**: the least and the greatest as they run, and how many values; none at first.
#[test]
fn a_range_keeps_its_least_and_greatest() {
    let mut range = Range::default();
    assert_eq!(
        range,
        Range {
            min: None,
            max: None,
            dwells: 0
        }
    );
    for value in [5.0, -2.5, 7.25, 7.25, 0.0] {
        range.include(value);
    }
    assert_eq!(
        range,
        Range {
            min: Some(-2.5),
            max: Some(7.25),
            dwells: 5
        }
    );
    // Of two equal values the first is kept: 0 and then -0, which compare equal but print as
    // `0` and `-0`, as points.csv can hold a tiny negative printed as -0.000.
    let mut range = Range::default();
    range.include(0.0);
    range.include(-0.0);
    for kept in [range.min, range.max] {
        match kept {
            Some(value) => assert!(value.is_sign_positive(), "{value}"),
            None => panic!("no value kept"),
        }
    }
}

/// **The room**: the floor the energy mean of the two levels, 10 lg((10⁴ + 10⁴·³) ÷ 2) for 40 and
/// 43 dB, exactly 3 dB no change, a quieter room past it changed; one silence alone its own level,
/// no change known; none without either.
#[test]
fn the_room_at_a_microphone() {
    let both = results::room_position(Some(40.0), Some(43.0));
    let floor = 10.0 * ((1e4 + 10f64.powf(4.3)) / 2.0).log10();
    assert!((both.floor_dba.expect("a floor") - floor).abs() < 1e-12);
    assert_eq!(both.changed, Some(false));
    assert_eq!(
        results::room_position(Some(40.0), Some(43.001)).changed,
        Some(true)
    );
    assert_eq!(
        results::room_position(Some(44.0), Some(40.0)).changed,
        Some(true)
    );
    let alone = results::room_position(Some(36.5), None);
    assert!((alone.floor_dba.expect("a floor") - 36.5).abs() < 1e-12);
    assert_eq!((alone.after_dba, alone.changed), (None, None));
    let after_alone = results::room_position(None, Some(37.0));
    assert!((after_alone.floor_dba.expect("a floor") - 37.0).abs() < 1e-12);
    assert_eq!(
        results::room_position(None, None),
        RoomPosition {
            before_dba: None,
            after_dba: None,
            floor_dba: None,
            changed: None
        }
    );
}

/// **The summary's counts**: every dwell recorded, settled the ones flagged neither unsettled nor
/// aborted, one flagged both counted under each; each flag's dwells; any other word, `dry_run` or
/// one of another firmware, once a dwell, a word of nothing before it passed over; a word of
/// nothing but spaces no word; zeros and rows of no kind passed over.
#[test]
fn the_summary_counts_the_dwells_and_their_flags() {
    let mut summary = Summary::new();
    summary.add(&dwell(1, 4.5, 1.5, &[]));
    summary.add(&dwell(2, 4.5, 1.5, &[Flag::Unsettled, Flag::InRange]));
    summary.add(&dwell(3, 4.5, 1.5, &[Flag::Unsettled, Flag::Aborted]));
    summary.add(&dwell(4, 4.5, 1.5, &[Flag::Aborted, Flag::DryRun]));
    let mut another = dwell(5, 4.5, 1.5, &[Flag::ThrottleLimited]);
    another.flags_text = "throttle_limited;a_new_word; ;".to_string();
    summary.add(&another);
    let mut spaced = dwell(6, 4.5, 1.5, &[]);
    spaced.flags_text = " ;".to_string();
    summary.add(&spaced);
    // An empty word first, then a word of another firmware: the search goes on past the empty one.
    let mut leading = dwell(8, 4.5, 1.5, &[]);
    leading.flags_text = ";a_new_word".to_string();
    summary.add(&leading);
    summary.add(&empty_row(RowKind::ZeroAfter));
    let mut no_kind = dwell(7, 4.5, 1.5, &[]);
    no_kind.kind = None;
    summary.add(&no_kind);
    assert_eq!(
        (
            summary.recorded,
            summary.settled,
            summary.unsettled,
            summary.aborted
        ),
        (7, 4, 2, 2)
    );
    // unsettled, aborted, throttle_limited, in_range, near_power, zero_drift, card_error,
    // room_changed.
    assert_eq!(summary.flags, [2, 2, 1, 1, 0, 0, 0, 0]);
    // dry_run, a_new_word after throttle_limited, and a_new_word after an empty word.
    assert_eq!(summary.other, 3);
    assert_eq!(
        results::COUNTED_FLAGS.map(Flag::word),
        [
            "unsettled",
            "aborted",
            "throttle_limited",
            "in_range",
            "near_power",
            "zero_drift",
            "card_error",
            "room_changed"
        ]
    );
}

/// **The ranges**: over the dwells not aborted, an unsettled one among them; a value missing
/// counts nowhere.
#[test]
fn the_ranges_leave_out_the_aborted_dwells() {
    let mut summary = Summary::new();
    let mut first = dwell(1, 4.5, 1.5, &[]);
    first.esc_temperature_c = Some(31.0);
    summary.add(&first);
    summary.add(&dwell(2, -3.0, 2.0, &[Flag::Unsettled]));
    summary.add(&dwell(3, 99.0, 0.5, &[Flag::Aborted]));
    let thrust = summary.ranges[1];
    assert_eq!(
        thrust,
        Range {
            min: Some(-3.0),
            max: Some(4.5),
            dwells: 2
        }
    );
    // The speed, 1,000 and 2,000 RPM; the ESC's temperature in the first alone.
    assert_eq!(
        summary.ranges[0],
        Range {
            min: Some(1000.0),
            max: Some(2000.0),
            dwells: 2
        }
    );
    assert_eq!(
        summary.ranges[9],
        Range {
            min: Some(31.0),
            max: Some(31.0),
            dwells: 1
        }
    );
    // The power, which no row has: none.
    assert_eq!(summary.ranges[2], Range::default());
    let words: Vec<&str> = Quantity::ALL
        .iter()
        .map(|quantity| quantity.word())
        .collect();
    assert_eq!(
        words,
        [
            "rpm",
            "thrust_g",
            "power_w",
            "power_less_idle_w",
            "current_a",
            "supply_v",
            "sound_top_dba",
            "sound_plane_dba",
            "sound_bottom_dba",
            "esc_temperature_c"
        ]
    );
    // Each quantity reads its own column of the row.
    let mut row = empty_row(RowKind::Dwell);
    row.rpm = Some(1.0);
    row.thrust_g = Some(2.0);
    row.power_w = Some(3.0);
    row.power_less_idle_w = Some(4.0);
    row.current_a = Some(5.0);
    row.supply_v = Some(6.0);
    row.sound_dba = [Some(7.0), Some(8.0), Some(9.0)];
    row.esc_temperature_c = Some(10.0);
    let values: Vec<Option<f64>> = Quantity::ALL
        .iter()
        .map(|quantity| quantity.of(&row))
        .collect();
    let expected: Vec<Option<f64>> = (1..=10).map(|value| Some(value as f64)).collect();
    assert_eq!(values, expected);
}

/// **The best g/W**: over the settled dwells only, a power less idle above 0 needed, the first
/// on a tie, with its place and its numbers.
#[test]
fn the_best_grams_per_watt() {
    let mut summary = Summary::new();
    assert_eq!(summary.best, None);
    summary.add(&dwell(1, 4.5, 1.5, &[]));
    summary.add(&dwell(2, 8.0, 2.0, &[]));
    summary.add(&dwell(3, 99.0, 1.0, &[Flag::Unsettled]));
    summary.add(&dwell(4, 99.0, 1.0, &[Flag::Aborted]));
    summary.add(&dwell(5, 99.0, 0.0, &[]));
    summary.add(&dwell(6, 12.0, 3.0, &[]));
    assert_eq!(
        summary.best,
        Some(Best {
            grams_per_watt: 4.0,
            sweep: Some(1),
            attempt: Some(1),
            leg: Some(Leg::Up),
            index: Some(2),
            rpm: Some(2000.0),
            thrust_g: 8.0,
            power_less_idle_w: 2.0,
        })
    );
    // A retried sweep's attempt 2 holds the best now, 20 ÷ 2 = 10: its attempt kept, not its
    // sweep's number.
    let mut retried = dwell(7, 20.0, 2.0, &[]);
    retried.attempt = Some(2);
    summary.add(&retried);
    match summary.best {
        Some(best) => assert_eq!(
            (best.grams_per_watt, best.sweep, best.attempt, best.index),
            (10.0, Some(1), Some(2), Some(7))
        ),
        None => panic!("no best"),
    }
    // None without a thrust or a power.
    let mut summary = Summary::new();
    let mut no_thrust = dwell(1, 4.5, 1.5, &[]);
    no_thrust.thrust_g = None;
    summary.add(&no_thrust);
    assert_eq!(summary.best, None);
}

/// **The silences**: the first silence with a window, the last silence after with one; one without
/// a window passed over; the room from them, a microphone each.
#[test]
fn the_silences_kept_for_the_room() {
    let mut summary = Summary::new();
    summary.add(&silence(
        RowKind::Silence,
        [Some(30.0), Some(30.0), Some(30.0)],
        false,
    ));
    summary.add(&silence(
        RowKind::Silence,
        [Some(40.0), None, Some(42.0)],
        true,
    ));
    summary.add(&silence(
        RowKind::Silence,
        [Some(1.0), Some(1.0), Some(1.0)],
        true,
    ));
    summary.add(&silence(
        RowKind::SilenceAfter,
        [Some(9.0), Some(9.0), Some(9.0)],
        true,
    ));
    summary.add(&silence(
        RowKind::SilenceAfter,
        [Some(44.0), None, None],
        true,
    ));
    summary.add(&silence(
        RowKind::SilenceAfter,
        [Some(1.0), Some(1.0), Some(1.0)],
        false,
    ));
    assert_eq!(summary.silence, Some([Some(40.0), None, Some(42.0)]));
    assert_eq!(summary.silence_after, Some([Some(44.0), None, None]));
    let room = summary.room();
    assert_eq!(room[0].changed, Some(true));
    assert_eq!(room[1], results::room_position(None, None));
    assert_eq!(room[2], results::room_position(Some(42.0), None));
    assert_eq!(
        Position::ALL.map(Position::word),
        ["top", "plane", "bottom"]
    );
}

/// **The codes**: each counted in the order it first came; at most 64 kept, a longer one than 64
/// bytes not kept, each row not kept counted.
#[test]
fn the_codes_of_the_stops_and_the_warnings() {
    let mut codes = Codes::new();
    for code in ["bad_replies", "card_slow", "bad_replies", "-"] {
        codes.add(code);
    }
    assert_eq!(
        codes.counts(),
        [
            ("bad_replies".to_string(), 2),
            ("card_slow".to_string(), 1),
            ("-".to_string(), 1)
        ]
    );
    assert_eq!(codes.left_out(), 0);
    let long = "x".repeat(results::CODE_LONGEST + 1);
    codes.add(&long);
    codes.add(&"y".repeat(results::CODE_LONGEST));
    assert_eq!(codes.counts().len(), 4);
    assert_eq!(codes.left_out(), 1);
    let mut many = Codes::new();
    for number in 0..results::LISTED_MOST + 3 {
        many.add(&format!("code_{number}"));
    }
    // A code kept still counts once the list is full.
    many.add("code_0");
    assert_eq!(many.counts().len(), results::LISTED_MOST);
    assert_eq!(many.counts()[0], ("code_0".to_string(), 2));
    assert_eq!(many.left_out(), 3);
}

/// **A stop's reason and a warning's code from events.csv's rows**: by the line's own fields, `-`
/// for a line with none, nothing past its text; none for a row of another kind.
#[test]
fn a_stops_reason_and_a_warnings_code() {
    assert_eq!(
        results::event_code("stop", "stop time_us=3 reason=watch_thrust value=-48"),
        Some((EventsRowKind::Stop, "watch_thrust"))
    );
    assert_eq!(
        results::event_code(" warning ", "warning time_us=4 code=card_slow text=a write"),
        Some((EventsRowKind::Warning, "card_slow"))
    );
    assert_eq!(
        results::event_code("stop", "stop time_us=3 value=-48"),
        Some((EventsRowKind::Stop, "-"))
    );
    assert_eq!(
        results::event_code("warning", "warning time_us=4 text=no code=here"),
        Some((EventsRowKind::Warning, "-"))
    );
    for (kind, text) in [
        ("event", "event time_us=1 kind=stop text=reason=no"),
        ("note", "experiment note text=code=x"),
        ("reply", "stop reason=no"),
        ("", "stop reason=no"),
    ] {
        assert_eq!(results::event_code(kind, text), None, "{kind}");
    }
}

/// **The facts' reading keeps few values** ([`results::read_facts`]): config.json's `stops`, which
/// the board writes with no bound, read through and never kept, however many its records; and a
/// file whose kept members hold more than [`results::FACTS_MOST_VALUES`] values, as only a hand
/// makes one, refused at the member that passes the bound.
#[test]
fn the_facts_reading_keeps_few_values() {
    let record = r#"{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}"#;
    let one_stop = format!("\"stops\": [{record}]");
    assert!(a_config().contains(&one_stop));
    // 900 records of four values each: 3,600 values read through, under the reader's 4,096.
    let many_stops = a_config().replace(
        &one_stop,
        &format!("\"stops\": [{}]", vec![record; 900].join(", ")),
    );
    assert_eq!(results::read_facts(&many_stops), Ok(facts_of(&a_config())));

    // A propeller of 200 members more: refused at its start, as a note says it.
    let members: Vec<String> = (0..200)
        .map(|number| format!("\"m{number}\": {number}"))
        .collect();
    let crowded = a_config().replace(
        "\"propeller\": {",
        &format!("\"propeller\": {{{}, ", members.join(", ")),
    );
    // The member, not the kind's word "propeller" a line before it.
    let at_propeller = crowded
        .lines()
        .position(|line| line.contains("\"propeller\": {"));
    match results::read_facts(&crowded) {
        Err(why) => {
            let words = format!(
                "kept members hold more than {} values",
                results::FACTS_MOST_VALUES
            );
            assert!(why.ends_with(&words), "{why}");
            assert!(
                why.starts_with(&format!("line {}, ", at_propeller.unwrap_or(0) + 1)),
                "{why}"
            );
        }
        other => panic!("{other:?}"),
    }
}

/// **config.json's facts, forgiving**: each member on its own, of another type none, `dry_run`
/// as the board writes it or as a boolean, the base as a text.
#[test]
fn config_jsons_facts_are_forgiving() {
    let facts = facts_of(&a_config());
    assert_eq!(facts.id.as_deref(), Some(ID));
    assert_eq!(facts.base.as_deref(), Some(BASE_ID));
    assert_eq!(facts.dry_run, Some(false));
    assert_eq!(facts.propeller.strength_limit_rpm, Some(14853.07));
    assert_eq!(facts.sweep.sweeps, Some(1.0));
    let nothing = results::facts(&[]);
    assert_eq!(
        nothing,
        Facts {
            id: None,
            kind: None,
            name: None,
            description: None,
            dry_run: None,
            state: None,
            direction: None,
            firmware: None,
            started: None,
            finished: None,
            propeller: PropellerFacts::default(),
            sweep: SweepFacts::default(),
            base: None,
        }
    );
    let odd = facts_of(
        r#"{"id": 7, "base": ["x"], "dry_run": "maybe", "propeller": "none", "sweep": {"sweeps": "3",
            "top_rpm": 1e400}, "stops": {"a": 1}}"#,
    );
    assert_eq!(
        (odd.id, odd.base, odd.dry_run, odd.propeller.id),
        (None, None, None, None)
    );
    assert_eq!((odd.sweep.sweeps, odd.sweep.top_rpm), (None, None));
    for (text, dry_run) in [
        (r#"{"dry_run": "yes"}"#, Some(true)),
        (r#"{"dry_run": true}"#, Some(true)),
        (r#"{"dry_run": false}"#, Some(false)),
        (r#"{"dry_run": "Yes"}"#, None),
        (r#"{"dry_run": null}"#, None),
    ] {
        assert_eq!(facts_of(text).dry_run, dry_run, "{text}");
    }
    // **Read by name, as the board reads them**: the same facts from FACT_MEMBERS alone, every
    // other member read through; a value that is no object, or a mistake in a member read
    // through, in the words that follow `config.json unreadable: ` in a note.
    assert_eq!(results::read_facts(&a_config()), Ok(facts_of(&a_config())));
    assert_eq!(
        results::read_facts("[1]"),
        Err("not a JSON object".to_string())
    );
    assert_eq!(
        results::read_facts(r#"{"parameters": {"counts_per_gram": 1000,}, "id": "x"}"#),
        Err("line 1, column 41: expected a member's name in double quotes".to_string())
    );
}

// --- the whole document ---------------------------------------------------------------------------

/// **The document's members in the format's order**, the notes last; the summary's in its order;
/// each dwell on a line of its own; plain ASCII; LF ends; the counts `write` answers.
#[test]
fn the_document_in_the_formats_order() {
    let (written, text) = the_run();
    let document = parsed(&text);
    assert_eq!(
        names(&document),
        [
            "format",
            "made",
            "made_by",
            "experiment",
            "summary",
            "dwells",
            "notes"
        ]
    );
    assert_eq!(
        member(&document, &["format"]),
        &Json::Text("propeller_prober results 2".to_string())
    );
    assert_eq!(results::FORMAT, "propeller_prober results 2");
    assert_eq!(
        (
            member(&document, &["made"]),
            member(&document, &["made_by"])
        ),
        (
            &Json::Text(MADE.to_string()),
            &Json::Text(MADE_BY.to_string())
        )
    );
    assert_eq!(
        names(member(&document, &["summary"])),
        [
            "duration_s",
            "points",
            "flags",
            "card_bytes",
            "ranges",
            "best_grams_per_watt",
            "room",
            "stops",
            "warnings"
        ]
    );
    assert_eq!(
        names(member(&document, &["experiment"])),
        [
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
            "base"
        ]
    );
    assert!(text.is_ascii());
    assert!(!text.contains('\r'));
    assert!(text.ends_with("}\n"));
    let row_lines = text.lines().filter(|line| line.starts_with('[')).count();
    assert_eq!(row_lines, 5);
    assert_eq!(written.dwells, 5);
    assert_eq!(written.notes, 0);
    assert_eq!(written.bytes, text.len() as u64);
    assert_eq!(
        texts(member(&document, &["dwells", "columns"])),
        results::DWELL_COLUMNS
    );
    assert_eq!(notes(&document), Vec::<String>::new());
}

/// **The run of one sweep, worked by hand**: every member of the summary, and the dwells as
/// printed.
#[test]
fn a_run_worked_by_hand() {
    let (_, text) = the_run();
    let document = parsed(&text);
    let summary = member(&document, &["summary"]);
    // 15:24:49 less 15:10:02: 14 min 47 s.
    assert_eq!(printed(member(summary, &["duration_s"])), "887.000");
    // 3,000 to 5,000 in steps of 1,000 up, 4,500 and 3,500 down: 3 + 2 planned, 5 recorded, the
    // unsettled 4,000 and the aborted 3,500 not settled.
    assert_eq!(
        member(summary, &["points"]),
        &parsed(r#"{"planned": 5, "recorded": 5, "settled": 3, "unsettled": 1, "aborted": 1}"#)
    );
    assert_eq!(
        member(summary, &["flags"]),
        &parsed(
            r#"{"unsettled": 1, "aborted": 1, "throttle_limited": 0, "in_range": 1, "near_power": 0,
                "zero_drift": 0, "card_error": 0, "room_changed": 0, "other": 0}"#
        )
    );
    assert_eq!(printed(member(summary, &["card_bytes"])), "431980544");
    // The ranges over the four dwells not aborted, copied as printed: the speed the target + 1.5,
    // thrust 4.5 to 12.5 g, the ESC 31 to 33 °C, the top level 51 to 53 dB.
    let ranges = member(summary, &["ranges"]);
    assert_eq!(
        names(ranges),
        Quantity::ALL.map(Quantity::word).map(str::to_string)
    );
    assert_eq!(
        member(ranges, &["rpm"]),
        &parsed(r#"{"min": 3001.5, "max": 5001.5, "dwells": 4}"#)
    );
    assert_eq!(
        member(ranges, &["thrust_g"]),
        &parsed(r#"{"min": 4.5, "max": 12.5, "dwells": 4}"#)
    );
    assert_eq!(
        member(ranges, &["esc_temperature_c"]),
        &parsed(r#"{"min": 31, "max": 33, "dwells": 4}"#)
    );
    assert_eq!(
        member(ranges, &["sound_top_dba"]),
        &parsed(r#"{"min": 51, "max": 53, "dwells": 4}"#)
    );
    // 12.5 ÷ 2.5 = 5 at the top, before the down leg's 10 ÷ 2 = 5; the aborted 6 ÷ 1 left out.
    assert_eq!(
        member(summary, &["best_grams_per_watt"]),
        &parsed(
            r#"{"grams_per_watt": 5.00000, "sweep": 1, "attempt": 1, "leg": "up", "index": 3,
                "rpm": 5001.5, "thrust_g": 12.5, "power_less_idle_w": 2.5}"#
        )
    );
    // The room: the top 4 dB louder after, the plane steady, the bottom 1 dB louder.
    let room = member(summary, &["room"]);
    assert_eq!(names(room), ["top", "plane", "bottom"]);
    assert_eq!(member(room, &["top", "changed"]), &Json::Bool(true));
    assert_eq!(
        member(room, &["plane"]),
        &parsed(r#"{"before_dba": 41, "after_dba": 41, "floor_dba": 41.0000, "changed": false}"#)
    );
    // 10 lg((10^4.2 + 10^4.3) ÷ 2) = 42.5287 dB.
    assert_eq!(printed(member(room, &["bottom", "floor_dba"])), "42.5287");
    // The stop once; bad_replies twice, before card_slow, in the order they came; a note saying
    // `code=` is no warning.
    assert_eq!(
        member(summary, &["stops"]),
        &parsed(r#"{"watch_thrust": 1}"#)
    );
    assert_eq!(
        member(summary, &["warnings"]),
        &parsed(r#"{"bad_replies": 2, "card_slow": 1}"#)
    );
    match member(summary, &["warnings"]) {
        Json::Object(members) => assert_eq!(members[0].0, "bad_replies"),
        other => panic!("{other:?}"),
    }
    // The dwells in file order, copied; g/W six digits; the flags as printed.
    let rows = items(member(&document, &["dwells", "rows"]));
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows[0],
        parsed(
            r#"[1, 1, "up", 1, 3000, 3001.5, 4.5, 1.95, 1.5, 0.216667, 51, 52, 53, 3.00000, ""]"#
        )
    );
    assert_eq!(
        rows[4],
        parsed(
            r#"[1, 1, "down", 2, 3500, 3501.5, 6, 1.45, 1, 0.161111, 52, 53, 54, 6.00000, "aborted"]"#
        )
    );
    // The experiment copied: the base named, never read.
    assert_eq!(
        member(&document, &["experiment", "base"]),
        &Json::Text(BASE_ID.to_string())
    );
    assert_eq!(
        printed(member(
            &document,
            &["experiment", "propeller", "strength_limit_rpm"]
        )),
        "14853.07"
    );
    assert_eq!(
        member(&document, &["experiment", "dry_run"]),
        &Json::Bool(false)
    );
}

/// **A run of its silence alone**, as every run that is not a dry run while real runs are off:
/// no dwell, every range null with 0, no best g/W, no row, the room from its one silence.
#[test]
fn a_run_of_its_silence_alone() {
    let points = csv(&[printed_silence(WindowKind::Silence, 0, [36.5, 37.0, 38.0])]);
    let events = events_csv(&[(
        EventsRowKind::Event,
        "event time_us=9 kind=ended text=ended after its silence",
    )]);
    let config = a_config().replace(r#""state": "done""#, r#""state": "ended""#);
    let (written, text) = report(&points, Ok(&events), Ok(facts_of(&config)), Ok(4_321_536));
    let document = parsed(&text);
    let summary = member(&document, &["summary"]);
    assert_eq!(
        member(summary, &["points"]),
        &parsed(r#"{"planned": 5, "recorded": 0, "settled": 0, "unsettled": 0, "aborted": 0}"#)
    );
    for quantity in Quantity::ALL {
        assert_eq!(
            member(summary, &["ranges", quantity.word()]),
            &parsed(r#"{"min": null, "max": null, "dwells": 0}"#)
        );
    }
    assert_eq!(member(summary, &["best_grams_per_watt"]), &Json::Null);
    assert_eq!(
        member(summary, &["room", "top"]),
        &parsed(
            r#"{"before_dba": 36.5, "after_dba": null, "floor_dba": 36.5000, "changed": null}"#
        )
    );
    assert_eq!(
        (member(summary, &["stops"]), member(summary, &["warnings"])),
        (&parsed("{}"), &parsed("{}"))
    );
    assert_eq!(
        items(member(&document, &["dwells", "rows"])),
        Vec::<Json>::new()
    );
    assert!(text.contains("\"rows\": []},\n"));
    assert_eq!((written.dwells, written.notes), (0, 0));
}

/// **A points.csv the report cannot read is refused** before a byte is written: no line at all, a
/// required column missing, named; a read the reader refuses, of either file, and a write.
#[test]
fn what_cannot_be_read_is_refused() {
    let refused = |points: &str| -> Problem {
        // An events.csv that was never opened still has a type: a reader of bytes, here.
        let inputs: Inputs<Cursor<&[u8]>, Cursor<&[u8]>> = Inputs {
            facts: Ok(facts_of(&a_config())),
            points: Cursor::new(points.as_bytes()),
            events: Err("events.csv unreadable: none".to_string()),
            card_bytes: Ok(0),
        };
        let mut out: Vec<u8> = Vec::new();
        match results::write(&mut out, inputs, None, MADE_BY) {
            Ok(written) => panic!("{written:?}"),
            Err(problem) => {
                assert!(out.is_empty());
                problem
            }
        }
    };
    match refused("") {
        Problem::Header(why) => {
            assert_eq!(why, "points.csv has no whole line, not even its header")
        }
        other => panic!("{other:?}"),
    }
    let header = PointsRow::csv_header().replace(",kind,", ",sort,");
    match refused(&format!("{header}\n")) {
        Problem::Header(why) => assert_eq!(why, "points.csv lacks the column kind"),
        other => panic!("{other:?}"),
    }
    // The cell's mean is no longer read: a header without it is one the report reads.
    let without_cell = PointsRow::csv_header().replace(",cell_mean,", ",");
    let (written, _) = report(
        &format!("{without_cell}\n"),
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(0),
    );
    assert_eq!(written.dwells, 0);

    // A reader that fails after its first bytes.
    struct Failing {
        given: bool,
    }
    impl Read for Failing {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let header = format!("{}\n", PointsRow::csv_header());
            match self.given {
                false => {
                    self.given = true;
                    let bytes = header.as_bytes();
                    buffer[..bytes.len()].copy_from_slice(bytes);
                    Ok(bytes.len())
                }
                true => Err(io::Error::other("the card went away")),
            }
        }
    }
    impl Seek for Failing {
        fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
            Ok(0)
        }
    }
    let failing = |given: bool| io::BufReader::with_capacity(4096, Failing { given });
    let inputs: Inputs<_, Cursor<&[u8]>> = Inputs {
        facts: Ok(facts_of(&a_config())),
        points: failing(false),
        events: Err("events.csv unreadable: none".to_string()),
        card_bytes: Ok(0),
    };
    match results::write(&mut Vec::new(), inputs, None, MADE_BY) {
        Err(Problem::Read(Input::Points, error)) => {
            assert_eq!(error.to_string(), "the card went away")
        }
        other => panic!("{other:?}"),
    }
    let points = csv(&one_sweep());
    let inputs = Inputs {
        facts: Ok(facts_of(&a_config())),
        points: Cursor::new(points.as_bytes()),
        events: Ok(failing(true)),
        card_bytes: Ok(0),
    };
    match results::write(&mut Vec::new(), inputs, None, MADE_BY) {
        Err(Problem::Read(Input::Events, _)) => {}
        other => panic!("{other:?}"),
    }
    // A writer that refuses.
    struct Full;
    impl io::Write for Full {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("the card is full"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let inputs = Inputs {
        facts: Ok(facts_of(&a_config())),
        points: Cursor::new(points.as_bytes()),
        events: Ok(Cursor::new(some_events().into_bytes())),
        card_bytes: Ok(0),
    };
    let problem = match results::write(Full, inputs, None, MADE_BY) {
        Err(problem) => problem,
        Ok(written) => panic!("{written:?}"),
    };
    assert_eq!(
        problem.words(),
        "results.json could not be written: the card is full"
    );
    assert_eq!(
        Problem::Read(Input::Points, io::Error::other("gone")).words(),
        "points.csv could not be read: gone"
    );
    assert_eq!(
        Problem::Read(Input::Events, io::Error::other("gone")).words(),
        "events.csv could not be read: gone"
    );
}

/// **What the report could not read, in its notes**, in the order it read: config.json, points.csv's
/// last line cut, a line too long, a quoted cell run past a row's end, a row of no kind, no ESC
/// column; the folder not counted; events.csv's last line cut, a row that does not read, codes past
/// the bound. Each one's part of the document is null or left out, never an error.
#[test]
fn what_the_report_could_not_read_is_noted() {
    let header = PointsRow::csv_header().replace(",esc_temperature_c,", ",");
    let mut points = format!("{header}\n");
    for row in one_sweep() {
        let mut cells: Vec<String> = row.csv_row().split(',').map(str::to_string).collect();
        // The ESC's column, the 32nd of 36, out of each row too.
        cells.remove(31);
        points.push_str(&cells.join(","));
        points.push('\n');
    }
    points.push_str(&format!("{}\n", "9".repeat(results::LONGEST_ROW + 1)));
    points.push_str("1,1,up,9,zero_middle,3000,0,1,49,,,,,,,,,,,,,,,,,,,,,,,,,,\n");
    points.push_str("1,1,\"up,9,dwell\n");
    points.push_str("1,1,up,9,dwell,3000,0,1"); // cut by a reset
    let mut events = some_events();
    events.push_str("1,,warning,\"warning code=open\n");
    for number in 0..results::LISTED_MOST + 2 {
        events.push_str(&format!("{number},,stop,stop reason=reason_{number}\n"));
    }
    events.push_str("9,,warn"); // cut by a reset
    let (written, text) = report(
        &points,
        Ok(&events),
        Err("config.json unreadable: not a JSON object".to_string()),
        Err("experiments/x/audio: the card went away".to_string()),
    );
    let document = parsed_whole(&text);
    assert_eq!(
        notes(&document),
        [
            "config.json unreadable: not a JSON object",
            "points.csv's last line is cut short, without its line end: left out",
            "points.csv holds a line longer than 8448 bytes: left out",
            "points.csv holds a row whose quoted cell runs past the line's end: left out",
            "points.csv holds a row of no kind it knows: left out",
            "points.csv has no column esc_temperature_c: no range of it",
            "card_bytes not counted: experiments/x/audio: the card went away",
            "events.csv's last line is cut short, without its line end: left out",
            "events.csv holds a row whose quoted cell runs past the line's end: left out",
            "events.csv holds 3 stop rows whose reason is past the first 64 kept or longer than 64 \
             bytes: left out of stops",
        ]
    );
    assert_eq!(written.notes, 10);
    let summary = member(&document, &["summary"]);
    assert_eq!(member(summary, &["card_bytes"]), &Json::Null);
    assert_eq!(
        member(summary, &["ranges", "esc_temperature_c"]),
        &parsed(r#"{"min": null, "max": null, "dwells": 0}"#)
    );
    assert_eq!(member(summary, &["duration_s"]), &Json::Null);
    assert_eq!(member(summary, &["points", "planned"]), &Json::Null);
    assert_eq!(member(&document, &["experiment", "id"]), &Json::Null);
    // The five dwells still counted and written.
    assert_eq!(written.dwells, 5);
    // An events.csv that could not be opened, or that has no kind: stops and warnings null.
    for (events, note) in [
        (
            Err("events.csv unreadable: no such file"),
            "events.csv unreadable: no such file: stops and warnings not counted",
        ),
        (
            Ok("time_us,client,sort,text\n1,,stop,stop reason=x\n"),
            "events.csv lacks the column kind: stops and warnings not counted",
        ),
        (
            Ok(""),
            "events.csv has no whole line, not even its header: stops and warnings not counted",
        ),
    ] {
        let (_, text) = report(&csv(&one_sweep()), events, Ok(facts_of(&a_config())), Ok(0));
        let document = parsed(&text);
        assert_eq!(notes(&document), [note]);
        assert_eq!(member(&document, &["summary", "stops"]), &Json::Null);
        assert_eq!(member(&document, &["summary", "warnings"]), &Json::Null);
    }
}

/// **Blank lines are passed over, and the reading goes on past them**, without a note: points.csv's
/// row of bare commas and its empty line between two dwells, read for the summary and again for the
/// dwells; events.csv's before its warning. **events.csv's header names are read trimmed**, as a
/// hand may space them after its commas.
#[test]
fn blank_lines_and_spaced_names_are_read_past() {
    let rows = one_sweep();
    // The header, sweep 1's first up dwell, a row of commas, an empty line, its second up dwell.
    let points = format!(
        "{}\n{}\n,,,\n\n{}\n",
        PointsRow::csv_header(),
        rows[2].csv_row(),
        rows[3].csv_row()
    );
    for events in [
        "time_us,client,kind,text\n\n,,,\n5,,warning,warning time_us=5 code=x text=y\n",
        "time_us, client, kind, text\n5,,warning,warning time_us=5 code=x text=y\n",
    ] {
        let (written, text) = report(&points, Ok(events), Ok(facts_of(&a_config())), Ok(0));
        let document = parsed(&text);
        assert_eq!(
            member(&document, &["summary", "points", "recorded"]),
            &parsed("2")
        );
        assert_eq!(items(member(&document, &["dwells", "rows"])).len(), 2);
        assert_eq!(written.dwells, 2);
        assert_eq!(
            member(&document, &["summary", "warnings"]),
            &parsed(r#"{"x": 1}"#),
            "{events}"
        );
        assert_eq!(notes(&document), Vec::<String>::new());
    }
}

/// **A row is read up to [`results::LONGEST_ROW`] bytes, and passed over a byte past it**: the
/// board's longest line, 4,200 bytes, its quotes doubled in events.csv, with its time, client and
/// kind, fits; a warning row of exactly the bound is counted, one a byte longer is a note.
#[test]
fn a_row_is_read_up_to_the_longest() {
    assert_eq!(results::LONGEST_ROW, 8 * 1024 + 256);
    assert!(results::LONGEST_ROW >= 2 * 4200 + 2 + "-9223372036854775808,browser1,warning,".len());
    let start = "5,,warning,warning time_us=5 code=config text=";
    let longer = format!(
        "events.csv holds a line longer than {} bytes: left out",
        results::LONGEST_ROW
    );
    for (length, warnings, expected) in [
        (results::LONGEST_ROW, r#"{"config": 1}"#, Vec::new()),
        (results::LONGEST_ROW + 1, "{}", vec![longer]),
    ] {
        let row = format!("{start}{}", "x".repeat(length - start.len()));
        assert_eq!(row.len(), length);
        let events = format!("time_us,client,kind,text\n{row}\n");
        let (_, text) = report(
            &csv(&one_sweep()),
            Ok(&events),
            Ok(facts_of(&a_config())),
            Ok(0),
        );
        let document = parsed(&text);
        assert_eq!(
            member(&document, &["summary", "warnings"]),
            &parsed(warnings),
            "{length}"
        );
        assert_eq!(notes(&document), expected);
    }
}

/// **A document too large for the crate's reader** -- it stops at 4,096 values -- read back without
/// its dwells, which a test of the summary does not need.
fn parsed_whole(text: &str) -> Json {
    let start = match text.find("\n \"dwells\": ") {
        Some(at) => at,
        None => panic!("no dwells in {text}"),
    };
    let end = match text.find("\n \"notes\": ") {
        Some(at) => at,
        None => panic!("no notes in {text}"),
    };
    parsed(&format!("{}{}", &text[..start], &text[end..]))
}

/// **points.csv's CR LF ends, and its attempt column**, read as the board's LF and as attempts: a
/// file without the column has every dwell its sweep's attempt 1.
#[test]
fn line_ends_and_attempts() {
    let mut retried = one_sweep();
    retried.push(printed_dwell(
        2,
        Leg::Up,
        1,
        3000.0,
        120,
        4.0,
        2.0,
        Flags::none(),
    ));
    let (_, text) = report(
        &csv(&retried).replace('\n', "\r\n"),
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(0),
    );
    let document = parsed(&text);
    let rows = items(member(&document, &["dwells", "rows"]));
    assert_eq!(rows.len(), 6);
    assert_eq!(
        items(&rows[5])[..4],
        items(&parsed(r#"[1, 2, "up", 1]"#))[..]
    );
    assert_eq!(notes(&document), Vec::<String>::new());
    // Without the attempt column: 1.
    let header = PointsRow::csv_header().replace("sweep,attempt,", "sweep,");
    let mut points = format!("{header}\n");
    for row in &retried {
        let line = row.csv_row();
        // The attempt, the second cell, out.
        let (sweep, rest) = match line.split_once(',') {
            Some(parts) => parts,
            None => panic!("{line}"),
        };
        let (_, rest) = match rest.split_once(',') {
            Some(parts) => parts,
            None => panic!("{line}"),
        };
        points.push_str(&format!("{sweep},{rest}\n"));
    }
    let (_, text) = report(
        &points,
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(0),
    );
    let rows = items(member(&parsed(&text), &["dwells", "rows"]));
    assert_eq!(items(&rows[5])[..2], items(&parsed("[1, 1]"))[..]);
}

/// **The operator's text read back the same**: a description with a quote, a backslash, `<`,
/// `</script>` and letters beyond ASCII, a base that is not an id, a flags cell a hand wrote,
/// written in plain ASCII and read back by `json::parse` as they were.
#[test]
fn the_operators_text_is_read_back_the_same() {
    let description = "a \"fast\" one \\ <b> </script> naïve, 5 °C";
    let config = a_config()
        .replace(r#""a test""#, &json::quoted(description))
        .replace(BASE_ID, "../../etc");
    let rows = one_sweep();
    let mut points = csv(&rows);
    points.push_str("1,1,up,9,dwell,3000,0,5000000,49,\"x;\"\"y\"\"\",,,,,,,,,,,,,,,,,,,,,,,,,,\n");
    let (_, text) = report(&points, Ok(&some_events()), Ok(facts_of(&config)), Ok(0));
    assert!(text.is_ascii());
    let document = parsed(&text);
    assert_eq!(
        member(&document, &["experiment", "description"]),
        &Json::Text(description.to_string())
    );
    assert_eq!(
        member(&document, &["experiment", "base"]),
        &Json::Text("../../etc".to_string())
    );
    let rows = items(member(&document, &["dwells", "rows"]));
    assert_eq!(items(&rows[5])[14], Json::Text("x;\"y\"".to_string()));
}

/// **No NaN and no infinity is ever printed**: a number past a double's range, `nan`, `inf`, a word
/// where a number should be, each `null`.
#[test]
fn no_nan_or_infinity_is_printed() {
    let mut points = csv(&one_sweep());
    points.push_str(
        "1,1,up,9,dwell,3000,0,5000000,49,,1e400,,,nan,inf,-inf,word,,,,,,,,,,,,,,,,,,,\n",
    );
    let (_, text) = report(
        &points,
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(0),
    );
    for word in ["NaN", "nan", "inf", "Infinity"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
    let document = parsed(&text);
    let rows = items(member(&document, &["dwells", "rows"]));
    let last = items(&rows[5]);
    for cell in &last[6..14] {
        assert_eq!(cell, &Json::Null);
    }
}

/// **Every dwell, however many**: 10,000 rows written, each on a line, their ranges and counts kept
/// as they ran.
#[test]
fn ten_thousand_dwells() {
    let mut rows = vec![printed_silence(WindowKind::Silence, 0, [36.5, 37.0, 38.0])];
    for number in 0..10_000u32 {
        let index = number % 50 + 1;
        rows.push(printed_dwell(
            1,
            Leg::Up,
            index,
            1000.0 + 100.0 * index as f32,
            10 + 10 * number as i64,
            1.0 + number as f64 / 1000.0,
            2.0,
            Flags::none(),
        ));
    }
    let (written, text) = report(
        &csv(&rows),
        Ok(&some_events()),
        Ok(facts_of(&a_config())),
        Ok(0),
    );
    assert_eq!(written.dwells, 10_000);
    let row_lines = text.lines().filter(|line| line.starts_with('[')).count();
    assert_eq!(row_lines, 10_000);
    let document = parsed_whole(&text);
    assert_eq!(
        member(&document, &["summary", "ranges", "thrust_g"]),
        &parsed(r#"{"min": 1, "max": 10.999, "dwells": 10000}"#)
    );
    assert_eq!(
        member(&document, &["summary", "points", "recorded"]),
        &parsed("10000")
    );
}

/// **The board's report reads its points.csv twice**, the second time from its start: a reader
/// that cannot go back gives no dwells twice over.
#[test]
fn points_csv_is_read_again_from_its_start() {
    struct Counted<R> {
        inner: R,
        seeks: u32,
    }
    impl<R: Read> Read for Counted<R> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.inner.read(buffer)
        }
    }
    impl<R: BufRead> BufRead for Counted<R> {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            self.inner.fill_buf()
        }
        fn consume(&mut self, amount: usize) {
            self.inner.consume(amount)
        }
    }
    impl<R: Seek> Seek for Counted<R> {
        fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
            self.seeks += 1;
            self.inner.seek(to)
        }
    }
    let points = csv(&one_sweep());
    let mut counted = Counted {
        inner: Cursor::new(points.as_bytes()),
        seeks: 0,
    };
    let inputs = Inputs {
        facts: Ok(facts_of(&a_config())),
        points: &mut counted,
        events: Ok(Cursor::new(some_events().into_bytes())),
        card_bytes: Ok(0),
    };
    let written = match results::write(&mut Vec::new(), inputs, None, MADE_BY) {
        Ok(written) => written,
        Err(problem) => panic!("{}", problem.words()),
    };
    assert_eq!((written.dwells, counted.seeks), (5, 1));
}

/// **results.rs's interface, held still** (tests/types.rs says how). A function whose answer
/// borrows from an argument is written with `for<'a>`. Clippy would have the long types named
/// with a `type` alias, but here they are spelled out whole on purpose, as the signatures they
/// hold still.
#[test]
#[allow(clippy::type_complexity)]
fn results_keeps_its_signatures() {
    let _: &str = results::FORMAT;
    let _: [&str; 15] = results::DWELL_COLUMNS;
    let _: [Flag; 8] = results::COUNTED_FLAGS;
    let _: usize = results::LISTED_MOST;
    let _: usize = results::CODE_LONGEST;
    let _: usize = results::LONGEST_ROW;
    let _: [Quantity; 10] = Quantity::ALL;
    let _: fn(Quantity) -> &'static str = Quantity::word;
    let _: fn(Quantity, &Row) -> Option<f64> = Quantity::of;
    let _: [&str; 13] = results::FACT_MEMBERS;
    let _: usize = results::FACTS_MOST_VALUES;
    let _: fn(&str) -> Result<Facts, String> = results::read_facts;
    let _: fn(&[(String, Json)]) -> Facts = results::facts;
    let _: fn(&SweepFacts) -> Option<u32> = results::planned_dwells;
    let _: fn(Option<&str>, Option<&str>) -> Option<f64> = results::duration_s;
    let _: fn(Option<f64>, Option<f64>) -> Option<f64> = results::grams_per_watt;
    let _: fn(&str) -> bool = results::counted_on_card;
    let _: fn(&Path, fn(&str) -> bool) -> Result<u64, String> = results::folder_bytes;
    let _: fn(&mut Range, f64) = Range::include;
    let _: fn(Option<f64>, Option<f64>) -> RoomPosition = results::room_position;
    let _: fn() -> Summary = Summary::new;
    let _: fn(&mut Summary, &Row) = Summary::add;
    let _: fn(&Summary) -> [RoomPosition; 3] = Summary::room;
    let _: fn() -> Codes = Codes::new;
    let _: fn(&mut Codes, &str) = Codes::add;
    let _: for<'a> fn(&'a Codes) -> &'a [(String, u32)] = Codes::counts;
    let _: fn(&Codes) -> u32 = Codes::left_out;
    let _: for<'a> fn(&str, &'a str) -> Option<(EventsRowKind, &'a str)> = results::event_code;
    let _: fn(&Problem) -> String = Problem::words;
    let _: fn(
        Vec<u8>,
        Inputs<Cursor<Vec<u8>>, Cursor<Vec<u8>>>,
        Option<&str>,
        &str,
    ) -> Result<Written, Problem> = results::write;
    let _ = Inputs::<Cursor<&[u8]>, Cursor<&[u8]>> {
        facts: Err(String::new()),
        points: Cursor::new(&[][..]),
        events: Err(String::new()),
        card_bytes: Err(String::new()),
    };
    let _ = Written {
        dwells: 0u32,
        notes: 0u32,
        bytes: 0u64,
    };
    let _ = Range {
        min: None::<f64>,
        max: None::<f64>,
        dwells: 0u32,
    };
    let _ = RoomPosition {
        before_dba: None::<f64>,
        after_dba: None::<f64>,
        floor_dba: None::<f64>,
        changed: None::<bool>,
    };
    let _ = Best {
        grams_per_watt: 0f64,
        sweep: None::<u32>,
        attempt: None::<u32>,
        leg: None::<Leg>,
        index: None::<u32>,
        rpm: None::<f64>,
        thrust_g: 0f64,
        power_less_idle_w: 0f64,
    };
    let summary = Summary::new();
    let _: (u32, u32, u32, u32, [u32; 8], u32, [Range; 10]) = (
        summary.recorded,
        summary.settled,
        summary.unsettled,
        summary.aborted,
        summary.flags,
        summary.other,
        summary.ranges,
    );
    let _: (
        Option<Best>,
        Option<[Option<f64>; 3]>,
        Option<[Option<f64>; 3]>,
    ) = (summary.best, summary.silence, summary.silence_after);
    let _: [Input; 2] = [Input::Points, Input::Events];
    let _ = [
        Quantity::Rpm,
        Quantity::Thrust,
        Quantity::Power,
        Quantity::PowerLessIdle,
        Quantity::Current,
        Quantity::Supply,
        Quantity::Sound(Position::Top),
        Quantity::EscTemperature,
    ];
}
