#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The host analyzer's tests: tools/analyze.py against experiments tools/fake_experiment.py makes.

    python3 -B -m unittest tools/test_analyze.py               # from the repository's root
    python3 -B -m unittest tools.test_analyze.WindowRules      # one class

Every experiment here is synthetic and its every mean and level known (fake_experiment.py says
how), so each test can say what the analyzer must find: the experiments in a folder and in a
pack; the board's check passing on a correct folder and naming the window and the quantity of a
number changed in points.csv; the A-weighted level of a tone of known amplitude, and of sound
whose history the board's filter heard and no file holds; protocol.md's window rules at their
edges, against a fake board one microsecond wrong at each; an experiment a reset cut and a retry
resumed, in each shape its second boot's clock can take, a reset in the silence after among them;
each file's header and format; the verdict, never "trusted" when a number could not be checked; a
dry run marked in every output, and a name holding `dry_` not taken for one; missing parts giving
empty columns and no error; the room, compared between the silence and the silence after, its
floor drawn and a change past 3 dB flagged, said and checked; the report folder's files, and an
output folder that would overwrite an input refused; the board's report, results.json, its
summary and its dwells worked out again from the same files and held to them -- counts, words and
copied numbers equal, worked-out numbers to the half unit of the sixth digit printed -- and the
analyzer's own numbers beside it, g/W over the power less the idle draw, the settled points' ranges
across the sweeps, the zeros' spreads and the head's limits at the experiment's voltage. Each class
makes its folders in a temporary folder of its own and removes it afterwards.
"""
import copy
import csv
import dataclasses
import decimal
import io
import json
import math
import os
import shutil
import struct
import sys
import tempfile
import unittest
import wave
import zipfile
from contextlib import redirect_stderr, redirect_stdout

import numpy
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import fake_experiment  # noqa: E402

#: The window the tests change a number in: sweep 1's up leg, its second point.
SECOND_POINT = "sweep 1, up leg, point 2 (4000 RPM)"


def quiet_setup(**changes):
    """The fake's default setup with one microphone, which keeps a test's files small, and `changes`."""
    return dataclasses.replace(fake_experiment.Setup(microphones=("bottom",)), **changes)


def rewrite_points(folder, change):
    """**Change points.csv in place**: `change(row)` edits a row, a dict by the header's names."""
    path = os.path.join(folder, "points.csv")
    with open(path, newline="") as file:
        reader = csv.DictReader(file)
        header = reader.fieldnames
        rows = list(reader)
    for row in rows:
        change(row)
    with open(path, "w", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=header, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def rewrite_rows(path, change):
    """**Change a CSV file in place**: `change(rows)` takes its rows, the header first, as lists,
    and returns the rows to write."""
    with open(path, newline="") as file:
        rows = list(csv.reader(file))
    with open(path, "w", newline="") as file:
        csv.writer(file, lineterminator="\n").writerows(change(rows))


def board_level(before, window):
    """**The level the board's filter gives a window** after running over `before` first, as it
    runs from boot: the truth the analyzer, which has only the window, is held to."""
    sections, gain = analyze.board_a_weighting()
    filtered = signal.sosfilt(sections, numpy.concatenate([before, window])) * gain
    return analyze.level_db(float(numpy.mean(filtered[-len(window):] ** 2)))


def is_second_point(row):
    return row["kind"] == "dwell" and row["leg"] == "up" and row["index"] == "2"


def tone(frequency_hz, amplitude, seconds=1.0, rate_hz=48_000):
    """A sine of `amplitude` counts, rounded to whole counts as a file holds it."""
    times = numpy.arange(int(seconds * rate_hz)) / rate_hz
    return numpy.round(amplitude * numpy.sin(2.0 * math.pi * frequency_hz * times)).astype(numpy.int64)


def as_document(reference):
    """**The analyzer's reference in the board's shape**: its `stops` and `warnings`, lists of
    [code, count], as the objects results.json holds, in the same order; the board's own members,
    which the reference lacks, in their places -- `made` null, `made_by` `host`, `notes` empty --
    unless the document already names them; any other member after them, as it is."""
    document = copy.deepcopy(reference)
    summary = document.get("summary")
    if isinstance(summary, dict):
        for name in ("stops", "warnings"):
            if isinstance(summary.get(name), list):
                summary[name] = {code: count for code, count in summary[name]}
    own = {"made": None, "made_by": "host", "notes": []}
    shaped = {}
    for name in analyze.RESULTS_MEMBERS:
        if name in document:
            shaped[name] = document[name]
        elif name in own:
            shaped[name] = own[name]
    for name, value in document.items():
        if name not in shaped:
            shaped[name] = value
    return shaped


def results_json_text(document):
    """**A results.json as the board prints one**: each float the shortest text that reads back as
    it, as the board prints a number it copied -- a number it works out is then exact too, within
    its printing -- whole ones as integers, a `Decimal` exactly as it is written, words as JSON in
    plain ASCII, each dwell on a line of its own."""

    def printed(value):
        if value is None:
            return "null"
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, int):
            return str(value)
        if isinstance(value, decimal.Decimal):
            return str(value)
        if isinstance(value, float):
            return repr(value)
        if isinstance(value, str):
            return json.dumps(value)
        if isinstance(value, list):
            # A table's rows, each a list, one to a line.
            joiner = ",\n" if value and all(isinstance(item, list) for item in value) else ", "
            return "[" + joiner.join(printed(item) for item in value) + "]"
        return "{" + ", ".join(f"{json.dumps(name)}: {printed(item)}" for name, item in value.items()) + "}"

    return printed(as_document(document)) + "\n"


def write_results(folder, document):
    """results.json written into an experiment's folder from a document of the reference's shape."""
    with open(os.path.join(folder, "results.json"), "w") as file:
        file.write(results_json_text(document))


def members_compared(document):
    """**How many members the check compares** in a passing document of the reference's shape:
    the document's members' order; the experiment's every member, its propeller's and its sweep's
    each; the summary's members' order and each of its members, a range three, a microphone's room
    four, a code of the stops or the warnings one and their order one more; every dwell's member but
    its four keys; and none of the board's own, whose values the check does not compare."""

    def leaves(value):
        if isinstance(value, dict):
            return sum(leaves(item) for item in value.values())
        return 1

    summary = document["summary"]
    # The document's order, then the summary's.
    count = 1 + 1
    count += leaves(document["experiment"])
    count += 1 + len(summary["points"]) + len(summary["flags"]) + 1
    count += 3 * len(summary["ranges"])
    count += len(summary["best_grams_per_watt"]) if summary["best_grams_per_watt"] is not None else 1
    count += 4 * len(summary["room"])
    for name in ("stops", "warnings"):
        count += len(summary[name]) + 1 if summary[name] is not None else 1
    count += len(document["dwells"]["rows"]) * (len(analyze.DWELL_COLUMNS) - 4)
    return count


def run_main(arguments):
    """analyze.main with its printing caught: (exit status, what it printed). argparse's own exit,
    a command-line mistake, comes back as its status too."""
    printed = io.StringIO()
    with redirect_stdout(printed), redirect_stderr(io.StringIO()):
        try:
            status = analyze.main(arguments)
        except SystemExit as leaving:
            status = leaving.code
    return status, printed.getvalue()


class Temporary(unittest.TestCase):
    """A temporary folder for the class's experiments, removed after its last test."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="analyzer_test_")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def copy_of(self, made, name):
        """A copy of an experiment's folder to change, under a parent of its own: the id stays."""
        parent = os.path.join(self.folder, name)
        copied = os.path.join(parent, made.id)
        shutil.copytree(made.folder, copied)
        return copied


class FindingExperiments(Temporary):
    """**The analyzer finds the experiments in a folder and in a pack**, and loose recordings."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        card = os.path.join(cls.folder, "card")
        experiments = os.path.join(card, "experiments")
        os.makedirs(experiments)
        # The device's config.json at the card's root is not an experiment's.
        with open(os.path.join(card, "config.json"), "w") as file:
            json.dump({"parameters": {"pole_pairs": 7}}, file)
        setup = quiet_setup()
        cls.base = fake_experiment.make_experiment(experiments, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(experiments, dataclasses.replace(setup, base=cls.base.id))
        os.makedirs(os.path.join(card, "manual"))
        fake_experiment.write_audio(os.path.join(card, "manual", "31_bottom.wav"), tone(1000.0, 42_042.6))
        cls.card = card
        cls.pack = fake_experiment.write_pack(os.path.join(cls.folder, "pack.zip"), [cls.base.folder, cls.made.folder])
        cls.board_pack = fake_experiment.write_pack(os.path.join(cls.folder, "board_pack.zip"),
                                                    [cls.base.folder, cls.made.folder], index_style="board")

    def test_one_experiment_s_folder(self):
        inputs = analyze.find_inputs([self.made.folder])
        self.assertEqual([files.leaf for files in inputs.experiments], [self.made.id])
        self.assertEqual(inputs.recordings, [])
        inputs.close()

    def test_a_card_s_folder(self):
        inputs = analyze.find_inputs([self.card])
        self.assertEqual(sorted(files.leaf for files in inputs.experiments), sorted([self.base.id, self.made.id]))
        self.assertEqual([recording.name for recording in inputs.recordings], ["31_bottom.wav"])
        self.assertEqual(inputs.problems, [])
        inputs.close()

    def test_a_pack(self):
        inputs = analyze.find_inputs([self.pack])
        self.assertEqual(sorted(files.leaf for files in inputs.experiments), sorted([self.base.id, self.made.id]))
        self.assertEqual(inputs.pack_bases, {self.made.id: self.base.id})
        self.assertEqual(inputs.recordings, [])
        self.assertEqual(inputs.problems, [])
        inputs.close()

    def test_a_pack_s_experiments_are_checked_as_a_folder_s(self):
        analysis = analyze.analyze([self.pack])
        verdicts = {experiment.id: outcome["verdict"] for experiment, outcome in analysis.experiments}
        self.assertEqual(verdicts, {self.base.id: "passed", self.made.id: "passed"})
        experiment = [experiment for experiment, _ in analysis.experiments if experiment.id == self.made.id][0]
        self.assertEqual((experiment.base, experiment.base_source), (self.base.id, "the pack's index.json"))

    def test_the_board_s_shorter_index_json(self):
        # firmware/src/pack.rs lists only each id and its config: the base then comes from config.json.
        analysis = analyze.analyze([self.board_pack])
        experiment = [experiment for experiment, _ in analysis.experiments if experiment.id == self.made.id][0]
        self.assertEqual((experiment.base, experiment.base_source), (self.base.id, "config.json"))

    def test_the_same_experiment_twice_is_read_once(self):
        analysis = analyze.analyze([self.card, self.pack])
        self.assertEqual(len(analysis.experiments), 2)
        # A second copy is a note, not a problem: nothing is wrong with either.
        self.assertEqual(analysis.problems, [])
        self.assertEqual(len(analysis.notes), 2)
        self.assertTrue(all("this copy is left out" in note for note in analysis.notes))

    def test_a_path_that_is_none_of_them(self):
        text = os.path.join(self.folder, "notes.txt")
        with open(text, "w") as file:
            file.write("not an experiment\n")
        inputs = analyze.find_inputs([text, os.path.join(self.folder, "missing")])
        self.assertEqual(len(inputs.problems), 2)
        self.assertEqual(inputs.experiments, [])


class TheBoardsCheck(Temporary):
    """**The check of the board's numbers** passes on a correct folder, and names the window and
    the quantity of any number of points.csv that a file disagrees with."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(cls.folder, fake_experiment.Setup(vibration=True))

    def analyze_one(self, folder):
        analysis = analyze.analyze([folder])
        self.assertEqual(len(analysis.experiments), 1)
        return analysis.experiments[0]

    def test_a_correct_folder_passes(self):
        experiment, outcome = self.analyze_one(self.made.folder)
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "passed")
        compared = {entry["quantity"] for entry in outcome["comparisons"] if entry["verdict"] == "agrees"}
        # Every quantity of points.csv a file gives is compared, with the two flags the lines give
        # and the one the silences' levels give.
        self.assertEqual(compared, set(analyze.QUANTITIES) | {"flags (throttle_limited)", "flags (zero_drift)",
                                                              "flags (room_changed)"})

    def test_the_means_are_the_fake_s_known_numbers(self):
        experiment, _ = self.analyze_one(self.made.folder)
        rows = {row.label: row for row in experiment.rows}
        for window in self.made.windows:
            row = rows[window.label()]
            known = self.made.means[window.label()]
            if window.kind == "dwell":
                # The speed's pattern is balanced by its weights: the weighted mean is the target.
                self.assertAlmostEqual(row.recomputed["rpm"], window.target_rpm, delta=1e-6)
            # Each counted sample's pattern sums to 0 about the window's own values.
            self.assertEqual(row.recomputed["cell_mean"], window.cell)
            self.assertAlmostEqual(row.recomputed["supply_v"], window.bus * 0.00125, delta=1e-12)
            self.assertAlmostEqual(row.recomputed["current_a"], window.shunt * 0.00025, delta=1e-12)
            for quantity in ("samples", "thrust_g", "power_w", "power_less_idle_w", "esc_temperature_c", "wake_pa"):
                if known[quantity] is None:
                    self.assertIsNone(row.recomputed[quantity], f"{window.label()} {quantity}")
                else:
                    self.assertAlmostEqual(row.recomputed[quantity], known[quantity], delta=1e-9,
                                           msg=f"{window.label()} {quantity}")

    def test_one_changed_mean_is_named_by_its_window_and_quantity(self):
        folder = self.copy_of(self.made, "changed_power")

        def raise_power(row):
            if is_second_point(row):
                # 0.1 %: ten times the check's 0.01 %.
                row["power_w"] = fake_experiment.six_significant_digits(float(row["power_w"]) * 1.001)

        rewrite_points(folder, raise_power)
        experiment, outcome = self.analyze_one(folder)
        self.assertEqual(outcome["verdict"], "failed")
        self.assertEqual([(entry["where"], entry["quantity"]) for entry in outcome["disagreements"]],
                         [(SECOND_POINT, "power_w")])
        words = analyze.describe(outcome["disagreements"][0])
        self.assertIn(SECOND_POINT, words)
        self.assertIn("power_w", words)

    def test_a_change_within_the_tolerance_passes(self):
        folder = self.copy_of(self.made, "small_change")

        def nudge(row):
            if is_second_point(row):
                # 0.005 %: inside 0.01 %, and inside 0.01 dB.
                row["power_w"] = fake_experiment.six_significant_digits(float(row["power_w"]) * 1.00005)
                row["sound_top_dba"] = f"{float(row['sound_top_dba']) + 0.004:.3f}"

        rewrite_points(folder, nudge)
        _, outcome = self.analyze_one(folder)
        self.assertEqual(outcome["disagreements"], [])

    def test_a_changed_level_count_and_temperature_are_named(self):
        folder = self.copy_of(self.made, "changed_others")

        def change(row):
            if is_second_point(row):
                row["sound_bottom_dba"] = f"{float(row['sound_bottom_dba']) + 0.02:.3f}"
                row["samples"] = str(int(row["samples"]) + 1)
                row["esc_temperature_c"] = f"{float(row['esc_temperature_c']) + 0.1:.1f}"
                row["vibration_lost"] = "0"
            if row["kind"] == "zero_turn":
                row["flags"] = "zero_drift"

        rewrite_points(folder, change)
        _, outcome = self.analyze_one(folder)
        named = sorted((entry["where"], entry["quantity"]) for entry in outcome["disagreements"])
        self.assertEqual(named, sorted([(SECOND_POINT, "sound_bottom_dba"), (SECOND_POINT, "samples"),
                                        (SECOND_POINT, "esc_temperature_c"), (SECOND_POINT, "vibration_lost")]))

    def test_a_flag_the_lines_do_not_bear_out(self):
        folder = self.copy_of(self.made, "changed_flags")

        def change(row):
            if is_second_point(row):
                row["flags"] = "throttle_limited"
            if row["kind"] == "zero_after":
                row["flags"] = "zero_drift"

        rewrite_points(folder, change)
        _, outcome = self.analyze_one(folder)
        named = sorted((entry["where"], entry["quantity"]) for entry in outcome["disagreements"])
        self.assertEqual(named, [("sweep 1, the zero after", "flags (zero_drift)"),
                                 (SECOND_POINT, "flags (throttle_limited)")])

    def test_a_number_points_csv_lacks_is_named(self):
        folder = self.copy_of(self.made, "emptied")

        def empty(row):
            if is_second_point(row):
                row["thrust_g"] = ""

        rewrite_points(folder, empty)
        _, outcome = self.analyze_one(folder)
        self.assertEqual([(entry["where"], entry["quantity"], entry["reason"]) for entry in outcome["disagreements"]],
                         [(SECOND_POINT, "thrust_g", "points.csv is empty where the files give a value")])

    def test_index_csv_against_the_files(self):
        folder = self.copy_of(self.made, "files")
        os.remove(os.path.join(folder, "audio", "sweep1_up_02_top.wav"))
        silence = os.path.join(folder, "audio", "silence_top.wav")
        shutil.copy(silence, os.path.join(folder, "audio", "extra_top.wav"))
        shutil.copy(silence, os.path.join(folder, "audio", "sweep1_up_03_top.wav.new"))
        shutil.copy(os.path.join(folder, "config.json"), os.path.join(folder, "config.json.new"))
        experiment, outcome = self.analyze_one(folder)
        problems = "\n".join(experiment.problems)
        self.assertIn("index.csv names audio/sweep1_up_02_top.wav, which is not in the folder", problems)
        self.assertIn("audio/extra_top.wav is in the folder and not in index.csv", problems)
        self.assertIn("audio/sweep1_up_03_top.wav.new: a file a reset cut while it was written", problems)
        self.assertIn("config.json.new: a file a reset cut while it was written", problems)
        self.assertIn(f"{SECOND_POINT}: points.csv has the top microphone's level, and no file holds its recording",
                      problems)
        # The missing file's level cannot be checked, which is not a disagreement of the numbers.
        self.assertEqual(outcome["disagreements"], [])
        self.assertTrue(any("sound_top_dba" in reason for reason in outcome["not_checked"]))

    def test_vibration_numbers_without_their_file(self):
        folder = self.copy_of(self.made, "no_vibration_file")
        os.remove(os.path.join(folder, "vibration", "sweep1_up_02.wav"))
        experiment, outcome = self.analyze_one(folder)
        self.assertIn(f"{SECOND_POINT}: points.csv has the vibration's numbers, and no file holds its recording",
                      experiment.problems)
        self.assertEqual(outcome["disagreements"], [])
        self.assertTrue(any(reason.startswith("vibration_x_mg: no vibration file") for reason in outcome["not_checked"]))

    def test_a_folder_a_reset_cut(self):
        # The board stopped writing after sweep 1's third up point: telemetry.csv ends 30 ms after
        # that window, before any line timed past its end, and points.csv's next row is half written.
        folder = self.copy_of(self.made, "cut")
        third = [window for window in self.made.windows if window.label() == "sweep 1, up leg, point 3 (5000 RPM)"][0]
        with open(os.path.join(folder, "telemetry.csv")) as file:
            lines = file.read().splitlines(keepends=True)
        kept = [line for line in lines[1:] if int(line.split(",")[1]) <= third.end_us]
        with open(os.path.join(folder, "telemetry.csv"), "w") as file:
            file.write(lines[0] + "".join(kept))
        with open(os.path.join(folder, "points.csv")) as file:
            rows = file.read().splitlines(keepends=True)
        through_third = [row for row in rows if row.split(",")[5:6] and row.split(",")[5].isdigit()
                         and int(row.split(",")[5]) <= third.start_us]
        with open(os.path.join(folder, "points.csv"), "w") as file:
            file.write(rows[0] + "".join(through_third) + rows[len(through_third) + 1][:40])
        experiment, outcome = self.analyze_one(folder)
        self.assertIn("points.csv's last line is cut short, without its line end: left out", experiment.problems)
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(experiment.rows[-1].label, third.label())
        self.assertIsInstance(experiment.rows[-1].recomputed["power_w"], analyze.NotChecked)
        self.assertIn("telemetry.csv ends before this window does", experiment.rows[-1].recomputed["power_w"].reason)

    def test_the_crate_s_attempt_column(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "attempts"), quiet_setup(attempt_column=True))
        experiment, outcome = self.analyze_one(made.folder)
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        self.assertIn("attempt", experiment.points_header)


class Levels(Temporary):
    """**The A-weighted level of a tone of known amplitude**, through the board's own filter. The
    tones last 5 s, the shortest dwell: the filter's history is guessed, and the guess costs a pure
    1 kHz tone 0.0013 dB over 1 s, 0.0003 dB over 5 s."""

    def test_one_pascal_at_one_kilohertz(self):
        # The INMP441's nominal sensitivity: a 1 kHz tone of 1 Pa RMS peaks at 420,426 counts, which
        # is 94 dB SPL less the rounding of -26 dBFS: 20 lg(1 ÷ 20 µPa) = 93.9794 dB.
        levels = analyze.sound_levels(tone(1000.0, 420_426, seconds=5.0).astype(float))
        self.assertAlmostEqual(levels["a_weighted_db"], 20.0 * math.log10(1.0 / 20e-6), delta=0.001)
        self.assertAlmostEqual(levels["unweighted_db"], 93.9794, delta=0.001)

    def test_a_tenth_and_a_hundredth_of_a_pascal(self):
        for amplitude, expected in ((42_042.6, 73.9794), (4_204.26, 53.9794)):
            levels = analyze.sound_levels(tone(1000.0, amplitude, seconds=5.0).astype(float))
            self.assertAlmostEqual(levels["a_weighted_db"], expected, delta=0.002)

    def test_the_weighting_at_100_hz_and_10_khz(self):
        # The board's design gives -19.148 dB at 100 Hz and -2.507 dB at 10 kHz (weighting.rs);
        # IEC 61672-1's table, -19.1 and -2.5.
        for frequency, weighting in ((100.0, -19.148), (10_000.0, -2.507)):
            levels = analyze.sound_levels(tone(frequency, 420_426, seconds=5.0).astype(float))
            self.assertAlmostEqual(levels["a_weighted_db"] - levels["unweighted_db"], weighting, delta=0.005)

    def test_a_rumble_heard_before_the_window_at_every_phase(self):
        # The board's filter runs from boot, so it heard the rumble before the window opened; the
        # analyzer has only the window. A 30 Hz rumble of 200,000 counts beside a 1 kHz tone of
        # 2,000, at every phase, against the board's filter run over 2 s first: within the check's
        # 0.01 dB over a 5 s dwell (0.0057 dB at worst, measured). The rumble's phase matters: at 0
        # an odd extension continues a sine exactly and hides any error; at 30, 60 and 135 degrees a
        # 1 s window misses by 0.02 dB.
        rate = analyze.SAMPLE_RATE_HZ
        times = numpy.arange(7 * rate) / rate - 2.0
        for degrees in range(0, 360, 30):
            whole = numpy.round(2_000 * numpy.sin(2 * math.pi * 1000.0 * times)
                                + 200_000 * numpy.sin(2 * math.pi * 30.0 * times + math.radians(degrees)))
            found = analyze.sound_levels(whole[2 * rate:])["a_weighted_db"]
            self.assertAlmostEqual(found, board_level(whole[:2 * rate], whole[2 * rate:]), delta=0.01,
                                   msg=f"{degrees} degrees")

    def test_a_large_first_sample(self):
        # A quiet room's noise, its first sample 4.5 standard deviations out, the board's filter
        # having heard the room before. Turned about that one sample, the history put a step in
        # front of the window and read it 0.018 dB high; turned about a fit of the first
        # millisecond, it holds within 0.001 dB.
        generator = numpy.random.default_rng(5)
        rate = analyze.SAMPLE_RATE_HZ
        before = numpy.round(generator.normal(0, 265, 2 * rate))
        window = numpy.round(generator.normal(0, 265, 5 * rate))
        window[0] = 265 * 4.5
        found = analyze.sound_levels(window)["a_weighted_db"]
        self.assertAlmostEqual(found, board_level(before, window), delta=0.001)

    def test_heavy_tailed_noise(self):
        # Noise with heavy tails, as a room's is, in 5 s windows: a history turned about the first
        # sample put 1 window in 100 outside 0.01 dB; about the fit, every one within 0.002 dB.
        generator = numpy.random.default_rng(11)
        rate = analyze.SAMPLE_RATE_HZ
        for trial in range(20):
            whole = numpy.round(265 * generator.standard_t(3, 7 * rate))
            found = analyze.sound_levels(whole[2 * rate:])["a_weighted_db"]
            self.assertAlmostEqual(found, board_level(whole[:2 * rate], whole[2 * rate:]), delta=0.002,
                                   msg=f"trial {trial}")

    def test_silence_has_no_level(self):
        self.assertIsNone(analyze.sound_levels(numpy.zeros(48_000))["a_weighted_db"])

    def test_every_depth_reads_at_the_board_s_scale(self):
        # A 16-bit file and a 32-bit one of the same tone read at the same level as the board's
        # 24-bit file: full scale is full scale.
        samples = tone(1000.0, 420_426, seconds=5.0)
        for bits in (16, 32):
            path = os.path.join(self.folder, f"tone_{bits}.wav")
            with wave.open(path, "wb") as file:
                file.setnchannels(1)
                file.setsampwidth(bits // 8)
                file.setframerate(48_000)
                scaled = samples >> 8 if bits == 16 else samples << 8
                file.writeframes(scaled.astype("<i2" if bits == 16 else "<i4").tobytes())
            with open(path, "rb") as file:
                wav = analyze.read_wav(file.read())
            level = analyze.sound_levels(wav.counts(0))["a_weighted_db"]
            self.assertAlmostEqual(level, 93.9794, delta=0.002, msg=f"{bits} bits")

    def test_the_fake_s_levels_are_found(self):
        # Each recording's level is known from the filter's gains alone; the analyzer filters the
        # file, its history unknown, and lands within 0.002 dB of it.
        made = fake_experiment.make_experiment(self.folder, fake_experiment.Setup())
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        found = 0
        for record in outcome["recordings"]:
            known = made.levels[(record["window"], record["position"])]
            self.assertAlmostEqual(record["a_weighted_db"], known, delta=0.002, msg=record["file"])
            found += 1
        self.assertEqual(found, len(made.levels))


class WindowRules(Temporary):
    """**protocol.md's window rules at their edges**: each predicate on either side of its edge,
    and a fake board that counts one microsecond wrong caught at the windows set on that edge."""

    def test_the_rules_at_their_edges(self):
        start, end = 10_000_000, 15_000_000
        cases = (
            (analyze.cell_counts(start, end, start + 99_999), False),
            (analyze.cell_counts(start, end, start + 100_000), True),
            (analyze.cell_counts(start, end, end), True),
            (analyze.cell_counts(start, end, end + 1), False),
            (analyze.ina226_counts(start, end, start + 67_999), False),
            (analyze.ina226_counts(start, end, start + 68_000), True),
            (analyze.ina226_counts(start, end, end), True),
            (analyze.ina226_counts(start, end, end + 1), False),
            (analyze.line_counts(start, end, start + 49_999, 50_000), False),
            (analyze.line_counts(start, end, start + 50_000, 50_000), True),
            (analyze.line_counts(start, end, end, 50_000), True),
            (analyze.line_counts(start, end, end + 1, 50_000), False),
            (analyze.inside(start, end, start - 1), False),
            (analyze.inside(start, end, start), True),
            (analyze.inside(start, end, end - 1), True),
            (analyze.inside(start, end, end), False),
        )
        for number, (answer, expected) in enumerate(cases):
            self.assertEqual(bool(answer), expected, f"case {number}")

    def test_a_retried_sweep_s_names(self):
        # The crate's files.rs, decision D3: attempt k + 1 is retry k, after the sweep.
        header = ["sweep", "attempt", "leg", "index", "kind", "target_rpm", "start_us", "end_us"]
        row = analyze.PointsRow(1, {"sweep": "2", "attempt": "2", "leg": "down", "index": "7", "kind": "dwell",
                                    "target_rpm": "13500", "start_us": "1", "end_us": "2"}, header)
        self.assertEqual(analyze.expected_audio_name(row, "plane"), "audio/sweep2_retry1_down_07_plane.wav")
        self.assertEqual(analyze.expected_audio_name(row, None), "vibration/sweep2_retry1_down_07.wav")
        self.assertEqual(row.label, "sweep 2, attempt 2, down leg, point 7 (13500 RPM)")

    def test_the_clock_going_back_splits_the_lines(self):
        # Every time is µs since boot: a reset in mid-experiment starts them again.
        header, rows = analyze.read_csv(b"sequence,time_us\n1,100\n2,200\n1,50\n2,150\n")
        self.assertEqual(analyze.Telemetry(header, rows).segments, [(0, 2), (2, 4)])

    def test_the_fake_sets_its_windows_on_the_edges(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "edges"), quiet_setup())
        cases = {window.alignment for window in made.windows}
        self.assertEqual(cases, set(fake_experiment.EDGES))

    def caught(self, rules):
        """The windows and quantities a fake board with `rules` is caught at."""
        # A folder of its own for each: the fake's id is the same every time.
        parent = tempfile.mkdtemp(prefix="rules_", dir=self.folder)
        made = fake_experiment.make_experiment(parent, quiet_setup(rules=rules))
        _, outcome = analyze.analyze([made.folder]).experiments[0]
        return {(entry["where"], entry["quantity"]) for entry in outcome["disagreements"]}

    def test_a_board_counting_one_microsecond_early_or_late_is_caught(self):
        silence, zero_after, silence_after = "the silence", "sweep 1, the zero after", "the silence after"
        first, second, third, fifth = (f"sweep 1, up leg, point {index} ({speed} RPM)"
                                       for index, speed in ((1, 3000), (2, 4000), (3, 5000), (5, 7000)))
        down_third = "sweep 1, down leg, point 3 (4500 RPM)"
        expectations = (
            # An HX711 sample 99,999 µs after the start: the third point's start was set on one.
            (fake_experiment.BoardRules(cell_covers_us=99_999), {third}, {(third, "samples"), (third, "cell_mean")}),
            # "By the end" taken as before it: the windows with a sample exactly at the end -- the
            # silence after, the fourteenth window, set on the first edge again, among them.
            (fake_experiment.BoardRules(end_inclusive=False), {silence, first, fifth, zero_after, silence_after},
             {(silence, "samples"), (first, "rpm"), (fifth, "power_w"), (zero_after, "samples"),
              (silence_after, "samples")}),
            # An INA226 result 67,999 µs after the start.
            (fake_experiment.BoardRules(ina226_covers_us=67_999), {down_third},
             {(down_third, "power_w"), (down_third, "supply_v")}),
            # An ESC packet exactly at the end counted.
            (fake_experiment.BoardRules(esc_end_inclusive=True), {second}, {(second, "esc_temperature_c")}),
        )
        for rules, windows, must in expectations:
            found = self.caught(rules)
            self.assertTrue(must <= found, f"{rules}: {sorted(found)}")
            self.assertEqual({where for where, _ in found}, windows, f"{rules}")

    def test_a_board_counting_lines_from_the_start_is_caught_everywhere(self):
        found = self.caught(fake_experiment.BoardRules(line_covers_period=False))
        speeds = range(3000, 7001, 1000)
        dwells = {f"sweep 1, up leg, point {index} ({speed} RPM)" for index, speed in enumerate(speeds, start=1)}
        self.assertTrue({(where, "rpm") for where in dwells} <= found)


class ZeroRules(Temporary):
    """**Which zero points.csv is reckoned from**: the last zero, as the engine design's decision D2
    writes it, or protocol.md's zero line between the zeros either side. Each board passes under its
    own rule and is caught under the other."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        # The zeros 40 and 90 counts after the first, 0.10 and 0.22 g: far enough apart for the two
        # rules to part by more than the check's 0.01 %, and past 0.1 g for zero_drift.
        drift = (40, 90)
        cls.last = fake_experiment.make_experiment(os.path.join(cls.folder, "last"), quiet_setup(zero_drift_counts=drift))
        cls.line = fake_experiment.make_experiment(os.path.join(cls.folder, "line"),
                                                   quiet_setup(zero_drift_counts=drift, zero_rule="line"))

    def test_each_board_passes_under_its_own_rule(self):
        for made, rule in ((self.last, "last"), (self.line, "line")):
            _, outcome = analyze.analyze([made.folder], zero_rule=rule).experiments[0]
            self.assertEqual(outcome["disagreements"], [], rule)

    def test_each_board_is_caught_under_the_other_rule(self):
        for made, rule in ((self.last, "line"), (self.line, "last")):
            _, outcome = analyze.analyze([made.folder], zero_rule=rule).experiments[0]
            self.assertIn("thrust_g", {entry["quantity"] for entry in outcome["disagreements"]}, rule)

    def test_the_zero_drift_flag(self):
        experiment, outcome = analyze.analyze([self.last.folder]).experiments[0]
        zero_after = [row for row in experiment.rows if row.kind == "zero_after"][0]
        self.assertIn("zero_drift", zero_after.flags)
        self.assertEqual(outcome["verdict"], "passed")

    def test_the_command_line_option(self):
        status, _ = run_main([self.line.folder, "--zero-rule", "line", "--out", os.path.join(self.folder, "out"), "--quiet"])
        self.assertEqual(status, 0)
        with self.assertRaises(ValueError):
            analyze.analyze([self.line.folder], zero_rule="first")

    def test_a_board_writing_each_leg_s_closing_zero_first(self):
        # A board holding each leg's rows until the zero that closes it may write that zero's row
        # first. The zero line takes its zeros by their windows' times, not by the file's order:
        # by the file's, the up leg's dwells were reckoned from the zero at the turn alone.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "zero_first"),
                                               quiet_setup(zero_drift_counts=(40, 90), zero_rule="line", zero_first=True))
        experiment, outcome = analyze.analyze([made.folder], zero_rule="line").experiments[0]
        kinds = [row.kind for row in experiment.rows]
        self.assertLess(kinds.index("zero_turn"), kinds.index("dwell"))
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "passed")


class DryRun(Temporary):
    """**A dry run is marked as one** wherever the analyzer writes, its speeds called simulated."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(cls.folder, quiet_setup(dry_run=True, cell=False, wake=False))

    def test_marked_in_the_analysis(self):
        experiment, outcome = analyze.analyze([self.made.folder]).experiments[0]
        self.assertTrue(experiment.dry_run)
        self.assertEqual(len(experiment.dry_run_marks), 4)
        self.assertEqual(outcome["verdict"], "passed")
        self.assertTrue(any(reason.startswith("rpm: a dry run's speeds are simulated") for reason in outcome["not_checked"]))

    def test_marked_in_every_output(self):
        out = os.path.join(self.folder, "report")
        status, printed = run_main([self.made.folder, "--out", out])
        self.assertEqual(status, 0)
        self.assertIn("DRY RUN", printed)
        with open(os.path.join(out, "report.html")) as file:
            page = file.read()
        self.assertIn("Dry run:</strong> the motor was never driven; speeds are simulated", page)
        self.assertIn("Speed, simulated (RPM)", page)
        self.assertIn("Dry run: speeds simulated", page)
        with open(os.path.join(out, "points.csv"), newline="") as file:
            rows = list(csv.DictReader(file))
        self.assertTrue(rows and all(row["dry_run"] == "yes" and row["speeds"] == "simulated" for row in rows))
        with open(os.path.join(out, "experiments.csv"), newline="") as file:
            summary = list(csv.DictReader(file))[0]
        self.assertEqual((summary["dry_run"], summary["speeds"]), ("yes", "simulated"))
        with open(os.path.join(out, "analysis.json")) as file:
            document = json.load(file)
        self.assertTrue(document["experiments"][0]["dry_run"])
        self.assertEqual(document["experiments"][0]["speeds"], "simulated")

    def unmark(self, name, config_dry_run):
        """A copy of the dry run with README.txt's first line and the rows' flags taken away, and
        config.json's `dry_run` set (None: the key removed): only its id still looks like one."""
        folder = self.copy_of(self.made, name)
        with open(os.path.join(folder, "config.json")) as file:
            config = json.load(file)
        if config_dry_run is None:
            del config["dry_run"]
        else:
            config["dry_run"] = config_dry_run
        with open(os.path.join(folder, "config.json"), "w") as file:
            json.dump(config, file)
        with open(os.path.join(folder, "README.txt")) as file:
            lines = file.read().splitlines()
        with open(os.path.join(folder, "README.txt"), "w") as file:
            file.write("\n".join(lines[1:]) + "\n")

        def unflag(row):
            row["flags"] = ";".join(word for word in row["flags"].split(";") if word and word != "dry_run")

        rewrite_points(folder, unflag)
        return folder

    def test_config_json_decides(self):
        # config.json says "no": a real run, whatever its id looks like, which is a note only, as a
        # name may begin with dry_.
        experiment, _ = analyze.analyze([self.unmark("said_no", "no")]).experiments[0]
        self.assertFalse(experiment.dry_run)
        self.assertEqual(experiment.problems, [])
        self.assertTrue(any("_dry_ after its date and time" in note for note in experiment.notes))

    def test_the_id_alone_never_decides(self):
        # Without the key, README.txt and the flags decide; an id shaped like a dry run's alone
        # is a name beginning with dry_.
        experiment, _ = analyze.analyze([self.unmark("no_key", None)]).experiments[0]
        self.assertFalse(experiment.dry_run)

    def test_without_the_key_the_readme_and_flags_decide(self):
        folder = self.copy_of(self.made, "key_removed")
        with open(os.path.join(folder, "config.json")) as file:
            config = json.load(file)
        del config["dry_run"]
        with open(os.path.join(folder, "config.json"), "w") as file:
            json.dump(config, file)
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertTrue(experiment.dry_run)
        self.assertEqual(experiment.problems, [])

    def test_marks_that_disagree_are_a_problem(self):
        # config.json says yes, README.txt's first line does not.
        folder = self.copy_of(self.made, "readme_disagrees")
        with open(os.path.join(folder, "README.txt")) as file:
            lines = file.read().splitlines()
        with open(os.path.join(folder, "README.txt"), "w") as file:
            file.write("\n".join(lines[1:]) + "\n")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertTrue(experiment.dry_run)
        self.assertTrue(any(problem.startswith("README.txt's first line does not say DRY RUN")
                            for problem in experiment.problems), experiment.problems)

    def test_a_name_holding_dry_is_a_real_run(self):
        # `p08_dry_lid` and `dry_air` are legal names (protocol.md, `experiment set`); `dry_air`
        # gives an id shaped exactly like a dry run's. Each is a real run, its speeds measured and
        # checked: a speed 50 % high is caught.
        for name in ("p08_dry_lid", "dry_air"):
            made = fake_experiment.make_experiment(os.path.join(self.folder, name), quiet_setup(name=name))
            rewrite_points(made.folder, lambda row: row.update(rpm="9999") if is_second_point(row) else None)
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertFalse(experiment.dry_run, name)
            self.assertIn((SECOND_POINT, "rpm"), [(entry["where"], entry["quantity"])
                                                  for entry in outcome["disagreements"]], name)

    def test_marked_in_check_csv_and_recordings_csv(self):
        out = os.path.join(self.folder, "tables")
        run_main([self.made.folder, "--out", out])
        for name in ("check.csv", "recordings.csv"):
            with open(os.path.join(out, name), newline="") as file:
                rows = list(csv.DictReader(file))
            self.assertTrue(rows and all(row["dry_run"] == "yes" for row in rows), name)
        with open(os.path.join(out, "check.csv"), newline="") as file:
            self.assertTrue(all(row["speeds"] == "simulated" for row in csv.DictReader(file)))

    def test_a_dry_run_base_is_marked_on_the_charts(self):
        # A real run drawn beside a dry-run base: the base's speeds are named simulated.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "beside_a_dry_base"),
                                               quiet_setup(base=self.made.id))
        analysis = analyze.analyze([made.folder, self.made.folder])
        experiment = [experiment for experiment, _ in analysis.experiments if experiment.id == made.id][0]
        self.assertIs(experiment.base_experiment.dry_run, True)
        legends = {group["legend"] for group in analyze.chart_groups(experiment, "power_w", experiment.base_experiment)}
        self.assertIn(f"base {self.made.id}, a dry run: speeds simulated", legends)
        captions = [caption for _, caption, _ in analyze.experiment_charts(experiment, experiment.base_experiment, [0])]
        self.assertTrue(captions and all("a dry run, its speeds simulated" in caption for caption in captions))


class KvFit(Temporary):
    """**kv through the origin**, protocol.md's rule for a baseline, on points made by hand; a dry run
    measures none."""

    def test_an_exact_line(self):
        points = [(volts, 2500.0 * volts) for volts in (1.0, 2.0, 3.0, 4.0)]
        kv, used = analyze.kv_through_origin(points)
        self.assertAlmostEqual(kv, 2500.0, delta=1e-9)
        self.assertEqual(used, 2)

    def test_through_the_origin_not_a_line_with_an_offset(self):
        # Two points on speed = 2500 × volts + 100: a line with an offset would give 2500; the slope
        # through the origin gives (1 × 2600 + 2 × 5100) ÷ (1 + 4) = 2560. Both are the upper half
        # of four points whose lower two are far off.
        points = [(0.1, 10.0), (0.2, 20.0), (1.0, 2600.0), (2.0, 5100.0)]
        kv, used = analyze.kv_through_origin(points)
        self.assertAlmostEqual(kv, 2560.0, delta=1e-9)
        self.assertEqual(used, 2)

    def test_the_upper_half_by_speed_the_middle_included(self):
        # Five points, out of order: the upper three by speed (3000, 4000 and 5000 RPM) on 1000 RPM/V,
        # the lower two far off it; the middle one, 3000 RPM, counts.
        points = [(5.0, 5000.0), (1.0, 300.0), (3.0, 3000.0), (2.0, 600.0), (4.0, 4000.0)]
        kv, used = analyze.kv_through_origin(points)
        self.assertAlmostEqual(kv, 1000.0, delta=1e-9)
        self.assertEqual(used, 3)

    def test_no_volts_applied(self):
        self.assertEqual(analyze.kv_through_origin([]), (None, 0))
        self.assertEqual(analyze.kv_through_origin([(0.0, 0.0), (0.0, 0.0)]), (None, 0))

    def baseline_fit(self, name, change_points=None, change_telemetry=None):
        """kv's fit for a copy of a fresh fake baseline, its points.csv and telemetry.csv changed first."""
        if not hasattr(self, "base"):
            type(self).base = fake_experiment.make_experiment(self.folder,
                                                              fake_experiment.baseline_setup(quiet_setup()))
        copied = self.copy_of(self.base, name)
        if change_points is not None:
            rewrite_points(copied, change_points)
        if change_telemetry is not None:
            rewrite_rows(os.path.join(copied, "telemetry.csv"), change_telemetry)
        return analyze.kv_fit(analyze.analyze([copied]).experiments[0][0])

    def test_the_throttle_is_its_window_s_mean(self):
        # Each running line's throttle moved 30 up and 30 down in turn: the mean over a window is
        # unchanged, so kv is too, where a maximum or a first value would move it.
        def alternate(rows):
            column = rows[0].index("throttle")
            turn = 1
            for row in rows[1:]:
                if row[column] not in ("", "0"):
                    row[column] = str(int(row[column]) + 30 * turn)
                    turn = -turn
            return rows
        plain = self.baseline_fit("plain")
        alternated = self.baseline_fit("alternated", change_telemetry=alternate)
        self.assertAlmostEqual(alternated["rpm_per_v"], plain["rpm_per_v"], delta=plain["rpm_per_v"] * 0.002)

    def test_an_unsettled_or_aborted_dwell_is_left_out(self):
        # The top target's dwells flagged unsettled, the next one's aborted: two targets fewer settled.
        plain = self.baseline_fit("plain_flags")
        dwells = [window for window in self.base.windows if window.kind == "dwell" and window.leg in ("up", "down")]
        targets = sorted({window.target_rpm for window in dwells})

        def flag(row):
            if row["kind"] != "dwell" or row["target_rpm"] == "":
                return
            word = {targets[-1]: "unsettled", targets[-2]: "aborted"}.get(int(row["target_rpm"]))
            if word:
                # points.csv's flags are separated by semicolons; the top point already has one.
                row["flags"] = ";".join(part for part in (row["flags"], word) if part)
        flagged = self.baseline_fit("flagged", change_points=flag)
        self.assertEqual(flagged["settled"], plain["settled"] - 2)

    def test_a_dry_run_baseline_measures_nothing(self):
        # Its speeds are the simulated motor's, made from the kv it was given, and its telemetry's
        # throttle stays at zero.
        setup = dataclasses.replace(fake_experiment.baseline_setup(quiet_setup()), dry_run=True)
        made = fake_experiment.make_experiment(self.folder, setup)
        experiment = analyze.analyze([made.folder]).experiments[0][0]
        fit = analyze.kv_fit(experiment)
        self.assertIsNone(fit["rpm_per_v"])
        self.assertEqual(fit["points"], 0)
        self.assertIn("dry run", fit["reason"])
        self.assertTrue(analyze.kv_words(fit).startswith("not worked out: a dry run"))


class MissingParts(Temporary):
    """**Missing parts give empty columns and no charts for them, never errors.**"""

    def analyze_and_write(self, made, name):
        analysis = analyze.analyze([made.folder])
        experiment, outcome = analysis.experiments[0]
        written = analyze.write_outputs(analysis, os.path.join(self.folder, name))
        self.assertEqual(len(written), 7)
        return experiment, outcome

    def test_no_cell_wake_vibration_or_esc_telemetry(self):
        made = fake_experiment.make_experiment(self.folder, quiet_setup(cell=False, wake=False, esc_telemetry=False))
        experiment, outcome = self.analyze_and_write(made, "bare")
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        for row in experiment.rows:
            self.assertEqual(row.recomputed["samples"], 0)
            for quantity in ("thrust_g", "cell_mean", "wake_pa", "esc_temperature_c", "vibration_x_mg"):
                self.assertIsNone(row.recomputed[quantity], f"{row.label} {quantity}")
                self.assertIsNone(row.board[quantity], f"{row.label} {quantity}")
            self.assertIsNone(row.derived.get("thrust_zero_line_g"))
        titles = [title for title, _, _ in analyze.experiment_charts(experiment, None, [0])]
        self.assertEqual(titles, ["Electrical power against speed",
                                  "The bottom microphone's A-weighted level against speed"])

    def test_a_cell_never_calibrated(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "uncalibrated"), quiet_setup(calibrated=False))
        experiment, outcome = self.analyze_and_write(made, "uncalibrated_report")
        self.assertEqual(outcome["verdict"], "passed")
        dwells = [row for row in experiment.rows if row.kind == "dwell"]
        for row in dwells:
            self.assertIsNotNone(row.recomputed["cell_mean"], row.label)
            self.assertIsNone(row.recomputed["thrust_g"], row.label)

    def test_microphones_left_out(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "top_only"), quiet_setup(microphones=("top",)))
        experiment, outcome = self.analyze_and_write(made, "top_only_report")
        self.assertEqual(outcome["verdict"], "passed")
        titles = [title for title, _, _ in analyze.experiment_charts(experiment, None, [0])]
        self.assertIn("The top microphone's A-weighted level against speed", titles)
        self.assertFalse(any("plane" in title or "bottom" in title for title in titles))


class ReportFolder(Temporary):
    """**The report folder holds its HTML, CSV and JSON**, and the exit status says how it went."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup()
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, cls.printed = run_main([cls.made.folder, cls.base.folder, "--out", cls.out])

    def test_the_deltas_against_the_base(self):
        # A propeller against its baseline: each settled point's thrust and power less the base's at
        # its speed, in deltas.csv, analysis.json and the report.
        with open(os.path.join(self.out, "deltas.csv"), newline="") as file:
            rows = list(csv.DictReader(file))
        self.assertTrue(rows)
        self.assertTrue(all(row["experiment"] == self.made.id and row["base"] == self.base.id for row in rows))
        compared = [row for row in rows if row["note"] != "no_base"]
        self.assertTrue(compared)
        for row in compared:
            self.assertAlmostEqual(float(row["delta"]), float(row["value"]) - float(row["base_value"]), delta=1e-6)
        for row in rows:
            if row["note"] == "no_base":
                self.assertEqual(row["delta"], "")
        thrust = [row for row in compared if row["quantity"] == "thrust_g"]
        self.assertTrue(thrust and all(row["delta_percent"] != "" for row in thrust))
        # The power less the ESC's idle draw beside the power, each in W with its percentage.
        for quantity in ("power_w", "power_less_idle_w"):
            power = [row for row in compared if row["quantity"] == quantity]
            self.assertEqual(len(power), len(thrust), quantity)
            self.assertTrue(all(row["unit"] == "W" and row["delta_percent"] != "" for row in power), quantity)
        sound = [row for row in compared if row["quantity"].startswith("sound_")]
        self.assertTrue(all(row["delta_percent"] == "" for row in sound))
        with open(os.path.join(self.out, "analysis.json")) as file:
            document = json.load(file)
        made = [entry for entry in document["experiments"] if entry["summary"]["experiment"] == self.made.id][0]
        self.assertEqual(len(made["deltas"]), len(rows))
        with open(os.path.join(self.out, "report.html")) as file:
            self.assertIn("Against the base", file.read())

    def test_kv_from_the_baseline(self):
        # The fake's baseline turns at its targets with the throttle round(0.084 × target), its
        # supply in the INA226's steps (fake_experiment.py, choose_values and the lines), so its kv
        # is worked out here from those numbers alone: the slope through the origin over the upper
        # half of its settled targets. The propeller has none; experiments.csv and the report carry it.
        per_target = {}
        for window in self.base.windows:
            if window.kind != "dwell" or window.leg not in ("up", "down"):
                continue
            volts = window.bus * analyze.BUS_VOLTS_PER_STEP
            applied = round(window.target_rpm * 0.084) / 1999 * volts
            per_target.setdefault(window.target_rpm, []).append(applied)
        points = sorted((sum(values) / len(values), target) for target, values in per_target.items())
        points.sort(key=lambda point: point[1])
        upper = points[len(points) // 2:]
        expected = sum(applied * target for applied, target in upper) / sum(applied * applied for applied, _ in upper)
        with open(os.path.join(self.out, "analysis.json")) as file:
            document = json.load(file)
        by_id = {entry["summary"]["experiment"]: entry for entry in document["experiments"]}
        fit = by_id[self.base.id]["kv"]
        self.assertAlmostEqual(fit["rpm_per_v"], expected, delta=expected * 0.002)
        self.assertEqual(fit["settled"], len(points))
        self.assertEqual(fit["points"], len(upper))
        self.assertEqual(fit["ran_with"], 2900.0)
        self.assertEqual(fit["kv_source"], "nominal")
        self.assertAlmostEqual(fit["difference_percent"], (fit["rpm_per_v"] - 2900.0) / 2900.0 * 100.0, delta=1e-9)
        self.assertIsNone(by_id[self.made.id]["kv"])
        with open(os.path.join(self.out, "experiments.csv"), newline="") as file:
            rows = {row["experiment"]: row for row in csv.DictReader(file)}
        self.assertAlmostEqual(float(rows[self.base.id]["kv_rpm_per_v"]), fit["rpm_per_v"], delta=0.01)
        self.assertEqual(rows[self.base.id]["kv_points"], str(len(upper)))
        self.assertEqual(rows[self.made.id]["kv_rpm_per_v"], "")
        with open(os.path.join(self.out, "report.html")) as file:
            page = file.read()
        self.assertIn(f"{fit['rpm_per_v']:,.0f} RPM/V, over the upper {len(upper)} of its {len(points)} settled points",
                      page)

    def test_an_experiment_against_itself_has_no_delta(self):
        analysis = analyze.analyze([self.made.folder])
        experiment = analysis.experiments[0][0]
        deltas = analyze.base_deltas(experiment, experiment)
        self.assertTrue(deltas)
        for entry in deltas:
            self.assertEqual(entry["note"], "")
            self.assertAlmostEqual(entry["delta"], 0.0, delta=1e-9)

    def test_the_folder_s_files(self):
        self.assertEqual(self.status, 0)
        self.assertEqual(sorted(os.listdir(self.out)), sorted(["report.html", "points.csv", "experiments.csv", "check.csv",
                                                              "recordings.csv", "deltas.csv", "analysis.json"]))
        with open(os.path.join(self.out, "analysis.json")) as file:
            document = json.load(file)
        self.assertEqual(document["analyzer"]["version"], analyze.VERSION)
        self.assertEqual(document["analyzer"]["settings"]["relative_tolerance"], 1e-4)
        self.assertEqual(len(document["experiments"]), 2)
        with open(os.path.join(self.out, "points.csv"), newline="") as file:
            rows = list(csv.DictReader(file))
        self.assertEqual(len(rows), 2 * len(self.made.windows))
        with open(os.path.join(self.out, "experiments.csv"), newline="") as file:
            self.assertEqual(len(list(csv.DictReader(file))), 2)
        with open(os.path.join(self.out, "check.csv"), newline="") as file:
            verdicts = {row["verdict"] for row in csv.DictReader(file)}
        # Both empty: a part the fake leaves out, the vibration sensor, consistent and counted apart.
        self.assertEqual(verdicts, {"agrees", "both empty"})

    def test_the_page_is_self_contained(self):
        with open(os.path.join(self.out, "report.html")) as file:
            page = file.read()
        self.assertTrue(page.startswith("<!doctype html>"))
        self.assertGreaterEqual(page.count("<svg"), 4)
        self.assertNotIn("<script", page)
        self.assertNotIn("<link", page)
        self.assertNotIn('src="http', page)
        # The operator's text is text: the description's quotes escaped, not markup.
        self.assertIn("&quot;fake&quot;", page)

    def test_the_base_is_drawn_beside(self):
        with open(os.path.join(self.out, "report.html")) as file:
            page = file.read()
        self.assertIn(f"base {self.base.id}", page)
        self.assertIn("drawn in grey", page)

    def test_a_base_not_among_the_inputs_is_named(self):
        analysis = analyze.analyze([self.made.folder])
        experiment, _ = analysis.experiments[0]
        self.assertEqual(experiment.base, self.base.id)
        summary = analyze.experiment_summary(experiment, analysis.experiments[0][1], {experiment.id})
        page = analyze.report_html(analysis, [summary])
        self.assertIn("not among the inputs: not drawn", page)

    def test_the_base_option(self):
        analysis = analyze.analyze([self.made.folder, self.base.folder], base=self.base.id)
        sources = {experiment.id: (experiment.base, experiment.base_source) for experiment, _ in analysis.experiments}
        self.assertEqual(sources[self.made.id], (self.base.id, "--base"))
        self.assertEqual(sources[self.base.id], (None, None))

    def test_a_failed_check_exits_one(self):
        folder = self.copy_of(self.made, "failed")
        rewrite_points(folder, lambda row: row.update(rpm="1") if is_second_point(row) else None)
        status, printed = run_main([folder, "--out", os.path.join(self.folder, "failed_report")])
        self.assertEqual(status, 1)
        self.assertIn(f"{SECOND_POINT}: rpm", printed)

    def test_nothing_to_analyze_exits_four(self):
        # Not 2, which argparse gives a command-line mistake.
        empty = os.path.join(self.folder, "empty")
        os.makedirs(empty)
        status, _ = run_main([empty, "--out", os.path.join(self.folder, "none")])
        self.assertEqual(status, analyze.EXIT_NOTHING)
        self.assertEqual(status, 4)

    def test_a_command_line_mistake_exits_two(self):
        status, _ = run_main([self.made.folder, "--thrust", "20"])
        self.assertEqual(status, analyze.EXIT_USAGE)

    def test_an_output_folder_that_would_overwrite_an_input_is_refused(self):
        # The experiment's own folder (its points.csv would be the analyzer's), one inside it, and
        # one holding it are each a command-line mistake, and nothing is written.
        holding = os.path.dirname(self.made.folder)
        for out in (self.made.folder, os.path.join(self.made.folder, "analysis"), holding):
            before = sorted(os.listdir(self.made.folder))
            status, _ = run_main([self.made.folder, "--out", out])
            self.assertEqual(status, analyze.EXIT_USAGE, out)
            self.assertEqual(sorted(os.listdir(self.made.folder)), before, out)
        self.assertIsNone(analyze.output_refusal(self.out, [self.made.folder]))

    def test_an_earlier_output_is_not_an_experiment(self):
        # The report folder holds a points.csv of its own: walking a folder that holds it, the
        # analyzer leaves it out, and still finds the experiments beside it.
        parent = os.path.join(self.folder, "walked")
        shutil.copytree(self.out, os.path.join(parent, "report"))
        shutil.copytree(self.made.folder, os.path.join(parent, self.made.id))
        inputs = analyze.find_inputs([parent])
        self.assertEqual([files.leaf for files in inputs.experiments], [self.made.id])
        self.assertTrue(any("the analyzer's own output" in note for note in inputs.notes))
        inputs.close()


class LooseRecordings(Temporary):
    """**Loose WAV files give their levels and spectra only.**"""

    def test_a_microphone_s_file(self):
        path = os.path.join(self.folder, "31_bottom.wav")
        fake_experiment.write_audio(path, tone(1000.0, 42_042.6, seconds=2.0))
        analysis = analyze.analyze([path])
        self.assertEqual(analysis.experiments, [])
        record = analysis.recordings[0]
        self.assertAlmostEqual(record["a_weighted_db"], 73.9794, delta=0.002)
        frequencies = record["spectrum"]["frequencies_hz"]
        peak = frequencies[int(numpy.argmax(record["spectrum"]["levels_db"]))]
        self.assertLess(abs(peak - 1000.0), 12.0)
        out = os.path.join(self.folder, "loose_report")
        analyze.write_outputs(analysis, out)
        with open(os.path.join(out, "report.html")) as file:
            self.assertIn("Loose recordings", file.read())

    def test_a_vibration_file(self):
        frames = 1880
        swing = 100 * numpy.sin(numpy.arange(frames) / 5.0)
        axes = [numpy.round(swing + offset).astype(numpy.int64) for offset in (0, 0, 2048)]
        counter = numpy.arange(frames) + 65_000
        counter[1000:] += 3  # three samples lost, and the counter wraps past 65,535
        path = os.path.join(self.folder, "32_vibration.wav")
        fake_experiment.write_vibration(path, axes, counter, 1880.0)
        analysis = analyze.analyze([path])
        record = analysis.recordings[0]
        self.assertEqual(record["kind"], "vibration")
        self.assertEqual(record["vibration_lost"], 3)
        self.assertAlmostEqual(record["vibration_z_mg"], float(numpy.std(axes[2])) / 2048 * 1000, delta=1e-9)
        # Each axis's mean in g, gravity's share: z lies at +1 g, x and y at 0, as mounted.
        for name, values in zip(("x", "y", "z"), axes):
            self.assertAlmostEqual(record[f"vibration_{name}_mean_g"], float(numpy.mean(values)) / 2048, delta=1e-12)
        self.assertAlmostEqual(record["vibration_z_mean_g"], 1.0, delta=0.01)
        self.assertAlmostEqual(record["vibration_x_mean_g"], 0.0, delta=0.01)
        # The same numbers in recordings.csv and in the report's table of vibration files.
        out = os.path.join(self.folder, "vibration_report")
        analyze.write_outputs(analysis, out)
        with open(os.path.join(out, "recordings.csv"), newline="") as file:
            row = list(csv.DictReader(file))[0]
        self.assertAlmostEqual(float(row["vibration_z_mean_g"]), record["vibration_z_mean_g"], delta=1e-6)
        self.assertEqual(row["vibration_lost"], "3")
        with open(os.path.join(out, "report.html")) as file:
            report = file.read()
        self.assertIn("Mean z (g)", report)
        self.assertIn("The vibration files", report)

    def test_a_file_whose_header_gives_no_rate(self):
        # The review found one such loose file stopping the whole run, no report written.
        broken = os.path.join(self.folder, "rate0.wav")
        fake_experiment.write_audio(broken, [0, 100, -100, 50] * 1000)
        with open(broken, "r+b") as file:
            file.seek(24)
            file.write(struct.pack("<I", 0))
        good = os.path.join(self.folder, "good.wav")
        fake_experiment.write_audio(good, tone(1000.0, 42_042.6, seconds=2.0))
        out = os.path.join(self.folder, "rate0_report")
        status, _ = run_main([broken, good, "--out", out])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertTrue(os.path.exists(os.path.join(out, "report.html")))
        analysis = analyze.analyze([broken, good])
        self.assertTrue(any("its header gives 0 frames a second" in problem for problem in analysis.problems))
        levels = {record["name"]: record.get("a_weighted_db") for record in analysis.recordings}
        self.assertAlmostEqual(levels["good.wav"], 73.9794, delta=0.002)

    def test_the_header_s_rules(self):
        path = os.path.join(self.folder, "header.wav")
        fake_experiment.write_audio(path, tone(1000.0, 1000.0, seconds=0.1))
        with open(path, "rb") as file:
            data = file.read()
        wav = analyze.read_wav(data)
        self.assertEqual((wav.data_offset, wav.channels, wav.bits, wav.rate_hz, wav.frames), (512, 1, 24, 48_000, 4_800))
        # A file cut short: its data chunk says more than it holds, and is read as far as it goes.
        cut = analyze.read_wav(data[:512 + 3 * 100 + 2])
        self.assertEqual(cut.frames, 100)
        self.assertTrue(cut.notes)
        with self.assertRaises(ValueError):
            analyze.read_wav(b"RIFX" + data[4:])
        self.assertEqual(struct.unpack_from("<I", data, 508)[0], 3 * 4_800)


def without_boot_rows(rows):
    """events.csv without the recovery's `boot` rows and the retries: what a file says when it
    cannot say where a boot began."""
    return [row for row in rows if row[2] != "boot" and "kind=retry" not in row[3]]


def append_a_boot_that_found_nothing_left_to_run(folder, retry_us, lines=8):
    """**A second boot whose retry found every window kept**, appended to a finished experiment:
    a few idle lines, written while its folder was open -- the experiment's own first lines moved
    to `retry_us`, every time column with them and `sequence` counted again from its boot -- then
    the recovery's rows, the retry that says nothing was left to run, and `done`. It writes no
    row, as the crate's sequence.rs is done at once."""
    identifier = os.path.basename(folder)

    def boot_2_lines(rows):
        header = rows[0]
        timed = [header.index(name) for name in ("time_us", "cell_time_us", "ina226_time_us", "esc_time_us")]
        time, sequence = header.index("time_us"), header.index("sequence")
        shift = retry_us - int(rows[1][time])
        moved = []
        for row in rows[1:1 + lines]:
            row = list(row)
            for column in timed:
                row[column] = str(int(row[column]) + shift) if row[column] else ""
            # The board's line count is its period's number since boot.
            row[sequence] = str(int(row[time]) // fake_experiment.LINE_PERIOD_US)
            moved.append(row)
        return rows + moved

    def boot_2_events(rows):
        return rows + [
            ["1200000", "", "boot", f"boot protocol=1 firmware={fake_experiment.FIRMWARE} reset_reason=brownout"],
            ["1300000", "", "event", f"event time_us=1300000 kind=interrupted text={identifier}"],
            [str(retry_us - 100_000), "browser1", "command", f"experiment retry id={identifier} inspected=yes"],
            [str(retry_us), "", "event", f"event time_us={retry_us} kind=retry text=nothing left to run, the silence "
                                         "after kept, after a reset"],
            [str(retry_us + 200_000), "", "event", f"event time_us={retry_us + 200_000} kind=done text={identifier}"]]

    rewrite_rows(os.path.join(folder, "telemetry.csv"), boot_2_lines)
    rewrite_rows(os.path.join(folder, "events.csv"), boot_2_events)


class Boots(Temporary):
    """**A reset in mid-experiment, then Retry by id** (fake_experiment.make_reset_experiment):
    boot 2's times are its own uptime, and neither telemetry.csv nor points.csv names a boot. Each
    window must be worked out from its own boot's lines or not at all, and a boot's first zero
    from none, as the board begins each boot without one. Boot 1 here runs the silence, the zero
    before and two up points, its last line a second after the second point's end."""

    def reset(self, name, completed, retry_s, lose_closing_lines=False):
        return fake_experiment.make_reset_experiment(os.path.join(self.folder, name), quiet_setup(), completed,
                                                     round(retry_s * 1e6), lose_closing_lines)

    def assert_placed_in_their_boots(self, experiment, made):
        """Each window placed in its own boot's run of lines, or in none."""
        rows = {row.label: row for row in experiment.rows}
        runs = len(experiment.telemetry.segments)
        for window, boot in zip(made.windows, made.boots):
            row = rows[window.label()]
            if row.segment is not None:
                self.assertEqual(row.segment, boot if runs > 1 else 0, window.label())

    def test_the_clock_going_back_in_both_files(self):
        # Retry 30 s into boot 2: its lines and its first window come before boot 1's last ones.
        # Boot 2's first zero is reckoned from none, which the retry says, and, without it, the
        # clock going back between boot 1's last zero and it.
        made = self.reset("both_go_back", 4, 30)
        self.assertLess(made.windows[4].start_us, made.windows[3].start_us)
        for events in ("as written", "without its boot and retry rows"):
            if events != "as written":
                rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertEqual(len(experiment.telemetry.segments), 2, events)
            self.assert_placed_in_their_boots(experiment, made)
            self.assertEqual(outcome["verdict"], "passed", events)
            self.assertEqual(outcome["windows_worked_out"], len(made.windows), events)

    def test_the_clock_going_back_in_telemetry_alone(self):
        # Retry 44 s into boot 2: its lines start before boot 1's last line, but its first window
        # opens after boot 1's last one did, so points.csv's times never go back -- the review's
        # case, where boot 2's windows were worked out from boot 1's lines. The two windows
        # overlap, which no boot's do: they are two boots', even with no retry in events.csv to
        # say where boot 2 begins.
        made = self.reset("telemetry_alone", 4, 44)
        last_of_boot_1, first_of_boot_2 = made.windows[3], made.windows[4]
        self.assertGreater(first_of_boot_2.start_us, last_of_boot_1.start_us)
        self.assertLess(first_of_boot_2.start_us, last_of_boot_1.end_us)
        for events in ("as written", "without its boot and retry rows"):
            if events != "as written":
                rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertEqual(len(experiment.telemetry.segments), 2, events)
            self.assert_placed_in_their_boots(experiment, made)
            self.assertEqual(outcome["disagreements"], [], events)
            self.assertEqual(outcome["verdict"], "passed", events)

    def test_the_retry_names_the_boot_s_first_window(self):
        # Retry 47.5 s into boot 2: its first window opens after boot 1's last one ended, and
        # both boots' lines could hold it. events.csv's retry names the sweep and attempt it ran,
        # which places it. Without the boot and retry rows it is not checked, nor what is
        # reckoned from it, and nothing disagrees.
        made = self.reset("retry_names", 4, 47.5)
        self.assertGreater(made.windows[4].start_us, made.windows[3].end_us)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assert_placed_in_their_boots(experiment, made)
        self.assertEqual(outcome["verdict"], "passed")
        rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assert_placed_in_their_boots(experiment, made)
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "partly checked")
        first = [row for row in experiment.rows if row.label == "sweep 1, attempt 2, the zero before"][0]
        self.assertIsNone(first.segment)
        self.assertIn("the boots cannot be told apart", first.placement)

    def test_clocks_that_run_on(self):
        # Retry 80 s into boot 2, later than boot 1 ran: telemetry.csv's clock never goes back, and
        # the lines are one run. Boot 2's first zero is reckoned from none, which its retry says;
        # without the retry, the gap in the lines before it says a boot may lie there: unknown.
        made = self.reset("run_on", 4, 80)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(len(experiment.telemetry.segments), 1)
        self.assertEqual(outcome["verdict"], "passed")
        rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "partly checked")
        self.assertTrue(any("lines are missing between it and the last zero" in reason
                            for reason in outcome["not_checked"]))

    def test_a_zero_whose_closing_lines_were_lost(self):
        # The reset fell between the zero before's points.csv row and its lines, which the board
        # appends apart: that zero is not checked, nor are the numbers reckoned from it; the rest
        # is. The review found the whole check failing on this.
        for name, retry_s in (("lost_and_back", 15), ("lost_and_run_on", 40)):
            made = self.reset(name, 2, retry_s, lose_closing_lines=True)
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertFalse(any("the analyzer failed" in problem for problem in experiment.problems), name)
            self.assertEqual(outcome["disagreements"], [], name)
            self.assertEqual(outcome["verdict"], "partly checked", name)
            zero = [row for row in experiment.rows if row.label == "sweep 1, the zero before"][0]
            self.assertFalse(zero.worked_out, name)
            self.assertEqual(outcome["windows_worked_out"], len(made.windows) - 1, name)

    def test_the_review_s_splice(self):
        # The review's evidence: one boot's files cut as up point 3 began, the rest moved 6 s
        # earlier as a second boot, so the clock goes back in telemetry.csv and not in points.csv,
        # with no boot or retry row in events.csv. It found 11 disagreements on correct numbers.
        # Boot 2 here begins with a dwell, which the crate never writes: its windows are placed
        # in their boot and worked out from its lines, and what they would reckon from a zero of
        # the boot before is not checked, as the board begins each boot without one.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "splice"), quiet_setup())
        third = made.windows[4]
        shift_us, lines_from_us = 6_000_000, third.start_us - 1_000_000

        def splice_lines(rows):
            time = rows[0].index("time_us")
            timed = [rows[0].index(name) for name in ("time_us", "cell_time_us", "ina226_time_us", "esc_time_us")]
            boot_2 = []
            for row in rows[1:]:
                if int(row[time]) >= lines_from_us:
                    row = list(row)
                    for column in timed:
                        row[column] = str(int(row[column]) - shift_us) if row[column] else ""
                    boot_2.append(row)
            return [rows[0]] + [row for row in rows[1:] if int(row[time]) <= third.start_us] + boot_2

        def splice_windows(rows):
            start, end = rows[0].index("start_us"), rows[0].index("end_us")
            for row in rows[1:]:
                if int(row[start]) >= third.start_us:
                    row[start], row[end] = str(int(row[start]) - shift_us), str(int(row[end]) - shift_us)
            return rows

        rewrite_rows(os.path.join(made.folder, "telemetry.csv"), splice_lines)
        rewrite_rows(os.path.join(made.folder, "points.csv"), splice_windows)
        rewrite_rows(os.path.join(made.folder, "index.csv"), splice_windows)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(len(experiment.telemetry.segments), 2)
        self.assertEqual(outcome["disagreements"], [])
        rows = {row.label: row for row in experiment.rows}
        self.assertEqual(rows["sweep 1, up leg, point 2 (4000 RPM)"].segment, 0)
        moved = rows[third.label()]
        self.assertEqual(moved.segment, 1)
        self.assertIsInstance(moved.recomputed["power_w"], float)
        self.assertIsInstance(moved.recomputed["thrust_g"], analyze.NotChecked)
        self.assertIn("no zero of its own boot", moved.recomputed["thrust_g"].reason)

    def test_lines_dropped_are_counted_within_each_boot(self):
        # The sequence starts again at a boot, which drops no line.
        made = self.reset("dropped", 4, 30)
        experiment, _ = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(experiment.telemetry.dropped_lines(), 0)

    def test_a_retry_s_words(self):
        self.assertEqual(analyze.retry_beginning("event time_us=5 kind=retry text=sweep 2 of 3, attempt 2, after a "
                                                 "reset"), ("sweep", 2, 2))
        self.assertEqual(analyze.retry_beginning("event time_us=5 kind=retry text=the silence first, as none was "
                                                 "kept"), ("silence",))
        self.assertEqual(analyze.retry_beginning("event time_us=5 kind=retry text=the silence after, as none was "
                                                 "kept, after a reset"), ("silence_after",))
        self.assertEqual(analyze.retry_beginning("event time_us=5 kind=retry text=nothing left to run, the silence "
                                                 "after kept, after a reset"), ("nothing",))
        self.assertIsNone(analyze.retry_beginning("event time_us=5 kind=retry text=again"))

    def test_a_reset_in_the_silence_after(self):
        # Boot 1 runs every window but the silence after, its last line a second after the zero
        # after; Retry by id, 30 s into boot 2, records the silence after alone, the ESC never
        # armed, reckoned from no zero, and compares it with boot 1's silence: a room 4 dB louder
        # at the bottom is flagged by boot 2, as the board flags it against config.json's levels.
        for name, change in (("silence_after_steady", {}), ("silence_after_louder", {"bottom": 4.0})):
            made = fake_experiment.make_reset_experiment(os.path.join(self.folder, name),
                                                         quiet_setup(room_change_db=change), 13, 30_000_000)
            self.assertEqual([window.kind for window, boot in zip(made.windows, made.boots) if boot == 1],
                             ["silence_after"], name)
            with open(os.path.join(made.folder, "events.csv"), newline="") as file:
                texts = [row["text"] for row in csv.DictReader(file)]
            self.assertIn("event time_us=30000000 kind=retry text=the silence after, as none was kept, after a reset",
                          texts, name)
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertEqual(len(experiment.telemetry.segments), 2, name)
            self.assert_placed_in_their_boots(experiment, made)
            self.assertEqual(outcome["windows_worked_out"], len(made.windows), name)
            self.assertEqual(experiment.problems, [], name)
            self.assertEqual(outcome["verdict"], "passed", name)
            silence_after = [row for row in experiment.rows if row.kind == "silence_after"][0]
            self.assertIn(silence_after.number, experiment.boot_starts, name)
            self.assertIsNone(silence_after.recomputed["thrust_g"], name)
            self.assertEqual("room_changed" in silence_after.flags, bool(change), name)
            self.assertEqual(outcome["room"]["changed"], ["bottom"] if change else [], name)

    def test_a_silence_after_resumed_from_a_config_json_without_room_noise(self):
        # Begun on a firmware without room_noise and interrupted after its last sweep, then
        # retried on one with the silence after: Retry by id reads no level of the silence back,
        # so the board compares nothing, flags nothing, warns of nothing and works no floor,
        # though points.csv's two silences are 4 dB apart at the bottom. The board was right: the
        # check agrees with it and says why, and the report still tells of the change it sees.
        made = fake_experiment.make_reset_experiment(os.path.join(self.folder, "older_config"),
                                                     quiet_setup(room_change_db={"bottom": 4.0}), 13, 30_000_000)

        def without_the_flag(row):
            if row["kind"] == "silence_after":
                row["flags"] = ";".join(word for word in row["flags"].split(";") if word and word != "room_changed")

        def without_the_warning(rows):
            return [row for row in rows if not any("code=room_changed" in cell for cell in row)]

        rewrite_points(made.folder, without_the_flag)
        rewrite_rows(os.path.join(made.folder, "events.csv"), without_the_warning)
        path = os.path.join(made.folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        for member in ("silence_dba", "floor_dba"):
            config["room_noise"][member] = {position: None for position in analyze.POSITIONS}
        with open(path, "w") as file:
            json.dump(config, file, indent=2)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "passed")
        entries = [entry for entry in outcome["comparisons"] if entry["quantity"] == "flags (room_changed)"]
        self.assertEqual([(entry["points_csv"], entry["recomputed"], entry["verdict"]) for entry in entries],
                         [(False, False, "agrees")])
        self.assertIn("config.json's room_noise holds no level of the silence at bottom", entries[0]["reason"])
        self.assertEqual(outcome["room"]["changed"], ["bottom"])
        # The same files with config.json's levels of the silence back: the board had them, so its
        # missing flag is a disagreement.
        config["room_noise"]["silence_dba"] = {"top": None, "plane": None, "bottom": 40.0}
        with open(path, "w") as file:
            json.dump(config, file, indent=2)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(outcome["verdict"], "failed")
        self.assertEqual([entry["quantity"] for entry in outcome["disagreements"]], ["flags (room_changed)"])

    def test_a_retry_that_found_nothing_left_to_run(self):
        # A reset after the silence after's config.json said it was kept: Retry by id finds
        # nothing left to run. Its boot writes a few idle lines while its folder is open, its clock
        # gone back, and no row: the silence after, the last row, is still placed in boot 1, as
        # the retry says that boot wrote no window. Without the retry, two boots' lines could hold
        # it, and it is not checked.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "nothing_left"), quiet_setup())
        append_a_boot_that_found_nothing_left_to_run(made.folder, 30_000_000)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(len(experiment.telemetry.segments), 2)
        self.assert_placed_in_their_boots(experiment, made)
        self.assertEqual(outcome["windows_worked_out"], len(made.windows))
        self.assertEqual(outcome["verdict"], "passed")
        self.assertTrue(any("which found nothing left to run" in note for note in experiment.notes), experiment.notes)
        rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(outcome["disagreements"], [])
        silence_after = [row for row in experiment.rows if row.kind == "silence_after"][0]
        self.assertIsNone(silence_after.segment)
        self.assertEqual(outcome["verdict"], "partly checked")


class FileChecks(Temporary):
    """**Each file's header and format, and what the folder holds**: a column missing or renamed, a
    config.json still `.new`, an empty file, a row without its window, a vibration or audio file
    in another format. Each is a file problem that names it, never a crash, and what it holds back
    is not checked, never passed."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(cls.folder, quiet_setup(vibration=True))

    def test_a_column_missing_from_points_csv(self):
        # The review's case: points.csv without power_w passed as trusted, exit status 0.
        folder = self.copy_of(self.made, "no_power")
        rewrite_rows(os.path.join(folder, "points.csv"),
                     lambda rows: [[cell for name, cell in zip(rows[0], row) if name != "power_w"] for row in rows])
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertIn("points.csv lacks the column(s) protocol.md gives it: power_w", experiment.problems)
        self.assertEqual(outcome["verdict"], "partly checked")
        self.assertIn("power_w: points.csv has no power_w column", outcome["not_checked"])
        status, _ = run_main([folder, "--out", os.path.join(self.folder, "no_power_report")])
        self.assertEqual(status, analyze.EXIT_FAILED)

    def test_a_renamed_column(self):
        folder = self.copy_of(self.made, "renamed")
        rewrite_rows(os.path.join(folder, "telemetry.csv"),
                     lambda rows: [["cell_counts" if name == "cell_raw" else name for name in rows[0]]] + rows[1:])
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertIn("telemetry.csv lacks the column(s) protocol.md gives it: cell_raw", experiment.problems)
        self.assertIn("telemetry.csv has column(s) protocol.md does not give it: cell_counts", experiment.problems)
        # The cell's numbers cannot be worked out without their column: not checked.
        self.assertEqual(outcome["disagreements"], [])
        self.assertIn("cell_mean: telemetry.csv has no cell_raw column", outcome["not_checked"])

    def test_config_json_still_new(self):
        # A power cut between config.json.new's write and its rename, the folder copied before the
        # boot that finishes it: still an experiment, read from config.json.new and named once,
        # its recordings never taken for loose ones.
        folder = self.copy_of(self.made, "still_new")
        os.rename(os.path.join(folder, "config.json"), os.path.join(folder, "config.json.new"))
        analysis = analyze.analyze([os.path.dirname(folder)])
        self.assertEqual(len(analysis.experiments), 1)
        self.assertEqual(analysis.recordings, [])
        experiment, outcome = analysis.experiments[0]
        self.assertEqual(experiment.config_source, "config.json.new")
        self.assertEqual([problem for problem in experiment.problems if "config.json" in problem],
                         ["config.json is missing: config.json.new read in its place, as a power cut came between its "
                          "write and its rename"])
        self.assertEqual(outcome["verdict"], "passed")

    def test_config_json_still_new_in_a_pack(self):
        folder = self.copy_of(self.made, "still_new_packed")
        os.rename(os.path.join(folder, "config.json"), os.path.join(folder, "config.json.new"))
        pack = os.path.join(self.folder, "still_new.zip")
        with zipfile.ZipFile(pack, "w") as archive:
            for walked, _, names in os.walk(folder):
                for name in names:
                    full = os.path.join(walked, name)
                    archive.write(full, self.made.id + "/" + os.path.relpath(full, folder).replace(os.sep, "/"))
        analysis = analyze.analyze([pack])
        self.assertEqual([experiment.config_source for experiment, _ in analysis.experiments], ["config.json.new"])
        self.assertEqual(analysis.recordings, [])

    def test_no_config_json_at_all(self):
        # Without it no calibration, pole pair or microphone offset is known: those numbers are
        # not checked, never compared with guesses.
        folder = self.copy_of(self.made, "no_config")
        os.remove(os.path.join(folder, "config.json"))
        analysis = analyze.analyze([os.path.dirname(folder)])
        self.assertEqual(analysis.recordings, [])
        experiment, outcome = analysis.experiments[0]
        self.assertIn("config.json is missing", experiment.problems)
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(outcome["verdict"], "partly checked")

    def test_an_empty_file(self):
        folder = self.copy_of(self.made, "empty_events")
        open(os.path.join(folder, "events.csv"), "w").close()
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertIn("events.csv is empty: not even its header", experiment.problems)

    def test_a_row_without_its_window(self):
        # The review found the whole check failing on one row whose end_us was empty.
        folder = self.copy_of(self.made, "no_window")
        rewrite_points(folder, lambda row: row.update(end_us="") if is_second_point(row) else None)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertFalse(any("the analyzer failed" in problem for problem in experiment.problems))
        row = [row for row in experiment.rows if row.label == SECOND_POINT][0]
        self.assertIn(f"points.csv row {row.number}: no window (start_us and end_us)", experiment.problems)
        self.assertEqual(outcome["disagreements"], [])
        self.assertIn("power_w: points.csv gives no window", outcome["not_checked"])

    def test_a_vibration_file_in_another_format(self):
        # A mono 24-bit file where the vibration's should be: a file problem naming the format,
        # and its numbers not checked for that reason, not for a missing file.
        folder = self.copy_of(self.made, "mono_vibration")
        shutil.copy(os.path.join(folder, "audio", "sweep1_up_02_bottom.wav"),
                    os.path.join(folder, "vibration", "sweep1_up_02.wav"))
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertIn("vibration/sweep1_up_02.wav: 1 channel(s) of 24 bits, format 1, where protocol.md's vibration "
                      "file is 4 channels of 16-bit PCM", experiment.problems)
        reasons = [entry["reason"] for entry in outcome["comparisons"]
                   if entry["where"] == SECOND_POINT and entry["quantity"] == "vibration_x_mg"]
        self.assertEqual(reasons, ["its file is not 4 channels of 16 bits"])

    def test_an_audio_file_at_another_rate(self):
        # The board's filter is for 48,000 a second: a file at another rate cannot check a level.
        folder = self.copy_of(self.made, "audio_rate")
        with open(os.path.join(folder, "audio", "sweep1_up_02_bottom.wav"), "r+b") as file:
            file.seek(24)
            file.write(struct.pack("<I", 44_100))
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertTrue(any(problem.startswith("audio/sweep1_up_02_bottom.wav: 1 channel(s) of 24 bits at 44100")
                            for problem in experiment.problems), experiment.problems)
        verdicts = [entry["verdict"] for entry in outcome["comparisons"]
                    if entry["where"] == SECOND_POINT and entry["quantity"] == "sound_bottom_dba"]
        self.assertEqual(verdicts, ["not checked"])


class Verdicts(Temporary):
    """**"Trusted" only when every number the files should give was compared and agrees**: a check
    that worked a window out from nothing is partly checked, exits 3, and the report says so."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(cls.folder, quiet_setup())

    def test_telemetry_cut_to_its_first_lines(self):
        # The review's case: telemetry.csv cut to its first 20 lines read "trusted", exit 0, with
        # 94 of its 105 "numbers compared" cells empty in both files.
        folder = self.copy_of(self.made, "cut")
        rewrite_rows(os.path.join(folder, "telemetry.csv"), lambda rows: rows[:21])
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(outcome["verdict"], "partly checked")
        self.assertEqual(outcome["windows_worked_out"], 0)
        self.assertGreater(outcome["both_empty"], 0)
        compared = [entry for entry in outcome["comparisons"] if entry["verdict"] in ("agrees", "disagrees")]
        self.assertEqual(outcome["compared"], len(compared))
        self.assertTrue(all(entry["points_csv"] is not None or entry["recomputed"] is not None for entry in compared))
        out = os.path.join(self.folder, "cut_report")
        status, printed = run_main([folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_PARTLY_CHECKED)
        self.assertNotIn("the board's numbers trusted", printed)
        with open(os.path.join(out, "report.html")) as file:
            page = file.read()
        self.assertNotIn("Trusted.", page)
        self.assertIn("Partly checked, not trusted.", page)

    def test_a_line_dropped_inside_a_window(self):
        # A line missing in a window, a gap in sequence: the board's means hold it and the file
        # does not, so that window is not checked, never disagreeing; later dwells are.
        folder = self.copy_of(self.made, "dropped")
        third = [window for window in self.made.windows if window.label() == "sweep 1, up leg, point 3 (5000 RPM)"][0]
        middle = (third.start_us + third.end_us) // 2

        def drop(rows):
            time = rows[0].index("time_us")
            dropped = [number for number, row in enumerate(rows[1:], start=1) if int(row[time]) >= middle][0]
            return rows[:dropped] + rows[dropped + 1:]

        rewrite_rows(os.path.join(folder, "telemetry.csv"), drop)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(outcome["disagreements"], [])
        self.assertEqual(experiment.telemetry.dropped_lines(), 1)
        rows = {row.label: row for row in experiment.rows}
        self.assertIsInstance(rows[third.label()].recomputed["power_w"], analyze.NotChecked)
        self.assertIn("lacks 1 line(s) about this window", rows[third.label()].recomputed["power_w"].reason)
        self.assertIsInstance(rows["sweep 1, up leg, point 4 (6000 RPM)"].recomputed["thrust_g"], float)
        self.assertEqual(outcome["verdict"], "partly checked")

    def test_rows_reckoned_from_a_zero_that_cannot_be_worked_out(self):
        # A line dropped inside the zero before: that zero is not worked out, so neither are the
        # thrust, idle draw and wake of the dwells reckoned from it -- not checked, where the
        # review found the whole check failing on arithmetic with an unknown zero -- while their
        # other numbers are, and the zero at the turn starts the leg after afresh.
        folder = self.copy_of(self.made, "zero_dropped")
        zero = [window for window in self.made.windows if window.kind == "zero_before"][0]
        middle = (zero.start_us + zero.end_us) // 2

        def drop(rows):
            time = rows[0].index("time_us")
            dropped = [number for number, row in enumerate(rows[1:], start=1) if int(row[time]) >= middle][0]
            return rows[:dropped] + rows[dropped + 1:]

        rewrite_rows(os.path.join(folder, "telemetry.csv"), drop)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertFalse(any("the analyzer failed" in problem for problem in experiment.problems))
        self.assertEqual(outcome["disagreements"], [])
        rows = {row.label: row for row in experiment.rows}
        first = rows["sweep 1, up leg, point 1 (3000 RPM)"]
        for quantity in ("thrust_g", "power_less_idle_w", "wake_pa"):
            self.assertIsInstance(first.recomputed[quantity], analyze.NotChecked, quantity)
            self.assertIn("the zero", first.recomputed[quantity].reason)
        self.assertIsInstance(first.recomputed["power_w"], float)
        self.assertIsInstance(rows["sweep 1, down leg, point 1 (6500 RPM)"].recomputed["thrust_g"], float)

    def test_an_offset_config_json_does_not_give(self):
        # points.csv took 0.4 dB off the top microphone's levels, and config.json holds the offsets
        # under a member the analyzer does not look for: every top level disagrees by 0.4 dB, and a
        # note names the offset that would explain it.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "offsets"), quiet_setup(microphones=("top",)))
        with open(os.path.join(made.folder, "config.json")) as file:
            config = json.load(file)
        config["calibration"]["swap_test"] = config["calibration"].pop("microphone_offsets_db")
        with open(os.path.join(made.folder, "config.json"), "w") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual({entry["quantity"] for entry in outcome["disagreements"]}, {"sound_top_dba"})
        self.assertTrue(any("consistent with an offset of +0.400 dB for the top microphone" in note
                            for note in experiment.notes), experiment.notes)


class Charts(Temporary):
    """**The base apart from the sweeps**: protocol.md's ninth and tenth sweeps fold into "later
    sweeps" in the muted ink, never a generated colour; the base, in grey as well, has marks of
    its own."""

    def test_the_base_is_drawn_apart_from_the_later_sweeps(self):
        base = analyze.group_style({"leg": "up", "colour": analyze.MUTED_INK, "base": True})
        later = analyze.group_style({"leg": "up", "colour": analyze.sweep_colour(9), "base": False})
        self.assertEqual(analyze.sweep_colour(9), analyze.MUTED_INK)
        self.assertEqual(analyze.sweep_colour(10), analyze.MUTED_INK)
        self.assertEqual(base["marker"], "none")
        self.assertEqual(later["marker"], "o")
        self.assertLess(base["linewidth"], later["linewidth"])

    def test_a_chart_with_a_base_draws(self):
        group = {"points": [(3000.0, 1.0, 1, False), (4000.0, 2.0, 2, False)], "leg": "up",
                 "colour": analyze.MUTED_INK, "legend": "base x", "base": True}
        later = dict(group, legend="later sweeps", base=False)
        svg = analyze.chart_against_speed([group, later], "Thrust (g)", False, 1)
        self.assertIn("base x", svg)
        self.assertIn("later sweeps", svg)


class RoomFloor(Temporary):
    """**The room, between the silence before the sweeps and the silence after them** (protocol.md,
    Steps): each microphone's level in both, their energy mean the room's floor that the level
    charts draw, and a change of more than 3 dB, which the board flags `room_changed`, the check
    holds to points.csv's levels, and the report says. The fake's silence after is the silence's
    own sound scaled, so the room changes by exactly what it was made to, and a steady one never
    changes by chance."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()

        def made(name, setup):
            return fake_experiment.make_experiment(os.path.join(cls.folder, name), setup)

        every = analyze.POSITIONS
        cls.steady = made("steady", fake_experiment.Setup())
        cls.bottom = made("bottom", fake_experiment.Setup(room_change_db={"bottom": 4.0}))
        cls.louder = made("louder", fake_experiment.Setup(room_change_db={position: 6.0 for position in every}))
        cls.quieter = made("quieter", fake_experiment.Setup(room_change_db={position: -6.0 for position in every}))
        cls.below = made("below", quiet_setup(room_change_db={"bottom": 2.9}))
        cls.above = made("above", quiet_setup(room_change_db={"bottom": 3.1}))
        cls.alone = made("alone", quiet_setup(closing_silence=False))

    def room_flag(self, outcome):
        """The check's entries for points.csv's `room_changed`."""
        return [entry for entry in outcome["comparisons"] if entry["quantity"] == "flags (room_changed)"]

    def silence_after(self, experiment):
        return [row for row in experiment.rows if row.kind == "silence_after"][0]

    def test_the_energy_mean(self):
        self.assertAlmostEqual(analyze.energy_mean_db([40.0, 40.0]), 40.0, delta=1e-12)
        # 10 lg((10^4 + 10^4.3) ÷ 2): 3 dB apart, the floor 1.754 dB above the quieter.
        self.assertAlmostEqual(analyze.energy_mean_db([40.0, 43.0]), 41.754, delta=0.001)
        self.assertAlmostEqual(analyze.energy_mean_db([65.0]), 65.0, delta=1e-12)
        self.assertAlmostEqual(analyze.energy_mean_db([None, 65.0]), 65.0, delta=1e-12)
        self.assertIsNone(analyze.energy_mean_db([]))
        self.assertIsNone(analyze.energy_mean_db([None, None]))

    def test_a_steady_room(self):
        experiment, outcome = analyze.analyze([self.steady.folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        room = outcome["room"]
        self.assertEqual((room["silences"], room["changed"]), (2, []))
        self.assertEqual(sorted(room["positions"]), sorted(analyze.POSITIONS))
        for position, levels in room["positions"].items():
            self.assertLess(abs(levels["change_db"]), 0.004, position)
            self.assertAlmostEqual(levels["floor_db"], levels["before_db"], delta=0.004, msg=position)
        entries = self.room_flag(outcome)
        self.assertEqual([(entry["where"], entry["points_csv"], entry["recomputed"], entry["verdict"])
                          for entry in entries], [("the silence after", False, False, "agrees")])
        summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
        self.assertIs(summary["room_changed"], False)
        self.assertEqual(analyze.room_column(summary), "steady")
        page = analyze.experiment_html(experiment, outcome, summary, None, [0])
        self.assertNotIn("banner room", page)
        self.assertIn("the energy mean of the two silences</dd>", page)

    def test_the_silence_after_is_disarmed_and_reckoned_from_the_zero_after(self):
        # The ESC disarmed in the pass of the zero after's row: no speed and no ESC packet in the
        # silence after, its lines idle; reckoned from that zero, as every row is from the last
        # one, its thrust is the cell's drift since -- none in the fake -- and its power less the
        # armed idle draw a little negative.
        experiment, outcome = analyze.analyze([self.steady.folder]).experiments[0]
        row = self.silence_after(experiment)
        for quantity in ("rpm", "esc_temperature_c"):
            self.assertIsNone(row.board[quantity], quantity)
            self.assertIsNone(row.recomputed[quantity], quantity)
        self.assertEqual(row.recomputed["thrust_g"], 0.0)
        self.assertLess(row.recomputed["power_less_idle_w"], 0.0)
        self.assertEqual(row.recomputed["wake_pa"], row.recomputed["wake_read_pa"])
        lines = experiment.telemetry
        inside = [number for number in range(lines.count)
                  if row.start_us <= lines.columns["time_us"][number] <= row.end_us]
        with open(os.path.join(self.steady.folder, "telemetry.csv"), newline="") as file:
            states = [line["state"] for line in csv.DictReader(file)]
        self.assertTrue(inside)
        self.assertEqual({states[number] for number in inside}, {"idle"})
        self.assertEqual({float(lines.columns["good_replies"][number]) for number in inside}, {0.0})

    def test_louder_or_quieter_at_every_microphone(self):
        for made, direction in ((self.louder, "louder"), (self.quieter, "quieter")):
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertEqual(outcome["verdict"], "passed", direction)
            self.assertIn("room_changed", self.silence_after(experiment).flags, direction)
            room = outcome["room"]
            self.assertEqual(room["changed"], list(analyze.POSITIONS), direction)
            for position in analyze.POSITIONS:
                change = room["positions"][position]["change_db"]
                self.assertAlmostEqual(change, 6.0 if direction == "louder" else -6.0, delta=0.004,
                                       msg=f"{direction} {position}")
            self.assertEqual(analyze.change_words(room), f"top 6.0 dB {direction}, plane 6.0 dB {direction}, "
                                                         f"bottom 6.0 dB {direction}")
            self.assertEqual([(entry["points_csv"], entry["verdict"]) for entry in self.room_flag(outcome)],
                             [(True, "agrees")], direction)

    def test_three_db_is_the_edge(self):
        # 2.9 dB is no change and 3.1 dB is one: the board's flag, the check and the analyzer's
        # own judgement all say so.
        for made, changed in ((self.below, False), (self.above, True)):
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            self.assertEqual(outcome["verdict"], "passed", changed)
            self.assertEqual("room_changed" in self.silence_after(experiment).flags, changed)
            self.assertEqual(outcome["room"]["changed"], ["bottom"] if changed else [])
            self.assertEqual([entry["verdict"] for entry in self.room_flag(outcome)], ["agrees"])

    def test_one_microphone_s_room_changed(self):
        experiment, outcome = analyze.analyze([self.bottom.folder]).experiments[0]
        self.assertEqual(outcome["verdict"], "passed")
        positions = outcome["room"]["positions"]
        self.assertEqual(outcome["room"]["changed"], ["bottom"])
        self.assertLess(abs(positions["top"]["change_db"]), 0.004)
        self.assertAlmostEqual(positions["bottom"]["change_db"], 4.0, delta=0.004)
        # The floor of two levels 4 dB apart: 10 lg((1 + 10^0.4) ÷ 2), 2.445 dB above the quieter.
        self.assertAlmostEqual(positions["bottom"]["floor_db"] - positions["bottom"]["before_db"], 2.445, delta=0.004)
        with open(os.path.join(self.bottom.folder, "events.csv"), newline="") as file:
            warnings = [row["text"] for row in csv.DictReader(file) if "code=room_changed" in row["text"]]
        self.assertEqual(len(warnings), 1)
        self.assertIn("text=the room changed between the silence and the silence after: the bottom microphone 4.0 dB "
                      "louder, ", warnings[0])
        self.assertTrue(warnings[0].endswith("dB(A); equipment started or stopped nearby? The room's floor, their "
                                             "energy mean, held at neither end"), warnings[0])
        self.assertNotIn("top microphone", warnings[0])

    def test_the_silence_alone(self):
        # As a firmware before the silence after wrote it: one silence, its level the dotted line,
        # nothing to compare, and no room_noise in config.json.
        experiment, outcome = analyze.analyze([self.alone.folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        self.assertEqual(self.room_flag(outcome), [])
        room = outcome["room"]
        self.assertEqual((room["silences"], room["changed"]), (1, []))
        level = room["positions"]["bottom"]["before_db"]
        self.assertEqual(analyze.room_reference(room, "bottom", "Levels"),
                         ((level, "the silence"), "Levels; the dotted line is the silence's level."))
        self.assertEqual(analyze.floor_words(room), f"the silence alone: bottom {level:.1f} dB(A)")
        summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
        self.assertEqual((analyze.room_column(summary), summary["room_changed"]), ("one silence", None))
        self.assertNotIn("room_noise", experiment.config)
        self.assertNotIn("silence_after_kept", experiment.config["progress"])

    def test_neither_silence_nor_room_noise_says_nothing(self):
        experiment, _ = analyze.analyze([self.alone.folder]).experiments[0]
        experiment.rows = [row for row in experiment.rows if row.kind not in analyze.SILENCES]
        room = analyze.room_floor(experiment)
        self.assertEqual(room, {"silences": 0, "positions": {}, "changed": []})
        self.assertIsNone(analyze.floor_words(room))
        self.assertIsNone(analyze.listen_before_start(experiment))
        summary = analyze.experiment_summary(experiment, {"room": room}, {experiment.id})
        self.assertEqual(analyze.room_column(summary), "—")
        page = analyze.experiment_html(experiment, {"room": room}, summary, None, [0])
        self.assertNotIn("Room&#x27;s floor", page)
        self.assertNotIn("<h3>The room</h3>", page)

    def test_the_report_says_the_room_changed(self):
        out = os.path.join(self.folder, "bottom_report")
        status, printed = run_main([self.bottom.folder, "--out", out])
        self.assertEqual(status, 0)
        self.assertIn("\n  the room changed between the silences: bottom +4.0 dB (louder)\n", printed)
        with open(os.path.join(out, "report.html")) as file:
            page = file.read()
        self.assertIn("<p class=\"banner room\"><strong>The room changed:</strong> between the silence and the silence "
                      "after, bottom 4.0 dB louder. Its floor, their energy mean, held at neither end", page)
        self.assertIn("<span class=\"partial\">changed: bottom +4.0 dB</span>", page)
        # The dotted line's label, in the chart, and the caption that says what it is.
        self.assertIn("the room's floor", page)
        self.assertIn("the energy mean of the silences before and after the sweeps. The room changed by +4.0 dB "
                      "between the silences at this microphone: the floor held at neither end.", page)
        self.assertIn("<h3>The room</h3>", page)
        with open(os.path.join(out, "experiments.csv"), newline="") as file:
            summary = list(csv.DictReader(file))[0]
        self.assertEqual((summary["silences"], summary["room_changed"]), ("2", "yes"))
        self.assertAlmostEqual(float(summary["room_change_bottom_db"]), 4.0, delta=0.004)
        self.assertLess(abs(float(summary["room_change_top_db"])), 0.004)
        self.assertTrue(all(summary[f"room_floor_{position}_dba"] for position in analyze.POSITIONS))
        with open(os.path.join(out, "analysis.json")) as file:
            document = json.load(file)
        self.assertEqual(document["analyzer"]["settings"]["room_change_db"], 3.0)
        room = document["experiments"][0]["room"]
        self.assertEqual((room["silences"], room["changed"]), (2, ["bottom"]))
        self.assertIs(room["positions"]["bottom"]["changed"], True)

    def test_the_silence_after_s_vibration(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "vibration"), quiet_setup(vibration=True))
        self.assertIn("vibration/silence_after.wav", made.files)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        agreeing = {entry["quantity"] for entry in outcome["comparisons"]
                    if entry["where"] == "the silence after" and entry["verdict"] == "agrees"}
        self.assertTrue({"vibration_x_mg", "vibration_rate_hz", "vibration_lost", "sound_bottom_dba"} <= agreeing,
                        agreeing)

    def test_a_flag_the_levels_do_not_bear_out(self):
        def toggle(row):
            if row["kind"] != "silence_after":
                return
            flags = [word for word in row["flags"].split(";") if word]
            if "room_changed" in flags:
                flags.remove("room_changed")
            else:
                flags.append("room_changed")
            row["flags"] = ";".join(flags)

        for made, name in ((self.steady, "flag_added"), (self.bottom, "flag_removed")):
            folder = self.copy_of(made, name)
            rewrite_points(folder, toggle)
            _, outcome = analyze.analyze([folder]).experiments[0]
            self.assertEqual([(entry["where"], entry["quantity"]) for entry in outcome["disagreements"]],
                             [("the silence after", "flags (room_changed)")], name)
            self.assertIn("the silence after against the silence in points.csv", analyze.describe(
                outcome["disagreements"][0]), name)

    def test_within_a_thousandth_of_3_db_the_board_s_flag_stands(self):
        # points.csv prints its levels to 0.001 dB and the board judges them before: a printed
        # change within 0.001 dB of 3 dB may have been either side of it, and the board's flag
        # stands, set or not; 0.002 dB from it, the printed levels decide, as does another
        # microphone's change past 3 dB, whatever the one at the edge.
        bottom = {"bottom": "65.000"}
        top_and_bottom = {"top": "60.000", "bottom": "65.000"}
        cases = ((self.below, bottom, {"bottom": "68.001"}, False, "agrees"),
                 (self.below, bottom, {"bottom": "68.001"}, True, "agrees"),
                 (self.below, bottom, {"bottom": "67.999"}, True, "agrees"),
                 (self.below, bottom, {"bottom": "68.002"}, False, "disagrees"),
                 (self.below, bottom, {"bottom": "67.998"}, True, "disagrees"),
                 (self.steady, top_and_bottom, {"top": "65.000", "bottom": "68.001"}, False, "disagrees"),
                 (self.steady, top_and_bottom, {"top": "65.000", "bottom": "68.001"}, True, "agrees"))
        for number, (made, before, after, flagged, verdict) in enumerate(cases):
            folder = self.copy_of(made, f"edge_{number}")

            def edit(row, before=before, after=after, flagged=flagged):
                # The defaults bind this case's values now, not the loop's last.
                if row["kind"] == "silence":
                    for position, level in before.items():
                        row[f"sound_{position}_dba"] = level
                elif row["kind"] == "silence_after":
                    for position, level in after.items():
                        row[f"sound_{position}_dba"] = level
                    row["flags"] = "room_changed" if flagged else ""

            rewrite_points(folder, edit)
            _, outcome = analyze.analyze([folder]).experiments[0]
            self.assertEqual([entry["verdict"] for entry in self.room_flag(outcome)], [verdict], (after, flagged))

    def test_config_json_keeps_the_room(self):
        # As the crate's json.rs writes it, after the amendment: progress says both silences were
        # kept, and room_noise, last, holds no listen, each silence's levels as points.csv prints
        # them, and their floor.
        with open(os.path.join(self.bottom.folder, "config.json")) as file:
            config = json.load(file)
        self.assertEqual((config["progress"]["silence_kept"], config["progress"]["silence_after_kept"]), ("yes", "yes"))
        self.assertEqual(list(config)[-1], "room_noise")
        room_noise = config["room_noise"]
        self.assertEqual(list(room_noise), ["listen_dba", "listen_age_s", "silence_dba", "silence_after_dba",
                                            "floor_dba"])
        self.assertEqual((room_noise["listen_dba"], room_noise["listen_age_s"]),
                         ({"top": None, "plane": None, "bottom": None}, None))
        with open(os.path.join(self.bottom.folder, "points.csv"), newline="") as file:
            rows = {row["kind"]: row for row in csv.DictReader(file) if row["kind"] in analyze.SILENCES}
        for position in analyze.POSITIONS:
            before = room_noise["silence_dba"][position]
            after = room_noise["silence_after_dba"][position]
            self.assertEqual(f"{before:.3f}", rows["silence"][f"sound_{position}_dba"], position)
            self.assertEqual(f"{after:.3f}", rows["silence_after"][f"sound_{position}_dba"], position)
            self.assertAlmostEqual(room_noise["floor_dba"][position], analyze.energy_mean_db([before, after]),
                                   delta=0.001, msg=position)

    def test_the_listen_before_start_is_a_fact(self):
        # config.json's room_noise, for the report's facts only: the comparison is points.csv's.
        folder = self.copy_of(self.steady, "listened")
        path = os.path.join(folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        config["room_noise"]["listen_dba"] = {"top": None, "plane": 36.9, "bottom": 38.2}
        config["room_noise"]["listen_age_s"] = 41
        with open(path, "w") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(analyze.listen_before_start(experiment),
                         {"levels_dba": {"plane": 36.9, "bottom": 38.2}, "age_s": 41})
        summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
        page = analyze.experiment_html(experiment, outcome, summary, None, [0])
        self.assertIn("<dt>Listen before Start</dt><dd>plane 36.9, bottom 38.2 dB(A), 41 s before Start</dd>", page)
        # Not an object: a file problem, as config.json's other objects are.
        config["room_noise"] = 5
        with open(path, "w") as file:
            json.dump(config, file)
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertIn("config.json's room_noise is not an object", experiment.problems)
        self.assertIsNone(analyze.listen_before_start(experiment))


class BaseInterpolation(unittest.TestCase):
    """**The base's value at a point's speed** (protocol.md, "The base"): linear between its two nearest
    settled points, nothing outside its range, each point the mean of its legs and sweeps."""

    @staticmethod
    def row(target, rpm, thrust, leg="up", flags=()):
        # A points.csv row as chart_value reads it: points.csv's own values, no file recomputed.
        from types import SimpleNamespace
        return SimpleNamespace(kind="dwell", leg=leg, target_rpm=target, flags=list(flags), derived={}, recomputed={},
                               board={"rpm": rpm, "thrust_g": thrust})

    def experiment(self, rows, identifier="x"):
        from types import SimpleNamespace
        return SimpleNamespace(id=identifier, rows=rows, dry_run=False)

    def test_linear_between_the_nearest_two(self):
        points = [(3000, 3000.0, 2.0), (4500, 4500.0, 5.0), (6000, 6000.0, 11.0)]
        self.assertAlmostEqual(analyze.interpolated(points, 3750.0), 3.5)
        self.assertAlmostEqual(analyze.interpolated(points, 5250.0), 8.0)
        self.assertAlmostEqual(analyze.interpolated(points, 4500.0), 5.0)
        self.assertAlmostEqual(analyze.interpolated(points, 3000.0), 2.0)
        self.assertAlmostEqual(analyze.interpolated(points, 6000.0), 11.0)

    def test_nothing_outside_the_range(self):
        points = [(3000, 3000.0, 2.0), (6000, 6000.0, 11.0)]
        self.assertIsNone(analyze.interpolated(points, 2999.0))
        self.assertIsNone(analyze.interpolated(points, 6000.5))
        self.assertIsNone(analyze.interpolated([], 3000.0))

    def test_each_point_the_mean_of_its_legs_and_sweeps(self):
        base = self.experiment([
            self.row(3000, 2990.0, 2.0), self.row(3000, 3010.0, 4.0, leg="down"),
            self.row(6000, 6000.0, 10.0), self.row(6000, 6000.0, 12.0),
            # Left out: unsettled or aborted, and a zero row.
            self.row(4500, 4500.0, 99.0, flags=("unsettled",)), self.row(4500, 4500.0, 99.0, flags=("aborted",)),
        ], "base")
        points = analyze.settled_points(base, "thrust_g")
        self.assertEqual([(target, speed, value) for target, speed, value in points],
                         [(3000, 3000.0, 3.0), (6000, 6000.0, 11.0)])
        made = self.experiment([self.row(4500, 4500.0, 9.0), self.row(7000, 7000.0, 20.0)], "made")
        deltas = [entry for entry in analyze.base_deltas(made, base) if entry["quantity"] == "thrust_g"]
        self.assertEqual(len(deltas), 2)
        self.assertAlmostEqual(deltas[0]["base_value"], 7.0)
        self.assertAlmostEqual(deltas[0]["delta"], 2.0)
        self.assertAlmostEqual(deltas[0]["delta_percent"], 100.0 * 2.0 / 7.0)
        self.assertEqual(deltas[1]["note"], "no_base")
        self.assertIsNone(deltas[1]["delta"])

    def test_no_base_no_delta(self):
        made = self.experiment([self.row(3000, 3000.0, 2.0)])
        self.assertEqual(analyze.base_deltas(made, None), [])

    def test_a_pushing_base_s_percentage(self):
        # A pushing propeller's base thrusts below zero: the percentage is of the base's size, so
        # an experiment pushing less than its base, -1 g against -3 g, is +66.7 %, not -66.7 %.
        base = self.experiment([self.row(3000, 3000.0, -2.0), self.row(6000, 6000.0, -4.0)], "base")
        made = self.experiment([self.row(4500, 4500.0, -1.0)], "made")
        deltas = [entry for entry in analyze.base_deltas(made, base) if entry["quantity"] == "thrust_g"]
        self.assertAlmostEqual(deltas[0]["base_value"], -3.0)
        self.assertAlmostEqual(deltas[0]["delta"], 2.0)
        self.assertAlmostEqual(deltas[0]["delta_percent"], 100.0 * 2.0 / 3.0)
        # A base value of exactly 0 has no percentage.
        level = self.experiment([self.row(3000, 3000.0, 0.0), self.row(6000, 6000.0, 0.0)], "level")
        flat = [entry for entry in analyze.base_deltas(made, level) if entry["quantity"] == "thrust_g"]
        self.assertEqual((flat[0]["delta"], flat[0]["delta_percent"]), (-1.0, None))


class BoardResults(Temporary):
    """**The board's report, results.json, held to the analyzer's reference** (protocol.md, "The
    report"): `expected_results` works the run's summary and its dwells out again from the same
    files the board made them from -- points.csv as printed, config.json, events.csv and the
    folder's files' sizes -- and `check_results` compares a folder's results.json with it: counts,
    words and copied numbers equal, worked-out numbers within half a unit in the sixth significant
    digit printed. The analyzer's own numbers, which the board no longer works out, are here too:
    g/W over the power less the idle draw, the ranges across the sweeps, the deltas of the power
    less idle, the zeros' spreads and the head's limits at the experiment's voltage."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        card = os.path.join(cls.folder, "card")
        # Two sweeps and three microphones, the top dwell of sweep 1 turned by the range rule and
        # sweep 2's first down dwell unsettled; the base a baseline of other points, 3,500 to 6,500
        # RPM in steps of 1,500, so that the experiment's 3,000 and 7,000 RPM have no base at either
        # end and its 6,500 meets the base's top exactly.
        setup = fake_experiment.Setup(sweeps=2, flags={(1, "up", 5): "in_range", (2, "down", 1): "unsettled"})
        base_setup = dataclasses.replace(fake_experiment.baseline_setup(setup), sweeps=1, flags={}, start_rpm=3500,
                                         top_rpm=6500, step_up_rpm=1500, step_down_rpm=1500, down_offset_rpm=750)
        cls.base = fake_experiment.make_experiment(card, base_setup)
        cls.made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=cls.base.id))
        analysis = analyze.analyze([cls.made.folder, cls.base.folder])
        by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
        cls.experiment = by_id[cls.made.id]
        cls.base_experiment = by_id[cls.base.id]
        cls.reference = analyze.expected_results(cls.experiment)
        # A copy of the experiment's folder, analysed once, for the results.json the tests write:
        # each is checked in place, without the folder analysed again.
        cls.checks = os.path.join(cls.folder, "checks", cls.made.id)
        shutil.copytree(cls.made.folder, cls.checks)
        analysis = analyze.analyze([cls.checks, cls.base.folder])
        cls.check_by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
        cls.check_experiment = cls.check_by_id[cls.made.id]
        cls.check_experiment.names.add("results.json")
        # Three sweeps without drift, so that each sweep's thrust is the fake's formula to a count:
        # sweep 2's 4,000 RPM unsettled, sweep 3's 4,500 aborted, two top dwells turned.
        cls.three = fake_experiment.make_experiment(os.path.join(cls.folder, "three"), quiet_setup(
            sweeps=3, zero_drift_counts=(0, 0),
            flags={(2, "up", 2): "unsettled", (3, "down", 3): "aborted", (1, "up", 5): "in_range",
                   (2, "up", 5): ("near_power", "in_range")}))
        # Two sweeps, one microphone, the zeros moving 4 counts at each turn and 9 after; and the
        # same cut by a reset in sweep 1's up leg, its third dwell, and resumed by Retry by id 30 s
        # into boot 2 as sweep 1's attempt 2, then sweep 2. Each test analyses them again, as it
        # changes their numbers.
        cls.two = fake_experiment.make_experiment(os.path.join(cls.folder, "two"), quiet_setup(sweeps=2))
        cls.retried = fake_experiment.make_reset_experiment(os.path.join(cls.folder, "retried"), quiet_setup(sweeps=2),
                                                            4, 30_000_000)

    def checked(self, document=None):
        """**results.json written from `document` (the reference by default) and checked**: (the
        experiment, its results.json check)."""
        write_results(self.checks, self.reference if document is None else document)
        return self.check_experiment, analyze.check_results(self.check_experiment)

    def dwell_row(self, document, sweep, leg, index):
        """A dwell's row of a document's `dwells`, by its keys."""
        return [row for row in document["dwells"]["rows"] if row[:4] == [sweep, 1, leg, index]][0]

    # --- the analyzer's own numbers ---------------------------------------------------------------

    def test_grams_per_watt_by_hand(self):
        # Sweep 1's second up point, between the zero before and the zero at the turn: thrust and the
        # idle current each interpolated at the window's middle, from the fake's own window values;
        # g/W is that thrust over the power less V × that current, never over the power itself.
        windows = {window.label(): window for window in self.made.windows}
        dwell = windows[SECOND_POINT]
        before = windows["sweep 1, the zero before"]
        after = windows["sweep 1, the zero at the turn"]

        def middle(window):
            return (window.start_us + window.end_us) / 2.0

        share = (middle(dwell) - middle(before)) / (middle(after) - middle(before))
        thrust_g = (before.cell + (after.cell - before.cell) * share - dwell.cell) / 412.5
        idle_a = (before.shunt + (after.shunt - before.shunt) * share) * 0.00025
        power_w = self.made.means[SECOND_POINT]["power_w"]
        less_idle_w = power_w - dwell.bus * 0.00125 * idle_a
        row = [row for row in self.experiment.rows if row.label == SECOND_POINT][0]
        self.assertAlmostEqual(row.derived["thrust_zero_line_g"], thrust_g, delta=1e-9)
        self.assertAlmostEqual(row.derived["power_less_idle_zero_line_w"], less_idle_w, delta=1e-9)
        self.assertAlmostEqual(row.derived["grams_per_watt"], thrust_g / less_idle_w, delta=1e-9)
        self.assertGreater(abs(row.derived["grams_per_watt"] - thrust_g / power_w), 0.1)
        # None at a power of 0 or below, the first unknown when either is unknown.
        unknown = analyze.NotChecked("unknown")
        self.assertIsNone(analyze.grams_per_watt(2.0, 0.0))
        self.assertIsNone(analyze.grams_per_watt(2.0, -0.1))
        self.assertIsNone(analyze.grams_per_watt(None, unknown))
        self.assertIs(analyze.grams_per_watt(unknown, 1.0), unknown)
        self.assertIs(analyze.grams_per_watt(2.0, unknown), unknown)

    def test_chart_value_prefers_the_zero_line_for_power_less_idle(self):
        from types import SimpleNamespace
        row = SimpleNamespace(derived={"power_less_idle_zero_line_w": 1.5}, recomputed={"power_less_idle_w": 1.2},
                              board={"power_less_idle_w": 1.1})
        self.assertEqual(analyze.chart_value(row, "power_less_idle_w", None), 1.5)
        row.derived["power_less_idle_zero_line_w"] = analyze.NotChecked("the zero before it could not be worked out")
        self.assertEqual(analyze.chart_value(row, "power_less_idle_w", None), 1.2)
        row.recomputed["power_less_idle_w"] = analyze.NotChecked("no zero yet")
        self.assertEqual(analyze.chart_value(row, "power_less_idle_w", None), 1.1)
        row.board["power_less_idle_w"] = None
        self.assertIsNone(analyze.chart_value(row, "power_less_idle_w", None))

    def test_the_dwell_table_s_less_idle_is_a_dwell_s_alone(self):
        # The column comes from the zero line, which runs through dwells only: a silence shows none,
        # though points.csv prints the silence after's power less the armed ESC's idle draw.
        experiment, outcome = analyze.analyze([self.two.folder]).experiments[0]
        summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
        page = analyze.experiment_html(experiment, outcome, summary, None, [0])
        # The table's rows as written, its header first: each cell's HTML after its opening tag.
        table = page.split("<h3>The dwells and the silences</h3>", 1)[1].split("</table>", 1)[0]
        rows = table.split("<tr>")[1:]
        header = [cell.split(">", 1)[1] for cell in rows[0].split("</th>")[:-1]]
        column = header.index("Less idle (W)")
        less_idle = {}
        for row in rows[1:]:
            cells = [cell.split(">", 1)[1] for cell in row.split("</td>")[:-1]]
            less_idle[cells[0]] = cells[column]
        silence_after = [row for row in experiment.rows if row.kind == "silence_after"][0]
        self.assertIsNotNone(silence_after.board["power_less_idle_w"])
        for label in ("the silence", "the silence after"):
            self.assertEqual(less_idle[label], "<span class=\"none\">–</span>", label)
        dwell = [row for row in experiment.rows if row.label == SECOND_POINT][0]
        self.assertEqual(less_idle[SECOND_POINT], f"{analyze.chart_value(dwell, 'power_less_idle_w', experiment):.3f}")

    def test_the_ranges_across_three_sweeps(self):
        # Each later sweep's thrust 3 % under the one before (fake_experiment.py, choose_values),
        # the cell rounding it to a count: each target's low is sweep 3's, its high sweep 1's, the
        # point their mean; a target with a dwell left out has two sweeps and two dwells.
        experiment = analyze.analyze([self.three.folder]).experiments[0][0]
        ranges = analyze.settled_ranges(experiment, "thrust_g")

        def thrust(target, sweep):
            return round(0.5 * (target / 1000.0) ** 2 / (1.0 + 0.03 * (sweep - 1)) * 412.5) / 412.5

        for target in (3000, 3500, 5000, 5500, 6000, 6500, 7000):
            span = ranges[target]
            self.assertEqual((span["sweeps"], span["dwells"]), (3, 3), target)
            self.assertAlmostEqual(span["low"], thrust(target, 3), delta=1e-12, msg=target)
            self.assertAlmostEqual(span["high"], thrust(target, 1), delta=1e-12, msg=target)
            self.assertAlmostEqual(span["high"] / span["low"], 1.06, delta=0.003, msg=target)
        points = {target: value for target, _, value in analyze.settled_points(experiment, "thrust_g")}
        self.assertAlmostEqual(points[5000], sum(thrust(5000, sweep) for sweep in (1, 2, 3)) / 3.0, delta=1e-12)
        # Sweep 2's 4,000 RPM unsettled and sweep 3's 4,500 aborted: left out of the points and ranges.
        self.assertEqual((ranges[4000]["sweeps"], ranges[4000]["dwells"]), (2, 2))
        self.assertAlmostEqual(ranges[4000]["low"], thrust(4000, 3), delta=1e-12)
        self.assertAlmostEqual(ranges[4500]["high"], thrust(4500, 1), delta=1e-12)
        self.assertAlmostEqual(ranges[4500]["low"], thrust(4500, 2), delta=1e-12)
        self.assertAlmostEqual(points[4000], (thrust(4000, 1) + thrust(4000, 3)) / 2.0, delta=1e-12)
        # analysis.json's settled points: the same, with their ranges.
        table = {row[0]: row for row in analyze.settled_table(experiment, "thrust_g")}
        self.assertEqual(table[4500][3:], [ranges[4500]["low"], ranges[4500]["high"], 2, 2])
        # One sweep: no range, only the counts.
        base_ranges = analyze.settled_ranges(self.base_experiment, "thrust_g")
        self.assertTrue(base_ranges)
        self.assertTrue(all((span["low"], span["high"], span["sweeps"]) == (None, None, 1)
                            for span in base_ranges.values()))

    def test_a_sweep_s_value_pools_its_legs(self):
        # No down offset: both legs dwell at every target, a little apart as the zeros drift, so
        # each sweep's value is the mean of its two dwells there, and the range runs between the
        # sweeps' means, never between single dwells.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "shared_targets"),
                                               quiet_setup(sweeps=2, down_offset_rpm=0))
        experiment = analyze.analyze([made.folder]).experiments[0][0]
        by_sweep = {}
        for row in experiment.rows:
            if analyze.is_settled(row) and row.target_rpm == 5000:
                by_sweep.setdefault(row.sweep, []).append(analyze.chart_value(row, "thrust_g", experiment))
        self.assertEqual([len(values) for values in by_sweep.values()], [2, 2])
        self.assertNotEqual(*by_sweep[1])
        means = [sum(values) / 2.0 for values in by_sweep.values()]
        span = analyze.settled_ranges(experiment, "thrust_g")[5000]
        self.assertEqual((span["sweeps"], span["dwells"]), (2, 4))
        self.assertAlmostEqual(span["low"], min(means), delta=1e-12)
        self.assertAlmostEqual(span["high"], max(means), delta=1e-12)
        self.assertGreater(span["low"], min(min(values) for values in by_sweep.values()))

    def test_a_sweep_s_value_pools_its_attempts(self):
        # Sweep 1 cut by a reset after its 3,000 RPM dwell and run again as its attempt 2: 3,000 RPM
        # is dwelt in both attempts and in sweep 2. Sweep 1's value is the mean of its two attempts'
        # dwells, so the range runs between two sweeps' values over three dwells.
        experiment = analyze.analyze([self.retried.folder]).experiments[0][0]
        by_sweep = {}
        dwelt = []
        for row in experiment.rows:
            if analyze.is_settled(row) and row.target_rpm == 3000:
                dwelt.append((row.sweep, row.attempt))
                by_sweep.setdefault(row.sweep, []).append(analyze.chart_value(row, "thrust_g", experiment))
        self.assertEqual(dwelt, [(1, 1), (1, 2), (2, 1)])
        means = [sum(values) / len(values) for values in by_sweep.values()]
        span = analyze.settled_ranges(experiment, "thrust_g")[3000]
        self.assertEqual((span["sweeps"], span["dwells"]), (2, 3))
        self.assertAlmostEqual(span["low"], min(means), delta=1e-12)
        self.assertAlmostEqual(span["high"], max(means), delta=1e-12)

    def test_unsettled_and_aborted_dwells_are_still_drawn(self):
        experiment = analyze.analyze([self.three.folder]).experiments[0][0]
        rows = {(row.sweep, row.leg, row.index): row for row in experiment.rows if row.kind == "dwell"}
        self.assertEqual(rows[(2, "up", 2)].flags, ["unsettled"])
        self.assertEqual(rows[(3, "down", 3)].flags, ["aborted"])
        # The crate's order, whichever way the fake was given them: in_range before near_power, and
        # throttle_limited, which the lines around the first top dwell bear, before in_range.
        self.assertEqual(rows[(2, "up", 5)].flags, ["in_range", "near_power"])
        self.assertEqual(rows[(1, "up", 5)].flags, ["throttle_limited", "in_range"])
        groups = analyze.chart_groups(experiment, "thrust_g")
        drawn = [point for group in groups for point in group["points"]]
        self.assertEqual(len(drawn), sum(1 for row in experiment.rows if row.kind == "dwell"))
        crosses = [point for point in drawn if point[3]]
        # The speed, the mean weighted by good replies, to a whisker of the target.
        self.assertEqual([(round(point[0]), point[2]) for point in crosses], [(4500, 3)])
        # results.json's summary counts the dwells carrying each: two turned by the range rule, one
        # by the power rule, one unsettled, one aborted, and the first top dwell throttle-limited.
        flags = analyze.expected_results(experiment)["summary"]["flags"]
        self.assertEqual(flags, {"unsettled": 1, "aborted": 1, "throttle_limited": flags["throttle_limited"],
                                 "in_range": 2, "near_power": 1, "zero_drift": 0, "card_error": 0,
                                 "room_changed": 0, "other": 0})
        self.assertGreaterEqual(flags["throttle_limited"], 1)

    def test_the_deltas_carry_the_power_less_idle(self):
        deltas = [entry for entry in analyze.base_deltas(self.experiment, self.base_experiment)
                  if entry["quantity"] == "power_less_idle_w"]
        compared = [entry for entry in deltas if entry["note"] != "no_base"]
        self.assertTrue(compared)
        for entry in compared:
            self.assertEqual(entry["unit"], "W")
            self.assertAlmostEqual(entry["delta"], entry["value"] - entry["base_value"], delta=1e-12)
            self.assertAlmostEqual(entry["delta_percent"], 100.0 * entry["delta"] / abs(entry["base_value"]), delta=1e-9)
        # 3,000 and 7,000 RPM lie outside the base's 3,500 to 6,500: no base at both ends.
        self.assertEqual(sorted(entry["target_rpm"] for entry in deltas if entry["note"] == "no_base"), [3000, 7000])
        page = analyze.deltas_html(self.experiment, self.base_experiment)
        self.assertIn("Δ less idle (W)", page)
        self.assertIn("Δ less idle (%)", page)

    def test_the_zeros_spread(self):
        # The fake's zeros move 4 counts at the turn and 9 after: sweep 1's spread is 9 counts,
        # sweep 2's, begun at sweep 1's zero after, 5, at 412.5 counts per gram.
        spreads = analyze.zero_spreads(self.experiment)
        self.assertEqual([(row.label, round(spread * 412.5, 9)) for row, spread in spreads],
                         [("sweep 1, the zero after", 9.0), ("sweep 2, the zero after", 5.0)])
        self.assertEqual([(row.sweep, row.attempt) for row, _ in spreads], [(1, 1), (2, 1)])

    def test_no_zeros_without_a_calibration(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "uncalibrated"), quiet_setup(calibrated=False))
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(analyze.zero_spreads(experiment), [])
        self.assertFalse(any(entry["quantity"] == "flags (zero_drift)" for entry in outcome["comparisons"]))

    def test_a_calibration_and_no_zero_with_a_cell_mean(self):
        # counts_per_gram set and the cell's columns empty: a spread of none and no drift, on both
        # the check's side and the board's.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "no_cell"), quiet_setup(cell=False))
        path = os.path.join(made.folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        config["parameters"]["counts_per_gram"] = 412.5
        with open(path, "w") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual([(row.kind, spread) for row, spread in analyze.zero_spreads(experiment)], [("zero_after", None)])
        entries = [entry for entry in outcome["comparisons"] if entry["quantity"] == "flags (zero_drift)"]
        self.assertEqual([(entry["points_csv"], entry["recomputed"], entry["verdict"]) for entry in entries],
                         [(False, False, "agrees")])
        self.assertEqual(outcome["verdict"], "passed")

    def test_zeros_exactly_a_tenth_of_a_gram_apart_have_not_drifted(self):
        # The zeros 111,559 and 111,600 counts, 41 apart: at 410 counts per gram exactly 0.1 g, which
        # is not past it. The fake board judged them at its own 412.5 and left the zero after
        # unflagged, rightly: the check agrees, and results.json's zeros say no drift.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "a_tenth"),
                                               quiet_setup(zero_drift_counts=(0, 41)))
        path = os.path.join(made.folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        config["parameters"]["counts_per_gram"] = 410
        with open(path, "w") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual([row.board["cell_mean"] for row in experiment.rows if row.kind.startswith("zero")],
                         [111559.0, 111559.0, 111600.0])
        entries = [entry for entry in outcome["comparisons"] if entry["quantity"] == "flags (zero_drift)"]
        self.assertEqual([(entry["points_csv"], entry["recomputed"], entry["verdict"]) for entry in entries],
                         [(False, False, "agrees")])
        spreads = analyze.zero_spreads(experiment)
        self.assertEqual([spread for _, spread in spreads], [0.1])
        self.assertFalse(spreads[0][1] > analyze.ZERO_DRIFT_G)

    def test_the_zeros_begin_again_at_a_retry_s_zero_before(self):
        # Attempt 2's zeros are a list of their own: attempt 1's zero before, moved 100 counts above
        # them in points.csv, is not among them, and sweep 1's spread is attempt 2's own 9 counts.
        experiment = analyze.analyze([self.retried.folder]).experiments[0][0]
        zeros = [row for row in experiment.rows if row.kind.startswith("zero") and row.has_window()]
        self.assertEqual([(row.sweep, row.attempt, row.kind) for row in zeros[:4]],
                         [(1, 1, "zero_before"), (1, 2, "zero_before"), (1, 2, "zero_turn"), (1, 2, "zero_after")])
        zeros[0].recomputed["cell_mean"] = zeros[1].recomputed["cell_mean"] + 100.0
        row, spread = analyze.zero_spreads(experiment)[0]
        self.assertEqual((row.sweep, row.attempt), (1, 2))
        own = [row.recomputed["cell_mean"] for row in zeros[1:4]]
        self.assertEqual(max(own) - min(own), 9.0)
        self.assertAlmostEqual(spread * 412.5, 9.0, delta=1e-9)
        self.assertFalse(spread > analyze.ZERO_DRIFT_G)

    def test_the_zero_after_begins_the_next_sweep_s_zeros(self):
        # Sweep 1's zero after, moved 60 counts above the zero before in points.csv, is sweep 2's
        # first zero too: sweep 2's zeros are +60, +4 and +9 counts, 56 apart, past 0.1 g.
        experiment = analyze.analyze([self.two.folder]).experiments[0][0]
        zeros = [row for row in experiment.rows if row.kind.startswith("zero") and row.has_window()]
        self.assertEqual([(row.sweep, row.kind) for row in zeros],
                         [(1, "zero_before"), (1, "zero_turn"), (1, "zero_after"), (2, "zero_turn"), (2, "zero_after")])
        zeros[2].recomputed["cell_mean"] = zeros[0].recomputed["cell_mean"] + 60.0
        row, spread = analyze.zero_spreads(experiment)[1]
        self.assertEqual((row.sweep, row.attempt), (2, 1))
        self.assertAlmostEqual(spread * 412.5, 56.0, delta=1e-9)
        self.assertTrue(spread > analyze.ZERO_DRIFT_G)

    def test_a_negative_calibration_s_spread(self):
        # Bring-up allows a calibration of either sign (the crate's window.rs): a spread is over its
        # size, so that a drift is past 0.1 g whichever the sign.
        experiment = analyze.analyze([self.two.folder]).experiments[0][0]
        experiment.config["parameters"]["counts_per_gram"] = -412.5
        self.assertAlmostEqual(analyze.zero_spreads(experiment)[0][1], 9.0 / 412.5, delta=1e-12)

    def head(self, change=None):
        """head_numbers for the experiment's config.json, changed first by `change(config)`."""
        from types import SimpleNamespace
        config = copy.deepcopy(self.experiment.config)
        if change is not None:
            change(config)
        return analyze.head_numbers(SimpleNamespace(config=config))

    def test_the_head_s_formulas(self):
        head = self.head()
        volts = 8.986
        self.assertEqual((head["supply_voltage_mv"], head["supply_setting_v"]), (8986, 9))
        self.assertAlmostEqual(head["supply_top_rpm"], 2900 * volts, delta=1e-9)
        # 1999 × the cap, 7,000 × 1.03 = 7,210, × 1.2 ÷ (2,900 × 8.986 V) = 663.7: 664 steps.
        self.assertEqual(head["throttle_max"], 664)
        self.assertEqual(head["charger_current_ma"], 3000)
        # 75 % of 3,000 mA × 8.986 V: 20.2185 W, under 90 % of 40 W.
        self.assertAlmostEqual(head["soft_limit_w"], 20.2185, delta=1e-12)
        self.assertEqual((head["cell_rating_g"], head["weighed_mass_g"]), (100, 3.021))
        # 90 % and 110 % of 100 g, each plus the moving mass, 25 g, lifting; pushing, that share less
        # the moving mass and the propeller's 3.021 g, negated.
        self.assertAlmostEqual(head["range_thrust_g"], 115.0, delta=1e-12)
        self.assertAlmostEqual(head["force_thrust_g"], 135.0, delta=1e-12)
        self.assertAlmostEqual(head["range_push_g"], -61.979, delta=1e-12)
        self.assertAlmostEqual(head["force_push_g"], -81.979, delta=1e-12)
        self.assertEqual(list(head), ["supply_voltage_mv", "supply_setting_v", "supply_top_rpm", "cell_rating_g",
                                      "throttle_max", "charger_current_ma", "soft_limit_w", "weighed_mass_g",
                                      "range_thrust_g", "force_thrust_g", "range_push_g", "force_push_g"])

    def test_the_charger_s_three_cases(self):
        def table(entries, setting_v=9):
            def change(config):
                config["charger_current_ma"] = entries
                config["supply"]["setting_v"] = setting_v
            return self.head(change)["charger_current_ma"]

        self.assertEqual(table({"5": 2000, "9": 2500, "12": 3000}), 2500)
        # No entry for the setting: the table's smallest whole entry, the safe one.
        self.assertEqual(table({"5": 2000, "9": 2500, "12": 3000}, setting_v=15), 2000)
        self.assertEqual(table({"5": 2000, "9": "2500", "12": 1500.5}), 2000)
        # The entry at the setting must be whole too: 2500.0 is a decimal token, which config.rs's
        # reading refuses, so the smallest whole entry stands.
        self.assertEqual(table({"9": 2500.0, "12": 2000}), 2000)
        # No whole entry at all, or no table: 3,000 mA.
        self.assertEqual(table({"9": "2500", "12": 2500.0}), 3000)
        self.assertEqual(table(None), 3000)
        # The soft limit follows the charger: 75 % of 2,500 mA × 8.986 V.
        def smaller(config):
            config["charger_current_ma"] = {"9": 2500}
        self.assertAlmostEqual(self.head(smaller)["soft_limit_w"], 0.75 * 2.5 * 8.986, delta=1e-12)

        # Capped at 90 % of the hard limit: 18 W under a 20 W hard limit, where 75 % of the
        # charger's 26.958 W is 20.2185 W.
        def low_hard_limit(config):
            config["parameters"]["power_hard_limit_w"] = 20
        self.assertAlmostEqual(self.head(low_hard_limit)["soft_limit_w"], 18.0, delta=1e-12)

    def test_the_head_without_a_moving_mass_or_a_voltage(self):
        def no_moving_mass(config):
            config["parameters"]["moving_mass_g"] = None

        head = self.head(no_moving_mass)
        self.assertEqual([head[name] for name in ("range_thrust_g", "force_thrust_g", "range_push_g", "force_push_g")],
                         [None] * 4)

        # An older file with the setting alone: its voltage the setting × 1000.
        def setting_only(config):
            del config["supply"]["voltage_mv"]

        head = self.head(setting_only)
        self.assertEqual(head["supply_voltage_mv"], 9000)
        self.assertAlmostEqual(head["supply_top_rpm"], 2900 * 9.0, delta=1e-9)

        # A voltage written as a decimal token is none, as Rust's parse::<u32> refuses "8986.0": the
        # setting's 9,000 mV stands. A kv of true is no number, so no unloaded top.
        def decimal_voltage(config):
            config["supply"]["voltage_mv"] = 8986.0

        self.assertEqual(self.head(decimal_voltage)["supply_voltage_mv"], 9000)

        def boolean_kv(config):
            config["parameters"]["kv"] = True

        self.assertIsNone(self.head(boolean_kv)["supply_top_rpm"])

        def no_supply(config):
            del config["supply"]

        head = self.head(no_supply)
        self.assertEqual([head[name] for name in ("supply_voltage_mv", "supply_top_rpm", "throttle_max", "soft_limit_w")],
                         [None] * 4)

        # A propeller weighed at 0 g, or below it as a drifting cell may weigh it, counts nothing
        # when pushing: -(90 - 25) g, never -(90 - 25 + 0.5).
        for weighed_g in (0, -0.5):
            def weighed(config, weighed_g=weighed_g):
                config["propeller"]["weighed_mass_g"] = weighed_g

            self.assertAlmostEqual(self.head(weighed)["range_push_g"], -65.0, delta=1e-12, msg=weighed_g)

    def test_the_throttle_ceiling_and_the_speed_cap_rounded_up(self):
        # With kv × V = 1999 × the margin, the ceiling is the speed cap itself: the top × 1.03
        # rounded up to a whole RPM, as motor.rs rounds it at the arming.
        def cap_of(top_rpm):
            def change(config):
                config["parameters"].update(kv=1999, throttle_margin=1.0)
                config["supply"]["voltage_mv"] = 1000
                config["sweep"]["top_rpm"] = top_rpm
            return self.head(change)["throttle_max"]

        self.assertEqual(cap_of(101), 105)
        self.assertEqual(cap_of(100), 103)
        # No top, no speed cap: the full scale.
        self.assertEqual(cap_of(None), 1999)
        self.assertEqual(analyze.throttle_ceiling(0, 1.2, 2900.0, 9.0), 1999)
        self.assertEqual(analyze.throttle_ceiling(7210, 1.2, 2900.0, 0.0), 1999)
        self.assertEqual(analyze.throttle_ceiling(7210, 1.2, 2900.0, None), None)
        # Held within 1 to 1999, and halves rounded away from zero, as Rust's round.
        self.assertEqual(analyze.throttle_ceiling(500_000, 1.2, 2900.0, 9.0), 1999)
        self.assertEqual(analyze.throttle_ceiling(1, 0.001, 2900.0, 9.0), 1)
        self.assertEqual(analyze.throttle_ceiling(1, 2.5, 1999.0, 1.0), 3)

    def test_absurd_numbers_in_config_json_are_never_an_error(self):
        # Numbers the firmware never writes, a hand-edited or corrupt config.json's: the head is none
        # or held where motor.rs holds it, never an exception, which would end the whole run. An
        # integer past a double's range is no number; a ceiling past it is 1999, and one that is no
        # number (∞ ÷ ∞) 1, as Rust's saturating `as u32` and the clamp hold them; a top past a u32's
        # range caps the speed at a u32's largest, as motor.rs's `ceil() as u32` does.
        huge = 10 ** 400
        cases = ((("parameters", "throttle_margin", 1e308),), (("parameters", "kv", 1e-310),),
                 (("sweep", "top_rpm", 1e306),), (("sweep", "top_rpm", 1.79e308),),
                 (("parameters", "throttle_margin", 1e308), ("parameters", "kv", 1e308)),
                 (("parameters", "kv", 5e-324), ("supply", "voltage_mv", 1)),
                 (("parameters", "kv", huge),), (("parameters", "cell_rating_g", huge),))
        expected = (1999, 1999, 1999, 1999, 1, 1999, None, 664)
        for members, throttle_max in zip(cases, expected):
            def change(config, members=members):
                for outer, name, value in members:
                    config[outer][name] = value

            head = self.head(change)
            self.assertEqual(head["throttle_max"], throttle_max, members)
            # The report's two facts take the head as it is.
            analyze.supply_words(head)
            analyze.limits_words(head)
        self.assertIsNone(self.head(lambda config: config["parameters"].update(kv=huge))["supply_top_rpm"])
        self.assertIsNone(self.head(lambda config: config["parameters"].update(cell_rating_g=huge))["cell_rating_g"])
        self.assertIsNone(analyze.json_number(huge))
        self.assertEqual(analyze.throttle_ceiling(7210, 1e308, 1e-310, 8.986), 1999)
        # And the whole run: every output written, the check unharmed.
        folder = self.copy_of(self.three, "absurd")
        path = os.path.join(folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        config["sweep"]["top_rpm"] = 1e306
        config["parameters"].update(kv=huge, cell_rating_g=huge, throttle_margin=1e308)
        with open(path, "w") as file:
            json.dump(config, file)
        status, printed = run_main([folder, "--out", os.path.join(self.folder, "absurd_report")])
        self.assertEqual(status, analyze.EXIT_PASSED, printed)
        self.assertIn("wrote report.html", printed)

    def test_the_head_s_numbers_from_their_text_as_doubles(self):
        # kv 2503.6 at 8,986 mV, from its JSON text as a double: 22497.3496 RPM, where single
        # precision would print 22497.4 to six digits.
        def worn(config):
            config["parameters"].update(kv=2503.6)

        self.assertAlmostEqual(self.head(worn)["supply_top_rpm"], 22497.3496, delta=1e-9)

    def test_dry_run_is_config_json_s_member_alone(self):
        self.assertIs(analyze.dry_run_member("yes"), True)
        self.assertIs(analyze.dry_run_member("no"), False)
        self.assertIs(analyze.dry_run_member(True), True)
        self.assertIs(analyze.dry_run_member(False), False)
        for other in (None, "", "Yes", 1, "maybe"):
            self.assertIsNone(analyze.dry_run_member(other), other)
        self.assertIs(self.reference["experiment"]["dry_run"], False)
        # Without the member, null: README.txt and the flags, which find_dry_run falls back on, are
        # not results.json's to read. The reference reads config.json from the file, as the board.
        folder = self.copy_of(self.made, "no_dry_run_member")
        path = os.path.join(folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        del config["dry_run"]
        with open(path, "w") as file:
            json.dump(config, file, indent=2)
        experiment = analyze.analyze([folder]).experiments[0][0]
        self.assertIsNone(analyze.expected_results(experiment)["experiment"]["dry_run"])
        dry = fake_experiment.make_experiment(os.path.join(self.folder, "dry"), quiet_setup(dry_run=True, cell=False))
        self.assertIs(analyze.expected_results(analyze.analyze([dry.folder]).experiments[0][0])["experiment"]["dry_run"],
                      True)

    def test_a_room_four_db_quieter(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "quieter"),
                                               quiet_setup(room_change_db={"bottom": -4.0}))
        room = analyze.expected_results(analyze.analyze([made.folder]).experiments[0][0])["summary"]["room"]
        self.assertEqual([room[position]["changed"] for position in analyze.POSITIONS], [None, None, True])
        bottom = room["bottom"]
        self.assertAlmostEqual(bottom["after_dba"] - bottom["before_dba"], -4.0, delta=0.002)

    def test_exactly_three_db_is_no_change(self):
        # points.csv's silence at 40.000 dB(A) and silence after at 43.000 at the bottom microphone:
        # a change of exactly 3.0 dB, which is not past 3 dB. Written into the file, which the
        # reference reads as the board reads it.
        folder = self.copy_of(self.two, "three_db")

        def levels(rows):
            header = rows[0]
            for row in rows[1:]:
                if row[header.index("kind")] == "silence":
                    row[header.index("sound_bottom_dba")] = "40.000"
                elif row[header.index("kind")] == "silence_after":
                    row[header.index("sound_bottom_dba")] = "43.000"
            return rows

        rewrite_rows(os.path.join(folder, "points.csv"), levels)
        experiment = analyze.analyze([folder]).experiments[0][0]
        room = analyze.expected_results(experiment)["summary"]["room"]
        self.assertEqual((room["bottom"]["before_dba"], room["bottom"]["after_dba"]), (40.0, 43.0))
        self.assertIs(room["bottom"]["changed"], False)
        self.assertAlmostEqual(room["bottom"]["floor_dba"], 10.0 * math.log10((1e4 + 10.0 ** 4.3) / 2.0), delta=1e-12)

    # --- the reference ---------------------------------------------------------------------------

    def test_the_reference_holds_points_csv_s_numbers_as_printed(self):
        # Every dwell's numbers as points.csv printed them, read as doubles, its g/W their quotient:
        # nothing of telemetry.csv, the WAV files or the analyzer's own zero line.
        with open(os.path.join(self.made.folder, "points.csv"), newline="") as file:
            printed = [row for row in csv.DictReader(file) if row["kind"] == "dwell"]
        columns = analyze.DWELL_COLUMNS
        rows = self.reference["dwells"]["rows"]
        self.assertEqual(len(rows), len(printed))
        for row, text in zip(rows, printed):
            for name in ("target_rpm", "rpm", "thrust_g", "power_w", "power_less_idle_w", "current_a",
                         "sound_top_dba", "sound_plane_dba", "sound_bottom_dba"):
                self.assertEqual(row[columns.index(name)], float(text[name]), name)
            thrust, less_idle = row[columns.index("thrust_g")], row[columns.index("power_less_idle_w")]
            self.assertEqual(row[columns.index("grams_per_watt")], thrust / less_idle)
            self.assertEqual(row[columns.index("flags")], text["flags"])
            self.assertEqual(row[:4], [int(text["sweep"]), 1, text["leg"], int(text["index"])])
        # The analyzer's own thrust, from the zero line through the zeros that drifted, is another.
        dwell = [row for row in self.experiment.rows if row.label == SECOND_POINT][0]
        copied = self.dwell_row(self.reference, 1, "up", 2)[columns.index("thrust_g")]
        self.assertNotEqual(dwell.derived["thrust_zero_line_g"], copied)
        self.assertEqual(dwell.board["thrust_g"], copied)

    def test_the_reference_s_shape(self):
        reference = self.reference
        self.assertEqual(list(reference), ["format", "experiment", "summary", "dwells"])
        self.assertEqual(reference["format"], "propeller_prober results 2")
        self.assertEqual(list(reference["summary"]), ["duration_s", "points", "flags", "card_bytes", "ranges",
                                                      "best_grams_per_watt", "room", "stops", "warnings"])
        self.assertEqual(list(reference["summary"]["ranges"]), list(analyze.RESULTS_RANGED))
        self.assertEqual(list(reference["summary"]["flags"]), list(analyze.RESULTS_COUNTED_FLAGS) + ["other"])
        self.assertEqual(list(reference["summary"]["room"]), list(analyze.POSITIONS))
        self.assertEqual(reference["experiment"]["base"], self.base.id)
        self.assertEqual(len(reference["dwells"]["rows"]), sum(1 for window in self.made.windows
                                                               if window.kind == "dwell"))
        for name in ("made", "made_by", "notes"):
            self.assertNotIn(name, reference)
        json.dumps(reference)

    def test_the_summary_worked_out_by_hand(self):
        # Two sweeps of 5 points up and 4 down, sweep 2's first down dwell unsettled and sweep 1's
        # top turned by the range rule; the fake's slow write its one warning; no stop.
        summary = self.reference["summary"]
        self.assertEqual(summary["points"], {"planned": 18, "recorded": 18, "settled": 17, "unsettled": 1,
                                             "aborted": 0})
        self.assertEqual((summary["flags"]["in_range"], summary["flags"]["unsettled"], summary["flags"]["other"]),
                         (1, 1, 0))
        # config.json's times, written to the second: the windows' span from Start, cut to a second.
        span_s = math.floor((self.made.windows[-1].end_us - fake_experiment.START_US) / 1e6)
        self.assertEqual(summary["duration_s"], float(span_s))
        # Every file of the folder, its audio/ too.
        total = 0
        for walked, _, names in os.walk(self.made.folder):
            total += sum(os.path.getsize(os.path.join(walked, name)) for name in names)
        self.assertEqual(summary["card_bytes"], total)
        # The ranges and the best g/W over the dwells as printed.
        with open(os.path.join(self.made.folder, "points.csv"), newline="") as file:
            printed = [row for row in csv.DictReader(file) if row["kind"] == "dwell"]
        speeds = [float(row["rpm"]) for row in printed]
        self.assertEqual(summary["ranges"]["rpm"], {"min": min(speeds), "max": max(speeds), "dwells": 18})
        ratios = [float(row["thrust_g"]) / float(row["power_less_idle_w"]) for row in printed
                  if "unsettled" not in row["flags"]]
        self.assertEqual(summary["best_grams_per_watt"]["grams_per_watt"], max(ratios))
        levels = [float(row["sound_top_dba"]) for row in printed]
        self.assertEqual(summary["ranges"]["sound_top_dba"], {"min": min(levels), "max": max(levels), "dwells": 18})
        # The room from the two silences as printed, at each microphone.
        silences = {}
        with open(os.path.join(self.made.folder, "points.csv"), newline="") as file:
            for row in csv.DictReader(file):
                if row["kind"] in ("silence", "silence_after"):
                    silences[row["kind"]] = row
        for position in analyze.POSITIONS:
            room = summary["room"][position]
            quantity = f"sound_{position}_dba"
            self.assertEqual((room["before_dba"], room["after_dba"], room["changed"]),
                             (float(silences["silence"][quantity]), float(silences["silence_after"][quantity]), False))
        self.assertEqual((summary["stops"], summary["warnings"]), ([], [["card_slow", 1]]))

    # --- check_results ----------------------------------------------------------------------------

    def test_the_reference_written_as_results_json_passes(self):
        experiment, results = self.checked()
        self.assertEqual(experiment.problems, [])
        self.assertEqual(results["disagreements"], [])
        self.assertTrue(all(entry["verdict"] in ("agrees", "disagrees") for entry in results["comparisons"]))
        self.assertEqual(results["verdict"], "passed")
        self.assertEqual(results["compared"], members_compared(self.reference))

    def test_the_verdict_in_every_output(self):
        folder = self.copy_of(self.made, "outputs")
        write_results(folder, self.reference)
        out = os.path.join(self.folder, "outputs_report")
        status, printed = run_main([folder, self.base.folder, "--out", out])
        self.assertEqual(status, 0)
        self.assertIn("  results.json: agrees with the analyzer's reference", printed)
        with open(os.path.join(out, "experiments.csv"), newline="") as file:
            rows = {row["experiment"]: row for row in csv.DictReader(file)}
        self.assertEqual((rows[self.made.id]["results_json"], rows[self.base.id]["results_json"]), ("passed", ""))
        with open(os.path.join(out, "analysis.json")) as file:
            document = json.load(file)
        by_id = {entry["summary"]["experiment"]: entry for entry in document["experiments"]}
        self.assertEqual(by_id[self.made.id]["results_check"]["verdict"], "passed")
        self.assertIsNone(by_id[self.base.id]["results_check"])
        settled = by_id[self.made.id]["settled"]["thrust_g"]
        self.assertEqual(list(settled[0]), list(analyze.POINT_COLUMNS))
        with open(os.path.join(out, "check.csv"), newline="") as file:
            results_rows = [row for row in csv.DictReader(file) if row["where"].startswith("results.json:")]
        self.assertEqual(len(results_rows), members_compared(self.reference))
        self.assertEqual({row["verdict"] for row in results_rows}, {"agrees"})
        with open(os.path.join(out, "report.html")) as file:
            page = file.read()
        self.assertIn("<h3>The board's report</h3>", page)
        self.assertIn("results.json agrees.</strong>", page)
        # The analyzer's own analysis, as it was.
        self.assertIn("<th class=\"number\">g/W less idle</th>", page)
        self.assertIn("<dt>Limits at the experiment&#x27;s voltage</dt>", page)
        self.assertIn("Δ less idle (W)", page)

    def test_a_number_worked_out_and_a_number_copied_are_named(self):
        # g/W, worked out, a ten-thousandth off; the speed, copied, a bit of its last place off.
        document = copy.deepcopy(self.reference)
        row = self.dwell_row(document, 1, "up", 2)
        row[analyze.DWELL_COLUMNS.index("grams_per_watt")] *= 1.0 + 1e-4
        speed = analyze.DWELL_COLUMNS.index("rpm")
        row[speed] = math.nextafter(row[speed], math.inf)
        _, results = self.checked(document)
        self.assertEqual(results["verdict"], "failed")
        self.assertEqual(sorted((entry["where"], entry["quantity"]) for entry in results["disagreements"]),
                         [(f"results.json: dwells, {SECOND_POINT}", "grams_per_watt"),
                          (f"results.json: dwells, {SECOND_POINT}", "rpm")])
        words = [analyze.results_words(entry) for entry in results["disagreements"]]
        self.assertTrue(all(SECOND_POINT in line for line in words))
        # A failure is the exit status 1.
        folder = self.copy_of(self.made, "ten_thousandth_exit")
        write_results(folder, document)
        status, printed = run_main([folder, "--out", os.path.join(self.folder, "failed_report")])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertIn(f"results.json: dwells, {SECOND_POINT}: grams_per_watt", printed)

    def test_a_change_within_the_printing_passes(self):
        # Worked-out numbers written in full, 2e-7 of the value off, or to six digits: inside half a
        # unit in the sixth significant digit.
        document = copy.deepcopy(self.reference)
        row = self.dwell_row(document, 1, "up", 2)
        column = analyze.DWELL_COLUMNS.index("grams_per_watt")
        row[column] = decimal.Decimal(repr(row[column] * (1.0 + 2e-7)))
        document["summary"]["duration_s"] = decimal.Decimal(f"{document['summary']['duration_s']:.3f}")
        floor = document["summary"]["room"]["bottom"]["floor_dba"]
        document["summary"]["room"]["bottom"]["floor_dba"] = decimal.Decimal(fake_experiment.six_significant_digits(floor))
        _, results = self.checked(document)
        self.assertEqual(results["verdict"], "passed",
                         [analyze.results_words(entry) for entry in results["disagreements"]])

    def test_how_each_member_is_compared(self):
        agree = analyze.results_agree
        # A whole number equal, however long.
        self.assertEqual(agree("card_bytes", 431980544, 431980544)[0], "agrees")
        self.assertEqual(agree("card_bytes", 431980545, 431980544)[0], "disagrees")
        self.assertEqual(agree("recorded", 10 ** 30, 10 ** 30)[0], "agrees")
        # A number copied the very double, whatever its printing.
        self.assertEqual(agree("rpm", decimal.Decimal("3000.50"), 3000.5)[0], "agrees")
        self.assertEqual(agree("rpm", 3001, 3001.0)[0], "agrees")
        self.assertEqual(agree("rpm", decimal.Decimal("3000.500001"), 3000.5)[0], "disagrees")
        self.assertEqual(agree("min", decimal.Decimal("4.49939"), 4.49939)[0], "agrees")
        # A number worked out within half a unit in its sixth digit: 4.63586 is good to 0.000005.
        self.assertEqual(agree("grams_per_watt", decimal.Decimal("4.63586"), 4.635858)[0], "agrees")
        self.assertEqual(agree("grams_per_watt", decimal.Decimal("4.63587"), 4.635858)[0], "disagrees")
        self.assertEqual(agree("floor_dba", decimal.Decimal("36.2440"), 36.244004)[0], "agrees")
        self.assertEqual(agree("duration_s", decimal.Decimal("887.000"), 887.0004)[0], "agrees")
        self.assertEqual(agree("duration_s", decimal.Decimal("887.000"), 887.0006)[0], "disagrees")
        # Words and booleans equal; a boolean is no number, nor a number a boolean.
        self.assertEqual(agree("leg", "up", "up")[0], "agrees")
        self.assertEqual(agree("changed", True, True)[0], "agrees")
        self.assertEqual(agree("changed", 1, True)[0], "disagrees")
        self.assertEqual(agree("thrust_g", True, 1.0)[0], "disagrees")
        self.assertEqual(agree("planned", None, None)[0], "agrees")
        self.assertEqual(agree("planned", 9, None)[0], "disagrees")

    def test_a_missing_row_and_an_extra_row_are_named(self):
        document = copy.deepcopy(self.reference)
        document["dwells"]["rows"] = [row for row in document["dwells"]["rows"] if row[:4] != [1, 1, "up", 1]]
        extra = list(self.dwell_row(document, 1, "up", 2))
        extra[3] = 9
        document["dwells"]["rows"].append(extra)
        _, results = self.checked(document)
        self.assertEqual(sorted((entry["where"], entry["reason"]) for entry in results["disagreements"]),
                         [("results.json: dwells, sweep 1, up leg, point 1 (3000 RPM)",
                           "in the analyzer's reference, not in results.json"),
                          ("results.json: dwells, sweep 1, up leg, point 9 (4000 RPM)",
                           "in results.json, not in the analyzer's reference")])

    def test_rows_are_matched_by_occurrence_and_by_what_their_keys_are(self):
        keys = ("sweep", "attempt", "leg", "index")
        # A file written before the attempt column, its sweep retried, has two rows with the same
        # keys: each is matched by its occurrence, the first with the first.
        rows = [{"sweep": 1, "attempt": 1, "leg": "up", "index": 1, "thrust_g": 1.0},
                {"sweep": 1, "attempt": 1, "leg": "up", "index": 1, "thrust_g": 2.0}]
        self.assertEqual([row["thrust_g"] for row in analyze.keyed_rows(rows, keys).values()], [1.0, 2.0])
        # 1 and a printed 1.00000 are one key; true is none of them, though Python counts it equal to
        # 1; a list keys nothing of the reference's, and is never an error.
        self.assertEqual(list(analyze.keyed_rows([{"sweep": decimal.Decimal("1.00000")}], ("sweep",))), [(1, 1)])
        self.assertNotIn((1, 1), analyze.keyed_rows([{"sweep": True}], ("sweep",)))
        self.assertNotIn((1, 1), analyze.keyed_rows([{"sweep": [1]}], ("sweep",)))
        # A dwell whose sweep and attempt are printed true: in results.json alone, and the
        # reference's row missing from it.
        document = copy.deepcopy(self.reference)
        row = self.dwell_row(document, 1, "up", 2)
        row[0] = row[1] = True
        _, results = self.checked(document)
        self.assertEqual(sorted((entry["where"], entry["reason"]) for entry in results["disagreements"]),
                         [(f"results.json: dwells, {SECOND_POINT}", "in the analyzer's reference, not in results.json"),
                          ("results.json: dwells, sweep True, up leg, point 2 (4000 RPM)",
                           "in results.json, not in the analyzer's reference")])

    def test_dwells_in_the_format_s_shape_and_order(self):
        # Each row an array of the table's columns: a row of another shape is named, whatever it holds.
        document = copy.deepcopy(self.reference)
        document["dwells"]["rows"] = [dict(zip(analyze.DWELL_COLUMNS, row)) for row in document["dwells"]["rows"]]
        _, results = self.checked(document)
        shape = [entry["where"] for entry in results["disagreements"] if entry["quantity"] == "row"
                 and entry["reason"] == f"a row that is not {len(analyze.DWELL_COLUMNS)} cells, as the table's columns are"]
        self.assertEqual(shape, ["results.json: dwells"] * len(self.reference["dwells"]["rows"]))
        # The rows in file order: reversed, named once, at the first pair out of it.
        document = copy.deepcopy(self.reference)
        document["dwells"]["rows"].reverse()
        _, results = self.checked(document)
        self.assertEqual([(entry["where"], entry["quantity"]) for entry in results["disagreements"]],
                         [("results.json: dwells", "rows")])
        self.assertTrue(results["disagreements"][0]["reason"].startswith("its rows are not in the format's order: "))
        # The columns the format's, named once otherwise.
        document = copy.deepcopy(self.reference)
        document["dwells"]["columns"] = list(analyze.DWELL_COLUMNS[:-1]) + ["flagged"]
        _, results = self.checked(document)
        self.assertIn(("results.json: dwells", "columns"),
                      [(entry["where"], entry["quantity"]) for entry in results["disagreements"]])

    def test_the_summary_s_members_each_named(self):
        cases = {
            "lacks": (lambda summary: summary.pop("ranges"), ("ranges", "results.json lacks this member")),
            "beyond": (lambda summary: summary.update(deltas=[]), ("deltas", "a member the format does not have")),
            "flag beyond": (lambda summary: summary["flags"].update(dry_run=1),
                            ("flags.dry_run", "a member the format does not have")),
            "a range's least": (lambda summary: summary["ranges"]["rpm"].update(min=1.0), ("ranges.rpm.min", "")),
            "a count": (lambda summary: summary["points"].update(planned=19), ("points.planned", "")),
            "the room": (lambda summary: summary["room"]["bottom"].update(changed=True), ("room.bottom.changed",
                                                                                       "not the same")),
        }
        for name, (change, expected) in cases.items():
            document = copy.deepcopy(self.reference)
            change(document["summary"])
            _, results = self.checked(document)
            self.assertEqual([(entry["quantity"], entry["reason"]) for entry in results["disagreements"]], [expected],
                             name)
        # No best g/W where the reference has one: each of its members named.
        document = copy.deepcopy(self.reference)
        document["summary"]["best_grams_per_watt"] = None
        _, results = self.checked(document)
        self.assertEqual(len(results["disagreements"]), len(self.reference["summary"]["best_grams_per_watt"]))
        self.assertTrue(all(entry["quantity"].startswith("best_grams_per_watt.") for entry in results["disagreements"]))

    def test_the_stops_and_the_warnings_in_their_order(self):
        # A stop and two codes of warnings beside the fake's slow write, in events.csv's time order.
        folder = self.copy_of(self.made, "codes")
        path = os.path.join(folder, "events.csv")
        with open(path, newline="") as file:
            rows = list(csv.reader(file))
        last_us = int(rows[-1][0])
        rows += [[str(last_us + 1), "", "warning", f"warning time_us={last_us + 1} code=bad_replies text=12 %"],
                 [str(last_us + 2), "", "stop", f"stop time_us={last_us + 2} reason=client value=browser1"],
                 [str(last_us + 3), "", "warning", f"warning time_us={last_us + 3} code=bad_replies text=11 %"],
                 [str(last_us + 4), "", "stop", f"stop time_us={last_us + 4} value=-"]]
        with open(path, "w", newline="") as file:
            csv.writer(file, lineterminator="\n").writerows(rows)
        experiment = analyze.analyze([folder]).experiments[0][0]
        experiment.names.add("results.json")
        reference = analyze.expected_results(experiment)
        self.assertEqual(reference["summary"]["stops"], [["client", 1], ["-", 1]])
        self.assertEqual(reference["summary"]["warnings"], [["card_slow", 1], ["bad_replies", 2]])
        write_results(folder, reference)
        self.assertEqual(analyze.check_results(experiment)["verdict"], "passed")
        for change, expected in (
                (lambda summary: summary.update(warnings=[["bad_replies", 2], ["card_slow", 1]]),
                 [("warnings", "its codes are not in the order they first came in events.csv")]),
                (lambda summary: summary.update(stops=[["client", 1]]),
                 [("stops.-", "in events.csv, not in results.json")]),
                (lambda summary: summary.update(stops=[["client", 1], ["-", 1], ["force_limit", 1]]),
                 [("stops.force_limit", "in results.json, not in events.csv")]),
                (lambda summary: summary.update(stops=[["client", 2], ["-", 1]]), [("stops.client", "")]),
                (lambda summary: summary.update(warnings=None),
                 [("warnings", "results.json has none where events.csv has codes")])):
            document = copy.deepcopy(reference)
            change(document["summary"])
            write_results(folder, document)
            results = analyze.check_results(experiment)
            self.assertEqual([(entry["quantity"], entry["reason"]) for entry in results["disagreements"]], expected)
        # Without events.csv, none: an object there, however empty, is named.
        os.remove(path)
        experiment = analyze.analyze([folder]).experiments[0][0]
        experiment.names.add("results.json")
        reference = analyze.expected_results(experiment)
        self.assertEqual((reference["summary"]["stops"], reference["summary"]["warnings"]), (None, None))
        document = copy.deepcopy(reference)
        document["summary"]["stops"] = []
        write_results(folder, document)
        results = analyze.check_results(experiment)
        self.assertEqual([(entry["quantity"], entry["reason"]) for entry in results["disagreements"]],
                         [("stops", "results.json has codes where events.csv has none")])

    def test_the_folder_s_bytes_as_they_are_and_before_the_run_s_end(self):
        folder = self.copy_of(self.made, "bytes")
        experiment = analyze.analyze([folder]).experiments[0][0]
        experiment.names.add("results.json")
        reference = analyze.expected_results(experiment)
        write_results(folder, reference)
        self.assertEqual(analyze.check_results(experiment)["verdict"], "passed")
        self.assertEqual(analyze.appended_after_report(experiment), [])
        # The run's end: a command and a warning said while the report was written, then the
        # report's event, added to events.csv after the board counted the folder and read its
        # stops and warnings; and a line said 5 s before the report, which the board would have
        # read had it been on the card.
        path = os.path.join(folder, "events.csv")
        with open(path, newline="") as file:
            rows = list(csv.reader(file))
        end_us = int(rows[-1][0]) + 10_000_000
        event = (f"event time_us={end_us} kind=report text={self.made.id}: results.json written, 18 dwells, in 412 ms; "
                 "the card's thread kept 7810 bytes of its stack")
        added = [[str(end_us - 5_000_000), "", "warning", f"warning time_us={end_us - 5_000_000} code=hx711_late text=x"],
                 [str(end_us - 300_000), "browser1", "command", "status"],
                 [str(end_us - 200_000), "", "warning", f"warning time_us={end_us - 200_000} code=card_low text=y"],
                 [str(end_us), "", "event", event]]
        with open(path, "w", newline="") as file:
            csv.writer(file, lineterminator="\n").writerows(rows + added)
        buffer = io.StringIO()
        csv.writer(buffer, lineterminator="\n").writerows(added)
        sizes = [len(line.encode("ascii")) + 1 for line in buffer.getvalue().splitlines()]
        # Read again, as events.csv now holds more: each run of last rows from the report's writing
        # on, by the line it begins at -- the header is line 0, so the rows read are lines 1 on.
        experiment = analyze.analyze([folder]).experiments[0][0]
        first = len(rows) + 1
        self.assertEqual(analyze.appended_after_report(experiment),
                         [(first, sizes[1] + sizes[2] + sizes[3]), (first + 1, sizes[2] + sizes[3]),
                          (first + 2, sizes[3])])
        # The board's count, before the last three rows, the warning said while it wrote among
        # them: agrees.
        document = copy.deepcopy(reference)
        document["summary"]["card_bytes"] = reference["summary"]["card_bytes"] + sizes[0]
        document["summary"]["warnings"] = [["card_slow", 1], ["hx711_late", 1]]
        write_results(folder, document)
        results = analyze.check_results(experiment)
        self.assertEqual(results["verdict"], "passed", [analyze.results_words(entry) for entry in results["disagreements"]])
        # The warnings as the file holds them now agree too, as a report made again counts them.
        document["summary"]["warnings"] = [["card_slow", 1], ["hx711_late", 1], ["card_low", 1]]
        write_results(folder, document)
        self.assertEqual(analyze.check_results(experiment)["verdict"], "passed")
        # Before the old lines too: no count the board could have made, named.
        document["summary"]["card_bytes"] = reference["summary"]["card_bytes"]
        document["summary"]["warnings"] = [["card_slow", 1]]
        write_results(folder, document)
        results = analyze.check_results(experiment)
        self.assertEqual([(entry["quantity"], entry["reason"]) for entry in results["disagreements"]],
                         [("card_bytes", "neither the folder's bytes nor those before a run's end added its report's "
                                         "rows to events.csv"),
                          ("warnings.hx711_late", "in events.csv, not in results.json"),
                          ("warnings.card_low", "in events.csv, not in results.json")])

    def test_the_board_s_reading_of_its_files(self):
        # A line's cells as the crate's points_csv.rs reads them: a text quoted for its commas and
        # quotes, a cell missing at the end, anything after a closing quote kept, a quote that never
        # closes, which no cell carries on to the next line.
        cells = analyze.board_cells
        self.assertEqual(cells('12,,warning,"warning code=x text=a, ""b"""'),
                         (["12", "", "warning", 'warning code=x text=a, "b"'], True))
        self.assertEqual(cells(""), ([""], True))
        self.assertEqual(cells("a,"), (["a", ""], True))
        self.assertEqual(cells('"ab"cd,e"f'), (["abcd", 'e"f'], True))
        self.assertEqual(cells('1,"open'), (["1"], False))
        # Its lines: LF ends, a CR before one dropped, a cut last line and one past the longest left
        # out, each kept line numbered by its place in the file.
        longest = "x" * analyze.RESULTS_LONGEST_ROW
        data = f"h\r\n{longest}\n{longest}x\n\xff\ncut".encode("latin-1")
        self.assertEqual(analyze.board_lines(data), [(0, "h"), (1, longest), (3, "\ufffd")])
        # config.json as the board reads it: an object of at most 16 KB, 4,096 values and 16 levels,
        # in UTF-8, with no NaN and no half of a surrogate pair; config.json.new never; a name given
        # twice its last value.
        folder = os.path.join(self.folder, "board_config")
        os.makedirs(folder, exist_ok=True)

        def read(data, name="config.json"):
            for old in ("config.json", "config.json.new"):
                if os.path.exists(os.path.join(folder, old)):
                    os.remove(os.path.join(folder, old))
            with open(os.path.join(folder, name), "wb") as file:
                file.write(data)
            return analyze.board_config(analyze.Experiment(analyze.Folder(folder)))

        self.assertEqual(read(b'{"id": "x", "sweep": {"sweeps": 1}, "id": "y"}'), {"id": "y", "sweep": {"sweeps": 1}})
        self.assertEqual(read(b'{"id": "x"}', "config.json.new"), {})
        many = ", ".join(["0"] * (analyze.CONFIG_MOST_VALUES - 3))
        self.assertEqual(read(f'{{"a": [{many}], "b": 1}}'.encode("ascii"))["b"], 1)
        self.assertEqual(read(f'{{"a": [{many}, 0], "b": 1}}'.encode("ascii")), {})
        # The object a level, each list another: 16 read, 17 refused.
        deep = "[" * (analyze.CONFIG_DEEPEST - 1) + "]" * (analyze.CONFIG_DEEPEST - 1)
        self.assertIn("a", read(f'{{"a": {deep}}}'.encode("ascii")))
        self.assertEqual(read(f'{{"a": [{deep}]}}'.encode("ascii")), {})
        # A name given twice counts twice: 4,096 values but for the second "b", which makes 4,097.
        self.assertEqual(read(f'{{"a": [{many}], "b": 1, "b": 2}}'.encode("ascii")), {})
        # 16 KB read, a byte more refused; a whole surrogate pair is one character.
        start, end = b'{"a": "\\ud83d\\ude00", "b": "', b'"}'
        filled = start + b"x" * (analyze.CONFIG_LARGEST_BYTES - len(start) - len(end)) + end
        self.assertEqual(len(filled), analyze.CONFIG_LARGEST_BYTES)
        self.assertEqual(read(filled)["a"], "\U0001f600")
        for unreadable in (b'{"a": NaN}', b'{"a": "\\ud83d"}', b'{"\\ude00": 1}', b'{"a": "\xff"}', b"[1]",
                           b'{"a": 1,}', filled[:-2] + b'x"}'):
            self.assertEqual(read(unreadable), {}, unreadable[:40])

    def test_the_crate_s_rules_line_for_line(self):
        # The run's moments, read as the crate's files.rs reads them.
        read = analyze.unix_ms_from_iso_8601
        self.assertEqual(read("1970-01-01T00:00:00Z"), 0)
        self.assertEqual(read("2026-12-06T15:10:02+01:00"), read("2026-12-06T09:10:02-05:00"))
        self.assertEqual(read("2026-12-06T15:10:02+01:00") - read("2026-12-06T14:10:02Z"), 0)
        self.assertEqual(read("2024-02-29T00:00:00Z") + 86_400_000, read("2024-03-01T00:00:00Z"))
        for text in ("2026-02-29T00:00:00Z", "2026-12-06T24:00:00Z", "2026-12-06 15:10:02Z", "2026-12-06T15:10:02z",
                     "2026-12-06T15:10:02+01:60", "2026-12-06T15:10:02", "２０２６-12-06T15:10:02Z", None, 7):
            self.assertIsNone(read(text), text)
        self.assertIsNotNone(read("0000-03-01T00:00:00Z"))
        self.assertEqual(analyze.duration_seconds({"started": "2026-12-06T15:10:02+01:00",
                                                   "finished": "2026-12-06T15:24:49+01:00"}), 887.0)
        self.assertIsNone(analyze.duration_seconds({"started": "2026-12-06T15:10:02+01:00"}))
        # The dwells planned, by points.rs's legs.
        def planned(sweep):
            return analyze.planned_dwells({"sweep": sweep})

        example = {"start_rpm": 3000, "top_rpm": 14000, "step_up_rpm": 1000, "step_down_rpm": 1000,
                   "down_offset_rpm": 500, "sweeps": 1}
        self.assertEqual(planned(example), 23)
        self.assertEqual(planned(dict(example, sweeps=3)), 69)
        self.assertEqual(planned(dict(example, sweeps=3.0)), 69)
        self.assertEqual(planned(dict(example, down_offset_rpm=None)), 23)
        self.assertEqual(planned(dict(example, start_rpm=3000.0000001)), 23)
        for unreadable in (dict(example, sweeps=2.5), dict(example, sweeps=-1), dict(example, top_rpm="14000"),
                           dict(example, start_rpm=1000, step_up_rpm=100), dict(example, step_up_rpm=0)):
            self.assertIsNone(planned(unreadable), unreadable)
        self.assertEqual(planned(dict(example, sweeps=analyze.LARGEST_U32)), analyze.LARGEST_U32)
        # A line's field, before its text.
        self.assertEqual(analyze.line_field("stop time_us=3 reason=force_limit value=1", "reason"), "force_limit")
        self.assertIsNone(analyze.line_field("warning time_us=4 text=a code=x", "code"))
        self.assertEqual(analyze.line_field("warning time_us=4 code= text=a", "code"), "")

    def test_config_json_s_whole_numbers_copied_whole(self):
        # A whole number copied from config.json, ten digits long as a hand may make one: printed
        # to six significant digits, or 4,000 off, it is not config.json's.
        folder = self.copy_of(self.made, "whole_numbers")
        path = os.path.join(folder, "config.json")
        with open(path) as file:
            config = json.load(file)
        config["propeller"]["diameter_mm"] = 1800001234
        with open(path, "w") as file:
            json.dump(config, file, indent=2)
        experiment = analyze.analyze([folder]).experiments[0][0]
        experiment.names.add("results.json")
        reference = analyze.expected_results(experiment)
        for printed, verdict in ((1800001234, "passed"), (decimal.Decimal("1.80000e9"), "failed"),
                                 (1800005234, "failed")):
            document = copy.deepcopy(reference)
            document["experiment"]["propeller"]["diameter_mm"] = printed
            write_results(folder, document)
            results = analyze.check_results(experiment)
            self.assertEqual(results["verdict"], verdict, printed)
            if verdict == "failed":
                self.assertEqual([(entry["where"], entry["quantity"]) for entry in results["disagreements"]],
                                 [("results.json: experiment", "propeller.diameter_mm")])
        # A decimal copied is the same double, never within a printing: the propeller's weighed mass.
        document = copy.deepcopy(reference)
        document["experiment"]["propeller"]["weighed_mass_g"] = decimal.Decimal("3.0210001")
        write_results(folder, document)
        results = analyze.check_results(experiment)
        self.assertEqual([entry["quantity"] for entry in results["disagreements"]], ["propeller.weighed_mass_g"])

    def test_numbers_past_a_double_s_range_are_named(self):
        # A number of results.json past a double's range, as a decimal or as an integer token, and a
        # key or a column name that is a list: each a disagreement named, never an error.
        document = copy.deepcopy(self.reference)
        document["summary"]["duration_s"] = decimal.Decimal("1e400")
        document["summary"]["card_bytes"] = 10 ** 400
        self.dwell_row(document, 1, "up", 2)[0] = [1]
        self.dwell_row(document, 1, "down", 1)[3] = 10 ** 400
        _, results = self.checked(document)
        self.assertEqual(results["verdict"], "failed")
        named = [(entry["where"], entry["quantity"], entry["reason"]) for entry in results["disagreements"]]
        self.assertIn(("results.json: summary", "duration_s", "results.json's number is beyond a double's range"), named)
        self.assertIn(("results.json: summary", "card_bytes",
                       "neither the folder's bytes nor those before a run's end added its report's rows to events.csv"),
                      named)
        for label in ("sweep [1], up leg, point 2 (4000 RPM)", f"sweep 1, down leg, point {10 ** 400} (6500 RPM)"):
            self.assertIn((f"results.json: dwells, {label}", "row", "in results.json, not in the analyzer's reference"),
                          named)
        entry = [entry for entry in results["disagreements"] if entry["quantity"] == "duration_s"][0]
        self.assertIn("duration_s: results.json 1E+400", analyze.results_words(entry))
        self.assertEqual(analyze.number_agrees(decimal.Decimal("1e400"), 1.0), (False, None))

    def test_a_baseline_s_propeller_printed_whole_or_null(self):
        # A baseline has no propeller: config.json's member is null, and results.json's copy has
        # each member null, whether the board prints the object with null members or null itself.
        folder = os.path.join(self.folder, "baseline_null", self.base.id)
        shutil.copytree(self.base.folder, folder)
        experiment = analyze.analyze([folder]).experiments[0][0]
        experiment.names.add("results.json")
        reference = analyze.expected_results(experiment)
        self.assertEqual(set(reference["experiment"]["propeller"].values()), {None})
        for propeller in (reference["experiment"]["propeller"], None):
            document = copy.deepcopy(reference)
            document["experiment"]["propeller"] = propeller
            write_results(folder, document)
            results = analyze.check_results(experiment)
            self.assertEqual(results["verdict"], "passed", propeller)
        # A propeller's results.json with no propeller member at all lacks it.
        document = copy.deepcopy(self.reference)
        del document["experiment"]["propeller"]
        _, results = self.checked(document)
        self.assertEqual([(entry["quantity"], entry["reason"]) for entry in results["disagreements"]],
                         [("propeller", "results.json lacks this member")])

    def test_the_base_named_is_copied_never_read(self):
        # config.json's base, as its text: another id is named; the base itself is never opened, so
        # removed from the inputs or not, the check is the same.
        document = copy.deepcopy(self.reference)
        document["experiment"]["base"] = "2026-12-06_1400_other"
        _, results = self.checked(document)
        self.assertEqual([(entry["where"], entry["quantity"]) for entry in results["disagreements"]],
                         [("results.json: experiment", "base")])

    def test_another_format_is_refused_and_an_earlier_one_noted(self):
        document = dict(self.reference, format="propeller_prober results 3")
        experiment, results = self.checked(document)
        self.assertEqual(results["verdict"], "not run")
        self.assertEqual(results["comparisons"], [])
        self.assertIn("results.json's format is \"propeller_prober results 3\", not \"propeller_prober results 2\"",
                      results["refused"])
        self.assertEqual(experiment.problems, [])
        self.assertIn("Not compared:", analyze.results_html(results))
        # An earlier firmware's: a note, never checked.
        folder = self.copy_of(self.made, "earlier")
        with open(os.path.join(folder, "results.json"), "w") as file:
            json.dump({"format": "propeller_prober results 1", "head": {}, "base": {}}, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertIsNone(outcome["results"])
        self.assertIn(f"results.json: made by an earlier firmware: report id={self.made.id} makes it again",
                      experiment.notes)
        self.assertEqual(experiment.problems, [])
        # A file that is not JSON at all, or holds NaN, is a problem with the folder.
        for name, text in (("not_json", "{\"format\": "), ("nan", "{\"format\": NaN}\n")):
            folder = self.copy_of(self.made, name)
            with open(os.path.join(folder, "results.json"), "w") as file:
                file.write(text)
            experiment, outcome = analyze.analyze([folder]).experiments[0]
            self.assertEqual(outcome["results"]["verdict"], "not run", name)
            self.assertTrue(any(problem.startswith("results.json could not be read as JSON")
                                for problem in experiment.problems), name)

    def test_a_report_not_compared_in_check_csv_and_on_the_console(self):
        # Another format: a row of check.csv of its own, `where` beginning "results.json:". A file
        # that is not JSON: a problem with the folder, its row and its line once each.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "refused"), quiet_setup())
        out = os.path.join(self.folder, "refused_report")
        for text, expected in (("{\"format\": \"propeller_prober results 3\"}\n",
                                [["results.json: format", "format", "not run"]]),
                               ("{\"format\": NaN}\n", [["files", "file", "problem"]])):
            with open(os.path.join(made.folder, "results.json"), "w") as file:
                file.write(text)
            status, printed = run_main([made.folder, "--out", out])
            with open(os.path.join(out, "check.csv"), newline="") as file:
                rows = [[row["where"], row["quantity"], row["verdict"]] for row in csv.DictReader(file)
                        if "results.json" in row["where"] + row["reason"]]
            self.assertEqual(rows, expected, text)
            self.assertEqual(len([line for line in printed.splitlines() if "results.json" in line]), 1, printed)
        self.assertEqual(status, analyze.EXIT_FAILED)

    def test_a_report_a_reset_cut_is_a_note(self):
        folder = self.copy_of(self.made, "cut_report")
        for name in ("results.json.new", "report.html.new"):
            with open(os.path.join(folder, name), "w") as file:
                file.write("{\"format\": \"propel")
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertIn(f"results.json.new: the board's report was cut by a reset; report id={self.made.id} makes it "
                      "again", experiment.notes)
        self.assertIn("report.html.new: a report page a reset cut; this firmware writes no report.html", experiment.notes)
        self.assertIsNone(outcome["results"])
        # Any other .new is still a file a reset cut.
        with open(os.path.join(folder, "events.csv.new"), "w") as file:
            file.write("time_us")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertEqual(experiment.problems, ["events.csv.new: a file a reset cut while it was written"])

    def test_a_reset_whose_boots_cannot_all_be_placed_is_checked_whole(self):
        # Retry 47.5 s into boot 2 (as in Boots). Without the boot and retry rows in events.csv,
        # attempt 2's zero before is one two boots' lines could hold: the analyzer's own zero line
        # cannot be drawn through it, but results.json copies points.csv's numbers, which need no
        # boot, and every member is checked still.
        made = fake_experiment.make_reset_experiment(os.path.join(self.folder, "reset"), quiet_setup(), 4, 47_500_000)
        rewrite_rows(os.path.join(made.folder, "events.csv"), without_boot_rows)
        experiment, _ = analyze.analyze([made.folder]).experiments[0]
        zero = [row for row in experiment.rows if row.label == "sweep 1, attempt 2, the zero before"][0]
        self.assertIsNone(zero.segment)
        write_results(made.folder, analyze.expected_results(experiment))
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        results = outcome["results"]
        self.assertEqual(results["disagreements"], [])
        self.assertEqual(results["verdict"], "passed")
        self.assertTrue(any(entry["where"] == "results.json: dwells, sweep 1, attempt 2, up leg, point 1 (3000 RPM)"
                            and entry["quantity"] == "thrust_g" and entry["verdict"] == "agrees"
                            for entry in results["comparisons"]))


if __name__ == "__main__":
    unittest.main()
