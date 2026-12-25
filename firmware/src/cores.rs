//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The P4's two cores, and what runs on each** (main.rs, "Two cores"): core 0 the system's,
//! core 1 the measurement's. Every thread the firmware starts takes its core from here, so that
//! the split is written once: [`SYSTEM`] and [`MEASUREMENT`]. And the two things only a second
//! core asks for: a driver installed on the core its interrupt belongs to ([`run_on`]), and the
//! task watchdog kept on both cores' idle tasks ([`watch_both_idle_tasks`]).
//!
//! ## An interrupt runs on the core that installed its driver
//!
//! ESP-IDF allocates a driver's interrupt with `esp_intr_alloc`, which takes it on the core that
//! calls it: the core of the task that installs the driver. So a driver of the measurement's,
//! whose interrupt should wake a thread of core 1 and take nothing of core 0, is installed by a
//! task on core 1: the main task, which runs there (sdkconfig.defaults,
//! `CONFIG_ESP_MAIN_TASK_AFFINITY_CPU1`), or the thread that will use it, pinned there first, as
//! the I2C buses' owners are (drivers/bus.rs). A driver of the system's that the main task
//! installs goes through [`run_on`]: the display's SPI, the USB console's.
//!
//! ## What is not set here
//!
//! The tasks of ESP-IDF and of its components take their cores from sdkconfig.defaults where an
//! option exists (lwIP's, esp_timer's, the main task's), from this firmware's own calls (the web
//! server's), or, when made for no core at all as ESP-Hosted's are, from components/unpinned_tasks,
//! which makes them for core 0. `memory command=tasks` lists every task with its core.

use core::ffi::CStr;
use std::time::Duration;

use esp_idf_svc::hal::cpu::{self, Core};
use esp_idf_svc::sys;

use crate::placement::{self, Stack};

/// **Core 0, the system's**: the Wi-Fi through ESP-Hosted and lwIP, the web server and its
/// threads, the card's thread, the Wi-Fi's thread, the USB console's driver, the telnet
/// console's threads and the display's. Every console command itself runs on the main loop, on
/// core 1.
pub const SYSTEM: Core = Core::Core0;

/// **Core 1, the measurement's**: the main loop with its limits and the experiment, the DShot
/// line, the tower's bus, the microphones' readers, the load cell, the internal bus's owner and
/// the ESC telemetry's reader.
pub const MEASUREMENT: Core = Core::Core1;

/// **The cores FreeRTOS runs**, two, as the build has them (sdkconfig.defaults): an sdkconfig
/// with one core would not compile this line, and an array indexed by a core's number has one
/// place for each.
pub const COUNT: usize = sys::CONFIG_FREERTOS_NUMBER_OF_CORES as usize;
const _: () = assert!(COUNT == 2);

/// **A core's number**, 0 or 1: esp-idf-hal's `Core` is an enum whose values are the numbers
/// (`#[repr(C)]`, `Core0 = 0`), and `as` reads that value.
pub fn number(core: Core) -> usize {
    core as usize
}

/// **The core the calling code runs on now**, a register read (esp-idf-hal reads RISC-V's
/// `mhartid`, the hardware thread's number).
pub fn this_core() -> Core {
    cpu::core()
}

/// **The other core than `core`.**
pub fn other(core: Core) -> Core {
    match core {
        Core::Core0 => Core::Core1,
        Core::Core1 => Core::Core0,
    }
}

/// **`work` run on `core`, and its answer handed back** once it has run: a thread of its own,
/// `name`, on an internal stack of `stack_bytes`, which the caller waits for. For a driver whose
/// interrupt belongs on a core other than the caller's (the module's notes): installed inside
/// `work`, its interrupt is `core`'s, and what `work` answers comes back, the USB console's
/// `Terminal`, say, or whether the display started. The stack is internal RAM, so that what `work`
/// allocates is too (crate::placement): a buffer a DMA reads, made there, is where a DMA reaches.
///
/// `Work` is a closure called once (`FnOnce`), which may move to the new thread (`Send`) and
/// borrows nothing that could end before it does (`'static`); `Answer` is what it gives back.
pub fn run_on<Work, Answer>(core: Core, name: &'static CStr, stack_bytes: usize, work: Work) -> Result<Answer, String>
where
    Work: FnOnce() -> Answer + Send + 'static,
    Answer: Send + 'static,
{
    let handle = placement::spawn("boot", name, stack_bytes, placement::DEFAULT_PRIORITY, core, Stack::Internal, work)?;
    // `join` waits for the thread to end and hands over what its closure answered; `Err` only for
    // a closure that panicked, which on this board restarts it first (panic=abort).
    match handle.join() {
        Ok(answer) => Ok(answer),
        Err(_) => Err(format!("{} ended in a panic", name.to_string_lossy())),
    }
}

/// **The task watchdog on both cores' idle tasks**, with a panic and `timeout`, the main loop's
/// own. garden's `restart::Watch` arms the main loop's watch with core 0's idle task alone, as a
/// board with one core has it, which would leave core 1's unwatched: this asks ESP-IDF for both
/// again (`esp_task_wdt_reconfigure`, which keeps every task already watched, the main loop among
/// them). Called right after the watch is armed. ESP-IDF's error's name if it refused.
pub fn watch_both_idle_tasks(timeout: Duration) -> Result<(), String> {
    // A bit for each core, 0b11: ESP-IDF's `idle_core_mask`.
    let both = (1u32 << COUNT) - 1;
    let config = sys::esp_task_wdt_config_t {
        // `as u32`: a few seconds, far inside a u32 of milliseconds.
        timeout_ms: timeout.as_millis() as u32,
        idle_core_mask: both,
        trigger_panic: true,
    };
    // SAFETY: the configuration lives through the call, which copies it.
    let answer = unsafe { sys::esp_task_wdt_reconfigure(&config) };
    match answer {
        sys::ESP_OK => Ok(()),
        error => {
            // SAFETY: esp_err_to_name answers a pointer to a static C string for any code.
            let name = unsafe { CStr::from_ptr(sys::esp_err_to_name(error)) };
            Err(name.to_string_lossy().into_owned())
        }
    }
}
