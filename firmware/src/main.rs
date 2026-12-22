//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The stand's firmware on the FireBeetle 2 ESP32-P4, speaking the console
//! lines of doc/protocol.md, "Console and scripting".
//!
//! What runs, and where: the first seven on core 1, the measurement's, the
//! rest on core 0, the system's (see "Two cores" below):
//! - **the main loop**, here: the console, the motor's states and limits, the
//!   experiment ([`sequencer`]) and its journal's decisions ([`journal`]),
//!   the lines, about once a millisecond ([`console::Stand::pass`]), the
//!   vibration's 50 ms blocks levelled from the sums the tower's thread hands
//!   it, for the watch's vibration rule and the vibration ceiling
//!   ([`tower::ceiling_window`]), and the board's own health once a second
//!   ([`health`]);
//! - **the DShot line's thread** ([`drivers::dshot`]), above every other,
//!   paced by its own timer;
//! - **the tower's bus's thread** ([`tower`]): the SDP810 and the QMI8658C
//!   on I2C1, between the DShot line's and the microphones', where it makes
//!   that bus, its transfers its own (drivers/tower_bus.rs), and the sums of
//!   the vibration's 50 ms blocks, integers only,
//!   handed to the main loop with no lock: whatever this thread does between
//!   a burst and its next poll comes off the next sample's margin, so the
//!   blocks' arithmetic is the main loop's;
//! - **a thread for each microphone's I2S bus** ([`drivers::microphone`]),
//!   below the DShot line's and the tower's;
//! - **the load cell's thread** ([`cell`]): the HX711;
//! - **the bus's thread** ([`sensors`]), where it makes the internal I2C
//!   bus: the INA226, the room's air and the probes of them and of the
//!   AHT20;
//! - **the ESC telemetry pad's thread** ([`sensors`]);
//! - **the card's thread** ([`drivers::card`]): the microSD card's mount,
//!   config.json, `save`, the `card` commands, `record`'s files
//!   ([`recorder`]), an experiment's folder ([`journal`]) and its report,
//!   results.json ([`report`]), one job at a time;
//! - **the Wi-Fi's thread** ([`wifi`]): the access point on the board's
//!   ESP32-C6, started as the card's thread's job after its boot job, then
//!   stopped and started again by `wifi off` and `wifi on`; ESP-Hosted's
//!   tasks, which carry its frames over SDIO, and lwIP's;
//! - **the web server's task, and its `ws_out`, `pages` and `download`
//!   threads** ([`web`]): browsers' lines queued for the main loop, which
//!   runs them there, as the USB console's; the lines back out; files from
//!   the card;
//! - **the DNS responder's thread** ([`dns`]), while the access point runs:
//!   every name answered with the stand's address, the captive portal; the
//!   telnet console's threads ([`telnet`]);
//! - **the display's thread** ([`display`]), drawing what the main loop last
//!   asked for, band by band.
//!
//! ## Two cores
//!
//! **Core 0 is the system's and core 1 the measurement's** ([`cores`]): the
//! Wi-Fi's traffic, the card's transfers, the web server and the display
//! never preempt the DShot line, the tower, the microphones, the cell or the
//! main loop. On each core the priorities decide alone what runs: on core 1
//! the DShot line's first (20), the tower's (19), the microphones' (10), the
//! cell's (7), the main loop's (6), the internal bus's and the ESC pad's (5);
//! on core 0 esp_timer's (22), ESP-Hosted's and lwIP's (18), then the card's,
//! the Wi-Fi's and the web server's (5) and the display's (3).
//!
//! **The threads above the main loop take no lock of the firmware's that a
//! thread of core 0 takes**, so they never wait for core 0: their channels
//! and shared values run to and from the main loop alone, and the tower's
//! warnings are printed by the main loop. **The main loop does wait for core
//! 0 at times**: for a lock it shares with a thread there that holds it at
//! that moment -- a channel to or from the card's thread, web.rs's lock on
//! the browsers' lines, the display's request, the USB console's output,
//! which every thread's line takes. The holder then runs at the main loop's
//! priority, 6, above the card's, the web server's and the display's threads
//! but below ESP-Hosted's and lwIP's (18) and esp_timer's (22), so such a
//! wait can last a burst of the Wi-Fi's work, as any pass of the main loop
//! could on one core (channels.rs). The board's health reads core 0 once a
//! second through a call that runs there at the highest priority, some
//! microseconds ([`health`]). A main loop held for 250 ms lets the DShot
//! line's lease lapse, which `lease_lapsed` says.
//!
//! - **The main task runs on core 1** (sdkconfig.defaults,
//!   `CONFIG_ESP_MAIN_TASK_AFFINITY_CPU1`): it is the main loop. The boot
//!   below runs there too, so the drivers it installs take their interrupts
//!   on core 1 -- the DShot line's RMT, the microphones' I2S, the ESC pad's
//!   UART -- as ESP-IDF allocates an interrupt on the core that installs its
//!   driver; the I2C buses and the cell's GPIO interrupt are installed by
//!   their own threads, pinned there. The system's drivers it starts go to
//!   core 0 through [`cores::run_on`]: the USB console's, the display's SPI.
//! - **esp_timer's task stays on core 0**, ESP-IDF's default, made explicit
//!   in sdkconfig.defaults: it runs every timer's callback at 22, above
//!   every thread of core 1's, which it would otherwise preempt. The DShot
//!   line's pacing timer only notifies that thread, across the cores, so its
//!   frames' timing now rests on core 0's interrupts answering promptly under
//!   the Wi-Fi's load: the dry run's replies are compared with one core's.
//! - **A task made for no core is made for core 0** (sdkconfig.defaults for
//!   pthread's and lwIP's; components/unpinned_tasks for the rest,
//!   ESP-Hosted's among them), so core 1 runs only what is pinned there.
//! - **The task watchdog watches both idle tasks**
//!   ([`cores::watch_both_idle_tasks`]), and the board's health reads each
//!   core's load ([`health`]); `memory command=tasks` lists every task's
//!   core.
//! - **A critical section costs more on two cores**: each also takes a
//!   spinlock, an atomic compare-and-set, and raises the interrupt threshold a
//!   second time, about three times one core's instructions. A path that takes
//!   dozens of them thousands of times a second may show it: ESP-IDF's I2C
//!   master driver takes about thirty-six a transfer, the likely cause of the
//!   13 % of the vibration sensor's samples lost in 0.7.0's dry run, against
//!   0.24 % in 0.6.1's, still to be confirmed on the board. So the tower's bus
//!   has its own transfers, one interrupt and one task notification each, and
//!   `sensor` gives what the board needs to test that cause
//!   (drivers/tower_bus.rs).
//!
//! **Threads hand each other messages through [`channels`], never std's
//! `mpsc`**, whose ends spin waiting for each other: on the same core a
//! higher thread spins for good on a lower one it has preempted half way
//! through a message, and across the two a spinning end burns its core until
//! the other runs (channels.rs says how).
//!
//! The parts' drivers are in [`drivers`], each with its `probe`.

mod boot_button;
mod captive;
mod cell;
mod channels;
mod config;
mod console;
mod cores;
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

/// **The firmware's version**, as the boot line, `hello`, `get firmware`, an
/// experiment's config.json and results.json and a pack give it: garden's
/// buildstamp's `<major>.<minor>.<commit>` (build.rs), and in the comparison
/// image, built with `--features tower_on_master_driver` (Cargo.toml;
/// drivers/tower_bus.rs), `+master_driver` after it, so that a dry run's
/// files say which of the two images made them. `cfg` compiles one of the two
/// constants; `concat!` joins the two texts at compile time.
#[cfg(not(feature = "tower_on_master_driver"))]
const FIRMWARE_VERSION: &str = env!("FIRMWARE_VERSION");
#[cfg(feature = "tower_on_master_driver")]
const FIRMWARE_VERSION: &str = concat!(env!("FIRMWARE_VERSION"), "+master_driver");

/// How long the main loop may go without a pass before the task watchdog
/// restarts the board: a restart stops the frames, and AM32 stops the motor.
const WATCHDOG: Duration = Duration::from_secs(3);

/// The main task's FreeRTOS priority: above the threads' default of 5.
const MAIN_PRIORITY: u32 = 6;

/// The stack of the short thread that installs the USB console's driver on
/// core 0 ([`cores::run_on`]).
const CONSOLE_UP_STACK_BYTES: usize = 4 * 1024;

fn main() {
    // Patches the ESP-IDF runtime that std on ESP-IDF needs; it must run first.
    sys::link_patches();

    // The main loop carries every limit and the speed loop: it runs above the
    // sensor threads (priority 5), sleeping a tick each pass so they still run.
    // SAFETY: a FreeRTOS call on the calling task (a null handle).
    unsafe {
        sys::vTaskPrioritySet(core::ptr::null_mut(), MAIN_PRIORITY);
    }
    // On core 1, the measurement's, by sdkconfig.defaults: the drivers
    // installed below count on it for their interrupts' core.
    let main_on_core_0 = cores::this_core() != cores::MEASUREMENT;

    let firmware = FIRMWARE_VERSION;
    let reason = restart::reset_reason_name();
    // Kept with its moment: an experiment a reset interrupted gets it in its
    // events.csv when the card's boot job recovers it (journal.rs).
    let boot_line = format!("boot protocol={} firmware={firmware} reset_reason={reason}", console::PROTOCOL);
    let boot_us = lines::now_us();
    lines::say!("{boot_line}");
    if main_on_core_0 {
        lines::warning(
            "boot",
            "the main task runs on core 0, not on core 1 (CONFIG_ESP_MAIN_TASK_AFFINITY_CPU1): the measurement's drivers take their interrupts there",
        );
    }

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

    // The DShot line first, so that GPIO52 is held low from the earliest
    // moment. Its RMT channels' interrupts are allocated here, on core 1 with
    // the main task, where the line's thread runs.
    let line = match Line::start() {
        Ok(line) => Some(line),
        Err(error) => {
            lines::warning("dshot", &format!("the DShot line did not start: {error}"));
            None
        }
    };

    // The card: its own thread, on core 0, the system's, powers the slot's IO
    // bank (the P4's LDO channel 4), mounts the card, then runs the card's
    // jobs one at a time; the SDMMC host's interrupt, which the C6's SDIO
    // link shares, is allocated by the mount, on core 0.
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
    // the bottom's socket on GPIO31-33, first. Each channel is made here, on
    // core 1 with the main task, so that its interrupt is core 1's, where its
    // reader runs.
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
    // (drivers/bus.rs, "Made on its owner's thread, pinned to its core").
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
    // line on GPIO38 (pinmap.md, "The display"). Its driver is installed on
    // core 0, the system's, where its thread runs (display.rs).
    display::show(display::Shown::Start);
    if let Err(error) = display::start(peripherals.spi2, pins.gpio4, pins.gpio5, pins.gpio37, pins.gpio36, pins.gpio38) {
        lines::warning("display", &format!("SPI2 did not start: {error}"));
    }

    // The ESC's telemetry pad: UART1's receiver on GPIO34, no pull-up there
    // (pinmap.md: none into the pad of an unpowered ESC). Installed here, on
    // core 1 with the main task, so that its interrupt is core 1's, where its
    // reader runs.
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
    // above the console's and the buses' work, on core 1 with its RMT's
    // interrupts.
    if let Some(line) = line {
        let configuration = ThreadSpawnConfiguration {
            name: Some(c"dshot"),
            stack_size: 6 * 1024,
            priority: 20,
            pin_to_core: Some(cores::MEASUREMENT),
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

    // The USB console's driver installed on core 0, the system's, so that its
    // interrupt, which moves every line out to the USB, is core 0's; the main
    // loop reads what it received from its buffer. `terminal::Terminal::new`
    // is passed as the work itself: a function is a closure with nothing
    // captured. On a refusal, installed here instead, on core 1.
    let mut console = match cores::run_on(cores::SYSTEM, c"console_up", CONSOLE_UP_STACK_BYTES, terminal::Terminal::new) {
        Ok(console) => console,
        Err(why) => {
            lines::warning("boot", &format!("the USB console's driver not installed on core 0 ({why}): on core 1 instead"));
            terminal::Terminal::new()
        }
    };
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
    // Both idle tasks watched again: the watch above keeps core 0's alone.
    if let Err(why) = cores::watch_both_idle_tasks(WATCHDOG) {
        lines::warning("boot", &format!("the task watchdog not set on both idle tasks ({why}): core 1's unwatched"));
    }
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
