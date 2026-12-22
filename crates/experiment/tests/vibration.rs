//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The vibration's 50 ms blocks and the ceiling's 0.5 s** (src/vibration.rs; protocol.md, "The
//! watch" and "Limits"), fed sample by sample as the tower's thread feeds them: at the sensor's
//! 1,880 samples a second, 2,048 counts per g, in the stand's axes; and the motor's judgement of
//! the ceiling, each window once, while the motor runs, the experiment's own before the kept one.

use experiment::vibration::{
    above_ceiling, read_stop_value, rms_less_mean, stop_value, Blocks, Ceiling, Closed, Published,
    WindowLevel, BLOCKS_KEPT, BLOCK_US, WINDOW_BLOCKS,
};
use experiment::{Axis, VibrationBlock};

/// The sensor's counts per g at ±16 g.
const COUNTS_PER_G: f32 = 2048.0;

/// The sample's period at 1,880 samples a second, in ns: 531,915.
const PERIOD_NS: i64 = 1_000_000_000 / 1880;

/// When sample `index` came, in µs, the first at 1 s.
fn moment_us(index: i64) -> i64 {
    1_000_000 + index * PERIOD_NS / 1000
}

/// **A sine of `peak_g` on `axis` at 157 Hz**, about a 1,880-sample second's twelfth, gravity's
/// 1 g on z beside it: sample `index`, in counts. Its RMS less its mean is peak ÷ √2.
fn sine(axis: usize, peak_g: f64, index: i64) -> [i16; 3] {
    let mut sample = [0i16; 3];
    sample[2] = COUNTS_PER_G as i16;
    let time_s = index as f64 * PERIOD_NS as f64 / 1.0e9;
    let value = peak_g * (2.0 * std::f64::consts::PI * 157.0 * time_s).sin();
    sample[axis] += (value * COUNTS_PER_G as f64).round() as i16;
    sample
}

/// **Samples `from` to `to` fed**, each made by `make`: every block they closed, in order.
fn feed(blocks: &mut Blocks, from: i64, to: i64, make: impl Fn(i64) -> [i16; 3]) -> Vec<Closed> {
    let mut closed = Vec::new();
    for index in from..to {
        if let Some(block) = blocks.add(make(index), moment_us(index)) {
            closed.push(block);
        }
    }
    closed
}

/// The ceiling's levels of the blocks closed, in order.
fn windows(closed: &[Closed]) -> Vec<WindowLevel> {
    let mut levels = Vec::new();
    for block in closed {
        if let Some(window) = block.window {
            levels.push(window);
        }
    }
    levels
}

/// **The RMS less the mean, exact**: 4 samples of 2,048 have none; ±100 has 100; under two
/// samples, none.
#[test]
fn the_rms_less_the_mean_from_the_sums() {
    assert_eq!(rms_less_mean(4, 4 * 2048, 4 * 2048 * 2048), Some(0.0));
    assert_eq!(rms_less_mean(4, 0, 4 * 10_000), Some(100.0));
    let values = [2048i64 + 100, 2048 - 100, 2048 + 100, 2048 - 100];
    let sum: i64 = values.iter().sum();
    let squares: i64 = values.iter().map(|value| value * value).sum();
    assert_eq!(rms_less_mean(4, sum, squares), Some(100.0));
    assert_eq!(rms_less_mean(1, 5, 25), None);
}

/// **A steady sine gives its RMS** in every block and over every 0.5 s, on its own axis, gravity's
/// 1 g on z taken off with the mean: 8 g of peak is 5.657 g RMS, within the rounding of the
/// counts and the part of a period a block cuts. The first window comes with the tenth block.
#[test]
fn a_steady_sine_gives_its_rms() {
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 1880 * 2, |index| sine(1, 8.0, index));
    // Two seconds close 39 blocks of 50 ms: the 40th is under way.
    assert_eq!(closed.len(), 39);
    let rms_mg = 8_000.0 / 2f32.sqrt();
    for block in &closed {
        let levels = match block.block {
            Some(found) => found.levels_mg,
            None => panic!("a block with no level"),
        };
        assert!((levels[1] - rms_mg).abs() < rms_mg * 0.02, "{levels:?}");
        assert!(levels[0] < 1.0 && levels[2] < 1.0, "{levels:?}");
    }
    let levels = windows(&closed);
    assert_eq!(levels.len(), closed.len() - (WINDOW_BLOCKS - 1));
    for window in &levels {
        assert_eq!(window.axis, Axis::Y);
        assert!(
            (window.level_mg - rms_mg).abs() < rms_mg * 0.005,
            "{window:?}"
        );
    }
    // Each block ends 50 ms after the one before, on the first sample's clock.
    let first = closed[0].block.expect("a block").time_us;
    assert_eq!(first, moment_us(0) + BLOCK_US);
    assert_eq!(closed[1].block.expect("a block").time_us, first + BLOCK_US);
}

/// **0.5 s above the ceiling stops; less does not; 0 is off**: the motor alone's 5.3 g RMS on y
/// under 11 g, then 9 g of RMS -- a 12.7 g sine -- for 0.5 s: the ceiling at 8 g stops on the
/// window that holds it, at 11 g never; with the ceiling at 0 nothing stops whatever the level.
/// A level *at* the ceiling is under it.
#[test]
fn half_a_second_above_the_ceiling_stops_and_0_is_off() {
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let quiet = 5.3 * 2f64.sqrt();
    let loud = 9.0 * 2f64.sqrt();
    let mut closed = feed(&mut blocks, 0, 1880, |index| sine(1, quiet, index));
    for window in windows(&closed) {
        assert!(!above_ceiling(&window, 8.0), "{window:?}");
        assert!(!above_ceiling(&window, 11.0), "{window:?}");
    }
    // A burst of 0.1 s, two blocks, raises the window less than to 8 g.
    closed = feed(&mut blocks, 1880, 1880 + 188, |index| sine(1, loud, index));
    closed.extend(feed(&mut blocks, 1880 + 188, 1880 * 2, |index| {
        sine(1, quiet, index)
    }));
    for window in windows(&closed) {
        assert!(!above_ceiling(&window, 8.0), "a 0.1 s burst: {window:?}");
    }
    // Then half a second and more of it.
    closed = feed(&mut blocks, 1880 * 2, 1880 * 3, |index| {
        sine(1, loud, index)
    });
    let levels = windows(&closed);
    let over: Vec<&WindowLevel> = levels
        .iter()
        .filter(|window| above_ceiling(window, 8.0))
        .collect();
    assert!(!over.is_empty(), "{levels:?}");
    assert_eq!(over[0].axis, Axis::Y);
    // Not before the burst had run most of 0.5 s: nine of the ten blocks it fills are needed.
    assert!(
        over[0].time_us >= moment_us(1880 * 2) + 8 * BLOCK_US,
        "{:?}",
        over[0]
    );
    for window in &levels {
        assert!(!above_ceiling(window, 11.0), "{window:?}");
        assert!(!above_ceiling(window, 0.0), "{window:?}");
    }
    let at = WindowLevel {
        time_us: 0,
        axis: Axis::Y,
        level_mg: 11_000.0,
    };
    assert!(!above_ceiling(&at, 11.0));
    assert!(above_ceiling(
        &WindowLevel {
            level_mg: 11_000.5,
            ..at
        },
        11.0
    ));
    assert!(!above_ceiling(
        &WindowLevel {
            level_mg: 16_000.0,
            ..at
        },
        0.0
    ));
}

/// **One wild sample never stops a run**: the stand still, 5 mg of noise on each axis, and one
/// sample read as -16 g on x, as one corrupt byte of the I2C's can make it. Every window that
/// holds it reads as the still stand does, under 0.05 g: its block is the loudest, and left out.
/// Without the leaving out the same 0.5 s would read 0.5 g, over a ceiling of 0.4 g.
#[test]
fn one_wild_sample_never_raises_the_ceiling_s_level() {
    let still = |index: i64| {
        // A small deterministic noise, ±10 counts, 5 mg, on every axis about gravity.
        let wobble = ((index * 7919) % 21 - 10) as i16;
        [wobble, -wobble, COUNTS_PER_G as i16 + wobble]
    };
    let wild_at = 1880 + 400;
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 1880 * 3, |index| match index == wild_at {
        true => [i16::MIN, 0, COUNTS_PER_G as i16],
        false => still(index),
    });
    let levels = windows(&closed);
    assert!(levels.len() > 30);
    for window in &levels {
        assert!(window.level_mg < 50.0, "{window:?}");
        assert!(!above_ceiling(window, 0.4), "{window:?}");
    }
    // The block that holds it reads high for the watch, one block only: the watch's 0.5 s hold
    // never fires on it (tests/watch.rs).
    let mut loud_blocks = 0;
    for block in &closed {
        if let Some(found) = block.block {
            if found.levels_mg[0] > 1_000.0 {
                loud_blocks += 1;
            }
        }
    }
    assert_eq!(loud_blocks, 1);
    // The same 0.5 s, all ten blocks kept, as the module's notes reckon it.
    let mut sum = 0i64;
    let mut squares = 0i64;
    let mut samples = 0u64;
    for index in (wild_at - 470)..(wild_at + 470) {
        let value = match index == wild_at {
            true => i16::MIN as i64,
            false => still(index)[0] as i64,
        };
        sum += value;
        squares += value * value;
        samples += 1;
    }
    let whole_mg = rms_less_mean(samples, sum, squares).expect("samples") * 1000.0 / 2048.0;
    assert!(whole_mg > 400.0, "{whole_mg}");
}

/// **Each axis leaves out its own loudest block**: one wild sample on y, then one on z, each in a
/// later second, among the same still stand, and every window still reads under 0.05 g. Its block
/// is the loudest on that axis alone; x's loudest is a block of noise.
#[test]
fn a_wild_sample_on_any_axis_is_left_out() {
    let still = |index: i64| {
        let wobble = ((index * 7919) % 21 - 10) as i16;
        [wobble, -wobble, COUNTS_PER_G as i16 + wobble]
    };
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 1880 * 4, |index| {
        let mut sample = still(index);
        if index == 1880 + 400 {
            sample[1] = i16::MIN;
        }
        if index == 2 * 1880 + 400 {
            sample[2] = i16::MAX;
        }
        sample
    });
    let levels = windows(&closed);
    assert!(levels.len() > 50);
    for window in &levels {
        assert!(window.level_mg < 50.0, "{window:?}");
    }
}

/// **A gap forgets the window**: a whole block with no sample -- the sensor silent, its stream
/// begun again -- and the ceiling waits for ten blocks more, the next block beginning at the
/// sample that came. A short gap inside a block, samples lost, keeps it.
#[test]
fn a_gap_of_a_block_forgets_the_window() {
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 1880, |index| sine(0, 2.0, index));
    assert!(!windows(&closed).is_empty());
    // 20 ms of samples lost: the window goes on.
    let skip = 38;
    let closed = feed(&mut blocks, 1880 + skip, 1880 + 400, |index| {
        sine(0, 2.0, index)
    });
    assert_eq!(windows(&closed).len(), closed.len());
    // 120 ms with no sample.
    let after = 1880 + 400 + 226;
    let closed = feed(&mut blocks, after, after + 1880, |index| {
        sine(0, 2.0, index)
    });
    let first = closed[0];
    assert!(first.block.is_some());
    // The block before the gap closed with its window; then ten blocks to wait.
    let levels: Vec<Option<WindowLevel>> = closed.iter().map(|block| block.window).collect();
    assert!(levels[0].is_some(), "{levels:?}");
    for level in &levels[1..WINDOW_BLOCKS] {
        assert!(level.is_none(), "{levels:?}");
    }
    assert!(levels[WINDOW_BLOCKS].is_some(), "{levels:?}");
    // The new block began at the first sample after the gap.
    assert_eq!(
        closed[1].block.map(|block| block.time_us),
        Some(moment_us(after) + BLOCK_US)
    );
}

/// **A block of fewer than two samples has no level** and empties the window: the stream nearly
/// stopped, nothing to say of it.
#[test]
fn a_block_of_one_sample_has_no_level() {
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 1880, |index| sine(2, 1.0, index));
    assert!(!windows(&closed).is_empty());
    // One sample, then the next 60 ms on: inside a block after the last, which it closes alone.
    let last = moment_us(1879);
    let lone_us = last + 40_000;
    assert!(blocks.add([0, 0, 2048], lone_us).is_some());
    let next = blocks.add([0, 0, 2048], lone_us + 60_000);
    match next {
        Some(found) => assert_eq!(
            found,
            Closed {
                block: None,
                window: None
            }
        ),
        None => panic!("the lone sample's block did not close"),
    }
    // Forgotten whole: the next sample begins afresh.
    blocks.forget();
    assert_eq!(blocks.add([0, 0, 2048], 10_000_000), None);
}

/// **The stop's value carries the axis, the level, the ceiling and the speed**, one word, read
/// back as it was written; a speed not known is `-`; a value of another form is not read.
#[test]
fn the_ceiling_s_stop_value() {
    let window = WindowLevel {
        time_us: 0,
        axis: Axis::Y,
        level_mg: 11_423.0,
    };
    let value = stop_value(&window, 11.0, Some(5_949.6));
    assert_eq!(value, "y:11.42:11:5950");
    assert_eq!(
        read_stop_value(&value),
        Some((Axis::Y, 11.42, 11.0, Some(5950.0)))
    );
    let value = stop_value(&window, 10.5, None);
    assert_eq!(value, "y:11.42:10.5:-");
    assert_eq!(read_stop_value(&value), Some((Axis::Y, 11.42, 10.5, None)));
    for odd in [
        "",
        "11.42",
        "w:11.42:11:5950",
        "y:a:11:5950",
        "y:11.42:11",
        "y:1:1:x",
    ] {
        assert_eq!(read_stop_value(odd), None, "{odd}");
    }
}

/// **Blocks are a `VibrationBlock` each**, the levels in x, y, z order, for the watch.
#[test]
fn a_block_s_levels_are_in_the_axes_order() {
    let mut blocks = Blocks::new(COUNTS_PER_G);
    let closed = feed(&mut blocks, 0, 400, |index| {
        let mut sample = sine(0, 1.0, index);
        sample[1] = sine(1, 2.0, index)[1];
        sample[2] += sine(2, 3.0, index)[2] - COUNTS_PER_G as i16;
        sample
    });
    let block: VibrationBlock = closed[2].block.expect("a block");
    let peaks_mg = [1_000.0f32, 2_000.0, 3_000.0];
    // `zip` walks the two arrays side by side, each axis's level with its sine's peak.
    for (level_mg, peak_mg) in block.levels_mg.iter().zip(peaks_mg) {
        let rms = peak_mg / 2f32.sqrt();
        assert!((level_mg - rms).abs() < rms * 0.03, "{block:?}");
    }
}

/// **What the thread hands the main loop**: each block taken once, oldest first, `seen` moved on;
/// after a gap of more than [`BLOCKS_KEPT`] blocks, the newest that many alone; the ceiling's
/// newest level with a count that moves once a window, and none before the first.
#[test]
fn the_published_blocks_are_taken_once_each() {
    let block = |number: i64| VibrationBlock {
        time_us: number * BLOCK_US,
        levels_mg: [number as f32, 0.0, 0.0],
    };
    let mut published = Published::new();
    assert_eq!(published, Published::default());
    assert_eq!(published.window(), None);
    let mut seen = published.count();
    assert_eq!(published.take(&mut seen), Vec::new());
    for number in 1..=3 {
        published.publish(Closed {
            block: Some(block(number)),
            window: None,
        });
    }
    assert_eq!(
        published.take(&mut seen),
        vec![block(1), block(2), block(3)]
    );
    assert_eq!(seen, 3);
    assert_eq!(published.take(&mut seen), Vec::new());
    // A block with no level adds nothing; a window alone moves only the window's count.
    let window = WindowLevel {
        time_us: 1,
        axis: Axis::Z,
        level_mg: 900.0,
    };
    published.publish(Closed {
        block: None,
        window: Some(window),
    });
    assert_eq!(published.count(), 3);
    assert_eq!(published.window(), Some((1, window)));
    published.publish(Closed {
        block: Some(block(4)),
        window: Some(window),
    });
    assert_eq!(published.window(), Some((2, window)));
    // Forty blocks while the main loop was away: the newest sixteen, in order.
    for number in 5..=44 {
        published.publish(Closed {
            block: Some(block(number)),
            window: None,
        });
    }
    let taken = published.take(&mut seen);
    assert_eq!(taken.len(), BLOCKS_KEPT);
    let mut expected = Vec::new();
    for number in (44 - BLOCKS_KEPT as i64 + 1)..=44 {
        expected.push(block(number));
    }
    assert_eq!(taken, expected);
    assert_eq!(seen, 44);
}

/// A window of `level_mg` on y.
fn window_of(level_mg: f32) -> WindowLevel {
    WindowLevel {
        time_us: 0,
        axis: Axis::Y,
        level_mg,
    }
}

/// **The motor's judgement of the ceiling** (motor.rs hands it each pass's newest window): a new
/// window above the ceiling stops the motor while it runs, with the window and the ceiling it
/// passed; the same window again is not judged twice; one that comes while the motor is not
/// running is used up, never judged later; none, or one at the ceiling, stops nothing.
#[test]
fn the_motor_judges_each_window_once_and_only_while_running() {
    let mut ceiling = Ceiling::new();
    assert_eq!(ceiling, Ceiling::default());
    assert_eq!(ceiling.judge(None, true, 11.0), None);
    let loud = window_of(11_500.0);
    assert_eq!(
        ceiling.judge(Some((1, loud)), true, 11.0),
        Some((loud, 11.0))
    );
    // The same count is the same window: judged once.
    assert_eq!(ceiling.judge(Some((1, loud)), true, 11.0), None);
    // At zero throttle the window is used up, and not judged once the throttle rises.
    assert_eq!(ceiling.judge(Some((2, loud)), false, 11.0), None);
    assert_eq!(ceiling.judge(Some((2, loud)), true, 11.0), None);
    assert_eq!(
        ceiling.judge(Some((3, loud)), true, 11.0),
        Some((loud, 11.0))
    );
    // At the ceiling is under it; 0 is off.
    assert_eq!(
        ceiling.judge(Some((4, window_of(11_000.0))), true, 11.0),
        None
    );
    assert_eq!(ceiling.judge(Some((5, loud)), true, 0.0), None);
}

/// **The experiment's own ceiling while it holds the motor**, else the kept parameter's: 16 g for
/// the experiment lets 11.5 g run where the kept 11 g stops it, and its own 0 turns the ceiling
/// off whatever the parameter; cleared at the disarming, the parameter's is in force again.
#[test]
fn the_experiment_s_own_ceiling_comes_before_the_kept_one() {
    let mut ceiling = Ceiling::new();
    let loud = window_of(11_500.0);
    assert_eq!(ceiling.limit_g(11.0), 11.0);
    ceiling.experiment_limit_g = Some(16.0);
    assert_eq!(ceiling.limit_g(11.0), 16.0);
    assert_eq!(ceiling.judge(Some((1, loud)), true, 11.0), None);
    ceiling.experiment_limit_g = Some(0.0);
    assert_eq!(
        ceiling.judge(Some((2, window_of(15_900.0))), true, 11.0),
        None
    );
    ceiling.experiment_limit_g = Some(10.0);
    assert_eq!(
        ceiling.judge(Some((3, loud)), true, 11.0),
        Some((loud, 10.0))
    );
    ceiling.experiment_limit_g = None;
    assert_eq!(
        ceiling.judge(Some((4, loud)), true, 11.0),
        Some((loud, 11.0))
    );
    assert_eq!(ceiling.judge(Some((5, loud)), true, 12.0), None);
}
