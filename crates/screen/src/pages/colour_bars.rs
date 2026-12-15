//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The colour bars of `screen test`**, for bring-up (protocol.md, "Commands"): red, green, blue,
//! white and black from the left, each a fifth of the screen, for 5 s -- the firmware keeps the
//! time. Swapped red and blue are the panel's colour order set the wrong way, white shown black an
//! inversion; a bar missing or striped is a data line.
//!
//! **Not one of the eight screens**: no band above 9 V over it, and not a [`crate::Page`], so the
//! interface the firmware is written against keeps its shape. [`crate::render_colour_bars`] draws
//! it a band at a time like every screen.
//!
//! **Pure colours**, each channel full or nothing: red is RGB565's top five bits alone, blue its
//! bottom five, so a panel that swaps them shows blue at the left and red third, unmistakably.

use embedded_graphics::pixelcolor::{Rgb565, RgbColor};

use crate::scene::{rectangle, Scene};
use crate::{HEIGHT, WIDTH};

/// The bars, from the left.
pub const BARS: [Rgb565; 5] = [
    Rgb565::RED,
    Rgb565::GREEN,
    Rgb565::BLUE,
    Rgb565::WHITE,
    Rgb565::BLACK,
];

/// **The five bars side by side**, each 64 pixels wide and the screen's height.
pub fn scene() -> Scene<'static> {
    let mut scene = Scene::new();
    let width = WIDTH as i32 / BARS.len() as i32;
    for (index, colour) in BARS.iter().enumerate() {
        let left = index as i32 * width;
        scene.fill(rectangle(left, 0, width, HEIGHT as i32), *colour);
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render_colour_bars, BAND_PIXELS, BAND_ROWS};

    /// **Each bar's colour across its fifth, top to bottom**, and the bands are the bars drawn
    /// whole.
    #[test]
    fn five_pure_bars_from_the_left() {
        let mut banded = Vec::new();
        let mut band = vec![Rgb565::new(1, 2, 3); BAND_PIXELS];
        for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
            render_colour_bars(first_row, &mut band);
            banded.extend_from_slice(&band);
        }
        let mut whole = vec![Rgb565::new(3, 2, 1); WIDTH as usize * HEIGHT as usize];
        render_colour_bars(0, &mut whole);
        assert!(banded == whole, "the bands differ from the whole");
        for y in [0, 120, 239] {
            for (index, colour) in BARS.iter().enumerate() {
                for x in [index * 64, index * 64 + 63] {
                    assert_eq!(whole[y * WIDTH as usize + x], *colour, "({x}, {y})");
                }
            }
        }
        // Red is the top five bits, blue the bottom five: the two a swapped colour order trades.
        assert_eq!(Rgb565::RED, Rgb565::new(31, 0, 0));
        assert_eq!(Rgb565::BLUE, Rgb565::new(0, 0, 31));
    }
}
