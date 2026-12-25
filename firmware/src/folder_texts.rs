//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The texts an experiment's folder is written from, made in PSRAM**: README.txt, which Start's
//! job writes once the folder is on the card, and config.json, which Start's job writes after it
//! and the card's thread writes again before each save and at the run's end (crate::journal).
//!
//! **Why PSRAM**: each is made on the card's thread a push at a time, its `String` doubling its
//! room as it grows and its blocks held twice for the moment each move takes. README.txt is some
//! 14 KB of text, 22 KB of room once done and 36 KB at its peak; config.json's text some 3 KB, the
//! device's part parsed again into a tree beside the members and the text rendered from them,
//! some 23 KB at its peak (crates/firmware_host, tests/start_memory.rs, on the desktop). In
//! internal RAM they were taken at the same moments as FatFs's 32 KB for clearing a new folder's
//! cluster, and beside the Wi-Fi's, and brought its least free down to a few KB. Both texts are
//! only ever written to the card, from where they lie, as the recordings are, and never read into:
//! the card's reads stay out of PSRAM (sdkconfig.defaults, `CONFIG_FATFS_ALLOC_PREFER_EXTRAM`;
//! crate::placement).
//!
//! **Here, where the desktop compiles it**: this file uses nothing of ESP-IDF, so
//! crates/firmware_host compiles it, with its own stand-in for `placement`, and its
//! tests/start_memory.rs counts what each text takes in PSRAM and in internal RAM. journal.rs,
//! which calls it, needs ESP-IDF and is checked on the board, by the `memory` command's lines.

use experiment::json::ExperimentMembers;

use crate::config::Config;
use crate::parameters::Parameters;
use crate::placement;

/// **README.txt's text, made in PSRAM**: `build`, the function that writes it for an id and
/// whether the run is a dry run (sequencer.rs, `readme`), run inside `placement::in_psram`, so
/// that every block it makes, the text it answers among them, is PSRAM's. `fn(&str, bool) ->
/// String` is a plain function's type, a pointer to code that captures nothing.
pub fn readme(build: fn(&str, bool) -> String, id: &str, dry_run: bool) -> String {
    placement::in_psram(|| build(id, dry_run))
}

/// **An experiment's config.json, made in PSRAM**: the device's keys with the values the run
/// started with, then the experiment's own members after them (config.rs,
/// `Config::experiment_text`), every block of it inside `placement::in_psram`, the text it answers
/// among them.
pub fn config_json(config: &Config, parameters: &Parameters, kv_source: &str, members: &ExperimentMembers) -> String {
    placement::in_psram(|| config.experiment_text(parameters, kv_source, members))
}
