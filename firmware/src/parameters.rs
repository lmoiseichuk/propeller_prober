//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The parameters of doc/protocol.md, "Parameters": their defaults, their
//! ranges, which change only while the ESC is disarmed, and how `get` and
//! `set` name them. The kept ones ([`crate::config::KEPT`]) load from the
//! card's config.json at boot, and `save` writes them there.

/// Why a `set` was refused: the error's code and its words.
pub type Refusal = (&'static str, String);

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
        // The disarmed-only ones (protocol.md marks them "disarmed").
        let disarmed_only = matches!(
            name,
            "pole_pairs"
                | "shunt_milliohm"
                | "speed_cap_rpm"
                | "throttle_margin"
                | "arm_ms"
                | "dshot_rate"
                | "dshot_frames_per_s"
                | "cell_rating_g"
                | "counts_per_gram"
                | "empty_counts"
                | "moving_mass_g"
        );
        if disarmed_only && armed {
            return Err(("armed", format!("{name} changes only while the ESC is disarmed")));
        }
        match name {
            "pole_pairs" => self.pole_pairs = Some(whole(text, 1, 50)?),
            "shunt_milliohm" => self.shunt_milliohm = real(text, 0.1, 1000.0)?,
            "speed_cap_rpm" => self.speed_cap_rpm = whole(text, 0, 100_000)?,
            "throttle_margin" => self.throttle_margin = real(text, 0.5, 2.0)?,
            "throttle_manual_max" => self.throttle_manual_max = whole(text, 0, 1999)?,
            "kp" => self.kp = real(text, 0.0, 10.0)?,
            "ki" => self.ki = real(text, 0.0, 100.0)?,
            "ramp_up_rpm_per_s" => self.ramp_up_rpm_per_s = real(text, 10.0, 100_000.0)?,
            "ramp_down_rpm_per_s" => self.ramp_down_rpm_per_s = real(text, 10.0, 100_000.0)?,
            "arm_ms" => self.arm_ms = whole(text, 100, 10_000)?,
            "dshot_rate" => {
                self.dshot_rate = match whole(text, 300, 600)? {
                    rate @ (300 | 600) => rate,
                    _ => return Err(bad(name, "300 or 600")),
                }
            }
            "dshot_frames_per_s" => self.dshot_frames_per_s = whole(text, 500, 4000)?,
            "cell_rating_g" => {
                self.cell_rating_g = real(text, 1.0, 100_000.0)?;
                // A new cell needs a new calibration (protocol.md).
                self.counts_per_gram = None;
                self.empty_counts = None;
                self.moving_mass_g = None;
            }
            "counts_per_gram" => self.counts_per_gram = Some(real(text, -1.0e7, 1.0e7)?),
            "empty_counts" => self.empty_counts = Some(real(text, -1.0e8, 1.0e8)?),
            "moving_mass_g" => self.moving_mass_g = Some(real(text, 0.0, 10_000.0)?),
            "range_percent" => self.range_percent = real(text, 1.0, 100.0)?,
            "force_limit_percent" => self.force_limit_percent = real(text, 1.0, 200.0)?,
            "power_soft_percent" => self.power_soft_percent = real(text, 1.0, 100.0)?,
            "power_hard_limit_w" => self.power_hard_limit_w = real(text, 1.0, 200.0)?,
            "supply_max_mv" => self.supply_max_mv = whole(text, 1000, 25_000)?,
            "supply_min_mv" => self.supply_min_mv = whole(text, 0, 25_000)?,
            "current_max_ma" => self.current_max_ma = whole(text, 100, 10_000)?,
            "charger_current_ma" => self.charger_current_ma = whole(text, 500, 10_000)?,
            "heartbeat_usb_ms" => self.heartbeat_usb_ms = whole(text, 100, 10_000)?,
            "heartbeat_wifi_ms" => self.heartbeat_wifi_ms = whole(text, 1000, 3000)?,
            "telemetry_period_ms" => self.telemetry_period_ms = whole(text, 10, 50)?,
            "status_period_ms" => {
                self.status_period_ms = match whole(text, 0, 10_000)? {
                    period @ (0 | 100..=10_000) => period,
                    _ => return Err(bad(name, "0, or 100 to 10000")),
                }
            }
            "kv" => self.kv = real(text, 10.0, 100_000.0)?,
            "dwell_s" => self.dwell_s = whole(text, 1, 600)?,
            "microphones" => {
                let known = text.split(',').all(|position| matches!(position, "top" | "plane" | "bottom"));
                match known && !text.is_empty() {
                    true => self.microphones = text.to_string(),
                    false => return Err(bad(name, "top, plane or bottom, separated by commas")),
                }
            }
            "watch_thrust_percent" => self.watch_thrust_percent = real(text, 0.0, 100.0)?,
            "watch_power_percent" => self.watch_power_percent = real(text, 0.0, 100.0)?,
            "watch_sound_db" => self.watch_sound_db = real(text, 0.0, 60.0)?,
            "watch_sound_ms" => self.watch_sound_ms = whole(text, 0, 10_000)?,
            "watch_speed_percent" => self.watch_speed_percent = real(text, 0.0, 100.0)?,
            "watch_speed_ms" => self.watch_speed_ms = whole(text, 0, 10_000)?,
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
