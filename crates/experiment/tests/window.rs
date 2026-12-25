//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The window rules, the means, the zero line and `zero_drift`** (protocol.md, "Analysis";
//! "Steps"; "The CSV files"): each rule at its edge -- an HX711 sample 100 ms after the window
//! opens, an INA226 result 68 ms after, a line one telemetry period after, and each by the end;
//! the INA226's registers as protocol.md's example line reads them; a window's means against
//! values worked by hand, from integer sums that stay exact; six significant digits; thrust
//! from the last zero; the propeller's weighed mass; `zero_drift` at 0.1 g; and the room, the two
//! silences' levels compared and their energy mean, with its 3 dB edge.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s outcomes spelled out in a
// `match`, rather than folded into `map`. A test file is a crate of its own, so it allows the lint
// again.
#![allow(clippy::manual_map)]

mod fixtures;

use experiment::window::{self, WindowSums};
use experiment::{
    Aht20Read, Flag, Flags, Leg, Microphone, Point, Position, RecordingsBack, RoomRead,
    RunParameters, SoundLevel, SpeedSample, Telemetry, VibrationSummary, Window, WindowKind,
    ZeroReading,
};

/// **Equal to a part in a billion**, or to 1e-9 near zero: the arithmetic of a mean, not the
/// rounding of its print.
fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0)
}

/// [`close`] for a mean that must be there.
fn close_some(actual: Option<f64>, expected: f64) -> bool {
    match actual {
        Some(actual) => close(actual, expected),
        None => false,
    }
}

/// A dwell's window, `[start_us, end_us)`: point 6 of sweep 1's up leg, protocol.md's example.
fn dwell_window(start_us: i64, end_us: i64) -> Window {
    Window {
        kind: WindowKind::Dwell(Point {
            sweep: 1,
            attempt: 1,
            leg: Leg::Up,
            index: 6,
            target_rpm: 8000.0,
        }),
        start_us,
        end_us,
        recording: Some(7),
    }
}

/// A telemetry line closed at `time_us`, with nothing in it: a test fills in what it carries.
fn line(time_us: i64) -> Telemetry {
    Telemetry {
        time_us,
        ..Telemetry::default()
    }
}

/// A line carrying an HX711 sample ready at `ready_us`, closed as it was ready.
fn cell_line(ready_us: i64, raw: i32) -> Telemetry {
    Telemetry {
        cell_time_us: Some(ready_us),
        cell_raw: Some(raw),
        ..line(ready_us)
    }
}

/// A line carrying an INA226 result ready at `ready_us`, closed as it was ready.
fn ina226_line(ready_us: i64, bus_raw: u16, shunt_raw: i16) -> Telemetry {
    Telemetry {
        ina226_time_us: Some(ready_us),
        ina226_bus_raw: Some(bus_raw),
        ina226_shunt_raw: Some(shunt_raw),
        ..line(ready_us)
    }
}

/// A line carrying an ESC packet that arrived at `arrived_us`, closed as it arrived.
fn esc_line(arrived_us: i64, temperature_c: u8) -> Telemetry {
    Telemetry {
        esc_time_us: Some(arrived_us),
        esc_temperature_c: Some(temperature_c),
        ..line(arrived_us)
    }
}

/// A line closed at `time_us` carrying the wake's mean over its period.
fn wake_line(time_us: i64, wake_pa: f32) -> Telemetry {
    Telemetry {
        wake_pa: Some(wake_pa),
        ..line(time_us)
    }
}

/// The protocol's numbers are the module's.
#[test]
fn the_numbers_are_protocol_md_s() {
    assert_eq!(window::CELL_COVERS_US, 100_000);
    assert_eq!(window::INA226_COVERS_US, 68_000);
    assert_eq!(window::ZERO_DRIFT_G, 0.1);
    assert_eq!(window::BUS_VOLTS_PER_STEP, 0.001_25);
    assert_eq!(window::SHUNT_VOLTS_PER_STEP, 0.000_002_5);
    assert_eq!(window::SIGNIFICANT_DIGITS, 6);
    assert_eq!(window::ROOM_CHANGE_DB, 3.0);
}

/// **Each window rule at its edge**, for a window from 1 s to 2 s: an HX711 sample counts from
/// 100 ms after the start, an INA226 result from 68 ms, a line from one period, 50 ms by default,
/// each up to the end itself; a moment counts from the start and not at the end.
#[test]
fn each_window_rule_at_its_edge() {
    let window = dwell_window(1_000_000, 2_000_000);
    assert!(!window::cell_counts(&window, 1_099_999));
    assert!(window::cell_counts(&window, 1_100_000));
    assert!(window::cell_counts(&window, 2_000_000));
    assert!(!window::cell_counts(&window, 2_000_001));

    assert!(!window::ina226_counts(&window, 1_067_999));
    assert!(window::ina226_counts(&window, 1_068_000));
    assert!(window::ina226_counts(&window, 2_000_000));
    assert!(!window::ina226_counts(&window, 2_000_001));

    let period_us = fixtures::calibrated().telemetry_period_us();
    assert_eq!(period_us, 50_000);
    assert!(!window::line_counts(&window, 1_049_999, period_us));
    assert!(window::line_counts(&window, 1_050_000, period_us));
    assert!(window::line_counts(&window, 2_000_000, period_us));
    assert!(!window::line_counts(&window, 2_000_001, period_us));
    // At the shortest period, 10 ms, a line counts from 10 ms.
    assert!(!window::line_counts(&window, 1_009_999, 10_000));
    assert!(window::line_counts(&window, 1_010_000, 10_000));

    assert!(!window::inside(&window, 999_999));
    assert!(window::inside(&window, 1_000_000));
    assert!(window::inside(&window, 1_999_999));
    assert!(!window::inside(&window, 2_000_000));
}

/// **The INA226's registers** as protocol.md's example line has them, at 9 V and 8,000 RPM:
/// `ina226_bus_raw=7189` is 8.98625 V, the status line's `supply_mv=8986`;
/// `ina226_shunt_raw=1344` across the default 10 mΩ is 0.336 A, its `current_ma=336`; their
/// product is 3.0194 W, its `power_mw=3019`. The shunt register is signed.
#[test]
fn the_ina226_registers_as_the_example_line_reads_them() {
    let shunt_milliohm = RunParameters::default().shunt_milliohm;
    assert!(close(window::volts(7189), 8.986_25));
    assert!(close(window::amperes(1344, shunt_milliohm), 0.336));
    assert!(close(window::amperes(-1344, shunt_milliohm), -0.336));
    let power_w = window::volts(7189) * window::amperes(1344, shunt_milliohm);
    assert!(close(power_w, 3.019_38), "{power_w}");
    assert_eq!((power_w * 1000.0) as u32, 3019);
    // A 5 mΩ shunt doubles the current a step means.
    assert!(close(window::amperes(1344, 5.0), 0.672));
}

/// **Thrust from the last zero**, (zero − raw) ÷ `counts_per_gram`, as thrust unloads the cell:
/// 24,000 counts under a zero of 128,125 at the fixtures' 1,000 counts per gram is 24 g. A
/// calibration of the other sign turns it back.
#[test]
fn thrust_from_the_last_zero() {
    assert!(close(window::thrust_g(128_125.0, 104_125.0, 1000.0), 24.0));
    assert!(close(window::thrust_g(128_125.0, 128_125.0, 1000.0), 0.0));
    assert!(close(window::thrust_g(128_125.0, 152_125.0, -1000.0), 24.0));
}

/// **The weighed mass** (protocol.md, "Using the stand", Weighing): the fixtures' bench reads
/// 128,000 counts with a 3 g propeller on, 80,000 + 1,000 × (45 + 3); the load since the empty
/// cell less the 45 g moving mass is 3 g. Without the calibration there is no mass.
#[test]
fn the_weighed_mass() {
    let mass_g = window::weighed_mass_g(128_000.0, &fixtures::calibrated());
    assert!(close_some(mass_g, 3.0), "{mass_g:?}");
    assert_eq!(
        window::weighed_mass_g(128_000.0, &RunParameters::default()),
        None
    );
}

/// **`zero_drift` at 0.1 g**: zeros 0.1 g apart are not *more* than 0.1 g apart; 0.101 g are.
/// Any two count, so the lowest and the highest; one zero cannot drift; a calibration of either
/// sign drifts alike, and without one nothing is judged.
#[test]
fn zero_drift_at_0_1_g() {
    assert!(!window::zero_drift(&[100_000.0, 100_100.0], 1000.0));
    assert!(window::zero_drift(&[100_000.0, 100_101.0], 1000.0));
    assert!(window::zero_drift(
        &[100_050.0, 100_000.0, 100_101.0],
        1000.0
    ));
    assert!(window::zero_drift(&[100_101.0, 100_000.0], -1000.0));
    assert!(!window::zero_drift(&[100_000.0], 1000.0));
    assert!(!window::zero_drift(&[], 1000.0));
    assert!(!window::zero_drift(&[100_000.0, 200_000.0], 0.0));
}

/// **Six significant digits, in plain decimal notation**: trailing zeros kept, never an exponent,
/// rounded to the nearest, a carry included; nothing for a value that is not a number.
#[test]
fn six_significant_digits() {
    assert_eq!(window::six_significant_digits(23.901_234_5), "23.9012");
    assert_eq!(window::six_significant_digits(8.986_25), "8.98625");
    assert_eq!(window::six_significant_digits(0.336), "0.336000");
    assert_eq!(window::six_significant_digits(104_125.0), "104125");
    assert_eq!(window::six_significant_digits(104_125.5), "104126");
    assert_eq!(window::six_significant_digits(1_234_567.8), "1234570");
    assert_eq!(window::six_significant_digits(-48.0), "-48.0000");
    assert_eq!(
        window::six_significant_digits(0.000_123_456_789),
        "0.000123457"
    );
    assert_eq!(window::six_significant_digits(9.999_996), "10.0000");
    assert_eq!(window::six_significant_digits(999_999.6), "1000000");
    assert_eq!(window::six_significant_digits(0.0), "0.00000");
    assert_eq!(window::six_significant_digits(-0.0), "0.00000");
    assert_eq!(window::six_significant_digits(f64::NAN), "");
    assert_eq!(window::six_significant_digits(f64::INFINITY), "");
}

/// **A window's means against values worked by hand**, 10.0 s to 10.5 s, each quantity with a
/// sample just outside each edge of its rule, all of them left out:
///
/// - the cell: 104,090, 104,160, 104,090 and 104,160 counts, mean 104,125 and deviation 35
///   exactly; against a zero of 128,125, 24 g of thrust;
/// - the INA226: the example line's (7189, 1344) and two about it, (7191, 1346) and (7187, 1342):
///   mean bus 7189, 8.98625 V; mean shunt 1344, 0.336 A; Σ bus × shunt = 9,662,016 + 9,679,086 +
///   9,644,954 = 28,986,056, so V × I averages 28,986,056 ÷ 3 × 1.25 mV × 0.25 mA = 3.0193808 W,
///   a little over V̄ × Ī as the two move together; less 8.98625 V × the zero's 0.05 A idle;
/// - the speed: the example's 56,014 electrical RPM ÷ 7 pole pairs = 8,002 RPM behind 50 good
///   replies, 8,012 behind 30 and 7,992 behind 20: (400,100 + 240,360 + 159,840) ÷ 100 = 8,003;
/// - the wake: 21.5, 21.625 and 21.375 Pa, mean 21.5 less the zero's 0.25, deviation
///   √(0.03125 ÷ 3);
/// - the ESC: 27, 28 and 29 °C; the room: 101,325 and 101,327 Pa, 21.0 and 21.5 °C, one
///   humidity of 40 %; the SHT45's own 24.0 and 24.5 °C and its one 33.5 %, the BMP280's own
///   24.5 and 25.0 °C; the AHT20's 24.25 and 24.75 °C, 36 and 37 %, read at the start and 1 µs
///   before the end;
/// - the sound: the top's 70 dB less its +1.5 dB offset, the plane's 72 dB less its −0.75, the
///   bottom silent; the vibration's summary as it came.
#[test]
fn the_means_against_values_worked_by_hand() {
    let start_us = 10_000_000;
    let end_us = 10_500_000;
    let parameters = RunParameters {
        microphones: vec![
            Microphone {
                position: Position::Top,
                offset_db: 1.5,
            },
            Microphone {
                position: Position::Plane,
                offset_db: -0.75,
            },
            Microphone {
                position: Position::Bottom,
                offset_db: 0.0,
            },
        ],
        ..fixtures::calibrated()
    };
    let mut sums = WindowSums::new(dwell_window(start_us, end_us), &parameters);

    for record in [
        cell_line(10_099_999, 1),
        cell_line(10_100_000, 104_090),
        cell_line(10_200_000, 104_160),
        cell_line(10_300_000, 104_090),
        cell_line(10_500_000, 104_160),
        ina226_line(10_067_999, 1, 1),
        ina226_line(10_068_000, 7189, 1344),
        ina226_line(10_136_000, 7191, 1346),
        ina226_line(10_500_000, 7187, 1342),
        esc_line(9_999_999, 50),
        esc_line(10_000_000, 27),
        esc_line(10_250_000, 28),
        esc_line(10_499_999, 29),
        esc_line(10_500_000, 60),
        wake_line(10_049_999, 99.0),
        wake_line(10_050_000, 21.5),
        wake_line(10_100_000, 21.625),
        wake_line(10_500_000, 21.375),
    ] {
        sums.add_record(&record);
    }
    // Nothing after the end has arrived yet: a late sample may still be on its way.
    assert!(!sums.complete());
    // The line after the end, carrying a sample of each kind ready after it.
    sums.add_record(&Telemetry {
        cell_time_us: Some(10_500_001),
        cell_raw: Some(2),
        ina226_time_us: Some(10_500_001),
        ina226_bus_raw: Some(9999),
        ina226_shunt_raw: Some(9999),
        wake_pa: Some(50.0),
        ..line(10_550_000)
    });
    assert!(sums.complete());

    for (time_us, rpm, weight) in [
        (10_049_999, 7000.0, 50),
        (10_050_000, 56_014.0 / 7.0, 50),
        (10_100_000, 8012.0, 30),
        (10_500_000, 7992.0, 20),
        (10_500_001, 9000.0, 50),
    ] {
        sums.add_speed(&SpeedSample {
            time_us,
            rpm,
            weight,
        });
    }
    for (time_us, pressure_pa, temperature_c, humidity_percent) in [
        (9_999_999, Some(1.0), Some(1.0), Some(1.0)),
        (10_000_000, Some(101_325.0), Some(21.0), Some(40.0)),
        (10_400_000, Some(101_327.0), Some(21.5), None),
        (10_500_000, Some(9.0), Some(9.0), Some(9.0)),
    ] {
        // Each part's own beside the room's: the SHT45's 3 °C warmer, its humidity where the
        // room's is, the BMP280's own temperature a half degree above the SHT45's. Each made the
        // room's with its own offset beside them: the SHT45's the room's itself, as the room's
        // is the SHT45's while it answers, the BMP280's with -3.25 °C, a quarter of a degree
        // above it. A read without the room's temperature has neither part behind it here.
        let own_c = match temperature_c {
            Some(room_c) => Some(room_c + 3.0),
            None => None,
        };
        let sht45_humidity_percent = match humidity_percent {
            Some(room_percent) => Some(room_percent - 6.5),
            None => None,
        };
        let bmp280_temperature_c = match own_c {
            Some(sht45_c) => Some(sht45_c + 0.5),
            None => None,
        };
        let bmp280_room_temperature_c = match bmp280_temperature_c {
            Some(bmp280_c) => Some(bmp280_c - 3.25),
            None => None,
        };
        sums.add_room(&RoomRead {
            time_us,
            pressure_pa,
            temperature_c,
            humidity_percent,
            sht45_temperature_c: own_c,
            sht45_humidity_percent,
            bmp280_temperature_c,
            sht45_room_temperature_c: temperature_c,
            sht45_room_humidity_percent: humidity_percent,
            bmp280_room_temperature_c,
        });
    }
    // The AHT20's measurements by their own times, as a room read's: the moment before the start
    // and the end itself left out. Each made the room's 2.5 °C lower, its humidity 4 % higher.
    for (time_us, temperature_c, humidity_percent) in [
        (9_999_999, 1.0, 1.0),
        (10_000_000, 24.25, 36.0),
        (10_499_999, 24.75, 37.0),
        (10_500_000, 9.0, 9.0),
    ] {
        sums.add_aht20(&Aht20Read {
            time_us,
            temperature_c,
            humidity_percent,
            room_temperature_c: temperature_c - 2.5,
            room_humidity_percent: humidity_percent + 4.0,
        });
    }
    let vibration = VibrationSummary {
        x_mg: 9.6,
        y_mg: 3.25,
        z_mg: 1.5,
        rate_hz: 1880.25,
        lost: 0,
    };
    sums.add_recordings(&RecordingsBack {
        sound: vec![
            SoundLevel {
                position: Position::Top,
                level_db: Some(70.0),
                dropped_frames: 0,
            },
            SoundLevel {
                position: Position::Plane,
                level_db: Some(72.0),
                dropped_frames: 0,
            },
            SoundLevel {
                position: Position::Bottom,
                level_db: None,
                dropped_frames: 0,
            },
        ],
        vibration: Some(vibration),
    });

    let zero = ZeroReading {
        cell_mean: Some(128_125.0),
        current_a: Some(0.05),
        wake_pa: Some(0.25),
    };
    let means = sums.means(Some(&zero));

    assert_eq!(means.samples, 4);
    assert_eq!(means.cell_mean, Some(104_125.0));
    assert_eq!(means.cell_deviation, Some(35.0));
    assert!(close_some(means.thrust_g, 24.0), "{:?}", means.thrust_g);
    assert!(close_some(means.rpm, 8003.0), "{:?}", means.rpm);
    assert!(close_some(means.supply_v, 8.986_25), "{:?}", means.supply_v);
    assert!(close_some(means.current_a, 0.336), "{:?}", means.current_a);
    let power_w = 28_986_056.0 / 3.0 * 0.001_25 * 0.000_25;
    assert!(close(power_w, 3.019_380_833_333), "{power_w}");
    assert!(close_some(means.power_w, power_w), "{:?}", means.power_w);
    assert!(
        close_some(means.power_less_idle_w, power_w - 8.986_25 * 0.05),
        "{:?}",
        means.power_less_idle_w
    );
    assert_eq!(means.sound_top_dba, Some(68.5));
    assert_eq!(means.sound_plane_dba, Some(72.75));
    assert_eq!(means.sound_bottom_dba, None);
    assert!(close_some(means.wake_pa, 21.25), "{:?}", means.wake_pa);
    assert!(
        close_some(means.wake_deviation_pa, (0.031_25f64 / 3.0).sqrt()),
        "{:?}",
        means.wake_deviation_pa
    );
    assert_eq!(means.vibration_x_mg, Some(9.6));
    assert_eq!(means.vibration_y_mg, Some(3.25));
    assert_eq!(means.vibration_z_mg, Some(1.5));
    assert_eq!(means.vibration_rate_hz, Some(1880.25));
    assert_eq!(means.vibration_lost, Some(0));
    assert!(close_some(means.room_pressure_pa, 101_326.0));
    assert!(close_some(means.room_temperature_c, 21.25));
    assert!(close_some(means.room_humidity_percent, 40.0));
    assert!(close_some(means.esc_temperature_c, 28.0));
    // Each part's own, each summed alone: the SHT45's humidity from its one read that had one.
    assert!(
        close_some(means.sht45_temperature_c, 24.25),
        "{:?}",
        means.sht45_temperature_c
    );
    assert!(
        close_some(means.sht45_humidity_percent, 33.5),
        "{:?}",
        means.sht45_humidity_percent
    );
    assert!(
        close_some(means.bmp280_temperature_c, 24.75),
        "{:?}",
        means.bmp280_temperature_c
    );
    assert!(
        close_some(means.aht20_temperature_c, 24.5),
        "{:?}",
        means.aht20_temperature_c
    );
    assert!(
        close_some(means.aht20_humidity_percent, 36.5),
        "{:?}",
        means.aht20_humidity_percent
    );
    // Each made the room's, by the same reads: the SHT45's the room's own, the BMP280's a quarter
    // of a degree above it, the AHT20's 2.5 °C below its own and its humidity 4 % above.
    assert!(
        close_some(means.sht45_room_temperature_c, 21.25),
        "{:?}",
        means.sht45_room_temperature_c
    );
    assert!(
        close_some(means.sht45_room_humidity_percent, 40.0),
        "{:?}",
        means.sht45_room_humidity_percent
    );
    assert!(
        close_some(means.bmp280_room_temperature_c, 21.5),
        "{:?}",
        means.bmp280_room_temperature_c
    );
    assert!(
        close_some(means.aht20_room_temperature_c, 22.0),
        "{:?}",
        means.aht20_room_temperature_c
    );
    assert!(
        close_some(means.aht20_room_humidity_percent, 40.5),
        "{:?}",
        means.aht20_room_humidity_percent
    );

    // Before the first zero nothing is reckoned from one: no thrust, no idle to take off, no
    // wake's zero in a dwell. What was measured stays.
    let before_any_zero = sums.means(None);
    assert_eq!(before_any_zero.thrust_g, None);
    assert_eq!(before_any_zero.power_less_idle_w, None);
    assert_eq!(before_any_zero.wake_pa, None);
    assert_eq!(before_any_zero.cell_mean, Some(104_125.0));
    assert!(close_some(before_any_zero.power_w, power_w));
}

/// **A zero's own row**: its wake is the mean as read (protocol.md, "The CSV files",
/// `wake_pa`), and its thrust is reckoned from the zero before it, the cell's drift since.
#[test]
fn a_zero_s_row_reads_the_wake_as_read_and_its_drift() {
    let window = Window {
        kind: WindowKind::ZeroTurn {
            sweep: 1,
            attempt: 1,
        },
        start_us: 20_000_000,
        end_us: 25_000_000,
        recording: None,
    };
    let mut sums = WindowSums::new(window, &fixtures::calibrated());
    sums.add_record(&cell_line(20_100_000, 128_030));
    sums.add_record(&cell_line(20_200_000, 128_050));
    sums.add_record(&wake_line(20_100_000, 0.5));
    sums.add_record(&wake_line(20_150_000, 0.25));
    let zero_before = ZeroReading {
        cell_mean: Some(128_125.0),
        current_a: Some(0.05),
        wake_pa: Some(0.375),
    };
    let means = sums.means(Some(&zero_before));
    // 128,040 counts against the zero before's 128,125: 85 counts, 0.085 g.
    assert!(close_some(means.thrust_g, 0.085), "{:?}", means.thrust_g);
    assert!(close_some(means.wake_pa, 0.375), "{:?}", means.wake_pa);
    // The silence, before any zero, reads its wake as read too.
    let mut silence = WindowSums::new(
        Window {
            kind: WindowKind::Silence,
            ..window
        },
        &fixtures::calibrated(),
    );
    silence.add_record(&wake_line(20_100_000, 0.5));
    assert!(close_some(silence.means(None).wake_pa, 0.5));
    assert_eq!(silence.means(None).thrust_g, None);
}

/// **The silence after's row**, reckoned from the zero after as every window from the last zero:
/// its wake as read, as a zero's and the silence's; its thrust the cell's drift since the zero
/// after; its power less the armed ESC's idle draw a little below zero, the ESC now disarmed.
#[test]
fn the_silence_afters_wake_is_as_read() {
    let window = Window {
        kind: WindowKind::SilenceAfter,
        start_us: 20_000_000,
        end_us: 30_000_000,
        recording: Some(25),
    };
    let mut sums = WindowSums::new(window, &fixtures::calibrated());
    sums.add_record(&wake_line(20_100_000, 0.5));
    sums.add_record(&cell_line(20_200_000, 128_050));
    // 100 shunt steps over 10 mΩ, 25 mA, at 9 V.
    sums.add_record(&ina226_line(20_300_000, 7200, 100));
    let zero_after = ZeroReading {
        cell_mean: Some(128_125.0),
        current_a: Some(0.05),
        wake_pa: Some(0.375),
    };
    let means = sums.means(Some(&zero_after));
    assert!(close_some(means.wake_pa, 0.5), "{:?}", means.wake_pa);
    // 128,050 counts against the zero after's 128,125: 75 counts, 0.075 g.
    assert!(close_some(means.thrust_g, 0.075), "{:?}", means.thrust_g);
    // 9 V × 0.025 A less 9 V × the zero's 0.05 A.
    assert!(
        close_some(means.power_less_idle_w, -0.225),
        "{:?}",
        means.power_less_idle_w
    );
}

// --- the room -------------------------------------------------------------------------------------

/// **The energy mean of levels**: the level of their mean power. Equal levels give themselves; 40
/// and 43 dB give 41.754 dB, nearer the louder; one level is its own mean; none has no mean.
#[test]
fn the_energy_mean_of_levels() {
    assert!(close_some(window::energy_mean_db(&[40.0, 40.0]), 40.0));
    match window::energy_mean_db(&[40.0, 43.0]) {
        Some(mean_db) => assert!((mean_db - 41.754).abs() < 0.001, "{mean_db}"),
        None => panic!("no mean"),
    }
    assert!(close_some(window::energy_mean_db(&[65.0]), 65.0));
    assert_eq!(window::energy_mean_db(&[]), None);
}

/// **A window's levels, per position**, in `Position::ALL`'s order: `None` where there is none.
#[test]
fn a_windows_levels_are_kept_per_position() {
    let means = experiment::Means {
        sound_top_dba: Some(38.212),
        sound_bottom_dba: Some(37.4),
        ..experiment::Means::default()
    };
    assert_eq!(
        window::sound_levels(&means),
        [Some(38.212), None, Some(37.4)]
    );
}

/// **The room compares the two silences** at each position recorded in both: the top 4 dB louder,
/// 65 to 69 dB(A), their floor 67.445 dB(A), changed; the plane half a decibel louder, not; the
/// bottom, which had no level in the silence, left out.
#[test]
fn the_room_noise_compares_the_two_silences() {
    let before = [Some(65.0), Some(65.0), None];
    let after = [Some(69.0), Some(65.5), Some(60.0)];
    let room = window::room_noise(&before, &after, &Position::ALL);
    assert_eq!(room.len(), 2, "{room:?}");
    let top = room[0];
    assert_eq!(top.position, Position::Top);
    assert_eq!((top.before_dba, top.after_dba), (65.0, 69.0));
    assert!((top.floor_dba - 67.445).abs() < 0.001, "{}", top.floor_dba);
    assert!(close(top.change_db, 4.0), "{}", top.change_db);
    assert!(top.changed);
    let plane = room[1];
    assert_eq!(plane.position, Position::Plane);
    assert!(close(plane.change_db, 0.5), "{}", plane.change_db);
    assert!(!plane.changed);
}

/// **3 dB exactly is not a change**: a change is *more* than 3 dB, louder or quieter.
#[test]
fn three_db_exactly_is_not_a_change() {
    // The top's level in the silence, 65 dB(A), against `after_dba` in the silence after.
    let changed = |after_dba: f64| {
        let room = window::room_noise(
            &[Some(65.0), None, None],
            &[Some(after_dba), None, None],
            &[Position::Top],
        );
        assert_eq!(room.len(), 1);
        room[0].changed
    };
    assert!(!changed(68.0));
    assert!(!changed(62.0));
    assert!(changed(68.001));
    assert!(changed(61.999));
}

/// **A position not recorded has no room**: one the run did not record, though both its levels
/// are given, and one with a level in one silence only; the rest in `Position::ALL`'s order
/// whatever the order of the positions recorded.
#[test]
fn a_position_not_recorded_has_no_room_noise() {
    let both = [Some(40.0), Some(41.0), Some(42.0)];
    let mut positions = Vec::new();
    for noise in window::room_noise(&both, &both, &[Position::Bottom, Position::Top]) {
        positions.push(noise.position);
    }
    assert_eq!(positions, [Position::Top, Position::Bottom]);
    let room = window::room_noise(
        &[Some(40.0), None, Some(42.0)],
        &[None, Some(41.0), Some(42.0)],
        &Position::ALL,
    );
    assert_eq!(room.len(), 1);
    assert_eq!(room[0].position, Position::Bottom);
    assert!(window::room_noise(&both, &both, &[]).is_empty());
}

/// **A sum of 24-bit counts stays exact**: the HX711's rails, far apart, give the mean and the
/// deviation to the count, where squares summed in `f64` would have lost the last digits.
#[test]
fn the_cell_s_sums_stay_exact_at_its_rails() {
    let window = dwell_window(0, 1_000_000);
    let mut sums = WindowSums::new(window, &fixtures::calibrated());
    // The HX711's 24-bit count runs from −8,388,608 to 8,388,607.
    sums.add_record(&cell_line(200_000, 8_388_607));
    sums.add_record(&cell_line(300_000, -8_388_608));
    let means = sums.means(None);
    assert_eq!(means.cell_mean, Some(-0.5));
    assert_eq!(means.cell_deviation, Some(8_388_607.5));
}

/// **The flags points.csv takes from the lines**: `throttle_limited`, from a line that counts in
/// the window; one before it does not carry over.
#[test]
fn throttle_limited_is_gathered_from_the_lines_in_the_window() {
    let mut sums = WindowSums::new(dwell_window(1_000_000, 2_000_000), &fixtures::calibrated());
    let limited = Flags::of(&[Flag::ThrottleLimited, Flag::WatchArmed]);
    sums.add_record(&Telemetry {
        flags: limited,
        ..line(1_000_000)
    });
    assert_eq!(sums.flags(), Flags::none());
    sums.add_record(&Telemetry {
        flags: limited,
        ..line(1_500_000)
    });
    assert_eq!(sums.flags(), Flags::of(&[Flag::ThrottleLimited]));
}

/// **No sample, no mean**: an empty window has every mean empty and no samples, never a zero.
#[test]
fn an_empty_window_has_no_means() {
    let sums = WindowSums::new(dwell_window(0, 1_000_000), &fixtures::calibrated());
    let zero = ZeroReading {
        cell_mean: Some(128_125.0),
        current_a: Some(0.05),
        wake_pa: Some(0.25),
    };
    let means = sums.means(Some(&zero));
    assert_eq!(means.samples, 0);
    assert_eq!(means.thrust_g, None);
    assert_eq!(means.cell_mean, None);
    assert_eq!(means.rpm, None);
    assert_eq!(means.supply_v, None);
    assert_eq!(means.power_w, None);
    assert_eq!(means.power_less_idle_w, None);
    assert_eq!(means.wake_pa, None);
    assert_eq!(means.room_pressure_pa, None);
    assert_eq!(means.esc_temperature_c, None);
    assert_eq!(means.sound_top_dba, None);
    assert_eq!(means.vibration_x_mg, None);
}

/// **A read of the room's air in which one part is silent**, as the firmware's are when that part
/// does not answer (readings.rs): its own columns, and those made the room's from it, empty, while
/// the other part's carry their means. First the SHT45 silent through the window -- no room's
/// humidity, no SHT45 of its own or made the room's -- while the BMP280 reads 101,000 and 101,002 Pa
/// at 25 and 26 °C, which with its -3 °C make the room's temperature, 22 and 23 °C; then the BMP280
/// silent -- no pressure, no temperature of its own or made the room's -- while the SHT45 reads 24
/// and 25 °C, 38 and 40 %, the room's 3 °C below. No AHT20 measurement reaches either window, so
/// its four columns are empty in both.
#[test]
fn each_parts_own_reading_is_summed_alone() {
    let parameters = fixtures::calibrated();

    let mut sht45_silent = WindowSums::new(dwell_window(0, 5_000_000), &parameters);
    for (time_us, pressure_pa, bmp280_c) in
        [(1_000_000, 101_000.0, 25.0), (2_000_000, 101_002.0, 26.0)]
    {
        sht45_silent.add_room(&RoomRead {
            time_us,
            pressure_pa: Some(pressure_pa),
            temperature_c: Some(bmp280_c - 3.0),
            humidity_percent: None,
            sht45_temperature_c: None,
            sht45_humidity_percent: None,
            bmp280_temperature_c: Some(bmp280_c),
            sht45_room_temperature_c: None,
            sht45_room_humidity_percent: None,
            bmp280_room_temperature_c: Some(bmp280_c - 3.0),
        });
    }
    let means = sht45_silent.means(None);
    assert!(
        close_some(means.room_pressure_pa, 101_001.0),
        "{:?}",
        means.room_pressure_pa
    );
    assert!(
        close_some(means.bmp280_temperature_c, 25.5),
        "{:?}",
        means.bmp280_temperature_c
    );
    // The room's temperature the BMP280's made the room's; no humidity without the SHT45.
    assert!(
        close_some(means.room_temperature_c, 22.5),
        "{:?}",
        means.room_temperature_c
    );
    assert!(
        close_some(means.bmp280_room_temperature_c, 22.5),
        "{:?}",
        means.bmp280_room_temperature_c
    );
    assert_eq!(means.room_humidity_percent, None);
    assert_eq!(means.sht45_temperature_c, None);
    assert_eq!(means.sht45_humidity_percent, None);
    assert_eq!(means.sht45_room_temperature_c, None);
    assert_eq!(means.sht45_room_humidity_percent, None);
    assert_eq!(means.aht20_temperature_c, None);
    assert_eq!(means.aht20_humidity_percent, None);
    assert_eq!(means.aht20_room_temperature_c, None);
    assert_eq!(means.aht20_room_humidity_percent, None);

    let mut bmp280_silent = WindowSums::new(dwell_window(0, 5_000_000), &parameters);
    for (time_us, sht45_c, sht45_percent) in [(1_000_000, 24.0, 38.0), (2_000_000, 25.0, 40.0)] {
        bmp280_silent.add_room(&RoomRead {
            time_us,
            pressure_pa: None,
            temperature_c: Some(sht45_c - 3.0),
            humidity_percent: Some(sht45_percent + 7.0),
            sht45_temperature_c: Some(sht45_c),
            sht45_humidity_percent: Some(sht45_percent),
            bmp280_temperature_c: None,
            sht45_room_temperature_c: Some(sht45_c - 3.0),
            sht45_room_humidity_percent: Some(sht45_percent + 7.0),
            bmp280_room_temperature_c: None,
        });
    }
    let means = bmp280_silent.means(None);
    assert!(
        close_some(means.sht45_temperature_c, 24.5),
        "{:?}",
        means.sht45_temperature_c
    );
    assert!(
        close_some(means.sht45_humidity_percent, 39.0),
        "{:?}",
        means.sht45_humidity_percent
    );
    assert!(
        close_some(means.room_temperature_c, 21.5),
        "{:?}",
        means.room_temperature_c
    );
    assert!(
        close_some(means.room_humidity_percent, 46.0),
        "{:?}",
        means.room_humidity_percent
    );
    assert!(
        close_some(means.sht45_room_temperature_c, 21.5),
        "{:?}",
        means.sht45_room_temperature_c
    );
    assert!(
        close_some(means.sht45_room_humidity_percent, 46.0),
        "{:?}",
        means.sht45_room_humidity_percent
    );
    assert_eq!(means.room_pressure_pa, None);
    assert_eq!(means.bmp280_temperature_c, None);
    assert_eq!(means.bmp280_room_temperature_c, None);
    assert_eq!(means.aht20_temperature_c, None);
    assert_eq!(means.aht20_humidity_percent, None);
    assert_eq!(means.aht20_room_temperature_c, None);
    assert_eq!(means.aht20_room_humidity_percent, None);
}

/// **A window in which the SHT45 is lost, and one in which it comes back**: each read counts for
/// the part that gave it, so the room's mean mixes the two parts' reads in that window alone and
/// says so through the parts' own columns -- the SHT45's holding only the reads it gave -- while
/// the window before and the window after hold one part's each. The SHT45 reads 25 °C, the room's
/// 22 °C with its -3 °C; the BMP280 25.5 °C, the room's 22.5 °C with its own -3 °C.
#[test]
fn a_window_across_the_sht45s_loss_mixes_that_window_alone() {
    let parameters = fixtures::calibrated();
    // One read a second, the SHT45 there at `answers`, as readings.rs makes them.
    let read = |time_us: i64, answers: bool| {
        let sht45_c = match answers {
            true => Some(25.0f32),
            false => None,
        };
        let sht45_room_c = match sht45_c {
            Some(own_c) => Some(own_c - 3.0),
            None => None,
        };
        let bmp280_room_c = Some(25.5f32 - 3.0);
        // The room's: the SHT45's while it answers, else the BMP280's (air.rs).
        let room_c = match sht45_room_c {
            Some(sht45) => Some(sht45),
            None => bmp280_room_c,
        };
        RoomRead {
            time_us,
            pressure_pa: Some(101_000.0),
            temperature_c: room_c,
            humidity_percent: match answers {
                true => Some(45.0),
                false => None,
            },
            sht45_temperature_c: sht45_c,
            sht45_humidity_percent: match answers {
                true => Some(38.0),
                false => None,
            },
            bmp280_temperature_c: Some(25.5),
            sht45_room_temperature_c: sht45_room_c,
            sht45_room_humidity_percent: match answers {
                true => Some(45.0),
                false => None,
            },
            bmp280_room_temperature_c: bmp280_room_c,
        }
    };
    // Before the loss: the SHT45 through the window.
    let mut before = WindowSums::new(dwell_window(0, 4_000_000), &parameters);
    // The loss's window: the SHT45 answers the first two reads, not the last two.
    let mut across = WindowSums::new(dwell_window(4_000_000, 8_000_000), &parameters);
    // After: the SHT45 silent throughout, the room's the BMP280's.
    let mut after = WindowSums::new(dwell_window(8_000_000, 12_000_000), &parameters);
    for second in 0..12i64 {
        let answers = second < 6;
        let room = read(second * 1_000_000, answers);
        before.add_room(&room);
        across.add_room(&room);
        after.add_room(&room);
    }
    let before = before.means(None);
    assert!(close_some(before.room_temperature_c, 22.0));
    assert!(close_some(before.sht45_room_temperature_c, 22.0));
    assert!(close_some(before.sht45_temperature_c, 25.0));
    let across = across.means(None);
    // Two reads of 22 °C and two of 22.5 °C.
    assert!(
        close_some(across.room_temperature_c, 22.25),
        "{:?}",
        across.room_temperature_c
    );
    assert!(close_some(across.sht45_temperature_c, 25.0));
    assert!(close_some(across.sht45_room_temperature_c, 22.0));
    assert!(close_some(across.bmp280_room_temperature_c, 22.5));
    assert!(close_some(across.room_humidity_percent, 45.0));
    let after = after.means(None);
    assert!(close_some(after.room_temperature_c, 22.5));
    assert!(close_some(after.bmp280_room_temperature_c, 22.5));
    assert_eq!(after.sht45_temperature_c, None);
    assert_eq!(after.sht45_room_temperature_c, None);
    assert_eq!(after.room_humidity_percent, None);
}

/// **window.rs's interface, held still** (tests/types.rs says how): the window rules, the means
/// and the room. Clippy would have the room's long signature named with a `type` alias, but here
/// it is spelled out whole on purpose, as the signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn window_keeps_its_signatures() {
    use experiment::window::{self, WindowSums};
    use experiment::{
        Flags, Means, Position, RecordingsBack, RoomNoise, RoomRead, RunParameters, SpeedSample,
        Telemetry, Window, ZeroReading,
    };
    let _: [i64; 2] = [window::CELL_COVERS_US, window::INA226_COVERS_US];
    let _: [f64; 4] = [
        window::ZERO_DRIFT_G,
        window::BUS_VOLTS_PER_STEP,
        window::SHUNT_VOLTS_PER_STEP,
        window::ROOM_CHANGE_DB,
    ];
    let _: fn(&[f64]) -> Option<f64> = window::energy_mean_db;
    let _: fn(&Means) -> [Option<f64>; 3] = window::sound_levels;
    let _: fn(&[Option<f64>; 3], &[Option<f64>; 3], &[Position]) -> Vec<RoomNoise> =
        window::room_noise;
    let _: usize = window::SIGNIFICANT_DIGITS;
    let _: fn(&Window, i64) -> bool = window::cell_counts;
    let _: fn(&Window, i64) -> bool = window::ina226_counts;
    let _: fn(&Window, i64, i64) -> bool = window::line_counts;
    let _: fn(&Window, i64) -> bool = window::inside;
    let _: fn(u16) -> f64 = window::volts;
    let _: fn(i16, f32) -> f64 = window::amperes;
    let _: fn(f64, f64, f32) -> f64 = window::thrust_g;
    let _: fn(f64, &RunParameters) -> Option<f64> = window::weighed_mass_g;
    let _: fn(&[f64], f32) -> bool = window::zero_drift;
    let _: fn(f64) -> String = window::six_significant_digits;
    let _: fn(Window, &RunParameters) -> WindowSums = WindowSums::new;
    let _: fn(&mut WindowSums, &Telemetry) = WindowSums::add_record;
    let _: fn(&mut WindowSums, &SpeedSample) = WindowSums::add_speed;
    let _: fn(&mut WindowSums, &RoomRead) = WindowSums::add_room;
    let _: fn(&mut WindowSums, &Aht20Read) = WindowSums::add_aht20;
    let _: fn(&mut WindowSums, &RecordingsBack) = WindowSums::add_recordings;
    let _: fn(&WindowSums) -> bool = WindowSums::complete;
    let _: fn(&WindowSums) -> Flags = WindowSums::flags;
    let _: for<'a, 'b> fn(&'a WindowSums, Option<&'b ZeroReading>) -> Means = WindowSums::means;
}
