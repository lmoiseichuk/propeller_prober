//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Where the BMP280 answers**: the part of its driver (bmp280.rs) that
//! decides, from what each of its two addresses answers to its chip id
//! register, which one it is at, or why none. Its module's strap on the SDO
//! pin sets the address: to ground 0x76, to its supply 0x77 (the BMP280
//! datasheet, 5.2).
//!
//! Plain logic with no ESP-IDF, so crates/firmware_host compiles this file
//! on the desktop and tests it there: the bus's read comes in as a closure.

/// Where a BMP280 may answer, in the order the board looks.
pub const ADDRESSES: [u8; 2] = [0x76, 0x77];

/// What a BMP280 answers from its chip id register, 0xD0.
pub const CHIP: u8 = 0x58;

/// What the search found. `E` is the bus's error, kept for the warning.
#[derive(Debug, PartialEq)]
pub enum Search<E> {
    /// A BMP280 at this address.
    Found(u8),
    /// No BMP280, but this address answered another chip id: the address
    /// and the id. It outranks silence, as it names what answers there.
    WrongPart { address: u8, chip: u8 },
    /// Neither address answered: the second one's error.
    Silent(E),
}

/// **Look for a BMP280 at 0x76, then at 0x77**: `chip_at` reads an address's
/// chip id register. The first address that answers a BMP280's id is taken,
/// and the second is never asked; otherwise another chip at either address
/// is named, the first one's if both hold one.
///
/// The two addresses are written out rather than looped over, so that every
/// outcome of the two reads has its own arm and none is left unreachable.
pub fn search<E>(mut chip_at: impl FnMut(u8) -> Result<u8, E>) -> Search<E> {
    // `let [a, b] = array` takes a two-element array apart into its elements.
    let [first, second] = ADDRESSES;
    let at_first = match chip_at(first) {
        Ok(CHIP) => return Search::Found(first),
        other => other,
    };
    match (at_first, chip_at(second)) {
        (_, Ok(CHIP)) => Search::Found(second),
        (Ok(chip), _) => Search::WrongPart { address: first, chip },
        (Err(_), Ok(chip)) => Search::WrongPart { address: second, chip },
        (Err(_), Err(error)) => Search::Silent(error),
    }
}
