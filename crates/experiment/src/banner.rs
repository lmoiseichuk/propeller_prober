//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stopped page's sentence** (protocol.md, "A stop"), made once, here, and carried to every
//! client by `event kind=stopped` and to the screen's stopped page word for word, so that the page
//! and the screen cannot say it differently. protocol.md's own, for a stop by the watch:
//!
//! > Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, point 11.
//! > Unplug the charger to inspect the propeller.
//!
//! The first sentence says what stopped the run, by how much and where; the second what to do: an
//! inspection after any stop that needs one (protocol.md, "After a stop or a reset"), nothing
//! more after a client's own stop or a lost link; and for an order motor.rs refused inside a run,
//! which protocol.md does not cover and which asks for no inspection, what motor.rs answered:
//! an arming, the motor never having turned, or a speed, after which the frames were stopped.
//! Numbers as the documents write them: thousands separated by commas, a space before a unit and
//! a per cent sign.
//!
//! **Every sentence has the same four parts**, each from its own function: the cause, with the
//! stop's value (`cause`); the point's target, "at 13,000 RPM", where it belongs; where the run
//! was, "sweep 2, up leg, point 11", each part only when known; and the advice. A stop in the
//! silence, which has no sweep, says no more than its cause. **The vibration ceiling** says the
//! speed its own value gives, the motor's when it stopped, in place of the point's target: it
//! stops in a ramp too, on the way to a point whose target the motor had not reached.

use crate::supply::STAND_MAX_MV;
use crate::types::{Fired, Leg, Stop, StopReason, WaitReason, WatchRule};
use crate::vibration;

/// **What the sentence is made from.**
#[derive(Clone, Debug, PartialEq)]
pub struct BannerFacts {
    /// Why the run waits.
    pub why: WaitReason,
    /// The rule of the watch that fired, for a watch stop or `trip`: its excursion and how long
    /// it took.
    pub fired: Option<Fired>,
    /// The point's target when it stopped.
    pub target_rpm: Option<f32>,
    /// Where: each `None` outside a sweep, as in the silence.
    pub sweep: Option<u32>,
    pub leg: Option<Leg>,
    pub point: Option<u32>,
}

/// After a stop that needs an inspection (protocol.md, "A stop").
const INSPECT: &str = "Unplug the charger to inspect the propeller.";

/// After an arming that failed inside a run: the motor never turned.
const NOTHING_TURNED: &str = "Nothing turned, so no inspection is needed.";

/// After a speed refused inside a run: the frames were stopped, and nothing failed on the stand.
const FRAMES_STOPPED: &str =
    "The frames to the ESC were stopped; nothing failed on the stand, so no inspection is needed.";

/// **The banner.**
pub fn banner(facts: &BannerFacts) -> String {
    let mut sentence = String::new();
    let target_follows = match &facts.why {
        WaitReason::Stopped(stop) => {
            let (words, target_follows) = cause(stop, facts.fired.as_ref());
            sentence.push_str(&words);
            target_follows
        }
        WaitReason::NotArmed { code, .. } => {
            sentence.push_str("The ESC did not arm: ");
            sentence.push_str(&arming_answer(code));
            false
        }
        // The target the motor refused is the point's, said after the cause.
        WaitReason::SpeedRefused { code, .. } => {
            sentence.push_str("The motor refused the speed: ");
            sentence.push_str(&speed_answer(code));
            true
        }
    };
    // The point's target, protocol.md's "at 13,000 RPM": not in the silence or a zero, which
    // have none.
    if let (true, Some(target_rpm)) = (target_follows, facts.target_rpm) {
        if target_rpm > 0.0 {
            sentence.push_str(&format!(" at {} RPM", thousands(&whole(target_rpm))));
        }
    }
    if let Some(sweep) = facts.sweep {
        sentence.push_str(&format!(", sweep {sweep}"));
    }
    if let Some(leg) = facts.leg {
        sentence.push_str(&format!(", {} leg", leg.word()));
    }
    if let Some(point) = facts.point {
        sentence.push_str(&format!(", point {point}"));
    }
    sentence.push('.');
    if let Some(advice) = advice(&facts.why) {
        sentence.push(' ');
        sentence.push_str(advice);
    }
    sentence
}

/// **What to do next**: inspect after a stop that needs it; nothing after a client's own stop or
/// a lost link; after an arming that failed, that nothing turned -- unless the motor itself asked
/// for an inspection, which a banner must not then waive; after a speed refused, that the frames
/// were stopped and no inspection is needed.
fn advice(why: &WaitReason) -> Option<&'static str> {
    match why {
        WaitReason::NotArmed { code, .. } if code == "inspection_needed" => Some(INSPECT),
        WaitReason::NotArmed { .. } => Some(NOTHING_TURNED),
        WaitReason::SpeedRefused { .. } => Some(FRAMES_STOPPED),
        WaitReason::Stopped(_) if why.needs_inspection() => Some(INSPECT),
        WaitReason::Stopped(_) => None,
    }
}

/// **The first sentence's cause**, with the stop's value as its numbers, and whether the point's
/// target follows it. The values are the `stop` line's (protocol.md, "Limits"): RPM, g, ms, mV,
/// mA, W, the excursion, the rule `trip` fired, the client.
fn cause(stop: &Stop, fired: Option<&Fired>) -> (String, bool) {
    let value = thousands(&stop.value);
    match stop.reason {
        // The speed is the value itself, so the point's target beside it would only confuse.
        StopReason::Overspeed => (format!("Stopped for overspeed: {value} RPM"), false),
        StopReason::ForceLimit => (
            format!("Stopped by the force limit: {value} g on the cell"),
            true,
        ),
        StopReason::EscSilent => (
            format!("Stopped: no reply from the ESC for {value} ms"),
            true,
        ),
        StopReason::Ina226Silent => (
            format!("Stopped: no result from the INA226 for {value} ms"),
            true,
        ),
        StopReason::NoRotation => (
            format!("Stopped: the motor did not turn for {value} ms"),
            true,
        ),
        StopReason::SupplyHigh => (format!("Stopped: the supply rose to {value} mV"), true),
        StopReason::SupplyLow => (format!("Stopped: the supply fell to {value} mV"), true),
        StopReason::CurrentHigh => (format!("Stopped: the current rose to {value} mA"), true),
        StopReason::PowerHigh => (format!("Stopped by the hard power limit: {value} W"), true),
        StopReason::VibrationHigh => vibration_cause(&stop.value),
        // The value is the time since the last sign of life, 0 when the connection closed.
        StopReason::Heartbeat => match stop.value.as_str() {
            "0" => (
                "Stopped: the last client's connection closed".to_string(),
                true,
            ),
            _ => (
                format!("Stopped: no sign of life from the last client for {value} ms"),
                true,
            ),
        },
        StopReason::Watch(rule) => (watch_cause(rule, &stop.value, fired), true),
        // The value is the rule `trip` fired, a word.
        StopReason::Trip => (format!("Stopped by trip: {} fired", stop.value), true),
        // The value is the client: `usb`, `browser1` ...
        StopReason::Client => (format!("Stopped by {}'s stop", stop.value), true),
    }
}

/// **The vibration ceiling, from its stop's value** (the crate's vibration.rs, `stop_value`):
/// "Stopped by the vibration ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, at
/// 5,950 RPM", the speed the motor's at the stop. The point's target never follows: the ceiling
/// stops in a ramp too, on the way to a target the motor had not reached. A value not of that
/// form is said as it is.
fn vibration_cause(value: &str) -> (String, bool) {
    let (axis, level_g, limit_g, rpm) = match vibration::read_stop_value(value) {
        Some(read) => read,
        None => return (format!("Stopped by the vibration ceiling: {value}"), false),
    };
    let mut words = format!(
        "Stopped by the vibration ceiling: the {} axis at {level_g:.2} g RMS over 0.5 s, above its \
         {limit_g} g",
        axis.word()
    );
    if let Some(rpm) = rpm {
        words.push_str(&format!(", at {} RPM", thousands(&whole(rpm))));
    }
    (words, false)
}

/// **A rule of the watch, its excursion and how long it took**: "Stopped by the watch: thrust
/// fell 48 % in 0.3 s". The excursion is the fired rule's, or the stop's value when no rule's
/// facts came, without the time then; a value that is not a number leaves only the rule named.
/// The vibration rule names its axis when the facts give it: "vibration y rose 140 %".
fn watch_cause(rule: WatchRule, value: &str, fired: Option<&Fired>) -> String {
    let axis = match fired {
        Some(fired) if fired.rule == rule => fired.axis,
        _ => None,
    };
    let quantity = match (rule, axis) {
        (WatchRule::Thrust, _) => "thrust".to_string(),
        (WatchRule::Power, _) => "power".to_string(),
        (WatchRule::Sound, _) => "sound".to_string(),
        (WatchRule::Speed, _) => "speed".to_string(),
        (WatchRule::Vibration, Some(axis)) => format!("vibration {}", axis.word()),
        (WatchRule::Vibration, None) => "vibration".to_string(),
    };
    // Sound is watched in dB above its median, the others in % of theirs (protocol.md, "The
    // watch").
    let unit = match rule {
        WatchRule::Sound => "dB",
        WatchRule::Thrust | WatchRule::Power | WatchRule::Speed | WatchRule::Vibration => "%",
    };
    let (excursion, over_us) = match fired {
        Some(fired) if fired.rule == rule => (Some(fired.excursion), Some(fired.over_us)),
        _ => match value.parse::<f32>() {
            Ok(excursion) => (Some(excursion), None),
            Err(_) => (None, None),
        },
    };
    let excursion = match excursion {
        Some(excursion) if excursion.is_finite() => excursion,
        _ => return format!("Stopped by the watch's {quantity} rule"),
    };
    let direction = match excursion < 0.0 {
        true => "fell",
        false => "rose",
    };
    let size = thousands(&whole(excursion.abs()));
    let mut words = format!("Stopped by the watch: {quantity} {direction} {size} {unit}");
    if let Some(over_us) = over_us {
        if over_us > 0 {
            words.push_str(&format!(" in {} s", seconds(over_us)));
        }
    }
    words
}

/// **What `Motor::arm` answered**, in words (protocol.md, "Commands", `arm`'s errors).
fn arming_answer(code: &str) -> String {
    match code {
        "esc_silent" => "it did not answer".to_string(),
        // motor.rs refuses an arming only without a reading of the supply, under 4 V or above
        // the stand's most: any voltage between arms, near a setting or not.
        "supply" => format!(
            "the supply was not read, not there, or above the stand's {} mV",
            thousands(&whole(STAND_MAX_MV))
        ),
        "not_calibrated" => "the cell is not calibrated".to_string(),
        "inspection_needed" => "the propeller's inspection was not confirmed".to_string(),
        "busy" => "a restart was waiting".to_string(),
        other => format!("arm answered {other}"),
    }
}

/// **What `Motor::speed` answered**, in words (protocol.md, "Commands", `speed`'s errors).
fn speed_answer(code: &str) -> String {
    match code {
        "no_pole_pairs" => "pole_pairs is not set".to_string(),
        "no_lowest_steady" => "motor.lowest_steady_rpm is not set".to_string(),
        "no_speed_cap" => "the speed cap is not set".to_string(),
        "above_speed_cap" => "the target is above the speed cap".to_string(),
        "not_armed" => "the ESC was not armed".to_string(),
        "stopped" => "the motor had been stopped".to_string(),
        other => format!("speed answered {other}"),
    }
}

/// **A time in seconds**, as the banner says it: `0.3`; two decimals under 0.1 s, so a 50 ms
/// excursion reads `0.05` and not `0.1`.
fn seconds(microseconds: i64) -> String {
    let seconds = microseconds as f64 / 1_000_000.0;
    match microseconds < 100_000 {
        true => format!("{seconds:.2}"),
        false => format!("{seconds:.1}"),
    }
}

/// A number rounded to a whole, as text: `13000`.
fn whole(value: f32) -> String {
    (value.round() as i64).to_string()
}

/// **A number with its thousands separated by commas**, as protocol.md writes them: `13,000`,
/// `10,512`, `-1,234.5`. Text that is not a plain decimal number comes back as it was.
fn thousands(text: &str) -> String {
    let (sign, unsigned) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    };
    // The whole part's digits, then what follows them: nothing, or a point and more digits.
    let mut digits = 0;
    for byte in unsigned.bytes() {
        match byte {
            b'0'..=b'9' => digits += 1,
            _ => break,
        }
    }
    let (whole_part, fraction) = unsigned.split_at(digits);
    if whole_part.is_empty() || !is_fraction(fraction) {
        return text.to_string();
    }
    let mut grouped = String::new();
    for (index, digit) in whole_part.chars().enumerate() {
        // A comma before each group of three counted from the right.
        if index > 0 && (whole_part.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped}{fraction}")
}

/// Whether `text` is nothing, or a point followed by one or more digits.
fn is_fraction(text: &str) -> bool {
    if text.is_empty() {
        return true;
    }
    let digits = match text.strip_prefix('.') {
        Some(digits) => digits,
        None => return false,
    };
    if digits.is_empty() {
        return false;
    }
    for byte in digits.bytes() {
        match byte {
            b'0'..=b'9' => {}
            _ => return false,
        }
    }
    true
}
