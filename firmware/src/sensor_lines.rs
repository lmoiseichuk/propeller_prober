//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The `sensor` command's words and lines** (doc/protocol.md, "Commands", `sensor`), with no
//! ESP-IDF: the parts it knows, its arguments read and refused, and each part's line printed from
//! what the console gathered of it -- so that crates/firmware_host compiles this file on the
//! desktop and tests the lines there. console.rs gathers the readings and sends the lines.
//!
//! The command takes `key=value` arguments, as `speed rpm=` and `report id=` do:
//!
//! - `sensor command=list [name=<part>]`: one `item sensor` line a part -- its bus and address,
//!   whether it was found, its state, the age of its last reading, its rate -- then
//!   `ok sensor command=list count=<n>`;
//! - `sensor command=get [name=<part>]`: one `item sensor` line a part with its readings, each
//!   field's unit in its name as the project names them (`_c`, `_pa`, `_percent`, `_mv`, `_ma`,
//!   `_g`), and the age of the reading, then `ok sensor command=get count=<n>`;
//! - `sensor command=probe [name=<part>]`: `probe [part]`'s self-test, its `item probe` lines and
//!   then `ok sensor command=probe problems=<n>`.
//!
//! **Every line is one the protocol can carry**: the fields one word each, `-` for no value, a
//! space inside a value written `%20` and a percent sign `%25`, as crates/experiment's
//! `line_value` writes them, and words with spaces only in a last `text`, held to printable ASCII
//! here whatever they came from.

/// **One part the command knows**: its name, the bus it is on, and what it gives, the `text` its
/// list line ends with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    /// `internal` (I2C0, the bus's owner in sensors.rs), `tower` (I2C1, tower.rs), `gpio` (the
    /// HX711's two pins), `i2s` (a microphone's bus, its number added once known), `dshot` (the
    /// ESC's line and its telemetry pad), or `-` (the chip's own sensor, the supply worked out).
    pub bus: &'static str,
    pub what: &'static str,
}

/// **Every part, in the order the lines give them**: the internal bus's four, the cell, the
/// tower's two, the microphones, the ESC, the chip, the supply. The count in the type is the
/// compiler's check that a row added is a row counted.
pub const PARTS: [Part; 13] = [
    Part {
        name: "ina226",
        bus: "internal",
        what: "the supply's voltage and the current through its shunt, the newest result of one every 67.7 ms",
    },
    Part {
        name: "bmp280",
        bus: "internal",
        what: "the room's pressure as read, its offset the analyzer's; its own temperature among the electronics, and that plus calibration.bmp280_temperature_offset_c, the room's temperature while the SHT45 does not answer",
    },
    Part {
        name: "sht45",
        bus: "internal",
        what: "the temperature and humidity it reads beside the electronics, and the room's the experiments use while it answers: its temperature plus calibration.room_temperature_offset_c, its humidity at that temperature",
    },
    Part {
        name: "aht20",
        bus: "internal",
        what: "temperature and humidity under the display's stand, read when asked and every 2 s in an experiment, and the two made the room's with calibration.aht20_temperature_offset_c, never the room's",
    },
    Part {
        name: "hx711",
        bus: "gpio",
        what: "the load cell's count, about 10 a second, and once calibrated its load from empty and the thrust from the zero",
    },
    Part {
        name: "sdp810",
        bus: "tower",
        what: "the wake's pressure, the mean of the last telemetry line's reads, and its own temperature read at its stream's start",
    },
    Part {
        name: "qmi8658c",
        bus: "tower",
        what: "each axis's acceleration in the stand's axes and the vibration's RMS, over the last telemetry line, its bus's mean times over the last 10 s, a poll's and a burst's call to return and the gap between two, and what a critical section costs on its thread's core; its temperature is not read, as its bus carries only its samples",
    },
    Part {
        name: "microphone_top",
        bus: "i2s",
        what: "the top microphone's A-weighted level over the last 0.5 s, less its offset, while its bus runs",
    },
    Part {
        name: "microphone_plane",
        bus: "i2s",
        what: "the plane microphone's A-weighted level over the last 0.5 s, less its offset, while its bus runs",
    },
    Part {
        name: "microphone_bottom",
        bus: "i2s",
        what: "the bottom microphone's A-weighted level over the last 0.5 s, less its offset, while its bus runs",
    },
    Part {
        name: "esc",
        bus: "dshot",
        what: "the electrical speed of its latest reply and its temperature from its telemetry; the voltage and current in its telemetry are meaningless on this ESC, so not shown here (get esc_voltage_mv shows them as sent)",
    },
    Part {
        name: "chip",
        bus: "-",
        what: "the P4's own temperature sensor, read once a second: the silicon's, above the board's and the room's",
    },
    Part {
        name: "supply",
        bus: "-",
        what: "the supply as the board judges it from the INA226: the mean of its last second, the setting it matches and the voltage held at rest",
    },
];

/// **A part by its name**; `None` for one the command does not know.
pub fn part(name: &str) -> Option<&'static Part> {
    for known in PARTS.iter() {
        if known.name == name {
            return Some(known);
        }
    }
    None
}

/// The parts' names, separated by commas, for a refusal that names what the command takes.
pub fn part_names() -> String {
    let mut names = Vec::new();
    for known in PARTS.iter() {
        names.push(known.name);
    }
    names.join(", ")
}

/// **What the command takes**, for `help` and its `syntax` error.
pub const USAGE: &str = "command=list|get|probe [name=<part>]";

/// **What was asked**: one of the three, and the one part named, if one was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    List,
    Get,
    Probe,
}

impl Command {
    /// Its word, as the reply's `command=` names it.
    pub fn word(self) -> &'static str {
        match self {
            Command::List => "list",
            Command::Get => "get",
            Command::Probe => "probe",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub command: Command,
    /// The part named with `name=`: for `list` and `get` one of [`PARTS`], checked here; for
    /// `probe` one of `probe`'s own parts, which the console checks as `probe` does.
    pub name: Option<String>,
}

/// **The arguments read**: `command=` once, one of `list`, `get` and `probe`; `name=` at most
/// once. `Err` holds the error's code and words, which name what the command takes: `syntax` for
/// no `command=`, a word that is not `key=value`, another key or one given twice; `bad_argument`
/// for a command or, for `list` and `get`, a part the command does not know.
pub fn parse(arguments: &str) -> Result<Asked, (&'static str, String)> {
    let mut command_word: Option<&str> = None;
    let mut name: Option<&str> = None;
    // `split_whitespace` hands out the words between runs of spaces, none of them empty.
    for word in arguments.split_whitespace() {
        // `split_once` cuts at the first `=`: the key before it, the value after.
        let (key, value) = match word.split_once('=') {
            Some((key, value)) if !key.is_empty() && !value.is_empty() => (key, value),
            _ => return Err(("syntax", format!("{} is not key=value: sensor {USAGE}", printable(word)))),
        };
        let slot = match key {
            "command" => &mut command_word,
            "name" => &mut name,
            _ => return Err(("syntax", format!("sensor takes command= and name=, not {}=: sensor {USAGE}", printable(key)))),
        };
        if slot.is_some() {
            return Err(("syntax", format!("{key}= given twice: sensor {USAGE}")));
        }
        *slot = Some(value);
    }
    let command = match command_word {
        Some("list") => Command::List,
        Some("get") => Command::Get,
        Some("probe") => Command::Probe,
        Some(other) => return Err(("bad_argument", format!("no command {}: list, get or probe", printable(other)))),
        None => {
            return Err((
                "syntax",
                format!("sensor {USAGE}: command=list for the parts, command=get for their readings, command=probe for their self-test"),
            ))
        }
    };
    if let Some(named) = name {
        let known = part(named).is_some();
        if command != Command::Probe && !known {
            return Err(("bad_argument", format!("no part {}: {}", printable(named), part_names())));
        }
    }
    // The part's name kept as an owned `String`, as the console keeps it past these arguments.
    let name = match name {
        Some(named) => Some(named.to_string()),
        None => None,
    };
    Ok(Asked { command, name })
}

/// **A part's state**, as the lines word it: `running`, read continuously and well, the AHT20 while
/// an experiment measures it every 2 s; `idle`, there but not read now -- the AHT20 between reads
/// outside an experiment, a microphone whose bus is stopped, the ESC with no frames going;
/// `absent`, never found since boot; `failed`, found or started but not answering or not as it
/// should, the last error's words in the line's `text`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Running,
    Idle,
    Absent,
    Failed,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            State::Running => "running",
            State::Idle => "idle",
            State::Absent => "absent",
            State::Failed => "failed",
        }
    }
}

/// **One part as the console found it**, for its line.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub name: &'static str,
    /// Its bus, `i2s1` for a microphone on bus 1; [`Part::bus`] otherwise.
    pub bus: String,
    /// `0x40`, or `-` for a part with no address or one not found yet.
    pub address: String,
    /// Whether it has been found since boot; `None` where only running it would tell: a
    /// microphone while its bus is stopped, as the bus's verdict goes with it.
    pub found: Option<bool>,
    pub state: State,
    /// Milliseconds since its last reading, `None` with none.
    pub age_ms: Option<i64>,
    /// How often the board reads it while it runs, a second; measured where the board measures
    /// it. [`list_line`] gives it for a running part alone.
    pub rate_hz: Option<f32>,
    /// The readings, each a field with its unit in its name and its value as the line prints it,
    /// `-` for none: `("temperature_c", "28.06")`.
    pub fields: Vec<(&'static str, String)>,
    /// Words: why a part is idle, absent or failed, or what a reading leaves out.
    pub note: Option<String>,
}

/// **The `item sensor` line `list` prints for a part**: `name bus address found state age_ms
/// rate_hz`, then `text`, the note before what the part gives. The rate is the one the board
/// reads it at, so `-` for a part that is not running: an absent or failed part on the internal
/// bus is only tried again now and then, and an idle one not read at all.
pub fn list_line(snapshot: &Snapshot, what: &str) -> String {
    let rate_hz = match snapshot.state {
        State::Running => snapshot.rate_hz,
        State::Idle | State::Absent | State::Failed => None,
    };
    let found = match snapshot.found {
        Some(true) => "yes",
        Some(false) => "no",
        None => "-",
    };
    let text = match &snapshot.note {
        Some(note) => format!("{note}; {what}"),
        None => what.to_string(),
    };
    format!(
        "item sensor name={} bus={} address={} found={found} state={} age_ms={} rate_hz={} text={}",
        snapshot.name,
        snapshot.bus,
        snapshot.address,
        snapshot.state.word(),
        whole_or_dash(snapshot.age_ms),
        fixed(rate_hz, 1),
        printable(&text)
    )
}

/// **The `item sensor` line `get` prints for a part**: `name state age_ms`, its readings, then
/// the note as `text` when there is one.
pub fn get_line(snapshot: &Snapshot) -> String {
    let mut line = format!(
        "item sensor name={} state={} age_ms={}",
        snapshot.name,
        snapshot.state.word(),
        whole_or_dash(snapshot.age_ms)
    );
    for (field, value) in &snapshot.fields {
        line.push(' ');
        line.push_str(field);
        line.push('=');
        line.push_str(&one_word(value));
    }
    if let Some(note) = &snapshot.note {
        line.push_str(" text=");
        line.push_str(&printable(note));
    }
    line
}

/// **What a self-test found for one part** (`probe`): its problem, `None` when well, and the
/// reading it took, if it took one, as a line's fields: `temperature_c=28.06 humidity_percent=41.20`,
/// empty when none.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeAnswer {
    pub part: &'static str,
    pub problem: Option<String>,
    pub reading: String,
}

impl ProbeAnswer {
    /// An answer with no reading, as every part but the room's sensors gives.
    pub fn plain(part: &'static str, problem: Option<String>) -> ProbeAnswer {
        ProbeAnswer { part, problem, reading: String::new() }
    }
}

/// **`probe`'s `item probe` line for one part**: for a part with a problem, `problem=yes`, the
/// reading the self-test took if it took one, and the problem's words; for a well part whose
/// self-test took a reading, `problem=no`, the reading and `text=well`; nothing for a well part
/// that took none, as before.
pub fn probe_item(answer: &ProbeAnswer) -> Option<String> {
    let reading = match answer.reading.is_empty() {
        true => String::new(),
        false => format!(" {}", answer.reading),
    };
    match &answer.problem {
        Some(problem) => Some(format!("item probe part={} problem=yes{reading} text={}", answer.part, printable(problem))),
        None if !reading.is_empty() => Some(format!("item probe part={} problem=no{reading} text=well", answer.part)),
        None => None,
    }
}

/// **A number as a line prints it**, to `decimals` places; `-` for none, or for one that is not a
/// finite number.
pub fn fixed(value: Option<f32>, decimals: usize) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value:.decimals$}"),
        _ => "-".to_string(),
    }
}

/// A whole number, or `-`.
pub fn whole_or_dash(value: Option<i64>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => "-".to_string(),
    }
}

/// **The milliseconds from `then_us` to `now_us`**, never below 0; `None` without a moment.
pub fn age_ms(now_us: i64, then_us: Option<i64>) -> Option<i64> {
    match then_us {
        Some(then_us) => Some((now_us - then_us).max(0) / 1000),
        None => None,
    }
}

/// **A text a line may carry**: printable ASCII, anything else `?`, a line end among it too.
pub fn printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            // `' '..='~'` is printable ASCII, the space included.
            ' '..='~' => out.push(character),
            _ => out.push('?'),
        }
    }
    out
}

/// **A value in the middle of a line**: one printable word, `-` for an empty one, a space `%20`
/// and a percent sign `%25`, as crates/experiment's `line_value` writes them and the pages read
/// them back (js/lines.js, `wordText`). That crate's own is not called here, as this file builds
/// with the standard library alone for crates/firmware_host; the tests hold the two to the same
/// words.
pub fn one_word(value: &str) -> String {
    if value.is_empty() {
        return "-".to_string();
    }
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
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
