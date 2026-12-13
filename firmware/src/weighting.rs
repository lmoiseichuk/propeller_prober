//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A-weighting at 48,000 samples a second**: the filter every microphone's
//! samples pass through before their level is taken (protocol.md, "Analysis",
//! the Sound row; the levels in [`crate::drivers::microphone`]).
//!
//! ## The response it copies
//!
//! IEC 61672-1:2013, Annex E, defines A-weighting as an analogue filter: four
//! zeros at 0 Hz, two poles at f1 = 20.598997 Hz, one at f2 = 107.65265 Hz,
//! one at f3 = 737.86223 Hz and two at f4 = 12,194.217 Hz, scaled so that a
//! 1 kHz tone passes at 0 dB:
//!
//! ```text
//! H(s) = K s⁴ / ((s + ω1)² (s + ω2) (s + ω3) (s + ω4)²),   ωi = 2π fi
//! ```
//!
//! ## Three biquads
//!
//! A biquad is a second-order section: two zeros and two poles. Three of them,
//! one for each pair of poles, make the whole filter:
//!
//! | biquad | poles | zeros |
//! |---|---|---|
//! | 1 | both at f1's image, 0.99731 | both at z = 1, that is 0 Hz |
//! | 2 | f2's image 0.98601 and f3's 0.90786 | both at z = 1 |
//! | 3 | both at 0.18395, fitted | both at z = −0.13901, fitted |
//!
//! **f1, f2 and f3 go through the bilinear transform**, the usual way to turn
//! an analogue filter into a digital one: a pole at s = −ω becomes the pole
//! z = (2fs − ω) / (2fs + ω). [`bilinear_image`] does that sum, and the
//! compiler works the three poles out from IEC's frequencies.
//!
//! **The fourth pair is fitted instead.** The transform squeezes the whole
//! frequency axis, to infinity, into the band below 24 kHz, and near the top
//! of the band the squeeze is strong: the plain image of the f4 pair, with its
//! two zeros at z = −1, reads 10 kHz 1.2 dB low (−3.7 dB, not IEC's −2.5). So
//! the third biquad's pole pair and zero pair were chosen by least squares, in
//! dB, against the analogue response from 1 to 16 kHz. They are still the
//! bilinear images of something: of two poles at 10.53 kHz and two zeros at
//! 20.2 kHz.
//!
//! ## Each biquad computed as its two halves
//!
//! A biquad is usually computed from five numbers, b0, b1, b2 above and a1, a2
//! below. **In `f32` that loses the poles at f1**: they sit at 0.997307, so
//! close to 1 that a2 = 0.997307² carries a rounding of about 6e-8, and a pair
//! of poles that close together moves by the square root of an error, here
//! about 2.4e-4: 9 % of their distance from 1, a different filter around
//! 20 Hz. Every biquad here has real poles and real zeros, so it is the
//! product of two first-order halves, each one pole and one zero:
//!
//! ```text
//! y[n] = p · y[n−1] + (x[n] − q · x[n−1])
//! ```
//!
//! and computed that way a pole moves by its own rounding only, 6e-8. Same
//! filter, same three biquads; only the order of the sums differs.
//! [`Biquad::direct_form`] gives the usual five numbers, for comparison with
//! any other tool.
//!
//! ## Checked against IEC's table
//!
//! The tests below hold it to IEC 61672-1's table 3: −19.1 dB at 100 Hz,
//! 0.0 dB at 1 kHz and −2.5 dB at 10 kHz (the design gives −19.148, 0.000 and
//! −2.507), within 0.035 dB of the analogue response at every nominal
//! frequency up to 12.5 kHz, and the `f32` filter, run sample by sample, to
//! the same values within 0.002 dB.

use core::f64::consts::PI;

/// The sample rate the coefficients are for.
pub const RATE_HZ: f64 = 48_000.0;

/// IEC 61672-1:2013, Annex E: the A-weighting's first three pole
/// frequencies, in Hz. (The fourth, 12,194.217 Hz, is replaced by the fitted
/// pair below.)
pub const F1_HZ: f64 = 20.598_997;
pub const F2_HZ: f64 = 107.652_65;
pub const F3_HZ: f64 = 737.862_23;

/// **The bilinear transform's image of a real analogue pole at
/// `frequency_hz`**: s = 2fs (1 − z⁻¹) / (1 + z⁻¹) puts the pole s = −ω at
/// z = (2fs − ω) / (2fs + ω).
///
/// A `const fn`, so that the compiler does this sum for the constants below
/// and the board never does: since Rust 1.82, floating-point arithmetic is
/// allowed in a `const fn` (`sin`, `log10` and the like are not, which is why
/// the gain below is a number and not a call).
pub const fn bilinear_image(frequency_hz: f64) -> f64 {
    let omega = 2.0 * PI * frequency_hz;
    (2.0 * RATE_HZ - omega) / (2.0 * RATE_HZ + omega)
}

/// The images of f1, f2 and f3: 0.997307227997, 0.986006894383 and
/// 0.907863600340.
const POLE_F1: f64 = bilinear_image(F1_HZ);
const POLE_F2: f64 = bilinear_image(F2_HZ);
const POLE_F3: f64 = bilinear_image(F3_HZ);

/// **The fitted top pair**: both poles here, and both zeros at its negative
/// ([the module's notes](self)).
const POLE_TOP: f64 = 0.183_953_358_176;
const ZERO_TOP: f64 = -0.139_013_834_112;

/// **The gain that passes 1 kHz at 0 dB**: one over the three biquads' gain
/// at 1 kHz, which a test recomputes.
const GAIN: f64 = 0.610_042_764_814;

/// **One biquad**: two zeros and two real poles, computed as two first-order
/// halves ([the module's notes](self)).
///
/// Its transfer function is
///
/// ```text
/// (1 − q0 z⁻¹)(1 − q1 z⁻¹) / ((1 − p0 z⁻¹)(1 − p1 z⁻¹))
/// ```
///
/// with q the zeros and p the poles.
#[derive(Clone, Copy)]
pub struct Biquad {
    /// Each half's zero, q.
    zeros: [f32; 2],
    /// Each half's pole, p.
    poles: [f32; 2],
    /// Each half's previous input, x[n−1].
    previous_input: [f32; 2],
    /// Each half's previous output, y[n−1].
    previous_output: [f32; 2],
}

impl Biquad {
    /// A biquad with these zeros and poles, at rest. `as f32` rounds each
    /// coefficient to the nearest `f32`; in a `const fn` the compiler does it.
    const fn new(zeros: [f64; 2], poles: [f64; 2]) -> Biquad {
        Biquad {
            zeros: [zeros[0] as f32, zeros[1] as f32],
            poles: [poles[0] as f32, poles[1] as f32],
            previous_input: [0.0; 2],
            previous_output: [0.0; 2],
        }
    }

    /// One sample in, one out: the first half, then the second.
    #[inline]
    fn step(&mut self, input: f32) -> f32 {
        let mut value = input;
        // `for half in 0..2` and plain indexing: the compiler unrolls a loop
        // of two and drops the bounds checks, as the indices are known.
        for half in 0..2 {
            // y[n] = p·y[n−1] + (x[n] − q·x[n−1]), the zero's part first:
            // with q = 1 and whole-number samples, x[n] − x[n−1] is exact, so
            // a large slow input (a rumble) cancels before it is rounded, and
            // the zero at 0 Hz is exact: a constant input settles to 0.
            let zero_part = value - self.zeros[half] * self.previous_input[half];
            let output = self.poles[half] * self.previous_output[half] + zero_part;
            self.previous_input[half] = value;
            self.previous_output[half] = output;
            value = output;
        }
        value
    }

    /// **The same biquad as the usual five numbers**: b0, b1, b2 of the
    /// numerator and a1, a2 of the denominator, a0 being 1, in `f64` from
    /// the coefficients in use. For comparing with another tool, and for the
    /// tests; the filter itself never uses them.
    #[allow(dead_code)]
    pub fn direct_form(&self) -> ([f64; 3], [f64; 2]) {
        let [q0, q1] = [self.zeros[0] as f64, self.zeros[1] as f64];
        let [p0, p1] = [self.poles[0] as f64, self.poles[1] as f64];
        // (1 − q0 z⁻¹)(1 − q1 z⁻¹) = 1 − (q0 + q1) z⁻¹ + q0 q1 z⁻²
        ([1.0, -(q0 + q1), q0 * q1], [-(p0 + p1), p0 * p1])
    }
}

/// **The A-weighting filter**: the three biquads, then the gain.
///
/// Its input and output are in the same units, here a microphone's counts,
/// so the mean square of its output is the A-weighted power in counts².
/// Every microphone has its own: the filter remembers the last samples.
#[derive(Clone, Copy)]
pub struct AWeighting {
    biquads: [Biquad; 3],
    gain: f32,
}

impl AWeighting {
    /// The filter at rest. A `const fn`: it can be built at compile time.
    pub const fn new() -> AWeighting {
        AWeighting {
            biquads: [
                Biquad::new([1.0, 1.0], [POLE_F1, POLE_F1]),
                Biquad::new([1.0, 1.0], [POLE_F2, POLE_F3]),
                Biquad::new([ZERO_TOP, ZERO_TOP], [POLE_TOP, POLE_TOP]),
            ],
            gain: GAIN as f32,
        }
    }

    /// **One sample in, its A-weighted value out.** Run on every sample, in
    /// order, from the first: the poles at 20.6 Hz take about 50 ms to settle
    /// after a start.
    #[inline]
    pub fn filter(&mut self, sample: f32) -> f32 {
        let mut value = sample;
        for biquad in self.biquads.iter_mut() {
            value = biquad.step(value);
        }
        value * self.gain
    }

    /// The three biquads, for the tests and for [`Biquad::direct_form`].
    #[allow(dead_code)]
    pub fn biquads(&self) -> [Biquad; 3] {
        self.biquads
    }

    /// The overall gain after the three biquads.
    #[allow(dead_code)]
    pub fn gain(&self) -> f32 {
        self.gain
    }
}

impl Default for AWeighting {
    fn default() -> AWeighting {
        AWeighting::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// IEC 61672-1:2013, Annex E: the fourth pole frequency, which the
    /// analogue response below needs.
    const F4_HZ: f64 = 12_194.217;

    /// IEC 61672-1:2013, Annex E: the normalisation constant A1000, in dB.
    const A1000_DB: f64 = -2.000;

    /// **IEC 61672-1:2013, table 3**: the A-weighting at each nominal
    /// frequency, to 0.1 dB. The table belongs to the exact base-ten
    /// frequencies 1000 × 10^(n/10) Hz; [`exact`] gives them.
    const TABLE: [(f64, f64); 34] = [
        (10.0, -70.4), (12.5, -63.4), (16.0, -56.7), (20.0, -50.5), (25.0, -44.7), (31.5, -39.4),
        (40.0, -34.6), (50.0, -30.2), (63.0, -26.2), (80.0, -22.5), (100.0, -19.1), (125.0, -16.1),
        (160.0, -13.4), (200.0, -10.9), (250.0, -8.6), (315.0, -6.6), (400.0, -4.8), (500.0, -3.2),
        (630.0, -1.9), (800.0, -0.8), (1000.0, 0.0), (1250.0, 0.6), (1600.0, 1.0), (2000.0, 1.2),
        (2500.0, 1.3), (3150.0, 1.2), (4000.0, 1.0), (5000.0, 0.5), (6300.0, -0.1), (8000.0, -1.1),
        (10000.0, -2.5), (12500.0, -4.3), (16000.0, -6.6), (20000.0, -9.3),
    ];

    /// The exact frequency behind the table's row `index`: 10 Hz is row 0,
    /// 1 kHz row 20.
    fn exact(index: usize) -> f64 {
        1000.0 * 10f64.powf((index as f64 - 20.0) / 10.0)
    }

    /// **The analogue response, IEC 61672-1 equation E.6**, in dB.
    fn analogue_db(frequency: f64) -> f64 {
        let square = frequency * frequency;
        let numerator = F4_HZ * F4_HZ * square * square;
        let denominator = (square + F1_HZ * F1_HZ)
            * (square + F2_HZ * F2_HZ).sqrt()
            * (square + F3_HZ * F3_HZ).sqrt()
            * (square + F4_HZ * F4_HZ);
        20.0 * (numerator / denominator).log10() - A1000_DB
    }

    /// A complex number, just for |H(e^jω)|.
    #[derive(Clone, Copy)]
    struct Complex {
        real: f64,
        imaginary: f64,
    }

    impl Complex {
        fn times(self, other: Complex) -> Complex {
            Complex {
                real: self.real * other.real - self.imaginary * other.imaginary,
                imaginary: self.real * other.imaginary + self.imaginary * other.real,
            }
        }
        fn size(self) -> f64 {
            (self.real * self.real + self.imaginary * self.imaginary).sqrt()
        }
    }

    /// **The designed response in dB at `frequency`**, from the coefficients
    /// the filter uses, as `f64`: each half's (1 − q z⁻¹) / (1 − p z⁻¹) at
    /// z = e^jω, multiplied together, times the gain.
    fn response_db(filter: &AWeighting, frequency: f64) -> f64 {
        let omega = 2.0 * PI * frequency / RATE_HZ;
        // z⁻¹ = e^(−jω) = cos ω − j sin ω
        let inverse = Complex { real: omega.cos(), imaginary: -omega.sin() };
        // 1 − r z⁻¹ for a real r
        let factor = |r: f64| Complex { real: 1.0 - r * inverse.real, imaginary: -r * inverse.imaginary };
        let mut numerator = Complex { real: 1.0, imaginary: 0.0 };
        let mut denominator = Complex { real: 1.0, imaginary: 0.0 };
        for biquad in filter.biquads() {
            for half in 0..2 {
                numerator = numerator.times(factor(biquad.zeros[half] as f64));
                denominator = denominator.times(factor(biquad.poles[half] as f64));
            }
        }
        20.0 * (filter.gain() as f64 * numerator.size() / denominator.size()).log10()
    }

    /// **The same from the five-number direct form**, b over a at z = e^jω:
    /// it must agree with [`response_db`], or the direct form printed for
    /// other tools is not this filter.
    fn direct_form_db(filter: &AWeighting, frequency: f64) -> f64 {
        let omega = 2.0 * PI * frequency / RATE_HZ;
        let one = Complex { real: omega.cos(), imaginary: -omega.sin() };
        let two = one.times(one);
        let mut total = filter.gain() as f64;
        for biquad in filter.biquads() {
            let (b, a) = biquad.direct_form();
            let numerator = Complex {
                real: b[0] + b[1] * one.real + b[2] * two.real,
                imaginary: b[1] * one.imaginary + b[2] * two.imaginary,
            };
            let denominator = Complex {
                real: 1.0 + a[0] * one.real + a[1] * two.real,
                imaginary: a[0] * one.imaginary + a[1] * two.imaginary,
            };
            total *= numerator.size() / denominator.size();
        }
        20.0 * total.log10()
    }

    /// **The gain of a running filter on a sine**, in dB: 1 s to settle, then
    /// the RMS out over the RMS in across 0.5 s, which holds whole periods of
    /// 100 Hz, 1 kHz and 10 kHz.
    fn measured_db(frequency: f64) -> f64 {
        let mut filter = AWeighting::new();
        let amplitude = 100_000.0;
        let mut input_square = 0.0;
        let mut output_square = 0.0;
        for n in 0..72_000 {
            let x = amplitude * (2.0 * PI * frequency * n as f64 / RATE_HZ).sin();
            let y = filter.filter(x as f32) as f64;
            if n >= 48_000 {
                input_square += x * x;
                output_square += y * y;
            }
        }
        10.0 * (output_square / input_square).log10()
    }

    /// **The three checks the brief asks for**: 1 kHz at 0 dB, 100 Hz at
    /// −19.1 dB and 10 kHz at −2.5 dB, IEC's table, to 0.05 dB.
    #[test]
    fn the_table_at_100_hz_1_khz_and_10_khz() {
        let filter = AWeighting::new();
        let at_100 = response_db(&filter, 100.0);
        let at_1000 = response_db(&filter, 1000.0);
        let at_10000 = response_db(&filter, 10_000.0);
        println!("100 Hz {at_100:.3} dB, 1 kHz {at_1000:.4} dB, 10 kHz {at_10000:.3} dB");
        assert!((at_100 - (-19.1)).abs() < 0.05, "100 Hz: {at_100}");
        assert!(at_1000.abs() < 0.0005, "1 kHz: {at_1000}");
        assert!((at_10000 - (-2.5)).abs() < 0.05, "10 kHz: {at_10000}");
    }

    /// **The analogue formula reproduces IEC's table** to its 0.1 dB at all
    /// 34 frequencies, so it is a fair reference for the next test.
    #[test]
    fn the_analogue_formula_is_the_table() {
        for (index, (nominal, table)) in TABLE.iter().enumerate() {
            let value = analogue_db(exact(index));
            assert!((value - table).abs() <= 0.051, "{nominal} Hz: {value:.3} against {table}");
        }
    }

    /// **Within 0.035 dB of the analogue response from 10 Hz to 12.5 kHz**,
    /// and 0.08 dB at 16 kHz, from the `f32` coefficients in use.
    #[test]
    fn close_to_the_analogue_response() {
        let filter = AWeighting::new();
        for (index, (nominal, _)) in TABLE.iter().enumerate() {
            let frequency = exact(index);
            let error = response_db(&filter, frequency) - analogue_db(frequency);
            match *nominal {
                nominal if nominal <= 12_500.0 => assert!(error.abs() < 0.035, "{nominal} Hz off by {error:+.4} dB"),
                nominal if nominal <= 16_000.0 => assert!(error.abs() < 0.08, "{nominal} Hz off by {error:+.4} dB"),
                // 20 kHz is past the microphone's own band (15 kHz at −3 dB).
                _ => {}
            }
        }
    }

    /// **The running `f32` filter gives the designed response** at the three
    /// frequencies, within 0.002 dB, sample by sample.
    #[test]
    fn the_running_filter_matches_its_design() {
        let filter = AWeighting::new();
        for frequency in [100.0, 1000.0, 10_000.0] {
            let measured = measured_db(frequency);
            let designed = response_db(&filter, frequency);
            println!("{frequency} Hz: running {measured:.4} dB, designed {designed:.4} dB");
            assert!((measured - designed).abs() < 0.002, "{frequency} Hz");
        }
    }

    /// **The constants are IEC's poles through the bilinear transform**, and
    /// the gain puts 1 kHz at 0 dB, recomputed here in `f64`.
    #[test]
    fn the_constants() {
        assert!((POLE_F1 - 0.997_307_227_997).abs() < 1e-12);
        assert!((POLE_F2 - 0.986_006_894_383).abs() < 1e-12);
        assert!((POLE_F3 - 0.907_863_600_340).abs() < 1e-12);
        // The gain from the f64 coefficients, before any f32 rounding.
        let exact_filter = |frequency: f64| {
            let omega = 2.0 * PI * frequency / RATE_HZ;
            let inverse = Complex { real: omega.cos(), imaginary: -omega.sin() };
            let factor = |r: f64| Complex { real: 1.0 - r * inverse.real, imaginary: -r * inverse.imaginary };
            let mut numerator = Complex { real: 1.0, imaginary: 0.0 };
            let mut denominator = Complex { real: 1.0, imaginary: 0.0 };
            for (zero, pole) in [(1.0, POLE_F1), (1.0, POLE_F1), (1.0, POLE_F2), (1.0, POLE_F3), (ZERO_TOP, POLE_TOP), (ZERO_TOP, POLE_TOP)] {
                numerator = numerator.times(factor(zero));
                denominator = denominator.times(factor(pole));
            }
            numerator.size() / denominator.size()
        };
        let gain = 1.0 / exact_filter(1000.0);
        assert!((gain - GAIN).abs() < 1e-11, "gain {gain:.12}");
    }

    /// **The direct form describes the same filter**: b and a, evaluated as
    /// the usual biquads, give the factored response to 1e-9 dB.
    #[test]
    fn the_direct_form_is_the_same_filter() {
        let filter = AWeighting::new();
        for frequency in [20.0, 100.0, 1000.0, 10_000.0, 16_000.0] {
            let factored = response_db(&filter, frequency);
            let direct = direct_form_db(&filter, frequency);
            assert!((factored - direct).abs() < 1e-9, "{frequency} Hz: {factored} against {direct}");
        }
        for (index, biquad) in filter.biquads().iter().enumerate() {
            let (b, a) = biquad.direct_form();
            println!("biquad {index}: b = [{:.12}, {:.12}, {:.12}]  a = [1, {:.12}, {:.12}]", b[0], b[1], b[2], a[0], a[1]);
        }
    }

    /// **A constant input settles to exactly 0**: the four zeros at 0 Hz are
    /// exact in `f32`, so a stuck microphone's constant leaves no level once
    /// the filter has settled, and the INMP441's own lack of DC changes
    /// nothing.
    #[test]
    fn a_constant_input_settles_to_zero() {
        let mut filter = AWeighting::new();
        let mut last = f32::MAX;
        for _ in 0..48_000 {
            last = filter.filter(-1.0);
        }
        assert!(last.abs() < 1e-6, "{last}");
    }

    /// **`f32` against `f64` on noise with a large rumble**: the factored
    /// biquads in `f32` give the level of the same arithmetic in `f64` to
    /// 0.001 dB, which the direct form in `f32` does not promise.
    #[test]
    fn f32_agrees_with_f64() {
        // The same halves in f64, the reference.
        let poles = [POLE_F1, POLE_F1, POLE_F2, POLE_F3, POLE_TOP, POLE_TOP];
        let zeros = [1.0, 1.0, 1.0, 1.0, ZERO_TOP, ZERO_TOP];
        let mut previous_input = [0.0f64; 6];
        let mut previous_output = [0.0f64; 6];
        let mut filter = AWeighting::new();
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut square_32 = 0.0f64;
        let mut square_64 = 0.0f64;
        for n in 0..480_000 {
            // xorshift noise of about 600 counts, and a 30 Hz rumble of 3 million.
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let noise = ((state >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 2000.0;
            let rumble = 3_000_000.0 * (2.0 * PI * 30.0 * n as f64 / RATE_HZ).sin();
            let x = (noise + rumble).round();
            let y_32 = filter.filter(x as f32) as f64;
            let mut value = x;
            for half in 0..6 {
                let output = poles[half] * previous_output[half] + (value - zeros[half] * previous_input[half]);
                previous_input[half] = value;
                previous_output[half] = output;
                value = output;
            }
            let y_64 = value * GAIN;
            if n >= 48_000 {
                square_32 += y_32 * y_32;
                square_64 += y_64 * y_64;
            }
        }
        let difference = 10.0 * (square_32 / square_64).log10();
        println!("f32 against f64: {difference:+.6} dB");
        assert!(difference.abs() < 0.001);
    }
}
