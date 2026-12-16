//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The captive portal's rules, with no ESP-IDF** (doc/protocol.md, "Transport": the Wi-Fi
//! row): the answer the DNS responder sends to a question (dns.rs sends it), and which requests
//! the web server sends on to the home page (web.rs). A phone that joins a network asks for a
//! page of its maker's -- Android's `generate_204`, Apple's `hotspot-detect.html`, Windows'
//! `connecttest.txt` -- to learn whether the internet is there. The stand's DNS answers every
//! name with the stand's address, so that request reaches the stand's own server, and its
//! redirect to the home page tells the phone that the network has a portal: the phone opens the
//! home page by itself, in its captive-portal window.
//!
//! Bytes and text in, bytes and a yes or no out, so crates/firmware_host tests both rules on the
//! desktop.
//!
//! ## Where the answer came from
//!
//! garden's portal answers the same way (portal/src/server.rs, `dns_answer`), for its fixed
//! 192.168.4.1, and its reasons are kept below. Here the address is the one in use, which `wifi
//! set address=` chooses for the next restart, and more messages get no answer than garden's
//! refuses: a datagram shorter than a header, which garden's thread drops before asking; a
//! message of no question, and one that is not a standard query, whatever bytes follow their
//! headers; and a name longer than DNS allows, a malformed one.

use std::net::Ipv4Addr;

// --- the DNS answer (RFC 1035, 4.1) ------------------------------------------------------------

/// **A DNS message's header**: twelve bytes, before the question. Bytes 0 and 1 are the id;
/// byte 2 holds QR, the top bit, the opcode, the four bits under it, then AA, TC and RD; byte 3
/// holds RA, three bits kept at zero and the response code; then four counts of 16 bits each,
/// big-endian: questions, answers, authority records, additional records.
const HEADER_BYTES: usize = 12;

/// QR in byte 2: set in a response.
const RESPONSE: u8 = 0x80;

/// The opcode's four bits in byte 2, under QR: 0 is a standard query.
const OPCODE: u8 = 0x78;

/// **The longest name DNS allows, as the bytes it takes on the wire**: 255, every label's length
/// byte and the final zero included (RFC 1035, 2.3.4).
const LONGEST_NAME_BYTES: usize = 255;

/// **A label's length byte, its top two bits**: 00 for a label of up to 63 bytes, 11 for a
/// compression pointer (RFC 1035, 4.1.4), 01 and 10 reserved.
const NOT_A_LABEL: u8 = 0xC0;

/// **The answer's time to live: 10 s.** A short one, because this answer is a lie with a lifetime:
/// every name leads to the stand only while the phone is on the stand's network, and a long one
/// would follow the phone home and break the real internet for that name (garden's reason).
const TTL_SECONDS: u32 = 10;

/// **The answer to a DNS query**: one A record that gives `address`, the stand's, for the name
/// asked, whatever it is; `None` for a message that gets no answer.
///
/// **Every name, and every type of question.** The stand is no resolver and has nothing upstream
/// to ask: on its network the honest answer is "everything is here", and a phone that asked for
/// something else is about to be redirected anyway (garden's reason). An AAAA, an HTTPS or an
/// ANY question gets the A record too, as garden's portal answers them: a phone asks for A and
/// AAAA side by side and takes the A.
///
/// **No answer** to a message too short for its header, to a response (QR set: answering it
/// would start a loop between two responders), to anything but a standard query, to a message
/// with no question, and to a malformed name: one that runs off the end of the datagram, one too
/// long, one holding a compression pointer -- in a question, a pointer has nothing before it to
/// point at, and refusing beats following it (garden's reason) -- and one with no room left for
/// its type and class.
///
/// **The question is echoed, not re-encoded**: a DNS answer repeats the question section, and
/// copying the bytes that arrived is both shorter and incapable of disagreeing with what was
/// asked, which a re-encoder that mishandled a label's length would do silently (garden's
/// reason). Only the first question is answered, the count set to one; the records after it, an
/// EDNS one among them, are left out.
pub fn dns_answer(query: &[u8], address: Ipv4Addr) -> Option<Vec<u8>> {
    // A guard clause for each refusal, in the order of the bytes. Indexing a slice past its end
    // panics, so the length is looked at before any byte of the header is read.
    if query.len() < HEADER_BYTES {
        return None;
    }
    if query[2] & RESPONSE != 0 {
        return None;
    }
    if query[2] & OPCODE != 0 {
        return None;
    }
    // The question count, bytes 4 and 5: `from_be_bytes` reads them as one big-endian number.
    if u16::from_be_bytes([query[4], query[5]]) == 0 {
        return None;
    }

    // **The first question's name**, from byte 12: labels, each a length byte and that many
    // bytes, ended by a zero byte, the root's empty label (RFC 1035, 3.1).
    let mut at = HEADER_BYTES;
    loop {
        // `get` answers `None` past the slice's end where indexing would panic: the name ran
        // off the end of the datagram.
        let Some(&length) = query.get(at) else {
            return None;
        };
        if length & NOT_A_LABEL != 0 {
            return None;
        }
        // Past the length byte and the label it announces; the zero byte is its own label.
        at += 1 + length as usize;
        if at - HEADER_BYTES > LONGEST_NAME_BYTES {
            return None;
        }
        if length == 0 {
            break;
        }
    }
    // The question's type and class, two bytes each, end it.
    let end = at + 4;
    if end > query.len() {
        return None;
    }
    let question = &query[HEADER_BYTES..end];

    // The header, the question and a record of 16 bytes.
    let mut answer = Vec::with_capacity(end + 16);
    // The id, echoed: the phone pairs the answer with its question by it.
    answer.extend_from_slice(&query[0..2]);
    // 81 80: QR set, a response, to a standard query; RD, recursion desired, and RA, recursion
    // available, as a resolver's answers read; no error.
    answer.extend_from_slice(&[0x81, 0x80]);
    // One question, one answer, no authority record and no additional one.
    answer.extend_from_slice(&[0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
    answer.extend_from_slice(question);
    // The answer record. Its name is `C0 0C`, a compression pointer to byte 12, where the
    // question's name starts: the standard way not to repeat it.
    answer.extend_from_slice(&[0xC0, 0x0C]);
    // Type A, class IN.
    answer.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);
    // The time to live, 32 bits, big-endian, as `to_be_bytes` gives them.
    answer.extend_from_slice(&TTL_SECONDS.to_be_bytes());
    // Four bytes of data: the address, in the order it is written, 192 first.
    answer.extend_from_slice(&[0x00, 0x04]);
    answer.extend_from_slice(&address.octets());
    Some(answer)
}

// --- the redirect ------------------------------------------------------------------------------

/// **Whether a request for a page is redirected to the home page**, a view, the console or a path
/// the server does not serve: one whose `Host` names anything but the stand -- a phone's
/// captive-portal check among them, and a view asked for by another name, whose WebSocket the
/// stand would refuse. The stand's own address, with or without the port, `:80`, is its pages'
/// own: they are served there, and a path they do not have stays not found; so does a request
/// with no `Host`, or an empty one, which names nowhere.
pub fn redirected(host: &str, address: Ipv4Addr) -> bool {
    let host = host.trim();
    let own = address.to_string();
    let own_with_port = format!("{own}:80");
    match host {
        "" => false,
        // A guard on the arm: the host is the stand's, said either way.
        named if named == own || named == own_with_port => false,
        _ => true,
    }
}

/// **Where the redirect sends a phone**: the home page, at the stand's address,
/// `http://192.168.71.1/` with the defaults.
pub fn location(address: Ipv4Addr) -> String {
    format!("http://{address}/")
}
