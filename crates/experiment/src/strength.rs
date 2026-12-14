//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The speed limit of a printed propeller** (readme.md, "Printed-propeller strength"; a top
//! above it is refused, protocol.md, "Points"). A spinning blade pulls on its root with a stress of
//! about ρ × V_tip² ÷ 2, exact for a blade of constant section. For PLA, 1.24 g/cm³ and about
//! 15 MPa across its layers, a safety factor of 4 keeps the tip under 77.8 m/s at any size:
//! 29,706 RPM at 50 mm, 19,804 at 75 mm and 14,853 at 100 mm, readme.md's 29,700, 19,800 and
//! 14,900 once rounded to the hundred. For another material the limit scales with the square root
//! of layer strength over density, both typed at setup; none is assumed for PETG or ASA.
//!
//! **The arithmetic**: the stress allowed is the layers' strength ÷ the safety factor, so
//! ρ × V² ÷ 2 = σ ÷ 4 gives V = √(2 × σ ÷ (4 × ρ)); the tip moves π × D a turn, so the speed is
//! V ÷ (π × D) turns a second, × 60 a minute. It is worked in `f64` and given back as `f32`, as the
//! RPM a top is compared with.

use std::f64::consts::PI;

/// **What a print's strength rests on**: its strength across its layers and its density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub layer_strength_mpa: f32,
    pub density_g_cm3: f32,
}

/// **PLA**, the material assumed unless another's numbers are typed.
pub const PLA: Material = Material {
    layer_strength_mpa: 15.0,
    density_g_cm3: 1.24,
};

/// The stress at the root kept this many times under the layers' strength.
pub const SAFETY_FACTOR: f32 = 4.0;

/// Pascals in a megapascal.
const PASCALS_PER_MEGAPASCAL: f64 = 1_000_000.0;

/// kg/m³ in a g/cm³: a cubic metre holds 1,000,000 cm³, a kilogram 1,000 g.
const KILOGRAMS_PER_CUBIC_METRE_PER_GRAM_PER_CUBIC_CENTIMETRE: f64 = 1000.0;

/// Millimetres in a metre.
const MILLIMETRES_PER_METRE: f64 = 1000.0;

/// Seconds in a minute: RPM are turns a minute.
const SECONDS_PER_MINUTE: f64 = 60.0;

/// **The fastest a blade's tip may go**, in metres per second: 77.8 for PLA.
///
/// A material without a strength and a density both above zero has no limit to give, and the
/// answer is then 0, which refuses every top: never a division by zero that would make the limit
/// infinite and let any top pass.
pub fn tip_speed_limit_metres_per_second(material: Material) -> f32 {
    tip_speed_limit(material) as f32
}

/// **The speed limit of a propeller** of `diameter_mm` printed in `material`, in RPM.
///
/// A diameter that is not above zero gives 0, which refuses every top, for the same reason.
pub fn speed_limit_rpm(diameter_mm: f32, material: Material) -> f32 {
    let diameter_metres = diameter_mm as f64 / MILLIMETRES_PER_METRE;
    // A guard clause: the one case that cannot be worked out returns first, so that what follows
    // reads as the rule alone.
    if !positive(diameter_metres) {
        return 0.0;
    }
    // V_tip = π × D × n, so n = V_tip ÷ (π × D) turns a second.
    let turns_per_second = tip_speed_limit(material) / (PI * diameter_metres);
    (turns_per_second * SECONDS_PER_MINUTE) as f32
}

/// The tip speed limit in `f64`, so that [`speed_limit_rpm`] divides the unrounded value.
fn tip_speed_limit(material: Material) -> f64 {
    let strength_pascals = material.layer_strength_mpa as f64 * PASCALS_PER_MEGAPASCAL;
    let density_kilograms_per_cubic_metre =
        material.density_g_cm3 as f64 * KILOGRAMS_PER_CUBIC_METRE_PER_GRAM_PER_CUBIC_CENTIMETRE;
    if !positive(strength_pascals) || !positive(density_kilograms_per_cubic_metre) {
        return 0.0;
    }
    // The root's stress, ρ × V² ÷ 2, may reach the strength ÷ the safety factor.
    let allowed_pascals = strength_pascals / SAFETY_FACTOR as f64;
    (2.0 * allowed_pascals / density_kilograms_per_cubic_metre).sqrt()
}

/// Whether a number is finite and above zero: `NaN > 0.0` is false, so a `NaN` fails too.
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}
