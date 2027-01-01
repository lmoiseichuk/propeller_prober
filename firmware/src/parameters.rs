//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The parameters of doc/protocol.md, "Parameters": their defaults, their
//! ranges, which change only while the ESC is disarmed, and how `get` and
//! `set` name them. The kept ones ([`crate::config::KEPT`]) load from the
//! card's config.json at boot, and `save` writes them there.

use experiment::draft::{DWELL_S, VIBRATION_FLOOR_G, VIBRATION_LIMIT_G, VIBRATION_PERCENT};
use experiment::VibrationLimits;

/// Why a `set` was refused: the error's code and its words.
pub type Refusal = (&'static str, String);

/// **What `set` takes for a parameter**: the one place its range is written, read by `set`
/// itself and shown by `parameters` (protocol.md, "Parameters").
#[derive(Clone, Copy)]
pub enum Takes {
    /// A whole number from the first to the second.
    Whole(u32, u32),
    /// A number from the first to the second.
    Real(f32, f32),
    /// One of a few words or numbers, as the text says them: `300|600`.
    Choice(&'static str),
    /// The microphones' positions, separated by commas.
    Positions,
    /// Set by the board, never by `set`.
    Board,
}

/// One parameter's rule.
pub struct Rule {
    pub name: &'static str,
    pub takes: Takes,
    /// It changes only while the ESC is disarmed (protocol.md marks it "disarmed").
    pub disarmed: bool,
    /// **What it does, in plain words**, for the settings page's help: printable ASCII and no
    /// `=`, as it goes last in a line, as its `text` (protocol.md, "Lines").
    pub about: &'static str,
}

/// **Every parameter, in protocol.md's order**: what `set` takes, whether it waits for the ESC
/// to be disarmed, and what it does.
pub const RULES: &[Rule] = &[
    Rule {
        name: "pole_pairs",
        takes: Takes::Whole(1, 50),
        disarmed: true,
        about: "The motor's pairs of magnet poles: the ESC reports electrical turns, and this divides them into the propeller's RPM. Counted at bring-up; the motor does not turn until it is set.",
    },
    Rule {
        name: "shunt_milliohm",
        takes: Takes::Real(0.1, 1000.0),
        disarmed: true,
        about: "The INA226 module's current-sense resistor in milliohms: 10 for the R010 it comes with. Change it only if that resistor is replaced.",
    },
    Rule {
        name: "speed_cap_rpm",
        takes: Takes::Whole(0, 100_000),
        disarmed: true,
        about: "The highest speed a target may ask for; 5 % above it for 100 ms stops the motor. An experiment sets it to its top x 1.03 while it runs, then puts it back; 0 refuses every target.",
    },
    Rule {
        name: "throttle_max",
        takes: Takes::Board,
        disarmed: false,
        about: "The speed loop's highest throttle, out of 1999, worked out by the board from the supply's voltage at every arm and every power reading. Not set by hand.",
    },
    Rule {
        name: "throttle_margin",
        takes: Takes::Real(0.5, 2.0),
        disarmed: true,
        about: "Room for the voltage the load costs: the throttle ceiling allows the throttle that would turn the motor unloaded at the speed cap times this. Too low and a loaded propeller cannot reach its top.",
    },
    Rule {
        name: "throttle_manual_max",
        takes: Takes::Whole(0, 1999),
        disarmed: false,
        about: "The highest throttle the USB console's manual throttle command may give, out of 1999: 200 is about 10 %.",
    },
    Rule {
        name: "feed_forward",
        takes: Takes::Board,
        disarmed: false,
        about: "The speed loop's first guess of the throttle per RPM, worked out at every arm from kv and the supply's voltage. Not set by hand.",
    },
    Rule {
        name: "kp",
        takes: Takes::Real(0.0, 10.0),
        disarmed: false,
        about: "The speed loop's proportional gain: how strongly the throttle answers the speed error of the moment. Tuned at bring-up.",
    },
    Rule {
        name: "ki",
        takes: Takes::Real(0.0, 100.0),
        disarmed: false,
        about: "The speed loop's integral gain: how quickly it removes a speed error that lasts, held while the throttle sits at a limit. Tuned at bring-up.",
    },
    Rule {
        name: "ramp_up_rpm_per_s",
        takes: Takes::Real(10.0, 100_000.0),
        disarmed: false,
        about: "How fast the target climbs to the next point, in RPM per second.",
    },
    Rule {
        name: "ramp_down_rpm_per_s",
        takes: Takes::Real(10.0, 100_000.0),
        disarmed: false,
        about: "How fast the target comes down, in RPM per second: gently, so that no braking energy flows back into the charger.",
    },
    Rule {
        name: "arm_ms",
        takes: Takes::Whole(100, 10_000),
        disarmed: true,
        about: "How long the ESC is sent zero throttle before it counts as armed, in milliseconds.",
    },
    Rule {
        name: "dshot_rate",
        takes: Takes::Choice("300|600"),
        disarmed: true,
        about: "The speed of the DShot signal to the ESC: DShot300 or DShot600.",
    },
    Rule {
        name: "dshot_frames_per_s",
        takes: Takes::Whole(500, 4000),
        disarmed: true,
        about: "How many DShot frames go to the ESC each second; each one also brings its speed back.",
    },
    Rule {
        name: "cell_rating_g",
        takes: Takes::Real(1.0, 100_000.0),
        disarmed: true,
        about: "The load cell's rated load in grams: the range rule and the force stop are shares of it. Changing it clears the calibration, as a new cell needs one.",
    },
    Rule {
        name: "counts_per_gram",
        takes: Takes::Real(-1.0e7, 1.0e7),
        disarmed: true,
        about: "The load cell's reading per gram of downward load, signed. Set by the calibration.",
    },
    Rule {
        name: "empty_counts",
        takes: Takes::Real(-1.0e8, 1.0e8),
        disarmed: true,
        about: "The load cell's reading with nothing on its free end. Set by the calibration.",
    },
    Rule {
        name: "moving_mass_g",
        takes: Takes::Real(0.0, 10_000.0),
        disarmed: true,
        about: "What the cell carries without a propeller, in grams: the motor, its holder and the vibration sensor. Set by the calibration; whatever the cell weighs above it is the propeller.",
    },
    Rule {
        name: "range_percent",
        takes: Takes::Real(1.0, 100.0),
        disarmed: false,
        about: "The range rule: once the cell's net load passes this share of its rating, the up leg turns and the sweep comes down.",
    },
    Rule {
        name: "force_limit_percent",
        takes: Takes::Real(1.0, 200.0),
        disarmed: false,
        about: "The force stop: past this share of the cell's rating the motor stops, to spare the cell.",
    },
    Rule {
        name: "power_soft_percent",
        takes: Takes::Real(1.0, 100.0),
        disarmed: false,
        about: "The soft power limit, as a share of the charger's power: once a point's mean power passes it, the up leg turns. Held under 90 % of the hard limit.",
    },
    Rule {
        name: "power_hard_limit_w",
        takes: Takes::Real(1.0, 200.0),
        disarmed: false,
        about: "The hard power limit in watts, the motor's maximum: above it for 200 ms the motor stops.",
    },
    Rule {
        name: "supply_max_mv",
        takes: Takes::Whole(1000, 25_000),
        disarmed: false,
        about: "The highest supply voltage allowed, in millivolts; above it the motor stops. Set by the board at every arm from the voltage at rest then: 5 % above it, at least 500 mV, rounded up to 100 mV.",
    },
    Rule {
        name: "supply_min_mv",
        takes: Takes::Board,
        disarmed: false,
        about: "The lower stop at no current, in millivolts, worked out by the board at every arm: the voltage at rest then less 500 mV, rounded down to 100 mV. While the throttle is up the motor stops below the voltage at rest less 500 mV and 0.54 ohm x each INA226 reading's own current. Shown, not set by hand.",
    },
    Rule {
        name: "current_max_ma",
        takes: Takes::Whole(100, 10_000),
        disarmed: false,
        about: "The highest current allowed, in milliamps; above it for 200 ms the motor stops. Set by the board at every arm from the charger's current.",
    },
    Rule {
        name: "charger_current_ma",
        takes: Takes::Whole(500, 10_000),
        disarmed: false,
        about: "The charger's current at the voltage in use, from its label, in milliamps. The current limit and the soft power limit follow it.",
    },
    Rule {
        name: "heartbeat_usb_ms",
        takes: Takes::Whole(100, 10_000),
        disarmed: false,
        about: "Under manual control, how long the USB console may stay silent before the motor stops, in milliseconds.",
    },
    Rule {
        name: "heartbeat_wifi_ms",
        takes: Takes::Whole(1000, 3000),
        disarmed: false,
        about: "How long a browser may miss the board's pings before it counts as lost, in milliseconds. In an experiment, losing the last client stops the motor.",
    },
    Rule {
        name: "telemetry_period_ms",
        takes: Takes::Whole(10, 50),
        disarmed: false,
        about: "How often a telemetry line goes out while the motor runs, in milliseconds.",
    },
    // 0 (a status line only when asked), or 100 to 10,000.
    Rule {
        name: "status_period_ms",
        takes: Takes::Choice("0|100-10000"),
        disarmed: false,
        about: "How often a status line goes out, in milliseconds; 0 sends one only when asked.",
    },
    Rule {
        name: "kv",
        takes: Takes::Real(10.0, 100_000.0),
        disarmed: false,
        about: "The motor's RPM per volt: its nominal figure until a baseline, a run with no propeller, measures it.",
    },
    // The dwell a new draft starts with: the draft's own range, 5 to 30 s (protocol.md, "Steps";
    // the microphones' buffers hold 30 s), read from the experiment crate so that it is written
    // once. `start()` and `end()` are `const fn`s, so a constant may call them, and `*` copies
    // the number out of the reference each answers.
    Rule {
        name: "dwell_s",
        takes: Takes::Whole(*DWELL_S.start(), *DWELL_S.end()),
        disarmed: false,
        about: "How long each point records, in seconds: the value a new experiment starts with.",
    },
    Rule {
        name: "microphones",
        takes: Takes::Positions,
        disarmed: false,
        about: "Which microphones record: top, plane and bottom, separated by commas.",
    },
    Rule {
        name: "watch_thrust_percent",
        takes: Takes::Real(0.0, 100.0),
        disarmed: false,
        about: "The watch on thrust: a sample this far from its point's median, twice running, stops the run; not used in a baseline. 0 turns it off.",
    },
    Rule {
        name: "watch_thrust_floor_g",
        takes: Takes::Real(0.0, 10.0),
        disarmed: false,
        about: "The watch on thrust's floor in grams: a sample must also be this far from its point's median, so that a dry run's thrust, the load cell's noise about 0 g, is not stopped on that noise. 0 leaves the percentage alone.",
    },
    Rule {
        name: "watch_power_percent",
        takes: Takes::Real(0.0, 100.0),
        disarmed: false,
        about: "The watch on power: a reading this far from its point's median, twice running, stops the run. 0 turns it off.",
    },
    Rule {
        name: "watch_power_floor_w",
        takes: Takes::Real(0.0, 10.0),
        disarmed: false,
        about: "The watch on power's floor in watts: a reading must also be this far from its point's median, so that the few watts of the motor alone are not stopped on the readings' scatter. 0 leaves the percentage alone; a floor near a point's whole power leaves it unwatched.",
    },
    Rule {
        name: "watch_sound_db",
        takes: Takes::Real(0.0, 60.0),
        disarmed: false,
        about: "The watch on sound: this many dB above a microphone's median, at two microphones, stops the run. 0 turns it off.",
    },
    Rule {
        name: "watch_sound_ms",
        takes: Takes::Whole(0, 10_000),
        disarmed: false,
        about: "How long the sound must stay above the watch's level before it stops the run, in milliseconds.",
    },
    Rule {
        name: "watch_speed_percent",
        takes: Takes::Real(0.0, 100.0),
        disarmed: false,
        about: "The watch on speed: this far from the target, and at least 150 RPM, stops the run. 0 turns it off.",
    },
    Rule {
        name: "watch_speed_ms",
        takes: Takes::Whole(0, 10_000),
        disarmed: false,
        about: "How long the speed must stay that far off before the watch stops the run, in milliseconds.",
    },
    // The vibration's three: the defaults a new experiment's draft starts from, which `experiment
    // set` changes for that experiment alone. Their ranges are the draft's, written once in the
    // experiment crate's draft.rs.
    Rule {
        name: "watch_vibration_percent",
        takes: Takes::Real(*VIBRATION_PERCENT.start(), *VIBRATION_PERCENT.end()),
        disarmed: false,
        about: "The watch on vibration: an axis's level over 50 ms this far above its point's median, in percent of it, for 0.5 s, stops the run; 100 is twice the median. 0 turns it off. A new experiment starts from it.",
    },
    Rule {
        name: "watch_vibration_floor_g",
        takes: Takes::Real(*VIBRATION_FLOOR_G.start(), *VIBRATION_FLOOR_G.end()),
        disarmed: false,
        about: "The watch on vibration's floor in g: the level must also be this far above its median, so that the motor alone's low speeds, 0.03 to 0.4 g, do not stop on a doubling of nothing. A new experiment starts from it.",
    },
    Rule {
        name: "vibration_limit_g",
        takes: Takes::Real(*VIBRATION_LIMIT_G.start(), *VIBRATION_LIMIT_G.end()),
        disarmed: false,
        about: "The vibration ceiling in g RMS: any axis above it over 0.5 s stops the motor wherever it turns, ramps included. The motor alone reached 5.6 g in the base of 2026-12-21, the standard propeller 12 g at a resonance and 14.5 g over a dwell. 0 turns it off, as 16 does, which no reading can pass. A new experiment starts from it.",
    },
];

/// **Every `about` can go last in a line as its `text`**: printable ASCII without `=`, checked
/// as the firmware compiles. A `const` item's value is worked out then, so a failed `assert!` in
/// it stops the build, as a test would, with no board needed; `while` because a `for` loop is
/// not allowed in a constant.
const _: () = {
    let mut rule = 0;
    while rule < RULES.len() {
        let bytes = RULES[rule].about.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let byte = bytes[index];
            assert!(byte >= b' ' && byte <= b'~' && byte != b'=', "an about text is printable ASCII without =");
            index += 1;
        }
        rule += 1;
    }
};

/// A parameter's rule, by its name.
pub fn rule(name: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.name == name)
}

impl Takes {
    /// The range as `parameters` shows it, one word: `1-50`, `300|600`, `top,plane,bottom`, or
    /// `-` for one the board sets.
    pub fn text(&self) -> String {
        match self {
            Takes::Whole(lowest, highest) => format!("{lowest}-{highest}"),
            Takes::Real(lowest, highest) => format!("{}-{}", number(*lowest, 3), number(*highest, 3)),
            Takes::Choice(words) => words.to_string(),
            Takes::Positions => "top,plane,bottom".to_string(),
            Takes::Board => "-".to_string(),
        }
    }
}

/// Every parameter, as its name says it.
#[derive(Clone)]
pub struct Parameters {
    pub pole_pairs: Option<u32>,
    pub shunt_milliohm: f32,
    pub speed_cap_rpm: u32,
    /// Set at arm and from each INA226 result, never by `set`.
    pub throttle_max: u32,
    pub throttle_margin: f32,
    pub throttle_manual_max: u32,
    /// Set at every arm to 1999 ÷ (kv × V).
    pub feed_forward: f32,
    pub kp: f32,
    pub ki: f32,
    pub ramp_up_rpm_per_s: f32,
    pub ramp_down_rpm_per_s: f32,
    pub arm_ms: u32,
    pub dshot_rate: u32,
    pub dshot_frames_per_s: u32,
    pub cell_rating_g: f32,
    pub counts_per_gram: Option<f32>,
    pub empty_counts: Option<f32>,
    pub moving_mass_g: Option<f32>,
    pub range_percent: f32,
    pub force_limit_percent: f32,
    pub power_soft_percent: f32,
    pub power_hard_limit_w: f32,
    pub supply_max_mv: u32,
    pub supply_min_mv: u32,
    pub current_max_ma: u32,
    /// The charger's current at the voltage in use, from its label: the
    /// device page's `charger_current_ma` (bringup.md, "Before the first run").
    pub charger_current_ma: u32,
    pub heartbeat_usb_ms: u32,
    pub heartbeat_wifi_ms: u32,
    pub telemetry_period_ms: u32,
    pub status_period_ms: u32,
    pub kv: f32,
    pub dwell_s: u32,
    pub microphones: String,
    pub watch_thrust_percent: f32,
    pub watch_thrust_floor_g: f32,
    pub watch_power_percent: f32,
    pub watch_power_floor_w: f32,
    pub watch_sound_db: f32,
    pub watch_sound_ms: u32,
    pub watch_speed_percent: f32,
    pub watch_speed_ms: u32,
    pub watch_vibration_percent: f32,
    pub watch_vibration_floor_g: f32,
    pub vibration_limit_g: f32,
}

impl Parameters {
    /// The defaults of protocol.md's table.
    pub fn new() -> Parameters {
        Parameters {
            pole_pairs: None,
            shunt_milliohm: 10.0,
            speed_cap_rpm: 0,
            throttle_max: 1999,
            throttle_margin: 1.2,
            throttle_manual_max: 200,
            feed_forward: 0.0,
            kp: 0.05,
            ki: 0.5,
            ramp_up_rpm_per_s: 2000.0,
            ramp_down_rpm_per_s: 1000.0,
            arm_ms: 1500,
            dshot_rate: 600,
            dshot_frames_per_s: 1000,
            cell_rating_g: 100.0,
            counts_per_gram: None,
            empty_counts: None,
            moving_mass_g: None,
            range_percent: 90.0,
            force_limit_percent: 110.0,
            power_soft_percent: 75.0,
            power_hard_limit_w: 40.0,
            supply_max_mv: 10_000,
            supply_min_mv: 7_000,
            current_max_ma: 2_800,
            charger_current_ma: 3_000,
            heartbeat_usb_ms: 1000,
            heartbeat_wifi_ms: 3000,
            telemetry_period_ms: 50,
            status_period_ms: 500,
            kv: 2900.0,
            dwell_s: 10,
            microphones: "top,plane,bottom".to_string(),
            watch_thrust_percent: 15.0,
            watch_thrust_floor_g: 0.1,
            watch_power_percent: 12.0,
            watch_power_floor_w: 1.0,
            watch_sound_db: 10.0,
            watch_sound_ms: 200,
            watch_speed_percent: 5.0,
            watch_speed_ms: 50,
            // The experiment crate's defaults, the setup's: one place for the three numbers.
            watch_vibration_percent: VibrationLimits::default().watch_percent,
            watch_vibration_floor_g: VibrationLimits::default().watch_floor_g,
            vibration_limit_g: VibrationLimits::default().limit_g,
        }
    }

    /// **The vibration's three as a new draft takes them** (the experiment crate's
    /// `draft::new`), as it takes its dwell from `dwell_s`.
    pub fn vibration_limits(&self) -> VibrationLimits {
        VibrationLimits {
            watch_percent: self.watch_vibration_percent,
            watch_floor_g: self.watch_vibration_floor_g,
            limit_g: self.vibration_limit_g,
        }
    }

    /// A parameter's value as `get` shows it; `None` for a name that is not one.
    pub fn get(&self, name: &str) -> Option<String> {
        let shown = match name {
            "pole_pairs" => optional(self.pole_pairs.map(|value| value as f32), 0),
            "shunt_milliohm" => number(self.shunt_milliohm, 3),
            "speed_cap_rpm" => self.speed_cap_rpm.to_string(),
            "throttle_max" => self.throttle_max.to_string(),
            "throttle_margin" => number(self.throttle_margin, 3),
            "throttle_manual_max" => self.throttle_manual_max.to_string(),
            "feed_forward" => number(self.feed_forward, 5),
            "kp" => number(self.kp, 5),
            "ki" => number(self.ki, 5),
            "ramp_up_rpm_per_s" => number(self.ramp_up_rpm_per_s, 0),
            "ramp_down_rpm_per_s" => number(self.ramp_down_rpm_per_s, 0),
            "arm_ms" => self.arm_ms.to_string(),
            "dshot_rate" => self.dshot_rate.to_string(),
            "dshot_frames_per_s" => self.dshot_frames_per_s.to_string(),
            "cell_rating_g" => number(self.cell_rating_g, 1),
            "counts_per_gram" => optional(self.counts_per_gram, 4),
            "empty_counts" => optional(self.empty_counts, 1),
            "moving_mass_g" => optional(self.moving_mass_g, 2),
            "range_percent" => number(self.range_percent, 1),
            "force_limit_percent" => number(self.force_limit_percent, 1),
            "power_soft_percent" => number(self.power_soft_percent, 1),
            "power_hard_limit_w" => number(self.power_hard_limit_w, 1),
            "supply_max_mv" => self.supply_max_mv.to_string(),
            "supply_min_mv" => self.supply_min_mv.to_string(),
            "current_max_ma" => self.current_max_ma.to_string(),
            "charger_current_ma" => self.charger_current_ma.to_string(),
            "heartbeat_usb_ms" => self.heartbeat_usb_ms.to_string(),
            "heartbeat_wifi_ms" => self.heartbeat_wifi_ms.to_string(),
            "telemetry_period_ms" => self.telemetry_period_ms.to_string(),
            "status_period_ms" => self.status_period_ms.to_string(),
            "kv" => number(self.kv, 1),
            "dwell_s" => self.dwell_s.to_string(),
            "microphones" => self.microphones.clone(),
            "watch_thrust_percent" => number(self.watch_thrust_percent, 1),
            "watch_thrust_floor_g" => number(self.watch_thrust_floor_g, 3),
            "watch_power_percent" => number(self.watch_power_percent, 1),
            "watch_power_floor_w" => number(self.watch_power_floor_w, 2),
            "watch_sound_db" => number(self.watch_sound_db, 1),
            "watch_sound_ms" => self.watch_sound_ms.to_string(),
            "watch_speed_percent" => number(self.watch_speed_percent, 1),
            "watch_speed_ms" => self.watch_speed_ms.to_string(),
            "watch_vibration_percent" => number(self.watch_vibration_percent, 1),
            "watch_vibration_floor_g" => number(self.watch_vibration_floor_g, 2),
            "vibration_limit_g" => number(self.vibration_limit_g, 2),
            _ => return None,
        };
        Some(shown)
    }

    /// Set one parameter from its text. `armed` refuses the ones that change
    /// only while the ESC is disarmed. Nothing changes on a refusal.
    pub fn set(&mut self, name: &str, text: &str, armed: bool) -> Result<(), Refusal> {
        let Some(rule) = rule(name) else {
            return Err(("bad_argument", format!("no parameter {name}")));
        };
        if rule.disarmed && armed {
            return Err(("armed", format!("{name} changes only while the ESC is disarmed")));
        }
        // The plain ranges, as RULES gives them: these two closures read this
        // parameter's bounds from its rule and hand them to `whole` and
        // `real`. A closure captures `rule` and `name` from here, so each
        // arm below names only its text.
        let take_whole = |text: &str| -> Result<u32, Refusal> {
            match rule.takes {
                Takes::Whole(lowest, highest) => whole(text, lowest, highest),
                _ => Err(bad(name, &rule.takes.text())),
            }
        };
        let take_real = |text: &str| -> Result<f32, Refusal> {
            match rule.takes {
                Takes::Real(lowest, highest) => real(text, lowest, highest),
                _ => Err(bad(name, &rule.takes.text())),
            }
        };
        match name {
            "pole_pairs" => self.pole_pairs = Some(take_whole(text)?),
            "shunt_milliohm" => self.shunt_milliohm = take_real(text)?,
            "speed_cap_rpm" => self.speed_cap_rpm = take_whole(text)?,
            "throttle_margin" => self.throttle_margin = take_real(text)?,
            "throttle_manual_max" => self.throttle_manual_max = take_whole(text)?,
            "kp" => self.kp = take_real(text)?,
            "ki" => self.ki = take_real(text)?,
            "ramp_up_rpm_per_s" => self.ramp_up_rpm_per_s = take_real(text)?,
            "ramp_down_rpm_per_s" => self.ramp_down_rpm_per_s = take_real(text)?,
            "arm_ms" => self.arm_ms = take_whole(text)?,
            "dshot_rate" => {
                self.dshot_rate = match text.parse::<u32>() {
                    Ok(rate @ (300 | 600)) => rate,
                    _ => return Err(bad(name, "300 or 600")),
                }
            }
            "dshot_frames_per_s" => self.dshot_frames_per_s = take_whole(text)?,
            "cell_rating_g" => {
                let rating = take_real(text)?;
                // A new cell needs a new calibration (protocol.md): cleared by a change only,
                // so that setting the rating already in use, as a page's form may, keeps it.
                if rating != self.cell_rating_g {
                    self.counts_per_gram = None;
                    self.empty_counts = None;
                    self.moving_mass_g = None;
                }
                self.cell_rating_g = rating;
            }
            "counts_per_gram" => self.counts_per_gram = Some(take_real(text)?),
            "empty_counts" => self.empty_counts = Some(take_real(text)?),
            "moving_mass_g" => self.moving_mass_g = Some(take_real(text)?),
            "range_percent" => self.range_percent = take_real(text)?,
            "force_limit_percent" => self.force_limit_percent = take_real(text)?,
            "power_soft_percent" => self.power_soft_percent = take_real(text)?,
            "power_hard_limit_w" => self.power_hard_limit_w = take_real(text)?,
            "supply_max_mv" => self.supply_max_mv = take_whole(text)?,
            "current_max_ma" => self.current_max_ma = take_whole(text)?,
            "charger_current_ma" => self.charger_current_ma = take_whole(text)?,
            "heartbeat_usb_ms" => self.heartbeat_usb_ms = take_whole(text)?,
            "heartbeat_wifi_ms" => self.heartbeat_wifi_ms = take_whole(text)?,
            "telemetry_period_ms" => self.telemetry_period_ms = take_whole(text)?,
            "status_period_ms" => {
                self.status_period_ms = match text.parse::<u32>() {
                    Ok(period @ (0 | 100..=10_000)) => period,
                    _ => return Err(bad(name, "0, or 100 to 10000")),
                }
            }
            "kv" => self.kv = take_real(text)?,
            "dwell_s" => self.dwell_s = take_whole(text)?,
            "microphones" => {
                let known = text.split(',').all(|position| matches!(position, "top" | "plane" | "bottom"));
                match known && !text.is_empty() {
                    true => self.microphones = text.to_string(),
                    false => return Err(bad(name, "top, plane or bottom, separated by commas")),
                }
            }
            "watch_thrust_percent" => self.watch_thrust_percent = take_real(text)?,
            "watch_thrust_floor_g" => self.watch_thrust_floor_g = take_real(text)?,
            "watch_power_percent" => self.watch_power_percent = take_real(text)?,
            "watch_power_floor_w" => self.watch_power_floor_w = take_real(text)?,
            "watch_sound_db" => self.watch_sound_db = take_real(text)?,
            "watch_sound_ms" => self.watch_sound_ms = take_whole(text)?,
            "watch_speed_percent" => self.watch_speed_percent = take_real(text)?,
            "watch_speed_ms" => self.watch_speed_ms = take_whole(text)?,
            "watch_vibration_percent" => self.watch_vibration_percent = take_real(text)?,
            "watch_vibration_floor_g" => self.watch_vibration_floor_g = take_real(text)?,
            "vibration_limit_g" => self.vibration_limit_g = take_real(text)?,
            "throttle_max" | "feed_forward" | "supply_min_mv" => {
                return Err(("bad_argument", format!("{name} is set by the board, at arm")));
            }
            _ => return Err(("bad_argument", format!("no parameter {name}"))),
        }
        Ok(())
    }
}

/// A whole number in a range.
fn whole(text: &str, lowest: u32, highest: u32) -> Result<u32, Refusal> {
    match text.parse::<u32>() {
        Ok(value) if (lowest..=highest).contains(&value) => Ok(value),
        _ => Err(("bad_argument", format!("{text} is not a whole number from {lowest} to {highest}"))),
    }
}

/// A number in a range.
fn real(text: &str, lowest: f32, highest: f32) -> Result<f32, Refusal> {
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() && (lowest..=highest).contains(&value) => Ok(value),
        _ => Err(("bad_argument", format!("{text} is not a number from {lowest} to {highest}"))),
    }
}

fn bad(name: &str, wanted: &str) -> Refusal {
    ("bad_argument", format!("{name} takes {wanted}"))
}

/// A number with no more decimals than it needs, up to `decimals`.
fn number(value: f32, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => text,
    }
}

/// A number that may not be set yet: `-` until it is.
fn optional(value: Option<f32>, decimals: usize) -> String {
    match value {
        Some(value) => number(value, decimals),
        None => "-".to_string(),
    }
}
