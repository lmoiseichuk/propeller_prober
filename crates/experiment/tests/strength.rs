//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The speed limit of a printed propeller** (readme.md, "Printed-propeller strength"): PLA's tip
//! speed, readme.md's table at 50, 75 and 100 mm, another material scaled by the square root of
//! strength over density, and the answer for a size or a material that cannot be worked out.

use experiment::strength::{self, Material, PLA, SAFETY_FACTOR};

/// Rounded to the hundred, as readme.md's table writes the limits.
fn to_the_hundred(rpm: f32) -> f32 {
    (rpm / 100.0).round() * 100.0
}

/// **PLA's tip stays under 77.8 m/s** at a safety factor of 4: readme.md's "78 m/s (computed)".
#[test]
fn the_tip_of_a_pla_propeller_stays_under_77_8_metres_per_second() {
    assert_eq!(PLA.layer_strength_mpa, 15.0);
    assert_eq!(PLA.density_g_cm3, 1.24);
    assert_eq!(SAFETY_FACTOR, 4.0);
    let tip = strength::tip_speed_limit_metres_per_second(PLA);
    assert_eq!((tip * 10.0).round() / 10.0, 77.8);
    assert_eq!(tip.round(), 78.0);
    // Worked by hand: √(2 × 15,000,000 Pa ÷ 4 ÷ 1,240 kg/m³) = √6,048.4 = 77.771 m/s.
    assert!((tip - 77.771).abs() < 0.001, "{tip}");
}

/// **readme.md's table**: 29,700, 19,800 and 14,900 RPM at 50, 75 and 100 mm, rounded to the
/// hundred from the crate's 29,706, 19,804 and 14,853.
#[test]
fn pla_at_50_75_and_100_mm() {
    let at_50 = strength::speed_limit_rpm(50.0, PLA);
    let at_75 = strength::speed_limit_rpm(75.0, PLA);
    let at_100 = strength::speed_limit_rpm(100.0, PLA);
    assert_eq!(at_50.round(), 29_706.0);
    assert_eq!(at_75.round(), 19_804.0);
    assert_eq!(at_100.round(), 14_853.0);
    assert_eq!(to_the_hundred(at_50), 29_700.0);
    assert_eq!(to_the_hundred(at_75), 19_800.0);
    assert_eq!(to_the_hundred(at_100), 14_900.0);
}

/// **The example's top is inside the limit**: 14,000 RPM at 100 mm, under 14,853.
#[test]
fn the_examples_top_is_under_its_limit() {
    assert!(14_000.0 < strength::speed_limit_rpm(100.0, PLA));
    assert!(15_000.0 > strength::speed_limit_rpm(100.0, PLA));
}

/// **The limit falls as the diameter grows**: the tip goes π × D a turn, so twice the diameter
/// halves the speed.
#[test]
fn twice_the_diameter_halves_the_limit() {
    let at_50 = strength::speed_limit_rpm(50.0, PLA);
    let at_100 = strength::speed_limit_rpm(100.0, PLA);
    assert!((at_50 / at_100 - 2.0).abs() < 1e-5);
}

/// **Another material scales by √(strength ÷ density)**: four times PLA's strength doubles the
/// limit, four times its density halves it, and a typed PETG falls where the rule puts it.
#[test]
fn another_material_scales_with_the_square_root_of_strength_over_density() {
    let pla_at_100 = strength::speed_limit_rpm(100.0, PLA);

    let four_times_as_strong = Material {
        layer_strength_mpa: 60.0,
        density_g_cm3: 1.24,
    };
    let stronger = strength::speed_limit_rpm(100.0, four_times_as_strong);
    assert!((stronger / pla_at_100 - 2.0).abs() < 1e-5);

    let four_times_as_dense = Material {
        layer_strength_mpa: 15.0,
        density_g_cm3: 4.96,
    };
    let denser = strength::speed_limit_rpm(100.0, four_times_as_dense);
    assert!((denser / pla_at_100 - 0.5).abs() < 1e-5);

    // A PETG typed at setup, say 20 MPa across its layers and 1.27 g/cm³.
    let petg = Material {
        layer_strength_mpa: 20.0,
        density_g_cm3: 1.27,
    };
    let expected = pla_at_100 * ((20.0f32 / 1.27) / (15.0 / 1.24)).sqrt();
    let limit = strength::speed_limit_rpm(100.0, petg);
    assert!((limit - expected).abs() < 0.1, "{limit} against {expected}");
}

/// **What cannot be worked out refuses every top**: a diameter, a strength or a density of 0, a
/// negative one or a `NaN` gives a limit of 0, never an infinite one that any top would pass.
#[test]
fn a_size_or_a_material_that_is_not_positive_refuses_every_top() {
    assert_eq!(strength::speed_limit_rpm(0.0, PLA), 0.0);
    assert_eq!(strength::speed_limit_rpm(-100.0, PLA), 0.0);
    assert_eq!(strength::speed_limit_rpm(f32::NAN, PLA), 0.0);
    let no_density = Material {
        layer_strength_mpa: 15.0,
        density_g_cm3: 0.0,
    };
    assert_eq!(strength::tip_speed_limit_metres_per_second(no_density), 0.0);
    assert_eq!(strength::speed_limit_rpm(100.0, no_density), 0.0);
    let no_strength = Material {
        layer_strength_mpa: 0.0,
        density_g_cm3: 1.24,
    };
    assert_eq!(strength::speed_limit_rpm(100.0, no_strength), 0.0);
    let infinite = Material {
        layer_strength_mpa: f32::INFINITY,
        density_g_cm3: 1.24,
    };
    assert_eq!(strength::speed_limit_rpm(100.0, infinite), 0.0);
}

/// **strength.rs's interface, held still** (tests/types.rs says how): the printed propeller's
/// limit.
#[test]
fn strength_keeps_its_signatures() {
    use experiment::strength::{self, Material};
    let pla: Material = strength::PLA;
    let _: f32 = strength::SAFETY_FACTOR;
    let _: fn(Material) -> f32 = strength::tip_speed_limit_metres_per_second;
    let _: fn(f32, Material) -> f32 = strength::speed_limit_rpm;
    let _ = Material {
        layer_strength_mpa: pla.layer_strength_mpa,
        density_g_cm3: pla.density_g_cm3,
    };
}
