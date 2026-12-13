//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **One band of the screen**: some whole rows of 320 RGB565 pixels in a buffer the caller owns,
//! drawn into with embedded-graphics.
//!
//! **Where it comes from.** color_point's `crates/screen/src/band.rs`, made for this panel: 320 x
//! 240 rather than 480 x 480, and its pixels embedded-graphics' `Rgb565` values rather than three
//! bytes each, the type the firmware's band buffer holds.
//!
//! **The scene draws in screen coordinates.** The band knows which rows it covers and reports
//! the whole screen as its size, so drawing code lays itself out exactly as it would on a
//! full-screen buffer and never needs to know that bands exist. A pixel above or below the band is
//! dropped, and a filled rectangle is cut down to the band before a single pixel is touched -- see
//! `fill_solid`, which is the reason this is its own type rather than embedded-graphics'
//! `Framebuffer`.

use core::convert::Infallible;

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::{DrawTarget, OriginDimensions, Point, Size};
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::Pixel;

use crate::{HEIGHT, WIDTH};

/// Some whole rows of the screen, and which rows they are.
///
/// `Band<'a>` borrows its pixels: `'a` is a *lifetime*, the compiler's name for "as long as the
/// buffer it points into". The compiler refuses any code that would keep a band after its buffer
/// is gone, or touch the buffer while a band still holds it.
pub struct Band<'a> {
    /// The pixels, row by row from the top-left.
    pixels: &'a mut [Rgb565],
    /// The screen row the band's first row lands on.
    top: i32,
    /// How many whole rows `pixels` holds.
    rows: i32,
}

impl<'a> Band<'a> {
    /// A band over `pixels`, standing for the screen's rows from `top` down.
    ///
    /// **As many rows as `pixels` holds whole**: the firmware's band holds 16, a whole frame's
    /// 76,800 pixels hold 240. Pixels after the last whole row, if any, are never touched. The
    /// pixels are left as they are; the scene paints its own background (scene.rs).
    pub fn new(pixels: &'a mut [Rgb565], top: u32) -> Band<'a> {
        let rows = (pixels.len() / WIDTH as usize) as i32;
        Band {
            pixels,
            top: top as i32,
            rows,
        }
    }

    /// The rows of the screen this band covers, full width -- rows past the screen's foot
    /// included, if a buffer reaches there.
    pub fn area(&self) -> Rectangle {
        Rectangle::new(
            Point::new(0, self.top),
            Size::new(WIDTH, self.rows.max(0) as u32),
        )
    }

    /// Where pixel (`x`, `y`) of the *screen* lives in `pixels`, or `None` if it is not in this
    /// band.
    ///
    /// Guard clauses, one per edge: each `return None` handles one way of missing, so the
    /// arithmetic at the bottom only ever sees a pixel that is really here. `as usize` cannot
    /// misbehave on the values that reach it, because the guards have ruled out the negative ones.
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || x >= WIDTH as i32 {
            return None;
        }
        let row = y - self.top;
        if row < 0 || row >= self.rows {
            return None;
        }
        Some(row as usize * WIDTH as usize + x as usize)
    }
}

/// `OriginDimensions` is how a draw target reports its size, with its top-left at (0, 0).
/// Implementing it gives `Band` the `bounding_box()` every `DrawTarget` must have -- and it is
/// **the whole screen, not the band**, so a scene that centres a word on `bounding_box()` centres
/// it on the screen.
///
/// `impl OriginDimensions for Band<'_>`: `'_` lets the compiler name the lifetime itself; the
/// method does not care which it is.
impl OriginDimensions for Band<'_> {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

/// What makes the band something embedded-graphics can draw on.
///
/// `DrawTarget` has one required method, `draw_iter`; the others have default bodies written in
/// terms of it. `fill_solid` is overridden below because its default is far too slow for bands.
impl DrawTarget for Band<'_> {
    type Color = Rgb565;

    /// Drawing into RAM cannot fail. `Infallible` is a type with no values at all, so a
    /// `Result<(), Infallible>` can only ever be `Ok` -- and the compiler knows it, which lets a
    /// caller write `let Ok(()) = ...;` with no error branch to invent.
    type Error = Infallible;

    /// Set each pixel that falls in this band; drop the rest. Text and circles arrive here, one
    /// pixel at a time.
    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Infallible>
    where
        I: IntoIterator<Item = Pixel<Rgb565>>,
    {
        // `Pixel(point, colour)` in the `for` destructures each item: a `Pixel` is a tuple
        // struct of a position and a colour.
        for Pixel(point, colour) in pixels {
            // A guard clause: a pixel outside the band goes no further, and `continue` moves on.
            let index = match self.index(point.x, point.y) {
                Some(index) => index,
                None => continue,
            };
            self.pixels[index] = colour;
        }
        Ok(())
    }

    /// Fill a rectangle with one colour -- **cut to the band first**.
    ///
    /// The default `fill_solid` hands every point of the rectangle to `draw_iter`, inside the band
    /// or not: a full-screen background would cost 76,800 points per band, fifteen times over,
    /// for 5,120 pixels kept each time. Here the rectangle is intersected with the band and only
    /// what remains is written, row by row. `clear` comes through here too: its default fills
    /// `bounding_box()`.
    fn fill_solid(&mut self, area: &Rectangle, colour: Rgb565) -> Result<(), Infallible> {
        // Also cuts it to the screen's width, since the band is full width.
        let visible = area.intersection(&self.area());
        // A guard clause: nothing of the rectangle is in this band.
        if visible.is_zero_sized() {
            return Ok(());
        }
        let left = visible.top_left.x;
        let width = visible.size.width as usize;
        // `rows()` is the rectangle's y as a range. A row's pixels lie side by side, so a row is
        // found once and then filled as one slice: `fill` writes the colour into every element.
        for y in visible.rows() {
            // `None` cannot happen after the intersection; skipping it keeps a mistake from ever
            // being a panic.
            let start = match self.index(left, y) {
                Some(start) => start,
                None => continue,
            };
            self.pixels[start..start + width].fill(colour);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BAND_PIXELS;

    const WHITE: Rgb565 = Rgb565::new(31, 63, 31);
    const RED: Rgb565 = Rgb565::new(31, 0, 0);
    const BLACK: Rgb565 = Rgb565::new(0, 0, 0);

    /// How many pixels of `pixels` are `wanted`.
    fn count(pixels: &[Rgb565], wanted: Rgb565) -> usize {
        let mut found = 0;
        for pixel in pixels {
            if *pixel == wanted {
                found += 1;
            }
        }
        found
    }

    #[test]
    fn a_band_holds_its_rows_and_reports_the_whole_screen() {
        let mut pixels = [BLACK; BAND_PIXELS];
        let band = Band::new(&mut pixels, 32);
        assert_eq!(band.area().top_left, Point::new(0, 32));
        assert_eq!(band.area().size, Size::new(320, 16));
        assert_eq!(band.size(), Size::new(320, 240));
    }

    #[test]
    fn pixels_outside_the_band_are_dropped() {
        let mut pixels = [BLACK; BAND_PIXELS];
        let mut band = Band::new(&mut pixels, 16);
        let drawn = [
            Pixel(Point::new(5, 15), WHITE),   // the row above
            Pixel(Point::new(5, 16), WHITE),   // the first row
            Pixel(Point::new(319, 31), WHITE), // the last pixel
            Pixel(Point::new(5, 32), WHITE),   // the row below
            Pixel(Point::new(-1, 20), WHITE),  // left of the screen
            Pixel(Point::new(320, 20), WHITE), // right of the screen
        ];
        let Ok(()) = band.draw_iter(drawn);
        assert_eq!(count(&pixels, WHITE), 2, "two pixels kept");
        assert_eq!(pixels[5], WHITE);
        assert_eq!(pixels[15 * 320 + 319], WHITE);
    }

    #[test]
    fn a_rectangle_is_cut_to_the_band() {
        let mut pixels = [BLACK; BAND_PIXELS];
        let mut band = Band::new(&mut pixels, 16);
        // Rows 10 to 19, columns 310 to 329: only rows 16-19 and columns 310-319 are in the band.
        let area = Rectangle::new(Point::new(310, 10), Size::new(20, 10));
        let Ok(()) = band.fill_solid(&area, RED);
        assert_eq!(count(&pixels, RED), 4 * 10);
        assert_eq!(pixels[310], RED);
        assert_eq!(pixels[3 * 320 + 319], RED);
        assert_eq!(pixels[309], BLACK);
        assert_eq!(pixels[4 * 320 + 310], BLACK);
    }

    #[test]
    fn pixels_after_the_last_whole_row_are_never_touched() {
        // One whole row and three stray pixels: more than none, less than a row.
        let mut pixels = vec![BLACK; 320 + 3];
        let mut band = Band::new(&mut pixels, 0);
        assert_eq!(band.area().size.height, 1);
        let Ok(()) = band.clear(WHITE);
        assert_eq!(count(&pixels[..320], WHITE), 320);
        assert_eq!(&pixels[320..], &[BLACK; 3]);
    }
}
