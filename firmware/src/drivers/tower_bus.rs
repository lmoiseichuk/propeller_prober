//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The tower's I2C bus: the P4's controller 1 on GPIO22 (SDA) and GPIO23
//! (SCL), pinmap.rs's `TOWER_I2C_DATA` and `TOWER_I2C_CLOCK`, in fast mode,
//! at 384 kHz ([`WIRING`] says why not 400), with the SDP810 at 0x25 and the
//! QMI8658C at 0x6B or 0x6A (doc/pinmap.md, "The SDP810" and "The
//! QMI8658C"). The 2.2 kΩ at TOWER_I2C_SOCKET pull the lines up.
//!
//! [`TowerBus`] has the internal bus's calls ([`super::bus::Bus`]) -- write,
//! read, write and read after a repeated START, a register's byte, the bus
//! clocked free -- answered with the same errors, so that the parts' drivers
//! read the same on either; it is clocked free the same way at its start
//! ([`super::bus`]'s `clear`). Underneath, it is not ESP-IDF's master driver
//! but this firmware's own transfers, components/tower_i2c.
//!
//! ## Its own transfers: the time between two
//!
//! The vibration sensor is polled back to back, some 3,000 polls and 1,800
//! bursts a second, and every microsecond between two transfers comes out of
//! the margin that keeps each sample read once and whole: about 62 µs between
//! two transfers at 1,793.6 samples/s, 46 at 1,880 (protocol.md, "Analysis",
//! the vibration row; tower.rs's simulation). What fills that gap is the
//! software around each transfer: its end's interrupt, the switch back to the
//! tower's thread, the driver's return, the thread's few lines, and the next
//! transfer's way to its START.
//!
//! **ESP-IDF's master driver spends most of that gap in FreeRTOS.** For one
//! transfer of the vibration sensor's -- six operations, START, the register,
//! repeated START, the address, the read, STOP -- its synchronous path
//! (ESP-IDF v5.5.5, components/esp_driver_i2c/i2c_master.c) takes the bus's
//! lock, resets an event queue, hands a command semaphore back and forth
//! between itself and each operation's writer, blocks on the event queue,
//! and gives both back at the end; its interrupt queues an event and gives the
//! semaphore again: about thirty-six critical sections a transfer, thirty-three
//! of them between one transfer's STOP and the next one's START, besides the
//! two task switches. On one core a FreeRTOS critical section only raises the
//! interrupt threshold; **on two it also takes a spinlock**, an atomic
//! compare-and-set, and raises the threshold a second time, with the checks of
//! both: in the firmware's image, entering and leaving one take about 130
//! instructions and 15 accesses to the interrupt controller's threshold
//! register on two cores, against about 43 and 5 on one
//! (`xPortEnterCriticalTimeout` with `esp_cpu_compare_and_set`, and
//! `vPortExitCriticalMultiCore`, against `vPortEnterCritical` and
//! `vPortExitCritical`). Counted so, each gap grew by some 2,900
//! instructions on two cores, about 8 µs at the P4's 360 MHz were each one
//! cycle, before the threshold register's accesses: an estimate from the
//! image, which `critical_section_ns` below times on the board.
//!
//! **Measured on the stand's board**, the same dry run, 15 dwells of 10 s:
//! firmware 0.6.1 on one core lost 44 samples a dwell (median), 0.7.0 on two
//! 2,322 (2,253-2,370), a steady 13 %, with 99.5 % of the telemetry lines
//! flagged; and core 1 was busier than the one core had been, 69 % against
//! 59 % (medians). The silence before the dwells, the ESC not yet armed and
//! the DShot line held low, lost 12 samples in 0.6.1's run and 507 in
//! 0.7.0's; the dwells, the ESC armed and the line sending 1,000 frames a
//! second, 44 and 2,322. In a baseline run of each, the motor alone turning,
//! the recordings' counter channel shows where the samples went: 0.7.0's lost
//! samples followed the SDP810's 60 reads a second in the silences, and the
//! DShot line's 1,000 frames a second most of all in the dwells, up to eight
//! in a row, where 0.6.1's went almost always one at a time. Core 0 was at
//! 2.1-2.3 % in every second of every window of both of 0.7.0's runs, its
//! peaks, up to 45 %, coming between the windows, and the tower's thread
//! takes no lock of the firmware's that a thread of core 0 takes (main.rs,
//! "Two cores"): nothing of core 0's held the tower up.
//!
//! **So 0.7.0 had lost the margin**: what 0.6.1 absorbed now cost samples,
//! an SDP810 read straight after a burst, which the rules make room for, and
//! a DShot frame's work on core 1, above the tower's priority. **The likely
//! cause is the master driver's critical sections**, from the image,
//! ESP-IDF's source and the simulation, not yet from a measurement on the
//! board: they lengthen every gap between two transfers, and the
//! simulation's edge is steep, at 1,797 samples/s 0.2 % of them lost at a
//! gap of 66 µs, 11 % at 68 and 14 % at 70. A DShot frame's own work, through
//! ESP-IDF's RMT driver, takes critical sections too, and may have grown with
//! them; and core 1's extra load may be the same cost spread over its
//! threads' waits and wakes, the tower's some 4,700 transfers a second the
//! most of them.
//!
//! **Here a transfer is one interrupt and one task notification**
//! (components/tower_i2c, tower_i2c.c): its bytes and its commands written
//! into the controller at once, the thread blocked on its own notification,
//! the interrupt at the end waking it, the bytes read from the FIFO by the
//! thread itself. No lock, no queue, no semaphore: the tower's thread is the
//! bus's only user. Between two transfers that leaves the interrupt's
//! notification, the task switch and the notification's take: three critical
//! sections in place of thirty-three. Everything else mirrors ESP-IDF's
//! master driver step for step, through the same HAL calls: the clocks, the
//! pins, the timing, each transfer's commands, and what follows a failure.
//! Two things differ: the bus's timing is set at the start and after each
//! reset, not before every transfer, as nothing else changes it; and it
//! prints nothing, where the master driver printed a line for a hardware
//! timeout: the tower's `i2c` warning says what the thread found.
//!
//! **How to read it on the board**: `sensor command=get name=qmi8658c` gives
//! `poll_us` and `burst_us`, each the mean time of a poll and of a burst
//! from its call to its return over the last 10 s, and `gap_us`, the mean of
//! the thread's own time between a transfer's return and the next one's call
//! (tower.rs). A poll is 104 µs on the bus and a burst 221 µs, so `poll_us`
//! less 104 is the software's time around one transfer, before its START and
//! after its STOP, and the bus's idle time between two transfers is about
//! that plus `gap_us`: under the simulation's 62 µs, nothing is dropped.
//! It also gives `critical_section_ns`, what one FreeRTOS critical section,
//! entered and left, cost on the tower's core when its thread started, and
//! `interrupt_mask_ns`, the interrupt threshold raised and restored alone,
//! which is all of one on one core but its nesting count
//! ([`critical_section_costs`]): by the count above, about thirty-three
//! times their difference is what the second core added to each of the
//! master driver's gaps. While samples are lost, `probe qmi8658c` says how
//! many, with the longest of each time and the means (0.7.0's printed the
//! longest alone); points.csv's `vibration_lost` gives them per window, the
//! silence's apart from the dwells', and the recordings' counter channel
//! where each went.
//!
//! **The comparison that tests the cause** is the same dry run on an image
//! built with `--features tower_on_master_driver` ([`TowerBus`]), flashed by
//! `tools/flash.sh <port> --features tower_on_master_driver`, whose version
//! ends in `+master_driver` (main.rs, [`crate::FIRMWARE_VERSION`]): it puts
//! the tower's bus back on the master driver with everything else, these
//! counts among them, unchanged. It tells the master driver's transfer
//! path apart -- its critical sections, its code run from the flash, its
//! interrupt through ESP-IDF's shared dispatcher, its peripheral clock's
//! lock -- not the critical sections alone. If that path is the cause, that
//! image's `poll_us` is longer by some tens of µs, its bus idle more than
//! 62 µs between two transfers, and its samples are lost again as 0.7.0's
//! were, in the silence too, where the default image's are not; and if the
//! two images' difference in `poll_us` less 104, plus `gap_us`, is mostly
//! thirty-odd times `critical_section_ns`, that path's time goes to its
//! critical sections. Samples the default image still loses in its dwells
//! but not in its silence are the DShot frames' work's.
//!
//! **The internal bus stays on ESP-IDF's master driver** ([`super::bus`]):
//! its parts are read a few times a second, where the driver's time does not
//! matter. The legacy driver stays out of the link, as [`super::bus`], "The
//! master driver, not the legacy one", says.
//!
//! ## Made on the tower's thread
//!
//! The bus is made on the tower's own thread, pinned to its core, core 1
//! ([`crate::tower`]), as [`super::bus`] says in "Made on its owner's thread,
//! pinned to its core": the interrupt is allocated on the core that starts the
//! bus, and it wakes the thread there, with no call across the cores. The C
//! side keeps the starting task as the bus's owner and refuses a transfer from
//! any other; the Rust side keeps the bus on that thread too, as [`TowerBus`]
//! is not `Send`.

use super::bus::Wiring;
use crate::pinmap;

/// **The tower's bus**: controller 1, in fast mode (pinmap.md, "The
/// QMI8658C"), on pinmap.rs's pins. A `static`, as [`super::bus::INTERNAL`]
/// is, its pins' numbers worked out while compiling.
pub static WIRING: Wiring = Wiring {
    port: 1,
    sda_gpio: pinmap::gpio_number(pinmap::TOWER_I2C_DATA),
    scl_gpio: pinmap::gpio_number(pinmap::TOWER_I2C_CLOCK),
    sda: (pinmap::TOWER_I2C_DATA, "TOWER_I2C_DATA"),
    scl: (pinmap::TOWER_I2C_CLOCK, "TOWER_I2C_CLOCK"),
    // **384 kHz, not 400.** ESP-IDF makes each half of SCL's cycle a whole
    // number of its 40 MHz clock's cycles, 40 MHz ÷ the speed ÷ 2, rounded
    // down, and holds SCL low for one half: 50 cycles at 400 kHz, 1.25 µs,
    // under the 1.3 µs the QMI8658C's datasheet asks for, as fast mode does;
    // and its bursts carry no CRC, so a misread bit would go unseen. At
    // 384 kHz a half is 52 cycles: SCL low 1.3 µs, a bit 2.6 µs, 384.6 kHz
    // on the wire. The SDP810 runs to 1 MHz. components/tower_i2c sets the
    // timing through the same HAL call as ESP-IDF's master driver.
    frequency_hz: 384_000,
    // Neither part stretches the clock in the modes used here, so a held
    // line is a fault: 2 ms asked, which the controller rounds up to 2^17
    // cycles of its 40 MHz clock, 3.3 ms.
    stretch_limit_us: 2_000,
    // A healthy transfer here takes under half a millisecond.
    transfer_ms: 10,
};

/// **The tower's bus**: its own transfers, components/tower_i2c's, by default; or, built with
/// `--features tower_on_master_driver`, ESP-IDF's master driver as through firmware 0.7.0, the
/// internal bus's [`super::bus::Bus`], which has every call the parts' drivers make. That build is
/// the comparison, its version ending in `+master_driver`: the same dry run with each image,
/// `sensor`'s `poll_us` and the samples lost side by side, shows what the master driver's
/// transfers cost on two cores ("The comparison that tests the cause" above), and it is the way
/// back should the board's own transfers misbehave. `cfg`
/// compiles one of the two and leaves the other out; `pub use` gives the own bus's type this
/// module's name, as `type` gives `Bus` a second one.
#[cfg(not(feature = "tower_on_master_driver"))]
pub use own::TowerBus;
#[cfg(feature = "tower_on_master_driver")]
pub type TowerBus = super::bus::Bus;

// components/tower_i2c's measurement, which both images have (include/tower_i2c.h says what it
// does): it needs no bus, so the comparison image measures the same.
extern "C" {
    fn tower_i2c_critical_section_costs(critical_section_ns: *mut u32, interrupt_mask_ns: *mut u32);
}

/// **What a critical section costs**, in ns, on the core that measured it ("How to read it on the
/// board" above).
#[derive(Clone, Copy)]
pub struct CriticalSectionCosts {
    /// FreeRTOS's critical section entered and left, as ESP-IDF's master driver takes it: on two
    /// cores a spinlock and the interrupt threshold, twice raised.
    pub critical_section_ns: u32,
    /// The interrupt threshold raised and restored alone: all a critical section does on one
    /// core, but count its nesting.
    pub interrupt_mask_ns: u32,
}

/// **Measure what a critical section costs on the calling thread's core**, a fraction of a
/// millisecond: the tower's thread calls it once, on core 1, before it streams.
pub fn critical_section_costs() -> CriticalSectionCosts {
    let mut costs = CriticalSectionCosts { critical_section_ns: 0, interrupt_mask_ns: 0 };
    // SAFETY: two pointers to this function's own `u32`s, which the C side writes once each
    // before it returns.
    unsafe { tower_i2c_critical_section_costs(&mut costs.critical_section_ns, &mut costs.interrupt_mask_ns) };
    costs
}

/// **The tower's own transfers**, the default build's (the notes above).
#[cfg(not(feature = "tower_on_master_driver"))]
mod own {
    use core::marker::PhantomData;

    use esp_idf_svc::sys::{self, esp, EspError};

    use crate::drivers::bus::{self, MadeOnItsThread, Wiring};

    // components/tower_i2c's calls (include/tower_i2c.h says what each does). `extern "C"` declares
    // functions the linker finds in C; calling one is `unsafe`, as Rust cannot check what C does with
    // the pointers it is given.
    extern "C" {
        fn tower_i2c_start(
            port: i32,
            sda_gpio: i32,
            scl_gpio: i32,
            frequency_hz: u32,
            stretch_limit_us: u32,
            glitch_cycles: u8,
            transfer_ms: u32,
        ) -> sys::esp_err_t;
        fn tower_i2c_stop();
        fn tower_i2c_transfer(address: u8, write: *const u8, write_length: usize, read: *mut u8, read_length: usize) -> sys::esp_err_t;
        fn tower_i2c_recover() -> sys::esp_err_t;
    }

    /// **The tower's bus**, started on [`super::WIRING`] by the thread that keeps it.
    ///
    /// `PhantomData<*const ()>` holds no data; it marks the type as holding a raw
    /// pointer, which Rust lets no other thread have, so a `TowerBus` is not
    /// `Send` and the compiler refuses to move it off the thread that started it,
    /// the one task components/tower_i2c serves.
    pub struct TowerBus {
        _this_thread_only: PhantomData<*const ()>,
    }

    impl TowerBus {
        /// **Clock the bus free, then start the controller on it**, on the calling
        /// thread's core, the calling thread its owner. Called on the tower's own
        /// pinned thread ([`bus::spawn_owner`]).
        pub fn new(wiring: &'static Wiring) -> Result<TowerBus, EspError> {
            bus::clear(wiring);
            // A transfer's time as C's unsigned milliseconds: the wiring's is a
            // small positive constant; a negative one could not be waited for.
            let transfer_ms = match u32::try_from(wiring.transfer_ms) {
                Ok(milliseconds) => milliseconds,
                Err(_) => return Err(EspError::from_infallible::<{ sys::ESP_ERR_INVALID_ARG }>()),
            };
            // SAFETY: plain numbers; the C side checks them and refuses a second start.
            esp!(unsafe {
                tower_i2c_start(
                    wiring.port,
                    wiring.sda_gpio,
                    wiring.scl_gpio,
                    wiring.frequency_hz,
                    wiring.stretch_limit_us,
                    bus::GLITCH_FILTER_CYCLES,
                    transfer_ms,
                )
            })?;
            Ok(TowerBus { _this_thread_only: PhantomData })
        }

        /// **Clock the bus free while the controller holds it**: the controller's
        /// state machine reset, then nine clocks on SCL, as [`bus::Bus::recover`]
        /// does on the internal bus. Called after failed transfers (protocol.md,
        /// the `i2c` warning).
        pub fn recover(&mut self) -> Result<(), EspError> {
            // SAFETY: no arguments; the C side checks that the bus is started and that this is its
            // owner.
            esp!(unsafe { tower_i2c_recover() })
        }

        /// Write bytes to a part: START, its address with the write bit, the
        /// bytes, STOP.
        pub fn write(&mut self, address: u8, bytes: &[u8]) -> Result<(), EspError> {
            // `&mut []`, an empty array, lent as an empty slice: nothing to read.
            self.transfer(address, bytes, &mut [])
        }

        /// Read bytes from a part: START, its address with the read bit, the
        /// bytes, each acknowledged but the last, STOP.
        pub fn read(&mut self, address: u8, buffer: &mut [u8]) -> Result<(), EspError> {
            self.transfer(address, &[], buffer)
        }

        /// Write a register's address, then read from it after a repeated
        /// START: one transfer, one interrupt.
        pub fn write_read(&mut self, address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), EspError> {
            self.transfer(address, bytes, buffer)
        }

        /// An 8-bit register.
        pub fn register8(&mut self, address: u8, register: u8) -> Result<u8, EspError> {
            let mut byte = [0u8; 1];
            self.write_read(address, &[register], &mut byte)?;
            Ok(byte[0])
        }

        /// Write an 8-bit register.
        pub fn set_register8(&mut self, address: u8, register: u8, value: u8) -> Result<(), EspError> {
            self.write(address, &[register, value])
        }

        /// **One transfer**: `bytes` written, then `buffer` read after a repeated
        /// START, either part left out when empty; the C side waits for its end
        /// with this thread blocked.
        fn transfer(&mut self, address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), EspError> {
            // SAFETY: both slices live through the call, which returns once the transfer has ended;
            // the C side reads at most `bytes.len()` bytes and writes at most `buffer.len()`, and
            // touches neither pointer for a length of 0. `&mut self` makes the call this thread's
            // alone, as the bus is not `Send`.
            esp!(unsafe { tower_i2c_transfer(address, bytes.as_ptr(), bytes.len(), buffer.as_mut_ptr(), buffer.len()) })
        }
    }

    impl MadeOnItsThread for TowerBus {
        fn make(wiring: &'static Wiring) -> Result<TowerBus, EspError> {
            TowerBus::new(wiring)
        }
    }

    impl Drop for TowerBus {
        /// **Give the controller, its interrupt and its pins back** when the bus
        /// goes; the tower's thread never ends, so in practice only a bus whose
        /// thread has stopped.
        fn drop(&mut self) {
            // SAFETY: no arguments; a bus not started is left alone.
            unsafe { tower_i2c_stop() };
        }
    }
}
