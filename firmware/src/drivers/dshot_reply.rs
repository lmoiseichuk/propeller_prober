//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The ESC's answer to a bidirectional DShot frame, decoded**: the part of
//! the DShot driver (dshot.rs) that needs no RMT -- the words the receiver
//! wrote, unpacked into the levels it timed, back to the 21 bits AM32 sent,
//! the GCR code, the checksum, and the period they carry turned into an
//! electrical speed, or into none.
//!
//! ## What AM32 sends
//!
//! AM32 (its dshot.c, `make_dshot_package`) answers each frame with the time
//! one electrical revolution takes, in µs, as 12 bits `eee mmmmmmmmm`: the
//! period is the 9-bit mantissa shifted left by the 3-bit exponent. It picks
//! the exponent so that the mantissa's top bit is set, so a period loses at
//! most its low `eee` bits. Four checksum bits follow, the three data nibbles
//! XORed and inverted, so that all four nibbles XOR to 0xF. A motor that is
//! not running is sent as a period of 65,535 µs, which encodes as 0xFFF, all
//! ones: read here as still.
//!
//! The 16 bits go out GCR-coded, each nibble as 5 bits, and NRZI on the
//! line: after a low start bit, each one-bit changes the level and each
//! zero-bit keeps it, 21 levels in all, at 5/4 of the frame's bit rate.
//!
//! ## A period no motor can have
//!
//! AM32's period (`e_com_time`) is its last six commutation intervals
//! (`commutation_intervals[]`, in 0.5 µs steps) summed, plus 4 for rounding,
//! halved. **From AM32's restart until the motor's first commutation those
//! intervals are all zero, so the period it sends once the motor is running
//! is (0 + 4) / 2 = 2 µs**: 30,000,000 electrical RPM. AM32 restarts
//! whenever its frames stop for half a second (2 s unarmed), as they do at
//! the board's restart and at a disarm, and its first start after that goes
//! through its polling start-up, which sets the motor running before any
//! commutation; so a run's first replies carry that 2 µs until the motor's
//! first commutation: one reply at bring-up's 1,000 frames a second, in five
//! starts of six, each making a `telemetry` line's mean speed about 600,000
//! -- one 30,000,000 among 50.
//!
//! Such a reply is still a good one -- it arrived whole, its checksum right
//! -- so it counts for the line's health, but it carries no speed: it is
//! [`Reply::Unmeasured`], kept out of the mean, out of the latest speed and
//! out of the turning replies the `no_rotation` rule counts. The rule takes
//! every period shorter than [`SHORTEST_PERIOD_US`], so a corrupt reply that
//! slips through the 4-bit checksum as an absurd speed is kept out too.
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this
//! file on the desktop and tests it there.

/// **The shortest period a reply may carry as a speed**, in µs: 60 µs is
/// 1,000,000 electrical RPM, over twice the most the stand can see -- its
/// 2,900 KV motor, 14 poles, unloaded at the stand's highest supply of 21 V,
/// turns about 61,000 RPM, 426,000 electrical RPM, a period of 141 µs. AM32's
/// placeholder is 2 µs, and nothing between is a measurement.
pub const SHORTEST_PERIOD_US: u32 = 60;

/// One level the receiver timed: high or low, held for `ticks` of its clock.
/// A `ticks` of 0 is the end of the reception, as the RMT marks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// 1 for high, 0 for low.
    pub level: u32,
    pub ticks: u32,
}

/// **The two levels in one of the receiver's words**, first first, as
/// ESP-IDF's `rmt_symbol_word_t` lays them out: the first's duration in bits
/// 0-14 and its level in bit 15, the second's duration in bits 16-30 and its
/// level in bit 31 -- the layout dshot.rs's `symbol` builds the frames in.
pub fn halves(word: u32) -> [Held; 2] {
    [
        Held { level: (word >> 15) & 1, ticks: word & 0x7FFF },
        Held { level: word >> 31, ticks: (word >> 16) & 0x7FFF },
    ]
}

/// What a reply said.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reply {
    /// The electrical speed, in electrical revolutions a minute; 0 for a
    /// motor that does not turn.
    Speed(u32),
    /// A good reply, whole and with its checksum right, whose period is
    /// shorter than [`SHORTEST_PERIOD_US`]: no speed at all, as AM32 sends
    /// before the motor's first commutation (the module's comment).
    Unmeasured,
    /// No reply: a level that does not fit, a 5-bit group that is no GCR
    /// code, or a checksum that fails.
    Invalid,
}

/// GCR's 5-bit codes back to their nibbles; 0xFF is no code. AM32's
/// `gcr_encode_table` read backwards.
const GCR_NIBBLE: [u8; 32] = {
    let mut table = [0xFFu8; 32];
    let codes = [0x19, 0x1B, 0x12, 0x13, 0x1D, 0x15, 0x16, 0x17, 0x1A, 0x09, 0x0A, 0x0B, 0x1E, 0x0D, 0x0E, 0x0F];
    let mut nibble = 0;
    // A `while` loop, because `for` is not allowed in a constant's initialiser.
    while nibble < 16 {
        table[codes[nibble]] = nibble as u8;
        nibble += 1;
    }
    table
};

/// **Decode a reply from the words the receiver wrote**, in the order they
/// came, two levels to a word ([`halves`]), `bit_ticks` the receiver's ticks
/// in one of the reply's bits.
///
/// Each level is held for a whole number of the reply's bits: the levels'
/// durations, rounded to bits, rebuild the 21 levels, the first low. The line
/// rests high after the last, so a last run of highs reaches into the rest
/// and is cut at 21. A level change marks a one: XOR with the levels shifted
/// by one gives the 20 GCR bits, four codes of five, each a nibble; the four
/// nibbles are 12 bits of data and a checksum.
pub fn decode(words: &[u32], bit_ticks: f32) -> Reply {
    let mut levels: u32 = 0;
    let mut count: u32 = 0;
    // A label on the outer loop lets the inner ones end all three at once.
    'words: for &word in words {
        for level in halves(word) {
            // A zero duration is the end of the reception.
            if level.ticks == 0 {
                break 'words;
            }
            // `+ 0.5` then `as u32`, which truncates: the nearest whole bit.
            let bits = ((level.ticks as f32 / bit_ticks) + 0.5) as u32;
            for _ in 0..bits.max(1) {
                if count == 21 {
                    // Only a last run of highs may reach past 21: the rest.
                    match level.level {
                        1 => break 'words,
                        _ => return Reply::Invalid,
                    }
                }
                levels = (levels << 1) | level.level;
                count += 1;
            }
        }
    }
    // The last highs ran into the rest: fill them in.
    while count < 21 {
        levels = (levels << 1) | 1;
        count += 1;
    }
    // The first level is low, the start.
    if levels >> 20 != 0 {
        return Reply::Invalid;
    }
    let gcr = (levels ^ (levels >> 1)) & 0xF_FFFF;
    let mut value: u32 = 0;
    for shift in [15, 10, 5, 0] {
        let nibble = GCR_NIBBLE[((gcr >> shift) & 0x1F) as usize];
        if nibble == 0xFF {
            return Reply::Invalid;
        }
        value = (value << 4) | nibble as u32;
    }
    // The checksum: the four nibbles XORed together give 0xF.
    let mut sum = value ^ (value >> 8);
    sum ^= sum >> 4;
    if sum & 0x0F != 0x0F {
        return Reply::Invalid;
    }
    speed(value >> 4)
}

/// **The 12 bits of data as a speed**: all ones a motor that is still;
/// otherwise the period, mantissa shifted by exponent, as electrical RPM
/// when it is one a motor can have, [`Reply::Unmeasured`] when it is shorter
/// than [`SHORTEST_PERIOD_US`], and [`Reply::Invalid`] when it is zero.
pub fn speed(data: u32) -> Reply {
    // All ones: the motor is still.
    if data == 0x0FFF {
        return Reply::Speed(0);
    }
    let period_us = (data & 0x1FF) << (data >> 9);
    // A period of zero is no period at all, which AM32 never sends (its
    // shortest is 2 µs): a reply damaged into a checksum that still fits.
    if period_us == 0 {
        return Reply::Invalid;
    }
    if period_us < SHORTEST_PERIOD_US {
        return Reply::Unmeasured;
    }
    Reply::Speed(60_000_000 / period_us)
}
