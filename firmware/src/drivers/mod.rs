//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The parts' drivers: each file speaks to one part and knows nothing of the
//! stand's rules, which live above them.
//!
//! **Every driver has a `probe`**: a self-test that answers
//! `None` when the part is well and a sentence saying what is wrong when it is
//! not. The console's `probe` command prints only the sentences, so a stand
//! whose parts are all well answers with nothing but its `ok`.
//!
//! **[`setup`] starts every device of the stand**, in its order, each with
//! its pins from crate::pinmap, and answers their handles as one [`Devices`]:
//! main.rs calls it once and hands the `Devices` whole to the console's
//! `Stand`, naming no device of its own. Four of the devices it starts have
//! their threads outside this folder -- crate::tower, crate::cell,
//! crate::sensors and crate::display -- and are started from here all the
//! same.

pub mod aht20;
pub mod aht20_frame;
pub mod bmp280;
pub mod bmp280_search;
pub mod bus;
pub mod card;
pub mod crc8;
pub mod dma_memory;
pub mod dshot;
pub mod dshot_reply;
pub mod esc_telemetry;
pub mod esc_telemetry_packet;
pub mod fatfs_scratch;
pub mod hx711;
pub mod ili9341;
pub mod ina226;
pub mod microphone;
pub mod microphone_verdict;
pub mod qmi8658;
pub mod qmi8658_health;
pub mod sdp810;
pub mod sht45;
pub mod tower_bus;

use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::task::watchdog::TWDT;

use crate::channels::Sender;
use crate::sensors::{self, Request};
use crate::tower::{self, Vibration};
use crate::{cell, display};
use microphone::Microphone;

/// **What the devices [`setup`] started hand to the console's `Stand`**, each
/// as its own type: the ways to ask them for work, and what the `Stand`
/// starts itself.
///
/// **main.rs never names a field of it**: it hands the whole value to
/// `Stand::new`, which takes it apart. So a device added here, dropped or
/// moved changes this file, crate::pinmap and the code that uses its handle,
/// never main.rs.
pub struct Devices {
    /// The internal bus's owner's way in: the probes of the INA226, the room's
    /// air and the AHT20 go to it, and their answers come back.
    pub probes: Sender<Request>,
    /// The card's thread's way in, `None` when it did not start.
    pub card_jobs: Option<card::Jobs>,
    /// The microphones, by I2S bus, `None` for a bus that did not start.
    pub microphones: [Option<Microphone>; 3],
    /// The vibration sensor's recordings, `None` when the tower's bus did not
    /// start.
    pub vibration: Option<Vibration>,
    /// **The modem, for the Wi-Fi**, which `Stand::new` starts once it has
    /// sent the card's thread its boot job (console.rs; wifi.rs): the Wi-Fi's
    /// bring-up is then that thread's next job, and cannot fall inside a card
    /// transfer.
    pub modem: Modem<'static>,
}

/// **Start every device of the stand, in this order**, each driver taking its
/// controller from `peripherals` and its pins from crate::pinmap, and saying
/// itself, as a warning, why it did not start; answer their handles, and give
/// back the task watchdog's timer, the one peripheral left that is no device's
/// (main.rs arms its watch just before its loop).
///
/// **An explicit list, not one each driver adds itself to**: the order matters,
/// and the handles differ in type. A driver registering itself would leave
/// the order to the linker and every handle to one shared type; here the
/// order is read off the lines, and the compiler checks each handle where it
/// is used. **A device added, dropped or moved is a change of this function,
/// [`Devices`], crate::pinmap and the code that uses its handle, never of
/// main.rs**, which hands `Devices` on whole.
///
/// Each line, and why it is there:
///
/// 1. **the DShot line**, first: its pin held low from the earliest moment, so
///    that no current flows into an unpowered ESC (protocol.md, "States");
///    its RMT's interrupts allocated on this task's core, core 1;
/// 2. **the card's thread**, on core 0, which mounts the card while the rest
///    starts; before the console's `Stand`, whose boot job reads config.json
///    there, and so before the Wi-Fi, whose bring-up is that thread's next
///    job;
/// 3. **the microphones' I2S buses**, made on this task, so that their
///    interrupts are core 1's, where their readers run; their clocks off until
///    wanted;
/// 4. **the tower's bus**, I2C1, made by its own thread on core 1, the SDP810
///    and the QMI8658C;
/// 5. **the load cell's HX711**, its thread installing DT's interrupt on
///    core 1;
/// 6. **the internal bus's owner**, I2C0, made by its own thread on core 1;
/// 7. **the display**, its SPI2 installed on core 0 by a short thread there;
/// 8. **the ESC's telemetry pad**, UART1 installed on this task, so that its
///    interrupt is core 1's;
/// 9. **the DShot line's thread**, last, where it has always been: the line
///    needs no thread to be held low, step 1's channel does that, and as
///    core 1's highest thread (20) it preempts this task (6) whenever it
///    wakes; started last, it takes no time from the start-up above.
///
/// Steps 3 to 8 need nothing of one another: their order is the one the
/// firmware has always started them in, kept so that the boot's lines come in
/// the same order. Two devices start later, in `Stand::new` (console.rs),
/// for what it needs first: the BOOT button, which the `Stand` reads, and the
/// Wi-Fi, after the card's boot job.
///
/// **Called on the main task, on core 1** (main.rs, "Two cores"): the drivers
/// installed here take their interrupts there. `Peripherals` comes by value:
/// each line moves the one field it needs out of it, which Rust allows field
/// by field, and the answer is a tuple, two values in one, which main.rs takes
/// apart with `let (devices, watchdog_timer) = ...`.
pub fn setup(peripherals: Peripherals) -> (Devices, TWDT<'static>) {
    let line = dshot::start();
    let card_jobs = card::spawn(peripherals.ldo4);
    let microphones = microphone::start_all(peripherals.i2s0, peripherals.i2s1, peripherals.i2s2);
    let vibration = tower::spawn(peripherals.i2c1);
    cell::spawn();
    let probes = sensors::spawn_bus(peripherals.i2c0);
    display::start(peripherals.spi2);
    sensors::spawn_esc_telemetry(peripherals.uart1);
    dshot::spawn(line);
    let devices = Devices { probes, card_jobs, microphones, vibration, modem: peripherals.modem };
    (devices, peripherals.twdt)
}
