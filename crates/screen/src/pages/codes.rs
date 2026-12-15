//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The codes screen**: two QR codes side by side -- on the left the join code, which joins the
//! stand's Wi-Fi, on the right the page's code, which opens the home page -- and under them the
//! network's name, the page's address and the boot checks, "all parts found" or those missing.
//! Shown from a start until a client makes contact (protocol.md, "The screen").
//!
//! ```text
//!   +---------------------+  +-----------------+
//!   |  join code          |  |  page's code    |    white squares: each code and its quiet
//!   |  version 3, 29 x 29 |  |  version 2      |    zone of 4 modules, 4 pixels a module
//!   |  37 x 4 = 148 px    |  |  33 x 4 = 132   |
//!   +---------------------+  +-----------------+
//!   join propeller_A1B2
//!   open http://192.168.71.1/
//!   all parts found                                    the text from margin to margin
//! ```
//!
//! **Each code on its own white square**, its quiet zone of four modules round it as the standard
//! asks, and black between the two squares, so a phone held up to one reads that one and a person
//! sees two codes, not one wide one. Dark modules on light: not every reader takes the mirror
//! image.
//!
//! **4 pixels a module, or 3 for the longest settings -- computed, not chosen by hand.** Both codes
//! share one module size, the largest at which the two squares stand side by side inside the
//! margins, 304 pixels, and the text under them holds whole. With the defaults, versions 3 and 2,
//! that is 4 pixels: 148 + 8 + 132 = 288; version 4 still fits at 4, 164 + 8 + 132 = 304. Version
//! 5 at 4 pixels would be 180 + 8 + 132 = 320, too wide, so from version 5 the codes are drawn at
//! 3 pixels; version 10, the largest the firmware
//! asks for, at 3 is 195 + 8 + 99 = 302, and version 11 would not fit. A module of 3 pixels is
//! half a millimetre, which a phone reads from a hand's breadth. The codes go down to 3 pixels
//! for the text's sake too -- the band above 9 V and a long list of missing parts can leave a code
//! of 4 too little room under it -- but never below 3 for it: the codes come first.
//!
//! **The text in 14 point, or 12 where 14 has no room**, the same face for every line, its gaps
//! closed up before the face shrinks ([`plan`]). Only past all of that -- the longest settings
//! with the band above 9 V -- are lines left out, the last one kept ending in the ellipsis. The
//! passphrase is never shown: it is only ever inside the join code.

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::Point;
use embedded_graphics::primitives::Rectangle;

use crate::fonts::{self, Face};
use crate::layout::{self, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::qr::QrGrid;
use crate::scene::{rectangle, Align, Label, Mark, Scene};
use crate::{Check, Codes, WIDTH};

/// The quiet zone round each code, in modules: the four the standard asks for.
pub const QUIET_ZONE: i32 = 4;

/// The module sizes tried for the codes with their text whole, in pixels, largest first: 4 with
/// the defaults, 3 for the longest settings (the module's notes).
pub const MODULE_SIZES: [i32; 2] = [4, 3];

/// The module sizes when nothing holds the text whole: 3, the least the text may take the codes
/// down to, and below it only for a grid too large even for 3 pixels across -- past version 10,
/// which the firmware does not make -- to keep such a grid on the screen rather than off it.
const FALLBACK_MODULES: [i32; 3] = [3, 2, 1];

/// The black between the two codes' white squares, in pixels.
pub const CODE_GAP: i32 = 8;

/// The black between the squares' foot and the first line of text, and between two lines --
/// closed up to nothing before the text takes a smaller face.
const GAPS: [Gaps; 2] = [
    Gaps {
        under_codes: 4,
        between_lines: 1,
    },
    Gaps {
        under_codes: 0,
        between_lines: 0,
    },
];

/// The faces the text may take, largest first.
const FACES: [Face; 2] = [Face::Caption, Face::Small];

/// What the screen says when every boot check found its part.
pub const ALL_FOUND: &str = "all parts found";

/// The black under the codes and between the lines of text, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gaps {
    pub under_codes: i32,
    pub between_lines: i32,
}

/// **One line of text under the codes**: a grey caption and its value, or a line of the checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// "join" or "open"; none on the checks' lines.
    pub caption: Option<&'static str>,
    /// What is drawn after the caption.
    pub text: String,
    /// What was wanted there, before any cut.
    pub wanted: String,
    pub colour: Rgb565,
}

/// **The screen laid out**: the module size, the text's face and gaps, and the lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Pixels a module, both codes.
    pub module: i32,
    /// The face of every line of text.
    pub face: Face,
    pub gaps: Gaps,
    /// The lines drawn, in order: the join line, the open line, the checks.
    pub lines: Vec<Line>,
}

impl Plan {
    /// The text's height: every line, and the gaps between them.
    fn text_height(&self) -> i32 {
        match self.lines.len() {
            0 => 0,
            count => {
                count as i32 * self.face.height() + (count as i32 - 1) * self.gaps.between_lines
            }
        }
    }

    /// Whether any line was cut or left out.
    pub fn was_cut(&self) -> bool {
        for line in &self.lines {
            if line.text != line.wanted {
                return true;
            }
        }
        false
    }
}

/// The side of a code's white square at `module` pixels a module: the code and its quiet zone.
pub fn square(grid: &QrGrid, module: i32) -> i32 {
    (grid.size() as i32 + 2 * QUIET_ZONE) * module
}

/// The two squares side by side and the gap between them, in pixels.
pub fn across(codes: &Codes, module: i32) -> i32 {
    square(codes.join, module) + CODE_GAP + square(codes.page, module)
}

/// The taller square's side: the join code's, but measured, not assumed.
fn tallest(codes: &Codes, module: i32) -> i32 {
    square(codes.join, module).max(square(codes.page, module))
}

/// **The checks in words**: [`ALL_FOUND`], or "missing: " and the parts not found, by name, in the
/// order the firmware lists them.
pub fn checks_text(checks: &[Check]) -> String {
    let mut missing = Vec::new();
    for check in checks {
        if !check.found {
            missing.push(check.part);
        }
    }
    match missing.is_empty() {
        true => ALL_FOUND.to_owned(),
        false => format!("missing: {}", missing.join(", ")),
    }
}

/// **Every line wanted under the codes, in `face` across `width`**: "join" and the network's name,
/// "open" and the page's address -- each value cut if the line does not fit -- and the checks,
/// wrapped.
fn lines(codes: &Codes, face: Face, width: i32) -> Vec<Line> {
    let mut lines = Vec::new();
    for (caption, value) in [("join", codes.network), ("open", codes.address)] {
        // The value's room: the line's, less the caption and the space after it.
        let room = width - face.width(caption) - face.advance();
        lines.push(Line {
            caption: Some(caption),
            text: fonts::fit(face, value, room),
            wanted: value.to_owned(),
            colour: palette::TEXT,
        });
    }
    let checks = checks_text(codes.checks);
    let colour = match checks == ALL_FOUND {
        true => palette::TEXT,
        false => palette::AMBER,
    };
    for line in layout::wrap(face, &checks, width) {
        lines.push(Line {
            caption: None,
            wanted: line.clone(),
            text: line,
            colour,
        });
    }
    lines
}

/// **The largest module, then the largest face, then the widest gaps, that hold everything
/// whole** in `area`: the two codes side by side inside the margins, and every line under them.
/// Failing all of them, 3 pixels a module -- or fewer, for a grid past version 10 -- the smallest
/// face, no gaps, and the lines that do not fit left out, the last one kept ending in the
/// ellipsis.
pub fn plan(codes: &Codes, area: Rectangle) -> Plan {
    let height = area.size.height as i32;
    for module in MODULE_SIZES {
        let width = across(codes, module);
        // A guard clause: the two squares do not fit side by side at this size.
        if width > CONTENT_WIDTH {
            continue;
        }
        for face in FACES {
            for gaps in GAPS {
                let laid = Plan {
                    module,
                    face,
                    gaps,
                    lines: lines(codes, face, CONTENT_WIDTH),
                };
                let needed = tallest(codes, module) + gaps.under_codes + laid.text_height();
                if !laid.was_cut() && needed <= height {
                    return laid;
                }
            }
        }
    }
    // Nothing holds it all: the largest of the fallback sizes that fits across.
    let mut module = FALLBACK_MODULES[FALLBACK_MODULES.len() - 1];
    for size in FALLBACK_MODULES {
        if across(codes, size) <= CONTENT_WIDTH {
            module = size;
            break;
        }
    }
    let face = FACES[FACES.len() - 1];
    let gaps = GAPS[GAPS.len() - 1];
    let width = CONTENT_WIDTH;
    let mut wanted = lines(codes, face, width);
    // How many lines fit under the codes, none of them gapped.
    let rows = height - tallest(codes, module);
    let fit = (rows / face.height()).max(0) as usize;
    if fit < wanted.len() {
        // The lines left out, put together: what the last line kept stands for as well.
        let mut left_out = Vec::new();
        for line in &wanted[fit.saturating_sub(1)..] {
            left_out.push(line.wanted.clone());
        }
        wanted.truncate(fit);
        if let Some(last) = wanted.last_mut() {
            let room = match last.caption {
                Some(caption) => width - face.width(caption) - face.advance(),
                None => width,
            };
            last.text = fonts::fit(face, &format!("{}{}", last.text, fonts::ELLIPSIS), room);
            last.wanted = left_out.join(" / ");
        }
    }
    Plan {
        module,
        face,
        gaps,
        lines: wanted,
    }
}

/// **The codes screen in `area`**: the two squares centred across and the text under them, the
/// whole block centred down the room.
pub fn scene<'a>(codes: &Codes<'a>, area: Rectangle) -> Scene<'a> {
    let plan = plan(codes, area);
    let module = plan.module;
    let face = plan.face;
    let width = across(codes, module);
    let left = (WIDTH as i32 - width) / 2;
    let block = tallest(codes, module) + plan.gaps.under_codes + plan.text_height();
    let top = layout::spread(area, &[block])[0];

    let mut scene = Scene::new();
    // The two codes, each a white square with its dark modules over it.
    let page_left = left + square(codes.join, module) + CODE_GAP;
    for (grid, square_left) in [(codes.join, left), (codes.page, page_left)] {
        let side = square(grid, module);
        scene.fill(rectangle(square_left, top, side, side), palette::QR_LIGHT);
        let inset = QUIET_ZONE * module;
        scene.push(Mark::Code {
            grid,
            top_left: Point::new(square_left + inset, top + inset),
            module,
            colour: palette::QR_DARK,
        });
    }

    // The text under them, from the left margin to the right: as wide as the screen allows,
    // whatever the codes' width.
    let text_top = top + tallest(codes, module) + plan.gaps.under_codes;
    let pitch = face.height() + plan.gaps.between_lines;
    for (index, line) in plan.lines.iter().enumerate() {
        let line_top = text_top + index as i32 * pitch;
        let room = rectangle(MARGIN, line_top, CONTENT_WIDTH, face.height());
        let baseline = line_top + face.baseline();
        let mut x = MARGIN;
        if let Some(caption) = line.caption {
            let label = Label::new(
                caption,
                face,
                x,
                baseline,
                Align::Left,
                room,
                palette::CAPTION,
            );
            x += label.width() + face.advance();
            scene.text(label);
        }
        scene.text(
            Label::new(
                &line.text,
                face,
                x,
                baseline,
                Align::Left,
                room,
                line.colour,
            )
            .cut_from(&line.wanted),
        );
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;
    use crate::qr::join_text;

    fn all_found() -> [Check<'static>; 2] {
        [
            Check {
                part: "card",
                found: true,
            },
            Check {
                part: "HX711",
                found: true,
            },
        ]
    }

    /// **With the defaults, 4 pixels a module and 14 point** -- under the band above 9 V too, the
    /// gaps closed up.
    #[test]
    fn the_defaults_take_four_pixels_a_module() {
        let join = QrGrid::encode(&join_text("propeller_A1B2", "++A1B2++"), 10).expect("fits");
        let page = QrGrid::encode("http://192.168.71.1/", 10).expect("fits");
        let checks = all_found();
        let codes = Codes {
            join: &join,
            page: &page,
            network: "propeller_A1B2",
            address: "http://192.168.71.1/",
            checks: &checks,
        };
        assert_eq!(across(&codes, 4), 288);
        for above_9v in [false, true] {
            let laid = plan(&codes, content(above_9v));
            assert_eq!(
                (laid.module, laid.face),
                (4, Face::Caption),
                "above 9 V: {above_9v}"
            );
            assert!(!laid.was_cut());
            assert_eq!(laid.lines.len(), 3);
        }
    }

    /// **From version 5, 3 pixels a module, and version 10 still 3**: the longest settings keep
    /// their 3 pixels whatever the text needs.
    #[test]
    fn version_5_and_up_take_three_pixels() {
        let page = QrGrid::encode("http://192.168.71.1/", 10).expect("fits");
        let checks = all_found();
        for (text, version) in [
            (join_text(&"n".repeat(32), &"p".repeat(30)), 5),
            (join_text(&";".repeat(32), &"\\".repeat(63)), 10),
        ] {
            let join = QrGrid::encode(&text, 10).expect("fits");
            assert_eq!(join.version(), version);
            let codes = Codes {
                join: &join,
                page: &page,
                network: "n",
                address: "http://192.168.71.1/",
                checks: &checks,
            };
            for above_9v in [false, true] {
                assert_eq!(
                    plan(&codes, content(above_9v)).module,
                    3,
                    "version {version}"
                );
            }
            assert!(across(&codes, 3) <= CONTENT_WIDTH);
            assert!(across(&codes, 4) > CONTENT_WIDTH);
        }
    }

    #[test]
    fn the_checks_say_all_found_or_name_the_missing() {
        assert_eq!(checks_text(&all_found()), ALL_FOUND);
        let some = [
            Check {
                part: "card",
                found: false,
            },
            Check {
                part: "HX711",
                found: true,
            },
            Check {
                part: "SDP810",
                found: false,
            },
        ];
        assert_eq!(checks_text(&some), "missing: card, SDP810");
        assert_eq!(checks_text(&[]), ALL_FOUND);
    }
}
