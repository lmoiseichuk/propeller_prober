//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The stand's firmware on the FireBeetle 2 ESP32-P4, speaking the console
//! lines of doc/protocol.md, "Console and scripting".
//!
//! What runs, and where (all of it on one core: see below):
//! - **the main loop**, here: the console, the motor's states and limits, the
//!   experiment ([`sequencer`]) and its journal's decisions ([`journal`]),
//!   the lines, about once a millisecond ([`console::Stand::pass`]), and the
//!   board's own health once a second ([`health`]);
//! - **the bus's thread** ([`sensors`]), where it makes the internal I2C
//!   bus: the INA226, the room's air and the probes of them and of the
//!   AHT20;
//! - **the ESC telemetry pad's thread** ([`sensors`]);
//! - **the DShot line's thread** ([`drivers::dshot`]), above every other,
//!   paced by its own timer;
//! - **the display's thread** ([`display`]), drawing what the main loop last
//!   asked for, band by band;
//! - **the card's thread** ([`drivers::card`]): the microSD card's mount,
//!   config.json, `save`, the `card` commands, `record`'s files
//!   ([`recorder`]), an experiment's folder ([`journal`]) and its report,
//!   results.json ([`report`]), one job at a time;
//! - **a thread for each microphone's I2S bus** ([`drivers::microphone`]),
//!   below the DShot line's and the tower's;
//! - **the Wi-Fi's thread** ([`wifi`]): the access point on the board's
//!   ESP32-C6, started as the card's thread's job after its boot job, then
//!   stopped and started again by `wifi off` and `wifi on`;
//! - **the web server's task, and its `ws_out` and `download` threads**
//!   ([`web`]): browsers' lines queued for the main loop, which runs them
//!   here, as the USB console's; the lines back out; files from the card;
//! - **the DNS responder's thread** ([`dns`]), while the access point runs:
//!   every name answered with the stand's address, the captive portal;
//! - **the tower's bus's thread** ([`tower`]): the SDP810 and the QMI8658C
//!   on I2C1, between the DShot line's and the microphones', where it makes
//!   that bus;
//! - **the load cell's thread** ([`cell`]): the HX711.
//!
//! **One core.** The P4 runs on its first core alone (sdkconfig.defaults).
//! With both, the stand's first board read wrong bytes for memory that was
//! right under Wi-Fi traffic (components/cache_guard): that board's silicon,
//! as a second board of the same revision, the stand's now, showed by running
//! two cores clean. Whole experiments meet their real-time budget on one;
//! whether to move to two is an open question (doc/readme.md). The priorities above decide alone what runs: the DShot
//! line's first, the tower's, esp_hosted's, the microphones', the cell's,
//! the main loop's. **So threads hand each other messages through
//! [`channels`], never std's `mpsc`**, whose ends spin waiting for each
//! other: on one core a higher thread spins for good on a lower one it has
//! preempted half way through a message (channels.rs says how).
//!
//! The parts' drivers are in [`drivers`], each with its `probe`.

mod boot_button;
mod cache_guard;
mod captive;
mod cell;
mod channels;
mod config;
mod console;
mod display;
mod dns;
mod drivers;
mod files;
mod folder_texts;
mod health;
mod health_reading;
mod journal;
mod lines;
mod memory;
mod memory_reading;
mod motor;
mod pack;
mod pages;
mod parameters;
// The global allocator: internal RAM, but PSRAM for one thread's work inside `in_psram`.
mod placement;
mod psram;
mod readings;
mod recorder;
mod report;
mod sensor_lines;
mod sensors;
mod sequencer;
mod telnet;
mod tower;
mod wav;
mod web;
mod weighting;
mod wifi;

use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::hal::uart::{config::Config as UartConfig, UartRxDriver};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys;

use crate::drivers::card;
use crate::drivers::dshot::Line;
use crate::drivers::esc_telemetry::EscTelemetry;
use crate::drivers::microphone::{self, Microphone};

/// How long the main loop may go without a pass before the task watchdog
/// restarts the board: a restart stops the frames, and AM32 stops the motor.
const WATCHDOG: Duration = Duration::from_secs(3);

/// The main task's FreeRTOS priority: above the threads' default of 5.
const MAIN_PRIORITY: u32 = 6;

/// Whether invalidations of internal RAM and PSRAM write back first from boot on: the cache
/// guard's workaround for the corruption under Wi-Fi traffic (cache_guard.rs). `cache guard
/// on|off` changes it until the next restart.
const CACHE_GUARD_AT_BOOT: bool = false;

/// Whether the other core is stalled through every cache invalidation and write-back of internal
/// RAM and PSRAM from boot on (cache_guard.rs). Off: the firmware runs on one core, and on two
/// the stall only delayed the corruption and lost dirty lines of its own. `cache exclusive
/// on|off` changes it until the next restart.
const CACHE_EXCLUSIVE_AT_BOOT: bool = false;

fn main() {
    // Patches the ESP-IDF runtime that std on ESP-IDF needs; it must run first.
    sys::link_patches();

    // The cache guard's canaries from the earliest moment (cache_guard.rs): the memory
    // corruption under Wi-Fi traffic is a dirty cache line lost, and they show when.
    if let Err(error) = cache_guard::start(CACHE_GUARD_AT_BOOT, CACHE_EXCLUSIVE_AT_BOOT) {
        lines::warning("cache", &format!("the cache guard did not start: {error}"));
    }

    // The main loop carries every limit and the speed loop: it runs above the
    // sensor threads (priority 5), sleeping a tick each pass so they still run.
    // SAFETY: a FreeRTOS call on the calling task (a null handle).
    unsafe {
        sys::vTaskPrioritySet(core::ptr::null_mut(), MAIN_PRIORITY);
    }

    let firmware = env!("FIRMWARE_VERSION");
    let reason = restart::reset_reason_name();
    // Kept with its moment: an experiment a reset interrupted gets it in its
    // events.csv when the card's boot job recovers it (journal.rs).
    let boot_line = format!("boot protocol={} firmware={firmware} reset_reason={reason}", console::PROTOCOL);
    let boot_us = lines::now_us();
    lines::say!("{boot_line}");

    // NVS holds the Wi-Fi settings (wifi.rs); brought up now so that the
    // partition is formatted from the first boot.
    if let Err(error) = nvs::ensure_init() {
        lines::warning("nvs", &error.to_string());
    }

    let peripherals = match Peripherals::take() {
        Ok(peripherals) => peripherals,
        Err(error) => {
            lines::warning("boot", &format!("peripherals unavailable: {error}"));
            return;
        }
    };
    let pins = peripherals.pins;

    // The DShot line first, so that GPIO52 is held low from the earliest moment.
    let line = match Line::start() {
        Ok(line) => Some(line),
        Err(error) => {
            lines::warning("dshot", &format!("the DShot line did not start: {error}"));
            None
        }
    };

    // The card: its own thread powers the slot's IO bank (the P4's LDO
    // channel 4), mounts the card, then runs the card's jobs one at a time.
    // The `card` line comes when the mount has ended (console::Stand::pass).
    let card_jobs = match card::spawn(peripherals.ldo4) {
        Ok(jobs) => Some(jobs),
        Err(error) => {
            lines::warning("card", &format!("the card's thread did not start: {error}"));
            None
        }
    };

    // The microphones' I2S buses (pinmap.md, "The microphones"): each clocks
    // from now on and never stops, a microphone plugged in or not, as an
    // INMP441 sends zeros for 85 ms after its clock starts (protocol.md,
    // "Audio"). An empty socket reads zeros, which `probe` reports. Bus 2,
    // the bottom's socket on GPIO31-33, first.
    let mut microphones: [Option<Microphone>; 3] = [None, None, None];
    let started = [
        (2, microphone::start(peripherals.i2s2, pins.gpio31, pins.gpio32, pins.gpio33)),
        (0, microphone::start(peripherals.i2s0, pins.gpio28, pins.gpio29, pins.gpio30)),
        (1, microphone::start(peripherals.i2s1, pins.gpio49, pins.gpio50, pins.gpio51)),
    ];
    for (bus, result) in started {
        match result {
            Ok(started) => microphones[bus] = Some(started),
            Err(error) => lines::warning("microphone", &format!("I2S bus {bus} did not start: {error}")),
        }
    }

    // The tower's I2C bus (pinmap.md, "The QMI8658C"): I2C1 on GPIO22 (SDA)
    // and GPIO23 (SCL) at 384 kHz (drivers/tower_bus.rs says why not 400),
    // the SDP810 and the QMI8658C, owned by its thread.
    // Started whether they are plugged in or not: a missing part is said
    // once (`wake_silent`, `vibration_silent`) and looked for every second.
    let vibration = match tower::spawn(peripherals.i2c1, pins.gpio22, pins.gpio23) {
        Ok(vibration) => Some(vibration),
        Err(error) => {
            lines::warning("i2c", &format!("the tower's bus did not start: {error}"));
            None
        }
    };

    // The load cell's HX711 (pinmap.md, "The HX711 and the load cell"): SCK
    // on GPIO21, DT on GPIO20, read by its thread. Started
    // whether it is wired or not: a missing one is said once (`hx711_late`).
    if let Err(error) = cell::spawn(pins.gpio21, pins.gpio20) {
        lines::warning("hx711_late", &format!("the load cell's thread did not start: {error}"));
    }

    // The internal I2C bus's owner, which makes the bus on its own thread
    // (drivers/bus.rs, "Made on its owner's thread, pinned to one core").
    let probes = match sensors::spawn_bus(peripherals.i2c0, pins.gpio7, pins.gpio8) {
        Ok(requests) => requests,
        Err(error) => {
            lines::warning("i2c", &format!("the internal bus did not start: {error}"));
            // A sender nobody listens to: every probe of the bus then says so.
            channels::channel().0
        }
    };

    // The display: SPI2 on GPIO4 (clock), GPIO5 (data out) and GPIO37 (its
    // SDO, read for its probe), its chip select on GPIO36 and its data/command
    // line on GPIO38 (pinmap.md, "The display").
    display::show(display::Shown::Start);
    if let Err(error) = display::start(peripherals.spi2, pins.gpio4, pins.gpio5, pins.gpio37, pins.gpio36, pins.gpio38) {
        lines::warning("display", &format!("SPI2 did not start: {error}"));
    }

    // The ESC's telemetry pad: UART1's receiver on GPIO34, no pull-up there
    // (pinmap.md: none into the pad of an unpowered ESC).
    let uart_config = UartConfig::new().baudrate(Hertz(115_200));
    match UartRxDriver::new(peripherals.uart1, pins.gpio34, None::<AnyIOPin<'static>>, None::<AnyIOPin<'static>>, &uart_config) {
        Ok(uart) => {
            // SAFETY: a pad register's bit on the pin the UART now owns.
            unsafe {
                sys::gpio_pullup_dis(34);
            }
            sensors::spawn_esc_telemetry(EscTelemetry::new(uart));
        }
        Err(error) => lines::warning("esc_telemetry", &format!("UART1 did not start: {error}")),
    }

    // The DShot line's thread: the highest priority of the firmware's own,
    // above the console's and the buses' work.
    if let Some(line) = line {
        let configuration = ThreadSpawnConfiguration {
            name: Some(c"dshot"),
            stack_size: 6 * 1024,
            priority: 20,
            pin_to_core: Some(Core::Core0),
            ..Default::default()
        };
        if let Err(error) = configuration.set() {
            lines::warning("dshot", &format!("thread settings refused: {error}"));
        }
        // The size given to std as well: std's own default would override it.
        let spawned = std::thread::Builder::new().stack_size(6 * 1024).spawn(move || line.run());
        // Back to the defaults for any thread spawned after this one.
        if let Err(error) = ThreadSpawnConfiguration::default().set() {
            lines::warning("dshot", &format!("thread settings not restored: {error}"));
        }
        if let Err(error) = spawned {
            lines::warning("dshot", &format!("the line's thread did not start: {error}"));
        }
    }

    let mut console = terminal::Terminal::new();
    // A copy of the card thread's way in for the Wi-Fi: `Jobs` is a channel's
    // sender, and a clone is a second sender to the same thread.
    let wifi_card_jobs = card_jobs.clone();
    let mut stand = console::Stand::new(probes, card_jobs, microphones, vibration, (boot_us, boot_line));

    // The BOOT button (pinmap.md): GPIO35, read on every pass for its 5 s
    // hold, which is `wifi defaults` (console.rs). An input with its own
    // pull-up on and nothing else, as the board's R24 is not fitted: no
    // output and no pull-down, which could set its strapping, read at a
    // reset, to the download mode.
    match PinDriver::input(pins.gpio35, Pull::Up) {
        Ok(button) => stand.attach_boot_button(button),
        Err(error) => lines::warning("boot", &format!("GPIO35, the BOOT button, not read ({error}): wifi defaults over USB alone brings the defaults back")),
    }

    // The Wi-Fi (wifi.rs), after Stand::new: the card's boot job is then
    // first on the card's thread, and the C6's start, which is that thread's
    // next job, cannot fall inside a card transfer. The system event loop
    // carries the Wi-Fi's events; it is taken once, here.
    match EspSystemEventLoop::take() {
        Ok(sysloop) => match wifi::spawn(peripherals.modem, pins.gpio54, sysloop, wifi_card_jobs) {
            Ok(wifi) => stand.attach_wifi(wifi),
            Err(error) => lines::warning("wifi", &format!("{error}: USB only")),
        },
        Err(error) => lines::warning("wifi", &format!("the system event loop is not available ({error}): USB only")),
    }

    let mut watch = restart::Watch::this_task(peripherals.twdt, WATCHDOG);
    loop {
        while let Some(line) = console.poll() {
            stand.line(&line);
        }
        // The browsers' lines, queued by the web server's task: run here,
        // where every command runs, their replies to the browser that sent
        // each (web.rs, "The hand-off with the main loop").
        while let Some(incoming) = web::next_line() {
            stand.browser_line(incoming.client, &incoming.line);
        }
        stand.pass();
        watch.feed();
        // One FreeRTOS tick: about a millisecond.
        std::thread::sleep(Duration::from_millis(1));
    }
}
