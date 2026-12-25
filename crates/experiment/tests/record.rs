//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The lines and the rows, printed** (src/record.rs; protocol.md, "Telemetry and status lines",
//! "The CSV files", "Other lines"): protocol.md's telemetry line word for word, the line and its
//! telemetry.csv row carrying the same values, the header the line's keys, `-` an empty cell;
//! points.csv's header in protocol.md's column order and its rows; index.csv; the `dwell` line;
//! which line becomes which events.csv row; the status line's experiment fields; the board's
//! health, the status line's last fields and its health.csv row, one record printed twice.
//!
//! **Means printed by window.rs's rule**: a mean prints to six significant digits by
//! `window::six_significant_digits`, so the tests of a row or a line holding such a mean call it
//! for their expected text, and the two modules cannot disagree; the cell's mean count, to 0.1
//! count, is written out. Every other test here stands alone.

use experiment::window::six_significant_digits;
use experiment::{
    DwellLine, EventsRow, EventsRowKind, Excursions, ExperimentState, Flag, Flags, HealthRow,
    IndexRow, Leg, Means, MotorState, Phase, Point, PointsRow, Position, RunStatus, Source,
    Telemetry, Window, WindowKind,
};

/// **One CSV row read back as a tool reads it** (RFC 4180): cells between commas, a quoted
/// cell's doubled quotes made one.
fn csv_cells(row: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    // `peekable` lets the loop look at the next character without taking it, to tell a doubled
    // quote from the one that ends a cell.
    let mut characters = row.chars().peekable();
    while let Some(character) = characters.next() {
        match (quoted, character) {
            (false, ',') => cells.push(std::mem::take(&mut cell)),
            (false, '"') => quoted = true,
            (true, '"') => match characters.peek() {
                Some('"') => {
                    cell.push('"');
                    characters.next();
                }
                _ => quoted = false,
            },
            (_, other) => cell.push(other),
        }
    }
    cells.push(cell);
    cells
}

/// **A line's fields**, `(key, value)` in order, after its name: the lines here have no free
/// text, so every field is one word.
fn line_fields(line: &str) -> (String, Vec<(String, String)>) {
    let mut words = line.split(' ');
    let name = match words.next() {
        Some(name) => name.to_string(),
        None => String::new(),
    };
    let mut fields = Vec::new();
    for word in words {
        match word.split_once('=') {
            Some((key, value)) => fields.push((key.to_string(), value.to_string())),
            None => panic!("{word:?} is not key=value in {line:?}"),
        }
    }
    (name, fields)
}

/// **protocol.md's telemetry line, as a record**: "At 9 V, at 8,000 RPM in the 100 mm example".
fn protocols_record() -> Telemetry {
    Telemetry {
        sequence: 5925,
        time_us: 296_512_340,
        state: MotorState::Run,
        target_rpm: Some(8000.0),
        set_point_rpm: Some(8000.0),
        throttle: 671,
        good_replies: 50,
        bad_replies: 0,
        electrical_rpm: Some(56_014),
        cell_time_us: Some(296_471_902),
        cell_raw: Some(104_125),
        ina226_time_us: Some(296_498_117),
        ina226_bus_raw: Some(7189),
        ina226_shunt_raw: Some(1344),
        esc_time_us: Some(296_463_519),
        esc_temperature_c: Some(27),
        esc_voltage_mv: Some(8960),
        esc_current_ma: Some(330),
        wake_pa: Some(21.55),
        vibration_mg: Some(9.6),
        recording: Some(7),
        flags: Flags::of(&[Flag::WatchArmed]),
    }
}

// --- the telemetry line and telemetry.csv -------------------------------------------------------

/// **protocol.md's line, word for word**: its five lines there are one line on the wire.
#[test]
fn the_telemetry_line_is_protocols_word_for_word() {
    let protocols = [
        "telemetry sequence=5925 time_us=296512340 state=run target_rpm=8000 set_point_rpm=8000 throttle=671",
        "  good_replies=50 bad_replies=0 electrical_rpm=56014 cell_time_us=296471902 cell_raw=104125",
        "  ina226_time_us=296498117 ina226_bus_raw=7189 ina226_shunt_raw=1344 esc_time_us=296463519",
        "  esc_temperature_c=27 esc_voltage_mv=8960 esc_current_ma=330 wake_pa=21.550",
        "  vibration_mg=9.6 recording=7 flags=watch_armed",
    ];
    let mut joined = Vec::new();
    for part in protocols {
        joined.push(part.trim());
    }
    assert_eq!(protocols_record().line(), joined.join(" "));
}

#[test]
fn the_telemetry_header_is_the_lines_keys() {
    let (name, fields) = line_fields(&protocols_record().line());
    assert_eq!(name, "telemetry");
    let mut keys = Vec::new();
    for (key, _) in &fields {
        keys.push(key.as_str());
    }
    assert_eq!(keys, Telemetry::KEYS.to_vec());
    assert_eq!(Telemetry::csv_header(), Telemetry::KEYS.join(","));
    assert_eq!(
        csv_cells(&Telemetry::csv_header()),
        Telemetry::KEYS.to_vec()
    );
}

/// **The line and its row carry the same values**, `-` an empty cell: for protocol.md's record,
/// for one with nothing in it, and for one whose two flags make the cell hold a comma, which
/// RFC 4180's quotes keep one cell.
#[test]
fn the_telemetry_line_and_its_row_carry_the_same_values() {
    let coasting = Telemetry {
        state: MotorState::Stopped,
        target_rpm: None,
        set_point_rpm: None,
        electrical_rpm: Some(21_000),
        cell_time_us: None,
        cell_raw: None,
        ina226_shunt_raw: Some(-12),
        flags: Flags::of(&[Flag::WatchArmed, Flag::NearSpeedCap, Flag::DryRun]),
        ..protocols_record()
    };
    for record in [protocols_record(), Telemetry::default(), coasting] {
        let line = record.line();
        let (_, fields) = line_fields(&line);
        let cells = csv_cells(&record.csv_row());
        assert_eq!(cells.len(), Telemetry::KEYS.len(), "{line}");
        for ((key, value), cell) in fields.iter().zip(&cells) {
            match value.as_str() {
                "-" => assert_eq!(cell, "", "{key}"),
                _ => assert_eq!(cell, value, "{key}"),
            }
        }
    }
}

#[test]
fn the_telemetry_row_of_protocols_record() {
    assert_eq!(
        protocols_record().csv_row(),
        "5925,296512340,run,8000,8000,671,50,0,56014,296471902,104125,296498117,7189,1344,\
         296463519,27,8960,330,21.550,9.6,7,watch_armed"
    );
    let flagged = Telemetry {
        flags: Flags::of(&[Flag::WatchArmed, Flag::NearSpeedCap]),
        ..protocols_record()
    };
    assert!(flagged
        .csv_row()
        .ends_with(",7,\"watch_armed,near_speed_cap\""));
}

/// **Nothing in the record**: `idle`, the counts at 0, every value `-`, as the firmware's line
/// prints them before a sample arrives; the row's cells empty.
#[test]
fn an_empty_record_prints_dashes_and_empty_cells() {
    let record = Telemetry::default();
    assert_eq!(
        record.line(),
        "telemetry sequence=0 time_us=0 state=idle target_rpm=- set_point_rpm=- throttle=0 \
         good_replies=0 bad_replies=0 electrical_rpm=- cell_time_us=- cell_raw=- \
         ina226_time_us=- ina226_bus_raw=- ina226_shunt_raw=- esc_time_us=- \
         esc_temperature_c=- esc_voltage_mv=- esc_current_ma=- wake_pa=- vibration_mg=- \
         recording=- flags=-"
    );
    // Every cell empty but the counts, 0, and the state, `idle`: `vec![""; n]` is n empty cells.
    let mut cells = vec![""; Telemetry::KEYS.len()];
    for (index, value) in [
        (0, "0"),
        (1, "0"),
        (2, "idle"),
        (5, "0"),
        (6, "0"),
        (7, "0"),
    ] {
        cells[index] = value;
    }
    assert_eq!(record.csv_row(), cells.join(","));
}

/// **The targets whole**, rounded half away from zero as the firmware rounds them; signed counts
/// with their sign; a value that is not a number printed as none.
#[test]
fn targets_print_whole_and_a_value_that_is_not_a_number_as_none() {
    let record = Telemetry {
        target_rpm: Some(7999.5),
        set_point_rpm: Some(-0.4),
        cell_raw: Some(-8_388_608),
        ina226_shunt_raw: Some(-1344),
        wake_pa: Some(f32::NAN),
        vibration_mg: Some(f32::INFINITY),
        ..Telemetry::default()
    };
    let line = record.line();
    for field in [
        "target_rpm=8000",
        "set_point_rpm=0",
        "cell_raw=-8388608",
        "ina226_shunt_raw=-1344",
        "wake_pa=-",
        "vibration_mg=-",
    ] {
        assert!(line.contains(&format!(" {field} ")), "{field} in {line}");
    }
}

/// **A header's line, as the board writes it at Start**: the header and its line end, in one block
/// of exactly that length, never the double a growing `format!` leaves -- the firmware's internal
/// RAM at Start is counted on it (crates/firmware_host's start_memory.rs). Every file's header.
#[test]
fn a_header_line_is_its_header_and_line_end_in_one_exact_block() {
    for header in [
        Telemetry::csv_header(),
        PointsRow::csv_header(),
        IndexRow::csv_header(),
        EventsRow::csv_header(),
        HealthRow::csv_header(),
    ] {
        let line = experiment::record::header_line(&header);
        assert_eq!(line, format!("{header}\n"));
        assert_eq!(line.capacity(), header.len() + 1, "{header}");
    }
}

// --- points.csv ---------------------------------------------------------------------------------

/// **points.csv's header in protocol.md's column order** ("The CSV files"), its table's rows one
/// after another, with the `attempt` proposed beside them after `sweep`, the room sensors' own
/// readings after the watch's, each made the room's after those, and the vibration rule's last,
/// each appended so that no column before them moved.
#[test]
fn the_points_header_is_in_protocols_column_order() {
    let protocols_rows: [&[&str]; 13] = [
        &["sweep", "leg", "index", "kind"],
        &["target_rpm", "start_us", "end_us", "samples"],
        &["flags"],
        &[
            "thrust_g",
            "cell_mean",
            "cell_deviation",
            "rpm",
            "supply_v",
            "current_a",
            "power_w",
            "power_less_idle_w",
        ],
        &["sound_top_dba", "sound_plane_dba", "sound_bottom_dba"],
        &["wake_pa", "wake_deviation_pa"],
        &[
            "vibration_x_mg",
            "vibration_y_mg",
            "vibration_z_mg",
            "vibration_rate_hz",
            "vibration_lost",
        ],
        &[
            "room_pressure_pa",
            "room_temperature_c",
            "room_humidity_percent",
        ],
        &["esc_temperature_c"],
        &["watch_thrust", "watch_power", "watch_sound", "watch_speed"],
        &[
            "sht45_temperature_c",
            "sht45_humidity_percent",
            "bmp280_temperature_c",
            "aht20_temperature_c",
            "aht20_humidity_percent",
        ],
        &[
            "sht45_room_temperature_c",
            "sht45_room_humidity_percent",
            "bmp280_room_temperature_c",
            "aht20_room_temperature_c",
            "aht20_room_humidity_percent",
        ],
        // The vibration rule's, appended last as it came last.
        &["watch_vibration"],
    ];
    let mut expected = Vec::new();
    for row in protocols_rows {
        for &column in row {
            expected.push(column);
            if column == "sweep" {
                expected.push("attempt");
            }
        }
    }
    assert_eq!(PointsRow::COLUMNS.to_vec(), expected);
    assert_eq!(PointsRow::csv_header(), expected.join(","));
}

/// A row's cell under a column, by the column's name.
fn cell(row: &str, column: &str) -> String {
    let cells = csv_cells(row);
    assert_eq!(cells.len(), PointsRow::COLUMNS.len(), "{row}");
    for (index, name) in PointsRow::COLUMNS.iter().enumerate() {
        if *name == column {
            return cells[index].clone();
        }
    }
    panic!("no column {column}");
}

/// **The silence's row**: no sweep, attempt, leg, place or target; the levels, the wake and the
/// room to their decimals; the dry run's flag.
#[test]
fn the_silences_row() {
    let row = PointsRow {
        window: Window {
            kind: WindowKind::Silence,
            start_us: 1_050_000,
            end_us: 11_050_000,
            recording: Some(1),
        },
        flags: Flags::of(&[Flag::DryRun]),
        means: Means {
            samples: 98,
            sound_top_dba: Some(41.25),
            sound_bottom_dba: Some(39.9),
            wake_pa: Some(-0.4321),
            wake_deviation_pa: Some(0.0123),
            room_pressure_pa: Some(101_325.04),
            room_temperature_c: Some(21.456),
            room_humidity_percent: Some(45.0),
            sht45_temperature_c: Some(24.456),
            sht45_humidity_percent: Some(37.004),
            bmp280_temperature_c: Some(24.9951),
            sht45_room_temperature_c: Some(21.456),
            sht45_room_humidity_percent: Some(45.0),
            bmp280_room_temperature_c: Some(21.9951),
            ..Means::default()
        },
        watch: Excursions::default(),
    };
    let printed = row.csv_row();
    let expected = [
        ("sweep", ""),
        ("attempt", ""),
        ("leg", ""),
        ("index", ""),
        ("kind", "silence"),
        ("target_rpm", ""),
        ("start_us", "1050000"),
        ("end_us", "11050000"),
        ("samples", "98"),
        ("flags", "dry_run"),
        ("thrust_g", ""),
        ("rpm", ""),
        ("sound_top_dba", "41.250"),
        ("sound_plane_dba", ""),
        ("sound_bottom_dba", "39.900"),
        ("wake_pa", "-0.432"),
        ("wake_deviation_pa", "0.012"),
        ("vibration_x_mg", ""),
        ("vibration_lost", ""),
        ("room_pressure_pa", "101325.0"),
        ("room_temperature_c", "21.46"),
        ("room_humidity_percent", "45.00"),
        ("esc_temperature_c", ""),
        ("watch_thrust", ""),
        ("watch_speed", ""),
        // Each part's own to 0.01, the AHT20's empty with no measurement in the window.
        ("sht45_temperature_c", "24.46"),
        ("sht45_humidity_percent", "37.00"),
        ("bmp280_temperature_c", "25.00"),
        ("aht20_temperature_c", ""),
        ("aht20_humidity_percent", ""),
        // Each made the room's to 0.01, the AHT20's empty as its own are.
        ("sht45_room_temperature_c", "21.46"),
        ("sht45_room_humidity_percent", "45.00"),
        ("bmp280_room_temperature_c", "22.00"),
        ("aht20_room_temperature_c", ""),
        ("aht20_room_humidity_percent", ""),
        ("watch_vibration", ""),
    ];
    for (column, value) in expected {
        assert_eq!(cell(&printed, column), value, "{column} in {printed}");
    }
}

/// **The silence after's row**: no sweep, attempt, leg, place or target, as the silence's; its
/// kind `silence_after`; `room_changed` when the two silences were more than 3 dB apart, printed in
/// its place among the flags.
#[test]
fn the_silence_afters_row() {
    let row = PointsRow {
        window: Window {
            kind: WindowKind::SilenceAfter,
            start_us: 420_050_000,
            end_us: 430_050_000,
            recording: Some(25),
        },
        flags: Flags::of(&[Flag::DryRun, Flag::RoomChanged, Flag::Aborted]),
        means: Means {
            samples: 99,
            thrust_g: Some(0.012),
            sound_top_dba: Some(42.5),
            sound_bottom_dba: Some(69.0),
            wake_pa: Some(0.375),
            ..Means::default()
        },
        watch: Excursions::default(),
    };
    let printed = row.csv_row();
    for (column, value) in [
        ("sweep", ""),
        ("attempt", ""),
        ("leg", ""),
        ("index", ""),
        ("kind", "silence_after"),
        ("target_rpm", ""),
        ("start_us", "420050000"),
        ("end_us", "430050000"),
        ("samples", "99"),
        ("flags", "aborted;room_changed;dry_run"),
        ("rpm", ""),
        ("sound_top_dba", "42.500"),
        ("sound_plane_dba", ""),
        ("sound_bottom_dba", "69.000"),
        ("wake_pa", "0.375"),
        ("esc_temperature_c", ""),
    ] {
        assert_eq!(cell(&printed, column), value, "{column} in {printed}");
    }
    assert_eq!(
        cell(&printed, "thrust_g"),
        six_significant_digits(0.012),
        "{printed}"
    );

    // Its files' index.csv rows, as the silence's: no sweep, attempt, leg, point or target.
    let index = IndexRow {
        file: "audio/silence_after_bottom.wav".to_string(),
        source: Source::Microphone(Position::Bottom),
        window: row.window,
        rpm: None,
    };
    assert_eq!(
        index.csv_row(),
        "audio/silence_after_bottom.wav,,,,,bottom,,,420050000,430050000"
    );
}

/// **A zero's row**: its sweep and attempt, no leg, place or target.
#[test]
fn a_zeros_row() {
    let row = PointsRow {
        window: Window {
            kind: WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 2,
            },
            start_us: 20_050_000,
            end_us: 25_050_000,
            recording: None,
        },
        flags: Flags::none(),
        means: Means {
            samples: 49,
            esc_temperature_c: Some(24.26),
            ..Means::default()
        },
        watch: Excursions::default(),
    };
    let printed = row.csv_row();
    for (column, value) in [
        ("sweep", "1"),
        ("attempt", "2"),
        ("leg", ""),
        ("index", ""),
        ("kind", "zero_before"),
        ("target_rpm", ""),
        ("samples", "49"),
        ("flags", ""),
        ("esc_temperature_c", "24.3"),
    ] {
        assert_eq!(cell(&printed, column), value, "{column} in {printed}");
    }
}

/// protocol.md's example dwell, sweep 2's seventh down point, every column filled.
fn a_dwells_row() -> PointsRow {
    PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep: 2,
                attempt: 1,
                leg: Leg::Down,
                index: 7,
                target_rpm: 8500.0,
            }),
            start_us: 296_050_000,
            end_us: 306_050_000,
            recording: Some(19),
        },
        flags: Flags::of(&[Flag::Unsettled, Flag::DryRun]),
        means: Means {
            samples: 99,
            thrust_g: Some(23.904_17),
            cell_mean: Some(1_234_567.8),
            cell_deviation: Some(41.373_2),
            rpm: Some(8502.4),
            supply_v: Some(8.986_25),
            current_a: Some(0.336_1),
            power_w: Some(3.019_29),
            power_less_idle_w: Some(2.551_08),
            sound_top_dba: Some(68.5),
            sound_plane_dba: Some(71.2),
            sound_bottom_dba: Some(66.9),
            wake_pa: Some(21.55),
            wake_deviation_pa: Some(1.042),
            vibration_x_mg: Some(9.612),
            vibration_y_mg: Some(7.25),
            vibration_z_mg: Some(12.0),
            vibration_rate_hz: Some(1880.123),
            vibration_lost: Some(0),
            room_pressure_pa: Some(101_325.0),
            room_temperature_c: Some(21.5),
            room_humidity_percent: Some(45.25),
            esc_temperature_c: Some(27.0),
            sht45_temperature_c: Some(24.5),
            sht45_humidity_percent: Some(37.701),
            bmp280_temperature_c: Some(24.6251),
            aht20_temperature_c: Some(24.1849),
            aht20_humidity_percent: Some(39.0),
            sht45_room_temperature_c: Some(21.5),
            sht45_room_humidity_percent: Some(45.25),
            bmp280_room_temperature_c: Some(21.6251),
            aht20_room_temperature_c: Some(24.1849),
            aht20_room_humidity_percent: Some(39.004),
        },
        watch: Excursions {
            thrust: Some(-0.32),
            power: Some(0.18),
            sound: Some(0.05),
            speed: Some(-0.5),
            vibration: Some(0.25),
        },
    }
}

/// **A dwell's row, every column**: the means to six significant digits by window.rs's rule
/// (this test waits on window.rs), the rest exact -- the cell's mean count to 0.1 count, every
/// digit of a count past a million kept, where six significant digits would print `1234570`.
#[test]
fn a_dwells_row_every_column() {
    let printed = a_dwells_row().csv_row();
    let six = [
        ("thrust_g", 23.904_17),
        ("cell_deviation", 41.373_2),
        ("rpm", 8502.4),
        ("supply_v", 8.986_25),
        ("current_a", 0.336_1),
        ("power_w", 3.019_29),
        ("power_less_idle_w", 2.551_08),
    ];
    for (column, value) in six {
        assert_eq!(
            cell(&printed, column),
            six_significant_digits(value),
            "{column}"
        );
    }
    for (column, value) in [
        ("sweep", "2"),
        ("attempt", "1"),
        ("leg", "down"),
        ("index", "7"),
        ("kind", "dwell"),
        ("target_rpm", "8500"),
        ("start_us", "296050000"),
        ("end_us", "306050000"),
        ("samples", "99"),
        ("flags", "unsettled;dry_run"),
        ("cell_mean", "1234567.8"),
        ("sound_top_dba", "68.500"),
        ("sound_plane_dba", "71.200"),
        ("sound_bottom_dba", "66.900"),
        ("wake_pa", "21.550"),
        ("wake_deviation_pa", "1.042"),
        ("vibration_x_mg", "9.612"),
        ("vibration_y_mg", "7.250"),
        ("vibration_z_mg", "12.000"),
        ("vibration_rate_hz", "1880.123"),
        ("vibration_lost", "0"),
        ("room_pressure_pa", "101325.0"),
        ("room_temperature_c", "21.50"),
        ("room_humidity_percent", "45.25"),
        ("esc_temperature_c", "27.0"),
        ("watch_thrust", "-0.320"),
        ("watch_power", "0.180"),
        ("watch_sound", "0.050"),
        ("watch_speed", "-0.500"),
        ("sht45_temperature_c", "24.50"),
        ("sht45_humidity_percent", "37.70"),
        ("bmp280_temperature_c", "24.63"),
        ("aht20_temperature_c", "24.18"),
        ("aht20_humidity_percent", "39.00"),
        ("sht45_room_temperature_c", "21.50"),
        ("sht45_room_humidity_percent", "45.25"),
        ("bmp280_room_temperature_c", "21.63"),
        ("aht20_room_temperature_c", "24.18"),
        ("aht20_room_humidity_percent", "39.00"),
        ("watch_vibration", "0.250"),
    ] {
        assert_eq!(cell(&printed, column), value, "{column} in {printed}");
    }
}

/// **A retry's row says its attempt**, and a target that is not whole prints as it was set.
#[test]
fn a_retrys_row_names_its_attempt() {
    let row = PointsRow {
        window: Window {
            kind: WindowKind::Dwell(Point {
                sweep: 1,
                attempt: 3,
                leg: Leg::Up,
                index: 1,
                target_rpm: 3000.5,
            }),
            start_us: 0,
            end_us: 10_000_000,
            recording: Some(30),
        },
        flags: Flags::of(&[Flag::Aborted]),
        means: Means::default(),
        watch: Excursions::default(),
    };
    let printed = row.csv_row();
    assert_eq!(cell(&printed, "attempt"), "3");
    assert_eq!(cell(&printed, "target_rpm"), "3000.5");
    assert_eq!(cell(&printed, "flags"), "aborted");
    assert_eq!(cell(&printed, "samples"), "0");
}

// --- index.csv ----------------------------------------------------------------------------------

#[test]
fn the_index_header_and_rows() {
    assert_eq!(
        IndexRow::csv_header(),
        "file,sweep,attempt,leg,point,microphone,target_rpm,rpm,start_us,end_us"
    );
    let dwell = Window {
        kind: WindowKind::Dwell(Point {
            sweep: 2,
            attempt: 1,
            leg: Leg::Down,
            index: 7,
            target_rpm: 13_500.0,
        }),
        start_us: 296_000_000,
        end_us: 306_000_000,
        recording: Some(19),
    };
    let row = IndexRow {
        file: "audio/sweep2_down_07_plane.wav".to_string(),
        source: Source::Microphone(Position::Plane),
        window: dwell,
        rpm: None,
    };
    assert_eq!(
        row.csv_row(),
        "audio/sweep2_down_07_plane.wav,2,1,down,7,plane,13500,,296000000,306000000"
    );
    let silence = IndexRow {
        file: "vibration/silence.wav".to_string(),
        source: Source::Vibration,
        window: Window {
            kind: WindowKind::Silence,
            start_us: 1_050_000,
            end_us: 11_050_000,
            recording: Some(1),
        },
        rpm: None,
    };
    assert_eq!(
        silence.csv_row(),
        "vibration/silence.wav,,,,,vibration,,,1050000,11050000"
    );
}

/// **The speed in index.csv** is points.csv's, to six significant digits (waits on window.rs).
#[test]
fn the_index_rows_speed_is_points_speed() {
    let row = IndexRow {
        file: "audio/sweep2_down_07_top.wav".to_string(),
        source: Source::Microphone(Position::Top),
        window: a_dwells_row().window,
        rpm: Some(8502.4),
    };
    let cells = csv_cells(&row.csv_row());
    assert_eq!(cells[7], six_significant_digits(8502.4));
    assert_eq!(cells[7], cell(&a_dwells_row().csv_row(), "rpm"));
}

// --- the dwell line -----------------------------------------------------------------------------

#[test]
fn a_dwell_line_comes_from_a_dwells_row_only() {
    let row = a_dwells_row();
    let expected = DwellLine {
        point: Point {
            sweep: 2,
            attempt: 1,
            leg: Leg::Down,
            index: 7,
            target_rpm: 8500.0,
        },
        rpm: Some(8502.4),
        thrust_g: Some(23.904_17),
        power_w: Some(3.019_29),
        sound_top_dba: Some(68.5),
        sound_plane_dba: Some(71.2),
        sound_bottom_dba: Some(66.9),
        flags: Flags::of(&[Flag::Unsettled, Flag::DryRun]),
    };
    assert_eq!(DwellLine::from_row(&row), Some(expected));
    let mut silence = row;
    silence.window.kind = WindowKind::Silence;
    assert_eq!(DwellLine::from_row(&silence), None);
    let mut silence_after = row;
    silence_after.window.kind = WindowKind::SilenceAfter;
    assert_eq!(DwellLine::from_row(&silence_after), None);
    let mut zero = row;
    zero.window.kind = WindowKind::ZeroTurn {
        sweep: 2,
        attempt: 1,
    };
    assert_eq!(DwellLine::from_row(&zero), None);
}

/// **protocol.md's `dwell` line** ("Other lines"), in its keys' order: a dry run without the cell,
/// so no thrust, and a dead microphone, so no level there.
#[test]
fn the_dwell_line_without_thrust_or_power() {
    let line = DwellLine {
        point: Point {
            sweep: 2,
            attempt: 1,
            leg: Leg::Down,
            index: 7,
            target_rpm: 8500.0,
        },
        rpm: Some(8502.4),
        thrust_g: None,
        power_w: None,
        sound_top_dba: Some(68.5),
        sound_plane_dba: None,
        sound_bottom_dba: Some(66.9),
        flags: Flags::of(&[Flag::Unsettled, Flag::DryRun]),
    };
    assert_eq!(
        line.line(),
        "dwell sweep=2 leg=down point=7 rpm=8502 thrust_g=- power_w=- sound_top_dba=68.500 \
         sound_plane_dba=- sound_bottom_dba=66.900 flags=unsettled,dry_run"
    );
    let quiet = DwellLine {
        flags: Flags::none(),
        ..line
    };
    assert!(quiet.line().ends_with(" flags=-"));
}

/// **The `dwell` line prints what the row holds** (waits on window.rs): thrust and power as
/// points.csv has them.
#[test]
fn the_dwell_line_prints_its_rows_values() {
    let row = a_dwells_row();
    let line = match DwellLine::from_row(&row) {
        Some(line) => line.line(),
        None => panic!("a dwell's row makes a dwell line"),
    };
    let printed = row.csv_row();
    assert_eq!(
        line,
        format!(
            "dwell sweep=2 leg=down point=7 rpm=8502 thrust_g={} power_w={} \
             sound_top_dba=68.500 sound_plane_dba=71.200 sound_bottom_dba=66.900 \
             flags=unsettled,dry_run",
            cell(&printed, "thrust_g"),
            cell(&printed, "power_w")
        )
    );
}

// --- events.csv ---------------------------------------------------------------------------------

#[test]
fn the_events_header_and_a_quoted_text() {
    assert_eq!(EventsRow::csv_header(), "time_us,client,kind,text");
    let row = EventsRow {
        time_us: 300_000_000,
        client: Some("browser1".to_string()),
        kind: EventsRowKind::Note,
        text: "experiment note text=the cage rattled, \"loud\"".to_string(),
    };
    assert_eq!(
        row.csv_row(),
        "300000000,browser1,note,\"experiment note text=the cage rattled, \"\"loud\"\"\""
    );
    assert_eq!(
        csv_cells(&row.csv_row())[3],
        "experiment note text=the cage rattled, \"loud\""
    );
    let board = EventsRow {
        client: None,
        kind: EventsRowKind::Stop,
        text: "stop time_us=5 reason=client value=usb".to_string(),
        ..row
    };
    assert_eq!(
        board.csv_row(),
        "300000000,,stop,stop time_us=5 reason=client value=usb"
    );
}

/// **A client's command** (protocol.md, "The CSV files"): a `command` row with its client, a `note`
/// for `experiment note`, none for `heartbeat` or an empty line, a passphrase hidden.
#[test]
fn a_command_becomes_its_row() {
    let command = EventsRow::from_command(10, "usb", "experiment set name=p08a dwell_s=10");
    assert_eq!(
        command,
        Some(EventsRow {
            time_us: 10,
            client: Some("usb".to_string()),
            kind: EventsRowKind::Command,
            text: "experiment set name=p08a dwell_s=10".to_string(),
        })
    );
    let note = EventsRow::from_command(11, "browser2", "experiment note text=a rattle at 9,000");
    assert_eq!(
        note,
        Some(EventsRow {
            time_us: 11,
            client: Some("browser2".to_string()),
            kind: EventsRowKind::Note,
            text: "experiment note text=a rattle at 9,000".to_string(),
        })
    );
    assert_eq!(EventsRow::from_command(12, "usb", "heartbeat"), None);
    assert_eq!(EventsRow::from_command(13, "usb", "   "), None);
    match EventsRow::from_command(14, "usb", "wifi set passphrase=a-long-secret channel=11") {
        Some(row) => assert_eq!(row.text, "wifi set passphrase=(hidden) channel=11"),
        None => panic!("wifi set is journaled"),
    }
    // `experiment` alone, and its other words, are commands.
    for line in [
        "experiment",
        "experiment end",
        "experiment retry inspected=yes",
    ] {
        match EventsRow::from_command(15, "usb", line) {
            Some(row) => assert_eq!(row.kind, EventsRowKind::Command, "{line}"),
            None => panic!("{line} is journaled"),
        }
    }
}

/// `(kind, client, time_us)` of a board line's row, or `None` for a line left out.
fn board_row(
    emitted_us: i64,
    client: Option<&str>,
    line: &str,
) -> Option<(EventsRowKind, Option<String>, i64)> {
    match EventsRow::from_board_line(emitted_us, client, line) {
        Some(row) => {
            assert_eq!(row.text, line, "the text is the line verbatim");
            Some((row.kind, row.client, row.time_us))
        }
        None => None,
    }
}

/// **The board's lines** (protocol.md, "The CSV files"): replies with their client, the board's own
/// lines with none, each at the line's own `time_us` when it has one.
#[test]
fn a_board_line_becomes_its_row() {
    let browser = Some("browser1");
    assert_eq!(
        board_row(5, browser, "ok experiment start id=2026-12-06_1510_p08a"),
        Some((EventsRowKind::Reply, Some("browser1".to_string()), 5))
    );
    assert_eq!(
        board_row(
            6,
            Some("usb"),
            "error experiment retry code=inspection_needed text=confirm the inspection first"
        ),
        Some((EventsRowKind::Reply, Some("usb".to_string()), 6))
    );
    assert_eq!(
        board_row(
            296_600_000,
            None,
            "stop time_us=296512340 reason=watch_thrust value=-48"
        ),
        Some((EventsRowKind::Stop, None, 296_512_340))
    );
    assert_eq!(
        board_row(
            40,
            None,
            "warning time_us=12 code=microphone_silent text=the top microphone read only zeros"
        ),
        Some((EventsRowKind::Warning, None, 12))
    );
    assert_eq!(
        board_row(40, None, "event time_us=20 kind=point text=point 6 of 12"),
        Some((EventsRowKind::Event, None, 20))
    );
    assert_eq!(
        board_row(
            40,
            None,
            "event time_us=21 kind=stopped text=Stopped by usb's stop."
        ),
        Some((EventsRowKind::Event, None, 21))
    );
    for (kind, row_kind) in [
        ("clock", EventsRowKind::Clock),
        ("client", EventsRowKind::Client),
        ("card", EventsRowKind::Card),
    ] {
        let line = format!("event time_us=22 kind={kind} text=words");
        assert_eq!(board_row(40, None, &line), Some((row_kind, None, 22)));
    }
    // A `card` line has no time of its own, and is the board's even sent to one client.
    assert_eq!(
        board_row(41, browser, "card state=ok free_mb=61234"),
        Some((EventsRowKind::Card, None, 41))
    );
    assert_eq!(
        board_row(
            42,
            None,
            "boot protocol=1 firmware=0.12.0 reset_reason=power_on"
        ),
        Some((EventsRowKind::Boot, None, 42))
    );
}

/// **A time in the free text is not the line's**: only the fields before `text=` count.
#[test]
fn a_time_inside_the_text_does_not_move_the_row() {
    assert_eq!(
        board_row(30, None, "event time_us=25 kind=point text=at time_us=99"),
        Some((EventsRowKind::Event, None, 25))
    );
    assert_eq!(
        board_row(
            31,
            Some("usb"),
            "error experiment note code=syntax text=time_us=5 is no note"
        ),
        Some((EventsRowKind::Reply, Some("usb".to_string()), 31))
    );
}

/// **Left out**: the lines whose content another file has.
#[test]
fn the_lines_another_file_has_are_left_out() {
    for line in [
        "telemetry sequence=1 time_us=50000 state=idle",
        "status sequence=1 time_us=500000 clock=-",
        "item draft name=p08a",
        "check level=warning code=base_date text=over 30 days",
        "file_data index=0 data=AAAA",
        "file_end bytes=3 crc32=0x352441c2",
        "average start_us=0 end_us=1 samples=1 mean=1 deviation=0",
        "recorded id=1 start_us=0 end_us=1 frames=48 dropped=0",
        "saved id=1 files=3 bytes=4321536",
        "dwell sweep=1 leg=up point=1 rpm=3000 thrust_g=- power_w=- sound_top_dba=- \
         sound_plane_dba=- sound_bottom_dba=- flags=-",
        "",
    ] {
        assert_eq!(board_row(1, Some("usb"), line), None, "{line}");
    }
}

/// **A line the table does not name is kept**: the left-out list is closed.
#[test]
fn a_line_not_named_is_kept() {
    assert_eq!(
        board_row(7, Some("browser3"), "novel time_us=6 words=1"),
        Some((EventsRowKind::Reply, Some("browser3".to_string()), 6))
    );
    assert_eq!(
        board_row(8, None, "novel words=1"),
        Some((EventsRowKind::Event, None, 8))
    );
}

#[test]
fn the_boot_line_written_by_the_recovery() {
    assert_eq!(
        EventsRow::boot(0, "boot protocol=1 firmware=0.12.0 reset_reason=brownout"),
        EventsRow {
            time_us: 0,
            client: None,
            kind: EventsRowKind::Boot,
            text: "boot protocol=1 firmware=0.12.0 reset_reason=brownout".to_string(),
        }
    );
}

// --- the status line ----------------------------------------------------------------------------

/// **protocol.md's status line's experiment fields**, word for word, and the firmware's text for
/// no experiment.
#[test]
fn the_status_lines_experiment_fields() {
    let running = RunStatus {
        experiment: Some("2026-12-06_1510_p08a".to_string()),
        experiment_state: ExperimentState::Running,
        phase: Some(Phase::Dwell),
        sweep: Some(1),
        sweeps: Some(2),
        leg: Some(Leg::Up),
        point: Some(6),
        points: Some(12),
        remaining_s: Some(651),
        target_rpm: Some(8000.0),
        rpm: Some(8002.0),
        ..RunStatus::default()
    };
    assert_eq!(
        running.experiment_fields(),
        "experiment=2026-12-06_1510_p08a experiment_state=running phase=dwell sweep=1 sweeps=2 \
         leg=up point=6 points=12 remaining_s=651"
    );
    assert_eq!(
        RunStatus::default().experiment_fields(),
        "experiment=- experiment_state=idle phase=- sweep=- sweeps=- leg=- point=- points=- \
         remaining_s=-"
    );
}

// --- the board's health ------------------------------------------------------------------------

/// **protocol.md's health record**: the status line's example ends with these seven fields, the
/// busier core core 1.
fn protocols_health() -> HealthRow {
    HealthRow {
        time_us: 296_750_112,
        cpu_percent: Some(37.44),
        internal_free_kb: Some(70),
        internal_min_kb: Some(61),
        psram_free_kb: Some(18_214),
        chip_c: Some(45.26),
        cpu0_percent: Some(20.96),
        cpu1_percent: Some(37.44),
    }
}

/// **health.csv's header and the status line's last fields name the same values**, in the same
/// order, the line without the time it has of its own.
#[test]
fn the_health_header_and_the_status_lines_last_fields() {
    assert_eq!(
        HealthRow::csv_header(),
        "time_us,cpu_percent,internal_free_kb,internal_min_kb,psram_free_kb,chip_c,cpu0_percent,\
         cpu1_percent"
    );
    // Each core's load after the six columns of the firmware before it, which keep their places.
    assert_eq!(
        HealthRow::COLUMNS[..6],
        [
            "time_us",
            "cpu_percent",
            "internal_free_kb",
            "internal_min_kb",
            "psram_free_kb",
            "chip_c"
        ]
    );
    let line = format!("status {}", protocols_health().status_fields());
    let (name, fields) = line_fields(&line);
    assert_eq!(name, "status");
    let mut keys = Vec::new();
    for (key, _) in &fields {
        keys.push(key.as_str());
    }
    assert_eq!(keys, HealthRow::COLUMNS[1..].to_vec());
}

/// **protocol.md's health values, word for word**: the load and the temperature to 0.1, the
/// memory whole; the row the same values with the time first.
#[test]
fn the_health_fields_and_row_of_protocols_record() {
    let health = protocols_health();
    assert_eq!(
        health.status_fields(),
        "cpu_percent=37.4 internal_free_kb=70 internal_min_kb=61 psram_free_kb=18214 chip_c=45.3 \
         cpu0_percent=21.0 cpu1_percent=37.4"
    );
    assert_eq!(
        health.csv_row(),
        "296750112,37.4,70,61,18214,45.3,21.0,37.4"
    );
    // The two prints carry the same values, cell by cell.
    let cells = csv_cells(&health.csv_row());
    let (_, fields) = line_fields(&format!("status {}", health.status_fields()));
    for (index, (_, value)) in fields.iter().enumerate() {
        assert_eq!(&cells[index + 1], value);
    }
}

/// **Nothing read prints `-` in the line and an empty cell in the row**, never a zero; a value
/// that is not a number, a defect upstream, prints as none.
#[test]
fn a_health_record_without_values_prints_dashes_and_empty_cells() {
    let empty = HealthRow {
        time_us: 1_000_000,
        ..HealthRow::default()
    };
    assert_eq!(
        empty.status_fields(),
        "cpu_percent=- internal_free_kb=- internal_min_kb=- psram_free_kb=- chip_c=- \
         cpu0_percent=- cpu1_percent=-"
    );
    assert_eq!(empty.csv_row(), "1000000,,,,,,,");
    let broken = HealthRow {
        cpu_percent: Some(f32::NAN),
        chip_c: Some(f32::INFINITY),
        cpu0_percent: Some(f32::NEG_INFINITY),
        ..protocols_health()
    };
    assert_eq!(broken.csv_row(), "296750112,,70,61,18214,,,37.4");
    // A load of 0 and of 100 print as numbers: 0 is a value here, not a missing one.
    let ends = HealthRow {
        cpu_percent: Some(0.0),
        ..protocols_health()
    };
    assert_eq!(csv_cells(&ends.csv_row())[1], "0.0");
    let full = HealthRow {
        cpu_percent: Some(100.0),
        ..protocols_health()
    };
    assert_eq!(csv_cells(&full.csv_row())[1], "100.0");
}

/// **record.rs's interface, held still** (tests/types.rs says how): the rows and lines, printed.
/// A signature whose answer borrows from an argument is written with `for<'a>`.
#[test]
fn record_keeps_its_signatures() {
    use experiment::{DwellLine, EventsRow, IndexRow, PointsRow, RunStatus};
    let _: [&str; 8] = HealthRow::COLUMNS;
    let _: fn() -> String = HealthRow::csv_header;
    let _: fn(&HealthRow) -> String = HealthRow::csv_row;
    let _: fn(&HealthRow) -> String = HealthRow::status_fields;
    let _: [&str; 47] = PointsRow::COLUMNS;
    let _: fn(&str) -> String = experiment::record::header_line;
    let _: fn() -> String = PointsRow::csv_header;
    let _: fn(&PointsRow) -> String = PointsRow::csv_row;
    let _: [&str; 10] = IndexRow::COLUMNS;
    let _: fn() -> String = IndexRow::csv_header;
    let _: fn(&IndexRow) -> String = IndexRow::csv_row;
    let _: fn(&PointsRow) -> Option<DwellLine> = DwellLine::from_row;
    let _: fn(&DwellLine) -> String = DwellLine::line;
    let _: [&str; 4] = EventsRow::COLUMNS;
    let _: fn() -> String = EventsRow::csv_header;
    let _: fn(&EventsRow) -> String = EventsRow::csv_row;
    let _: fn(i64, &str, &str) -> Option<EventsRow> = EventsRow::from_command;
    let _: for<'a, 'b> fn(i64, Option<&'a str>, &'b str) -> Option<EventsRow> =
        EventsRow::from_board_line;
    let _: fn(i64, &str) -> EventsRow = EventsRow::boot;
    let _: fn(&RunStatus) -> String = RunStatus::experiment_fields;
}
