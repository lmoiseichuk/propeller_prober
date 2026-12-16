//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The vibration sensor's axes in the stand's** (protocol.md, "config.json",
//! `stand.vibration_axes`, and "Vibration"; stand.md, "The holder, the cell and the support"): for
//! each of the stand's x, y and z in turn, the sensor's axis that lies along it, and whether it
//! points the other way. config.json writes them as three words, `-x,y,-z` as stand.md mounts the
//! sensor.
//!
//! **One rule for that text**, [`Axes::read`]: `config set`'s check of a typed set
//! ([`crate::members::check`]), the board's reading of its copy of the device's config.json, and
//! its reading of an experiment's for Retry by id (the firmware's config.rs) all go through it, so
//! that no two of them can come to disagree about which texts are axes. [`Axes::stand`] then turns
//! each of the sensor's samples into the stand's axes, as the firmware's tower.rs writes the
//! vibration files, and [`FIXED_AXES`] is the set the board falls back to.
//!
//! **A right-handed set only.** The sensor's axes are right-handed, and so are the stand's, so the
//! turn from one to the other is a rotation, whose matrix has a determinant of +1. The matrix has
//! one ±1 in each row and each column, so its determinant is the sign of the axes' order -- +1 for
//! an even number of swaps from `x,y,z` -- times −1 for each axis turned round: `-x,y,-z` is +1;
//! `x,y,-z` is −1, a mirror, which no mounting gives, so a typing mistake.

/// **The sensor's axes in the stand's**: for each of the stand's x, y and z, the sensor's axis and
/// whether it is turned round. The fields are private, so that every `Axes` comes from
/// [`Axes::read`] or is [`FIXED_AXES`], and is right-handed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    source: [usize; 3],
    negate: [bool; 3],
}

/// **Why a text is not axes the board reads** ([`Axes::read`]): `config set` words the two
/// differently, as the operator mends them differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not three words separated by commas, each of x, y and z once, with an optional `-` before
    /// it.
    NotTheForm,
    /// Each axis once, but a left-handed set: a mirror, which no mounting gives.
    LeftHanded,
}

/// **The vibration sensor's axes as stand.md mounts it**, `-x,y,-z`: its x and z turned round, its
/// y the stand's. The board writes the vibration files in them until the card's config.json is
/// read, and while its `stand.vibration_axes` cannot be taken (the firmware's console.rs says why).
pub const FIXED_AXES: Axes = Axes {
    source: [0, 1, 2],
    negate: [true, false, true],
};

impl Axes {
    /// **The axes from config.json's form**, `-x,y,-z`: three words separated by commas, each of
    /// the sensor's x, y and z once, a `-` before one turned round, spaces around each word allowed
    /// -- a phone's keyboard puts one after a comma -- and **a right-handed set** (the module's
    /// comment says why). `Err` says what was missed: the form, or the hand.
    pub fn read(text: &str) -> Result<Axes, Refused> {
        let words: Vec<&str> = text.split(',').collect();
        if words.len() != 3 {
            return Err(Refused::NotTheForm);
        }
        let mut source = [0usize; 3];
        let mut negate = [false; 3];
        let mut used = [false; 3];
        for (index, word) in words.iter().enumerate() {
            let word = word.trim();
            // `strip_prefix` answers the rest of the word when it begins with `-`, and `None` when
            // it does not.
            let (turned, axis) = match word.strip_prefix('-') {
                Some(axis) => (true, axis),
                None => (false, word),
            };
            let sensor = match axis {
                "x" => 0,
                "y" => 1,
                "z" => 2,
                _ => return Err(Refused::NotTheForm),
            };
            if used[sensor] {
                return Err(Refused::NotTheForm);
            }
            used[sensor] = true;
            source[index] = sensor;
            negate[index] = turned;
        }
        let axes = Axes { source, negate };
        match axes.determinant() {
            1 => Ok(axes),
            _ => Err(Refused::LeftHanded),
        }
    }

    /// **The same rule, the axes alone**: those [`Axes::read`] answers, `None` for any text it
    /// refuses, a mirror such as `x,y,-z` among them -- for a caller that falls back on any
    /// refusal and takes its words from `config set`'s check, as the firmware's config.rs does.
    pub fn parse(text: &str) -> Option<Axes> {
        match Axes::read(text) {
            Ok(axes) => Some(axes),
            Err(_) => None,
        }
    }

    /// **The axes in config.json's form**, `-x,y,-z`, as [`crate::members::check`] keeps a typed
    /// set, with no spaces: for each of the stand's axes, the sensor's axis along it, `-` before
    /// one turned round. Retry by id compares the axes in use with an experiment's in this form
    /// ([`crate::members::InUse`]), and names both.
    pub fn text(&self) -> String {
        let names = ["x", "y", "z"];
        let mut words = Vec::new();
        for index in 0..3 {
            let mark = match self.negate[index] {
                true => "-",
                false => "",
            };
            words.push(format!("{mark}{}", names[self.source[index]]));
        }
        words.join(",")
    }

    /// **A sample in the stand's axes.** −32,768 turned round would not fit an `i16`:
    /// `saturating_neg` makes it 32,767, as full scale it was.
    pub fn stand(&self, sensor: [i16; 3]) -> [i16; 3] {
        let mut stand = [0i16; 3];
        for index in 0..3 {
            let value = sensor[self.source[index]];
            stand[index] = match self.negate[index] {
                true => value.saturating_neg(),
                false => value,
            };
        }
        stand
    }

    /// **The determinant of the turn from the sensor's axes to the stand's**: +1 for a rotation,
    /// −1 for a mirror -- −1 for each axis turned round, and −1 for each pair of axes out of order,
    /// one swap each.
    fn determinant(&self) -> i32 {
        let mut sign = 1;
        // `for` over an array takes its items by value, each a `bool`, which is `Copy`.
        for turned in self.negate {
            if turned {
                sign = -sign;
            }
        }
        // Every pair, each once: (0, 1), (0, 2), (1, 2).
        for first in 0..3 {
            for second in first + 1..3 {
                if self.source[first] > self.source[second] {
                    sign = -sign;
                }
            }
        }
        sign
    }
}
