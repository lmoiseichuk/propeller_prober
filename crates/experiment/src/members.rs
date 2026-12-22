//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **config.json's own members, as the device page edits them** (protocol.md, "config.json"; the
//! `config` command): every member of the device's config.json that bring-up fills beside the
//! kept parameters -- the charger's currents, the microphones' buses, the calibration, the motor,
//! the ESC, the stand, and `kv_source` -- as one table, [`MEMBERS`]: each member's dotted name,
//! what it takes, and its help, the words behind the device page's "?". [`check`] turns a text
//! typed on the page, or after `config set name=<name> text=`, into the [`Value`] the file keeps,
//! or answers why not, in the operator's words.
//!
//! **A dotted name is the member's path in the file**: `calibration.microphone_offsets_db.top` is
//! the member `top` of the object `microphone_offsets_db` of the object `calibration`. The
//! firmware's config.rs walks that path, makes any object missing on the way, writes the value
//! there and keeps every other member where it was.
//!
//! **What a member takes** is one of a few forms ([`Takes`]): a whole number or a number in a
//! range, or any number; a date as `YYYY-MM-DD`; `yes` or `no`; a text of printable ASCII; one
//! word; the vibration sensor's axes; a list of numbers. **`-` alone clears any member**: the file
//! then holds `null`, which every reader takes as not set. A number is kept as it was typed --
//! never turned into a float and printed again -- only put into JSON's own form: no leading `+`,
//! no leading zero but the one before a point, no point without a digit after it.
//!
//! **Six members the board reads itself**: `microphone_buses`, which puts each position's
//! microphone on its I2S bus ([`microphone_buses`] holds the three to the rule that they differ,
//! and [`FIXED_BUSES`] stand in for them where they cannot be taken);
//! `calibration.microphone_offsets_db`, taken off each microphone's levels; the three room
//! sensors' temperature offsets, each added to its part's own temperature to make that part's
//! reading the room's ([`crate::air`]): `calibration.room_temperature_offset_c`, the SHT45's, whose
//! reading is the room's while it answers, `calibration.bmp280_temperature_offset_c`, the
//! BMP280's, the room's temperature while the SHT45 does not answer, and
//! `calibration.aht20_temperature_offset_c`, the AHT20's, never the room's; and
//! `stand.vibration_axes`, the axes the vibration files are written in, read by axes.rs's rule
//! ([`crate::axes`]). The others are kept for the analyzer and the setup's check, or for the
//! record. **An interrupted experiment resumes only with the six it ran with** ([`InUse`],
//! [`resume_refusal`]): Retry by id compares them.
//!
//! **A value as the lines carry it** ([`line_value`]): one word, as a field in the middle of a
//! line must be, so a text's spaces go as `%20`; the device page puts them back.

use crate::axes::{Axes, Refused};
use crate::types::Position;

/// The text that clears a member, and the value a line shows for none.
pub const CLEAR: &str = "-";

/// **What a member takes**: the form `config set` accepts, and the range or the length it holds
/// the value to. Each form's data is its own: a whole number's bounds are whole, a text's limit is
/// a count of characters -- an enum whose variants carry fields, so that no member can be given a
/// limit its form has no use for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Takes {
    /// A whole number from `lowest` to `highest`.
    Whole { lowest: u32, highest: u32 },
    /// A number from `lowest` to `highest`.
    Number { lowest: f64, highest: f64 },
    /// Any finite number, of either sign: a raw count of the load cell.
    AnyNumber,
    /// A calendar date as `YYYY-MM-DD`, a day the calendar has.
    Date,
    /// `yes` or `no`, kept as that word, as config.json's other answers are (`dry_run`).
    YesNo,
    /// Printable ASCII but `"` and `\`, 1 to `longest` characters, spaces inside allowed.
    Text { longest: usize },
    /// One word of letters, digits and `- _ . : +`, 1 to `longest` characters: a value that goes
    /// into lines as it is, as `get kv_source` prints it.
    Word { longest: usize },
    /// The vibration sensor's axes in the stand's: `x`, `y` and `z` each once, each with an
    /// optional `-`, separated by commas, a right-handed set.
    Axes,
    /// 1 to `most` numbers from `lowest` to `highest`, separated by commas.
    List {
        most: usize,
        lowest: f64,
        highest: f64,
    },
}

impl Takes {
    /// **The member's kind**, as the `item member` line names it, which the device page picks its
    /// input by: `whole`, `number`, `date`, `yes_no`, `text`, `word`, `axes` or `list`. Any number
    /// is a `number` with no range.
    pub fn kind(self) -> &'static str {
        match self {
            Takes::Whole { .. } => "whole",
            Takes::Number { .. } | Takes::AnyNumber => "number",
            Takes::Date => "date",
            Takes::YesNo => "yes_no",
            Takes::Text { .. } => "text",
            Takes::Word { .. } => "word",
            Takes::Axes => "axes",
            Takes::List { .. } => "list",
        }
    }

    /// **The member's range, as one word**, as `parameters` shows a parameter's: `500-10000` for a
    /// whole number or a number, and for a list's numbers; `YYYY-MM-DD` for a date; `yes|no`; a
    /// text's or a word's most characters, `80`; `-` where there is none, any number and the axes.
    /// `{}` prints a float as the shortest text that reads back as it: `0.01`, `10`, `-2000`.
    pub fn range(self) -> String {
        match self {
            Takes::Whole { lowest, highest } => format!("{lowest}-{highest}"),
            Takes::Number { lowest, highest } => format!("{lowest}-{highest}"),
            Takes::AnyNumber => CLEAR.to_string(),
            Takes::Date => "YYYY-MM-DD".to_string(),
            Takes::YesNo => "yes|no".to_string(),
            Takes::Text { longest } => longest.to_string(),
            Takes::Word { longest } => longest.to_string(),
            Takes::Axes => CLEAR.to_string(),
            Takes::List {
                lowest, highest, ..
            } => format!("{lowest}-{highest}"),
        }
    }
}

/// **One member of config.json the device page edits.** `help` is what the page's "?" opens:
/// printable ASCII without `=`, as it goes last in a line, as its `text` (protocol.md, "Lines").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub name: &'static str,
    pub takes: Takes,
    pub help: &'static str,
}

/// A whole number from `lowest` to `highest`. A `const fn` may be called where a constant is
/// built, so the table below stays one `const` and costs nothing at run time.
const fn whole(lowest: u32, highest: u32) -> Takes {
    Takes::Whole { lowest, highest }
}

/// A number from `lowest` to `highest`.
const fn number(lowest: f64, highest: f64) -> Takes {
    Takes::Number { lowest, highest }
}

/// The charger's current at each setting, from its label: protocol.md's 3,000 mA by default.
const CHARGER: Takes = whole(500, 10_000);

/// The I2S buses: the P4 has three, 0 to 2.
const BUS: Takes = whole(0, 2);

/// A microphone's offset from the swap test, in dB: the INMP441s agree within ±3 dB, so ±20 dB
/// is a typing mistake, never a microphone.
const OFFSET_DB: Takes = number(-20.0, 20.0);

/// **The room's temperature less a room sensor's own**, in °C, the SHT45's, the BMP280's or the
/// AHT20's: each stands among the electronics, whose air runs a few degrees warm, and 10 °C either
/// way is a sensor in the sun or a typing mistake, never the box. One range for the three, so that
/// one reference thermometer's reading sets each the same way.
const TEMPERATURE_OFFSET_C: Takes = number(-10.0, 10.0);

/// The wake probe's mouth, in mm: within the 300 mm cage.
const PLACE_MM: Takes = number(0.0, 300.0);

/// A date.
const DATE: Takes = Takes::Date;

/// **Every member, in the board's order**: the charger, the buses, the calibration, the motor,
/// the ESC, the stand, and last `parameters.kv_source`, which the first baseline sets. The
/// `config` command lists them in this order; the count in the type is the compiler's check that
/// a row added is a row counted.
pub const MEMBERS: [Member; 33] = [
    Member {
        name: "charger_current_ma.5",
        takes: CHARGER,
        help: "The charger's current at the 5 V setting, in mA, from its label: arming sets the current limit and the soft power limit from it.",
    },
    Member {
        name: "charger_current_ma.9",
        takes: CHARGER,
        help: "The charger's current at the 9 V setting, in mA, from its label.",
    },
    Member {
        name: "charger_current_ma.12",
        takes: CHARGER,
        help: "The charger's current at the 12 V setting, in mA, from its label.",
    },
    Member {
        name: "charger_current_ma.15",
        takes: CHARGER,
        help: "The charger's current at the 15 V setting, in mA, from its label.",
    },
    Member {
        name: "charger_current_ma.20",
        takes: CHARGER,
        help: "The charger's current at the 20 V setting, in mA, from its label.",
    },
    Member {
        name: "microphone_buses.top",
        takes: BUS,
        help: "The I2S bus the top microphone's socket is on, 1 as wired; the three buses all different.",
    },
    Member {
        name: "microphone_buses.plane",
        takes: BUS,
        help: "The I2S bus the plane microphone's socket is on, 0 as wired.",
    },
    Member {
        name: "microphone_buses.bottom",
        takes: BUS,
        help: "The I2S bus the bottom microphone's socket is on, 2 as wired.",
    },
    Member {
        name: "calibration.date",
        takes: DATE,
        help: "The day of the load cell's last calibration.",
    },
    Member {
        name: "calibration.known_mass_g",
        takes: number(1.0, 200.0),
        help: "The known weight's mass in grams, from the 0.01 g scale.",
    },
    Member {
        name: "calibration.averages_counts.empty",
        takes: Takes::AnyNumber,
        help: "The calibration's average E, in counts: the assembly raised onto its rest.",
    },
    Member {
        name: "calibration.averages_counts.assembly",
        takes: Takes::AnyNumber,
        help: "The calibration's average A, in counts: the assembly back on the cell.",
    },
    Member {
        name: "calibration.averages_counts.pan",
        takes: Takes::AnyNumber,
        help: "The calibration's average P, in counts: the pan in the propeller's place.",
    },
    Member {
        name: "calibration.averages_counts.weight",
        takes: Takes::AnyNumber,
        help: "The calibration's average W, in counts: the known weight on the pan.",
    },
    Member {
        name: "calibration.room_pressure_offset_pa",
        takes: number(-2000.0, 2000.0),
        help: "A weather station's pressure, reduced to the bench, less the BMP280's, in Pa: the analyzer adds it.",
    },
    Member {
        name: "calibration.room_temperature_offset_c",
        takes: TEMPERATURE_OFFSET_C,
        help: "The SHT45's: a reference thermometer's temperature beside the stand less the SHT45's own, in C. The board adds it to the SHT45's, which makes the room's temperature and humidity while it answers, so -3 for a sensor that reads 3 C warm among the electronics.",
    },
    Member {
        name: "calibration.bmp280_temperature_offset_c",
        takes: TEMPERATURE_OFFSET_C,
        help: "The BMP280's: a reference thermometer's temperature beside the stand less the BMP280's own, in C. The board adds it to the BMP280's temperature, which is the room's while the SHT45 does not answer; its pressure's compensation keeps the die's own temperature.",
    },
    Member {
        name: "calibration.aht20_temperature_offset_c",
        takes: TEMPERATURE_OFFSET_C,
        help: "The AHT20's: a reference thermometer's temperature beside the stand less the AHT20's own, in C. The board adds it to the AHT20's temperature and moves its humidity to that, for its columns made the room's in points.csv: never the room's.",
    },
    Member {
        name: "calibration.microphone_offsets_db.top",
        takes: OFFSET_DB,
        help: "The swap test's offset of the top microphone, in dB: the board takes it off its levels.",
    },
    Member {
        name: "calibration.microphone_offsets_db.plane",
        takes: OFFSET_DB,
        help: "The swap test's offset of the plane microphone, in dB.",
    },
    Member {
        name: "calibration.microphone_offsets_db.bottom",
        takes: OFFSET_DB,
        help: "The swap test's offset of the bottom microphone, in dB.",
    },
    Member {
        name: "motor.resistance_ohm",
        takes: number(0.01, 10.0),
        help: "Ohms between two of the ESC's motor pads, MOTOR_PLUG joined, read four-wire: the analyzer's copper loss.",
    },
    Member {
        name: "motor.runs_at_5_v",
        takes: Takes::YesNo,
        help: "Whether the ESC turns the motor at the 5 V setting, as bring-up's test found.",
    },
    Member {
        name: "motor.lowest_steady_rpm",
        takes: number(100.0, 50_000.0),
        help: "The lowest speed the bare motor holds, in RPM: the spin-up from rest aims at it, speed is refused without it, and the setup warns of a start below 1.2 times it.",
    },
    Member {
        name: "motor.pole_pairs_check",
        takes: Takes::Text { longest: 80 },
        help: "How pole_pairs was confirmed, such as the blade tone at three throttles.",
    },
    Member {
        name: "esc.firmware",
        takes: Takes::Text { longest: 80 },
        help: "The ESC's firmware and its version, as its configuration tool reads them.",
    },
    Member {
        name: "esc.settings",
        takes: Takes::Text { longest: 160 },
        help: "The ESC's settings as written at bring-up, kept with each experiment: the setup's check warns when a base's differ.",
    },
    Member {
        name: "stand.wake_radius_mm",
        takes: PLACE_MM,
        help: "The wake probe's mouth from the motor's axis, in mm, as measured.",
    },
    Member {
        name: "stand.wake_height_mm",
        takes: PLACE_MM,
        help: "The wake probe's mouth above the base, in mm, as measured.",
    },
    Member {
        name: "stand.vibration_axes",
        takes: Takes::Axes,
        help: "The vibration sensor's axes in the stand's, as its files are written: x, y and z each once, a - before one turned round, a right-handed set; -x,y,-z as stand.md mounts it.",
    },
    Member {
        name: "stand.modes_hz",
        takes: Takes::List { most: 8, lowest: 1.0, highest: 5000.0 },
        help: "The stand's modes from the tap test, in Hz, up to 8 separated by commas: the setup warns of a point near one.",
    },
    Member {
        name: "stand.modes_date",
        takes: DATE,
        help: "The day of the tap test.",
    },
    Member {
        name: "parameters.kv_source",
        takes: Takes::Word { longest: 64 },
        help: "Where kv comes from: nominal, or the id of the baseline whose points measured it.",
    },
];

/// How many names a refusal of an unknown one lists before it says how many more there are.
const NAMES_LISTED: usize = 4;

/// **A value as config.json keeps it**, which the firmware's writer renders: `Null` clears the
/// member; a number keeps its text, so that it comes back as it was typed; a list holds its
/// numbers' texts the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Number(String),
    Text(String),
    List(Vec<String>),
}

impl Value {
    /// **The value as a line shows it** ([`line_value`]): `-` for none, a number as kept, a text
    /// with its spaces as `%20`, a list's numbers separated by commas.
    pub fn line(&self) -> String {
        match self {
            Value::Null => CLEAR.to_string(),
            Value::Number(text) => text.clone(),
            Value::Text(text) => line_value(text),
            Value::List(items) => items.join(","),
        }
    }
}

/// **A member, by its dotted name**; `None` for a name the table does not have.
pub fn member(name: &str) -> Option<&'static Member> {
    for found in MEMBERS.iter() {
        if found.name == name {
            return Some(found);
        }
    }
    None
}

/// **A text typed for a member, checked and made the value the file keeps**: `-` clears it;
/// otherwise the member's form ([`Takes`]), its range, its length. The text is trimmed first: a
/// phone's keyboard puts a space after a word. `Err` holds the refusal's words, which say the form
/// and the range, for the `bad_argument` the operator reads.
pub fn check(name: &str, text: &str) -> Result<Value, String> {
    let found = match member(name) {
        Some(found) => found,
        None => return Err(unknown(name)),
    };
    let text = text.trim();
    if text == CLEAR {
        return Ok(Value::Null);
    }
    match found.takes {
        Takes::Whole { lowest, highest } => check_whole(name, text, lowest, highest),
        Takes::Number { lowest, highest } => check_number(name, text, Some((lowest, highest))),
        Takes::AnyNumber => check_number(name, text, None),
        Takes::Date => check_date(name, text),
        Takes::YesNo => check_yes_no(name, text),
        Takes::Text { longest } => check_text(name, text, longest),
        Takes::Word { longest } => check_word(name, text, longest),
        Takes::Axes => check_axes(name, text),
        Takes::List {
            most,
            lowest,
            highest,
        } => check_list(name, text, most, lowest, highest),
    }
}

/// **The fixed buses**, in [`Position::ALL`]'s order: the top microphone on bus 1, the plane on 0,
/// the bottom on 2, as pinmap.md wires the sockets and config.json's defaults name them. The board
/// records on them until the card's config.json is read, and whenever its `microphone_buses`
/// cannot be taken ([`microphone_buses`] says why, for the board's `config` warning). A bus is a
/// `usize`, as the firmware indexes its buses with it.
///
/// [`Position::ALL`]: crate::types::Position::ALL
pub const FIXED_BUSES: [usize; 3] = [1, 0, 2];

/// **The three microphones' buses as the board takes them**, in [`Position::ALL`]'s order: each
/// position's value as config.json holds it -- its text, `None` for a member missing or null --
/// checked as `config set` checks it, and the three all different, as two microphones cannot
/// share a bus here: each is wired to the left slot of its own. `Err` says why not, for the
/// `config` warning that the board then records on its fixed buses ([`FIXED_BUSES`]).
///
/// [`Position::ALL`]: crate::types::Position::ALL
pub fn microphone_buses(stored: [Option<&str>; 3]) -> Result<[u8; 3], String> {
    let positions = ["top", "plane", "bottom"];
    let mut buses = [0u8; 3];
    for (index, position) in positions.iter().enumerate() {
        let name = format!("microphone_buses.{position}");
        let text = match stored[index] {
            Some(text) => text,
            None => return Err(format!("{name} is not set")),
        };
        // `check` answers a whole number from 0 to 2 as its text, which `parse` then reads.
        let bus = match check(&name, text) {
            Ok(Value::Number(digits)) => match digits.parse::<u8>() {
                Ok(bus) => bus,
                Err(_) => return Err(format!("{name} is {text}, not a bus")),
            },
            Ok(_) => return Err(format!("{name} is not set")),
            Err(why) => return Err(why),
        };
        buses[index] = bus;
    }
    // Every pair, each once: (0, 1), (0, 2), (1, 2).
    for first in 0..3 {
        for second in first + 1..3 {
            if buses[first] == buses[second] {
                return Err(format!(
                    "microphone_buses puts both the {} and the {} microphone on bus {}",
                    positions[first], positions[second], buses[first]
                ));
            }
        }
    }
    Ok(buses)
}

/// **The six members the board reads itself, as it records with them**: each position's I2S bus
/// and its offset from the swap test, in dB, both in [`Position::ALL`]'s order, the vibration
/// sensor's axes in the form [`check`] keeps them, `-x,y,-z` ([`Axes::text`]), and the room's
/// temperature less each room sensor's own, in °C, the SHT45's, the BMP280's and the AHT20's --
/// each after the board's own fallback where config.json's cannot be taken: the fixed buses
/// ([`FIXED_BUSES`]), 0 dB, the axes as stand.md mounts the sensor
/// ([`crate::axes::FIXED_AXES`]), 0 °C. A bus is a `usize`, as the firmware indexes its buses with
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct InUse {
    pub buses: [usize; 3],
    pub offsets_db: [f32; 3],
    pub axes: String,
    pub room_temperature_offset_c: f32,
    pub bmp280_temperature_offset_c: f32,
    pub aht20_temperature_offset_c: f32,
}

/// **Why an interrupted experiment may not be resumed with the members the board records with
/// now**, for Retry by id: `ran_with`, the buses, offsets, axes and room sensors' temperature
/// offsets the experiment's own config.json says it ran with, against `in_use`, the board's now.
/// Resumed with others, its later recordings would be made on other sockets or in other axes than
/// its earlier ones, and than its config.json says, the board's own levels, the status line's and
/// `listen`'s, would take other offsets off than its points.csv, which keeps the experiment's own,
/// and its later rows' room temperature, and each part's reading made the room's, would be the
/// part's plus another offset than its earlier rows' -- the BMP280's too, which is the room's while
/// the SHT45 is silent; refused, it stays interrupted until the device's config.json is set back,
/// or a new experiment is begun instead. The words name each member that differs with both values,
/// as [`crate::supply::resume_refusal`] names both voltages. `None` when all six agree. A folder
/// from a firmware before the BMP280's and the AHT20's offsets reads them as 0, as the board then
/// recorded none (the firmware's config.rs).
///
/// An offset is compared exactly: both are the same decimal text read by the same parse, the
/// experiment's copy of config.json keeping the device's numbers as they were written.
pub fn resume_refusal(ran_with: &InUse, in_use: &InUse) -> Option<String> {
    let mut differences = Vec::new();
    if ran_with.buses != in_use.buses {
        differences.push(format!(
            "microphone_buses {}, the board's now {}",
            buses_words(ran_with.buses),
            buses_words(in_use.buses)
        ));
    }
    // `for` over an array takes its items by value, each a `Position`, which is `Copy`.
    for position in Position::ALL {
        let index = position.index();
        let ran_db = ran_with.offsets_db[index];
        let now_db = in_use.offsets_db[index];
        // `{}` prints a float as the shortest text that reads back as it: 2.5, 0, -1.7.
        if ran_db != now_db {
            differences.push(format!(
                "calibration.microphone_offsets_db.{} {ran_db} dB, the board's now {now_db} dB",
                position.word()
            ));
        }
    }
    if ran_with.axes != in_use.axes {
        differences.push(format!(
            "stand.vibration_axes {}, the board's now {}",
            ran_with.axes, in_use.axes
        ));
    }
    // The three room sensors' offsets, each named with both values in °C, the SHT45's first, in
    // the members' order.
    let temperature_offsets = [
        (
            "calibration.room_temperature_offset_c",
            ran_with.room_temperature_offset_c,
            in_use.room_temperature_offset_c,
        ),
        (
            "calibration.bmp280_temperature_offset_c",
            ran_with.bmp280_temperature_offset_c,
            in_use.bmp280_temperature_offset_c,
        ),
        (
            "calibration.aht20_temperature_offset_c",
            ran_with.aht20_temperature_offset_c,
            in_use.aht20_temperature_offset_c,
        ),
    ];
    for (name, ran_c, now_c) in temperature_offsets {
        if ran_c != now_c {
            differences.push(format!("{name} {ran_c} C, the board's now {now_c} C"));
        }
    }
    if differences.is_empty() {
        return None;
    }
    Some(format!(
        "it ran with {}: set the device's config.json back as it ran, then retry, or start a new experiment",
        differences.join("; with ")
    ))
}

/// Each position's bus in words, as the board's `config` warning says the fixed ones: `top on bus
/// 1, plane on 0, bottom on 2`.
fn buses_words(buses: [usize; 3]) -> String {
    format!(
        "top on bus {}, plane on {}, bottom on {}",
        buses[0], buses[1], buses[2]
    )
}

/// **A value as a line carries it**: one word, as a field in the middle of a line must be. Each
/// space becomes `%20` and each `%` becomes `%25`, so that a text's words come through whole and
/// the device page reads them back exactly; any character outside printable ASCII becomes `?`, as
/// no line carries one. An empty text is `-`, none.
pub fn line_value(text: &str) -> String {
    if text.is_empty() {
        return CLEAR.to_string();
    }
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            ' ' => out.push_str("%20"),
            '%' => out.push_str("%25"),
            // `'!'..='~'` is printable ASCII past the space.
            '!'..='~' => out.push(character),
            _ => out.push('?'),
        }
    }
    out
}

// --- each form's check --------------------------------------------------------------------------

/// **What was typed, as a refusal names it**: the text, or `an empty text` for none, so that a
/// refusal never ends in a bare `not`.
fn typed(text: &str) -> &str {
    match text.is_empty() {
        true => "an empty text",
        false => text,
    }
}

/// The refusal of a name the table does not have, with its first few names.
fn unknown(name: &str) -> String {
    let mut listed = Vec::new();
    // `&MEMBERS[..NAMES_LISTED]` is a slice of the table's first few rows, borrowed, not copied.
    for found in &MEMBERS[..NAMES_LISTED] {
        listed.push(found.name);
    }
    format!(
        "no member {name} here: {}, and {} more, which config lists",
        listed.join(", "),
        MEMBERS.len() - NAMES_LISTED
    )
}

/// **A whole number in a range.** Digits alone, after an optional `+`; leading zeros dropped, as
/// JSON writes none. Read as a `u64`, nineteen digits and more, so that a long number is compared
/// with the range rather than cut; one too long even for that is refused the same way.
fn check_whole(name: &str, text: &str, lowest: u32, highest: u32) -> Result<Value, String> {
    let refusal = || {
        format!(
            "{name} takes a whole number from {lowest} to {highest}, or - to clear it, not {}",
            typed(text)
        )
    };
    let digits = match text.strip_prefix('+') {
        Some(rest) => rest,
        None => text,
    };
    if digits.is_empty() {
        return Err(refusal());
    }
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            return Err(refusal());
        }
    }
    let value = match digits.parse::<u64>() {
        Ok(value) => value,
        Err(_) => return Err(refusal()),
    };
    if value < u64::from(lowest) || value > u64::from(highest) {
        return Err(refusal());
    }
    Ok(Value::Number(value.to_string()))
}

/// **A number, in a range when one is given**: [`json_number`]'s form, finite, and within
/// `lowest` to `highest`, both ends in.
fn check_number(name: &str, text: &str, range: Option<(f64, f64)>) -> Result<Value, String> {
    let refusal = || match range {
        Some((lowest, highest)) => {
            format!(
                "{name} takes a number from {lowest} to {highest}, or - to clear it, not {}",
                typed(text)
            )
        }
        None => format!(
            "{name} takes a number, or - to clear it, not {}",
            typed(text)
        ),
    };
    match number_in(text, range) {
        Some(kept) => Ok(Value::Number(kept)),
        None => Err(refusal()),
    }
}

/// A number's text in JSON's form when it is a finite number within the range, if one is given.
fn number_in(text: &str, range: Option<(f64, f64)>) -> Option<String> {
    let kept = match json_number(text) {
        Some(kept) => kept,
        None => return None,
    };
    // JSON's form is one Rust's `parse` reads too. `1e999` reads as infinity, which no
    // measurement is.
    let value = match kept.parse::<f64>() {
        Ok(value) if value.is_finite() => value,
        _ => return None,
    };
    match range {
        Some((lowest, highest)) if value < lowest || value > highest => None,
        _ => Some(kept),
    }
}

/// **A number as typed, put into JSON's form**, or `None` for a text that is not one: an optional
/// sign, digits with an optional point and fraction, an optional exponent. `+` goes, as JSON has
/// none; leading zeros go, but the one before a point; a point gets a `0` before it when it has no
/// digit there (`.5` is `0.5`), and goes when it has none after it (`5.` is `5`). Nothing else is
/// changed: `0.050` stays `0.050`, as typed.
fn json_number(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut kept = String::new();
    match bytes.first() {
        Some(b'-') => {
            kept.push('-');
            at = 1;
        }
        Some(b'+') => at = 1,
        _ => {}
    }
    let whole_start = at;
    at = digits_end(bytes, at);
    let whole_digits = &text[whole_start..at];
    let mut fraction_digits = "";
    if bytes.get(at) == Some(&b'.') {
        let fraction_start = at + 1;
        at = digits_end(bytes, fraction_start);
        fraction_digits = &text[fraction_start..at];
    }
    if whole_digits.is_empty() && fraction_digits.is_empty() {
        return None;
    }
    // The exponent, kept as typed once its digits are there: `e`, an optional sign, digits.
    let exponent_start = at;
    if let Some(b'e' | b'E') = bytes.get(at) {
        at += 1;
        if let Some(b'+' | b'-') = bytes.get(at) {
            at += 1;
        }
        let exponent_digits = at;
        at = digits_end(bytes, at);
        if at == exponent_digits {
            return None;
        }
    }
    if at != bytes.len() {
        return None;
    }
    // `trim_start_matches('0')` takes every leading zero; the whole part keeps one if it was all
    // zeros, or empty, as before a bare point.
    let whole = whole_digits.trim_start_matches('0');
    match whole.is_empty() {
        true => kept.push('0'),
        false => kept.push_str(whole),
    }
    if !fraction_digits.is_empty() {
        kept.push('.');
        kept.push_str(fraction_digits);
    }
    kept.push_str(&text[exponent_start..at]);
    Some(kept)
}

/// Where a run of digits from `at` ends: the first byte after it that is not a digit.
fn digits_end(bytes: &[u8], at: usize) -> usize {
    let mut end = at;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    end
}

/// **A date as `YYYY-MM-DD`, a day the calendar has**: the month 01 to 12, the day within that
/// month, 29 February only in a leap year.
fn check_date(name: &str, text: &str) -> Result<Value, String> {
    let refusal = || {
        format!(
            "{name} takes a date as YYYY-MM-DD, a day the calendar has, or - to clear it, not {}",
            typed(text)
        )
    };
    // `b"..."` is a byte string; `d` stands for any digit, as draft.rs reads an id's date.
    const FORM: &[u8] = b"dddd-dd-dd";
    let bytes = text.as_bytes();
    if bytes.len() != FORM.len() {
        return Err(refusal());
    }
    // `zip` walks the two side by side, a pair at a time.
    for (&byte, &expected) in bytes.iter().zip(FORM.iter()) {
        let fits = match expected {
            b'd' => byte.is_ascii_digit(),
            other => byte == other,
        };
        if !fits {
            return Err(refusal());
        }
    }
    // Every byte is ASCII, so these slices fall on characters, and each holds digits alone.
    let (year, month, day) = match (
        text[0..4].parse::<u32>(),
        text[5..7].parse::<u32>(),
        text[8..10].parse::<u32>(),
    ) {
        (Ok(year), Ok(month), Ok(day)) => (year, month, day),
        _ => return Err(refusal()),
    };
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return Err(refusal());
    }
    Ok(Value::Text(text.to_string()))
}

/// The days in a month of the Gregorian calendar.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Every fourth year, but not a century's, unless it is a fourth century's: 2000 was one, 2100
/// will not be.
fn is_leap_year(year: u32) -> bool {
    // `is_multiple_of` is the remainder's test, `year % 4 == 0`, said in words.
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// `yes` or `no`.
fn check_yes_no(name: &str, text: &str) -> Result<Value, String> {
    match text {
        "yes" | "no" => Ok(Value::Text(text.to_string())),
        _ => Err(format!(
            "{name} takes yes or no, or - to clear it, not {}",
            typed(text)
        )),
    }
}

/// **A text**: 1 to `longest` characters of printable ASCII, spaces inside allowed, but `"` and
/// `\`, which a file edited by hand would have to escape. The refusal names what is wrong, and not
/// the text, which may be long.
fn check_text(name: &str, text: &str, longest: usize) -> Result<Value, String> {
    let form = format!(
        "{name} takes 1 to {longest} characters of printable ASCII, no \" or \\, or - to clear it"
    );
    let count = text.chars().count();
    if count == 0 {
        return Err(format!("{form}, not an empty text"));
    }
    if count > longest {
        return Err(format!("{form}, not {count} characters"));
    }
    for character in text.chars() {
        // `' '..='~'` is printable ASCII, the space to the tilde: no tab, no line end, no
        // character outside ASCII, which the lines and the files never carry.
        let printable = (' '..='~').contains(&character);
        if !printable || character == '"' || character == '\\' {
            return Err(format!("{form}, and this text holds one it does not take"));
        }
    }
    Ok(Value::Text(text.to_string()))
}

/// **One word**: 1 to `longest` letters, digits and `- _ . : +`, as config.rs holds `kv_source`
/// to, since a reading's value goes into a line as it is.
fn check_word(name: &str, text: &str, longest: usize) -> Result<Value, String> {
    let refusal = || {
        format!("{name} takes one word of 1 to {longest} letters, digits and - _ . : +, or - to clear it, not {}", typed(text))
    };
    if text.is_empty() || text.chars().count() > longest {
        return Err(refusal());
    }
    for character in text.chars() {
        let allowed = match character {
            '-' | '_' | '.' | ':' | '+' => true,
            other => other.is_ascii_alphanumeric(),
        };
        if !allowed {
            return Err(refusal());
        }
    }
    Ok(Value::Text(text.to_string()))
}

/// **The vibration sensor's axes in the stand's**, by axes.rs's rule ([`Axes::read`]), the one
/// the board reads them by too: x, y and z each once, a `-` before one turned round, and a
/// right-handed set. Kept as [`Axes::text`] writes them, with no spaces: `-x,y,-z`. The refusal
/// says which was missed, the form or the hand, as the operator mends them differently.
fn check_axes(name: &str, text: &str) -> Result<Value, String> {
    match Axes::read(text) {
        Ok(axes) => Ok(Value::Text(axes.text())),
        Err(Refused::NotTheForm) => Err(format!(
            "{name} takes x, y and z each once, separated by commas, a - before one turned round, or - to clear it, not {}",
            typed(text)
        )),
        Err(Refused::LeftHanded) => Err(format!(
            "{name} takes a right-handed set, and {text} is left-handed, a mirror: turn one axis round, or swap two"
        )),
    }
}

/// **1 to `most` numbers from `lowest` to `highest`, separated by commas**, each in JSON's form
/// ([`json_number`]); spaces around each allowed.
fn check_list(
    name: &str,
    text: &str,
    most: usize,
    lowest: f64,
    highest: f64,
) -> Result<Value, String> {
    let refusal = || {
        format!("{name} takes 1 to {most} numbers from {lowest} to {highest}, separated by commas, or - to clear it, not {}", typed(text))
    };
    let mut items = Vec::new();
    for part in text.split(',') {
        match number_in(part.trim(), Some((lowest, highest))) {
            Some(kept) => items.push(kept),
            None => return Err(refusal()),
        }
    }
    if items.len() > most {
        return Err(refusal());
    }
    Ok(Value::List(items))
}
