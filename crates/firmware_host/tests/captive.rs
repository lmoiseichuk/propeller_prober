//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's captive.rs on the desktop** (protocol.md, "Transport": the Wi-Fi row). The DNS
//! responder's answer: one A record with the stand's address, the address in use, for any name and
//! any type of question, the id echoed, the flags 81 80 and the counts the answer's own whatever
//! the query's say, the question echoed byte for byte, a time to live of 10 s, the records after
//! the question left out; and no answer at all to a response, to a header cut short, to anything
//! but a standard query, to a message of no question, or to a name that runs off the end, is too
//! long, holds a compression pointer or a reserved label type, or leaves no room for its type and
//! class. The redirect's rule: a request goes to the home page when its Host names anything but the
//! stand, with or without the port.

use std::net::Ipv4Addr;

use firmware_host::captive::{dns_answer, location, redirected};

/// The default address (protocol.md, "Wi-Fi defaults").
const STAND: Ipv4Addr = Ipv4Addr::new(192, 168, 71, 1);

/// Question types: A and ANY (RFC 1035, 3.2.2), AAAA (RFC 3596), HTTPS (RFC 9460).
const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
const TYPE_HTTPS: u16 = 65;
const TYPE_ANY: u16 = 255;

/// The class every phone asks in: IN, the internet.
const CLASS_IN: u16 = 1;

/// The header's length: the question starts after it.
const HEADER: usize = 12;

// --- making queries ------------------------------------------------------------------------------

/// **A name on the wire**: each label its length byte and its bytes, then the root's zero byte.
fn name(dotted: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for label in dotted.split('.') {
        bytes.push(label.len() as u8);
        bytes.extend_from_slice(label.as_bytes());
    }
    bytes.push(0);
    bytes
}

/// **A query as a phone sends it**: the id, the flags 01 00 -- a standard query, recursion
/// desired -- one question and no other record; then the name's bytes, the type and class IN.
fn query_of(id: u16, name_bytes: &[u8], question_type: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&id.to_be_bytes());
    bytes.extend_from_slice(&[0x01, 0x00]);
    bytes.extend_from_slice(&[0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    bytes.extend_from_slice(name_bytes);
    bytes.extend_from_slice(&question_type.to_be_bytes());
    bytes.extend_from_slice(&CLASS_IN.to_be_bytes());
    bytes
}

/// A query for a dotted name.
fn query(id: u16, dotted: &str, question_type: u16) -> Vec<u8> {
    query_of(id, &name(dotted), question_type)
}

// --- reading answers -----------------------------------------------------------------------------

/// The answer to `query`, which must be there.
fn answered(query: &[u8], address: Ipv4Addr) -> Vec<u8> {
    match dns_answer(query, address) {
        Some(answer) => answer,
        None => panic!("no answer to {query:02x?}"),
    }
}

/// A 16-bit big-endian field at `at`.
fn sixteen(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([bytes[at], bytes[at + 1]])
}

/// **Every part of the answer to a query of one question and nothing after it**: the id echoed,
/// the flags 81 80, the counts, the question byte for byte, then one A record of class IN that
/// points back at the question's name, lives 10 s and holds `address`.
fn check_answer(query: &[u8], answer: &[u8], address: Ipv4Addr) {
    let question_end = query.len();
    assert_eq!(answer[0..2], query[0..2], "the id, echoed");
    assert_eq!(answer[2..4], [0x81, 0x80], "the flags");
    assert_eq!(sixteen(answer, 4), 1, "one question");
    assert_eq!(sixteen(answer, 6), 1, "one answer");
    assert_eq!(sixteen(answer, 8), 0, "no authority record");
    assert_eq!(sixteen(answer, 10), 0, "no additional record");
    assert_eq!(
        answer[HEADER..question_end],
        query[HEADER..question_end],
        "the question, echoed"
    );
    let record = &answer[question_end..];
    assert_eq!(record.len(), 16, "one A record: {record:02x?}");
    assert_eq!(
        record[0..2],
        [0xC0, 0x0C],
        "the record's name, a pointer to byte 12"
    );
    assert_eq!(sixteen(record, 2), TYPE_A, "type A");
    assert_eq!(sixteen(record, 4), CLASS_IN, "class IN");
    // The time to live, 32 bits, big-endian: captive.rs's 10 s, pinned, as a bound such as "a
    // minute or less" would let the value drift from the one its comment gives.
    let ttl = u32::from_be_bytes([record[6], record[7], record[8], record[9]]);
    assert_eq!(ttl, 10, "the time to live, in seconds");
    assert_eq!(sixteen(record, 10), 4, "four bytes of address");
    assert_eq!(record[12..16], address.octets(), "the stand's address");
}

// --- the answer ----------------------------------------------------------------------------------

#[test]
fn a_question_for_an_a_record_gets_the_stands_address() {
    let asked = query(0xBEEF, "connectivitycheck.gstatic.com", TYPE_A);
    let answer = answered(&asked, STAND);
    check_answer(&asked, &answer, STAND);
    assert_eq!(answer[0..2], [0xBE, 0xEF]);
    assert_eq!(answer[answer.len() - 4..], [192, 168, 71, 1]);
}

#[test]
fn an_aaaa_question_and_any_other_type_get_the_a_record_too() {
    for question_type in [TYPE_AAAA, TYPE_HTTPS, TYPE_ANY, 0x1234] {
        let asked = query(7, "captive.apple.com", question_type);
        let answer = answered(&asked, STAND);
        check_answer(&asked, &answer, STAND);
        // The question keeps the type it asked; the record is an A all the same.
        let question_end = asked.len();
        assert_eq!(sixteen(&answer, question_end - 4), question_type);
    }
}

#[test]
fn every_name_is_answered_with_the_address_in_use() {
    let elsewhere = Ipv4Addr::new(10, 20, 30, 40);
    for dotted in [
        "www.msftconnecttest.com",
        "detectportal.firefox.com",
        "stand",
        "a.b.c.d.e.f",
    ] {
        for address in [STAND, elsewhere] {
            let asked = query(0x0102, dotted, TYPE_A);
            check_answer(&asked, &answered(&asked, address), address);
        }
    }
    // The root, a name of no label: its zero byte alone.
    let root = query_of(3, &[0], TYPE_A);
    check_answer(&root, &answered(&root, STAND), STAND);
}

#[test]
fn the_flags_are_81_80_whatever_the_query_asked_for_recursion() {
    let mut asked = query(9, "example.com", TYPE_A);
    // RD clear: the answer still says a standard response, recursion desired and available.
    asked[2] = 0x00;
    assert_eq!(answered(&asked, STAND)[2..4], [0x81, 0x80]);
}

#[test]
fn the_flags_and_the_counts_are_the_answers_own_whatever_the_query_says() {
    let mut asked = query(20, "example.com", TYPE_A);
    // Byte 3 with AD and CD set, 0x20 and 0x10, as a resolver that checks signatures asks; then
    // counts of answers and of authority records, which a query does not carry, in both their
    // bytes. None of them is echoed: the answer's flags are 81 80, and its counts one question,
    // one answer and nothing else. `copy_from_slice` writes the four bytes over the range's four;
    // lengths that differ would panic.
    asked[3] = 0x30;
    asked[6..10].copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
    assert_eq!(
        answered(&asked, STAND)[2..12],
        [0x81, 0x80, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn a_question_count_is_read_from_both_its_bytes() {
    // 01 00: 256 questions, so at least one, and answered; a count read from its low byte alone
    // would see none.
    let mut asked = query(21, "example.com", TYPE_A);
    asked[4] = 0x01;
    asked[5] = 0x00;
    check_answer(&asked, &answered(&asked, STAND), STAND);
}

#[test]
fn records_after_the_first_question_are_left_out() {
    // A second question, then an EDNS record, as some resolvers add (RFC 6891): the counts say 2
    // questions and 1 additional record.
    let first = query(11, "example.com", TYPE_A);
    let mut asked = first.clone();
    asked[5] = 2;
    asked[11] = 1;
    asked.extend_from_slice(&name("example.org"));
    asked.extend_from_slice(&TYPE_AAAA.to_be_bytes());
    asked.extend_from_slice(&CLASS_IN.to_be_bytes());
    asked.extend_from_slice(&[
        0x00, 0x00, 0x29, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]);
    let answer = answered(&asked, STAND);
    // The answer is the one to the first question alone.
    check_answer(&first, &answer, STAND);
    assert_eq!(answer.len(), first.len() + 16);
}

#[test]
fn a_name_of_255_bytes_is_answered_and_one_of_256_is_not() {
    // Three labels of 63 bytes take 192 bytes with their lengths, and the root's zero one more.
    let label = "x".repeat(63);
    let longest = format!("{label}.{label}.{label}.{}", "y".repeat(61));
    let too_long = format!("{label}.{label}.{label}.{}", "y".repeat(62));
    assert_eq!(name(&longest).len(), 255);
    assert_eq!(name(&too_long).len(), 256);
    let asked = query(12, &longest, TYPE_A);
    check_answer(&asked, &answered(&asked, STAND), STAND);
    assert_eq!(dns_answer(&query(12, &too_long, TYPE_A), STAND), None);
}

// --- no answer -----------------------------------------------------------------------------------

#[test]
fn a_response_gets_no_answer() {
    let mut asked = query(13, "example.com", TYPE_A);
    asked[2] |= 0x80;
    assert_eq!(dns_answer(&asked, STAND), None);
    // The responder's own answer, sent back to it: never answered, so two responders cannot
    // keep each other busy.
    let answer = answered(&query(13, "example.com", TYPE_A), STAND);
    assert_eq!(dns_answer(&answer, STAND), None);
}

#[test]
fn a_header_cut_short_gets_no_answer() {
    let asked = query(14, "example.com", TYPE_A);
    for length in 0..HEADER {
        assert_eq!(dns_answer(&asked[..length], STAND), None, "{length} bytes");
    }
}

#[test]
fn a_query_cut_anywhere_in_its_question_gets_no_answer() {
    // In the name, which then runs off the end, or in the type and the class after it.
    let asked = query(15, "connectivitycheck.gstatic.com", TYPE_A);
    for length in HEADER..asked.len() {
        assert_eq!(
            dns_answer(&asked[..length], STAND),
            None,
            "{length} of {} bytes",
            asked.len()
        );
    }
}

#[test]
fn a_label_longer_than_the_rest_of_the_datagram_gets_no_answer() {
    // A label of 63 bytes announced, three there, and no root, type or class after them.
    let asked = query_of(16, &[63, b'a', b'b', b'c'], TYPE_A);
    let cut = &asked[..HEADER + 4];
    assert_eq!(dns_answer(cut, STAND), None);
    // The same with the type and class's four bytes after the three: still short of the label.
    assert_eq!(dns_answer(&asked, STAND), None);
}

#[test]
fn a_compression_pointer_or_a_reserved_label_type_gets_no_answer() {
    // A pointer as the whole name, to byte 12; a pointer after a label; then the two reserved
    // types, 01 and 10 in the top bits.
    let names: [&[u8]; 4] = [
        &[0xC0, 0x0C],
        &[3, b'w', b'w', b'w', 0xC0, 0x0C],
        &[0x40, 0],
        &[3, b'w', b'w', b'w', 0x80, 0],
    ];
    for name_bytes in names {
        assert_eq!(
            dns_answer(&query_of(17, name_bytes, TYPE_A), STAND),
            None,
            "{name_bytes:02x?}"
        );
    }
    // A reserved type refused for its bits, not for running off the end: each byte read as a
    // label's length, 64 and 128 and 192 past the longest label, 63, with as many bytes after
    // it as that length would take, then the root's zero.
    for kind in [0x40u8, 0x80, 0xC0] {
        let mut name_bytes = vec![kind];
        name_bytes.extend(std::iter::repeat_n(b'a', kind as usize));
        name_bytes.push(0);
        assert_eq!(
            dns_answer(&query_of(17, &name_bytes, TYPE_A), STAND),
            None,
            "a length byte of {kind:#04x}"
        );
    }
}

#[test]
fn a_message_of_no_question_gets_no_answer() {
    let mut asked = query(18, "example.com", TYPE_A);
    asked[5] = 0;
    assert_eq!(dns_answer(&asked, STAND), None);
}

#[test]
fn anything_but_a_standard_query_gets_no_answer() {
    // The opcode, four bits under QR: 1 an inverse query, 2 a status, 4 a notify, 5 an update,
    // and the rest unassigned.
    for opcode in 1u8..16 {
        let mut asked = query(19, "example.com", TYPE_A);
        asked[2] |= opcode << 3;
        assert_eq!(dns_answer(&asked, STAND), None, "opcode {opcode}");
    }
}

// --- the redirect --------------------------------------------------------------------------------

#[test]
fn the_stands_own_host_is_not_redirected() {
    for host in ["192.168.71.1", "192.168.71.1:80", " 192.168.71.1 "] {
        assert!(!redirected(host, STAND), "{host:?}");
    }
}

#[test]
fn no_host_is_not_redirected() {
    for host in ["", "   "] {
        assert!(!redirected(host, STAND), "{host:?}");
    }
}

#[test]
fn a_phones_check_is_redirected() {
    for host in [
        "connectivitycheck.gstatic.com",
        "clients3.google.com",
        "captive.apple.com",
        "www.msftconnecttest.com",
        "detectportal.firefox.com",
    ] {
        assert!(redirected(host, STAND), "{host}");
    }
}

#[test]
fn another_address_or_another_port_is_redirected() {
    for host in [
        "192.168.71.2",
        "192.168.71.10",
        "192.168.71.1:8080",
        "10.20.30.40",
        "[fe80::1]",
    ] {
        assert!(redirected(host, STAND), "{host}");
    }
}

#[test]
fn the_address_in_use_decides_and_is_where_the_redirect_goes() {
    let elsewhere = Ipv4Addr::new(10, 20, 30, 40);
    assert!(!redirected("10.20.30.40", elsewhere));
    assert!(!redirected("10.20.30.40:80", elsewhere));
    assert!(redirected("192.168.71.1", elsewhere));
    assert_eq!(location(STAND), "http://192.168.71.1/");
    assert_eq!(location(elsewhere), "http://10.20.30.40/");
}
