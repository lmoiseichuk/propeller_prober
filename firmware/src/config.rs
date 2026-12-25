//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The device's config.json at the card's root (doc/protocol.md, "config.json"):
//! read at boot into the kept parameters, written by `save` and by `config
//! set`, and editable on a computer, so read with care and written so that
//! nothing another tool or a person put in it is lost.
//!
//! ## Why a JSON reader of its own
//!
//! The file is not flat: `parameters` is an object of the kept parameters, and
//! `microphone_buses`, `charger_current_ma`, `calibration`, `motor`, `esc` and
//! `stand` are objects of their own, `stand`'s `modes_hz` a list. So this file
//! reads JSON in full (objects, lists, strings, numbers, true, false and null)
//! with a small reader rather than serde: no new dependency, and two
//! properties serde_json gives only with extra features:
//!
//! - **every member another tool wrote comes back on a save, in the file's
//!   order**: an object is kept as a list of (name, value) pairs, not a map;
//! - **a number comes back as it was written**: it is kept as its text, never
//!   turned into a float and printed again.
//!
//! ## Who owns what
//!
//! The firmware owns `parameters`: a save writes every kept parameter with the
//! value in use, and `kv_source` beside `kv`. Everything else in the file
//! belongs to the device page and the operator: **config.json's own members**,
//! crates/experiment's members.rs, set one at a time by `config set`
//! ([`write_member`]), which reads the file again, puts the one value at its
//! dotted path and keeps the rest; `save` keeps them as read, with
//! protocol.md's defaults added only where a member is missing. So neither
//! writes over the other's members. `kv_source` is the one member of
//! `parameters` that `config set` takes: a `save` keeps it as the file holds
//! it, and writes the board's own only into a file without one. Unknown
//! members, inside `parameters` too, are kept.
//!
//! **Six members the board reads itself**, through the copy the console
//! keeps: [`Config::microphone_buses`], [`Config::microphone_offsets_db`],
//! [`Config::vibration_axes`] and the three room sensors' temperature offsets,
//! the SHT45's, the BMP280's and the AHT20's, read by one rule
//! ([`Config::temperature_offset_c`]), each with the reason it cannot be
//! taken, when it cannot -- the microphones' offsets position by position.
//! [`Config::taken`] puts the
//! board's fallbacks in their place, so that the console uses them and says
//! why, **an experiment's config.json records what was used** rather than what
//! the board refused ([`Config::experiment_base`]), and Retry by id compares
//! what an experiment ran with against what is in use.
//!
//! ## A save that a power cut cannot spoil
//!
//! [`write_atomically`]: the new text goes to `config.json.new` and is synced,
//! then the old file is removed and the new one renamed, since FatFs will not
//! rename onto a name that exists. At boot, [`finish_interrupted_write`] ends
//! whichever step a power cut interrupted (protocol.md, "Data files").
//!
//! Reading and writing touch the card, so [`load`] and [`save`] run on the
//! card's thread; [`Config::apply`] and the rest are quick and run anywhere.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read, Write as _};

// The vibration sensor's axes in the stand's, the rule their text is read by, and stand.md's set,
// the board's fallback for them (crates/experiment's axes.rs).
use experiment::axes::{Axes, FIXED_AXES};
// config.json's own members: their table, the check of a typed value, a value as a line carries
// it, and the six the board reads itself as it records with them, with the fixed buses, the
// board's fallback for the microphones' (crates/experiment's members.rs).
use experiment::members::{self, InUse, Value, FIXED_BUSES};
use experiment::Position;
// The settings' match within 10 %, the same the screen and the label use, and the charger's
// current read from its table by setting (crates/experiment's supply.rs), which takes the table
// as the crate's JSON reader keeps it.
use experiment::json;
use experiment::supply::{self, matching_setting};

// The firmware's own, and nothing more, so that crates/firmware_host builds this file on the
// desktop with a folder standing in for the card.
use crate::drivers::card;
use crate::parameters::Parameters;

/// The file's name, at the card's root.
pub const NAME: &str = "config.json";

/// **The room's temperature less the SHT45's**, the member the board adds to
/// the SHT45's temperature (crates/experiment's air.rs): the room's while the
/// SHT45 answers. Its name says the room's, as every config.json and every
/// experiment's folder has held it under that name since before the other two.
pub const ROOM_TEMPERATURE_OFFSET: &str = "calibration.room_temperature_offset_c";

/// **The room's temperature less the BMP280's own**, the member the board adds
/// to the BMP280's temperature: the room's while the SHT45 does not answer. It
/// never reaches the BMP280's own compensation of its pressure, which takes
/// the die's temperature as the part measured it (drivers/bmp280.rs).
pub const BMP280_TEMPERATURE_OFFSET: &str = "calibration.bmp280_temperature_offset_c";

/// **The room's temperature less the AHT20's own**, the member the board adds
/// to the AHT20's temperature, its humidity moved to that: never the room's.
pub const AHT20_TEMPERATURE_OFFSET: &str = "calibration.aht20_temperature_offset_c";

/// The kept parameters: protocol.md, "Parameters", the Kept column, in its
/// order. They load from the file at boot and `save` writes them.
///
/// **The order matters when reading**: setting `cell_rating_g` clears the
/// calibration (a new cell needs a new one), so it must come before
/// `counts_per_gram`, `empty_counts` and `moving_mass_g`, or a boot would load
/// the calibration and then wipe it. [`Config::apply`] goes through this list
/// in order, whatever order the file has.
pub const KEPT: [&str; 36] = [
    "pole_pairs",
    "shunt_milliohm",
    "throttle_margin",
    "kp",
    "ki",
    "ramp_up_rpm_per_s",
    "ramp_down_rpm_per_s",
    "arm_ms",
    "dshot_rate",
    "dshot_frames_per_s",
    "cell_rating_g",
    "counts_per_gram",
    "empty_counts",
    "moving_mass_g",
    "range_percent",
    "force_limit_percent",
    "power_soft_percent",
    "power_hard_limit_w",
    "heartbeat_usb_ms",
    "heartbeat_wifi_ms",
    "telemetry_period_ms",
    "status_period_ms",
    "kv",
    "dwell_s",
    "microphones",
    "watch_thrust_percent",
    "watch_thrust_floor_g",
    "watch_power_percent",
    "watch_power_floor_w",
    "watch_sound_db",
    "watch_sound_ms",
    "watch_speed_percent",
    "watch_speed_ms",
    "watch_vibration_percent",
    "watch_vibration_floor_g",
    "vibration_limit_g",
];

/// `kv_source` until a baseline measures kv (protocol.md, the Readings row).
pub const NOMINAL: &str = "nominal";

/// The supply's settings, in volts, each with a charger current in the file
/// (protocol.md, "The supply"), as the names of `charger_current_ma`'s members.
const SETTINGS_V: [&str; 5] = ["5", "9", "12", "15", "20"];

/// The charger's current at each setting until its label says otherwise.
const CHARGER_CURRENT_MA: &str = "3000";

/// A config.json larger than this is not one: refused after reading one byte
/// more than this, so that a huge file cannot fill the memory at boot. The
/// same bound holds an experiment's config.json, which sequencer.rs reads.
pub const LARGEST_FILE: usize = 16 * 1024;

/// The most values a config.json may hold, a bound on what its parse
/// allocates whatever the bytes are: the file the device page writes holds
/// well under a hundred.
const MOST_VALUES: usize = 4096;

/// The deepest nesting read. config.json is four levels deep at most; a file
/// nested further is not one, and each level costs two calls on the card
/// thread's stack (drivers/card.rs, `STACK_BYTES`).
const DEEPEST: usize = 16;

/// How wide a line may be before an object or a list is written one member
/// to a line.
const LINE_WIDTH: usize = 100;

/// The file's path on the card: "/card/config.json".
pub fn path() -> String {
    card::path(NAME)
}

// --- the file as read ---------------------------------------------------------------

/// The device's config.json, as read: its top-level object, member by member.
#[derive(Clone)]
pub struct Config {
    top: Vec<(String, Json)>,
}

/// What [`load`] found.
pub enum Loaded {
    /// The card holds no config.json: the built-in defaults stay.
    Missing,
    /// Read, and well formed.
    Read(Config),
    /// There, but not read or not JSON: why, with the line and the column
    /// for a mistake in the text.
    Unreadable(String),
}

/// **The six members the board reads itself, as it takes them from a
/// config.json** ([`Config::taken`]): each value the board records with -- the
/// file's own, or the fallback in its place -- and, beside each, why the
/// fallback, `None` where the file's was taken. In [`Position::ALL`]'s order.
pub struct Taken {
    /// Each position's I2S bus: `microphone_buses`, or the fixed buses when
    /// its three cannot be taken -- not set, out of range, or two alike.
    pub buses: [usize; 3],
    pub buses_refusal: Option<String>,
    /// Each position's offset in dB: `calibration.microphone_offsets_db`'s, 0
    /// dB where none is set, and 0 dB where the one set cannot be taken, with
    /// why at that position.
    pub offsets_db: [f32; 3],
    pub offsets_refusals: [Option<String>; 3],
    /// The vibration sensor's axes: `stand.vibration_axes`, or stand.md's,
    /// `-x,y,-z`, when it cannot be taken -- not set, or not a right-handed set.
    pub axes: Axes,
    pub axes_refusal: Option<String>,
    /// The room's temperature less the SHT45's, in °C:
    /// `calibration.room_temperature_offset_c`'s, 0 °C where none is set, and
    /// 0 °C where the one set cannot be taken, with why.
    pub room_temperature_offset_c: f32,
    pub room_temperature_offset_refusal: Option<String>,
    /// The same for the BMP280, `calibration.bmp280_temperature_offset_c`,
    /// and for the AHT20, `calibration.aht20_temperature_offset_c`.
    pub bmp280_temperature_offset_c: f32,
    pub bmp280_temperature_offset_refusal: Option<String>,
    pub aht20_temperature_offset_c: f32,
    pub aht20_temperature_offset_refusal: Option<String>,
}

impl Taken {
    /// **The values alone, as the crate compares them** (crates/experiment's
    /// members.rs, `resume_refusal`): the axes in config.json's form.
    pub fn in_use(&self) -> InUse {
        InUse {
            buses: self.buses,
            offsets_db: self.offsets_db,
            axes: self.axes.text(),
            room_temperature_offset_c: self.room_temperature_offset_c,
            bmp280_temperature_offset_c: self.bmp280_temperature_offset_c,
            aht20_temperature_offset_c: self.aht20_temperature_offset_c,
        }
    }

    /// **The three room sensors' temperature offsets' refusals**, each with its
    /// member's name, in the members' order, the SHT45's first: for the `config`
    /// warning, and for the experiment's copy, which records each refused one
    /// as `null`. A reference to each `Option` is lent, so nothing is copied.
    pub fn temperature_offset_refusals(&self) -> [(&'static str, &Option<String>); 3] {
        [
            (ROOM_TEMPERATURE_OFFSET, &self.room_temperature_offset_refusal),
            (BMP280_TEMPERATURE_OFFSET, &self.bmp280_temperature_offset_refusal),
            (AHT20_TEMPERATURE_OFFSET, &self.aht20_temperature_offset_refusal),
        ]
    }
}

/// Read config.json from the card. Runs on the card's thread.
pub fn load() -> Loaded {
    match read_limited(&path()) {
        Ok(bytes) => match Config::from_bytes(&bytes) {
            Ok(config) => Loaded::Read(config),
            Err(why) => Loaded::Unreadable(why),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Loaded::Missing,
        Err(error) => Loaded::Unreadable(format!("not read: {error}")),
    }
}

impl Config {
    /// No file: what the firmware holds until the card's is read.
    pub fn empty() -> Config {
        Config { top: Vec::new() }
    }

    /// The file's bytes, checked: one JSON object, and `parameters`, when
    /// there, an object too. Also an experiment's config.json, which holds
    /// the device's keys with the values it ran with (Retry by id, journal.rs).
    pub fn from_bytes(bytes: &[u8]) -> Result<Config, String> {
        if bytes.len() > LARGEST_FILE {
            return Err(format!("larger than the {LARGEST_FILE} bytes a config.json may have"));
        }
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => return Err(format!("not text: byte {} is not UTF-8", error.valid_up_to())),
        };
        // A byte order mark, which some editors put first, is not JSON, and
        // not a reason to refuse the file either.
        let text = match text.strip_prefix('\u{feff}') {
            Some(rest) => rest,
            None => text,
        };
        let top = match parse(text)? {
            Json::Object(members) => members,
            _ => return Err("not a JSON object: the file must start with { and end with }".to_string()),
        };
        match member(&top, "parameters") {
            None | Some(Json::Object(_)) => {}
            Some(_) => return Err("its \"parameters\" is not an object".to_string()),
        }
        Ok(Config { top })
    }

    /// Set every kept parameter the file holds, through [`Parameters::set`],
    /// with its checks. Answers a sentence for each member that could not be
    /// taken, for the `config` warning; those parameters keep the values they
    /// had. `armed` refuses the parameters that change only while the ESC is
    /// disarmed, as `set` does.
    ///
    /// `skip` names the parameters a client has `set` since boot: the file
    /// read late never undoes a command.
    pub fn apply(&self, parameters: &mut Parameters, armed: bool, skip: &[String]) -> Vec<String> {
        let mut problems = Vec::new();
        let section = match member(&self.top, "parameters") {
            Some(Json::Object(section)) => section,
            // No `parameters`: nothing to take, and nothing wrong.
            _ => return problems,
        };
        for name in KEPT {
            if skip.iter().any(|skipped| skipped == name) {
                continue;
            }
            let Some(value) = member(section, name) else {
                continue;
            };
            let text = match value {
                // Not set yet, as `get` shows `-`: the default stays.
                Json::Null => continue,
                Json::Text(text) if text == "-" => continue,
                // `|` joins two patterns that bind the same name, here a
                // String in either: a number's text, or a string's.
                Json::Number(text) | Json::Text(text) => text.as_str(),
                Json::Bool(_) | Json::Array(_) | Json::Object(_) => {
                    problems.push(printable(&format!("{name}={} is not a number or a string", compact(value))));
                    continue;
                }
            };
            // `set` answers why it refused; the parameter is left as it was.
            if let Err((_code, why)) = parameters.set(name, text, armed) {
                problems.push(printable(&format!("{name}={} refused: {why}", compact(value))));
            }
        }
        for (key, value) in section {
            if key == "kv_source" {
                match value {
                    Json::Text(text) if is_word(text) => {}
                    // Not set, as `config set` with `-` leaves it: `nominal`
                    // ([`Config::kv_source`]), as a null kept parameter keeps
                    // its default, with nothing to say.
                    Json::Null => {}
                    _ => problems.push(printable(&format!("kv_source={} is not one word: {NOMINAL} in use", compact(value)))),
                }
                continue;
            }
            if !KEPT.contains(&key.as_str()) {
                problems.push(printable(&format!("{} is not a kept parameter: left in the file, unused", quoted(key))));
            }
        }
        problems
    }

    /// `kv_source` as the file has it: "nominal", or the baseline that
    /// measured kv; "nominal" when the file has none, or not one word.
    pub fn kv_source(&self) -> String {
        match self.parameter("kv_source") {
            Some(Json::Text(text)) if is_word(text) => text.clone(),
            _ => NOMINAL.to_string(),
        }
    }

    /// **The charger's current at the supply's voltage at rest**
    /// (protocol.md, "The supply"), from `charger_current_ma`, which stays a
    /// table by setting, as a charger's label gives it: the entry of the
    /// setting the voltage is within 10 % of, if the file has one; else the
    /// smallest entry of the table -- a voltage near no setting is a charger
    /// the label does not describe, and the smallest current is the safe one
    /// -- else `None`, and the parameter keeps its value, as before. The rule
    /// is crates/experiment's supply.rs (`charger_current_ma`), which the
    /// report's head shares.
    pub fn charger_current_ma_at_rest(&self, rest_mv: f32) -> Option<u32> {
        let section = match member(&self.top, "charger_current_ma") {
            Some(Json::Object(section)) => section,
            _ => return None,
        };
        // The table as the crate's JSON reader keeps one -- its `json::Json`, a type of its own
        // beside this file's `Json` -- each entry's number by its text, as it was written, and
        // anything else as no number, which the rule passes over as it always did.
        let mut table = Vec::with_capacity(section.len());
        for (setting, value) in section {
            let entry = match value {
                Json::Number(text) => json::Json::Number(text.clone()),
                _ => json::Json::Null,
            };
            table.push((setting.clone(), entry));
        }
        supply::charger_current_ma(&table, matching_setting(rest_mv))
    }

    /// **The motor's lowest steady speed**, config.json's
    /// `motor.lowest_steady_rpm`, measured at bring-up: the speed loop's
    /// spin-up from rest aims at it, and `speed` above zero is refused without
    /// it; `experiment check` refuses a real run without it and warns of a
    /// start below 1.2 times it. Held to the rule `config set` holds a typed
    /// one to, 100 to 50,000 RPM, so that a file edited by hand cannot reach
    /// the motor with a speed `config set` would refuse -- 0 or less would turn
    /// the spin-up off. `None` until the file holds such a number.
    pub fn lowest_steady_rpm(&self) -> Option<f32> {
        let name = "motor.lowest_steady_rpm";
        match self.at_path(name) {
            Some(Json::Number(text)) => match members::check(name, text) {
                Ok(Value::Number(kept)) => finite_number(&kept),
                // A number the rule refuses: none.
                _ => None,
            },
            _ => None,
        }
    }

    /// **The stand's modes**, config.json's `stand.modes_hz`, in Hz, from the
    /// tap test: `experiment check` warns of a point near one. Empty until the
    /// file holds them; an item that is not a number is passed over, as no
    /// mode at all.
    pub fn modes_hz(&self) -> Vec<f32> {
        let mut modes_hz = Vec::new();
        let section = match member(&self.top, "stand") {
            Some(Json::Object(section)) => section,
            _ => return modes_hz,
        };
        let items = match member(section, "modes_hz") {
            Some(Json::Array(items)) => items,
            _ => return modes_hz,
        };
        for item in items {
            if let Json::Number(text) = item {
                if let Some(mode_hz) = finite_number(text) {
                    modes_hz.push(mode_hz);
                }
            }
        }
        modes_hz
    }

    /// **The I2S bus of each position**, [`Position::ALL`]'s order, from
    /// `microphone_buses`: its three members set, each 0 to 2, all different
    /// (crates/experiment's members.rs). `Err` says why not, for the warning
    /// that the fixed buses are in use instead.
    pub fn microphone_buses(&self) -> Result<[usize; 3], String> {
        let mut stored: [Option<String>; 3] = [None, None, None];
        for (index, position) in Position::ALL.iter().enumerate() {
            stored[index] = self.stored_text(&format!("microphone_buses.{}", position.word()));
        }
        let lent = [lent(&stored[0]), lent(&stored[1]), lent(&stored[2])];
        match members::microphone_buses(lent) {
            // `usize::from` widens a `u8` without a cast, as no value is lost.
            Ok(buses) => Ok([usize::from(buses[0]), usize::from(buses[1]), usize::from(buses[2])]),
            Err(why) => Err(why),
        }
    }

    /// **Each position's offset from the swap test**, in dB, [`Position::ALL`]'s
    /// order, from `calibration.microphone_offsets_db`: 0 dB where none is
    /// set; also 0 dB where the one set cannot be taken, with why at that
    /// position in the array beside, `None` at every other.
    pub fn microphone_offsets_db(&self) -> ([f32; 3], [Option<String>; 3]) {
        let mut offsets_db = [0.0f32; 3];
        let mut refusals: [Option<String>; 3] = [None, None, None];
        for (index, position) in Position::ALL.iter().enumerate() {
            let name = format!("calibration.microphone_offsets_db.{}", position.word());
            // None set: 0 dB, as before the swap test.
            let Some(text) = self.stored_text(&name) else {
                continue;
            };
            // The rule `config set` holds a typed offset to, so that a file
            // edited by hand is held to the same range.
            match members::check(&name, &text) {
                Ok(Value::Number(kept)) => match finite_number(&kept) {
                    Some(offset_db) => offsets_db[index] = offset_db,
                    None => refusals[index] = Some(format!("{name} is {kept}, not a number the board holds")),
                },
                // `-`, cleared: 0 dB.
                Ok(_) => {}
                Err(why) => refusals[index] = Some(why),
            }
        }
        (offsets_db, refusals)
    }

    /// **The room's temperature less the SHT45's**, in °C, from
    /// `calibration.room_temperature_offset_c`, by the three offsets' one rule
    /// ([`Config::temperature_offset_c`]).
    pub fn room_temperature_offset_c(&self) -> (f32, Option<String>) {
        self.temperature_offset_c(ROOM_TEMPERATURE_OFFSET)
    }

    /// **The room's temperature less the BMP280's own**, in °C, from
    /// `calibration.bmp280_temperature_offset_c`, by the same rule.
    pub fn bmp280_temperature_offset_c(&self) -> (f32, Option<String>) {
        self.temperature_offset_c(BMP280_TEMPERATURE_OFFSET)
    }

    /// **The room's temperature less the AHT20's own**, in °C, from
    /// `calibration.aht20_temperature_offset_c`, by the same rule.
    pub fn aht20_temperature_offset_c(&self) -> (f32, Option<String>) {
        self.temperature_offset_c(AHT20_TEMPERATURE_OFFSET)
    }

    /// **A room sensor's temperature offset**, in °C, from the member `name`,
    /// [`ROOM_TEMPERATURE_OFFSET`], [`BMP280_TEMPERATURE_OFFSET`] or
    /// [`AHT20_TEMPERATURE_OFFSET`], checked as `config set` checks it, -10
    /// to 10 °C, so that a file edited by hand is held to the same range: 0 °C
    /// where none is set; also 0 °C where the one set cannot be taken, with why
    /// beside it, for the `config` warning. Read as an `f32`, the board's
    /// readings' own type, so that a hundredth of a degree typed is a hundredth
    /// added. One rule for the three, so that they cannot come to differ.
    pub fn temperature_offset_c(&self, name: &str) -> (f32, Option<String>) {
        // None set: 0 °C, the part's own temperature, as before the offset.
        let Some(text) = self.stored_text(name) else {
            return (0.0, None);
        };
        match members::check(name, &text) {
            Ok(Value::Number(kept)) => match finite_number(&kept) {
                Some(offset_c) => (offset_c, None),
                None => (0.0, Some(format!("{name} is {kept}, not a number the board holds"))),
            },
            // `-`, cleared: 0 °C.
            Ok(_) => (0.0, None),
            Err(why) => (0.0, Some(why)),
        }
    }

    /// **The vibration sensor's axes in the stand's**, `stand.vibration_axes`,
    /// checked as `config set` checks them -- each axis once, a right-handed
    /// set -- and written without spaces, `-x,y,-z`. `Err` says why not, for
    /// the warning that the files are written in stand.md's axes instead.
    pub fn vibration_axes(&self) -> Result<String, String> {
        let name = "stand.vibration_axes";
        let Some(text) = self.stored_text(name) else {
            return Err(format!("{name} is not set"));
        };
        match members::check(name, &text) {
            Ok(Value::Text(axes)) => Ok(axes),
            Ok(_) => Err(format!("{name} is not set")),
            Err(why) => Err(why),
        }
    }

    /// **The six members the board reads itself, as it takes them from
    /// this file**: the readers above, each fallback put in its place -- the
    /// fixed buses, 0 dB, stand.md's axes, 0 °C for each room sensor's offset
    /// (crates/experiment's members.rs and axes.rs) -- with the words of why
    /// beside it. One rule for
    /// the console's copy, whose values the board records with, and for an
    /// experiment's own config.json, whose values Retry by id compares with
    /// those.
    pub fn taken(&self) -> Taken {
        let (buses, buses_refusal) = match self.microphone_buses() {
            Ok(buses) => (buses, None),
            Err(why) => (FIXED_BUSES, Some(why)),
        };
        let (offsets_db, offsets_refusals) = self.microphone_offsets_db();
        // The crate's check has held the text to the rule `parse` reads by,
        // axes.rs's one rule, so it answers; were it ever `None`, the fixed axes
        // would be used, and said.
        let (axes, axes_refusal) = match self.vibration_axes() {
            Ok(text) => match Axes::parse(&text) {
                Some(axes) => (axes, None),
                None => (FIXED_AXES, Some(format!("stand.vibration_axes is {text}, not axes the board reads"))),
            },
            Err(why) => (FIXED_AXES, Some(why)),
        };
        let (room_temperature_offset_c, room_temperature_offset_refusal) = self.room_temperature_offset_c();
        let (bmp280_temperature_offset_c, bmp280_temperature_offset_refusal) = self.bmp280_temperature_offset_c();
        let (aht20_temperature_offset_c, aht20_temperature_offset_refusal) = self.aht20_temperature_offset_c();
        Taken {
            buses,
            buses_refusal,
            offsets_db,
            offsets_refusals,
            axes,
            axes_refusal,
            room_temperature_offset_c,
            room_temperature_offset_refusal,
            bmp280_temperature_offset_c,
            bmp280_temperature_offset_refusal,
            aht20_temperature_offset_c,
            aht20_temperature_offset_refusal,
        }
    }

    /// **The ESC's settings**, `esc.settings`, as bring-up wrote them: today's
    /// conditions for the check, compared with those a base's config.json kept
    /// (sequencer.rs, `board`). Held to the rule `config set` holds a typed
    /// one to, as the crate's `check::base_conditions` holds a base's, so that
    /// a file edited by hand is read the same way on both sides, and no text a
    /// line cannot carry reaches the check's lines. `None` until the file
    /// holds such a text.
    pub fn esc_settings(&self) -> Option<String> {
        let name = "esc.settings";
        match self.at_path(name) {
            Some(Json::Text(text)) => match members::check(name, text) {
                Ok(Value::Text(settings)) => Some(settings),
                // `-`, cleared, or a text the rule refuses: none.
                _ => None,
            },
            _ => None,
        }
    }

    /// **A member's value as the `config` lines give it**, by its dotted name:
    /// as the file holds it -- a number's own text, a string's words, a list's
    /// items separated by commas, `[]` for an empty one, any other value as
    /// JSON on one line -- made one word for a line (crates/experiment's
    /// `line_value`: a space as `%20`); `-` for a member missing or null.
    pub fn member_text(&self, name: &str) -> String {
        let value = match self.at_path(name) {
            Some(value) => value,
            None => return members::CLEAR.to_string(),
        };
        let text = match value {
            Json::Null => return members::CLEAR.to_string(),
            Json::Number(text) | Json::Text(text) => text.clone(),
            Json::Array(items) if items.is_empty() => "[]".to_string(),
            Json::Array(items) => {
                let mut shown = Vec::new();
                for item in items {
                    shown.push(compact(item));
                }
                shown.join(",")
            }
            Json::Bool(_) | Json::Object(_) => compact(value),
        };
        members::line_value(&text)
    }

    /// **Set a member at its dotted path**, `calibration.averages_counts.pan`:
    /// each object on the way made where it is missing, at the end of the one
    /// it lies in -- `parameters` first, as `save` puts it -- the member put in
    /// its place when it is there, else at the end of its object; every other
    /// member kept, in the file's order. `Err` when something on the way is
    /// there but is not an object, which only a hand could have made: it is
    /// left as it is.
    pub fn set_member(&mut self, name: &str, value: &Value) -> Result<(), String> {
        let json = match value {
            Value::Null => Json::Null,
            Value::Number(text) => Json::Number(text.clone()),
            Value::Text(text) => Json::Text(text.clone()),
            Value::List(items) => {
                let mut array = Vec::new();
                for item in items {
                    array.push(Json::Number(item.clone()));
                }
                Json::Array(array)
            }
        };
        let parts: Vec<&str> = name.split('.').collect();
        // `split_last` answers the last part and a slice of the parts before it.
        let Some((last, path)) = parts.split_last() else {
            return Err(format!("{name} is no member's name"));
        };
        // The object the next part is looked for in: the file's top at first.
        // Each step borrows the inner object mutably out of the outer one, and
        // `members` takes that borrow over, so only one hand is ever on it.
        let mut members: &mut Vec<(String, Json)> = &mut self.top;
        let mut walked = String::new();
        for part in path {
            if !walked.is_empty() {
                walked.push('.');
            }
            walked.push_str(part);
            let place = match walked.as_str() {
                "parameters" => Place::First,
                _ => Place::Last,
            };
            members = match object_member(members, part, place) {
                Some(inner) => inner,
                None => {
                    return Err(format!(
                        "config.json's {walked} is not an object, so {name} cannot go in it: correct the file on a computer"
                    ));
                }
            };
        }
        match position(members, last) {
            Some(index) => members[index].1 = json,
            None => members.push((last.to_string(), json)),
        }
        Ok(())
    }

    /// **A member, by its dotted name**: each part a member of the object the
    /// part before it names; `None` when one is missing, or lies in something
    /// that is not an object.
    fn at_path(&self, name: &str) -> Option<&Json> {
        let parts: Vec<&str> = name.split('.').collect();
        let mut members: &[(String, Json)] = &self.top;
        for (index, part) in parts.iter().enumerate() {
            let Some(value) = member(members, part) else {
                return None;
            };
            if index + 1 == parts.len() {
                return Some(value);
            }
            members = match value {
                Json::Object(inner) => inner,
                _ => return None,
            };
        }
        None
    }

    /// **A member's value as a text `config set` would take**, for the readers
    /// above to hold it to the same rule: a number's own text, a string's;
    /// any other value as JSON on one line, which the rule then refuses by
    /// name; `None` for one missing or null.
    fn stored_text(&self, name: &str) -> Option<String> {
        match self.at_path(name) {
            None | Some(Json::Null) => None,
            Some(Json::Number(text)) | Some(Json::Text(text)) => Some(text.clone()),
            Some(other) => Some(compact(other)),
        }
    }

    /// A member of `parameters`.
    fn parameter(&self, name: &str) -> Option<&Json> {
        match member(&self.top, "parameters") {
            Some(Json::Object(section)) => member(section, name),
            _ => None,
        }
    }

    /// Put the values in use into `parameters`, and protocol.md's defaults
    /// where the file lacks them. A member that is there keeps its place; a
    /// new one goes after the one before it in [`KEPT`].
    fn merge(&mut self, parameters: &Parameters, kv_source: &str) {
        // `parameters` first, in a file that has none yet.
        if let Some(section) = object_member(&mut self.top, "parameters", Place::First) {
            let mut previous: Option<&str> = None;
            for name in KEPT {
                let value = match parameters.get(name) {
                    Some(text) => parameter_value(&text),
                    // Never: every kept name is one `get` knows.
                    None => Json::Null,
                };
                upsert(section, name, value, previous);
                previous = Some(name);
            }
            upsert(section, "kv_source", Json::Text(kv_source.to_string()), Some("kv"));
        }
        fill_defaults(&mut self.top);
    }

    /// **The device's keys as an experiment's config.json begins with them**
    /// (protocol.md, "config.json": "the same keys in the same format, with
    /// the values the experiment ran with"): this file -- the board's copy of
    /// the device's config.json, as read at boot or at a mount, and as `config
    /// set` and `save` last wrote it; for Retry by id, the experiment's own --
    /// with the parameters in use put into `parameters` and the defaults added
    /// where it lacks them, as a `save` would write it, and **the values the
    /// board used where it could not take the file's** ([`Config::record_taken`]),
    /// but as text, never on the device's file. Run on the card's thread, by
    /// the experiment's config.json job (crate::journal), which adds the
    /// experiment's own members to it.
    pub fn experiment_base(&self, parameters: &Parameters, kv_source: &str) -> String {
        // What the board takes from this file, asked before the defaults
        // below fill a member it lacks: a bus missing had the board on its
        // fixed buses, whatever default the copy then gains.
        let taken = self.taken();
        let mut copy = self.clone();
        copy.merge(parameters, kv_source);
        copy.record_taken(&taken);
        copy.render()
    }

    /// **An experiment's config.json, whole**: [`Config::experiment_base`], then
    /// the experiment's own members after the device's keys, each put in with
    /// the crate's `upsert`, so that a member of the device's file under one
    /// of their names is replaced in its place, never doubled (the crate's
    /// `experiment_members`). Run on the card's thread by Start's job and by
    /// each config.json write of the run (crate::journal); crates/firmware_host
    /// measures what it allocates (tests/start_memory.rs).
    pub fn experiment_text(&self, parameters: &Parameters, kv_source: &str, members: &json::ExperimentMembers) -> String {
        let base = self.experiment_base(parameters, kv_source);
        let mut top = match json::parse(&base) {
            Ok(json::Json::Object(top)) => top,
            // The device's text is the firmware's own writing: never anything else. Should it
            // be, the experiment's members stand alone.
            _ => Vec::new(),
        };
        // The base's text, parsed, is let go now rather than at the function's end: its 3 KB
        // are not held beside the members and the text rendered from them.
        drop(base);
        // Each member after the one before it: the first after the device's last.
        let mut previous: Option<String> = match top.last() {
            Some((key, _)) => Some(key.clone()),
            None => None,
        };
        for (key, value) in json::experiment_members(members) {
            json::upsert(&mut top, &key, value, previous.as_deref());
            previous = Some(key);
        }
        json::render(&top)
    }

    /// **The values the board used, put where it did not use the file's**
    /// ([`Config::taken`]), so that an experiment's config.json records what its
    /// recordings were made with: an offset it refused becomes `null`, the 0 dB
    /// it took off, which the analyzer reads as none set, and so does each room
    /// sensor's temperature offset it refused, the 0 °C it added; buses it could not
    /// take become the fixed buses it recorded on, all three; axes it could
    /// not take, stand.md's it wrote in. Every member it took stays as it is.
    /// A member that lies in something that is not an object, which only a
    /// hand could have made, cannot be set ([`Config::set_member`]): it stays
    /// as the file has it, as `merge` leaves it, so `let _` lets that `Err` go.
    fn record_taken(&mut self, taken: &Taken) {
        for (index, position) in Position::ALL.iter().enumerate() {
            if taken.offsets_refusals[index].is_some() {
                let name = format!("calibration.microphone_offsets_db.{}", position.word());
                let _ = self.set_member(&name, &Value::Null);
            }
        }
        if taken.buses_refusal.is_some() {
            for (index, position) in Position::ALL.iter().enumerate() {
                let name = format!("microphone_buses.{}", position.word());
                let _ = self.set_member(&name, &Value::Number(taken.buses[index].to_string()));
            }
        }
        if taken.axes_refusal.is_some() {
            let _ = self.set_member("stand.vibration_axes", &Value::Text(taken.axes.text()));
        }
        for (name, refusal) in taken.temperature_offset_refusals() {
            if refusal.is_some() {
                let _ = self.set_member(name, &Value::Null);
            }
        }
    }

    /// The file's text: two spaces an indent, LF line ends, plain ASCII, a
    /// newline at the end.
    fn render(&self) -> String {
        let mut out = String::new();
        write_object(&mut out, &self.top, 0);
        out.push('\n');
        out
    }
}

/// What [`save`] did.
pub struct Saved {
    /// The old file was not JSON: it was renamed config.json.bad, not lost,
    /// and the new file holds the parameters and the defaults alone.
    pub replaced_unreadable: bool,
    /// **The file as written**, for the board's copy (console.rs): the
    /// defaults a save adds are then the board's too.
    pub config: Config,
}

/// `save`: write the kept parameters in use into config.json, keeping every
/// other member the file holds. Runs on the card's thread.
///
/// **The file is read again here, not taken from boot**, so that a file edited
/// on a computer since, the card ejected and mounted again, keeps those edits,
/// and so does a `config set` queued before this save: **`kv_source` stays as
/// the file holds it** when it holds one, `kv_source` here -- the board's
/// copy's, taken when `save` was sent -- written only where the file has none,
/// so that a save sent before a `config set` of it had ended never puts the
/// old one back.
pub fn save(parameters: &Parameters, kv_source: &str) -> Result<Saved, String> {
    let config_path = path();
    // An earlier save that a power cut interrupted is finished first, so that
    // what it held is what this one keeps.
    finish_interrupted_write(&config_path)?;
    let mut replaced_unreadable = false;
    let mut config = match read_limited(&config_path) {
        Ok(bytes) => match Config::from_bytes(&bytes) {
            Ok(config) => config,
            Err(_) => {
                keep_aside(&config_path)?;
                replaced_unreadable = true;
                Config::empty()
            }
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Config::empty(),
        Err(error) => return Err(format!("{NAME} not read: {error}")),
    };
    let kv_source = match config.parameter("kv_source") {
        Some(Json::Text(text)) if is_word(text) => text.clone(),
        _ => kv_source.to_string(),
    };
    config.merge(parameters, &kv_source);
    let text = config.render();
    match write_atomically(&config_path, &text) {
        Ok(()) => Ok(Saved { replaced_unreadable, config }),
        Err(error) => Err(format!("{NAME} not written: {error}")),
    }
}

/// **`config set`'s write**: config.json read again, as [`save`] reads it, so
/// that a file edited on a computer since keeps those edits; the one member set
/// at its dotted path ([`Config::set_member`]); the file written whole, the old
/// one never half overwritten ([`write_atomically`]). Answers the file as
/// written, for the board's copy. Runs on the card's thread. **A file that is
/// not JSON is left alone**, refused: `save` is the one that sets an unreadable
/// file aside and writes a new one. `Err` holds the error's code and words.
pub fn write_member(name: &str, value: &Value) -> Result<Config, (&'static str, String)> {
    let config_path = path();
    // An earlier write that a power cut interrupted is finished first.
    if let Err(problem) = finish_interrupted_write(&config_path) {
        return Err(("card_error", problem));
    }
    let mut config = match read_limited(&config_path) {
        Ok(bytes) => match Config::from_bytes(&bytes) {
            Ok(config) => config,
            Err(why) => {
                return Err(("refused", format!("{NAME} is unreadable, {why}: Save writes a new one, this one kept as {NAME}.bad")));
            }
        },
        // No file yet: one is made, holding this member alone.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Config::empty(),
        Err(error) => return Err(("card_error", format!("{NAME} not read: {error}"))),
    };
    if let Err(why) = config.set_member(name, value) {
        return Err(("refused", why));
    }
    let text = config.render();
    // A file past the bound would be refused at the next boot as no
    // config.json: never written.
    if text.len() > LARGEST_FILE {
        return Err(("refused", format!("{NAME} would pass the {LARGEST_FILE} bytes a config.json may have")));
    }
    match write_atomically(&config_path, &text) {
        Ok(()) => Ok(config),
        Err(error) => Err(("card_error", format!("{NAME} not written: {error}"))),
    }
}

/// A text kept in an `Option`, lent: `Some` of a borrowed `&str` while there
/// is one, for the crate's rules, which read texts without owning them.
fn lent(text: &Option<String>) -> Option<&str> {
    match text {
        Some(text) => Some(text.as_str()),
        None => None,
    }
}

/// A file's bytes, at most one more than [`LARGEST_FILE`]: enough to tell a
/// file that is too large, without reading all of it. `take` wraps the file in
/// a reader that ends after that many bytes. Runs on the card's thread, for
/// the device's config.json and for an experiment's (sequencer.rs).
pub fn read_limited(file_path: &str) -> io::Result<Vec<u8>> {
    let file = File::open(file_path)?;
    let mut bytes = Vec::new();
    file.take(LARGEST_FILE as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// An unreadable file renamed `<name>.bad`, an older one of that name removed:
/// a save never destroys what it could not read.
fn keep_aside(file_path: &str) -> Result<(), String> {
    let bad_path = format!("{file_path}.bad");
    match fs::remove_file(&bad_path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{bad_path} not removed: {error}")),
    }
    match fs::rename(file_path, &bad_path) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("{file_path} not renamed {bad_path}: {error}")),
    }
}

// --- writing a file so that a power cut cannot spoil it ------------------------------------

/// Write `text` as the file at `file_path`, so that at every instant the card
/// holds either the old file whole or the new one whole: `<name>.new` written
/// and synced, the old file removed, `.new` renamed. Any JSON file of the
/// protocol's is written this way.
pub fn write_atomically(file_path: &str, text: &str) -> io::Result<()> {
    let new_path = format!("{file_path}.new");
    // The braces end the file's life, which closes it, before the rename.
    {
        let mut file = File::create(&new_path)?;
        file.write_all(text.as_bytes())?;
        // On the card, not only in FatFs's buffer, before the old one goes.
        file.sync_all()?;
    }
    match fs::remove_file(file_path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(&new_path, file_path)
}

/// At boot, and before a save: finish a [`write_atomically`] that a power cut
/// interrupted. A `.new` that is a whole JSON object was written and synced,
/// so it becomes the file, the old one removed if the cut came before that;
/// one that is not whole was cut short while being written, and goes, the old
/// file kept. Answers what was done, for an `event` line, or `None` when
/// nothing was pending.
pub fn finish_interrupted_write(file_path: &str) -> Result<Option<String>, String> {
    let new_path = format!("{file_path}.new");
    let pending = match read_limited(&new_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{new_path} not read: {error}")),
    };
    let old_there = match fs::metadata(file_path) {
        Ok(_) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(format!("{file_path} not looked up: {error}")),
    };
    // A JSON object parses only once its closing brace is there, which is
    // written last: a whole object means the whole file.
    let whole = match std::str::from_utf8(&pending) {
        Ok(text) => matches!(parse(text), Ok(Json::Object(_))),
        Err(_) => false,
    };
    if !whole {
        if let Err(error) = fs::remove_file(&new_path) {
            return Err(format!("{new_path}, cut short, not removed: {error}"));
        }
        let kept = match old_there {
            true => "the old file kept",
            false => "there was no old file",
        };
        return Ok(Some(format!("{new_path} was cut short by a power cut: removed, {kept}")));
    }
    if old_there {
        if let Err(error) = fs::remove_file(file_path) {
            return Err(format!("{file_path} not removed for its .new: {error}"));
        }
    }
    match fs::rename(&new_path, file_path) {
        Ok(()) => Ok(Some(format!("{new_path} was whole but not yet renamed when the power went: it is {file_path} now"))),
        Err(error) => Err(format!("{new_path} not renamed: {error}")),
    }
}

// --- what a save adds ------------------------------------------------------------------

/// Where [`object_member`] puts a member that is missing.
enum Place {
    First,
    Last,
}

/// The object member `key` of `members`, made empty in `place` when missing;
/// `None` when the member is there but is not an object, which is then left
/// as it is.
fn object_member<'a>(members: &'a mut Vec<(String, Json)>, key: &str, place: Place) -> Option<&'a mut Vec<(String, Json)>> {
    let index = match position(members, key) {
        Some(index) => index,
        None => {
            let entry = (key.to_string(), Json::Object(Vec::new()));
            match place {
                Place::First => {
                    members.insert(0, entry);
                    0
                }
                Place::Last => {
                    members.push(entry);
                    members.len() - 1
                }
            }
        }
    };
    match &mut members[index].1 {
        Json::Object(inner) => Some(inner),
        _ => None,
    }
}

/// Set a member: in its place when it is there, else right after the member
/// `after` (at the start for `None`, at the end when `after` is missing too).
fn upsert(members: &mut Vec<(String, Json)>, key: &str, value: Json, after: Option<&str>) {
    if let Some(index) = position(members, key) {
        members[index].1 = value;
        return;
    }
    let at = match after {
        None => 0,
        Some(previous) => match position(members, previous) {
            Some(index) => index + 1,
            None => members.len(),
        },
    };
    members.insert(at, (key.to_string(), value));
}

/// protocol.md's defaults for the sections it gives them, added only where a
/// member is missing: a value that is there, whatever it is, stays.
///
/// **The buses and the axes are the board's fallbacks**, [`FIXED_BUSES`] and
/// [`FIXED_AXES`], built from them rather than typed a second time: the file
/// a first `save` writes names the very buses and axes the board recorded
/// with while there was none, so it moves no microphone and turns no axis.
fn fill_defaults(top: &mut Vec<(String, Json)>) {
    // Each position's fixed bus under its name, `Position::ALL`'s order being
    // the fixed buses' own; `to_string` gives the bus's digits, which the
    // number keeps as its text.
    let mut buses = Vec::new();
    for (index, position) in Position::ALL.iter().enumerate() {
        buses.push((position.word(), number(&FIXED_BUSES[index].to_string())));
    }
    let mut charger = Vec::new();
    for setting in SETTINGS_V {
        charger.push((setting, number(CHARGER_CURRENT_MA)));
    }
    let sections = [
        // The I2S bus of each microphone's position: the fixed buses, as
        // pinmap.md wires the sockets.
        ("microphone_buses", buses),
        // The charger's current at each supply setting, in mA.
        ("charger_current_ma", charger),
        // The BMP280's pressure offset, 0 until checked against a weather
        // station, and the room's temperature less each room sensor's own --
        // the SHT45's, the BMP280's, the AHT20's -- each 0 until checked
        // against a reference thermometer: an experiment's config.json then
        // holds all four, and a file from before one reads it as 0 wherever it
        // is read.
        (
            "calibration",
            vec![
                ("room_pressure_offset_pa", number("0")),
                ("room_temperature_offset_c", number("0")),
                ("bmp280_temperature_offset_c", number("0")),
                ("aht20_temperature_offset_c", number("0")),
            ],
        ),
        // The wake probe's mouth from the axis and above the base, as stand.md
        // places it (tools/stand.py prints 102.0 mm), and the vibration
        // sensor's axes as stand.md mounts it, `-x,y,-z`.
        (
            "stand",
            vec![
                ("wake_radius_mm", number("15")),
                ("wake_height_mm", number("102")),
                ("vibration_axes", Json::Text(FIXED_AXES.text())),
            ],
        ),
    ];
    for (key, defaults) in sections {
        let Some(section) = object_member(top, key, Place::Last) else {
            continue;
        };
        for (name, value) in defaults {
            if position(section, name).is_none() {
                section.push((name.to_string(), value));
            }
        }
    }
}

/// A parameter's text from `get` as a JSON value: `-` (not set) as null, a
/// number as a number, anything else as a string.
fn parameter_value(text: &str) -> Json {
    if text == "-" {
        return Json::Null;
    }
    match is_number(text) {
        true => Json::Number(text.to_string()),
        false => Json::Text(text.to_string()),
    }
}

/// A number value from its text, for the defaults above.
fn number(text: &str) -> Json {
    Json::Number(text.to_string())
}

/// **A JSON number's text as an `f32`**, or `None` when it is out of
/// `f32`'s reach: `parse` reads `1e999` as infinity, which no measurement is.
fn finite_number(text: &str) -> Option<f32> {
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// One word of letters, digits and `-_.:+`: what `kv_source` may hold, as it
/// goes into lines (`get kv_source`), which cannot carry a space.
fn is_word(text: &str) -> bool {
    if text.is_empty() || text.len() > 64 {
        return false;
    }
    for character in text.chars() {
        let allowed = character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | ':' | '+');
        if !allowed {
            return false;
        }
    }
    true
}

/// A text fit for one console line: anything but printable ASCII becomes `?`,
/// so that nothing from the file can end or break a line.
fn printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            ' '..='~' => out.push(character),
            _ => out.push('?'),
        }
    }
    out
}

// --- JSON values ----------------------------------------------------------------------

/// A JSON value, kept exactly enough to write it back as it was.
#[derive(Clone, Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    /// A number, as its text in the file: never converted, so that it comes
    /// back byte for byte.
    Number(String),
    Text(String),
    Array(Vec<Json>),
    /// An object's members in the file's order: a list, not a map, so that a
    /// save keeps the order the file had.
    Object(Vec<(String, Json)>),
}

/// A member's value, by name.
fn member<'a>(members: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    for (name, value) in members {
        if name == key {
            return Some(value);
        }
    }
    None
}

/// A member's index, by name.
fn position(members: &[(String, Json)], key: &str) -> Option<usize> {
    for (index, (name, _)) in members.iter().enumerate() {
        if name == key {
            return Some(index);
        }
    }
    None
}

// --- reading JSON ---------------------------------------------------------------------

/// Read a whole text as one JSON value (RFC 8259), strictly: no comments, no
/// commas before a closing bracket. A mistake is answered with its line and
/// column, for whoever edits the file.
fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader { bytes: text.as_bytes(), at: 0, depth: 0, values: 0 };
    let value = reader.value()?;
    reader.skip_space();
    match reader.peek() {
        None => Ok(value),
        Some(_) => Err(reader.fail("more text after the value that should end the file")),
    }
}

/// Whether a text is one JSON number, such as `-12.5e3`.
fn is_number(text: &str) -> bool {
    let mut reader = Reader { bytes: text.as_bytes(), at: 0, depth: 0, values: 0 };
    match reader.number() {
        Ok(_) => reader.at == text.len(),
        Err(_) => false,
    }
}

/// The reader's place in the text. It works on bytes: every byte JSON's
/// grammar looks at is ASCII, and a byte of a character beyond ASCII is never
/// one of them in UTF-8, so such characters pass through strings untouched.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
    /// Values read so far, against [`MOST_VALUES`].
    values: usize,
}

impl Reader<'_> {
    /// The byte at the reader's place; `None` at the end of the text.
    fn peek(&self) -> Option<u8> {
        match self.bytes.get(self.at) {
            Some(byte) => Some(*byte),
            None => None,
        }
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.peek() {
            self.at += 1;
        }
    }

    /// A mistake at the reader's place, as "line 4, column 12: <what>".
    fn fail(&self, what: &str) -> String {
        let mut line = 1;
        let mut column = 1;
        let end = std::cmp::min(self.at, self.bytes.len());
        for &byte in &self.bytes[..end] {
            if byte == b'\n' {
                line += 1;
                column = 1;
            } else if byte & 0xC0 != 0x80 {
                // A UTF-8 character's later bytes are 10xxxxxx: only a
                // character's first byte moves the column.
                column += 1;
            }
        }
        format!("line {line}, column {column}: {what}")
    }

    fn value(&mut self) -> Result<Json, String> {
        self.values += 1;
        if self.values > MOST_VALUES {
            return Err(self.fail("too many values for a config.json"));
        }
        self.skip_space();
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.fail("expected a value")),
            None => Err(self.fail("the text ends where a value was expected")),
        }
    }

    /// One level deeper, refused past [`DEEPEST`].
    fn enter(&mut self) -> Result<(), String> {
        self.depth += 1;
        match self.depth > DEEPEST {
            true => Err(self.fail("nested too deeply for a config.json")),
            false => Ok(()),
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.enter()?;
        // The `{`.
        self.at += 1;
        let mut members: Vec<(String, Json)> = Vec::new();
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            self.depth -= 1;
            return Ok(Json::Object(members));
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(self.fail("expected a member's name in double quotes"));
            }
            let key = self.string()?;
            self.skip_space();
            if self.peek() != Some(b':') {
                return Err(self.fail("expected ':' after a member's name"));
            }
            self.at += 1;
            let value = self.value()?;
            // A name given twice: the last value counts, in the first one's
            // place, as most JSON readers do.
            match position(&members, &key) {
                Some(index) => members[index].1 = value,
                None => members.push((key, value)),
            }
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or '}' after a member")),
            }
        }
        self.depth -= 1;
        Ok(Json::Object(members))
    }

    fn array(&mut self) -> Result<Json, String> {
        self.enter()?;
        // The `[`.
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            self.depth -= 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    break;
                }
                _ => return Err(self.fail("expected ',' or ']' after an item")),
            }
        }
        self.depth -= 1;
        Ok(Json::Array(items))
    }

    /// A string, its escapes decoded; the reader is on its opening quote.
    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut text: Vec<u8> = Vec::new();
        loop {
            let Some(byte) = self.peek() else {
                return Err(self.fail("a string runs to the end of the text"));
            };
            match byte {
                b'"' => {
                    self.at += 1;
                    break;
                }
                b'\\' => {
                    self.at += 1;
                    self.escape(&mut text)?;
                }
                0x00..=0x1F => return Err(self.fail("a control character in a string: write it as an escape, such as \\n")),
                _ => {
                    text.push(byte);
                    self.at += 1;
                }
            }
        }
        // Whole characters were copied, and escapes added as UTF-8, so this
        // holds; it is checked all the same rather than assumed.
        match String::from_utf8(text) {
            Ok(text) => Ok(text),
            Err(_) => Err(self.fail("a string that is not UTF-8")),
        }
    }

    /// The escape after a backslash, added to `text` as UTF-8.
    fn escape(&mut self, text: &mut Vec<u8>) -> Result<(), String> {
        let Some(byte) = self.peek() else {
            return Err(self.fail("the text ends inside an escape"));
        };
        self.at += 1;
        let character = match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => self.unicode_escape()?,
            _ => return Err(self.fail("an unknown escape: \\\" \\\\ \\/ \\b \\f \\n \\r \\t or \\u and four digits")),
        };
        // A char is up to four bytes in UTF-8; `encode_utf8` writes them into
        // the array and answers the part used.
        let mut buffer = [0u8; 4];
        text.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
        Ok(())
    }

    /// `\uXXXX`, or a pair of them for a character beyond the first 65,536
    /// (UTF-16's surrogates, as JSON writes them).
    fn unicode_escape(&mut self) -> Result<char, String> {
        let first = self.hex4()?;
        let code = match first {
            0xD800..=0xDBFF => {
                if self.peek() != Some(b'\\') || self.bytes.get(self.at + 1) != Some(&b'u') {
                    return Err(self.fail("half of a surrogate pair"));
                }
                self.at += 2;
                let second = self.hex4()?;
                if !(0xDC00..=0xDFFF).contains(&second) {
                    return Err(self.fail("half of a surrogate pair"));
                }
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
            }
            0xDC00..=0xDFFF => return Err(self.fail("half of a surrogate pair")),
            other => other,
        };
        match char::from_u32(code) {
            Some(character) => Ok(character),
            None => Err(self.fail("not a character")),
        }
    }

    /// Four hexadecimal digits.
    fn hex4(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(byte @ b'0'..=b'9') => byte - b'0',
                Some(byte @ b'a'..=b'f') => byte - b'a' + 10,
                Some(byte @ b'A'..=b'F') => byte - b'A' + 10,
                _ => return Err(self.fail("expected four hexadecimal digits after \\u")),
            };
            value = value * 16 + digit as u32;
            self.at += 1;
        }
        Ok(value)
    }

    /// A number, kept as its text: `-`, then `0` or digits not starting with
    /// 0, then a fraction and an exponent, each optional.
    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => self.digits(),
            _ => return Err(self.fail("expected a digit")),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.fail("expected a digit after the decimal point"));
            }
            self.digits();
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.fail("expected a digit in the exponent"));
            }
            self.digits();
        }
        // Only ASCII was taken, so this is text.
        match std::str::from_utf8(&self.bytes[start..self.at]) {
            Ok(text) => Ok(Json::Number(text.to_string())),
            Err(_) => Err(self.fail("not a number")),
        }
    }

    fn digits(&mut self) {
        while let Some(b'0'..=b'9') = self.peek() {
            self.at += 1;
        }
    }

    /// `true`, `false` or `null`.
    fn literal(&mut self, word: &str, value: Json) -> Result<Json, String> {
        match self.bytes[self.at..].starts_with(word.as_bytes()) {
            true => {
                self.at += word.len();
                Ok(value)
            }
            false => Err(self.fail("expected a value")),
        }
    }
}

// --- writing JSON ---------------------------------------------------------------------

/// Write a value at an indent of `depth` levels.
fn write_value(out: &mut String, value: &Json, depth: usize) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Number(text) => out.push_str(text),
        Json::Text(text) => write_text(out, text),
        Json::Array(items) => write_array(out, items, depth),
        Json::Object(members) => write_object(out, members, depth),
    }
}

/// An object: on one line when every member is a plain value and the line
/// stays within [`LINE_WIDTH`], as `{"top": 1, "plane": 0, "bottom": 2}`;
/// else one member to a line.
fn write_object(out: &mut String, members: &[(String, Json)], depth: usize) {
    if members.is_empty() {
        out.push_str("{}");
        return;
    }
    let all_plain = members.iter().all(|(_, value)| is_plain(value));
    if all_plain {
        let mut inline = String::new();
        write_compact_object(&mut inline, members);
        if column(out) + inline.len() <= LINE_WIDTH {
            out.push_str(&inline);
            return;
        }
    }
    out.push_str("{\n");
    for (index, (key, value)) in members.iter().enumerate() {
        indent(out, depth + 1);
        write_text(out, key);
        out.push_str(": ");
        write_value(out, value, depth + 1);
        if index + 1 < members.len() {
            out.push(',');
        }
        out.push('\n');
    }
    indent(out, depth);
    out.push('}');
}

/// A list, as an object: one line when it fits, else one item to a line.
fn write_array(out: &mut String, items: &[Json], depth: usize) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    let all_plain = items.iter().all(is_plain);
    if all_plain {
        let mut inline = String::new();
        write_compact_array(&mut inline, items);
        if column(out) + inline.len() <= LINE_WIDTH {
            out.push_str(&inline);
            return;
        }
    }
    out.push_str("[\n");
    for (index, item) in items.iter().enumerate() {
        indent(out, depth + 1);
        write_value(out, item, depth + 1);
        if index + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    indent(out, depth);
    out.push(']');
}

/// Null, a boolean, a number, a string, `[]` or `{}`: what an object or a list
/// on one line holds.
fn is_plain(value: &Json) -> bool {
    match value {
        Json::Null | Json::Bool(_) | Json::Number(_) | Json::Text(_) => true,
        Json::Array(items) => items.is_empty(),
        Json::Object(members) => members.is_empty(),
    }
}

/// Any value on one line, for an object or a list that fits, and for the
/// warnings, which quote a member's value.
fn compact(value: &Json) -> String {
    let mut out = String::new();
    write_compact(&mut out, value);
    out
}

fn write_compact(out: &mut String, value: &Json) {
    match value {
        Json::Array(items) => write_compact_array(out, items),
        Json::Object(members) => write_compact_object(out, members),
        plain => write_value(out, plain, 0),
    }
}

fn write_compact_object(out: &mut String, members: &[(String, Json)]) {
    out.push('{');
    for (index, (key, value)) in members.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_text(out, key);
        out.push_str(": ");
        write_compact(out, value);
    }
    out.push('}');
}

fn write_compact_array(out: &mut String, items: &[Json]) {
    out.push('[');
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_compact(out, item);
    }
    out.push(']');
}

/// A text as a JSON string, in double quotes, kept to plain ASCII as
/// protocol.md's files are: every other character, and every control
/// character, as an escape.
fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ' '..='~' => out.push(character),
            other => {
                // JSON's \u takes UTF-16 units: one for most characters, a
                // surrogate pair for the rest.
                let mut units = [0u16; 2];
                for unit in other.encode_utf16(&mut units) {
                    // `write!` into a String cannot fail: its Result is empty.
                    let _ = write!(out, "\\u{:04x}", *unit);
                }
            }
        }
    }
    out.push('"');
}

/// A name in double quotes, escaped, for a warning.
fn quoted(text: &str) -> String {
    let mut out = String::new();
    write_text(&mut out, text);
    out
}

/// The column the text ends at: how far its last line runs.
fn column(out: &str) -> usize {
    match out.rfind('\n') {
        Some(at) => out.len() - at - 1,
        None => out.len(),
    }
}

/// Two spaces an indent level.
fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}
