#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""A synthetic experiment, written as the board writes one, whose every mean and level is known.

    tools/fake_experiment.py out                         # out/<id>/: a propeller, three microphones
    tools/fake_experiment.py out --dry-run --microphones bottom --no-cell --no-wake
    tools/fake_experiment.py out --vibration --sweeps 2  # the QMI8658C's files too, two sweeps
    tools/fake_experiment.py out --with-base --pack out/pack.zip   # a baseline as its base, both packed
    tools/fake_experiment.py out --zero-rule line        # points.csv from protocol.md's zero line
    tools/fake_experiment.py out --no-turn-zero          # straight on from the top: no zero at the turn
    tools/fake_experiment.py out --reset-after 4 --retry-at 30   # a reset, then Retry by id in boot 2
    tools/fake_experiment.py out --room-change 4         # the silence after 4 dB louder: room_changed
    tools/fake_experiment.py out --no-closing-silence    # as a firmware before the silence after wrote
    tools/fake_experiment.py out --tones --with-base     # the propeller's tones in each dwell, for the spectra
    tools/fake_experiment.py out --wake-scale 0          # the probe lifted out: the wake reads zero throughout
    tools/fake_experiment.py out --wake-from-thrust 1.2 --wake-height 102   # the ring 1.2 × the average, stand.md's mouth
    tools/fake_experiment.py out --room-sensors SHT45    # no BMP280: the pressure column empty
    tools/fake_experiment.py out --room-temperature-offset -3   # the room's 3 °C below the SHT45's own
    tools/fake_experiment.py out --no-aht20              # the AHT20 silent: its two columns empty
    tools/fake_experiment.py out --no-sensor-columns     # no room sensor's own columns, as a firmware before 0.4
    tools/fake_experiment.py out --no-corrected-columns  # no part made the room's, as firmware 0.4
    tools/fake_experiment.py out --bmp280-temperature-offset -3 --sht45-silent 4,5   # the BMP280 the room's in two windows
    tools/fake_experiment.py out --no-health             # no health.csv, as a firmware before 0.2 wrote
    tools/fake_experiment.py out --stopped-by watch_vibration   # the watch's vibration rule stopped it once
    tools/fake_experiment.py out --stopped-by vibration_high    # the vibration ceiling stopped it once
    tools/fake_experiment.py out --no-vibration-limits   # no vibration watch and ceiling, as an earlier firmware
    tools/fake_experiment.py out --late-bit              # the microphones read one bit late, as before 0.9

For the host analyzer's tests (tools/test_analyze.py) and for trying tools/analyze.py without a
stand. It writes one experiment's folder as doc/protocol.md's "Data files" lays it out, the formats
the experiment engine's crate prints: README.txt, config.json, index.csv, telemetry.csv,
points.csv, events.csv, health.csv unless --no-health, audio/ and, with --vibration, vibration/.
--pack writes a ZIP as the board's `GET /pack` does: every file stored, its CRC-32 in a data
descriptor after its bytes, a README.txt and an index.json beside the folders. Its text files are
UTF-8 with LF line ends on every system.

**How every number is known.** The telemetry runs on exact grids -- a line every 50 ms, an HX711
sample every 100 ms, an INA226 result every 67.712 ms, an ESC packet 9 ms before each line -- and
each window's start is set so that one of those streams has a sample exactly on one of
protocol.md's window edges: an HX711 sample exactly 100 ms after the start, or 1 µs before that,
or exactly at the end, or 1 µs after it; the same for the INA226's 68 ms, the line's period and
the ESC's half-open window. The samples a window counts carry a pattern that is symmetric about
the window's chosen value -- a marker of +m on the first and -m on the last, the rest alternating
-- so every plain mean is that value exactly; the samples just outside carry values far from it, so
that a rule wrong by a microsecond moves a mean well past the check's tolerance. The speed's
pattern is balanced by its weights, the good replies, so only the weighted mean is the round
number. The board's means are then worked out here by protocol.md's rules, by code of this file's
own, and printed as the board prints them.

**How every level is known.** Each recording is a sum of sines, each on the window's own frequency
grid (k ÷ the window's length), so each completes whole periods in the window: a 1 kHz tone, a
pink "noise" of a few hundred sines with random phases between 50 Hz and 15 kHz, and a rumble at
30 Hz. The signal repeats with the window's length, so the board's filter, running since boot,
has settled into it, and its mean square is exactly the sum of each sine's A² ÷ 2 times the
filter's gain there squared: the gain is worked out from the A-weighting's coefficients
(firmware/src/weighting.rs) in the frequency domain, never by filtering. That level less the
position's offset, to 0.001 dB, is what points.csv gets.

**Microphones read one bit late** (`Setup.late_bit`, --late-bit; doc/analysis.md, "Recordings read
one bit late"), as every firmware before 0.9 read them: the same sounds, each sample doubled and cut
to 24 bits, and the board's levels those of what it read. What it read repeats with the window's
length as the sound does, so its level too comes from its spectrum and the filter's gains, never
from filtering it. Off by default.

**The propeller's tones**, when `Setup.tones_db` asks for them (--tones): sines at the shaft's
frequency, the blade-passing frequency, its second harmonic and the motor's electrical frequency,
each that order of the dwell's target speed, on the window's grid as the 1 kHz tone is, at the
level the setup gives, the same at every position and speed, before the offset. Their power is in
the level the fake works out, so the analyzer's A-weighted level still matches the fake's own;
their phases are fixed, so the generator's draws, and every other sine, are as without them. Off
by default: every shape without them is as it was, to the byte.

**Another propeller**, for the analyzer's comparisons at equal thrust and equal power:
`Setup.thrust_scale` scales the thrust at every speed, `power_scale` the current's load part,
`sound_db` raises every dwell's sound -- its 1 kHz tone, its noise and its tones -- and
`ultrasound_db` adds a tone at 19.5 kHz, on the window's grid, to each turning dwell, which the
fake's own A-weighted level counts. Each is off by default, and every shape without them is as it
was, to the byte.

**Runs set against one base** (doc/analysis.md, "Every run against one base"): `Setup.supply_v`,
another supply's voltage, the INA226's bus about it, sagging under the current as at 9 V, and
config.json's `supply` 14 mV below it; `mass_g`, the propeller's declared mass; `notes`, the
operator's notes, typed as a client writes them, each space `%20` and each `%` `%25`;
`check_warnings`, the setup check's warnings at Start, replies before its `ok`; and `vibration_rail`,
dwells whose y axis is driven past ±16 g and cut at 16-bit PCM's ends as the chip cuts it, the
board's RMS of the samples as written a lower bound; and `speed_offset_rpm`, each dwell's measured
speed a few RPM off its target, as one target measured by two runs lands. Each is off by default,
and every file without them is as it was, to the byte.

**The room** (protocol.md, Steps): after the last sweep's zero after the board disarms, waits 3 s
idle and records the silence after, which it compares with the silence before the sweeps. The
fake's silence after is the silence's own sound, its every sine scaled by --room-change's dB, so
the change between the two is exactly that many dB and a steady room never changes by chance; past
3 dB its row is flagged `room_changed`, events.csv has the warning, and config.json's `room_noise`
keeps both silences' levels and their floor.

**A reset in mid-experiment** (`make_reset_experiment`, --reset-after): boot 1 runs some windows
and the board resets; the boot's recovery cuts each file back to its last whole line and writes a
`boot` row and `event kind=interrupted` into events.csv; Retry by id, some seconds into boot 2,
runs the interrupted sweep again from its own zero before as its next attempt (the crate's
sequence.rs), its files named `_retry1` (files.rs). Boot 2's times are its own uptime, as the
format has no boot column: its clock may go back from boot 1's or run on past it.

**Flags the files cannot bear out**: `Setup.flags` names dwells by (sweep, leg, index) and gives
their points.csv rows extra words, `unsettled`, `aborted`, `in_range` or `near_power`, in the
crate's order among the rest. Only the row changes: its window, means, recordings and telemetry
stay a settled dwell's, as the analyzer checks none of the four against them, while it leaves an
unsettled or aborted dwell out of the settled points and lists the other two among results.json's
flagged rows.

**No zero at the top's turn** (`Setup.top_turn_zero` False, --no-turn-zero; config.json's
`sweep.top_turn_zero` "no"): each sweep runs from its up leg straight into its down leg, so its
zeros are its zero before and its zero after alone; with --zero-rule last the down leg is reckoned
from the zero before, and with line from the zero line between the two. `zero_drift_counts`' first,
the turn's, then moves nothing. On by default, as on the board.

**The board's health** (protocol.md, "The board's health"): health.csv, a row a second from Start
to the run's end, as every run on firmware 0.2 or later has one; `Setup.health` False, or
--no-health, leaves it out, as a folder of an earlier firmware is. Its values are plausible, not
measured: the load higher inside a recording and in the save after it, the internal RAM falling a
KB a minute and dipping in each save, the PSRAM level, the chip warming towards 47 °C. They come
from the time alone, never from the generator, so that every other file is the same bytes with
health.csv or without it.

**Each room sensor's own reading** (protocol.md, "The CSV files"): points.csv's last five columns, as
firmware 0.4 appends them after the watch's -- the SHT45's own temperature and humidity, the BMP280's
own temperature, the AHT20's temperature and humidity -- plain numbers, as the room's are: the
SHT45's own the room's less config.json's `calibration.room_temperature_offset_c`, 0 by default, its
humidity the room's moved back to that temperature by Magnus, as the board moves it the other way;
the BMP280's 0.05 °C above it, the AHT20's 0.3 °C below it and its humidity 1.5 % above, as three
parts among the electronics read a little apart. A part that did not answer has its columns empty;
--no-sensor-columns leaves all five out, as an earlier firmware's folder, every other file the same
bytes either way.

**Each room sensor's reading made the room's** (protocol.md, "The CSV files"): points.csv's five
columns after the parts' own, as firmware 0.5 appends them -- the SHT45's temperature and humidity,
the BMP280's temperature, the AHT20's temperature and humidity, each its own plus its offset from
config.json, the humidities moved to those temperatures by Magnus, as the board moves them -- and
config.json's `calibration.bmp280_temperature_offset_c` and `calibration.aht20_temperature_offset_c`,
0 by default, and `room_temperature_from`, the part the room's temperature at Start came from. The
SHT45's made the room's is the room's itself. --sht45-silent names windows, by their number from 0,
in which the SHT45 gave nothing: its columns are empty there, the room's humidity too, and the room's
temperature is the BMP280's made the room's, as the board takes it then; with the SHT45 silent in
window 0, or not among --room-sensors, config.json names the BMP280 as the part at Start and its
`room_temperature_c` is the BMP280's made the room's in that window. --no-corrected-columns
leaves the five columns and the three members out, as firmware 0.4's folder, and the watch's
vibration column with them, which no firmware wrote before them; with the default setup every other
file is the same bytes either way: only points.csv's last columns and config.json's three members
differ.

**The vibration's watch and ceiling** (protocol.md, "The watch" and "Limits"), as firmware 0.6
writes them: config.json's kept parameters `watch_thrust_floor_g`, `watch_vibration_percent`,
`watch_vibration_floor_g` and `vibration_limit_g` at their defaults, its `vibration` member, the
experiment's own, at the same, and points.csv's `watch_vibration` column, appended after each room
sensor's reading made the room's; `Setup.vibration_limits` False, or --no-vibration-limits, leaves
all of it out, as an earlier firmware's folder, every other file the same bytes either way.

**A stop** (`Setup.stopped_by`, --stopped-by): one stop of the vibration's, `watch_vibration` or
`vibration_high`, in the first sweep's last up dwell, at its middle: config.json's `stops` holds
it, confirmed inspected, events.csv the `stop` line and `event kind=stopped` with the board's
banner, and the dwell's row is flagged `aborted`, its watch's vibration share past 1 for the watch.
The run then goes on as written, as though Retry had run the rest at once: the fake writes no second
attempt, which no check of the analyzer's needs.

**What it leaves out**: the room's air is not in telemetry.csv, so its columns hold plain numbers;
the watch's columns too; no stop but `Setup.stopped_by`'s. A dry run is marked as the engine's
design marks one: the id's `_dry_`, config.json's `"dry_run": "yes"`, README.txt's first line and
every points.csv row's `dry_run` flag; its telemetry stays real, the motor armed at zero throttle
and the ESC reporting zero speed, while points.csv's speeds are a simulated motor's.

Importable: `make_experiment(folder, Setup(...))` returns a `Made` with the id, the folder and
every expected value; `make_reset_experiment(folder, Setup(...), completed, retry_us)` the same for
an experiment a reset cut; `write_pack(path, [folders])` packs folders already made.
"""
import argparse
import csv
import dataclasses
import datetime
import io
import json
import math
import os
import shutil
import struct
import sys
import zlib

import numpy

# --- the board's constants (doc/protocol.md) ------------------------------------------------------

#: A telemetry line every `telemetry_period_ms`, 50 by default.
LINE_PERIOD_US = 50_000
#: The HX711 at 10 samples a second.
CELL_PERIOD_US = 100_000
#: The INA226: 16 averages of a bus and a shunt conversion, 2.116 ms each.
INA226_PERIOD_US = 67_712
#: An ESC telemetry packet arrives this long before the line that asked for it.
ESC_LEAD_US = 9_000
#: The HX711's and the INA226's grids start this far after the first line, so that no stream's
#: samples sit on another's by accident.
CELL_PHASE_US = 13_000
INA226_PHASE_US = 31_000

#: **Where the SDP810-500Pa's output rails**, in Pa, past its ±500 Pa (protocol.md, `wake_full_scale`).
WAKE_RAIL_PA = 546.0
#: A zero averages 5 s (protocol.md, "Steps").
ZERO_US = 5_000_000
#: Between two windows: arming, a ramp and a settle, or a coast and the 3 s still.
GAP_US = 3_000_000
#: The board's microsecond at the experiment's Start.
START_US = 20_000_000
#: After a retry, the ESC arms in this long, and the zero before waits the 3 s still after it.
ARMED_AFTER_US = 1_000_000
RESUMED_ZERO_AFTER_US = 4_500_000
#: **From the last zero after's end to the silence after's earliest start**: the disarm, the 3 s
#: the ESC is idle first (the crate's `AFTER_DISARM_US`) and the recorder's page.
SILENCE_AFTER_GAP_US = 4_000_000
#: The silence after more than this many dB from the silence, at a microphone recorded in both,
#: flags its row `room_changed` (the crate's `window::ROOM_CHANGE_DB`); exactly 3.0 is no change.
ROOM_CHANGE_DB = 3.0

#: The microphones' files: mono, 24-bit, 48,000 samples a second, after a 512-byte header.
SAMPLE_RATE_HZ = 48_000
WAV_HEADER_BYTES = 512
#: The INMP441's nominal sensitivity: a 1 Pa tone peaks at 420,426 counts (protocol.md,
#: "Analysis", the Sound row), so a mean square of x² counts² is 10 lg(x²) + NOMINAL_DB dB SPL.
FULL_SCALE_AT_ONE_PASCAL = 420_426
NOMINAL_DB = 20.0 * math.log10(math.sqrt(2.0) / (FULL_SCALE_AT_ONE_PASCAL * 20e-6))

#: The vibration sensor: 2,048 counts per g, its rate measured, 1,880 a second by its datasheet.
VIBRATION_COUNTS_PER_G = 2048
VIBRATION_RATE_HZ = 1880.1234

#: The INA226's registers: 1.25 mV and 2.5 µV a step.
BUS_VOLTS_PER_STEP = 0.001_25
SHUNT_VOLTS_PER_STEP = 0.000_002_5

#: The positions, in points.csv's order.
POSITIONS = ("top", "plane", "bottom")

#: **The fake's propeller and motor**: two blades (config.json's `propeller.blades`) and seven pole
#: pairs (`parameters.pole_pairs`), so the electrical speed is seven times the shaft's.
BLADES = 2
POLE_PAIRS = 7
#: **The tones a dwell's recording may carry** (`Setup.tones_db`), each an order of the shaft: the
#: shaft itself, the blade-passing frequency, its second harmonic, and the motor's electrical
#: frequency.
TONE_ORDERS = {"shaft": 1, "BPF": BLADES, "2×BPF": 2 * BLADES, "electrical": POLE_PAIRS}
#: The tones' levels --tones gives, dB SPL at the nominal sensitivity, before the offset.
TONES_DB = {"shaft": 66.0, "BPF": 76.0, "2×BPF": 70.0, "electrical": 62.0}

#: **points.csv's flags in the order the crate prints them** (types.rs, `Flag::ALL`): a row's flags
#: are sorted by it, whichever way they were added.
FLAG_ORDER = ("unsettled", "aborted", "throttle_limited", "in_range", "near_power", "zero_drift", "card_error",
              "room_changed", "dry_run")
#: The flags `Setup.flags` may add to a dwell's row: the ones the files cannot bear out or deny.
EXTRA_FLAGS = ("unsettled", "aborted", "in_range", "near_power")

#: The firmware's version the fake claims.
FIRMWARE = "0.9.0-fake"

# --- the A-weighting the board runs (firmware/src/weighting.rs) ----------------------------------

#: IEC 61672-1's first three pole frequencies, through the bilinear transform.
POLE_FREQUENCIES_HZ = (20.598997, 107.65265, 737.86223)
#: The fitted top pair: both poles here, both zeros here.
TOP_POLE = 0.183953358176
TOP_ZERO = -0.139013834112
#: The gain that passes 1 kHz at 0 dB.
GAIN = 0.610042764814


def bilinear_image(frequency_hz):
    """The bilinear transform's image of a real analogue pole at `frequency_hz`."""
    omega = 2.0 * math.pi * frequency_hz
    return (2.0 * SAMPLE_RATE_HZ - omega) / (2.0 * SAMPLE_RATE_HZ + omega)


def as_float32(value):
    """A coefficient as the board holds it: `as f32` rounds it to the nearest single."""
    return float(numpy.float32(value))


def a_weighting_gain(frequencies_hz):
    """**|H(e^jω)|, the board's A-weighting at each frequency**, from its coefficients as the
    board rounds them: each first-order half (1 - q z⁻¹) ÷ (1 - p z⁻¹), times the gain. Worked out
    in the frequency domain, so the levels below never come from running a filter."""
    pole_one, pole_two, pole_three = (bilinear_image(frequency) for frequency in POLE_FREQUENCIES_HZ)
    halves = [(1.0, pole_one), (1.0, pole_one), (1.0, pole_two), (1.0, pole_three),
              (TOP_ZERO, TOP_POLE), (TOP_ZERO, TOP_POLE)]
    inverse = numpy.exp(-2j * math.pi * numpy.asarray(frequencies_hz, dtype=float) / SAMPLE_RATE_HZ)
    response = numpy.full(inverse.shape, as_float32(GAIN), dtype=complex)
    for zero, pole in halves:
        response *= (1.0 - as_float32(zero) * inverse) / (1.0 - as_float32(pole) * inverse)
    return numpy.abs(response)


# --- what to make ----------------------------------------------------------------------------------


@dataclasses.dataclass
class BoardRules:
    """**The window rules the fake board uses for points.csv** (protocol.md, "Analysis"). The
    defaults are protocol.md's; the tests change one at a time to show that the analyzer notices a
    board that counts one sample too many or too few at an edge. The telemetry is the same either
    way: only the board's arithmetic differs."""
    #: An HX711 sample counts when ready at least this long after the start.
    cell_covers_us: int = 100_000
    #: An INA226 result likewise.
    ina226_covers_us: int = 68_000
    #: A line's speed and wake count at least one period after the start (else from the start).
    line_covers_period: bool = True
    #: "And by the end": a reading ready exactly at the end counts.
    end_inclusive: bool = True
    #: An ESC packet counts inside [start, end); True counts one arriving exactly at the end too.
    esc_end_inclusive: bool = False


@dataclasses.dataclass
class Setup:
    """**One fake experiment's setup.** The defaults make a propeller's experiment of one sweep:
    3,000 to 7,000 RPM in steps of 1,000, down offset 500, 5 s dwells, three microphones, the
    cell, the SDP810 and the ESC's telemetry, no vibration sensor."""
    name: str = "p08a"
    kind: str = "propeller"
    dry_run: bool = False
    microphones: tuple = POSITIONS
    #: The HX711 and its calibration; without, the cell's columns are empty.
    cell: bool = True
    #: The cell present but never calibrated: counts, but no thrust.
    calibrated: bool = True
    #: The SDP810.
    wake: bool = True
    #: The QMI8658C and its files.
    vibration: bool = False
    #: The ESC's telemetry packets.
    esc_telemetry: bool = True
    start_rpm: int = 3000
    top_rpm: int = 7000
    step_up_rpm: int = 1000
    step_down_rpm: int = 1000
    down_offset_rpm: int = 500
    sweeps: int = 1
    dwell_s: int = 5
    #: The base's id, in config.json.
    base: str = None
    #: The crate's `attempt` column after `sweep` in points.csv and index.csv (decision D3).
    attempt_column: bool = False
    #: The microphones' offsets from the swap test, in dB, taken off points.csv's levels.
    offsets_db: dict = dataclasses.field(default_factory=lambda: {"top": 0.4, "plane": 0.0, "bottom": -0.3})
    #: The board's wall time at Start, local, and its offset east of UTC in minutes.
    started: datetime.datetime = datetime.datetime(2026, 12, 6, 15, 10, 0)
    utc_offset_min: int = 60
    #: Counts the zeros move by, at the turn and after: past 0.1 g the zero after is flagged.
    zero_drift_counts: tuple = (4, 9)
    #: **A zero at the top's turn** (config.json's `sweep.top_turn_zero`): False, each sweep runs
    #: from its up leg straight into its down leg, its zeros the zero before and the zero after.
    top_turn_zero: bool = True
    #: Which zero points.csv's thrust, idle draw and wake are reckoned from: "last", the last zero
    #: (the engine design's decision D2), or "line", protocol.md's zero line between the zeros
    #: either side of each dwell.
    zero_rule: str = "last"
    #: A board that holds each leg's rows until the zero closing it writes that zero's row first.
    zero_first: bool = False
    seed: int = 1
    rules: BoardRules = dataclasses.field(default_factory=BoardRules)
    #: **The boot's own run** (make_reset_experiment sets these for boot 2): the board's microsecond
    #: at Start or at the retry; whether the silence comes first; the sweep and attempt the run
    #: begins with, the sweep after the last for a run that records only the silence after.
    start_us: int = START_US
    silence: bool = True
    first_sweep: int = 1
    first_attempt: int = 1
    #: **The silence after the sweeps**, after the last zero after. False: the folder as a firmware
    #: before the silence after wrote it, which also has no `silence_after_kept` and no `room_noise`
    #: in config.json.
    closing_silence: bool = True
    #: **How much louder the room is in the silence after**, in dB by position, a missing one 0:
    #: the silence's own sound scaled, so the change is exactly this.
    room_change_db: dict = dataclasses.field(default_factory=dict)
    #: **Extra flags for chosen dwells' points.csv rows**: (sweep, leg, index) to a word or a tuple of
    #: words among `unsettled`, `aborted`, `in_range` and `near_power`, put among the row's flags in
    #: the crate's order. Every attempt of that sweep gets them. Only the row says so: its window,
    #: means, files and telemetry are a settled dwell's, as the analyzer checks none of the four
    #: against the files.
    flags: dict = dataclasses.field(default_factory=dict)
    #: **The propeller's tones in each dwell's recordings**, off when empty: a name of
    #: `TONE_ORDERS` to its level in dB SPL at the nominal sensitivity, before the position's
    #: offset, the same at every position and speed, at that order of the dwell's target speed. A
    #: dry run turns nothing, and the silences are still: neither carries them.
    tones_db: dict = dataclasses.field(default_factory=dict)
    #: **Another propeller, for the comparisons at equal thrust and power** (doc/analysis.md,
    #: "Comparisons and verdicts"), each off by default, so that every shape without them is as it
    #: was, to the byte: the thrust at every speed × `thrust_scale`; the current's load part, the
    #: share above the armed ESC's idle draw, × `power_scale`; every dwell's sound -- its 1 kHz tone,
    #: its noise and its tones -- raised by `sound_db`; and, with `ultrasound_db`, a tone at 19.5 kHz
    #: in each turning dwell at that level, dB SPL at the nominal sensitivity before the offset.
    thrust_scale: float = 1.0
    power_scale: float = 1.0
    sound_db: float = 0.0
    ultrasound_db: float = None
    #: **The wake's loading part × this** (doc/analysis.md, "Local loading"), 1 by default, which
    #: changes no number: 0 is a probe lifted out of the wake, which reads its zero throughout; a
    #: large one drives the top dwells past the SDP810's ±500 Pa, where a line rails at
    #: [`WAKE_RAIL_PA`].
    wake_scale: float = 1.0
    #: **The wake from the thrust** (doc/analysis.md, "Local loading"), off by default: k, a dwell's
    #: wake as read, before the analyzer's × 966 ÷ p, k × T ÷ A for its thrust over the disc's
    #: area, so that the analyzer's local loading's ratio is k × 966 ÷ p whatever the speed.
    wake_from_thrust: float = None
    #: **The propeller's diameter**, config.json's `propeller.diameter_mm`, in mm, and **the wake
    #: probe's mouth's height** above the base, `stand.wake_height_mm`: 58 mm by default, as the fake
    #: has always written it; stand.md's place, 102 mm, as an option.
    diameter_mm: float = 100
    wake_height_mm: float = 58
    #: **The microphones read one bit late** (the module's notes): False reads them in step.
    late_bit: bool = False
    #: **The room's sensors that answered** (protocol.md, `room_sensors`): without the BMP280 the
    #: pressure column is empty, without the SHT45 the temperature and humidity are, and
    #: config.json's `room_sensors` lists only those that did.
    room_sensors: tuple = ("BMP280", "SHT45")
    #: **health.csv**, the board's health a second (`health_rows`), as every run on firmware 0.2
    #: or later writes it; False leaves it out, as an earlier firmware's folder.
    health: bool = True
    #: **points.csv's room sensors' own columns** ([`ROOM_SENSOR_COLUMNS`]), as firmware 0.4 or
    #: later appends them; False leaves them out, as an earlier firmware's folder, every other file
    #: the same bytes either way.
    sensor_columns: bool = True
    #: **Whether the AHT20 answered**: without it, its two columns are empty.
    aht20: bool = True
    #: **points.csv's columns of each part made the room's** ([`ROOM_CORRECTED_COLUMNS`]) and
    #: config.json's three members beside them, as firmware 0.5 or later writes them; False leaves
    #: them out, as firmware 0.4's folder, the room's temperature then the SHT45's alone. Written only
    #: with `sensor_columns`, as no firmware had them before the parts' own.
    corrected_columns: bool = True
    #: **config.json's `calibration.bmp280_temperature_offset_c` and
    #: `calibration.aht20_temperature_offset_c`**, in °C: each part's made the room's is its own plus it.
    bmp280_temperature_offset_c: float = 0.0
    aht20_temperature_offset_c: float = 0.0
    #: **The windows in which the SHT45 gave nothing**, by their number from 0: its columns empty, the
    #: room's humidity too, and, from firmware 0.5 on, the room's temperature the BMP280's made the
    #: room's ([`corrected_columns`]); before it, empty as well.
    sht45_silent_windows: tuple = ()
    #: **config.json's `calibration.room_temperature_offset_c`**, in °C: the room's temperature less
    #: the SHT45's own, which the board added. points.csv's room columns stay as they are; the
    #: SHT45's own and the parts' beside it move by it the other way. 0, as the fake has always
    #: written it, makes the SHT45's own the room's.
    room_temperature_offset_c: float = 0.0
    #: **The vibration's watch and ceiling as a firmware with them writes them** (the module's notes):
    #: False leaves out config.json's four kept parameters, its `vibration` member and points.csv's
    #: `watch_vibration` column, as an earlier firmware's folder.
    vibration_limits: bool = True
    #: **A stop of the vibration's** in the first sweep's last up dwell: None, `watch_vibration` or
    #: `vibration_high` (the module's notes).
    stopped_by: str = None
    #: **The supply's voltage**, in V, for a run at another voltage than its base's (doc/analysis.md,
    #: "Every run against one base"): the INA226's bus about it, sagging under the current as at 9 V,
    #: and config.json's `supply` 14 mV below it at Start. None, the default, is the fake's 9 V as
    #: it has always written it, to the byte.
    supply_v: float = None
    #: **The propeller's declared mass**, config.json's `propeller.mass_g`, in g; None, as the fake
    #: has always written it.
    mass_g: float = None
    #: **The operator's notes** beside the fake's own, each `experiment note text=<it>` as given --
    #: a client writes each space `%20` and each `%` `%25` -- in events.csv after the run's start.
    notes: tuple = ()
    #: **The setup check's warnings at Start**, (code, text) each, as `check level=warning code=<code>
    #: text=<text>` replies to the command that started the run, before its `ok`.
    check_warnings: tuple = ()
    #: **Dwells whose vibration reaches the sensor's rail**, (sweep, leg, index) each: their y axis
    #: shaking far past ±16 g, cut at 16-bit PCM's ends as the chip cuts it, so that the board's RMS
    #: of the samples as written is a lower bound. Empty, the default, changes no file.
    vibration_rail: tuple = ()
    #: **How far each dwell's measured speed sits from its target**, in RPM, whole: one target
    #: measured by two runs lands a few RPM apart, as on the stand, so that a run's end point lies
    #: just past its base's. 0, the default, is the target itself, as the fake has always written it.
    speed_offset_rpm: int = 0


@dataclasses.dataclass
class Window:
    """**One window**: a silence, a zero or a dwell, [start_us, end_us), with its point."""
    kind: str
    sweep: int = None
    attempt: int = None
    leg: str = None
    index: int = None
    target_rpm: int = None
    start_us: int = 0
    end_us: int = 0
    #: The recording's number, the silence the first, the silence after the last; None for a zero.
    recording: int = None
    #: Which stream's edge the window's start was set on, for the tests: ("cell", "A") ...
    alignment: tuple = None
    #: The values the window's counted samples are built around.
    cell: int = 0
    bus: int = 0
    shunt: int = 0
    electrical_rpm: int = 0
    esc_temperature_c: int = 0
    wake_pa: float = 0.0

    def records(self):
        """The two silences and a dwell record; a zero does not."""
        return self.kind in ("silence", "silence_after", "dwell")

    def label(self):
        """As the analyzer names a window in a disagreement."""
        if self.kind == "silence":
            return "the silence"
        if self.kind == "silence_after":
            return "the silence after"
        sweep = f"sweep {self.sweep}"
        if self.attempt and self.attempt > 1:
            sweep += f", attempt {self.attempt}"
        if self.kind == "dwell":
            return f"{sweep}, {self.leg} leg, point {self.index} ({self.target_rpm} RPM)"
        names = {"zero_before": "the zero before", "zero_turn": "the zero at the turn", "zero_after": "the zero after"}
        return f"{sweep}, {names[self.kind]}"


@dataclasses.dataclass
class Made:
    """**What `make_experiment` made**: the id and folder, the windows in order, each window's
    means as the board worked them out (unrounded) and each recording's level (before the offset),
    keyed by the window's label and position."""
    id: str
    folder: str
    setup: Setup
    windows: list
    means: dict
    levels: dict
    files: list
    #: Each window's boot, 0 for the first, in `windows`' order; every 0 without a reset.
    boots: list = None
    #: **The silence's sound** by position -- its spectrum and its level before the offset -- which
    #: the silence after renders again, scaled, and which a resumed boot is given to compare with.
    room: dict = None


# --- the points and the windows' order ------------------------------------------------------------


def leg_points(setup):
    """**The sweep's points** (protocol.md, "Points"): up from the start in steps while below the
    top, then the top; down from the top less the offset in steps while at or above the start."""
    up = []
    speed = setup.start_rpm
    while speed < setup.top_rpm:
        up.append(speed)
        speed += setup.step_up_rpm
    up.append(setup.top_rpm)
    down = []
    speed = setup.top_rpm - setup.down_offset_rpm
    while speed >= setup.start_rpm:
        down.append(speed)
        speed -= setup.step_down_rpm
    return up, down


#: **The edges, one per window in turn**: which stream's sample sits where. "A" is exactly on the
#: edge that counts (100 ms after the start, and so at the end too for the commensurate grids);
#: "B" 1 µs before the start's edge (not counted); "C" 1 µs after it, so that one sits 1 µs past
#: the end (not counted); the INA226's grid is not commensurate with a window, so its end has two
#: cases of its own, "C" exactly at the end and "D" 1 µs after it; the ESC's "A" a packet exactly at
#: the start (counted) and so at the end (not), "B" 1 µs before the start and so 1 µs before the end.
EDGES = (("cell", "A"), ("ina226", "A"), ("line", "A"), ("esc", "A"), ("cell", "B"), ("line", "B"),
         ("ina226", "C"), ("cell", "C"), ("line", "C"), ("esc", "B"), ("ina226", "B"), ("ina226", "D"),
         ("cell", "A"))


def first_at_or_after(time_us, phase_us, period_us):
    """The first grid time phase + k × period at or after `time_us`."""
    steps = -((phase_us - time_us) // period_us)
    return phase_us + max(steps, 0) * period_us


def aligned_start(earliest_us, alignment, duration_us, start_us=START_US):
    """**A window's start at or after `earliest_us`** that puts the alignment's sample on its edge,
    the streams' grids running from the boot's `start_us`."""
    stream, case = alignment
    if stream == "cell":
        offset = {"A": 100_000, "B": 99_999, "C": 100_001}[case]
        return first_at_or_after(earliest_us + offset, start_us + CELL_PHASE_US, CELL_PERIOD_US) - offset
    if stream == "line":
        offset = {"A": LINE_PERIOD_US, "B": LINE_PERIOD_US - 1, "C": LINE_PERIOD_US + 1}[case]
        return first_at_or_after(earliest_us + offset, start_us, LINE_PERIOD_US) - offset
    if stream == "ina226":
        offset = {"A": 68_000, "B": 67_999, "C": duration_us, "D": duration_us + 1}[case]
        return first_at_or_after(earliest_us + offset, start_us + INA226_PHASE_US, INA226_PERIOD_US) - offset
    # The ESC: its packets sit ESC_LEAD_US before each line.
    offset = {"A": 0, "B": -1}[case]
    return first_at_or_after(earliest_us + offset, start_us - ESC_LEAD_US, LINE_PERIOD_US) - offset


def plan_windows(setup):
    """**Every window in order**, its start set on its edge: the silence, the zero before, the up
    leg, the zero at the turn -- none with `top_turn_zero` False -- the down leg and the zero after,
    then each further sweep from the zero after the last, then the silence after (protocol.md,
    "Steps"). A run resumed by a retry
    has no silence: it arms, waits the still, and runs its first sweep from a zero before of its own
    as `first_attempt`; one resumed with every sweep run (`first_sweep` past the last) records the
    silence after alone, the ESC never armed."""
    up, down = leg_points(setup)
    kinds = [("silence", None, None, None, None)] if setup.silence else []
    if setup.first_sweep <= setup.sweeps:
        kinds.append(("zero_before", setup.first_sweep, None, None, None))
    for sweep in range(setup.first_sweep, setup.sweeps + 1):
        for index, target in enumerate(up, start=1):
            kinds.append(("dwell", sweep, "up", index, target))
        if setup.top_turn_zero:
            kinds.append(("zero_turn", sweep, None, None, None))
        for index, target in enumerate(down, start=1):
            kinds.append(("dwell", sweep, "down", index, target))
        kinds.append(("zero_after", sweep, None, None, None))
    if setup.closing_silence:
        kinds.append(("silence_after", None, None, None, None))
    windows = []
    earliest = setup.start_us + (500_000 if setup.silence else RESUMED_ZERO_AFTER_US)
    recordings = 0
    for number, (kind, sweep, leg, index, target) in enumerate(kinds):
        window = Window(kind=kind, sweep=sweep, leg=leg, index=index, target_rpm=target)
        if sweep is not None:
            window.attempt = setup.first_attempt if sweep == setup.first_sweep else 1
        if kind == "silence_after":
            # The disarm, 3 s idle and the page after the last zero after, or after the retry.
            earliest = (windows[-1].end_us if windows else setup.start_us) + SILENCE_AFTER_GAP_US
        duration = ZERO_US if kind.startswith("zero") else setup.dwell_s * 1_000_000
        window.alignment = EDGES[number % len(EDGES)]
        window.start_us = aligned_start(earliest, window.alignment, duration, setup.start_us)
        window.end_us = window.start_us + duration
        if window.records():
            recordings += 1
            window.recording = recordings
        windows.append(window)
        earliest = window.end_us + GAP_US
    return windows


# --- the values each window's samples are built around ---------------------------------------------


def choose_values(setup, windows):
    """**Each window's values**: the cell's count, the INA226's registers, the electrical speed,
    the ESC's temperature and the wake's pressure its counted samples centre on. Thrust grows with
    the square of the speed, current with its cube, the supply sags under the current; a baseline
    has no propeller, so little thrust and little power."""
    counts_per_gram = 412.5
    weighed_counts = 100_000 + round((25.0 + 3.021) * counts_per_gram)
    drift_turn, drift_after = setup.zero_drift_counts
    propeller = setup.kind == "propeller"
    zero = weighed_counts
    for window in windows:
        if window.kind == "silence":
            window.cell = weighed_counts
            amperes = 0.030
        elif window.kind == "silence_after":
            # Disarmed, as in the silence; the cell where the last zero left it, so its thrust,
            # reckoned from that zero, is the drift since: none here.
            window.cell = zero
            amperes = 0.030
        elif window.kind.startswith("zero"):
            # Each zero a little off the one before, as a warming cell drifts.
            zero = weighed_counts + {"zero_before": 0, "zero_turn": drift_turn, "zero_after": drift_after}[window.kind]
            window.cell = zero
            amperes = 0.050
        else:
            thousands = window.target_rpm / 1000.0
            # Each later sweep a little apart, as a warming motor and print are, so that sweeps
            # drawn over each other can be told apart.
            later = 1.0 + 0.03 * (window.sweep - 1)
            # × 1.0, the scales' default, changes no number: every shape without them keeps its bytes.
            thrust_g = (0.5 * thousands ** 2 if propeller else 0.02 * thousands) / later * setup.thrust_scale
            window.cell = zero - round(thrust_g * counts_per_gram)
            load_a = (0.004 * thousands ** 3 if propeller else 0.0012 * thousands ** 2) * later * setup.power_scale
            amperes = 0.050 + load_a
        # 9 V unless the setup gives another supply, each sagging alike under the current.
        volts = (9.0 if setup.supply_v is None else setup.supply_v) - 0.12 * amperes
        window.bus = round(volts / BUS_VOLTS_PER_STEP)
        window.shunt = round(amperes * 0.010 / SHUNT_VOLTS_PER_STEP)
        # The measured speed the target, or a few RPM off it with `speed_offset_rpm`.
        window.electrical_rpm = ((window.target_rpm or 0) + setup.speed_offset_rpm) * POLE_PAIRS \
            if window.kind == "dwell" else 0
        window.esc_temperature_c = 24 + (round(amperes * 6) if window.kind == "dwell" else 0)
        base_wake = 0.120 + 0.004 * (windows.index(window) % 3)
        # The wake's pressure rises with the loading, the square of the speed, or follows the thrust
        # over the disc's area with `wake_from_thrust`; a baseline has none. × 1.0, the scale's
        # default, changes no number: every shape without it keeps its bytes.
        if window.kind == "dwell" and propeller and setup.wake_from_thrust is not None:
            # thrust_g is the dwell's own, set above; 9.80665 mN a gram, the area in m².
            area_m2 = math.pi * (setup.diameter_mm / 2000.0) ** 2
            loading = setup.wake_from_thrust * thrust_g * 9.806_65e-3 / area_m2
        elif window.kind == "dwell" and propeller:
            loading = 0.35 * (window.target_rpm / 1000.0) ** 2
        else:
            loading = 0.0
        window.wake_pa = round(base_wake + loading * setup.wake_scale, 3)
    return counts_per_gram, weighed_counts


# --- the streams -------------------------------------------------------------------------------------


def counted(rules, stream, window, time_us, protocol=True):
    """**Whether a sample of `stream` at `time_us` counts in `window`**: protocol.md's rules, or,
    with `protocol` False, the fake board's `rules`."""
    if protocol:
        rules = BoardRules()
    start, end = window.start_us, window.end_us
    if stream == "esc":
        return start <= time_us < end or (rules.esc_end_inclusive and time_us == end)
    covers = {"cell": rules.cell_covers_us, "ina226": rules.ina226_covers_us,
              "line": LINE_PERIOD_US if rules.line_covers_period else 0}[stream]
    by_end = time_us <= end if rules.end_inclusive else time_us < end
    return time_us >= start + covers and by_end


def nearest_window(windows, time_us):
    """The window nearest a moment, by its distance from the window's span."""
    best = None
    best_distance = None
    for window in windows:
        if window.start_us <= time_us <= window.end_us:
            return window
        distance = min(abs(time_us - window.start_us), abs(time_us - window.end_us))
        if best_distance is None or distance < best_distance:
            best, best_distance = window, distance
    return best


def pattern(count, marker, step):
    """**Offsets for `count` counted samples that sum to exactly 0**: +marker on the first and
    -marker on the last, the rest alternating +step and -step, a lone one left at 0."""
    offsets = [0] * count
    if count == 0:
        return offsets
    if count == 1:
        return offsets
    offsets[0] = marker
    offsets[-1] = -marker
    middle = list(range(1, count - 1))
    for position, sample in enumerate(middle):
        offsets[sample] = step if position % 2 == 0 else -step
    if len(middle) % 2 == 1:
        offsets[middle[-1]] = 0
    return offsets


def build_streams(setup, windows):
    """**Every sample of every stream, with its time**, before the lines carry them: the HX711's,
    the INA226's, each line's speed, wake and flags, the ESC's packets. Samples a window counts by
    protocol.md's rules get its value and a pattern; samples outside every window get a value far
    from the nearest window's. The ESC answers only while armed, [armed_us, disarmed_us)."""
    end_us = windows[-1].end_us + 2_000_000
    start_us = setup.start_us
    line_times = numpy.arange(start_us, end_us, LINE_PERIOD_US, dtype=numpy.int64)
    cell_times = numpy.arange(start_us + CELL_PHASE_US, end_us, CELL_PERIOD_US, dtype=numpy.int64)
    ina226_times = numpy.arange(start_us + INA226_PHASE_US, end_us, INA226_PERIOD_US, dtype=numpy.int64)
    # Arming follows the silence, or the retry when there is none; a boot that records only the
    # silence after never arms: `end_us`, which no stream reaches, stands for never.
    has_zero_before = any(window.kind == "zero_before" for window in windows)
    if has_zero_before:
        armed_us = (windows[0].end_us if setup.silence else start_us) + ARMED_AFTER_US
    else:
        armed_us = end_us
    # The disarm comes in the pass that writes the last zero after's row, a line after its end,
    # when the silence after follows; otherwise the ESC stays armed to the streams' end, as the
    # fake always had it.
    zeros_after = [window for window in windows if window.kind == "zero_after"]
    if setup.closing_silence and zeros_after:
        disarmed_us = zeros_after[-1].end_us + LINE_PERIOD_US
    else:
        disarmed_us = end_us
    esc_times = line_times - ESC_LEAD_US
    esc_times = esc_times[(esc_times >= armed_us) & (esc_times < disarmed_us)]
    streams = {
        "line": {"time": line_times},
        "cell": {"time": cell_times},
        "ina226": {"time": ina226_times},
        "esc": {"time": esc_times},
    }
    # Which window counts each sample, by protocol.md's rules: at most one, as windows are apart.
    for name, stream in streams.items():
        owners = []
        for time_us in stream["time"]:
            owner = None
            for window in windows:
                if counted(setup.rules, name, window, int(time_us)):
                    owner = window
                    break
            owners.append(owner)
        stream["owner"] = owners

    # The cell: the window's count, a ±3,000 marker at each end, ±40 between, +5,000 outside.
    cell_values = numpy.zeros(len(cell_times), dtype=numpy.int64)
    # The INA226: in phase, so that the mean of V × I is not the product of the means.
    bus_values = numpy.zeros(len(ina226_times), dtype=numpy.int64)
    shunt_values = numpy.zeros(len(ina226_times), dtype=numpy.int64)
    # The speed: electrical RPM and good replies per line; the wake per line.
    electrical_values = numpy.zeros(len(line_times), dtype=numpy.int64)
    good_values = numpy.zeros(len(line_times), dtype=numpy.int64)
    wake_values = numpy.zeros(len(line_times), dtype=float)
    temperature_values = numpy.zeros(len(esc_times), dtype=numpy.int64)

    def fill(stream_name, assign):
        stream = streams[stream_name]
        for window in windows:
            members = [number for number, owner in enumerate(stream["owner"]) if owner is window]
            assign(window, members, inside=True)
        outside = [number for number, owner in enumerate(stream["owner"]) if owner is None]
        for number in outside:
            window = nearest_window(windows, int(stream["time"][number]))
            assign(window, [number], inside=False)

    def assign_cell(window, members, inside):
        if inside:
            for number, offset in zip(members, pattern(len(members), 3000, 40)):
                cell_values[number] = window.cell + offset
        else:
            for number in members:
                cell_values[number] = window.cell + 5000

    def assign_ina226(window, members, inside):
        shunt_marker = max(1, min(400, window.shunt // 2))
        shunt_step = max(1, min(20, window.shunt // 10))
        if inside:
            bus_offsets = pattern(len(members), 200, 8)
            shunt_offsets = pattern(len(members), shunt_marker, shunt_step)
            for number, bus_offset, shunt_offset in zip(members, bus_offsets, shunt_offsets):
                bus_values[number] = window.bus + bus_offset
                shunt_values[number] = window.shunt + shunt_offset
        else:
            for number in members:
                bus_values[number] = window.bus - 300
                shunt_values[number] = window.shunt + 800

    def assign_lines(window, members, inside):
        for number in members:
            # Good replies only while the ESC is armed and answering.
            good_values[number] = 50 if armed_us <= line_times[number] < disarmed_us else 0
        if setup.dry_run:
            # Telemetry stays real in a dry run: the ESC armed, its own zero speed.
            for number in members:
                electrical_values[number] = 0
        elif inside and window.kind == "dwell":
            speed = window.electrical_rpm
            marker = speed // 10
            # Pairs balanced by their weights: 50 × (+400) + 40 × (-500) = 0, so the weighted
            # mean is the window's speed and the plain mean is not.
            for position, number in enumerate(members):
                if position == 0:
                    electrical_values[number], good_values[number] = speed + marker, 50
                elif position == len(members) - 1:
                    electrical_values[number], good_values[number] = speed - marker, 50
                elif (len(members) - 2) % 2 == 1 and position == len(members) - 2:
                    electrical_values[number], good_values[number] = speed, 45
                elif position % 2 == 1:
                    electrical_values[number], good_values[number] = speed + 400, 50
                else:
                    electrical_values[number], good_values[number] = speed - 500, 40
        elif window.kind == "dwell":
            for number in members:
                electrical_values[number] = window.electrical_rpm * 8 // 10
        else:
            for number in members:
                electrical_values[number] = 0
        if inside:
            for number, offset in zip(members, pattern(len(members), 500, 50)):
                # Past the SDP810's range its output rails: min and max hand back the value itself
                # inside it, so that a shape within the range keeps its bytes.
                wake_values[number] = max(-WAKE_RAIL_PA, min(WAKE_RAIL_PA, window.wake_pa + offset / 1000.0))
        else:
            for number in members:
                wake_values[number] = window.wake_pa + 2.0

    def assign_esc(window, members, inside):
        if inside:
            for number, offset in zip(members, pattern(len(members), 15, 1)):
                temperature_values[number] = window.esc_temperature_c + offset
        else:
            for number in members:
                temperature_values[number] = window.esc_temperature_c + 25

    fill("cell", assign_cell)
    fill("ina226", assign_ina226)
    fill("line", assign_lines)
    fill("esc", assign_esc)
    streams["cell"]["raw"] = cell_values
    streams["ina226"]["bus"] = bus_values
    streams["ina226"]["shunt"] = shunt_values
    streams["line"]["electrical_rpm"] = electrical_values
    streams["line"]["good"] = good_values
    streams["line"]["wake"] = numpy.round(wake_values, 3)
    streams["esc"]["temperature"] = temperature_values
    streams["armed_us"] = armed_us
    streams["disarmed_us"] = disarmed_us
    return streams


# --- the board's arithmetic --------------------------------------------------------------------------


def exact_moments(values):
    """**A mean and a standard deviation over the values themselves (n)**, from integers exactly,
    as the board's `Moments` does: n² × variance = n Σx² - (Σx)², then one division."""
    values = [int(value) for value in values]
    count = len(values)
    if count == 0:
        return None, None
    total = sum(values)
    squares = sum(value * value for value in values)
    return total / count, math.sqrt(max(count * squares - total * total, 0) / (count * count))


def decimal_moments(values):
    """A mean and a standard deviation (n) of decimals."""
    if len(values) == 0:
        return None, None
    mean = sum(values) / len(values)
    return mean, math.sqrt(sum((value - mean) ** 2 for value in values) / len(values))


def board_counted(setup, stream_name, stream, window):
    """The samples of a stream the fake board counts in a window, by its own `rules`."""
    return [number for number, time_us in enumerate(stream["time"])
            if counted(setup.rules, stream_name, window, int(time_us), protocol=False)]


def board_means(setup, window, streams, last_zero, parameters):
    """**A window's means as the fake board works them out**, by its `rules`, against the last
    zero (decision D2): the analyzer works them out again from telemetry.csv by protocol.md's."""
    means = {}
    cell = streams["cell"]
    chosen = board_counted(setup, "cell", cell, window)
    raw = [int(cell["raw"][number]) for number in chosen] if setup.cell else []
    means["samples"] = len(raw)
    means["cell_mean"], means["cell_deviation"] = exact_moments(raw)
    counts_per_gram = parameters["counts_per_gram"]
    means["thrust_g"] = None
    if means["cell_mean"] is not None and counts_per_gram and last_zero and last_zero.get("cell_mean") is not None:
        means["thrust_g"] = (last_zero["cell_mean"] - means["cell_mean"]) / counts_per_gram

    ina226 = streams["ina226"]
    chosen = board_counted(setup, "ina226", ina226, window)
    buses = [int(ina226["bus"][number]) for number in chosen]
    shunts = [int(ina226["shunt"][number]) for number in chosen]
    amperes_per_step = SHUNT_VOLTS_PER_STEP * 1000.0 / parameters["shunt_milliohm"]
    if buses:
        count = len(buses)
        means["supply_v"] = sum(buses) / count * BUS_VOLTS_PER_STEP
        means["current_a"] = sum(shunts) / count * amperes_per_step
        products = sum(bus * shunt for bus, shunt in zip(buses, shunts))
        means["power_w"] = products / count * BUS_VOLTS_PER_STEP * amperes_per_step
    else:
        means["supply_v"] = means["current_a"] = means["power_w"] = None
    means["power_less_idle_w"] = None
    if means["power_w"] is not None and last_zero and last_zero.get("current_a") is not None:
        means["power_less_idle_w"] = means["power_w"] - means["supply_v"] * last_zero["current_a"]

    lines = streams["line"]
    chosen = board_counted(setup, "line", lines, window)
    weighted = 0.0
    weights = 0
    for number in chosen:
        good = int(lines["good"][number])
        if good > 0:
            # The firmware's speed sample is an f32: electrical RPM ÷ pole pairs.
            rpm = float(numpy.float32(int(lines["electrical_rpm"][number])) / numpy.float32(parameters["pole_pairs"]))
            weighted += rpm * good
            weights += good
    means["rpm"] = weighted / weights if weights else None
    if setup.dry_run and window.kind == "dwell":
        # The simulated motor's speed: the target and a little seeded noise.
        means["rpm"] = window.target_rpm * (1.0 + 0.0004 * math.sin(window.start_us))
    elif setup.dry_run and window.kind not in ("silence", "silence_after"):
        # A zero's simulated motor stands still; in either silence the ESC is disarmed, and the
        # speed stays as the lines give it: none.
        means["rpm"] = 0.0
    wakes = [float(lines["wake"][number]) for number in chosen] if setup.wake else []
    wake_mean, means["wake_deviation_pa"] = decimal_moments(wakes)
    means["wake_read_pa"] = wake_mean
    if wake_mean is None:
        means["wake_pa"] = None
    elif window.kind == "dwell":
        zero_wake = last_zero.get("wake_pa") if last_zero else None
        means["wake_pa"] = wake_mean - zero_wake if zero_wake is not None else None
    else:
        means["wake_pa"] = wake_mean
    # The row's `throttle_limited` gathers the counted lines' flags, as the board's sums do.
    means["throttle_limited"] = any(streams["flags"][number] == "throttle_limited" for number in chosen)

    esc = streams["esc"]
    chosen = board_counted(setup, "esc", esc, window)
    temperatures = [int(esc["temperature"][number]) for number in chosen] if setup.esc_telemetry else []
    means["esc_temperature_c"] = sum(temperatures) / len(temperatures) if temperatures else None
    return means


# --- the sound ---------------------------------------------------------------------------------------


def recording_signal(setup, window, position, generator, room):
    """**One recording's samples and its level before the offset**: a 1 kHz tone, a pink noise of
    sines with random phases and a 30 Hz rumble, each on the window's frequency grid, so the
    filter's steady state is the board's and the level follows from the gains alone.

    **The room**: the silence keeps its spectrum and level in `room`, by position; the silence
    after renders that same spectrum with every sine scaled by 10^(Δ/20), Δ the setup's
    `room_change_db` there, so its level is exactly Δ above the silence's, and draws nothing from
    the generator. Without the silence's sound to hand, it draws a silence afresh, scaled alike."""
    frames = setup.dwell_s * SAMPLE_RATE_HZ
    change_db = setup.room_change_db.get(position, 0.0) if window.kind == "silence_after" else 0.0
    scale = 10.0 ** (change_db / 20.0)
    if window.kind == "silence_after" and position in room:
        kept = room[position]
        return as_read(setup, render(kept["spectrum"] * scale, frames), kept["level"] + change_db)
    spectrum = numpy.zeros(frames // 2 + 1, dtype=complex)
    amplitudes = numpy.zeros(frames // 2 + 1)
    bin_hz = SAMPLE_RATE_HZ / frames
    # Louder with speed; a little apart at each position, as the microphones' places differ.
    loudness = {"top": 0.8, "plane": 1.0, "bottom": 1.25}[position]
    if window.kind == "dwell":
        share = (window.target_rpm / 7000.0) ** 2 if setup.kind == "propeller" and not setup.dry_run else 0.05
        # The dwell's sound raised by `sound_db`: × 10^(0 ÷ 20), exactly 1, by default.
        raised = 10.0 ** (setup.sound_db / 20.0)
        tone_amplitude = 30_000.0 * share * loudness * raised
        noise_rms = (400.0 + 20_000.0 * share * loudness) * raised
    else:
        tone_amplitude = 0.0
        noise_rms = 600.0 * loudness
    lowest, highest = int(50 / bin_hz), int(15_000 / bin_hz)
    bins = generator.choice(numpy.arange(lowest, highest), size=400, replace=False)
    pink = 1.0 / numpy.sqrt(bins * bin_hz)
    pink *= noise_rms * math.sqrt(2.0) / math.sqrt(numpy.sum(pink * pink))
    amplitudes[bins] = pink
    spectrum[bins] = (frames / 2.0) * pink * numpy.exp(1j * generator.uniform(0.0, 2.0 * math.pi, len(bins)))
    tone_bin = round(1000 / bin_hz)
    rumble_bin = round(30 / bin_hz)
    for bin_number, amplitude in ((tone_bin, tone_amplitude), (rumble_bin, 3000.0)):
        amplitudes[bin_number] = amplitude
        spectrum[bin_number] = (frames / 2.0) * amplitude * numpy.exp(1j * generator.uniform(0.0, 2.0 * math.pi))
    if window.kind == "dwell" and not setup.dry_run:
        add_tones(setup, window, spectrum, amplitudes, frames)
        if setup.ultrasound_db is not None:
            add_ultrasound(setup, spectrum, amplitudes, frames)
    gains = a_weighting_gain(numpy.arange(frames // 2 + 1) * bin_hz)
    mean_square = float(numpy.sum(amplitudes ** 2 / 2.0 * gains ** 2))
    level = 10.0 * math.log10(mean_square) + NOMINAL_DB
    # Every amplitude scaled by `scale` scales the mean square by its square: + Δ dB exactly.
    samples, level = as_read(setup, render(spectrum * scale, frames), level + change_db)
    if window.kind == "silence":
        # A silence is never scaled: its level is the one the board compares the silence after's with.
        room[position] = {"spectrum": spectrum, "level": level}
    return samples, level


def as_read(setup, samples, level):
    """**A recording as the board read it, and its level before the offset**: both as they are, or,
    one bit late (`Setup.late_bit`), each sample doubled and cut to 24 bits, the level then that of
    what was read: the mean square of its spectrum through the filter's gains, by Parseval's theorem."""
    if not setup.late_bit:
        return samples, level
    late = (2 * samples + 2 ** 23) % 2 ** 24 - 2 ** 23
    frames = len(late)
    gains = a_weighting_gain(numpy.arange(frames // 2 + 1) * SAMPLE_RATE_HZ / frames)
    power = numpy.abs(numpy.fft.rfft(late) * gains) ** 2
    # Every bin but the first and the last stands for two, its negative frequency's too.
    power[1:-1] *= 2.0
    return late, 10.0 * math.log10(float(numpy.sum(power)) / frames ** 2) + NOMINAL_DB


def add_tones(setup, window, spectrum, amplitudes, frames):
    """**The propeller's tones** (`Setup.tones_db`) added to a dwell's spectrum: each a sine at its
    order of the target speed, on the window's frequency grid as the 1 kHz tone is, the nearest
    bin, so that it completes whole periods in the window; of amplitude A with A² ÷ 2 the level's
    mean square in counts². Its phase is its order in radians, fixed, never the generator's: every
    other sine stays as it is without the tones. A tone may land on a bin another sine holds: the
    two add, and the bin's amplitude is taken from their sum, so that the level the fake works out,
    and the A-weighted level the analyzer finds, hold whatever lands where."""
    bin_hz = SAMPLE_RATE_HZ / frames
    for name, level_db in setup.tones_db.items():
        if name not in TONE_ORDERS:
            raise ValueError(f"Setup.tones_db gives {name!r}, which is not one of {', '.join(TONE_ORDERS)}")
        order = TONE_ORDERS[name]
        bin_number = round(window.target_rpm / 60.0 * order / bin_hz)
        if not 0 < bin_number < frames // 2:
            continue
        # Raised by `sound_db` with the rest of the dwell's sound: + 0.0 by default, the same level.
        amplitude = math.sqrt(2.0 * 10.0 ** ((level_db + setup.sound_db - NOMINAL_DB) / 10.0))
        spectrum[bin_number] += (frames / 2.0) * amplitude * numpy.exp(1j * float(order))
        amplitudes[bin_number] = abs(spectrum[bin_number]) / (frames / 2.0)


#: **The ultrasound's frequency** (`Setup.ultrasound_db`): 19.5 kHz, above most adults' hearing,
#: below the Nyquist frequency of 24 kHz; and its fixed phase, in radians.
ULTRASOUND_HZ = 19_500.0
ULTRASOUND_PHASE = 0.5


def add_ultrasound(setup, spectrum, amplitudes, frames):
    """**A tone at 19.5 kHz** (`Setup.ultrasound_db`) added to a turning dwell's spectrum, on the
    window's frequency grid, the nearest bin, so that it completes whole periods in the window, at
    the setup's level in dB SPL at the nominal sensitivity before the offset. Its phase is fixed,
    never the generator's, so that every other sine stays as it is; its bin's amplitude is taken from
    the sum, so that the fake's own A-weighted level counts it, as the analyzer's does."""
    bin_hz = SAMPLE_RATE_HZ / frames
    bin_number = round(ULTRASOUND_HZ / bin_hz)
    amplitude = math.sqrt(2.0 * 10.0 ** ((setup.ultrasound_db - NOMINAL_DB) / 10.0))
    spectrum[bin_number] += (frames / 2.0) * amplitude * numpy.exp(1j * ULTRASOUND_PHASE)
    amplitudes[bin_number] = abs(spectrum[bin_number]) / (frames / 2.0)


def render(spectrum, frames):
    """**A spectrum's samples**, as whole counts within 24 bits: the inverse real FFT, rounded."""
    samples = numpy.fft.irfft(spectrum, frames)
    return numpy.clip(numpy.round(samples), -(2 ** 23), 2 ** 23 - 1).astype(numpy.int64)


def wav_header(channels, rate_hz, bits, frames):
    """**The board's 512-byte header** (firmware/src/wav.rs): RIFF, `fmt ` (PCM), a `JUNK` chunk
    of zeros, `data` at byte 504, so that the samples start at byte 512."""
    block = channels * (bits // 8)
    data_bytes = frames * block
    pad = data_bytes & 1
    header = bytearray(WAV_HEADER_BYTES)
    header[0:4] = b"RIFF"
    header[4:8] = struct.pack("<I", WAV_HEADER_BYTES - 8 + data_bytes + pad)
    header[8:12] = b"WAVE"
    header[12:16] = b"fmt "
    header[16:20] = struct.pack("<I", 16)
    header[20:36] = struct.pack("<HHIIHH", 1, channels, rate_hz, rate_hz * block, block, bits)
    header[36:40] = b"JUNK"
    header[40:44] = struct.pack("<I", 460)
    header[504:508] = b"data"
    header[508:512] = struct.pack("<I", data_bytes)
    return bytes(header)


def write_audio(path, samples):
    """A microphone's file: mono 24-bit, three bytes a sample, low first."""
    values = numpy.asarray(samples, dtype=numpy.int64) & 0xFFFFFF
    packed = numpy.empty((len(values), 3), dtype=numpy.uint8)
    packed[:, 0] = values & 0xFF
    packed[:, 1] = (values >> 8) & 0xFF
    packed[:, 2] = (values >> 16) & 0xFF
    data = packed.tobytes()
    with open(path, "wb") as file:
        file.write(wav_header(1, SAMPLE_RATE_HZ, 24, len(values)))
        file.write(data)
        if len(data) & 1:
            file.write(b"\0")


def write_vibration(path, axes, counter, rate_hz):
    """The vibration sensor's file: x, y, z and the counter's low 16 bits, 16-bit, at the rate
    rounded to 1 Hz."""
    frames = len(counter)
    interleaved = numpy.empty((frames, 4), dtype="<i2")
    interleaved[:, 0:3] = numpy.asarray(axes, dtype=numpy.int64).T
    interleaved[:, 3] = (numpy.asarray(counter, dtype=numpy.int64) & 0xFFFF).astype(numpy.uint16).view(numpy.int16)
    with open(path, "wb") as file:
        file.write(wav_header(4, round(rate_hz), 16, frames))
        file.write(interleaved.tobytes())


def vibration_recording(setup, window, generator, counter_start):
    """**A window's vibration**: each axis a shaft-rate sine growing with speed, plus gravity on z;
    the counter stepping by one, but by two once in each dwell (one sample lost). Returns the axes,
    the counter and the board's summary of exactly those samples."""
    duration_s = (window.end_us - window.start_us) / 1e6
    frames = int(VIBRATION_RATE_HZ * duration_s)
    times = numpy.arange(frames) / VIBRATION_RATE_HZ
    shaft_hz = (window.target_rpm or 0) / 60.0
    size = 40.0 + (0.002 * (window.target_rpm or 0) ** 1.5 if window.kind == "dwell" else 0.0)
    railed = window.kind == "dwell" and (window.sweep, window.leg, window.index) in setup.vibration_rail
    axes = []
    for axis, phase in enumerate((0.0, 1.0, 2.0)):
        noise = generator.normal(0.0, 6.0, frames)
        value = size * (1.0 - 0.3 * axis) * numpy.sin(2 * math.pi * shaft_hz * times + phase) + noise
        if axis == 2:
            value = value + VIBRATION_COUNTS_PER_G
        if railed and axis == 1:
            # 20 g of shaking on y, cut at 16-bit PCM's ends as the chip cuts it at ±16 g: the
            # samples as written, and the board's RMS of them, a lower bound.
            value = numpy.clip(value + 20.0 * VIBRATION_COUNTS_PER_G * numpy.sin(2 * math.pi * shaft_hz * times),
                               -32_768, 32_767)
        axes.append(numpy.round(value).astype(numpy.int64))
    steps = numpy.ones(frames, dtype=numpy.int64)
    lost = 0
    if window.kind == "dwell" and frames > 10:
        steps[frames // 2] = 2
        lost = 1
    counter = counter_start + numpy.cumsum(steps)
    summary = {"lost": lost, "rate_hz": VIBRATION_RATE_HZ}
    for name, values in zip(("x", "y", "z"), axes):
        summary[name] = float(numpy.std(values.astype(float))) / VIBRATION_COUNTS_PER_G * 1000.0
    return axes, counter, summary


# --- printing as the board prints ------------------------------------------------------------------


def six_significant_digits(value):
    """**A mean as points.csv prints it** (the crate's `six_significant_digits`): six significant
    digits in plain decimal notation, trailing zeros kept, never an exponent; empty for none."""
    if value is None or not math.isfinite(value):
        return ""
    mantissa, exponent = f"{abs(value):.5e}".split("e")
    exponent = int(exponent)
    digits = mantissa.replace(".", "")
    sign = "-" if value < 0 else ""
    if exponent >= 5:
        return sign + digits + "0" * (exponent - 5)
    if exponent >= 0:
        return sign + digits[:exponent + 1] + "." + digits[exponent + 1:]
    return sign + "0." + "0" * (-exponent - 1) + digits


def decimals(value, places):
    """A number to `places` decimals; empty for none."""
    if value is None or not math.isfinite(value):
        return ""
    return f"{value:.{places}f}"


def target_text(value):
    """A target as the crate prints an f32: `3000`, `3500.5`."""
    if value is None:
        return ""
    return str(int(value)) if float(value).is_integer() else repr(float(value))


def csv_text(rows):
    """CSV as the board writes it: commas, LF line ends, RFC 4180's quotes where needed."""
    buffer = io.StringIO()
    writer = csv.writer(buffer, lineterminator="\n")
    for row in rows:
        writer.writerow(row)
    return buffer.getvalue()


def on_disk(folder, name):
    """**A file's path on this computer** from its name in the experiment, as index.csv and a pack
    give it, `/` between its parts (`audio/silence_top.wav`): the parts joined by os.path.join,
    never by that `/`, which is not Windows' own separator."""
    return os.path.join(folder, *name.split("/"))


# --- the experiment ----------------------------------------------------------------------------------


def experiment_id(setup):
    """`<YYYY-MM-DD>_<HHMM>_<name>`, `_dry_<name>` for a dry run."""
    started = setup.started.strftime("%Y-%m-%d_%H%M")
    return f"{started}_dry_{setup.name}" if setup.dry_run else f"{started}_{setup.name}"


def iso_time(setup, seconds_after):
    """A wall time after Start, ISO 8601 with the offset."""
    moment = setup.started + datetime.timedelta(seconds=seconds_after)
    sign = "+" if setup.utc_offset_min >= 0 else "-"
    offset = abs(setup.utc_offset_min)
    return moment.strftime("%Y-%m-%dT%H:%M:%S") + f"{sign}{offset // 60:02d}:{offset % 60:02d}"


def room_changes(setup, room, levels):
    """**Each microphone recorded in both silences**, in points.csv's order: (position, the
    silence's level, the silence after's), each less the position's offset, unrounded, as the
    board compares them."""
    changes = []
    for position in POSITIONS:
        if position not in room or position not in levels:
            continue
        offset = setup.offsets_db.get(position, 0.0)
        changes.append((position, room[position]["level"] - offset, levels[position] - offset))
    return changes


def room_noise_member(setup, room, after_levels):
    """**config.json's `room_noise`**, written last: no listen in the 15 minutes before Start, as
    the fake never listens; each position's level in the silence and in the silence after, less
    its offset, to 0.001 dB, null for one not recorded; and their floor, the energy mean of the
    two, null where either is missing."""
    silence = {}
    silence_after = {}
    floor = {}
    for position in POSITIONS:
        offset = setup.offsets_db.get(position, 0.0)
        before = room[position]["level"] - offset if position in room else None
        after = after_levels[position] - offset if position in after_levels else None
        silence[position] = round(before, 3) if before is not None else None
        silence_after[position] = round(after, 3) if after is not None else None
        if before is not None and after is not None:
            # 10 lg((10^(a/10) + 10^(b/10)) / 2): the two windows' sound taken together.
            mean_power = (10.0 ** (before / 10.0) + 10.0 ** (after / 10.0)) / 2.0
            floor[position] = round(10.0 * math.log10(mean_power), 3)
        else:
            floor[position] = None
    return {"listen_dba": {position: None for position in POSITIONS}, "listen_age_s": None,
            "silence_dba": silence, "silence_after_dba": silence_after, "floor_dba": floor}


#: **The vibration's watch and ceiling at their defaults**, as a firmware with them keeps them: the kept
#: parameters, the thrust rule's floor among them, and the experiment's own `vibration` member.
VIBRATION_LIMITS = {"watch_vibration_percent": 100, "watch_vibration_floor_g": 1, "vibration_limit_g": 11}
VIBRATION_PARAMETERS = {"watch_thrust_floor_g": 0.1, **VIBRATION_LIMITS}
#: **The stops a fake run may have** (`Setup.stopped_by`): each one's value, as the board's `stop`
#: line has it, and its banner's cause, the board's banner.rs's words.
STOPS = {
    "watch_vibration": ("+140.0", "Stopped by the watch: vibration y rose 140 % in 0.5 s at {rpm} RPM"),
    "vibration_high": ("y:11.42:11:{speed}",
                       "Stopped by the vibration ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, "
                       "at {rpm} RPM"),
}


def stopped_window(setup, windows):
    """**The dwell a stop of `Setup.stopped_by` came in**: the first sweep's last up dwell, its first
    attempt's; None without a stop."""
    if setup.stopped_by is None:
        return None
    found = None
    for window in windows:
        if window.kind == "dwell" and window.sweep == 1 and window.leg == "up" and (window.attempt or 1) == 1:
            found = window
    return found


def stop_moment(window):
    """When the stop came: the dwell's middle."""
    return (window.start_us + window.end_us) // 2


def stop_value_and_banner(setup, window):
    """**The stop's value and its banner**, as the board's `stop` line and `event kind=stopped` give
    them: the speed the dwell's target, the motor at it."""
    value, cause = STOPS[setup.stopped_by]
    rpm = f"{window.target_rpm:,}"
    banner = (cause.format(rpm=rpm) + f", sweep {window.sweep}, up leg, point {window.index}. Unplug the charger to "
              "inspect the propeller.")
    return value.format(speed=window.target_rpm), banner


def stop_records(setup, windows):
    """**config.json's `stops`**: none, or the one `Setup.stopped_by` asks for, its inspection
    confirmed a minute later, as Retry's would be."""
    window = stopped_window(setup, windows)
    if window is None:
        return []
    value, _ = stop_value_and_banner(setup, window)
    time_us = stop_moment(window)
    return [{"time_us": time_us, "reason": setup.stopped_by, "value": value, "sweep": window.sweep, "attempt": 1,
             "leg": window.leg, "point": window.index, "inspected_us": time_us + 60_000_000}]


def config_json(setup, identifier, windows, parameters, up, down, room_noise=None):
    """**The experiment's config.json**: the device's keys with the values it ran with, then the
    experiment's own (protocol.md, "config.json"; the crate's json.rs). With the silence after,
    `progress.silence_after_kept` and `room_noise` too; without, as a firmware before it wrote."""
    calibrated = setup.cell and setup.calibrated
    duration_s = (windows[-1].end_us - setup.start_us) / 1e6
    epoch = setup.started - datetime.timedelta(minutes=setup.utc_offset_min)
    unix_ms = int((epoch - datetime.datetime(1970, 1, 1)).total_seconds() * 1000)
    propeller = None
    if setup.kind == "propeller":
        propeller = {"id": setup.name, "diameter_mm": setup.diameter_mm, "blades": BLADES, "mass_g": setup.mass_g,
                     "material": "PLA",
                     "layer_strength_mpa": None, "density_g_cm3": None, "weighed_mass_g": 3.021,
                     "strength_limit_rpm": 14853.07}
    progress = {"silence_kept": "yes"}
    if setup.closing_silence:
        progress["silence_after_kept"] = "yes"
    progress.update({"sweeps_done": setup.sweeps, "sweep": setup.sweeps, "attempt": 1,
                     "recordings": sum(1 for window in windows if window.records())})
    config = {
        "parameters": {
            "pole_pairs": parameters["pole_pairs"], "shunt_milliohm": parameters["shunt_milliohm"],
            "throttle_margin": 1.2, "kp": 0.05, "ki": 0.5, "ramp_up_rpm_per_s": 2000,
            "ramp_down_rpm_per_s": 1000, "arm_ms": 1500, "dshot_rate": 600, "dshot_frames_per_s": 1000,
            "cell_rating_g": 100, "counts_per_gram": parameters["counts_per_gram"] if calibrated else None,
            "empty_counts": 100000 if calibrated else None, "moving_mass_g": 25 if calibrated else None,
            "range_percent": 90, "force_limit_percent": 110, "power_soft_percent": 75, "power_hard_limit_w": 40,
            "heartbeat_usb_ms": 1000, "heartbeat_wifi_ms": 3000,
            "telemetry_period_ms": parameters["telemetry_period_ms"], "status_period_ms": 500,
            "kv": 2900, "kv_source": "nominal", "dwell_s": setup.dwell_s, "microphones": ",".join(setup.microphones),
            "watch_thrust_percent": 15, "watch_power_percent": 12, "watch_power_floor_w": 1, "watch_sound_db": 10, "watch_sound_ms": 200,
            "watch_speed_percent": 5, "watch_speed_ms": 50,
            **(VIBRATION_PARAMETERS if setup.vibration_limits else {}),
        },
        "microphone_buses": {"top": 1, "plane": 0, "bottom": 2},
        "charger_current_ma": {"5": 3000, "9": 3000, "12": 3000, "15": 3000, "20": 3000},
        "calibration": {
            "date": "2026-12-01", "known_mass_g": 50, "room_pressure_offset_pa": 0,
            # Written 0, a whole number, as the fake always has, unless one is set.
            "room_temperature_offset_c": setup.room_temperature_offset_c if setup.room_temperature_offset_c else 0,
            **corrected_offsets(setup),
            # protocol.md gives the offsets a home in `calibration` but no member's name: this
            # one is the fake's, and the analyzer looks for it among others.
            "microphone_offsets_db": dict(setup.offsets_db),
        },
        "motor": {"lowest_steady_rpm": 1800, "runs_at_5_v": "yes", "resistance_ohm": 0.21},
        "esc": {"firmware": "AM32 2.18", "settings": {"motor_poles": 14}},
        "stand": {"modes_hz": [42.5, 118, 260], "modes_date": "2026-12-02", "wake_radius_mm": 15,
                  "wake_height_mm": setup.wake_height_mm, "vibration_axes": "-x,y,-z"},
        "kind": setup.kind,
        "id": identifier,
        "name": setup.name,
        "state": "done",
        "dry_run": "yes" if setup.dry_run else "no",
        "firmware": FIRMWARE,
        "description": "a synthetic experiment, \"fake\", made by tools/fake_experiment.py",
        "room_temperature_c": start_room_temperature_c(setup),
        **room_temperature_from(setup),
        "started": iso_time(setup, 0),
        "finished": iso_time(setup, duration_s),
        "clock": {"set_time_us": START_US, "unix_ms": unix_ms, "utc_offset_min": setup.utc_offset_min, "by": "browser1"},
        "supply": supply_member(setup),
        "propeller": propeller,
        "sweep": {"start_rpm": setup.start_rpm, "top_rpm": setup.top_rpm, "step_up_rpm": setup.step_up_rpm,
                  "step_down_rpm": setup.step_down_rpm, "down_offset_rpm": setup.down_offset_rpm,
                  "dwell_s": setup.dwell_s, "sweeps": setup.sweeps,
                  "top_turn_zero": "yes" if setup.top_turn_zero else "no",
                  "speed_cap_rpm": round(setup.top_rpm * 1.03, 2),
                  "points_from": None, "up_points": len(up), "down_points": len(down)},
        **({"vibration": dict(VIBRATION_LIMITS)} if setup.vibration_limits else {}),
        "base": setup.base,
        "progress": progress,
        "stops": stop_records(setup, windows),
        "wake_sensor": "SDP810-500Pa" if setup.wake else None,
        "wake_scale": 60 if setup.wake else None,
        "vibration_sensor": {"who_am_i": "0x05", "revision_id": "0x7c"} if setup.vibration else None,
        "vibration_scale": VIBRATION_COUNTS_PER_G if setup.vibration else None,
        "room_sensors": list(setup.room_sensors),
        "microphones": list(setup.microphones),
    }
    if room_noise is not None:
        # Last, after `microphones`, as the crate's json.rs writes it.
        config["room_noise"] = room_noise
    return config


def writes_corrected(setup):
    """**Whether the folder is firmware 0.5's**, with each part made the room's: only with the parts'
    own too, as no firmware wrote the first without the second."""
    return setup.sensor_columns and setup.corrected_columns


def corrected_offsets(setup):
    """**config.json's BMP280's and AHT20's temperature offsets**, as firmware 0.5's template writes
    them after the SHT45's, each a whole 0 unless one is set; none before firmware 0.5. A dict that
    `**` spreads into `calibration` in its place, so that the keys keep the board's order."""
    if not writes_corrected(setup):
        return {}
    return {"bmp280_temperature_offset_c": setup.bmp280_temperature_offset_c or 0,
            "aht20_temperature_offset_c": setup.aht20_temperature_offset_c or 0}


def start_part(setup):
    """**The part the room's temperature at Start came from**, as firmware 0.5 takes it: the SHT45
    while it answered then, in the first window too ([`sht45_answers`]), else the BMP280, else the
    temperature typed at setup, "typed"."""
    if sht45_answers(setup, 0):
        return "SHT45"
    if "BMP280" in setup.room_sensors:
        return "BMP280"
    return "typed"


def room_temperature_from(setup):
    """**config.json's `room_temperature_from`**, after `room_temperature_c`, as firmware 0.5 writes
    it ([`start_part`]); none before firmware 0.5."""
    if not writes_corrected(setup):
        return {}
    return {"room_temperature_from": start_part(setup)}


def start_room_temperature_c(setup):
    """**config.json's `room_temperature_c`**: 21.5 °C, the SHT45's made the room's at Start, as the
    fake has always written it, or the typed one; from firmware 0.5 on, with the SHT45 silent at
    Start and the BMP280 answering, the BMP280's made the room's in the first window, to 0.01, as
    the board takes it then."""
    if writes_corrected(setup) and start_part(setup) == "BMP280":
        return round(bmp280_room_c(setup, 0), 2)
    return 21.5


def supply_member(setup):
    """**config.json's `supply`**: the fake's 9 V as it has always written it, or, with
    `Setup.supply_v`, that voltage 14 mV low at Start and 21 mV low at the end, its setting the
    nearest whole volt."""
    if setup.supply_v is None:
        return {"voltage_mv": 8986, "setting_v": 9, "start_mv": 8986, "end_mv": 8979}
    kept_mv = round(setup.supply_v * 1000) - 14
    return {"voltage_mv": kept_mv, "setting_v": round(setup.supply_v), "start_mv": kept_mv, "end_mv": kept_mv - 7}


def readme_text(identifier, dry_run, health=False):
    """README.txt: a dry run's first line, then the layout, after the crate's files.rs; health.csv
    listed when the folder has it."""
    lines = []
    if dry_run:
        lines.append("DRY RUN: the motor was never driven; speeds are simulated, every other reading is real")
    lines.append(f"propeller_prober experiment {identifier}, format version 1")
    lines.append("")
    lines.append("This folder is one experiment of the propeller_prober test stand: a propeller, or the motor")
    lines.append("alone in a baseline, measured at each point of its sweeps. Times are microseconds since the")
    lines.append("board's boot, which config.json's clock dates. doc/protocol.md specifies every file.")
    lines.append("")
    lines.append("Files")
    for name, meaning in (("README.txt", "this file"), ("config.json", "the device's keys and the experiment's own"),
                          ("telemetry.csv", "every telemetry line"),
                          ("points.csv", "one row per dwell, per zero and for each silence: the board's means and "
                                         "levels"),
                          ("index.csv", "one row per recorded file, added once the file is whole"),
                          ("events.csv", "commands with their clients, replies, stops, warnings, events and notes"),
                          ("health.csv", "the board's health once a second: its load, its free memory and the chip's "
                                         "temperature"),
                          ("audio/", "one WAV file per dwell and microphone, and each silence's"),
                          ("vibration/", "one WAV file per dwell, and each silence's; none without the vibration "
                                         "sensor")):
        if name == "health.csv" and not health:
            continue
        lines.append(f"  {name:<14}{meaning}")
    return "\n".join(lines) + "\n"


#: **health.csv's columns** (the crate's record.rs, `HealthRow::COLUMNS`), as a firmware before 0.7,
#: which ran one core, wrote them: without each core's load, the last two from 0.7 on, which
#: tools/test_health.py appends for a two-core file.
HEALTH_COLUMNS = ("time_us", "cpu_percent", "internal_free_kb", "internal_min_kb", "psram_free_kb", "chip_c")
#: The board reads its health on its own second, this far after Start's microsecond.
HEALTH_PHASE_US = 400_000
#: The fake board's PSRAM free, in KB: its buffers are taken at boot, so it stays level.
HEALTH_PSRAM_FREE_KB = 18_214


def health_rows(setup, windows):
    """**health.csv's rows**: one a second from Start, on the board's own second, to the run's
    `done`, each the board's health as plausible values from the time alone: the load about 21 %,
    14 more inside a recording and 6 more in the 1.5 s after it, the save, with a ripple; the
    internal RAM from 55 KB, a KB less a minute, 6 KB less in a save, its low-water mark since boot
    50 KB until it falls under that, so that a run dips under the report's 48 KB; the PSRAM level; the chip from 41 °C towards 47, 0.8 more in a
    recording. Printed as the crate prints them: the load and the temperature to 0.1, the KB
    whole."""
    recording = [(window.start_us, window.end_us) for window in windows if window.records()]
    end_us = windows[-1].end_us + 100_000
    rows = []
    least_kb = 50
    second = 0
    time_us = setup.start_us + HEALTH_PHASE_US
    while time_us <= end_us:
        inside = any(start <= time_us < end for start, end in recording)
        saving = any(end <= time_us < end + 1_500_000 for _, end in recording)
        cpu = 21.0 + 1.5 * math.sin(0.7 * second) + (14.0 if inside else 0.0) + (6.0 if saving else 0.0)
        free_kb = 55 - second // 60 - (6 if saving else 0)
        least_kb = min(least_kb, free_kb - 2)
        chip = 41.0 + 6.0 * (1.0 - math.exp(-second / 200.0)) + (0.8 if inside else 0.0)
        rows.append([str(time_us), f"{cpu:.1f}", str(free_kb), str(least_kb), str(HEALTH_PSRAM_FREE_KB),
                     f"{chip:.1f}"])
        second += 1
        time_us += 1_000_000
    return rows


TELEMETRY_KEYS = ("sequence", "time_us", "state", "target_rpm", "set_point_rpm", "throttle", "good_replies",
                  "bad_replies", "electrical_rpm", "cell_time_us", "cell_raw", "ina226_time_us", "ina226_bus_raw",
                  "ina226_shunt_raw", "esc_time_us", "esc_temperature_c", "esc_voltage_mv", "esc_current_ma",
                  "wake_pa", "vibration_mg", "recording", "flags")

POINTS_COLUMNS = ("sweep", "leg", "index", "kind", "target_rpm", "start_us", "end_us", "samples", "flags",
                  "thrust_g", "cell_mean", "cell_deviation", "rpm", "supply_v", "current_a", "power_w",
                  "power_less_idle_w", "sound_top_dba", "sound_plane_dba", "sound_bottom_dba", "wake_pa",
                  "wake_deviation_pa", "vibration_x_mg", "vibration_y_mg", "vibration_z_mg", "vibration_rate_hz",
                  "vibration_lost", "room_pressure_pa", "room_temperature_c", "room_humidity_percent",
                  "esc_temperature_c", "watch_thrust", "watch_power", "watch_sound", "watch_speed")

#: **Each room sensor's own reading**, appended after the watch's by firmware 0.4 (the crate's
#: record.rs): the SHT45's temperature and humidity, the BMP280's own temperature, the AHT20's.
ROOM_SENSOR_COLUMNS = ("sht45_temperature_c", "sht45_humidity_percent", "bmp280_temperature_c",
                       "aht20_temperature_c", "aht20_humidity_percent")
#: **Each room sensor's reading made the room's**, appended after the parts' own by firmware 0.5.
ROOM_CORRECTED_COLUMNS = ("sht45_room_temperature_c", "sht45_room_humidity_percent", "bmp280_room_temperature_c",
                          "aht20_room_temperature_c", "aht20_room_humidity_percent")

INDEX_COLUMNS = ("file", "sweep", "leg", "point", "microphone", "target_rpm", "rpm", "start_us", "end_us")


def with_attempt(columns, setup):
    """The crate's `attempt` column after `sweep`, when asked for."""
    if not setup.attempt_column:
        return list(columns)
    listed = list(columns)
    listed.insert(listed.index("sweep") + 1, "attempt")
    return listed


def telemetry_rows(setup, windows, streams):
    """**telemetry.csv**: a line every 50 ms, each carrying the newest HX711 sample, INA226 result
    and ESC packet since the line before, with the time each was ready, empty in the lines after."""
    line_times = streams["line"]["time"]
    carried = {}
    for name in ("cell", "ina226", "esc"):
        # The first line at or after a sample's time carries it.
        carried[name] = dict(zip(numpy.searchsorted(line_times, streams[name]["time"], side="left").tolist(),
                                 range(len(streams[name]["time"]))))
    top_window = None
    dwells = [window for window in windows if window.kind == "dwell"]
    if dwells:
        top_window = max(dwells, key=lambda window: window.target_rpm)
    rows = []
    armed_us = streams["armed_us"]
    disarmed_us = streams["disarmed_us"]
    for number, time_us in enumerate(line_times.tolist()):
        window = nearest_window(windows, time_us)
        armed = armed_us <= time_us < disarmed_us
        running = window.kind == "dwell" and armed and not setup.dry_run
        state = "idle" if not armed else ("run" if running else "armed")
        target = window.target_rpm if running else None
        throttle = round(window.target_rpm * 0.084) if running else 0
        good = int(streams["line"]["good"][number])
        electrical = int(streams["line"]["electrical_rpm"][number]) if good > 0 else None
        cell_sample = carried["cell"].get(number)
        ina226_result = carried["ina226"].get(number)
        esc_packet = carried["esc"].get(number) if setup.esc_telemetry else None
        recording = None
        for candidate in windows:
            if candidate.records() and candidate.start_us <= time_us < candidate.end_us:
                recording = candidate.recording
        flags = []
        if streams["flags"][number] == "throttle_limited":
            flags.append("throttle_limited")
        if window.kind == "dwell" and window.start_us <= time_us <= window.end_us:
            flags.append("watch_armed")
        # The board counts a telemetry record every period from boot, so `sequence` is the
        # period's number since boot: a boot starts it again.
        row = [time_us // LINE_PERIOD_US, time_us, state, target_text(target), target_text(target), throttle, good, 0,
               "" if electrical is None else electrical]
        if cell_sample is not None and setup.cell:
            row += [int(streams["cell"]["time"][cell_sample]), int(streams["cell"]["raw"][cell_sample])]
        else:
            row += ["", ""]
        if ina226_result is not None:
            row += [int(streams["ina226"]["time"][ina226_result]), int(streams["ina226"]["bus"][ina226_result]),
                    int(streams["ina226"]["shunt"][ina226_result])]
        else:
            row += ["", "", ""]
        if esc_packet is not None:
            # The packet's temperature alone: the board leaves the ESC's voltage and current empty,
            # as they are no measurements (protocol.md, "The ESC's speed and packet").
            row += [int(streams["esc"]["time"][esc_packet]), int(streams["esc"]["temperature"][esc_packet]), "", ""]
        else:
            row += ["", "", "", ""]
        row.append(decimals(float(streams["line"]["wake"][number]), 3) if setup.wake else "")
        row.append(decimals(9.6 * ((window.target_rpm or 0) / 8000.0) ** 2, 1) if setup.vibration else "")
        row.append("" if recording is None else recording)
        row.append(",".join(flags))
        rows.append(row)
    return rows


def mark_flags(windows, streams):
    """`throttle_limited` on the lines around the top point, as a throttle at its ceiling there."""
    line_times = streams["line"]["time"]
    flags = [""] * len(line_times)
    dwells = [window for window in windows if window.kind == "dwell"]
    if dwells:
        top = max(dwells, key=lambda window: window.target_rpm)
        for number, time_us in enumerate(line_times.tolist()):
            if top.start_us - 1_000_000 <= time_us <= top.end_us + 500_000:
                flags[number] = "throttle_limited"
    streams["flags"] = flags


def room_warning_words(changes):
    """**The `room_changed` warning's text**, as the crate words it: one part per microphone
    changed by more than 3 dB, its levels to 0.1 dB. None when no microphone changed."""
    parts = []
    for position, before, after in changes:
        change = after - before
        if abs(change) <= ROOM_CHANGE_DB:
            continue
        direction = "louder" if change > 0 else "quieter"
        parts.append(f"the {position} microphone {abs(change):.1f} dB {direction}, {before:.1f} to {after:.1f} dB(A)")
    if not parts:
        return None
    return ("the room changed between the silence and the silence after: " + ", ".join(parts)
            + "; equipment started or stopped nearby? The room's floor, their energy mean, held at neither end")


def events_rows(setup, windows, identifier, changes=()):
    """**events.csv**: the commands and lines an experiment's events tap would keep, a few of each;
    the `room_changed` warning when `changes` says the room changed."""
    start_us = setup.start_us
    rows = [[start_us - 400_000, "browser1", "command", f"experiment set name={setup.name} dwell_s={setup.dwell_s}"],
            [start_us - 390_000, "browser1", "reply", f"ok experiment set name={setup.name} dwell_s={setup.dwell_s}"],
            [start_us - 200_000, "browser1", "command", "experiment start"]]
    # The setup check's warnings, replies to the command, before its `ok`.
    for number, (code, text) in enumerate(setup.check_warnings):
        rows.append([start_us - 199_000 + number, "browser1", "reply",
                     f"check level=warning code={code} text={text}"])
    rows += [[start_us, "", "event", f"event time_us={start_us} kind=start text={identifier}"],
             [start_us + 10, "browser1", "reply", f"ok experiment start id={identifier}"]]
    # The operator's notes as typed, after the start; each reply after its note.
    for number, text in enumerate(setup.notes):
        rows.append([start_us + 100 + 20 * number, "browser1", "note", f"experiment note text={text}"])
        rows.append([start_us + 110 + 20 * number, "browser1", "reply", "ok experiment note"])
    if setup.silence:
        rows.append([windows[0].start_us, "", "event",
                     f"event time_us={windows[0].start_us} kind=silence text=the silence, {setup.dwell_s} s"])
    for window in windows:
        if window.kind == "dwell":
            time_us = window.start_us - 1_000_000
            rows.append([time_us, "", "event", f"event time_us={time_us} kind=point text=sweep {window.sweep}, "
                                               f"{window.leg} leg, point {window.index}, {window.target_rpm} RPM"])
        if window.kind == "silence_after":
            rows.append([window.start_us, "", "event", f"event time_us={window.start_us} kind=silence text=the "
                                                       f"silence after the sweeps, {setup.dwell_s} s"])
            words = room_warning_words(changes)
            if words is not None:
                # In the pass that keeps the silence after's row, its window ended.
                warning_us = window.end_us + 50_000
                rows.append([warning_us, "", "warning", f"warning time_us={warning_us} code=room_changed text={words}"])
    # A note and a slow write early in the run; a boot that records only the silence after has
    # no such moments.
    if len(windows) > 3:
        note_us = windows[2].end_us + 100_000
        rows.append([note_us, "browser1", "note", "experiment note text=door shut, fan off, \"quiet\" room"])
        warning_us = windows[3].end_us + 200_000
        rows.append([warning_us, "", "warning",
                     f"warning time_us={warning_us} code=card_slow text=a write took 612 ms"])
    stopped = stopped_window(setup, windows)
    if stopped is not None:
        value, banner = stop_value_and_banner(setup, stopped)
        stop_us = stop_moment(stopped)
        rows.append([stop_us, "", "stop", f"stop time_us={stop_us} reason={setup.stopped_by} value={value}"])
        rows.append([stop_us + 1_000, "", "event", f"event time_us={stop_us + 1_000} kind=stopped text={banner}"])
    done_us = windows[-1].end_us + 100_000
    rows.append([done_us, "", "event", f"event time_us={done_us} kind=done text={identifier}"])
    # The tap appends rows as the lines go out: in time order.
    rows.sort(key=lambda row: row[0])
    return rows


def make_experiment(parent, setup=None, room=None):
    """**Write one experiment's folder under `parent`** and say what it holds. `parent/<id>/` must
    not exist yet. `room` is the silence's sound from an earlier boot (`Made.room`), for a run
    resumed after it, which compares its silence after with that silence as the board compares
    with config.json's levels read back."""
    if setup is None:
        setup = Setup()
    # A copy: this run's silence fills it, never the caller's.
    room = dict(room) if room else {}
    identifier = experiment_id(setup)
    folder = os.path.join(parent, identifier)
    os.makedirs(os.path.join(folder, "audio"))
    if setup.vibration:
        os.makedirs(os.path.join(folder, "vibration"))
    generator = numpy.random.default_rng(setup.seed)
    parameters = {"pole_pairs": POLE_PAIRS, "shunt_milliohm": 10, "telemetry_period_ms": 50,
                  "counts_per_gram": 412.5 if setup.cell and setup.calibrated else None}
    windows = plan_windows(setup)
    choose_values(setup, windows)
    streams = build_streams(setup, windows)
    mark_flags(windows, streams)
    up, down = leg_points(setup)

    points = [with_attempt(POINTS_COLUMNS, setup) + (list(ROOM_SENSOR_COLUMNS) if setup.sensor_columns else [])
              + (list(ROOM_CORRECTED_COLUMNS) if writes_corrected(setup) else [])
              + ([WATCH_VIBRATION_COLUMN] if watch_vibration_column(setup) else [])]
    index = [with_attempt(INDEX_COLUMNS, setup)]
    expected_means = {}
    expected_levels = {}
    files = []
    last_zero = None
    sweep_zero_means = []
    counter = 1000
    # The silence after's levels, and the room's comparison, once it is recorded.
    after_levels = {}
    changes = []
    # The dwell a stop of `Setup.stopped_by` came in, if any: its row is flagged `aborted`.
    stopped = stopped_window(setup, windows)
    for window_number, window in enumerate(windows):
        means = board_means(setup, window, streams, last_zero, parameters)
        flags = []
        if means.pop("throttle_limited"):
            flags.append("throttle_limited")
        # zero_drift: the sweep's zeros more than 0.1 g apart flag the zero after.
        if window.kind.startswith("zero") and means["cell_mean"] is not None:
            if window.kind == "zero_before":
                sweep_zero_means = [means["cell_mean"]]
            else:
                sweep_zero_means.append(means["cell_mean"])
            counts_per_gram = parameters["counts_per_gram"]
            if window.kind == "zero_after" and counts_per_gram:
                if (max(sweep_zero_means) - min(sweep_zero_means)) / abs(counts_per_gram) > 0.1:
                    flags.append("zero_drift")
                sweep_zero_means = [means["cell_mean"]]
        # The recordings: each position's file and level; the vibration's.
        levels = {}
        vibration = None
        if window.records():
            # Attempt k + 1 is retry k, after the sweep (the crate's files.rs, decision D3); each
            # silence is named by its kind, so the silence after never takes the silence's names.
            retry = f"_retry{window.attempt - 1}" if window.attempt and window.attempt > 1 else ""
            stem = (window.kind if window.kind in ("silence", "silence_after")
                    else f"sweep{window.sweep}{retry}_{window.leg}_{window.index:02d}")
            for position in setup.microphones:
                samples, level = recording_signal(setup, window, position, generator, room)
                name = f"audio/{stem}_{position}.wav"
                write_audio(on_disk(folder, name), samples)
                files.append(name)
                levels[position] = level
                expected_levels[(window.label(), position)] = level
                index.append(index_row(setup, window, name, position, means["rpm"]))
            if setup.vibration:
                axes, counts, vibration = vibration_recording(setup, window, generator, counter)
                counter = int(counts[-1])
                name = f"vibration/{stem}.wav"
                write_vibration(on_disk(folder, name), axes, counts, VIBRATION_RATE_HZ)
                files.append(name)
                index.append(index_row(setup, window, name, "vibration", means["rpm"]))
        if window.kind == "silence_after":
            # The board compares its unrounded levels, less the offsets, with the silence's.
            after_levels = levels
            changes = room_changes(setup, room, levels)
            if any(abs(after - before) > ROOM_CHANGE_DB for _, before, after in changes):
                flags.append("room_changed")
        if window.kind == "dwell":
            flags += extra_flags(setup, window)
            if window is stopped and "aborted" not in flags:
                flags.append("aborted")
        if setup.dry_run:
            flags.append("dry_run")
        # The flags in the crate's order: unsettled first, room_changed before dry_run. The key is
        # each word's place in FLAG_ORDER, a word not in it last; sort keeps equal keys as they came.
        flags.sort(key=lambda word: FLAG_ORDER.index(word) if word in FLAG_ORDER else len(FLAG_ORDER))
        means["levels"] = levels
        means["vibration"] = vibration
        means["flags"] = flags
        expected_means[window.label()] = means
        if window.kind.startswith("zero"):
            last_zero = {"cell_mean": means["cell_mean"], "current_a": means["current_a"], "wake_pa": means["wake_pa"]}
    if setup.zero_rule == "line":
        reckon_from_the_zero_line(windows, expected_means, parameters)
    for window_number, window in written_order(setup, windows):
        points.append(points_row(setup, window, expected_means[window.label()], window_number,
                                 stopped_here=window is stopped))

    # Every text file in UTF-8, of which the board's plain ASCII is a part, with LF line ends:
    # `newline=""` hands csv_text's ends on untouched, `newline="\n"` keeps Windows from turning
    # each "\n" into "\r\n", so that no system changes the encoding or the line ends.
    with open(os.path.join(folder, "points.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text(points))
    with open(os.path.join(folder, "index.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text(index))
    with open(os.path.join(folder, "telemetry.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text([list(TELEMETRY_KEYS)] + telemetry_rows(setup, windows, streams)))
    with open(os.path.join(folder, "events.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text([["time_us", "client", "kind", "text"]] + events_rows(setup, windows, identifier, changes)))
    if setup.health:
        with open(os.path.join(folder, "health.csv"), "w", newline="", encoding="utf-8") as file:
            file.write(csv_text([list(HEALTH_COLUMNS)] + health_rows(setup, windows)))
        files.append("health.csv")
    room_noise = room_noise_member(setup, room, after_levels) if setup.closing_silence else None
    with open(os.path.join(folder, "config.json"), "w", newline="\n", encoding="utf-8") as file:
        json.dump(config_json(setup, identifier, windows, parameters, up, down, room_noise), file, indent=2)
        file.write("\n")
    with open(os.path.join(folder, "README.txt"), "w", newline="\n", encoding="utf-8") as file:
        file.write(readme_text(identifier, setup.dry_run, setup.health))
    files += ["README.txt", "config.json", "events.csv", "index.csv", "points.csv", "telemetry.csv"]
    return Made(id=identifier, folder=folder, setup=setup, windows=windows, means=expected_means,
                levels=expected_levels, files=sorted(files), boots=[0] * len(windows), room=room)


def extra_flags(setup, window):
    """**The words `Setup.flags` gives a dwell's row**: none for a dwell it does not name; a word
    outside `EXTRA_FLAGS` is a mistake in the test, said at once."""
    words = setup.flags.get((window.sweep, window.leg, window.index), ())
    if isinstance(words, str):
        words = (words,)
    for word in words:
        if word not in EXTRA_FLAGS:
            raise ValueError(f"Setup.flags gives {word!r}, which is not one of {', '.join(EXTRA_FLAGS)}")
    return list(words)


def read_rows(path):
    """A CSV file's rows, its header first."""
    with open(path, newline="", encoding="utf-8") as file:
        return list(csv.reader(file))


def make_reset_experiment(parent, setup, completed, retry_us, lose_closing_lines=False):
    """**An experiment a reset cut and Retry by id resumed**, as the engine's design has it. Boot 1
    runs `completed` windows, and the board resets during the next: the lines and events since the
    last flush, a second after the last window ended, are lost, and with `lose_closing_lines` the
    reset falls between that window's points.csv row and its lines, so its closing lines are lost
    too. At boot the recovery writes the `boot` row and `event kind=interrupted`; `retry_us` into
    boot 2, Retry by id runs the interrupted sweep again from a zero before of its own as its next
    attempt, then the sweeps after it, every time boot 2's own uptime. A reset in the silence after
    has every sweep run: boot 2 records the silence after alone, the ESC never armed, and compares
    it with boot 1's silence. Each boot's means and levels are known as `make_experiment` knows
    them; `Made.boots` says each window's boot."""
    setup = dataclasses.replace(setup, attempt_column=True)
    work = os.path.join(parent, ".boots")
    first = make_experiment(os.path.join(work, "1"), setup)
    interrupted = first.windows[completed]
    if interrupted.kind == "silence_after":
        # Every sweep ran: the sequence keeps the last sweep's place, and records the silence after.
        attempt = first.windows[completed - 1].attempt or 1
        retry_words = "the silence after, as none was kept"
        resumed = dataclasses.replace(setup, start_us=retry_us, silence=False, first_sweep=setup.sweeps + 1,
                                      first_attempt=1, seed=setup.seed + 7)
    else:
        sweep = interrupted.sweep or 1
        attempt = (interrupted.attempt or 1) + 1
        retry_words = f"sweep {sweep} of {setup.sweeps}, attempt {attempt}"
        resumed = dataclasses.replace(setup, start_us=retry_us, silence=False, first_sweep=sweep,
                                      first_attempt=attempt, seed=setup.seed + 7)
    # Boot 2 compares its silence after with boot 1's silence, as the board does with config.json's.
    second = make_experiment(os.path.join(work, "2"), resumed, room=first.room)
    kept = first.windows[:completed]
    last = kept[-1]
    flushed_us = last.end_us - 10_000 if lose_closing_lines else last.end_us + 1_000_000
    folder = os.path.join(parent, first.id)
    shutil.copytree(first.folder, folder)

    # telemetry.csv: boot 1's lines to the last flush, then boot 2's, as the files were appended.
    lines = read_rows(os.path.join(first.folder, "telemetry.csv"))
    time = lines[0].index("time_us")
    kept_lines = [line for line in lines[1:] if int(line[time]) <= flushed_us]
    with open(os.path.join(folder, "telemetry.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text([lines[0]] + kept_lines + read_rows(os.path.join(second.folder, "telemetry.csv"))[1:]))
    # points.csv and index.csv: boot 1's rows of the windows it finished, then boot 2's.
    windows_kept = {(window.start_us, window.end_us) for window in kept}
    for name in ("points.csv", "index.csv"):
        rows = read_rows(os.path.join(first.folder, name))
        start, end = rows[0].index("start_us"), rows[0].index("end_us")
        rows = [rows[0]] + [row for row in rows[1:] if (int(row[start]), int(row[end])) in windows_kept]
        with open(os.path.join(folder, name), "w", newline="", encoding="utf-8") as file:
            file.write(csv_text(rows + read_rows(os.path.join(second.folder, name))[1:]))
    # The recordings: boot 1's of the windows it finished, then boot 2's, a retry's names its own.
    index = read_rows(os.path.join(folder, "index.csv"))
    listed = {row[0] for row in index[1:]}
    for name in first.files:
        if name.endswith(".wav") and name not in listed:
            os.remove(on_disk(folder, name))
    for name in second.files:
        if name.endswith(".wav"):
            os.makedirs(os.path.dirname(on_disk(folder, name)), exist_ok=True)
            shutil.copy(on_disk(second.folder, name), on_disk(folder, name))
    # health.csv: boot 1's rows to the last flush, then boot 2's from the retry, as the journal
    # appended them; none for a setup without it.
    if setup.health:
        rows = read_rows(os.path.join(first.folder, "health.csv"))
        kept_rows = [row for row in rows[1:] if int(row[0]) <= flushed_us]
        with open(os.path.join(folder, "health.csv"), "w", newline="", encoding="utf-8") as file:
            file.write(csv_text([rows[0]] + kept_rows + read_rows(os.path.join(second.folder, "health.csv"))[1:]))
    # events.csv: boot 1's to the flush; the recovery's rows at boot 2; the retry; boot 2's run.
    events = read_rows(os.path.join(first.folder, "events.csv"))
    boot_1 = [row for row in events[1:] if int(row[0]) <= flushed_us]
    recovery = [[1_200_000, "", "boot", f"boot protocol=1 firmware={FIRMWARE} reset_reason=brownout"],
                [1_300_000, "", "event", f"event time_us=1300000 kind=interrupted text={first.id}"],
                [retry_us - 100_000, "browser1", "command", f"experiment retry id={first.id} inspected=yes"],
                [retry_us, "", "event", f"event time_us={retry_us} kind=retry text={retry_words}, after a reset"]]
    # Boot 2's own run, without the commands and the start event of a Start it never had.
    boot_2 = [row for row in read_rows(os.path.join(second.folder, "events.csv"))[1:]
              if int(row[0]) >= retry_us and "kind=start" not in row[3] and row[2] not in ("command", "reply")]
    with open(os.path.join(folder, "events.csv"), "w", newline="", encoding="utf-8") as file:
        file.write(csv_text([events[0]] + boot_1 + recovery + boot_2))
    # config.json, as the run left it at its end: boot 1's, with boot 2's end, progress and room.
    with open(os.path.join(first.folder, "config.json"), encoding="utf-8") as file:
        config = json.load(file)
    with open(os.path.join(second.folder, "config.json"), encoding="utf-8") as file:
        second_config = json.load(file)
    config["finished"] = second_config["finished"]
    progress = {"silence_kept": "yes"}
    if setup.closing_silence:
        progress["silence_after_kept"] = "yes"
    progress.update({"sweeps_done": setup.sweeps, "sweep": setup.sweeps, "attempt": attempt,
                     "recordings": sum(1 for window in kept + second.windows if window.records())})
    config["progress"] = progress
    if "room_noise" in second_config:
        # Boot 2 compared its silence after with boot 1's silence, which its room_noise holds.
        config["room_noise"] = second_config["room_noise"]
    with open(os.path.join(folder, "config.json"), "w", newline="\n", encoding="utf-8") as file:
        json.dump(config, file, indent=2)
        file.write("\n")
    shutil.rmtree(work)

    labels = [window.label() for window in kept]
    means = {label: first.means[label] for label in labels}
    means.update(second.means)
    levels = {key: value for key, value in first.levels.items() if key[0] in labels}
    levels.update(second.levels)
    files = []
    for walked, _, names in os.walk(folder):
        files += [os.path.relpath(os.path.join(walked, name), folder).replace(os.sep, "/") for name in names]
    return Made(id=first.id, folder=folder, setup=setup, windows=kept + second.windows, means=means, levels=levels,
                files=sorted(files), boots=[0] * len(kept) + [1] * len(second.windows), room=first.room)


def written_order(setup, windows):
    """**The order points.csv's rows are written in**, (number, window) pairs: each window's as it
    ends (decision D2); or, for a board holding each leg's rows until the zero closing it
    (`zero_first`), that zero's row first, then the leg's held rows."""
    numbered = list(enumerate(windows))
    if not setup.zero_first:
        return numbered
    ordered = []
    held = []
    for number, window in numbered:
        if window.kind == "dwell":
            held.append((number, window))
            continue
        ordered.append((number, window))
        ordered.extend(held)
        held = []
    return ordered + held


def reckon_from_the_zero_line(windows, all_means, parameters):
    """**Each dwell from protocol.md's zero line**: its thrust, idle draw and wake reckoned from a
    straight line between the zero before it and the zero after it, at the window's middle, as a
    board holding a leg's rows until its closing zero would print them. A dwell with no zero after
    of its own sweep and attempt keeps the last zero's."""
    zeros = [window for window in windows if window.kind.startswith("zero")]

    def middle(window):
        return (window.start_us + window.end_us) / 2.0

    for window in windows:
        if window.kind != "dwell":
            continue
        before = [zero for zero in zeros if zero.end_us <= window.start_us]
        after = [zero for zero in zeros if zero.start_us >= window.end_us
                 and (zero.sweep, zero.attempt) == (window.sweep, window.attempt)]
        if not before:
            continue
        first = all_means[before[-1].label()]
        second = all_means[after[0].label()] if after else first
        share = (middle(window) - middle(before[-1])) / (middle(after[0]) - middle(before[-1])) if after else 0.0
        means = all_means[window.label()]

        def along(name):
            if first[name] is None or second[name] is None:
                return None
            return first[name] + (second[name] - first[name]) * share

        zero_cell = along("cell_mean")
        if means["cell_mean"] is not None and zero_cell is not None and parameters["counts_per_gram"]:
            means["thrust_g"] = (zero_cell - means["cell_mean"]) / parameters["counts_per_gram"]
        idle_a = along("current_a")
        if means["power_w"] is not None and idle_a is not None:
            means["power_less_idle_w"] = means["power_w"] - means["supply_v"] * idle_a
        zero_wake = along("wake_pa")
        if means["wake_read_pa"] is not None and zero_wake is not None:
            means["wake_pa"] = means["wake_read_pa"] - zero_wake


def index_row(setup, window, name, source, rpm):
    """One index.csv row: the file, its window's point and times."""
    row = [name, window.sweep if window.sweep is not None else ""]
    if setup.attempt_column:
        row.append(window.attempt if window.attempt is not None else "")
    row += [window.leg or "", window.index if window.index is not None else "", source,
            target_text(window.target_rpm), six_significant_digits(rpm), window.start_us, window.end_us]
    return row


#: **points.csv's column of the watch's vibration rule**, appended last by firmware 0.6.
WATCH_VIBRATION_COLUMN = "watch_vibration"


def watch_vibration_column(setup):
    """Whether points.csv has the watch's vibration column: a folder of firmware 0.6 or later, which
    has each part made the room's before it, and the parts' own before those, as no firmware wrote it
    without them ([`writes_corrected`])."""
    return setup.vibration_limits and writes_corrected(setup)


def points_row(setup, window, means, window_number, stopped_here=False):
    """One points.csv row, printed as the board prints it (the crate's record.rs); a dwell the
    vibration rule stopped has its share past 1."""
    levels = means["levels"]
    vibration = means["vibration"] or {}
    dwell = window.kind == "dwell"
    row = [window.sweep if window.sweep is not None else ""]
    if setup.attempt_column:
        row.append(window.attempt if window.attempt is not None else "")
    # The room's air, each column empty without its sensor ([`Setup`]'s `room_sensors`); from
    # firmware 0.5 on, the room's temperature the BMP280's made the room's where the SHT45 gave
    # nothing, as the board takes it then.
    sht45 = sht45_answers(setup, window_number)
    room_pressure = decimals(101_325.0 + 0.7 * window_number, 1) if "BMP280" in setup.room_sensors else ""
    room_temperature = decimals(21.5 + 0.01 * window_number, 2) if sht45 else ""
    if not sht45 and writes_corrected(setup) and "BMP280" in setup.room_sensors:
        room_temperature = decimals(bmp280_room_c(setup, window_number), 2)
    room_humidity = decimals(45.0, 2) if sht45 else ""
    row += [window.leg or "", window.index if window.index is not None else "", window.kind,
            target_text(window.target_rpm), window.start_us, window.end_us, means["samples"],
            ";".join(means["flags"]),
            six_significant_digits(means["thrust_g"]), decimals(means["cell_mean"], 1),
            six_significant_digits(means["cell_deviation"]), six_significant_digits(means["rpm"]),
            six_significant_digits(means["supply_v"]), six_significant_digits(means["current_a"]),
            six_significant_digits(means["power_w"]), six_significant_digits(means["power_less_idle_w"])]
    for position in POSITIONS:
        level = levels.get(position)
        row.append(decimals(level - setup.offsets_db.get(position, 0.0), 3) if level is not None else "")
    row += [decimals(means["wake_pa"], 3), decimals(means["wake_deviation_pa"], 3),
            decimals(vibration.get("x"), 3), decimals(vibration.get("y"), 3), decimals(vibration.get("z"), 3),
            decimals(vibration.get("rate_hz"), 3), vibration.get("lost", ""),
            room_pressure, room_temperature, room_humidity,
            decimals(means["esc_temperature_c"], 1)]
    if dwell:
        row += [decimals(0.123, 3) if setup.kind == "propeller" else "", decimals(0.25, 3),
                decimals(0.4, 3), decimals(0.0625, 3)]
    else:
        row += ["", "", "", ""]
    if setup.sensor_columns:
        row += room_sensor_cells(setup, window_number)
    if writes_corrected(setup):
        row += room_corrected_cells(setup, window_number)
    if watch_vibration_column(setup):
        # The vibration rule judges a dwell only with the sensor's blocks: without it, no share.
        share = 1.4 if stopped_here and setup.stopped_by == "watch_vibration" else 0.2
        row.append(decimals(share, 3) if dwell and setup.vibration else "")
    return row


def saturation_hpa(temperature_c):
    """**The saturation vapour pressure over water**, in hPa, by the Magnus formula the board uses
    (crates/experiment's air.rs; WMO-No. 8, Annex 4.B): 6.112 × exp(17.62 t ÷ (243.12 + t))."""
    return 6.112 * math.exp(17.62 * temperature_c / (243.12 + temperature_c))


def room_sensor_cells(setup, window_number):
    """**Each room sensor's own reading over a window**, points.csv's five cells after the watch's,
    each empty without its part: the SHT45's own the room's temperature, 21.5 + 0.01 n °C, less the offset, its
    humidity the room's 45 % moved back to that temperature (the vapour pressure kept, as the board
    keeps it); the BMP280's own 0.05 °C above the SHT45's; the AHT20's 0.3 °C below it and its humidity
    1.5 % above, three parts among the electronics reading a little apart."""
    own_c, own_percent = sht45_own(setup, window_number)
    sht45 = sht45_answers(setup, window_number)
    bmp280 = "BMP280" in setup.room_sensors
    return [decimals(own_c, 2) if sht45 else "", decimals(own_percent, 2) if sht45 else "",
            decimals(own_c + 0.05, 2) if bmp280 else "",
            decimals(own_c - 0.3, 2) if setup.aht20 else "", decimals(own_percent + 1.5, 2) if setup.aht20 else ""]


def sht45_answers(setup, window_number):
    """**Whether the SHT45 gave readings in a window**: one of the room's sensors that answered, and
    not silent in that window ([`Setup`]'s `sht45_silent_windows`)."""
    return "SHT45" in setup.room_sensors and window_number not in setup.sht45_silent_windows


def sht45_own(setup, window_number):
    """**The SHT45's own temperature and humidity in a window**, as it would read them: the room's,
    21.5 + 0.01 n °C, less its offset, and the room's 45 % moved back to that temperature."""
    room_c = 21.5 + 0.01 * window_number
    own_c = room_c - setup.room_temperature_offset_c
    return own_c, 45.0 * saturation_hpa(room_c) / saturation_hpa(own_c)


def bmp280_room_c(setup, window_number):
    """**The BMP280's temperature made the room's in a window**: its own, 0.05 °C above the SHT45's,
    plus its offset."""
    own_c, _ = sht45_own(setup, window_number)
    return own_c + 0.05 + setup.bmp280_temperature_offset_c


def room_corrected_cells(setup, window_number):
    """**Each room sensor's reading made the room's over a window**, points.csv's five cells after
    the parts' own, as firmware 0.5 writes them, each empty without its part: the SHT45's the room's own, 21.5 + 0.01 n
    °C and 45 %; the BMP280's its own plus its offset; the AHT20's its own plus its offset, its
    humidity moved to that temperature, the vapour pressure kept, held to 100 %."""
    own_c, own_percent = sht45_own(setup, window_number)
    sht45 = sht45_answers(setup, window_number)
    bmp280 = "BMP280" in setup.room_sensors
    aht20_c = own_c - 0.3
    aht20_room = aht20_c + setup.aht20_temperature_offset_c
    aht20_percent = min((own_percent + 1.5) * saturation_hpa(aht20_c) / saturation_hpa(aht20_room), 100.0)
    return [decimals(21.5 + 0.01 * window_number, 2) if sht45 else "", decimals(45.0, 2) if sht45 else "",
            decimals(bmp280_room_c(setup, window_number), 2) if bmp280 else "",
            decimals(aht20_room, 2) if setup.aht20 else "", decimals(aht20_percent, 2) if setup.aht20 else ""]


# --- the pack ------------------------------------------------------------------------------------------


def dos_time(moment):
    """A date and time as a ZIP holds them, to two seconds."""
    date = ((moment.year - 1980) << 9) | (moment.month << 5) | moment.day
    time = (moment.hour << 11) | (moment.minute << 5) | (moment.second // 2)
    return date, time


def write_pack(path, folders, firmware=FIRMWARE, index_style="protocol"):
    """**A pack as the board's `GET /pack` writes it** (crates/pack): each folder's files under
    `<id>/`, walked in name order, then README.txt and index.json; every file stored, the local
    header's CRC and sizes zero, a data descriptor after the bytes, UTF-8 names, no ZIP64.
    `index_style` "protocol" lists each experiment's id, kind, name, propeller, base and firmware,
    as protocol.md's "Download" says; "board" only its id and config path, as firmware/src/pack.rs
    writes it today."""
    items = []
    listed = []
    for folder in folders:
        identifier = os.path.basename(os.path.normpath(folder))
        with open(os.path.join(folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        moment = datetime.datetime.fromisoformat(config["started"][:19])
        for walked, directories, names in os.walk(folder):
            directories.sort()
            for name in names:
                full = os.path.join(walked, name)
                inside = os.path.relpath(full, folder).replace(os.sep, "/")
                items.append((f"{identifier}/{inside}", full, moment))
        entry = {"id": identifier, "config": f"{identifier}/config.json"}
        if index_style == "protocol":
            propeller = config.get("propeller") or {}
            entry = {"id": identifier, "kind": config.get("kind"), "name": config.get("name"),
                     "propeller": propeller.get("id"), "base": config.get("base"),
                     "firmware": config.get("firmware"), "config": f"{identifier}/config.json"}
        listed.append(entry)
    # The card walks each folder in name order, folders in place, the same bytes every time.
    items.sort(key=lambda item: item[0])
    readme = "propeller_prober: a pack of experiments\n\n" + "".join(entry["id"] + "\n" for entry in listed)
    index = json.dumps({"pack": 1, "firmware": firmware, "experiments": listed}, indent=2) + "\n"
    # The files made for the pack carry the format's earliest date: their date says nothing.
    earliest = datetime.datetime(1980, 1, 1)
    contents = []
    for name, full, moment in items:
        with open(full, "rb") as file:
            contents.append((name, file.read(), moment))
    # UTF-8, as the members' names are: the board's ids are plain ASCII, the same bytes in it, and
    # a folder renamed on a computer may hold any letter.
    contents.append(("README.txt", readme.encode("utf-8"), earliest))
    contents.append(("index.json", index.encode("utf-8"), earliest))

    output = bytearray()
    central = bytearray()
    entries = 0
    for name, data, moment in contents:
        encoded = name.encode("utf-8")
        date, time = dos_time(moment)
        offset = len(output)
        flags = (1 << 3) | (1 << 11)
        output += struct.pack("<IHHHHHIIIHH", 0x04034B50, 20, flags, 0, time, date, 0, 0, 0, len(encoded), 0)
        output += encoded
        output += data
        crc = zlib.crc32(data) & 0xFFFFFFFF
        output += struct.pack("<IIII", 0x08074B50, crc, len(data), len(data))
        central += struct.pack("<IHHHHHHIIIHHHHHII", 0x02014B50, 20, 20, flags, 0, time, date, crc, len(data),
                               len(data), len(encoded), 0, 0, 0, 0, 0, offset)
        central += encoded
        entries += 1
    central_start = len(output)
    output += central
    output += struct.pack("<IHHHHIIH", 0x06054B50, 0, 0, entries, entries, len(central), central_start, 0)
    with open(path, "wb") as file:
        file.write(output)
    return path


def baseline_setup(setup):
    """A baseline to be `setup`'s base: the motor alone, earlier the same day, the same points."""
    return dataclasses.replace(setup, name="base01", kind="baseline", dry_run=False, base=None,
                               started=setup.started - datetime.timedelta(minutes=50), seed=setup.seed + 100)


def print_in_utf8():
    """**Printing that never fails**, on any system: standard output and standard error made UTF-8
    before the first print, anything UTF-8 still cannot carry -- a lone surrogate, which a file
    name's undecodable bytes become -- replaced by `?`. On Windows, Python prints into a file or a
    pipe, or with a PYTHONIOENCODING of another code page, in that code page, such as cp1252, which
    has no "Δ" and no Cyrillic or Greek letter for a folder's name. A stream that is not a text
    file, or none, is left as it is. analyze.py does the same."""
    for stream in (sys.stdout, sys.stderr):
        # `reconfigure` belongs to io.TextIOWrapper, which the standard streams are.
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8", errors="replace")


def whole_if_whole(value):
    """**A number from the command line as config.json writes it**: 100.0 as 100, so that the
    defaults keep the bytes the fake has always written; any other as it is."""
    if float(value).is_integer():
        return int(value)
    return value


def main(arguments=None):
    # Before anything prints: argparse's own help and errors too.
    print_in_utf8()
    parser = argparse.ArgumentParser(description="Write a synthetic propeller_prober experiment.")
    parser.add_argument("folder", help="where to write the experiment's folder, as <folder>/<id>/")
    parser.add_argument("--name", default="p08a")
    parser.add_argument("--kind", choices=("propeller", "baseline"), default="propeller")
    parser.add_argument("--dry-run", action="store_true", help="marked as a dry run, speeds simulated")
    parser.add_argument("--microphones", default="top,plane,bottom", help="the positions recorded")
    parser.add_argument("--no-cell", action="store_true", help="no HX711: the cell's columns empty")
    parser.add_argument("--no-wake", action="store_true", help="no SDP810: the wake's columns empty")
    parser.add_argument("--no-esc-telemetry", action="store_true", help="no ESC packets")
    parser.add_argument("--vibration", action="store_true", help="the vibration sensor's files too")
    parser.add_argument("--sweeps", type=int, default=1)
    parser.add_argument("--dwell", type=int, default=5, help="seconds, 5 to 30")
    parser.add_argument("--attempt-column", action="store_true", help="the crate's attempt column")
    parser.add_argument("--zero-rule", choices=("last", "line"), default="last",
                        help="points.csv against the last zero (decision D2) or protocol.md's zero line")
    parser.add_argument("--no-turn-zero", action="store_true",
                        help="no zero at the top's turn: each sweep straight on from its up leg into its down leg")
    parser.add_argument("--with-base", action="store_true", help="a baseline too, named as the base")
    parser.add_argument("--pack", help="also write a ZIP of the experiment(s), as the board packs")
    parser.add_argument("--reset-after", type=int,
                        help="a reset after this many windows (the silence counts), then Retry by id; one fewer "
                             "than the windows puts the reset in the silence after, the last")
    parser.add_argument("--retry-at", type=float, default=30.0,
                        help="with --reset-after: boot 2's uptime at the retry, in seconds (default 30)")
    parser.add_argument("--no-closing-silence", action="store_true",
                        help="no silence after the sweeps, as a firmware before it wrote the folder")
    parser.add_argument("--room-change", type=float, default=0.0, metavar="DB",
                        help="the silence after this many dB louder than the silence at every microphone "
                             "(negative: quieter); past 3 dB its row is flagged room_changed")
    levels = ", ".join(f"{name} {level:g}" for name, level in TONES_DB.items())
    parser.add_argument("--tones", action="store_true",
                        help=f"the propeller's tones in every dwell's recordings, dB SPL: {levels}")
    parser.add_argument("--wake-scale", type=float, default=1.0, metavar="TIMES",
                        help="the wake's loading part × this: 0 lifts the probe out of the wake, which then reads "
                             "its zero throughout; 40 drives the top dwells past the SDP810's ±500 Pa")
    parser.add_argument("--wake-from-thrust", type=float, default=None, metavar="K",
                        help="each dwell's wake as read K × its thrust over the disc's area, so that the analyzer's "
                             "local loading's ratio is K × 966 ÷ p")
    parser.add_argument("--diameter", type=float, default=100, metavar="MM", help="the propeller's diameter")
    parser.add_argument("--wake-height", type=float, default=58, metavar="MM",
                        help="the wake probe's mouth's height above the base: 102 is stand.md's place")
    parser.add_argument("--room-sensors", default="BMP280,SHT45",
                        help="the room's sensors that answered, separated by commas: a column missing is empty")
    parser.add_argument("--no-health", action="store_true",
                        help="no health.csv: the folder as a firmware before 0.2 wrote it")
    parser.add_argument("--no-sensor-columns", action="store_true",
                        help="no room sensor's own columns in points.csv: the folder as a firmware before 0.4 wrote it")
    parser.add_argument("--no-aht20", action="store_true", help="the AHT20 silent: its two columns empty")
    parser.add_argument("--room-temperature-offset", type=float, default=0.0, metavar="C",
                        help="config.json's calibration.room_temperature_offset_c: the room's temperature less the "
                             "SHT45's own, which the board added")
    parser.add_argument("--no-corrected-columns", action="store_true",
                        help="no room sensor made the room's in points.csv, nor its offsets in config.json: the "
                             "folder as firmware 0.4 wrote it")
    parser.add_argument("--bmp280-temperature-offset", type=float, default=0.0, metavar="C",
                        help="config.json's calibration.bmp280_temperature_offset_c: the room's temperature less the "
                             "BMP280's own")
    parser.add_argument("--aht20-temperature-offset", type=float, default=0.0, metavar="C",
                        help="config.json's calibration.aht20_temperature_offset_c: the room's temperature less the "
                             "AHT20's own")
    parser.add_argument("--sht45-silent", default="", metavar="WINDOWS",
                        help="windows, by their number from 0, separated by commas, in which the SHT45 gave nothing: "
                             "the room's temperature the BMP280's made the room's there")
    parser.add_argument("--no-vibration-limits", action="store_true",
                        help="no vibration watch and ceiling in config.json and points.csv, as an earlier firmware")
    parser.add_argument("--late-bit", action="store_true",
                        help="the microphones read one bit late, as every firmware before 0.9 read them")
    parser.add_argument("--stopped-by", choices=tuple(STOPS), default=None,
                        help="one stop of the vibration's in the first sweep's last up dwell")
    parser.add_argument("--seed", type=int, default=1)
    options = parser.parse_args(arguments)
    # The same change at every position; a missing position would be 0 dB.
    room_change_db = {position: options.room_change for position in POSITIONS}
    setup = Setup(name=options.name, kind=options.kind, dry_run=options.dry_run,
                  microphones=tuple(word for word in options.microphones.split(",") if word),
                  cell=not options.no_cell, wake=not options.no_wake, esc_telemetry=not options.no_esc_telemetry,
                  vibration=options.vibration, sweeps=options.sweeps, dwell_s=options.dwell,
                  attempt_column=options.attempt_column, zero_rule=options.zero_rule, seed=options.seed,
                  top_turn_zero=not options.no_turn_zero,
                  closing_silence=not options.no_closing_silence, room_change_db=room_change_db,
                  tones_db=dict(TONES_DB) if options.tones else {}, wake_scale=options.wake_scale,
                  wake_from_thrust=options.wake_from_thrust, diameter_mm=whole_if_whole(options.diameter),
                  wake_height_mm=whole_if_whole(options.wake_height),
                  room_sensors=tuple(word for word in options.room_sensors.split(",") if word),
                  health=not options.no_health, sensor_columns=not options.no_sensor_columns,
                  aht20=not options.no_aht20, room_temperature_offset_c=options.room_temperature_offset,
                  corrected_columns=not options.no_corrected_columns,
                  bmp280_temperature_offset_c=options.bmp280_temperature_offset,
                  aht20_temperature_offset_c=options.aht20_temperature_offset,
                  sht45_silent_windows=tuple(int(word) for word in options.sht45_silent.split(",") if word.strip()),
                  vibration_limits=not options.no_vibration_limits, stopped_by=options.stopped_by,
                  late_bit=options.late_bit)
    # Every experiment's folder new, looked for before anything is written: run again into the
    # same folder, the fake would otherwise stop half-way with Python's own error, the baseline
    # perhaps written and the experiment not. An id is the start's moment and the name alone, as
    # `experiment_id` makes it, so the folders are known before they are made.
    planned = [baseline_setup(setup), setup] if options.with_base else [setup]
    for each in planned:
        existing = os.path.join(options.folder, experiment_id(each))
        if os.path.exists(existing):
            # argparse's own way out, as the analyzer's for its output folder: exit status 2.
            parser.error(f"{existing} already exists: remove it, or give another folder")
    os.makedirs(options.folder, exist_ok=True)
    folders = []
    if options.with_base:
        base = make_experiment(options.folder, baseline_setup(setup))
        folders.append(base.folder)
        setup = dataclasses.replace(setup, base=base.id)
        print(f"{base.folder}: the baseline")
    if options.reset_after:
        made = make_reset_experiment(options.folder, setup, options.reset_after, round(options.retry_at * 1e6))
    else:
        made = make_experiment(options.folder, setup)
    folders.append(made.folder)
    print(f"{made.folder}: {len(made.windows)} windows, {len(made.files)} files")
    if options.pack:
        write_pack(options.pack, folders)
        print(f"{options.pack}: {len(folders)} experiment(s) packed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
