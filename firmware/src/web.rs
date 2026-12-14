//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stand's web server** (doc/protocol.md, "Transport": the Wi-Fi,
//! Liveness and Lines rows): ESP-IDF's HTTP server on port 80 of the access
//! point's address ([`crate::wifi`] starts it), with three routes:
//!
//! | Route | What it does |
//! |---|---|
//! | `GET /` | the home page; until the stand's pages are written, a small console on the WebSocket, with the STOP button |
//! | `/ws` | the WebSocket: the console's lines, one per text frame, both ways |
//! | `GET /files/<path>` | a file from the card, streamed; `?download=1` asks the browser to save it |
//!
//! Not here yet: the pages and `/assets/`, `GET /pack` (ZIP packs), and
//! the captive portal, which needs a DNS responder that answers every name
//! with the stand's address and a redirect of any other host name to the
//! home page. garden's portal has both, but for one fixed address and inside
//! its 60 s window (wifi_integration.md says what it would take). Until then
//! a phone's captive-portal check finds no internet, and the screen's page
//! code, `http://192.168.71.1/`, still opens the home page.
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
//! - **the server's task**, ESP-IDF's, on core 0 at priority 5, below the
//!   main loop's 6: the handlers below, the WebSocket's frames, and every
//!   write to a WebSocket's socket, which the sender queues to it;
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
use std::fs::{self, File};
use std::io::Read;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{self, esp};

use crate::files;
use crate::lines;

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
const WAIT_ABOVE_BYTES: usize = 16 * 1024;

/// How long such a thread waits for room, at most, for one line.
const ROOM_PATIENCE: Duration = Duration::from_secs(5);

/// Browsers' lines waiting for the main loop, all browsers together. The
/// main loop takes them every millisecond, so this fills only when it is
/// stuck; a line that finds it full is answered `busy`.
const WAITING_LINES: usize = 16;

/// Lines taken from one browser's queue for one batch.
const LINES_PER_BATCH: usize = 16;

/// **How long one write to a WebSocket may block the server's task.** Its
/// sockets keep ESP-IDF's 5 s otherwise, and one phone that walked away would
/// then hold the one task, and every other browser's pings, for 5 s.
const SEND_TIMEOUT_US: i64 = 200_000;

/// How long the sender waits for the server's task to have written a batch
/// before it gives the browser up.
const DELIVERY_PATIENCE: Duration = Duration::from_secs(5);

/// The server's sessions: 4 WebSockets and a browser's parallel requests.
/// ESP-IDF keeps 3 sockets more for itself, so lwIP needs 15
/// (CONFIG_LWIP_MAX_SOCKETS, sdkconfig.defaults).
const SESSIONS: u16 = 12;

/// The routes: three now, room for the pages, `/assets/*` and `/pack`.
const ROUTES: u16 = 8;

/// The server task's stack: the handlers format text and hold a client's
/// line on it.
const SERVER_STACK_BYTES: usize = 10 * 1024;

/// The sender's stack, and the downloader's, which reads the card through
/// FatFs and the SD driver as the card's thread does.
const SENDER_STACK_BYTES: usize = 6 * 1024;
const DOWNLOAD_STACK_BYTES: usize = 8 * 1024;

/// A download's piece, on the heap: 270 of them for a 4.3 MB recording.
const PIECE_BYTES: usize = 16 * 1024;

/// WebSocket opcodes (RFC 6455, 5.2), each in a frame's first byte with the
/// FIN bit, 0x80: a frame here is always whole.
const FRAME_FINAL: u8 = 0x80;
const OPCODE_TEXT: u8 = 0x1;
const OPCODE_PING: u8 = 0x9;

// --- who a line is for ---------------------------------------------------------------

/// **One browser's session on the WebSocket**: its slot, 0 to 3, and its
/// number, counted from 1 since boot, which names it, `browser<number>`
/// (protocol.md: `usb`, `browser1` ...). `Copy`: two plain numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ClientId {
    pub slot: usize,
    pub number: u32,
}

impl ClientId {
    /// Its name in the lines: `browser3`.
    pub fn name(&self) -> String {
        format!("browser{}", self.number)
    }
}

/// In [`Recipients::browsers`], every session the slot holds.
const ANY_SESSION: u32 = u32::MAX;

/// **Who a line goes to**: the USB console or not, and for each browser slot
/// the session that gets it, 0 for none. `Copy`, so lines.rs can keep it in
/// a thread's `Cell` and carry it into a card job.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipients {
    pub usb: bool,
    pub browsers: [u32; MAX_CLIENTS],
}

impl Recipients {
    /// Nobody.
    pub const NOBODY: Recipients = Recipients { usb: false, browsers: [0; MAX_CLIENTS] };

    /// The USB console alone: every line that is no one's reply.
    pub const USB: Recipients = Recipients { usb: true, browsers: [0; MAX_CLIENTS] };

    /// The USB console and every browser: `stop`, `warning`, `event` and
    /// `dwell` lines (protocol.md, the Lines row).
    pub const EVERYONE: Recipients = Recipients { usb: true, browsers: [ANY_SESSION; MAX_CLIENTS] };

    /// One browser alone.
    pub fn browser(client: ClientId) -> Recipients {
        Recipients::NOBODY.and_browser(client)
    }

    /// These, and one browser more.
    pub fn and_browser(mut self, client: ClientId) -> Recipients {
        if client.slot < MAX_CLIENTS {
            self.browsers[client.slot] = client.number;
        }
        self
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
    /// Whether it has sent a line: a page speaks first (protocol.md, the
    /// Lines row), so no line goes to it before, the broadcast ones included.
    spoke: bool,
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

/// The stand's address, for the Origin check: the board's own page comes
/// from `http://<address>`.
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
            let after = client.queued_bytes + line.len();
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
        !client.closing && recipients.includes(client.id) && client.queued_bytes > WAIT_ABOVE_BYTES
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

/// The card is free for a download.
const CARD_FREE: u8 = 0;
/// A download reads it.
const CARD_DOWNLOADING: u8 = 1;
/// The console holds it: a recording, and an experiment once there are any.
const CARD_HELD: u8 = 2;

/// Who has the card, as one atomic, so that a download and a recording can
/// never both start: each claims it with one compare-and-swap.
static CARD: AtomicU8 = AtomicU8::new(CARD_FREE);

/// Why a download was refused.
enum Refused {
    /// A recording or an experiment holds the card.
    Held,
    /// Another download runs.
    Downloading,
}

/// **Hold the card for the console**: `false` while a download runs, which
/// the console answers `busy`. Holding it twice is holding it.
pub fn hold_card() -> bool {
    // `compare_exchange` stores CARD_HELD only if the value is CARD_FREE, and
    // answers what it found either way, atomically.
    match CARD.compare_exchange(CARD_FREE, CARD_HELD, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => true,
        Err(CARD_HELD) => true,
        Err(_) => false,
    }
}

/// Let downloads have the card again.
pub fn release_card() {
    let _ = CARD.compare_exchange(CARD_HELD, CARD_FREE, Ordering::AcqRel, Ordering::Acquire);
}

/// Whether a download is reading the card: `card eject`, `card test`,
/// `card mount` and `file delete` wait for it.
pub fn downloading() -> bool {
    CARD.load(Ordering::Acquire) == CARD_DOWNLOADING
}

/// Claim the card for a download.
fn begin_download() -> Result<(), Refused> {
    match CARD.compare_exchange(CARD_FREE, CARD_DOWNLOADING, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => Ok(()),
        Err(CARD_HELD) => Err(Refused::Held),
        Err(_) => Err(Refused::Downloading),
    }
}

/// The download has ended.
fn end_download() {
    let _ = CARD.compare_exchange(CARD_DOWNLOADING, CARD_FREE, Ordering::AcqRel, Ordering::Acquire);
}

// --- the server ------------------------------------------------------------------------

/// **Start the server**, once the access point runs: the sender and the
/// downloader first, then ESP-IDF's server and its three routes. Once a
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
        // Below the main loop's 6.
        task_priority: 5,
        stack_size: SERVER_STACK_BYTES,
        // Core 0, with the main loop: core 1 is the DShot line's.
        core_id: 0,
        // Zero would ask for a stack from memory with no capabilities, which
        // none has (garden's portal learned this as ESP_ERR_HTTPD_TASK).
        task_caps: sys::MALLOC_CAP_INTERNAL | sys::MALLOC_CAP_8BIT,
        max_req_hdr_len: sys::CONFIG_HTTPD_MAX_REQ_HDR_LEN as usize,
        max_uri_len: sys::CONFIG_HTTPD_MAX_URI_LEN as usize,
        server_port: 80,
        // The server's own control socket, on the loopback.
        ctrl_port: 32768,
        max_open_sockets: SESSIONS,
        max_uri_handlers: ROUTES,
        max_resp_headers: 8,
        backlog_conn: 5,
        // At the session limit, the session heard from least recently goes:
        // never a live WebSocket, whose pongs keep it recent.
        lru_purge_enable: true,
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
    let routes: [(&'static CStr, Handler, bool); 3] =
        [(c"/", serve_home, false), (c"/ws", serve_frame, true), (c"/files/*", serve_file, false)];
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
    let (downloads, incoming_downloads) = mpsc::sync_channel::<Download>(1);
    let spawned = std::thread::Builder::new()
        .name("download".into())
        .stack_size(DOWNLOAD_STACK_BYTES)
        .spawn(move || serve_downloads(incoming_downloads));
    if let Err(error) = spawned {
        return Err(format!("the download thread did not start: {error}"));
    }
    *lock_downloads() = Some(downloads);
    let spawned = std::thread::Builder::new()
        .name("ws_out".into())
        .stack_size(SENDER_STACK_BYTES)
        .spawn(send_lines);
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

// --- GET / -----------------------------------------------------------------------------------

/// **The home page, for now**: a console on the WebSocket, with the STOP
/// button and the Escape key that every page has (protocol.md, "The
/// pages"). It speaks first, with `hello`, and keeps the last 400 lines.
const HOME_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>propeller_prober</title>
<style>
body{font:14px monospace;margin:8px;background:#fff;color:#000}
#stop{background:#c00;color:#fff;font:bold 28px sans-serif;width:100%;padding:12px;border:0}
#log{white-space:pre-wrap;height:60vh;overflow:auto;border:1px solid #888;padding:4px;margin:8px 0}
#line{width:75%}
</style></head><body>
<button id="stop">STOP</button>
<p>propeller_prober's console: the stand's pages are not written yet. Lines as protocol.md's
"Console and scripting"; a file from the card is GET /files/&lt;path&gt;. Unplugging the
charger is the stop that works when the software does not.</p>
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
const socket = new WebSocket("ws://" + location.host + "/ws");
function send(text) {
  if (text.length === 0 || socket.readyState !== WebSocket.OPEN) return;
  socket.send(text);
  // A passphrase typed for `wifi set` is never shown on a page.
  show("> " + text.replace(/passphrase=\S+/, "passphrase=(not shown)"));
}
socket.onopen = () => send("hello");
socket.onmessage = (message) => show(message.data);
socket.onclose = () => show("-- the connection closed: reload the page");
document.getElementById("stop").onclick = () => send("stop");
document.addEventListener("keydown", (key) => { if (key.key === "Escape") send("stop"); });
document.getElementById("form").onsubmit = (submitted) => {
  submitted.preventDefault();
  const field = document.getElementById("line");
  send(field.value.trim());
  field.value = "";
};
</script></body></html>
"#;

/// `GET /`.
unsafe extern "C" fn serve_home(request: *mut sys::httpd_req_t) -> sys::esp_err_t {
    sys::httpd_resp_set_type(request, c"text/html; charset=utf-8".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Cache-Control".as_ptr(), c"no-store".as_ptr());
    // `c_char` is `u8` on this target and `i8` on others: the cast keeps the
    // code the same for both.
    sys::httpd_resp_send(request, HOME_PAGE.as_ptr() as *const c_char, HOME_PAGE.len() as isize)
}

/// A short text reply with its status, as `400 Bad Request`.
unsafe fn reply(request: *mut sys::httpd_req_t, status: &CStr, text: &str) -> sys::esp_err_t {
    sys::httpd_resp_set_status(request, status.as_ptr());
    sys::httpd_resp_set_type(request, c"text/plain; charset=utf-8".as_ptr());
    sys::httpd_resp_set_hdr(request, c"Cache-Control".as_ptr(), c"no-store".as_ptr());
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
        let id = ClientId { slot, number };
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
        match shared.incoming.len() < WAITING_LINES {
            true => {
                shared.incoming.push_back(Incoming { client, line });
                WAITING.store(shared.incoming.len(), Ordering::Release);
                true
            }
            false => false,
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

/// A batch on its way to the server's task, and the way its outcome comes
/// back.
struct Delivery {
    batch: Batch,
    done: SyncSender<bool>,
}

/// **The sender's thread**: waits for lines or for the ping's time, takes a
/// batch for each browser, and has the server's task write each one.
fn send_lines() {
    let mut next_ping = Instant::now() + PING_EVERY;
    loop {
        // A `loop` that ends with `break <value>` is an expression: the
        // batches, taken under the lock, which is let go at the block's end.
        let batches = {
            let mut shared = lock();
            loop {
                let now = Instant::now();
                let ping = now >= next_ping;
                if ping {
                    next_ping = now + PING_EVERY;
                }
                let batches = take_batches(&mut shared, ping);
                if !batches.is_empty() {
                    break batches;
                }
                let wait = next_ping.saturating_duration_since(Instant::now());
                // Lets the lock go while it waits, and takes it again.
                shared = match WORK.wait_timeout(shared, wait) {
                    Ok((guard, _)) => guard,
                    Err(poisoned) => poisoned.into_inner().0,
                };
            }
        };
        // Lines were taken out: a thread waiting for room looks again.
        ROOM.notify_all();
        for batch in batches {
            deliver(batch);
        }
    }
}

/// Take each browser's waiting lines, up to [`LINES_PER_BATCH`], as one
/// batch of text frames, with a ping last when one is due.
fn take_batches(shared: &mut Shared, ping: bool) -> Vec<Batch> {
    let mut batches = Vec::new();
    for client in shared.clients.iter_mut().flatten() {
        if client.closing {
            continue;
        }
        let mut bytes = Vec::new();
        let mut taken = 0;
        while taken < LINES_PER_BATCH {
            let Some(line) = client.outgoing.pop_front() else {
                break;
            };
            client.queued_bytes -= line.len();
            push_frame(&mut bytes, OPCODE_TEXT, line.as_bytes());
            taken += 1;
        }
        // The queue has drained: a later overflow is said again.
        if client.link_full == LinkFull::Said && client.queued_bytes < DROP_ABOVE_BYTES / 2 {
            client.link_full = LinkFull::Clear;
        }
        if ping {
            push_frame(&mut bytes, OPCODE_PING, &[]);
        }
        if !bytes.is_empty() {
            batches.push(Batch { client: client.id, fd: client.fd, bytes });
        }
    }
    batches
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

/// **Have the server's task write a batch**, and wait for it: written, or
/// the browser is closed.
fn deliver(batch: Batch) {
    let handle = server();
    if handle.is_null() {
        return;
    }
    let client = batch.client;
    let fd = batch.fd;
    // A channel with room for its one answer, so the server's task never
    // waits to give it, even after the sender has stopped waiting.
    let (done, outcome) = mpsc::sync_channel(1);
    let delivery = Box::into_raw(Box::new(Delivery { batch, done })) as *mut c_void;
    // SAFETY: a running server's handle; the box goes to the server's task,
    // whose `write_batch` takes it back, once.
    let queued = unsafe { sys::httpd_queue_work(handle, Some(write_batch), delivery) };
    if queued != sys::ESP_OK {
        // SAFETY: the work was not queued, so the box is still this thread's.
        drop(unsafe { Box::from_raw(delivery as *mut Delivery) });
        close_marked(client, fd);
        return;
    }
    match outcome.recv_timeout(DELIVERY_PATIENCE) {
        Ok(true) => {}
        Ok(false) | Err(_) => close_marked(client, fd),
    }
}

/// **On the server's task**: write a batch to its socket, if the socket is
/// still that browser's session. On this task the check and the write
/// cannot be split by the session's end, so a batch never reaches a later
/// session that reused the socket's number.
unsafe extern "C" fn write_batch(argument: *mut c_void) {
    let delivery = Box::from_raw(argument as *mut Delivery);
    let handle = server();
    let written = match still_open(handle, delivery.batch.client, delivery.batch.fd) {
        true => write_all(handle, delivery.batch.fd, &delivery.batch.bytes),
        false => false,
    };
    // The sender may have stopped waiting: nobody is told then.
    let _ = delivery.done.send(written);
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

/// Write every byte to a session's socket, through the session's own send
/// function; a short write is followed by the rest. For the server's task.
unsafe fn write_all(handle: sys::httpd_handle_t, fd: i32, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let sent = sys::httpd_socket_send(handle, fd, bytes.as_ptr() as *const c_char, bytes.len(), 0);
        if sent <= 0 {
            return false;
        }
        bytes = &bytes[sent as usize..];
    }
    true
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
/// still that session's: ESP-IDF then closes it, and calls
/// [`close_session`].
fn close_on_server(client: ClientId, fd: i32) {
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
}

/// On the server's task: the close itself, for a session still open.
unsafe extern "C" fn close_if_open(argument: *mut c_void) {
    let target = Box::from_raw(argument as *mut (ClientId, i32));
    let (client, fd) = *target;
    let handle = server();
    if still_open(handle, client, fd) {
        sys::httpd_sess_trigger_close(handle, fd);
    }
}

// --- GET /files/<path> -----------------------------------------------------------------------

/// A download handed from the server's task to the download thread.
struct Download {
    /// ESP-IDF's copy of the request, for use on another thread until it is
    /// completed.
    request: *mut sys::httpd_req_t,
    path: PathBuf,
    /// `?download=1`: the browser saves the file rather than show it.
    attachment: bool,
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
    match sender.try_send(Download { request: copy, path, attachment }) {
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
fn percent_decode(text: &str) -> Option<String> {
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
/// [`PIECE_BYTES`] pieces, the request then completed and the card given
/// back.
fn serve_downloads(incoming: Receiver<Download>) {
    let mut piece = vec![0u8; PIECE_BYTES];
    for download in incoming {
        match stream(&download, &mut piece) {
            Streamed::Whole | Streamed::Answered => {}
            // SAFETY: the copy is not completed yet, so its session is still
            // in use by this request and cannot be another one's.
            Streamed::Broken => unsafe {
                let fd = sys::httpd_req_to_sockfd(download.request);
                sys::httpd_sess_trigger_close(server(), fd);
            },
        }
        // SAFETY: the copy httpd_req_async_handler_begin made, completed
        // once: ESP-IDF frees it, and the server may use its session again.
        unsafe { sys::httpd_req_async_handler_complete(download.request) };
        end_download();
    }
}

/// Send the file: its head, with its exact length, then its bytes. A file
/// that grows meanwhile is sent as long as it was; one that shrinks is cut
/// short, the session closed.
fn stream(download: &Download, piece: &mut [u8]) -> Streamed {
    let request = download.request;
    let metadata = match fs::metadata(&download.path) {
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
    let mut file = match File::open(&download.path) {
        Ok(file) => file,
        Err(error) => {
            // SAFETY: the copy, not yet completed.
            unsafe { reply(request, c"404 Not Found", &format!("the file did not open: {error}")) };
            return Streamed::Answered;
        }
    };
    let length = metadata.len();
    let name = match download.path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => "file".to_string(),
    };
    let disposition = match download.attachment {
        true => format!("Content-Disposition: attachment; filename=\"{name}\"\r\n"),
        false => String::new(),
    };
    // The head, written by hand: esp-idf-svc's response would be chunked, and
    // ESP-IDF's own sends the head and body in one call, with the body in RAM.
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {length}\r\nCache-Control: no-store\r\n{disposition}\r\n",
        content_type(&download.path)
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
        let read = match file.read(&mut piece[..wanted]) {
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
