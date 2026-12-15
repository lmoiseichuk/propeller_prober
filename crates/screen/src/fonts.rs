//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The faces the screen draws with**, their measures, and drawing a line of text in one.
//!
//! ## ProFont, monospaced
//!
//! protocol.md names ProFont 0.7.0, a bitmap programming font for embedded-graphics, at seven
//! sizes. **Every glyph is one cell**, the same width whatever the letter, so a line's width is
//! its characters counted times the cell's advance -- exact, not an estimate: [`Face::width`].
//! A glyph's ink never leaves its cell, so a label inside its room by its cells is inside it by
//! its ink too. The faces used, by role ([`Face`]):
//!
//! | Face | Font | Cell | Capitals and digits | At a metre |
//! |---|---|---|---|---|
//! | [`Face::Small`] | ProFont 12 point | 7 x 15, advance 8 | 9 pixels | only where a long name leaves no room for a larger face |
//! | [`Face::Caption`] | ProFont 14 point | 10 x 17 | 11 pixels, 2.0 mm | captions, names, addresses |
//! | [`Face::Value`] | ProFont 18 point | 12 x 22 | 14 pixels, 2.5 mm | values |
//! | [`Face::Large`] | ProFont 24 point | 16 x 29 | 19 pixels, 3.4 mm | units, titles |
//! | [`Face::Huge`] | ProFont 24 point, doubled | 32 x 58 | 38 pixels, 6.8 mm | the voltage, the RPM |
//!
//! The panel's 2.8-inch diagonal over 320 x 240 pixels makes a pixel 0.18 mm: a capital of 11
//! pixels is 2 mm tall, about seven minutes of arc from a seat a metre away -- small print, but
//! print; 14 pixels and more read at a glance. On the screens read from a seat -- run, recording,
//! stopped, BOOT held, and the switches, read with a hand on the trigger -- nothing is set smaller
//! than [`Face::Caption`] (tests/labels.rs); 12 point
//! is the last resort for a name or an address too long for 14, and for a banner longer than any
//! stop's words.
//!
//! ## Doubled, for the large numbers
//!
//! ProFont's largest is 24 point. [`Face::Huge`] is that face with every pixel drawn as a 2 x 2
//! square (`Scaled`, below): blocky up close, and the largest, plainest figures from across the
//! bench.
//!
//! ## Measured from the font, never counted by eye
//!
//! Where a face's capitals start and where its digits end -- [`Face::cap_top`] and
//! [`Face::baseline`] -- are numbers read off the glyphs, kept here as constants for the layouts,
//! and `the_metrics_are_the_fonts_own` draws the glyphs and checks every one of them.

use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::{DrawTarget, OriginDimensions, Point, Size};
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::renderer::TextRenderer;
use embedded_graphics::text::Baseline;
use embedded_graphics::Pixel;
use profont::{PROFONT_12_POINT, PROFONT_14_POINT, PROFONT_18_POINT, PROFONT_24_POINT};

use crate::{HEIGHT, WIDTH};

/// Which face a label is set in, by its role on the screen.
///
/// An enum rather than passing `&MonoFont` around: the preview reports every label's face by name,
/// and a doubled face is a font *and* a scale. `Copy` because it is one byte, and
/// `PartialEq`/`Eq` so tests can compare it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// ProFont 12 point: a long network name or address, where 14 point has no room.
    Small,
    /// ProFont 14 point: what a value is -- "thrust" -- and names, addresses, the checks.
    Caption,
    /// ProFont 18 point: the values.
    Value,
    /// ProFont 24 point: units beside the large numbers, titles.
    Large,
    /// ProFont 24 point, every pixel doubled: the supply's voltage, the RPM.
    Huge,
}

impl Face {
    /// Every face, smallest first, for the preview's report and the tests.
    pub const ALL: [Face; 5] = [
        Face::Small,
        Face::Caption,
        Face::Value,
        Face::Large,
        Face::Huge,
    ];

    /// The ProFont size behind this face.
    ///
    /// `&'static MonoFont<'static>`: a reference to the font for the program's whole life. The
    /// fonts are `const`s in the profont crate, and the compiler puts a constant that is borrowed
    /// this way in the image once and points at it ("static promotion"); the glyphs themselves are
    /// `include_bytes!` data in flash.
    pub fn font(self) -> &'static MonoFont<'static> {
        match self {
            Face::Small => &PROFONT_12_POINT,
            Face::Caption => &PROFONT_14_POINT,
            Face::Value => &PROFONT_18_POINT,
            Face::Large | Face::Huge => &PROFONT_24_POINT,
        }
    }

    /// How many screen pixels each of the font's pixels becomes, across and down.
    pub fn scale(self) -> i32 {
        match self {
            Face::Huge => 2,
            Face::Small | Face::Caption | Face::Value | Face::Large => 1,
        }
    }

    /// The face's name, for the preview's report.
    pub fn name(self) -> &'static str {
        match self {
            Face::Small => "ProFont 12",
            Face::Caption => "ProFont 14",
            Face::Value => "ProFont 18",
            Face::Large => "ProFont 24",
            Face::Huge => "ProFont 24 x2",
        }
    }

    /// From one character's left edge to the next one's: the cell's width and the gap after it.
    pub fn advance(self) -> i32 {
        let font = self.font();
        (font.character_size.width + font.character_spacing) as i32 * self.scale()
    }

    /// The gap ProFont leaves after each character: one pixel at 12 point, none at the others.
    fn spacing(self) -> i32 {
        self.font().character_spacing as i32 * self.scale()
    }

    /// The cell's height: a line of this face, from the tallest accent to the deepest tail.
    pub fn height(self) -> i32 {
        self.font().character_size.height as i32 * self.scale()
    }

    /// **The first row under the digits and capitals**, counted from the cell's top: the row a
    /// line of text stands on. 12, 14, 18 and 24 for the four sizes, measured off the glyphs
    /// (`the_metrics_are_the_fonts_own`). Tails -- g, p, a comma -- reach below it.
    pub fn baseline(self) -> i32 {
        let rows = match self {
            Face::Small => 12,
            Face::Caption => 14,
            Face::Value => 18,
            Face::Large | Face::Huge => 24,
        };
        rows * self.scale()
    }

    /// **The top row of the capitals and digits**, counted from the cell's top: the cell's rows
    /// above it are blank but for accents, brackets and quotes.
    pub fn cap_top(self) -> i32 {
        let rows = match self {
            Face::Small | Face::Caption => 3,
            Face::Value => 4,
            Face::Large | Face::Huge => 5,
        };
        rows * self.scale()
    }

    /// How tall the capitals and digits stand, from [`Face::cap_top`] to [`Face::baseline`].
    pub fn cap_height(self) -> i32 {
        self.baseline() - self.cap_top()
    }

    /// **How far the tails reach below the baseline** -- g, p, y, a comma: the cell's rows under
    /// it, 3, 3, 4 and 5 for the four sizes. A line of this face needs `cap_height + descent` rows
    /// from its capitals' top to its tails' foot.
    pub fn descent(self) -> i32 {
        self.height() - self.baseline()
    }

    /// **The width of `text` in this face**: every character one cell, the gap after the last one
    /// left out. Exact for a monospaced face -- the text as drawn, character for character.
    ///
    /// `chars().count()` counts characters, not bytes: "°C" is two characters and three bytes.
    pub fn width(self, text: &str) -> i32 {
        let characters = text.chars().count() as i32;
        // A guard clause: nothing has no width, and no gap after it to leave out.
        if characters == 0 {
            return 0;
        }
        characters * self.advance() - self.spacing()
    }
}

/// **`text` as the faces draw it**: a control character -- a tab, a line feed -- replaced by `?`.
///
/// ProFont carries ASCII and Latin-1 -- the degree sign, the micro sign -- and draws `?` for
/// anything else by itself, one cell each, so the width stays right. A control character would be
/// drawn as `?` too, but this makes the label's text say so: what the preview reports is then
/// what the glass shows.
pub fn printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character.is_control() {
            true => out.push('?'),
            false => out.push(character),
        }
    }
    out
}

/// What [`fit`] ends a shortened text with: three full stops, since ProFont has no ellipsis.
pub const ELLIPSIS: &str = "...";

/// **`text`, shortened until it fits `width` pixels in `face`**, and ending in [`ELLIPSIS`] if
/// anything was cut, so a reader can tell. Spaces left at the end of the kept part go too:
/// "propeller ..." reads as a typing mistake beside "propeller...". A room too narrow for even the
/// ellipsis gets nothing.
pub fn fit(face: Face, text: &str, width: i32) -> String {
    // A guard clause: what fits whole is kept whole.
    if face.width(text) <= width {
        return text.to_owned();
    }
    let mut kept: Vec<char> = text.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        // `last()` looks at the final character without taking it; a `match` guard asks whether
        // it is a space.
        loop {
            match kept.last() {
                Some(character) if character.is_whitespace() => {
                    kept.pop();
                }
                _ => break,
            }
        }
        let mut candidate: String = kept.iter().collect();
        candidate.push_str(ELLIPSIS);
        if face.width(&candidate) <= width {
            return candidate;
        }
    }
    match face.width(ELLIPSIS) <= width {
        true => ELLIPSIS.to_owned(),
        false => String::new(),
    }
}

/// **Draw `text` in `face`, its cell's top-left at `top_left`, in `colour`**, onto `target`: only
/// the glyphs' lit pixels, so whatever is behind the text shows between its strokes.
///
/// `TextRenderer::draw_string` draws one line as it is -- unlike embedded-graphics' `Text`, it
/// does not break at a line feed -- and answers where the next character would go, which is not
/// needed here. `Baseline::Top` puts the cell's top at the position given.
///
/// `<D>` with its `where` clause is how Rust says "any type that implements this trait": the band
/// in the firmware, a whole frame in a test, a recorder of bounds ([`ink`]). The compiler builds a
/// copy of the function for each target type used, so the generic costs nothing at run time.
pub fn draw<D>(
    target: &mut D,
    face: Face,
    text: &str,
    top_left: Point,
    colour: Rgb565,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    let style = MonoTextStyle::new(face.font(), colour);
    let scale = face.scale();
    // A guard clause: at its own size a face draws straight onto the target.
    if scale == 1 {
        style.draw_string(text, top_left, Baseline::Top, target)?;
        return Ok(());
    }
    // Doubled: the text is drawn at its own size from (0, 0), and [`Scaled`] turns each of its
    // pixels into a square on the target, from `top_left`.
    let mut scaled = Scaled {
        target,
        origin: top_left,
        scale,
    };
    style.draw_string(text, Point::zero(), Baseline::Top, &mut scaled)?;
    Ok(())
}

/// **The rectangle the ink of `text` covers**, drawn in `face` from `top_left`, or `None` for text
/// with no ink -- empty, or spaces. Worked out by drawing the text into a `Bounds`, which keeps
/// nothing but the extremes: what the preview and the tests compare with a label's room.
pub fn ink(face: Face, text: &str, top_left: Point) -> Option<Rectangle> {
    let mut bounds = Bounds::default();
    // `Bounds` cannot fail: its error type has no values, so this pattern needs no other arm.
    let Ok(()) = draw(&mut bounds, face, text, top_left, Rgb565::new(31, 63, 31));
    bounds.rectangle()
}

/// **A draw target that makes every pixel drawn on it a square** of `scale` pixels on the target
/// it wraps, from `origin`: what doubles a face ([`Face::Huge`]).
///
/// It holds the target it wraps by a mutable borrow, `&'target mut D`, for as long as the text is
/// drawn -- the lifetime `'target` names that -- and hands every pixel on to it.
struct Scaled<'target, D> {
    target: &'target mut D,
    origin: Point,
    scale: i32,
}

/// Its size, which a draw target must report: the screen's, more than any text drawn on it needs.
/// The text's own drawing never asks; the target it wraps does its own clipping.
impl<D> OriginDimensions for Scaled<'_, D> {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

impl<D> DrawTarget for Scaled<'_, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    type Color = Rgb565;
    // The target's own error, passed straight up: `D::Error` is whatever error type `D` has.
    type Error = D::Error;

    /// Each pixel becomes a `scale` x `scale` square: one `fill_solid`, which a band cuts to its
    /// rows before touching a pixel.
    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), D::Error>
    where
        I: IntoIterator<Item = Pixel<Rgb565>>,
    {
        let side = self.scale as u32;
        for Pixel(point, colour) in pixels {
            let corner = Point::new(
                self.origin.x + point.x * self.scale,
                self.origin.y + point.y * self.scale,
            );
            self.target
                .fill_solid(&Rectangle::new(corner, Size::new(side, side)), colour)?;
        }
        Ok(())
    }
}

/// **A draw target that remembers only where it was drawn on**: the smallest rectangle round every
/// pixel and filled rectangle it was given. `Default` makes an empty one: `None` for both corners.
#[derive(Default)]
struct Bounds {
    /// The top-left-most and bottom-right-most points drawn, inclusive.
    least: Option<Point>,
    most: Option<Point>,
}

impl Bounds {
    /// Take in one point.
    fn add(&mut self, point: Point) {
        // `match` on the pair: the first point sets both corners, each later one widens them.
        match (self.least, self.most) {
            (Some(least), Some(most)) => {
                self.least = Some(Point::new(least.x.min(point.x), least.y.min(point.y)));
                self.most = Some(Point::new(most.x.max(point.x), most.y.max(point.y)));
            }
            _ => {
                self.least = Some(point);
                self.most = Some(point);
            }
        }
    }

    /// The rectangle from the least corner to the most, both included.
    fn rectangle(&self) -> Option<Rectangle> {
        match (self.least, self.most) {
            (Some(least), Some(most)) => Some(Rectangle::with_corners(least, most)),
            _ => None,
        }
    }
}

impl OriginDimensions for Bounds {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

impl DrawTarget for Bounds {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Rgb565>>,
    {
        for Pixel(point, _) in pixels {
            self.add(point);
        }
        Ok(())
    }

    /// A filled rectangle -- a doubled pixel -- adds its two corners, unless it is empty.
    fn fill_solid(&mut self, area: &Rectangle, _colour: Rgb565) -> Result<(), Self::Error> {
        // `bottom_right` is `None` for a rectangle of no size: nothing drawn, nothing added.
        if let Some(corner) = area.bottom_right() {
            self.add(area.top_left);
            self.add(corner);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The constants are the glyphs' own**: for every face, the digits and capitals drawn one
    /// at a time start on [`Face::cap_top`] and end on the row above [`Face::baseline`] -- every
    /// one of them, not only the extremes -- and every glyph, accents and tails included, stays
    /// inside its cell.
    #[test]
    fn the_metrics_are_the_fonts_own() {
        for face in Face::ALL {
            let mut standing = String::from("0123456789");
            standing.push_str("ABCDEFGHIJKLMNOPRSTUVWXYZ");
            for character in standing.chars() {
                let text = character.to_string();
                let drawn = ink(face, &text, Point::zero()).expect("a glyph with ink");
                let bottom = drawn.top_left.y + drawn.size.height as i32;
                assert_eq!(
                    drawn.top_left.y,
                    face.cap_top(),
                    "{character} in {}",
                    face.name()
                );
                assert_eq!(bottom, face.baseline(), "{character} in {}", face.name());
            }
            // Every printable character of ASCII and Latin-1 inside its cell.
            let cell = Rectangle::new(
                Point::zero(),
                Size::new(face.advance() as u32, face.height() as u32),
            );
            for code in (0x21u32..=0x7E).chain(0xA1..=0xFF) {
                let Some(character) = char::from_u32(code) else {
                    continue;
                };
                let text = character.to_string();
                let Some(drawn) = ink(face, &text, Point::zero()) else {
                    continue;
                };
                assert_eq!(
                    drawn.intersection(&cell),
                    drawn,
                    "{code:#04X} in {}",
                    face.name()
                );
            }
        }
    }

    /// **The width is the cells**: ProFont 12 point leaves a pixel after each character but the
    /// last; the others none; the doubled face is twice its face.
    #[test]
    fn a_width_is_its_characters_cells() {
        assert_eq!(Face::Small.width("abc"), 3 * 8 - 1);
        assert_eq!(Face::Caption.width("abc"), 30);
        assert_eq!(Face::Value.width("abc"), 36);
        assert_eq!(Face::Large.width("abc"), 48);
        assert_eq!(Face::Huge.width("abc"), 96);
        assert_eq!(Face::Caption.width(""), 0);
        // Characters, not bytes: the degree sign is two bytes and one cell.
        assert_eq!(Face::Value.width("27 °C"), 5 * 12);
        // And the ink stays inside the width: the last glyph's right edge is the width's.
        let drawn = ink(Face::Huge, "88", Point::zero()).expect("ink");
        assert!(drawn.size.width as i32 <= Face::Huge.width("88"));
    }

    /// **Doubled is every pixel a square**: the doubled face's ink is the face's own, twice the
    /// size, from the same corner.
    #[test]
    fn doubled_is_twice_the_face() {
        let single = ink(Face::Large, "13,002", Point::zero()).expect("ink");
        let double = ink(Face::Huge, "13,002", Point::new(5, 7)).expect("ink");
        assert_eq!(
            double.top_left,
            Point::new(5 + 2 * single.top_left.x, 7 + 2 * single.top_left.y)
        );
        assert_eq!(
            double.size,
            Size::new(2 * single.size.width, 2 * single.size.height)
        );
    }

    /// **A cut ends in the ellipsis and fits**, keeps as much as fits, and drops a space before
    /// the ellipsis.
    #[test]
    fn fit_cuts_to_the_room_and_says_so() {
        assert_eq!(fit(Face::Caption, "propeller", 90), "propeller");
        assert_eq!(fit(Face::Caption, "propeller", 89), "prope...");
        assert_eq!(fit(Face::Caption, "two words", 70), "two...");
        assert_eq!(fit(Face::Caption, "propeller", 30), "...");
        assert_eq!(fit(Face::Caption, "propeller", 29), "");
        for room in 0..120 {
            let cut = fit(Face::Small, "a network named at length", room);
            assert!(Face::Small.width(&cut) <= room, "{room}: {cut}");
        }
    }

    #[test]
    fn control_characters_are_shown_as_question_marks() {
        assert_eq!(printable("tab\there"), "tab?here");
        assert_eq!(printable("27 °C"), "27 °C");
    }
}
