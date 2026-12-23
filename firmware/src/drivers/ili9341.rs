//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The ILI9341's SPI link: what mipidsi draws through, and a way to read the
//! panel's registers back for its probe (doc/pinmap.md, "The display").
//!
//! mipidsi's own `SpiInterface` only writes. This link implements mipidsi's
//! `Interface` trait the same way and adds [`PanelLink::read_register`]: the
//! panel's SDO on GPIO37, pinmap.rs's `DISPLAY_DATA_IN`, answers a read, so
//! the board can tell a panel that is there and awake from no panel at all --
//! a write alone succeeds either way.
//!
//! **Chip select is driven here, as a plain GPIO**, not by the SPI driver: a
//! read needs D/C low for its command and high for the answer, all inside one
//! low period of CS, and the SPI driver would raise CS between the two. Every
//! write is framed the same way, so CS is low exactly while one command, its
//! arguments or one run of pixels goes out, as mipidsi's own link has it.
//!
//! **Reads are slower than writes**: the ILI9341's serial read cycle is 150 ns
//! at best (its datasheet, 18.3.4), so they go through a second device on the
//! same bus at 1 MHz.

use esp_idf_svc::hal::gpio::{Output, PinDriver};
use esp_idf_svc::hal::spi::{SpiDeviceDriver, SpiDriver};
use esp_idf_svc::sys::EspError;
use mipidsi::interface::{Interface, InterfaceKind};

use crate::pinmap;

/// Read Display Power Mode (0Ah): bit 7 the booster on, 4 out of sleep, 3
/// normal mode, 2 the display on.
const READ_POWER_MODE: u8 = 0x0A;

/// What a panel that `init` left running answers: booster on, awake, normal
/// mode, display on.
pub const RUNNING: u8 = 0x9C;

/// The extended read many ILI9341 modules need before a register read: the
/// read's byte index, from 0x10 (as Adafruit's ILI9341 library does it).
const READ_INDEX: u8 = 0xD9;

/// The link mipidsi draws through.
pub struct PanelLink {
    /// Writes at the panel's 10 MHz; reads at 1 MHz; both on SPI2, with no
    /// chip select of their own.
    writer: SpiDeviceDriver<'static, &'static SpiDriver<'static>>,
    reader: SpiDeviceDriver<'static, &'static SpiDriver<'static>>,
    data_command: PinDriver<'static, Output>,
    chip_select: PinDriver<'static, Output>,
    /// Pixels are gathered here before each write.
    buffer: Vec<u8>,
}

impl PanelLink {
    pub fn new(
        writer: SpiDeviceDriver<'static, &'static SpiDriver<'static>>,
        reader: SpiDeviceDriver<'static, &'static SpiDriver<'static>>,
        data_command: PinDriver<'static, Output>,
        mut chip_select: PinDriver<'static, Output>,
        buffer_bytes: usize,
    ) -> Result<PanelLink, EspError> {
        chip_select.set_high()?;
        Ok(PanelLink { writer, reader, data_command, chip_select, buffer: vec![0; buffer_bytes] })
    }

    /// Read one of the panel's 8-bit registers.
    pub fn read_register(&mut self, command: u8) -> Result<u8, EspError> {
        let mut answer = [0u8; 1];
        self.chip_select.set_low()?;
        // The steps run inside a closure so that every exit, an error's too,
        // raises CS again below.
        let result = (|| {
            self.data_command.set_low()?;
            self.writer.write(&[READ_INDEX])?;
            self.data_command.set_high()?;
            self.writer.write(&[0x10])?;
            self.data_command.set_low()?;
            self.writer.write(&[command])?;
            self.data_command.set_high()?;
            self.reader.read(&mut answer)
        })();
        self.chip_select.set_high()?;
        result?;
        Ok(answer[0])
    }

    /// Send bytes with D/C at the level given, CS low around them.
    fn framed(&mut self, data: bool, bytes: &[u8]) -> Result<(), EspError> {
        self.chip_select.set_low()?;
        let result = match data {
            true => self.data_command.set_high(),
            false => self.data_command.set_low(),
        }
        .and_then(|()| self.writer.write(bytes));
        self.chip_select.set_high()?;
        result
    }

    /// The buffer's first `length` bytes, framed as pixel data.
    fn flush(&mut self, length: usize) -> Result<(), EspError> {
        if length == 0 {
            return Ok(());
        }
        self.chip_select.set_low()?;
        let result = self.data_command.set_high().and_then(|()| self.writer.write(&self.buffer[..length]));
        self.chip_select.set_high()?;
        result
    }
}

/// The self-test: the panel answers its power mode, and is running. `None`
/// when all is well, as every driver's probe answers.
pub fn probe(link: &mut PanelLink) -> Option<String> {
    match link.read_register(READ_POWER_MODE) {
        Ok(RUNNING) => None,
        // The data in's pull-up with nothing driving it, or a line held low.
        Ok(0xFF) | Ok(0x00) => Some(format!(
            "not answering: its SDO lead on {}, then its other leads and its 3.3 V",
            pinmap::gpio_words(pinmap::DISPLAY_DATA_IN)
        )),
        Ok(mode) => Some(format!("power mode 0x{mode:02X}, not 0x{RUNNING:02X}: asleep, or its display off")),
        Err(error) => Some(format!("not read: {error}")),
    }
}

/// The panel's power mode when it answers but is not running: it reset
/// itself and needs setting up again. `None` when running, or when nothing
/// answers (no panel: nothing to set up), or when the read fails.
pub fn power_mode_if_reset(link: &mut PanelLink) -> Option<u8> {
    match link.read_register(READ_POWER_MODE) {
        Ok(RUNNING) | Ok(0xFF) | Ok(0x00) | Err(_) => None,
        Ok(mode) => Some(mode),
    }
}

impl Interface for PanelLink {
    type Word = u8;
    type Error = EspError;

    const KIND: InterfaceKind = InterfaceKind::Serial4Line;

    fn send_command(&mut self, command: u8, arguments: &[u8]) -> Result<(), EspError> {
        self.framed(false, &[command])?;
        if arguments.is_empty() {
            return Ok(());
        }
        self.framed(true, arguments)
    }

    fn send_pixels<const N: usize>(&mut self, pixels: impl IntoIterator<Item = [u8; N]>) -> Result<(), EspError> {
        let mut filled = 0;
        for pixel in pixels {
            if filled + N > self.buffer.len() {
                self.flush(filled)?;
                filled = 0;
            }
            self.buffer[filled..filled + N].copy_from_slice(&pixel);
            filled += N;
        }
        self.flush(filled)
    }

    fn send_repeated_pixel<const N: usize>(&mut self, pixel: [u8; N], count: u32) -> Result<(), EspError> {
        // The buffer filled with the one pixel once, then sent as often as needed.
        let per_buffer = (self.buffer.len() / N).max(1);
        for chunk in self.buffer.chunks_exact_mut(N).take(per_buffer) {
            chunk.copy_from_slice(&pixel);
        }
        let mut remaining = count as usize;
        while remaining > 0 {
            let now = remaining.min(per_buffer);
            self.flush(now * N)?;
            remaining -= now;
        }
        Ok(())
    }
}
