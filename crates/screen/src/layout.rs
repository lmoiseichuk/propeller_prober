//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Where things go**: the margins, the room under the band above 9 V, rows spread down the
//! screen, a line set in the largest face it fits, a paragraph wrapped into its room, and words
//! laid in a grid.
//!
//! **Measured, never counted by eye.** Every choice here asks the face how wide its text is
//! ([`Face::width`]), so a layout that fits in the preview fits on the glass: the preview reports
//! every label's width against its room, and fails on any that does not fit.

use crate::fonts::{self, Face};
use crate::scene::{rectangle, CHIP_PADDING};
use crate::{HEIGHT, WIDTH};
use embedded_graphics::primitives::Rectangle;

/// The black left at the screen's left and right edges, in pixels.
pub const MARGIN: i32 = 8;

/// The width inside the margins: 304 pixels.
pub const CONTENT_WIDTH: i32 = WIDTH as i32 - 2 * MARGIN;

/// **The band above 9 V**, in rows from the top (pages/alarm.rs): every page lays itself out under
/// it while it stands.
pub const ALARM_HEIGHT: i32 = 24;

/// **The rows a page has**: the whole screen, or the screen under the band above 9 V.
pub fn content(above_9v: bool) -> Rectangle {
    let top = match above_9v {
        true => ALARM_HEIGHT,
        false => 0,
    };
    rectangle(0, top, WIDTH as i32, HEIGHT as i32 - top)
}

/// **Rows of the given heights spread down `area`**, the room they leave shared out evenly: as
/// much above the first as between any two and below the last. Answers each row's top.
///
/// Whole pixels: the room is shared out by multiplying before dividing, so the remainder pixels
/// land one each in the first gaps rather than all in the last. A page whose rows need more than
/// `area` gets no gaps at all, and the preview reports what strays.
pub fn spread(area: Rectangle, heights: &[i32]) -> Vec<i32> {
    let mut needed = 0;
    for height in heights {
        needed += height;
    }
    let spare = (area.size.height as i32 - needed).max(0);
    let gaps = heights.len() as i32 + 1;
    let mut tops = Vec::with_capacity(heights.len());
    let mut used = 0;
    for (index, height) in heights.iter().enumerate() {
        let gap_before = spare * (index as i32 + 1) / gaps;
        tops.push(area.top_left.y + used + gap_before);
        used += height;
    }
    tops
}

/// **`text` in the first of `faces` it fits whole across `width`** -- the faces listed largest
/// first -- or, if it fits none, in the last, cut to fit ([`fonts::fit`]). Answers the face and
/// the text to draw.
pub fn fit_line(faces: &[Face], text: &str, width: i32) -> (Face, String) {
    for face in faces {
        if face.width(text) <= width {
            return (*face, text.to_owned());
        }
    }
    // `last()` answers `None` for an empty list; the smallest face there is stands in.
    let face = match faces.last() {
        Some(face) => *face,
        None => Face::Small,
    };
    (face, fonts::fit(face, text, width))
}

/// **`text` broken into lines no wider than `width` in `face`**, at spaces; a word wider than a
/// line on its own is broken too, after a `_`, `-`, `/`, `.`, `,` or `:` if one falls in the
/// line's second half, else wherever the line is full.
pub fn wrap(face: Face, text: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    // `split_whitespace` hands out the words, any run of spaces between them one break.
    for word in text.split_whitespace() {
        let candidate = match line.is_empty() {
            true => word.to_owned(),
            false => format!("{line} {word}"),
        };
        // A guard clause: the word joins the line it fits on.
        if face.width(&candidate) <= width {
            line = candidate;
            continue;
        }
        // It does not: the line so far is done, and the word starts the next -- in pieces, if it
        // is wider than a whole line.
        if !line.is_empty() {
            lines.push(line);
        }
        let mut rest: String = word.to_owned();
        while face.width(&rest) > width {
            let (head, tail) = break_word(face, &rest, width);
            lines.push(head);
            rest = tail;
        }
        line = rest;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// **A word too wide for a line, broken in two**: the longest start of it that fits `width`,
/// ending after a `_`, `-`, `/`, `.`, `,` or `:` if one falls in its second half, and the rest.
/// At least one character goes into the first part, so breaking always moves on, even in a room
/// narrower than a character.
fn break_word(face: Face, word: &str, width: i32) -> (String, String) {
    let characters: Vec<char> = word.chars().collect();
    // How many characters fit, at least one.
    let mut fitting = 0;
    while fitting < characters.len() {
        let candidate: String = characters[..fitting + 1].iter().collect();
        if face.width(&candidate) > width {
            break;
        }
        fitting += 1;
    }
    let fitting = fitting.max(1);
    // A gentler place to break: the last joining mark in the second half of what fits.
    let mut cut = fitting;
    for index in (fitting / 2..fitting).rev() {
        match characters[index] {
            '_' | '-' | '/' | '.' | ',' | ':' => {
                cut = index + 1;
                break;
            }
            _ => {}
        }
    }
    let head: String = characters[..cut].iter().collect();
    let tail: String = characters[cut..].iter().collect();
    (head, tail)
}

/// **A paragraph laid into a room**: its face, its lines, and whether it was cut to fit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paragraph {
    pub face: Face,
    pub lines: Vec<String>,
    /// What each line wanted to say: the same as `lines`, but for the last line of a cut
    /// paragraph, which wanted the rest of the text -- and, when not even one line had room, the
    /// whole text as the one entry, with no line drawn for it.
    pub wanted: Vec<String>,
    /// From one line's top to the next one's.
    pub pitch: i32,
}

impl Paragraph {
    /// Its height, from the first line's top to the last line's foot.
    pub fn height(&self) -> i32 {
        match self.lines.len() {
            0 => 0,
            count => (count as i32 - 1) * self.pitch + self.face.height(),
        }
    }

    /// Whether anything was cut to make it fit.
    pub fn was_cut(&self) -> bool {
        self.lines != self.wanted
    }
}

/// **`text` wrapped into `width` x `height` in the first of `faces` whose lines all fit** -- the
/// faces listed largest first -- each line `gap` rows below the one above. If it fits in none,
/// the last face's lines are kept as far as they fit and the last one kept ends in the ellipsis.
pub fn paragraph(faces: &[Face], text: &str, width: i32, height: i32, gap: i32) -> Paragraph {
    for face in faces {
        let lines = wrap(*face, text, width);
        let laid = Paragraph {
            face: *face,
            wanted: lines.clone(),
            lines,
            pitch: face.height() + gap,
        };
        if laid.height() <= height {
            return laid;
        }
    }
    let face = match faces.last() {
        Some(face) => *face,
        None => Face::Small,
    };
    let pitch = face.height() + gap;
    let all = wrap(face, text, width);
    // How many lines fit: the first takes the face's height, each after it a pitch.
    let mut room_for = 0;
    while room_for < all.len() && room_for as i32 * pitch + face.height() <= height {
        room_for += 1;
    }
    let mut lines: Vec<String> = all[..room_for].to_vec();
    let mut wanted = lines.clone();
    // The last line kept ends in the ellipsis, cut further if it has to be, so the reader sees
    // that more was meant; what it wanted is the rest of the text, for the preview's report --
    // `join(" ")` puts the lines after it back together.
    if let Some(last) = lines.last_mut() {
        *last = fonts::fit(face, &format!("{last}{}", fonts::ELLIPSIS), width);
        if let Some(wanted_last) = wanted.last_mut() {
            *wanted_last = all[room_for - 1..].join(" ");
        }
    }
    // A room lower than one line keeps none: what was wanted is kept all the same, as one entry
    // that no line stands for, so that `was_cut` still says the text was cut.
    if lines.is_empty() && !all.is_empty() {
        wanted.push(all.join(" "));
    }
    Paragraph {
        face,
        lines,
        wanted,
        pitch,
    }
}

/// **Words laid in a grid**: each word's column and row, how many columns, and each column's left
/// edge -- reading across the rows, the first word at the top left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub columns: usize,
    pub rows: usize,
    /// Each column's left edge, from the grid's left: where its words' blocks start.
    pub lefts: Vec<i32>,
    /// Each column's width: its widest word's block.
    pub widths: Vec<i32>,
    /// The whole grid's width.
    pub width: i32,
}

/// The black between two columns of a grid, in pixels, beyond their words' blocks.
pub const GRID_GAP: i32 = 6;

/// **`words` in `face` laid in the most columns that fit `width`** -- every word on a block
/// [`CHIP_PADDING`] wider than it each side, columns as wide as their widest block and
/// [`GRID_GAP`] apart -- filled row by row. One column if even two do not fit.
pub fn grid(face: Face, words: &[&str], width: i32) -> Grid {
    let count = words.len().max(1);
    for columns in (1..=count).rev() {
        let laid = grid_of(face, words, columns);
        // A guard clause: the most columns that fit win; one column is taken whatever it needs.
        if laid.width <= width || columns == 1 {
            return laid;
        }
    }
    grid_of(face, words, 1)
}

/// `words` in `columns` columns, filled row by row.
fn grid_of(face: Face, words: &[&str], columns: usize) -> Grid {
    let rows = words.len().div_ceil(columns);
    let mut widths = vec![0; columns];
    for (index, word) in words.iter().enumerate() {
        let column = index % columns;
        let block = face.width(word) + 2 * CHIP_PADDING;
        widths[column] = widths[column].max(block);
    }
    let mut lefts = Vec::with_capacity(columns);
    let mut left = 0;
    for column_width in &widths {
        lefts.push(left);
        left += column_width + GRID_GAP;
    }
    Grid {
        columns,
        rows,
        lefts,
        widths,
        width: (left - GRID_GAP).max(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Rows spread evenly**: 100 rows of room and two rows of 20 leave 60, three gaps of 20.
    #[test]
    fn rows_share_the_room_evenly() {
        let area = rectangle(0, 10, 320, 100);
        assert_eq!(spread(area, &[20, 20]), vec![30, 70]);
        // Remainders go to the first gaps: 61 spare over three gaps is 20, 20, 21.
        assert_eq!(spread(area, &[20, 19]), vec![30, 70]);
        // Too much for the room: no gaps, rows end to end.
        assert_eq!(spread(area, &[80, 80]), vec![10, 90]);
    }

    #[test]
    fn a_line_takes_the_largest_face_it_fits() {
        let (face, text) = fit_line(&[Face::Caption, Face::Small], "propeller_A1B2", 140);
        assert_eq!((face, text.as_str()), (Face::Caption, "propeller_A1B2"));
        let (face, text) = fit_line(&[Face::Caption, Face::Small], "propeller_A1B2", 139);
        assert_eq!((face, text.as_str()), (Face::Small, "propeller_A1B2"));
        let (face, text) = fit_line(&[Face::Caption, Face::Small], "propeller_A1B2", 60);
        assert_eq!((face, text.as_str()), (Face::Small, "prop..."));
    }

    /// **Wrapping at spaces, and inside a long word at a joining mark**: every line within the
    /// width, and nothing lost.
    #[test]
    fn wrapping_keeps_every_line_inside_and_every_character() {
        let text = "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM.";
        let lines = wrap(Face::Value, text, 150);
        for line in &lines {
            assert!(Face::Value.width(line) <= 150, "{line}");
        }
        assert_eq!(lines.join(" "), text);
        // A long id breaks after an underscore in the line's second half: twenty characters fit
        // in 200 pixels, and the last underscore among them is the eighteenth.
        let lines = wrap(
            Face::Caption,
            "2026-12-06_1510_a_very_long_experiment_name",
            200,
        );
        assert_eq!(lines[0], "2026-12-06_1510_a_");
        assert_eq!(
            lines.concat(),
            "2026-12-06_1510_a_very_long_experiment_name"
        );
        // A room narrower than a character still moves on, a character a line.
        assert_eq!(wrap(Face::Caption, "abc", 5), vec!["a", "b", "c"]);
    }

    /// **A paragraph takes the largest face it fits, and is cut only when the smallest will not
    /// hold it**, its last line then ending in the ellipsis.
    #[test]
    fn a_paragraph_fits_or_says_it_was_cut() {
        let text =
            "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, \
                    point 11. Unplug the charger to inspect the propeller.";
        let laid = paragraph(
            &[Face::Large, Face::Value, Face::Caption],
            text,
            304,
            200,
            2,
        );
        assert!(!laid.was_cut());
        assert!(laid.height() <= 200);
        let cut = paragraph(&[Face::Value], text, 304, 50, 2);
        assert!(cut.was_cut());
        assert!(cut.height() <= 50);
        assert!(cut.lines.last().expect("a line").ends_with("..."));
        for line in &cut.lines {
            assert!(Face::Value.width(line) <= 304, "{line}");
        }
        // Too low for a single line: nothing drawn, and still reported as cut.
        let none = paragraph(&[Face::Value], text, 304, 10, 2);
        assert!(none.lines.is_empty());
        assert_eq!(none.height(), 0);
        assert!(none.was_cut());
        // And no text at all is nothing cut.
        assert!(!paragraph(&[Face::Value], "", 304, 10, 2).was_cut());
    }

    /// **The nine checks in three columns** in 14 point: the widest, config.json, sets the middle
    /// column.
    #[test]
    fn the_checks_fall_into_three_columns() {
        let words = [
            "card",
            "config.json",
            "HX711",
            "INA226",
            "SDP810",
            "BMP280",
            "SHT45",
            "QMI8658C",
            "Wi-Fi",
        ];
        let laid = grid(Face::Caption, &words, CONTENT_WIDTH);
        assert!(laid.columns >= 3, "{laid:?}");
        assert!(laid.width <= CONTENT_WIDTH);
        let narrow = grid(Face::Caption, &words, 100);
        assert_eq!(narrow.columns, 1);
    }
}
