//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The console's line format (doc/protocol.md, "Transport", the Lines row): a
//! name, then `key=value` fields separated by single spaces, `-` for no value,
//! and only a last `text` value holding spaces.
//!
//! **Every line goes out through [`say!`]** (this module's, not garden's
//! `terminal::say!`), to the clients it belongs to (the Lines row): a
//! command's lines to the client that asked, the USB console or a browser;
//! `stop`, `warning`, `event` and `dwell` lines to every client; `telemetry`
//! and `status` lines to the clients whose `show` asked for them. Who asked
//! is kept per thread ([`to`]): the main loop sets it around each command,
//! and a card job carries its command's into the card's thread. A line
//! printed with nobody's asking goes to the USB console alone. The browsers'
//! copies go to [`crate::web`], which queues them and never waits.
//!
//! **The tap** ([`open_tap`]): while an experiment's folder is open, every
//! line sent here and every command a client sends also becomes a row of the
//! experiment's events.csv (protocol.md, "The CSV files"; crate::journal),
//! made by the experiment crate's `EventsRow`, which keeps the rule of which
//! lines are left out and hides any passphrase.

use std::cell::Cell;
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Mutex, MutexGuard};

use experiment::EventsRow;

use crate::web::{self, Recipients};

/// Microseconds since boot: the time every line carries.
pub fn now_us() -> i64 {
    machine::uptime_us()
}

// --- where a line goes ---------------------------------------------------------

std::thread_local! {
    /// **Who the lines printed on this thread go to**, the broadcast words
    /// aside: the USB console unless [`to`] says otherwise. `thread_local!`
    /// gives each thread its own copy, so the main loop's asker never leaks
    /// into the card's thread's lines, nor the other way round; a `Cell` is
    /// a value that can be swapped through a shared reference, which is all
    /// a thread-local gives.
    static REPLY_TO: Cell<Recipients> = const { Cell::new(Recipients::USB) };

    /// Whether this thread may wait for a slow browser to take its lines:
    /// a card job may ([`to_waiting`]), the main loop never.
    static MAY_WAIT: Cell<bool> = const { Cell::new(false) };
}

/// **Run `work` with its lines going to `recipients`**, then put back who
/// they went to before. The main loop wraps each command in it.
pub fn to<R>(recipients: Recipients, work: impl FnOnce() -> R) -> R {
    let before = REPLY_TO.with(|cell| cell.replace(recipients));
    let result = work();
    REPLY_TO.with(|cell| cell.set(before));
    result
}

/// [`to`], for a card job: its lines go to its command's client, and wait
/// for room when that client is a browser slower than the card (web.rs):
/// `file get` sends 4 KB lines as fast as the card reads.
pub fn to_waiting<R>(recipients: Recipients, work: impl FnOnce() -> R) -> R {
    let before = MAY_WAIT.with(|cell| cell.replace(true));
    let result = to(recipients, work);
    MAY_WAIT.with(|cell| cell.set(before));
    result
}

/// Who a line printed on this thread now would go to: carried into a card
/// job by the command that sends it.
pub fn reply_to() -> Recipients {
    REPLY_TO.with(|cell| cell.get())
}

/// **Every line goes out here**, from any thread: to the USB console when it
/// is among the line's clients, to [`crate::web`] for the browsers, and,
/// while an experiment's folder is open, to its events.csv ([`open_tap`]).
pub fn emit(line: &str) {
    let broadcast = is_broadcast(line);
    let recipients = match broadcast {
        true => Recipients::EVERYONE,
        false => reply_to(),
    };
    send(line, recipients, broadcast);
}

/// **A line of a command's answer, to the client that asked alone**, whatever
/// its name: `experiment points` answers with the run's `dwell` lines, which
/// go to every client as the run makes them, but as an answer belong to the
/// one that asked for them.
pub fn emit_reply(line: &str) {
    send(line, reply_to(), false);
}

/// A line to its clients, and to the open experiment's events.csv.
fn send(line: &str, recipients: Recipients, broadcast: bool) {
    if recipients.usb {
        println!("{line}");
    }
    web::post(recipients, line, MAY_WAIT.with(|cell| cell.get()));
    if TAP_OPEN.load(Ordering::Acquire) {
        // A reply names the one client it went to; a line to every client
        // names none, as it is the board's.
        let client = match broadcast {
            true => None,
            false => recipients.single_name(),
        };
        // `None` for a line events.csv leaves out: the crate's rule.
        if let Some(row) = EventsRow::from_board_line(now_us(), client.as_deref(), line) {
            tap(row);
        }
    }
}

/// `stop`, `warning`, `event` and `dwell` lines go to every client, whoever
/// asked (protocol.md, the Lines row).
fn is_broadcast(line: &str) -> bool {
    let word = match line.split_once(' ') {
        Some((word, _)) => word,
        None => line,
    };
    matches!(word, "stop" | "warning" | "event" | "dwell")
}

/// **`println!` for the stand's lines**: formats the line, then [`emit`]
/// sends it where it belongs. Called as `lines::say!(...)`.
///
/// `macro_rules!` makes a macro, code that writes code where it is called:
/// `$($argument:tt)*` takes whatever was between the parentheses and hands
/// it on to `format!` unchanged. `$crate` is this crate's root, so the call
/// works from any module.
macro_rules! say {
    ($($argument:tt)*) => {
        $crate::lines::emit(&format!($($argument)*))
    };
}

// A macro is visible only below its definition, in this file; `pub(crate)
// use` makes it a path, `lines::say!`, for the rest of the crate.
pub(crate) use say;

// --- the experiment's events.csv ----------------------------------------------

/// **Rows a channel holds before the main loop takes them**: it takes them
/// every pass, about every millisecond, and a line that events.csv keeps is
/// rare -- a reply, a warning, an event -- so a full channel means something
/// printed a burst of them; each row past it is counted lost.
pub const TAP_ROWS: usize = 64;

/// **The way to the open experiment's events.csv**, while one is open:
/// `None` otherwise. A `Mutex` around the sender, as every thread's lines
/// come here; it is held only for a `try_send`, which never waits.
static TAP: Mutex<Option<SyncSender<EventsRow>>> = Mutex::new(None);

/// Whether the tap is open: looked at by every line before the lock, so that
/// a line sent while no experiment runs costs one load.
static TAP_OPEN: AtomicBool = AtomicBool::new(false);

/// Rows lost to a full channel since the tap opened.
static TAP_LOST: AtomicU32 = AtomicU32::new(0);

/// The tap's sender, locked; a poisoned lock is taken anyway, as readings.rs
/// says why: plain data a panic cannot leave half-built.
fn lock_tap() -> MutexGuard<'static, Option<SyncSender<EventsRow>>> {
    match TAP.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// **Open the tap**: from now on every line and every command becomes a row,
/// on the channel answered here, which the journal drains each pass.
/// `sync_channel` makes a channel of a fixed size, whose `try_send` answers
/// at once whether there was room: [`emit`] never waits on it.
pub fn open_tap() -> Receiver<EventsRow> {
    let (sender, receiver) = mpsc::sync_channel(TAP_ROWS);
    *lock_tap() = Some(sender);
    TAP_LOST.store(0, Ordering::Relaxed);
    TAP_OPEN.store(true, Ordering::Release);
    receiver
}

/// **Close the tap**: the experiment's folder is closed.
pub fn close_tap() {
    TAP_OPEN.store(false, Ordering::Release);
    *lock_tap() = None;
}

/// **Whether the tap is open**: an experiment's folder takes every line.
pub fn tapping() -> bool {
    TAP_OPEN.load(Ordering::Acquire)
}

/// **A command a client sent**, as a row: `client` its name, `usb` or
/// `browser3`. The crate leaves `heartbeat` out, and hides a passphrase.
pub fn tap_command(client: &str, line: &str) {
    if !tapping() {
        return;
    }
    if let Some(row) = EventsRow::from_command(now_us(), client, line) {
        tap(row);
    }
}

/// One row into the channel, or counted lost when it is full.
fn tap(row: EventsRow) {
    let tap = lock_tap();
    let sent = match tap.as_ref() {
        Some(sender) => sender.try_send(row).is_ok(),
        // Closed since the look at TAP_OPEN: nothing to journal it in.
        None => true,
    };
    if !sent {
        TAP_LOST.fetch_add(1, Ordering::Relaxed);
    }
}

/// **The rows lost since the last look**, counted afresh from 0.
pub fn take_tap_lost() -> u32 {
    TAP_LOST.swap(0, Ordering::Relaxed)
}

// --- the lines every command uses ---------------------------------------------

/// `ok <command>`, with its fields when there are any.
pub fn ok(command: &str, fields: &str) {
    match fields.is_empty() {
        true => say!("ok {command}"),
        false => say!("ok {command} {fields}"),
    }
}

/// `error <command> code=<code> text=<words>`.
pub fn error(command: &str, code: &str, text: &str) {
    say!("error {command} code={code} text={text}");
}

/// `warning time_us=<n> code=<code> text=<words>`: something is wrong, and the
/// motor runs on.
pub fn warning(code: &str, text: &str) {
    say!("warning time_us={} code={code} text={text}", now_us());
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
