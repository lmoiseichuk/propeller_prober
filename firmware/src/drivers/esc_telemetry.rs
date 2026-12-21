//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The ESC's telemetry pad, TLM, on UART1's RX at GPIO34, 115200 baud
//! (doc/pinmap.md, "The ESC and the motor").
//!
//! AM32 sends one 10-byte packet whenever a DShot frame sets its telemetry
//! bit; its layout, its checksum and what the board takes from it are in
//! esc_telemetry_packet.rs, which needs no UART and is tested on the desktop.

use esp_idf_svc::hal::uart::UartRxDriver;

use super::esc_telemetry_packet::{Assembler, PACKET_LENGTH};
// `pub use` makes it this module's too, so that the pad's thread names what
// a look found here, beside the reader that answers it.
pub use super::esc_telemetry_packet::Received;

/// The pad's reader.
pub struct EscTelemetry {
    uart: UartRxDriver<'static>,
    assembler: Assembler,
}

impl EscTelemetry {
    pub fn new(uart: UartRxDriver<'static>) -> EscTelemetry {
        EscTelemetry { uart, assembler: Assembler::new() }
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
    if bad_last_second > 0 {
        return Some(format!("{bad_last_second} packets failed their checksum in the last second"));
    }
    if !asking {
        return None;
    }
    match since_packet_ms {
        Some(age) if age <= 1000 => None,
        Some(age) => Some(format!("no packet for {age} ms while frames ask for them: the lead on row 34 or its return")),
        None => Some("no packet since boot while frames ask for them: the lead on row 34 or its return".to_string()),
    }
}
