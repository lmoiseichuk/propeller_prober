//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The room's air from the parts' own readings** (protocol.md, "config.json", the `calibration`
//! row; the `sensor` command; "Analysis", the room's air): the SHT45, the BMP280 and the AHT20 all
//! stand among the electronics, whose air runs warmer than the room's (stand.md), so each has an
//! offset in config.json's `calibration`, the room's temperature less the part's own as a
//! reference thermometer beside the stand finds it: `room_temperature_offset_c`, the SHT45's,
//! `bmp280_temperature_offset_c` and `aht20_temperature_offset_c`. **A part's temperature plus its
//! offset is that part's reading made the room's**, [`room_temperature_c`]; the part's own reading
//! stays beside it, so that a later recalibration can be checked against a reference.
//!
//! **The room's temperature is the SHT45's made the room's, while it answers**; while it does not,
//! the BMP280's made the room's ([`room_temperature`]); with neither, there is none, and the setup
//! asks for one typed. The room's humidity is the SHT45's alone: the BMP280 measures none, and the
//! AHT20's, under the display's stand, is never the room's.
//!
//! **A relative humidity is the warm air's.** The air beside a part holds the same water vapour as
//! the room's, but a relative humidity is that vapour's pressure over the most the air could hold
//! at its temperature, and cooler air holds less: so the room's relative humidity is higher than
//! the part's. It is worked out here as the vapour pressure at the part -- its relative humidity
//! times the saturation pressure at its own temperature -- over the saturation pressure at the
//! temperature made the room's, and held to 100 %: more vapour than the room's air can hold would
//! be dew, and an offset that large is a typing mistake or a sensor in the sun. The air's density
//! depends on the vapour pressure, which this leaves as the part measured it. The SHT45's and the
//! AHT20's humidities are moved so, each to its own temperature made the room's ([`room_air`]).
//!
//! **The saturation vapour pressure over water is the Magnus formula**, e_s(t) = 6.112 hPa ×
//! exp(17.62 t ÷ (243.12 °C + t)), t in °C: the constants of the WMO's Guide to Instruments and
//! Methods of Observation (WMO-No. 8, Annex 4.B, for water from -45 to 60 °C), the ones Sensirion's
//! note on humidity's physics gives for its sensors over that range. The ratio of two saturation
//! pressures needs only the exponents: 6.112 hPa cancels.
//!
//! Plain arithmetic in `f64`, returned as the `f32` the board keeps its readings in: an offset of
//! 0 gives back the part's own two values exactly, as the exponents are then the same number and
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

/// **A part's temperature made the room's**: its own, `sensor_c`, plus its offset from
/// config.json, in °C -- the SHT45's, the BMP280's or the AHT20's, each with its own offset.
pub fn room_temperature_c(sensor_c: f32, offset_c: f32) -> f32 {
    sensor_c + offset_c
}

/// **A relative humidity made the room's**, in %: a part's `sensor_percent`, measured at
/// `sensor_c`, moved to the temperature made the room's, `room_c` -- the vapour pressure at the
/// sensor over the saturation pressure at `room_c`, which is `sensor_percent` × e_s(sensor_c) ÷
/// e_s(room_c) -- then held to 0 to 100 %. A ratio that is not a number, which only temperatures
/// far outside the formula's range could give, leaves the sensor's own value.
pub fn room_humidity_percent(sensor_percent: f32, sensor_c: f32, room_c: f32) -> f32 {
    // e_s(sensor) ÷ e_s(room) is exp of the difference of the two exponents: 6.112 hPa cancels.
    let ratio = (magnus_exponent(sensor_c as f64) - magnus_exponent(room_c as f64)).exp();
    let humidity = sensor_percent as f64 * ratio;
    match humidity.is_finite() {
        true => (humidity as f32).clamp(0.0, SATURATED_PERCENT),
        false => sensor_percent,
    }
}

/// **One part's air made the room's**, as the board reports it: the SHT45's, which is the room's
/// while it answers, or the AHT20's, which never is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomAir {
    /// The part's temperature plus its offset, in °C.
    pub temperature_c: f32,
    /// The part's relative humidity at that temperature, in %.
    pub humidity_percent: f32,
}

/// **One reading of a part that measures both made the room's**, the SHT45's or the AHT20's: its
/// temperature `sensor_c` and relative humidity `sensor_percent`, with its own offset from
/// config.json, `offset_c`.
pub fn room_air(sensor_c: f32, sensor_percent: f32, offset_c: f32) -> RoomAir {
    let temperature_c = room_temperature_c(sensor_c, offset_c);
    RoomAir {
        temperature_c,
        humidity_percent: room_humidity_percent(sensor_percent, sensor_c, temperature_c),
    }
}

/// **The part the room's temperature comes from**: the SHT45 while it answers, else the BMP280
/// ([`room_temperature`]). The AHT20 never is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomSensor {
    Sht45,
    Bmp280,
}

impl RoomSensor {
    /// **Its word, as `sensor` names the part** and `get room_temperature_from` answers it:
    /// `sht45`, `bmp280`.
    pub fn word(self) -> &'static str {
        match self {
            RoomSensor::Sht45 => "sht45",
            RoomSensor::Bmp280 => "bmp280",
        }
    }

    /// **Its name, as config.json's `room_sensors` names the part** and its
    /// `room_temperature_from` records it: `SHT45`, `BMP280`.
    pub fn name(self) -> &'static str {
        match self {
            RoomSensor::Sht45 => "SHT45",
            RoomSensor::Bmp280 => "BMP280",
        }
    }
}

/// **The room's temperature, and the part it came from.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomTemperature {
    pub temperature_c: f32,
    pub from: RoomSensor,
}

/// **The room's temperature from the two parts that may give it**, each already made the room's
/// with its own offset ([`room_temperature_c`]): `sht45_c`, the SHT45's, whenever there is one,
/// as the SHT45 is the room's sensor, the most accurate of the three, typically ±0.1 °C against
/// the BMP280's ±0.5 °C (their datasheets); `bmp280_c`, the BMP280's, only while the SHT45 gives
/// none; `None` with neither, when the setup asks for the room's temperature typed. A `match` on
/// the pair: its arms are tried in order, so the first, which takes any BMP280's, wins whenever
/// the SHT45 has one.
pub fn room_temperature(sht45_c: Option<f32>, bmp280_c: Option<f32>) -> Option<RoomTemperature> {
    match (sht45_c, bmp280_c) {
        (Some(temperature_c), _) => Some(RoomTemperature {
            temperature_c,
            from: RoomSensor::Sht45,
        }),
        (None, Some(temperature_c)) => Some(RoomTemperature {
            temperature_c,
            from: RoomSensor::Bmp280,
        }),
        (None, None) => None,
    }
}
