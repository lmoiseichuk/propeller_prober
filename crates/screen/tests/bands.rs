//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A screen drawn band by band is pixel for pixel the screen drawn whole.**
//!
//! The firmware never holds a frame: it draws fifteen bands of sixteen rows and sends each as it
//! is done. A mark cut wrongly at a band's edge -- a label skipped because its ink starts in the
//! band above, a rectangle clipped one row short -- would show on the glass as a seam, and on no
//! whole-frame render. So every screen the preview draws is drawn both ways here and compared.
//!
//! **Against a reference that shares nothing with the band.** A whole frame drawn through the
//! crate's own band would share any mistake in the band's clipping with the bands it is checked
//! against, so the reference is a plain frame of its own below, with only the one method
//! embedded-graphics requires. And besides the firmware's sixteen-row bands, every screen is drawn
//! one row at a time: every row's edge is then a band's edge.

mod screens;

use std::convert::Infallible;

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::{DrawTarget, OriginDimensions, Size};
use embedded_graphics::Pixel;
use screen::{render_band, BAND_PIXELS, BAND_ROWS, HEIGHT, WIDTH};

/// A whole frame's pixels.
const FRAME_PIXELS: usize = WIDTH as usize * HEIGHT as usize;

/// A colour no screen paints: what a band buffer starts as, so a pixel a band forgets shows.
const UNPAINTED: Rgb565 = Rgb565::new(31, 0, 31);

/// **The reference**: a whole frame with nothing but `draw_iter`. Every rectangle, every glyph
/// and every run reaches it pixel by pixel, through embedded-graphics' own defaults.
struct Frame {
    pixels: Vec<Rgb565>,
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

impl DrawTarget for Frame {
    type Color = Rgb565;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Infallible>
    where
        I: IntoIterator<Item = Pixel<Rgb565>>,
    {
        for Pixel(point, colour) in pixels {
            // A guard clause: off the screen.
            if point.x < 0 || point.y < 0 || point.x >= WIDTH as i32 || point.y >= HEIGHT as i32 {
                continue;
            }
            self.pixels[point.y as usize * WIDTH as usize + point.x as usize] = colour;
        }
        Ok(())
    }
}

/// **Every screen, in fifteen bands and in single rows, is the reference frame.**
#[test]
fn every_screen_in_bands_is_the_screen_drawn_whole() {
    let fixtures = screens::Fixtures::new();
    let pictures = screens::pictures(&fixtures);
    assert!(pictures.len() > 30, "{} screens", pictures.len());
    for picture in &pictures {
        let screen = &picture.screen;
        let mut reference = Frame {
            pixels: vec![UNPAINTED; FRAME_PIXELS],
        };
        let scene = screen::pages::scene(screen);
        scene.draw(&mut reference, &screen::scene::screen());

        // The firmware's bands, into one band buffer that is never cleared between them.
        let mut banded = Vec::with_capacity(FRAME_PIXELS);
        let mut band = vec![UNPAINTED; BAND_PIXELS];
        for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
            render_band(screen, first_row, &mut band);
            banded.extend_from_slice(&band);
        }
        assert!(
            banded == reference.pixels,
            "{}: the bands differ from the reference",
            picture.file
        );

        // One row at a time.
        let mut rows = Vec::with_capacity(FRAME_PIXELS);
        let mut row = vec![UNPAINTED; WIDTH as usize];
        for first_row in 0..HEIGHT {
            render_band(screen, first_row, &mut row);
            rows.extend_from_slice(&row);
        }
        assert!(
            rows == reference.pixels,
            "{}: the single rows differ from the reference",
            picture.file
        );

        // And nothing left unpainted.
        assert!(
            !reference.pixels.contains(&UNPAINTED),
            "{}: a pixel left unpainted",
            picture.file
        );
    }
}

/// **The band above 9 V is on every screen above 9 V, and on none below**: amber at the top-left
/// corner, and its words drawn.
#[test]
fn the_band_above_9_v_is_on_every_screen_above_it() {
    let fixtures = screens::Fixtures::new();
    for picture in screens::pictures(&fixtures) {
        let mut frame = vec![UNPAINTED; FRAME_PIXELS];
        render_band(&picture.screen, 0, &mut frame);
        let corner = frame[0];
        let banded = corner == screen::palette::AMBER;
        assert_eq!(banded, picture.screen.above_9v, "{}", picture.file);
        let scene = screen::pages::scene(&picture.screen);
        let mut words = false;
        for label in scene.labels() {
            if label.text() == screen::pages::alarm::TEXT {
                words = true;
            }
        }
        assert_eq!(words, picture.screen.above_9v, "{}", picture.file);
    }
}
