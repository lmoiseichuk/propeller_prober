//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The recording screen**, drawn once before each window and left up through it -- no screen
//! update falls inside a recording, whose current pulses would disturb the measurement
//! (protocol.md, "Audio"): the point, its target, when the window ends, the last point's result.
//!
//! ```text
//!   (o) RECORDING                   a red dot: quiet, it is listening
//!   target 13,000 RPM
//!   ends 15:12:41
//!   point 6 of 12                   "window the silence" for the silence, which has no point
//!   last point
//!   7,998 RPM  23.9 g  3.02 W       the firmware's words, wrapped onto two lines at most
//! ```

use embedded_graphics::primitives::Rectangle;

use super::caption_and_value;
use crate::fonts::Face;
use crate::layout::{self, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Mark, Scene};
use crate::words;
use crate::Recording;

/// What the title says.
pub const TITLE: &str = "RECORDING";

/// The black between the dot and the title.
const DOT_GAP: i32 = 8;

/// From a caption's tails to the top of the lines under it.
const UNDER_CAPTION: i32 = 4;

/// The black between two lines of the result.
const LINE_GAP: i32 = 1;

/// How many lines the last point's result may take.
const RESULT_LINES: i32 = 2;

/// The faces a large value may take, largest first.
const LARGE_FACES: [Face; 3] = [Face::Large, Face::Value, Face::Caption];

/// The faces the result may take, largest first.
const RESULT_FACES: [Face; 2] = [Face::Value, Face::Caption];

/// **The recording screen in `area`**: five rows spread down it, the last point's result left out
/// before the first point has one.
pub fn scene<'a>(recording: &Recording<'a>, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    // A row of words is a whole cell of its face: the firmware's words may carry an accent or a
    // degree sign, which stand above the capitals.
    let large_row = Face::Large.height();
    let value_row = Face::Value.height();
    // The result, wrapped into the rows it may have: the first face that holds it whole.
    let result = match recording.last_result {
        Some(text) => {
            let height = RESULT_LINES * (Face::Value.height() + LINE_GAP) - LINE_GAP;
            Some(layout::paragraph(
                &RESULT_FACES,
                text,
                CONTENT_WIDTH,
                height,
                LINE_GAP,
            ))
        }
        None => None,
    };
    let mut heights = vec![Face::Large.cap_height(), large_row, large_row, value_row];
    if let Some(result) = &result {
        heights.push(
            Face::Caption.cap_height() + Face::Caption.descent() + UNDER_CAPTION + result.height(),
        );
    }
    let tops = layout::spread(area, &heights);

    title(&mut scene, tops[0]);
    let target = format!("{} RPM", words::rpm(Some(recording.target_rpm)));
    let rows = [
        ("target", target, 1),
        ("ends", recording.window_ends.to_owned(), 2),
    ];
    for (caption, value, row) in rows {
        let room = rectangle(MARGIN, tops[row], CONTENT_WIDTH, heights[row]);
        caption_and_value(
            &mut scene,
            caption,
            &value,
            &LARGE_FACES,
            MARGIN,
            tops[row] + Face::Large.baseline(),
            room,
            palette::TEXT,
        );
    }
    // The silence has no point: a leg of no points says so, rather than "0 of 0".
    let (caption, point) = match recording.points {
        0 => ("window", "the silence".to_string()),
        points => ("point", format!("{} of {}", recording.point, points)),
    };
    caption_and_value(
        &mut scene,
        caption,
        &point,
        &[Face::Value, Face::Caption],
        MARGIN,
        tops[3] + Face::Value.baseline(),
        rectangle(MARGIN, tops[3], CONTENT_WIDTH, heights[3]),
        palette::TEXT,
    );
    // A guard clause: before the first point there is no result to show.
    let Some(result) = result else {
        return scene;
    };
    let top = tops[4];
    let room = rectangle(MARGIN, top, CONTENT_WIDTH, heights[4]);
    scene.text(Label::new(
        "last point",
        Face::Caption,
        MARGIN,
        top + Face::Caption.cap_height(),
        Align::Left,
        room,
        palette::CAPTION,
    ));
    let lines_top = top + Face::Caption.cap_height() + Face::Caption.descent() + UNDER_CAPTION;
    for (index, line) in result.lines.iter().enumerate() {
        let baseline = lines_top + index as i32 * result.pitch + result.face.baseline();
        scene.text(
            Label::new(
                line,
                result.face,
                MARGIN,
                baseline,
                Align::Left,
                room,
                palette::TEXT,
            )
            .cut_from(&result.wanted[index]),
        );
    }
    scene
}

/// **A red dot and "RECORDING"**: the dot as tall as the capitals, beside them.
fn title(scene: &mut Scene, top: i32) {
    let face = Face::Large;
    let side = face.cap_height();
    scene.push(Mark::Dot {
        area: rectangle(MARGIN, top, side, side),
        colour: palette::RED,
    });
    let room = rectangle(MARGIN, top, CONTENT_WIDTH, face.cap_height());
    scene.text(Label::new(
        TITLE,
        face,
        MARGIN + side + DOT_GAP,
        top + face.cap_height(),
        Align::Left,
        room,
        palette::TEXT,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;

    /// **The silence's page**: no point, so its row names the silence, inside
    /// its room under the band too.
    #[test]
    fn the_silence_has_no_point() {
        let recording = Recording {
            point: 0,
            points: 0,
            target_rpm: 0.0,
            window_ends: "15:12:41",
            last_result: None,
        };
        for above_9v in [false, true] {
            let laid = scene(&recording, content(above_9v));
            let mut texts = Vec::new();
            for label in laid.labels() {
                assert!(label.fits(), "{:?} in {:?}", label.text(), label.room());
                texts.push(label.text().to_string());
            }
            assert!(texts.iter().any(|text| text == "the silence"), "{texts:?}");
            assert!(
                !texts.iter().any(|text| text.contains("0 of 0")),
                "{texts:?}"
            );
        }
    }

    /// **Every label inside its room**, with a long result and under the band.
    #[test]
    fn the_recording_screen_fits_under_the_band() {
        let recording = Recording {
            point: 60,
            points: 60,
            target_rpm: 99_999.0,
            window_ends: "15:12:41",
            last_result: Some("7,998 RPM, 23.9 g of thrust, 3.02 W, 71.2 dB(A) at the plane"),
        };
        for above_9v in [false, true] {
            let laid = scene(&recording, content(above_9v));
            for label in laid.labels() {
                assert!(label.fits(), "{:?} in {:?}", label.text(), label.room());
            }
        }
    }
}
