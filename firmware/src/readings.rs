//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! What the sensors last read, shared between the threads that read them and
//! the main loop that prints them and acts on them.
//!
//! One `Mutex` around plain data: every writer holds it for a few assignments,
//! and the main loop takes a copy of what it needs and lets go, so nobody
//! waits on a bus transfer while holding it.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

// Each room sensor's reading made the room's: its temperature plus its own offset from config.json,
// a humidity moved to that temperature, and the room's temperature the SHT45's, else the BMP280's
// (crates/experiment's air.rs, where `cargo test` runs the arithmetic).
use experiment::air::{self, RoomSensor};
use experiment::supply::Second;

/// One INA226 result: its two registers as read, and when it was ready.
#[derive(Clone, Copy)]
pub struct Ina226Result {
    /// Microseconds since boot when the board saw the result ready.
    pub time_us: i64,
    /// The bus voltage register: 1.25 mV a step.
    pub bus_raw: u16,
    /// The shunt voltage register: 2.5 µV a step, signed.
    pub shunt_raw: i16,
    /// Whether `time_us` is when the result became ready. The first result
    /// after the INA226 resumes was ready at some moment in the gap, so it
    /// counts for the supply and the limits but is not printed as a timed
    /// sample in a telemetry line.
    pub stamped: bool,
}

impl Ina226Result {
    /// The supply's voltage at the INA226, in mV.
    pub fn bus_mv(&self) -> f32 {
        self.bus_raw as f32 * 1.25
    }

    /// The current through the shunt, in mA: I = raw × 2.5 µV ÷ R, which with R
    /// in mΩ is raw × 2.5 ÷ R mA.
    pub fn current_ma(&self, shunt_milliohm: f32) -> f32 {
        self.shunt_raw as f32 * 2.5 / shunt_milliohm
    }
}

/// **The three room sensors' temperature offsets in use**, in °C, each the room's temperature less
/// the part's own, from config.json's `calibration`: `sht45_c` its `room_temperature_offset_c`,
/// `bmp280_c` its `bmp280_temperature_offset_c`, `aht20_c` its `aht20_temperature_offset_c` -- 0
/// until the file is read and wherever one cannot be taken (console.rs, `use_config`). A struct
/// with a name for each, rather than three `f32`s in a row, so that no call can put one part's in
/// another's place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemperatureOffsets {
    pub sht45_c: f32,
    pub bmp280_c: f32,
    pub aht20_c: f32,
}

impl TemperatureOffsets {
    /// None set: each part's own temperature. A `const`, as [`Readings::new`] is built at compile
    /// time.
    pub const NONE: TemperatureOffsets = TemperatureOffsets { sht45_c: 0.0, bmp280_c: 0.0, aht20_c: 0.0 };
}

/// The room's air as last read: `None` for a part that has not answered.
///
/// **`temperature_c` and `humidity_percent` are the room's**, made here from the parts' own readings
/// with config.json's offsets (crates/experiment's air.rs), in this one place: the temperature the
/// SHT45's plus its offset while the SHT45 answers, else the BMP280's plus its own, and
/// `temperature_from` names the part; the humidity the SHT45's alone, moved to its temperature made
/// the room's. Every reader of the room takes them -- `get room_temperature_c`, an experiment's
/// points.csv and its config.json at Start, the setup's check -- so that the offsets are applied
/// nowhere else. Each part's own reading stays beside them, and each made the room's on its own,
/// for `sensor` and for points.csv's own columns, so that the three can be checked against a
/// reference and against each other.
#[derive(Clone, Copy)]
pub struct Room {
    /// The BMP280's pressure, in Pa, as read: its offset is the analyzer's.
    pub pressure_pa: Option<f32>,
    /// The room's temperature, in °C: the SHT45's made the room's while it answers, else the
    /// BMP280's; and which of the two it is.
    pub temperature_c: Option<f32>,
    pub temperature_from: Option<RoomSensor>,
    /// The room's relative humidity, in %: the SHT45's at its temperature made the room's.
    pub humidity_percent: Option<f32>,
    /// **The SHT45's own reading**, as it measured it among the electronics, and when, µs since
    /// boot.
    pub sht45_temperature_c: Option<f32>,
    pub sht45_humidity_percent: Option<f32>,
    pub sht45_us: Option<i64>,
    /// **The SHT45's reading made the room's** with its offset: the room's own while it answers.
    pub sht45_room_temperature_c: Option<f32>,
    pub sht45_room_humidity_percent: Option<f32>,
    /// **The offsets in use** ([`TemperatureOffsets`]).
    pub offsets: TemperatureOffsets,
    /// **The BMP280's own temperature**, its die's among the electronics, which its pressure's
    /// compensation needs, and when it was read, µs since boot. Its offset reaches only its
    /// temperature made the room's, below, never the compensation (sensors.rs).
    pub bmp280_temperature_c: Option<f32>,
    pub bmp280_us: Option<i64>,
    /// **The BMP280's temperature made the room's** with its offset: the room's while the SHT45 is
    /// silent.
    pub bmp280_room_temperature_c: Option<f32>,
    /// **The once-a-second reads so far, and when the last ended**: an
    /// experiment's window takes the reads inside it (protocol.md,
    /// "Analysis", the room's air), each told from the last by the count.
    pub reads: u32,
    pub read_us: Option<i64>,
}

impl Room {
    /// Nothing read, no offset. A `const fn`, as [`Readings::new`] is built at compile time.
    pub const fn new() -> Room {
        Room {
            pressure_pa: None,
            temperature_c: None,
            temperature_from: None,
            humidity_percent: None,
            sht45_temperature_c: None,
            sht45_humidity_percent: None,
            sht45_us: None,
            sht45_room_temperature_c: None,
            sht45_room_humidity_percent: None,
            offsets: TemperatureOffsets::NONE,
            bmp280_temperature_c: None,
            bmp280_us: None,
            bmp280_room_temperature_c: None,
            reads: 0,
            read_us: None,
        }
    }

    /// **One read of the room's air ended**, whatever each part answered.
    pub fn read_ended(&mut self, time_us: i64) {
        self.reads = self.reads.wrapping_add(1);
        self.read_us = Some(time_us);
    }

    /// **An SHT45 reading**, at `time_us`: kept as measured, and made the room's with its offset.
    pub fn sht45_read(&mut self, temperature_c: f32, humidity_percent: f32, time_us: i64) {
        self.sht45_temperature_c = Some(temperature_c);
        self.sht45_humidity_percent = Some(humidity_percent);
        self.sht45_us = Some(time_us);
        self.make_the_sht45s();
        self.choose_the_rooms();
    }

    /// **The SHT45 silent**: its reading goes, its made the room's with it, and the room's
    /// temperature becomes the BMP280's, if it answers; the room's humidity goes.
    pub fn sht45_lost(&mut self) {
        self.sht45_temperature_c = None;
        self.sht45_humidity_percent = None;
        self.make_the_sht45s();
        self.choose_the_rooms();
    }

    /// **A BMP280 reading**, at `time_us`: its pressure as read, its own temperature as the
    /// compensation gave it, and that made the room's with its offset.
    pub fn bmp280_read(&mut self, pressure_pa: f32, temperature_c: f32, time_us: i64) {
        self.pressure_pa = Some(pressure_pa);
        self.bmp280_temperature_c = Some(temperature_c);
        self.bmp280_us = Some(time_us);
        self.make_the_bmp280s();
        self.choose_the_rooms();
    }

    /// **The BMP280 silent**: its pressure and its temperature go, and with them a room's
    /// temperature that was its own.
    pub fn bmp280_lost(&mut self) {
        self.pressure_pa = None;
        self.bmp280_temperature_c = None;
        self.make_the_bmp280s();
        self.choose_the_rooms();
    }

    /// **The offsets from now on**: every value made the room's worked again at once from the
    /// parts' last readings, so that a `get room_temperature_c` or a `sensor` right after
    /// `config set` already has them, rather than at the next read, up to a second later.
    fn use_offsets(&mut self, offsets: TemperatureOffsets) {
        self.offsets = offsets;
        self.make_the_sht45s();
        self.make_the_bmp280s();
        self.choose_the_rooms();
    }

    // **Each part made the room's by its own function**, and the room's chosen after, so that a
    // part's reading works again only its own values: the once-a-second read takes the BMP280 and
    // then the SHT45, and the SHT45's humidity, two `exp` in `f64`, which the P4's single-precision
    // FPU leaves to software, is worked once a read, on its own reading, never again on the
    // BMP280's.

    /// **The SHT45's reading made the room's** with its offset: its temperature and humidity --
    /// without a humidity, which the SHT45 always gives with its temperature, the temperature
    /// alone -- none without a reading (air.rs, `room_air`).
    fn make_the_sht45s(&mut self) {
        // A tuple of places on the left of `=`, a destructuring assignment: each field takes its
        // half of the pair the `match` answers, so the two are always set together.
        (self.sht45_room_temperature_c, self.sht45_room_humidity_percent) = match (self.sht45_temperature_c, self.sht45_humidity_percent) {
            (Some(sensor_c), Some(sensor_percent)) => {
                let room = air::room_air(sensor_c, sensor_percent, self.offsets.sht45_c);
                (Some(room.temperature_c), Some(room.humidity_percent))
            }
            (Some(sensor_c), None) => (Some(air::room_temperature_c(sensor_c, self.offsets.sht45_c)), None),
            (None, _) => (None, None),
        };
    }

    /// **The BMP280's temperature made the room's** with its own offset; none without a reading.
    fn make_the_bmp280s(&mut self) {
        self.bmp280_room_temperature_c = match self.bmp280_temperature_c {
            Some(sensor_c) => Some(air::room_temperature_c(sensor_c, self.offsets.bmp280_c)),
            None => None,
        };
    }

    /// **The room's air from the parts made the room's**: its temperature the SHT45's while it has
    /// one, else the BMP280's (air.rs, `room_temperature`), with the part's name; its humidity the
    /// SHT45's alone. A choice between values already made, with no arithmetic of its own.
    fn choose_the_rooms(&mut self) {
        (self.temperature_c, self.temperature_from) = match air::room_temperature(self.sht45_room_temperature_c, self.bmp280_room_temperature_c) {
            Some(room) => (Some(room.temperature_c), Some(room.from)),
            None => (None, None),
        };
        self.humidity_percent = self.sht45_room_humidity_percent;
    }
}

/// **One AHT20 reading**, taken by its self-test, by `sensor command=get`, or every 2 s while an
/// experiment runs, for points.csv's own columns: its own temperature and humidity, and the two made
/// the room's with config.json's `calibration.aht20_temperature_offset_c` ([`Readings::aht20_read`],
/// worked again when the offset changes). Never the room's (sensors.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aht20Reading {
    /// Microseconds since boot when it was read.
    pub time_us: i64,
    pub temperature_c: f32,
    pub humidity_percent: f32,
    pub room_temperature_c: f32,
    pub room_humidity_percent: f32,
}

impl Aht20Reading {
    /// **A reading made the room's with `offset_c`**, the AHT20's own two values as read: its
    /// temperature plus the offset, its humidity moved to that (air.rs, `room_air`).
    pub fn made(time_us: i64, temperature_c: f32, humidity_percent: f32, offset_c: f32) -> Aht20Reading {
        let room = air::room_air(temperature_c, humidity_percent, offset_c);
        Aht20Reading {
            time_us,
            temperature_c,
            humidity_percent,
            room_temperature_c: room.temperature_c,
            room_humidity_percent: room.humidity_percent,
        }
    }
}

/// **What the internal bus's owner last made of one of its parts**, for `sensor command=list`:
/// whether it has answered since boot, and why it does not answer now, in its warning's words,
/// `None` while it does.
#[derive(Clone, Debug, PartialEq)]
pub struct PartHealth {
    pub found: bool,
    pub problem: Option<String>,
}

impl PartHealth {
    /// Not looked at yet. A `const fn`, for [`Readings::new`].
    pub const fn new() -> PartHealth {
        PartHealth { found: false, problem: None }
    }

    /// It answered as it should.
    pub fn answers(&mut self) {
        self.found = true;
        self.problem = None;
    }

    /// It did not, for this reason.
    pub fn fails(&mut self, problem: &str) {
        self.problem = Some(problem.to_string());
    }

    /// It answered, so it is there, but not as it should: the AHT20's frame
    /// whose temperature no bench can have, or whose CRC fails.
    pub fn found_failing(&mut self, problem: &str) {
        self.found = true;
        self.problem = Some(problem.to_string());
    }
}

/// **The internal bus's four parts**, as its owner last saw them, and the BMP280's address once
/// found, 0x76 or 0x77.
#[derive(Clone, Debug, PartialEq)]
pub struct BusParts {
    pub ina226: PartHealth,
    pub bmp280: PartHealth,
    pub bmp280_address: Option<u8>,
    pub sht45: PartHealth,
    pub aht20: PartHealth,
}

impl BusParts {
    const fn new() -> BusParts {
        BusParts {
            ina226: PartHealth::new(),
            bmp280: PartHealth::new(),
            bmp280_address: None,
            sht45: PartHealth::new(),
            aht20: PartHealth::new(),
        }
    }
}

/// One packet from the ESC's telemetry pad (the KISS format: 10 bytes).
#[derive(Clone, Copy)]
pub struct EscPacket {
    /// Microseconds since boot when its last byte arrived.
    pub time_us: i64,
    /// The ESC's own temperature: its MCU's die, in °C.
    pub temperature_c: u8,
    /// Its voltage and current, in mV and mA, from its 10 mV and 10 mA
    /// steps, as it sent them: not measurements on this stand
    /// (drivers/esc_telemetry_packet.rs), so `get` alone shows them, never
    /// the telemetry line.
    pub voltage_mv: u32,
    pub current_ma: u32,
}

/// **One HX711 result**: its 24-bit count, and when it was ready
/// ([`crate::cell`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellSample {
    /// Microseconds since boot when DT fell: the end of its conversion.
    pub time_us: i64,
    /// The count, two's complement, 24 bits.
    pub raw: i32,
    /// Whether `time_us` is when it became ready. A result found ready
    /// without its edge has an unknown moment: it counts for the limits and
    /// is not printed as a timed sample, as an unstamped INA226 result.
    pub stamped: bool,
}

/// **The wake probe's good reads since boot, summed** ([`crate::tower`]): a
/// telemetry line's `wake_pa` is the mean of the reads its period added.
/// Sums since boot rather than a list: the main loop takes the difference
/// between two looks, so the tower's thread never waits for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakeSums {
    pub reads: u32,
    pub raw_sum: i64,
    /// Reads beyond the SDP810's ±500 Pa.
    pub full_scale_reads: u32,
}

impl WakeSums {
    /// Nothing read. A `const fn`, as [`Readings::new`] is built at compile
    /// time.
    pub const fn new() -> WakeSums {
        WakeSums { reads: 0, raw_sum: 0, full_scale_reads: 0 }
    }

    /// One good read, raw. `wrapping_add`: the sums wrap instead of
    /// panicking after weeks, and the difference of two looks stays right
    /// across the wrap.
    pub fn add(&mut self, raw: i16) {
        self.reads = self.reads.wrapping_add(1);
        self.raw_sum = self.raw_sum.wrapping_add(raw as i64);
    }
}

/// **The vibration samples kept since boot, summed per axis**, in the
/// sensor's own axes ([`crate::tower`]): a line's `vibration_mg` comes from
/// the growth of the sums and of the squares' sums.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationSums {
    pub samples: u64,
    pub sum: [i64; 3],
    pub square_sum: [i64; 3],
    /// Samples lost since boot: missed between polls, or dropped.
    pub lost: u64,
    /// Samples at ±16 g since boot.
    pub full_scale: u32,
}

impl VibrationSums {
    /// Nothing kept, as [`WakeSums::new`].
    pub const fn new() -> VibrationSums {
        VibrationSums { samples: 0, sum: [0; 3], square_sum: [0; 3], lost: 0, full_scale: 0 }
    }

    /// One sample kept: its three axes.
    pub fn add(&mut self, axes: [i16; 3]) {
        self.samples = self.samples.wrapping_add(1);
        for (axis, value) in axes.iter().enumerate() {
            let value = *value as i64;
            self.sum[axis] = self.sum[axis].wrapping_add(value);
            self.square_sum[axis] = self.square_sum[axis].wrapping_add(value * value);
        }
    }
}

/// Everything the sensor threads publish.
pub struct Readings {
    /// The latest INA226 result.
    pub ina226: Option<Ina226Result>,
    /// How many results there have been since boot: the main loop tells a new
    /// one by this changing.
    pub ina226_count: u32,
    /// The results of the last second, for the supply's voltage "averaged over
    /// 1 s" (protocol.md, "The supply").
    pub ina226_second: VecDeque<Ina226Result>,
    /// Whether the INA226 answers now.
    pub ina226_answering: bool,
    /// The room's air, each part as last read.
    pub room: Room,
    /// The AHT20's last reading, by a probe, a `sensor` read or a run's measurement.
    pub aht20: Option<Aht20Reading>,
    /// **How many AHT20 readings there have been since boot**: an experiment tells a new one by
    /// this changing, as it tells the room's reads by theirs (sequencer.rs).
    pub aht20_reads: u32,
    /// The internal bus's parts as its owner last saw them.
    pub bus_parts: BusParts,
    /// The latest good packet from the ESC's telemetry pad.
    pub esc: Option<EscPacket>,
    /// How many good packets there have been since boot.
    pub esc_count: u32,
    /// Packets dropped for their checksum since boot.
    pub esc_bad: u32,
    /// The latest HX711 result, and how many there have been since boot:
    /// the main loop tells a new one by the count changing, as the INA226's.
    pub cell: Option<CellSample>,
    pub cell_count: u32,
    /// The wake probe's reads and the vibration sensor's samples, summed.
    pub wake: WakeSums,
    pub vibration: VibrationSums,
    /// An I2C transfer failed since the main loop last looked, on either
    /// bus: the `i2c_error` flag.
    pub i2c_error: bool,
}

impl Readings {
    /// Nothing read yet. A `const fn`, so the shared copy below can be built
    /// at compile time, with no lazy initialisation; public, so that
    /// crates/firmware_host's tests can make one of their own beside it.
    pub const fn new() -> Readings {
        Readings {
            ina226: None,
            ina226_count: 0,
            ina226_second: VecDeque::new(),
            ina226_answering: false,
            room: Room::new(),
            aht20: None,
            aht20_reads: 0,
            bus_parts: BusParts::new(),
            esc: None,
            esc_count: 0,
            esc_bad: 0,
            cell: None,
            cell_count: 0,
            wake: WakeSums::new(),
            vibration: VibrationSums::new(),
            i2c_error: false,
        }
    }

    /// The supply's voltage, the mean of the INA226's results of the second
    /// before `now_us`, in mV; `None` with none in it. **The window ages with
    /// time**, not only with new results, so a silent INA226's last second
    /// never stands for the supply now.
    pub fn supply_mv(&self, now_us: i64) -> Option<f32> {
        let mut sum = 0.0;
        let mut count = 0;
        for result in self.ina226_second.iter().filter(|result| now_us - result.time_us <= 1_000_000) {
            sum += result.bus_mv();
            count += 1;
        }
        match count {
            0 => None,
            count => Some(sum / count as f32),
        }
    }

    /// **The supply's last second**, for the switches' watch and an experiment's guard (the
    /// experiment crate's `supply::Second`): the mean of the INA226's results of the second before
    /// `now_us`, as [`Readings::supply_mv`] gives it, and the lowest of them, which under 4 V says
    /// the supply went in that second; `None` with none in it.
    pub fn supply_second(&self, now_us: i64) -> Option<Second> {
        let mut sum = 0.0;
        let mut count = 0;
        // Infinity, so that the first result is lower; replaced whenever there is one.
        let mut lowest_mv = f32::INFINITY;
        for result in self.ina226_second.iter().filter(|result| now_us - result.time_us <= 1_000_000) {
            let millivolts = result.bus_mv();
            sum += millivolts;
            count += 1;
            lowest_mv = lowest_mv.min(millivolts);
        }
        match count {
            0 => None,
            count => Some(Second { mean_mv: sum / count as f32, lowest_mv }),
        }
    }

    /// **The newest INA226 result's bus voltage**, in mV: the supply now, unaveraged, as fresh as
    /// the last result; `None` before any.
    pub fn newest_supply_mv(&self) -> Option<f32> {
        match self.ina226 {
            Some(result) => Some(result.bus_mv()),
            None => None,
        }
    }

    /// **A new AHT20 reading**, its own temperature and humidity at `time_us`, made the room's with
    /// the AHT20's offset in use, kept as the last and counted. `wrapping_add`: the count wraps
    /// instead of panicking, and a reader tells a new one by its change alone.
    pub fn aht20_read(&mut self, time_us: i64, temperature_c: f32, humidity_percent: f32) {
        self.aht20 = Some(Aht20Reading::made(time_us, temperature_c, humidity_percent, self.room.offsets.aht20_c));
        self.aht20_reads = self.aht20_reads.wrapping_add(1);
    }

    /// **The three room sensors' offsets from now on** (console.rs, `use_config`): the room's air
    /// and each part's reading made the room's worked again at once from the parts' last readings,
    /// the AHT20's last reading too, which keeps its time and is not counted again, as it is no new
    /// measurement: a run's windows count only new ones.
    pub fn use_temperature_offsets(&mut self, offsets: TemperatureOffsets) {
        self.room.use_offsets(offsets);
        if let Some(reading) = self.aht20 {
            self.aht20 = Some(Aht20Reading::made(reading.time_us, reading.temperature_c, reading.humidity_percent, offsets.aht20_c));
        }
    }

    /// Keep a new INA226 result, and drop the ones older than a second.
    pub fn add_ina226(&mut self, result: Ina226Result) {
        self.ina226 = Some(result);
        self.ina226_count = self.ina226_count.wrapping_add(1);
        self.ina226_second.push_back(result);
        while let Some(oldest) = self.ina226_second.front() {
            match result.time_us - oldest.time_us > 1_000_000 {
                true => {
                    self.ina226_second.pop_front();
                }
                false => break,
            }
        }
    }
}

/// The one shared copy.
static READINGS: Mutex<Readings> = Mutex::new(Readings::new());

/// The shared readings, locked.
///
/// **A poisoned lock is taken anyway.** A `Mutex` is poisoned when a thread
/// panics while holding it; the data is plain numbers that cannot be left
/// half-built, and a panic restarts the board anyway, so there is nothing to
/// protect by refusing.
pub fn lock() -> MutexGuard<'static, Readings> {
    match READINGS.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
