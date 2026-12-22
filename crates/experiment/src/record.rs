//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The lines and the rows, printed**: the telemetry line and its telemetry.csv row, the
//! points.csv, index.csv and events.csv rows, the `dwell` line, the status line's experiment
//! fields, and the board's health, the status line's last fields and its health.csv row
//! (protocol.md, "Telemetry and status lines", "The CSV files", "The board's health", "Other
//! lines").
//!
//! **One record, two prints.** A [`Telemetry`] record prints as the line, `key=value` fields with
//! `-` for no value, and as a CSV row whose header is the same keys in the same order, `-` an
//! empty cell: the line and the file cannot disagree. Every CSV file here has a header row whose
//! names carry their units, commas between cells, a cell quoted by RFC 4180 when it holds a comma
//! or a quote ([`files::csv_field`](crate::files::csv_field)), plain ASCII, LF line ends. So the
//! telemetry line's flags, separated by commas, are one quoted cell in telemetry.csv, the same
//! words as in the line; points.csv separates its flags by `;` instead, as protocol.md says.
//!
//! **Each value is worked out once**, as an `Option<String>`: `None` when there is no value. The
//! line prints `None` as `-` and the CSV row as an empty cell, so the two prints read the same
//! answer. A number that is not finite -- a defect upstream -- prints as no value, so no line or
//! file ever holds `NaN` or `inf`, which no reader of them expects.
//!
//! **The columns' order is fixed here**, protocol.md's, with an `attempt` column after `sweep` in
//! points.csv and index.csv, proposed beside them, which tells a retried sweep's rows from the
//! stopped attempt's; README.txt lists them from these tables.
//! The types are defined in types.rs, where every module sees them; this file adds their printing
//! with `impl` blocks, which Rust allows in any module of the crate that defines the type.
//!
//! Precision (protocol.md, "The CSV files"): means to six significant digits
//! ([`window::six_significant_digits`](crate::window::six_significant_digits)), but the cell's
//! mean count to 0.1 count; sound levels, the wake and vibration to 0.001; the room's pressure to
//! 0.1 Pa, its temperature and humidity to 0.01; the ESC's temperature to 0.1 °C; the watch's
//! shares of their bands to 0.001. The
//! `dwell` line prints what its points.csv row holds, the same text, but its speed, which
//! protocol.md gives as a whole number.

use crate::files::{csv_field, redact};
use crate::types::{
    DwellLine, EventsRow, EventsRowKind, Flags, HealthRow, IndexRow, PointsRow, RunStatus,
    Telemetry, WindowKind,
};
use crate::window::six_significant_digits;

// --- how a value prints -------------------------------------------------------------------------

/// No value, in a line (protocol.md, "Transport", the Lines row).
const NO_VALUE: &str = "-";

/// The telemetry line's `wake_pa`, in Pa to 0.001, and points.csv's sound levels, wake and
/// vibration, each to 0.001.
const THOUSANDTHS: usize = 3;

/// The telemetry line's `vibration_mg`, in mg to 0.1, and points.csv's room pressure, in Pa to
/// 0.1, ESC temperature, in °C to 0.1, and the cell's mean count, to 0.1 count.
const TENTHS: usize = 1;

/// points.csv's room temperature and humidity, to 0.01.
const HUNDREDTHS: usize = 2;

/// **An integer, or no value.** `T: ToString` is a *trait bound*: the function takes any type
/// that can print itself, as every integer type does, so one function serves the `u8`, `u16`,
/// `i16`, `u32`, `i32` and `i64` fields alike.
fn integer<T: ToString>(value: Option<T>) -> Option<String> {
    match value {
        Some(value) => Some(value.to_string()),
        None => None,
    }
}

/// **A number to `places` decimals**: `21.550` for a wake of 21.55 Pa to 0.001.
fn decimals(value: Option<f64>, places: usize) -> Option<String> {
    match value {
        // `{value:.places$}` takes the count of decimals from the variable `places`.
        Some(value) if value.is_finite() => Some(format!("{value:.places$}")),
        _ => None,
    }
}

/// **A speed or a target to the whole RPM**, as the lines print them: rounded half away from
/// zero, as the firmware's `round()` does, never `-0`.
fn whole(value: Option<f64>) -> Option<String> {
    match value {
        // `as i64` turns the rounded value into an integer, which prints without decimals.
        Some(value) if value.is_finite() => Some((value.round() as i64).to_string()),
        _ => None,
    }
}

/// **A mean to six significant digits**, by window.rs's rule (protocol.md, "The CSV files").
fn significant(value: Option<f64>) -> Option<String> {
    match value {
        Some(value) if value.is_finite() => Some(six_significant_digits(value)),
        _ => None,
    }
}

/// **A point's target as it was set**: the shortest text that reads back as the same number,
/// `3000` or `13500`, so points.csv and index.csv name a target exactly as the plan made it.
fn target(value: f32) -> Option<String> {
    match value.is_finite() {
        true => Some(format!("{value}")),
        false => None,
    }
}

/// An `f32` field widened to `f64`, which is exact: every `f32` is an `f64` too.
fn widen(value: Option<f32>) -> Option<f64> {
    match value {
        Some(value) => Some(f64::from(value)),
        None => None,
    }
}

/// **Flags, `separator` between them**; no value for none, which a line prints `-` (protocol.md,
/// the flags row) and a CSV file leaves empty.
fn flag_words(flags: Flags, separator: &str) -> Option<String> {
    match flags.is_empty() {
        true => None,
        false => Some(flags.words(separator)),
    }
}

/// **A dwell's leg, place and target**, as points.csv and index.csv print them; no value for each
/// of a zero and the silences, which have no point. A tuple of three answers is one value made of
/// three, taken apart where it is used: `let (leg, index, target) = point_cells(..)`.
fn point_cells(kind: &WindowKind) -> (Option<String>, Option<String>, Option<String>) {
    match kind.point() {
        Some(point) => (
            Some(point.leg.word().to_string()),
            Some(point.index.to_string()),
            target(point.target_rpm),
        ),
        None => (None, None, None),
    }
}

/// **A line's fields**: `key=value` for each, separated by single spaces, `-` for no value.
fn fields(keys: &[&str], values: &[Option<String>]) -> String {
    let mut out = String::new();
    // `zip` walks two lists side by side, giving each key with its value; it stops at the
    // shorter, and the tables here are of one length.
    for (key, value) in keys.iter().zip(values) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(key);
        out.push('=');
        match value {
            Some(text) => out.push_str(text),
            None => out.push_str(NO_VALUE),
        }
    }
    out
}

/// **A whole line**: its name, then its fields.
fn line(name: &str, keys: &[&str], values: &[Option<String>]) -> String {
    format!("{name} {}", fields(keys, values))
}

/// **A CSV row**: each value through RFC 4180's quoting, an empty cell for no value, commas
/// between the cells, no line end.
fn csv_row(values: &[Option<String>]) -> String {
    let mut out = String::new();
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        if let Some(text) = value {
            out.push_str(&csv_field(text));
        }
    }
    out
}

/// **A CSV header**: the names, separated by commas.
fn csv_header(names: &[&str]) -> String {
    names.join(",")
}

/// **A CSV file's header with its line end, in one block of its exact length**, as the board writes
/// it at Start and in a folder that has none (the firmware's journal.rs). `format!("{header}\n")`
/// would build its copy from nothing, growing it to the header's length and then, for the line
/// end, to twice that, both blocks held for a moment beside the header itself: some 2 KB of
/// internal RAM at the peak for points.csv's 47 columns. `with_capacity` asks for the header's
/// length and one byte more, once, and the two pushes fit in it.
pub fn header_line(header: &str) -> String {
    let mut line = String::with_capacity(header.len() + 1);
    line.push_str(header);
    line.push('\n');
    line
}

// --- the telemetry line and telemetry.csv -------------------------------------------------------

impl Telemetry {
    /// **The telemetry line's keys, in its order**, which are telemetry.csv's header.
    pub const KEYS: [&'static str; 22] = [
        "sequence",
        "time_us",
        "state",
        "target_rpm",
        "set_point_rpm",
        "throttle",
        "good_replies",
        "bad_replies",
        "electrical_rpm",
        "cell_time_us",
        "cell_raw",
        "ina226_time_us",
        "ina226_bus_raw",
        "ina226_shunt_raw",
        "esc_time_us",
        "esc_temperature_c",
        "esc_voltage_mv",
        "esc_current_ma",
        "wake_pa",
        "vibration_mg",
        "recording",
        "flags",
    ];

    /// **The record's values in [`Telemetry::KEYS`]' order**, each worked out once for both
    /// prints: the raw counts as the integers they are, the targets whole, the wake to 0.001 Pa
    /// and the vibration to 0.1 mg (protocol.md, the `telemetry` row), the flags separated by
    /// commas.
    fn values(&self) -> [Option<String>; 22] {
        [
            Some(self.sequence.to_string()),
            Some(self.time_us.to_string()),
            Some(self.state.word().to_string()),
            whole(widen(self.target_rpm)),
            whole(widen(self.set_point_rpm)),
            Some(self.throttle.to_string()),
            Some(self.good_replies.to_string()),
            Some(self.bad_replies.to_string()),
            integer(self.electrical_rpm),
            integer(self.cell_time_us),
            integer(self.cell_raw),
            integer(self.ina226_time_us),
            integer(self.ina226_bus_raw),
            integer(self.ina226_shunt_raw),
            integer(self.esc_time_us),
            integer(self.esc_temperature_c),
            integer(self.esc_voltage_mv),
            integer(self.esc_current_ma),
            decimals(widen(self.wake_pa), THOUSANDTHS),
            decimals(widen(self.vibration_mg), TENTHS),
            integer(self.recording),
            flag_words(self.flags, ","),
        ]
    }

    /// **The line**: `telemetry sequence=5925 time_us=296512340 state=run ...`, without its end
    /// of line.
    pub fn line(&self) -> String {
        line("telemetry", &Telemetry::KEYS, &self.values())
    }

    /// **telemetry.csv's header**: the keys, separated by commas.
    pub fn csv_header() -> String {
        csv_header(&Telemetry::KEYS)
    }

    /// **The record's telemetry.csv row**: the line's values in the same order, `-` an empty cell.
    pub fn csv_row(&self) -> String {
        csv_row(&self.values())
    }
}

// --- the board's health: the status line's end and health.csv -----------------------------------

impl HealthRow {
    /// **health.csv's columns, in its order**: the time the values were read, then the seven
    /// values, whose names the status line's last seven fields carry too (protocol.md, "The
    /// board's health"). **Each core's load comes last**, `cpu0_percent` and `cpu1_percent`, from
    /// firmware 0.7 on: appended, so that every column before keeps its place for a reader that
    /// counts them, and a file of an earlier firmware has the first six alone.
    pub const COLUMNS: [&'static str; 8] = [
        "time_us",
        "cpu_percent",
        "internal_free_kb",
        "internal_min_kb",
        "psram_free_kb",
        "chip_c",
        "cpu0_percent",
        "cpu1_percent",
    ];

    /// **The record's values in [`HealthRow::COLUMNS`]' order**, each worked out once for both
    /// prints: the loads and the temperature to 0.1, the memory in whole KB.
    fn values(&self) -> [Option<String>; 8] {
        [
            Some(self.time_us.to_string()),
            decimals(widen(self.cpu_percent), TENTHS),
            integer(self.internal_free_kb),
            integer(self.internal_min_kb),
            integer(self.psram_free_kb),
            decimals(widen(self.chip_c), TENTHS),
            decimals(widen(self.cpu0_percent), TENTHS),
            decimals(widen(self.cpu1_percent), TENTHS),
        ]
    }

    /// **The status line's last fields**: `cpu_percent=37.4 internal_free_kb=70
    /// internal_min_kb=61 psram_free_kb=18214 chip_c=45.3 cpu0_percent=21.0 cpu1_percent=37.4`,
    /// `-` for no value; the line has its own `time_us`, so the record's is left out. They come
    /// last, after `flags`, so that a reader of the line before them, which takes fields by their
    /// names, reads it as before.
    pub fn status_fields(&self) -> String {
        let values = self.values();
        // `[1..]` is the slice from the second element to the end: the seven values without the
        // time, beside the seven names without `time_us`.
        fields(&HealthRow::COLUMNS[1..], &values[1..])
    }

    /// **health.csv's header**: the columns, separated by commas.
    pub fn csv_header() -> String {
        csv_header(&HealthRow::COLUMNS)
    }

    /// **The record's health.csv row**: the values in the columns' order, no value an empty cell.
    pub fn csv_row(&self) -> String {
        csv_row(&self.values())
    }
}

// --- points.csv ---------------------------------------------------------------------------------

impl PointsRow {
    /// **points.csv's columns**, protocol.md's, `attempt` after `sweep`. **Each room sensor's own
    /// reading comes after the watch's columns, then each made the room's with its own offset, and
    /// the vibration rule's, `watch_vibration`, last**, each appended in its turn so that every
    /// column before keeps its place for a reader that counts them: a folder begun on a firmware
    /// before them has none, and a reader that takes columns by name, as every one here does,
    /// reads both.
    pub const COLUMNS: [&'static str; 47] = [
        "sweep",
        "attempt",
        "leg",
        "index",
        "kind",
        "target_rpm",
        "start_us",
        "end_us",
        "samples",
        "flags",
        "thrust_g",
        "cell_mean",
        "cell_deviation",
        "rpm",
        "supply_v",
        "current_a",
        "power_w",
        "power_less_idle_w",
        "sound_top_dba",
        "sound_plane_dba",
        "sound_bottom_dba",
        "wake_pa",
        "wake_deviation_pa",
        "vibration_x_mg",
        "vibration_y_mg",
        "vibration_z_mg",
        "vibration_rate_hz",
        "vibration_lost",
        "room_pressure_pa",
        "room_temperature_c",
        "room_humidity_percent",
        "esc_temperature_c",
        "watch_thrust",
        "watch_power",
        "watch_sound",
        "watch_speed",
        "sht45_temperature_c",
        "sht45_humidity_percent",
        "bmp280_temperature_c",
        "aht20_temperature_c",
        "aht20_humidity_percent",
        "sht45_room_temperature_c",
        "sht45_room_humidity_percent",
        "bmp280_room_temperature_c",
        "aht20_room_temperature_c",
        "aht20_room_humidity_percent",
        "watch_vibration",
    ];

    /// points.csv's header.
    pub fn csv_header() -> String {
        csv_header(&PointsRow::COLUMNS)
    }

    /// **The row**: the flags separated by `;`, the leg and index empty for a zero or a silence,
    /// the sweep and attempt empty for the silences.
    pub fn csv_row(&self) -> String {
        let kind = &self.window.kind;
        let (leg, index, target_rpm) = point_cells(kind);
        let means = &self.means;
        let watch = &self.watch;
        let cells: [Option<String>; 47] = [
            integer(kind.sweep()),
            integer(kind.attempt()),
            leg,
            index,
            Some(kind.word().to_string()),
            target_rpm,
            Some(self.window.start_us.to_string()),
            Some(self.window.end_us.to_string()),
            // The cell's samples are counted, 0 included: a window with none says so.
            Some(means.samples.to_string()),
            flag_words(self.flags, ";"),
            significant(means.thrust_g),
            // The cell's mean count to 0.1 count, never six significant digits: a count of a
            // million or more would lose its units digit, and the analyzer's zero line is a
            // difference of these means, so each must keep the count itself.
            decimals(means.cell_mean, TENTHS),
            significant(means.cell_deviation),
            significant(means.rpm),
            significant(means.supply_v),
            significant(means.current_a),
            significant(means.power_w),
            significant(means.power_less_idle_w),
            decimals(means.sound_top_dba, THOUSANDTHS),
            decimals(means.sound_plane_dba, THOUSANDTHS),
            decimals(means.sound_bottom_dba, THOUSANDTHS),
            decimals(means.wake_pa, THOUSANDTHS),
            decimals(means.wake_deviation_pa, THOUSANDTHS),
            decimals(means.vibration_x_mg, THOUSANDTHS),
            decimals(means.vibration_y_mg, THOUSANDTHS),
            decimals(means.vibration_z_mg, THOUSANDTHS),
            decimals(means.vibration_rate_hz, THOUSANDTHS),
            integer(means.vibration_lost),
            decimals(means.room_pressure_pa, TENTHS),
            decimals(means.room_temperature_c, HUNDREDTHS),
            decimals(means.room_humidity_percent, HUNDREDTHS),
            decimals(means.esc_temperature_c, TENTHS),
            decimals(widen(watch.thrust), THOUSANDTHS),
            decimals(widen(watch.power), THOUSANDTHS),
            decimals(widen(watch.sound), THOUSANDTHS),
            decimals(widen(watch.speed), THOUSANDTHS),
            // Each part's own reading, to the room's columns' places: °C and % to 0.01.
            decimals(means.sht45_temperature_c, HUNDREDTHS),
            decimals(means.sht45_humidity_percent, HUNDREDTHS),
            decimals(means.bmp280_temperature_c, HUNDREDTHS),
            decimals(means.aht20_temperature_c, HUNDREDTHS),
            decimals(means.aht20_humidity_percent, HUNDREDTHS),
            // Each part's reading made the room's with its own offset, to the same places.
            decimals(means.sht45_room_temperature_c, HUNDREDTHS),
            decimals(means.sht45_room_humidity_percent, HUNDREDTHS),
            decimals(means.bmp280_room_temperature_c, HUNDREDTHS),
            decimals(means.aht20_room_temperature_c, HUNDREDTHS),
            decimals(means.aht20_room_humidity_percent, HUNDREDTHS),
            decimals(widen(watch.vibration), THOUSANDTHS),
        ];
        csv_row(&cells)
    }
}

// --- index.csv ----------------------------------------------------------------------------------

impl IndexRow {
    /// **index.csv's columns**: the file, then protocol.md's "sweep, leg, point, microphone,
    /// target, speed, window", `attempt` after `sweep`.
    pub const COLUMNS: [&'static str; 10] = [
        "file",
        "sweep",
        "attempt",
        "leg",
        "point",
        "microphone",
        "target_rpm",
        "rpm",
        "start_us",
        "end_us",
    ];

    /// index.csv's header.
    pub fn csv_header() -> String {
        csv_header(&IndexRow::COLUMNS)
    }

    /// **The row**: the speed to six significant digits, as points.csv's `rpm`, so that the two
    /// files agree.
    pub fn csv_row(&self) -> String {
        let kind = &self.window.kind;
        let (leg, point, target_rpm) = point_cells(kind);
        let cells: [Option<String>; 10] = [
            Some(self.file.clone()),
            integer(kind.sweep()),
            integer(kind.attempt()),
            leg,
            point,
            Some(self.source.word().to_string()),
            target_rpm,
            significant(self.rpm),
            Some(self.window.start_us.to_string()),
            Some(self.window.end_us.to_string()),
        ];
        csv_row(&cells)
    }
}

// --- the dwell line -----------------------------------------------------------------------------

/// **The `dwell` line's keys**, in protocol.md's order ("Other lines").
const DWELL_KEYS: [&str; 10] = [
    "sweep",
    "leg",
    "point",
    "rpm",
    "thrust_g",
    "power_w",
    "sound_top_dba",
    "sound_plane_dba",
    "sound_bottom_dba",
    "flags",
];

impl DwellLine {
    /// **A dwell's line from its points.csv row**; `None` for a row that is not a dwell's.
    pub fn from_row(row: &PointsRow) -> Option<DwellLine> {
        let point = match row.window.kind {
            WindowKind::Dwell(point) => point,
            WindowKind::Silence
            | WindowKind::SilenceAfter
            | WindowKind::ZeroBefore { .. }
            | WindowKind::ZeroTurn { .. }
            | WindowKind::ZeroAfter { .. } => return None,
        };
        Some(DwellLine {
            point,
            rpm: row.means.rpm,
            thrust_g: row.means.thrust_g,
            power_w: row.means.power_w,
            sound_top_dba: row.means.sound_top_dba,
            sound_plane_dba: row.means.sound_plane_dba,
            sound_bottom_dba: row.means.sound_bottom_dba,
            flags: row.flags,
        })
    }

    /// **The line**: `dwell sweep=<n> leg=<up|down> point=<n> rpm=<n> thrust_g=<x> power_w=<x>
    /// sound_top_dba=<x> sound_plane_dba=<x> sound_bottom_dba=<x> flags=<words>`: the speed whole,
    /// thrust and power to six significant digits and the levels to 0.001, as the row has them,
    /// so the run page draws the numbers the file keeps.
    pub fn line(&self) -> String {
        let values: [Option<String>; 10] = [
            Some(self.point.sweep.to_string()),
            Some(self.point.leg.word().to_string()),
            Some(self.point.index.to_string()),
            whole(self.rpm),
            significant(self.thrust_g),
            significant(self.power_w),
            decimals(self.sound_top_dba, THOUSANDTHS),
            decimals(self.sound_plane_dba, THOUSANDTHS),
            decimals(self.sound_bottom_dba, THOUSANDTHS),
            flag_words(self.flags, ","),
        ];
        line("dwell", &DWELL_KEYS, &values)
    }
}

// --- events.csv ---------------------------------------------------------------------------------

/// **A line's name**, its first word: `ok`, `stop`, `event` ...
fn first_word(line: &str) -> &str {
    match line.split_once(' ') {
        Some((word, _)) => word,
        None => line,
    }
}

/// **A field's value in a line**, `None` when the line has no such field: an events.csv row's
/// time here, and the report's stop reasons and warning codes (results.rs), read by this one rule.
///
/// Only the fields before a `text=` or `description=` are looked at, as those take the rest of
/// the line, spaces and all (protocol.md, "Transport", the Lines row): a note whose text says
/// `time_us=5` does not move its row. The answer is a slice of `line`, not a copy: the *lifetime*
/// `'a` says that it borrows from the line, so it lives as long as the line does.
pub fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    // `skip(1)` passes over the line's name; each word after it is `key=value`.
    for word in line.split(' ').skip(1) {
        if word.starts_with("text=") || word.starts_with("description=") {
            return None;
        }
        if let Some((name, value)) = word.split_once('=') {
            if name == key {
                return Some(value);
            }
        }
    }
    None
}

/// **An `event` line's row kind** (protocol.md, "The CSV files"): `clock`, `client` and `card`
/// events are rows of their own kind, as they tell of the board and its clients, not of the run;
/// every other event is an `event` row.
fn event_row_kind(line: &str) -> EventsRowKind {
    match field(line, "kind") {
        Some("clock") => EventsRowKind::Clock,
        Some("client") => EventsRowKind::Client,
        Some("card") => EventsRowKind::Card,
        _ => EventsRowKind::Event,
    }
}

impl EventsRow {
    /// **events.csv's columns.**
    pub const COLUMNS: [&'static str; 4] = ["time_us", "client", "kind", "text"];

    /// events.csv's header.
    pub fn csv_header() -> String {
        csv_header(&EventsRow::COLUMNS)
    }

    /// The row, its text quoted when it holds a comma or a quote.
    pub fn csv_row(&self) -> String {
        csv_row(&[
            Some(self.time_us.to_string()),
            self.client.clone(),
            Some(self.kind.word().to_string()),
            Some(self.text.clone()),
        ])
    }

    /// **A command `client` sent**, as `Stand::line_from` hands it on: a `command` row, or a
    /// `note` row for `experiment note`; `None` for `heartbeat`, left out. A passphrase is
    /// redacted.
    ///
    /// The words are found as the console finds them, with `split_whitespace`; a line with none
    /// is ignored by the console and left out here too. `heartbeat` is left out as a console
    /// sends it four times a second and it has no reply.
    pub fn from_command(time_us: i64, client: &str, line: &str) -> Option<EventsRow> {
        // An *iterator* over the line's words: `next` hands them out one at a time, `None` once
        // they are used up.
        let mut words = line.split_whitespace();
        let command = match words.next() {
            Some(word) => word,
            None => return None,
        };
        let kind = match (command, words.next()) {
            ("heartbeat", _) => return None,
            ("experiment", Some("note")) => EventsRowKind::Note,
            _ => EventsRowKind::Command,
        };
        Some(EventsRow {
            time_us,
            client: Some(client.to_string()),
            kind,
            text: redact(line),
        })
    }

    /// **A line the board sent**, emitted at `emitted_us`, as a reply to `client` or to every
    /// client (`None`): its row, or `None` for a line left out -- `telemetry`, `status`, `item`,
    /// `check`, `file_data`, `file_end`, `average`, `recorded`, `saved`, `dwell` -- whose content
    /// another file has. The line's own `time_us` is the row's when it has one.
    ///
    /// `ok` and `error` are replies, with the client they went to;
    /// `stop`, `warning`, `card` and `boot` rows of their own kinds, and `event` lines by their
    /// kind, each the board's, its client empty. The lines left out are a closed list, so a line
    /// this table does not name is kept: as a reply when it went to one client, which only an
    /// answer does, else as an event.
    pub fn from_board_line(emitted_us: i64, client: Option<&str>, line: &str) -> Option<EventsRow> {
        // Each kind with whether the row names the client: only a reply does.
        let (kind, names_client) = match first_word(line) {
            "" => return None,
            "telemetry" | "status" | "item" | "check" | "file_data" | "file_end" | "average"
            | "recorded" | "saved" | "dwell" => return None,
            "ok" | "error" => (EventsRowKind::Reply, true),
            "stop" => (EventsRowKind::Stop, false),
            "warning" => (EventsRowKind::Warning, false),
            "event" => (event_row_kind(line), false),
            "card" => (EventsRowKind::Card, false),
            "boot" => (EventsRowKind::Boot, false),
            _ => match client {
                Some(_) => (EventsRowKind::Reply, true),
                None => (EventsRowKind::Event, false),
            },
        };
        let client = match (names_client, client) {
            (true, Some(name)) => Some(name.to_string()),
            _ => None,
        };
        let time_us = match field(line, "time_us") {
            Some(text) => match text.parse::<i64>() {
                Ok(time_us) => time_us,
                Err(_) => emitted_us,
            },
            None => emitted_us,
        };
        Some(EventsRow {
            time_us,
            client,
            kind,
            text: redact(line),
        })
    }

    /// **The boot line**, written by the boot's recovery into an interrupted experiment.
    pub fn boot(time_us: i64, line: &str) -> EventsRow {
        EventsRow {
            time_us,
            client: None,
            kind: EventsRowKind::Boot,
            text: redact(line),
        }
    }
}

// --- the status line ----------------------------------------------------------------------------

/// **The status line's experiment fields**, in its order (protocol.md, "Telemetry and status
/// lines").
const STATUS_KEYS: [&str; 9] = [
    "experiment",
    "experiment_state",
    "phase",
    "sweep",
    "sweeps",
    "leg",
    "point",
    "points",
    "remaining_s",
];

impl RunStatus {
    /// **The status line's experiment fields**, as one run of them in the line's order:
    /// `experiment=<id> experiment_state=<state> phase=<phase> sweep=<n> sweeps=<n> leg=<leg>
    /// point=<n> points=<n> remaining_s=<n>`, `-` for none. The firmware prints the rest of the
    /// line, taking `target_rpm`, `rpm`, `thrust_g`, `watch_rule`, `watch_percent` and the flags
    /// from the same status.
    pub fn experiment_fields(&self) -> String {
        let phase = match self.phase {
            Some(phase) => Some(phase.word().to_string()),
            None => None,
        };
        let leg = match self.leg {
            Some(leg) => Some(leg.word().to_string()),
            None => None,
        };
        let values: [Option<String>; 9] = [
            self.experiment.clone(),
            Some(self.experiment_state.word().to_string()),
            phase,
            integer(self.sweep),
            integer(self.sweeps),
            leg,
            integer(self.point),
            integer(self.points),
            integer(self.remaining_s),
        ];
        fields(&STATUS_KEYS, &values)
    }
}
