//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The internal I2C bus: the P4's controller 0 on GPIO7 (SDA) and GPIO8 (SCL)
//! at 100 kHz, with the INA226, the SEN0253 (its BMP280 and BNO055) and the
//! SHT45 (doc/pinmap.md, "The SEN0253 and the SHT45"). The board's own 2.2 kΩ
//! pull the lines up.

use std::time::Duration;

use esp_idf_svc::hal::gpio::{InputPin, OutputPin};
use esp_idf_svc::hal::i2c::{I2c, I2cConfig, I2cDriver};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::{self, EspError};

/// The bus's two pins, by number, for the clearing below.
const SDA_GPIO: i32 = 7;
const SCL_GPIO: i32 = 8;

/// The controller's number: I2C0.
const PORT: sys::i2c_port_t = 0;

/// 100 kHz: this bus stays there (pinmap.md), for its capacitance.
const BAUDRATE_HZ: u32 = 100_000;

/// How long one transaction may take, in FreeRTOS ticks (1 ms each at the
/// 1 kHz tick in sdkconfig.defaults).
const TRANSACTION_TICKS: u32 = 30;

/// How long the controller lets a part hold SCL low: past the BNO055's 20 ms of
/// clock stretching (protocol.md, "Analysis", the room's air row).
const STRETCH_LIMIT: Duration = Duration::from_millis(25);

/// The internal bus, with its driver.
pub struct Bus {
    driver: I2cDriver<'static>,
}

impl Bus {
    /// Clock the bus free, then start the controller on it.
    ///
    /// The pins arrive as esp-idf-hal's types, which the driver takes over;
    /// `impl InputPin + OutputPin` accepts whichever pin type is passed, so
    /// this function needs no generic name for each.
    pub fn new<Controller: I2c + 'static>(
        controller: Controller,
        sda: impl InputPin + OutputPin + 'static,
        scl: impl InputPin + OutputPin + 'static,
    ) -> Result<Bus, EspError> {
        clear();
        let config = I2cConfig::new()
            .baudrate(Hertz(BAUDRATE_HZ))
            .timeout(STRETCH_LIMIT.into());
        let driver = I2cDriver::new(controller, sda, scl, &config)?;
        Ok(Bus { driver })
    }

    /// Clock the bus free while the controller holds it: the pins back to
    /// plain GPIO for the nine clocks and the STOP, then given back to the
    /// controller, its queues emptied. After an `i2c` warning (protocol.md):
    /// a part holding SDA low would otherwise silence the whole bus.
    pub fn recover(&mut self) {
        clear();
        // SAFETY: the legacy driver's own calls on the port it installed.
        unsafe {
            sys::i2c_set_pin(PORT, SDA_GPIO, SCL_GPIO, true, true, sys::i2c_mode_t_I2C_MODE_MASTER);
            sys::i2c_reset_tx_fifo(PORT);
            sys::i2c_reset_rx_fifo(PORT);
        }
    }

    /// Whether anything acknowledges an address: a START, the address with
    /// the write bit, and a STOP, which every part here acknowledges (the
    /// SHT45 refuses a read with nothing measured, so a read would miss it).
    pub fn answers(&mut self, address: u8) -> bool {
        // SAFETY: the legacy driver's command list, built, run and freed here.
        unsafe {
            let commands = sys::i2c_cmd_link_create();
            if commands.is_null() {
                return false;
            }
            sys::i2c_master_start(commands);
            sys::i2c_master_write_byte(commands, address << 1, true);
            sys::i2c_master_stop(commands);
            let status = sys::i2c_master_cmd_begin(PORT, commands, 10);
            sys::i2c_cmd_link_delete(commands);
            status == sys::ESP_OK
        }
    }

    /// Write bytes to a part.
    pub fn write(&mut self, address: u8, bytes: &[u8]) -> Result<(), EspError> {
        self.driver.write(address, bytes, TRANSACTION_TICKS)
    }

    /// Read bytes from a part.
    pub fn read(&mut self, address: u8, buffer: &mut [u8]) -> Result<(), EspError> {
        self.driver.read(address, buffer, TRANSACTION_TICKS)
    }

    /// Write a register's address, then read from it, with a repeated start.
    pub fn write_read(&mut self, address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), EspError> {
        self.driver.write_read(address, bytes, buffer, TRANSACTION_TICKS)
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
}

/// Clock the bus free: nine clocks on SCL, then a STOP.
///
/// A part caught mid-byte by a reset of the board holds SDA low, waiting for
/// clocks that will not come, and then nothing on the bus answers; nine clocks
/// finish any byte it was sending, and the STOP ends its transaction
/// (protocol.md, the `i2c` warning). Done with the pins as plain open-drain
/// GPIO, before the controller takes them.
fn clear() {
    // SAFETY: plain GPIO register calls on two pins nothing else uses yet.
    unsafe {
        for pin in [SDA_GPIO, SCL_GPIO] {
            sys::gpio_reset_pin(pin);
            sys::gpio_set_direction(pin, sys::gpio_mode_t_GPIO_MODE_INPUT_OUTPUT_OD);
            sys::gpio_set_level(pin, 1);
        }
        for _ in 0..9 {
            sys::gpio_set_level(SCL_GPIO, 0);
            sys::esp_rom_delay_us(5);
            sys::gpio_set_level(SCL_GPIO, 1);
            sys::esp_rom_delay_us(5);
        }
        // A STOP: SDA rises while SCL is high.
        sys::gpio_set_level(SCL_GPIO, 0);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(SDA_GPIO, 0);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(SCL_GPIO, 1);
        sys::esp_rom_delay_us(5);
        sys::gpio_set_level(SDA_GPIO, 1);
        sys::esp_rom_delay_us(5);
    }
}
