//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/dshot_reply.rs on the desktop**: the ESC's answer to a bidirectional
//! DShot frame built as AM32 builds it -- its dshot.c, `make_dshot_package`: the period's exponent
//! and mantissa, the inverted checksum, the GCR code, the levels from a low start -- then timed as
//! the RMT receiver times them, packed two to a word as it writes them, and decoded. Every 12-bit
//! value goes round; the placeholder AM32 sends after a restart, a period of 2 µs, comes back as no
//! speed.

use firmware_host::dshot_reply::{decode, halves, speed, Held, Reply, SHORTEST_PERIOD_US};

/// AM32's GCR code for each nibble, `gcr_encode_table` in its dshot.c.
const GCR_ENCODE: [u32; 16] = [
    0b11001, 0b11011, 0b10010, 0b10011, 0b11101, 0b10101, 0b10110, 0b10111, 0b11010, 0b01001,
    0b01010, 0b01011, 0b11110, 0b01101, 0b01110, 0b01111,
];

/// The receiver's ticks in one of the reply's bits at DShot600, as dshot.rs's `reply_bit_ticks`
/// works them out: 40 MHz over 5/4 of 600 kbit/s.
const BIT_TICKS: f32 = 40_000_000.0 / (600.0 * 1000.0 * 1.25);

// --- AM32's side ---------------------------------------------------------------------------------

/// **AM32's 12 bits for a period**, as `make_dshot_package` builds them: 65,535 µs for a motor
/// that is not running, and for a period past 65,535 (its `processDshot`); the shift found from
/// bit 15 down to bit 9, the first set bit putting the mantissa's top bit at bit 8.
fn am32_data(com_time_us: u32, running: bool) -> u32 {
    let com_time = match running {
        true => com_time_us.min(65_535),
        false => 65_535,
    };
    let mut shift = 0;
    for bit in (9..=15).rev() {
        if com_time >> bit == 1 {
            shift = bit + 1 - 9;
            break;
        }
    }
    (shift << 9) | (com_time >> shift)
}

/// **The 16 bits sent**: the data, then its checksum, its three nibbles XORed and inverted.
fn am32_word(data: u32) -> u32 {
    let mut checksum = 0;
    let mut rest = data;
    for _ in 0..3 {
        checksum ^= rest;
        rest >>= 4;
    }
    (data << 4) | (!checksum & 0x0F)
}

/// **The 20 GCR bits**: each nibble's five, the first nibble at the top.
fn am32_gcr(word: u32) -> u32 {
    let mut gcr = 0;
    for shift in [12, 8, 4, 0] {
        gcr = (gcr << 5) | GCR_ENCODE[((word >> shift) & 0x0F) as usize];
    }
    gcr
}

/// **The 21 levels on the line**, first first: a low start, then each GCR bit from the top, a one
/// changing the level and a zero keeping it, as AM32 fills its output buffer.
fn am32_levels(gcr: u32) -> Vec<u32> {
    let mut levels = vec![0];
    for bit in (0..20).rev() {
        let previous = levels[levels.len() - 1];
        levels.push(previous ^ ((gcr >> bit) & 1));
    }
    levels
}

/// **The levels as the RMT receiver hands them over**: each run of one level held for its bits'
/// ticks, stretched by `stretch` for a clock that differs; then the line's rest, high, which ends
/// the reception -- a last run of highs merges into it and is marked by a duration of 0, as is the
/// rest after a last run of lows.
fn timed(levels: &[u32], stretch: f32) -> Vec<Held> {
    let mut held = Vec::new();
    let mut run_level = levels[0];
    let mut run_bits = 0;
    for &level in levels {
        if level != run_level {
            held.push(Held {
                level: run_level,
                ticks: (run_bits as f32 * BIT_TICKS * stretch) as u32,
            });
            run_level = level;
            run_bits = 0;
        }
        run_bits += 1;
    }
    match run_level {
        1 => held.push(Held { level: 1, ticks: 0 }),
        _ => {
            held.push(Held {
                level: 0,
                ticks: (run_bits as f32 * BIT_TICKS * stretch) as u32,
            });
            held.push(Held { level: 1, ticks: 0 });
        }
    }
    held
}

/// **The levels packed as the RMT receiver writes them**, two to a word, ESP-IDF's
/// `rmt_symbol_word_t`: the first's ticks in bits 0-14 and its level in bit 15, the second's in
/// bits 16-30 and bit 31. A second copy of the layout, written from ESP-IDF's, so that the board's
/// unpacking is checked against it and not against itself. An odd count leaves the last word's
/// second half empty, after the end's mark, where the decoder never reads.
fn rmt_words(held: &[Held]) -> Vec<u32> {
    let mut words = Vec::new();
    // `chunks(2)` hands the levels over two at a time, the last alone when the count is odd.
    for pair in held.chunks(2) {
        let first = pair[0];
        let second = match pair.len() {
            2 => pair[1],
            _ => Held { level: 0, ticks: 0 },
        };
        words.push(
            (first.ticks & 0x7FFF)
                | (first.level << 15)
                | ((second.ticks & 0x7FFF) << 16)
                | (second.level << 31),
        );
    }
    words
}

/// A reply to the board for 12 bits of data, timed at `stretch`, in the receiver's words.
fn reply(data: u32, stretch: f32) -> Vec<u32> {
    rmt_words(&timed(&am32_levels(am32_gcr(am32_word(data))), stretch))
}

/// The period AM32's 12 bits carry, in µs.
fn period_us(data: u32) -> u32 {
    (data & 0x1FF) << (data >> 9)
}

// --- round trips ---------------------------------------------------------------------------------

#[test]
fn a_word_holds_two_levels_as_esp_idf_lays_them_out() {
    // A low for 1,234 ticks, then a high for 4,321: duration0 in bits 0-14, level0 in bit 15
    // (here 0), duration1 in bits 16-30, level1 in bit 31. `let [first, second]` takes the
    // array's two elements apart by position.
    let [first, second] = halves(1_234 | (4_321 << 16) | (1 << 31));
    assert_eq!((first.level, first.ticks), (0, 1_234));
    assert_eq!((second.level, second.ticks), (1, 4_321));
    // The levels the other way round, and the longest duration the RMT can count.
    let [first, second] = halves(0x7FFF | (1 << 15));
    assert_eq!((first.level, first.ticks), (1, 0x7FFF));
    assert_eq!((second.level, second.ticks), (0, 0));
}

#[test]
fn every_value_comes_back_as_its_speed() {
    // All 4,096 values of the 12 bits, through AM32's checksum, GCR and levels, and back: each
    // decodes to what `speed` makes of the bits, so no level, code or checksum is lost on the way.
    for data in 0..4096u32 {
        let levels = am32_levels(am32_gcr(am32_word(data)));
        // Every reply ends high, on the rest's level: with the checksum in, each of the 4,096 has
        // an odd count of ones in its 20 GCR bits, an odd count of changes from the low start, as
        // this checks: the decoder fills in a last run of highs for every reply, not a rare one.
        assert_eq!(levels[20], 1, "data {data:#05x}");
        assert_eq!(
            decode(&rmt_words(&timed(&levels, 1.0)), BIT_TICKS),
            speed(data),
            "data {data:#05x}"
        );
    }
}

#[test]
fn a_clock_off_by_a_tenth_still_decodes() {
    // The ESC's clock and the P4's differ: each run is rounded to whole bits, and GCR keeps a run to
    // three bits at most (no code has more than two zeros in a row, across codes too), so a run
    // 10 % long or short is still within half a bit of its count.
    for data in [
        0x0FFF,
        am32_data(300, true),
        am32_data(6_252, true),
        am32_data(40_000, true),
    ] {
        for stretch in [0.9, 0.95, 1.05, 1.1] {
            assert_eq!(
                decode(&reply(data, stretch), BIT_TICKS),
                speed(data),
                "data {data:#05x} at {stretch}"
            );
        }
    }
}

#[test]
fn nothing_after_the_end_mark_is_read() {
    // The reception ends at the first level with no duration: a word of lows after it, which the
    // RMT never writes, would be a low past the twenty-first bit if it were read.
    for data in [0x0FFF, am32_data(6_252, true)] {
        let mut words = reply(data, 1.0);
        words.push((3.0 * BIT_TICKS) as u32 | (((3.0 * BIT_TICKS) as u32) << 16));
        assert_eq!(decode(&words, BIT_TICKS), speed(data), "data {data:#05x}");
    }
}

// --- the speed -----------------------------------------------------------------------------------

#[test]
fn a_motor_not_running_reads_still() {
    // AM32 sends 65,535 µs, which its shift of 7 makes all ones.
    let data = am32_data(1_000, false);
    assert_eq!(data, 0x0FFF);
    assert_eq!(decode(&reply(data, 1.0), BIT_TICKS), Reply::Speed(0));
}

#[test]
fn periods_come_back_as_am32_rounds_them() {
    // The mantissa keeps nine bits, so a period loses the bits its shift drops: AM32's rounding,
    // not the board's.
    for com_time in [141, 300, 511, 512, 1_000, 6_252, 14_327, 40_000, 65_407] {
        let data = am32_data(com_time, true);
        let sent = period_us(data);
        assert!(
            sent <= com_time && com_time - sent < (1 << (data >> 9)),
            "{com_time} µs sent as {sent}"
        );
        assert_eq!(
            decode(&reply(data, 1.0), BIT_TICKS),
            Reply::Speed(60_000_000 / sent),
            "{com_time} µs"
        );
    }
}

#[test]
fn a_period_past_am32s_range_reads_still() {
    // Past 65,535 µs, under 917 electrical RPM, AM32 sends 65,535 µs, which encodes as all ones:
    // a motor that slow is read as still, AM32's own limit.
    assert_eq!(speed(am32_data(70_000, true)), Reply::Speed(0));
}

#[test]
fn am32s_placeholder_after_a_restart_is_no_speed() {
    // After a restart, until the motor's first commutation, AM32's six intervals are zero and the
    // period it sends is (0 + 4) / 2 = 2 µs. Taken as a speed it was 30,000,000 electrical RPM.
    let intervals = [0u32; 6];
    let com_time = (intervals.iter().sum::<u32>() + 4) >> 1;
    assert_eq!(com_time, 2);
    let data = am32_data(com_time, true);
    assert_eq!(data, 0x002);
    assert_eq!(decode(&reply(data, 1.0), BIT_TICKS), Reply::Unmeasured);
}

#[test]
fn a_start_line_keeps_its_mean_without_the_placeholder() {
    // Bring-up's first line of a run: about 50 replies, one of them the placeholder. Taken as a
    // speed it lifted the line's mean to about 600,000 (604,104 was printed); left out, the mean is
    // the motor's.
    let turning = am32_data(14_327, true);
    let mut replies = vec![decode(&reply(am32_data(2, true), 1.0), BIT_TICKS)];
    for _ in 0..49 {
        replies.push(decode(&reply(turning, 1.0), BIT_TICKS));
    }
    // As dshot.rs's thread sums them: the replies with a speed alone.
    let mut sum = 0u32;
    let mut count = 0u32;
    for answer in &replies {
        if let Reply::Speed(electrical_rpm) = answer {
            sum += electrical_rpm;
            count += 1;
        }
    }
    let speed_alone = 60_000_000 / period_us(turning);
    assert_eq!(count, 49);
    assert_eq!(sum / count, speed_alone);
    // What the placeholder did as a speed: one 30,000,000 among 50.
    let with_placeholder = (60_000_000 / 2 + 49 * speed_alone) / 50;
    assert!(with_placeholder > 600_000, "{with_placeholder}");
}

#[test]
fn the_shortest_period_is_the_edge() {
    // 60 µs is 1,000,000 electrical RPM, a speed; anything shorter is none.
    assert_eq!(SHORTEST_PERIOD_US, 60);
    assert_eq!(speed(SHORTEST_PERIOD_US), Reply::Speed(1_000_000));
    assert_eq!(speed(SHORTEST_PERIOD_US - 1), Reply::Unmeasured);
    assert_eq!(speed(1), Reply::Unmeasured);
    // A shift that leaves a short period short: exponent 1, mantissa 29, 58 µs.
    assert_eq!(speed((1 << 9) | 29), Reply::Unmeasured);
}

#[test]
fn a_period_of_zero_is_invalid() {
    // A zero mantissa is no period, at any exponent: AM32 never sends one.
    assert_eq!(speed(0x000), Reply::Invalid);
    assert_eq!(speed(0x200), Reply::Invalid);
    assert_eq!(speed(0xE00), Reply::Invalid);
}

// --- what is no reply ----------------------------------------------------------------------------

#[test]
fn a_checksum_that_fails_is_invalid() {
    // The data's last bit flipped after the checksum was made.
    let data = am32_data(6_252, true);
    let word = am32_word(data) ^ (1 << 4);
    let held = timed(&am32_levels(am32_gcr(word)), 1.0);
    assert_eq!(decode(&rmt_words(&held), BIT_TICKS), Reply::Invalid);
}

#[test]
fn a_group_that_is_no_gcr_code_is_invalid() {
    // Five zeros is no GCR code: AM32's table never sends a group without a change in it. The last
    // group cleared to them.
    let gcr = am32_gcr(am32_word(am32_data(6_252, true))) & !0x1F;
    assert_eq!(
        decode(&rmt_words(&timed(&am32_levels(gcr), 1.0)), BIT_TICKS),
        Reply::Invalid
    );
}

#[test]
fn a_reply_that_starts_high_is_invalid() {
    // The start is a low: a reply whose first level is high is noise, or the frame's own end.
    let mut levels = am32_levels(am32_gcr(am32_word(am32_data(6_252, true))));
    for level in levels.iter_mut() {
        *level ^= 1;
    }
    assert_eq!(
        decode(&rmt_words(&timed(&levels, 1.0)), BIT_TICKS),
        Reply::Invalid
    );
}

#[test]
fn a_low_past_the_twenty_first_bit_is_invalid() {
    // Only the rest, high, may run past the reply's 21 bits: a reply whose last run of highs is
    // timed to its end, then three bits low before the rest.
    let levels = am32_levels(am32_gcr(am32_word(am32_data(6_252, true))));
    let mut last_highs = 0;
    for &level in levels.iter().rev() {
        if level != 1 {
            break;
        }
        last_highs += 1;
    }
    let mut held = timed(&levels, 1.0);
    // The last one is the rest's mark, a high with no duration: the highs timed instead.
    let end = held.len() - 1;
    held[end] = Held {
        level: 1,
        ticks: (last_highs as f32 * BIT_TICKS) as u32,
    };
    held.push(Held {
        level: 0,
        ticks: (3.0 * BIT_TICKS) as u32,
    });
    held.push(Held { level: 1, ticks: 0 });
    assert_eq!(decode(&rmt_words(&held), BIT_TICKS), Reply::Invalid);
}
