//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Every GPIO the firmware uses, by name, in one file.** A driver asks here for its pins and
//! nowhere else: main.rs and drivers/mod.rs's `setup`, which starts the devices, name none, and no
//! driver keeps a pin's number of its own. Moving a part to another pin is a change of one line
//! here, and of its row in the wiring document.
//!
//! **[doc/pinmap.md](../../doc/pinmap.md) stays the wiring's only document**: its table "The P4's
//! pins" says what each pin does and where its wire goes, and its sections say why. This file is
//! the code's copy of the numbers alone, kept honest by a test, crates/firmware_host's
//! tests/pinmap.rs, which reads that table and this file and fails when a GPIO is in one and not
//! the other. Change both together, then run `cargo test` in crates/firmware_host.
//!
//! ## One constant a pin: `Option<u8>`
//!
//! Each pin is `pub const NAME: Option<u8>`, grouped by part in doc/pinmap.md's order:
//!
//! - **`Some(52)`**: the pin is GPIO52, and the driver uses it.
//! - **`None`**: the part has no pin for this function. Either the function is absent -- the wire
//!   is not there, and the driver goes without it -- or it is wired in hardware and nothing is left
//!   for the firmware to do, as with the display's backlight, tied to 3.3 V on the module's
//!   header. Each constant's notes say which, and what its driver does then:
//!   - **a pin its part cannot run without** (the DShot line's, a bus's clock): the driver refuses
//!     to start, with its usual boot warning, the text naming the constant, as `the DShot line did
//!     not start: ESC_DSHOT is None in pinmap.rs`. The rest of the board starts as usual;
//!   - **a pin its part can do without** (the ESC's telemetry, the BOOT button): the driver skips
//!     that function and says so in one warning at boot;
//!   - **a pin wired in hardware** (the display's backlight and reset): nothing is said, as
//!     nothing is missing.
//!
//! `u8`, an unsigned byte, holds every GPIO the P4 has, 0 to 54. ESP-IDF's C calls number a pin
//! with a signed `int` instead, -1 there meaning "no pin" (GPIO_NUM_NC, "not connected"):
//! [`gpio_number`] makes that number, for the drivers that call ESP-IDF directly.
//!
//! ## The Rust in this file
//!
//! - **`const`**: a value fixed when the firmware is compiled. It has no place in memory of its
//!   own: the compiler writes the value into every place that names it, so `ESC_DSHOT` costs what
//!   writing `Some(52)` there would.
//! - **`Option<u8>` in a `const`**: `Option` is an enum, a value that is one of its variants,
//!   `Some` with a value inside or `None`; built from constants, it is a constant too. A driver
//!   looks inside with `match`, which must name both variants, so a `None` cannot be forgotten.
//! - **`const fn`**: a function the compiler may run while it compiles, to work out a constant or
//!   to check one: [`gpio_number`] gives the DShot line's interrupt its pin as a constant
//!   (drivers/dshot.rs), and [`no_two_share_a_gpio`] checks every pin below before the firmware
//!   exists. A `const fn` runs at run time too, as any function, when called there.
//! - **`const _: () = ...;`**: a constant with no name, made only so that the compiler works out
//!   its value: the check that runs while computing it fails the build when it panics. Nothing of
//!   it reaches the board.
//! - **`&[Listed]`**: a slice, a reference to a list whose length the compiler counts, so that no
//!   count is written by hand ([`EVERY_PIN`]).
//! - **`#[cfg(target_os = "espidf")]`**: the item after it is compiled for the board alone.
//!   crates/firmware_host compiles this file on the desktop for its test, where esp-idf-hal and
//!   ESP-IDF's settings do not exist; everything they need is marked so (`take`, and the check of
//!   the C6's pins against ESP-IDF's settings).
//!
//! ## Pins made from their numbers (`take`): why the `unsafe` is sound here
//!
//! esp-idf-hal hands each pin out once, as a value of its own type (`Gpio52`, in
//! `Peripherals::take().pins`), and `Peripherals::take` succeeds once a boot: a driver that owns
//! the value has the compiler's proof that nothing else drives that pin. A pin made from its
//! number with esp-idf-hal's `AnyIOPin::steal` carries no such proof, so `steal` is `unsafe`: the
//! compiler cannot check it, and we promise it instead. The promise holds here because:
//!
//! 1. **every `Some` below is a different GPIO**: [`no_two_share_a_gpio`] fails the build
//!    otherwise;
//! 2. **each constant belongs to one driver**, which makes its pin once, at its start, and each
//!    driver is started once: by drivers/mod.rs's `setup`, or by the console's `Stand::new` for
//!    the BOOT button and the Wi-Fi; and
//! 3. **nothing takes `peripherals.pins`**: no code names a pin there, so no second value of a
//!    pin this file gives out exists anywhere.
//!
//! A pin made twice would not corrupt memory -- esp-idf-hal's pin values hold only the number --
//! but two drivers would then set one pad, each undoing the other. The drivers that call ESP-IDF
//! directly with a pin's number (the DShot line's RMT, the card's slot, the microphones' I2S, both
//! I2C buses) make no pin value at all; the same three points make their numbers theirs alone.
//!
//! ## Pins this file leaves out
//!
//! The board's own that the firmware never names: GPIO3 (its LED), GPIO9 and GPIO12 (its
//! microphone) and GPIO6, a line to the C6 that no setting of ESP-Hosted's names; GPIO24 and
//! GPIO25, the USB Serial/JTAG's, fixed in the chip; and GPIO48, spare, on the card's IO supply
//! (doc/pinmap.md, "The P4's pins").

use std::fmt;

// --- the ESC and the motor (doc/pinmap.md, "The ESC and the motor") ---------------------------------

/// **The DShot line**, to the ESC's signal pad, PWM: the commands go out on it and the ESC's
/// electrical speed comes back on the same wire (drivers/dshot.rs). The RMT transmits push-pull,
/// then lets go to an input with the P4's pull-up while the ESC answers; with no frames to send it
/// holds the line low, so that no current flows into an unpowered ESC. Row 52 of the IO board,
/// whose GND pin carries the signal's return. Any GPIO the RMT reaches through the GPIO matrix
/// would do; not a strapping pin, so the ESC cannot change the boot.
/// **Cannot be None**: without it, no frames and no motor (the `dshot` warning).
pub const ESC_DSHOT: Option<u8> = Some(52);

/// **The ESC's telemetry pad, TLM**: UART1's receiver at 115200 baud, a 10-byte packet each time a
/// DShot frame asks for one (drivers/esc_telemetry.rs). No pull-up: AM32 holds the line up
/// between packets, and none may feed the pad of an unpowered ESC. A strapping pin, read only
/// with an eFuse that is never burnt, so the ESC may hold it at reset; GPIO37 would pass the ROM's
/// boot print to the pad, and GPIO48 is on the card's supply. **May be None**: no ESC
/// temperature, said once by the `esc_telemetry` warning at boot.
pub const ESC_TELEMETRY: Option<u8> = Some(34);

// --- the internal I2C bus: the INA226, the AHT20 and BMP280 module and the SHT45 ----------------
// (doc/pinmap.md, "The INA226" and "The AHT20, the BMP280 and the SHT45")

/// **The internal bus's data line, SDA**: the P4's I2C controller 0 at 100 kHz, on ESP-IDF's
/// master driver (drivers/bus.rs), with the INA226 at 0x40, the AHT20 at 0x38, the BMP280 at 0x76
/// or 0x77 and the SHT45 at 0x44. The board's own 2.2 kΩ (R18) pulls it up; the I2C block's three
/// columns, printed 7/D. **Cannot be None**: the bus does not start (the `i2c` warning), and
/// without the INA226 the motor stops.
pub const INTERNAL_I2C_DATA: Option<u8> = Some(7);

/// **The internal bus's clock, SCL**, beside [`INTERNAL_I2C_DATA`]: the board's R19 pulls it up;
/// printed 8/C. **Cannot be None**, as the data line.
pub const INTERNAL_I2C_CLOCK: Option<u8> = Some(8);

// --- the tower's I2C bus: the SDP810 and the QMI8658C -------------------------------------------
// (doc/pinmap.md, "The SDP810" and "The QMI8658C")

/// **The tower's data line, SDA**: the P4's I2C controller 1 at 384 kHz, on the firmware's own
/// transfers (components/tower_i2c; drivers/tower_bus.rs), with the SDP810 at 0x25 and the
/// QMI8658C at 0x6B or 0x6A, through TOWER_I2C_SOCKET; the 2.2 kΩ at the socket pull it up. Row
/// 22. A controller of its own: the internal bus stays at 100 kHz, and the vibration sensor's
/// stream needs fast mode. **Cannot be None**: the tower's bus does not start (the
/// `i2c` warning): no wake pressure, no vibration.
pub const TOWER_I2C_DATA: Option<u8> = Some(22);

/// **The tower's clock, SCL**, beside [`TOWER_I2C_DATA`]: row 23. **Cannot be None**, as the
/// data line.
pub const TOWER_I2C_CLOCK: Option<u8> = Some(23);

// --- the HX711 and the load cell (doc/pinmap.md, "The HX711 and the load cell") -----------------

/// **The HX711's data out, DT**: an input with the P4's pull-up, low when a result is ready; its
/// falling edge interrupts, and the cell's thread stamps the result with it (cell.rs). Row 20.
/// **Cannot be None**: no thrust (the `hx711_late` warning).
pub const HX711_DATA: Option<u8> = Some(20);

/// **The HX711's clock, SCK**: an output, low, which clocks each result out (drivers/hx711.rs);
/// held high for over 60 µs it powers the chip down, which the reset at start-up uses. Row 21.
/// **Cannot be None**, as DT.
pub const HX711_CLOCK: Option<u8> = Some(21);

// --- the microphones (doc/pinmap.md, "The microphones") ------------------------------------------
//
// Each microphone has an I2S bus of its own, and **the bus's number is the P4's I2S controller's**:
// bus 0 is I2S0, and so on. Each bus's controller drives the bit clock and the word select and
// reads the data line, which takes the P4's pull-down (drivers/microphone.rs). Which position each
// bus records is config.json's `microphone_buses`, so the sockets' names below are the defaults'.
// **None of a bus's three can be None**: that bus does not start (the `microphone` warning), and
// the position on it records nothing.

/// **I2S bus 1, its bit clock (SCK)**: MIC_TOP_SOCKET, the top's by default.
pub const MICROPHONE_BUS_1_BIT_CLOCK: Option<u8> = Some(49);
/// **I2S bus 1, its word select (WS)**: low for the left slot, where every module's L/R pad puts
/// its microphone.
pub const MICROPHONE_BUS_1_WORD_SELECT: Option<u8> = Some(50);
/// **I2S bus 1, its data in (SD)**.
pub const MICROPHONE_BUS_1_DATA: Option<u8> = Some(51);

/// **I2S bus 0, its bit clock (SCK)**: MIC_PLANE_SOCKET, the plane's by default, on the board's
/// SPI port, printed 28/SCK.
pub const MICROPHONE_BUS_0_BIT_CLOCK: Option<u8> = Some(28);
/// **I2S bus 0, its word select (WS)**: printed 29/MO.
pub const MICROPHONE_BUS_0_WORD_SELECT: Option<u8> = Some(29);
/// **I2S bus 0, its data in (SD)**: printed 30/MI.
pub const MICROPHONE_BUS_0_DATA: Option<u8> = Some(30);

/// **I2S bus 2, its bit clock (SCK)**: MIC_BOTTOM_SOCKET, the bottom's by default.
pub const MICROPHONE_BUS_2_BIT_CLOCK: Option<u8> = Some(31);
/// **I2S bus 2, its word select (WS)**.
pub const MICROPHONE_BUS_2_WORD_SELECT: Option<u8> = Some(32);
/// **I2S bus 2, its data in (SD)**.
pub const MICROPHONE_BUS_2_DATA: Option<u8> = Some(33);

// --- the display (doc/pinmap.md, "The display") -------------------------------------------------
//
// The ILI9341 has the SPI2 host to itself, with DMA, in mode 0 at 10 MHz (display.rs). The clock,
// the data out, the chip select and the data or command select **cannot be None**: the display
// does not start (the `display` warning), and the stand runs on without a screen.

/// **The display's SPI clock (SCK)**: row 4. The pad JTAG's MTMS, idle while JTAG goes over USB.
pub const DISPLAY_CLOCK: Option<u8> = Some(4);

/// **The display's data in, SDI (the P4's MOSI)**: row 5. The pad JTAG's MTDO, idle as GPIO4.
pub const DISPLAY_DATA_OUT: Option<u8> = Some(5);

/// **The display's chip select (CS)**, driven by the firmware as a plain output, low around each
/// command, its arguments, a run of pixels or a read (drivers/ili9341.rs): a read needs DC low for
/// its command and high for its answer inside one low period of CS. Row 36. A strapping pin, read
/// only with BOOT held; the board's pull-up (R3) holds it high through reset, which keeps the
/// panel's SDO open while the ROM prints on GPIO37, and rules out the strapping read of GPIO38.
pub const DISPLAY_CHIP_SELECT: Option<u8> = Some(36);

/// **The display's data out, SDO (the P4's MISO)**: read back at 1 MHz, with the P4's pull-up, so
/// that the board finds the panel by its power mode -- a write alone succeeds with no panel there
/// -- and a missing panel reads 0xFF. The UART port, printed 37/T: the ROM prints its boot lines
/// here, while CS high keeps the panel's SDO open. **May be None**: the panel is drawn and never
/// read, so `probe` cannot tell that it is there, and a panel that reset itself is not set up
/// again; said once by a `display` warning at boot.
pub const DISPLAY_DATA_IN: Option<u8> = Some(37);

/// **The display's data or command select (DC)**: low for a command, high for its arguments and
/// pixels. The UART port, printed 38/R: UART0's receiver, so the console runs on USB Serial/JTAG
/// alone. A strapping pin, read only with GPIO35 and GPIO36 both low, which GPIO36's pull-up rules
/// out.
pub const DISPLAY_DATA_COMMAND: Option<u8> = Some(38);

/// **The display's backlight, LED.** None: wired in hardware, to the module's VCC at the header,
/// so the backlight is on whenever the display has power, and nothing is said. Given a pin, the
/// display drives it high at its start and holds it there, never lower.
pub const DISPLAY_LED: Option<u8> = None;

/// **The display's RESET.** None: wired in hardware, 10 kΩ from VCC and 1 µF to GND at the header,
/// which hold RESET low for about 7 ms at power-up; the panel's software reset covers a restart of
/// the board. Nothing is said. Given a pin, the display drives it low for a millisecond and then
/// high, and waits 120 ms, before the panel's own set-up.
pub const DISPLAY_RESET: Option<u8> = None;

// --- the board's own: the Wi-Fi's ESP32-C6 (doc/pinmap.md, "The host: USB and Wi-Fi") -------------
//
// **The FireBeetle wires the C6 itself**, as Espressif's P4 Function EV board does, on SDIO slot 1
// of the P4's SDMMC host, which the card's slot 0 shares (drivers/card.rs, "The shared host").
// **ESP-IDF's settings alone set these**: ESP-Hosted takes its pins from the sdkconfig, through the
// function board's preset in sdkconfig.defaults (`CONFIG_ESP_HOSTED_P4_DEV_BOARD_FUNC_BOARD`), and
// nothing here can move them. They are listed so that no part of the stand is put on them, and
// the board's image checks them against the sdkconfig it was built with (the `const` checks at the
// end of this file): **a build whose sdkconfig differs fails**, so this file cannot drift from it.
// None of them can be None.

/// **The C6's SDIO data line 0 (D0)**, ESP-Hosted's `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D0`.
pub const C6_SDIO_DATA_0: Option<u8> = Some(14);
/// **The C6's SDIO data line 1 (D1)**, `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D1`.
pub const C6_SDIO_DATA_1: Option<u8> = Some(15);
/// **The C6's SDIO data line 2 (D2)**, `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D2`.
pub const C6_SDIO_DATA_2: Option<u8> = Some(16);
/// **The C6's SDIO data line 3 (D3)**, `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D3`.
pub const C6_SDIO_DATA_3: Option<u8> = Some(17);
/// **The C6's SDIO clock (CLK)**, `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CLK`.
pub const C6_SDIO_CLOCK: Option<u8> = Some(18);
/// **The C6's SDIO command line (CMD)**, `CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CMD`.
pub const C6_SDIO_COMMAND: Option<u8> = Some(19);

/// **The C6's EN**, its reset: ESP-Hosted's `CONFIG_ESP_HOSTED_HOST_RESET_GPIO`, which it drives
/// to reset the C6 as the Wi-Fi starts. While the Wi-Fi stays off from boot, wifi.rs holds it low,
/// the C6 in reset, so that a software restart of the P4 does not leave the C6 beaconing the
/// previous boot's network ("Wi-Fi off from boot" there).
pub const C6_ENABLE: Option<u8> = Some(54);

// --- the board's own: BOOT (doc/pinmap.md, "The P4's pins") -------------------------------------

/// **The BOOT button**: an input with its own pull-up on, looked at on every pass of the main loop
/// for its 5 s hold, `wifi defaults` (console.rs; boot_button.rs). The board's R24 is not fitted,
/// so the pull-up is the P4's. A strapping pin, the download mode when low at a reset: never an
/// output, never pulled down. **May be None**: `wifi defaults` over USB alone then brings the
/// defaults back, said once by a `boot` warning at boot.
pub const BOOT_BUTTON: Option<u8> = Some(35);

// --- the board's own: the microSD card (drivers/card.rs, "The wiring") ---------------------------
//
// **The card's slot is SDMMC slot 0, on the P4's own IO-MUX pins**, the only path slot 0 has:
// these are the chip's, and the board's wiring follows them. GPIO39 to GPIO48 take their supply
// from the P4's LDO channel 4, which the card's driver turns on. The clock, the command line and
// the four data lines **cannot be None**: the card is not mounted, its state saying which
// constant is None.

/// **The card's clock (CLK).**
pub const CARD_CLOCK: Option<u8> = Some(43);
/// **The card's command line (CMD)**, with the board's 51 kΩ pull-up.
pub const CARD_COMMAND: Option<u8> = Some(44);
/// **The card's data line 0 (D0)**, with the board's 51 kΩ pull-up, as each data line.
pub const CARD_DATA_0: Option<u8> = Some(39);
/// **The card's data line 1 (D1).**
pub const CARD_DATA_1: Option<u8> = Some(40);
/// **The card's data line 2 (D2).**
pub const CARD_DATA_2: Option<u8> = Some(41);
/// **The card's data line 3 (D3).**
pub const CARD_DATA_3: Option<u8> = Some(42);

/// **The card's power switch**: slot 0's fifth data line on the chip, here the gate of a P-channel
/// MOSFET (Q1) between the board's 3.3 V and the card, with 51 kΩ (R4) to ground: low or not
/// driven, the card has power; high, none. Driven low at the start, and high for 250 ms before the
/// boot's first mount, so that a card left half way through something by the boot before starts
/// afresh. Never reset to ESP-IDF's default, whose pull-up against R4 would leave the card half
/// powered. **May be None**: R4 alone then holds the card on, and its power is never cycled; said
/// once by a `card` warning at boot.
pub const CARD_POWER_SWITCH: Option<u8> = Some(45);

// --- the list, and its checks ---------------------------------------------------------------------

/// **Who wired a pin**, for the test that holds this file to doc/pinmap.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wired {
    /// **The stand**: a jumper or a lead of the stand's own, a row of doc/pinmap.md's table "The
    /// P4's pins".
    ByTheStand,
    /// **The board**: the FireBeetle's own wiring, named in the paragraph under that table, never
    /// in it.
    OnTheBoard,
}

/// **One pin of the list**: its constant's name, its value and who wired it.
pub struct Listed {
    pub name: &'static str,
    pub pin: Option<u8>,
    /// `allow(dead_code)`: only crates/firmware_host's test reads it, and the firmware's own build,
    /// which never does, would warn of a field never read.
    #[allow(dead_code)]
    pub wired: Wired,
}

/// **Every pin above, in their order**: the build's check reads it ([`no_two_share_a_gpio`]), and
/// so does the desktop's test, which also finds every `pub const` of this file here, by name.
pub const EVERY_PIN: &[Listed] = &[
    Listed { name: "ESC_DSHOT", pin: ESC_DSHOT, wired: Wired::ByTheStand },
    Listed { name: "ESC_TELEMETRY", pin: ESC_TELEMETRY, wired: Wired::ByTheStand },
    Listed { name: "INTERNAL_I2C_DATA", pin: INTERNAL_I2C_DATA, wired: Wired::ByTheStand },
    Listed { name: "INTERNAL_I2C_CLOCK", pin: INTERNAL_I2C_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "TOWER_I2C_DATA", pin: TOWER_I2C_DATA, wired: Wired::ByTheStand },
    Listed { name: "TOWER_I2C_CLOCK", pin: TOWER_I2C_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "HX711_DATA", pin: HX711_DATA, wired: Wired::ByTheStand },
    Listed { name: "HX711_CLOCK", pin: HX711_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_1_BIT_CLOCK", pin: MICROPHONE_BUS_1_BIT_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_1_WORD_SELECT", pin: MICROPHONE_BUS_1_WORD_SELECT, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_1_DATA", pin: MICROPHONE_BUS_1_DATA, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_0_BIT_CLOCK", pin: MICROPHONE_BUS_0_BIT_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_0_WORD_SELECT", pin: MICROPHONE_BUS_0_WORD_SELECT, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_0_DATA", pin: MICROPHONE_BUS_0_DATA, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_2_BIT_CLOCK", pin: MICROPHONE_BUS_2_BIT_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_2_WORD_SELECT", pin: MICROPHONE_BUS_2_WORD_SELECT, wired: Wired::ByTheStand },
    Listed { name: "MICROPHONE_BUS_2_DATA", pin: MICROPHONE_BUS_2_DATA, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_CLOCK", pin: DISPLAY_CLOCK, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_DATA_OUT", pin: DISPLAY_DATA_OUT, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_CHIP_SELECT", pin: DISPLAY_CHIP_SELECT, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_DATA_IN", pin: DISPLAY_DATA_IN, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_DATA_COMMAND", pin: DISPLAY_DATA_COMMAND, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_LED", pin: DISPLAY_LED, wired: Wired::ByTheStand },
    Listed { name: "DISPLAY_RESET", pin: DISPLAY_RESET, wired: Wired::ByTheStand },
    Listed { name: "C6_SDIO_DATA_0", pin: C6_SDIO_DATA_0, wired: Wired::OnTheBoard },
    Listed { name: "C6_SDIO_DATA_1", pin: C6_SDIO_DATA_1, wired: Wired::OnTheBoard },
    Listed { name: "C6_SDIO_DATA_2", pin: C6_SDIO_DATA_2, wired: Wired::OnTheBoard },
    Listed { name: "C6_SDIO_DATA_3", pin: C6_SDIO_DATA_3, wired: Wired::OnTheBoard },
    Listed { name: "C6_SDIO_CLOCK", pin: C6_SDIO_CLOCK, wired: Wired::OnTheBoard },
    Listed { name: "C6_SDIO_COMMAND", pin: C6_SDIO_COMMAND, wired: Wired::OnTheBoard },
    Listed { name: "C6_ENABLE", pin: C6_ENABLE, wired: Wired::OnTheBoard },
    Listed { name: "BOOT_BUTTON", pin: BOOT_BUTTON, wired: Wired::OnTheBoard },
    Listed { name: "CARD_CLOCK", pin: CARD_CLOCK, wired: Wired::OnTheBoard },
    Listed { name: "CARD_COMMAND", pin: CARD_COMMAND, wired: Wired::OnTheBoard },
    Listed { name: "CARD_DATA_0", pin: CARD_DATA_0, wired: Wired::OnTheBoard },
    Listed { name: "CARD_DATA_1", pin: CARD_DATA_1, wired: Wired::OnTheBoard },
    Listed { name: "CARD_DATA_2", pin: CARD_DATA_2, wired: Wired::OnTheBoard },
    Listed { name: "CARD_DATA_3", pin: CARD_DATA_3, wired: Wired::OnTheBoard },
    Listed { name: "CARD_POWER_SWITCH", pin: CARD_POWER_SWITCH, wired: Wired::OnTheBoard },
];

/// The P4's highest GPIO: it has GPIO0 to GPIO54.
pub const HIGHEST_GPIO: u8 = 54;

/// **No two pins on one GPIO, and none past the P4's last**: run by the compiler, at the `const _`
/// below, over [`EVERY_PIN`]. Two `None`s share nothing. Each pin is compared with every one after
/// it, so a pair is compared once.
///
/// `while` and not `for`: a `for` loop calls an iterator's methods, which a `const fn` may not yet
/// call, so the indexes are counted by hand. `if let (Some(one), Some(other)) = ...` builds a pair
/// and matches both halves at once: it runs only when both pins are `Some`.
pub const fn no_two_share_a_gpio(pins: &[Listed]) {
    let mut first = 0;
    while first < pins.len() {
        if let Some(number) = pins[first].pin {
            if number > HIGHEST_GPIO {
                // **The build stops here** when a pin is past GPIO54: the message is its name.
                panic!("{}", pins[first].name);
            }
        }
        let mut second = first + 1;
        while second < pins.len() {
            if let (Some(one), Some(other)) = (pins[first].pin, pins[second].pin) {
                if one == other {
                    // **The build stops here** when two pins share a GPIO: the message is the name
                    // of the later of the two in the list; look for the other with its number.
                    panic!("{}", pins[second].name);
                }
            }
            second += 1;
        }
        first += 1;
    }
}

// The check, run while the firmware compiles, and again whenever crates/firmware_host compiles this
// file: a constant with no name, whose value is `()`, nothing, and whose working out runs the
// check. A panic in it is a build error, `evaluation panicked`, with the message above.
const _: () = no_two_share_a_gpio(EVERY_PIN);

// --- what the drivers call ------------------------------------------------------------------------

/// **A pin its part cannot run without, and set to `None` here**: the error a driver refuses to
/// start with. Its words, `ESC_DSHOT is None in pinmap.rs`, end the driver's own warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unwired {
    /// The constant's name.
    pub name: &'static str,
}

// `Display` is what `format!("{}")` and `to_string()` print: here the sentence.
impl fmt::Display for Unwired {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} is None in pinmap.rs", self.name)
    }
}

/// **A pin its part cannot run without**: its number, or [`Unwired`] for a `None`. `name` is the
/// constant's name, for the error's words: the caller writes it beside the constant, as
/// `required(ESC_DSHOT, "ESC_DSHOT")`.
pub fn required(pin: Option<u8>, name: &'static str) -> Result<u8, Unwired> {
    match pin {
        Some(number) => Ok(number),
        None => Err(Unwired { name }),
    }
}

/// **ESP-IDF's number for a pin**: its GPIO as a signed `int`, as ESP-IDF's C calls and structures
/// take it, or -1, ESP-IDF's GPIO_NUM_NC, "not connected", for `None`. A `const fn`, so that a
/// driver's constant can be made from it, as drivers/dshot.rs's `GPIO` is. A driver whose pin
/// cannot be None refuses to start before it would ever hand ESP-IDF that -1.
///
/// `number as i32` widens the byte to the signed number, every value kept.
pub const fn gpio_number(pin: Option<u8>) -> i32 {
    match pin {
        Some(number) => number as i32,
        None => -1,
    }
}

/// **A pin as a sentence names it**: `GPIO35`; for a `None`, `no GPIO (None in pinmap.rs)`.
pub fn gpio_words(pin: Option<u8>) -> String {
    match pin {
        Some(number) => format!("GPIO{number}"),
        None => "no GPIO (None in pinmap.rs)".to_string(),
    }
}

/// **A pin's row of the IO board**, where its jumper plugs in, as a sentence names it: `row 34`, a
/// row being printed with its GPIO's number; for a `None`, `no row (None in pinmap.rs)`.
pub fn row_words(pin: Option<u8>) -> String {
    match pin {
        Some(number) => format!("row {number}"),
        None => "no row (None in pinmap.rs)".to_string(),
    }
}

// --- the board's image alone ------------------------------------------------------------------------

/// **esp-idf-hal's value for a pin of this file**, for a driver that hands its pins to
/// esp-idf-hal's own drivers (`PinDriver`, `SpiDriver`, `UartRxDriver`): an `AnyIOPin`, which is
/// every kind of pin, input and output, made from the number; [`Unwired`] for a `None`.
///
/// # Safety
///
/// **The caller is the one driver this file gives the pin to, and makes it once**, at its start
/// ("Pins made from their numbers", above): then no other value of this pin exists. `unsafe fn`
/// passes the promise on to the caller, who writes it down as a `SAFETY:` comment where it calls.
#[cfg(target_os = "espidf")]
pub unsafe fn take(pin: Option<u8>, name: &'static str) -> Result<esp_idf_svc::hal::gpio::AnyIOPin<'static>, Unwired> {
    match pin {
        // SAFETY: the caller's promise, this function's own "Safety".
        Some(number) => Ok(unsafe { esp_idf_svc::hal::gpio::AnyIOPin::steal(number) }),
        None => Err(Unwired { name }),
    }
}

/// **A pin of this file that ESP-IDF's settings set**: true when it is `Some` and the number the
/// sdkconfig gives. bindgen copies each numeric setting into `esp_idf_svc::sys` as a constant, a
/// `u32`, so the comparison runs while compiling.
#[cfg(target_os = "espidf")]
const fn agrees(pin: Option<u8>, configured: u32) -> bool {
    match pin {
        Some(number) => number as u32 == configured,
        None => false,
    }
}

// **The C6's pins, held to the sdkconfig this image is built with**: ESP-Hosted's own settings,
// which the function board's preset gives and which are its only source. A build whose sdkconfig
// moved one fails here, its message saying which; so does one built without ESP-Hosted at all,
// whose sdkconfig has none of these settings (Cargo.toml, on the target folder, says how that
// happens). Each `const _` is checked while compiling, as the one above.
#[cfg(target_os = "espidf")]
const _: () = {
    use esp_idf_svc::sys;
    assert!(agrees(C6_SDIO_DATA_0, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D0), "C6_SDIO_DATA_0 is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D0");
    assert!(agrees(C6_SDIO_DATA_1, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D1), "C6_SDIO_DATA_1 is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D1");
    assert!(agrees(C6_SDIO_DATA_2, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D2), "C6_SDIO_DATA_2 is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D2");
    assert!(agrees(C6_SDIO_DATA_3, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D3), "C6_SDIO_DATA_3 is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_D3");
    assert!(agrees(C6_SDIO_CLOCK, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CLK), "C6_SDIO_CLOCK is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CLK");
    assert!(agrees(C6_SDIO_COMMAND, sys::CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CMD), "C6_SDIO_COMMAND is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_SDIO_PIN_CMD");
    assert!(agrees(C6_ENABLE, sys::CONFIG_ESP_HOSTED_HOST_RESET_GPIO), "C6_ENABLE is not the sdkconfig's CONFIG_ESP_HOSTED_HOST_RESET_GPIO");
};
