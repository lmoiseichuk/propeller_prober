//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The window rules, the means, the zero line, `zero_drift` and the room** (protocol.md,
//! "Analysis"; "Steps"). A window is a silence, a zero or a dwell, `[start_us,
//! end_us)`; a sample counts in it by its own time, by these rules, held here once so that the
//! board and the host's analyzer, which checks the board's numbers to 0.01 %, count the same:
//!
//! | Quantity | From | Counts when |
//! |---|---|---|
//! | Thrust, `cell_mean`, `cell_deviation`, `samples` | the record's `cell_time_us`, `cell_raw` | ready at least 100 ms after the start, as it covers the 100 ms before, and by the end |
//! | Voltage, current, power, power less idle | the record's `ina226_time_us`, `ina226_bus_raw`, `ina226_shunt_raw` | ready at least 68 ms after the start, as it covers 67.7 ms, and by the end |
//! | Speed | the speed samples, weighted by good replies | the line's time at least one `telemetry_period_ms` after the start, and by the end |
//! | Wake | the record's `wake_pa` | the same |
//! | ESC temperature | the record's `esc_time_us`, `esc_temperature_c` | inside the window |
//! | Room | the once-a-second reads: the room's, each part's own and each made the room's | taken inside the window |
//! | AHT20 | its measurements, one every 2 s in a run, its own and made the room's | read inside the window |
//! | Sound | each recording's level, less the position's offset | the recording is the window |
//! | Vibration | the vibration recording's summary | the recording is the window |
//!
//! **Means from integers are exact**: the cell's and the INA226's raw counts are summed as
//! integers, as cell.rs's `Moments` does, and every mean is printed to six significant digits but
//! the cell's mean count, to 0.1 count (record.rs).
//! V = `ina226_bus_raw` × 1.25 mV; I = `ina226_shunt_raw` × 2.5 µV ÷ `shunt_milliohm`; power is
//! the mean of V × I, and power less idle the mean of V × I less V × the last zero's idle current.
//!
//! **The zero line**: thrust = (zero − raw) ÷ `counts_per_gram`, as thrust unloads
//! the cell, the zero being the last zero's `cell_mean`; the idle draw and the wake's zero
//! likewise. Each row is reckoned against the last zero at once, and the straight line from zero
//! to zero is left to the analyzer. **`zero_drift`**: a sweep's zeros more than 0.1 g apart.
//!
//! **"By the end" includes the end.** A reading that covers the time before it was ready counts
//! when all of that time lies in the window: ready at least its span after the start, and no
//! later than the end, as cell.rs's `in_window` has it. A moment, an ESC packet or a room read,
//! counts inside `[start_us, end_us)`. **Which zero a row is reckoned from** is the caller's: the
//! last zero taken before the window, so a zero's own row shows how far the cell drifted since
//! the zero before it, the silence, before any zero, has no thrust, and the silence after is
//! reckoned from the zero after, as every window from the last zero. A silence's wake, as a
//! zero's, is its mean as read (protocol.md, "The CSV files", `wake_pa`).
//!
//! **The room**: each silence's levels, their energy mean -- the room's floor -- and whether the
//! two are more than [`ROOM_CHANGE_DB`] apart at any microphone, which flags the silence after's
//! row `room_changed` (protocol.md, "Steps", the silence after).

use crate::types::{
    Aht20Read, Flag, Flags, Means, Position, RecordingsBack, RoomNoise, RoomRead, RunParameters,
    SpeedSample, Telemetry, VibrationSummary, Window, WindowKind, ZeroReading,
};

/// An HX711 sample covers the 100 ms before it was ready.
pub const CELL_COVERS_US: i64 = 100_000;

/// An INA226 result covers 67.7 ms: 16 averages of a bus and a shunt conversion, 2.116 ms each.
pub const INA226_COVERS_US: i64 = 68_000;

/// A sweep's zeros further apart than this, in g, flag it `zero_drift`.
pub const ZERO_DRIFT_G: f64 = 0.1;

/// The INA226's bus voltage register: 1.25 mV a step.
pub const BUS_VOLTS_PER_STEP: f64 = 0.001_25;

/// Its shunt voltage register: 2.5 µV a step, signed.
pub const SHUNT_VOLTS_PER_STEP: f64 = 0.000_002_5;

/// Every mean is printed to this many significant digits.
pub const SIGNIFICANT_DIGITS: usize = 6;

/// Whether an HX711 sample ready at `ready_us` counts in `window`.
pub fn cell_counts(window: &Window, ready_us: i64) -> bool {
    covered_by(window, ready_us, CELL_COVERS_US)
}

/// Whether an INA226 result ready at `ready_us` counts in `window`.
pub fn ina226_counts(window: &Window, ready_us: i64) -> bool {
    covered_by(window, ready_us, INA226_COVERS_US)
}

/// Whether a telemetry line closed at `line_time_us` counts in `window` for the speed and the
/// wake: it covers the period before it.
pub fn line_counts(window: &Window, line_time_us: i64, telemetry_period_us: i64) -> bool {
    covered_by(window, line_time_us, telemetry_period_us)
}

/// Whether a moment is inside `window`: an ESC packet, a room read.
pub fn inside(window: &Window, time_us: i64) -> bool {
    time_us >= window.start_us && time_us < window.end_us
}

/// **The one rule behind the three above**: a reading that covers `covers_us` before it was
/// ready counts when that span lies in the window -- ready at least `covers_us` after the start,
/// and by the end.
fn covered_by(window: &Window, ready_us: i64, covers_us: i64) -> bool {
    ready_us >= window.start_us + covers_us && ready_us <= window.end_us
}

/// The supply's voltage from the bus register, in V.
pub fn volts(bus_raw: u16) -> f64 {
    bus_raw as f64 * BUS_VOLTS_PER_STEP
}

/// The current from the shunt register, in A.
pub fn amperes(shunt_raw: i16, shunt_milliohm: f32) -> f64 {
    shunt_raw as f64 * amperes_per_step(shunt_milliohm)
}

/// **One shunt register step, in A**: 2.5 µV across `shunt_milliohm` mΩ, 0.25 mA at the default
/// 10 mΩ. parameters.rs keeps the shunt positive.
fn amperes_per_step(shunt_milliohm: f32) -> f64 {
    SHUNT_VOLTS_PER_STEP * 1000.0 / shunt_milliohm as f64
}

/// **Thrust from a raw count**, in g, against a zero's mean count.
pub fn thrust_g(zero_cell_mean: f64, raw: f64, counts_per_gram: f32) -> f64 {
    (zero_cell_mean - raw) / counts_per_gram as f64
}

/// **The propeller's weighed mass** from the still cell's mean count (protocol.md, "Using the
/// stand", Weighing): the load since `empty_counts`, less `moving_mass_g`; `None` without the
/// calibration.
pub fn weighed_mass_g(cell_mean: f64, parameters: &RunParameters) -> Option<f64> {
    let counts_per_gram = match usable(parameters.counts_per_gram) {
        Some(counts_per_gram) => counts_per_gram,
        None => return None,
    };
    let empty_counts = match parameters.empty_counts {
        Some(empty_counts) => empty_counts as f64,
        None => return None,
    };
    let moving_mass_g = match parameters.moving_mass_g {
        Some(moving_mass_g) => moving_mass_g as f64,
        None => return None,
    };
    Some((cell_mean - empty_counts) / counts_per_gram as f64 - moving_mass_g)
}

/// **`counts_per_gram` as a divisor**: `None` when it is not set, or is 0 or not a number, which
/// no calibration gives and which would make every thrust infinite.
fn usable(counts_per_gram: Option<f32>) -> Option<f32> {
    match counts_per_gram {
        Some(counts_per_gram) if counts_per_gram != 0.0 && counts_per_gram.is_finite() => {
            Some(counts_per_gram)
        }
        _ => None,
    }
}

/// **Whether a sweep's zeros drifted**: any two of their mean counts more than
/// [`ZERO_DRIFT_G`] apart.
pub fn zero_drift(cell_means: &[f64], counts_per_gram: f32) -> bool {
    let counts_per_gram = match usable(Some(counts_per_gram)) {
        Some(counts_per_gram) => counts_per_gram as f64,
        None => return false,
    };
    // Any two apart is the lowest and the highest apart. `first()` lends the slice's first item,
    // `None` for an empty slice: no zeros, no drift.
    let first = match cell_means.first() {
        Some(first) => *first,
        None => return false,
    };
    let mut lowest = first;
    let mut highest = first;
    // `for &mean in cell_means` takes each `f64` out of the slice by value: the `&` in the
    // pattern undoes the reference the loop hands over.
    for &mean in cell_means {
        if mean < lowest {
            lowest = mean;
        }
        if mean > highest {
            highest = mean;
        }
    }
    // Signed calibrations exist (bring-up allows either sign): the drift is a distance.
    (highest - lowest) / counts_per_gram.abs() > ZERO_DRIFT_G
}

// --- the room -----------------------------------------------------------------------------------

/// **The two silences further apart than this, in dB, at any microphone**, flag the silence
/// after's row `room_changed`: the room's noise changed under the run, and its floor held at
/// neither end. Exactly 3.0 dB apart is not more than it.
pub const ROOM_CHANGE_DB: f64 = 3.0;

/// **The energy mean of levels in dB**: 10·lg of the mean of their powers, 10^(L/10) each -- the
/// level of the mean power, which is the level over the windows together when they are equally
/// long; `None` for no level at all. 40 and 43 dB give 41.754 dB, nearer the louder, as a mean of
/// powers is.
pub fn energy_mean_db(levels_db: &[f64]) -> Option<f64> {
    if levels_db.is_empty() {
        return None;
    }
    let mut power_sum = 0.0;
    // `for &level_db in levels_db` takes each `f64` out of the slice by value.
    for &level_db in levels_db {
        // `powf` raises 10 to a power that need not be whole: the level back to a power ratio.
        power_sum += 10f64.powf(level_db / 10.0);
    }
    let mean_power = power_sum / levels_db.len() as f64;
    Some(10.0 * mean_power.log10())
}

/// **A window's three levels**, each less its offset, in [`Position::ALL`]'s order, an array kept
/// per position: `None` where a microphone was not recorded or read only zeros.
pub fn sound_levels(means: &Means) -> [Option<f64>; 3] {
    [
        means.sound_top_dba,
        means.sound_plane_dba,
        means.sound_bottom_dba,
    ]
}

/// **The room over a run**: for each of `positions` recorded in both silences, in
/// [`Position::ALL`]'s order, its level `before` and `after`, their energy mean -- the room's
/// floor -- after less before, and whether they are more than [`ROOM_CHANGE_DB`] apart. A position
/// without a level in either silence has nothing to compare, and is left out.
pub fn room_noise(
    before: &[Option<f64>; 3],
    after: &[Option<f64>; 3],
    positions: &[Position],
) -> Vec<RoomNoise> {
    let mut room = Vec::new();
    for position in Position::ALL {
        if !positions.contains(&position) {
            continue;
        }
        let index = position.index();
        // A tuple pattern takes both levels at once: the position counts only with the two.
        let (before_dba, after_dba) = match (before[index], after[index]) {
            (Some(before_dba), Some(after_dba)) => (before_dba, after_dba),
            _ => continue,
        };
        // Two levels always have an energy mean; the `None` arm only completes the match.
        let floor_dba = match energy_mean_db(&[before_dba, after_dba]) {
            Some(floor_dba) => floor_dba,
            None => continue,
        };
        let change_db = after_dba - before_dba;
        room.push(RoomNoise {
            position,
            before_dba,
            after_dba,
            floor_dba,
            change_db,
            changed: change_db.abs() > ROOM_CHANGE_DB,
        });
    }
    room
}

/// **A mean as points.csv prints it**: six significant digits, in plain decimal notation.
///
/// Trailing zeros stay, as the other columns' fixed decimals keep theirs (`wake_pa=21.550`), so a
/// value shows the precision it was printed to: 0.336 prints `0.336000`, 8.98625 `8.98625`,
/// 104,125 `104125`, 1,234,567.8 `1234570`, 0.000123456789 `0.000123457`, zero `0.00000`. Never
/// an exponent: the files are read by any tool, offline. A value that is not a number, or is
/// infinite, has no digits and prints as an empty cell.
pub fn six_significant_digits(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    // `{:.*e}` is Rust's scientific notation with the precision taken from the argument before
    // the value: five digits after the point, six in all, as "2.39012e1". Rust rounds it exactly,
    // from the binary value itself, so the digits are right where a `log10` would be one off at a
    // power of ten, and a carry (9.999996 to "1.00000e1") is already in the exponent.
    let scientific = format!("{:.*e}", SIGNIFICANT_DIGITS - 1, value.abs());
    // `split_once` cuts the text at its first `e`, into the mantissa and the exponent.
    let (mantissa, exponent) = match scientific.split_once('e') {
        Some(parts) => parts,
        None => return String::new(),
    };
    let exponent: i32 = match exponent.parse() {
        Ok(exponent) => exponent,
        Err(_) => return String::new(),
    };
    let mut digits = String::new();
    for character in mantissa.chars() {
        if character != '.' {
            digits.push(character);
        }
    }
    let last_digit = SIGNIFICANT_DIGITS as i32 - 1;
    let mut plain = String::new();
    if value < 0.0 {
        plain.push('-');
    }
    if exponent >= last_digit {
        // Every digit before the point, then zeros down to the units: 1.23457e6 is 1234570.
        plain.push_str(&digits);
        for _ in last_digit..exponent {
            plain.push('0');
        }
    } else if exponent >= 0 {
        // The point inside the digits: 2.39012e1 is 23.9012.
        let point = exponent as usize + 1;
        plain.push_str(&digits[..point]);
        plain.push('.');
        plain.push_str(&digits[point..]);
    } else {
        // Zeros between the point and the digits: 3.36000e-1 is 0.336000.
        plain.push_str("0.");
        for _ in exponent + 1..0 {
            plain.push('0');
        }
        plain.push_str(&digits);
    }
    plain
}

/// **A mean and a standard deviation from integers, exactly**: cell.rs's `Moments`. The sum of
/// 24-bit counts fits an `i64` and the sum of their squares an `i128` for any window the board
/// takes, so nothing is rounded until the last division.
#[derive(Clone, Copy, Debug, Default)]
struct IntegerMoments {
    count: u32,
    sum: i64,
    square_sum: i128,
}

impl IntegerMoments {
    fn add(&mut self, value: i32) {
        self.count += 1;
        self.sum += value as i64;
        self.square_sum += value as i128 * value as i128;
    }

    /// The mean; `None` with no value.
    fn mean(&self) -> Option<f64> {
        match self.count {
            0 => None,
            count => Some(self.sum as f64 / count as f64),
        }
    }

    /// The standard deviation about the mean, over the values themselves (n, not n − 1, as
    /// cell.rs's is): n² × variance = n × Σx² − (Σx)², exact, then one division.
    fn deviation(&self) -> Option<f64> {
        if self.count == 0 {
            return None;
        }
        let count = self.count as i128;
        let scaled = count * self.square_sum - self.sum as i128 * self.sum as i128;
        // The exact difference is never negative; `max(0)` only guards the type.
        Some((scaled.max(0) as f64 / (count * count) as f64).sqrt())
    }
}

/// **A mean and a standard deviation from decimals**, for the wake's pressure and the room's
/// air, which the lines carry as decimals rather than counts. Welford's method: the mean moves a
/// share of each new value's distance from it, and the squared distances add up beside it, so
/// no large sum of squares ever has a nearly equal one taken from it.
#[derive(Clone, Copy, Debug, Default)]
struct DecimalMoments {
    count: u32,
    mean: f64,
    squared_distances: f64,
}

impl DecimalMoments {
    fn add(&mut self, value: f64) {
        self.count += 1;
        let before = value - self.mean;
        self.mean += before / self.count as f64;
        let after = value - self.mean;
        self.squared_distances += before * after;
    }

    /// The mean; `None` with no value.
    fn mean(&self) -> Option<f64> {
        match self.count {
            0 => None,
            _ => Some(self.mean),
        }
    }

    /// The standard deviation about the mean, over the values themselves (n).
    fn deviation(&self) -> Option<f64> {
        match self.count {
            0 => None,
            count => Some((self.squared_distances.max(0.0) / count as f64).sqrt()),
        }
    }
}

/// **A window's running sums**, fed as its samples arrive and read once it is complete. The fields
/// are this module's own.
#[derive(Clone, Debug)]
pub struct WindowSums {
    window: Window,
    /// The parameters the sums need, kept from [`WindowSums::new`]: the shunt, the calibration's
    /// divisor, the line's period and each position's offset.
    shunt_milliohm: f32,
    counts_per_gram: Option<f32>,
    telemetry_period_us: i64,
    offsets_db: [f32; 3],
    /// A record timed after the end has arrived.
    complete: bool,
    /// The cell's raw counts.
    cell: IntegerMoments,
    /// The INA226's results: how many, Σ bus, Σ shunt and Σ bus × shunt, all in register steps.
    /// A bus step times a shunt step fits an `i32`; their sum over a window fits an `i64`.
    ina226_results: u32,
    bus_sum: i64,
    shunt_sum: i64,
    bus_times_shunt_sum: i64,
    /// The speed: Σ RPM × good replies and Σ good replies.
    speed_weighted_sum: f64,
    speed_weights: u64,
    /// The wake's pressure, as the lines carry it.
    wake: DecimalMoments,
    /// The ESC's packets: how many, and Σ °C.
    esc_packets: u32,
    esc_temperature_sum: u64,
    /// The room's air.
    room_pressure: DecimalMoments,
    room_temperature: DecimalMoments,
    room_humidity: DecimalMoments,
    /// Each room sensor's own reading, before any offset: the SHT45's and the BMP280's from the
    /// once-a-second reads, the AHT20's from its own measurements.
    sht45_temperature: DecimalMoments,
    sht45_humidity: DecimalMoments,
    bmp280_temperature: DecimalMoments,
    aht20_temperature: DecimalMoments,
    aht20_humidity: DecimalMoments,
    /// Each room sensor's reading made the room's with its own offset, from the same reads and
    /// measurements: summed apart from the room's, which is the SHT45's or the BMP280's read by
    /// read, so that each part's column holds that part's alone.
    sht45_room_temperature: DecimalMoments,
    sht45_room_humidity: DecimalMoments,
    bmp280_room_temperature: DecimalMoments,
    aht20_room_temperature: DecimalMoments,
    aht20_room_humidity: DecimalMoments,
    /// Each position's level less its offset, in [`Position::ALL`]'s order.
    sound_dba: [Option<f64>; 3],
    vibration: Option<VibrationSummary>,
    /// points.csv's flags gathered from the lines: `throttle_limited`.
    flags: Flags,
}

impl WindowSums {
    /// The sums of `window`, for an experiment run with `parameters`.
    pub fn new(window: Window, parameters: &RunParameters) -> WindowSums {
        // Each position's offset from the swap test; 0 for one the parameters do not list, which
        // is then not recorded and has no level to correct.
        let mut offsets_db = [0.0; 3];
        for microphone in &parameters.microphones {
            offsets_db[microphone.position.index()] = microphone.offset_db;
        }
        WindowSums {
            window,
            shunt_milliohm: parameters.shunt_milliohm,
            counts_per_gram: usable(parameters.counts_per_gram),
            telemetry_period_us: parameters.telemetry_period_us(),
            offsets_db,
            complete: false,
            cell: IntegerMoments::default(),
            ina226_results: 0,
            bus_sum: 0,
            shunt_sum: 0,
            bus_times_shunt_sum: 0,
            speed_weighted_sum: 0.0,
            speed_weights: 0,
            wake: DecimalMoments::default(),
            esc_packets: 0,
            esc_temperature_sum: 0,
            room_pressure: DecimalMoments::default(),
            room_temperature: DecimalMoments::default(),
            room_humidity: DecimalMoments::default(),
            sht45_temperature: DecimalMoments::default(),
            sht45_humidity: DecimalMoments::default(),
            bmp280_temperature: DecimalMoments::default(),
            aht20_temperature: DecimalMoments::default(),
            aht20_humidity: DecimalMoments::default(),
            sht45_room_temperature: DecimalMoments::default(),
            sht45_room_humidity: DecimalMoments::default(),
            bmp280_room_temperature: DecimalMoments::default(),
            aht20_room_temperature: DecimalMoments::default(),
            aht20_room_humidity: DecimalMoments::default(),
            sound_dba: [None; 3],
            vibration: None,
            flags: Flags::none(),
        }
    }

    /// **A telemetry record**: its cell sample, INA226 result, wake and ESC packet, each counted
    /// by its rule; its flags gathered. The speed is not taken from it: see
    /// [`WindowSums::add_speed`].
    pub fn add_record(&mut self, record: &Telemetry) {
        // Each sample is in the record only in the line after it was ready, with its own time:
        // a tuple pattern takes the time and the value together, and both must be there.
        match (record.cell_time_us, record.cell_raw) {
            (Some(ready_us), Some(raw)) if cell_counts(&self.window, ready_us) => {
                self.cell.add(raw);
            }
            _ => {}
        }
        match (
            record.ina226_time_us,
            record.ina226_bus_raw,
            record.ina226_shunt_raw,
        ) {
            (Some(ready_us), Some(bus_raw), Some(shunt_raw))
                if ina226_counts(&self.window, ready_us) =>
            {
                self.ina226_results += 1;
                self.bus_sum += bus_raw as i64;
                self.shunt_sum += shunt_raw as i64;
                self.bus_times_shunt_sum += bus_raw as i64 * shunt_raw as i64;
            }
            _ => {}
        }
        match (record.esc_time_us, record.esc_temperature_c) {
            (Some(arrived_us), Some(temperature_c)) if inside(&self.window, arrived_us) => {
                self.esc_packets += 1;
                self.esc_temperature_sum += temperature_c as u64;
            }
            _ => {}
        }
        // The wake and the flags cover the line's period, as the speed does.
        if line_counts(&self.window, record.time_us, self.telemetry_period_us) {
            if let Some(wake_pa) = record.wake_pa {
                self.wake.add(wake_pa as f64);
            }
            if record.flags.contains(Flag::ThrottleLimited) {
                self.flags.insert(Flag::ThrottleLimited);
            }
        }
        // A line closed after the end carries every sample ready by the end: a sample is printed
        // in the first line after it was ready, so no later line holds one that counts here.
        if record.time_us > self.window.end_us {
            self.complete = true;
        }
    }

    /// **A speed sample**: the record's, or the simulated motor's in a dry run.
    pub fn add_speed(&mut self, sample: &SpeedSample) {
        if line_counts(&self.window, sample.time_us, self.telemetry_period_us) {
            self.speed_weighted_sum += sample.rpm as f64 * sample.weight as f64;
            self.speed_weights += sample.weight as u64;
        }
    }

    /// A read of the room's air.
    pub fn add_room(&mut self, read: &RoomRead) {
        if !inside(&self.window, read.time_us) {
            return;
        }
        // `if let` runs its block only when the pattern matches: each quantity is summed only
        // when its sensor answered.
        if let Some(pressure_pa) = read.pressure_pa {
            self.room_pressure.add(pressure_pa as f64);
        }
        if let Some(temperature_c) = read.temperature_c {
            self.room_temperature.add(temperature_c as f64);
        }
        if let Some(humidity_percent) = read.humidity_percent {
            self.room_humidity.add(humidity_percent as f64);
        }
        // Each part's own reading beside the room's, summed alone: the SHT45's before the
        // offset, the BMP280's own temperature.
        if let Some(temperature_c) = read.sht45_temperature_c {
            self.sht45_temperature.add(temperature_c as f64);
        }
        if let Some(humidity_percent) = read.sht45_humidity_percent {
            self.sht45_humidity.add(humidity_percent as f64);
        }
        if let Some(temperature_c) = read.bmp280_temperature_c {
            self.bmp280_temperature.add(temperature_c as f64);
        }
        // Each part's reading made the room's with its own offset, summed alone too: a read in
        // which the SHT45 was silent has the BMP280's as the room's, and none of the SHT45's here.
        if let Some(temperature_c) = read.sht45_room_temperature_c {
            self.sht45_room_temperature.add(temperature_c as f64);
        }
        if let Some(humidity_percent) = read.sht45_room_humidity_percent {
            self.sht45_room_humidity.add(humidity_percent as f64);
        }
        if let Some(temperature_c) = read.bmp280_room_temperature_c {
            self.bmp280_room_temperature.add(temperature_c as f64);
        }
    }

    /// **An AHT20 measurement**, counted when it was read inside the window, as a read of the
    /// room's air is: it always carries both its temperature and its humidity, its own and made
    /// the room's with its offset.
    pub fn add_aht20(&mut self, read: &Aht20Read) {
        if !inside(&self.window, read.time_us) {
            return;
        }
        self.aht20_temperature.add(read.temperature_c as f64);
        self.aht20_humidity.add(read.humidity_percent as f64);
        self.aht20_room_temperature
            .add(read.room_temperature_c as f64);
        self.aht20_room_humidity
            .add(read.room_humidity_percent as f64);
    }

    /// The window's recordings: each microphone's level less its offset, the vibration's summary.
    pub fn add_recordings(&mut self, recordings: &RecordingsBack) {
        for sound in &recordings.sound {
            let index = sound.position.index();
            self.sound_dba[index] = match sound.level_db {
                Some(level_db) => Some(level_db as f64 - self.offsets_db[index] as f64),
                // A recording of zeros: a silent microphone has no level.
                None => None,
            };
        }
        self.vibration = recordings.vibration;
    }

    /// **Whether every sample that can count has been seen**: a record timed after the window's
    /// end has arrived, so no later line holds a sample ready inside it.
    pub fn complete(&self) -> bool {
        self.complete
    }

    /// The telemetry flags points.csv carries, gathered over the window: `throttle_limited`.
    pub fn flags(&self) -> Flags {
        self.flags
    }

    /// **The window's means**, reckoned against `zero`, the last zero's reading; `None` before the
    /// first zero.
    pub fn means(&self, zero: Option<&ZeroReading>) -> Means {
        let cell_mean = self.cell.mean();
        let supply_v = self.supply_v();
        let power_w = self.power_w();
        // A tuple binds the summary's five numbers at once, each `None` without the sensor.
        let (vibration_x_mg, vibration_y_mg, vibration_z_mg, vibration_rate_hz, vibration_lost) =
            match self.vibration {
                Some(summary) => (
                    Some(summary.x_mg),
                    Some(summary.y_mg),
                    Some(summary.z_mg),
                    Some(summary.rate_hz),
                    Some(summary.lost),
                ),
                None => (None, None, None, None, None),
            };
        Means {
            samples: self.cell.count,
            thrust_g: self.thrust_from(cell_mean, zero),
            cell_mean,
            cell_deviation: self.cell.deviation(),
            rpm: self.rpm(),
            supply_v,
            current_a: self.current_a(),
            power_w,
            power_less_idle_w: power_less_idle_w(power_w, supply_v, zero),
            sound_top_dba: self.sound_dba[Position::Top.index()],
            sound_plane_dba: self.sound_dba[Position::Plane.index()],
            sound_bottom_dba: self.sound_dba[Position::Bottom.index()],
            wake_pa: self.wake_pa(zero),
            wake_deviation_pa: self.wake.deviation(),
            vibration_x_mg,
            vibration_y_mg,
            vibration_z_mg,
            vibration_rate_hz,
            vibration_lost,
            room_pressure_pa: self.room_pressure.mean(),
            room_temperature_c: self.room_temperature.mean(),
            room_humidity_percent: self.room_humidity.mean(),
            esc_temperature_c: self.esc_temperature_c(),
            sht45_temperature_c: self.sht45_temperature.mean(),
            sht45_humidity_percent: self.sht45_humidity.mean(),
            bmp280_temperature_c: self.bmp280_temperature.mean(),
            aht20_temperature_c: self.aht20_temperature.mean(),
            aht20_humidity_percent: self.aht20_humidity.mean(),
            sht45_room_temperature_c: self.sht45_room_temperature.mean(),
            sht45_room_humidity_percent: self.sht45_room_humidity.mean(),
            bmp280_room_temperature_c: self.bmp280_room_temperature.mean(),
            aht20_room_temperature_c: self.aht20_room_temperature.mean(),
            aht20_room_humidity_percent: self.aht20_room_humidity.mean(),
        }
    }

    /// **Thrust against the last zero**, from the window's mean count: the mean of the samples'
    /// thrusts, as thrust is a straight function of the count.
    fn thrust_from(&self, cell_mean: Option<f64>, zero: Option<&ZeroReading>) -> Option<f64> {
        let raw_mean = match cell_mean {
            Some(raw_mean) => raw_mean,
            None => return None,
        };
        let counts_per_gram = match self.counts_per_gram {
            Some(counts_per_gram) => counts_per_gram,
            None => return None,
        };
        // `zero` is an `Option<&ZeroReading>`: matching `Some(reading)` borrows the reading, and
        // `reading.cell_mean` reads through the borrow.
        let zero_mean = match zero {
            Some(reading) => match reading.cell_mean {
                Some(zero_mean) => zero_mean,
                None => return None,
            },
            None => return None,
        };
        Some(thrust_g(zero_mean, raw_mean, counts_per_gram))
    }

    /// **The mean of a sum of register steps over the INA226's results**; `None` with none.
    fn per_result(&self, sum: i64) -> Option<f64> {
        match self.ina226_results {
            0 => None,
            results => Some(sum as f64 / results as f64),
        }
    }

    /// The supply's mean voltage, in V.
    fn supply_v(&self) -> Option<f64> {
        match self.per_result(self.bus_sum) {
            Some(steps) => Some(steps * BUS_VOLTS_PER_STEP),
            None => None,
        }
    }

    /// The mean current, in A; `None` without a usable shunt.
    fn current_a(&self) -> Option<f64> {
        if !self.shunt_usable() {
            return None;
        }
        match self.per_result(self.shunt_sum) {
            Some(steps) => Some(steps * amperes_per_step(self.shunt_milliohm)),
            None => None,
        }
    }

    /// **The mean of V × I**, in W: the exact mean of bus × shunt, in steps, scaled once.
    fn power_w(&self) -> Option<f64> {
        if !self.shunt_usable() {
            return None;
        }
        match self.per_result(self.bus_times_shunt_sum) {
            Some(steps) => Some(steps * BUS_VOLTS_PER_STEP * amperes_per_step(self.shunt_milliohm)),
            None => None,
        }
    }

    /// A shunt the current can be divided by: positive and a number.
    fn shunt_usable(&self) -> bool {
        self.shunt_milliohm > 0.0 && self.shunt_milliohm.is_finite()
    }

    /// The speed, weighted by good replies, in RPM.
    fn rpm(&self) -> Option<f64> {
        match self.speed_weights {
            0 => None,
            weights => Some(self.speed_weighted_sum / weights as f64),
        }
    }

    /// **The wake's pressure**: in a dwell, the window's mean less the last zero's; in a zero or
    /// a silence, the mean as read (protocol.md, "The CSV files", `wake_pa`).
    fn wake_pa(&self, zero: Option<&ZeroReading>) -> Option<f64> {
        let read_pa = match self.wake.mean() {
            Some(read_pa) => read_pa,
            None => return None,
        };
        match self.window.kind {
            WindowKind::Dwell(_) => match zero {
                Some(reading) => match reading.wake_pa {
                    Some(zero_pa) => Some(read_pa - zero_pa),
                    None => None,
                },
                None => None,
            },
            WindowKind::Silence
            | WindowKind::SilenceAfter
            | WindowKind::ZeroBefore { .. }
            | WindowKind::ZeroTurn { .. }
            | WindowKind::ZeroAfter { .. } => Some(read_pa),
        }
    }

    /// The ESC's mean temperature over its packets, in °C.
    fn esc_temperature_c(&self) -> Option<f64> {
        match self.esc_packets {
            0 => None,
            packets => Some(self.esc_temperature_sum as f64 / packets as f64),
        }
    }
}

/// **Power less the idle draw**: the mean of V × I less the mean V × the last zero's idle current,
/// which is the mean of V × I − V × I₀, as I₀ is one number for the window.
fn power_less_idle_w(
    power_w: Option<f64>,
    supply_v: Option<f64>,
    zero: Option<&ZeroReading>,
) -> Option<f64> {
    let power_w = match power_w {
        Some(power_w) => power_w,
        None => return None,
    };
    let supply_v = match supply_v {
        Some(supply_v) => supply_v,
        None => return None,
    };
    let idle_a = match zero {
        Some(reading) => match reading.current_a {
            Some(idle_a) => idle_a,
            None => return None,
        },
        None => return None,
    };
    Some(power_w - supply_v * idle_a)
}
