//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **JSON, read and written so that nothing is lost**, and **an experiment's own config.json
//! members** (protocol.md, "config.json"). The reader and the writer are firmware/src/config.rs's,
//! moved here so that they are tested on the desktop and shared by the device's config.json and
//! every experiment's, one writer for both; config.rs keeps the file work -- `load`, `save`,
//! `write_atomically`, `finish_interrupted_write` -- and the device's members.
//!
//! **Why a reader of its own**, rather than serde: no dependency, and two properties serde_json
//! gives only with extra features --
//!
//! - **every member another tool wrote comes back on a save, in the file's order**: an object is
//!   kept as a list of (name, value) pairs, not a map;
//! - **a number comes back as it was written**: it is kept as its text, never turned into a float
//!   and printed again.
//!
//! The reader is strict RFC 8259 -- no comments, no comma before a closing bracket -- and bounded
//! whatever the bytes: at most [`MOST_VALUES`] values, [`DEEPEST`] levels deep; a mistake is
//! answered with its line and column. [`parse_members`] reads a file by the same rules but keeps
//! only its top-level members of some names, for the board's report, which may not hold a large
//! file's whole tree. The writer indents by two spaces, keeps an object or a list on one line when
//! it fits in [`LINE_WIDTH`], writes plain ASCII with every other character escaped, and ends the
//! file with a newline.
//!
//! **An experiment's config.json** holds the device's keys with the values it ran with, then the
//! members protocol.md's table adds -- `kind`, `id`, `name`, `state`, `firmware`, `description`,
//! `room_temperature_c` and the part it came from, `room_temperature_from`, `started`, `finished`,
//! `clock`, `supply`, `propeller`, `sweep`, `vibration`, the experiment's own watch on vibration
//! and its ceiling, `base`, `stops`, the sensors found at Start, and `room_noise`, the room's
//! noise for information -- the last `listen` answered before Start, each silence's levels and
//! their floor -- which Retry by id reads back whole, the silence after being compared with the
//! silence -- and four proposed beside them: `dry_run` (`"yes"` or `"no"`), which marks a
//! rehearsal in which the motor never turned; `resumptions`, each Retry by id's boot and its clock
//! ([`Resumption`]); `progress`, which Retry by id reads back; and `microphones`, the positions
//! recorded, less any that read only zeros through the silence.
//! [`experiment_members`] writes them; [`read_experiment`] reads them back, for Retry by id,
//! `copy_points` and `experiment list`.
//!
//! ```text
//! "kind": "propeller", "direction": "normal", "id": "2026-12-06_1510_p08a", "name": "p08a",
//! "state": "running",
//! "dry_run": "no", "firmware": "...", "description": "", "room_temperature_c": 21.5,
//! "room_temperature_from": "SHT45", "started": "2026-12-06T15:10:00+01:00", "finished": null,
//! "clock": {"set_time_us": ..., "unix_ms": ..., "utc_offset_min": 60, "by": "browser1"},
//! "resumptions": [{"time_us": 5000, "sweep": 2, "attempt": 2, "stops": 1, "clock": {...}}],
//! "supply": {"voltage_mv": 8986, "setting_v": 9, "start_mv": 8986, "end_mv": null},
//! "propeller": {"id": "p08a", "diameter_mm": 100, "blades": 2, "mass_g": null,
//!               "material": "PLA", "layer_strength_mpa": null, "density_g_cm3": null,
//!               "weighed_mass_g": 3.021, "strength_limit_rpm": 14853.07},
//! "sweep": {"start_rpm": 3000, "top_rpm": 14000, "step_up_rpm": 1000, "step_down_rpm": 1000,
//!           "down_offset_rpm": 500, "dwell_s": 10, "sweeps": 1, "top_turn_zero": "yes",
//!           "speed_cap_rpm": 14420, "points_from": null},
//! "vibration": {"watch_vibration_percent": 100, "watch_vibration_floor_g": 1,
//!               "vibration_limit_g": 11},
//! "base": null,
//! "progress": {"silence_kept": "yes", "silence_after_kept": "no", "sweeps_done": 0, "sweep": 1,
//!              "attempt": 1, "recordings": 1},
//! "stops": [{"time_us": ..., "reason": "watch_thrust", "value": "-48", "sweep": 2,
//!            "attempt": 1, "leg": "up", "point": 11, "inspected_us": null}],
//! "wake_sensor": null, "wake_scale": null, "vibration_sensor": null, "vibration_scale": null,
//! "room_sensors": ["BMP280", "SHT45"], "microphones": ["top", "plane", "bottom"],
//! "room_noise": {"listen_dba": {"top": null, "plane": null, "bottom": 38.2}, "listen_age_s": 41,
//!                "silence_dba": {"top": 38.212, "plane": 36.904, "bottom": null},
//!                "silence_after_dba": {"top": null, "plane": null, "bottom": null},
//!                "floor_dba": {"top": null, "plane": null, "bottom": null}}
//! ```
//!
//! **A number is written as the shortest text that reads back as the same value** -- Rust's own
//! printing of an `f32`, `100` or `14853.07` -- so a setup read back for Retry by id is the one
//! that ran, bit for bit; the weighed mass alone is rounded to 0.001 g, as the cell drifts by 0.1
//! to 0.2 g (protocol.md, "Using the stand") and further digits would be noise, and the room's
//! levels to 0.001 dB, as points.csv has them, the listen's to 0.1 dB, as its reply gave them. A
//! value the experiment lacks is `null`.

// `write!` into a `String` needs the `Write` trait in scope; `as _` brings in its methods without
// its name, which `std::io::Write` would clash with in a file that used both.
use std::fmt::Write as _;

use crate::draft::{DWELL_S, SWEEPS, VIBRATION_FLOOR_G, VIBRATION_LIMIT_G, VIBRATION_PERCENT};
use crate::types::{
    Clock, ConfigState, Direction, Kind, Leg, Listened, PointNumbers, Position, Progress,
    Propeller, RoomNoiseRecord, Setup, Stop, StopReason, StopRecord, VibrationLimits, WaitReason,
};

/// The most values a file may hold, a bound on what a parse allocates whatever the bytes are.
pub const MOST_VALUES: usize = 4096;

/// The deepest nesting read: each level costs two calls on the stack of the board's card thread
/// (the firmware's drivers/card.rs, `STACK_BYTES`).
pub const DEEPEST: usize = 16;

/// How wide a line may be before an object or a list is written one member to a line.
pub const LINE_WIDTH: usize = 100;

/// **A JSON value, kept exactly enough to write it back as it was.**
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// A number, as its text in the file: never converted, so that it comes back byte for byte.
    Number(String),
    Text(String),
    Array(Vec<Json>),
    /// An object's members in the file's order: a list, not a map, so that a save keeps the order
    /// the file had.
    Object(Vec<(String, Json)>),
}

/// **Where [`object_member`] puts a member that is missing.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    First,
    Last,
}

// --- members by name ----------------------------------------------------------------------------

/// **A member's value, by name.**
///
/// The answer borrows from `members`, which the *lifetime* `'a` says: it lives as long as the
/// list it points into, and the compiler holds every caller to that.
pub fn member<'a>(members: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    for (name, value) in members {
        if name == key {
            return Some(value);
        }
    }
    None
}

/// A member's index, by name.
pub fn position(members: &[(String, Json)], key: &str) -> Option<usize> {
    // `enumerate` hands out each member with its index, counted from 0.
    for (index, (name, _)) in members.iter().enumerate() {
        if name == key {
            return Some(index);
        }
    }
    None
}

/// **Set a member**: in its place when it is there, else right after the member `after` (at the
/// start for `None`, at the end when `after` is missing too).
pub fn upsert(members: &mut Vec<(String, Json)>, key: &str, value: Json, after: Option<&str>) {
    if let Some(index) = position(members, key) {
        members[index].1 = value;
        return;
    }
    let at = match after {
        None => 0,
        Some(previous) => match position(members, previous) {
            Some(index) => index + 1,
            None => members.len(),
        },
    };
    members.insert(at, (key.to_string(), value));
}

/// **The object member `key`**, made empty in `place` when missing; `None` when the member is
/// there but is not an object, which is then left as it is.
///
/// The answer is a mutable borrow of the inner list, so the caller changes it in place; while it
/// lives, `members` cannot be touched another way, which is how Rust keeps two hands off one
/// list.
pub fn object_member<'a>(
    members: &'a mut Vec<(String, Json)>,
    key: &str,
    place: Place,
) -> Option<&'a mut Vec<(String, Json)>> {
    let index = match position(members, key) {
        Some(index) => index,
        None => {
            let entry = (key.to_string(), Json::Object(Vec::new()));
            match place {
                Place::First => {
                    members.insert(0, entry);
                    0
                }
                Place::Last => {
                    members.push(entry);
                    members.len() - 1
                }
            }
        }
    };
    match &mut members[index].1 {
        Json::Object(inner) => Some(inner),
        _ => None,
    }
}

// --- reading JSON -------------------------------------------------------------------------------

/// **Read a whole text as one JSON value**, strictly; a mistake as `line 4, column 12: <what>`.
///
/// RFC 8259 and no more: no comments, no comma before a closing bracket. A mistake is answered
/// with its line and column, for whoever edits the file.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader::new(text);
    let value = reader.value()?;
    reader.skip_space();
    match reader.peek() {
        None => Ok(value),
        Some(_) => Err(reader.fail("more text after the value that should end the file")),
    }
}

/// **A text's top-level object, its members of the names given alone**: read as [`parse`] reads
/// the whole text -- the same grammar, the same bounds on the values and the depth, the same
/// mistake at the same place, each value counted -- but every member of another name, and every
/// value inside it, read through and dropped as it goes, its strings never copied. `Ok(None)` for
/// a text that is one JSON value but not an object. A name given twice keeps its last value, as
/// [`parse`] keeps it.
///
/// **At most `most_kept` values kept**, counted as [`parse`] counts them -- an object's and a
/// list's own among them, a name given twice each time -- each kept member read through first,
/// copying nothing, and refused at its start, `kept members hold more than <n> values`, before any
/// of it is copied. The one way [`parse`] and this reader differ.
///
/// **Why**: the board's report reads a few members of an experiment's config.json
/// (results.rs, `read_facts`), whose device members can make it 16 KB; parsed whole, such a
/// file's tree is several times its text, more internal RAM than a report may take beside the
/// Wi-Fi. Read this way, it holds the text and the members kept, a few hundred bytes, and never
/// more than `most_kept` values of them, whatever a hand has put in the file.
pub fn parse_members(
    text: &str,
    names: &[&str],
    most_kept: usize,
) -> Result<Option<Vec<(String, Json)>>, String> {
    let mut reader = Reader::new(text);
    let members = reader.top_members(names, most_kept)?;
    reader.skip_space();
    match reader.peek() {
        None => Ok(members),
        Some(_) => Err(reader.fail("more text after the value that should end the file")),
    }
}

/// Whether a text is one JSON number, such as `-12.5e3`.
pub fn is_number(text: &str) -> bool {
    let mut reader = Reader::new(text);
    match reader.number() {
        Ok(_) => reader.at == text.len(),
        Err(_) => false,
    }
}

/// **A number value from its text**, which must be one JSON number ([`is_number`]): the writer
/// puts the text in the file as it is.
pub fn number(text: &str) -> Json {
    // `debug_assert!` checks in the tests and in a debug build, and costs nothing in the
    // firmware's release image: a caller that passes a word here is found on the desktop.
    debug_assert!(is_number(text), "{text:?} is not a JSON number");
    Json::Number(text.to_string())
}

/// **The reader's place in the text.** It works on bytes: every byte JSON's grammar looks at is
/// ASCII, and a byte of a character beyond ASCII is never one of them in UTF-8, so such
/// characters pass through strings untouched.
///
/// `Reader<'a>` holds a borrowed slice of the text, not a copy: the *lifetime* `'a` ties the
/// reader to the text, so the text cannot go away while a reader still reads it.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
    /// Values read so far, against [`MOST_VALUES`].
    values: usize,
}

/// Whether a byte read is a digit; `None`, the end of the text, is not.
fn is_digit(byte: Option<u8>) -> bool {
    match byte {
        Some(b'0'..=b'9') => true,
        _ => false,
    }
}

// `impl<'a> Reader<'a>`: the methods work for a reader of any lifetime `'a`, which the first
// `<'a>` declares and the second applies.
impl<'a> Reader<'a> {
    /// A reader at the start of `text`, borrowing it for as long as the reader lives.
    fn new(text: &'a str) -> Reader<'a> {
        Reader {
            bytes: text.as_bytes(),
            at: 0,
            depth: 0,
            values: 0,
        }
    }

    /// The byte at the reader's place; `None` at the end of the text.
    fn peek(&self) -> Option<u8> {
        match self.bytes.get(self.at) {
            Some(byte) => Some(*byte),
            None => None,
        }
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.peek() {
            self.at += 1;
        }
    }

    /// A mistake at the reader's place, as "line 4, column 12: <what>".
    fn fail(&self, what: &str) -> String {
        let mut line = 1;
        let mut column = 1;
        let end = std::cmp::min(self.at, self.bytes.len());
        for &byte in &self.bytes[..end] {
            if byte == b'\n' {
                line += 1;
                column = 1;
            } else if byte & 0xC0 != 0x80 {
                // A UTF-8 character's later bytes are 10xxxxxx: only a character's first byte
                // moves the column.
                column += 1;
            }
        }
        format!("line {line}, column {column}: {what}")
    }

    fn value(&mut self) -> Result<Json, String> {
        self.count_value()?;
        self.skip_space();
        match self.peek() {
            Some(b'{') => Ok(Json::Object(self.object(None)?)),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.fail("expected a value")),
            None => Err(self.fail("the text ends where a value was expected")),
        }
    }

    /// **One more value**, refused past [`MOST_VALUES`]: every value counts, kept or read through,
    /// an object's and a list's own among them, so that both readings refuse the same text.
    fn count_value(&mut self) -> Result<(), String> {
        self.values += 1;
        match self.values > MOST_VALUES {
            true => Err(self.fail("too many values for a config.json")),
            false => Ok(()),
        }
    }

    /// **The top value, for [`parse_members`]**: an object's members of `names` alone, every other
    /// member read through; any other value read through, and `None`. The top value is the first
    /// counted, so it is counted here after the space before it, where [`Reader::value`] counts it
    /// before: the first of all is never past the most.
    fn top_members(
        &mut self,
        names: &[&str],
        most_kept: usize,
    ) -> Result<Option<Vec<(String, Json)>>, String> {
        self.skip_space();
        if self.peek() != Some(b'{') {
            self.skip_value()?;
            return Ok(None);
        }
        self.count_value()?;
        Ok(Some(self.object(Some((names, most_kept)))?))
    }

    /// One level deeper, refused past [`DEEPEST`].
    fn enter(&mut self) -> Result<(), String> {
        self.depth += 1;
        match self.depth > DEEPEST {
            true => Err(self.fail("nested too deeply for a config.json")),
            false => Ok(()),
        }
    }

    /// **An object's members**, the reader on its `{`: every member, or with `only`, the members
    /// of those names alone, at most so many values of them ([`parse_members`]), each other
    /// member's value read through and dropped.
    fn object(&mut self, only: Option<(&[&str], usize)>) -> Result<Vec<(String, Json)>, String> {
        self.enter()?;
        // The `{`.
        self.at += 1;
        let mut members: Vec<(String, Json)> = Vec::new();
        // The values kept so far, against `only`'s bound.
        let mut kept_values = 0;
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            self.depth -= 1;
            return Ok(members);
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(self.fail("expected a member's name in double quotes"));
            }
            let key = self.string()?;
            self.skip_space();
            if self.peek() != Some(b':') {
                return Err(self.fail("expected ':' after a member's name"));
            }
            self.at += 1;
            // `contains` takes a reference to an item of the list, a `&&str` here.
            let kept = match only {
                None => true,
                Some((names, most_kept)) => {
                    let is_kept = names.contains(&key.as_str());
                    if is_kept {
                        // Read through first, copying nothing, to count the member's values;
                        // then back to exactly where the reading through began, before any space,
                        // as `value` counts a value before it passes the space: a member past
                        // the bound is refused at its first character, and any other is read
                        // again below, this time kept. A mistake inside it is found by the
                        // reading through, the same words at the same place.
                        let (start, values_before) = (self.at, self.values);
                        self.skip_value()?;
                        kept_values += self.values - values_before;
                        self.at = start;
                        self.values = values_before;
                        if kept_values > most_kept {
                            self.skip_space();
                            let words = format!("kept members hold more than {most_kept} values");
                            return Err(self.fail(&words));
                        }
                    }
                    is_kept
                }
            };
            if kept {
                let value = self.value()?;
                // A name given twice: the last value counts, in the first one's place, as most
                // JSON readers do.
                match position(&members, &key) {
                    Some(index) => members[index].1 = value,
                    None => members.push((key, value)),
                }
            } else {
                self.skip_value()?;
            }
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or '}' after a member")),
            }
        }
        self.depth -= 1;
        Ok(members)
    }

    fn array(&mut self) -> Result<Json, String> {
        self.enter()?;
        // The `[`.
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            self.depth -= 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or ']' after an item")),
            }
        }
        self.depth -= 1;
        Ok(Json::Array(items))
    }

    /// A string, its escapes decoded; the reader is on its opening quote.
    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut text: Vec<u8> = Vec::new();
        loop {
            match self.string_step()? {
                StringStep::End => break,
                StringStep::Byte(byte) => text.push(byte),
                StringStep::Character(character) => {
                    // A char is up to four bytes in UTF-8; `encode_utf8` writes them into the
                    // array and answers the part used.
                    let mut buffer = [0u8; 4];
                    text.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                }
            }
        }
        // Whole characters were copied, and escapes added as UTF-8, so this holds; it is checked
        // all the same rather than assumed.
        match String::from_utf8(text) {
            Ok(text) => Ok(text),
            Err(_) => Err(self.fail("a string that is not UTF-8")),
        }
    }

    /// **One step through a string**, its opening quote passed: a byte copied as it is, a
    /// character an escape gives, or the closing quote, each taken; a mistake at its place.
    fn string_step(&mut self) -> Result<StringStep, String> {
        let byte = match self.peek() {
            Some(byte) => byte,
            None => return Err(self.fail("a string runs to the end of the text")),
        };
        match byte {
            b'"' => {
                self.at += 1;
                Ok(StringStep::End)
            }
            b'\\' => {
                self.at += 1;
                Ok(StringStep::Character(self.escape()?))
            }
            0x00..=0x1F => {
                Err(self
                    .fail("a control character in a string: write it as an escape, such as \\n"))
            }
            _ => {
                self.at += 1;
                Ok(StringStep::Byte(byte))
            }
        }
    }

    /// The character an escape stands for, the reader just after its backslash.
    fn escape(&mut self) -> Result<char, String> {
        let byte = match self.peek() {
            Some(byte) => byte,
            None => return Err(self.fail("the text ends inside an escape")),
        };
        self.at += 1;
        match byte {
            b'"' => Ok('"'),
            b'\\' => Ok('\\'),
            b'/' => Ok('/'),
            b'b' => Ok('\u{8}'),
            b'f' => Ok('\u{c}'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.unicode_escape(),
            _ => Err(self.fail(
                "an unknown escape: \\\" \\\\ \\/ \\b \\f \\n \\r \\t or \\u and four digits",
            )),
        }
    }

    /// `\uXXXX`, or a pair of them for a character beyond the first 65,536 (UTF-16's
    /// surrogates, as JSON writes them).
    fn unicode_escape(&mut self) -> Result<char, String> {
        let first = self.four_hexadecimal_digits()?;
        let code = match first {
            0xD800..=0xDBFF => {
                if self.peek() != Some(b'\\') || self.bytes.get(self.at + 1) != Some(&b'u') {
                    return Err(self.fail("half of a surrogate pair"));
                }
                self.at += 2;
                let second = self.four_hexadecimal_digits()?;
                if !(0xDC00..=0xDFFF).contains(&second) {
                    return Err(self.fail("half of a surrogate pair"));
                }
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
            }
            0xDC00..=0xDFFF => return Err(self.fail("half of a surrogate pair")),
            other => other,
        };
        match char::from_u32(code) {
            Some(character) => Ok(character),
            None => Err(self.fail("not a character")),
        }
    }

    /// Four hexadecimal digits, as a number.
    fn four_hexadecimal_digits(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            // `byte @ b'0'..=b'9'` binds the byte matched to the name `byte`, so the arm can use
            // it.
            let digit = match self.peek() {
                Some(byte @ b'0'..=b'9') => byte - b'0',
                Some(byte @ b'a'..=b'f') => byte - b'a' + 10,
                Some(byte @ b'A'..=b'F') => byte - b'A' + 10,
                _ => return Err(self.fail("expected four hexadecimal digits after \\u")),
            };
            value = value * 16 + u32::from(digit);
            self.at += 1;
        }
        Ok(value)
    }

    /// A number, kept as its text.
    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        self.skip_number()?;
        // Only ASCII was taken, so this is text.
        match std::str::from_utf8(&self.bytes[start..self.at]) {
            Ok(text) => Ok(Json::Number(text.to_string())),
            Err(_) => Err(self.fail("not a number")),
        }
    }

    /// **A number read through**: `-`, then `0` or digits not starting with 0, then a fraction
    /// and an exponent, each optional.
    fn skip_number(&mut self) -> Result<(), String> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => self.digits(),
            _ => return Err(self.fail("expected a digit")),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if !is_digit(self.peek()) {
                return Err(self.fail("expected a digit after the decimal point"));
            }
            self.digits();
        }
        if let Some(b'e' | b'E') = self.peek() {
            self.at += 1;
            if let Some(b'+' | b'-') = self.peek() {
                self.at += 1;
            }
            if !is_digit(self.peek()) {
                return Err(self.fail("expected a digit in the exponent"));
            }
            self.digits();
        }
        Ok(())
    }

    fn digits(&mut self) {
        while is_digit(self.peek()) {
            self.at += 1;
        }
    }

    /// `true`, `false` or `null`.
    fn literal(&mut self, word: &str, value: Json) -> Result<Json, String> {
        self.skip_literal(word)?;
        Ok(value)
    }

    /// `true`, `false` or `null` read through.
    fn skip_literal(&mut self, word: &str) -> Result<(), String> {
        match self.bytes[self.at..].starts_with(word.as_bytes()) {
            true => {
                self.at += word.len();
                Ok(())
            }
            false => Err(self.fail("expected a value")),
        }
    }

    // --- reading through, keeping nothing (`parse_members`) ---------------------------------------
    //
    // The same grammar as the readers above, step for step, each value counted and each level
    // entered as they count and enter it, so that a text one refuses the other refuses with the
    // same words at the same place; but nothing is copied: a name or a text is stepped through
    // by `string_step`, a number by `skip_number`.

    /// **A value read through**, counted as [`Reader::value`] counts one. Each level costs two
    /// calls on the stack, this and [`Reader::skip_object`] or [`Reader::skip_array`], as a value
    /// parsed whole does ([`DEEPEST`]).
    fn skip_value(&mut self) -> Result<(), String> {
        self.count_value()?;
        self.skip_space();
        match self.peek() {
            Some(b'{') => self.skip_object(),
            Some(b'[') => self.skip_array(),
            Some(b'"') => self.skip_string(),
            Some(b't') => self.skip_literal("true"),
            Some(b'f') => self.skip_literal("false"),
            Some(b'n') => self.skip_literal("null"),
            Some(b'-' | b'0'..=b'9') => self.skip_number(),
            Some(_) => Err(self.fail("expected a value")),
            None => Err(self.fail("the text ends where a value was expected")),
        }
    }

    /// An object read through, as [`Reader::object`] reads one.
    fn skip_object(&mut self) -> Result<(), String> {
        self.enter()?;
        // The `{`.
        self.at += 1;
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            self.depth -= 1;
            return Ok(());
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(self.fail("expected a member's name in double quotes"));
            }
            self.skip_string()?;
            self.skip_space();
            if self.peek() != Some(b':') {
                return Err(self.fail("expected ':' after a member's name"));
            }
            self.at += 1;
            self.skip_value()?;
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or '}' after a member")),
            }
        }
        self.depth -= 1;
        Ok(())
    }

    /// A list read through, as [`Reader::array`] reads one.
    fn skip_array(&mut self) -> Result<(), String> {
        self.enter()?;
        // The `[`.
        self.at += 1;
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            self.depth -= 1;
            return Ok(());
        }
        loop {
            self.skip_value()?;
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or ']' after an item")),
            }
        }
        self.depth -= 1;
        Ok(())
    }

    /// A string read through, as [`Reader::string`] reads one, its escapes checked and dropped.
    fn skip_string(&mut self) -> Result<(), String> {
        self.at += 1;
        loop {
            match self.string_step()? {
                StringStep::End => return Ok(()),
                // `|` joins two patterns: a byte or a character, either dropped.
                StringStep::Byte(_) | StringStep::Character(_) => {}
            }
        }
    }
}

/// **One step through a string** ([`Reader::string_step`]): its closing quote, a byte as it is in
/// the text, or the character an escape stands for.
enum StringStep {
    End,
    Byte(u8),
    Character(char),
}

// --- writing JSON -------------------------------------------------------------------------------

/// **A file's text from its top-level object's members**: two spaces an indent, LF line ends,
/// plain ASCII, a newline at the end.
pub fn render(top: &[(String, Json)]) -> String {
    let mut out = String::new();
    write_object(&mut out, top, 0);
    out.push('\n');
    out
}

/// Any value on one line, as a warning quotes it.
pub fn compact(value: &Json) -> String {
    let mut out = String::new();
    write_compact(&mut out, value);
    out
}

/// A text as a JSON string, in double quotes, escaped to plain ASCII.
pub fn quoted(text: &str) -> String {
    let mut out = String::new();
    write_text(&mut out, text);
    out
}

/// Write a value at an indent of `depth` levels.
fn write_value(out: &mut String, value: &Json, depth: usize) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Number(text) => out.push_str(text),
        Json::Text(text) => write_text(out, text),
        Json::Array(items) => write_array(out, items, depth),
        Json::Object(members) => write_object(out, members, depth),
    }
}

/// **An object**: on one line when every member is a plain value and the line stays within
/// [`LINE_WIDTH`], as `{"top": 1, "plane": 0, "bottom": 2}`; else one member to a line.
fn write_object(out: &mut String, members: &[(String, Json)], depth: usize) {
    if members.is_empty() {
        out.push_str("{}");
        return;
    }
    let mut all_plain = true;
    for (_, value) in members {
        if !is_plain(value) {
            all_plain = false;
        }
    }
    if all_plain {
        let mut inline = String::new();
        write_compact_object(&mut inline, members);
        if column(out) + inline.len() <= LINE_WIDTH {
            out.push_str(&inline);
            return;
        }
    }
    out.push_str("{\n");
    for (index, (key, value)) in members.iter().enumerate() {
        indent(out, depth + 1);
        write_text(out, key);
        out.push_str(": ");
        write_value(out, value, depth + 1);
        if index + 1 < members.len() {
            out.push(',');
        }
        out.push('\n');
    }
    indent(out, depth);
    out.push('}');
}

/// A list, as an object: one line when it fits, else one item to a line.
fn write_array(out: &mut String, items: &[Json], depth: usize) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    let mut all_plain = true;
    for item in items {
        if !is_plain(item) {
            all_plain = false;
        }
    }
    if all_plain {
        let mut inline = String::new();
        write_compact_array(&mut inline, items);
        if column(out) + inline.len() <= LINE_WIDTH {
            out.push_str(&inline);
            return;
        }
    }
    out.push_str("[\n");
    for (index, item) in items.iter().enumerate() {
        indent(out, depth + 1);
        write_value(out, item, depth + 1);
        if index + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    indent(out, depth);
    out.push(']');
}

/// Null, a boolean, a number, a string, `[]` or `{}`: what an object or a list on one line holds.
fn is_plain(value: &Json) -> bool {
    match value {
        Json::Null | Json::Bool(_) | Json::Number(_) | Json::Text(_) => true,
        Json::Array(items) => items.is_empty(),
        Json::Object(members) => members.is_empty(),
    }
}

fn write_compact(out: &mut String, value: &Json) {
    match value {
        Json::Array(items) => write_compact_array(out, items),
        Json::Object(members) => write_compact_object(out, members),
        plain => write_value(out, plain, 0),
    }
}

fn write_compact_object(out: &mut String, members: &[(String, Json)]) {
    out.push('{');
    for (index, (key, value)) in members.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_text(out, key);
        out.push_str(": ");
        write_compact(out, value);
    }
    out.push('}');
}

fn write_compact_array(out: &mut String, items: &[Json]) {
    out.push('[');
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_compact(out, item);
    }
    out.push(']');
}

/// **A text as a JSON string**, in double quotes, kept to plain ASCII as protocol.md's files are:
/// every other character, and every control character, as an escape.
fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ' '..='~' => out.push(character),
            other => {
                // JSON's \u takes UTF-16 units: one for most characters, a surrogate pair for
                // the rest.
                let mut units = [0u16; 2];
                for unit in other.encode_utf16(&mut units) {
                    // `write!` into a String cannot fail: its Result is always Ok.
                    let _ = write!(out, "\\u{:04x}", *unit);
                }
            }
        }
    }
    out.push('"');
}

/// The column the text ends at: how far its last line runs.
fn column(out: &str) -> usize {
    match out.rfind('\n') {
        Some(at) => out.len() - at - 1,
        None => out.len(),
    }
}

/// Two spaces an indent level.
fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

// --- an experiment's own members ----------------------------------------------------------------

/// **The supply in an experiment's config.json**: `voltage_mv`, the experiment's voltage -- the
/// one the supply held steadily at rest at Start, or the first it held at rest after -- which the
/// guard keeps it at; `setting_v`, its label in volts, the setting it is within 10 % of, `null`
/// near none; and the supply's voltage at the start and at the end, each in whole mV or `null`. A
/// config.json written before `voltage_mv` was kept reads it as `None`, and `setting_v` × 1000
/// then stands in for it ([`kept_voltage_mv`](crate::supply::kept_voltage_mv)).
///
/// Whole millivolts, kept as `u32`, so the struct stays `Eq` and `Copy`: the guard's own
/// voltage, an `f32`, is rounded once when config.json is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Supply {
    pub voltage_mv: Option<u32>,
    pub setting_v: Option<u32>,
    pub start_mv: Option<u32>,
    pub end_mv: Option<u32>,
}

/// **The sensors found at Start**, each empty without one: the SDP810 by its product id,
/// `SDP810-500Pa`, and the counts per pascal it streams, 60; the vibration sensor's WHO_AM_I and
/// REVISION_ID, raw, and its counts per g, 2,048; the room's, `BMP280` and `SHT45`; and **the part
/// the room's temperature at Start came from**, `SHT45` or, while the SHT45 did not answer,
/// `BMP280` (the crate's air.rs, `RoomSensor::name`), `None` with neither -- the member
/// `room_temperature_from`, which says [`TYPED`] where the setup's typed temperature stood in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sensors {
    pub wake_sensor: Option<String>,
    pub wake_scale: Option<u32>,
    pub vibration_sensor: Option<String>,
    pub vibration_scale: Option<u32>,
    pub room_sensors: Vec<String>,
    pub room_temperature_from: Option<String>,
}

/// **`room_temperature_from` for a temperature typed at setup**, which stands in only while
/// neither the SHT45 nor the BMP280 gave one at Start.
pub const TYPED: &str = "typed";

/// **A resumption after a reset**: one of config.json's `resumptions`, one for each Retry by id,
/// proposed beside protocol.md's `clock`, which dates one boot only. Retry by id continues the
/// same folder after a reset (protocol.md, "After a stop or a reset"), and every time the resumed
/// run writes counts from the new boot, which this entry's `clock` dates.
///
/// **Which boot a time belongs to** is told by where it sits in the run, with no column added: a
/// resumption begins a new attempt, the silence or the silence after, and every attempt runs
/// within one boot. So a points.csv or index.csv row belongs to the last resumption at or before
/// its sweep and attempt, the silence counting as sweep 0, attempt 0, and the silence after as
/// the sweep after the last, attempt 0; and before the first resumption, to the boot `clock`
/// dates. `stops` lists the stops in the order they came and a resumption counts those
/// before it, so a stop belongs to the boot that recorded it; an inspection is confirmed as the
/// attempt after its stop begins, and belongs to that attempt's boot. telemetry.csv and
/// events.csv are split at each reset by their own marks: the lines' `sequence`, which a reset
/// starts again, and the `boot` row the boot's recovery adds.
///
/// The firmware makes one at Retry by id: the new boot's clock, the retry's moment, where the
/// resumed run begins as [`Sequence::resumes_at`](crate::sequence::Sequence::resumes_at) answers
/// it before the first pass, and the number of stops config.json held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumption {
    /// Retry by id's moment, in the new boot's microseconds.
    pub time_us: i64,
    /// Where the resumed run begins: the sweep and attempt it runs; 0 and 0 when it begins with
    /// the silence; the sweep after the last and 0 when it begins with the silence after; the
    /// sweep after the last and 1 when nothing was left to run.
    pub sweep: u32,
    pub attempt: u32,
    /// The stops recorded before it, in earlier boots: `stops` from this many on are this boot's
    /// or a later one's.
    pub stops: u32,
    /// The new boot's clock, as `clock` is the first's; `None` when no `time` line set it.
    pub clock: Option<Clock>,
}

/// **What an experiment's config.json adds to the device's keys.** The setup gives `kind`,
/// `name`, `description`, the propeller's fields, the sweep's, `base`, `points_from` and
/// `dry_run`.
#[derive(Clone, Debug, PartialEq)]
pub struct ExperimentMembers {
    pub id: String,
    pub setup: Setup,
    pub state: ConfigState,
    pub firmware: String,
    /// Measured at Start, the SHT45's or else the BMP280's, each made the room's with its offset;
    /// typed only without either (`sensors.room_temperature_from` names which).
    pub room_temperature_c: Option<f32>,
    /// The wall times of its start and end, in ISO 8601.
    pub started: String,
    pub finished: Option<String>,
    /// The clock of the boot that started it.
    pub clock: Option<Clock>,
    /// Each Retry by id's boot, in order.
    pub resumptions: Vec<Resumption>,
    pub supply: Supply,
    /// The propeller's weighed mass and its strength limit, beside its fields.
    pub weighed_mass_g: Option<f64>,
    pub strength_limit_rpm: Option<f32>,
    /// The sweep's `speed_cap_rpm`.
    pub speed_cap_rpm: f32,
    pub stops: Vec<StopRecord>,
    pub progress: Progress,
    pub sensors: Sensors,
    /// The positions recorded.
    pub microphones: Vec<Position>,
    /// The room's noise: the last `listen` before Start, each silence's levels, their floor.
    pub room_noise: RoomNoiseRecord,
}

/// **A stop's reason in `stops` for an arming that failed in the run**: not one of the `stop`
/// line's reasons, so it cannot be taken for one, with the ESC's answer, `esc_silent` or
/// `supply`, as its value.
const NOT_ARMED: &str = "not_armed";

/// **A stop's reason in `stops` for a speed motor.rs refused in the run**, as [`NOT_ARMED`] is
/// for an arming: `Motor::speed`'s answer as its value.
const SPEED_REFUSED: &str = "speed_refused";

/// The words for `dry_run`, `progress.silence_kept` and `progress.silence_after_kept`: a dry run's
/// config.json says `"dry_run": "yes"`.
const YES: &str = "yes";
const NO: &str = "no";

/// The weighed mass's decimals: 0.001 g.
const MASS_DECIMALS: usize = 3;

/// The room's levels' decimals: each silence's and their floor to 0.001 dB, as points.csv prints
/// a level; a listen's to 0.1 dB, as its reply gave them.
const LEVEL_DECIMALS: usize = 3;
const LISTEN_DECIMALS: usize = 1;

/// A member as written: its name and its value.
fn entry(key: &str, value: Json) -> (String, Json) {
    (key.to_string(), value)
}

/// A text value.
fn text(value: &str) -> Json {
    Json::Text(value.to_string())
}

/// A text, or `null` for none.
fn optional_text(value: &Option<String>) -> Json {
    match value {
        Some(value) => text(value),
        None => Json::Null,
    }
}

/// **An integer**, as the number it prints: any integer type, by the `ToString` it implements.
fn integer<T: ToString>(value: T) -> Json {
    Json::Number(value.to_string())
}

/// An integer, or `null` for none.
fn optional_integer<T: ToString>(value: Option<T>) -> Json {
    match value {
        Some(value) => integer(value),
        None => Json::Null,
    }
}

/// **An `f32` as the shortest text that reads back as the same `f32`**: `100`, `0.5`,
/// `14853.07`. Rust's `{}` printing of a float never uses an exponent and never writes `.0` on a
/// whole number, which makes it a JSON number as it is; a value that is not finite, which JSON
/// cannot hold, is `null`.
fn decimal(value: Option<f32>) -> Json {
    match value {
        Some(value) if value.is_finite() => Json::Number(format!("{value}")),
        _ => Json::Null,
    }
}

/// `yes` or `no`.
fn yes_or_no(value: bool) -> Json {
    match value {
        true => text(YES),
        false => text(NO),
    }
}

/// **A clock**: its four members, or `null` for none.
fn clock(clock: &Option<Clock>) -> Json {
    match clock {
        Some(clock) => object(vec![
            entry("set_time_us", integer(clock.set_time_us)),
            entry("unix_ms", integer(clock.unix_ms)),
            entry("utc_offset_min", integer(clock.utc_offset_min)),
            entry("by", text(&clock.by)),
        ]),
        None => Json::Null,
    }
}

/// The weighed mass to 0.001 g, or `null`.
fn mass(value: Option<f64>) -> Json {
    match value {
        Some(value) if value.is_finite() => Json::Number(format!("{value:.MASS_DECIMALS$}")),
        _ => Json::Null,
    }
}

/// An object from its members.
fn object(members: Vec<(String, Json)>) -> Json {
    Json::Object(members)
}

/// A level in dB to `decimals`, or `null` for none or one that is not a number.
fn level(value: Option<f64>, decimals: usize) -> Json {
    match value {
        // `{value:.decimals$}` takes the count of decimals from the variable `decimals`.
        Some(value) if value.is_finite() => Json::Number(format!("{value:.decimals$}")),
        _ => Json::Null,
    }
}

/// **Three levels as an object**, a member for each position in [`Position::ALL`]'s order:
/// `{"top": 38.212, "plane": 36.904, "bottom": null}`.
fn levels(values: &[Option<f64>; 3], decimals: usize) -> Json {
    let mut members = Vec::new();
    for position in Position::ALL {
        members.push(entry(
            position.word(),
            level(values[position.index()], decimals),
        ));
    }
    object(members)
}

/// **`room_noise`**: the listen's levels and its age at Start, both `null` without one; each
/// silence's levels; their floor.
fn room_noise(record: &RoomNoiseRecord) -> Json {
    // A tuple gives the listen's two members at once.
    let (listen_dba, listen_age_s) = match record.listen {
        Some(listened) => (listened.levels_dba, Some(listened.age_s)),
        None => ([None; 3], None),
    };
    object(vec![
        entry("listen_dba", levels(&listen_dba, LISTEN_DECIMALS)),
        entry("listen_age_s", optional_integer(listen_age_s)),
        entry("silence_dba", levels(&record.silence_dba, LEVEL_DECIMALS)),
        entry(
            "silence_after_dba",
            levels(&record.silence_after_dba, LEVEL_DECIMALS),
        ),
        entry("floor_dba", levels(&record.floor_dba, LEVEL_DECIMALS)),
    ])
}

/// **The experiment's members**, to follow the device's keys in its config.json.
///
/// The firmware sets each into the device's tree with [`upsert`], so that a member a person put
/// in the device's file under one of these names is replaced, never doubled. The room's
/// temperature is the measured one, or the one typed at setup when none was measured, as
/// protocol.md's table has it: one member, and beside it the part it came from,
/// `room_temperature_from`: the sensor's name as Start found it, [`TYPED`] for a typed one, `null`
/// with neither.
pub fn experiment_members(members: &ExperimentMembers) -> Vec<(String, Json)> {
    let setup = &members.setup;
    let propeller = &setup.propeller;
    let points = &setup.points;
    // A measured temperature names its part as Start found it; a typed one is said typed. Read back
    // for Retry by id, a typed one is the file's one member and its part the word read back, so
    // the two are written again as they were. `found_from`, a short name for the part Start found,
    // keeps each arm on one line.
    let found_from = &members.sensors.room_temperature_from;
    let (room_temperature_c, room_from) = match members.room_temperature_c {
        Some(measured) => (Some(measured), found_from.clone()),
        None => match setup.room_temperature_c {
            Some(typed) => (Some(typed), Some(TYPED.to_string())),
            None => (None, None),
        },
    };
    let mut resumptions = Vec::new();
    for resumption in &members.resumptions {
        resumptions.push(object(vec![
            entry("time_us", integer(resumption.time_us)),
            entry("sweep", integer(resumption.sweep)),
            entry("attempt", integer(resumption.attempt)),
            entry("stops", integer(resumption.stops)),
            entry("clock", clock(&resumption.clock)),
        ]));
    }
    let mut stops = Vec::new();
    for record in &members.stops {
        stops.push(stop_record(record));
    }
    let mut room_sensors = Vec::new();
    for sensor in &members.sensors.room_sensors {
        room_sensors.push(text(sensor));
    }
    let mut microphones = Vec::new();
    for position in &members.microphones {
        microphones.push(text(position.word()));
    }
    vec![
        entry("kind", text(setup.kind.word())),
        entry("direction", text(setup.direction.word())),
        entry("id", text(&members.id)),
        entry("name", text(&setup.name)),
        entry("state", text(members.state.word())),
        entry("dry_run", yes_or_no(setup.dry_run)),
        entry("firmware", text(&members.firmware)),
        entry("description", text(&setup.description)),
        entry("room_temperature_c", decimal(room_temperature_c)),
        entry("room_temperature_from", optional_text(&room_from)),
        entry("started", text(&members.started)),
        entry("finished", optional_text(&members.finished)),
        entry("clock", clock(&members.clock)),
        entry("resumptions", Json::Array(resumptions)),
        entry(
            "supply",
            object(vec![
                entry("voltage_mv", optional_integer(members.supply.voltage_mv)),
                entry("setting_v", optional_integer(members.supply.setting_v)),
                entry("start_mv", optional_integer(members.supply.start_mv)),
                entry("end_mv", optional_integer(members.supply.end_mv)),
            ]),
        ),
        entry(
            "propeller",
            object(vec![
                entry("id", text(&propeller.id)),
                entry("diameter_mm", decimal(propeller.diameter_mm)),
                entry("blades", optional_integer(propeller.blades)),
                entry("mass_g", decimal(propeller.mass_g)),
                entry("material", text(&propeller.material)),
                entry("layer_strength_mpa", decimal(propeller.layer_strength_mpa)),
                entry("density_g_cm3", decimal(propeller.density_g_cm3)),
                entry("weighed_mass_g", mass(members.weighed_mass_g)),
                entry("strength_limit_rpm", decimal(members.strength_limit_rpm)),
            ]),
        ),
        entry(
            "sweep",
            object(vec![
                entry("start_rpm", decimal(Some(points.start_rpm))),
                entry("top_rpm", decimal(Some(points.top_rpm))),
                entry("step_up_rpm", decimal(Some(points.step_up_rpm))),
                entry("step_down_rpm", decimal(Some(points.step_down_rpm))),
                entry("down_offset_rpm", decimal(points.down_offset_rpm)),
                entry("dwell_s", integer(setup.dwell_s)),
                entry("sweeps", integer(setup.sweeps)),
                entry("top_turn_zero", yes_or_no(setup.top_turn_zero)),
                entry("speed_cap_rpm", decimal(Some(members.speed_cap_rpm))),
                entry("points_from", optional_text(&setup.points_from)),
            ]),
        ),
        // The experiment's own, the draft's: the device's keys hold the kept parameters of the
        // same names, which a new draft starts from, as `parameters.dwell_s` beside `sweep.dwell_s`.
        entry(
            "vibration",
            object(vec![
                entry(
                    "watch_vibration_percent",
                    decimal(Some(setup.vibration.watch_percent)),
                ),
                entry(
                    "watch_vibration_floor_g",
                    decimal(Some(setup.vibration.watch_floor_g)),
                ),
                entry("vibration_limit_g", decimal(Some(setup.vibration.limit_g))),
            ]),
        ),
        entry("base", optional_text(&setup.base)),
        entry(
            "progress",
            object(vec![
                entry("silence_kept", yes_or_no(members.progress.silence_kept)),
                entry(
                    "silence_after_kept",
                    yes_or_no(members.progress.silence_after_kept),
                ),
                entry("sweeps_done", integer(members.progress.sweeps_done)),
                entry("sweep", integer(members.progress.sweep)),
                entry("attempt", integer(members.progress.attempt)),
                entry("recordings", integer(members.progress.recordings)),
            ]),
        ),
        entry("stops", Json::Array(stops)),
        entry("wake_sensor", optional_text(&members.sensors.wake_sensor)),
        entry("wake_scale", optional_integer(members.sensors.wake_scale)),
        entry(
            "vibration_sensor",
            optional_text(&members.sensors.vibration_sensor),
        ),
        entry(
            "vibration_scale",
            optional_integer(members.sensors.vibration_scale),
        ),
        entry("room_sensors", Json::Array(room_sensors)),
        entry("microphones", Json::Array(microphones)),
        entry("room_noise", room_noise(&members.room_noise)),
    ]
}

/// **One of `stops`**: protocol.md's "reason, value, sweep, leg and point, and when its
/// inspection was confirmed", with the stop's time and the sweep's attempt. Every record has the
/// same members, a refused order included: its reason [`NOT_ARMED`] or [`SPEED_REFUSED`], its
/// value motor.rs's answer.
fn stop_record(record: &StopRecord) -> Json {
    let (time_us, reason, value) = match &record.why {
        WaitReason::Stopped(stop) => (stop.time_us, stop.reason.word(), stop.value.as_str()),
        WaitReason::NotArmed { time_us, code } => (*time_us, NOT_ARMED, code.as_str()),
        WaitReason::SpeedRefused { time_us, code } => (*time_us, SPEED_REFUSED, code.as_str()),
    };
    let leg = match record.leg {
        Some(leg) => text(leg.word()),
        None => Json::Null,
    };
    object(vec![
        entry("time_us", integer(time_us)),
        entry("reason", text(reason)),
        entry("value", text(value)),
        entry("sweep", optional_integer(record.sweep)),
        entry("attempt", optional_integer(record.attempt)),
        entry("leg", leg),
        entry("point", optional_integer(record.point)),
        entry("inspected_us", optional_integer(record.inspected_us)),
    ])
}

// --- reading an experiment's members back -------------------------------------------------------

/// What a number read back should have been, for the sentence that refuses it: a whole number
/// from 0 (a count, a millivolt reading), an integer (a time, an offset), or any number.
const WHOLE: &str = "a whole number from 0";
const INTEGER: &str = "an integer";
const NUMBER: &str = "a number";

/// **Where a member is**, for the sentence that says what is wrong with it: `sweep.top_rpm`, or
/// `kind` at the top.
fn path(place: &str, key: &str) -> String {
    match place.is_empty() {
        true => key.to_string(),
        false => format!("{place}.{key}"),
    }
}

/// **A member that must be there.** `place` names the object it is in, empty at the top.
fn required<'a>(members: &'a [(String, Json)], place: &str, key: &str) -> Result<&'a Json, String> {
    match member(members, key) {
        Some(value) => Ok(value),
        None => Err(format!("config.json has no {}", path(place, key))),
    }
}

/// **A member's text.**
fn read_text(members: &[(String, Json)], place: &str, key: &str) -> Result<String, String> {
    match required(members, place, key)? {
        Json::Text(value) => Ok(value.clone()),
        _ => Err(format!(
            "config.json's {} is not a string",
            path(place, key)
        )),
    }
}

/// A member's text, or `None` for `null`.
fn read_optional_text(
    members: &[(String, Json)],
    place: &str,
    key: &str,
) -> Result<Option<String>, String> {
    match required(members, place, key)? {
        Json::Null => Ok(None),
        Json::Text(value) => Ok(Some(value.clone())),
        _ => Err(format!(
            "config.json's {} is not a string or null",
            path(place, key)
        )),
    }
}

/// **A member's number, parsed as `T`**, or `None` for `null`: an `f32`, a `u32`, an `i64` ...
/// `T: std::str::FromStr` is the trait every type `str::parse` can make implements, so one
/// function reads each of them; `what` says in the sentence what the number should have been.
fn read_optional_number<T: std::str::FromStr>(
    members: &[(String, Json)],
    place: &str,
    key: &str,
    what: &str,
) -> Result<Option<T>, String> {
    let text = match required(members, place, key)? {
        Json::Null => return Ok(None),
        Json::Number(text) => text,
        _ => {
            return Err(format!(
                "config.json's {} is not {what} or null",
                path(place, key)
            ))
        }
    };
    match text.parse::<T>() {
        Ok(value) => Ok(Some(value)),
        Err(_) => Err(format!(
            "config.json's {} is {text}, not {what}",
            path(place, key)
        )),
    }
}

/// A member's number that must be there, not `null`.
fn read_number<T: std::str::FromStr>(
    members: &[(String, Json)],
    place: &str,
    key: &str,
    what: &str,
) -> Result<T, String> {
    match read_optional_number(members, place, key, what)? {
        Some(value) => Ok(value),
        None => Err(format!("config.json's {} is null", path(place, key))),
    }
}

/// **A member's number as an `f32`**, finite: a JSON number too large for an `f32`, such as
/// `1e99`, parses as infinity, which is refused.
fn read_optional_f32(
    members: &[(String, Json)],
    place: &str,
    key: &str,
) -> Result<Option<f32>, String> {
    match read_optional_number::<f32>(members, place, key, NUMBER)? {
        Some(value) if !value.is_finite() => Err(format!(
            "config.json's {} is too large for a number here",
            path(place, key)
        )),
        other => Ok(other),
    }
}

/// An `f32` member that must be there.
fn read_f32(members: &[(String, Json)], place: &str, key: &str) -> Result<f32, String> {
    match read_optional_f32(members, place, key)? {
        Some(value) => Ok(value),
        None => Err(format!("config.json's {} is null", path(place, key))),
    }
}

/// **A member that must be an object**: its members.
fn read_object<'a>(
    members: &'a [(String, Json)],
    place: &str,
    key: &str,
) -> Result<&'a [(String, Json)], String> {
    match required(members, place, key)? {
        Json::Object(inner) => Ok(inner),
        _ => Err(format!(
            "config.json's {} is not an object",
            path(place, key)
        )),
    }
}

/// **A member that must be a list**: its items.
fn read_array<'a>(
    members: &'a [(String, Json)],
    place: &str,
    key: &str,
) -> Result<&'a [Json], String> {
    match required(members, place, key)? {
        Json::Array(items) => Ok(items),
        _ => Err(format!("config.json's {} is not a list", path(place, key))),
    }
}

/// **A word that must be one of a type's**: `from_word` is the type's own reader, passed in as a
/// value, and `words` lists the words it takes, for the sentence.
fn read_word<T>(
    members: &[(String, Json)],
    place: &str,
    key: &str,
    from_word: fn(&str) -> Option<T>,
    words: &str,
) -> Result<T, String> {
    let word = read_text(members, place, key)?;
    match from_word(&word) {
        Some(value) => Ok(value),
        None => Err(format!(
            "config.json's {} is {}, not {words}",
            path(place, key),
            quoted(&word)
        )),
    }
}

/// **A count that must lie in a range**, as the draft's are (draft.rs): a dwell longer than the
/// microphones' 30 s buffers, read back for Retry by id, would overrun them.
fn read_in_range(
    members: &[(String, Json)],
    place: &str,
    key: &str,
    range: std::ops::RangeInclusive<u32>,
) -> Result<u32, String> {
    let value: u32 = read_number(members, place, key, WHOLE)?;
    match range.contains(&value) {
        true => Ok(value),
        false => Err(format!(
            "config.json's {} is {value}, not {} to {}",
            path(place, key),
            range.start(),
            range.end()
        )),
    }
}

/// **A number that must lie in a range**, as the draft's vibration fields are (draft.rs).
fn read_f32_in_range(
    members: &[(String, Json)],
    place: &str,
    key: &str,
    range: std::ops::RangeInclusive<f32>,
) -> Result<f32, String> {
    let value = read_f32(members, place, key)?;
    match range.contains(&value) {
        true => Ok(value),
        false => Err(format!(
            "config.json's {} is {value}, not {} to {}",
            path(place, key),
            range.start(),
            range.end()
        )),
    }
}

/// **An experiment's members read back** from its config.json's top-level object; why not, as a
/// sentence naming the member.
///
/// Every member [`experiment_members`] writes must be there with its type, but those a file
/// written before them lacks; the device's keys and any member another tool added are passed
/// over. Each read answers a `Result`, and `?` after it hands an `Err` straight back to the
/// caller, so the first member that is wrong is the one the sentence names.
pub fn read_experiment(top: &[(String, Json)]) -> Result<ExperimentMembers, String> {
    let kind = read_word(top, "", "kind", Kind::from_word, "propeller or baseline")?;
    // **The members that may be missing**, each read as a file written before it was: `direction`
    // here, `supply.voltage_mv`, `sweep.top_turn_zero`, `vibration`, `progress.silence_after_kept`
    // and `room_noise` below. One there must hold what
    // `experiment_members` writes. A file written before the spin direction was a setting turned
    // the ESC's own way, so it reads as `normal`.
    let direction = match member(top, "direction") {
        None => Direction::Normal,
        Some(_) => read_word(
            top,
            "",
            "direction",
            Direction::from_word,
            "normal or reversed",
        )?,
    };
    let id = read_text(top, "", "id")?;
    let name = read_text(top, "", "name")?;
    let state = read_word(
        top,
        "",
        "state",
        ConfigState::from_word,
        "running, done, ended or interrupted",
    )?;
    let dry_run = read_yes_or_no(top, "", "dry_run")?;
    let firmware = read_text(top, "", "firmware")?;
    let description = read_text(top, "", "description")?;
    let room_temperature_c = read_optional_f32(top, "", "room_temperature_c")?;
    let started = read_text(top, "", "started")?;
    let finished = read_optional_text(top, "", "finished")?;
    let clock = read_clock(top, "", "clock")?;
    let mut resumptions = Vec::new();
    for item in read_array(top, "", "resumptions")? {
        let members = match item {
            Json::Object(members) => members,
            _ => {
                return Err(
                    "config.json's resumptions holds an item that is not an object".to_string(),
                )
            }
        };
        let place = "resumptions";
        resumptions.push(Resumption {
            time_us: read_number(members, place, "time_us", INTEGER)?,
            sweep: read_number(members, place, "sweep", WHOLE)?,
            attempt: read_number(members, place, "attempt", WHOLE)?,
            stops: read_number(members, place, "stops", WHOLE)?,
            clock: read_clock(members, place, "clock")?,
        });
    }

    let supply_members = read_object(top, "", "supply")?;
    // A file written before the experiment's voltage was kept has no `voltage_mv`: none, and the
    // setting stands in for it where it is read (`supply::kept_voltage_mv`).
    let voltage_mv = match member(supply_members, "voltage_mv") {
        None => None,
        Some(_) => read_optional_number(supply_members, "supply", "voltage_mv", WHOLE)?,
    };
    let supply = Supply {
        voltage_mv,
        setting_v: read_optional_number(supply_members, "supply", "setting_v", WHOLE)?,
        start_mv: read_optional_number(supply_members, "supply", "start_mv", WHOLE)?,
        end_mv: read_optional_number(supply_members, "supply", "end_mv", WHOLE)?,
    };

    let propeller_members = read_object(top, "", "propeller")?;
    let place = "propeller";
    let propeller = Propeller {
        id: read_text(propeller_members, place, "id")?,
        diameter_mm: read_optional_f32(propeller_members, place, "diameter_mm")?,
        blades: read_optional_number(propeller_members, place, "blades", WHOLE)?,
        mass_g: read_optional_f32(propeller_members, place, "mass_g")?,
        material: read_text(propeller_members, place, "material")?,
        layer_strength_mpa: read_optional_f32(propeller_members, place, "layer_strength_mpa")?,
        density_g_cm3: read_optional_f32(propeller_members, place, "density_g_cm3")?,
    };
    let weighed_mass_g: Option<f64> =
        read_optional_number(propeller_members, place, "weighed_mass_g", NUMBER)?;
    let strength_limit_rpm = read_optional_f32(propeller_members, place, "strength_limit_rpm")?;

    let sweep_members = read_object(top, "", "sweep")?;
    let place = "sweep";
    let points = PointNumbers {
        start_rpm: read_f32(sweep_members, place, "start_rpm")?,
        top_rpm: read_f32(sweep_members, place, "top_rpm")?,
        step_up_rpm: read_f32(sweep_members, place, "step_up_rpm")?,
        step_down_rpm: read_f32(sweep_members, place, "step_down_rpm")?,
        down_offset_rpm: read_optional_f32(sweep_members, place, "down_offset_rpm")?,
    };
    let dwell_s = read_in_range(sweep_members, place, "dwell_s", DWELL_S)?;
    let sweeps = read_in_range(sweep_members, place, "sweeps", SWEEPS)?;
    // A file written before the zero at the turn was a choice zeroed at every turn, so it reads
    // as yes; one there must be yes or no.
    let top_turn_zero = match member(sweep_members, "top_turn_zero") {
        None => true,
        Some(_) => read_yes_or_no(sweep_members, place, "top_turn_zero")?,
    };
    let speed_cap_rpm = read_f32(sweep_members, place, "speed_cap_rpm")?;
    let points_from = read_optional_text(sweep_members, place, "points_from")?;
    // A file written before the vibration's watch and ceiling ran with neither: it reads as both
    // off, so that Retry by id runs it as it ran; one there must hold the draft's ranges.
    let vibration = match member(top, "vibration") {
        None => VibrationLimits {
            watch_percent: 0.0,
            watch_floor_g: VibrationLimits::default().watch_floor_g,
            limit_g: 0.0,
        },
        Some(_) => {
            let vibration_members = read_object(top, "", "vibration")?;
            let place = "vibration";
            VibrationLimits {
                watch_percent: read_f32_in_range(
                    vibration_members,
                    place,
                    "watch_vibration_percent",
                    VIBRATION_PERCENT,
                )?,
                watch_floor_g: read_f32_in_range(
                    vibration_members,
                    place,
                    "watch_vibration_floor_g",
                    VIBRATION_FLOOR_G,
                )?,
                limit_g: read_f32_in_range(
                    vibration_members,
                    place,
                    "vibration_limit_g",
                    VIBRATION_LIMIT_G,
                )?,
            }
        }
    };
    let base = read_optional_text(top, "", "base")?;

    let progress_members = read_object(top, "", "progress")?;
    let place = "progress";
    // A file written before the silence after was recorded kept none.
    let silence_after_kept = match member(progress_members, "silence_after_kept") {
        None => false,
        Some(_) => read_yes_or_no(progress_members, place, "silence_after_kept")?,
    };
    let progress = Progress {
        silence_kept: read_yes_or_no(progress_members, place, "silence_kept")?,
        silence_after_kept,
        sweeps_done: read_number(progress_members, place, "sweeps_done", WHOLE)?,
        sweep: read_number(progress_members, place, "sweep", WHOLE)?,
        attempt: read_number(progress_members, place, "attempt", WHOLE)?,
        recordings: read_number(progress_members, place, "recordings", WHOLE)?,
    };

    let mut stops = Vec::new();
    for item in read_array(top, "", "stops")? {
        stops.push(read_stop(item)?);
    }

    let mut room_sensors = Vec::new();
    for item in read_array(top, "", "room_sensors")? {
        match item {
            Json::Text(sensor) => room_sensors.push(sensor.clone()),
            _ => {
                return Err(
                    "config.json's room_sensors holds an item that is not a string".to_string(),
                )
            }
        }
    }
    // A file from a firmware before the BMP280 could stand in for the SHT45 names no part: none.
    let room_temperature_from = match member(top, "room_temperature_from") {
        None => None,
        Some(_) => read_optional_text(top, "", "room_temperature_from")?,
    };
    let sensors = Sensors {
        wake_sensor: read_optional_text(top, "", "wake_sensor")?,
        wake_scale: read_optional_number(top, "", "wake_scale", WHOLE)?,
        vibration_sensor: read_optional_text(top, "", "vibration_sensor")?,
        vibration_scale: read_optional_number(top, "", "vibration_scale", WHOLE)?,
        room_sensors,
        room_temperature_from,
    };

    let mut microphones = Vec::new();
    for item in read_array(top, "", "microphones")? {
        let position = match item {
            Json::Text(word) => Position::from_word(word),
            _ => None,
        };
        match position {
            Some(position) => microphones.push(position),
            None => {
                return Err(format!(
                    "config.json's microphones holds {}, not top, plane or bottom",
                    compact(item)
                ))
            }
        }
    }

    // A file written before the room's noise was kept knows none of it.
    let room_noise = match member(top, "room_noise") {
        None => RoomNoiseRecord::default(),
        Some(_) => read_room_noise(read_object(top, "", "room_noise")?)?,
    };

    Ok(ExperimentMembers {
        id,
        setup: Setup {
            kind,
            direction,
            name,
            description,
            // One member in the file: the setup's is the one the experiment used.
            room_temperature_c,
            propeller,
            points,
            dwell_s,
            sweeps,
            top_turn_zero,
            base,
            points_from,
            dry_run,
            vibration,
        },
        state,
        firmware,
        room_temperature_c,
        started,
        finished,
        clock,
        resumptions,
        supply,
        weighed_mass_g,
        strength_limit_rpm,
        speed_cap_rpm,
        stops,
        progress,
        sensors,
        microphones,
        room_noise,
    })
}

/// **`room_noise` read back**: each of its five members may be missing, read as nothing known; one
/// there must hold what [`experiment_members`] writes. The listen is there when its age is: one
/// that heard no microphone has every level `null`, its age a number.
fn read_room_noise(members: &[(String, Json)]) -> Result<RoomNoiseRecord, String> {
    let place = "room_noise";
    let listen_dba = read_levels(members, place, "listen_dba")?;
    let listen_age_s: Option<u32> = match member(members, "listen_age_s") {
        None => None,
        Some(_) => read_optional_number(members, place, "listen_age_s", WHOLE)?,
    };
    let listen = match listen_age_s {
        Some(age_s) => Some(Listened {
            levels_dba: listen_dba,
            age_s,
        }),
        None => None,
    };
    Ok(RoomNoiseRecord {
        listen,
        silence_dba: read_levels(members, place, "silence_dba")?,
        silence_after_dba: read_levels(members, place, "silence_after_dba")?,
        floor_dba: read_levels(members, place, "floor_dba")?,
    })
}

/// **Three levels read back**, in [`Position::ALL`]'s order: an object with a member for each
/// position, each a finite number or `null`; all `None` when the object is missing.
fn read_levels(
    members: &[(String, Json)],
    place: &str,
    key: &str,
) -> Result<[Option<f64>; 3], String> {
    let inner = match member(members, key) {
        None => return Ok([None; 3]),
        Some(_) => read_object(members, place, key)?,
    };
    let place = path(place, key);
    let mut read_dba = [None; 3];
    for position in Position::ALL {
        let value_dba: Option<f64> = read_optional_number(inner, &place, position.word(), NUMBER)?;
        // A JSON number too large for an `f64`, such as `1e999`, parses as infinity.
        read_dba[position.index()] = match value_dba {
            Some(value) if !value.is_finite() => {
                return Err(format!(
                    "config.json's {} is too large for a number here",
                    path(&place, position.word())
                ))
            }
            other => other,
        };
    }
    Ok(read_dba)
}

/// **A member that must be `yes` or `no`.**
fn read_yes_or_no(members: &[(String, Json)], place: &str, key: &str) -> Result<bool, String> {
    let word = read_text(members, place, key)?;
    match word.as_str() {
        YES => Ok(true),
        NO => Ok(false),
        other => Err(format!(
            "config.json's {} is {}, not yes or no",
            path(place, key),
            quoted(other)
        )),
    }
}

/// **A clock's members**, or `None` for `null`.
fn read_clock(members: &[(String, Json)], place: &str, key: &str) -> Result<Option<Clock>, String> {
    let inner = match required(members, place, key)? {
        Json::Null => return Ok(None),
        Json::Object(inner) => inner,
        _ => {
            return Err(format!(
                "config.json's {} is not an object or null",
                path(place, key)
            ))
        }
    };
    let place = path(place, key);
    Ok(Some(Clock {
        set_time_us: read_number(inner, &place, "set_time_us", INTEGER)?,
        unix_ms: read_number(inner, &place, "unix_ms", INTEGER)?,
        utc_offset_min: read_number(inner, &place, "utc_offset_min", INTEGER)?,
        by: read_text(inner, &place, "by")?,
    }))
}

/// **One of `stops` read back**: a `stop` line's reason, or [`NOT_ARMED`] or [`SPEED_REFUSED`]
/// for an order motor.rs refused.
fn read_stop(item: &Json) -> Result<StopRecord, String> {
    let members = match item {
        Json::Object(members) => members,
        _ => return Err("config.json's stops holds an item that is not an object".to_string()),
    };
    let place = "stops";
    let time_us: i64 = read_number(members, place, "time_us", INTEGER)?;
    let reason = read_text(members, place, "reason")?;
    let value = read_text(members, place, "value")?;
    let why = match StopReason::from_word(&reason) {
        Some(reason) => WaitReason::Stopped(Stop {
            time_us,
            reason,
            value,
        }),
        None if reason == NOT_ARMED => WaitReason::NotArmed {
            time_us,
            code: value,
        },
        None if reason == SPEED_REFUSED => WaitReason::SpeedRefused {
            time_us,
            code: value,
        },
        None => {
            return Err(format!(
                "config.json's stops.reason is {}, not a stop's reason, {NOT_ARMED} or \
                 {SPEED_REFUSED}",
                quoted(&reason)
            ))
        }
    };
    let leg = match required(members, place, "leg")? {
        Json::Null => None,
        Json::Text(word) => match Leg::from_word(word) {
            Some(leg) => Some(leg),
            None => {
                return Err(format!(
                    "config.json's stops.leg is {}, not up or down",
                    quoted(word)
                ))
            }
        },
        _ => return Err("config.json's stops.leg is not a string or null".to_string()),
    };
    Ok(StopRecord {
        why,
        sweep: read_optional_number(members, place, "sweep", WHOLE)?,
        attempt: read_optional_number(members, place, "attempt", WHOLE)?,
        leg,
        point: read_optional_number(members, place, "point", WHOLE)?,
        inspected_us: read_optional_number(members, place, "inspected_us", INTEGER)?,
    })
}
