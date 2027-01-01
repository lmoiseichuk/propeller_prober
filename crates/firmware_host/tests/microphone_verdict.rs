//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/microphone_verdict.rs on the desktop**: what a second of an INMP441's
//! samples says about it -- an empty socket's zeros, a held line, a slot read one SCK early or one
//! late, and a live microphone, of both signs or, in the seconds after its clock starts, of one
//! sign only -- and the self-test's sentence for each.
//!
//! **Against the board's own recordings**: the plane's microphone, recorded at bring-up for 2 s
//! from 110 ms after its bus started, is kept below as the least and the greatest sample of each of
//! its 200 buffers of 10 ms. Those two decide the verdict over any whole buffers exactly as all 480
//! samples do -- whether one is below 0, whether one is in the top quarter -- since no sample of the
//! recording is 0 and no buffer holds one value. It was read one SCK late, as every recording before
//! firmware 0.9: none of its samples is odd, and the microphone's own values are half of them.
//! `MICROPHONE_RECORDINGS=<folder> cargo test --test microphone_verdict -- --nocapture` runs the
//! same checks on every sample of every microphone file in a folder, such as a `manual/` fetched
//! from the card.

use std::fs;
use std::path::Path;

use firmware_host::microphone_verdict::{problem, Health, Verdict, TOP_QUARTER};

/// Samples a second: the bus's 48 kHz.
const RATE: usize = 48_000;

/// Samples in one DMA buffer, 10 ms: the firmware judges whole buffers.
const BUFFER: usize = 480;

/// Buffers in the second judged: 100.
const SECOND_BUFFERS: usize = RATE / BUFFER;

/// The verdict on a run of samples, as the firmware gives it on each second.
fn verdict_of(samples: impl IntoIterator<Item = i32>) -> Verdict {
    let mut health = Health::new();
    for sample in samples {
        health.add(sample);
    }
    health.verdict()
}

/// **A sample as a slot read one SCK early delivers it**: the microphone's 24 bits one place
/// lower, its last bit lost, and on top the SCK before its first, when nothing drives SD and the
/// pull-down holds it at 0. `as u32 & 0xFF_FFFF` takes the 24-bit two's complement pattern of the
/// value; `>> 1` on the unsigned pattern brings in that 0 at the top. Never negative.
fn read_early(sample: i32) -> i32 {
    ((sample as u32 & 0x00FF_FFFF) >> 1) as i32
}

/// **A sample as a slot read one SCK late delivers it**: the microphone's 24 bits one place
/// higher, its first, the sign, lost, and a 0 below them. `<< 9` moves the pattern one place past
/// the top of the `i32`'s upper 24 bits, and `>> 8` on the signed value brings it back down with
/// its new top bit as the sign, as the driver's `sample_from_word` does with a slot.
fn read_late(sample: i32) -> i32 {
    ((sample as u32) << 9) as i32 >> 8
}

// --- the rule ------------------------------------------------------------------------------------

#[test]
fn the_top_quarter_is_three_quarters_of_full_scale() {
    // 3 × 2^21 of 2^23: −2.5 dBFS, which an early read reaches with every negative value from
    // −2^22 (−6 dBFS) up, and a live microphone only near its overload.
    assert_eq!(TOP_QUARTER, 6_291_456);
    let dbfs = 20.0 * (TOP_QUARTER as f64 / 8_388_607.0).log10();
    assert!((dbfs + 2.5).abs() < 0.01, "{dbfs}");
    assert_eq!(read_early(-(1 << 22)), TOP_QUARTER);
    assert_eq!(read_early(-1), (1 << 23) - 1);
    assert_eq!(read_early(0), 0);
    assert_eq!(read_early(8_388_607), (1 << 22) - 1);
    // The edge itself: a second of positive samples reaching exactly the top quarter is an early
    // read, one count below it is not.
    assert_eq!(verdict_of([5, TOP_QUARTER]), Verdict::EarlyRead);
    assert_eq!(verdict_of([5, TOP_QUARTER - 1]), Verdict::Live);
}

#[test]
fn zeros_and_a_held_line() {
    // `vec!` puts a second's samples on the heap: as arrays, 192 KB each, a few of them would
    // overflow a test thread's stack.
    assert_eq!(verdict_of(vec![0; RATE]), Verdict::Zeros { others: 0 });
    // A lead open at its far end picks up a few ones from the clocks.
    let mut picked_up = vec![0; RATE];
    picked_up[100] = 64;
    picked_up[9_000] = -3;
    assert_eq!(verdict_of(picked_up), Verdict::Zeros { others: 2 });
    assert_eq!(verdict_of(vec![-1; RATE]), Verdict::Stuck(-1));
    assert_eq!(verdict_of(vec![4_096; RATE]), Verdict::Stuck(4_096));
    // Nothing heard at all reads as zeros.
    assert_eq!(verdict_of(Vec::new()), Verdict::Zeros { others: 0 });
    // Read early, an empty socket's zeros stay zeros: the pull-down holds the SCK before the
    // microphone's first at 0 too. (A line held high stays −1, as that SCK is high as well.)
    assert_eq!(
        verdict_of(vec![0; RATE].into_iter().map(read_early)),
        Verdict::Zeros { others: 0 }
    );
}

#[test]
fn one_sign_alone_is_live() {
    // A second below zero, an offset far larger than the sound about it: a microphone settling.
    let below = (0..RATE as i32).map(|index| -150_000 + (index * 7_919) % 20_001 - 10_000);
    assert_eq!(verdict_of(below), Verdict::Live);
    // A second above zero, the same: an early read whose microphone never went below zero would
    // look just like it, and is left to the next second.
    let above = (0..RATE as i32).map(|index| 150_000 + (index * 7_919) % 20_001 - 10_000);
    assert_eq!(verdict_of(above), Verdict::Live);
}

#[test]
fn an_early_read_is_found_once_the_microphone_goes_below_zero() {
    // Room noise about zero, both signs, read as it should be and read early.
    let noise: Vec<i32> = (0..RATE as i32)
        .map(|index| (index * 7_919) % 20_001 - 10_000)
        .collect();
    assert_eq!(verdict_of(noise.iter().copied()), Verdict::Live);
    assert_eq!(
        verdict_of(noise.iter().map(|&sample| read_early(sample))),
        Verdict::EarlyRead
    );
    // Above zero but for one sample in the whole second: found.
    let mut once: Vec<i32> = (0..RATE as i32)
        .map(|index| 50_000 + (index * 7_919) % 20_001)
        .collect();
    once[30_000] = -2;
    assert_eq!(
        verdict_of(once.iter().map(|&sample| read_early(sample))),
        Verdict::EarlyRead
    );
}

#[test]
fn a_late_read_is_found_by_its_lowest_bit() {
    // Twice the microphone's value, up to half of its full scale; from there on the sign turns.
    assert_eq!(read_late(1), 2);
    assert_eq!(read_late(-1), -2);
    assert_eq!(read_late((1 << 22) - 1), (1 << 23) - 2);
    assert_eq!(read_late(1 << 22), -(1 << 23));
    assert_eq!(read_late(-(1 << 22) - 1), (1 << 23) - 2);
    // A microphone at the ends of its own scale reads as nothing at all.
    assert_eq!(read_late(8_388_607), -2);
    assert_eq!(read_late(-8_388_608), 0);
    // A room, and a sound loud enough to turn signs: found in both.
    for loudness in [10_000, 6_000_000] {
        let sound = (0..RATE as i64)
            .map(|index| ((index * 7_919_317) % (2 * loudness as i64 + 1)) as i32 - loudness);
        assert_eq!(verdict_of(sound.clone()), Verdict::Live, "{loudness}");
        assert_eq!(
            verdict_of(sound.map(read_late)),
            Verdict::LateRead,
            "{loudness}"
        );
    }
    // One odd sample in the whole second: the lowest bit is alive, and the slot read in step.
    let mut once: Vec<i32> = (0..RATE as i32)
        .map(|index| (index * 7_919) % 20_001 / 2 * 2 - 10_000)
        .collect();
    assert_eq!(verdict_of(once.iter().copied()), Verdict::LateRead);
    once[30_000] += 1;
    assert_eq!(verdict_of(once), Verdict::Live);
    // Read late, an empty socket's zeros stay zeros, and a line held high is one value still.
    assert_eq!(
        verdict_of(vec![read_late(0); RATE]),
        Verdict::Zeros { others: 0 }
    );
    assert_eq!(verdict_of(vec![read_late(-1); RATE]), Verdict::Stuck(-2));
}

#[test]
fn a_live_microphone_near_its_overload_is_live() {
    // A 1 kHz tone at −1 dBFS: up in the top quarter, and below zero too.
    let peak = 8_388_607.0 * 10f64.powf(-1.0 / 20.0);
    let tone = (0..RATE).map(|index| {
        (peak * (2.0 * std::f64::consts::PI * 1000.0 * index as f64 / RATE as f64).sin()).round()
            as i32
    });
    assert_eq!(verdict_of(tone), Verdict::Live);
}

#[test]
fn the_sentences() {
    assert_eq!(problem(Some(Verdict::Live)), None);
    assert_eq!(
        problem(None).as_deref(),
        Some("no whole second judged yet: probe again in a second")
    );
    assert_eq!(
        problem(Some(Verdict::Zeros { others: 0 })).as_deref(),
        Some("only zeros for 1 s: unplugged, its lead or SD core broken, or L/R not tied to GND")
    );
    let picked = problem(Some(Verdict::Zeros { others: 2 })).expect("a problem");
    assert!(
        picked.starts_with("zeros but for 2 samples in 1 s"),
        "{picked}"
    );
    assert_eq!(
        problem(Some(Verdict::Stuck(-1))).as_deref(),
        Some("-1 on every sample for 1 s: SD held high")
    );
    let stuck = problem(Some(Verdict::Stuck(77))).expect("a problem");
    assert!(stuck.starts_with("77 on every sample for 1 s"), "{stuck}");
    let early = problem(Some(Verdict::EarlyRead)).expect("a problem");
    assert!(
        early.starts_with("no sample negative for 1 s and some in the top quarter"),
        "{early}"
    );
    assert!(
        early.ends_with("the data read a bit early, the slot's format"),
        "{early}"
    );
    assert_eq!(
        problem(Some(Verdict::LateRead)).as_deref(),
        Some("no sample odd for 1 s: the data read a bit late, the slot's format, and every level 6 dB too high")
    );
}

// --- the plane's recording ------------------------------------------------------------------------

/// **The plane microphone's first 2 s after its start-up**, from 110 ms after its bus started:
/// the least and the greatest sample of each 10 ms buffer, in order, as the bus read them, one SCK
/// late. It begins near −1.7 million counts, the INMP441 settling, and stays below zero for up to
/// 1.2 s at a time after it.
const PLANE: [(i32, i32); 200] = [
    (-1684842, -1613482),
    (-1732826, -1647050),
    (-1707008, -1605008),
    (-1611046, -1524936),
    (-1534208, -1431324),
    (-1441998, -1349244),
    (-1375662, -1266926),
    (-1283718, -1192276),
    (-1196788, -1053234),
    (-1072160, -931006),
    (-958580, -831864),
    (-854632, -752684),
    (-801300, -681180),
    (-685290, -590716),
    (-599612, -460200),
    (-497094, -429112),
    (-449480, -375858),
    (-393420, -315416),
    (-327104, -266532),
    (-272796, -206862),
    (-224424, -161996),
    (-202250, -130614),
    (-182018, -122898),
    (-156668, -115342),
    (-127710, -72496),
    (-107770, -47928),
    (-84494, -39618),
    (-72804, -4368),
    (-17240, 37864),
    (-23124, 31812),
    (1300, 51782),
    (-18386, 38430),
    (-68312, 13040),
    (-63776, -17916),
    (-80206, -37320),
    (-100220, -51734),
    (-126834, -83740),
    (-149814, -100198),
    (-140326, -100776),
    (-159152, -109830),
    (-173284, -121484),
    (-187838, -136420),
    (-233942, -142966),
    (-230280, -178598),
    (-257852, -178062),
    (-248100, -199180),
    (-268330, -214784),
    (-287164, -230598),
    (-243430, -202158),
    (-244078, -190008),
    (-240592, -197120),
    (-252144, -212278),
    (-271572, -221502),
    (-295654, -253750),
    (-284576, -230624),
    (-264326, -213344),
    (-280074, -231934),
    (-264470, -217186),
    (-266482, -215934),
    (-270286, -219888),
    (-283246, -231470),
    (-301438, -241086),
    (-307084, -250730),
    (-330784, -233958),
    (-340106, -288494),
    (-346940, -293142),
    (-344444, -286452),
    (-341804, -281862),
    (-301896, -244570),
    (-308556, -250768),
    (-280926, -216240),
    (-255756, -216014),
    (-247686, -187594),
    (-275404, -180968),
    (-260790, -199278),
    (-225164, -169148),
    (-230812, -194540),
    (-219410, -158482),
    (-215820, -175542),
    (-224212, -168110),
    (-217174, -187216),
    (-237550, -190834),
    (-241676, -201044),
    (-263560, -194260),
    (-260798, -220718),
    (-252098, -198358),
    (-245338, -190338),
    (-245680, -176664),
    (-216266, -159422),
    (-211724, -165838),
    (-232780, -179458),
    (-234374, -204336),
    (-224784, -180478),
    (-226618, -169350),
    (-239686, -166386),
    (-206992, -155004),
    (-207828, -148254),
    (-203560, -156746),
    (-207574, -148984),
    (-194170, -142020),
    (-166114, -107714),
    (-133856, -81328),
    (-137376, -86450),
    (-139642, -96760),
    (-199742, -107198),
    (-204932, -160694),
    (-219024, -171206),
    (-220992, -169240),
    (-252072, -173542),
    (-280614, -160746),
    (-273928, -158736),
    (-272734, -147616),
    (-261140, -148888),
    (-254084, -129978),
    (-294936, -145484),
    (-293288, -161788),
    (-272676, -118332),
    (-262696, -146246),
    (-253282, -134026),
    (-251406, -118876),
    (-217720, -86056),
    (-217912, -71374),
    (-171438, -55696),
    (-173634, -52184),
    (-172998, -57462),
    (-190982, -61322),
    (-171342, -47608),
    (-155118, -20412),
    (-126648, -13786),
    (-114788, -33112),
    (-120378, -42358),
    (-124932, -37958),
    (-106470, -12264),
    (-101256, -25832),
    (-98320, -12952),
    (-141270, -55526),
    (-144446, -46938),
    (-135178, -39460),
    (-125766, -33662),
    (-101688, -21270),
    (-83590, -17614),
    (-102398, -28254),
    (-87544, -24768),
    (-120286, -14962),
    (-109616, -21034),
    (-146360, -32696),
    (-142276, -68706),
    (-148966, -51628),
    (-136920, -57828),
    (-137464, -53590),
    (-134236, -54270),
    (-129104, -43916),
    (-107196, -36182),
    (-95230, -12304),
    (-98224, 7000),
    (-125688, -22282),
    (-140060, -69490),
    (-122964, -36840),
    (-122136, -56022),
    (-124916, -40950),
    (-116550, -18932),
    (-103470, -36962),
    (-111138, -15340),
    (-87274, -8240),
    (-107100, -25340),
    (-135120, -11134),
    (-132986, -41744),
    (-122918, -25344),
    (-85876, -11646),
    (-76880, -15180),
    (-53590, -12670),
    (-78084, -19248),
    (-58710, -10202),
    (-64778, -14682),
    (-38482, 17528),
    (-44670, 41240),
    (-51492, 256),
    (-46722, 3220),
    (-50412, -2432),
    (-49464, 1978),
    (-36030, 22672),
    (-24110, 23298),
    (-10696, 27770),
    (-36986, 23238),
    (-40646, 7388),
    (-36630, 8518),
    (-67404, 6794),
    (-72822, -17656),
    (-95614, -40136),
    (-103464, -64224),
    (-93764, -56266),
    (-105588, -68636),
    (-106564, -45690),
    (-80366, -32668),
    (-83130, -37704),
    (-84268, -35976),
    (-133708, -59856),
    (-127234, -68378),
    (-88686, -46034),
    (-70114, -20306),
];

/// The samples that stand for buffers `from` to `from + count`, as they were read: each one's least
/// and greatest.
fn plane_as_read(from: usize, count: usize) -> impl Iterator<Item = i32> {
    PLANE[from..from + count]
        .iter()
        .flat_map(|&(least, greatest)| [least, greatest])
}

/// The same as the microphone sent them: half of each, none of them near half of full scale, where
/// a late read turns the sign.
fn plane_buffers(from: usize, count: usize) -> impl Iterator<Item = i32> {
    plane_as_read(from, count).map(|sample| sample / 2)
}

#[test]
fn the_planes_every_second_is_live() {
    // Every window of 100 whole buffers, as the firmware's seconds fall wherever the bus started.
    let mut one_signed = 0;
    for from in 0..=PLANE.len() - SECOND_BUFFERS {
        assert_eq!(
            verdict_of(plane_buffers(from, SECOND_BUFFERS)),
            Verdict::Live,
            "buffers {from} on"
        );
        if plane_buffers(from, SECOND_BUFFERS).all(|sample| sample < 0) {
            one_signed += 1;
        }
    }
    // The fault this rule mends: a test of both signs failed 22 of the 101, those beginning 0.33 s
    // to 0.54 s into the recording, on a microphone hearing a 58 dB(A) room.
    println!(
        "{one_signed} of {} seconds of the plane's recording have no positive sample",
        PLANE.len() - SECOND_BUFFERS + 1
    );
    assert_eq!(one_signed, 22);
}

#[test]
fn the_plane_as_it_was_read_is_late_in_every_second() {
    for from in 0..=PLANE.len() - SECOND_BUFFERS {
        assert_eq!(
            verdict_of(plane_as_read(from, SECOND_BUFFERS)),
            Verdict::LateRead,
            "buffers {from} on"
        );
        assert!(
            plane_buffers(from, SECOND_BUFFERS)
                .map(read_late)
                .eq(plane_as_read(from, SECOND_BUFFERS)),
            "buffers {from} on"
        );
    }
}

#[test]
fn the_plane_read_early_is_found_in_every_second() {
    for from in 0..=PLANE.len() - SECOND_BUFFERS {
        let early = plane_buffers(from, SECOND_BUFFERS).map(read_early);
        assert_eq!(verdict_of(early), Verdict::EarlyRead, "buffers {from} on");
    }
}

// --- any recording ---------------------------------------------------------------------------------

/// **A microphone file's samples**: a mono, 24-bit, 48 kHz WAV, chunk by chunk to its `data`;
/// `None` for any other file, such as a vibration recording.
fn microphone_samples(path: &Path) -> Option<Vec<i32>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut format_ok = false;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let length =
            u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
                as usize;
        let body = at + 8;
        if id == b"fmt " && body + 16 <= bytes.len() {
            let channels = u16::from_le_bytes([bytes[body + 2], bytes[body + 3]]);
            let rate = u32::from_le_bytes([
                bytes[body + 4],
                bytes[body + 5],
                bytes[body + 6],
                bytes[body + 7],
            ]);
            let bits = u16::from_le_bytes([bytes[body + 14], bytes[body + 15]]);
            format_ok = channels == 1 && rate == RATE as u32 && bits == 24;
        }
        if id == b"data" {
            if !format_ok {
                return None;
            }
            let end = (body + length).min(bytes.len());
            // Three bytes a sample, low first: into the top of an i32, then an arithmetic shift
            // back down, which copies the sign bit, as the firmware's wav::unpack does.
            let samples = bytes[body..end]
                .chunks_exact(3)
                .map(|three| i32::from_le_bytes([0, three[0], three[1], three[2]]) >> 8)
                .collect();
            return Some(samples);
        }
        // Chunks are padded to an even length.
        at = body + length + (length & 1);
    }
    None
}

#[test]
fn every_recording_in_a_folder() {
    let Ok(folder) = std::env::var("MICROPHONE_RECORDINGS") else {
        println!("MICROPHONE_RECORDINGS not set: no folder of recordings to check");
        return;
    };
    let mut entries: Vec<_> = fs::read_dir(&folder)
        .expect("the folder")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    let mut files = 0;
    for path in entries {
        let Some(samples) = microphone_samples(&path) else {
            continue;
        };
        let buffers = samples.len() / BUFFER;
        // A recording shorter than a second, as `record` makes from 100 ms, holds no whole second
        // to judge: said, and passed over.
        if buffers < SECOND_BUFFERS {
            println!("{}: under a second, not judged", path.display());
            continue;
        }
        // A recording from before firmware 0.9, read one SCK late: every second of it is found, and
        // the checks go on with half of each sample.
        let late = samples.iter().all(|&sample| sample & 1 == 0);
        if late {
            for from in 0..=buffers - SECOND_BUFFERS {
                let second = &samples[from * BUFFER..(from + SECOND_BUFFERS) * BUFFER];
                assert_eq!(
                    verdict_of(second.iter().copied()),
                    Verdict::LateRead,
                    "{}: buffers {from} on",
                    path.display()
                );
            }
        }
        let samples: Vec<i32> = match late {
            true => samples.iter().map(|&sample| sample / 2).collect(),
            false => samples,
        };
        let mut one_signed = 0;
        let mut seconds = 0;
        for from in 0..=buffers - SECOND_BUFFERS {
            let second = &samples[from * BUFFER..(from + SECOND_BUFFERS) * BUFFER];
            assert_eq!(
                verdict_of(second.iter().copied()),
                Verdict::Live,
                "{}: buffers {from} on",
                path.display()
            );
            assert_eq!(
                verdict_of(second.iter().map(|&sample| read_early(sample))),
                Verdict::EarlyRead,
                "{}: read early, buffers {from} on",
                path.display()
            );
            if second.iter().all(|&sample| sample < 0) || second.iter().all(|&sample| sample > 0) {
                one_signed += 1;
            }
            seconds += 1;
        }
        let lowest_bit_set = samples.iter().filter(|&&sample| sample & 1 != 0).count();
        let second_bit_set = samples.iter().filter(|&&sample| sample & 2 != 0).count();
        println!(
            "{}: {} samples, {}; {seconds} seconds live, {one_signed} of them of one sign; read early, every one found; bit 0 set in {lowest_bit_set}, bit 1 in {second_bit_set}",
            path.display(),
            samples.len(),
            match late {
                true => "read one SCK late and halved",
                false => "read in step",
            }
        );
        files += 1;
    }
    assert!(files > 0, "no microphone file in {folder}");
}
