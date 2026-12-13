//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A screen as a list of marks** -- filled rectangles, labels, a QR code's modules, a picture
//! kept as runs, a dot -- laid out by a page (pages/) and drawn into a band.
//!
//! **Laid out, then drawn.** A page works out where everything goes -- which face a name fits
//! in, where a line breaks -- and writes the answer down as a [`Scene`]; drawing then only paints.
//! `render_band` lays the screen out again for each band it is asked for, a few dozen marks, which
//! costs far less than the band's pixels. The preview reads the same scene's labels to report
//! their widths, so what it measures is exactly what is drawn.
//!
//! **Band by band.** A mark that does not meet the band's rows is skipped before any pixel is
//! worked out, and a rectangle is cut to the rows before it is filled, so a band costs what is in
//! it, not the whole screen. A label that meets the band is drawn whole through a clip, which drops
//! its pixels outside. The pixels that land are exactly the ones a whole-frame render puts there;
//! tests/bands.rs and the preview check that pixel for pixel.
//!
//! The shape follows color_point's `crates/screen/src/scene.rs`: its `Label` that knows its room,
//! its marks, its picture kept as runs and unpacked as it is copied -- trimmed to what these seven
//! screens draw.

use std::fmt;

use embedded_graphics::pixelcolor::raw::RawU16;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::{DrawTarget, DrawTargetExt, Point, Primitive, Size};
use embedded_graphics::primitives::{Circle, PrimitiveStyle, Rectangle};
use embedded_graphics::{Drawable, Pixel};

use crate::fonts::{self, Face};
use crate::palette;
use crate::qr::QrGrid;
use crate::{HEIGHT, WIDTH};

/// Where a label's anchor sits along its width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// **One line of text, and the room it must stay inside.**
///
/// The fields are private and the label is made once: its cell is worked out when it is made and
/// kept. A public `text` that anyone could change would leave the kept cell wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// What is drawn: [`fonts::printable`], and cut to its room if it was.
    text: String,
    /// What was wanted, before any cut: the preview shows what a long name lost.
    wanted: String,
    face: Face,
    /// The top-left of the text's first cell.
    top_left: Point,
    /// The room the label must stay inside, its background included.
    room: Rectangle,
    colour: Rgb565,
    /// A block of colour behind the text, [`CHIP_PADDING`] wider than it each side: a missing
    /// part's word (pages/idle.rs).
    background: Option<Rgb565>,
}

/// How far a label's background reaches beyond its text, left and right, in pixels: a word on a
/// block of colour needs a little colour round it to read as a block.
pub const CHIP_PADDING: i32 = 3;

impl Label {
    /// **A label drawing `text` in `face` on the baseline `baseline`** ([`Face::baseline`]): its
    /// left end, centre or right end at `x` as `align` says, meant to stay inside `room`.
    pub fn new(
        text: &str,
        face: Face,
        x: i32,
        baseline: i32,
        align: Align,
        room: Rectangle,
        colour: Rgb565,
    ) -> Label {
        let text = fonts::printable(text);
        let width = face.width(&text);
        let left = match align {
            Align::Left => x,
            Align::Centre => x - width / 2,
            Align::Right => x - width,
        };
        Label {
            wanted: text.clone(),
            text,
            face,
            top_left: Point::new(left, baseline - face.baseline()),
            room,
            colour,
            background: None,
        }
    }

    /// The same label, recording that it was cut from `wanted` -- so the preview can show what a
    /// long name lost.
    ///
    /// Taking `self` by value and handing it back is the "builder" idiom:
    /// `Label::new(...).cut_from(whole)` reads left to right with no temporary name.
    pub fn cut_from(mut self, wanted: &str) -> Label {
        self.wanted = fonts::printable(wanted);
        self
    }

    /// The same label on a block of `colour`: its cell, [`CHIP_PADDING`] wider each side.
    pub fn on(mut self, colour: Rgb565) -> Label {
        self.background = Some(colour);
        self
    }

    /// What is drawn.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What was wanted, before any cut.
    pub fn wanted(&self) -> &str {
        &self.wanted
    }

    pub fn face(&self) -> Face {
        self.face
    }

    /// The colour its text is drawn in.
    pub fn colour(&self) -> Rgb565 {
        self.colour
    }

    /// The colour of the block behind it, if it has one.
    pub fn background(&self) -> Option<Rgb565> {
        self.background
    }

    /// The room it must stay inside.
    pub fn room(&self) -> Rectangle {
        self.room
    }

    /// Its width as set, in pixels: every character's cell ([`Face::width`]).
    pub fn width(&self) -> i32 {
        self.face.width(&self.text)
    }

    /// The rectangle of its cells: the line as set, from the cell's top to its foot.
    pub fn cells(&self) -> Rectangle {
        rectangle(
            self.top_left.x,
            self.top_left.y,
            self.width(),
            self.face.height(),
        )
    }

    /// The block behind it, if it has one: its cells, [`CHIP_PADDING`] wider each side.
    pub fn block(&self) -> Option<Rectangle> {
        // A guard clause: no background, no block.
        if self.background.is_none() {
            return None;
        }
        let cells = self.cells();
        Some(rectangle(
            cells.top_left.x - CHIP_PADDING,
            cells.top_left.y,
            cells.size.width as i32 + 2 * CHIP_PADDING,
            cells.size.height as i32,
        ))
    }

    /// **The rectangle its ink covers**, or `None` for no ink: worked out by drawing it
    /// ([`fonts::ink`]), for the preview and the tests -- drawing never needs it.
    pub fn ink(&self) -> Option<Rectangle> {
        fonts::ink(self.face, &self.text, self.top_left)
    }

    /// What it paints: its block if it has one, else its ink.
    pub fn painted(&self) -> Option<Rectangle> {
        match self.block() {
            Some(block) => Some(block),
            None => self.ink(),
        }
    }

    /// Whether it is wider than its room.
    pub fn overflows(&self) -> bool {
        self.width() > self.room.size.width as i32
    }

    /// **Whether everything it paints lies inside its room** -- across *and* down. A label with no
    /// ink stays inside anything.
    pub fn fits(&self) -> bool {
        match self.painted() {
            Some(painted) => within(&painted, &self.room),
            None => true,
        }
    }

    /// Whether the text drawn is not the text wanted.
    pub fn was_cut(&self) -> bool {
        self.text != self.wanted
    }

    /// **The rows it may paint**: its cells, widened by its block. What decides whether a band
    /// draws it at all.
    fn bounds(&self) -> Rectangle {
        match self.block() {
            Some(block) => block,
            None => self.cells(),
        }
    }

    /// Draw it onto `target`: its block, then its text.
    fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        if let (Some(block), Some(colour)) = (self.block(), self.background) {
            target.fill_solid(&block, colour)?;
        }
        fonts::draw(target, self.face, &self.text, self.top_left, self.colour)
    }
}

/// Whether `inner` lies wholly inside `outer`: exactly when cutting `inner` down to `outer` leaves
/// it as it was.
pub fn within(inner: &Rectangle, outer: &Rectangle) -> bool {
    inner.intersection(outer) == *inner
}

/// The rectangle from (`left`, `top`), `width` across and `height` down -- the layouts think in
/// whole pixels, as `i32`; a negative size is no size.
pub fn rectangle(left: i32, top: i32, width: i32, height: i32) -> Rectangle {
    Rectangle::new(
        Point::new(left, top),
        Size::new(width.max(0) as u32, height.max(0) as u32),
    )
}

/// The whole screen.
pub fn screen() -> Rectangle {
    rectangle(0, 0, WIDTH as i32, HEIGHT as i32)
}

/// **A picture made beforehand and kept as runs of pixels** (runs.rs): the logo (pages/start.rs),
/// converted from its PNG while the crate is built (raster.rs, build.rs). Its rows' packets end to
/// end, each row on its own, and where each row's packets start -- so a band reaches the rows it
/// shows without decoding the rows above them.
///
/// **`&'static`**: the bytes are borrowed for the whole life of the program -- that is what
/// `'static` says -- because they are part of the program: `include_bytes!` puts them in the
/// firmware's image, in flash, never on the heap. So a picture costs a scene four words.
#[derive(Clone, Copy, PartialEq)]
pub struct Runs {
    area: Rectangle,
    packets: &'static [u8],
    /// `height + 1` offsets into `packets`: row `r` is `row_starts[r]..row_starts[r + 1]`.
    row_starts: &'static [u32],
}

impl Runs {
    /// A picture of `size` whose top-left pixel lands on `top_left`, its rows' `packets` and the
    /// `row_starts` that find them.
    ///
    /// **A `const fn` that checks what it can**: one start a row and one for the end, the end at
    /// the last byte. A `static` made from it (pages/start.rs) is made by the compiler, so bytes
    /// and a table that disagree stop the build. Whether each row's packets cover the row exactly
    /// takes decoding them: tests/start.rs counts that, and a row that does not is drawn as far
    /// as it goes and no further.
    pub const fn new(
        top_left: Point,
        size: Size,
        packets: &'static [u8],
        row_starts: &'static [u32],
    ) -> Runs {
        let height = size.height as usize;
        assert!(
            row_starts.len() == height + 1,
            "a picture as runs has a start for every row and one for the end"
        );
        assert!(
            row_starts[height] as usize == packets.len(),
            "the last row ends at the last byte of the packets"
        );
        Runs {
            area: Rectangle::new(top_left, size),
            packets,
            row_starts,
        }
    }

    /// Where it goes on the screen.
    pub fn area(&self) -> Rectangle {
        self.area
    }

    /// **The packets of its row `row`**, counted from its top: empty for a row it does not have --
    /// `get` answers `None` where indexing would panic.
    pub fn row(&self, row: usize) -> &'static [u8] {
        let (Some(start), Some(end)) = (self.row_starts.get(row), self.row_starts.get(row + 1))
        else {
            return &[];
        };
        // A `&'static [u8]` copied out of `self` first, so the slice taken from it is `'static`
        // too, not tied to the borrow of `self`.
        let packets: &'static [u8] = self.packets;
        match packets.get(*start as usize..*end as usize) {
            Some(bytes) => bytes,
            None => &[],
        }
    }

    /// **What it costs in flash**: its packets, and its table of row starts, four bytes each.
    /// `size_of_val` is the size of what a reference points at -- for a slice, all its elements.
    pub fn bytes(&self) -> usize {
        self.packets.len() + std::mem::size_of_val(self.row_starts)
    }
}

/// `Debug` written by hand rather than derived: a derived one would print every byte of the
/// picture wherever a scene is printed, in a test's failure message say. This prints its size.
impl fmt::Debug for Runs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Runs {{ area: {:?}, {} bytes }}",
            self.area,
            self.bytes()
        )
    }
}

/// **One thing a scene draws.**
///
/// `Mark<'a>` may borrow: a QR code's grid is the firmware's, made once at start, and the scene
/// points at it for as long as `'a` rather than copying its modules.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark<'a> {
    /// A rectangle of one colour: a bar, the band above 9 V, a code's quiet zone.
    Fill { area: Rectangle, colour: Rgb565 },
    /// A line of text.
    Text(Label),
    /// A QR code's dark modules, each a square `module` pixels on a side, from `top_left`; the
    /// light ones are the [`Mark::Fill`] laid under it.
    Code {
        grid: &'a QrGrid,
        top_left: Point,
        module: i32,
        colour: Rgb565,
    },
    /// A filled disc inside `area`, a square: the recording's dot.
    Dot { area: Rectangle, colour: Rgb565 },
    /// A picture kept as runs: the logo.
    Picture(Runs),
}

impl Mark<'_> {
    /// **The rectangle the mark may paint**: what decides, before anything is drawn, whether a band
    /// draws it at all.
    pub fn bounds(&self) -> Rectangle {
        match self {
            Mark::Fill { area, .. } => *area,
            Mark::Text(label) => label.bounds(),
            Mark::Code {
                grid,
                top_left,
                module,
                ..
            } => {
                let side = grid.size() as i32 * module;
                rectangle(top_left.x, top_left.y, side, side)
            }
            Mark::Dot { area, .. } => *area,
            Mark::Picture(runs) => runs.area(),
        }
    }
}

/// **A screen laid out**: its marks, in the order they are painted, the first underneath.
///
/// `Default` makes an empty one; `#[derive]` writes that for the `Vec` inside.
#[derive(Clone, Debug, Default)]
pub struct Scene<'a> {
    marks: Vec<Mark<'a>>,
}

impl<'a> Scene<'a> {
    pub fn new() -> Scene<'a> {
        Scene::default()
    }

    /// Add `mark` on top of what is there.
    pub fn push(&mut self, mark: Mark<'a>) {
        self.marks.push(mark);
    }

    /// Add a label on top of what is there.
    pub fn text(&mut self, label: Label) {
        self.marks.push(Mark::Text(label));
    }

    /// Add a rectangle of `colour` on top of what is there.
    pub fn fill(&mut self, area: Rectangle, colour: Rgb565) {
        self.marks.push(Mark::Fill { area, colour });
    }

    /// Every mark, the first painted first.
    pub fn marks(&self) -> &[Mark<'a>] {
        &self.marks
    }

    /// Every label, in the order drawn: what the preview measures.
    pub fn labels(&self) -> Vec<&Label> {
        let mut labels = Vec::new();
        for mark in &self.marks {
            if let Mark::Text(label) = mark {
                labels.push(label);
            }
        }
        labels
    }

    /// **Draw the part of the screen that falls in `rows`, and nothing outside it**, onto
    /// `target`, which is in screen coordinates as a band and a whole frame both are.
    ///
    /// **Every pixel of `rows` is painted**, the background first, so the buffer need not be
    /// cleared beforehand.
    ///
    /// `clipped` wraps the target in one that drops every pixel outside `rows` and cuts a filled
    /// rectangle to them: a band drops what is outside it anyway, and this keeps any other target
    /// -- a test's plain frame -- to the rows asked for. Drawing into RAM cannot fail, so the
    /// target's error type is `Infallible` and the `let Ok(())` patterns need no other arm.
    pub fn draw<D>(&self, target: &mut D, rows: &Rectangle)
    where
        D: DrawTarget<Color = Rgb565, Error = core::convert::Infallible>,
    {
        let mut clipped = target.clipped(rows);
        let Ok(()) = clipped.fill_solid(rows, palette::BACKGROUND);
        for mark in &self.marks {
            // A guard clause: a mark that paints nothing in these rows costs one comparison.
            if mark.bounds().intersection(rows).is_zero_sized() {
                continue;
            }
            let Ok(()) = draw_mark(mark, &mut clipped, rows);
        }
    }
}

/// Draw one mark that meets `rows` onto `target`, which is already clipped to them.
fn draw_mark<D>(mark: &Mark, target: &mut D, rows: &Rectangle) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    match mark {
        Mark::Fill { area, colour } => target.fill_solid(area, *colour),
        Mark::Text(label) => label.draw(target),
        Mark::Code {
            grid,
            top_left,
            module,
            colour,
        } => draw_modules(target, rows, grid, *top_left, *module, *colour),
        Mark::Dot { area, colour } => Circle::new(area.top_left, area.size.width)
            .into_styled(PrimitiveStyle::with_fill(*colour))
            .draw(target),
        Mark::Picture(runs) => draw_runs(target, rows, runs),
    }
}

/// **A QR code's dark modules that meet `rows`**: a band of 16 rows meets four or five rows of
/// modules at 4 pixels a module, and only those are looked at. Along a row of modules, each run of
/// dark ones side by side is one filled rectangle, not one per module.
fn draw_modules<D>(
    target: &mut D,
    rows: &Rectangle,
    grid: &QrGrid,
    top_left: Point,
    module: i32,
    colour: Rgb565,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    let rows_top = rows.top_left.y;
    let rows_bottom = rows_top + rows.size.height as i32;
    let size = grid.size();
    for y in 0..size {
        let top = top_left.y + y as i32 * module;
        // A guard clause: a row of modules wholly above or below the rows drawn.
        if top + module <= rows_top || top >= rows_bottom {
            continue;
        }
        // Walk the row: `start` is where the dark run under way began, if one is.
        let mut start: Option<u32> = None;
        // One step past the last module, so a run that reaches the edge is closed too:
        // `module` answers light outside the grid.
        for x in 0..=size {
            let dark = x < size && grid.module(x, y);
            match (dark, start) {
                (true, None) => start = Some(x),
                (false, Some(first)) => {
                    let left = top_left.x + first as i32 * module;
                    let width = (x - first) as i32 * module;
                    target.fill_solid(&rectangle(left, top, width, module), colour)?;
                    start = None;
                }
                // Still dark, or still light: the run goes on, or none has begun.
                _ => {}
            }
        }
    }
    Ok(())
}

/// **The rows of a picture kept as runs that meet `rows`**, each unpacked as it is drawn: a run
/// filled in one go, a literal's pixels handed over as they are -- both cut to the screen. A band
/// of sixteen rows looks at sixteen rows' packets and no others, found by their starts.
///
/// **A row whose packets run past its width stops at it**, and one whose packets fall short leaves
/// the rest as it was: bytes that disagree with the picture's size draw what they can, never
/// outside the picture's area, and never panic on the board.
fn draw_runs<D>(target: &mut D, rows: &Rectangle, runs: &Runs) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    let area = runs.area();
    let visible = area.intersection(rows);
    // The picture's right edge, one past its last column.
    let right = area.top_left.x + area.size.width as i32;
    for row in visible.rows() {
        let mut x = area.top_left.x;
        let packets = runs.row((row - area.top_left.y) as usize);
        for packet in crate::runs::packets(packets) {
            // A guard clause: past the picture's right side, the row is done.
            if x >= right {
                break;
            }
            // The pixels of the packet that stay inside the picture.
            let count = (packet.pixels() as i32).min(right - x);
            match packet {
                crate::runs::Packet::Literal(bytes) => {
                    // The pixels as the bytes give them, one at a time, up to the picture's edge.
                    // `chunks_exact` hands out the bytes two at a time, one pixel each, and
                    // `enumerate` numbers them from 0: the column's distance from `x`.
                    for (index, pixel) in bytes.chunks_exact(crate::runs::PIXEL_BYTES).enumerate() {
                        let column = x + index as i32;
                        // A guard clause: the rest of the packet is past the picture's edge.
                        if column >= x + count {
                            break;
                        }
                        let colour = pixel_colour([pixel[0], pixel[1]]);
                        // An array of one pixel is something `draw_iter` can walk through.
                        target.draw_iter([Pixel(Point::new(column, row), colour)])?;
                    }
                }
                crate::runs::Packet::Run { pixel, .. } => {
                    let colour = pixel_colour(pixel);
                    target.fill_solid(&rectangle(x, row, count, 1), colour)?;
                }
            }
            x += count;
        }
    }
    Ok(())
}

/// **A pixel of the runs as a colour**: two bytes, the high one first, are RGB565's sixteen bits
/// -- five of red, six of green, five of blue -- which `RawU16` holds and `Rgb565` takes as they
/// are. `u16::from_be_bytes` puts the first byte high: "be" is big-endian.
pub fn pixel_colour(bytes: [u8; 2]) -> Rgb565 {
    Rgb565::from(RawU16::new(u16::from_be_bytes(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::band::Band;
    use crate::BAND_PIXELS;

    const WHITE: Rgb565 = palette::TEXT;
    const BLACK: Rgb565 = palette::BACKGROUND;

    /// A label set at the left of its room, on a baseline: its cell's top is the baseline less the
    /// face's, its width every character's cell, and inside its room it fits.
    #[test]
    fn a_label_stands_on_its_baseline_inside_its_room() {
        let room = rectangle(8, 20, 200, 30);
        let label = Label::new("thrust", Face::Caption, 8, 40, Align::Left, room, WHITE);
        assert_eq!(label.cells(), rectangle(8, 40 - 14, 60, 17));
        assert!(label.fits());
        assert!(!label.overflows());
        // Its ink is the capitals' and the tails' rows, inside its cells.
        let ink = label.ink().expect("ink");
        assert!(within(&ink, &label.cells()), "{ink:?}");
        // Right-aligned and centred on the same x.
        let right = Label::new("thrust", Face::Caption, 208, 40, Align::Right, room, WHITE);
        assert_eq!(right.cells().top_left.x, 148);
        let centre = Label::new("thrust", Face::Caption, 108, 40, Align::Centre, room, WHITE);
        assert_eq!(centre.cells().top_left.x, 78);
        // Too narrow a room: it overflows, and does not fit.
        let narrow = Label::new(
            "thrust",
            Face::Caption,
            8,
            40,
            Align::Left,
            rectangle(8, 20, 50, 30),
            WHITE,
        );
        assert!(narrow.overflows());
        assert!(!narrow.fits());
    }

    /// **A label is drawn whole in every band it meets**: a word across a band's edge, drawn in
    /// two bands, is the word drawn in one.
    #[test]
    fn a_label_across_two_bands_is_one_label() {
        let mut scene = Scene::new();
        scene.text(Label::new(
            "13,002",
            Face::Huge,
            10,
            50,
            Align::Left,
            screen(),
            WHITE,
        ));
        let mut whole = vec![BLACK; WIDTH as usize * 64];
        let rows = rectangle(0, 0, WIDTH as i32, 64);
        scene.draw(&mut Band::new(&mut whole, 0), &rows);
        let mut banded = Vec::new();
        for first in [0u32, 16, 32, 48] {
            let mut band = [WHITE; BAND_PIXELS];
            let mut target = Band::new(&mut band, first);
            let area = target_area(first);
            scene.draw(&mut target, &area);
            banded.extend_from_slice(&band);
        }
        assert!(whole == banded, "the bands differ from the whole");
    }

    /// The band's rows, full width.
    fn target_area(first: u32) -> Rectangle {
        rectangle(0, first as i32, WIDTH as i32, 16)
    }

    /// A label on a block: the block is its cells and the padding each side, and it is painted.
    #[test]
    fn a_label_on_a_block_paints_its_block() {
        let room = rectangle(0, 0, 100, 20);
        let label =
            Label::new("HX711", Face::Caption, 10, 15, Align::Left, room, BLACK).on(palette::AMBER);
        assert_eq!(label.block(), Some(rectangle(7, 1, 56, 17)));
        assert!(label.fits());
        let mut pixels = vec![BLACK; WIDTH as usize * 20];
        let mut scene = Scene::new();
        scene.text(label);
        scene.draw(
            &mut Band::new(&mut pixels, 0),
            &rectangle(0, 0, WIDTH as i32, 20),
        );
        // The block's corners are amber; the pixel beside it black.
        assert_eq!(pixels[WIDTH as usize + 7], palette::AMBER);
        assert_eq!(pixels[17 * WIDTH as usize + 62], palette::AMBER);
        assert_eq!(pixels[WIDTH as usize + 6], BLACK);
    }
}
