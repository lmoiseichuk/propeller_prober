# crates/experiment: the interface

propeller_prober's experiment without its hardware: every rule of an experiment that needs no
board, built into the firmware and tested on the desktop with the stable toolchain, as
crates/screen is for the display. doc/protocol.md specifies the rules; where it is silent, the
crate proposes one, each listed below under "What the crate proposes beside protocol.md". This
page lists every public item, the group of modules it belongs to, and the conventions they
share.

**State: written and integrated**, the report's modules (E) too, which the firmware's report.rs
calls. Every module is written, with no `todo!()` left; `cargo build`, `cargo test` (every test
file, tests/whole_run.rs included), `cargo clippy --all-targets` and `cargo fmt --check` pass with
the stable toolchain.

## The files

| Group | Source files | Test files |
|---|---|---|
| A, the setup | src/points.rs, src/plan.rs, src/strength.rs, src/draft.rs, src/check.rs | tests/points.rs, tests/plan.rs, tests/strength.rs, tests/draft.rs, tests/check.rs |
| B, the run's rules | src/settle.rs, src/turning.rs, src/watch.rs, src/vibration.rs, src/window.rs, src/supply.rs, src/speed_loop.rs | tests/settle.rs, tests/turning.rs, tests/watch.rs, tests/watch_memory.rs, tests/vibration.rs, tests/window.rs, tests/supply.rs, tests/speed_loop.rs |
| C, the run | src/sequence.rs, src/plant.rs | tests/sequence.rs, tests/plant.rs, tests/whole_run.rs, tests/dry_run.rs |
| D, the files | src/record.rs, src/files.rs, src/json.rs, src/members.rs, src/axes.rs, src/air.rs, src/banner.rs | tests/record.rs, tests/files.rs, tests/json.rs, tests/members.rs, tests/axes.rs, tests/air.rs, tests/banner.rs |
| E, the report | src/points_csv.rs, src/results.rs; examples/results.rs | tests/points_csv.rs, tests/results.rs, tests/results_memory.rs, tests/whole_run.rs |
| shared | Cargo.toml, rust-toolchain.toml, src/lib.rs, src/types.rs, API.md | tests/types.rs, tests/fixtures/mod.rs |

**The interface is held still by the tests.** The shared types, the module list and the
signatures are what the firmware codes against: each module's test file names its public items
with their exact types, and tests/types.rs the shared types', so that a change to one stops a
test from compiling rather than the firmware's build later. Such a change is made in the module,
in its test file and here, together.

**Private items are each module's own.** A struct's private fields, private helpers, private
constants and the inside of every function are free to change. A public constant's value may be
corrected against protocol.md; its name and type stay.

## Conventions

- **Every file** starts with `//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk
  under MIT License`, then a module comment: what it is for, and the protocol.md section that
  specifies it. Tests go in tests/<module>.rs, one file per module, tests/whole_run.rs for the
  simulated experiment, and tests/results_memory.rs and tests/watch_memory.rs, binaries of their
  own for their counting allocators. **No dependency beyond std**, in `[dependencies]` or `[dev-dependencies]`.
- **Style** (the owner learns Rust from this code): full words in names, a unit suffix only where
  it is protocol.md's own (`time_us`, `target_rpm`, `thrust_g`, `dwell_s`, `power_w`); an explicit
  `match` and guard clauses over combinator chains; comments that explain the Rust idiom where it
  is not obvious and the reason behind each rule with its protocol.md section. The crate allows
  the Clippy lints that push the other way (src/lib.rs says which). `cargo fmt` with the default
  settings, as crates/screen.
- **Numbers that protocol.md quotes become the tests' expected values**, and figures protocol.md
  states by hand should come from the crate (the example's size, for one).
- **Times** are microseconds since the board's boot, `i64`, named `<what>_us`; a window is
  `[start_us, end_us)`.
- **Speeds and targets** are RPM in `f32`, as are the parameters, which the firmware keeps as
  `f32`, but the report's (points_csv.rs, results.rs), which reads every number from its text as
  an `f64`, as the analyzer does. **Raw counts** stay the integers the telemetry line prints (`cell_raw: i32`,
  `ina226_bus_raw: u16`, `electrical_rpm: u32`), so that a sum of them is exact. **Means** and
  quantities worked from counts (thrust, volts, amperes, watts) are `f64`.
- **No value is `None`**, printed `-` in a line and an empty cell in a CSV file, never a zero.
- **Flags** are a [`Flags`] set: a line's are separated by commas, `-` for none
  (`Flags::line_words`); points.csv's by `;`, empty for none (`Flags::words(";")`).
- **Orders of fields** are protocol.md's: the telemetry record's fields are the line's keys in its
  order; `Means` follows points.csv's columns; `Position::ALL` is top, plane, bottom;
  `WatchRule::ALL` thrust, power, sound, speed, vibration; `Axis::ALL` x, y, z.
- **Megabytes** are 1,000,000 bytes, as protocol.md's figures are.
- **"The example"** is protocol.md's 100 mm example; tests/fixtures/mod.rs has it as
  `the_100_mm_example()`, with `calibrated()`, protocol.md's defaults plus `pole_pairs` 7 and a
  calibration (empty 80,000 counts, 1,000 counts per gram, a moving mass of 45 g). A test file
  takes them with `mod fixtures;`; a fixture of its own stays in that test file.

## How the board uses it

The firmware's sequencer.rs holds a `Sequence` and calls `Sequence::pass` once a main-loop pass
with an `Observed`, carrying out each `Order` with a call it already has. In a dry run it routes
`Order::Speed` to a `Plant` instead of the ESC (armed at zero throttle only), stops the plant at
every stop and at `Order::Disarm` (`Plant::stop`), and reports the plant's speed in
`Observed::speed` and its target and set point in `MotorSeen`. The orders `retry`, `end` and `trip`
answer are carried out at the next pass, where the motor is lent, so the console's `ok trip` comes
before the `stop` line; and the card stays held from Start to the run's last file, waiting
included, so the firmware takes no `HoldCard` or `ReleaseCard`.
tests/dry_run.rs drives a dry run wired that way, and prints its lines. journal.rs writes the rows with
record.rs's printing, names files with files.rs, and writes config.json with json.rs, its
experiment's members from the sequence's readers (`setup`, `config_state`, `progress`, `stops`,
`weighed_mass_g`, `microphones`, `room_noise`, `supply_voltage_mv`). config.rs keeps its file work
and its own JSON reader and writer, which keep every member and every number's text; it hands its
`charger_current_ma` table to `supply::charger_current_ma` as json.rs's `Json`, the rule the
host analyzer's head follows. At Start the firmware hands `Begin` a
`room_noise` holding only the last `listen` it answered, as a `Listened`, when it is no more than
15 minutes old, and the voltage `supply::steady_voltage` answers -- the second steady, and
motor.rs's voltage held at rest and the newest INA226 reading within 2 % of its mean, near a
setting or not, else none, which the guard then learns; every pass it hands `Observed::supply`
the supply's last second from
readings.rs, and it judges the heartbeat while `Sequence::heartbeat_judged` holds, which it does
not in the silence after, and does after a card's failure while the ended run still brings its
motor down to the start.

**Retry by id** reads the interrupted experiment back with `json::read_experiment`, answers
`inspection_needed` while `sequence::inspection_needed` holds for its `stops`, or
`sequence::may_have_turned` for its setup and progress, and `inspected=yes` was not given, holds the
card, refuses (`refused`) while `supply::resume_refusal` says the supply holds steadily no voltage,
or one more than 10 % from the one config.json kept (`supply::kept_voltage_mv`: its
`supply.voltage_mv`, or an older file's `setting_v` × 1000), and while `members::resume_refusal`
says the buses, offsets, axes or room sensors' temperature offsets the board records with differ
from those its config.json says it ran with (each a `members::InUse`: the firmware's recorder.rs, tower.rs and
readings.rs give the ones in use, and config.rs reads the experiment's by the board's own rule,
fallbacks and all -- `members::FIXED_BUSES`, 0 dB, `axes::FIXED_AXES`, 0 °C), and begins a
`Sequence` with `resume` (its `progress`), its `stops`, its `weighed_mass_g`, that voltage and its
whole `room_noise`, its parameters' `microphones` cut to the positions config.json's `microphones`
lists, so that one left out at the silence for reading only zeros stays out. It adds a
`json::Resumption` to the members it writes: the new boot's clock, the retry's moment, the sweep and
attempt `Sequence::resumes_at` answers, and the number of stops read back. The first pass then
confirms the inspection, says `event kind=inspected` and `event kind=retry`, and writes config.json;
a run whose silence was never kept records the silence first, and one whose sweeps were all done
records the silence after alone, compared with the `silence_dba` read back, or is done at once when
that was kept too.

**config.json is never behind the card**: the sequence orders `WriteConfig` before every
recording's `Save`, once a pass, so a reset leaves it naming every attempt and recording whose
files may be on the card, and Retry by id names and numbers its own past them.

**The base's conditions**: whenever a `set` names a base, the firmware reads the base's config.json
on the card's thread -- in the same read as its five numbers for `copy_points=yes` -- and hands its
top-level members to `check::base_conditions`, keeping the answer with the base's id. While that id
is the draft's base, the check is given `Board::base`: `BaseConditions::Reading` until the read
answers, for at most 10 s, and Start answers `busy` meanwhile; then `Read`, or `Unread` with the
reason, a read the card's thread has not answered in those 10 s among them. Today's conditions are
the board's: the wall clock, the room's SHT45, motor.rs's voltage at rest, the firmware's version,
`pole_pairs`, kv as config.json keeps it (to 0.1, as parameters.rs prints it) and the device's
`esc.settings`. `experiment check` prints `check::condition_lines` after the `check` lines, its
dates at the offset of the `time` line in force.

**The report**: at a run's end, once its marker is removed and before the card is given back, and
on `report id=<id>`, the firmware's report.rs reads the experiment's config.json through
`results::read_facts`, which keeps the members the report reads, at most
`results::FACTS_MOST_VALUES` values of them, and reads every other through,
counts the folder's bytes through FatFs with `results::counted_on_card` as the rule, and hands `results::write` points.csv and events.csv each behind a 4 KB reader and
results.json.new behind a 4 KB writer, then renames it; `files::is_experiment_id` checks the id
first. No base is read.

## src/types.rs: the shared types

Re-exported at the crate root: `experiment::Telemetry` is `experiment::types::Telemetry`.
Implemented already: each enum's `word`, `from_word` and `ALL`; `Flags`; `RunParameters::default`
and its three accessors; `Observed::at`; `WindowKind`'s accessors; `Window::duration_us`;
`ZeroReading::from_means`; `WaitReason`'s two accessors; `StopReason::needs_inspection`.

### The protocol's words

Each has `ALL` (every value, in protocol.md's order), `word(self) -> &'static str` and
`from_word(&str) -> Option<Self>`.

| Type | Values (words) | Where |
|---|---|---|
| `Leg` | `up`, `down` | Points |
| `Phase` | `silence`, `arm`, `zero`, `ramp`, `settle`, `dwell`, `save`, `turn` | the status line's `phase` |
| `Kind` | `propeller`, `baseline` | An experiment |
| `Direction` | `normal`, `reversed` | Steps, 1. Arm |
| `Position` | `top`, `plane`, `bottom`; also `index(self) -> usize`, 0 to 2 | config.json, `microphone_buses` |
| `Axis` | `x`, `y`, `z`, the stand's; also `index(self) -> usize`, 0 to 2 | Vibration; the vibration rule's and the ceiling's axis |
| `MotorState` | `idle`, `arming`, `armed`, `run`, `stopped`; `Default` is `Idle` | States; the telemetry line's `state` |
| `ExperimentState` | `idle`, `running`, `waiting`, `done`, `ended`; `Default` is `Idle` | the `experiment_state` reading |
| `ConfigState` | `running`, `done`, `ended`, `interrupted` | config.json's `state` |
| `WatchRule` | `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed`, `watch_vibration` | The watch |
| `StopReason` | `overspeed`, `force_limit`, `esc_silent`, `ina226_silent`, `no_rotation`, `supply_high`, `supply_low`, `current_high`, `power_high`, `vibration_high`, `heartbeat`, `Watch(WatchRule)`, `trip`, `client`; also `needs_inspection(self) -> bool`, false only for `client` and `heartbeat` | Limits; After a stop |
| `EventKind` | `start`, `silence`, `sweep`, `point`, `turn`, `range`, `power`, `zero_drift`, `inspected`, `retry`, `done`, `ended`, `interrupted`, `stopped` | Other lines, `event` (`stopped` proposed: it carries the banner); `silence` for both silences, the second's text `the silence after the sweeps, <dwell_s> s` |
| `EventsRowKind` | `command`, `reply`, `boot`, `stop`, `warning`, `event`, `note`, `clock`, `client`, `card` | events.csv's `kind` |
| `RowKind` | `silence`, `zero_before`, `dwell`, `zero_turn`, `zero_after`, `silence_after`; also `is_zero(self) -> bool` | points.csv's `kind`, as `WindowKind::word` prints it and points_csv.rs reads it back |
| `Flag` | points.csv's `unsettled`, `aborted`, `throttle_limited`, `in_range`, `near_power`, `zero_drift`, `card_error`, `room_changed`; the lines' `above_9v`, `watch_armed`, `near_speed_cap`, `heartbeat_late`, `hx711_late`, `lost_sample`, `vibration_lost`, `i2c_error`, `audio_overrun`, `link_drop`; and `dry_run` (proposed) | The CSV files; the flags row |

`Source` is `Microphone(Position)` or `Vibration`; `word` gives index.csv's `microphone` column.

### Flags

`Flags` is a set of `Flag`, one bit each, `Copy`: `none()`, `of(&[Flag])`, `insert`, `remove`,
`contains`, `is_empty`, `merge(other)`, `words(separator) -> String` (in `Flag::ALL`'s order,
empty for none) and `line_words() -> String` (commas, `-` for none).

### Refusals, stops and history

| Type | Fields | Meaning |
|---|---|---|
| `Refusal` | `code: &'static str`, `text: String` | an error's code and words, as `error <command> code= text=` prints them |
| `Stop` | `time_us`, `reason: StopReason`, `value: String` | a `stop` line |
| `WaitReason` | `Stopped(Stop)`, `NotArmed { time_us, code: String }` or `SpeedRefused { time_us, code: String }`; `time_us()`, `needs_inspection()` (never for a refused order) | why a run waits |
| `StopRecord` | `why: WaitReason`, `sweep`, `attempt`, `leg`, `point` (each `Option`), `inspected_us: Option<i64>` | config.json's `stops` |
| `Progress` | `silence_kept`, `silence_after_kept` (`bool`), `sweeps_done`, `sweep` (0 before the first), `attempt`, `recordings` (all `u32`); `Default`, as Start leaves it | config.json's `progress`, which Retry by id reads back |
| `Clock` | `set_time_us`, `unix_ms`, `utc_offset_min: i32`, `by: String` | config.json's `clock`: the board's microsecond 0, dated |
| `Listened` | `levels_dba: [Option<f64>; 3]` (`Position::ALL`'s order, `None` for a `-`), `age_s: u32` | the last `listen` answered before Start, within 15 minutes of it, and its age in whole seconds |
| `RoomNoiseRecord` | `listen: Option<Listened>`, `silence_dba`, `silence_after_dba`, `floor_dba` (each `[Option<f64>; 3]`); `Default`, all none | config.json's `room_noise`: the listen, each silence's level less its offset, and their floor, none until kept; an older file reads as `Default` |

### The telemetry record

`Telemetry`, one line as a value, built every `telemetry_period_ms` shown or not; `Default` is
empty (`idle`, every value `None`). Fields, the line's keys in its order:

| Field | Type | Field | Type |
|---|---|---|---|
| `sequence` | `u32` | `ina226_time_us` | `Option<i64>` |
| `time_us` | `i64` | `ina226_bus_raw` | `Option<u16>`, 1.25 mV a step |
| `state` | `MotorState` | `ina226_shunt_raw` | `Option<i16>`, 2.5 µV a step |
| `target_rpm` | `Option<f32>`, printed whole | `esc_time_us` | `Option<i64>` |
| `set_point_rpm` | `Option<f32>`, printed whole | `esc_temperature_c` | `Option<u8>` |
| `throttle` | `u16`, 0 to 1999 | `esc_voltage_mv` | `Option<u32>` |
| `good_replies` | `u32` | `esc_current_ma` | `Option<u32>` |
| `bad_replies` | `u32` | `wake_pa` | `Option<f32>`, printed to 0.001 |
| `electrical_rpm` | `Option<u32>` | `vibration_mg` | `Option<f32>`, printed to 0.1 |
| `cell_time_us` | `Option<i64>` | `recording` | `Option<u32>`, see below |
| `cell_raw` | `Option<i32>` | `flags` | `Flags` |

### The board's health

`HealthRow`, the main board's health once a second (protocol.md, "The board's health"), read by
the firmware's health.rs; `Default` is empty (time 0, every value `None`). Fields, health.csv's
columns in its order: `time_us: i64`; `cpu_percent: Option<f32>`, the busier core's load, printed
to 0.1; `internal_free_kb`, `internal_min_kb`, `psram_free_kb: Option<u32>`, KB of 1,024 bytes;
`chip_c: Option<f32>`, printed to 0.1; `cpu0_percent`, `cpu1_percent: Option<f32>`, each core's
load, printed to 0.1, appended from firmware 0.7 on.

### Measurements beside the record

| Type | Fields | Meaning |
|---|---|---|
| `SpeedSample` | `time_us`, `rpm: f32`, `weight: u32` | the speed the rules use: a record's electrical RPM ÷ `pole_pairs` weighted by its good replies, or the plant's in a dry run |
| `SoundBlock` | `position`, `time_us`, `level_db: f32` | a microphone's 50 ms A-weighted level, before its offset, for the sound rule |
| `VibrationBlock` | `time_us` (the block's end), `levels_mg: [f32; 3]` | each axis's RMS less its mean over a 50 ms block, in the stand's axes, for the vibration rule (src/vibration.rs makes it) |
| `RoomRead` | `time_us`, `pressure_pa`, `temperature_c`, `humidity_percent`, `sht45_temperature_c`, `sht45_humidity_percent`, `bmp280_temperature_c`, `sht45_room_temperature_c`, `sht45_room_humidity_percent`, `bmp280_room_temperature_c` (each `Option<f32>`) | a once-a-second read of the room's air: the room's temperature the SHT45's made the room's with its offset, else the BMP280's with its own, the humidity the SHT45's alone; each part's own beside them, before any offset, and each made the room's with its own offset |
| `Aht20Read` | `time_us`, `temperature_c`, `humidity_percent`, `room_temperature_c`, `room_humidity_percent` (`f32`) | one AHT20 measurement in a run, every 2 s, with the moment it was read: its own reading and the same made the room's with its offset, never the room's |
| `SoundLevel` | `position`, `level_db: Option<f32>` (`None`: zeros, a silent microphone), `dropped_frames: u32` | one microphone's recording of a window, before its offset |
| `VibrationSummary` | `x_mg`, `y_mg`, `z_mg`, `rate_hz` (`f64`), `lost: u32` | the vibration recording's per-axis RMS less the mean, its rate, the samples lost |
| `RecordingsBack` | `sound: Vec<SoundLevel>`, `vibration: Option<VibrationSummary>`; `Default` | a window's recordings once all are in; a position missing was given up on |

### The setup and the parameters

| Type | Fields |
|---|---|
| `PointNumbers` | `start_rpm`, `top_rpm`, `step_up_rpm`, `step_down_rpm` (`f32`), `down_offset_rpm: Option<f32>` (`None`: the down step) |
| `Propeller` | `id: String` (`propeller=`), `diameter_mm: Option<f32>`, `blades: Option<u32>`, `mass_g: Option<f32>`, `material: String`, `layer_strength_mpa: Option<f32>`, `density_g_cm3: Option<f32>` |
| `Setup` | `kind`, `direction: Direction`, `name`, `description`, `room_temperature_c: Option<f32>`, `propeller`, `points: PointNumbers`, `dwell_s: u32`, `sweeps: u32`, `top_turn_zero: bool`, `base: Option<String>`, `points_from: Option<String>`, `dry_run: bool`, `vibration: VibrationLimits` |
| `VibrationLimits` | `watch_percent`, `watch_floor_g`, `limit_g` (`f32`): the experiment's own watch on vibration and its ceiling, the draft's `watch_vibration_percent`, `watch_vibration_floor_g`, `vibration_limit_g`; `Default` 100, 1, 11 |
| `Microphone` | `position`, `offset_db: f32`: a position recorded and its swap-test offset |
| `RunParameters` | the parameters' own names: `pole_pairs: Option<u32>`, `shunt_milliohm`, `throttle_margin`, `ramp_up_rpm_per_s`, `ramp_down_rpm_per_s`, `arm_ms: u32`, `cell_rating_g`, `counts_per_gram`, `empty_counts`, `moving_mass_g` (`Option<f32>`), `range_percent`, `force_limit_percent`, `power_soft_percent`, `power_hard_limit_w`, `charger_current_ma: u32`, `telemetry_period_ms: u32`, `kv`, `microphones: Vec<Microphone>`, `watch_thrust_percent`, `watch_thrust_floor_g`, `watch_power_percent`, `watch_power_floor_w`, `watch_sound_db`, `watch_sound_ms: u32`, `watch_speed_percent`, `watch_speed_ms: u32`, `watch_vibration_percent`, `watch_vibration_floor_g` (the last two the kept parameters' as copied, which the sequence replaces with its setup's own; the ceiling is not here: the firmware hands the motor the setup's at the arming) |

`RunParameters::default()` is protocol.md's table (pole pairs and calibration unset, the three
microphones at offset 0, the charger's 3,000 mA); `calibrated()`, `telemetry_period_us()` and
`positions()` answer what their names say.

### Points and windows

| Type | Fields / variants | Meaning |
|---|---|---|
| `Point` | `sweep`, `attempt`, `leg`, `index` (from 1 in its leg), `target_rpm` | a target held for a dwell |
| `WindowKind` | `Silence`, `ZeroBefore { sweep, attempt }`, `ZeroTurn { .. }`, `ZeroAfter { .. }`, `Dwell(Point)`, `SilenceAfter`; `word()` (points.csv's `kind`, `silence_after` for the last), `row_kind() -> RowKind` (the kind alone, whose word it is), `records()` (the silences and dwells), `sweep()`, `attempt()`, `point()` (none for the silences) | what a window is for |
| `Window` | `kind`, `start_us`, `end_us`, `recording: Option<u32>`; `duration_us()` | a window, its start 50 ms after it is asked for |

### What a window gives

| Type | Fields | Meaning |
|---|---|---|
| `Means` | `samples: u32`, then each `Option<f64>` in points.csv's order: `thrust_g`, `cell_mean`, `cell_deviation`, `rpm`, `supply_v`, `current_a`, `power_w`, `power_less_idle_w`, `sound_top_dba`, `sound_plane_dba`, `sound_bottom_dba`, `wake_pa`, `wake_deviation_pa`, `vibration_x_mg`, `vibration_y_mg`, `vibration_z_mg`, `vibration_rate_hz`, `vibration_lost: Option<u32>`, `room_pressure_pa`, `room_temperature_c`, `room_humidity_percent`, `esc_temperature_c`, then, after the watch's columns, `sht45_temperature_c`, `sht45_humidity_percent`, `bmp280_temperature_c`, `aht20_temperature_c`, `aht20_humidity_percent`, then each made the room's, `sht45_room_temperature_c`, `sht45_room_humidity_percent`, `bmp280_room_temperature_c`, `aht20_room_temperature_c`, `aht20_room_humidity_percent`; `Default` | a window's means |
| `RoomNoise` | `position`, `before_dba`, `after_dba`, `floor_dba`, `change_db` (`f64`), `changed: bool` | one microphone's room over a run: its level in each silence less its offset, the floor their energy mean, after less before, and more than 3 dB apart |
| `ZeroReading` | `cell_mean`, `current_a`, `wake_pa` (`Option<f64>`); `from_means(&Means)` | the last zero, which later windows are reckoned from as their rows are written, the silence after's from the zero after |
| `Excursions` | `thrust`, `power`, `sound`, `speed`, `vibration` (`Option<f32>`) | each rule's largest excursion at a point, signed, as a share of its band: 1.0 is the edge |
| `Fired` | `rule`, `excursion: f32` (signed %, or dB for sound: the stop's value), `over_us: i64` (from the last sample inside the band), `time_us`, `axis: Option<Axis>` (the vibration rule's) | a rule of the watch that fired |

### Rows and lines

| Type | Fields | Printed by (record.rs) |
|---|---|---|
| `PointsRow` | `window`, `flags`, `means`, `watch: Excursions` | points.csv |
| `IndexRow` | `file: String` (path in the folder), `source`, `window`, `rpm: Option<f64>` | index.csv |
| `DwellLine` | `point`, `rpm`, `thrust_g`, `power_w`, `sound_top_dba`, `sound_plane_dba`, `sound_bottom_dba` (`Option<f64>`), `flags` | the `dwell` line |
| `EventsRow` | `time_us`, `client: Option<String>` (`None`: the board), `kind: EventsRowKind`, `text` | events.csv |
| `RunStatus` | `experiment: Option<String>`, `experiment_state`, `phase`, `sweep`, `sweeps`, `leg`, `point`, `points`, `remaining_s`, `target_rpm`, `rpm` (the plant's in a dry run), `thrust_g: Option<f64>`, `watch_rule`, `watch_percent`, `flags` (`in_range`, `near_power`, `watch_armed`, `dry_run`); `Default` | the status line's experiment fields |

### The step machine's interface

`MotorSeen`: `state`, `target_rpm`, `set_point_rpm`, `throttle_limited`, `stops: u32` (every stop
since boot, counted, so none is missed and the sequence tells its own), `last_stop: Option<Stop>`,
`arm_failed: Option<Refusal>` (in the pass an ordered arming failed), `speed_failed:
Option<Refusal>` (in the pass after an ordered speed was refused; never in a dry run); `Default`.

`Observed`, one pass: `now_us`; `record: Option<Telemetry>` (the record that closed this pass);
`speed: Option<SpeedSample>`; `motor: MotorSeen`; `recordings: Option<RecordingsBack>` (in the
pass the last came back); `buffers_home: bool` (the last save done and every buffer back with its
bus); `card_idle: bool` (no experiment card job outstanding); `card_failed: bool` (`warning
card`); `screen_drawn: bool`; `sound_blocks: Vec<SoundBlock>`; `vibration_blocks: Vec<VibrationBlock>`; `room: Option<RoomRead>`;
`aht20: Option<Aht20Read>` (a new AHT20 measurement, every 2 s in a run);
`supply: Option<supply::Second>` (the supply's last second, its mean and its lowest, for the guard
on the experiment's voltage). `Observed::at(now_us)` is a pass in which nothing happened: idle
card, buffers home, screen drawn, no supply read.

`Page`: `Run`; `Recording { window, points: u32, last: Option<DwellLine> }`; `Stopped { banner }`.

`SavedFile { source, row: IndexRow }`: one file to write at `row.file`. `Save { window, files }`.

`Order`, each one call in sequencer.rs:

| Order | The firmware does |
|---|---|
| `Arm { speed_cap_rpm, zero_only, direction }` | `speed_cap_rpm` set (top × 1.03), then `Motor::arm`, zero throttle only in a dry run, and the spin direction sent once armed |
| `Speed(f32)` | `Motor::speed` (the plant's in a dry run); 0 is zero throttle, a coast |
| `Disarm` | `Motor::disarm`, the speed cap put back; never in the pass that gives a turning motor its zero throttle, which coasts to 0 first |
| `Stop { reason, value }` | `Motor::stop`: a watch rule, `trip`, the client's stop before `experiment end` |
| `Show(Page)` | the page on the screen |
| `OpenWindow { window, microphones, vibration }` | a recording of those positions (and the vibration sensor) from `start_us`, or a zero's window; the display quiet until it ends |
| `PointsRow(PointsRow)` | the row to the journal |
| `DwellLine(DwellLine)` | the line to every client |
| `Save(Save)` | the files written (`.new`, synced, renamed), then their index.csv rows, then the rows waiting, then the buffers home |
| `Event { kind, text }` | an `event` line to every client, and so an events.csv row |
| `Warning { code, text }` | a `warning` line: `microphone_silent`, `pushing`, `room_changed` |
| `WriteConfig` | config.json written again, from the sequence's state as the pass left it: before every save, once a pass |
| `Flush` | the journal's rows to the card now |
| `HoldCard`, `ReleaseCard` | the card held against downloads before the run's writes, or free while it waits and once it is over |
| `RemoveMarker` | experiments/running.txt removed, last |

## A, the setup

### src/points.rs: the five numbers to two legs (protocol.md, "Points")

| Item | Meaning |
|---|---|
| `MOST_POINTS_IN_A_LEG: usize = 60` | more is a refusal |
| `struct Legs { up: Vec<f32>, down: Vec<f32> }` | a sweep's targets, in run order |
| `struct TooManyPoints { leg: Leg, at_least: usize }` | a leg over the limit; counted, never built, past 61 |
| `fn legs(&PointNumbers) -> Result<Legs, TooManyPoints>` | both legs to the planned top |
| `fn down_leg(&PointNumbers, top_rpm: f32) -> Result<Vec<f32>, TooManyPoints>` | the down leg from a top, the planned one or the last point dwelled |
| `fn down_offset_rpm(&PointNumbers) -> f32` | the offset in use: set, or the down step |

Tests: the example, 12 up (3,000 ... 14,000) and 11 down (13,500 ... 3,500); offset omitted is the
down step; half a step falls between the up points; offset 0 measures the top again; a top not on
the step is still the last up point; start equal to top; a down leg from a turned top; more than
60 points in a leg refused.

### src/plan.rs: size, duration, time left (protocol.md, "Points", "Audio", "Vibration")

| Item | Meaning |
|---|---|
| `WAV_HEADER_BYTES = 512`, `AUDIO_BYTES_PER_SECOND = 144_000`, `VIBRATION_BYTES_PER_SECOND = 15_040`, `TELEMETRY_BYTES_PER_SECOND = 2_000`, `MARGIN_BYTES = 64 MB`, `BYTES_PER_MEGABYTE = 1_000_000` (`u64`) | the byte rules |
| `SETTLE_ESTIMATE_S = 5.0`, `STILL_S = 3.0`, `ZERO_S = 5.0`, `AFTER_DISARM_S = 3.0` (`f32`) | the duration's estimates; the last, the ESC idle before the silence after |
| `struct Plan { up_points, down_points: usize, sweeps: u32, wav_bytes, telemetry_bytes: u64, duration_s: f32 }` | a plan |
| `Plan::bytes`, `needed_bytes` (with the margin), `megabytes`, `minutes`, `dwells` | its figures |
| `fn plan(&Setup, &RunParameters, vibration: bool) -> Result<Plan, TooManyPoints>` | the plan of a setup: the two silences' recordings and every dwell's |
| `fn recording_bytes(dwell_s: u32, microphones: usize, vibration: bool) -> u64` | one recording's files: 4,321,536 bytes for three microphones and 10 s, 4,472,448 with the vibration sensor |
| `fn remaining_s(&Plan, points_to_come: u32, points_done: u32, elapsed_us: i64) -> u32` | the status line's `remaining_s` |

Tests: the example's 111,811,200 bytes of WAV files, 25 recordings of 4,472,448 (111.8 MB,
protocol.md's "112 MB"); its duration worked by hand from protocol.md's steps, each leg's end
coming down to the start at `ramp_down_rpm_per_s` before its coast, 432.0 s or 7.2 minutes,
protocol.md's "about 7 minutes"; a turn from 22,000 RPM to a 2,200 start, 19.8 s at 1,000 RPM/s;
with no zero at the turn, the example worked by hand again, 405.1 s, the WAV files the same; a
sweep with no down leg, one zero either way; 112.7 MB with telemetry at 2 kB/s over that duration;
fewer microphones, no vibration; the 64 MB margin; `remaining_s` from the mean time a point has
taken.

### src/strength.rs: the printed propeller's limit (readme.md, "Printed-propeller strength")

| Item | Meaning |
|---|---|
| `struct Material { layer_strength_mpa: f32, density_g_cm3: f32 }`; `PLA` = 15 MPa, 1.24 g/cm³ | what the limit rests on |
| `SAFETY_FACTOR: f32 = 4.0` | the factor kept |
| `fn tip_speed_limit_metres_per_second(Material) -> f32` | 77.8 m/s for PLA |
| `fn speed_limit_rpm(diameter_mm: f32, Material) -> f32` | the limit in RPM |

Tests: PLA at 50, 75 and 100 mm: 29,706, 19,804 and 14,853 RPM, readme.md's 29,700, 19,800 and
14,900 rounded to the hundred; another material scaled by √(strength ÷ density).

### src/draft.rs: the setup's fields (protocol.md, "Commands"; `dry_run`, `experiment show` proposed)

| Item | Meaning |
|---|---|
| `SETTABLE: [&str; 26]` | every field `experiment set` takes, protocol.md's order -- the sweep's, `top_turn_zero` last among them, the vibration's three after the propeller's -- then `dry_run`, `kind` and `direction` |
| `DWELL_S: RangeInclusive<u32> = 5..=30`, `SWEEPS = 1..=10`, `NAME_LONGEST = 40`, `LINE_LONGEST = 200` | the ranges |
| `VIBRATION_PERCENT: RangeInclusive<f32> = 0.0..=1000.0`, `VIBRATION_FLOOR_G = 0.0..=16.0`, `VIBRATION_LIMIT_G = 0.0..=16.0` | the vibration's three ranges, the kept parameters' too |
| `DRY_RUN_MARK: &str = "dry_"`, `fn has_dry_run_mark(&str) -> bool` | what a name may not begin with, in any case: a dry run's id carries it |
| `struct SetOutcome { copy_points: bool }` | a `set` asked for the base's numbers: the firmware reads its config.json, then calls `copy_points` |
| `fn new(Kind, dwell_s: u32, VibrationLimits, last: Option<&Setup>) -> Setup` | `experiment new`: the dwell and the vibration's three from the kept parameters |
| `fn set(&mut Setup, &[(&str, &str)]) -> Result<SetOutcome, Refusal>` | `experiment set`, all or none, `bad_argument` |
| `fn value(&Setup, field: &str) -> Option<String>` | a field as shown, `-` for none; a number as the shortest text that reads back as the same `f32`, never rounded |
| `fn show(&Setup) -> Vec<String>` | `item draft <field>=<value>` lines |
| `fn copy_points(&mut Setup, base_id: &str, &PointNumbers)` | the base's five numbers in, `points_from` set |
| `fn is_name(&str) -> bool` | 1 to 40 letters, digits, `-`, `_` |
| `fn material(&Propeller) -> Material` | the typed numbers when both are there, else PLA |

Tests: each field's range, all or none, `copy_points`, a name never beginning with `dry_`, every
value shown taken back unchanged.

### src/check.rs: the findings (protocol.md, "Points", the findings table)

| Item | Meaning |
|---|---|
| `BASELINE_TOP_RPM = 23_000`, `BASELINE_SUPPLY_SHARE = 0.9`, `START_OVER_LOWEST_STEADY = 1.2`, `MODE_NEARNESS = 0.05`, `BASE_ROOM_C = 5.0`, `MASS_LOWEST_G = -0.5`, `MASS_HIGHEST_G = 20`, `BASELINE_MASS_HIGHEST_G = 0.5`, `PROPELLER_MASS_LOWEST_G = 0.3` (`f32`); `BLADE_HARMONICS: u32 = 3`; `BASE_DAYS: i64 = 30` | the table's numbers |
| `enum Level { Refusal, Warning, Note }`, `word()` | a finding's rating |
| `struct Finding { level, code: &'static str, text }`, `line()` | `check level= code= text=` |
| `struct Conditions { date_unix_ms: Option<i64>, room_temperature_c, supply_rest_mv: Option<f32>, firmware, pole_pairs, kv, esc_settings, esc_rpm_range }` (all `Option`) | today's and the base's, compared; `supply_rest_mv` today's voltage held at rest (motor.rs's), the base's its kept voltage (`supply::kept_voltage_mv`), warned as `base_supply` when more than 10 % apart (`supply::moved`) |
| `enum BaseConditions { Reading, Read(Conditions), Unread(String) }` | the base's conditions as the board holds them: its config.json still being read, noted `base_reading`; read, compared; not read, warned `base_unread` with the words, the rest of the check as without a base |
| `struct Board { clock_set, card_free_bytes: Option<u64>, supply_top_rpm, lowest_steady_rpm, modes_hz: Vec<f32>, weighed_mass_g, silent_microphones: Vec<Position>, wake_sensor, vibration_sensor, room_sensors_missing: Vec<String>, today: Conditions, base: Option<BaseConditions> }` | what the check needs from the board; `base` `None` without a base |
| `fn base_conditions(&[(String, Json)]) -> Result<Conditions, String>` | a base's conditions from its config.json's top-level members: `started` (ISO 8601 with its offset, `files::unix_ms_from_iso_8601`), `room_temperature_c`, `supply::kept_voltage_mv` of `supply.voltage_mv` and `setting_v`, `firmware` (trimmed, 1 to 160 printable characters, `-` none, as a line's "no value"), `parameters.pole_pairs`, `parameters.kv`, `esc.settings` (by `config set`'s rule, `members::check`, as the board reads today's); the RPM range none. A member missing or unreadable is none, so that no line quotes a text a line cannot carry; only a file without a `kind` of `propeller` or `baseline`, not an experiment's, is an `Err` |
| `fn condition_lines(&Setup, &Board, utc_offset_min: i32) -> Vec<String>` | with a base whose conditions are read, an `item condition code=<code> today=<value> base=<value>` line for each condition either side knows, `code` its warning's: the dates as days at the offset, the room as its warning words it, the supply in whole mV, a text one word (`members::line_value`) |
| `struct Checked { findings, plan: Option<Plan>, weighed_mass_g: Option<f32> }` | the answer |
| `Checked::refusals`, `warnings`, `lines`, `reply_fields`, `start_refusal` | the counts, the `check` lines, the `ok experiment check` fields, and Start's refusal (`no_clock`, `no_card`, `card_full`, else `refused`) |
| `fn check(&Setup, &RunParameters, &Board) -> Checked` | the check |
| `struct Limits { supply_top_rpm: Option<f32>, strength_limit_rpm: Option<f32>, ceiling_rpm: f32, range_thrust_g: Option<f64>, force_thrust_g: Option<f64>, range_push_g: Option<f64>, force_push_g: Option<f64> }`, `Limits::reply_fields` | the setup page's limits, after the counts in `ok experiment check`: `supply_top_rpm=<n> strength_limit_rpm=<n> ceiling_rpm=<n> range_thrust_g=<x> force_thrust_g=<x> range_push_g=<x> force_push_g=<x>`, `-` for one not known |
| `fn limits(&Setup, &RunParameters, &Board) -> Limits` | the board's unloaded top speed, the propeller's strength limit, `speed_cap_rpm` (the top × 1.03) × `throttle_margin`, and the range rule's and the force stop's thrusts (`thrust_limits`) |
| `struct ThrustLimits { range_thrust_g, force_thrust_g, range_push_g, force_push_g: Option<f64> }` | the four thrusts the setup page's limits give, and the host analyzer's head |
| `fn thrust_limits(&RunParameters, weighed_mass_g: Option<f32>) -> ThrustLimits` | the range rule's and the force stop's thrusts from the firmware's `f32` parameters: `range_percent` and `force_limit_percent` of `cell_rating_g`, each plus `moving_mass_g` lifting, and below zero, less it and the weighed propeller (above 0 only), pushing; none without the moving mass |
| `fn thrust_limits_f64(range_percent, force_limit_percent, cell_rating_g, moving_mass_g, weighed_mass_g: Option<f64>) -> ThrustLimits` | the same rule from `f64` numbers, as config.json's text gives them and the host analyzer's head reads them, each rule without its percentage, the rating or the moving mass none; `thrust_limits` widens its `f32`s and calls it, one formula |
| `fn differing_conditions(&Conditions, &Conditions) -> Vec<&'static str>` | the codes of the conditions in which an experiment differs from its base, in `Conditions`' order, by the check's rules (over 30 days, over 5 °C, over 10 % of the base's voltage, a text or number not the same), a condition either side does not know never one: the setup's check words each with "today" |

Tests: each refusal and each warning from a minimal case, a field just outside its range
included; the counts in the reply; a dry run's three waived refusals (calibration, `pole_pairs`,
the lowest steady speed, `no_lowest_steady`) as notes, every other refusal standing; the example's
limits (26,059, 14,853 and 17,304 RPM, 135 and 155 g), each following the top and the parameters,
and `-` for one that cannot be known; a base's conditions from a full config.json, an older one
with `setting_v`, members missing or unreadable, texts no line could carry, a file that is not an
experiment's, dates with offsets east and west and across midnight, damaged dates; each base
warning at its edge from such a file; `base_reading` and `base_unread`; and the `item condition`
lines. The four thrusts on their own, a rule without its percentage, a propeller of half a gram
counted pushing, and their two forms agreeing within `f32` precision over a sweep of typed values;
the differing conditions' codes at each edge and in their order.

## B, the run's rules

### src/settle.rs (protocol.md, "Steps", step 3)

| Item | Meaning |
|---|---|
| `MEAN_US = 500_000`, `HOLD_US = 2_000_000`, `GIVE_UP_US = 15_000_000` (`i64`); `BAND_FRACTION: f32 = 0.005` | the test's numbers |
| `enum SettleVerdict { Waiting, Settled, Unsettled }` | the answer |
| `SettleTest::new(target_rpm: f32, ramp_end_us: i64)`, `add(&SpeedSample)`, `verdict(now_us) -> SettleVerdict`, `mean_rpm() -> Option<f32>` | one point's settle |

Tests: settled 2 s after the 0.5 s mean enters ±0.5 %; a wobble restarts the 2 s; 15 s gives
`Unsettled`; the mean weighted by good replies.

### src/turning.rs (protocol.md, "The range rule", "The supply")

| Item | Meaning |
|---|---|
| `RANGE_SAMPLES: u32 = 2`, `SOFT_CAP_SHARE: f64 = 0.9`, `UNSETTLED_IN_A_ROW: u32 = 2` | the rules' numbers |
| `enum TurnReason { Range, Power, Unsettled }`, `flag() -> Flag`, `event_kind() -> Option<EventKind>` | which rule turned the leg |
| `fn soft_limit_w(&RunParameters, voltage_v: f64) -> f64` | the soft limit at a mean voltage |
| `fn soft_limit_w_f64(charger_current_ma, power_soft_percent, power_hard_limit_w, voltage_v: f64) -> f64` | the same rule from `f64` numbers, as config.json's text gives them and the host analyzer's head reads them; `soft_limit_w` widens its `f32`s and calls it, one formula |
| `Turning::new(&RunParameters)`, `thrust(thrust_g: f64, propeller_g: f64) -> Option<TurnReason>`, `fn net_load_g(thrust_g: f64, moving_mass_g: f32, propeller_g: f64) -> f64` (the safe side both ways, shared with the firmware's force stop), `dwell_done(&Means, unsettled: bool) -> Option<TurnReason>`, `new_leg()` | the rules through an up leg |

Tests: the range rule on two samples running and not on one, with the moving mass; the soft limit
at each setting's voltage, 11.25, 20.25, 27, 33.75 and 36 W, and its two forms agreeing within
`f32` precision over a sweep of typed values; two unsettled points in a row.

### src/watch.rs (protocol.md, "The watch")

| Item | Meaning |
|---|---|
| `SEED_US: i64 = 2_000_000`, `ROBUST_FACTOR: f64 = 1.4826`, `BAND_DEVIATIONS: f64 = 6.0`, `SPEED_FLOOR_RPM: f32 = 150.0`, `THRUST_SAMPLES`, `POWER_RESULTS: u32 = 2`, `SOUND_MICROPHONES: usize = 2`, `SOUND_BLOCK_US: i64 = 50_000`, `VIBRATION_HOLD_US: i64 = 500_000` | the rules' numbers |
| `struct Nearest { rule: WatchRule, percent: f32 }` | the status line's `watch_rule`, `watch_percent` |
| `Watch::new(&RunParameters, Kind)` | thresholds and positions from the parameters; thrust off in a baseline |
| `leave_out(Position)` | a microphone that read only zeros through the silence out |
| `settling(now_us)` | a settle begins: samples now seed, the last 2 s kept |
| `arm(now_us, set_point_rpm: f32, settled: bool)` | the dwell begins; `settled` false: speed against the seed's median, as at the throttle ceiling it never reaches its set point (proposed) |
| `disarm() -> Excursions`, `armed() -> bool` | the dwell ends, the point's samples given back; `watch_armed` |
| `thrust(time_us, f64)`, `power(time_us, f64)`, `sound(&SoundBlock)`, `speed(&SpeedSample)`, `vibration(&VibrationBlock)`, each `-> Option<Fired>` | the samples, seeding or watched; the vibration rule's `Fired` names its axis |
| `excursions() -> Excursions`, `nearest() -> Option<Nearest>` | the shares so far |
| `fn stop_value(&Fired) -> String` | the stop line's value |
| `fn median(&[f64]) -> Option<f64>`, `fn median_absolute_deviation(&[f64]) -> Option<f64>` | the statistics |

Tests: the median and the median absolute deviation; the band never under six robust standard
deviations; a 48 % thrust drop over two samples fires with its signed excursion, one sample does
not; sound +10 dB for 200 ms at two of three microphones fires, at one of three does not, at the
only one kept does; speed ±5 % and at least 150 RPM for 50 ms; power ±12 % and at least
`watch_power_floor_w`, 1 W: +30 % at a baseline's 2 W passes, both the floor and the percentage
must be passed, the band the larger of the two either side of 8.3 W, and a floor of 0 leaves the
percentage alone; thrust ±15 % and at least `watch_thrust_floor_g`, 0.1 g: a dry run's noisiest
dwell, replayed, passes its band with no floor and stays under a tenth of it at 0.1 g; vibration
+100 % and at least 1 g held 0.5 s fires naming its axis -- the first, x before y, when two hold
together -- and 0.45 s, one wild block, two raised blocks across a gap, a block timed before the
arming, a rise under the floor or a fall does not, a fall never the nearest rule; seeding from the
settle's last 2 s;
thrust off in a baseline; the excursion as a share of the band, and the nearest rule.
tests/watch_memory.rs, with an allocator that counts: two points one after the other at the
board's rates, the vibration's blocks among them, a propeller's 10 s and 30 s dwells and a
baseline's 10 s one, held under 24 KB and 64 KB at most while they dwell, and nothing held once
each is disarmed.

### src/vibration.rs (protocol.md, "The watch", "Limits")

| Item | Meaning |
|---|---|
| `BLOCK_US: i64 = 50_000`, `WINDOW_BLOCKS: usize = 10`, `WINDOW_US: i64 = 500_000`, `MIN_BLOCK_SAMPLES: u32 = 2` | the blocks and the ceiling's window |
| `fn rms_less_mean(samples: u64, sum: i64, square_sum: i64) -> Option<f64>` | the RMS less the mean in counts, exact in integers |
| `struct WindowLevel { time_us, axis: Axis, level_mg: f32 }` | the ceiling's level at a block's end: the highest axis's over 0.5 s, its loudest block left out |
| `struct Closed { block: Option<VibrationBlock>, window: Option<WindowLevel> }` | what a closed block gave |
| `struct BlockSums { end_us, samples: u32, sum: [i64; 3], square_sum: [i64; 3], fresh: bool }` | a closed block's sums, integers in counts, as the tower's thread hands them over; `fresh`: the window begins again with it |
| `Accumulator::new()` (a `const fn`; `Default`), `add(stand: [i16; 3], sample_us) -> Option<BlockSums>`, `forget()`, `begin_window_again()` | the tower's thread's half: the block under way summed, closed every 50 ms of the samples' clock; integers only, no allocation, no lock |
| `HANDOVER_BLOCKS: usize = 128` (a power of two, checked when the crate compiles); `Handover::new()` (its slots allocated once; `Default`), `push(BlockSums) -> bool`, `take() -> Option<BlockSums>` | the closed blocks' sums from the tower's thread to the main loop: one thread pushes, takes come one at a time, no lock; 6.4 s of blocks, more than can close between two of the main loop's reads; a push into a full ring refused, `false`, never written over |
| `Levels::new(counts_per_g: f32)` (a `const fn`), `close(BlockSums) -> Closed` | the main loop's half: a closed block's levels, and the ceiling's level over the last ten, from its sums; 0.6.0's arithmetic, the same to the bit |
| `Blocks::new(counts_per_g: f32)`, `add(stand: [i16; 3], sample_us) -> Option<Closed>`, `forget()` | both halves on one thread, an `Accumulator`'s blocks straight into `Levels`: as the tests drive them |
| `BLOCKS_KEPT: usize = 16`; `Published::new()` (a `const fn`; `Default`), `publish(Closed)`, `take(&mut seen: u64) -> Vec<VibrationBlock>`, `count() -> u64`, `window() -> Option<(u32, WindowLevel)>` | the levelled blocks as the main loop's readers take them, beside the firmware's `Levels` behind a lock only the main loop takes: the newest blocks, each taken once, and the ceiling's level with its count |
| `Ceiling::new()` (a `const fn`; `Default`), `experiment_limit_g: Option<f32>`, `limit_g(kept_limit_g) -> f32`, `judge(newest: Option<(u32, WindowLevel)>, running: bool, kept_limit_g) -> Option<(WindowLevel, f32)>` | motor.rs's side of the ceiling: the experiment's own from its arming to its disarming, else the kept one; each window judged once, only while the throttle turns the motor |
| `fn above_ceiling(&WindowLevel, limit_g: f32) -> bool` | above the ceiling; 0 is off |
| `fn stop_value(&WindowLevel, limit_g: f32, rpm: Option<f32>) -> String`, `fn read_stop_value(&str) -> Option<(Axis, f32, f32, Option<f32>)>` | `vibration_high`'s value, `y:11.42:11:5950`, and read back |

Tests (tests/vibration.rs): the RMS less the mean exact; a steady sine gives its RMS in every block
and every window; 0.5 s above the ceiling stops, a 0.1 s burst does not, 0 is off; one wild sample
never raises the window's level, where all ten blocks would read 0.5 g; a gap of a block forgets the
window; a block of one sample has no level; the stop's value written and read back; the published blocks
taken once each, the newest sixteen after a long gap, the window counted; the motor's judgement,
each window once and only while it runs, the experiment's own ceiling before the kept one.
tests/vibration_handover.rs: streams of samples -- still and loud, wild samples, samples lost, gaps
of whole blocks, lone samples, the stream begun again, and steady ones without those -- replayed
through firmware 0.6.0's own blocks, kept there word for word, and through the two halves, the
main loop looking every pass or after up to 6 s away, over a hundred blocks waiting: every block's
levels, every window, the published copy, the watch's blocks and the ceiling's every judgement
the same, to the bit; a block's sums cross whole; a full hand-over refuses and keeps its blocks;
a refused block begins the window again; blocks cross two threads whole and in order.

### src/supply.rs (protocol.md, "The supply", "The screen", "After a stop or a reset")

The stand works from the voltage the INA226 measures, not from the PD trigger's five settings: a
charger need not offer every one. The settings remain the trigger's guide, which the switches'
map shows, and a voltage's label.

| Item | Meaning |
|---|---|
| `SETTINGS_V: [u32; 5] = [5, 9, 12, 15, 20]`, `fn matching_setting(supply_mv: f32) -> Option<u32>`, `fn setting_words(supply_mv: f32) -> String` | the settings, the one a voltage is within 10 % of -- the switches' map, and a voltage's label: config.json's `setting_v`, the status line's `supply_setting_v`, the screen's -- and the label in words, `the 9 V setting` or `near no setting` |
| `PRESENT_MV: f32 = 4_000.0`; `HOLD_US = 1_000_000`, `REST_US = 2_000_000`, `SHOWN_FOR_US = 30_000_000` (`i64`) | the numbers of the watch and the guard: under 4 V the supply gone at once; a level or a voltage at rest holds a second; nothing judged for 2 s after a load -- the ESC armed for the watch, the throttle above zero for the guard; the map up 30 s after the last change |
| `STAND_MAX_MV = 21_000.0`, `LEADS_OHM = 0.27`, `FLOOR_OHM = 2.0 * LEADS_OHM` (0.54), `HIGH_PERCENT = 5.0`, `HIGH_LEAST_MV = 500.0`, `FLOOR_MARGIN_MV = 500.0`, `LIMIT_STEP_MV = 100.0`, `MOVED_PERCENT = 10.0`, `STEADY_PERCENT = 2.0`, `ABOVE_9V_MV = 9_900.0` (`f32`) | the stand's range, an arming's limits, a move, steadiness and the alarm |
| `fn arming_refusal(supply_mv: f32) -> Option<String>` | motor.rs's arming refusal, `supply`: `<mv> mV: no supply` under 4 V, `<mv> mV is above the stand's 21000 mV` above 21 V; any voltage between arms, near a setting or not |
| `fn high_limit_mv(rest_mv: f32) -> u32` | `supply_max_mv`, from the voltage at rest at arming: 5 % above it, at least 500 mV, rounded up to 100 mV |
| `fn floor_mv(rest_mv: f32, current_ma: f32) -> f32`, `fn low_limit_mv(rest_mv: f32) -> u32` | the lower stop while driven, judged at each INA226 result's own current: the voltage at rest less 0.54 Ω × the current (a negative one as none) and 500 mV -- armed at 15.00 V, 14.50 V at no current, 13.96 V at 1 A, 12.88 V at 3 A, so 15 V turned to 12 V stops at once at any load; and `supply_min_mv`, that floor at no current rounded down to 100 mV, for `get` and the pages |
| `fn above_9v(rest_mv: Option<f32>) -> bool` | the `above_9v` alarm: the voltage held at rest above 9.9 V |
| `enum Level { Absent, Setting(u32), NearNone }`, `fn level(supply_mv: f32) -> Level` | what the supply is at a moment, for the switches' watch |
| `struct Second { mean_mv, lowest_mv: f32 }`, `Second::steady(millivolts)`, `is_steady(self) -> bool`, `fn level_of(Second) -> Level` | the supply's last second as readings.rs gives it; steady when its lowest reading is within 2 % of its mean, so that a step still in it is never a voltage; and its level: a reading under 4 V the supply gone, whatever the mean, so that no outage leaves its dip in the mean to be taken for a level |
| `fn within_steady(reference_mv: f32, millivolts: f32) -> bool`, `fn moved(kept_mv: f32, now_mv: f32) -> bool` | within 2 %, both edges in; more than 10 % from the kept voltage, either way -- every switch between adjacent settings, none of a charger's drift |
| `fn steady_voltage(held_mv: Option<f32>, second: Option<Second>, newest_mv: Option<f32>) -> Option<f32>` | the voltage the supply holds steadily, for Start and Retry by id: the second's mean when the second is there and steady and motor.rs's voltage held at rest and the newest reading are each within 2 % of it, else none |
| `fn kept_voltage_mv(voltage_mv: Option<u32>, setting_v: Option<u32>) -> Option<f32>` | the voltage an experiment's config.json keeps: `supply.voltage_mv`, or an older file's `setting_v` × 1000, whose 10 % is the setting's own band |
| `fn resume_refusal(kept_mv: Option<f32>, now_mv: Option<f32>) -> Option<String>` | Retry by id's refusal while the supply's steady voltage has moved from the one the run kept, or there is none: the words, or none within 10 % or with none kept |
| `fn rest_moved_words(from_mv: f32, to_mv: f32) -> String` | motor.rs's `supply` warning for a voltage held at rest that moved from the one before: `the supply at rest moved from 12030 mV to 9012 mV, the 9 V setting` |
| `SwitchWatch::new()`, `observe(now_us, supply: Option<Second>, armed: bool)`, `showing(now_us) -> bool`, `held() -> Option<Level>` | the watch on the PD trigger's switches: a change between two levels held at rest puts their map on the screen |
| `VoltageGuard::new(voltage_mv: Option<f32>)`, `observe(now_us, supply: Option<Second>, driven: bool) -> Option<Moved>`, `voltage_mv() -> Option<f32>` | an experiment's voltage and its guard: a voltage held at rest -- steady seconds within 2 % of the first for a second, the latest one's mean -- `Moved` in every pass it is more than 10 % from the experiment's; the absence answers nothing and starts the hold again, as the INA226's silence and an unsteady second do; with no voltage at Start, the first held at rest is the experiment's |
| `struct Moved { voltage_mv: f32, supply_mv: f32 }`, `words() -> String` | the supply moved from the experiment's voltage, and in words: `it moved from 12030 mV to 9012 mV at rest, the 9 V setting`, `it moved from 12030 mV to 10520 mV at rest, near no setting` |
| `fn rounded_speed_cap_rpm(speed_cap_rpm: f32) -> u32` | the speed cap an arming sets, motor.rs's: the ordered cap, the top × 1.03, rounded up to a whole RPM, never below 0 |
| `fn throttle_ceiling(speed_cap_rpm: f32, throttle_margin: f32, kv: f32, volts: f32) -> u32` | motor.rs's throttle ceiling, in `f32` operation for operation: 1999 × cap × margin ÷ (kv × V), rounded half away from zero, held within 1 and 1999; 1999 with no cap or at no voltage |
| `fn charger_current_ma(table: &[(String, Json)], setting_v: Option<u32>) -> Option<u32>` | the charger's current from config.json's `charger_current_ma` table: the setting's whole entry, else the table's smallest, else none -- config.rs's `charger_current_ma_at_rest` at the setting the voltage at rest is near, the host analyzer's head at `supply.setting_v`, 3,000 mA then |

Tests: the bands' edges, 4.5 to 5.5 V and so on, and nothing between; no map for the board
starting on a supply, the charger in, or the charger out and in again at any setting, an outage of
0.6 s included, and none for an outage of 0.15 to 0.4 s from 9 V or 0.21 to 0.28 s from 15 V,
whose dip in the mean the second's lowest reading takes for the supply's going; a change from
9 to 12 V shown from the second the new level has held, within 2 s of the switch, for exactly 30 s;
the 12 V band crossed on the way from 9 to 15 V not held; near no setting a level of its own; no map
for a sag while armed, and a change made while armed shown only REST_US and a held second after the
disarm; a gap in the readings restarting the hold; each change starting the 30 s again. The limits:
an arming at 3999, 4000, 21000 and 21001 mV and at 10.5 V, near no setting; the upper stop's 5 %
and 500 mV least and its rounding up; the floor's worked numbers, a negative current as none, and
15 V turned to 12 V under it at every current to 3 A; the floor at no current rounded down; the
alarm above 9.9 V; the label. `moved` at the band's edges, between every two adjacent settings both
ways, never for 1 %; steadiness at its edges. The guard: its own voltage ending nothing, at rest,
under load or 9 % off at rest; a switch turned down answered 1.95 s after it, up 2.01 s; within 10 %
nothing and beyond it an answer; an experiment at 10.5 V running and a move to 12 V answered;
nothing judged while driven nor for 2 s after; a switch turned while driven seen 3 s into the rest;
the supply gone, and back at its voltage, answering nothing, back at another answering; the supply
gone, an unsteady second, a steady one outside the band and a gap in the readings each starting the
hold again; the voltage held following the latest steady second; with no voltage at Start, the
supply gone and a load giving none and the first voltage held at rest taken, near no setting too;
short outages answering nothing; the words. A second's level, a reading under 4 V the supply gone;
the steady voltage only when all three agree, at its edges; the kept voltage's fallback; Retry by
id's refusal and its words, and an older experiment resuming exactly where its setting matched.
The speed cap rounded up; the throttle ceiling's worked example, its edges and its rounding, and
motor.rs's own expression to the step over a sweep of caps, margins, kv and voltages; the charger's
current by setting, else the smallest, numbers that are not whole passed over.

### src/speed_loop.rs (protocol.md, "States", the spin-up; "Limits", `no_rotation`; "Parameters")

The speed loop that the firmware's motor.rs keeps and runs once a pass with the speed of the ESC's
latest reply: `from_open_loop` when `speed` leaves the open loop, `pass` after, which answers a
`Step`, an `AttemptFailed` being zero throttle and motor.rs's `no_rotation` warning, a `GiveUp`
its `no_rotation` stop and the warning that names the attempts. motor.rs keeps the target, maps the
firmware's parameters into `LoopParameters`, sets the loop `off` at every arming, stop, `throttle`
and `speed rpm=0`, and hands its zero-reply rule's ms still to `still_too_long`, stopping the motor
when it answers true: that glue has no host test, only the firmware's build. The rule's decision is
the loop's, tested here, and the rule's place in motor.rs's order of a pass is modelled in the
tests.

| Item | Meaning |
|---|---|
| `FLOOR_SHARE = 0.5`, `FLOOR_ELECTRICAL_RPM = 3_000.0`, `CEILING_SHARE = 2.0` (`f32`); `HOLD_US = 100_000` (`i64`); `MEDIAN_OF: usize = 5` | the band, from half the speed aimed at, never below 3,000 electrical RPM ÷ `pole_pairs`, to twice it; the latest reply in it at every pass for 0.1 s; the hand-over's set point the median of the hold's last five replies |
| `STILL_LIMIT_MS: u32 = 500`; `STEP_SHARE: f32 = 0.5`, `MAX_STEPS: u32 = 2`, `ATTEMPTS: usize = 3`; `STEP_CEILING_THROTTLE: u16 = 252` | motor.rs's zero-reply rule outside a spin-up; half the start throttle a step, one step an attempt after the first, three attempts; no attempt above 252, whose DShot value stays under the 300 from which AM32 allows a start 10 blind steps rather than 100, nor the loop's throttle after a spin-up until its zero crosses are counted |
| `ATTEMPT_GRACE_US = 250_000`, `GIVEN_UP_US = 250_000`, `TURNING_RUN_US = 5_000`, `ATTEMPT_US = 2_000_000`, `PAUSE_US = 300_000`, `LADDER_US = 6_600_000` (`i64`) | an attempt's zeros in its first 0.25 s count nothing; every reply zero, or none, for 0.25 s after them and since its last sign of turning, and AM32 has given it up; a sign of turning, replies above zero this long running; an attempt that holds no speed this long, and none then, has failed, a hold under way getting its 0.1 s; zero throttle this long between two attempts, and before the first after `throttle`; three attempts' time limits and the two pauses between, the zero-reply rule's wait during a spin-up |
| `CLEARING_CROSSES: f32 = 1_000.0`; `CROSSES_PER_ELECTRICAL_TURN: f32 = 6.0` | the zero crosses after which AM32 forgets its blind steps, counted from a spin-up's hand-over before the loop may pass 252; six an electrical turn |
| `fn spin_up_throttle(start: u16, steps: u32, throttle_max: u32) -> u16` | attempt `steps + 1`'s throttle: the start throttle raised by half itself a step, two at most, never above 252 unless the start throttle is, never below the start throttle, never above the ceiling |
| `struct LoopParameters { feed_forward, kp, ki, ramp_up_rpm_per_s, ramp_down_rpm_per_s: f32, throttle_max: u32 }` | the firmware's parameters of those names, read each pass |
| `enum Step { Throttle { throttle: u16, limited: bool }, Keep, AttemptFailed { failed: FailedAttempt, next_throttle: u16 }, GiveUp { waited_ms: i64, failed: FailedAttempt, throttles: [u16; ATTEMPTS] } }` | a pass's answer: a throttle and its `throttle_limited`, 0 through a pause; no fresh reply, the throttle kept; a start attempt failed, zero throttle from this pass for the pause, then the next at `next_throttle`; the last attempt failed, ms since the first attempt's first pass, and every attempt's throttle |
| `struct FailedAttempt { attempt: usize, throttle: u16, ran_us: i64, turned_us: Option<i64>, why: Failure }`; `enum Failure { GivenUp, NotHeld }` | a failed attempt: which, from 1; its throttle; how long it ran; its last sign of turning from its first pass, `None` for none; given up by AM32, or no speed held in 2 s and none then |
| `fn attempt_failed_words(failed: FailedAttempt, next_throttle: u16) -> String`; `fn gave_up_words(failed: FailedAttempt, throttles: [u16; ATTEMPTS]) -> String` | the `no_rotation` warnings' words: `start attempt 1 of 3 at throttle 136 failed after 0.55 s, its replies zero from 0.30 s on: zero throttle for 0.3 s, then attempt 2 at 204`; the last attempt's, ending `the motor did not start in 3 attempts, at throttle 136, 204 and 252` |
| `fn needs_spin_up(rpm: Option<f32>, lowest_steady_rpm: f32, speed_cap_rpm: u32) -> bool` | from the open loop, a spin-up with no speed known, one below the lowest steady speed, or one above the speed cap |
| `fn start_throttle(feed_forward: f32, aim_rpm: f32, throttle_max: u32) -> u16` | `feed_forward` × the speed aimed at, rounded, at least 1, at most the ceiling |
| `fn band(aim_rpm: f32, pole_pairs: u32) -> (f32, f32)` | the band's floor and ceiling, in RPM |
| `fn integrates(wanted: f32, ceiling: f32, rpm: f32) -> bool` | the loop's integral grows only with its throttle above 1 and below the ceiling and the motor reporting a speed |
| `SpeedLoop::off()`, `from_open_loop(rpm: Option<f32>, throttle: u16, target_rpm: f32, lowest_steady_rpm: f32, pole_pairs: u32, speed_cap_rpm: u32)`, `set_point_rpm() -> f32`, `spinning_up() -> bool`, `still_too_long(&self, still_ms: u32) -> bool`, `pass(now_us: i64, rpm: Option<f32>, elapsed_s: f32, target_rpm: f32, &LoopParameters) -> Step` | the loop: off; entered at the motor's speed, or with a spin-up toward the lower of the lowest steady speed and the target, its aim and band fixed then, three attempts each under each pass's ceiling, from its first pass, with 0.3 s at zero throttle between, and before the first when the open loop left `throttle` above zero, its give-up counted from the first attempt; the set point, 0 while spinning up; whether a spin-up is under way, in an attempt or a pause; motor.rs's zero-reply rule decided, more than 500 ms, during a spin-up more than 6,600; a pass, the spin-up's while there is one, at its hand-over the set point the median and the integral the throttle held less `feed_forward` × it, then the ramps and the PI, after a spin-up handed over at 252 or below no higher than 252 until 1,000 zero crosses since the hand-over |

Tests, through `SpeedLoop` as motor.rs drives it, on the bench's own starts, 2,900 kv at 9.132 V, 6
pole pairs, 1,800 RPM the lowest steady speed, `kp` 0.07 and `ki` 0.5: the start throttle 136, 83 at
15 V, held between 1 and the ceiling, 226 at a target of 3,000 when the lowest steady speed is
mistyped 18,000, 113 toward a target of 1,500; a ceiling lowered mid-spin-up holding it, and the
hand-over taking the throttle held; a spin-up needed at rest, with no reply, at 1,703 RPM and above
the speed cap, not from 1,800 to the cap; through the loop's failed start the set point 0 in every
pass, 136 until 0.25 s after its last reply above zero, judged at 649 ms, then 0.3 s at zero, 204
and 252 judged after 0.5 s each, and the give-up at 2,249 ms; manual throttle 140's speeds handed
over at 200 ms, the loop's throttle at the set point the start throttle; a garbled reply read twice
at the hand-over leaving the set point at the true speed; manual throttle 100's at 850 ms, its
garbled line no hand-over; manual throttle 60's, AM32's open loop, an attempt failed at 2 s, no
speed held, 136 throughout as its replies read a speed, and replayed at every start the ladder at
its longest, 6.6 s, also with the lowest steady speed at 300 or 400 RPM; the ladder counted from its
first pass; zeros never a start, 136, 204 and 252 for 0.5 s each with 0.3 s at zero between and the
give-up at 2.1 s, its words naming the three; a pass with no reply and a garbled reply each starting
the hold again, the median the new run's alone, an old run of four or five replies; the band's
edges; the integral held at no speed, at the ceiling and at 1, and a stalled motor's throttle not
climbing; the loop's ramps, PI, kept throttle, ceiling and floor of 1 as before; and a whole start
on a model of the bench's motor, with no bump at the hand-over and 3,000 RPM within 0.5 % by 3 s. A
heavy propeller, a printed toroid of 6 g, replayed through a model of AM32 that plays a start at
each rise from zero throttle, with motor.rs's zero-reply rule and a limit modelled in its order of a
pass: the rule's decision, stopping at 6,601 ms and not 6,600 in a spin-up, its pause too, at 501
and not 500 with the loop off, entered at a turning motor, or after a hand-over, and the rule as it
was, on a clock a millisecond ahead, stopping a jammed rotor at 500 ms where the ladder gives up at
2.1 s; the toroid's failed starts at 136 judged at 549 and 599 ms, with their words, a line in the
band among them no hand-over; its start at 200 handed over at 1.45 s, a single zero every 20 ms
changing nothing; a garbled reply among the zeros, one pass or four running, keeping nothing alive,
five running a sign of turning; the failed start at 136 then the start at 200 after a zero, handed
over at 204 on the second attempt with no bump; the motor alone's start at 136, handed over at
200 ms; three failures, at 549 ms into each, the give-up at 2,247 ms and its words; an attempt that
held no speed in words; a limit acting in a pause, the throttle 0, and in an attempt; the heavy
propeller's two failed starts judged at 533 and 577 ms under both rules, the ladder giving up at
2,199 and 2,331 ms; its good start, on a model, handed over at 1,036 ms at 136 under both rules, and
0.2 s later its first attempt judged at 500 ms with no sign, handed over at 1,236 ms at 204; one
caught by its second attempt handed over at 1,567 ms at 204 with no bump; the second attempt's
hand-over taking its throttle; no reply and a reply not a number still, a single reply above zero no
sign, 5 ms running one, a sign inside the first 0.25 s putting nothing off; each attempt starting
its hold and its signs afresh, a single reply in the band as the first is given up handing nothing
to the second; a hold under way at 2 s handed over at 2.05 s, or failed at 2.03 s by a reply out of
the band; after `throttle` at 136, 0.3 s at zero before the first attempt, the give-up counted from
it, and on the model of AM32 the first attempt heard, the start handed over at 2.65 s at 204 where
taken as from zero it needs 252, at 3.15 s; an attempt given up at its last moment named given up;
the attempts' throttles 136, 204, 252 at 9.132 V, 83, 125, 166 at 15 V, 248 and 252 at 5 V, 276
three times at 4.5 V, under the ceiling; and the ceiling holding every attempt, `throttle_limited`.
After the hand-over: one at the second attempt at a steady 2,000 RPM held at 252,
`throttle_limited`, from the loop's 135th pass to its 834th, where its crosses, 1.2 a pass, pass
1,000, then 456, its integral held meanwhile; a garbled reply counted at the set point, the hold
still ending in the 834th pass, 100 passes with no reply putting it off to the 934th, and passes
2 ms apart ending it in the 417th; a lower `throttle_max`, 230, holding through and after it; no
hold for a motor taken turning, nor after a spin-up handed over at 276, at 4.5 V; the motor alone's
model toward 5,950 never held, past 252 only after the 1,000 crosses; and a model of the toroid
caught by a second attempt, handed over at 204, held at 252 until its 28 revolutions, about 8 % past
2,200, and within 0.5 % from 5 s.

### src/window.rs (protocol.md, "Analysis", "Steps")

| Item | Meaning |
|---|---|
| `CELL_COVERS_US = 100_000`, `INA226_COVERS_US = 68_000` (`i64`); `ZERO_DRIFT_G = 0.1`, `ROOM_CHANGE_DB = 3.0`, `BUS_VOLTS_PER_STEP = 0.00125`, `SHUNT_VOLTS_PER_STEP = 0.0000025` (`f64`); `SIGNIFICANT_DIGITS: usize = 6` | the rules' numbers |
| `fn cell_counts(&Window, ready_us) -> bool`, `ina226_counts(&Window, ready_us)`, `line_counts(&Window, line_time_us, telemetry_period_us)`, `inside(&Window, time_us)` | the window rules |
| `fn volts(u16) -> f64`, `amperes(i16, shunt_milliohm: f32) -> f64` | the INA226's registers |
| `fn thrust_g(zero_cell_mean: f64, raw: f64, counts_per_gram: f32) -> f64` | the zero line |
| `fn weighed_mass_g(cell_mean: f64, &RunParameters) -> Option<f64>` | the propeller's weighed mass |
| `fn zero_drift(cell_means: &[f64], counts_per_gram: f32) -> bool` | a sweep's zeros over 0.1 g apart |
| `fn energy_mean_db(levels_db: &[f64]) -> Option<f64>` | 10·lg of the mean of 10^(L/10): the level over equally long windows together; `None` for none |
| `fn sound_levels(&Means) -> [Option<f64>; 3]` | a window's three levels, less their offsets, in `Position::ALL`'s order |
| `fn room_noise(before: &[Option<f64>; 3], after: &[Option<f64>; 3], positions: &[Position]) -> Vec<RoomNoise>` | the room over a run: one `RoomNoise` for each of `positions` recorded in both silences, in `Position::ALL`'s order, changed when more than `ROOM_CHANGE_DB` apart |
| `fn six_significant_digits(f64) -> String` | how a mean is printed, plain decimal notation |
| `WindowSums::new(Window, &RunParameters)`, `add_record(&Telemetry)`, `add_speed(&SpeedSample)`, `add_room(&RoomRead)`, `add_aht20(&Aht20Read)`, `add_recordings(&RecordingsBack)`, `complete() -> bool`, `flags() -> Flags`, `means(Option<&ZeroReading>) -> Means` | a window's sums; speed only through `add_speed`, so a dry run's is the plant's; a room read and an AHT20 measurement count when taken inside the window, each part's own and each made the room's summed alone |

Tests: each window rule at its edge (100 ms, 68 ms, one period); the means against values worked by
hand; six significant digits; thrust from the last zero; `zero_drift` at 0.1 g; the energy mean,
40 and 43 dB giving 41.754 dB; the room of two silences, 65 to 69 dB a floor of 67.445 dB and a
change, exactly 3 dB none and 3.001 dB one either way, a position not recorded left out; the
silence after's wake as read; each room sensor's own reading and each made the room's summed alone,
a silent SHT45's or BMP280's columns empty and the other's filled, the room's temperature the
BMP280's made the room's while the SHT45 is silent; a window across the SHT45's loss mixing that
window's room alone, its own columns holding the SHT45's reads.

## C, the run

### src/sequence.rs (protocol.md, "An experiment", "Steps", "A stop", "After a stop or a reset", "The supply")

| Item | Meaning |
|---|---|
| `STILL_US = 3_000_000`, `ZERO_US = 5_000_000`, `AFTER_COAST_US = 3_000_000`, `AFTER_DISARM_US = 3_000_000`, `WINDOW_DELAY_US = 50_000`, `SCREEN_WAIT_US = 500_000`, `PASS_SLACK_US = 20_000` (`i64`); `SPEED_CAP_SHARE: f32 = 1.03` | the steps' numbers, `AFTER_DISARM_US` the ESC idle before the silence after's page is asked for; a recording starts `SCREEN_WAIT_US` + `PASS_SLACK_US` + `WINDOW_DELAY_US` after its page is asked for, so that the first pass after a wait for a page never drawn still orders it on time |
| `struct Begin { id, setup, parameters: RunParameters, vibration: bool, now_us, resume: Option<Progress>, stops: Vec<StopRecord>, weighed_mass_g: Option<f64>, room_noise: RoomNoiseRecord, supply_voltage_mv: Option<f32> }` | what Start hands the machine; `resume` for Retry by id: Arming, the interrupted sweep as its next attempt, no second silence -- or the silence first when none was kept, or the silence after when the last sweep was done, or done at once when that was kept too; `stops`, `weighed_mass_g` and `room_noise` what config.json holds already (none at Start, the setup's weighing, only the listen), so that the readers answer for the whole experiment: the silence after is compared with the silence read back, and a run found done but for its last writes keeps both silences, its floor worked again from them (to the last digit of levels kept to 0.001 dB); the listen is the last `listen` answered within 15 minutes of Start, and for Retry by id the one config.json held; `supply_voltage_mv` the voltage the supply held steadily at Start (`supply::steady_voltage`), or the one config.json held (`supply::kept_voltage_mv`), which the run keeps |
| `fn inspection_needed(&[StopRecord]) -> bool` | a stop that needs an inspection not yet confirmed: Retry's and Retry by id's `inspection_needed` |
| `fn may_have_turned(&Setup, &Progress) -> bool` | not a dry run, in a sweep, and not past the last: the motor may have been turning when the board reset, so Retry by id asks for the inspection whatever the stops say |
| `Sequence::new(Begin)` | the experiment begins: the silence, or Arming when resumed with a silence kept, or the silence after when every sweep was done, or done at once when that was kept too |
| `pass(&Observed) -> Vec<Order>` | one step forward; **a voltage held a second at rest more than 10 % from the experiment's ends the run** in any step, waiting and the silence after included, as End does but with no stop of its own: the window in progress kept to its end and `aborted`, speed 0 when the motor may turn, `ended by the supply: <Moved::words>` (`ended by the supply in the silence after, every sweep run: ...` there) |
| `retry(inspected: bool, now_us) -> Result<Vec<Order>, Refusal>` | `inspection_needed`, `busy` while the stopped recording is saved; `experiment_running` while running, `refused` once over; the silence first when none was kept |
| `end(client: &str, now_us) -> Vec<Order>` | a client's stop first while running, then ended at once; the card held again before the writes; a turning motor disarmed once it has coasted to 0; in the silence after, `ended by <client> in the silence after, every sweep run`; ended by a card with the motor still coming down to the start, the client's stop alone, the coast counted from it; otherwise over, no orders |
| `trip(WatchRule, now_us) -> Result<Vec<Order>, Refusal>` | in a dwell, every consequence; `not_armed` otherwise |
| `state()`, `config_state()`, `phase()`, `status(now_us) -> RunStatus`, `recording()`, `quiet()`, `progress()`, `stops() -> &[StopRecord]`, `microphones() -> &[Position]`, `banner()`, `weighed_mass_g() -> Option<f64>`, `setup() -> &Setup`, `id() -> &str`, `resumes_at() -> (u32, u32)`, `heartbeat_judged() -> bool`, `silence_dba() -> [Option<f64>; 3]`, `room() -> &[RoomNoise]`, `room_noise() -> RoomNoiseRecord`, `supply_voltage_mv() -> Option<f32>` | what the firmware reads back: config.json's `stops` (those `Begin` brought first), `microphones` (the positions still recorded), `weighed_mass_g`, `room_noise` and the experiment's voltage, `supply.voltage_mv`, among them; where a resumed run begins, for its `Resumption`: (0, 0) for the silence, (sweeps + 1, 0) for the silence after, (sweeps + 1, 1) when nothing was left to run, else its sweep and attempt; whether the heartbeat is judged, not in the silence after, but in a card's end while the motor comes down; the phase `turn` there too; the silence's levels and the room's comparison, once the silence after is kept |

### src/plant.rs (for the tests and the dry run)

| Item | Meaning |
|---|---|
| `LAG_US = 150_000`, `COAST_HALF_LIFE_US = 330_000` (`i64`); `STILL_BELOW_RPM = 100.0`, `NOISE_SHARE = 0.001` (`f32`); `REPLIES_PER_SAMPLE: u32 = 50` | the model's numbers, tunable |
| `Plant::new(&RunParameters, seed: u64, now_us)` | at rest, the ramps from the parameters |
| `speed(target_rpm)`, `stop()` | `Motor::speed`; zero throttle and a coast |
| `advance(now_us) -> SpeedSample` | moved on to `now_us`; exactly 0 when still |
| `target_rpm()`, `set_point_rpm()`, `speed_rpm()` | its state |

Tests (tests/sequence.rs, tests/whole_run.rs and tests/dry_run.rs): a whole experiment against the
plant, the steps in order for the example, the silence after last, two sweeps, a range turn
mid-leg (the top becomes the last dwelled point, the down leg from it) and before the first dwell
(no down leg, the zero after flagged `in_range`), a stop in a dwell (the recording kept,
`aborted`), Retry (arm, zero, the same sweep, the next attempt; the silence first when none was
kept), Retry by id (the earlier stops kept and their inspection confirmed, the weighed mass kept;
after the last sweep, the silence after alone, or done at once), a reset at ten moments, three of
them after the last sweep's zero after, resumed from what the card held with no file name written
and no recording numbered twice, End (the motor disarmed once still, the card held again; in the
silence after, every sweep run), `trip` (only in a dwell whose watch is armed: `not_armed` in the
silence, a settle, a dwell before its window starts or after it ends, while waiting and once over;
in a dwell the stop naming the rule, recorded once, the dwell kept `aborted` and the inspection
asked; in a dry run's dwell carried out a pass later, as the firmware defers it), the heartbeat
(not judged in the silence after), a refused speed, a coast whose replies stop, every leg's end
coming down to the run's start under the loop before its zero throttle -- the turn held while the
set point is above the start, the zero after from the down leg's last point, a leg ending at the
start cut at once, a card that fails at speed coming down too, in a dwell and in a leg's
slow-down, its heartbeat judged, its phase `turn`, End there a client's stop and a limit there
kept in the stops; a speed refused in a leg's slow-down making the run wait -- with no zero at
the turn the top ramped straight into the down leg in the pass its dwell is analysed, nothing cut
and nothing zeroed, each rule's turn the same, a turn before the first dwell still down to the zero
after, the down leg held against the zero before, a stop in the down leg retried from the zero
before, in a dry run too -- and no stop that is not planned coming down first (a limit, the
heartbeat, the watch's power rule, a client's End, in
a dwell and in a slow-down; the supply moved in a dry run's slow-down, speed 0 at once), with the
whole runs' invariant that zero throttle is ordered only from a set point at the start or below,
the watch's
samples at a dwell's two edges, a dwell's microphone of
zeros, a page never drawn with passes off the half second's grid; the supply moved from the
experiment's voltage: ending the run in the silence (its recording kept, `aborted`; no arming;
Retry refused), turned down at the arming before any speed or zero, while it waits (3 s after the
last driven pass, the card held again), turned down in a dry run's dwell (speed 0, the dwell kept,
disarmed once still), turned up there a `supply_high` stop of the bench's ESC first -- 9,500 mV
armed at 9 V -- and the end from waiting (disarmed at once, the stop kept asking for its
inspection), in the silence after (every sweep run), to a voltage near no setting too; 15 V turned
to 12 V while driven a `supply_low` stop at once, the driver judging motor.rs's limits, then the
end 3 s after the last driven pass; an experiment at 10.5 V, near no setting, running every sweep
and ended by a move to 12 V in its silence after; a dry run at 10.5 V armed and run to its end; a
whole run whose every driven pass sags 16 % done; a short outage's dip ending nothing; the first
voltage held at rest taken when Start had none, near no setting too; the supply gone and back
ending nothing; every other run here at its own 9 V, the guard quiet; the silence
after: its page 3 s
after the motor reads idle, a steady room's floor and no flag, a louder room flagged and warned,
exactly 3 dB not flagged, a stop in it that makes no wait, a resumed run compared with the silence
read back; **at every step: no window opens unless the card is idle, no
card order while a window is open, no dwell before the last save is home, config.json before
every save**; a slow card stretches the settle, never a window. The plant's own tests in
tests/plant.rs.

## D, the files

### src/record.rs (protocol.md, "Telemetry and status lines", "The CSV files", "The board's health", "Other lines")

The column orders are part of the interface.

| Item | Meaning |
|---|---|
| `Telemetry::KEYS: [&str; 22]`, `line()`, `csv_header()`, `csv_row()` | the line, the header (the keys), the row (`-` empty) |
| `PointsRow::COLUMNS: [&str; 47]`, `csv_header()`, `csv_row()` | points.csv; `attempt` after `sweep`; flags `;`; the means to six significant digits, the cell's mean count to 0.1 count; each room sensor's own reading after the watch's, then each made the room's, to 0.01; the vibration rule's, `watch_vibration`, last |
| `IndexRow::COLUMNS: [&str; 10]` (`file`, `sweep`, `attempt`, `leg`, `point`, `microphone`, `target_rpm`, `rpm`, `start_us`, `end_us`), `csv_header()`, `csv_row()` | index.csv |
| `DwellLine::from_row(&PointsRow) -> Option<DwellLine>`, `line()` | the `dwell` line |
| `EventsRow::COLUMNS: [&str; 4]`, `csv_header()`, `csv_row()`, `from_command(time_us, client, line)`, `from_board_line(emitted_us, client: Option<&str>, line)`, `boot(time_us, line)` | events.csv, which line becomes which row |
| `fn header_line(header: &str) -> String` | a CSV file's header and its line end in one block of exactly their length, as the board writes it at Start and where a folder has none, never the double a growing `format!` holds |
| `fn field<'a>(line: &'a str, key: &str) -> Option<&'a str>` | a field's value in a line, looked for only before its `text=` or `description=`: an events.csv row's time, and the report's stop reasons and warning codes (results.rs) |
| `RunStatus::experiment_fields() -> String` | `experiment= ... remaining_s=`, the status line's run of them |
| `HealthRow::COLUMNS: [&str; 8]` (`time_us`, `cpu_percent`, `internal_free_kb`, `internal_min_kb`, `psram_free_kb`, `chip_c`, `cpu0_percent`, `cpu1_percent`), `csv_header()`, `csv_row()`, `status_fields() -> String` | health.csv, and the status line's last seven fields, the same values under the same names, the line's own `time_us` in place of the record's |

Tests: the telemetry line and its CSV row carry the same values; the header is the keys; `-`
becomes empty; the points.csv header in protocol.md's column order; a dwell's row, its cell mean of
1,234,567.8 counts printed whole to 0.1; the `dwell` line; the silence after's points.csv and
index.csv rows, their place cells empty and `room_changed` printed; the health record's
status fields and health.csv row carry the same values, `-` and empty for none, a value that is
not finite as none; a header's line its header and line end, in one block of exactly that length.

### src/files.rs (protocol.md, "Data files", "Audio", "Vibration")

| Item | Meaning |
|---|---|
| `FOLDER`, `RUNNING_MARKER` (`experiments/running.txt`), `README_TXT`, `INDEX_CSV`, `CONFIG_JSON`, `TELEMETRY_CSV`, `POINTS_CSV`, `EVENTS_CSV`, `HEALTH_CSV`, `RESULTS_JSON`, `AUDIO_FOLDER`, `VIBRATION_FOLDER`, `NEW_SUFFIX`, `DRY_RUN_FIRST_LINE`, `HIDDEN` (`&str`); `FORMAT_VERSION: u32 = 1` | names; `results.json` the board's report |
| `struct LocalTime { year: i32, month, day, hour, minute, second: u32 }` | a local wall-clock moment |
| `fn local_time(&Clock, now_us) -> LocalTime`, `iso_8601(&Clock, now_us) -> String` | dating a moment |
| `fn unix_ms_from_iso_8601(&str) -> Option<i64>` | a moment as `iso_8601` writes it, or with `Z`, back to Unix milliseconds, the offset taken off; `None` for any other text or a date not in the calendar, which `days_from_civil` dated back by `civil_from_days` tells |
| `fn experiment_id(&LocalTime, name, dry_run) -> String`, `folder(id) -> String` | `2026-12-06_1510_p08a`, `..._dry_p08a` |
| `fn is_experiment_id(&str) -> bool` | whether a text has an id's shape: its date and time, then a name by draft.rs's rule (`is_name`), or a dry run's `dry_` and name; the one test of a base `set` names and of the id `report id=` names, so that a folder named by it is always one of `experiments/`'s own |
| `fn audio_path(&WindowKind, Position) -> Option<String>`, `vibration_path(&WindowKind) -> Option<String>` | the files' paths in the folder; `_retry<k>` from the first retry; the silence after's `audio/silence_after_<position>.wav` and `vibration/silence_after.wav`, never the silence's names, as the journal removes a file of the name it writes before the rename; `None` for a zero |
| `fn readme(id, dry_run) -> String` | README.txt from record.rs's tables |
| `fn csv_field(&str) -> String`, `redact(&str) -> String`, `whole_lines(&[u8]) -> usize` | quoting, the passphrase hidden, the length to cut back to |

Tests: `sweep2_down_07_plane.wav`, `silence_bottom.wav`, `silence_after_bottom.wav`, the id from a
local time and a name, and an id's shape, a path or a name too long refused; a retry's names with
`_retry<k>`; README.txt, with the silence after's names
and its place in the dating rule, and each room sensor's own columns and each made the room's, the
room's temperature the BMP280's while the SHT45 gave nothing; CSV quoting; `redact`; cutting back to the last LF; every moment
`iso_8601` writes read back, at eight offsets from 1999 to 2103, and the texts it could not have
written refused.

### src/json.rs (protocol.md, "config.json")

The reader and the writer are firmware/src/config.rs's, moved: `Json`, `parse` and its `Reader`,
`is_number`, `member`, `position`, `upsert`, `object_member` and `Place`, the writer's
`write_value` ... `indent` behind `render`, `compact` and `quoted`. config.rs keeps `load`, `save`,
`write_atomically`, `finish_interrupted_write`, `LARGEST_FILE`, the device's members, `printable`
and `is_word`.

| Item | Meaning |
|---|---|
| `MOST_VALUES = 4096`, `DEEPEST = 16`, `LINE_WIDTH = 100` (`usize`) | the bounds and the line |
| `enum Json { Null, Bool, Number(String), Text(String), Array(Vec<Json>), Object(Vec<(String, Json)>) }` | a value kept exactly |
| `enum Place { First, Last }` | where a missing object member goes |
| `fn parse(&str) -> Result<Json, String>`, `is_number(&str) -> bool`, `number(&str) -> Json` | reading |
| `fn parse_members(&str, &[&str], usize) -> Result<Option<Vec<(String, Json)>>, String>` | a text's top-level object, its members of the names given alone, by `parse`'s grammar and bounds and with its mistakes, every other member read through and none of it kept; at most so many values kept, each kept member read through first and refused at its start, `kept members hold more than <n> values`, before any of it is copied; `None` for a value that is not an object: the board's report reads config.json so, a large file's tree being more than it may hold |
| `fn member`, `position`, `upsert`, `object_member` | members by name |
| `fn render(&[(String, Json)]) -> String`, `compact(&Json) -> String`, `quoted(&str) -> String` | writing |
| `struct Supply { voltage_mv, setting_v, start_mv, end_mv: Option<u32> }` | the experiment's voltage in whole mV (an older file without it reads as none), its label, and the supply at the start and the end |
| `struct Sensors { wake_sensor, wake_scale, vibration_sensor, vibration_scale, room_sensors: Vec<String>, room_temperature_from: Option<String> }` | the sensors found at Start, and the part the room's temperature at Start came from, `SHT45` or `BMP280` |
| `TYPED: &str = "typed"` | `room_temperature_from` for a temperature typed at setup, which stands in only without either part |
| `struct Resumption { time_us: i64, sweep: u32, attempt: u32, stops: u32, clock: Option<Clock> }` | one Retry by id: the new boot's moment, where the resumed run began as `Sequence::resumes_at` answers it -- (0, 0) for the silence, (sweeps + 1, 0) for the silence after, (sweeps + 1, 1) when nothing was left to run -- the stops recorded before it, the new boot's clock; a row belongs to the last resumption at or before its sweep and attempt, the silence counting as sweep 0, attempt 0, and the silence after as the sweep after the last, attempt 0; a stop to the boot its place in `stops` says |
| `struct ExperimentMembers { id, setup, state: ConfigState, firmware, room_temperature_c, started, finished, clock: Option<Clock>, resumptions: Vec<Resumption>, supply, weighed_mass_g: Option<f64>, strength_limit_rpm, speed_cap_rpm, stops: Vec<StopRecord>, progress, sensors, microphones: Vec<Position>, room_noise: RoomNoiseRecord }` | an experiment's own members |
| `fn experiment_members(&ExperimentMembers) -> Vec<(String, Json)>`, `read_experiment(&[(String, Json)]) -> Result<ExperimentMembers, String>` | written, and read back for Retry by id, `copy_points` and `experiment list`; `room_temperature_from` right after `room_temperature_c`, the sensor's name for a measured one, `TYPED` for a typed one, null with neither; `vibration`, the setup's `VibrationLimits` under the draft's names, right after `sweep`, each held to the draft's range; `room_noise` written last, the silences' levels to 0.001 dB and the listen's to 0.1 dB; seven members a file written before them lacks read as it was: `direction` as `normal`, `room_temperature_from` as none, `supply.voltage_mv` as none, `sweep.top_turn_zero` as yes, `vibration` as the watch's rule and the ceiling both off, its floor the default, `progress.silence_after_kept` as not kept, `room_noise` (or any of its five) as nothing known |

Tests: order kept, numbers kept as written, unknown members kept; the experiment's members written
and read back, `resumptions`, `progress` and `room_noise` among them, a refused speed's stop as
`speed_refused`; the supply's member, `voltage_mv` first, near no setting with a `null` label, an
older file without it read as none and its setting standing in, one not a whole number named; an
older file without `silence_after_kept` or `room_noise`; the levels kept to a thousandth; a wrong
`silence_after_kept` or `room_noise` named; the room's temperature's part written beside it, the
SHT45, the BMP280, `typed` and null, read back and written again as it was, a file without it none;
the vibration's three written and read back, a file without them both off, a value out of range or
not a number named.

### src/members.rs (protocol.md, "config.json"; "Commands", `config`)

config.json's own members, as the device page's config.json panel and `config set` edit them: every
member bring-up fills beside the kept parameters, by its dotted name, its path in the file. The
firmware's config.rs puts a checked value at that path, keeping every other member, and reads four
back: the microphones' buses and offsets, the vibration sensor's axes and the room's temperature
offset, which Retry by id compares, as an experiment ran with them, with those in use.

| Item | Meaning |
|---|---|
| `CLEAR: &str = "-"` | the text that clears any member, and a line's value for none |
| `enum Takes { Whole { lowest, highest: u32 }, Number { lowest, highest: f64 }, AnyNumber, Date, YesNo, Text { longest: usize }, Word { longest: usize }, Axes, List { most: usize, lowest, highest: f64 } }`; `kind(self) -> &'static str`, `range(self) -> String` | what a member takes; its kind as the `item member` line names it, `whole`, `number` (any number too), `date`, `yes_no`, `text`, `word`, `axes` or `list`; its range as one word, `500-10000`, `YYYY-MM-DD`, `yes\|no`, a text's or a word's most characters, or `-` |
| `struct Member { name: &'static str, takes: Takes, help: &'static str }` | a member: its dotted name, what it takes, and the words behind the page's "?", printable ASCII without `=` |
| `MEMBERS: [Member; 33]` | every member, in the board's order: `charger_current_ma.5`, `charger_current_ma.9`, `charger_current_ma.12`, `charger_current_ma.15`, `charger_current_ma.20`; `microphone_buses.top`, `microphone_buses.plane`, `microphone_buses.bottom`; `calibration.date`, `calibration.known_mass_g`, `calibration.averages_counts.empty`, `calibration.averages_counts.assembly`, `calibration.averages_counts.pan`, `calibration.averages_counts.weight`, `calibration.room_pressure_offset_pa`, `calibration.room_temperature_offset_c`, `calibration.bmp280_temperature_offset_c`, `calibration.aht20_temperature_offset_c`, `calibration.microphone_offsets_db.top`, `calibration.microphone_offsets_db.plane`, `calibration.microphone_offsets_db.bottom`; `motor.resistance_ohm`, `motor.runs_at_5_v`, `motor.lowest_steady_rpm`, `motor.pole_pairs_check`; `esc.firmware`, `esc.settings`; `stand.wake_radius_mm`, `stand.wake_height_mm`, `stand.vibration_axes`, `stand.modes_hz`, `stand.modes_date`; `parameters.kv_source` |
| `enum Value { Null, Number(String), Text(String), List(Vec<String>) }`; `line(&self) -> String` | a value as config.json keeps it, which config.rs's writer renders: `null`; a number's text as typed, in JSON's form; a text; a list of numbers' texts; and the value as a line shows it, `line_value`'s |
| `fn member(&str) -> Option<&'static Member>` | a member by its dotted name |
| `fn check(name: &str, text: &str) -> Result<Value, String>` | `config set`'s check: the text trimmed, `-` clearing the member, else the member's form and range -- a number put into JSON's form (no `+`, no leading zero but the one before a point, `0.5` for `.5`, `5` for `5.`), a date the calendar has, the axes a right-handed set by axes.rs's rule (`Axes::read`), kept as `Axes::text` writes them, a text printable ASCII without `"` or `\` -- or the refusal's words, which give the form and the range, for its `bad_argument` |
| `fn microphone_buses([Option<&str>; 3]) -> Result<[u8; 3], String>` | the three buses as the board takes them, from the values the file holds in `Position::ALL`'s order: each set, 0 to 2, all different; else why not, for the `config` warning that the board then records on its fixed buses |
| `FIXED_BUSES: [usize; 3] = [1, 0, 2]` | the fixed buses, in `Position::ALL`'s order, as pinmap.md wires the sockets and config.json's defaults name them: the buses the board records on until config.json's `microphone_buses` is read, and whenever it cannot be taken |
| `struct InUse { buses: [usize; 3], offsets_db: [f32; 3], axes: String, room_temperature_offset_c: f32, bmp280_temperature_offset_c: f32, aht20_temperature_offset_c: f32 }` | the six members the board reads itself as it records with them, after its fallbacks: each position's bus and offset in `Position::ALL`'s order, the axes in the form `check` keeps, `-x,y,-z`, and the room's temperature less each room sensor's own, the SHT45's, the BMP280's and the AHT20's, 0 °C where none can be taken, as a folder from before the last two reads them |
| `fn resume_refusal(ran_with: &InUse, in_use: &InUse) -> Option<String>` | Retry by id's refusal while the board records with other buses, offsets, axes or room sensors' temperature offsets than the experiment's config.json says it ran with: each one that differs named with both values, the buses first, then each offset by position, then the axes, then the SHT45's, the BMP280's and the AHT20's temperature offsets, and what to do; none when all six agree, an offset compared exactly |
| `fn line_value(&str) -> String` | a value as a line carries it: one word, each space as `%20` and each `%` as `%25`, a character outside printable ASCII as `?`, an empty text `-` |

Tests: the table's names, once each, and its help, printable ASCII without `=`; every row's name,
kind and range against protocol.md's, written out by hand and compared row by row in the board's
order; every member taking a value at each end of its range and refusing one just outside; `-`
clearing every kind; numbers kept as typed, in JSON's form; each refusal's words; the axes
`-x,y,-z` and `x,y,z` taken, `x,x,z` and `x,y` refused, the left-handed `x,y,-z` refused as a
mirror; dates the calendar has, 2026-02-30 refused, the leap years; a text's characters and length;
a list of one to eight numbers; an unknown name refused with the table's first names; the buses all
different; the fixed buses pinmap.md's, and three the rule takes; Retry by id refused with other
buses, offsets, axes or room sensors' temperature offsets, each named, and taken with the same; the
three temperature offsets one rule, -3, " -2.5 " and 0.01 taken, 12, -10.5, a word and `true`
refused with the same words, each help naming its part; a value as a line carries it.

### src/air.rs (protocol.md, "config.json", the `calibration` row; "Commands", `sensor`)

The room's air from the room sensors' own readings, all three among the electronics: a part's
temperature plus its own offset from config.json -- `calibration.room_temperature_offset_c` the
SHT45's, `calibration.bmp280_temperature_offset_c`, `calibration.aht20_temperature_offset_c` -- and
the room's temperature the SHT45's so made while it answers, else the BMP280's. The SHT45's
temperature plus `calibration.room_temperature_offset_c`, and its relative humidity moved to that
temperature -- the vapour pressure at the sensor over the saturation pressure at the room's
temperature, by the Magnus formula over water (WMO-No. 8, Annex 4.B), held to 100 %. The firmware's
sensors.rs makes every SHT45 reading the room's with it, and keeps the SHT45's own beside it.

| Item | Meaning |
|---|---|
| `MAGNUS_HPA: f64 = 6.112`, `MAGNUS_BETA: f64 = 17.62`, `MAGNUS_LAMBDA_C: f64 = 243.12` | the formula's constants: the saturation pressure at 0 °C in hPa, the exponent's factor and its temperature in °C |
| `SATURATED_PERCENT: f32 = 100.0` | the highest relative humidity the room's air is given |
| `fn saturation_pressure_hpa(f64) -> f64` | e_s(t) = 6.112 hPa × exp(17.62 t ÷ (243.12 °C + t)) |
| `fn room_temperature_c(sensor_c: f32, offset_c: f32) -> f32` | the SHT45's temperature plus the offset |
| `fn room_humidity_percent(sensor_percent: f32, sensor_c: f32, room_c: f32) -> f32` | the SHT45's relative humidity at the room's temperature, sensor × e_s(sensor_c) ÷ e_s(room_c), held to 0 to 100 %; the sensor's own when the ratio is not a number |
| `struct RoomAir { temperature_c: f32, humidity_percent: f32 }`; `fn room_air(sensor_c: f32, sensor_percent: f32, offset_c: f32) -> RoomAir` | one SHT45 or AHT20 reading made the room's |
| `enum RoomSensor { Sht45, Bmp280 }`; `word(self) -> &'static str` (`sht45`, `bmp280`, as `sensor` names them), `name(self) -> &'static str` (`SHT45`, `BMP280`, as config.json's `room_sensors` names them) | the part the room's temperature comes from |
| `struct RoomTemperature { temperature_c: f32, from: RoomSensor }`; `fn room_temperature(sht45_c: Option<f32>, bmp280_c: Option<f32>) -> Option<RoomTemperature>` | the room's temperature from the two parts' made the room's: the SHT45's whenever it has one, the BMP280's only without it, none without either |

Tests: the constants and the pressures a table gives, 6.112 hPa at 0 °C exactly, rising with the
temperature; the bench's evening, 28.06 °C and 41.2 % with -3 °C, as 25.06 °C and 49.16 %, the
vapour pressure the same at the sensor and in the room; an offset of 0 giving back the SHT45's two
values exactly; a warmer room drier, a cooler one damper, held to 100 %, 0 % staying 0 %; a ratio
that is not a number leaving the sensor's humidity; the room's temperature the SHT45's whenever it
has one, the BMP280's only without it, none without either, each part's word and name; the AHT20's
and the BMP280's made the room's by the same rule, a hundredth of a degree kept; the signatures.

### src/axes.rs (protocol.md, "config.json", "Vibration")

The vibration sensor's axes in the stand's: for each of the stand's x, y and z, the sensor's axis
along it and whether it is turned round. One rule reads config.json's text, `-x,y,-z`, for
`config set`'s check (members.rs), and for the firmware's config.rs as it reads the device's
config.json and an experiment's for Retry by id; the firmware's tower.rs keeps the axes in use and
writes each vibration sample with `stand`.

| Item | Meaning |
|---|---|
| `struct Axes` (private fields), `Clone`, `Copy`, `Debug`, `PartialEq` | a set of axes, right-handed whatever made it: only `read` and `FIXED_AXES` make one |
| `enum Refused { NotTheForm, LeftHanded }` | why a text is not axes: not three words of x, y and z each once with an optional `-`, or a left-handed set, a mirror |
| `Axes::read(&str) -> Result<Axes, Refused>` | the rule: three words separated by commas, each of x, y and z once, a `-` before one turned round, spaces around each word allowed, and a right-handed set -- the sign of the axes' order times −1 for each axis turned round is +1 |
| `Axes::parse(&str) -> Option<Axes>` | the same rule, the axes alone: `None` for any text `read` refuses |
| `text(&self) -> String` | the axes in config.json's form with no spaces, `-x,y,-z`, as `check` keeps a typed set and `InUse` compares them |
| `stand(&self, [i16; 3]) -> [i16; 3]` | a sample in the stand's axes, −32,768 turned round saturating to 32,767 |
| `FIXED_AXES: Axes` | `-x,y,-z`, as stand.md mounts the sensor: the axes the board writes in until config.json's `stand.vibration_axes` is read, and whenever it cannot be taken |

Tests: stand.md's `-x,y,-z` read, written back and applied to a sample; spaces around each word
taken, and gone from the text; a repeated axis, two words, four, an unknown letter, a capital, a
`+`, nothing at all refused as not the form; a left-handed set refused as a mirror; `stand` on each
axis, −32,768 saturating; and all 48 signed orders of x, y and z, each taken exactly when its
matrix's determinant, worked by the rule of Sarrus, is +1, `config set`'s check agreeing on each.

### src/banner.rs (protocol.md, "A stop")

| Item | Meaning |
|---|---|
| `struct BannerFacts { why: WaitReason, fired: Option<Fired>, target_rpm: Option<f32>, sweep: Option<u32>, leg: Option<Leg>, point: Option<u32> }` | what the sentence is made from |
| `fn banner(&BannerFacts) -> String` | the sentence |

Test: protocol.md's word for word, "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000
RPM, sweep 2, up leg, point 11. Unplug the charger to inspect the propeller."; an arming and a
speed refused inside a run say what motor.rs answered and ask for no inspection.

## E, the report

The board's own report (protocol.md, "The report"), made from an experiment's points.csv,
config.json and events.csv and the size of its folder, and from nothing else: the board keeps no
row in memory once it is written, and a report made again later can only come from the card. It is
the run's summary and every dwell; the analysis -- deltas to a base, settled points and their
ranges, the zero line, spectra -- is the host analyzer's alone. The firmware's report.rs writes
results.json with `results::write` at an experiment's end and on `report id=`, its file work around
it; examples/results.rs runs the same `results::write` on the desktop, and tools/test_results.py
holds what it writes to the host's analyzer, which works the whole document out again from the same
files (tools/analyze.py, `expected_results`) and compares every member, and to the firmware's
report.rs itself, run on the same card by crates/firmware_host's example, which must write the same
bytes.

### src/points_csv.rs (protocol.md, "The CSV files")

points.csv read back a line at a time, as the analyzer reads it (`read_csv`, `number`,
`whole_number`, `PointsRow`).

| Item | Meaning |
|---|---|
| `REQUIRED: [&str; 17]` | the columns the report reads, without which it refuses: `sweep`, `leg`, `index`, `kind`, `target_rpm`, `start_us`, `end_us`, `flags`, `thrust_g`, `rpm`, `supply_v`, `current_a`, `power_w`, `power_less_idle_w` and the three levels |
| `OPTIONAL: [&str; 3]` | the columns read when they are there: `attempt` (1 for a row with a sweep without it), `cell_mean` and `esc_temperature_c` (none without them) |
| `Header::read(&str) -> Result<Header, String>` | the header's columns by name, trimmed, in any order, a name given twice read where it was given last, kept as each field's column, so that a header padded with empty columns holds no more than the board's; the error names each of `REQUIRED` missing, `points.csv lacks the columns kind, flags` |
| `Header::row(&self, &str) -> Result<Row, String>` | one row, its cells unquoted by RFC 4180 as `csv_field` quotes them, a cell beyond the header passed over and one missing empty; an error only for a quoted cell running past the line's end |
| `Header::has_column(&self, &str) -> bool` | whether the file has a column the report reads: every one of `REQUIRED`, an optional one when it is there |
| `struct Row { kind: Option<RowKind>, sweep, attempt, leg: Option<Leg>, index, target_rpm: Option<f64>, target_text: String, start_us, end_us: Option<i64>, flags: Flags, flags_text: String, thrust_g, cell_mean, rpm, supply_v, current_a, power_w, power_less_idle_w: Option<f64>, sound_dba: [Option<f64>; 3], esc_temperature_c: Option<f64> }`; `window() -> Option<(i64, i64)>`, `middle_us() -> Option<f64>` | a row as the report reads it: an empty cell, `-`, a number that does not read or is not finite none; a whole number written `1.0` whole; `attempt` 1 for a row with a sweep whose cell is empty or whose file lacks the column; the target and the flags also as printed; the window's middle, the sum taken whole in `i128` and divided once |
| `fn is_blank(&str) -> bool` | a line whose every cell is empty or white space, passed over |
| `fn cells(&str) -> Cells<'_>`; `struct Cells<'a>`, an iterator of `Result<Cow<'a, str>, String>` | a line's cells, one at a time, by the rule a row's are read with: points.csv's, and events.csv's for the stops and the warnings |

Tests: a row the board printed read back to its values; a zero's and a silence's; the header by
name in any order, another column passed over; a name given twice read where it was given last,
and a header padded to the longest line the report reads, `results::LONGEST_ROW`, the board's; a missing column named, several in the table's
order, a name in another case none; the optional columns absent, `attempt` 1 and the other two none,
which the header says; a line's cells, a quoted text with commas and doubled quotes, a cell missing,
a quote never closed; the `attempt` column absent, or a cell of it empty, attempt 1; a quoted cell
with commas, doubled quotes and text after its closing quote, one never closed refused; an empty
cell, a word, `-`, an infinity and a NaN none, spaces trimmed, `2.0` whole and `7.5` no index; a
row cut short; blank lines.

### src/results.rs (protocol.md, "The report")

results.json, format 2: the summary first, so points.csv is read twice, a line at a time -- once
for the summary's counts, least and greatest, kept as they run, then again from its start, each
dwell written as it is read -- and events.csv once between the two; nothing grows with the rows.
Each rule is the analyzer's to work out again from the same files.

| Item | Meaning |
|---|---|
| `FORMAT: &str = "propeller_prober results 2"`; `DWELL_COLUMNS: [&str; 15]`; `COUNTED_FLAGS: [Flag; 8]`; `LISTED_MOST: usize = 64`; `CODE_LONGEST: usize = 64`; `LONGEST_ROW: usize = 8 * 1024 + 256` | the format's name; the dwells' columns; points.csv's eight flags, protocol.md's order, which the summary counts, any other word under `other`; the most notes, and codes of stops and of warnings, kept; the longest code kept, in bytes; the longest line read, the board's longest line of 4,200 bytes with its quotes doubled in events.csv and its time, client and kind |
| `enum Quantity { Rpm, Thrust, Power, PowerLessIdle, Current, Supply, Sound(Position), EscTemperature }`; `ALL`, `word()`, `of(&Row) -> Option<f64>` | the ten quantities of the summary's `ranges`, `rpm` ... `esc_temperature_c`, each a points.csv column |
| `struct Facts { id, kind, name, description, dry_run: Option<bool>, state, direction, firmware, started, finished, propeller: PropellerFacts, sweep: SweepFacts, base }`; `PropellerFacts`, `SweepFacts` | what the report takes from a config.json: texts, `dry_run` (`"yes"`, `"no"` or a JSON boolean, else none), every number from its JSON text as an `f64`, the base it names as its text, never read; not `stops`, which the board writes with no bound, the summary counting the stops from events.csv |
| `FACT_MEMBERS: [&str; 13]`; `FACTS_MOST_VALUES: usize`, 128; `fn read_facts(&str) -> Result<Facts, String>` | the top-level members `facts` reads; the most values kept of them, the board's own config.json keeping 32; a config.json's facts from its text as the board reads them, by `json::parse_members`, those members alone kept, at most that many values, or why not, the words after `config.json unreadable: ` |
| `fn facts(&[(String, Json)]) -> Facts` | each member read on its own, missing or of another type none, never an error; `facts(&[])` nothing known |
| `fn planned_dwells(&SweepFacts) -> Option<u32>` | the dwells the sweep plans, (up + down points) × sweeps, by `points::legs` from the five numbers narrowed to `f32`, as `Plan::dwells` counts them, at most a `u32`'s largest; none when the sweep cannot be read: a number missing, the sweeps not a whole number from 0, a leg past 60 points |
| `fn duration_s(started, finished: Option<&str>) -> Option<f64>` | `finished` less `started`, each read by `files::unix_ms_from_iso_8601`, in s; none without both |
| `fn grams_per_watt(thrust_g, power_less_idle_w: Option<f64>) -> Option<f64>` | thrust over the power less idle, as points.csv printed them, only where that power is above 0 and the quotient a number |
| `fn counted_on_card(&str) -> bool`; `fn folder_bytes(&Path, fn(&str) -> bool) -> Result<u64, String>` | whether a file counts in `card_bytes`, by its path inside the folder: every one but results.json and its `.new` at its top; the desktop's count of a folder's files that count, its subfolders' too, a list of folders rather than a call each -- the board counts through FatFs's own listing instead (the firmware's drivers/card.rs, `folder_bytes`) |
| `struct Range { min, max: Option<f64>, dwells: u32 }`, `include(&mut self, f64)` | a quantity's least and greatest, as printed, and how many dwells held one |
| `struct Best { grams_per_watt: f64, sweep, attempt: Option<u32>, leg: Option<Leg>, index: Option<u32>, rpm: Option<f64>, thrust_g, power_less_idle_w: f64 }` | the best thrust per watt of the settled dwells, the first in file order on a tie, with that dwell's place and numbers |
| `struct RoomPosition { before_dba, after_dba, floor_dba: Option<f64>, changed: Option<bool> }`; `fn room_position(before, after: Option<f64>) -> RoomPosition` | one microphone's room: its two levels as printed, their energy mean (`window::energy_mean_db`) or the one alone, and whether they are strictly more than 3.0 dB apart, none without both |
| `struct Summary { recorded, settled, unsettled, aborted: u32, flags: [u32; 8], other: u32, ranges: [Range; 10], best: Option<Best>, silence, silence_after: Option<[Option<f64>; 3]> }`; `new()`, `add(&mut self, &Row)`, `room(&self) -> [RoomPosition; 3]` | the summary of points.csv fed row by row: the dwell rows recorded, settled (flagged neither `unsettled` nor `aborted`), unsettled and aborted; each counted flag's dwells and those with another word; the ranges over the dwells not aborted; the best g/W; the first `silence` and the last `silence_after` with a window, whose levels the room is made from |
| `struct Codes`; `new()`, `add(&mut self, &str)`, `counts(&self) -> &[(String, u32)]`, `left_out(&self) -> u32`; `fn event_code<'a>(kind: &str, text: &'a str) -> Option<(EventsRowKind, &'a str)>` | the stops' reasons, or the warnings' codes, counted in the order they first came, at most `LISTED_MOST` of at most `CODE_LONGEST` bytes, the rest counted; an events.csv row's code, a stop's `reason=` or a warning's `code=` by `record::field`, `-` for a line without one, none for a row of another kind |
| `struct Inputs<P, E> { facts: Result<Facts, String>, points: P, events: Result<E, String>, card_bytes: Result<u64, String> }`; `enum Input { Points, Events }`; `enum Problem { Read(Input, io::Error), Header(String), Write(io::Error) }`, `words()`; `struct Written { dwells, notes: u32, bytes: u64 }` | an experiment's files as the report reads them, each that could not be had the words of its note; which file a problem was in, why nothing could be written, and the counts |
| `fn write<W: Write, P: BufRead + Seek, E: BufRead>(out: W, inputs: Inputs<P, E>, made: Option<&str>, made_by: &str) -> Result<Written, Problem>` | results.json, in the format's order -- `format`, `made`, `made_by`, `experiment`, `summary` (`duration_s`, `points`, `flags`, `card_bytes`, `ranges`, `best_grams_per_watt`, `room`, `stops`, `warnings`), `dwells`, `notes` -- each dwell on a line of its own, every text through `json::quoted`, a number copied from points.csv or config.json the shortest text that reads back as it, one worked out to six significant digits, a whole one an integer, none `null`; a last line without its line end left out and a line over `LONGEST_ROW` bytes passed over, each with a note; blank lines skipped without one; refused before a byte is written when points.csv has no header the report can read |

Tests (tests/results.rs): the dwells planned -- protocol.md's example once and three times, no
sweeps, the down step for an unset offset, a top off the grid, a number narrowed to `f32`, a down
step unlike the up step, each sweep that cannot be read, the `u32`'s largest; the duration, the
zones cancelling, none without both or with a date the calendar lacks, less than none; g/W none at
a power of 0 or below or past a double; which files count, and the desktop's count of a folder with
subfolders, a missing one named; a range, the first of 0 and -0 kept; the room by hand, exactly
3 dB, 4 dB quieter, one silence alone, none; the summary's counts, a dwell flagged both unsettled
and aborted under each, `dry_run` and a word of another firmware under `other`, after an empty word
too, a blank word none; the ranges leaving out the aborted dwells, each quantity its own column;
the best g/W over the settled dwells, the first on a tie, a retried attempt's kept as such; the
silences kept, the first and the last with a window; the codes, their order, the 64 kept and a
longer one left out; a stop's reason and a warning's code, `-` without one, none past `text=` or
for another kind; `facts` forgiving, and `read_facts` the same facts, its refusals in words,
config.json's stop records read through however many, and kept members past the bound refused; the
document's member order and the summary's, a run worked by hand, every member; a run of its
silence alone; each refusal and each problem of a read or a write; every note in its order; blank
lines in points.csv and events.csv read past, and events.csv's header names trimmed; a row of
`LONGEST_ROW` bytes read, one a byte longer passed over; CR LF ends and the attempt column absent;
the operator's text with a quote, a backslash, `<`, `</script>` and characters beyond ASCII read
back the same; no NaN or infinity; 10,000 dwells; points.csv read again from its start, once.
tests/results_memory.rs, with an allocator that counts, from after the inputs are built:
protocol.md's example, the largest run the check allows, ten sweeps of 60 points up, and 10,000 dwell
rows each under 12 KB, 3,942 bytes alike, as nothing grows with the rows; the largest damaged --
a header padded to `LONGEST_ROW`, a row past it, a flags cell of many words, rows that do not read,
a cut last line, and an events.csv of a thousand warning codes, a third past 64 bytes -- under
32 KB; and the facts' reading as the firmware's report.rs does it, from before config.json's bytes
are read, `read_to_end` and `read_facts`, under 14 KB for a config.json of the board's of 6 KB,
under 28 KB for one of the 16 KB the board reads at most or for one whose stop records fill them,
and under 24 KB for one a hand has given kept members of the most values read, some 330 bytes
kept; and a description a hand has made 12 KB long, read under 52 KB and kept whole through the
write, under 48 KB beside the damaged file's. On the board all of these are PSRAM's: the
firmware's report keeps only its three 4 KB buffers in internal RAM, and its guard on internal RAM
rests on those, not on these peaks (crates/firmware_host's tests/report_memory.rs).
tests/whole_run.rs: the bench's two-sweep run with the range turn, a stop and Retry, its rows and
its stop's line through `write`; its config.json keeping 32 values for the report.

### examples/results.rs

`cargo run --example results -- <experiment folder> [--made <text>]`: results.json written into the
folder through `.new`, flushed, synced and renamed, the folder's bytes counted by
`results::folder_bytes`; its counts printed; `made_by` is `host`.

## How the modules call each other

| Caller | Calls |
|---|---|
| plan | points (`legs`) |
| check | points, plan, strength, draft (`material`, `is_name`), sequence (`SPEED_CAP_SHARE`), supply (`moved`, `MOVED_PERCENT`, `kept_voltage_mv`, for the base's voltage), json (`member`) and files (`unix_ms_from_iso_8601`, `local_time`), for the base's config.json and its dates, members (`check` for the base's `esc.settings`, `line_value` for the condition lines) |
| draft | strength (`Material`), files (`is_experiment_id`, for a base's id) |
| record | window (`six_significant_digits`), files (`csv_field`, `redact`) |
| files | record (the column tables, for README.txt), draft (`is_name`, for an experiment's id) |
| supply | json (`member`, `Json`), for the charger's table |
| points_csv | types (`RowKind`, `Leg`, `Flag`, `Flags`) |
| results | points_csv, points (`legs`), record (`field`), window (`six_significant_digits`, `energy_mean_db`, `ROOM_CHANGE_DB`), json (`member`, `quoted`, `compact`), files (`unix_ms_from_iso_8601`, `RESULTS_JSON`, `NEW_SUFFIX`) |
| json | may take draft's field names and ranges to check a setup it reads back |
| members | axes (`Axes::read`, `Axes::text`), for `stand.vibration_axes` |
| air | nothing: plain arithmetic |
| sequence | points, plan (`remaining_s`), settle, turning, watch, window, record (`DwellLine::from_row`), files (`audio_path`, `vibration_path`), banner, supply (`VoltageGuard`, `Moved`) |
| banner | supply (`STAND_MAX_MV`), for an arming refused for the supply |
| tests/whole_run.rs | sequence, plant, and anything it checks a run against |

## What the crate proposes beside protocol.md

Where protocol.md is silent, or the board needs a detail it leaves open, the crate fixes one so
that the modules agree. Each is a proposal for protocol.md's wording, and each is stated where it
is made, with its reason.

| Proposal | In the crate |
|---|---|
| **A dry run**: the ESC armed at zero throttle only, the speed simulated, everything else recorded for real and marked -- the id `<date>_<HHMM>_dry_<name>`, config.json's `"dry_run": "yes"`, README.txt's first line, `dry_run` on every points.csv row, `dwell` line and status line; the check waives only the calibration and `pole_pairs`, each as a note | `Setup::dry_run`; `Order::Arm { zero_only }`; `Plant`; `files::experiment_id`, `DRY_RUN_FIRST_LINE`; json's `dry_run`; `Flag::DryRun`; check's two waivers; draft refuses a name beginning with `dry_` |
| **Each points.csv row against the last zero**, written at once so that a reset loses no row; the straight zero line left to the analyzer | `ZeroReading`, `WindowSums::means(Option<&ZeroReading>)` |
| **An `attempt` column** in points.csv and index.csv, and a retried sweep's files named `sweep<n>_retry<k>_...` from the first retry, so that the stopped attempt's files, which hold the stop's sound, are never written over | `Point::attempt`, `WindowKind`'s attempts, the `attempt` columns, `audio_path`'s `_retry<k>` |
| **config.json's `progress`**, which Retry by id reads back -- the silence kept, the silence after kept, the sweeps done, the sweep and attempt under way, the recordings made -- written before every recording's files, so that it is never behind the card | `Progress`, `Order::WriteConfig` before each `Order::Save` |
| **config.json's `resumptions`**: each Retry by id's boot, its clock and where it began, so that every time in the folder is dated by the clock of the boot that wrote it, `clock` dating the first | `json::Resumption`, `ExperimentMembers::resumptions` |
| **The card free while the run waits**, so that the stopped recording can be downloaded and heard; Retry, End and the supply's end hold it again before they write, and Retry and End answer `busy` while a download runs | `Order::ReleaseCard`, `Order::HoldCard` |
| **A microphone silent through the silence is not recorded for the run**: no files of zeros, its columns empty, config.json's `microphones` the positions recorded; one that falls silent in a dwell or the silence after stays recorded, its file of zeros kept, with one `microphone_silent` warning | `SoundLevel::level_db` `None`; `Watch::leave_out`; `OpenWindow::microphones`; json's `microphones` |
| **`watch_speed` at an unsettled point** against the settle's last 2 s median, as at the throttle ceiling the speed never reaches its set point | `Watch::arm(.., settled)` |
| **The watch takes each sample by its own time**: before a dwell's window it seeds, inside it is judged, after it is no part of the dwell | `Sequence`'s dwell step |
| **A leg turned by a rule still coasts and zeros**, as the zero line needs that zero, unless the setup asks for no zero at the turn | `Sequence` |
| **`top_turn_zero`, yes or no**, yes by default, in the draft and in config.json's `sweep`: with no, the up leg's end runs on into the down leg's first point under the ramp, no slow-down, no cut, no zero, its turn event saying so; the sweep keeps its zero before and its zero after; the check warns of it (`no_turn_zero`), a note in a baseline | `Setup::top_turn_zero`, `draft`, json's `sweep.top_turn_zero`, `Sequence`'s up leg's end, `plan`'s turn, check's `no_turn_zero` |
| **The running marker**, experiments/running.txt, written at Start and removed at the end, before the firmware's report, by which the boot finds an interrupted experiment without reading every folder | `files::RUNNING_MARKER`, `Order::RemoveMarker` |
| **`experiment show`** and its `item draft` lines, the board's draft the one copy, each value shown exactly as it reads back | `draft::show`, `draft::value` |
| **The setup page's limits** in `ok experiment check`, after the counts: `supply_top_rpm`, `strength_limit_rpm`, `ceiling_rpm`, `range_thrust_g`, `force_thrust_g`, `range_push_g`, `force_push_g`, so that the page holds none of the rules behind them | `check::Limits`, `check::limits` |
| **An order motor.rs refuses inside a run** -- an arming, a speed -- makes the run wait with no inspection asked, and after a refused speed the frames are stopped | `MotorSeen::arm_failed`, `MotorSeen::speed_failed`, `WaitReason::NotArmed`, `WaitReason::SpeedRefused` |
| **`event kind=stopped`** carries the stopped page's sentence, made once, to every client and events.csv | banner.rs, `EventKind::Stopped`, `Page::Stopped` |
| **End while running**: a client's stop first, then ended at once | `Sequence::end` |
| **A motor turning when the run ends coasts to 0 before its disarming**, so that the ESC has had zero throttle before its frames stop | `Sequence::end`, and the ends after a card failure and by the supply |
| **A coast counts a pass without a speed as still**, as the zero before's 3 s do, so that an ESC falling silent at zero throttle does not hold the run in its turn | `Sequence`'s coast |
| **Retry and Retry by id record the silence first when none was kept** | `Progress::silence_kept`, `Sequence::retry`, `Sequence::new` |
| **The silence after and the room's floor**: once the last sweep's zero after is taken, the ESC disarmed and idle 3 s, a second silence, compared per microphone with the first; config.json's `progress` keeps `silence_after_kept`, and a Retry by id after the last sweep records the silence after alone, its resumption at (sweeps + 1, 0), or is done at once, at (sweeps + 1, 1); a stop there makes no wait, and the heartbeat is not judged there | `WindowKind::SilenceAfter`, `Flag::RoomChanged`, `RoomNoise`, `RoomNoiseRecord`, `Progress::silence_after_kept`, `window::room_noise`, `sequence::AFTER_DISARM_US`, `Sequence::resumes_at`, `Sequence::heartbeat_judged` |
| **A recording page never drawn holds its window back half a second, no more**, a pass's slack planned in | `PASS_SLACK_US` |
| **`experiment retry`** answers `experiment_running` while running, `refused` once over and `busy` while the stopped recording is saved, beside its row's `inspection_needed` | `Sequence::retry` |
| **The telemetry line's `recording`**, which protocol.md never defines, counts recordings from 1, the silence the first, then each dwell, then the silence after; `-` outside a recording, a zero included: 7 at protocol.md's example (point 6 of sweep 1's up leg) | `Telemetry::recording`, `Sequence::recording` |
| **The `save` phase**, while a settled point waits for the last dwell's files, and **the settle's 15 s counted from the ramp's end** | `Phase::Save`, settle.rs |
| **A gap in the INA226's readings starts a level's or a voltage's second again**, for the switches' watch and an experiment's guard: a level or a voltage holds only across readings | `SwitchWatch::observe`, `VoltageGuard::observe` |
| **A second is steady when its lowest reading is within 2 % of its mean**, and only steady seconds hold an experiment's voltage, so that a step in the supply is never taken for a voltage between the two | `Second::is_steady`, `VoltageGuard::observe`, `steady_voltage` |
| **The charger's current at a voltage near no setting is the table's smallest**, config.json's `charger_current_ma` staying a table by setting (the firmware's config.rs) | `supply::charger_current_ma` |
| **results.json's numbers**: a number copied from points.csv or config.json the shortest text that reads back as the same `f64`, every number read from its text as an `f64`; one worked out -- the duration, g/W, the room's floor -- to six significant digits, as points.csv's means, from full `f64` arithmetic rounded only when printed; whole ones as integers, none `null`; and **points.csv's `cell_mean` to 0.1 count**, so that the analyzer's zero line, a difference of such means, keeps the units digit from a million counts | `results::write`; record.rs's `cell_mean` |
| **results.json's members, the summary before the dwells**: `format`, `made`, `made_by`, `experiment`, `summary`, `dwells`, and `notes` last, as a streamed file cannot add to a member it has closed; points.csv read twice, so that nothing is held as the rows grow | `results::write` |
| **`card_bytes` counts every file under the folder but the report's own**, results.json and its `.new` at its top, as the report is written; at a run's end the report's own event and any line said while it wrote, a warning among them, reach events.csv after the count and after the stops and the warnings are read | `results::counted_on_card`, `results::folder_bytes` |
| **The stops' and the warnings' codes at most 64 each, of at most 64 bytes**, the rest counted in a note, so that a damaged events.csv cannot fill the memory | `results::Codes` |

The Wi-Fi channel is not this crate's.

## The types as the firmware sees them

1. **`Order::OpenWindow` names the microphones** to record, so that one left out at the silence is
   not asked for.
2. **`Observed`** carries what the board saw: `recordings` brings the levels back with the
   recordings, `speed` is a weighted `SpeedSample`, `buffers_home` says the last save is done and
   every buffer back with its bus, `card_failed` that a write failed; `MotorSeen` counts stops and
   reports a refused arming or speed.
3. **The orders** are one call each: index.csv's rows travel in their `Save`, so that each is
   appended after its file is whole, and `Flush`, `Warning`, `DwellLine`, `HoldCard`,
   `ReleaseCard` and `RemoveMarker` are orders of their own.
4. **config.json's experiment members** add `dry_run`, `resumptions`, `progress` and `microphones`
   to protocol.md's table.

## Building and testing

```sh
cargo build
cargo test
cargo clippy --all-targets
cargo fmt
```

All four run in the crate's own folder with the stable toolchain that rust-toolchain.toml pins.
