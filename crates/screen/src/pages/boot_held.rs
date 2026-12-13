//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The BOOT held screen**: the seconds left until the Wi-Fi defaults come back. The board's BOOT
//! button held for 5 s while it runs brings the network's default settings back for the next
//! restart (protocol.md, "Transport"); let go sooner, and nothing changes.
//!
//! ```text
//!              BOOT held
//!                3 s                  the seconds left, in the doubled face
//!      until the Wi-Fi defaults
//!             come back
//!    let go to keep the settings
//! ```
//!
//! At 0 the defaults are back, and the screen says they are for the next restart.

use embedded_graphics::primitives::Rectangle;

use crate::fonts::Face;
use crate::layout::{self, Paragraph, CONTENT_WIDTH};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::WIDTH;

/// The title.
pub const TITLE: &str = "BOOT held";

/// Under the count.
pub const UNTIL: &str = "until the Wi-Fi defaults come back";

/// The last line, while the count runs.
pub const LET_GO: &str = "let go to keep the settings";

/// Once the count is done: protocol.md's own words, the defaults back for the next restart.
pub const DONE: &str = "Wi-Fi defaults back for the next restart";

/// The black between two lines.
const LINE_GAP: i32 = 2;

/// **The BOOT held screen in `area`**: every line centred across it, the rows spread down it.
pub fn scene<'a>(seconds_left: u32, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    // A guard clause: the count is done.
    if seconds_left == 0 {
        let done = layout::paragraph(
            &[Face::Large, Face::Value],
            DONE,
            CONTENT_WIDTH,
            area.size.height as i32,
            LINE_GAP,
        );
        let heights = [Face::Large.cap_height(), done.height()];
        let tops = layout::spread(area, &heights);
        title(&mut scene, tops[0]);
        centred(&mut scene, &done, tops[1], palette::TEXT);
        return scene;
    }
    let until = layout::paragraph(
        &[Face::Value, Face::Caption],
        UNTIL,
        CONTENT_WIDTH,
        60,
        LINE_GAP,
    );
    let let_go = layout::paragraph(&[Face::Caption], LET_GO, CONTENT_WIDTH, 40, LINE_GAP);
    let heights = [
        Face::Large.cap_height(),
        Face::Huge.cap_height(),
        until.height(),
        let_go.height(),
    ];
    let tops = layout::spread(area, &heights);
    title(&mut scene, tops[0]);
    let count = format!("{seconds_left} s");
    let room = rectangle(0, tops[1], WIDTH as i32, heights[1]);
    scene.text(Label::new(
        &count,
        Face::Huge,
        WIDTH as i32 / 2,
        tops[1] + Face::Huge.cap_height(),
        Align::Centre,
        room,
        palette::TEXT,
    ));
    centred(&mut scene, &until, tops[2], palette::TEXT);
    centred(&mut scene, &let_go, tops[3], palette::CAPTION);
    scene
}

/// "BOOT held", centred, its capitals' top at `top`.
fn title(scene: &mut Scene, top: i32) {
    let face = Face::Large;
    let room = rectangle(0, top, WIDTH as i32, face.cap_height());
    scene.text(Label::new(
        TITLE,
        face,
        WIDTH as i32 / 2,
        top + face.cap_height(),
        Align::Centre,
        room,
        palette::TEXT,
    ));
}

/// A paragraph's lines, each centred across the screen, the first's cell at `top`.
fn centred(
    scene: &mut Scene,
    laid: &Paragraph,
    top: i32,
    colour: embedded_graphics::pixelcolor::Rgb565,
) {
    for (index, line) in laid.lines.iter().enumerate() {
        let line_top = top + index as i32 * laid.pitch;
        let room = rectangle(0, line_top, WIDTH as i32, laid.face.height());
        scene.text(
            Label::new(
                line,
                laid.face,
                WIDTH as i32 / 2,
                line_top + laid.face.baseline(),
                Align::Centre,
                room,
                colour,
            )
            .cut_from(&laid.wanted[index]),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;

    #[test]
    fn every_line_fits_while_counting_and_when_done() {
        for seconds_left in [5, 1, 0] {
            for above_9v in [false, true] {
                let laid = scene(seconds_left, content(above_9v));
                for label in laid.labels() {
                    assert!(label.fits(), "{:?}", label.text());
                    assert!(!label.was_cut(), "{:?}", label.text());
                }
            }
        }
    }
}
