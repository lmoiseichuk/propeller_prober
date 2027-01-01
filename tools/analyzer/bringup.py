# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**Bring-up's checks on loose recordings** (doc/bringup.md; doc/analysis.md, "The analyzer").

Bring-up records with `record id=<n>` into the card's manual/ folder, `<id>_<position>.wav` for each
microphone and `<id>_vibration.wav` for the vibration sensor, and reads its checks "from the
analyzer". This module holds those checks' numbers and their verdicts; tools/analyze.py reads the
files, draws the charts and writes the report and the tables, and hands each file's samples or
numbers in here. Nothing here reads a file, draws or prints, so that each rule is tested on its own
numbers, and nothing here imports the analyzer: it is the analyzer's own module.

Every loose file is grouped by the record id its name holds ([`record_of`]). Then:

- **a microphone's start** is left out until it settles ([`unsettled_start`]): the board starts a
  microphone's bus for each recording, and its first few tenths of a second hold the microphone
  settling, not the room; its unweighted level and peak are taken above 10 Hz, as the offset's slow
  return after that start lies below it ([`above_slow_return`]);
- **the fine spectrum** of each microphone's file, Welch's method with Hann windows of 32,768
  samples at 48 kHz (1.46 Hz), each peak's frequency and level read between its bins by a quadratic
  through the three bins' levels in dB ([`interpolated_peak`]); its ten strongest peaks
  ([`strongest_peaks`]), the comb of lines 9.77 Hz apart that the access point's beacons make
  ([`comb_lines`]) and the display's lines ([`display_lines`]);
- **the vibration sensor's files** judged against bring-up's ranges, in the axes the board wrote
  them, the stand's: never turned again ([`vibration_rows`]); a sample at the rail is one at either
  end as the file holds it, an experiment's dwell's and a loose file's alike ([`at_rail`]);
- **the pole count** from the blade-passing tone ([`pole_count`]);
- **the swap test**, the microphones' offsets in the board's sign ([`swap_test`]);
- **the tap test**, the stand's modes, their damping, the cell's stiffness and the holder's sway in
  the sound ([`tap_analysis`], [`tap_test`]);
- **record 33**, the room's level at each microphone ([`room_rows`]);
- **two recordings overlaid**, each band's difference ([`overlay`]).

[`checks`] puts them together: bringup.csv's rows, each a check with what was measured, what
bring-up expects and its verdict, and, where bring-up leaves a number in config.json, the command
that sets it, the member's real name in the board's own sign.
"""
import dataclasses
import math
import re

import numpy
from scipy import signal

# --- the record's name (doc/protocol.md, "Data files") ----------------------------------------------

#: **A loose recording's name**, as `record` writes it: `<id>_<position>.wav` for a microphone,
#: `<id>_vibration.wav` for the vibration sensor, the id a whole number from 1 to 65,535. The case of
#: its letters is not looked at, as a card read on Windows may show `31_TOP.WAV`.
RECORD_NAME = re.compile(r"([0-9]{1,5})_(top|plane|bottom|vibration)\.wav", re.IGNORECASE)
RECORD_ID_LARGEST = 65_535
#: The vibration sensor's file's word where a microphone's has its position.
VIBRATION = "vibration"
#: The microphones' places, in points.csv's order.
POSITIONS = ("top", "plane", "bottom")
#: The vibration sensor's axes, in the file's order: the stand's (protocol.md, "Vibration").
AXES = ("x", "y", "z")

# --- a microphone's start ---------------------------------------------------------------------------

#: **A microphone's start, left out until it settles.** The board starts a microphone's bus for each
#: `record`, and the microphone's output then settles from a large offset: on the stand's first six
#: 2 s files (2026-12-21), about 0.27 of full scale at first, falling by 20 dB in 0.2 s, then
#: returning slowly, some of it overshooting, over about 2 s. All of that lies below 10 Hz: above it,
#: each file's first 50 ms lie within 5 dB of the rest's median, and the files' A-weighted levels and
#: their bands from 20 Hz move by 0.5 dB and 1 dB at most, the scatter of two stretches of the same
#: noise, whether their first 0.3 s is left out or not; it is their unweighted level and their peak
#: that the offset holds, 20 to 30 dB above the sound's, which [`LEVEL_HIGHPASS_HZ`] takes away. A
#: start with sound of its own above 10 Hz, as a microphone's output jumping from its first zeros
#: would give, is left out: the file is cut in blocks of 50 ms, and each block's level is its power
#: above 10 Hz about its own mean, so that the slow return, which moves a block's mean and, where it
#: is steep, its swing too, is not counted; a block is settled within 6 dB of the median of the
#: blocks in the file's second half, and the start ends where two settled blocks come in a row: the
#: blocks before them are left out, at most half the file. On the six files it leaves out nothing.
#: A file that settled before it began, as an experiment's does, its buses running from its start,
#: loses nothing, so that its bands are the same as a window's.
SETTLE_BLOCK_S = 0.05
SETTLE_ABOVE_DB = 6.0
SETTLE_RUN = 2
SETTLE_MOST_SHARE = 0.5
#: **A loose microphone file's unweighted level and peak are taken above 10 Hz**: the offset's slow
#: return after the start, tenths of full scale below 5 Hz, swings on through the whole of a 2 s file
#: and would be its unweighted level and its peak, 20 to 30 dB above the sound's on the stand's six
#: files; no band and no A-weighted level counts it. Butterworth's of the second order, run forwards
#: and backwards over the whole file before its start is cut, below the lowest band's edge, 17.8 Hz,
#: where it takes 0.8 dB.
LEVEL_HIGHPASS_HZ = 10.0

# --- the fine spectrum and its peaks (doc/analysis.md, "Spectra") ------------------------------------

#: **The fine spectrum**: Welch's method, Hann windows of 32,768 samples at 48 kHz overlapping by
#: half, 1.46 Hz between bins; a file at another rate takes as many as span the same 0.68 s, a file
#: shorter than that one window of all of it.
FINE_SEGMENT = 32_768
FINE_RATE_HZ = 48_000
#: **A peak** is a local maximum of the fine spectrum standing at least this far above the floor
#: around it, the median of the bins within a sixth of an octave either side and at least ten bins
#: either side: the loudest point's rule (doc/analysis.md, "Acoustics").
PEAK_ABOVE_FLOOR_DB = 6.0
PEAK_FLOOR_OCTAVES = 1.0 / 6.0
PEAK_FLOOR_BANDS = 10
#: **A louder peak's reach**: 2 % of its frequency and at least a bin either side, within which a
#: weaker maximum is the same line again, as the loudest point's tones reach.
PEAK_REACH = 0.02
#: The peaks listed for each file, loudest first, from 20 Hz to 20 kHz.
PEAKS_LISTED = 10
PEAKS_LOWEST_HZ = 20.0
PEAKS_HIGHEST_HZ = 20_000.0
#: The lowest frequency a peak is looked for at all: below it is the removed mean, spread by the window.
SEARCH_LOWEST_HZ = 5.0

# --- the beacons' comb and the display's lines (doc/bringup.md, "The microphones") ------------------

#: **The access point's beacons**, every 102.4 ms, a comb of lines 1 ÷ 0.1024 s = 9.765625 Hz apart:
#: a line is a peak within ±0.3 Hz of a whole multiple k of it, k from 1 to 200 (to 1,953 Hz), and
#: five lines in a row, k to k + 4, make a comb. In a row: a room's own lines fall within ±0.3 Hz of
#: a multiple by chance, 6 % of them, and the stand's first 2 s files (2026-12-21) held 35 to 42
#: peaks below 1,953 Hz, two or three on the comb by chance and six in one, never two neighbours;
#: a beacon, a train of short pulses, lights every multiple over a wide band.
BEACON_PERIOD_S = 0.1024
COMB_SPACING_HZ = 1.0 / BEACON_PERIOD_S
COMB_REACH_HZ = 0.3
COMB_ORDERS = 200
COMB_LINES_LEAST = 5
#: **The display's lines**: its panel's frame rate, about 70 Hz, and its line rate, about 22.7 kHz,
#: the three strongest in each band. Their floor is the ten bins either side alone: near 22.7 kHz a
#: sixth of an octave reaches past the microphone's own filter's edge, from 22 kHz up, where the floor
#: falls by tens of dB, and every bump on that edge would stand above the median beyond it.
DISPLAY_BANDS_HZ = ((60.0, 80.0), (22_000.0, 23_400.0))
DISPLAY_LINES_LISTED = 3

# --- the vibration sensor (doc/bringup.md, "The vibration sensor") ----------------------------------

#: Each file's rate, from its header, within 1,700 to 1,975 Hz.
VIBRATION_RATE_HZ = (1_700.0, 1_975.0)
#: **The vibration sensor's records**, 51 to 60, the stand still and the card writing between them:
#: the only ones bring-up holds to the still stand's RMS. Every other record's RMS is listed, not
#: judged: the pole count's motor turns, the swap test's loudspeaker plays on the base, the tap
#: test's stand is tapped, and the microphones' records ask nothing of it.
DEFAULT_VIBRATION_TEST = tuple(range(51, 61))
#: **The still stand's shaking**, 3 to 5 mg RMS on each axis, more in z.
VIBRATION_RMS_MG = (3.0, 5.0)
#: **The shortest file whose RMS is judged**: a second; bring-up records 30 s.
VIBRATION_SHORTEST_S = 1.0
#: **The lines the bench shakes the stand with**, named in the RMS's note: each axis's three strongest
#: peaks of its spectrum standing 10 dB above the floor around them, from 5 Hz, each its RMS: the
#: noise's own bumps stand 6 to 8 dB.
VIBRATION_LINES_LISTED = 3
VIBRATION_LINE_ABOVE_DB = 10.0
#: **The peak near the vertical mode, if the bench shakes**: z's strongest line from half the lowest
#: vertical mode stand.md estimates to half as much again as its highest, listed for the tap test to
#: judge.
VERTICAL_SEARCH_SHARES = (0.5, 1.5)
#: **How the sensor lies**: each axis's mean, gravity's share, z within ±0.2 g of +1 g, x and y within
#: ±0.2 g of 0, in the axes the board wrote, the stand's (protocol.md, `stand.vibration_axes`).
GRAVITY_G = {"x": 0.0, "y": 0.0, "z": 1.0}
GRAVITY_REACH_G = 0.2
#: **A sample at full scale**, ±16 g: at or beyond this many counts either way, the int16's ends and
#: −32,767 too, as a file holds them ([`at_rail`]). In a tap, the tap too hard, its ring a bound.
FULL_SCALE_COUNTS = 32_767

# --- the pole count (doc/bringup.md, "The pole count") ----------------------------------------------

#: **The record ids**: the propeller at throttle 120, 160 and 200.
DEFAULT_POLE_TEST = (21, 22, 23)
#: A two-blade propeller, as bring-up mounts one, unless `--blades` says otherwise.
DEFAULT_BLADES = 2
#: **The recordings agree** when their pole pairs lie within 1 % of one another, and their mean
#: within 1 % of a whole number; a line moves with the throttle when its frequency scales as the
#: electrical speed does, within the same 1 %.
POLE_AGREEMENT = 0.01
#: **The motor's own electrical tones** lie at whole multiples m of the electrical frequency, the
#: electrical RPM ÷ 60, within 1 %: they scale with the throttle exactly as the blades' tone does, and
#: would give pole pairs = blades ÷ m, a whole number for m = 1 and 2 with two blades. They are never
#: taken for the blades'. A motor of no more pole pairs than the propeller has blades, its blades'
#: tone on one of its own electrical tones, cannot be counted so.
ELECTRICAL_ORDERS_MOST = 12
#: The strongest peaks of each file a line is looked for among.
POLE_CANDIDATES = 20
#: **The fewest records the line is told by**: it is the line that moves with the throttle, which one
#: recording cannot show.
POLE_RECORDS_LEAST = 2
#: **Where a disagreeing recording's line is looked for**: within 10 % of where the others put it,
#: as a speed typed 5 % wrong puts it 5 % off.
POLE_NEAR_SHARE = 0.10
#: **Another order of the tone** is another line that moves with the throttle in every record and
#: gives another whole number, as the shaft's once-a-turn tone gives the blades times the count. Within
#: 10 dB of the chosen line, record for record, it leaves nothing to set: which is the blades' only the
#: magnets counted through the bell decide. Weaker, it is named: a propeller's blades' tone stands well
#: above its slight imbalance's.
POLE_ORDER_MARGIN_DB = 10.0

# --- the swap test (doc/bringup.md, "The microphones") ----------------------------------------------

#: **The record ids**: the silence with the loudspeaker off, then the pink noise before and after
#: top and plane are swapped, then before and after top and bottom are swapped.
DEFAULT_SWAP_TEST = (36, 37, 38, 39, 40)
#: The one-third-octave bands the swap test reads, 100 Hz to 10 kHz, by their nominal frequencies ...
SWAP_LOWEST_NOMINAL = "100"
SWAP_HIGHEST_NOMINAL = "10000"
#: ... each only where all four levels it takes stand at least 20 dB above the silence's there.
SWAP_ABOVE_SILENCE_DB = 20.0
#: **An offset bring-up accepts**: within ±3 dB, the INMP441's own spread (readme.md, "What each
#: sensor resolves"); beyond it, a faulty module or a blocked port.
OFFSET_REACH_DB = 3.0
#: **A repeat agrees** within a few tenths of a dB: a second swap test's offsets within 0.5 dB of the
#: first's.
SWAP_REPEAT_DB = 0.5
#: The swaps' other places: the first swap trades top and plane, the second top and bottom.
SWAPPED = ("plane", "bottom")

# --- the tap test (doc/bringup.md, "The tap test"; doc/stand.md, "Checks") ---------------------------

#: **The record ids**: the motor's top tapped, then its side across the cell, then along it ...
DEFAULT_TAP_TEST = (41, 42, 43)
#: ... and the axis each shows its mode in: z, then y, then x.
TAP_AXES = ("z", "y", "x")
#: **A tap** is a sample further from the file's median than 10 times the median absolute deviation
#: of its quietest 0.1 s, at least 0.5 s after the last tap, and at least twice as far as any sample
#: of the 50 ms that end 25 ms before it: a rise, so that a mode still ringing half a second on is no
#: tap of its own, the 25 ms a quarter of a 10 Hz mode's period, which a tap's own ring takes to rise.
#: The quietest stretch, not the whole file, so that a mode ringing through the whole file, as a
#: damping ratio of 0.002 has it, does not raise the threshold past the taps.
TAP_THRESHOLD = 10.0
TAP_GAP_S = 0.5
TAP_QUIET_BLOCK_S = 0.1
TAP_RISE = 2.0
TAP_RISE_S = 0.05
TAP_RISE_GUARD_S = 0.025
#: **The spectrum after each tap**: the 0.5 s from the tap, its mean removed, its second half tapered
#: to 0 as Hann's window falls, zero-padded to eight times its length, so that the bins lie 0.25 Hz
#: apart; the taps' powers averaged.
TAP_WINDOW_S = 0.5
TAP_PADDING = 8
#: **A mode's floor** is the median within an octave either side: a damped mode is about 2ζf wide, and
#: a sixth of an octave's median would lie in its own skirt from ζ = 0.033 on. Its reach, within which
#: a weaker maximum is the same mode, at least three resolutions, 6 Hz: the window's own sidelobes
#: about a lightly damped mode lie 3 and 5 Hz from it.
TAP_FLOOR_OCTAVES = 1.0
TAP_REACH_RESOLUTIONS = 3
#: **A mode is a clear peak**, as bring-up asks: 10 dB above that floor, where the noise's own bumps
#: in four taps' averaged power stand 6 to 8 dB; a mode with a damping ratio of 0.1 stands 11 dB.
TAP_ABOVE_FLOOR_DB = 10.0
#: **A mode rings after the tap**: it stands at least 3 dB above the same frequency in the 0.5 s
#: before each tap, where the stretch before a tap holds no other tap's 0.5 s; a line as strong before
#: the taps as after them, the bench's or the room's, is no mode of the stand's.
TAP_ABOVE_BEFORE_DB = 3.0
#: The modes listed for each axis and microphone: the strongest three, as a tap rings several.
TAP_MODES_LISTED = 3
#: The highest frequency a mode is looked for at in the sound: 5 kHz, the highest stand.modes_hz takes.
TAP_SOUND_HIGHEST_HZ = 5_000.0
#: **A microphone's file is high-passed at 20 Hz before its taps are looked for**, forwards and
#: backwards, Butterworth's of the second order: the offset's slow return after the microphone's
#: start, tenths of full scale on the stand's first files, would stand ten deviations out as a tap.
#: No mode is looked for below 20 Hz.
TAP_SOUND_HIGHPASS_HZ = 20.0
#: **The damping**: the band ±10 % about the mode, Butterworth's of the second order, run forwards and
#: backwards; its envelope's decay fitted as a straight line in its logarithm from 3 dB below the
#: envelope's peak to 30 dB below it, σ its slope, and ζ = σ ÷ (2π f). The band's own ring adds to a
#: damped mode's, more the more damped: ζ reads within 5 % up to 0.03 and within 10 % up to about
#: 0.035 to 0.038, at 180, 420 and 610 Hz alike; 0.04 reads 0.044, 0.05 reads 0.061 and 0.1 reads
#: 0.11, which its row says above 0.035.
TAP_BAND_SHARE = 0.10
TAP_DAMPING_TRUE_MOST = 0.035
TAP_FIT_FROM_DB = 3.0
TAP_FIT_TO_DB = 30.0
#: Bring-up taps three or four times.
TAPS_LEAST = 3
#: **The cell's part that moves with the motor**, 1.4 g, as stand.md adds it to `moving_mass_g`.
CELL_MOVING_G = 1.4
#: The standard gravity: a gram of thrust is 9.80665 mN.
STANDARD_GRAVITY = 9.80665
#: **The vertical mode stand.md estimates**: 150-236 Hz bare, 141-222 Hz with a 100 mm propeller,
#: 95-149 Hz at the mass budget: far below, a loose screw, a softer cell or the glue joint.
VERTICAL_MODE_HZ = (95.0, 236.0)
#: **The motor rocking on the cell**, several hundred hertz: lower, the base not clamped firmly.
ROCKING_LEAST_HZ = 200.0
#: **The holder's sway, in the sound** of the side's taps (ids 42 and 43): stand.md estimates 803 and
#: 820 Hz across and along the cell, 702 and 717 Hz at the mass budget, which the vibration file, at
#: about 1,880 samples a second, barely holds. It is the strongest mode of the microphones' spectra
#: after the taps from 200 Hz to 5 kHz that is none of the vibration files' modes; far lower, below
#: 0.7 of 702 Hz, the base is not clamped firmly.
SWAY_ESTIMATE_HZ = (702.0, 820.0)
SWAY_FAR_SHARE = 0.7
#: The most modes `stand.modes_hz` holds, and its range in Hz (protocol.md, "config.json").
MODES_MOST = 8
MODES_RANGE_HZ = (1.0, 5_000.0)

# --- record 33 and the display (doc/bringup.md, "The microphones") ----------------------------------

#: The record of the room's level, the motor still and the ESC unarmed.
DEFAULT_ROOM_TEST = 33
#: The microphones' own noise, 33 dB(A) SPL (readme.md, "Sound").
MICROPHONE_NOISE_DBA = 33.0
#: **The room's level**, `listen`'s when it is given: the file's level within 3 dB of it, as the
#: analyzer takes 3 dB for a change of room; and the microphones within 3 dB of their mean.
ROOM_REACH_DB = 3.0
#: The display's records: its jumpers off, then on.
DEFAULT_DISPLAY_TEST = (34, 35)

# --- the verdicts --------------------------------------------------------------------------------

#: **bringup.csv's verdicts**: as bring-up expects, not as it expects, or a number listed and not
#: judged, as bring-up gives no range for it or a part of the check is missing.
AS_EXPECTED, NOT_AS_EXPECTED, NOT_JUDGED = "as expected", "not as expected", "not judged"
#: **bringup.csv's columns**.
COLUMNS = ("check", "record_ids", "position_or_axis", "measured", "unit", "expected", "verdict", "note", "to_set")
#: **Each check in words**, as the report's table names it, by bringup.csv's `check`.
CHECK_WORDS = {
    "comb": "the beacons' comb", "display_lines": "the display's lines", "overlay": "two recordings overlaid",
    "vibration_gaps": "vibration: the counter's gaps", "vibration_rate": "vibration: the rate",
    "vibration_mean": "vibration: the mean, how it lies", "vibration_rms": "vibration: the RMS, the stand still",
    "vibration_rms_most_in_z": "vibration: the most in z",
    "vibration_vertical_line": "vibration: z's line near the vertical mode", "pole_count_record": "pole count: one record",
    "pole_count": "pole count", "pole_count_check": "pole count: how it was confirmed",
    "swap_offset": "swap test: the offset", "swap_bands": "swap test: the bands", "swap_field": "swap test: the field",
    "swap_repeat": "swap test: the repeat", "tap_taps": "tap test: the taps", "tap_full_scale": "tap test: full scale",
    "tap_mode": "tap test: the mode", "tap_damping": "tap test: the damping", "tap_sway": "tap test: the holder's sway",
    "tap_stiffness": "tap test: the stiffness", "stand_modes": "tap test: the stand's modes",
    "stand_modes_date": "tap test: the modes' day", "room_level": "the room's level",
    "room_listen": "the room's level against listen's", "room_spread": "the room's level, the microphones alike",
}


@dataclasses.dataclass
class Settings:
    """**Which records each check reads, and what the files cannot say** (the command line's
    options): the overlays asked for, the display's pair overlaid too; each pole count record's
    electrical RPM and the blades; the swap tests, more than one a repeat; the tap test's three
    records and the moving mass; record 33's id and `listen`'s levels; the vibration sensor's
    records, held to the still stand's RMS."""

    overlays: list = dataclasses.field(default_factory=list)
    display_test: tuple = DEFAULT_DISPLAY_TEST
    electrical_rpm: dict = dataclasses.field(default_factory=dict)
    blades: int = DEFAULT_BLADES
    swap_tests: list = dataclasses.field(default_factory=lambda: [DEFAULT_SWAP_TEST])
    tap_test: tuple = DEFAULT_TAP_TEST
    moving_mass_g: float = None
    room_test: int = DEFAULT_ROOM_TEST
    listen: dict = dataclasses.field(default_factory=dict)
    vibration_test: tuple = DEFAULT_VIBRATION_TEST

    def tap_axis(self, record_id):
        """The axis a tap record shows its mode in, None for a record that is not one."""
        for identifier, axis in zip(self.tap_test, TAP_AXES):
            if identifier == record_id:
                return axis
        return None

    def pole_records(self):
        """**The pole count's records**: those given with `--electrical-rpm`, else bring-up's ids."""
        return tuple(sorted(self.electrical_rpm)) if self.electrical_rpm else DEFAULT_POLE_TEST

    def why_moving(self, record_id):
        """**Why a record's stand is not still**, in words, or None for one that may be: the pole
        count's motor turns, the swap test's loudspeaker plays on the base, the tap test's stand is
        tapped."""
        if record_id in self.pole_records():
            return "the pole count's motor turns"
        if any(record_id in test[1:] for test in self.swap_tests):
            return "the swap test's loudspeaker plays on the base"
        if record_id in self.tap_test:
            return "the tap test's stand is tapped"
        return None


# --- the command line's words ------------------------------------------------------------------------


def record_id_words(text):
    """**A record id typed on the command line**, a whole number from 1 to 65,535; a ValueError in
    words otherwise, which the command line says as a mistake."""
    text = text.strip()
    if not re.fullmatch(r"[0-9]+", text) or not 1 <= int(text) <= RECORD_ID_LARGEST:
        raise ValueError(f"{text!r} is not a record id, a whole number from 1 to {RECORD_ID_LARGEST:,}")
    return int(text)


def record_ids_words(text, count):
    """**`count` record ids separated by commas**, as `--swap-test 36,37,38,39,40` gives them."""
    parts = text.split(",")
    if len(parts) != count:
        raise ValueError(f"{text!r} holds {len(parts)} record id(s) where {count} are needed, separated by commas")
    identifiers = tuple(record_id_words(part) for part in parts)
    if len(set(identifiers)) != count:
        raise ValueError(f"{text!r} names a record twice")
    return identifiers


def electrical_rpm_words(text):
    """**`--electrical-rpm 21=8400,22=11200,23=14000`**: each record's electrical RPM, noted from the
    telemetry by hand, a number above 0."""
    found = {}
    for part in text.split(","):
        identifier, equals, value = part.partition("=")
        if not equals:
            raise ValueError(f"{part!r} is not <record id>=<electrical RPM>, as 21=8400")
        record_id = record_id_words(identifier)
        try:
            rpm = float(value)
        except ValueError:
            raise ValueError(f"{value!r} is not an electrical RPM") from None
        if not math.isfinite(rpm) or rpm <= 0:
            raise ValueError(f"{value!r} is not an electrical RPM above 0")
        if record_id in found:
            raise ValueError(f"record {record_id} is given twice")
        found[record_id] = rpm
    return found


def record_ranges_words(text):
    """**Record ids separated by commas, each a single id or a range**, as `--vibration-test 51-60`
    gives them: the ids in the order given, each once."""
    found = []
    for part in text.split(","):
        first, dash, last = part.strip().partition("-")
        lowest = record_id_words(first)
        highest = record_id_words(last) if dash else lowest
        if highest < lowest:
            raise ValueError(f"{part!r} is not a range of record ids, its first id the lower")
        for identifier in range(lowest, highest + 1):
            if identifier in found:
                raise ValueError(f"record {identifier} is given twice")
            found.append(identifier)
    return tuple(found)


def merged(parts, what):
    """**An option given more than once, merged** ({key: value} each time): a key given twice is a
    mistake, a ValueError in words, as a record's electrical RPM or a position's level typed twice
    leaves the analyzer no way to tell which is meant."""
    found = {}
    for part in parts:
        for key, value in part.items():
            if key in found:
                raise ValueError(f"{what} {key} is given twice")
            found[key] = value
    return found


def listen_words(text):
    """**`--listen top=45.1,plane=44.8,bottom=46.0`**: `listen`'s answer, each position's level in
    dB(A) as `ok listen` gives it, `-` or nothing for a position without one."""
    found = {}
    for part in text.split(","):
        position, equals, value = part.partition("=")
        position = position.strip().lower()
        if not equals or position not in POSITIONS:
            raise ValueError(f"{part!r} is not <position>=<dB(A)>, a position one of {', '.join(POSITIONS)}")
        value = value.strip()
        if value in ("", "-"):
            continue
        try:
            level = float(value)
        except ValueError:
            raise ValueError(f"{value!r} is not a level in dB(A)") from None
        if not math.isfinite(level):
            raise ValueError(f"{value!r} is not a level in dB(A)")
        found[position] = level
    return found


def record_of(name):
    """**A loose file's record id and position** from its name ([`RECORD_NAME`]): (the id, its
    position or "vibration"), or (None, None) for a name `record` does not write."""
    found = RECORD_NAME.fullmatch(name)
    if found is None:
        return None, None
    identifier = int(found.group(1))
    if not 1 <= identifier <= RECORD_ID_LARGEST:
        return None, None
    return identifier, found.group(2).lower()


# --- a microphone's start ---------------------------------------------------------------------------


def unsettled_start(counts, rate_hz, steady=None):
    """**How many samples of a microphone's file to leave out at its start** ([`SETTLE_BLOCK_S`]): the
    50 ms blocks before the first two in a row whose power above 10 Hz ([`above_slow_return`]), about
    their own mean, is within 6 dB of the median of the blocks in the file's second half, whole
    blocks, at most half the file; 0 for a file of fewer than four blocks or of one value throughout.
    `steady`, the file's samples above 10 Hz when the caller has them already."""
    block = max(1, int(round(rate_hz * SETTLE_BLOCK_S)))
    count = len(counts) // block
    if count < 4:
        return 0
    # Above 10 Hz, so that the offset's slow return, whose ramp across a block would count as its
    # swing, is left to the levels' own filter: the start is the microphone's fast settling alone.
    if steady is None:
        steady = above_slow_return(counts, rate_hz)
    values = steady if steady is not None else numpy.asarray(counts, dtype=numpy.float64)
    blocks = values[:count * block].reshape(count, block)
    # Each block's power about its own mean: its variance.
    powers = numpy.var(blocks, axis=1)
    reference = float(numpy.median(powers[count // 2:]))
    if not reference > 0.0:
        return 0
    limit = reference * 10.0 ** (SETTLE_ABOVE_DB / 10.0)
    most = int(count * SETTLE_MOST_SHARE)
    # The first block of SETTLE_RUN settled ones in a row: one quiet block amid the settling, as the
    # offset swings through its middle, does not end the start.
    run = 0
    for number in range(most + SETTLE_RUN):
        if number >= count:
            break
        if powers[number] > limit:
            run = 0
            continue
        run += 1
        if run == SETTLE_RUN:
            return min(number + 1 - SETTLE_RUN, most) * block
    return most * block


def above_slow_return(counts, rate_hz):
    """**A microphone's samples above 10 Hz** ([`LEVEL_HIGHPASS_HZ`]), for its unweighted level and its
    peak; None for a file too short to filter, fewer than 64 samples, whose levels stay as they are."""
    if len(counts) < 64 or not LEVEL_HIGHPASS_HZ < rate_hz / 2.0:
        return None
    sections = signal.butter(2, LEVEL_HIGHPASS_HZ, btype="highpass", fs=rate_hz, output="sos")
    return signal.sosfiltfilt(sections, numpy.asarray(counts, dtype=numpy.float64))


# --- the fine spectrum and its peaks ---------------------------------------------------------------


def fine_spectrum(counts, rate_hz, nominal_db):
    """**A microphone file's fine spectrum** ([`FINE_SEGMENT`]): the bins' frequencies, their levels in
    dB SPL at the nominal sensitivity (`nominal_db`, the level of one count² of mean square), a bin of
    zeros minus infinity, and the bins' spacing; None for fewer than 16 samples."""
    segment = max(16, int(round(FINE_SEGMENT * rate_hz / FINE_RATE_HZ)))
    segment = min(segment, len(counts))
    if segment < 16:
        return None
    frequencies, power = signal.welch(numpy.asarray(counts, dtype=numpy.float64), fs=rate_hz, window="hann",
                                      nperseg=segment, noverlap=segment // 2, scaling="spectrum")
    with numpy.errstate(divide="ignore"):
        levels = 10.0 * numpy.log10(power) + nominal_db
    return {"frequencies_hz": frequencies, "levels_db": levels, "band_hz": float(frequencies[1] - frequencies[0])}


def interpolated_peak(frequencies, levels, index, band_hz):
    """**A peak's frequency and level between its bins**: a parabola through the levels in dB of the
    bin and its two neighbours, its top the peak, a frequency between the bins. For a tone through Hann's
    window the frequency comes within 0.016 of a bin, 0.023 Hz at 1.46 Hz, and the level within
    0.33 dB, always high, most at half a bin, where the bin's own would be up to half a bin and 1.4 dB
    low. The bin's own where a neighbour is missing or of zeros, or the three do not bend down."""
    frequency_hz = float(frequencies[index])
    level = float(levels[index])
    if index < 1 or index + 1 >= len(levels):
        return frequency_hz, level
    before, after = float(levels[index - 1]), float(levels[index + 1])
    if not (math.isfinite(before) and math.isfinite(after) and math.isfinite(level)):
        return frequency_hz, level
    bend = before - 2.0 * level + after
    if not bend < 0.0:
        return frequency_hz, level
    # The parabola's top lies this many bins from the bin, within ±0.5 for a local maximum.
    shift = 0.5 * (before - after) / bend
    return frequency_hz + shift * band_hz, level - 0.25 * (before - after) * shift


def standing_peaks(spectrum, lowest_hz=SEARCH_LOWEST_HZ, highest_hz=math.inf, floor_band_hz=None,
                   octaves=PEAK_FLOOR_OCTAVES, above_db=PEAK_ABOVE_FLOOR_DB):
    """**Every peak standing out of a spectrum** ([`PEAK_ABOVE_FLOOR_DB`]): its local maxima from
    `lowest_hz` to `highest_hz` -- a bin above both its neighbours, scipy's `find_peaks` -- standing 6 dB
    (`above_db`) or more above the floor around them, the median of the bins within a sixth of an octave either
    side (`octaves`, 0 for the ten bins alone) and at least ten bins either side, `floor_band_hz`
    apart where the bins are closer than the resolution, as a zero-padded spectrum's are. Each peak:
    its interpolated frequency and level ([`interpolated_peak`]), how far it stands above its floor,
    and its bin; in frequency order."""
    frequencies = spectrum["frequencies_hz"]
    levels = spectrum["levels_db"]
    band_hz = spectrum["band_hz"]
    finite = levels[numpy.isfinite(levels)]
    if len(finite) == 0:
        return []
    # A bin of zeros, minus infinity, given a finite number below the quietest bin, as the loudest
    # point's rule does, so that the median and find_peaks take it.
    searched = numpy.where(numpy.isfinite(levels), levels, float(numpy.min(finite)) - 1.0)
    reach_hz = PEAK_FLOOR_BANDS * (floor_band_hz or band_hz)
    candidates, _ = signal.find_peaks(searched)
    found = []
    for index in candidates:
        frequency_hz = float(frequencies[index])
        if frequency_hz < lowest_hz or frequency_hz > highest_hz or not math.isfinite(levels[index]):
            continue
        lowest = min(frequency_hz * 2.0 ** -octaves, frequency_hz - reach_hz)
        highest = max(frequency_hz * 2.0 ** octaves, frequency_hz + reach_hz)
        first = int(numpy.searchsorted(frequencies, lowest, side="left"))
        end = int(numpy.searchsorted(frequencies, highest, side="right"))
        floor = float(numpy.median(searched[first:end]))
        above = float(levels[index]) - floor
        if above < above_db:
            continue
        peak_hz, peak_db = interpolated_peak(frequencies, levels, index, band_hz)
        found.append({"frequency_hz": peak_hz, "level_db": peak_db, "above_floor_db": peak_db - floor,
                      "bin": int(index)})
    return found


def reach_hz(frequency_hz, band_hz):
    """**A louder peak's reach** ([`PEAK_REACH`]): 2 % of its frequency, and at least a bin."""
    return max(PEAK_REACH * frequency_hz, band_hz)


def strongest_peaks(peaks, band_hz, most=PEAKS_LISTED, lowest_hz=PEAKS_LOWEST_HZ, highest_hz=PEAKS_HIGHEST_HZ):
    """**The strongest peaks**, loudest first, from `lowest_hz` to `highest_hz`: none within a louder
    one's reach ([`reach_hz`]), as a line spread over a few bins is one line; at most `most`."""
    ordered = [peak for peak in peaks if lowest_hz <= peak["frequency_hz"] <= highest_hz]
    # Python's sort is stable: equal levels stay in frequency order.
    ordered.sort(key=lambda peak: peak["level_db"], reverse=True)
    kept = []
    for peak in ordered:
        if len(kept) == most:
            break
        if any(abs(peak["frequency_hz"] - other["frequency_hz"]) <= reach_hz(other["frequency_hz"], band_hz)
               for other in kept):
            continue
        kept.append(peak)
    return kept


def comb_lines(peaks):
    """**The beacons' comb** ([`COMB_SPACING_HZ`]): for each multiple k from 1 to 200, the strongest
    standing peak within ±0.3 Hz of k × 9.765625 Hz. Returns {"lines": [(k, Hz, dB)], "run": the most
    multiples in a row with a line, "comb": whether five or more are}."""
    lines = []
    run = 0
    longest = 0
    for order in range(1, COMB_ORDERS + 1):
        expected_hz = order * COMB_SPACING_HZ
        near = [peak for peak in peaks if abs(peak["frequency_hz"] - expected_hz) <= COMB_REACH_HZ]
        if near:
            best = max(near, key=lambda peak: peak["level_db"])
            lines.append((order, best["frequency_hz"], best["level_db"]))
            run += 1
            longest = max(longest, run)
        else:
            run = 0
    return {"lines": lines, "run": longest, "comb": longest >= COMB_LINES_LEAST}


def display_lines(spectrum):
    """**The display's lines** ([`DISPLAY_BANDS_HZ`]): in each of its bands, the three strongest peaks
    standing 6 dB above the ten bins either side, each (Hz, dB), in frequency order."""
    found = []
    for lowest, highest in DISPLAY_BANDS_HZ:
        peaks = standing_peaks(spectrum, lowest, highest, octaves=0.0)
        for peak in strongest_peaks(peaks, spectrum["band_hz"], DISPLAY_LINES_LISTED, lowest, highest):
            found.append((peak["frequency_hz"], peak["level_db"]))
    return sorted(found)


def new_display_lines(off_spectrum, on):
    """**The display's lines a record with its jumpers on has and the one with them off has not**: a
    line of `on` standing 6 dB or more above the strongest bin of `off_spectrum`, the jumpers off
    record's fine spectrum, within its reach ([`reach_hz`], 2 % and a bin): held to that record's
    spectrum, not to the lines listed in it, as a room's line a little above its floor in both may be
    listed in one and not in the other."""
    frequencies = off_spectrum["frequencies_hz"]
    levels = off_spectrum["levels_db"]
    found = []
    for frequency_hz, level in on:
        reach = reach_hz(frequency_hz, off_spectrum["band_hz"])
        first = int(numpy.searchsorted(frequencies, frequency_hz - reach, side="left"))
        end = int(numpy.searchsorted(frequencies, frequency_hz + reach, side="right"))
        there = levels[first:end]
        there = there[numpy.isfinite(there)]
        if len(there) == 0 or level - float(numpy.max(there)) >= PEAK_ABOVE_FLOOR_DB:
            found.append((frequency_hz, level))
    return found


def sound_file(counts, rate_hz, nominal_db):
    """**A microphone file's fine spectrum and what it shows**, its start already left out: the
    spectrum ([`fine_spectrum`]), every standing peak, the ten strongest, the comb and the display's
    lines; None where the file is too short for a spectrum."""
    spectrum = fine_spectrum(counts, rate_hz, nominal_db)
    if spectrum is None:
        return None
    peaks = standing_peaks(spectrum)
    return {"spectrum": spectrum, "standing": peaks, "peaks": strongest_peaks(peaks, spectrum["band_hz"]),
            "comb": comb_lines(peaks), "display": display_lines(spectrum)}


# --- the vibration sensor's rail ---------------------------------------------------------------------


def at_rail(values):
    """**Which of a vibration file's samples sit at the sensor's rail**, ±16 g, where the chip clipped
    them ([`FULL_SCALE_COUNTS`]): an array of counts, one axis's or several, tested element by element,
    True at −32,768, −32,767 and 32,767. A dwell's file and a loose one alike.

    **The ends as the file holds them**: the board writes every vibration file in the stand's axes,
    turning round an axis that `stand.vibration_axes` marks `-` (crates/experiment/src/axes.rs): the
    chip's 32,767 there becomes −32,767, and its −32,768, which would not fit, 32,767. So −32,767 is
    the rail too, and the test counts every sample the board's own `vibration_full_scale` test, on
    the chip's axes, takes for one at the rail, whichever way round the axis is. On an axis the
    chip's own way round, −32,767 is one count, half a mg, inside the rail, and counted with it: a
    sample that close to full scale the chip all but clipped."""
    values = numpy.asarray(values)
    # The two ends one comparison each, joined by `|`, numpy's element-wise or of two boolean
    # arrays; never `abs`, which turns an int16's −32,768 into itself.
    return (values <= -FULL_SCALE_COUNTS) | (values >= FULL_SCALE_COUNTS)


# --- the tap test, file by file ----------------------------------------------------------------------


def without_offset(values, rate_hz):
    """**A microphone's samples without the offset's slow return** ([`TAP_SOUND_HIGHPASS_HZ`]); a file too
    short to filter, fewer than 64 samples, as it is."""
    values = numpy.asarray(values, dtype=numpy.float64)
    if len(values) < 64:
        return values
    sections = signal.butter(2, TAP_SOUND_HIGHPASS_HZ, btype="highpass", fs=rate_hz, output="sos")
    return signal.sosfiltfilt(sections, values)


def find_taps(values, rate_hz):
    """**The taps in a channel** ([`TAP_THRESHOLD`]): each sample further from the channel's median
    than 10 times the median absolute deviation of its quietest 0.1 s, at least 0.5 s after the last
    tap and twice as far as any of the 50 ms that end 25 ms before it; their sample numbers. None in a
    channel of one value."""
    values = numpy.asarray(values, dtype=numpy.float64)
    if len(values) == 0:
        return []
    away = numpy.abs(values - float(numpy.median(values)))
    block = max(1, int(round(TAP_QUIET_BLOCK_S * rate_hz)))
    count = len(values) // block
    if count >= 1:
        deviations = numpy.median(away[:count * block].reshape(count, block), axis=1)
        # The quietest stretch that moves at all: a stretch of one value, as a file's start may
        # hold, says nothing of the noise.
        moving = deviations[deviations > 0.0]
        deviation = float(numpy.min(moving)) if len(moving) else 0.0
    else:
        deviation = float(numpy.median(away))
    if not deviation > 0.0:
        return []
    beyond = numpy.flatnonzero(away > TAP_THRESHOLD * deviation)
    gap = int(round(TAP_GAP_S * rate_hz))
    rise = max(1, int(round(TAP_RISE_S * rate_hz)))
    guard = max(1, int(round(TAP_RISE_GUARD_S * rate_hz)))
    taps = []
    for index in beyond.tolist():
        if taps and index - taps[-1] < gap:
            continue
        before = away[max(0, index - guard - rise):max(0, index - guard)]
        if len(before) and away[index] < TAP_RISE * float(numpy.max(before)):
            continue
        taps.append(index)
    return taps


def tap_spectrum(values, rate_hz, taps):
    """**The spectrum after the taps** ([`TAP_WINDOW_S`]): each tap's 0.5 s, its mean removed and
    zero-padded to eight times its length, its power; the taps' powers averaged, a tap whose 0.5 s
    the file does not hold whole left out. As a spectrum ([`standing_peaks`] takes it), its levels in
    dB of the channel's units squared, its resolution 2 Hz; beside it the same of the 0.5 s before
    each tap that holds no other tap's 0.5 s ([`TAP_ABOVE_BEFORE_DB`]), None without one. None without
    a whole tap."""
    length = int(round(TAP_WINDOW_S * rate_hz))
    values = numpy.asarray(values, dtype=numpy.float64)
    whole = [tap for tap in taps if tap + length <= len(values)]
    if not whole or length < 16:
        return None
    size = TAP_PADDING * length
    # The window's end tapered, its second half the falling half of Hann's: a ring that has not died
    # by the window's end, as a lightly damped mode's, then spreads no sidelobes 3, 5 and 7 Hz about
    # it, which would stand out as modes of their own; its start, the tap's, is kept whole.
    taper = numpy.ones(length)
    tail = length - length // 2
    taper[length // 2:] = numpy.hanning(2 * tail + 1)[tail + 1:]

    def power_of(start):
        piece = values[start:start + length]
        return numpy.abs(numpy.fft.rfft((piece - numpy.mean(piece)) * taper, n=size)) ** 2

    total = None
    for tap in whole:
        power = power_of(tap)
        total = power if total is None else total + power
    power = total / len(whole)
    before = None
    starts = []
    for number, tap in enumerate(taps):
        start = tap - length
        if start < 0 or (number > 0 and start < taps[number - 1] + length):
            continue
        starts.append(start)
    if starts:
        before = sum(power_of(start) for start in starts) / len(starts)
    frequencies = numpy.fft.rfftfreq(size, d=1.0 / rate_hz)
    with numpy.errstate(divide="ignore"):
        levels = 10.0 * numpy.log10(power)
        before_levels = 10.0 * numpy.log10(before) if before is not None else None
    return {"frequencies_hz": frequencies, "levels_db": levels, "band_hz": float(frequencies[1] - frequencies[0]),
            "resolution_hz": 1.0 / TAP_WINDOW_S, "taps": len(whole), "before_db": before_levels}


def ringing_peaks(spectrum, lowest_hz, highest_hz):
    """**The peaks that ring after the taps**: the spectrum's peaks from `lowest_hz` to `highest_hz`
    standing 10 dB above their floor ([`TAP_ABOVE_FLOOR_DB`]), the median an octave either side
    ([`TAP_FLOOR_OCTAVES`]) and its ten bins counted at the resolution, each 3 dB or more above the
    strongest bin within its reach in the stretches before the taps, when there are any
    ([`TAP_ABOVE_BEFORE_DB`])."""
    peaks = standing_peaks(spectrum, lowest_hz, highest_hz, floor_band_hz=spectrum["resolution_hz"],
                           octaves=TAP_FLOOR_OCTAVES, above_db=TAP_ABOVE_FLOOR_DB)
    before = spectrum.get("before_db")
    if before is None:
        return peaks
    frequencies = spectrum["frequencies_hz"]
    kept = []
    for peak in peaks:
        reach = spectrum["resolution_hz"]
        first = int(numpy.searchsorted(frequencies, peak["frequency_hz"] - reach, side="left"))
        end = int(numpy.searchsorted(frequencies, peak["frequency_hz"] + reach, side="right"))
        there = before[first:end]
        there = there[numpy.isfinite(there)]
        if len(there) and peak["level_db"] - float(numpy.max(there)) < TAP_ABOVE_BEFORE_DB:
            continue
        kept.append(peak)
    return kept


def tap_modes(spectrum, highest_hz, lowest_hz=PEAKS_LOWEST_HZ, most=TAP_MODES_LISTED):
    """**The modes after the taps**: the strongest three peaks that ring ([`ringing_peaks`]) from
    20 Hz to `highest_hz`, none within three resolutions or 2 % of a stronger one, loudest first."""
    peaks = ringing_peaks(spectrum, lowest_hz, highest_hz)
    return strongest_peaks(peaks, TAP_REACH_RESOLUTIONS * spectrum["resolution_hz"], most, lowest_hz, highest_hz)


def ring_down(values, rate_hz, taps, mode_hz):
    """**A mode's damping from its ring-down** ([`TAP_BAND_SHARE`]): the channel through a band ±10 %
    about the mode, its envelope after each tap and a straight line fitted to the envelope's
    logarithm from 3 dB to 30 dB below its peak, its slope −σ. Returns {"sigma_per_s": the taps'
    mean σ, "zeta": σ ÷ (2π f), "taps": [each tap's σ], "envelopes": [(seconds, dB below the peak,
    the fit's dB)]}, or None where the band reaches the Nyquist frequency or no tap rings long enough."""
    nyquist_hz = rate_hz / 2.0
    lowest, highest = mode_hz * (1.0 - TAP_BAND_SHARE), mode_hz * (1.0 + TAP_BAND_SHARE)
    if highest >= nyquist_hz or lowest <= 0.0:
        return None
    sections = signal.butter(2, [lowest, highest], btype="bandpass", fs=rate_hz, output="sos")
    values = numpy.asarray(values, dtype=numpy.float64)
    passed = signal.sosfiltfilt(sections, values - numpy.mean(values))
    envelope = numpy.abs(signal.hilbert(passed))
    length = int(round(TAP_WINDOW_S * rate_hz))
    sigmas = []
    envelopes = []
    for tap in taps:
        piece = envelope[tap:tap + length]
        if len(piece) < 8:
            continue
        top = int(numpy.argmax(piece))
        with numpy.errstate(divide="ignore"):
            below = 20.0 * numpy.log10(piece / piece[top])
        # From the first sample after the peak 3 dB down to the first 30 dB down, or the window's end.
        after = numpy.arange(len(piece)) > top
        starts = numpy.flatnonzero(after & (below <= -TAP_FIT_FROM_DB))
        if len(starts) == 0:
            continue
        start = int(starts[0])
        ends = numpy.flatnonzero(after & (numpy.arange(len(piece)) > start) & (below <= -TAP_FIT_TO_DB))
        end = int(ends[0]) if len(ends) else len(piece)
        if end - start < 5:
            continue
        times = numpy.arange(start, end) / rate_hz
        slope, intercept = numpy.polyfit(times, numpy.log(piece[start:end]), 1)
        sigma = -float(slope)
        sigmas.append(sigma)
        seconds = numpy.arange(len(piece)) / rate_hz
        fitted = 20.0 / math.log(10.0) * (intercept + slope * seconds) - 20.0 * math.log10(piece[top])
        envelopes.append((seconds, below, fitted, start, end))
    if not sigmas:
        return None
    sigma = float(numpy.mean(sigmas))
    return {"sigma_per_s": sigma, "zeta": sigma / (2.0 * math.pi * mode_hz), "taps": sigmas, "envelopes": envelopes}


def tap_analysis(channels, rate_hz, tap_channel, highest_hz, damped=True):
    """**One tap-test file** ([`find_taps`]): the taps found in `tap_channel`, and for each channel,
    by name, the spectrum after them and its three strongest modes up to `highest_hz`; for the tap
    channel, each mode's damping too ([`ring_down`]), unless `damped` is False, as for a
    microphone's file, whose ring-down bring-up does not read."""
    taps = find_taps(channels[tap_channel], rate_hz)
    found = {"taps": taps, "tap_seconds": [tap / rate_hz for tap in taps], "channels": {}}
    for name, values in channels.items():
        spectrum = tap_spectrum(values, rate_hz, taps)
        if spectrum is None:
            found["channels"][name] = {"spectrum": None, "modes": [], "damping": []}
            continue
        modes = tap_modes(spectrum, highest_hz)
        damping = []
        if name == tap_channel and damped:
            for mode in modes:
                damping.append(ring_down(values, rate_hz, taps, mode["frequency_hz"]))
        found["channels"][name] = {"spectrum": spectrum, "modes": modes, "damping": damping}
    return found


# --- the checks together ------------------------------------------------------------------------


def row(check, record_ids, where, measured, unit, expected, verdict, note="", to_set="", places=None):
    """**One of bringup.csv's rows** ([`COLUMNS`]): `places`, the decimals the report shows the measured
    number to, kept beside it."""
    return {"check": check, "record_ids": ";".join(str(identifier) for identifier in record_ids),
            "position_or_axis": where, "measured": measured, "unit": unit, "expected": expected, "verdict": verdict,
            "note": note, "to_set": to_set, "places": places}


def judged(passed):
    """A verdict from whether the number is as bring-up expects."""
    return AS_EXPECTED if passed else NOT_AS_EXPECTED


def grouped(records):
    """**The loose files by record id**: {id: {position or "vibration": the record}}, the first of
    two files with one name, as a folder and its ZIP both hold it; and the names left out so."""
    groups = {}
    repeated = []
    for record in records:
        identifier = record.get("record_id")
        where = record.get("record_position")
        if identifier is None or where is None or record.get("error"):
            continue
        files = groups.setdefault(identifier, {})
        if where in files:
            repeated.append(record.get("file"))
            continue
        files[where] = record
    return groups, repeated


def lines_words(lines):
    """Lines as a note gives them: each its frequency and level."""
    return ", ".join(f"{frequency:,.1f} Hz at {level:.1f} dB" for frequency, level in lines)


def checked_files(records, groups):
    """**The files bring-up's checks read**: each grouped file ([`grouped`]), the first of two with one
    name, and each file whose name holds no record id, in the order given."""
    kept = []
    for record in records:
        identifier = record.get("record_id")
        if identifier is None:
            kept.append(record)
        elif groups.get(identifier, {}).get(record.get("record_position")) is record:
            kept.append(record)
    return kept


def has_signal(record):
    """**Whether a microphone's file holds sound**: a level, and a spectrum not all zeros; a file of one
    value throughout, as a microphone's unplugged lead leaves it, holds none, and is judged by nothing."""
    found = record.get("fine")
    if found is None or record.get("unweighted_db") is None:
        return False
    return bool(numpy.any(numpy.isfinite(found["spectrum"]["levels_db"])))


#: **The comb's next step** (doc/bringup.md, the microphones' Wi-Fi row).
COMB_NEXT = "a lower power_dbm, set with wifi set, then restart"


def comb_rows(records):
    """**The beacons' comb, a row a record** ([`comb_lines`]): every microphone's file held to no comb,
    the record's row its microphone with the most lines in a row; a file whose name holds no record
    id a row of its own, by its name; a file without sound not judged."""
    by_record = {}
    order = []
    for record in records:
        found = record.get("fine")
        if found is None:
            continue
        identifier = record.get("record_id")
        key = identifier if identifier is not None else ("file", record.get("file"))
        if key not in by_record:
            by_record[key] = []
            order.append(key)
        by_record[key].append(record)
    rows = []
    expected = (f"fewer than {COMB_LINES_LEAST} lines {COMB_SPACING_HZ:.2f} Hz apart in a row: no comb of the access "
                "point's beacons")
    for key in order:
        files = by_record[key]
        sounding = [record for record in files if has_signal(record)]
        identifier = files[0].get("record_id")
        ids = [identifier] if identifier is not None else []
        if not sounding:
            where = files[0].get("name") or "" if identifier is None else \
                ", ".join(record.get("record_position") or "" for record in files)
            rows.append(row("comb", ids, where, None, "in a row", expected, NOT_JUDGED,
                            "the file holds no sound: one value throughout"))
            continue
        # The microphone with the most lines in a row, and of those the most lines.
        worst = max(sounding, key=lambda record: (record["fine"]["comb"]["run"], len(record["fine"]["comb"]["lines"])))
        comb = worst["fine"]["comb"]
        if identifier is None:
            where = worst.get("name") or ""
        else:
            where = ", ".join(record.get("record_position") or "" for record in sounding)
        count = len(comb["lines"])
        note = ""
        if count:
            shown = ", ".join(f"{frequency:,.2f}" for _, frequency, _ in comb["lines"][:5])
            note = f"{count} line(s) at {worst.get('record_position') or 'its microphone'}, at {shown}" \
                   f"{' ...' if count > 5 else ''} Hz"
        if comb["comb"]:
            note += f": {COMB_NEXT}"
        rows.append(row("comb", ids, where, comb["run"], "in a row", expected, judged(not comb["comb"]), note,
                        places=0))
    return rows


def sound_rows(records, groups, settings):
    """**The comb and the display's lines** ([`comb_rows`], [`display_lines`]): every microphone's file
    is held to no comb; the display's lines are listed in the record with its jumpers off, and the one
    with them on is held to no line the first lacks ([`new_display_lines`])."""
    rows = comb_rows(records)
    off, on = settings.display_test
    for record in records:
        found = record.get("fine")
        if found is None:
            continue
        identifier = record.get("record_id")
        ids = [identifier] if identifier is not None else []
        where = record.get("record_position") or record.get("name") or ""
        position = record.get("record_position")
        if identifier == off:
            rows.append(row("display_lines", ids, where, len(found["display"]), "lines",
                            "the display's jumpers off: the lines near 60-80 Hz and 22.0-23.4 kHz, listed", NOT_JUDGED,
                            lines_words(found["display"]), places=0))
        elif identifier == on:
            other = groups.get(off, {}).get(position)
            if other is not None and other.get("fine") is not None:
                lines = new_display_lines(other["fine"]["spectrum"], found["display"])
                expected = (f"no line near the panel's frame rate (60-80 Hz) or its line rate (22.0-23.4 kHz) that "
                            f"record {off} lacks")
            else:
                lines = found["display"]
                expected = ("no line near the panel's frame rate (60-80 Hz) or its line rate (22.0-23.4 kHz); record "
                            f"{off} not among the inputs")
            note = lines_words(lines)
            if lines:
                note += ": the display's jumpers further from the microphones' sockets"
            rows.append(row("display_lines", ids, where, len(lines), "lines", expected, judged(not lines), note,
                            places=0))
    return rows


def ids_words(identifiers):
    """**Record ids in words**: runs of consecutive ids as `51-60`, separated by commas."""
    ordered = sorted(set(identifiers))
    parts = []
    first = None
    for number, identifier in enumerate(ordered):
        if first is None:
            first = identifier
        if number + 1 < len(ordered) and ordered[number + 1] == identifier + 1:
            continue
        parts.append(str(first) if first == identifier else f"{first}-{identifier}")
        first = None
    return ", ".join(parts)


def vibration_lines(spectrum, lowest_hz=SEARCH_LOWEST_HZ, highest_hz=math.inf, most=VIBRATION_LINES_LISTED):
    """**An axis's strongest lines** ([`VIBRATION_LINES_LISTED`]): from its spectrum, (Hz, RMS in mg) as
    analyze.py gives it, Welch's power per bin, each line's RMS the square root of its peak's power
    read between the bins; loudest first. None of a spectrum too short."""
    frequencies, amplitude = spectrum
    frequencies = numpy.asarray(frequencies, dtype=numpy.float64)
    if len(frequencies) < 3:
        return []
    with numpy.errstate(divide="ignore"):
        levels = 20.0 * numpy.log10(numpy.asarray(amplitude, dtype=numpy.float64))
    found = {"frequencies_hz": frequencies, "levels_db": levels, "band_hz": float(frequencies[1] - frequencies[0])}
    peaks = strongest_peaks(standing_peaks(found, lowest_hz, highest_hz, above_db=VIBRATION_LINE_ABOVE_DB),
                            found["band_hz"], most, lowest_hz, highest_hz)
    return [(peak["frequency_hz"], 10.0 ** (peak["level_db"] / 20.0)) for peak in peaks]


def lines_mg_words(lines):
    """Lines as an RMS's note gives them: each its frequency and its RMS."""
    return ", ".join(f"{frequency:,.1f} Hz ({value:.1f} mg)" for frequency, value in lines)


#: **What a vibration file not as expected asks** (doc/bringup.md, "The vibration sensor").
GAPS_NEXT = "the gaps between transactions on the tower's bus, which only the firmware can shorten"
MEAN_NEXT = ("the module not flat under the seat, or not mounted parts down with its pins towards the holder, or "
             "stand.vibration_axes not as it lies (the firmware's -x,y,-z until it is set)")


def vibration_rows(groups, settings):
    """**Each loose vibration file judged** (doc/bringup.md, "The vibration sensor"): no gap in its
    counter, its rate within 1,700-1,975 Hz, each axis's mean within ±0.2 g of gravity's share, z
    +1 g and x and y 0; and, in the vibration sensor's own records, 51 to 60 ([`Settings`]), each
    axis's RMS within 3-5 mg, more in z, its strongest lines named, and z's line near the vertical
    mode listed. Any other record's RMS is listed, not judged. The axes are the file's own, the
    stand's, which the board turned them into as it wrote them: never turned again here."""
    rows = []
    for identifier in sorted(groups):
        record = groups[identifier].get(VIBRATION)
        if record is None or record.get("kind") != "vibration":
            continue
        ids = [identifier]
        lost = record.get("vibration_lost")
        rows.append(row("vibration_gaps", ids, "counter", lost, "samples", "0: no gap in the counter",
                        judged(lost == 0), "" if lost == 0 else GAPS_NEXT, places=0))
        rate = record.get("header_rate_hz")
        rows.append(row("vibration_rate", ids, "header", rate, "Hz",
                        f"{VIBRATION_RATE_HZ[0]:,.0f}-{VIBRATION_RATE_HZ[1]:,.0f} Hz",
                        judged(rate is not None and VIBRATION_RATE_HZ[0] <= rate <= VIBRATION_RATE_HZ[1]), places=0))
        for axis in AXES:
            mean = record.get(f"vibration_{axis}_mean_g")
            target = GRAVITY_G[axis]
            passed = mean is not None and abs(mean - target) <= GRAVITY_REACH_G
            rows.append(row("vibration_mean", ids, axis, mean, "g",
                            f"{target:+.0f} ± {GRAVITY_REACH_G:.1f} g" if target else f"0 ± {GRAVITY_REACH_G:.1f} g",
                            judged(passed), "" if passed else MEAN_NEXT, places=3))
        values = {axis: record.get(f"vibration_{axis}_mg") for axis in AXES}
        listed = ", ".join(f"{axis} {value:.2f}" for axis, value in values.items() if value is not None)
        listed = f"{listed} mg" if listed else "no RMS"
        expected = f"{VIBRATION_RMS_MG[0]:.0f}-{VIBRATION_RMS_MG[1]:.0f} mg"
        if identifier not in settings.vibration_test:
            why = settings.why_moving(identifier)
            words = f"{why}; " if why else ""
            rows.append(row("vibration_rms", ids, "x, y, z", None, "mg", f"not judged: {expected} is asked of the "
                            f"vibration sensor's records, {ids_words(settings.vibration_test)}, the stand still",
                            NOT_JUDGED, f"{words}{listed}"))
            continue
        seconds = record.get("seconds")
        if seconds is None or seconds < VIBRATION_SHORTEST_S:
            rows.append(row("vibration_rms", ids, "x, y, z", None, "mg",
                            f"not judged: a file of {VIBRATION_SHORTEST_S:g} s or more", NOT_JUDGED,
                            f"too short to judge; {listed}"))
            continue
        spectra = record.get("vibration_spectra") or {}
        for axis in AXES:
            value = values[axis]
            note = ""
            lines = vibration_lines(spectra[axis]) if axis in spectra else []
            if lines and value is not None:
                rest = math.sqrt(max(value ** 2 - sum(line ** 2 for _, line in lines), 0.0))
                note = f"the bench shakes it at {lines_mg_words(lines)}; {rest:.1f} mg without them"
            rows.append(row("vibration_rms", ids, axis, value, "mg", expected,
                            judged(value is not None and VIBRATION_RMS_MG[0] <= value <= VIBRATION_RMS_MG[1]), note,
                            places=2))
        if all(value is not None for value in values.values()):
            most = values["z"] > values["x"] and values["z"] > values["y"]
            rows.append(row("vibration_rms_most_in_z", ids, "z", values["z"], "mg", "more in z than in x and y",
                            judged(most), f"x {values['x']:.2f}, y {values['y']:.2f} mg", places=2))
        if "z" in spectra:
            lowest = VERTICAL_MODE_HZ[0] * VERTICAL_SEARCH_SHARES[0]
            highest = VERTICAL_MODE_HZ[1] * VERTICAL_SEARCH_SHARES[1]
            found = vibration_lines(spectra["z"], lowest, highest, most=1)
            expected = (f"a peak near the vertical mode, if the bench shakes, listed: z's strongest line from "
                        f"{lowest:,.1f} to {highest:,.0f} Hz; the tap test judges the mode")
            if found:
                ((frequency_hz, value),) = found
                note = f"{value:.1f} mg"
                if not VERTICAL_MODE_HZ[0] <= frequency_hz <= VERTICAL_MODE_HZ[1]:
                    note += (f"; outside stand.md's {VERTICAL_MODE_HZ[0]:.0f}-{VERTICAL_MODE_HZ[1]:.0f} Hz, which the "
                             "tap test tells")
                rows.append(row("vibration_vertical_line", ids, "z", frequency_hz, "Hz", expected, NOT_JUDGED, note,
                                places=1))
            else:
                rows.append(row("vibration_vertical_line", ids, "z", None, "Hz", expected, NOT_JUDGED,
                                "no line stands out there"))
    return rows


def electrical_order(frequency_hz, electrical_rpm):
    """**Which of the motor's own electrical tones a line is** ([`ELECTRICAL_ORDERS_MOST`]): the whole m
    with the line within 1 % of m × the electrical RPM ÷ 60, or None."""
    ratio = 60.0 * frequency_hz / electrical_rpm
    order = int(round(ratio))
    if 1 <= order <= ELECTRICAL_ORDERS_MOST and abs(ratio - order) <= POLE_AGREEMENT * order:
        return order
    return None


def whole_count(count):
    """**A count of pole pairs as a whole number**: the nearest one when within 1 % of it, else None."""
    nearest = int(round(count))
    if nearest >= 1 and abs(count - nearest) <= POLE_AGREEMENT * count:
        return nearest
    return None


def orders_words(orders):
    """The motor's electrical tones in words, as `1 × and 2 ×`."""
    shown = [f"{order} ×" for order in orders]
    return shown[0] if len(shown) == 1 else ", ".join(shown[:-1]) + " and " + shown[-1]


def pole_count(groups, settings):
    """**The pole count** (doc/bringup.md, "The pole count"): f is the strongest line of the fine
    spectra whose frequency scales between the records as their electrical RPM does, within 1 %
    ([`POLE_AGREEMENT`]), none of the motor's own electrical tones ([`electrical_order`]); for each
    record, pole pairs = blades × electrical RPM ÷ (60 f). The recordings agree when the pole pairs
    lie within 1 % of one another, and say `set pole_pairs=<n>` when their mean lies within 1 % of the
    whole number n and no other line that scales in every record gives another whole number: the
    shaft's once-a-turn tone, the blades times the count, is another order of the tone, which only
    the magnets counted through the bell tell from the blades'.

    Every peak of every record gives a candidate ratio, f ÷ electrical RPM; a candidate's support is
    the records holding a peak within 1 % of its ratio times their own RPM, its strength their
    peaks' levels summed: the most records first, then the strongest. A record the line misses, its
    RPM typed wrong, gets its own peak nearest where the line should be, within 10 %, and so its own
    pole pairs, which then disagree. Without `--electrical-rpm`, bring-up's records 21 to 23, when
    any is among the inputs, are named, and nothing counted. Returns None without records."""
    if not settings.electrical_rpm:
        present = [identifier for identifier in DEFAULT_POLE_TEST
                   if any(position in groups.get(identifier, {}) for position in POSITIONS)]
        if not present:
            return None
        return {"asked": False, "present": present, "count": 0, "blades": settings.blades, "records": [], "agree": False,
                "whole": None, "mean": None, "spread": None, "missing": [], "silent": [], "ratio": None,
                "support": 0, "orders": [], "electrical_orders": []}
    asked = sorted(settings.electrical_rpm)
    records = []
    for identifier in asked:
        rpm = settings.electrical_rpm[identifier]
        files = groups.get(identifier, {})
        peaks = []
        electrical = []
        has_file = False
        for position in POSITIONS:
            record = files.get(position)
            if record is None or record.get("fine") is None:
                continue
            has_file = True
            found = record["fine"]
            kept = 0
            for peak in strongest_peaks(found["standing"], found["spectrum"]["band_hz"],
                                        POLE_CANDIDATES + ELECTRICAL_ORDERS_MOST):
                order = electrical_order(peak["frequency_hz"], rpm)
                if order is not None:
                    electrical.append(order)
                    continue
                if kept < POLE_CANDIDATES:
                    peaks.append(dict(peak, position=position))
                    kept += 1
        records.append({"record_id": identifier, "electrical_rpm": rpm, "peaks": peaks, "electrical": set(electrical),
                        "has_file": has_file})
    present = [record for record in records if record["peaks"]]
    with_files = [record for record in records if record["has_file"]]
    # The motor's electrical tones seen in every record with a file, or in two of them at least.
    seen = set()
    for order in range(1, ELECTRICAL_ORDERS_MOST + 1):
        holding = sum(1 for record in with_files if order in record["electrical"])
        if holding and holding >= min(POLE_RECORDS_LEAST, len(with_files)):
            seen.add(order)
    result = {"asked": True, "present": [record["record_id"] for record in with_files], "count": len(records),
              "blades": settings.blades,
              "records": [], "agree": False, "whole": None, "mean": None, "spread": None,
              "missing": [record["record_id"] for record in records if not record["has_file"]],
              "silent": [record["record_id"] for record in records if record["has_file"] and not record["peaks"]],
              "ratio": None, "support": 0, "orders": [], "electrical_orders": sorted(seen)}
    if not present:
        return result
    best = None
    # Each whole count a line that scales in every record gives, with its line's strength.
    orders = {}
    for record in present:
        for peak in record["peaks"]:
            ratio = peak["frequency_hz"] / record["electrical_rpm"]
            support = []
            strength = 0.0
            for other in present:
                expected_hz = ratio * other["electrical_rpm"]
                near = [candidate for candidate in other["peaks"]
                        if abs(candidate["frequency_hz"] - expected_hz) <= POLE_AGREEMENT * expected_hz]
                if near:
                    chosen = max(near, key=lambda candidate: candidate["level_db"])
                    support.append(other["record_id"])
                    strength += chosen["level_db"]
            key = (len(support), strength)
            if best is None or key > best[0]:
                best = (key, ratio)
            if len(support) == len(present) >= POLE_RECORDS_LEAST:
                whole = whole_count(settings.blades / (60.0 * ratio))
                if whole is not None and (whole not in orders or strength > orders[whole][1]):
                    orders[whole] = (ratio * present[0]["electrical_rpm"], strength)
    ratio = best[1]
    result["ratio"] = ratio
    result["support"] = best[0][0]
    # The other orders, loudest first: the whole counts of every line that scales in every record,
    # each with how far below the chosen line it lies, record for record, in dB.
    result["orders"] = []
    for whole, (frequency_hz, strength) in sorted(orders.items(), key=lambda item: item[1][1], reverse=True):
        result["orders"].append((whole, frequency_hz, (best[0][1] - strength) / len(present)))
    for record in present:
        expected_hz = ratio * record["electrical_rpm"]
        near = [peak for peak in record["peaks"]
                if abs(peak["frequency_hz"] - expected_hz) <= POLE_AGREEMENT * expected_hz]
        scaled = bool(near)
        if not near:
            near = [peak for peak in record["peaks"]
                    if abs(peak["frequency_hz"] - expected_hz) <= POLE_NEAR_SHARE * expected_hz]
        if not near:
            result["records"].append({"record_id": record["record_id"], "electrical_rpm": record["electrical_rpm"],
                                      "frequency_hz": None, "level_db": None, "position": None, "pole_pairs": None,
                                      "scales": False, "expected_hz": expected_hz})
            continue
        if scaled:
            chosen = max(near, key=lambda peak: peak["level_db"])
        else:
            chosen = min(near, key=lambda peak: abs(peak["frequency_hz"] - expected_hz))
        pairs = settings.blades * record["electrical_rpm"] / (60.0 * chosen["frequency_hz"])
        result["records"].append({"record_id": record["record_id"], "electrical_rpm": record["electrical_rpm"],
                                  "frequency_hz": chosen["frequency_hz"], "level_db": chosen["level_db"],
                                  "position": chosen["position"], "pole_pairs": pairs, "scales": scaled,
                                  "expected_hz": expected_hz})
    counted = [entry["pole_pairs"] for entry in result["records"] if entry["pole_pairs"] is not None]
    if counted:
        mean = float(numpy.mean(counted))
        spread = (max(counted) - min(counted)) / mean
        result["mean"] = mean
        result["spread"] = spread
        result["agree"] = (len(counted) == len(records) >= POLE_RECORDS_LEAST and spread <= POLE_AGREEMENT
                           and all(entry["scales"] for entry in result["records"]))
        result["whole"] = whole_count(mean)
    return result


def pole_count_verdict(found):
    """**The pole count's verdict**: (verdict, words, the command to set or ""), the words naming why
    there is nothing to set (doc/bringup.md, "The pole count")."""
    if not found["asked"]:
        ids = ",".join(f"{identifier}=RPM" for identifier in DEFAULT_POLE_TEST)
        return (NOT_JUDGED, f"records {ids_words(found['present'])} among the inputs: give each record's electrical "
                f"RPM, noted from the telemetry, as --electrical-rpm {ids}, each RPM the one noted", "")
    electrical = ""
    if found["electrical_orders"]:
        electrical = (f"; the motor's own electrical tones, {orders_words(found['electrical_orders'])} the electrical "
                      "RPM ÷ 60, scale too and are left out")
    absent = found["missing"] + found["silent"]
    if found["mean"] is None:
        if found["electrical_orders"]:
            return (NOT_AS_EXPECTED, "no line but the motor's own electrical tones moves with the throttle: is the "
                    "propeller mounted?" + electrical, "")
        return (NOT_AS_EXPECTED, "no line to count from", "")
    spread = f"; spread {found['spread'] * 100:.2f} %"
    counted = [entry for entry in found["records"] if entry["pole_pairs"] is not None]
    if found["count"] < POLE_RECORDS_LEAST:
        return (NOT_AS_EXPECTED, "one record: its strongest line, which only moving with the throttle tells from a "
                "motor tone; record the three throttles" + spread + electrical, "")
    if found["support"] < POLE_RECORDS_LEAST:
        if found["electrical_orders"]:
            words = "no line but the motor's own electrical tones moves with the throttle: is the propeller mounted?"
        else:
            words = "no line moves with the throttle: the electrical RPMs noted wrong, or the propeller not mounted"
        return (NOT_AS_EXPECTED, words + spread + electrical, "")
    others_agree = (len(counted) >= POLE_RECORDS_LEAST and found["spread"] <= POLE_AGREEMENT
                    and all(entry["scales"] for entry in counted))
    if absent and others_agree:
        return (NOT_AS_EXPECTED, f"record(s) {ids_words(absent)} without a file among the inputs, or whose files hold "
                "no line: add it, or leave it out of --electrical-rpm" + spread + electrical, "")
    if not found["agree"]:
        words = ("the recordings disagree: an electrical RPM noted wrong, a motor tone taken for the blades', or another "
                 "order of the tone")
        if found["electrical_orders"]:
            words += ", or no propeller mounted, the motor's own tones alone moving with the throttle"
        return (NOT_AS_EXPECTED, words + spread + electrical, "")
    if found["whole"] is None:
        words = ("not a whole number: another order of the tone (twice or half the count), or a motor tone taken for "
                 "the blades'")
        if found["orders"]:
            words += "; a whole number from another line that moves with the throttle: " + "; ".join(
                f"{whole} from the line at {frequency_hz:,.2f} Hz" for whole, frequency_hz, _ in found["orders"])
            words += f" in record {found['records'][0]['record_id']}"
        return (NOT_AS_EXPECTED, words + spread + electrical, "")
    record = found["records"][0]["record_id"]
    others = [(whole, frequency_hz) for whole, frequency_hz, below in found["orders"]
              if whole != found["whole"] and below < POLE_ORDER_MARGIN_DB]
    if others:
        lines = "; ".join(f"{whole} from the line at {frequency_hz:,.2f} Hz" for whole, frequency_hz in others)
        return (NOT_AS_EXPECTED, f"another order of the tone: {found['whole']} pole pairs from the chosen line, {lines} "
                f"in record {record}, each moving with the throttle, within {POLE_ORDER_MARGIN_DB:.0f} dB of it; the "
                "shaft's once-a-turn tone gives the blades times the count: count the magnets seen through the bell, "
                "half their number is the count, then set pole_pairs to it" + spread + electrical, "")
    weaker = [(whole, frequency_hz, below) for whole, frequency_hz, below in found["orders"] if whole != found["whole"]]
    if weaker:
        electrical = "; " + "; ".join(f"a line {below:.0f} dB weaker at {frequency_hz:,.2f} Hz in record {record} gives "
                                      f"{whole}, another order of the tone" for whole, frequency_hz, below in weaker) \
                     + electrical
    return (AS_EXPECTED, "thrust positive, which no recording shows, on the telemetry" + spread + electrical,
            f"set pole_pairs={found['whole']}")


#: The most characters `motor.pole_pairs_check` takes (protocol.md, "config.json").
POLE_CHECK_MOST = 80


def pole_count_rows(found, settings):
    """**The pole count's rows**: one per record, its line and its pole pairs, and the verdict
    ([`pole_count_verdict`]), with `set pole_pairs=<n>` and how it was confirmed, as
    `motor.pole_pairs_check`, when the recordings agree on a whole number and nothing else."""
    if found is None:
        return []
    rows = []
    ids = sorted(settings.electrical_rpm) or list(found["present"])
    verdict, words, to_set = pole_count_verdict(found)
    expected = "the same whole number at every throttle within 1 %"
    if not found["asked"]:
        rows.append(row("pole_count", ids, "", None, "pole pairs", expected, verdict, words))
        return rows
    for entry in found["records"]:
        if entry["pole_pairs"] is None:
            rows.append(row("pole_count_record", [entry["record_id"]], "", None, "pole pairs",
                            "a line within 1 % of where the other records put it", NOT_AS_EXPECTED,
                            f"no line within {POLE_NEAR_SHARE * 100:.0f} % of {entry['expected_hz']:,.2f} Hz"))
            continue
        note = (f"line at {entry['frequency_hz']:,.3f} Hz ({entry['position']}), electrical RPM "
                f"{entry['electrical_rpm']:,.0f}, {found['blades']} blades")
        if not entry["scales"]:
            note += (f"; it does not scale with the others' within {POLE_AGREEMENT * 100:.0f} %: "
                     f"{entry['expected_hz']:,.2f} Hz expected")
        rows.append(row("pole_count_record", [entry["record_id"]], entry["position"], entry["pole_pairs"], "pole pairs",
                        expected, NOT_JUDGED, note, places=3))
    for identifier in found["missing"]:
        rows.append(row("pole_count_record", [identifier], "", None, "pole pairs", "a microphone's file of the record",
                        NOT_AS_EXPECTED, "no microphone's file of this record among the inputs: add it, or leave it out "
                        "of --electrical-rpm"))
    for identifier in found["silent"]:
        rows.append(row("pole_count_record", [identifier], "", None, "pole pairs", "a line in the record's files",
                        NOT_AS_EXPECTED, "its files hold no line"
                        + (" but the motor's own electrical tones" if found["electrical_orders"] else "")))
    rows.append(row("pole_count", ids, "", found["mean"], "pole pairs", expected, verdict, words, to_set,
                    places=3))
    if to_set:
        text = (f"blade-passing tone at {len(found['records'])} throttles, records {ids_words(ids)}, within "
                f"{found['spread'] * 100:.2f} %")
        if len(text) > POLE_CHECK_MOST:
            text = f"blade-passing tone at {len(found['records'])} throttles, within {found['spread'] * 100:.2f} %"
        rows.append(row("pole_count_check", ids, "", text, "", "how pole_pairs was confirmed, at most "
                        f"{POLE_CHECK_MOST} characters", NOT_JUDGED, "", f"config set name=motor.pole_pairs_check "
                        f"text={text}"))
    return rows


def band_indices(nominal):
    """The indices of the bands from 100 Hz to 10 kHz in `nominal`, the bands' nominal frequencies."""
    first = nominal.index(SWAP_LOWEST_NOMINAL)
    last = nominal.index(SWAP_HIGHEST_NOMINAL)
    return list(range(first, last + 1))


def swap_pair(silence, before, after, other, bands):
    """**One swap of the top's module with another place's** (doc/bringup.md, the swap test): from the
    unweighted one-third-octave bands of the silence, and of the pink noise before and after the
    swap, each by its place, which keeps its bus. With S the modules' sensitivities and F the field at
    each place, D = L_top − L_other is S_top − S_other + F_top − F_other before the swap and
    S_other − S_top + F_top − F_other after it: so the modules' difference, the other's less the
    top's, is −(D_before − D_after) ÷ 2, and the field's difference (D_before + D_after) ÷ 2, each the
    mean over the bands where all four levels stand 20 dB or more above the silence's at their place
    ([`SWAP_ABOVE_SILENCE_DB`]). Returns the bands used, each band's two differences, their means,
    and why there is none."""
    needed = {"silence": silence, "before": before, "after": after}
    for name, levels in needed.items():
        for place in ("top", other):
            if levels.get(place) is None:
                return {"other": other, "why": f"no {place} file in the {name}", "bands": [], "module_db": None,
                        "field_db": None, "per_band": []}
    per_band = []
    used = []
    for band in bands:
        values = [before["top"][band], before[other][band], after["top"][band], after[other][band]]
        floors = [silence["top"][band], silence[other][band], silence["top"][band], silence[other][band]]
        finite = all(math.isfinite(value) for value in values + floors)
        d_before = values[0] - values[1] if finite else None
        d_after = values[2] - values[3] if finite else None
        usable = finite and all(value - floor >= SWAP_ABOVE_SILENCE_DB for value, floor in zip(values, floors))
        module = -(d_before - d_after) / 2.0 if finite else None
        field = (d_before + d_after) / 2.0 if finite else None
        per_band.append({"band": band, "module_db": module, "field_db": field, "used": usable})
        if usable:
            used.append(band)
    result = {"other": other, "why": None, "bands": used, "per_band": per_band, "module_db": None, "field_db": None}
    if not used:
        result["why"] = f"no band from 100 Hz to 10 kHz stands {SWAP_ABOVE_SILENCE_DB:.0f} dB above the silence"
        return result
    result["module_db"] = float(numpy.mean([entry["module_db"] for entry in per_band if entry["used"]]))
    result["field_db"] = float(numpy.mean([entry["field_db"] for entry in per_band if entry["used"]]))
    return result


def swap_test(groups, ids, bands):
    """**A swap test** of five records ([`DEFAULT_SWAP_TEST`]): the top against the plane, then the top
    against the bottom ([`swap_pair`]); the offsets relative to the top's module, 0 dB, in the board's
    sign: the board takes a microphone's offset off its levels, so a module that reads x dB more than
    the top's takes the offset x. Returns its pairs, or None when none of its records is there."""
    if not any(identifier in groups for identifier in ids):
        return None

    def bands_of(identifier):
        files = groups.get(identifier, {})
        return {position: files[position]["z_bands_db"] for position in POSITIONS
                if position in files and files[position].get("z_bands_db") is not None}

    silence = bands_of(ids[0])
    pairs = []
    for number, other in enumerate(SWAPPED):
        before, after = ids[1 + 2 * number], ids[2 + 2 * number]
        pair = swap_pair(silence, bands_of(before), bands_of(after), other, bands)
        pair["records"] = (ids[0], before, after)
        pairs.append(pair)
    return {"records": ids, "pairs": pairs}


def offset_value(module_db):
    """**An offset to type**, to 0.1 dB, as `listen` gives a level; 0 unsigned, never -0.0."""
    text = f"{module_db:.1f}"
    return "0.0" if text == "-0.0" else text


def offset_command(position, module_db):
    """**The command that sets a microphone's offset**, in the board's sign ([`offset_value`])."""
    return f"config set name=calibration.microphone_offsets_db.{position} text={offset_value(module_db)}"


def swap_rows(tests):
    """**The swap test's rows**: each place's offset, judged within ±3 dB; the bands it was read in,
    every one from 100 Hz to 10 kHz 20 dB above the silence as bring-up asks; the field's difference,
    listed; and, with two tests or more, their offsets' agreement within 0.5 dB. One command a
    microphone ([`offset_command`]), none for an offset beyond ±3 dB, which is a faulty module or a
    blocked port to see to, and none where repeats disagree; a repeat's command the tests' mean."""
    rows = []
    measured = [test for test in tests if test is not None]
    values = {other: [] for other in SWAPPED}
    offset_rows = {other: [] for other in SWAPPED}
    all_records = []
    for test in measured:
        all_records += [identifier for identifier in test["records"] if identifier not in all_records]
        # Both places beyond ±3 dB the same way: the top's module, the reference, read off.
        beyond = [pair["module_db"] for pair in test["pairs"]
                  if pair["module_db"] is not None and abs(pair["module_db"]) > OFFSET_REACH_DB]
        top_suspect = len(beyond) == len(SWAPPED) and (all(value > 0 for value in beyond)
                                                       or all(value < 0 for value in beyond))
        for pair in test["pairs"]:
            ids = list(pair["records"])
            if pair["module_db"] is None:
                rows.append(row("swap_offset", ids, pair["other"], None, "dB", f"within ±{OFFSET_REACH_DB:.0f} dB",
                                NOT_AS_EXPECTED, pair["why"]))
                continue
            within = abs(pair["module_db"]) <= OFFSET_REACH_DB
            note = (f"its module reads {abs(pair['module_db']):.2f} dB {'more' if pair['module_db'] >= 0 else 'less'} "
                    "than the top's")
            if not within:
                note += ("; beyond ±3 dB: a faulty module or a blocked port: replace the module or clear its port, then "
                         "swap again; nothing to set")
                if top_suspect:
                    note += "; both places read off the same way: the top's module, the reference, is the suspect"
            entry = row("swap_offset", ids, pair["other"], pair["module_db"], "dB", f"within ±{OFFSET_REACH_DB:.0f} dB",
                        judged(within), note, places=2)
            rows.append(entry)
            values[pair["other"]].append(pair["module_db"])
            offset_rows[pair["other"]].append(entry)
            used = len(pair["bands"])
            total = len(pair["per_band"])
            rows.append(row("swap_bands", ids, pair["other"], used, "bands",
                            f"all {total} from 100 Hz to 10 kHz {SWAP_ABOVE_SILENCE_DB:.0f} dB above the silence",
                            judged(used == total), "" if used == total else
                            f"{total - used} short of it: louder pink noise, every band from 100 Hz to 10 kHz; the "
                            f"offset read in the {used}", places=0))
            rows.append(row("swap_field", ids, f"top less {pair['other']}", pair["field_db"], "dB",
                            "the field's own difference between the two places", NOT_JUDGED, "", places=2))
    commands = []
    for other in SWAPPED:
        found = values[other]
        if not found or any(abs(value) > OFFSET_REACH_DB for value in found):
            continue
        if len(found) == 1:
            offset_rows[other][0]["to_set"] = offset_command(other, found[0])
            commands.append(other)
            continue
        spread = max(found) - min(found)
        agree = spread <= SWAP_REPEAT_DB
        mean = float(numpy.mean(found))
        ids = []
        for entry in offset_rows[other]:
            ids += [int(identifier) for identifier in entry["record_ids"].split(";")]
        note = ", ".join(f"{value:+.2f}" for value in found) + " dB"
        if agree:
            note += f"; their mean {offset_value(mean)} dB set"
        else:
            note += "; repeat the swap test, each lead in its socket, until two agree; nothing to set"
        rows.append(row("swap_repeat", ids, other, spread, "dB", f"the repeats within {SWAP_REPEAT_DB:.1f} dB",
                        judged(agree), note, offset_command(other, mean) if agree else "", places=2))
        if agree:
            commands.append(other)
    if commands:
        rows.append(row("swap_offset", all_records, "top", 0.0, "dB", "0 dB: the offsets are the top's",
                        AS_EXPECTED, "the reference", offset_command("top", 0.0).replace("text=0.0", "text=0"),
                        places=2))
    return rows


def holder_sway(sound, vibration_modes):
    """**The holder's sway in a side tap's sound** ([`SWAY_ESTIMATE_HZ`]): of each microphone's spectrum
    after the taps, the strongest peak that rings from 200 Hz to 5 kHz and is none of
    `vibration_modes`, the tap test's modes in the vibration files' own axes; (Hz, dB, position), or
    None."""
    best = None
    for position, found in sound.items():
        channel = found["channels"].get("sound")
        if channel is None or channel["spectrum"] is None:
            continue
        spectrum = channel["spectrum"]
        highest_hz = min(TAP_SOUND_HIGHEST_HZ, float(spectrum["frequencies_hz"][-1]))
        reach = TAP_REACH_RESOLUTIONS * spectrum["resolution_hz"]
        for peak in tap_modes(spectrum, highest_hz, ROCKING_LEAST_HZ, most=MODES_MOST):
            if any(abs(peak["frequency_hz"] - mode) <= reach_hz(mode, reach) for mode in vibration_modes):
                continue
            if best is None or peak["level_db"] > best[1]:
                best = (peak["frequency_hz"], peak["level_db"], position)
            break
    return best


def tap_test(groups, settings):
    """**The tap test** (doc/bringup.md, "The tap test"): for each of its three records, the strongest
    mode in its own axis, its damping, and for the motor's top, the vertical mode, with the moving
    mass, the cell's stiffness k = (M + 1.4 g) × (2π f)² and the deflection per gram of thrust; for
    the side's two, the holder's sway in the sound ([`holder_sway`]); the modes to set, each record's
    strongest in its own axis and each sway, at most eight, none twice within 2 %. Returns None when
    none of its records is there."""
    if not any(identifier in groups for identifier in settings.tap_test):
        return None
    records = []
    for identifier, axis in zip(settings.tap_test, TAP_AXES):
        files = groups.get(identifier, {})
        vibration = files.get(VIBRATION)
        found = vibration.get("tap") if vibration is not None else None
        entry = {"record_id": identifier, "axis": axis, "taps": None, "mode_hz": None, "zeta": None,
                 "sigma_per_s": None, "modes": {}, "sound": {}, "full_scale": None, "sway": None}
        if vibration is not None:
            entry["full_scale"] = vibration.get("vibration_full_scale")
        if found is not None:
            entry["taps"] = len(found["taps"])
            for name, channel in found["channels"].items():
                entry["modes"][name] = [(mode["frequency_hz"], mode["level_db"]) for mode in channel["modes"]]
            own = found["channels"].get(axis)
            if own is not None and own["modes"]:
                entry["mode_hz"] = own["modes"][0]["frequency_hz"]
                damping = own["damping"][0] if own["damping"] else None
                if damping is not None:
                    entry["zeta"] = damping["zeta"]
                    entry["sigma_per_s"] = damping["sigma_per_s"]
        for position in POSITIONS:
            record = files.get(position)
            sound = record.get("tap") if record is not None else None
            if sound is not None:
                channel = sound["channels"].get("sound")
                entry["sound"][position] = {"taps": len(sound["taps"]),
                                            "modes": [(mode["frequency_hz"], mode["level_db"])
                                                      for mode in (channel["modes"] if channel else [])]}
        records.append(entry)
    # The vibration files' own modes, every axis's, which the sway is none of.
    vibration_modes = []
    for entry in records:
        for modes in entry["modes"].values():
            vibration_modes += [frequency for frequency, _ in modes]
    for entry in records[1:]:
        files = groups.get(entry["record_id"], {})
        sound = {position: files[position]["tap"] for position in POSITIONS
                 if position in files and files[position].get("tap") is not None}
        entry["sway"] = holder_sway(sound, vibration_modes)
    result = {"records": records, "stiffness_n_per_m": None, "deflection_um_per_g": None, "modes_hz": []}
    vertical = records[0]["mode_hz"]
    if vertical is not None and settings.moving_mass_g is not None:
        mass_kg = (settings.moving_mass_g + CELL_MOVING_G) / 1000.0
        stiffness = mass_kg * (2.0 * math.pi * vertical) ** 2
        result["stiffness_n_per_m"] = stiffness
        result["deflection_um_per_g"] = STANDARD_GRAVITY / 1000.0 / stiffness * 1e6
    modes = []
    found_modes = [entry["mode_hz"] for entry in records] + [entry["sway"][0] for entry in records if entry["sway"]]
    for frequency_hz in found_modes:
        if frequency_hz is None or not MODES_RANGE_HZ[0] <= frequency_hz <= MODES_RANGE_HZ[1]:
            continue
        if any(abs(frequency_hz - other) <= PEAK_REACH * other for other in modes):
            continue
        modes.append(frequency_hz)
    result["modes_hz"] = sorted(modes)[:MODES_MOST]
    return result


def modes_text(modes_hz):
    """**`stand.modes_hz` as `config set` takes it**: each mode to 0.1 Hz, separated by commas."""
    return ",".join(f"{mode:.1f}" for mode in modes_hz)


def modes_words(modes):
    """Modes as a note gives them: each its frequency to 0.1 Hz."""
    return ", ".join(f"{frequency:,.1f}" for frequency, _ in modes)


#: **The command that sets the tap test's day**, the day typed in, as no file carries it.
MODES_DATE_COMMAND = "config set name=stand.modes_date text=<the tap test's day, YYYY-MM-DD>"


def tap_rows(found, settings):
    """**The tap test's rows**: the taps found, none at full scale, each record's mode in its own axis --
    the vertical one near stand.md's estimate, the rocking ones several hundred hertz -- its damping,
    the holder's sway in the side's sound, the stiffness with the moving mass, and the modes to set as
    `stand.modes_hz`, with its day as `stand.modes_date`: given only when every check of the test is as
    bring-up expects, as a mode far off asks for the stand to be seen to and tapped again."""
    if found is None:
        return []
    rows = []
    for number, entry in enumerate(found["records"]):
        ids = [entry["record_id"]]
        if entry["taps"] is None:
            rows.append(row("tap_taps", ids, entry["axis"], None, "taps", f"{TAPS_LEAST} or more, a second apart",
                            NOT_AS_EXPECTED, "no vibration file of this record among the inputs"))
            continue
        rows.append(row("tap_taps", ids, entry["axis"], entry["taps"], "taps", f"{TAPS_LEAST} or more, a second apart",
                        judged(entry["taps"] >= TAPS_LEAST), "" if entry["taps"] >= TAPS_LEAST else
                        "tap three or four times, a second apart, while recording", places=0))
        if entry["full_scale"]:
            rows.append(row("tap_full_scale", ids, "x, y, z", entry["full_scale"], "samples",
                            "none at ±16 g, full scale", NOT_AS_EXPECTED,
                            "vibration_full_scale: a lighter tap; the ring's level and damping are bounds", places=0))
        if entry["mode_hz"] is None:
            rows.append(row("tap_mode", ids, entry["axis"], None, "Hz", "a clear peak", NOT_AS_EXPECTED,
                            "no mode stands out after the taps"))
        else:
            if number == 0:
                expected = (f"near the vertical mode stand.md estimates, {VERTICAL_MODE_HZ[0]:.0f}-"
                            f"{VERTICAL_MODE_HZ[1]:.0f} Hz")
                passed = VERTICAL_MODE_HZ[0] <= entry["mode_hz"] <= VERTICAL_MODE_HZ[1]
                note = "" if passed else ("far below: a loose screw at the free end, a cell softer than estimated, or "
                                          "the glue joint" if entry["mode_hz"] < VERTICAL_MODE_HZ[0] else
                                          "above the estimate: a cell stiffer than estimated")
            else:
                expected = f"the motor rocking on the cell, several hundred hertz ({ROCKING_LEAST_HZ:.0f} Hz or more)"
                passed = entry["mode_hz"] >= ROCKING_LEAST_HZ
                note = "" if passed else "far lower: the base is not clamped firmly"
            others = entry["modes"].get(entry["axis"], [])[1:]
            if others:
                note = "; ".join(part for part in (note, "then " + modes_words(others) + " Hz") if part)
            rows.append(row("tap_mode", ids, entry["axis"], entry["mode_hz"], "Hz", expected, judged(passed), note,
                            places=1))
            note = ""
            if entry["zeta"] is None:
                note = "no ring-down to fit"
            elif entry["zeta"] > TAP_DAMPING_TRUE_MOST:
                note = (f"above {TAP_DAMPING_TRUE_MOST:g} the ±{TAP_BAND_SHARE * 100:.0f} % band's own ring adds to "
                        "the mode's, which reads high: 0.05 reads about 0.06")
            rows.append(row("tap_damping", ids, entry["axis"], entry["zeta"], "",
                            "the ring-down's damping ratio ζ, listed", NOT_JUDGED, note, places=4))
        if number > 0:
            expected = (f"the holder's sway stand.md estimates, {SWAY_ESTIMATE_HZ[0]:,.0f}-{SWAY_ESTIMATE_HZ[1]:,.0f} "
                        f"Hz, in the sound; far lower below {SWAY_FAR_SHARE * SWAY_ESTIMATE_HZ[0]:,.0f} Hz")
            if not entry["sound"]:
                rows.append(row("tap_sway", ids, "", None, "Hz", expected, NOT_JUDGED,
                                "no microphone's file of this record among the inputs"))
            elif entry["sway"] is None:
                rows.append(row("tap_sway", ids, "", None, "Hz", expected, NOT_AS_EXPECTED,
                                "no mode rings in the sound from 200 Hz up but the vibration files' own: the sway far "
                                "lower, the base not clamped firmly, or a tap too light"))
            else:
                frequency_hz, _, position = entry["sway"]
                passed = frequency_hz >= SWAY_FAR_SHARE * SWAY_ESTIMATE_HZ[0]
                rows.append(row("tap_sway", ids, position, frequency_hz, "Hz", expected, judged(passed),
                                "" if passed else "far lower: the base is not clamped firmly", places=1))
    if found["stiffness_n_per_m"] is not None:
        rows.append(row("tap_stiffness", [found["records"][0]["record_id"]], "z", found["stiffness_n_per_m"], "N/m",
                        "the cell's stiffness, listed", NOT_JUDGED,
                        f"moving mass {settings.moving_mass_g:g} g + {CELL_MOVING_G:g} g of the cell; "
                        f"{found['deflection_um_per_g']:.3f} µm per gram of thrust", places=0))
    elif found["records"][0]["mode_hz"] is not None:
        rows.append(row("tap_stiffness", [found["records"][0]["record_id"]], "z", None, "N/m",
                        "the cell's stiffness, with the moving mass", NOT_JUDGED,
                        "give the moving mass with --moving-mass-g: the parameter moving_mass_g, as get moving_mass_g "
                        "gives it"))
    if found["modes_hz"]:
        failed = [entry for entry in rows if entry["verdict"] == NOT_AS_EXPECTED]
        note = ""
        command = f"config set name=stand.modes_hz text={modes_text(found['modes_hz'])}"
        if failed:
            note = "nothing to set while a check of the tap test is not as expected: see to it, then tap again"
            command = ""
        rows.append(row("stand_modes", list(settings.tap_test), "", modes_text(found["modes_hz"]), "Hz",
                        "each record's strongest mode in its own axis, and the holder's sway", NOT_JUDGED, note,
                        command))
        if command:
            rows.append(row("stand_modes_date", list(settings.tap_test), "", None, "", "the tap test's day, as no file "
                            "carries it", NOT_JUDGED, "type the day in place of the words in angle brackets",
                            MODES_DATE_COMMAND))
    return rows


def signed_words(value, places=2):
    """**A difference with its sign**, to `places` decimals, 0 unsigned, never -0.00."""
    text = f"{value:+.{places}f}"
    return text[1:] if float(text) == 0.0 else text


def room_rows(groups, settings):
    """**Record 33 judged** (doc/bringup.md, "The microphones"): each microphone's A-weighted level,
    its start left out, above the microphones' own 33 dB(A); when `listen`'s levels are given, each
    within 3 dB of `listen`'s, the room's, as bring-up's `listen` row asks; the microphones within
    3 dB of their mean."""
    files = groups.get(settings.room_test)
    if not files:
        return []
    rows = []
    ids = [settings.room_test]
    levels = {}
    for position in POSITIONS:
        record = files.get(position)
        if record is None:
            continue
        level = record.get("a_weighted_db")
        levels[position] = level
        passed = level is not None and level >= MICROPHONE_NOISE_DBA
        note = "" if passed else "far below: the conversion"
        if level is not None and passed and settings.listen.get(position) is None:
            note = "give listen's levels with --listen to hold them to the room's"
        rows.append(row("room_level", ids, position, level, "dB(A)",
                        f"above the microphones' own {MICROPHONE_NOISE_DBA:.0f} dB(A)", judged(passed), note, places=2))
        listened = settings.listen.get(position)
        if listened is None:
            continue
        # A file read one bit late is held to `listen` as it stands: the board heard the room so.
        heard = record.get("as_read_a_weighted_db", level)
        difference = heard - listened if heard is not None else None
        passed = difference is not None and abs(difference) <= ROOM_REACH_DB
        note = (f"listen's {listened:.1f} dB(A)" + (f", the file {signed_words(difference)} dB from it"
                                                       if difference is not None else ""))
        if not passed:
            note += ("; the room as it was: the board's own A-weighted levels; listen takes each microphone's offset "
                     "off, so give listen's level plus that offset in config.json once the swap test has set it")
        rows.append(row("room_listen", ids, position, difference, "dB",
                        f"within {ROOM_REACH_DB:.0f} dB of listen's level, the room's", judged(passed), note,
                        places=2))
    present = {position: level for position, level in levels.items() if level is not None}
    if len(present) >= 2:
        mean = float(numpy.mean(list(present.values())))
        spread = max(abs(level - mean) for level in present.values())
        note = ", ".join(f"{position} {signed_words(level - mean)}" for position, level in present.items()) + " dB"
        if spread > ROOM_REACH_DB:
            note += ": one far from the others, a faulty module"
        rows.append(row("room_spread", ids, ", ".join(present), spread, "dB",
                        f"each within {ROOM_REACH_DB:.0f} dB of their mean", judged(spread <= ROOM_REACH_DB), note,
                        places=2))
    return rows


def overlay(groups, first, second, nominal):
    """**Two recordings overlaid** (doc/bringup.md, records 34 and 35): at each microphone both files
    have, each unweighted band's difference, the second's less the first's, and the level above
    18 kHz's; the largest by its size named. Returns None when neither record is there."""
    one, two = groups.get(first, {}), groups.get(second, {})
    if not one and not two:
        return None
    positions = []
    for position in POSITIONS:
        a, b = one.get(position), two.get(position)
        if a is None or b is None or a.get("z_bands_db") is None or b.get("z_bands_db") is None:
            continue
        differences = numpy.asarray(b["z_bands_db"], dtype=float) - numpy.asarray(a["z_bands_db"], dtype=float)
        named = [(nominal[band], float(value)) for band, value in enumerate(differences.tolist())
                 if math.isfinite(value)]
        above = None
        if a.get("above_18khz_db") is not None and b.get("above_18khz_db") is not None:
            above = b["above_18khz_db"] - a["above_18khz_db"]
            named.append(("above 18 kHz", above))
        largest = max(named, key=lambda item: abs(item[1])) if named else None
        positions.append({"position": position, "differences_db": differences, "above_18khz_db": above,
                          "largest": largest, "first": a, "second": b})
    missing = [identifier for identifier, files in ((first, one), (second, two)) if not files]
    return {"records": (first, second), "positions": positions, "missing": missing}


def overlay_rows(overlays):
    """**The overlays' rows**: at each microphone, the band whose difference is the largest, listed:
    bring-up reads the same spectra, a line the display adds is judged by its own row."""
    rows = []
    for found in overlays:
        ids = list(found["records"])
        for identifier in found["missing"]:
            rows.append(row("overlay", ids, "", None, "dB", "both records", NOT_AS_EXPECTED,
                            f"record {identifier} has no file among the inputs"))
        for entry in found["positions"]:
            if entry["largest"] is None:
                continue
            band, value = entry["largest"]
            where = band if band == "above 18 kHz" else f"{band} Hz band"
            rows.append(row("overlay", ids, entry["position"], value, "dB",
                            f"the same spectra: record {ids[1]} less record {ids[0]}, the largest difference", NOT_JUDGED,
                            f"at the {where}", places=2))
    return rows


def checks(records, settings, nominal):
    """**Bring-up's checks on the loose recordings** ([`Settings`]): the files grouped by record id,
    then the comb and the display's lines, the vibration files, the pole count, the swap tests, the
    tap test, record 33 and the overlays, each as bringup.csv's rows ([`COLUMNS`]) and in full.
    `nominal`, the one-third-octave bands' nominal frequencies, names the bands."""
    groups, repeated = grouped(records)
    bands = band_indices(nominal)
    found_pole = pole_count(groups, settings)
    swaps = [swap_test(groups, ids, bands) for ids in settings.swap_tests]
    taps = tap_test(groups, settings)
    pairs = []
    asked = [tuple(settings.display_test)] + [tuple(pair) for pair in settings.overlays]
    for pair in asked:
        if pair in pairs:
            continue
        pairs.append(pair)
    overlays = []
    for first, second in pairs:
        found = overlay(groups, first, second, nominal)
        if found is not None:
            overlays.append(found)
    rows = []
    rows += sound_rows(checked_files(records, groups), groups, settings)
    rows += vibration_rows(groups, settings)
    rows += pole_count_rows(found_pole, settings)
    rows += swap_rows(swaps)
    rows += tap_rows(taps, settings)
    rows += room_rows(groups, settings)
    rows += overlay_rows(overlays)
    return {"rows": rows, "pole_count": found_pole, "swap_tests": [swap for swap in swaps if swap is not None],
            "tap_test": taps, "overlays": overlays, "repeated": repeated, "groups": sorted(groups)}
