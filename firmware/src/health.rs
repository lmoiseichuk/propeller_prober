//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The main board's health, once a second** (protocol.md, "The board's health"): how busy each
//! of the P4's two cores was over the second before, and the busier of them, the internal RAM free
//! now and the least since boot, the PSRAM free, and the chip's own temperature. Read on the main
//! loop, at the second's tick of its pass (console.rs), into the experiment crate's `HealthRow`,
//! which the status line ends with and an experiment's journal appends to its health.csv.
//! health_reading.rs holds the arithmetic, tested on the desktop; this file holds the reads.
//!
//! **Every read is a few microseconds, and only one waits**, core 0's load, for ESP-IDF's IPC
//! task there:
//!
//! - **the loads**: each core's idle task's run-time counter, one word read from its task control
//!   block (`ulTaskGetIdleRunTimeCounter`, the calling core's), against the previous reading
//!   (health_reading.rs), **each read on its own core** (health_reading.rs says why): the main
//!   loop's core 1's here, core 0's by ESP-IDF's IPC task there ([`read_idle_on`]), while the main
//!   loop waits for it. That task runs at the highest priority, as sdkconfig.defaults sets it
//!   (`CONFIG_ESP_IPC_USES_CALLERS_PRIORITY` off, which build.rs checks), so it preempts whatever
//!   runs on core 0, the Wi-Fi's tasks too, for the two reads and a store: some microseconds a
//!   second. At ESP-IDF's default, the caller's priority, it would run at the main loop's 6, behind
//!   ESP-Hosted's and lwIP's tasks (18) and esp_timer's (22), and the main loop would wait out
//!   whatever burst of the Wi-Fi's work held core 0. The counters need FreeRTOS's run-time
//!   statistics, on in sdkconfig.defaults, which say what they cost: an esp_timer read at every
//!   switch between tasks. No task's list is walked, and no `uxTaskGetSystemState`, which copies
//!   every task's state.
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

use core::ffi::c_void;

use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::sys;
use experiment::HealthRow;

use crate::cores;
use crate::health_reading::{self, IdleReading};
use crate::lines;

// **FreeRTOS's run-time statistics, on in the sdkconfig this build was made with**: bindgen copies
// each option the sdkconfig sets into `sys` as a constant, so an sdkconfig without the option has
// no such constant, and this line does not compile. A `const _` is an unnamed constant, which the
// compiler always works out, here an `assert!` checked while compiling, never at run time: a build
// that passes it has the counter `Health::read` reads.
const _: () = assert!(sys::CONFIG_FREERTOS_GENERATE_RUN_TIME_STATS == 1);

/// **The temperature range asked of the sensor's driver**, in °C: a board at 20 to 80 °C. The
/// driver takes the range of its own that covers it with the least error, -10 to 80 °C.
const SENSOR_RANGE_LOWEST_C: i32 = 20;
const SENSOR_RANGE_HIGHEST_C: i32 = 80;

/// **The board's health, as the main loop reads it**: the temperature sensor's handle, each
/// core's idle counter's last reading, and the last record, for the status line.
pub struct Health {
    /// The temperature sensor's driver, installed and enabled at boot; `None` when it would not
    /// start, and the temperature then stays empty. A raw pointer, ESP-IDF's handle, which keeps
    /// this value on the thread that made it: Rust makes a struct holding one neither `Send` nor
    /// `Sync`, and the main loop never hands its `Stand` to another thread.
    sensor: Option<sys::temperature_sensor_handle_t>,
    /// Each core's idle task's counter at the last reading, by the core's number, for the next
    /// one's loads; `None` for a core not read.
    previous: [Option<IdleReading>; cores::COUNT],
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
        let health = Health { sensor, previous: [None; cores::COUNT], last: HealthRow::default() };
        // The first reading, let go: the sensor's settling and its range, at boot.
        let _ = health.chip_c();
        health
    }

    /// **The health now**, read on the main loop: each core's load over the span since the last
    /// reading and the busier's, the memory and the temperature, kept as the last record, its
    /// time the moment the main loop's own core's idle counter was read.
    pub fn read(&mut self) -> HealthRow {
        // This core's, the main loop's, then the other's, on that core.
        let here = cores::this_core();
        let there = cores::other(here);
        let mut readings: [Option<IdleReading>; cores::COUNT] = [None; cores::COUNT];
        let here_reading = read_idle_here();
        readings[cores::number(here)] = Some(here_reading);
        readings[cores::number(there)] = read_idle_on(there);
        let mut loads: [Option<f32>; cores::COUNT] = [None; cores::COUNT];
        // `iter_mut().enumerate()` hands each core's place in `loads` with the core's number.
        for (core, load) in loads.iter_mut().enumerate() {
            *load = match (self.previous[core], readings[core]) {
                (Some(previous), Some(reading)) => health_reading::load_percent(previous, reading),
                _ => None,
            };
        }
        self.previous = readings;
        let time_us = here_reading.time_us;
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
            cpu_percent: health_reading::busier(loads),
            internal_free_kb: Some(health_reading::kilobytes(internal_free)),
            internal_min_kb: Some(health_reading::kilobytes(internal_least)),
            psram_free_kb,
            chip_c: self.chip_c(),
            cpu0_percent: loads[0],
            cpu1_percent: loads[1],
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

/// **The calling core's idle task's counter, read now**, with the clock read right before it,
/// with nothing between them that could wait: the span of a load is then the time between two
/// counter readings, and the idle time the counter gained lies wholly inside it
/// (health_reading.rs). The pass's own `now`, read at its start, would end the span before
/// whatever the pass did ahead of this, a warning printed to a slow USB among it, while the
/// counter took the idle time of that wait: one second would read too idle, or none at all past a
/// millisecond, and the next too busy.
fn read_idle_here() -> IdleReading {
    let time_us = lines::now_us();
    // SAFETY: a FreeRTOS query of this core's idle task's counter, a word read; FreeRTOS's
    // run-time statistics are on (sdkconfig.defaults, and the check at this file's top), without
    // which the function is not linked at all.
    let idle_us = unsafe { sys::ulTaskGetIdleRunTimeCounter() };
    IdleReading { time_us, idle_us }
}

/// **`core`'s idle task's counter, read on `core`**: ESP-IDF's IPC task there, at the highest
/// priority (sdkconfig.defaults, `CONFIG_ESP_IPC_USES_CALLERS_PRIORITY` off), preempts whatever
/// runs, so its idle task is switched away from and its counter whole, and runs
/// [`read_idle_in_ipc`], while this task waits (`esp_ipc_call_blocking`). `None` when ESP-IDF
/// refused, which it does only for a core that is not running.
fn read_idle_on(core: Core) -> Option<IdleReading> {
    let mut reading = IdleReading { time_us: 0, idle_us: 0 };
    // `as u32`: ESP-IDF numbers a core as an unsigned int here.
    let core_number = cores::number(core) as u32;
    // `&mut reading as *mut IdleReading as *mut c_void`: the reading's address, as the untyped
    // pointer ESP-IDF hands to the function.
    let argument = &mut reading as *mut IdleReading as *mut c_void;
    // SAFETY: the function only writes through the pointer it is given, which points at `reading`
    // on this stack; `esp_ipc_call_blocking` returns only once the function has returned, so
    // `reading` outlives every use of it there.
    let answer = unsafe { sys::esp_ipc_call_blocking(core_number, Some(read_idle_in_ipc), argument) };
    match answer {
        sys::ESP_OK => Some(reading),
        _ => None,
    }
}

/// **The idle counter of the core this runs on**, with the clock right before it, written to the
/// [`IdleReading`] `argument` points at. ESP-IDF's IPC task calls it, on its own stack of 1 KB
/// (`CONFIG_ESP_IPC_TASK_STACK_SIZE`), so it reads, stores, and does nothing that could print,
/// allocate or wait. `extern "C"`: called by C, with C's way of passing the argument.
/// The body of an `unsafe fn` may make unsafe calls without an `unsafe` block of its own, as the
/// firmware's other interrupt and C callbacks do.
unsafe extern "C" fn read_idle_in_ipc(argument: *mut c_void) {
    // SAFETY: esp_timer's clock, which any task may read; the same as `lines::now_us`.
    let time_us = sys::esp_timer_get_time();
    // SAFETY: as in `read_idle_here`: this core's idle task's counter.
    let idle_us = sys::ulTaskGetIdleRunTimeCounter();
    let reading = argument as *mut IdleReading;
    // SAFETY: `read_idle_on` passes the address of an `IdleReading` it owns, which outlives this
    // call; `write` stores the value without reading or dropping what was there.
    reading.write(IdleReading { time_us, idle_us });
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
