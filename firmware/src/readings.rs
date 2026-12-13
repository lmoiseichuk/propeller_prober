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

/// The room's air as last read: `None` for a part that has not answered.
#[derive(Clone, Copy, Default)]
pub struct Room {
    /// The BMP280's pressure, in Pa, as read: its offset is the analyzer's.
    pub pressure_pa: Option<f32>,
    /// The SHT45's temperature, in °C.
    pub temperature_c: Option<f32>,
    /// The SHT45's relative humidity, in %.
    pub humidity_percent: Option<f32>,
}

/// One packet from the ESC's telemetry pad (the KISS format: 10 bytes).
#[derive(Clone, Copy)]
pub struct EscPacket {
    /// Microseconds since boot when its last byte arrived.
    pub time_us: i64,
    /// The ESC's own temperature: its MCU's die, in °C.
    pub temperature_c: u8,
    /// Its voltage, in mV, from its 10 mV steps.
    pub voltage_mv: u32,
    /// Its current, in mA, from its 10 mA steps.
    pub current_ma: u32,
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
    /// The latest good packet from the ESC's telemetry pad.
    pub esc: Option<EscPacket>,
    /// How many good packets there have been since boot.
    pub esc_count: u32,
    /// Packets dropped for their checksum since boot.
    pub esc_bad: u32,
    /// An I2C transfer failed since the main loop last looked: the `i2c_error` flag.
    pub i2c_error: bool,
}

impl Readings {
    /// Nothing read yet. A `const fn`, so the shared copy below can be built
    /// at compile time, with no lazy initialisation.
    const fn new() -> Readings {
        Readings {
            ina226: None,
            ina226_count: 0,
            ina226_second: VecDeque::new(),
            ina226_answering: false,
            room: Room { pressure_pa: None, temperature_c: None, humidity_percent: None },
            esc: None,
            esc_count: 0,
            esc_bad: 0,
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
