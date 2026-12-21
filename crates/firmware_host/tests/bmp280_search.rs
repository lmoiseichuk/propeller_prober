//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/bmp280_search.rs on the desktop**: which of its two addresses the
//! BMP280 answers at, 0x76 or 0x77 as its module's strap sets, from what each answers to its chip
//! id register; and, when neither is a BMP280, which other chip or which silence is said. The bus
//! is a table of answers here, and the addresses asked are recorded.

use std::collections::HashMap;

use firmware_host::bmp280_search::{search, Search, ADDRESSES, CHIP};

/// What an address answers to the chip id register: a chip id, or the bus's error, here a text.
type Answer = Result<u8, &'static str>;

/// Run the search on a bus whose addresses answer as `answers` says, any other address with
/// silence; answers the outcome and the addresses asked, in order.
fn search_on(answers: &[(u8, Answer)]) -> (Search<&'static str>, Vec<u8>) {
    let table: HashMap<u8, Answer> = answers.iter().copied().collect();
    let mut asked = Vec::new();
    let outcome = search(|address| {
        asked.push(address);
        match table.get(&address) {
            Some(&answer) => answer,
            None => Err("no acknowledge"),
        }
    });
    (outcome, asked)
}

/// A BME280's chip id, the BMP280's look-alike with a humidity sensor.
const BME280: u8 = 0x60;

#[test]
fn the_addresses_and_the_id_are_the_datasheets() {
    assert_eq!(ADDRESSES, [0x76, 0x77]);
    assert_eq!(CHIP, 0x58);
}

#[test]
fn a_bmp280_at_0x76_is_taken_and_0x77_never_asked() {
    let (outcome, asked) = search_on(&[(0x76, Ok(CHIP)), (0x77, Ok(CHIP))]);
    assert_eq!(outcome, Search::Found(0x76));
    assert_eq!(asked, [0x76]);
}

#[test]
fn a_silent_0x76_then_a_bmp280_at_0x77() {
    let (outcome, asked) = search_on(&[(0x77, Ok(CHIP))]);
    assert_eq!(outcome, Search::Found(0x77));
    assert_eq!(asked, [0x76, 0x77]);
}

#[test]
fn another_chip_at_0x76_does_not_stop_the_search() {
    let (outcome, asked) = search_on(&[(0x76, Ok(BME280)), (0x77, Ok(CHIP))]);
    assert_eq!(outcome, Search::Found(0x77));
    assert_eq!(asked, [0x76, 0x77]);
}

#[test]
fn both_silent_is_the_second_ones_error() {
    let (outcome, asked) = search_on(&[(0x76, Err("first")), (0x77, Err("second"))]);
    assert_eq!(outcome, Search::Silent("second"));
    assert_eq!(asked, [0x76, 0x77]);
}

#[test]
fn another_chip_then_silence_names_the_chip_at_0x76() {
    let (outcome, _) = search_on(&[(0x76, Ok(BME280))]);
    assert_eq!(
        outcome,
        Search::WrongPart {
            address: 0x76,
            chip: BME280
        }
    );
}

#[test]
fn silence_then_another_chip_names_the_chip_at_0x77() {
    let (outcome, _) = search_on(&[(0x77, Ok(BME280))]);
    assert_eq!(
        outcome,
        Search::WrongPart {
            address: 0x77,
            chip: BME280
        }
    );
}

#[test]
fn two_other_chips_name_the_first() {
    let (outcome, _) = search_on(&[(0x76, Ok(BME280)), (0x77, Ok(0x55))]);
    assert_eq!(
        outcome,
        Search::WrongPart {
            address: 0x76,
            chip: BME280
        }
    );
}
