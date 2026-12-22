//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The room's air from the SHT45's** (protocol.md, "config.json", the `calibration` row; the
//! `sensor` command): the SHT45 stands beside the electronics, in a perforated box whose air runs
//! warmer than the room's (stand.md), so config.json's `calibration.room_temperature_offset_c`, the
//! room's temperature less the SHT45's as a reference thermometer beside the stand finds it, is
//! added to the SHT45's temperature: that sum is the room's temperature everywhere the board uses
//! or reports one.
//!
//! **Its relative humidity is the warm air's.** The air in the box holds the same water vapour as
//! the room's, but a relative humidity is that vapour's pressure over the most the air could hold
//! at its temperature, and cooler air holds less: so the room's relative humidity is higher than
//! the SHT45's. It is worked out here as the vapour pressure at the sensor -- its relative
//! humidity times the saturation pressure at its own temperature -- over the saturation pressure at
//! the room's temperature, and held to 100 %: more vapour than the room's air can hold would be
//! dew, and an offset that large is a typing mistake or a sensor in the sun. The air's density
//! depends on the vapour pressure, which this leaves as the sensor measured it.
//!
//! **The saturation vapour pressure over water is the Magnus formula**, e_s(t) = 6.112 hPa ×
//! exp(17.62 t ÷ (243.12 °C + t)), t in °C: the constants of the WMO's Guide to Instruments and
//! Methods of Observation (WMO-No. 8, Annex 4.B, for water from -45 to 60 °C), the ones Sensirion's
//! note on humidity's physics gives for its sensors over that range. The ratio of two saturation
//! pressures needs only the exponents: 6.112 hPa cancels.
//!
//! Plain arithmetic in `f64`, returned as the `f32` the board keeps its readings in: an offset of
//! 0 gives back the SHT45's own two values exactly, as the exponents are then the same number and
//! exp(0) is 1.

/// **The Magnus formula's three constants**, over water (WMO-No. 8, Annex 4.B): the saturation
/// pressure at 0 °C, in hPa; the exponent's factor; and its temperature, in °C.
pub const MAGNUS_HPA: f64 = 6.112;
pub const MAGNUS_BETA: f64 = 17.62;
pub const MAGNUS_LAMBDA_C: f64 = 243.12;

/// **The highest relative humidity the room's air is given**, in %: past it the vapour would be
/// dew.
pub const SATURATED_PERCENT: f32 = 100.0;

/// **The saturation vapour pressure over water at `temperature_c`**, in hPa, by the Magnus
/// formula: 6.112 hPa at 0 °C, 23.33 hPa at 20 °C, 42.34 hPa at 30 °C.
pub fn saturation_pressure_hpa(temperature_c: f64) -> f64 {
    MAGNUS_HPA * magnus_exponent(temperature_c).exp()
}

/// The formula's exponent, 17.62 t ÷ (243.12 °C + t): the one part of it that differs between two
/// temperatures.
fn magnus_exponent(temperature_c: f64) -> f64 {
    MAGNUS_BETA * temperature_c / (MAGNUS_LAMBDA_C + temperature_c)
}

/// **The room's temperature**: the SHT45's plus config.json's offset, in °C.
pub fn room_temperature_c(sensor_c: f32, offset_c: f32) -> f32 {
    sensor_c + offset_c
}

/// **The room's relative humidity**, in %: the SHT45's `sensor_percent`, measured at `sensor_c`,
/// moved to the room's temperature `room_c` -- the vapour pressure at the sensor over the
/// saturation pressure at `room_c`, which is `sensor_percent` × e_s(sensor_c) ÷ e_s(room_c) --
/// then held to 0 to 100 %. A ratio that is not a number, which only temperatures far outside the
/// formula's range could give, leaves the sensor's own value.
pub fn room_humidity_percent(sensor_percent: f32, sensor_c: f32, room_c: f32) -> f32 {
    // e_s(sensor) ÷ e_s(room) is exp of the difference of the two exponents: 6.112 hPa cancels.
    let ratio = (magnus_exponent(sensor_c as f64) - magnus_exponent(room_c as f64)).exp();
    let humidity = sensor_percent as f64 * ratio;
    match humidity.is_finite() {
        true => (humidity as f32).clamp(0.0, SATURATED_PERCENT),
        false => sensor_percent,
    }
}

/// **The room's air as the board reports it**, from one SHT45 reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomAir {
    /// The SHT45's temperature plus the offset, in °C.
    pub temperature_c: f32,
    /// The SHT45's relative humidity at the room's temperature, in %.
    pub humidity_percent: f32,
}

/// **One SHT45 reading made the room's**: its temperature `sensor_c` and relative humidity
/// `sensor_percent`, with config.json's `offset_c`.
pub fn room_air(sensor_c: f32, sensor_percent: f32, offset_c: f32) -> RoomAir {
    let temperature_c = room_temperature_c(sensor_c, offset_c);
    RoomAir {
        temperature_c,
        humidity_percent: room_humidity_percent(sensor_percent, sensor_c, temperature_c),
    }
}
