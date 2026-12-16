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
//! At the end of the 5 s the screen says that the defaults are back for the next restart; or, where
//! `wifi defaults` would have been refused -- an experiment running, the motor armed -- why not, in
//! amber, and that the settings are kept.

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::primitives::Rectangle;

use crate::fonts::Face;
use crate::layout::{self, Paragraph, CONTENT_WIDTH};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::{BootHeld, Refusal, WIDTH};

/// The title.
pub const TITLE: &str = "BOOT held";

/// Under the count.
pub const UNTIL: &str = "until the Wi-Fi defaults come back";

/// The last line, while the count runs.
pub const LET_GO: &str = "let go to keep the settings";

/// Once the count is done: protocol.md's own words, the defaults back for the next restart.
pub const DONE: &str = "Wi-Fi defaults back for the next restart";

/// Under the reason, when the defaults did not come back.
pub const KEPT: &str = "the Wi-Fi settings are kept";

/// The black between two lines.
const LINE_GAP: i32 = 2;

/// The most room a reason may take: three lines of the values' face.
const REASON_HEIGHT: i32 = 90;

/// **Why the defaults did not come back, as the screen says it**: a few words for each of `wifi
/// defaults`' refusals.
pub fn reason(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Experiment => "not while an experiment runs",
        Refusal::Armed => "not while the motor is armed",
        Refusal::Busy => "not while a recording or its save, a zero or an average runs",
        Refusal::Flash => "the board's flash did not take them",
    }
}

/// **The BOOT held screen in `area`**: every line centred across it, the rows spread down it.
pub fn scene<'a>(held: BootHeld, area: Rectangle) -> Scene<'a> {
    match held {
        BootHeld::Counting { seconds_left } => counting(seconds_left, area),
        BootHeld::Done => done(area),
        BootHeld::Refused(refusal) => refused(refusal, area),
    }
}

/// The count: the title, the seconds left in the doubled face, what they count to, and how to
/// keep the settings.
fn counting<'a>(seconds_left: u32, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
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

/// The count done, and the defaults back: the title and that.
fn done<'a>(area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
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
    scene
}

/// The count done, and the defaults refused: the title, why in amber, and that the settings are
/// kept.
fn refused<'a>(refusal: Refusal, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    let why = layout::paragraph(
        &[Face::Large, Face::Value],
        reason(refusal),
        CONTENT_WIDTH,
        REASON_HEIGHT,
        LINE_GAP,
    );
    let kept = layout::paragraph(&[Face::Caption], KEPT, CONTENT_WIDTH, 40, LINE_GAP);
    let heights = [Face::Large.cap_height(), why.height(), kept.height()];
    let tops = layout::spread(area, &heights);
    title(&mut scene, tops[0]);
    centred(&mut scene, &why, tops[1], palette::AMBER);
    centred(&mut scene, &kept, tops[2], palette::CAPTION);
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
fn centred(scene: &mut Scene, laid: &Paragraph, top: i32, colour: Rgb565) {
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

    /// Every state of the screen: two counts, done, and each refusal.
    fn every_state() -> Vec<BootHeld> {
        let mut states = vec![
            BootHeld::Counting { seconds_left: 5 },
            BootHeld::Counting { seconds_left: 1 },
            BootHeld::Done,
        ];
        for refusal in Refusal::ALL {
            states.push(BootHeld::Refused(refusal));
        }
        states
    }

    #[test]
    fn every_line_fits_while_counting_when_done_and_when_refused() {
        for held in every_state() {
            for above_9v in [false, true] {
                let laid = scene(held, content(above_9v));
                for label in laid.labels() {
                    assert!(label.fits(), "{held:?}: {:?}", label.text());
                    assert!(!label.was_cut(), "{held:?}: {:?}", label.text());
                }
            }
        }
    }

    /// The words of a scene's labels in `colour`, their lines joined by spaces.
    fn words_in(laid: &Scene, colour: Rgb565) -> String {
        let mut words = String::new();
        for label in laid.labels() {
            if label.colour() != colour {
                continue;
            }
            if !words.is_empty() {
                words.push(' ');
            }
            words.push_str(label.text());
        }
        words
    }

    #[test]
    fn a_refusal_says_why_in_amber_and_that_the_settings_are_kept() {
        for refusal in Refusal::ALL {
            for above_9v in [false, true] {
                let laid = scene(BootHeld::Refused(refusal), content(above_9v));
                assert_eq!(
                    words_in(&laid, palette::AMBER),
                    reason(refusal),
                    "{refusal:?}"
                );
                assert_eq!(words_in(&laid, palette::CAPTION), KEPT, "{refusal:?}");
                assert_eq!(words_in(&laid, palette::TEXT), TITLE, "{refusal:?}");
            }
        }
    }
}
