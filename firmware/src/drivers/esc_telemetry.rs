//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The ESC's telemetry pad, TLM, on UART1's RX at GPIO34, 115200 baud
//! (doc/pinmap.md, "The ESC and the motor").
//!
//! AM32 sends one packet whenever a DShot frame sets its telemetry bit: ten
//! bytes in the KISS format, big-endian words.
//!
//! | bytes | holds |
//! |---|---|
//! | 0 | the temperature, °C |
//! | 1-2 | the voltage, 10 mV steps |
//! | 3-4 | the current, 10 mA steps |
//! | 5-6 | the consumption, mAh |
//! | 7-8 | the electrical speed, 100 eRPM steps |
//! | 9 | CRC-8 of bytes 0-8, polynomial 0x07 |
//!
//! Packets come only when asked for, so the line is silent between them, and a
//! silence ends any partial packet; a packet whose checksum fails is slid along
//! by a byte until one passes, which finds the next packet's start.

use esp_idf_svc::hal::uart::UartRxDriver;

/// The packet's length in bytes.
pub const PACKET_LENGTH: usize = 10;

/// One packet's fields, in the units the ESC sends.
#[derive(Clone, Copy)]
pub struct Packet {
    pub temperature_c: u8,
    /// 10 mV steps.
    pub voltage_centivolts: u16,
    /// 10 mA steps.
    pub current_centiamps: u16,
    /// The consumption and the speed are in every packet, and unused: the
    /// INA226 and the DShot replies measure them finer (pinmap.md).
    #[allow(dead_code)]
    pub consumption_mah: u16,
    /// 100 eRPM steps.
    #[allow(dead_code)]
    pub electrical_rpm_hundreds: u16,
}

/// What one look at the line found.
pub enum Received {
    Packet(Packet),
    /// Ten bytes whose checksum failed: noise, or a packet's start missed.
    BadChecksum,
    /// Nothing complete yet.
    Nothing,
}

/// The pad's reader.
pub struct EscTelemetry {
    uart: UartRxDriver<'static>,
    pending: Vec<u8>,
}

impl EscTelemetry {
    pub fn new(uart: UartRxDriver<'static>) -> EscTelemetry {
        EscTelemetry { uart, pending: Vec::with_capacity(2 * PACKET_LENGTH) }
    }

    /// Wait up to `ticks` (1 ms each) for the bytes that would complete a packet.
    ///
    /// **It asks for exactly what is missing**, so that the read returns as soon
    /// as a packet's last byte is in, and the time it is taken at is the time
    /// the packet arrived, not the end of a timeout.
    pub fn poll(&mut self, ticks: u32) -> Received {
        let missing = PACKET_LENGTH - self.pending.len().min(PACKET_LENGTH - 1);
        let mut chunk = [0u8; PACKET_LENGTH];
        match self.uart.read(&mut chunk[..missing], ticks) {
            Ok(count) if count > 0 => self.pending.extend_from_slice(&chunk[..count]),
            // A silence, or the driver had nothing: a partial packet ends here.
            Ok(_) | Err(_) => {
                self.pending.clear();
                return Received::Nothing;
            }
        }
        if self.pending.len() < PACKET_LENGTH {
            return Received::Nothing;
        }
        let candidate = &self.pending[..PACKET_LENGTH];
        if crc8(&candidate[..PACKET_LENGTH - 1]) != candidate[PACKET_LENGTH - 1] {
            // Slide by one byte: the next look tries the packet starting there.
            self.pending.remove(0);
            return Received::BadChecksum;
        }
        let word = |index: usize| u16::from_be_bytes([candidate[index], candidate[index + 1]]);
        let packet = Packet {
            temperature_c: candidate[0],
            voltage_centivolts: word(1),
            current_centiamps: word(3),
            consumption_mah: word(5),
            electrical_rpm_hundreds: word(7),
        };
        self.pending.drain(..PACKET_LENGTH);
        Received::Packet(packet)
    }
}

/// The KISS telemetry's CRC-8: polynomial 0x07, starting from zero, as AM32
/// computes it.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = match crc & 0x80 != 0 {
                true => (crc << 1) ^ 0x07,
                false => crc << 1,
            };
        }
    }
    crc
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
