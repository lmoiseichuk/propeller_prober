//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The telnet console** (protocol.md, "Transport"): port 23 on the stand's network, the same
//! lines as the USB console and a browser's WebSocket, for `telnet 192.168.71.1`, `nc` or a
//! script's socket. It is a network client like a browser: it may command and always `stop`,
//! and the motor's manual control stays the USB console's. It shares the four network clients'
//! slots with the browsers (web.rs), whose sender writes its lines, ended by CR LF; it is never
//! pinged, and is lost when its connection closes, TCP's keepalive finding one that vanished.
//!
//! **Telnet's options are read and dropped.** A telnet program may open with option requests:
//! bytes from IAC (255) on. None is ever agreed, so the program stays in its plain line mode,
//! echoing what is typed itself and sending each line whole.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
// `AsRawFd` gives a socket's number, which lwIP's own calls take.
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};

use esp_idf_svc::sys;

use crate::cores;
use crate::placement::{self, Stack};
use crate::web::{self, ClientId, Recipients};

/// Telnet's own port: `telnet <address>` needs no other.
const PORT: u16 = 23;

/// The longest line a client may send (protocol.md: 200 bytes).
const LONGEST_LINE: usize = 200;

/// The listener's stack, and each reader's: they read bytes into a small buffer. Both in PSRAM
/// (crate::placement, "Threads on PSRAM stacks"): lwIP copies a socket's bytes with the CPU, and
/// a line goes to the main loop to run, so neither thread reaches a flash operation or the card.
const LISTENER_STACK_BYTES: usize = 4 * 1024;
const READER_STACK_BYTES: usize = 4 * 1024;

/// TCP keepalive: a probe after 5 s of silence, then every 2 s, the peer given up after 3
/// unanswered, so a console whose link vanished is let go about 11 s later.
const KEEPALIVE_IDLE_S: i32 = 5;
const KEEPALIVE_INTERVAL_S: i32 = 2;
const KEEPALIVE_PROBES: i32 = 3;

/// Telnet's "interpret as command" byte, and the ones after it that matter here.
const IAC: u8 = 255;
const SUBNEGOTIATION_BEGIN: u8 = 250;
const SUBNEGOTIATION_END: u8 = 240;
/// WILL, WONT, DO and DONT: each followed by one option byte.
const OPTION_VERBS: core::ops::RangeInclusive<u8> = 251..=254;

static STARTED: AtomicBool = AtomicBool::new(false);

/// **Start the listener**, once, with the web server.
pub fn start() -> Result<(), String> {
    // `swap` answers what was there and leaves `true`: a second call does nothing.
    if STARTED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let listener = match TcpListener::bind(("0.0.0.0", PORT)) {
        Ok(listener) => listener,
        Err(error) => return Err(format!("port {PORT} not opened: {error}")),
    };
    // The listener and each reader on the system's core, on PSRAM stacks (crate::placement,
    // "Threads on PSRAM stacks").
    let spawned = placement::spawn("wifi", c"telnet", LISTENER_STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Psram, move || {
        // `incoming` waits for each connection in turn, for ever.
        for connection in listener.incoming() {
            match connection {
                Ok(stream) => accept(stream),
                // A connection that failed as it came: the next one.
                Err(_) => continue,
            }
        }
    });
    match spawned {
        Ok(_) => Ok(()),
        Err(error) => Err(format!("the telnet listener did not start: {error}")),
    }
}

/// A new connection: a slot, its keepalive, and a reader of its own; or a refusal when four
/// network clients are on already.
fn accept(stream: TcpStream) {
    let address = match stream.peer_addr() {
        Ok(SocketAddr::V4(peer)) => peer.ip().octets(),
        _ => [0, 0, 0, 0],
    };
    let fd = stream.as_raw_fd();
    keep_alive(fd);
    let Some(client) = web::open_telnet(fd, address) else {
        refuse(stream);
        return;
    };
    let spawned = placement::spawn("wifi", c"telnet_in", READER_STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Psram, move || {
        read_lines(stream, client)
    });
    if spawned.is_err() {
        // No reader: the slot goes back at once, and the stream was moved into the closure
        // that never ran, which dropped it and closed the connection.
        web::telnet_closed(client);
    }
}

/// **A fifth network client, refused** with a line that says why. Closed gracefully: the
/// sending side shut down after the line, and what the client sent read and dropped until it
/// closes too, or a second passes. A socket closed with unread bytes in it is reset, and a
/// reset can lose the line before the client reads it.
fn refuse(mut stream: TcpStream) {
    let _ = stream.write_all(b"error - code=busy text=the stand takes four network clients at once\r\n");
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(1)));
    let mut drain = [0u8; 64];
    // Until the client closes (0), or the second passes (an error).
    while let Ok(count) = stream.read(&mut drain) {
        if count == 0 {
            break;
        }
    }
    // `stream` is dropped here: the connection closes.
}

/// TCP keepalive on a console's socket ([`KEEPALIVE_IDLE_S`] and the rest).
fn keep_alive(fd: i32) {
    let options = [
        (sys::SOL_SOCKET as i32, sys::SO_KEEPALIVE as i32, 1),
        (sys::IPPROTO_TCP as i32, sys::TCP_KEEPIDLE as i32, KEEPALIVE_IDLE_S),
        (sys::IPPROTO_TCP as i32, sys::TCP_KEEPINTVL as i32, KEEPALIVE_INTERVAL_S),
        (sys::IPPROTO_TCP as i32, sys::TCP_KEEPCNT as i32, KEEPALIVE_PROBES),
        // Each line leaves at once, not after the last one's acknowledgement.
        (sys::IPPROTO_TCP as i32, sys::TCP_NODELAY as i32, 1),
    ];
    for (level, name, value) in options {
        // SAFETY: an open socket's option set from an `i32` on this stack, its size given.
        unsafe {
            sys::lwip_setsockopt(fd, level, name, &value as *const i32 as *const core::ffi::c_void, core::mem::size_of::<i32>() as sys::socklen_t);
        }
    }
}

/// Where the reader is in telnet's command bytes.
#[derive(Clone, Copy)]
enum Telnet {
    /// Text.
    Text,
    /// After IAC: a command's byte comes.
    Command,
    /// After WILL, WONT, DO or DONT: their option's byte comes.
    Option,
    /// Inside a subnegotiation, until IAC SE.
    Subnegotiation,
    /// IAC inside a subnegotiation: SE ends it.
    SubnegotiationCommand,
}

/// **A console's reader**: its bytes, telnet's commands dropped, into lines for the main loop,
/// until the connection ends; then its slot is freed, and only then the socket closed.
fn read_lines(mut stream: TcpStream, client: ClientId) {
    let mut buffer = [0u8; 256];
    let mut line: Vec<u8> = Vec::with_capacity(LONGEST_LINE);
    let mut too_long = false;
    let mut state = Telnet::Text;
    loop {
        let count = match stream.read(&mut buffer) {
            // 0: the peer closed, or the board shut the socket down.
            Ok(0) | Err(_) => break,
            Ok(count) => count,
        };
        for &byte in &buffer[..count] {
            state = match (state, byte) {
                (Telnet::Text, IAC) => Telnet::Command,
                (Telnet::Command, IAC) => Telnet::Text, // an escaped 255: not ASCII, dropped
                (Telnet::Command, SUBNEGOTIATION_BEGIN) => Telnet::Subnegotiation,
                (Telnet::Command, verb) if OPTION_VERBS.contains(&verb) => Telnet::Option,
                (Telnet::Command, _) => Telnet::Text,
                (Telnet::Option, _) => Telnet::Text,
                (Telnet::Subnegotiation, IAC) => Telnet::SubnegotiationCommand,
                (Telnet::Subnegotiation, _) => Telnet::Subnegotiation,
                (Telnet::SubnegotiationCommand, SUBNEGOTIATION_END) => Telnet::Text,
                (Telnet::SubnegotiationCommand, _) => Telnet::Subnegotiation,
                (Telnet::Text, text) => {
                    take_byte(client, text, &mut line, &mut too_long);
                    Telnet::Text
                }
            };
        }
    }
    web::telnet_closed(client);
    // `stream` is dropped as this function ends: the socket closes after its slot was freed.
}

/// One byte of text: a line ends at LF, and a CR before it, or after it as telnet's CR NUL,
/// is no part of it (protocol.md, the Lines row).
fn take_byte(client: ClientId, byte: u8, line: &mut Vec<u8>, too_long: &mut bool) {
    match byte {
        b'\n' => {
            if *too_long {
                let text = format!("error - code=syntax text=a line is at most {LONGEST_LINE} bytes");
                web::post(Recipients::browser(client), &text, false);
            } else if !line.is_empty() {
                web::telnet_line(client, line);
            }
            line.clear();
            *too_long = false;
        }
        b'\r' | 0 => {}
        _ if line.len() < LONGEST_LINE => line.push(byte),
        _ => *too_long = true,
    }
}
