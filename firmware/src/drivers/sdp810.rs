//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The SDP810-500Pa on the wake probe, at 0x25 on the tower's bus
//! (doc/pinmap.md, "The SDP810"): the wake's differential pressure
//! (doc/protocol.md, "Analysis", the wake's pressure row).
//!
//! ## Its stream
//!
//! After the command 0x3615 the sensor measures every 0.5 ms and **averages
//! every result since the last read header**, temperature compensated for a
//! differential pressure ("average till read", the SDP8xx datasheet, 5.2). The
//! mean is exact while the reads come at most 25 ms apart; slower, it goes on
//! as an exponential smoothing (α = 0.05), so the tower's thread reads it at
//! least 50 times a second ([`crate::tower`]).
//!
//! **Each read takes the pressure word and its CRC alone**, 3 bytes, then a
//! NACK and a STOP, which the datasheet allows (6.3.1): 100 µs on the bus at
//! the tower bus's 384 kHz. The temperature and the scale factor that follow
//! it are read once, at the start ([`read_full`]).
//!
//! - Nothing else may be sent while it streams: the stop command first
//!   (0x3FF9), then 500 µs before the next command (6.3.2).
//! - The first result comes 8 ms after the start; until then a read header is
//!   NACKed. Results may deviate by a few % for 12 ms more.
//! - **No soft reset**: the SDP8xx's only reset is the I2C general call, which
//!   neither bus here ever takes (pinmap.md, "The AHT20, the BMP280 and the
//!   SHT45"). A restart of the board can leave it streaming, so every start
//!   here begins with the stop command.
//!
//! The command codes and the CRC are the datasheet's (6.3 and 6.4), as the
//! `sdp8xx` crate on crates.io (MIT), the existing Rust driver, has them too;
//! this driver follows it, adapted to the short read, to the product
//! number's checksums and to the tower's bus.

use esp_idf_svc::sys::EspError;

use super::tower_bus::TowerBus;

pub const ADDRESS: u8 = 0x25;

/// Start continuous differential pressure, temperature compensated, averaged
/// until read.
const START_AVERAGED: [u8; 2] = [0x36, 0x15];

/// Stop continuous measurement: idle, taking commands again after 500 µs.
const STOP: [u8; 2] = [0x3F, 0xF9];

/// The product identifier's two commands, each with a write header of its
/// own (6.3.6).
const PRODUCT_FIRST: [u8; 2] = [0x36, 0x7C];
const PRODUCT_SECOND: [u8; 2] = [0xE1, 0x02];

/// **Counts per pascal of the 500 Pa part**: wake_pa is raw ÷ 60 (protocol.md).
pub const COUNTS_PER_PA: f32 = 60.0;

/// The scale factor a 500 Pa part streams, the same number as an integer.
const SCALE_500_PA: i16 = 60;

/// Its rated range, ±500 Pa, in counts: a read beyond it is `wake_full_scale`.
/// The output rails at the 16-bit limit, 32,767 counts, about ±546 Pa.
pub const FULL_SCALE_COUNTS: i32 = 30_000;

/// After the stop command, before the next: 500 µs, with a margin.
pub const STOP_SETTLE_US: i64 = 1_000;

/// After the start command, before the first full read: 8 ms to a first
/// result, then 12 ms in which it may still deviate by a few %.
pub const START_SETTLE_US: i64 = 20_000;

/// The longest gap between two read headers for which a read is still an
/// exact mean (5.2).
pub const EXACT_MEAN_US: i64 = 25_000;

/// The SDP810-500Pa's product number; its last 8 bits are the revision,
/// which may change, so only the top 24 bits are compared.
const SDP810_500PA: u32 = 0x0302_0A01;

/// Counts per °C of the temperature word, for either range.
const COUNTS_PER_DEGREE: f32 = 200.0;

/// **Sensirion's CRC-8**: polynomial 0x31, starting from 0xFF, no reflection,
/// no final XOR (6.4). The same as the SHT45's ([`super::sht45`]).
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

/// One 16-bit word as the sensor sends it, most significant byte first, then
/// its CRC: `None` when the CRC does not match.
fn checked_word(bytes: &[u8]) -> Option<u16> {
    // A slice pattern: exactly three bytes, named as they come.
    let [high, low, crc] = bytes else {
        return None;
    };
    match crc8(&[*high, *low]) == *crc {
        true => Some(u16::from_be_bytes([*high, *low])),
        false => None,
    }
}

/// **A short read's pressure**, the raw count, two's complement: `None` when
/// its CRC fails. `as i16` reinterprets the 16 bits as signed, which is what
/// two's complement means.
pub fn pressure_from(bytes: [u8; 3]) -> Option<i16> {
    checked_word(&bytes).map(|word| word as i16)
}

/// What a full read gives: the pressure, the temperature and the scale factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Full {
    pub pressure: i16,
    pub temperature_c: f32,
    /// Counts per pascal: 60 for the 500 Pa part, 240 for the 125 Pa one.
    pub scale: i16,
}

/// **A full read's three words**, each with its CRC: `None` when any fails.
pub fn full_from(bytes: &[u8; 9]) -> Option<Full> {
    let pressure = checked_word(&bytes[0..3])? as i16;
    let temperature = checked_word(&bytes[3..6])? as i16;
    let scale = checked_word(&bytes[6..9])? as i16;
    Some(Full { pressure, temperature_c: temperature as f32 / COUNTS_PER_DEGREE, scale })
}

/// Who the sensor says it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Identity {
    /// The product and revision number: 0x03020A01 for an SDP810-500Pa.
    pub product: u32,
    /// Its own serial number.
    pub serial: u64,
}

/// **The product identifier's 18 bytes**: six words, each with its CRC, the
/// first two the product number, the last four the serial number. `None`
/// when any CRC fails.
pub fn identity_from(bytes: &[u8; 18]) -> Option<Identity> {
    let mut words = [0u16; 6];
    for (index, word) in words.iter_mut().enumerate() {
        let start = index * 3;
        *word = checked_word(&bytes[start..start + 3])?;
    }
    let product = (words[0] as u32) << 16 | words[1] as u32;
    let mut serial = 0u64;
    for word in &words[2..6] {
        serial = serial << 16 | *word as u64;
    }
    Some(Identity { product, serial })
}

/// The name of a product number from the datasheet's table, by its top 24
/// bits; `None` for one it does not list.
pub fn product_name(product: u32) -> Option<&'static str> {
    match product >> 8 {
        0x03_0201 => Some("SDP800-500Pa"),
        0x03_020A => Some("SDP810-500Pa"),
        0x03_0204 => Some("SDP801-500Pa"),
        0x03_020D => Some("SDP811-500Pa"),
        0x03_0202 => Some("SDP800-125Pa"),
        0x03_020B => Some("SDP810-125Pa"),
        _ => None,
    }
}

/// **Stop the stream**: idle, taking commands again after
/// [`STOP_SETTLE_US`]. An idle sensor may NACK it, which the caller ignores.
pub fn stop(bus: &mut TowerBus) -> Result<(), EspError> {
    bus.write(ADDRESS, &STOP)
}

/// **Start the stream**, averaged until read. Sent once if acknowledged:
/// nothing but the stop command may follow it.
pub fn start(bus: &mut TowerBus) -> Result<(), EspError> {
    bus.write(ADDRESS, &START_AVERAGED)
}

/// **Read the product identifier**, the sensor idle. `Ok(None)` when it
/// answered but a CRC failed.
pub fn identify(bus: &mut TowerBus) -> Result<Option<Identity>, EspError> {
    bus.write(ADDRESS, &PRODUCT_FIRST)?;
    bus.write(ADDRESS, &PRODUCT_SECOND)?;
    let mut bytes = [0u8; 18];
    bus.read(ADDRESS, &mut bytes)?;
    Ok(identity_from(&bytes))
}

/// What a short read gave.
pub enum Reading {
    /// The pressure, in counts: ÷ [`COUNTS_PER_PA`] for pascals.
    Pressure(i16),
    /// Its CRC failed: a disturbed transfer. The read header still started a
    /// new average, so the interval it closed is lost.
    BadChecksum,
}

/// **A short read**: the pressure word and its CRC, then NACK and STOP. An
/// `Err` is a NACKed read header: no result yet, or a sensor no longer
/// streaming.
pub fn read_pressure(bus: &mut TowerBus) -> Result<Reading, EspError> {
    let mut bytes = [0u8; 3];
    bus.read(ADDRESS, &mut bytes)?;
    match pressure_from(bytes) {
        Some(pressure) => Ok(Reading::Pressure(pressure)),
        None => Ok(Reading::BadChecksum),
    }
}

/// **A full read**: the pressure, the temperature and the scale factor, each
/// with its CRC. `Ok(None)` when a CRC failed.
pub fn read_full(bus: &mut TowerBus) -> Result<Option<Full>, EspError> {
    let mut bytes = [0u8; 9];
    bus.read(ADDRESS, &mut bytes)?;
    Ok(full_from(&bytes))
}

/// **The stream as the tower's thread last saw it**, for [`probe`]. Counts
/// are of the last ten seconds.
#[derive(Clone, Default)]
pub struct Health {
    /// Started and read: the stream runs.
    pub streaming: bool,
    /// Its product number, read at its last start.
    pub product: Option<u32>,
    /// The scale factor its stream gave at the start.
    pub scale: Option<i16>,
    /// Its own temperature at the start, in °C, and when it was read, µs
    /// since boot: the stream's short reads carry no temperature.
    pub temperature_c: Option<f32>,
    pub temperature_us: Option<i64>,
    /// When its last good read was taken, in µs since boot.
    pub last_good_us: Option<i64>,
    /// Reads whose CRC failed.
    pub bad_checksums: u32,
    /// Read headers it did not acknowledge.
    pub failed_reads: u32,
    /// Reads more than [`EXACT_MEAN_US`] after the read before: smoothed
    /// values, not exact means.
    pub late_reads: u32,
    /// Why the stream does not run, when it does not.
    pub problem: Option<String>,
}

impl Health {
    /// Nothing seen yet. A `const fn`, so that a status holding it can be
    /// built at compile time, as [`crate::readings`]'s is.
    pub const fn new() -> Health {
        Health {
            streaming: false,
            product: None,
            scale: None,
            temperature_c: None,
            temperature_us: None,
            last_good_us: None,
            bad_checksums: 0,
            failed_reads: 0,
            late_reads: 0,
            problem: None,
        }
    }
}

/// **The thread publishes once a second**: a last good read older than this
/// means the thread itself has stopped, as the thread restarts a silent
/// stream after a second without a good read.
const STALE_US: i64 = 2_000_000;

/// **The self-test**, from what the tower's thread has seen: the stream
/// would have to stop for the sensor to answer anything but reads, so the
/// probe never touches the bus. `None` when it streams as it should.
pub fn probe(health: &Health, now_us: i64) -> Option<String> {
    if !health.streaming {
        return match &health.problem {
            Some(problem) => Some(problem.clone()),
            None => Some("not streaming yet: probe again in a second".to_string()),
        };
    }
    if let Some(product) = health.product {
        if product >> 8 != SDP810_500PA >> 8 {
            let name = match product_name(product) {
                Some(name) => format!(", an {name}"),
                None => String::new(),
            };
            return Some(format!("product number 0x{product:08X}{name}: not an SDP810-500Pa"));
        }
    }
    match health.scale {
        Some(SCALE_500_PA) | None => {}
        Some(other) => return Some(format!("scale factor {other} counts per Pa, not the 500 Pa part's 60: wake_pa is off")),
    }
    match health.last_good_us {
        Some(last) if now_us - last <= STALE_US => {}
        Some(last) => return Some(format!("no good read for {} ms: the tower's thread has stopped?", (now_us - last) / 1000)),
        None => return Some("no good read since its start".to_string()),
    }
    if health.bad_checksums > 0 {
        return Some(format!(
            "{} reads failed their checksum in the last 10 s: the lead's SDA and SCL, or the phase leads near them",
            health.bad_checksums
        ));
    }
    if health.failed_reads > 0 {
        return Some(format!("{} reads were not acknowledged in the last 10 s", health.failed_reads));
    }
    if health.late_reads > 0 {
        return Some(format!(
            "{} reads came over 25 ms after the one before in the last 10 s: those were smoothed, not exact means",
            health.late_reads
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word as the sensor sends it: two bytes and their CRC.
    fn sent(word: u16) -> [u8; 3] {
        let [high, low] = word.to_be_bytes();
        [high, low, crc8(&[high, low])]
    }

    /// **The datasheet's example** (6.4): CRC(0xBEEF) = 0x92.
    #[test]
    fn the_datasheets_crc_example() {
        assert_eq!(crc8(&[0xBE, 0xEF]), 0x92);
    }

    /// **A short read**: 21.55 Pa is 1,293 counts; a flipped CRC bit refuses
    /// it; a negative pressure comes back negative.
    #[test]
    fn short_reads() {
        assert_eq!(pressure_from(sent(1293)), Some(1293));
        let mut disturbed = sent(1293);
        disturbed[2] ^= 0x01;
        assert_eq!(pressure_from(disturbed), None);
        assert_eq!(pressure_from(sent((-1293i16) as u16)), Some(-1293));
        assert!((1293.0 / COUNTS_PER_PA - 21.55).abs() < 1e-4);
    }

    /// **The range**: ±500 Pa is ±30,000 counts; the 16-bit rail is 546.1 Pa.
    #[test]
    fn the_full_scale() {
        assert_eq!(FULL_SCALE_COUNTS as f32 / COUNTS_PER_PA, 500.0);
        assert!((i16::MAX as f32 / COUNTS_PER_PA - 546.1).abs() < 0.05);
    }

    /// **A full read**: the pressure, 25.0 °C as 5,000 counts and the scale
    /// factor 60; one bad CRC anywhere refuses the whole.
    #[test]
    fn full_reads() {
        let mut bytes = [0u8; 9];
        bytes[0..3].copy_from_slice(&sent((-600i16) as u16));
        bytes[3..6].copy_from_slice(&sent(5000));
        bytes[6..9].copy_from_slice(&sent(60));
        assert_eq!(full_from(&bytes), Some(Full { pressure: -600, temperature_c: 25.0, scale: 60 }));
        for at in [2, 5, 8] {
            let mut disturbed = bytes;
            disturbed[at] ^= 0x80;
            assert_eq!(full_from(&disturbed), None);
        }
    }

    /// **The product identifier**: an SDP810-500Pa's 0x03020A01 and a
    /// serial number, the six words in order; a bad CRC in the serial refuses
    /// the whole.
    #[test]
    fn the_product_identifier() {
        let words: [u16; 6] = [0x0302, 0x0A01, 0x1122, 0x3344, 0x5566, 0x7788];
        let mut bytes = [0u8; 18];
        for (index, word) in words.iter().enumerate() {
            bytes[index * 3..index * 3 + 3].copy_from_slice(&sent(*word));
        }
        let identity = identity_from(&bytes).expect("good checksums");
        assert_eq!(identity.product, 0x0302_0A01);
        assert_eq!(identity.serial, 0x1122_3344_5566_7788);
        assert_eq!(product_name(identity.product), Some("SDP810-500Pa"));
        // A later revision of the same part keeps its name.
        assert_eq!(product_name(0x0302_0A02), Some("SDP810-500Pa"));
        assert_eq!(product_name(0x0302_0B01), Some("SDP810-125Pa"));
        let mut disturbed = bytes;
        disturbed[14] ^= 0x10;
        assert_eq!(identity_from(&disturbed), None);
    }

    /// **The probe**: well while it streams with good reads; each problem
    /// named otherwise.
    #[test]
    fn the_probe() {
        let well = Health {
            streaming: true,
            product: Some(SDP810_500PA),
            scale: Some(60),
            temperature_c: Some(24.5),
            last_good_us: Some(1_000_000),
            ..Health::new()
        };
        assert_eq!(probe(&well, 1_010_000), None);
        // Published once a second: half a second old is fresh.
        assert_eq!(probe(&well, 1_500_000), None);
        assert!(probe(&well, 3_500_000).is_some_and(|text| text.contains("no good read for 2500 ms")));
        let wrong_part = Health { product: Some(0x0302_0B01), ..well.clone() };
        assert!(probe(&wrong_part, 1_010_000).is_some_and(|text| text.contains("SDP810-125Pa")));
        let wrong_scale = Health { scale: Some(240), ..well.clone() };
        assert!(probe(&wrong_scale, 1_010_000).is_some_and(|text| text.contains("240")));
        let noisy = Health { bad_checksums: 3, ..well.clone() };
        assert!(probe(&noisy, 1_010_000).is_some_and(|text| text.contains("3 reads failed")));
        let silent = Health { problem: Some("not answering at 0x25".to_string()), ..Health::new() };
        assert_eq!(probe(&silent, 0), Some("not answering at 0x25".to_string()));
    }
}
