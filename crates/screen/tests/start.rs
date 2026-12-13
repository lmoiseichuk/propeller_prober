//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The logo at start, against the raster it was made from** (pages/start.rs): every pixel the
//! raster's own laid onto black and narrowed to RGB565, black all round it; every row's packets
//! exactly its width; and what it costs the image, counted.
//!
//! **The raster is decoded here independently** -- the `png` crate as the preview uses it, the
//! blend onto black written out again in floating point, the narrowing left to embedded-graphics'
//! own `Rgb565::from(Rgb888)` -- so the test checks build.rs and raster.rs rather than running
//! them a second time.
//!
//! `cargo test --test start -- --nocapture` prints the figures assets/readme.md quotes.

use std::fs::File;
use std::io::BufReader;

use embedded_graphics::pixelcolor::{Rgb565, Rgb888};
use screen::pages::start;
use screen::scene::Mark;
use screen::{render_band, Page, Screen, HEIGHT, WIDTH};

/// The raster, as build.rs reads it.
const RASTER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/logo.png");

/// The raster decoded to 8-bit RGBA: width, height, four bytes a pixel.
fn raster() -> (usize, usize, Vec<u8>) {
    let file = match File::open(RASTER) {
        Ok(file) => file,
        Err(error) => panic!("cannot open {RASTER}: {error}"),
    };
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("a PNG");
    let length = reader.output_buffer_size().expect("a size that fits");
    let mut pixels = vec![0u8; length];
    let info = reader.next_frame(&mut pixels).expect("its pixels");
    assert_eq!(
        info.color_type,
        png::ColorType::Rgba,
        "the raster keeps its alpha"
    );
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    pixels.truncate(info.buffer_size());
    (info.width as usize, info.height as usize, pixels)
}

/// **A channel laid onto black by `alpha`**, rounded to the nearest: channel x alpha / 255, in
/// floating point here where raster.rs works in whole numbers, so the two agree only if both are
/// right.
fn on_black(channel: u8, alpha: u8) -> u8 {
    (f32::from(channel) * f32::from(alpha) / 255.0).round() as u8
}

/// The start screen drawn whole.
fn whole(above_9v: bool) -> Vec<Rgb565> {
    let screen = Screen {
        page: Page::Start,
        above_9v,
    };
    let mut frame = vec![Rgb565::new(31, 0, 31); WIDTH as usize * HEIGHT as usize];
    render_band(&screen, 0, &mut frame);
    frame
}

/// **Every pixel is the raster's, laid onto black and narrowed, and everything round it is black**
/// -- the whole raster, pixel by pixel, and by name a few spots a person can find in it.
#[test]
fn every_pixel_is_the_rasters_on_black() {
    let (width, height, rgba) = raster();
    let frame = whole(false);
    let left = start::TOP_LEFT.x as usize;
    let top = start::TOP_LEFT.y as usize;
    assert_eq!(
        (width, height),
        (start::LOGO_WIDTH as usize, start::LOGO_HEIGHT as usize)
    );
    assert_eq!(height, 240, "the logo is 240 pixels tall");
    let mut lit = 0;
    for y in 0..HEIGHT as usize {
        for x in 0..WIDTH as usize {
            let drawn = frame[y * WIDTH as usize + x];
            let inside = (left..left + width).contains(&x) && (top..top + height).contains(&y);
            // A guard clause: outside the logo, black.
            if !inside {
                assert_eq!(
                    drawn,
                    Rgb565::new(0, 0, 0),
                    "({x}, {y}) is outside the logo"
                );
                continue;
            }
            let start = ((y - top) * width + (x - left)) * 4;
            let source = &rgba[start..start + 4];
            let flat = Rgb888::new(
                on_black(source[0], source[3]),
                on_black(source[1], source[3]),
                on_black(source[2], source[3]),
            );
            assert_eq!(
                drawn,
                Rgb565::from(flat),
                "({x}, {y}): the raster's {source:?}"
            );
            if drawn != Rgb565::new(0, 0, 0) {
                lit += 1;
            }
        }
    }
    // The spots, in the raster's own pixels, each opaque inside an area of one of the drawing's
    // own colours (its SVG's classes): the hat #4d7d8f, its band #c8402f (#c8402e as the renderer
    // rounded it), an ear's ginger #e98a35, the chest's cream #f7e6c4, the sticker rim #f4ead6;
    // then the rim's soft edge on the raster's top row, a quarter covered, and the transparent
    // corner, black.
    let spots = [
        ("the hat", (122, 17), Rgb888::new(0x4D, 0x7D, 0x8F)),
        ("the hat's band", (120, 53), Rgb888::new(0xC8, 0x40, 0x2E)),
        ("an ear's ginger", (140, 11), Rgb888::new(0xE9, 0x8A, 0x35)),
        ("the cream chest", (107, 149), Rgb888::new(0xF7, 0xE6, 0xC4)),
        ("the sticker rim", (165, 54), Rgb888::new(0xF4, 0xEA, 0xD6)),
        ("the rim's soft edge", (63, 0), Rgb888::new(72, 69, 63)),
        ("the transparent corner", (0, 0), Rgb888::new(0, 0, 0)),
    ];
    for (what, (x, y), colour) in spots {
        assert_eq!(
            frame[(top + y) * WIDTH as usize + left + x],
            Rgb565::from(colour),
            "{what} at ({x}, {y}) of the raster"
        );
    }
    // **The rim's outside is soft**: pixels partly covered, which the blend lays onto black by
    // how much. A raster drawn straight at its size would have none.
    let mut soft = 0;
    for source in rgba.chunks_exact(4) {
        if source[3] != 0 && source[3] != 255 {
            soft += 1;
        }
    }
    assert!(soft > 0, "no pixel of the raster is partly covered");
    println!("the logo's soft edge: {soft} pixels partly covered");
    println!("the logo: {width} x {height} pixels at {left}, {top}; {lit} lit");
}

/// **Above 9 V the band lies over the top of the logo**, and the rest of the logo is as it was.
#[test]
fn the_band_lies_over_the_logo() {
    let plain = whole(false);
    let banded = whole(true);
    let band_rows = screen::layout::ALARM_HEIGHT as usize * WIDTH as usize;
    assert_eq!(banded[0], screen::palette::AMBER);
    assert!(
        banded[band_rows..] == plain[band_rows..],
        "the logo under the band moved"
    );
}

/// **Every row's packets are exactly its width** -- 242 pixels, no fewer, no more -- so no row is
/// drawn short and none spills into the next.
#[test]
fn every_row_is_its_width() {
    for row in 0..start::LOGO_HEIGHT as usize {
        let mut pixels = 0;
        for packet in screen::runs::packets(start::LOGO.row(row)) {
            pixels += packet.pixels();
        }
        assert_eq!(pixels, start::LOGO_WIDTH as usize, "row {row}");
    }
}

/// **What the logo costs the image**: its packets and its table of row starts, against the bytes
/// it would be as plain RGB565, two a pixel. Held to under half, so a change to the drawing that
/// costs more is a decision, not a surprise.
#[test]
fn the_logo_is_a_small_part_of_its_raw_pixels() {
    let logo = &start::LOGO;
    let raw = start::LOGO_WIDTH as usize * start::LOGO_HEIGHT as usize * 2;
    let table = (start::LOGO_HEIGHT as usize + 1) * 4;
    println!(
        "the logo in the image: {} bytes -- {} of runs and {table} of row starts -- for {raw} raw, {:.1} %",
        logo.bytes(),
        logo.bytes() - table,
        100.0 * logo.bytes() as f64 / raw as f64
    );
    assert!(logo.bytes() * 2 < raw, "{} bytes", logo.bytes());
    // The scene holds it as its one mark, a picture as runs.
    let scene = start::scene();
    assert!(matches!(scene.marks(), [Mark::Picture(_)]));
}
