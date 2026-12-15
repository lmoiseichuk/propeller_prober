//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The switches screen: which of the PD trigger's switches ask for which voltage**, beside the
//! voltage now, while someone sets them (protocol.md, "The screen"): from a change of the supply
//! between two levels until 30 s after the last (crates/experiment's supply.rs). The table is the
//! trigger's guide's (doc/usb_pd.png): the switches CFG1, CFG2 and CFG3, 1 and 0 as the guide
//! prints them, and the voltage each setting asks the charger for. The row of the setting the
//! voltage matches now is a white block with black words, so a switch turned shows its row.
//!
//! ```text
//!   12.03 V                      setting      the supply's row, as on the idle screen
//!                                12 V
//!   the PD trigger's switches                 a caption
//!   CFG1     CFG2     CFG3        asks for    the guide's heads
//!     0        0        0            5 V
//!     1        1        1            9 V
//!  [  1        1        0           12 V ]    the row the voltage matches: white, black words
//!     1        0        0           15 V
//!     1        0        1           20 V
//! ```
//!
//! **Near no setting, no row is marked**, and the supply's row says "none" in amber.

use embedded_graphics::primitives::Rectangle;

use super::supply_row;
use crate::fonts::Face;
use crate::layout::{self, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::{Switches, WIDTH};

/// **The trigger's guide's table**, its rows in its order: CFG1, CFG2 and CFG3 as it prints them,
/// and the voltage that setting asks for, in volts.
pub const TABLE: [([u8; 3], u32); 5] = [
    ([0, 0, 0], 5),
    ([1, 1, 1], 9),
    ([1, 1, 0], 12),
    ([1, 0, 0], 15),
    ([1, 0, 1], 20),
];

/// The switches' heads, as the guide names them.
const HEADS: [&str; 3] = ["CFG1", "CFG2", "CFG3"];

/// The head over the voltages.
const VOLTS_HEAD: &str = "asks for";

/// The caption over the table.
const CAPTION: &str = "the PD trigger's switches";

/// **Each switch's column**, across: its head, and the black before the next.
const SWITCH_COLUMN: i32 = 72;

/// The black between two rows of the table.
const ROW_GAP: i32 = 2;

/// How far the marked row's block reaches above and below its cells: a pixel each way, inside the
/// black between rows, so it never meets a neighbour's cells.
const BLOCK_REACH: i32 = 1;

/// **The switches screen in `area`**: the supply's row, the caption, the heads and the table,
/// spread down it.
pub fn scene<'a>(switches: &Switches, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    let pitch = Face::Value.height() + ROW_GAP;
    let table_height = TABLE.len() as i32 * pitch - ROW_GAP;
    let heights = [
        Face::Huge.cap_height(),
        Face::Caption.height(),
        Face::Caption.height(),
        table_height,
    ];
    let tops = layout::spread(area, &heights);

    supply_row(&mut scene, switches.supply_mv, switches.setting_v, tops[0]);

    let caption_room = rectangle(MARGIN, tops[1], CONTENT_WIDTH, Face::Caption.height());
    scene.text(Label::new(
        CAPTION,
        Face::Caption,
        MARGIN,
        tops[1] + Face::Caption.baseline(),
        Align::Left,
        caption_room,
        palette::CAPTION,
    ));

    heads(&mut scene, tops[2]);
    for (index, (set, volts)) in TABLE.iter().enumerate() {
        let top = tops[3] + index as i32 * pitch;
        let marked = switches.setting_v == Some(*volts);
        row(&mut scene, set, *volts, top, marked);
    }
    scene
}

/// The left edge of switch `index`'s column.
fn column_left(index: usize) -> i32 {
    MARGIN + index as i32 * SWITCH_COLUMN
}

/// **Where a switch's head and its digits centre**: under the middle of its head, which starts at
/// its column's left.
fn column_centre(index: usize) -> i32 {
    column_left(index) + Face::Caption.width(HEADS[index]) / 2
}

/// **The heads**, grey: a switch's over its column, "asks for" at the right.
fn heads(scene: &mut Scene, top: i32) {
    let face = Face::Caption;
    let baseline = top + face.baseline();
    for (index, head) in HEADS.iter().enumerate() {
        let room = rectangle(column_left(index), top, SWITCH_COLUMN, face.height());
        scene.text(Label::new(
            head,
            face,
            column_centre(index),
            baseline,
            Align::Centre,
            room,
            palette::CAPTION,
        ));
    }
    let right = WIDTH as i32 - MARGIN;
    let volts_left = column_left(HEADS.len());
    let room = rectangle(volts_left, top, right - volts_left, face.height());
    scene.text(Label::new(
        VOLTS_HEAD,
        face,
        right,
        baseline,
        Align::Right,
        room,
        palette::CAPTION,
    ));
}

/// **One row of the table**: each switch's 1 or 0 under its head, the voltage at the right; the
/// marked row on a white block, its words black.
fn row(scene: &mut Scene, set: &[u8; 3], volts: u32, top: i32, marked: bool) {
    let face = Face::Value;
    let colour = match marked {
        true => {
            // The block first, so the words lie on it.
            let block = rectangle(
                MARGIN,
                top - BLOCK_REACH,
                CONTENT_WIDTH,
                face.height() + 2 * BLOCK_REACH,
            );
            scene.fill(block, palette::MARKED);
            palette::ON_MARKED
        }
        false => palette::TEXT,
    };
    let baseline = top + face.baseline();
    for (index, switch) in set.iter().enumerate() {
        let room = rectangle(column_left(index), top, SWITCH_COLUMN, face.height());
        scene.text(Label::new(
            &switch.to_string(),
            face,
            column_centre(index),
            baseline,
            Align::Centre,
            room,
            colour,
        ));
    }
    let right = WIDTH as i32 - MARGIN;
    let volts_left = column_left(set.len());
    let room = rectangle(volts_left, top, right - volts_left, face.height());
    scene.text(Label::new(
        &format!("{volts} V"),
        face,
        right,
        baseline,
        Align::Right,
        room,
        colour,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;

    /// **The guide's table, whole**, every switch of every row as doc/usb_pd.png prints it,
    /// written out here a second time from the picture: a row swapped or a switch turned in
    /// [`TABLE`] would send someone to the wrong voltage, and fails here.
    #[test]
    fn the_table_is_the_guides() {
        let guide: [([u8; 3], u32); 5] = [
            ([0, 0, 0], 5),
            ([1, 1, 1], 9),
            ([1, 1, 0], 12),
            ([1, 0, 0], 15),
            ([1, 0, 1], 20),
        ];
        assert_eq!(TABLE, guide);
    }

    /// **The row the voltage matches is marked, and only it**: one block, behind that row's words,
    /// for each setting; none near no setting.
    #[test]
    fn the_matched_row_alone_is_marked() {
        for above_9v in [false, true] {
            for (_, volts) in TABLE {
                let shown = Switches {
                    supply_mv: Some(volts * 1000),
                    setting_v: Some(volts),
                };
                let laid = scene(&shown, content(above_9v));
                let mut blocks = Vec::new();
                for mark in laid.marks() {
                    if let crate::scene::Mark::Fill { area, colour } = mark {
                        if *colour == palette::MARKED {
                            blocks.push(*area);
                        }
                    }
                }
                assert_eq!(blocks.len(), 1, "{volts} V");
                // The block's words are the matched row's: its voltage among them, black.
                let wanted = format!("{volts} V");
                let mut on_block = 0;
                for label in laid.labels() {
                    let Some(ink) = label.ink() else {
                        continue;
                    };
                    if crate::scene::within(&ink, &blocks[0]) {
                        on_block += 1;
                        assert_eq!(label.colour(), palette::ON_MARKED);
                    }
                }
                // Three switches and the voltage.
                assert_eq!(on_block, 4, "{volts} V");
                assert!(laid
                    .labels()
                    .iter()
                    .any(|label| label.text() == wanted && label.colour() == palette::ON_MARKED));
            }
            let between = Switches {
                supply_mv: Some(7_120),
                setting_v: None,
            };
            let laid = scene(&between, content(above_9v));
            for mark in laid.marks() {
                if let crate::scene::Mark::Fill { colour, .. } = mark {
                    assert_ne!(*colour, palette::MARKED);
                }
            }
        }
    }
}
