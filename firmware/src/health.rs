//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The main board's health, once a second** (protocol.md, "The board's health"): how busy the
//! P4's one core was over the second before, the internal RAM free now and the least since boot,
//! the PSRAM free, and the chip's own temperature. Read on the main loop, at the second's tick of
//! its pass (console.rs), into the experiment crate's `HealthRow`, which the status line ends with
//! and an experiment's journal appends to its health.csv. health_reading.rs holds the arithmetic,
//! tested on the desktop; this file holds the reads.
//!
//! **Every read is a few microseconds, and none waits**:
//!
//! - **the load**: FreeRTOS's idle task's run-time counter, one word read from its task control
//!   block (`ulTaskGetIdleRunTimeCounter`), against the previous reading (health_reading.rs). The
//!   counter needs FreeRTOS's run-time statistics, on in sdkconfig.defaults, which say what they
//!   cost: an esp_timer read at every switch between tasks. No task's list is walked, and no
//!   `uxTaskGetSystemState`, which copies every task's state.
//! - **the memory**: ESP-IDF's heap counters, `heap_caps_get_free_size` and
//!   `heap_caps_get_minimum_free_size` for `MALLOC_CAP_INTERNAL`, the second the sum of each
//!   internal heap's own low-water mark since boot, and `heap_caps_get_free_size` for
//!   `MALLOC_CAP_SPIRAM`: each sums a counter that every heap keeps, over the few heaps of each
//!   kind, without walking a heap's blocks.
//! - **the temperature**: ESP-IDF's `temperature_sensor` driver, installed once at boot
//!   ([`Health::start`]): a reading is a register read and the driver's arithmetic. Its first
//!   reading waits up to 0.5 ms for the sensor to settle and picks its range, so it is taken at
//!   boot, never in a run.
//!
//! **The sensor's range.** The P4's sensor reads -40 to 125 °C in five ranges of its own, each
//! with its own error (ESP-IDF's temperature_sensor_periph.c for the P4): -40 to 20 °C, -30 to 50,
//! -10 to 80, 20 to 100 and 50 to 125, the error under 3, 2, 1, 2 and 3 °C. The driver starts in
//! the one that covers the range asked for with the least error, and stays in it while each
//! reading falls inside it. [20 °C, 80 °C], a board from a cool room to a hot box, starts it in -10
//! to 80 °C, under 1 °C of error: the sensor's own error, the silicon's temperature, which runs
//! above the room's and the board's. **A reading outside the range it is in moves it**: past 80 °C
//! to 20 to 100 °C, under 2 °C of error, where it then stays for the rest of the boot unless the
//! chip reads below 20 °C or reaches 100 °C, which moves it to 50 to 125 °C, under 3 °C; coming
//! back below 80 °C does not move it back. Each move holds the core with its interrupts off for
//! 300 µs in the driver, inside this read, on the main loop; the DShot line and the tower's bus
//! then wait. A chip that hot is the analyzer's flag anyway (doc/analysis.md).
//!
//! **Whole degrees.** The driver works the reading out in whole degrees, its arithmetic's result
//! cut to an integer, then takes off its eFuse calibration, a number of tenths of a degree: so
//! `chip_c` moves in 1 °C steps, reads up to a degree below what its arithmetic gave, and its tenth
//! is the calibration's, the same in every reading of one chip. Printed to 0.1 all the same, as the
//! driver gives it.
//!
//! **The build must have the statistics on.** esp-idf-sys has not always made its sdkconfig again
//! when sdkconfig.defaults changed (sdkconfig.defaults' first lines), and a build kept on an old
//! one would have no `ulTaskGetIdleRunTimeCounter` to link. The check below turns that into a
//! compile error on this file, naming the option: remove the target's esp-idf-sys build folder,
//! target/riscv32imafc-esp-espidf/release/build/esp-idf-sys, and build again.

use esp_idf_svc::sys;
use experiment::HealthRow;

use crate::health_reading::{self, IdleReading};
use crate::lines;

// **FreeRTOS's run-time statistics, on in the sdkconfig this build was made with**: bindgen copies
// each option the sdkconfig sets into `sys` as a constant, so an sdkconfig without the option has
// no such constant, and this line does not compile. A `const _` is an unnamed constant, which the
// compiler always works out, here an `assert!` checked while compiling, never at run time: a build
// that passes it has the counter `Health::read` reads.
const _: () = assert!(sys::CONFIG_FREERTOS_GENERATE_RUN_TIME_STATS == 1);

// **The IRAM code moved to flash, in the same sdkconfig** (sdkconfig.defaults, "Code that need not
// be in IRAM"): the ring buffers' option stands for the block, as the options set off have no
// constant to compare. Without it, a build kept on an older sdkconfig would keep the code in IRAM
// unseen, and the internal RAM the block frees with it; the cure is the one above.
const _: () = assert!(sys::CONFIG_RINGBUF_PLACE_FUNCTIONS_INTO_FLASH == 1);

/// **The temperature range asked of the sensor's driver**, in °C: a board at 20 to 80 °C. The
/// driver takes the range of its own that covers it with the least error, -10 to 80 °C.
const SENSOR_RANGE_LOWEST_C: i32 = 20;
const SENSOR_RANGE_HIGHEST_C: i32 = 80;

/// **The board's health, as the main loop reads it**: the temperature sensor's handle, the idle
/// counter's last reading, and the last record, for the status line.
pub struct Health {
    /// The temperature sensor's driver, installed and enabled at boot; `None` when it would not
    /// start, and the temperature then stays empty. A raw pointer, ESP-IDF's handle, which keeps
    /// this value on the thread that made it: Rust makes a struct holding one neither `Send` nor
    /// `Sync`, and the main loop never hands its `Stand` to another thread.
    sensor: Option<sys::temperature_sensor_handle_t>,
    /// The idle task's counter at the last reading, for the next one's load.
    previous: Option<IdleReading>,
    /// The last record read, which the status line prints; empty until the first second.
    last: HealthRow,
}

impl Health {
    /// **The temperature sensor's driver installed and enabled, and read once**, at boot: its
    /// first reading settles the sensor and picks its range here, never in a run. A sensor that
    /// does not start is said once, `warning chip_temperature`, and the rest of the health is read
    /// all the same.
    pub fn start() -> Health {
        let sensor = match install_sensor() {
            Ok(sensor) => Some(sensor),
            Err(why) => {
                lines::warning("chip_temperature", &format!("the chip's temperature sensor did not start ({why}): chip_c stays empty"));
                None
            }
        };
        let health = Health { sensor, previous: None, last: HealthRow::default() };
        // The first reading, let go: the sensor's settling and its range, at boot.
        let _ = health.chip_c();
        health
    }

    /// **The health now**, read on the main loop: the load over the span since the last reading,
    /// the memory and the temperature, kept as the last record, its time the moment the idle
    /// task's counter was read.
    pub fn read(&mut self) -> HealthRow {
        // The clock read right before the counter, with nothing between them that could wait: the
        // span of a load is then the time between two counter readings, and the idle time the
        // counter gained lies wholly inside it (health_reading.rs). The pass's own `now`, read at
        // its start, would end the span before whatever the pass did ahead of this, a warning
        // printed to a slow USB among it, while the counter took the idle time of that wait: one
        // second would read too idle, or none at all past a millisecond, and the next too busy.
        let time_us = lines::now_us();
        // SAFETY: a FreeRTOS query of the idle task's counter, a word read; FreeRTOS's run-time
        // statistics are on (sdkconfig.defaults, and the check at this file's top), without
        // which the function is not linked at all.
        let idle_us = unsafe { sys::ulTaskGetIdleRunTimeCounter() };
        let reading = IdleReading { time_us, idle_us };
        let cpu_percent = match self.previous {
            Some(previous) => health_reading::load_percent(previous, reading),
            None => None,
        };
        self.previous = Some(reading);
        // SAFETY: plain queries of ESP-IDF's heap counters.
        let (internal_free, internal_least, psram_total, psram_free) = unsafe {
            (
                sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL),
                sys::heap_caps_get_minimum_free_size(sys::MALLOC_CAP_INTERNAL),
                sys::heap_caps_get_total_size(sys::MALLOC_CAP_SPIRAM),
                sys::heap_caps_get_free_size(sys::MALLOC_CAP_SPIRAM),
            )
        };
        // No PSRAM at all is no value, never 0 KB free.
        let psram_free_kb = match psram_total {
            0 => None,
            _ => Some(health_reading::kilobytes(psram_free)),
        };
        self.last = HealthRow {
            time_us,
            cpu_percent,
            internal_free_kb: Some(health_reading::kilobytes(internal_free)),
            internal_min_kb: Some(health_reading::kilobytes(internal_least)),
            psram_free_kb,
            chip_c: self.chip_c(),
        };
        self.last
    }

    /// **The last record read**, for the status line: empty until the first second.
    pub fn last(&self) -> HealthRow {
        self.last
    }

    /// **Whether the temperature sensor's driver started** at boot: without it `chip_c` stays
    /// empty, as `warning chip_temperature` said (`sensor` names it absent).
    pub fn has_sensor(&self) -> bool {
        self.sensor.is_some()
    }

    /// **The chip's temperature now**, in °C; `None` without the sensor, or for a reading the
    /// driver refused or one that is not a number in its range (health_reading.rs).
    fn chip_c(&self) -> Option<f32> {
        let sensor = match self.sensor {
            Some(sensor) => sensor,
            None => return None,
        };
        let mut celsius: f32 = 0.0;
        // SAFETY: the handle is the driver's, installed and enabled in `install_sensor` and never
        // uninstalled; the value is written through a pointer to this local.
        let answer = unsafe { sys::temperature_sensor_get_celsius(sensor, &mut celsius) };
        let answered = match answer {
            sys::ESP_OK => Some(celsius),
            _ => None,
        };
        health_reading::chip_celsius(answered)
    }
}

/// **ESP-IDF's temperature sensor driver, installed and enabled**, for [20 °C, 80 °C]; its handle,
/// or the error's name.
fn install_sensor() -> Result<sys::temperature_sensor_handle_t, String> {
    // `Default` is the C struct all zeros, bindgen's; the clock is the driver's default, and the
    // sensor's power domain is never turned off in a light sleep, which this board never enters.
    let config = sys::temperature_sensor_config_t {
        range_min: SENSOR_RANGE_LOWEST_C,
        range_max: SENSOR_RANGE_HIGHEST_C,
        clk_src: sys::soc_periph_temperature_sensor_clk_src_t_TEMPERATURE_SENSOR_CLK_SRC_DEFAULT,
        ..Default::default()
    };
    let mut handle: sys::temperature_sensor_handle_t = core::ptr::null_mut();
    // SAFETY: the driver reads the config and writes the handle, both locals that outlive the
    // call; it is installed once, here, at boot.
    let installed = unsafe { sys::temperature_sensor_install(&config, &mut handle) };
    if installed != sys::ESP_OK {
        return Err(error_name(installed));
    }
    // SAFETY: the handle the install just gave.
    let enabled = unsafe { sys::temperature_sensor_enable(handle) };
    if enabled != sys::ESP_OK {
        // SAFETY: the same handle, installed and not enabled: the driver's own way back.
        unsafe {
            sys::temperature_sensor_uninstall(handle);
        }
        return Err(error_name(enabled));
    }
    Ok(handle)
}

/// An ESP-IDF error's name, such as `ESP_ERR_INVALID_ARG`.
fn error_name(code: sys::esp_err_t) -> String {
    // SAFETY: esp_err_to_name answers a pointer to a static C string for any code.
    let name = unsafe { core::ffi::CStr::from_ptr(sys::esp_err_to_name(code)) };
    name.to_string_lossy().to_string()
}
