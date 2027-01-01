//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What a second of one microphone's samples says about it**: the part of
//! its driver (microphone.rs) that needs no I2S -- the samples summarised as
//! they come ([`Health`]), the [`Verdict`] on them, and the self-test's
//! sentence for it ([`problem`]).
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this
//! file on the desktop and tests it there, against the board's own
//! recordings too.
//!
//! ## One sign for a second is no fault
//!
//! An INMP441's output takes seconds to settle after its clock starts, and
//! the board starts that clock for every probe, listen and `record` that
//! finds the bus stopped (microphone.rs, "The bus"). Three modules recorded
//! for 2 s from 110 ms after their start began at about −2.5 million counts
//! (−10 dBFS; from 1.7 to 2.6 million across the three), held there for some
//! 20 ms and were at −0.2 to −0.37 million 0.3 s after the start; from then
//! to the recordings' end an offset of up to 0.32 million, mostly below zero,
//! wandered at a few hertz, while the room's sound, about 58 dB(A), moved the
//! samples by some 13,000 counts about it (their deviation within 10 ms). So
//! each module's samples kept one sign for 0.75 to 1.2 s at a time: **a
//! microphone that hears perfectly well may give no positive sample in a
//! whole second** of a probe or a listen. Recorded with the motor turning,
//! one module swung from −2.3 to +2.4 million in its first 0.2 s. The
//! A-weighting hears none of it -- it is 125 dB down at 2 Hz, and the first
//! step is below 16 dB(A) in its output 50 ms later -- so the levels were
//! right all along. Only the test of the samples' sign failed, and with it
//! the probe, and `listen`, which hears only a live microphone. (Those
//! recordings, from before firmware 0.9, were read one SCK late, below: the
//! microphone's own counts are half of these, and its levels 6 dB lower.)
//!
//! ## A slot read one SCK early
//!
//! The test of the sign was there for this fault, which [`Verdict::EarlyRead`]
//! now finds by its own mark. The INMP441's first bit comes one SCK after WS
//! changes (its datasheet, "Data-Word Format"); how the bus is set to read it
//! there, microphone.rs says ("One sample"). Read one SCK early, the sample's
//! top bit is the SCK before the microphone's first, when nothing drives SD and
//! the pull-down holds it at 0, and the microphone's 24 bits arrive one place
//! lower, its last bit lost. A microphone's value m then reads as m ÷ 2 when it
//! is 0 or above, and as 2²³ + m ÷ 2 when it is below 0: **never negative, and
//! every negative value in the top quarter of the range**, as 2²³ + m ÷ 2 is 3
//! × 2²¹ = 6,291,456 or more for any m from −2²² (−6 dBFS) to −1: every
//! negative value short of an overload.
//!
//! So a second is read early when **no sample is negative and one at least is
//! in the top quarter**: the microphone went below zero at least once in it,
//! which in its first seconds it does nearly all the time. A microphone read as
//! it should be reaches the top quarter only at −2.5 dBFS, about 117.5 dB SPL
//! at its nominal sensitivity, near its 120 dB SPL maximum (its datasheet), and
//! then not in a second with no negative sample. A second of one sign below the
//! top quarter is a microphone settling, and live: an early read whose
//! microphone stayed above zero for the whole second looks the same, and the
//! next second, or the one after, finds it.
//!
//! ## A slot read one SCK late
//!
//! Read one SCK late, the microphone's 24 bits arrive one place higher: its
//! first, the sign, is lost, and the lowest is SD after the microphone's
//! last bit, which reads 0. Every value comes out doubled, 6 dB on every
//! level, and with its sign turned beyond half of the microphone's full
//! scale. Both signs are there and a quiet room sounds right, so for months
//! nothing told of it. The lowest bit does: a live microphone's is as often
//! 1 as 0, so **a second in which no sample is odd is read late**
//! ([`Verdict::LateRead`]).

/// **The top quarter of the 24-bit range starts here**: 3 × 2²¹, 0.75 of full
/// scale, −2.5 dBFS. Where a slot read one SCK early puts every negative
/// value of the microphone ([the module's notes](self)).
pub const TOP_QUARTER: i32 = 3 << 21;

/// **What a second of samples says about the microphone.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Samples that vary and are not an early read's: a microphone hearing.
    /// Its own noise, 33 dB(A) SPL, is about 270 counts RMS, so a live
    /// microphone's samples are almost never exactly 0. **They may well be
    /// of one sign for the whole second**, in the seconds after the bus
    /// starts ([the module's notes](self)).
    Live,
    /// **At least half the samples exactly 0**, `others` of them not: an
    /// empty socket, a broken lead or SD core, or L/R not tied to GND (the
    /// microphone then talks in the right slot). With the pull-down, an
    /// empty socket reads only zeros; a lead open at its far end may pick up
    /// a few ones from the clocks beside it, hence "at least half".
    Zeros { others: u32 },
    /// Every sample the same value, not 0: SD held, as −1 for a line held
    /// high.
    Stuck(i32),
    /// **No sample negative and one at least in the top quarter**
    /// ([`TOP_QUARTER`]): the slot read one SCK early, the idle bit in front
    /// of the microphone's first ([the module's notes](self)).
    EarlyRead,
    /// **No sample odd**: the slot read one SCK late, the microphone's sign
    /// lost and a 0 behind its last bit ([the module's notes](self)).
    LateRead,
}

/// **A second's samples, summarised as they come**, for a [`Verdict`]: a
/// few counts and flags, so that a sample costs a handful of comparisons.
#[derive(Clone, Copy)]
pub struct Health {
    samples: u32,
    zeros: u32,
    first: i32,
    all_equal: bool,
    negative: bool,
    top_quarter: bool,
    odd: bool,
}

impl Health {
    /// Nothing seen yet. A `const fn`, so that a stream's state can be built
    /// without running code.
    pub const fn new() -> Health {
        Health { samples: 0, zeros: 0, first: 0, all_equal: true, negative: false, top_quarter: false, odd: false }
    }

    /// One more sample.
    #[inline]
    pub fn add(&mut self, sample: i32) {
        if self.samples == 0 {
            self.first = sample;
        }
        self.samples += 1;
        if sample == 0 {
            self.zeros += 1;
        }
        if sample != self.first {
            self.all_equal = false;
        }
        if sample < 0 {
            self.negative = true;
        }
        if sample >= TOP_QUARTER {
            self.top_quarter = true;
        }
        if sample & 1 != 0 {
            self.odd = true;
        }
    }

    /// What the samples so far say. With none, zeros: nothing was heard.
    pub fn verdict(&self) -> Verdict {
        // At least half exactly 0: a socket with nothing in it, give or take
        // a few ones picked up from the clocks.
        if self.zeros * 2 >= self.samples {
            return Verdict::Zeros { others: self.samples - self.zeros };
        }
        if self.all_equal {
            return Verdict::Stuck(self.first);
        }
        // Never below zero, yet up in the top quarter: where an early read
        // puts the microphone's negative values. One sign alone says nothing.
        if !self.negative && self.top_quarter {
            return Verdict::EarlyRead;
        }
        // Not one odd sample: the lowest bit is not the microphone's own.
        match self.odd {
            true => Verdict::Live,
            false => Verdict::LateRead,
        }
    }
}

impl Default for Health {
    fn default() -> Health {
        Health::new()
    }
}

/// **The self-test's sentence for a bus's latest verdict**: `None` for a
/// live microphone, what is wrong otherwise; `None` as the verdict, a bus
/// with no whole second judged yet.
pub fn problem(verdict: Option<Verdict>) -> Option<String> {
    match verdict {
        None => Some("no whole second judged yet: probe again in a second".to_string()),
        Some(Verdict::Live) => None,
        Some(Verdict::Zeros { others: 0 }) => {
            Some("only zeros for 1 s: unplugged, its lead or SD core broken, or L/R not tied to GND".to_string())
        }
        Some(Verdict::Zeros { others }) => Some(format!(
            "zeros but for {others} samples in 1 s: its SD core open, the lead picking up the clocks"
        )),
        Some(Verdict::Stuck(-1)) => Some("-1 on every sample for 1 s: SD held high".to_string()),
        Some(Verdict::Stuck(value)) => Some(format!("{value} on every sample for 1 s: SD stuck, or the module dead")),
        Some(Verdict::EarlyRead) => Some(
            "no sample negative for 1 s and some in the top quarter of the range: the data read a bit early, the slot's format"
                .to_string(),
        ),
        Some(Verdict::LateRead) => Some(
            "no sample odd for 1 s: the data read a bit late, the slot's format, and every level 6 dB too high".to_string(),
        ),
    }
}
