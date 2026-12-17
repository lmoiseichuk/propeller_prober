#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The host's analyzer, a first cut: check the board's numbers, draw them, keep them.

    tools/analyze.py experiments/2026-12-06_1510_p08a             # a folder copied from the card
    tools/analyze.py pack_of_2_experiments.zip --out analysis      # a pack from the experiments page
    tools/analyze.py card/ --base 2026-12-06_1420_base01           # every experiment under a folder
    tools/analyze.py manual/31_bottom.wav manual.zip               # loose recordings: levels, spectra
    tools/analyze.py experiments/ --zero-rule line                 # points.csv held to the zero line
    tools/analyze.py pack.zip --png                                # the charts as PNG, for a viewer without SVG
    uv run tools/analyze.py pack.zip --out analysis                # any system: uv brings the libraries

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
   firmware before the silence after wrote it, has that silence's level as its floor;
5. **checks the board's report**, results.json, when the folder holds one (protocol.md, "The
   report"): the run's summary and its dwells, format 2, worked out again from the same files the
   board made them from, each read by the board's own rules -- points.csv as printed, config.json,
   events.csv's stops and warnings, and the folder's files' sizes, a pack's members' under the
   experiment's folder -- and every member compared but the values of `made`, `made_by` and
   `notes`, the board's own: counts, words and numbers copied from points.csv or config.json equal,
   numbers worked out (the duration, g/W, the room's floor) within half a unit in the sixth
   significant digit results.json printed, the members named and in the format's order, the dwells
   matched row for row by their keys and held to the file's order. At a run's end the report counts
   the folder and reads events.csv before the report's own event and the rows said while it was
   written reach events.csv: so a folder's size that much less, and stops and warnings counted
   without those rows, agree too. The file gets a verdict of its own; one of format 1, an earlier
   firmware's, is a note, as is a results.json.new, a report a reset cut: `report id=<id>` makes
   results.json again. The deltas, the settled points and every other analysis are the analyzer's
   own, below;
6. **finds the loudest point and maps the noise across the run** (analysis.md, "Acoustics"): the
   settled dwell with the greatest A-weighted level at any microphone, its loads and its levels,
   each microphone's spectrum by Welch's method over the whole recording (16,384-sample Hann
   windows at 48 kHz, 2.93 Hz bands at any rate, a tone at its own level, less the position's
   offset), the tones from its measured speed -- the shaft, the blade-passing frequency and its
   harmonics, the motor's electrical frequency -- at each microphone and at the base's settled
   dwell nearest in speed within 5 %, the same orders of the base's own speed, and the strongest
   other peaks, each standing 6 dB above the floor around it; and, for each microphone, every
   recorded window in the order measured, a column each, its spectrum in 1/24-octave bands, each
   the loudest of its 2.93 Hz bands, on one colour scale for the run, each dwell's tones marked.
   None of it changes the check.

It writes one folder (--out, `analysis` by default, never an input's folder, one inside it or one
holding it, whatever the case of its name): report.md, in GitHub-flavoured Markdown for any Markdown
viewer, a text from an input in it literal, and beside it in charts/ each of its charts a file of
its own, SVG, or PNG at 150 dots an inch with --png, which report.md links; points.csv, one row per
window of every experiment, the board's numbers beside the analyzer's; experiments.csv, one row per
experiment; check.csv, one row per comparison and per file problem, results.json's among them;
recordings.csv, each WAV file's levels; deltas.csv, each settled point against its base; tones.csv,
the loudest point's tones at each microphone against the base's; loudest_spectra.csv, the loudest
point's spectra and the base's beside them; analysis.json, every number with the analyzer's version
and settings. Each is UTF-8 with LF line ends on every system, a PNG's bytes aside, and what it
prints is UTF-8 too, whatever the system's own code page. A file there that it does not write is
left as it is: an earlier run's chart in charts/, which report.md does not link, or an earlier
analyzer's report.html, which it says it left. The paths in them are as the system joins them, a
backslash between the folders on Windows. Between versions of numpy, scipy and matplotlib, which
uv.lock pins by the Python's version (doc/analysis.md, "The analyzer"), a number written in full
precision can differ in its last digits, and a chart be laid out a fraction of a point apart.
**Files a computer adds** to a folder it shows -- macOS's .DS_Store and its `._<name>` beside a
file on a FAT card, Windows' Thumbs.db and desktop.ini -- are not read, wherever they are: in an
experiment's folder, among loose recordings or in a pack.

**Thrust per watt** (g/W) is the zero line's thrust over the zero line's power less the ESC's idle
draw, where that power is above zero (readme.md, "Comparing propellers"); **the deltas** set
thrust, electrical power, power less the idle draw and each microphone's level against the base,
and each settled point carries its range across the sweeps.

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
disagreement, of points.csv's or of results.json's, a file problem or an input it could not read,
or when an output could not be written, as a CSV file a spreadsheet holds open on Windows, the
folder then part this run's and part an earlier one's; 2 for a command-line mistake (argparse's
own status, and an output folder refused); 3 when nothing disagrees and no file has a problem, but
a number of points.csv's could not be checked, or a results.json could not be compared at all; 4
when there was nothing to analyze.
"""
import argparse
import copy
import csv
import datetime
import decimal
import html
import io
import json
import math
import os
import re
import string
import struct
import sys
import traceback
import unicodedata
import zipfile

import numpy
from scipy import signal

import matplotlib

matplotlib.use("Agg")  # no screen: every chart is drawn into a file of its own, SVG or PNG
from matplotlib import patheffects, pyplot  # noqa: E402  (pyplot after the backend is chosen)
from matplotlib.colors import BoundaryNorm  # noqa: E402
from matplotlib.lines import Line2D  # noqa: E402

#: The analyzer's version, in analysis.json and on the report.
VERSION = "0.8.0"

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

# --- an experiment's acoustics: the loudest point and the noise across the run (analysis.md, "Acoustics") --

#: **Welch's method for a dwell's spectrum**, at the loudest point and in the noise across the run:
#: Hann windows of 16,384 samples at 48 kHz overlapping by half, bands of 2.93 Hz, fine enough to
#: part the shaft's tone from the blade-passing one at the slowest speeds; a recording at another
#: rate takes as many samples as span the same 0.34 s, so that its bands are 2.93 Hz wide too and
#: its levels per band on the same scale. Scaled as a spectrum, not a density, so that a tone reads
#: at its own level in its band.
DWELL_SPECTRUM_SEGMENT = 16_384
#: The width of those bands, as the captions and the noise map's legend give it: 2.93 Hz.
DWELL_BAND_HZ = SAMPLE_RATE_HZ / DWELL_SPECTRUM_SEGMENT
#: **A tone's level is the greatest band within this share of its frequency**, either side, and at
#: least one band either side: the speed's mean over the window places a tone only so closely.
TONE_REACH = 0.02
#: The blade-passing frequency's harmonics listed: up to 5 × BPF, none above 20 kHz
#: ([`HIGHEST_DRAWN_HZ`]).
HARMONICS_MOST = 5
#: **The charts' frequencies**, 20 Hz to 20 kHz: hearing's range, and the microphones are 3 dB down
#: at 60 Hz and 15 kHz (readme.md, "Ranges and expected numbers"). A tone below 20 Hz is listed, not
#: drawn; one above 20 kHz is left out.
LOWEST_DRAWN_HZ = 20.0
HIGHEST_DRAWN_HZ = 20_000.0
#: **The base's dwell is accepted within this share of the loudest point's speed**: further, its
#: spectrum is of another speed, its tones elsewhere.
BASE_SPEED_REACH = 0.05
#: The most peaks listed beside the tones.
PEAKS_MOST = 5
#: **A peak stands at least this far above the floor around it**, the median of the bands within a
#: sixth of an octave either side of it ([`PEAK_FLOOR_OCTAVES`], [`PEAK_FLOOR_BANDS`]). A Welch
#: average's ripple on a broadband floor, a dB or two high, is a local maximum too, and so is the
#: top of a broad hump of noise, somewhere within it: neither is a peak, and on a sloped floor the
#: ripple at its loud low end would fill the list ahead of a real tone.
PEAK_ABOVE_FLOOR_DB = 6.0
#: The floor around a peak reaches a sixth of an octave either side of it, a third of an octave in
#: all ...
PEAK_FLOOR_OCTAVES = 1.0 / 6.0
#: ... and at least this many bands either side, which a sixth of an octave is narrower than below
#: about 250 Hz: there a tone's own few bands would be most of it, and lift its median to the tone.
PEAK_FLOOR_BANDS = 10
#: **The noise map's bands**, 1/24 octave each, their centres 1000 × 2^(k/24) Hz and their edges
#: half a band either side: from the one holding 20 Hz to the one holding 20 kHz.
MAP_BANDS_PER_OCTAVE = 24
MAP_BAND_NUMBERS = range(round(MAP_BANDS_PER_OCTAVE * math.log2(LOWEST_DRAWN_HZ / 1000.0)),
                         round(MAP_BANDS_PER_OCTAVE * math.log2(HIGHEST_DRAWN_HZ / 1000.0)) + 1)
#: The noise map's colours change every this many dB, its legend in the same steps.
MAP_STEP_DB = 5.0
#: Every column of the noise map is labelled up to this many columns; past it, every n-th.
MAP_LABELS_MOST = 40
#: **The noise map's colour scale**, quiet to loud: perceptually even, and apart from the chart's
#: background, the surface colour, so that a blank column reads as blank, never as quiet.
MAP_COLOURS = "viridis"
#: **The tones' marks on the noise map**, white edged in black, drawn over its image: they read
#: against every colour of its scale.
MARK_INK = "#ffffff"
MARK_EDGE = "#000000"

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
    "cell_mean": ("counts", "mean", 1),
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

#: The files every experiment's folder holds (protocol.md, "Data files"). results.json, the board's
#: own report, is optional: a firmware before the report writes none, and a run that ended on a
#: failed card gets none, so it is not asked for; it is checked when it is there
#: ([`check_results`]).
EXPECTED_FILES = ("README.txt", "config.json", "index.csv", "telemetry.csv", "points.csv", "events.csv")
#: The board's report (protocol.md, "The report"): the run's summary and every dwell.
RESULTS_JSON = "results.json"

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

# --- the charts' colours (the data-visualization palette's light ones) --------------------------------

#: **Every chart is drawn in the light palette**, on an opaque background of the surface colour, so
#: that a chart's file reads the same on a light page and on a dark one.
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
#: **The base**, in grey as protocol.md's report draws it, told from the later sweeps' grey by its
#: own marks: a thinner line and no markers, beneath the experiment's.
BASE_LINE_WIDTH = 1.25

#: A dry run's words, the same wherever it is marked: the engine's design's README.txt line.
DRY_RUN_WORDS = "the motor was never driven; speeds are simulated, every other reading is real."

# --- the report, report.md, and its charts (doc/analysis.md, "The analyzer") --------------------------

#: **The report's file, and the folder of its charts** beside it, from which report.md links each
#: chart by its path, `charts/<name>`.
REPORT_FILE = "report.md"
CHARTS_FOLDER = "charts"
#: **An earlier analyzer's report**, one page with every chart inside it: never written now, and,
#: when the output folder holds one, left as it is and said so.
EARLIER_REPORT_FILE = "report.html"
#: **The charts' formats**, one a run: SVG, its text kept as text, sharp at any size and small, by
#: default; PNG with --png, at this many dots an inch, for a viewer that cannot show SVG.
SVG, PNG = "svg", "png"
PNG_DOTS_PER_INCH = 150
#: **The fonts of a chart's text**, kept as text: the system's own sans-serif, as a viewer has it.
CHART_FONTS = "system-ui, -apple-system, 'Segoe UI', sans-serif"
#: **A chart's file's name** ([`chart_name`]): the characters of an experiment's id it keeps, at most
#: this many of them; the name's part when it keeps none; a loose recording's part.
CHART_NAME_CHARACTERS = string.ascii_letters + string.digits + "-_"
CHART_NAME_ID_LONGEST = 64
CHART_NAME_NO_ID = "experiment"
CHART_NAME_LOOSE = "loose"
#: **A table longer than this many rows is folded** inside <details>, the report's only HTML, its
#: summary naming the table and its rows ([`table_markdown`]).
TABLE_ROWS_SHOWN_MOST = 40
#: **The report's headings that are not an experiment's**, the same words in every report: the
#: title, the summary's parts and the loose recordings' (`##`), an experiment's parts (`###`). An
#: experiment's own heading is told apart from each of them ([`experiment_headings`]).
REPORT_HEADINGS = ("Propeller analysis", "Inputs", "Experiments", "Loose recordings", "The board's numbers",
                   "The board's report", "Files", "Against speed", "Against the base", "The loudest point",
                   "The noise across the run", "The dwells and the silences", "The room", "The zeros", "Events")
#: **An experiment's id that is its section's heading as it is** ([`experiment_headings`]): ASCII
#: letters, digits and `_`, in parts joined by single hyphens -- no `-` at either end, which VS
#: Code's preview takes off its anchor and GitHub keeps, and no `--`, which GitLab makes one.
PLAIN_ID = re.compile(r"[A-Za-z0-9_]+(?:-[A-Za-z0-9_]+)*")

# --- the board's report, results.json (doc/protocol.md, "The report") ---------------------------------

#: The format results.json names in its `format` member: a file naming another is refused, never
#: compared, as its members may mean something else.
RESULTS_FORMAT = "propeller_prober results 2"
#: **An earlier firmware's format**, the deep report the board no longer makes: never compared, a
#: note that `report id=<id>` makes the file again.
EARLIER_RESULTS_FORMAT = "propeller_prober results 1"
#: **The columns of results.json's `dwells`**, in the format's order: a row per dwell row of
#: points.csv.
DWELL_COLUMNS = ("sweep", "attempt", "leg", "index", "target_rpm", "rpm", "thrust_g", "power_w", "power_less_idle_w",
                 "current_a", "sound_top_dba", "sound_plane_dba", "sound_bottom_dba", "grams_per_watt", "flags")
#: **The columns of analysis.json's settled points**: each quantity's target, mean speed and mean
#: value, its range across the sweeps, and the sweeps and dwells pooled ([`settled_table`]).
POINT_COLUMNS = ("target_rpm", "rpm", "value", "low", "high", "sweeps", "dwells")
#: **The quantities of the summary's `ranges`**, in the format's order: points.csv's columns.
RESULTS_RANGED = ("rpm", "thrust_g", "power_w", "power_less_idle_w", "current_a", "supply_v", "sound_top_dba",
                  "sound_plane_dba", "sound_bottom_dba", "esc_temperature_c")
#: **points.csv's flags the summary counts**, in protocol.md's order; any other word, `dry_run`
#: among them, is counted under `other`.
RESULTS_COUNTED_FLAGS = ("unsettled", "aborted", "throttle_limited", "in_range", "near_power", "zero_drift",
                         "card_error", "room_changed")
#: **The members results.json works out**, compared within half a unit in the sixth significant
#: digit printed; every other number is a whole one, equal, or one copied from points.csv or
#: config.json, the very double.
WORKED_OUT_MEMBERS = ("duration_s", "grams_per_watt", "floor_dba")
#: The half unit of a printed 0: six significant digits print it as 0.00000.
PRINTED_ZERO_HALF_UNIT = 5e-6
#: **The most codes the board keeps** of the stops' reasons, and of the warnings', and the longest
#: one, in bytes (the crate's `results::LISTED_MOST` and `CODE_LONGEST`); a further or a longer one
#: is left out with a note.
RESULTS_LISTED_MOST = 64
RESULTS_CODE_LONGEST = 64
#: The code of a stop or a warning whose line names none: protocol.md's word for no value.
RESULTS_NO_CODE = "-"
#: **The longest line the board's report reads**, in bytes (the crate's `results::LONGEST_ROW`): the
#: board's longest line, 4,200 bytes, its quotes doubled in events.csv, with its time, client and
#: kind; a longer line of points.csv or events.csv is passed over, by the board and by the reference.
RESULTS_LONGEST_ROW = 8 * 1024 + 256
#: **The largest config.json the board reads** (the firmware's config.rs `LARGEST_FILE`), and the
#: most values and the deepest nesting its reader takes (the crate's json.rs `MOST_VALUES` and
#: `DEEPEST`): a file past any of them is unreadable to the board, its report's members null.
CONFIG_LARGEST_BYTES = 16 * 1024
CONFIG_MOST_VALUES = 4096
CONFIG_DEEPEST = 16
#: **config.json's members the board's report keeps** (the crate's `results::FACT_MEMBERS`), and the
#: most values it keeps of them (`results::FACTS_MOST_VALUES`), each counted as
#: [`CONFIG_MOST_VALUES`] counts them, a name given twice each time: past it, the file is unreadable
#: to the report. Its own config.json keeps 31.
RESULTS_FACT_MEMBERS = ("id", "kind", "name", "description", "dry_run", "state", "direction", "firmware", "started",
                        "finished", "propeller", "sweep", "base")
RESULTS_FACTS_MOST_VALUES = 128
#: **The white space the board's reader trims from a cell** (Rust's `str::trim`, Unicode's
#: White_Space): the analyzer's own `str.strip()` trims the separators U+001C to U+001F too.
BOARD_WHITE_SPACE = "".join(chr(code) for code in (0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x20, 0x85, 0xA0, 0x1680,
                                                   *range(0x2000, 0x200B), 0x2028, 0x2029, 0x202F, 0x205F,
                                                   0x3000))
#: **A finite number's text as Rust's `f64` reads one**: a sign, ASCII digits with a point and an
#: exponent, either optional -- never Python's underscores or another script's digits, which its
#: float() reads. An infinity or a NaN, which Rust reads too, is no value to the board either.
BOARD_FINITE_NUMBER = re.compile(r"[+-]?(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?")
#: **A whole number's text as Rust's `i64` reads one**: a sign and ASCII digits.
BOARD_INTEGER = re.compile(r"[+-]?[0-9]+")
#: **The top-level and the summary's members of results.json**, in the format's order.
RESULTS_MEMBERS = ("format", "made", "made_by", "experiment", "summary", "dwells", "notes")
RESULTS_SUMMARY_MEMBERS = ("duration_s", "points", "flags", "card_bytes", "ranges", "best_grams_per_watt", "room",
                           "stops", "warnings")
#: **The board's report's own files**, which `card_bytes` leaves out, at the experiment folder's top.
REPORT_FILES = ("results.json", "results.json.new")
#: **How long before its report's writing began a line may have been said** and still come after
#: the board counted the folder: the main loop's pass that sends the report's job, and the job's
#: start, take far less.
REPORT_EVENT_SLACK_US = 1_000_000
#: The most points a leg may have (the crate's `points::MOST_POINTS_IN_A_LEG`): more is refused.
MOST_POINTS_IN_A_LEG = 60

# --- the head's numbers (crates/experiment and firmware/src) -------------------------------------------

#: **An experiment's speed cap**: its top × 1.03 (sequence.rs's `SPEED_CAP_SHARE`), which motor.rs
#: rounds up to a whole RPM at the arming, so that the top's own target is never refused.
SPEED_CAP_SHARE = 1.03
#: The soft limit is capped at this share of `power_hard_limit_w` (turning.rs's `SOFT_CAP_SHARE`).
SOFT_CAP_SHARE = 0.9
#: **The charger's current when config.json's table has no whole entry at all**: the parameter's
#: default, as config.rs writes each setting's entry until the charger's label says otherwise.
DEFAULT_CHARGER_CURRENT_MA = 3000
#: The largest whole number a `u32` holds: a member the board reads as one must fit.
LARGEST_U32 = 4_294_967_295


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


#: **Files a computer adds to a folder it shows**, which no board writes: macOS's Finder keeps a
#: folder's view in .DS_Store, and Windows' Explorer its pictures and settings in Thumbs.db and
#: desktop.ini. macOS also keeps a file's own attributes in `._<name>` beside it on a FAT or exFAT
#: card, and in a ZIP it makes, under __MACOSX/ (`computers_own_file`).
COMPUTERS_OWN_FILES = (".DS_Store", "Thumbs.db", "desktop.ini")


def computers_own_file(name):
    """**Whether a file is one a computer added**, never the board's, by the last part of its name,
    `/` between the parts as an experiment and a pack name them: one of COMPUTERS_OWN_FILES, or a
    `._<name>` of macOS's. The analyzer reads none, so that a folder copied to a Mac, or a card a
    Mac has shown, is checked as the board left it: no such file counts in `card_bytes`, is held
    to index.csv or is taken for a loose recording."""
    leaf = name.rsplit("/", 1)[-1]
    if leaf in COMPUTERS_OWN_FILES:
        return True
    return leaf.startswith("._")


class Folder:
    """**An experiment's files in a folder** on disk, named by their paths inside it, `/` between,
    but the files a computer adds (`computers_own_file`)."""

    def __init__(self, path):
        self.path = path
        self.where = path
        self.leaf = os.path.basename(os.path.normpath(path))

    def names(self):
        found = []
        for walked, directories, files in os.walk(self.path):
            directories.sort()
            for name in sorted(files):
                if computers_own_file(name):
                    continue
                relative = os.path.relpath(os.path.join(walked, name), self.path)
                found.append(relative.replace(os.sep, "/"))
        return found

    def read(self, name):
        with open(os.path.join(self.path, *name.split("/")), "rb") as file:
            return file.read()

    def size(self, name):
        """A file's size in bytes, from its directory entry."""
        return os.path.getsize(os.path.join(self.path, *name.split("/")))


class Packed:
    """**An experiment's files inside a ZIP pack**, under its folder's prefix. `members` is the
    pack's, as `scan_pack` keys them: each member's ZipInfo by its name with `/` between the
    folders, read through that ZipInfo, whatever the name inside the pack."""

    def __init__(self, archive_path, archive, prefix, members):
        self.archive = archive
        self.members = members
        self.prefix = prefix
        self.where = f"{archive_path} ({prefix or 'its root'})"
        self.leaf = prefix.rstrip("/").split("/")[-1] if prefix else os.path.splitext(os.path.basename(archive_path))[0]

    def names(self):
        found = []
        for name in self.members:
            if name.startswith(self.prefix) and not name.endswith("/"):
                found.append(name[len(self.prefix):])
        return sorted(found)

    def read(self, name):
        return self.archive.read(self.members[self.prefix + name])

    def size(self, name):
        """A member's size in bytes, as the pack's directory gives it, the bytes the card held."""
        return self.members[self.prefix + name].file_size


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
            if computers_own_file(name):
                # macOS's `._31_bottom.wav` beside a recording is no recording.
                continue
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
    # Each member by its name with `/` between its folders, as the ZIP format has it: a pack zipped
    # on Windows by PowerShell 5.1's Compress-Archive has `\` there, which Python's zipfile turns
    # into `/` on Windows alone, so that without this the same pack would be an experiment on
    # Windows and loose recordings on macOS and Linux. Each member is read through its ZipInfo,
    # whatever its name inside the pack. The files a computer adds are left out, macOS's under
    # __MACOSX/ among them.
    members = {}
    for information in archive.infolist():
        name = information.filename.replace("\\", "/")
        if computers_own_file(name):
            continue
        members[name] = information
    names = [name for name in members if not name.endswith("/")]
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
        inputs.experiments.append(Packed(path, archive, prefix, members))
    for name in names:
        inside_experiment = any(name.startswith(prefix) for prefix in prefixes)
        if name.lower().endswith(".wav") and not inside_experiment:
            # The reader keeps its own member, as a default argument: a lambda would otherwise
            # read the loop's last one.
            inputs.recordings.append(LooseRecording(f"{path}: {name}", name.split("/")[-1],
                                                    lambda member=members[name], archive=archive: archive.read(member)))
    if "index.json" in present:
        try:
            index = json.loads(archive.read(members["index.json"]).decode("utf-8", errors="replace"))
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


def welch_power(counts, rate_hz, segment=SPECTRUM_SEGMENT):
    """**A power spectrum by Welch's method**: Hann windows of `segment` samples, or the whole
    recording when it is shorter, overlapping by half, each segment's mean removed, scaled as a
    spectrum (scipy's `scaling="spectrum"`): a sine of amplitude A in counts reads A² ÷ 2 in its
    band. The bands' frequencies and powers in counts²; none for fewer than 16 samples."""
    segment = min(segment, len(counts))
    if segment < 16:
        return numpy.array([]), numpy.array([])
    return signal.welch(counts, fs=rate_hz, window="hann", nperseg=segment, noverlap=segment // 2,
                        scaling="spectrum")


def welch_spectrum(counts, rate_hz):
    """**A spectrum by Welch's method** ([`welch_power`]), Hann windows of 4,096 overlapping by
    half, in dB SPL per band of the windows' width at the nominal sensitivity; a band of zeros minus
    infinity, which the chart and analysis.json leave out."""
    frequencies, power = welch_power(counts, rate_hz)
    with numpy.errstate(divide="ignore"):
        levels = 10.0 * numpy.log10(power) + NOMINAL_DB
    return frequencies, levels


# --- an experiment's files ----------------------------------------------------------------------------


class PointsRow:
    """**One points.csv row**: its window, the board's numbers as printed, and what the analyzer
    finds for the same window."""

    def __init__(self, number_in_file, row, header, board_rules=False):
        """`board_rules`: the cells read as the board's report reads them ([`board_points_rows`]) --
        white space trimmed as Rust trims it, numbers as Rust reads them -- for the reference
        results.json is checked against; else as the analyzer reads them."""
        if board_rules:
            spaces, read_number, read_whole, read_microseconds = BOARD_WHITE_SPACE, board_number, board_whole_number, \
                board_whole_i64
        else:
            spaces, read_number, read_whole, read_microseconds = None, number, whole_number, whole_number
        self.number = number_in_file
        self.row = row
        self.kind = row.get("kind", "").strip(spaces)
        self.sweep = read_whole(row.get("sweep"))
        attempt = read_whole(row.get("attempt"))
        # The crate's `attempt` column (decision D3) is optional: without it, every sweep's first.
        self.attempt = attempt if attempt is not None else (1 if self.sweep is not None else None)
        self.leg = row.get("leg", "").strip(spaces) or None
        self.index = read_whole(row.get("index"))
        self.target_rpm = read_number(row.get("target_rpm"))
        self.start_us = read_microseconds(row.get("start_us"))
        self.end_us = read_microseconds(row.get("end_us"))
        self.flags = [word for word in row.get("flags", "").split(";") if word.strip()]
        self.board = {}
        for quantity, (_, how, _) in QUANTITIES.items():
            if quantity in header:
                self.board[quantity] = read_whole(row.get(quantity)) if how == "count" else read_number(row.get(quantity))
        self.columns = [quantity for quantity in QUANTITIES if quantity in header]
        self.unchecked_columns = {name: read_number(row.get(name)) for name in UNCHECKED_COLUMNS if name in header}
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
        if name == RESULTS_JSON + ".new":
            # The board's report is made again from the files at any time, so its cut copy is no
            # data lost: a note, not a problem with the folder.
            experiment.notes.append(f"{name}: the board's report was cut by a reset; report id={experiment.id} makes it "
                                    "again")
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
        if row.worked_out:
            last_zero = {name: row.recomputed.get(name) for name in ("cell_mean", "current_a", "wake_read_pa")}
        else:
            last_zero = NotChecked(f"the zero before it could not be worked out ({reason})")
        last_zero_segment = row.segment
        last_zero_end_us = row.end_us

    # zero_drift, judged at each zero after over its sweep's zeros, as the board judges it
    # ([`zero_spreads`]): past 0.1 g the row must carry the flag; a zero of its sweep not worked out
    # leaves the judgement unknown; no zero of the sweep with the cell's mean is no drift.
    for row, spread in zero_spreads(experiment):
        if isinstance(spread, NotChecked):
            result["comparisons"].append(not_checked_entry(experiment, row, "flags (zero_drift)", spread.reason))
        elif spread is None:
            result["comparisons"].append(flag_entry(
                experiment, row, "zero_drift", "zero_drift" in row.flags, False,
                "no zero of its sweep has the cell's mean: nothing to drift"))
        else:
            result["comparisons"].append(flag_entry(
                experiment, row, "zero_drift", "zero_drift" in row.flags, spread > ZERO_DRIFT_G,
                f"the sweep's zeros are {spread:.4f} g apart, the limit {ZERO_DRIFT_G} g"))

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


def zero_spreads(experiment):
    """**How far apart each sweep's zeros are**, in g, as the board judges `zero_drift` (protocol.md,
    Steps; the crate's `window::zero_drift`): at each zero after, the greatest less the least of its
    sweep's zero cell means ÷ |counts_per_gram|, the list begun again at a zero before and at each
    zero after, which both ends one sweep's list and begins the next's. Rows without a window are
    passed over, and a zero without the cell's mean is left out, as the board leaves it.

    Returns (row, spread) for each zero after with a window, in points.csv's order: a number; None
    when no zero of the sweep has the cell's mean, which drifted nowhere; a `NotChecked` when one of
    them could not be worked out. None at all -- an empty list -- when config.json gives no usable
    `counts_per_gram` (missing, 0, or not a finite number), as no spread in grams can be made."""
    counts_per_gram = experiment.parameter("counts_per_gram")
    if not counts_per_gram:
        return []
    spreads = []
    sweep_zeros = []
    for row in experiment.rows:
        if not row.has_window() or not row.kind.startswith("zero"):
            continue
        cell_mean = row.recomputed.get("cell_mean")
        if row.kind == "zero_before":
            sweep_zeros = []
        if cell_mean is not None:
            sweep_zeros.append(cell_mean)
        if row.kind == "zero_after":
            # The cell means as numbers; a NotChecked among the sweep's zeros leaves fewer of them.
            means = [value for value in sweep_zeros if isinstance(value, float)]
            if len(means) < len(sweep_zeros):
                spreads.append((row, NotChecked("a zero of its sweep could not be worked out")))
            elif not means:
                spreads.append((row, None))
            else:
                spreads.append((row, (max(means) - min(means)) / abs(counts_per_gram)))
            # The zero after begins the next sweep's list, as the board's next sweep starts from it.
            sweep_zeros = [cell_mean] if cell_mean is not None else []
    return spreads


def zero_line(experiment):
    """**The zero line** (protocol.md, "Steps"): straight from each zero to the next, so a dwell's
    thrust, idle draw and wake are reckoned from the zeros on either side, interpolated at the
    window's middle. points.csv reckons each row from the last zero alone (decision D2), which the
    check compares; this is the analyzer's own, and what the charts draw. The zeros are chosen by
    their windows' times within the dwell's boot, not by the file's order, as a board holding a
    leg's rows may write its closing zero first; the zero after must be of the dwell's own sweep and
    attempt, so that no line runs across a stop and its inspection. A dwell after the last zero, as
    a cut experiment has, keeps the last zero's; a dwell that could not be placed in a boot, or a
    zero it would be reckoned from that could not be placed or worked out, leaves the line unknown.

    **Thrust per watt** (g/W) is the zero line's thrust over the zero line's power less the ESC's
    idle draw (readme.md, "Comparing propellers"), only where both are numbers and that power is
    above zero; unknown where either is."""
    zeros = [row for row in experiment.rows if row.kind.startswith("zero") and row.has_window()]
    counts_per_gram = experiment.parameter("counts_per_gram")
    for row in experiment.rows:
        if row.kind != "dwell" or not row.has_window():
            continue
        if row.segment is None:
            # Which boot's zeros it lies between is not known: the line's values unknown, where the
            # dwell has the numbers they would be reckoned from (a cell mean and a calibration, a
            # power), none where it has none; g/W follows them.
            unknown = NotChecked(row.placement)
            has_cell = row.recomputed.get("cell_mean") is not None and counts_per_gram
            has_power = row.recomputed.get("power_w") is not None
            row.derived.update({"zero_line": "not placed", "thrust_zero_line_g": unknown if has_cell else None,
                                "power_less_idle_zero_line_w": unknown if has_power else None,
                                "wake_zero_line_pa": unknown, "wake_corrected_pa": None})
            row.derived["grams_per_watt"] = grams_per_watt(row.derived["thrust_zero_line_g"],
                                                           row.derived["power_less_idle_zero_line_w"])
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
            # A zero placed in no boot may be another boot's: the line through it is unknown, even
            # where its numbers are known, as they are in the board's view.
            if before.segment is None:
                return NotChecked(f"the zero before it could not be placed in a boot ({before.placement})")
            first = before.recomputed.get(name)
            if isinstance(first, NotChecked):
                return NotChecked(f"the zero before it could not be worked out ({first.reason})")
            if not isinstance(first, float):
                return None
            if after is None:
                return first
            if after.segment is None:
                return NotChecked(f"the zero after it could not be placed in a boot ({after.placement})")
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
        # Thrust per watt: the drive's g/W, read against thrust (analysis.md), over the power less
        # the ESC's idle draw (readme.md), both from the zero line. Either missing gives none;
        # either unknown, the other there, leaves g/W unknown too.
        row.derived["grams_per_watt"] = grams_per_watt(row.derived["thrust_zero_line_g"],
                                                       row.derived["power_less_idle_zero_line_w"])


def grams_per_watt(thrust_g, less_idle_w):
    """**g/W from the zero line's thrust and power less idle**: each a number, None or a
    `NotChecked`. None when either is None, or the power is not above zero; the first `NotChecked`
    when either is one; else thrust ÷ power."""
    if thrust_g is None or less_idle_w is None:
        return None
    if isinstance(thrust_g, NotChecked):
        return thrust_g
    if isinstance(less_idle_w, NotChecked):
        return less_idle_w
    if less_idle_w > 0:
        return thrust_g / less_idle_w
    return None


#: **The quantities a chart takes from the zero line first**, each with its derived value's name:
#: thrust and the power less the ESC's idle draw, which points.csv reckons from the last zero alone.
ZERO_LINE_VALUES = {"thrust_g": "thrust_zero_line_g", "power_less_idle_w": "power_less_idle_zero_line_w"}


def chart_value(row, quantity, experiment):
    """**The value a chart and the tables draw**: the analyzer's own from the files when it has
    one, else points.csv's; thrust and the power less idle from the zero line first, then the
    analyzer's own reckoned from the last zero, then points.csv's; a dry run's speed is points.csv's,
    simulated."""
    if quantity in ZERO_LINE_VALUES:
        candidates = (row.derived.get(ZERO_LINE_VALUES[quantity]), row.recomputed.get(quantity), row.board.get(quantity))
        for value in candidates:
            if isinstance(value, float):
                return value
        return None
    recomputed = row.recomputed.get(quantity)
    if isinstance(recomputed, (float, int)) and not isinstance(recomputed, bool):
        return float(recomputed)
    board = row.board.get(quantity)
    return float(board) if board is not None else None


# --- the room (doc/protocol.md, Steps: the silence and the silence after) -------------------------------


def silence_rows(experiment, rows=None):
    """**The two silences' rows**, as a pair (before, after): the first `silence` row with a
    window, the silence before the sweeps, and the last `silence_after` row with a window, the
    silence after them -- the last, as a retry records again one whose files a reset lost. Either
    is None when points.csv has none, as a firmware before the silence after writes no such row.
    From the analyzer's own rows, or from `rows` given, as the board's report reads them."""
    before = None
    after = None
    if rows is None:
        rows = experiment.rows
    for row in rows:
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


# --- the acoustics: the loudest point and the noise across the run (doc/analysis.md, "Acoustics") ------


def whole_count(value):
    """**A count config.json gives, the blades or the pole pairs**: a JSON number that is a whole
    number from 1, as an int; None for anything else -- missing, null, a text, a boolean (which
    Python counts among the ints), 0, a fraction."""
    count = json_number(value)
    if count is None or not count.is_integer() or count < 1:
        return None
    return int(count)


def propeller_blades(experiment):
    """**The propeller's blades**, config.json's `propeller.blades`, or None: a baseline has no
    propeller, and a propeller whose blades are not given has no blade-passing tone."""
    return whole_count(member_object(experiment.config, "propeller").get("blades"))


def motor_pole_pairs(experiment):
    """**The motor's pole pairs**, config.json's `parameters.pole_pairs`, or None."""
    return whole_count(experiment.parameters.get("pole_pairs"))


def tone_orders(blades, pole_pairs):
    """**The tones listed at a dwell, each as an order of the shaft**: (name, order) in the
    table's order. The shaft, order 1; with blades, the blade-passing frequency (BPF), the blades'
    order, and its harmonics to 5 × BPF; without -- a baseline, or a propeller whose blades are not
    given -- the shaft's own orders to 5 × the shaft instead; and the motor's electrical frequency,
    its pole pairs' order, when they are given. A tone keeps its order at the base, whose own speed
    then places it ([`loudest_point`])."""
    orders = [("shaft", 1)]
    if blades is not None:
        orders.append(("BPF", blades))
        for multiple in range(2, HARMONICS_MOST + 1):
            orders.append((f"{multiple}×BPF", multiple * blades))
    else:
        for multiple in range(2, HARMONICS_MOST + 1):
            orders.append((f"{multiple}×shaft", multiple))
    if pole_pairs is not None:
        orders.append(("electrical", pole_pairs))
    return orders


def dwell_tones(orders, rpm):
    """**Each tone's frequency at a speed**: (name, order, Hz) for each of [`tone_orders`]'s, the
    shaft's frequency rpm ÷ 60, a tone above 20 kHz left out; none without a speed above zero."""
    if rpm is None or not rpm > 0:
        return []
    tones = []
    for name, order in orders:
        frequency_hz = order * rpm / 60.0
        if frequency_hz > HIGHEST_DRAWN_HZ:
            continue
        tones.append((name, order, frequency_hz))
    return tones


def tone_reach_hz(frequency_hz, band_hz):
    """**How far either side of a tone its level is looked for**: 2 % of its frequency, and at least
    one band ([`TONE_REACH`])."""
    return max(TONE_REACH * frequency_hz, band_hz)


def tone_level(frequencies, levels, frequency_hz):
    """**A tone's level in a spectrum**: the greatest band within its reach ([`tone_reach_hz`]);
    None where no band lies there, as above the recording's highest frequency, or every band there
    holds zeros."""
    if len(frequencies) < 2:
        return None
    band_hz = float(frequencies[1] - frequencies[0])
    reach = tone_reach_hz(frequency_hz, band_hz)
    inside = (frequencies >= frequency_hz - reach) & (frequencies <= frequency_hz + reach)
    found = levels[inside]
    found = found[numpy.isfinite(found)]
    if len(found) == 0:
        return None
    return float(numpy.max(found))


def spectrum_levels(power, offset_db):
    """**Powers in counts² as levels**, dB SPL at the nominal sensitivity less the position's offset;
    a band of zeros minus infinity, which no output writes."""
    with numpy.errstate(divide="ignore"):
        return 10.0 * numpy.log10(power) + NOMINAL_DB - offset_db


def file_spectrum(experiment, name, position):
    """**A microphone's file, as the acoustics read it**: Welch's method over the whole file
    ([`DWELL_SPECTRUM_SEGMENT`]) at the file's own rate, as a loose file's is taken, its windows as
    long in time as 16,384 samples at 48 kHz, on its first channel, as its levels are. Returns
    (spectrum, None), the spectrum the bands' frequencies, their powers in counts², their levels
    less the position's offset and the bands' width; or (None, why): "unread" for a file the
    analyzer cannot read, which [`analyze_recording`] has already named a problem, "short" for one
    that holds fewer than 16 samples, too few for a spectrum, as a microphone that delivered nothing
    leaves a header alone."""
    try:
        wav = read_wav(experiment.files.read(name))
    except (ValueError, OSError, struct.error):
        return None, "unread"
    # At another rate, as many samples as span 16,384 at 48 kHz, so that the bands are as wide;
    # read_wav refuses a rate of 0 or less.
    segment = max(16, round(DWELL_SPECTRUM_SEGMENT * wav.rate_hz / SAMPLE_RATE_HZ))
    frequencies, power = welch_power(wav.counts(0), wav.rate_hz, segment)
    if len(frequencies) < 2:
        return None, "short"
    offset_db = experiment.offsets_db.get(position, 0.0)
    spectrum = {"frequencies_hz": frequencies, "power": power, "levels_db": spectrum_levels(power, offset_db),
                "band_hz": float(frequencies[1] - frequencies[0]), "offset_db": offset_db}
    return spectrum, None


def recording_spectrum(experiment, row, position):
    """**A window's recording at a position** ([`file_spectrum`]), found by [`file_for`]; None
    when the window has no file there, or one without a spectrum."""
    name = file_for(experiment, row, position)
    if name is None:
        return None
    spectrum, _ = file_spectrum(experiment, name, position)
    return spectrum


def recording_a_weighted_db(experiment, name):
    """**A file's own A-weighted level at the nominal sensitivity**, no offset taken off, as
    recordings.csv's `a_weighted_db`; None for a file the analyzer cannot read, or one of zeros."""
    try:
        wav = read_wav(experiment.files.read(name))
    except (ValueError, OSError, struct.error):
        return None
    return sound_levels(wav.counts(0), wav.rate_hz)["a_weighted_db"]


def loudest_dwell(experiment):
    """**Which dwell is the loudest point** (analysis.md, "Acoustics"): among the settled dwells
    with a window -- one flagged `unsettled` or `aborted` passed over ([`is_settled`]) -- the one
    with the greatest A-weighted level at any microphone, each level as the charts take it
    ([`chart_value`]: the analyzer's own from the file, less the position's offset, else
    points.csv's). The first in points.csv's order wins a tie, and the first position in a dwell's.
    (row, position, level), or None when no settled dwell has a level."""
    found = None
    for row in experiment.rows:
        if not is_settled(row) or not row.has_window():
            continue
        for position in POSITIONS:
            level = chart_value(row, f"sound_{position}_dba", experiment)
            if level is None:
                continue
            # Strictly louder: a level equal to the one found, later, leaves the first.
            if found is None or level > found[2]:
                found = (row, position, level)
    return found


def no_loudest_words(experiment):
    """**Why an experiment has no loudest point**, as the report's line says it."""
    dwells = [row for row in experiment.rows if row.kind == "dwell"]
    if not dwells:
        return "points.csv has no dwell, as a run of its silences alone has none"
    settled = [row for row in dwells if is_settled(row) and row.has_window()]
    if not settled:
        return "no dwell is settled: each is flagged unsettled or aborted, or has no window"
    return "no settled dwell has a level at any microphone"


def base_dwell(base_experiment, rpm):
    """**The base's dwell the loudest point is set against**: among the base's settled dwells with
    a window and a recording at any microphone, the one whose measured speed is nearest `rpm`, the
    first in its points.csv's order on a tie. (row, its speed, accepted), accepted when it is within
    5 % of `rpm` ([`BASE_SPEED_REACH`]); (None, None, False) when the base has no such dwell."""
    nearest = None
    for row in base_experiment.rows:
        if not is_settled(row) or not row.has_window():
            continue
        speed = chart_value(row, "rpm", base_experiment)
        if speed is None:
            continue
        recorded = False
        for position in POSITIONS:
            if file_for(base_experiment, row, position) is not None:
                recorded = True
        if not recorded:
            continue
        if nearest is None or abs(speed - rpm) < abs(nearest[1] - rpm):
            nearest = (row, speed)
    if nearest is None:
        return None, None, False
    row, speed = nearest
    return row, speed, abs(speed - rpm) <= BASE_SPEED_REACH * rpm


def strongest_peaks(spectrum, tones, shaft_hz):
    """**The strongest other peaks of a spectrum**: its local maxima from 20 Hz to 20 kHz -- a band
    above both its neighbours, scipy's `find_peaks`, which takes a flat top at its middle --
    standing 6 dB or more above the floor around them, the median of the bands within a sixth of an
    octave either side, and at least ten bands either side ([`PEAK_ABOVE_FLOOR_DB`]); none within a
    listed tone's reach ([`tone_reach_hz`], where that tone's level was read), nor within a louder
    peak's, as a tone spread by a wandering speed is one peak; the strongest five, loudest first:
    each one's frequency, its level, and its ratio to the shaft, None without a shaft's
    frequency."""
    frequencies = spectrum["frequencies_hz"]
    levels = spectrum["levels_db"]
    # A band of zeros, minus infinity, is below every other band and never a peak: find_peaks and
    # the floor's median are given a finite number for it, below the quietest band.
    finite = levels[numpy.isfinite(levels)]
    if len(finite) == 0:
        return []
    searched = numpy.where(numpy.isfinite(levels), levels, float(numpy.min(finite)) - 1.0)
    candidates, _ = signal.find_peaks(searched)
    reach_bands = PEAK_FLOOR_BANDS * spectrum["band_hz"]
    found = []
    for index in candidates:
        frequency_hz = float(frequencies[index])
        if frequency_hz < LOWEST_DRAWN_HZ or frequency_hz > HIGHEST_DRAWN_HZ or not math.isfinite(levels[index]):
            continue
        near_a_tone = False
        for _, _, tone_hz in tones:
            if abs(frequency_hz - tone_hz) <= tone_reach_hz(tone_hz, spectrum["band_hz"]):
                near_a_tone = True
        if near_a_tone:
            continue
        # The floor around it, the peak's own bands among them: a median, which a few loud bands
        # hardly move. The frequencies rise, so searchsorted finds where the reach begins and ends.
        lowest = min(frequency_hz * 2.0 ** -PEAK_FLOOR_OCTAVES, frequency_hz - reach_bands)
        highest = max(frequency_hz * 2.0 ** PEAK_FLOOR_OCTAVES, frequency_hz + reach_bands)
        first = int(numpy.searchsorted(frequencies, lowest, side="left"))
        end = int(numpy.searchsorted(frequencies, highest, side="right"))
        floor = float(numpy.median(searched[first:end]))
        if levels[index] - floor < PEAK_ABOVE_FLOOR_DB:
            continue
        found.append((float(levels[index]), frequency_hz))
    # Loudest first; Python's sort is stable, so equal levels stay in frequency order.
    found.sort(key=lambda peak: peak[0], reverse=True)
    peaks = []
    for level, frequency_hz in found:
        if len(peaks) == PEAKS_MOST:
            break
        # A tone that a wandering speed spreads over a few bands can leave two maxima close
        # together: the louder one stands for it, and one within its reach, as a listed tone's
        # ([`tone_reach_hz`]), is the same tone again.
        same_tone = False
        for kept in peaks:
            if abs(frequency_hz - kept["frequency_hz"]) <= tone_reach_hz(kept["frequency_hz"], spectrum["band_hz"]):
                same_tone = True
        if same_tone:
            continue
        peaks.append({"frequency_hz": frequency_hz, "level_db": level,
                      "shaft_ratio": frequency_hz / shaft_hz if shaft_hz else None})
    return peaks


def loudest_point(experiment, base_experiment=None):
    """**The run's loudest point** (analysis.md, "Acoustics"): the dwell [`loudest_dwell`] finds,
    with what it carried and how it sounded, against the base at equal speed.

    - Its loads, each as the charts take it ([`chart_value`]): sweep, attempt, leg and index, the
      target and the measured speed, thrust, electrical power, the power less the ESC's idle draw,
      and g/W less idle, the one over the other where that power is above zero.
    - Its levels: each microphone's A-weighted level as the charts take it, and its unweighted
      level from its file, both less the position's offset. Where the offsets are unknown, both
      the file's own at the nominal sensitivity, as the spectra are: points.csv's, which the charts
      then take, has the board's offset off, and one line would hold two references.
    - Its spectra ([`recording_spectrum`]), one per microphone with a file at that window.
    - Its tones ([`tone_orders`]) from the measured speed, each microphone's level at each
      ([`tone_level`]); none for a dry run, whose speeds are simulated, or without a speed.
    - The base, the experiment's base among the inputs: its settled dwell nearest in speed within
      5 % ([`base_dwell`]), its spectra, and each tone's level there at the same order of the base's
      own measured speed, and the difference, microphone by microphone.
    - The strongest other peaks of the loudest microphone's spectrum ([`strongest_peaks`]); of the
      loudest microphone with a spectrum when it has none.
    - Notes, each a line the report shows: why a part is missing.

    A dict, or None when no settled dwell has a level ([`no_loudest_words`] says why)."""
    found = loudest_dwell(experiment)
    if found is None:
        return None
    row, loudest_position, _ = found
    notes = []
    rpm = chart_value(row, "rpm", experiment)
    thrust_g = chart_value(row, "thrust_g", experiment)
    less_idle_w = chart_value(row, "power_less_idle_w", experiment)
    point = {"row": row, "label": row.label, "sweep": row.sweep, "attempt": row.attempt, "leg": row.leg,
             "index": row.index, "target_rpm": row.target_rpm, "rpm": rpm, "thrust_g": thrust_g,
             "power_w": chart_value(row, "power_w", experiment), "power_less_idle_w": less_idle_w,
             "grams_per_watt": grams_per_watt(thrust_g, less_idle_w), "position": loudest_position,
             "levels": {}, "spectra": {}, "tones": [], "peaks": [], "base": None, "base_spectra": {},
             "notes": notes, "dry_run": experiment.dry_run}
    if not experiment.offsets_known:
        notes.append(f"the microphones' offsets are {experiment.offsets_source}: the levels, the spectra and the tones "
                     "at the INMP441's nominal sensitivity, each level the file's own")
    for position in POSITIONS:
        charted = chart_value(row, f"sound_{position}_dba", experiment)
        name = file_for(experiment, row, position)
        a_weighted = charted
        if not experiment.offsets_known:
            # The analyzer's level is the file's own, at the nominal sensitivity, as the unweighted
            # one beside it is; none without a file it reads.
            a_weighted = recording_a_weighted_db(experiment, name) if name is not None else None
        unweighted = row.derived.get(f"sound_{position}_unweighted_db")
        if isinstance(unweighted, float):
            # As the A-weighted level is taken: less the position's offset.
            unweighted -= experiment.offsets_db.get(position, 0.0)
        else:
            unweighted = None
        if a_weighted is not None or unweighted is not None:
            point["levels"][position] = {"a_weighted_db": a_weighted, "unweighted_db": unweighted}
        if name is None:
            if charted is not None:
                notes.append(f"the {position} microphone has no file at this dwell: no spectrum there")
            continue
        spectrum, why = file_spectrum(experiment, name, position)
        if why == "unread":
            notes.append(f"the {position} microphone's file could not be read: no spectrum there")
            continue
        if why == "short":
            notes.append(f"the {position} microphone's file holds too few samples for a spectrum, fewer than 16")
            continue
        point["spectra"][position] = spectrum

    # The tones, from the measured speed: a dry run's speed is a simulated motor's, which turned
    # nothing, so it has none.
    blades = propeller_blades(experiment)
    pole_pairs = motor_pole_pairs(experiment)
    tones = []
    if experiment.dry_run:
        notes.append("a dry run: its speeds are simulated, so no tone is worked out")
    elif rpm is None or not rpm > 0:
        notes.append("no measured speed at this dwell: no tone is worked out")
    else:
        tones = dwell_tones(tone_orders(blades, pole_pairs), rpm)
        if blades is None:
            if experiment.kind == "baseline":
                whose = "a baseline has no propeller"
            else:
                whose = "config.json gives the propeller no whole number of blades"
            notes.append(f"{whose}: the shaft's orders alone, no blade-passing tone")
        if pole_pairs is None:
            notes.append("config.json gives no pole pairs: no electrical tone")

    # The base: its dwell nearest in speed, within 5 %.
    base_rpm = None
    if base_experiment is not None:
        if rpm is None or not rpm > 0:
            notes.append(f"no measured speed at this dwell: the base {base_experiment.id} is not set against it")
        else:
            base_row, base_rpm, accepted = base_dwell(base_experiment, rpm)
            if base_row is None:
                notes.append(f"the base {base_experiment.id} has no settled dwell with a recording: the spectrum is "
                             "drawn without it")
            elif not accepted:
                notes.append(f"the base {base_experiment.id} has no settled dwell within "
                             f"{BASE_SPEED_REACH * 100:g} % of {rpm:,.0f} RPM: its nearest, {base_row.label}, turned "
                             f"at {base_rpm:,.0f} RPM, {(base_rpm - rpm) / rpm * 100.0:+.1f} %; the spectrum is drawn "
                             "without the base")
            else:
                point["base"] = {"experiment": base_experiment.id, "sweep": base_row.sweep, "attempt": base_row.attempt,
                                 "leg": base_row.leg, "index": base_row.index, "rpm": base_rpm,
                                 "label": base_row.label, "dry_run": base_experiment.dry_run}
                if base_experiment.dry_run:
                    notes.append(f"the base {base_experiment.id} is a dry run: its speeds are simulated, and nothing "
                                 "turned in its recordings")
                # One side's levels less the microphones' offsets and the other's at the nominal
                # sensitivity: each difference then carries that microphone's offset, which the
                # analyzer cannot take off. Both unknown, both are at the nominal sensitivity.
                if base_experiment.offsets_known != experiment.offsets_known:
                    if experiment.offsets_known:
                        notes.append(f"the base {base_experiment.id}'s microphones' offsets are "
                                     f"{base_experiment.offsets_source}: its spectra and tones at the INMP441's nominal "
                                     "sensitivity and this experiment's less their offsets, so each difference carries "
                                     "that microphone's offset")
                    else:
                        notes.append(f"the base {base_experiment.id}'s spectra and tones are less its microphones' "
                                     "offsets and this experiment's at the INMP441's nominal sensitivity, so each "
                                     "difference carries that microphone's offset")
                for position in POSITIONS:
                    spectrum = recording_spectrum(base_experiment, base_row, position)
                    if spectrum is not None:
                        point["base_spectra"][position] = spectrum

    # Each tone's level at each microphone, and at the base the same order of its own speed.
    for name, order, frequency_hz in tones:
        entry = {"name": name, "order": order, "frequency_hz": frequency_hz, "levels_db": {},
                 "base_frequency_hz": None, "base_levels_db": {}, "delta_db": {}}
        for position, spectrum in point["spectra"].items():
            entry["levels_db"][position] = tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], frequency_hz)
        if point["base"] is not None:
            entry["base_frequency_hz"] = order * base_rpm / 60.0
            for position in point["spectra"]:
                base_level = None
                spectrum = point["base_spectra"].get(position)
                if spectrum is not None:
                    base_level = tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], entry["base_frequency_hz"])
                entry["base_levels_db"][position] = base_level
                level = entry["levels_db"][position]
                entry["delta_db"][position] = level - base_level if level is not None and base_level is not None else None
        point["tones"].append(entry)

    # The peaks of the loudest microphone's spectrum, or of the loudest that has one.
    peaks_position = None
    if loudest_position in point["spectra"]:
        peaks_position = loudest_position
    else:
        loudest = None
        for position in point["spectra"]:
            level = point["levels"].get(position, {}).get("a_weighted_db")
            if level is not None and (loudest is None or level > loudest):
                loudest, peaks_position = level, position
        if peaks_position is not None:
            notes.append(f"the {loudest_position} microphone, the loudest, has no spectrum: the peaks are the "
                         f"{peaks_position} microphone's")
    point["peaks_position"] = peaks_position
    if peaks_position is not None:
        shaft_hz = rpm / 60.0 if tones else None
        point["peaks"] = strongest_peaks(point["spectra"][peaks_position], tones, shaft_hz)
    return point


def map_bands():
    """**The noise map's bands** ([`MAP_BAND_NUMBERS`]): their centres and their lower and upper
    edges, in Hz, each edge worked out once from its own exponent, so that one band's upper edge is
    the next one's lower to the last bit."""
    centres = []
    lowers = []
    uppers = []
    for number in MAP_BAND_NUMBERS:
        centres.append(1000.0 * 2.0 ** (number / MAP_BANDS_PER_OCTAVE))
        lowers.append(1000.0 * 2.0 ** ((number - 0.5) / MAP_BANDS_PER_OCTAVE))
        uppers.append(1000.0 * 2.0 ** ((number + 0.5) / MAP_BANDS_PER_OCTAVE))
    return numpy.array(centres), numpy.array(lowers), numpy.array(uppers)


def band_levels(spectrum, offset_db):
    """**A recording's spectrum in the noise map's bands** ([`map_bands`]): each the greatest of the
    powers of the spectrum's bands whose frequencies lie in it, from its lower edge to below its
    upper, as a level less the position's offset, so that the map reads on the spectrum's own scale,
    dB SPL per band of 2.93 Hz, and a tone keeps its level, within the window's 1.4 dB, at every
    frequency. An energy mean would share a tone's power with the bands beside it, 8 dB low at 1 kHz
    and 18 dB at 10 kHz, and its contrast against the noise with it; the greatest band reads
    broadband noise a dB or two above its level per band. A map band narrower than the spectrum's
    bands holds none of their frequencies -- below about 100 Hz, where a 1/24 octave is narrower
    than 2.93 Hz -- and takes the band holding its centre. NaN for a band above the spectrum's
    highest frequency, which the recording cannot hold; minus infinity for a band of zeros."""
    frequencies = spectrum["frequencies_hz"]
    power = spectrum["power"]
    centres, lowers, uppers = map_bands()
    # The first spectrum band at or above each edge: a map band holds those from its lower edge's
    # first to before its upper edge's, and as the map's bands share their edges, each one's run
    # ends where the next one's begins.
    firsts = numpy.searchsorted(frequencies, lowers, side="left")
    ends = numpy.searchsorted(frequencies, uppers, side="left")
    counts = ends - firsts
    # Each run's greatest at once: numpy's maximum.reduceat takes the greatest from each index given
    # to the next one, the last to the array's end, so the last run's end is given as an index too,
    # on an array one zero longer, so that it may be its very end; that last one is then dropped.
    # An empty run's "greatest" is the one band at its index, which the loop replaces.
    padded = numpy.append(power, 0.0)
    greatest = numpy.maximum.reduceat(padded, numpy.append(firsts, ends[-1]))[:-1]
    values = numpy.full(len(centres), numpy.nan)
    for band in range(len(centres)):
        if counts[band] > 0:
            values[band] = greatest[band]
            continue
        # The spectrum's band holding the centre: k covers (k ± ½) × its width.
        holding = int(math.floor(centres[band] / spectrum["band_hz"] + 0.5))
        if holding < len(power):
            values[band] = power[holding]
    return spectrum_levels(values, offset_db)


def map_marks(experiment, row):
    """**The marks on a dwell's column of the noise map**: (name, Hz) at its shaft, BPF and 2×BPF
    from its measured speed ([`dwell_tones`]), the shaft alone without blades; none for a silence,
    for a dry run, whose speeds are simulated, or without a speed."""
    if row.kind != "dwell" or experiment.dry_run:
        return []
    marks = []
    for name, _, frequency_hz in dwell_tones(tone_orders(propeller_blades(experiment), None),
                                             chart_value(row, "rpm", experiment)):
        if name in ("shaft", "BPF", "2×BPF"):
            marks.append((name, frequency_hz))
    return marks


def noise_map(experiment):
    """**The noise across the run** (analysis.md, "Acoustics"): every recorded window in
    points.csv's order, as measured -- the silence, each dwell, an unsettled or aborted one too, and
    the silence after; a zero records nothing -- one column each, and for each microphone with a
    recording among them, its spectrum in the map's bands ([`band_levels`]): a column where it has no
    file, one the analyzer cannot read, or one too short for a spectrum, blank (NaN). Returns
    `columns`, each with its row, its label (the target speed, "room" for a silence), whether it is
    flagged unsettled or aborted, and its marks ([`map_marks`]); `positions`; `levels`, by position,
    bands × columns; and, by position, the columns `missing` a file, those whose file was `unread`,
    and those whose file was too `short` ([`file_spectrum`])."""
    columns = []
    for row in experiment.rows:
        if not row.records() or not row.has_window():
            continue
        label = "room" if row.kind in SILENCES else format_number(row.target_rpm)
        flagged = "unsettled" in row.flags or "aborted" in row.flags
        columns.append({"row": row, "label": label, "flagged": flagged, "marks": map_marks(experiment, row)})
    centres, _, _ = map_bands()
    positions = []
    levels = {}
    missing = {}
    unread = {}
    short = {}
    for position in POSITIONS:
        values = numpy.full((len(centres), len(columns)), numpy.nan)
        found = 0
        missing[position] = 0
        unread[position] = 0
        short[position] = 0
        for number, column in enumerate(columns):
            name = file_for(experiment, column["row"], position)
            if name is None:
                missing[position] += 1
                continue
            spectrum, why = file_spectrum(experiment, name, position)
            if why == "unread":
                unread[position] += 1
                continue
            if why == "short":
                short[position] += 1
                continue
            values[:, number] = band_levels(spectrum, experiment.offsets_db.get(position, 0.0))
            found += 1
        # A microphone with no file at any window is not mapped; one with a file it cannot read, or
        # one too short, is, its columns blank and the caption saying why.
        if found or unread[position] or short[position]:
            positions.append(position)
            levels[position] = values
    return {"columns": columns, "positions": positions, "levels": levels, "missing": missing, "unread": unread,
            "short": short, "offsets_known": experiment.offsets_known, "offsets_from": experiment.offsets_source}


def map_scale(noise):
    """**The noise map's colour scale, one for all of the run's microphones**: from its quietest
    band to its loudest, a band of zeros left out, as it is drawn at the floor; the boundaries in dB,
    5 dB apart ([`MAP_STEP_DB`]), from the quietest rounded down to a step to the step above the
    loudest, so that every level falls inside. 0 to 5 dB when no band has a level."""
    lowest = None
    highest = None
    for position in noise["positions"]:
        values = noise["levels"][position]
        finite = values[numpy.isfinite(values)]
        if len(finite) == 0:
            continue
        if lowest is None or float(numpy.min(finite)) < lowest:
            lowest = float(numpy.min(finite))
        if highest is None or float(numpy.max(finite)) > highest:
            highest = float(numpy.max(finite))
    if lowest is None:
        return numpy.array([0.0, MAP_STEP_DB])
    floor = math.floor(lowest / MAP_STEP_DB) * MAP_STEP_DB
    top = (math.floor(highest / MAP_STEP_DB) + 1) * MAP_STEP_DB
    steps = int(round((top - floor) / MAP_STEP_DB))
    return floor + MAP_STEP_DB * numpy.arange(steps + 1)


def map_values(levels, boundaries):
    """**A microphone's map as drawn**: a band of zeros, minus infinity, at the scale's floor; a
    blank band, NaN, left for the background."""
    values = numpy.array(levels, dtype=float)
    values[numpy.isneginf(values)] = boundaries[0]
    return values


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
        "results_format": RESULTS_FORMAT,
        "results_tolerance": "a number worked out within half a unit in the sixth significant digit results.json "
                             "printed, × (1 + 1e-9), + 1e-12; whole numbers, words and copied numbers equal",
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
    # The board's report, from each experiment's own files alone.
    for experiment, outcome in analysis.experiments:
        try:
            outcome["results"] = check_results(experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            outcome["results"] = {"verdict": "not run", "compared": 0, "disagreements": [], "comparisons": [],
                                  "refused": "the analyzer failed on results.json", "refused_part": None}
            experiment.problems.append("the analyzer failed on results.json: " + traceback.format_exc(limit=3))
    # The acoustics (analysis.md, "Acoustics"): the loudest point against its base, which needs every
    # experiment's levels and its base found, and the noise across the run, each read from the WAV
    # files while a pack's members can still be read. Nothing they find changes the check.
    # Each kept in the outcome only once it is whole: one that failed is left out of the report,
    # and said among the problems.
    for experiment, outcome in analysis.experiments:
        try:
            outcome["loudest_point"] = loudest_point(experiment, experiment.base_experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            experiment.problems.append("the analyzer failed on the loudest point: " + traceback.format_exc(limit=3))
        try:
            outcome["noise_map"] = noise_map(experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            experiment.problems.append("the analyzer failed on the noise across the run: "
                                       + traceback.format_exc(limit=3))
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
    """The charts' look: the palette's inks, hairline grid, the system sans, text kept as text, and
    the SVG's ids made from a fixed salt, so that the same chart is the same bytes every run."""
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


#: **The most characters of a text from an input that a chart's legend shows**, more than a board's
#: id ever has; a longer one is cut, as one past some 2,500 characters would widen a PNG chart past
#: what matplotlib's Agg can draw.
LEGEND_TEXT_LONGEST = 64


def legend_text(value):
    """**A text from an input as a chart's legend shows it**, a base's id: on one line
    ([`one_line`]); each character UTF-8 cannot carry, a lone surrogate, which an undecodable byte
    of a name becomes, `?`, as the files write it, since FreeType, which measures every text, takes
    none; at most [`LEGEND_TEXT_LONGEST`] characters, its last `…` where it is cut. Its `$` are
    drawn as they are ([`legend_as_written`])."""
    # encode's `errors="replace"` writes `?` for each character it cannot encode.
    text = one_line(value).encode("utf-8", errors="replace").decode("utf-8")
    if len(text) > LEGEND_TEXT_LONGEST:
        text = text[:LEGEND_TEXT_LONGEST - 1] + "…"
    return text


def legend_as_written(legend):
    """**A legend's labels drawn as they are written**, never as TeX: matplotlib reads what lies
    between two `$` as mathematics, and a base's id there holding them would be drawn as other
    glyphs or, where it is no TeX matplotlib knows, stop the report. The legend's labels alone: an
    axis's ticks keep matplotlib's TeX, in which a logarithmic axis writes its 10², 10³ and 10⁴."""
    for text in legend.get_texts():
        text.set_parse_math(False)


def chart_content(figure, chart_format):
    """**A figure as its chart's file holds it** (doc/analysis.md, "The analyzer"), the figure closed
    after; drawn to the edge of what it holds, as `bbox_inches="tight"` cuts it.

    - SVG ([`SVG`]), standalone, as text: matplotlib's XML prologue, the `xmlns`, a width, a height
      and a viewBox; every colour the light palette's as it is, no page's variable, on the figure's
      opaque background of the surface colour (chart_style's `figure.facecolor`); its text kept as
      text in the system's sans-serif ([`CHART_FONTS`]); its ids from chart_style's salt and no
      date in its metadata, so that the same inputs give the same bytes.
    - PNG ([`PNG`]), as bytes: the same chart at 150 dots an inch, on the same background."""
    if chart_format == PNG:
        drawn = io.BytesIO()
        figure.savefig(drawn, format="png", dpi=PNG_DOTS_PER_INCH, bbox_inches="tight")
        pyplot.close(figure)
        return drawn.getvalue()
    buffer = io.StringIO()
    figure.savefig(buffer, format="svg", bbox_inches="tight", metadata={"Date": None})
    pyplot.close(figure)
    text = buffer.getvalue()
    # The system's sans-serif for every text. matplotlib 3.10 and later name the family in
    # `font-family`; 3.6 to 3.9 in the `font` shorthand, after the style, the weight and the size,
    # which are kept: `font: 10px 'DejaVu Sans', ...`, or at 3.6.0 `font: 10px 'sans-serif'`, which
    # CSS reads as a family of that name, so that a viewer would draw it in its default font, a
    # serif one. `\1` in a replacement is what the first group in parentheses matched.
    def fonts_of(tag):
        """A start tag, matched, as it is written with its fonts the system's sans-serif."""
        written = re.sub(r"font: ([^;\"]*?[0-9.]+px) [^;\"]*", r"font: \1 " + CHART_FONTS, tag.group(0))
        return re.sub(r"font-family:[^;\"]*", "font-family: " + CHART_FONTS, written)

    # Rewritten inside each start tag alone, whose style attribute is where matplotlib writes a
    # font: a chart's text and its comments lie between the tags and may hold a base's id, which
    # may itself read `font-family:`. matplotlib writes every `<` and `>` of a text, an attribute or
    # a comment as `&lt;` and `&gt;`, so `<` and a letter begins a start tag, and the next `>` ends
    # it; a comment begins `<!`, an end tag `</` and the XML prologue `<?`. re.sub calls `fonts_of`
    # with each tag matched, and puts what it returns in its place.
    return re.sub(r"<[A-Za-z][^<>]*>", fonts_of, text)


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


def chart_against_speed(groups, y_label, speeds_simulated, chart_format, reference=None, note=None):
    """**One chart against the speed**: each group a sweep's leg (up filled, down open and dashed),
    a base's legs as a thin grey line, and a horizontal reference such as the silence's level; its
    file's content in `chart_format` ([`chart_content`])."""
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
        legend = axes.legend(handles=legend_handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9,
                             labelcolor=SECONDARY_INK, handlelength=2.6)
        legend_as_written(legend)
        return chart_content(figure, chart_format)


def spectrum_chart(frequencies, levels, chart_format, y_label, series_label=None, more=None):
    """A spectrum on a logarithmic frequency axis, its file's content in `chart_format`."""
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
        return chart_content(figure, chart_format)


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
        # A dry-run base's speeds are a simulated motor's: said where the base is named. Its id is
        # a text from an input, shown as a legend can show it.
        simulated = ", a dry run: speeds simulated" if base_experiment.dry_run else ""
        legend = f"base {legend_text(base_experiment.id)}{simulated}"
        add(base_experiment, lambda sweep: MUTED_INK, lambda sweep: legend, True)

    def sweep_legend(sweep):
        return f"sweep {sweep}" if sweep is not None and sweep <= len(SERIES) else "later sweeps"

    add(experiment, sweep_colour, sweep_legend, False)
    return groups


# The quantities set against the base, each with its unit; thrust and the two powers get a
# percentage too. analysis.json's settled points take the same six, in this order.
DELTA_QUANTITIES = ((("thrust_g", "g"), ("power_w", "W"), ("power_less_idle_w", "W"))
                    + tuple((f"sound_{position}_dba", "dB") for position in POSITIONS))


def is_settled(row):
    """**Whether a row is a settled dwell** (protocol.md, "The base"): a dwell on the up or the down
    leg, with a target, not flagged `unsettled` or `aborted`. A stopped attempt's completed dwells
    were measured, and count."""
    if row.kind != "dwell" or row.leg not in ("up", "down") or row.target_rpm is None:
        return False
    return "unsettled" not in row.flags and "aborted" not in row.flags


def settled_dwells(experiment, quantity):
    """**The settled dwells that have `quantity`**, with their speed and value as the charts take
    them ([`chart_value`]): (row, speed, value) in points.csv's order, a dwell without either left
    out, so that each quantity takes its own mean speed over the dwells that have it."""
    found = []
    for row in experiment.rows:
        if not is_settled(row):
            continue
        speed = chart_value(row, "rpm", experiment)
        value = chart_value(row, quantity, experiment)
        if speed is None or value is None:
            continue
        found.append((row, speed, value))
    return found


def settled_points(experiment, quantity):
    """**An experiment's settled points for one quantity** (protocol.md, "The base"): each target speed
    the mean of its dwells over its legs and sweeps, a dwell flagged `unsettled` or `aborted` left out;
    a list of (target, mean speed, mean value), sorted by the mean speed, a tie in the order its
    targets first appear (a stable sort over a dict, which keeps the order its keys were added in).
    Points share a target across legs and sweeps; a down leg offset by half a step has targets of
    its own."""
    by_target = {}
    for row, speed, value in settled_dwells(experiment, quantity):
        by_target.setdefault(row.target_rpm, []).append((speed, value))
    points = []
    for target, pairs in by_target.items():
        speeds = [speed for speed, _ in pairs]
        values = [value for _, value in pairs]
        points.append((target, sum(speeds) / len(speeds), sum(values) / len(values)))
    return sorted(points, key=lambda point: point[1])


def settled_ranges(experiment, quantity):
    """**Each settled point's range across the sweeps** (protocol.md, "Analysis", Deltas: "each
    point's mean and range across them, the legs averaged"): each sweep's value at a target is the
    mean of that sweep's settled dwells there, its legs and attempts pooled; `low` and `high` are the
    least and greatest of those values, given only when two or more sweeps have one, else None.
    The dwells and their values are [`settled_points`]'s.

    Returns a dict by target: {"low", "high", "sweeps": how many sweeps have a value there,
    "dwells": how many settled dwells were pooled}."""
    by_target = {}
    for row, _, value in settled_dwells(experiment, quantity):
        # setdefault twice: the target's dict of sweeps, then the sweep's list of values.
        by_target.setdefault(row.target_rpm, {}).setdefault(row.sweep, []).append(value)
    ranges = {}
    for target, by_sweep in by_target.items():
        sweep_values = [sum(values) / len(values) for values in by_sweep.values()]
        low = high = None
        if len(sweep_values) >= 2:
            low, high = min(sweep_values), max(sweep_values)
        ranges[target] = {"low": low, "high": high, "sweeps": len(sweep_values),
                          "dwells": sum(len(values) for values in by_sweep.values())}
    return ranges


def settled_table(experiment, quantity):
    """**One quantity's settled points with their ranges**, as analysis.json's `settled` gives
    them: [target, mean speed, mean value, low, high, sweeps, dwells] per point, in
    [`settled_points`]'s order."""
    ranges = settled_ranges(experiment, quantity)
    rows = []
    for target, speed, value in settled_points(experiment, quantity):
        span = ranges[target]
        rows.append([target, speed, value, span["low"], span["high"], span["sweeps"], span["dwells"]])
    return rows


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
        if not is_settled(row):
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


# --- the head's numbers: the limits at the experiment's voltage, from its config.json ------------------


def json_number(value):
    """**A JSON member as a number**: a finite int or float, as a float; None for a member missing,
    `null`, a boolean (which Python counts among the ints), a text, or anything else -- a member of
    another type is none, never an error, as the board's reading of config.json has it. An integer
    past a double's range is none too: the board's reading of its text gives an infinity."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    try:
        # float() refuses an int past a double's range, where a text past it reads as infinite.
        number_value = float(value)
    except OverflowError:
        return None
    if not math.isfinite(number_value):
        return None
    return number_value


def json_whole(value):
    """**A JSON member as a whole number the board reads as a `u32`**: an integer token from 0 to
    2³² − 1, as Rust's `parse::<u32>` reads its text; None for anything else, `9000.0` among them,
    which that parse refuses."""
    if isinstance(value, bool) or not isinstance(value, int):
        return None
    if value < 0 or value > LARGEST_U32:
        return None
    return value


def json_text(value):
    """A JSON member as a text; None for anything else."""
    return value if isinstance(value, str) else None


def member_object(container, name):
    """A member that is a JSON object, as a dict; an empty one for a member missing or of another
    type, so that its own members read as missing."""
    value = container.get(name) if isinstance(container, dict) else None
    return value if isinstance(value, dict) else {}


def throttle_ceiling(speed_cap_rpm, throttle_margin, kv, volts):
    """**The throttle ceiling** (motor.rs's `ceiling`, protocol.md's "The supply"): 1999 × the speed
    cap × `throttle_margin` ÷ (kv × V), rounded half away from zero as Rust's `round` does, held
    within 1 to 1999; 1999 without a speed cap, or at no voltage. None when the voltage, kv or the
    margin is not known, or kv is not above zero, as no ceiling can be worked out. motor.rs works
    it in single precision, so the board's may sit a step from this one.

    A ceiling past a double's range, as absurd numbers in a hand-edited config.json give, is held
    as Rust's saturating `as u32` and the clamp hold it: an infinity 1999, minus infinity or no
    number at all (∞ ÷ ∞, 0 ÷ 0) 1."""
    if speed_cap_rpm == 0:
        return THROTTLE_FULL_SCALE
    if volts is None or kv is None or throttle_margin is None:
        return None
    if volts <= 0:
        return THROTTLE_FULL_SCALE
    if kv <= 0:
        return None
    # motor.rs's order: the full scale times the cap, times the margin, over kv × V. A float product
    # or quotient past a double's range is an infinity, never an error, but Python refuses to divide
    # by the zero kv × V may underflow to, where Rust gives an infinity of the numerator's sign, or
    # NaN for 0 ÷ 0: done here by hand.
    numerator = THROTTLE_FULL_SCALE * float(speed_cap_rpm) * throttle_margin
    denominator = kv * volts
    if denominator != 0.0:
        ceiling = numerator / denominator
    elif numerator != 0.0:
        ceiling = math.copysign(math.inf, numerator)
    else:
        ceiling = math.nan
    if not math.isfinite(ceiling):
        # floor() takes no infinity and no NaN: Rust's `as u32` saturates the one and makes the
        # other 0, which the clamp then holds.
        return THROTTLE_FULL_SCALE if ceiling > 0 else 1
    # floor(x + 0.5): half away from zero for x ≥ 0, where Python's own round() takes half to even;
    # below zero the clamp's lower end, 1, holds either way.
    return min(max(math.floor(ceiling + 0.5), 1), THROTTLE_FULL_SCALE)


def charger_current(table, setting_v):
    """**The charger's current**, in mA, by config.rs's rule (`charger_current_ma_at_rest`) at the
    experiment's setting: the table's whole entry for `setting_v`; else its smallest whole entry,
    the safe one for a charger its label does not describe; else 3,000 mA, the parameter's
    default."""
    entries = table if isinstance(table, dict) else {}
    if setting_v is not None:
        # The table's members are named by the setting in volts: "9".
        entry = json_whole(entries.get(str(setting_v)))
        if entry is not None:
            return entry
    whole = []
    for value in entries.values():
        entry = json_whole(value)
        if entry is not None:
            whole.append(entry)
    if whole:
        return min(whole)
    return DEFAULT_CHARGER_CURRENT_MA


def head_numbers(experiment):
    """**The head's numbers**, the report's facts of the supply and the limits, from the experiment's
    own config.json alone, at its kept voltage V: `supply.voltage_mv`, else an older file's `setting_v` × 1000
    (supply.rs's `kept_voltage_mv`). Each number from its JSON text as a float; a member missing or
    of another type gives None for what needs it.

    - `supply_voltage_mv`, V in mV, and `supply_setting_v`, the setting it is near;
    - `supply_top_rpm`, kv × V, the motor's unloaded speed at full throttle;
    - `cell_rating_g` and `weighed_mass_g`, as config.json holds them;
    - `throttle_max`, the throttle ceiling ([`throttle_ceiling`]) at V with the speed cap the top
      × 1.03 rounded up to a whole RPM, as motor.rs sets it at the arming. **At the experiment's
      voltage**, as no file records the arming's own: while armed, motor.rs works it out again at
      each INA226 result from the loaded voltage, so under load it was higher by the supply's sag;
    - `charger_current_ma` ([`charger_current`]) and `soft_limit_w`, turning.rs's: that share of
      the charger's power at V, capped at 90 % of `power_hard_limit_w`;
    - the thrusts at which the range rule and the force stop act (check.rs's `limits`): lifting,
      `range_percent` and `force_limit_percent` of `cell_rating_g` plus `moving_mass_g`; pushing,
      that share less the moving mass and the propeller's weighed mass, the mass counted only when
      above zero, negated. None without `moving_mass_g`, as a cell never calibrated has none.

    Returns a dict of the twelve, in the format's order."""
    config = experiment.config
    parameters = member_object(config, "parameters")
    supply = member_object(config, "supply")
    voltage_mv = json_whole(supply.get("voltage_mv"))
    setting_v = json_whole(supply.get("setting_v"))
    if voltage_mv is not None:
        kept_mv = voltage_mv
    elif setting_v is not None:
        kept_mv = setting_v * 1000
    else:
        kept_mv = None
    volts = kept_mv / 1000.0 if kept_mv is not None else None
    kv = json_number(parameters.get("kv"))
    top_rpm = json_number(member_object(config, "sweep").get("top_rpm"))
    # No top, no speed cap: motor.rs's ceiling is then the throttle's full scale. The cap rounded up
    # as motor.rs's `ceil() as u32` rounds it, which saturates: past a u32's range, its largest.
    speed_cap_rpm = 0
    if top_rpm is not None and top_rpm > 0:
        cap = top_rpm * SPEED_CAP_SHARE
        speed_cap_rpm = min(math.ceil(cap), LARGEST_U32) if math.isfinite(cap) else LARGEST_U32
    charger_ma = charger_current(config.get("charger_current_ma"), setting_v)
    soft_percent = json_number(parameters.get("power_soft_percent"))
    hard_w = json_number(parameters.get("power_hard_limit_w"))
    soft_limit_w = None
    if soft_percent is not None and hard_w is not None and volts is not None:
        # turning.rs's order: the charger's power, its share, then the cap.
        charger_power_w = charger_ma * volts / 1000.0
        soft_w = soft_percent * charger_power_w / 100.0
        cap_w = SOFT_CAP_SHARE * hard_w
        soft_limit_w = cap_w if soft_w > cap_w else soft_w
    rating_g = json_number(parameters.get("cell_rating_g"))
    moving_mass_g = json_number(parameters.get("moving_mass_g"))
    weighed_mass_g = json_number(member_object(config, "propeller").get("weighed_mass_g"))
    propeller_g = weighed_mass_g if weighed_mass_g is not None and weighed_mass_g > 0 else 0.0
    thrusts = {}
    for name, percent_name in (("range", "range_percent"), ("force", "force_limit_percent")):
        percent = json_number(parameters.get(percent_name))
        if moving_mass_g is None or rating_g is None or percent is None:
            thrusts[name] = (None, None)
            continue
        # The share multiplied before it is divided, as check.rs's `share_of_rating_g`.
        share_g = percent * rating_g / 100.0
        thrusts[name] = (share_g + moving_mass_g, -(share_g - moving_mass_g - propeller_g))
    return {
        "supply_voltage_mv": kept_mv,
        "supply_setting_v": setting_v,
        "supply_top_rpm": kv * volts if kv is not None and volts is not None else None,
        # These two as config.json holds them: 100 stays 100.
        "cell_rating_g": copied_number(parameters.get("cell_rating_g")),
        "throttle_max": throttle_ceiling(speed_cap_rpm, json_number(parameters.get("throttle_margin")), kv, volts),
        "charger_current_ma": charger_ma,
        "soft_limit_w": soft_limit_w,
        "weighed_mass_g": copied_number(member_object(config, "propeller").get("weighed_mass_g")),
        "range_thrust_g": thrusts["range"][0],
        "force_thrust_g": thrusts["force"][0],
        "range_push_g": thrusts["range"][1],
        "force_push_g": thrusts["force"][1],
    }


def supply_words(head):
    """**The report's "Supply" fact**: "8,986 mV, near the 9 V setting; the charger 3,000 mA; the
    motor's unloaded top 26,059 RPM (kv × V)"; None without a voltage."""
    if head["supply_voltage_mv"] is None:
        return None
    words = f"{head['supply_voltage_mv']:,} mV"
    if head["supply_setting_v"] is not None:
        words += f", near the {head['supply_setting_v']} V setting"
    words += f"; the charger {head['charger_current_ma']:,} mA"
    if head["supply_top_rpm"] is not None:
        words += f"; the motor's unloaded top {head['supply_top_rpm']:,.0f} RPM (kv × V)"
    return words


def limits_words(head):
    """**The report's "Limits at the experiment's voltage" fact**: the throttle ceiling, said to be
    at that voltage, as the board while armed works it again from the loaded one; the soft limit;
    the thrusts at which the range rule and the force stop act, lifting and pushing; the cell's
    rating and the weighed mass. None when none of them is known."""
    parts = []
    if head["throttle_max"] is not None:
        parts.append(f"the throttle ceiling {head['throttle_max']} of {THROTTLE_FULL_SCALE} (while armed, the board "
                     "works it out again at each INA226 result from the loaded voltage, so under load it was higher "
                     "by the supply's sag)")
    if head["soft_limit_w"] is not None:
        parts.append(f"the soft limit {head['soft_limit_w']:.2f} W")
    for rule, lifting, pushing in (("the range rule", "range_thrust_g", "range_push_g"),
                                   ("the force stop", "force_thrust_g", "force_push_g")):
        if head[lifting] is not None:
            parts.append(f"{rule} at {head[lifting]:.2f} g lifting, {head[pushing]:.2f} g pushing")
    if head["cell_rating_g"] is not None:
        parts.append(f"the cell rated {head['cell_rating_g']:g} g")
    if head["weighed_mass_g"] is not None:
        parts.append(f"the propeller weighed {head['weighed_mass_g']:g} g")
    return "; ".join(parts) if parts else None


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


def deltas_markdown(experiment, base_experiment):
    """**The table of deltas** under an experiment's charts, in Markdown: one row per settled point,
    thrust and the electrical power with their base values, deltas and percentages, the power less
    the ESC's idle draw as its delta in W and %, and each microphone's delta in dB; empty without a
    base or a point."""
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
        # The power less the ESC's idle draw: its delta beside the power's, in W and %.
        entry = entries.get("power_less_idle_w")
        if entry is None:
            row += ["", ""]
        elif entry["note"] == "no_base":
            row += ["no base", ""]
        else:
            row += [shown(entry["delta"], 2), shown(entry["delta_percent"], 1)]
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
              "Base (W)", "Δ power (W)", "Δ power (%)", "Δ less idle (W)", "Δ less idle (%)"]
    header += [f"Δ {position} (dB)" for position in POSITIONS]
    words = (f"The base, {literal(base_experiment.id)}, at each settled point's mean speed, interpolated between its "
             "own two nearest settled points; \"no base\" outside its range, as nothing is extrapolated. Each point "
             "is the mean of its legs and sweeps; \"less idle\" is the electrical power less the ESC's idle draw, "
             f"from the zero line.{simulated}")
    return "\n\n".join(["### Against the base", words,
                        table_markdown("Against the base", header, rows, numeric=tuple(range(0, len(header))))])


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


def experiment_charts(experiment, base_experiment, charts):
    """**An experiment's charts**: thrust, electrical power and each microphone's level against the
    speed, each only when there is something to draw; a microphone's chart with the room's floor
    as its dotted line ([`room_reference`]). Each drawn into `charts` ([`Charts`]), named by a word
    of its own; returns (title, caption, link) triples, each caption Markdown."""
    drawn = []
    simulated = experiment.dry_run
    note = "Dry run: speeds simulated" if simulated else None
    # Worked out here, not taken from the outcome, so that a chart can be drawn from an experiment
    # alone, as the tests draw one.
    room = room_floor(experiment)
    # Each chart's quantity, its axis, its title, its caption and the word that names its file.
    specifications = [("thrust_g", "Thrust (g)", "Thrust against speed",
                       "Thrust from the zero line, straight between the zeros either side of each dwell.",
                       "thrust_against_speed")]
    specifications.append(("power_w", "Electrical power (W)", "Electrical power against speed",
                           "The mean of V × I at the ESC, from the INA226's results in each window.",
                           "power_against_speed"))
    for position in POSITIONS:
        # The caption's end is said once the dotted line is known.
        specifications.append((f"sound_{position}_dba", "A-weighted level (dB)",
                               f"The {position} microphone's A-weighted level against speed",
                               "From each dwell's WAV file through the board's A-weighting, less the position's "
                               "offset", f"sound_{position}_against_speed"))
    for quantity, y_label, title, caption, what in specifications:
        groups = chart_groups(experiment, quantity, base_experiment)
        own = [group for group in groups if not group["base"]]
        if not own:
            continue
        reference = None
        if quantity.startswith("sound_"):
            # "sound_top_dba" -> "top": the position between the prefix and the unit.
            position = quantity[len("sound_"):-len("_dba")]
            reference, caption = room_reference(room, position, caption)
        if simulated:
            title = "Dry run: " + title[0].lower() + title[1:]
        if base_experiment is not None:
            caption += f" The base, {literal(base_experiment.id)}, as a thin grey line without markers"
            caption += (": a dry run, its speeds simulated." if base_experiment.dry_run else ".")
        link = charts.add(experiment.id, what,
                          chart_against_speed(groups, y_label, simulated, charts.format, reference, note))
        drawn.append((title, caption, link))
    return drawn


#: The frequency axes' ticks, in Hz: the acoustics' charts run from 20 Hz to 20 kHz.
FREQUENCY_TICKS_HZ = (20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000)


def frequency_label(frequency_hz):
    """A frequency axis's tick: "20", "500", "1k", "20k"."""
    if frequency_hz >= 1000:
        return f"{frequency_hz / 1000:g}k"
    return f"{frequency_hz:g}"


def drawn_bands(spectrum):
    """**The bands a chart draws of a spectrum**: 20 Hz to 20 kHz, a band of zeros left out."""
    frequencies = spectrum["frequencies_hz"]
    levels = spectrum["levels_db"]
    return (frequencies >= LOWEST_DRAWN_HZ) & (frequencies <= HIGHEST_DRAWN_HZ) & numpy.isfinite(levels)


#: **A spectrum's line is drawn at the chart's own resolution**: where more than two bands share one
#: of this many slivers of a decade, about one to a pixel of the chart shown, their least and their
#: greatest, in frequency order, so that every peak and every valley still shows; loudest_spectra.csv
#: keeps every band.
DRAWN_SLIVERS_PER_DECADE = 300
#: **The spectrum chart's levels run from this far below its loudest band**, so that a valley as
#: deep as the fake's rounding of its samples, some 140 dB down, does not flatten the rest of the
#: chart; loudest_spectra.csv keeps every band.
SPECTRUM_DEPTH_DB = 100.0


def drawn_line(spectrum):
    """**A spectrum's line as the chart draws it** ([`DRAWN_SLIVERS_PER_DECADE`]): the frequencies
    and levels of the bands [`drawn_bands`] keeps, each sliver of more than two of them drawn by its
    least and its greatest."""
    keep = drawn_bands(spectrum)
    frequencies = spectrum["frequencies_hz"][keep]
    levels = spectrum["levels_db"][keep]
    slivers = numpy.floor(numpy.log10(frequencies) * DRAWN_SLIVERS_PER_DECADE)
    chosen = []
    start = 0
    while start < len(frequencies):
        end = start
        while end < len(frequencies) and slivers[end] == slivers[start]:
            end += 1
        if end - start <= 2:
            chosen.extend(range(start, end))
        else:
            least = start + int(numpy.argmin(levels[start:end]))
            greatest = start + int(numpy.argmax(levels[start:end]))
            chosen.extend(sorted({least, greatest}))
        start = end
    return frequencies[chosen], levels[chosen]


def loudest_spectrum_chart(point, chart_format):
    """**The loudest point's spectra** (analysis.md, "Acoustics"): each microphone's a line in the
    series' colours, in points.csv's order of the positions, drawn at the chart's resolution
    ([`drawn_line`]); the base's at its matched dwell beneath, each a thinner line in grey without
    markers, as the charts draw a base; each tone a vertical rule with its name above the plot, a
    tone below 20 Hz, off the chart, in the tones table alone; the frequency on a logarithmic axis
    from 20 Hz to 20 kHz, the levels from 100 dB below the loudest band ([`SPECTRUM_DEPTH_DB`]). Its
    file's content in `chart_format` ([`chart_content`])."""
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 3.8))
        handles = []
        band_hz = None
        drawn = []
        for position in POSITIONS:
            spectrum = point["spectra"].get(position)
            if spectrum is None:
                continue
            band_hz = spectrum["band_hz"]
            colour = SERIES[POSITIONS.index(position)]
            frequencies, levels = drawn_line(spectrum)
            drawn.append(levels)
            axes.plot(frequencies, levels, color=colour, linewidth=1.0, zorder=3)
            handles.append(Line2D([], [], color=colour, linewidth=2, label=position))
        for position in POSITIONS:
            spectrum = point["base_spectra"].get(position)
            if spectrum is None:
                continue
            frequencies, levels = drawn_line(spectrum)
            drawn.append(levels)
            axes.plot(frequencies, levels, color=MUTED_INK, linewidth=0.75, zorder=2)
        if point["base_spectra"]:
            handles.append(Line2D([], [], color=MUTED_INK, linewidth=BASE_LINE_WIDTH,
                                  label=f"base {legend_text(point['base']['experiment'])}"))
        # Each tone's rule beneath the spectra, its name above the plot, where no line runs, read
        # upwards. A name closer than a line of text to one already placed goes up a tier, its rule
        # drawn up to it: the electrical tone may fall beside a harmonic, and one blade's BPF is
        # the shaft's own frequency. Widths in points, from the axes' share of the 7.2 by 3.8 inches.
        across_points = axes.get_position().width * 7.2 * 72
        up_points = axes.get_position().height * 3.8 * 72
        longest = max([len(tone["name"]) for tone in point["tones"]] + [1])
        # A tier as tall as the longest name, about 0.55 of the 8-point font a character, and a gap.
        tier_height = (longest * 8 * 0.55 + 6) / up_points
        placed = []
        for tone in sorted(point["tones"], key=lambda tone: tone["frequency_hz"]):
            frequency_hz = tone["frequency_hz"]
            if not LOWEST_DRAWN_HZ <= frequency_hz <= HIGHEST_DRAWN_HZ:
                # Off the chart, the shaft of a slow dwell: its rule would be clipped and its name,
                # which is not, would stand beside the level axis. The tones table lists it.
                continue
            axes.axvline(frequency_hz, color=SECONDARY_INK, linewidth=0.8, linestyle=(0, (2, 2)), zorder=1)
            across = (math.log10(frequency_hz / LOWEST_DRAWN_HZ) / math.log10(HIGHEST_DRAWN_HZ / LOWEST_DRAWN_HZ)
                      * across_points)
            tier = 0
            crowded = True
            while crowded:
                crowded = False
                for other_across, other_tier in placed:
                    if other_tier == tier and abs(across - other_across) < 11.0:
                        crowded = True
                if crowded:
                    tier += 1
            placed.append((across, tier))
            height = 1.01 + tier * tier_height
            if tier:
                axes.plot([frequency_hz, frequency_hz], [1.0, height], color=SECONDARY_INK, linewidth=0.8,
                          linestyle=(0, (2, 2)), transform=axes.get_xaxis_transform(), clip_on=False)
            axes.text(frequency_hz, height, tone["name"], transform=axes.get_xaxis_transform(), rotation=90,
                      ha="center", va="bottom", fontsize=8, color=SECONDARY_INK)
        levels = numpy.concatenate(drawn) if drawn else numpy.array([])
        if len(levels):
            loudest = float(numpy.max(levels))
            axes.set_ylim(max(float(numpy.min(levels)), loudest - SPECTRUM_DEPTH_DB) - 2.0, loudest + 4.0)
        axes.set_xscale("log")
        axes.set_xlim(LOWEST_DRAWN_HZ, HIGHEST_DRAWN_HZ)
        axes.set_xticks(FREQUENCY_TICKS_HZ, [frequency_label(frequency) for frequency in FREQUENCY_TICKS_HZ])
        axes.minorticks_off()
        axes.set_xlabel("Frequency (Hz)")
        width = f"{band_hz:.2f} Hz" if band_hz is not None else "band"
        axes.set_ylabel(f"Level per {width} band (dB SPL)")
        for side in ("top", "right"):
            axes.spines[side].set_visible(False)
        axes.tick_params(length=0)
        legend = axes.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9,
                             labelcolor=SECONDARY_INK)
        legend_as_written(legend)
        return chart_content(figure, chart_format)


def map_label_stride(count):
    """**How often the noise map's columns are labelled**: every one up to 40 ([`MAP_LABELS_MOST`]),
    else every n-th, n the fewest that keeps them to 40."""
    return max(1, math.ceil(count / MAP_LABELS_MOST))


def map_labelled(columns):
    """**Which of the noise map's columns are labelled**: every n-th ([`map_label_stride`]) and
    each silence, "room", wherever it falls; an n-th closer than n columns to a silence left
    unlabelled, so that no two labels come closer than the n-th's do."""
    stride = map_label_stride(len(columns))
    silences = []
    for number, column in enumerate(columns):
        if column["row"].kind in SILENCES:
            silences.append(number)
    labelled = []
    for number in range(len(columns)):
        if number in silences:
            labelled.append(number)
            continue
        if number % stride != 0:
            continue
        near_a_silence = False
        for silence in silences:
            if abs(number - silence) < stride:
                near_a_silence = True
        if not near_a_silence:
            labelled.append(number)
    return labelled


def map_rules(columns):
    """**The rules between the noise map's columns**: (the column after the rule, "sweep" or
    "leg"): a sweep's rule where the kind, the sweep or the attempt changes -- between the silence
    and the first sweep, between sweeps or a sweep's attempts, and before the silence after -- and
    a leg's where the leg alone does; and the columns that begin a sweep's attempt, each named
    above it."""
    rules = []
    beginnings = []
    for number, column in enumerate(columns):
        row = column["row"]
        before = columns[number - 1]["row"] if number > 0 else None
        if before is not None:
            if (before.kind, before.sweep, before.attempt) != (row.kind, row.sweep, row.attempt):
                rules.append((number, "sweep"))
            elif before.leg != row.leg:
                rules.append((number, "leg"))
        if row.kind == "dwell" and (before is None or before.kind != "dwell"
                                    or (before.sweep, before.attempt) != (row.sweep, row.attempt)):
            beginnings.append(number)
    return rules, beginnings


def noise_map_chart(noise, position, boundaries, chart_format):
    """**One microphone's noise across the run** (analysis.md, "Acoustics"): one column per recorded
    window in the order measured, all of equal width; up the side the frequency, 20 Hz to 20 kHz,
    each 1/24-octave band a row; the colour the level of its loudest 2.93 Hz band ([`band_levels`]),
    in steps of 5 dB on the scale all the run's microphones share ([`map_scale`]). The image is one
    pixel per window and band, drawn without smoothing (matplotlib's `interpolation="none"`, which
    the SVG keeps at its own size and marks to be drawn pixelated), so that a run of hundreds of
    windows stays small and every column keeps its width at any zoom. A blank column, a file
    missing, unread or too short, is left transparent, the chart's background; a band of zeros is
    drawn at the floor ([`map_values`]). On each dwell's column, short marks at its shaft, BPF and
    2×BPF ([`map_marks`]); between the sweeps, and between the legs, rules in the chart's background,
    which read as gaps, never wider than a quarter of a column; × above an unsettled or aborted
    dwell; each column labelled by its target speed, every n-th past 40, and each silence "room"
    ([`map_labelled`]). No line at the left edge: the image is its own, and the line would hide the
    silence's column when the columns are narrower than it."""
    columns = noise["columns"]
    count = len(columns)
    _, lowers, uppers = map_bands()
    values = map_values(noise["levels"][position], boundaries)
    steps = len(boundaries) - 1
    colours = matplotlib.colormaps[MAP_COLOURS].resampled(steps)
    norm = BoundaryNorm(boundaries, steps)
    # The frequency drawn as its logarithm on a plain axis, as the image's rows are even steps of
    # it; the ticks are put back in Hz.
    bottom = math.log10(lowers[0])
    top = math.log10(uppers[-1])
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 4.0))
        image = axes.imshow(numpy.ma.masked_invalid(values), cmap=colours, norm=norm, origin="lower", aspect="auto",
                            interpolation="none", extent=(0, count, bottom, top))
        axes.set_xlim(0, count)
        axes.set_ylim(math.log10(LOWEST_DRAWN_HZ), math.log10(HIGHEST_DRAWN_HZ))
        axes.grid(False)
        axes.set_yticks([math.log10(frequency) for frequency in FREQUENCY_TICKS_HZ],
                        [frequency_label(frequency) for frequency in FREQUENCY_TICKS_HZ])
        axes.set_ylabel("Frequency (Hz)")
        # The marks: one short line per dwell and tone across the middle of its column, white edged
        # in black, so that the tone in the image shows either side of it; all of them one line,
        # broken by NaN between marks, so that the SVG holds one path, not one a mark.
        mark_x = []
        mark_y = []
        for number, column in enumerate(columns):
            for _, frequency_hz in column["marks"]:
                height = math.log10(frequency_hz)
                mark_x += [number + 0.2, number + 0.8, numpy.nan]
                mark_y += [height, height, numpy.nan]
        if mark_x:
            axes.plot(mark_x, mark_y, color=MARK_INK, linewidth=1.0, solid_capstyle="butt", zorder=3,
                      path_effects=[patheffects.withStroke(linewidth=2.4, foreground=MARK_EDGE)])
        # A column's width in points: the axes' share of the figure's 7.2 inches, among the columns.
        column_points = axes.get_position().width * 7.2 * 72 / max(count, 1)
        # The rules ([`map_rules`]), in the chart's background so that they read as gaps, a sweep's
        # wider than a leg's, and neither wider than a quarter of a column: a run of hundreds of
        # windows makes columns narrower than a rule, which would hide the silences and each sweep's
        # top dwell, where its tones are loudest.
        rules, beginnings = map_rules(columns)
        for number, kind in rules:
            width = 1.6 if kind == "sweep" else 0.7
            axes.axvline(number, color=SURFACE, linewidth=min(width, 0.25 * column_points), zorder=2)
        # Each sweep's name above its first column, on a second tier when the last name on the
        # first would run into it, as a retry early in a sweep follows its first attempt closely;
        # left out only when both tiers are taken there.
        named_until = [0.0, 0.0]
        for number in beginnings:
            tier = 0
            if number < named_until[0]:
                tier = 1
            if number < named_until[tier]:
                continue
            row = columns[number]["row"]
            name = f"sweep {row.sweep}"
            if row.attempt is not None and row.attempt > 1:
                name += f", attempt {row.attempt}"
            axes.text(number + 0.1, 1.06 + 0.07 * tier, name, transform=axes.get_xaxis_transform(), ha="left",
                      va="bottom", fontsize=8, color=SECONDARY_INK)
            # Its width in columns, about 0.55 of the font's 8 points a character, and a gap.
            named_until[tier] = number + (len(name) * 8 * 0.55 + 6) / column_points
        flagged = [number + 0.5 for number, column in enumerate(columns) if column["flagged"]]
        if flagged:
            axes.plot(flagged, [1.025] * len(flagged), linestyle="none", marker="x", markersize=5,
                      markeredgewidth=1.4, color=INK, transform=axes.get_xaxis_transform(), clip_on=False)
        positions = []
        labels = []
        for number in map_labelled(columns):
            positions.append(number + 0.5)
            labels.append(columns[number]["label"])
        axes.set_xticks(positions, labels, rotation=90, fontsize=8)
        axes.set_xlabel("Each window as measured: the target speed (RPM), or the room in a silence")
        for side in ("top", "right", "left"):
            axes.spines[side].set_visible(False)
        axes.tick_params(length=0)
        # The scale's legend in its own 5 dB steps, labelled at each step while a dozen labels fit,
        # else at the multiples of 10, 20 or 40 dB.
        spacing = MAP_STEP_DB
        while (boundaries[-1] - boundaries[0]) / spacing > 12:
            spacing *= 2
        ticks = [boundary for boundary in boundaries if boundary % spacing == 0]
        colourbar = figure.colorbar(image, ax=axes, ticks=ticks, pad=0.015, fraction=0.035, aspect=30)
        # The colour is a 2.93 Hz band's level, the loudest in each 1/24 octave ([`band_levels`]):
        # on the spectrum chart's scale, not a 1/24-octave band's level.
        colourbar.set_label(f"Loudest {DWELL_BAND_HZ:.2f} Hz band (dB SPL)", color=SECONDARY_INK)
        colourbar.ax.tick_params(length=0, labelsize=8, colors=SECONDARY_INK)
        colourbar.outline.set_visible(False)
        return chart_content(figure, chart_format)


# --- the board's report: results.json, worked out again from the same files ------------------------------


def dry_run_member(value):
    """**config.json's `dry_run` as results.json's boolean**: "yes" is true and "no" false, as the
    board writes them; a JSON true or false as itself; anything else, a missing member included,
    None. config.json's member alone decides here, never README.txt or the flags."""
    if value is True or value == "yes":
        return True
    if value is False or value == "no":
        return False
    return None


def copied_number(value):
    """A number copied from config.json as it is, an integer staying one; None for anything else,
    an integer past a double's range among them, as [`json_number`] reads none there. An integer
    past 2⁵³, where doubles skip whole numbers, as the double the board reads it as and copies."""
    if json_number(value) is None:
        return None
    if isinstance(value, int) and abs(value) > 2 ** 53:
        return float(value)
    return value


def results_experiment(config):
    """**results.json's experiment**: config.json's members copied one by one, each None where it
    is missing or of another type, `dry_run` as a boolean ([`dry_run_member`]), the base it names
    as its text, never read."""
    propeller = member_object(config, "propeller")
    sweep = member_object(config, "sweep")
    copied = {}
    for name in ("id", "kind", "name", "description"):
        copied[name] = json_text(config.get(name))
    copied["dry_run"] = dry_run_member(config.get("dry_run"))
    for name in ("state", "direction", "firmware", "started", "finished"):
        copied[name] = json_text(config.get(name))
    copied["propeller"] = {"id": json_text(propeller.get("id")), "diameter_mm": copied_number(propeller.get("diameter_mm")),
                           "blades": copied_number(propeller.get("blades")),
                           "material": json_text(propeller.get("material")),
                           "weighed_mass_g": copied_number(propeller.get("weighed_mass_g")),
                           "strength_limit_rpm": copied_number(propeller.get("strength_limit_rpm"))}
    copied["sweep"] = {name: copied_number(sweep.get(name))
                       for name in ("start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm", "down_offset_rpm", "dwell_s",
                                    "sweeps", "speed_cap_rpm")}
    copied["base"] = json_text(config.get("base"))
    return copied


def as_u32(value):
    """**A whole number as the board reads one into a `u32`**: from 0 to 2³² − 1; None for
    anything else, as the crate's points.csv reader has it."""
    if isinstance(value, int) and not isinstance(value, bool) and 0 <= value <= LARGEST_U32:
        return value
    return None


def ratio_of(thrust_g, less_idle_w):
    """**g/W as results.json works it out** (the crate's `results::grams_per_watt`): points.csv's
    thrust over its power less idle, only where that power is above 0 and the quotient a number;
    None else. points.csv's own numbers, never the analyzer's zero line."""
    if thrust_g is None or less_idle_w is None or not less_idle_w > 0:
        return None
    ratio = thrust_g / less_idle_w
    return ratio if math.isfinite(ratio) else None


def unix_ms_from_iso_8601(text):
    """**A moment in ISO 8601 back to Unix milliseconds**, line for line the crate's
    `files::unix_ms_from_iso_8601`: `YYYY-MM-DDTHH:MM:SS` then `Z` or `±HH:MM`, ASCII digits only,
    the hour, the minute and the second in range and the date one the calendar has; None for any
    other text. The offset is taken off, so that two moments compare whatever zone each is in."""
    if not isinstance(text, str):
        return None
    data = text.encode("utf-8")
    if len(data) < 19:
        return None
    moment, zone = data[:19], data[19:]

    def digits(part):
        if not part or not all(48 <= byte <= 57 for byte in part):
            return None
        return int(part.decode("ascii"))

    if zone == b"Z":
        offset_min = 0
    elif len(zone) == 6 and zone[3:4] == b":" and zone[0:1] in (b"+", b"-"):
        hours, minutes = digits(zone[1:3]), digits(zone[4:6])
        if hours is None or minutes is None or minutes > 59:
            return None
        offset_min = (hours * 60 + minutes) * (1 if zone[0:1] == b"+" else -1)
    else:
        return None
    for place, separator in ((4, b"-"), (7, b"-"), (10, b"T"), (13, b":"), (16, b":")):
        if moment[place:place + 1] != separator:
            return None
    numbers = [digits(moment[start:end]) for start, end in ((0, 4), (5, 7), (8, 10), (11, 13), (14, 16), (17, 19))]
    if any(number is None for number in numbers):
        return None
    year, month, day, hour, minute, second = numbers
    if hour > 23 or minute > 59 or second > 59:
        return None
    days = days_from_civil(year, month, day)
    if civil_from_days(days) != (year, month, day):
        return None
    local_s = days * 86_400 + hour * 3600 + minute * 60 + second
    return (local_s - offset_min * 60) * 1000


def days_from_civil(year, month, day):
    """Days since 1970-01-01 of a civil date, Howard Hinnant's algorithm, as the crate's files.rs
    counts them: a date the calendar lacks counts on into another, which tells it apart."""
    year = year - 1 if month <= 2 else year
    era = year // 400
    year_of_era = year % 400
    month_from_march = month - 3 if month > 2 else month + 9
    day_of_year = (153 * month_from_march + 2) // 5 + day - 1
    day_of_era = year_of_era * 365 + year_of_era // 4 - year_of_era // 100 + day_of_year
    return era * 146_097 + day_of_era - 719_468


def civil_from_days(days):
    """The civil date (year, month, day) of days since 1970-01-01, the inverse of
    [`days_from_civil`]."""
    shifted = days + 719_468
    era = shifted // 146_097
    day_of_era = shifted % 146_097
    year_of_era = (day_of_era - day_of_era // 1_460 + day_of_era // 36_524 - day_of_era // 146_096) // 365
    day_of_year = day_of_era - (365 * year_of_era + year_of_era // 4 - year_of_era // 100)
    month_from_march = (5 * day_of_year + 2) // 153
    day = day_of_year - (153 * month_from_march + 2) // 5 + 1
    month = month_from_march + 3 if month_from_march < 10 else month_from_march - 9
    year = year_of_era + era * 400 + (1 if month <= 2 else 0)
    return year, month, day


def duration_seconds(config):
    """**How long the run took**, in s: config.json's `finished` less its `started`, as the crate's
    `results::duration_s` reads them; None when either is missing or is no such moment."""
    started = unix_ms_from_iso_8601(config.get("started"))
    finished = unix_ms_from_iso_8601(config.get("finished"))
    if started is None or finished is None:
        return None
    return (finished - started) / 1000.0


def as_single(value):
    """**A double narrowed to the nearest single**, as Rust's `as f32` narrows it: past a single's
    range an infinity, never an error."""
    with numpy.errstate(over="ignore"):
        return float(numpy.float32(value))


def planned_dwells(config):
    """**The dwells the sweep in config.json plans** (the crate's `results::planned_dwells`, by
    `points::legs`, as `Plan::dwells` counts them): each leg's points from the five numbers, each
    narrowed to a single first, times the sweeps; a down offset that is not a number is the down
    step. None when the sweep cannot be read: a number missing, the sweeps not a whole number from
    0, or a leg past the 60 points the check allows. As many as a `u32` holds at most."""
    sweep = member_object(config, "sweep")
    numbers = [json_number(sweep.get(name)) for name in ("start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm")]
    sweeps = json_number(sweep.get("sweeps"))
    if any(number is None for number in numbers) or sweeps is None:
        return None
    if not sweeps.is_integer() or sweeps < 0 or sweeps > LARGEST_U32:
        return None
    start, top, step_up, step_down = (as_single(number) for number in numbers)
    offset = json_number(sweep.get("down_offset_rpm"))
    offset = step_down if offset is None else as_single(offset)
    # The up leg: the points below the top, the start and a step higher each time, then the top.
    below_top = 0
    while start + below_top * step_up < top:
        below_top += 1
        if below_top + 1 > MOST_POINTS_IN_A_LEG:
            return None
    # The down leg: the top less the offset, then a step lower each time, at or above the start.
    first = top - offset
    down = 0
    while first - down * step_down >= start:
        down += 1
        if down > MOST_POINTS_IN_A_LEG:
            return None
    return min((below_top + 1 + down) * int(sweeps), LARGEST_U32)


def line_field(line, key):
    """**A field's value in a line**, line for line the crate's `record::field`: the words after the
    line's name, up to a `text=` or a `description=`, which take the rest of the line; None for a
    line without the field."""
    for word in line.split(" ")[1:]:
        if word.startswith("text=") or word.startswith("description="):
            return None
        name, equals, value = word.partition("=")
        if equals and name == key:
            return value
    return None


# --- the board's own reading of its files, for the reference (the crate's results.rs and json.rs) -----


def board_lines(data):
    """**A CSV file's lines as the board's report reads them** (the crate's `results::Lines`):
    (number, text) for each whole line, `number` its place among the file's lines from 0, the
    header's; a line ends at LF, a CR before the LF dropped; a last line without its LF, which a
    reset cut, left out; a line longer than [`RESULTS_LONGEST_ROW`] bytes, its CR counted, passed
    over; bytes that are not UTF-8 read with the replacement character."""
    lines = []
    pieces = data.split(b"\n")
    # The last piece follows the last LF: empty for a file that ends with one, else a cut line.
    for number, raw in enumerate(pieces[:-1]):
        if len(raw) > RESULTS_LONGEST_ROW:
            continue
        if raw.endswith(b"\r"):
            raw = raw[:-1]
        lines.append((number, raw.decode("utf-8", errors="replace")))
    return lines


def board_cells(line):
    """**A line's cells as the board's report reads them**, line for line the crate's
    `points_csv::Cells`: a cell that begins with `"` runs to the next lone `"`, a doubled one
    standing for one quote, then anything up to the comma, as Python's lenient reader keeps it; any
    other cell runs to the comma. (cells, readable): `readable` False when a quoted cell runs past
    the line's end, `cells` then those read before it. One line alone: a quote never carries a cell
    on to the next line, as Python's csv would carry it."""
    cells = []
    rest = line
    while True:
        if not rest.startswith('"'):
            comma = rest.find(",")
            if comma < 0:
                cells.append(rest)
                return cells, True
            cells.append(rest[:comma])
            rest = rest[comma + 1:]
            continue
        cell = []
        quoted = True
        place = 1
        ended = False
        while place < len(rest):
            character = rest[place]
            if character == '"' and quoted:
                if rest[place + 1:place + 2] == '"':
                    cell.append('"')
                    place += 2
                    continue
                quoted = False
            elif character == "," and not quoted:
                ended = True
                break
            else:
                cell.append(character)
            place += 1
        if ended:
            cells.append("".join(cell))
            rest = rest[place + 1:]
            continue
        if quoted:
            return cells, False
        cells.append("".join(cell))
        return cells, True


def board_table(experiment, name):
    """**A CSV file read as the board's report reads it**: (header, rows), the header's names
    trimmed, from its first line [`board_lines`] gives, and each later line that is not blank and
    reads ([`board_cells`]) as (number, row), the row a dict by the header's names, the later of a
    name given twice, a cell the row lacks empty. None for a file that is not there, cannot be read
    or has no whole line."""
    if name not in experiment.names:
        return None
    try:
        data = experiment.files.read(name)
    except OSError:
        return None
    lines = board_lines(data)
    if not lines:
        return None
    header = [cell.strip() for cell in board_cells(lines[0][1])[0]]
    rows = []
    for number, line in lines[1:]:
        cells, readable = board_cells(line)
        # Blank: every cell read, and none holding more than white space, as `,,,` or nothing.
        if readable and not any(cell.strip() for cell in cells):
            continue
        if not readable:
            continue
        row = {}
        for place, column in enumerate(header):
            row[column] = cells[place] if place < len(cells) else ""
        rows.append((number, row))
    return header, rows


def board_points_rows(experiment):
    """**points.csv's rows as the board's report reads them** ([`board_table`]), each a
    [`PointsRow`] by the board's rules: the rows its report is made from, which may not be the
    analyzer's own -- a line past the board's longest, or a quote run past a line's end, is the
    board's to pass over, and a cell's number is Rust's."""
    table = board_table(experiment, "points.csv")
    if table is None:
        return []
    header, rows = table
    return [PointsRow(number, row, header, board_rules=True) for number, row in rows]


def board_number(text):
    """**A cell's number as the board's report reads it** (the crate's `points_csv::number`): the
    cell trimmed of [`BOARD_WHITE_SPACE`] alone, then None for an empty cell, `-`, a text Rust's
    `f64` does not read ([`BOARD_FINITE_NUMBER`]), and an infinity or a NaN."""
    if text is None:
        return None
    text = str(text).strip(BOARD_WHITE_SPACE)
    if text == "" or text == "-" or not BOARD_FINITE_NUMBER.fullmatch(text):
        return None
    value = float(text)
    return value if math.isfinite(value) else None


def board_whole_number(text):
    """**A cell's whole number as the board's report reads it**: a number with no fraction
    ([`board_number`]), as an int."""
    value = board_number(text)
    if value is None or not value.is_integer():
        return None
    return int(value)


def board_whole_i64(text):
    """**A window's microseconds as the board's report reads them** (the crate's
    `points_csv::whole_i64`): the cell's integer, every digit, when it fits an `i64`; else a number
    with no fraction below 2⁶³ in size."""
    if text is None:
        return None
    trimmed = str(text).strip(BOARD_WHITE_SPACE)
    if BOARD_INTEGER.fullmatch(trimmed) and -2 ** 63 <= int(trimmed) < 2 ** 63:
        return int(trimmed)
    value = board_number(trimmed)
    if value is None or not value.is_integer() or abs(value) >= 2.0 ** 63:
        return None
    return int(value)


class JsonPairs(list):
    """**An object as json reads it for [`board_config`]**: its (name, value) pairs in the file's
    order, a name given twice there twice, as the board's reader counts its values."""


def board_config(experiment):
    """**config.json as the board's report reads it**, so that the reference copies what the board
    copies: config.json alone, never config.json.new; at most [`CONFIG_LARGEST_BYTES`]; UTF-8;
    strict JSON, NaN and the infinities refused; one object; at most [`CONFIG_MOST_VALUES`] values,
    every value counted, an object's and a list's own and a name given twice among them, and
    [`CONFIG_DEEPEST`] levels, one for each object or list; and no half of a surrogate pair, which
    the board refuses. A name given twice keeps its last value, as the board's reader keeps it. {}
    for a file the board cannot read, every member of results.json's experiment then null, as the
    board writes them, with its note."""
    if "config.json" not in experiment.names:
        return {}
    try:
        data = experiment.files.read("config.json")
    except OSError:
        return {}
    if len(data) > CONFIG_LARGEST_BYTES:
        return {}
    try:
        tree = json.loads(data.decode("utf-8"), object_pairs_hook=JsonPairs, parse_constant=refuse_constant,
                          parse_int=board_integer)
    except (ValueError, RecursionError):
        # A UnicodeDecodeError is a ValueError, as json's own JSONDecodeError is.
        return {}
    if not isinstance(tree, JsonPairs):
        return {}
    # Every value counted and every level measured, a list of (value, depth) still to look at
    # rather than a call for each, so that no nesting deepens Python's own stack.
    values = 0
    pending = [(tree, 0)]
    while pending:
        value, depth = pending.pop()
        values += 1
        if values > CONFIG_MOST_VALUES:
            return {}
        if isinstance(value, JsonPairs):
            if depth + 1 > CONFIG_DEEPEST:
                return {}
            for name, item in value:
                if has_surrogate(name):
                    return {}
                pending.append((item, depth + 1))
        elif isinstance(value, list):
            if depth + 1 > CONFIG_DEEPEST:
                return {}
            for item in value:
                pending.append((item, depth + 1))
        elif isinstance(value, str) and has_surrogate(value):
            return {}
    # The members the report keeps, at most so many values of them, a name given twice each time.
    if sum(values_in(item) for name, item in tree if name in RESULTS_FACT_MEMBERS) > RESULTS_FACTS_MOST_VALUES:
        return {}
    return as_dicts(tree)


def board_integer(text):
    """**An integer's text as the board reads it**: int(), or past the digits Python's int() takes,
    the double its text reads as, an infinity past a double's range, as Rust reads it; json would
    refuse the whole file."""
    try:
        return int(text)
    except ValueError:
        return float(text)


def values_in(value):
    """**The values a JSON value holds**, itself among them, as the board's reader counts them: an
    object's and a list's own, and each inside, a name given twice each time ([`JsonPairs`])."""
    count = 0
    pending = [value]
    while pending:
        value = pending.pop()
        count += 1
        if isinstance(value, JsonPairs):
            pending.extend(item for _, item in value)
        elif isinstance(value, list):
            pending.extend(value)
    return count


def has_surrogate(text):
    """Whether a text holds half of a surrogate pair, which json reads from a lone `\\ud83d` and the
    board's reader refuses: a whole pair json reads as one character beyond the first 65,536."""
    for character in text:
        if 0xD800 <= ord(character) <= 0xDFFF:
            return True
    return False


def as_dicts(value):
    """**[`JsonPairs`] made dicts**, inside lists too: a name given twice its last value in its
    first place, as the board's reader keeps it, which dict() of the pairs does."""
    if isinstance(value, JsonPairs):
        return {name: as_dicts(item) for name, item in dict(value).items()}
    if isinstance(value, list):
        return [as_dicts(item) for item in value]
    return value


def event_codes(experiment, before=None):
    """**The stops' reasons and the warnings' codes, counted** (the crate's `results::event_code`
    and `Codes`): from events.csv's rows of kind `stop` and `warning` as the board reads them
    ([`board_table`]), a stop's `reason=` and a warning's `code=`, `-` for a line with none; each
    list in the order its codes first came, at most 64 codes of at most 64 bytes, a further one left
    out. With `before`, the rows before events.csv's line of that number alone, as a run's end read
    the file before it added its report's rows. (stops, warnings), each a list of [code, count];
    (None, None) when events.csv is not there, cannot be read, or has no `kind` and `text` to read."""
    table = board_table(experiment, "events.csv")
    if table is None:
        return None, None
    header, rows = table
    if "kind" not in header or "text" not in header:
        return None, None
    lists = {"stop": [], "warning": []}
    for number, row in rows:
        if before is not None and number >= before:
            break
        kind = (row.get("kind") or "").strip()
        if kind not in lists:
            continue
        code = line_field(row.get("text") or "", "reason" if kind == "stop" else "code")
        code = RESULTS_NO_CODE if code is None else code
        kept = lists[kind]
        for entry in kept:
            if entry[0] == code:
                entry[1] += 1
                break
        else:
            if len(code.encode("utf-8")) <= RESULTS_CODE_LONGEST and len(kept) < RESULTS_LISTED_MOST:
                kept.append([code, 1])
    return lists["stop"], lists["warning"]


def folder_bytes(experiment):
    """**The bytes of the experiment's files that count in `card_bytes`**: every file under its
    folder, its subfolders' too -- a pack's members under its prefix -- but the report's own at its
    top, results.json and its `.new`."""
    total = 0
    for name in experiment.names:
        if name in REPORT_FILES:
            continue
        total += experiment.files.size(name)
    return total


def appended_after_report(experiment):
    """**What events.csv may have gained after the board read it for its report**: a run's end
    writes its report, then its `event kind=report` and any line said while it wrote -- a warning
    among them -- reach events.csv, as its last rows, after the report counted the folder and read
    the file's stops and warnings. For the last `results.json written` event of this experiment's:
    each run of events.csv's last rows that ends with that event's row or after it and holds only
    rows from the report's writing on -- its event's time less its duration and a second -- as
    (the number of its first line, its bytes), the file's lines numbered from 0, the header's, as
    [`board_lines`] numbers them. An empty list when events.csv holds no such event, as when no
    run's end wrote one; a report made again by `report id=` read the files as they are."""
    if "events.csv" not in experiment.names:
        return []
    try:
        data = experiment.files.read("events.csv")
    except OSError:
        return []
    starts = []
    times = []
    report_line = None
    offset = 0
    lines = data.split(b"\n")
    for number, raw in enumerate(lines):
        if number == len(lines) - 1:
            break
        starts.append(offset)
        offset += len(raw) + 1
        text = raw.decode("utf-8", errors="replace")
        try:
            cells = next(csv.reader([text]))
        except (csv.Error, StopIteration):
            cells = []
        times.append(whole_number(cells[0]) if cells else None)
        if number == 0 or len(cells) < 4 or cells[2].strip() != "event":
            continue
        said = cells[3]
        if line_field(said, "kind") != "report" or " text=" not in said:
            continue
        if said.split(" text=", 1)[1].startswith(f"{experiment.id}: results.json written"):
            report_line = number
    if report_line is None or times[report_line] is None:
        return []
    said = next(csv.reader([lines[report_line].decode("utf-8", errors="replace")]))[3]
    took = re.search(r", in (\d+) ms(;|$)", said)
    took_us = int(took.group(1)) * 1000 if took else 0
    since_us = times[report_line] - took_us - REPORT_EVENT_SLACK_US
    first = report_line
    while first - 1 >= 1 and times[first - 1] is not None and times[first - 1] >= since_us:
        first -= 1
    return [(number, len(data) - starts[number]) for number in range(first, report_line + 1)]


def results_dwell_rows(rows):
    """**results.json's dwell rows** (the crate's `dwell_row`): every `dwell` row of points.csv as
    the board reads the file ([`board_points_rows`]), in file order, its keys as the board reads
    them, its numbers as points.csv printed them, its g/W worked out from them, its flags as
    printed."""
    dwells = []
    for row in rows:
        if row.kind != "dwell":
            continue
        dwells.append([value for _, value in dwell_values(row)])
    return dwells


def dwell_values(row):
    """A dwell row's values in [`DWELL_COLUMNS`]' order, each with its column's name."""
    sweep = as_u32(row.sweep)
    attempt = as_u32(whole_number(row.row.get("attempt")))
    if attempt is None:
        attempt = 1 if sweep is not None else None
    values = {"sweep": sweep, "attempt": attempt, "leg": row.leg if row.leg in ("up", "down") else None,
              "index": as_u32(row.index), "target_rpm": row.target_rpm}
    for name in ("rpm", "thrust_g", "power_w", "power_less_idle_w", "current_a", "sound_top_dba", "sound_plane_dba",
                 "sound_bottom_dba"):
        values[name] = row.board.get(name)
    values["grams_per_watt"] = ratio_of(values["thrust_g"], values["power_less_idle_w"])
    values["flags"] = row.row.get("flags", "")
    return [(name, values[name]) for name in DWELL_COLUMNS]


def results_summary(experiment, config, rows):
    """**results.json's summary, worked out again** from points.csv as printed, config.json,
    events.csv and the folder's files, each read as the board reads it -- `config` is
    [`board_config`]'s, `rows` [`board_points_rows`]'s: the counts, the ranges over the dwells not
    aborted, the best g/W of the settled ones, the room from the two silences, the stops and the
    warnings."""
    counts = {"planned": planned_dwells(config), "recorded": 0, "settled": 0, "unsettled": 0, "aborted": 0}
    flags = {flag: 0 for flag in RESULTS_COUNTED_FLAGS}
    flags["other"] = 0
    ranges = {quantity: {"min": None, "max": None, "dwells": 0} for quantity in RESULTS_RANGED}
    best = None
    for row in rows:
        if row.kind != "dwell":
            continue
        counts["recorded"] += 1
        unsettled = "unsettled" in row.flags
        aborted = "aborted" in row.flags
        counts["unsettled"] += 1 if unsettled else 0
        counts["aborted"] += 1 if aborted else 0
        counts["settled"] += 1 if not unsettled and not aborted else 0
        for flag in RESULTS_COUNTED_FLAGS:
            if flag in row.flags:
                flags[flag] += 1
        if any(word not in RESULTS_COUNTED_FLAGS for word in row.flags):
            flags["other"] += 1
        if not aborted:
            for quantity, span in ranges.items():
                value = row.board.get(quantity)
                if value is None:
                    continue
                span["min"] = value if span["min"] is None or value < span["min"] else span["min"]
                span["max"] = value if span["max"] is None or value > span["max"] else span["max"]
                span["dwells"] += 1
        if unsettled or aborted:
            continue
        values = dict(dwell_values(row))
        ratio = values["grams_per_watt"]
        if ratio is not None and (best is None or ratio > best["grams_per_watt"]):
            best = {"grams_per_watt": ratio, "sweep": values["sweep"], "attempt": values["attempt"],
                    "leg": values["leg"], "index": values["index"], "rpm": values["rpm"],
                    "thrust_g": values["thrust_g"], "power_less_idle_w": values["power_less_idle_w"]}
    before, after = silence_rows(experiment, rows)
    room = {}
    for position in POSITIONS:
        quantity = f"sound_{position}_dba"
        before_db = before.board.get(quantity) if before is not None else None
        after_db = after.board.get(quantity) if after is not None else None
        changed = None
        if before_db is not None and after_db is not None:
            # Strictly more: exactly 3 dB is not a change, as the crate's ROOM_CHANGE_DB.
            changed = abs(after_db - before_db) > ROOM_CHANGE_DB
        room[position] = {"before_dba": before_db, "after_dba": after_db,
                          "floor_dba": energy_mean_db([before_db, after_db]), "changed": changed}
    stops, warnings = event_codes(experiment)
    return {"duration_s": duration_seconds(config), "points": counts, "flags": flags,
            "card_bytes": folder_bytes(experiment), "ranges": ranges, "best_grams_per_watt": best, "room": room,
            "stops": stops, "warnings": warnings}


def expected_results(experiment):
    """**The whole results.json the board must write** (protocol.md, "The report"), worked out
    again by the analyzer from the experiment's points.csv as printed, its config.json, its
    events.csv and its files' sizes, each read by the board's own rules -- config.json by
    [`board_config`], the CSV files by [`board_table`] -- and not as the analyzer reads them for
    its own analysis: the format's executable reference. Every member but the board's own, `made`,
    `made_by` and `notes`, in the format's order; numbers as floats, the printing being the board's,
    whole ones as ints, and None for none. `stops` and `warnings` are lists of [code, count] in the
    order the codes first came, as the board's objects keep them; they and `card_bytes` are the
    files as they are now, which the check widens by what a run's end may have added to events.csv
    after its report ([`appended_after_report`])."""
    config = board_config(experiment)
    rows = board_points_rows(experiment)
    return {
        "format": RESULTS_FORMAT,
        "experiment": results_experiment(config),
        "summary": results_summary(experiment, config, rows),
        "dwells": {"columns": list(DWELL_COLUMNS), "rows": results_dwell_rows(rows)},
    }


# --- the board's report checked: results.json against expected_results ----------------------------------


def is_json_number(value):
    """Whether a value read from results.json is a number: an integer, or a decimal as printed
    (results.json is read with its decimals kept as `Decimal`s); a boolean is none."""
    return isinstance(value, (int, decimal.Decimal)) and not isinstance(value, bool)


def printed_half_unit(printed):
    """**Half a unit in the sixth significant digit of a number as results.json printed it**, its
    worked-out numbers having six significant digits as points.csv's means do: 4.37091 → 0.000005,
    26059.4 → 0.05, 104125 → 0.5; a printed 0, which six significant digits make 0.00000, 0.000005.
    `Decimal.adjusted()` is the power of ten of the first significant digit, read from the printed
    text itself, so a number's own rounding never moves it."""
    exact = printed if isinstance(printed, decimal.Decimal) else decimal.Decimal(printed)
    if exact == 0:
        return PRINTED_ZERO_HALF_UNIT
    return 0.5 * 10.0 ** (exact.adjusted() - 5)


def as_double(printed):
    """**A number of results.json as a double**, None past a double's range: through `Decimal`,
    which takes an integer of any length, where float() of a long one would raise."""
    value = float(decimal.Decimal(printed))
    return value if math.isfinite(value) else None


def number_agrees(printed, reference):
    """A printed number within its half unit of the analyzer's, × (1 + 1e-9) + 1e-12 for the
    comparison's own binary arithmetic and the sums' last bits. A number past a double's range
    agrees with none, and has no half unit: (False, None)."""
    value = as_double(printed)
    if value is None:
        return False, None
    allowed = printed_half_unit(printed) * (1.0 + 1e-9) + 1e-12
    return abs(value - reference) <= allowed, allowed


def results_agree(member, board, reference):
    """**How the check compares one member** of results.json with the analyzer's: a whole number
    (an int of the reference's) equal; a number worked out ([`WORKED_OUT_MEMBERS`]) within half a
    unit in the sixth significant digit results.json printed, whatever its token; any other number,
    copied from points.csv or config.json, the very double; words, booleans and nulls equal; an
    object's members each on its own ([`ResultsComparison.members`]), never here. Returns (verdict,
    difference, allowed, reason)."""
    if reference is None:
        if board is None:
            return "agrees", None, None, ""
        return "disagrees", None, None, "results.json has a value where the analyzer has none"
    if board is None:
        return "disagrees", None, None, "results.json has none where the analyzer has a value"
    if isinstance(reference, bool):
        if board is reference:
            return "agrees", None, None, ""
        return "disagrees", None, None, "not the same"
    if isinstance(reference, str):
        if board == reference:
            return "agrees", None, None, ""
        return "disagrees", None, None, "not the same word"
    if isinstance(reference, (int, float)):
        if not is_json_number(board):
            return "disagrees", None, None, "results.json has no number here"
        value = as_double(board)
        if value is None:
            return "disagrees", None, None, "results.json's number is beyond a double's range"
        difference = value - float(reference)
        if isinstance(reference, int):
            agrees, allowed = decimal.Decimal(board) == reference, 0.0
        elif member in WORKED_OUT_MEMBERS:
            agrees, allowed = number_agrees(board, float(reference))
        else:
            agrees, allowed = value == reference, 0.0
        return ("agrees" if agrees else "disagrees"), difference, allowed, ""
    return "disagrees", None, None, "not a value the format has here"


def label_number(value):
    """A key read from either side, for matching and naming: an integral number as an int, any
    other number as a float, anything else as it is; a number of results.json past a double's
    range as its text, which no key of the reference's is."""
    if is_json_number(value):
        number_value = as_double(value)
        if number_value is None:
            return str(value)
    elif isinstance(value, float) and math.isfinite(value):
        number_value = value
    else:
        return value
    return int(number_value) if number_value.is_integer() else number_value


def key_member(value):
    """**One key cell of a row, for matching** ([`keyed_rows`]): a number by [`label_number`], so
    that 3000 and 3.00000e3 are one key; a boolean apart from every number, as a boolean is never a
    whole number, though Python counts True equal to 1 and hashes it alike; a list or an object by
    its text, as neither can key a dict and no key of the reference's is one."""
    if isinstance(value, bool):
        return ("boolean", value)
    if isinstance(value, (list, dict)):
        return ("JSON", repr(value))
    return label_number(value)


class ResultsComparison:
    """**One results.json held to the analyzer's reference**: its comparisons, one check.csv row
    each, made as the parts are walked. `where` is "results.json: <part>, <row>"; the `points_csv`
    column holds results.json's value, `recomputed` the analyzer's."""

    def __init__(self, experiment):
        self.experiment = experiment
        self.entries = []

    def add(self, part, row, member, board, reference, verdict=None, reason=None):
        """One comparison: by [`results_agree`], or with `verdict` and `reason` given. Every member
        is worked out again from the files, so each comparison agrees or disagrees: none is left
        unchecked."""
        where = f"results.json: {part}" + (f", {row}" if row else "")
        entry = {"experiment": self.experiment.id, "where": where, "row": None, "quantity": member, "points_csv": board,
                 "recomputed": reference, "difference": None, "allowed": None, "verdict": "agrees", "reason": "",
                 "by_design": False}
        if verdict is not None:
            entry.update({"verdict": verdict, "reason": reason or ""})
        else:
            # The rule is the member's own name: "grams_per_watt" in "best_grams_per_watt.grams_per_watt".
            found, difference, allowed, words = results_agree(member.rsplit(".", 1)[-1], board, reference)
            entry.update({"verdict": found, "difference": difference, "allowed": allowed, "reason": words})
        self.entries.append(entry)

    def order(self, part, board, names):
        """**An object's members in the format's order**: one comparison, of the order of the
        format's `names` that results.json holds with the format's own. A member missing, and one
        the format does not have, are each named apart, by the caller."""
        held = [name for name in board if name in names]
        expected = [name for name in names if name in board]
        if held == expected:
            self.add(part, None, "members (order)", held, expected, "agrees")
        else:
            self.add(part, None, "members", held, expected, "disagrees",
                     "results.json's members are not in the format's order")

    def members(self, part, board, reference, prefix="", strict=False):
        """**An object's members**, each compared; an object inside one member by member, named
        `outer.inner`. A member results.json lacks is named; with `strict`, so is one it has beyond
        them, the format's summary having no member of its own, where `experiment` may carry more.
        An object printed as null, as a baseline's propeller may be, has each of its members null."""
        if board is None:
            for name, expected in reference.items():
                if isinstance(expected, dict):
                    self.members(part, None, expected, f"{prefix}{name}.", strict)
                else:
                    self.add(part, None, prefix + name, None, expected)
            return
        if not isinstance(board, dict):
            self.add(part, None, prefix.rstrip(".") or part, board, None, "disagrees", "results.json has no such object")
            return
        for name, expected in reference.items():
            if isinstance(expected, dict) and name in board:
                self.members(part, board[name], expected, f"{prefix}{name}.", strict)
            elif name not in board:
                self.add(part, None, prefix + name, None, expected, "disagrees", "results.json lacks this member")
            else:
                self.add(part, None, prefix + name, board[name], expected)
        if strict:
            for name in board:
                if name not in reference:
                    self.add(part, None, prefix + name, board[name], None, "disagrees",
                             "a member the format does not have")

    def codes(self, part, member, board, reference):
        """**A summary's stops or warnings**: an object of each code's count, in the order the codes
        first came, against the reference's list of [code, count]; null against none. Each count is
        a comparison of its own, the order one more, and a code on one side only is named."""
        if reference is None or board is None or not isinstance(board, dict):
            if reference is None and board is None:
                self.add(part, None, member, None, None)
            elif reference is None:
                self.add(part, None, member, board, None, "disagrees", "results.json has codes where events.csv has none")
            elif board is None:
                self.add(part, None, member, None, dict(reference), "disagrees",
                         "results.json has none where events.csv has codes")
            else:
                self.add(part, None, member, board, dict(reference), "disagrees", "results.json has no such object")
            return
        expected = dict(reference)
        for code, count in reference:
            if code in board:
                self.add(part, None, f"{member}.{code}", board[code], count)
            else:
                self.add(part, None, f"{member}.{code}", None, count, "disagrees",
                         "in events.csv, not in results.json")
        for code in board:
            if code not in expected:
                self.add(part, None, f"{member}.{code}", board[code], None, "disagrees",
                         "in results.json, not in events.csv")
        order = [code for code in board if code in expected]
        if order != [code for code, _ in reference if code in board]:
            self.add(part, None, member, list(board), [code for code, _ in reference], "disagrees",
                     "its codes are not in the order they first came in events.csv")
        else:
            self.add(part, None, f"{member} (order)", list(board), [code for code, _ in reference], "agrees")

    def columns(self, part, board_columns, columns):
        """A table's columns, named once when they are not the format's."""
        if board_columns != list(columns):
            self.add(part, None, "columns", board_columns, list(columns), "disagrees",
                     "results.json's columns are not the format's")

    def rows(self, part, board_columns, board_rows, reference_rows, columns, keys, label, table="rows"):
        """**A table's rows matched by their keys** and, among rows with the same keys, by their
        order: each other column compared, a row on one side only named, and the rows both sides
        hold in the format's order -- the reference's, the file's -- or the first pair out of it
        named. `board_columns` are results.json's own (checked apart, by [`columns`]): the rows are
        read by the names it gives. Each row is an array of the table's columns: a row of another
        shape is named. `label(row)` names a row by its members; `table` names the table when
        results.json has none."""
        if not isinstance(board_rows, list):
            self.add(part, None, table, board_rows, None, "disagrees", "results.json has no such table")
            return
        # Column names are words: anything else names no column, and every array row is then named.
        names = board_columns if isinstance(board_columns, list) and all(isinstance(name, str)
                                                                         for name in board_columns) else []
        board = []
        for cells in board_rows:
            if isinstance(cells, list) and len(cells) == len(names):
                board.append(dict(zip(names, cells)))
            else:
                self.add(part, None, "row", cells, None, "disagrees",
                         f"a row that is not {len(names)} cells, as the table's columns are")
        reference = [dict(zip(columns, cells)) for cells in reference_rows]
        board_keyed = keyed_rows(board, keys)
        reference_keyed = keyed_rows(reference, keys)
        # The rows on both sides in the reference's order, a row on one side only left to the
        # naming below: each pair of neighbours in results.json in that order, so that the first
        # pair out of it is the one named.
        shared = [key for key in reference_keyed if key in board_keyed]
        place = {key: position for position, key in enumerate(shared)}
        matched = [key for key in board_keyed if key in place]
        for first, second in zip(matched, matched[1:]):
            if place[first] < place[second]:
                continue
            self.add(part, None, table, None, None, "disagrees",
                     f"its rows are not in the format's order: {label(board_keyed[first])} comes before "
                     f"{label(board_keyed[second])}")
            break
        for key, expected in reference_keyed.items():
            found = board_keyed.get(key)
            if found is None:
                self.add(part, label(expected), "row", None, [expected[name] for name in columns], "disagrees",
                         "in the analyzer's reference, not in results.json")
                continue
            for name in columns:
                if name in keys or name not in names:
                    continue
                self.add(part, label(expected), name, found.get(name), expected[name])
        for key, found in board_keyed.items():
            if key not in reference_keyed:
                self.add(part, label(found), "row", [found.get(name) for name in names], None, "disagrees",
                         "in results.json, not in the analyzer's reference")


def keyed_rows(rows, keys):
    """**Rows by their keys and occurrence**: (the keys' values..., 1) for the first row with those
    keys, 2 for the second, so that a row repeated on both sides matches its own repetition; each
    value by [`key_member`]. The dict keeps the rows' order, so the matched ones can be held to it."""
    counted = {}
    found = {}
    for row in rows:
        key = tuple(key_member(row.get(name)) for name in keys)
        counted[key] = counted.get(key, 0) + 1
        found[key + (counted[key],)] = row
    return found


def results_row_label(row):
    """**A row of results.json named as its window is**: "sweep 1, up leg, point 2 (4000 RPM)"; each
    member as either side holds it, a number read as one and anything else left out of the
    arithmetic `window_label` does."""
    target = label_number(row.get("target_rpm"))
    attempt = label_number(row.get("attempt"))
    return window_label("dwell", row.get("sweep"), attempt if isinstance(attempt, int) else None, row.get("leg"),
                        row.get("index"), target if isinstance(target, (int, float)) else None)


def refuse_constant(name):
    """json's hook for NaN and the infinities, which no JSON file may hold: refused."""
    raise ValueError(f"{name} is not a JSON number")


def codes_equal(board, reference):
    """**Whether results.json's stops or warnings are the reference's**: the same codes, in the same
    order, with the same counts; null against none. `reference` is a list of [code, count]."""
    if reference is None or board is None:
        return reference is None and board is None
    if not isinstance(board, dict) or list(board) != [code for code, _ in reference]:
        return False
    for code, count in reference:
        value = board[code]
        if not is_json_number(value) or decimal.Decimal(value) != count:
            return False
    return True


def check_results(experiment):
    """**The check of the board's report** (protocol.md, "The report"), when the folder holds
    results.json: the file read, an earlier firmware's format 1 a note, another format refused with
    a sentence, and every member compared with [`expected_results`] by [`results_agree`], the dwells
    row by row by their keys ([`ResultsComparison`]): counts, words and copied numbers equal,
    worked-out numbers within half a unit in the sixth significant digit printed; the document's
    members and the summary's by name, in the format's order, the values of `made`, `made_by` and
    `notes`, the board's own, not compared. `card_bytes`, and the stops and the warnings, agree with
    the files as they are, or as they were before a run's end added its report's rows to events.csv
    ([`appended_after_report`]).

    Returns None without results.json, or with one of format 1, which the experiment's notes say;
    else a dict: `verdict` (passed, failed, or not run when nothing could be compared), `compared`,
    `disagreements`, `comparisons` (check.csv's rows), `refused` (the sentence, for a file that
    could not be compared at all) and `refused_part`: "file" for one that could not be read as
    JSON, a problem with the folder that the problems already name, "format" for another format."""
    if RESULTS_JSON not in experiment.names:
        return None
    outcome = {"verdict": "not run", "compared": 0, "disagreements": [], "comparisons": [], "refused": None,
               "refused_part": None}
    try:
        text = experiment.files.read(RESULTS_JSON).decode("utf-8")
        # Decimals kept as printed, `Decimal("4.37091")`, so that each number's half unit is the one
        # of the digits results.json holds; whole numbers stay ints.
        document = json.loads(text, parse_float=decimal.Decimal, parse_constant=refuse_constant)
    except (OSError, ValueError) as error:
        experiment.problems.append(f"results.json could not be read as JSON: {error}")
        outcome["refused"] = f"results.json could not be read as JSON ({error})"
        outcome["refused_part"] = "file"
        return outcome
    named_format = document.get("format") if isinstance(document, dict) else None
    if named_format == EARLIER_RESULTS_FORMAT:
        experiment.notes.append(f"results.json: made by an earlier firmware: report id={experiment.id} makes it again")
        return None
    if named_format != RESULTS_FORMAT:
        shown_format = f"\"{named_format}\"" if isinstance(named_format, str) else "not named"
        outcome["refused"] = (f"results.json's format is {shown_format}, not \"{RESULTS_FORMAT}\": made by another "
                              "firmware, so not compared")
        outcome["refused_part"] = "format"
        return outcome
    reference = expected_results(experiment)
    check = ResultsComparison(experiment)

    # The document's members, by name and in the format's order: the board's own, `made`,
    # `made_by` and `notes`, must be there, though their values are not compared.
    check.order("document", document, RESULTS_MEMBERS)
    for name in ("made", "made_by", "notes"):
        if name not in document:
            check.add("document", None, name, None, None, "disagrees", "results.json lacks this member")
    for name in document:
        if name not in RESULTS_MEMBERS:
            check.add("document", None, name, document[name], None, "disagrees", "a member the format does not have")
    if "experiment" in document:
        check.members("experiment", document["experiment"], reference["experiment"])
    else:
        check.add("experiment", None, "experiment", None, reference["experiment"], "disagrees",
                  "results.json lacks this member")
    summary = document.get("summary")
    expected = reference["summary"]
    if not isinstance(summary, dict):
        check.add("summary", None, "summary", summary, None, "disagrees", "results.json has no such object")
        summary = {}
    else:
        check.order("summary", summary, RESULTS_SUMMARY_MEMBERS)
    for name in summary:
        if name not in expected:
            check.add("summary", None, name, summary[name], None, "disagrees", "a member the format does not have")
    for name in ("duration_s", "points", "flags", "ranges", "best_grams_per_watt", "room"):
        if name not in summary:
            check.add("summary", None, name, None, expected[name], "disagrees", "results.json lacks this member")
        elif isinstance(expected[name], dict):
            check.members("summary", summary[name], expected[name], f"{name}.", strict=True)
        else:
            check.add("summary", None, name, summary[name], expected[name])
    # What a run's end may have added to events.csv after its report read the files: each
    # candidate run of last rows, (its first line, its bytes).
    appended = appended_after_report(experiment)
    # The folder's bytes: as they are, or less what a run's end added to events.csv after its report.
    board_bytes = summary.get("card_bytes")
    counted = expected["card_bytes"]
    allowed = [counted - added for _, added in appended]
    verdict, difference, _, reason = results_agree("card_bytes", board_bytes, counted)
    if verdict == "disagrees" and is_json_number(board_bytes):
        if decimal.Decimal(board_bytes) in allowed:
            verdict, reason = "agrees", "the folder's bytes before a run's end added its report's rows to events.csv"
        else:
            reason = "neither the folder's bytes nor those before a run's end added its report's rows to events.csv"
    check.add("summary", None, "card_bytes", board_bytes, counted, verdict, reason)
    check.entries[-1]["difference"] = difference
    # The stops and the warnings: events.csv's as it is, or as it was before a run's end added its
    # report's rows -- a warning said while the report was written among them. The codes are held
    # to the count they equal, else to the file as it is, each difference named.
    for place, name in enumerate(("stops", "warnings")):
        if name not in summary:
            check.add("summary", None, name, None, expected[name], "disagrees", "results.json lacks this member")
            continue
        held = expected[name]
        if not codes_equal(summary[name], held):
            for first, _ in appended:
                earlier = event_codes(experiment, before=first)[place]
                if codes_equal(summary[name], earlier):
                    held = earlier
                    break
        check.codes("summary", name, summary[name], held)
    dwells = document.get("dwells") if isinstance(document.get("dwells"), dict) else {}
    check.columns("dwells", dwells.get("columns"), DWELL_COLUMNS)
    check.rows("dwells", dwells.get("columns"), dwells.get("rows"), reference["dwells"]["rows"], DWELL_COLUMNS,
               ("sweep", "attempt", "leg", "index"), results_row_label)

    entries = check.entries
    disagreements = [entry for entry in entries if entry["verdict"] == "disagrees"]
    if disagreements:
        verdict = "failed"
    elif not entries:
        verdict = "not run"
    else:
        verdict = "passed"
    outcome.update({"verdict": verdict, "compared": len(entries), "disagreements": disagreements,
                    "comparisons": entries})
    return outcome


def results_value_words(value):
    """A value of results.json or of the reference in a sentence: a number as `format_number` gives
    it, a list or an object as JSON, none as "none"."""
    if value is None:
        return "none"
    if isinstance(value, decimal.Decimal):
        # As printed when it is past a double's range, which format_number would leave blank.
        double = as_double(value)
        return format_number(double) if double is not None else str(value)
    if is_json_number(value):
        return str(value)
    if isinstance(value, (list, dict)):
        return json.dumps(json_value(value))
    return format_number(value) if isinstance(value, (bool, float)) else str(value)


def results_words(entry):
    """**A comparison of results.json in words**, naming its part, row and member."""
    words = (f"{entry['where']}: {entry['quantity']}: results.json {results_value_words(entry['points_csv'])}, the "
             f"analyzer {results_value_words(entry['recomputed'])}")
    if entry["difference"] is not None:
        words += f" ({format_number(entry['difference'])}; allowed {format_number(entry['allowed'])})"
    if entry["reason"]:
        words += f" ({entry['reason']})"
    return words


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


def results_cell(value):
    """A value of results.json, or of the analyzer's reference, for a CSV cell: a number as
    results.json printed it, a list or an object (a table row, the codes of the stops and the
    warnings) as JSON, else as `cell`."""
    if isinstance(value, decimal.Decimal):
        return str(value)
    if isinstance(value, (list, dict)):
        return json.dumps(json_value(value))
    return cell(value)


def json_value(value):
    """A value for analysis.json: NaN and infinities, which JSON has no words for, as null."""
    if isinstance(value, NotChecked):
        return {"not_checked": value.reason}
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, decimal.Decimal):
        # A number of results.json, kept as printed: as a float, as JSON has no decimals of its own.
        return json_value(float(value))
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
        # The board's report's own verdict: empty when the folder holds no results.json.
        "results_json": (outcome.get("results") or {}).get("verdict"),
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


def levels_on(spectrum, frequencies):
    """**A spectrum's levels at another spectrum's bands**, for loudest_spectra.csv's base column:
    its own where the bands are the same, as two recordings at one rate have; else its powers
    interpolated linearly between its bands, as levels, none (NaN) outside them."""
    if spectrum is None:
        return numpy.full(len(frequencies), numpy.nan)
    # array_equal is False for arrays of different lengths too, as a recording at another rate has.
    if numpy.array_equal(spectrum["frequencies_hz"], frequencies):
        return spectrum["levels_db"]
    power = numpy.interp(frequencies, spectrum["frequencies_hz"], spectrum["power"], left=numpy.nan, right=numpy.nan)
    return spectrum_levels(power, spectrum["offset_db"])


def acoustics_rows(analysis):
    """**tones.csv's and loudest_spectra.csv's rows** (analysis.md, "Acoustics"): each experiment's
    loudest point's tones, a row per tone and microphone, the base's id where a base dwell was
    matched; and its spectra, a row per microphone and band from 20 Hz to 20 kHz, the base's level
    at the same band beside. A band of zeros is an empty cell, never an infinity."""
    tone_rows = []
    spectrum_rows = []
    for experiment, outcome in analysis.experiments:
        point = outcome.get("loudest_point")
        if point is None:
            continue
        base = point["base"]["experiment"] if point["base"] is not None else ""
        for tone in point["tones"]:
            for position, level in tone["levels_db"].items():
                tone_rows.append([experiment.id, base, tone["name"], cell(tone["frequency_hz"]), position, cell(level),
                                  cell(tone["base_frequency_hz"]), cell(tone["base_levels_db"].get(position)),
                                  cell(tone["delta_db"].get(position))])
        for position in POSITIONS:
            spectrum = point["spectra"].get(position)
            if spectrum is None:
                continue
            keep = (spectrum["frequencies_hz"] >= LOWEST_DRAWN_HZ) & (spectrum["frequencies_hz"] <= HIGHEST_DRAWN_HZ)
            frequencies = spectrum["frequencies_hz"][keep]
            levels = spectrum["levels_db"][keep]
            # The base's on all of the spectrum's bands, so that the same bands are taken as they
            # are, then cut to the same 20 Hz to 20 kHz.
            base_levels = levels_on(point["base_spectra"].get(position), spectrum["frequencies_hz"])[keep]
            for frequency_hz, level, base_level in zip(frequencies.tolist(), levels.tolist(), base_levels.tolist()):
                # tolist() gives Python's floats: a numpy float prints as np.float64(...) in repr.
                spectrum_rows.append([experiment.id, position, cell(frequency_hz), cell(level), cell(base_level)])
    return tone_rows, spectrum_rows


def write_csv(path, header, rows):
    """**A CSV table of the analyzer's**, in UTF-8 on every system: without the encoding, Windows
    would write it in its ANSI code page, cp1252, which has no "Δ" and no Cyrillic or Greek letter
    for an experiment's name. Its line ends are the writer's LF, as `newline=""` hands them on
    untouched, whatever the system. What UTF-8 cannot carry is written `?`: a lone surrogate, which
    a byte of a folder's name that is not UTF-8 becomes on Linux, as Python reads such a name; every
    other character keeps its bytes."""
    with open(path, "w", newline="", encoding="utf-8", errors="replace") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(header)
        for row in rows:
            writer.writerow(row)


def write_chart(path, content):
    """**One chart's file** ([`chart_content`]): an SVG's text in UTF-8 with LF line ends on every
    system, as report.md is, what UTF-8 cannot carry written `?`; a PNG's bytes as they are."""
    if isinstance(content, bytes):
        with open(path, "wb") as file:
            file.write(content)
        return
    with open(path, "w", encoding="utf-8", errors="replace", newline="\n") as file:
        file.write(content)


def write_outputs(analysis, folder, chart_format=SVG):
    """**Write the report folder** (doc/analysis.md, "The analyzer"): the CSV tables, analysis.json,
    and report.md with its charts in charts/, each a file of its own in `chart_format`, SVG or PNG.
    Returns (the names of the files written at the folder's top, report.md's first; the charts'
    names in charts/, in the report's order)."""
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
        # results.json's comparisons after points.csv's: `where` begins "results.json:", and the
        # points_csv column holds results.json's value. Another format is a row of its own; a file
        # that could not be read as JSON is already a problem's row above.
        results = outcome.get("results") or {}
        if results.get("refused_part") == "format":
            check_rows.append([experiment.id] + marks + ["results.json: format", "format", "", "", "", "", "not run",
                                                         results["refused"]])
        for entry in results.get("comparisons", []):
            check_rows.append([entry["experiment"]] + marks + [entry["where"], entry["quantity"],
                                                               results_cell(entry["points_csv"]),
                                                               results_cell(entry["recomputed"]), cell(entry["difference"]),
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
    # The loudest point's tones and spectra (analysis.md, "Acoustics"): headers written even when no
    # experiment has a loudest point, so that each file's columns are the same every time.
    tone_rows, spectrum_rows = acoustics_rows(analysis)
    write_csv(os.path.join(folder, "tones.csv"), ["experiment", "base", "tone", "frequency_hz", "position", "level_db",
                                                  "base_frequency_hz", "base_level_db", "delta_db"], tone_rows)
    write_csv(os.path.join(folder, "loudest_spectra.csv"),
              ["experiment", "position", "frequency_hz", "level_db", "base_level_db"], spectrum_rows)
    # analysis.json, the report and an SVG chart in UTF-8, as the tables are, and with
    # `newline="\n"`: a text file opened without it turns each "\n" into "\r\n" on Windows, and the
    # same analysis would be other bytes there. json.dump writes every character past ASCII as an
    # escape, a lone surrogate too; the report and a chart write what UTF-8 cannot carry `?`, as
    # the tables do.
    with open(os.path.join(folder, "analysis.json"), "w", encoding="utf-8", newline="\n") as file:
        json.dump(json_value(analysis_document(analysis, summaries)), file, indent=1)
        file.write("\n")
    # The report and its charts: each chart drawn as the report is made, then written into charts/,
    # made when missing, and report.md last, so that every chart it links is there. A file of
    # charts/ that this run does not write, an earlier run's, is left as it is, and report.md links
    # none of it; the same inputs give the same names, so a run again overwrites its own.
    charts = Charts(chart_format)
    report = report_markdown(analysis, summaries, charts)
    charts_folder = os.path.join(folder, CHARTS_FOLDER)
    os.makedirs(charts_folder, exist_ok=True)
    for name, content in charts.files:
        write_chart(os.path.join(charts_folder, name), content)
    with open(os.path.join(folder, REPORT_FILE), "w", encoding="utf-8", errors="replace", newline="\n") as file:
        file.write(report)
    written = [REPORT_FILE, "points.csv", "experiments.csv", "check.csv", "recordings.csv", "deltas.csv", "tones.csv",
               "loudest_spectra.csv", "analysis.json"]
    return written, [name for name, _ in charts.files]


def loudest_point_document(point):
    """**analysis.json's `loudest_point`**: which dwell, its loads, which microphone made it the
    loudest and each one's levels, its tones, its peaks and the microphone they are of, its base
    dwell and its notes; None without one. The spectra are in loudest_spectra.csv."""
    if point is None:
        return None
    document = {}
    for name in ("sweep", "attempt", "leg", "index", "target_rpm", "rpm", "thrust_g", "power_w", "power_less_idle_w",
                 "grams_per_watt", "position", "levels"):
        document[name] = point[name]
    tones = []
    for tone in point["tones"]:
        tones.append({"name": tone["name"], "frequency_hz": tone["frequency_hz"], "levels_db": tone["levels_db"],
                      "base_frequency_hz": tone["base_frequency_hz"], "base_levels_db": tone["base_levels_db"],
                      "delta_db": tone["delta_db"]})
    document["tones"] = tones
    document["peaks"] = point["peaks"]
    document["peaks_position"] = point["peaks_position"]
    base = point["base"]
    document["base"] = None
    if base is not None:
        document["base"] = {name: base[name] for name in ("experiment", "sweep", "attempt", "leg", "index", "rpm")}
    document["notes"] = point["notes"]
    return document


def noise_map_document(noise):
    """**analysis.json's `noise_map`**: the microphones mapped and the windows, without the matrix."""
    if noise is None:
        return None
    return {"positions": noise["positions"], "windows": len(noise["columns"])}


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
            # Each quantity's settled points with their ranges across the sweeps, from the
            # analyzer's own values; and the check of the board's results.json, None without one.
            "settled": {quantity: [dict(zip(POINT_COLUMNS, row)) for row in settled_table(experiment, quantity)]
                        for quantity, _ in DELTA_QUANTITIES},
            "results_check": outcome.get("results"),
            "head": head_numbers(experiment),
            "kv": kv_fit(experiment),
            "windows": windows,
            "recordings": outcome.get("recordings", []),
            "events": experiment.events,
            "config": experiment.config,
            # The acoustics (analysis.md, "Acoustics"): the loudest point without its spectra, which
            # loudest_spectra.csv holds, and the noise map's shape without its matrix.
            "loudest_point": loudest_point_document(outcome.get("loudest_point")),
            "noise_map": noise_map_document(outcome.get("noise_map")),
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


# --- the report, report.md, in GitHub-flavoured Markdown (doc/analysis.md, "The analyzer") ------------


def one_line(value):
    """**A text from an input on one line**: none as nothing, anything else as Python's str() gives
    it, each control character -- a newline, a carriage return and a tab among them -- and each line
    or paragraph separator a space. A line's end inside would end a table's row, a list's item or a
    heading, and let the input begin a block of its own. Unicode's categories say which they are: Cc
    the control characters, Zl and Zp the two separators."""
    if value is None:
        return ""
    characters = []
    for character in str(value):
        if unicodedata.category(character) in ("Cc", "Zl", "Zp"):
            characters.append(" ")
        else:
            characters.append(character)
    return "".join(characters)


def literal(value, in_table=False):
    """**A text from any input, literal in every Markdown viewer** (doc/analysis.md, "The analyzer"):
    an id, a name, a description, a note, a problem, a file's name, a code, a path, an input, or a
    sentence of the analyzer's that holds one. A code span: inside one, CommonMark reads no markup --
    no heading, list, quote, emphasis, link, image, HTML or entity -- and GitHub, GitLab, VS Code and
    Obsidian make none of their own, as they make a link of an address or an emoji of `:name:` in
    the text around it.

    - The text on one line first ([`one_line`]).
    - The span's fence one backtick longer than the longest run of backticks inside: a run as long
      as the fence would close it.
    - A space inside either end when the text begins or ends with a backtick or a space, which the
      span takes off again: a backtick there would join the fence, and a space be taken off.
    - In a table, each `|` after a backslash: a table splits its rows at every `|`, one inside a
      code span too, and takes the backslash off before the span is read.

    Nothing for an empty text, as for none."""
    text = one_line(value)
    if text == "":
        return ""
    longest = 0
    for run in re.findall("`+", text):
        longest = max(longest, len(run))
    fence = "`" * (longest + 1)
    if in_table:
        text = text.replace("|", "\\|")
    # A text of spaces alone keeps them all: the span takes a space off either end only when
    # something else is inside.
    if text.strip(" ") != "" and (text[0] in "` " or text[-1] in "` "):
        text = " " + text + " "
    return fence + text + fence


def alt_text(value):
    """**A text from an input as an image's description**, which a viewer shows as plain text where
    it cannot show the image: on one line ([`one_line`]), each ASCII punctuation character after a
    backslash, which CommonMark allows before every one of them and reads as the character itself,
    so that nothing in it can end the description or make a link, emphasis, HTML or an entity."""
    characters = []
    for character in one_line(value):
        # string.punctuation: the 32 ASCII punctuation characters, CommonMark's own list.
        if character in string.punctuation:
            characters.append("\\" + character)
        else:
            characters.append(character)
    return "".join(characters)


def heading_anchor(text):
    """**The anchor of a heading of plain text**, the part of a link after its `#`: lower case,
    every ASCII punctuation character but the hyphen and the underscore left out, each space a
    hyphen. GitHub and VS Code's preview make the same of a heading of ASCII letters, digits, `-`,
    `_`, single spaces and punctuation; of others they differ -- a run of spaces, a hyphen at either
    end, a symbol GitHub leaves out and VS Code keeps -- which is why an experiment's id is its
    heading only when it is plain ([`experiment_headings`])."""
    characters = []
    for character in text.lower():
        if character == " ":
            characters.append("-")
        elif character in string.punctuation and character not in "-_":
            continue
        else:
            characters.append(character)
    return "".join(characters)


def experiment_headings(identifiers):
    """**Each experiment's heading, and the anchor the experiments table links it by**
    (doc/analysis.md, "The analyzer"). GitHub and VS Code's preview each make a heading's anchor of
    its text ([`heading_anchor`]) and number a repeated one -- `files`, `files-1`, `files-2` -- in
    ways that agree only on such anchors as these: an experiment's id is its heading, literal, when
    the id is plain ([`PLAIN_ID`]) and its anchor is none of the report's own headings'
    ([`REPORT_HEADINGS`]), none of those numbered, no experiment's before it and no `experiment-<n>`.
    Otherwise its heading is `Experiment <n>`, its place among the experiments, and its section gives
    the id under it. Returns, for each id in order, (the heading's Markdown, its anchor, whether the
    heading is the id)."""
    own = set()
    for heading in REPORT_HEADINGS:
        own.add(heading_anchor(heading))
    taken = set()
    headings = []
    for number, identifier in enumerate(identifiers, start=1):
        anchor = heading_anchor(identifier)
        clashes = anchor in own or anchor in taken
        # An anchor a repeated heading gets, `<its anchor>-<n>`: its part before the number.
        numbered = re.fullmatch(r"(.*)-[0-9]+", anchor)
        if numbered is not None and (numbered.group(1) in own or numbered.group(1) == "experiment"):
            clashes = True
        if PLAIN_ID.fullmatch(identifier) is not None and not clashes:
            taken.add(anchor)
            headings.append((literal(identifier), anchor, True))
        else:
            headings.append((f"Experiment {number}", f"experiment-{number}", False))
    return headings


def table_markdown(name, header, rows, numeric=()):
    """**A pipe table**, GitHub-flavoured Markdown's: the header, a line marking each column's
    alignment, a numeric one's `---:` to the right, then a line a row; each cell already Markdown, a
    text from an input literal and its `|` escaped ([`literal`]). A table of more than 40 rows
    ([`TABLE_ROWS_SHOWN_MOST`]) is folded inside <details>, the report's only HTML, its <summary>
    naming the table by `name` and its rows, then a blank line: Markdown after a line of HTML is read
    as Markdown only from a blank line on."""
    lines = ["| " + " | ".join(header) + " |"]
    alignments = []
    for column in range(len(header)):
        alignments.append("---:" if column in numeric else "---")
    lines.append("|" + "|".join(alignments) + "|")
    for row in rows:
        lines.append("| " + " | ".join(row) + " |")
    table = "\n".join(lines)
    if len(rows) <= TABLE_ROWS_SHOWN_MOST:
        return table
    # The summary is HTML: its text escaped as HTML has it.
    summary = html.escape(f"{name}: {len(rows)} rows")
    return f"<details>\n<summary>{summary}</summary>\n\n{table}\n\n</details>"


def list_markdown(items, bullet="-"):
    """**A list, each item a text from an input**, literal ([`literal`]), one to a line. A list of
    notes takes `*` where a list of findings takes `-`, and comes after a paragraph of its own,
    **Notes:**: a viewer draws both marks alike, and two lists one after the other with the same
    mark would be read as one."""
    lines = []
    for item in items:
        shown_item = literal(item)
        lines.append(f"{bullet} {shown_item}" if shown_item else bullet)
    return "\n".join(lines)


def facts_markdown(facts):
    """**A list of facts**, each its name in bold and its value, already Markdown; one without a
    value left out."""
    lines = []
    for name, value in facts:
        if value is None or value == "":
            continue
        lines.append(f"- **{name}:** {value}")
    return "\n".join(lines)


def figure_markdown(title, caption, link, title_from_input=False):
    """**A chart in the report**: its title in bold and its caption, Markdown, as a paragraph; then
    the chart's file as an image, described by its title. A loose recording's title is its file's
    name: literal in the paragraph ([`literal`]), escaped in the description ([`alt_text`])."""
    if title_from_input:
        return f"**{literal(title)}.** {caption}\n\n![{alt_text(title)}]({link})"
    return f"**{title}.** {caption}\n\n![{title}]({link})"


def check_cell(disagreeing):
    """A table's check column: ✗ and the quantities a row disagrees in, or ✓."""
    if disagreeing:
        return "✗ " + literal(", ".join(disagreeing), in_table=True)
    return "✓"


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
        return f"changed: {', '.join(changes)}"
    if summary["room_changed"] is False:
        return "steady"
    if summary["silences"] == 1:
        return "one silence"
    return "—"


def base_words(summary):
    """The summary's base column: its id, literal, and whether it is among the inputs."""
    if not summary["base"]:
        return ""
    return literal(summary["base"], in_table=True) + (" (here)" if summary["base_present"] else " (absent)")


def shown(value, places=None):
    """A number for the report's tables: a dash for none, else to `places` decimals, or as
    format_number gives it."""
    if value is None or isinstance(value, NotChecked):
        return "–"
    if isinstance(value, float) and places is not None:
        return f"{value:.{places}f}"
    return format_number(value)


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


def offsets_words(offsets_known, offsets_from):
    """**The unit of the acoustics' levels**, as a caption says it, in Markdown: less the position's
    offset, or at the nominal sensitivity where the offsets are unknown; where they come from,
    which may name a member of config.json, literal."""
    if offsets_known:
        return f"dB SPL less the position's offset ({literal(offsets_from)})"
    return f"dB SPL at the INMP441's nominal sensitivity, as the microphones' offsets are {literal(offsets_from)}"


def chart_name(owner, number, what, chart_format):
    """**A chart's file's name in charts/** (doc/analysis.md, "The analyzer"):
    `<experiment>_<NN>_<what>.<format>`.

    - `<experiment>`: `owner`, the experiment's id, its first 64 characters, each one but an ASCII
      letter, a digit, `-` and `_` turned into `_`; `experiment` when it keeps none of its own; for
      a loose recording's chart, `owner` None, `loose`. So no `/`, `\\` or `..` of an id's can lead
      out of charts/, and no character a system refuses in a name is there.
    - `<NN>`: the chart's running number in the report, two digits or more, so that no two charts
      of a run share a name, in any case.
    - `<what>`: a fixed word of the analyzer's, such as `thrust_against_speed` or `noise_map_top`.

    No other part comes from a file's text, so the same inputs give the same names, and a run again
    overwrites its own files."""
    if owner is None:
        part = CHART_NAME_LOOSE
    else:
        characters = []
        kept = False
        for character in str(owner)[:CHART_NAME_ID_LONGEST]:
            if character in CHART_NAME_CHARACTERS:
                characters.append(character)
                kept = True
            else:
                characters.append("_")
        part = "".join(characters) if kept else CHART_NAME_NO_ID
    return f"{part}_{number:02d}_{what}.{chart_format}"


class Charts:
    """**The report's charts, as the report draws them** (doc/analysis.md, "The analyzer"): one
    format for the run, SVG or PNG ([`chart_content`]), and each chart drawn, numbered from 1 in the
    order the report shows them, kept as its file's name ([`chart_name`]) and its content, for
    write_outputs to write into charts/."""

    def __init__(self, chart_format=SVG):
        if chart_format not in (SVG, PNG):
            raise ValueError(f"a chart is {SVG} or {PNG}, not {chart_format}")
        self.format = chart_format
        #: (the file's name, its content: an SVG's text or a PNG's bytes), in the report's order.
        self.files = []

    def add(self, owner, what, content):
        """Keep a chart, `owner` the id of the experiment it is of, None for a loose recording's;
        returns its link from report.md, `charts/<name>`. A link is a URL's path, whose `/` is the
        same on every system: never a path on disk, which os.path.join makes."""
        name = chart_name(owner, len(self.files) + 1, what, self.format)
        self.files.append((name, content))
        return f"{CHARTS_FOLDER}/{name}"


def loudest_point_markdown(experiment, point, charts):
    """**The loudest point's section** (analysis.md, "Acoustics"), in Markdown: which dwell, its loads
    and its levels as facts, its notes, its spectrum chart, drawn into `charts`, the tones table and
    the peaks table; when there is none, a line saying why."""
    if point is None:
        return f"**No loudest point:** {no_loudest_words(experiment)}."
    words = ("The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take "
             "it: its loads, its levels, its spectra and its tones")
    # Without a base among the inputs there is nothing to set it against; a base with no dwell near
    # enough in speed is said in a note.
    if experiment.base_experiment is not None:
        words += ", set against the base at equal speed"
    parts = ["### The loudest point", f"{words}."]
    speed = "simulated" if point["dry_run"] else "measured"
    # The dwell's name holds points.csv's words, its kind's and its leg's: literal.
    dwell = literal(point["label"])
    if point["rpm"] is not None:
        dwell += f", {point['rpm']:,.0f} RPM {speed}"
    loads = []
    if point["thrust_g"] is not None:
        loads.append(f"thrust {point['thrust_g']:.1f} g")
    if point["power_w"] is not None:
        loads.append(f"electrical power {point['power_w']:.1f} W")
    if point["power_less_idle_w"] is not None:
        loads.append(f"{point['power_less_idle_w']:.1f} W less the ESC's idle draw")
    if point["grams_per_watt"] is not None:
        loads.append(f"{point['grams_per_watt']:.2f} g/W less idle")
    levels = []
    for position in POSITIONS:
        entry = point["levels"].get(position)
        if entry is None:
            continue
        words = position
        if entry["a_weighted_db"] is not None:
            words += f" {entry['a_weighted_db']:.1f} dB(A)"
        if entry["unweighted_db"] is not None:
            words += f", {entry['unweighted_db']:.1f} dB unweighted"
        levels.append(words)
    # The loudest microphone is chosen as the charts take each level; without the offsets that is
    # points.csv's level, which has the board's offsets off, while the levels shown are the files'
    # own at nominal sensitivity, so the line says which levels chose it.
    loudest_words = f"the loudest at the {point['position']} microphone"
    if not experiment.offsets_known:
        loudest_words += " by points.csv's levels, which have the board's offsets off"
    facts = [("Dwell", dwell), ("Loads", "; ".join(loads)), ("Levels", "; ".join(levels) + "; " + loudest_words)]
    base = point["base"]
    if base is not None:
        difference = (base["rpm"] - point["rpm"]) / point["rpm"] * 100.0
        facts.append(("Base", f"{literal(base['experiment'])}'s {literal(base['label'])}, {base['rpm']:,.0f} RPM "
                              f"{'simulated' if base['dry_run'] else 'measured'}, {difference:+.1f} %"))
    parts.append(facts_markdown(facts))
    if point["notes"]:
        # Named, as nothing else would tell them from the facts above them.
        parts.append("**Notes:**")
        parts.append(list_markdown(point["notes"], bullet="*"))
    if point["spectra"]:
        band_hz = next(iter(point["spectra"].values()))["band_hz"]
        caption = (f"Welch's method over the whole recording, Hann windows of {DWELL_SPECTRUM_SEGMENT:,} samples at "
                   f"48 kHz, as long at another rate, overlapping by half: the level in each band of {band_hz:.2f} Hz, "
                   f"a tone at its own level, in {offsets_words(experiment.offsets_known, experiment.offsets_source)}.")
        if base is not None:
            caption += (f" The base, {literal(base['experiment'])}, at its {literal(base['label'])}, as thinner grey "
                        "lines beneath, each microphone's.")
        if point["tones"]:
            caption += f" The tones from the measured speed, {point['rpm']:,.0f} RPM, as dashed rules"
            below = [tone["name"] for tone in point["tones"] if tone["frequency_hz"] < LOWEST_DRAWN_HZ]
            if below:
                caption += f"; below {LOWEST_DRAWN_HZ:g} Hz, off the chart, in the table alone: {', '.join(below)}"
            caption += "."
        title = "The loudest point's spectrum"
        if experiment.dry_run:
            title = "Dry run: the loudest point's spectrum"
        link = charts.add(experiment.id, "loudest_spectrum", loudest_spectrum_chart(point, charts.format))
        parts.append(figure_markdown(title, caption, link))
    positions = [position for position in POSITIONS if position in point["spectra"]]
    # A tone's levels are read from the spectra: with none, the table would hold its names alone,
    # and the notes say why there is no spectrum.
    if point["tones"] and positions:
        header = ["Tone", "Frequency (Hz)"]
        if base is not None:
            header.append("Base frequency (Hz)")
        for position in positions:
            header.append(f"{position} (dB)")
            if base is not None:
                header += [f"{position}, base (dB)", f"{position}, Δ (dB)"]
        rows = []
        for tone in point["tones"]:
            # A tone's name is the analyzer's own: the shaft, BPF, its harmonics, the electrical.
            row = [tone["name"], shown(tone["frequency_hz"], 1)]
            if base is not None:
                row.append(shown(tone["base_frequency_hz"], 1))
            for position in positions:
                row.append(shown(tone["levels_db"].get(position), 1))
                if base is not None:
                    row += [shown(tone["base_levels_db"].get(position), 1), shown(tone["delta_db"].get(position), 1)]
            rows.append(row)
        words = ("Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, "
                 "at each microphone")
        if base is not None:
            words += (": the base's at the same order of its own measured speed, and the difference, the experiment "
                      "less the base")
        parts.append(f"{words}.")
        parts.append(table_markdown("The tones", header, rows, numeric=tuple(range(1, len(header)))))
    if point["peaks"]:
        rows = []
        for peak in point["peaks"]:
            ratio = shown(None) if peak["shaft_ratio"] is None else f"{peak['shaft_ratio']:.2f} × shaft"
            rows.append([shown(peak["frequency_hz"], 1), shown(peak["level_db"], 1), ratio])
        parts.append(f"The strongest other peaks of the {point['peaks_position']} microphone's spectrum, loudest "
                     f"first: each a band standing {PEAK_ABOVE_FLOOR_DB:g} dB or more above the floor around it, the "
                     "median of the bands within a sixth of an octave either side, none within a listed tone's reach, "
                     "and none within a louder peak's, as a tone spread by a wandering speed is one peak.")
        parts.append(table_markdown("The strongest other peaks", ["Frequency (Hz)", "Level (dB)", "Against the shaft"],
                                    rows, numeric=(0, 1, 2)))
    return "\n\n".join(parts)


def noise_map_markdown(experiment, noise, charts):
    """**The noise across the run** (analysis.md, "Acoustics"), in Markdown: one chart per microphone
    with recordings, on one colour scale, drawn into `charts`; a line when no microphone has one."""
    if not noise["positions"]:
        return "**No noise across the run:** no microphone has a recording at any window."
    boundaries = map_scale(noise)
    count = len(noise["columns"])
    marked = any(column["marks"] for column in noise["columns"])
    parts = ["### The noise across the run"]
    words = (f"Every recorded window in the order measured, {count} in all, one column each: the silence, each dwell, "
             "an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of "
             "each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the "
             f"same Hann windows as at the loudest point, {DWELL_BAND_HZ:.2f} Hz each, so that the colours read on "
             "its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two "
             "above its level per band. One scale serves all the run's microphones, a colour every "
             f"{MAP_STEP_DB:g} dB from {boundaries[0]:g} dB, at or below its quietest band, to {boundaries[-1]:g} dB, "
             f"above its loudest, in {offsets_words(noise['offsets_known'], noise['offsets_from'])}; a band of zeros "
             "is drawn at the floor. Rules part the sweeps and, finer, the legs.")
    if experiment.dry_run:
        words += " A dry run: its speeds are simulated, so no tone is marked."
    elif marked:
        words += (" On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, "
                  "from the bottom up; the shaft's alone without blades.")
    parts.append(words)
    for position in noise["positions"]:
        title = f"The {position} microphone's noise across the run"
        if experiment.dry_run:
            title = "Dry run: " + title[0].lower() + title[1:]
        blank = []
        if noise["missing"][position]:
            blank.append(f"{noise['missing'][position]} without this microphone's file")
        if noise["unread"][position]:
            blank.append(f"{noise['unread'][position]} whose file could not be read, among the problems")
        if noise["short"][position]:
            blank.append(f"{noise['short'][position]} too short for a spectrum, fewer than 16 samples")
        caption = "1 window" if count == 1 else f"{count} windows"
        if blank:
            # The chart's own background: its file is opaque, whatever page shows it.
            caption += "; blank, in the chart's background: " + ", ".join(blank)
        link = charts.add(experiment.id, f"noise_map_{position}",
                          noise_map_chart(noise, position, boundaries, charts.format))
        parts.append(figure_markdown(title, caption + ".", link))
    return "\n\n".join(parts)


def experiment_markdown(experiment, outcome, summary, base_experiment, charts, heading=None):
    """**One experiment's section**, in Markdown: its heading, its banners and its facts, its
    checks, its charts, drawn into `charts`, and its tables. `heading` is the experiment's
    ([`experiment_headings`]); without it, the experiment's as the report's only one."""
    if heading is None:
        heading = experiment_headings([experiment.id])[0]
    heading_text, _, named = heading
    parts = [f"## {heading_text}"]
    if not named:
        # The heading is the experiment's place in the report: its id, which could not be the
        # heading, comes under it.
        parts.append(literal(experiment.id))
    # The banners, each a quote that begins with its word in bold.
    if experiment.dry_run:
        marks = "; ".join(literal(mark) for mark in experiment.dry_run_marks)
        parts.append(f"> **Dry run:** {DRY_RUN_WORDS}\n>\n> Marked by: {marks}.")
    # The room, as the analyzer found it: an outcome from an analysis that failed has none.
    room = outcome.get("room") or {"silences": 0, "positions": {}, "changed": []}
    if room["changed"]:
        parts.append(f"> **The room changed:** between the silence and the silence after, {change_words(room)}. Its "
                     "floor, their energy mean, held at neither end: equipment started or stopped nearby?")
    sweep = experiment.config.get("sweep") if isinstance(experiment.config.get("sweep"), dict) else {}
    dwell = f"{sweep.get('dwell_s')} s" if sweep.get("dwell_s") is not None else None
    # Each fact config.json or the folder gives, literal.
    facts = [("Kind", literal(experiment.kind)), ("Name", literal(experiment.name)),
             ("Propeller", literal(experiment.propeller)), ("State", literal(experiment.state)),
             ("Firmware", literal(experiment.firmware)), ("Started", literal(experiment.config.get("started"))),
             ("Sweeps", literal(sweep.get("sweeps"))), ("Dwell", literal(dwell)),
             ("Description", literal(experiment.config.get("description"))), ("Where", literal(experiment.where))]
    sensors = []
    calibrated = experiment.parameter("counts_per_gram")
    sensors.append("cell: " + ("calibrated" if calibrated else "no thrust (not calibrated or absent)"))
    wake_sensor = experiment.config.get("wake_sensor")
    sensors.append("wake: " + (literal(wake_sensor) if wake_sensor else "none"))
    sensors.append("vibration: " + ("yes" if experiment.config.get("vibration_sensor") else "none"))
    # The positions recorded: the design's `microphones` member, else the parameter; none, said so,
    # as the wake and the vibration are, where the list is empty.
    recorded = experiment.config.get("microphones")
    if not isinstance(recorded, list):
        recorded = str(experiment.parameters.get("microphones", "?")).split(",")
    microphones = ", ".join(str(position) for position in recorded)
    sensors.append("microphones: " + (literal(microphones) if microphones else "none"))
    facts.append(("Sensors", "; ".join(sensors)))
    # The head's numbers, the supply and the limits at the experiment's voltage, from config.json alone.
    head = head_numbers(experiment)
    facts.append(("Supply", supply_words(head)))
    facts.append(("Limits at the experiment's voltage", limits_words(head)))
    # The room's noise: the floor from points.csv's silences, the listen from config.json's
    # room_noise; with neither, nothing is said of the room.
    facts.append(("Room's floor", floor_words(room)))
    listened = listen_before_start(experiment)
    if listened is not None:
        facts.append(("Listen before Start", listen_words(listened)))
    fit = kv_fit(experiment)
    if fit is not None:
        # Its words name the kv the baseline ran with, as config.json gives its source: literal.
        facts.append(("kv measured", literal(kv_words(fit))))
    if experiment.base:
        present = summary["base_present"]
        # The option in a code span, as the footer's are: a typographer would make its `--` a dash.
        # base_source itself stays as it is, since experiments.csv and analysis.json carry it.
        source = experiment.base_source
        if source == "--base":
            source = literal(source)
        facts.append(("Base", f"{literal(experiment.base)} (from {source}; "
                              + ("drawn in grey)" if present else "not among the inputs: not drawn)")))
    parts.append(facts_markdown(facts))

    # The board's numbers.
    verdict = outcome.get("verdict")
    disagreements = outcome.get("disagreements", [])
    compared = outcome.get("compared", 0)
    unchecked = outcome.get("unchecked", 0)
    windows = (f"the telemetry means of {outcome.get('windows_worked_out', 0)} of {outcome.get('windows', 0)} "
               "windows worked out")
    parts.append("### The board's numbers")
    if verdict == "passed":
        parts.append(f"✓ **Trusted.** All {compared} numbers of points.csv the files can give agree with them: means "
                     f"within 0.01 % or 0.001 of their unit, levels within 0.01 dB; {windows}.")
    elif verdict == "failed":
        parts.append(f"✗ **{len(disagreements)} of {compared} numbers disagree** with what the files give:")
        parts.append(list_markdown([describe(entry) for entry in disagreements]))
    elif verdict == "partly checked":
        parts.append(f"◐ **Partly checked, not trusted.** The {compared} numbers compared agree, but {unchecked} the "
                     f"files should give could not be worked out; {windows}. Why:")
    else:
        parts.append("**Not run:** no number of points.csv could be compared with the files.")
    reasons = outcome.get("not_checked", [])
    if reasons and verdict in ("partly checked", "not run"):
        parts.append(list_markdown(reasons))
    elif reasons:
        parts.append("Not checked: " + "; ".join(literal(reason) for reason in reasons) + ".")
    both_empty = outcome.get("both_empty", 0)
    parts.append((f"{both_empty} cells are empty in points.csv and in the files alike, a part that was missing: "
                  "consistent, and not counted as numbers compared. " if both_empty else "")
                 + "The room's air and the watch's columns are in no other file, so are never checked.")
    parts.append(results_markdown(outcome.get("results")))
    parts.append("### Files")
    if experiment.problems:
        parts.append(f"✗ **{len(experiment.problems)} problem(s)** with the folder's files:")
        parts.append(list_markdown(experiment.problems))
    else:
        parts.append(f"✓ {len(experiment.names)} files; index.csv names every recording present and each one it names "
                     "is there.")
    if experiment.notes:
        # Named, as nothing else would tell them from the problems above them.
        parts.append("**Notes:**")
        parts.append(list_markdown(experiment.notes, bullet="*"))
    telemetry = experiment.telemetry
    if telemetry.count:
        boots = len(telemetry.segments)
        parts.append(f"telemetry.csv: {telemetry.count} lines over {telemetry.seconds():.1f} s"
                     + (f" in {boots} runs, split where its clock went back at a boot" if boots > 1 else "")
                     + f", {telemetry.dropped_lines()} dropped. Microphone offsets: "
                     f"{literal(experiment.offsets_source)}.")

    # The charts.
    drawn = experiment_charts(experiment, base_experiment, charts)
    if drawn:
        parts.append("### Against speed")
        for title, caption, link in drawn:
            parts.append(figure_markdown(title, caption, link))
    else:
        parts.append("No dwell with a speed: nothing to draw.")
    # The deltas against the base, under the charts that draw it in grey.
    parts.append(deltas_markdown(experiment, base_experiment))
    # The acoustics, as analyze() found them; an outcome made without them, or one whose acoustics
    # failed, which is among the problems, draws neither.
    if "loudest_point" in outcome:
        parts.append(loudest_point_markdown(experiment, outcome["loudest_point"], charts))
    if "noise_map" in outcome:
        parts.append(noise_map_markdown(experiment, outcome["noise_map"], charts))

    # The dwells' table: the analyzer's values.
    positions = [position for position in POSITIONS
                 if any(chart_value(row, f"sound_{position}_dba", experiment) is not None for row in experiment.rows)]
    speed_header = "Speed, simulated (RPM)" if experiment.dry_run else "Speed (RPM)"
    header = ["Point", speed_header, "Thrust (g)", "Power (W)", "Less idle (W)", "Current (A)", "Supply (V)",
              "g/W less idle"]
    header += [f"{position} dB(A)" for position in positions]
    header += ["ESC (°C)", "Flags", "Check"]
    disagreeing = {}
    for entry in disagreements:
        disagreeing.setdefault(entry["row"], []).append(entry["quantity"])
    rows = []
    for row in experiment.rows:
        if row.kind == "zero_before" or row.kind == "zero_turn" or row.kind == "zero_after":
            continue
        # A window's name and its flags hold points.csv's words: literal.
        line = [literal(row.label, in_table=True), shown(chart_value(row, "rpm", experiment), 1),
                shown(chart_value(row, "thrust_g", experiment), 3), shown(chart_value(row, "power_w", experiment), 3),
                # The power less idle for a dwell alone: the caption takes it from the zero line,
                # which runs through dwells only.
                shown(chart_value(row, "power_less_idle_w", experiment) if row.kind == "dwell" else None, 3),
                shown(chart_value(row, "current_a", experiment), 4),
                shown(chart_value(row, "supply_v", experiment), 4), shown(row.derived.get("grams_per_watt"), 3)]
        line += [shown(chart_value(row, f"sound_{position}_dba", experiment), 2) for position in positions]
        line += [shown(chart_value(row, "esc_temperature_c", experiment), 1),
                 literal(", ".join(row.flags), in_table=True), check_cell(disagreeing.get(row.number))]
        rows.append(line)
    if rows:
        parts.append("### The dwells and the silences")
        parts.append("The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, "
                     "simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over "
                     "the other, where that power is above zero.")
        parts.append(table_markdown("The dwells and the silences", header, rows,
                                    numeric=tuple(range(1, 8 + len(positions) + 1))))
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
                shown_change = f"{change:+.2f}"
                changed = "**yes**"
            else:
                shown_change = f"{change:+.2f}"
                changed = "no"
            room_rows.append([position, shown(levels["before_db"], 2), shown(levels["after_db"], 2), shown_change,
                              shown(levels["floor_db"], 2), changed])
        parts.append("### The room")
        parts.append("Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, "
                     "from the WAV files, less the position's offset; the floor is their energy mean, or one silence's "
                     f"level alone, and more than {ROOM_CHANGE_DB:g} dB between them is a change.")
        parts.append(table_markdown("The room", ["Microphone", "The silence dB(A)", "The silence after dB(A)",
                                                 "Change (dB)", "Floor dB(A)", "Changed"], room_rows,
                                    numeric=(1, 2, 3, 4)))
    zero_rows = []
    counts_per_gram = experiment.parameter("counts_per_gram")
    for row in experiment.rows:
        if not row.kind.startswith("zero"):
            continue
        thrust = row.recomputed.get("thrust_g")
        zero_rows.append([literal(row.label, in_table=True), shown(row.recomputed.get("cell_mean"), 1),
                          shown(thrust if isinstance(thrust, float) else None, 4),
                          shown(row.recomputed.get("current_a"), 4), shown(row.recomputed.get("wake_pa"), 3),
                          literal(", ".join(row.flags), in_table=True), check_cell(disagreeing.get(row.number))])
    if zero_rows:
        parts.append("### The zeros")
        parts.append("Each zero's cell mean, its drift since the zero before"
                     + ("" if counts_per_gram else " (no calibration: no drift in grams)")
                     + ", the armed ESC's idle current and the wake's pressure at rest.")
        zero_header = ["Zero", "Cell mean (counts)", "Drift (g)", "Idle current (A)", "Wake (Pa)", "Flags", "Check"]
        parts.append(table_markdown("The zeros", zero_header, zero_rows, numeric=(1, 2, 3, 4)))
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
            event_rows.append([moment, literal(kind, in_table=True), literal(event.get("client", ""), in_table=True),
                               literal(text, in_table=True)])
    if event_rows:
        parts.append("### Events")
        parts.append(table_markdown("Events", ["Time", "Kind", "Client", "Text"], event_rows))
    # A part with nothing to say, a report's or the deltas' without one, is left out.
    return "\n\n".join(part for part in parts if part)


def results_summary_words(results):
    """**results.json's verdict in a few words**, for the command line."""
    if results.get("refused"):
        return f"not compared: {results['refused']}"
    words = {"passed": "agrees with the analyzer's reference",
             "failed": f"{len(results['disagreements'])} disagreement(s)",
             "not run": "nothing could be compared"}.get(results["verdict"], results["verdict"])
    return f"{words}, {results['compared']} members compared"


def results_markdown(results):
    """**The board's report, checked**, in Markdown: results.json's verdict and its disagreements;
    nothing when the folder holds no results.json."""
    if results is None:
        return ""
    parts = ["### The board's report"]
    verdict = results["verdict"]
    compared = results["compared"]
    if results.get("refused"):
        # Why it was not compared, which may quote results.json's own format: literal.
        parts.append(f"**Not compared:** {literal(results['refused'])}.")
    elif verdict == "passed":
        parts.append(f"✓ **results.json agrees.** All {compared} of its members compared agree with the analyzer's own "
                     "working of the same points.csv, config.json, events.csv and files: counts, words and copied "
                     "numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.")
    elif verdict == "failed":
        parts.append(f"✗ **{len(results['disagreements'])} of {compared} members of results.json disagree** with the "
                     "analyzer's own working of the same files:")
        parts.append(list_markdown([results_words(entry) for entry in results["disagreements"]]))
    else:
        parts.append("**Not run:** no member of results.json could be compared.")
    return "\n\n".join(parts)


def loose_markdown(analysis, charts):
    """**The loose recordings**, in Markdown: their levels, and each one's spectrum, drawn into
    `charts`; nothing without one."""
    if not analysis.recordings:
        return ""
    parts = ["## Loose recordings",
             "Levels at the INMP441's nominal sensitivity, no position's offset taken off: a loose file names no "
             "calibration."]
    rows = []
    for record in analysis.recordings:
        rows.append([literal(record.get("file"), in_table=True), shown(record.get("seconds"), 2),
                     shown(record.get("rate_hz")), shown(record.get("bits")), shown(record.get("channels")),
                     shown(record.get("a_weighted_db"), 2), shown(record.get("unweighted_db"), 2),
                     shown(record.get("peak_dbfs"), 1), literal("; ".join(record.get("notes", [])), in_table=True)])
    parts.append(table_markdown("Loose recordings", ["File", "Seconds", "Rate (Hz)", "Bits", "Channels",
                                                     "A-weighted (dB)", "Unweighted (dB)", "Peak (dBFS)", "Notes"],
                                rows, numeric=(1, 2, 3, 4, 5, 6, 7)))
    # The vibration files on their own: each axis's mean, gravity's share, says how the sensor lies
    # (z near +1 g, x and y near 0 as mounted), and its RMS less that mean how much the stand shook.
    vibration_rows = []
    for record in analysis.recordings:
        if record.get("kind") == "vibration":
            vibration_rows.append([literal(record.get("file"), in_table=True), shown(record.get("header_rate_hz")),
                                   shown(record.get("vibration_lost")),
                                   shown(record.get("vibration_x_mean_g"), 3), shown(record.get("vibration_y_mean_g"), 3),
                                   shown(record.get("vibration_z_mean_g"), 3), shown(record.get("vibration_x_mg"), 2),
                                   shown(record.get("vibration_y_mg"), 2), shown(record.get("vibration_z_mg"), 2)])
    if vibration_rows:
        parts.append("The vibration files: each axis's mean in g, gravity's share, which says how the sensor lies, and "
                     "its RMS less that mean in mg.")
        parts.append(table_markdown("The vibration files", ["File", "Rate (Hz)", "Lost", "Mean x (g)", "Mean y (g)",
                                                            "Mean z (g)", "RMS x (mg)", "RMS y (mg)", "RMS z (mg)"],
                                    vibration_rows, numeric=(1, 2, 3, 4, 5, 6, 7, 8)))
    for record in analysis.recordings:
        # Each chart's title the file's name, a text from the input.
        if "spectrum" in record and len(record["spectrum"]["frequencies_hz"]):
            spectrum = record["spectrum"]
            content = spectrum_chart(spectrum["frequencies_hz"], spectrum["levels_db"], charts.format,
                                     "Level per band (dB SPL)")
            link = charts.add(None, "spectrum", content)
            caption = (f"Welch's method, 4,096-sample Hann windows overlapping by half: the level in each band of "
                       f"{record['rate_hz'] / 4096.0:.1f} Hz.")
            parts.append(figure_markdown(record.get("name"), caption, link, title_from_input=True))
        if record.get("vibration_spectra"):
            spectra = record["vibration_spectra"]
            names = [name for name in ("x", "y", "z") if name in spectra]
            if names:
                first = spectra[names[0]]
                more = []
                for position, name in enumerate(names[1:], start=1):
                    more.append((spectra[name][0], spectra[name][1], SERIES[position], name))
                content = spectrum_chart(first[0], first[1], charts.format, "Amplitude (mg RMS)", names[0], more)
                link = charts.add(None, "vibration_spectra", content)
                caption = (f"Each axis's spectrum, 2,048-sample Hann windows; {record.get('vibration_lost', 0)} "
                           "sample(s) lost.")
                parts.append(figure_markdown(record.get("name"), caption, link, title_from_input=True))
    return "\n\n".join(parts)


def report_markdown(analysis, summaries, charts):
    """**report.md** (doc/analysis.md, "The analyzer"): GitHub-flavoured Markdown, CommonMark with
    its pipe tables, which reads as plain text in a terminal too. In order: the title and the lead,
    the inputs' problems, the experiments table, each linked to its section, each experiment's
    section, the loose recordings and the footer; headings `#` for the title, `##` for the summary's
    parts and each experiment, `###` for an experiment's parts. Every text from an input literal
    ([`literal`]); every chart drawn into `charts` ([`Charts`]), a file of its own, which report.md
    links. Each part a paragraph, a list or a table, a blank line between them; every line ends with
    a newline and none with a space, as two spaces at a line's end would break the line."""
    by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
    headings = experiment_headings([experiment.id for experiment, _ in analysis.experiments])
    inputs = ", ".join(literal(path) for path in analysis.inputs)
    parts = ["# Propeller analysis",
             f"propeller_prober's analyzer {VERSION}, a first cut, made {analysis.made}: {len(analysis.experiments)} "
             f"experiment(s) and {len(analysis.recordings)} loose recording(s) from {inputs}."]
    if analysis.problems:
        parts.append("## Inputs")
        parts.append(list_markdown(analysis.problems))
    if summaries:
        rows = []
        for summary, (_, anchor, _) in zip(summaries, headings):
            words = {"passed": "✓ trusted",
                     "failed": f"✗ {summary['disagreements']} disagree",
                     "partly checked": f"◐ partly checked, {summary['windows_worked_out']} of {summary['windows']} "
                                       "windows"}
            check = words.get(summary["check"], "not run")
            # The board's report: its own verdict, a dash when the folder holds no results.json.
            report_words = {"passed": "✓ agrees", "failed": "✗ disagrees", "not run": "not compared"}
            report = report_words.get(summary["results_json"], "—")
            files = "✓" if not summary["file_problems"] else f"✗ {summary['file_problems']}"
            # Each experiment linked to its section by its heading's anchor.
            rows.append([f"[{literal(summary['experiment'], in_table=True)}](#{anchor})",
                         literal(summary["kind"], in_table=True), "**dry run**" if summary["dry_run"] else "no",
                         literal(summary["state"], in_table=True), check, report, files, room_column(summary),
                         base_words(summary)])
        parts.append("## Experiments")
        parts.append(table_markdown("Experiments", ["Experiment", "Kind", "Dry run", "State", "The board's numbers",
                                                    "Its results.json", "Files", "The room", "Base"], rows))
    for (experiment, outcome), summary, heading in zip(analysis.experiments, summaries, headings):
        parts.append(experiment_markdown(experiment, outcome, summary, base_of(experiment, by_id), charts, heading))
    parts.append(loose_markdown(analysis, charts))
    zero_words = {"last": "against the last zero before each window (the engine's decision D2)",
                  "line": "against the zero line, straight between the zeros either side (`protocol.md`, Steps)"}
    # The footer, under a rule.
    parts.append("---")
    parts.append("The check: a mean agrees within 0.01 % or 0.001 of its unit near zero, widened by half the last digit "
                 "points.csv printed; a level within 0.01 dB (`doc/analysis.md`, \"The analyzer\"). points.csv's "
                 f"thrust, idle draw and wake are held {zero_words[analysis.settings.get('zero_rule', 'last')]}; the "
                 "charts draw the zero line. Levels through the board's A-weighting, its filter given the file's first "
                 "half second, turned about a quadratic fitted to its first millisecond, as the history no file holds. "
                 "A window is worked out only from its own boot's lines, all of them there; one that cannot be is "
                 "named as not checked, and leaves the check partly done, never trusted. The board's results.json, "
                 "where a folder holds one, is held to the analyzer's own functions fed the numbers points.csv "
                 "printed: a number within half a unit in the sixth significant digit it printed. g/W is thrust over "
                 "the power less the ESC's idle draw, both from the zero line. This first cut sets each settled point "
                 "against its base at equal speed, and gives the loudest point's spectra and tones against the base's "
                 "dwell at equal speed and the noise across the run in 1/24-octave bands; it leaves out the other "
                 "spectra and bands of the dwells, the orders and the synchronous average, the cepstrum, the "
                 "comparisons at equal thrust and power, the targets (`--thrust`, `--power`) and the psychoacoustics "
                 "of `doc/analysis.md`.")
    # A part with nothing to say is left out, and the file ends with its last line's newline.
    return "\n\n".join(part for part in parts if part) + "\n"


# --- the command line ---------------------------------------------------------------------------------


def folders_above(path):
    """**The folders a path lies in**, the nearest first, up to the root: os.path.dirname again
    and again, until it gives back what it was given, as it does at a root, `/` or a drive's."""
    above = []
    parent = os.path.dirname(path)
    while parent != path:
        above.append(parent)
        path = parent
        parent = os.path.dirname(path)
    return above


def same_place(first, second):
    """**Whether two real paths name one file or folder.** First their names, as the system
    compares them: os.path.normcase folds case on Windows, whose names are case-insensitive, and
    turns its `/` into a backslash. macOS's names are case-insensitive too, but there normcase
    changes nothing, so two paths that both exist are also asked of the file system itself:
    os.path.samefile, the same device and the same file on it, which knows."""
    if os.path.normcase(first) == os.path.normcase(second):
        return True
    if os.path.exists(first) and os.path.exists(second):
        return os.path.samefile(first, second)
    return False


def output_refusal(out, paths):
    """**Why the output folder cannot be used**, or None: it must not be an input, lie inside one or
    hold one, as its points.csv has the board's own file's name, and an experiment's folder written
    into would lose its points.csv; nor may it be a file, or hold a file where its charts' folder
    goes ([`CHARTS_FOLDER`]). Each path is taken real, its links followed, and compared by
    `same_place`, so that the same folder named in another case on Windows or macOS is refused too;
    "inside" and "holds" walk the folders above one path, comparing each with the other."""
    out_real = os.path.realpath(out)
    for path in paths:
        real = os.path.realpath(path)
        if same_place(out_real, real):
            return f"the output folder {out} is the input {path}"
        if os.path.isdir(real):
            for folder in folders_above(out_real):
                if same_place(folder, real):
                    return f"the output folder {out} lies inside the input {path}"
        for folder in folders_above(real):
            if same_place(folder, out_real):
                return f"the output folder {out} holds the input {path}"
    # A file where the folder would go, no input's (an input's is refused above as the input):
    # nothing could be written into it, and the analysis would run to its end before saying so.
    if os.path.exists(out_real) and not os.path.isdir(out_real):
        return f"the output folder {out} is a file"
    # So too a file where the charts' folder would go inside it, which write_outputs would meet only
    # after the tables are written, leaving them beside an earlier run's report.md. lexists, as a
    # link to nothing there is refused too: no folder can be made in its place either.
    charts = os.path.join(out_real, CHARTS_FOLDER)
    if os.path.lexists(charts) and not os.path.isdir(charts):
        return f"the output folder {out} holds a file {CHARTS_FOLDER}, where the charts go"
    return None


def print_in_utf8():
    """**Printing that never fails**, on any system: standard output and standard error made UTF-8
    before the first print, with anything UTF-8 still cannot carry -- a lone surrogate, which a file
    name's undecodable bytes become -- replaced by `?`. Python otherwise prints in the encoding the
    system gives it: on Windows, into a file or a pipe, or with a PYTHONIOENCODING of another code
    page, that is a code page such as cp1252, which has no "Δ" and no Cyrillic or Greek letter, and
    printing an experiment's name that holds one would stop the analyzer with an error. A stream
    that is not a text file, as a test's StringIO, or none at all, is left as it is.
    fake_experiment.py does the same."""
    for stream in (sys.stdout, sys.stderr):
        # `reconfigure` belongs to io.TextIOWrapper, which the standard streams are.
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8", errors="replace")


def main(arguments=None):
    # Before anything prints: argparse's own help and errors too.
    print_in_utf8()
    parser = argparse.ArgumentParser(
        description="Check, draw and keep propeller_prober experiments.",
        epilog="Exit status: 0 every check passed; 1 a disagreement, a file problem, an unreadable input or an "
               "output not written; "
               "2 a command-line mistake; 3 nothing disagrees, but some numbers could not be checked; "
               "4 nothing to analyze.")
    parser.add_argument("inputs", nargs="+", help="experiment folders, folders holding them, ZIP packs, WAV files")
    parser.add_argument("--base", help="the base, by id, for every experiment but itself; else each one's own")
    parser.add_argument("--zero-rule", choices=ZERO_RULES, default="last",
                        help="points.csv's thrust, idle draw and wake against the last zero (the engine's decision "
                             "D2, the default) or protocol.md's zero line between the zeros either side")
    parser.add_argument("--out", default="analysis",
                        help="the folder to write into (default: analysis): report.md, its charts in charts/, the CSV "
                             "tables and analysis.json; never an input's folder, one inside it or one holding it")
    parser.add_argument("--png", action="store_true",
                        help="write each chart as a PNG file, 150 dots an inch, for a viewer that cannot show SVG; "
                             "without it, each chart is an SVG file; either way in charts/, which report.md links")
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
    chart_format = PNG if options.png else SVG
    try:
        written, charts = write_outputs(analysis, options.out, chart_format)
    except OSError as error:
        # A file the folder holds that cannot be written: on Windows, one open in another program,
        # as a spreadsheet holds a CSV file. Said, not raised: the folder is then part this run's
        # and part an earlier one's.
        print(f"{options.out}: not all written, the folder part this run's and part an earlier one's: {error}; "
              f"a file open in another program, as a CSV file in a spreadsheet, cannot be written on Windows: close "
              f"it and run again", file=sys.stderr)
        return EXIT_FAILED
    failed = bool(analysis.problems)
    partly = False
    for experiment, outcome in analysis.experiments:
        problems = len(experiment.problems)
        verdict = outcome.get("verdict")
        # The board's report counts as points.csv does: a disagreement fails, a file not compared
        # leaves the analysis partly checked.
        results = outcome.get("results")
        results_verdict = results["verdict"] if results else None
        failed = failed or problems > 0 or verdict == "failed" or results_verdict == "failed"
        partly = partly or verdict in ("partly checked", "not run") or results_verdict == "not run"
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
        # A results.json that could not be read as JSON is among the problems, printed below.
        if results and results.get("refused_part") != "file":
            print(f"  results.json: {results_summary_words(results)}")
            for entry in results["disagreements"]:
                print(f"    {results_words(entry)}")
        for problem in experiment.problems:
            print(f"  {problem}")
    if not options.quiet:
        for record in analysis.recordings:
            level = record.get("a_weighted_db")
            shown_level = f"{level:.2f} dB(A)" if level is not None else "no level"
            print(f"{record.get('file')}: {shown_level}")
        for problem in analysis.problems:
            print(problem)
        # An earlier analyzer's report, which this one never writes: left as it is, and said so.
        earlier = os.path.join(options.out, EARLIER_REPORT_FILE)
        if os.path.exists(earlier):
            print(f"{earlier}: an earlier analyzer's report, left as it was; this one's is {REPORT_FILE}")
        print(f"wrote {', '.join(written)} into {options.out}, and {len(charts)} chart(s), "
              f"{chart_format.upper()}, into {os.path.join(options.out, CHARTS_FOLDER)}")
    if failed:
        return EXIT_FAILED
    if partly:
        return EXIT_PARTLY_CHECKED
    return EXIT_PASSED


if __name__ == "__main__":
    sys.exit(main())
