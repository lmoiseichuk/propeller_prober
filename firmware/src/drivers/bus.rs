//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's I2C buses.** Each has its own [`Wiring`]:
//!
//! - **the internal bus** ([`INTERNAL`]): the P4's controller 0 on GPIO7
//!   (SDA) and GPIO8 (SCL), pinmap.rs's `INTERNAL_I2C_DATA` and
//!   `INTERNAL_I2C_CLOCK`, at 100 kHz, with the INA226, the AHT20 and
//!   BMP280 module and the SHT45 (doc/pinmap.md, "The AHT20, the BMP280 and
//!   the SHT45"); the board's own 2.2 kΩ pull the lines up. It is this file's
//!   [`Bus`], on ESP-IDF's I2C master driver;
//! - **the tower's bus**, whose wiring is in tower_bus.rs: its own transfers
//!   at the controller's registers, one interrupt and one task notification
//!   each, as the master driver's time between two transfers is the likely
//!   cause of the vibration samples firmware 0.7.0 lost (tower_bus.rs says
//!   why).
//!
//! Both are made the same way, on their owner's thread ([`spawn_owner`],
//! [`MadeOnItsThread`]), and clocked free the same way at their start.
//!
//! ## The master driver, not the legacy one
//!
//! ESP-IDF has two I2C drivers and lets a firmware link only one of them:
//! the legacy driver (driver/i2c.h) checks at start-up that the master
//! driver (driver/i2c_master.h) is not linked as well, and stops the board
//! if it is ("CONFLICT! driver_ng is not allowed to be used with this old
//! driver"). Only an option that ESP-IDF calls unsupported skips that check.
//! The internal bus is on the master driver, and the legacy driver is not
//! linked at all: Cargo.toml compiles esp-idf-hal so that its unused i2c
//! module, the legacy driver's wrapper, stays out of the link too. The
//! tower's bus, components/tower_i2c, uses neither driver, only ESP-IDF's
//! HAL: the master driver's time between two transfers is likely more than
//! the vibration sensor's polls can spare on two cores, and the legacy
//! driver's, a segment at a time with an interrupt between two, was longer
//! still (tower_bus.rs).
//!
//! esp-idf-hal 0.47's `I2cDriver` wraps only the legacy driver, so this file
//! calls the master driver through esp-idf-sys's raw bindings, the
//! `sys::i2c_*` functions. Each call is `unsafe`, because Rust cannot check
//! what a C function does with the pointers it is given, and each carries a
//! SAFETY note saying why it is sound. The driver hands out a handle for the
//! bus and one for each part's address; [`Bus`] keeps them.
//!
//! ## Made on its owner's thread, pinned to its core
//!
//! The driver's interrupt is allocated on the core that makes the bus, and
//! its handler announces the end of a read *before* it copies the bytes from
//! the controller into the reader's buffer. A thread on the same core cannot
//! run until the handler has returned, so it always finds its bytes in
//! place; a thread on the other core could look too early, at a buffer the
//! bytes have not reached yet. So each bus is made on the thread that uses
//! it, pinned to its core ([`spawn_owner`]): both buses' owners are on core
//! 1, the measurement's (crate::cores). Rust then keeps the bus there: its
//! handles are raw pointers, which may not cross threads, so a `Bus` is not
//! `Send` and the compiler refuses to move it to another thread. The tower's
//! bus is made the same way, for its own reason: its interrupt wakes the
//! thread that waits for the transfer, best on that thread's own core, with
//! no call across the cores (tower_bus.rs).
//!
//! ## What a failure answers
//!
//! Every transfer answers an [`EspError`] when it fails, the same errors on
//! both buses. The master driver gives `ESP_ERR_INVALID_STATE` for every
//! failed transfer, whatever its cause: no acknowledge from the part (to its
//! address or to a byte), a clock held low past the stretch limit, a line
//! held low (a lost arbitration), or no end within the transfer's time; the
//! tower's own transfers answer as it does (components/tower_i2c). After a
//! failure each resets the controller's state machine itself, and before the
//! next transfer it also clocks the bus free when the last one timed out or
//! the bus is still busy. Only the master driver prints a line of its own on
//! the console -- the internal bus's, and the tower's in the comparison image
//! (tower_bus.rs) -- when the controller reports a timeout (`E (...)
//! i2c.master: I2C transaction timeout detected`), never for a missing
//! acknowledge, so a part that is not wired yet stays quiet; the tower's own
//! transfers print nothing, and its thread's `i2c` warning says what failed.

use core::ffi::CStr;
use core::ptr;
use std::time::Duration;

use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::hal::i2c::I2c;
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::sys::{self, esp, EspError};

use crate::channels;
use crate::pinmap;
use crate::placement::{self, Stack};

/// **Where a bus is wired, and how fast and how patiently it runs**:
/// everything that differs between the board's two buses.
pub struct Wiring {
    /// The P4's I2C controller, 0 or 1. **Every bus on the master driver
    /// names its own**, never -1, ESP-IDF's "any free controller": controller
    /// 1 is the tower's, which components/tower_i2c takes at its registers
    /// without telling ESP-IDF's driver, so that driver would take it too.
    pub port: sys::i2c_port_num_t,
    /// The data line's pin, by number: pinmap.rs's, as ESP-IDF numbers it,
    /// -1 for a `None`, which the bus's owner refuses before the bus is
    /// made ([`Wiring::claim`]).
    pub sda_gpio: i32,
    /// The clock line's pin, by number, as the data line's.
    pub scl_gpio: i32,
    /// The two pins as pinmap.rs has them, each with its constant's name, for
    /// [`Wiring::claim`]'s refusal of a `None`.
    pub sda: (Option<u8>, &'static str),
    pub scl: (Option<u8>, &'static str),
    /// The clock's frequency.
    pub frequency_hz: u32,
    /// How long a part may hold SCL low, stretching the clock, before the
    /// controller calls the transfer failed, in µs. The controller counts
    /// in powers of two of its 40 MHz clock and rounds this up to the next.
    pub stretch_limit_us: u32,
    /// How long one transfer may take before the driver gives up on it, in
    /// ms. **Never 1**: at the 1 kHz tick a wait of one tick can end at once.
    pub transfer_ms: i32,
}

/// **The internal bus**: controller 0, SDA and SCL on pinmap.rs's
/// `INTERNAL_I2C_DATA` and `INTERNAL_I2C_CLOCK`, GPIO7 and GPIO8 (pinmap.md,
/// "The P4's pins"). A `static`, which lives for the whole program, so that
/// a reference to it is a `&'static Wiring`, as [`Bus`] keeps one; its
/// pins' numbers are worked out while compiling, by a `const fn`.
pub static INTERNAL: Wiring = Wiring {
    port: 0,
    sda_gpio: pinmap::gpio_number(pinmap::INTERNAL_I2C_DATA),
    scl_gpio: pinmap::gpio_number(pinmap::INTERNAL_I2C_CLOCK),
    sda: (pinmap::INTERNAL_I2C_DATA, "INTERNAL_I2C_DATA"),
    scl: (pinmap::INTERNAL_I2C_CLOCK, "INTERNAL_I2C_CLOCK"),
    // This bus stays at 100 kHz, for its capacitance (pinmap.md, "The
    // AHT20, the BMP280 and the SHT45").
    frequency_hz: 100_000,
    // None of its parts stretches the clock -- the INA226, the BMP280, the
    // SHT45, which refuses a read until its measurement is done, and the
    // AHT20, which says so in its status -- so a held line is a fault: 2 ms
    // asked, which the controller rounds up to 2^17 cycles of its 40 MHz
    // clock, 3.3 ms, as on the tower's bus.
    stretch_limit_us: 2_000,
    // Longer than the stretch limit, so that a part holding the clock fails
    // as a held clock, not as a transfer cut short. A healthy transfer here
    // takes under 3 ms, the BMP280's 24 bytes of calibration the longest.
    transfer_ms: 10,
};

/// How long a probe of one address may take, in ms: an acknowledge, or its
/// absence, takes about 0.1 ms; only a bus held low takes it all.
const PROBE_MS: i32 = 10;

/// The controller's glitch filter, in cycles of its 40 MHz clock: pulses
/// shorter than 175 ns on SDA or SCL are ignored. ESP-IDF's usual value, the
/// legacy driver's too; on the tower's bus it ignores the shortest of the
/// steps the phase leads' switching puts on the lines (pinmap.md, "The
/// QMI8658C"). `pub(super)`: tower_bus.rs sets the same on its bus.
pub(super) const GLITCH_FILTER_CYCLES: u8 = 7;

impl Wiring {
    /// **Take esp-idf-hal's controller for this bus, and check its pins.**
    /// Owning the controller is the proof that nothing else in the firmware
    /// drives it, since `Peripherals::take` hands each out once; the master
    /// driver then takes it by number, so the object is let go of here, and
    /// no one can take it again. The pins are pinmap.rs's, this bus's alone
    /// (pinmap.rs, "Pins made from their numbers"). Why not, in words: a pin
    /// None in pinmap.rs, or a controller that is not the one this wiring
    /// names.
    pub fn claim<Controller: I2c>(&self, controller: Controller) -> Result<(), String> {
        // esp-idf-hal names the controller in the legacy driver's type, an
        // unsigned number; the master driver's is signed (-1 there means
        // "any"). Both are 0 or 1 here, so `as` converts it unchanged.
        let port = Controller::port() as sys::i2c_port_num_t;
        // `drop` consumes it: owning it was the point, not using it.
        drop(controller);
        // A guard clause for each pin: the bus cannot run without either.
        for (pin, name) in [self.sda, self.scl] {
            if let Err(unwired) = pinmap::required(pin, name) {
                return Err(unwired.to_string());
            }
        }
        match port == self.port {
            true => Ok(()),
            false => Err(EspError::from_infallible::<{ sys::ESP_ERR_INVALID_ARG }>().to_string()),
        }
    }
}

/// **A bus**, with the master driver's handles: the bus's own, and one for
/// each address it has spoken to.
pub struct Bus {
    /// Its pins, speed and limits. `&'static`: a reference to a `static`,
    /// which lives as long as the program, so the bus may keep it.
    wiring: &'static Wiring,
    /// The driver's handle on the bus: a pointer to the driver's own record
    /// of it, which the driver allocated and frees when the bus is deleted.
    handle: sys::i2c_master_bus_handle_t,
    /// Each address with its device handle, added at its first transfer:
    /// five at most on the internal bus, where the BMP280 is looked for at
    /// two, three on the tower's, so a search is a few comparisons.
    devices: Vec<(u8, sys::i2c_master_dev_handle_t)>,
}

impl Bus {
    /// **Clock the bus free, then start the controller on it.**
    ///
    /// The driver's interrupt goes to the calling thread's core, so this is
    /// called on the bus's own pinned thread ([`spawn_owner`]).
    pub fn new(wiring: &'static Wiring) -> Result<Bus, EspError> {
        clear(wiring);
        // ESP-IDF's C structure, every field named, as drivers/dshot.rs
        // writes the RMT's.
        let mut configuration = sys::i2c_master_bus_config_t {
            i2c_port: wiring.port,
            sda_io_num: wiring.sda_gpio,
            scl_io_num: wiring.scl_gpio,
            // A C union, which bindgen names `__bindgen_anon_1`: making one
            // with a single field is safe in Rust, only reading one is not.
            // The default source is the 40 MHz crystal, as under the legacy
            // driver.
            __bindgen_anon_1: sys::i2c_master_bus_config_t__bindgen_ty_1 {
                clk_source: sys::soc_periph_i2c_clk_src_t_I2C_CLK_SRC_DEFAULT,
            },
            glitch_ignore_cnt: GLITCH_FILTER_CYCLES,
            // 0: the driver picks the interrupt's priority.
            intr_priority: 0,
            // 0: synchronous transfers, each call returning when its own has
            // ended.
            trans_queue_depth: 0,
            // C bit fields, which bindgen packs into one value with a setter
            // for each: all off here, then the one wanted set below.
            flags: Default::default(),
        };
        // The P4's own pull-ups, about 45 kΩ, beside the 2.2 kΩ on each bus:
        // on, as the legacy driver had them, and sparing a warning in the log.
        configuration.flags.set_enable_internal_pullup(1);
        // A null pointer for the driver to replace with the bus's handle.
        let mut handle: sys::i2c_master_bus_handle_t = ptr::null_mut();
        // `esp!` turns ESP-IDF's numeric answer into a `Result`, and `?`
        // returns its error from this function.
        // SAFETY: the configuration lives through the call, and the driver
        // writes the bus's handle into our variable.
        esp!(unsafe { sys::i2c_new_master_bus(&configuration, &mut handle) })?;
        Ok(Bus { wiring, handle, devices: Vec::new() })
    }

    /// **Clock the bus free while the controller holds it**: the
    /// controller's state machine reset, then nine clocks on SCL, which the
    /// P4's controller sends itself. Called after a failed transfer
    /// (protocol.md, the `i2c` warning): a part holding SDA low would
    /// otherwise silence the whole bus. The nine clocks let such a part finish its
    /// byte; the next transfer's START then ends whatever it was doing, so
    /// no STOP is needed here. At boot it is [`clear`] that frees the bus,
    /// before the controller takes the pins.
    pub fn recover(&mut self) -> Result<(), EspError> {
        // SAFETY: our bus's handle, valid for as long as `self` lives.
        esp!(unsafe { sys::i2c_master_bus_reset(self.handle) })
    }

    /// Whether anything acknowledges an address: a START, the address with
    /// the write bit, and a STOP, which every part here acknowledges (the
    /// SHT45 refuses a read with nothing measured, so a read would miss it).
    /// The driver sends it at 100 kHz whatever the bus's speed, and answers
    /// `ESP_ERR_NOT_FOUND` for no acknowledge.
    pub fn answers(&mut self, address: u8) -> bool {
        // SAFETY: our bus's handle; a probe needs no device handle.
        let status = unsafe { sys::i2c_master_probe(self.handle, u16::from(address), PROBE_MS) };
        status == sys::ESP_OK
    }

    /// Write bytes to a part: START, its address with the write bit, the
    /// bytes, STOP.
    pub fn write(&mut self, address: u8, bytes: &[u8]) -> Result<(), EspError> {
        let device = self.device(address)?;
        // SAFETY: a device on our bus, and bytes that live through the call,
        // which returns when the transfer has ended.
        esp!(unsafe { sys::i2c_master_transmit(device, bytes.as_ptr(), bytes.len(), self.wiring.transfer_ms) })
    }

    /// Read bytes from a part: START, its address with the read bit, the
    /// bytes, each acknowledged but the last, STOP.
    pub fn read(&mut self, address: u8, buffer: &mut [u8]) -> Result<(), EspError> {
        let device = self.device(address)?;
        // SAFETY: as in `write`; the driver fills exactly `buffer.len()`
        // bytes, from the interrupt on this thread's core, before the call
        // returns.
        esp!(unsafe { sys::i2c_master_receive(device, buffer.as_mut_ptr(), buffer.len(), self.wiring.transfer_ms) })
    }

    /// Write a register's address, then read from it after a repeated
    /// START: one transfer, one interrupt.
    pub fn write_read(&mut self, address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), EspError> {
        let device = self.device(address)?;
        // SAFETY: as in `write` and `read`.
        esp!(unsafe {
            sys::i2c_master_transmit_receive(
                device,
                bytes.as_ptr(),
                bytes.len(),
                buffer.as_mut_ptr(),
                buffer.len(),
                self.wiring.transfer_ms,
            )
        })
    }

    /// A 16-bit register, most significant byte first.
    pub fn register16(&mut self, address: u8, register: u8) -> Result<u16, EspError> {
        let mut bytes = [0u8; 2];
        self.write_read(address, &[register], &mut bytes)?;
        Ok(u16::from_be_bytes(bytes))
    }

    /// Write a 16-bit register, most significant byte first.
    pub fn set_register16(&mut self, address: u8, register: u8, value: u16) -> Result<(), EspError> {
        let [high, low] = value.to_be_bytes();
        self.write(address, &[register, high, low])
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

    /// The device handle for an address, added to the bus at its first
    /// transfer, with the bus's speed and stretch limit.
    fn device(&mut self, address: u8) -> Result<sys::i2c_master_dev_handle_t, EspError> {
        for (known, handle) in &self.devices {
            if *known == address {
                return Ok(*handle);
            }
        }
        let configuration = sys::i2c_device_config_t {
            dev_addr_length: sys::i2c_addr_bit_len_t_I2C_ADDR_BIT_LEN_7,
            device_address: u16::from(address),
            scl_speed_hz: self.wiring.frequency_hz,
            scl_wait_us: self.wiring.stretch_limit_us,
            // No flags: the acknowledge checked, so that a part that does
            // not answer fails its transfer.
            flags: Default::default(),
        };
        let mut handle: sys::i2c_master_dev_handle_t = ptr::null_mut();
        // SAFETY: our bus's handle and a configuration that lives through the
        // call; the driver writes the device's handle into our variable.
        esp!(unsafe { sys::i2c_master_bus_add_device(self.handle, &configuration, &mut handle) })?;
        self.devices.push((address, handle));
        Ok(handle)
    }
}

impl Drop for Bus {
    /// **Give the controller and its pins back** when a bus goes: each
    /// device's handle removed, then the bus deleted, in the order the
    /// driver requires. `Drop` is Rust's destructor, run when the value goes
    /// out of scope; an owner's loop never ends, so in practice it runs only
    /// for a bus whose thread has stopped. A failure here has no one left to
    /// tell, so the answers are not looked at.
    fn drop(&mut self) {
        // `drain(..)` empties the list, handing over each entry as it goes.
        for (_, device) in self.devices.drain(..) {
            // SAFETY: a handle the driver gave us, removed once.
            unsafe { sys::i2c_master_bus_rm_device(device) };
        }
        // SAFETY: our bus's handle, with no device left on it, deleted once.
        unsafe { sys::i2c_del_master_bus(self.handle) };
    }
}

/// **How a bus's owner thread runs**: its name, its core, its priority and
/// its stack.
pub struct Owner {
    /// The thread's name, as FreeRTOS shows it, and std in a panic's message.
    pub name: &'static CStr,
    /// The core it is pinned to, and with it the bus's interrupt.
    pub core: Core,
    /// Its FreeRTOS priority.
    pub priority: u8,
    /// Its stack, in bytes.
    pub stack_bytes: usize,
    /// Its stack's memory (crate::placement, "Threads on PSRAM stacks"):
    /// PSRAM only off the real-time path. The driver's interrupt copies a
    /// read's bytes into the reader's buffer, on its stack, with the CPU,
    /// never a DMA, and that interrupt is not an IRAM one: it never runs
    /// while the cache is off.
    pub stack: Stack,
}

/// How long the starting thread waits for the owner's word on its bus:
/// clearing the bus and starting the controller take well under a
/// millisecond.
const START_WAIT: Duration = Duration::from_secs(1);

/// **A bus its owner thread makes** ([`spawn_owner`]): the internal bus's
/// [`Bus`], or the tower's (tower_bus.rs). A trait names what several types
/// can each do in their own way: here, be made on a wiring, which
/// [`spawn_owner`] calls on the new thread for whichever type its `run`
/// takes. `Sized`, which every plain struct is, lets `make` answer the type
/// itself.
pub trait MadeOnItsThread: Sized {
    /// Clock the bus free and start its controller, on the calling thread's
    /// core: the bus's error when it did not start.
    fn make(wiring: &'static Wiring) -> Result<Self, EspError>;
}

impl MadeOnItsThread for Bus {
    fn make(wiring: &'static Wiring) -> Result<Bus, EspError> {
        Bus::new(wiring)
    }
}

/// **Start a bus's owner thread**: pinned to its core, it makes the bus
/// there (see "Made on its owner's thread, pinned to its core" above), says
/// whether that worked, then hands the bus to `run`, which keeps it for
/// good. Answers once the thread has said: the bus's error when it did not
/// start.
///
/// `run` is a closure, a function together with the values it captured.
/// The bounds say what it must be: `FnOnce(Made)`, called once, with the bus;
/// `Send`, so that what it captured may move to the new thread; `'static`,
/// borrowing nothing that could end before the thread does. `Made` is the
/// bus's type, [`Bus`] or the tower's, which the compiler reads from what
/// `run` takes; it is made on the new thread, so it need not be `Send`.
pub fn spawn_owner<Made, Run>(wiring: &'static Wiring, owner: &Owner, run: Run) -> Result<(), EspError>
where
    Made: MadeOnItsThread,
    Run: FnOnce(Made) + Send + 'static,
{
    // The thread's word on its bus: a channel with room for that one
    // message, so that the thread never waits to send it.
    let (started, answer) = channels::sync_channel::<Result<(), EspError>>(1);
    let configuration = placement::thread_configuration(owner.name, owner.stack_bytes, owner.priority, owner.core, owner.stack);
    configuration.set()?;
    // The stack size given to std as well: std passes its own to pthread,
    // which would override the configuration's.
    let spawned = std::thread::Builder::new()
        .name(owner.name.to_string_lossy().into_owned())
        .stack_size(owner.stack_bytes)
        .spawn(move || {
            let bus = match Made::make(wiring) {
                Ok(bus) => bus,
                Err(error) => {
                    // Nobody but the starting thread listens, and it may
                    // have given up waiting, so a failed send is ignored.
                    let _ = started.send(Err(error));
                    return;
                }
            };
            let _ = started.send(Ok(()));
            run(bus);
        });
    // Back to the defaults for any thread spawned after this one.
    let restored = ThreadSpawnConfiguration::default().set();
    if spawned.is_err() {
        return Err(EspError::from_infallible::<{ sys::ESP_ERR_NO_MEM }>());
    }
    restored?;
    match answer.recv_timeout(START_WAIT) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(error),
        Err(_) => Err(EspError::from_infallible::<{ sys::ESP_ERR_TIMEOUT }>()),
    }
}

/// **Clock the bus free: nine clocks on SCL, then a STOP.**
///
/// A part caught mid-byte by a reset of the board holds SDA low, waiting for
/// clocks that will not come, and then nothing on the bus answers; nine clocks
/// finish any byte it was sending, and the STOP ends its transaction
/// (protocol.md, the `i2c` warning). Done with the pins as plain open-drain
/// GPIO, before the controller takes them.
pub(super) fn clear(wiring: &Wiring) {
    let (sda, scl) = (wiring.sda_gpio, wiring.scl_gpio);
    // SAFETY: plain GPIO register calls on two pins nothing else uses yet.
    unsafe {
        for pin in [sda, scl] {
            sys::gpio_reset_pin(pin);
            sys::gpio_set_direction(pin, sys::gpio_mode_t_GPIO_MODE_INPUT_OUTPUT_OD);
            sys::gpio_set_level(pin, 1);
        }
        for _ in 0..9 {
            sys::gpio_set_level(scl, 0);
            sys::esp_rom_delay_us(5);
            sys::gpio_set_level(scl, 1);
            sys::esp_rom_delay_us(5);
        }
        // A STOP: SDA rises while SCL is high.
        sys::gpio_set_level(scl, 0);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(sda, 0);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(scl, 1);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(sda, 1);
        sys::esp_rom_delay_us(5);
    }
}
