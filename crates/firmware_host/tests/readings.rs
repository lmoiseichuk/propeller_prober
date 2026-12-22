//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's readings.rs on the desktop**: each room sensor's reading made the room's with
//! its own offset, in the one place the board does it (protocol.md, "config.json", the
//! `calibration` row; "Analysis", the room's air). The bench's three among the electronics -- the
//! SHT45 at 28.06 °C and 41.2 %, the BMP280's die at 27.71 °C, the AHT20 at 27.46 °C and 43.0 % --
//! with the bench's offsets, -3 °C for the SHT45 and the BMP280 and none for the AHT20. Each value
//! made the room's is worked again at once when an offset changes, and goes when its part is lost;
//! the room's temperature is the SHT45's while it answers, the BMP280's while it does not, the
//! SHT45's again when it is back, and none without either; the room's humidity is the SHT45's
//! alone; the AHT20's is never the room's.

use experiment::air::{self, RoomSensor};
use firmware_host::readings::{Readings, Room, TemperatureOffsets};

/// Within a hundred-thousandth of a degree or a percent: the sums are of `f32`s.
fn near(actual: Option<f32>, expected: f32) {
    match actual {
        Some(value) => assert!((value - expected).abs() < 1e-4, "{value} is not {expected}"),
        None => panic!("none, where {expected} was expected"),
    }
}

/// The bench's offsets: -3 °C for the SHT45 and the BMP280, none for the AHT20.
const BENCH: TemperatureOffsets = TemperatureOffsets {
    sht45_c: -3.0,
    bmp280_c: -3.0,
    aht20_c: 0.0,
};

/// A board's readings with the bench's offsets in use and the SHT45's and the BMP280's first
/// readings in, as the bus's owner publishes them a second after boot.
fn the_bench() -> Readings {
    let mut readings = Readings::new();
    readings.use_temperature_offsets(BENCH);
    readings.room.bmp280_read(101_325.0, 27.71, 1_000_000);
    readings.room.sht45_read(28.06, 41.2, 1_010_000);
    readings
}

/// **Nothing read, nothing made the room's**: a board just booted has no room's temperature, no
/// part named for it, and no offsets but none.
#[test]
fn nothing_is_the_rooms_before_a_reading() {
    let readings = Readings::new();
    let room = readings.room;
    assert_eq!(room.temperature_c, None);
    assert_eq!(room.temperature_from, None);
    assert_eq!(room.humidity_percent, None);
    assert_eq!(room.sht45_room_temperature_c, None);
    assert_eq!(room.bmp280_room_temperature_c, None);
    assert_eq!(room.offsets, TemperatureOffsets::NONE);
    assert_eq!(readings.aht20, None);
}

/// **Each part made the room's with its own offset**: the SHT45's temperature and humidity, the
/// BMP280's temperature, each as air.rs works it, and the room's the SHT45's, named so.
#[test]
fn each_part_is_made_the_rooms_with_its_own_offset() {
    let room = the_bench().room;
    near(room.sht45_room_temperature_c, 25.06);
    let sht45 = air::room_air(28.06, 41.2, -3.0);
    assert_eq!(
        room.sht45_room_humidity_percent,
        Some(sht45.humidity_percent)
    );
    near(room.bmp280_room_temperature_c, 24.71);
    // The room's: the SHT45's, its humidity too.
    assert_eq!(room.temperature_c, room.sht45_room_temperature_c);
    assert_eq!(room.temperature_from, Some(RoomSensor::Sht45));
    assert_eq!(room.humidity_percent, Some(sht45.humidity_percent));
    // Each part's own kept as it measured it beside them.
    assert_eq!(room.sht45_temperature_c, Some(28.06));
    assert_eq!(room.sht45_humidity_percent, Some(41.2));
    assert_eq!(room.bmp280_temperature_c, Some(27.71));
    assert_eq!(room.pressure_pa, Some(101_325.0));
}

/// **An offset changed is worked again at once**, before the next reading: each part's value made
/// the room's and the room's with it, from the parts' last readings, which stay as they were. The
/// AHT20's last reading too, which keeps its time and is not counted again.
#[test]
fn a_changed_offset_is_worked_again_at_once() {
    let mut readings = the_bench();
    readings.aht20_read(1_500_000, 27.46, 43.0);
    assert_eq!(readings.aht20_reads, 1);
    let aht20 = readings.aht20.expect("an AHT20 reading");
    // No offset for the AHT20 on the bench: its own two values back exactly.
    assert_eq!(aht20.room_temperature_c, 27.46);
    assert_eq!(aht20.room_humidity_percent, 43.0);

    let later = TemperatureOffsets {
        sht45_c: -2.5,
        bmp280_c: -2.65,
        aht20_c: -2.4,
    };
    readings.use_temperature_offsets(later);
    let room = readings.room;
    assert_eq!(room.offsets, later);
    near(room.sht45_room_temperature_c, 25.56);
    assert_eq!(
        room.sht45_room_humidity_percent,
        Some(air::room_air(28.06, 41.2, -2.5).humidity_percent)
    );
    near(room.bmp280_room_temperature_c, 25.06);
    near(room.temperature_c, 25.56);
    assert_eq!(room.sht45_temperature_c, Some(28.06));
    assert_eq!(room.bmp280_temperature_c, Some(27.71));
    let aht20 = readings.aht20.expect("an AHT20 reading");
    let made = air::room_air(27.46, 43.0, -2.4);
    assert_eq!(aht20.room_temperature_c, made.temperature_c);
    assert_eq!(aht20.room_humidity_percent, made.humidity_percent);
    assert_eq!(aht20.temperature_c, 27.46);
    assert_eq!(aht20.humidity_percent, 43.0);
    assert_eq!(aht20.time_us, 1_500_000);
    // The same reading, worked again: no new measurement for a run's windows.
    assert_eq!(readings.aht20_reads, 1);

    // The next AHT20 reading is made the room's with the offset now in use.
    readings.aht20_read(3_500_000, 27.5, 42.0);
    let aht20 = readings.aht20.expect("an AHT20 reading");
    assert_eq!(
        aht20.room_temperature_c,
        air::room_temperature_c(27.5, -2.4)
    );
    assert_eq!(readings.aht20_reads, 2);
}

/// **The SHT45 lost, and back**: its own and its made the room's go; the room's temperature is the
/// BMP280's, named so, and the room has no humidity; when the SHT45 answers again the room's is
/// its own once more. Then the BMP280 lost too: no room's temperature at all, the setup's typed one
/// then the only one; and the BMP280 back alone gives it again.
#[test]
fn the_rooms_temperature_is_the_bmp280s_while_the_sht45_is_silent() {
    let mut readings = the_bench();
    readings.room.sht45_lost();
    let room = readings.room;
    assert_eq!(room.sht45_temperature_c, None);
    assert_eq!(room.sht45_room_temperature_c, None);
    assert_eq!(room.sht45_room_humidity_percent, None);
    near(room.temperature_c, 24.71);
    assert_eq!(room.temperature_c, room.bmp280_room_temperature_c);
    assert_eq!(room.temperature_from, Some(RoomSensor::Bmp280));
    assert_eq!(room.humidity_percent, None);

    // An offset changed while the SHT45 is silent moves the BMP280's, and so the room's.
    readings.use_temperature_offsets(TemperatureOffsets {
        bmp280_c: -2.0,
        ..BENCH
    });
    near(readings.room.temperature_c, 25.71);
    assert_eq!(readings.room.temperature_from, Some(RoomSensor::Bmp280));
    readings.use_temperature_offsets(BENCH);

    // Back: the SHT45's again, its humidity the room's.
    readings.room.sht45_read(28.0, 41.0, 5_000_000);
    let room = readings.room;
    near(room.temperature_c, 25.0);
    assert_eq!(room.temperature_from, Some(RoomSensor::Sht45));
    assert_eq!(
        room.humidity_percent,
        Some(air::room_air(28.0, 41.0, -3.0).humidity_percent)
    );

    // Both lost: nothing for the room.
    readings.room.sht45_lost();
    readings.room.bmp280_lost();
    let room = readings.room;
    assert_eq!(room.temperature_c, None);
    assert_eq!(room.temperature_from, None);
    assert_eq!(room.humidity_percent, None);
    assert_eq!(room.pressure_pa, None);
    assert_eq!(room.bmp280_temperature_c, None);
    assert_eq!(room.bmp280_room_temperature_c, None);

    // The BMP280 back alone: the room's again, its.
    readings.room.bmp280_read(101_300.0, 27.0, 7_000_000);
    near(readings.room.temperature_c, 24.0);
    assert_eq!(readings.room.temperature_from, Some(RoomSensor::Bmp280));
}

/// **The BMP280 lost while the SHT45 answers**: its pressure, its own temperature and its made the
/// room's go, and the room's temperature stays the SHT45's.
#[test]
fn the_bmp280_lost_leaves_the_sht45s_room() {
    let mut readings = the_bench();
    readings.room.bmp280_lost();
    let room = readings.room;
    assert_eq!(room.pressure_pa, None);
    assert_eq!(room.bmp280_temperature_c, None);
    assert_eq!(room.bmp280_room_temperature_c, None);
    near(room.temperature_c, 25.06);
    assert_eq!(room.temperature_from, Some(RoomSensor::Sht45));
    // Its last moment stays, for `sensor`'s age.
    assert_eq!(room.bmp280_us, Some(1_000_000));
}

/// **The BMP280's offset reaches its temperature alone**: its pressure is as read, whatever the
/// offset, as the driver compensated it with the die's own temperature.
#[test]
fn the_bmp280s_offset_never_moves_its_pressure() {
    let mut readings = the_bench();
    assert_eq!(readings.room.pressure_pa, Some(101_325.0));
    readings.use_temperature_offsets(TemperatureOffsets {
        bmp280_c: 9.5,
        ..BENCH
    });
    assert_eq!(readings.room.pressure_pa, Some(101_325.0));
    assert_eq!(readings.room.bmp280_temperature_c, Some(27.71));
}

/// **The AHT20 is never the room's**: whatever its reading and its offset, the room's temperature
/// and humidity stay the SHT45's, or the BMP280's temperature, or none.
#[test]
fn the_aht20_is_never_the_rooms() {
    let mut readings = Readings::new();
    readings.use_temperature_offsets(BENCH);
    readings.aht20_read(1_000_000, 27.46, 43.0);
    assert_eq!(readings.room.temperature_c, None);
    assert_eq!(readings.room.humidity_percent, None);
    assert_eq!(readings.room.temperature_from, None);
    readings.room.bmp280_read(101_325.0, 27.71, 2_000_000);
    assert_eq!(readings.room.temperature_from, Some(RoomSensor::Bmp280));
}

/// **The reads counted, and a room taken is a copy**: each read's end counted and timed, for a
/// run's windows, and the main loop's copy keeps what it took while the shared one moves on.
#[test]
fn a_room_is_a_copy_and_reads_end_counted() {
    let mut room = Room::new();
    room.read_ended(1_000_000);
    room.read_ended(2_000_000);
    assert_eq!(room.reads, 2);
    assert_eq!(room.read_us, Some(2_000_000));
    // `Room` is `Copy`: the main loop's copy keeps what it took while the shared one moves on.
    let taken = room;
    room.bmp280_read(101_325.0, 27.71, 3_000_000);
    assert_eq!(taken.temperature_c, None);
    assert_eq!(room.temperature_from, Some(RoomSensor::Bmp280));
}
