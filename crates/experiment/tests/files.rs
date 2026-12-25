//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **An experiment's folder and the rules every file follows** (src/files.rs; protocol.md, "Data
//! files", "Audio", "Vibration"): the recordings' names as protocol.md writes them and a retry's
//! with its `_retry<k>`, the id from a local time and a name, a dry run's id, the dates from the
//! board's clock and read back, README.txt, CSV quoting, the passphrase hidden, and the length a
//! file cut by a reset goes back to.

use experiment::files::{self, LocalTime};
use experiment::{
    Clock, EventsRow, HealthRow, IndexRow, Leg, Point, PointsRow, Position, Telemetry, WindowKind,
};

/// A dwell's window kind: `sweep`, `attempt`, `leg`, the point's place `index`.
fn dwell(sweep: u32, attempt: u32, leg: Leg, index: u32) -> WindowKind {
    WindowKind::Dwell(Point {
        sweep,
        attempt,
        leg,
        index,
        target_rpm: 8000.0,
    })
}

/// **protocol.md's example clock**: its status line at `time_us=296750112` reads
/// `clock=2026-12-06T15:12:31+01:00`. Set 2 s after boot, at 2026-12-06 14:10:56.5 UTC less the
/// 294.75 s between, so that its moment `296_750_112` is 14:12:31.25 UTC.
fn example_clock() -> Clock {
    Clock {
        set_time_us: 2_000_000,
        unix_ms: 1_796_566_056_500,
        utc_offset_min: 60,
        by: "browser1".to_string(),
    }
}

// --- names ----------------------------------------------------------------------------------------

#[test]
fn a_dwells_files_are_named_as_protocol_writes_them() {
    // protocol.md, "Audio": `sweep2_down_07_plane.wav`.
    assert_eq!(
        files::audio_path(&dwell(2, 1, Leg::Down, 7), Position::Plane),
        Some("audio/sweep2_down_07_plane.wav".to_string())
    );
    assert_eq!(
        files::audio_path(&dwell(1, 1, Leg::Up, 12), Position::Top),
        Some("audio/sweep1_up_12_top.wav".to_string())
    );
    // protocol.md, "Vibration": `vibration/sweep<n>_<leg>_<nn>.wav`.
    assert_eq!(
        files::vibration_path(&dwell(2, 1, Leg::Down, 7)),
        Some("vibration/sweep2_down_07.wav".to_string())
    );
}

/// **Each silence's files**: the silence's as protocol.md writes them, and the silence after's
/// names of its own, never one of the silence's, which the journal would remove as it renames.
#[test]
fn the_silences_files_are_named_as_protocol_writes_them() {
    assert_eq!(
        files::audio_path(&WindowKind::Silence, Position::Bottom),
        Some("audio/silence_bottom.wav".to_string())
    );
    assert_eq!(
        files::vibration_path(&WindowKind::Silence),
        Some("vibration/silence.wav".to_string())
    );
    assert_eq!(
        files::audio_path(&WindowKind::SilenceAfter, Position::Bottom),
        Some("audio/silence_after_bottom.wav".to_string())
    );
    assert_eq!(
        files::vibration_path(&WindowKind::SilenceAfter),
        Some("vibration/silence_after.wav".to_string())
    );
    for position in Position::ALL {
        assert_ne!(
            files::audio_path(&WindowKind::SilenceAfter, position),
            files::audio_path(&WindowKind::Silence, position)
        );
    }
    assert_ne!(
        files::vibration_path(&WindowKind::SilenceAfter),
        files::vibration_path(&WindowKind::Silence)
    );
}

#[test]
fn a_zero_records_nothing() {
    let zeros = [
        WindowKind::ZeroBefore {
            sweep: 1,
            attempt: 1,
        },
        WindowKind::ZeroTurn {
            sweep: 1,
            attempt: 1,
        },
        WindowKind::ZeroAfter {
            sweep: 1,
            attempt: 1,
        },
    ];
    for zero in zeros {
        for position in Position::ALL {
            assert_eq!(files::audio_path(&zero, position), None);
        }
        assert_eq!(files::vibration_path(&zero), None);
    }
}

/// **A retry's files are named for it**: the first attempt keeps protocol.md's names; from the
/// first retry on, the names carry `_retry<k>` after the sweep, so the stopped attempt's files,
/// which hold the stop's sound, stay.
#[test]
fn a_retrys_files_are_named_for_it() {
    assert_eq!(
        files::audio_path(&dwell(2, 2, Leg::Up, 7), Position::Top),
        Some("audio/sweep2_retry1_up_07_top.wav".to_string())
    );
    assert_eq!(
        files::audio_path(&dwell(2, 3, Leg::Down, 7), Position::Plane),
        Some("audio/sweep2_retry2_down_07_plane.wav".to_string())
    );
    assert_eq!(
        files::vibration_path(&dwell(2, 2, Leg::Down, 7)),
        Some("vibration/sweep2_retry1_down_07.wav".to_string())
    );
    // Every attempt's name differs from every other's: no retry writes over another's file.
    let mut names = Vec::new();
    for attempt in 1..=4 {
        names.push(files::audio_path(
            &dwell(3, attempt, Leg::Up, 1),
            Position::Top,
        ));
    }
    for (index, name) in names.iter().enumerate() {
        for other in &names[index + 1..] {
            assert_ne!(name, other);
        }
    }
}

#[test]
fn the_id_is_made_from_a_local_time_and_a_name() {
    let local = LocalTime {
        year: 2026,
        month: 12,
        day: 6,
        hour: 15,
        minute: 10,
        second: 2,
    };
    // protocol.md's example id, "Telemetry and status lines".
    assert_eq!(
        files::experiment_id(&local, "p08a", false),
        "2026-12-06_1510_p08a"
    );
    // A dry run says so in its id, so that its folder is never taken for data.
    assert_eq!(
        files::experiment_id(&local, "p08a", true),
        "2026-12-06_1510_dry_p08a"
    );
    // Each field two digits, the year four.
    let early = LocalTime {
        year: 2027,
        month: 1,
        day: 5,
        hour: 9,
        minute: 7,
        second: 0,
    };
    assert_eq!(
        files::experiment_id(&early, "base-1", false),
        "2027-01-05_0907_base-1"
    );
    assert_eq!(
        files::folder("2026-12-06_1510_p08a"),
        "experiments/2026-12-06_1510_p08a"
    );
    assert_eq!(files::RUNNING_MARKER, "experiments/running.txt");
}

// --- dates ----------------------------------------------------------------------------------------

#[test]
fn the_clock_dates_protocols_example() {
    let clock = example_clock();
    assert_eq!(
        files::iso_8601(&clock, 296_750_112),
        "2026-12-06T15:12:31+01:00"
    );
    // The example's Start, 150 s earlier, made its id.
    let started = files::local_time(&clock, 146_000_000);
    assert_eq!(
        started,
        LocalTime {
            year: 2026,
            month: 12,
            day: 6,
            hour: 15,
            minute: 10,
            second: 0,
        }
    );
    assert_eq!(
        files::experiment_id(&started, "p08a", false),
        "2026-12-06_1510_p08a"
    );
}

#[test]
fn offsets_west_and_halves_of_an_hour_are_written_as_iso_8601_writes_them() {
    // 2027-01-01 02:00 UTC is still New Year's Eve at five hours west.
    let west = Clock {
        set_time_us: 0,
        unix_ms: 1_798_768_800_000,
        utc_offset_min: -300,
        by: "usb".to_string(),
    };
    assert_eq!(files::iso_8601(&west, 0), "2026-12-31T21:00:00-05:00");
    let east = Clock {
        utc_offset_min: 330,
        ..west
    };
    assert_eq!(files::iso_8601(&east, 0), "2027-01-01T07:30:00+05:30");
}

#[test]
fn a_leap_day_is_dated() {
    // 2028-02-29 23:30 UTC.
    let clock = Clock {
        set_time_us: 0,
        unix_ms: 1_835_479_800_000,
        utc_offset_min: 0,
        by: "usb".to_string(),
    };
    assert_eq!(files::iso_8601(&clock, 0), "2028-02-29T23:30:00+00:00");
    // An hour east it is already March.
    let east = Clock {
        utc_offset_min: 60,
        ..clock
    };
    assert_eq!(files::iso_8601(&east, 0), "2028-03-01T00:30:00+01:00");
}

/// **A moment before the clock was set** -- the boot's recovery dates one -- counts back, and a
/// microsecond before a whole second is still the second before it: the divisions round towards
/// the past, not towards zero.
#[test]
fn a_moment_before_the_clock_was_set_counts_back() {
    let clock = Clock {
        set_time_us: 10_000_000,
        unix_ms: 1_796_566_351_000,
        utc_offset_min: 0,
        by: "usb".to_string(),
    };
    assert_eq!(
        files::iso_8601(&clock, 10_000_000),
        "2026-12-06T14:12:31+00:00"
    );
    assert_eq!(
        files::iso_8601(&clock, 9_999_999),
        "2026-12-06T14:12:30+00:00"
    );
    assert_eq!(files::iso_8601(&clock, 0), "2026-12-06T14:12:21+00:00");
}

/// **A moment `iso_8601` wrote reads back to the moment**, to the second it wrote, at offsets east
/// and west and by halves of an hour: every 37 hours, 13 minutes and a second from 1999-12-30 to
/// 2103, across midnights, the turns of months and years, the leap days and 2100, which has none.
#[test]
fn a_moment_written_reads_back() {
    for utc_offset_min in [0, 60, 120, -300, 330, -570, 840, -720] {
        // 1999-12-30 00:00:00.250 UTC, a quarter of a second past, which the text leaves out.
        let mut unix_ms: i64 = 946_512_000_250;
        while unix_ms < 4_200_000_000_000 {
            let clock = Clock {
                set_time_us: 0,
                unix_ms,
                utc_offset_min,
                by: "usb".to_string(),
            };
            let written = files::iso_8601(&clock, 0);
            assert_eq!(
                files::unix_ms_from_iso_8601(&written),
                Some(unix_ms - unix_ms.rem_euclid(1000)),
                "{written}"
            );
            unix_ms += 133_981_000;
        }
    }
}

/// **The dates `iso_8601` could not have written, or that are not in the calendar**: none. `Z`, as
/// another tool writes UTC, is read; 2000 has its leap day, 2100 none.
#[test]
fn a_moment_is_read_strictly() {
    assert_eq!(
        files::unix_ms_from_iso_8601("2026-12-06T15:12:31+01:00"),
        Some(1_796_566_351_000)
    );
    assert_eq!(
        files::unix_ms_from_iso_8601("2026-12-06T14:12:31Z"),
        Some(1_796_566_351_000)
    );
    assert_eq!(
        files::unix_ms_from_iso_8601("2000-02-29T00:00:00+00:00"),
        Some(951_782_400_000)
    );
    for text in [
        "2100-02-29T00:00:00+00:00",
        "2026-04-31T00:00:00+00:00",
        "2026-12-06T15:12:31",
        "2026-12-06T15:12:31+1:00",
        "2026-12-06T15:12:31 01:00",
        "2026-12-06T15:12:31+01:00Z",
        "2026-12-06t15:12:31+01:00",
        "2026-12-6T15:12:31+01:00",
        "2026-12-06T15:12:31+01:00\u{e9}",
        // Each separator in its place, the zone's colon too: another byte there is no date.
        "2026x12-06T15:12:31+01:00",
        "2026-12x06T15:12:31+01:00",
        "2026-12-06T15x12:31+01:00",
        "2026-12-06T15:12x31+01:00",
        "2026-12-06T15:12:31+01x00",
        "",
    ] {
        assert_eq!(files::unix_ms_from_iso_8601(text), None, "{text}");
    }
}

// --- README.txt ---------------------------------------------------------------------------------

/// The names in the column table that follows the line starting with `heading`, in order: each a
/// line of two spaces and a name, its meaning's further lines indented deeper.
fn listed_columns(readme: &str, heading: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in readme.lines() {
        if line.starts_with(heading) {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.is_empty() {
            break;
        }
        let rest = match line.strip_prefix("  ") {
            Some(rest) => rest,
            // The heading's own wrapped lines, before the table.
            None => continue,
        };
        // A meaning's further lines are indented deeper than the names.
        if rest.starts_with(' ') {
            continue;
        }
        match rest.split_once(' ') {
            Some((name, _)) => names.push(name.to_string()),
            None => names.push(rest.to_string()),
        }
    }
    names
}

#[test]
fn readme_lists_every_column_of_every_file_in_its_order() {
    let readme = files::readme("2026-12-06_1510_p08a", false);
    let tables: [(&str, Vec<&str>); 5] = [
        ("telemetry.csv:", Telemetry::KEYS.to_vec()),
        ("points.csv:", PointsRow::COLUMNS.to_vec()),
        ("index.csv:", IndexRow::COLUMNS.to_vec()),
        ("events.csv:", EventsRow::COLUMNS.to_vec()),
        ("health.csv:", HealthRow::COLUMNS.to_vec()),
    ];
    for (heading, columns) in tables {
        assert_eq!(listed_columns(&readme, heading), columns, "{heading}");
    }
    assert!(
        !readme.contains("(not described)"),
        "a column without its meaning:\n{readme}"
    );
}

/// **points.csv's last five columns as README.txt explains them**: each room sensor's own reading,
/// before the offset the room's columns take; the BMP280's its die's; the AHT20's from its
/// measurements every 2 s, empty without one its self-test passed, never the room's.
#[test]
fn readme_says_each_room_sensors_own_reading() {
    let readme = files::readme("2026-12-06_1510_p08a", false);
    // The text as one line, its wrapping undone: the words, one space between each two.
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in [
        "sht45_temperature_c the SHT45's own temperature, before the offset, the mean of \
         once-a-second reads, in degrees Celsius, to 0.01; empty without the SHT45",
        "sht45_humidity_percent the SHT45's own relative humidity, at its own temperature,",
        "bmp280_temperature_c the BMP280's own temperature, its die's,",
        "aht20_temperature_c the AHT20's temperature, the mean of its measurements, one every 2 s, \
         in degrees Celsius, to 0.01; empty without a reading in the window that its self-test \
         passed; never the room's",
        "aht20_humidity_percent the AHT20's relative humidity, in percent, to 0.01",
    ] {
        assert!(flat.contains(expected), "{expected} not in:\n{readme}");
    }
}

/// **README.txt says each room sensor's reading made the room's**, the offset each adds named, and
/// the room's temperature the BMP280's while the SHT45 gave nothing.
#[test]
fn readme_says_each_room_sensors_reading_made_the_rooms() {
    let readme = files::readme("2026-12-06_1510_p08a", false);
    // The text as one line, its wrapping undone: the words, one space between each two.
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in [
        "room_temperature_c the room's temperature, the SHT45's plus config.json's \
         calibration.room_temperature_offset_c, or while the SHT45 gave nothing the BMP280's plus \
         calibration.bmp280_temperature_offset_c,",
        "sht45_room_temperature_c the SHT45's temperature made the room's, its own plus \
         config.json's calibration.room_temperature_offset_c,",
        "sht45_room_humidity_percent the SHT45's relative humidity moved to that temperature,",
        "bmp280_room_temperature_c the BMP280's temperature made the room's, its own plus \
         calibration.bmp280_temperature_offset_c, in degrees Celsius, to 0.01; empty without the \
         BMP280",
        "aht20_room_temperature_c the AHT20's temperature made the room's, its own plus \
         calibration.aht20_temperature_offset_c, in degrees Celsius, to 0.01; never the room's",
        "aht20_room_humidity_percent the AHT20's relative humidity moved to that temperature,",
    ] {
        assert!(flat.contains(expected), "{expected} not in:\n{readme}");
    }
}

#[test]
fn readme_says_the_id_the_format_version_and_the_layout() {
    let readme = files::readme("2026-12-06_1510_p08a", false);
    assert_eq!(
        readme.lines().next(),
        Some("propeller_prober experiment 2026-12-06_1510_p08a, format version 1")
    );
    let audio = format!("{}/", files::AUDIO_FOLDER);
    let vibration = format!("{}/", files::VIBRATION_FOLDER);
    for name in [
        files::README_TXT,
        files::CONFIG_JSON,
        files::TELEMETRY_CSV,
        files::POINTS_CSV,
        files::INDEX_CSV,
        files::EVENTS_CSV,
        files::HEALTH_CSV,
        audio.as_str(),
        vibration.as_str(),
        files::RESULTS_JSON,
    ] {
        assert!(
            readme.contains(&format!("\n  {name} ")),
            "{name} not listed"
        );
    }
    // The recordings' names, made by the functions that name them, and their formats.
    for example in [
        "audio/sweep2_down_07_plane.wav",
        "audio/sweep2_retry1_down_07_plane.wav",
        "audio/silence_bottom.wav",
        "audio/silence_after_bottom.wav",
        "vibration/sweep2_down_07.wav",
        "vibration/silence.wav",
        "vibration/silence_after.wav",
        "48000 samples a second",
        "header of exactly 512 bytes",
    ] {
        assert!(readme.contains(example), "{example} missing:\n{readme}");
    }
    assert!(!readme.contains("DRY RUN"));
    // How each time is dated, after a reset too: README.txt wraps its lines, so its words are
    // joined again before the sentence is looked for.
    let mut words = Vec::new();
    for word in readme.split_whitespace() {
        words.push(word);
    }
    let joined = words.join(" ");
    for sentence in [
        "Times are microseconds since the board's boot, which config.json's clock dates",
        "An experiment resumed after a reset goes on in a new boot, which an entry of \
         config.json's resumptions dates the same way",
        "the silence counting as sweep 0, attempt 0, and the silence after as the sweep after \
         the last, attempt 0",
        // When the report's numbers are written: by the board at the end, and by the command.
        "results.json the report's numbers: written when the experiment ends, and again by the \
         console's report id=<id>",
    ] {
        assert!(joined.contains(sentence), "{sentence} missing:\n{readme}");
    }
}

/// **A dry run's README.txt says so on its first line.**
#[test]
fn a_dry_runs_readme_opens_with_its_mark() {
    let readme = files::readme("2026-12-06_1510_dry_p08a", true);
    let mut lines = readme.lines();
    assert_eq!(lines.next(), Some(files::DRY_RUN_FIRST_LINE));
    assert_eq!(
        lines.next(),
        Some("propeller_prober experiment 2026-12-06_1510_dry_p08a, format version 1")
    );
}

/// **Plain ASCII, LF line ends** (protocol.md, "Data files"), a newline at the end, and lines
/// that read in any terminal.
#[test]
fn readme_is_plain_ascii_in_lines_of_at_most_100_characters() {
    for dry_run in [false, true] {
        let readme = files::readme("2026-12-06_1510_p08a", dry_run);
        assert!(readme.is_ascii());
        assert!(!readme.contains('\r'));
        assert!(readme.ends_with('\n'));
        for line in readme.lines() {
            assert!(line.len() <= 100, "{} characters: {line}", line.len());
            assert_eq!(line, line.trim_end(), "spaces at the end: {line:?}");
        }
    }
}

// --- the rules every file follows ---------------------------------------------------------------

/// **RFC 4180**: a cell as it is, or quoted when it holds a comma, a quote or a line end, each
/// quote doubled.
#[test]
fn a_csv_cell_is_quoted_by_rfc_4180() {
    assert_eq!(files::csv_field("plain words"), "plain words");
    assert_eq!(files::csv_field(""), "");
    assert_eq!(files::csv_field("a,b"), "\"a,b\"");
    assert_eq!(
        files::csv_field("the \"loud\" one"),
        "\"the \"\"loud\"\" one\""
    );
    assert_eq!(files::csv_field("two\nlines"), "\"two\nlines\"");
    assert_eq!(files::csv_field("a return\r"), "\"a return\r\"");
    assert_eq!(files::csv_field("unsettled;dry_run"), "unsettled;dry_run");
}

#[test]
fn a_passphrase_never_reaches_a_file() {
    assert_eq!(
        files::redact("wifi set name=stand passphrase=a-secret-phrase channel=11"),
        "wifi set name=stand passphrase=(hidden) channel=11"
    );
    // At the end of the line, twice, and however it is capitalised.
    assert_eq!(
        files::redact("wifi set passphrase=first-secret-1 passphrase=second-secret-2"),
        "wifi set passphrase=(hidden) passphrase=(hidden)"
    );
    assert_eq!(
        files::redact("wifi set Passphrase=a-secret-phrase"),
        "wifi set Passphrase=(hidden)"
    );
    // Inside a note's text too.
    assert_eq!(
        files::redact("experiment note text=the passphrase=a-secret-phrase was typed here"),
        "experiment note text=the passphrase=(hidden) was typed here"
    );
    // A line without one is left as it is, characters beyond ASCII included.
    let plain = "experiment note text=21.5 \u{b0}C, quiet";
    assert_eq!(files::redact(plain), plain);
    assert_eq!(files::HIDDEN, "(hidden)");
}

/// **A file cut by a reset** goes back to its last LF: only the row cut short is lost.
#[test]
fn a_file_is_cut_back_to_its_last_line_end() {
    let whole = "time_us,kind\n1,boot\n";
    let cut = format!("{whole}2,ev");
    assert_eq!(files::whole_lines(cut.as_bytes()), whole.len());
    assert_eq!(files::whole_lines(whole.as_bytes()), whole.len());
    assert_eq!(files::whole_lines(b"\n"), 1);
    assert_eq!(files::whole_lines(b"no line end"), 0);
    assert_eq!(files::whole_lines(b""), 0);
    // A CR is not a line end here: the files end their lines with LF alone.
    assert_eq!(files::whole_lines(b"a\r\nb\r"), 3);
}

/// **An experiment's id**, as `experiment_id` makes it and `set base=` and the report take one:
/// its date, its time and its name, or a dry run's `dry_` and name; nothing else, so that a folder
/// named by one is always one of `experiments/`'s own.
#[test]
fn an_experiment_id_is_a_date_a_time_and_a_name() {
    let local = LocalTime {
        year: 2026,
        month: 12,
        day: 6,
        hour: 15,
        minute: 10,
        second: 2,
    };
    assert!(files::is_experiment_id(&files::experiment_id(
        &local, "p08a", false
    )));
    assert!(files::is_experiment_id(&files::experiment_id(
        &local, "p08a", true
    )));
    assert!(files::is_experiment_id("2026-12-06_1420_base01"));
    // A name of 40 characters, and a dry run's 40 after its `dry_`.
    let longest = "n".repeat(40);
    assert!(files::is_experiment_id(&format!(
        "2026-12-06_1510_{longest}"
    )));
    assert!(files::is_experiment_id(&format!(
        "2026-12-06_1510_dry_{longest}"
    )));
    for refused in [
        "",
        "2026-12-06_1510_",
        "2026-12-06_1510_-",
        "2026-12-6_1510_p08a",
        "2026-12-06-1510_p08a",
        "2026-12-06_151_p08a",
        "x026-12-06_1510_p08a",
        "2026-12-06_1510_p08a/../x",
        "2026-12-06_1510_p08a.json",
        "2026-12-06_1510_p 08a",
        "2026-12-06_1510_p08ä",
        "../2026-12-06_1510_p08a",
    ] {
        assert!(!files::is_experiment_id(refused), "{refused}");
    }
    assert!(!files::is_experiment_id(&format!(
        "2026-12-06_1510_{longest}n"
    )));
    // The report's file.
    assert_eq!(files::RESULTS_JSON, "results.json");
}

/// **files.rs's interface, held still** (tests/types.rs says how): names, README.txt, the rules
/// every file follows.
#[test]
fn files_keep_their_signatures() {
    use experiment::files::{self, LocalTime};
    use experiment::{Clock, Position, WindowKind};
    let _: [&str; 15] = [
        files::FOLDER,
        files::RUNNING_MARKER,
        files::README_TXT,
        files::INDEX_CSV,
        files::CONFIG_JSON,
        files::TELEMETRY_CSV,
        files::POINTS_CSV,
        files::EVENTS_CSV,
        files::HEALTH_CSV,
        files::RESULTS_JSON,
        files::AUDIO_FOLDER,
        files::VIBRATION_FOLDER,
        files::NEW_SUFFIX,
        files::DRY_RUN_FIRST_LINE,
        files::HIDDEN,
    ];
    let _: u32 = files::FORMAT_VERSION;
    let _: fn(&Clock, i64) -> LocalTime = files::local_time;
    let _: fn(&Clock, i64) -> String = files::iso_8601;
    let _: fn(&str) -> Option<i64> = files::unix_ms_from_iso_8601;
    let _: fn(&LocalTime, &str, bool) -> String = files::experiment_id;
    let _: fn(&str) -> String = files::folder;
    let _: fn(&str) -> bool = files::is_experiment_id;
    let _: fn(&WindowKind, Position) -> Option<String> = files::audio_path;
    let _: fn(&WindowKind) -> Option<String> = files::vibration_path;
    let _: fn(&str, bool) -> String = files::readme;
    let _: fn(&str) -> String = files::csv_field;
    let _: fn(&str) -> String = files::redact;
    let _: fn(&[u8]) -> usize = files::whole_lines;
    let _ = LocalTime {
        year: 2026i32,
        month: 12u32,
        day: 6u32,
        hour: 15u32,
        minute: 10u32,
        second: 2u32,
    };
}
