//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stopped screen: the run page's red banner, word for word**, drawn once the recording has
//! stopped, and up until Retry or End (protocol.md, "The screen"). The whole room is the banner:
//! red, its words in white, in the largest face that holds them all -- "Stopped by the watch:
//! thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, point 11. Unplug the charger to
//! inspect the propeller." takes 18 point, six lines.

use embedded_graphics::primitives::Rectangle;

use crate::fonts::Face;
use crate::layout::{self, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};

/// The faces the banner may take, largest first: 14 point is the least that reads from a seat,
/// and 12 holds what nothing larger can.
const FACES: [Face; 4] = [Face::Large, Face::Value, Face::Caption, Face::Small];

/// The black between two lines.
const LINE_GAP: i32 = 2;

/// **The banner in `area`**: red from edge to edge, its words wrapped inside the margins and
/// centred down it.
pub fn scene<'a>(banner: &str, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    scene.fill(area, palette::RED);
    let height = area.size.height as i32 - 2 * MARGIN;
    let laid = layout::paragraph(&FACES, banner, CONTENT_WIDTH, height, LINE_GAP);
    let top = layout::spread(area, &[laid.height()])[0];
    for (index, line) in laid.lines.iter().enumerate() {
        let line_top = top + index as i32 * laid.pitch;
        let room = rectangle(MARGIN, line_top, CONTENT_WIDTH, laid.face.height());
        scene.text(
            Label::new(
                line,
                laid.face,
                MARGIN,
                line_top + laid.face.baseline(),
                Align::Left,
                room,
                palette::TEXT,
            )
            .cut_from(&laid.wanted[index]),
        );
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;

    const BANNER: &str = "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, \
                          up leg, point 11. Unplug the charger to inspect the propeller.";

    /// **The protocol's own banner, whole and word for word**, with or without the band.
    #[test]
    fn the_banner_is_shown_word_for_word() {
        for above_9v in [false, true] {
            let laid = scene(BANNER, content(above_9v));
            let mut words = Vec::new();
            for label in laid.labels() {
                assert!(label.fits(), "{:?}", label.text());
                assert!(!label.was_cut());
                words.push(label.text().to_owned());
            }
            assert_eq!(words.join(" "), BANNER);
        }
    }
}
