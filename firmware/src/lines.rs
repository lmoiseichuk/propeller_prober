//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The console's line format (doc/protocol.md, "Transport", the Lines row): a
//! name, then `key=value` fields separated by single spaces, `-` for no value,
//! and only a last `text` value holding spaces.
//!
//! Every line goes out through garden's `terminal::say!`, so that a web page
//! gets a copy once the stand has one.

use std::fmt;

/// Microseconds since boot: the time every line carries.
pub fn now_us() -> i64 {
    machine::uptime_us()
}

/// `ok <command>`, with its fields when there are any.
pub fn ok(command: &str, fields: &str) {
    match fields.is_empty() {
        true => terminal::say!("ok {command}"),
        false => terminal::say!("ok {command} {fields}"),
    }
}

/// `error <command> code=<code> text=<words>`.
pub fn error(command: &str, code: &str, text: &str) {
    terminal::say!("error {command} code={code} text={text}");
}

/// `warning time_us=<n> code=<code> text=<words>`: something is wrong, and the
/// motor runs on.
pub fn warning(code: &str, text: &str) {
    terminal::say!("warning time_us={} code={code} text={text}", now_us());
}

/// The fields of a command's arguments, `key=value` separated by spaces.
///
/// `None` when a word has no `=`, an empty key or an empty value: the caller
/// answers `syntax`. A `text=` or `description=` field takes the rest of the
/// line, spaces and all, so it is the last field there is.
pub fn fields(rest: &str) -> Option<Vec<(&str, &str)>> {
    let mut found = Vec::new();
    let mut remaining = rest.trim();
    while !remaining.is_empty() {
        // A free-text field ends the line: everything after its `=` is its value.
        if let Some(value) = remaining.strip_prefix("text=") {
            found.push(("text", value));
            break;
        }
        if let Some(value) = remaining.strip_prefix("description=") {
            found.push(("description", value));
            break;
        }
        let (word, after) = match remaining.split_once(' ') {
            Some((word, after)) => (word, after.trim_start()),
            None => (remaining, ""),
        };
        let (key, value) = word.split_once('=')?;
        if key.is_empty() || value.is_empty() {
            return None;
        }
        found.push((key, value));
        remaining = after;
    }
    Some(found)
}

/// A value that may be missing, shown as `-` when it is: `Maybe(reading)` in
/// a `format!` prints the reading or the dash.
pub struct Maybe<T>(pub Option<T>);

impl<T: fmt::Display> fmt::Display for Maybe<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some(value) => value.fmt(formatter),
            None => formatter.write_str("-"),
        }
    }
}

/// A number with a fixed count of decimals, or `-`: `Fixed(Some(21.456), 1)`
/// prints `21.5`.
pub struct Fixed(pub Option<f32>, pub usize);

impl fmt::Display for Fixed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(value) => write!(formatter, "{value:.*}", self.1),
            None => formatter.write_str("-"),
        }
    }
}
