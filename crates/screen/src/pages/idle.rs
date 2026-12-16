//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The idle screen**, between experiments: the supply's voltage, large, with its setting; the
//! weighed propeller; the card's space; the last experiment; the network's name, its clients and
//! the page's address, never the passphrase; a word for each boot check (protocol.md, "The
//! screen").
//!
//! ```text
//!   8.99 V                       setting      the voltage in the doubled face,
//!                                9 V          its setting beside it
//!   propeller          card free
//!   2.4 g              58.3 GB
//!   last 2026-12-06_1510_p08a
//!   Wi-Fi propeller_A1B2
//!   http://192.168.71.1/               1 client
//!   card    config.json  HX711                a word for each check: grey when found,
//!   INA226  SDP810       BMP280               black on an amber block when missing
//!   SHT45   QMI8658C     Wi-Fi
//! ```
//!
//! **What is not known says so.** No supply reading is "-" in place of the volts; a voltage that
//! matches no setting is "none" in amber, a charger the trigger's guide does not describe; no card
//! is "no card" in amber; the Wi-Fi off is "Wi-Fi off".

use embedded_graphics::primitives::Rectangle;

use super::{line_of, supply_row};
use crate::fonts::Face;
use crate::layout::{self, Paragraph, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::words;
use crate::{Idle, WIDTH};

/// The black between two columns.
const GAP: i32 = 8;

/// From a caption's tails to the top of the value under it.
const UNDER_CAPTION: i32 = 4;

/// The black between two lines of small text, and between two rows of the checks.
const LINE_GAP: i32 = 1;

/// The faces a line of names may take, largest first.
const LINE_FACES: [Face; 2] = [Face::Caption, Face::Small];

/// **The idle screen in `area`**: six rows spread down it.
pub fn scene<'a>(idle: &Idle<'a>, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    let last = last_experiment(idle.last_experiment);
    let words = check_words(idle);
    let grid = layout::grid(Face::Caption, &words, CONTENT_WIDTH);
    let check_pitch = Face::Caption.height() + LINE_GAP;
    let heights = [
        Face::Huge.cap_height(),
        pair_height(),
        last.height(),
        Face::Caption.height(),
        Face::Caption.height(),
        // No checks at all is no rows, not a row of minus one pixel.
        (grid.rows as i32 * check_pitch - LINE_GAP).max(0),
    ];
    let tops = layout::spread(area, &heights);

    supply_row(&mut scene, idle.supply_mv, idle.setting_v, tops[0]);
    propeller_and_card(&mut scene, idle, tops[1]);
    draw_last(&mut scene, &last, tops[2]);

    // The network: its name, or that it is off.
    let network_room = rectangle(MARGIN, tops[3], CONTENT_WIDTH, Face::Caption.height());
    let network = match idle.network {
        Some(name) => name,
        None => "off",
    };
    line_of(
        &mut scene,
        "Wi-Fi",
        network,
        &LINE_FACES,
        MARGIN,
        tops[3],
        network_room,
        palette::TEXT,
    );
    address_and_clients(&mut scene, idle, tops[4]);
    checks(&mut scene, idle, &grid, tops[5]);
    scene
}

/// **A caption over a value**: the caption's capitals and tails, a gap, the value's capitals and
/// tails -- 14 point over 24 point.
fn pair_height() -> i32 {
    Face::Caption.cap_height()
        + Face::Caption.descent()
        + UNDER_CAPTION
        + Face::Large.cap_height()
        + Face::Large.descent()
}

/// **The propeller's mass and the card's space**, each a caption over a value, side by side.
fn propeller_and_card(scene: &mut Scene, idle: &Idle, top: i32) {
    let column = (CONTENT_WIDTH - GAP) / 2;
    let mass = words::grams(idle.weighed_mass_g);
    let (card, card_colour) = match idle.card_free_mb {
        Some(megabytes) => (words::card_space(megabytes), palette::TEXT),
        None => ("no card".to_owned(), palette::AMBER),
    };
    let pairs = [
        ("propeller", mass, palette::TEXT, MARGIN),
        ("card free", card, card_colour, MARGIN + column + GAP),
    ];
    for (caption, value, colour, left) in pairs {
        let room = rectangle(left, top, column, pair_height());
        let caption_baseline = top + Face::Caption.cap_height();
        scene.text(Label::new(
            caption,
            Face::Caption,
            left,
            caption_baseline,
            Align::Left,
            room,
            palette::CAPTION,
        ));
        let value_baseline =
            caption_baseline + Face::Caption.descent() + UNDER_CAPTION + Face::Large.cap_height();
        let (face, text) = layout::fit_line(&[Face::Large, Face::Value], &value, column);
        scene.text(
            Label::new(&text, face, left, value_baseline, Align::Left, room, colour)
                .cut_from(&value),
        );
    }
}

/// **The last experiment laid out**: "last" and the experiment's words, wrapped onto two lines at
/// most, in 14 point or else 12, and cut only if two lines of 12 will not hold them.
struct Last {
    face: Face,
    /// Where the words start, right of "last ".
    indent: i32,
    words: Paragraph,
}

impl Last {
    fn height(&self) -> i32 {
        self.words.height()
    }
}

/// How many lines the last experiment may take.
const LAST_LINES: i32 = 2;

fn last_experiment(last: Option<&str>) -> Last {
    let text = match last {
        Some(text) => text,
        None => "none",
    };
    // Each face in turn, 14 point first: the first that holds the words whole is the one, and
    // failing both, the last -- 12 point, the words cut.
    let mut laid = last_in(LINE_FACES[0], text);
    for face in LINE_FACES {
        laid = last_in(face, text);
        // A guard clause: whole in this face.
        if !laid.words.was_cut() {
            return laid;
        }
    }
    laid
}

/// The last experiment's words in `face`: indented past "last ", wrapped onto [`LAST_LINES`].
fn last_in(face: Face, text: &str) -> Last {
    let indent = face.width("last") + face.advance();
    let height = LAST_LINES * (face.height() + LINE_GAP) - LINE_GAP;
    Last {
        face,
        indent,
        words: layout::paragraph(&[face], text, CONTENT_WIDTH - indent, height, LINE_GAP),
    }
}

/// "last" in grey, and the experiment's lines beside it in white -- grey for none.
fn draw_last(scene: &mut Scene, last: &Last, top: i32) {
    let face = last.face;
    let room = rectangle(MARGIN, top, CONTENT_WIDTH, last.height().max(face.height()));
    scene.text(Label::new(
        "last",
        face,
        MARGIN,
        top + face.baseline(),
        Align::Left,
        room,
        palette::CAPTION,
    ));
    let colour = match last.words.wanted.first() {
        Some(first) if first == "none" => palette::CAPTION,
        _ => palette::TEXT,
    };
    for (index, line) in last.words.lines.iter().enumerate() {
        let baseline = top + index as i32 * last.words.pitch + face.baseline();
        scene.text(
            Label::new(
                line,
                face,
                MARGIN + last.indent,
                baseline,
                Align::Left,
                room,
                colour,
            )
            .cut_from(&last.words.wanted[index]),
        );
    }
}

/// **The page's address at the left and the clients at the right**, in 14 point if both fit, else
/// 12, the address cut only if 12 will not hold it.
fn address_and_clients(scene: &mut Scene, idle: &Idle, top: i32) {
    let clients = words::count(idle.clients, "client", "clients");
    let address = match idle.address {
        Some(address) => address,
        None => "",
    };
    let mut face = Face::Small;
    for candidate in LINE_FACES {
        let needed = candidate.width(address) + candidate.advance() + candidate.width(&clients);
        if needed <= CONTENT_WIDTH {
            face = candidate;
            break;
        }
    }
    let room = rectangle(MARGIN, top, CONTENT_WIDTH, face.height());
    let baseline = top + face.baseline();
    let clients_label = Label::new(
        &clients,
        face,
        WIDTH as i32 - MARGIN,
        baseline,
        Align::Right,
        room,
        palette::CAPTION,
    );
    let address_room = CONTENT_WIDTH - clients_label.width() - face.advance();
    scene.text(clients_label);
    // A guard clause: with the Wi-Fi off there is no address to show.
    if address.is_empty() {
        return;
    }
    let text = crate::fonts::fit(face, address, address_room);
    scene.text(
        Label::new(
            &text,
            face,
            MARGIN,
            baseline,
            Align::Left,
            room,
            palette::TEXT,
        )
        .cut_from(address),
    );
}

/// The words of the checks, in the firmware's order.
fn check_words<'a>(idle: &Idle<'a>) -> Vec<&'a str> {
    let mut words = Vec::with_capacity(idle.checks.len());
    for check in idle.checks {
        words.push(check.part);
    }
    words
}

/// **A word for each check**, laid in the grid: grey when the part was found, black on an amber
/// block when it was not -- a block, not only a colour, so it reads as missing without telling
/// amber from grey.
fn checks(scene: &mut Scene, idle: &Idle, grid: &layout::Grid, top: i32) {
    let face = Face::Caption;
    let pitch = face.height() + LINE_GAP;
    for (index, check) in idle.checks.iter().enumerate() {
        let column = index % grid.columns;
        let row = (index / grid.columns) as i32;
        let left = MARGIN + grid.lefts[column];
        let cell_top = top + row * pitch;
        let room = rectangle(left, cell_top, grid.widths[column], face.height());
        let baseline = cell_top + face.baseline();
        let x = left + crate::scene::CHIP_PADDING;
        let label = match check.found {
            true => Label::new(
                check.part,
                face,
                x,
                baseline,
                Align::Left,
                room,
                palette::CAPTION,
            ),
            false => Label::new(
                check.part,
                face,
                x,
                baseline,
                Align::Left,
                room,
                palette::ON_AMBER,
            )
            .on(palette::AMBER),
        };
        scene.text(label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;
    use crate::Check;

    const EVERY_CHECK: [&str; 9] = [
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

    fn checks(found: bool) -> Vec<Check<'static>> {
        let mut checks = Vec::new();
        for part in EVERY_CHECK {
            checks.push(Check { part, found });
        }
        checks
    }

    /// **The longest of everything still fits, under the band**: every label inside its room.
    #[test]
    fn the_longest_idle_screen_fits_under_the_band() {
        let missing = checks(false);
        let idle = Idle {
            supply_mv: Some(20_050),
            setting_v: None,
            weighed_mass_g: Some(-123.4),
            card_free_mb: Some(63_912),
            last_experiment: Some("2026-12-06_1510_a_name_of_forty_characters_at_most_x"),
            network: Some("a_network_name_of_32_characters_"),
            clients: 4,
            address: Some("http://255.255.255.255/"),
            checks: &missing,
        };
        for above_9v in [false, true] {
            let laid = scene(&idle, content(above_9v));
            for label in laid.labels() {
                assert!(label.fits(), "{:?} in {:?}", label.text(), label.room());
            }
        }
    }
}
