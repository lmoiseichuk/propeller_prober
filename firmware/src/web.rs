//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stand's web server** (doc/protocol.md, "Transport": the Wi-Fi,
//! Liveness and Lines rows): ESP-IDF's HTTP server on port 80 of the access
//! point's address ([`crate::wifi`] starts it), with these routes, matched in
//! this order:
//!
//! | Route | What it does |
//! |---|---|
//! | `/ws` | the WebSocket: the console's lines, one per text frame, both ways |
//! | `GET /files/<path>` | a file from the card, streamed; `?download=1` asks the browser to save it |
//! | `GET /pack` | a ZIP of experiments or of a folder (pack.rs), streamed |
//! | `GET /noise` | bytes from RAM, the radio's load test |
//! | `GET /assets/<path>` | a file of the pages, from the board's flash (pages.rs) |
//! | `GET /console` | the plain console, for when the pages fail |
//! | `GET /<view>` | the pages' one document, at each view's address: `/`, `/setup`, `/run`, `/experiments`, `/results/<id>`, `/device`; `/` is the plain console in a firmware built without pages |
//!
//! ## The captive portal's redirect
//!
//! **A page asked for by any other host name goes to the home page** at the
//! stand's address: a view, `/console`, or a path no route serves. A phone
//! that joins the stand's network asks for a page of its maker's --
//! `/generate_204`, `/hotspot-detect.html`, `/connecttest.txt` -- to learn
//! whether the internet is there, and dns.rs's responder has sent it here,
//! so its `Host` names that maker's server. That request is answered `302
//! Found` with the home page's address, which tells the phone the network
//! has a portal: it opens the home page by itself, in its captive-portal
//! window. A view goes the same way, as when someone types
//! `http://example.com/` to bring the portal up: served under that name, its
//! script would open the WebSocket from it, and the handshake's `Origin`
//! check, which takes the stand's own pages alone, would refuse it, leaving
//! a page that never connects. At the stand's own address the pages are
//! served, and a path no route serves stays `404 Not Found`
//! ([`captive::redirected`] decides which host is the stand's). `/ws`,
//! `/files/`, `/pack`, `/noise` and `/assets/` answer whatever the host: the
//! pages that ask for them are the stand's own, at its address.
//!
//! ## The hand-off with the main loop
//!
//! **Commands run on the main loop only** ([`crate::console::Stand`]): the
//! server's task never calls into it. A browser's line is queued here as an
//! [`Incoming`], with the client it came from, and the main loop takes it
//! with [`next_line`] as it takes the USB console's lines. Its replies come
//! back through [`crate::lines`], which hands every line meant for a browser
//! to [`post`]: that queues it for each client it is meant for, and the
//! sender thread writes the queues to the sockets. Nothing the main loop
//! does here waits for the network.
//!
//! ## Who gets a line
//!
//! [`Recipients`] names them: the USB console and each browser, a browser by
//! its slot and the number its session got when it opened, so that a reply
//! never reaches a later session that took the same slot. lines.rs decides
//! who; this file delivers. Each browser's queue is bounded: past 8 KB the
//! `telemetry` and `status` lines are dropped for that browser (the next one
//! it gets carries `link_drop` in its flags, and the main loop says
//! `link_full` once), past 64 KB of lines that may not be dropped, the
//! browser is closed.
//!
//! ## Threads
//!
//! All of them on core 0, the system's (crate::cores), with the Wi-Fi's
//! tasks and lwIP's; the main loop, which runs the browsers' lines, is on
//! core 1.
//!
//! - **the server's task**, ESP-IDF's, at priority 5: the handlers below,
//!   the WebSocket's frames, and every write to a WebSocket's socket, which
//!   the sender queues to it;
//! - **`ws_out`**: takes the queued lines, and every 500 ms a ping for each
//!   browser, and hands each browser's batch to the server's task;
//! - **`download`**: streams one file at a time from the card, on its own
//!   socket, so the server's task goes on serving the WebSockets meanwhile.
//!
//! ## Raw ESP-IDF, not esp-idf-svc's server
//!
//! esp-idf-svc 0.53's WebSocket handler never sees the handshake on ESP-IDF
//! 5.5, so it cannot check the `Origin`, and its responses are chunked, which
//! a 4 MB download with a known length does not want. So the server is
//! ESP-IDF's own, set up field by field as card.rs sets up the SD host, and
//! each handler is an `extern "C"` function the server calls.

use core::ffi::{c_char, c_void, CStr};
use std::collections::VecDeque;
use std::ffi::CString;
use std::fs::{self, File};
use std::io::Read;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{self, esp};

use crate::captive;
use crate::channels::{self, Receiver, SyncSender, TrySendError};
use crate::cores;
use crate::drivers::dma_memory;
use crate::files;
use crate::journal;
use crate::lines;
use crate::pack;
use crate::pages;
use crate::placement::{self, DmaBlock, Stack};
use crate::report;

// --- sizes and limits --------------------------------------------------------------

/// Browsers on the WebSocket at once: one for each station the access point
/// takes.
pub const MAX_CLIENTS: usize = 4;

/// The longest line a browser may send (protocol.md: 200 bytes). A longer
/// frame closes its WebSocket.
const LONGEST_CLIENT_LINE: usize = 200;

/// How often each browser is pinged (protocol.md, the Liveness row).
const PING_EVERY: Duration = Duration::from_millis(500);

/// A browser's queue past which its `telemetry` and `status` lines are
/// dropped (protocol.md: "dropped for a client whose queue is full").
const DROP_ABOVE_BYTES: usize = 8 * 1024;

/// A browser's queue past which it is closed: replies and broadcast lines
/// are never dropped, so a browser that takes none of them goes.
const CLOSE_ABOVE_BYTES: usize = 64 * 1024;

/// A browser's queue past which a thread that may wait, a card job's, waits
/// for room before it adds a line: `file get`'s 4 KB lines and a long
/// `file list` then go at the browser's pace instead of filling its queue.
/// Below DROP_ABOVE_BYTES by more than the longest line (4,200 bytes), so
/// that a patient job never pushes its own browser's queue into the drop
/// zone, where its `telemetry` and `status` lines would go.
const WAIT_ABOVE_BYTES: usize = 3 * 1024;

/// How long such a thread waits for room, at most, for one line.
const ROOM_PATIENCE: Duration = Duration::from_secs(5);

/// Browsers' lines waiting for the main loop, all browsers together. The
/// main loop takes them every millisecond, so this fills only when it is
/// stuck; a line that finds it full is answered `busy`.
const WAITING_LINES: usize = 16;

/// The bytes of frames taken from one browser's queue for one batch, at
/// least one line whatever its length: each write then costs the server's
/// task a send of a few KB at most.
const BATCH_BYTES: usize = 4 * 1024;

/// The most bytes a line's frame adds before its text: a line of up to
/// 65,535 bytes has a 4-byte header (RFC 6455, 5.2), and the board's lines
/// are at most 4,200.
const FRAME_HEADER_MOST: usize = 4;

/// How soon the sender tries again for a browser whose last batch did not
/// all go.
const RETRY_EVERY: Duration = Duration::from_millis(20);

/// How long a browser's unsent bytes may make no progress before it is
/// closed: the link has gone, or the browser no longer reads.
const STALL_CLOSE: Duration = Duration::from_secs(5);

/// **How long one write to a WebSocket may block the server's task.** Its
/// sockets keep ESP-IDF's 5 s otherwise, and one phone that walked away would
/// then hold the one task, and every other browser's pings, for 5 s.
const SEND_TIMEOUT_US: i64 = 200_000;

/// How long the sender waits for the server's task to have taken a batch
/// before it gives the browser up: the writes never wait for the network,
/// so only a stuck server takes this long.
const DELIVERY_PATIENCE: Duration = Duration::from_secs(5);

/// The server's sessions: 4 WebSockets and a browser's parallel requests.
/// ESP-IDF keeps 3 sockets more for itself, so lwIP needs 15
/// (CONFIG_LWIP_MAX_SOCKETS, sdkconfig.defaults).
const SESSIONS: u16 = 12;

/// The routes: seven, and room for one more.
const ROUTES: u16 = 8;

/// The server task's stack: the handlers format text and hold a client's
/// line on it. **In PSRAM**, with the pages thread's and the sender's
/// (crate::placement, "Threads on PSRAM stacks"): lwIP copies their bytes
/// with the CPU, the pages come from flash through the cache, a line goes to
/// the main loop to run, and a file to the download thread to read, so none
/// of the three reaches a flash operation or reads the card.
const SERVER_STACK_BYTES: usize = 10 * 1024;

/// The sender's stack, and the downloader's, which reads the card through
/// FatFs and the SD driver as the card's thread does: the downloader's in
/// internal RAM, as no card read lands in PSRAM.
const SENDER_STACK_BYTES: usize = 6 * 1024;
const DOWNLOAD_STACK_BYTES: usize = 8 * 1024;

/// **A download's chunk**, in internal RAM on a cache line: read whole from the card, then sent.
/// The card and the C6 share the P4's one SDMMC host, and its driver lets one transfer onto it at
/// a time (`sdmmc_host_do_transaction` holds one lock for both slots), so a card read waits for
/// the C6's transfer in flight and the other way round, with no pause of this firmware's between
/// them: with a pause of 60 ms before each card read, a download ran at half the rate, 470 KB/s
/// against 940 without. Internal RAM, as no read of the card lands in PSRAM (crate::placement,
/// the P4's erratum APM-560).
const CHUNK_BYTES: usize = 64 * 1024;

/// **The shortest chunk a download runs with: 4 KB**, as `card test`'s shortest piece. The chunk
/// is internal RAM that the DMA reaches (crate::placement, `DmaBlock`), asked of the heap when the
/// download thread starts, as the access point comes up: the longest of 64, 32, 16, 8 and 4 KB
/// free in one piece, so that a heap with no 64 KB in one piece then gives slower downloads, never
/// an end of the program, as a `Vec` std's allocator could not have would. A chunk shorter than
/// 64 KB is asked again at each download for a longer one, kept until the heap gives it
/// ([`longer_chunk`]). Without even 4 KB, each download asks again, and is answered `503` while
/// there is none.
const LEAST_CHUNK_BYTES: usize = 4 * 1024;

/// **The download chunk's length**, in bytes, 0 while the download thread holds none: kept by that
/// thread each time it takes its chunk or a longer one ([`serve_downloads`]), read by the `memory`
/// command (crate::memory). The chunk is held for good and grows to the longest piece of the RAM
/// the DMA reaches that the heap gives, up to [`CHUNK_BYTES`], so RAM freed in that memory can show
/// here first, as a longer chunk, rather than as free bytes: `memory` lists the two together. An
/// atomic, as a `static` may change only through one or a lock, and a lock is more than a length
/// needs.
static CHUNK_HELD_BYTES: AtomicUsize = AtomicUsize::new(0);

/// The download chunk's length now, in bytes; 0 while none is held.
pub fn chunk_held_bytes() -> usize {
    CHUNK_HELD_BYTES.load(Ordering::Acquire)
}

/// Keep the length of the chunk held, or 0 for none, for [`chunk_held_bytes`].
fn note_chunk(chunk: &Option<DmaBlock>) {
    let length = match chunk {
        Some(block) => block.length(),
        None => 0,
    };
    CHUNK_HELD_BYTES.store(length, Ordering::Release);
}

/// Fill `bytes` from a file, as far as it goes: a short read is not its end.
pub(crate) fn read_full(file: &mut File, bytes: &mut [u8]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < bytes.len() {
        match file.read(&mut bytes[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

/// WebSocket opcodes (RFC 6455, 5.2), each in a frame's first byte with the
/// FIN bit, 0x80: a frame here is always whole.
const FRAME_FINAL: u8 = 0x80;
const OPCODE_TEXT: u8 = 0x1;
const OPCODE_PING: u8 = 0x9;

// --- who a line is for ---------------------------------------------------------------

/// **One network client's session**: its slot, 0 to 3, its number, counted
/// from 1 since boot, and its kind, which together name it, `browser<number>`
/// or `telnet<number>` (protocol.md: `usb`, `browser1` ...). `Copy`: plain
/// values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ClientId {
    pub slot: usize,
    pub number: u32,
    pub kind: Kind,
}

/// What kind of network client a session is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A browser on the WebSocket, `/ws`: lines in frames, pinged.
    Browser,
    /// A telnet console on port 23 (telnet.rs): plain lines, never pinged,
    /// lost when its connection closes.
    Telnet,
}

impl ClientId {
    /// Its name in the lines: `browser3`, `telnet4`.
    pub fn name(&self) -> String {
        match self.kind {
            Kind::Browser => format!("browser{}", self.number),
            Kind::Telnet => format!("telnet{}", self.number),
        }
    }
}

/// In [`Recipients::browsers`], every session the slot holds.
const ANY_SESSION: u32 = u32::MAX;

/// **Who a line goes to**: the USB console or not, and for each browser slot
/// the session that gets it, 0 for none, with whether that session is a
/// telnet console's. `Copy`, so lines.rs can keep it in a thread's `Cell` and
/// carry it into a card job.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipients {
    pub usb: bool,
    pub browsers: [u32; MAX_CLIENTS],
    /// For each slot, whether its session is a telnet console's: only for a
    /// reply's name in an experiment's events.csv ([`Recipients::single_name`]).
    telnet: [bool; MAX_CLIENTS],
}

impl Recipients {
    /// Nobody.
    pub const NOBODY: Recipients = Recipients { usb: false, browsers: [0; MAX_CLIENTS], telnet: [false; MAX_CLIENTS] };

    /// The USB console alone: every line that is no one's reply.
    pub const USB: Recipients = Recipients { usb: true, browsers: [0; MAX_CLIENTS], telnet: [false; MAX_CLIENTS] };

    /// The USB console and every browser: `stop`, `warning`, `event` and
    /// `dwell` lines (protocol.md, the Lines row).
    pub const EVERYONE: Recipients = Recipients { usb: true, browsers: [ANY_SESSION; MAX_CLIENTS], telnet: [false; MAX_CLIENTS] };

    /// One browser alone.
    pub fn browser(client: ClientId) -> Recipients {
        Recipients::NOBODY.and_browser(client)
    }

    /// These, and one browser more.
    pub fn and_browser(mut self, client: ClientId) -> Recipients {
        if client.slot < MAX_CLIENTS {
            self.browsers[client.slot] = client.number;
            self.telnet[client.slot] = client.kind == Kind::Telnet;
        }
        self
    }

    /// **The one client these are, by its name in the lines**: `usb`,
    /// `browser3`, `telnet4`; `None` for nobody, for several, and for every
    /// browser. An experiment's events.csv names the client a reply went to
    /// with it (crate::lines).
    pub fn single_name(&self) -> Option<String> {
        let mut name = match self.usb {
            true => Some("usb".to_string()),
            false => None,
        };
        for slot in 0..MAX_CLIENTS {
            let number = self.browsers[slot];
            if number == 0 {
                continue;
            }
            // A second client, or every session of a slot: no one name.
            if name.is_some() || number == ANY_SESSION {
                return None;
            }
            let kind = match self.telnet[slot] {
                true => Kind::Telnet,
                false => Kind::Browser,
            };
            name = Some(ClientId { slot, number, kind }.name());
        }
        name
    }

    /// Whether the line goes to nobody at all.
    pub fn nobody(&self) -> bool {
        !self.usb && !self.any_browser()
    }

    /// Whether any browser is among them.
    fn any_browser(&self) -> bool {
        self.browsers.iter().any(|&number| number != 0)
    }

    /// Whether this browser's session is among them.
    fn includes(&self, client: ClientId) -> bool {
        match self.browsers.get(client.slot) {
            Some(&ANY_SESSION) => true,
            Some(&number) => number == client.number,
            None => false,
        }
    }
}

/// **A browser's line, for the main loop**: run there as the USB console's
/// are, its replies to `client`.
pub struct Incoming {
    pub client: ClientId,
    pub line: String,
}

/// **What the main loop sees of a browser's session**, for `clients`, the
/// liveness rule and the `client` events.
#[derive(Clone, Copy, Debug)]
pub struct Session {
    pub client: ClientId,
    /// The browser's IPv4 address.
    pub address: [u8; 4],
    /// When its WebSocket opened, and when anything was last heard from it:
    /// a pong, or a line. Microseconds since boot.
    pub opened_us: i64,
    pub last_heard_us: i64,
    /// The longest silence between two things heard, in ms: about 500 for a
    /// browser that answers every ping.
    pub longest_gap_ms: i64,
    /// Being closed: lost, or gone over its queue.
    pub closing: bool,
}

impl Session {
    /// The address as the lines print it.
    pub fn address_text(&self) -> String {
        Ipv4Addr::from(self.address).to_string()
    }
}

// --- the sessions, shared by every thread here --------------------------------------

/// Whether `link_full` is to be said for a browser.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkFull {
    /// Its queue has room.
    Clear,
    /// Lines were dropped: the main loop is to say so.
    ToSay,
    /// Said; said again only after the queue has drained.
    Said,
}

/// One browser's session.
struct Client {
    id: ClientId,
    /// Its socket, which the server's task owns; used only there.
    fd: i32,
    address: [u8; 4],
    opened_us: i64,
    last_heard_us: i64,
    longest_gap_ms: i64,
    /// Its lines, waiting for the sender, and their bytes.
    outgoing: VecDeque<String>,
    queued_bytes: usize,
    /// `telemetry` or `status` lines were dropped since the last it got: the
    /// next one carries `link_drop`.
    dropped: bool,
    link_full: LinkFull,
    /// Its close is under way: no more lines for it.
    closing: bool,
    /// Its close was handed to the server's task; until then the sender
    /// tries again, as ESP-IDF's queue of work can be full.
    close_queued: bool,
    /// Whether it has sent a line: a page speaks first (protocol.md, the
    /// Lines row), so no line goes to it before, the broadcast ones included.
    spoke: bool,
    /// The bytes of frames that did not all go in the last write: they go
    /// first in the next, as a frame cut short must be finished before any
    /// other starts on the same socket.
    unsent: Vec<u8>,
    /// Since when its unsent bytes have made no progress at all.
    stalled_since: Option<Instant>,
}

/// Everything the threads share: the browsers' sessions, by slot, and their
/// lines waiting for the main loop.
struct Shared {
    clients: [Option<Client>; MAX_CLIENTS],
    incoming: VecDeque<Incoming>,
}

/// **One lock for all of it, held only briefly, and never across a call to
/// the server**: the server's task takes it in its handlers, so a thread
/// that held it while waiting for that task would wait for ever.
static SHARED: Mutex<Shared> =
    Mutex::new(Shared { clients: [None, None, None, None], incoming: VecDeque::new() });

/// Wakes the sender when a line is queued.
static WORK: Condvar = Condvar::new();

/// Wakes a thread waiting for room in a browser's queue, when the sender has
/// taken lines out.
static ROOM: Condvar = Condvar::new();

/// The count of browsers' lines waiting, so the main loop takes no lock
/// while there are none, which is nearly always.
static WAITING: AtomicUsize = AtomicUsize::new(0);

/// The next session's number.
static NEXT_NUMBER: AtomicU32 = AtomicU32::new(1);

/// The running server, as a pointer-sized number, 0 while it does not run.
/// `httpd_handle_t` is a raw pointer, which may not sit in a `static`; the
/// handle is only ever handed back to ESP-IDF, so a number carries it as
/// well (garden's portal does the same).
static SERVER: AtomicUsize = AtomicUsize::new(0);

/// The stand's address, for the Origin check -- the board's own page comes
/// from `http://<address>` -- and for the captive portal's redirect, which
/// sends a phone there.
static ADDRESS: AtomicU32 = AtomicU32::new(0);

/// The shared state, locked, a poisoned lock taken anyway (readings.rs's
/// rule: plain values a panic cannot leave half-built).
fn lock() -> MutexGuard<'static, Shared> {
    match SHARED.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// The server's handle, null while it does not run.
fn server() -> sys::httpd_handle_t {
    SERVER.load(Ordering::Acquire) as sys::httpd_handle_t
}

// --- the main loop's side --------------------------------------------------------------

/// **Queue a line for the browsers among `recipients`.** Called by
/// lines.rs for every line, from any thread. It never waits for the network;
/// with `patient`, which only a card job's lines are, it waits a little for
/// room in a browser's queue (WAIT_ABOVE_BYTES), never on the main loop.
pub fn post(recipients: Recipients, line: &str, patient: bool) {
    // Nearly every line while no browser is connected: nothing to do.
    if !recipients.any_browser() {
        return;
    }
    let droppable = is_droppable(line);
    let mut to_close: Vec<(ClientId, i32)> = Vec::new();
    {
        let mut shared = lock();
        if patient && !droppable {
            let deadline = Instant::now() + ROOM_PATIENCE;
            while crowded(&shared, recipients) {
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                // Lets the lock go while it waits, and takes it again.
                shared = match ROOM.wait_timeout(shared, deadline - now) {
                    Ok((guard, _)) => guard,
                    Err(poisoned) => poisoned.into_inner().0,
                };
            }
        }
        for client in shared.clients.iter_mut().flatten() {
            if client.closing || !recipients.includes(client.id) {
                continue;
            }
            // Nothing before a browser's first line, unless it is that line's
            // own answer, addressed to its session alone.
            if !client.spoke && recipients.browsers[client.id.slot] == ANY_SESSION {
                continue;
            }
            let after = client.queued_bytes + client.unsent.len() + line.len();
            if droppable && after > DROP_ABOVE_BYTES {
                client.dropped = true;
                if client.link_full == LinkFull::Clear {
                    client.link_full = LinkFull::ToSay;
                }
                continue;
            }
            if !droppable && after > CLOSE_ABOVE_BYTES {
                client.closing = true;
                to_close.push((client.id, client.fd));
                continue;
            }
            // The first periodic line after some were dropped says so.
            let text = match droppable && client.dropped {
                true => {
                    client.dropped = false;
                    with_link_drop(line)
                }
                false => line.to_string(),
            };
            client.queued_bytes += text.len();
            client.outgoing.push_back(text);
        }
    }
    WORK.notify_one();
    for (client, fd) in to_close {
        close_on_server(client, fd);
    }
}

/// Whether a browser among `recipients` has more queued than a patient
/// thread adds to.
fn crowded(shared: &Shared, recipients: Recipients) -> bool {
    shared.clients.iter().flatten().any(|client| {
        !client.closing && recipients.includes(client.id) && client.queued_bytes + client.unsent.len() > WAIT_ABOVE_BYTES
    })
}

/// **The next browser's line for the main loop**, if one waits.
pub fn next_line() -> Option<Incoming> {
    if WAITING.load(Ordering::Acquire) == 0 {
        return None;
    }
    let mut shared = lock();
    let incoming = shared.incoming.pop_front();
    WAITING.store(shared.incoming.len(), Ordering::Release);
    incoming
}

/// **Every browser's session as it stands now.**
pub fn sessions() -> Vec<Session> {
    let shared = lock();
    let mut found = Vec::new();
    for client in shared.clients.iter().flatten() {
        found.push(Session {
            client: client.id,
            address: client.address,
            opened_us: client.opened_us,
            last_heard_us: client.last_heard_us,
            longest_gap_ms: client.longest_gap_ms,
            closing: client.closing,
        });
    }
    found
}

/// **Close a browser's session**: lost by the liveness rule. Its slot frees
/// once the server has closed it, and its lines stop at once.
pub fn close(client: ClientId) {
    let fd = {
        let mut shared = lock();
        match shared.clients.get_mut(client.slot) {
            Some(Some(open)) if open.id == client && !open.closing => {
                open.closing = true;
                open.fd
            }
            _ => return,
        }
    };
    close_on_server(client, fd);
}

/// **Close every browser**: `wifi off`.
pub fn close_all() {
    let mut to_close: Vec<(ClientId, i32)> = Vec::new();
    {
        let mut shared = lock();
        for client in shared.clients.iter_mut().flatten() {
            if !client.closing {
                client.closing = true;
                to_close.push((client.id, client.fd));
            }
        }
    }
    for (client, fd) in to_close {
        close_on_server(client, fd);
    }
}

/// **The browsers whose lines were dropped since the last look**, for the
/// main loop's `link_full` warning: each once, until its queue has drained.
pub fn take_link_full() -> Vec<ClientId> {
    let mut full = Vec::new();
    let mut shared = lock();
    for client in shared.clients.iter_mut().flatten() {
        if client.link_full == LinkFull::ToSay {
            client.link_full = LinkFull::Said;
            full.push(client.id);
        }
    }
    full
}

/// Whether the server runs.
pub fn running() -> bool {
    !server().is_null()
}

/// Lines that may be dropped for a slow browser: `telemetry` and `status`.
fn is_droppable(line: &str) -> bool {
    line.starts_with("telemetry ") || line.starts_with("status ")
}

/// The line with `link_drop` added to its flags, its last field in both
/// `telemetry` and `status` lines (protocol.md, the flags row).
fn with_link_drop(line: &str) -> String {
    match line.rsplit_once(" flags=") {
        Some((head, "-")) => format!("{head} flags=link_drop"),
        Some((head, words)) => format!("{head} flags={words},link_drop"),
        None => line.to_string(),
    }
}

// --- the card, between downloads and the console -------------------------------------

/// **Who has the card besides its own thread**: a download, or holders, never
/// both. A holder is a recording, which keeps the card for its whole run, or
/// a card job that unmounts the volume or deletes from it, which claims it on
/// the card's thread as it runs: checked when its command arrived, a download
/// begun since would otherwise read a volume torn down under it.
struct CardClaim {
    downloading: bool,
    /// How many holders: each `hold_card` that answered `true` is undone by
    /// exactly one `release_card`.
    holders: u32,
    /// A restart is on its way: no download may start any more.
    closing: bool,
}

/// One lock for the three, held only to read or change them: a download and
/// a holder can then never both start. A `Mutex` in a `static` is fine in
/// Rust: `Mutex::new` is a `const fn`, so it is built when the firmware is.
static CLAIM: Mutex<CardClaim> = Mutex::new(CardClaim { downloading: false, holders: 0, closing: false });

fn lock_claim() -> MutexGuard<'static, CardClaim> {
    match CLAIM.lock() {
        Ok(guard) => guard,
        // A thread that panicked while holding it left nothing half-done in
        // three plain fields: take the value as it is.
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Why a download was refused.
enum Refused {
    /// A recording, a card job or a restart holds the card.
    Held,
    /// Another download runs.
    Downloading,
}

/// **Hold the card against downloads**: `false`, and nothing held, while a
/// download runs. Each `true` is one hold, undone by one [`release_card`].
pub fn hold_card() -> bool {
    let mut claim = lock_claim();
    if claim.downloading {
        return false;
    }
    claim.holders += 1;
    true
}

/// One hold given back: when the last one goes, downloads may have the card.
pub fn release_card() {
    let mut claim = lock_claim();
    claim.holders = claim.holders.saturating_sub(1);
}

/// **No more downloads, for good**: a restart is coming. The download that
/// runs, if one does, runs on; the restart's job waits for it.
pub fn refuse_downloads() {
    lock_claim().closing = true;
}

/// Whether a download is reading the card: the console answers `busy` at
/// once rather than queue a job that would have to refuse anyway.
pub fn downloading() -> bool {
    lock_claim().downloading
}

/// Claim the card for a download.
fn begin_download() -> Result<(), Refused> {
    let mut claim = lock_claim();
    if claim.downloading {
        return Err(Refused::Downloading);
    }
    if claim.holders > 0 || claim.closing {
        return Err(Refused::Held);
    }
    claim.downloading = true;
    Ok(())
}

/// The download has ended.
fn end_download() {
    lock_claim().downloading = false;
}

// --- the server ------------------------------------------------------------------------

/// **Start the server**, once the access point runs: the sender and the
/// downloader first, then ESP-IDF's server and its seven routes. Once a
/// boot: a later call finds it running.
pub fn start(address: Ipv4Addr) -> Result<(), String> {
    if running() {
        return Ok(());
    }
    ADDRESS.store(u32::from(address), Ordering::Release);
    // The two threads once a boot, even if the server below fails and this
    // is called again: two senders could reorder a browser's lines.
    if !THREADS_STARTED.swap(true, Ordering::AcqRel) {
        start_threads()?;
    }

    // ESP-IDF's HTTPD_DEFAULT_CONFIG(), a C macro bindgen leaves out, field
    // by field, with this server's choices. Every field is written, with no
    // `..Default::default()`, so a field a later ESP-IDF adds stops the build
    // here rather than arriving as a zero.
    let config = sys::httpd_config_t {
        // pthread's default, as the other threads of the system's core have.
        task_priority: 5,
        stack_size: SERVER_STACK_BYTES,
        // Core 0, the system's (crate::cores): ESP-IDF's server takes a core's number, which
        // `cores::number` reads from esp-idf-hal's `Core`; `as i32` is the C field's type.
        core_id: cores::number(cores::SYSTEM) as i32,
        // Zero would ask for a stack from memory with no capabilities, which
        // none has (garden's portal learned this as ESP_ERR_HTTPD_TASK).
        // PSRAM (SERVER_STACK_BYTES): ESP-IDF's server makes its task with
        // xTaskCreatePinnedToCoreWithCaps and deletes it with
        // vTaskDeleteWithCaps whatever these are (its osal.h); only the
        // stack's memory changes, its control block internal as before.
        task_caps: sys::MALLOC_CAP_SPIRAM | sys::MALLOC_CAP_8BIT,
        max_req_hdr_len: sys::CONFIG_HTTPD_MAX_REQ_HDR_LEN as usize,
        max_uri_len: sys::CONFIG_HTTPD_MAX_URI_LEN as usize,
        server_port: 80,
        // The server's own control socket, on the loopback.
        ctrl_port: 32768,
        max_open_sockets: SESSIONS,
        max_uri_handlers: ROUTES,
        max_resp_headers: 8,
        backlog_conn: 5,
        // No purge at the session limit: ESP-IDF picks the session to purge
        // and closes it later without looking again, which could be a
        // download's. Plain replies say `Connection: close` instead, so a
        // browser's page loads give their sessions back at once and the
        // limit is reached only by four WebSockets and a few loads at once.
        lru_purge_enable: false,
        // Seconds, for every socket; WebSockets get SEND_TIMEOUT_US.
        recv_wait_timeout: 5,
        // Seconds, for every socket but the WebSockets: a download's send may
        // wait out a stretch of retries on a weak link, or a phone's power
        // save, before its browser counts as gone. With 5, a download to a
        // host in power save at 8 dBm, about 18 KB/s, ended at 2.7 of 4.3 MB.
        send_wait_timeout: 20,
        global_user_ctx: core::ptr::null_mut(),
        global_user_ctx_free_fn: None,
        global_transport_ctx: core::ptr::null_mut(),
        global_transport_ctx_free_fn: None,
        enable_so_linger: false,
        linger_timeout: 0,
        keep_alive_enable: false,
        keep_alive_idle: 0,
        keep_alive_interval: 0,
        keep_alive_count: 0,
        open_fn: None,
        close_fn: None,
        // `/files/*` needs the wildcard.
        uri_match_fn: Some(sys::httpd_uri_match_wildcard),
    };
    let mut handle: sys::httpd_handle_t = core::ptr::null_mut();
    // SAFETY: the configuration and the handle live on this stack across the
    // call, which copies the configuration.
    if let Err(error) = esp!(unsafe { sys::httpd_start(&mut handle, &config) }) {
        return Err(format!("httpd_start: {error}"));
    }
    SERVER.store(handle as usize, Ordering::Release);
    // The routes, in the order they are matched: the first that fits wins.
    // The views' catch-all last: every other route is tried before it.
    let routes: [(&'static CStr, Handler, bool); 7] = [
        (c"/ws", serve_frame, true),
        (c"/files/*", serve_file, false),
        (c"/pack", serve_pack, false),
        (c"/noise", serve_noise, false),
        (c"/assets/*", serve_asset, false),
        (c"/console", serve_console, false),
        (c"/*", serve_view, false),
    ];
    for (uri, handler, websocket) in routes {
        if let Err(error) = register(handle, uri, handler, websocket) {
            SERVER.store(0, Ordering::Release);
            // SAFETY: the handle httpd_start gave, stopped once.
            unsafe { sys::httpd_stop(handle) };
            return Err(format!("route {} not registered: {error}", uri.to_string_lossy()));
        }
    }
    Ok(())
}

/// Whether the sender and the downloader have been started.
static THREADS_STARTED: AtomicBool = AtomicBool::new(false);

/// Start the download thread and the WebSocket's sender, which wait for work
/// for as long as the firmware runs.
fn start_threads() -> Result<(), String> {
    let (downloads, incoming_downloads) = channels::sync_channel::<Download>(1);
    // On internal RAM, as it reads the card (crate::placement, "Threads on PSRAM stacks"); the
    // pages and the WebSocket's sender on PSRAM. All three on the system's core.
    let spawned = placement::spawn("wifi", c"download", DOWNLOAD_STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Internal, move || {
        serve_downloads(incoming_downloads)
    });
    if let Err(error) = spawned {
        return Err(format!("the download thread did not start: {error}"));
    }
    *lock_downloads() = Some(downloads);
    let (page_replies, incoming_pages) = channels::sync_channel::<PageReply>(PAGES_WAITING);
    let spawned = placement::spawn("wifi", c"pages", PAGES_STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Psram, move || {
        serve_pages(incoming_pages)
    });
    if let Err(error) = spawned {
        return Err(format!("the pages thread did not start: {error}"));
    }
    match PAGE_REPLIES.lock() {
        Ok(mut guard) => *guard = Some(page_replies),
        Err(poisoned) => *poisoned.into_inner() = Some(page_replies),
    }
    let spawned = placement::spawn("wifi", c"ws_out", SENDER_STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Psram, send_lines);
    match spawned {
        Ok(_) => Ok(()),
        Err(error) => Err(format!("the WebSocket's sender did not start: {error}")),
    }
}

/// A handler, as ESP-IDF calls it: the request, and `ESP_OK`, or an error
/// that closes the session.
type Handler = unsafe extern "C" fn(*mut sys::httpd_req_t) -> sys::esp_err_t;

/// Register one GET route, every field of ESP-IDF's descriptor written out.
fn register(handle: sys::httpd_handle_t, uri: &'static CStr, handler: Handler, websocket: bool) -> Result<(), sys::EspError> {
    let descriptor = sys::httpd_uri_t {
        uri: uri.as_ptr(),
        method: sys::http_method_HTTP_GET,
        handler: Some(handler),
        user_ctx: core::ptr::null_mut(),
        is_websocket: websocket,
        // Pings and closes are answered by ESP-IDF; pongs still reach the
        // handler, which is how the browsers' liveness is heard.
        handle_ws_control_frames: false,
        supported_subprotocol: core::ptr::null(),
        ws_pre_handshake_cb: match websocket {
            true => Some(check_handshake),
            false => None,
        },
        ws_post_handshake_cb: match websocket {
            true => Some(open_session),
            false => None,
        },
    };
    // SAFETY: a running server's handle; the descriptor is copied, and the
    // URI is a `'static` C string.
    esp!(unsafe { sys::httpd_register_uri_handler(handle, &descriptor) })
}

// --- GET /console: the plain console --------------------------------------------------------

/// **The plain console**: lines typed and lines read on the WebSocket, with
/// the STOP button and the Escape key, in one small page with no other file.
/// The stand's pages are at `/`; this one stays for when they fail, and is
/// `/` itself in a firmware built without them. It speaks first, with
/// `hello`, and keeps the last 400 lines.
const CONSOLE_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>propeller_prober</title>
<style>
body{font:14px monospace;margin:8px;background:#fff;color:#000}
#stop{background:#c00;color:#fff;font:bold 28px sans-serif;width:100%;padding:12px;border:0}
#log{white-space:pre-wrap;height:60vh;overflow:auto;border:1px solid #888;padding:4px;margin:8px 0}
#line{width:75%}
</style></head><body>
<button id="stop">STOP</button>
<p>propeller_prober's plain console, for when the pages at <a href="/">/</a> fail. Lines as
protocol.md's "Console and scripting"; a file from the card is GET /files/&lt;path&gt;.
Unplugging the charger is the stop that works when the software does not.</p>
<div id="log"></div>
<form id="form"><input id="line" maxlength="200" autocomplete="off" autocapitalize="off"> <button>send</button></form>
<script>
const log = document.getElementById("log");
const kept = [];
function show(text) {
  kept.push(text);
  if (kept.length > 400) kept.shift();
  log.textContent = kept.join("\n");
  log.scrollTop = log.scrollHeight;
}
let socket = null;
const stop = document.getElementById("stop");
// The STOP bar says when it cannot reach the stand, and the page joins again.
function connected(open) {
  stop.textContent = open ? "STOP" : "STOP cannot reach the stand: unplug the charger";
  // Single quotes: the page is a raw string that a double quote before a
  // hash would end.
  stop.style.background = open ? '#c00' : '#600';
}
function connect() {
  socket = new WebSocket("ws://" + location.host + "/ws");
  socket.onopen = () => { connected(true); send("hello"); };
  socket.onmessage = (message) => show(message.data);
  socket.onclose = () => { connected(false); show("-- the connection closed: joining again in 2 s"); setTimeout(connect, 2000); };
}
function send(text) {
  if (text.length === 0) return;
  if (!socket || socket.readyState !== WebSocket.OPEN) { show("-- not sent, no connection: " + text); return; }
  socket.send(text);
  // A passphrase typed for `wifi set` is never shown on a page.
  show("> " + text.replace(/passphrase=\S+/, "passphrase=(not shown)"));
}
connect();
stop.onclick = () => send("stop");
document.addEventListener("keydown", (key) => { if (key.key === "Escape") send("stop"); });
document.getElementById("form").onsubmit = (submitted) => {
  submitted.preventDefault();
  const field = document.getElementById("line");
  send(field.value.trim());
  field.value = "";
};
</script></body></html>
"#;

/// **`GET /console`**: the plain console; asked for by another host name,
/// the home page at the stand's address instead (the module's notes, "The
/// captive portal's redirect").
unsafe extern "C" fn serve_console(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    if for_another_host(request) {
        return redirect_home(request);
    }
    console_page(request)
}

/// The plain console's page: `GET /console`, and `GET /` without pages.
unsafe fn console_page(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    sys::httpd_resp_set_type(request, c"text/html; charset=utf-8".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Cache-Control".as_ptr(), c"no-store".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Connection".as_ptr(), c"close".as_ptr());
    // `c_char` is `u8` on this target and `i8` on others: the cast keeps the
    // code the same for both.
    sys::httpd_resp_send(request, CONSOLE_PAGE.as_ptr() as *const c_char, CONSOLE_PAGE.len() as isize)
}

/// The largest `/noise` download, in KB: 100 MB.
const NOISE_LARGEST_KB: usize = 102_400;

/// **`GET /noise?kb=<n>`**: n KB (1 MB without `kb`) of one byte repeated, sent from internal
/// RAM at full speed by the download thread. The radio's sending alone, with no card and no
/// file system: the board's Wi-Fi load test, as the soak of the two cores runs it beside card
/// downloads and a WebSocket client (doc/readme.md, "Two cores"). A download as any other:
/// refused while a recording or an experiment holds the card (409) and while another download
/// runs (503), and the server's own task stays free for the WebSockets meanwhile.
unsafe extern "C" fn serve_noise(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    let uri = CStr::from_ptr((*request).uri.as_ptr()).to_string_lossy().into_owned();
    let query = match uri.split_once('?') {
        Some((_, query)) => query,
        None => "",
    };
    let mut kb = 1024;
    for pair in query.split('&') {
        if let Some(value) = pair.strip_prefix("kb=") {
            match value.parse::<usize>() {
                Ok(parsed) if (1..=NOISE_LARGEST_KB).contains(&parsed) => kb = parsed,
                _ => return reply(request, c"400 Bad Request", "kb=<1 to 102400>"),
            }
        }
    }
    hand_to_download_thread(request, Job::Noise { kb })
}

// --- the pages, from the board's flash -----------------------------------------------------

/// A page handed from the server's task to the pages thread.
struct PageReply {
    /// ESP-IDF's copy of the request, for the pages thread until completed.
    request: *mut sys::httpd_req_t,
    page: &'static pages::Page,
}

// SAFETY: the copy httpd_req_async_handler_begin makes is meant for another
// thread, and only the pages thread uses it, until it completes it.
unsafe impl Send for PageReply {}

/// The way to the pages thread, once the server runs.
static PAGE_REPLIES: Mutex<Option<SyncSender<PageReply>>> = Mutex::new(None);

/// Pages waiting for the pages thread: a browser asks for a few files at once.
const PAGES_WAITING: usize = 8;

/// The pages thread's stack: it formats a head and sends.
const PAGES_STACK_BYTES: usize = 6 * 1024;

/// **`GET /<view>`**: each view's address answers the one document
/// (pages.rs); `/` answers the plain console in a firmware built without
/// pages; any other address is not found. Asked for by another host name,
/// a phone's captive-portal check among them, any of them is the home page
/// at the stand's address instead (the module's notes, "The captive
/// portal's redirect").
unsafe extern "C" fn serve_view(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    // A guard clause, before the path is looked at: under another name, a
    // phone's check asks for a path no route serves, and a view would be
    // served, then refused its WebSocket. Both go to the home page.
    if for_another_host(request) {
        return redirect_home(request);
    }
    // The request's URI, a fixed C array that ESP-IDF ends with a zero.
    let uri = CStr::from_ptr((*request).uri.as_ptr()).to_string_lossy().into_owned();
    match pages::view(&uri) {
        Some(page) => hand_page(request, page),
        None if uri == "/" || uri.starts_with("/?") => console_page(request),
        None => reply(request, c"404 Not Found", "no such page: the stand's are /, /setup, /run, /experiments and /device"),
    }
}

/// **Whether the request names another host than the stand**
/// ([`captive::redirected`]): its `Host` neither the stand's address, with
/// or without `:80`, nor empty.
unsafe fn for_another_host(request: *mut sys::httpd_req_t) -> bool {
    let address = Ipv4Addr::from(ADDRESS.load(Ordering::Acquire));
    // No `Host` header reads as an empty one: neither is redirected.
    let host = match header(request, c"Host") {
        Some(host) => host,
        None => String::new(),
    };
    captive::redirected(&host, address)
}

/// **`302 Found` to the home page** at the stand's address, with a short
/// text for a client that shows the body.
unsafe fn redirect_home(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    let address = Ipv4Addr::from(ADDRESS.load(Ordering::Acquire));
    let location = captive::location(address);
    // **ESP-IDF keeps the header's pointer, not a copy, until the response
    // is sent**: the C string lives on this stack until `reply` has sent it.
    // `CString::new` refuses only a text with a zero byte in it, which an
    // address's URL never holds.
    let header_value = match CString::new(location.clone()) {
        Ok(value) => value,
        Err(_) => return reply(request, c"404 Not Found", "no such page"),
    };
    sys::httpd_resp_set_hdr(request, c"Location".as_ptr(), header_value.as_ptr());
    reply(request, c"302 Found", &format!("the stand's pages: {location}"))
}

/// **`GET /assets/<path>`**: one file of the pages.
unsafe extern "C" fn serve_asset(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    let uri = CStr::from_ptr((*request).uri.as_ptr()).to_string_lossy().into_owned();
    let path = match uri.split_once('?') {
        Some((path, _)) => path,
        None => uri.as_str(),
    };
    let found = match path.strip_prefix("/assets/") {
        Some(relative) => pages::find(relative),
        None => None,
    };
    match found {
        Some(page) => hand_page(request, page),
        None => reply(request, c"404 Not Found", "no such file among the pages"),
    }
}

/// Copy a request for the pages thread and hand it over; a plain 503 when
/// the thread's queue is full or the thread is not running.
unsafe fn hand_page(request: *mut sys::httpd_req_t, page: &'static pages::Page) -> sys::esp_err_t {
    let sender = match PAGE_REPLIES.lock() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    let Some(sender) = sender else {
        return reply(request, c"503 Service Unavailable", "the pages thread is not running");
    };
    let mut copy: *mut sys::httpd_req_t = core::ptr::null_mut();
    if sys::httpd_req_async_handler_begin(request, &mut copy) != sys::ESP_OK {
        return reply(request, c"503 Service Unavailable", "no memory for a page now");
    }
    match sender.try_send(PageReply { request: copy, page }) {
        Ok(()) => sys::ESP_OK,
        Err(refused) => {
            // The page comes back inside the error, whichever it is.
            let waiting = match refused {
                TrySendError::Full(waiting) => waiting,
                TrySendError::Disconnected(waiting) => waiting,
            };
            reply(waiting.request, c"503 Service Unavailable", "too many pages at once: try again");
            sys::httpd_req_async_handler_complete(waiting.request);
            sys::ESP_OK
        }
    }
}

/// **The pages thread**: each page's head and its gzip bytes, then the
/// request completed. A slow phone holds this thread, never the server's.
fn serve_pages(incoming: Receiver<PageReply>) {
    for waiting in incoming {
        let page = waiting.page;
        // `no-cache`: a browser asks again each time, so a new firmware's
        // pages are never mixed with an old one's.
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\
             Cache-Control: no-cache\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
            page.content_type,
            page.gzip.len()
        );
        let sent = send_request_bytes(waiting.request, head.as_bytes()) && send_request_bytes(waiting.request, page.gzip);
        if !sent {
            // SAFETY: the copy, not yet completed: its socket is still this
            // request's. Shut down, the server deletes the session itself.
            unsafe {
                let fd = sys::httpd_req_to_sockfd(waiting.request);
                sys::lwip_shutdown(fd, sys::SHUT_RDWR as i32);
            }
        }
        // SAFETY: the copy httpd_req_async_handler_begin made, completed once.
        unsafe { sys::httpd_req_async_handler_complete(waiting.request) };
    }
}

/// A short text reply with its status, as `400 Bad Request`.
unsafe fn reply(request: *mut sys::httpd_req_t, status: &CStr, text: &str) -> sys::esp_err_t {
    sys::httpd_resp_set_status(request, status.as_ptr());
    sys::httpd_resp_set_type(request, c"text/plain; charset=utf-8".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Cache-Control".as_ptr(), c"no-store".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Connection".as_ptr(), c"close".as_ptr());
    sys::httpd_resp_send(request, text.as_ptr() as *const c_char, text.len() as isize)
}

// --- the WebSocket, /ws -------------------------------------------------------------------

/// **Before the handshake's answer**: the board's own `Origin`, or none, as a
/// script or the Python tool sends none; and a free slot. An error here
/// closes the connection unanswered.
unsafe extern "C" fn check_handshake(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    match header(request, c"Origin") {
        None => {}
        Some(origin) if origin_is_ours(&origin) => {}
        Some(_) => return sys::ESP_FAIL,
    }
    let shared = lock();
    match shared.clients.iter().any(|slot| slot.is_none()) {
        true => sys::ESP_OK,
        false => sys::ESP_FAIL,
    }
}

/// Whether an `Origin` is the board's own page's.
fn origin_is_ours(origin: &str) -> bool {
    let address = Ipv4Addr::from(ADDRESS.load(Ordering::Acquire));
    origin == format!("http://{address}") || origin == format!("http://{address}:80")
}

/// **After the handshake's answer**: the browser takes a slot and a number,
/// and its session the [`ClientId`] as its context, whose free function,
/// [`close_session`], ESP-IDF calls when the session goes, however it goes.
unsafe extern "C" fn open_session(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    let fd = sys::httpd_req_to_sockfd(request);
    let address = peer_address(fd);
    let now = lines::now_us();
    let number = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
    let client = {
        let mut shared = lock();
        let Some(slot) = shared.clients.iter().position(|slot| slot.is_none()) else {
            return sys::ESP_FAIL;
        };
        let id = ClientId { slot, number, kind: Kind::Browser };
        shared.clients[slot] = Some(Client {
            id,
            fd,
            address,
            opened_us: now,
            last_heard_us: now,
            longest_gap_ms: 0,
            outgoing: VecDeque::new(),
            queued_bytes: 0,
            dropped: false,
            link_full: LinkFull::Clear,
            closing: false,
            close_queued: false,
            unsent: Vec::new(),
            stalled_since: None,
            spoke: false,
        });
        id
    };
    // `Box::into_raw` hands the box to C as a plain pointer; close_session
    // takes it back with `Box::from_raw`, once, when the session goes.
    let context = Box::into_raw(Box::new(client)) as *mut c_void;
    sys::httpd_sess_set_ctx((*request).handle, fd, context, Some(close_session));
    // A write to this socket gives up after SEND_TIMEOUT_US, not 5 s.
    let timeout = sys::timeval { tv_sec: 0, tv_usec: SEND_TIMEOUT_US as sys::suseconds_t };
    sys::lwip_setsockopt(
        fd,
        sys::SOL_SOCKET as i32,
        sys::SO_SNDTIMEO as i32,
        &timeout as *const sys::timeval as *const c_void,
        core::mem::size_of::<sys::timeval>() as sys::socklen_t,
    );
    // Each batch of lines leaves at once, not after the browser's
    // acknowledgement of the last (Nagle's rule, which ESP-IDF leaves on).
    let on: i32 = 1;
    sys::lwip_setsockopt(
        fd,
        sys::IPPROTO_TCP as i32,
        sys::TCP_NODELAY as i32,
        &on as *const i32 as *const c_void,
        core::mem::size_of::<i32>() as sys::socklen_t,
    );
    sys::ESP_OK
}

/// **A session's end**, called by ESP-IDF whatever closed it: the browser,
/// a failed write, the liveness rule, a purge. Frees the slot if it still
/// holds this session.
unsafe extern "C" fn close_session(context: *mut c_void) {
    if context.is_null() {
        return;
    }
    let client = Box::from_raw(context as *mut ClientId);
    let mut shared = lock();
    let held = match shared.clients.get(client.slot) {
        Some(Some(open)) => open.id == *client,
        _ => false,
    };
    if held {
        shared.clients[client.slot] = None;
    }
}

/// **Every frame of an open WebSocket**: a text frame is a line for the main
/// loop; a pong, or any frame, is a sign of life.
unsafe extern "C" fn serve_frame(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    let Some(client) = client_of(request) else {
        return sys::ESP_FAIL;
    };
    // A zeroed frame: with `len` 0, the first call reads the frame's type
    // and length only.
    let mut frame = sys::httpd_ws_frame_t::default();
    let header = sys::httpd_ws_recv_frame(request, &mut frame, 0);
    if header != sys::ESP_OK {
        return header;
    }
    if frame.len > LONGEST_CLIENT_LINE {
        // Over protocol.md's 200 bytes: the session closes.
        return sys::ESP_FAIL;
    }
    let mut payload = [0u8; LONGEST_CLIENT_LINE];
    // **A second call only when there is a payload**: with `len` 0 it would
    // read the next frame's header as this one's, and the pong to an empty
    // ping is empty.
    if frame.len > 0 {
        frame.payload = payload.as_mut_ptr();
        let body = sys::httpd_ws_recv_frame(request, &mut frame, LONGEST_CLIENT_LINE);
        if body != sys::ESP_OK {
            return body;
        }
    }
    heard(client);
    if frame.type_ == sys::httpd_ws_type_t_HTTPD_WS_TYPE_TEXT {
        take_line(client, &payload[..frame.len]);
    }
    sys::ESP_OK
}

/// The [`ClientId`] the session's context holds, inside a request of it.
unsafe fn client_of(request: *mut sys::httpd_req_t) -> Option<ClientId> {
    let context = (*request).sess_ctx as *const ClientId;
    match context.is_null() {
        true => None,
        false => Some(*context),
    }
}

/// **Every browser counts as heard now**: a `wifi scan` paused the stand's
/// network, and the silence was the scan's, not the browsers'. Their longest
/// gaps are left as they were.
pub fn forgive_silence() {
    let now = lines::now_us();
    let mut shared = lock();
    for client in shared.clients.iter_mut().flatten() {
        client.last_heard_us = now;
    }
}

/// Something was heard from a browser, now: its silence ends.
fn heard(client: ClientId) {
    let now = lines::now_us();
    let mut shared = lock();
    if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
        if open.id == client {
            open.longest_gap_ms = open.longest_gap_ms.max((now - open.last_heard_us) / 1000);
            open.last_heard_us = now;
        }
    }
}

/// A text frame: one line for the main loop, or, when it is not one, an
/// `error` to its browser alone.
fn take_line(client: ClientId, bytes: &[u8]) {
    // One line a frame: a final LF, or CR LF, is not part of it.
    let mut end = bytes.len();
    while end > 0 && (bytes[end - 1] == b'\n' || bytes[end - 1] == b'\r') {
        end -= 1;
    }
    let bytes = &bytes[..end];
    // The command's word, for an error's first field: `-` when not ASCII.
    let word = match bytes.split(|&byte| byte == b' ').next() {
        Some(word) if !word.is_empty() && word.iter().all(|byte| byte.is_ascii_graphic()) => {
            String::from_utf8_lossy(word).into_owned()
        }
        _ => "-".to_string(),
    };
    if !bytes.iter().all(|&byte| byte == b' ' || byte.is_ascii_graphic()) {
        let text = format!("error {word} code=syntax text=printable ASCII only, one line a frame");
        post(Recipients::browser(client), &text, false);
        return;
    }
    let line = String::from_utf8_lossy(bytes).into_owned();
    let queued = {
        let mut shared = lock();
        // It has spoken: the lines meant for every browser reach it now.
        if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
            if open.id == client {
                open.spoke = true;
            }
        }
        // `stop` always works (protocol.md, Commands): it goes first, past
        // the limit, which only a main loop stuck for many passes reaches.
        let is_stop = word == "stop";
        match (is_stop, shared.incoming.len() < WAITING_LINES) {
            (true, _) => {
                shared.incoming.push_front(Incoming { client, line });
                WAITING.store(shared.incoming.len(), Ordering::Release);
                true
            }
            (false, true) => {
                shared.incoming.push_back(Incoming { client, line });
                WAITING.store(shared.incoming.len(), Ordering::Release);
                true
            }
            (false, false) => false,
        }
    };
    if !queued {
        let text = format!("error {word} code=busy text=the stand's console is not taking lines: try again");
        post(Recipients::browser(client), &text, false);
    }
}

/// One request header's value, if the request has it.
unsafe fn header(request: *mut sys::httpd_req_t, name: &CStr) -> Option<String> {
    let length = sys::httpd_req_get_hdr_value_len(request, name.as_ptr());
    if length == 0 {
        return None;
    }
    // Room for the value and its terminating zero, which ESP-IDF writes.
    let mut value = vec![0u8; length + 1];
    let got = sys::httpd_req_get_hdr_value_str(request, name.as_ptr(), value.as_mut_ptr() as *mut c_char, value.len());
    if got != sys::ESP_OK {
        return None;
    }
    value.truncate(length);
    String::from_utf8(value).ok()
}

/// **The browser's IPv4 address.** The server listens on IPv6 and IPv4 at
/// once, so a browser's address comes as IPv4-mapped IPv6, `::ffff:a.b.c.d`:
/// its last four bytes.
unsafe fn peer_address(fd: i32) -> [u8; 4] {
    let mut address = sys::sockaddr_in6::default();
    let mut length = core::mem::size_of::<sys::sockaddr_in6>() as sys::socklen_t;
    let got = sys::lwip_getpeername(fd, &mut address as *mut sys::sockaddr_in6 as *mut sys::sockaddr, &mut length);
    if got != 0 {
        return [0; 4];
    }
    match address.sin6_family as u32 {
        sys::AF_INET => {
            // A plain IPv4 peer: the same bytes read as a `sockaddr_in`.
            let plain = &*(&address as *const sys::sockaddr_in6 as *const sys::sockaddr_in);
            u32::from_be(plain.sin_addr.s_addr).to_be_bytes()
        }
        _ => {
            let bytes = address.sin6_addr.un.u8_addr;
            [bytes[12], bytes[13], bytes[14], bytes[15]]
        }
    }
}

// --- the sender: lines and pings out -------------------------------------------------------

/// One browser's batch: its frames, one after the other, ready for its
/// socket.
struct Batch {
    client: ClientId,
    fd: i32,
    bytes: Vec<u8>,
}

/// What became of a batch on the server's task.
enum Written {
    /// What the socket took went; the rest, if any, was kept for the next
    /// round on the server's task.
    Sent,
    /// The socket is not that browser's any more, or its send failed.
    Failed,
}

/// A batch on its way to the server's task, and the way its outcome comes
/// back.
struct Delivery {
    batch: Batch,
    done: SyncSender<Written>,
}

/// **The sender's thread**: waits for lines, the ping's time or a retry,
/// takes a batch for each browser, and has the server's task write each one.
/// The writes never wait for the network ([`write_some`]), so a slow browser
/// costs the server's task one short send a round and never holds the
/// others' pings.
fn send_lines() {
    let mut next_ping = Instant::now() + PING_EVERY;
    loop {
        // A `loop` that ends with `break <value>` is an expression: the
        // batches and the closes to retry, taken under the lock, which is let
        // go at the block's end.
        let (batches, closes) = {
            let mut shared = lock();
            loop {
                let now = Instant::now();
                let ping = now >= next_ping;
                if ping {
                    next_ping = now + PING_EVERY;
                }
                let batches = take_batches(&mut shared, ping);
                let closes = closes_to_retry(&mut shared);
                if !batches.is_empty() || !closes.is_empty() {
                    break (batches, closes);
                }
                // Bytes left over from the last round are tried again soon.
                let any_unsent = shared.clients.iter().flatten().any(|client| !client.unsent.is_empty());
                let until_ping = next_ping.saturating_duration_since(Instant::now());
                let wait = match any_unsent {
                    true => until_ping.min(RETRY_EVERY),
                    false => until_ping,
                };
                // Lets the lock go while it waits, and takes it again.
                shared = match WORK.wait_timeout(shared, wait) {
                    Ok((guard, _)) => guard,
                    Err(poisoned) => poisoned.into_inner().0,
                };
            }
        };
        // Lines were taken out: a thread waiting for room looks again.
        ROOM.notify_all();
        for (client, fd) in closes {
            close_on_server(client, fd);
        }
        for batch in batches {
            match batch.client.kind {
                Kind::Browser => deliver(batch),
                Kind::Telnet => deliver_telnet(batch),
            }
        }
    }
}

/// Take each browser's unsent bytes and waiting lines, up to [`BATCH_BYTES`]
/// of frames, as one batch, with a ping last when one is due.
fn take_batches(shared: &mut Shared, ping: bool) -> Vec<Batch> {
    let mut batches = Vec::new();
    for client in shared.clients.iter_mut().flatten() {
        if client.closing {
            continue;
        }
        // What did not go last time goes first: `take` moves the bytes out
        // and leaves an empty `Vec` behind.
        let mut bytes = std::mem::take(&mut client.unsent);
        // Lines while they fit; and into an empty batch one line whatever
        // its length, so that a line longer than the batch still goes.
        loop {
            let Some(line) = client.outgoing.front() else {
                break;
            };
            let fits = bytes.len() + FRAME_HEADER_MOST + line.len() <= BATCH_BYTES;
            if !bytes.is_empty() && !fits {
                break;
            }
            let Some(line) = client.outgoing.pop_front() else {
                break;
            };
            client.queued_bytes -= line.len();
            match client.id.kind {
                Kind::Browser => push_frame(&mut bytes, OPCODE_TEXT, line.as_bytes()),
                // A telnet console takes the line as it is, ended by CR LF.
                Kind::Telnet => {
                    bytes.extend_from_slice(line.as_bytes());
                    bytes.extend_from_slice(b"\r\n");
                }
            }
        }
        // The queue has drained: a later overflow is said again.
        let waiting = client.queued_bytes + bytes.len();
        if client.link_full == LinkFull::Said && waiting < DROP_ABOVE_BYTES / 2 {
            client.link_full = LinkFull::Clear;
        }
        // Only browsers are pinged: a telnet console has no pongs to give.
        if ping && client.id.kind == Kind::Browser {
            push_frame(&mut bytes, OPCODE_PING, &[]);
        }
        if !bytes.is_empty() {
            batches.push(Batch { client: client.id, fd: client.fd, bytes });
        }
    }
    batches
}

/// The browsers marked closing whose close has not reached the server's task
/// yet: tried again each round.
fn closes_to_retry(shared: &mut Shared) -> Vec<(ClientId, i32)> {
    let mut closes = Vec::new();
    for client in shared.clients.iter_mut().flatten() {
        if client.closing && !client.close_queued {
            closes.push((client.id, client.fd));
        }
    }
    closes
}

/// **One WebSocket frame from the server** (RFC 6455, 5.2): FIN and the
/// opcode, the length in 7 bits, or 126 and 16 bits, or 127 and 64 bits,
/// never masked, then the payload.
fn push_frame(bytes: &mut Vec<u8>, opcode: u8, payload: &[u8]) {
    bytes.push(FRAME_FINAL | opcode);
    match payload.len() {
        length if length <= 125 => bytes.push(length as u8),
        length if length <= 0xFFFF => {
            bytes.push(126);
            bytes.extend_from_slice(&(length as u16).to_be_bytes());
        }
        length => {
            bytes.push(127);
            bytes.extend_from_slice(&(length as u64).to_be_bytes());
        }
    }
    bytes.extend_from_slice(payload);
}

/// **Have the server's task write a batch**, and wait for its outcome, which
/// comes at once: the write never waits for the network. What did not go is
/// kept for the next round; a browser whose bytes make no progress for
/// [`STALL_CLOSE`] is closed.
fn deliver(batch: Batch) {
    let handle = server();
    if handle.is_null() {
        return;
    }
    let client = batch.client;
    let fd = batch.fd;
    // A channel with room for its one answer, so the server's task never
    // waits to give it, even after the sender has stopped waiting.
    let (done, outcome) = channels::sync_channel(1);
    let delivery = Box::into_raw(Box::new(Delivery { batch, done })) as *mut c_void;
    // SAFETY: a running server's handle; the box goes to the server's task,
    // whose `write_batch` takes it back, once.
    let queued = unsafe { sys::httpd_queue_work(handle, Some(write_batch), delivery) };
    if queued != sys::ESP_OK {
        // SAFETY: the work was not queued, so the box is still this thread's.
        let delivery = unsafe { Box::from_raw(delivery as *mut Delivery) };
        // The server's queue of work is full: the bytes wait for the next
        // round, as if none had gone.
        keep_unsent(client, delivery.batch.bytes, 0);
        return;
    }
    match outcome.recv_timeout(DELIVERY_PATIENCE) {
        // What went and what waits were settled on the server's task
        // (`write_batch` keeps the tail): nothing more to do here.
        Ok(Written::Sent) => {}
        Ok(Written::Failed) | Err(_) => close_marked(client, fd),
    }
}

/// Keep a batch's unsent tail as the browser's first bytes for the next
/// round, and note whether any went: no progress for [`STALL_CLOSE`]
/// closes it.
fn keep_unsent(client: ClientId, mut bytes: Vec<u8>, sent: usize) {
    let mut to_close = None;
    {
        let mut shared = lock();
        if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
            if open.id == client && !open.closing {
                // Nothing else was added meanwhile: the sender takes unsent
                // bytes only after this batch's outcome. `drain` removes the
                // bytes that went from the front, in place, and keeps the
                // rest without copying them.
                bytes.drain(..sent.min(bytes.len()));
                open.unsent = bytes;
                let now = Instant::now();
                open.stalled_since = match (sent > 0, open.unsent.is_empty(), open.stalled_since) {
                    (_, true, _) => None,
                    (true, false, _) => None,
                    (false, false, Some(since)) => Some(since),
                    (false, false, None) => Some(now),
                };
                if let Some(since) = open.stalled_since {
                    if now.duration_since(since) >= STALL_CLOSE {
                        open.closing = true;
                        to_close = Some(open.fd);
                    }
                }
            }
        }
    }
    if let Some(fd) = to_close {
        close_on_server(client, fd);
    }
}

/// **On the server's task**: write what a batch's socket takes now, if the
/// socket is still that browser's session, and keep the rest. On this task
/// the check and the write cannot be split by the session's end, so a batch
/// never reaches a later session that reused the socket's number.
unsafe extern "C" fn write_batch(argument: *mut c_void) {
    // `*` on the box moves the delivery out of it: its batch and its
    // channel become this function's own values, and the box is freed.
    let Delivery { batch, done } = *Box::from_raw(argument as *mut Delivery);
    let handle = server();
    let written = match still_open(handle, batch.client, batch.fd) {
        true => match write_some(handle, batch.fd, &batch.bytes) {
            Some(sent) => {
                // The tail is put back from here, on the server's task, under
                // the shared lock, which nobody holds across a wait.
                keep_unsent(batch.client, batch.bytes, sent);
                Written::Sent
            }
            None => Written::Failed,
        },
        false => Written::Failed,
    };
    // The sender may have stopped waiting: nobody is told then.
    let _ = done.send(written);
}

/// Whether a socket is still that browser's session: its context is that
/// session's [`ClientId`]. For the server's task only.
unsafe fn still_open(handle: sys::httpd_handle_t, client: ClientId, fd: i32) -> bool {
    let context = sys::httpd_sess_get_ctx(handle, fd) as *const ClientId;
    match context.is_null() {
        true => false,
        false => *context == client,
    }
}

/// **Write what a session's socket takes now**, through the session's own
/// send function with `MSG_DONTWAIT`: a send that would wait returns at once
/// instead. `Some(bytes sent)`, perhaps 0 or fewer than given; `None` when
/// the socket has failed. For the server's task.
unsafe fn write_some(handle: sys::httpd_handle_t, fd: i32, bytes: &[u8]) -> Option<usize> {
    let mut sent_total = 0;
    while sent_total < bytes.len() {
        let rest = &bytes[sent_total..];
        let sent = sys::httpd_socket_send(handle, fd, rest.as_ptr() as *const c_char, rest.len(), sys::MSG_DONTWAIT as i32);
        match sent {
            // The socket's buffer is full: the rest waits for the next round.
            sys::HTTPD_SOCK_ERR_TIMEOUT => return Some(sent_total),
            sent if sent > 0 => sent_total += sent as usize,
            // 0, or any other error: the connection has failed.
            _ => return None,
        }
    }
    Some(sent_total)
}

/// **A telnet console's batch**, written from this thread straight to its
/// socket: what the socket takes now, the rest kept for the next round.
/// Written under the shared lock and only while the client is still in its
/// slot: its reader takes it out of the slot before closing the socket, so
/// the socket's number cannot belong to a newer connection meanwhile.
fn deliver_telnet(batch: Batch) {
    let written = {
        let shared = lock();
        let present = match shared.clients.get(batch.client.slot) {
            Some(Some(open)) => open.id == batch.client && !open.closing,
            _ => false,
        };
        match present {
            // SAFETY: the client's own socket, open while it is in its slot.
            true => unsafe { send_some(batch.fd, &batch.bytes) },
            false => return,
        }
    };
    match written {
        Some(sent) => keep_unsent(batch.client, batch.bytes, sent),
        None => close_marked(batch.client, batch.fd),
    }
}

/// Send what a socket takes now, without waiting: `Some(bytes sent)`, perhaps
/// 0; `None` when the socket has failed.
unsafe fn send_some(fd: i32, bytes: &[u8]) -> Option<usize> {
    let mut sent_total = 0;
    while sent_total < bytes.len() {
        let rest = &bytes[sent_total..];
        let sent = sys::lwip_send(fd, rest.as_ptr() as *const c_void, rest.len(), sys::MSG_DONTWAIT as i32);
        if sent > 0 {
            sent_total += sent as usize;
            continue;
        }
        // Nothing went: a full buffer says EAGAIN, which waits for the next
        // round; any other error has ended the connection.
        let error = *sys::__errno();
        let full = error == sys::EAGAIN as i32 || error == sys::EWOULDBLOCK as i32;
        return match full {
            true => Some(sent_total),
            false => None,
        };
    }
    Some(sent_total)
}

/// **A telnet console arrives** (telnet.rs): a free slot, or `None` when
/// four clients are on already. Its socket's writes are the sender's; its
/// reads are its reader's.
pub fn open_telnet(fd: i32, address: [u8; 4]) -> Option<ClientId> {
    let now = lines::now_us();
    let number = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
    let mut shared = lock();
    let slot = shared.clients.iter().position(|slot| slot.is_none())?;
    let id = ClientId { slot, number, kind: Kind::Telnet };
    shared.clients[slot] = Some(Client {
        id,
        fd,
        address,
        opened_us: now,
        last_heard_us: now,
        longest_gap_ms: 0,
        outgoing: VecDeque::new(),
        queued_bytes: 0,
        dropped: false,
        link_full: LinkFull::Clear,
        closing: false,
        close_queued: false,
        unsent: Vec::new(),
        stalled_since: None,
        spoke: false,
    });
    Some(id)
}

/// **A telnet console's line**, from its reader: as a browser's frame.
pub fn telnet_line(client: ClientId, bytes: &[u8]) {
    heard(client);
    take_line(client, bytes);
}

/// **A telnet console has gone**: its slot freed, before its reader closes
/// the socket.
pub fn telnet_closed(client: ClientId) {
    let mut shared = lock();
    let held = match shared.clients.get(client.slot) {
        Some(Some(open)) => open.id == client,
        _ => false,
    };
    if held {
        shared.clients[client.slot] = None;
    }
}

/// Mark a browser closing, then close it: a write to it failed.
fn close_marked(client: ClientId, fd: i32) {
    {
        let mut shared = lock();
        if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
            if open.id == client {
                open.closing = true;
            }
        }
    }
    close_on_server(client, fd);
}

/// **Close a browser's session on the server's task**, if the socket is
/// still that session's. A close that cannot be queued now, ESP-IDF's queue
/// of work being full, is tried again by the sender ([`closes_to_retry`]).
fn close_on_server(client: ClientId, fd: i32) {
    // A telnet console's socket is no session of the server's: shut down
    // here, under the lock while it is still in its slot, and its reader
    // reads the end and frees the slot.
    if client.kind == Kind::Telnet {
        let mut shared = lock();
        if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
            if open.id == client {
                open.closing = true;
                open.close_queued = true;
                // SAFETY: the client's own socket, open while it is in its slot.
                unsafe { sys::lwip_shutdown(fd, sys::SHUT_RDWR as i32) };
            }
        }
        return;
    }
    let handle = server();
    if handle.is_null() {
        return;
    }
    let target = Box::into_raw(Box::new((client, fd))) as *mut c_void;
    // SAFETY: a running server's handle; the box goes to `close_if_open`.
    let queued = unsafe { sys::httpd_queue_work(handle, Some(close_if_open), target) };
    if queued != sys::ESP_OK {
        // SAFETY: not queued, so the box is still this thread's.
        drop(unsafe { Box::from_raw(target as *mut (ClientId, i32)) });
    }
    let mut shared = lock();
    if let Some(Some(open)) = shared.clients.get_mut(client.slot) {
        if open.id == client {
            open.close_queued = queued == sys::ESP_OK;
        }
    }
    drop(shared);
    WORK.notify_one();
}

/// **On the server's task: the close itself**, for a session still open: its
/// socket shut down both ways. The server then reads the end of the stream,
/// deletes the session and calls [`close_session`], so the close needs no
/// second item in ESP-IDF's queue; and a close that comes late, for a socket
/// number a newer session has taken, finds another context and does nothing.
unsafe extern "C" fn close_if_open(argument: *mut c_void) {
    let target = Box::from_raw(argument as *mut (ClientId, i32));
    let (client, fd) = *target;
    let handle = server();
    if still_open(handle, client, fd) {
        sys::lwip_shutdown(fd, sys::SHUT_RDWR as i32);
    }
}

// --- GET /files/<path> -----------------------------------------------------------------------

/// A download handed from the server's task to the download thread.
struct Download {
    /// ESP-IDF's copy of the request, for use on another thread until it is
    /// completed.
    request: *mut sys::httpd_req_t,
    job: Job,
}

/// What a download sends.
enum Job {
    /// One file of the card; with `attachment`, `?download=1`, the browser
    /// saves it rather than show it.
    File { path: PathBuf, attachment: bool },
    /// A ZIP of experiments or of a folder (pack.rs).
    Pack(pack::Query),
    /// `/noise`'s `kb` KB of one byte repeated, the radio's test.
    Noise { kb: usize },
}

// SAFETY: the copy httpd_req_async_handler_begin makes is meant for another
// thread, and only the download thread uses it, until it completes it.
unsafe impl Send for Download {}

/// The way to the download thread, once the server runs.
static DOWNLOADS: Mutex<Option<SyncSender<Download>>> = Mutex::new(None);

fn lock_downloads() -> MutexGuard<'static, Option<SyncSender<Download>>> {
    match DOWNLOADS.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// **`GET /files/<path>`**: checked here, streamed by the download thread.
/// Refused while a recording or an experiment holds the card (409), and
/// while another download runs (503).
unsafe extern "C" fn serve_file(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    // The request's URI, a fixed C array that ESP-IDF ends with a zero.
    let uri = CStr::from_ptr((*request).uri.as_ptr()).to_string_lossy().into_owned();
    let (path_part, query) = match uri.split_once('?') {
        Some((path_part, query)) => (path_part, query),
        None => (uri.as_str(), ""),
    };
    let relative = match path_part.strip_prefix("/files/") {
        Some(relative) => relative,
        None => "",
    };
    let path = match card_path(relative) {
        Ok(path) => path,
        Err(why) => return reply(request, c"400 Bad Request", &why),
    };
    let attachment = query.split('&').any(|pair| pair == "download=1");
    hand_to_download_thread(request, Job::File { path, attachment })
}

/// **`GET /pack?id=<id>&id=<id>...` or `GET /pack?folder=<path>`**: a ZIP of
/// experiments or of a folder (pack.rs), checked here and streamed by the
/// download thread, under the same rules as a file.
unsafe extern "C" fn serve_pack(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    // The request's URI, a fixed C array that ESP-IDF ends with a zero.
    let uri = CStr::from_ptr((*request).uri.as_ptr()).to_string_lossy().into_owned();
    let query = match uri.split_once('?') {
        Some((_, query)) => query,
        None => "",
    };
    match pack::parse(query) {
        Ok(parsed) => hand_to_download_thread(request, Job::Pack(parsed)),
        Err(why) => reply(request, c"400 Bad Request", &why),
    }
}

/// **The card claimed, the request copied for another thread, and both
/// handed to the download thread**; or a plain refusal: 409 while a
/// recording or an experiment holds the card, 503 while another download runs.
unsafe fn hand_to_download_thread(request: *mut sys::httpd_req_t, job: Job) -> sys::esp_err_t {
    match begin_download() {
        Ok(()) => {}
        Err(Refused::Held) => {
            return reply(request, c"409 Conflict", "not while a recording or an experiment runs");
        }
        Err(Refused::Downloading) => {
            return reply(request, c"503 Service Unavailable", "one download at a time: try again when it ends");
        }
    }
    let sender = lock_downloads().clone();
    let Some(sender) = sender else {
        end_download();
        return reply(request, c"503 Service Unavailable", "the download thread is not running");
    };
    let mut copy: *mut sys::httpd_req_t = core::ptr::null_mut();
    if sys::httpd_req_async_handler_begin(request, &mut copy) != sys::ESP_OK {
        end_download();
        return reply(request, c"503 Service Unavailable", "no memory for a download now");
    }
    match sender.try_send(Download { request: copy, job }) {
        Ok(()) => sys::ESP_OK,
        // The thread holds one already, which the card's claim makes
        // impossible, or it has gone: answered on the copy, which is then
        // completed.
        Err(refused) => {
            // The download comes back inside the error, whichever it is.
            let download = match refused {
                TrySendError::Full(download) => download,
                TrySendError::Disconnected(download) => download,
            };
            reply(download.request, c"503 Service Unavailable", "the download thread is busy");
            sys::httpd_req_async_handler_complete(download.request);
            end_download();
            sys::ESP_OK
        }
    }
}

/// **The card's path for a URL's path**: %-escapes decoded, then
/// files.rs's own rule, which the console's `file` commands follow (relative
/// to the card's root; no `.` or `..`; no backslash), and two more of a
/// download's: a file, not the root or a folder's trailing `/`, and no
/// empty part or control character.
fn card_path(relative: &str) -> Result<PathBuf, String> {
    let Some(decoded) = percent_decode(relative) else {
        return Err("a malformed %-escape in the path".to_string());
    };
    if decoded.is_empty() || decoded.ends_with('/') {
        return Err("a file on the card, as /files/manual/1_bottom.wav".to_string());
    }
    if decoded.chars().any(|character| character.is_control()) || decoded.split('/').any(|part| part.is_empty()) {
        return Err(format!("{decoded}: not a path on the card"));
    }
    match files::resolve(&decoded) {
        Ok(path) => Ok(path),
        Err((_, why)) => Err(why),
    }
}

/// %-escapes decoded: `%20` is a space. `None` for a broken escape or text
/// that is not UTF-8 once decoded.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'%' => {
                let digits = bytes.get(at + 1..at + 3)?;
                let digits = core::str::from_utf8(digits).ok()?;
                decoded.push(u8::from_str_radix(digits, 16).ok()?);
                at += 3;
            }
            byte => {
                decoded.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// A file's type, from its extension.
fn content_type(path: &Path) -> &'static str {
    let extension = match path.extension() {
        Some(extension) => extension.to_string_lossy().to_ascii_lowercase(),
        None => String::new(),
    };
    match extension.as_str() {
        "wav" => "audio/wav",
        "csv" => "text/csv; charset=utf-8",
        "json" => "application/json",
        "html" => "text/html; charset=utf-8",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// How a download ended.
enum Streamed {
    /// Sent whole.
    Whole,
    /// Answered with an error: the session can take the next request.
    Answered,
    /// Cut short: the session cannot carry another response, and is closed.
    Broken,
}

/// **The download thread**: one download at a time, each streamed in
/// pieces of its chunk ([`CHUNK_BYTES`], or shorter, [`LEAST_CHUNK_BYTES`]),
/// the request then completed and the card given back.
fn serve_downloads(incoming: Receiver<Download>) {
    // Kept for the thread's life, internal RAM that the DMA reaches on a
    // cache line, so that the card's DMA reads straight into it: the longest
    // the heap gives, or none, which is `None` here rather than the end of
    // the program (crate::placement, `DmaBlock`).
    let mut storage = longer_chunk(None);
    note_chunk(&storage);
    for download in incoming {
        // A chunk shorter than CHUNK_BYTES, or none: a longer one asked for,
        // as the heap may have room now, the one held kept unless it gives it.
        storage = longer_chunk(storage);
        note_chunk(&storage);
        // `as_mut` lends the block inside the `Option`, which keeps it for
        // the next download.
        let streamed = match storage.as_mut() {
            None => {
                let words = dma_memory::no_piece_words(LEAST_CHUNK_BYTES, "a download's buffer");
                let memory = report::memory_words(journal::memory_now());
                let text = format!("{words}: {memory}; try again later");
                // SAFETY: the copy, not yet completed, and nothing sent on it.
                unsafe { reply(download.request, c"503 Service Unavailable", &text) };
                Streamed::Answered
            }
            Some(block) => {
                let piece = block.bytes_mut();
                match &download.job {
                    Job::File { path, attachment } => stream(download.request, path, *attachment, piece),
                    // **A pack's list of files in PSRAM** (crate::placement, `in_psram`): a name,
                    // a path and an entry for every file of every experiment packed, some 200
                    // bytes a file in all, 115 files for one baseline, with two lists of them, each
                    // one block, would otherwise come from internal RAM: a few dozen KB for an
                    // experiment and its base, more than the heap holds beside the Wi-Fi for a pack
                    // of many, and a `Vec` the heap cannot give ends the program. No byte of it
                    // reaches a DMA: the card is read into `piece` alone, made before, and every
                    // send hands its bytes to lwIP, which copies them.
                    Job::Pack(query) => placement::in_psram(|| stream_pack(download.request, query, piece)),
                    Job::Noise { kb } => stream_noise(download.request, *kb, piece),
                }
            }
        };
        match streamed {
            Streamed::Whole | Streamed::Answered => {}
            // SAFETY: the copy is not completed yet, so its session is still
            // this request's and the socket cannot be another one's. Shut
            // down here, the server reads the end of the stream once the
            // request is completed and deletes the session itself: no close
            // to queue, none to lose or to land on a later session.
            Streamed::Broken => unsafe {
                let fd = sys::httpd_req_to_sockfd(download.request);
                sys::lwip_shutdown(fd, sys::SHUT_RDWR as i32);
            },
        }
        // SAFETY: the copy httpd_req_async_handler_begin made, completed
        // once: ESP-IDF frees it, and the server may use its session again.
        unsafe { sys::httpd_req_async_handler_complete(download.request) };
        end_download();
    }
}

/// **The chunk for the next download**: the one held, `held`, or a longer one
/// when the heap now has it. A chunk taken as the access point started, when
/// the heap may have had no 64 KB in one piece, would otherwise keep every
/// download of the boot slow after the RAM is free again. The longer one is
/// asked for while the one held is kept (drivers/dma_memory.rs,
/// `longer_worth_asking`): a heap that cannot give it leaves the download its
/// chunk, and one that can has both for a moment, the old one freed as this
/// returns -- `held`, moved into this function, is dropped at its end when the
/// new block is answered in its place.
fn longer_chunk(held: Option<DmaBlock>) -> Option<DmaBlock> {
    let held_length = match &held {
        Some(block) => Some(block.length()),
        None => None,
    };
    let least = match dma_memory::longer_worth_asking(held_length, CHUNK_BYTES, LEAST_CHUNK_BYTES) {
        Some(least) => least,
        // A guard clause: the chunk is already CHUNK_BYTES long.
        None => return held,
    };
    match DmaBlock::longest(CHUNK_BYTES, least) {
        Some(longer) => Some(longer),
        None => held,
    }
}

/// Send the file: its head, with its exact length, then its bytes. A file
/// that grows meanwhile is sent as long as it was; one that shrinks is cut
/// short, the session closed.
fn stream(request: *mut sys::httpd_req_t, path: &Path, attachment: bool, piece: &mut [u8]) -> Streamed {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            let text = format!("no such file on the card ({error}); is it mounted? `card status` says");
            // SAFETY: the copy, not yet completed.
            unsafe { reply(request, c"404 Not Found", &text) };
            return Streamed::Answered;
        }
    };
    if metadata.is_dir() {
        // SAFETY: the copy, not yet completed.
        unsafe { reply(request, c"404 Not Found", "a folder: `file list folder=<path>` lists it") };
        return Streamed::Answered;
    }
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            // SAFETY: the copy, not yet completed.
            unsafe { reply(request, c"404 Not Found", &format!("the file did not open: {error}")) };
            return Streamed::Answered;
        }
    };
    let length = metadata.len();
    let name = match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => "file".to_string(),
    };
    let disposition = match attachment {
        true => format!("Content-Disposition: attachment; filename=\"{name}\"\r\n"),
        false => String::new(),
    };
    // The head, written by hand: esp-idf-svc's response would be chunked, and
    // ESP-IDF's own sends the head and body in one call, with the body in RAM.
    // `Connection: close` gives the session back once the file has gone.
    // The sandbox makes a page from the card, an HTML file of any name, a
    // document of no origin: a script in it could not pass the WebSocket's Origin check
    // and drive the stand. `nosniff` keeps a browser from taking a file for
    // a page its type does not say it is.
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {length}\r\nCache-Control: no-store\r\n\
         Connection: close\r\nContent-Security-Policy: sandbox allow-scripts\r\nX-Content-Type-Options: nosniff\r\n{disposition}\r\n",
        content_type(path)
    );
    if !send_request_bytes(request, head.as_bytes()) {
        return Streamed::Broken;
    }
    let mut left = length;
    while left > 0 {
        let wanted = match usize::try_from(left) {
            Ok(left) if left < piece.len() => left,
            _ => piece.len(),
        };
        let read = match read_full(&mut file, &mut piece[..wanted]) {
            Ok(0) | Err(_) => return Streamed::Broken,
            Ok(read) => read,
        };
        if !send_request_bytes(request, &piece[..read]) {
            return Streamed::Broken;
        }
        left -= read as u64;
    }
    Streamed::Whole
}

/// **`/noise`'s bytes**, on the download thread: its head, with the exact
/// length, then the piece filled with one byte and sent again and again:
/// the radio's sending alone, with no card read between the sends.
fn stream_noise(request: *mut sys::httpd_req_t, kb: usize, piece: &mut [u8]) -> Streamed {
    let length = kb * 1024;
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {length}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    if !send_request_bytes(request, head.as_bytes()) {
        return Streamed::Broken;
    }
    piece.fill(0x5a);
    let mut left = length;
    while left > 0 {
        let sending = left.min(piece.len());
        if !send_request_bytes(request, &piece[..sending]) {
            return Streamed::Broken;
        }
        left -= sending;
    }
    Streamed::Whole
}

/// **A pack** (pack.rs), on the download thread: refused with a plain reply
/// before its first byte, or streamed through the session.
fn stream_pack(request: *mut sys::httpd_req_t, query: &pack::Query, piece: &mut [u8]) -> Streamed {
    // A closure that sends through this request: pack.rs knows nothing of
    // ESP-IDF, only how to hand over bytes. `&mut dyn FnMut` lets it call a
    // closure that is a different type each time it is written.
    let mut send = |bytes: &[u8]| send_request_bytes(request, bytes);
    match pack::stream(query, piece, &mut send) {
        pack::Outcome::Whole => Streamed::Whole,
        pack::Outcome::Refused(status, why) => {
            // SAFETY: the copy, not yet completed, and nothing sent on it.
            unsafe { reply(request, status, &why) };
            Streamed::Answered
        }
        pack::Outcome::Broken => Streamed::Broken,
    }
}

/// Send raw bytes on a download's session, from the download thread: a
/// short send is followed by the rest; `false` when the browser has gone.
fn send_request_bytes(request: *mut sys::httpd_req_t, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        // SAFETY: the async copy, alive until completed; the bytes are
        // borrowed across the call, which copies them into the socket.
        let sent = unsafe { sys::httpd_send(request, bytes.as_ptr() as *const c_char, bytes.len()) };
        if sent <= 0 {
            return false;
        }
        bytes = &bytes[sent as usize..];
    }
    true
}
