//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The captive portal's DNS responder** (doc/protocol.md, "Transport": the Wi-Fi row): a thread
//! with a UDP socket on port 53 of the stand's address, the access point's, answering every
//! standard query with that address; [`crate::captive::dns_answer`] makes the bytes. The access
//! point's DHCP names the stand as the DNS server, so every name a phone looks up leads to the
//! stand, and its captive-portal check reaches web.rs's redirect to the home page.
//! [`crate::wifi`] starts it with the access point and stops it with `wifi off`.
//!
//! ## Where it came from
//!
//! garden's portal (portal/src/server.rs: `serve_dns`, and the `start` and `stop` around it),
//! whose thread this is, with its reasons kept below. What differs: the socket is made and bound
//! in [`start`], on the Wi-Fi's thread, before the thread runs, so that a port that cannot be had
//! is said by `start`'s caller, and a [`stop`] at any moment after finds the socket to close; it is
//! bound to the stand's address rather than to every interface's; and the record of the socket
//! carries its start's number, the generation, beside the descriptor, which the thread looks at
//! before each read. garden's compare-and-swap knows the socket by its number alone, which the
//! next start very often takes again at once (garden's own note), so a thread that ended late
//! could take and close its successor's.
//!
//! ## How it stops
//!
//! **Closing the socket is how the thread ends.** The thread waits in `recvfrom`, and nothing
//! else wakes it: a flag it could only look at after a datagram came would leave it alive until
//! somebody made a lookup (garden's reason). So [`stop`] takes the socket out of the record and
//! closes it, and the thread, woken with an error, falls out of its loop. **Whoever takes the
//! socket out of the record closes it, once**: [`stop`], or the thread itself when its socket
//! failed with nobody stopping it, and then only while the record still holds its own
//! generation. So a socket is never closed twice, and never after the system has given its number
//! to the next start's -- which a thread that closed unconditionally would do.

use core::ffi::c_void;
use std::net::Ipv4Addr;
use std::sync::{Mutex, MutexGuard};

use esp_idf_svc::sys;

use crate::captive;
use crate::cores;
use crate::lines;
use crate::placement::{self, Stack};

/// DNS's own port.
const PORT: u16 = 53;

/// **The largest datagram read whole**: a DNS message over UDP is 512 bytes at most without EDNS
/// (RFC 1035, 4.2.1). A longer one is cut to these, and its question, at its start, is still
/// whole: only the records after it are lost, which the answer leaves out anyway.
const LARGEST_QUERY: usize = 512;

/// The thread's stack: the datagram's 512 bytes on it, and the warning's line at worst. In PSRAM
/// (crate::placement, "Threads on PSRAM stacks"): lwIP copies each datagram in and out with the
/// CPU, and the responder reaches no flash operation and no card.
const STACK_BYTES: usize = 4 * 1024;

/// **The responder that runs**: its socket's descriptor and the start that made it.
struct Running {
    socket: i32,
    generation: u32,
}

/// **The record**: the responder that runs, if one does, and the last start's generation.
struct Record {
    running: Option<Running>,
    generations: u32,
}

/// **One lock for the record**, so that taking the socket out of it and closing it is one
/// party's act. `Mutex::new` is a `const fn`, so the `static` is built when the firmware is.
static RECORD: Mutex<Record> = Mutex::new(Record { running: None, generations: 0 });

/// The record, locked; a poisoned lock is taken anyway, as readings.rs says why: plain values a
/// panic cannot leave half-built.
fn lock() -> MutexGuard<'static, Record> {
    match RECORD.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// **Start the responder** on port 53 of `address`, the stand's address in use, unless one runs:
/// the socket made and bound here, then the thread. The error says why none runs.
pub fn start(address: Ipv4Addr) -> Result<(), String> {
    let mut record = lock();
    if record.running.is_some() {
        return Ok(());
    }
    // SAFETY: lwIP's BSD call, with plain numbers.
    let socket = unsafe { sys::lwip_socket(sys::AF_INET as i32, sys::SOCK_DGRAM as i32, 0) };
    if socket < 0 {
        return Err("no socket for it".to_string());
    }
    // **The access point's interface alone**: its own address, not every interface's, so that
    // each answer leaves from the address the phone asked. Port and address go in network byte
    // order, big-endian: `to_be` turns the host's order into it, and `u32::from` reads the
    // address as one number, 192.168.71.1 as 0xC0A84701. lwIP's `sockaddr_in` has a length
    // field of its own, `sin_len`, as BSD's has; `Default` gives every field its zero first.
    let mut local = sys::sockaddr_in::default();
    local.sin_len = core::mem::size_of::<sys::sockaddr_in>() as u8;
    local.sin_family = sys::AF_INET as u8;
    local.sin_port = PORT.to_be();
    local.sin_addr.s_addr = u32::from(address).to_be();
    // SAFETY: the socket just made; the address lives on this stack across the call, which
    // copies it, and its size is given.
    let bound = unsafe {
        sys::lwip_bind(
            socket,
            &local as *const sys::sockaddr_in as *const sys::sockaddr,
            core::mem::size_of::<sys::sockaddr_in>() as sys::socklen_t,
        )
    };
    if bound != 0 {
        // SAFETY: the socket just made, which nothing else has seen: closed once, here.
        unsafe { sys::lwip_close(socket) };
        return Err(format!("port {PORT} of {address} not had"));
    }
    // `wrapping_add` counts past the largest u32 back to 0 rather than panic: two starts four
    // billion apart never meet.
    record.generations = record.generations.wrapping_add(1);
    let generation = record.generations;
    record.running = Some(Running { socket, generation });
    // The lock goes before the thread starts, which takes it itself on its way out.
    drop(record);
    // The system's core, on a PSRAM stack (crate::placement, "Threads on PSRAM stacks").
    let spawned = placement::spawn("wifi", c"dns", STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Psram, move || {
        serve(socket, generation, address)
    });
    match spawned {
        Ok(_) => Ok(()),
        Err(error) => {
            // No thread: the socket goes back here, unless a stop took it meanwhile.
            close_if_still(generation);
            Err(format!("its thread did not start: {error}"))
        }
    }
}

/// **Stop the responder**, if one runs: its socket taken out of the record and closed, which
/// wakes its thread out of `recvfrom` and ends it.
pub fn stop() {
    // `take` leaves `None` in the record and answers what was there, under the lock.
    let taken = lock().running.take();
    if let Some(running) = taken {
        // SAFETY: a descriptor `start` made, taken out of the record under its lock: closed
        // once, here.
        unsafe { sys::lwip_close(running.socket) };
    }
}

/// **The thread**: each datagram read, and answered when it is a question the stand answers,
/// until the socket is closed or fails.
fn serve(socket: i32, generation: u32, address: Ipv4Addr) {
    let mut query = [0u8; LARGEST_QUERY];
    loop {
        // A thread whose start a stop has ended reads no more, even if its socket's number was
        // given out again before it came back here.
        if !current(generation) {
            return;
        }
        let mut from = sys::sockaddr_in::default();
        let mut from_length = core::mem::size_of::<sys::sockaddr_in>() as sys::socklen_t;
        // SAFETY: the record's socket; the buffer and the sender's address are this thread's,
        // their sizes given, and `recvfrom` writes no more than they hold.
        let received = unsafe {
            sys::lwip_recvfrom(
                socket,
                query.as_mut_ptr() as *mut c_void,
                query.len(),
                0,
                &mut from as *mut sys::sockaddr_in as *mut sys::sockaddr,
                &mut from_length,
            )
        };
        // Below zero: closed by `stop`, or failed. Zero is an empty datagram, which is no
        // question, as `dns_answer` says for anything shorter than a header, and no end:
        // garden's thread ended at zero too, which any station's empty datagram could have made
        // it do.
        if received < 0 {
            break;
        }
        let Some(answer) = captive::dns_answer(&query[..received as usize], address) else {
            continue;
        };
        // UDP: sent once, and a lost answer is asked again by the phone.
        // SAFETY: the record's socket; the answer and the sender's address live across the
        // call, which copies them.
        unsafe {
            sys::lwip_sendto(
                socket,
                answer.as_ptr() as *const c_void,
                answer.len(),
                0,
                &from as *const sys::sockaddr_in as *const sys::sockaddr,
                from_length,
            )
        };
    }
    // Ended by an error with nobody stopping it: the socket is closed here, and said.
    // SAFETY: errno, which lwIP set on this thread when `recvfrom` failed.
    let error = unsafe { *sys::__errno() };
    if close_if_still(generation) {
        lines::warning(
            "wifi",
            &format!(
                "the DNS responder stopped (its socket failed, errno {error}): a phone opens the home page by its \
                 code or the address until wifi off and wifi on"
            ),
        );
    }
}

/// Whether the record still holds start `generation`'s socket.
fn current(generation: u32) -> bool {
    match &lock().running {
        Some(running) => running.generation == generation,
        None => false,
    }
}

/// **Close start `generation`'s socket if the record still holds it**: taken out under the lock,
/// closed after it. Answers whether it did.
fn close_if_still(generation: u32) -> bool {
    let taken = {
        let mut record = lock();
        let mine = match &record.running {
            Some(running) => running.generation == generation,
            None => false,
        };
        match mine {
            true => record.running.take(),
            false => None,
        }
    };
    match taken {
        Some(running) => {
            // SAFETY: a descriptor `start` made, taken out of the record under its lock:
            // closed once, here.
            unsafe { sys::lwip_close(running.socket) };
            true
        }
        None => false,
    }
}
