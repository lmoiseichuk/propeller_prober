//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Runs of pixels**: PackBits' scheme with a whole pixel for its unit. The logo is kept in flash
//! this way, converted while the crate is built (raster.rs, build.rs), and a band draws it from
//! here a row at a time (scene.rs, `Mark::Picture`).
//!
//! A packet is a header byte and pixels, two bytes each -- RGB565, the high byte first, as the
//! ILI9341 takes a pixel:
//!
//! | Header | Then | Means |
//! |---|---|---|
//! | 0 to 127 | header + 1 pixels, 2 bytes each | those pixels, as they are -- a literal |
//! | 128 to 255 | one pixel, 2 bytes | that pixel, header - 126 times: 2 to 129 -- a run |
//!
//! **Encoding** ([`encode`]) hands each packet over as it is made, the pixels borrowed from the
//! input, so it allocates nothing. **Decoding** ([`packets`]) borrows the encoded bytes and hands
//! out each packet in turn, a literal's pixels borrowed from them too: nothing is ever unpacked
//! into a copy.
//!
//! **Where it comes from**: color_point's `crates/screen/src/runs.rs`, its pixels two bytes here
//! rather than three.
//!
//! **Shared with build.rs**, which compiles this file as a module of its own by `#[path]` to
//! encode the logo's rows: so it names nothing of the crate, and no other crate -- the build
//! script has neither.

use std::io;

/// **Bytes a pixel takes**: two, RGB565, the high byte first.
pub const PIXEL_BYTES: usize = 2;

/// The most pixels one literal packet holds: its header is the count less one, 0 to 127.
pub const LONGEST_LITERAL: usize = 128;

/// The most times one run packet repeats its pixel: its header is the count plus 126, 128 to 255,
/// so 2 to 129.
pub const LONGEST_RUN: usize = 129;

/// The header of a run packet is the count plus this.
pub const RUN_HEADER_OFFSET: usize = 126;

/// **Pixels encoded as runs** (the module's notes), handed to `put` a packet at a time: the header
/// byte, then the packet's pixels -- borrowed from `pixels` itself, never copied.
///
/// `pixels` is whole pixels, two bytes each; a stray byte at its end is left out. `put` answers an
/// `io::Result`, so a writer that fails stops the encoding at once: `?` hands the error straight
/// back. A caller that cannot fail -- build.rs pushing onto a `Vec` -- answers `Ok(())` each time.
pub fn encode(pixels: &[u8], put: &mut impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let count = pixels.len() / PIXEL_BYTES;
    // The pixel at `index`, as its two bytes. A closure that borrows `pixels`.
    let pixel = |index: usize| &pixels[index * PIXEL_BYTES..(index + 1) * PIXEL_BYTES];
    // The first pixel not yet sent: those from here to `index` wait for a literal packet.
    let mut waiting = 0;
    let mut index = 0;
    while index < count {
        // How many times the pixel at `index` repeats from there, up to a run packet's most.
        let mut run = 1;
        while index + run < count && run < LONGEST_RUN && pixel(index + run) == pixel(index) {
            run += 1;
        }
        // A guard clause: a pixel unlike the next waits for a literal packet -- sent now if the
        // waiting ones fill one.
        if run < 2 {
            index += 1;
            if index - waiting == LONGEST_LITERAL {
                put_literal(pixels, waiting, index, put)?;
                waiting = index;
            }
            continue;
        }
        // A run: the pixels waiting before it go first, then the run as one packet.
        if waiting < index {
            put_literal(pixels, waiting, index, put)?;
        }
        put(&[(run + RUN_HEADER_OFFSET) as u8])?;
        put(pixel(index))?;
        index += run;
        waiting = index;
    }
    if waiting < count {
        put_literal(pixels, waiting, count, put)?;
    }
    Ok(())
}

/// One literal packet: the pixels `first..past` of `pixels`, at most [`LONGEST_LITERAL`] of them,
/// which [`encode`] sees to.
fn put_literal(
    pixels: &[u8],
    first: usize,
    past: usize,
    put: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    put(&[(past - first - 1) as u8])?;
    put(&pixels[first * PIXEL_BYTES..past * PIXEL_BYTES])
}

/// **One packet, decoded**: what a band draws of it.
///
/// `Packet<'a>` borrows from the encoded bytes for as long as `'a`, the bytes' own lifetime: a
/// literal's pixels are not copied out but pointed at where they lie -- in flash, for the logo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packet<'a> {
    /// Pixels as they are, two bytes each: 1 to [`LONGEST_LITERAL`] of them.
    Literal(&'a [u8]),
    /// One pixel, `count` times over: 2 to [`LONGEST_RUN`].
    Run {
        count: usize,
        pixel: [u8; PIXEL_BYTES],
    },
}

impl Packet<'_> {
    /// How many pixels of the picture the packet stands for.
    pub fn pixels(&self) -> usize {
        match self {
            Packet::Literal(bytes) => bytes.len() / PIXEL_BYTES,
            Packet::Run { count, .. } => *count,
        }
    }
}

/// **The packets of encoded bytes, in order** ([`packets`]): an iterator, so a band takes them one
/// at a time and keeps nothing.
pub struct Packets<'a> {
    bytes: &'a [u8],
    /// Where the next packet's header is.
    next: usize,
}

/// **Every packet of `encoded`, in order.** It stops at a packet the bytes do not hold whole -- a
/// header with fewer pixels after it than it says -- rather than read past their end: bytes cut
/// short draw what they hold, and never panic on the board.
pub fn packets(encoded: &[u8]) -> Packets<'_> {
    Packets {
        bytes: encoded,
        next: 0,
    }
}

/// `Iterator` is what makes `for packet in packets(bytes)` work: its one required method, `next`,
/// answers the next item or `None` at the end, and every other iterator method comes with it.
impl<'a> Iterator for Packets<'a> {
    type Item = Packet<'a>;

    fn next(&mut self) -> Option<Packet<'a>> {
        // `get` answers `None` past the end, where indexing would panic: the end of the bytes.
        let header = *self.bytes.get(self.next)? as usize;
        let start = self.next + 1;
        // How many bytes of pixels follow the header: a literal's count, or a run's one pixel.
        let length = match header {
            0..=127 => (header + 1) * PIXEL_BYTES,
            _ => PIXEL_BYTES,
        };
        // A guard clause, by `?`: a packet cut short ends the packets.
        let pixels = self.bytes.get(start..start + length)?;
        self.next = start + length;
        let packet = match header {
            0..=127 => Packet::Literal(pixels),
            _ => Packet::Run {
                count: header - RUN_HEADER_OFFSET,
                pixel: [pixels[0], pixels[1]],
            },
        };
        Some(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `pixels` encoded into one `Vec`, as build.rs encodes the logo's rows.
    fn encoded(pixels: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let Ok(()) = encode(pixels, &mut |bytes: &[u8]| {
            out.extend_from_slice(bytes);
            Ok(())
        }) else {
            panic!("a Vec never fails");
        };
        out
    }

    /// The packets back to pixels, every one spelled out.
    fn decoded(encoded: &[u8]) -> Vec<u8> {
        let mut pixels = Vec::new();
        for packet in packets(encoded) {
            match packet {
                Packet::Literal(bytes) => pixels.extend_from_slice(bytes),
                Packet::Run { count, pixel } => {
                    for _ in 0..count {
                        pixels.extend_from_slice(&pixel);
                    }
                }
            }
        }
        pixels
    }

    /// Two runs and a literal between, read back as the table says: a run of three, one pixel
    /// alone, a run of two.
    #[test]
    fn the_table_reads_back() {
        let encoded = [129, 0xF8, 0x00, 0, 0x07, 0xE0, 128, 0x00, 0x1F];
        let mut read = Vec::new();
        for packet in packets(&encoded) {
            read.push(packet);
        }
        assert_eq!(
            read,
            vec![
                Packet::Run {
                    count: 3,
                    pixel: [0xF8, 0x00]
                },
                Packet::Literal(&[0x07, 0xE0]),
                Packet::Run {
                    count: 2,
                    pixel: [0x00, 0x1F]
                },
            ]
        );
    }

    /// **Whatever is encoded decodes to itself**: long runs of black, a stretch where no two
    /// neighbours agree, runs of two, a run longer than one packet holds, a literal longer than
    /// one packet holds -- and the empty row.
    #[test]
    fn every_row_decodes_to_itself() {
        let mut row = Vec::new();
        // 300 black: a run of 129, another, and one of 42.
        row.extend(std::iter::repeat_n(0u8, 300 * PIXEL_BYTES));
        // 200 pixels no two alike: a literal of 128, then one of 72.
        for index in 0..200u32 {
            row.extend_from_slice(&[index as u8, 7]);
        }
        // Pairs: each a run of two.
        for colour in [10u8, 20, 30] {
            row.extend_from_slice(&[colour; 4]);
        }
        // One pixel alone at the end.
        row.extend_from_slice(&[1, 2]);
        assert_eq!(decoded(&encoded(&row)), row);
        assert_eq!(decoded(&encoded(&[])), Vec::<u8>::new());
    }

    /// **Bytes cut short stop the packets, and never read past their end**: a literal that says
    /// two pixels and holds one, and a run with no pixel after its header.
    #[test]
    fn a_packet_cut_short_ends_the_packets() {
        let cut_literal = [1, 9, 9, 8];
        assert_eq!(packets(&cut_literal).count(), 0);
        let cut_run = [129, 0xF8, 0x00, 130];
        assert_eq!(
            packets(&cut_run).next(),
            Some(Packet::Run {
                count: 3,
                pixel: [0xF8, 0x00]
            })
        );
        assert_eq!(packets(&cut_run).count(), 1);
    }
}
