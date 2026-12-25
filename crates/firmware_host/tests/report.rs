//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's report.rs on the desktop** (protocol.md, "The report"; "Commands", `report`):
//! results.json written into an experiment's folder on a card the test makes, from a points.csv it
//! prints with the crate's `PointsRow::csv_row`, as the board's journal writes one, an events.csv
//! and a small config.json. The file is written whole, through `.new`, which is gone after, a stale
//! one first; it is `results::write`'s own document, byte for byte; the folder's bytes are counted
//! but the report's own files; an experiment not on the card, or without its points.csv, is
//! `not_found`; no base is ever read, the one config.json names copied as it is; an id that is not
//! an experiment's is `bad_argument`; a points.csv without a column the report reads is `refused`,
//! and a read or a write the card refuses `card_error` with its path; a config.json or an events.csv
//! that cannot be read a note; every read and write of the card through the report's three buffers,
//! its reader's and its writer's too, and a buffer the heap cannot give `busy`; the event's words;
//! the reader's pause after every 16 KB, points.csv read twice; and a card made of the caller's
//! folder, as the example makes one, kept when it is let go.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Instant;

use experiment::json::{self, Json};
use experiment::results::{self, Input, Inputs, Problem, Written};
use experiment::{
    EventsRow, EventsRowKind, Excursions, Flags, Leg, Means, Point, PointsRow, Window, WindowKind,
};
use firmware_host::drivers::card::{self, TestCard};
use firmware_host::placement;
use firmware_host::report::{self, Memory, Refused, Short};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id, and the base its config.json names.
const ID: &str = "2026-12-06_1510_p08a";
const BASE_ID: &str = "2026-12-06_1420_base01";

/// When the test says the report was made, and by what.
const MADE: &str = "2026-12-06T15:52:10+01:00";
const MADE_BY: &str = "0.1.test";

// --- the folders ---------------------------------------------------------------------------------

/// **A zero's row as the board prints it**: 5 s from `start_s`, 9 V and 0.5 A.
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
            current_a: Some(0.5),
            power_w: Some(4.5),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// **A dwell's row as the board prints it**: 5 s from `start_s`, its speed the target's, 9 V and
/// 6 W, 1.5 W less idle, the thrust a gram for each 1,000 RPM, the levels 50, 51 and 52 dB, the ESC
/// at 30 °C.
fn printed_dwell(leg: Leg, index: u32, target_rpm: f32, start_s: i64) -> PointsRow {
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
            thrust_g: Some(target_rpm as f64 / 1000.0),
            cell_mean: Some(99_000.0),
            rpm: Some(target_rpm as f64),
            supply_v: Some(9.0),
            current_a: Some(0.7),
            power_w: Some(6.0),
            power_less_idle_w: Some(1.5),
            sound_top_dba: Some(50.0),
            sound_plane_dba: Some(51.0),
            sound_bottom_dba: Some(52.0),
            esc_temperature_c: Some(30.0),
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

/// **One sweep, three points up and two down**, the silence and the silence after about it.
fn one_sweep() -> Vec<PointsRow> {
    let mut rows = vec![
        printed_silence(WindowKind::Silence, 0),
        printed_zero(
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1,
            },
            10,
        ),
    ];
    for (index, target) in [3000.0, 4000.0, 5000.0].into_iter().enumerate() {
        rows.push(printed_dwell(
            Leg::Up,
            index as u32 + 1,
            target,
            20 + 10 * index as i64,
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroTurn {
            sweep: 1,
            attempt: 1,
        },
        50,
    ));
    for (index, target) in [4500.0, 3500.0].into_iter().enumerate() {
        rows.push(printed_dwell(
            Leg::Down,
            index as u32 + 1,
            target,
            60 + 10 * index as i64,
        ));
    }
    rows.push(printed_zero(
        WindowKind::ZeroAfter {
            sweep: 1,
            attempt: 1,
        },
        80,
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

/// **events.csv's text**: its start, a stop and a warning, as the tap writes them.
fn events_csv() -> String {
    let mut text = EventsRow::csv_header();
    text.push('\n');
    for (time_s, kind, line) in [
        (
            1,
            EventsRowKind::Event,
            format!("event time_us=1000000 kind=start text={ID}"),
        ),
        (
            2,
            EventsRowKind::Warning,
            "warning time_us=2000000 code=card_slow text=a write took 612 ms".to_string(),
        ),
        (
            3,
            EventsRowKind::Stop,
            "stop time_us=3000000 reason=force_limit value=110.5".to_string(),
        ),
    ] {
        let row = EventsRow {
            time_us: time_s * SECOND_US,
            client: None,
            kind,
            text: line,
        };
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **An experiment's config.json**, as small as the report needs: its id, its base (`None` for
/// `null`), its sweep, three up and two down, and its times.
fn config_json(id: &str, base: Option<&str>) -> String {
    let base = match base {
        Some(base) => json::quoted(base),
        None => "null".to_string(),
    };
    format!(
        "{{\"sweep\": {{\"start_rpm\": 3000, \"top_rpm\": 5000, \"step_up_rpm\": 1000, \"step_down_rpm\": 1000, \
         \"down_offset_rpm\": 500, \"dwell_s\": 5, \"sweeps\": 1}},\n \
         \"started\": \"2026-12-06T15:10:00+01:00\", \"finished\": \"2026-12-06T15:12:00+01:00\",\n \
         \"kind\": \"propeller\", \"id\": {}, \"name\": \"p08a\", \"state\": \"done\", \"dry_run\": \"no\", \"base\": {base}}}\n",
        json::quoted(id)
    )
}

/// **An experiment's folder on the card**: `experiments/<id>/` with its config.json, its
/// points.csv and its events.csv, each when given.
fn put_experiment(
    card: &TestCard,
    id: &str,
    config: Option<&str>,
    points: Option<&str>,
    events: Option<&str>,
) {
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
    if let Some(events) = events {
        put(&folder.join("events.csv"), events);
    }
}

/// A file written, or the test stops.
fn put(path: &Path, text: &str) {
    if let Err(error) = fs::write(path, text) {
        panic!("{}: {error}", path.display());
    }
}

/// **The experiment, its points and its events**, its config.json naming `base`.
fn put_one_sweep(card: &TestCard, id: &str, base: Option<&str>) {
    put_experiment(
        card,
        id,
        Some(&config_json(id, base)),
        Some(&csv(&one_sweep())),
        Some(&events_csv()),
    );
}

/// The path of a file of the experiment's folder.
fn in_folder(card: &TestCard, name: &str) -> std::path::PathBuf {
    card.file(&format!("experiments/{ID}/{name}"))
}

/// **The report written**, or the test stops with why not.
fn write_report() -> Written {
    match report::write(ID, Some(MADE.to_string()), MADE_BY) {
        Ok(written) => written,
        Err(refused) => panic!("not written: {refused:?}"),
    }
}

/// **The report refused**, or the test stops.
fn report_refused(id: &str) -> Refused {
    match report::write(id, None, MADE_BY) {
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

/// A JSON number, as printed.
fn number(printed: &str) -> Json {
    Json::Number(printed.to_string())
}

/// The rows of a table member, `dwells.rows`.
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

/// The notes of the card's results.json.
fn notes_of_card(card: &TestCard) -> Vec<String> {
    notes(&results_json(card))
}

/// The size of a file of the experiment's folder.
fn size(card: &TestCard, name: &str) -> u64 {
    match fs::metadata(in_folder(card, name)) {
        Ok(metadata) => metadata.len(),
        Err(error) => panic!("{name}: {error}"),
    }
}

// --- written -------------------------------------------------------------------------------------

/// **results.json is written whole, and no `.new` is left**: the format, when and by what, the
/// summary, every dwell, and its length the count the crate gives.
#[test]
fn results_json_is_written_and_no_new_is_left() {
    let card = TestCard::new("written");
    put_one_sweep(&card, ID, None);
    let written = write_report();
    assert_eq!(written.dwells, 5);
    assert!(!in_folder(&card, "results.json.new").exists());
    let top = results_json(&card);
    assert_eq!(at(&top, "format"), &text(results::FORMAT));
    assert_eq!(at(&top, "made"), &text(MADE));
    assert_eq!(at(&top, "made_by"), &text(MADE_BY));
    assert_eq!(at(&top, "experiment.id"), &text(ID));
    assert_eq!(at(&top, "summary.duration_s"), &number("120.000"));
    assert_eq!(at(&top, "summary.points.planned"), &number("5"));
    assert_eq!(at(&top, "summary.points.recorded"), &number("5"));
    assert_eq!(at(&top, "summary.ranges.thrust_g.min"), &number("3"));
    assert_eq!(at(&top, "summary.ranges.thrust_g.max"), &number("5"));
    assert_eq!(at(&top, "summary.stops.force_limit"), &number("1"));
    assert_eq!(at(&top, "summary.warnings.card_slow"), &number("1"));
    assert_eq!(rows(&top, "dwells.rows").len(), 5);
    assert_eq!(notes(&top), Vec::<String>::new());
    assert_eq!(written.bytes, size(&card, "results.json"));
}

/// **The folder's bytes**: every file under it, its subfolders' too, but the report's own,
/// results.json and its `.new`; a report.html, which this firmware never writes, counted like any
/// other file. Counted before results.json.new is written, so that a report written again counts
/// the same.
#[test]
fn the_folders_bytes_leave_out_the_reports_own() {
    let card = TestCard::new("card_bytes");
    put_one_sweep(&card, ID, None);
    let audio = in_folder(&card, "audio");
    if let Err(error) = fs::create_dir_all(&audio) {
        panic!("{error}");
    }
    put(&audio.join("silence_top.wav"), &"w".repeat(2000));
    put(&in_folder(&card, "report.html"), &"h".repeat(777));
    put(&in_folder(&card, "report.html.new"), "cut");
    write_report();
    let expected = size(&card, "config.json")
        + size(&card, "points.csv")
        + size(&card, "events.csv")
        + 2000
        + 777
        + 3;
    let printed = expected.to_string();
    assert_eq!(
        at(&results_json(&card), "summary.card_bytes"),
        &number(&printed)
    );
    // Again, with results.json there: the same count.
    write_report();
    assert_eq!(
        at(&results_json(&card), "summary.card_bytes"),
        &number(&printed)
    );
    // The stand-in's count is the crate's, by the same rule.
    assert_eq!(
        card::folder_bytes(&format!("experiments/{ID}"), results::counted_on_card),
        Ok(expected)
    );
}

/// **The file is `results::write`'s, byte for byte**: the crate's writer, given the same folder's
/// files read by plain readers and the same count of its bytes, writes the very bytes report.rs
/// put on the card.
#[test]
fn the_file_is_the_crates_document_byte_for_byte() {
    let card = TestCard::new("byte_for_byte");
    put_one_sweep(&card, ID, Some(BASE_ID));
    write_report();
    let on_card = match fs::read(in_folder(&card, "results.json")) {
        Ok(bytes) => bytes,
        Err(error) => panic!("{error}"),
    };
    let folder = card.file(&format!("experiments/{ID}"));
    let config = match fs::read_to_string(folder.join("config.json")) {
        Ok(config) => config,
        Err(error) => panic!("{error}"),
    };
    let facts = match json::parse(&config) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    };
    let open = |name: &str| match fs::File::open(folder.join(name)) {
        Ok(file) => BufReader::new(file),
        Err(error) => panic!("{error}"),
    };
    let inputs = Inputs {
        facts: Ok(facts),
        points: open("points.csv"),
        events: Ok(open("events.csv")),
        card_bytes: results::folder_bytes(&folder, results::counted_on_card),
    };
    let mut expected = Vec::new();
    if let Err(problem) = results::write(&mut expected, inputs, Some(MADE), MADE_BY) {
        panic!("{}", problem.words());
    }
    assert!(
        on_card == expected,
        "report.rs wrote other bytes than results::write"
    );
}

/// **No base is ever read**: the one config.json names is copied as it is, on the card or not, a
/// path out of `experiments/` among them, and the report is the same either way.
#[test]
fn no_base_is_read_the_one_named_copied() {
    let card = TestCard::new("base_copied");
    put_one_sweep(&card, ID, Some(BASE_ID));
    write_report();
    let alone = results_json(&card);
    assert_eq!(at(&alone, "experiment.base"), &text(BASE_ID));
    put_one_sweep(&card, BASE_ID, None);
    write_report();
    let beside = results_json(&card);
    assert_eq!(alone, beside);
    put_one_sweep(&card, ID, Some("../outside"));
    write_report();
    assert_eq!(
        at(&results_json(&card), "experiment.base"),
        &text("../outside")
    );
    assert_eq!(notes_of_card(&card), Vec::<String>::new());
}

/// **A `.new` a reset left is removed first**: by a report that is written, and by one that is
/// refused for its points.csv, which leaves no `.new` of its own either.
#[test]
fn a_stale_new_is_removed_first() {
    let card = TestCard::new("stale_new");
    put_one_sweep(&card, ID, None);
    put(
        &in_folder(&card, "results.json.new"),
        "{\"format\": \"propeller_prober results 2\", \"made\"",
    );
    write_report();
    assert!(!in_folder(&card, "results.json.new").exists());
    assert_eq!(at(&results_json(&card), "format"), &text(results::FORMAT));

    put(&in_folder(&card, "results.json.new"), "cut short");
    put(&in_folder(&card, "points.csv"), "sweep,leg\n");
    let refusal = report_refused(ID);
    assert_eq!(refusal.code, "refused");
    assert!(!in_folder(&card, "results.json.new").exists());
}

// --- not found and bad arguments -----------------------------------------------------------------

/// **No folder, or no points.csv in it, is `not_found`**, and nothing is made.
#[test]
fn no_folder_or_no_points_csv_is_not_found() {
    let card = TestCard::new("not_found");
    let refusal = report_refused(ID);
    assert_eq!(
        refusal,
        Refused {
            code: "not_found",
            text: format!("no experiment {ID} on the card")
        }
    );
    assert!(!card.file("experiments").exists());

    put_experiment(&card, ID, Some(&config_json(ID, None)), None, None);
    let refusal = report_refused(ID);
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
        report_refused(ID),
        Refused {
            code: "not_found",
            text: format!("no experiment {ID} on the card")
        }
    );

    if let Err(error) = fs::remove_file(experiments.join(ID)) {
        panic!("{error}");
    }
    put_experiment(&card, ID, Some(&config_json(ID, None)), None, None);
    if let Err(error) = fs::create_dir_all(in_folder(&card, "points.csv")) {
        panic!("{error}");
    }
    assert_eq!(
        report_refused(ID),
        Refused {
            code: "not_found",
            text: format!("{ID} has no points.csv on the card")
        }
    );
}

/// **An id that is not an experiment's is `bad_argument`**: nothing is opened, nothing written.
#[test]
fn an_id_that_is_not_an_experiments_is_bad_argument() {
    let card = TestCard::new("bad_argument");
    put_one_sweep(&card, ID, None);
    for id in [
        "../experiments/2026-12-06_1510_p08a",
        "2026-12-06_1510_p08a/..",
        "",
        "p08a",
    ] {
        let refusal = report_refused(id);
        assert_eq!(refusal.code, "bad_argument", "{id:?}");
        assert_eq!(refusal.text, format!("{id} is not an experiment's id"));
    }
    assert!(!in_folder(&card, "results.json").exists());
}

// --- what the report cannot read -----------------------------------------------------------------

/// **A points.csv without a column the report reads is `refused`**, in the crate's words, and
/// nothing is written.
#[test]
fn a_points_csv_without_a_required_column_is_refused() {
    let card = TestCard::new("refused");
    let full = csv(&one_sweep());
    // The header without `kind`, the rows as they are: the report cannot tell a dwell from a zero.
    let header = PointsRow::csv_header();
    let without_kind: Vec<&str> = header
        .split(',')
        .filter(|column| *column != "kind")
        .collect();
    let points = full.replacen(&header, &without_kind.join(","), 1);
    put_experiment(
        &card,
        ID,
        Some(&config_json(ID, None)),
        Some(&points),
        Some(&events_csv()),
    );
    let refusal = report_refused(ID);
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
/// written all the same; one past config.rs's 16 KB too, and one at it is read.
#[test]
fn an_unreadable_config_json_is_a_note() {
    let card = TestCard::new("config_unreadable");
    put_experiment(
        &card,
        ID,
        Some("{\"id\": "),
        Some(&csv(&one_sweep())),
        Some(&events_csv()),
    );
    let written = write_report();
    assert_eq!(written.dwells, 5);
    let top = results_json(&card);
    assert_eq!(at(&top, "experiment.id"), &Json::Null);
    assert_eq!(at(&top, "summary.points.planned"), &Json::Null);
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
    write_report();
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
    write_report();
    assert_eq!(notes_of_card(&card), Vec::<String>::new());
    assert_eq!(at(&results_json(&card), "experiment.id"), &text(ID));
}

/// **An events.csv that cannot be opened is a note**, the stops and the warnings `null`, and the
/// report is written all the same.
#[test]
fn a_missing_events_csv_is_a_note() {
    let card = TestCard::new("events_missing");
    put_experiment(
        &card,
        ID,
        Some(&config_json(ID, None)),
        Some(&csv(&one_sweep())),
        None,
    );
    let written = write_report();
    assert_eq!(written.dwells, 5);
    let top = results_json(&card);
    assert_eq!(at(&top, "summary.stops"), &Json::Null);
    assert_eq!(at(&top, "summary.warnings"), &Json::Null);
    let notes = notes(&top);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("events.csv unreadable: ")
            && notes[0].ends_with(": stops and warnings not counted"),
        "{notes:?}"
    );
}

/// **A write the card refuses is `card_error`, its path named**: an old results.json that cannot be
/// removed, here a folder of that name, leaves the new file whole as its `.new`, which the next
/// report removes.
#[test]
fn a_write_the_card_refuses_is_card_error_with_the_path() {
    let card = TestCard::new("card_error");
    put_one_sweep(&card, ID, None);
    let in_the_way = in_folder(&card, "results.json");
    if let Err(error) = fs::create_dir_all(in_the_way.join("inside")) {
        panic!("{error}");
    }
    let refusal = report_refused(ID);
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
    write_report();
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **A read the card refuses is `card_error`, the file named**: points.csv, or events.csv. Linux's
/// `/proc/self/mem` stands in for a file whose reading fails: it opens as a file, and its first
/// read, at the address 0, which nothing maps, fails with an input/output error.
#[cfg(target_os = "linux")]
#[test]
fn a_read_the_card_refuses_is_card_error_with_the_path() {
    let card = TestCard::new("read_error");
    put_experiment(
        &card,
        ID,
        Some(&config_json(ID, None)),
        None,
        Some(&events_csv()),
    );
    if let Err(error) = std::os::unix::fs::symlink("/proc/self/mem", in_folder(&card, "points.csv"))
    {
        panic!("{error}");
    }
    let refusal = report_refused(ID);
    assert_eq!(refusal.code, "card_error");
    assert!(
        refusal
            .text
            .starts_with(&format!("experiments/{ID}/points.csv: ")),
        "{}",
        refusal.text
    );
    assert!(!in_folder(&card, "results.json.new").exists());

    if let Err(error) = fs::remove_file(in_folder(&card, "points.csv")) {
        panic!("{error}");
    }
    put(&in_folder(&card, "points.csv"), &csv(&one_sweep()));
    if let Err(error) = fs::remove_file(in_folder(&card, "events.csv")) {
        panic!("{error}");
    }
    if let Err(error) = std::os::unix::fs::symlink("/proc/self/mem", in_folder(&card, "events.csv"))
    {
        panic!("{error}");
    }
    let refusal = report_refused(ID);
    assert_eq!(refusal.code, "card_error");
    assert!(
        refusal
            .text
            .starts_with(&format!("experiments/{ID}/events.csv: ")),
        "{}",
        refusal.text
    );
    assert!(!in_folder(&card, "results.json.new").exists());
}

/// **Each problem of `results::write` in the reply's words**: a write the card refused names
/// results.json.new; a read, the file it was in; a header, `refused` in the crate's words.
#[test]
fn each_problem_is_worded_with_its_path() {
    let paths = report::Paths {
        points: "p",
        events: "e",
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
            Problem::Read(Input::Points, io::Error::other("lost")),
            &paths
        ),
        Refused {
            code: "card_error",
            text: "p: lost".to_string()
        }
    );
    assert_eq!(
        report::refusal_of(
            Problem::Read(Input::Events, io::Error::other("lost")),
            &paths
        ),
        Refused {
            code: "card_error",
            text: "e: lost".to_string()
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

// --- where the card's bytes go ------------------------------------------------------------------

/// **A file of the base run kept in the repository** (propellers/base_data), read whole.
fn base_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../propellers/base_data")
        .join(name);
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{}: {error}", path.display()),
    }
}

/// **Every read and every write of the card goes through the report's buffers** (report.rs, the
/// module's notes, "Memory"): on the board, the three are internal RAM the DMA reaches, and
/// anything else the report holds is PSRAM, which no read of the card may land in. The card's
/// stand-in counts each read and write of a report by where its bytes lie: the stand's own base
/// run, its config.json padded to 15 KB, so that it is read in four pieces, and points.csv and
/// events.csv of several pieces each, points.csv read twice.
#[test]
fn every_read_and_write_of_the_card_goes_through_the_reports_buffers() {
    let card = TestCard::new("transfers");
    let config = base_file("config.json");
    // JSON allows spaces between a value and the object's end: the members stay the same.
    let padded = match config.trim_end().strip_suffix('}') {
        Some(members) => format!("{members}{}}}\n", " ".repeat(15 * 1024 - config.len())),
        None => panic!("config.json does not end its object"),
    };
    assert!(padded.len() > 3 * report::BUFFER_BYTES, "{}", padded.len());
    let points = base_file("points.csv");
    let events = base_file("events.csv");
    assert!(points.len() > report::BUFFER_BYTES && events.len() > report::BUFFER_BYTES);
    put_experiment(&card, ID, Some(&padded), Some(&points), Some(&events));
    // Whatever earlier work on this thread counted is let go first.
    let _ = card::take_transfers();
    let written = write_report();
    assert!(written.dwells > 0, "{written:?}");
    let transfers = card::take_transfers();
    // config.json in four reads and its end, points.csv twice and events.csv once, two reads or
    // more each and their ends, and results.json written: some reads and writes, none elsewhere.
    assert!(transfers.inside >= 12, "{transfers:?}");
    assert_eq!(transfers.outside, 0, "{transfers:?}");
}

/// **A buffer the heap cannot give is `busy`**, and nothing is written: the first two made, the
/// third not, as the board's heap answers with no piece of the RAM the DMA reaches left; those
/// made are freed again. The run's end says what writes it later.
#[test]
fn a_buffer_the_heap_cannot_give_is_busy_and_nothing_is_written() {
    let card = TestCard::new("no_buffer");
    put_one_sweep(&card, ID, None);
    placement::dma_blocks_left(Some(2));
    let refused = report_refused(ID);
    placement::dma_blocks_left(None);
    assert_eq!(refused.code, "busy");
    assert_eq!(
        refused.text,
        "no 4 KB of DMA-capable internal RAM in one piece for the report's buffers"
    );
    assert!(!in_folder(&card, "results.json").exists());
    assert!(!in_folder(&card, "results.json.new").exists());
    // The buffers made were let go: a report now has all three.
    let written = write_report();
    assert!(written.dwells > 0, "{written:?}");
}

/// **A reader or a writer that notes where each read lands and each write comes from**, as the
/// card's DMA would take them: the bytes it gives, or takes, and the addresses.
struct Noting {
    given: Vec<u8>,
    place: usize,
    taken: Vec<u8>,
    /// Each read's or write's first address and length.
    seen: Vec<(usize, usize)>,
}

impl Noting {
    fn giving(bytes: Vec<u8>) -> Noting {
        Noting {
            given: bytes,
            place: 0,
            taken: Vec::new(),
            seen: Vec::new(),
        }
    }

    /// Whether every read or write lay inside `buffer`.
    fn all_inside(&self, buffer: &[u8]) -> bool {
        let first = buffer.as_ptr() as usize;
        for &(start, length) in &self.seen {
            if start < first || start + length > first + buffer.len() {
                return false;
            }
        }
        true
    }
}

impl Read for Noting {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.seen.push((into.as_ptr() as usize, into.len()));
        let count = into.len().min(self.given.len() - self.place);
        into[..count].copy_from_slice(&self.given[self.place..self.place + count]);
        self.place += count;
        Ok(count)
    }
}

impl Seek for Noting {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match to {
            SeekFrom::Start(place) => self.place = place as usize,
            other => panic!("only a seek from the start is asked: {other:?}"),
        }
        Ok(self.place as u64)
    }
}

impl Write for Noting {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.seen.push((bytes.as_ptr() as usize, bytes.len()));
        self.taken.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// **Bytes counted 0 to 250 and round again**, as many as asked: no run of them repeats on a
/// buffer's bounds, so that a byte read from the wrong place shows.
fn counted_bytes(count: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(count);
    for number in 0..count {
        bytes.push((number % 251) as u8);
    }
    bytes
}

/// **The report's reader reads the file into its buffer alone** (report.rs, `Lent`): asked for
/// more than its buffer holds, a line at a time, or from the start again, it reads into the
/// buffer and copies on, where std's `BufReader` reads a large request straight into the caller's
/// memory -- on the board PSRAM, inside the placement.
#[test]
fn the_reader_reads_the_file_into_its_buffer_alone() {
    let mut bytes = counted_bytes(10_000);
    // Lines, for `read_line`: a line end every 1,000 bytes.
    for place in (999..bytes.len()).step_by(1000) {
        bytes[place] = b'\n';
    }
    let mut buffer = vec![0u8; report::BUFFER_BYTES];
    let mut file = Noting::giving(bytes.clone());
    // A block of its own, as the reader borrows the buffer and the file: once it ends, both can be
    // looked at.
    {
        let mut reader = report::Lent::new(&mut file, &mut buffer);
        // Far more than the buffer at once: read_to_end asks for ever larger pieces.
        let mut whole = Vec::new();
        if let Err(error) = reader.read_to_end(&mut whole) {
            panic!("{error}");
        }
        assert_eq!(whole, bytes);
        // From the start again, a line at a time, as `results::write` reads points.csv twice.
        if let Err(error) = reader.seek(SeekFrom::Start(0)) {
            panic!("{error}");
        }
        let mut lines = Vec::new();
        loop {
            let mut line = Vec::new();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) => break,
                Ok(_) => lines.extend_from_slice(&line),
                Err(error) => panic!("{error}"),
            }
        }
        assert_eq!(lines, bytes);
    }
    assert!(file.seen.len() >= 6, "{:?}", file.seen);
    assert!(file.all_inside(&buffer), "{:?}", file.seen);
}

/// **The report's writer writes the file from its buffer alone** (report.rs, `Staged`): a piece
/// longer than its buffer, small pieces, then the rest at a flush, each written to the file from the
/// buffer, where std's `BufWriter` hands a piece as long as its buffer straight to the file.
#[test]
fn the_writer_writes_the_file_from_its_buffer_alone() {
    let bytes = counted_bytes(10_000);
    let mut buffer = vec![0u8; report::BUFFER_BYTES];
    let mut file = Noting::giving(Vec::new());
    // A block of its own, as the writer borrows the buffer and the file.
    {
        let mut writer = report::Staged::new(&mut file, &mut buffer);
        // A piece of 9,000 bytes at once, then the rest in small ones.
        if let Err(error) = writer.write_all(&bytes[..9000]) {
            panic!("{error}");
        }
        for piece in bytes[9000..].chunks(7) {
            if let Err(error) = writer.write_all(piece) {
                panic!("{error}");
            }
        }
        if let Err(error) = writer.flush() {
            panic!("{error}");
        }
    }
    assert_eq!(file.taken, bytes);
    assert!(file.seen.len() >= 3, "{:?}", file.seen);
    assert!(file.all_inside(&buffer), "{:?}", file.seen);
}

/// **config.json is read through a buffer alone** (report.rs, `read_through`): the file's bytes,
/// read into the piece and copied on, at most as many as asked for.
#[test]
fn config_json_is_read_through_its_buffer_alone() {
    let bytes = counted_bytes(10_000);
    let mut piece = vec![0u8; report::BUFFER_BYTES];
    let mut file = Noting::giving(bytes.clone());
    let read = match report::read_through(&mut file, &mut piece, 16 * 1024 + 1) {
        Ok(read) => read,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(read, bytes);
    assert!(file.seen.len() >= 3, "{:?}", file.seen);
    assert!(file.all_inside(&piece), "{:?}", file.seen);
    // At most `most` bytes, however long the file.
    let mut file = Noting::giving(bytes.clone());
    let read = match report::read_through(&mut file, &mut piece, 5000) {
        Ok(read) => read,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(read, bytes[..5000]);
    assert!(file.all_inside(&piece), "{:?}", file.seen);
}

// --- the event and the pace ----------------------------------------------------------------------

/// **The event's words**: written, one dwell said as one, with no base in them; not written, with
/// the code; and short of memory, the free RAM in KB and what writes it later.
#[test]
fn the_events_words() {
    let one = Written {
        dwells: 1,
        notes: 0,
        bytes: 3000,
    };
    assert_eq!(
        report::written_text(ID, &one, 0),
        format!("{ID}: results.json written, 1 dwell, in 0 ms")
    );
    let many = Written {
        dwells: 29,
        notes: 2,
        bytes: 9000,
    };
    assert_eq!(
        report::written_text(ID, &many, 312),
        format!("{ID}: results.json written, 29 dwells, in 312 ms")
    );
    // On the board, the card thread's stack kept, for bring-up.
    assert_eq!(
        report::with_stack_kept(&report::written_text(ID, &one, 0), 9876),
        format!(
            "{ID}: results.json written, 1 dwell, in 0 ms; the card's thread kept 9876 bytes of \
             its stack"
        )
    );
    // And the heap the report began with, after the stack's words: all the internal RAM free, the
    // part the DMA reaches, and its largest piece, in whole KB.
    let begun = Memory {
        free_bytes: 67_900,
        dma_free_bytes: 29_000,
        dma_largest_bytes: 12_500,
    };
    assert_eq!(
        report::with_memory(
            &report::with_stack_kept(&report::written_text(ID, &one, 0), 9876),
            begun
        ),
        format!(
            "{ID}: results.json written, 1 dwell, in 0 ms; the card's thread kept 9876 bytes of \
             its stack; begun with 66 KB of internal RAM free, 28 KB of it DMA-capable, 12 KB in \
             one piece"
        )
    );
    // The same three, as wifi.rs's start event ends.
    assert_eq!(
        report::memory_words(begun),
        "66 KB of internal RAM free, 28 KB of it DMA-capable, 12 KB in one piece"
    );
    let refusal = Refused {
        code: "not_found",
        text: format!("no experiment {ID} on the card"),
    };
    assert_eq!(
        report::not_written_text(ID, &refusal),
        format!("{ID}: results.json not written (not_found): no experiment {ID} on the card")
    );
    // At a run's end, a refusal but `busy` is said as anywhere else; `busy`, the buffers no longer
    // to be had as the job began, says what writes it later, as a shortage seen first does.
    assert_eq!(
        report::not_written_at_the_end_text(ID, &refusal),
        report::not_written_text(ID, &refusal)
    );
    let busy = Refused {
        code: "busy",
        text: "no 4 KB of DMA-capable internal RAM in one piece for the report's buffers"
            .to_string(),
    };
    assert_eq!(
        report::not_written_at_the_end_text(ID, &busy),
        format!(
            "{ID}: results.json not written (busy): no 4 KB of DMA-capable internal RAM in one \
             piece for the report's buffers: report id={ID} writes it later"
        )
    );
    // At a run's end without the memory: the words protocol.md gives when too little is free, and
    // when enough is free but too little of it that the DMA reaches.
    let short_in_all = Memory {
        free_bytes: 41_000,
        dma_free_bytes: 20_000,
        dma_largest_bytes: 9_000,
    };
    let short_for_dma = Memory {
        free_bytes: 57_400,
        dma_free_bytes: 14_400,
        dma_largest_bytes: 4_500,
    };
    assert_eq!(
        report::short_of_memory_text(ID, Short::Free(short_in_all)),
        format!("{ID}: results.json not written, 40 KB free: report id={ID} writes it later")
    );
    assert_eq!(
        report::short_of_memory_text(ID, Short::Dma(short_for_dma)),
        format!(
            "{ID}: results.json not written, 56 KB free, 14 KB of it DMA-capable, 4 KB in one \
             piece: report id={ID} writes it later"
        )
    );
    // And `report`'s `busy`.
    assert_eq!(
        report::busy_text(Short::Free(short_in_all)),
        "40 KB of internal RAM free, and a report needs 48 KB: try again later"
    );
    assert_eq!(
        report::busy_text(Short::Dma(short_for_dma)),
        "56 KB of internal RAM free, 14 KB of it DMA-capable, 4 KB in one piece, and a report \
         needs 15 KB DMA-capable in pieces of 5 KB: try again later"
    );
}

/// **When a report may begin** (report.rs, `LEAST_FREE_HEAP_BYTES`): 48 KB of internal RAM free
/// in all -- its three 4 KB buffers, 2 KB beside them and 20 KB for the Wi-Fi, lwIP and the pages,
/// rounded up to 16 KB -- and of the RAM the DMA reaches, 15 KB free, its largest piece 5 KB, a
/// buffer with the heap's alignment and rounding. The total is looked at first; a byte short of
/// any is too little.
#[test]
fn a_report_begins_with_48_kb_free_15_kb_of_it_dma_capable_in_pieces_of_5_kb() {
    assert_eq!(report::BUFFER_BYTES, 4096);
    assert_eq!(report::BUFFER_COUNT, 3);
    assert_eq!(report::BUFFER_PIECE_BYTES, 5 * 1024);
    assert_eq!(report::LEAST_DMA_FREE_BYTES, 15 * 1024);
    assert_eq!(report::LEAST_FREE_HEAP_BYTES, 48 * 1024);
    let enough = Memory {
        free_bytes: report::LEAST_FREE_HEAP_BYTES,
        dma_free_bytes: report::LEAST_DMA_FREE_BYTES,
        dma_largest_bytes: report::BUFFER_PIECE_BYTES,
    };
    assert_eq!(report::short_of_memory(enough), None);
    // A byte short of each, alone.
    let total = Memory {
        free_bytes: enough.free_bytes - 1,
        ..enough
    };
    assert_eq!(report::short_of_memory(total), Some(Short::Free(total)));
    let dma = Memory {
        dma_free_bytes: enough.dma_free_bytes - 1,
        ..enough
    };
    assert_eq!(report::short_of_memory(dma), Some(Short::Dma(dma)));
    let piece = Memory {
        dma_largest_bytes: enough.dma_largest_bytes - 1,
        ..enough
    };
    assert_eq!(report::short_of_memory(piece), Some(Short::Dma(piece)));
    // All short: the total is said.
    let all = Memory {
        free_bytes: 20 * 1024,
        dma_free_bytes: 4 * 1024,
        dma_largest_bytes: 1024,
    };
    assert_eq!(report::short_of_memory(all), Some(Short::Free(all)));
    // The run's ends of 2026-12-21 said 54 to 56 KB free in all, where 64 KB were asked: with
    // the last dwell's samples given back, some 12 KB more, one begins, given room for its
    // buffers in the RAM the DMA reaches.
    let at_an_end = Memory {
        free_bytes: 66 * 1024,
        dma_free_bytes: 26 * 1024,
        dma_largest_bytes: 9 * 1024,
    };
    assert_eq!(report::short_of_memory(at_an_end), None);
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

/// **The reader sleeps 1 ms after every 16 KB, and points.csv is read twice**: a points.csv of 1 MB
/// takes at least as many milliseconds as it holds 16 KB, 64, twice over, whatever the desktop's
/// speed. Its one long line, past the longest row the report reads, is passed over, so that the
/// time is the reading's, where the desktop's own work takes some 20 ms.
#[test]
fn the_reader_pauses_after_every_16_kb() {
    let card = TestCard::new("paced");
    let mut points = PointsRow::csv_header();
    points.push('\n');
    points.push_str(&"x".repeat(1024 * 1024));
    points.push('\n');
    let pauses = points.len() / (16 * 1024);
    assert_eq!(pauses, 64, "{} bytes", points.len());
    put_experiment(
        &card,
        ID,
        Some(&config_json(ID, None)),
        Some(&points),
        Some(&events_csv()),
    );
    let started = Instant::now();
    let written = write_report();
    let took_ms = started.elapsed().as_millis();
    assert_eq!(written.dwells, 0);
    assert!(
        took_ms >= 2 * pauses as u128,
        "{took_ms} ms for twice {pauses} pauses"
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
        put_one_sweep(&kept, ID, None);
        write_report();
    }
    assert!(folder
        .join(format!("experiments/{ID}/results.json"))
        .is_file());
}
