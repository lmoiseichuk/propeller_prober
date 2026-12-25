//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's pinmap.rs held to doc/pinmap.md**, the wiring's only document. The table "The
//! P4's pins" there holds every pin the stand's own wires reach, and pinmap.rs every GPIO the
//! firmware uses: a GPIO in one and not the other fails here, by name. The board's own pins, the
//! card's, the C6's and BOOT, are named in the paragraph under that table and never in it, and
//! pinmap.rs marks them so. Every `pub const` of pinmap.rs is in its list, `EVERY_PIN`, once and
//! under its own name, so that nothing escapes this test or the build's check that no two pins
//! share a GPIO, whose rule runs here too, on lists made to break it.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use firmware_host::pinmap::{self, Listed, Unwired, Wired, EVERY_PIN};

/// **A file of the repository**, read whole, from this crate's folder two levels down.
fn repository_file(relative: &str) -> String {
    // `env!` reads the variable while compiling: Cargo sets it to this crate's folder.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{} not read: {error}", path.display()),
    }
}

/// **The lines of doc/pinmap.md's section "The P4's pins"**, from its heading to the next one.
fn pins_section(page: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in page.lines() {
        if line.starts_with("## ") {
            if inside {
                break;
            }
            inside = line == "## The P4's pins";
            continue;
        }
        if inside {
            lines.push(line.to_string());
        }
    }
    assert!(
        !lines.is_empty(),
        "doc/pinmap.md has no section \"The P4's pins\""
    );
    lines
}

/// **The number after "GPIO" at the start of `text`**, with the bytes it took: `("GPIO34 |")`
/// gives `Some((34, 6))`.
fn gpio_at(text: &str) -> Option<(u8, usize)> {
    let rest = text.strip_prefix("GPIO")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    match digits.parse::<u8>() {
        Ok(number) => Some((number, "GPIO".len() + digits.len())),
        Err(_) => None,
    }
}

/// **The GPIOs of the section's table**: each row's first cell, `| GPIO34 | ...`; the rows of
/// other pins, VIN and USB_CDC, are not GPIOs and are passed over.
fn table_gpios(section: &[String]) -> BTreeSet<u8> {
    let mut gpios = BTreeSet::new();
    for line in section {
        // A row's first cell: the text between its first two bars.
        let Some(row) = line.strip_prefix('|') else {
            continue;
        };
        let first_cell = match row.split('|').next() {
            Some(cell) => cell.trim(),
            None => continue,
        };
        if let Some((number, taken)) = gpio_at(first_cell) {
            assert_eq!(taken, first_cell.len(), "a row of the table: {line}");
            assert!(
                gpios.insert(number),
                "GPIO{number} has two rows in the table"
            );
        }
    }
    gpios
}

/// **Every GPIO the section's prose names**, outside its table: `GPIO24`, and `GPIO14 to
/// GPIO19` as each GPIO from 14 to 19. The prose's lines are joined with spaces first, as a
/// range may be broken across two of them.
fn prose_gpios(section: &[String]) -> BTreeSet<u8> {
    let mut prose = String::new();
    for line in section {
        if line.starts_with('|') {
            continue;
        }
        prose.push_str(line);
        prose.push(' ');
    }
    let mut gpios = BTreeSet::new();
    let mut at = 0;
    while at < prose.len() {
        let Some((first, taken)) = gpio_at(&prose[at..]) else {
            // On to the next character, whatever its width in bytes.
            match prose[at..].chars().next() {
                Some(character) => at += character.len_utf8(),
                None => break,
            }
            continue;
        };
        at += taken;
        let mut last = first;
        if let Some(after) = prose[at..].strip_prefix(" to ") {
            if let Some((end, taken_end)) = gpio_at(after) {
                last = end;
                at += " to ".len() + taken_end;
            }
        }
        for number in first..=last {
            gpios.insert(number);
        }
    }
    gpios
}

/// **The GPIOs of pinmap.rs's list** that one side wired, each with its constant's name; a
/// `None` has no GPIO, and is passed over.
fn listed_gpios(wired: Wired) -> Vec<(u8, &'static str)> {
    let mut gpios = Vec::new();
    for listed in EVERY_PIN {
        if listed.wired != wired {
            continue;
        }
        if let Some(number) = listed.pin {
            gpios.push((number, listed.name));
        }
    }
    gpios
}

#[test]
fn the_tables_gpios_are_the_stands_pins_in_pinmap_rs() {
    let section = pins_section(&repository_file("doc/pinmap.md"));
    let table = table_gpios(&section);
    let stands = listed_gpios(Wired::ByTheStand);
    let mut wrong = Vec::new();
    for (number, name) in &stands {
        if !table.contains(number) {
            wrong.push(format!(
                "GPIO{number}, pinmap.rs's {name}, has no row in doc/pinmap.md's table"
            ));
        }
    }
    for number in &table {
        if !stands.iter().any(|(listed, _)| listed == number) {
            wrong.push(format!(
                "GPIO{number}, a row of doc/pinmap.md's table, is no pin of the stand's in pinmap.rs"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
    // Something was read: a table missed altogether would agree with a list of nothing.
    assert!(
        !table.is_empty(),
        "no GPIO row read in doc/pinmap.md's table"
    );
}

#[test]
fn the_boards_own_pins_are_named_beside_the_table_and_not_in_it() {
    let section = pins_section(&repository_file("doc/pinmap.md"));
    let table = table_gpios(&section);
    let prose = prose_gpios(&section);
    let boards = listed_gpios(Wired::OnTheBoard);
    let mut wrong = Vec::new();
    for (number, name) in &boards {
        if table.contains(number) {
            wrong.push(format!(
                "GPIO{number}, pinmap.rs's {name}, is the board's own but has a row in the table"
            ));
        }
        if !prose.contains(number) {
            wrong.push(format!(
                "GPIO{number}, pinmap.rs's {name}, is the board's own but is not named under the table"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
    assert!(!boards.is_empty(), "no pin of the board's own listed");
}

#[test]
fn every_constant_of_pinmap_rs_is_listed_once_under_its_own_name() {
    let source = repository_file("firmware/src/pinmap.rs");
    // Each `pub const NAME: Option<u8> = ...;` line, by its name.
    let mut constants = BTreeSet::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix("pub const ") else {
            continue;
        };
        let Some((name, after)) = rest.split_once(':') else {
            continue;
        };
        // A constant's name, in capitals; `pub const fn` is no constant.
        let capitals = name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if capitals && after.trim_start().starts_with("Option<u8>") {
            assert!(constants.insert(name.to_string()), "{name} twice");
        }
    }
    // Each `Listed { name: "NAME", pin: NAME, ... }` line: the name given is the constant's.
    for line in source.lines() {
        let Some(rest) = line.trim_start().strip_prefix("Listed { name: \"") else {
            continue;
        };
        let Some((name, after)) = rest.split_once('"') else {
            panic!("a line of EVERY_PIN: {line}");
        };
        let expected = format!(", pin: {name},");
        assert!(
            after.starts_with(&expected),
            "EVERY_PIN names {name} but lists another constant: {line}"
        );
    }
    let mut listed = BTreeSet::new();
    for entry in EVERY_PIN {
        assert!(
            listed.insert(entry.name.to_string()),
            "{} twice in EVERY_PIN",
            entry.name
        );
    }
    assert_eq!(
        constants, listed,
        "pinmap.rs's constants and its EVERY_PIN differ"
    );
}

#[test]
fn two_pins_on_one_gpio_are_refused_by_name() {
    let pins = [
        Listed {
            name: "FIRST",
            pin: Some(7),
            wired: Wired::ByTheStand,
        },
        Listed {
            name: "ABSENT",
            pin: None,
            wired: Wired::ByTheStand,
        },
        Listed {
            name: "SECOND",
            pin: Some(7),
            wired: Wired::OnTheBoard,
        },
    ];
    // The build's check, a `const fn`, run here at run time: it panics, naming the later pin.
    let refused = std::panic::catch_unwind(|| pinmap::no_two_share_a_gpio(&pins));
    let message = match refused {
        Ok(()) => panic!("two pins on GPIO7 were not refused"),
        Err(payload) => match payload.downcast_ref::<String>() {
            Some(text) => text.clone(),
            None => match payload.downcast_ref::<&str>() {
                Some(text) => text.to_string(),
                None => String::new(),
            },
        },
    };
    assert_eq!(message, "SECOND");
}

#[test]
fn a_pin_past_gpio54_is_refused_and_nones_share_nothing() {
    let past = [Listed {
        name: "PAST",
        pin: Some(pinmap::HIGHEST_GPIO + 1),
        wired: Wired::ByTheStand,
    }];
    assert!(std::panic::catch_unwind(|| pinmap::no_two_share_a_gpio(&past)).is_err());
    let nones = [
        Listed {
            name: "ONE",
            pin: None,
            wired: Wired::ByTheStand,
        },
        Listed {
            name: "TWO",
            pin: None,
            wired: Wired::ByTheStand,
        },
        Listed {
            name: "LAST",
            pin: Some(pinmap::HIGHEST_GPIO),
            wired: Wired::OnTheBoard,
        },
    ];
    pinmap::no_two_share_a_gpio(&nones);
    pinmap::no_two_share_a_gpio(EVERY_PIN);
}

#[test]
fn what_the_drivers_get_for_a_pin_and_for_none() {
    assert_eq!(pinmap::required(Some(52), "ESC_DSHOT"), Ok(52));
    let unwired = pinmap::required(None, "ESC_DSHOT");
    assert_eq!(unwired, Err(Unwired { name: "ESC_DSHOT" }));
    assert_eq!(
        Unwired { name: "ESC_DSHOT" }.to_string(),
        "ESC_DSHOT is None in pinmap.rs"
    );
    assert_eq!(pinmap::gpio_number(Some(52)), 52);
    assert_eq!(pinmap::gpio_number(None), -1);
    assert_eq!(pinmap::gpio_words(pinmap::BOOT_BUTTON), "GPIO35");
    assert_eq!(pinmap::gpio_words(None), "no GPIO (None in pinmap.rs)");
    assert_eq!(pinmap::row_words(pinmap::ESC_TELEMETRY), "row 34");
    assert_eq!(pinmap::row_words(None), "no row (None in pinmap.rs)");
}
