//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's report.rs on the desktop** (protocol.md, "The report"; "Commands", `report`):
//! results.json written into an experiment's folder on a card the test makes, from a points.csv it
//! prints with the crate's `PointsRow::csv_row`, as the board's journal writes one, and a small
//! config.json. The file is written whole, through `.new`, which is gone after, a stale one first;
//! it is `results::write`'s own document, byte for byte; an experiment not on the card, or without
//! its points.csv, is `not_found`, and so is a named base the card lacks, with nothing written; a
//! recorded base the card lacks, or one that is not an experiment's id, which is never opened, or
//! the experiment's own folder in other letters, which is never read, is `found` false; a base
//! whose points.csv cannot be read is named in the event as not read; no
//! base, no deltas; a base named for the report is written with `source` `command`, its config.json
//! read or not; the experiment is never its own base, in any case of its letters; a config.json at
//! the 16 KB bound is read, and one past it is not; a points.csv without a column the report reads
//! is `refused`, and a read or a write the card refuses `card_error` with its path; the event's
//! words; the reader's pause after every 16 KB; and a card made of the caller's folder, as the
//! example makes one, kept when it is let go.

use std::fs;
use std::io::{self, BufReader};
use std::path::Path;
use std::time::Instant;

use experiment::json::{self, Json};
use experiment::results::{self, Base, Problem, Side, Source, Written};
use experiment::{Excursions, Flags, Leg, Means, Point, PointsRow, Window, WindowKind};
use firmware_host::drivers::card::{self, TestCard};
use firmware_host::report::{self, Refused};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id, and its base's.
const ID: &str = "2026-12-06_1510_p08a";
const BASE_ID: &str = "2026-12-06_1420_base01";

/// When the test says the report was made, and by what.
const MADE: &str = "2026-12-06T15:52:10+01:00";
const MADE_BY: &str = "0.1.test";

// --- the folders ---------------------------------------------------------------------------------

/// **A zero's row as the board prints it**: 5 s from `start_s`, its cell mean, 9 V and 0.5 A.
fn printed_zero(kind: WindowKind, start_s: i64, cell_mean: f64) -> PointsRow {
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
            cell_mean: Some(cell_mean),
            supply_v: Some(9.0),
            current_a: Some(0.5),
            power_w: Some(4.5),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A dwell's row as the board prints it**: 5 s from `start_s`, its cell mean, its speed the
/// target's, 9 V and 6 W, the levels 50, 51 and 52 dB.
fn printed_dwell(leg: Leg, index: u32, target_rpm: f32, start_s: i64, cell_mean: f64) -> PointsRow {
    PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep: 1,
                attempt: 1,
                leg,
                index,
                target_rpm,
            }),
            start_us: start_s * SECOND_US,
            end_us: (start_s + 5) * SECOND_US,
            recording: Some(index + 1),
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            thrust_g: Some(1.5),
            cell_mean: Some(cell_mean),
            rpm: Some(target_rpm as f64),
            supply_v: Some(9.0),
            current_a: Some(0.7),
            power_w: Some(6.0),
            power_less_idle_w: Some(1.5),
            sound_top_dba: Some(50.0),
            sound_plane_dba: Some(51.0),
            sound_bottom_dba: Some(52.0),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A silence's row as the board prints it**, with its three levels.
fn printed_silence(kind: WindowKind, start_s: i64) -> PointsRow {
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
            sound_top_dba: Some(36.0),
            sound_plane_dba: Some(37.0),
            sound_bottom_dba: Some(38.0),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **One sweep, three points up and two down**, the silence and the silence after about it: the
/// cell `per_1000_rpm` counts lighter for each 1,000 RPM, so that a base of another `per_1000_rpm`
/// gives deltas that are not zero.
fn one_sweep(per_1000_rpm: f64) -> Vec<PointsRow> {
    let zero = 100_000.0;
    let lighter = |target: f32| zero - per_1000_rpm * target as f64 / 1000.0;
    let mut rows = vec![
        printed_silence(WindowKind::Silence, 0),
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            10,
            zero,
        ),
    ];
    for (index, target) in [3000.0, 4000.0, 5000.0].into_iter().enumerate() {
        rows.push(printed_dwell(
            Leg::Up,
            index as u32 + 1,
            target,
            20 + 10 * index as i64,
            lighter(target),
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroTurn {
            sweep: 1,
            attempt: 1,
        },
        50,
        zero,
    ));
    for (index, target) in [4500.0, 3500.0].into_iter().enumerate() {
        rows.push(printed_dwell(
            Leg::Down,
            index as u32 + 1,
            target,
            60 + 10 * index as i64,
            lighter(target),
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroAfter {
            sweep: 1,
            attempt: 1,
        },
        80,
        zero,
    ));
    rows.push(printed_silence(WindowKind::SilenceAfter, 90));
    rows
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

/// **An experiment's config.json**, as small as the report needs: its id, its base (`None` for
/// `null`), and the parameters its numbers take, 1,000 counts a gram.
fn config_json(id: &str, base: Option<&str>) -> String {
    let base = match base {
        Some(base) => json::quoted(base),
        None => "null".to_string(),
    };
    format!(
        "{{\"parameters\": {{\"counts_per_gram\": 1000, \"kv\": 2900, \"throttle_margin\": 1.15, \"cell_rating_g\": 100}},\n \
         \"supply\": {{\"voltage_mv\": 9000, \"setting_v\": 9}},\n \
         \"kind\": \"propeller\", \"id\": {}, \"name\": \"p08a\", \"state\": \"done\", \"dry_run\": \"no\", \"base\": {base}}}\n",
        json::quoted(id)
    )
}

/// **An experiment's folder on the card**: `experiments/<id>/` with its config.json and its
/// points.csv, each when given.
fn put_experiment(card: &TestCard, id: &str, config: Option<&str>, points: Option<&str>) {
    let folder = card.file(&format!("experiments/{id}"));
    if let Err(error) = fs::create_dir_all(&folder) {
        panic!("{}: {error}", folder.display());
    }
    if let Some(config) = config {
        put(&folder.join("config.json"), config);
    }
    if let Some(points) = points {
        put(&folder.join("points.csv"), points);
    }
}

/// A file written, or the test stops.
fn put(path: &Path, text: &str) {
    if let Err(error) = fs::write(path, text) {
        panic!("{}: {error}", path.display());
    }
}

/// **The experiment and its points**, its config.json naming `base`.
fn put_one_sweep(card: &TestCard, id: &str, base: Option<&str>, per_1000_rpm: f64) {
    put_experiment(
        card,
        id,
        Some(&config_json(id, base)),
        Some(&csv(&one_sweep(per_1000_rpm))),
    );
}

/// The path of a file of the experiment's folder.
fn in_folder(card: &TestCard, name: &str) -> std::path::PathBuf {
    card.file(&format!("experiments/{ID}/{name}"))
}

/// **The report written**, or the test stops with why not.
fn write_report(base: &Base) -> Written {
    match report::write(ID, base, Some(MADE.to_string()), MADE_BY) {
        Ok(written) => written,
        Err(refused) => panic!("not written: {refused:?}"),
    }
}

/// **The report refused**, or the test stops.
fn report_refused(id: &str, base: &Base) -> Refused {
    match report::write(id, base, None, MADE_BY) {
        Ok(written) => panic!("written, though it should not be: {written:?}"),
        Err(refused) => refused,
    }
}

/// **results.json as written**, its top-level members, by the crate's reader.
fn results_json(card: &TestCard) -> Vec<(String, Json)> {
    let path = in_folder(card, "results.json");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{}: {error}", path.display()),
    };
    match json::parse(&text) {
        Ok(Json::Object(top)) => top,
        other => panic!("not a JSON object: {other:?}\n{text}"),
    }
}

/// **A member by its dotted name**, each part a member of the object before it.
fn at<'a>(top: &'a [(String, Json)], name: &str) -> &'a Json {
    let mut members = top;
    let parts: Vec<&str> = name.split('.').collect();
    for (index, part) in parts.iter().enumerate() {
        let value = match json::member(members, part) {
            Some(value) => value,
            None => panic!("no member {name}"),
        };
        if index + 1 == parts.len() {
            return value;
        }
        members = match value {
            Json::Object(inner) => inner,
            other => panic!("{part} of {name} is not an object: {other:?}"),
        };
    }
    panic!("no member {name}")
}

/// A JSON string's value.
fn text(words: &str) -> Json {
    Json::Text(words.to_string())
}

/// The rows of a table member, `deltas.rows`.
fn rows<'a>(top: &'a [(String, Json)], name: &str) -> &'a [Json] {
    match at(top, name) {
        Json::Array(rows) => rows,
        other => panic!("{name} is not a list: {other:?}"),
    }
}

/// The texts of `notes`.
fn notes(top: &[(String, Json)]) -> Vec<String> {
    let mut texts = Vec::new();
    for note in rows(top, "notes") {
        match note {
            Json::Text(words) => texts.push(words.clone()),
            other => panic!("a note that is not a text: {other:?}"),
        }
    }
    texts
}

// --- written -------------------------------------------------------------------------------------

/// **results.json is written whole, and no `.new` is left**: the format, when and by what, every
/// dwell, and its length the count the crate gives.
#[test]
fn results_json_is_written_and_no_new_is_left() {
    let card = TestCard::new("written");
    put_one_sweep(&card, ID, None, 1000.0);
    let written = write_report(&Base::Recorded);
    assert_eq!(written.dwells, 5);
    assert_eq!(written.base_dwells, 0);
    assert!(!in_folder(&card, "results.json.new").exists());
    let top = results_json(&card);
    assert_eq!(at(&top, "format"), &text(results::FORMAT));
    assert_eq!(at(&top, "made"), &text(MADE));
    assert_eq!(at(&top, "made_by"), &text(MADE_BY));
    assert_eq!(at(&top, "experiment.id"), &text(ID));
    assert_eq!(rows(&top, "dwells.rows").len(), 5);
    assert_eq!(notes(&top), Vec::<String>::new());
    let length = match fs::metadata(in_folder(&card, "results.json")) {
        Ok(metadata) => metadata.len(),
        Err(error) => panic!("{error}"),
    };
    assert_eq!(written.bytes, length);
}

/// **The file is `results::write`'s, byte for byte**: the crate's writer, given the same folder's
/// files read by plain readers, writes the very bytes report.rs put on the card.
#[test]
fn the_file_is_the_crates_document_byte_for_byte() {
    let card = TestCard::new("byte_for_byte");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    put_one_sweep(&card, BASE_ID, None, 800.0);
    write_report(&Base::Recorded);
    let on_card = match fs::read(in_folder(&card, "results.json")) {
        Ok(bytes) => bytes,
        Err(error) => panic!("{error}"),
    };
    let source = |id: &str, base: Base| {
        let folder = card.file(&format!("experiments/{id}"));
        let config = match fs::read_to_string(folder.join("config.json")) {
            Ok(config) => config,
            Err(error) => panic!("{error}"),
        };
        let facts = match json::parse(&config) {
            Ok(Json::Object(top)) => results::facts(&top),
            other => panic!("{other:?}"),
        };
        let points = match fs::File::open(folder.join("points.csv")) {
            Ok(file) => BufReader::new(file),
            Err(error) => panic!("{error}"),
        };
        Source {
            id: id.to_string(),
            facts: Ok(facts),
            points,
            base,
        }
    };
    let mut expected = Vec::new();
    let answer = results::write(
        &mut expected,
        source(ID, Base::Recorded),
        Some(source(BASE_ID, Base::None)),
        Some(MADE),
        MADE_BY,
    );
    if let Err(problem) = answer {
        panic!("{}", problem.words());
    }
    assert!(
        on_card == expected,
        "report.rs wrote other bytes than results::write"
    );
}

/// **A `.new` a reset left is removed first**: by a report that is written; by one refused for a
/// named base the card lacks, which is looked for after the removal, so that the `.new` goes
/// though nothing is written; and by one that is refused for its points.csv, which leaves no
/// `.new` of its own either.
#[test]
fn a_stale_new_is_removed_first() {
    let card = TestCard::new("stale_new");
    put_one_sweep(&card, ID, None, 1000.0);
    put(
        &in_folder(&card, "results.json.new"),
        "{\"format\": \"propeller_prober results 1\", \"made\"",
    );
    write_report(&Base::Recorded);
    assert!(!in_folder(&card, "results.json.new").exists());
    assert_eq!(at(&results_json(&card), "format"), &text(results::FORMAT));

    put(&in_folder(&card, "results.json.new"), "cut short");
    let refusal = report_refused(ID, &Base::Named(BASE_ID.to_string()));
    assert_eq!(refusal.code, "not_found");
    assert!(!in_folder(&card, "results.json.new").exists());

    put(&in_folder(&card, "results.json.new"), "cut short");
    put(&in_folder(&card, "points.csv"), "sweep,leg\n");
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(refusal.code, "refused");
    assert!(!in_folder(&card, "results.json.new").exists());
}

// --- not found -----------------------------------------------------------------------------------

/// **No folder, or no points.csv in it, is `not_found`**, and nothing is made.
#[test]
fn no_folder_or_no_points_csv_is_not_found() {
    let card = TestCard::new("not_found");
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(
        refusal,
        Refused {
            code: "not_found",
            text: format!("no experiment {ID} on the card")
        }
    );
    assert!(!card.file("experiments").exists());

    put_experiment(&card, ID, Some(&config_json(ID, None)), None);
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(
        refusal,
        Refused {
            code: "not_found",
            text: format!("{ID} has no points.csv on the card")
        }
    );
    assert!(!in_folder(&card, "results.json").exists());
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **A folder is a folder, and points.csv a file**: `experiments/<id>` that is a file is no
/// experiment, and a points.csv that is a folder no points.csv, each `not_found` in its own words.
#[test]
fn a_file_for_the_folder_or_a_folder_for_points_csv_is_not_found() {
    let card = TestCard::new("not_what_it_seems");
    let experiments = card.file("experiments");
    if let Err(error) = fs::create_dir_all(&experiments) {
        panic!("{error}");
    }
    put(&experiments.join(ID), "a file, not a folder");
    assert_eq!(
        report_refused(ID, &Base::Recorded),
        Refused {
            code: "not_found",
            text: format!("no experiment {ID} on the card")
        }
    );

    if let Err(error) = fs::remove_file(experiments.join(ID)) {
        panic!("{error}");
    }
    put_experiment(&card, ID, Some(&config_json(ID, None)), None);
    if let Err(error) = fs::create_dir_all(in_folder(&card, "points.csv")) {
        panic!("{error}");
    }
    assert_eq!(
        report_refused(ID, &Base::Recorded),
        Refused {
            code: "not_found",
            text: format!("{ID} has no points.csv on the card")
        }
    );
}

/// **A named base the card lacks is `not_found`, and nothing is written**: the results.json there
/// before stays as it was, and no `.new` is left.
#[test]
fn a_named_base_that_is_missing_is_not_found_and_nothing_is_written() {
    let card = TestCard::new("named_missing");
    put_one_sweep(&card, ID, None, 1000.0);
    put(&in_folder(&card, "results.json"), "the report before");
    let refusal = report_refused(ID, &Base::Named(BASE_ID.to_string()));
    assert_eq!(
        refusal,
        Refused {
            code: "not_found",
            text: format!("no experiment {BASE_ID} on the card: nothing written")
        }
    );
    assert_eq!(
        fs::read_to_string(in_folder(&card, "results.json")).ok(),
        Some("the report before".to_string())
    );
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **A base folder without a points.csv is not on the card either**, for a report.
#[test]
fn a_base_without_its_points_csv_is_not_on_the_card() {
    let card = TestCard::new("base_without_points");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    put_experiment(&card, BASE_ID, Some(&config_json(BASE_ID, None)), None);
    let refusal = report_refused(ID, &Base::Named(BASE_ID.to_string()));
    assert_eq!(refusal.code, "not_found");
    let written = write_report(&Base::Recorded);
    assert_eq!(written.base_missing, Some(BASE_ID.to_string()));
}

// --- the base ------------------------------------------------------------------------------------

/// **A recorded base the card lacks gives `found` false**: the id config.json names, from
/// config.json, no deltas, a note, and the event says so.
#[test]
fn a_recorded_base_that_is_missing_gives_found_false() {
    let card = TestCard::new("recorded_missing");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    let written = write_report(&Base::Recorded);
    assert_eq!(written.base, None);
    assert_eq!(written.base_missing, Some(BASE_ID.to_string()));
    assert_eq!(written.deltas, 0);
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(BASE_ID));
    assert_eq!(at(&top, "base.source"), &text("config.json"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(false));
    assert!(rows(&top, "deltas.rows").is_empty());
    assert_eq!(
        notes(&top),
        vec![format!("the base {BASE_ID} is not on the card: no deltas")]
    );
    let words = report::written_text(ID, &written, 12);
    assert_eq!(words, format!("{ID}: results.json written, 5 dwells, against the base {BASE_ID}, not on the card, in 12 ms"));
}

/// **A recorded base on the card is found**, from config.json, its dwells and the deltas written,
/// and its name read from its own config.json, not the experiment's.
#[test]
fn a_recorded_base_on_the_card_is_found() {
    let card = TestCard::new("recorded_found");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    put_experiment(
        &card,
        BASE_ID,
        Some(&config_json(BASE_ID, None).replace("\"name\": \"p08a\"", "\"name\": \"base01\"")),
        Some(&csv(&one_sweep(800.0))),
    );
    let written = write_report(&Base::Recorded);
    assert_eq!(written.base, Some(BASE_ID.to_string()));
    assert_eq!(written.base_dwells, 5);
    assert!(written.deltas > 0);
    let top = results_json(&card);
    assert_eq!(at(&top, "base.source"), &text("config.json"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(true));
    assert_eq!(at(&top, "base.name"), &text("base01"));
    assert_eq!(at(&top, "experiment.name"), &text("p08a"));
    assert_eq!(rows(&top, "base.dwells.rows").len(), 5);
    assert_eq!(rows(&top, "deltas.rows").len() as u32, written.deltas);
}

/// **A recorded base that is the experiment's own folder is never read**, in any case of its
/// letters, though its config.json names no id to compare it with: FAT tells no case apart, so
/// the folder that base names is the experiment's own -- a link stands in for that here. `found`
/// false, no dwells of a base, no deltas.
#[test]
fn a_recorded_base_that_is_its_own_folder_is_never_read() {
    let card = TestCard::new("recorded_own");
    let shouted = ID.to_uppercase();
    let config =
        config_json(ID, Some(&shouted)).replace(&format!("\"id\": {}, ", json::quoted(ID)), "");
    assert!(!config.contains("\"id\""), "{config}");
    put_experiment(&card, ID, Some(&config), Some(&csv(&one_sweep(1000.0))));
    let link = card.file(&format!("experiments/{shouted}"));
    if let Err(error) = std::os::unix::fs::symlink(ID, &link) {
        panic!("{}: {error}", link.display());
    }
    assert!(link.join("points.csv").is_file());
    let written = write_report(&Base::Recorded);
    assert_eq!(
        (written.base.clone(), written.base_dwells, written.deltas),
        (None, 0, 0)
    );
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(&shouted));
    assert_eq!(at(&top, "base.source"), &text("config.json"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(false));
    assert!(rows(&top, "base.dwells.rows").is_empty());
    assert!(rows(&top, "deltas.rows").is_empty());
    assert_eq!(
        notes(&top),
        vec![format!("the base {shouted} is not on the card: no deltas")]
    );
}

/// **With no base, no deltas**: `base=-` whatever config.json names, `source` `command`; and a
/// config.json that names none, `source` `config.json`.
#[test]
fn with_no_base_there_are_no_deltas() {
    let card = TestCard::new("no_base");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    put_one_sweep(&card, BASE_ID, None, 800.0);
    let written = write_report(&Base::None);
    assert_eq!(
        (
            written.base.clone(),
            written.base_missing.clone(),
            written.deltas
        ),
        (None, None, 0)
    );
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &Json::Null);
    assert_eq!(at(&top, "base.source"), &text("command"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(false));
    assert!(rows(&top, "deltas.rows").is_empty());
    assert!(rows(&top, "base.dwells.rows").is_empty());
    assert_eq!(
        report::written_text(ID, &written, 7),
        format!("{ID}: results.json written, 5 dwells, against no base, in 7 ms")
    );

    put_one_sweep(&card, ID, None, 1000.0);
    let written = write_report(&Base::Recorded);
    assert_eq!(written.deltas, 0);
    let top = results_json(&card);
    assert_eq!(at(&top, "base.source"), &text("config.json"));
    assert!(rows(&top, "deltas.rows").is_empty());
}

/// **A base named for the report is written with `source` `command`**, found, against the one
/// config.json names.
#[test]
fn a_named_base_is_written_with_source_command() {
    let card = TestCard::new("named");
    let other = "2026-12-05_0900_base00";
    put_one_sweep(&card, ID, Some(other), 1000.0);
    put_one_sweep(&card, BASE_ID, None, 800.0);
    let written = write_report(&Base::Named(BASE_ID.to_string()));
    assert_eq!(written.base, Some(BASE_ID.to_string()));
    assert!(written.deltas > 0);
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(BASE_ID));
    assert_eq!(at(&top, "base.source"), &text("command"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(true));
    assert_eq!(
        report::written_text(ID, &written, 312),
        format!("{ID}: results.json written, 5 dwells, against {BASE_ID}, in 312 ms")
    );
}

/// **A named base is read though the experiment's config.json cannot be**: nothing is known of it,
/// so no base is recorded in it either, and the one named is found, `command` its source.
#[test]
fn a_named_base_is_read_beside_an_unreadable_config_json() {
    let card = TestCard::new("named_unreadable_config");
    put_experiment(&card, ID, Some("{\"id\": "), Some(&csv(&one_sweep(1000.0))));
    put_one_sweep(&card, BASE_ID, None, 800.0);
    let written = write_report(&Base::Named(BASE_ID.to_string()));
    assert_eq!(written.base, Some(BASE_ID.to_string()));
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(BASE_ID));
    assert_eq!(at(&top, "base.source"), &text("command"));
    assert_eq!(at(&top, "base.found"), &Json::Bool(true));
    assert_eq!(at(&top, "experiment.id"), &Json::Null);
}

/// **A base config.json names whose points.csv cannot be read** gives the report without deltas,
/// `found` false, its note saying why, and the event names it as the base not read -- not as no
/// base at all; so does a recorded text that is not an experiment's id, quoted.
#[test]
fn a_base_that_could_not_be_read_is_named_in_the_event() {
    let card = TestCard::new("base_unread");
    put_one_sweep(&card, ID, Some(BASE_ID), 1000.0);
    put_experiment(
        &card,
        BASE_ID,
        Some(&config_json(BASE_ID, None)),
        Some("sweep,leg\n1,up\n"),
    );
    let written = write_report(&Base::Recorded);
    assert_eq!(
        (
            written.base.clone(),
            written.base_missing.clone(),
            written.base_unread.clone()
        ),
        (None, None, Some(BASE_ID.to_string()))
    );
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(BASE_ID));
    assert_eq!(at(&top, "base.found"), &Json::Bool(false));
    assert!(rows(&top, "deltas.rows").is_empty());
    let notes = notes(&top);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("the base's points.csv lacks the column")
            && notes[0].ends_with(": no deltas"),
        "{notes:?}"
    );
    assert_eq!(
        report::written_text(ID, &written, 5),
        format!(
            "{ID}: results.json written, 5 dwells, against the base {BASE_ID}, not read, in 5 ms"
        )
    );

    put_one_sweep(&card, ID, Some("../outside"), 1000.0);
    let written = write_report(&Base::Recorded);
    assert_eq!(written.base_unread, Some("../outside".to_string()));
    assert_eq!(
        report::written_text(ID, &written, 5),
        format!("{ID}: results.json written, 5 dwells, against the base \"../outside\", not read, in 5 ms")
    );
}

/// **A recorded base that is not an experiment's id is never opened**: config.json naming a path
/// out of `experiments/`, where a points.csv waits, gives `found` false and a note, its points
/// never read.
#[test]
fn a_recorded_base_that_is_no_id_is_never_opened() {
    let card = TestCard::new("base_no_id");
    let outside = "../outside";
    put_one_sweep(&card, ID, Some(outside), 1000.0);
    // `experiments/../outside` is `outside` at the card's root: a base there would be read, were
    // the text taken for a folder.
    let folder = card.file("outside");
    if let Err(error) = fs::create_dir_all(&folder) {
        panic!("{error}");
    }
    put(&folder.join("config.json"), &config_json("outside", None));
    put(&folder.join("points.csv"), &csv(&one_sweep(800.0)));
    let written = write_report(&Base::Recorded);
    assert_eq!(
        (
            written.base.clone(),
            written.base_missing.clone(),
            written.base_dwells
        ),
        (None, None, 0)
    );
    let top = results_json(&card);
    assert_eq!(at(&top, "base.id"), &text(outside));
    assert_eq!(at(&top, "base.found"), &Json::Bool(false));
    assert!(rows(&top, "base.dwells.rows").is_empty());
    assert_eq!(
        notes(&top),
        vec![format!(
            "the base {} is not an experiment's id: it is never opened, and there are no deltas",
            json::quoted(outside)
        )]
    );
}

/// **An id or a named base that is not an experiment's is `bad_argument`**, the experiment as its
/// own base too, in any case of its letters -- the card's FAT would open its own folder -- and
/// whether or not its config.json can be read: nothing is opened, nothing written.
#[test]
fn an_id_that_is_not_an_experiments_is_bad_argument() {
    let card = TestCard::new("bad_argument");
    put_one_sweep(&card, ID, None, 1000.0);
    for id in [
        "../experiments/2026-12-06_1510_p08a",
        "2026-12-06_1510_p08a/..",
        "",
        "p08a",
    ] {
        assert_eq!(
            report_refused(id, &Base::Recorded).code,
            "bad_argument",
            "{id:?}"
        );
    }
    let shouted = ID.to_uppercase();
    for base in [
        "../outside",
        "-",
        ID,
        shouted.as_str(),
        "2026-12-06_1510_P08a",
    ] {
        assert_eq!(
            report_refused(ID, &Base::Named(base.to_string())).code,
            "bad_argument",
            "{base}"
        );
    }
    assert!(!in_folder(&card, "results.json").exists());

    // A config.json that cannot be read names no id to compare with: the folder's still decides.
    put(&in_folder(&card, "config.json"), "{\"id\": ");
    for base in [ID, shouted.as_str()] {
        assert_eq!(
            report_refused(ID, &Base::Named(base.to_string())).code,
            "bad_argument",
            "{base}"
        );
    }
    assert!(!in_folder(&card, "results.json").exists());
}

// --- what the report cannot read -----------------------------------------------------------------

/// **A points.csv without a column the report reads is `refused`**, in the crate's words, and
/// nothing is written.
#[test]
fn a_points_csv_without_a_required_column_is_refused() {
    let card = TestCard::new("refused");
    let full = csv(&one_sweep(1000.0));
    // The header without `kind`, the rows as they are: the report cannot tell a dwell from a zero.
    let header = PointsRow::csv_header();
    let without_kind: Vec<&str> = header
        .split(',')
        .filter(|column| *column != "kind")
        .collect();
    let points = full.replacen(&header, &without_kind.join(","), 1);
    put_experiment(&card, ID, Some(&config_json(ID, None)), Some(&points));
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(
        refusal,
        Refused {
            code: "refused",
            text: "points.csv lacks the column kind".to_string()
        }
    );
    assert!(!in_folder(&card, "results.json").exists());
    assert!(!in_folder(&card, "results.json.new").exists());
    assert_eq!(
        report::not_written_text(ID, &refusal),
        format!("{ID}: results.json not written (refused): points.csv lacks the column kind")
    );
}

/// **A config.json that cannot be read is a note**, every member of it `null`, and the report is
/// written all the same.
#[test]
fn an_unreadable_config_json_is_a_note() {
    let card = TestCard::new("config_unreadable");
    put_experiment(&card, ID, Some("{\"id\": "), Some(&csv(&one_sweep(1000.0))));
    let written = write_report(&Base::Recorded);
    assert_eq!(written.dwells, 5);
    let top = results_json(&card);
    assert_eq!(at(&top, "experiment.id"), &Json::Null);
    let notes = notes(&top);
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].starts_with("config.json unreadable: "),
        "{notes:?}"
    );

    // Past config.rs's bound, the file is not read whole: unreadable too.
    let large = format!(
        "{{\"id\": {}, \"padding\": \"{}\"}}",
        json::quoted(ID),
        "x".repeat(16 * 1024)
    );
    put(&in_folder(&card, "config.json"), &large);
    write_report(&Base::Recorded);
    assert_eq!(
        notes_of_card(&card),
        vec!["config.json unreadable: larger than the 16384 bytes one may have".to_string()]
    );

    // At the bound itself, 16,384 bytes, the file is read, as config.rs reads one.
    let small = config_json(ID, None);
    let opened = match small.trim_end().strip_suffix('}') {
        Some(opened) => opened.to_string(),
        None => panic!("{small}"),
    };
    let around = opened.len() + ", \"padding\": \"".len() + "\"}\n".len();
    let padded = format!(
        "{opened}, \"padding\": \"{}\"}}\n",
        "x".repeat(16 * 1024 - around)
    );
    assert_eq!(padded.len(), 16 * 1024);
    put(&in_folder(&card, "config.json"), &padded);
    write_report(&Base::Recorded);
    assert_eq!(notes_of_card(&card), Vec::<String>::new());
    assert_eq!(at(&results_json(&card), "experiment.id"), &text(ID));
}

/// The notes of the card's results.json.
fn notes_of_card(card: &TestCard) -> Vec<String> {
    notes(&results_json(card))
}

/// **A write the card refuses is `card_error`, its path named**: an old results.json that cannot be
/// removed, here a folder of that name, leaves the new file whole as its `.new`, which the next
/// report removes.
#[test]
fn a_write_the_card_refuses_is_card_error_with_the_path() {
    let card = TestCard::new("card_error");
    put_one_sweep(&card, ID, None, 1000.0);
    let in_the_way = in_folder(&card, "results.json");
    if let Err(error) = fs::create_dir_all(in_the_way.join("inside")) {
        panic!("{error}");
    }
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(refusal.code, "card_error");
    assert!(
        refusal
            .text
            .starts_with(&format!("experiments/{ID}/results.json: ")),
        "{}",
        refusal.text
    );
    assert!(in_folder(&card, "results.json.new").is_file());

    if let Err(error) = fs::remove_dir_all(&in_the_way) {
        panic!("{error}");
    }
    write_report(&Base::Recorded);
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **A read the card refuses is `card_error`, the file named**: the experiment's points.csv, or its
/// base's. Linux's `/proc/self/mem` stands in for a file whose reading fails: it opens as a file,
/// and its first read, at the address 0, which nothing maps, fails with an input/output error.
#[cfg(target_os = "linux")]
#[test]
fn a_read_the_card_refuses_is_card_error_with_the_path() {
    let card = TestCard::new("read_error");
    put_experiment(&card, ID, Some(&config_json(ID, Some(BASE_ID))), None);
    if let Err(error) = std::os::unix::fs::symlink("/proc/self/mem", in_folder(&card, "points.csv"))
    {
        panic!("{error}");
    }
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(refusal.code, "card_error");
    assert!(
        refusal
            .text
            .starts_with(&format!("experiments/{ID}/points.csv: ")),
        "{}",
        refusal.text
    );

    if let Err(error) = fs::remove_file(in_folder(&card, "points.csv")) {
        panic!("{error}");
    }
    put(&in_folder(&card, "points.csv"), &csv(&one_sweep(1000.0)));
    put_experiment(&card, BASE_ID, Some(&config_json(BASE_ID, None)), None);
    let base_points = card.file(&format!("experiments/{BASE_ID}/points.csv"));
    if let Err(error) = std::os::unix::fs::symlink("/proc/self/mem", base_points) {
        panic!("{error}");
    }
    let refusal = report_refused(ID, &Base::Recorded);
    assert_eq!(refusal.code, "card_error");
    assert!(
        refusal
            .text
            .starts_with(&format!("experiments/{BASE_ID}/points.csv: ")),
        "{}",
        refusal.text
    );
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **Each problem of `results::write` in the reply's words**: a write the card refused names
/// results.json.new; a read, the points.csv it was in; a header, `refused` in the crate's words.
#[test]
fn each_problem_is_worded_with_its_path() {
    let paths = report::Paths {
        points: "p",
        base_points: Some("b"),
        new: "n",
    };
    assert_eq!(
        report::refusal_of(Problem::Write(io::Error::other("full")), &paths),
        Refused {
            code: "card_error",
            text: "n: full".to_string()
        }
    );
    assert_eq!(
        report::refusal_of(
            Problem::Read(Side::Experiment, io::Error::other("lost")),
            &paths
        ),
        Refused {
            code: "card_error",
            text: "p: lost".to_string()
        }
    );
    assert_eq!(
        report::refusal_of(Problem::Read(Side::Base, io::Error::other("lost")), &paths),
        Refused {
            code: "card_error",
            text: "b: lost".to_string()
        }
    );
    assert_eq!(
        report::refusal_of(
            Problem::Header("points.csv lacks the column kind".to_string()),
            &paths
        ),
        Refused {
            code: "refused",
            text: "points.csv lacks the column kind".to_string()
        }
    );
}

// --- the event and the pace ----------------------------------------------------------------------

/// **The event's words**: written against a base, one dwell said as one; not written, with the
/// code; and short of memory, the free RAM in KB and what writes it later.
#[test]
fn the_events_words() {
    let one = Written {
        dwells: 1,
        base_dwells: 0,
        points: 6,
        deltas: 6,
        notes: 0,
        base: Some(BASE_ID.to_string()),
        base_missing: None,
        base_unread: None,
        bytes: 3000,
    };
    assert_eq!(
        report::written_text(ID, &one, 0),
        format!("{ID}: results.json written, 1 dwell, against {BASE_ID}, in 0 ms")
    );
    // On the board, the card thread's stack kept, for bring-up.
    assert_eq!(
        report::with_stack_kept(&report::written_text(ID, &one, 0), 9876),
        format!(
            "{ID}: results.json written, 1 dwell, against {BASE_ID}, in 0 ms; the card's thread \
             kept 9876 bytes of its stack"
        )
    );
    let refusal = Refused {
        code: "not_found",
        text: format!("no experiment {ID} on the card"),
    };
    assert_eq!(
        report::not_written_text(ID, &refusal),
        format!("{ID}: results.json not written (not_found): no experiment {ID} on the card")
    );
    assert_eq!(
        report::short_of_memory_text(ID, 98_765),
        format!("{ID}: results.json not written, 96 KB free: report id={ID} writes it later")
    );
}

/// **The reader's count**: a pause once 16 KB are read since the last, the count begun again; none
/// a byte short of it, nor for a read of nothing.
#[test]
fn the_reader_counts_16_kb_to_a_pause() {
    assert_eq!(report::paced(12 * 1024, 4096), (0, true));
    assert_eq!(report::paced(8 * 1024, 4096), (12 * 1024, false));
    assert_eq!(report::paced(16 * 1024 - 1, 0), (16 * 1024 - 1, false));
    assert_eq!(report::paced(16 * 1024 - 1, 1), (0, true));
    assert_eq!(report::paced(0, 20 * 1024), (0, true));
}

/// **The reader sleeps 1 ms after every 16 KB**: a points.csv of 1 MB takes at least as many
/// milliseconds as it holds 16 KB, 64, whatever the desktop's speed. Its one long line, past the
/// longest row the report reads, is passed over, so that the time is the reading's, where the
/// desktop's own work takes some 20 ms.
#[test]
fn the_reader_pauses_after_every_16_kb() {
    let card = TestCard::new("paced");
    let mut points = PointsRow::csv_header();
    points.push('\n');
    points.push_str(&"x".repeat(1024 * 1024));
    points.push('\n');
    let pauses = points.len() / (16 * 1024);
    assert_eq!(pauses, 64, "{} bytes", points.len());
    put_experiment(&card, ID, Some(&config_json(ID, None)), Some(&points));
    let started = Instant::now();
    let written = write_report(&Base::Recorded);
    let took_ms = started.elapsed().as_millis();
    assert_eq!(written.dwells, 0);
    assert!(
        took_ms >= pauses as u128,
        "{took_ms} ms for {pauses} pauses"
    );
}

/// **A card made of the caller's folder stays when it is let go** (`card::use_folder`, the
/// example's): the report written into it is there after, for tools/test_results.py to read.
#[test]
fn a_card_of_the_callers_folder_is_kept() {
    let card = TestCard::new("callers_folder");
    let folder = card.file("callers");
    if let Err(error) = fs::create_dir_all(&folder) {
        panic!("{error}");
    }
    {
        let kept = card::use_folder(&folder);
        put_one_sweep(&kept, ID, None, 1000.0);
        write_report(&Base::Recorded);
    }
    assert!(folder
        .join(format!("experiments/{ID}/results.json"))
        .is_file());
}
