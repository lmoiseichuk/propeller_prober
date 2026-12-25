//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **An experiment's folder, its files' names and the rules every file follows** (protocol.md,
//! "Data files", "Audio", "Vibration"; the marker, the dry run's mark and the retries' names
//! proposed beside them):
//!
//! ```text
//! experiments/running.txt        the running experiment's id, removed at its end
//! experiments/<id>/              <id> = <YYYY-MM-DD>_<HHMM>_<name>, or _dry_<name>
//!   README.txt                   the layout, units and format version; a dry run says so first
//!   index.csv  config.json  telemetry.csv  points.csv  events.csv  health.csv
//!   audio/sweep2_down_07_plane.wav       a dwell's, per microphone
//!   audio/sweep2_retry1_down_07_plane.wav  its first retry's
//!   audio/silence_bottom.wav             the silence's
//!   audio/silence_after_bottom.wav       the silence after's
//!   vibration/sweep2_down_07.wav  vibration/silence.wav  vibration/silence_after.wav
//! ```
//!
//! **Plain ASCII, C locale, LF line ends**; a CSV cell quoted by RFC 4180 when it holds a comma, a
//! quote or a line end. **A passphrase never lands in a file**: [`redact`] hides any
//! `passphrase=` value in a line before events.csv gets it. **A file cut by a reset** is cut back
//! to its last whole line at boot ([`whole_lines`]), and a WAV file written as `<name>.new` and
//! renamed once whole, so a power cut leaves either the whole file or a `.new` to remove.
//!
//! **Dates come from the board's clock** (protocol.md, "config.json", `clock`): the first `time`
//! line said that the board's microsecond `set_time_us` was the wall time `unix_ms`, so any
//! moment since boot is dated by adding the microseconds between; a moment so written is read back
//! to Unix milliseconds ([`unix_ms_from_iso_8601`]), as the check dates a base by its `started`.
//! The calendar arithmetic is Howard Hinnant's, both ways, which he gave to the public domain,
//! written here again so that the crate needs nothing beyond std.

use crate::draft::is_name;
use crate::plan::{AUDIO_BYTES_PER_SECOND, WAV_HEADER_BYTES};
use crate::types::{
    Clock, EventsRow, HealthRow, IndexRow, Leg, Point, PointsRow, Position, Telemetry, WindowKind,
};

/// The experiments' folder, at the card's root.
pub const FOLDER: &str = "experiments";

/// **The running experiment's marker**, holding its id: written at Start, removed at done or
/// ended; the boot finds an interrupted experiment by it, one folder's work rather than a read
/// of every folder's config.json.
pub const RUNNING_MARKER: &str = "experiments/running.txt";

/// The files of an experiment's folder.
pub const README_TXT: &str = "README.txt";
pub const INDEX_CSV: &str = "index.csv";
pub const CONFIG_JSON: &str = "config.json";
pub const TELEMETRY_CSV: &str = "telemetry.csv";
pub const POINTS_CSV: &str = "points.csv";
pub const EVENTS_CSV: &str = "events.csv";

/// **The board's health once a second** (protocol.md, "The board's health"): its load, its free
/// memory and the chip's temperature, a row a second from Start to the run's last rows. A folder
/// begun before the firmware that writes it has none, and Retry by id of one begins it with its
/// header at its first row.
pub const HEALTH_CSV: &str = "health.csv";

/// **The board's report** (protocol.md, "The report"): the run's summary and its dwells, made from
/// points.csv, config.json and events.csv by results.rs, which the results page draws.
pub const RESULTS_JSON: &str = "results.json";

/// Its two folders of recordings.
pub const AUDIO_FOLDER: &str = "audio";
pub const VIBRATION_FOLDER: &str = "vibration";

/// A file being written, renamed once whole.
pub const NEW_SUFFIX: &str = ".new";

/// README.txt's format version.
pub const FORMAT_VERSION: u32 = 1;

/// **README.txt's first line in a dry run**, so that no one takes its folder for data.
pub const DRY_RUN_FIRST_LINE: &str =
    "DRY RUN: the motor was never driven; speeds are simulated, every other reading is real";

/// What a redacted passphrase reads.
pub const HIDDEN: &str = "(hidden)";

/// **A wall-clock moment, local**: the experiment's id and its config.json's times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

// --- dating a moment ----------------------------------------------------------------------------

/// Seconds in a day.
const SECONDS_PER_DAY: i64 = 86_400;

/// The bytes of an ISO 8601 moment's date and time, `YYYY-MM-DDTHH:MM:SS`, before its zone.
const MOMENT_BYTES: usize = 19;

/// **The local time at `now_us`**, from the board's dated clock.
///
/// The wall time is the clock's `unix_ms` moved on by the microseconds since `set_time_us`; a
/// moment before the clock was set, as the boot's recovery may date, counts back the same way.
/// **Every division here rounds down, towards the past**, `div_euclid` rather than `/`: Rust's
/// `/` rounds towards zero, which would date a moment a fraction of a second before 1970, or
/// before the clock was set, to the second after it.
pub fn local_time(clock: &Clock, now_us: i64) -> LocalTime {
    let since_set_ms = (now_us - clock.set_time_us).div_euclid(1000);
    let unix_ms = clock.unix_ms + since_set_ms;
    let local_s = unix_ms.div_euclid(1000) + i64::from(clock.utc_offset_min) * 60;
    let days = local_s.div_euclid(SECONDS_PER_DAY);
    // `rem_euclid` is the remainder that goes with `div_euclid`: never negative.
    let second_of_day = local_s.rem_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    LocalTime {
        year,
        month,
        day,
        hour: (second_of_day / 3600) as u32,
        minute: (second_of_day % 3600 / 60) as u32,
        second: (second_of_day % 60) as u32,
    }
}

/// **`now_us` in ISO 8601 with its offset**, as config.json's `started` and `finished` and the
/// status line's `clock`: `2026-12-06T15:12:31+01:00`.
pub fn iso_8601(clock: &Clock, now_us: i64) -> String {
    let local = local_time(clock, now_us);
    let sign = match clock.utc_offset_min < 0 {
        true => '-',
        false => '+',
    };
    // `unsigned_abs` gives the size of the offset as a `u32`, whatever its sign: `abs` on an
    // `i32` could overflow at its most negative value, this cannot.
    let offset_min = clock.utc_offset_min.unsigned_abs();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        local.year,
        local.month,
        local.day,
        local.hour,
        local.minute,
        local.second,
        offset_min / 60,
        offset_min % 60
    )
}

/// **A moment in ISO 8601 with its offset, back to Unix milliseconds**: what [`iso_8601`] writes,
/// `2026-12-06T15:12:31+01:00`, or with `Z` for UTC, as another tool may write it; `None` for any
/// other text, and for a date or a time the calendar and the clock do not have, as a damaged file
/// may hold. The offset is taken off, so that two moments compare whatever zone each was written
/// in: `2026-12-06T15:12:31+01:00` and `2026-12-06T09:12:31-05:00` are one moment.
pub fn unix_ms_from_iso_8601(text: &str) -> Option<i64> {
    // **Bytes, not characters**: every byte of the form is ASCII, and a character beyond ASCII,
    // never one of them, then fails the test of the byte it stands on rather than being misread.
    let bytes = text.as_bytes();
    if bytes.len() < MOMENT_BYTES {
        return None;
    }
    // `split_at` cuts the slice in two at a place: the date and time, then the zone after them.
    let (moment, zone) = bytes.split_at(MOMENT_BYTES);
    let offset_min = match zone_offset_min(zone) {
        Some(offset_min) => offset_min,
        None => return None,
    };
    // `YYYY-MM-DDTHH:MM:SS`: each separator at its place, then digits between them.
    for (place, separator) in [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')] {
        if moment[place] != separator {
            return None;
        }
    }
    let mut numbers = [0i64; 6];
    let places = [(0, 4), (5, 7), (8, 10), (11, 13), (14, 16), (17, 19)];
    // `enumerate` hands out each place with its index, which is the number's in `numbers`.
    for (index, (start, end)) in places.into_iter().enumerate() {
        numbers[index] = match digits(&moment[start..end]) {
            Some(number) => number,
            None => return None,
        };
    }
    // An array pattern takes the six numbers apart into names, in order.
    let [year, month, day, hour, minute, second] = numbers;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    // **A date the calendar does not have** -- month 13, day 0, 31 November, 29 February in a
    // year that is not a leap year -- counts on into another one: dated back, the days give that
    // other date, which is how it is told apart, with no table of the months' lengths.
    let days = days_from_civil(year, month, day);
    if civil_from_days(days) != (year as i32, month as u32, day as u32) {
        return None;
    }
    let local_s = days * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second;
    // The offset is how far east of UTC the local time runs: taken off, the moment is UTC's.
    let unix_s = local_s - offset_min * 60;
    Some(unix_s * 1000)
}

/// **The zone after an ISO 8601 moment, in minutes east of UTC**: `Z` is 0, `+01:00` 60,
/// `-05:00` −300; `None` for anything else.
fn zone_offset_min(zone: &[u8]) -> Option<i64> {
    // **Slice patterns** take a slice apart by its places: `[b'Z']` is exactly one byte, a `Z`;
    // the second names each of six bytes, the colon's place written as the byte it must be.
    let (sign, hours, minutes) = match zone {
        [b'Z'] => return Some(0),
        [sign, hour_tens, hour_ones, b':', minute_tens, minute_ones] => (
            *sign,
            digits(&[*hour_tens, *hour_ones]),
            digits(&[*minute_tens, *minute_ones]),
        ),
        _ => return None,
    };
    let offset_min = match (hours, minutes) {
        (Some(hours), Some(minutes)) if minutes <= 59 => hours * 60 + minutes,
        _ => return None,
    };
    match sign {
        b'+' => Some(offset_min),
        b'-' => Some(-offset_min),
        _ => None,
    }
}

/// **ASCII digits as a whole number**; `None` for no digit or any other byte, a sign included,
/// which `str::parse` would take.
fn digits(bytes: &[u8]) -> Option<i64> {
    if bytes.is_empty() {
        return None;
    }
    let mut number: i64 = 0;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        // `byte - b'0'` is the digit's value: the ASCII digits are ten bytes in a row.
        number = number * 10 + i64::from(byte - b'0');
    }
    Some(number)
}

/// **Days since 1970-01-01 to a civil date**, (year, month, day): Howard Hinnant's
/// `civil_from_days` ("chrono-Compatible Low-Level Date Algorithms", public domain). It counts
/// each year from March, so that the leap day is the last day of the year and no month needs a
/// case of its own, and it works in eras of 400 years, 146,097 days, after which the Gregorian
/// calendar repeats exactly.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    // Days from 0000-03-01, the start of an era, to 1970-01-01.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    // The leap years' extra days taken out, so that 365 divides what is left.
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months from March, 0 to 11: 153 days make five months of 31, 30, 31, 30, 31.
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = match month_from_march < 10 {
        true => month_from_march + 3,
        false => month_from_march - 9,
    };
    // January and February belong to the year that began the March before.
    let year = year_of_era
        + era * 400
        + match month <= 2 {
            true => 1,
            false => 0,
        };
    (year as i32, month as u32, day as u32)
}

/// **A civil date to days since 1970-01-01**: Howard Hinnant's `days_from_civil`, the inverse of
/// [`civil_from_days`], from the same paper. The year is counted from March here too, so that
/// February's leap day falls at its end, and the days before an era's year are its years' 365
/// each, with a leap day every 4 years but not every 100.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // January and February belong to the year that began the March before.
    let year = match month <= 2 {
        true => year - 1,
        false => year,
    };
    // `div_euclid` and `rem_euclid` round towards the past, so a year before 0 is in the era
    // before, as in `civil_from_days`.
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    // Months from March, 0 to 11: 153 days make five months of 31, 30, 31, 30, 31.
    let month_from_march = match month > 2 {
        true => month - 3,
        false => month + 9,
    };
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    // Days from 0000-03-01, the start of an era, to 1970-01-01, taken off.
    era * 146_097 + day_of_era - 719_468
}

// --- names ----------------------------------------------------------------------------------------

/// The word between the time and the name in a dry run's id.
const DRY_MARK: &str = "dry";

/// **An experiment's id**: `<YYYY-MM-DD>_<HHMM>_<name>`, or `<YYYY-MM-DD>_<HHMM>_dry_<name>` for
/// a dry run: `2026-12-06_1510_p08a`. The mark sits in the id itself, so that a dry run's folder
/// cannot be taken for data wherever it is copied; draft.rs refuses a name that begins with it.
pub fn experiment_id(local: &LocalTime, name: &str, dry_run: bool) -> String {
    let started = format!(
        "{:04}-{:02}-{:02}_{:02}{:02}",
        local.year, local.month, local.day, local.hour, local.minute
    );
    match dry_run {
        true => format!("{started}_{DRY_MARK}_{name}"),
        false => format!("{started}_{name}"),
    }
}

/// An experiment's folder: `experiments/<id>`.
pub fn folder(id: &str) -> String {
    format!("{FOLDER}/{id}")
}

/// **Whether `text` has the shape of an experiment's id**: its date and time, then its name --
/// `<YYYY-MM-DD>_<HHMM>_<name>`, or `<YYYY-MM-DD>_<HHMM>_dry_<name>` for a dry run, the name by
/// draft.rs's rule ([`is_name`]). The one test of an id the board is given: a base `set` names,
/// and the experiment `report id=` names. Such a text holds no `/`, no `.` and nothing outside
/// ASCII, so a folder named by it is always one of `experiments/`'s own, never a path that leads
/// elsewhere.
pub fn is_experiment_id(text: &str) -> bool {
    // `b"..."` is a byte string, the same characters as bytes; `d` stands for any digit.
    const DATE_AND_TIME: &[u8] = b"dddd-dd-dd_dddd_";
    let bytes = text.as_bytes();
    if bytes.len() <= DATE_AND_TIME.len() {
        return false;
    }
    // `zip` walks the two sequences side by side, a pair at a time, and stops at the shorter:
    // the pattern's sixteen bytes.
    for (&byte, &expected) in bytes.iter().zip(DATE_AND_TIME.iter()) {
        let fits = match expected {
            b'd' => byte.is_ascii_digit(),
            other => byte == other,
        };
        if !fits {
            return false;
        }
    }
    // The first sixteen bytes are ASCII, so the name starts on a character's boundary.
    let name = &text[DATE_AND_TIME.len()..];
    if is_name(name) {
        return true;
    }
    // A dry run's name may reach 40 characters after its `dry_`.
    match name.strip_prefix("dry_") {
        Some(dry_name) => is_name(dry_name),
        None => false,
    }
}

/// **A dwell's name before its position**: `sweep2_down_07`, and from the sweep's first retry
/// `sweep2_retry1_down_07`: attempt 1 keeps protocol.md's names, attempt k + 1 is
/// retry k, so a retried sweep never writes over the stopped attempt's files, which hold the
/// stop's sound. The point's place takes two digits, as a leg has at most 60 points.
fn dwell_stem(point: &Point) -> String {
    let retry = match point.attempt {
        0 | 1 => String::new(),
        attempt => format!("_retry{}", attempt - 1),
    };
    format!(
        "sweep{}{retry}_{}_{:02}",
        point.sweep,
        point.leg.word(),
        point.index
    )
}

/// **A microphone's file for a window**, inside the experiment's folder:
/// `audio/sweep2_down_07_plane.wav`, `audio/sweep2_retry1_down_07_plane.wav` from the first retry,
/// `audio/silence_bottom.wav`, `audio/silence_after_bottom.wav`; `None` for a zero, which records
/// nothing. The silence after's names are its own, never the silence's: the journal removes a
/// file of the name it writes before it renames the new one onto it.
pub fn audio_path(kind: &WindowKind, position: Position) -> Option<String> {
    match kind {
        WindowKind::Silence => Some(format!("{AUDIO_FOLDER}/silence_{}.wav", position.word())),
        WindowKind::SilenceAfter => Some(format!(
            "{AUDIO_FOLDER}/silence_after_{}.wav",
            position.word()
        )),
        WindowKind::Dwell(point) => Some(format!(
            "{AUDIO_FOLDER}/{}_{}.wav",
            dwell_stem(point),
            position.word()
        )),
        WindowKind::ZeroBefore { .. }
        | WindowKind::ZeroTurn { .. }
        | WindowKind::ZeroAfter { .. } => None,
    }
}

/// **The vibration sensor's file for a window**: `vibration/sweep2_down_07.wav`, with `_retry<k>`
/// as the audio's, `vibration/silence.wav`, `vibration/silence_after.wav`; `None` for a zero.
pub fn vibration_path(kind: &WindowKind) -> Option<String> {
    match kind {
        WindowKind::Silence => Some(format!("{VIBRATION_FOLDER}/silence.wav")),
        WindowKind::SilenceAfter => Some(format!("{VIBRATION_FOLDER}/silence_after.wav")),
        WindowKind::Dwell(point) => Some(format!("{VIBRATION_FOLDER}/{}.wav", dwell_stem(point))),
        WindowKind::ZeroBefore { .. }
        | WindowKind::ZeroTurn { .. }
        | WindowKind::ZeroAfter { .. } => None,
    }
}

// --- README.txt -----------------------------------------------------------------------------------

/// README.txt's lines are at most this wide, so that it reads in any terminal.
const README_WIDTH: usize = 100;

/// A 24-bit sample is three bytes, which makes a microphone's 144,000 bytes a second 48,000
/// samples (protocol.md, "Audio").
const AUDIO_SAMPLE_BYTES: u64 = 3;

/// **README.txt**: the folder's layout, each CSV file's columns with their units from record.rs's
/// tables, the format version; a dry run's opens with [`DRY_RUN_FIRST_LINE`].
///
/// The columns are listed from the very tables the files are printed from -- [`Telemetry::KEYS`],
/// [`PointsRow::COLUMNS`], [`IndexRow::COLUMNS`] and [`EventsRow::COLUMNS`] -- in their order,
/// each with its meaning from this file, so README.txt cannot list a column the files lack or
/// miss one they have. The example names are made by [`audio_path`] and [`vibration_path`].
pub fn readme(id: &str, dry_run: bool) -> String {
    let mut out = String::new();
    if dry_run {
        out.push_str(DRY_RUN_FIRST_LINE);
        out.push('\n');
    }
    out.push_str(&format!(
        "propeller_prober experiment {id}, format version {FORMAT_VERSION}\n\n"
    ));
    paragraph(
        &mut out,
        "This folder is one experiment of the propeller_prober test stand: a propeller, or the \
         motor alone in a baseline, measured at each point of its sweeps. Every file is in an \
         open format any tool reads offline: uncompressed PCM WAV; CSV, JSON and text in plain \
         ASCII, C locale (a point for decimals, no thousands separators), LF line ends. Times are \
         microseconds since the board's boot, which config.json's clock dates: the board's \
         microsecond set_time_us was the wall time unix_ms, in milliseconds since 1970 UTC, \
         utc_offset_min minutes east of UTC. An experiment resumed after a reset goes on in a new \
         boot, which an entry of config.json's resumptions dates the same way, from the sweep and \
         attempt it names on: a row belongs to the last resumption at or before its sweep and \
         attempt, the silence counting as sweep 0, attempt 0, and the silence after as the sweep \
         after the last, attempt 0. doc/protocol.md in the propeller_prober repository specifies \
         every file.",
    );

    out.push_str("Files\n");
    let audio = format!("{AUDIO_FOLDER}/");
    let vibration = format!("{VIBRATION_FOLDER}/");
    let files = [
        (README_TXT, "this file"),
        (
            CONFIG_JSON,
            "the device's keys with the values the experiment ran with, then its own: its id, \
             kind, state, clock, resumptions, supply, propeller, sweep, vibration, progress, stops \
             and the sensors found at its start",
        ),
        (TELEMETRY_CSV, "every telemetry line"),
        (
            POINTS_CSV,
            "one row per dwell, per zero and for each silence: the board's means and levels",
        ),
        (
            INDEX_CSV,
            "one row per recorded file, added once the file is whole",
        ),
        (
            EVENTS_CSV,
            "commands with their clients, replies, stops, warnings, events and notes",
        ),
        (
            HEALTH_CSV,
            "the board's health once a second: its load, its free memory and the chip's \
             temperature",
        ),
        (
            audio.as_str(),
            "one WAV file per dwell and microphone, and each silence's",
        ),
        (
            vibration.as_str(),
            "one WAV file per dwell, and each silence's; none without the vibration sensor",
        ),
        (
            RESULTS_JSON,
            "the report's numbers: written when the experiment ends, and again by the console's \
             report id=<id>",
        ),
    ];
    table(&mut out, &files);

    recordings(&mut out);

    out.push_str("CSV files\n");
    paragraph(
        &mut out,
        "A header row whose names carry their units, commas between cells, an empty cell for no \
         value, a cell in double quotes when it holds a comma, a quote or a line end, each quote \
         in it doubled (RFC 4180).",
    );
    columns(
        &mut out,
        "telemetry.csv: every telemetry line, its keys the header in the line's order, a value \
         the line prints as - an empty cell.",
        &Telemetry::KEYS,
        telemetry_column,
    );
    columns(
        &mut out,
        "points.csv: one row per dwell, per zero and for each silence, as each window ends; every \
         mean over its window, reckoned from the last zero before it.",
        &PointsRow::COLUMNS,
        points_column,
    );
    columns(
        &mut out,
        "index.csv: one row per recorded file, once the file is whole.",
        &IndexRow::COLUMNS,
        index_column,
    );
    columns(
        &mut out,
        "events.csv: one row per command a client sent and per line the board sent, but the \
         telemetry, status, item, check, file_data, file_end, average, recorded, saved and dwell \
         lines, whose content the other files hold, and the heartbeat command.",
        &EventsRow::COLUMNS,
        events_column,
    );
    columns(
        &mut out,
        "health.csv: one row a second from Start to the run's last rows, the board's health; the \
         status line ends with the same values, under the same names.",
        &HealthRow::COLUMNS,
        health_column,
    );
    out
}

/// README.txt's part on the recordings: their names, from the functions that make them, and
/// their formats.
fn recordings(out: &mut String) {
    // A dwell of protocol.md's example names, and its first retry: sweep 2, the down leg's
    // seventh point, the plane microphone.
    let point = Point {
        sweep: 2,
        attempt: 1,
        leg: Leg::Down,
        index: 7,
        target_rpm: 0.0,
    };
    let retried = Point {
        attempt: 2,
        ..point
    };
    // A dwell and the silences always have names; `name_of` only takes them out of their
    // `Option`.
    let dwell = name_of(audio_path(&WindowKind::Dwell(point), Position::Plane));
    let retry = name_of(audio_path(&WindowKind::Dwell(retried), Position::Plane));
    let silence = name_of(audio_path(&WindowKind::Silence, Position::Bottom));
    let silence_after = name_of(audio_path(&WindowKind::SilenceAfter, Position::Bottom));
    let vibration = name_of(vibration_path(&WindowKind::Dwell(point)));
    let vibration_silence = name_of(vibration_path(&WindowKind::Silence));
    let vibration_silence_after = name_of(vibration_path(&WindowKind::SilenceAfter));

    out.push_str("Recordings\n");
    paragraph(
        out,
        &format!(
            "A dwell's audio file is {AUDIO_FOLDER}/sweep<n>_<leg>_<nn>_<position>.wav: the \
             sweep from 1, its leg, up or down, the point's place in the leg from 01, and the \
             microphone, top, plane or bottom, such as {dwell}. A sweep run again after a stop \
             keeps the stopped attempt's files and names its k-th retry's with _retry<k> after \
             the sweep, such as {retry}. The silence's is {AUDIO_FOLDER}/silence_<position>.wav, \
             such as {silence}, and the silence after's, recorded once the last sweep is done, \
             {AUDIO_FOLDER}/silence_after_<position>.wav, such as {silence_after}. The vibration \
             sensor's files are named as the audio's without the position: {vibration}, \
             {vibration_silence}, {vibration_silence_after}."
        ),
    );
    paragraph(
        out,
        &format!(
            "Audio: mono, 24-bit PCM at {} samples a second, after a header of exactly {} bytes, \
             its fmt chunk then a padding chunk, so that the samples start on a sector.",
            AUDIO_BYTES_PER_SECOND / AUDIO_SAMPLE_BYTES,
            WAV_HEADER_BYTES
        ),
    );
    paragraph(
        out,
        &format!(
            "Vibration: 4 channels of 16-bit PCM, x, y and z in the stand's axes, which \
             config.json's stand.vibration_axes gives, at config.json's vibration_scale counts \
             per g, then the sample counter's low 16 bits, so that each file shows its own gaps; \
             after a {WAV_HEADER_BYTES}-byte header like the audio's whose rate is the window's \
             measured rate rounded to 1 Hz, which points.csv's vibration_rate_hz has exact."
        ),
    );
}

/// A recording's name for README.txt.
fn name_of(path: Option<String>) -> String {
    match path {
        Some(path) => path,
        None => String::new(),
    }
}

/// A paragraph, wrapped, then an empty line.
fn paragraph(out: &mut String, text: &str) {
    wrapped(out, "", 0, text);
    out.push('\n');
}

/// **Two columns**, a name and its meaning, the meanings aligned and wrapped under each other,
/// then an empty line.
fn table(out: &mut String, rows: &[(&str, &str)]) {
    let mut widest = 0;
    for (name, _) in rows {
        widest = widest.max(name.len());
    }
    for (name, meaning) in rows {
        // `{name:<widest$}` pads the name with spaces to `widest` characters, on the right.
        let first = format!("  {name:<widest$}  ");
        wrapped(out, &first, first.len(), meaning);
    }
    out.push('\n');
}

/// **A CSV file's columns**: what the file holds, then each column of `names` in its order,
/// with its meaning from `meaning_of`.
///
/// `meaning_of` is a *function pointer*: one of the `*_column` functions below, passed in as a
/// value and called for each name, so that one function lays out all four files.
fn columns(
    out: &mut String,
    about: &str,
    names: &[&str],
    meaning_of: fn(&str) -> Option<&'static str>,
) {
    wrapped(out, "", 0, about);
    let mut rows = Vec::new();
    for &name in names {
        let meaning = match meaning_of(name) {
            Some(meaning) => meaning,
            // A column added to record.rs's table and not described here: said in the file,
            // and failed by tests/files.rs.
            None => "(not described)",
        };
        rows.push((name, meaning));
    }
    table(out, &rows);
}

/// **`text` wrapped to [`README_WIDTH`]**: its first line after `first`, the next ones indented
/// by `indent` spaces, words never split.
fn wrapped(out: &mut String, first: &str, indent: usize, text: &str) {
    let mut line = first.to_string();
    let mut words_on_line = 0;
    // `split_whitespace` walks the words between any run of spaces or line ends.
    for word in text.split_whitespace() {
        if words_on_line > 0 && line.len() + 1 + word.len() > README_WIDTH {
            out.push_str(&line);
            out.push('\n');
            line = " ".repeat(indent);
            words_on_line = 0;
        }
        if words_on_line > 0 {
            line.push(' ');
        }
        line.push_str(word);
        words_on_line += 1;
    }
    out.push_str(&line);
    out.push('\n');
}

/// **telemetry.csv's columns**, the telemetry line's keys (protocol.md, "Telemetry and status
/// lines").
fn telemetry_column(name: &str) -> Option<&'static str> {
    let meaning = match name {
        "sequence" => "counted every line, shown or not: a gap is a dropped line",
        "time_us" => "when the line closed",
        "state" => "the motor's state: idle, arming, armed, run or stopped",
        "target_rpm" => "the speed loop's target, in RPM, whole; empty while the loop is off",
        "set_point_rpm" => {
            "the target through the ramps, in RPM, whole; 0 while the motor spins up from rest"
        }
        "throttle" => "the throttle, in DShot steps from 0 to 1999",
        "good_replies" => "the ESC's good replies in the line's period",
        "bad_replies" => "its failed replies in the period",
        "electrical_rpm" => {
            "the mean electrical RPM of the good replies that carry a speed: the shaft's RPM times \
             config.json's pole_pairs"
        }
        "cell_time_us" => "when the HX711's sample was ready; each sample is in one line only",
        "cell_raw" => "the sample, the HX711's 24-bit count",
        "ina226_time_us" => "when the INA226's result was ready",
        "ina226_bus_raw" => "its bus voltage register, the supply's voltage: 1.25 mV a step",
        "ina226_shunt_raw" => {
            "its shunt voltage register, signed, 2.5 microvolts a step: the current times \
             shunt_milliohm"
        }
        "esc_time_us" => "when the ESC's telemetry packet arrived",
        "esc_temperature_c" => "its temperature, in degrees Celsius",
        "esc_voltage_mv" => {
            "always empty: the ESC's own voltage is not a measurement; the INA226's is"
        }
        "esc_current_ma" => {
            "always empty: the ESC's own current is not a measurement; the INA226's is"
        }
        "wake_pa" => "the SDP810's mean over the line's period, before its zero line, in Pa",
        "vibration_mg" => "the three axes' combined RMS over the period, each less its mean, in mg",
        "recording" => {
            "the recording in progress, counted from 1, the silence the first, the silence after \
             the last; empty outside one"
        }
        "flags" => {
            "the line's flags, separated by commas: the cell in double quotes when there are two \
             or more"
        }
        _ => return None,
    };
    Some(meaning)
}

/// **points.csv's columns** (protocol.md, "The CSV files"; the `attempt` column proposed beside
/// them; each mean against the last zero, the straight line between zeros left to the
/// analyzer).
fn points_column(name: &str) -> Option<&'static str> {
    let meaning = match name {
        "sweep" => "the sweep, from 1; empty for the silences",
        "attempt" => "the sweep's attempt, from 1: a sweep run again after a stop is the next",
        "leg" => "up or down; empty for a zero and the silences",
        "index" => "the point's place in its leg, from 1",
        "kind" => "dwell, silence, zero_before, zero_turn, zero_after or silence_after",
        "target_rpm" => "the point's target, in RPM",
        "start_us" => "when the window opened",
        "end_us" => "when it closed: a moment counts from start_us up to, and not at, end_us",
        "samples" => "the HX711's samples in the window",
        "flags" => {
            "separated by semicolons: unsettled, aborted, throttle_limited, in_range, near_power, \
             zero_drift, card_error, room_changed on the silence after's row when the two \
             silences are more than 3 dB apart at a microphone, and dry_run on every row of a dry \
             run"
        }
        "thrust_g" => "thrust from the last zero, in g, to six significant digits",
        "cell_mean" => "the HX711's mean count, to 0.1 count",
        "cell_deviation" => "its standard deviation, in counts",
        "rpm" => {
            "the mean speed, weighted by the ESC's good replies, in RPM; the simulated motor's in \
             a dry run"
        }
        "supply_v" => "the mean supply voltage, in V",
        "current_a" => "the mean current, in A",
        "power_w" => "the mean of the voltage times the current, in W",
        "power_less_idle_w" => "the same less the voltage times the last zero's idle current, in W",
        "sound_top_dba" => "the top microphone's A-weighted level less its offset, in dB, to 0.001",
        "sound_plane_dba" => "the plane microphone's",
        "sound_bottom_dba" => "the bottom microphone's",
        "wake_pa" => {
            "the wake's pressure less the last zero's, in Pa, to 0.001; for a zero and the \
             silences, the mean as read"
        }
        "wake_deviation_pa" => "the standard deviation of the lines' wake_pa in the window, in Pa",
        "vibration_x_mg" => "the x axis's RMS less its mean, in the stand's axes, in mg, to 0.001",
        "vibration_y_mg" => "the y axis's",
        "vibration_z_mg" => "the z axis's",
        "vibration_rate_hz" => "the vibration sensor's measured rate, in Hz, to 0.001",
        "vibration_lost" => "the vibration samples lost in the window, 0 expected",
        "room_pressure_pa" => "the room's pressure, the mean of once-a-second reads, in Pa, to 0.1",
        "room_temperature_c" => {
            "the room's temperature, the SHT45's plus config.json's \
             calibration.room_temperature_offset_c, or while the SHT45 gave nothing the BMP280's \
             plus calibration.bmp280_temperature_offset_c, in degrees Celsius, to 0.01"
        }
        "room_humidity_percent" => {
            "the room's relative humidity, the SHT45's at the room's temperature, in percent, to 0.01"
        }
        "esc_temperature_c" => {
            "the ESC's temperature, the mean of its packets, in degrees Celsius, to 0.1"
        }
        "watch_thrust" => {
            "the thrust rule's largest excursion at the point, signed, as a share of its band: 1 \
             is the band's edge, where the rule fires"
        }
        "watch_power" => "the power rule's",
        "watch_sound" => "the sound rule's",
        "watch_speed" => "the speed rule's",
        "watch_vibration" => "the vibration rule's, read as watch_thrust's: its highest axis",
        // Each room sensor's own reading, before any offset: the three sit among the electronics
        // and read their warmth, which the offset takes out of the room's columns alone.
        "sht45_temperature_c" => {
            "the SHT45's own temperature, before the offset, the mean of once-a-second reads, in \
             degrees Celsius, to 0.01; empty without the SHT45"
        }
        "sht45_humidity_percent" => {
            "the SHT45's own relative humidity, at its own temperature, in percent, to 0.01"
        }
        "bmp280_temperature_c" => {
            "the BMP280's own temperature, its die's, the mean of once-a-second reads, in degrees \
             Celsius, to 0.01; empty without the BMP280"
        }
        "aht20_temperature_c" => {
            "the AHT20's temperature, the mean of its measurements, one every 2 s, in degrees \
             Celsius, to 0.01; empty without a reading in the window that its self-test passed; \
             never the room's"
        }
        "aht20_humidity_percent" => "the AHT20's relative humidity, in percent, to 0.01",
        // Each room sensor's reading made the room's with its own offset, as the board makes it,
        // so that the three can be set against the room's and against a reference thermometer
        // with nothing added after.
        "sht45_room_temperature_c" => {
            "the SHT45's temperature made the room's, its own plus config.json's \
             calibration.room_temperature_offset_c, the mean of once-a-second reads, in degrees \
             Celsius, to 0.01; empty without the SHT45"
        }
        "sht45_room_humidity_percent" => {
            "the SHT45's relative humidity moved to that temperature, in percent, to 0.01"
        }
        "bmp280_room_temperature_c" => {
            "the BMP280's temperature made the room's, its own plus \
             calibration.bmp280_temperature_offset_c, in degrees Celsius, to 0.01; empty without \
             the BMP280"
        }
        "aht20_room_temperature_c" => {
            "the AHT20's temperature made the room's, its own plus \
             calibration.aht20_temperature_offset_c, in degrees Celsius, to 0.01; never the room's"
        }
        "aht20_room_humidity_percent" => {
            "the AHT20's relative humidity moved to that temperature, in percent, to 0.01"
        }
        _ => return None,
    };
    Some(meaning)
}

/// **index.csv's columns** (protocol.md, "Data files"; the `attempt` column proposed beside
/// them).
fn index_column(name: &str) -> Option<&'static str> {
    let meaning = match name {
        "file" => "the file's path in this folder",
        "sweep" => "the sweep, from 1; empty for the silences",
        "attempt" => "the sweep's attempt, from 1",
        "leg" => "up or down; empty for the silences",
        "point" => "the point's place in its leg, from 1",
        "microphone" => "top, plane or bottom; vibration for the vibration sensor's file",
        "target_rpm" => "the point's target, in RPM",
        "rpm" => "the window's mean speed, in RPM",
        "start_us" => "when the window opened",
        "end_us" => "when it closed",
        _ => return None,
    };
    Some(meaning)
}

/// **events.csv's columns** (protocol.md, "The CSV files"; record.rs says which line becomes
/// which row).
fn events_column(name: &str) -> Option<&'static str> {
    let meaning = match name {
        "time_us" => "the line's own time_us when it has one, else when it was sent",
        "client" => {
            "the client that sent the command or got the reply, such as usb or browser1; empty \
             for the board's own lines"
        }
        "kind" => "command, reply, boot, stop, warning, event, note, clock, client or card",
        "text" => "the line as it was, any passphrase hidden",
        _ => return None,
    };
    Some(meaning)
}

/// **health.csv's columns** (protocol.md, "The board's health").
fn health_column(name: &str) -> Option<&'static str> {
    let meaning = match name {
        "time_us" => {
            "when the values were read: the moment the main loop's core's idle task's counter \
             was read"
        }
        "cpu_percent" => {
            "the busier core's load, the greater of cpu0_percent and cpu1_percent, in percent, \
             to 0.1; empty when either is"
        }
        "internal_free_kb" => "the internal RAM free, in KB of 1,024 bytes",
        "internal_min_kb" => {
            "the least internal RAM free since boot, or since the last memory command=reset \
             before the run, each internal heap's own low-water mark summed, which can be less \
             than was ever free at one moment, in KB"
        }
        "psram_free_kb" => "the PSRAM free, in KB; empty without PSRAM",
        "chip_c" => {
            "the chip's own temperature sensor, in degrees Celsius, in the driver's whole-degree \
             steps less its calibration's tenths, printed to 0.1; empty without the sensor"
        }
        "cpu0_percent" | "cpu1_percent" => {
            "the share of the time since the reading before, a second, that core 0, the \
             system's, or core 1, the measurement's, did not spend in its FreeRTOS idle task, in \
             percent, to 0.1; empty in the first second after boot, and for a second whose two \
             readings disagree"
        }
        _ => return None,
    };
    Some(meaning)
}

// --- the rules every file follows ---------------------------------------------------------------

/// **A CSV cell** (RFC 4180): as it is, or in double quotes, each quote doubled, when it holds a
/// comma, a quote or a line end.
pub fn csv_field(text: &str) -> String {
    let mut needs_quotes = false;
    for character in text.chars() {
        match character {
            ',' | '"' | '\n' | '\r' => needs_quotes = true,
            _ => {}
        }
    }
    if !needs_quotes {
        return text.to_string();
    }
    let mut cell = String::with_capacity(text.len() + 2);
    cell.push('"');
    for character in text.chars() {
        // A quote inside a quoted cell is written twice, which is how a reader tells it from the
        // quote that ends the cell.
        if character == '"' {
            cell.push('"');
        }
        cell.push(character);
    }
    cell.push('"');
    cell
}

/// The key whose value never lands in a file.
const PASSPHRASE_KEY: &str = "passphrase=";

/// **A line with any `passphrase=` value replaced by [`HIDDEN`].**
///
/// A value runs to the next space or line end, as a passphrase is printable ASCII without spaces
/// (protocol.md, "Transport"). The key is found wherever it stands and however it is capitalised
/// -- a field of `wifi set`, a word inside a note's text, `Passphrase=` mistyped, which the board
/// refuses but which events.csv would still get as a command -- since hiding a word too many
/// costs nothing and a passphrase on the card is the one thing this must never let through.
pub fn redact(line: &str) -> String {
    // The search runs on a copy in lower case. `to_ascii_lowercase` changes only the ASCII
    // letters, each one byte, so every byte index in the copy is the same byte in the line.
    let lower = line.to_ascii_lowercase();
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    // How much of the line is copied to `out` so far, in bytes.
    let mut copied = 0;
    // `while let` runs the loop for as long as the search finds another key after what is
    // copied, and ends it at the first `None`.
    while let Some(offset) = lower[copied..].find(PASSPHRASE_KEY) {
        let value_start = copied + offset + PASSPHRASE_KEY.len();
        let mut value_end = value_start;
        while value_end < bytes.len() && !bytes[value_end].is_ascii_whitespace() {
            value_end += 1;
        }
        out.push_str(&line[copied..value_start]);
        out.push_str(HIDDEN);
        copied = value_end;
    }
    out.push_str(&line[copied..]);
    out
}

/// **How much of a file is whole lines**: the length up to and with its last LF, the length to
/// cut it back to at boot; 0 when it holds no LF.
///
/// A row cut short by a reset is the only thing lost: every row before it ended with its LF
/// (protocol.md, "After a stop or a reset": "its files cut back to their last complete line").
pub fn whole_lines(bytes: &[u8]) -> usize {
    let mut length = bytes.len();
    while length > 0 {
        if bytes[length - 1] == b'\n' {
            return length;
        }
        length -= 1;
    }
    0
}
