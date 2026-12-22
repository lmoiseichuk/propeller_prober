#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The host's analyzer, a first cut: check the board's numbers, draw them, keep them.

    tools/analyze.py experiments/2026-12-06_1510_p08a             # a folder copied from the card
    tools/analyze.py pack_of_2_experiments.zip --open              # a pack: pack_of_2_experiments_analysis/, opened
    tools/analyze.py card/ --base 2026-12-06_1420_base01           # every experiment under a folder
    tools/analyze.py manual/31_bottom.wav manual.zip               # loose recordings: levels, spectra
    tools/analyze.py manual.zip --electrical-rpm 21=8400,22=11200,23=14000   # bring-up's checks, the pole count too
    tools/analyze.py experiments/ --zero-rule line                 # points.csv held to the zero line
    tools/analyze.py pack.zip --png --out analysis                 # the charts as PNG, into analysis/
    uv run tools/analyze.py pack.zip                               # any system: uv brings the libraries

doc/analysis.md's analyzer ("The analyzer"), the part the starter's milestone 9 asks for. It takes
folders copied from the card, the experiments page's ZIP packs and loose WAV files, in any mix and
any number. **An experiment** is any folder holding points.csv, telemetry.csv or index.csv, read
with its config.json, or with config.json.new when a power cut came between that file's write and
its rename (protocol.md, "Data files"); a folder holding the analyzer's own analysis.json and
experiments.csv is its output, and is left out. For each experiment it:

1. **checks the files**: each CSV file's header against protocol.md's columns, every column named
   when one is missing or unknown; every file index.csv names is there, every recording there is
   in it, each row agrees with its file's name and with points.csv's window; README.txt names
   format version 1, the only one the analyzer reads;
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
   None of it changes the check;
7. **reads each recorded window's bands, and sets each settled point against its base**
   (analysis.md, "Acoustics" and "Comparisons and verdicts"): from the same Welch power, each file
   read once, its one-third-octave bands, unweighted and A-weighted, each band's power its bins'
   density × their width, and its level above 18 kHz; each settled point's levels, bands, tones and
   spectrum, the mean in dB of its dwells; and each point against the base at equal speed, equal
   thrust and equal electrical power, interpolated along that axis within the base's range --
   along thrust and power between the two of its points, in the order of their speeds, that hold
   the point's value, none where its thrust or power turns back and two stretches of it do -- with
   verdicts -- louder, quieter, mixed, the same, or no difference beyond the sweeps' scatter -- and
   headlines that join loudness and efficiency; a baseline compared at equal speed alone, a dry run
   not at all; a level within 3 dB of its room's floor, the energy mean of the two silences' levels,
   only a bound, so that a delta against a base there is at least what it reads, one at this
   experiment's floor at most, and with both there nothing; and, with two experiments or more that
   turned, all of them drawn together;
8. **reads the room's air and the wake's loading** (analysis.md, "Thrust and efficiency"): each
   window's air, the BMP280's pressure with its offset from a weather station and the SHT45's
   temperature and humidity, each one missing replaced alone, and the air's density from them by
   CIPM-2007 (tools/analyzer/air.py); each dwell's wake from the zero line × 966 ÷ p, only a bound
   where a read passed the SDP810's ±500 Pa; for a propeller with a diameter that lifts, the
   average loading, thrust over the disc's area, and the wake's ratio to it, the local loading of
   the ring of the disc the mouth samples, its r/R through tools/stand.py's own contraction, given
   only where the average loading is four times both zeros' uncertainty, the wake's and the
   cell's; each settled point's, each sweep's and the run's, a ratio of sums, bounds left out,
   with the spread across the sweeps; a wake reading zero throughout said to be a probe lifted out,
   a propeller that pushes said to leave the mouth in its inflow; the wake set against the base, at
   equal thrust where both are propellers, and every experiment's drawn together. None of it
   changes the check.

It writes one folder (--out; by default the first input's name less its .zip or .wav, each run of
characters a shell would need quoted one `_`, `_and_<n>_more` for the other inputs, and
`_analysis`, in the folder it runs in, as `pack_analysis` for pack.zip; never an input's folder,
one inside it or one holding it, whatever the case of its name; a line says when it replaces an
analysis of other experiments there, and how to keep each): report.md,
in GitHub-flavoured Markdown for any Markdown viewer, a text from an input in it literal, and
beside it in charts/ each of its charts a file of its own, SVG, or PNG at 150 dots an inch with
--png, which report.md links; report.html, the same report for a browser, made from report.md
(tools/analyzer/report_html.py), each chart's size read from its file, offline and without a
script, which --open opens and whose absolute path the last lines give, with the system's command
that opens it when no browser starts from the terminal; points.csv, one row per
window of every experiment, the board's numbers beside the analyzer's; experiments.csv, one row per
experiment; check.csv, one row per comparison and per file problem, results.json's among them, and
the zero each number of points.csv was held to; recordings.csv, each WAV file's levels, a loose
one's record id and the seconds of its start left out; deltas.csv,
each settled point against its base, a dry run's points with a note and no number, against a
baseline the thrust in grams alone, as comparisons.csv gives the thrust and g/W there; tones.csv,
the loudest point's tones at each microphone against the base's; loudest_spectra.csv, the loudest
point's spectra and the base's beside them; bands.csv, each recorded window's levels and bands at
each microphone; point_bands.csv, each settled point's; point_spectra.csv, each settled point's
spectrum and its base's nearest point's; comparisons.csv, each point against its base along each
axis; verdicts.csv, each verdict; loose_peaks.csv, each loose microphone file's ten strongest peaks;
bringup.csv, bring-up's checks on the loose recordings; wake.csv, each settled point's wake, air,
average loading and loading ratio; wake_sweeps.csv, each sweep's loading ratio and their spread;
analysis.json, every number with the analyzer's version and settings. Each is UTF-8 with LF line ends on every system, a PNG's bytes aside, and what it
prints is UTF-8 too, whatever the system's own code page. A file there that it does not write is
left as it is: an earlier run's chart in charts/, which report.md does not link. The paths in them
are as the system joins them, a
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

**Which zero points.csv is reckoned from**: the board writes each row at once against the last zero
before its window (the engine's decision D2, protocol.md's points.csv), and a board holding each
leg's rows until its closing zero would write them from the zero line straight between the zeros
either side. By default, `--zero-rule auto`, the check works the numbers a zero changes out under
both rules first and holds points.csv to the one they all agree with, the last zero where both or
neither do, and says which in the experiment's section; `--zero-rule last` or `line` holds every
experiment to that one. The charts and tables always draw the zero line, and the wake there is
also given corrected for the room's pressure, × 966 ÷ p (protocol.md, "Analysis"). **Three window rules come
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
sensitivity, its spectrum and its bands, a microphone's unweighted level and peak above 10 Hz and
its start left out where its sound above 10 Hz has not settled; a vibration file its axes' RMS,
means and spectra, in the axes the board wrote it, the stand's.

**Bring-up's checks** (doc/bringup.md; tools/analyzer/bringup.py, which holds their numbers and
verdicts): the loose files grouped by the record id of their names, each microphone's fine spectrum
and its peaks, read between the bins, the access point's beacons' comb and the display's lines, the
vibration files against bring-up's ranges, the pole count from `--electrical-rpm`, the swap test, the
tap test, record 33's levels and records overlaid; each a row of bringup.csv with what bring-up
expects and its verdict, and what bring-up leaves in config.json as the command that sets it, in
the board's own sign. None of it changes the exit status.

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
disagreement, of points.csv's or of results.json's, a file problem or an input it could not read --
a ZIP file cut short while it was downloaded, an empty one, or one whose directory a download or a
copy damaged, among them, said in words that say to download it again, even with nothing else to
analyze -- or when an output could not be written, as a CSV file a spreadsheet holds open on
Windows, the folder then part this run's and part an earlier one's; 2 for a command-line mistake
(argparse's own status, an output folder refused, and a Python without numpy, scipy or matplotlib,
told to run the analyzer through uv); 3 when nothing disagrees and no file has a problem, but a
number of points.csv's could not be checked, or a results.json could not be compared at all; 4
when there was nothing to analyze. The last line printed says the status in words, and what made a
1, or for a 0 with loose recordings alone that no board's number was there to check; an experiment
whose base is not among the inputs is said on standard error, with what to do. A path beginning
`~/` that the shell left as typed, as inside quotes, is read from the home folder.
"""
import argparse
import copy
import csv
import datetime
import decimal
import functools
import html
import io
import json
import math
import os
import pathlib
import platform
import re
import string
import struct
import sys
import traceback
import unicodedata
import webbrowser
import zipfile


def run_through_uv(why):
    """**Run by a Python that cannot run the analyzer**, as the computer's own `python3` without
    uv's libraries: what to type instead, in place of Python's traceback, and exit status 2, a
    command-line mistake. Only the standard library and the oldest Python's syntax here: it runs
    before anything else is imported."""
    if hasattr(sys.stderr, "reconfigure"):  # Python 3.7 and later
        sys.stderr.reconfigure(errors="replace")
    print(f"{why}, so it cannot run the analyzer. Run the analyzer through uv, which brings its own Python and "
          "libraries, in the repository's folder:\n"
          "    uv run --locked --python 3.13 tools/analyze.py <pack.zip> --open\n"
          "and, if the setup has not said Ready on this computer, first:\n"
          "    uv run --python 3.13 tools/setup_host.py\n"
          "exit status 2: a command-line mistake: the analyzer runs through uv, as doc/operator.md says",
          file=sys.stderr)
    sys.exit(2)


# Run as a program by a Python the analyzer cannot use: said in words. Imported, as by the tests, the
# error is raised as it is.
if sys.version_info < (3, 10) and __name__ == "__main__":
    run_through_uv(f"this Python, {sys.executable}, is {sys.version.split()[0]}, where the analyzer needs 3.10 or "
                   "later")
try:
    import numpy
    from scipy import signal

    import matplotlib
except ImportError as missing:
    if __name__ != "__main__":
        raise
    run_through_uv(f"{missing.name or 'a library'} is not installed for this Python, {sys.executable}")

matplotlib.use("Agg")  # no screen: every chart is drawn into a file of its own, SVG or PNG
from matplotlib import patheffects, pyplot  # noqa: E402  (pyplot after the backend is chosen)
from matplotlib.colors import BoundaryNorm  # noqa: E402
from matplotlib.font_manager import FontProperties  # noqa: E402
from matplotlib.lines import Line2D  # noqa: E402
from matplotlib.patches import Rectangle  # noqa: E402
from matplotlib.textpath import TextToPath  # noqa: E402
from matplotlib.ticker import MaxNLocator, NullFormatter  # noqa: E402

# The analyzer's own modules, in tools/analyzer/ beside this file: Python puts a program's own
# folder first on its path, so that they load wherever the analyzer is run from.
from analyzer import air, bringup, health, report_html, vibration  # noqa: E402
# The setup's rule for the command that opens a file with the system's own program, which the last
# lines give when no browser starts from here: one rule, the setup's, for both.
from setup_host import is_wsl, open_command  # noqa: E402
# The stand's own sizes, tools/stand.py's, for the report's words on the ring the wake probe samples:
# the share of R past which its mouth reads the tip vortices, never typed here again.
import stand  # noqa: E402

#: The analyzer's version, in analysis.json and on the report.
VERSION = "0.17.0"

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
#: the crate prints and protocol.md's points.csv states). "line": the zero line, straight from the
#: zero before to the zero after, which a board holding each leg's rows until its closing zero
#: would print. The analyzer works out both; this says which one the check holds points.csv to.
ZERO_RULES = ("last", "line")
#: **The zero rule the check finds for itself**, the command line's default: points.csv's numbers
#: that a zero changes are compared under both rules first, and the check holds the file to the one
#: they all agree with, "last" when both do or neither does ([`zero_rule_trial`]).
AUTO_ZERO_RULE = "auto"
ZERO_RULE_CHOICES = (AUTO_ZERO_RULE,) + ZERO_RULES
#: **The numbers a zero rule changes**: a dwell's thrust, its power less the idle draw and its wake,
#: each reckoned from the zero the rule takes.
ZERO_QUANTITIES = ("thrust_g", "power_less_idle_w", "wake_pa")

#: The SDP810 is calibrated at 966 hPa: in a room at p hPa it reads p ÷ 966 of the true pressure,
#: so the analyzer multiplies by 966 ÷ p (protocol.md, "Analysis", the wake's pressure). The number
#: is the air module's, named here too, as the analyzer has always named it.
SDP810_CALIBRATION_HPA = air.SDP810_CALIBRATION_HPA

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

# --- the bands, the points and the comparisons (analysis.md, "Acoustics" and "Comparisons and verdicts") --

#: **The one-third-octave bands** (IEC 61260-1, base ten): 31 of them, their exact mid frequencies
#: 1000 × 10^(x/10) Hz for x from −17 to 13, their edges the mid frequency × 10^(±1/20), so that one
#: band's upper edge is the next one's lower ([`third_octave_bands`]).
THIRD_OCTAVE_NUMBERS = range(-17, 14)
#: **Their nominal mid frequencies**, as the standard names them, 20 Hz to 20 kHz: they name the CSV
#: files' columns, `z_31.5` the unweighted band of 31.5 Hz and `a_1000` the A-weighted one of 1 kHz.
THIRD_OCTAVE_NOMINAL = ("20", "25", "31.5", "40", "50", "63", "80", "100", "125", "160", "200", "250", "315", "400",
                        "500", "630", "800", "1000", "1250", "1600", "2000", "2500", "3150", "4000", "5000", "6300",
                        "8000", "10000", "12500", "16000", "20000")
#: **The top of most adults' hearing**: the sound above it is a level of its own, as dB(A) all but
#: drops it, though the microphones are specified only to 15 kHz ([`window_bands`]).
HEARING_TOP_HZ = 18_000
#: **The Hann window's equivalent noise bandwidth**, in its own bins: exactly 1.5 for the periodic
#: Hann window scipy's Welch takes. Welch's power scaled as a spectrum reads a tone at its own power,
#: and noise of a density D at D × 1.5 bins in each bin: so a band's power, its bins' density × the
#: bin width, is the sum of its bins' powers ÷ 1.5, for noise and tones alike.
HANN_NOISE_BANDWIDTH_BINS = 1.5
#: **A band narrower than this many of the spectrum's bins reads roughly**: a tone's power spreads
#: over three bins of the Hann window, which such a band holds only in part. The captions name the
#: bands it is, from their widths and the bins' ([`rough_bands`]).
ROUGH_BAND_BINS = 3
#: **The axes of the comparisons** (analysis.md, "Comparisons and verdicts"), in the report's order:
#: thrust from the zero line, the electrical power at the ESC and the measured speed, each a dwell's
#: value as the charts take it ([`chart_value`]).
COMPARISON_AXES = ("thrust_g", "power_w", "rpm")
#: Each axis's words and unit, as a sentence and a column give them.
AXIS_WORDS = {"thrust_g": ("thrust", "g"), "power_w": ("electrical power", "W"), "rpm": ("speed", "RPM")}
#: Each axis as a dwell has one, "a settled point with a thrust", in the reasons a verdict is missing.
AXIS_ARTICLES = {"thrust_g": "a thrust", "power_w": "an electrical power", "rpm": "a speed"}
#: **comparisons.csv's notes** (analysis.md, "Comparisons and verdicts"): `no_base` where the base has
#: no value at a point's x -- outside its range, or at a microphone it lacks -- and `base_turns_back`
#: where the base's thrust or power falls back as its speed rises, so that two stretches of it hold the
#: point's x, at two speeds and two levels, and no one of them is the base's value there.
NO_BASE = "no_base"
BASE_TURNS_BACK = "base_turns_back"
#: **A level within this many dB of its room's floor is a bound, not a level** (analysis.md,
#: "Comparisons and verdicts"): the floor, the energy mean of the silences' levels, is the room and
#: the microphones' own noise, and a level that close to it is mostly that noise, the propeller's or
#: the drive's own sound somewhere below it. Exactly 3 dB above is a level, as the backgrounds'
#: corrections of doc/analysis.md ("Acoustics", Levels) begin there.
FLOOR_MARGIN_DB = 3.0
#: **comparisons.csv's notes for a level at its floor**, the delta still given: `base_at_floor`, the
#: base's level within 3 dB of the base's floor, so the delta is a lower bound ("at least"); the
#: experiment's own, `experiment_at_floor`, an upper bound ("at most"); both, `both_at_floor`, no
#: bound at all.
BASE_AT_FLOOR = "base_at_floor"
EXPERIMENT_AT_FLOOR = "experiment_at_floor"
BOTH_AT_FLOOR = "both_at_floor"
#: **comparisons.csv's notes for a wake at the SDP810's full scale** (protocol.md, `wake_full_scale`),
#: the delta still given, as for a level at its floor: `experiment_at_full_scale`, the experiment's
#: wake, or its ratio, at least what it reads, so the delta is a lower bound ("at least");
#: `base_at_full_scale`, the base's at a point its value is interpolated from, an upper bound ("at
#: most"); both, `both_at_full_scale`, no bound at all.
EXPERIMENT_AT_FULL_SCALE = "experiment_at_full_scale"
BASE_AT_FULL_SCALE = "base_at_full_scale"
BOTH_AT_FULL_SCALE = "both_at_full_scale"
#: **The levels the comparisons and the verdicts take**, each at every microphone and at their mean.
COMPARED_LEVELS = ("a_weighted_db", "unweighted_db", "above_18khz_db")
#: Each level's words in a sentence, a table and a legend.
LEVEL_WORDS = {"a_weighted_db": "A-weighted", "unweighted_db": "unweighted", "above_18khz_db": "above 18 kHz"}
#: **The loads each axis sets beside the levels**: at equal speed the thrust, the power and g/W less
#: idle; at equal thrust the power, g/W and the speed; at equal power the thrust, g/W and the speed.
COMPARED_LOADS = {"rpm": ("thrust_g", "power_w", "grams_per_watt"), "thrust_g": ("power_w", "grams_per_watt", "rpm"),
                  "power_w": ("thrust_g", "grams_per_watt", "rpm")}
#: **The wake's quantities each axis sets beside the loads** (doc/analysis.md, "Local loading"): the
#: wake's pressure from the zero line × 966 ÷ p, and its ratio to the average loading; compared in
#: comparisons.csv and the wake's section, judged by no verdict.
WAKE_COMPARED = ("wake_corrected_pa", "local_loading_ratio")
#: **The loads given in their own units alone against a baseline**, either side, with no percentage
#: in comparisons.csv, analysis.json or deltas.csv: a baseline makes no thrust, so a share of its
#: thrust, or of its g/W, is a share of the cell's noise, and would say nothing.
BASELINE_UNITS_ALONE = ("thrust_g", "grams_per_watt")
#: Each load's words and unit.
LOAD_WORDS = {"thrust_g": ("thrust", "g"), "power_w": ("electrical power", "W"), "grams_per_watt": ("g/W less idle", "g/W"),
              "rpm": ("speed", "RPM")}
#: **The microphones' energy mean**, as a position's name in the tables and the CSV files.
MEAN_POSITION = "mean"
#: **Every tone's name [`tone_orders`] can give**, in a fixed order, which point_bands.csv's tone
#: columns follow whatever the experiments analysed, so that its header is the same every time: the
#: shaft, the blade-passing frequency and its harmonics, the shaft's own orders, the electrical tone.
TONE_NAMES = (("shaft", "BPF") + tuple(f"{multiple}×BPF" for multiple in range(2, 6))
              + tuple(f"{multiple}×shaft" for multiple in range(2, 6)) + ("electrical",))
#: **The delta maps' colours**, a diverging scale, red where the experiment is louder than its base,
#: blue where it is quieter, as their legends say; its middle step, about 0, all but white.
DELTA_COLOURS = "RdBu_r"
#: **The delta maps' steps**, in dB: the smallest that keeps the scale to this many steps either side
#: of its middle one, each step centred on a multiple of itself, so that a delta of exactly 2 dB
#: falls in the middle of a step, never on the edge between two.
DELTA_STEPS_DB = (0.5, 1.0, 2.0, 5.0, 10.0, 20.0)
DELTA_STEPS_MOST = 8
#: **The share of the deltas the scale spans**, in %: a few bands into which a tone moved at equal
#: thrust, tens of dB apart, would otherwise stretch the scale until every other band read as 0; a
#: delta beyond its ends takes the end's colour, as the legend's pointed ends show.
DELTA_SCALE_PERCENTILE = 90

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

#: points.csv's columns no file but points.csv holds: kept and shown, never checked. The room's
#: temperature and humidity arrive as the board made them the room's, the SHT45's with config.json's
#: calibration.room_temperature_offset_c ([`room_temperature_offset`]): nothing here adds it again.
UNCHECKED_COLUMNS = ("room_pressure_pa", "room_temperature_c", "room_humidity_percent",
                     "watch_thrust", "watch_power", "watch_sound", "watch_speed")
#: **points.csv's unchecked columns a later firmware appended after the room sensors' readings made
#: the room's**: the watch's vibration rule's, from firmware 0.6 ([`vibration.WATCH_COLUMN`]). Read
#: as the others are, and appended last in the analyzer's own points.csv in turn, so that every
#: column before keeps its place there too.
APPENDED_UNCHECKED_COLUMNS = (vibration.WATCH_COLUMN,)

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
#: (decision D3), which tells a retried sweep's rows from the stopped attempt's; points.csv's room
#: sensors' own readings, which firmware 0.4 appended and a folder from before it lacks
#: ([`air.ROOM_SENSOR_COLUMNS`]); each made the room's, which firmware 0.5 appended after them
#: ([`air.ROOM_CORRECTED_COLUMNS`]); and the watch's vibration rule's, which firmware 0.6 appended
#: after those ([`APPENDED_UNCHECKED_COLUMNS`]): an analyzer before 0.16 reports the five made the
#: room's as unknown, and one before 0.17 the vibration rule's.
CSV_COLUMNS = {
    "telemetry.csv": (TELEMETRY_KEYS, ()),
    "points.csv": (POINTS_COLUMNS, ("attempt",) + air.ROOM_SENSOR_COLUMNS + air.ROOM_CORRECTED_COLUMNS
                   + APPENDED_UNCHECKED_COLUMNS),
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
#: **README.txt's format version** (protocol.md, "Data files"; the crate's files.rs): its line
#: "propeller_prober experiment <id>, format version <n>", the first or, in a dry run, the second.
#: The analyzer reads format version 1, the only one the board has written: a README.txt naming
#: another, or none, is a file problem, as that folder's files may mean something else.
README_FORMAT_VERSION = "1"
README_FORMAT_LINE = re.compile(r"^propeller_prober experiment .*, format version (\S+)\s*$")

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
#: **Each exit status in words**, the last line the analyzer prints, so that a student need not look
#: the number up ([`exit_words`] adds what made a 1).
EXIT_WORDS = {EXIT_PASSED: "every check passed, the board's numbers trusted",
              EXIT_FAILED: "something needs looking at",
              EXIT_USAGE: "a command-line mistake, said above",
              EXIT_PARTLY_CHECKED: "nothing disagrees, but some numbers could not be checked, so the board's numbers "
                                   "are not trusted",
              EXIT_NOTHING: "nothing to analyze"}
#: **A 0 with no experiment among the inputs**, loose recordings alone: no board's number was read.
EXIT_WORDS_RECORDINGS_ALONE = "every recording read; no experiment, so no board's number to check"
#: **A ZIP file's first four bytes**, its first member's local header: a file named .zip that starts
#: with them but has no whole directory at its end was cut short, as a download stopped part way
#: leaves it ([`find_inputs`]).
ZIP_SIGNATURE = b"PK\x03\x04"
#: **The default output folder** ([`default_output_folder`]): the first input's name less its
#: extension, `_and_<n>_more` for the other inputs, and this, in the folder the analyzer runs in, so
#: that each pack's analysis keeps a folder of its own and no run overwrites another's unasked.
OUTPUT_FOLDER_ENDING = "_analysis"
#: The name for an input whose own name is empty, as a system's root is.
OUTPUT_FOLDER_FALLBACK = "input"
#: **deltas.csv's note for a dry run**, on either side: nothing turned, so a point is listed, never
#: set against the base, as the comparisons do (analysis.md, "Comparisons and verdicts").
DRY_RUN_NOTE = "dry_run"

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
#: **The report for a browser**, always beside report.md, made from it alone
#: ([`analyzer.report_html`]): the same words, tables and charts, the charts the same files in
#: charts/, so that a double-click opens it offline in any system's browser.
REPORT_HTML_FILE = "report.html"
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
#: **The owner of a chart of the whole run**, the experiments together, as [`Charts.add`] takes it:
#: an object of its own, never an experiment's id, which is always a text; and its charts' names'
#: part, `together_<NN>_<what>`.
TOGETHER = object()
CHART_NAME_TOGETHER = "together"
#: **A table longer than this many rows is folded** inside <details>, the report's only HTML, its
#: summary naming the table and its rows ([`table_markdown`]).
TABLE_ROWS_SHOWN_MOST = 40
#: **The report's headings that are not an experiment's**, the same words in every report: the
#: title, the summary's parts and the loose recordings' (`##`), an experiment's parts (`###`). An
#: experiment's own heading is told apart from each of them ([`experiment_headings`]).
REPORT_HEADINGS = ("Propeller analysis", "Inputs", "Experiments", "The experiments together", "Loose recordings",
                   "The board's numbers", "The board's report", "Files", health.HEADING, "Against speed", "Against the base",
                   "The wake's loading", "The wake", "Which is louder", "Loudness against thrust and power", "Sound per frequency",
                   "Spectra per point", "The loudest point", "The noise across the run", "The dwells and the silences",
                   vibration.HEADING, "The room", "The room's air", "The zeros", "Events", "Bring-up's checks", "The pole count", "The swap test", "The tap test",
                   "Recordings overlaid", "The strongest peaks", "Each file's spectrum")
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
#: to the report. Its own config.json keeps 32.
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
    the packs' index.json files name, what could not be read, and what was left out. `unreadable`
    counts the inputs there but unreadable, a ZIP file cut short among them, which make the exit
    status 1 even when nothing else was found."""

    def __init__(self):
        self.experiments = []
        self.recordings = []
        self.pack_bases = {}
        self.problems = []
        self.notes = []
        self.archives = []
        self.unreadable = 0

    def close(self):
        for archive in self.archives:
            archive.close()


def starts_as_zip(path):
    """**Whether a file begins as a ZIP file does**, with [`ZIP_SIGNATURE`], or, named .zip, holds no
    more than a part of it, as a download that stopped at once leaves it, empty or two bytes long:
    asked of a file that zipfile cannot read as one, whose directory at its end is missing, it tells
    a pack cut short while it was downloaded from a file that never was a pack."""
    try:
        with open(path, "rb") as file:
            start = file.read(len(ZIP_SIGNATURE))
    except OSError:
        return False
    if start == ZIP_SIGNATURE:
        return True
    return path.lower().endswith(".zip") and len(start) < len(ZIP_SIGNATURE) and ZIP_SIGNATURE.startswith(start)


def cut_zip_words(path):
    """**A ZIP file cut short, in plain words**, with what to do: the experiments page's pack is
    whole on the card, and only its copy here was cut."""
    return f"{path} is a ZIP file that is not whole, cut short while downloading: download it again"


def damaged_zip_words(path, error):
    """**A ZIP file whole in length that zipfile cannot read**, its directory damaged in a download
    or a copy, in plain words, with what to do and zipfile's own reason after."""
    return (f"{path} is a ZIP file that cannot be read, damaged while downloading or copying: download it again "
            f"({error})")


def home_expanded(path):
    """**A path typed with a ~ the shell left as it is**, as one inside quotes, "~/Downloads/pack
    (1).zip", or typed in a shell that never reads it, taken from the home folder, as it was meant;
    any other path as it is, and one that exists as typed too, as a folder named ~ would."""
    if path == "~" or path.startswith("~/") or path.startswith("~" + os.sep):
        if not os.path.exists(path):
            return os.path.expanduser(path)
    return path


def find_inputs(paths):
    """**Find every experiment and loose recording** in folders, ZIP packs and WAV files. A file that
    begins as a ZIP file and is not a whole one is a pack cut short while it was downloaded, said in
    words that say what to do, and counted as an input that could not be read."""
    inputs = Inputs()
    for path in paths:
        if os.path.isdir(path):
            walk_folder(path, inputs)
        elif os.path.isfile(path) and zipfile.is_zipfile(path):
            scan_pack(path, inputs)
        elif os.path.isfile(path) and starts_as_zip(path):
            inputs.problems.append(cut_zip_words(path))
            inputs.unreadable += 1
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
            elif name.lower().endswith(".zip") and starts_as_zip(path):
                # A pack downloaded into the folder and cut short: said, as one given alone is.
                inputs.problems.append(cut_zip_words(path))
                inputs.unreadable += 1


def scan_pack(path, inputs):
    """**A ZIP pack**: each folder in it holding an experiment's CSV files is an experiment, its WAV
    files outside those are loose (a pack of `manual`), and index.json at its root names each
    experiment's base."""
    try:
        archive = zipfile.ZipFile(path)
    except (zipfile.BadZipFile, OSError) as error:
        inputs.problems.append(damaged_zip_words(path, error))
        inputs.unreadable += 1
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
    its peak in dB of full scale. A file of one value throughout -- zeros, or a microphone stuck at
    one count, as a data line held high or low leaves it -- has no level, weighted or not, as the
    board calls such a microphone not live: the A-weighting of a constant is only its filter's
    rounding, some 10⁻³⁰ counts², which would read as a level of −230 to −380 dB SPL."""
    if len(counts) == 0:
        return {"a_weighted_db": None, "unweighted_db": None, "peak_dbfs": None}
    weighted = a_weighted(counts, rate_hz)
    centred = counts - numpy.mean(counts)
    unweighted_square = float(numpy.mean(centred * centred))
    # A constant's mean is exact, so that its centred samples are exactly 0: then no A-weighted
    # level either, whatever its filter's rounding leaves.
    weighted_square = 0.0
    if unweighted_square > 0.0:
        weighted_square = float(numpy.mean(weighted * weighted))
    peak = float(numpy.max(numpy.abs(counts)))
    return {
        "a_weighted_db": level_db(weighted_square),
        "unweighted_db": level_db(unweighted_square),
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
        unchecked = UNCHECKED_COLUMNS + APPENDED_UNCHECKED_COLUMNS
        self.unchecked_columns = {name: read_number(row.get(name)) for name in unchecked if name in header}
        #: **Each room sensor's own reading over the window** as points.csv printed it, by column, those
        #: the file has: none from a firmware before 0.4 ([`air.ROOM_SENSOR_COLUMNS`]), and each made
        #: the room's by the board, none from a firmware before 0.5 ([`air.ROOM_CORRECTED_COLUMNS`]).
        #: Kept, shown and summed over the run, never checked, as no other file holds them.
        self.room_sensor_columns = {name: read_number(row.get(name))
                                    for name in air.ROOM_SENSOR_COLUMNS + air.ROOM_CORRECTED_COLUMNS
                                    if name in header}
        self.recomputed = {}
        self.derived = {}
        #: **The window's acoustics at each microphone** ([`window_acoustics`]): its levels, its
        #: bands, its spectrum and its tones, by position; kept apart from `derived`, which
        #: analysis.json writes whole, as the bands and the spectra stay in the CSV files.
        self.acoustics = {}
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
        # README.txt's lines, for its format version ([`check_files`]); none without the file.
        self.readme_lines = None
        if "README.txt" in self.names:
            text = files.read("README.txt").decode("utf-8", errors="replace")
            self.readme_lines = text.splitlines()
            self.readme_first_line = self.readme_lines[0] if self.readme_lines else ""
        self.parameters = self.config.get("parameters") if isinstance(self.config.get("parameters"), dict) else {}
        self.points_header, points = self.read_table("points.csv")
        self.rows = [PointsRow(position + 1, row, self.points_header) for position, row in enumerate(points)]
        self.index_header, self.index_rows = self.read_table("index.csv")
        #: index.csv's files by their windows and sources, made when first asked for ([`indexed_files`]).
        self.index_files = None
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
        #: **Each microphone file's reading, by its name, made once** ([`sound_reading`]): its levels
        #: and its Welch power, which the check's levels, the loudest point, the noise map, the bands
        #: and the tones share, so that no file is read twice; each let go as soon as no later step
        #: reads it ([`release_readings`]).
        self.sound_readings = {}
        #: The spectra's frequencies, one array for every file at a rate ([`sound_reading`]).
        self.sound_frequencies = {}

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
        # The line furthest from zero, either way, as read: at the SDP810's full scale the window's
        # mean is only a bound ([`wake_bounds`]). points.csv has no such column, so it is compared
        # with nothing.
        found["wake_largest_pa"] = float(numpy.max(numpy.abs(values)))
        zero_pa = zero_value(last_zero, "wake_read_pa")
        if row.kind == "dwell" and isinstance(zero_pa, NotChecked):
            found["wake_pa"] = zero_pa
        elif row.kind == "dwell":
            found["wake_pa"] = read_pa - zero_pa if zero_pa is not None else None
        else:
            # A zero's and the silence's wake is the mean as read (protocol.md, points.csv).
            found["wake_pa"] = read_pa
    else:
        found["wake_pa"] = found["wake_deviation_pa"] = found["wake_read_pa"] = found["wake_largest_pa"] = None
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
    """**Everything the analyzer found**: each experiment's result, each loose recording's, and
    bring-up's checks on the loose recordings, None without one."""

    def __init__(self):
        self.experiments = []
        self.recordings = []
        self.bringup = None
        self.bringup_settings = None
        self.problems = []
        self.notes = []
        self.settings = {}
        self.inputs = []
        # The inputs there but unreadable ([`Inputs`]).
        self.unreadable = 0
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


def readme_format_version(lines):
    """**The format version README.txt names** (protocol.md, "Data files"): the version of its line
    "propeller_prober experiment <id>, format version <n>", the first such line; None when no line
    names one, as in a README.txt that is not the board's."""
    for line in lines:
        found = README_FORMAT_LINE.match(line)
        if found is not None:
            return found.group(1)
    return None


def check_files(experiment):
    """**index.csv against the files present**, the files protocol.md's folder holds, and the format
    README.txt names: version 1 is the only one the analyzer reads, so a README.txt naming another,
    or none, is a problem with the folder, as its files may mean something else."""
    for name in EXPECTED_FILES:
        # config.json read from config.json.new is named once, where it was read.
        if name not in experiment.names and not (name == "config.json" and experiment.config_source):
            experiment.problems.append(f"{name} is missing")
    if experiment.readme_lines is not None:
        version = readme_format_version(experiment.readme_lines)
        if version is None:
            experiment.problems.append(f"README.txt names no format version, where the board's names format version "
                                       f"{README_FORMAT_VERSION}: a folder the board did not write, or a README.txt "
                                       "changed since")
        elif version != README_FORMAT_VERSION:
            experiment.problems.append(f"README.txt says format version {version}, where this analyzer reads format "
                                       f"version {README_FORMAT_VERSION}: the folder's files may mean something else, "
                                       "and need an analyzer that reads that format")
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
    """**The file of a window's recording**: index.csv's row for it, the first one naming its window
    and its source ([`indexed_files`]), else protocol.md's name if that file is there; None when
    there is none. `position` None for the vibration."""
    source = "vibration" if position is None else position
    if not row.has_window():
        # An empty window would match index.csv's rows with empty windows: none is this row's.
        return None
    name = indexed_files(experiment).get((row.start_us, row.end_us, source))
    if name is not None:
        return name if name in experiment.names else None
    name = expected_audio_name(row, position)
    return name if name in experiment.names else None


def indexed_files(experiment):
    """**index.csv's files by their windows and sources**: (start_us, end_us, the microphone or
    `vibration`) to the file the first row naming them gives, read once for the experiment. A run of
    a thousand dwells asks for a file some ten thousand times, and walking index.csv's thousands of
    rows each time, its numbers read again, took longer than everything else the analyzer does."""
    if experiment.index_files is None:
        found = {}
        for entry in experiment.index_rows:
            key = (whole_number(entry.get("start_us")), whole_number(entry.get("end_us")),
                   entry.get("microphone", "").strip())
            # The first row naming a window and a source stands, as the rows were walked in order.
            if key not in found:
                found[key] = entry.get("file", "").strip()
        experiment.index_files = found
    return experiment.index_files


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
        # Kept as unread, so that the acoustics never read it again ([`sound_reading`]).
        experiment.sound_readings[name] = {"levels": None, "spectrum": None, "why": "unread"}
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
    # The levels from the file's one reading, its Welch power worked out with them for the acoustics.
    levels = sound_reading(experiment, name, wav)["levels"]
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


def recompute_windows(experiment, result):
    """**Every window's means worked out again from telemetry.csv** ([`recompute_window`]), each row
    against the last zero of its own boot before it, as the board reckons it (decision D2), its
    boot as [`place_rows`] placed it: each row's `recomputed` and `worked_out`, and in `result`'s
    comparisons each window's `throttle_limited` flag held to its lines. [`analyze_experiment`]
    runs it, and [`zero_rule_trial`] on a copy of the experiment ([`trial_copy`])."""
    telemetry = experiment.telemetry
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


#: **A dwell's numbers from the zero line** ([`zero_line`]), by the quantity of points.csv each
#: stands in for under the rule "line".
ZERO_LINE_HELD = (("thrust_g", "thrust_zero_line_g"), ("power_less_idle_w", "power_less_idle_zero_line_w"),
                  ("wake_pa", "wake_zero_line_pa"))


def zero_rule_counts(experiment, rule):
    """**points.csv's numbers that a zero changes, held to one rule**: how many of
    [`ZERO_QUANTITIES`] are compared and how many of them disagree, each window's as the check
    would take it under `rule`, a dwell's from the zero line under "line" where the files give a
    value ([`ZERO_LINE_HELD`]), every other row as worked out against the last zero."""
    compared = 0
    disagreeing = 0
    line_values = dict(ZERO_LINE_HELD)
    for row in experiment.rows:
        for quantity in ZERO_QUANTITIES:
            if quantity not in row.columns or quantity not in row.recomputed:
                continue
            value = row.recomputed[quantity]
            if rule == "line" and row.kind == "dwell" and row.has_window() and not isinstance(value, NotChecked):
                value = row.derived.get(line_values[quantity])
            entry = compare(experiment, row, quantity, row.board.get(quantity), value)
            if entry["verdict"] in ("agrees", "disagrees"):
                compared += 1
            if entry["verdict"] == "disagrees":
                disagreeing += 1
    return {"compared": compared, "disagree": disagreeing}


def trial_copy(experiment):
    """**A copy of an experiment for a trial** ([`zero_rule_trial`]): its files, config.json and
    telemetry.csv's columns shared, as nothing a trial does writes them; its rows made again from
    points.csv's cells as read, and its notes and problems its own, so that whatever the trial
    finds, the experiment itself is left as it was. `copy.copy` copies the object alone, each of its
    members the very same object as the original's, until one is set again, as these are."""
    trial = copy.copy(experiment)
    trial.rows = [PointsRow(row.number, row.row, experiment.points_header) for row in experiment.rows]
    trial.notes = []
    trial.problems = []
    trial.boot_starts = set()
    return trial


def zero_rule_trial(experiment):
    """**Which zero points.csv was reckoned from** (protocol.md, Steps and points.csv): the numbers a
    zero changes ([`ZERO_QUANTITIES`]) worked out again from telemetry.csv and compared under each
    rule, on a copy of the experiment ([`trial_copy`]), so that the trial leaves the experiment
    itself as it was and reads no recording. The board writes each row against the last zero
    (decision D2); a board holding each leg's rows until its closing zero would write them from the
    zero line. The rows are placed in their boots once, as the board writes them, in the order their
    windows ended, and the same numbers held to each rule: a row that order cannot place, as a board
    writing a leg's closing zero first might leave across a reset, is compared under neither, and the
    check under the rule found then places the rows by that rule's own order.

    Returns {"option": "auto", "used": the rule the check then holds points.csv to, "found": "last"
    or "line" when only that rule's numbers all agree, "both" when both rules' do, "neither" when
    neither's do, "none" when no number a zero changes could be compared; "last" and "line": each
    rule's {"compared", "disagree"} ([`zero_rule_counts`])}. "both", "neither" and "none" use "last",
    as the board writes it."""
    trial = trial_copy(experiment)
    place_rows(trial, ordered=True)
    recompute_windows(trial, {"comparisons": []})
    zero_line(trial)
    counts = {rule: zero_rule_counts(trial, rule) for rule in ZERO_RULES}
    last, line = counts["last"], counts["line"]
    if last["compared"] == 0 and line["compared"] == 0:
        found = "none"
    elif last["disagree"] == 0 and line["disagree"] == 0:
        found = "both"
    elif last["disagree"] == 0:
        found = "last"
    elif line["disagree"] == 0:
        found = "line"
    else:
        found = "neither"
    used = "line" if found == "line" else "last"
    return {"option": AUTO_ZERO_RULE, "used": used, "found": found, "last": last, "line": line}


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
    recompute_windows(experiment, result)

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

    # The zero at the top's turn, and with none, each sweep whose zeros either side drifted apart.
    result["turn_zero"] = turn_zero_outcome(experiment)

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
    # The room's air in each window, which the wake's correction below takes its pressure from;
    # then the zero line; then the wake's loading, from the zero line's thrust and wake.
    window_air(experiment)
    zero_line(experiment)
    result["wake"] = wake_outcome(experiment)
    if zero_rule == "line":
        for row in experiment.rows:
            if row.kind != "dwell" or not row.has_window():
                continue
            for quantity, derived in ZERO_LINE_HELD:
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


def top_turn_zero(config):
    """**Whether each sweep stopped for a zero at its top's turn**, config.json's
    `sweep.top_turn_zero` (protocol.md, Steps): True for "yes", and for a file from before the
    choice, which has no such member and zeroed at every turn; False for "no", the motor having run
    straight on from the up leg into the down leg; None for anything else, which the board never
    writes."""
    sweep = member_object(config, "sweep")
    if "top_turn_zero" not in sweep:
        return True
    value = sweep.get("top_turn_zero")
    if value == "yes":
        return True
    if value == "no":
        return False
    return None


def turn_zero_outcome(experiment):
    """**The zero at the top's turn, and the drift a sweep without one spreads** (protocol.md, Steps
    and points.csv): {"top_turn_zero": True, False or None ([`top_turn_zero`]), "spread": the sweeps
    whose zeros either side are more than [`ZERO_DRIFT_G`] apart by the analyzer's own cell means
    ([`zero_spreads`]), each {"sweep", "attempt", "apart_g"}, in points.csv's order}. A sweep is
    listed only with no zero at the turn, and only when it ran on into a down leg, a down dwell of
    its sweep and attempt in points.csv: then nothing between its zero before and its zero after
    caught where the drift came, the last zero before the down leg is the zero before the up leg,
    and the zero line spreads the drift straight across both legs. A sweep with no down leg -- its
    offset past the top, or the range rule's turn before its first dwell -- came down to its zero
    after as it would with a zero at the turn, and is not listed; nor is a zero after that could
    not be worked out, or a sweep with no cell mean. An option neither yes nor no lists none."""
    option = top_turn_zero(experiment.config)
    spread = []
    if option is not False:
        return {"top_turn_zero": option, "spread": spread}
    # The (sweep, attempt) pairs that ran on into a down leg: a set, as only membership is asked.
    ran_on = set()
    for row in experiment.rows:
        if row.kind == "dwell" and row.leg == "down":
            ran_on.add((row.sweep, row.attempt))
    for row, apart in zero_spreads(experiment):
        if (row.sweep, row.attempt) not in ran_on:
            continue
        if isinstance(apart, float) and apart > ZERO_DRIFT_G:
            spread.append({"sweep": row.sweep, "attempt": row.attempt, "apart_g": apart})
    return {"top_turn_zero": option, "spread": spread}


def zero_line(experiment):
    """**The zero line** (protocol.md, "Steps"): straight from each zero to the next, so a dwell's
    thrust, idle draw and wake are reckoned from the zeros on either side, interpolated at the
    window's middle. points.csv reckons each row from the last zero alone (decision D2), which the
    check compares; this is the analyzer's own, and what the charts draw. The zeros are chosen by
    their windows' times within the dwell's boot, not by the file's order, as a board holding a
    leg's rows may write its closing zero first; the zero after must be of the dwell's own sweep and
    attempt, so that no line runs across a stop and its inspection. A sweep with no zero at its turn
    (`top_turn_zero` no) has its zero before and its zero after alone, and the line runs straight
    between them under both its legs. A dwell after the last zero, as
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
                                "wake_zero_line_pa": unknown, "wake_corrected_pa": None, "thrust_zero_step_g": None})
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
        # How far the cell's zero moved between the two zeros the line runs between: the most the
        # thrust's zero can be off at this dwell, had the drift come as a step ([`air.ratio_least_pa`]).
        row.derived["thrust_zero_step_g"] = zero_step_g(before, after, counts_per_gram)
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
        # The wake's pressure as the room's air makes it: × 966 ÷ p, p the window's pressure in hPa
        # ([`window_air`]): the BMP280's with its offset from a weather station (config.json's
        # calibration.room_pressure_offset_pa), else standard pressure, which `density_from` names.
        wake_pa = row.derived["wake_zero_line_pa"]
        pressure_pa = row.derived.get("air_pressure_pa")
        if isinstance(wake_pa, float) and isinstance(pressure_pa, float):
            # Multiplied first, then divided, as before the air module: the same double to the last digit.
            row.derived["wake_corrected_pa"] = wake_pa * SDP810_CALIBRATION_HPA / (pressure_pa / 100.0)
        else:
            row.derived["wake_corrected_pa"] = None
        # Thrust per watt: the drive's g/W, read against thrust (analysis.md), over the power less
        # the ESC's idle draw (readme.md), both from the zero line. Either missing gives none;
        # either unknown, the other there, leaves g/W unknown too.
        row.derived["grams_per_watt"] = grams_per_watt(row.derived["thrust_zero_line_g"],
                                                       row.derived["power_less_idle_zero_line_w"])


def room_temperature_offset(experiment):
    """**The room's temperature less the SHT45's that the board added**, in °C: config.json's
    calibration.room_temperature_offset_c, as the experiment ran with it; 0 for a file from before
    the offset, or one whose offset is none (null, which is what the board records for one it
    refused). The board applied it before writing points.csv's room_temperature_c, its humidity
    moved to that temperature (crates/experiment's air.rs), so the analyzer only names it, and never
    adds it to those columns again."""
    calibration = experiment.config.get("calibration")
    if not isinstance(calibration, dict):
        return 0.0
    offset_c = number(calibration.get("room_temperature_offset_c"))
    return 0.0 if offset_c is None else offset_c


def room_temperature_words(experiment):
    """**The report's fact on the room's temperature**, said only when the board corrected it:
    "the SHT45's plus -3 °C (config.json's calibration.room_temperature_offset_c): points.csv's
    room_temperature_c and room_humidity_percent are the room's, as the board corrected them"; None
    for an offset of 0, or none. **From firmware 0.5 on, the part that gave it** is read from the
    windows ([`room_temperature_sources`]): the SHT45's as before where it gave every window's, the
    BMP280's with its own offset where the SHT45 was silent throughout, both where it was silent in
    some windows, and None where neither gave any; a folder without the parts made the room's reads
    exactly as analyzer 0.15 read it."""
    offset_c = room_temperature_offset(experiment)
    sources = room_temperature_sources(experiment)
    sht45 = f"the SHT45's plus {offset_c:g} °C ({literal('calibration.room_temperature_offset_c')} in config.json)"
    said = "points.csv's room temperature and humidity are the room's, as the board corrected them"
    if sources is None:
        # Before firmware 0.5: the SHT45's alone, said only with an offset, as before.
        if offset_c == 0:
            return None
        return f"{sht45}: {said}"
    sht45_windows = sources["SHT45"]
    bmp280_windows = sources["BMP280"]
    if bmp280_windows == 0:
        # The SHT45's in every window that had one, or no window with one: as before, said only
        # with an offset, and nothing where no part gave the room's temperature.
        if offset_c == 0 or sht45_windows == 0:
            return None
        return f"{sht45}: {said}"
    offset = temperature_offsets(experiment)["BMP280"]
    bmp280 = "the BMP280's own, no offset set"
    if offset:
        bmp280 = f"the BMP280's plus {offset:g} °C ({literal('calibration.bmp280_temperature_offset_c')} in config.json)"
    if sht45_windows == 0:
        # The SHT45 silent in every window: the BMP280's throughout, and no humidity to name.
        return (f"{bmp280}, the SHT45 silent throughout: points.csv's room temperature is the room's, as the board "
                "corrected it")
    if offset_c == 0:
        sht45 = "the SHT45's own, no offset set"
    windows = room_sensors_summary(experiment)["corrected"]["windows"]
    return f"{sht45}, or in {bmp280_windows} of the {windows} windows, the SHT45 silent, {bmp280}: {said}"


def temperature_offsets(experiment):
    """**Each room sensor's temperature offset as config.json says the board used it**, by the
    part's name, "SHT45", "BMP280" and "AHT20" ([`air.CORRECTED_SENSORS`]), each in °C, None for one
    none set -- missing, `null`, which the board records for one it refused, or not a number. Read
    by the board's rule, as [`room_temperature_offset`] reads the SHT45's: a number, or a text that
    holds one, as a hand may write it and the board takes it (its config.rs). Named, never added:
    the board added each before writing points.csv's columns made the room's."""
    calibration = member_object(experiment.config, "calibration")
    return {name: number(calibration.get(member)) for name, member, *_ in air.CORRECTED_SENSORS}


def corrected_recorded(experiment):
    """**Whether points.csv has each part made the room's**, as from firmware 0.5 on
    ([`air.ROOM_CORRECTED_COLUMNS`]): a folder without them is read exactly as analyzer 0.15 read it."""
    header = experiment.points_header or []
    for name in air.ROOM_CORRECTED_COLUMNS:
        if name in header:
            return True
    return False


def room_sensors_summary(experiment):
    """**Each room sensor's own reading over the run, beside the room's** ([`air.room_sensors`]): every
    window points.csv gives one, its room's temperature and humidity and each part's own, with the
    offset the board applied ([`room_temperature_offset`]); `recorded` only when points.csv has the
    parts' own columns, which a folder from a firmware before 0.4 lacks. **`corrected`**, each part
    made the room's by the board beside the offset config.json names ([`air.corrected_sensors`]), only
    when points.csv has those columns, from firmware 0.5 on; None otherwise, the rest as before."""
    header = experiment.points_header or []
    recorded = False
    for name in air.ROOM_SENSOR_COLUMNS:
        if name in header:
            recorded = True
    windows = []
    for row in experiment.rows:
        if not row.has_window():
            continue
        window = {name: row.unchecked_columns.get(name) for name in air.ROOM_COLUMNS}
        window.update(row.room_sensor_columns)
        windows.append(window)
    found = air.room_sensors(windows, room_temperature_offset(experiment), recorded)
    found["corrected"] = None
    if corrected_recorded(experiment):
        found["corrected"] = air.corrected_sensors(windows, temperature_offsets(experiment))
    return found


def room_temperature_sources(experiment):
    """**How many windows had the room's temperature from each part**, from firmware 0.5 on, by the
    windows' own columns ([`air.room_temperature_from`]): {"SHT45": n, "BMP280": m}, a window with
    neither in no count. None for a folder without the parts made the room's, from a firmware before
    0.5, whose room's temperature was the SHT45's alone and is read as analyzer 0.15 read it."""
    corrected = room_sensors_summary(experiment)["corrected"]
    if corrected is None:
        return None
    return corrected["room_from"]


def bmp280_room_windows(experiment):
    """**How many windows had the room's temperature from the BMP280**, the SHT45 silent in them
    ([`room_temperature_sources`]): 0 for a folder without the parts made the room's, from a
    firmware before 0.5, whose room's temperature was the SHT45's alone."""
    sources = room_temperature_sources(experiment)
    if sources is None:
        return 0
    return sources["BMP280"]


def typed_temperature_from(experiment):
    """**config.json's `room_temperature_from`**, the part its `room_temperature_c` came from at
    Start, as firmware 0.5 writes it: "SHT45", "BMP280" or "typed"; None for a file without it, or
    with anything but a text there."""
    value = experiment.config.get("room_temperature_from")
    if isinstance(value, str):
        return value
    return None


def zero_step_g(before, after, counts_per_gram):
    """**How far the cell's zero moved from one zero to the next**, in g: |the later zero's cell
    mean − the earlier's| ÷ |counts_per_gram| ([`zero_line`]); None without both zeros, either's
    cell mean as a number, or a calibration."""
    if before is None or after is None or not counts_per_gram:
        return None
    first = before.recomputed.get("cell_mean")
    second = after.recomputed.get("cell_mean")
    if not isinstance(first, float) or not isinstance(second, float):
        return None
    return abs(second - first) / abs(counts_per_gram)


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


# --- the room's air and the wake's loading (doc/analysis.md, "Thrust and efficiency") ----------------


def pressure_offset_pa(experiment):
    """**The BMP280's offset from a weather station**, config.json's
    `calibration.room_pressure_offset_pa`, in Pa: 0 until bring-up has checked it, and 0 for a
    member missing or not a number."""
    offset = json_number(member_object(experiment.config, "calibration").get("room_pressure_offset_pa"))
    return offset if offset is not None else 0.0


def window_air(experiment):
    """**Each window's air** (doc/analysis.md, "Thrust and efficiency"; [`air.room_air`]): from
    points.csv's room columns, the means of the BMP280's and the SHT45's reads inside the window,
    the pressure with the BMP280's offset ([`pressure_offset_pa`]); each one missing replaced alone,
    the temperature by config.json's `room_temperature_c`, typed at setup or read at Start. Each
    row's `derived` gains `air_pressure_pa`, `air_temperature_c` and `air_humidity_percent`, each as
    used, `density_kg_m3` and `density_from`, "measured" or the replacements' words; a window with
    none of the three is given the replacements alone, as a file without the room's columns has."""
    offset_pa = pressure_offset_pa(experiment)
    typed_c = json_number(experiment.config.get("room_temperature_c"))
    for row in experiment.rows:
        columns = row.unchecked_columns
        found = air.room_air(columns.get("room_pressure_pa"), columns.get("room_temperature_c"),
                             columns.get("room_humidity_percent"), offset_pa, typed_c)
        row.derived.update({"air_pressure_pa": found["pressure_pa"], "air_temperature_c": found["temperature_c"],
                            "air_humidity_percent": found["humidity_percent"],
                            "density_kg_m3": found["density_kg_m3"], "density_from": found["from"]})


def warning_moments(experiment, code):
    """**Each warning of `code` in events.csv, placed in its run of telemetry.csv's lines**: a list
    of (the run, counted from 0, and its time_us by that boot's clock). events.csv splits into boots
    at each `boot` row, and the boots that wrote lines are the first and each later one with a
    retry ([`boots_from_events`]), in order, as telemetry.csv's runs are; where the two counts
    disagree, a later boot's warning is placed in no run, as no window could be told for it."""
    groups = [[]]
    for event in experiment.events:
        if event.get("kind", "").strip() == "boot":
            groups.append([])
        else:
            groups[-1].append(event)
    wrote = []
    for number_of_boot, group in enumerate(groups):
        retried = False
        for event in group:
            if event.get("kind", "").strip() == "event" and re.search(r"\bkind=retry\b", event.get("text", "")):
                retried = True
        # The first boot always wrote; a later one only with its retry.
        wrote.append(number_of_boot == 0 or retried)
    sure = sum(1 for each in wrote if each) == len(experiment.telemetry.segments)
    moments = []
    run = -1
    for boot_wrote, group in zip(wrote, groups):
        if boot_wrote:
            run += 1
        for event in group:
            if event.get("kind", "").strip() != "warning":
                continue
            # `\b` on either side: the code as a whole word, never the start of a longer one.
            if not re.search(rf"\bcode={re.escape(code)}\b", event.get("text", "")):
                continue
            time_us = number(event.get("time_us"))
            if time_us is None or not boot_wrote:
                continue
            if run == 0 or sure:
                moments.append((run, time_us))
    return moments


def wake_bounds(experiment):
    """**The windows whose wake is only a bound** (protocol.md, `wake_full_scale`): a read beyond the
    SDP810's ±500 Pa rails its output near ±546 Pa, so the window's mean is then a bound, at least
    what it reads. A window is one when a line of telemetry.csv in it reads beyond ±500 Pa, or a
    `wake_full_scale` warning came inside it in its own boot: the warning catches a single read past
    the range that its line's mean of three reads hides. Each row's `derived` gains `wake_bound`,
    True or False where it has a wake, None where it has none."""
    moments = warning_moments(experiment, "wake_full_scale")
    for row in experiment.rows:
        largest = row.recomputed.get("wake_largest_pa")
        if not isinstance(largest, float):
            row.derived["wake_bound"] = None
            continue
        bound = largest > air.WAKE_FULL_SCALE_PA
        if row.has_window() and row.segment is not None:
            for run, time_us in moments:
                if run == row.segment and row.start_us <= time_us <= row.end_us:
                    bound = True
        row.derived["wake_bound"] = bound


def propeller_diameter(experiment):
    """**The propeller's diameter**, config.json's `propeller.diameter_mm`, in mm, or None: a
    baseline has none, and a member missing, not a number or not above zero is none."""
    diameter = json_number(member_object(experiment.config, "propeller").get("diameter_mm"))
    if diameter is None or diameter <= 0:
        return None
    return diameter


def mouth_place(experiment):
    """**The mouth's place**, (its distance from the motor's axis, its height above the base, the
    words for where they came from), in mm: config.json's `stand.wake_radius_mm` and
    `stand.wake_height_mm`, as measured at bring-up or written by `save`; a member missing or not a
    number replaced by stand.md's place, from tools/stand.py itself ([`air.stand_mouth`]), as the
    board takes it."""
    stand_member = member_object(experiment.config, "stand")
    radius = json_number(stand_member.get("wake_radius_mm"))
    height = json_number(stand_member.get("wake_height_mm"))
    if radius is not None and height is not None:
        return radius, height, "config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`"
    stand_radius, stand_height = air.stand_mouth()
    if radius is None and height is None:
        return stand_radius, stand_height, "stand.md's place, as config.json gives none"
    if radius is None:
        return (stand_radius, height, "stand.md's distance from the axis, as config.json gives none, and its "
                                      "`stand.wake_height_mm`")
    return radius, stand_height, "config.json's `stand.wake_radius_mm`, and stand.md's height, as it gives none"


def pushes(experiment):
    """**Whether the propeller pushes** (protocol.md, Steps: turned the wrong way for its blades, its
    thrust below zero, `pushing`): the thrust from the zero line of its settled point at the greatest
    measured speed is below zero ([`settled_along`]), as the plan's net lift takes the sign. False
    without a settled point with both."""
    points = settled_along(experiment, "rpm", load_of(experiment, "thrust_g"))
    if not points:
        return False
    # sorted by the speed, so the last is the top's.
    return points[-1][2] < 0


#: **The wake's states** ([`wake_outcome`]), as wake.csv's `wake_state` gives them.
WAKE_STATES = ("reads", "zero", "pushing", "dry", "none")


def wake_outcome(experiment):
    """**The wake's pressure and the local loading** (doc/analysis.md, "Thrust and efficiency",
    "Local loading"): the SDP810's reading less its zero line, × 966 ÷ p ([`zero_line`],
    [`window_air`]), is the total-pressure rise at the mouth, the local loading of the ring of the
    disc that air came through ([`air.sampled_ring`]); its **ratio** to the average loading, thrust
    over the disc's area, is that ring's share.

    Each dwell's `derived` gains `wake_bound` ([`wake_bounds`]), `average_loading_pa` (a propeller's
    that turned, with a diameter and a thrust; below zero where it pushed) and
    `local_loading_ratio`, each None where it has none. A ratio is given only where the average
    loading is at least [`air.ratio_least_pa`] for its sweep: four times the larger of the wake's
    zero, ±0.5 Pa, and the cell's, the largest step between one of the sweep's zeros and the next,
    so that neither zero alone moves it by more than a quarter. Returns a dict:

    - `state` ([`WAKE_STATES`]): "dry" for a dry run, which turns nothing; "none" without a wake's
      reading at any dwell; "pushing" for a propeller whose top settled point's thrust is below zero
      ([`pushes`]), its slipstream leaving upward, away from the mouth, which then sits in its
      inflow; "zero" when every dwell's wake lies within ±0.5 Pa of its zero line, bring-up's
      tolerance at the zeros ([`air.WAKE_ZERO_PA`]) -- for a propeller only where its greatest
      average loading is at least 2 Pa, so that a ring loaded at a quarter of the average would read
      -- as a probe lifted out of the wake reads, as for the quietest acoustic runs; "reads"
      otherwise;
    - `sensor`, config.json's `wake_sensor`; `diameter_mm`; the mouth's place (`radius_mm`,
      `height_mm`, `place_from`, [`mouth_place`]) and the `ring` it samples, only for a propeller
      whose wake reads, with a diameter: a lifted probe, a pushing propeller and a baseline sample
      no ring of a disc;
    - `loading`: whether the ratio is worked out, and `why_not` in words where it is not: a dry run
      turns nothing, a baseline makes no thrust, no wake's reading, no diameter, a propeller that
      pushes, a wake reading zero throughout, or no thrust, the cell not read;
    - `zeros`: each sweep's largest step between its zeros, {"sweep", "attempt", "step_g", "step_pa",
      the step as an average loading on this disc, "least_pa", the least average loading its ratios
      are given at, "drift", whether its zero after is flagged `zero_drift`}, with a ratio worked
      out; and `light`, how many dwells had no ratio for being under it;
    - `bounds`, how many dwells' wakes are bounds; `points`, each settled point's ([`wake_points`]);
      `sweeps`, each sweep's ratio, the run's and their spread ([`wake_sweeps`])."""
    wake_bounds(experiment)
    diameter = propeller_diameter(experiment)
    radius, height, place_from = mouth_place(experiment)
    dwells = [row for row in experiment.rows if row.kind == "dwell" and row.has_window()]
    propeller = experiment.kind != "baseline" and not experiment.dry_run
    # Each dwell's average loading first: a propeller's that turned, with a diameter, signed, so that
    # a push is below zero and never read as a load.
    for row in dwells:
        thrust = chart_value(row, "thrust_g", experiment)
        if propeller and diameter is not None and thrust is not None:
            row.derived["average_loading_pa"] = air.average_loading(thrust, diameter)
        else:
            row.derived["average_loading_pa"] = None
    wakes = []
    loadings = []
    for row in dwells:
        if isinstance(row.derived.get("wake_zero_line_pa"), float):
            wakes.append(row.derived["wake_zero_line_pa"])
        if isinstance(row.derived.get("average_loading_pa"), float):
            loadings.append(row.derived["average_loading_pa"])
    zero_throughout = bool(wakes) and all(abs(value) <= air.WAKE_ZERO_PA for value in wakes)
    # The state, each guard in turn: the first that holds names it.
    if experiment.dry_run:
        state = "dry"
    elif not wakes:
        state = "none"
    elif propeller and pushes(experiment):
        state = "pushing"
    elif zero_throughout and (not loadings or max(loadings) >= air.RATIO_LOADING_LEAST_PA):
        state = "zero"
    else:
        state = "reads"
    ring = None
    if propeller and state == "reads" and diameter is not None:
        ring = air.sampled_ring(radius, height, diameter)
    # Why no ratio is worked out: the first reason that holds, in the report's words.
    why_not = None
    if experiment.dry_run:
        why_not = "a dry run turns nothing"
    elif experiment.kind == "baseline":
        why_not = "a baseline makes no thrust, and its wake is the motor's own"
    elif state == "none":
        why_not = "no dwell has the wake's pressure"
    elif diameter is None:
        why_not = "config.json gives the propeller no diameter, so the disc has no area"
    elif state == "pushing":
        why_not = ("the propeller pushes: its slipstream leaves upward, away from the mouth, which sits in its inflow "
                   "below the disc")
    elif state == "zero":
        why_not = "the wake reads zero throughout"
    elif not loadings:
        why_not = "the cell was not read, so the disc's loading is unknown"
    # Each sweep's largest step between its zeros, from the steps under its dwells ([`zero_line`]),
    # keyed by (sweep, attempt), as an attempt after a stop has zeros of its own.
    steps = {}
    for row in dwells:
        step = row.derived.get("thrust_zero_step_g")
        if isinstance(step, float):
            key = (row.sweep, row.attempt)
            steps[key] = max(step, steps.get(key, 0.0))
    # Whether each sweep's zero after carries `zero_drift`, as points.csv flags it.
    drifted = set()
    for row in experiment.rows:
        if row.kind == "zero_after" and "zero_drift" in row.flags:
            drifted.add((row.sweep, row.attempt))
    zeros = []
    if diameter is not None and why_not is None:
        for (sweep, attempt), step in steps.items():
            zeros.append({"sweep": sweep, "attempt": attempt, "step_g": step,
                          "step_pa": air.average_loading(step, diameter),
                          "least_pa": air.ratio_least_pa(step, diameter), "drift": (sweep, attempt) in drifted})
    least_by_sweep = {(entry["sweep"], entry["attempt"]): entry["least_pa"] for entry in zeros}
    light = 0
    for row in dwells:
        row.derived["local_loading_ratio"] = None
        wake = row.derived.get("wake_corrected_pa")
        loading = row.derived.get("average_loading_pa")
        if why_not is not None or not isinstance(wake, float) or not isinstance(loading, float):
            continue
        # A sweep with no step known, its zeros not both read, is held to the wake's zero alone.
        least = least_by_sweep.get((row.sweep, row.attempt), air.RATIO_LOADING_LEAST_PA)
        if loading < least:
            light += 1
            continue
        row.derived["local_loading_ratio"] = wake / loading
    points = wake_points(experiment)
    return {"sensor": experiment.config.get("wake_sensor") or None, "state": state, "diameter_mm": diameter,
            "radius_mm": radius, "height_mm": height, "place_from": place_from, "ring": ring,
            "loading": why_not is None, "why_not": why_not, "zeros": zeros, "light": light,
            "bounds": sum(1 for row in dwells if row.derived.get("wake_bound")),
            "points": points, "sweeps": wake_sweeps(experiment, points)}


#: **A settled point's wake and air**, each the mean of its settled dwells' values that have one:
#: the name in [`wake_points`]' dict, wake.csv's and analysis.json's, and the dwell's own, a derived
#: value or one worked out from telemetry.csv, None for the thrust as the charts take it. The ratio
#: is not among them: a point's is its wakes summed over its average loadings summed
#: ([`ratio_of_sums`]).
WAKE_POINT_MEANS = (("thrust_g", None), ("wake_zero_line_pa", "wake_zero_line_pa"),
                    ("wake_corrected_pa", "wake_corrected_pa"), ("wake_deviation_pa", "wake_deviation_pa"),
                    ("air_pressure_pa", "air_pressure_pa"), ("air_temperature_c", "air_temperature_c"),
                    ("air_humidity_percent", "air_humidity_percent"), ("density_kg_m3", "density_kg_m3"),
                    ("average_loading_pa", "average_loading_pa"))


def dwell_wake_value(experiment, row, name):
    """**A dwell's value of `name`** for the wake's tables ([`WAKE_POINT_MEANS`]): with `name` None,
    its thrust as the charts take it; else its derived value, or the one worked out from
    telemetry.csv; None where it has none."""
    if name is None:
        return chart_value(row, "thrust_g", experiment)
    value = row.derived.get(name, row.recomputed.get(name))
    return value if isinstance(value, float) else None


def spread_percent(low, high, mean):
    """**A spread across sweeps in %**: (the greatest − the least) ÷ the mean's size × 100; None
    without both ends, or with a mean of 0."""
    if low is None or high is None or mean is None or mean == 0:
        return None
    return 100.0 * (high - low) / abs(mean)


def ratio_of_sums(rows):
    """**The local loading's ratio over several dwells** (doc/analysis.md, "Local loading"): their
    wakes summed over their average loadings summed, Σ wake ÷ Σ (T ÷ A), over those that have a
    ratio ([`wake_outcome`]), so that each dwell counts by its load: a light dwell, whose thrust's
    zero moves its own ratio most, moves the sum least. None when none has one."""
    wake_sum = 0.0
    loading_sum = 0.0
    for row in rows:
        if not isinstance(row.derived.get("local_loading_ratio"), float):
            continue
        wake_sum += row.derived["wake_corrected_pa"]
        loading_sum += row.derived["average_loading_pa"]
    if loading_sum <= 0:
        return None
    return wake_sum / loading_sum


def wake_points(experiment):
    """**Each settled point's wake, loading and air** (doc/analysis.md, "Local loading"): its settled
    dwells -- each target's over its legs and sweeps, as [`settled_points`] pools them -- in the
    order of their mean speed; for each, the mean of the dwells' [`WAKE_POINT_MEANS`], its ratio
    ([`ratio_of_sums`]), the SDP810's correction at its mean pressure where it has a wake, whether
    any dwell's wake is a bound, the air's sources (`density_from`), and across the sweeps, with two
    or more, the least and the greatest of each sweep's wake and ratio (`wake_corrected_pa_low`,
    `wake_corrected_pa_high`, `local_loading_ratio_low`, `local_loading_ratio_high`) and the
    ratio's spread in % (`local_loading_ratio_spread_percent`)."""
    by_target = {}
    for row in experiment.rows:
        if not is_settled(row):
            continue
        speed = chart_value(row, "rpm", experiment)
        if speed is None:
            continue
        by_target.setdefault(row.target_rpm, []).append((row, speed))
    points = []
    for target, found in by_target.items():
        rows = [row for row, _ in found]
        point = {"target_rpm": target, "rpm": sum(speed for _, speed in found) / len(found), "dwells": len(rows),
                 "sweeps": len({row.sweep for row in rows})}
        for name, source in WAKE_POINT_MEANS:
            point[name] = mean_of([dwell_wake_value(experiment, row, source) for row in rows])
        point["local_loading_ratio"] = ratio_of_sums(rows)
        # The correction only where there is a wake to correct: without the SDP810 it would be a
        # factor applied to nothing.
        point["correction"] = None
        if point["air_pressure_pa"] is not None and point["wake_corrected_pa"] is not None:
            point["correction"] = air.wake_factor(point["air_pressure_pa"])
        point["bound"] = any(row.derived.get("wake_bound") for row in rows)
        # The air's sources, each named once, in the order the dwells give them: a dict keeps the
        # order its keys were added in, and a key added again stays where it was.
        sources = {}
        for row in rows:
            sources[row.derived.get("density_from") or air.MEASURED] = True
        point["density_from"] = "; ".join(sources)
        # Each sweep's rows, legs and attempts pooled: its mean wake, and its ratio of sums.
        by_sweep = {}
        for row in rows:
            by_sweep.setdefault(row.sweep, []).append(row)
        wakes = []
        ratios = []
        for sweep_rows in by_sweep.values():
            wake = mean_of([dwell_wake_value(experiment, row, "wake_corrected_pa") for row in sweep_rows])
            if wake is not None:
                wakes.append(wake)
            ratio = ratio_of_sums(sweep_rows)
            if ratio is not None:
                ratios.append(ratio)
        for name, values in (("wake_corrected_pa", wakes), ("local_loading_ratio", ratios)):
            point[f"{name}_low"] = min(values) if len(values) >= 2 else None
            point[f"{name}_high"] = max(values) if len(values) >= 2 else None
        point["local_loading_ratio_spread_percent"] = spread_percent(
            point["local_loading_ratio_low"], point["local_loading_ratio_high"], point["local_loading_ratio"])
        points.append(point)
    return sorted(points, key=lambda point: point["rpm"])


def wake_sweeps(experiment, points):
    """**Each sweep's loading ratio, the run's, and their spread** (bringup.md, "The cage's effect":
    the ratio "the same from sweep to sweep within a few percent"): each a ratio of sums
    ([`ratio_of_sums`]) over the settled dwells that have a ratio and whose wake is no bound -- a
    bound is only at least what it reads -- at the targets at which every sweep has one, legs and
    attempts pooled, so that the sweeps are set against each other at the same speeds; with one
    sweep, or no target shared, over each sweep's own. The run's ratio is the same sum over every
    sweep's dwells so chosen. Returns {"sweeps": [{"sweep", "points", "dwells",
    "local_loading_ratio"}] in the sweeps' order, "shared": whether the sweeps were set at shared
    targets, "ratio": the run's, "spread_percent": (the greatest − the least of the sweeps') ÷ the
    run's × 100 with two sweeps or more, else None, "bounds_left_out": how many dwells with a ratio
    were left out as bounds}. `points` gives the targets' order, their speeds' ([`wake_points`])."""
    by_sweep = {}
    bounds_left_out = 0
    for row in experiment.rows:
        if not is_settled(row) or not isinstance(row.derived.get("local_loading_ratio"), float):
            continue
        if row.derived.get("wake_bound"):
            bounds_left_out += 1
            continue
        # setdefault twice: the sweep's dict of targets, then the target's list of dwells.
        by_sweep.setdefault(row.sweep, {}).setdefault(row.target_rpm, []).append(row)
    found = {"sweeps": [], "shared": False, "ratio": None, "spread_percent": None, "bounds_left_out": bounds_left_out}
    if not by_sweep:
        return found
    # The targets every sweep has: the intersection of each sweep's set of targets, `*` handing the
    # sets to set.intersection one by one; kept in the points' order of speed.
    common = set.intersection(*(set(targets) for targets in by_sweep.values()))
    order = [point["target_rpm"] for point in points]
    shared = [target for target in order if target in common]
    found["shared"] = len(by_sweep) >= 2 and bool(shared)
    chosen_rows = []
    # The sweeps in their own order, a row without a sweep's number last.
    for sweep in sorted(by_sweep, key=lambda value: (value is None, value or 0)):
        targets = by_sweep[sweep]
        chosen = shared if found["shared"] else [target for target in order if target in targets]
        rows = [row for target in chosen for row in targets[target]]
        chosen_rows += rows
        found["sweeps"].append({"sweep": sweep, "points": len(chosen), "dwells": len(rows),
                                "local_loading_ratio": ratio_of_sums(rows)})
    found["ratio"] = ratio_of_sums(chosen_rows)
    ratios = [entry["local_loading_ratio"] for entry in found["sweeps"] if entry["local_loading_ratio"] is not None]
    if len(ratios) >= 2:
        found["spread_percent"] = spread_percent(min(ratios), max(ratios), found["ratio"])
    return found


def ratio_along(experiment, axis):
    """**The local loading's ratio at each settled point along an axis**, as [`settled_along`] gives
    a quantity's, for the comparisons and the experiments together: each target's settled dwells
    that have a ratio and the axis's value, their mean x, their ratio of sums ([`ratio_of_sums`]),
    the scatter across the sweeps, the greatest less the least of each sweep's own ratio of sums,
    with two sweeps or more, and how many sweeps. A list of (target, x, value, scatter, sweeps),
    sorted by x."""
    by_target = {}
    for row in experiment.rows:
        if not is_settled(row) or not isinstance(row.derived.get("local_loading_ratio"), float):
            continue
        x = dwell_load(experiment, row, axis)
        if x is None:
            continue
        by_target.setdefault(row.target_rpm, []).append((x, row))
    points = []
    for target, found in by_target.items():
        rows = [row for _, row in found]
        by_sweep = {}
        for row in rows:
            by_sweep.setdefault(row.sweep, []).append(row)
        sweep_values = [ratio_of_sums(each) for each in by_sweep.values()]
        scatter = None
        if len(sweep_values) >= 2:
            scatter = max(sweep_values) - min(sweep_values)
        points.append((target, sum(x for x, _ in found) / len(found), ratio_of_sums(rows), scatter, len(sweep_values)))
    return sorted(points, key=lambda point: point[1])


#: **The quantities a chart takes from the zero line first**, each with its derived value's name:
#: thrust and the power less the ESC's idle draw, which points.csv reckons from the last zero alone.
ZERO_LINE_VALUES = {"thrust_g": "thrust_zero_line_g", "power_less_idle_w": "power_less_idle_zero_line_w"}
#: **The quantities the analyzer alone derives**, which no file holds, so that a chart takes each
#: from its derived value alone: the wake from the zero line × 966 ÷ p, the average loading and the
#: loading ratio ([`wake_outcome`]), and the room's air ([`window_air`]).
DERIVED_VALUES = ("wake_corrected_pa", "average_loading_pa", "local_loading_ratio", "air_pressure_pa",
                  "density_kg_m3")


def chart_value(row, quantity, experiment):
    """**The value a chart and the tables draw**: the analyzer's own from the files when it has
    one, else points.csv's; thrust and the power less idle from the zero line first, then the
    analyzer's own reckoned from the last zero, then points.csv's; the wake's corrected pressure,
    the loading and the air the analyzer's alone ([`DERIVED_VALUES`]); a dry run's speed is
    points.csv's, simulated."""
    if quantity in DERIVED_VALUES:
        value = row.derived.get(quantity)
        return value if isinstance(value, float) else None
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


def sound_reading(experiment, name, wav=None):
    """**A microphone file's levels and Welch power, worked out once** (doc/analysis.md, "Acoustics"):
    the first time the file is asked for, from `wav` when the caller has read it, else read here;
    every later time as the experiment keeps it in `sound_readings`, until no later step reads it
    ([`release_readings`]). The check's levels ([`analyze_recording`]), the loudest point, the noise
    map, the bands and the tones all take this one reading, so that no file is read twice.

    Returns {"levels": the file's own A-weighted and unweighted levels and its peak at the nominal
    sensitivity ([`sound_levels`]); "spectrum": Welch's method over the whole file
    ([`DWELL_SPECTRUM_SEGMENT`]) at the file's own rate, its windows as long in time as 16,384
    samples at 48 kHz, on its first channel, as its levels are -- the bands' frequencies, their
    powers in counts², the bands' width and the file's rate; "why": None, "unread" for a file the
    analyzer cannot read, which [`analyze_recording`] names a problem, or "short" for one holding
    fewer than 16 samples, too few for a spectrum, as a microphone that delivered nothing leaves a
    header alone}. A file it cannot read has neither; one too short its levels alone."""
    found = experiment.sound_readings.get(name)
    if found is not None:
        return found
    if wav is None:
        try:
            wav = read_wav(experiment.files.read(name))
        except (ValueError, OSError, struct.error):
            found = {"levels": None, "spectrum": None, "why": "unread"}
            experiment.sound_readings[name] = found
            return found
    counts = wav.counts(0)
    found = {"levels": sound_levels(counts, wav.rate_hz), "spectrum": None, "why": None}
    frequencies, power = dwell_power(counts, wav.rate_hz)
    if len(frequencies) < 2:
        found["why"] = "short"
    else:
        # Every file at one rate has the same frequencies: one array of them is kept for all, as a
        # run of a thousand dwells would otherwise hold a thousand copies.
        key = (wav.rate_hz, len(frequencies))
        kept = experiment.sound_frequencies.get(key)
        if kept is not None and numpy.array_equal(kept, frequencies):
            frequencies = kept
        else:
            experiment.sound_frequencies[key] = frequencies
        found["spectrum"] = {"frequencies_hz": frequencies, "power": power,
                             "band_hz": float(frequencies[1] - frequencies[0]), "rate_hz": wav.rate_hz}
    experiment.sound_readings[name] = found
    return found


def dwell_power(counts, rate_hz):
    """**A recording's Welch power as the acoustics take it** ([`DWELL_SPECTRUM_SEGMENT`]): at another
    rate, as many samples as span 16,384 at 48 kHz, so that the bands are as wide; read_wav refuses a
    rate of 0 or less. An experiment's window and a loose file both, so that a loose file's bands are
    a window's for the same file ([`loose_bands`])."""
    segment = max(16, round(DWELL_SPECTRUM_SEGMENT * rate_hz / SAMPLE_RATE_HZ))
    return welch_power(counts, rate_hz, segment)


def file_spectrum(experiment, name, position):
    """**A microphone's file, as the acoustics read it** ([`sound_reading`]): Welch's method over the
    whole file at its own rate, as a loose file's is taken. Returns (spectrum, None), the spectrum
    the bands' frequencies, their powers in counts², their levels less the position's offset, the
    bands' width, the offset and the file's rate; or (None, why): "unread" for a file the analyzer
    cannot read, "short" for one too short for a spectrum."""
    reading = sound_reading(experiment, name)
    if reading["spectrum"] is None:
        return None, reading["why"]
    offset_db = experiment.offsets_db.get(position, 0.0)
    # A dict of its own, the reading's arrays shared: the levels less this position's offset.
    spectrum = dict(reading["spectrum"])
    spectrum["levels_db"] = spectrum_levels(spectrum["power"], offset_db)
    spectrum["offset_db"] = offset_db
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
    recordings.csv's `a_weighted_db`, from its one reading ([`sound_reading`]); None for a file the
    analyzer cannot read, or one of zeros."""
    levels = sound_reading(experiment, name)["levels"]
    if levels is None:
        return None
    return levels["a_weighted_db"]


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


# lru_cache keeps each answer by its argument, a range, which is hashable: every file's bands are
# worked out from the same few sets of edges, once each for a run.
@functools.lru_cache(maxsize=None)
def map_bands(numbers=MAP_BAND_NUMBERS):
    """**The noise map's bands** ([`MAP_BAND_NUMBERS`]), or those `numbers` give, 1/24 octave each:
    their centres and their lower and upper edges, in Hz, each edge worked out once from its own
    exponent, so that one band's upper edge is the next one's lower to the last bit. Read-only, as
    every caller shares the arrays."""
    centres = []
    lowers = []
    uppers = []
    for number in numbers:
        centres.append(1000.0 * 2.0 ** (number / MAP_BANDS_PER_OCTAVE))
        lowers.append(1000.0 * 2.0 ** ((number - 0.5) / MAP_BANDS_PER_OCTAVE))
        uppers.append(1000.0 * 2.0 ** ((number + 0.5) / MAP_BANDS_PER_OCTAVE))
    bands = (numpy.array(centres), numpy.array(lowers), numpy.array(uppers))
    for array in bands:
        array.setflags(write=False)
    return bands


def band_levels(spectrum, offset_db, numbers=MAP_BAND_NUMBERS):
    """**A recording's spectrum in the noise map's bands** ([`map_bands`]), or in the 1/24-octave
    bands `numbers` give: each the greatest of the powers of the spectrum's bands whose frequencies
    lie in it, from its lower edge to below its upper, as a level less the position's offset, so
    that the map reads on the spectrum's own scale, dB SPL per band of 2.93 Hz, and a tone keeps its
    level, within the window's 1.4 dB, at every frequency. An energy mean would share a tone's power
    with the bands beside it, 8 dB low at 1 kHz and 18 dB at 10 kHz, and its contrast against the
    noise with it; the greatest band reads broadband noise a dB or two above its level per band. A
    map band narrower than the spectrum's bands holds none of their frequencies -- below about 100
    Hz, where a 1/24 octave is narrower than 2.93 Hz -- and takes the band holding its centre. NaN
    for a band above the spectrum's highest frequency, which the recording cannot hold; minus
    infinity for a band of zeros."""
    frequencies = spectrum["frequencies_hz"]
    power = spectrum["power"]
    centres, lowers, uppers = map_bands(numbers)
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
            entry = column["row"].acoustics.get(position)
            if entry is not None and entry["file"] == name and entry["spectrum_db"] is not None:
                # The window's 1/24-octave bands as window_acoustics read them, past 20 kHz too: the
                # map's are their first, the very numbers ([`spectrum_band_numbers`]).
                values[:, number] = entry["spectrum_db"][:len(centres)]
                found += 1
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


# --- the bands, the points and the comparisons (doc/analysis.md, "Acoustics" and "Comparisons and verdicts") --


def third_octave_bands():
    """**The one-third-octave bands** (IEC 61260-1, base ten; [`THIRD_OCTAVE_NUMBERS`]): their 31
    exact mid frequencies, 1000 × 10^(x/10) Hz, and their 32 edges, the mid frequencies × 10^(±1/20),
    in Hz; each edge worked out once from its own exponent, (2x ± 1) ÷ 20, so that one band's upper
    edge is the next one's lower to the last bit."""
    mids = []
    edges = []
    for number in THIRD_OCTAVE_NUMBERS:
        mids.append(1000.0 * 10.0 ** (number / 10.0))
        edges.append(1000.0 * 10.0 ** ((2 * number - 1) / 20.0))
    edges.append(1000.0 * 10.0 ** ((2 * THIRD_OCTAVE_NUMBERS[-1] + 1) / 20.0))
    return numpy.array(mids), numpy.array(edges)


def band_power(power, bin_hz, lower_hz, upper_hz):
    """**A spectrum's power between two frequencies**, each of its bins taken as a rectangle one bin
    wide about its own frequency, k × `bin_hz`, so that a bin straddling an edge counts in the share
    of it that lies inside; above the last bin there is nothing. In the powers' own units."""
    count = len(power)
    # Each edge as a place counted in bins from the first bin's lower side, where bin k spans k to
    # k + 1, held between that side and the last bin's upper one.
    start = min(max(lower_hz / bin_hz + 0.5, 0.0), float(count))
    end = min(max(upper_hz / bin_hz + 0.5, 0.0), float(count))
    first = int(math.floor(start))
    last = int(math.floor(end))
    if first >= count:
        return 0.0
    if first == last:
        return float(power[first]) * (end - start)
    total = float(power[first]) * (first + 1 - start)
    total += float(numpy.sum(power[first + 1:last]))
    if last < count:
        total += float(power[last]) * (end - last)
    return total


def band_powers(power, bin_hz, edges_hz):
    """**A spectrum's power between each two neighbouring edges**, as [`band_power`] takes one band,
    every band at once: the power below each edge, the bins wholly below it and its share of the one
    it falls in, from the powers summed in turn, and each band the difference of its two edges', never
    below 0. A band's few hundredths of a count² of noise at 20 kHz beside a sum of a thousand million
    counts² below it keeps some ten significant digits of the difference, far past a level's
    hundredth of a dB."""
    count = len(power)
    # totals[k]: the power of bins 0 to k − 1; an edge's place counted in bins from the first bin's
    # lower side, where bin k spans k to k + 1, held to the bins there are.
    totals = numpy.concatenate(([0.0], numpy.cumsum(power)))
    places = numpy.clip(numpy.asarray(edges_hz, dtype=float) / bin_hz + 0.5, 0.0, float(count))
    whole = numpy.floor(places).astype(int)
    shares = numpy.zeros(len(places))
    inside = whole < count
    shares[inside] = power[whole[inside]] * (places[inside] - whole[inside])
    return numpy.maximum(numpy.diff(totals[whole] + shares), 0.0)


# lru_cache keeps each answer by its arguments, so that the gains of one grid of bins, which every
# file at a rate shares, are worked out once for a run.
@functools.lru_cache(maxsize=None)
def a_weighting_power_gains(rate_hz, count, bin_hz):
    """**The A-weighting's power gain at each of a spectrum's bins**, |H(f)|² × its gain², at
    k × `bin_hz` for k from 0 to `count` − 1: the filter a file's A-weighted level comes from
    ([`a_weighted`]), the board's at 48 kHz (`board_a_weighting`), IEC 61672-1's at another rate
    (`other_rate_a_weighting`). Read-only, as every file at the rate shares the one array."""
    if rate_hz == SAMPLE_RATE_HZ:
        sections, gain = board_a_weighting()
    else:
        sections, gain = other_rate_a_weighting(rate_hz)
    # The frequencies as Welch's own: k times the bin's width, as rfftfreq makes them.
    frequencies = numpy.arange(count) * bin_hz
    _, response = signal.sosfreqz(sections, worN=frequencies, fs=rate_hz)
    gains = (numpy.abs(response) * gain) ** 2
    gains.setflags(write=False)
    return gains


def window_bands(spectrum):
    """**A window's one-third-octave bands and its level above 18 kHz** (doc/analysis.md,
    "Acoustics"), from its Welch power ([`sound_reading`]), less the position's offset as its
    spectrum is, or at the nominal sensitivity where the offsets are unknown:

    - a band's power is its bins' density × the bin width: their powers, Welch's scaled as a
      spectrum, ÷ the Hann window's 1.5 bins ([`HANN_NOISE_BANDWIDTH_BINS`]), which reads noise and
      tones alike, where the spectrum's own scaling would over-read noise by those 1.5 bins; a bin
      straddling a band's edge is shared in proportion ([`band_power`]);
    - unweighted (Z), and A-weighted, each bin first weighted by the power gain of the A-weighting
      the file's own level comes from ([`a_weighting_power_gains`]), so that the A-weighted bands
      add up, by energy, to the file's A-weighted level, but for its sound outside them: below
      17.8 Hz, where the weighting leaves little, and from 22.4 kHz to the Nyquist frequency, which
      the board's filter weighs only 9.2 to 9.3 dB down, so that a tone there counts in the level
      and in the level above 18 kHz but in no band;
    - a band reaching above the file's Nyquist frequency has no value (NaN), as the file holds only
      part of it, or none; a band with no power is minus infinity, which no output writes;
    - the level above 18 kHz ([`HEARING_TOP_HZ`]) is unweighted, from 18 kHz to the Nyquist
      frequency, the last bin whole: 24 kHz at 48,000 a second; None where the file reaches no
      higher, or holds nothing there.

    Returns (the unweighted bands, the A-weighted bands, the level above 18 kHz), the bands 31
    levels each, in dB."""
    power = spectrum["power"]
    bin_hz = spectrum["band_hz"]
    offset_db = spectrum["offset_db"]
    nyquist_hz = spectrum["rate_hz"] / 2.0
    weighted = power * a_weighting_power_gains(spectrum["rate_hz"], len(power), bin_hz)
    _, edges = third_octave_bands()
    unweighted = band_powers(power, bin_hz, edges) / HANN_NOISE_BANDWIDTH_BINS
    a_weighted = band_powers(weighted, bin_hz, edges) / HANN_NOISE_BANDWIDTH_BINS
    # A band reaching past the Nyquist frequency: no value.
    beyond = edges[1:] > nyquist_hz
    unweighted[beyond] = numpy.nan
    a_weighted[beyond] = numpy.nan
    above = None
    if nyquist_hz > HEARING_TOP_HZ:
        level = level_db(band_power(power, bin_hz, HEARING_TOP_HZ, math.inf) / HANN_NOISE_BANDWIDTH_BINS)
        if level is not None:
            above = level - offset_db
    return spectrum_levels(unweighted, offset_db), spectrum_levels(a_weighted, offset_db), above


def rough_bands(bin_hz):
    """**The bands narrower than three of the spectrum's bins** ([`ROUGH_BAND_BINS`]), by their
    nominal frequencies, which read roughly: at 2.93 Hz, the 20, 25 and 31.5 Hz bands."""
    _, edges = third_octave_bands()
    rough = []
    for band, nominal in enumerate(THIRD_OCTAVE_NOMINAL):
        if edges[band + 1] - edges[band] < ROUGH_BAND_BINS * bin_hz:
            rough.append(nominal)
    return rough


def spectrum_band_numbers(spectrum):
    """**The 1/24-octave bands of a point's spectrum** (doc/analysis.md, "Acoustics"): the noise
    map's ([`MAP_BAND_NUMBERS`]), from the one holding 20 Hz, continued past 20 kHz to the one
    holding the file's Nyquist frequency, 24 kHz at 48,000 a second; to 20 kHz at least, a band
    above the Nyquist frequency without a value."""
    last = round(MAP_BANDS_PER_OCTAVE * math.log2(spectrum["rate_hz"] / 2.0 / 1000.0))
    return range(MAP_BAND_NUMBERS.start, max(last, MAP_BAND_NUMBERS.stop - 1) + 1)


def dwell_a_weighted_db(experiment, row, position, name):
    """**A window's A-weighted level at a microphone, as the acoustics take it**, by the loudest
    point's rule ([`loudest_point`]): as the charts take it ([`chart_value`]) -- the analyzer's own
    from the file less the position's offset, else points.csv's -- so that a settled point's level
    at equal speed is deltas.csv's; where the offsets are unknown, the file's own at the nominal
    sensitivity, as its bands and its spectrum are, and none without the file `name`, as
    points.csv's has the board's offset off."""
    if experiment.offsets_known:
        return chart_value(row, f"sound_{position}_dba", experiment)
    if name is None:
        return None
    return recording_a_weighted_db(experiment, name)


def dwell_load(experiment, row, quantity):
    """**A dwell's load, or its speed, as the charts take it**: the measured speed, thrust from the
    zero line and the electrical power by [`chart_value`]; g/W less idle from the zero line
    ([`grams_per_watt`]); None where it has none."""
    if quantity == "grams_per_watt":
        value = row.derived.get("grams_per_watt")
        return value if isinstance(value, float) else None
    return chart_value(row, quantity, experiment)


def window_acoustics(experiment, orders=None):
    """**Every recorded window's acoustics at each microphone** (doc/analysis.md, "Acoustics"), kept
    in its row's `acoustics` by position, from the file's one reading ([`sound_reading`]): its
    A-weighted level ([`dwell_a_weighted_db`]); its unweighted level from its file, less the
    position's offset; its one-third-octave bands and its level above 18 kHz ([`window_bands`]); its
    spectrum in 1/24-octave bands to the Nyquist frequency, each the greatest of its 2.93 Hz bands,
    as the noise map's are ([`band_levels`], [`spectrum_band_numbers`]); and, at a settled dwell,
    its tones at its own measured speed ([`window_tones`]), none in a dry run, whose speeds are
    simulated. The tones are read at `orders`, orders of the shaft: the experiment's own
    ([`tone_orders`]) and those of every experiment set against it as its base, so that a
    comparison finds the base's tones at its own orders here and reads no file again
    ([`experiment_orders`]); its own alone when `orders` is None.

    A microphone with neither a file nor a level at a window has no entry there; one without a file
    its level alone. A window points.csv gives no start and end has no file ([`file_for`]): a settled
    dwell's level is then points.csv's, as deltas.csv counts it."""
    if orders is None:
        orders = [order for _, order in tone_orders(propeller_blades(experiment), motor_pole_pairs(experiment))]
    for row in experiment.rows:
        row.acoustics = {}
        if not row.records():
            continue
        # The tones at a settled dwell's own measured speed; none in a dry run, whose speeds are
        # simulated, nor at a dwell that is not settled.
        speed = None
        if is_settled(row) and not experiment.dry_run:
            speed = chart_value(row, "rpm", experiment)
        for position in POSITIONS:
            name = file_for(experiment, row, position)
            a_weighted = dwell_a_weighted_db(experiment, row, position, name)
            if name is None and a_weighted is None:
                continue
            found = {"file": name, "a_weighted_db": a_weighted, "unweighted_db": None, "above_18khz_db": None,
                     "z_bands_db": None, "a_bands_db": None, "spectrum_db": None, "tones_db": {}}
            row.acoustics[position] = found
            unweighted = row.derived.get(f"sound_{position}_unweighted_db")
            if isinstance(unweighted, float):
                found["unweighted_db"] = unweighted - experiment.offsets_db.get(position, 0.0)
            if name is None:
                continue
            spectrum, _ = file_spectrum(experiment, name, position)
            if spectrum is None:
                continue
            found["z_bands_db"], found["a_bands_db"], found["above_18khz_db"] = window_bands(spectrum)
            found["spectrum_db"] = band_levels(spectrum, spectrum["offset_db"], spectrum_band_numbers(spectrum))
            found["tones_db"] = window_tones(orders, speed, spectrum)


def window_tones(orders, speed, spectrum):
    """**A settled dwell's tones at its own measured speed** (doc/analysis.md, "Acoustics"), by the
    loudest point's rules ([`dwell_tones`]): each of `orders`, an order of the shaft, at order ×
    `speed` ÷ 60, its level the greatest band within its reach ([`tone_level`]); an order above
    20 kHz is not read, and none without a speed above zero. A dict by order; a tone read where no
    band lies there None."""
    tones = {}
    if speed is None or not speed > 0:
        return tones
    for order in orders:
        frequency_hz = order * speed / 60.0
        if frequency_hz > HIGHEST_DRAWN_HZ:
            continue
        tones[order] = tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], frequency_hz)
    return tones


def experiment_orders(experiment, experiments):
    """**The orders of the shaft a recorded window's tones are read at** ([`window_acoustics`]):
    the experiment's own tones' ([`tone_orders`]) and those of every one of `experiments` whose
    base it is, which a comparison reads at the base's own speed (doc/analysis.md, "Comparisons and
    verdicts"); each once, in rising order."""
    orders = set()
    for _, order in tone_orders(propeller_blades(experiment), motor_pole_pairs(experiment)):
        orders.add(order)
    for other in experiments:
        if other.base_experiment is experiment:
            for _, order in tone_orders(propeller_blades(other), motor_pole_pairs(other)):
                orders.add(order)
    return sorted(orders)


def band_means_db(arrays):
    """**The mean in dB of bands, band by band** (doc/analysis.md, "Acoustics"), each over the
    dwells with a level there, as every quantity's mean leaves out a dwell without one: a band with
    no power at every dwell minus infinity, drawn at the floor; with no value at any, NaN. `arrays`
    as the dwells give them, None for a dwell without; arrays of other lengths, as files at other
    rates give, held to the longest, their missing bands without a value. None when no dwell has any."""
    present = []
    for array in arrays:
        if array is not None:
            present.append(array)
    if not present:
        return None
    length = max(len(array) for array in present)
    stacked = numpy.full((len(present), length), numpy.nan)
    for number, array in enumerate(present):
        stacked[number, :len(array)] = array
    finite = numpy.isfinite(stacked)
    counts = numpy.sum(finite, axis=0)
    sums = numpy.sum(numpy.where(finite, stacked, 0.0), axis=0)
    means = numpy.full(length, numpy.nan)
    has = counts > 0
    means[has] = sums[has] / counts[has]
    no_power = numpy.any(numpy.isneginf(stacked), axis=0) & ~has
    means[no_power] = -numpy.inf
    return means


def mean_of(values):
    """**The arithmetic mean of a quantity's values**, as [`settled_points`] takes it, None left out;
    None when none is left."""
    kept = []
    for value in values:
        if value is not None:
            kept.append(value)
    if not kept:
        return None
    return sum(kept) / len(kept)


def positions_with_levels(experiment):
    """**The microphones with a level at any settled dwell**, in points.csv's order."""
    found = []
    for position in POSITIONS:
        for row in experiment.rows:
            entry = row.acoustics.get(position)
            if is_settled(row) and entry is not None and entry["a_weighted_db"] is not None:
                found.append(position)
                break
    return found


def settled_point_acoustics(experiment):
    """**Each settled point's acoustics at each microphone** (doc/analysis.md, "Acoustics"). A
    settled point is the analyzer's own: a target speed, its settled dwells pooled over legs,
    attempts and sweeps ([`settled_points`]); each quantity is the arithmetic mean, in dB, of its
    dwells' values ([`window_acoustics`]), a dwell without one left out of that quantity's mean.

    In speed order, by the mean speed (a point without one after, by its target), each a dict: its
    `target_rpm`, its settled dwells (`rows`), its mean `rpm`, `thrust_g`, `power_w` and
    `grams_per_watt`, each over the dwells that have it ([`dwell_load`]); `sweeps`, how many sweeps
    have a dwell there; and by position, for each microphone with a level or a file there, its
    `a_weighted_db`, `unweighted_db` and `above_18khz_db`, its bands `z_bands_db` and `a_bands_db`,
    its `spectrum_db` ([`band_means_db`]) and its `tones_db` by the tones' names."""
    orders = tone_orders(propeller_blades(experiment), motor_pole_pairs(experiment))
    by_target = {}
    for row in experiment.rows:
        if is_settled(row):
            by_target.setdefault(row.target_rpm, []).append(row)
    points = []
    for target, rows in by_target.items():
        point = {"target_rpm": target, "rows": rows, "positions": {}}
        for quantity in ("rpm", "thrust_g", "power_w", "grams_per_watt"):
            point[quantity] = mean_of([dwell_load(experiment, row, quantity) for row in rows])
        point["sweeps"] = len(set(row.sweep for row in rows))
        for position in POSITIONS:
            found = []
            for row in rows:
                if position in row.acoustics:
                    found.append(row.acoustics[position])
            if not found:
                continue
            levels = {}
            for quantity in COMPARED_LEVELS:
                levels[quantity] = mean_of([entry[quantity] for entry in found])
            for quantity in ("z_bands_db", "a_bands_db", "spectrum_db"):
                levels[quantity] = band_means_db([entry[quantity] for entry in found])
            tones = {}
            for name, order in orders:
                tones[name] = mean_of([entry["tones_db"].get(order) for entry in found])
            levels["tones_db"] = tones
            point["positions"][position] = levels
        points.append(point)

    def speed_order(point):
        # Those with a speed first, by it; then those without, by their targets.
        if point["rpm"] is None:
            return (1, point["target_rpm"])
        return (0, point["rpm"])

    return sorted(points, key=speed_order)


def nearest_base_points(points, base_points):
    """**The base's settled point nearest each point in speed, within 5 %** ([`BASE_SPEED_REACH`]),
    which the spectra per point draw: a measured spectrum, never a blend of two, as the tones move
    with the speed. For each point, the base's point or None: none without a speed on either side,
    or further than 5 %; the first in the base's speed order on a tie."""
    matched = []
    for point in points:
        nearest = None
        if point["rpm"] is not None and point["rpm"] > 0:
            for candidate in base_points:
                if candidate["rpm"] is None:
                    continue
                if nearest is None or abs(candidate["rpm"] - point["rpm"]) < abs(nearest["rpm"] - point["rpm"]):
                    nearest = candidate
        if nearest is not None and abs(nearest["rpm"] - point["rpm"]) > BASE_SPEED_REACH * point["rpm"]:
            nearest = None
        matched.append(nearest)
    return matched


def settled_along(experiment, axis, value_of):
    """**An experiment's settled points along an axis, for one quantity** (doc/analysis.md,
    "Comparisons and verdicts"): [`settled_points`]'s rule with any axis and any quantity -- each
    target's settled dwells that have both the axis's value ([`dwell_load`]) and the quantity's,
    `value_of(row)`, in points.csv's order, and their mean x and mean value -- with the sweeps'
    scatter there, the greatest less the least of each sweep's mean, legs and attempts pooled, given
    with two sweeps or more as [`settled_ranges`] takes it. A list of (target, x, value, scatter,
    sweeps), sorted by x, a tie in the order the targets first appear: along the speed and for a
    level as the charts take it, [`settled_points`]' very numbers."""
    by_target = {}
    for row in experiment.rows:
        if not is_settled(row):
            continue
        x = dwell_load(experiment, row, axis)
        value = value_of(row)
        if x is None or value is None:
            continue
        by_target.setdefault(row.target_rpm, []).append((x, value, row.sweep))
    points = []
    for target, found in by_target.items():
        xs = [x for x, _, _ in found]
        values = [value for _, value, _ in found]
        by_sweep = {}
        for _, value, sweep in found:
            by_sweep.setdefault(sweep, []).append(value)
        sweep_values = [sum(each) / len(each) for each in by_sweep.values()]
        scatter = None
        if len(sweep_values) >= 2:
            scatter = max(sweep_values) - min(sweep_values)
        points.append((target, sum(xs) / len(xs), sum(values) / len(values), scatter, len(sweep_values)))
    return sorted(points, key=lambda point: point[1])


def settled_bands_along(experiment, axis, position, member):
    """**An experiment's settled points along an axis for a whole set of bands** (`member`, its
    unweighted or its A-weighted bands, at `position`): for each target, each band's mean x and mean
    level over the settled dwells with the axis's value and a finite level there, as
    [`settled_along`] takes one quantity, all the bands at once. A list of (target, x per band, level
    per band), NaN where no dwell has the band, in the order the targets first appear."""
    by_target = {}
    for row in experiment.rows:
        if not is_settled(row):
            continue
        x = dwell_load(experiment, row, axis)
        entry = row.acoustics.get(position)
        if x is None or entry is None or entry[member] is None:
            continue
        by_target.setdefault(row.target_rpm, []).append((x, entry[member]))
    points = []
    for target, found in by_target.items():
        xs = numpy.array([x for x, _ in found])
        levels = numpy.array([bands for _, bands in found])
        used = numpy.isfinite(levels)
        counts = numpy.sum(used, axis=0)
        band_xs = numpy.full(levels.shape[1], numpy.nan)
        band_levels_mean = numpy.full(levels.shape[1], numpy.nan)
        has = counts > 0
        band_xs[has] = numpy.sum(numpy.where(used, xs[:, numpy.newaxis], 0.0), axis=0)[has] / counts[has]
        band_levels_mean[has] = numpy.sum(numpy.where(used, levels, 0.0), axis=0)[has] / counts[has]
        points.append((target, band_xs, band_levels_mean))
    return points


def positions_mean(row, quantity, positions):
    """**A dwell's microphones together**: the energy mean of its levels of `quantity` at
    `positions`, 10 lg of the mean of 10^(L/10) ([`energy_mean_db`]); None unless every one of them
    has a level there, so that a mean is always over the same microphones."""
    levels = []
    for position in positions:
        entry = row.acoustics.get(position)
        level = entry.get(quantity) if entry is not None else None
        if level is None:
            return None
        levels.append(level)
    if not levels:
        return None
    return energy_mean_db(levels)


def level_of(quantity, position, positions):
    """**A function giving a dwell's level of `quantity` at `position`**, or at the microphones'
    energy mean over `positions` ([`positions_mean`]) for the position [`MEAN_POSITION`]."""
    if position == MEAN_POSITION:
        return lambda row: positions_mean(row, quantity, positions)

    def at_position(row):
        entry = row.acoustics.get(position)
        return entry.get(quantity) if entry is not None else None

    return at_position


def comparison_verdict(entries, sweeps):
    """**One verdict** (doc/analysis.md, "Comparisons and verdicts"), from `entries`, (x, delta,
    scatter) at each point the base covers, the scatter None where it is not known, and `sweeps`,
    the most sweeps the point and the base's two neighbours there all have, at any point
    ([`compare_points`]): how many points, the range of x, the mean, the least and the greatest
    delta, and its sign -- "same" when every delta is exactly 0, as two runs alike to the last step of
    a converter make them; "within", no difference beyond the sweeps' scatter, when the scatter is
    known at every point and every |delta| lies within it; else "above" when every delta is above 0,
    "below" when every one is below, else "mixed", a delta of 0 among others above 0 too. None
    without a point."""
    if not entries:
        return None
    deltas = [delta for _, delta, _ in entries]
    scatter_known = all(scatter is not None for _, _, scatter in entries)
    within = scatter_known
    for _, delta, scatter in entries:
        if scatter is None or abs(delta) > scatter:
            within = False
    if all(delta == 0.0 for delta in deltas):
        sign = "same"
    elif within:
        sign = "within"
    elif all(delta > 0 for delta in deltas):
        sign = "above"
    elif all(delta < 0 for delta in deltas):
        sign = "below"
    else:
        sign = "mixed"
    xs = [x for x, _, _ in entries]
    # The deltas nearest 0 and furthest from it, as a verdict of one sign names its range.
    nearest = min(deltas, key=abs)
    furthest = max(deltas, key=abs)
    # `bound` and `floor_points` are a level's at its room's floor ([`floor_verdict`]): none here.
    return {"points": len(entries), "x_low": min(xs), "x_high": max(xs), "mean_delta": sum(deltas) / len(deltas),
            "least_delta": min(deltas), "greatest_delta": max(deltas), "nearest_delta": nearest,
            "furthest_delta": furthest, "scatter_known": scatter_known, "one_sweep": sweeps < 2, "sign": sign,
            "bound": None, "floor_points": 0}


def level_floor(experiment, value_of):
    """**A level's room floor** (doc/analysis.md, "Acoustics", the room's floor): the energy mean of
    the level in the two silences, `value_of` giving it for a window, as for a dwell
    ([`level_of`]); the one silence's with one; None when neither silence has it."""
    before, after = silence_rows(experiment)
    return energy_mean_db([value_of(row) for row in (before, after) if row is not None])


def mark_floors(rows, own_floor, base_floor):
    """**Each point whose level lies within 3 dB of its room's floor**, either side ([`FLOOR_MARGIN_DB`]):
    its row's note `base_at_floor`, `experiment_at_floor` or `both_at_floor`, the delta still given.
    Returns each compared row's note, "" for a level above both floors, in the order
    [`compare_points`] gives its entries: the rows with a base value."""
    notes = []
    for row in rows:
        if row["base_value"] is None:
            continue
        base_at = base_floor is not None and row["base_value"] - base_floor < FLOOR_MARGIN_DB
        own_at = own_floor is not None and row["value"] - own_floor < FLOOR_MARGIN_DB
        if base_at and own_at:
            row["note"] = BOTH_AT_FLOOR
        elif base_at:
            row["note"] = BASE_AT_FLOOR
        elif own_at:
            row["note"] = EXPERIMENT_AT_FLOOR
        notes.append(row["note"])
    return notes


def floor_verdict(entries, notes, sweeps):
    """**A level's verdict where some of its points lie at a room's floor** (doc/analysis.md,
    "Comparisons and verdicts"): (the verdict, why there is none). A point at a floor gives only a
    bound: against a base at its floor, the delta is at least what it reads, as the base's own sound
    lies somewhere below; at this experiment's floor, at most; with both, nothing.

    - Points above both floors judge the verdict alone, as [`comparison_verdict`] does, the others
      left out and counted in `floor_points`.
    - With none, every point at the base's floor alone, and every delta above 0: louder, `bound`
      "lower", each delta a lower bound -- a propeller with a tone above 18 kHz against a base
      with nothing there is louder by at least what it reads, never by exactly that. Every point at
      this experiment's floor alone, every delta below 0: quieter, `bound` "upper".
    - Else no verdict, and why: the bounds say nothing either way.

    (None, None) without a point, for [`missing_verdict_words`] to say why."""
    if not entries:
        return None, None
    exact = [entry for entry, note in zip(entries, notes) if note == ""]
    if exact:
        verdict = comparison_verdict(exact, sweeps)
        verdict["floor_points"] = len(entries) - len(exact)
        return verdict, None
    kinds = set(notes)
    margin = f"{FLOOR_MARGIN_DB:g} dB"
    if kinds == {BASE_AT_FLOOR}:
        verdict = comparison_verdict(entries, sweeps)
        if verdict["sign"] == "above":
            verdict["bound"] = "lower"
            return verdict, None
        return None, (f"the base lies within {margin} of its room's floor at every point, its level there only a "
                      "bound, and this experiment is not louder at every one")
    if kinds == {EXPERIMENT_AT_FLOOR}:
        verdict = comparison_verdict(entries, sweeps)
        if verdict["sign"] == "below":
            verdict["bound"] = "upper"
            return verdict, None
        return None, (f"this experiment lies within {margin} of its room's floor at every point, its level there only "
                      "a bound, and it is not quieter at every one")
    if kinds == {BOTH_AT_FLOOR}:
        return None, f"both lie within {margin} of their rooms' floors at every point, neither with a level of its own"
    return None, f"at every point one side or both lie within {margin} of their room's floor, their levels only bounds"


def interpolation_along(points, x):
    """**The base's value at an x along thrust or power** (doc/analysis.md, "Comparisons and
    verdicts"): `points` (target, x, value, ...) walked in the order of their target speeds, as a
    sweep visits them, each two neighbours a stretch; the value linear along the one stretch whose
    two ends hold x between them, or its own at a point. Where the base's thrust or power falls back
    as its speed rises -- a printed blade that flexes at the top of its sweep does -- two stretches
    or more may hold x: the base then has that thrust at two speeds, and two levels, so it has no one
    value there. A stretch's two ends meeting at x are one place, as are a flat stretch and the
    stretches meeting it. Returns (the value, the point below, the point above, whether the base
    turns back there): (None, None, None, False) outside its range, (None, None, None, True) where
    it turns back. In the order of their x, as a base whose x only rises walks, the value is
    [`interpolation`]'s."""
    # Each stretch holding x: (where along the walk it holds it, from and to, as places counted in
    # points; the value there; its two ends). A stretch holds x at one place, or, flat at x, all along.
    held = []
    for place, (first, second) in enumerate(zip(points, points[1:])):
        if not min(first[1], second[1]) <= x <= max(first[1], second[1]):
            continue
        if first[1] == second[1]:
            # Flat at x, both ends holding it: the first one's value, as interpolation takes it.
            held.append((place, place + 1, first[2], first, second))
            continue
        share = (x - first[1]) / (second[1] - first[1])
        held.append((place + share, place + share, first[2] + share * (second[2] - first[2]), first, second))
    if not held:
        # A base of one point holds its own x alone.
        if len(points) == 1 and points[0][1] == x:
            return points[0][2], points[0], points[0], False
        return None, None, None, False
    # One place, or one run of places that touch: the stretch walked first holds the value.
    end = held[0][1]
    for start, stop, _, _, _ in held[1:]:
        if start > end:
            return None, None, None, True
        end = max(end, stop)
    _, _, value, below, above = held[0]
    return value, below, above, False


def compare_points(points, base_points, percent, axis="rpm"):
    """**A quantity's points against the base's** at their x along an axis: for each of the
    experiment's points (target, x, value, scatter, sweeps), the base's value there, the delta and,
    with `percent`, 100 × the delta ÷ the base value's size, as deltas.csv's. Along the speed, the
    base's points sorted by it, as deltas.csv takes them ([`interpolation`]); along thrust and power,
    walked in the order of their target speeds ([`interpolation_along`]). The note `no_base` outside
    the base's range, `base_turns_back` where its thrust or power turns back and two of its
    stretches hold the point's x. Returns (the rows, (x, delta, scatter) at each point compared, the
    most sweeps that the point and the base's two neighbours all have, at any point); the scatter at
    a point the larger of the experiment's there and the base's at its two neighbours, None unless
    all three are known."""
    rows = []
    entries = []
    most_sweeps = 0
    walked = base_points
    rising = True
    if axis != "rpm":
        # By target, a tie as settled_along gave them: the order a sweep visits them in. Where x
        # rises at every step of that walk, as it does unless the base turns back, the walk's one
        # stretch holding x is interpolation's first pair holding it, the same value and the same two
        # points: that walk, at once, for each point.
        walked = sorted(base_points, key=lambda point: point[0])
        for first, second in zip(walked, walked[1:]):
            if not second[1] > first[1]:
                rising = False
    for target, x, value, scatter, sweeps in points:
        turned = False
        if rising:
            base_value, below, above = interpolation(walked, x)
        else:
            base_value, below, above, turned = interpolation_along(walked, x)
        row = {"target_rpm": target, "x": x, "value": value, "base_value": base_value, "delta": None,
               "delta_percent": None, "note": ""}
        if base_value is None:
            row["note"] = BASE_TURNS_BACK if turned else NO_BASE
            rows.append(row)
            continue
        row["delta"] = value - base_value
        # The base's two points the value lies between, by their targets, for a note on them (the
        # wake at full scale, [`mark_full_scale`]); comparisons.csv does not write it.
        row["neighbours"] = (below[0], above[0])
        if percent and base_value != 0:
            row["delta_percent"] = 100.0 * (value - base_value) / abs(base_value)
        rows.append(row)
        scatters = (scatter, below[3], above[3])
        known = None
        if all(each is not None for each in scatters):
            known = max(scatters)
        entries.append((x, row["delta"], known))
        most_sweeps = max(most_sweeps, min(sweeps, below[4], above[4]))
    return rows, entries, most_sweeps


def compare_with_base(experiment, base_experiment, points):
    """**The experiment against its base at equal thrust, equal power and equal speed** (doc/analysis.md,
    "Comparisons and verdicts"): interpolated within the range the base covers along each axis, never
    extrapolated. `points` is the experiment's [`settled_point_acoustics`], for each point's speed.

    - **The axes** ([`COMPARISON_AXES`]): thrust from the zero line, the electrical power at the
      ESC, the measured speed. When either is a baseline, the speed alone: a baseline makes no
      thrust, and its sound at a speed is the drive's, a background. A dry run, the experiment's or
      its base's, is not compared: nothing turned.
    - **Each quantity** at each point and axis ([`settled_along`], [`compare_points`]): the
      A-weighted, the unweighted and the above-18-kHz levels at each microphone and at the
      microphones' energy mean over those both have ([`positions_mean`]); each band, unweighted and
      A-weighted, and each tone, by its order of the shaft, at each microphone; and each axis's
      loads ([`COMPARED_LOADS`]), with a percentage, but for the thrust and g/W against a baseline
      ([`BASELINE_UNITS_ALONE`]).
    - **The verdicts** ([`comparison_verdict`]), per axis, of each level at each microphone and the
      mean, and of each load, a level without one saying why ([`missing_verdict_words`]); and **the
      headlines** ([`headline_words`]).

    None without a base; else a dict: `base`, `compared`, `why` it was not, `baseline` (either side
    one), `axes`, `positions` (the mean's), `mean_why` (why there is no mean, None where there is
    one), `rows` (comparisons.csv's), `verdicts`, `loads`, `headlines` by axis, `notes`. The base's
    tones are its windows' own, read at this experiment's orders too ([`experiment_orders`]): no
    file is read here."""
    if base_experiment is None:
        return None
    comparison = {"base": base_experiment.id, "compared": False, "why": None, "baseline": False, "axes": [],
                  "positions": [], "mean_why": None, "rows": [], "verdicts": [], "loads": [], "headlines": {},
                  "notes": []}
    if experiment.dry_run or base_experiment.dry_run:
        whose = "this experiment is" if experiment.dry_run else f"the base {base_experiment.id} is"
        comparison["why"] = f"{whose} a dry run: nothing turned, so nothing is compared"
        return comparison
    comparison["compared"] = True
    baseline = experiment.kind == "baseline" or base_experiment.kind == "baseline"
    comparison["baseline"] = baseline
    axes = ("rpm",) if baseline else COMPARISON_AXES
    comparison["axes"] = list(axes)
    notes = comparison["notes"]
    if baseline:
        whose = "this experiment is" if experiment.kind == "baseline" else f"the base {base_experiment.id} is"
        notes.append(f"{whose} a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a "
                     "speed is the drive's, a background")
    own = positions_with_levels(experiment)
    theirs = positions_with_levels(base_experiment)
    shared = [position for position in own if position in theirs]
    comparison["positions"] = shared
    # Why the microphones have no mean, the reason found: a side without a level, or none shared.
    if not own:
        comparison["mean_why"] = "this experiment has no settled dwell with a level"
    elif not theirs:
        comparison["mean_why"] = "the base has no settled dwell with a level"
        notes.append(f"the base {base_experiment.id} has no settled dwell with a level at any microphone: no level is "
                     "compared")
    elif not shared:
        comparison["mean_why"] = "the two have no microphone in common"
    if own and theirs and shared != own:
        missing = [position for position in own if position not in shared]
        notes.append(f"the base {base_experiment.id} has no settled dwell with a level at the {joined_words(missing)} "
                     f"microphone(s): the microphones' mean is taken over {joined_words(shared) if shared else 'none'}")
    if base_experiment.offsets_known != experiment.offsets_known:
        notes.append("the offsets of one side's microphones are unknown, its levels at the INMP441's nominal sensitivity "
                     "and the other's less their offsets: each difference carries that microphone's offset")
    for axis in axes:
        notes += turning_back_notes(base_experiment, axis)
    speeds = {point["target_rpm"]: point["rpm"] for point in points}
    orders = tone_orders(propeller_blades(experiment), motor_pole_pairs(experiment))
    level_positions = own + ([MEAN_POSITION] if shared else [])
    rows = []

    def keep(axis, quantity, position, compared):
        for row in compared:
            row.update({"experiment": experiment.id, "base": base_experiment.id, "axis": axis, "quantity": quantity,
                        "position": position or "", "rpm": speeds.get(row["target_rpm"])})
            rows.append(row)

    for axis in axes:
        for quantity in COMPARED_LEVELS:
            for position in level_positions:
                value_of = level_of(quantity, position, shared)
                own_points = settled_along(experiment, axis, value_of)
                base_points = settled_along(base_experiment, axis, value_of)
                compared, entries, sweeps = compare_points(own_points, base_points, False, axis)
                # A point within 3 dB of a room's floor, either side's, is a bound ([`floor_verdict`]).
                notes = mark_floors(compared, level_floor(experiment, value_of), level_floor(base_experiment, value_of))
                keep(axis, quantity, position, compared)
                verdict, why = floor_verdict(entries, notes, sweeps)
                if verdict is None and why is None:
                    why = missing_verdict_words(experiment, base_experiment, axis, position, theirs, own_points,
                                                base_points, compared)
                comparison["verdicts"].append({"axis": axis, "quantity": quantity, "position": position,
                                               "verdict": verdict, "why": why})
        for position in own:
            for member, prefix in (("z_bands_db", "z"), ("a_bands_db", "a")):
                for band, compared in compare_bands(experiment, base_experiment, axis, position, member):
                    keep(axis, f"{prefix}_{THIRD_OCTAVE_NOMINAL[band]}", position, compared)
            # Each tone by its order of the shaft: the base's, read at the same order of its own speed
            # when its windows were read ([`window_acoustics`]).
            for name, order in orders:
                compared, _, _ = compare_points(settled_along(experiment, axis, tone_of(position, order)),
                                                settled_along(base_experiment, axis, tone_of(position, order)), False,
                                                axis)
                keep(axis, f"tone_{name}_db", position, compared)
        for quantity in COMPARED_LOADS[axis]:
            # Against a baseline, the thrust and g/W in their own units alone, as deltas.csv gives the
            # thrust: a share of a baseline's thrust, the cell's noise, would say nothing.
            percent = not (baseline and quantity in BASELINE_UNITS_ALONE)
            compared, entries, sweeps = compare_points(settled_along(experiment, axis, load_of(experiment, quantity)),
                                                       settled_along(base_experiment, axis,
                                                                     load_of(base_experiment, quantity)), percent, axis)
            keep(axis, quantity, None, compared)
            # The load's verdict judged in its own unit, its sweeps' scatter too; its numbers in %.
            percent_entries = []
            for row in compared:
                if row["delta_percent"] is not None:
                    percent_entries.append((row["x"], row["delta_percent"], None))
            comparison["loads"].append({"axis": axis, "quantity": quantity,
                                        "verdict": comparison_verdict(entries, sweeps),
                                        "percent": comparison_verdict(percent_entries, sweeps)})
        # The wake's pressure and the local loading's ratio (doc/analysis.md, "Local loading"), beside
        # the loads and judged by no verdict: against a baseline, the wake in pascals alone, as a
        # share of the motor's own wake, about 0 Pa, would say nothing, and no ratio, which a
        # baseline has not. A point at the SDP810's full scale, either side, is noted.
        for quantity in WAKE_COMPARED:
            if baseline and quantity == "local_loading_ratio":
                continue
            if quantity == "local_loading_ratio":
                own_points = ratio_along(experiment, axis)
                base_points = ratio_along(base_experiment, axis)
            else:
                own_points = settled_along(experiment, axis, load_of(experiment, quantity))
                base_points = settled_along(base_experiment, axis, load_of(base_experiment, quantity))
            compared, _, _ = compare_points(own_points, base_points, not baseline, axis)
            mark_full_scale(compared, full_scale_targets(experiment), full_scale_targets(base_experiment))
            keep(axis, quantity, None, compared)
    rows.sort(key=comparison_order(points, axes, orders))
    comparison["rows"] = rows
    for axis in axes:
        comparison["headlines"][axis] = headline_words(comparison, axis)
    return comparison


def full_scale_targets(experiment):
    """**The targets of an experiment's settled points whose wake is a bound** ([`wake_bounds`]): a
    set, as only membership is asked."""
    return {row.target_rpm for row in experiment.rows if is_settled(row) and row.derived.get("wake_bound")}


def mark_full_scale(rows, own_targets, base_targets):
    """**Each compared point whose wake is at the SDP810's full scale**, either side
    ([`EXPERIMENT_AT_FULL_SCALE`]): its own point's target among `own_targets`, or either of the
    base's two points its value lies between among `base_targets`; the delta still given, as
    [`mark_floors`] gives a level at its floor."""
    for row in rows:
        if row["base_value"] is None:
            continue
        own_at = row["target_rpm"] in own_targets
        base_at = any(target in base_targets for target in row["neighbours"])
        if own_at and base_at:
            row["note"] = BOTH_AT_FULL_SCALE
        elif own_at:
            row["note"] = EXPERIMENT_AT_FULL_SCALE
        elif base_at:
            row["note"] = BASE_AT_FULL_SCALE


def load_of(experiment, quantity):
    """**A function giving a dwell's load of `quantity`** ([`dwell_load`]), for [`settled_along`]."""
    return lambda row: dwell_load(experiment, row, quantity)


def tone_of(position, order):
    """**A function giving a dwell's tone of `order` at `position`**, as its window's reading found
    it ([`window_acoustics`], [`window_tones`]): None where none was read."""

    def tone(row):
        entry = row.acoustics.get(position)
        if entry is None:
            return None
        return entry["tones_db"].get(order)

    return tone


def has_axis(experiment, axis):
    """Whether any settled dwell of the experiment has a value along `axis` ([`dwell_load`])."""
    for row in experiment.rows:
        if is_settled(row) and dwell_load(experiment, row, axis) is not None:
            return True
    return False


def missing_verdict_words(experiment, base_experiment, axis, position, theirs, own_points, base_points, rows):
    """**Why a level has no verdict along an axis** (doc/analysis.md, "Comparisons and verdicts"),
    the reason found, as verdicts.csv and the report give it after "not compared:": the base has no
    level at the microphone; this experiment, or the base, has no settled point with a value along
    the axis, or none with both it and the level; else no point lies within the base's range, or
    where it turns back ([`interpolation_along`]). `theirs` the base's microphones with levels,
    `own_points` and `base_points` the two sides' [`settled_along`], `rows` the points compared."""
    if position != MEAN_POSITION and position not in theirs:
        return "the base has no level at this microphone"
    along = AXIS_ARTICLES[axis]
    level = "this level at the microphones both have" if position == MEAN_POSITION else "this level here"
    if not own_points:
        if not has_axis(experiment, axis):
            return f"this experiment has no settled point with {along}"
        return f"this experiment has no settled point with both {along} and {level}"
    if not base_points:
        if not has_axis(base_experiment, axis):
            return f"the base has no settled point with {along}"
        return f"the base has no settled point with both {along} and {level}"
    name, _ = AXIS_WORDS[axis]
    for row in rows:
        if row["note"] == BASE_TURNS_BACK:
            return f"every point lies outside the base's range of {name} or where it turns back"
    return f"no point lies within the base's range of {name}"


def turning_back_notes(base_experiment, axis):
    """**Where the base's thrust or power falls as its speed rises** (doc/analysis.md, "Comparisons
    and verdicts"): its settled points along `axis` in the order of their targets, each fall from
    one to the next a stretch, those that follow one another joined; a note naming them, as a point
    two of the base's stretches hold has no base value there ([`interpolation_along`]). None along
    the speed, which the base's points are sorted by."""
    if axis == "rpm":
        return []
    walked = sorted(settled_along(base_experiment, axis, load_of(base_experiment, "rpm")), key=lambda point: point[0])
    runs = []
    for first, second in zip(walked, walked[1:]):
        if second[1] >= first[1]:
            continue
        if runs and runs[-1][1] == first[0]:
            # This fall begins where the last one ended: one run.
            runs[-1][1] = second[0]
        else:
            runs.append([first[0], second[0]])
    if not runs:
        return []
    name, _ = AXIS_WORDS[axis]
    stretches = joined_words([f"from {format_number(start)} to {format_number(end)} RPM" for start, end in runs])
    return [f"the base {base_experiment.id}'s {name} falls as its speed rises, {stretches}: a point whose {name} two "
            f"stretches of the base hold, at two speeds, has no base value there ({BASE_TURNS_BACK})"]


def compare_bands(experiment, base_experiment, axis, position, member):
    """**Each band's points against the base's**, band by band ([`settled_bands_along`],
    [`compare_points`]): (the band's number among the 31, its rows) for each band; a band is set
    against the base's points that have it, sorted along the axis by their own x for it, or walked
    in the order of their targets along thrust and power."""
    own = settled_bands_along(experiment, axis, position, member)
    theirs = settled_bands_along(base_experiment, axis, position, member)
    compared = []
    for band in range(len(THIRD_OCTAVE_NOMINAL)):
        points = []
        for target, xs, levels in own:
            if numpy.isfinite(levels[band]):
                points.append((target, float(xs[band]), float(levels[band]), None, 0))
        base_points = []
        for target, xs, levels in theirs:
            if numpy.isfinite(levels[band]):
                base_points.append((target, float(xs[band]), float(levels[band]), None, 0))
        base_points.sort(key=lambda point: point[1])
        rows, _, _ = compare_points(points, base_points, False, axis)
        compared.append((band, rows))
    return compared


def comparison_order(points, axes, orders):
    """**comparisons.csv's order**, as a sort key for its rows: by the experiment's settled point in
    speed order, then the axis, then the quantity -- the levels, the bands unweighted then
    A-weighted, the tones, the loads -- then the microphone, the mean after them."""
    point_place = {}
    for number, point in enumerate(points):
        point_place[point["target_rpm"]] = number
    quantities = list(COMPARED_LEVELS)
    quantities += [f"z_{nominal}" for nominal in THIRD_OCTAVE_NOMINAL]
    quantities += [f"a_{nominal}" for nominal in THIRD_OCTAVE_NOMINAL]
    quantities += [f"tone_{name}_db" for name, _ in orders]
    quantities += ["thrust_g", "power_w", "grams_per_watt", "rpm"]
    quantities += list(WAKE_COMPARED)
    quantity_place = {quantity: number for number, quantity in enumerate(quantities)}
    position_place = {position: number for number, position in enumerate(POSITIONS + (MEAN_POSITION, ""))}

    def key(row):
        return (point_place.get(row["target_rpm"], len(point_place)), list(axes).index(row["axis"]),
                quantity_place[row["quantity"]], position_place[row["position"]])

    return key


def verdict_entry(comparison, axis, quantity, position):
    """**A level's entry along an axis at a microphone, or the mean**: its verdict and why it has
    none ([`missing_verdict_words`]); None where the comparison holds no such entry, as the mean of
    two experiments with no microphone in common."""
    for entry in comparison["verdicts"]:
        if (entry["axis"], entry["quantity"], entry["position"]) == (axis, quantity, position):
            return entry
    return None


def verdict_of(comparison, axis, quantity, position):
    """**A level's verdict along an axis at a microphone, or the mean**: None where there is none."""
    entry = verdict_entry(comparison, axis, quantity, position)
    if entry is None:
        return None
    return entry["verdict"]


def load_verdict_of(comparison, axis, quantity):
    """**A load's verdict along an axis**, in its unit and in %: None where there is none."""
    for entry in comparison["loads"]:
        if (entry["axis"], entry["quantity"]) == (axis, quantity):
            return entry
    return None


def scatter_words(verdict):
    """**Why a verdict's scatter is not known**, after its words: with one sweep here or at the base,
    there is no scatter to judge by; else a point measured in one sweep only."""
    if verdict["scatter_known"]:
        return ""
    if verdict["one_sweep"]:
        return "; one sweep, no scatter to judge by"
    return "; the sweeps' scatter is not known at every point"


def level_verdict_words(verdict, unit="dB", why=None):
    """**A level's verdict in words** (doc/analysis.md, "Comparisons and verdicts"), as verdicts.csv
    and the report's table give it: "the same at every point", "no difference beyond the sweeps'
    scatter", "louder", "quieter", or "mixed" with the least and the greatest delta, and why the
    scatter is not known where it is not ([`scatter_words`]); "not compared" and `why`, the reason
    found ([`missing_verdict_words`]), without a verdict, or, without a reason given, as no point
    lies within the base's range."""
    if verdict is None:
        if why is None:
            why = "no point lies within the base's range"
        return f"not compared: {why}"
    if verdict["sign"] == "same":
        # Every delta exactly 0: no scatter needed to judge it.
        return "the same at every point" + floor_points_words(verdict, "; ")
    if verdict["sign"] == "within":
        words = "no difference beyond the sweeps' scatter"
    elif verdict["sign"] == "above":
        words = "louder"
    elif verdict["sign"] == "below":
        words = "quieter"
    else:
        # To a hundredth, as the table beside it gives the deltas: a tenth would make small ones -0.0.
        least = signed_words(verdict["least_delta"], 2)
        greatest = signed_words(verdict["greatest_delta"], 2)
        words = f"mixed, from {least} to {greatest} {unit}"
    return words + bound_words(verdict, ", by at least each delta: ") + scatter_words(verdict) + floor_points_words(
        verdict, "; ")


def bound_words(verdict, opening):
    """**Why a verdict's deltas are bounds**, after `opening` ([`floor_verdict`]): the base, or this
    experiment, within 3 dB of its room's floor at every point; nothing where they are deltas of
    levels above both floors."""
    if verdict.get("bound") == "lower":
        return f"{opening}the base lies within {FLOOR_MARGIN_DB:g} dB of its room's floor"
    if verdict.get("bound") == "upper":
        return f"{opening}this experiment lies within {FLOOR_MARGIN_DB:g} dB of its room's floor"
    return ""


def floor_points_words(verdict, opening):
    """**The points a verdict left out**, as at a room's floor ([`floor_verdict`]), after `opening`;
    nothing when it left none out."""
    count = verdict.get("floor_points", 0)
    if not count:
        return ""
    return f"{opening}{count} point{'' if count == 1 else 's'} within {FLOOR_MARGIN_DB:g} dB of a room's floor left out"


def axis_value_words(value, axis):
    """An axis's value in a sentence: thrust and power to a tenth, the speed whole with its commas."""
    if axis == "rpm":
        return f"{value:,.0f}"
    return f"{value:.1f}"


def signed_words(value, places=None):
    """**A delta in a sentence, its sign before it**, a thousands separator past 999: to `places`
    decimals; without them to a tenth, or to a hundredth where a tenth would read 0.0, so that no
    small delta reads -0.0 or +0.0. One that rounds to nothing at its decimals is 0 unsigned, 0.00."""
    if places is None:
        places = 1 if round(value, 1) != 0.0 else 2
    if round(value, places) == 0.0:
        return f"{0.0:.{places}f}"
    return f"{value:+,.{places}f}"


def size_words(value):
    """**A delta's size in a sentence**, unsigned, as [`signed_words`] takes its decimals: "1.6",
    "0.04", "12,126.1"."""
    places = 1 if round(value, 1) != 0.0 else 2
    return f"{abs(value):,.{places}f}"


def range_words(first, second):
    """**A verdict's range in a sentence**, "from -0.9 to -2.4": both to a tenth, or both to a
    hundredth where a tenth would make either 0.0 ([`signed_words`])."""
    places = 1
    if round(first, 1) == 0.0 or round(second, 1) == 0.0:
        places = 2
    return f"from {signed_words(first, places)} to {signed_words(second, places)}"


def loudness_words(verdict):
    """**The headline's loudness**, on the microphones' energy mean of the A-weighted levels: "1.6
    dB(A) quieter on the microphones' mean (from -0.9 to -2.4)", the deltas nearest 0 and furthest
    from it ([`range_words`]); mixed with the least and the greatest, to a hundredth, as the
    verdicts' table gives them; no difference beyond the scatter with the mean; the same at every
    point when every delta is 0."""
    mean = verdict["mean_delta"]
    near = verdict["nearest_delta"]
    far = verdict["furthest_delta"]
    # A bound's "at least" first, the floor's words and the points left out after.
    least = "at least " if verdict.get("bound") else ""
    after = bound_words(verdict, ", as ") + floor_points_words(verdict, ", ")
    if verdict["sign"] == "same":
        return "the same on the microphones' mean at every point" + after
    if verdict["sign"] == "above":
        return f"{least}{size_words(mean)} dB(A) louder on the microphones' mean ({range_words(near, far)}){after}"
    if verdict["sign"] == "below":
        return f"{least}{size_words(mean)} dB(A) quieter on the microphones' mean ({range_words(near, far)}){after}"
    if verdict["sign"] == "mixed":
        return (f"mixed on the microphones' mean, from {signed_words(verdict['least_delta'], 2)} to "
                f"{signed_words(verdict['greatest_delta'], 2)} dB(A), {signed_words(mean)} on average{after}")
    return (f"no louder or quieter on the microphones' mean beyond the sweeps' scatter, {signed_words(mean)} dB(A) on "
            f"average{after}")


def load_words(entry, quantity, in_units=False):
    """**The headline's load**, in %: "9.8 % more electrical power (from +7.1 to +12.0 %)", its sign
    its verdict's in its own unit, with the sweeps' scatter in that unit ([`comparison_verdict`]);
    with `in_units`, in that unit too, "13.0 g more thrust (from +8.2 to +20.1 g)", as against a
    baseline, whose thrust is the cell's noise and a share of it would say nothing. Mixed with the
    least and the greatest to a hundredth; the same at every point when every delta is 0."""
    name, unit = LOAD_WORDS[quantity]
    if entry is None or entry["verdict"] is None:
        return f"no {name} to compare"
    numbers = entry["verdict"]
    unit_words = f" {unit}"
    if not in_units:
        numbers = entry["percent"]
        unit_words = " %"
    if numbers is None:
        # No base value but 0, which has no share.
        return f"no {name} to compare"
    mean = numbers["mean_delta"]
    near = numbers["nearest_delta"]
    far = numbers["furthest_delta"]
    sign = entry["verdict"]["sign"]
    if sign == "same":
        return f"the same {name} at every point"
    if sign == "above":
        return f"{size_words(mean)}{unit_words} more {name} ({range_words(near, far)}{unit_words})"
    if sign == "below":
        return f"{size_words(mean)}{unit_words} less {name} ({range_words(near, far)}{unit_words})"
    if sign == "mixed":
        return (f"{name} mixed, from {signed_words(numbers['least_delta'], 2)} to "
                f"{signed_words(numbers['greatest_delta'], 2)}{unit_words}")
    return f"{name} within the sweeps' scatter, {signed_words(mean)}{unit_words} on average"


def judgement_words(loud, entry, axis):
    """**The headline's last words**, loudness and efficiency together: at equal thrust with the
    power, less of it more efficient; at equal power with the thrust, more of it stronger; a mixed,
    no-difference or same side said as it is."""
    load_sign = None
    if entry is not None and entry["verdict"] is not None:
        load_sign = entry["verdict"]["sign"]
    if axis == "thrust_g":
        joined = {("below", "below"): "quieter and more efficient", ("above", "below"): "louder but more efficient",
                  ("below", "above"): "quieter but less efficient", ("above", "above"): "louder and less efficient"}
        sides = {"below": "more efficient", "above": "less efficient", "mixed": "mixed in efficiency",
                 "within": "as efficient within the sweeps' scatter", "same": "as efficient"}
    else:
        joined = {("below", "above"): "quieter and stronger", ("above", "above"): "louder but stronger",
                  ("below", "below"): "quieter but weaker", ("above", "below"): "louder and weaker"}
        sides = {"above": "stronger", "below": "weaker", "mixed": "mixed in thrust",
                 "within": "as strong within the sweeps' scatter", "same": "as strong"}
    if (loud["sign"], load_sign) in joined:
        return joined[(loud["sign"], load_sign)]
    loudness = {"above": "louder", "below": "quieter", "mixed": "mixed in loudness",
                "within": "no louder or quieter beyond the sweeps' scatter", "same": "as loud"}[loud["sign"]]
    return f"{loudness}, and {sides.get(load_sign, 'nothing to weigh it against')}"


def above_hearing_words(verdict, why=None):
    """**The line above 18 kHz** under a headline, on the microphones' energy mean of the levels
    above 18 kHz: "Above 18 kHz: louder by 3.1 dB (from +2.6 to +3.8)."; without a verdict, why
    ([`missing_verdict_words`]), or, without a reason given, as no level there lies within the base's
    range."""
    if verdict is None:
        if why is None:
            why = "no level there lies within the base's range"
        return f"Above 18 kHz: not compared, as {why}."
    mean = verdict["mean_delta"]
    near = verdict["nearest_delta"]
    far = verdict["furthest_delta"]
    # A bound's "at least" ([`floor_verdict`]): a base with nothing above 18 kHz, its floor alone, makes
    # a propeller with a tone there louder by at least what it reads, never by exactly that.
    least = "at least " if verdict.get("bound") else ""
    after = bound_words(verdict, ", as ") + floor_points_words(verdict, ", ")
    if verdict["sign"] == "same":
        words = f"Above 18 kHz: the same at every point{after}."
    elif verdict["sign"] == "above":
        words = f"Above 18 kHz: louder by {least}{size_words(mean)} dB ({range_words(near, far)}){after}."
    elif verdict["sign"] == "below":
        words = f"Above 18 kHz: quieter by {least}{size_words(mean)} dB ({range_words(near, far)}){after}."
    elif verdict["sign"] == "mixed":
        words = (f"Above 18 kHz: mixed, from {signed_words(verdict['least_delta'], 2)} to "
                 f"{signed_words(verdict['greatest_delta'], 2)} dB, {signed_words(mean)} on average{after}.")
    else:
        words = f"Above 18 kHz: no difference beyond the sweeps' scatter, {signed_words(mean)} dB on average{after}."
    return words


def headline_words(comparison, axis):
    """**An axis's headline** (doc/analysis.md, "Comparisons and verdicts"), on the microphones'
    energy mean of the A-weighted levels together with the loads: "At equal thrust (6.8 to 24.5 g, 4
    points): 1.6 dB(A) quieter on the microphones' mean (from -0.9 to -2.4), and 9.8 % more
    electrical power (from +7.1 to +12.0 %): quieter but less efficient." At equal speed, the
    loudness, the thrust and the power, each with its sign, in % or, against a baseline, in g and W.
    With one sweep, it says there is no scatter to judge by; not compared, why. Returns {"words",
    "above_18khz", the line above 18 kHz ([`above_hearing_words`]), "short", the experiments table's
    "-1.6 dB(A), +9.8 % W" at equal thrust, else None}."""
    name, unit = AXIS_WORDS[axis]
    loud_entry = verdict_entry(comparison, axis, "a_weighted_db", MEAN_POSITION)
    above_entry = verdict_entry(comparison, axis, "above_18khz_db", MEAN_POSITION)
    # Without a mean's entry, the microphones' mean is not taken at all: the comparison says why.
    if above_entry is None:
        above = above_hearing_words(None, comparison.get("mean_why"))
    else:
        above = above_hearing_words(above_entry["verdict"], above_entry.get("why"))
    headline = {"words": None, "above_18khz": above, "short": None}
    loud = loud_entry["verdict"] if loud_entry is not None else None
    if loud is None:
        why = loud_entry.get("why") if loud_entry is not None else comparison.get("mean_why")
        if why is None:
            why = f"no point lies within the base's range of {name}"
        headline["words"] = f"At equal {name}: not compared, as {why}."
        return headline
    count = f"{loud['points']} point" if loud["points"] == 1 else f"{loud['points']} points"
    opening = (f"At equal {name} ({axis_value_words(loud['x_low'], axis)} to {axis_value_words(loud['x_high'], axis)} "
               f"{unit}, {count})")
    if axis == "rpm":
        # Against a baseline, the loads in their own units: its thrust is the cell's noise.
        in_units = comparison.get("baseline", False)
        thrust = load_words(load_verdict_of(comparison, axis, "thrust_g"), "thrust_g", in_units)
        power = load_words(load_verdict_of(comparison, axis, "power_w"), "power_w", in_units)
        words = f"{opening}: {loudness_words(loud)}, {thrust} and {power}."
    else:
        load = "power_w" if axis == "thrust_g" else "thrust_g"
        entry = load_verdict_of(comparison, axis, load)
        words = f"{opening}: {loudness_words(loud)}, and {load_words(entry, load)}: {judgement_words(loud, entry, axis)}."
    if loud["one_sweep"]:
        words += " With one sweep, there is no scatter to judge by."
    headline["words"] = words
    if axis == "thrust_g":
        power = load_verdict_of(comparison, axis, "power_w")
        if power is not None and power["percent"] is not None:
            # A bound's direction before it: at least a rise, at most a fall ([`floor_verdict`]).
            bound = {"lower": "at least ", "upper": "at most "}.get(loud.get("bound"), "")
            headline["short"] = (f"{bound}{signed_words(loud['mean_delta'])} dB(A), "
                                 f"{signed_words(power['percent']['mean_delta'])} % W")
    return headline


def loose_bands(counts, rate_hz):
    """**A loose microphone file's one-third-octave bands and its level above 18 kHz** (doc/analysis.md,
    "Acoustics"), at the nominal sensitivity, no offset taken off: from the same Welch power an
    experiment's window takes ([`dwell_power`], [`window_bands`]), so that a file's bands are the same
    loose or in an experiment. (None, None, None) for a file too short for a spectrum."""
    frequencies, power = dwell_power(counts, rate_hz)
    if len(frequencies) < 2:
        return None, None, None
    spectrum = {"power": power, "band_hz": float(frequencies[1] - frequencies[0]), "offset_db": 0.0,
                "rate_hz": rate_hz}
    return window_bands(spectrum)


def analyze_loose(recording, settings=None):
    """**A loose WAV file** (doc/analysis.md, "The analyzer"; doc/bringup.md): its record id and
    position from its name ([`bringup.record_of`]); for a microphone's file, its start left out
    until its sound above 10 Hz settles ([`bringup.unsettled_start`]), then its levels at the nominal
    sensitivity, its unweighted level and its peak above 10 Hz ([`bringup.above_slow_return`]), no
    offset (no position's calibration applies), its spectrum, its one-third-octave bands and level
    above 18 kHz ([`loose_bands`]), and its fine spectrum with its peaks, the beacons' comb and the
    display's lines ([`bringup.sound_file`]); for a vibration file, its axes' RMS, means and spectra,
    in the axes the board wrote, the stand's. A file of the tap test's records gets the spectra after
    its taps too ([`bringup.tap_analysis`])."""
    if settings is None:
        settings = bringup.Settings()
    record = {"experiment": "", "file": recording.where, "name": recording.name, "notes": []}
    identifier, where = bringup.record_of(recording.name)
    record["record_id"] = identifier
    record["record_position"] = where
    try:
        wav = read_wav(recording.read())
    except (ValueError, OSError, struct.error) as error:
        record["error"] = f"not a WAV file the analyzer reads ({error})"
        record["notes"].append(record["error"])
        return record
    record.update({"frames": wav.frames, "rate_hz": wav.rate_hz, "bits": wav.bits, "channels": wav.channels,
                   "seconds": wav.frames / wav.rate_hz if wav.rate_hz else None})
    record["notes"] += wav.notes
    tap_axis = settings.tap_axis(identifier) if identifier is not None else None
    if wav.channels == 1:
        if where in POSITIONS:
            record["position"] = where
        whole = wav.counts(0)
        # The file above 10 Hz, filtered whole and then cut, so that no cut makes an edge of its own
        # for the filter: the offset's slow return after the start lies below it.
        above = bringup.above_slow_return(whole, wav.rate_hz)
        # The microphone's start, left out until its level above 10 Hz settles: the board starts its
        # bus for each recording.
        left_out = bringup.unsettled_start(whole, wav.rate_hz, above)
        record["start_left_out_s"] = left_out / wav.rate_hz
        counts = whole
        steady = above
        if left_out:
            record["notes"].append(f"its first {left_out / wav.rate_hz:.2f} s left out: the microphone settling after "
                                   "its bus started")
            counts = whole[left_out:]
            steady = above[left_out:] if above is not None else None
        record.update(sound_levels(counts, wav.rate_hz))
        # Its unweighted level and its peak above 10 Hz, as the offset's slow return after the start
        # lies below it: its A-weighted level and its bands as they were.
        if steady is not None and record["unweighted_db"] is not None:
            record["unweighted_db"] = level_db(float(numpy.mean(steady * steady)))
            peak = float(numpy.max(numpy.abs(steady)))
            record["peak_dbfs"] = 20.0 * math.log10(peak / 2.0 ** 23) if peak > 0 else None
        if wav.rate_hz != SAMPLE_RATE_HZ:
            record["notes"].append(f"at {wav.rate_hz} a second: A-weighted by IEC 61672-1's poles through the bilinear "
                                   "transform, not the board's filter, which is for 48,000")
        frequencies, levels = welch_spectrum(counts, wav.rate_hz)
        record["spectrum"] = {"frequencies_hz": frequencies, "levels_db": levels, "unit": "dB SPL per band"}
        record["z_bands_db"], record["a_bands_db"], record["above_18khz_db"] = loose_bands(counts, wav.rate_hz)
        record["fine"] = bringup.sound_file(counts, wav.rate_hz, NOMINAL_DB)
        if tap_axis is not None:
            highest_hz = min(bringup.TAP_SOUND_HIGHEST_HZ, wav.rate_hz / 2.0)
            # Filtered whole and then cut, as the levels are.
            sound = bringup.without_offset(whole, wav.rate_hz)[left_out:]
            record["tap"] = bringup.tap_analysis({"sound": sound}, wav.rate_hz, "sound", highest_hz, damped=False)
    else:
        if wav.channels == 4 and wav.bits == 16:
            record["kind"] = "vibration"
            summary = vibration_summary(wav, DEFAULT_VIBRATION_COUNTS_PER_G)
            record.update(summary)
            # Its samples at full scale, ±16 g, on any axis: a tap too hard (bring-up's tap test).
            axes = wav.samples[:, :3]
            record["vibration_full_scale"] = int(numpy.sum((axes <= bringup.FULL_SCALE_COUNTS[0])
                                                           | (axes >= bringup.FULL_SCALE_COUNTS[1])))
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
            if tap_axis is not None:
                # Each axis in mg as the file holds it, the stand's: the taps found in the record's own.
                channels = {}
                for axis, name in enumerate(bringup.AXES):
                    channels[name] = wav.samples[:, axis] / DEFAULT_VIBRATION_COUNTS_PER_G * 1000.0
                record["tap"] = bringup.tap_analysis(channels, wav.rate_hz, tap_axis, wav.rate_hz / 2.0)
        else:
            record["notes"].append(f"{wav.channels} channels: neither a microphone's file nor the vibration sensor's")
    return record


def check_experiment(experiment, zero_rule):
    """**One experiment's check and its board's report** ([`analyze_experiment`], [`check_results`]),
    a defect in the analyzer said among its problems, never a crash: its outcome. With the zero rule
    "auto", the rule is found first ([`zero_rule_trial`]) and the check held to it, as it would be
    were that rule given; the outcome's `zero_rule` says which, and what each rule found."""
    rule = zero_rule
    chosen = {"option": zero_rule, "used": zero_rule, "found": None, "last": None, "line": None}
    if zero_rule == AUTO_ZERO_RULE:
        try:
            chosen = zero_rule_trial(experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            chosen = {"option": zero_rule, "used": "last", "found": None, "last": None, "line": None}
            experiment.problems.append("the analyzer failed on the zero rule's trial, and holds points.csv to the last "
                                       "zero: " + traceback.format_exc(limit=3))
        rule = chosen["used"]
    try:
        outcome = analyze_experiment(experiment, rule)
    except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
        outcome = {"comparisons": [], "recordings": [], "verdict": "not run", "compared": 0, "both_empty": 0,
                   "unchecked": 0, "disagreements": [], "not_checked": [], "windows": len(experiment.rows),
                   "windows_worked_out": 0, "missing_columns": [], "room": None}
        experiment.problems.append("the analyzer failed on this experiment: " + traceback.format_exc(limit=3))
    outcome["zero_rule"] = chosen
    # The board's report, from the experiment's own files alone.
    try:
        outcome["results"] = check_results(experiment)
    except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
        outcome["results"] = {"verdict": "not run", "compared": 0, "disagreements": [], "comparisons": [],
                              "refused": "the analyzer failed on results.json", "refused_part": None}
        experiment.problems.append("the analyzer failed on results.json: " + traceback.format_exc(limit=3))
    # The board's own health over the run, from health.csv alone (tools/analyzer/health.py).
    try:
        outcome["health"] = health.examine(experiment)
    except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
        outcome["health"] = {"recorded": False, "words": "the analyzer failed on health.csv, as the folder's problems "
                                                         "say"}
        experiment.problems.append("the analyzer failed on health.csv: " + traceback.format_exc(limit=3))
    return outcome


def check_order(experiments):
    """**The order the experiments' files are read in** ([`analyze`]): each one before its base
    where it can be, the inputs' order otherwise, so that when a base's files are read, the loudest
    points set against them are already found, and its Welch powers can be let go at once
    ([`release_readings`]). A cycle of bases, each the other's, goes in the inputs' order."""
    # How many experiments not yet placed name each one their base.
    naming = {}
    for experiment in experiments:
        naming[experiment.id] = 0
    for experiment in experiments:
        if experiment.base_experiment is not None:
            naming[experiment.base_experiment.id] += 1
    ordered = []
    placed = set()
    while len(ordered) < len(experiments):
        chosen = None
        for experiment in experiments:
            if experiment.id not in placed and naming[experiment.id] == 0:
                chosen = experiment
                break
        if chosen is None:
            # Each one left is in a cycle of bases, or the base of one: the first in the inputs' order.
            for experiment in experiments:
                if experiment.id not in placed:
                    chosen = experiment
                    break
        ordered.append(chosen)
        placed.add(chosen.id)
        if chosen.base_experiment is not None and chosen.base_experiment.id not in placed:
            naming[chosen.base_experiment.id] -= 1
    return ordered


def files_at(experiment, rows):
    """**The microphones' files of these windows** ([`file_for`]), by name."""
    names = set()
    for row in rows:
        for position in POSITIONS:
            name = file_for(experiment, row, position)
            if name is not None:
                names.add(name)
    return names


def release_readings(experiments, read, waiting):
    """**Each file's reading let go once no later step reads it** ([`sound_reading`]): of the
    experiments whose files are `read`, a reading is kept only at the loudest dwell of one whose
    loudest point is `waiting` for its base's files, and at the settled dwells of one that an
    experiment not yet read names its base, as its loudest point may take any of them
    ([`base_dwell`]). Everything else -- the bands, the spectra, the tones, the noise map -- is
    already worked out from it ([`window_acoustics`])."""
    waiting_ids = set(experiment.id for experiment in waiting)
    for experiment in experiments:
        if experiment.id not in read or not experiment.sound_readings:
            continue
        needed = set()
        if experiment.id in waiting_ids:
            found = loudest_dwell(experiment)
            if found is not None:
                needed |= files_at(experiment, [found[0]])
        for other in experiments:
            if other.base_experiment is experiment and other.id not in read:
                settled = [row for row in experiment.rows if is_settled(row) and row.has_window()]
                needed |= files_at(experiment, settled)
                break
        kept = {}
        for name, reading in experiment.sound_readings.items():
            if name in needed:
                kept[name] = reading
        experiment.sound_readings = kept


def analyze(paths, base=None, zero_rule=AUTO_ZERO_RULE, settings=None):
    """**Analyze everything in `paths`**: the experiments, their bases, the loose recordings, and
    bring-up's checks on those, as `settings` asks ([`bringup.Settings`], its defaults bring-up's
    record ids). The zero rule "auto", the command line's default too, finds each experiment's
    ([`zero_rule_trial`]); "last" or "line" holds every experiment to that one."""
    if settings is None:
        settings = bringup.Settings()
    if zero_rule not in ZERO_RULE_CHOICES:
        raise ValueError(f"the zero rule is {', '.join(ZERO_RULE_CHOICES[:-1])} or {ZERO_RULE_CHOICES[-1]}, not "
                         f"{zero_rule}")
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
        # The room's air and the wake's rules (tools/analyzer/air.py), each the module's own number.
        "sdp810_calibration_hpa": air.SDP810_CALIBRATION_HPA, "wake_full_scale_pa": air.WAKE_FULL_SCALE_PA,
        "wake_zero_pa": air.WAKE_ZERO_PA, "ratio_zero_times": air.RATIO_ZERO_TIMES,
        "ratio_loading_least_pa": air.RATIO_LOADING_LEAST_PA, "standard_gravity_m_s2": air.STANDARD_GRAVITY,
        "standard_pressure_pa": air.STANDARD_PRESSURE_PA, "assumed_temperature_c": air.ASSUMED_TEMPERATURE_C,
        "assumed_humidity_percent": air.ASSUMED_HUMIDITY_PERCENT,
        "carbon_dioxide_fraction": air.CARBON_DIOXIDE_FRACTION,
    }
    inputs = find_inputs(paths)
    analysis.problems += inputs.problems
    analysis.notes += inputs.notes
    analysis.unreadable = inputs.unreadable
    seen = {}
    experiments = []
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
        experiments.append(experiment)
    # Each experiment's base: --base for all but itself, else the pack's index.json, else config.json.
    for experiment in experiments:
        if base and base != experiment.id:
            experiment.base, experiment.base_source = base, "--base"
        elif experiment.id in inputs.pack_bases:
            experiment.base, experiment.base_source = inputs.pack_bases[experiment.id], "the pack's index.json"
        elif experiment.base_named:
            experiment.base, experiment.base_source = str(experiment.base_named), "config.json"
    if base and base not in seen:
        analysis.notes.append(f"the base {base}, given with --base, is not among the inputs")
    for experiment in experiments:
        if experiment.base and experiment.base != experiment.id:
            experiment.base_experiment = seen.get(experiment.base)
    # Each experiment checked, and its acoustics worked out from its files' one reading (analysis.md,
    # "Acoustics"), each before its base where it can be ([`check_order`]): each recorded window's
    # bands, level above 18 kHz, spectrum and tones, each settled point's means, and the noise
    # across the run from each window's 1/24-octave bands as read; then the loudest point against its
    # base, once both are read. Each file's Welch power, 64 KiB at 48 kHz, is let go as soon as no
    # later step reads it ([`release_readings`]): a run of a thousand dwells at three microphones
    # holds some 230 MB of them, and the inputs' runs together several times that. Nothing the
    # acoustics find changes the check; each part is kept in the outcome only once it is whole, one
    # that failed left out of the report and said among the problems.
    outcomes = {}
    read = set()
    waiting = []
    for experiment in check_order(experiments):
        outcome = check_experiment(experiment, zero_rule)
        outcomes[experiment.id] = outcome
        try:
            window_acoustics(experiment, experiment_orders(experiment, experiments))
            outcome["points"] = settled_point_acoustics(experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            experiment.problems.append("the analyzer failed on the bands and the settled points: "
                                       + traceback.format_exc(limit=3))
        try:
            outcome["noise_map"] = noise_map(experiment)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            experiment.problems.append("the analyzer failed on the noise across the run: "
                                       + traceback.format_exc(limit=3))
        read.add(experiment.id)
        waiting.append(experiment)
        # Each loudest point whose experiment and base are both read now, the base's dwell nearest in
        # speed among its readings still kept.
        still = []
        for found in waiting:
            if found.base_experiment is not None and found.base_experiment.id not in read:
                still.append(found)
                continue
            try:
                outcomes[found.id]["loudest_point"] = loudest_point(found, found.base_experiment)
            except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
                found.problems.append("the analyzer failed on the loudest point: " + traceback.format_exc(limit=3))
        waiting = still
        release_readings(experiments, read, waiting)
    analysis.experiments = [(experiment, outcomes[experiment.id]) for experiment in experiments]
    # The comparisons (analysis.md, "Comparisons and verdicts"): each experiment against its base,
    # which needs the base's points too, kept only once whole, a failure said among the problems.
    for experiment, outcome in analysis.experiments:
        base_experiment = experiment.base_experiment
        if base_experiment is None or "points" not in outcome or "points" not in outcomes[base_experiment.id]:
            continue
        try:
            comparison = compare_with_base(experiment, base_experiment, outcome["points"])
            # The base's points beside each point's spectrum, where the two are compared at all.
            matched = [None] * len(outcome["points"])
            if comparison["compared"]:
                matched = nearest_base_points(outcome["points"], outcomes[base_experiment.id]["points"])
            outcome["comparison"] = comparison
            outcome["base_points"] = matched
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            experiment.problems.append("the analyzer failed on the comparison with the base: "
                                       + traceback.format_exc(limit=3))
    # Every reading let go already, but the frequencies they shared: what the report and the tables
    # need is in the outcomes and the rows' acoustics.
    for experiment, _ in analysis.experiments:
        experiment.sound_readings = {}
        experiment.sound_frequencies = {}
    for recording in inputs.recordings:
        try:
            record = analyze_loose(recording, settings)
        except Exception:  # noqa: BLE001  (one unreadable file must not stop the rest, nor the report)
            record = {"experiment": "", "file": recording.where, "name": recording.name, "notes": [],
                      "error": "the analyzer failed on this file: " + traceback.format_exc(limit=3)}
        if record.get("error"):
            analysis.problems.append(f"{recording.where}: {record['error']}")
        analysis.recordings.append(record)
    inputs.close()
    # Bring-up's checks (doc/bringup.md), the loose files grouped by record id: none without a loose
    # recording, and a defect in them said among the problems, never a crash.
    analysis.bringup_settings = settings
    if analysis.recordings:
        try:
            analysis.bringup = bringup.checks(analysis.recordings, settings, THIRD_OCTAVE_NOMINAL)
        except Exception:  # noqa: BLE001  (a defect in the analyzer, said in the report, not a crash)
            analysis.problems.append("the analyzer failed on bring-up's checks: " + traceback.format_exc(limit=3))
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


#: **The decimals an SVG chart's numbers keep**, a tenth of a point at most, 0.07 of a pixel on a
#: screen at 96 dots an inch, where matplotlib writes six ([`compact_tag`]): the charts of a run of
#: ten sweeps of 119 points against another propeller's then keep within 15 MB.
CHART_DECIMALS = 1


def compact_number(match):
    """A number matched, to [`CHART_DECIMALS`] decimals, its trailing zeros left out: "158.3",
    "72", "0.6"; minus zero as 0."""
    text = f"{float(match.group(0)):.{CHART_DECIMALS}f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def compact_tag(tag):
    """**An SVG start tag written compactly**, as it draws the same: each number of more decimals
    than [`CHART_DECIMALS`] to that many ([`compact_number`]), alike in every tag, so that a path,
    the figure's size and its viewBox still meet one another; a path's data on one line; and a
    text's rotation by 0, which matplotlib writes on every text, left out. Inside a start tag alone,
    where no text from an input ever is ([`chart_content`]): a point spectrum's chart is a third
    smaller so. An image's tag is left as matplotlib writes it: its transform scales each of its
    pixels, a map's column or band, so that a number cut short there would be cut once a pixel,
    and a map of a thousand columns end some ninety columns short of its axes' edge and its marks."""
    if tag.startswith("<image"):
        return tag
    # A number with more decimals than kept: `{{` in an f-string is a brace of the pattern's own.
    tag = re.sub(rf"-?[0-9]+\.[0-9]{{{CHART_DECIMALS + 1},}}", compact_number, tag)
    # str.replace inside the matched attribute alone: the path's line breaks, which matplotlib
    # writes before each of its commands, where a space already parts them.
    tag = re.sub(r' d="[^"]*"', lambda attribute: attribute.group(0).replace("\n", ""), tag)
    return re.sub(r' transform="rotate\(-?0 [^"]*\)"', "", tag)


def chart_content(figure, chart_format, tight=True):
    """**A figure as its chart's file holds it** (doc/analysis.md, "The analyzer"), the figure closed
    after; drawn to the edge of what it holds, as `bbox_inches="tight"` cuts it, or, `tight` False,
    at the figure's own size, for a chart laid out to hold its texts ([`point_chart_layout`]).

    - SVG ([`SVG`]), standalone, as text: matplotlib's XML prologue, the `xmlns`, a width, a height
      and a viewBox; every colour the light palette's as it is, no page's variable, on the figure's
      opaque background of the surface colour (chart_style's `figure.facecolor`); its text kept as
      text in the system's sans-serif ([`CHART_FONTS`]); its ids from chart_style's salt and no
      date in its metadata, so that the same inputs give the same bytes; written compactly
      ([`compact_tag`]), as a run of a thousand dwells draws hundreds of charts.
    - PNG ([`PNG`]), as bytes: the same chart at 150 dots an inch, on the same background."""
    # None: the figure's own size, as savefig takes it.
    box = "tight" if tight else None
    if chart_format == PNG:
        drawn = io.BytesIO()
        figure.savefig(drawn, format="png", dpi=PNG_DOTS_PER_INCH, bbox_inches=box)
        pyplot.close(figure)
        return drawn.getvalue()
    buffer = io.StringIO()
    figure.savefig(buffer, format="svg", bbox_inches=box, metadata={"Date": None})
    pyplot.close(figure)
    text = buffer.getvalue()
    # The system's sans-serif for every text. matplotlib 3.10 and later name the family in
    # `font-family`; 3.6 to 3.9 in the `font` shorthand, after the style, the weight and the size,
    # which are kept: `font: 10px 'DejaVu Sans', ...`, or at 3.6.0 `font: 10px 'sans-serif'`, which
    # CSS reads as a family of that name, so that a viewer would draw it in its default font, a
    # serif one. `\1` in a replacement is what the first group in parentheses matched.
    def fonts_of(tag):
        """A start tag, matched, as it is written with its fonts the system's sans-serif, compactly."""
        written = re.sub(r"font: ([^;\"]*?[0-9.]+px) [^;\"]*", r"font: \1 " + CHART_FONTS, tag.group(0))
        return compact_tag(re.sub(r"font-family:[^;\"]*", "font-family: " + CHART_FONTS, written))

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


def chart_against_speed(groups, y_label, speeds_simulated, chart_format, reference=None, note=None, x_label=None):
    """**One chart against the speed**: each group a sweep's leg (up filled, down open and dashed),
    a base's legs as a thin grey line, and a horizontal reference such as the silence's level; its
    file's content in `chart_format` ([`chart_content`]). `x_label` names another x axis, as the
    wake's against thrust ([`chart_groups`]'s `x_quantity`)."""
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
        if x_label is None:
            x_label = "Speed, simulated (RPM)" if speeds_simulated else "Speed (RPM)"
        axes.set_xlabel(x_label)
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


def chart_groups(experiment, quantity, base_experiment=None, x_quantity="rpm"):
    """**The groups one chart draws**: each sweep's up and down legs, and the base's in grey; each
    dwell at its speed, or at its `x_quantity` as [`chart_value`] gives it, the wake's charts' thrust."""
    groups = []

    def add(source, colour, legend_for, is_base):
        legs = {}
        for row in source.rows:
            if row.kind != "dwell" or row.leg not in ("up", "down"):
                continue
            speed = chart_value(row, x_quantity, source)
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
    return interpolation(points, speed)[0]


def interpolation(points, x):
    """**The base's value at an x along any axis** ([`interpolated`], generalised to the comparisons'
    axes): `points` (target, x, value, ...) sorted by x, as [`settled_points`] and [`settled_along`]
    give them; linear between the first two neighbours that hold x between them, or its own at one
    of them; outside the range none, as nothing is extrapolated. Returns (the value, the point below,
    the point above), the two the value is taken between, which the sweeps' scatter there is read
    from ([`comparison_verdict`]); (None, None, None) outside the range."""
    if not points or x < points[0][1] or x > points[-1][1]:
        return None, None, None
    for below, above in zip(points, points[1:]):
        below_x, below_value = below[1], below[2]
        above_x, above_value = above[1], above[2]
        if below_x <= x <= above_x:
            if above_x == below_x:
                return below_value, below, above
            share = (x - below_x) / (above_x - below_x)
            return below_value + share * (above_value - below_value), below, above
    # A base of one point: x can only be that point's.
    return points[0][2], points[0], points[0]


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
    quantity, the experiment's points in speed order; empty without a base. As the comparisons rule
    (doc/analysis.md, "Comparisons and verdicts"): **a dry run**, either side, is set against nothing,
    as nothing turned, so each of its settled points is one dict, its quantity, unit and values none,
    its note `dry_run`; and **against a baseline**, either side, the thrust has no percentage, as a
    share of a baseline's thrust, the cell's noise, would say nothing."""
    if base_experiment is None:
        return []
    rows = []
    if experiment.dry_run or base_experiment.dry_run:
        for target, speed, _ in settled_points(experiment, "rpm"):
            rows.append({"experiment": experiment.id, "base": base_experiment.id, "target_rpm": target, "rpm": speed,
                         "quantity": "", "unit": "", "value": None, "base_value": None, "delta": None,
                         "delta_percent": None, "note": DRY_RUN_NOTE})
        return rows
    baseline = experiment.kind == "baseline" or base_experiment.kind == "baseline"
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
                if unit in ("g", "W") and base_value != 0 and not (baseline and quantity in BASELINE_UNITS_ALONE):
                    entry["delta_percent"] = 100.0 * (value - base_value) / abs(base_value)
            rows.append(entry)
    rows.sort(key=lambda entry: (entry["rpm"], [name for name, _ in DELTA_QUANTITIES].index(entry["quantity"])))
    return rows


def dry_run_words(experiment, base_experiment):
    """**Why a dry run is set against nothing**, the experiment or its base, in Markdown, as the
    comparisons say it: nothing turned. None when neither is one."""
    if experiment.dry_run:
        return "This experiment is a dry run: nothing turned"
    if base_experiment.dry_run:
        return f"The base, {literal(base_experiment.id)}, is a dry run: nothing turned"
    return None


def deltas_markdown(experiment, base_experiment):
    """**The table of deltas** under an experiment's charts, in Markdown: one row per settled point,
    thrust and the electrical power with their base values, deltas and percentages, the power less
    the ESC's idle draw as its delta in W and %, and each microphone's delta in dB; empty without a
    base or a point."""
    deltas = base_deltas(experiment, base_experiment)
    if not deltas:
        return ""
    dry = dry_run_words(experiment, base_experiment)
    if dry is not None:
        # deltas.csv lists each point with its note, and no number: here, the reason alone.
        return "\n\n".join(["### Against the base", f"**Not compared:** {dry}, so no point is set against the base."])
    # Against a baseline, the thrust in grams alone: no column of its percentage.
    baseline = experiment.kind == "baseline" or base_experiment.kind == "baseline"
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
            if baseline and quantity == "thrust_g":
                # The thrust's percentage, the last of its four cells, has no column against a baseline.
                row.pop()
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
    header = ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Base (g)", "Δ thrust (g)", "Δ thrust (%)", "Power (W)",
              "Base (W)", "Δ power (W)", "Δ power (%)", "Δ less idle (W)", "Δ less idle (%)"]
    if baseline:
        header.remove("Δ thrust (%)")
    header += [f"Δ {position} (dB)" for position in POSITIONS]
    words = (f"The base, {literal(base_experiment.id)}, at each settled point's mean speed, interpolated between its "
             "own two nearest settled points; \"no base\" outside its range, as nothing is extrapolated. Each point "
             "is the mean of its legs and sweeps; \"less idle\" is the electrical power less the ESC's idle draw, "
             "from the zero line.")
    if baseline:
        words += (" Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its "
                  "thrust, the cell's noise, would say nothing.")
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


def tone_tiers(tones, across_points, lowest_hz, highest_hz):
    """**Where each tone's name stands above a spectrum** (`tone_rules`): (name, Hz, tier) for each
    tone from 20 Hz to `highest_hz`, in frequency order, on a logarithmic axis from `lowest_hz` to
    `highest_hz` `across_points` wide. A name closer than a line of text to one already placed goes
    up a tier: the electrical tone may fall beside a harmonic, and one blade's BPF is the shaft's own
    frequency. A tone off the chart, below 20 Hz or above it, is left out: its rule would be clipped
    and its name, which is not, would stand beside the level axis; the tones table lists it."""
    placed = []
    tiers = []
    for name, frequency_hz in sorted(tones, key=lambda tone: tone[1]):
        if not LOWEST_DRAWN_HZ <= frequency_hz <= highest_hz:
            continue
        across = math.log10(frequency_hz / lowest_hz) / math.log10(highest_hz / lowest_hz) * across_points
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
        tiers.append((name, frequency_hz, tier))
    return tiers


def tier_points(tones):
    """**A tier's height in points** above a spectrum (`tone_rules`): as tall as the longest name,
    about 0.55 of the 8-point font a character, and a gap."""
    longest = max([len(name) for name, _ in tones] + [1])
    return longest * 8 * 0.55 + 6


def tone_rules(axes, tones, figure_inches, lowest_hz, highest_hz):
    """**Each tone's rule on a spectrum's axes**, (name, Hz) each, beneath the spectra, its name above
    the plot, where no line runs, read upwards, in its tier ([`tone_tiers`]), a rule drawn up to a
    name a tier up; the axes' frequency on a logarithmic axis from `lowest_hz` to `highest_hz`, in a
    figure of `figure_inches`."""
    # Widths in points, from the axes' share of the figure's inches.
    across_points = axes.get_position().width * figure_inches[0] * 72
    up_points = axes.get_position().height * figure_inches[1] * 72
    tier_height = tier_points(tones) / up_points
    for name, frequency_hz, tier in tone_tiers(tones, across_points, lowest_hz, highest_hz):
        axes.axvline(frequency_hz, color=SECONDARY_INK, linewidth=0.8, linestyle=(0, (2, 2)), zorder=1)
        height = 1.01 + tier * tier_height
        if tier:
            axes.plot([frequency_hz, frequency_hz], [1.0, height], color=SECONDARY_INK, linewidth=0.8,
                      linestyle=(0, (2, 2)), transform=axes.get_xaxis_transform(), clip_on=False)
        axes.text(frequency_hz, height, name, transform=axes.get_xaxis_transform(), rotation=90, ha="center",
                  va="bottom", fontsize=8, color=SECONDARY_INK)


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
        tone_rules(axes, [(tone["name"], tone["frequency_hz"]) for tone in point["tones"]], (7.2, 3.8),
                   LOWEST_DRAWN_HZ, HIGHEST_DRAWN_HZ)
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


def bare_axes(axes):
    """The charts' axes as the others have them: no line at the top or the right, no ticks' marks."""
    for side in ("top", "right"):
        axes.spines[side].set_visible(False)
    axes.tick_params(length=0)
    axes.set_axisbelow(True)


#: **The most points the band maps label**, across all their panels: past it, every n-th, as the
#: noise map's columns are labelled, fewer to a panel the more panels share the chart's width.
BAND_MAP_LABELS_MOST = 20
#: **The bands the band maps label**, by their nominal frequencies: an octave apart, so that the
#: labels of 31 rows never crowd.
LABELLED_BANDS = ("31.5", "63", "125", "250", "500", "1000", "2000", "4000", "8000", "16000")


def nominal_label(nominal):
    """A band's nominal frequency as an axis labels it: "31.5", "500", "1k", "16k"."""
    value = float(nominal)
    if value >= 1000:
        return f"{value / 1000:g}k"
    return f"{value:g}"


#: **A delta map's cell without a base value** ([`band_map_chart`]): hatched in the muted ink on the
#: surface, as the diverging scale's middle step, about 0, is all but the surface's white, and a band
#: never compared would read as one that did not change.
BLANK_HATCH = "////"


def band_map_chart(labels, panels, boundaries, colour_map, colour_label, ticks, beyond, chart_format, hatched=False):
    """**One-third-octave bands across the settled points, a panel per microphone** (doc/analysis.md,
    "Acoustics"): a column per point in speed order, labelled by its target speed, every n-th where
    they would crowd ([`BAND_MAP_LABELS_MOST`] across the chart), a row per band from 20 Hz at the bottom
    to 20 kHz, each panel's image one pixel a band and point drawn without smoothing, so that it keeps
    its cells at any zoom, as the noise map is; the colours in `boundaries`' steps of `colour_map`,
    one scale for every panel, its legend beside the last, labelled at `ticks`, its ends pointed when
    a value lies `beyond` them. A cell without a value, NaN, is left for the chart's background, or,
    `hatched`, hatched ([`BLANK_HATCH`]), as a delta map's are. `panels` (the microphone, its bands ×
    points), sharing the band axis."""
    steps = len(boundaries) - 1
    colours = matplotlib.colormaps[colour_map].resampled(steps)
    norm = BoundaryNorm(boundaries, steps)
    count = len(labels)
    bands = len(THIRD_OCTAVE_NOMINAL)
    with matplotlib.rc_context(chart_style()):
        figure, grid = pyplot.subplots(1, len(panels), figsize=(7.2, 3.8), sharey=True, squeeze=False)
        image = None
        for axes, (name, values) in zip(grid[0], panels):
            if hatched:
                # Beneath the image, which leaves a cell without a value transparent: the hatching
                # shows there alone. A hatch takes the patch's edge colour, its lines' width the
                # rcParams' hatch.linewidth; the patch's own edge is not drawn.
                axes.add_patch(Rectangle((0, 0), count, bands, facecolor=SURFACE, edgecolor=MUTED_INK, hatch=BLANK_HATCH,
                                         linewidth=0, zorder=0))
            image = axes.imshow(numpy.ma.masked_invalid(values), cmap=colours, norm=norm, origin="lower", aspect="auto",
                                interpolation="none", extent=(0, count, 0, bands), zorder=1)
            axes.set_xlim(0, count)
            axes.set_ylim(0, bands)
            axes.grid(False)
            axes.set_title(name, fontsize=10, color=SECONDARY_INK)
            # Every n-th point's target labelled, fewer to a panel the more panels share the width,
            # the first and the last kept clear of the next panel's.
            stride = max(1, math.ceil(count * len(panels) / BAND_MAP_LABELS_MOST))
            shown_ticks = list(range(0, count, stride))
            axes.set_xticks([tick + 0.5 for tick in shown_ticks], [labels[tick] for tick in shown_ticks], rotation=90,
                            fontsize=8)
            axes.set_xlabel("Target (RPM)")
            for side in ("top", "right", "left"):
                axes.spines[side].set_visible(False)
            axes.tick_params(length=0)
        rows = [THIRD_OCTAVE_NOMINAL.index(nominal) + 0.5 for nominal in LABELLED_BANDS]
        grid[0][0].set_yticks(rows, [nominal_label(nominal) for nominal in LABELLED_BANDS])
        grid[0][0].set_ylabel("One-third-octave band (Hz)")
        colourbar = figure.colorbar(image, ax=grid[0].tolist(), ticks=ticks, pad=0.02, fraction=0.035, aspect=30,
                                    extend="both" if beyond else "neither")
        colourbar.set_label(colour_label, color=SECONDARY_INK)
        colourbar.ax.tick_params(length=0, labelsize=8, colors=SECONDARY_INK)
        colourbar.outline.set_visible(False)
        return chart_content(figure, chart_format)


def level_ticks(boundaries):
    """**A level scale's legend's labels**: each step's edge while a dozen fit, else the multiples of
    10, 20 or 40 dB, as the noise map's legend is labelled."""
    spacing = MAP_STEP_DB
    while (boundaries[-1] - boundaries[0]) / spacing > 12:
        spacing *= 2
    return [boundary for boundary in boundaries if boundary % spacing == 0]


def delta_ticks(boundaries):
    """**A delta scale's legend's labels**: each step's middle, a multiple of the step, 0 among them;
    every other one where more than nine would crowd, 0 always kept."""
    middles = (boundaries[:-1] + boundaries[1:]) / 2.0
    stride = 1 if len(middles) <= 9 else 2
    centre = len(middles) // 2
    ticks = []
    for number, middle in enumerate(middles.tolist()):
        if (number - centre) % stride == 0:
            ticks.append(round(middle, 6))
    return ticks


def delta_scale(matrices):
    """**A delta map's scale, symmetric about 0** (doc/analysis.md, "Comparisons and verdicts"): its
    reach the 90th percentile of every |delta| ([`DELTA_SCALE_PERCENTILE`]); its step the smallest of
    [`DELTA_STEPS_DB`] that keeps that reach within [`DELTA_STEPS_MOST`] steps either side of the
    middle one; each step centred on a multiple of itself, the middle one on 0. Returns the
    boundaries, from minus to plus the reach's step and a half, and whether a delta lies beyond them;
    (None, False) without a delta."""
    found = []
    for values in matrices:
        finite = values[numpy.isfinite(values)]
        if len(finite):
            found.append(numpy.abs(finite))
    if not found:
        return None, False
    deltas = numpy.concatenate(found)
    reach = float(numpy.percentile(deltas, DELTA_SCALE_PERCENTILE))
    step = DELTA_STEPS_DB[-1]
    for candidate in DELTA_STEPS_DB:
        if math.ceil(reach / candidate - 0.5) <= DELTA_STEPS_MOST:
            step = candidate
            break
    count = max(1, math.ceil(reach / step - 0.5))
    boundaries = step * (numpy.arange(-count, count + 2) - 0.5)
    return boundaries, bool(float(numpy.max(deltas)) > boundaries[-1])


def fixed_level_ticks(axes):
    """**A level axis's ticks, fixed once its limits are set**: matplotlib's own choice of them, at
    most six, labelled as its formatter writes them, so that drawing the chart does not choose them
    again at each of its passes: a long run draws hundreds of spectra per point."""
    low, high = axes.get_ylim()
    ticks = []
    for tick in MaxNLocator(nbins=6).tick_values(low, high).tolist():
        if low <= tick <= high:
            ticks.append(tick)
    axes.set_yticks(ticks, axes.yaxis.get_major_formatter().format_ticks(ticks))


#: **A spectrum per point's panels**, in inches: their width, as the loudest point's chart has it;
#: the spectrum's height, the bands' below it, the gap between them, and the margin under them,
#: which holds the frequency's labels. The margins left, above and right are measured from the
#: texts they hold ([`point_chart_layout`]).
POINT_CHART_INCHES = {"width": 5.58, "spectrum": 3.0, "bands": 2.0, "gap": 0.18, "under": 0.55}
#: The tones' names the layout measures, in the charts' font ([`text_points`]).
TEXT_TO_PATH = TextToPath()


def text_points(text, size):
    """**A text's width in points** at a font size, in the charts' font, as matplotlib lays it out."""
    width, _, _ = TEXT_TO_PATH.get_text_width_height_descent(text, FontProperties(size=size), ismath=False)
    return width


def point_chart_layout(figure, top, bottom, legend, tones, lowest_hz, highest_hz):
    """**A spectrum per point laid out to hold its texts** ([`point_spectrum_chart`]): its panels
    [`POINT_CHART_INCHES`]; to their left, the widest level label and a level axis's name, as the
    figure's renderer measures them; to their right, the legend, as wide as the renderer finds it,
    whatever matplotlib's version pads it by; above, the tones' names in their tiers ([`tone_tiers`]),
    the tallest a name's own length read upwards. Each with a few points to spare, as a viewer's font
    and matplotlib's differ a little. Sets the figure's size and the panels' places; returns the
    figure's inches."""
    layout = POINT_CHART_INCHES
    renderer = figure.canvas.get_renderer()
    # A width the renderer gives in pixels, at the figure's dots an inch: in points.
    points = 72.0 / figure.dpi
    labels = 0.0
    names = 0.0
    for axes in (top, bottom):
        for label in axes.get_yticklabels():
            labels = max(labels, label.get_window_extent(renderer).width * points)
        names = max(names, axes.yaxis.label.get_window_extent(renderer).width * points)
    # The labels 3.5 points from their axis, the axis's name 4 points out from them.
    left = labels + 3.5 + 4.0 + names + 8.0
    right = 10.0
    if legend is not None:
        # The legend's place is 1 % of the panels' width out from them.
        right += legend.get_window_extent(renderer).width * points + 0.01 * layout["width"] * 72
    above = 8.0
    tiers = tone_tiers(tones, layout["width"] * 72, lowest_hz, highest_hz)
    if tiers:
        highest_tier = max(tier for _, _, tier in tiers)
        longest = max(text_points(name, 8) for name, _, _ in tiers)
        above = 0.01 * layout["spectrum"] * 72 + highest_tier * tier_points(tones) + longest + 8.0
    width = (left + right) / 72 + layout["width"]
    height = above / 72 + layout["spectrum"] + layout["gap"] + layout["bands"] + layout["under"]
    figure.set_size_inches(width, height)
    top.set_position([left / 72 / width, (layout["under"] + layout["bands"] + layout["gap"]) / height,
                      layout["width"] / width, layout["spectrum"] / height])
    bottom.set_position([left / 72 / width, layout["under"] / height, layout["width"] / width,
                         layout["bands"] / height])
    return width, height


def without_flat_runs(frequencies, levels):
    """**A line's points with each run of equal levels kept by its two ends**, which draws the same
    line: below about 100 Hz a 1/24 octave is narrower than a 2.93 Hz band, and neighbouring bands
    share one ([`band_levels`]); a point without a value is kept, as it breaks the line."""
    kept = []
    for number in range(len(levels)):
        same_before = number > 0 and levels[number - 1] == levels[number]
        same_after = number + 1 < len(levels) and levels[number + 1] == levels[number]
        if not (same_before and same_after):
            kept.append(number)
    return frequencies[kept], levels[kept]


def point_spectrum_chart(point, base_point, base_label, tones, chart_format):
    """**One settled point's spectra and its A-weighted bands** (doc/analysis.md, "Acoustics"), two
    panels, one above the other, on one frequency axis, so that each band stands under the spectrum
    it comes from, each microphone in its series colour:

    - its spectrum in 1/24-octave bands to the Nyquist frequency ([`spectrum_band_numbers`]), each
      run of equal levels drawn by its ends ([`without_flat_runs`]); the tones at the point's mean
      speed as rules ([`tone_rules`]); the base's settled point nearest in speed within 5 %,
      `base_point`, dotted in each microphone's colour, `base_label` naming it in the legend;
    - its one-third-octave bands, A-weighted, as steps, the base's dotted, each microphone's dB(A)
      in the legend;
    - the region above 18 kHz, above most adults' hearing, shaded in both and named.

    A band with no power is drawn at its panel's floor; one without a value is left out. Laid out to
    hold its texts ([`point_chart_layout`]), and drawn at its own size, as a long run draws hundreds
    of these charts and a tight box measured for each would take a third of their time."""
    _, edges = third_octave_bands()
    with matplotlib.rc_context(chart_style()):
        # sharex: one frequency axis for both, its labels under the lower panel alone; the panels'
        # places are set once the margins are known, below.
        figure, (top, bottom) = pyplot.subplots(2, 1, sharex=True)
        spectra = []
        for position in POSITIONS:
            levels = point["positions"].get(position)
            if levels is None or levels["spectrum_db"] is None:
                continue
            spectra.append((position, levels["spectrum_db"], False))
            if base_point is not None and position in base_point["positions"]:
                base_levels = base_point["positions"][position]["spectrum_db"]
                if base_levels is not None:
                    spectra.append((position, base_levels, True))
        drawn = []
        for _, levels, _ in spectra:
            finite = levels[numpy.isfinite(levels)]
            if len(finite):
                drawn.append(finite)
        floor = None
        if drawn:
            joined = numpy.concatenate(drawn)
            loudest = float(numpy.max(joined))
            floor = max(float(numpy.min(joined)), loudest - SPECTRUM_DEPTH_DB) - 2.0
            top.set_ylim(floor, loudest + 4.0)
        highest = HIGHEST_DRAWN_HZ
        for position, levels, is_base in spectra:
            centres, _, _ = map_bands(range(MAP_BAND_NUMBERS.start, MAP_BAND_NUMBERS.start + len(levels)))
            highest = max(highest, float(centres[-1]))
            shown_levels = numpy.array(levels, dtype=float)
            if floor is not None:
                shown_levels[numpy.isneginf(shown_levels)] = floor
            frequencies, shown_levels = without_flat_runs(centres, shown_levels)
            colour = SERIES[POSITIONS.index(position)]
            if is_base:
                top.plot(frequencies, shown_levels, color=colour, linewidth=1.1, linestyle=(0, (1, 1.6)), zorder=2)
            else:
                top.plot(frequencies, shown_levels, color=colour, linewidth=1.3, zorder=3)
        # Above 18 kHz, above most adults' hearing: shaded in the grid's ink in both panels, named above.
        for axes in (top, bottom):
            axes.axvspan(HEARING_TOP_HZ, highest, color=GRID, zorder=0, linewidth=0)
        top.text(math.sqrt(HEARING_TOP_HZ * highest), 0.97, "above\n18 kHz", transform=top.get_xaxis_transform(),
                 ha="center", va="top", fontsize=8, color=SECONDARY_INK)
        top.set_xscale("log")
        top.set_xlim(edges[0], highest)
        top.set_ylabel(f"Loudest {DWELL_BAND_HZ:.2f} Hz band (dB SPL)")
        bare_axes(top)
        handles = []
        bands = []
        for position in POSITIONS:
            levels = point["positions"].get(position)
            if levels is None or levels["a_bands_db"] is None:
                continue
            colour = SERIES[POSITIONS.index(position)]
            label = position
            if levels["a_weighted_db"] is not None:
                label += f" {levels['a_weighted_db']:.1f} dB(A)"
            bands.append((numpy.array(levels["a_bands_db"], dtype=float), colour, False))
            handles.append(Line2D([], [], color=colour, linewidth=2, label=label))
            if base_point is not None and position in base_point["positions"]:
                base_bands = base_point["positions"][position]["a_bands_db"]
                if base_bands is not None:
                    bands.append((numpy.array(base_bands, dtype=float), colour, True))
        finite = [values[numpy.isfinite(values)] for values, _, _ in bands]
        band_floor = None
        if finite and len(numpy.concatenate(finite)):
            joined = numpy.concatenate(finite)
            band_floor = max(float(numpy.min(joined)), float(numpy.max(joined)) - SPECTRUM_DEPTH_DB) - 2.0
            bottom.set_ylim(band_floor, float(numpy.max(joined)) + 4.0)
        for values, colour, is_base in bands:
            if band_floor is not None:
                values[numpy.isneginf(values)] = band_floor
            # stairs draws each band as a step across its edges, a band without a value a gap;
            # baseline=None, the steps alone, without the edges down to 0 a histogram would have.
            if is_base:
                bottom.stairs(values, edges, baseline=None, color=colour, linewidth=1.1, linestyle=(0, (1, 1.6)),
                              zorder=2)
            else:
                bottom.stairs(values, edges, baseline=None, color=colour, linewidth=1.5, zorder=3)
        if base_point is not None:
            handles.append(Line2D([], [], color=SECONDARY_INK, linewidth=1.1, linestyle=(0, (1, 1.6)), label=base_label))
        ticks = [frequency for frequency in FREQUENCY_TICKS_HZ if frequency <= highest]
        bottom.set_xticks(ticks, [frequency_label(frequency) for frequency in ticks])
        bottom.minorticks_off()
        top.minorticks_off()
        bottom.set_xlabel("Frequency (Hz)")
        bottom.set_ylabel("One-third-octave band (dB(A))")
        bare_axes(bottom)
        for axes in (top, bottom):
            fixed_level_ticks(axes)
        legend = None
        if handles:
            legend = top.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9,
                                labelcolor=SECONDARY_INK, handlelength=2.6)
            legend_as_written(legend)
        figure_inches = point_chart_layout(figure, top, bottom, legend, tones, edges[0], highest)
        tone_rules(top, tones, figure_inches, edges[0], highest)
        return chart_content(figure, chart_format, tight=False)


def together_chart(series, x_label, y_label, chart_format, reference=None):
    """**The experiments together on one chart** (doc/analysis.md, "Comparisons and verdicts"): each
    experiment's settled points along the x axis, (label, colour, baseline, [(x, y)]) each, a line
    with markers in its series colour, joined in the order given, their target speeds'
    ([`target_ordered`]), in the experiments table's order; a baseline dashed in grey; a horizontal
    `reference`, (its value, its label), dotted, as [`chart_against_speed`] draws one; its legend
    beside the chart. Its file's content in `chart_format`."""
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 3.6))
        handles = []
        for label, colour, baseline, points in series:
            style = {"color": colour, "linewidth": 2, "marker": "o", "markersize": 5, "markerfacecolor": colour,
                     "markeredgecolor": colour, "solid_capstyle": "round", "zorder": 3}
            if baseline:
                style.update({"color": MUTED_INK, "markerfacecolor": SURFACE, "markeredgecolor": MUTED_INK,
                              "linestyle": (0, (4, 3)), "linewidth": 1.5, "zorder": 2})
            axes.plot([x for x, _ in points], [y for _, y in points], **style)
            swatch = dict(style)
            swatch.pop("zorder", None)
            swatch.pop("solid_capstyle", None)
            handles.append(Line2D([], [], label=label, **swatch))
        if reference is not None:
            axes.axhline(reference[0], color=MUTED_INK, linewidth=1.5, linestyle=(0, (1, 2)), zorder=1)
            handles.append(Line2D([], [], color=MUTED_INK, linewidth=1.5, linestyle=(0, (1, 2)), label=reference[1]))
        axes.set_xlabel(x_label)
        axes.set_ylabel(y_label)
        bare_axes(axes)
        legend = axes.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9,
                             labelcolor=SECONDARY_INK, handlelength=2.6)
        legend_as_written(legend)
        return chart_content(figure, chart_format)


# --- bring-up's charts (doc/bringup.md; tools/analyzer/bringup.py) ---------------------------------------

#: **The pole count's chart's frequencies**: from 20 Hz to 2 kHz, where a blade-passing tone and the
#: motor's electrical one lie at bring-up's throttles.
POLE_CHART_HZ = (20.0, 2_000.0)
POLE_CHART_TICKS_HZ = (20.0, 50.0, 100.0, 200.0, 500.0, 1_000.0, 2_000.0)


def overlay_chart(found, chart_format):
    """**Two recordings overlaid** ([`bringup.overlay`]): a row of two panels for each microphone both
    have; on the left both spectra (Welch's method, 4,096-sample Hann windows, as each file's own
    chart), the first record in the first series colour, the second in the second; on the right each
    one-third-octave band's difference, the second's less the first's, unweighted, the largest by its
    size in the second's colour. Its file's content in `chart_format`."""
    first, second = found["records"]
    rows = found["positions"]
    mids, _ = third_octave_bands()
    with matplotlib.rc_context(chart_style()):
        figure, grid = pyplot.subplots(len(rows), 2, figsize=(9.0, 2.6 * len(rows)), squeeze=False,
                                       gridspec_kw={"width_ratios": (3, 2)})
        for (spectra, differences), entry in zip(grid, rows):
            for record, colour, label in ((entry["first"], SERIES[0], f"record {first}"),
                                          (entry["second"], SERIES[1], f"record {second}")):
                spectrum = record.get("spectrum")
                if spectrum is None:
                    continue
                xs = numpy.asarray(spectrum["frequencies_hz"])
                ys = numpy.asarray(spectrum["levels_db"])
                keep = (xs >= LOWEST_DRAWN_HZ) & numpy.isfinite(ys)
                spectra.plot(xs[keep], ys[keep], color=colour, linewidth=1.2, label=label)
            spectra.set_xscale("log")
            spectra.set_title(entry["position"], fontsize=10, color=SECONDARY_INK, loc="left")
            spectra.set_ylabel("Level per band (dB SPL)")
            bare_axes(spectra)
            values = numpy.asarray(entry["differences_db"], dtype=float)
            colours = [MUTED_INK] * len(values)
            if entry["largest"] is not None and entry["largest"][0] in THIRD_OCTAVE_NOMINAL:
                colours[THIRD_OCTAVE_NOMINAL.index(entry["largest"][0])] = SERIES[1]
            finite = numpy.isfinite(values)
            places = numpy.arange(len(values))
            differences.bar(places[finite], values[finite], color=[colours[place] for place in places[finite]],
                            width=0.8)
            differences.axhline(0.0, color=AXIS, linewidth=1.0)
            labelled = [THIRD_OCTAVE_NOMINAL.index(nominal) for nominal in LABELLED_BANDS]
            differences.set_xticks(labelled)
            differences.set_xticklabels([nominal_label(THIRD_OCTAVE_NOMINAL[place]) for place in labelled], fontsize=8)
            differences.set_ylabel(f"{second} less {first} (dB)")
            bare_axes(differences)
        grid[-1][0].set_xlabel("Frequency (Hz)")
        grid[-1][1].set_xlabel("One-third-octave band (Hz)")
        grid[0][0].legend(loc="upper right", fontsize=9, labelcolor=SECONDARY_INK)
        figure.tight_layout()
        return chart_content(figure, chart_format)


def pole_count_chart(found, groups, chart_format):
    """**The pole count** ([`bringup.pole_count`]): a panel for each record with a line, its fine
    spectrum at the microphone the line was found at, from 20 Hz to 2 kHz, the line marked with its
    frequency and the pole pairs it gives. Its file's content in `chart_format`."""
    entries = [entry for entry in found["records"] if entry["frequency_hz"] is not None]
    with matplotlib.rc_context(chart_style()):
        figure, grid = pyplot.subplots(len(entries), 1, figsize=(7.2, 1.9 * len(entries) + 0.6), squeeze=False,
                                       sharex=True)
        for (axes,), entry in zip(grid, entries):
            record = groups[entry["record_id"]][entry["position"]]
            spectrum = record["fine"]["spectrum"]
            xs = spectrum["frequencies_hz"]
            ys = spectrum["levels_db"]
            keep = (xs >= POLE_CHART_HZ[0]) & (xs <= POLE_CHART_HZ[1]) & numpy.isfinite(ys)
            axes.plot(xs[keep], ys[keep], color=SERIES[0], linewidth=1.0)
            axes.axvline(entry["frequency_hz"], color=SERIES[1], linewidth=1.2, linestyle=(0, (4, 2)))
            axes.text(entry["frequency_hz"] * 1.04, 0.92,
                      f"{entry['frequency_hz']:.2f} Hz: {entry['pole_pairs']:.3f} pole pairs",
                      transform=axes.get_xaxis_transform(), color=INK, fontsize=9, va="top")
            axes.set_title(f"record {entry['record_id']}, {entry['electrical_rpm']:,.0f} electrical RPM, "
                           f"{entry['position']}", fontsize=10, color=SECONDARY_INK, loc="left")
            axes.set_xscale("log")
            # Plain numbers on the frequency axis, as a student reads it, not powers of ten.
            axes.set_xticks(POLE_CHART_TICKS_HZ)
            axes.set_xticklabels([f"{tick:,.0f}" for tick in POLE_CHART_TICKS_HZ])
            axes.xaxis.set_minor_formatter(NullFormatter())
            axes.set_xlim(*POLE_CHART_HZ)
            axes.set_ylabel("dB SPL")
            bare_axes(axes)
        grid[-1][0].set_xlabel("Frequency (Hz)")
        figure.tight_layout()
        return chart_content(figure, chart_format)


def swap_test_chart(test, chart_format):
    """**A swap test** ([`bringup.swap_test`]): each band's modules' difference, the other place's
    module less the top's, from 100 Hz to 10 kHz, a line for each swap, a band it takes filled and one
    it leaves out (under 20 dB above the silence) open; the mean of the bands taken dashed, and the
    ±3 dB bring-up accepts shaded. Its file's content in `chart_format`."""
    bands = None
    with matplotlib.rc_context(chart_style()):
        figure, axes = pyplot.subplots(figsize=(7.2, 3.4))
        axes.axhspan(-bringup.OFFSET_REACH_DB, bringup.OFFSET_REACH_DB, color=GRID, alpha=0.6, linewidth=0, zorder=0)
        handles = []
        for number, pair in enumerate(test["pairs"]):
            colour = SERIES[number]
            entries = [entry for entry in pair["per_band"] if entry["module_db"] is not None]
            if not entries:
                continue
            bands = [entry["band"] for entry in pair["per_band"]]
            places = [bands.index(entry["band"]) for entry in entries]
            values = [entry["module_db"] for entry in entries]
            axes.plot(places, values, color=colour, linewidth=1.2, zorder=2)
            used = [(place, value) for place, value, entry in zip(places, values, entries) if entry["used"]]
            unused = [(place, value) for place, value, entry in zip(places, values, entries) if not entry["used"]]
            if used:
                axes.plot([place for place, _ in used], [value for _, value in used], linestyle="none", marker="o",
                          markersize=5, color=colour, zorder=3)
            if unused:
                axes.plot([place for place, _ in unused], [value for _, value in unused], linestyle="none",
                          marker="o", markersize=5, markerfacecolor=SURFACE, markeredgecolor=colour, zorder=3)
            if pair["module_db"] is not None:
                axes.axhline(pair["module_db"], color=colour, linewidth=1.0, linestyle=(0, (4, 3)), zorder=1)
            handles.append(Line2D([], [], color=colour, linewidth=1.2, marker="o", markersize=5,
                                  label=f"{pair['other']} less top"))
        if bands:
            # Every band a tick, the octaves' and the two ends' labelled, as 21 labels would crowd.
            labelled = set(LABELLED_BANDS) | {bringup.SWAP_LOWEST_NOMINAL, bringup.SWAP_HIGHEST_NOMINAL}
            axes.set_xticks(range(len(bands)))
            axes.set_xticklabels([nominal_label(THIRD_OCTAVE_NOMINAL[band]) if THIRD_OCTAVE_NOMINAL[band] in labelled
                                  else "" for band in bands], fontsize=8)
        handles.append(Line2D([], [], color=SECONDARY_INK, linestyle="none", marker="o", markersize=5,
                              markerfacecolor=SURFACE, markeredgecolor=SECONDARY_INK, label="band left out"))
        handles.append(Line2D([], [], color=SECONDARY_INK, linewidth=1.0, linestyle=(0, (4, 3)), label="mean"))
        axes.set_xlabel("One-third-octave band (Hz)")
        axes.set_ylabel("Modules' difference (dB)")
        # The shaded ±3 dB in full, with room about it, however small the differences.
        low, high = axes.get_ylim()
        reach = bringup.OFFSET_REACH_DB + 1.0
        axes.set_ylim(min(low, -reach), max(high, reach))
        bare_axes(axes)
        axes.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=9, labelcolor=SECONDARY_INK)
        return chart_content(figure, chart_format)


def tap_chart(identifier, axis, channel, chart_format):
    """**A tap-test record in its own axis** ([`bringup.tap_analysis`]): on the left the spectrum after
    the taps, its strongest 0 dB, its modes marked; on the right each tap's ring-down at the strongest
    mode, dB below its peak against the time since the tap, the fitted line dashed. Its file's content
    in `chart_format`."""
    spectrum = channel["spectrum"]
    damping = channel["damping"][0] if channel["damping"] else None
    with matplotlib.rc_context(chart_style()):
        figure, (left, right) = pyplot.subplots(1, 2, figsize=(9.0, 3.2), gridspec_kw={"width_ratios": (3, 2)})
        xs = spectrum["frequencies_hz"]
        ys = spectrum["levels_db"]
        finite = numpy.isfinite(ys)
        top = float(numpy.max(ys[finite])) if numpy.any(finite) else 0.0
        keep = finite & (xs >= bringup.PEAKS_LOWEST_HZ)
        left.plot(xs[keep], ys[keep] - top, color=SERIES[0], linewidth=1.0)
        for mode in channel["modes"]:
            left.axvline(mode["frequency_hz"], color=SERIES[1], linewidth=1.0, linestyle=(0, (4, 2)))
            left.text(mode["frequency_hz"], 1.0, f" {mode['frequency_hz']:.1f} Hz", transform=left.get_xaxis_transform(),
                      color=INK, fontsize=8, va="top")
        left.set_ylim(bottom=max(-80.0, float(numpy.min(ys[keep] - top)) if numpy.any(keep) else -80.0))
        left.set_xlabel("Frequency (Hz)")
        left.set_ylabel("After the taps (dB, strongest 0)")
        left.set_title(f"record {identifier}, {axis}", fontsize=10, color=SECONDARY_INK, loc="left")
        bare_axes(left)
        if damping is not None:
            for seconds, below, fitted, start, end in damping["envelopes"]:
                shown = below > -60.0
                right.plot(seconds[shown] * 1000.0, below[shown], color=SERIES[0], linewidth=0.8)
                right.plot(seconds[start:end] * 1000.0, fitted[start:end], color=SERIES[1], linewidth=1.2,
                           linestyle=(0, (4, 2)))
            right.set_title(f"ring-down at {channel['modes'][0]['frequency_hz']:.1f} Hz, ζ {damping['zeta']:.4f}",
                            fontsize=10, color=SECONDARY_INK, loc="left")
        else:
            right.text(0.5, 0.5, "no ring-down to fit", transform=right.transAxes, ha="center", color=SECONDARY_INK)
        right.set_xlabel("Since the tap (ms)")
        right.set_ylabel("Below the peak (dB)")
        bare_axes(right)
        figure.tight_layout()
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
    # The room's columns: a dict keeps the order its keys were added in, which is experiments.csv's
    # column order.
    summary.update(room_columns)
    # The room's air and the wake's loading last, appended, so that every column before keeps its
    # place: the ranges over the run's windows, the air's sources, and the wake's state, the ring
    # its mouth samples and the run's ratio and the sweeps' spread.
    found = air_summary(experiment)
    wake = outcome.get("wake") or {}
    ring = wake.get("ring") or {}
    sweeps = wake.get("sweeps") or {}
    summary.update({"air_pressure_low_hpa": found["pressure_hpa_low"], "air_pressure_high_hpa": found["pressure_hpa_high"],
                    "density_low_kg_m3": found["density_kg_m3_low"], "density_high_kg_m3": found["density_kg_m3_high"],
                    "density_from": density_from_words(found), "room_pressure_offset_pa": found["offset_pa"],
                    "diameter_mm": wake.get("diameter_mm"), "wake_state": wake.get("state"),
                    "wake_ring_mm": ring.get("ring_mm"), "wake_ring_share": ring.get("share"),
                    "wake_bounds": wake.get("bounds"), "local_loading_ratio": sweeps.get("ratio"),
                    "local_loading_ratio_spread_percent": sweeps.get("spread_percent")})
    # The board's health's columns after them, appended in turn.
    summary.update(health.summary_columns(outcome.get("health")))
    # Each room sensor's own reading beside the room's, after them, appended in turn: the mean and
    # the range of its windows' means, and the offset in use.
    sensors = room_sensors_summary(experiment)
    summary.update(air.sensor_summary_columns(sensors))
    # Each part made the room's by the board, last, appended in turn: empty for a folder from a
    # firmware before 0.5.
    summary.update(air.corrected_summary_columns(sensors["corrected"]))
    return summary


def density_from_words(summary):
    """**experiments.csv's `density_from`** ([`air_summary`]): "measured" when no window replaced an
    input, else each replacement's words once, joined by "; ", as points.csv's for a window; "" for
    an experiment without a window."""
    if not summary["windows"]:
        return ""
    replaced = [part for part in summary["sources"] if part != air.MEASURED]
    return "; ".join(replaced) if replaced else air.MEASURED


#: **The analyzer's points.csv's last columns**: each window's air ([`window_air`]) and a dwell's
#: wake bound, average loading and local loading's ratio ([`wake_outcome`]), each its derived value.
AIR_AND_WAKE_COLUMNS = ("air_pressure_pa", "air_temperature_c", "air_humidity_percent", "density_kg_m3", "density_from",
                        "wake_bound", "average_loading_pa", "local_loading_ratio")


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
    # The room's air and the wake's loading after them (doc/analysis.md, "Thrust and efficiency"),
    # appended, so that every column before keeps its place.
    header += list(AIR_AND_WAKE_COLUMNS)
    # Each room sensor's own reading, as points.csv printed it, appended in turn: empty for a
    # folder from a firmware before 0.4; then each made the room's: empty before 0.5.
    header += list(air.ROOM_SENSOR_COLUMNS) + list(air.ROOM_CORRECTED_COLUMNS)
    # The watch's vibration rule's last, appended after them: empty for a folder from before 0.6.
    header += list(APPENDED_UNCHECKED_COLUMNS)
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
            values += [cell(row.derived.get(name)) for name in AIR_AND_WAKE_COLUMNS]
            values += [cell(row.room_sensor_columns.get(name))
                       for name in air.ROOM_SENSOR_COLUMNS + air.ROOM_CORRECTED_COLUMNS]
            values += [cell(row.unchecked_columns.get(name)) for name in APPENDED_UNCHECKED_COLUMNS]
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


def band_columns():
    """**The bands' columns** of bands.csv and point_bands.csv: `z_<nominal>` the unweighted band,
    `a_<nominal>` the A-weighted one, by its nominal frequency ([`THIRD_OCTAVE_NOMINAL`])."""
    return [f"z_{nominal}" for nominal in THIRD_OCTAVE_NOMINAL] + [f"a_{nominal}" for nominal in THIRD_OCTAVE_NOMINAL]


def band_cells(levels):
    """**A set of bands' cells**: each level in full precision; a band without a value or with no
    power an empty cell, never NaN or an infinity; every cell empty without bands."""
    if levels is None:
        return [""] * len(THIRD_OCTAVE_NOMINAL)
    # tolist() gives Python's floats: a numpy float prints as np.float64(...) in repr.
    return [cell(level) for level in numpy.asarray(levels, dtype=float).tolist()]


#: **bands.csv's kind for a loose recording's row**, its experiment empty (doc/analysis.md, "The analyzer").
LOOSE_KIND = "loose"


def bands_table(analysis):
    """**bands.csv** (doc/analysis.md, "Acoustics"): a row per experiment, recorded window and
    microphone with a file -- the silences and every dwell, an unsettled or aborted one too, its
    flags shown, a dry run's among them -- its speed as the charts take it, its levels and its
    bands, unweighted and A-weighted ([`window_acoustics`]); then a row per loose microphone's file,
    its experiment empty and its kind `loose`, its levels and bands at the nominal sensitivity, its
    start left out ([`loose_bands`]), with its record id and its file in the last two columns, which
    are empty in an experiment's rows."""
    header = ["experiment", "sweep", "attempt", "leg", "index", "kind", "target_rpm", "rpm", "flags", "position",
              "a_weighted_db", "unweighted_db", "above_18khz_db"] + band_columns() + ["record_id", "file"]
    rows = []
    for experiment, _ in analysis.experiments:
        for row in experiment.rows:
            for position in POSITIONS:
                entry = row.acoustics.get(position)
                if entry is None or entry["file"] is None:
                    continue
                values = [experiment.id, cell(row.sweep), cell(row.attempt), row.leg or "", cell(row.index), row.kind,
                          cell(row.target_rpm), cell(chart_value(row, "rpm", experiment)), ";".join(row.flags), position,
                          cell(entry["a_weighted_db"]), cell(entry["unweighted_db"]), cell(entry["above_18khz_db"])]
                values += band_cells(entry["z_bands_db"]) + band_cells(entry["a_bands_db"])
                values += ["", ""]
                rows.append(values)
    for record in analysis.recordings:
        if record.get("z_bands_db") is None:
            continue
        values = ["", "", "", "", "", LOOSE_KIND, "", "", "", record.get("position") or "", cell(record.get("a_weighted_db")),
                  cell(record.get("unweighted_db")), cell(record.get("above_18khz_db"))]
        values += band_cells(record["z_bands_db"]) + band_cells(record["a_bands_db"])
        values += [cell(record.get("record_id")), record.get("file") or ""]
        rows.append(values)
    return header, rows


def loose_peaks_table(analysis):
    """**loose_peaks.csv** (doc/analysis.md, "The analyzer"): each loose microphone file's ten strongest
    peaks of its fine spectrum ([`bringup.strongest_peaks`]), loudest first, each its frequency and
    level read between the bins, and how far it stands above the floor around it."""
    header = ["record_id", "file", "position", "rank", "frequency_hz", "level_db", "above_floor_db"]
    rows = []
    for record in analysis.recordings:
        found = record.get("fine")
        if found is None:
            continue
        for rank, peak in enumerate(found["peaks"], start=1):
            rows.append([cell(record.get("record_id")), record.get("file") or "", record.get("position") or "", rank,
                         cell(peak["frequency_hz"]), cell(peak["level_db"]), cell(peak["above_floor_db"])])
    return header, rows


def bringup_table(analysis):
    """**bringup.csv** (doc/analysis.md, "The analyzer"; doc/bringup.md): a row per check of bring-up's
    on the loose recordings ([`bringup.checks`]), its records, what it measured, what bring-up
    expects, the verdict, a note and, where bring-up leaves a number in config.json, the command that
    sets it. Its header alone without a loose recording."""
    rows = []
    found = analysis.bringup or {"rows": []}
    for entry in found["rows"]:
        rows.append([cell(entry[name]) if name == "measured" else entry[name] for name in bringup.COLUMNS])
    return list(bringup.COLUMNS), rows


def point_bands_table(analysis):
    """**point_bands.csv** (doc/analysis.md, "Acoustics"): a row per experiment, settled point and
    microphone, with a base or without: its target, its mean speed, thrust, power and g/W less idle,
    its levels, its bands and its tones, each the mean in dB of its dwells' ([`settled_point_acoustics`]);
    a tone column for every tone's name, empty where the experiment has no such tone ([`TONE_NAMES`])."""
    header = ["experiment", "target_rpm", "rpm", "thrust_g", "power_w", "grams_per_watt", "position", "a_weighted_db",
              "unweighted_db", "above_18khz_db"] + band_columns() + [f"tone_{name}_db" for name in TONE_NAMES]
    rows = []
    for experiment, outcome in analysis.experiments:
        for point in outcome.get("points", []):
            for position in POSITIONS:
                levels = point["positions"].get(position)
                if levels is None:
                    continue
                values = [experiment.id, cell(point["target_rpm"]), cell(point["rpm"]), cell(point["thrust_g"]),
                          cell(point["power_w"]), cell(point["grams_per_watt"]), position, cell(levels["a_weighted_db"]),
                          cell(levels["unweighted_db"]), cell(levels["above_18khz_db"])]
                values += band_cells(levels["z_bands_db"]) + band_cells(levels["a_bands_db"])
                values += [cell(levels["tones_db"].get(name)) for name in TONE_NAMES]
                rows.append(values)
    return header, rows


def point_spectra_table(analysis):
    """**point_spectra.csv** (doc/analysis.md, "Acoustics"): a row per experiment, settled point,
    microphone and 1/24-octave band, from 20 Hz to the band holding the Nyquist frequency: the band's
    centre and the point's level there, the mean in dB of its dwells' ([`spectrum_band_numbers`]),
    and beside it the base's point nearest in speed within 5 %, as charted ([`nearest_base_points`]),
    its target, its speed and its level at the same band."""
    header = ["experiment", "target_rpm", "rpm", "position", "frequency_hz", "level_db", "base_target_rpm", "base_rpm",
              "base_level_db"]
    rows = []
    for experiment, outcome in analysis.experiments:
        points = outcome.get("points", [])
        matched = outcome.get("base_points") or [None] * len(points)
        for point, base_point in zip(points, matched):
            for position in POSITIONS:
                levels = point["positions"].get(position)
                if levels is None or levels["spectrum_db"] is None:
                    continue
                spectrum = levels["spectrum_db"].tolist()
                centres, _, _ = map_bands(range(MAP_BAND_NUMBERS.start, MAP_BAND_NUMBERS.start + len(spectrum)))
                base_spectrum = []
                base_cells = ["", ""]
                if base_point is not None:
                    base_cells = [cell(base_point["target_rpm"]), cell(base_point["rpm"])]
                    base_levels = base_point["positions"].get(position)
                    if base_levels is not None and base_levels["spectrum_db"] is not None:
                        base_spectrum = base_levels["spectrum_db"].tolist()
                for band, (centre, level) in enumerate(zip(centres.tolist(), spectrum)):
                    base_level = base_spectrum[band] if band < len(base_spectrum) else None
                    rows.append([experiment.id, cell(point["target_rpm"]), cell(point["rpm"]), position, cell(centre),
                                 cell(level), base_cells[0], base_cells[1], cell(base_level)])
    return header, rows


def comparisons_table(analysis):
    """**comparisons.csv** (doc/analysis.md, "Comparisons and verdicts"): a row per experiment,
    settled point, axis, quantity and microphone, or the mean, or none for a load: the point's x
    along the axis, its value, the base's there, the delta and, for a load, its percentage; `no_base`
    outside the base's range ([`compare_with_base`])."""
    header = ["experiment", "base", "axis", "target_rpm", "rpm", "x", "quantity", "position", "value", "base_value", "delta",
              "delta_percent", "note"]
    rows = []
    for _, outcome in analysis.experiments:
        comparison = outcome.get("comparison")
        if comparison is None:
            continue
        for entry in comparison["rows"]:
            rows.append([entry["experiment"], entry["base"], entry["axis"], cell(entry["target_rpm"]), cell(entry["rpm"]),
                         cell(entry["x"]), entry["quantity"], entry["position"], cell(entry["value"]),
                         cell(entry["base_value"]), cell(entry["delta"]), cell(entry["delta_percent"]), entry["note"]])
    return header, rows


def verdicts_table(analysis):
    """**verdicts.csv** (doc/analysis.md, "Comparisons and verdicts"): a row per experiment, axis,
    level and microphone or the mean: the points compared, the range of x, the mean, least and
    greatest delta, whether the sweeps' scatter was known at every point, and the words."""
    header = ["experiment", "base", "axis", "quantity", "position", "points", "x_low", "x_high", "mean_delta",
              "least_delta", "greatest_delta", "scatter_known", "words"]
    rows = []
    for experiment, outcome in analysis.experiments:
        comparison = outcome.get("comparison")
        if comparison is None:
            continue
        for entry in comparison["verdicts"]:
            verdict = entry["verdict"]
            values = [experiment.id, comparison["base"], entry["axis"], entry["quantity"], entry["position"]]
            if verdict is None:
                values += ["0", "", "", "", "", "", "", level_verdict_words(None, why=entry.get("why"))]
            else:
                values += [cell(verdict["points"]), cell(verdict["x_low"]), cell(verdict["x_high"]),
                           cell(verdict["mean_delta"]), cell(verdict["least_delta"]), cell(verdict["greatest_delta"]),
                           cell(verdict["scatter_known"]), level_verdict_words(verdict)]
            rows.append(values)
    return header, rows


#: **wake.csv's columns** after the experiment's (doc/analysis.md, "The analyzer"): each settled
#: point's ([`wake_points`]), under the names its dict has, but its pressure in hPa, as the report
#: gives it, and its bound.
WAKE_COLUMNS = ("target_rpm", "rpm", "dwells", "sweeps", "thrust_g", "wake_zero_line_pa", "correction",
                "wake_corrected_pa", "wake_deviation_pa", "wake_corrected_pa_low", "wake_corrected_pa_high", "wake_bound",
                "air_pressure_hpa", "air_temperature_c", "air_humidity_percent", "density_kg_m3", "density_from",
                "average_loading_pa", "local_loading_ratio", "local_loading_ratio_low", "local_loading_ratio_high",
                "local_loading_ratio_spread_percent")


def wake_table(analysis):
    """**wake.csv** (doc/analysis.md, "Local loading"): a row per experiment and settled point, its
    wake, the SDP810's correction, the room's air, the average loading and the local loading's ratio,
    the sweeps' range of each where two or more have one ([`wake_points`]); then the experiment's
    diameter, the ring its mouth samples, r/R, and the wake's state, repeated on each of its rows so
    that a row read alone says what it is; the note why no ratio is given, where it is not."""
    header = ["experiment", "dry_run", "kind"] + list(WAKE_COLUMNS) + ["diameter_mm", "ring_mm", "ring_share",
                                                                      "wake_state", "note"]
    rows = []
    for experiment, outcome in analysis.experiments:
        wake = outcome.get("wake")
        if wake is None:
            continue
        ring = wake["ring"] or {}
        for point in wake["points"]:
            # The point's own names, but for the two wake.csv gives otherwise.
            values = {name: point.get(name) for name in WAKE_COLUMNS}
            pressure_pa = point["air_pressure_pa"]
            values["air_pressure_hpa"] = pressure_pa / 100.0 if pressure_pa is not None else None
            values["wake_bound"] = point["bound"]
            rows.append([experiment.id, cell(experiment.dry_run), experiment.kind]
                        + [cell(values[name]) for name in WAKE_COLUMNS]
                        + [cell(wake["diameter_mm"]), cell(ring.get("ring_mm")), cell(ring.get("share")), wake["state"],
                           wake["why_not"] or ""])
    return header, rows


def against_run_percent(entry, sweeps):
    """**A sweep's ratio against the run's**, in %: 100 × (the sweep's − the run's) ÷ the run's
    ([`wake_sweeps`]); None without either."""
    if entry["local_loading_ratio"] is None or not sweeps["ratio"]:
        return None
    return 100.0 * (entry["local_loading_ratio"] - sweeps["ratio"]) / abs(sweeps["ratio"])


def wake_sweeps_table(analysis):
    """**wake_sweeps.csv** (doc/analysis.md, "Local loading"): a row per experiment and sweep, its
    local loading's ratio over the targets every sweep shares, or its own with one sweep or none
    shared ([`wake_sweeps`]), how many points and dwells it took, its difference from the run's
    ratio in %, and the run's ratio and the spread across the sweeps, (the greatest − the least) ÷
    the run's, repeated on each of the experiment's rows; none for an experiment without a ratio."""
    header = ["experiment", "sweep", "points", "dwells", "shared", "local_loading_ratio", "against_run_percent",
              "run_local_loading_ratio", "spread_percent"]
    rows = []
    for experiment, outcome in analysis.experiments:
        wake = outcome.get("wake")
        if wake is None:
            continue
        sweeps = wake["sweeps"]
        for entry in sweeps["sweeps"]:
            rows.append([experiment.id, cell(entry["sweep"]), cell(entry["points"]), cell(entry["dwells"]),
                         cell(sweeps["shared"]), cell(entry["local_loading_ratio"]),
                         cell(against_run_percent(entry, sweeps)), cell(sweeps["ratio"]),
                         cell(sweeps["spread_percent"])])
    return header, rows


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


#: **An SVG chart's size**, as matplotlib writes it on its root element, in points.
SVG_SIZE = re.compile(r"<svg\b[^>]*?\bwidth=\"([0-9.]+)pt\"[^>]*?\bheight=\"([0-9.]+)pt\"")


def chart_pixels(content):
    """**A chart's size in CSS pixels**, (width, height), from its file's content ([`chart_content`]):
    an SVG's points × 4/3, as a browser shows a point; a PNG's pixels, from its header; None for
    anything else, or no content."""
    if isinstance(content, bytes):
        # A PNG: its signature, then the IHDR chunk, whose first eight bytes are its width and height.
        if content[:8] == b"\x89PNG\r\n\x1a\n" and content[12:16] == b"IHDR":
            return struct.unpack(">II", content[16:24])
        return None
    if isinstance(content, str):
        found = SVG_SIZE.search(content[:2000])
        if found is not None:
            return (round(float(found.group(1)) * 4 / 3), round(float(found.group(2)) * 4 / 3))
    return None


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
    and report.md with its charts in charts/, each a file of its own in `chart_format`, SVG or PNG,
    and report.html beside it, made from it ([`analyzer.report_html`]). Returns (the names of the
    files written at the folder's top, report.md's first; the charts' names in charts/, in the
    report's order)."""
    os.makedirs(folder, exist_ok=True)
    present_ids = {experiment.id for experiment, _ in analysis.experiments}
    summaries = [experiment_summary(experiment, outcome, present_ids) for experiment, outcome in analysis.experiments]
    header, rows = points_table(analysis)
    write_csv(os.path.join(folder, "points.csv"), header, rows)
    summary_header = list(summaries[0].keys()) if summaries else ["experiment"]
    write_csv(os.path.join(folder, "experiments.csv"), summary_header,
              [[cell(summary[name]) for name in summary_header] for summary in summaries])
    # A dry run is marked in every table: a row read alone still says whose speeds are simulated.
    # The last column, `zero_rule`, the zero each of points.csv's numbers was held to, "last" or
    # "line" (the rule given, or the one "auto" found); empty for a file's problem and for
    # results.json's rows, which no zero changes.
    check_header = ["experiment", "dry_run", "speeds", "where", "quantity", "points_csv", "recomputed", "difference",
                    "allowed", "verdict", "reason", "zero_rule"]
    check_rows = []
    for experiment, outcome in analysis.experiments:
        marks = [cell(experiment.dry_run), "simulated" if experiment.dry_run else "measured"]
        rule = (outcome.get("zero_rule") or {}).get("used") or ""
        for problem in experiment.problems:
            check_rows.append([experiment.id] + marks + ["files", "file", "", "", "", "", "problem", problem, ""])
        for entry in outcome.get("comparisons", []):
            check_rows.append([entry["experiment"]] + marks + [entry["where"], entry["quantity"], cell(entry["points_csv"]),
                                                               cell(entry["recomputed"]), cell(entry["difference"]),
                                                               cell(entry["allowed"]), entry["verdict"], entry["reason"],
                                                               rule])
        # results.json's comparisons after points.csv's: `where` begins "results.json:", and the
        # points_csv column holds results.json's value. Another format is a row of its own; a file
        # that could not be read as JSON is already a problem's row above.
        results = outcome.get("results") or {}
        if results.get("refused_part") == "format":
            check_rows.append([experiment.id] + marks + ["results.json: format", "format", "", "", "", "", "not run",
                                                         results["refused"], ""])
        for entry in results.get("comparisons", []):
            check_rows.append([entry["experiment"]] + marks + [entry["where"], entry["quantity"],
                                                               results_cell(entry["points_csv"]),
                                                               results_cell(entry["recomputed"]), cell(entry["difference"]),
                                                               cell(entry["allowed"]), entry["verdict"], entry["reason"],
                                                               ""])
    write_csv(os.path.join(folder, "check.csv"), check_header, check_rows)
    recording_header = ["experiment", "dry_run", "file", "position", "window", "frames", "seconds", "rate_hz", "bits",
                        "channels", "a_weighted_db", "unweighted_db", "peak_dbfs", "offset_db", "a_weighted_less_offset_db",
                        "points_csv_db", "vibration_x_mean_g", "vibration_y_mean_g", "vibration_z_mean_g",
                        "vibration_x_mg", "vibration_y_mg", "vibration_z_mg", "vibration_lost", "notes", "record_id",
                        "start_left_out_s"]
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
    # The bands, the points and the comparisons (analysis.md, "Acoustics" and "Comparisons and
    # verdicts"), each header written even when no experiment has a row, as the others are.
    for name, table in (("bands.csv", bands_table), ("point_bands.csv", point_bands_table),
                        ("point_spectra.csv", point_spectra_table), ("comparisons.csv", comparisons_table),
                        ("verdicts.csv", verdicts_table), ("loose_peaks.csv", loose_peaks_table),
                        ("bringup.csv", bringup_table), ("wake.csv", wake_table),
                        ("wake_sweeps.csv", wake_sweeps_table)):
        header, rows = table(analysis)
        write_csv(os.path.join(folder, name), header, rows)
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
    # report.html beside it, made from report.md's text, so that the two say the same; its links
    # reach their headings by the same anchors, and each chart has its size, from its own file.
    contents = dict(charts.files)

    def chart_size(target):
        # A link `charts/<name>`, a URL's path, whose `/` is the same on every system.
        folder, _, name = target.partition("/")
        return chart_pixels(contents.get(name)) if folder == CHARTS_FOLDER else None

    with open(os.path.join(folder, REPORT_HTML_FILE), "w", encoding="utf-8", errors="replace", newline="\n") as file:
        file.write(report_html.render(report, heading_anchor, chart_size))
    written = [REPORT_FILE, REPORT_HTML_FILE, "points.csv", "experiments.csv", "check.csv", "recordings.csv",
               "deltas.csv", "tones.csv", "loudest_spectra.csv", "bands.csv", "point_bands.csv", "point_spectra.csv",
               "comparisons.csv", "verdicts.csv", "loose_peaks.csv", "bringup.csv", "wake.csv", "wake_sweeps.csv",
               "analysis.json"]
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


def verdict_document(verdict):
    """**A verdict's numbers for analysis.json**: how many points, the range of x, the mean, least and
    greatest delta, whether the scatter was known at every point, and its sign; None without one."""
    if verdict is None:
        return None
    document = {}
    for name in ("points", "x_low", "x_high", "mean_delta", "least_delta", "greatest_delta", "scatter_known", "one_sweep",
                 "sign", "bound", "floor_points"):
        document[name] = verdict[name]
    return document


def percent_document(verdict):
    """**A load's deltas in %** for analysis.json: how many points, the range of x, the mean, least
    and greatest; its sign and its scatter are the load's verdict's, in its own unit."""
    if verdict is None:
        return None
    document = {}
    for name in ("points", "x_low", "x_high", "mean_delta", "least_delta", "greatest_delta"):
        document[name] = verdict[name]
    return document


def comparison_document(comparison):
    """**analysis.json's `comparisons`** (doc/analysis.md, "Comparisons and verdicts"): the base,
    whether the two were compared and why not, the microphones the mean is over, each axis's
    headline, its line above 18 kHz and its verdicts, of each level at each microphone and the mean
    and of each load, and the notes; None without a base. Each point's comparison is in
    comparisons.csv."""
    if comparison is None:
        return None
    axes = {}
    for axis in comparison["axes"]:
        verdicts = []
        for entry in comparison["verdicts"]:
            if entry["axis"] != axis:
                continue
            verdicts.append({"quantity": entry["quantity"], "position": entry["position"],
                             "words": level_verdict_words(entry["verdict"], why=entry.get("why")),
                             "verdict": verdict_document(entry["verdict"])})
        loads = []
        for entry in comparison["loads"]:
            if entry["axis"] != axis:
                continue
            loads.append({"quantity": entry["quantity"], "verdict": verdict_document(entry["verdict"]),
                          "percent": percent_document(entry["percent"])})
        headline = comparison["headlines"][axis]
        axes[axis] = {"headline": headline["words"], "above_18khz": headline["above_18khz"], "short": headline["short"],
                      "verdicts": verdicts, "loads": loads}
    return {"base": comparison["base"], "compared": comparison["compared"], "why": comparison["why"],
            "positions": comparison["positions"], "axes": axes, "notes": comparison["notes"]}


def bands_document():
    """**analysis.json's `bands`**: the one-third-octave bands' nominal and exact mid frequencies."""
    mids, _ = third_octave_bands()
    bands = []
    for nominal, mid in zip(THIRD_OCTAVE_NOMINAL, mids.tolist()):
        bands.append({"nominal_hz": float(nominal), "centre_hz": mid})
    return bands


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
                "points_csv_room_sensors": row.room_sensor_columns,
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
                # The board's, already in points.csv's room columns: named, never applied again.
                "room_temperature_offset_c": room_temperature_offset(experiment),
            },
            "check": {"verdict": outcome.get("verdict"), "compared": outcome.get("compared"),
                      "both_empty": outcome.get("both_empty"), "not_checked_count": outcome.get("unchecked"),
                      "windows": outcome.get("windows"), "windows_worked_out": outcome.get("windows_worked_out"),
                      "missing_columns": outcome.get("missing_columns", []),
                      "disagreements": outcome.get("disagreements", []), "not_checked": outcome.get("not_checked", []),
                      "comparisons": outcome.get("comparisons", []),
                      # The zero points.csv was held to, and, under "auto", what each rule found.
                      "zero_rule": outcome.get("zero_rule")},
            "files": {"problems": experiment.problems, "notes": experiment.notes, "count": len(experiment.names)},
            "room": outcome.get("room"),
            # The room's air across the run, and the wake's loading: its state, the ring its mouth
            # samples, each settled point's and each sweep's (analysis.md, "Local loading").
            "air": air_summary(experiment),
            "wake": outcome.get("wake"),
            # Whether each sweep stopped for a zero at its turn, and with none, the drifts it spread.
            "turn_zero": outcome.get("turn_zero"),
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
            # The comparisons with the base and the bands (analysis.md, "Comparisons and verdicts" and
            # "Acoustics"): the verdicts and the headlines; the matrices stay in the CSV files.
            "comparisons": comparison_document(outcome.get("comparison")),
            "bands": bands_document(),
            # The board's own health over the run (tools/analyzer/health.py): its summary and flags;
            # the rows stay in health.csv.
            "health": health.document(outcome.get("health")),
            # Each room sensor's own reading over the run, beside the room's and the offset in use,
            # and from firmware 0.5 on each made the room's by the board, `corrected`, null before:
            # named apart from config.json's `room_sensors`, the parts found at Start.
            "room_sensor_readings": room_sensors_summary(experiment),
        })
    loose = [loose_document(record) for record in analysis.recordings]
    return {
        "analyzer": {"name": "propeller_prober analyzer, first cut", "version": VERSION, "settings": analysis.settings},
        "made": analysis.made, "inputs": analysis.inputs, "problems": analysis.problems, "notes": analysis.notes,
        "experiments": experiments, "loose_recordings": loose, "bringup": bringup_document(analysis),
    }


def loose_document(record):
    """**A loose recording in analysis.json**: its numbers and its spectrum; of its fine spectrum, the
    peaks, the comb and the display's lines, not its bins, which loose_peaks.csv lists the strongest
    of; of a tap-test file, its taps and each channel's modes and damping, not the spectra; the
    vibration files' spectra left out, as before."""
    left_out = ("spectrum", "vibration_spectra", "fine", "tap", "record_position")
    trimmed = {key: value for key, value in record.items() if key not in left_out}
    if "spectrum" in record:
        trimmed["spectrum"] = {"frequencies_hz": record["spectrum"]["frequencies_hz"],
                               "levels_db": record["spectrum"]["levels_db"], "unit": record["spectrum"]["unit"]}
    found = record.get("fine")
    if found is not None:
        trimmed["fine"] = {"band_hz": found["spectrum"]["band_hz"], "peaks": found["peaks"],
                           "comb": {"comb": found["comb"]["comb"],
                                    "lines": [{"order": order, "frequency_hz": frequency, "level_db": level}
                                              for order, frequency, level in found["comb"]["lines"]]},
                           "display": [{"frequency_hz": frequency, "level_db": level}
                                       for frequency, level in found["display"]]}
    tap = record.get("tap")
    if tap is not None:
        channels = {}
        for name, channel in tap["channels"].items():
            damping = []
            for entry in channel["damping"]:
                damping.append(None if entry is None else {"sigma_per_s": entry["sigma_per_s"], "zeta": entry["zeta"],
                                                           "taps": entry["taps"]})
            channels[name] = {"modes": channel["modes"], "damping": damping}
        trimmed["tap"] = {"tap_seconds": tap["tap_seconds"], "channels": channels}
    return trimmed


def bringup_document(analysis):
    """**analysis.json's `bringup`** (doc/bringup.md): the settings the checks ran with, bringup.csv's
    rows, and the pole count, the swap tests, the tap test and the overlays in full but for their
    spectra; None without a loose recording."""
    found = analysis.bringup
    if found is None:
        return None
    settings = analysis.bringup_settings or bringup.Settings()
    rows = [{name: entry[name] for name in bringup.COLUMNS} for entry in found["rows"]]
    pole = found["pole_count"]
    swaps = []
    for test in found["swap_tests"]:
        pairs = []
        for pair in test["pairs"]:
            document = {name: pair[name] for name in ("records", "other", "why", "module_db", "field_db")}
            # Each band by its nominal frequency, as bands.csv names its columns.
            document["bands"] = [THIRD_OCTAVE_NOMINAL[band] for band in pair["bands"]]
            document["per_band"] = [{"band": THIRD_OCTAVE_NOMINAL[entry["band"]], "module_db": entry["module_db"],
                                     "field_db": entry["field_db"], "used": entry["used"]} for entry in pair["per_band"]]
            pairs.append(document)
        swaps.append({"records": test["records"], "pairs": pairs})
    overlays = []
    for entry in found["overlays"]:
        positions = []
        for place in entry["positions"]:
            positions.append({"position": place["position"], "differences_db": place["differences_db"],
                              "above_18khz_db": place["above_18khz_db"], "largest": place["largest"]})
        overlays.append({"records": entry["records"], "positions": positions, "missing": entry["missing"]})
    return {
        "settings": {"overlays": settings.overlays, "display_test": settings.display_test,
                     "electrical_rpm": {str(key): value for key, value in settings.electrical_rpm.items()},
                     "blades": settings.blades, "swap_tests": settings.swap_tests, "tap_test": settings.tap_test,
                     "moving_mass_g": settings.moving_mass_g, "room_test": settings.room_test,
                     "listen": settings.listen, "vibration_test": settings.vibration_test,
                     "settle_block_s": bringup.SETTLE_BLOCK_S, "level_highpass_hz": bringup.LEVEL_HIGHPASS_HZ,
                     "settle_above_db": bringup.SETTLE_ABOVE_DB, "fine_segment": bringup.FINE_SEGMENT,
                     "comb_spacing_hz": bringup.COMB_SPACING_HZ, "comb_reach_hz": bringup.COMB_REACH_HZ},
        "records": found["groups"], "repeated": found["repeated"], "rows": rows,
        "pole_count": None if pole is None else {name: pole[name] for name in pole},
        "swap_tests": swaps, "tap_test": found["tap_test"], "overlays": overlays,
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


def shown_delta(value, places):
    """**A delta for the report's tables**, as [`shown`] gives a number to `places` decimals, but
    one that rounds to nothing there 0 unsigned, never -0.00, as the headlines' words take it
    ([`signed_words`])."""
    text = shown(value, places)
    if text.startswith("-") and float(text) == 0.0:
        return text[1:]
    return text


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
      a loose recording's chart, `owner` None, `loose`; for a chart of the experiments together,
      `owner` [`TOGETHER`], `together`. So no `/`, `\\` or `..` of an id's can lead out of charts/,
      and no character a system refuses in a name is there.
    - `<NN>`: the chart's running number in the report, two digits or more, so that no two charts
      of a run share a name, in any case.
    - `<what>`: a fixed word of the analyzer's, such as `thrust_against_speed` or `noise_map_top`.

    No other part comes from a file's text, so the same inputs give the same names, and a run again
    overwrites its own files."""
    if owner is None:
        part = CHART_NAME_LOOSE
    elif owner is TOGETHER:
        part = CHART_NAME_TOGETHER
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


def vibration_markdown(experiment):
    """**The report's section on vibration** (tools/analyzer/vibration.py): each dwell's level on
    each axis as the tables draw it ([`chart_value`]), the analyzer's from its file or points.csv's,
    and the watch's vibration column as points.csv printed it, beside the run's ceiling and band; a
    dwell with a `vibration_full_scale` warning inside it in its own boot, a sample at ±16 g, its
    levels bounds, as [`wake_bounds`] tells the wake's."""
    moments = warning_moments(experiment, "vibration_full_scale")
    dwells = []
    for row in experiment.rows:
        if row.kind != "dwell":
            continue
        levels = tuple(chart_value(row, column, experiment) for column in vibration.LEVEL_COLUMNS)
        clipped = False
        if row.has_window() and row.segment is not None:
            for run, time_us in moments:
                if run == row.segment and row.start_us <= time_us <= row.end_us:
                    clipped = True
        dwells.append(vibration.Dwell(label=row.label, levels_mg=levels,
                                      watch_share=row.unchecked_columns.get(vibration.WATCH_COLUMN), clipped=clipped))
    writers = vibration.Writers(table=table_markdown, literal=literal, shown=shown)
    return vibration.markdown(dwells, vibration.settings(experiment.config), writers)


def health_writers():
    """**The analyzer's writers for the board's health section** (tools/analyzer/health.py): its
    tables, its figures and its charts' look, so that the section is the report's own."""
    colours = {"line": SERIES[0], "up": SERIES[1], "down": SERIES[2], "silence": MUTED_INK, "muted": MUTED_INK,
               "secondary": SECONDARY_INK}
    return health.Writers(table=table_markdown, figure=figure_markdown, chart_style=chart_style,
                          chart_content=chart_content, colours=colours)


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
        """Keep a chart, `owner` the id of the experiment it is of, None for a loose recording's,
        [`TOGETHER`] for one of the experiments together; returns its link from report.md,
        `charts/<name>`. A link is a URL's path, whose `/` is the same on every system: never a path
        on disk, which os.path.join makes."""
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


def joined_words(words):
    """Words as a sentence lists them: "top", "top and bottom", "top, plane and bottom"."""
    if len(words) <= 1:
        return "".join(words)
    return ", ".join(words[:-1]) + " and " + words[-1]


def folded_table_markdown(name, header, rows, numeric=()):
    """**A table always folded inside <details>**, as [`table_markdown`] folds one past 40 rows:
    past them it folds itself, and a shorter one is folded here in the same words, its summary
    naming the table and its rows."""
    table = table_markdown(name, header, rows, numeric)
    if len(rows) > TABLE_ROWS_SHOWN_MOST:
        return table
    summary = html.escape(f"{name}: {len(rows)} rows")
    return f"<details>\n<summary>{summary}</summary>\n\n{table}\n\n</details>"


def comparison_markdown(experiment, outcome, base_experiment):
    """**Which is louder** (doc/analysis.md, "Comparisons and verdicts"), in Markdown, with a base:
    the headlines at equal thrust, equal power and equal speed, each with its line above 18 kHz; a
    table of every verdict, each level at each microphone and the mean along each axis; and every
    point's comparison, folded. A dry run's comparison is a line saying why there is none; without
    a base, nothing."""
    comparison = outcome.get("comparison")
    if comparison is None:
        return ""
    base = literal(comparison["base"])
    parts = ["### Which is louder"]
    if not comparison["compared"]:
        whose = "This experiment is" if experiment.dry_run else f"The base, {base}, is"
        parts.append(f"**Not compared:** {whose} a dry run: nothing turned.")
        return "\n\n".join(parts)
    axes = comparison["axes"]
    shared = comparison["positions"]
    words = (f"Each settled point against the base, {base}, at equal thrust, equal electrical power and equal speed: "
             "the base's value at the point's speed interpolated between its two settled points nearest in speed, "
             "and at its thrust or power between the two of its settled points, next to each other in the order "
             "of their speeds, that hold the point's thrust or power between them; none outside its range, as "
             "nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two "
             "stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference "
             "when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there "
             "and the base's at its two neighbours; else louder or quieter when every delta has that sign, else "
             "mixed. Each level is the mean in dB of a point's dwells, in "
             f"{offsets_words(experiment.offsets_known, experiment.offsets_source)}")
    if shared:
        words += (f"; the microphones' mean is the energy mean of the levels at the {joined_words(shared)} "
                  f"microphone{'s' if len(shared) > 1 else ''}, which both have.")
    else:
        words += "; the two have no microphone in common, so no mean."
    if axes == ["rpm"]:
        whose = "this experiment is" if experiment.kind == "baseline" else f"the base, {base}, is"
        words += (f" As {whose} a baseline, the two are compared at equal speed only: a baseline makes no thrust, and "
                  "its sound at a speed is the drive's, a background.")
    if any(row["note"] in (BASE_AT_FLOOR, EXPERIMENT_AT_FLOOR, BOTH_AT_FLOOR) for row in comparison["rows"]):
        # Said where it happens: a level at its room's floor, as a base silent above 18 kHz is.
        words += (f" A level within {FLOOR_MARGIN_DB:g} dB of its room's floor, the energy mean of its two silences' "
                  "levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a "
                  "base there is at least what it reads, one of this experiment's there at most, and with both there "
                  "says nothing; such points are left out of a verdict that has others.")
    parts.append(words)
    headlines = []
    for axis in COMPARISON_AXES:
        if axis in axes:
            headline = comparison["headlines"][axis]
            headlines.append(f"- {headline['words']} {headline['above_18khz']}")
    parts.append("\n".join(headlines))
    if comparison["notes"]:
        parts.append("**Notes:**")
        parts.append(list_markdown(comparison["notes"], bullet="*"))
    rows = []
    for axis in COMPARISON_AXES:
        if axis not in axes:
            continue
        name, unit = AXIS_WORDS[axis]
        for quantity in COMPARED_LEVELS:
            for entry in comparison["verdicts"]:
                if entry["axis"] != axis or entry["quantity"] != quantity:
                    continue
                verdict = entry["verdict"]
                row = [f"equal {name}", LEVEL_WORDS[quantity], entry["position"]]
                if verdict is None:
                    row += ["0", shown(None), shown(None), shown(None), shown(None)]
                else:
                    row += [str(verdict["points"]), f"{axis_value_words(verdict['x_low'], axis)} to "
                                                    f"{axis_value_words(verdict['x_high'], axis)} {unit}",
                            shown_delta(verdict["mean_delta"], 2), shown_delta(verdict["least_delta"], 2),
                            shown_delta(verdict["greatest_delta"], 2)]
                row.append(level_verdict_words(verdict, why=entry.get("why")))
                rows.append(row)
    parts.append("Every verdict: each level along each axis, at each microphone and at their mean, over the points "
                 "the base covers.")
    parts.append(table_markdown("The verdicts", ["Axis", "Level", "Microphone", "Points", "Range", "Mean Δ (dB)",
                                                 "Least Δ (dB)", "Greatest Δ (dB)", "Verdict"], rows,
                                numeric=(3, 5, 6, 7)))
    # Every point's comparison: its x along each axis, the microphones' mean dB(A), the base's at
    # each axis and the delta, and the loads' deltas.
    found = {}
    for entry in comparison["rows"]:
        found[(entry["target_rpm"], entry["axis"], entry["quantity"], entry["position"])] = entry
    # Against a baseline, whose thrust is the cell's noise, the loads in their own units: a share of
    # its near nothing would say nothing.
    in_units = comparison.get("baseline", False)
    header = ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Power (W)", "dB(A), mean"]
    for axis in COMPARISON_AXES:
        if axis in axes:
            header += [f"Base at equal {AXIS_WORDS[axis][0]}", "Δ (dB)"]
    for axis in COMPARISON_AXES:
        if axis not in axes:
            continue
        for load in COMPARED_LOADS[axis]:
            unit = "%"
            if load == "rpm" or in_units:
                unit = LOAD_WORDS[load][1]
            header.append(f"Δ {LOAD_WORDS[load][0]} at equal {AXIS_WORDS[axis][0]} ({unit})")
    point_rows = []
    for point in outcome.get("points", []):
        target = point["target_rpm"]
        own = None
        for axis in axes:
            entry = found.get((target, axis, "a_weighted_db", MEAN_POSITION))
            if entry is not None and own is None:
                own = entry["value"]
        row = [shown(target), shown(point["rpm"], 0), shown(point["thrust_g"], 2), shown(point["power_w"], 2),
               shown(own, 2)]
        for axis in COMPARISON_AXES:
            if axis not in axes:
                continue
            entry = found.get((target, axis, "a_weighted_db", MEAN_POSITION))
            if entry is None:
                row += [shown(None), shown(None)]
            elif entry["note"] == NO_BASE:
                row += ["no base", shown(None)]
            elif entry["note"] == BASE_TURNS_BACK:
                row += ["turns back", shown(None)]
            elif entry["note"] == BOTH_AT_FLOOR:
                row += [shown(entry["base_value"], 2), "both at floor"]
            else:
                # A delta against a base at its floor is at least what it reads, one at this
                # experiment's floor at most ([`floor_verdict`]).
                bound = {BASE_AT_FLOOR: "≥ ", EXPERIMENT_AT_FLOOR: "≤ "}.get(entry["note"], "")
                row += [shown(entry["base_value"], 2), bound + shown_delta(entry["delta"], 2)]
        for axis in COMPARISON_AXES:
            if axis not in axes:
                continue
            for load in COMPARED_LOADS[axis]:
                entry = found.get((target, axis, load, ""))
                if entry is None or entry["note"] in (NO_BASE, BASE_TURNS_BACK):
                    row.append(shown(None))
                elif load == "rpm":
                    row.append(shown_delta(entry["delta"], 0))
                elif in_units:
                    row.append(shown_delta(entry["delta"], 2))
                else:
                    row.append(shown_delta(entry["delta_percent"], 1))
        point_rows.append(row)
    if point_rows:
        missing_words = "\"no base\" outside its range"
        for row in point_rows:
            if "turns back" in row:
                missing_words += " and \"turns back\" where two stretches of its thrust or power hold the point's"
                break
        for row in point_rows:
            if any(cell.startswith(("≥ ", "≤ ")) or cell == "both at floor" for cell in row):
                missing_words += (", \"≥\" before a delta against a base at its room's floor, \"≤\" before one at this "
                                  "experiment's, \"both at floor\" where both are")
                break
        loads_words = "in % but the speed's, in RPM"
        if in_units:
            loads_words = "in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing"
        parts.append("Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at "
                     f"each axis and the delta, {missing_words}, and the loads' deltas, {loads_words}.")
        parts.append(folded_table_markdown("Each point against the base", header, point_rows,
                                           numeric=tuple(range(len(header)))))
    return "\n\n".join(parts)


def acoustic_value(quantity, position):
    """**A function giving a dwell's level of `quantity` at `position`** from its acoustics
    ([`window_acoustics`]), for [`settled_along`]; a tone, ("tone", order), from the tones already
    read ([`tone_of`]), never from a file, as the report is written once every file's reading is
    let go."""
    if isinstance(quantity, tuple):
        return tone_of(position, quantity[1])

    def value(row):
        entry = row.acoustics.get(position)
        if entry is None:
            return None
        return entry.get(quantity)

    return value


def drawn_base(outcome, axis, base_experiment):
    """**The base a chart along `axis` draws**: the base where the two are compared along it, else
    none, as a baseline is never set against thrust or power and a dry run is set against nothing."""
    comparison = outcome.get("comparison")
    if base_experiment is None or comparison is None or not comparison["compared"] or axis not in comparison["axes"]:
        return None
    return base_experiment


def target_ordered(points):
    """**Settled points as a line joins them** ([`settled_along`]'s, sorted by x): (x, value) each,
    in the order of their target speeds, as a sweep visits them, so that a thrust or a power that
    turns back as the speed rises is drawn turning back, never as a zigzag between points far apart
    in speed (doc/analysis.md, "Comparisons and verdicts")."""
    ordered = []
    for _, x, value, _, _ in sorted(points, key=lambda point: point[0]):
        ordered.append((x, value))
    return ordered


def point_lines(experiment, axis, value_of, base_experiment, base_value_of):
    """**A panel's lines of settled points** ([`settled_along`]): the experiment's points along the
    axis, (x, value) each, joined in the order of their target speeds ([`target_ordered`]), as a
    line in the first series colour, and the base's beneath, a thin grey line, where it is drawn;
    (label, colour, is the base, points) each, the experiment's first, its points none when it has
    none."""
    own = target_ordered(settled_along(experiment, axis, value_of))
    lines = [(legend_text(experiment.id), SERIES[0], False, own)]
    if base_experiment is not None:
        theirs = target_ordered(settled_along(base_experiment, axis, base_value_of))
        if theirs:
            lines.append((f"base {legend_text(base_experiment.id)}", MUTED_INK, True, theirs))
    return lines


def points_panels_chart(panels, x_label, y_label, simulated_note, chart_format):
    """**A quantity's settled points at each microphone, a panel each, side by side** (doc/analysis.md,
    "Comparisons and verdicts"): `panels` (the microphone's name, its lines, [`point_lines`]), in
    points.csv's order of the positions, sharing the y axis, so that the microphones read against one
    another; the experiment's points a line with markers in the first series colour, each the mean of
    its dwells, joined in the order its lines give them, their target speeds'; the base's a thin grey
    line without markers, beneath, as the charts against the speed draw it; the legend once, beside
    the last panel; a lone panel without a name, as g/W less idle is no microphone's. Its file's
    content in `chart_format`."""
    with matplotlib.rc_context(chart_style()):
        figure, grid = pyplot.subplots(1, len(panels), figsize=(7.2, 3.6), sharey=True, squeeze=False)
        handles = []
        seen = set()
        for axes, (name, lines) in zip(grid[0], panels):
            for label, colour, is_base, points in lines:
                if is_base:
                    style = {"color": colour, "linewidth": BASE_LINE_WIDTH, "zorder": 2}
                else:
                    style = {"color": colour, "linewidth": 2, "marker": "o", "markersize": 5, "markerfacecolor": colour,
                             "markeredgecolor": colour, "zorder": 3}
                axes.plot([x for x, _ in points], [value for _, value in points], **style)
                if label not in seen:
                    seen.add(label)
                    swatch = dict(style)
                    swatch.pop("zorder")
                    handles.append(Line2D([], [], label=label, **swatch))
            if name:
                axes.set_title(name, fontsize=10, color=SECONDARY_INK)
            axes.set_xlabel(x_label)
            bare_axes(axes)
        grid[0][0].set_ylabel(y_label)
        if simulated_note:
            grid[0][0].text(0.0, 1.09, simulated_note, transform=grid[0][0].transAxes, color=SECONDARY_INK, fontsize=9,
                            va="bottom")
        legend = grid[0][-1].legend(handles=handles, loc="upper left", bbox_to_anchor=(1.03, 1.0), fontsize=9,
                                    labelcolor=SECONDARY_INK, handlelength=2.6)
        legend_as_written(legend)
        return chart_content(figure, chart_format)


def base_not_drawn_words(outcome, axis, base_experiment, quantity_words):
    """**Why a chart of loudness against a load leaves the base out** ([`loudness_markdown`]), as
    its caption says it: the comparison could not be made, which the problems say; a dry run, either
    side, is set against nothing; a baseline is set against the speed alone; else the base has no
    settled point with both the axis's value and the chart's quantity."""
    base = literal(base_experiment.id)
    comparison = outcome.get("comparison")
    if comparison is None:
        return f" The base, {base}, is not drawn: the comparison with it could not be made."
    if not comparison["compared"]:
        return f" The base, {base}, is not drawn: a dry run is set against nothing, as nothing turned."
    if axis not in comparison["axes"]:
        return " The base is not set against this axis, so it is not drawn."
    return (f" The base, {base}, has no settled point with both {AXIS_ARTICLES[axis]} and {quantity_words}, so it "
            "is not drawn.")


def loudness_markdown(experiment, outcome, base_experiment, charts):
    """**Loudness against thrust and power** (doc/analysis.md, "Comparisons and verdicts"), in
    Markdown, with a base or without: the A-weighted level against thrust and against the electrical
    power, g/W less idle against thrust, the level above 18 kHz against the speed and, for a
    propeller with blades given, the blade-passing tone's level against the speed; each the settled
    points the verdicts weigh, each level's chart a panel per microphone with levels, on one axis
    ([`points_panels_chart`]), the base a thin grey line where the two are compared along that axis
    ([`drawn_base`]), its caption saying why where it is not ([`base_not_drawn_words`]); a chart
    with nothing to draw left out. A baseline makes no thrust and a dry run turns nothing: neither is
    drawn against its cell's noise, and the section says so."""
    simulated = experiment.dry_run
    note = "Dry run: speeds simulated" if simulated else None
    speed_label = "Speed, simulated (RPM)" if simulated else "Speed (RPM)"
    offsets = offsets_words(experiment.offsets_known, experiment.offsets_source)
    blades = propeller_blades(experiment)
    points_words = ("each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of "
                    "their target speeds")
    # Thrust without a propeller turning is the cell's noise: no chart is drawn against it.
    no_thrust = None
    if experiment.dry_run:
        no_thrust = "a dry run turns nothing"
    elif experiment.kind == "baseline":
        no_thrust = "a baseline makes no thrust"
    specifications = [
        ("thrust_g", "a_weighted_db", "Thrust (g)", "A-weighted level (dB)", "The A-weighted level against thrust",
         f"Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in {offsets}, "
         f"against its thrust from the zero line, {points_words}: a panel per microphone, their levels on one axis.",
         "level_against_thrust"),
        ("power_w", "a_weighted_db", "Electrical power (W)", "A-weighted level (dB)",
         "The A-weighted level against electrical power",
         f"Each settled point's A-weighted level, in {offsets}, against its electrical power, the mean of V × I at "
         f"the ESC, {points_words}: a panel per microphone, their levels on one axis.", "level_against_power"),
        ("thrust_g", "grams_per_watt", "Thrust (g)", "g/W less idle", "Thrust per watt against thrust",
         "Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle "
         f"draw, against its thrust, the fair way to read it, {points_words}.", "grams_per_watt_against_thrust"),
        ("rpm", "above_18khz_db", speed_label, "Level above 18 kHz (dB)", "The level above 18 kHz against speed",
         "Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's "
         f"Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in {offsets}, {points_words}. The "
         "INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by "
         "an amount the part does not specify: set propeller against propeller at one microphone, both meet the same "
         "response. Nothing above the Nyquist frequency is recorded.", "above_18khz_against_speed"),
    ]
    if blades is not None and not experiment.dry_run:
        specifications.append(
            ("rpm", ("tone", blades), speed_label, "BPF level (dB)", "The blade-passing tone against speed",
             f"Each settled point's blade-passing tone, {blades} × its dwells' measured speed ÷ 60, its level the "
             f"greatest band within 2 % of it, and at least a band either side, per band of {DWELL_BAND_HZ:.2f} Hz, in "
             f"{offsets}, {points_words}.", "bpf_against_speed"))
    # What each chart draws, in the words saying the base has none of it.
    quantity_words = {"a_weighted_db": "an A-weighted level", "grams_per_watt": "a g/W less idle",
                      "above_18khz_db": "a level above 18 kHz"}
    parts = []
    for axis, quantity, x_label, y_label, title, caption, what in specifications:
        if no_thrust is not None and axis == "thrust_g":
            continue
        base = drawn_base(outcome, axis, base_experiment)
        panels = []
        if quantity == "grams_per_watt":
            lines = point_lines(experiment, axis, load_of(experiment, quantity), base,
                                load_of(base, quantity) if base is not None else None)
            if lines[0][3]:
                panels.append(("", lines))
        else:
            for position in POSITIONS:
                value_of = acoustic_value(quantity, position)
                lines = point_lines(experiment, axis, value_of, base, value_of)
                if lines[0][3]:
                    panels.append((position, lines))
        if not panels:
            continue
        if simulated:
            title = "Dry run: " + title[0].lower() + title[1:]
        # The base's words from what the chart draws: a line where any panel has one.
        drawn = False
        for _, lines in panels:
            for _, _, is_base, _ in lines:
                if is_base:
                    drawn = True
        if drawn:
            caption += f" The base, {literal(base.id)}, as a thin grey line without markers"
            caption += ", its tone at the same order of its own speed." if isinstance(quantity, tuple) else "."
        elif base_experiment is not None:
            caption += base_not_drawn_words(outcome, axis, base_experiment,
                                            quantity_words.get(quantity, "a blade-passing tone"))
        link = charts.add(experiment.id, what, points_panels_chart(panels, x_label, y_label, note, charts.format))
        parts.append(figure_markdown(title, caption, link))
    if not parts:
        return ""
    heading = ["### Loudness against thrust and power"]
    if no_thrust is not None:
        heading.append(f"Not drawn against thrust: {no_thrust}, so its cell reads only its own noise.")
    return "\n\n".join(heading + parts)


def band_label(target):
    """A settled point's label on a band map's axis: its target speed."""
    return format_number(target)


def rough_bands_words():
    """**The bands that read roughly**, as a caption says it after a sentence of its own
    ([`rough_bands`]): the spectra's bands are 2.93 Hz wide at every rate ([`DWELL_SPECTRUM_SEGMENT`])."""
    rough = rough_bands(DWELL_BAND_HZ)
    if not rough:
        return ""
    named = joined_words(rough)
    return (f" The {named} Hz band{'s are' if len(rough) > 1 else ' is'} narrower than three of the spectrum's "
            f"{DWELL_BAND_HZ:.2f} Hz bands, so read{'' if len(rough) > 1 else 's'} roughly.")


#: **How a point's bands add up** (doc/analysis.md, "Acoustics"), the words both the bands' map and
#: the spectra per point carry: each band is the mean in dB of the dwells' bands, not of their power.
POINT_BANDS_WORDS = ("A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its "
                     "dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, "
                     "reading low in both bands.")


def sound_per_frequency_markdown(experiment, outcome, charts):
    """**Sound per frequency** (doc/analysis.md, "Acoustics"), in Markdown: the A-weighted
    one-third-octave map, a panel per microphone, a column per settled point in speed order, a row
    per band, on one colour scale ([`map_scale`]); with a base, the delta maps at equal speed and at
    equal thrust, where the two are compared along it, on a diverging scale symmetric about 0
    ([`delta_scale`]), a cell with no base value hatched, a microphone with no delta at all left
    out."""
    points = outcome.get("points", [])
    positions = []
    for position in POSITIONS:
        if any(position in point["positions"] and point["positions"][position]["a_bands_db"] is not None
               for point in points):
            positions.append(position)
    if not points or not positions:
        return ""
    labels = [band_label(point["target_rpm"]) for point in points]
    matrices = {}
    for position in positions:
        values = numpy.full((len(THIRD_OCTAVE_NOMINAL), len(points)), numpy.nan)
        for column, point in enumerate(points):
            levels = point["positions"].get(position)
            if levels is not None and levels["a_bands_db"] is not None:
                values[:, column] = levels["a_bands_db"]
        matrices[position] = values
    boundaries = map_scale({"positions": positions, "levels": matrices})
    words = ("Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its "
             "dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a "
             "bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's "
             "dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. "
             f"{POINT_BANDS_WORDS} The levels are in "
             f"{offsets_words(experiment.offsets_known, experiment.offsets_source)}.{rough_bands_words()} A band with "
             "no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in "
             "point_bands.csv.")
    title = "The A-weighted one-third-octave bands"
    if experiment.dry_run:
        title = "Dry run: the A-weighted one-third-octave bands"
    parts = ["### Sound per frequency", words]
    drawn = {}
    for position in positions:
        drawn[position] = map_values(matrices[position], boundaries)
    link = charts.add(experiment.id, "third_octave_map", band_map_chart(
        labels, [(position, drawn[position]) for position in positions], boundaries, MAP_COLOURS,
        "Band level (dB(A))", level_ticks(boundaries), False, charts.format))
    parts.append(figure_markdown(title, f"{len(points)} settled point{'s' if len(points) != 1 else ''}, in speed "
                                        f"order; a colour every {MAP_STEP_DB:g} dB from {boundaries[0]:g} to "
                                        f"{boundaries[-1]:g} dB(A).", link))
    comparison = outcome.get("comparison")
    if comparison is None or not comparison["compared"]:
        return "\n\n".join(parts)
    found = {}
    for entry in comparison["rows"]:
        if entry["quantity"].startswith("a_") and entry["delta"] is not None:
            found[(entry["axis"], entry["target_rpm"], entry["quantity"], entry["position"])] = entry["delta"]
    for axis in ("rpm", "thrust_g"):
        if axis not in comparison["axes"]:
            continue
        deltas = []
        left_out = []
        for position in positions:
            values = numpy.full((len(THIRD_OCTAVE_NOMINAL), len(points)), numpy.nan)
            for column, point in enumerate(points):
                for band, nominal in enumerate(THIRD_OCTAVE_NOMINAL):
                    delta = found.get((axis, point["target_rpm"], f"a_{nominal}", position))
                    if delta is not None:
                        values[band, column] = delta
            # A panel with no delta at all, as at a microphone the base lacks, would be all hatching.
            if numpy.any(numpy.isfinite(values)):
                deltas.append((position, values))
            else:
                left_out.append(position)
        scale, beyond = delta_scale([values for _, values in deltas])
        if scale is None:
            continue
        name = AXIS_WORDS[axis][0]
        step = scale[1] - scale[0]
        if axis == "rpm":
            matched = "interpolated between the base's two settled points nearest in speed"
        else:
            matched = (f"interpolated between the two of the base's settled points, next to each other in the order of "
                       f"their speeds, that hold the point's {name} between them")
        title = f"Each band against the base at equal {name}"
        caption = (f"Each band's delta, its A-weighted level less the base's, {literal(comparison['base'])}'s, at the "
                   f"point's {name}, {matched}: red where this experiment is louder, blue where it is quieter, on a "
                   f"scale symmetric about 0 in steps of {step:g} dB, each centred on a multiple of it, to "
                   f"±{scale[-1]:g} dB, which {DELTA_SCALE_PERCENTILE} % of the deltas lie within")
        caption += ("; a delta beyond it takes the end's colour" if beyond else "")
        caption += "; a cell with no base value, outside its range"
        if axis != "rpm":
            caption += f" or where its {name} turns back"
        caption += ", hatched."
        if left_out:
            caption += (f" The {joined_words(left_out)} microphone{'s have' if len(left_out) > 1 else ' has'} no band "
                        "set against the base, so no panel.")
        # The weighting's slope across a band moves a delta where a tone moves within it: at equal
        # thrust a propeller pulling harder turns slower, its tones lower (analysis.md, "Acoustics").
        caption += (" An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies "
                    "on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's "
                    "slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below "
                    "100 Hz. comparisons.csv holds both.")
        link = charts.add(experiment.id, f"band_deltas_at_equal_{'speed' if axis == 'rpm' else 'thrust'}",
                          band_map_chart(labels, deltas, scale, DELTA_COLOURS, "Δ dB: red louder, blue quieter",
                                         delta_ticks(scale), beyond, charts.format, hatched=True))
        parts.append(figure_markdown(title, caption, link))
    return "\n\n".join(parts)


def has_sound(point):
    """Whether any microphone's spectrum at a settled point has a level: none where each file there
    holds only zeros, as an unplugged microphone's do, its every band without power."""
    for levels in point["positions"].values():
        spectrum = levels["spectrum_db"]
        if spectrum is not None and numpy.any(numpy.isfinite(spectrum)):
            return True
    return False


def spectra_per_point_markdown(experiment, outcome, base_experiment, charts):
    """**Spectra per point** (doc/analysis.md, "Acoustics"), in Markdown, inside <details>: a chart per
    settled point in speed order ([`point_spectrum_chart`]), its spectrum to the Nyquist frequency at
    each microphone and its A-weighted bands, the base's point nearest in speed within 5 % dotted
    where the two are compared, its speed named; further than that, the base not drawn, which the
    caption says. A point whose every file holds only zeros has nothing to draw, which its line
    says in place of a chart ([`has_sound`])."""
    points = outcome.get("points", [])
    drawn = [point for point in points if any(levels["spectrum_db"] is not None
                                               for levels in point["positions"].values())]
    if not drawn:
        return ""
    matched = outcome.get("base_points") or [None] * len(points)
    comparison = outcome.get("comparison")
    compared = comparison is not None and comparison["compared"]
    orders = tone_orders(propeller_blades(experiment), motor_pole_pairs(experiment))
    offsets = offsets_words(experiment.offsets_known, experiment.offsets_source)
    words = ("Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in "
             "dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows "
             "of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the "
             "Nyquist frequency, 24 kHz at 48,000 a second, in "
             f"{offsets}; the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to "
             "15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's "
             "mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's "
             f"dB(A), its dwells' mean, in the legend. {POINT_BANDS_WORDS}{rough_bands_words()}")
    if experiment.dry_run:
        words += " A dry run: its speeds are simulated, so no tone is marked."
    if compared:
        words += (f" Dotted, in each microphone's colour, the base's, {literal(comparison['base'])}'s, settled point "
                  f"nearest in speed within {BASE_SPEED_REACH * 100:g} %: a measured spectrum, not a blend of two, as "
                  "the tones move with the speed.")
    figures = []
    charted = 0
    for point, base_point in zip(points, matched):
        if point not in drawn:
            continue
        tones = []
        if not experiment.dry_run and point["rpm"] is not None:
            for name, _, frequency_hz in dwell_tones(orders, point["rpm"]):
                tones.append((name, frequency_hz))
        dwells = len(point["rows"])
        caption = f"{len(point['rows'])} dwell{'s' if dwells != 1 else ''}"
        if point["rpm"] is not None:
            caption = (f"{point['rpm']:,.0f} RPM {'simulated' if experiment.dry_run else 'measured'}, " + caption)
        title = f"The point of {format_number(point['target_rpm'])} RPM"
        if not has_sound(point):
            # Nothing finite to draw, nor a scale to draw it on: the line says so in the chart's place.
            figures.append(f"**{title}.** {caption}: every microphone's file here holds only zeros, so there is no "
                           "spectrum to draw.")
            continue
        base_label = None
        if base_point is not None:
            difference = (base_point["rpm"] - point["rpm"]) / point["rpm"] * 100.0
            caption += (f"; dotted, the base's point of {format_number(base_point['target_rpm'])} RPM, "
                        f"{base_point['rpm']:,.0f} RPM measured, {difference:+.1f} %")
            base_label = f"base {legend_text(comparison['base'])}, {base_point['rpm']:,.0f} RPM"
        elif compared:
            caption += (f"; the base has no settled point within {BASE_SPEED_REACH * 100:g} % of its speed, so it is not "
                        "drawn")
        link = charts.add(experiment.id, "point_spectrum", point_spectrum_chart(point, base_point, base_label, tones,
                                                                                 charts.format))
        figures.append(figure_markdown(title, caption + ".", link))
        charted += 1
    summary = f"Spectra per point: {charted} chart{'s' if charted != 1 else ''}"
    if charted < len(figures):
        silent = len(figures) - charted
        summary += f", {silent} point{'s' if silent != 1 else ''} of zeros"
    return "\n\n".join(["### Spectra per point", words,
                        f"<details>\n<summary>{html.escape(summary)}</summary>\n\n" + "\n\n".join(figures)
                        + "\n\n</details>"])


def together_offsets_words(experiments):
    """**The unit of the experiments' levels together**, as a caption says it, in Markdown: less each
    position's offset, or at the nominal sensitivity for each experiment whose offsets are unknown,
    its id literal ([`offsets_words`])."""
    unknown = []
    for experiment in experiments:
        if not experiment.offsets_known:
            unknown.append(literal(experiment.id))
    if not unknown:
        return "dB SPL less each position's offset"
    if len(unknown) == len(experiments):
        return "dB SPL at the INMP441's nominal sensitivity, as no experiment's microphones' offsets are known"
    return ("dB SPL less each position's offset, but at the INMP441's nominal sensitivity for "
            f"{', '.join(unknown)}, whose microphones' offsets are unknown")


def together_markdown(analysis, charts):
    """**The experiments together** (doc/analysis.md, "Comparisons and verdicts" and "Local
    loading"), in Markdown: the levels and g/W ([`together_levels_markdown`]), then the wake
    ([`together_wake_markdown`]); the section's heading once, with whichever has two experiments or
    more to draw; nothing when neither has."""
    levels = together_levels_markdown(analysis, charts)
    wake = together_wake_markdown(analysis, charts)
    if not wake:
        return levels
    if not levels:
        return "\n\n".join(["## The experiments together", wake])
    return "\n\n".join([levels, wake])


def together_wake_markdown(analysis, charts):
    """**The wake of every experiment together** (doc/analysis.md, "Local loading"): the wake against
    speed and against thrust, and the local loading's ratio against thrust, each experiment's settled
    points ([`settled_along`], [`ratio_along`]) joined in the order of their target speeds
    ([`target_ordered`]), in its series colour in the experiments table's order, a baseline dashed in
    grey, as the levels' charts draw them; a chart with fewer than two experiments left out. A dry
    run is left out, as nothing turned, and so are a propeller whose wake reads zero throughout, its
    probe lifted out, and one that pushes, its mouth in its inflow; the captions name each. The
    paragraph before the charts names those drawn, and the diameters once where they differ. ""
    when no chart has two."""
    drawn = []
    left_out = []
    for experiment, outcome in analysis.experiments:
        wake = outcome.get("wake")
        if wake is None or wake["state"] == "none":
            continue
        if experiment.dry_run:
            left_out.append((experiment.id, "a dry run turns nothing"))
            continue
        if wake["state"] == "zero" and experiment.kind != "baseline":
            left_out.append((experiment.id, "its wake reads zero throughout, the probe lifted out"))
            continue
        if wake["state"] == "pushing":
            left_out.append((experiment.id, "it pushes, its mouth in its inflow"))
            continue
        drawn.append((experiment, wake))
    if len(drawn) < 2:
        return ""
    # The series colours as the levels' charts give them: each experiment that is not a baseline
    # takes the palette's next, in the experiments table's order.
    series_colours = {}
    number = 0
    for experiment, _ in analysis.experiments:
        if experiment.kind == "baseline" or experiment.dry_run:
            continue
        series_colours[experiment.id] = SERIES[number] if number < len(SERIES) else MUTED_INK
        number += 1
    # The propellers' diameters, the drawn ones': when they differ, each legend names its own.
    diameters = sorted({wake["diameter_mm"] for experiment, wake in drawn
                        if experiment.kind != "baseline" and wake["diameter_mm"] is not None})
    differ = len(diameters) > 1
    # The experiments left out, by their reason, in the words the levels' charts use for a dry run:
    # a dict keeps its reasons in the order first met.
    by_reason = {}
    for identifier, why in left_out:
        by_reason.setdefault(why, []).append(literal(identifier))
    left_out_words = "".join(f" Left out, as {why}: {', '.join(identifiers)}." for why, identifiers in by_reason.items())
    wake_words = "each settled point's wake, the mean of its dwells'"
    # Each chart's x axis and quantity, its labels, title, file word, caption, what the caption adds
    # where a baseline is drawn, its reference line, and how the paragraph names it.
    specifications = [("rpm", "wake_corrected_pa", "Speed (RPM)", "Wake (Pa)", "The wake against speed",
                       "wake_against_speed", f"{wake_words}, against its measured speed",
                       "; a baseline's the motor's own", None, "against speed"),
                      ("thrust_g", "wake_corrected_pa", "Thrust (g)", "Wake (Pa)", "The wake against thrust",
                       "wake_against_thrust",
                       f"{wake_words}, against its thrust from the zero line: at equal thrust, a higher wake is a "
                       "ring more loaded", "; a baseline's column near 0 g, the cell's noise, as it makes no thrust",
                       None, "against thrust"),
                      ("thrust_g", "local_loading_ratio", "Thrust (g)", "Local loading ÷ average loading",
                       "The local loading against thrust", "local_loading_against_thrust",
                       "each settled point's ratio, its wakes summed over its average loadings T ÷ (π D² ÷ 4) summed, "
                       "against its thrust from the zero line; the dotted line is the average, 1", "",
                       (1.0, "the average loading"), "each propeller's local loading's ratio against thrust")]
    parts = []
    named = []
    for axis, quantity, x_label, y_label, title, what, values, baseline_words, reference, name in specifications:
        series = []
        for experiment, wake in drawn:
            if quantity == "local_loading_ratio":
                if not wake["loading"]:
                    continue
                points = target_ordered(ratio_along(experiment, axis))
            else:
                points = target_ordered(settled_along(experiment, axis, load_of(experiment, quantity)))
            if not points:
                continue
            baseline = experiment.kind == "baseline"
            label = legend_text(experiment.id) + (", baseline" if baseline else "")
            if differ and not baseline and wake["diameter_mm"] is not None:
                label += f", {wake['diameter_mm']:g} mm"
            series.append((label, series_colours.get(experiment.id, MUTED_INK), baseline, points))
        if len(series) < 2:
            continue
        # The baseline's words only where one is drawn: the third member of each series says so.
        caption = f"{len(series)} experiments, {values}"
        if any(entry[2] for entry in series):
            caption += baseline_words
        caption += "." + left_out_words
        link = charts.add(TOGETHER, what, together_chart(series, x_label, y_label, charts.format, reference))
        parts.append(figure_markdown(title, caption, link))
        named.append(name)
    if not parts:
        return ""
    words = ("**The wake.** The wake probe's reading at its mouth, less its zero line and × 966 ÷ p, of every "
             f"experiment that turned with the probe in place: {joined_words(named)}.")
    if differ:
        words += (f" **Their diameters differ**, {joined_words([f'{diameter:g}' for diameter in diameters])} mm, each "
                  "named in the legends: the mouth samples another ring of each, so they are not like for like.")
    return "\n\n".join([words] + parts)


def together_levels_markdown(analysis, charts):
    """**The experiments' levels together** (doc/analysis.md, "Comparisons and verdicts"), in Markdown, when two
    or more experiments with levels that turned are analysed: the A-weighted level, the microphones'
    energy mean, against thrust and against the electrical power, g/W less idle against thrust, and
    the level above 18 kHz, the microphones' energy mean, against thrust; each experiment's settled
    points ([`settled_along`]) joined in the order of their target speeds ([`target_ordered`]), in
    its series colour, in the experiments table's order, a baseline dashed in grey; the mean over the
    microphones every experiment drawn has; each caption saying what its values are, and the level
    above 18 kHz's carrying its caution. A dry run is left out, which the caption says; nothing when
    fewer than two are left."""
    drawn = []
    left_out = []
    for experiment, outcome in analysis.experiments:
        if "points" not in outcome or not positions_with_levels(experiment):
            continue
        if experiment.dry_run:
            left_out.append(experiment.id)
            continue
        drawn.append(experiment)
    if len(drawn) < 2:
        return ""
    shared = list(POSITIONS)
    for experiment in drawn:
        own = positions_with_levels(experiment)
        shared = [position for position in shared if position in own]
    series_colours = {}
    number = 0
    for experiment in drawn:
        if experiment.kind == "baseline":
            continue
        series_colours[experiment.id] = SERIES[number] if number < len(SERIES) else MUTED_INK
        number += 1
    microphones = ""
    if shared:
        microphones = f"the {joined_words(shared)} microphone{'s' if len(shared) > 1 else ''}"
    # A baseline makes no thrust: against thrust its points stand in a column at the cell's noise, which
    # the words say, so that the column is not read as a propeller's.
    baseline_words = ""
    if any(experiment.kind == "baseline" for experiment in drawn):
        baseline_words = ", its points against thrust a column near 0 g, the cell's noise, as a baseline makes no thrust"
    parts = ["## The experiments together",
             "Every experiment with levels that turned, its settled points, each the mean of its dwells, joined in the "
             "order of their target speeds, as a line in its series colour in the order of the experiments table, a "
             "baseline dashed in grey" + baseline_words
             + (f"; the levels the microphones' energy mean over {microphones}, which every one has" if shared else "")
             + "."]
    # Each chart's caption names a dry run it leaves out, as nothing turned in it.
    left_out_words = ""
    if left_out:
        left_out_words = (" Left out, as a dry run turns nothing: "
                          + ", ".join(literal(identifier) for identifier in left_out) + ".")
    # What each chart's values are (analysis.md, "Comparisons and verdicts"): a level, each dwell's the
    # energy mean of its microphones' ([`positions_mean`]), each point's the mean in dB of its dwells'.
    levels = (f"the mean in dB of its dwells', each dwell's the energy mean of its levels at {microphones}, in "
              f"{together_offsets_words(drawn)}")
    against = {"thrust_g": "against its mean thrust from the zero line over the dwells that have both",
               "power_w": "against its mean electrical power, V × I at the ESC, over the dwells that have both"}
    specifications = [("thrust_g", "a_weighted_db", "Thrust (g)", "A-weighted level (dB)",
                       "The A-weighted level against thrust", "level_against_thrust",
                       f"each settled point's A-weighted level {levels}, {against['thrust_g']}."),
                      ("power_w", "a_weighted_db", "Electrical power (W)", "A-weighted level (dB)",
                       "The A-weighted level against electrical power", "level_against_power",
                       f"each settled point's A-weighted level {levels}, {against['power_w']}."),
                      ("thrust_g", "grams_per_watt", "Thrust (g)", "g/W less idle", "Thrust per watt against thrust",
                       "grams_per_watt_against_thrust",
                       "each settled point's thrust per watt, the zero line's thrust over its electrical power less "
                       f"the ESC's idle draw, the mean of its dwells', {against['thrust_g']}."),
                      ("thrust_g", "above_18khz_db", "Thrust (g)", "Level above 18 kHz (dB)",
                       "The level above 18 kHz against thrust", "above_18khz_against_thrust",
                       "each settled point's level above 18 kHz, above most adults' hearing, unweighted, from 18 kHz "
                       f"to the file's Nyquist frequency, {levels}, {against['thrust_g']}. The INMP441-class "
                       "microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by "
                       "an amount the part does not specify: set propeller against propeller at one microphone, both "
                       "meet the same response.")]
    for axis, quantity, x_label, y_label, title, what, values in specifications:
        if quantity != "grams_per_watt" and not shared:
            continue
        series = []
        for experiment in drawn:
            if quantity == "grams_per_watt":
                value_of = load_of(experiment, "grams_per_watt")
            else:
                value_of = level_of(quantity, MEAN_POSITION, shared)
            points = target_ordered(settled_along(experiment, axis, value_of))
            if not points:
                continue
            baseline = experiment.kind == "baseline"
            label = legend_text(experiment.id) + (", baseline" if baseline else "")
            series.append((label, series_colours.get(experiment.id, MUTED_INK), baseline, points))
        if len(series) < 2:
            continue
        caption = f"{len(series)} experiments, {values}{left_out_words}"
        link = charts.add(TOGETHER, what, together_chart(series, x_label, y_label, charts.format))
        parts.append(figure_markdown(title, caption, link))
    if len(parts) == 2:
        return ""
    return "\n\n".join(parts)


def short_headline(outcome):
    """**The experiments table's column "At equal thrust"**: the headline in short, "-1.6 dB(A), +9.8 %
    W", the mean deltas of the microphones' mean A-weighted level and of the power; a dash without."""
    comparison = outcome.get("comparison")
    if comparison is None or "thrust_g" not in comparison["headlines"]:
        return "—"
    return comparison["headlines"]["thrust_g"]["short"] or "—"


# --- the room's air and the wake's loading in the report (doc/analysis.md, "Thrust and efficiency") ---


def air_summary(experiment):
    """**The room's air across the run** ([`window_air`]): over every window points.csv gives one,
    the least and the greatest pressure in hPa, temperature, humidity and density; the BMP280's
    offset; and how many windows took each input as read and each replacement, by its words. A dict
    with `windows` 0 and every range None for an experiment without a window."""
    rows = [row for row in experiment.rows if row.has_window()]
    found = {"windows": len(rows), "offset_pa": pressure_offset_pa(experiment), "sources": {}}
    for name, derived, scale in (("pressure_hpa", "air_pressure_pa", 0.01), ("temperature_c", "air_temperature_c", 1.0),
                                 ("humidity_percent", "air_humidity_percent", 1.0),
                                 ("density_kg_m3", "density_kg_m3", 1.0)):
        values = [row.derived[derived] * scale for row in rows if isinstance(row.derived.get(derived), float)]
        found[f"{name}_low"] = min(values) if values else None
        found[f"{name}_high"] = max(values) if values else None
    for row in rows:
        words = row.derived.get("density_from")
        if not words:
            # A window whose air was never worked out, as in an analysis that failed before it.
            continue
        # Each replacement counted on its own: "standard pressure; assumed humidity" is two.
        for part in words.split("; "):
            found["sources"][part] = found["sources"].get(part, 0) + 1
    return found


def span_words(low, high, places, unit):
    """**A range for the report's words**: "1016.57 to 1016.69 hPa", or one number where both ends
    agree at the places given."""
    first = f"{low:.{places}f}"
    second = f"{high:.{places}f}"
    if first == second:
        return f"{first} {unit}"
    return f"{first} to {second} {unit}"


#: **Each replacement of the room's air in the report's words** ([`air.room_air`]): what took the
#: input's place, and whose place it took.
AIR_REPLACEMENT_WORDS = {
    air.STANDARD_PRESSURE_WORDS: (f"standard pressure ({air.STANDARD_PRESSURE_PA / 100.0:.2f} hPa)", "the BMP280's"),
    air.TYPED_TEMPERATURE_WORDS: ("config.json's temperature (typed at setup or read at Start)", "the SHT45's"),
    air.ASSUMED_TEMPERATURE_WORDS: (f"{air.ASSUMED_TEMPERATURE_C:g} °C (assumed)", "the SHT45's"),
    air.ASSUMED_HUMIDITY_WORDS: (f"{air.ASSUMED_HUMIDITY_PERCENT:g} % humidity (assumed)", "the SHT45's")}

#: **config.json's temperature in the report's words, by the part its `room_temperature_from`
#: names** ([`typed_temperature_from`]), from firmware 0.5 on: where the temperature typed or read at
#: Start came from. A file without it keeps [`AIR_REPLACEMENT_WORDS`]' own.
TYPED_FROM_WORDS = {"typed": "typed at setup", "SHT45": "the SHT45's at Start", "BMP280": "the BMP280's at Start"}


def replacement_words(part, room_from=None, typed_from=None):
    """**One replacement of the room's air in the report's words**, what took the input's place and
    whose place it took ([`AIR_REPLACEMENT_WORDS`]), None for a part it does not know. From firmware
    0.5 on, `room_from` given ([`room_temperature_sources`]), a temperature replaced took the place of
    the SHT45's and the BMP280's, either of which could have given it, and config.json's temperature
    names the part `typed_from` says it came from ([`TYPED_FROM_WORDS`]); a folder from before, its
    `room_from` None, keeps the words as they were."""
    words = AIR_REPLACEMENT_WORDS.get(part)
    if words is None or room_from is None:
        return words
    what, instead = words
    if part in (air.TYPED_TEMPERATURE_WORDS, air.ASSUMED_TEMPERATURE_WORDS):
        instead = "the SHT45's and the BMP280's"
    if part == air.TYPED_TEMPERATURE_WORDS and typed_from in TYPED_FROM_WORDS:
        what = f"config.json's temperature ({TYPED_FROM_WORDS[typed_from]})"
    return what, instead


def air_words(summary, offset_c=0.0, room_from=None, typed_from=None):
    """**The room's air as the report's facts give it** ([`air_summary`]): the density by CIPM-2007
    over the run, the ranges it came from over the run's windows, and where each input came from;
    the BMP280's offset only where some window had its pressure; the room's temperature and
    humidity named as the SHT45's plus `offset_c`, config.json's
    `calibration.room_temperature_offset_c`, where it is not 0 ([`room_temperature_offset`]). **From
    firmware 0.5 on**, `room_from`, the windows by the part that gave the room's temperature
    ([`room_temperature_sources`]): the BMP280's named in the windows it gave it, or throughout where
    the SHT45 gave none; and `typed_from`, config.json's `room_temperature_from`, naming where its
    temperature came from in a replacement ([`replacement_words`]). `room_from` None, a folder from
    before, reads as analyzer 0.15 read it. None without a window."""
    if not summary["windows"] or summary["density_kg_m3_low"] is None:
        return None
    windows = summary["windows"]
    sources = summary["sources"]
    words = (f"ρ {span_words(summary['density_kg_m3_low'], summary['density_kg_m3_high'], 4, 'kg/m³')} over the run "
             f"(CIPM-2007), from {span_words(summary['pressure_hpa_low'], summary['pressure_hpa_high'], 2, 'hPa')}, "
             f"{span_words(summary['temperature_c_low'], summary['temperature_c_high'], 2, '°C')} and "
             f"{span_words(summary['humidity_percent_low'], summary['humidity_percent_high'], 1, '%')} over its "
             f"{windows} windows")
    # The replacements, each with its count, in the order first met: a dict keeps that order.
    replaced = {part: count for part, count in sources.items() if part != air.MEASURED}
    pressure_replaced = replaced.get(air.STANDARD_PRESSURE_WORDS, 0)
    temperature_replaced = replaced.get(air.TYPED_TEMPERATURE_WORDS, 0) + replaced.get(air.ASSUMED_TEMPERATURE_WORDS, 0)
    humidity_replaced = replaced.get(air.ASSUMED_HUMIDITY_WORDS, 0)
    if pressure_replaced == windows and temperature_replaced == windows and humidity_replaced == windows:
        # No sensor of the room answered in any window: the replacements alone, and no offset.
        what = []
        for part in replaced:
            known = replacement_words(part, room_from, typed_from)
            what.append(part if known is None else known[0])
        return f"{words}: no room sensor read, so {joined_words(what)} in every window"
    # The sensors read in some window at least, the BMP280's with its offset; then the replacements.
    read = []
    if pressure_replaced < windows:
        offset = summary["offset_pa"]
        if offset == 0:
            read.append("the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not "
                        "yet set against a weather station (bring-up, \"The room's air\") --")
        else:
            read.append(f"the BMP280's pressure plus its offset from a weather station, "
                        f"`calibration.room_pressure_offset_pa`, {offset:g} Pa,")
    # From firmware 0.5 on, the windows each part gave the room's temperature in; before it, the
    # SHT45's in every window that had one, its count unknown here and never needed.
    sht45_windows = None
    bmp280_windows = 0
    if room_from is not None:
        sht45_windows = room_from["SHT45"]
        bmp280_windows = room_from["BMP280"]
    if sht45_windows == 0 and bmp280_windows > 0:
        # The SHT45 silent in every window: the room's temperature the BMP280's, and no humidity.
        read.append("the room's temperature, the BMP280's made the room's, the SHT45 silent throughout")
    elif (temperature_replaced < windows or humidity_replaced < windows) and offset_c == 0:
        read.append("the SHT45's temperature and humidity")
    elif temperature_replaced < windows or humidity_replaced < windows:
        read.append(f"the room's temperature and humidity, the SHT45's plus {offset_c:g} °C")
    if sht45_windows and bmp280_windows > 0:
        # Both: the SHT45's words above, the BMP280's windows after them.
        read[-1] += f", {bmp280_windows_words(bmp280_windows, windows)}"
    text = f"{words}: from {' and '.join(read)}"
    parts = []
    for part, count in replaced.items():
        known = replacement_words(part, room_from, typed_from)
        what, instead = (part, "a sensor's") if known is None else known
        where = "in every window" if count == windows else f"in {count} of the {windows} windows"
        parts.append(f"{what} in place of {instead} {where}")
    if parts:
        text += f", but {'; '.join(parts)}"
    # A pressure's clause ends in a dash or a comma, which nothing then follows.
    return text.rstrip(" -,")


def bmp280_windows_words(bmp280_windows, windows):
    """**The windows whose room's temperature was the BMP280's**, in the report's words, where the
    SHT45 gave the others': "the temperature the BMP280's made the room's in 3 of the 14 windows,
    where the SHT45 was silent". Only the windows the BMP280 gave are counted: a window in which
    neither part gave one is a replacement, and said as one."""
    return (f"the temperature the BMP280's made the room's in {bmp280_windows} of the {windows} windows, where the "
            "SHT45 was silent")


def wake_cell(value, bound, places=2):
    """**A wake's pressure in a table**: [`shown_delta`]'s number, never -0.000, with "≥" before one
    at the SDP810's full scale, a bound, or "≤" before a negative one."""
    text = shown_delta(value, places)
    if not bound or value is None:
        return text
    return ("≥ " if value >= 0 else "≤ ") + text


def bound_delta_cell(delta, own_bound, base_bound, places):
    """**A delta whose sides may be bounds** ([`mark_full_scale`]): "≥" when the experiment's side
    alone is at least what it reads, "≤" when the base's alone is, "–" when both are, as nothing
    then bounds it."""
    if own_bound and base_bound:
        return "–"
    text = shown_delta(delta, places)
    if own_bound:
        return "≥ " + text
    if base_bound:
        return "≤ " + text
    return text


def ring_words(wake):
    """**Where the mouth samples the disc**, in the report's words ([`air.sampled_ring`]), for a
    propeller whose wake reads, with a diameter; None for any other."""
    diameter = wake["diameter_mm"]
    if diameter is None or wake["state"] != "reads":
        return None
    ring = wake["ring"]
    place = (f"The mouth, {wake['radius_mm']:g} mm from the motor's axis and {wake['height_mm']:g} mm above the base "
             f"({wake['place_from']})")
    if ring is None:
        return place + ", is not below the propeller's plane: it samples no slipstream, so no ring is given."
    words = (f"{place}, lies {ring['depth_mm']:.0f} mm below the propeller's plane, {ring['depth_share']:.2f} R for the "
             f"{diameter:g} mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to "
             f"{ring['contraction']:.3f} of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), "
             f"so the air at the mouth came through the disc at r = {ring['ring_mm']:.1f} mm, **r/R = "
             f"{ring['share']:.2f}**.")
    if ring["outside"]:
        words += (f" **The mouth is outside the slipstream**, whose edge is {ring['edge_mm']:.1f} mm from the axis "
                  "there: it reads the air beside the wake, not the wake.")
    elif ring["tip"]:
        words += f" That ring is past {stand.WAKE_TIP:g} R, where the tip vortices pass: the mouth reads them too."
    elif ring["core"]:
        words += " That ring is within the motor's and the hub's radius, whose wake the motor and its seat shade."
    return words


#: **What the wake cannot tell** (doc/analysis.md, "Thrust and efficiency", "Local loading"), as the
#: report says it once, under the first propeller's wake; a later one's links to it.
WAKE_CAUTIONS = ("**What the wake cannot tell.** The mouth reads one ring of the disc, at one place round it, not the "
                 "disc: the ratio says how that ring is loaded against the average, not how the rest of the disc is. "
                 "Swirl meets the mouth at about 10-30° (an estimate), and its own dynamic pressure adds tan² of that "
                 "angle to the reading, about 3 % at 10° and 33 % at 30°; the bare barb "
                 "reads within 1 % only within about ±20° of the flow, a coned sleeve within ±28° (Gracey; stand.md "
                 "recommends the sleeve); turbulence adds a few percent, which no dwell's mean removes; the motor and "
                 "its seat bend the wake's core, so the ring is an estimate from actuator-disc theory, not a "
                 "measurement; and the probe itself sounds in each wake. So the ratio's absolute value carries these "
                 "errors: propellers are set against each other at equal diameter, where the mouth samples the same "
                 "ring and meets them alike.")


def lifted_out_banner(experiment, wake):
    """**The banner for a propeller whose wake reads zero throughout** ([`wake_outcome`]'s "zero"),
    among the experiment's own at the top of its section: its probe lifted out; None for any other
    state, a baseline's or a dry run's."""
    if wake is None or wake["state"] != "zero" or experiment.kind == "baseline" or experiment.dry_run:
        return None
    loadings = [point["average_loading_pa"] for point in wake["points"] if point["average_loading_pa"] is not None]
    if loadings:
        thrust = f"though its thrust loads the disc up to {max(loadings):.1f} Pa on average"
    else:
        thrust = "though the propeller turned"
    return (f"> **The wake reads zero throughout:** within ±{air.WAKE_ZERO_PA:g} Pa of its zero line at every dwell, "
            f"{thrust}. The probe was lifted out of the wake, as for the quietest acoustic runs, its mouth capped "
            "(else its P- tube kinked or sealed, or its mouth out of the wake, as bring-up lists): there is no local "
            "loading to read.")


def none_words(wake):
    """**Why there is no wake's pressure** ([`wake_outcome`]'s "none")."""
    if not wake["sensor"]:
        return "No wake's pressure: config.json names no SDP810 (`wake_sensor`), so the probe was not read."
    return "No wake's pressure: no dwell has an SDP810 reading."


def correction_words(experiment, points):
    """**What the wake is and why the correction**, the wake's section's first paragraph: the
    SDP810's mean at the mouth, less its zero line, × 966 ÷ p; standard pressure named where the
    BMP280 gave none; the corrections the settled points took."""
    replaced = air_summary(experiment)
    windows = replaced["windows"]
    standard = replaced["sources"].get(air.STANDARD_PRESSURE_WORDS, 0)
    pressure = ""
    if windows and standard == windows:
        pressure = f", standard pressure, {air.STANDARD_PRESSURE_PA / 100.0:.2f} hPa, for want of the BMP280"
    elif standard:
        pressure = ", standard pressure where the BMP280 gave none"
    corrections = [point["correction"] for point in points if point["correction"] is not None]
    here = ""
    if corrections:
        here = f", here × {span_words(min(corrections), max(corrections), 4, '')}".rstrip()
    return ("The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less "
            "its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's "
            f"pressure p in hPa{pressure}: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads "
            f"p ÷ 966 of the true pressure (protocol.md, \"Analysis\"){here}.")


def ratio_words(experiment, wake):
    """**The average loading and the ratio**, the wake's section's paragraph for a propeller with a
    ratio ([`wake_outcome`]): what each is, how the diameter moves it, the least average loading a
    ratio is given at and the zeros behind it, the range across the points, the run's ratio and the
    sweeps' spread."""
    diameter = wake["diameter_mm"]
    words = ("The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the "
             "**ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the "
             f"average, below 1 less. Both rest on config.json's diameter, {diameter:g} mm: the average loading goes "
             "as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is "
             "worth measuring.")
    words += (f" A dwell is given a ratio only where its average loading is at least {air.RATIO_ZERO_TIMES:g} times "
              "each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: "
              f"the wake's, ±{air.WAKE_ZERO_PA:g} Pa, so {air.RATIO_LOADING_LEAST_PA:g} Pa at least")
    # The sweeps whose cell's zero moved more than the wake's zero allows, each named.
    moved = [entry for entry in wake["zeros"] if entry["least_pa"] > air.RATIO_LOADING_LEAST_PA]
    if moved:
        named = []
        for entry in moved:
            where = f"sweep {entry['sweep']}"
            if entry["attempt"] is not None and entry["attempt"] > 1:
                where += f", attempt {entry['attempt']}"
            flagged = ", its zero after flagged `zero_drift`" if entry["drift"] else ""
            named.append(f"{where}'s {entry['step_g']:.3f} g{flagged}, {entry['step_pa']:.2f} Pa at this diameter, so "
                         f"{entry['least_pa']:.2f} Pa")
        words += ("; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero "
                  f"line, straight between them, may have put anywhere: {joined_words(named)} (*The zeros*)")
    words += "."
    if wake["light"]:
        words += f" {wake['light']} dwell(s) lie under it and have no ratio."
    shown_points = [point for point in wake["points"] if point["local_loading_ratio"] is not None]
    measured = [point["local_loading_ratio"] for point in shown_points if not point["bound"]]
    bounds = len(shown_points) - len(measured)
    sweeps = wake["sweeps"]
    if not shown_points:
        return words + " No settled point reaches it: no ratio is given."
    left_out = f" ({bounds} bound point(s) left out, marked ≥)" if bounds else ""
    if measured:
        span = span_words(min(measured), max(measured), 2, "").rstrip()
        if " to " in span:
            words += f" Across the settled points the ratio runs {span}{left_out}"
        else:
            words += f" The ratio is {span} at every settled point{left_out}"
    else:
        words += " Every settled point with a ratio is a bound, marked ≥"
    if sweeps["ratio"] is not None:
        words += ("; the run's, the wakes summed over the average loadings summed"
                  + (" at the targets every sweep shares" if sweeps["shared"] else "")
                  + f", so that each point counts by its load, is **{sweeps['ratio']:.3f}**")
    if sweeps["spread_percent"] is not None:
        words += (f"; the sweeps' ratios lie {sweeps['spread_percent']:.1f} % apart, which bring-up expects within a few "
                  "percent")
    elif len(sweeps["sweeps"]) == 1:
        words += "; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent"
    return words + "."


def wake_comparison_markdown(experiment, outcome, base_experiment):
    """**The wake set against the base** ([`compare_with_base`]'s rows of `wake_corrected_pa` and
    `local_loading_ratio`): at equal thrust where both are propellers that turned, else at equal
    speed, as a baseline is compared, that table folded, as it is the wake again beside about 0 Pa;
    a point at the SDP810's full scale marked, either side; a table a point, or the reason none is
    given; "" without a base."""
    comparison = outcome.get("comparison")
    if base_experiment is None or comparison is None:
        return ""
    base = literal(base_experiment.id)
    if not comparison["compared"]:
        return f"**Against the base:** not compared, {literal(comparison['why'])}."
    axis = "thrust_g" if "thrust_g" in comparison["axes"] else "rpm"
    entries = {}
    for row in comparison["rows"]:
        if row["axis"] != axis or row["quantity"] not in WAKE_COMPARED:
            continue
        entries.setdefault(row["target_rpm"], {})[row["quantity"]] = row
    if not entries:
        return f"**Against the base:** no settled point with the wake's pressure to set against {base}'s."
    with_ratio = not comparison["baseline"]
    x_words = {"thrust_g": ("Thrust (g)", 2), "rpm": ("Speed (RPM)", 0)}[axis]
    rows = []
    any_bound = False
    for target, found in sorted(entries.items(), key=lambda item: next(iter(item[1].values()))["x"]):
        first = next(iter(found.values()))
        line = [shown(target), shown(first["x"], x_words[1])]
        for quantity, places in (("wake_corrected_pa", 2), ("local_loading_ratio", 3)):
            if quantity == "local_loading_ratio" and not with_ratio:
                continue
            entry = found.get(quantity)
            if entry is None:
                line += ["", "", ""]
            elif entry["note"] in (NO_BASE, BASE_TURNS_BACK):
                line += [shown_delta(entry["value"], places), "no base" if entry["note"] == NO_BASE else "turns back",
                         ""]
            else:
                own_bound = entry["note"] in (EXPERIMENT_AT_FULL_SCALE, BOTH_AT_FULL_SCALE)
                base_bound = entry["note"] in (BASE_AT_FULL_SCALE, BOTH_AT_FULL_SCALE)
                any_bound = any_bound or own_bound or base_bound
                # Each to its places, never -0.00: a baseline's wake is about 0 Pa.
                line += [wake_cell(entry["value"], own_bound, places), wake_cell(entry["base_value"], base_bound, places),
                         bound_delta_cell(entry["delta"], own_bound, base_bound, places)]
        rows.append(line)
    header = ["Target (RPM)", x_words[0], "Wake (Pa)", "Base (Pa)", "Δ wake (Pa)"]
    if with_ratio:
        header += ["Ratio", "Base ratio", "Δ ratio"]
    if axis == "thrust_g":
        words = (f"**Against the base at equal thrust.** {base}'s wake and loading ratio at each settled point's "
                 "thrust from the zero line, walked along its points in the order of their target speeds; \"no base\" "
                 "outside its range, \"turns back\" where two of its stretches hold the thrust, as comparisons.csv "
                 "notes them.")
        own = (outcome.get("wake") or {}).get("diameter_mm")
        theirs = propeller_diameter(base_experiment)
        if own is not None and theirs is not None and own != theirs:
            words += (f" **The two differ in diameter**, {own:g} and {theirs:g} mm: the mouth samples another ring "
                      "of each, so the ratios are not like for like.")
    else:
        words = (f"**Against the base at equal speed.** {base}'s wake at each settled point's measured speed, "
                 "interpolated; \"no base\" outside its range. A baseline is set against the speed alone: it makes "
                 "no thrust, and its wake, the motor's own, is the background the propeller's stands on.")
    if any_bound:
        words += (" A side at the SDP810's full scale is marked ≥, and the delta with it: at least what it reads where "
                  "the experiment's is the bound, at most where the base's is.")
    numeric = tuple(range(len(header)))
    if comparison["baseline"]:
        return "\n\n".join([words, folded_table_markdown("The wake against the base", header, rows, numeric=numeric)])
    return "\n\n".join([words, table_markdown("The wake against the base", header, rows, numeric=numeric)])


def wake_points_table(experiment, wake, folded):
    """**Each settled point's wake and air**, and with a ratio its average loading and ratio, in the
    wake's section ([`wake_points`]): the words and the table, folded for a baseline's or a pushing
    propeller's, where it is the background; a baseline's without the thrust, its cell's noise.
    Empty without a point."""
    points = wake["points"]
    if not points:
        return []
    with_thrust = experiment.kind != "baseline"
    across = any(point["sweeps"] >= 2 for point in points)
    rows = []
    for point in points:
        line = [shown(point["target_rpm"]), shown(point["rpm"], 0)]
        if with_thrust:
            line.append(shown_delta(point["thrust_g"], 2))
        line += [wake_cell(point["wake_zero_line_pa"], point["bound"], 3), shown(point["correction"], 4),
                 wake_cell(point["wake_corrected_pa"], point["bound"], 3), shown(point["wake_deviation_pa"], 3)]
        if across and point["wake_corrected_pa_low"] is not None:
            line.append(f"{wake_cell(point['wake_corrected_pa_low'], point['bound'], 2)} to "
                        f"{wake_cell(point['wake_corrected_pa_high'], point['bound'], 2)}")
        elif across:
            line.append("–")
        line += [shown(point["air_pressure_pa"] / 100.0 if point["air_pressure_pa"] is not None else None, 2),
                 shown(point["density_kg_m3"], 4)]
        if wake["loading"]:
            # A wake at full scale makes its ratio a bound too, marked as the wake is.
            line += [shown(point["average_loading_pa"], 3), wake_cell(point["local_loading_ratio"], point["bound"], 3)]
            if across and point["local_loading_ratio_low"] is not None:
                line.append(f"{wake_cell(point['local_loading_ratio_low'], point['bound'], 3)} to "
                            f"{wake_cell(point['local_loading_ratio_high'], point['bound'], 3)}")
                # A spread between two bounds says nothing: none is given.
                line.append("–" if point["bound"] else shown(point["local_loading_ratio_spread_percent"], 1))
            elif across:
                line += ["–", "–"]
        rows.append(line)
    header = ["Target (RPM)", "Speed (RPM)"] + (["Thrust (g)"] if with_thrust else [])
    header += ["Less zero (Pa)", "× 966 ÷ p", "Wake (Pa)", "Deviation as read (Pa)"]
    header += ["Across sweeps (Pa)"] if across else []
    header += ["Pressure (hPa)", "Density (kg/m³)"]
    if wake["loading"]:
        header += ["Average loading (Pa)", "Ratio"]
        header += ["Ratio across sweeps", "Spread (%)"] if across else []
    words = ("**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero "
             "line, the correction at the point's pressure, the wake corrected, and the standard deviation of "
             "telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the "
             "blades' passing averaged out by the lines"
             + ("; across the sweeps the least and the greatest of each sweep's mean" if across else "")
             + "; the room's pressure and the air's density.")
    if wake["loading"]:
        words += (" Then the average loading and the ratio, the point's wakes summed over its average loadings summed"
                  + (", and the ratio's spread across the sweeps in % of it." if across else "."))
    sources = sorted({point["density_from"] for point in points if point["density_from"] != air.MEASURED})
    if sources:
        words += " The air's inputs replaced: " + ", ".join(literal(source) for source in sources) + "."
    numeric = tuple(range(len(header)))
    if folded:
        return [words, folded_table_markdown("The wake at each settled point", header, rows, numeric=numeric)]
    return [words, table_markdown("The wake at each settled point", header, rows, numeric=numeric)]


def wake_charts(experiment, wake, base_experiment, compared, charts):
    """**The wake's charts in its section**, each a figure's Markdown: the wake against speed, for
    every state that reads; against thrust, a propeller's whose wake is a ring's; the ratio against
    thrust, with a ratio. Each dwell drawn, its legs and sweeps as the speed charts draw them; the
    base in grey where it was compared and has the quantity: against thrust only a propeller, and
    the ratio only at equal diameter, where its mouth samples the same ring."""
    propeller = experiment.kind != "baseline"
    ring_wake = propeller and wake["state"] == "reads"
    base = base_experiment if compared else None
    base_propeller = base is not None and base.kind != "baseline"
    theirs = propeller_diameter(base) if base_propeller else None
    same_ring = base_propeller and theirs is not None and theirs == wake["diameter_mm"]
    # Each chart's quantity along its x axis, its labels, title, caption and file word, whether the
    # base is drawn, and its reference line.
    specifications = [("rpm", "wake_corrected_pa", None, "Wake (Pa)", "The wake against speed",
                       "Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.",
                       "wake_against_speed", base is not None, None)]
    if ring_wake:
        specifications.append(("thrust_g", "wake_corrected_pa", "Thrust (g)", "Wake (Pa)", "The wake against thrust",
                               "Each dwell's wake against its thrust from the zero line.", "wake_against_thrust",
                               base_propeller, None))
    if wake["loading"]:
        specifications.append(("thrust_g", "local_loading_ratio", "Thrust (g)", "Local loading ÷ average loading",
                               "The local loading against thrust",
                               "Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its "
                               "thrust; the dotted line is the average, 1.", "local_loading_against_thrust", same_ring,
                               (1.0, "the average loading")))
    figures = []
    for axis, quantity, x_label, y_label, title, caption, what, with_base, reference in specifications:
        groups = chart_groups(experiment, quantity, base_experiment if with_base else None, x_quantity=axis)
        if not any(not group["base"] for group in groups):
            continue
        if any(group["base"] for group in groups):
            caption += f" The base, {literal(base_experiment.id)}, as a thin grey line without markers"
            caption += ", its wake the motor's own." if base_experiment.kind == "baseline" else "."
        elif base is not None and axis == "thrust_g" and base.kind == "baseline":
            caption += (" The base, a baseline, makes no thrust" + (" and has no ratio" if quantity != "wake_corrected_pa"
                                                                   else "")
                        + ", so it is not drawn here; it is in the chart against speed.")
        elif base_propeller and quantity == "local_loading_ratio" and theirs != wake["diameter_mm"]:
            size = f"{theirs:g} mm" if theirs is not None else "not given"
            caption += (f" The base, {literal(base.id)}, is not drawn: its diameter, {size}, is not this one's, "
                        f"{wake['diameter_mm']:g} mm, so its mouth samples another ring.")
        link = charts.add(experiment.id, what, chart_against_speed(groups, y_label, False, charts.format, reference,
                                                                   None, x_label))
        figures.append(figure_markdown(title, caption, link))
    return figures


def wake_markdown(experiment, outcome, base_experiment, charts, cautions_at=None):
    """**The wake's loading** (doc/analysis.md, "Thrust and efficiency", "Local loading"), in Markdown,
    headed "The wake's loading" where a ratio is worked out, else "The wake": what the wake is and
    why the correction; for a propeller whose wake reads, the ring the mouth samples and the average
    loading and ratio, or why none; the charts ([`wake_charts`]); each settled point's table
    ([`wake_points_table`]) and each sweep's ratio; the wake against the base; and what the wake
    cannot tell, said in full where `cautions_at` is None, else a link to the section that says it,
    (its id, its heading's anchor). A dry run, a baseline, a pushing propeller, a probe lifted out
    and an experiment without the wake's pressure get what they have."""
    wake = outcome.get("wake")
    if wake is None:
        return ""
    state = wake["state"]
    parts = ["### The wake's loading" if wake["loading"] else "### The wake"]
    if state == "dry":
        parts.append("Not drawn: a dry run turns nothing, so the wake is still air's.")
        return "\n\n".join(parts)
    if state == "none":
        parts.append(none_words(wake))
        return "\n\n".join(parts)
    baseline = experiment.kind == "baseline"
    lifted = state == "zero" and not baseline
    comparison = outcome.get("comparison") or {}
    compared = bool(comparison.get("compared")) and base_experiment is not None
    if lifted:
        # The banner at the top of the section says why; here the chart that shows it, flat.
        parts.append("The probe was lifted out of the wake, as the banner at the top of this experiment's section says: "
                     "its wake reads zero throughout, so there is no local loading to read, and its wake against speed "
                     "alone is drawn.")
        parts += wake_charts(experiment, wake, base_experiment, compared, charts)[:1]
        return "\n\n".join(parts)
    parts.append(correction_words(experiment, wake["points"]))
    if baseline:
        if state == "zero":
            parts.append(f"A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within "
                         f"±{air.WAKE_ZERO_PA:g} Pa of its zero line at every dwell, as it should -- the probe in place "
                         "and the probe lifted out read alike.")
        else:
            parts.append("A baseline's wake is the motor's own, no propeller turning: the background a propeller's wake "
                         "stands on.")
    elif state == "pushing":
        parts.append("**The propeller pushes**, its thrust below zero at its top speed, as one turned the wrong way for "
                     "its blades does (protocol.md, `pushing`): its slipstream leaves upward, away from the mouth, which "
                     "sits in its inflow below the disc, so the wake here is that inflow's, no ring's loading, and no "
                     "ratio is given.")
    else:
        parts.append("By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of "
                     "the disc its air came through.")
        parts.append(ring_words(wake) or "")
        if wake["loading"]:
            parts.append(ratio_words(experiment, wake))
        else:
            parts.append(f"No local loading: {wake['why_not']}.")
    if wake["bounds"]:
        parts.append(f"**{wake['bounds']} dwell(s) reached the SDP810's full scale**, ±{air.WAKE_FULL_SCALE_PA:g} Pa: "
                     "each such wake is a bound, at least what it reads, marked ≥ in the tables"
                     + (" and left out of the ratio's range, the run's ratio and the sweeps'" if wake["loading"] else "")
                     + ".")
    parts += wake_charts(experiment, wake, base_experiment, compared, charts)
    parts += wake_points_table(experiment, wake, folded=baseline or state == "pushing")
    sweeps = wake["sweeps"]
    if wake["loading"] and len(sweeps["sweeps"]) >= 2:
        sweep_rows = []
        for entry in sweeps["sweeps"]:
            sweep_rows.append([shown(entry["sweep"]), shown(entry["points"]), shown(entry["local_loading_ratio"], 3),
                               shown_delta(against_run_percent(entry, sweeps), 1)])
        parts.append("**Each sweep's ratio**, its wakes summed over its average loadings summed"
                     + (" at the targets every sweep has" if sweeps["shared"] else ", each over its own points")
                     + ", bounds left out, and its difference from the run's.")
        parts.append(table_markdown("Each sweep's loading ratio", ["Sweep", "Points", "Ratio", "Against the run (%)"],
                                    sweep_rows, numeric=(0, 1, 2, 3)))
    if not baseline and state != "pushing":
        parts.append(wake_comparison_markdown(experiment, outcome, base_experiment))
        if cautions_at is None:
            parts.append(WAKE_CAUTIONS)
        else:
            identifier, anchor = cautions_at
            parts.append(f"**What the wake cannot tell:** as under [{literal(identifier)}](#{anchor})'s wake.")
    return "\n\n".join(part for part in parts if part)


def says_wake_cautions(experiment, outcome):
    """**Whether an experiment's wake section says what the wake cannot tell** ([`wake_markdown`]):
    a propeller that turned, whose wake reads and does not push."""
    wake = outcome.get("wake")
    if wake is None or experiment.kind == "baseline" or experiment.dry_run:
        return False
    return wake["state"] == "reads"


#: **The room sensors' table's header** ([`room_sensors_markdown`]): each sensor's temperature, then
#: its humidity, each with its range and its number against the room's.
ROOM_SENSORS_HEADER = ("Sensor", "Temperature (°C)", "Its range (°C)", "Above the room's (°C)", "Humidity (%)",
                       "Its range (%)", "At the room's temperature (%)", "Windows")

#: **Where each room sensor stands, and its accuracy** (doc/pinmap.md, "The AHT20, the BMP280 and the
#: SHT45"), each part's typical accuracy in its datasheet -- Sensirion's SHT4x, Aosong's AHT20, Bosch's
#: BMP280 -- the words under both room sensors' tables begin with.
SENSORS_WHERE = ("Each reads the air where it stands: the BMP280 and the AHT20 share one module under the "
                 "display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm "
                 "each differently, so the three differ and none is the room's. Each part's own accuracy adds a "
                 "little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C "
                 "at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their "
                 "datasheets).")
#: **Why the room's sensors read apart, and how to read the table**, the words after it: where each
#: stands and its accuracy, then a relative humidity's temperature, and the offset found again.
ROOM_SENSORS_WHY = (f"{SENSORS_WHERE} A relative humidity belongs to its own part's temperature: the same air reads "
                    "higher where it is cooler, so the SHT45's and the AHT20's agree only once both are moved to one "
                    "temperature, as the last humidity column has them. A reference thermometer in the room set "
                    "against the SHT45's own gives the offset again (bring-up, \"The room's air\").")
#: **The same words under the table of each part made the room's** ([`corrected_sensors_markdown`]):
#: where each stands and its accuracy, then a humidity's temperature as the board moves each, and
#: how each offset is found again.
CORRECTED_WHY = (f"{SENSORS_WHERE} A relative humidity belongs to its own part's temperature: the board moves each "
                 "part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, "
                 "only where its offset brings its temperature to the room's. A reference thermometer in the room set "
                 "against each part's own gives each offset again, three subtractions from one reading (bring-up, "
                 "\"The room's air\").")


def room_sensors_markdown(found):
    """**Each room sensor beside the room's over the run** (doc/analysis.md, "The room's sensors"), at
    the head of the room's air ([`room_sensors_summary`]): a paragraph, the table and why the sensors
    differ ([`ROOM_SENSORS_WHY`]). The table: the room's temperature and humidity the experiments
    take, the SHT45's own, the BMP280's own temperature and the AHT20's, each the mean and the range
    of its windows' means, how far each temperature stands above the room's, each humidity moved to
    the room's temperature, and the windows with a reading; the words name the offset in use and
    every row of dashes. "" for a folder whose points.csv has no part's own columns, a firmware's
    before 0.4, or no window. **A folder with each part made the room's**, from firmware 0.5 on, has
    their table instead ([`corrected_sensors_markdown`]); one without is read as before."""
    if not found["recorded"] or not found["windows"]:
        return ""
    if found.get("corrected") is not None:
        return corrected_sensors_markdown(found["corrected"])
    offset_c = found["offset_c"]
    # The humidity moved only where an offset moved the temperature: with none, the two are the same.
    if offset_c == 0:
        offset_words = ("0 °C, none set (`calibration.room_temperature_offset_c` in config.json), so the room's is the "
                        "SHT45's own")
    else:
        offset_words = (f"{offset_c:g} °C (`calibration.room_temperature_offset_c` in config.json), its humidity "
                        "moved to that temperature")
    names = {"room": "Room (the SHT45's + offset)", "SHT45": "SHT45, its own", "BMP280": "BMP280, its own",
             "AHT20": "AHT20"}
    rows = []
    silent = []
    room_silent = False
    for sensor in found["sensors"]:
        temperature = sensor["temperature"]
        humidity = sensor["humidity"]
        # A part that gave nothing is named, each giving a temperature with every reading; the room's,
        # the SHT45's made the room's, is said on its own below.
        if temperature is None and sensor["sensor"] == "room":
            room_silent = True
        elif temperature is None:
            silent.append(f"the {sensor['sensor']}")
        row = [names.get(sensor["sensor"], sensor["sensor"])]
        # A dash where the sensor gave nothing, and for the BMP280's humidity, which it does not
        # measure; the range as the facts give one ([`span_words`]), with no unit, which the column
        # names; the number against the room's after each quantity's.
        for values, against, places in ((temperature, sensor["above_room_c"], 2),
                                        (humidity, sensor["humidity_at_room_percent"], 2)):
            if values is None:
                row += [shown(None), shown(None)]
            else:
                row += [shown(values["mean"], places), span_words(values["low"], values["high"], places, "").strip()]
            row.append(shown_delta(against, places) if against is not None else shown(None))
        row.append(str(temperature["windows"]) if temperature is not None else "0")
        rows.append(row)
    words = ("Each room sensor's own reading over the run beside the room's, which the experiments take: the SHT45's "
             f"plus the offset in use, {offset_words}. Each value is the mean, and the range, of its windows' means "
             "in points.csv, the parts' before any offset; above the room's, the mean over the windows that have both "
             "of the sensor's temperature less the room's; at the room's temperature, the mean over the same windows "
             "of the part's humidity moved to the room's temperature, its vapour pressure kept, as the board moves the "
             "SHT45's.")
    # Every row of dashes said, the room's with the rest: a run without the SHT45 has the room's from
    # elsewhere, which the window table's last column names.
    dashed = len(silent) + (1 if room_silent else 0)
    rows_words = "its row is" if dashed == 1 else "their rows are"
    if silent and room_silent:
        words += f" No reading at all from {joined_words(silent)}, and so none for the room's: {rows_words} dashes."
    elif silent:
        words += f" No reading at all from {joined_words(silent)}: {rows_words} dashes."
    elif room_silent:
        words += f" No room's temperature in any window: {rows_words} dashes."
    if room_silent:
        words += (" The air's density took config.json's temperature in its place, or an assumed one, and "
                  f"{air.ASSUMED_HUMIDITY_PERCENT:g} % humidity, as the window table's last column says.")
    table = table_markdown("The room's sensors", list(ROOM_SENSORS_HEADER), rows, numeric=(1, 3, 4, 6, 7))
    return "\n\n".join([words, table, ROOM_SENSORS_WHY])


#: **The table of each part made the room's** ([`corrected_sensors_markdown`]): its own temperature,
#: the offset config.json names, the two summed by the board and its range, that less the room's,
#: then its humidity made the room's and that less the room's, and the windows with it.
CORRECTED_HEADER = ("Sensor", "Its own (°C)", "Its offset (°C)", "Made the room's (°C)", "Its range (°C)",
                    "Above the room's (°C)", "Humidity made the room's (%)", "Above the room's (%)", "Windows")


def corrected_sensors_markdown(corrected):
    """**Each room sensor made the room's by the board, beside the room's** (doc/analysis.md, "The
    room's sensors"), for a folder from firmware 0.5 on ([`air.corrected_sensors`]): a paragraph, the
    table and why the sensors differ ([`CORRECTED_WHY`]). Each number is a mean of points.csv's own
    columns, as the board wrote them, beside the offset config.json names, "none set" for one it does
    not: nothing is added here. The room's row says which part gave its temperature, window by
    window, and how many; a part that gave nothing is named, its row dashes."""
    windows = corrected["windows"]
    room = corrected["room"]
    room_from = corrected["room_from"]
    rows = []
    # The room's row first: its temperature and humidity, the experiments' own, with no offset or
    # difference of its own.
    room_row = ["Room, as the experiments take it", shown(None), shown(None)]
    temperature = room["temperature"]
    if temperature is None:
        room_row += [shown(None), shown(None)]
    else:
        room_row += [shown(temperature["mean"], 2), span_words(temperature["low"], temperature["high"], 2, "").strip()]
    room_row.append(shown(None))
    room_row.append(shown(room["humidity"]["mean"], 2) if room["humidity"] is not None else shown(None))
    room_row.append(shown(None))
    room_row.append(str(room["temperature"]["windows"]) if room["temperature"] is not None else "0")
    rows.append(room_row)
    silent = []
    for sensor in corrected["sensors"]:
        made = sensor["room_temperature"]
        if made is None:
            silent.append(f"the {sensor['sensor']}")
        offset = sensor["offset_c"]
        row = [sensor["sensor"], shown(sensor["own_c"], 2), "none set" if offset is None else f"{offset:g}"]
        if made is None:
            row += [shown(None), shown(None)]
        else:
            row += [shown(made["mean"], 2), span_words(made["low"], made["high"], 2, "").strip()]
        row.append(shown_delta(sensor["above_room_c"], 2) if sensor["above_room_c"] is not None else shown(None))
        humidity = sensor["room_humidity"]
        row.append(shown(humidity["mean"], 2) if humidity is not None else shown(None))
        against = sensor["humidity_above_room_percent"]
        row.append(shown_delta(against, 2) if against is not None else shown(None))
        row.append(str(made["windows"]) if made is not None else "0")
        rows.append(row)
    words = ("Each room sensor's reading made the room's by the board over the run, beside the room's, which the "
             "experiments take: its own plus the offset config.json says it used -- "
             "`calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the "
             "BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its "
             "windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the "
             "part's made the room's less the room's, the mean over the windows that have both and whose room's "
             "temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees "
             "with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is "
             "still 0.")
    # Which part gave the room's temperature, by the windows' own columns, each count said only
    # where it is not 0.
    sources = []
    if room_from["SHT45"]:
        sources.append(f"the SHT45's in {room_from['SHT45']}")
    if room_from["BMP280"]:
        sources.append(f"the BMP280's in {room_from['BMP280']}, where the SHT45 gave nothing")
    window_words = "window" if windows == 1 else "windows"
    if sources:
        if corrected["room_none"]:
            sources.append(f"none in {corrected['room_none']}, where neither gave one")
        words += f" Of its {windows} {window_words}, the room's temperature was {joined_words(sources)}."
    else:
        # No part gave the room's temperature in any window: the table's Windows column counts them.
        words += " Neither the SHT45 nor the BMP280 gave the room's temperature in any window."
    if silent:
        rows_words = "its row is" if len(silent) == 1 else "their rows are"
        words += f" No reading at all from {joined_words(silent)}: {rows_words} dashes."
    table = table_markdown("The room's sensors", list(CORRECTED_HEADER), rows, numeric=(1, 3, 5, 6, 7, 8))
    return "\n\n".join([words, table, CORRECTED_WHY])


def room_air_markdown(experiment):
    """**The room's air in each window** ([`window_air`]), a table, under the room's noise: the
    pressure with the BMP280's offset, the temperature, the humidity and the density by CIPM-2007,
    and the inputs replaced where one was missing; "" without a window. At its head, each room
    sensor's own reading over the run beside the room's ([`room_sensors_markdown`]), from a folder
    whose points.csv has them."""
    rows = []
    for row in experiment.rows:
        if not row.has_window():
            continue
        pressure = row.derived.get("air_pressure_pa")
        rows.append([literal(row.label, in_table=True),
                     shown(pressure / 100.0 if isinstance(pressure, float) else None, 2),
                     shown(row.derived.get("air_temperature_c"), 2), shown(row.derived.get("air_humidity_percent"), 2),
                     shown(row.derived.get("density_kg_m3"), 4), row.derived.get("density_from") or ""])
    if not rows:
        return ""
    # The temperature and humidity are points.csv's room columns: the SHT45's, made the room's with
    # the offset where one is set, which the words then say, as the room sensors' table above them
    # shows the SHT45's own apart.
    offset_c = room_temperature_offset(experiment)
    # From firmware 0.5 on, the windows by the part that gave the room's temperature; None before.
    sources = room_temperature_sources(experiment)
    if sources is not None and sources["SHT45"] == 0 and sources["BMP280"] > 0:
        # The SHT45 silent throughout: the BMP280's reads alone, its temperature the room's.
        means_words = ("the means of the BMP280's reads inside it, its temperature made the room's as the SHT45 was "
                       "silent throughout")
    elif offset_c == 0:
        means_words = "the means of the BMP280's and the SHT45's reads inside it"
    else:
        means_words = (f"the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus "
                       f"{offset_c:g} °C, inside it")
    windows = len(rows)
    if sources is not None and sources["SHT45"] > 0 and sources["BMP280"] > 0:
        means_words += f", {bmp280_windows_words(sources['BMP280'], windows)}"
    # The temperature's stand-in: the SHT45's, and from firmware 0.5 on the BMP280's too.
    instead = "the SHT45's" if sources is None else "the SHT45's and the BMP280's"
    words = (f"Each window's air, {means_words}, the pressure with the "
             "BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density "
             "from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard "
             f"pressure for the BMP280's, config.json's temperature for {instead}, and "
             f"{air.ASSUMED_HUMIDITY_PERCENT:g} % humidity, as the last column says.")
    parts = ["### The room's air"]
    sensors = room_sensors_markdown(room_sensors_summary(experiment))
    if sensors:
        parts.append(sensors)
    parts += [words, table_markdown("The room's air", ["Window", "Pressure (hPa)", "Temperature (°C)", "Humidity (%)",
                                                       "Density (kg/m³)", "From"], rows, numeric=(1, 2, 3, 4))]
    return "\n\n".join(parts)


def experiment_markdown(experiment, outcome, summary, base_experiment, charts, heading=None, wake_cautions_at=None):
    """**One experiment's section**, in Markdown: its heading, its banners and its facts, its
    checks, its charts, drawn into `charts`, and its tables. `heading` is the experiment's
    ([`experiment_headings`]); without it, the experiment's as the report's only one.
    `wake_cautions_at`, (an id, its heading's anchor), names the section that says what the wake
    cannot tell, which this one links to; None says it here ([`wake_markdown`])."""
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
    # With no zero at the top's turn, a sweep whose zeros either side drifted apart.
    turn_zero = outcome.get("turn_zero") or {"top_turn_zero": top_turn_zero(experiment.config), "spread": []}
    if turn_zero["spread"]:
        parts.append(f"> **No zero at the turn:** {turn_drift_words(turn_zero['spread'])}. With no zero at the top's "
                     "turn that drift is spread over the whole sweep: the last zero before the down leg is the zero "
                     "before the up leg, and the zero line runs straight from one zero to the other under both legs. "
                     "A zero at the turn (`top_turn_zero` `yes`) would show in which leg it came.")
    # A propeller's probe lifted out of the wake, said with the other banners, not only in the wake's
    # own section further down.
    lifted = lifted_out_banner(experiment, outcome.get("wake"))
    if lifted:
        parts.append(lifted)
    sweep = experiment.config.get("sweep") if isinstance(experiment.config.get("sweep"), dict) else {}
    dwell = f"{sweep.get('dwell_s')} s" if sweep.get("dwell_s") is not None else None
    # Each fact config.json or the folder gives, literal; the zero at the turn in the analyzer's words.
    facts = [("Kind", literal(experiment.kind)), ("Name", literal(experiment.name)),
             ("Propeller", literal(experiment.propeller)), ("Diameter", diameter_words(experiment)),
             ("State", literal(experiment.state)),
             ("Firmware", literal(experiment.firmware)), ("Started", literal(experiment.config.get("started"))),
             ("Sweeps", literal(sweep.get("sweeps"))), ("Dwell", literal(dwell)),
             ("Zero at the top's turn", turn_zero_fact(turn_zero["top_turn_zero"])),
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
    # The watch's floor on thrust and the vibration's watch and ceiling, as the run had them, and
    # its stops in words, a reason the analyzer does not know as the board wrote it.
    facts.append(("Thrust's floor", vibration.thrust_floor_words(experiment.parameters, experiment.kind)))
    facts.append(("Vibration's watch and ceiling", vibration.settings_words(vibration.settings(experiment.config))))
    facts.append(("Stops", vibration.stops_words(experiment.config, literal)))
    # The room's temperature, said when the board added an offset to the SHT45's.
    facts.append(("Room's temperature", room_temperature_words(experiment)))
    # The room's noise: the floor from points.csv's silences, the listen from config.json's
    # room_noise; with neither, nothing is said of the room.
    facts.append(("Room's floor", floor_words(room)))
    # The air across the run: its density, and the pressure, temperature and humidity it came from.
    facts.append(("Air", air_words(air_summary(experiment), room_temperature_offset(experiment),
                                   room_temperature_sources(experiment), typed_temperature_from(experiment))))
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
    # Under the zero rule "auto", the zero the check found for itself.
    parts.append(zero_rule_words(outcome.get("zero_rule")))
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
    # The board's own health, after its files (tools/analyzer/health.py).
    parts.append(health.markdown(experiment.id, outcome.get("health"), charts, health_writers()))

    # The charts, under their heading even when there are none: the sentence saying so, and the
    # paragraphs after it, belong to them, not to the board's health above.
    drawn = experiment_charts(experiment, base_experiment, charts)
    parts.append("### Against speed")
    if drawn:
        for title, caption, link in drawn:
            parts.append(figure_markdown(title, caption, link))
    else:
        parts.append("No dwell with a speed: nothing to draw.")
    # The deltas against the base, under the charts that draw it in grey.
    parts.append(deltas_markdown(experiment, base_experiment))
    # Which is louder, at equal thrust, power and speed, the loudness against the loads, the sound
    # per frequency and every point's spectra (analysis.md, "Comparisons and verdicts" and
    # "Acoustics"), as analyze() found them; an outcome without them, whose bands failed, among the
    # problems, draws none.
    parts.append(comparison_markdown(experiment, outcome, base_experiment))
    if "points" in outcome:
        parts.append(loudness_markdown(experiment, outcome, base_experiment, charts))
        parts.append(sound_per_frequency_markdown(experiment, outcome, charts))
        parts.append(spectra_per_point_markdown(experiment, outcome, base_experiment, charts))
    # The acoustics, as analyze() found them; an outcome made without them, or one whose acoustics
    # failed, which is among the problems, draws neither.
    if "loudest_point" in outcome:
        parts.append(loudest_point_markdown(experiment, outcome["loudest_point"], charts))
    if "noise_map" in outcome:
        parts.append(noise_map_markdown(experiment, outcome["noise_map"], charts))
    # The wake's loading, thrust's other face, after the acoustics, so that the deltas and the
    # headlines that sum them up stay together; before the dwells' table, which gives each dwell's.
    parts.append(wake_markdown(experiment, outcome, base_experiment, charts, wake_cautions_at))

    # The dwells' table: the analyzer's values.
    positions = [position for position in POSITIONS
                 if any(chart_value(row, f"sound_{position}_dba", experiment) is not None for row in experiment.rows)]
    speed_header = "Speed, simulated (RPM)" if experiment.dry_run else "Speed (RPM)"
    header = ["Point", speed_header, "Thrust (g)", "Power (W)", "Less idle (W)", "Current (A)", "Supply (V)",
              "g/W less idle"]
    header += [f"{position} dB(A)" for position in positions]
    # The wake's column only where the wake was read and something turned ([`wake_outcome`]).
    with_wake = (outcome.get("wake") or {}).get("state") not in (None, "none", "dry")
    header += (["Wake (Pa)"] if with_wake else []) + ["ESC (°C)", "Flags", "Check"]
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
        # The wake corrected, a dwell's from the zero line; a silence's has no zero line to stand on.
        if with_wake:
            line.append(wake_cell(chart_value(row, "wake_corrected_pa", experiment), row.derived.get("wake_bound"), 3))
        line += [shown(chart_value(row, "esc_temperature_c", experiment), 1),
                 literal(", ".join(row.flags), in_table=True), check_cell(disagreeing.get(row.number))]
        rows.append(line)
    if rows:
        parts.append("### The dwells and the silences")
        parts.append("The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, "
                     "simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over "
                     "the other, where that power is above zero"
                     + ("; the wake from the zero line × 966 ÷ p, a dwell's alone." if with_wake else "."))
        parts.append(table_markdown("The dwells and the silences", header, rows,
                                    numeric=tuple(range(1, 8 + len(positions) + (2 if with_wake else 1)))))
    # The vibration against the run's ceiling and its watch (tools/analyzer/vibration.py).
    parts.append(vibration_markdown(experiment))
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
    parts.append(room_air_markdown(experiment))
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


def diameter_words(experiment):
    """**The propeller's diameter as the facts give it**, config.json's, which the wake's average
    loading, its ratio and r/R rest on ([`propeller_diameter`]); None for a baseline or without one."""
    if experiment.kind == "baseline":
        return None
    diameter = propeller_diameter(experiment)
    if diameter is None:
        return None
    return f"{diameter:g} mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)"


def turn_zero_fact(option):
    """**The report's fact for the zero at the top's turn** ([`top_turn_zero`]): the setup's choice,
    as config.json keeps it, not what the motor did -- a run ended in its silence, or a dry run,
    never turned at a top."""
    if option is True:
        return "yes: each sweep set to stop for a zero between its legs"
    if option is False:
        return "no: each sweep set to run from its top straight into its down leg, zeroed only before and after"
    return "unknown: config.json's sweep.top_turn_zero is neither yes nor no"


def turn_drift_words(spread):
    """**The sweeps whose zeros either side drifted apart**, with no zero at the turn
    ([`turn_zero_outcome`]): "the zeros either side are more than 0.1 g apart: sweep 1 by 1.680 g,
    sweep 2, attempt 2 by 0.150 g"."""
    parts = []
    for sweep in spread:
        where = f"sweep {sweep['sweep']}"
        if sweep["attempt"] is not None and sweep["attempt"] > 1:
            where += f", attempt {sweep['attempt']}"
        parts.append(f"{where} by {sweep['apart_g']:.3f} g")
    return f"the zeros either side are more than {ZERO_DRIFT_G:g} g apart: {', '.join(parts)}"


def zero_rule_words(chosen):
    """**Which zero the check held points.csv's thrust, idle draw and wake to**, in a paragraph of
    the experiment's own, under the zero rule "auto" ([`zero_rule_trial`]): what each rule found and
    which one the check took. Nothing for a rule given on the command line, which the footer names,
    or for a trial that failed, which the files' problems name."""
    if not chosen or chosen.get("option") != AUTO_ZERO_RULE or chosen.get("found") is None:
        return ""
    last, line = chosen["last"], chosen["line"]
    found = chosen["found"]
    opening = "**The zero:** points.csv's thrust, idle draw and wake"
    if found == "last":
        return (f"{opening} agree reckoned against the last zero before each window, as the board writes them; "
                f"against the zero line, {line['disagree']} of the {line['compared']} would disagree.")
    if found == "line":
        # This board wrote them from the zero line, so "as the board writes them" is not said of the last
        # zero here: that is the engine's decision D2, which this board's numbers do not follow.
        return (f"{opening} agree reckoned against the zero line, straight between the zeros either side, as this "
                f"board wrote them, and are held to it; against the last zero before each window, the engine's "
                f"decision D2, {last['disagree']} of the {last['compared']} would disagree.")
    if found == "both":
        return (f"{opening} agree reckoned either way, against the last zero before each window or the zero line "
                "between the zeros either side, and are held against the last zero, as the board writes them.")
    if found == "neither":
        return (f"{opening} agree under neither zero, and are held against the last zero before each window, as the "
                f"board writes them: {last['disagree']} of the {last['compared']} disagree there, and against the zero "
                f"line {line['disagree']} of the {line['compared']} would.")
    return (f"{opening}: none could be compared, so nothing tells the two zeros apart; held against the last zero "
            "before each window, as the board writes them.")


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


#: **A verdict of bring-up's in the report's table**: ✓ as expected, ✗ not, a dash for a number listed
#: and not judged.
VERDICT_MARKS = {bringup.AS_EXPECTED: "✓", bringup.NOT_AS_EXPECTED: "✗", bringup.NOT_JUDGED: "–"}
#: **The words bringup.csv's `position_or_axis` may hold of its own**: any other text is a file's
#: name, an input's, shown literally.
BRINGUP_PLACES = set(POSITIONS) | set(bringup.AXES) | {"", "x, y, z", "counter", "header", "the three"}
#: **The places a record's comb row names**, its microphones separated by commas.
BRINGUP_PLACE_LIST = re.compile(r"(top|plane|bottom)(, (top|plane|bottom))*")
#: **Each file's spectrum is folded** inside <details> past this many charts, as bring-up records forty
#: files and more.
LOOSE_CHARTS_SHOWN_MOST = 4


def measured_cell(entry, in_table=True):
    """**bringup.csv's measured value in the report**: a number to its row's decimals and its unit, a
    text as it is, literal, its `|` escaped in a table, a dash for none."""
    value = entry["measured"]
    if value is None:
        return "–"
    if isinstance(value, str):
        return literal(value, in_table=in_table)
    unit = entry["unit"]
    if entry["places"] is not None:
        shown_value = f"{value:,.{entry['places']}f}"
        # A value that rounds to nothing is 0, never -0.000.
        if shown_value.startswith("-") and float(shown_value.replace(",", "")) == 0.0:
            shown_value = shown_value[1:]
    else:
        shown_value = format_number(value)
    if value == 1 and unit in ("lines", "samples", "taps"):
        unit = unit[:-1]
    return f"{shown_value} {unit}" if unit else shown_value


def place_cell(text, in_table=True):
    """**bringup.csv's position or axis in the report**: its own words as they are, a file's name
    literal, its `|` escaped in a table."""
    if text in BRINGUP_PLACES or text.startswith("top less ") or BRINGUP_PLACE_LIST.fullmatch(text):
        return text
    return literal(text, in_table=in_table)


def bringup_checks_markdown(found, settings):
    """**Bring-up's checks** (doc/bringup.md), in Markdown: what the table holds, the table, a row a
    check -- its records, what was measured, what bring-up expects, ✓, ✗ or a dash, and the command
    that sets what bring-up leaves in config.json -- and the commands to type, once each."""
    rows = []
    commands = []
    failed = []
    for entry in found["rows"]:
        words = bringup.CHECK_WORDS.get(entry["check"], entry["check"])
        if entry["check"].startswith("room_"):
            words = f"record {settings.room_test}: {words}"
        expected = entry["expected"]
        if entry["note"]:
            expected += f" ({entry['note']})"
        to_set = literal(entry["to_set"], in_table=True) if entry["to_set"] else ""
        records = entry["record_ids"].replace(";", ", ")
        place = place_cell(entry["position_or_axis"])
        rows.append([words, records, place, measured_cell(entry), expected, VERDICT_MARKS[entry["verdict"]], to_set])
        if entry["to_set"] and entry["to_set"] not in commands:
            commands.append(entry["to_set"])
        if entry["verdict"] == bringup.NOT_AS_EXPECTED:
            # Outside a table, a file's name literal as a list item has it, its | as it is.
            listed = place_cell(entry["position_or_axis"], in_table=False)
            where = ", ".join(part for part in (f"record {records}" if records else "", listed) if part)
            failed.append(f"- {where}: {words}, {measured_cell(entry, in_table=False)} where bring-up expects "
                          f"{expected}.")
    counted = {verdict: sum(1 for entry in found["rows"] if entry["verdict"] == verdict) for verdict in VERDICT_MARKS}
    parts = ["### Bring-up's checks",
             f"The loose recordings by their record ids ({', '.join(str(identifier) for identifier in found['groups'])}"
             f"{'' if found['groups'] else 'none'}), each check of doc/bringup.md that reads them: what was measured, "
             f"what bring-up expects, and ✓ as expected, ✗ not, a dash for a number listed and not judged: "
             f"{counted[bringup.AS_EXPECTED]} ✓, {counted[bringup.NOT_AS_EXPECTED]} ✗ and "
             f"{counted[bringup.NOT_JUDGED]} not judged. bringup.csv holds the same rows."]
    if found["repeated"]:
        parts.append("A file of the same name came twice, and only the first is read by these checks: "
                     + ", ".join(literal(name) for name in found["repeated"]) + ".")
    if failed:
        parts.append("**Not as expected:**")
        parts.append("\n".join(failed))
    if commands:
        parts.append("**What to set**, on the console or as the device page's config.json panel sets a member, each "
                     "as bring-up leaves it, in the board's sign: the board takes a microphone's offset off its "
                     "levels. A `set` keeps its parameter after `save`.")
        parts.append("\n".join(f"- {literal(command)}" for command in commands))
    parts.append(table_markdown("Bring-up's checks", ["Check", "Records", "Position or axis", "Measured", "Expected",
                                                      "✓ or ✗", "What to set"], rows, numeric=(3,)))
    return "\n\n".join(parts)


def pole_count_markdown(found, groups, charts):
    """**The pole count** (doc/bringup.md), in Markdown: how the line is found, a row per record, the
    verdict ([`bringup.pole_count_verdict`]) and its chart ([`pole_count_chart`])."""
    verdict, words, to_set = bringup.pole_count_verdict(found)
    parts = ["### The pole count"]
    if not found["asked"]:
        parts.append(f"{VERDICT_MARKS[verdict]} Records {bringup.ids_words(found['present'])}, the pole count's, with "
                     f"no electrical RPM: {words}.")
        return "\n\n".join(parts)
    parts.append(f"From the records given with `--electrical-rpm`, each with the electrical RPM noted from the telemetry: "
                 f"the line f is the strongest of the fine spectra (Welch's method, 32,768-sample Hann windows, 1.46 Hz, "
                 f"each peak read between its bins) whose frequency scales from record to record as the electrical RPM "
                 f"does, within {bringup.POLE_AGREEMENT * 100:.0f} %, none of the motor's own electrical tones, whole "
                 f"multiples of the electrical RPM ÷ 60, which scale too; pole pairs = {found['blades']} blades × "
                 f"electrical RPM ÷ (60 f). Expect the same whole number at every throttle within 1 %, most likely 7, "
                 f"and no other line that moves with the throttle, within "
                 f"{bringup.POLE_ORDER_MARGIN_DB:.0f} dB of it, giving another: the shaft's once-a-turn tone gives "
                 f"the blades times the count. A loose recording cannot show the thrust's sign, which bring-up reads on "
                 f"the telemetry.")
    rows = []
    for entry in found["records"]:
        rows.append([str(entry["record_id"]), f"{entry['electrical_rpm']:,.0f}", shown(entry["frequency_hz"], 3),
                     shown(entry["level_db"], 1), entry["position"] or "–", shown(entry["pole_pairs"], 3),
                     "yes" if entry["scales"] else "no"])
    if rows:
        parts.append(table_markdown("The pole count", ["Record", "Electrical RPM", "Line (Hz)", "Level (dB SPL)",
                                                       "Microphone", "Pole pairs", "Scales with the others"], rows,
                                    numeric=(1, 2, 3, 5)))
    if found["missing"]:
        parts.append("No microphone's file among the inputs for record(s) "
                     + ", ".join(str(identifier) for identifier in found["missing"]) + ".")
    if found["silent"]:
        parts.append("No line in the files of record(s) " + ", ".join(str(identifier) for identifier in found["silent"])
                     + ".")
    if to_set:
        parts.append(f"✓ The recordings agree: {found['mean']:.3f} pole pairs, within {found['spread'] * 100:.2f} % of "
                     f"one another: {literal(to_set)}, then `save`; {words}.")
    else:
        parts.append(f"{VERDICT_MARKS[verdict]} Nothing to set: {words}.")
    if any(entry["frequency_hz"] is not None for entry in found["records"]):
        link = charts.add(None, "pole_count", pole_count_chart(found, groups, charts.format))
        parts.append(figure_markdown("The pole count", "Each record's fine spectrum at the microphone its line was "
                                     "found at, from 20 Hz to 2 kHz, the line dashed.", link))
    return "\n\n".join(parts)


def swap_test_markdown(tests, charts):
    """**The swap tests** (doc/bringup.md), in Markdown: how the offsets come, a row per swap and its
    chart ([`swap_test_chart`]); the commands are in Bring-up's checks, one a microphone."""
    parts = ["### The swap test",
             f"The silence, then the pink noise before and after top and plane are swapped, then before and after top "
             f"and bottom are swapped, each place keeping its bus: in each one-third-octave band from 100 Hz to 10 kHz "
             f"where all four levels stand {bringup.SWAP_ABOVE_SILENCE_DB:.0f} dB or more above the silence's, the "
             "modules' difference is half the change in the two places' level difference, −(D before − D after) ÷ 2, "
             "and the field's (D before + D after) ÷ 2, D the top's level less the other place's; each the mean over "
             "those bands. The offset is the modules' difference, the top's module 0 dB: the board takes it off that "
             f"microphone's levels. Bring-up accepts ±{bringup.OFFSET_REACH_DB:.0f} dB, and a repeat within "
             f"{bringup.SWAP_REPEAT_DB:.1f} dB; an offset beyond it is not set, and repeats are set to their mean."]
    for test in tests:
        rows = []
        for pair in test["pairs"]:
            used = len(pair["bands"])
            if pair["module_db"] is None:
                mark = literal(pair["why"] or "", in_table=True)
            else:
                mark = VERDICT_MARKS[bringup.judged(abs(pair["module_db"]) <= bringup.OFFSET_REACH_DB)]
            rows.append([pair["other"], ", ".join(str(identifier) for identifier in pair["records"]),
                         f"{used} of {len(pair['per_band'])}", shown(pair["module_db"], 2), shown(pair["field_db"], 2),
                         mark])
        parts.append(table_markdown("The swap test", ["Place", "Records", "Bands taken", "Offset (dB)",
                                                      "The field, top less it (dB)", "Within ±3 dB"], rows,
                                    numeric=(3, 4)))
        if any(pair["module_db"] is not None for pair in test["pairs"]):
            identifiers = ", ".join(str(identifier) for identifier in test["records"])
            link = charts.add(None, "swap_test", swap_test_chart(test, charts.format))
            parts.append(figure_markdown(f"The swap test of records {identifiers}",
                                         "Each band's modules' difference, the other place's module less the top's; a "
                                         "band left out open, the mean dashed, ±3 dB shaded.", link))
    return "\n\n".join(parts)


def tap_test_markdown(found, groups, settings, charts):
    """**The tap test** (doc/bringup.md), in Markdown: a row per record, its modes in its own axis and
    in the sound, its damping, the holder's sway, the stiffness, and a chart per record ([`tap_chart`])."""
    parts = ["### The tap test",
             f"Each tap a sample further from the file's median than {bringup.TAP_THRESHOLD:g} times the median "
             f"absolute deviation of its quietest {bringup.TAP_QUIET_BLOCK_S:g} s, at least {bringup.TAP_GAP_S:g} s "
             f"after the last and twice as far as any sample of the {bringup.TAP_RISE_S * 1000:.0f} ms that end "
             f"{bringup.TAP_RISE_GUARD_S * 1000:.0f} ms before it: in the vibration "
             f"file's own axis of the record, z for {settings.tap_test[0]}, y for {settings.tap_test[1]} and x for "
             f"{settings.tap_test[2]}, and in each microphone's file. After each tap, {bringup.TAP_WINDOW_S:g} s "
             f"zero-padded, the taps' powers averaged; the three strongest modes, each standing "
             f"{bringup.TAP_ABOVE_FLOOR_DB:g} dB above the median "
             f"within an octave either side and {bringup.TAP_ABOVE_BEFORE_DB:g} dB above the stretches before the taps, "
             f"where a steady line of the bench or the room stands as high. The damping ratio ζ from the ring-down of a "
             f"band ±{bringup.TAP_BAND_SHARE * 100:.0f} % about the strongest mode, σ the slope of its envelope's "
             f"logarithm from {bringup.TAP_FIT_FROM_DB:g} to {bringup.TAP_FIT_TO_DB:g} dB below its peak, "
             f"ζ = σ ÷ (2π f), within 10 % up to about {bringup.TAP_DAMPING_TRUE_MOST:g}. The holder's sway, in the "
             f"sound of the side's taps, is the strongest mode there from {bringup.ROCKING_LEAST_HZ:.0f} Hz that is none "
             f"of the vibration files'. The cell's stiffness k = (M + {bringup.CELL_MOVING_G:g} g) × (2π f)², M the "
             "moving mass given with `--moving-mass-g`, from the vertical mode."]
    rows = []
    for entry in found["records"]:
        modes = entry["modes"].get(entry["axis"], [])
        sound = []
        for position, value in entry["sound"].items():
            if value["modes"]:
                sound.append(f"{position} " + bringup.modes_words(value["modes"]))
        sway = f"{entry['sway'][0]:,.1f}" if entry.get("sway") else "–"
        rows.append([str(entry["record_id"]), entry["axis"], shown(entry["taps"]),
                     bringup.modes_words(modes) or "–", shown(entry["zeta"], 4), "; ".join(sound) or "–", sway])
    parts.append(table_markdown("The tap test", ["Record", "Axis", "Taps", "Modes in its axis (Hz)", "ζ",
                                                 "The sound's modes (Hz)", "The holder's sway (Hz)"], rows,
                                numeric=(2, 4, 6)))
    if found["stiffness_n_per_m"] is not None:
        parts.append(f"The cell's stiffness, from the vertical mode {found['records'][0]['mode_hz']:,.1f} Hz and "
                     f"{settings.moving_mass_g:g} g + {bringup.CELL_MOVING_G:g} g moving: "
                     f"{found['stiffness_n_per_m']:,.0f} N/m, so {found['deflection_um_per_g']:.3f} µm per gram of "
                     "thrust.")
    if found["modes_hz"]:
        command = "config set name=stand.modes_hz text=" + bringup.modes_text(found["modes_hz"])
        modes_rows = bringup.tap_rows(found, settings)
        if any(entry["to_set"] == command for entry in modes_rows):
            parts.append(f"The stand's modes to set, each record's strongest in its own axis and the holder's sway: "
                         f"{literal(command)}, and `stand.modes_date`, the day of the tap test.")
        else:
            parts.append(f"The stand's modes, each record's strongest in its own axis and the holder's sway, "
                         f"{bringup.modes_text(found['modes_hz'])} Hz: not to set while a check of the tap test is not "
                         "as expected.")
    for entry in found["records"]:
        record = groups.get(entry["record_id"], {}).get(bringup.VIBRATION)
        tap = record.get("tap") if record is not None else None
        channel = tap["channels"].get(entry["axis"]) if tap is not None else None
        if channel is None or channel["spectrum"] is None:
            continue
        link = charts.add(None, f"tap_{entry['record_id']}_{entry['axis']}",
                          tap_chart(entry["record_id"], entry["axis"], channel, charts.format))
        parts.append(figure_markdown(f"Record {entry['record_id']}, {entry['axis']}",
                                     "The spectrum after the taps, its modes dashed; each tap's ring-down at the "
                                     "strongest mode and the line fitted to it, dashed.", link))
    return "\n\n".join(parts)


def overlays_markdown(overlays, charts):
    """**Two recordings overlaid** (doc/bringup.md, records 34 and 35, and `--overlay`), in Markdown: a
    chart each ([`overlay_chart`]) and each band's difference, folded."""
    parts = ["### Recordings overlaid",
             "Two records' spectra at each microphone both have, and each one-third-octave band's difference, the "
             "second's less the first's, unweighted, as bands.csv gives the bands; the largest by its size in the "
             "second's colour. Records 34 and 35, the display's jumpers off and on, always, and any pair given with "
             "`--overlay`."]
    for found in overlays:
        first, second = found["records"]
        if found["missing"]:
            parts.append(f"Records {first} and {second}: record(s) "
                         + ", ".join(str(identifier) for identifier in found["missing"]) + " not among the inputs.")
        if not found["positions"]:
            continue
        link = charts.add(None, f"overlay_{first}_{second}", overlay_chart(found, charts.format))
        largest = "; ".join(f"{entry['position']} {entry['largest'][1]:+.1f} dB at "
                            f"{entry['largest'][0] if entry['largest'][0] == 'above 18 kHz' else entry['largest'][0] + ' Hz'}"
                            for entry in found["positions"] if entry["largest"] is not None)
        parts.append(figure_markdown(f"Records {first} and {second}", f"The largest difference: {largest}.", link))
        rows = []
        for band, nominal in enumerate(THIRD_OCTAVE_NOMINAL):
            cells = [nominal]
            for entry in found["positions"]:
                cells.append(shown_delta(float(entry["differences_db"][band]), 2)
                             if math.isfinite(entry["differences_db"][band]) else "–")
            rows.append(cells)
        rows.append(["above 18 kHz"] + [shown_delta(entry["above_18khz_db"], 2) if entry["above_18khz_db"] is not None
                                        else "–" for entry in found["positions"]])
        header = ["Band (Hz)"] + [f"{entry['position']} (dB)" for entry in found["positions"]]
        table = table_markdown(f"Records {first} and {second}", header, rows,
                               numeric=tuple(range(1, len(header))))
        summary = html.escape(f"Records {second} less {first}, each band: {len(rows)} rows")
        parts.append(f"<details>\n<summary>{summary}</summary>\n\n{table}\n\n</details>")
    return "\n\n".join(parts)


def peaks_markdown(analysis):
    """**The strongest peaks of each loose microphone file** (loose_peaks.csv), in Markdown, folded."""
    rows = []
    for record in analysis.recordings:
        found = record.get("fine")
        if found is None:
            continue
        for rank, peak in enumerate(found["peaks"], start=1):
            # The file as the table of loose recordings names it, its folder or ZIP too: two of one name
            # told apart.
            rows.append([literal(record.get("file"), in_table=True), shown(record.get("record_id")), str(rank),
                         f"{peak['frequency_hz']:,.2f}", f"{peak['level_db']:.1f}", f"{peak['above_floor_db']:.1f}"])
    if not rows:
        return ""
    table = table_markdown("The strongest peaks", ["File", "Record", "Rank", "Frequency (Hz)", "Level (dB SPL)",
                                                   "Above its floor (dB)"], rows, numeric=(1, 2, 3, 4, 5))
    parts = ["### The strongest peaks",
             f"Each microphone's file's {bringup.PEAKS_LISTED} strongest peaks from 20 Hz to 20 kHz in its fine "
             "spectrum (Welch's method, 32,768-sample Hann windows, 1.46 Hz), each standing 6 dB or more above the "
             "median of the bins within a sixth of an octave either side, and at least ten bins either side, none "
             "within 2 % of a louder one: its frequency and level read between the bins, by a parabola through the "
             "three bins' levels in dB."]
    if "<details>" in table or len(rows) <= bringup.PEAKS_LISTED:
        parts.append(table)
    else:
        summary = html.escape(f"The strongest peaks: {len(rows)} rows")
        parts.append(f"<details>\n<summary>{summary}</summary>\n\n{table}\n\n</details>")
    return "\n\n".join(parts)


def loose_markdown(analysis, charts):
    """**The loose recordings** (doc/analysis.md, "The analyzer"; doc/bringup.md), in Markdown: their
    levels, the vibration files, bring-up's checks, the pole count, the swap test, the tap test, the
    recordings overlaid, the strongest peaks and each file's spectrum, drawn into `charts`; nothing
    without one."""
    if not analysis.recordings:
        return ""
    parts = ["## Loose recordings",
             "Levels at the INMP441's nominal sensitivity, no position's offset taken off: a loose file names no "
             "calibration. A microphone's file begins where the board started its microphone's bus, and its first "
             "tenths of a second hold the microphone settling, not the room: its start is left out where it has not "
             f"settled, the blocks of {bringup.SETTLE_BLOCK_S * 1000:.0f} ms before the first two in a row whose power "
             f"above {bringup.LEVEL_HIGHPASS_HZ:g} Hz, about their own mean, "
             f"lies within {bringup.SETTLE_ABOVE_DB:g} dB of the median of the second half's blocks, at most half the "
             "file, the seconds left out in the table. Its levels, spectra and bands are of the rest; its unweighted "
             f"level and its peak are taken above {bringup.LEVEL_HIGHPASS_HZ:g} Hz, as the offset's slow return after "
             "the start lies below it, which no band and no A-weighted level counts either."]
    rows = []
    for record in analysis.recordings:
        rows.append([literal(record.get("file"), in_table=True), shown(record.get("record_id")),
                     shown(record.get("seconds"), 2), shown(record.get("start_left_out_s"), 2),
                     shown(record.get("rate_hz")), shown(record.get("bits")), shown(record.get("channels")),
                     shown(record.get("a_weighted_db"), 2), shown(record.get("unweighted_db"), 2),
                     shown(record.get("peak_dbfs"), 1), literal("; ".join(record.get("notes", [])), in_table=True)])
    parts.append(table_markdown("Loose recordings", ["File", "Record", "Seconds", "Start left out (s)", "Rate (Hz)",
                                                     "Bits", "Channels", "A-weighted (dB)", "Unweighted (dB)",
                                                     "Peak (dBFS)", "Notes"],
                                rows, numeric=(1, 2, 3, 4, 5, 6, 7, 8, 9)))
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
        parts.append("The vibration files, in the axes the board wrote them, the stand's: each axis's mean in g, "
                     "gravity's share, which says how the sensor lies, and its RMS less that mean in mg.")
        parts.append(table_markdown("The vibration files", ["File", "Rate (Hz)", "Lost", "Mean x (g)", "Mean y (g)",
                                                            "Mean z (g)", "RMS x (mg)", "RMS y (mg)", "RMS z (mg)"],
                                    vibration_rows, numeric=(1, 2, 3, 4, 5, 6, 7, 8)))
    # Each file's own charts drawn first, so that they keep the numbers they had before bring-up's checks
    # were drawn, and appear last.
    figures = []
    for record in analysis.recordings:
        # Each chart's title the file's name, a text from the input.
        if "spectrum" in record and len(record["spectrum"]["frequencies_hz"]):
            spectrum = record["spectrum"]
            content = spectrum_chart(spectrum["frequencies_hz"], spectrum["levels_db"], charts.format,
                                     "Level per band (dB SPL)")
            link = charts.add(None, "spectrum", content)
            caption = (f"Welch's method, 4,096-sample Hann windows overlapping by half: the level in each band of "
                       f"{record['rate_hz'] / 4096.0:.1f} Hz.")
            figures.append(figure_markdown(record.get("name"), caption, link, title_from_input=True))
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
                figures.append(figure_markdown(record.get("name"), caption, link, title_from_input=True))
    found = analysis.bringup
    settings = analysis.bringup_settings or bringup.Settings()
    if found is not None:
        groups, _ = bringup.grouped(analysis.recordings)
        parts.append(bringup_checks_markdown(found, settings))
        if found["pole_count"] is not None:
            parts.append(pole_count_markdown(found["pole_count"], groups, charts))
        if found["swap_tests"]:
            parts.append(swap_test_markdown(found["swap_tests"], charts))
        if found["tap_test"] is not None:
            parts.append(tap_test_markdown(found["tap_test"], groups, settings, charts))
        if found["overlays"]:
            parts.append(overlays_markdown(found["overlays"], charts))
    parts.append(peaks_markdown(analysis))
    if figures:
        parts.append("### Each file's spectrum")
        if len(figures) > LOOSE_CHARTS_SHOWN_MOST:
            summary = html.escape(f"Each file's spectrum: {len(figures)} charts")
            parts.append(f"<details>\n<summary>{summary}</summary>\n\n" + "\n\n".join(figures) + "\n\n</details>")
        else:
            parts += figures
    return "\n\n".join(part for part in parts if part)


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
        for summary, (_, anchor, _), (_, outcome) in zip(summaries, headings, analysis.experiments):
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
                         base_words(summary), short_headline(outcome)])
        parts.append("## Experiments")
        parts.append(table_markdown("Experiments", ["Experiment", "Kind", "Dry run", "State", "The board's numbers",
                                                    "Its results.json", "Files", "The room", "Base", "At equal thrust"],
                                    rows))
        # Every experiment with levels drawn together, after the table that lists them.
        parts.append(together_markdown(analysis, charts))
    # What the wake cannot tell, said once, in the first section that says it; each later one links
    # to it by its experiment's heading's anchor.
    cautions_at = None
    for (experiment, outcome), summary, heading in zip(analysis.experiments, summaries, headings):
        parts.append(experiment_markdown(experiment, outcome, summary, base_of(experiment, by_id), charts, heading,
                                         cautions_at))
        if cautions_at is None and says_wake_cautions(experiment, outcome):
            cautions_at = (experiment.id, heading[1])
    parts.append(loose_markdown(analysis, charts))
    zero_words = {"last": "against the last zero before each window (the engine's decision D2)",
                  "line": "against the zero line, straight between the zeros either side (`protocol.md`, Steps)",
                  AUTO_ZERO_RULE: "against the zero they agree with, as each experiment's section says: the last zero "
                                  "before each window (the engine's decision D2), as the board writes them, where both "
                                  "rules or neither agree, or the zero line, straight between the zeros either side"}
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
                 "against its base at equal speed, thrust and electrical power, its levels, one-third-octave bands, "
                 "level above 18 kHz and tones, with verdicts that join loudness and efficiency; it gives each "
                 "settled point's spectra, the loudest point's spectra and tones against the base's dwell at equal "
                 "speed and the noise across the run in 1/24-octave bands; it leaves out the 95 % intervals, the "
                 "orders and the synchronous average, the cepstrum, the targets (`--thrust`, `--power`), the Pareto "
                 "view, the backgrounds' corrections and the psychoacoustics of `doc/analysis.md`.")
    if analysis.recordings:
        # Said only with loose recordings, which bring-up's checks read: an experiment's report is as it was.
        parts.append("Loose recordings: grouped by the record id of their names, each microphone's unweighted level and "
                     "peak taken above 10 Hz and its start left out until its sound there settles, and judged as "
                     "`doc/bringup.md` asks -- the beacons' comb, the display's lines, the "
                     "vibration files, the pole count (`--electrical-rpm`), the swap test, the tap test and record 33 "
                     "-- each peak's frequency read between the fine spectrum's bins; what bring-up leaves in "
                     "config.json given as the command that sets it. It leaves out what a loose recording cannot show: "
                     "the thrust's sign at the pole count, the cell's deviation beside records 34 and 35, a file's "
                     "date for `stand.modes_date`, and the C-weighted level.")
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


def default_output_folder(paths):
    """**The output folder when --out is not given** (doc/analysis.md, "The analyzer"): the first
    input's name less a .zip or .wav extension, `_and_<n>_more` when there are other inputs, then
    `_analysis`, in the folder the analyzer runs in: `pack.zip` gives `pack_analysis`, and `card/
    pack.zip` gives `card_and_1_more_analysis`. Each run of characters a shell would need quoted --
    spaces, brackets, quotes and the like, all but letters, digits, `_`, `.` and `-` of any script --
    is one `_`, none at either end, so that the folder is typed as it is: `pack_of_2_experiments
    (1).zip`, a browser's second download, gives `pack_of_2_experiments_1_analysis`. So each pack
    keeps an analysis of its own; a line says when a run replaces an analysis of other experiments
    there ([`replaced_words`]). A name the system gives as `.` or `..`, or none, as a root's, is read
    from the folder's full path; with none still, `input`."""
    first = paths[0]
    name = os.path.basename(os.path.normpath(first))
    if name in ("", ".", ".."):
        name = os.path.basename(os.path.abspath(first))
    stem, extension = os.path.splitext(name)
    if extension.lower() in (".zip", ".wav") and stem:
        name = stem
    # One form of each accented letter (macOS writes a name's é as e and an accent, which \w alone
    # does not take), then \w, any script's letters and digits and `_`, kept with `.` and `-`.
    name = "_".join(part for part in re.split(r"[^\w.-]+", unicodedata.normalize("NFC", name)) if part)
    if not name:
        name = OUTPUT_FOLDER_FALLBACK
    if len(paths) > 1:
        name += f"_and_{len(paths) - 1}_more"
    return name + OUTPUT_FOLDER_ENDING


def analysed_names(document):
    """**What an analysis was of**, from its analysis.json's document: each experiment's id and each
    loose recording's file name, sorted; None when the document does not say."""
    if not isinstance(document, dict):
        return None
    experiments = document.get("experiments")
    recordings = document.get("loose_recordings")
    if not isinstance(experiments, list) or not isinstance(recordings, list):
        return None
    names = []
    for entry in experiments:
        summary = entry.get("summary") if isinstance(entry, dict) else None
        if not isinstance(summary, dict) or "experiment" not in summary:
            return None
        names.append(str(summary["experiment"]))
    for entry in recordings:
        if not isinstance(entry, dict) or "name" not in entry:
            return None
        names.append(str(entry["name"]))
    return sorted(names)


def earlier_analysis(out):
    """**What the analysis an output folder holds already was of** ([`analysed_names`]), read from
    its analysis.json before this run writes over it: None when the folder holds no analysis.json,
    an empty list when it cannot be read or does not say."""
    path = os.path.join(out, "analysis.json")
    if not os.path.isfile(path):
        return None
    try:
        with open(path, encoding="utf-8") as file:
            document = json.load(file)
    except (OSError, ValueError):
        return []
    return analysed_names(document) or []


def replaced_words(out, earlier, analysis):
    """**A line saying an output folder's earlier analysis was replaced**, when it was of other
    experiments or recordings, whatever the inputs were called: every pack of a base and a propeller
    is `pack_of_2_experiments.zip`, and the same pack may be typed `./pack.zip`. None when there was
    none, or it was of these very ones, as a run again is. It ends with how to keep each."""
    if earlier is None:
        return None
    names = sorted([experiment.id for experiment, _ in analysis.experiments]
                   + [str(record.get("name")) for record in analysis.recordings])
    if earlier == names:
        return None
    keep = "; to keep each analysis, give each run a folder of its own with --out"
    if not earlier:
        return f"{out} held an earlier analysis, now replaced by this one{keep}"
    # A handful named, the rest counted: a folder of a hundred loose recordings is not listed.
    shown = earlier if len(earlier) <= 4 else earlier[:3] + [f"{len(earlier) - 3} more"]
    return f"{out} held the analysis of {joined_words(shown)}, now replaced by this one{keep}"


def absent_base_words(experiment):
    """**An experiment whose base is not among the inputs, in plain words**, with what to do: tick the
    base with it on the experiments page, so that its pack holds both, or add the base's own pack
    or folder; with --base, name a base among the inputs. None when its base is there, or it has
    none."""
    if not experiment.base or experiment.base == experiment.id or experiment.base_experiment is not None:
        return None
    if experiment.base_source == "--base":
        return (f"{experiment.id}'s base {experiment.base} is not among the inputs: add its pack or folder, or give "
                "--base the id of an experiment among them")
    return (f"{experiment.id}'s base {experiment.base} is not among the inputs: tick it with {experiment.id} on the "
            "experiments page, or add its pack or folder")


def exit_words(status, analysis=None):
    """**The exit status in words** ([`EXIT_WORDS`]), the run's last line: for a 1, what made it, each
    named above and in the report -- the board's numbers disagreeing, results.json disagreeing, the
    folders' files' problems and the inputs' -- when `analysis` is given; for a 0 with no
    experiment, that no board's number was there to check ([`EXIT_WORDS_RECORDINGS_ALONE`])."""
    words = EXIT_WORDS[status]
    if status == EXIT_PASSED and analysis is not None and not analysis.experiments:
        return EXIT_WORDS_RECORDINGS_ALONE
    if status != EXIT_FAILED or analysis is None:
        return words
    details = []
    disagreeing = sum(1 for _, outcome in analysis.experiments if outcome.get("verdict") == "failed")
    if disagreeing:
        details.append(f"the board's numbers disagree in {disagreeing} experiment(s)")
    reports = sum(1 for _, outcome in analysis.experiments if (outcome.get("results") or {}).get("verdict") == "failed")
    if reports:
        details.append(f"results.json disagrees in {reports} experiment(s)")
    problems = sum(len(experiment.problems) for experiment, _ in analysis.experiments)
    if problems:
        details.append(f"{problems} problem(s) with the experiments' files")
    if analysis.problems:
        details.append(f"{len(analysis.problems)} problem(s) with the inputs")
    if details:
        words += ": " + joined_words(details) + ", each named above and in the report"
    return words


def open_in_browser(path):
    """**report.html opened in the system's browser** (--open), as a file's URL: whether a browser
    took it. A computer with no browser to start, as one reached over SSH, takes none, and the
    report's path printed above is then opened by hand."""
    try:
        return bool(webbrowser.open(pathlib.Path(path).absolute().as_uri()))
    except (webbrowser.Error, OSError, ValueError):
        return False


def option_reader(reader):
    """**An option's value read by one of bring-up's readers** ([`bringup.record_ids_words`] and the
    others), its ValueError's words said as argparse says a mistake, exit status 2."""

    def read(text):
        try:
            return reader(text)
        except ValueError as error:
            raise argparse.ArgumentTypeError(str(error)) from None

    return read


def positive_number(text):
    """**A number above 0**, as `--moving-mass-g` takes the moving mass in grams."""
    try:
        value = float(text)
    except ValueError:
        raise argparse.ArgumentTypeError(f"{text!r} is not a number") from None
    if not math.isfinite(value) or value <= 0:
        raise argparse.ArgumentTypeError(f"{text!r} is not a number above 0")
    return value


def blade_count(text):
    """**The propeller's blades**, a whole number from 1 to 8, as `--blades` takes it."""
    if not re.fullmatch(r"[0-9]+", text.strip()) or not 1 <= int(text) <= 8:
        raise argparse.ArgumentTypeError(f"{text!r} is not a number of blades, a whole number from 1 to 8")
    return int(text)


def bringup_words(found):
    """**Bring-up's checks on the terminal**: how many as expected, not and not judged, then each command to
    type, once each, a `set` with its `save`."""
    counted = {verdict: 0 for verdict in VERDICT_MARKS}
    commands = []
    for entry in found["rows"]:
        counted[entry["verdict"]] += 1
        if entry["to_set"] and entry["to_set"] not in commands:
            commands.append(entry["to_set"])
    lines = [f"bring-up's checks: {counted[bringup.AS_EXPECTED]} as expected, {counted[bringup.NOT_AS_EXPECTED]} not as "
             f"expected, {counted[bringup.NOT_JUDGED]} not judged, in the report and bringup.csv"]
    for command in commands:
        lines.append(f"  to set: {command}" + (", then save" if command.startswith("set ") else ""))
    return lines


class Parser(argparse.ArgumentParser):
    """**argparse's parser, its mistakes ending as every run does**: argparse's usage and message,
    then the exit status in words, the last line, and status 2."""

    def error(self, message):
        self.print_usage(sys.stderr)
        self.exit(EXIT_USAGE, f"{self.prog}: error: {message}\nexit status {EXIT_USAGE}: {EXIT_WORDS[EXIT_USAGE]}\n")


def main(arguments=None):
    # Before anything prints: argparse's own help and errors too.
    print_in_utf8()
    parser = Parser(
        description="Check, draw and keep propeller_prober experiments.",
        epilog="Exit status: 0 every check passed; 1 a disagreement, a file problem, an unreadable input or an "
               "output not written; "
               "2 a command-line mistake, or a Python without the analyzer's libraries; 3 nothing disagrees, but "
               "some numbers could not be checked; 4 nothing to analyze. The last line printed says it in words.")
    parser.add_argument("inputs", nargs="+", help="experiment folders, folders holding them, ZIP packs, WAV files")
    parser.add_argument("--base", help="the base, by id, for every experiment but itself; else each one's own")
    parser.add_argument("--zero-rule", choices=ZERO_RULE_CHOICES, default=AUTO_ZERO_RULE,
                        help="which zero points.csv's thrust, idle draw and wake are held against: auto, the default, "
                             "checks each experiment under both and takes the one its numbers agree with, last when "
                             "both or neither do; last, the last zero before each window, as the board writes them "
                             "(the engine's decision D2); line, the zero line between the zeros either side")
    parser.add_argument("--out",
                        help="the folder to write into (default: the first input's name and _analysis, in the folder "
                             "the analyzer runs in, as pack_analysis for pack.zip): report.md and report.html, the "
                             "charts in charts/, the CSV tables and analysis.json; never an input's folder, one inside "
                             "it or one holding it")
    parser.add_argument("--png", action="store_true",
                        help="write each chart as a PNG file, 150 dots an inch, for a viewer that cannot show SVG; "
                             "without it, each chart is an SVG file; either way in charts/, which report.md links")
    parser.add_argument("--open", action="store_true",
                        help="open report.html in the system's browser once it is written")
    parser.add_argument("--quiet", action="store_true", help="print nothing but errors")
    # Bring-up's loose recordings (doc/bringup.md): which records each check reads, bring-up's ids by
    # default, and what no file holds.
    loose = parser.add_argument_group("bring-up's loose recordings (doc/bringup.md), each record id from 1 to 65,535")
    loose.add_argument("--electrical-rpm", type=option_reader(bringup.electrical_rpm_words), metavar="ID=RPM,...",
                       action="append", default=[],
                       help="the pole count: each record's electrical RPM, noted from the telemetry, as "
                            "21=8400,22=11200,23=14000 (default records 21,22,23, which need it)")
    loose.add_argument("--blades", type=blade_count, default=bringup.DEFAULT_BLADES,
                       help=f"the pole count's propeller's blades (default {bringup.DEFAULT_BLADES})")
    loose.add_argument("--swap-test", action="append", metavar="S,A,B,C,D",
                       type=option_reader(lambda text: bringup.record_ids_words(text, 5)),
                       help="the swap test's records: the silence, before and after top and plane are swapped, before "
                            "and after top and bottom are swapped (default 36,37,38,39,40); given twice, the second "
                            "a repeat")
    loose.add_argument("--tap-test", type=option_reader(lambda text: bringup.record_ids_words(text, 3)),
                       metavar="TOP,ACROSS,ALONG", default=bringup.DEFAULT_TAP_TEST,
                       help="the tap test's records: the motor's top, its side across the cell, along it "
                            "(default 41,42,43)")
    loose.add_argument("--moving-mass-g", type=positive_number, metavar="GRAMS",
                       help="the motor assembly's mass on the cell, the parameter moving_mass_g as get moving_mass_g "
                            "gives it, for the cell's stiffness from the tap test")
    loose.add_argument("--room-test", type=option_reader(bringup.record_id_words), metavar="ID",
                       default=bringup.DEFAULT_ROOM_TEST,
                       help="the record of the room's level, the motor still (default 33)")
    loose.add_argument("--listen", type=option_reader(bringup.listen_words), metavar="top=DBA,plane=DBA,bottom=DBA",
                       action="append", default=[],
                       help="record 33 held to the room's level: listen's levels as ok listen gave them before the "
                            "swap test set the offsets, or after it each plus its config.json offset")
    loose.add_argument("--vibration-test", type=option_reader(bringup.record_ranges_words), metavar="IDS",
                       default=bringup.DEFAULT_VIBRATION_TEST,
                       help="the vibration sensor's records, held to the still stand's 3-5 mg RMS, ids or ranges "
                            "separated by commas (default 51-60)")
    loose.add_argument("--display-test", type=option_reader(lambda text: bringup.record_ids_words(text, 2)),
                       metavar="OFF,ON", default=bringup.DEFAULT_DISPLAY_TEST,
                       help="the display's records, its jumpers off then on, overlaid and held to no display line "
                            "(default 34,35)")
    loose.add_argument("--overlay", action="append", metavar="A,B", default=[],
                       type=option_reader(lambda text: bringup.record_ids_words(text, 2)),
                       help="two records' spectra overlaid and each band's difference; again for another pair")
    options = parser.parse_args(arguments)
    # A ~ the shell left as typed, inside quotes, is the home folder ([`home_expanded`]).
    options.inputs = [home_expanded(path) for path in options.inputs]
    out = options.out
    if out is None:
        out = default_output_folder(options.inputs)
    else:
        out = home_expanded(out)
    refusal = output_refusal(out, options.inputs)
    if refusal:
        if options.out is None:
            refusal += ": name another folder with --out"
        # argparse's own way out: the message, and exit status 2.
        parser.error(refusal)
    # An option given twice is merged; a record's RPM or a position's level given twice is a mistake.
    try:
        electrical_rpm = bringup.merged(options.electrical_rpm, "--electrical-rpm: record")
        listen = bringup.merged(options.listen, "--listen: position")
    except ValueError as error:
        parser.error(str(error))
    settings = bringup.Settings(overlays=options.overlay, display_test=options.display_test,
                                electrical_rpm=electrical_rpm, blades=options.blades,
                                swap_tests=options.swap_test or [bringup.DEFAULT_SWAP_TEST], tap_test=options.tap_test,
                                moving_mass_g=options.moving_mass_g, room_test=options.room_test, listen=listen,
                                vibration_test=options.vibration_test)
    analysis = analyze(options.inputs, base=options.base, zero_rule=options.zero_rule, settings=settings)
    if not analysis.experiments and not analysis.recordings:
        for problem in analysis.problems:
            print(problem, file=sys.stderr)
        print("nothing to analyze: no experiment and no WAV file in the inputs", file=sys.stderr)
        # An input that is there but could not be read is the input's fault, as a pack cut short is:
        # 1, as the epilog says, where an input holding nothing is 4.
        if analysis.unreadable:
            print(f"exit status {EXIT_FAILED}: {EXIT_WORDS[EXIT_FAILED]}: an input could not be read, as said above",
                  file=sys.stderr)
            return EXIT_FAILED
        print(f"exit status {EXIT_NOTHING}: {EXIT_WORDS[EXIT_NOTHING]}", file=sys.stderr)
        return EXIT_NOTHING
    chart_format = PNG if options.png else SVG
    # What the folder held before, read before it is written over.
    earlier = earlier_analysis(out)
    try:
        written, charts = write_outputs(analysis, out, chart_format)
    except OSError as error:
        # A file the folder holds that cannot be written: on Windows, one open in another program,
        # as a spreadsheet holds a CSV file. Said, not raised: the folder is then part this run's
        # and part an earlier one's.
        print(f"{out}: not all written, the folder part this run's and part an earlier one's: {error}; "
              f"a file open in another program, as a CSV file in a spreadsheet, cannot be written on Windows: close "
              f"it and run again", file=sys.stderr)
        print(f"exit status {EXIT_FAILED}: {EXIT_WORDS[EXIT_FAILED]}: the output folder is not all written",
              file=sys.stderr)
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
    status = EXIT_PASSED
    if failed:
        status = EXIT_FAILED
    elif partly:
        status = EXIT_PARTLY_CHECKED
    report = os.path.abspath(os.path.join(out, REPORT_HTML_FILE))
    opened = open_in_browser(report) if options.open else False
    if not options.quiet:
        for record in analysis.recordings:
            level = record.get("a_weighted_db")
            shown_level = f"{level:.2f} dB(A)" if level is not None else "no level"
            left_out = record.get("start_left_out_s")
            if left_out:
                shown_level += f", its first {left_out:.2f} s left out"
            print(f"{record.get('file')}: {shown_level}")
        if analysis.bringup is not None:
            for line in bringup_words(analysis.bringup):
                print(line)
        for problem in analysis.problems:
            print(problem)
        # Each experiment whose base is missing, with what to do: said where a student looks, as
        # the report alone would leave the deltas' absence unexplained until it is read.
        for experiment, _ in analysis.experiments:
            missing = absent_base_words(experiment)
            if missing is not None:
                print(missing, file=sys.stderr)
        replaced = replaced_words(out, earlier, analysis)
        if replaced is not None:
            print(replaced)
        print(f"wrote {', '.join(written)} into {out}, and {len(charts)} chart(s), "
              f"{chart_format.upper()}, into {os.path.join(out, CHARTS_FOLDER)}")
        if not options.open:
            print(f"the report, to open in a browser: {report}")
        elif opened:
            print(f"the report, opened in the browser: {report}")
        else:
            # As over SSH, or in WSL without a Linux browser: the system's own command, the path quoted.
            print(f"the report, not opened, as no browser starts from this terminal: {report}")
            system = platform.system()
            print(f"open it with: {open_command(system, system == 'Linux' and is_wsl(platform.release()), report)}")
        print(f"exit status {status}: {exit_words(status, analysis)}")
    return status


if __name__ == "__main__":
    sys.exit(main())
