//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The CRC-8 that the SHT45 and the AHT20 send after their data**:
//! polynomial 0x31 (x⁸ + x⁵ + x⁴ + 1), starting from 0xFF, most significant
//! bit first, with no final XOR -- Sensirion's, in the SHT4x datasheet, and
//! Aosong's, in the AHT20's (5.4). It is the catalogued CRC-8/NRSC-5, whose
//! check value, the CRC of the nine ASCII bytes "123456789", is 0xF7.
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this
//! file on the desktop and tests it there.

/// The CRC of `bytes`: each byte folded in at the top, then eight shifts,
/// the polynomial added (XOR) whenever a set bit falls off the top.
pub fn crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = match crc & 0x80 != 0 {
                true => (crc << 1) ^ 0x31,
                false => crc << 1,
            };
        }
    }
    crc
}
