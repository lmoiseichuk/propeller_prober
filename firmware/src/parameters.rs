//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The parameters of doc/protocol.md, "Parameters": their defaults, their
//! ranges, which change only while the ESC is disarmed, and how `get` and
//! `set` name them. The kept ones ([`crate::config::KEPT`]) load from the
//! card's config.json at boot, and `save` writes them there.

use experiment::draft::DWELL_S;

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
}

/// **Every parameter, in protocol.md's order**: what `set` takes and whether it waits for the
/// ESC to be disarmed.
pub const RULES: &[Rule] = &[
    Rule { name: "pole_pairs", takes: Takes::Whole(1, 50), disarmed: true },
    Rule { name: "shunt_milliohm", takes: Takes::Real(0.1, 1000.0), disarmed: true },
    Rule { name: "speed_cap_rpm", takes: Takes::Whole(0, 100_000), disarmed: true },
    Rule { name: "throttle_max", takes: Takes::Board, disarmed: false },
    Rule { name: "throttle_margin", takes: Takes::Real(0.5, 2.0), disarmed: true },
    Rule { name: "throttle_manual_max", takes: Takes::Whole(0, 1999), disarmed: false },
    Rule { name: "feed_forward", takes: Takes::Board, disarmed: false },
    Rule { name: "kp", takes: Takes::Real(0.0, 10.0), disarmed: false },
    Rule { name: "ki", takes: Takes::Real(0.0, 100.0), disarmed: false },
    Rule { name: "ramp_up_rpm_per_s", takes: Takes::Real(10.0, 100_000.0), disarmed: false },
    Rule { name: "ramp_down_rpm_per_s", takes: Takes::Real(10.0, 100_000.0), disarmed: false },
    Rule { name: "arm_ms", takes: Takes::Whole(100, 10_000), disarmed: true },
    Rule { name: "dshot_rate", takes: Takes::Choice("300|600"), disarmed: true },
    Rule { name: "dshot_frames_per_s", takes: Takes::Whole(500, 4000), disarmed: true },
    Rule { name: "cell_rating_g", takes: Takes::Real(1.0, 100_000.0), disarmed: true },
    Rule { name: "counts_per_gram", takes: Takes::Real(-1.0e7, 1.0e7), disarmed: true },
    Rule { name: "empty_counts", takes: Takes::Real(-1.0e8, 1.0e8), disarmed: true },
    Rule { name: "moving_mass_g", takes: Takes::Real(0.0, 10_000.0), disarmed: true },
    Rule { name: "range_percent", takes: Takes::Real(1.0, 100.0), disarmed: false },
    Rule { name: "force_limit_percent", takes: Takes::Real(1.0, 200.0), disarmed: false },
    Rule { name: "power_soft_percent", takes: Takes::Real(1.0, 100.0), disarmed: false },
    Rule { name: "power_hard_limit_w", takes: Takes::Real(1.0, 200.0), disarmed: false },
    Rule { name: "supply_max_mv", takes: Takes::Whole(1000, 25_000), disarmed: false },
    Rule { name: "supply_min_mv", takes: Takes::Whole(0, 25_000), disarmed: false },
    Rule { name: "current_max_ma", takes: Takes::Whole(100, 10_000), disarmed: false },
    Rule { name: "charger_current_ma", takes: Takes::Whole(500, 10_000), disarmed: false },
    Rule { name: "heartbeat_usb_ms", takes: Takes::Whole(100, 10_000), disarmed: false },
    Rule { name: "heartbeat_wifi_ms", takes: Takes::Whole(1000, 3000), disarmed: false },
    Rule { name: "telemetry_period_ms", takes: Takes::Whole(10, 50), disarmed: false },
    // 0 (a status line only when asked), or 100 to 10,000.
    Rule { name: "status_period_ms", takes: Takes::Choice("0|100-10000"), disarmed: false },
    Rule { name: "kv", takes: Takes::Real(10.0, 100_000.0), disarmed: false },
    // The dwell a new draft starts with: the draft's own range, 5 to 30 s (protocol.md, "Steps";
    // the microphones' buffers hold 30 s), read from the experiment crate so that it is written
    // once. `start()` and `end()` are `const fn`s, so a constant may call them, and `*` copies
    // the number out of the reference each answers.
    Rule { name: "dwell_s", takes: Takes::Whole(*DWELL_S.start(), *DWELL_S.end()), disarmed: false },
    Rule { name: "microphones", takes: Takes::Positions, disarmed: false },
    Rule { name: "watch_thrust_percent", takes: Takes::Real(0.0, 100.0), disarmed: false },
    Rule { name: "watch_power_percent", takes: Takes::Real(0.0, 100.0), disarmed: false },
    Rule { name: "watch_sound_db", takes: Takes::Real(0.0, 60.0), disarmed: false },
    Rule { name: "watch_sound_ms", takes: Takes::Whole(0, 10_000), disarmed: false },
    Rule { name: "watch_speed_percent", takes: Takes::Real(0.0, 100.0), disarmed: false },
    Rule { name: "watch_speed_ms", takes: Takes::Whole(0, 10_000), disarmed: false },
];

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
    pub watch_power_percent: f32,
    pub watch_sound_db: f32,
    pub watch_sound_ms: u32,
    pub watch_speed_percent: f32,
    pub watch_speed_ms: u32,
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
            watch_power_percent: 12.0,
            watch_sound_db: 10.0,
            watch_sound_ms: 200,
            watch_speed_percent: 5.0,
            watch_speed_ms: 50,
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
            "watch_power_percent" => number(self.watch_power_percent, 1),
            "watch_sound_db" => number(self.watch_sound_db, 1),
            "watch_sound_ms" => self.watch_sound_ms.to_string(),
            "watch_speed_percent" => number(self.watch_speed_percent, 1),
            "watch_speed_ms" => self.watch_speed_ms.to_string(),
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
            "supply_min_mv" => self.supply_min_mv = take_whole(text)?,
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
            "watch_power_percent" => self.watch_power_percent = take_real(text)?,
            "watch_sound_db" => self.watch_sound_db = take_real(text)?,
            "watch_sound_ms" => self.watch_sound_ms = take_whole(text)?,
            "watch_speed_percent" => self.watch_speed_percent = take_real(text)?,
            "watch_speed_ms" => self.watch_speed_ms = take_whole(text)?,
            "throttle_max" | "feed_forward" => {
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
