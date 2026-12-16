//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The vibration sensor's axes in the stand's** (protocol.md, "config.json",
//! `stand.vibration_axes`; stand.md, "The holder, the cell and the support"): stand.md's `-x,y,-z`
//! read and written back; a sample turned into the stand's axes on each axis, −32,768 turned round
//! saturating; spaces around each word allowed; a repeated axis, two words, four, an unknown letter
//! refused as not the form; a left-handed set refused as a mirror; and every one of the 48 signed
//! orders of x, y and z judged against its matrix's determinant, worked here another way than the
//! module works it, with `config set`'s check agreeing on each.

use experiment::axes::{Axes, Refused, FIXED_AXES};
use experiment::members::{self, Value};

/// **`-x,y,-z`**: the stand's x is the sensor's turned round, y as it is, z turned round; −32,768
/// turned round saturates; the text back in config.json's form, its spaces gone.
#[test]
fn the_stands_axes() {
    let axes = Axes::parse("-x,y,-z").expect("valid");
    assert_eq!(axes, FIXED_AXES);
    assert_eq!(axes.stand([100, 200, -2048]), [-100, 200, 2048]);
    assert_eq!(axes.stand([i16::MIN, 0, 0]), [i16::MAX, 0, 0]);
    assert_eq!(FIXED_AXES.text(), "-x,y,-z");
    let swapped = Axes::parse("y, -x, z").expect("valid");
    assert_eq!(swapped.stand([1, 2, 3]), [2, -1, 3]);
    assert_eq!(swapped.text(), "y,-x,z");
    assert_eq!(Axes::parse("x,x,z"), None);
    assert_eq!(Axes::parse("x,y"), None);
    assert_eq!(Axes::parse("x,y,w"), None);
}

/// **A left-handed set is a mirror**, which no mounting gives: refused by `parse`, and by `read`,
/// which says so -- one axis turned round from a right-handed set, two axes swapped, all three
/// turned round, spaces or not.
#[test]
fn a_left_handed_set_is_refused_as_a_mirror() {
    for text in [
        "x,y,-z",
        "y,x,z",
        "-x,-y,-z",
        "-x,y,z",
        "z,y,x",
        " x , y , -z ",
    ] {
        assert_eq!(Axes::read(text), Err(Refused::LeftHanded), "{text:?}");
        assert_eq!(Axes::parse(text), None, "{text:?}");
    }
}

/// **Spaces around each word are allowed**, a tab and a line end too, and gone from the text
/// written back; a space inside a word is not one.
#[test]
fn spaces_around_each_word_are_allowed() {
    for text in [" -x , y , -z ", "-x,y,-z ", "\t-x,\ty,\n-z", "  -x,y,  -z"] {
        assert_eq!(Axes::parse(text), Some(FIXED_AXES), "{text:?}");
        match Axes::read(text) {
            Ok(axes) => assert_eq!(axes.text(), "-x,y,-z", "{text:?}"),
            Err(refused) => panic!("{text:?}: {refused:?}"),
        }
    }
    for text in ["- x,y,-z", "-x,y,- z", "-x,y,-z z"] {
        assert_eq!(Axes::read(text), Err(Refused::NotTheForm), "{text:?}");
    }
}

/// **Not the form**: a repeated axis, two words or four, an unknown letter, a capital, a `+`, two
/// `-`, another separator, nothing at all -- each refused as not the form, never as a mirror.
#[test]
fn what_is_not_the_form_is_refused_as_such() {
    for text in [
        "x,x,z", "-y,y,z", "z,-z,x", "x,y", "x,y,z,x", "x,y,", "x,y,w", "a,b,c", "X,Y,Z", "+x,y,z",
        "--x,y,-z", "x;y;z", "x y z", "xyz", "", ",",
    ] {
        assert_eq!(Axes::read(text), Err(Refused::NotTheForm), "{text:?}");
        assert_eq!(Axes::parse(text), None, "{text:?}");
    }
}

/// **`stand` on each axis**: stand.md's mounting takes the sensor's x to the stand's −x, its y to
/// y, its z to −z; −32,768 on an axis turned round becomes 32,767, as full scale it was, and stays
/// −32,768 on one that is not; a set that moves the axes round moves the samples with them.
#[test]
fn stand_on_each_axis_and_on_the_most_negative_count() {
    assert_eq!(FIXED_AXES.stand([1, 0, 0]), [-1, 0, 0]);
    assert_eq!(FIXED_AXES.stand([0, 1, 0]), [0, 1, 0]);
    assert_eq!(FIXED_AXES.stand([0, 0, 1]), [0, 0, -1]);
    assert_eq!(
        FIXED_AXES.stand([i16::MIN; 3]),
        [i16::MAX, i16::MIN, i16::MAX]
    );
    assert_eq!(
        FIXED_AXES.stand([i16::MAX; 3]),
        [-i16::MAX, i16::MAX, -i16::MAX]
    );
    let rotated = Axes::parse("z,x,y").expect("a rotation");
    assert_eq!(rotated.stand([1, 2, 3]), [3, 1, 2]);
    assert_eq!(rotated.stand([i16::MIN, 0, 0]), [0, i16::MIN, 0]);
    let turned = Axes::parse("-z,-x,y").expect("a rotation");
    assert_eq!(
        turned.stand([i16::MIN, 5, i16::MIN]),
        [i16::MAX, i16::MAX, 5]
    );
}

/// **A 3 × 3 determinant by the rule of Sarrus**: the three products down to the right, less the
/// three down to the left -- another way to the module's count of swaps and turns.
fn sarrus(matrix: &[[i32; 3]; 3]) -> i32 {
    let right = matrix[0][0] * matrix[1][1] * matrix[2][2]
        + matrix[0][1] * matrix[1][2] * matrix[2][0]
        + matrix[0][2] * matrix[1][0] * matrix[2][1];
    let left = matrix[0][2] * matrix[1][1] * matrix[2][0]
        + matrix[0][0] * matrix[1][2] * matrix[2][1]
        + matrix[0][1] * matrix[1][0] * matrix[2][2];
    right - left
}

/// **Every signed order of x, y and z**, 6 orders times 8 ways to turn them round, 48 texts: each
/// taken exactly when its matrix -- row i the stand's axis i, a ±1 in the column of the sensor's
/// axis along it -- has a determinant of +1, which half of them have. Each one taken is written
/// back as typed, kept so by `config set`'s check, and turns a sample on each of the sensor's axes,
/// 1,000 counts or −32,768, into the stand's axis it lies along, turned round or not; each one
/// refused is a mirror to `config set` too.
#[test]
fn every_signed_order_is_taken_exactly_when_it_is_a_rotation() {
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let names = ["x", "y", "z"];
    let name = "stand.vibration_axes";
    let mut rotations = 0;
    for order in orders {
        // Bit i of `turns` turns the stand's axis i round: 0 to 7 is every way of turning them.
        for turns in 0..8 {
            let mut matrix = [[0i32; 3]; 3];
            let mut turned = [false; 3];
            let mut words = Vec::new();
            for index in 0..3 {
                turned[index] = turns & (1 << index) != 0;
                let (sign, mark) = match turned[index] {
                    true => (-1, "-"),
                    false => (1, ""),
                };
                matrix[index][order[index]] = sign;
                words.push(format!("{mark}{}", names[order[index]]));
            }
            let text = words.join(",");
            match sarrus(&matrix) {
                1 => {
                    rotations += 1;
                    let axes = match Axes::read(&text) {
                        Ok(axes) => axes,
                        Err(refused) => panic!("{text}: {refused:?}"),
                    };
                    assert_eq!(axes.text(), text);
                    assert_eq!(members::check(name, &text), Ok(Value::Text(text.clone())));
                    for stand_axis in 0..3 {
                        let sensor_axis = order[stand_axis];
                        for (value, turned_round) in [(1_000i16, -1_000i16), (i16::MIN, i16::MAX)] {
                            let mut sample = [0i16; 3];
                            sample[sensor_axis] = value;
                            let mut expected = [0i16; 3];
                            expected[stand_axis] = match turned[stand_axis] {
                                true => turned_round,
                                false => value,
                            };
                            assert_eq!(axes.stand(sample), expected, "{text}, {sample:?}");
                        }
                    }
                }
                -1 => {
                    assert_eq!(Axes::read(&text), Err(Refused::LeftHanded), "{text}");
                    assert_eq!(
                        members::check(name, &text),
                        Err(format!("stand.vibration_axes takes a right-handed set, and {text} is left-handed, a mirror: turn one axis round, or swap two"))
                    );
                }
                other => panic!("{text}: a determinant of {other}"),
            }
        }
    }
    assert_eq!(rotations, 24);
}

/// **axes.rs's interface, held still** (tests/types.rs says how): the rule with its refusal and
/// without, the text, the sample in the stand's axes, and stand.md's set.
#[test]
fn axes_keeps_its_signatures() {
    let _: fn(&str) -> Result<Axes, Refused> = Axes::read;
    let _: fn(&str) -> Option<Axes> = Axes::parse;
    let _: fn(&Axes) -> String = Axes::text;
    let _: fn(&Axes, [i16; 3]) -> [i16; 3] = Axes::stand;
    let _: Axes = FIXED_AXES;
    let _ = [Refused::NotTheForm, Refused::LeftHanded];
}
