//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The room's air from the parts' own readings** (protocol.md, "config.json", the `calibration`
//! row): the Magnus formula against its own constants and the values every table gives, a part's
//! temperature made the room's with its offset, its humidity moved to that temperature -- the
//! bench's own evening worked through, 28.06 °C and 41.2 % with -3 °C -- an offset of 0 giving back
//! the part's two values exactly, a warmer room drier, a cooler one held to 100 %, the room's
//! temperature the SHT45's while it has one and the BMP280's only without it, and the module's
//! interface held still.

use experiment::air::{
    self, RoomAir, RoomSensor, RoomTemperature, MAGNUS_BETA, MAGNUS_HPA, MAGNUS_LAMBDA_C,
    SATURATED_PERCENT,
};

/// Within `within` of `expected`, with the values in the message.
fn near(actual: f64, expected: f64, within: f64) {
    assert!(
        (actual - expected).abs() <= within,
        "{actual} is not within {within} of {expected}"
    );
}

/// **The Magnus formula**: its three constants as the WMO gives them over water, 6.112 hPa at
/// 0 °C exactly, and the saturation pressures a table gives -- 23.33 hPa at 20 °C, 31.60 at 25 °C,
/// 42.34 at 30 °C, 2.87 at -10 °C over water -- each worked by hand from the formula, to 0.01 hPa.
#[test]
fn the_magnus_formula_gives_the_tables_pressures() {
    assert_eq!(MAGNUS_HPA, 6.112);
    assert_eq!(MAGNUS_BETA, 17.62);
    assert_eq!(MAGNUS_LAMBDA_C, 243.12);
    assert_eq!(air::saturation_pressure_hpa(0.0), 6.112);
    near(air::saturation_pressure_hpa(20.0), 23.326, 0.005);
    near(air::saturation_pressure_hpa(25.0), 31.601, 0.005);
    near(air::saturation_pressure_hpa(30.0), 42.337, 0.005);
    near(air::saturation_pressure_hpa(-10.0), 2.870, 0.005);
    // Rising with the temperature, everywhere a room can be.
    let mut before = air::saturation_pressure_hpa(-20.0);
    for tenth in -199..=500 {
        let now = air::saturation_pressure_hpa(tenth as f64 / 10.0);
        assert!(now > before, "{tenth}");
        before = now;
    }
}

/// **The bench's evening**: the SHT45 at 28.06 °C and 41.2 % among the electronics, a reference
/// reading the room about 3 °C lower. The room's temperature is the sum, 25.06 °C; the vapour the
/// sensor measured, at that cooler temperature, is 49.16 % of what the air could hold: 41.2 ×
/// e_s(28.06) ÷ e_s(25.06), 41.2 × 37.844 ÷ 31.714.
#[test]
fn the_benchs_evening_is_moved_to_the_room() {
    let room = air::room_air(28.06, 41.2, -3.0);
    near(room.temperature_c as f64, 25.06, 1e-5);
    near(room.humidity_percent as f64, 49.163, 0.002);
    assert_eq!(air::room_temperature_c(28.06, -3.0), room.temperature_c);
    assert_eq!(
        air::room_humidity_percent(41.2, 28.06, room.temperature_c),
        room.humidity_percent
    );
    // The vapour pressure is the same at the sensor and in the room: what the correction keeps.
    let at_sensor = 41.2 * air::saturation_pressure_hpa(28.06);
    let in_room =
        room.humidity_percent as f64 * air::saturation_pressure_hpa(room.temperature_c as f64);
    near(in_room, at_sensor, 0.01);
}

/// **An offset of 0 changes nothing**: the SHT45's two values come back exactly, at every
/// temperature and humidity it can read, as the two exponents are the same number.
#[test]
fn no_offset_gives_the_sensors_own_values() {
    for temperature in [-40.0f32, -5.5, 0.0, 19.99, 28.06, 61.3, 125.0] {
        for humidity in [0.0f32, 0.01, 41.2, 99.99, 100.0] {
            let room = air::room_air(temperature, humidity, 0.0);
            assert_eq!(
                room,
                RoomAir {
                    temperature_c: temperature,
                    humidity_percent: humidity
                }
            );
        }
    }
}

/// **A room warmer than the sensor is drier; a cooler one damper, never past 100 %**: the same
/// vapour in more or less room for it. A sensor near saturation, moved 10 °C down, is held to
/// 100 %; one at 0 % stays at 0 %, whatever the offset.
#[test]
fn the_humidity_moves_against_the_temperature_and_stops_at_saturation() {
    let warmer = air::room_air(20.0, 50.0, 2.0);
    let cooler = air::room_air(20.0, 50.0, -2.0);
    assert!(warmer.humidity_percent < 50.0);
    assert!(cooler.humidity_percent > 50.0);
    // Each step of the offset moves it further the same way.
    let mut before = air::room_air(25.0, 40.0, -10.0).humidity_percent;
    for tenth in -99..=100 {
        let now = air::room_air(25.0, 40.0, tenth as f32 / 10.0).humidity_percent;
        assert!(now <= before, "{tenth}");
        before = now;
    }
    let saturated = air::room_air(30.0, 90.0, -10.0);
    assert_eq!(saturated.humidity_percent, SATURATED_PERCENT);
    assert_eq!(SATURATED_PERCENT, 100.0);
    assert_eq!(air::room_air(30.0, 0.0, -10.0).humidity_percent, 0.0);
    assert_eq!(air::room_air(30.0, 0.0, 10.0).humidity_percent, 0.0);
}

/// **A ratio that is not a number leaves the sensor's humidity**: a room at the formula's pole,
/// -243.12 °C, which no offset in config.json's range can reach, never yields a NaN.
#[test]
fn a_temperature_past_the_formula_leaves_the_sensors_humidity() {
    let humidity = air::room_humidity_percent(40.0, 20.0, -243.12);
    assert!(humidity.is_finite());
    assert!((0.0..=100.0).contains(&humidity));
    assert_eq!(air::room_humidity_percent(40.0, f32::NAN, 20.0), 40.0);
}

/// **The room's temperature, and the part it came from**: the SHT45's made the room's whenever it
/// has one, whatever the BMP280's; the BMP280's only without it; none without either. The bench's
/// three: the SHT45 at 28.06 °C, the BMP280 at 27.71 °C, each with -3 °C.
#[test]
fn the_rooms_temperature_is_the_sht45s_else_the_bmp280s() {
    let sht45 = air::room_temperature_c(28.06, -3.0);
    let bmp280 = air::room_temperature_c(27.71, -3.0);
    assert_eq!(
        air::room_temperature(Some(sht45), Some(bmp280)),
        Some(RoomTemperature {
            temperature_c: sht45,
            from: RoomSensor::Sht45
        })
    );
    assert_eq!(
        air::room_temperature(Some(sht45), None),
        Some(RoomTemperature {
            temperature_c: sht45,
            from: RoomSensor::Sht45
        })
    );
    assert_eq!(
        air::room_temperature(None, Some(bmp280)),
        Some(RoomTemperature {
            temperature_c: bmp280,
            from: RoomSensor::Bmp280
        })
    );
    assert_eq!(air::room_temperature(None, None), None);
    // Each part named as `sensor` and `get` name it, and as config.json's `room_sensors` does.
    assert_eq!(RoomSensor::Sht45.word(), "sht45");
    assert_eq!(RoomSensor::Bmp280.word(), "bmp280");
    assert_eq!(RoomSensor::Sht45.name(), "SHT45");
    assert_eq!(RoomSensor::Bmp280.name(), "BMP280");
}

/// **One rule for every part**: the AHT20's reading made the room's as the SHT45's is, by its own
/// offset -- the bench's AHT20 at 27.46 °C and 43.0 %, with no offset its own two values back, with
/// -2.4 °C 25.06 °C and its humidity moved there -- and the BMP280's temperature by the same sum.
#[test]
fn every_part_is_made_the_rooms_by_one_rule() {
    assert_eq!(
        air::room_air(27.46, 43.0, 0.0),
        RoomAir {
            temperature_c: 27.46,
            humidity_percent: 43.0
        }
    );
    let aht20 = air::room_air(27.46, 43.0, -2.4);
    near(aht20.temperature_c as f64, 25.06, 1e-5);
    near(
        aht20.humidity_percent as f64,
        43.0 * air::saturation_pressure_hpa(27.46) / air::saturation_pressure_hpa(25.06),
        0.002,
    );
    near(air::room_temperature_c(27.71, -3.0) as f64, 24.71, 1e-5);
    // A hundredth of a degree, as a later calibration may set, is kept.
    near(air::room_temperature_c(27.71, -2.65) as f64, 25.06, 1e-5);
}

/// **air.rs's interface, held still** (tests/types.rs says how).
#[test]
fn air_keeps_its_signatures() {
    let _: f64 = MAGNUS_HPA;
    let _: f64 = MAGNUS_BETA;
    let _: f64 = MAGNUS_LAMBDA_C;
    let _: f32 = SATURATED_PERCENT;
    let _: fn(f64) -> f64 = air::saturation_pressure_hpa;
    let _: fn(f32, f32) -> f32 = air::room_temperature_c;
    let _: fn(f32, f32, f32) -> f32 = air::room_humidity_percent;
    let _: fn(f32, f32, f32) -> RoomAir = air::room_air;
    let _: fn(Option<f32>, Option<f32>) -> Option<RoomTemperature> = air::room_temperature;
    let _: fn(RoomSensor) -> &'static str = RoomSensor::word;
    let _: fn(RoomSensor) -> &'static str = RoomSensor::name;
    let room = RoomTemperature {
        temperature_c: 25.0,
        from: RoomSensor::Bmp280,
    };
    let _: (f32, RoomSensor) = (room.temperature_c, room.from);
    let room = RoomAir {
        temperature_c: 25.0,
        humidity_percent: 50.0,
    };
    let _: (f32, f32) = (room.temperature_c, room.humidity_percent);
}
