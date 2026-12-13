//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The join code's text, read back the way ZXing reads it** ([`join_text`], qr.rs).
//!
//! protocol.md, "The screen": the join code is `WIFI:T:WPA;S:<name>;P:<passphrase>;;`, from
//! ZXing's "Barcode Contents", with `\ ; , : "` escaped and a name or passphrase that could be read
//! as hexadecimal in double quotes. Comparing the text with a few strings written by hand checks
//! the escaping against itself; this checks it against the reader. [`read_field`] below is ZXing's
//! own field reader, `ResultParser.matchSinglePrefixedField` with `unescapeBackslash`, written
//! again in Rust, and every name and passphrase must come back from the join code as it went in:
//!
//! - **a field** starts after its prefix, `S:` or `P:`, the first place the prefix appears, and
//!   ends at the first `;` after it that an even number of backslashes precede -- `\;` is a
//!   semicolon of the field, `\\;` a backslash and then the end;
//! - **unescaping** drops each backslash and keeps the character after it as it is;
//! - **a field in double quotes** is text: a reader takes one that is all hexadecimal digits
//!   without quotes as bytes -- "CAFE" as the two bytes 0xCA 0xFE -- and so the join code quotes
//!   every field that could be read so, and a reader takes the quotes off.
//!
//! Every printable ASCII character is tried in every position, then two thousand names and
//! passphrases drawn from the characters that matter most -- the five escaped, the prefixes'
//! letters, hexadecimal digits -- by a small generator with a fixed start, so a failure repeats.

// **Each `None` spelled out in a `match`** rather than passed up by `?`, as in the crate itself
// (lib.rs): explicit over terse. Clippy suggests the `?`; the lint is allowed for this file.
#![allow(clippy::question_mark)]

use screen::join_text;

/// **ZXing's `countPrecedingBackslashes`**: how many backslashes stand right before `position`.
fn preceding_backslashes(characters: &[char], position: usize) -> usize {
    let mut count = 0;
    let mut index = position;
    while index > 0 && characters[index - 1] == '\\' {
        count += 1;
        index -= 1;
    }
    count
}

/// **ZXing's `unescapeBackslash`**: each backslash dropped, the character after it kept as it is.
fn unescape(escaped: &[char]) -> String {
    let mut out = String::new();
    let mut escaping = false;
    for character in escaped {
        // A guard clause: an unescaped backslash escapes the next character, and is not kept.
        if !escaping && *character == '\\' {
            escaping = true;
            continue;
        }
        out.push(*character);
        escaping = false;
    }
    out
}

/// Where `needle` first appears in `haystack` from `from` on, as Java's `String.indexOf`.
fn find(haystack: &[char], needle: &[char], from: usize) -> Option<usize> {
    // A guard clause: a needle longer than the haystack cannot be found.
    if needle.len() > haystack.len() {
        return None;
    }
    // Every start that leaves room for the whole needle; an empty range if `from` is past them.
    for start in from..=haystack.len() - needle.len() {
        if haystack[start..start + needle.len()] == *needle {
            return Some(start);
        }
    }
    None
}

/// **ZXing's `matchSinglePrefixedField(prefix, text, ';', false)`**: the first non-empty field
/// that starts after `prefix` and ends at a `;` with an even number of backslashes before it,
/// unescaped. `None` if there is no such field -- and, as in ZXing, a field that no such `;` ends
/// is no field: a join code without its closing semicolons gives a reader nothing.
fn read_field(prefix: &str, text: &str) -> Option<String> {
    let characters: Vec<char> = text.chars().collect();
    let prefix: Vec<char> = prefix.chars().collect();
    let mut index = 0;
    while index < characters.len() {
        let found = match find(&characters, &prefix, index) {
            Some(found) => found,
            None => return None,
        };
        let start = found + prefix.len();
        // The field's end: the first `;` from `start` that is not escaped.
        let mut end = start;
        loop {
            match find(&characters, &[';'], end) {
                // An odd number of backslashes: the last of them escapes this semicolon.
                Some(semicolon)
                    if !preceding_backslashes(&characters, semicolon).is_multiple_of(2) =>
                {
                    end = semicolon + 1;
                }
                Some(semicolon) => {
                    end = semicolon;
                    break;
                }
                // No semicolon ends it: ZXing stops looking, and keeps nothing of it.
                None => return None,
            }
        }
        let field = unescape(&characters[start..end]);
        // ZXing skips an empty field and looks for the prefix again after it.
        if !field.is_empty() {
            return Some(field);
        }
        index = end + 1;
    }
    None
}

/// Whether `text` could be read as hexadecimal: ZXing's `[0-9A-Fa-f]+`.
fn hexadecimal(text: &str) -> bool {
    // A guard clause: `+` asks for one digit at least.
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// **What a phone joins**: the type, the name and the passphrase read out of `text` as ZXing reads
/// them, a quoted field's quotes taken off. Fails the test, naming the setting, if anything does
/// not come back as it went in.
fn assert_reads_back(name: &str, passphrase: &str) {
    let text = join_text(name, passphrase);
    let Some(rest) = text.strip_prefix("WIFI:") else {
        panic!("{text:?} does not start with WIFI:");
    };
    assert!(text.ends_with(";;"), "{text:?} does not end with ;;");
    assert_eq!(read_field("T:", rest).as_deref(), Some("WPA"), "{text:?}");
    for (prefix, wanted) in [("S:", name), ("P:", passphrase)] {
        let read = read_field(prefix, rest);
        let expected = match hexadecimal(wanted) {
            // Quoted, so that it is read as text.
            true => format!("\"{wanted}\""),
            false => wanted.to_owned(),
        };
        assert_eq!(
            read.as_deref(),
            Some(expected.as_str()),
            "{prefix} of {name:?} / {passphrase:?} in {text:?}"
        );
        // And never a field a reader would take as bytes.
        if let Some(read) = read {
            assert!(!hexadecimal(&read), "{read:?} would be read as bytes");
        }
    }
}

/// **The reader above is ZXing's**: its fields, an escaped semicolon, an escaped backslash before
/// the end, an empty field skipped -- the cases ZXing's own tests and wiki spell out.
#[test]
fn the_reader_reads_as_zxing_does() {
    let text = "T:WPA;S:foo\\;bar\\\\baz;P:\\\"quoted\\\";;";
    assert_eq!(read_field("T:", text).as_deref(), Some("WPA"));
    assert_eq!(read_field("S:", text).as_deref(), Some("foo;bar\\baz"));
    assert_eq!(read_field("P:", text).as_deref(), Some("\"quoted\""));
    // A backslash escaped just before the end: two backslashes, so the semicolon ends the field.
    assert_eq!(
        read_field("S:", "S:end\\\\;P:x;;").as_deref(),
        Some("end\\")
    );
    // An empty field is passed over; none at all is `None`, and so is one no semicolon ends.
    assert_eq!(read_field("S:", "S:;S:second;;").as_deref(), Some("second"));
    assert_eq!(read_field("H:", text), None);
    assert_eq!(read_field("P:", "S:x;P:unended"), None);
    // Its only semicolon escaped, so nothing ends it.
    assert_eq!(read_field("P:", "S:x;P:unended\\;"), None);
}

/// **The five escaped, and only the five.** ZXing's reader is lenient: a `,` or a `"` left bare
/// reads back the same, so the round trips below cannot see one forgotten -- but protocol.md
/// escapes all five, as MECARD does, and a stricter reader may need them. So each printable
/// character is set between two letters that are not hexadecimal digits, and the field is
/// compared with what the rule makes: a backslash before each of `\ ; , : "`, nothing before any
/// other.
#[test]
fn the_five_and_only_the_five_are_escaped() {
    for code in 0x20u8..=0x7E {
        let character = code as char;
        let escaped = match character {
            '\\' | ';' | ',' | ':' | '"' => format!("\\{character}"),
            other => other.to_string(),
        };
        assert_eq!(
            join_text(
                &format!("x{character}y"),
                &format!("passphrase{character}z")
            ),
            format!("WIFI:T:WPA;S:x{escaped}y;P:passphrase{escaped}z;;"),
            "{character:?}"
        );
    }
}

/// **Every printable ASCII character, alone, first, inside and last**, in the name and in the
/// passphrase.
#[test]
fn every_printable_character_reads_back() {
    for code in 0x20u8..=0x7E {
        let character = code as char;
        for (name, passphrase) in [
            (format!("{character}"), format!("{character}")),
            (
                format!("{character}net"),
                format!("{character}passphrase12"),
            ),
            (
                format!("my{character}net"),
                format!("pass{character}phrase12"),
            ),
            (
                format!("net{character}"),
                format!("passphrase12{character}"),
            ),
            (
                format!("{character}{character}"),
                format!("{character}{character}{character}"),
            ),
        ] {
            assert_reads_back(&name, &passphrase);
        }
    }
}

/// **The settings that try the format hardest**: the defaults; the escaped five together and
/// doubled; a field that is a prefix, or ends in a backslash; hexadecimal of every length up to
/// a raw key's 64; quotes round a field; letters outside ASCII; the longest settings.
#[test]
fn awkward_settings_read_back() {
    let cases = [
        ("propeller_A1B2", "propeller_prober"),
        ("\\;,:\"", "\";:,\\"),
        ("\\\\;;,,::\"\"", "x\\\\\\;"),
        ("S:", "P:"),
        ("T:WPA;S:x;P:y;;", "WIFI:T:WPA;S:a;P:b;;"),
        ("H:true", "E:PEAP;I:me"),
        ("ends with \\", "\\"),
        ("\"quoted\"", "\"CAFE\""),
        ("CAFE", "DEADBEEF"),
        ("0", "0123456789abcdefABCDEF"),
        ("café au lait", "pässwörd-ünicode"),
        ("猫", "Ω≈ç√∫"),
        (" spaced ", "  "),
    ];
    for (name, passphrase) in cases {
        assert_reads_back(name, passphrase);
    }
    let raw_key = "0123456789abcdef".repeat(4);
    assert_reads_back(&raw_key[..32], &raw_key);
    for length in 1..=64 {
        assert_reads_back(&raw_key[..length.min(32)], &raw_key[..length]);
    }
    // The longest settings: 32 and 63 characters, every one escaped.
    assert_reads_back(&";".repeat(32), &"\\".repeat(63));
    assert_reads_back(&"\"".repeat(32), &":".repeat(63));
}

/// **Two thousand names and passphrases from the characters that matter most**, each of them read
/// back. The generator is xorshift, from a fixed start: no crate, and the same strings every run.
#[test]
fn generated_settings_read_back() {
    let alphabet: Vec<char> = "\\;,:\"SPTHWIF:;\\abcdefABCDEF0123456789 xyz_-."
        .chars()
        .collect();
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..2000 {
        let mut make = |most: u64| {
            let length = 1 + next() % most;
            let mut text = String::new();
            for _ in 0..length {
                text.push(alphabet[(next() % alphabet.len() as u64) as usize]);
            }
            text
        };
        let name = make(32);
        let passphrase = make(63);
        assert_reads_back(&name, &passphrase);
    }
}
