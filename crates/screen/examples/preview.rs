//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Render every screen to PNG files, and measure every label on them.**
//!
//! ```sh
//! cd crates/screen
//! cargo run --example preview -- <output directory>    # default: this crate's target/preview
//! ```
//!
//! **A rendered preview, measured label by label, before a screen is flashed.** This draws each
//! screen with the crate's own code, through the same band the firmware fills -- fifteen bands of
//! sixteen rows -- and checks that the bands put together are pixel for pixel one whole-frame
//! render. Then, for every label, it prints the face, the width as set against the room it was
//! given, and whether it fits, was cut, or did not fit. It exits with a failure if any label is
//! wider than its room (OVERFLOW), paints outside it (STRAYS), paints over another label
//! (OVERLAPS), is painted over by a mark drawn after it (COVERED), reaches past the screen's edges
//! (OFF SCREEN) or paints on a code's white square (ON A CODE), if the bands disagree with the
//! whole frame, or if a code does not read back as its text.
//!
//! **Every screen with what it usually shows, and with the worst it can be given**: a network
//! name of 32 characters, the longest join code that still fits -- version 10 -- five-digit
//! speeds, every check missing, every reading absent, and each of them under the band above 9 V.
//! A label cut to fit is reported as cut, with what it wanted to say, and is not a failure.
//!
//! **And it times each screen** through its fifteen bands into one band buffer, the fastest of
//! several runs. Only an optimised build's times mean anything -- the firmware is one -- so for
//! those, `cargo run --release --example preview`.

use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use embedded_graphics::pixelcolor::{Rgb565, Rgb888, RgbColor};
use screen::layout::content;
use screen::pages::codes;
use screen::scene::Scene;
use screen::{render_band, Page, Screen, BAND_PIXELS, BAND_ROWS, HEIGHT, WIDTH};

// **The screens, and the checks made of them**, shared with the tests: `#[path]` names the file,
// which the tests take in as their `screens` module.
#[path = "../tests/screens/mod.rs"]
mod screens;
use screens::{Fixtures, Picture};

/// A whole frame's pixels: 320 x 240.
const FRAME_PIXELS: usize = WIDTH as usize * HEIGHT as usize;

/// How many times each screen is drawn for its timing; the fastest counts.
const TIMING_RUNS: usize = 9;

fn main() -> ExitCode {
    // The default is this crate's own target/preview, wherever cargo was started:
    // `CARGO_MANIFEST_DIR` is the crate's directory, which `env!` writes into the program as it
    // is compiled. A path relative to the directory the preview runs in would put the pictures
    // outside the crate when it is run from the repository's root.
    let directory = match std::env::args().nth(1) {
        Some(directory) => PathBuf::from(directory),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("target/preview"),
    };
    if let Err(error) = fs::create_dir_all(&directory) {
        eprintln!("cannot make {}: {error}", directory.display());
        return ExitCode::FAILURE;
    }
    let fixtures = Fixtures::new();
    for (name, text) in &fixtures.texts {
        println!("{name}: {} bytes: {text}", text.len());
    }

    let mut trouble = 0;
    let mut timings = Vec::new();
    for picture in screens::pictures(&fixtures) {
        trouble += show(&directory, &picture, &mut timings);
    }
    trouble += colour_bars(&directory);
    report_timings(&timings);

    match trouble {
        0 => {
            println!(
                "\nevery label fits its room; no label overlaps another, is painted over, leaves \
                 the screen or lies on a code; every screen's bands match its whole frame; every \
                 code reads back"
            );
            ExitCode::SUCCESS
        }
        count => {
            println!("\n{count} problem(s): see above");
            ExitCode::FAILURE
        }
    }
}

/// **`screen test`'s colour bars** (pages/colour_bars.rs), drawn in bands and whole, and written.
/// Answers how many problems it found.
fn colour_bars(directory: &Path) -> usize {
    let mut banded = Vec::with_capacity(FRAME_PIXELS);
    let mut band = vec![Rgb565::new(31, 0, 31); BAND_PIXELS];
    for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
        screen::render_colour_bars(first_row, &mut band);
        banded.extend_from_slice(&band);
    }
    let mut whole = vec![Rgb565::new(0, 63, 0); FRAME_PIXELS];
    screen::render_colour_bars(0, &mut whole);
    println!("\ncolour_bars.png: screen test, no labels");
    let mut problems = 0;
    if banded != whole {
        println!("  BANDS DIFFER from the whole frame");
        problems += 1;
    }
    problems + write_png(&directory.join("colour_bars.png"), &banded)
}

/// **Draw one screen, write it, and measure it.** Answers how many problems it found.
fn show(directory: &Path, picture: &Picture, timings: &mut Vec<(String, Duration)>) -> usize {
    let mut problems = 0;
    let screen = &picture.screen;

    // Band by band, each into the firmware's band size -- a buffer of a colour no screen uses, so
    // a pixel a band forgets to paint shows -- then laid end to end.
    let mut banded = Vec::with_capacity(FRAME_PIXELS);
    let mut band = vec![Rgb565::new(31, 0, 31); BAND_PIXELS];
    for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
        render_band(screen, first_row, &mut band);
        banded.extend_from_slice(&band);
    }
    // And whole: one band of 240 rows.
    let mut whole = vec![Rgb565::new(0, 63, 0); FRAME_PIXELS];
    render_band(screen, 0, &mut whole);

    let scene = screen::pages::scene(screen);
    println!("\n{}.png: {} marks", picture.file, scene.marks().len());
    if banded != whole {
        println!("  BANDS DIFFER from the whole frame");
        problems += 1;
    }
    problems += write_png(&directory.join(format!("{}.png", picture.file)), &banded);
    if let Page::Codes(shown) = screen.page {
        let area = content(screen.above_9v);
        let plan = codes::plan(&shown, area);
        println!(
            "  codes: versions {} and {}, {} pixels a module, text in {}, gaps {} and {}",
            shown.join.version(),
            shown.page.version(),
            plan.module,
            plan.face.name(),
            plan.gaps.under_codes,
            plan.gaps.between_lines,
        );
        let read = screens::read_codes(&banded);
        for (version, text) in &read.codes {
            println!("  read back: version {version}: {text}");
        }
        if read.unreadable > 0 {
            println!(
                "  CODES NOT READ: {} found that do not decode",
                read.unreadable
            );
            problems += read.unreadable;
        }
        for text in &picture.codes {
            if !screens::was_read(&read, text) {
                println!("  CODE NOT READ: {text}");
                problems += 1;
            }
        }
    }
    let taken = time_bands(screen);
    println!("  15 bands in {:.3} ms", milliseconds(taken));
    timings.push((picture.file.clone(), taken));
    problems += measure(&scene);
    problems
}

/// **Every label against its room**, and against every other mark: its face, its width against
/// its room's, and its status. Answers how many problems.
fn measure(scene: &Scene) -> usize {
    let mut problems = 0;
    let labels = scene.labels();
    let painted = screens::painted(&labels);
    println!(
        "  {:13} {:>5} / {:<5} {:9} text",
        "face", "width", "room", "status"
    );
    for (index, label) in labels.iter().enumerate() {
        let mut status = screens::label_problems(label, index, &painted, scene);
        problems += status.len();
        if status.is_empty() {
            match label.was_cut() {
                true => status.push("cut"),
                false => status.push("fits"),
            }
        }
        println!(
            "  {:13} {:>5} / {:<5} {:9} {}",
            label.face().name(),
            label.width(),
            label.room().size.width,
            status.join(","),
            label.text()
        );
        if label.was_cut() {
            println!("  {:37} wanted: {}", "", label.wanted());
        }
    }
    problems
}

/// The fastest of [`TIMING_RUNS`] draws of the screen's fifteen bands into one band buffer.
fn time_bands(screen: &Screen) -> Duration {
    let mut band = vec![Rgb565::new(0, 0, 0); BAND_PIXELS];
    let mut best = Duration::MAX;
    for _ in 0..TIMING_RUNS {
        let started = Instant::now();
        for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
            render_band(screen, first_row, &mut band);
            // `black_box` tells the optimiser the band is looked at, so it cannot decide the
            // drawing is never used and leave it out.
            std::hint::black_box(&mut band);
        }
        best = best.min(started.elapsed());
    }
    best
}

/// A duration in milliseconds, with its fractions.
fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// Every screen's time through its fifteen bands, and the slowest. **Only an optimised build's
/// times mean anything**, so a debug build says so first.
fn report_timings(timings: &[(String, Duration)]) {
    println!("\nfifteen bands, the fastest of {TIMING_RUNS} runs:");
    if cfg!(debug_assertions) {
        println!("  (a debug build: run with --release for times worth comparing)");
    }
    let mut slowest: Option<&(String, Duration)> = None;
    for entry in timings {
        let (file, taken) = entry;
        println!("  {:>8.3} ms  {file}", milliseconds(*taken));
        match slowest {
            Some((_, slowest_taken)) if slowest_taken >= taken => {}
            _ => slowest = Some(entry),
        }
    }
    if let Some((file, taken)) = slowest {
        println!("  slowest: {file}, {:.3} ms", milliseconds(*taken));
    }
}

/// **Write a frame as an 8-bit RGB PNG**, each RGB565 pixel widened as embedded-graphics widens
/// it -- what the panel's own conversion makes of it, near enough. Answers 1 if it could not, 0 if
/// it did.
fn write_png(path: &Path, frame: &[Rgb565]) -> usize {
    let mut bytes = Vec::with_capacity(frame.len() * 3);
    for pixel in frame {
        let wide = Rgb888::from(*pixel);
        bytes.extend_from_slice(&[wide.r(), wide.g(), wide.b()]);
    }
    let file = match File::create(path) {
        Ok(file) => file,
        Err(error) => {
            println!("  cannot write {}: {error}", path.display());
            return 1;
        }
    };
    let mut encoder = png::Encoder::new(BufWriter::new(file), WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = match encoder.write_header() {
        Ok(writer) => writer,
        Err(error) => {
            println!("  cannot encode {}: {error}", path.display());
            return 1;
        }
    };
    match writer.write_image_data(&bytes) {
        Ok(()) => {
            println!("  wrote {}", path.display());
            0
        }
        Err(error) => {
            println!("  cannot encode {}: {error}", path.display());
            1
        }
    }
}
