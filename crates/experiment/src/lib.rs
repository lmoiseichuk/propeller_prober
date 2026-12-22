//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **propeller_prober's experiment without its hardware**: every rule of an experiment that needs
//! no board -- the points, the plan's size and duration, the setup's fields and the check's
//! findings, the settle test, the three rules that turn an up leg, the watch, the window means and
//! the zero line, the run's step machine, and the files' formats -- built the same into the
//! firmware and on the desktop, where `cargo test` runs a whole experiment against a simulated
//! motor. doc/protocol.md specifies all of it; each module names the section it implements.
//!
//! ## How the board uses it
//!
//! The firmware's sequencer.rs holds a [`sequence::Sequence`] and calls
//! [`Sequence::pass`](sequence::Sequence::pass) once a pass of its main loop: what the board saw
//! goes in as an [`Observed`], what it must do comes out as [`Order`]s, each one a call the
//! firmware already has (`Order::Speed` is `Motor::speed`, the same as the command). The
//! machine never touches a peripheral, a file or a clock of its own, so the tests drive it with
//! a simulated motor ([`plant`]) and a pretend card, and check every step.
//!
//! ## The modules
//!
//! | Module | What it holds | protocol.md |
//! |---|---|---|
//! | [`types`] | the types every module shares: legs, phases, stop reasons, the telemetry record, the board's health record, the setup, points and windows, the rows, the step machine's [`Observed`] and [`Order`] | throughout |
//! | [`points`] | the five numbers made into a sweep's two legs, and a down leg from a top turned early | Points |
//! | [`plan`] | an experiment's size on the card, its duration, and the time left | Points; Audio; Vibration |
//! | [`strength`] | the speed limit of a printed propeller | readme.md, Printed-propeller strength |
//! | [`draft`] | the setup's fields, each checked, set all or none, shown back | Commands, `experiment new`, `set`; The base |
//! | [`check`] | the findings: refusals, warnings and notes, from the draft and the board; the setup page's limits and the thrusts at which the range rule and the force stop act; a base's conditions from its config.json, set beside today's, and the codes in which two experiments' differ | Points, the findings table; The base |
//! | [`settle`] | the settle test: the 0.5 s mean within ±0.5 % for 2 s, or 15 s | Steps |
//! | [`turning`] | the range rule, the power rule's soft limit (also from `f64` numbers, as config.json's text gives them), two unsettled points | The range rule; The supply |
//! | [`speed_loop`] | the speed loop that motor.rs runs: its spin-up from rest -- three attempts, each from zero throttle, the first toward the lower of the lowest steady speed and the target, each next a step higher, the band and the 0.1 s that hand the motor to the loop with no bump, an attempt failed when AM32 gives it up or after 2 s, the warnings' words -- then the ramps and the PI, held at 252 or below after a spin-up until AM32 has forgotten its blind steps, and when the integral may grow; the decision of motor.rs's zero-reply rule, which waits for a spin-up's whole ladder | States; Limits, `no_rotation`; Parameters |
//! | [`supply`] | the supply from the voltage the INA226 measures: the stand's range and an arming's limits from the voltage at rest, its speed cap and throttle ceiling, the charger's current from its table, the settings as the trigger's guide and a voltage's label, the watch on the trigger's switches that puts their map on the screen, and the guard that ends an experiment when the supply moves from its voltage | The supply; The screen |
//! | [`watch`] | the five rules of the watch: medians, bands, excursions | The watch |
//! | [`vibration`] | the vibration sensor's samples in 50 ms blocks, summed in integers on the tower's thread and handed to the main loop with no lock, where each axis's level for the watch and the ceiling's level over 0.5 s with its loudest block left out are worked out, so that one wild sample cannot stop a run; the ceiling's judgement and its stop's value | The watch; Limits |
//! | [`window`] | the window rules, the means, the zero line, `zero_drift`, the room between the two silences | Analysis; Steps |
//! | [`sequence`] | the run's step machine: observations in, orders out | An experiment; Steps; A stop; After a stop or a reset; The supply |
//! | [`plant`] | a simulated motor, for the tests and the dry run | (the dry run, proposed beside it) |
//! | [`record`] | the telemetry line and its CSV row, the points.csv, index.csv and events.csv rows, the `dwell` line, the status line's experiment fields, the board's health as the status line's last fields and as its health.csv row | Telemetry and status lines; The CSV files; The board's health; Other lines |
//! | [`files`] | folder and file names, an experiment's id and the test of one, README.txt, CSV quoting, the passphrase's redaction, cutting a file back to its last line, a moment dated and read back | Data files; Audio; Vibration; config.json |
//! | [`points_csv`] | points.csv read back a line at a time: its header by name, each row's kind, place, window, flags and means; the cells of a CSV line, events.csv's too | The CSV files |
//! | [`results`] | the board's report, results.json: the run's summary -- its duration, its points planned and recorded, its flags, the card space it takes, each quantity's least and greatest, the best thrust per watt, the room, the stops and warnings -- and every dwell, streamed from points.csv, config.json, events.csv and the folder's size | The report |
//! | [`json`] | the JSON reader and writer, and an experiment's own config.json members | config.json |
//! | [`members`] | the device's config.json members the device page edits: their table, each one's form, range and help, the check of a typed value, the microphones' buses as the board takes them and the fixed buses in their place, and Retry by id's refusal of other buses, offsets or axes than an experiment ran with | config.json; Commands, `config`; After a stop or a reset |
//! | [`axes`] | the vibration sensor's axes in the stand's: config.json's text read by the one rule, a right-handed set only, written back without spaces, a sample turned into the stand's axes, and stand.md's axes, the board's fallback | config.json; Vibration |
//! | [`banner`] | the stopped page's sentence | A stop |
//! | [`air`] | the room's air from the room sensors' own readings: each part's temperature plus its offset from config.json, a relative humidity moved to that temperature by the Magnus formula, and the room's temperature the SHT45's, else the BMP280's | config.json, `calibration`; Commands, `sensor` |
//!
//! ## Conventions
//!
//! Times are microseconds since the board's boot, `i64`, named `<what>_us` as protocol.md's
//! fields are (`time_us`, `start_us`); a window is `[start_us, end_us)`. Speeds and targets are
//! RPM in `f32`, and so are the parameters, which the firmware keeps as `f32`, but the report's
//! ([`points_csv`], [`results`]), which reads every number from its text as an `f64`, as the
//! analyzer does; a mean worked from raw counts is `f64`, so that an integer sum stays exact. A
//! value the board does not have is `None`, printed `-` in a line and an empty cell in a CSV file,
//! never a zero. API.md, beside this crate, lists every public item and who writes it.

// **An `Option`'s two outcomes are spelled out in a `match` here**, `Some` and `None` each with its
// own arm, rather than folded into `unwrap_or`, `map` or `?`, and so are a `Result`'s when it is
// turned into an `Option`, rather than folded into `ok()`; a `match` that answers `true` or
// `false` names both, rather than hiding one in `matches!`; and a search is a `for` loop that
// returns what it finds, rather than `iter().find()`. Explicit over terse, so the code reads
// plainly to someone learning the language. Clippy suggests the folds; these lints are allowed
// for the whole crate so that it does not.
#![allow(
    clippy::manual_unwrap_or,
    clippy::manual_unwrap_or_default,
    clippy::manual_map,
    clippy::manual_ok_err,
    clippy::question_mark,
    clippy::match_like_matches_macro,
    clippy::manual_find
)]

pub mod air;
pub mod axes;
pub mod banner;
pub mod check;
pub mod draft;
pub mod files;
pub mod json;
pub mod members;
pub mod plan;
pub mod plant;
pub mod points;
pub mod points_csv;
pub mod record;
pub mod results;
pub mod sequence;
pub mod settle;
pub mod speed_loop;
pub mod strength;
pub mod supply;
pub mod turning;
pub mod types;
pub mod vibration;
pub mod watch;
pub mod window;

// `pub use types::*` puts every shared type at the crate's root as well: `experiment::Telemetry`
// is `experiment::types::Telemetry`, the same type under a shorter path, not a copy. The `*` is a
// glob: everything public in `types`.
pub use types::*;
