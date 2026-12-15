//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Every colour the screen uses**, in one place: black behind everything, white text, grey
//! captions, the amber band above 9 V, the red banner of a stop, the white block of a table's
//! marked row.
//!
//! **Written in 8-bit channels, stored as RGB565.** A colour is easier to read and to check as
//! the familiar 0-255 triple; [`rgb`] narrows it to the panel's five bits of red, six of green
//! and five of blue, rounding each channel to the nearest step exactly as embedded-graphics
//! converts an `Rgb888` (a test holds the two together). It is a `const fn`, so each colour below
//! is worked out by the compiler and costs nothing at run time.
//!
//! **Legible from a seat a metre away**: light on black throughout, the captions' grey kept light
//! enough to read at that distance, and colour never the only sign -- a missing part is an amber
//! block with dark text, not only an amber word (pages/idle.rs). Two blocks are dark on light by
//! design: that amber one, and the white block of the switches screen's marked row
//! (pages/switches.rs), each with black words.

use embedded_graphics::pixelcolor::Rgb565;

/// **A colour from 8-bit channels**, each narrowed to the nearest of the panel's steps:
/// `(channel x steps + 127) / 255`, where `steps` is 31 for red and blue and 63 for green.
///
/// `u16` for the products: 255 x 63 is 16,065, past a `u8` but well inside a `u16`. `as u16`
/// widens a `u8`, which cannot lose anything; the quotient is at most 63, so `as u8` keeps it.
/// (`u16::from` would say the same, but it is not callable in a `const fn`.)
pub const fn rgb(red: u8, green: u8, blue: u8) -> Rgb565 {
    let red = ((red as u16 * 31 + 127) / 255) as u8;
    let green = ((green as u16 * 63 + 127) / 255) as u8;
    let blue = ((blue as u16 * 31 + 127) / 255) as u8;
    Rgb565::new(red, green, blue)
}

/// Behind everything.
pub const BACKGROUND: Rgb565 = rgb(0, 0, 0);

/// Values and words: white.
pub const TEXT: Rgb565 = rgb(255, 255, 255);

/// **What a value is** -- "thrust", "setting" -- a light grey, set apart from the white values
/// but still easy to read across the bench.
pub const CAPTION: Rgb565 = rgb(176, 176, 176);

/// **The band above 9 V**, and a warning's colour: amber, as on the pages. Its text is
/// [`ON_AMBER`].
pub const AMBER: Rgb565 = rgb(255, 176, 0);

/// Text on amber: black reads best on it.
pub const ON_AMBER: Rgb565 = rgb(0, 0, 0);

/// **The stop's banner**: a red that white text stands on clearly (white on it is 5.9 : 1).
pub const RED: Rgb565 = rgb(204, 0, 0);

/// The empty part of a bar -- the progress, the watch's share of its band.
pub const TRACK: Rgb565 = rgb(64, 64, 64);

/// **A table's marked row**: a white block, the row the supply matches on the switches screen
/// (pages/switches.rs). Its words are [`ON_MARKED`].
pub const MARKED: Rgb565 = rgb(255, 255, 255);

/// Words on the marked row: black.
pub const ON_MARKED: Rgb565 = rgb(0, 0, 0);

/// A QR code's light modules and its quiet zone: a code is read as dark modules on light, and not
/// every reader takes the mirror image, so the codes are the largest white areas of any screen;
/// the switches screen's marked row ([`MARKED`]) is the only other.
pub const QR_LIGHT: Rgb565 = rgb(255, 255, 255);

/// A QR code's dark modules.
pub const QR_DARK: Rgb565 = rgb(0, 0, 0);

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_graphics::pixelcolor::Rgb888;

    /// **The narrowing is embedded-graphics' own**, for every value of every channel: so a colour
    /// written here is the colour an `Rgb888` of the same channels becomes.
    #[test]
    fn rgb_rounds_as_embedded_graphics_converts() {
        for value in 0..=255u8 {
            let ours = rgb(value, value, value);
            let theirs = Rgb565::from(Rgb888::new(value, value, value));
            assert_eq!(ours, theirs, "{value}");
        }
        assert_eq!(rgb(255, 255, 255), Rgb565::new(31, 63, 31));
        assert_eq!(rgb(0, 0, 0), Rgb565::new(0, 0, 0));
    }
}
