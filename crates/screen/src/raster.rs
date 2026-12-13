//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A picture with transparency, made into the panel's pixels**: each pixel's alpha laid onto
//! the screen's black ([`over_black`]), narrowed to RGB565 ([`to_rgb565`]), and each row encoded
//! as runs on its own ([`convert`]), with where every row starts -- what build.rs makes of the
//! logo, `assets/logo.png`, while the crate is built, and what the start screen draws
//! (pages/start.rs).
//!
//! **Why flattened here, onto black, and not blended on the board.** The logo stands on the
//! screen's black and nothing else, so its soft edge -- where alpha falls from 255 to 0 across a
//! pixel or two, the picture having been drawn large and averaged down (assets/readme.md) -- has
//! one right answer, worked out once on the computer doing the build: the board copies pixels and
//! blends nothing. A pixel with no alpha becomes black, and black is a run: the transparent
//! margin round the cat costs a few packets a row, not two bytes a pixel.
//!
//! **Why each row on its own.** A band draws sixteen rows of the screen, and must find the logo's
//! rows in it without decoding the rows above: so no packet runs from one row into the next, and
//! the row starts say where each row's packets begin.
//!
//! **Where it comes from**: color_point's `crates/screen/src/raster.rs`, with the narrowing to
//! RGB565 added, since this panel takes two bytes a pixel.
//!
//! **Shared with build.rs** by `#[path]`: the conversion the board's pixels come from is this
//! file, and the crate's tests run it on pictures whose answer is known. It reaches only
//! [`crate::runs`], which build.rs compiles beside it.

use crate::runs::{self, PIXEL_BYTES};

/// Bytes an RGBA pixel takes: red, green, blue and alpha, eight bits each -- a PNG's 8-bit RGBA.
pub const RGBA_BYTES: usize = 4;

/// **One pixel of colour `red`, `green`, `blue` and opacity `alpha`, laid on black**: each channel
/// times alpha over 255, rounded to the nearest -- `(channel x alpha + 127) / 255` in whole
/// numbers, which is that exactly. Alpha 255 keeps the colour, alpha 0 is black.
///
/// Straight alpha, as a PNG stores it: the colour is the pixel's own, and alpha says how much of
/// it covers what lies behind. Behind it here is black, which adds nothing, so the blend is the
/// one product. `u16` for the product: 255 x 255 is 65,025, inside a `u16`'s 65,535.
pub fn over_black(red: u8, green: u8, blue: u8, alpha: u8) -> [u8; 3] {
    let blend = |channel: u8| ((u16::from(channel) * u16::from(alpha) + 127) / 255) as u8;
    [blend(red), blend(green), blend(blue)]
}

/// **An 8-bit colour as the panel's two bytes**: red to five bits, green to six, blue to five,
/// each rounded to the nearest step -- `(channel x steps + 127) / 255`, as embedded-graphics
/// narrows an `Rgb888` and palette.rs a colour -- packed `RRRRRGGG GGGBBBBB`, the high byte
/// first, as the ILI9341 takes a pixel.
pub fn to_rgb565(colour: [u8; 3]) -> [u8; PIXEL_BYTES] {
    let narrow = |channel: u8, steps: u16| (u16::from(channel) * steps + 127) / 255;
    let red = narrow(colour[0], 31);
    let green = narrow(colour[1], 63);
    let blue = narrow(colour[2], 31);
    let packed = (red << 11) | (green << 5) | blue;
    packed.to_be_bytes()
}

/// **A picture converted**: its size, its rows as runs end to end, and where each row starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// Pixels across and down.
    pub width: usize,
    pub height: usize,
    /// Every row's packets, the top row's first ([`crate::runs`]): each row exactly `width`
    /// pixels, and no packet running into the next row.
    pub packets: Vec<u8>,
    /// **Where each row's packets start in `packets`**, and one more, `packets.len()`, where the
    /// last row's end: `height + 1` numbers, row `r`'s packets `row_starts[r]..row_starts[r + 1]`.
    pub row_starts: Vec<u32>,
}

/// **`rgba`, `width` x `height` pixels of 8-bit RGBA -- four bytes a pixel, the top row first --
/// laid onto black, narrowed to RGB565 and encoded row by row** (the module's notes). A picture
/// given fewer bytes than its size says is converted as far as its bytes go, the missing rows
/// empty -- never a panic; tests/start.rs counts every row's pixels, so an empty row stops a
/// test, never the board.
pub fn convert(rgba: &[u8], width: usize, height: usize) -> Converted {
    let mut packets = Vec::new();
    let mut row_starts = Vec::with_capacity(height + 1);
    // One row of the picture as the panel's bytes, made again for each row: the input to the
    // encoder, which borrows it.
    let mut row = Vec::with_capacity(width * PIXEL_BYTES);
    for y in 0..height {
        row_starts.push(packets.len() as u32);
        row.clear();
        let start = y * width * RGBA_BYTES;
        // `get` answers `None` for a range past the end, where slicing would panic: a short
        // picture's missing rows stay empty.
        let Some(source) = rgba.get(start..start + width * RGBA_BYTES) else {
            continue;
        };
        // `chunks_exact(4)` hands out the row's pixels four bytes at a time.
        for pixel in source.chunks_exact(RGBA_BYTES) {
            let flat = over_black(pixel[0], pixel[1], pixel[2], pixel[3]);
            row.extend_from_slice(&to_rgb565(flat));
        }
        // Pushing onto a `Vec` cannot fail, so the closure always answers `Ok`; the `let Ok`
        // pattern says so to the compiler.
        let Ok(()) = runs::encode(&row, &mut |bytes: &[u8]| {
            packets.extend_from_slice(bytes);
            Ok(())
        }) else {
            panic!("pushing onto a Vec never fails");
        };
    }
    row_starts.push(packets.len() as u32);
    Converted {
        width,
        height,
        packets,
        row_starts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runs::Packet;

    /// Opaque keeps the colour, transparent is black, and half way is half, rounded to the
    /// nearest: 255 x 128 / 255 is 128, 200 x 128 / 255 is 100.39, so 100.
    #[test]
    fn alpha_lays_the_colour_on_black() {
        assert_eq!(over_black(233, 138, 53, 255), [233, 138, 53]);
        assert_eq!(over_black(233, 138, 53, 0), [0, 0, 0]);
        assert_eq!(over_black(255, 200, 1, 128), [128, 100, 1]);
        for channel in 0..=255u16 {
            for alpha in 0..=255u16 {
                let flat = over_black(channel as u8, 0, 0, alpha as u8)[0] as f32;
                let exact = channel as f32 * alpha as f32 / 255.0;
                assert!((flat - exact).abs() <= 0.5, "{channel} at {alpha}: {flat}");
            }
        }
    }

    /// **The two bytes are embedded-graphics' own `Rgb565`** of the same colour, high byte first,
    /// for every value of every channel.
    #[test]
    fn a_colour_narrows_as_embedded_graphics_narrows_it() {
        use embedded_graphics::pixelcolor::raw::{RawData, RawU16};
        use embedded_graphics::pixelcolor::{Rgb565, Rgb888};
        for value in 0..=255u8 {
            for colour in [
                [value, 0, 0],
                [0, value, 0],
                [0, 0, value],
                [value, value, value],
            ] {
                let theirs = Rgb565::from(Rgb888::new(colour[0], colour[1], colour[2]));
                let raw: RawU16 = theirs.into();
                assert_eq!(
                    to_rgb565(colour),
                    raw.into_inner().to_be_bytes(),
                    "{colour:?}"
                );
            }
        }
        assert_eq!(to_rgb565([255, 0, 0]), [0xF8, 0x00]);
        assert_eq!(to_rgb565([0, 255, 0]), [0x07, 0xE0]);
        assert_eq!(to_rgb565([0, 0, 255]), [0x00, 0x1F]);
    }

    /// **A small picture, each row on its own**: two rows of three -- a transparent pixel and two
    /// opaque reds, then three opaque blues -- become a black pixel, a run of two reds, and a run
    /// of three blues, the second row's packets starting where the first row's end.
    #[test]
    fn rows_are_runs_each_on_its_own() {
        let transparent = [9, 9, 9, 0];
        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        let rgba = [transparent, red, red, blue, blue, blue].concat();
        let converted = convert(&rgba, 3, 2);
        assert_eq!(converted.row_starts, vec![0, 6, 9]);
        assert_eq!(
            converted.packets,
            vec![0, 0x00, 0x00, 128, 0xF8, 0x00, 129, 0x00, 0x1F]
        );
        for row in 0..2 {
            let start = converted.row_starts[row] as usize;
            let end = converted.row_starts[row + 1] as usize;
            let mut pixels = 0;
            for packet in runs::packets(&converted.packets[start..end]) {
                pixels += Packet::pixels(&packet);
            }
            assert_eq!(pixels, 3, "row {row}");
        }
    }

    /// **A picture given fewer bytes than its size** keeps its missing rows empty -- they start and
    /// end at the same place -- and does not panic.
    #[test]
    fn a_short_picture_leaves_its_missing_rows_empty() {
        let one_row = [255u8, 255, 255, 255].repeat(2);
        let converted = convert(&one_row, 2, 3);
        assert_eq!(converted.row_starts, vec![0, 3, 3, 3]);
    }
}
