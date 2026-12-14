//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The QMI8658C under the motor's seat, at 0x6B or 0x6A on the tower's bus
//! (doc/pinmap.md, "The QMI8658C"; doc/stand.md, "The holder, the cell and the
//! support"): the motor's vibration, from its accelerometer's three axes.
//!
//! ## As protocol.md sets it ("Analysis", the vibration row)
//!
//! - **6-axis mode, the gyroscope on and never read**: in that mode the chip's
//!   sample clock and filters run from the gyroscope's drive, 1,880 samples a
//!   second by its datasheet's revision 0.9 and 1,793.6 by revision A (the
//!   measured rate settles it). The accelerometer alone has no rate that high:
//!   CTRL2's code 0010 is "N/A" for it. **Both sensors run at the same code**,
//!   as the sample counter counts the samples of the faster one: a faster
//!   gyroscope would step it with no new acceleration.
//! - **±16 g**, 2,048 counts per g; the low-pass filters off (CTRL5), which
//!   leaves the accelerometer's band at 27.5 % of its rate, about 500 Hz; the
//!   FIFO off, and the locking mode (SyncSample) off.
//! - **CTRL1 first**: register auto-increment on, so that one burst reads the
//!   three axes, and **little-endian**, the chip's default being big-endian;
//!   then the rest one register at a time, as it takes no burst writes to its
//!   configuration (revision A, 16.1). Each is read back.
//! - **Its address, 0x6B or else 0x6A**: the module pulls SA0 down, which
//!   gives 0x6B on revisions 0.9 and A and 0x6A on 0.6, so both are tried.
//! - **WHO_AM_I reads 0x05**; REVISION_ID is kept raw, as it cannot tell a
//!   QMI8658C from a QMI8658A.
//! - **A soft reset first** (0xB0 into RESET), so that a restart of the board
//!   alone starts it clean, then its turn-on: 150 ms covers revision 0.9's
//!   system turn-on and revision A's gyroscope turn-on.
//!
//! ## No interrupt line
//!
//! INT1 and INT2 stay unwired: the tower's thread polls the sample counter's
//! low byte ([`poll`]) and reads each new sample once, in one burst of 6
//! bytes from AX_L ([`burst`]). The rules that keep each sample whole are
//! [`crate::tower`]'s.

use esp_idf_svc::sys::EspError;

use super::tower_bus::TowerBus;

/// Where it may answer, in the order tried.
pub const ADDRESSES: [u8; 2] = [0x6B, 0x6A];

const WHO_AM_I: u8 = 0x00;
const CTRL1: u8 = 0x02;
const CTRL2: u8 = 0x03;
const CTRL3: u8 = 0x04;
const CTRL5: u8 = 0x06;
const CTRL7: u8 = 0x08;
const FIFO_CTRL: u8 = 0x14;
/// The sample counter, 24 bits from here (TIMESTAMP_L, _M, _H).
const TIMESTAMP_L: u8 = 0x30;
/// The accelerometer's six bytes from here: AX_L, AX_H, AY_L, AY_H, AZ_L, AZ_H.
const AX_L: u8 = 0x35;
const RESET: u8 = 0x60;

/// What WHO_AM_I reads on every revision.
pub const WHO_AM_I_VALUE: u8 = 0x05;

/// CTRL1: ADDR_AI (bit 6) on, BE (bit 5) off for little-endian, SIM, the
/// FIFO's interrupt pin and SensorDisable at 0, the oscillator running.
const CTRL1_VALUE: u8 = 0b0100_0000;

/// CTRL2: no self-test, aFS 011 for ±16 g, aODR 0010.
const CTRL2_VALUE: u8 = (0b011 << 4) | 0b0010;

/// CTRL3: no self-test, gFS 101 for ±512 dps (any would do: it is never
/// read, and 111 is "NA" in revision A), gODR 0010, the accelerometer's.
const CTRL3_VALUE: u8 = (0b101 << 4) | 0b0010;

/// CTRL5: both low-pass filters off.
const CTRL5_VALUE: u8 = 0;

/// FIFO_CTRL: bypass, the FIFO off.
const FIFO_BYPASS: u8 = 0;

/// CTRL7: aEN and gEN; SyncSample off, the gyroscope in full mode (gSN 0).
const CTRL7_VALUE: u8 = 0b0000_0011;

/// The soft reset's value for RESET.
const RESET_VALUE: u8 = 0xB0;

/// **Counts per g at ±16 g.**
pub const COUNTS_PER_G: f32 = 2048.0;

/// **Its turn-on, after a reset and after CTRL7 starts the gyroscope**: 150 ms
/// covers revision 0.9's system turn-on and revision A's gyroscope turn-on
/// (150 ms + 3/ODR).
pub const TURN_ON_US: i64 = 150_000;

/// Samples still dropped after [`TURN_ON_US`]: the datasheets' 3/ODR of
/// filter settling.
pub const SETTLING_SAMPLES: u64 = 3;

/// The rates protocol.md's bring-up accepts (bringup.md, "The vibration
/// sensor"), in Hz.
const RATE_LOWEST_HZ: f32 = 1_700.0;
const RATE_HIGHEST_HZ: f32 = 1_975.0;

/// What was found at one of [`ADDRESSES`].
pub enum Found {
    /// A QMI8658 answers there.
    At(u8),
    /// Something answers with another WHO_AM_I: the address and the value.
    WrongPart(u8, u8),
    /// Nothing answers at either.
    Nothing,
}

/// **Look for it** at 0x6B, then 0x6A, by WHO_AM_I.
pub fn find(bus: &mut TowerBus) -> Found {
    let mut wrong = None;
    for address in ADDRESSES {
        match bus.register8(address, WHO_AM_I) {
            Ok(WHO_AM_I_VALUE) => return Found::At(address),
            Ok(other) => wrong = Some((address, other)),
            Err(_) => {}
        }
    }
    match wrong {
        Some((address, value)) => Found::WrongPart(address, value),
        None => Found::Nothing,
    }
}

/// **Soft reset**: every register to its default, its turn-on to wait. The
/// chip may reset before it acknowledges the value, so a failure here is
/// ignored: the configuration's read-back is the check.
pub fn reset(bus: &mut TowerBus, address: u8) {
    let _ = bus.set_register8(address, RESET, RESET_VALUE);
}

/// **Configure it as protocol.md sets it**, CTRL1 first, each register read
/// back; CTRL7 last starts both sensors. Answers REVISION_ID, raw, or why it
/// failed.
pub fn configure(bus: &mut TowerBus, address: u8) -> Result<u8, String> {
    if let Err(error) = bus.set_register8(address, CTRL1, CTRL1_VALUE) {
        return Err(format!("CTRL1 not written: {error}"));
    }
    // With auto-increment on, two bytes from WHO_AM_I are WHO_AM_I and
    // REVISION_ID; with it off, WHO_AM_I twice (REVISION_ID is never 0x05).
    let mut identity = [0u8; 2];
    if let Err(error) = bus.write_read(address, &[WHO_AM_I], &mut identity) {
        return Err(format!("WHO_AM_I unread after CTRL1: {error}"));
    }
    let revision = match identity {
        [WHO_AM_I_VALUE, WHO_AM_I_VALUE] => return Err("register auto-increment did not take: CTRL1 refused".to_string()),
        [WHO_AM_I_VALUE, revision] => revision,
        [other, _] => return Err(format!("WHO_AM_I reads 0x{other:02X} after CTRL1, not 0x05")),
    };
    let settings = [
        (CTRL2, CTRL2_VALUE),
        (CTRL3, CTRL3_VALUE),
        (CTRL5, CTRL5_VALUE),
        (FIFO_CTRL, FIFO_BYPASS),
        (CTRL7, CTRL7_VALUE),
    ];
    for (register, value) in settings {
        if let Err(error) = bus.set_register8(address, register, value) {
            return Err(format!("register 0x{register:02X} not written: {error}"));
        }
    }
    // Each read back, CTRL1 first.
    read_back(bus, address, CTRL1, CTRL1_VALUE)?;
    for (register, value) in settings {
        read_back(bus, address, register, value)?;
    }
    Ok(revision)
}

/// One register read back: `Err` saying what it holds when that is not
/// what was written.
fn read_back(bus: &mut TowerBus, address: u8, register: u8, value: u8) -> Result<(), String> {
    match bus.register8(address, register) {
        Ok(read) if read == value => Ok(()),
        Ok(read) => Err(format!("register 0x{register:02X} reads 0x{read:02X}, not 0x{value:02X}")),
        Err(error) => Err(format!("register 0x{register:02X} unread: {error}")),
    }
}

/// **The sample counter, all 24 bits**, little-endian: read once when the
/// stream starts, so that the board's full count matches the chip's.
pub fn counter(bus: &mut TowerBus, address: u8) -> Result<u32, EspError> {
    let mut bytes = [0u8; 3];
    bus.write_read(address, &[TIMESTAMP_L], &mut bytes)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]))
}

/// **A poll**: the counter's low byte, which steps with each new sample.
pub fn poll(bus: &mut TowerBus, address: u8) -> Result<u8, EspError> {
    bus.register8(address, TIMESTAMP_L)
}

/// **A burst**: the three axes, 6 bytes from AX_L, in the sensor's axes.
pub fn burst(bus: &mut TowerBus, address: u8) -> Result<[i16; 3], EspError> {
    let mut bytes = [0u8; 6];
    bus.write_read(address, &[AX_L], &mut bytes)?;
    Ok(axes_from(bytes))
}

/// **The burst's bytes as three axes**: each low byte first, two's
/// complement, as CTRL1 set it.
pub fn axes_from(bytes: [u8; 6]) -> [i16; 3] {
    [
        i16::from_le_bytes([bytes[0], bytes[1]]),
        i16::from_le_bytes([bytes[2], bytes[3]]),
        i16::from_le_bytes([bytes[4], bytes[5]]),
    ]
}

/// **A sample at ±16 g** on any axis: `vibration_full_scale`.
pub fn at_full_scale(axes: [i16; 3]) -> bool {
    axes.iter().any(|&axis| axis == i16::MIN || axis == i16::MAX)
}

/// **The stream as the tower's thread last saw it**, for [`probe`]. Counts
/// and the longest times are of the last ten seconds.
#[derive(Clone, Default)]
pub struct Health {
    /// Where it answers, and its REVISION_ID, raw.
    pub address: Option<u8>,
    pub revision: Option<u8>,
    /// Past its turn-on, its samples kept.
    pub streaming: bool,
    /// Its measured rate, in samples a second.
    pub rate_hz: Option<f32>,
    /// Samples lost: missed between two polls, or dropped.
    pub lost: u64,
    /// Of those, dropped as overtaken (protocol.md's rule).
    pub overtaken: u64,
    /// The longest poll and burst, call to return, and the longest time
    /// between two calls, in µs: what bring-up's logic analyser checks.
    pub longest_poll_us: i64,
    pub longest_burst_us: i64,
    pub longest_gap_us: i64,
    /// When its counter last stepped, in µs since boot.
    pub last_step_us: Option<i64>,
    /// Why the stream does not run, when it does not.
    pub problem: Option<String>,
}

impl Health {
    /// Nothing seen yet; a `const fn`, as [`super::sdp810::Health::new`].
    pub const fn new() -> Health {
        Health {
            address: None,
            revision: None,
            streaming: false,
            rate_hz: None,
            lost: 0,
            overtaken: 0,
            longest_poll_us: 0,
            longest_burst_us: 0,
            longest_gap_us: 0,
            last_step_us: None,
            problem: None,
        }
    }
}

/// **The thread publishes once a second** and stops a stream whose counter
/// stands still for 100 ms itself: a last step older than this means the
/// thread has stopped.
const STALE_US: i64 = 2_000_000;

/// **The self-test**, from what the tower's thread has seen, without touching
/// the bus: a register read would cost the stream its margin. `None` when it
/// streams as it should.
pub fn probe(health: &Health, now_us: i64) -> Option<String> {
    if !health.streaming {
        return match &health.problem {
            Some(problem) => Some(problem.clone()),
            None => Some("starting: probe again in a second".to_string()),
        };
    }
    if let Some(last) = health.last_step_us {
        if now_us - last > STALE_US {
            return Some(format!("no sample for {} ms: the tower's thread has stopped?", (now_us - last) / 1000));
        }
    }
    if let Some(rate) = health.rate_hz {
        if !(RATE_LOWEST_HZ..=RATE_HIGHEST_HZ).contains(&rate) {
            return Some(format!("{rate:.1} samples a second, outside 1,700-1,975"));
        }
    }
    if health.lost > 0 {
        return Some(format!(
            "{} samples lost in the last 10 s, {} of them dropped as overtaken: the longest poll took {} µs, the longest burst {} µs, the longest gap between transactions {} µs",
            health.lost, health.overtaken, health.longest_poll_us, health.longest_burst_us, health.longest_gap_us
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The configuration's values** as protocol.md sets them: CTRL1 0x40,
    /// CTRL2 0x32 (±16 g, code 0010), CTRL3 0x52 (code 0010, the same), CTRL7
    /// 0x03.
    #[test]
    fn the_register_values() {
        assert_eq!(CTRL1_VALUE, 0x40);
        assert_eq!(CTRL2_VALUE, 0x32);
        assert_eq!(CTRL3_VALUE, 0x52);
        // The two rates' codes are the same: the counter counts the faster one.
        assert_eq!(CTRL2_VALUE & 0x0F, CTRL3_VALUE & 0x0F);
        assert_eq!(CTRL7_VALUE, 0x03);
    }

    /// **A burst**, little-endian: 1 g on z is 2,048 counts; −1 g on x is
    /// −2,048; the full scale on y.
    #[test]
    fn bursts_are_little_endian() {
        let bytes = [0x00, 0xF8, 0xFF, 0x7F, 0x00, 0x08];
        assert_eq!(axes_from(bytes), [-2048, 32767, 2048]);
        assert!(at_full_scale(axes_from(bytes)));
        assert!(!at_full_scale([-2048, 100, 2048]));
        assert!(at_full_scale([0, 0, i16::MIN]));
        assert_eq!(2048.0 / COUNTS_PER_G, 1.0);
    }

    /// **The probe**: well while streaming at its rate with nothing lost.
    #[test]
    fn the_probe() {
        let well = Health {
            address: Some(0x6B),
            revision: Some(0x7C),
            streaming: true,
            rate_hz: Some(1_793.6),
            last_step_us: Some(5_000_000),
            ..Health::new()
        };
        assert_eq!(probe(&well, 5_000_400), None);
        assert_eq!(probe(&well, 5_900_000), None);
        assert!(probe(&well, 7_500_000).is_some_and(|text| text.contains("2500 ms")));
        let fast = Health { rate_hz: Some(2_000.0), ..well.clone() };
        assert!(probe(&fast, 5_000_400).is_some_and(|text| text.contains("2000.0")));
        let lossy = Health { lost: 4, overtaken: 1, longest_gap_us: 80, ..well.clone() };
        assert!(probe(&lossy, 5_000_400).is_some_and(|text| text.contains("4 samples lost")));
        let absent = Health { problem: Some("not answering at 0x6B or 0x6A".to_string()), ..Health::new() };
        assert_eq!(probe(&absent, 0), Some("not answering at 0x6B or 0x6A".to_string()));
    }
}
