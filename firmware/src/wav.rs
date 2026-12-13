//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The WAV files' 512-byte header and the 24-bit samples' packing**
//! (protocol.md, "Audio" and "Vibration").
//!
//! ## The header
//!
//! A WAV file is a RIFF file: a 12-byte head, then chunks, each a 4-letter id,
//! its length as a little-endian `u32`, and that many bytes. Readers skip any
//! chunk they do not know, so a `JUNK` chunk of zeros pads the header out to
//! exactly 512 bytes and **the samples start at byte 512, on a sector**: a
//! recording held in PSRAM goes to the card in whole sectors, straight from
//! its buffer.
//!
//! | bytes | holds |
//! |---|---|
//! | 0-3 | `RIFF` |
//! | 4-7 | the file's length less 8: 504 + the data's bytes, + 1 if they are odd |
//! | 8-11 | `WAVE` |
//! | 12-15 | `fmt ` |
//! | 16-19 | 16, the `fmt ` chunk's length |
//! | 20-21 | 1, PCM |
//! | 22-23 | the channels |
//! | 24-27 | frames a second |
//! | 28-31 | bytes a second: frames a second × the block |
//! | 32-33 | the block: channels × bytes a sample |
//! | 34-35 | bits a sample |
//! | 36-39 | `JUNK` |
//! | 40-43 | 460, its length |
//! | 44-503 | zeros |
//! | 504-507 | `data` |
//! | 508-511 | the data's bytes: frames × the block |
//! | 512 on | the samples |
//!
//! A microphone's file is mono, 24-bit, 48,000 frames a second: 144,000 bytes
//! a second, 1,440,512 bytes for 10 s. The vibration file uses the same
//! header with 4 channels of 16 bits at the sensor's measured rate.
//!
//! **Format 1 (PCM) with 24 bits** is what Python's `wave`, scipy, sox and
//! Audacity read without complaint; Microsoft's guidance prefers its
//! "extensible" format above 16 bits, which would need a longer `fmt `.
//!
//! ## The samples
//!
//! Each sample is three bytes, little-endian, two's complement: the 24-bit
//! value's low byte first. [`pack`] and [`unpack`] convert.

/// The header's length: where the samples start.
pub const HEADER_BYTES: usize = 512;

/// The padding chunk's body: 512 − 12 (the RIFF head) − 24 (the `fmt `
/// chunk) − 8 (the padding chunk's own id and length) − 8 (the `data` chunk's
/// id and length).
const PADDING_BYTES: u32 = 460;

/// A microphone's file: one channel ...
pub const AUDIO_CHANNELS: u16 = 1;
/// ... of 24 bits ...
pub const AUDIO_BITS: u16 = 24;
/// ... at 48,000 frames a second.
pub const AUDIO_RATE_HZ: u32 = 48_000;

/// Bytes of one microphone sample in the file.
pub const AUDIO_SAMPLE_BYTES: usize = 3;

/// **The header for `frames` frames** of `channels` channels of `bits` bits
/// at `rate_hz` frames a second.
///
/// `bits` is a whole number of bytes (16 or 24 here). A data chunk of an odd
/// length is followed by one pad byte, as RIFF requires, which the RIFF
/// length counts and [`file_bytes`] includes; the writer puts a zero there.
pub fn header(channels: u16, rate_hz: u32, bits: u16, frames: u32) -> [u8; HEADER_BYTES] {
    let block = channels as u32 * (bits as u32 / 8);
    let data_bytes = frames * block;
    // `& 1` is 1 for an odd length, 0 for an even one: the pad byte.
    let pad = data_bytes & 1;
    let mut bytes = [0u8; HEADER_BYTES];
    bytes[0..4].copy_from_slice(b"RIFF");
    bytes[4..8].copy_from_slice(&(HEADER_BYTES as u32 - 8 + data_bytes + pad).to_le_bytes());
    bytes[8..12].copy_from_slice(b"WAVE");
    bytes[12..16].copy_from_slice(b"fmt ");
    bytes[16..20].copy_from_slice(&16u32.to_le_bytes());
    bytes[20..22].copy_from_slice(&1u16.to_le_bytes());
    bytes[22..24].copy_from_slice(&channels.to_le_bytes());
    bytes[24..28].copy_from_slice(&rate_hz.to_le_bytes());
    bytes[28..32].copy_from_slice(&(rate_hz * block).to_le_bytes());
    bytes[32..34].copy_from_slice(&(block as u16).to_le_bytes());
    bytes[34..36].copy_from_slice(&bits.to_le_bytes());
    bytes[36..40].copy_from_slice(b"JUNK");
    bytes[40..44].copy_from_slice(&PADDING_BYTES.to_le_bytes());
    // Bytes 44 to 503 stay zero: the padding.
    bytes[504..508].copy_from_slice(b"data");
    bytes[508..512].copy_from_slice(&data_bytes.to_le_bytes());
    bytes
}

/// **A microphone's header**: mono, 24-bit, 48,000 frames a second.
pub fn audio_header(frames: u32) -> [u8; HEADER_BYTES] {
    header(AUDIO_CHANNELS, AUDIO_RATE_HZ, AUDIO_BITS, frames)
}

/// **A microphone file's length in bytes** for `frames` frames: the header,
/// three bytes a frame, and the pad byte after an odd count of them.
pub fn file_bytes(frames: u32) -> usize {
    let data = frames as usize * AUDIO_SAMPLE_BYTES;
    HEADER_BYTES + data + (data & 1)
}

/// **A 24-bit sample as the file stores it**: three bytes, low first. The
/// sample must be within ±2²³; the top byte of the `i32` is dropped, which
/// for such a sample is only its sign repeated.
#[allow(dead_code)]
pub fn pack(sample: i32) -> [u8; 3] {
    let bytes = sample.to_le_bytes();
    [bytes[0], bytes[1], bytes[2]]
}

/// **Three bytes of the file back to the sample**: put them in the top three
/// bytes of an `i32`, then shift right by 8, which on a signed number copies
/// the sign bit down (an arithmetic shift), so −1 comes back as −1.
#[allow(dead_code)]
pub fn unpack(bytes: [u8; 3]) -> i32 {
    i32::from_le_bytes([0, bytes[0], bytes[1], bytes[2]]) >> 8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    }

    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }

    /// **Walk the chunks as a reader does**: from byte 12, id and length,
    /// skipping each; `fmt ` comes first and `data` starts its samples at 512.
    #[test]
    fn the_samples_start_at_512() {
        let bytes = audio_header(480_000);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        let mut at = 12;
        let mut seen = Vec::new();
        let mut samples_at = None;
        while at + 8 <= bytes.len() {
            let id = &bytes[at..at + 4];
            let length = u32_at(&bytes, at + 4) as usize;
            seen.push(String::from_utf8_lossy(id).to_string());
            if id == b"data" {
                samples_at = Some(at + 8);
                break;
            }
            // A chunk of odd length is followed by a pad byte.
            at += 8 + length + (length & 1);
        }
        assert_eq!(seen, ["fmt ", "JUNK", "data"]);
        assert_eq!(samples_at, Some(HEADER_BYTES));
    }

    /// **The `fmt ` chunk**: PCM, mono, 48,000 frames a second, 144,000
    /// bytes a second, a block of 3 bytes, 24 bits.
    #[test]
    fn the_format() {
        let bytes = audio_header(1);
        assert_eq!(u32_at(&bytes, 16), 16);
        assert_eq!(u16_at(&bytes, 20), 1);
        assert_eq!(u16_at(&bytes, 22), 1);
        assert_eq!(u32_at(&bytes, 24), 48_000);
        assert_eq!(u32_at(&bytes, 28), 144_000);
        assert_eq!(u16_at(&bytes, 32), 3);
        assert_eq!(u16_at(&bytes, 34), 24);
    }

    /// **protocol.md's sizes**: 1,440,512 bytes for 10 s; bringup.md's
    /// 288,512 for 2 s; 4,320,512 for 30 s.
    #[test]
    fn audio_sizes_match_the_protocol() {
        for (frames, total) in [(480_000u32, 1_440_512usize), (96_000, 288_512), (1_440_000, 4_320_512)] {
            let bytes = audio_header(frames);
            assert_eq!(u32_at(&bytes, 4) as usize + 8, total);
            assert_eq!(u32_at(&bytes, 508) as usize, total - HEADER_BYTES);
            assert_eq!(file_bytes(frames), total);
        }
    }

    /// **The vibration file**: 4 channels of 16 bits at 1,880 frames a
    /// second, 15,040 bytes a second, 150,912 bytes for 10 s, 451,712 for 30.
    #[test]
    fn vibration_sizes_match_the_protocol() {
        let ten = header(4, 1_880, 16, 18_800);
        assert_eq!(u32_at(&ten, 28), 15_040);
        assert_eq!(u32_at(&ten, 4) + 8, 150_912);
        let thirty = header(4, 1_880, 16, 56_400);
        assert_eq!(u32_at(&thirty, 4) + 8, 451_712);
    }

    /// **An odd count of data bytes** has its pad byte counted in the RIFF
    /// length and in the file's, not in the data chunk's.
    #[test]
    fn an_odd_length_is_padded() {
        let bytes = audio_header(1);
        assert_eq!(u32_at(&bytes, 508), 3);
        assert_eq!(u32_at(&bytes, 4), 504 + 3 + 1);
        assert_eq!(file_bytes(1), 512 + 3 + 1);
        assert_eq!(file_bytes(2), 512 + 6);
    }

    /// **Packing**: low byte first, the sign kept, and back.
    #[test]
    fn samples_pack_and_unpack() {
        assert_eq!(pack(1), [0x01, 0x00, 0x00]);
        assert_eq!(pack(-1), [0xFF, 0xFF, 0xFF]);
        assert_eq!(pack(8_388_607), [0xFF, 0xFF, 0x7F]);
        assert_eq!(pack(-8_388_608), [0x00, 0x00, 0x80]);
        for sample in [0, 1, -1, 420_426, -420_426, 8_388_607, -8_388_608, 0x12_3456, -0x12_3456] {
            assert_eq!(unpack(pack(sample)), sample);
        }
    }

    /// **A file for an outside reader**, written only when asked:
    /// `WAV_OUT=<path> cargo test write_a_file -- --nocapture` writes 0.1 s
    /// of a 1 kHz tone of 1 Pa at the INMP441's nominal sensitivity, for
    /// Python's `wave` or scipy to read back.
    #[test]
    fn write_a_file() {
        let Ok(path) = std::env::var("WAV_OUT") else {
            return;
        };
        let frames = 4_800u32;
        let mut bytes = audio_header(frames).to_vec();
        for n in 0..frames {
            let phase = 2.0 * std::f64::consts::PI * 1000.0 * n as f64 / 48_000.0;
            bytes.extend_from_slice(&pack((420_426.0 * phase.sin()).round() as i32));
        }
        assert_eq!(bytes.len(), file_bytes(frames));
        std::fs::write(&path, &bytes).expect("the test file");
        println!("wrote {} bytes to {path}", bytes.len());
    }
}
