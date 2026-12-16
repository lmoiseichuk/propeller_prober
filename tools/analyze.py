#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The host's analyzer, a first cut: check the board's numbers, draw them, keep them.

    tools/analyze.py experiments/2026-12-06_1510_p08a             # a folder copied from the card
    tools/analyze.py pack_of_2_experiments.zip --out analysis      # a pack from the experiments page
    tools/analyze.py card/ --base 2026-12-06_1420_base01           # every experiment under a folder
    tools/analyze.py manual/31_bottom.wav manual.zip               # loose recordings: levels, spectra
    tools/analyze.py experiments/ --zero-rule line                 # points.csv held to the zero line

doc/analysis.md's analyzer ("The analyzer"), the part the starter's milestone 9 asks for. It takes
folders copied from the card, the experiments page's ZIP packs and loose WAV files, in any mix and
any number. **An experiment** is any folder holding points.csv, telemetry.csv or index.csv, read
with its config.json, or with config.json.new when a power cut came between that file's write and
its rename (protocol.md, "Data files"); a folder holding the analyzer's own analysis.json and
experiments.csv is its output, and is left out. For each experiment it:

1. **checks the files**: each CSV file's header against protocol.md's columns, every column named
   when one is missing or unknown; every file index.csv names is there, every recording there is
   in it, each row agrees with its file's name and with points.csv's window;
2. **checks the board's numbers** (analysis.md, "The analyzer"): each window's means in points.csv
   worked out again from telemetry.csv by protocol.md's window rules ("Analysis"), each
   microphone's A-weighted level again from its WAV file through the board's own filter
   (firmware/src/weighting.rs), the vibration's from its file; a mean agrees within 0.01 %, or
   0.001 of its unit near zero, a level within 0.01 dB, and every disagreement is named by its
   window and its quantity;
3. **draws** thrust, electrical power and each microphone's A-weighted level against the speed,
   the up and down legs apart, the sweeps overlaid, the base beside when one is named and among
   the inputs: from telemetry.csv and the WAV files, so a chart shows what was measured whatever
   points.csv says, thrust from the zero line that runs straight from each zero to the next;
4. **compares the room**: each microphone's A-weighted level in the silence before the sweeps and
   in the silence after them, the room's floor their energy mean, which the level charts draw, and
   the change between them; more than 3 dB is a change, which points.csv's `room_changed` flag
   must say, and the floor then held at neither end. An experiment with the silence alone, as a
   firmware before the silence after wrote it, has that silence's level as its floor.

It writes one folder (--out, `analysis` by default, never an input's folder, one inside it or one
holding it): report.html, self-contained, its charts inline SVG; points.csv, one row per window of
every experiment, the board's numbers beside the analyzer's; experiments.csv, one row per
experiment; check.csv, one row per comparison and per file problem; recordings.csv, each WAV file's
levels; analysis.json, every number with the analyzer's version and settings.

**The check's verdict.** *Passed*: every number the files can give was compared and agrees, so the
board's numbers are trusted. *Failed*: a number disagrees. *Partly checked*: nothing disagrees,
but some window's numbers could not be worked out -- lines lost to a reset, a window two boots'
lines could hold, a missing file or column -- each named with its reason. *Not run*: nothing could
be compared. A column empty in points.csv and in the files alike (a part that was missing) is
counted apart, never as a number compared.

**Which zero points.csv is reckoned from** is the one thing protocol.md and the engine's design say
differently: protocol.md runs thrust, the idle draw and the wake from a zero line straight between
the zeros either side of a window, while the design (decision D2) writes each row at once against the
last zero, as its crate prints it. The check follows the design by default and protocol.md with
`--zero-rule line`; the charts and tables always draw the zero line, and the wake there is also given
corrected for the room's pressure, × 966 ÷ p (protocol.md, "Analysis"). **Three window rules come
from the crate's window.rs, as protocol.md does not state them**: a telemetry line's speed counts
from one period after the start, as protocol.md says of its `wake_pa`; an HX711 sample and an
INA226 result count "by the end" with the end included; an ESC packet counts inside
[start, end), as protocol.md says of a vibration sample or a room read.

**A reset in mid-experiment** restarts the board's clock, and neither telemetry.csv nor points.csv
names the boot a line or a row comes from. Each window is placed in the boot whose lines can hold
it: telemetry.csv split where its clock goes back, points.csv's rows taken in order (a boot's
windows open one after another and never overlap), the boots and retries events.csv records, and
lines on both sides of the window. A window two boots' lines could hold is not checked, nor one
whose lines are not all there (a gap in `sequence`): the board's means hold every line, the file
may not. A `boot` column in both files, or times re-based onto the first boot, would place every
window: a choice for the format.

**A dry run** is marked as one everywhere: its speeds are a simulated motor's and are not in
telemetry.csv, so they are drawn as simulated and not checked. config.json's `dry_run` decides; a
file without it is a dry run when README.txt's first line or points.csv's flags say so, as a name
may hold `dry_` (`dry_air` gives an id shaped like a dry run's), so the id alone never decides.
Marks that disagree with config.json are a file problem. **Parts that were missing** -- no cell, no
SDP810, no vibration sensor, no ESC telemetry, a microphone left out -- leave their columns empty
and their charts out, never an error. **A loose WAV file** gets its levels at the nominal
sensitivity and its spectrum; a vibration file its axes' RMS and spectra.

**The filter's history.** The board's A-weighting runs from boot, so its state when a window opens
comes from sound no file holds. The analyzer gives the filter the file's first half second turned
about the start, an odd extension pivoted on a quadratic fitted to the first millisecond. Against
the board's filter run over 2 s of the same sound before a 5 s window, the shortest dwell: within
0.002 dB on propeller-like sound, 0.006 dB beside a 30 Hz rumble 40 dB above a 1 kHz tone, but
0.021 dB where a 25 Hz rumble of 107 dB SPL makes most of the A-weighted level, and a few
hundredths of a dB for a click in the first millisecond. Such a window can disagree by more than
0.01 dB with nothing wrong; only the board's own filter state, written into the header's padding,
or a filter started afresh at each window would make the check exact there, a choice for the
firmware.

Exit status: 0 when every check passed and no file has a problem; 1 when the report names a
disagreement, a file problem or an input it could not read; 2 for a command-line mistake
(argparse's own status, and an output folder refused); 3 when nothing disagrees and no file has a
problem, but a window's numbers could not all be checked; 4 when there was nothing to analyze.
"""
import argparse
import csv
import datetime
import html
import io
import json
import math
import os
import re
import struct
import sys
import traceback
import zipfile

import numpy
from scipy import signal

import matplotlib

matplotlib.use("Agg")  # no screen: every chart goes into the report as SVG
from matplotlib import pyplot  # noqa: E402  (pyplot after the backend is chosen)
from matplotlib.lines import Line2D  # noqa: E402

#: The analyzer's version, in analysis.json and on the report.
VERSION = "0.4.0"

# --- the board's rules (doc/protocol.md, "Analysis") -----------------------------------------------

#: An HX711 sample covers the 100 ms before it was ready: it counts when ready at least this long
#: after the window opens, and by its end.
CELL_COVERS_US = 100_000
#: An INA226 result covers 67.7 ms, 16 averages of a bus and a shunt conversion of 2.116 ms each.
INA226_COVERS_US = 68_000
#: A telemetry line covers its period: its speed and wake count from one period after the start.
DEFAULT_TELEMETRY_PERIOD_MS = 50
#: The INA226's shunt, R010 on the module, unless config.json says otherwise.
DEFAULT_SHUNT_MILLIOHM = 10.0
#: The INA226's registers: 1.25 mV a bus step, 2.5 µV a shunt step.
BUS_VOLTS_PER_STEP = 0.001_25
SHUNT_VOLTS_PER_STEP = 0.000_002_5
#: **Which zero points.csv's thrust, idle draw and wake are reckoned from.** "last": the last zero
#: before the window, each row written as its window ends (the engine design's decision D2, which
#: the crate prints and the design review says the check should follow). "line": protocol.md's
#: zero line, straight from the zero before to the zero after, which a board holding each leg's rows
#: until its closing zero would print. The analyzer works out both; this says which one the check
#: holds points.csv to.
ZERO_RULES = ("last", "line")

#: The SDP810 is calibrated at 966 hPa: in a room at p hPa it reads p ÷ 966 of the true pressure,
#: so the analyzer multiplies by 966 ÷ p (protocol.md, "Analysis", the wake's pressure).
SDP810_CALIBRATION_HPA = 966.0

#: A sweep's zeros further apart than this, in g, flag its zero after `zero_drift`.
ZERO_DRIFT_G = 0.1
#: **The room's change**: the silence after more than this many dB from the silence, at any
#: microphone with a level in both, flags the silence after's row `room_changed` (protocol.md,
#: Steps; the crate's `window::ROOM_CHANGE_DB`). Exactly 3.0 dB is not a change.
ROOM_CHANGE_DB = 3.0
#: The two silences' kinds in points.csv: the silence before the sweeps, the silence after them.
SILENCES = ("silence", "silence_after")
#: points.csv prints a level to 0.001 dB, and the board judges the room on its levels before that
#: rounding: a change worked out from two printed levels may sit this far from the board's.
PRINTED_LEVEL_DB = 0.001
#: The vibration sensor's counts per g when config.json does not say.
DEFAULT_VIBRATION_COUNTS_PER_G = 2048

# --- the check's tolerances (doc/analysis.md, "The analyzer") ------------------------------------

#: A mean agrees within 0.01 % ...
RELATIVE_TOLERANCE = 1e-4
#: ... or 0.001 of its unit near zero ...
NEAR_ZERO_TOLERANCE = 1e-3
#: ... and a level within 0.01 dB.
LEVEL_TOLERANCE_DB = 0.01

# --- sound -----------------------------------------------------------------------------------------

#: The microphones' rate, which the board's filter coefficients are for.
SAMPLE_RATE_HZ = 48_000
#: The INMP441's nominal sensitivity: −26 dBFS at 94 dB SPL, so a 1 kHz tone of 1 Pa RMS peaks at
#: 420,426 counts of 24 bits. For x counts RMS, p = x √2 ÷ 420,426 Pa (protocol.md, "Analysis").
FULL_SCALE_AT_ONE_PASCAL = 420_426
#: So a mean square of one count² is this many dB SPL: 20 lg(√2 ÷ (420,426 × 20 µPa)) = −15.484 dB.
NOMINAL_DB = 20.0 * math.log10(math.sqrt(2.0) / (FULL_SCALE_AT_ONE_PASCAL * 20e-6))
#: The microphones' places, in points.csv's order.
POSITIONS = ("top", "plane", "bottom")
#: **The filter's history before a file's first sample**: the board's filter runs from boot, so its
#: state when a window opens comes from the sound before it, which no file holds. The analyzer gives
#: it the file's first half second turned about its start (an odd extension, as scipy's filtfilt
#: pads), which continues the signal's value and slope and is exact for a constant.
WARM_UP_SAMPLES = 24_000
#: **The point the history is turned about**: a quadratic fitted to the first millisecond, taken at
#: the first sample's moment, not the first sample itself. Turned about one sample, the history
#: carries that sample's noise as a step: a first sample 4.5 standard deviations out read a quiet
#: 5 s window 0.018 dB high, a click on it 3.1 dB, and on noise with heavy tails 1 window in 100 fell
#: outside 0.01 dB; about the fit, 0.0002 dB, 0.1 dB and none in 300 (measured against the board's
#: filter run over 2 s of the same signal before each window).
PIVOT_SAMPLES = 48
#: The WAV header the board writes: the samples start at byte 512.
WAV_HEADER_BYTES = 512
#: Welch's method for the loose recordings' spectra: 4,096-sample Hann windows overlapping by half,
#: 11.7 Hz at 48 kHz (analysis.md, "Spectra", broadband).
SPECTRUM_SEGMENT = 4096

# The A-weighting the board runs (firmware/src/weighting.rs): IEC 61672-1's first three pole
# frequencies through the bilinear transform, a fitted top pair, and the gain that passes 1 kHz at 0 dB.
POLE_FREQUENCIES_HZ = (20.598997, 107.65265, 737.86223)
TOP_POLE = 0.183953358176
TOP_ZERO = -0.139013834112
A_WEIGHTING_GAIN = 0.610042764814
#: IEC 61672-1's fourth pole frequency, for a file at a rate the board's coefficients are not for.
FOURTH_POLE_HZ = 12194.217

# --- what points.csv holds, and how the check compares it -------------------------------------------

#: **Each quantity the check compares**: its unit, how it is compared and the decimals the board
#: prints it to (None: six significant digits). "count" must match exactly; "mean" within 0.01 %
#: or 0.001 of its unit, widened by half the last printed digit; "level" within 0.01 dB; "rate"
#: within 0.5 Hz, as the vibration file's header holds the measured rate rounded to 1 Hz.
QUANTITIES = {
    "samples": ("samples", "count", 0),
    "thrust_g": ("g", "mean", None),
    "cell_mean": ("counts", "mean", None),
    "cell_deviation": ("counts", "mean", None),
    "rpm": ("RPM", "mean", None),
    "supply_v": ("V", "mean", None),
    "current_a": ("A", "mean", None),
    "power_w": ("W", "mean", None),
    "power_less_idle_w": ("W", "mean", None),
    "sound_top_dba": ("dB(A)", "level", 3),
    "sound_plane_dba": ("dB(A)", "level", 3),
    "sound_bottom_dba": ("dB(A)", "level", 3),
    "wake_pa": ("Pa", "mean", 3),
    "wake_deviation_pa": ("Pa", "mean", 3),
    "vibration_x_mg": ("mg", "mean", 3),
    "vibration_y_mg": ("mg", "mean", 3),
    "vibration_z_mg": ("mg", "mean", 3),
    "vibration_rate_hz": ("Hz", "rate", 3),
    "vibration_lost": ("samples", "count", 0),
    "esc_temperature_c": ("°C", "mean", 1),
}

#: The quantities telemetry.csv gives: none of them can be checked when it has no lines.
TELEMETRY_QUANTITIES = ("samples", "thrust_g", "cell_mean", "cell_deviation", "rpm", "supply_v", "current_a",
                        "power_w", "power_less_idle_w", "wake_pa", "wake_deviation_pa", "esc_temperature_c")

#: **The telemetry.csv columns each quantity is worked out from**, beside `time_us` and `sequence`,
#: which place every window: a quantity whose column the file lacks cannot be checked.
TELEMETRY_SOURCES = {
    ("samples", "cell_mean", "cell_deviation", "thrust_g"): ("cell_time_us", "cell_raw"),
    ("supply_v", "current_a", "power_w", "power_less_idle_w"): ("ina226_time_us", "ina226_bus_raw",
                                                                "ina226_shunt_raw"),
    ("rpm",): ("electrical_rpm", "good_replies"),
    ("wake_pa", "wake_deviation_pa"): ("wake_pa",),
    ("esc_temperature_c",): ("esc_time_us", "esc_temperature_c"),
}

#: points.csv's columns no file but points.csv holds: kept and shown, never checked.
UNCHECKED_COLUMNS = ("room_pressure_pa", "room_temperature_c", "room_humidity_percent",
                     "watch_thrust", "watch_power", "watch_sound", "watch_speed")

#: **Each CSV file's columns** (protocol.md, "The CSV files"), as the experiment engine's crate prints
#: them (record.rs): telemetry.csv's header is the telemetry line's keys, points.csv's protocol.md's
#: table, index.csv's the crate's names for protocol.md's "sweep, leg, point, microphone, target,
#: speed, window" after the file's own; the order is not checked, as every column is read by name.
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
INDEX_COLUMNS = ("file", "sweep", "leg", "point", "microphone", "target_rpm", "rpm", "start_us", "end_us")
EVENTS_COLUMNS = ("time_us", "client", "kind", "text")
#: Each file's columns, required and allowed beside them: the crate's `attempt` after `sweep`
#: (decision D3), which tells a retried sweep's rows from the stopped attempt's.
CSV_COLUMNS = {
    "telemetry.csv": (TELEMETRY_KEYS, ()),
    "points.csv": (POINTS_COLUMNS, ("attempt",)),
    "index.csv": (INDEX_COLUMNS, ("attempt",)),
    "events.csv": (EVENTS_COLUMNS, ()),
}

#: telemetry.csv's columns read as numbers; the others, `state` and `flags`, as words.
TELEMETRY_NUMBERS = tuple(name for name in TELEMETRY_KEYS if name not in ("state", "flags"))

#: The files every experiment's folder holds (protocol.md, "Data files"); results.json and
#: report.html are the board's analysis, which the starter leaves out, so neither is asked for.
EXPECTED_FILES = ("README.txt", "config.json", "index.csv", "telemetry.csv", "points.csv", "events.csv")

#: **A folder or a pack's folder is an experiment when it holds one of these**, whatever else it
#: holds: its config.json may be missing, or still config.json.new after a power cut.
EXPERIMENT_MARKERS = ("points.csv", "telemetry.csv", "index.csv")
#: The files the analyzer writes and no experiment holds: a folder with both is an earlier output.
OWN_OUTPUT_MARKERS = ("analysis.json", "experiments.csv")

#: **A dry run's id**: `<YYYY-MM-DD>_<HHMM>_dry_<name>` (the engine's design, "The dry run"). A
#: name may itself begin with `dry_`, so the id is a mark only beside another.
DRY_RUN_ID = re.compile(r"^\d{4}-\d{2}-\d{2}_\d{4}_dry_")

#: **The exit statuses**: every check passed; a disagreement, a file problem or an unreadable input;
#: a command-line mistake (argparse's own); nothing disagrees but some numbers were not checked;
#: nothing to analyze.
EXIT_PASSED, EXIT_FAILED, EXIT_USAGE, EXIT_PARTLY_CHECKED, EXIT_NOTHING = 0, 1, 2, 3, 4

# --- the report's colours (the data-visualization palette, light and dark) ---------------------------

SURFACE = "#fcfcfb"
INK = "#0b0b0b"
SECONDARY_INK = "#52514e"
MUTED_INK = "#898781"
GRID = "#e1e0d9"
AXIS = "#c3c2b7"
#: A sweep's colour by its number, in the palette's fixed order, never cycled: past the eighth,
#: protocol.md's ninth and tenth sweeps fold into "later sweeps" in the muted ink, drawn as a sweep
#: is, with markers.
SERIES = ("#2a78d6", "#eb6834", "#1baf7a", "#eda100", "#e87ba4", "#008300", "#6250d6", "#e34948")
SERIES_DARK = ("#3987e5", "#d95926", "#199e70", "#c98500", "#d55181", "#0ca30c", "#9085e9", "#e66767")
#: **The base**, in grey as protocol.md's report draws it, told from the later sweeps' grey by its
#: own marks: a thinner line and no markers, beneath the experiment's.
BASE_LINE_WIDTH = 1.25

#: Each colour the charts are drawn in, and the page's token it becomes, so that an inline chart
#: follows the page between light and dark.
COLOUR_TOKENS = {SURFACE: "--surface", INK: "--ink", SECONDARY_INK: "--ink-secondary",
                 MUTED_INK: "--muted", GRID: "--grid", AXIS: "--axis"}
for slot, colour in enumerate(SERIES, start=1):
    COLOUR_TOKENS[colour] = f"--series-{slot}"

#: A dry run's words, the same wherever it is marked: the engine's design's README.txt line.
DRY_RUN_WORDS = "the motor was never driven; speeds are simulated, every other reading is real."


# --- reading ----------------------------------------------------------------------------------------


def number(text):
    """**A cell's number**: None for an empty cell, `-`, or anything that is not a finite number."""
    if text is None:
        return None
    text = str(text).strip()
    if text == "" or text == "-":
        return None
    try:
        value = float(text)
    except ValueError:
        return None
    if not math.isfinite(value):
        return None
    return value


def whole_number(text):
    """A cell's whole number; None for none, or for a number with a fraction."""
    value = number(text)
    if value is None or not value.is_integer():
        return None
    return int(value)


def read_csv(data):
    """**A CSV file's header and rows**, each row a dict by the header's names. Blank lines are
    skipped, and a row cut short, as a reset leaves the last one, has its missing cells empty."""
    text = data.decode("utf-8", errors="replace")
    lines = list(csv.reader(io.StringIO(text)))
    if not lines:
        return [], []
    header = [name.strip() for name in lines[0]]
    rows = []
    for cells in lines[1:]:
        if not any(cell.strip() for cell in cells):
            continue
        row = {}
        for position, name in enumerate(header):
            row[name] = cells[position] if position < len(cells) else ""
        rows.append(row)
    return header, rows


class Folder:
    """**An experiment's files in a folder** on disk, named by their paths inside it, `/` between."""

    def __init__(self, path):
        self.path = path
        self.where = path
        self.leaf = os.path.basename(os.path.normpath(path))

    def names(self):
        found = []
        for walked, directories, files in os.walk(self.path):
            directories.sort()
            for name in sorted(files):
                relative = os.path.relpath(os.path.join(walked, name), self.path)
                found.append(relative.replace(os.sep, "/"))
        return found

    def read(self, name):
        with open(os.path.join(self.path, *name.split("/")), "rb") as file:
            return file.read()


class Packed:
    """**An experiment's files inside a ZIP pack**, under its folder's prefix."""

    def __init__(self, archive_path, archive, prefix):
        self.archive = archive
        self.prefix = prefix
        self.where = f"{archive_path} ({prefix or 'its root'})"
        self.leaf = prefix.rstrip("/").split("/")[-1] if prefix else os.path.splitext(os.path.basename(archive_path))[0]

    def names(self):
        found = []
        for name in self.archive.namelist():
            if name.startswith(self.prefix) and not name.endswith("/"):
                found.append(name[len(self.prefix):])
        return sorted(found)

    def read(self, name):
        return self.archive.read(self.prefix + name)


class LooseRecording:
    """**A WAV file outside any experiment**: a loose file, or one inside a pack of `manual`."""

    def __init__(self, where, name, reader):
        self.where = where
        self.name = name
        self.read = reader


class Inputs:
    """**Everything found in the paths given**: experiments' files, loose recordings, the bases
    the packs' index.json files name, what could not be read, and what was left out."""

    def __init__(self):
        self.experiments = []
        self.recordings = []
        self.pack_bases = {}
        self.problems = []
        self.notes = []
        self.archives = []

    def close(self):
        for archive in self.archives:
            archive.close()


def find_inputs(paths):
    """**Find every experiment and loose recording** in folders, ZIP packs and WAV files."""
    inputs = Inputs()
    for path in paths:
        if os.path.isdir(path):
            walk_folder(path, inputs)
        elif os.path.isfile(path) and zipfile.is_zipfile(path):
            scan_pack(path, inputs)
        elif os.path.isfile(path) and path.lower().endswith(".wav"):
            inputs.recordings.append(LooseRecording(path, os.path.basename(path), lambda path=path: read_file(path)))
        elif os.path.exists(path):
            inputs.problems.append(f"{path}: not a folder, a ZIP pack or a WAV file")
        else:
            inputs.problems.append(f"{path}: not found")
    return inputs


def read_file(path):
    with open(path, "rb") as file:
        return file.read()


def walk_folder(top, inputs):
    """A folder: each folder inside it that holds an experiment's CSV files is one, whatever else it
    holds, and is not walked further, as its audio/ and vibration/ are its own; the analyzer's own
    output is left out, its folders still walked; WAV files elsewhere are loose, ZIP files packs."""
    for walked, directories, files in os.walk(top):
        directories.sort()
        if all(marker in files for marker in OWN_OUTPUT_MARKERS):
            # Its points.csv is the analyzer's table, not the board's.
            inputs.notes.append(f"{walked}: the analyzer's own output, left out")
            continue
        if any(marker in files for marker in EXPERIMENT_MARKERS):
            inputs.experiments.append(Folder(walked))
            directories[:] = []
            continue
        for name in sorted(files):
            path = os.path.join(walked, name)
            if name.lower().endswith(".wav"):
                inputs.recordings.append(LooseRecording(path, name, lambda path=path: read_file(path)))
            elif name.lower().endswith(".zip") and zipfile.is_zipfile(path):
                scan_pack(path, inputs)


def scan_pack(path, inputs):
    """**A ZIP pack**: each folder in it holding an experiment's CSV files is an experiment, its WAV
    files outside those are loose (a pack of `manual`), and index.json at its root names each
    experiment's base."""
    try:
        archive = zipfile.ZipFile(path)
    except (zipfile.BadZipFile, OSError) as error:
        inputs.problems.append(f"{path}: not a readable ZIP pack ({error})")
        return
    inputs.archives.append(archive)
    names = [name for name in archive.namelist() if not name.endswith("/")]
    present = set(names)
    prefixes = set()
    for name in names:
        # The folder of each marker: "<id>/" for "<id>/points.csv", "" for one at the pack's root.
        folder, _, leaf = name.rpartition("/")
        if leaf not in EXPERIMENT_MARKERS:
            continue
        prefix = folder + "/" if folder else ""
        if all(prefix + marker in present for marker in OWN_OUTPUT_MARKERS):
            continue
        prefixes.add(prefix)
    # A marker inside an experiment's own folders is that experiment's, not another one.
    prefixes = sorted(prefix for prefix in prefixes
                      if not any(prefix != other and prefix.startswith(other) for other in prefixes))
    for prefix in prefixes:
        inputs.experiments.append(Packed(path, archive, prefix))
    for name in names:
        inside_experiment = any(name.startswith(prefix) for prefix in prefixes)
        if name.lower().endswith(".wav") and not inside_experiment:
            inputs.recordings.append(LooseRecording(f"{path}: {name}", name.split("/")[-1],
                                                    lambda name=name, archive=archive: archive.read(name)))
    if "index.json" in present:
        try:
            index = json.loads(archive.read("index.json").decode("utf-8", errors="replace"))
        except ValueError as error:
            inputs.problems.append(f"{path}: index.json is not JSON ({error})")
            return
        listed = index.get("experiments", []) if isinstance(index, dict) else []
        for entry in listed:
            if not isinstance(entry, dict) or not entry.get("id"):
                continue
            identifier = str(entry["id"])
            if entry.get("base"):
                inputs.pack_bases[identifier] = str(entry["base"])
            if not any(prefix.rstrip("/").split("/")[-1] == identifier for prefix in prefixes):
                inputs.problems.append(f"{path}: index.json lists {identifier}, whose folder is not in the pack")


# --- WAV files ----------------------------------------------------------------------------------------


class Wav:
    """**A WAV file's format and samples**: the samples as numbers in the file's own units, one
    column per channel, and the full scale those units have."""

    def __init__(self):
        self.format_code = None
        self.channels = 0
        self.rate_hz = 0
        self.bits = 0
        self.data_offset = None
        self.frames = 0
        self.samples = None
        self.full_scale = 1.0
        self.notes = []

    def counts(self, channel=0):
        """**A channel in the board's counts**: 24-bit full scale, whatever the file's depth, so
        that the INMP441's nominal sensitivity holds for a file of 16 or 32 bits too."""
        return self.samples[:, channel] * (2.0 ** 23 / self.full_scale)


def read_wav(data):
    """**Read a WAV file**: RIFF chunks walked as any reader walks them, `fmt ` then `data`, a
    padding chunk skipped; PCM of 8, 16, 24 or 32 bits, or floats; the extensible format's
    sub-format read through. A `data` chunk longer than the file, as a cut file has, is read as far
    as it goes, and said."""
    if len(data) < 12 or data[0:4] != b"RIFF" or data[8:12] != b"WAVE":
        raise ValueError("not a RIFF WAVE file")
    wav = Wav()
    position = 12
    data_bytes = None
    while position + 8 <= len(data):
        chunk = data[position:position + 4]
        size = struct.unpack_from("<I", data, position + 4)[0]
        body = position + 8
        if chunk == b"fmt ":
            if size < 16:
                raise ValueError("its fmt chunk is too short")
            wav.format_code, wav.channels, wav.rate_hz, _, _, wav.bits = struct.unpack_from("<HHIIHH", data, body)
            if wav.format_code == 0xFFFE and size >= 40:
                # WAVE_FORMAT_EXTENSIBLE: the real format is the sub-format GUID's first two bytes.
                wav.format_code = struct.unpack_from("<H", data, body + 24)[0]
        elif chunk == b"data":
            wav.data_offset = body
            available = len(data) - body
            data_bytes = size if size <= available else available
            if size > available:
                wav.notes.append(f"its data chunk says {size} bytes and the file holds {available}: cut short")
            break
        position = body + size + (size & 1)
    if wav.format_code is None:
        raise ValueError("no fmt chunk")
    if wav.data_offset is None:
        raise ValueError("no data chunk")
    if wav.channels < 1 or wav.bits < 8 or wav.bits % 8:
        raise ValueError(f"{wav.channels} channels of {wav.bits} bits")
    if wav.rate_hz <= 0:
        # No length in seconds, no spectrum and no filter has a meaning at no rate.
        raise ValueError(f"its header gives {wav.rate_hz} frames a second")
    block = wav.channels * wav.bits // 8
    wav.frames = data_bytes // block
    raw = data[wav.data_offset:wav.data_offset + wav.frames * block]
    if wav.format_code == 1 and wav.bits == 8:
        values = numpy.frombuffer(raw, dtype=numpy.uint8).astype(numpy.float64) - 128.0
        wav.full_scale = 128.0
    elif wav.format_code == 1 and wav.bits == 16:
        values = numpy.frombuffer(raw, dtype="<i2").astype(numpy.float64)
        wav.full_scale = 32768.0
    elif wav.format_code == 1 and wav.bits == 24:
        # Three bytes a sample, low first: put together, then the sign taken from bit 23.
        triples = numpy.frombuffer(raw, dtype=numpy.uint8).reshape(-1, 3).astype(numpy.int32)
        joined = triples[:, 0] | (triples[:, 1] << 8) | (triples[:, 2] << 16)
        values = numpy.where(joined >= 0x800000, joined - 0x1000000, joined).astype(numpy.float64)
        wav.full_scale = 8388608.0
    elif wav.format_code == 1 and wav.bits == 32:
        # A 32-bit slot holds a 24-bit sample in its top three bytes: its full scale is 2³¹.
        values = numpy.frombuffer(raw, dtype="<i4").astype(numpy.float64)
        wav.full_scale = 2147483648.0
    elif wav.format_code == 3 and wav.bits in (32, 64):
        values = numpy.frombuffer(raw, dtype="<f4" if wav.bits == 32 else "<f8").astype(numpy.float64)
        wav.full_scale = 1.0
    else:
        raise ValueError(f"format {wav.format_code} with {wav.bits} bits, which this analyzer does not read")
    wav.samples = values.reshape(-1, wav.channels)
    return wav


def bilinear_image(frequency_hz, rate_hz=SAMPLE_RATE_HZ):
    """The bilinear transform's image of a real analogue pole at `frequency_hz`."""
    omega = 2.0 * math.pi * frequency_hz
    return (2.0 * rate_hz - omega) / (2.0 * rate_hz + omega)


def as_float32(value):
    """A coefficient as the board holds it: `as f32` rounds it to the nearest single."""
    return float(numpy.float32(value))


def board_a_weighting():
    """**The board's A-weighting as six first-order sections** and its gain: each half
    y[n] = p y[n−1] + x[n] − q x[n−1], the board's own factoring, here as scipy's second-order
    sections with nothing in the second order, in double precision from the board's single-precision
    coefficients."""
    pole_one, pole_two, pole_three = (bilinear_image(frequency) for frequency in POLE_FREQUENCIES_HZ)
    halves = ((1.0, pole_one), (1.0, pole_one), (1.0, pole_two), (1.0, pole_three),
              (TOP_ZERO, TOP_POLE), (TOP_ZERO, TOP_POLE))
    sections = numpy.array([[1.0, -as_float32(zero), 0.0, 1.0, -as_float32(pole), 0.0] for zero, pole in halves])
    return sections, as_float32(A_WEIGHTING_GAIN)


def other_rate_a_weighting(rate_hz):
    """**IEC 61672-1's A-weighting at a rate the board's coefficients are not for**: its four pole
    frequencies through the bilinear transform, scaled to 0 dB at 1 kHz. Only a loose file needs it."""
    frequencies = (POLE_FREQUENCIES_HZ[0], POLE_FREQUENCIES_HZ[0], POLE_FREQUENCIES_HZ[1],
                   POLE_FREQUENCIES_HZ[2], FOURTH_POLE_HZ, FOURTH_POLE_HZ)
    poles = [-2.0 * math.pi * frequency for frequency in frequencies]
    zeros, digital_poles, gain = signal.bilinear_zpk([0.0, 0.0, 0.0, 0.0], poles, 1.0, rate_hz)
    sections = signal.zpk2sos(zeros, digital_poles, gain)
    _, response = signal.sosfreqz(sections, worN=[1000.0], fs=rate_hz)
    return sections, 1.0 / abs(response[0])


def history_pivot(samples):
    """**The value the history is turned about** ([`PIVOT_SAMPLES`]): a quadratic fitted to the
    first millisecond by least squares, taken at the first sample's moment, so that one sample's
    noise or a click on it does not become a step the filter rings with; the first sample itself
    when there are too few to fit."""
    head = samples[:PIVOT_SAMPLES]
    if len(head) < 3:
        return float(samples[0])
    positions = numpy.arange(len(head), dtype=numpy.float64)
    # polyfit's coefficients, highest power first; polyval takes them so, at position 0.
    return float(numpy.polyval(numpy.polyfit(positions, head, 2), 0.0))


def a_weighted(samples, rate_hz=SAMPLE_RATE_HZ):
    """**Samples through the A-weighting**, the filter given a history first ([`WARM_UP_SAMPLES`]):
    without one it would start at rest, and a rumble the board's settled filter takes in its stride
    reads 0.4 dB high in its first 50 ms (measured on a 30 Hz rumble 44 dB above the rest). The
    history is the file's first half second turned about [`history_pivot`]: 2p − x[k], k from the
    reach back to 1, which continues a smooth signal's value and slope across the start."""
    if rate_hz == SAMPLE_RATE_HZ:
        sections, gain = board_a_weighting()
    else:
        sections, gain = other_rate_a_weighting(rate_hz)
    samples = numpy.asarray(samples, dtype=numpy.float64)
    if len(samples) == 0:
        return samples
    reach = min(len(samples) - 1, WARM_UP_SAMPLES)
    # samples[reach:0:-1] runs from samples[reach] down to samples[1]: the start mirrored.
    history = 2.0 * history_pivot(samples) - samples[reach:0:-1]
    filtered = signal.sosfilt(sections, numpy.concatenate([history, samples]))
    return filtered[reach:] * gain


def level_db(mean_square):
    """**A level in dB SPL** at the nominal sensitivity from a mean square in counts²; None for
    silence, as a microphone that reads only zeros has no level."""
    if mean_square is None or not mean_square > 0.0:
        return None
    return 10.0 * math.log10(mean_square) + NOMINAL_DB


def sound_levels(counts, rate_hz=SAMPLE_RATE_HZ):
    """**A recording's A-weighted and unweighted levels**, dB SPL at the nominal sensitivity, and
    its peak in dB of full scale."""
    if len(counts) == 0:
        return {"a_weighted_db": None, "unweighted_db": None, "peak_dbfs": None}
    weighted = a_weighted(counts, rate_hz)
    centred = counts - numpy.mean(counts)
    peak = float(numpy.max(numpy.abs(counts)))
    return {
        "a_weighted_db": level_db(float(numpy.mean(weighted * weighted))),
        "unweighted_db": level_db(float(numpy.mean(centred * centred))),
        "peak_dbfs": 20.0 * math.log10(peak / 2.0 ** 23) if peak > 0 else None,
    }


def vibration_summary(wav, counts_per_g):
    """**A vibration file as the board summarises it** (protocol.md, "Analysis", Vibration): each
    axis's RMS less its mean in mg, the samples lost from the counter's steps, the header's rate;
    and, beyond the board's, each axis's mean in g, gravity's share, by which bring-up checks that the
    sensor lies as mounted (z near +1 g, x and y near 0)."""
    if wav.channels < 4:
        return None
    summary = {"frames": wav.frames, "header_rate_hz": wav.rate_hz}
    for axis, name in enumerate(("x", "y", "z")):
        values = wav.samples[:, axis]
        summary[f"vibration_{name}_mg"] = float(numpy.std(values)) / counts_per_g * 1000.0 if wav.frames else None
        summary[f"vibration_{name}_mean_g"] = float(numpy.mean(values)) / counts_per_g if wav.frames else None
    # The counter's low 16 bits, stored as signed 16-bit PCM: read back as unsigned.
    counter = (wav.samples[:, 3].astype(numpy.int64)) & 0xFFFF
    steps = numpy.diff(counter) % 65536
    summary["vibration_lost"] = int(numpy.sum(numpy.maximum(steps - 1, 0)))
    summary["repeated_samples"] = int(numpy.sum(steps == 0))
    return summary


def welch_spectrum(counts, rate_hz):
    """**A spectrum by Welch's method**, Hann windows of 4,096 overlapping by half, in dB SPL per
    band of the windows' width."""
    segment = min(SPECTRUM_SEGMENT, len(counts))
    if segment < 16:
        return numpy.array([]), numpy.array([])
    frequencies, power = signal.welch(counts, fs=rate_hz, window="hann", nperseg=segment,
                                      noverlap=segment // 2, scaling="spectrum")
    with numpy.errstate(divide="ignore"):
        levels = 10.0 * numpy.log10(power) + NOMINAL_DB
    return frequencies, levels


# --- an experiment's files ----------------------------------------------------------------------------


class PointsRow:
    """**One points.csv row**: its window, the board's numbers as printed, and what the analyzer
    finds for the same window."""

    def __init__(self, number_in_file, row, header):
        self.number = number_in_file
        self.row = row
        self.kind = row.get("kind", "").strip()
        self.sweep = whole_number(row.get("sweep"))
        attempt = whole_number(row.get("attempt"))
        # The crate's `attempt` column (decision D3) is optional: without it, every sweep's first.
        self.attempt = attempt if attempt is not None else (1 if self.sweep is not None else None)
        self.leg = row.get("leg", "").strip() or None
        self.index = whole_number(row.get("index"))
        self.target_rpm = number(row.get("target_rpm"))
        self.start_us = whole_number(row.get("start_us"))
        self.end_us = whole_number(row.get("end_us"))
        self.flags = [word for word in row.get("flags", "").split(";") if word.strip()]
        self.board = {}
        for quantity, (_, how, _) in QUANTITIES.items():
            if quantity in header:
                self.board[quantity] = whole_number(row.get(quantity)) if how == "count" else number(row.get(quantity))
        self.columns = [quantity for quantity in QUANTITIES if quantity in header]
        self.unchecked_columns = {name: number(row.get(name)) for name in UNCHECKED_COLUMNS if name in header}
        self.recomputed = {}
        self.derived = {}
        #: The run of telemetry.csv's lines -- one boot's -- the window was placed in; None when it
        #: could not be, `placement` then saying why, and `candidates` the runs it could be in.
        self.segment = None
        self.placement = ""
        self.candidates = []
        #: Whether its telemetry means were worked out from telemetry.csv.
        self.worked_out = False
        self.label = window_label(self.kind, self.sweep, self.attempt, self.leg, self.index, self.target_rpm)

    def has_window(self):
        """Whether points.csv gives the row's window, start_us and end_us."""
        return self.start_us is not None and self.end_us is not None

    def records(self):
        """The two silences and a dwell record sound and vibration; a zero does not."""
        return self.kind in ("silence", "silence_after", "dwell")

    def middle_us(self):
        return (self.start_us + self.end_us) / 2.0


def window_label(kind, sweep, attempt, leg, index, target_rpm):
    """**A window's name in a report**: "sweep 1, up leg, point 2 (4000 RPM)", "the silence", "the
    silence after"."""
    if kind == "silence":
        return "the silence"
    if kind == "silence_after":
        return "the silence after"
    where = f"sweep {sweep}" if sweep is not None else "no sweep"
    if attempt is not None and attempt > 1:
        where += f", attempt {attempt}"
    if kind == "dwell":
        target = "no target" if target_rpm is None else f"{target_rpm:g} RPM"
        return f"{where}, {leg or 'no'} leg, point {index} ({target})"
    names = {"zero_before": "the zero before", "zero_turn": "the zero at the turn", "zero_after": "the zero after"}
    return f"{where}, {names.get(kind, kind or 'a row of no kind')}"


class Telemetry:
    """**telemetry.csv as columns**: numbers as floats, NaN for an empty cell (every count the
    board prints is a whole number below 2⁵³, so a float holds it exactly), `state` and `flags` as
    words; the lines split where the board's clock went back, as a reset in mid-experiment leaves
    them."""

    def __init__(self, header, rows):
        self.header = header
        self.columns = {}
        for name in TELEMETRY_NUMBERS:
            values = numpy.full(len(rows), numpy.nan)
            if name in header:
                for position, row in enumerate(rows):
                    value = number(row.get(name))
                    if value is not None:
                        values[position] = value
            self.columns[name] = values
        self.flags = [set(word.strip() for word in row.get("flags", "").split(",") if word.strip()) for row in rows]
        self.count = len(rows)
        times = self.columns["time_us"]
        # Each run of lines whose time never goes back: one boot's, or two whose clocks happened
        # to run on from each other (a retry later in its boot than the reset was in the last).
        # A line without a time is skipped over, neither ending a run nor starting one.
        self.segments = []
        start = 0
        last_time = None
        for position in range(self.count):
            if numpy.isnan(times[position]):
                continue
            if last_time is not None and times[position] < last_time:
                self.segments.append((start, position))
                start = position
            last_time = times[position]
        if self.count:
            self.segments.append((start, self.count))
        # Each run's first and last time; a run with no time spans nothing.
        self.spans = []
        for first, last in self.segments:
            timed = times[first:last][~numpy.isnan(times[first:last])]
            self.spans.append((float(timed[0]), float(timed[-1])) if len(timed) else (math.inf, -math.inf))

    def dropped_lines(self):
        """**Lines missing from `sequence`'s count**, within each boot's run: a gap is a dropped
        line (protocol.md), while the count starting again at a boot is none."""
        sequence = self.columns["sequence"]
        total = 0
        for first, last in self.segments:
            counted = sequence[first:last]
            valid = counted[~numpy.isnan(counted)]
            if len(valid) >= 2:
                steps = numpy.diff(valid)
                total += int(numpy.sum(steps[steps > 1] - 1))
        return total

    def seconds(self):
        """The time the lines cover, each boot's run on its own clock."""
        return sum(max(last - first, 0.0) for first, last in self.spans if first <= last) / 1e6


class Experiment:
    """**One experiment's folder, read**: config.json, README.txt, the four CSV files and the list
    of its files; what is missing or malformed is noted, never raised."""

    def __init__(self, files):
        self.files = files
        self.where = files.where
        self.names = set(files.names())
        self.problems = []
        self.notes = []
        self.config = {}
        # config.json, or config.json.new when a power cut came between its write and its rename
        # and the boot that would finish the rename has not run (protocol.md, "Data files").
        self.config_source = None
        if "config.json" in self.names:
            self.config_source = "config.json"
        elif "config.json.new" in self.names:
            self.config_source = "config.json.new"
            self.problems.append("config.json is missing: config.json.new read in its place, as a power cut came "
                                 "between its write and its rename")
        # Whether a config.json was read as an object: without one, no parameter or offset is known.
        self.config_read = False
        if self.config_source:
            try:
                loaded = json.loads(files.read(self.config_source).decode("utf-8", errors="replace"))
                if isinstance(loaded, dict):
                    self.config = loaded
                    self.config_read = True
                else:
                    self.problems.append(f"{self.config_source} is not a JSON object")
            except ValueError as error:
                self.problems.append(f"{self.config_source} is not JSON: {error}")
        # `room_noise` came with the silence after: an older file has none, which is no problem.
        for member in ("parameters", "calibration", "sweep", "clock", "room_noise"):
            if member in self.config and self.config[member] is not None and not isinstance(self.config[member], dict):
                self.problems.append(f"config.json's {member} is not an object")
        self.id = str(self.config.get("id") or files.leaf)
        if self.config.get("id") and str(self.config["id"]) != files.leaf:
            self.notes.append(f"config.json's id is {self.config['id']}, its folder {files.leaf}")
        self.kind = self.config.get("kind")
        self.name = self.config.get("name")
        self.state = self.config.get("state")
        self.firmware = self.config.get("firmware")
        propeller = self.config.get("propeller")
        self.propeller = propeller.get("id") if isinstance(propeller, dict) else None
        self.readme_first_line = ""
        if "README.txt" in self.names:
            text = files.read("README.txt").decode("utf-8", errors="replace")
            self.readme_first_line = text.splitlines()[0] if text.splitlines() else ""
        self.parameters = self.config.get("parameters") if isinstance(self.config.get("parameters"), dict) else {}
        self.points_header, points = self.read_table("points.csv")
        self.rows = [PointsRow(position + 1, row, self.points_header) for position, row in enumerate(points)]
        self.index_header, self.index_rows = self.read_table("index.csv")
        self.telemetry_header, telemetry_rows = self.read_table("telemetry.csv")
        self.telemetry = Telemetry(self.telemetry_header, telemetry_rows)
        self.events_header, self.events = self.read_table("events.csv")
        self.check_headers()
        self.dry_run, self.dry_run_marks = self.find_dry_run()
        self.offsets_db, self.offsets_source, self.offsets_known = microphone_offsets(self.config, self.config_read)
        self.base_named = self.config.get("base") or None
        self.base = None
        self.base_source = None
        self.base_experiment = None

    def check_headers(self):
        """**Each CSV file's header against protocol.md's columns**: a column missing, unknown or
        named twice is a file problem that names it. A firmware that drops or renames a column is
        what the check is for, and a quantity without its column is never compared."""
        headers = {"telemetry.csv": self.telemetry_header, "points.csv": self.points_header,
                   "index.csv": self.index_header, "events.csv": self.events_header}
        self.missing_columns = {}
        for name, (required, allowed) in CSV_COLUMNS.items():
            header = headers[name]
            if name not in self.names:
                # A missing file is named by check_files.
                continue
            if not header:
                self.problems.append(f"{name} is empty: not even its header")
                continue
            missing = [column for column in required if column not in header]
            unknown = [column for column in header if column not in required and column not in allowed]
            twice = sorted(set(column for column in header if header.count(column) > 1))
            self.missing_columns[name] = missing
            if missing:
                self.problems.append(f"{name} lacks the column(s) protocol.md gives it: {', '.join(missing)}")
            if unknown:
                self.problems.append(f"{name} has column(s) protocol.md does not give it: "
                                     f"{', '.join(column or '(no name)' for column in unknown)}")
            if twice:
                self.problems.append(f"{name} names a column twice: {', '.join(twice)}")

    def read_table(self, name):
        """A CSV file's header and rows. A last line without its line end was cut while it was
        written: it is left out, as the board's own recovery cuts a file back to its last whole
        line (protocol.md, "After a stop or a reset"), and said."""
        if name not in self.names:
            return [], []
        try:
            data = self.files.read(name)
        except OSError as error:
            self.problems.append(f"{name} could not be read: {error}")
            return [], []
        if data and not data.endswith(b"\n"):
            self.problems.append(f"{name}'s last line is cut short, without its line end: left out")
            data = data[:data.rfind(b"\n") + 1]
        try:
            return read_csv(data)
        except csv.Error as error:
            self.problems.append(f"{name} could not be read: {error}")
            return [], []

    def find_dry_run(self):
        """**Whether this is a dry run, and every mark that says so** (the engine's design, "The
        dry run"): config.json's `dry_run` decides when it has one; without it, README.txt's first
        line or points.csv's `dry_run` flag. The id's `_dry_` after its date and time never decides
        alone, as a name may begin with `dry_`. A README.txt or a flag that disagrees with
        config.json is a file problem; an id that does, a note."""
        flag = self.config.get("dry_run") if "dry_run" in self.config else None
        said = None
        if flag is True or (isinstance(flag, str) and flag.strip().lower() == "yes"):
            said = True
        elif flag is False or (isinstance(flag, str) and flag.strip().lower() == "no"):
            said = False
        elif "dry_run" in self.config:
            self.problems.append(f"config.json's dry_run is {json.dumps(flag)}, neither yes nor no")
        readme_says = self.readme_first_line.upper().startswith("DRY RUN")
        flagged = sum(1 for row in self.rows if "dry_run" in row.flags)
        flags_say = flagged > 0
        id_says = bool(DRY_RUN_ID.match(self.id))
        dry_run = said if said is not None else (readme_says or flags_say)
        marks = []
        if said:
            marks.append('config.json says "dry_run": "yes"')
        if readme_says:
            marks.append("README.txt opens with DRY RUN")
        if flags_say:
            marks.append("points.csv's rows carry the dry_run flag")
        if id_says:
            marks.append("its id has _dry_ after its date and time")
        words = "a dry run" if dry_run else "not a dry run"
        decided_by = "config.json says" if said is not None else "README.txt and points.csv's flags say"
        # A missing README.txt or an empty points.csv is named elsewhere, and marks nothing here.
        if "README.txt" in self.names and readme_says != dry_run:
            self.problems.append(f"README.txt's first line {'says' if readme_says else 'does not say'} DRY RUN, where "
                                 f"{decided_by} it is {words}")
        if self.rows and (flags_say != dry_run or (dry_run and flagged < len(self.rows))):
            self.problems.append(f"{flagged} of points.csv's {len(self.rows)} rows carry the dry_run flag, where "
                                 f"{decided_by} it is {words}")
        if id_says != dry_run:
            self.notes.append(f"its id {'has' if id_says else 'lacks'} a dry run's _dry_ after its date and time, "
                              f"where {decided_by} it is {words}"
                              + (": its name begins with dry_" if id_says else ""))
        return dry_run, marks

    def parameter(self, name, default=None):
        """A parameter the experiment ran with, from config.json; `default` when it is not set."""
        value = number(self.parameters.get(name)) if name in self.parameters else None
        return default if value is None else value

    def parameter_given(self, name):
        """Whether config.json gives the parameter at all, even as null: an experiment's
        config.json holds every kept parameter, so one left out means the file cannot say."""
        return name in self.parameters


def microphone_offsets(config, readable=True):
    """**Each position's offset in dB from the swap test**, which points.csv's levels have taken
    off, where they come from, and whether config.json can say them at all. protocol.md puts them
    in config.json's `calibration` without naming the member, so the usual shapes are looked for: a
    member of `calibration` whose name says offset and which holds the positions,
    `calibration.microphones.<position>.offset_db`, or `<position>_offset_db`. None found: 0 dB, as
    the firmware assumes until the swap test is done. No config.json to read, or a `calibration`
    that is not an object: unknown, and no level can be checked."""
    calibration = config.get("calibration")
    offsets = {position: 0.0 for position in POSITIONS}
    if not readable:
        return offsets, "unknown: no config.json could be read", False
    if "calibration" in config and not isinstance(calibration, dict):
        return offsets, "unknown: config.json's calibration is not an object", False
    if not isinstance(calibration, dict):
        return offsets, "none in config.json: 0 dB assumed", True
    for key, value in calibration.items():
        if "offset" in key and isinstance(value, dict) and any(position in value for position in POSITIONS):
            for position in POSITIONS:
                found = number(value.get(position))
                if found is not None:
                    offsets[position] = found
            return offsets, f"config.json's calibration.{key}", True
    microphones = calibration.get("microphones")
    if isinstance(microphones, dict) and any(isinstance(microphones.get(position), dict) for position in POSITIONS):
        for position in POSITIONS:
            entry = microphones.get(position)
            if isinstance(entry, dict) and number(entry.get("offset_db")) is not None:
                offsets[position] = number(entry.get("offset_db"))
        return offsets, "config.json's calibration.microphones", True
    found_any = False
    for position in POSITIONS:
        found = number(calibration.get(f"{position}_offset_db"))
        if found is not None:
            offsets[position] = found
            found_any = True
    if found_any:
        return offsets, "config.json's calibration.<position>_offset_db", True
    return offsets, "none in config.json's calibration: 0 dB assumed", True


# --- the window rules and the means (doc/protocol.md, "Analysis") -------------------------------------


def cell_counts(start_us, end_us, ready_us):
    """An HX711 sample ready at `ready_us` counts: at least 100 ms after the start, and by the end."""
    return (ready_us >= start_us + CELL_COVERS_US) & (ready_us <= end_us)


def ina226_counts(start_us, end_us, ready_us):
    """An INA226 result counts: ready at least 68 ms after the start, and by the end."""
    return (ready_us >= start_us + INA226_COVERS_US) & (ready_us <= end_us)


def line_counts(start_us, end_us, line_us, period_us):
    """A telemetry line's speed and wake count: the line at least one period after the start, as
    it covers the period before it, and by the end."""
    return (line_us >= start_us + period_us) & (line_us <= end_us)


def inside(start_us, end_us, time_us):
    """An ESC packet or a room read counts inside [start, end)."""
    return (time_us >= start_us) & (time_us < end_us)


def exact_moments(values):
    """**A mean and a standard deviation over the values themselves (n)**, from whole counts
    exactly, as the board's `Moments`: n² × variance = n Σx² − (Σx)², in Python's integers, which
    do not overflow, then one division."""
    whole = [int(value) for value in values]
    count = len(whole)
    if count == 0:
        return None, None
    total = sum(whole)
    squares = sum(value * value for value in whole)
    return total / count, math.sqrt(max(count * squares - total * total, 0) / (count * count))


class NotChecked:
    """**A value the analyzer cannot work out, with the reason**: never a disagreement. One
    `by_design` is never there to check, as a dry run's simulated speed; any other is a number the
    files should have given, and leaves the check partly done."""

    def __init__(self, reason, by_design=False):
        self.reason = reason
        self.by_design = by_design


def zero_value(last_zero, name):
    """**The last zero's `name`** -- its cell mean, idle current or wake as read -- for the rows
    reckoned from it: a number; None when there is none (no zero yet in this boot, or none of that
    sensor); a `NotChecked` when the zero could not be worked out, as no number may be made of it."""
    if last_zero is None:
        return None
    if isinstance(last_zero, NotChecked):
        return last_zero
    value = last_zero.get(name)
    if isinstance(value, NotChecked):
        return NotChecked(f"the zero it is reckoned from could not be worked out ({value.reason})")
    return value


def recompute_window(row, experiment, lines, last_zero):
    """**A window's means from telemetry.csv**, by protocol.md's rules, against `last_zero`, the
    last zero's means as the analyzer found them (decision D2): a dict of numbers; None when the
    board had no zero yet in this boot; a `NotChecked` when that zero could not be worked out. Each
    value is a number, None for none, or a `NotChecked` when the files cannot say."""
    columns = lines  # this boot's lines, each telemetry.csv column cut to them
    start, end = row.start_us, row.end_us
    period_us = experiment.parameter("telemetry_period_ms", DEFAULT_TELEMETRY_PERIOD_MS) * 1000.0
    found = {}

    # The cell: each sample by its own ready time.
    ready = columns["cell_time_us"]
    raw = columns["cell_raw"]
    chosen = ~numpy.isnan(ready) & ~numpy.isnan(raw) & cell_counts(start, end, ready)
    found["samples"] = int(numpy.sum(chosen))
    cell_mean, cell_deviation = exact_moments(raw[chosen])
    found["cell_mean"] = cell_mean
    found["cell_deviation"] = cell_deviation
    counts_per_gram = experiment.parameter("counts_per_gram")
    if cell_mean is None:
        found["thrust_g"] = None
    elif counts_per_gram is None and not experiment.parameter_given("counts_per_gram"):
        # Not null, as a cell never calibrated has it, but absent: config.json cannot say.
        found["thrust_g"] = NotChecked("config.json gives no counts_per_gram")
    elif counts_per_gram is None or counts_per_gram == 0:
        found["thrust_g"] = None
    elif isinstance(zero_value(last_zero, "cell_mean"), NotChecked):
        found["thrust_g"] = zero_value(last_zero, "cell_mean")
    elif zero_value(last_zero, "cell_mean") is None:
        found["thrust_g"] = None
    else:
        # thrust = (zero − raw) ÷ counts_per_gram, as thrust unloads the cell (protocol.md, Steps).
        found["thrust_g"] = (zero_value(last_zero, "cell_mean") - cell_mean) / counts_per_gram

    # The INA226: sums of register steps, exact, scaled once.
    ready = columns["ina226_time_us"]
    bus = columns["ina226_bus_raw"]
    shunt = columns["ina226_shunt_raw"]
    chosen = ~numpy.isnan(ready) & ~numpy.isnan(bus) & ~numpy.isnan(shunt) & ina226_counts(start, end, ready)
    results = int(numpy.sum(chosen))
    shunt_milliohm = experiment.parameter("shunt_milliohm", DEFAULT_SHUNT_MILLIOHM)
    if results == 0:
        found["supply_v"] = found["current_a"] = found["power_w"] = None
    else:
        buses = [int(value) for value in bus[chosen]]
        shunts = [int(value) for value in shunt[chosen]]
        found["supply_v"] = sum(buses) / results * BUS_VOLTS_PER_STEP
        if shunt_milliohm > 0:
            amperes_per_step = SHUNT_VOLTS_PER_STEP * 1000.0 / shunt_milliohm
            found["current_a"] = sum(shunts) / results * amperes_per_step
            products = sum(value * other for value, other in zip(buses, shunts))
            found["power_w"] = products / results * BUS_VOLTS_PER_STEP * amperes_per_step
        else:
            found["current_a"] = found["power_w"] = None
    idle_a = zero_value(last_zero, "current_a")
    if found["power_w"] is None or found["supply_v"] is None:
        found["power_less_idle_w"] = None
    elif isinstance(idle_a, NotChecked):
        found["power_less_idle_w"] = idle_a
    elif idle_a is None:
        found["power_less_idle_w"] = None
    else:
        found["power_less_idle_w"] = found["power_w"] - found["supply_v"] * idle_a

    # The lines: the speed weighted by good replies, the wake, the throttle_limited flag.
    times = columns["time_us"]
    in_lines = ~numpy.isnan(times) & line_counts(start, end, times, period_us)
    pole_pairs = experiment.parameter("pole_pairs")
    electrical = columns["electrical_rpm"]
    good = columns["good_replies"]
    if experiment.dry_run:
        found["rpm"] = NotChecked("a dry run's speeds are simulated, and telemetry.csv holds the ESC's own zero",
                                  by_design=True)
    elif pole_pairs is None or pole_pairs <= 0:
        found["rpm"] = NotChecked("config.json has no pole_pairs")
    else:
        chosen = in_lines & ~numpy.isnan(electrical) & ~numpy.isnan(good) & (good > 0)
        weights = float(numpy.sum(good[chosen]))
        found["rpm"] = float(numpy.sum(electrical[chosen] / pole_pairs * good[chosen])) / weights if weights > 0 else None
    # The throttle the speed loop gave, over the same lines: kv's fit takes it (protocol.md, "The
    # base"). points.csv has no throttle column, so it is worked out here alone and compared with
    # nothing.
    throttle = columns["throttle"]
    chosen = in_lines & ~numpy.isnan(throttle)
    found["throttle"] = float(numpy.mean(throttle[chosen])) if numpy.any(chosen) else None
    wake = columns["wake_pa"]
    chosen = in_lines & ~numpy.isnan(wake)
    if numpy.any(chosen):
        values = wake[chosen]
        read_pa = float(numpy.mean(values))
        found["wake_deviation_pa"] = float(numpy.std(values))
        found["wake_read_pa"] = read_pa
        zero_pa = zero_value(last_zero, "wake_read_pa")
        if row.kind == "dwell" and isinstance(zero_pa, NotChecked):
            found["wake_pa"] = zero_pa
        elif row.kind == "dwell":
            found["wake_pa"] = read_pa - zero_pa if zero_pa is not None else None
        else:
            # A zero's and the silence's wake is the mean as read (protocol.md, points.csv).
            found["wake_pa"] = read_pa
    else:
        found["wake_pa"] = found["wake_deviation_pa"] = found["wake_read_pa"] = None
    found["throttle_limited"] = any("throttle_limited" in experiment.telemetry.flags[position]
                                    for position in numpy.nonzero(in_lines)[0] + lines["offset"])

    # The ESC's packets, inside [start, end).
    arrived = columns["esc_time_us"]
    temperature = columns["esc_temperature_c"]
    chosen = ~numpy.isnan(arrived) & ~numpy.isnan(temperature) & inside(start, end, arrived)
    found["esc_temperature_c"] = float(numpy.mean(temperature[chosen])) if numpy.any(chosen) else None
    volts = columns["esc_voltage_mv"]
    amperes = columns["esc_current_ma"]
    with_voltage = ~numpy.isnan(arrived) & ~numpy.isnan(volts) & inside(start, end, arrived)
    with_current = ~numpy.isnan(arrived) & ~numpy.isnan(amperes) & inside(start, end, arrived)
    found["esc_voltage_v"] = float(numpy.mean(volts[with_voltage])) / 1000.0 if numpy.any(with_voltage) else None
    found["esc_current_a"] = float(numpy.mean(amperes[with_current])) / 1000.0 if numpy.any(with_current) else None
    return found


# --- the check ------------------------------------------------------------------------------------------


def allowed_difference(quantity, recomputed):
    """**How far the board's printed number may sit from the analyzer's** (analysis.md, "The
    analyzer"): 0.01 % or 0.001 of the unit near zero, plus half the last digit the board printed,
    as it rounded there; a level 0.01 dB; a count nothing."""
    _, how, places = QUANTITIES[quantity]
    if how == "count":
        return 0.0
    if how == "level":
        return LEVEL_TOLERANCE_DB
    if how == "rate":
        return 0.5
    allowed = max(RELATIVE_TOLERANCE * abs(recomputed), NEAR_ZERO_TOLERANCE)
    if places is not None:
        allowed += 0.5 * 10.0 ** -places
    return allowed


def compare(experiment, row, quantity, board, recomputed):
    """**One comparison**: agrees, disagrees, both empty, or not checked, with the numbers behind
    it. "Both empty" -- a part that was missing, empty in points.csv and in the files alike -- is
    consistent, but no number was compared, so it is counted apart."""
    entry = {"experiment": experiment.id, "where": row.label, "row": row.number, "quantity": quantity,
             "points_csv": board, "recomputed": None, "difference": None, "allowed": None,
             "verdict": "agrees", "reason": "", "by_design": False}
    if isinstance(recomputed, NotChecked):
        entry["verdict"] = "not checked"
        entry["reason"] = recomputed.reason
        entry["by_design"] = recomputed.by_design
        return entry
    entry["recomputed"] = recomputed
    if board is None and recomputed is None:
        entry["verdict"] = "both empty"
        entry["reason"] = "empty in points.csv and in the files alike"
        return entry
    if board is None:
        entry["verdict"] = "disagrees"
        entry["reason"] = "points.csv is empty where the files give a value"
        return entry
    if recomputed is None:
        entry["verdict"] = "disagrees"
        entry["reason"] = "points.csv has a value where the files give none"
        return entry
    entry["difference"] = board - recomputed
    entry["allowed"] = allowed_difference(quantity, recomputed)
    # A whisker over the allowance: the comparison itself is in binary floating point.
    if abs(entry["difference"]) > entry["allowed"] * (1.0 + 1e-9) + 1e-12:
        entry["verdict"] = "disagrees"
    return entry


def describe(entry):
    """**A disagreement in words**, naming its window and its quantity."""
    unit = QUANTITIES.get(entry["quantity"], ("",))[0]
    board = entry["points_csv"]
    recomputed = entry["recomputed"]
    if entry["verdict"] == "not checked":
        return f"{entry['where']}: {entry['quantity']} not checked: {entry['reason']}"
    if entry["quantity"].startswith("flags"):
        return f"{entry['where']}: {entry['quantity']}: points.csv {'has' if board else 'lacks'} it, and {entry['reason']}"
    if board is None or recomputed is None:
        shown_board = "empty" if board is None else format_number(board)
        shown_recomputed = "none" if recomputed is None else format_number(recomputed)
        return (f"{entry['where']}: {entry['quantity']}: points.csv {shown_board}, the files {shown_recomputed} "
                f"({entry['reason']})")
    share = ""
    if recomputed != 0 and QUANTITIES[entry["quantity"]][1] == "mean":
        share = f", {abs(entry['difference']) / abs(recomputed) * 100.0:.3g} %"
    return (f"{entry['where']}: {entry['quantity']}: points.csv {format_number(board)} {unit}, recomputed "
            f"{format_number(recomputed)} {unit} ({format_number(entry['difference'])} {unit}{share}; "
            f"allowed {format_number(entry['allowed'])})")


def format_number(value):
    """A number for a sentence or a table: up to seven significant digits, no exponent below 10⁹."""
    if value is None:
        return ""
    if isinstance(value, bool):
        return "yes" if value else "no"
    if isinstance(value, int):
        return str(value)
    if not math.isfinite(value):
        return ""
    if value == 0:
        return "0"
    magnitude = math.floor(math.log10(abs(value)))
    if magnitude >= 9 or magnitude <= -5:
        return f"{value:.6e}"
    places = max(0, 6 - magnitude)
    text = f"{value:.{places}f}"
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    return text


def flag_entry(experiment, row, flag, board_has, files_say, reason):
    """A comparison of one of points.csv's flags with what the files say it should be."""
    entry = {"experiment": experiment.id, "where": row.label, "row": row.number, "quantity": f"flags ({flag})",
             "points_csv": board_has, "recomputed": files_say, "difference": None, "allowed": None,
             "verdict": "agrees" if board_has == files_say else "disagrees", "reason": reason, "by_design": False}
    return entry


# --- one experiment's analysis ------------------------------------------------------------------------


class Analysis:
    """**Everything the analyzer found**: each experiment's result, each loose recording's."""

    def __init__(self):
        self.experiments = []
        self.recordings = []
        self.problems = []
        self.notes = []
        self.settings = {}
        self.inputs = []
        self.made = datetime.datetime.now().astimezone().isoformat(timespec="seconds")


def expected_audio_name(row, position):
    """**A window's file by protocol.md's names**, `_retry<k>` after the sweep from its first retry
    (the crate's files.rs, decision D3): `audio/sweep2_down_07_plane.wav`, `audio/silence_top.wav`,
    `audio/silence_after_top.wav`; position None for the vibration file. Each silence is named by
    its kind: the silence after never takes the silence's names, as the board deletes a file of the
    same name before it renames one into place."""
    if row.kind in SILENCES:
        stem = row.kind
    else:
        retry = f"_retry{row.attempt - 1}" if row.attempt and row.attempt > 1 else ""
        index = f"{row.index:02d}" if row.index is not None else "xx"
        stem = f"sweep{row.sweep}{retry}_{row.leg}_{index}"
    if position is None:
        return f"vibration/{stem}.wav"
    return f"audio/{stem}_{position}.wav"


def check_files(experiment):
    """**index.csv against the files present**, and the files protocol.md's folder holds."""
    for name in EXPECTED_FILES:
        # config.json read from config.json.new is named once, where it was read.
        if name not in experiment.names and not (name == "config.json" and experiment.config_source):
            experiment.problems.append(f"{name} is missing")
    indexed = set()
    windows = {}
    for row in experiment.rows:
        if row.has_window():
            windows.setdefault((row.start_us, row.end_us), row)
    for position, entry in enumerate(experiment.index_rows, start=1):
        name = entry.get("file", "").strip()
        if not name:
            experiment.problems.append(f"index.csv row {position} names no file")
            continue
        indexed.add(name)
        if name not in experiment.names:
            experiment.problems.append(f"index.csv names {name}, which is not in the folder")
        source = entry.get("microphone", "").strip()
        if source not in POSITIONS and source != "vibration":
            experiment.problems.append(f"index.csv's {name}: microphone {source or 'empty'} is not top, plane, "
                                       "bottom or vibration")
        start_us = whole_number(entry.get("start_us"))
        end_us = whole_number(entry.get("end_us"))
        row = windows.get((start_us, end_us))
        if row is None:
            experiment.problems.append(f"index.csv's {name}: no window of points.csv runs from {start_us} to {end_us}")
            continue
        expected = expected_audio_name(row, None if source == "vibration" else source)
        if name != expected:
            experiment.problems.append(f"index.csv's {name} belongs to {row.label}, whose file is named {expected}")
        if number(entry.get("target_rpm")) != row.target_rpm:
            experiment.problems.append(f"index.csv's {name}: target {entry.get('target_rpm')} where points.csv has "
                                       f"{row.row.get('target_rpm')}")
        # index.csv's speed is the window's, printed as points.csv prints it: the two agree.
        index_rpm = number(entry.get("rpm"))
        points_rpm = row.board.get("rpm")
        apart = (index_rpm is None) != (points_rpm is None)
        if index_rpm is not None and points_rpm is not None:
            apart = abs(index_rpm - points_rpm) > max(RELATIVE_TOLERANCE * abs(points_rpm), NEAR_ZERO_TOLERANCE)
        if apart:
            experiment.problems.append(f"index.csv's {name}: speed {entry.get('rpm') or 'empty'} where points.csv has "
                                       f"{row.row.get('rpm') or 'empty'}")
        for field, value in (("sweep", row.sweep), ("leg", row.leg), ("point", row.index)):
            if field in experiment.index_header:
                given = entry.get(field, "").strip()
                expected_text = None if value is None else str(value)
                if (given or None) != expected_text:
                    experiment.problems.append(f"index.csv's {name}: {field} {given or 'empty'} where points.csv has "
                                               f"{expected_text or 'empty'}")
    for name in sorted(experiment.names):
        # A file is written as <name>.new and renamed once whole: one left over was cut by a reset.
        if name == "config.json.new" and experiment.config_source == "config.json.new":
            continue
        if name.endswith(".new"):
            experiment.problems.append(f"{name}: a file a reset cut while it was written")
            continue
        folder = name.split("/")[0]
        if folder in ("audio", "vibration") and "/" in name and name.lower().endswith(".wav") and name not in indexed:
            experiment.problems.append(f"{name} is in the folder and not in index.csv")
    # Each level in points.csv needs its file; each file its level.
    for row in experiment.rows:
        if not row.records() or not row.has_window():
            continue
        for position in POSITIONS:
            quantity = f"sound_{position}_dba"
            name = file_for(experiment, row, position)
            if row.board.get(quantity) is not None and name is None:
                experiment.problems.append(f"{row.label}: points.csv has the {position} microphone's level, "
                                           "and no file holds its recording")
        if row.board.get("vibration_x_mg") is not None and file_for(experiment, row, None) is None:
            experiment.problems.append(f"{row.label}: points.csv has the vibration's numbers, and no file holds "
                                       "its recording")


def file_for(experiment, row, position):
    """**The file of a window's recording**: index.csv's row for it, else protocol.md's name if
    that file is there; None when there is none. `position` None for the vibration."""
    source = "vibration" if position is None else position
    if not row.has_window():
        # An empty window would match index.csv's rows with empty windows: none is this row's.
        return None
    for entry in experiment.index_rows:
        if (whole_number(entry.get("start_us")) == row.start_us and whole_number(entry.get("end_us")) == row.end_us
                and entry.get("microphone", "").strip() == source):
            name = entry.get("file", "").strip()
            return name if name in experiment.names else None
    name = expected_audio_name(row, position)
    return name if name in experiment.names else None


def analyze_recording(experiment, name, row, position):
    """**One of an experiment's microphone files**: its levels, read as the board read it, and
    the level the check compares: a number, None for a file of zeros, or a `NotChecked` for a file
    the board's filter does not apply to. A format other than protocol.md's mono PCM at 48,000 a
    second is a file problem; a depth other than 24 bits only a note, as any depth reads at the
    board's scale."""
    record = {"experiment": experiment.id, "file": name, "position": position, "window": row.label,
              "notes": []}
    try:
        wav = read_wav(experiment.files.read(name))
    except (ValueError, OSError, struct.error) as error:
        experiment.problems.append(f"{name}: not a WAV file the analyzer reads ({error})")
        record["notes"].append(str(error))
        return record, NotChecked("its file could not be read")
    record.update({"frames": wav.frames, "rate_hz": wav.rate_hz, "bits": wav.bits, "channels": wav.channels,
                   "seconds": wav.frames / wav.rate_hz})
    record["notes"] += wav.notes
    if wav.data_offset != WAV_HEADER_BYTES:
        record["notes"].append(f"its samples start at byte {wav.data_offset}, not protocol.md's {WAV_HEADER_BYTES}")
    if (wav.format_code, wav.channels, wav.rate_hz) != (1, 1, SAMPLE_RATE_HZ):
        experiment.problems.append(f"{name}: {wav.channels} channel(s) of {wav.bits} bits at {wav.rate_hz} a second, "
                                   f"format {wav.format_code}, where protocol.md's audio is mono 24-bit PCM at 48,000")
    elif wav.bits != 24:
        record["notes"].append(f"{wav.bits}-bit samples, read at the board's 24-bit scale")
    expected_frames = round((row.end_us - row.start_us) * SAMPLE_RATE_HZ / 1e6)
    if wav.rate_hz == SAMPLE_RATE_HZ and wav.frames != expected_frames:
        record["notes"].append(f"{wav.frames} frames, where the window is {expected_frames} long")
    levels = sound_levels(wav.counts(0), wav.rate_hz)
    record.update(levels)
    offset = experiment.offsets_db.get(position, 0.0)
    record["offset_db"] = offset
    record["a_weighted_less_offset_db"] = levels["a_weighted_db"] - offset if levels["a_weighted_db"] is not None else None
    for note in record["notes"]:
        experiment.notes.append(f"{name}: {note}")
    if wav.rate_hz != SAMPLE_RATE_HZ:
        return record, NotChecked(f"its file is at {wav.rate_hz} samples a second, and the board's filter is for "
                                  "48,000")
    if not experiment.offsets_known:
        return record, NotChecked(f"the microphones' offsets are {experiment.offsets_source}")
    return record, record["a_weighted_less_offset_db"]


def analyze_vibration(experiment, name):
    """**One of an experiment's vibration files**, summarised as the board summarises it, and the
    reason none could be: (summary, None) or (None, reason). A file other than protocol.md's four
    channels of 16-bit PCM is a file problem."""
    try:
        wav = read_wav(experiment.files.read(name))
    except (ValueError, OSError, struct.error) as error:
        experiment.problems.append(f"{name}: not a WAV file the analyzer reads ({error})")
        return None, "its vibration file could not be read"
    if (wav.format_code, wav.channels, wav.bits) != (1, 4, 16):
        experiment.problems.append(f"{name}: {wav.channels} channel(s) of {wav.bits} bits, format {wav.format_code}, "
                                   "where protocol.md's vibration file is 4 channels of 16-bit PCM")
        return None, "its file is not 4 channels of 16 bits"
    scale = number(experiment.config.get("vibration_scale")) or DEFAULT_VIBRATION_COUNTS_PER_G
    summary = vibration_summary(wav, scale)
    if summary["repeated_samples"]:
        experiment.notes.append(f"{name}: the counter repeats {summary['repeated_samples']} time(s)")
    return summary, None


def boots_from_events(events):
    """**The boots events.csv records** (the engine's design, 2.4.4 and 2.5): the boot's recovery
    appends a `boot` row to an interrupted experiment's events.csv, and Retry by id writes `event
    kind=retry` in the boot that resumes it, its text naming what it runs. Returns how many boots
    wrote the experiment's lines and rows -- the first, and each later one with a retry -- and, for
    each later one, what its rows begin with: ("sweep", n, attempt), ("silence",), ("silence_after",),
    ("nothing",) for a retry that found every window kept and wrote no row, or None when the text
    says none of them."""
    segments = [[]]
    for event in events:
        if event.get("kind", "").strip() == "boot":
            segments.append([])
        else:
            segments[-1].append(event)
    beginnings = []
    for segment in segments[1:]:
        retries = [event for event in segment if event.get("kind", "").strip() == "event"
                   and re.search(r"\bkind=retry\b", event.get("text", ""))]
        if retries:
            beginnings.append(retry_beginning(retries[0].get("text", "")))
    return 1 + len(beginnings), beginnings


def retry_beginning(line):
    """**What a retry's `event` line says it runs**, as the crate words it (sequence.rs,
    `retry_words`): "sweep 2 of 3, attempt 2, after a reset", "the silence first, as none was
    kept", "the silence after, as none was kept" when every sweep had run, or "nothing left to run,
    the silence after kept"; None for any other wording."""
    text = line.split("text=", 1)[1] if "text=" in line else ""
    sweep = re.match(r"\s*sweep (\d+) of \d+(?:, attempt (\d+))?", text)
    if sweep:
        return ("sweep", int(sweep.group(1)), int(sweep.group(2) or 1))
    # Each wording by its own opening words: "the silence first" and "the silence after" share
    # their first two, so neither is matched by "the silence" alone.
    words = text.strip()
    if words.startswith("the silence first"):
        return ("silence",)
    if words.startswith("the silence after"):
        return ("silence_after",)
    if words.startswith("nothing left to run"):
        return ("nothing",)
    return None


def boot_first_rows(rows, beginnings):
    """**The row each later boot's rows begin with**, by what its retry runs: the first row after
    the last boot's of that sweep and attempt, the silence, or the silence after. A boot that found
    nothing left to run wrote no row, and is passed over. None when one cannot be found in order,
    as with protocol.md's columns alone, which have no `attempt`."""
    firsts = []
    position = 0
    for beginning in beginnings:
        if beginning is None:
            return None
        if beginning[0] == "nothing":
            # Its retry found the silence after kept and the run done: no row begins there.
            continue
        found = None
        for number in range(position, len(rows)):
            row = rows[number]
            if beginning[0] == "silence" and row.kind == "silence":
                found = number
            elif beginning[0] == "silence_after" and row.kind == "silence_after":
                found = number
            elif beginning[0] == "sweep" and (row.sweep, row.attempt) == beginning[1:] and row.kind != "silence":
                found = number
            if found is not None:
                break
        if found is None or found == 0:
            return None
        firsts.append(found)
        position = found + 1
    return firsts


def assign_runs(rows, spans, ordered, firsts, strictness, empty_runs=frozenset()):
    """**The runs of lines each row may belong to**, over every assignment that keeps the rules;
    a row with one is placed, one with several is not. The rules, `strictness` 3 to 0 dropping the
    last first: a row's run never comes before the row before's (a boot's rows follow the last
    boot's in the file); its run's lines begin before its window opens (a boot's lines begin at its
    Start or its retry, before its windows); and, but for its run's last row, whose closing lines a
    reset may have lost, go on past its end. (2) Rows of one run follow each other: ordered, as
    decision D2 writes them, each opens after the one before ended; else they never overlap. (3) A
    row the retries name as a boot's first begins a new run, and a run in `empty_runs`, a boot's
    whose retry found nothing left to run, holds no row. A dynamic programme over the rows: which
    runs are reachable from the first row (`forward`) and can reach the last (`backward`)."""
    count = len(rows)
    runs = len(spans)

    def opens(number, run):
        if strictness >= 3 and run in empty_runs:
            # That boot wrote a few lines and no row: no window opens in its run.
            return False
        return spans[run][0] <= rows[number].start_us

    def holds(number, run):
        return opens(number, run) and spans[run][1] > rows[number].end_us

    def together(number):
        if strictness >= 3 and number + 1 in firsts:
            return False
        if strictness < 2:
            return True
        current, following = rows[number], rows[number + 1]
        if ordered:
            return following.start_us >= current.end_us
        return following.start_us >= current.end_us or following.end_us <= current.start_us

    def step(number, run, next_run):
        """Row `number` in `run`, the next row in `next_run`."""
        if next_run == run:
            # Not its run's last row: its closing lines must be there.
            return together(number) and (holds(number, run) if strictness >= 1 else opens(number, run))
        return next_run > run and opens(number, run)

    forward = [[True] * runs] + [[False] * runs for _ in range(count - 1)]
    for number in range(count - 1):
        for next_run in range(runs):
            forward[number + 1][next_run] = any(forward[number][run] and step(number, run, next_run)
                                                for run in range(runs))
    backward = [[False] * runs for _ in range(count)]
    backward[count - 1] = [opens(count - 1, run) for run in range(runs)]
    for number in range(count - 2, -1, -1):
        for run in range(runs):
            backward[number][run] = any(step(number, run, next_run) and backward[number + 1][next_run]
                                        for next_run in range(runs))
    return [[run for run in range(runs) if forward[number][run] and backward[number][run]] for number in range(count)]


def place_rows(experiment, ordered=True):
    """**Each row's boot**: the run of telemetry.csv's lines -- split where the clock goes back --
    its window's means come from. One run: every row is in it. More: [`assign_runs`] keeps the
    placements every rule allows, and a row more than one run could hold is not placed, never worked
    out from another boot's lines. The rules are dropped one by one, the retries' first, should
    the files allow no placement at all under them. Notes say what was found."""
    telemetry = experiment.telemetry
    rows = [row for row in experiment.rows if row.has_window()]
    boots, beginnings = boots_from_events(experiment.events)
    runs = len(telemetry.segments)
    # Where each later boot's rows begin, by its retry: the board begins each boot without a zero.
    first_numbers = boot_first_rows(rows, beginnings) if boots > 1 else None
    experiment.boot_starts = {rows[index].number for index in first_numbers} if first_numbers else set()
    if runs == 0:
        for row in rows:
            row.placement = "telemetry.csv has no lines"
            row.candidates = []
        return
    if runs == 1:
        for row in rows:
            row.segment = 0
            row.candidates = [0]
        if boots > 1:
            experiment.notes.append(f"events.csv records {boots} boots that wrote lines, and telemetry.csv's clock "
                                    "never goes back: each boot's clock ran past the last's, so their lines are taken as "
                                    "one run, and a window whose lines a boot breaks is not checked")
        return
    # A row with no run whose lines begin before it opened can be in none, and is set aside first.
    possible_runs = [[run for run in range(runs) if telemetry.spans[run][0] <= row.start_us] for row in rows]
    chained = [row for row, choices in zip(rows, possible_runs) if choices]
    for row, choices in zip(rows, possible_runs):
        if not choices:
            row.placement = "no boot's lines in telemetry.csv begin before this window opened"
            row.candidates = []
    # The retries say where each boot's rows begin, when events.csv names as many boots as runs,
    # and which boot found nothing left to run: its few lines, the k-th run for the k-th boot, hold
    # no window, which would otherwise make the last row's boot one two runs could hold.
    firsts = None
    empty_runs = set()
    if boots == runs:
        if experiment.boot_starts:
            firsts = [number for number, row in enumerate(chained) if row.number in experiment.boot_starts]
        # enumerate from 1: the first later boot's lines are the second run, run 1.
        for run, beginning in enumerate(beginnings, start=1):
            if beginning == ("nothing",):
                empty_runs.add(run)
    placements = []
    strictness = 3
    while chained:
        placements = assign_runs(chained, telemetry.spans, ordered, set(firsts or ()), strictness, empty_runs)
        if placements and placements[0]:
            break
        strictness -= 1
        if strictness < 0:
            break
    descents = sum(1 for before, after in zip(chained, chained[1:]) if after.start_us < before.start_us)
    for row, choices in zip(chained, placements):
        row.candidates = choices
        if len(choices) == 1:
            row.segment = choices[0]
        else:
            row.placement = ("the boots cannot be told apart: telemetry.csv and points.csv name no boot, and "
                             f"{len(choices)} boots' lines could hold this window")
    placed = sum(1 for row in rows if row.segment is not None)
    retries_say = ""
    if firsts:
        retries_say += ", and where each later one begins"
    if empty_runs:
        retries_say += ", and which found nothing left to run"
    experiment.notes.append(
        f"the board's clock went back {runs - 1} time(s) in telemetry.csv and {descents} in points.csv; events.csv "
        f"records {boots} boot(s) that wrote lines{retries_say}: "
        f"{placed} of {len(rows)} windows placed in their boot. Neither file names a line's or a row's boot: a boot "
        "column, or times re-based onto the first boot, would place every window")
    if boots != runs:
        experiment.notes.append(f"events.csv records {boots} boot(s) that wrote lines, telemetry.csv's clock {runs}")
    if strictness < 3 and chained:
        experiment.notes.append("the windows' order, the retries and the boots' lines do not agree under every rule: "
                                "placed under the rules they do agree with")


def window_lines(telemetry, segment, start_us, end_us):
    """**The run of lines a window's means come from**: (the run's columns, None), or (None, the
    reason there is none). The board took the window's means from every telemetry record, so the
    file must hold them all: lines from the last one at or before the start through the first one
    after the end, `sequence` stepping by one between each. A line after the end is there once the
    board could take the means; a step of more is lines dropped (protocol.md, "Telemetry and status
    lines"), which the board's means hold and the file does not; a step back is two boots' lines
    meeting in one run."""
    first, last = telemetry.segments[segment]
    times = telemetry.columns["time_us"][first:last]
    timed = ~numpy.isnan(times)
    before = numpy.nonzero(timed & (times <= start_us))[0]
    after = numpy.nonzero(timed & (times > end_us))[0]
    if len(after) == 0:
        return None, "telemetry.csv ends before this window does: its last lines were lost"
    if len(before) == 0:
        return None, "telemetry.csv's lines of its boot begin after this window opened"
    sequence = telemetry.columns["sequence"][first + before[-1]:first + after[0] + 1]
    steps = numpy.diff(sequence[~numpy.isnan(sequence)])
    if numpy.any(steps <= 0):
        return None, "telemetry.csv's sequence goes back about this window: two boots' lines meet here"
    missing = int(numpy.sum(steps - 1))
    if missing:
        return None, (f"telemetry.csv lacks {missing} line(s) about this window, a gap in sequence: the board's "
                      "means hold them")
    lines = {name: values[first:last] for name, values in telemetry.columns.items()}
    lines["offset"] = first
    return lines, None


def lines_unbroken(telemetry, segment, from_us, to_us):
    """**Whether a run's lines between two moments are all there**: `sequence` stepping by one
    from the last line at or before `from_us` to the first after `to_us`. A gap there may be a boot
    whose clock ran on past the last one's, which no file marks."""
    first, last = telemetry.segments[segment]
    times = telemetry.columns["time_us"][first:last]
    timed = ~numpy.isnan(times)
    before = numpy.nonzero(timed & (times <= from_us))[0]
    after = numpy.nonzero(timed & (times > to_us))[0]
    opening = before[-1] if len(before) else 0
    closing = after[0] if len(after) else last - first - 1
    sequence = telemetry.columns["sequence"][first + opening:first + closing + 1]
    steps = numpy.diff(sequence[~numpy.isnan(sequence)])
    return bool(numpy.all(steps == 1))


def not_checked_entry(experiment, row, quantity, reason):
    """A comparison that could not be made, as compare() records one."""
    return compare(experiment, row, quantity, row.board.get(quantity), NotChecked(reason))


def analyze_experiment(experiment, zero_rule="last"):
    """**One experiment, whole**: its files checked, each window placed in its boot, worked out
    again and compared, the zero line drawn through its zeros, its levels and vibration read from
    their files, and the verdict. With `zero_rule` "line", a dwell's thrust, idle draw and wake are
    held to the zero line, and a boot's rows are taken as written in any order."""
    result = {"comparisons": [], "recordings": []}
    check_files(experiment)
    if not experiment.rows:
        experiment.problems.append("points.csv has no rows: nothing to check")
    telemetry = experiment.telemetry
    if telemetry.count == 0:
        experiment.problems.append("telemetry.csv has no lines: no mean can be checked")
    for row in experiment.rows:
        if not row.has_window():
            experiment.problems.append(f"points.csv row {row.number}: no window (start_us and end_us)")
    place_rows(experiment, ordered=(zero_rule == "last"))
    missing_telemetry = experiment.missing_columns.get("telemetry.csv", [])

    # Every window from telemetry.csv, in points.csv's order, which is the order the windows ended:
    # each row is reckoned from the last zero before it, as the board reckoned it (decision D2), if
    # that zero is of the row's own boot, as the board starts each boot without one.
    last_zero = None
    last_zero_segment = None
    last_zero_end_us = None
    sweep_zeros = []
    counts_per_gram = experiment.parameter("counts_per_gram")
    for row in experiment.rows:
        if not row.has_window():
            row.recomputed = {quantity: NotChecked("points.csv gives no window") for quantity in QUANTITIES}
            if row.kind.startswith("zero"):
                last_zero, last_zero_segment = NotChecked("points.csv gives it no window"), None
            continue
        # A boot began at this row, as its retry names it, or since the last zero, where the clock
        # went back. The board begins each boot without a zero, and its first window is its zero
        # before, the silence when none was kept, or the silence after when every sweep had run
        # (the crate's sequence.rs): that row is reckoned from no zero. Any other row with no zero
        # of its own boot before it is one the crate never writes, and the board's zero for it
        # unknown.
        boot_began = row.number in experiment.boot_starts or (
            row.segment is not None and last_zero_segment is not None and row.segment != last_zero_segment)
        if boot_began and row.kind in ("zero_before", "silence", "silence_after"):
            last_zero, last_zero_segment = None, row.segment
        reckoned_from = last_zero
        if boot_began and row.kind not in ("zero_before", "silence", "silence_after") and last_zero is not None:
            reckoned_from = NotChecked("no zero of its own boot comes before it in points.csv, where the board begins "
                                       "each boot with one")
        # A gap in the lines since the last zero may be a boot whose clock ran on past the last
        # one's, which neither file marks and events.csv may not say: then unknown. A boot's rows
        # begin with a zero before -- Start or a retry, arming, the still, the zero -- so only a
        # zero before can follow one; a line dropped earlier in a leg holds back no later dwell.
        if (row.kind == "zero_before" and isinstance(last_zero, dict) and row.segment is not None
                and not lines_unbroken(telemetry, row.segment, last_zero_end_us, row.start_us)):
            reckoned_from = NotChecked("lines are missing between it and the last zero, where a boot may lie, and "
                                       "the board begins each boot without a zero")
        if row.segment is None:
            lines, reason = None, row.placement
        else:
            lines, reason = window_lines(telemetry, row.segment, row.start_us, row.end_us)
        if lines is not None:
            row.recomputed = recompute_window(row, experiment, lines, reckoned_from)
            row.worked_out = True
            if "flags" not in missing_telemetry:
                files_say = row.recomputed["throttle_limited"]
                result["comparisons"].append(flag_entry(
                    experiment, row, "throttle_limited", "throttle_limited" in row.flags, files_say,
                    "a line counted in the window carries it" if files_say else "no line counted in the window carries it"))
        else:
            row.recomputed = {quantity: NotChecked(reason) for quantity in TELEMETRY_QUANTITIES}
            result["comparisons"].append(not_checked_entry(experiment, row, "flags (throttle_limited)", reason))
        # A quantity whose column telemetry.csv lacks: not checked, whatever came out above.
        for quantities, sources in TELEMETRY_SOURCES.items():
            absent = [source for source in sources if source in missing_telemetry]
            for quantity in quantities if absent else ():
                row.recomputed[quantity] = NotChecked(f"telemetry.csv has no {absent[0]} column")
        if not row.kind.startswith("zero"):
            continue
        # zero_drift, judged at each zero after over its sweep's zeros, as the board judges it: a
        # zero before starts the list, and a zero after both ends it and starts the next sweep's.
        # A zero without the cell's samples is left out, as the board leaves it; one not worked out
        # leaves the judgement unknown.
        cell_mean = row.recomputed.get("cell_mean")
        if row.kind == "zero_before":
            sweep_zeros = []
        if cell_mean is not None:
            sweep_zeros.append(cell_mean)
        if row.kind == "zero_after" and counts_per_gram:
            means = [value for value in sweep_zeros if isinstance(value, float)]
            if len(means) < len(sweep_zeros):
                result["comparisons"].append(not_checked_entry(
                    experiment, row, "flags (zero_drift)", "a zero of its sweep could not be worked out"))
            else:
                spread = (max(means) - min(means)) / abs(counts_per_gram) if means else 0.0
                result["comparisons"].append(flag_entry(
                    experiment, row, "zero_drift", "zero_drift" in row.flags, spread > ZERO_DRIFT_G,
                    f"the sweep's zeros are {spread:.4f} g apart, the limit {ZERO_DRIFT_G} g"))
        if row.kind == "zero_after":
            sweep_zeros = [cell_mean] if cell_mean is not None else []
        if row.worked_out:
            last_zero = {name: row.recomputed.get(name) for name in ("cell_mean", "current_a", "wake_read_pa")}
        else:
            last_zero = NotChecked(f"the zero before it could not be worked out ({reason})")
        last_zero_segment = row.segment
        last_zero_end_us = row.end_us

    # Levels and vibration from their files.
    vibration_quantities = ("vibration_x_mg", "vibration_y_mg", "vibration_z_mg", "vibration_rate_hz", "vibration_lost")
    for row in experiment.rows:
        if not row.has_window():
            continue
        for position in POSITIONS:
            quantity = f"sound_{position}_dba"
            if not row.records():
                row.recomputed[quantity] = None
                continue
            name = file_for(experiment, row, position)
            if name is None:
                if row.board.get(quantity) is not None:
                    row.recomputed[quantity] = NotChecked("no file holds this recording")
                else:
                    row.recomputed[quantity] = None
                continue
            record, level = analyze_recording(experiment, name, row, position)
            record["points_csv_db"] = row.board.get(quantity)
            result["recordings"].append(record)
            row.recomputed[quantity] = level
            row.derived[f"sound_{position}_unweighted_db"] = record.get("unweighted_db")
        name = file_for(experiment, row, None) if row.records() else None
        summary, reason = analyze_vibration(experiment, name) if name else (None, None)
        for quantity in vibration_quantities:
            if reason:
                row.recomputed[quantity] = NotChecked(reason)
            elif summary is None and (row.board.get(quantity) is None or not row.records()):
                row.recomputed[quantity] = None
            elif summary is None:
                row.recomputed[quantity] = NotChecked("no vibration file for this window")
            elif quantity == "vibration_rate_hz":
                row.recomputed[quantity] = float(summary["header_rate_hz"])
            else:
                row.recomputed[quantity] = summary[quantity]
    # The room: points.csv's flag against its own levels, then the floor from the analyzer's.
    judge_room_flag(experiment, result)
    result["room"] = room_floor(experiment)
    zero_line(experiment)
    if zero_rule == "line":
        for row in experiment.rows:
            if row.kind != "dwell" or not row.has_window():
                continue
            for quantity, derived in (("thrust_g", "thrust_zero_line_g"), ("power_less_idle_w", "power_less_idle_zero_line_w"),
                                      ("wake_pa", "wake_zero_line_pa")):
                # Only where the files give a value: a NotChecked stays one.
                if not isinstance(row.recomputed.get(quantity), NotChecked):
                    row.recomputed[quantity] = row.derived.get(derived)
    for row in experiment.rows:
        for quantity in row.columns:
            if quantity in row.recomputed:
                result["comparisons"].append(compare(experiment, row, quantity, row.board.get(quantity),
                                                     row.recomputed[quantity]))
    judge(experiment, result)
    return result


def judge(experiment, result):
    """**The check's verdict and its counts**: failed when a number disagrees; not run when none
    was compared; partly checked when a number the files should give was not, or a quantity's column
    is missing from points.csv; passed only when every one was compared and agrees."""
    comparisons = result["comparisons"]
    disagreements = [entry for entry in comparisons if entry["verdict"] == "disagrees"]
    compared = [entry for entry in comparisons if entry["verdict"] in ("agrees", "disagrees")]
    unchecked = [entry for entry in comparisons if entry["verdict"] == "not checked" and not entry["by_design"]]
    missing = [quantity for quantity in QUANTITIES
               if experiment.points_header and quantity not in experiment.points_header]
    if disagreements:
        verdict = "failed"
    elif not compared:
        verdict = "not run"
    elif unchecked or missing:
        verdict = "partly checked"
    else:
        verdict = "passed"
    windows = [row for row in experiment.rows]
    result["verdict"] = verdict
    result["compared"] = len(compared)
    result["both_empty"] = sum(1 for entry in comparisons if entry["verdict"] == "both empty")
    result["unchecked"] = len(unchecked)
    result["disagreements"] = disagreements
    result["windows"] = len(windows)
    result["windows_worked_out"] = sum(1 for row in windows if row.worked_out)
    result["missing_columns"] = missing
    result["not_checked"] = sorted(set(f"{entry['quantity']}: {entry['reason']}" for entry in comparisons
                                       if entry["verdict"] == "not checked")
                                   | set(f"{quantity}: points.csv has no {quantity} column" for quantity in missing))
    note_offsets(experiment, disagreements, comparisons)


def note_offsets(experiment, disagreements, comparisons):
    """**An offset config.json does not give where the analyzer looks** shows as every level of a
    position off by the same amount: said in a note, as protocol.md names no member for the offsets."""
    if "0 dB assumed" not in experiment.offsets_source:
        return
    for position in POSITIONS:
        quantity = f"sound_{position}_dba"
        compared = [entry for entry in comparisons if entry["quantity"] == quantity
                    and entry["verdict"] in ("agrees", "disagrees")]
        apart = [entry["difference"] for entry in disagreements if entry["quantity"] == quantity
                 and entry["difference"] is not None]
        if len(apart) < 2 or len(apart) < len(compared) or max(apart) - min(apart) > 0.004:
            continue
        # points.csv holds the level less the offset, and the analyzer took 0 dB off: the offset is
        # minus the difference.
        offset = -sum(apart) / len(apart)
        experiment.notes.append(f"every {position} level is {-offset:+.3f} dB from the file's: consistent with an offset "
                                f"of {offset:+.3f} dB for the {position} microphone that config.json does not give "
                                f"where the analyzer looks ({experiment.offsets_source})")


def zero_line(experiment):
    """**The zero line** (protocol.md, "Steps"): straight from each zero to the next, so a dwell's
    thrust, idle draw and wake are reckoned from the zeros on either side, interpolated at the
    window's middle. points.csv reckons each row from the last zero alone (decision D2), which the
    check compares; this is the analyzer's own, and what the charts draw. The zeros are chosen by
    their windows' times within the dwell's boot, not by the file's order, as a board holding a
    leg's rows may write its closing zero first; the zero after must be of the dwell's own sweep and
    attempt, so that no line runs across a stop and its inspection. A dwell after the last zero, as
    a cut experiment has, keeps the last zero's; a zero that could not be placed or worked out
    leaves the line unknown."""
    zeros = [row for row in experiment.rows if row.kind.startswith("zero") and row.has_window()]
    counts_per_gram = experiment.parameter("counts_per_gram")
    for row in experiment.rows:
        if row.kind != "dwell" or not row.has_window():
            continue
        if row.segment is None:
            unknown = NotChecked(row.placement)
            row.derived.update({"zero_line": "not placed", "thrust_zero_line_g": unknown,
                                "power_less_idle_zero_line_w": unknown, "wake_zero_line_pa": unknown,
                                "wake_corrected_pa": None, "grams_per_watt": None})
            continue
        # The zeros that may be in this dwell's boot: those placed in it, and those placed nowhere
        # that could be.
        boot = [zero for zero in zeros if row.segment in zero.candidates]
        earlier = [zero for zero in boot if zero.start_us < row.start_us]
        later = [zero for zero in boot if zero.start_us > row.start_us]
        before = max(earlier, key=lambda zero: zero.start_us) if earlier else None
        after = min(later, key=lambda zero: zero.start_us) if later else None
        if after is not None and (after.sweep, after.attempt) != (row.sweep, row.attempt):
            after = None
        row.derived["zero_line"] = "both zeros" if before and after else ("the last zero" if before else "no zero")

        def at_middle(name, before=before, after=after, row=row):
            """The zero line's `name` at the dwell's middle: a number, None, or a NotChecked."""
            if before is None:
                return None
            first = before.recomputed.get(name)
            if isinstance(first, NotChecked):
                return NotChecked(f"the zero before it could not be worked out ({first.reason})")
            if not isinstance(first, float):
                return None
            if after is None:
                return first
            second = after.recomputed.get(name)
            if isinstance(second, NotChecked):
                return NotChecked(f"the zero after it could not be worked out ({second.reason})")
            if not isinstance(second, float):
                return first
            share = (row.middle_us() - before.middle_us()) / (after.middle_us() - before.middle_us())
            return first + (second - first) * share

        cell_mean = row.recomputed.get("cell_mean")
        zero_cell = at_middle("cell_mean")
        if isinstance(zero_cell, NotChecked) and isinstance(cell_mean, float) and counts_per_gram:
            row.derived["thrust_zero_line_g"] = zero_cell
        elif isinstance(cell_mean, float) and isinstance(zero_cell, float) and counts_per_gram:
            row.derived["thrust_zero_line_g"] = (zero_cell - cell_mean) / counts_per_gram
        else:
            row.derived["thrust_zero_line_g"] = None
        power_w = row.recomputed.get("power_w")
        supply_v = row.recomputed.get("supply_v")
        idle_a = at_middle("current_a")
        if isinstance(idle_a, NotChecked) and isinstance(power_w, float):
            row.derived["power_less_idle_zero_line_w"] = idle_a
        elif isinstance(power_w, float) and isinstance(supply_v, float) and isinstance(idle_a, float):
            row.derived["power_less_idle_zero_line_w"] = power_w - supply_v * idle_a
        else:
            row.derived["power_less_idle_zero_line_w"] = None
        read_pa = row.recomputed.get("wake_read_pa")
        zero_pa = at_middle("wake_read_pa")
        if isinstance(zero_pa, NotChecked) and isinstance(read_pa, float):
            row.derived["wake_zero_line_pa"] = zero_pa
        elif isinstance(read_pa, float) and isinstance(zero_pa, float):
            row.derived["wake_zero_line_pa"] = read_pa - zero_pa
        else:
            row.derived["wake_zero_line_pa"] = None
        # The wake's pressure as the room's air makes it: × 966 ÷ p, p the BMP280's pressure in hPa
        # with its offset from a weather station (config.json's calibration.room_pressure_offset_pa).
        room_pa = row.unchecked_columns.get("room_pressure_pa")
        wake_pa = row.derived["wake_zero_line_pa"]
        if isinstance(wake_pa, float) and room_pa:
            calibration = experiment.config.get("calibration") if isinstance(experiment.config.get("calibration"), dict) else {}
            offset_pa = number(calibration.get("room_pressure_offset_pa")) or 0.0
            row.derived["wake_corrected_pa"] = wake_pa * SDP810_CALIBRATION_HPA / ((room_pa + offset_pa) / 100.0)
        else:
            row.derived["wake_corrected_pa"] = None
        # Thrust per watt of electrical power: the drive's g/W, read against thrust (analysis.md).
        thrust = row.derived["thrust_zero_line_g"]
        if isinstance(thrust, float) and isinstance(power_w, float) and power_w > 0:
            row.derived["grams_per_watt"] = thrust / power_w
        else:
            row.derived["grams_per_watt"] = None


def chart_value(row, quantity, experiment):
    """**The value a chart and the tables draw**: the analyzer's own from the files when it has
    one, else points.csv's; thrust from the zero line; a dry run's speed is points.csv's, simulated."""
    if quantity == "thrust_g":
        for value in (row.derived.get("thrust_zero_line_g"), row.recomputed.get("thrust_g"), row.board.get("thrust_g")):
            if isinstance(value, float):
                return value
        return None
    recomputed = row.recomputed.get(quantity)
    if isinstance(recomputed, (float, int)) and not isinstance(recomputed, bool):
        return float(recomputed)
    board = row.board.get(quantity)
    return float(board) if board is not None else None


# --- the room (doc/protocol.md, Steps: the silence and the silence after) -------------------------------


def silence_rows(experiment):
    """**The two silences' rows**, as a pair (before, after): the first `silence` row with a
    window, the silence before the sweeps, and the last `silence_after` row with a window, the
    silence after them -- the last, as a retry records again one whose files a reset lost. Either
    is None when points.csv has none, as a firmware before the silence after writes no such row."""
    before = None
    after = None
    for row in experiment.rows:
        if not row.has_window():
            continue
        if row.kind == "silence" and before is None:
            before = row
        elif row.kind == "silence_after":
            after = row
    return before, after


def energy_mean_db(levels):
    """**The energy mean of levels in dB**: 10 lg of the mean of 10^(L/10), the level of the
    windows' sound taken together when they are equally long, as the two silences are. A None is
    left out; None when no level is left."""
    powers = []
    for level in levels:
        if level is None:
            continue
        powers.append(10.0 ** (level / 10.0))
    if not powers:
        return None
    return 10.0 * math.log10(sum(powers) / len(powers))


def room_floor(experiment):
    """**The room over the experiment**, from the analyzer's levels, else points.csv's
    ([`chart_value`]): for each microphone, its level in the silence before the sweeps and in the
    silence after them, the floor their energy mean, the change after less before, and whether it
    is more than 3 dB. A microphone with a level in neither silence is left out; one with a level
    in one silence only has that level as its floor, and no change. Returns `silences`, how many of
    the two points.csv has, `positions`, and `changed`, the microphones whose room changed.

    The board judges its own flag on its unrounded levels, and the analyzer's levels may sit a
    hundredth of a dB from those: within that of 3 dB the two may disagree, which is accepted
    (doc/analysis.md); the check of the flag itself is [`judge_room_flag`]'s, on points.csv's."""
    before, after = silence_rows(experiment)
    positions = {}
    for position in POSITIONS:
        quantity = f"sound_{position}_dba"
        before_db = chart_value(before, quantity, experiment) if before is not None else None
        after_db = chart_value(after, quantity, experiment) if after is not None else None
        if before_db is None and after_db is None:
            continue
        change_db = None
        changed = None
        if before_db is not None and after_db is not None:
            change_db = after_db - before_db
            # Strictly more: exactly 3 dB is not a change, as the crate's ROOM_CHANGE_DB.
            changed = abs(change_db) > ROOM_CHANGE_DB
        positions[position] = {"before_db": before_db, "after_db": after_db,
                               "floor_db": energy_mean_db([before_db, after_db]),
                               "change_db": change_db, "changed": changed}
    silences = 0
    for row in (before, after):
        if row is not None:
            silences += 1
    changed = [position for position in POSITIONS if position in positions and positions[position]["changed"]]
    return {"silences": silences, "positions": positions, "changed": changed}


def board_silence_positions(experiment):
    """**Where the board had the silence's level to compare the silence after with**: the
    positions with a level in config.json's `room_noise.silence_dba`, which the run that recorded
    the silence after compared with and wrote there. Retry by id reads that member back, so an
    experiment begun on a firmware that kept no `room_noise` and resumed on this one into its
    silence after holds none, and its board compared nothing. None when the file has no
    `room_noise` with a `silence_dba` object: it cannot say, and points.csv's silence row stands
    for what the board had."""
    room_noise = experiment.config.get("room_noise")
    if not isinstance(room_noise, dict):
        return None
    silence = room_noise.get("silence_dba")
    if not isinstance(silence, dict):
        return None
    positions = set()
    for position in POSITIONS:
        if number(silence.get(position)) is not None:
            positions.add(position)
    return positions


def judge_room_flag(experiment, result):
    """**points.csv's `room_changed` against its own levels**: the silence after's row carries it
    when, at a microphone with a level in both silences, the silence after is more than 3 dB from
    the silence (protocol.md, Steps). The board judges its levels before printing them to 0.001
    dB, so within that of 3 dB the printed levels cannot say which side the change fell: when no
    other microphone's change decides it, the board's flag stands. A microphone whose level of
    the silence config.json's `room_noise` does not hold is left out, as the board had nothing to
    compare it with there (`board_silence_positions`). Without the silence's row the files
    cannot say: not checked."""
    before, after = silence_rows(experiment)
    if after is None:
        # A firmware before the silence after, or a run that never reached it: nothing to judge.
        return
    if before is None:
        result["comparisons"].append(not_checked_entry(
            experiment, after, "flags (room_changed)",
            "points.csv has no row for the silence, which the silence after is compared with"))
        return
    held = board_silence_positions(experiment)
    changes = []
    unheld = []
    for position in POSITIONS:
        quantity = f"sound_{position}_dba"
        level_before = before.board.get(quantity)
        level_after = after.board.get(quantity)
        if level_before is None or level_after is None:
            continue
        if held is not None and position not in held:
            unheld.append(position)
            continue
        changes.append((position, level_after - level_before))
    board_has = "room_changed" in after.flags
    # Said of each microphone the board could not compare: begun on a firmware before the
    # silence after, the levels of its silence are in points.csv but not in config.json.
    unheld_words = ""
    if unheld:
        unheld_words = (f"config.json's room_noise holds no level of the silence at {', '.join(unheld)}, "
                        "so the board compared nothing there (an experiment begun on a firmware without "
                        "room_noise and resumed on one with the silence after)")
    if not changes:
        reason = "no microphone has a level in both silences in points.csv: nothing to compare"
        if unheld:
            reason = unheld_words + ": nothing to compare"
        result["comparisons"].append(flag_entry(experiment, after, "room_changed", board_has, False, reason))
        return
    # Each change decided past the limit, or undecided within the printed levels' rounding of it.
    decided_past = False
    undecided = []
    for position, change in changes:
        # A whisker over the allowance: the subtraction itself is in binary floating point.
        if abs(abs(change) - ROOM_CHANGE_DB) <= PRINTED_LEVEL_DB + 1e-9:
            undecided.append(position)
        elif abs(change) > ROOM_CHANGE_DB:
            decided_past = True
    reason = ("the silence after against the silence in points.csv: "
              + ", ".join(f"{position} {change:+.3f} dB" for position, change in changes)
              + f", the limit {ROOM_CHANGE_DB} dB")
    if decided_past:
        files_say = True
    elif undecided:
        files_say = board_has
        reason += (f"; {', '.join(undecided)} within {PRINTED_LEVEL_DB} dB of it, which the printed levels cannot "
                   "decide: the board's flag stands")
    else:
        files_say = False
    if unheld:
        reason += "; " + unheld_words
    result["comparisons"].append(flag_entry(experiment, after, "room_changed", board_has, files_say, reason))


def change_words(room):
    """**Each changed microphone's change in words**: "bottom 4.6 dB louder", joined by commas, in
    points.csv's order."""
    parts = []
    for position in room["changed"]:
        change = room["positions"][position]["change_db"]
        parts.append(f"{position} {abs(change):.1f} dB {'louder' if change > 0 else 'quieter'}")
    return ", ".join(parts)


def floor_words(room):
    """**The room's floor as a fact**: "top 38.3, plane 36.9, bottom 37.4 dB(A), the energy mean of
    the two silences" for the microphones with a level in both; "the silence alone: ..." when only
    the silence has levels, "the silence after alone: ..." when only it has; None when neither
    silence has one."""
    positions = room["positions"]
    both = []
    alone = []
    after_alone = []
    for position in POSITIONS:
        levels = positions.get(position)
        if levels is None:
            continue
        if levels["before_db"] is not None and levels["after_db"] is not None:
            both.append(f"{position} {levels['floor_db']:.1f}")
        elif levels["before_db"] is not None:
            alone.append(f"{position} {levels['before_db']:.1f}")
        else:
            after_alone.append(f"{position} {levels['after_db']:.1f}")
    if both:
        return ", ".join(both) + " dB(A), the energy mean of the two silences"
    if alone:
        return "the silence alone: " + ", ".join(alone) + " dB(A)"
    if after_alone:
        return "the silence after alone: " + ", ".join(after_alone) + " dB(A)"
    return None


def listen_before_start(experiment):
    """**The last `listen` before Start**, as config.json's `room_noise` keeps it: each position's
    level as the reply gave it, to 0.1 dB, and its age at Start in whole seconds. For the report's
    facts only: the analyzer's own comparison is points.csv's two silences. None when the file has
    no `room_noise` (a firmware before it), or no listen came in the 15 minutes before Start."""
    room_noise = experiment.config.get("room_noise")
    if not isinstance(room_noise, dict):
        return None
    listened = room_noise.get("listen_dba")
    if not isinstance(listened, dict):
        return None
    levels = {}
    for position in POSITIONS:
        level = number(listened.get(position))
        if level is not None:
            levels[position] = level
    if not levels:
        return None
    return {"levels_dba": levels, "age_s": whole_number(room_noise.get("listen_age_s"))}


def listen_words(listened):
    """The listen as a fact: "top 38.2, bottom 37.9 dB(A), 41 s before Start"."""
    words = ", ".join(f"{position} {level:.1f}" for position, level in listened["levels_dba"].items()) + " dB(A)"
    if listened["age_s"] is not None:
        words += f", {listened['age_s']} s before Start"
    return words


def analyze_loose(recording):
    """**A loose WAV file**: its levels at the nominal sensitivity, no offset (no position's
    calibration applies), and its spectrum; a vibration file its axes' RMS and spectra."""
    record = {"experiment": "", "file": recording.where, "name": recording.name, "notes": []}
    try:
        wav = read_wav(recording.read())
    except (ValueError, OSError, struct.error) as error:
        record["error"] = f"not a WAV file the analyzer reads ({error})"
        record["notes"].append(record["error"])
        return record
    record.update({"frames": wav.frames, "rate_hz": wav.rate_hz, "bits": wav.bits, "channels": wav.channels,
                   "seconds": wav.frames / wav.rate_hz if wav.rate_hz else None})
    record["notes"] += wav.notes
    if wav.channels == 1:
        counts = wav.counts(0)
        record.update(sound_levels(counts, wav.rate_hz))
        if wav.rate_hz != SAMPLE_RATE_HZ:
            record["notes"].append(f"at {wav.rate_hz} a second: A-weighted by IEC 61672-1's poles through the bilinear "
                                   "transform, not the board's filter, which is for 48,000")
        frequencies, levels = welch_spectrum(counts, wav.rate_hz)
        record["spectrum"] = {"frequencies_hz": frequencies, "levels_db": levels, "unit": "dB SPL per band"}
    else:
        if wav.channels == 4 and wav.bits == 16:
            record["kind"] = "vibration"
            summary = vibration_summary(wav, DEFAULT_VIBRATION_COUNTS_PER_G)
            record.update(summary)
            spectra = {}
            for axis, name in enumerate(("x", "y", "z")):
                values = wav.samples[:, axis] - numpy.mean(wav.samples[:, axis])
                segment = min(2048, len(values))
                if segment >= 16:
                    milli_g = values / DEFAULT_VIBRATION_COUNTS_PER_G * 1000.0
                    frequencies, power = signal.welch(milli_g, fs=wav.rate_hz, window="hann", nperseg=segment,
                                                      noverlap=segment // 2, scaling="spectrum")
                    spectra[name] = (frequencies, numpy.sqrt(power))
            record["vibration_spectra"] = spectra
        else:
            record["notes"].append(f"{wav.channels} channels: neither a microphone's file nor the vibration sensor's")
    return record


def analyze(paths, base=None, zero_rule="last"):
    """**Analyze everything in `paths`**: the experiments, their bases, the loose recordings."""
    if zero_rule not in ZERO_RULES:
        raise ValueError(f"the zero rule is {' or '.join(ZERO_RULES)}, not {zero_rule}")
    analysis = Analysis()
    analysis.inputs = list(paths)
    analysis.settings = {
        "relative_tolerance": RELATIVE_TOLERANCE, "near_zero_tolerance": NEAR_ZERO_TOLERANCE,
        "level_tolerance_db": LEVEL_TOLERANCE_DB, "warm_up_samples": WARM_UP_SAMPLES,
        "a_weighting": "the board's: firmware/src/weighting.rs's coefficients, as single-precision values, "
                       "in double-precision arithmetic, after an odd extension of the file's first half second",
        "nominal_db": NOMINAL_DB, "base": base, "zero_rule": zero_rule, "room_change_db": ROOM_CHANGE_DB,
    }
    inputs = find_inputs(paths)
    analysis.problems += inputs.problems
    analysis.notes += inputs.notes
    seen = {}
    for files in inputs.experiments:
        try:
            experiment = Experiment(files)
        except Exception as error:  # noqa: BLE001  (one unreadable folder must not stop the rest)
            analysis.problems.append(f"{files.where}: could not be read: {error}")
            continue
        if experiment.id in seen:
            analysis.notes.append(f"{files.where}: {experiment.id} again, already read from "
                                  f"{seen[experiment.id].where}; this copy is left out")
            continue
        seen[experiment.id] = experiment
        try:
            outcome = analyze_experiment(experiment, zero_rule)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            outcome = {"comparisons": [], "recordings": [], "verdict": "not run", "compared": 0, "both_empty": 0,
                       "unchecked": 0, "disagreements": [], "not_checked": [], "windows": len(experiment.rows),
                       "windows_worked_out": 0, "missing_columns": [], "room": None}
            experiment.problems.append("the analyzer failed on this experiment: " + traceback.format_exc(limit=3))
        analysis.experiments.append((experiment, outcome))
    # Each experiment's base: --base for all but itself, else the pack's index.json, else config.json.
    for experiment, _ in analysis.experiments:
        if base and base != experiment.id:
            experiment.base, experiment.base_source = base, "--base"
        elif experiment.id in inputs.pack_bases:
            experiment.base, experiment.base_source = inputs.pack_bases[experiment.id], "the pack's index.json"
        elif experiment.base_named:
            experiment.base, experiment.base_source = str(experiment.base_named), "config.json"
    if base and base not in seen:
        analysis.notes.append(f"the base {base}, given with --base, is not among the inputs")
    for experiment, _ in analysis.experiments:
        if experiment.base and experiment.base != experiment.id:
            experiment.base_experiment = seen.get(experiment.base)
    for recording in inputs.recordings:
        try:
            record = analyze_loose(recording)
        except Exception:  # noqa: BLE001  (one unreadable file must not stop the rest, nor the report)
            record = {"experiment": "", "file": recording.where, "name": recording.name, "notes": [],
                      "error": "the analyzer failed on this file: " + traceback.format_exc(limit=3)}
        if record.get("error"):
            analysis.problems.append(f"{recording.where}: {record['error']}")
        analysis.recordings.append(record)
    inputs.close()
    return analysis


# --- charts ----------------------------------------------------------------------------------------------


def chart_style():
    """The charts' look: the palette's inks, hairline grid, the system sans, text kept as text."""
    return {
        "svg.fonttype": "none",
        "svg.hashsalt": "propeller_prober",
        "font.family": "sans-serif",
        "font.size": 10,
        "axes.edgecolor": AXIS,
        "axes.labelcolor": SECONDARY_INK,
        "axes.facecolor": SURFACE,
        "figure.facecolor": SURFACE,
        "xtick.color": SECONDARY_INK,
        "ytick.color": SECONDARY_INK,
        "text.color": INK,
        "axes.grid": True,
        # Horizontal hairlines only: the values are read across, and the speed's ticks suffice below.
        "axes.grid.axis": "y",
        "grid.color": GRID,
        "grid.linewidth": 1.0,
        "legend.frameon": False,
    }


def svg_of(figure, number_of_chart):
    """**A figure as SVG for inlining**: the XML prologue dropped, each id made unique to the chart,
    each colour a token of the page's, the font the page's own."""
    buffer = io.StringIO()
    figure.savefig(buffer, format="svg", bbox_inches="tight", metadata={"Date": None})
    pyplot.close(figure)
    text = buffer.getvalue()
    text = text[text.index("<svg"):]
    text = re.sub(r"<metadata>.*?</metadata>", "", text, flags=re.DOTALL)
    identifiers = set(re.findall(r'id="([^"]+)"', text))
    prefix = f"chart{number_of_chart}-"
    text = re.sub(r'id="([^"]+)"', lambda match: f'id="{prefix}{match.group(1)}"', text)
    def renamed(match):
        target = match.group(2)
        return match.group(1) + (prefix + target if target in identifiers else target)

    text = re.sub(r'(href="#|url\(#)([^")]+)', renamed, text)
    for colour, token in COLOUR_TOKENS.items():
        text = re.sub(re.escape(colour), f"var({token})", text, flags=re.IGNORECASE)
    text = re.sub(r"font-family:[^;\"]*", "font-family: system-ui, -apple-system, 'Segoe UI', sans-serif", text)
    # Drawn to the page's width: the viewBox keeps the shape.
    text = re.sub(r'<svg([^>]*?) width="[^"]*" height="[^"]*"', r'<svg\1 class="chart" role="img"', text, count=1)
    return text


def group_style(group):
    """**How a group's line is drawn**: a sweep's leg 2 wide with markers, filled up and open down;
    the base's thinner, without markers and beneath, so that it reads apart from the later sweeps'
    muted grey (protocol.md draws the base in grey)."""
    up = group["leg"] == "up"
    colour = group["colour"]
    style = {"color": colour, "linestyle": "-" if up else (0, (4, 3)), "solid_capstyle": "round"}
    if group.get("base"):
        style.update({"linewidth": BASE_LINE_WIDTH, "marker": "none", "zorder": 2})
    else:
        style.update({"linewidth": 2, "marker": "o", "markersize": 7, "markerfacecolor": colour if up else SURFACE,
                      "markeredgecolor": colour, "markeredgewidth": 2, "zorder": 3})
    return style


def chart_against_speed(groups, y_label, speeds_simulated, number_of_chart, reference=None, note=None):
    """**One chart against the speed**: each group a sweep's leg (up filled, down open and dashed),
    a base's legs as a thin grey line, and a horizontal reference such as the silence's level."""
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 3.6))
        legend_handles = []
        seen_labels = set()
        for group in groups:
            points = sorted(group["points"], key=lambda point: point[2])
            speeds = [point[0] for point in points]
            values = [point[1] for point in points]
            style = group_style(group)
            axes.plot(speeds, values, **style)
            aborted = [point for point in points if point[3]]
            if aborted:
                axes.plot([point[0] for point in aborted], [point[1] for point in aborted], linestyle="none",
                          marker="x", markersize=9, color=INK, zorder=4)
            if group["legend"] not in seen_labels:
                seen_labels.add(group["legend"])
                # The legend's swatch is the group's own mark, filled as an up leg is.
                swatch = dict(style, linestyle="-")
                if not group.get("base"):
                    swatch["markerfacecolor"] = group["colour"]
                swatch.pop("zorder", None)
                swatch.pop("solid_capstyle", None)
                legend_handles.append(Line2D([], [], label=group["legend"], **swatch))
        legend_handles.append(Line2D([], [], color=SECONDARY_INK, linewidth=2, marker="o", markersize=7,
                                    markerfacecolor=SECONDARY_INK, markeredgecolor=SECONDARY_INK, label="up leg"))
        legend_handles.append(Line2D([], [], color=SECONDARY_INK, linewidth=2, linestyle=(0, (4, 3)), marker="o",
                                    markersize=7, markerfacecolor=SURFACE, markeredgecolor=SECONDARY_INK,
                                    markeredgewidth=2, label="down leg"))
        if reference is not None:
            axes.axhline(reference[0], color=MUTED_INK, linewidth=1.5, linestyle=(0, (1, 2)), zorder=1)
            legend_handles.append(Line2D([], [], color=MUTED_INK, linewidth=1.5, linestyle=(0, (1, 2)), label=reference[1]))
        axes.set_xlabel("Speed, simulated (RPM)" if speeds_simulated else "Speed (RPM)")
        axes.set_ylabel(y_label)
        for side in ("top", "right"):
            axes.spines[side].set_visible(False)
        axes.tick_params(length=0)
        axes.set_axisbelow(True)
        if note:
            axes.text(0.0, 1.02, note, transform=axes.transAxes, color=SECONDARY_INK, fontsize=9, va="bottom")
        axes.legend(handles=legend_handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9,
                    labelcolor=SECONDARY_INK, handlelength=2.6)
        return svg_of(figure, number_of_chart)


def spectrum_chart(frequencies, levels, number_of_chart, y_label, series_label=None, more=None):
    """A spectrum on a logarithmic frequency axis."""
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 3.2))
        handles = []
        lines = [(frequencies, levels, SERIES[0], series_label)] + (more or [])
        for xs, ys, colour, label in lines:
            # From 20 Hz: below it the lowest band holds each segment's removed mean, spread by
            # the window, and nothing of the sound.
            keep = (numpy.asarray(xs) >= 20.0) & numpy.isfinite(ys)
            axes.plot(numpy.asarray(xs)[keep], numpy.asarray(ys)[keep], color=colour, linewidth=1.5)
            if label:
                handles.append(Line2D([], [], color=colour, linewidth=2, label=label))
        axes.set_xscale("log")
        axes.set_xlabel("Frequency (Hz)")
        axes.set_ylabel(y_label)
        for side in ("top", "right"):
            axes.spines[side].set_visible(False)
        axes.tick_params(length=0)
        if len(handles) > 1:
            axes.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9, labelcolor=SECONDARY_INK)
        return svg_of(figure, number_of_chart)


def sweep_colour(sweep):
    """A sweep's colour: the palette's slots in order, the muted ink past the eighth."""
    if sweep is not None and 1 <= sweep <= len(SERIES):
        return SERIES[sweep - 1]
    return MUTED_INK


def chart_groups(experiment, quantity, base_experiment=None):
    """**The groups one chart draws**: each sweep's up and down legs, and the base's in grey."""
    groups = []

    def add(source, colour, legend_for, is_base):
        legs = {}
        for row in source.rows:
            if row.kind != "dwell" or row.leg not in ("up", "down"):
                continue
            speed = chart_value(row, "rpm", source)
            value = chart_value(row, quantity, source)
            if speed is None or value is None:
                continue
            key = (row.sweep, row.attempt, row.leg)
            legs.setdefault(key, []).append((speed, value, row.index or 0, "aborted" in row.flags))
        for (sweep, attempt, leg), points in sorted(legs.items(), key=lambda item: tuple(str(part) for part in item[0])):
            groups.append({"points": points, "leg": leg, "colour": colour(sweep), "legend": legend_for(sweep),
                           "base": is_base})

    if base_experiment is not None:
        # A dry-run base's speeds are a simulated motor's: said where the base is named.
        simulated = ", a dry run: speeds simulated" if base_experiment.dry_run else ""
        add(base_experiment, lambda sweep: MUTED_INK, lambda sweep: f"base {base_experiment.id}{simulated}", True)

    def sweep_legend(sweep):
        return f"sweep {sweep}" if sweep is not None and sweep <= len(SERIES) else "later sweeps"

    add(experiment, sweep_colour, sweep_legend, False)
    return groups


# The quantities set against the base, each with its unit; thrust and power get a percentage too.
DELTA_QUANTITIES = (("thrust_g", "g"), ("power_w", "W")) + tuple((f"sound_{position}_dba", "dB")
                                                                    for position in POSITIONS)


def settled_points(experiment, quantity):
    """**An experiment's settled points for one quantity** (protocol.md, "The base"): each target speed
    the mean of its dwells over its legs and sweeps, a dwell flagged `unsettled` or `aborted` left out;
    a list of (target, mean speed, mean value), sorted by the mean speed. Points share a target across
    legs and sweeps; a down leg offset by half a step has targets of its own."""
    by_target = {}
    for row in experiment.rows:
        if row.kind != "dwell" or row.leg not in ("up", "down") or row.target_rpm is None:
            continue
        if "unsettled" in row.flags or "aborted" in row.flags:
            continue
        speed = chart_value(row, "rpm", experiment)
        value = chart_value(row, quantity, experiment)
        if speed is None or value is None:
            continue
        by_target.setdefault(row.target_rpm, []).append((speed, value))
    points = []
    for target, pairs in by_target.items():
        speeds = [speed for speed, _ in pairs]
        values = [value for _, value in pairs]
        points.append((target, sum(speeds) / len(speeds), sum(values) / len(values)))
    return sorted(points, key=lambda point: point[1])


def interpolated(points, speed):
    """**The base's value at a speed**: linear between its two nearest settled points either side, or
    its own at one of them; None outside its range, as nothing is extrapolated (protocol.md, "The base")."""
    if not points or speed < points[0][1] or speed > points[-1][1]:
        return None
    for (_, below_speed, below_value), (_, above_speed, above_value) in zip(points, points[1:]):
        if below_speed <= speed <= above_speed:
            if above_speed == below_speed:
                return below_value
            share = (speed - below_speed) / (above_speed - below_speed)
            return below_value + share * (above_value - below_value)
    # A base of one point: the speed can only be that point's.
    return points[0][2]


#: The DShot throttle's full scale: throttle ÷ 1999 is the share of the supply the ESC gives the motor.
THROTTLE_FULL_SCALE = 1999


def kv_points(experiment):
    """**A baseline's points for kv**: each target speed's settled dwells, as `settled_points` takes
    them (the up and down legs, a dwell flagged `unsettled` or `aborted` left out), averaged over its
    legs and sweeps into (volts applied, speed): the volts the throttle's share of the measured supply,
    throttle ÷ 1999 × supply_v. A dwell whose throttle telemetry.csv cannot give is left out."""
    by_target = {}
    for row in experiment.rows:
        if row.kind != "dwell" or row.leg not in ("up", "down") or row.target_rpm is None:
            continue
        if "unsettled" in row.flags or "aborted" in row.flags:
            continue
        speed = chart_value(row, "rpm", experiment)
        supply_v = chart_value(row, "supply_v", experiment)
        # `recomputed` holds no throttle where the window could not be worked out from the lines.
        throttle = row.recomputed.get("throttle") if isinstance(row.recomputed, dict) else None
        if speed is None or supply_v is None or not isinstance(throttle, float):
            continue
        by_target.setdefault(row.target_rpm, []).append((throttle / THROTTLE_FULL_SCALE * supply_v, speed))
    points = []
    for pairs in by_target.values():
        volts = [applied for applied, _ in pairs]
        speeds = [speed for _, speed in pairs]
        points.append((sum(volts) / len(volts), sum(speeds) / len(speeds)))
    return points


def kv_through_origin(points):
    """**kv from (volts applied, speed) points** (protocol.md, "The base"): the least-squares slope
    through the origin, over the upper half of the points by speed, the middle one included when
    their count is odd. (kv, the points it used), or (None, 0) when those points have no volts applied
    at all."""
    ordered = sorted(points, key=lambda point: point[1])
    upper = ordered[len(ordered) // 2:]
    squares = sum(applied * applied for applied, _ in upper)
    if squares <= 0:
        return None, 0
    products = sum(applied * speed for applied, speed in upper)
    return products / squares, len(upper)


def kv_fit(experiment):
    """**kv as a baseline measures it**, for analysis.json, experiments.csv and the report: None for an
    experiment that is not a baseline. Otherwise a dict: `rpm_per_v` (None, with `reason`, when it
    cannot be worked out), the `points` it used and the `settled` points there were, the kv and
    `kv_source` the experiment ran with, and the difference in %. A dry run measures nothing: its
    speeds are the simulated motor's, made from the kv it was given."""
    if experiment.kind != "baseline":
        return None
    ran_with = experiment.parameter("kv")
    source = experiment.parameters.get("kv_source")
    found = {"rpm_per_v": None, "points": 0, "settled": 0, "ran_with": ran_with,
             "kv_source": source if isinstance(source, str) else None, "difference_percent": None, "reason": None}
    if experiment.dry_run:
        found["reason"] = "a dry run's speeds are simulated from the kv it was given"
        return found
    points = kv_points(experiment)
    found["settled"] = len(points)
    kv, used = kv_through_origin(points)
    if kv is None:
        if points:
            found["reason"] = "no throttle at any settled point"
        else:
            found["reason"] = "no settled point with its speed, supply and throttle"
        return found
    found["rpm_per_v"] = kv
    found["points"] = used
    if ran_with:
        found["difference_percent"] = (kv - ran_with) / ran_with * 100.0
    return found


def kv_words(fit):
    """**The report's line for a baseline's kv**."""
    if fit["rpm_per_v"] is None:
        return f"not worked out: {fit['reason']}"
    words = f"{fit['rpm_per_v']:,.0f} RPM/V, over the upper {fit['points']} of its {fit['settled']} settled points"
    if fit["ran_with"]:
        source = fit["kv_source"] or "nominal"
        words += f"; it ran with {fit['ran_with']:,.0f} ({source}), {fit['difference_percent']:+.1f} %"
    return words


def base_of(experiment, by_id):
    """**An experiment's base among those analysed**, as the report draws it: None when it names none,
    names itself, or its base was not among the inputs."""
    if experiment.base and experiment.base != experiment.id:
        return by_id.get(experiment.base)
    return None


def base_deltas(experiment, base_experiment):
    """**Each settled point against the base** (protocol.md, "The base"): the base's value at the point's
    mean speed, interpolated, and the difference in g, W and dB, with a percentage for thrust and power;
    `no_base` where the point's speed is outside the base's settled range. One dict per point and
    quantity, the experiment's points in speed order; empty without a base."""
    if base_experiment is None:
        return []
    rows = []
    for quantity, unit in DELTA_QUANTITIES:
        base_points = settled_points(base_experiment, quantity)
        for target, speed, value in settled_points(experiment, quantity):
            base_value = interpolated(base_points, speed)
            entry = {"experiment": experiment.id, "base": base_experiment.id, "target_rpm": target, "rpm": speed,
                     "quantity": quantity, "unit": unit, "value": value, "base_value": base_value, "delta": None,
                     "delta_percent": None, "note": ""}
            if base_value is None:
                entry["note"] = "no_base"
            else:
                entry["delta"] = value - base_value
                if unit in ("g", "W") and base_value != 0:
                    entry["delta_percent"] = 100.0 * (value - base_value) / abs(base_value)
            rows.append(entry)
    rows.sort(key=lambda entry: (entry["rpm"], [name for name, _ in DELTA_QUANTITIES].index(entry["quantity"])))
    return rows


def deltas_html(experiment, base_experiment):
    """**The table of deltas** under an experiment's charts: one row per settled point, thrust and power
    with their percentages, each microphone's level in dB; empty without a base or a point."""
    deltas = base_deltas(experiment, base_experiment)
    if not deltas:
        return ""
    by_target = {}
    for entry in deltas:
        by_target.setdefault((entry["rpm"], entry["target_rpm"]), {})[entry["quantity"]] = entry
    rows = []
    for (speed, target), entries in sorted(by_target.items(), key=lambda item: item[0][0]):
        row = [shown(target), shown(speed, 0)]
        for quantity, places in (("thrust_g", 2), ("power_w", 2)):
            entry = entries.get(quantity)
            if entry is None:
                row += ["", "", "", ""]
            elif entry["note"] == "no_base":
                row += [shown(entry["value"], places), "no base", "", ""]
            else:
                row += [shown(entry["value"], places), shown(entry["base_value"], places),
                        shown(entry["delta"], places), shown(entry["delta_percent"], 1)]
        for position in POSITIONS:
            entry = entries.get(f"sound_{position}_dba")
            if entry is None:
                row.append("")
            elif entry["note"] == "no_base":
                row.append("no base")
            else:
                row.append(shown(entry["delta"], 2))
        rows.append(row)
    simulated = " Its speeds, or the base's, are a dry run's, simulated." if experiment.dry_run or base_experiment.dry_run else ""
    header = ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Base (g)", "Δ thrust (g)", "Δ thrust (%)", "Power (W)",
              "Base (W)", "Δ power (W)", "Δ power (%)"] + [f"Δ {position} (dB)" for position in POSITIONS]
    return ("<h3>Against the base</h3>"
            f"<p class=\"small\">The base, {escape(base_experiment.id)}, at each settled point's mean speed, interpolated "
            "between its own two nearest settled points; \"no base\" outside its range, as nothing is extrapolated. "
            f"Each point is the mean of its legs and sweeps.{escape(simulated)}</p>"
            + table_html(header, rows, numeric=tuple(range(0, len(header)))))


def room_reference(room, position, caption):
    """**A microphone's dotted line, and its chart's caption ended to say what it is**: the room's
    floor, the energy mean of the silences before and after the sweeps, when both have the
    microphone's level, with a change past 3 dB said; the silence's level when it alone has one, as
    a firmware before the silence after wrote; none, and nothing said of it, without a level."""
    levels = room["positions"].get(position)
    if levels is None:
        return None, caption + "."
    if levels["before_db"] is not None and levels["after_db"] is not None:
        words = (caption + "; the dotted line is the room's floor, the energy mean of the silences before and after "
                 "the sweeps.")
        if levels["changed"]:
            words += (f" The room changed by {levels['change_db']:+.1f} dB between the silences at this microphone: "
                      "the floor held at neither end.")
        return (levels["floor_db"], "the room's floor"), words
    if levels["before_db"] is not None:
        return (levels["before_db"], "the silence"), caption + "; the dotted line is the silence's level."
    return (levels["after_db"], "the silence after"), caption + "; the dotted line is the silence after's level."


def experiment_charts(experiment, base_experiment, counter):
    """**An experiment's charts**: thrust, electrical power and each microphone's level against the
    speed, each only when there is something to draw; a microphone's chart with the room's floor
    as its dotted line ([`room_reference`]). Returns (title, caption, svg) triples."""
    charts = []
    simulated = experiment.dry_run
    note = "Dry run: speeds simulated" if simulated else None
    # Worked out here, not taken from the outcome, so that a chart can be drawn from an experiment
    # alone, as the tests draw one.
    room = room_floor(experiment)
    specifications = [("thrust_g", "Thrust (g)", "Thrust against speed",
                       "Thrust from the zero line, straight between the zeros either side of each dwell.")]
    specifications.append(("power_w", "Electrical power (W)", "Electrical power against speed",
                           "The mean of V × I at the ESC, from the INA226's results in each window."))
    for position in POSITIONS:
        # The caption's end is said once the dotted line is known.
        specifications.append((f"sound_{position}_dba", "A-weighted level (dB)",
                               f"The {position} microphone's A-weighted level against speed",
                               "From each dwell's WAV file through the board's A-weighting, less the position's "
                               "offset"))
    for quantity, y_label, title, caption in specifications:
        groups = chart_groups(experiment, quantity, base_experiment)
        own = [group for group in groups if not group["base"]]
        if not own:
            continue
        reference = None
        if quantity.startswith("sound_"):
            # "sound_top_dba" -> "top": the position between the prefix and the unit.
            position = quantity[len("sound_"):-len("_dba")]
            reference, caption = room_reference(room, position, caption)
        counter[0] += 1
        if simulated:
            title = "Dry run: " + title[0].lower() + title[1:]
        if base_experiment is not None:
            caption += f" The base, {base_experiment.id}, as a thin grey line without markers"
            caption += (": a dry run, its speeds simulated." if base_experiment.dry_run else ".")
        charts.append((title, caption, chart_against_speed(groups, y_label, simulated, counter[0], reference, note)))
    return charts


# --- the outputs -------------------------------------------------------------------------------------------


def cell(value):
    """A value for a CSV cell: empty for none, a number in full precision."""
    if value is None or isinstance(value, NotChecked):
        return ""
    if isinstance(value, bool):
        return "yes" if value else "no"
    if isinstance(value, float):
        return repr(value) if math.isfinite(value) else ""
    return str(value)


def json_value(value):
    """A value for analysis.json: NaN and infinities, which JSON has no words for, as null."""
    if isinstance(value, NotChecked):
        return {"not_checked": value.reason}
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, (numpy.floating,)):
        return json_value(float(value))
    if isinstance(value, (numpy.integer,)):
        return int(value)
    if isinstance(value, numpy.ndarray):
        return [json_value(item) for item in value.tolist()]
    if isinstance(value, dict):
        return {str(key): json_value(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [json_value(item) for item in value]
    return value


def experiment_summary(experiment, outcome, present_ids):
    """**One experiment's row**: what it is, how its checks went, and its room: how many silences
    points.csv has, each microphone's floor and change, and whether the room changed (empty when
    no microphone has a level in both silences). The room's columns are there for every experiment,
    empty when it has nothing to say, so that experiments.csv's header is the same every time."""
    sweep = experiment.config.get("sweep") if isinstance(experiment.config.get("sweep"), dict) else {}
    problems = experiment.problems
    room = outcome.get("room") or {"silences": 0, "positions": {}, "changed": []}
    floors = {}
    changes = {}
    compared = False
    for position in POSITIONS:
        levels = room["positions"].get(position)
        if levels is None:
            floors[f"room_floor_{position}_dba"] = None
            changes[f"room_change_{position}_db"] = None
            continue
        floors[f"room_floor_{position}_dba"] = levels["floor_db"]
        changes[f"room_change_{position}_db"] = levels["change_db"]
        if levels["change_db"] is not None:
            compared = True
    room_columns = {"silences": room["silences"]}
    room_columns.update(floors)
    room_columns.update(changes)
    # yes, no, or None -- an empty cell -- when no microphone had a level in both silences.
    room_columns["room_changed"] = bool(room["changed"]) if compared else None
    summary = {
        "experiment": experiment.id, "where": experiment.where, "kind": experiment.kind, "name": experiment.name,
        "propeller": experiment.propeller, "dry_run": experiment.dry_run,
        "speeds": "simulated" if experiment.dry_run else "measured", "state": experiment.state,
        "firmware": experiment.firmware, "started": experiment.config.get("started"),
        "base": experiment.base, "base_from": experiment.base_source,
        "base_present": bool(experiment.base) and experiment.base in present_ids,
        "sweeps": sweep.get("sweeps"), "dwell_s": sweep.get("dwell_s"),
        "windows": len(experiment.rows), "dwells": sum(1 for row in experiment.rows if row.kind == "dwell"),
        "windows_worked_out": outcome.get("windows_worked_out", 0),
        "recordings": len(outcome.get("recordings", [])), "check": outcome.get("verdict"),
        "compared": outcome.get("compared", 0), "disagreements": len(outcome.get("disagreements", [])),
        "both_empty": outcome.get("both_empty", 0), "not_checked": outcome.get("unchecked", 0),
        "file_problems": len(problems), "telemetry_lines": experiment.telemetry.count,
        "boots": len(experiment.telemetry.segments), "dropped_lines": experiment.telemetry.dropped_lines(),
        "offsets_from": experiment.offsets_source,
    }
    # A baseline's kv: empty for every other experiment, and for a baseline it could not be worked out for.
    fit = kv_fit(experiment)
    summary["kv_rpm_per_v"] = fit["rpm_per_v"] if fit else None
    summary["kv_points"] = fit["points"] if fit and fit["rpm_per_v"] is not None else None
    # The room's columns last: a dict keeps the order its keys were added in, which is
    # experiments.csv's column order.
    summary.update(room_columns)
    return summary


def points_table(analysis):
    """**points.csv's rows, one per window of every experiment**: the board's numbers beside the
    analyzer's and what it derives."""
    header = ["experiment", "dry_run", "speeds", "row", "kind", "sweep", "attempt", "leg", "index", "target_rpm",
              "start_us", "end_us", "flags"]
    for quantity in QUANTITIES:
        header += [quantity, f"{quantity}_recomputed"]
    header += ["thrust_zero_line_g", "power_less_idle_zero_line_w", "wake_zero_line_pa", "wake_corrected_pa",
               "grams_per_watt", "esc_voltage_v", "esc_current_a"]
    header += [f"sound_{position}_unweighted_db" for position in POSITIONS]
    header += list(UNCHECKED_COLUMNS) + ["zero_line", "boot", "placement", "disagreements"]
    rows = []
    for experiment, outcome in analysis.experiments:
        disagreeing = {}
        for entry in outcome.get("disagreements", []):
            disagreeing.setdefault(entry["row"], []).append(entry["quantity"])
        for row in experiment.rows:
            values = [experiment.id, cell(experiment.dry_run), "simulated" if experiment.dry_run else "measured", row.number,
                      row.kind, cell(row.sweep), cell(row.attempt), row.leg or "", cell(row.index), cell(row.target_rpm),
                      cell(row.start_us), cell(row.end_us), ";".join(row.flags)]
            for quantity in QUANTITIES:
                values += [cell(row.board.get(quantity)), cell(row.recomputed.get(quantity))]
            values += [cell(row.derived.get("thrust_zero_line_g")), cell(row.derived.get("power_less_idle_zero_line_w")),
                       cell(row.derived.get("wake_zero_line_pa")), cell(row.derived.get("wake_corrected_pa")),
                       cell(row.derived.get("grams_per_watt")),
                       cell(row.recomputed.get("esc_voltage_v")), cell(row.recomputed.get("esc_current_a"))]
            values += [cell(row.derived.get(f"sound_{position}_unweighted_db")) for position in POSITIONS]
            values += [cell(row.unchecked_columns.get(name)) for name in UNCHECKED_COLUMNS]
            # The boot counted from 1: the run of telemetry.csv's lines the window was placed in.
            values += [row.derived.get("zero_line", ""), cell(row.segment + 1 if row.segment is not None else None),
                       row.placement, ";".join(disagreeing.get(row.number, []))]
            rows.append(values)
    return header, rows


def write_csv(path, header, rows):
    with open(path, "w", newline="") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(header)
        for row in rows:
            writer.writerow(row)


def write_outputs(analysis, folder):
    """**Write the report folder**: report.html, the CSV tables and analysis.json."""
    os.makedirs(folder, exist_ok=True)
    present_ids = {experiment.id for experiment, _ in analysis.experiments}
    summaries = [experiment_summary(experiment, outcome, present_ids) for experiment, outcome in analysis.experiments]
    header, rows = points_table(analysis)
    write_csv(os.path.join(folder, "points.csv"), header, rows)
    summary_header = list(summaries[0].keys()) if summaries else ["experiment"]
    write_csv(os.path.join(folder, "experiments.csv"), summary_header,
              [[cell(summary[name]) for name in summary_header] for summary in summaries])
    # A dry run is marked in every table: a row read alone still says whose speeds are simulated.
    check_header = ["experiment", "dry_run", "speeds", "where", "quantity", "points_csv", "recomputed", "difference",
                    "allowed", "verdict", "reason"]
    check_rows = []
    for experiment, outcome in analysis.experiments:
        marks = [cell(experiment.dry_run), "simulated" if experiment.dry_run else "measured"]
        for problem in experiment.problems:
            check_rows.append([experiment.id] + marks + ["files", "file", "", "", "", "", "problem", problem])
        for entry in outcome.get("comparisons", []):
            check_rows.append([entry["experiment"]] + marks + [entry["where"], entry["quantity"], cell(entry["points_csv"]),
                                                               cell(entry["recomputed"]), cell(entry["difference"]),
                                                               cell(entry["allowed"]), entry["verdict"], entry["reason"]])
    write_csv(os.path.join(folder, "check.csv"), check_header, check_rows)
    recording_header = ["experiment", "dry_run", "file", "position", "window", "frames", "seconds", "rate_hz", "bits",
                        "channels", "a_weighted_db", "unweighted_db", "peak_dbfs", "offset_db", "a_weighted_less_offset_db",
                        "points_csv_db", "vibration_x_mean_g", "vibration_y_mean_g", "vibration_z_mean_g",
                        "vibration_x_mg", "vibration_y_mg", "vibration_z_mg", "vibration_lost", "notes"]
    recording_rows = []

    def recording_row(record, dry_run):
        values = []
        for name in recording_header:
            if name == "notes":
                values.append("; ".join(record.get("notes", [])))
            elif name == "dry_run":
                values.append(cell(dry_run))
            else:
                values.append(cell(record.get(name)))
        return values

    for experiment, outcome in analysis.experiments:
        for record in outcome.get("recordings", []):
            recording_rows.append(recording_row(record, experiment.dry_run))
    for record in analysis.recordings:
        # A loose file belongs to no experiment, dry or not.
        recording_rows.append(recording_row(record, None))
    write_csv(os.path.join(folder, "recordings.csv"), recording_header, recording_rows)
    # The deltas against each experiment's base (protocol.md, "The base"), a row per point and quantity.
    by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
    delta_header = ["experiment", "base", "dry_run", "base_dry_run", "target_rpm", "rpm", "quantity", "unit", "value",
                    "base_value", "delta", "delta_percent", "note"]
    delta_rows = []
    for experiment, _ in analysis.experiments:
        base_experiment = base_of(experiment, by_id)
        for entry in base_deltas(experiment, base_experiment):
            delta_rows.append([entry["experiment"], entry["base"], cell(experiment.dry_run), cell(base_experiment.dry_run),
                               cell(entry["target_rpm"]), cell(entry["rpm"]), entry["quantity"], entry["unit"],
                               cell(entry["value"]), cell(entry["base_value"]), cell(entry["delta"]),
                               cell(entry["delta_percent"]), entry["note"]])
    write_csv(os.path.join(folder, "deltas.csv"), delta_header, delta_rows)
    with open(os.path.join(folder, "analysis.json"), "w") as file:
        json.dump(json_value(analysis_document(analysis, summaries)), file, indent=1)
        file.write("\n")
    with open(os.path.join(folder, "report.html"), "w", encoding="utf-8") as file:
        file.write(report_html(analysis, summaries))
    return ["report.html", "points.csv", "experiments.csv", "check.csv", "recordings.csv", "deltas.csv", "analysis.json"]


def analysis_document(analysis, summaries):
    """**analysis.json**: every number, with the analyzer's version and settings."""
    experiments = []
    by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
    for (experiment, outcome), summary in zip(analysis.experiments, summaries):
        windows = []
        for row in experiment.rows:
            windows.append({
                "row": row.number, "label": row.label, "kind": row.kind, "sweep": row.sweep, "attempt": row.attempt,
                "leg": row.leg, "index": row.index, "target_rpm": row.target_rpm, "start_us": row.start_us,
                "end_us": row.end_us, "flags": row.flags, "boot": row.segment + 1 if row.segment is not None else None,
                "placement": row.placement, "worked_out": row.worked_out, "points_csv": row.board,
                "recomputed": row.recomputed, "derived": row.derived, "points_csv_unchecked": row.unchecked_columns,
            })
        experiments.append({
            "summary": summary, "dry_run": experiment.dry_run, "dry_run_marks": experiment.dry_run_marks,
            "speeds": "simulated" if experiment.dry_run else "measured",
            "parameters_used": {
                "pole_pairs": experiment.parameter("pole_pairs"),
                "shunt_milliohm": experiment.parameter("shunt_milliohm", DEFAULT_SHUNT_MILLIOHM),
                "telemetry_period_ms": experiment.parameter("telemetry_period_ms", DEFAULT_TELEMETRY_PERIOD_MS),
                "counts_per_gram": experiment.parameter("counts_per_gram"), "microphone_offsets_db": experiment.offsets_db,
                "offsets_from": experiment.offsets_source,
            },
            "check": {"verdict": outcome.get("verdict"), "compared": outcome.get("compared"),
                      "both_empty": outcome.get("both_empty"), "not_checked_count": outcome.get("unchecked"),
                      "windows": outcome.get("windows"), "windows_worked_out": outcome.get("windows_worked_out"),
                      "missing_columns": outcome.get("missing_columns", []),
                      "disagreements": outcome.get("disagreements", []), "not_checked": outcome.get("not_checked", []),
                      "comparisons": outcome.get("comparisons", [])},
            "files": {"problems": experiment.problems, "notes": experiment.notes, "count": len(experiment.names)},
            "room": outcome.get("room"),
            "deltas": base_deltas(experiment, base_of(experiment, by_id)),
            "kv": kv_fit(experiment),
            "windows": windows,
            "recordings": outcome.get("recordings", []),
            "events": experiment.events,
            "config": experiment.config,
        })
    loose = []
    for record in analysis.recordings:
        trimmed = {key: value for key, value in record.items() if key not in ("spectrum", "vibration_spectra")}
        if "spectrum" in record:
            trimmed["spectrum"] = {"frequencies_hz": record["spectrum"]["frequencies_hz"],
                                   "levels_db": record["spectrum"]["levels_db"], "unit": record["spectrum"]["unit"]}
        loose.append(trimmed)
    return {
        "analyzer": {"name": "propeller_prober analyzer, first cut", "version": VERSION, "settings": analysis.settings},
        "made": analysis.made, "inputs": analysis.inputs, "problems": analysis.problems, "notes": analysis.notes,
        "experiments": experiments, "loose_recordings": loose,
    }


# --- the HTML report -------------------------------------------------------------------------------------


def escape(value):
    """Text from a file as text, never as HTML (protocol.md, "The report")."""
    return html.escape("" if value is None else str(value))


def table_html(header, rows, numeric=()):
    """A table, numbers right-aligned in tabular figures."""
    number_class = ' class="number"'
    parts = ["<div class=\"table\"><table><thead><tr>"]
    for position, name in enumerate(header):
        attribute = number_class if position in numeric else ""
        parts.append(f"<th{attribute}>{escape(name)}</th>")
    parts.append("</tr></thead><tbody>")
    for row in rows:
        parts.append("<tr>")
        for position, value in enumerate(row):
            attribute = number_class if position in numeric else ""
            parts.append(f"<td{attribute}>{value}</td>")
        parts.append("</tr>")
    parts.append("</tbody></table></div>")
    return "".join(parts)


def list_html(items):
    """A list of findings, each as text."""
    return "<ul class=\"findings\">" + "".join(f"<li>{escape(item)}</li>" for item in items) + "</ul>"


def figure_html(title, caption, svg):
    """A chart with its caption above it."""
    return f"<figure><figcaption><strong>{escape(title)}.</strong> {escape(caption)}</figcaption>{svg}</figure>"


def check_cell(disagreeing):
    """A table's check column: the quantities a row disagrees in, or a tick."""
    if disagreeing:
        return "<span class=\"bad\">✗ " + escape(", ".join(disagreeing)) + "</span>"
    return "<span class=\"good\">✓</span>"


def room_column(summary):
    """**The summary's room column**: "steady" when no microphone's room changed between the two
    silences, each change past 3 dB when one did, "one silence" when points.csv has only one, and a
    dash when there is nothing to say."""
    if summary["room_changed"] is True:
        changes = []
        for position in POSITIONS:
            change = summary[f"room_change_{position}_db"]
            if change is not None and abs(change) > ROOM_CHANGE_DB:
                changes.append(f"{position} {change:+.1f} dB")
        return f"<span class=\"partial\">changed: {escape(', '.join(changes))}</span>"
    if summary["room_changed"] is False:
        return "steady"
    if summary["silences"] == 1:
        return "one silence"
    return "—"


def base_words(summary):
    """The summary's base column: its id, and whether it is among the inputs."""
    if not summary["base"]:
        return ""
    return escape(summary["base"]) + (" (here)" if summary["base_present"] else " (absent)")


def shown(value, places=None):
    """A number for the report's tables, escaped."""
    if value is None or isinstance(value, NotChecked):
        return "<span class=\"none\">–</span>"
    if isinstance(value, float) and places is not None:
        return escape(f"{value:.{places}f}")
    return escape(format_number(value))


def wall_time(config, time_us):
    """A moment's wall time, from config.json's clock: the board's microseconds dated."""
    clock = config.get("clock") if isinstance(config.get("clock"), dict) else {}
    set_time_us = number(clock.get("set_time_us"))
    unix_ms = number(clock.get("unix_ms"))
    offset_min = number(clock.get("utc_offset_min")) or 0.0
    if set_time_us is None or unix_ms is None or time_us is None:
        return ""
    seconds = (unix_ms + (time_us - set_time_us) / 1000.0) / 1000.0 + offset_min * 60.0
    return datetime.datetime.fromtimestamp(seconds, tz=datetime.timezone.utc).strftime("%H:%M:%S")


def experiment_html(experiment, outcome, summary, base_experiment, counter):
    """**One experiment's section**: what it is, its checks, its charts and its tables."""
    parts = [f"<section class=\"experiment\" id=\"{escape(experiment.id)}\">"]
    parts.append(f"<h2>{escape(experiment.id)}</h2>")
    if experiment.dry_run:
        parts.append(f"<p class=\"banner dry\"><strong>Dry run:</strong> {escape(DRY_RUN_WORDS)} "
                     f"<span class=\"marks\">Marked by: {escape('; '.join(experiment.dry_run_marks))}.</span></p>")
    # The room, as the analyzer found it: an outcome from an analysis that failed has none.
    room = outcome.get("room") or {"silences": 0, "positions": {}, "changed": []}
    if room["changed"]:
        parts.append(f"<p class=\"banner room\"><strong>The room changed:</strong> between the silence and the silence "
                     f"after, {escape(change_words(room))}. Its floor, their energy mean, held at neither end: "
                     "equipment started or stopped nearby?</p>")
    sweep = experiment.config.get("sweep") if isinstance(experiment.config.get("sweep"), dict) else {}
    dwell = f"{sweep.get('dwell_s')} s" if sweep.get("dwell_s") is not None else None
    facts = [("Kind", experiment.kind), ("Name", experiment.name), ("Propeller", experiment.propeller),
             ("State", experiment.state), ("Firmware", experiment.firmware),
             ("Started", experiment.config.get("started")), ("Sweeps", sweep.get("sweeps")), ("Dwell", dwell),
             ("Description", experiment.config.get("description")), ("Where", experiment.where)]
    sensors = []
    calibrated = experiment.parameter("counts_per_gram")
    sensors.append("cell: " + ("calibrated" if calibrated else "no thrust (not calibrated or absent)"))
    wake_sensor = experiment.config.get("wake_sensor")
    sensors.append("wake: " + (str(wake_sensor) if wake_sensor else "none"))
    sensors.append("vibration: " + ("yes" if experiment.config.get("vibration_sensor") else "none"))
    # The positions recorded: the design's `microphones` member, else the parameter.
    recorded = experiment.config.get("microphones")
    if not isinstance(recorded, list):
        recorded = str(experiment.parameters.get("microphones", "?")).split(",")
    sensors.append("microphones: " + ", ".join(str(position) for position in recorded))
    facts.append(("Sensors", "; ".join(sensors)))
    # The room's noise: the floor from points.csv's silences, the listen from config.json's
    # room_noise; with neither, nothing is said of the room.
    facts.append(("Room's floor", floor_words(room)))
    listened = listen_before_start(experiment)
    if listened is not None:
        facts.append(("Listen before Start", listen_words(listened)))
    fit = kv_fit(experiment)
    if fit is not None:
        facts.append(("kv measured", kv_words(fit)))
    if experiment.base:
        present = summary["base_present"]
        facts.append(("Base", f"{experiment.base} (from {experiment.base_source}; "
                              + ("drawn in grey)" if present else "not among the inputs: not drawn)")))
    parts.append("<dl class=\"facts\">")
    for name, value in facts:
        if value is None or value == "":
            continue
        parts.append(f"<dt>{escape(name)}</dt><dd>{escape(value)}</dd>")
    parts.append("</dl>")

    # The board's numbers.
    verdict = outcome.get("verdict")
    disagreements = outcome.get("disagreements", [])
    compared = outcome.get("compared", 0)
    unchecked = outcome.get("unchecked", 0)
    windows = (f"the telemetry means of {outcome.get('windows_worked_out', 0)} of {outcome.get('windows', 0)} "
               "windows worked out")
    parts.append("<h3>The board's numbers</h3>")
    if verdict == "passed":
        parts.append(f"<p class=\"status good\"><span aria-hidden=\"true\">✓</span> <strong>Trusted.</strong> "
                     f"All {compared} numbers of points.csv the files can give agree with them: means within 0.01 % or "
                     f"0.001 of their unit, levels within 0.01 dB; {escape(windows)}.</p>")
    elif verdict == "failed":
        parts.append(f"<p class=\"status bad\"><span aria-hidden=\"true\">✗</span> <strong>{len(disagreements)} of "
                     f"{compared} numbers disagree</strong> with what the files give:</p>")
        parts.append(list_html([describe(entry) for entry in disagreements]))
    elif verdict == "partly checked":
        parts.append(f"<p class=\"status partial\"><span aria-hidden=\"true\">◐</span> <strong>Partly checked, not "
                     f"trusted.</strong> The {compared} numbers compared agree, but {unchecked} the files should give "
                     f"could not be worked out; {escape(windows)}. Why:</p>")
    else:
        parts.append("<p class=\"status none\"><strong>Not run:</strong> no number of points.csv could be compared "
                     "with the files.</p>")
    reasons = outcome.get("not_checked", [])
    if reasons and verdict in ("partly checked", "not run"):
        parts.append(list_html(reasons))
    elif reasons:
        parts.append("<p class=\"small\">Not checked: " + escape("; ".join(reasons)) + ".</p>")
    both_empty = outcome.get("both_empty", 0)
    parts.append("<p class=\"small\">" + (f"{both_empty} cells are empty in points.csv and in the files alike, a part "
                                          "that was missing: consistent, and not counted as numbers compared. "
                                          if both_empty else "") +
                 "The room's air and the watch's columns are in no other file, so are never checked.</p>")
    parts.append("<h3>Files</h3>")
    if experiment.problems:
        parts.append(f"<p class=\"status bad\"><span aria-hidden=\"true\">✗</span> "
                     f"<strong>{len(experiment.problems)} problem(s)</strong> with the folder's files:</p>")
        parts.append(list_html(experiment.problems))
    else:
        parts.append(f"<p class=\"status good\"><span aria-hidden=\"true\">✓</span> {len(experiment.names)} files; "
                     "index.csv names every recording present and each one it names is there.</p>")
    if experiment.notes:
        parts.append("<ul class=\"notes\">" + "".join(f"<li>{escape(note)}</li>" for note in experiment.notes) + "</ul>")
    telemetry = experiment.telemetry
    if telemetry.count:
        boots = len(telemetry.segments)
        parts.append(f"<p class=\"small\">telemetry.csv: {telemetry.count} lines over {telemetry.seconds():.1f} s"
                     + (f" in {boots} runs, split where its clock went back at a boot" if boots > 1 else "")
                     + f", {telemetry.dropped_lines()} dropped. Microphone offsets: "
                     f"{escape(experiment.offsets_source)}.</p>")

    # The charts.
    charts = experiment_charts(experiment, base_experiment, counter)
    if charts:
        parts.append("<h3>Against speed</h3>")
        for title, caption, svg in charts:
            parts.append(figure_html(title, caption, svg))
    else:
        parts.append("<p class=\"small\">No dwell with a speed: nothing to draw.</p>")
    # The deltas against the base, under the charts that draw it in grey.
    parts.append(deltas_html(experiment, base_experiment))

    # The dwells' table: the analyzer's values.
    positions = [position for position in POSITIONS
                 if any(chart_value(row, f"sound_{position}_dba", experiment) is not None for row in experiment.rows)]
    speed_header = "Speed, simulated (RPM)" if experiment.dry_run else "Speed (RPM)"
    header = ["Point", speed_header, "Thrust (g)", "Power (W)", "Less idle (W)", "Current (A)", "Supply (V)", "g/W"]
    header += [f"{position} dB(A)" for position in positions]
    header += ["ESC (°C)", "Flags", "Check"]
    disagreeing = {}
    for entry in disagreements:
        disagreeing.setdefault(entry["row"], []).append(entry["quantity"])
    rows = []
    for row in experiment.rows:
        if row.kind == "zero_before" or row.kind == "zero_turn" or row.kind == "zero_after":
            continue
        less_idle = row.derived.get("power_less_idle_zero_line_w") if row.kind == "dwell" else None
        line = [escape(row.label), shown(chart_value(row, "rpm", experiment), 1),
                shown(chart_value(row, "thrust_g", experiment), 3), shown(chart_value(row, "power_w", experiment), 3),
                shown(less_idle, 3), shown(chart_value(row, "current_a", experiment), 4),
                shown(chart_value(row, "supply_v", experiment), 4), shown(row.derived.get("grams_per_watt"), 3)]
        line += [shown(chart_value(row, f"sound_{position}_dba", experiment), 2) for position in positions]
        line += [shown(chart_value(row, "esc_temperature_c", experiment), 1), escape(", ".join(row.flags)),
                 check_cell(disagreeing.get(row.number))]
        rows.append(line)
    if rows:
        parts.append("<h3>The dwells and the silences</h3>")
        parts.append("<p class=\"small\">The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is "
                     "points.csv's, simulated. Thrust and the power less the idle draw from the zero line.</p>")
        parts.append(table_html(header, rows, numeric=tuple(range(1, 8 + len(positions) + 1))))
    if room["positions"]:
        room_rows = []
        for position in POSITIONS:
            levels = room["positions"].get(position)
            if levels is None:
                continue
            change = levels["change_db"]
            # A change and its judgement only where both silences have a level.
            if change is None:
                shown_change = shown(None)
                changed = shown(None)
            elif levels["changed"]:
                shown_change = escape(f"{change:+.2f}")
                changed = "<strong>yes</strong>"
            else:
                shown_change = escape(f"{change:+.2f}")
                changed = "no"
            room_rows.append([escape(position), shown(levels["before_db"], 2), shown(levels["after_db"], 2),
                              shown_change, shown(levels["floor_db"], 2), changed])
        parts.append("<h3>The room</h3>")
        parts.append("<p class=\"small\">Each microphone's A-weighted level in the silence before the sweeps and in "
                     "the silence after them, from the WAV files, less the position's offset; the floor is their "
                     f"energy mean, or one silence's level alone, and more than {ROOM_CHANGE_DB:g} dB between them is "
                     "a change.</p>")
        parts.append(table_html(["Microphone", "The silence dB(A)", "The silence after dB(A)", "Change (dB)",
                                 "Floor dB(A)", "Changed"], room_rows, numeric=(1, 2, 3, 4)))
    zero_rows = []
    counts_per_gram = experiment.parameter("counts_per_gram")
    for row in experiment.rows:
        if not row.kind.startswith("zero"):
            continue
        thrust = row.recomputed.get("thrust_g")
        zero_rows.append([escape(row.label), shown(row.recomputed.get("cell_mean"), 1),
                          shown(thrust if isinstance(thrust, float) else None, 4),
                          shown(row.recomputed.get("current_a"), 4), shown(row.recomputed.get("wake_pa"), 3),
                          escape(", ".join(row.flags)), check_cell(disagreeing.get(row.number))])
    if zero_rows:
        parts.append("<h3>The zeros</h3>")
        parts.append("<p class=\"small\">Each zero's cell mean, its drift since the zero before" +
                     ("" if counts_per_gram else " (no calibration: no drift in grams)") +
                     ", the armed ESC's idle current and the wake's pressure at rest.</p>")
        zero_header = ["Zero", "Cell mean (counts)", "Drift (g)", "Idle current (A)", "Wake (Pa)", "Flags", "Check"]
        parts.append(table_html(zero_header, zero_rows, numeric=(1, 2, 3, 4)))
    # Events worth reading: stops, warnings, notes, boots and the run's own events. config.json's
    # clock dates the first boot only: a later boot's times are its own uptime.
    shown_kinds = ("stop", "warning", "note", "boot")
    event_rows = []
    boot = 1
    for event in experiment.events:
        kind = event.get("kind", "")
        text = event.get("text", "")
        if kind == "boot":
            boot += 1
        event_kind = re.search(r"\bkind=(\S+)", text)
        if kind in shown_kinds or (kind == "event" and event_kind and event_kind.group(1) not in ("point",)):
            time_us = number(event.get("time_us"))
            if boot == 1:
                moment = wall_time(experiment.config, time_us)
            else:
                moment = f"boot {boot}, {time_us / 1e6:.1f} s" if time_us is not None else f"boot {boot}"
            event_rows.append([escape(moment), escape(kind), escape(event.get("client", "")), escape(text)])
    if event_rows:
        parts.append("<h3>Events</h3>")
        parts.append(table_html(["Time", "Kind", "Client", "Text"], event_rows))
    parts.append("</section>")
    return "".join(parts)


def loose_html(analysis, counter):
    """The loose recordings: their levels, and each one's spectrum."""
    if not analysis.recordings:
        return ""
    parts = ["<section class=\"experiment\" id=\"recordings\"><h2>Loose recordings</h2>",
             "<p class=\"small\">Levels at the INMP441's nominal sensitivity, no position's offset taken off: "
             "a loose file names no calibration.</p>"]
    rows = []
    for record in analysis.recordings:
        rows.append([escape(record.get("file")), shown(record.get("seconds"), 2), shown(record.get("rate_hz")),
                     shown(record.get("bits")), shown(record.get("channels")), shown(record.get("a_weighted_db"), 2),
                     shown(record.get("unweighted_db"), 2), shown(record.get("peak_dbfs"), 1),
                     escape("; ".join(record.get("notes", [])))])
    parts.append(table_html(["File", "Seconds", "Rate (Hz)", "Bits", "Channels", "A-weighted (dB)", "Unweighted (dB)",
                             "Peak (dBFS)", "Notes"], rows, numeric=(1, 2, 3, 4, 5, 6, 7)))
    # The vibration files on their own: each axis's mean, gravity's share, says how the sensor lies
    # (z near +1 g, x and y near 0 as mounted), and its RMS less that mean how much the stand shook.
    vibration_rows = []
    for record in analysis.recordings:
        if record.get("kind") == "vibration":
            vibration_rows.append([escape(record.get("file")), shown(record.get("header_rate_hz")),
                                   shown(record.get("vibration_lost")),
                                   shown(record.get("vibration_x_mean_g"), 3), shown(record.get("vibration_y_mean_g"), 3),
                                   shown(record.get("vibration_z_mean_g"), 3), shown(record.get("vibration_x_mg"), 2),
                                   shown(record.get("vibration_y_mg"), 2), shown(record.get("vibration_z_mg"), 2)])
    if vibration_rows:
        parts.append("<p class=\"small\">The vibration files: each axis's mean in g, gravity's share, which says how "
                     "the sensor lies, and its RMS less that mean in mg.</p>")
        parts.append(table_html(["File", "Rate (Hz)", "Lost", "Mean x (g)", "Mean y (g)", "Mean z (g)", "RMS x (mg)",
                                 "RMS y (mg)", "RMS z (mg)"], vibration_rows, numeric=(1, 2, 3, 4, 5, 6, 7, 8)))
    for record in analysis.recordings:
        if "spectrum" in record and len(record["spectrum"]["frequencies_hz"]):
            counter[0] += 1
            spectrum = record["spectrum"]
            svg = spectrum_chart(spectrum["frequencies_hz"], spectrum["levels_db"], counter[0], "Level per band (dB SPL)")
            caption = (f"Welch's method, 4,096-sample Hann windows overlapping by half: the level in each band of "
                       f"{record['rate_hz'] / 4096.0:.1f} Hz.")
            parts.append(figure_html(record.get("name"), caption, svg))
        if record.get("vibration_spectra"):
            spectra = record["vibration_spectra"]
            names = [name for name in ("x", "y", "z") if name in spectra]
            if names:
                counter[0] += 1
                first = spectra[names[0]]
                more = []
                for position, name in enumerate(names[1:], start=1):
                    more.append((spectra[name][0], spectra[name][1], SERIES[position], name))
                svg = spectrum_chart(first[0], first[1], counter[0], "Amplitude (mg RMS)", names[0], more)
                caption = (f"Each axis's spectrum, 2,048-sample Hann windows; {record.get('vibration_lost', 0)} "
                           "sample(s) lost.")
                parts.append(figure_html(record.get("name"), caption, svg))
    parts.append("</section>")
    return "".join(parts)


STYLE = """
:root { color-scheme: light; --surface: #fcfcfb; --page: #f9f9f7; --ink: #0b0b0b; --ink-secondary: #52514e;
  --muted: #898781; --grid: #e1e0d9; --axis: #c3c2b7; --good: #006300; --bad: #d03b3b; --warning: #fab219;
  --partial: #8a5a00; --border: rgba(11, 11, 11, 0.10);
  SERIES_LIGHT }
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { color-scheme: dark; --surface: #1a1a19;
  --page: #0d0d0d; --ink: #f0efec; --ink-secondary: #c3c2b7; --muted: #898781; --grid: #2c2c2a; --axis: #383835;
  --good: #0ca30c; --bad: #e66767; --partial: #fab219; --border: rgba(255, 255, 255, 0.10);
  SERIES_DARK } }
:root[data-theme="dark"] { color-scheme: dark; --surface: #1a1a19; --page: #0d0d0d; --ink: #f0efec;
  --ink-secondary: #c3c2b7; --muted: #898781; --grid: #2c2c2a; --axis: #383835; --good: #0ca30c; --bad: #e66767;
  --partial: #fab219; --border: rgba(255, 255, 255, 0.10);
  SERIES_DARK }
* { box-sizing: border-box; }
body { margin: 0; background: var(--page); color: var(--ink);
  font: 15px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 1100px; margin: 0 auto; padding: 24px 16px 64px; }
h1 { font-size: 26px; margin: 0 0 4px; } h2 { font-size: 20px; margin: 0 0 8px; overflow-wrap: anywhere; }
h3 { font-size: 16px; margin: 24px 0 8px; }
.lead, .small { color: var(--ink-secondary); } .small { font-size: 13px; }
section.experiment, section.summary { background: var(--surface); border: 1px solid var(--border); border-radius: 8px;
  padding: 20px; margin: 20px 0; }
.banner.dry, .banner.room { background: color-mix(in srgb, var(--warning) 22%, var(--surface));
  border-left: 4px solid var(--warning); padding: 10px 12px; border-radius: 4px; }
.banner .marks { display: block; color: var(--ink-secondary); font-size: 13px; }
dl.facts { display: grid; grid-template-columns: max-content 1fr; gap: 2px 16px; margin: 8px 0; font-size: 14px; }
dl.facts dt { color: var(--ink-secondary); } dl.facts dd { margin: 0; overflow-wrap: anywhere; }
.status { padding: 8px 12px; border-radius: 4px; background: var(--page); }
.good { color: var(--good); } .bad { color: var(--bad); }
.status.good, .status.bad { color: var(--ink); }
.status.good span { color: var(--good); } .status.bad span { color: var(--bad); }
.partial { color: var(--partial); } .status.partial { color: var(--ink); } .status.partial span { color: var(--partial); }
ul.findings li, ul.notes li { overflow-wrap: anywhere; } ul.notes { color: var(--ink-secondary); font-size: 13px; }
figure { margin: 16px 0; } figcaption { font-size: 14px; color: var(--ink-secondary); margin-bottom: 6px; }
figcaption strong { color: var(--ink); }
svg.chart { width: 100%; height: auto; display: block; }
.table { overflow-x: auto; } table { border-collapse: collapse; font-size: 13px; width: 100%; }
th, td { text-align: left; padding: 4px 8px; border-bottom: 1px solid var(--grid); vertical-align: top; }
th { color: var(--ink-secondary); font-weight: 600; }
td.number, th.number { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
.none { color: var(--muted); }
footer { color: var(--ink-secondary); font-size: 13px; }
"""


def series_tokens(colours):
    """The sweeps' colours as the page's tokens, from the one copy of the palette above."""
    return " ".join(f"--series-{slot}: {colour};" for slot, colour in enumerate(colours, start=1))


def style_sheet():
    """The page's style, its series tokens filled in for light and for dark."""
    return STYLE.replace("SERIES_LIGHT", series_tokens(SERIES)).replace("SERIES_DARK", series_tokens(SERIES_DARK))


def report_html(analysis, summaries):
    """**report.html**: one page, opened offline, every chart inline."""
    counter = [0]
    by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
    parts = ["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">",
             "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
             "<title>Propeller analysis</title>", f"<style>{style_sheet()}</style></head><body><main>",
             "<h1>Propeller analysis</h1>",
             f"<p class=\"lead\">propeller_prober's analyzer {escape(VERSION)}, a first cut, made {escape(analysis.made)}: "
             f"{len(analysis.experiments)} experiment(s) and {len(analysis.recordings)} loose recording(s) from "
             f"{escape(', '.join(analysis.inputs))}.</p>"]
    if analysis.problems:
        parts.append("<section class=\"summary\"><h3>Inputs</h3><ul class=\"findings\">" +
                     "".join(f"<li>{escape(problem)}</li>" for problem in analysis.problems) + "</ul></section>")
    if summaries:
        rows = []
        for summary in summaries:
            words = {"passed": "<span class=\"good\">✓ trusted</span>",
                     "failed": f"<span class=\"bad\">✗ {summary['disagreements']} disagree</span>",
                     "partly checked": f"<span class=\"partial\">◐ partly checked</span>, "
                                       f"{summary['windows_worked_out']} of {summary['windows']} windows"}
            check = words.get(summary["check"], "not run")
            files = ("<span class=\"good\">✓</span>" if not summary["file_problems"]
                     else f"<span class=\"bad\">✗ {summary['file_problems']}</span>")
            rows.append([f"<a href=\"#{escape(summary['experiment'])}\">{escape(summary['experiment'])}</a>",
                         escape(summary["kind"]), "<strong>dry run</strong>" if summary["dry_run"] else "no",
                         escape(summary["state"]), check, files, room_column(summary),
                         base_words(summary)])
        parts.append("<section class=\"summary\"><h3>Experiments</h3>")
        parts.append(table_html(["Experiment", "Kind", "Dry run", "State", "The board's numbers", "Files", "The room",
                                 "Base"], rows))
        parts.append("</section>")
    for (experiment, outcome), summary in zip(analysis.experiments, summaries):
        parts.append(experiment_html(experiment, outcome, summary, base_of(experiment, by_id), counter))
    parts.append(loose_html(analysis, counter))
    zero_words = {"last": "against the last zero before each window (the engine's decision D2)",
                  "line": "against the zero line, straight between the zeros either side (protocol.md, Steps)"}
    parts.append("<footer><p>The check: a mean agrees within 0.01 % or 0.001 of its unit near zero, widened by half the last "
                 "digit points.csv printed; a level within 0.01 dB (doc/analysis.md, \"The analyzer\"). points.csv's thrust, "
                 f"idle draw and wake are held {escape(zero_words[analysis.settings.get('zero_rule', 'last')])}; the charts "
                 "draw the zero line. Levels through the board's A-weighting, its filter given the file's first half second, "
                 "turned about a quadratic fitted to its first millisecond, as the history no file holds. A window is "
                 "worked out only from its own boot's lines, all of them there; one that cannot be is named as not "
                 "checked, and leaves the check partly done, never trusted. This first cut sets each settled point "
                 "against its base at equal speed, and leaves out spectra and bands of the dwells, the comparisons at "
                 "equal thrust and power, the targets (--thrust, --power) and the psychoacoustics of "
                 "doc/analysis.md.</p></footer>")
    parts.append("</main></body></html>\n")
    return "".join(parts)


# --- the command line ---------------------------------------------------------------------------------


def output_refusal(out, paths):
    """**Why the output folder cannot be used**, or None: it must not be an input, lie inside one or
    hold one, as its points.csv and report.html have the board's own files' names, and an
    experiment's folder written into would lose its points.csv."""
    out_real = os.path.realpath(out)
    for path in paths:
        real = os.path.realpath(path)
        if out_real == real:
            return f"the output folder {out} is the input {path}"
        if os.path.isdir(real) and out_real.startswith(real.rstrip(os.sep) + os.sep):
            return f"the output folder {out} lies inside the input {path}"
        if real.startswith(out_real.rstrip(os.sep) + os.sep):
            return f"the output folder {out} holds the input {path}"
    return None


def main(arguments=None):
    parser = argparse.ArgumentParser(
        description="Check, draw and keep propeller_prober experiments.",
        epilog="Exit status: 0 every check passed; 1 a disagreement, a file problem or an unreadable input; "
               "2 a command-line mistake; 3 nothing disagrees, but some numbers could not be checked; "
               "4 nothing to analyze.")
    parser.add_argument("inputs", nargs="+", help="experiment folders, folders holding them, ZIP packs, WAV files")
    parser.add_argument("--base", help="the base, by id, for every experiment but itself; else each one's own")
    parser.add_argument("--zero-rule", choices=ZERO_RULES, default="last",
                        help="points.csv's thrust, idle draw and wake against the last zero (the engine's decision "
                             "D2, the default) or protocol.md's zero line between the zeros either side")
    parser.add_argument("--out", default="analysis",
                        help="the folder to write into (default: analysis); never an input's folder, one inside it or "
                             "one holding it")
    parser.add_argument("--quiet", action="store_true", help="print nothing but errors")
    options = parser.parse_args(arguments)
    refusal = output_refusal(options.out, options.inputs)
    if refusal:
        # argparse's own way out: the message, and exit status 2.
        parser.error(refusal)
    analysis = analyze(options.inputs, base=options.base, zero_rule=options.zero_rule)
    if not analysis.experiments and not analysis.recordings:
        for problem in analysis.problems:
            print(problem, file=sys.stderr)
        print("nothing to analyze: no experiment and no WAV file in the inputs", file=sys.stderr)
        return EXIT_NOTHING
    written = write_outputs(analysis, options.out)
    failed = bool(analysis.problems)
    partly = False
    for experiment, outcome in analysis.experiments:
        problems = len(experiment.problems)
        verdict = outcome.get("verdict")
        failed = failed or problems > 0 or verdict == "failed"
        partly = partly or verdict in ("partly checked", "not run")
        if options.quiet:
            continue
        disagreements = len(outcome.get("disagreements", []))
        words = {"passed": "the board's numbers trusted", "failed": f"{disagreements} disagreement(s)",
                 "partly checked": f"partly checked, not trusted: {outcome.get('unchecked', 0)} number(s) could not be "
                                   f"worked out",
                 "not run": "not checked"}.get(verdict, verdict)
        dry = ", DRY RUN" if experiment.dry_run else ""
        print(f"{experiment.id}{dry}: {words}, {outcome.get('compared', 0)} numbers compared, the telemetry means of "
              f"{outcome.get('windows_worked_out', 0)} of {outcome.get('windows', 0)} windows worked out, "
              f"{problems} file problem(s)")
        room = outcome.get("room")
        if room and room["changed"]:
            # Said, not counted against the check: a room that changed is a fact about the
            # experiment, not a fault of the board's numbers.
            changes = []
            for position in room["changed"]:
                change = room["positions"][position]["change_db"]
                changes.append(f"{position} {change:+.1f} dB ({'louder' if change > 0 else 'quieter'})")
            print(f"  the room changed between the silences: {', '.join(changes)}")
        for entry in outcome.get("disagreements", []):
            print(f"  {describe(entry)}")
        if verdict in ("partly checked", "not run"):
            # Each reason once, with how many numbers it holds back.
            reasons = {}
            for entry in outcome.get("comparisons", []):
                if entry["verdict"] == "not checked" and not entry["by_design"]:
                    reasons[entry["reason"]] = reasons.get(entry["reason"], 0) + 1
            for quantity in outcome.get("missing_columns", []):
                reasons[f"points.csv has no {quantity} column"] = 1
            for reason, count in sorted(reasons.items(), key=lambda item: -item[1]):
                print(f"  not checked ({count}): {reason}")
        for problem in experiment.problems:
            print(f"  {problem}")
    if not options.quiet:
        for record in analysis.recordings:
            level = record.get("a_weighted_db")
            shown_level = f"{level:.2f} dB(A)" if level is not None else "no level"
            print(f"{record.get('file')}: {shown_level}")
        for problem in analysis.problems:
            print(problem)
        print(f"wrote {', '.join(written)} into {options.out}")
    if failed:
        return EXIT_FAILED
    if partly:
        return EXIT_PARTLY_CHECKED
    return EXIT_PASSED


if __name__ == "__main__":
    sys.exit(main())
