//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **points.csv read back** (src/points_csv.rs; protocol.md, "The CSV files"), as the board's
//! report reads it and the host's analyzer does: the header's columns by name, whatever their
//! order, a missing one named; the `attempt` column optional, every row with a sweep its attempt
//! 1 without it; a row printed by record.rs read back to the values it was printed from; a cell
//! quoted by RFC 4180, an empty cell, a word where a number should be, a row cut short; and a line
//! of nothing but commas, blank.

use experiment::points_csv::{self, Header, Row};
use experiment::{
    Excursions, Flag, Flags, Leg, Means, Point, PointsRow, RowKind, Window, WindowKind,
};

/// **protocol.md's example dwell**, sweep 2's seventh down point of its first retry, as the board
/// prints it.
fn a_dwells_row() -> PointsRow {
    PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep: 2,
                attempt: 2,
                leg: Leg::Down,
                index: 7,
                target_rpm: 8500.0,
            }),
            start_us: 296_050_000,
            end_us: 306_050_000,
            recording: Some(19),
        },
        flags: Flags::of(&[Flag::Unsettled, Flag::InRange]),
        means: Means {
            samples: 99,
            thrust_g: Some(23.904_17),
            cell_mean: Some(1_234_567.8),
            rpm: Some(8502.4),
            supply_v: Some(8.986_25),
            current_a: Some(0.336_1),
            power_w: Some(3.019_29),
            power_less_idle_w: Some(2.551_08),
            sound_top_dba: Some(68.5),
            sound_plane_dba: None,
            sound_bottom_dba: Some(66.9),
            ..Means::default()
        },
        watch: Excursions::default(),
    }
}

/// The header record.rs prints, read.
fn the_boards_header() -> Header {
    match Header::read(&PointsRow::csv_header()) {
        Ok(header) => header,
        Err(why) => panic!("{why}"),
    }
}

/// A row read with a header, or the test stops with why not.
fn read(header: &Header, line: &str) -> Row {
    match header.row(line) {
        Ok(row) => row,
        Err(why) => panic!("{why}: {line}"),
    }
}

/// **A row the board printed reads back to its values**: each key, the target as a number and as
/// printed, the window, the flags as a set and as printed, and each mean as points.csv printed it
/// -- the cell's mean count to 0.1, the levels to 0.001, the rest to six significant digits.
#[test]
fn a_row_the_board_printed_reads_back() {
    let row = read(&the_boards_header(), &a_dwells_row().csv_row());
    assert_eq!(row.kind, Some(RowKind::Dwell));
    assert_eq!(row.sweep, Some(2));
    assert_eq!(row.attempt, Some(2));
    assert_eq!(row.leg, Some(Leg::Down));
    assert_eq!(row.index, Some(7));
    assert_eq!(row.target_rpm, Some(8500.0));
    assert_eq!(row.target_text, "8500");
    assert_eq!(
        (row.start_us, row.end_us),
        (Some(296_050_000), Some(306_050_000))
    );
    assert_eq!(row.window(), Some((296_050_000, 306_050_000)));
    assert_eq!(row.middle_us(), Some(301_050_000.0));
    assert_eq!(row.flags, Flags::of(&[Flag::Unsettled, Flag::InRange]));
    assert_eq!(row.flags_text, "unsettled;in_range");
    assert_eq!(row.thrust_g, Some(23.9042));
    assert_eq!(row.cell_mean, Some(1_234_567.8));
    assert_eq!(row.rpm, Some(8502.40));
    assert_eq!(row.supply_v, Some(8.98625));
    assert_eq!(row.current_a, Some(0.336100));
    assert_eq!(row.power_w, Some(3.01929));
    assert_eq!(row.power_less_idle_w, Some(2.55108));
    assert_eq!(row.sound_dba, [Some(68.5), None, Some(66.9)]);
}

/// **A zero's row and a silence's**: no leg, index or target; a silence no sweep and so no attempt.
#[test]
fn a_zeros_row_and_a_silences() {
    let header = the_boards_header();
    let mut zero = a_dwells_row();
    zero.window.kind = WindowKind::ZeroAfter {
        sweep: 3,
        attempt: 1,
    };
    let row = read(&header, &zero.csv_row());
    assert_eq!(row.kind, Some(RowKind::ZeroAfter));
    assert_eq!((row.sweep, row.attempt), (Some(3), Some(1)));
    assert_eq!((row.leg, row.index, row.target_rpm), (None, None, None));
    assert_eq!(row.target_text, "");
    let mut silence = a_dwells_row();
    silence.window.kind = WindowKind::SilenceAfter;
    let row = read(&header, &silence.csv_row());
    assert_eq!(row.kind, Some(RowKind::SilenceAfter));
    assert_eq!((row.sweep, row.attempt), (None, None));
}

/// **The header's names**: the columns found by name in any order, others passed over, the
/// required ones protocol.md's and record.rs's.
#[test]
fn the_header_is_read_by_name() {
    assert_eq!(
        points_csv::REQUIRED,
        [
            "sweep",
            "leg",
            "index",
            "kind",
            "target_rpm",
            "start_us",
            "end_us",
            "flags",
            "thrust_g",
            "cell_mean",
            "rpm",
            "supply_v",
            "current_a",
            "power_w",
            "power_less_idle_w",
            "sound_top_dba",
            "sound_plane_dba",
            "sound_bottom_dba",
        ]
    );
    // Every required column is one record.rs prints.
    for name in points_csv::REQUIRED {
        assert!(PointsRow::COLUMNS.contains(&name), "{name}");
    }
    // The columns turned round, one the report does not read among them, and spaces around a name.
    let mut names: Vec<&str> = points_csv::REQUIRED.to_vec();
    names.reverse();
    names.insert(3, "wake_pa");
    let header = match Header::read(&format!(" {} ", names.join(" , "))) {
        Ok(header) => header,
        Err(why) => panic!("{why}"),
    };
    let mut cells: Vec<String> = Vec::new();
    for name in &names {
        let cell = match *name {
            "kind" => "dwell",
            "sweep" => "4",
            "leg" => "up",
            "index" => "2",
            "target_rpm" => "4000",
            "rpm" => "4001.5",
            "wake_pa" => "99",
            _ => "",
        };
        cells.push(cell.to_string());
    }
    let row = read(&header, &cells.join(","));
    assert_eq!(row.kind, Some(RowKind::Dwell));
    assert_eq!((row.sweep, row.attempt), (Some(4), Some(1)));
    assert_eq!((row.leg, row.index), (Some(Leg::Up), Some(2)));
    assert_eq!(row.target_rpm, Some(4000.0));
    assert_eq!(row.rpm, Some(4001.5));
    assert_eq!(row.thrust_g, None);
}

/// **A name given twice is read where it was given last**, as the analyzer's dict of a row keeps
/// the cell it was given last; and **a header padded with empty columns** to the longest line the
/// report reads, as a hand-edited file may be, is the board's header still: each field's column,
/// whatever the header's width.
#[test]
fn a_name_given_twice_and_a_padded_header() {
    let header = match Header::read(&format!("{},rpm", PointsRow::csv_header())) {
        Ok(header) => header,
        Err(why) => panic!("{why}"),
    };
    let row = read(&header, &format!("{},4321", a_dwells_row().csv_row()));
    assert_eq!(row.rpm, Some(4321.0));
    assert_eq!(row.target_rpm, Some(8500.0));
    let printed = PointsRow::csv_header();
    let padded = format!("{printed}{}", ",".repeat(4096 - printed.len()));
    assert_eq!(padded.len(), 4096);
    let header = match Header::read(&padded) {
        Ok(header) => header,
        Err(why) => panic!("{why}"),
    };
    assert_eq!(header, the_boards_header());
    let row = read(&header, &a_dwells_row().csv_row());
    assert_eq!(row.rpm, Some(8502.4));
}

/// **A missing column is named**, each one when there are several, in the table's order.
#[test]
fn a_missing_column_is_named() {
    let without = |missing: &[&str]| -> String {
        let mut kept = Vec::new();
        for name in PointsRow::COLUMNS {
            if !missing.contains(&name) {
                kept.push(name);
            }
        }
        kept.join(",")
    };
    assert_eq!(
        Header::read(&without(&["cell_mean"])),
        Err("points.csv lacks the column cell_mean".to_string())
    );
    assert_eq!(
        Header::read(&without(&["sound_bottom_dba", "kind", "flags"])),
        Err("points.csv lacks the columns kind, flags, sound_bottom_dba".to_string())
    );
    // A column named only in another case is not the column.
    let renamed = PointsRow::csv_header().replace("power_w", "Power_W");
    assert_eq!(
        Header::read(&renamed),
        Err("points.csv lacks the column power_w".to_string())
    );
    // An empty line names them all.
    match Header::read("") {
        Err(why) => assert!(
            why.starts_with("points.csv lacks the columns sweep, leg, index"),
            "{why}"
        ),
        Ok(_) => panic!("an empty header read"),
    }
    // `attempt` is the crate's own, never required.
    assert!(Header::read(&without(&["attempt"])).is_ok());
}

/// **A row the board printed, without its second cell**, the attempt: as a file written before
/// the column was.
fn without_attempt(printed: &str) -> String {
    let mut cells: Vec<&str> = Vec::new();
    for (place, cell) in printed.split(',').enumerate() {
        if place != 1 {
            cells.push(cell);
        }
    }
    cells.join(",")
}

/// **Without the `attempt` column** every row with a sweep is its attempt 1, as is a row whose
/// `attempt` cell is empty; a silence has none either way.
#[test]
fn without_the_attempt_column_a_sweep_is_its_attempt_one() {
    let header = match Header::read(&without_attempt(&PointsRow::csv_header())) {
        Ok(header) => header,
        Err(why) => panic!("{why}"),
    };
    let row = read(&header, &without_attempt(&a_dwells_row().csv_row()));
    assert_eq!((row.sweep, row.attempt), (Some(2), Some(1)));
    assert_eq!(row.target_rpm, Some(8500.0));
    let mut silence = a_dwells_row();
    silence.window.kind = WindowKind::Silence;
    let row = read(&header, &without_attempt(&silence.csv_row()));
    assert_eq!(row.kind, Some(RowKind::Silence));
    assert_eq!((row.sweep, row.attempt), (None, None));
    // With the column, an empty cell is attempt 1 too.
    let printed = a_dwells_row().csv_row().replacen("2,2,", "2,,", 1);
    let row = read(&the_boards_header(), &printed);
    assert_eq!((row.sweep, row.attempt), (Some(2), Some(1)));
}

/// **A quoted cell** (RFC 4180, as files.rs's `csv_field` quotes one): its commas and doubled
/// quotes kept as text; a flag word quoted the same; text after the closing quote kept, as
/// Python's reader keeps it; and a quoted cell running past the line's end refused.
#[test]
fn a_quoted_cell_is_unquoted() {
    let header = the_boards_header();
    let printed = a_dwells_row().csv_row();
    // The flags quoted, as a cell holding a comma would be.
    let quoted = printed.replace("unsettled;in_range", "\"unsettled;in_range\"");
    let row = read(&header, &quoted);
    assert_eq!(row.flags_text, "unsettled;in_range");
    assert_eq!(row.flags, Flags::of(&[Flag::Unsettled, Flag::InRange]));
    // A comma and a doubled quote inside: the cells after it still in their places.
    let odd = printed.replace("unsettled;in_range", "\"a,b\"\"c\"");
    let row = read(&header, &odd);
    assert_eq!(row.flags_text, "a,b\"c");
    assert_eq!(row.flags, Flags::none());
    assert_eq!(row.thrust_g, Some(23.9042));
    // A number quoted reads as the number.
    let row = read(
        &header,
        &printed
            .replace(",8500,", ",\"8500\",")
            .replace(",8502.40,", ",\"8502.40\"x,"),
    );
    assert_eq!(row.target_rpm, Some(8500.0));
    assert_eq!(row.rpm, None);
    // A quote that never closes is no row: the line cut inside it.
    let flags_at = printed.find("unsettled").expect("the flags");
    let cut = format!("{}\"unsettled", &printed[..flags_at]);
    assert!(header.row(&cut).is_err());
}

/// **An empty cell is no value, and so is a word where a number should be**, `-`, an infinity, a
/// NaN, or a whole number with a fraction where a whole one is wanted; a number with spaces round
/// it reads, and a whole number written `2.0` is 2, as the analyzer reads them.
#[test]
fn an_empty_cell_or_a_word_is_no_value() {
    let header = the_boards_header();
    let printed = a_dwells_row().csv_row();
    let row = read(&header, &printed.replace(",23.9042,", ",,"));
    assert_eq!(row.thrust_g, None);
    for word in ["fast", "-", "inf", "NaN", "1e999"] {
        let row = read(&header, &printed.replace(",23.9042,", &format!(",{word},")));
        assert_eq!(row.thrust_g, None, "{word}");
    }
    let row = read(&header, &printed.replace(",23.9042,", ", 23.5 ,"));
    assert_eq!(row.thrust_g, Some(23.5));
    let row = read(
        &header,
        &printed.replacen("2,2,down,7,", "2.0,2,down,7.5,", 1),
    );
    assert_eq!(row.sweep, Some(2));
    assert_eq!(row.index, None);
    let row = read(
        &header,
        &printed
            .replace(",dwell,", ",sideways,")
            .replace(",down,", ",left,"),
    );
    assert_eq!(row.kind, None);
    assert_eq!(row.leg, None);
    // A row cut short has its missing cells empty: the levels at the end, here.
    let short = &printed[..printed.find(",68.500").expect("the top level")];
    let row = read(&header, short);
    assert_eq!(row.power_less_idle_w, Some(2.55108));
    assert_eq!(row.sound_dba, [None, None, None]);
}

/// **A blank line** is one whose every cell is empty or white space.
#[test]
fn a_blank_line_holds_nothing_but_commas_and_spaces() {
    assert!(points_csv::is_blank(""));
    assert!(points_csv::is_blank(",,,"));
    assert!(points_csv::is_blank(" , \t,"));
    assert!(points_csv::is_blank("\"\",\" \""));
    assert!(!points_csv::is_blank(",,1,"));
    assert!(!points_csv::is_blank("\"unclosed"));
}

/// **points_csv.rs's interface, held still** (tests/types.rs says how).
#[test]
fn points_csv_keeps_its_signatures() {
    let _: [&str; 18] = points_csv::REQUIRED;
    let _: fn(&str) -> Result<Header, String> = Header::read;
    let _: fn(&Header, &str) -> Result<Row, String> = Header::row;
    let _: fn(&Row) -> Option<(i64, i64)> = Row::window;
    let _: fn(&Row) -> Option<f64> = Row::middle_us;
    let _: fn(&str) -> bool = points_csv::is_blank;
    let _ = Row {
        kind: Some(RowKind::Dwell),
        sweep: Some(1u32),
        attempt: Some(1u32),
        leg: Some(Leg::Up),
        index: Some(1u32),
        target_rpm: Some(3000f64),
        target_text: "3000".to_string(),
        start_us: Some(0i64),
        end_us: Some(5_000_000i64),
        flags: Flags::none(),
        flags_text: String::new(),
        thrust_g: None::<f64>,
        cell_mean: None::<f64>,
        rpm: None::<f64>,
        supply_v: None::<f64>,
        current_a: None::<f64>,
        power_w: None::<f64>,
        power_less_idle_w: None::<f64>,
        sound_dba: [None::<f64>; 3],
    };
}
