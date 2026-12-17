//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **points.csv read back** (protocol.md, "The CSV files"), for the board's report (results.rs):
//! the header's columns by name, then each row's kind, sweep, attempt, leg, index, target, window
//! and flags, and the numbers the report's summary and its dwells are made from. The board prints
//! points.csv a row at a time (record.rs) and keeps none of it in memory; its report reads the
//! file back the same way, a line at a time, so this module takes one line and answers one row.
//!
//! **As the host's analyzer reads the file** (tools/analyze.py: `read_csv`, `number`,
//! `whole_number`, `PointsRow`), so that the board's report and the analyzer's check of it start
//! from the same numbers:
//!
//! - **columns are found by name**: their order does not matter, a column the report does not
//!   read is passed over, and a column named twice is read where it was named last. Every one of
//!   [`REQUIRED`] must be there, and the error names each one missing. [`OPTIONAL`]'s may be
//!   missing, as in a file written before them: `attempt`, the crate's own column, without which
//!   every row with a sweep is its attempt 1, as is a row whose `attempt` cell is empty;
//!   `cell_mean`, which the report no longer reads; and `esc_temperature_c`, whose values are then
//!   none, which the report says in a note;
//! - **a cell is unquoted by RFC 4180**, as files.rs's `csv_field` quotes one, though the board
//!   quotes none: a cell that begins with `"` runs to the next lone `"`, a doubled one standing for
//!   one quote. A row cut short has its missing cells empty. The same reading of cells ([`cells`])
//!   serves events.csv, whose text the board does quote;
//! - **an empty cell is no value, and so is a number that does not read**, or is not finite, or is
//!   `-`, a line's "no value": never an error, as a damaged row must not stop the report. A whole
//!   number may be written as one, `1.0`, as the analyzer reads it;
//! - **words are trimmed** -- the kind, the leg -- and so are numbers before they are read; the
//!   flags and the target keep their text as printed beside what they mean.
//!
//! **A line, not a record**: the reader takes one line, so a quoted cell may not hold a line end,
//! which the board never writes; such a row is refused with words, and the report passes over it.

use std::borrow::Cow;

use crate::types::{Flag, Flags, Leg, RowKind};

/// **The columns the report reads**, in record.rs's order (protocol.md, "The CSV files"): a
/// points.csv without one of them cannot give the report's numbers.
pub const REQUIRED: [&str; 17] = [
    "sweep",
    "leg",
    "index",
    "kind",
    "target_rpm",
    "start_us",
    "end_us",
    "flags",
    "thrust_g",
    "rpm",
    "supply_v",
    "current_a",
    "power_w",
    "power_less_idle_w",
    "sound_top_dba",
    "sound_plane_dba",
    "sound_bottom_dba",
];

/// **The columns read when they are there**: a retried sweep's attempt, the crate's own beside
/// protocol.md's; the cell's mean, read as the row's, which the report no longer needs; and the
/// ESC's temperature, whose range the report gives, and says it cannot when the column is missing.
pub const OPTIONAL: [&str; 3] = ["attempt", "cell_mean", "esc_temperature_c"];

/// **What each field of a row is**, by its place in [`REQUIRED`], then in [`OPTIONAL`]: where
/// [`Header`] keeps each field's column, and a row its cell, so that each cell is matched to its
/// field once, as the row is read.
const SWEEP: usize = 0;
const LEG: usize = 1;
const INDEX: usize = 2;
const KIND: usize = 3;
const TARGET: usize = 4;
const START: usize = 5;
const END: usize = 6;
const FLAGS: usize = 7;
const THRUST: usize = 8;
const RPM: usize = 9;
const SUPPLY: usize = 10;
const CURRENT: usize = 11;
const POWER: usize = 12;
const POWER_LESS_IDLE: usize = 13;
const SOUND_TOP: usize = 14;
const SOUND_PLANE: usize = 15;
const SOUND_BOTTOM: usize = 16;
const ATTEMPT_FIELD: usize = 17;
const CELL_MEAN: usize = 18;
const ESC_TEMPERATURE: usize = 19;

/// The fields a row has: [`REQUIRED`]'s and [`OPTIONAL`]'s.
const FIELDS: usize = 20;

/// **points.csv's header, read**: for each field the report reads, the column it is in.
///
/// Private fields: only [`Header::read`] makes one, so every header the report holds has each of
/// [`REQUIRED`]'s columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// **Each field's column**, its place among the header's cells, by the field's place in
    /// [`REQUIRED`], then in [`OPTIONAL`], `None` for an optional column the file lacks.
    /// An array of [`FIELDS`] places whatever the header's width, rather than a list with an entry
    /// for every column: a header padded with thousands of empty columns, as a hand-edited file
    /// may be, holds no more memory than the board's own while the report reads.
    columns: [Option<usize>; FIELDS],
}

/// **One points.csv row, as the report reads it**: each value `None` where its cell is empty or
/// does not read.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The window's kind; `None` for a word points.csv never holds.
    pub kind: Option<RowKind>,
    /// The sweep, from 1; none for the silences.
    pub sweep: Option<u32>,
    /// Its attempt: the `attempt` cell, else 1 for a row with a sweep, as in a file without the
    /// column.
    pub attempt: Option<u32>,
    /// The leg, `up` or `down`; none for a zero, a silence, or a word that is neither.
    pub leg: Option<Leg>,
    /// The point's place in its leg, from 1.
    pub index: Option<u32>,
    /// The point's target, in RPM, and its cell's text as printed, trimmed: `3000`, `3412.5`.
    pub target_rpm: Option<f64>,
    pub target_text: String,
    /// The window, `[start_us, end_us)`.
    pub start_us: Option<i64>,
    pub end_us: Option<i64>,
    /// The flags as a set -- each word the protocol has, a word it has not left out -- and the
    /// cell as printed, `unsettled;dry_run`.
    pub flags: Flags,
    pub flags_text: String,
    /// The means the report is made from, as points.csv printed them; `cell_mean` and
    /// `esc_temperature_c` none in a file without their columns.
    pub thrust_g: Option<f64>,
    pub cell_mean: Option<f64>,
    pub rpm: Option<f64>,
    pub supply_v: Option<f64>,
    pub current_a: Option<f64>,
    pub power_w: Option<f64>,
    pub power_less_idle_w: Option<f64>,
    /// Each microphone's level, in dB(A), in `Position::ALL`'s order: top, plane, bottom.
    pub sound_dba: [Option<f64>; 3],
    /// The ESC's temperature, in °C, from its telemetry.
    pub esc_temperature_c: Option<f64>,
}

impl Header {
    /// **The header from points.csv's first line**: each column by its name, trimmed; an error
    /// naming every one of [`REQUIRED`] the line lacks, `points.csv lacks the columns thrust_g,
    /// rpm`.
    pub fn read(line: &str) -> Result<Header, String> {
        // `[None; FIELDS]` is an array of FIELDS copies of `None`: no field found yet.
        let mut columns: [Option<usize>; FIELDS] = [None; FIELDS];
        // `enumerate` counts each cell's place, a cell that names no field included, so that a
        // place is the column's in every row.
        for (place, cell) in Cells::new(line).enumerate() {
            // A header cell that does not unquote names no column the report reads.
            let name = match cell {
                Ok(name) => name,
                Err(_) => continue,
            };
            // A name given twice: the later column is read, as the analyzer's dict of a row keeps
            // the cell it was given last, its place written over the earlier one's.
            if let Some(field) = field_of(name.trim()) {
                columns[field] = Some(place);
            }
        }
        let mut missing = Vec::new();
        for (field, name) in REQUIRED.iter().enumerate() {
            if columns[field].is_none() {
                missing.push(*name);
            }
        }
        match missing.len() {
            0 => Ok(Header { columns }),
            1 => Err(format!("points.csv lacks the column {}", missing[0])),
            _ => Err(format!(
                "points.csv lacks the columns {}",
                missing.join(", ")
            )),
        }
    }

    /// **One row from its line**, without its line end: each cell matched to its field by its
    /// place in the header, a cell beyond the header's passed over, one missing empty. An error
    /// only for a quoted cell that runs past the line's end, which no row the board writes holds.
    pub fn row(&self, line: &str) -> Result<Row, String> {
        // Each field's cell, borrowed from the line where it needed no unquoting: `Cow` is either
        // a borrowed `&str` or an owned `String`, so only a quoted cell is copied.
        let mut cells: [Option<Cow<str>>; FIELDS] = Default::default();
        // Every cell is unquoted, those past the fields' columns too, so that a row whose quote
        // runs past the line's end is refused wherever the quote opens.
        for (place, cell) in Cells::new(line).enumerate() {
            let cell = cell?;
            if let Some(field) = self.field_at(place) {
                cells[field] = Some(cell);
            }
        }
        let sweep = whole_u32(text(&cells, SWEEP));
        // The attempt's cell, else 1 for a row with a sweep: a file without the column has no
        // cell there, as a row whose cell is empty has none.
        let attempt = match (whole_u32(text(&cells, ATTEMPT_FIELD)), sweep) {
            (Some(attempt), _) => Some(attempt),
            (None, Some(_)) => Some(1),
            (None, None) => None,
        };
        let flags_text = text(&cells, FLAGS).to_string();
        Ok(Row {
            kind: RowKind::from_word(text(&cells, KIND).trim()),
            sweep,
            attempt,
            leg: Leg::from_word(text(&cells, LEG).trim()),
            index: whole_u32(text(&cells, INDEX)),
            target_rpm: number(text(&cells, TARGET)),
            target_text: text(&cells, TARGET).trim().to_string(),
            start_us: whole_i64(text(&cells, START)),
            end_us: whole_i64(text(&cells, END)),
            flags: flags_of(&flags_text),
            flags_text,
            thrust_g: number(text(&cells, THRUST)),
            cell_mean: number(text(&cells, CELL_MEAN)),
            rpm: number(text(&cells, RPM)),
            supply_v: number(text(&cells, SUPPLY)),
            current_a: number(text(&cells, CURRENT)),
            power_w: number(text(&cells, POWER)),
            power_less_idle_w: number(text(&cells, POWER_LESS_IDLE)),
            sound_dba: [
                number(text(&cells, SOUND_TOP)),
                number(text(&cells, SOUND_PLANE)),
                number(text(&cells, SOUND_BOTTOM)),
            ],
            esc_temperature_c: number(text(&cells, ESC_TEMPERATURE)),
        })
    }

    /// **Whether the file has a column**, one of [`REQUIRED`]'s, which every header read has, or
    /// of [`OPTIONAL`]'s, which it may lack; `false` for a name the report does not read.
    pub fn has_column(&self, name: &str) -> bool {
        match field_of(name) {
            Some(field) => self.columns[field].is_some(),
            None => false,
        }
    }

    /// **The field read from the header's column at `place`**, if any: a search of the
    /// [`FIELDS`] columns, kept as a `for` loop. No two fields share a column, as a column has one
    /// name.
    fn field_at(&self, place: usize) -> Option<usize> {
        for (field, column) in self.columns.iter().enumerate() {
            if *column == Some(place) {
                return Some(field);
            }
        }
        None
    }
}

/// **A field's cell as a plain `&str`**, borrowed or owned alike; empty for a cell the row
/// lacks. The lifetime `'a` says the text lives as long as the cells it is lent from.
fn text<'a>(cells: &'a [Option<Cow<str>>; FIELDS], field: usize) -> &'a str {
    match &cells[field] {
        // `cell` is a `&Cow<str>`, which a `&str` is taken from by dereferencing.
        Some(cell) => cell,
        None => "",
    }
}

impl Row {
    /// **The row's window**, `(start_us, end_us)`, when it has both ends: a row without one is
    /// no window the zero line or the room can use, as the analyzer passes it over.
    pub fn window(&self) -> Option<(i64, i64)> {
        match (self.start_us, self.end_us) {
            (Some(start_us), Some(end_us)) => Some((start_us, end_us)),
            _ => None,
        }
    }

    /// **The window's middle**, (start + end) ÷ 2, in µs, where the zero line is read: the sum
    /// taken whole, in `i128`, which no two `i64`s overflow, then turned into an `f64` once, as the
    /// analyzer's `middle_us` divides Python's whole sum.
    pub fn middle_us(&self) -> Option<f64> {
        match self.window() {
            Some((start_us, end_us)) => Some((start_us as i128 + end_us as i128) as f64 / 2.0),
            None => None,
        }
    }
}

/// **Whether a line is blank**: no cell holds anything but white space, as `,,,` or an empty
/// line. The report passes over such a line, as the analyzer's `read_csv` does.
pub fn is_blank(line: &str) -> bool {
    for cell in Cells::new(line) {
        match cell {
            Ok(cell) if cell.trim().is_empty() => {}
            _ => return false,
        }
    }
    true
}

/// The field a header's name stands for, if the report reads it: a search of the two lists, kept
/// as `for` loops.
fn field_of(name: &str) -> Option<usize> {
    for (field, required) in REQUIRED.iter().enumerate() {
        if name == *required {
            return Some(field);
        }
    }
    for (place, optional) in OPTIONAL.iter().enumerate() {
        if name == *optional {
            return Some(REQUIRED.len() + place);
        }
    }
    None
}

/// **A cell's number**: `None` for an empty cell, `-`, anything that does not read as a number,
/// and an infinity or a NaN, which no file holds as a value -- the analyzer's `number`. The cell's
/// spaces are trimmed first.
fn number(cell: &str) -> Option<f64> {
    let text = cell.trim();
    if text.is_empty() || text == "-" {
        return None;
    }
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// **A cell's whole number from 0 to `u32`'s largest**: a number with no fraction, `7` or `7.0`, as
/// the analyzer's `whole_number` takes it; `None` for anything else.
fn whole_u32(cell: &str) -> Option<u32> {
    match number(cell) {
        Some(value) if value.fract() == 0.0 && value >= 0.0 && value <= u32::MAX as f64 => {
            Some(value as u32)
        }
        _ => None,
    }
}

/// **A cell's whole number as an `i64`**, a window's microseconds: read as an integer first, so
/// that every digit of a large one counts, else as a number with no fraction.
fn whole_i64(cell: &str) -> Option<i64> {
    let text = cell.trim();
    if let Ok(value) = text.parse::<i64>() {
        return Some(value);
    }
    match number(text) {
        // The bound is 2⁶³, the first `f64` past `i64`'s range, which `i64::MAX as f64` rounds up
        // to: below it, `as i64` is exact for a whole number.
        Some(value) if value.fract() == 0.0 && value.abs() < i64::MAX as f64 => Some(value as i64),
        _ => None,
    }
}

/// **The flags of a cell**, each word separated by `;` as points.csv prints them: a word the
/// protocol has goes into the set, any other is left out. Words are compared as printed, as the
/// analyzer compares them.
fn flags_of(text: &str) -> Flags {
    let mut flags = Flags::none();
    for word in text.split(';') {
        if let Some(flag) = Flag::from_word(word) {
            flags.insert(flag);
        }
    }
    flags
}

/// **A line's cells, one at a time** ([`Cells`]): points.csv's, and events.csv's for the report's
/// stops and warnings, read by the one rule.
pub fn cells(line: &str) -> Cells<'_> {
    Cells::new(line)
}

/// **A line's cells, one at a time**, unquoted by RFC 4180: an *iterator*, so that a row is read
/// without a list of its cells being made. Each item is a cell, borrowed or owned (`Cow`), or why
/// the line cannot be read: a quoted cell that runs past its end. `'a` is the line's lifetime: a
/// cell that needed no unquoting is lent straight from the line.
pub struct Cells<'a> {
    /// What is left of the line after the cells handed out.
    rest: &'a str,
    /// Set once the last cell is handed out: a line always has at least one, empty or not.
    done: bool,
}

impl<'a> Cells<'a> {
    fn new(line: &'a str) -> Cells<'a> {
        Cells {
            rest: line,
            done: false,
        }
    }
}

// `Iterator` is the standard trait a `for` loop walks: `next` hands out one item at a time, and
// `None` ends the loop. Each item here is a cell, or why the line cannot be read.
impl<'a> Iterator for Cells<'a> {
    type Item = Result<Cow<'a, str>, String>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        // An unquoted cell runs to the next comma, or to the line's end.
        if !self.rest.starts_with('"') {
            return match self.rest.find(',') {
                Some(at) => {
                    let cell = &self.rest[..at];
                    self.rest = &self.rest[at + 1..];
                    Some(Ok(Cow::Borrowed(cell)))
                }
                None => {
                    self.done = true;
                    Some(Ok(Cow::Borrowed(self.rest)))
                }
            };
        }
        // A quoted cell: its text up to the closing quote, `""` standing for one quote, then
        // anything up to the comma, kept as Python's lenient reader keeps it.
        let mut cell = String::new();
        let mut quoted = true;
        // `char_indices` hands out each character with its byte place, which says where the
        // cell ends; `peekable` lets a quote look at the character after it without taking it.
        let mut characters = self.rest.char_indices().skip(1).peekable();
        while let Some((place, character)) = characters.next() {
            match (character, quoted) {
                ('"', true) => match characters.peek() {
                    Some((_, '"')) => {
                        cell.push('"');
                        characters.next();
                    }
                    _ => quoted = false,
                },
                (',', false) => {
                    self.rest = &self.rest[place + 1..];
                    return Some(Ok(Cow::Owned(cell)));
                }
                (other, _) => cell.push(other),
            }
        }
        self.done = true;
        match quoted {
            true => Some(Err(
                "a quoted cell runs past the line's end: points.csv never holds one".to_string(),
            )),
            false => Some(Ok(Cow::Owned(cell))),
        }
    }
}
