//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The codes' modules, and the text the join code carries.**
//!
//! **Made at each start, drawn many times.** protocol.md, "The screen": the codes are made from
//! the network's settings in use, read from NVS into RAM and never stored, so a change shows in
//! them from the next start. [`QrGrid::encode`] makes one once, at start; the codes screen then
//! draws it into every band (pages/codes.rs) and asks it nothing but [`QrGrid::module`].
//!
//! **At error correction M**, as protocol.md says, and never raised: the encoder could put a
//! higher level into the same version when there is room, but the version sizes the screen
//! computes from are M's -- 4 and 2 with the defaults, at most 10 for the join code.
//!
//! **The join code's text** ([`join_text`]) is the form phones read, from ZXing's "Barcode
//! Contents": `WIFI:T:WPA;S:<name>;P:<passphrase>;;`, with `\ ; , : "` escaped by a backslash,
//! and a name or passphrase that could be read as hexadecimal in double quotes, so that a reader
//! takes it as text and not as bytes.

use std::fmt;

use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};

/// **A QR code's modules**: its side, in modules, and whether each is dark, row by row from the
/// top-left. It owns them: the encoder works in buffers it is lent, and the modules are copied out
/// of those once, so the grid can be kept and drawn after the buffers are gone.
#[derive(Clone, PartialEq, Eq)]
pub struct QrGrid {
    /// Modules across, and down: version x 4 + 17.
    size: u32,
    /// The version, 1 to 40.
    version: u8,
    /// `size * size` modules, `true` for dark, the top row first. A `Vec<bool>` -- one byte a
    /// module, 3,249 bytes for version 10 -- rather than bits packed eight to a byte: simple to
    /// read, and small beside the firmware's other buffers.
    modules: Vec<bool>,
}

impl QrGrid {
    /// **`text` as a QR code at error correction M, of version `max_version` at most**, the
    /// smallest version that holds it; `None` if none up to `max_version` does, or for
    /// `max_version` 0. A `max_version` past 40, the standard's largest, is taken as 40.
    ///
    /// The encoder chooses the mode -- numeric, alphanumeric or bytes -- and the mask itself.
    pub fn encode(text: &str, max_version: u8) -> Option<QrGrid> {
        // A guard clause: there is no version 0, and `Version::new` would panic on one.
        if max_version == 0 {
            return None;
        }
        let highest = Version::new(max_version.min(Version::MAX.value()));
        // The encoder works in two buffers it is lent, each `buffer_len()` bytes for the highest
        // version allowed: on the heap here, as `Vec`s, since version 40's are near 4 KB each and
        // a task's stack on the board is small.
        let mut temporary = vec![0u8; highest.buffer_len()];
        let mut output = vec![0u8; highest.buffer_len()];
        let encoded = QrCode::encode_text(
            text,
            &mut temporary,
            &mut output,
            QrCodeEcc::Medium,
            Version::MIN,
            highest,
            // The mask: `None` lets the encoder try all eight and keep the most readable.
            None,
            // `boostecl`: false, so the level stays M (the module's notes).
            false,
        );
        // `encode_text` answers a `Result`: `Err` when the text is too long for every version up
        // to the highest. The code borrows `output`, so its modules are copied out here, before
        // the buffers go at the end of this function.
        let code = match encoded {
            Ok(code) => code,
            Err(_) => return None,
        };
        let size = code.size() as u32;
        let mut modules = Vec::with_capacity((size * size) as usize);
        for y in 0..size {
            for x in 0..size {
                modules.push(code.get_module(x as i32, y as i32));
            }
        }
        Some(QrGrid {
            size,
            version: code.version().value(),
            modules,
        })
    }

    /// Modules across, and down.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// The version the text needed, 1 to 40.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// **Whether the module at (`x`, `y`) is dark**, (0, 0) the top-left. Outside the grid every
    /// module is light, as the quiet zone round it is.
    pub fn module(&self, x: u32, y: u32) -> bool {
        // A guard clause: outside the grid, light.
        if x >= self.size || y >= self.size {
            return false;
        }
        self.modules[(y * self.size + x) as usize]
    }
}

/// `Debug` by hand: the version and the size, not 3,249 `true`s and `false`s.
impl fmt::Debug for QrGrid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "QrGrid {{ version: {}, size: {} }}",
            self.version, self.size
        )
    }
}

/// **The join code's text**: `WIFI:T:WPA;S:<name>;P:<passphrase>;;`, each field escaped, and in
/// double quotes when it could be read as hexadecimal (`field`, below).
pub fn join_text(name: &str, passphrase: &str) -> String {
    format!("WIFI:T:WPA;S:{};P:{};;", field(name), field(passphrase))
}

/// **One field of the join code**: in double quotes if it could be read as hexadecimal --
/// "CAFE1234" is text, not four bytes -- else with each of `\ ; , : "` after a backslash. A field
/// that could be read as hexadecimal holds only the digits and the letters a to f, none of which
/// is escaped, so the two never meet.
fn field(text: &str) -> String {
    // A guard clause: the hexadecimal-looking field, quoted as it is.
    if could_be_hexadecimal(text) {
        return format!("\"{text}\"");
    }
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' | ';' | ',' | ':' | '"' => {
                out.push('\\');
                out.push(character);
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether `text` could be read as hexadecimal: not empty, and every character one of 0-9, a-f or
/// A-F.
fn could_be_hexadecimal(text: &str) -> bool {
    // A guard clause: nothing is not a number.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// **The defaults' versions are protocol.md's**: the join code with the default name and
    /// passphrase is version 3, the page's address version 2.
    #[test]
    fn the_defaults_are_versions_3_and_2() {
        let join = QrGrid::encode(&join_text("propeller_A1B2", "++A1B2++"), 10).expect("fits");
        assert_eq!(join.version(), 3);
        assert_eq!(join.size(), 29);
        let page = QrGrid::encode("http://192.168.71.1/", 10).expect("fits");
        assert_eq!(page.version(), 2);
        assert_eq!(page.size(), 25);
    }

    /// **The escaping**: each of `\ ; , : "` after a backslash, everything else as it is.
    #[test]
    fn special_characters_are_escaped() {
        assert_eq!(
            join_text("my;net", "pass:word,\"quoted\"\\"),
            "WIFI:T:WPA;S:my\\;net;P:pass\\:word\\,\\\"quoted\\\"\\\\;;"
        );
        // The default passphrase's `+` is not one of the five: it stays as it is.
        assert_eq!(
            join_text("propeller_A1B2", "++A1B2++"),
            "WIFI:T:WPA;S:propeller_A1B2;P:++A1B2++;;"
        );
    }

    /// **A field that could be read as hexadecimal is quoted**, the name and the passphrase alike;
    /// one with any other character is not.
    #[test]
    fn hexadecimal_looking_fields_are_quoted() {
        assert_eq!(
            join_text("CAFE", "0123456789abcdef"),
            "WIFI:T:WPA;S:\"CAFE\";P:\"0123456789abcdef\";;"
        );
        assert_eq!(join_text("CAFEX", "g"), "WIFI:T:WPA;S:CAFEX;P:g;;");
        assert_eq!(join_text("", ""), "WIFI:T:WPA;S:;P:;;");
    }

    /// **The longest settings still fit version 10**: a name of 32 characters and a passphrase of
    /// 63, every one of them escaped, is 208 bytes, and version 10 at M holds 213.
    #[test]
    fn the_longest_settings_fit_version_10() {
        let name = ";".repeat(32);
        let passphrase = "\\".repeat(63);
        let text = join_text(&name, &passphrase);
        assert_eq!(text.len(), 13 + 64 + 3 + 126 + 2);
        let grid = QrGrid::encode(&text, 10).expect("fits version 10");
        assert_eq!(grid.version(), 10);
        assert_eq!(grid.size(), 57);
        // Six bytes more than version 10 holds is too long for it.
        let longer = format!("{text}123456");
        assert!(QrGrid::encode(&longer, 10).is_none());
        assert!(QrGrid::encode(&longer, 11).is_some());
    }

    /// **Outside the grid is light**, and version 0 is no version.
    #[test]
    fn outside_the_grid_is_light() {
        let grid = QrGrid::encode("http://192.168.71.1/", 40).expect("fits");
        // The finder pattern's corner is dark.
        assert!(grid.module(0, 0));
        assert!(!grid.module(25, 0));
        assert!(!grid.module(0, 1000));
        assert!(QrGrid::encode("x", 0).is_none());
        // Past 40 is 40.
        assert!(QrGrid::encode("x", 200).is_some());
    }
}
