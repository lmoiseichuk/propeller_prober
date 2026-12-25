//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The ESC's telemetry pad, TLM, on UART1's RX at GPIO34, pinmap.rs's
//! `ESC_TELEMETRY`, 115200 baud (doc/pinmap.md, "The ESC and the motor").
//!
//! AM32 sends one 10-byte packet whenever a DShot frame sets its telemetry
//! bit; its layout, its checksum and what the board takes from it are in
//! esc_telemetry_packet.rs, which needs no UART and is tested on the desktop.

use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::uart::{config::Config as UartConfig, UartRxDriver, UART1};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys;

use super::esc_telemetry_packet::{Assembler, PACKET_LENGTH};
use crate::pinmap;
// `pub use` makes it this module's too, so that the pad's thread names what
// a look found here, beside the reader that answers it.
pub use super::esc_telemetry_packet::Received;

/// The pad's reader.
pub struct EscTelemetry {
    uart: UartRxDriver<'static>,
    assembler: Assembler,
}

/// The pad's rate: AM32's telemetry, 115200 baud.
const BAUD_RATE: u32 = 115_200;

impl EscTelemetry {
    /// **UART1's receiver on the pad**, pinmap.rs's `ESC_TELEMETRY`, with no
    /// pull-up there (pinmap.md: none into the pad of an unpowered ESC).
    /// Installed on the calling task's core, the main task's, core 1, so that
    /// its interrupt is core 1's, where its reader runs. Why not, in words:
    /// the pin None in pinmap.rs, or the UART's refusal.
    pub fn start(uart: UART1<'static>) -> Result<EscTelemetry, String> {
        // SAFETY: ESC_TELEMETRY is this reader's alone, made once, here at
        // its start (pinmap.rs, "Pins made from their numbers").
        let receive = match unsafe { pinmap::take(pinmap::ESC_TELEMETRY, "ESC_TELEMETRY") } {
            Ok(pin) => pin,
            Err(unwired) => return Err(unwired.to_string()),
        };
        // The pin's number, kept for its pull-up below, as the driver takes the pin.
        let number = pinmap::gpio_number(pinmap::ESC_TELEMETRY);
        let config = UartConfig::new().baudrate(Hertz(BAUD_RATE));
        // No transmitter's lines: `None::<AnyIOPin>` names the type the
        // driver would take for a pin it is not given.
        let uart = match UartRxDriver::new(uart, receive, None::<AnyIOPin<'static>>, None::<AnyIOPin<'static>>, &config) {
            Ok(uart) => uart,
            Err(error) => return Err(error.to_string()),
        };
        // SAFETY: a pad register's bit on the pin the UART now owns.
        unsafe {
            sys::gpio_pullup_dis(number);
        }
        Ok(EscTelemetry { uart, assembler: Assembler::new() })
    }

    /// Wait up to `ticks` (1 ms each) for the bytes that would complete a
    /// packet: it asks for exactly what is missing ([`Assembler::missing`]),
    /// so that the read returns as soon as a packet's last byte is in.
    pub fn poll(&mut self, ticks: u32) -> Received {
        let missing = self.assembler.missing();
        let mut chunk = [0u8; PACKET_LENGTH];
        match self.uart.read(&mut chunk[..missing], ticks) {
            Ok(count) if count > 0 => self.assembler.take(&chunk[..count]),
            // A silence, or the driver had nothing: a partial packet ends here.
            Ok(_) | Err(_) => {
                self.assembler.clear();
                Received::Nothing
            }
        }
    }
}

/// The self-test, from what the pad's thread has seen: `None` when packets
/// arrive as they are asked for. `asking` says whether frames asking for them
/// have gone out for the last second; `since_packet_ms` is the age of the
/// latest good packet, `None` with none since boot; `bad_last_second` the
/// packets that failed their checksum in that second.
pub fn probe(asking: bool, since_packet_ms: Option<u32>, bad_last_second: u32) -> Option<String> {
    // A guard clause: a pad with no pin is never read, as the boot's warning said.
    if pinmap::ESC_TELEMETRY.is_none() {
        return Some("not read: ESC_TELEMETRY is None in pinmap.rs".to_string());
    }
    if bad_last_second > 0 {
        return Some(format!("{bad_last_second} packets failed their checksum in the last second"));
    }
    if !asking {
        return None;
    }
    // The pad's row from pinmap.rs, `row 34`.
    let row = pinmap::row_words(pinmap::ESC_TELEMETRY);
    match since_packet_ms {
        Some(age) if age <= 1000 => None,
        Some(age) => Some(format!("no packet for {age} ms while frames ask for them: the lead on {row} or its return")),
        None => Some(format!("no packet since boot while frames ask for them: the lead on {row} or its return")),
    }
}
