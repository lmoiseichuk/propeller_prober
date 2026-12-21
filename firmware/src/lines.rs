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
//! **On USB a line goes out whole** ([`usb_line`]): the line and its end in
//! one write, under std's lock on stdout, so that no other line, the
//! firmware's or one of ESP-IDF's own log lines, lands inside it. A file's
//! pieces ([`emit_piece`]) go to the driver instead, and wait for the host
//! rather than lose a byte.
//!
//! **The tap** ([`open_tap`]): while an experiment's folder is open, every
//! line sent here and every command a client sends also becomes a row of the
//! experiment's events.csv (protocol.md, "The CSV files"; crate::journal),
//! made by the experiment crate's `EventsRow`, which keeps the rule of which
//! lines are left out and hides any passphrase.

use std::cell::Cell;
use std::fmt;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::sys;
use experiment::EventsRow;

use crate::channels::{self, Receiver, SyncSender};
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
        usb_line(line);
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

// --- the USB console's writes -------------------------------------------------
//
// **How a line reaches the host.** Rust's `println!` writes into std's
// stdout, a `LineWriter` behind one lock for every thread of the program,
// and the `LineWriter` hands each line to ESP-IDF's VFS with `write`. The
// VFS has the USB Serial/JTAG driver behind it (garden's terminal installs
// it at boot, with a transmit ring of 256 bytes), and passes it the line
// one byte at a time, each byte with ESP-IDF's rule for a host that has
// stopped reading (usb_serial_jtag_vfs.c, `usbjtag_tx_char_via_driver`): a
// byte that finds the ring full waits up to 50 ms for room, and when that
// wait runs out, it and every byte after it are dropped at once, without a
// wait, until one finds room again. The `write` still answers that it wrote
// them all. A host that pauses for 50 ms, its own buffers of a few KB full,
// therefore loses the middle of whatever line is going out, silently.
//
// ESP-IDF's own log lines, from its C components, go through the same VFS
// `write`, which holds a lock of its own for the whole of one call: so a
// line written in one call is never split by one of theirs, but a line in
// two calls can be. `println!` makes two calls of a line longer than its
// buffer's 1,024 bytes, the line and then its end.

/// **How long a piece of a file waits for the host to take some of it**,
/// in ms: a host that has taken nothing for this long has stopped reading,
/// and the file stops there ([`emit_piece`]). The host's buffers hold a few
/// KB, tens of ms at the console's speed, so a host paused for less than
/// this loses nothing; and a main-loop line waits behind a stalled piece
/// for at most this, once.
pub const USB_STALL_MS: u64 = 500;

/// [`USB_STALL_MS`] in FreeRTOS ticks, as the driver takes its waits.
/// `TickType::new_millis` is a `const fn`, so the compiler works it out.
const USB_STALL_TICKS: sys::TickType_t = TickType::new_millis(USB_STALL_MS).ticks();

/// **Bytes handed to the driver at a time**: one USB packet's worth, 64,
/// which any transmit ring holds. The driver answers when the whole part is
/// in its ring, or with nothing when the wait ran out.
const USB_PART: usize = 64;

/// **Set while the host holds the start of a line without its end**: a
/// piece that stalled part-way. The next USB line then starts with a line
/// end of its own, so that it is not read as the rest of the cut one.
///
/// **Cleared only once that line end is in the driver's ring**, not when a
/// line merely tries to send it. The first line after a stall is the
/// `error file code=stalled` reply, written while the host still takes
/// nothing: through the VFS, its 50 ms rule would drop the line end with
/// the reply, and the line after it would then run into the cut one.
/// Read and written only under std's lock on stdout, as every USB line is
/// written, so a load and a store never race another thread's.
static USB_LINE_CUT: AtomicBool = AtomicBool::new(false);

/// **The USB console stopped taking a line**: what [`emit_piece`] answers
/// when the host took nothing of it for [`USB_STALL_MS`].
pub struct Stalled;

/// **A line to the USB console in one write**: the line and its end
/// together, so that the VFS's lock keeps ESP-IDF's log lines out of it,
/// under std's lock on stdout, which every other line of the firmware, and
/// garden's `say!`, takes too.
fn usb_line(line: &str) {
    let mut stdout = std::io::stdout().lock();
    // A guard clause: a cut line is ended first, straight to the driver
    // ([`end_cut_line`]), and while the host takes not even that, this line
    // is dropped. The VFS would drop it too, ring full, after its 50 ms wait;
    // and any of it that got in would run into the cut line.
    if USB_LINE_CUT.load(Ordering::Acquire) {
        // Whatever std still holds goes before the line end, in order.
        let _ = stdout.flush();
        if !end_cut_line() {
            return;
        }
        USB_LINE_CUT.store(false, Ordering::Release);
    }
    let mut whole = Vec::with_capacity(line.len() + 1);
    whole.extend_from_slice(line.as_bytes());
    // The VFS turns this into CR LF, as ESP-IDF's console setting asks.
    whole.push(b'\n');
    // One `write_all` of bytes that end in a line end: std's `LineWriter`
    // hands them to the VFS in one `write`, its own buffer being empty.
    // A write that fails is not worth a panic, as `println!` would make
    // of it: the line is lost either way, and the board runs on.
    let _ = stdout.write_all(&whole);
}

/// **A cut line's end, CR LF, straight to the driver**, without waiting:
/// whether the driver took it. No wait, because any thread's line comes
/// here, the main loop's among them, and while the host is gone a wait
/// would be paid by every line. Only [`usb_line_patiently`] sets
/// [`USB_LINE_CUT`], and only with the driver installed, so the driver is
/// there to take it.
fn end_cut_line() -> bool {
    let end: &[u8] = &b"\r\n"[..];
    // SAFETY: the driver copies the two bytes into its ring before it
    // returns and keeps no pointer to them; `cast` turns the byte pointer
    // into the `const void *` its C signature takes.
    let taken = unsafe { sys::usb_serial_jtag_write_bytes(end.as_ptr().cast(), end.len(), 0) };
    taken > 0
}

/// **A piece of a file**, a `file_data` or `file_end` line (files.rs), to
/// the client that asked, as any reply. **On USB from a card job it waits
/// for the host instead of losing bytes** ([`usb_line_patiently`]), and
/// answers [`Stalled`] when the host took nothing for [`USB_STALL_MS`]; the
/// caller then stops the file. events.csv takes neither line (the
/// experiment crate's rule), so a piece goes to no tap.
pub fn emit_piece(line: &str) -> Result<(), Stalled> {
    let recipients = reply_to();
    let patient = MAY_WAIT.with(|cell| cell.get());
    let written = match (recipients.usb, patient) {
        (true, true) => usb_line_patiently(line),
        (true, false) => {
            usb_line(line);
            Ok(())
        }
        (false, _) => Ok(()),
    };
    web::post(recipients, line, patient);
    written
}

/// **A line to the USB console with no byte lost**: straight to the
/// driver, past the VFS and its 50 ms rule, a packet's worth at a time, each
/// part waiting up to [`USB_STALL_TICKS`] for room in the ring. Under std's
/// lock on stdout, so the firmware's other lines wait for this one whole.
///
/// **ESP-IDF's own log lines do not take that lock**, and one printed while
/// a piece goes out can land between two of its parts; the host then finds
/// the piece unreadable, names it, and fails the file (tools/console.py).
/// They are rare once the board has started: the Wi-Fi's events.
fn usb_line_patiently(line: &str) -> Result<(), Stalled> {
    // SAFETY: reads the driver's own record of whether it was installed.
    let installed = unsafe { sys::usb_serial_jtag_is_driver_installed() };
    // A guard clause: without the driver the VFS writes to the hardware
    // itself, and that is all there is.
    if !installed {
        usb_line(line);
        return Ok(());
    }
    let mut stdout = std::io::stdout().lock();
    // Whatever std still holds of an unfinished line goes first, so that
    // the bytes reach the host in the order they were written.
    let _ = stdout.flush();
    // The driver writes bytes as they are, with no CR added, so the line
    // ends as the VFS would end it: CR LF. `&[..]` makes each a slice, the
    // type every part has.
    let cut_waiting = USB_LINE_CUT.load(Ordering::Acquire);
    let start: &[u8] = match cut_waiting {
        true => &b"\r\n"[..],
        false => &[],
    };
    let end: &[u8] = &b"\r\n"[..];
    // The parts in order: the end of a cut line before, if one is waiting,
    // then the line a packet's worth at a time, then its own end.
    // `chunks` cuts a slice into slices of at most that many bytes, and
    // `chain` runs one iterator after another.
    let parts = std::iter::once(start).chain(line.as_bytes().chunks(USB_PART)).chain(std::iter::once(end));
    let mut begun = false;
    for part in parts {
        // The driver refuses an empty part, with an error in the log.
        if part.is_empty() {
            continue;
        }
        // SAFETY: the driver copies the part into its ring before it
        // returns and keeps no pointer to it; `cast` turns the byte pointer
        // into the `const void *` its C signature takes.
        let taken = unsafe { sys::usb_serial_jtag_write_bytes(part.as_ptr().cast(), part.len(), USB_STALL_TICKS) };
        if taken <= 0 {
            // Nothing taken in the whole wait. The host holds a line
            // without its end when part of this one went, or when the cut
            // line before it is still waiting for the end that did not go:
            // either way, the next line starts by ending it.
            USB_LINE_CUT.store(begun || cut_waiting, Ordering::Release);
            return Err(Stalled);
        }
        begun = true;
    }
    // Every part went, a waiting line end among them.
    USB_LINE_CUT.store(false, Ordering::Release);
    Ok(())
}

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
    let (sender, receiver) = channels::sync_channel(TAP_ROWS);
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
