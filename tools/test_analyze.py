#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The host analyzer's tests: tools/analyze.py against experiments tools/fake_experiment.py makes.

    python3 -B -m unittest tools/test_analyze.py               # from the repository's root
    python3 -B -m unittest tools.test_analyze.WindowRules      # one class
    uv run python -B -m unittest tools/test_analyze.py         # through uv, on any system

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
across the sweeps, the zeros' spreads and the head's limits at the experiment's voltage; and the
acoustics, on fakes whose recordings carry the propeller's tones at known levels: the loudest point
among the settled dwells, its tones read at their levels from the measured speed and set against a
base's dwell within 5 % of it at the base's own speed, the strongest other peaks, standing above the
floor around them, and the noise across the run, a column per recorded window, each band the loudest
of the spectrum's in it, blank where a file is missing, unreadable or too short, marked at each
dwell's tones, its charts read as drawn; their outputs never a NaN or an infinity, and the files
written before the same to the byte with them or without; the one-third-octave bands, a sine in its
band and noise at its density, the A-weighted bands adding up to the recording's level, and the level
above 18 kHz to the Nyquist frequency of the file's rate; each settled point's quantities the mean in
dB of its dwells, at equal speed deltas.csv's very numbers, and each set against its base at equal
thrust and power, never outside the base's range, a baseline at equal speed alone and a dry run not
at all; the verdicts and the headlines, on the fake's propeller louder at equal speed but quieter at
equal thrust; each file read once; the new sections, tables and charts, the experiments drawn
together; the report in Markdown, report.md, every
text from an input in it literal, by its rule on the raw text, its charts each a file of its own in
charts/, standalone SVG or PNG with --png, safely named, each linked once and an earlier run's
never, a base's id drawn in their legends as it is, the same bytes from two runs, the experiments
table's links the anchors GitHub and VS Code make of its headings, a long table folded; report.html
beside it, made from it, its tags its own, every link reaching its heading, every text from an
input literal; the report's path printed, --open, the default output folder named after its input,
plain words for a pack cut short, an absent base and the exit status; the zero rule found for each
experiment; deltas.csv as the comparisons rule for a dry run and a baseline; README.txt's format
version; a level at its room's floor a bound; every run against one base -- who is who first, each run
named by its propeller, the composite charts and the common tables at the base's speeds, a propeller
as the base at equal thrust, never extrapolated, a base's other supply flagged, the dwells that did
not settle marked apart, the propeller's own thrust per watt, the range the zeros allow, a speed a few
RPM past the base's end, the legs apart, the headlines over the range the runs share, each run at equal
thrust, the motor alone never against a propeller, the vibration and its rail -- each rule's test failing
with the rule broken; bring-up's checks on loose recordings, each on synthetic files
in the board's format whose answer is known -- the beacons' comb, the display's lines, the pole count,
the swap test, the tap test, the vibration files, record 33, two records overlaid, a microphone's start
left out -- each rule's test failing with the rule broken; and both programs as they run on Windows and macOS: the same
bytes with Windows' defaults for open(), printing on another code page, no text file in the
system's own encoding, the output refused by another case of its name, no two names differing only
in case, no `/` joined into a path by hand, and matplotlib's Agg backend. Each class makes its
folders in a temporary folder of its own and removes it afterwards.
"""
import ast
import builtins
import copy
import csv
import dataclasses
import datetime
import decimal
import html.parser
import io
import json
import math
import os
import pathlib
import re
import shutil
import string
import struct
import subprocess
import sys
import tempfile
import unittest
import urllib.parse
import wave
import zipfile
from contextlib import redirect_stderr, redirect_stdout
from types import SimpleNamespace
from unittest import mock
from xml.etree import ElementTree

import numpy
from scipy import signal

#: This folder, tools/: the analyzer's and the fake's, run here as programs of their own too.
TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import fake_experiment  # noqa: E402
from analyzer import vibration  # noqa: E402
from matplotlib import image as matplotlib_image  # noqa: E402  (after analyze has chosen Agg)

#: The window the tests change a number in: sweep 1's up leg, its second point.
SECOND_POINT = "sweep 1, up leg, point 2 (4000 RPM)"


def quiet_setup(**changes):
    """The fake's default setup with one microphone, which keeps a test's files small, and `changes`."""
    return dataclasses.replace(fake_experiment.Setup(microphones=("bottom",)), **changes)


def rewrite_points(folder, change):
    """**Change points.csv in place**: `change(row)` edits a row, a dict by the header's names."""
    path = os.path.join(folder, "points.csv")
    with open(path, newline="", encoding="utf-8") as file:
        reader = csv.DictReader(file)
        header = reader.fieldnames
        rows = list(reader)
    for row in rows:
        change(row)
    with open(path, "w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=header, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def rewrite_rows(path, change):
    """**Change a CSV file in place**: `change(rows)` takes its rows, the header first, as lists,
    and returns the rows to write."""
    with open(path, newline="", encoding="utf-8") as file:
        rows = list(csv.reader(file))
    with open(path, "w", newline="", encoding="utf-8") as file:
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
    with open(os.path.join(folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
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


def read_text(path):
    """A text file, read in UTF-8, as the analyzer writes every one."""
    with open(path, encoding="utf-8") as file:
        return file.read()


def report_of(folder):
    """**The report in an output folder**: report.md's text."""
    return read_text(os.path.join(folder, analyze.REPORT_FILE))


def page_of(folder, report):
    """**report.html as the renderer makes it** from `report` with the charts' sizes read from the
    output folder's charts/ ([`analyze.chart_pixels`]), as the analyzer writes it there."""

    def chart_size(target):
        path = os.path.join(folder, *target.split("/"))
        if not os.path.isfile(path):
            return None
        with open(path, "rb") as file:
            data = file.read()
        return analyze.chart_pixels(data if path.endswith(".png") else data.decode("utf-8"))

    return analyze.report_html.render(report, analyze.heading_anchor, chart_size)


def chart_files(folder):
    """**The charts in an output folder's charts/**, {name: content}: an SVG's text, a PNG's bytes."""
    charts = os.path.join(folder, analyze.CHARTS_FOLDER)
    found = {}
    for name in sorted(os.listdir(charts)):
        with open(os.path.join(charts, name), "rb") as file:
            data = file.read()
        found[name] = data.decode("utf-8") if name.endswith(".svg") else data
    return found


def image_links(report):
    """**Every image's link in report.md**, in order: the path after its `](`, `charts/` and all."""
    return re.findall(r"!\[[^\n]*?\]\(([^()\s]+)\)", report)


def section_of(report, heading):
    """**A part of report.md**: from the line `heading` up to the next heading of its level or above."""
    lines = report.split("\n")
    level = len(heading) - len(heading.lstrip("#"))
    start = lines.index(heading)
    end = len(lines)
    for number in range(start + 1, len(lines)):
        found = re.match(r"(#+) ", lines[number])
        if found is not None and len(found.group(1)) <= level:
            end = number
            break
    return "\n".join(lines[start:end])


def table_cells(line):
    """**A table's row, its cells as written**: split at each `|` that no backslash escapes, as GitHub's
    and VS Code's tables split one; the two outside the cells left out, each cell stripped."""
    cells = re.split(r"(?<!\\)\|", line)
    return [cell.strip() for cell in cells[1:-1]]


def table_after(text, line):
    """**The first table after the line `line`**: (its header's cells, its alignments, its rows' cells)."""
    lines = text.split("\n")
    number = lines.index(line) + 1
    while not lines[number].startswith("|"):
        number += 1
    table = []
    while number < len(lines) and lines[number].startswith("|"):
        table.append(table_cells(lines[number]))
        number += 1
    return table[0], table[1], table[2:]


def held_text(code_span, in_table=False):
    """**The text a code span holds**, as a viewer shows it: its fences off, then the space at either
    end when both have one and it is not all spaces, as CommonMark takes them off; in a table, each
    `\\|` the `|` the table makes of it."""
    fence = re.match("`+", code_span).group(0)
    assert code_span.endswith(fence) and len(code_span) >= 2 * len(fence), code_span
    text = code_span[len(fence):len(code_span) - len(fence)]
    if text.startswith(" ") and text.endswith(" ") and text.strip(" ") != "":
        text = text[1:-1]
    if in_table:
        text = text.replace("\\|", "|")
    return text


def outside_code_spans(text):
    """**Markdown without its code spans**: each span, its fences and what it holds, taken out, as
    CommonMark finds them -- a run of backticks closed by the next run as long, a backtick after a
    backslash none -- so that what is left is what a viewer reads as Markdown."""
    kept = []
    position = 0
    while True:
        opening = re.compile(r"(?<!\\)`+").search(text, position)
        if opening is None:
            kept.append(text[position:])
            return "".join(kept)
        fence = opening.group(0)
        closing = re.compile(r"(?<!`)" + fence + r"(?!`)").search(text, opening.end())
        if closing is None:
            # A run no run as long closes: backticks, as they are.
            kept.append(text[position:opening.end()])
            position = opening.end()
            continue
        kept.append(text[position:opening.start()])
        position = closing.end()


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
        with open(os.path.join(card, "config.json"), "w", newline="\n", encoding="utf-8") as file:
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
        with open(text, "w", newline="\n", encoding="utf-8") as file:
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
        with open(os.path.join(folder, "telemetry.csv"), encoding="utf-8") as file:
            lines = file.read().splitlines(keepends=True)
        kept = [line for line in lines[1:] if int(line.split(",")[1]) <= third.end_us]
        with open(os.path.join(folder, "telemetry.csv"), "w", newline="\n", encoding="utf-8") as file:
            file.write(lines[0] + "".join(kept))
        with open(os.path.join(folder, "points.csv"), encoding="utf-8") as file:
            rows = file.read().splitlines(keepends=True)
        through_third = [row for row in rows if row.split(",")[5:6] and row.split(",")[5].isdigit()
                         and int(row.split(",")[5]) <= third.start_us]
        with open(os.path.join(folder, "points.csv"), "w", newline="\n", encoding="utf-8") as file:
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


class NoTurnZero(Temporary):
    """**A sweep with no zero at its top's turn** (config.json's `sweep.top_turn_zero` "no"): the
    motor runs from the up leg straight into the down leg, so the sweep's zeros are its zero before
    and its zero after alone. The board holds the down leg against the zero before (decision D2), a
    board writing the zero line holds both legs against the line between the two; each passes
    under its own rule, is caught under the other, and `auto` finds it. The zero line runs from the
    zero before to the zero after under both legs; the report names the option, and warns where
    the two zeros of a sweep that ran on into its down leg are more than 0.1 g apart, as that drift
    is spread over the whole sweep."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        # The zero after 90 counts above the zero before, 0.218 g: past 0.1 g, and far enough for
        # the two rules to part; the turn's 40 moves nothing, there being no zero at the turn.
        drift = (40, 90)
        cls.last = fake_experiment.make_experiment(os.path.join(cls.folder, "last"),
                                                   quiet_setup(zero_drift_counts=drift, top_turn_zero=False))
        cls.line = fake_experiment.make_experiment(
            os.path.join(cls.folder, "line"),
            quiet_setup(zero_drift_counts=drift, zero_rule="line", top_turn_zero=False))
        # The default drift, 9 counts, 0.022 g: no warning.
        cls.steady = fake_experiment.make_experiment(os.path.join(cls.folder, "steady"),
                                                     quiet_setup(top_turn_zero=False))
        # A zero at the turn and the same drift: the zeros either side warned of with none only.
        cls.turned = fake_experiment.make_experiment(os.path.join(cls.folder, "turned"),
                                                     quiet_setup(zero_drift_counts=drift))
        # No down leg, the offset past the top less the start: nothing to run on into, so the
        # same drift is no more than it would be with a zero at the turn.
        cls.no_down = fake_experiment.make_experiment(
            os.path.join(cls.folder, "no_down"),
            quiet_setup(zero_drift_counts=drift, top_turn_zero=False, down_offset_rpm=5000))

    def test_the_files_have_no_zero_at_the_turn(self):
        experiment = analyze.analyze([self.last.folder]).experiments[0][0]
        kinds = [row.kind for row in experiment.rows]
        self.assertNotIn("zero_turn", kinds)
        self.assertEqual([kind for kind in kinds if kind.startswith("zero")], ["zero_before", "zero_after"])
        self.assertEqual(experiment.config["sweep"]["top_turn_zero"], "no")
        self.assertIs(analyze.top_turn_zero(experiment.config), False)
        turned = analyze.analyze([self.turned.folder]).experiments[0][0]
        self.assertEqual(turned.config["sweep"]["top_turn_zero"], "yes")
        self.assertIn("zero_turn", [row.kind for row in turned.rows])

    def test_each_board_passes_under_its_own_rule_and_is_caught_under_the_other(self):
        for made, rule in ((self.last, "last"), (self.line, "line")):
            _, outcome = analyze.analyze([made.folder], zero_rule=rule).experiments[0]
            self.assertEqual(outcome["disagreements"], [], rule)
            self.assertEqual(outcome["verdict"], "passed", rule)
        for made, rule in ((self.last, "line"), (self.line, "last")):
            _, outcome = analyze.analyze([made.folder], zero_rule=rule).experiments[0]
            wrong = {entry["where"] for entry in outcome["disagreements"] if entry["quantity"] == "thrust_g"}
            # Every dwell's thrust parts, the down leg's too: under the last zero the line's are
            # caught, and under the line the last zero's.
            self.assertTrue(any(", down leg," in where for where in wrong), (rule, wrong))
            self.assertTrue(any(", up leg," in where for where in wrong), (rule, wrong))

    def test_auto_finds_each_board_s_rule(self):
        for made, rule in ((self.last, "last"), (self.line, "line")):
            _, outcome = analyze.analyze([made.folder]).experiments[0]
            chosen = outcome["zero_rule"]
            self.assertEqual((chosen["used"], chosen["found"]), (rule, rule), rule)
            self.assertEqual(outcome["verdict"], "passed", rule)

    def test_the_zero_line_runs_from_the_zero_before_to_the_zero_after(self):
        experiment = analyze.analyze([self.last.folder]).experiments[0][0]
        before = [row for row in experiment.rows if row.kind == "zero_before"][0]
        after = [row for row in experiment.rows if row.kind == "zero_after"][0]
        dwells = [row for row in experiment.rows if row.kind == "dwell"]
        self.assertEqual({row.leg for row in dwells}, {"up", "down"})
        for row in dwells:
            self.assertEqual(row.derived["zero_line"], "both zeros", row.label)
            share = (row.middle_us() - before.middle_us()) / (after.middle_us() - before.middle_us())
            first, second = before.recomputed["cell_mean"], after.recomputed["cell_mean"]
            zero = first + (second - first) * share
            thrust_g = (zero - row.recomputed["cell_mean"]) / 412.5
            self.assertAlmostEqual(row.derived["thrust_zero_line_g"], thrust_g, delta=1e-9, msg=row.label)
            # points.csv's own, from the zero before alone, as the board writes it.
            self.assertAlmostEqual(row.recomputed["thrust_g"], (first - row.recomputed["cell_mean"]) / 412.5,
                                   delta=1e-9, msg=row.label)

    def test_the_zero_drift_is_judged_over_the_two_zeros(self):
        experiment, outcome = analyze.analyze([self.last.folder]).experiments[0]
        zero_after = [row for row in experiment.rows if row.kind == "zero_after"][0]
        self.assertIn("zero_drift", zero_after.flags)
        [(row, spread)] = analyze.zero_spreads(experiment)
        self.assertIs(row, zero_after)
        self.assertAlmostEqual(spread * 412.5, 90.0, delta=1e-9)
        self.assertEqual(outcome["turn_zero"]["top_turn_zero"], False)
        [listed] = outcome["turn_zero"]["spread"]
        self.assertEqual((listed["sweep"], listed["attempt"]), (1, 1))
        self.assertAlmostEqual(listed["apart_g"], spread, delta=1e-12)
        # The same drift with a zero at the turn: flagged, and no sweep listed.
        _, turned = analyze.analyze([self.turned.folder]).experiments[0]
        self.assertEqual(turned["turn_zero"], {"top_turn_zero": True, "spread": []})
        _, steady = analyze.analyze([self.steady.folder]).experiments[0]
        self.assertEqual(steady["turn_zero"], {"top_turn_zero": False, "spread": []})

    def test_the_report_names_the_option_and_warns_of_the_drift(self):
        out = os.path.join(self.folder, "last_report")
        status, _ = run_main([self.last.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        report = report_of(out)
        self.assertIn("no: each sweep set to run from its top straight into its down leg, zeroed only before and "
                      "after", report)
        warnings = re.findall(r"\n> \*\*No zero at the turn:\*\* [^\n]+\n", report)
        self.assertEqual(len(warnings), 1)
        self.assertIn("the zeros either side are more than 0.1 g apart: sweep 1 by 0.218 g. With no zero at the "
                      "top's turn that drift is spread over the whole sweep: the last zero before the down leg is "
                      "the zero before the up leg, and the zero line runs straight from one zero to the other under "
                      "both legs. A zero at the turn (`top_turn_zero` `yes`) would show in which leg it came.",
                      warnings[0])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        turn_zero = document["experiments"][0]["turn_zero"]
        self.assertEqual((turn_zero["top_turn_zero"], len(turn_zero["spread"])), (False, 1))
        # Steady: named, not warned; with a zero at the turn, named so, not warned.
        for made, words in ((self.steady, "no: each sweep set to run from its top"),
                            (self.turned, "yes: each sweep set to stop for a zero between its legs")):
            out = os.path.join(self.folder, f"{made.setup.name}_{made.setup.top_turn_zero}_report")
            status, _ = run_main([made.folder, "--out", out, "--quiet"])
            self.assertEqual(status, analyze.EXIT_PASSED)
            report = report_of(out)
            self.assertIn(words, report)
            self.assertNotIn("**No zero at the turn:**", report)

    def test_an_older_config_json_zeroed_at_every_turn(self):
        # A file from before the choice has no top_turn_zero: every sweep zeroed at its turn.
        folder = self.copy_of(self.turned, "older")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        del config["sweep"]["top_turn_zero"]
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(outcome["turn_zero"], {"top_turn_zero": True, "spread": []})
        # A word the board never writes: unknown, and said so.
        self.assertIsNone(analyze.top_turn_zero({"sweep": {"top_turn_zero": "maybe"}}))
        self.assertIsNone(analyze.top_turn_zero({"sweep": {"top_turn_zero": False}}))
        self.assertIs(analyze.top_turn_zero({"sweep": None}), True)
        self.assertEqual(analyze.turn_zero_fact(None), "unknown: config.json's sweep.top_turn_zero is neither yes nor no")
        self.assertEqual(analyze.turn_drift_words([{"sweep": 1, "attempt": 1, "apart_g": 1.68},
                                                   {"sweep": 2, "attempt": 2, "apart_g": 0.15}]),
                         "the zeros either side are more than 0.1 g apart: sweep 1 by 1.680 g, sweep 2, attempt 2 by "
                         "0.150 g")

    def test_a_sweep_with_no_down_leg_is_not_warned_of(self):
        # With no down leg the sweep comes down to its zero after as it would with a zero at the
        # turn: its zeros drifted 0.218 g apart and are flagged so, but nothing ran on.
        experiment, outcome = analyze.analyze([self.no_down.folder]).experiments[0]
        self.assertEqual([row.leg for row in experiment.rows if row.kind == "dwell"], ["up"] * 5)
        [(row, spread)] = analyze.zero_spreads(experiment)
        self.assertIn("zero_drift", row.flags)
        self.assertAlmostEqual(spread * 412.5, 90.0, delta=1e-9)
        self.assertEqual(outcome["turn_zero"], {"top_turn_zero": False, "spread": []})

    def test_an_option_neither_yes_nor_no_lists_no_sweep(self):
        # The same drifted sweep, its option a word the board never writes: unknown, and no sweep
        # said to have run on.
        folder = self.copy_of(self.last, "unknown")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["sweep"]["top_turn_zero"] = "maybe"
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        [(_, spread)] = analyze.zero_spreads(experiment)
        self.assertGreater(spread, analyze.ZERO_DRIFT_G)
        self.assertEqual(outcome["turn_zero"], {"top_turn_zero": None, "spread": []})

    def test_zeros_exactly_0_1_g_apart_are_not_warned_of(self):
        # "More than 0.1 g", as the board flags `zero_drift`: the limit itself lists nothing, a
        # hair past it lists the sweep. `mock.patch.object` swaps the module's `zero_spreads` for the
        # `with` block alone, so the spread is exactly the one given.
        experiment = analyze.analyze([self.last.folder]).experiments[0][0]
        zero_after = [row for row in experiment.rows if row.kind == "zero_after"][0]
        for apart, listed in ((analyze.ZERO_DRIFT_G, []),
                              (analyze.ZERO_DRIFT_G * (1 + 1e-9),
                               [{"sweep": 1, "attempt": 1, "apart_g": analyze.ZERO_DRIFT_G * (1 + 1e-9)}])):
            with mock.patch.object(analyze, "zero_spreads", return_value=[(zero_after, apart)]):
                self.assertEqual(analyze.turn_zero_outcome(experiment)["spread"], listed, apart)

    def test_a_reset_in_the_down_leg_retried_from_its_zero_before(self):
        # A reset in the down leg, Retry by id in boot 2: attempt 2 has its own zero before and its
        # zero after, no zero at the turn, and the check passes as the board writes it.
        windows = fake_experiment.plan_windows(quiet_setup(top_turn_zero=False))
        down = [number for number, window in enumerate(windows) if window.kind == "dwell" and window.leg == "down"]
        made = fake_experiment.make_reset_experiment(os.path.join(self.folder, "reset"),
                                                     quiet_setup(zero_drift_counts=(40, 90), top_turn_zero=False),
                                                     down[1], 30_000_000)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        zeros = [(row.sweep, row.attempt, row.kind) for row in experiment.rows if row.kind.startswith("zero")]
        self.assertEqual(zeros, [(1, 1, "zero_before"), (1, 2, "zero_before"), (1, 2, "zero_after")])
        self.assertEqual(outcome["verdict"], "passed")
        self.assertEqual(outcome["zero_rule"]["found"], "last")
        # The warning names the attempt whose zeros drifted, attempt 2's, 90 counts apart.
        [listed] = outcome["turn_zero"]["spread"]
        self.assertEqual((listed["sweep"], listed["attempt"]), (1, 2))
        self.assertAlmostEqual(listed["apart_g"] * 412.5, 90.0, delta=1e-9)
        self.assertEqual(analyze.turn_drift_words(outcome["turn_zero"]["spread"]),
                         "the zeros either side are more than 0.1 g apart: sweep 1, attempt 2 by 0.218 g")
        # Attempt 2's spread is its own two zeros': attempt 1's zero before, moved 100 counts above
        # them, is not among them, as the board begins the list again at each zero before.
        rows = [row for row in experiment.rows if row.kind.startswith("zero") and row.has_window()]
        rows[0].recomputed["cell_mean"] = rows[1].recomputed["cell_mean"] + 100.0
        [(row, spread)] = analyze.zero_spreads(experiment)
        self.assertEqual((row.sweep, row.attempt, row.kind), (1, 2, "zero_after"))
        self.assertAlmostEqual(spread * 412.5, 90.0, delta=1e-9)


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
        report = report_of(out)
        self.assertIn("\n> **Dry run:** the motor was never driven; speeds are simulated", report)
        self.assertIn("Speed, simulated (RPM)", report)
        # Each mark, and each number left unchecked by design, a code span: a mark names a file, a
        # member and the id's `_dry_`, which a viewer would read as emphasis.
        for start in ("> Marked by: ", "Not checked: "):
            found = [line for line in report.split("\n") if line.startswith(start)]
            self.assertEqual(len(found), 1, start)
            self.assertIn("`", found[0])
            self.assertRegex(outside_code_spans(found[0]), "^" + re.escape(start) + r"(; )*\.$")
        # Each chart against the speed says so, on it and on its axis.
        drawn = [content for name, content in chart_files(out).items() if name.endswith("_against_speed.svg")]
        self.assertTrue(drawn)
        for content in drawn:
            self.assertIn("Dry run: speeds simulated", content)
            self.assertIn("Speed, simulated (RPM)", content)
        with open(os.path.join(out, "points.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.DictReader(file))
        self.assertTrue(rows and all(row["dry_run"] == "yes" and row["speeds"] == "simulated" for row in rows))
        with open(os.path.join(out, "experiments.csv"), newline="", encoding="utf-8") as file:
            summary = list(csv.DictReader(file))[0]
        self.assertEqual((summary["dry_run"], summary["speeds"]), ("yes", "simulated"))
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        self.assertTrue(document["experiments"][0]["dry_run"])
        self.assertEqual(document["experiments"][0]["speeds"], "simulated")

    def unmark(self, name, config_dry_run):
        """A copy of the dry run with README.txt's first line and the rows' flags taken away, and
        config.json's `dry_run` set (None: the key removed): only its id still looks like one."""
        folder = self.copy_of(self.made, name)
        with open(os.path.join(folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        if config_dry_run is None:
            del config["dry_run"]
        else:
            config["dry_run"] = config_dry_run
        with open(os.path.join(folder, "config.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        with open(os.path.join(folder, "README.txt"), encoding="utf-8") as file:
            lines = file.read().splitlines()
        with open(os.path.join(folder, "README.txt"), "w", newline="\n", encoding="utf-8") as file:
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
        with open(os.path.join(folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        del config["dry_run"]
        with open(os.path.join(folder, "config.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertTrue(experiment.dry_run)
        self.assertEqual(experiment.problems, [])

    def test_marks_that_disagree_are_a_problem(self):
        # config.json says yes, README.txt's first line does not.
        folder = self.copy_of(self.made, "readme_disagrees")
        with open(os.path.join(folder, "README.txt"), encoding="utf-8") as file:
            lines = file.read().splitlines()
        with open(os.path.join(folder, "README.txt"), "w", newline="\n", encoding="utf-8") as file:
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
            with open(os.path.join(out, name), newline="", encoding="utf-8") as file:
                rows = list(csv.DictReader(file))
            self.assertTrue(rows and all(row["dry_run"] == "yes" for row in rows), name)
        with open(os.path.join(out, "check.csv"), newline="", encoding="utf-8") as file:
            self.assertTrue(all(row["speeds"] == "simulated" for row in csv.DictReader(file)))

    def test_a_dry_run_base_is_marked_on_the_charts(self):
        # A real run drawn beside a dry-run base: the base's speeds are named simulated.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "beside_a_dry_base"),
                                               quiet_setup(base=self.made.id))
        analysis = analyze.analyze([made.folder, self.made.folder])
        experiment = [experiment for experiment, _ in analysis.experiments if experiment.id == made.id][0]
        self.assertIs(experiment.base_experiment.dry_run, True)
        legends = {group["legend"] for group in analyze.chart_groups(experiment, "power_w", experiment.base_experiment)}
        self.assertIn(f"base {self.made.id}, p08a, a dry run: speeds simulated", legends)
        captions = [caption for _, caption, _ in analyze.experiment_charts(experiment, experiment.base_experiment,
                                                                           analyze.Charts())]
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
        written, charts = analyze.write_outputs(analysis, os.path.join(self.folder, name))
        self.assertEqual(len(written), 19)
        self.assertTrue(charts)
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
        titles = [title for title, _, _ in analyze.experiment_charts(experiment, None, analyze.Charts())]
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
        titles = [title for title, _, _ in analyze.experiment_charts(experiment, None, analyze.Charts())]
        self.assertIn("The top microphone's A-weighted level against speed", titles)
        self.assertFalse(any("plane" in title or "bottom" in title for title in titles))

    def test_no_microphone(self):
        # config.json's list of the microphones empty: the report says none, as it says of the wake
        # and the vibration, and no line of it ends with a space.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "no_microphone"), quiet_setup(microphones=()))
        self.analyze_and_write(made, "no_microphone_report")
        report = report_of(os.path.join(self.folder, "no_microphone_report"))
        self.assertIn("; microphones: none\n", report)
        self.assertEqual([line for line in report.split("\n") if line != line.rstrip()], [])


class ReportFolder(Temporary):
    """**The report folder holds its Markdown and its charts, CSV and JSON**, and the exit status says how
    it went."""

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
        with open(os.path.join(self.out, "deltas.csv"), newline="", encoding="utf-8") as file:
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
        # Against a baseline, the thrust in grams alone, as the comparisons give it: a share of the
        # baseline's thrust, the cell's noise, would say nothing.
        thrust = [row for row in compared if row["quantity"] == "thrust_g"]
        self.assertTrue(thrust and all(row["delta"] != "" and row["delta_percent"] == "" for row in thrust))
        # The power less the ESC's idle draw beside the power, each in W with its percentage.
        for quantity in ("power_w", "power_less_idle_w"):
            power = [row for row in compared if row["quantity"] == quantity]
            self.assertEqual(len(power), len(thrust), quantity)
            self.assertTrue(all(row["unit"] == "W" and row["delta_percent"] != "" for row in power), quantity)
        sound = [row for row in compared if row["quantity"].startswith("sound_")]
        self.assertTrue(all(row["delta_percent"] == "" for row in sound))
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        made = [entry for entry in document["experiments"] if entry["summary"]["experiment"] == self.made.id][0]
        self.assertEqual(len(made["deltas"]), len(rows))
        self.assertIn("\n### Against the base\n", report_of(self.out))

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
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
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
        with open(os.path.join(self.out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = {row["experiment"]: row for row in csv.DictReader(file)}
        self.assertAlmostEqual(float(rows[self.base.id]["kv_rpm_per_v"]), fit["rpm_per_v"], delta=0.01)
        self.assertEqual(rows[self.base.id]["kv_points"], str(len(upper)))
        self.assertEqual(rows[self.made.id]["kv_rpm_per_v"], "")
        self.assertIn(f"{fit['rpm_per_v']:,.0f} RPM/V, over the upper {len(upper)} of its {len(points)} settled points",
                      report_of(self.out))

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
        self.assertEqual(sorted(os.listdir(self.out)), sorted(["report.md", "report.html", "charts", "points.csv",
                                                              "experiments.csv", "check.csv", "recordings.csv",
                                                              "deltas.csv", "tones.csv",
                                                              "loudest_spectra.csv", "bands.csv", "point_bands.csv",
                                                              "point_spectra.csv", "comparisons.csv", "verdicts.csv",
                                                              "loose_peaks.csv", "bringup.csv", "wake.csv",
                                                              "wake_sweeps.csv", "analysis.json"]))
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        self.assertEqual(document["analyzer"]["version"], analyze.VERSION)
        self.assertEqual(document["analyzer"]["settings"]["relative_tolerance"], 1e-4)
        self.assertEqual(len(document["experiments"]), 2)
        with open(os.path.join(self.out, "points.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.DictReader(file))
        self.assertEqual(len(rows), 2 * len(self.made.windows))
        with open(os.path.join(self.out, "experiments.csv"), newline="", encoding="utf-8") as file:
            self.assertEqual(len(list(csv.DictReader(file))), 2)
        with open(os.path.join(self.out, "check.csv"), newline="", encoding="utf-8") as file:
            verdicts = {row["verdict"] for row in csv.DictReader(file)}
        # Both empty: a part the fake leaves out, the vibration sensor, consistent and counted apart.
        self.assertEqual(verdicts, {"agrees", "both empty"})

    def test_the_report_and_its_charts_beside_it(self):
        # report.md, its title first; each chart a file of its own in charts/, linked from it by its
        # path there; no HTML of its own and nothing from elsewhere.
        report = report_of(self.out)
        self.assertTrue(report.startswith("# Propeller analysis\n\n"))
        self.assertGreaterEqual(len(image_links(report)), 4)
        self.assertTrue(all(link.startswith("charts/") for link in image_links(report)))
        # No HTML but the folding of the spectra per point and of a long table.
        self.assertEqual([tag for tag in re.findall(r"<[^>]*>", outside_code_spans(report))
                          if tag not in ("<details>", "</details>", "<summary>", "</summary>")], [])
        self.assertNotIn("http", report)
        # The operator's text is text: the description literal, its quotes as they are.
        self.assertIn(analyze.literal('a synthetic experiment, "fake", made by tools/fake_experiment.py'), report)

    def test_the_base_is_drawn_beside(self):
        # The base named in each chart's legend of the experiment, and in its facts.
        legends = [name for name, content in chart_files(self.out).items()
                   if name.startswith(self.made.id) and f"base {self.base.id}" in content]
        self.assertGreaterEqual(len(legends), 3)
        self.assertIn("drawn in grey", report_of(self.out))

    def test_a_base_not_among_the_inputs_is_named(self):
        analysis = analyze.analyze([self.made.folder])
        experiment, _ = analysis.experiments[0]
        self.assertEqual(experiment.base, self.base.id)
        summary = analyze.experiment_summary(experiment, analysis.experiments[0][1], {experiment.id})
        report = analyze.report_markdown(analysis, [summary], analyze.Charts())
        self.assertIn("not among the inputs: not drawn", report)

    def test_the_base_option(self):
        analysis = analyze.analyze([self.made.folder, self.base.folder], base=self.base.id)
        sources = {experiment.id: (experiment.base, experiment.base_source) for experiment, _ in analysis.experiments}
        self.assertEqual(sources[self.made.id], (self.base.id, "--base"))
        self.assertEqual(sources[self.base.id], (None, None))
        # The report names the option in a code span, where a typographer would make its `--` a
        # dash; experiments.csv carries it as it is.
        out = os.path.join(self.folder, "base_option")
        run_main([self.made.folder, self.base.folder, "--base", self.base.id, "--out", out])
        self.assertIn(f"\n- **Base:** `{self.base.id}` (from `--base`; drawn in grey)\n", report_of(out))
        with open(os.path.join(out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = {row["experiment"]: row for row in csv.DictReader(file)}
        self.assertEqual(rows[self.made.id]["base_from"], "--base")

    def test_a_failed_check_exits_one(self):
        folder = self.copy_of(self.made, "failed")
        rewrite_points(folder, lambda row: row.update(rpm="1") if is_second_point(row) else None)
        out = os.path.join(self.folder, "failed_report")
        status, printed = run_main([folder, "--out", out])
        self.assertEqual(status, 1)
        self.assertIn(f"{SECOND_POINT}: rpm", printed)
        # The report's row of that window names the quantity in its check's cell, as code.
        header, _, rows = table_after(report_of(out), "### The dwells and the silences")
        checks = {held_text(row[0], in_table=True): row[header.index("Check")] for row in rows}
        self.assertEqual(checks[SECOND_POINT], "✗ `rpm`")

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

    def test_an_output_folder_that_is_a_file_is_refused(self):
        # A file where the folder would go is a command-line mistake too, said as such before the
        # analysis runs, and the file is left as it was.
        out = os.path.join(self.folder, "a_file")
        with open(out, "wb") as file:
            file.write(b"not a folder")
        self.assertEqual(analyze.output_refusal(out, [self.made.folder]), f"the output folder {out} is a file")
        status, _ = run_main([self.made.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_USAGE)
        with open(out, "rb") as file:
            self.assertEqual(file.read(), b"not a folder")

    @staticmethod
    def files_in(folder):
        """Every file directly in `folder`, name to bytes: a link that leads nowhere is not one."""
        found = {}
        for name in sorted(os.listdir(folder)):
            path = os.path.join(folder, name)
            if os.path.isfile(path):
                with open(path, "rb") as file:
                    found[name] = file.read()
        return found

    def test_a_file_where_the_charts_go_is_refused(self):
        # A file named as the charts' folder inside an earlier run's output: a command-line mistake
        # too, said before the analysis runs, and every file of the folder left as it was, where the
        # run would have written its tables before it met the file, beside the earlier report.md.
        out = os.path.join(self.folder, "charts_a_file")
        shutil.copytree(self.out, out)
        charts = os.path.join(out, analyze.CHARTS_FOLDER)
        shutil.rmtree(charts)
        with open(charts, "wb") as file:
            file.write(b"not a folder")
        before = self.files_in(out)
        self.assertIn(analyze.CHARTS_FOLDER, before)
        self.assertEqual(analyze.output_refusal(out, [self.made.folder]),
                         f"the output folder {out} holds a file charts, where the charts go")
        status, _ = run_main([self.made.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_USAGE)
        self.assertEqual(self.files_in(out), before)

    def test_a_link_to_nothing_where_the_charts_go_is_refused(self):
        # A link named as the charts' folder that leads nowhere: no folder can be made in its place
        # either, so it is refused as a file there is, before anything is written. Asked whether
        # such a link exists, os.path.exists says no and os.path.lexists yes.
        out = os.path.join(self.folder, "charts_a_broken_link")
        shutil.copytree(self.out, out)
        charts = os.path.join(out, analyze.CHARTS_FOLDER)
        shutil.rmtree(charts)
        try:
            os.symlink(os.path.join(self.folder, "nowhere"), charts)
        except OSError as error:
            # Windows makes a symbolic link only for an administrator or in developer mode.
            self.skipTest(f"no symbolic link on this system: {error}")
        before = self.files_in(out)
        self.assertEqual(analyze.output_refusal(out, [self.made.folder]),
                         f"the output folder {out} holds a file charts, where the charts go")
        status, _ = run_main([self.made.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_USAGE)
        self.assertEqual(self.files_in(out), before)
        self.assertTrue(os.path.islink(charts))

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
        report = report_of(out)
        self.assertIn("\n## Loose recordings\n", report)
        # Its chart named `loose`, the file's name its title, literal.
        self.assertEqual(image_links(report), ["charts/loose_01_spectrum.svg"])
        self.assertIn("**`31_bottom.wav`.** Welch's method", report)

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
        with open(os.path.join(out, "recordings.csv"), newline="", encoding="utf-8") as file:
            row = list(csv.DictReader(file))[0]
        self.assertAlmostEqual(float(row["vibration_z_mean_g"]), record["vibration_z_mean_g"], delta=1e-6)
        self.assertEqual(row["vibration_lost"], "3")
        report = report_of(out)
        self.assertIn("Mean z (g)", report)
        self.assertIn("The vibration files", report)
        self.assertEqual(image_links(report), ["charts/loose_01_vibration_spectra.svg"])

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
        self.assertTrue(os.path.exists(os.path.join(out, "report.md")))
        # Why, in its row of the report's table, as code: an error's words, which may name a path.
        header, _, rows = table_after(report_of(out), "## Loose recordings")
        notes = {held_text(row[0], in_table=True): row[header.index("Notes")] for row in rows}
        self.assertEqual(held_text(notes[broken], in_table=True),
                         "not a WAV file the analyzer reads (its header gives 0 frames a second)")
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
            with open(os.path.join(made.folder, "events.csv"), newline="", encoding="utf-8") as file:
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        for member in ("silence_dba", "floor_dba"):
            config["room_noise"][member] = {position: None for position in analyze.POSITIONS}
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        open(os.path.join(folder, "events.csv"), "w", newline="\n", encoding="utf-8").close()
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
        report = report_of(out)
        self.assertNotIn("Trusted.", report)
        self.assertIn("◐ **Partly checked, not trusted.**", report)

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
        with open(os.path.join(made.folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        config["calibration"]["swap_test"] = config["calibration"].pop("microphone_offsets_db")
        with open(os.path.join(made.folder, "config.json"), "w", newline="\n", encoding="utf-8") as file:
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
        svg = analyze.chart_against_speed([group, later], "Thrust (g)", False, analyze.SVG)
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
        page = analyze.experiment_markdown(experiment, outcome, summary, None, analyze.Charts())
        self.assertNotIn("The room changed", page)
        self.assertIn("dB(A), the energy mean of the two silences\n", page)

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
        with open(os.path.join(self.steady.folder, "telemetry.csv"), newline="", encoding="utf-8") as file:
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
        with open(os.path.join(self.bottom.folder, "events.csv"), newline="", encoding="utf-8") as file:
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
        page = analyze.experiment_markdown(experiment, {"room": room}, summary, None, analyze.Charts())
        self.assertNotIn("Room's floor", page)
        self.assertNotIn("\n### The room\n", page)

    def test_the_report_says_the_room_changed(self):
        out = os.path.join(self.folder, "bottom_report")
        status, printed = run_main([self.bottom.folder, "--out", out])
        self.assertEqual(status, 0)
        self.assertIn("\n  the room changed between the silences: bottom +4.0 dB (louder)\n", printed)
        report = report_of(out)
        # A banner: a quote that begins with its word in bold.
        self.assertIn("\n> **The room changed:** between the silence and the silence after, bottom 4.0 dB louder. "
                      "Its floor, their energy mean, held at neither end", report)
        self.assertIn(" | changed: bottom +4.0 dB | ", report)
        # The dotted line's label, in the bottom microphone's chart, and the caption that says what it is.
        bottom = [content for name, content in chart_files(out).items() if name.endswith("_sound_bottom_against_speed.svg")]
        self.assertEqual(len(bottom), 1)
        self.assertIn("the room's floor", bottom[0])
        self.assertIn("the energy mean of the silences before and after the sweeps. The room changed by +4.0 dB "
                      "between the silences at this microphone: the floor held at neither end.", report)
        self.assertIn("\n### The room\n", report)
        with open(os.path.join(out, "experiments.csv"), newline="", encoding="utf-8") as file:
            summary = list(csv.DictReader(file))[0]
        self.assertEqual((summary["silences"], summary["room_changed"]), ("2", "yes"))
        self.assertAlmostEqual(float(summary["room_change_bottom_db"]), 4.0, delta=0.004)
        self.assertLess(abs(float(summary["room_change_top_db"])), 0.004)
        self.assertTrue(all(summary[f"room_floor_{position}_dba"] for position in analyze.POSITIONS))
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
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
        with open(os.path.join(self.bottom.folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        self.assertEqual((config["progress"]["silence_kept"], config["progress"]["silence_after_kept"]), ("yes", "yes"))
        self.assertEqual(list(config)[-1], "room_noise")
        room_noise = config["room_noise"]
        self.assertEqual(list(room_noise), ["listen_dba", "listen_age_s", "silence_dba", "silence_after_dba",
                                            "floor_dba"])
        self.assertEqual((room_noise["listen_dba"], room_noise["listen_age_s"]),
                         ({"top": None, "plane": None, "bottom": None}, None))
        with open(os.path.join(self.bottom.folder, "points.csv"), newline="", encoding="utf-8") as file:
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["room_noise"]["listen_dba"] = {"top": None, "plane": 36.9, "bottom": 38.2}
        config["room_noise"]["listen_age_s"] = 41
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(analyze.listen_before_start(experiment),
                         {"levels_dba": {"plane": 36.9, "bottom": 38.2}, "age_s": 41})
        summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
        page = analyze.experiment_markdown(experiment, outcome, summary, None, analyze.Charts())
        self.assertIn("\n- **Listen before Start:** plane 36.9, bottom 38.2 dB(A), 41 s before Start\n", page)
        # Not an object: a file problem, as config.json's other objects are.
        config["room_noise"] = 5
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, _ = analyze.analyze([folder]).experiments[0]
        self.assertIn("config.json's room_noise is not an object", experiment.problems)
        self.assertIsNone(analyze.listen_before_start(experiment))

    def test_the_rooms_temperature_offset_is_named_and_never_applied_again(self):
        # config.json's calibration.room_temperature_offset_c: the board added it to the SHT45's
        # temperature, and moved the humidity to the room's, before it wrote points.csv, so the
        # analyzer names it among the facts and in analysis.json and leaves points.csv's room
        # columns as they are. A file from before the offset, a 0 or a null says nothing.
        folder = self.copy_of(self.steady, "offset")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)

        def analysed(offset):
            if offset == "missing":
                config["calibration"].pop("room_temperature_offset_c", None)
            else:
                config["calibration"]["room_temperature_offset_c"] = offset
            with open(path, "w", newline="\n", encoding="utf-8") as file:
                json.dump(config, file)
            analysis = analyze.analyze([folder])
            experiment, outcome = analysis.experiments[0]
            summary = analyze.experiment_summary(experiment, outcome, {experiment.id})
            page = analyze.experiment_markdown(experiment, outcome, summary, None, analyze.Charts())
            document = analyze.analysis_document(analysis, [summary])
            room = [row.unchecked_columns.get("room_temperature_c") for row in experiment.rows]
            humidity = [row.unchecked_columns.get("room_humidity_percent") for row in experiment.rows]
            return experiment, page, document["experiments"][0]["parameters_used"], room, humidity

        for offset in ("missing", 0, None):
            experiment, page, used, room, humidity = analysed(offset)
            self.assertEqual(analyze.room_temperature_offset(experiment), 0.0, offset)
            self.assertIsNone(analyze.room_temperature_words(experiment), offset)
            self.assertNotIn("Room's temperature", page)
            self.assertEqual(used["room_temperature_offset_c"], 0.0)
        experiment, page, used, offset_room, offset_humidity = analysed(-3)
        self.assertEqual(analyze.room_temperature_offset(experiment), -3.0)
        self.assertIn("\n- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in "
                      "config.json): points.csv's room temperature and humidity are the room's, as the board "
                      "corrected them\n", page)
        self.assertEqual(used["room_temperature_offset_c"], -3.0)
        # points.csv's columns as the board wrote them, the offset nowhere added again.
        self.assertEqual((offset_room, offset_humidity), (room, humidity))
        self.assertTrue(any(value is not None for value in room))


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
        return SimpleNamespace(id=identifier, rows=rows, dry_run=False, kind="propeller")

    def test_linear_between_the_nearest_two(self):
        points = [(3000, 3000.0, 2.0), (4500, 4500.0, 5.0), (6000, 6000.0, 11.0)]
        self.assertAlmostEqual(analyze.interpolated(points, 3750.0), 3.5)
        self.assertAlmostEqual(analyze.interpolated(points, 5250.0), 8.0)
        self.assertAlmostEqual(analyze.interpolated(points, 4500.0), 5.0)
        self.assertAlmostEqual(analyze.interpolated(points, 3000.0), 2.0)
        self.assertAlmostEqual(analyze.interpolated(points, 6000.0), 11.0)

    def test_nothing_outside_the_range(self):
        # Past an end by more than 1 % of it, nothing; within 1 %, that end point measured again, its
        # own value: one target measured by two runs lands a few RPM apart.
        points = [(3000, 3000.0, 2.0), (6000, 6000.0, 11.0)]
        self.assertIsNone(analyze.interpolated(points, 2969.0))
        self.assertIsNone(analyze.interpolated(points, 6060.5))
        self.assertIsNone(analyze.interpolated([], 3000.0))
        self.assertEqual(analyze.interpolated(points, 2999.0), 2.0)
        self.assertEqual(analyze.interpolated(points, 2970.0), 2.0)
        self.assertEqual(analyze.interpolated(points, 6060.0), 11.0)
        # Without `near`, as along thrust and power, nothing past an end at all.
        self.assertEqual(analyze.interpolation(points, 2999.0), (None, None, None))
        self.assertEqual(analyze.interpolation(points, 6000.5, near=True), (11.0, points[1], points[1]))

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
        page = analyze.experiment_markdown(experiment, outcome, summary, None, analyze.Charts())
        # The table's rows as written, its header first, each row by its window's name.
        header, _, rows = table_after(page, "### The dwells and the silences")
        column = header.index("Less idle (W)")
        less_idle = {}
        for cells in rows:
            less_idle[held_text(cells[0], in_table=True)] = cells[column]
        silence_after = [row for row in experiment.rows if row.kind == "silence_after"][0]
        self.assertIsNotNone(silence_after.board["power_less_idle_w"])
        for label in ("the silence", "the silence after"):
            self.assertEqual(less_idle[label], "–", label)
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
        # The speed, the mean weighted by good replies, to a whisker of the target: the unsettled
        # dwell and the aborted one, each a cross of its own, off its leg's line.
        self.assertEqual([(round(point[0]), point[2]) for point in crosses], [(4000, 2), (4500, 3)])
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
        page = analyze.deltas_markdown(self.experiment, self.base_experiment)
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["parameters"]["counts_per_gram"] = 412.5
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["parameters"]["counts_per_gram"] = 410
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["sweep"]["top_rpm"] = 1e306
        config["parameters"].update(kv=huge, cell_rating_g=huge, throttle_margin=1e308)
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        status, printed = run_main([folder, "--out", os.path.join(self.folder, "absurd_report")])
        self.assertEqual(status, analyze.EXIT_PASSED, printed)
        self.assertIn("wrote report.md", printed)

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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        del config["dry_run"]
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        with open(os.path.join(self.made.folder, "points.csv"), newline="", encoding="utf-8") as file:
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
        with open(os.path.join(self.made.folder, "points.csv"), newline="", encoding="utf-8") as file:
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
        with open(os.path.join(self.made.folder, "points.csv"), newline="", encoding="utf-8") as file:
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
        with open(os.path.join(out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = {row["experiment"]: row for row in csv.DictReader(file)}
        self.assertEqual((rows[self.made.id]["results_json"], rows[self.base.id]["results_json"]), ("passed", ""))
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        by_id = {entry["summary"]["experiment"]: entry for entry in document["experiments"]}
        self.assertEqual(by_id[self.made.id]["results_check"]["verdict"], "passed")
        self.assertIsNone(by_id[self.base.id]["results_check"])
        settled = by_id[self.made.id]["settled"]["thrust_g"]
        self.assertEqual(list(settled[0]), list(analyze.POINT_COLUMNS))
        with open(os.path.join(out, "check.csv"), newline="", encoding="utf-8") as file:
            results_rows = [row for row in csv.DictReader(file) if row["where"].startswith("results.json:")]
        self.assertEqual(len(results_rows), members_compared(self.reference))
        self.assertEqual({row["verdict"] for row in results_rows}, {"agrees"})
        # No zero changes results.json's numbers: its rows name none, points.csv's the one held to.
        with open(os.path.join(out, "check.csv"), newline="", encoding="utf-8") as file:
            rules = {(row["where"].startswith("results.json:"), row["zero_rule"]) for row in csv.DictReader(file)
                     if row["where"] != "files"}
        self.assertEqual(rules, {(True, ""), (False, "last")})
        report = report_of(out)
        self.assertIn("\n### The board's report\n", report)
        self.assertIn("\n✓ **results.json agrees.** ", report)
        # The analyzer's own analysis, as it was: g/W in the dwells' table, a column of numbers.
        header, alignments, _ = table_after(report, "### The dwells and the silences")
        self.assertEqual(alignments[header.index("g/W less idle")], "---:")
        self.assertIn("\n- **Limits at the experiment's voltage:** ", report)
        self.assertIn("Δ less idle (W)", report)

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
        with open(path, newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        last_us = int(rows[-1][0])
        rows += [[str(last_us + 1), "", "warning", f"warning time_us={last_us + 1} code=bad_replies text=12 %"],
                 [str(last_us + 2), "", "stop", f"stop time_us={last_us + 2} reason=client value=browser1"],
                 [str(last_us + 3), "", "warning", f"warning time_us={last_us + 3} code=bad_replies text=11 %"],
                 [str(last_us + 4), "", "stop", f"stop time_us={last_us + 4} value=-"]]
        with open(path, "w", newline="", encoding="utf-8") as file:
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
        with open(path, newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        end_us = int(rows[-1][0]) + 10_000_000
        event = (f"event time_us={end_us} kind=report text={self.made.id}: results.json written, 18 dwells, in 412 ms; "
                 "the card's thread kept 7810 bytes of its stack")
        added = [[str(end_us - 5_000_000), "", "warning", f"warning time_us={end_us - 5_000_000} code=hx711_late text=x"],
                 [str(end_us - 300_000), "browser1", "command", "status"],
                 [str(end_us - 200_000), "", "warning", f"warning time_us={end_us - 200_000} code=card_low text=y"],
                 [str(end_us), "", "event", event]]
        with open(path, "w", newline="", encoding="utf-8") as file:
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
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["propeller"]["diameter_mm"] = 1800001234
        with open(path, "w", newline="\n", encoding="utf-8") as file:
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
        self.assertIn("**Not compared:** `results.json's format is", analyze.results_markdown(results))
        # An earlier firmware's: a note, never checked.
        folder = self.copy_of(self.made, "earlier")
        with open(os.path.join(folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump({"format": "propeller_prober results 1", "head": {}, "base": {}}, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertIsNone(outcome["results"])
        self.assertIn(f"results.json: made by an earlier firmware: report id={self.made.id} makes it again",
                      experiment.notes)
        self.assertEqual(experiment.problems, [])
        # A file that is not JSON at all, or holds NaN, is a problem with the folder.
        for name, text in (("not_json", "{\"format\": "), ("nan", "{\"format\": NaN}\n")):
            folder = self.copy_of(self.made, name)
            with open(os.path.join(folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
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
            with open(os.path.join(made.folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
                file.write(text)
            status, printed = run_main([made.folder, "--out", out])
            with open(os.path.join(out, "check.csv"), newline="", encoding="utf-8") as file:
                rows = [[row["where"], row["quantity"], row["verdict"]] for row in csv.DictReader(file)
                        if "results.json" in row["where"] + row["reason"]]
            self.assertEqual(rows, expected, text)
            self.assertEqual(len([line for line in printed.splitlines() if "results.json" in line]), 1, printed)
        self.assertEqual(status, analyze.EXIT_FAILED)

    def test_a_report_a_reset_cut_is_a_note(self):
        folder = self.copy_of(self.made, "cut_report")
        with open(os.path.join(folder, "results.json.new"), "w", newline="\n", encoding="utf-8") as file:
            file.write("{\"format\": \"propel")
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertIn(f"results.json.new: the board's report was cut by a reset; report id={self.made.id} makes it "
                      "again", experiment.notes)
        self.assertIsNone(outcome["results"])
        # Any other .new is still a file a reset cut.
        with open(os.path.join(folder, "events.csv.new"), "w", newline="\n", encoding="utf-8") as file:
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


# --- the acoustics: the loudest point and the noise across the run (doc/analysis.md, "Acoustics") ------

#: **The propeller's tones the fakes here carry**, dB SPL at the nominal sensitivity before the
#: offset: each some 20 dB above the fake's pink "noise" beside it, so that each reads its own level.
TONES_DB = {"shaft": 70.0, "BPF": 80.0, "2×BPF": 74.0, "electrical": 66.0}
#: The base's tones, at other levels, so that each difference is known.
BASE_TONES_DB = {"shaft": 64.0, "BPF": 71.0, "2×BPF": 77.0, "electrical": 60.0}


def sine_at(frequency_hz, level_db, seconds=5.0, rate_hz=48_000, phase=0.3):
    """**A sine of a known level**, dB SPL at the nominal sensitivity: amplitude A in counts with
    A² ÷ 2 the level's mean square, unrounded."""
    amplitude = math.sqrt(2.0 * 10.0 ** ((level_db - analyze.NOMINAL_DB) / 10.0))
    times = numpy.arange(int(seconds * rate_hz)) / rate_hz
    return amplitude * numpy.sin(2.0 * math.pi * frequency_hz * times + phase)


def spectrum_of(counts, rate_hz=48_000, offset_db=0.0):
    """**A test's own signal as the acoustics take a recording** ([`analyze.file_spectrum`]'s shape)."""
    frequencies, power = analyze.welch_power(counts, rate_hz, analyze.DWELL_SPECTRUM_SEGMENT)
    return {"frequencies_hz": frequencies, "power": power, "levels_db": analyze.spectrum_levels(power, offset_db),
            "band_hz": float(frequencies[1] - frequencies[0]), "offset_db": offset_db}


def finite_cells(path):
    """**Every number in a CSV file is finite**: (cells read as numbers, cells that are a NaN or an
    infinity), Python's float() reading "nan", "inf" and "infinity" in any case."""
    numbers = 0
    bad = []
    with open(path, newline="", encoding="utf-8") as file:
        for row in csv.reader(file):
            for value in row:
                try:
                    read = float(value)
                except ValueError:
                    continue
                numbers += 1
                if not math.isfinite(read):
                    bad.append(value)
    return numbers, bad


def coloured_noise(seconds, exponent, rms, seed, rate_hz=48_000):
    """**Broadband noise whose power falls as 1/f^exponent**, 0 white and 1 pink, of `rms` counts:
    random spectra shaped and turned back into samples, from a seeded generator, so that every run
    draws the same."""
    frames = int(seconds * rate_hz)
    generator = numpy.random.default_rng(seed)
    spectrum = generator.normal(size=frames // 2 + 1) + 1j * generator.normal(size=frames // 2 + 1)
    frequencies = numpy.arange(frames // 2 + 1) * rate_hz / frames
    shape = numpy.zeros(frames // 2 + 1)
    shape[1:] = frequencies[1:] ** (-exponent / 2.0)
    samples = numpy.fft.irfft(spectrum * shape, frames)
    return samples * rms / math.sqrt(float(numpy.mean(samples ** 2)))


def floor_near(spectrum, frequency_hz):
    """**A spectrum's floor near a frequency**: the median level of its bands within 10 % of it."""
    near = (spectrum["frequencies_hz"] > 0.9 * frequency_hz) & (spectrum["frequencies_hz"] < 1.1 * frequency_hz)
    return float(numpy.median(spectrum["levels_db"][near]))


def kept_figures(test, draw, *arguments):
    """**The figures a chart function draws, kept to be read**: chart_content patched to keep each one
    open instead of writing it out, each closed when the test ends. (the figures, what `draw` returned)."""
    kept = []

    def keep(figure, chart_format, tight=True):
        kept.append(figure)
        test.addCleanup(analyze.pyplot.close, figure)
        return ""

    with mock.patch.object(analyze, "chart_content", keep):
        returned = draw(*arguments)
    return kept, returned


def map_column(kind, sweep=None, attempt=None, leg=None, label="", flagged=False, marks=()):
    """**A noise map's column without files**: its row as the rules, the labels and the chart read
    it, its label, whether it is flagged, and its marks, (name, Hz)."""
    return {"row": SimpleNamespace(kind=kind, sweep=sweep, attempt=attempt, leg=leg), "label": label,
            "flagged": flagged, "marks": list(marks)}


def run_columns(sweeps, up, down):
    """**A run's columns without files**: the silence, then each sweep's `up` dwells and `down`
    dwells, labelled by their speeds, then the silence after."""
    columns = [map_column("silence", label="room")]
    for sweep in range(1, sweeps + 1):
        for index in range(up):
            columns.append(map_column("dwell", sweep, 1, "up", label=str(1000 + 100 * index)))
        for index in range(down):
            columns.append(map_column("dwell", sweep, 1, "down", label=str(950 + 100 * (down - 1 - index))))
    columns.append(map_column("silence_after", label="room"))
    return columns


def drawn_noise(columns, levels):
    """**A noise map without files**, as noise_map returns one: `columns`, and by position its
    bands × columns levels; nothing missing, unread or short."""
    positions = list(levels)
    return {"columns": columns, "positions": positions, "levels": levels,
            "missing": {position: 0 for position in positions}, "unread": {position: 0 for position in positions},
            "short": {position: 0 for position in positions}, "offsets_known": True,
            "offsets_from": "config.json's calibration.microphone_offsets_db"}


def random_levels(columns, low, high, seed):
    """Made-up levels for a map's bands × columns, from `low` to `high` dB."""
    bands = len(analyze.map_bands()[0])
    return numpy.random.default_rng(seed).uniform(low, high, (bands, len(columns)))


class Tones(unittest.TestCase):
    """**The tones** (analysis.md, "Acoustics"): each one's level the greatest band within 2 % of its
    frequency, and at least a band either side; the shaft, the blade-passing frequency and its
    harmonics from the measured speed, with the blades config.json gives; a baseline's the shaft's
    orders alone."""

    def test_a_tone_reads_its_level_at_the_right_tone_between_bands_too(self):
        band = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        # On a band; halfway between two at 17.5 bands, 51.3 Hz, where 2 % is less than a band; and
        # a quieter tone a fifth below a louder one: each read at its own frequency.
        tones = [(233.0, 70.0), (17.5 * band, 64.0), (1000.0 + band / 2, 58.0), (1200.0, 78.0)]
        counts = numpy.zeros(5 * 48_000)
        for number, (frequency, level) in enumerate(tones):
            counts += sine_at(frequency, level, phase=float(number))
        spectrum = spectrum_of(numpy.round(counts))
        for frequency, level in tones:
            found = analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], frequency)
            self.assertLess(abs(found - level), 1.5, frequency)
        # Halfway between two bands is the window's worst case, 1.42 dB low: the case is there.
        found = analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], 17.5 * band)
        self.assertLess(found, 64.0 - 1.0)
        # Above the recording's highest frequency there is no band to read.
        self.assertIsNone(analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], 30_000.0))

    def test_the_reach_is_2_percent_of_the_tone(self):
        # Asked at 1 kHz: a tone 1.5 % above, 5 bands away, is found; one 3 % above is not, and
        # what is read is the window's leakage, tens of dB below.
        near = spectrum_of(numpy.round(sine_at(1015.0, 70.0)))
        self.assertLess(abs(analyze.tone_level(near["frequencies_hz"], near["levels_db"], 1000.0) - 70.0), 1.5)
        far = spectrum_of(numpy.round(sine_at(1030.0, 70.0)))
        self.assertLess(analyze.tone_level(far["frequencies_hz"], far["levels_db"], 1000.0), 50.0)

    def test_the_reach_is_one_band_where_2_percent_is_less(self):
        # At 100 Hz 2 % is 2 Hz, less than a band: the reach is one band either side, so a louder
        # tone three bands above is out of it, and the quiet one reads its own level.
        band = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        spectrum = spectrum_of(numpy.round(sine_at(100.0, 60.0) + sine_at(100.0 + 3 * band, 80.0, phase=1.0)))
        self.assertLess(abs(analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], 100.0) - 60.0), 1.5)

    def test_a_tone_above_20_khz_is_left_out_and_those_after_it_kept(self):
        # Five blades at 50,000 RPM: 5 × BPF is 20.8 kHz, left out; the electrical tone, 5.8 kHz,
        # after it in the list, kept.
        tones = analyze.dwell_tones(analyze.tone_orders(5, 7), 50_000.0)
        self.assertEqual([name for name, _, _ in tones], ["shaft", "BPF", "2×BPF", "3×BPF", "4×BPF", "electrical"])

    def test_the_shaft_the_blade_passing_frequency_and_its_harmonics_from_the_speed(self):
        tones = analyze.dwell_tones(analyze.tone_orders(2, 7), 7000.0)
        self.assertEqual([(name, order) for name, order, _ in tones],
                         [("shaft", 1), ("BPF", 2), ("2×BPF", 4), ("3×BPF", 6), ("4×BPF", 8), ("5×BPF", 10),
                          ("electrical", 7)])
        for _, order, frequency in tones:
            self.assertAlmostEqual(frequency, order * 7000.0 / 60.0, delta=1e-9)
        # Three blades: the BPF three times the shaft; no pole pairs, no electrical tone.
        three = {name: frequency for name, _, frequency in analyze.dwell_tones(analyze.tone_orders(3, None), 6000.0)}
        self.assertEqual(list(three), ["shaft", "BPF", "2×BPF", "3×BPF", "4×BPF", "5×BPF"])
        self.assertAlmostEqual(three["BPF"], 300.0, delta=1e-9)
        self.assertAlmostEqual(three["2×BPF"], 600.0, delta=1e-9)
        # Up to 5 × BPF or 20 kHz: at 100,000 RPM three blades' 4 × BPF is 20 kHz, kept, and
        # 5 × BPF, 25 kHz, left out.
        fast = [name for name, _, _ in analyze.dwell_tones(analyze.tone_orders(3, None), 100_000.0)]
        self.assertEqual(fast, ["shaft", "BPF", "2×BPF", "3×BPF", "4×BPF"])
        # No speed, no tone.
        self.assertEqual(analyze.dwell_tones(analyze.tone_orders(2, 7), None), [])
        self.assertEqual(analyze.dwell_tones(analyze.tone_orders(2, 7), 0.0), [])

    def test_a_baseline_gets_the_shaft_s_orders_alone(self):
        self.assertEqual(analyze.tone_orders(None, 7), [("shaft", 1), ("2×shaft", 2), ("3×shaft", 3), ("4×shaft", 4),
                                                        ("5×shaft", 5), ("electrical", 7)])
        self.assertEqual(analyze.tone_orders(None, None)[-1], ("5×shaft", 5))

    def test_the_blades_and_the_pole_pairs_are_whole_numbers_from_one(self):
        for value, expected in ((2, 2), (3.0, 3), (1, 1), (0, None), (-2, None), (2.5, None), ("2", None),
                                (True, None), (None, None), (float("nan"), None), (float("inf"), None)):
            self.assertEqual(analyze.whole_count(value), expected, repr(value))


class Peaks(unittest.TestCase):
    """**The strongest other peaks** (analysis.md, "Acoustics"): local maxima standing 6 dB or more
    above the floor around them, the median of the bands within a sixth of an octave either side and
    at least ten bands either side, so that neither a Welch average's ripple on a broadband floor
    nor the top of a broad hump of noise is one; none near a listed tone; a band of zeros below
    every other band."""

    def setUp(self):
        self.tones = analyze.dwell_tones(analyze.tone_orders(2, 7), 7000.0)
        self.shaft_hz = 7000.0 / 60.0

    def propeller(self, noise, names=("shaft", "BPF", "2×BPF")):
        """`noise` with the propeller's tones at 80 dB."""
        counts = numpy.array(noise)
        for name, _, frequency in self.tones:
            if name in names:
                counts += sine_at(frequency, 80.0, phase=1.0)
        return counts

    def test_ripple_on_a_sloped_floor_is_no_peak(self):
        # Pink noise and the propeller's tones, and a 3 kHz tone 12 dB above its floor: without the
        # rule, the five places go to ripple at the floor's loud low end, and the tone is left off.
        # Pink, and a floor falling more gently; three draws of each.
        for exponent in (1.0, 0.5):
            for seed in (1, 2, 3):
                noise = coloured_noise(5.0, exponent, 20_000.0, seed)
                floor = floor_near(spectrum_of(numpy.round(noise)), 3000.0)
                counts = self.propeller(noise) + sine_at(3000.0, floor + 12.0, phase=2.0)
                peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), self.tones, self.shaft_hz)
                self.assertEqual([round(peak["frequency_hz"]) for peak in peaks], [3000], (exponent, seed, peaks))

    def test_the_top_of_a_broad_hump_of_noise_is_no_peak(self):
        # Pink noise with a hump from 2 to 5 kHz 15 dB above it, the propeller's tones, 12 × shaft
        # at 55 dB and a 1,234 Hz tone at 50 dB: the two tones are the peaks, and the hump's
        # highest band, wherever the draw puts it, is not one.
        frames = 5 * 48_000
        frequencies = numpy.fft.rfftfreq(frames, 1.0 / 48_000)
        # Flat from 2 to 5 kHz, its edges falling over a sixth of an octave.
        outside = numpy.maximum(0.0, numpy.abs(numpy.log2(numpy.maximum(frequencies, 1.0) / 3162.0)) - 0.66)
        shape = numpy.exp(-0.5 * outside ** 2 / 0.15 ** 2)
        for seed in (10, 11, 12, 13):
            pink = coloured_noise(5.0, 1.0, 20_000.0, seed)
            hump = numpy.fft.irfft(numpy.fft.rfft(coloured_noise(5.0, 0.0, 1.0, seed + 10)) * shape, frames)
            # Raised to 15 dB above the pink floor at its middle.
            gain = floor_near(spectrum_of(pink), 3162.0) + 15.0 - floor_near(spectrum_of(hump), 3162.0)
            counts = (self.propeller(pink, names=("shaft", "BPF", "2×BPF", "electrical")) + hump * 10.0 ** (gain / 20.0)
                      + sine_at(12 * self.shaft_hz, 55.0, phase=2.0) + sine_at(1234.0, 50.0, phase=3.0))
            peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), self.tones, self.shaft_hz)
            found = sorted(round(peak["frequency_hz"]) for peak in peaks)
            self.assertEqual(len(found), 2, (seed, peaks))
            self.assertLess(abs(found[0] - 1234.0), 2.0, (seed, peaks))
            self.assertLess(abs(found[1] - 12 * self.shaft_hz), 2.0, (seed, peaks))

    def test_a_low_tone_stands_above_a_floor_ten_bands_wide(self):
        # Below about 250 Hz a sixth of an octave either side is fewer than ten bands, and at 30 Hz
        # a tone's own bands would be most of it: the floor reaches ten bands either side, and a
        # tone 15 dB above pink noise at 30 Hz, or at 45, is a peak.
        noise = coloured_noise(5.0, 1.0, 20_000.0, 40)
        spectrum = spectrum_of(numpy.round(noise))
        for frequency in (30.0, 45.0):
            counts = noise + sine_at(frequency, floor_near(spectrum, frequency) + 15.0)
            peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), [], None)
            self.assertEqual(len(peaks), 1, (frequency, peaks))
            self.assertLess(abs(peaks[0]["frequency_hz"] - frequency), 3.0, (frequency, peaks))

    def test_a_tone_spread_by_a_wandering_speed_is_a_peak(self):
        # A 5 kHz tone whose speed wanders over the dwell spreads over some 20 bands, as narrow
        # noise: ten bands either side lie within it, and its top would not stand above them; the
        # floor reaches a sixth of an octave either side, past it, and the top stands 20 dB above.
        frames = 5 * 48_000
        frequencies = numpy.fft.rfftfreq(frames, 1.0 / 48_000)
        spread = numpy.exp(-0.5 * ((frequencies - 5000.0) / 25.0) ** 2)
        for seed in (31, 32, 33, 34):
            noise = coloured_noise(5.0, 0.0, 2000.0, seed)
            tone = numpy.fft.irfft(numpy.fft.rfft(coloured_noise(5.0, 0.0, 1.0, seed + 50)) * spread, frames)
            # Its loudest band 20 dB above the floor there.
            gain = floor_near(spectrum_of(numpy.round(noise)), 5000.0) + 20.0 - float(
                numpy.max(spectrum_of(tone)["levels_db"]))
            peaks = analyze.strongest_peaks(spectrum_of(numpy.round(noise + tone * 10.0 ** (gain / 20.0))), [], None)
            self.assertTrue(peaks, seed)
            self.assertTrue(all(abs(peak["frequency_hz"] - 5000.0) < 100.0 for peak in peaks), (seed, peaks))

    def test_the_floor_reaches_a_sixth_of_an_octave_above_too(self):
        # White noise, a band of noise from 3 to 5 kHz 30 dB above it, and a tone at 5,150 Hz 12 dB
        # above the white floor, just past the band: below the tone the floor's reach lies mostly in
        # the band, above it mostly outside; the median of both sides is the white floor, and the
        # tone stands above it. A reach cut short above, or a mean, puts the floor in the band.
        frames = 5 * 48_000
        frequencies = numpy.fft.rfftfreq(frames, 1.0 / 48_000)
        loud = ((frequencies > 3000.0) & (frequencies < 5000.0)).astype(float)
        noise = coloured_noise(5.0, 0.0, 2000.0, 61)
        band = numpy.fft.irfft(numpy.fft.rfft(coloured_noise(5.0, 0.0, 1.0, 62)) * loud, frames)
        floor = floor_near(spectrum_of(numpy.round(noise)), 6000.0)
        gain = floor + 30.0 - floor_near(spectrum_of(band), 4000.0)
        counts = noise + band * 10.0 ** (gain / 20.0) + sine_at(5150.0, floor + 12.0, phase=1.0)
        peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), [], None)
        self.assertTrue(any(abs(peak["frequency_hz"] - 5150.0) < 3.0 for peak in peaks), peaks)

    def test_a_weak_tone_beside_a_strong_one(self):
        # A tone 60 dB above white noise at 1 kHz, and one 9 dB above it at 1,060 Hz, within the
        # strong one's sixth of an octave: the floor is a median, which the strong tone's few bands
        # hardly move, and the weak tone is a peak. A mean would lift the floor by the strong tone.
        noise = coloured_noise(5.0, 0.0, 2000.0, 70)
        floor = floor_near(spectrum_of(numpy.round(noise)), 1000.0)
        counts = noise + sine_at(1000.0, floor + 60.0) + sine_at(1060.0, floor + 9.0, phase=1.0)
        peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), [], None)
        self.assertTrue(any(abs(peak["frequency_hz"] - 1060.0) <= 2.0 for peak in peaks), peaks)

    def test_a_peak_within_a_tone_s_reach_is_left_out(self):
        # 5 × BPF at 7,000 RPM, 1,166.7 Hz, read 23.3 Hz either side: a tone 15 Hz above it, 20 dB
        # above the floor, lies within that reach and is not a peak.
        harmonic = 10 * 7000.0 / 60.0
        noise = coloured_noise(5.0, 0.0, 2000.0, 81)
        floor = floor_near(spectrum_of(numpy.round(noise)), 1200.0)
        counts = noise + sine_at(harmonic, floor + 30.0) + sine_at(harmonic + 15.0, floor + 20.0, phase=1.0)
        peaks = analyze.strongest_peaks(spectrum_of(numpy.round(counts)), self.tones, self.shaft_hz)
        self.assertFalse(any(abs(peak["frequency_hz"] - harmonic) < 30.0 for peak in peaks), peaks)

    def test_two_maxima_of_one_spread_tone_are_one_peak(self):
        # Made-up powers: a floor of 1 count², and a maximum 20 dB above it at band 358, 1,048.8 Hz,
        # whose reach is 2 % of it, 21.0 Hz. A second maximum 18 dB above the floor 6 bands up,
        # 17.6 Hz away, lies within it: as a tone that a wandering speed spreads leaves them, the
        # louder stands for both. A third, 15 dB above the floor 9 bands up, 26.4 Hz away, lies
        # beyond it and is a peak of its own.
        band = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        power = numpy.ones(2000)
        power[358] = 100.0
        power[364] = 10.0 ** 1.8
        power[367] = 10.0 ** 1.5
        spectrum = {"frequencies_hz": numpy.arange(2000) * band, "power": power,
                    "levels_db": analyze.spectrum_levels(power, 0.0), "band_hz": band, "offset_db": 0.0}
        peaks = analyze.strongest_peaks(spectrum, [], None)
        self.assertEqual([peak["frequency_hz"] for peak in peaks], [358 * band, 367 * band])

    def test_a_spectrum_of_zeros_has_no_peak(self):
        self.assertEqual(analyze.strongest_peaks(spectrum_of(numpy.zeros(240_000)), [], None), [])

    def test_a_band_of_zeros_counts_below_the_quietest_band(self):
        # Made-up powers: the first hundred bands 1 count², the quietest finite level; a band 6.5 dB
        # above them at 879 Hz; every other band zeros. Beside the peak and in the floor around it,
        # the zeros count 1 dB below the quietest band, so the peak stands 7.5 dB above its floor.
        # Counted above the quietest band, it would stand 5.5 dB, too little; above the peak, it
        # would be no local maximum.
        band = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        power = numpy.zeros(1000)
        power[:100] = 1.0
        power[300] = 10.0 ** 0.65
        spectrum = {"frequencies_hz": numpy.arange(1000) * band, "power": power,
                    "levels_db": analyze.spectrum_levels(power, 0.0), "band_hz": band, "offset_db": 0.0}
        peaks = analyze.strongest_peaks(spectrum, [], None)
        self.assertEqual([peak["frequency_hz"] for peak in peaks], [300 * band])


class LoudestDwell(unittest.TestCase):
    """**Which dwell is the loudest point**: among the settled dwells, the greatest A-weighted level
    at any microphone, the first on a tie; none without a level, and why. **The base's dwell**: the
    settled one nearest in speed, the first on a tie, accepted within 5 % of it."""

    @staticmethod
    def row(index, levels, flags=(), kind="dwell", window=True):
        # A points.csv row as chart_value reads it: points.csv's own levels, no file recomputed.
        from types import SimpleNamespace
        board = {"rpm": 1000.0 * index}
        for position, level in levels.items():
            board[f"sound_{position}_dba"] = level
        dwell = kind == "dwell"
        return SimpleNamespace(kind=kind, leg="up" if dwell else None, index=index,
                               target_rpm=1000.0 * index if dwell else None, flags=list(flags), derived={},
                               recomputed={}, board=board, has_window=lambda: window)

    @staticmethod
    def experiment(rows):
        from types import SimpleNamespace
        return SimpleNamespace(rows=rows, late_recordings={})

    def loudest(self, rows):
        """(index, position, level) of the loudest dwell, or None."""
        found = analyze.loudest_dwell(self.experiment(rows))
        if found is None:
            return None
        return found[0].index, found[1], found[2]

    def test_settled_dwells_only(self):
        # Louder, and passed over: an unsettled dwell, an aborted one, a silence, a dwell with no window.
        rows = [self.row(1, {"top": 70.0}), self.row(2, {"top": 90.0}, flags=("unsettled",)),
                self.row(3, {"top": 85.0}, flags=("aborted",)), self.row(4, {"top": 72.0}),
                self.row(5, {"top": 95.0}, kind="silence"), self.row(6, {"top": 99.0}, window=False)]
        self.assertEqual(self.loudest(rows), (4, "top", 72.0))

    def test_the_first_wins_a_tie(self):
        rows = [self.row(1, {"top": 70.0}), self.row(2, {"plane": 72.0}), self.row(3, {"top": 72.0}),
                self.row(4, {"bottom": 72.0})]
        self.assertEqual(self.loudest(rows), (2, "plane", 72.0))
        # Within a dwell, the first position in points.csv's order.
        self.assertEqual(self.loudest([self.row(1, {"bottom": 72.0, "top": 72.0})]), (1, "top", 72.0))

    def test_any_microphone_can_make_it(self):
        rows = [self.row(1, {"top": 80.0, "plane": 60.0}), self.row(2, {"top": 70.0, "plane": 85.0}),
                self.row(3, {"bottom": 84.0})]
        self.assertEqual(self.loudest(rows), (2, "plane", 85.0))
        rows.append(self.row(4, {"top": 50.0, "bottom": 86.0}))
        self.assertEqual(self.loudest(rows), (4, "bottom", 86.0))

    def test_none_without_levels(self):
        rows = [self.row(1, {}), self.row(2, {}), self.row(3, {"top": 80.0}, kind="silence")]
        self.assertIsNone(self.loudest(rows))
        self.assertEqual(analyze.no_loudest_words(self.experiment(rows)), "no settled dwell has a level at any microphone")
        unsettled = [self.row(1, {"top": 80.0}, flags=("unsettled",))]
        self.assertIsNone(self.loudest(unsettled))
        self.assertTrue(analyze.no_loudest_words(self.experiment(unsettled)).startswith("no dwell is settled"))
        silences = [self.row(1, {"top": 40.0}, kind="silence"), self.row(2, {"top": 41.0}, kind="silence_after")]
        self.assertIsNone(self.loudest(silences))
        self.assertEqual(analyze.no_loudest_words(self.experiment(silences)),
                         "points.csv has no dwell, as a run of its silences alone has none")

    def base_dwell(self, speeds, rpm):
        """(the index of the base's dwell found, its speed, accepted) among dwells of `speeds`, each
        recorded, points.csv's speeds as base_dwell reads them; None for a dwell without a speed."""
        rows = []
        for index, speed in enumerate(speeds, start=1):
            row = self.row(index, {})
            row.board["rpm"] = speed
            rows.append(row)
        # Every dwell recorded: file_for, which reads index.csv and the folder, made to find a file.
        with mock.patch.object(analyze, "file_for", lambda experiment, row, position: "recorded.wav"):
            found, speed, accepted = analyze.base_dwell(self.experiment(rows), rpm)
        return (found.index if found is not None else None), speed, accepted

    def test_the_base_s_dwell_nearest_in_speed_the_first_on_a_tie(self):
        self.assertEqual(self.base_dwell([5000.0, 6800.0, 7300.0], 7000.0), (2, 6800.0, True))
        # As near either side: the first in points.csv's order.
        self.assertEqual(self.base_dwell([6900.0, 7100.0], 7000.0), (1, 6900.0, True))
        self.assertEqual(self.base_dwell([7100.0, 6900.0], 7000.0), (1, 7100.0, True))

    def test_the_base_s_dwell_is_accepted_within_5_percent_of_the_speed(self):
        # 350 RPM from 7,000 is exactly 5 %: accepted either side; 351 RPM is not.
        self.assertEqual(self.base_dwell([6650.0], 7000.0), (1, 6650.0, True))
        self.assertEqual(self.base_dwell([7350.0], 7000.0), (1, 7350.0, True))
        self.assertEqual(self.base_dwell([6649.0], 7000.0), (1, 6649.0, False))

    def test_a_base_s_dwell_without_a_speed_is_passed_over(self):
        # The first settled dwell has no speed: the search goes on past it.
        self.assertEqual(self.base_dwell([None, 6800.0], 7000.0), (2, 6800.0, True))
        self.assertEqual(self.base_dwell([None], 7000.0), (None, None, False))


class Acoustics(Temporary):
    """**The loudest point and the noise across the run on fakes with the propeller's tones**
    (fake_experiment.py's `Setup.tones_db`), the bottom microphone alone: each tone read at its own
    level less the position's offset at the loudest point; the base's dwell matched within 5 % of
    its speed, its tones at the same orders of its own speed, the differences known; the map a
    column per recorded window in the order measured, a blank one where a file is missing, cannot
    be read or is too short, the marks at each dwell's measured speed, none for a dry run; its bands
    the greatest of the spectrum's, and its scale one for every microphone."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup(tones_db=TONES_DB)
        # A base whose top, 6,700 RPM, is 4.3 % below the loudest point's 7,000; another's, 6,600,
        # 5.7 % below.
        near = dataclasses.replace(fake_experiment.baseline_setup(setup), top_rpm=6700, tones_db=BASE_TONES_DB)
        far = dataclasses.replace(near, name="base02", top_rpm=6600)
        cls.near = fake_experiment.make_experiment(cls.folder, near)
        cls.far = fake_experiment.make_experiment(cls.folder, far)
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.near.id))
        analysis = analyze.analyze([cls.made.folder, cls.near.folder, cls.far.folder])
        by_id = {experiment.id: (experiment, outcome) for experiment, outcome in analysis.experiments}
        cls.experiment, cls.outcome = by_id[cls.made.id]
        cls.far_experiment = by_id[cls.far.id][0]
        cls.near_experiment = by_id[cls.near.id][0]
        cls.near_noise = by_id[cls.near.id][1]["noise_map"]
        cls.point = cls.outcome["loudest_point"]
        cls.noise = cls.outcome["noise_map"]
        cls.offset = setup.offsets_db["bottom"]

    def tones(self, point=None):
        return {tone["name"]: tone for tone in (point or self.point)["tones"]}

    def test_the_tones_at_the_loudest_point(self):
        point = self.point
        self.assertEqual((point["sweep"], point["leg"], point["index"], point["target_rpm"]), (1, "up", 5, 7000.0))
        self.assertAlmostEqual(point["rpm"], 7000.0, delta=0.01)
        self.assertEqual(point["position"], "bottom")
        tones = self.tones()
        self.assertEqual(list(tones), ["shaft", "BPF", "2×BPF", "3×BPF", "4×BPF", "5×BPF", "electrical"])
        for name, level in TONES_DB.items():
            self.assertAlmostEqual(tones[name]["frequency_hz"],
                                   fake_experiment.TONE_ORDERS[name] * point["rpm"] / 60.0, delta=1e-9)
            # Each read at its level less the position's offset.
            self.assertLess(abs(tones[name]["levels_db"]["bottom"] - (level - self.offset)), 1.5, name)

    def test_the_spectrum_is_the_file_s_less_the_offset(self):
        # Welch's method over the whole file, 16,384-sample Hann windows overlapping by half,
        # less the position's offset, as worked out here from the file itself.
        name = analyze.file_for(self.experiment, self.point["row"], "bottom")
        wav = analyze.read_wav(self.experiment.files.read(name))
        frequencies, power = signal.welch(wav.counts(0), fs=48_000, window="hann", nperseg=16_384, noverlap=8_192,
                                          scaling="spectrum")
        spectrum = self.point["spectra"]["bottom"]
        numpy.testing.assert_array_equal(spectrum["frequencies_hz"], frequencies)
        expected = 10.0 * numpy.log10(power) + analyze.NOMINAL_DB - self.offset
        self.assertLess(float(numpy.max(numpy.abs(spectrum["levels_db"] - expected))), 1e-9)
        self.assertAlmostEqual(spectrum["band_hz"], 48_000 / 16_384, delta=1e-12)

    def test_the_tones_and_the_marks_from_the_measured_speed_not_the_target(self):
        # config.json's pole pairs made 8 where the fake's motor has 7: each speed measured from the
        # electrical speed is 7/8 of its target, and the tones and the marks follow the measured one.
        folder = self.copy_of(self.made, "eight_pole_pairs")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["parameters"]["pole_pairs"] = 8
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        point = outcome["loudest_point"]
        self.assertEqual(point["target_rpm"], 7000.0)
        self.assertAlmostEqual(point["rpm"], 7000.0 * 7 / 8, delta=0.01)
        tones = self.tones(point)
        self.assertAlmostEqual(tones["BPF"]["frequency_hz"], 2 * point["rpm"] / 60.0, delta=1e-9)
        self.assertAlmostEqual(tones["electrical"]["frequency_hz"], 8 * point["rpm"] / 60.0, delta=1e-9)
        for column in outcome["noise_map"]["columns"]:
            if column["row"].kind == "dwell":
                self.assertAlmostEqual(column["marks"][0][1], column["row"].target_rpm * 7 / 8 / 60.0, delta=0.01)

    def test_the_base_s_dwell_is_settled_and_recorded(self):
        # The near base's 6,700 RPM dwell flagged unsettled, or without its file: passed over, and
        # its next nearest, 6,200 RPM, is 11 % away: no base, which is said.
        unsettled = fake_experiment.make_experiment(os.path.join(self.folder, "base_unsettled"), dataclasses.replace(
            self.near.setup, flags={(1, "up", 5): "unsettled"}))
        unrecorded = self.copy_of(self.near, "base_unrecorded")
        os.remove(os.path.join(unrecorded, "audio", "sweep1_up_05_bottom.wav"))
        for folder in (unsettled.folder, unrecorded):
            base_experiment = analyze.analyze([folder]).experiments[0][0]
            point = analyze.loudest_point(self.experiment, base_experiment)
            self.assertIsNone(point["base"], folder)
            self.assertTrue(any("its nearest, sweep 1, down leg, point 1 (6200 RPM)" in note for note in point["notes"]),
                            point["notes"])

    def test_a_louder_unsettled_dwell_is_passed_over(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "unsettled"), quiet_setup(
            tones_db=TONES_DB, flags={(1, "up", 5): "unsettled"}))
        outcome = analyze.analyze([made.folder]).experiments[0][1]
        point = outcome["loudest_point"]
        # The top dwell, 7,000 RPM, flagged: the next loudest is the down leg's first, 6,500.
        self.assertEqual((point["leg"], point["index"], point["target_rpm"]), ("down", 1, 6500.0))
        # In the map it is drawn all the same, and marked.
        flagged = [column["label"] for column in outcome["noise_map"]["columns"] if column["flagged"]]
        self.assertEqual(flagged, ["7000"])

    def test_the_loads_and_the_levels_as_the_charts_take_them(self):
        row = self.point["row"]
        for name in ("rpm", "thrust_g", "power_w", "power_less_idle_w"):
            self.assertEqual(self.point[name], analyze.chart_value(row, name, self.experiment), name)
        self.assertEqual(self.point["grams_per_watt"], self.point["thrust_g"] / self.point["power_less_idle_w"])
        # The bottom microphone alone recorded: no other has a level, and none is listed.
        self.assertEqual(list(self.point["levels"]), ["bottom"])
        levels = self.point["levels"]["bottom"]
        self.assertEqual(levels["a_weighted_db"], analyze.chart_value(row, "sound_bottom_dba", self.experiment))
        # The unweighted level from the file, less the position's offset as the A-weighted one is.
        self.assertAlmostEqual(levels["unweighted_db"], row.derived["sound_bottom_unweighted_db"] - self.offset,
                               delta=1e-12)

    def copy_without_offsets(self, made, name):
        """A copy of `made` whose config.json's calibration is no object: its offsets unknown."""
        folder = self.copy_of(made, name)
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["calibration"] = 5
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        return folder

    def test_offsets_unknown_at_the_nominal_sensitivity_which_is_said(self):
        # config.json's calibration not an object: the offsets are unknown, the levels, the spectra
        # and the map at the nominal sensitivity, and the captions say so.
        experiment, outcome = analyze.analyze([self.copy_without_offsets(self.made, "offsets_unknown")]).experiments[0]
        self.assertFalse(experiment.offsets_known)
        point = outcome["loudest_point"]
        spectrum = point["spectra"]["bottom"]
        expected = 10.0 * numpy.log10(spectrum["power"]) + analyze.NOMINAL_DB
        self.assertLess(float(numpy.max(numpy.abs(spectrum["levels_db"] - expected))), 1e-9)
        self.assertTrue(any("nominal sensitivity" in note for note in point["notes"]), point["notes"])
        for page in (analyze.loudest_point_markdown(experiment, point, analyze.Charts()),
                     analyze.noise_map_markdown(experiment, outcome["noise_map"], analyze.Charts())):
            self.assertIn("dB SPL at the INMP441's nominal sensitivity, as the microphones' offsets are `unknown: "
                          "config.json's calibration is not an object`", page)
        # The A-weighted level is the file's own at the nominal sensitivity, as recordings.csv has
        # it and as the unweighted one beside it is; not points.csv's, which has the board's offset
        # off, 0.3 dB away.
        record = [record for record in outcome["recordings"] if record["file"] == "audio/sweep1_up_05_bottom.wav"][0]
        self.assertEqual(point["levels"]["bottom"]["a_weighted_db"], record["a_weighted_db"])
        self.assertEqual(point["levels"]["bottom"]["unweighted_db"], record["unweighted_db"])
        board = analyze.chart_value(point["row"], "sound_bottom_dba", experiment)
        self.assertAlmostEqual(board - record["a_weighted_db"], -self.offset, delta=0.002)
        page = analyze.loudest_point_markdown(experiment, point, analyze.Charts())
        self.assertIn(f"\n- **Levels:** bottom {record['a_weighted_db']:.1f} dB(A), "
                      f"{record['unweighted_db']:.1f} dB unweighted; the loudest at the bottom microphone by "
                      "points.csv's levels, which have the board's offsets off\n", page)
        # With the offsets known the levels shown chose it, and nothing more is said.
        self.assertNotIn("by points.csv", analyze.loudest_point_markdown(self.experiment, self.point, analyze.Charts()))

    def test_a_base_whose_offsets_are_unknown_is_said(self):
        # The base's offsets unknown and this experiment's known: the base's tones at the nominal
        # sensitivity, each difference carrying the microphone's offset, -0.3 dB, with its sign
        # turned, which is said.
        base_experiment = analyze.analyze([self.copy_without_offsets(self.near, "base_offsets_unknown")]).experiments[0][0]
        point = analyze.loudest_point(self.experiment, base_experiment)
        self.assertIn(f"the base {self.near.id}'s microphones' offsets are unknown: config.json's calibration is not an "
                      "object: its spectra and tones at the INMP441's nominal sensitivity and this experiment's less "
                      "their offsets, so each difference carries that microphone's offset", point["notes"])
        known = self.tones()
        for name in TONES_DB:
            moved = self.tones(point)[name]["delta_db"]["bottom"] - known[name]["delta_db"]["bottom"]
            self.assertAlmostEqual(moved, -self.offset, delta=0.01, msg=name)
        # The other way about: this experiment's unknown, the base's known.
        experiment = analyze.analyze([self.copy_without_offsets(self.made, "made_offsets_unknown")]).experiments[0][0]
        point = analyze.loudest_point(experiment, self.near_experiment)
        self.assertIn(f"the base {self.near.id}'s spectra and tones are less its microphones' offsets and this "
                      "experiment's at the INMP441's nominal sensitivity, so each difference carries that "
                      "microphone's offset", point["notes"])
        # Both known, as the fakes are, or both unknown: nothing to say.
        self.assertFalse(any("each difference carries" in note for note in self.point["notes"]))
        point = analyze.loudest_point(experiment, base_experiment)
        self.assertFalse(any("each difference carries" in note for note in point["notes"]), point["notes"])

    def test_no_measured_speed_at_the_loudest_dwell(self):
        # config.json without pole pairs, so the speed is points.csv's, and points.csv's empty, then
        # 0, at the loudest dwell: no tone and no base, each said.
        for speed in ("", "0"):
            folder = self.copy_of(self.made, f"no_speed_{speed or 'empty'}")
            path = os.path.join(folder, "config.json")
            with open(path, encoding="utf-8") as file:
                config = json.load(file)
            config["parameters"]["pole_pairs"] = None
            with open(path, "w", newline="\n", encoding="utf-8") as file:
                json.dump(config, file)

            def empty_speed(row):
                if (row["kind"], row["leg"], row["index"]) == ("dwell", "up", "5"):
                    row["rpm"] = speed

            rewrite_points(folder, empty_speed)
            experiment = analyze.analyze([folder]).experiments[0][0]
            point = analyze.loudest_point(experiment, self.near_experiment)
            self.assertEqual((point["leg"], point["index"]), ("up", 5))
            self.assertEqual((point["tones"], point["base"], point["peaks_position"]), ([], None, "bottom"))
            self.assertIn("no measured speed at this dwell: no tone is worked out", point["notes"])
            self.assertIn(f"no measured speed at this dwell: the base {self.near.id} is not set against it", point["notes"])
            self.assertTrue(point["peaks"] and all(peak["shaft_ratio"] is None for peak in point["peaks"]))

    def test_without_spectra_no_tones_table(self):
        # The loudest dwell's file gone: its level is points.csv's, it has no spectrum, and the tones,
        # worked out from the speed, have no level to show: no table of their names alone.
        folder = self.copy_of(self.made, "no_spectrum")
        os.remove(os.path.join(folder, "audio", "sweep1_up_05_bottom.wav"))
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        point = outcome["loudest_point"]
        self.assertEqual((point["index"], point["spectra"]), (5, {}))
        self.assertTrue(point["tones"])
        page = analyze.loudest_point_markdown(experiment, point, analyze.Charts())
        self.assertIn("\n* `the bottom microphone has no file at this dwell: no spectrum there`", page)
        self.assertNotIn("| Tone |", page)
        self.assertIn("\n| Tone | Frequency (Hz) |", analyze.loudest_point_markdown(self.experiment, self.point,
                                                                              analyze.Charts()))

    def test_the_facts_and_the_opening_line(self):
        page = analyze.loudest_point_markdown(self.experiment, self.point, analyze.Charts())
        self.assertIn("\n- **Dwell:** `sweep 1, up leg, point 5 (7000 RPM)`, 7,000 RPM measured\n", page)
        self.assertIn(f"\n- **Base:** `{self.near.id}`'s `sweep 1, up leg, point 5 (6700 RPM)`, 6,700 RPM "
                      "measured, -4.3 %", page)
        self.assertIn("its spectra and its tones, set against the base at equal speed.\n", page)
        # Without a base among the inputs there is nothing to set it against.
        alone, outcome = analyze.analyze([self.made.folder]).experiments[0]
        page = analyze.loudest_point_markdown(alone, outcome["loudest_point"], analyze.Charts())
        self.assertIn("its loads, its levels, its spectra and its tones.\n", page)
        self.assertNotIn("set against the base", page)

    def test_a_recording_at_another_rate_has_bands_as_wide(self):
        # White noise as dense at every rate, its RMS growing with the band it fills, and a 1 kHz
        # tone, at 8, 16, 44.1, 48 and 96 kHz: Hann windows as long in time as 16,384 samples at
        # 48 kHz, so 2.93 Hz bands at every rate, and the noise's level per band the same at each.
        # Windows of 16,384 samples at 8 kHz would make bands of 0.49 Hz, and read it 7.8 dB lower.
        levels = {}
        for rate in (8_000, 16_000, 44_100, 48_000, 96_000):
            rms = 2000.0 * math.sqrt(rate / 48_000)
            counts = numpy.round(coloured_noise(5.0, 0.0, rms, 21, rate_hz=rate)
                                 + sine_at(1000.0, 75.0, rate_hz=rate)).astype(numpy.int64)
            data = fake_experiment.wav_header(1, rate, 24, len(counts))
            values = counts & 0xFFFFFF
            data += numpy.stack([values & 0xFF, (values >> 8) & 0xFF, (values >> 16) & 0xFF], axis=1).astype(
                numpy.uint8).tobytes()
            experiment = SimpleNamespace(files=SimpleNamespace(read=lambda name, data=data: data),
                                         offsets_db={"bottom": 0.0}, sound_readings={}, sound_frequencies={})
            spectrum, why = analyze.file_spectrum(experiment, "at_a_rate.wav", "bottom")
            self.assertIsNone(why)
            self.assertAlmostEqual(spectrum["band_hz"], 48_000 / 16_384, delta=0.001, msg=rate)
            self.assertLess(abs(analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], 1000.0) - 75.0), 1.5)
            levels[rate] = floor_near(spectrum, 3000.0)
        for rate, level in levels.items():
            self.assertLess(abs(level - levels[48_000]), 0.5, rate)

    def test_the_map_s_rules_its_sweeps_names_and_its_labels(self):
        # A reset's shape: sweep 1 cut after four up dwells, run again as attempt 2, then sweep 2.
        columns = [map_column("silence")]
        columns += [map_column("dwell", 1, 1, "up") for _ in range(4)]
        columns += [map_column("dwell", 1, 2, "up") for _ in range(5)] + [map_column("dwell", 1, 2, "down")
                                                                         for _ in range(4)]
        columns += [map_column("dwell", 2, 1, "up") for _ in range(5)] + [map_column("dwell", 2, 1, "down")
                                                                         for _ in range(4)]
        columns += [map_column("silence_after")]
        rules, beginnings = analyze.map_rules(columns)
        self.assertEqual(rules, [(1, "sweep"), (5, "sweep"), (10, "leg"), (14, "sweep"), (19, "leg"), (23, "sweep")])
        self.assertEqual(beginnings, [1, 5, 14])
        # No silence kept, the first column a dwell: it begins its sweep, and a leg's rule follows.
        self.assertEqual(analyze.map_rules([map_column("dwell", 1, 1, "up"), map_column("dwell", 1, 1, "down")]),
                         ([(1, "leg")], [0]))
        # Every column labelled up to 40 of them; past it every n-th.
        self.assertEqual([analyze.map_label_stride(count) for count in (2, 40, 41, 80, 81, 173)], [1, 1, 2, 2, 3, 5])
        self.assertEqual(analyze.map_labelled(columns), list(range(len(columns))))

    def test_both_silences_are_labelled_room_past_40_columns(self):
        # 171 dwells between the silences, 173 columns: every 5th labelled, from the first; the
        # silence after, column 172, is no 5th, and labelled all the same, the 5th before it, 170,
        # left unlabelled, so that no two labels come closer than 5 columns.
        for sweeps, up, down in ((9, 10, 9), (2, 12, 11), (10, 60, 59)):
            columns = run_columns(sweeps, up, down)
            stride = analyze.map_label_stride(len(columns))
            labelled = analyze.map_labelled(columns)
            self.assertEqual((labelled[0], labelled[-1]), (0, len(columns) - 1), len(columns))
            self.assertGreaterEqual(min(numpy.diff(labelled)), stride, len(columns))
            for number in range(stride, len(columns) - stride, stride):
                self.assertIn(number, labelled, (len(columns), number))
        columns = run_columns(9, 10, 9)
        self.assertEqual((len(columns), analyze.map_label_stride(len(columns))), (173, 5))
        self.assertEqual(analyze.map_labelled(columns)[-3:], [160, 165, 172])

    def test_the_base_matched_within_5_percent(self):
        base = self.point["base"]
        self.assertEqual((base["experiment"], base["sweep"], base["leg"], base["index"]), (self.near.id, 1, "up", 5))
        self.assertAlmostEqual(base["rpm"], 6700.0, delta=0.01)
        self.assertEqual(list(self.point["base_spectra"]), ["bottom"])

    def test_no_base_beyond_5_percent_which_is_said(self):
        point = analyze.loudest_point(self.experiment, self.far_experiment)
        self.assertIsNone(point["base"])
        self.assertEqual(point["base_spectra"], {})
        self.assertTrue(any("no settled dwell within 5 % of 7,000 RPM" in note and "6,600 RPM, -5.7 %" in note
                            and "drawn without the base" in note for note in point["notes"]), point["notes"])
        for tone in point["tones"]:
            self.assertEqual((tone["base_frequency_hz"], tone["base_levels_db"], tone["delta_db"]), (None, {}, {}))
        page = analyze.loudest_point_markdown(self.experiment, point, analyze.Charts())
        self.assertIn("no settled dwell within 5 % of 7,000 RPM", page)
        self.assertNotIn("Base frequency (Hz)", page)

    def test_the_base_s_tones_at_its_own_speed(self):
        tones = self.tones()
        for name, level in BASE_TONES_DB.items():
            self.assertAlmostEqual(tones[name]["base_frequency_hz"],
                                   fake_experiment.TONE_ORDERS[name] * self.point["base"]["rpm"] / 60.0, delta=1e-9)
            self.assertLess(abs(tones[name]["base_levels_db"]["bottom"] - (level - self.offset)), 1.5, name)

    def test_the_deltas(self):
        tones = self.tones()
        for name in TONES_DB:
            tone = tones[name]
            self.assertEqual(tone["delta_db"]["bottom"], tone["levels_db"]["bottom"] - tone["base_levels_db"]["bottom"])
            # The experiment less the base: each reading within 1.5 dB, so their difference within 3.
            self.assertLess(abs(tone["delta_db"]["bottom"] - (TONES_DB[name] - BASE_TONES_DB[name])), 3.0, name)

    def test_the_strongest_other_peaks(self):
        peaks = self.point["peaks"]
        self.assertEqual(self.point["peaks_position"], "bottom")
        self.assertEqual(len(peaks), 5)
        levels = [peak["level_db"] for peak in peaks]
        self.assertEqual(levels, sorted(levels, reverse=True))
        spectrum = self.point["spectra"]["bottom"]
        shaft_hz = self.point["rpm"] / 60.0
        for peak in peaks:
            self.assertTrue(20.0 <= peak["frequency_hz"] <= 20_000.0, peak)
            # None within a tone's reach; each a band above both its neighbours.
            for tone in self.point["tones"]:
                reach = analyze.tone_reach_hz(tone["frequency_hz"], spectrum["band_hz"])
                self.assertGreater(abs(peak["frequency_hz"] - tone["frequency_hz"]), reach, tone["name"])
            index = int(numpy.argmin(numpy.abs(spectrum["frequencies_hz"] - peak["frequency_hz"])))
            self.assertGreater(spectrum["levels_db"][index], spectrum["levels_db"][index - 1])
            self.assertGreater(spectrum["levels_db"][index], spectrum["levels_db"][index + 1])
            self.assertAlmostEqual(peak["shaft_ratio"], peak["frequency_hz"] / shaft_hz, delta=1e-12)
        # The fake's 1 kHz tone, the loudest sound that is no tone of the propeller's.
        self.assertLess(abs(peaks[0]["frequency_hz"] - 1000.0), 2.0)

    def test_one_column_per_recorded_window_in_measured_order(self):
        recorded = [window for window in self.made.windows if window.records()]
        columns = self.noise["columns"]
        self.assertEqual([column["row"].label for column in columns], [window.label() for window in recorded])
        self.assertEqual([column["label"] for column in columns],
                         ["room", "3000", "4000", "5000", "6000", "7000", "6500", "5500", "4500", "3500", "room"])
        self.assertEqual(self.noise["positions"], ["bottom"])
        levels = self.noise["levels"]["bottom"]
        self.assertEqual(levels.shape, (len(analyze.map_bands()[0]), len(recorded)))
        # Every band of every column filled: 20 Hz to 20.5 kHz all lie below 24 kHz.
        self.assertFalse(numpy.isnan(levels).any())
        self.assertEqual((self.noise["missing"]["bottom"], self.noise["unread"]["bottom"]), (0, 0))

    def test_the_marks_at_each_column_s_speed(self):
        for column in self.noise["columns"]:
            row = column["row"]
            if row.kind != "dwell":
                self.assertEqual(column["marks"], [], row.label)
                continue
            rpm = analyze.chart_value(row, "rpm", self.experiment)
            self.assertEqual([name for name, _ in column["marks"]], ["shaft", "BPF", "2×BPF"])
            for (_, frequency), order in zip(column["marks"], (1, 2, 4)):
                self.assertAlmostEqual(frequency, order * rpm / 60.0, delta=1e-9)
        # The baseline's: the shaft's alone, as it has no blades.
        for column in self.near_noise["columns"]:
            if column["row"].kind == "dwell":
                self.assertEqual([name for name, _ in column["marks"]], ["shaft"])

    def test_an_aborted_dwell_is_drawn_and_marked(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "aborted"), quiet_setup(
            tones_db=TONES_DB, flags={(1, "down", 2): "aborted"}))
        noise = analyze.analyze([made.folder]).experiments[0][1]["noise_map"]
        self.assertEqual([column["label"] for column in noise["columns"] if column["flagged"]], ["5500"])

    def test_a_dry_run_without_marks(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "dry"), quiet_setup(dry_run=True,
                                                                                            tones_db=TONES_DB))
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        noise = outcome["noise_map"]
        self.assertEqual(len(noise["columns"]), 11)
        self.assertTrue(all(column["marks"] == [] for column in noise["columns"]))
        point = outcome["loudest_point"]
        self.assertEqual(point["tones"], [])
        self.assertIn("a dry run: its speeds are simulated, so no tone is worked out", point["notes"])
        # The levels, the spectrum and the map are still there; the peaks too, without a shaft.
        self.assertEqual(list(point["spectra"]), ["bottom"])
        self.assertTrue(point["peaks"] and all(peak["shaft_ratio"] is None for peak in point["peaks"]))
        page = analyze.noise_map_markdown(experiment, noise, analyze.Charts())
        self.assertIn("A dry run: its speeds are simulated, so no tone is marked.", page)
        self.assertIn("Dry run: the bottom microphone", page)

    def test_a_missing_file_s_column_is_blank(self):
        folder = self.copy_of(self.made, "missing")
        os.remove(os.path.join(folder, "audio", "sweep1_up_02_bottom.wav"))
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        noise = outcome["noise_map"]
        levels = noise["levels"]["bottom"]
        labels = [column["label"] for column in noise["columns"]]
        self.assertEqual(labels[2], "4000")
        self.assertTrue(numpy.isnan(levels[:, 2]).all())
        self.assertFalse(numpy.isnan(numpy.delete(levels, 2, axis=1)).any())
        self.assertEqual((noise["missing"]["bottom"], noise["unread"]["bottom"]), (1, 0))
        page = analyze.noise_map_markdown(experiment, noise, analyze.Charts())
        self.assertIn("blank, in the chart's background: 1 without this microphone's file", page)

    def test_a_file_that_cannot_be_read_is_one_problem_and_its_column_blank(self):
        folder = self.copy_of(self.made, "unreadable")
        with open(os.path.join(folder, "audio", "sweep1_down_02_bottom.wav"), "wb") as file:
            file.write(b"no RIFF here" * 50)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        noise = outcome["noise_map"]
        labels = [column["label"] for column in noise["columns"]]
        self.assertTrue(numpy.isnan(noise["levels"]["bottom"][:, labels.index("5500")]).all())
        # Its microphone's later columns filled all the same.
        self.assertFalse(numpy.isnan(numpy.delete(noise["levels"]["bottom"], labels.index("5500"), axis=1)).any())
        self.assertEqual((noise["missing"]["bottom"], noise["unread"]["bottom"]), (0, 1))
        # Named once, by the levels' own reading, as before.
        named = [problem for problem in experiment.problems if "sweep1_down_02_bottom.wav" in problem]
        self.assertEqual(len(named), 1, experiment.problems)

    def test_the_map_s_bands(self):
        # 1/24 octave each, centred on 1000 × 2^(k/24) Hz, their edges half a band either side,
        # from the band holding 20 Hz to the one holding 20 kHz: 240 of them.
        centres, lowers, uppers = analyze.map_bands()
        self.assertEqual(len(centres), 240)
        self.assertTrue(lowers[0] <= 20.0 < uppers[0], (lowers[0], uppers[0]))
        self.assertTrue(lowers[-1] <= 20_000.0 < uppers[-1], (lowers[-1], uppers[-1]))
        self.assertAlmostEqual(centres[135], 1000.0, delta=1e-9)
        numpy.testing.assert_allclose(uppers / lowers, 2.0 ** (1.0 / 24.0), rtol=1e-12)
        numpy.testing.assert_allclose(centres, numpy.sqrt(lowers * uppers), rtol=1e-12)
        # Each band's upper edge the next one's lower, to the last bit.
        numpy.testing.assert_array_equal(uppers[:-1], lowers[1:])

    def test_each_band_the_greatest_of_the_spectrum_s(self):
        # Powers made up: each map band from 100 Hz up holds one or more of the spectrum's bands, and
        # is their greatest power, as a level less the offset; one below holds none, and is the band
        # holding its centre's; one above the spectrum's highest frequency is blank.
        band = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        centres, lowers, uppers = analyze.map_bands()
        for count in (3_000, 8_193):
            frequencies = numpy.arange(count) * band
            power = numpy.random.default_rng(5).uniform(1.0, 1e6, len(frequencies))
            spectrum = {"frequencies_hz": frequencies, "power": power, "band_hz": band}
            levels = analyze.band_levels(spectrum, 0.4)
            checked = {"greatest": 0, "holding": 0, "blank": 0}
            for number in range(len(centres)):
                inside = (frequencies >= lowers[number]) & (frequencies < uppers[number])
                if inside.sum() >= 1:
                    expected = 10.0 * math.log10(float(numpy.max(power[inside]))) + analyze.NOMINAL_DB - 0.4
                    self.assertAlmostEqual(levels[number], expected, delta=1e-9)
                    checked["greatest"] += 1
                elif centres[number] < frequencies[-1]:
                    holding = int(math.floor(centres[number] / band + 0.5))
                    expected = 10.0 * math.log10(float(power[holding])) + analyze.NOMINAL_DB - 0.4
                    self.assertAlmostEqual(levels[number], expected, delta=1e-9)
                    checked["holding"] += 1
                else:
                    self.assertTrue(math.isnan(levels[number]))
                    checked["blank"] += 1
            if count == 3_000:
                self.assertTrue(all(found > 10 for found in checked.values()), checked)
            else:
                # The whole grid of 48 kHz, to 24 kHz: no band blank, the top one, to 20.45 kHz, too.
                self.assertEqual(checked["blank"], 0)
                self.assertGreater(checked["greatest"], 200)
        # A tone keeps its level at every frequency, within the window's 1.42 dB: below 100 Hz in the
        # band holding it, above it the greatest of those in its 1/24 octave, where an energy mean
        # would read it 8 dB low at 1 kHz and 18 dB at 10 kHz.
        for frequency in (60.0, 1000.0, 10_000.0):
            tone = spectrum_of(numpy.round(sine_at(frequency, 70.0)))
            mapped = float(numpy.max(analyze.band_levels(tone, 0.0)))
            self.assertLess(abs(mapped - analyze.tone_level(tone["frequencies_hz"], tone["levels_db"], frequency)), 1e-9)
            self.assertLess(abs(mapped - 70.0), 1.5, frequency)

    def test_a_band_of_zeros_is_the_floor_of_one_scale_for_every_microphone(self):
        top = numpy.array([[40.0, -math.inf], [62.0, math.nan], [51.0, 47.0]])
        bottom = numpy.array([[35.5, 50.0], [41.0, 44.0], [36.0, 49.0]])
        noise = {"positions": ["top", "bottom"], "levels": {"top": top, "bottom": bottom}}
        boundaries = analyze.map_scale(noise)
        # From the quietest band of either, 35.5 dB, rounded down to a step, to the step above the
        # loudest, 62 dB; a band of zeros left out of the scale.
        self.assertEqual(boundaries.tolist(), [35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0])
        drawn = analyze.map_values(top, boundaries)
        self.assertEqual(drawn[0, 1], 35.0)
        self.assertTrue(math.isnan(drawn[1, 1]))
        self.assertEqual(drawn[1, 0], 62.0)
        # A loudest band exactly on a step: the scale runs to the step above, so that it falls inside.
        even = {"positions": ["top"], "levels": {"top": numpy.array([[42.0, 60.0]])}}
        self.assertEqual(analyze.map_scale(even).tolist(), [40.0, 45.0, 50.0, 55.0, 60.0, 65.0])
        # Nothing but zeros and blanks: a scale all the same.
        empty = {"positions": ["top"], "levels": {"top": numpy.array([[-math.inf, math.nan]])}}
        self.assertEqual(analyze.map_scale(empty).tolist(), [0.0, 5.0])
        # A microphone with nothing to scale, listed first, leaves the others' scale as theirs.
        blank_first = {"positions": ["top", "bottom"],
                       "levels": {"top": numpy.full((2, 2), numpy.nan), "bottom": numpy.array([[42.0, 50.0]])}}
        self.assertEqual(analyze.map_scale(blank_first).tolist(), [40.0, 45.0, 50.0, 55.0])
        # A later microphone louder and quieter than the first: the scale spans them all.
        wider = {"positions": ["top", "bottom"],
                 "levels": {"top": numpy.array([[40.0, 50.0]]), "bottom": numpy.array([[30.0, 70.0]])}}
        self.assertEqual(analyze.map_scale(wider).tolist()[0], 30.0)
        self.assertEqual(analyze.map_scale(wider).tolist()[-1], 75.0)

    def test_the_peaks_lie_from_20_hz_to_20_khz(self):
        # The loudest sines at 12 Hz and at 21 kHz, outside the charts' frequencies: never peaks.
        counts = sine_at(12.0, 90.0) + sine_at(21_000.0, 90.0, phase=1.0) + sine_at(500.0, 60.0, phase=2.0)
        spectrum = spectrum_of(numpy.round(counts))
        peaks = analyze.strongest_peaks(spectrum, [], None)
        self.assertTrue(peaks)
        self.assertLess(abs(peaks[0]["frequency_hz"] - 500.0), 2.0)
        self.assertTrue(all(20.0 <= peak["frequency_hz"] <= 20_000.0 for peak in peaks), peaks)
        self.assertTrue(all(peak["shaft_ratio"] is None for peak in peaks))

    def test_the_spectrum_s_line_at_the_chart_s_resolution(self):
        # Every band from 20 Hz to 20 kHz but a band of zeros; where more than two share one of 300
        # slivers of a decade, their least and their greatest, in frequency order.
        spectrum = self.point["spectra"]["bottom"]
        frequencies, levels = analyze.drawn_line(spectrum)
        keep = analyze.drawn_bands(spectrum)
        self.assertTrue(numpy.all(frequencies >= 20.0) and numpy.all(frequencies <= 20_000.0))
        self.assertTrue(numpy.all(numpy.diff(frequencies) > 0))
        self.assertGreater(len(frequencies), 600)
        self.assertLess(len(frequencies), int(numpy.sum(keep)) // 3)
        self.assertEqual(float(numpy.max(levels)), float(numpy.max(spectrum["levels_db"][keep])))
        self.assertEqual(float(numpy.min(levels)), float(numpy.min(spectrum["levels_db"][keep])))
        # Each point drawn is one of the spectrum's bands, at its own level, and no sliver holds more
        # than two of them.
        index = numpy.searchsorted(spectrum["frequencies_hz"], frequencies)
        numpy.testing.assert_array_equal(spectrum["frequencies_hz"][index], frequencies)
        numpy.testing.assert_array_equal(spectrum["levels_db"][index], levels)
        slivers = numpy.floor(numpy.log10(frequencies) * analyze.DRAWN_SLIVERS_PER_DECADE)
        _, counts = numpy.unique(slivers, return_counts=True)
        self.assertEqual(int(numpy.max(counts)), 2)

    def test_the_spectrum_chart_s_levels_from_100_db_below_its_loudest_band(self):
        # The fake's valleys lie some 140 dB down: the chart stops 100 dB below its loudest band,
        # with a margin, and runs a little above it.
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, self.point, analyze.SVG)
        bottom, top = figures[0].axes[0].get_ylim()
        drawn = list(self.point["spectra"].values()) + list(self.point["base_spectra"].values())
        loudest = max(float(numpy.max(analyze.drawn_line(spectrum)[1])) for spectrum in drawn)
        quietest = min(float(numpy.min(analyze.drawn_line(spectrum)[1])) for spectrum in drawn)
        self.assertLess(quietest, loudest - 100.0)
        self.assertTrue(loudest < top <= loudest + 5.0, (loudest, top))
        self.assertTrue(loudest - 103.0 <= bottom <= loudest - 100.0, (loudest, bottom))
        # A spectrum less deep than 100 dB: its quietest band in the chart, a margin above the edge.
        shallow = spectrum_of(numpy.round(coloured_noise(5.0, 0.0, 2000.0, 8) + sine_at(1000.0, 70.0)))
        point = dict(self.point, spectra={"bottom": shallow}, base_spectra={}, base=None, tones=[])
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, point, analyze.SVG)
        bottom, top = figures[0].axes[0].get_ylim()
        quietest = float(numpy.min(analyze.drawn_line(shallow)[1]))
        self.assertTrue(quietest - 5.0 <= bottom < quietest, (quietest, bottom))

    def test_the_spectrum_chart_s_lines_and_tones(self):
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, self.point, analyze.SVG)
        axes = figures[0].axes[0]
        self.assertEqual(axes.get_xscale(), "log")
        self.assertEqual(axes.get_xlim(), (20.0, 20_000.0))
        self.assertEqual([label.get_text() for label in axes.get_xticklabels()],
                         ["20", "50", "100", "200", "500", "1k", "2k", "5k", "10k", "20k"])
        # The bottom microphone's line in its series colour, the base's beneath in grey.
        colours = [line.get_color() for line in axes.lines]
        self.assertEqual(colours.count(analyze.SERIES[analyze.POSITIONS.index("bottom")]), 1)
        self.assertEqual(colours.count(analyze.MUTED_INK), 1)
        # Each tone named, at its own frequency.
        names = {text.get_text(): text.get_position()[0] for text in axes.texts}
        self.assertEqual(names, {tone["name"]: tone["frequency_hz"] for tone in self.point["tones"]})
        self.assertEqual([analyze.frequency_label(frequency) for frequency in (20, 500, 1000, 2000, 20_000)],
                         ["20", "500", "1k", "2k", "20k"])

    def test_a_tone_below_20_hz_is_in_the_table_alone(self):
        # A slow dwell's shaft, 18.3 Hz at 1,100 RPM, below the chart: neither its rule, which would
        # be clipped, nor its name, which would stand beside the level axis; the caption says why,
        # and the table lists it.
        tones = [dict(tone) for tone in self.point["tones"]]
        tones[0]["frequency_hz"] = 18.3
        point = dict(self.point, tones=tones)
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, point, analyze.SVG)
        axes = figures[0].axes[0]
        names = [text.get_text() for text in axes.texts]
        self.assertNotIn("shaft", names)
        self.assertIn("BPF", names)
        rules = [line for line in axes.lines if line.get_color() == analyze.SECONDARY_INK]
        self.assertTrue(rules)
        self.assertTrue(all(line.get_xdata()[0] >= 20.0 for line in rules))
        page = analyze.loudest_point_markdown(self.experiment, point, analyze.Charts())
        self.assertIn("as dashed rules; below 20 Hz, off the chart, in the table alone: shaft.", page)
        self.assertIn("\n| shaft | 18.3 | ", page)

    def test_the_section_s_words_are_literal(self):
        # A base's id or a note holding HTML's or Markdown's own characters reads as text, never as
        # markup: each a code span, nothing of it outside one.
        hostile = "b<script>&*x*"
        point = dict(self.point, base=dict(self.point["base"], experiment=hostile),
                     notes=[f"the base {hostile} has no settled dwell"])
        page = analyze.loudest_point_markdown(self.experiment, point, analyze.Charts())
        self.assertNotIn("<script>", outside_code_spans(page))
        self.assertNotIn("*x*", outside_code_spans(page))
        self.assertIn("\n- **Base:** `b<script>&*x*`'s `sweep 1", page)
        self.assertIn("\n* `the base b<script>&*x* has no settled dwell`", page)


class AcousticsOutputs(Temporary):
    """**The acoustics in the report folder**: report.md's two sections and their charts; analysis.json's
    `loudest_point` and `noise_map`; tones.csv and loudest_spectra.csv; no NaN and no infinity in
    any file, a recording of zeros among them; a run of its silences alone; and the files the
    analyzer wrote before, the same to the byte with the acoustics or without."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        # Three microphones and the tones; the base a baseline with its own tones, at the same points.
        setup = fake_experiment.Setup(tones_db=TONES_DB)
        cls.base = fake_experiment.make_experiment(cls.folder, dataclasses.replace(
            fake_experiment.baseline_setup(setup), tones_db=BASE_TONES_DB))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, _ = run_main([cls.made.folder, cls.base.folder, "--out", cls.out])
        with open(os.path.join(cls.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        cls.document = {entry["summary"]["experiment"]: entry for entry in document["experiments"]}

    def rows(self, name):
        with open(os.path.join(self.out, name), newline="", encoding="utf-8") as file:
            return list(csv.DictReader(file))

    def test_report_md_holds_both_sections(self):
        self.assertEqual(self.status, 0)
        report = report_of(self.out)
        made = section_of(report, f"## `{self.made.id}`")
        self.assertIn("\n### The loudest point\n", made)
        self.assertIn("\n### The noise across the run\n", made)
        # After the charts and the deltas, before the table of the dwells.
        self.assertLess(made.index("\n### Against the base\n"), made.index("\n### The loudest point\n"))
        self.assertLess(made.index("\n### The noise across the run\n"),
                        made.index("\n### The dwells and the silences\n"))
        self.assertIn("\n**The loudest point's spectrum.** ", made)
        for position in analyze.POSITIONS:
            self.assertIn(f"\n**The {position} microphone's noise across the run.** ", made)
        self.assertIn("| 2×BPF | ", made)
        self.assertIn("× shaft", made)
        self.assertIn("\n- **Base:** ", made)
        # The maps' images inside their files, each drawn pixelated at its own size.
        charts = chart_files(self.out)
        maps = [charts[link[len("charts/"):]] for link in image_links(made) if "_noise_map_" in link]
        self.assertEqual(len(maps), 3)
        for content in maps:
            self.assertEqual(content.count("data:image/png;base64"), 1)
            self.assertEqual(content.count("image-rendering:pixelated"), 1)
        # Every chart's ids its own within its file: a clip path that points to another id there
        # draws that one's shapes.
        for name, content in charts.items():
            identifiers = re.findall(r'id="([^"]+)"', content)
            self.assertEqual(len(identifiers), len(set(identifiers)), name)
        # The facts as the fake made them, each to its places.
        self.assertIn("\n- **Dwell:** `sweep 1, up leg, point 5 (7000 RPM)`, 7,000 RPM measured\n", made)
        self.assertIn("\n- **Loads:** thrust 24.5 g; electrical power 12.6 W; 12.1 W less the ESC's idle draw; 2.02 "
                      "g/W less idle\n", made)
        self.assertIn("\n- **Levels:** top 75.4 dB(A), 81.5 dB unweighted; plane 76.6 dB(A), 82.1 dB unweighted; "
                      "bottom 78.0 dB(A), 82.8 dB unweighted; the loudest at the bottom microphone\n", made)
        self.assertIn(f"\n- **Base:** `{self.base.id}`'s `sweep 1, up leg, point 5 (7000 RPM)`, 7,000 RPM "
                      "measured, +0.0 %", made)
        # The spectrum's caption names the base's dwell as the fact does, a code span too.
        self.assertIn(f" The base, `{self.base.id}`, at its `sweep 1, up leg, point 5 (7000 RPM)`, as thinner grey "
                      "lines beneath, each microphone's.", made)
        # The tones' table: each row as many cells as its header, the base's beside each microphone,
        # every column but the tone's name a column of numbers.
        header, alignments, rows = table_after(made, "### The loudest point")
        self.assertEqual(header[0], "Tone")
        self.assertEqual(len(header), 2 + 1 + 3 * 3)
        self.assertIn("bottom, Δ (dB)", header)
        self.assertEqual(alignments, ["---"] + ["---:"] * (len(header) - 1))
        self.assertEqual(len(rows), len(self.document[self.made.id]["loudest_point"]["tones"]))
        for row in rows:
            self.assertEqual(len(row), len(header), row)
        self.assertIn("at each microphone: the base's at the same order of its own measured speed, and the "
                      "difference, the experiment less the base.\n", made)
        # The map's paragraph: the marks of a run with tones, and its scale's ends.
        self.assertIn("On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured "
                      "speed", made)
        found = re.search(r"a colour every 5 dB from (-?\d+) dB, at or below its quietest band, to (-?\d+) dB", made)
        self.assertIsNotNone(found)
        boundaries = analyze.map_scale(analyze.analyze([self.made.folder]).experiments[0][1]["noise_map"])
        self.assertEqual((float(found.group(1)), float(found.group(2))), (boundaries[0], boundaries[-1]))

    def test_analysis_json_holds_the_loudest_point_and_the_map_s_shape(self):
        point = self.document[self.made.id]["loudest_point"]
        self.assertEqual(list(point), ["sweep", "attempt", "leg", "index", "target_rpm", "rpm", "thrust_g", "power_w",
                                       "power_less_idle_w", "grams_per_watt", "position", "levels", "tones", "peaks",
                                       "peaks_position", "base", "notes"])
        self.assertEqual((point["sweep"], point["attempt"], point["leg"], point["index"]), (1, 1, "up", 5))
        self.assertEqual(sorted(point["levels"]), sorted(analyze.POSITIONS))
        for levels in point["levels"].values():
            self.assertEqual(list(levels), ["a_weighted_db", "unweighted_db"])
            self.assertTrue(levels["a_weighted_db"] < levels["unweighted_db"])
        self.assertAlmostEqual(point["grams_per_watt"], point["thrust_g"] / point["power_less_idle_w"], delta=1e-12)
        for tone in point["tones"]:
            self.assertEqual(list(tone), ["name", "frequency_hz", "levels_db", "base_frequency_hz", "base_levels_db",
                                          "delta_db"])
            self.assertEqual(sorted(tone["levels_db"]), sorted(analyze.POSITIONS))
        for peak in point["peaks"]:
            self.assertEqual(list(peak), ["frequency_hz", "level_db", "shaft_ratio"])
        self.assertEqual(point["base"], {"experiment": self.base.id, "sweep": 1, "attempt": 1, "leg": "up", "index": 5,
                                         "rpm": point["base"]["rpm"]})
        self.assertEqual(self.document[self.made.id]["noise_map"], {"positions": list(analyze.POSITIONS), "windows": 11})

    def test_tones_csv(self):
        rows = self.rows("tones.csv")
        point = self.document[self.made.id]["loudest_point"]
        made = [row for row in rows if row["experiment"] == self.made.id]
        # A row per tone and microphone, each as analysis.json has it.
        self.assertEqual(len(made), len(point["tones"]) * 3)
        tones = {tone["name"]: tone for tone in point["tones"]}
        for row in made:
            tone = tones[row["tone"]]
            self.assertEqual(row["base"], self.base.id)
            self.assertEqual(float(row["frequency_hz"]), tone["frequency_hz"])
            self.assertEqual(float(row["level_db"]), tone["levels_db"][row["position"]])
            self.assertEqual(float(row["base_frequency_hz"]), tone["base_frequency_hz"])
            self.assertEqual(float(row["base_level_db"]), tone["base_levels_db"][row["position"]])
            self.assertEqual(float(row["delta_db"]), tone["delta_db"][row["position"]])
        # The base's own loudest point, a baseline's tones: no base of its own.
        base = [row for row in rows if row["experiment"] == self.base.id]
        self.assertTrue(base and all(row["base"] == "" and row["delta_db"] == "" for row in base))
        self.assertIn("2×shaft", {row["tone"] for row in base})

    def test_loudest_spectra_csv(self):
        rows = [row for row in self.rows("loudest_spectra.csv") if row["experiment"] == self.made.id]
        by_position = {}
        for row in rows:
            by_position.setdefault(row["position"], []).append(row)
        self.assertEqual(sorted(by_position), sorted(analyze.POSITIONS))
        band = 48_000 / 16_384
        for position, found in by_position.items():
            frequencies = [float(row["frequency_hz"]) for row in found]
            self.assertGreaterEqual(frequencies[0], 20.0)
            self.assertLess(frequencies[0] - band, 20.0)
            self.assertLessEqual(frequencies[-1], 20_000.0)
            self.assertEqual(len(found), int(20_000.0 // band) - int(20.0 // band))
            self.assertTrue(all(row["base_level_db"] != "" for row in found), position)

    def test_a_base_recorded_at_another_rate(self):
        # The base's matched dwell recorded at 44.1 kHz: its bands are not the experiment's, and its
        # levels are taken at the experiment's bands, its powers interpolated between its own; its
        # tones read at their levels all the same.
        base = self.copy_of(self.base, "base_at_44_1_khz")
        for position in analyze.POSITIONS:
            path = os.path.join(base, "audio", f"sweep1_up_05_{position}.wav")
            with open(path, "rb") as file:
                counts = analyze.read_wav(file.read()).counts(0)
            resampled = numpy.round(signal.resample_poly(counts, 147, 160)).astype(numpy.int64)
            values = resampled & 0xFFFFFF
            data = fake_experiment.wav_header(1, 44_100, 24, len(resampled)) + numpy.stack(
                [values & 0xFF, (values >> 8) & 0xFF, (values >> 16) & 0xFF], axis=1).astype(numpy.uint8).tobytes()
            with open(path, "wb") as file:
                file.write(data)
        out = os.path.join(self.folder, "base_at_44_1_khz_report")
        # Its files at another rate are a problem of the base's, exit status 1; the outputs are written.
        self.assertEqual(run_main([self.made.folder, base, "--out", out])[0], 1)
        with open(os.path.join(out, "loudest_spectra.csv"), newline="", encoding="utf-8") as file:
            rows = [row for row in csv.DictReader(file) if row["experiment"] == self.made.id]
        self.assertEqual(sorted(set(row["position"] for row in rows)), sorted(analyze.POSITIONS))
        self.assertTrue(rows and all(row["base_level_db"] != "" for row in rows))
        # At the base's BPF, 233.3 Hz: the base's tone, 71 dB less the offset, read at the
        # experiment's band nearest it, within the window's 1.42 dB and the interpolation's.
        bottom = [row for row in rows if row["position"] == "bottom"]
        nearest = min(bottom, key=lambda row: abs(float(row["frequency_hz"]) - 7000.0 * 2 / 60.0))
        self.assertLess(abs(float(nearest["base_level_db"]) - (BASE_TONES_DB["BPF"] + 0.3)), 3.0)

    def test_each_experiment_s_rows_whatever_comes_before_it(self):
        # A run of its silences alone first, with no loudest point, then the experiment with one:
        # the second's tones and spectra are written all the same.
        silences = fake_experiment.make_experiment(os.path.join(self.folder, "silences_first"), fake_experiment.Setup(
            name="s01", sweeps=0, tones_db=TONES_DB))
        out = os.path.join(self.folder, "silences_first_report")
        self.assertEqual(run_main([silences.folder, self.made.folder, "--out", out])[0], 0)
        for name in ("tones.csv", "loudest_spectra.csv"):
            with open(os.path.join(out, name), newline="", encoding="utf-8") as file:
                rows = list(csv.DictReader(file))
            self.assertTrue(rows and all(row["experiment"] == self.made.id for row in rows), name)
        # The top microphone without its file at the loudest dwell: the plane's and the bottom's rows
        # all the same.
        folder = self.copy_of(self.made, "top_unrecorded")
        os.remove(os.path.join(folder, "audio", "sweep1_up_05_top.wav"))
        out = os.path.join(self.folder, "top_unrecorded_report")
        # The file missing is a problem, exit status 1; the outputs are written.
        self.assertEqual(run_main([folder, "--out", out])[0], 1)
        with open(os.path.join(out, "loudest_spectra.csv"), newline="", encoding="utf-8") as file:
            positions = sorted(set(row["position"] for row in csv.DictReader(file)))
        self.assertEqual(positions, ["bottom", "plane"])

    def test_no_nan_or_infinity_in_any_output(self):
        # A copy whose loudest dwell's top file holds only zeros, a spectrum all of zero bands.
        folder = self.copy_of(self.made, "zeros")
        path = os.path.join(folder, "audio", "sweep1_up_05_top.wav")
        frames = (os.path.getsize(path) - 512) // 3
        fake_experiment.write_audio(path, numpy.zeros(frames, dtype=numpy.int64))
        out = os.path.join(self.folder, "zeros_report")
        run_main([folder, self.base.folder, "--out", out])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            text = file.read()
        # JSON's NaN and Infinity are no JSON: a parse that refuses them reads the whole file.
        def refuse(word):
            raise ValueError(word)
        document = json.loads(text, parse_constant=refuse)
        point = [entry for entry in document["experiments"] if entry["summary"]["experiment"] == self.made.id][0]
        point = point["loudest_point"]
        # The file of zeros has no level of its own, and no tone: each a null.
        self.assertIsNone(point["levels"]["top"]["unweighted_db"])
        self.assertTrue(point["tones"])
        for tone in point["tones"]:
            self.assertEqual((tone["levels_db"]["top"], tone["delta_db"]["top"]), (None, None))
        for name in sorted(os.listdir(out)):
            if name.endswith(".csv"):
                numbers, bad = finite_cells(os.path.join(out, name))
                self.assertEqual(bad, [], name)
        self.assertIsNone(re.search(r"\b(nan|NaN|inf|Infinity)\b", report_of(out)))
        with open(os.path.join(out, "loudest_spectra.csv"), newline="", encoding="utf-8") as file:
            top = [row for row in csv.DictReader(file) if row["experiment"] == self.made.id and row["position"] == "top"]
        # The zeros' bands are empty cells, never minus infinity.
        self.assertTrue(top and all(row["level_db"] == "" for row in top))

    def test_the_peaks_of_the_loudest_microphone_with_a_spectrum(self):
        # The bottom microphone, the loudest, without its file at the loudest dwell: its level is
        # points.csv's, it has no spectrum, and the peaks are the plane's, the loudest that has one.
        folder = self.copy_of(self.made, "loudest_unrecorded")
        os.remove(os.path.join(folder, "audio", "sweep1_up_05_bottom.wav"))
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        point = outcome["loudest_point"]
        self.assertEqual((point["position"], point["peaks_position"]), ("bottom", "plane"))
        self.assertEqual(sorted(point["spectra"]), ["plane", "top"])
        self.assertIn("the bottom microphone has no file at this dwell: no spectrum there", point["notes"])
        self.assertIn("the bottom microphone, the loudest, has no spectrum: the peaks are the plane microphone's",
                      point["notes"])
        # The top and the plane microphones equally loud there: the first in points.csv's order.
        row = point["row"]
        row.recomputed["sound_top_dba"] = row.recomputed["sound_plane_dba"] = 70.0
        point = analyze.loudest_point(experiment)
        self.assertEqual((point["position"], point["peaks_position"]), ("bottom", "top"))

    def test_a_file_the_analyzer_cannot_read_at_the_loudest_dwell(self):
        # The top microphone's file there not a WAV file: no spectrum of its own, said, and the other
        # microphones' spectra all the same.
        folder = self.copy_of(self.made, "loudest_unreadable")
        with open(os.path.join(folder, "audio", "sweep1_up_05_top.wav"), "wb") as file:
            file.write(b"no RIFF here" * 50)
        point = analyze.analyze([folder]).experiments[0][1]["loudest_point"]
        self.assertEqual(sorted(point["spectra"]), ["bottom", "plane"])
        self.assertIn("the top microphone's file could not be read: no spectrum there", point["notes"])

    def test_a_file_too_short_for_a_spectrum_is_said_apart(self):
        # The top microphone's files: a header alone at the loudest dwell, as from a microphone that
        # delivered nothing; 10 samples at 3,000 RPM; and no WAV file at 4,000. The two short ones
        # are no problem of the files, and the map's caption counts them apart from the unread one,
        # which is among the problems.
        folder = self.copy_of(self.made, "short")
        audio = os.path.join(folder, "audio")
        fake_experiment.write_audio(os.path.join(audio, "sweep1_up_05_top.wav"), numpy.zeros(0, dtype=numpy.int64))
        fake_experiment.write_audio(os.path.join(audio, "sweep1_up_01_top.wav"), numpy.arange(10) * 1000)
        with open(os.path.join(audio, "sweep1_up_02_top.wav"), "wb") as file:
            file.write(b"no RIFF here" * 50)
        experiment, outcome = analyze.analyze([folder]).experiments[0]
        point = outcome["loudest_point"]
        self.assertEqual((point["index"], sorted(point["spectra"])), (5, ["bottom", "plane"]))
        self.assertIn("the top microphone's file holds too few samples for a spectrum, fewer than 16", point["notes"])
        noise = outcome["noise_map"]
        self.assertEqual((noise["missing"]["top"], noise["unread"]["top"], noise["short"]["top"]), (0, 1, 2))
        labels = [column["label"] for column in noise["columns"]]
        for label in ("3000", "4000", "7000"):
            self.assertTrue(numpy.isnan(noise["levels"]["top"][:, labels.index(label)]).all(), label)
        named = [problem for problem in experiment.problems if "_top.wav" in problem]
        self.assertEqual(len(named), 1, experiment.problems)
        page = analyze.noise_map_markdown(experiment, noise, analyze.Charts())
        self.assertIn("11 windows; blank, in the chart's background: 1 whose file could not be read, among the "
                      "problems, 2 too short for a spectrum, fewer than 16 samples.", page)
        # A microphone whose every file is too short is mapped all the same, its columns blank.
        for name in os.listdir(audio):
            if name.endswith("_plane.wav"):
                fake_experiment.write_audio(os.path.join(audio, name), numpy.zeros(0, dtype=numpy.int64))
        noise = analyze.analyze([folder]).experiments[0][1]["noise_map"]
        self.assertIn("plane", noise["positions"])
        self.assertTrue(numpy.isnan(noise["levels"]["plane"]).all())

    def test_the_baseline_s_own_loudest_point(self):
        # A baseline has no propeller: the shaft's orders alone, which is said; and no base of its own
        # among the inputs, so nothing to set it against.
        point = self.document[self.base.id]["loudest_point"]
        self.assertIn("a baseline has no propeller: the shaft's orders alone, no blade-passing tone", point["notes"])
        self.assertEqual([tone["name"] for tone in point["tones"]][:2], ["shaft", "2×shaft"])
        base = section_of(report_of(self.out), f"## `{self.base.id}`")
        self.assertIn("its loads, its levels, its spectra and its tones.\n", base)
        self.assertNotIn("set against the base", base)
        # Said after the facts, under a paragraph of its own: a viewer draws the notes' marks as the
        # facts', and would show the note as a fact without a name.
        self.assertRegex(base, r"\n- \*\*Levels:\*\* [^\n]+\n\n\*\*Notes:\*\*\n\n\* `a baseline has no propeller: the "
                               r"shaft's orders alone, no blade-passing tone`\n")

    def test_the_spectrum_chart_draws_each_microphone_s_line_and_each_base_s(self):
        by_id = {experiment.id: outcome for experiment, outcome in
                 analyze.analyze([self.made.folder, self.base.folder]).experiments}
        point = by_id[self.made.id]["loudest_point"]
        self.assertEqual(point["base"]["experiment"], self.base.id)
        series = [analyze.SERIES[analyze.POSITIONS.index(position)] for position in analyze.POSITIONS]
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, point, 1)
        colours = [line.get_color() for line in figures[0].axes[0].lines]
        self.assertEqual([colours.count(colour) for colour in series], [1, 1, 1])
        self.assertEqual(colours.count(analyze.MUTED_INK), 3)
        # The top microphone without a spectrum, here or at the base: the others' lines all the same.
        without_top = dict(point, spectra={position: spectrum for position, spectrum in point["spectra"].items()
                                           if position != "top"},
                           base_spectra={position: spectrum for position, spectrum in point["base_spectra"].items()
                                         if position != "top"})
        figures, _ = kept_figures(self, analyze.loudest_spectrum_chart, without_top, 2)
        colours = [line.get_color() for line in figures[0].axes[0].lines]
        self.assertEqual([colours.count(colour) for colour in series], [0, 1, 1])
        self.assertEqual(colours.count(analyze.MUTED_INK), 2)

    def test_a_defect_in_the_acoustics_is_a_problem_and_leaves_that_part_out(self):
        # The loudest point, then the map, made to fail: each a problem of the experiment, the other
        # part and the rest of the report there all the same.
        for name, words, heading in (("loudest_point", "the analyzer failed on the loudest point",
                                      "\n### The loudest point\n"),
                                     ("noise_map", "the analyzer failed on the noise across the run",
                                      "\n### The noise across the run\n")):
            with mock.patch.object(analyze, name, side_effect=RuntimeError("a defect")):
                analysis = analyze.analyze([self.made.folder])
            experiment, outcome = analysis.experiments[0]
            self.assertTrue(any(problem.startswith(words) and "a defect" in problem for problem in experiment.problems),
                            experiment.problems)
            self.assertNotIn(name, outcome)
            out = os.path.join(self.folder, f"defect_{name}")
            analyze.write_outputs(analysis, out)
            report = report_of(out)
            self.assertNotIn(heading, report)
            other = "\n### The noise across the run\n" if name == "loudest_point" else "\n### The loudest point\n"
            self.assertIn(other, report)

    def test_a_run_of_its_silences_alone(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "silences"), fake_experiment.Setup(
            sweeps=0, tones_db=TONES_DB))
        out = os.path.join(self.folder, "silences_report")
        status, _ = run_main([made.folder, "--out", out])
        self.assertEqual(status, 0)
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            entry = json.load(file)["experiments"][0]
        self.assertIsNone(entry["loudest_point"])
        self.assertEqual(entry["noise_map"], {"positions": list(analyze.POSITIONS), "windows": 2})
        report = report_of(out)
        self.assertIn("\n**No loudest point:** points.csv has no dwell, as a run of its silences alone has none.\n",
                      report)
        self.assertIn("\n### The noise across the run\n", report)
        # Its three maps, each a file of its own holding its image; the board's health's chart beside them.
        charts = chart_files(out)
        self.assertEqual([link for link in image_links(report)], [f"charts/{name}" for name in charts])
        maps = [content for name, content in charts.items() if not name.endswith("_board_health.svg")]
        self.assertEqual(len(charts) - len(maps), 1)
        self.assertEqual([content.count("data:image/png;base64") for content in maps], [1, 1, 1])
        for name, header in (("tones.csv", 9), ("loudest_spectra.csv", 5)):
            with open(os.path.join(out, name), newline="", encoding="utf-8") as file:
                rows = list(csv.reader(file))
            self.assertEqual((len(rows), len(rows[0])), (1, header), name)

    def test_a_run_of_its_silence_alone_without_the_silence_after(self):
        # While the firmware's real runs are off, a run that is not a dry run records its silence
        # and ends: one window, a map of one column, and its caption in the singular.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "silence"), fake_experiment.Setup(
            sweeps=0, closing_silence=False, tones_db=TONES_DB))
        out = os.path.join(self.folder, "silence_report")
        status, _ = run_main([made.folder, "--out", out])
        self.assertEqual(status, 0)
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            entry = json.load(file)["experiments"][0]
        self.assertIsNone(entry["loudest_point"])
        self.assertEqual(entry["noise_map"], {"positions": list(analyze.POSITIONS), "windows": 1})
        report = report_of(out)
        self.assertEqual(report.count(" noise across the run.** 1 window.\n"), 3)
        self.assertNotIn("** 1 windows", report)

    def test_the_files_written_before_are_the_same_with_the_acoustics_or_without(self):
        # A shape without the tones, with its base: the analyzer's earlier five tables, written once
        # as it runs and once with the acoustics left out, are the same to the byte.
        setup = quiet_setup()
        base = fake_experiment.make_experiment(os.path.join(self.folder, "plain"), fake_experiment.baseline_setup(setup))
        made = fake_experiment.make_experiment(os.path.join(self.folder, "plain"), dataclasses.replace(setup,
                                                                                                    base=base.id))
        with_acoustics = os.path.join(self.folder, "with_acoustics")
        analyze.write_outputs(analyze.analyze([made.folder, base.folder]), with_acoustics)

        def nothing_mapped(experiment):
            return {"columns": [], "positions": [], "levels": {}, "missing": {}, "unread": {}, "short": {},
                    "offsets_known": True, "offsets_from": ""}

        without_acoustics = os.path.join(self.folder, "without_acoustics")
        with mock.patch.object(analyze, "loudest_point", lambda experiment, base_experiment=None: None), \
                mock.patch.object(analyze, "noise_map", nothing_mapped):
            analyze.write_outputs(analyze.analyze([made.folder, base.folder]), without_acoustics)
        for name in ("points.csv", "deltas.csv", "experiments.csv", "check.csv", "recordings.csv"):
            with open(os.path.join(with_acoustics, name), "rb") as first, open(os.path.join(without_acoustics, name),
                                                                               "rb") as second:
                self.assertEqual(first.read(), second.read(), name)

    def test_every_chart_text_in_the_system_s_sans_serif(self):
        # Every text of every chart -- against the speed, the loudest point's spectra, the noise
        # maps and their legends -- in the system's sans-serif, whichever matplotlib drew it: from
        # 3.10 it names the family in `font-family`, from 3.6 to 3.9 in the `font` shorthand, where a
        # family left as matplotlib wrote it would be drawn in a viewer's default font.
        styles = []
        for content in chart_files(self.out).values():
            styles += re.findall(r'<text\b[^>]*\bstyle="([^"]*)"', content)
        self.assertGreater(len(styles), 100)
        for style in styles:
            self.assertIn("system-ui, -apple-system, 'Segoe UI', sans-serif", style)
            self.assertNotIn("DejaVu", style)


class AcousticsCharts(Temporary):
    """**The noise map as drawn**, each figure kept and read: its image one pixel a window and band,
    the lowest frequency at the bottom; its frequency axis from 20 Hz to 20 kHz; its marks at each
    dwell's tones; × over a flagged dwell; its rules, never wider than a quarter of a column; every
    column labelled up to 40, then every n-th, each silence "room"; each sweep's name, a retry's on a
    second tier; one colour scale for every microphone, its legend's steps and its label."""

    def map_figure(self, noise, position="bottom"):
        """The one figure noise_map_chart draws of `position`, kept open."""
        figures, _ = kept_figures(self, analyze.noise_map_chart, noise, position, analyze.map_scale(noise), analyze.SVG)
        self.assertEqual(len(figures), 1)
        return figures[0]

    def test_the_image_and_the_frequency_axis(self):
        columns = run_columns(2, 5, 4)
        levels = random_levels(columns, 20.0, 80.0, 1)
        levels[:, 3] = numpy.nan
        noise = drawn_noise(columns, {"bottom": levels})
        axes = self.map_figure(noise).axes[0]
        image = axes.images[0]
        _, lowers, uppers = analyze.map_bands()
        # The lowest band at the bottom, the image's rows from the first band's lower edge to the last
        # one's upper, its columns one a window; the axis from 20 Hz to 20 kHz, ticked in Hz.
        self.assertEqual(image.origin, "lower")
        self.assertEqual(tuple(image.get_extent()), (0, len(columns), math.log10(lowers[0]), math.log10(uppers[-1])))
        self.assertEqual(axes.get_xlim(), (0.0, float(len(columns))))
        self.assertEqual(axes.get_ylim(), (math.log10(20.0), math.log10(20_000.0)))
        self.assertEqual([label.get_text() for label in axes.get_yticklabels()],
                         ["20", "50", "100", "200", "500", "1k", "2k", "5k", "10k", "20k"])
        # A blank column masked, the chart's background showing through.
        drawn = image.get_array()
        self.assertTrue(numpy.ma.getmaskarray(drawn)[:, 3].all())
        self.assertFalse(numpy.ma.getmaskarray(drawn)[:, 4].any())
        # A colour every 5 dB of the scale, and its boundaries.
        boundaries = analyze.map_scale(noise)
        self.assertEqual(image.cmap.N, len(boundaries) - 1)
        numpy.testing.assert_array_equal(image.norm.boundaries, boundaries)
        # The legend: a 2.93 Hz band's level, the loudest in each 1/24 octave.
        self.assertEqual(image.colorbar.ax.get_ylabel(), "Loudest 2.93 Hz band (dB SPL)")
        # No line at the left edge, where it would hide the silence's column.
        self.assertFalse(axes.spines["left"].get_visible())

    def test_the_marks_the_flags_and_the_rules(self):
        columns = run_columns(2, 5, 4)
        for number, column in enumerate(columns):
            if column["row"].kind == "dwell":
                column["marks"] = [("shaft", 50.0 + number), ("BPF", 100.0 + 2 * number), ("2×BPF", 200.0 + 4 * number)]
        columns[3]["flagged"] = True
        columns[12]["flagged"] = True
        axes = self.map_figure(drawn_noise(columns, {"bottom": random_levels(columns, 20.0, 80.0, 2)})).axes[0]
        # The marks: one line, each mark across the middle of its column at log10 of its frequency.
        marks = [line for line in axes.lines if line.get_color() == analyze.MARK_INK]
        self.assertEqual(len(marks), 1)
        heights = numpy.asarray(marks[0].get_ydata(), dtype=float)
        across = numpy.asarray(marks[0].get_xdata(), dtype=float)
        expected_heights = []
        expected_across = []
        for number, column in enumerate(columns):
            for _, frequency in column["marks"]:
                expected_heights += [math.log10(frequency)] * 2
                expected_across += [number + 0.2, number + 0.8]
        numpy.testing.assert_allclose(heights[numpy.isfinite(heights)], expected_heights)
        numpy.testing.assert_allclose(across[numpy.isfinite(across)], expected_across)
        # One × over each flagged column.
        crosses = [line for line in axes.lines if line.get_marker() == "x"]
        self.assertEqual(len(crosses), 1)
        self.assertEqual(list(crosses[0].get_xdata()), [3.5, 12.5])
        # One rule at each boundary, a sweep's wider than a leg's.
        rules = [line for line in axes.lines if line.get_color() == analyze.SURFACE]
        expected, _ = analyze.map_rules(columns)
        self.assertEqual([(line.get_xdata()[0], line.get_linewidth()) for line in rules],
                         [(number, 1.6 if kind == "sweep" else 0.7) for number, kind in expected])

    def test_the_rules_hide_no_column(self):
        # Ten sweeps of 60 points a leg, the board's most: 1,192 columns, each about a third of a
        # point. A rule at most a quarter of a column wide, so that the silences and each sweep's top
        # dwell, beside the rules, still show.
        columns = run_columns(10, 60, 59)
        self.assertEqual(len(columns), 1192)
        axes = self.map_figure(drawn_noise(columns, {"bottom": random_levels(columns, 20.0, 80.0, 3)})).axes[0]
        column_points = axes.get_position().width * 7.2 * 72 / len(columns)
        rules = [line for line in axes.lines if line.get_color() == analyze.SURFACE]
        self.assertEqual(len(rules), len(analyze.map_rules(columns)[0]))
        for line in rules:
            # A third: the colour bar takes its share of the width after the rules are drawn.
            self.assertLess(line.get_linewidth(), column_points / 3.0)

    def test_the_labels_every_column_up_to_40_then_every_n_th_and_the_silences(self):
        for sweeps, up, down in ((1, 5, 4), (2, 12, 11), (9, 10, 9)):
            columns = run_columns(sweeps, up, down)
            axes = self.map_figure(drawn_noise(columns, {"bottom": random_levels(columns, 20.0, 80.0, 4)})).axes[0]
            ticks = [tick - 0.5 for tick in axes.get_xticks()]
            labels = [label.get_text() for label in axes.get_xticklabels()]
            self.assertEqual(ticks, analyze.map_labelled(columns))
            self.assertEqual(labels, [columns[int(number)]["label"] for number in ticks])
            self.assertEqual((labels[0], labels[-1]), ("room", "room"))
            if len(columns) <= 40:
                self.assertEqual(ticks, list(range(len(columns))))

    def test_one_colour_scale_for_every_microphone_and_its_legend(self):
        # The top microphone quiet, the bottom loud: one scale over both, 10 to 95 dB; its legend
        # every 10 dB, as every 5 would be more than a dozen labels.
        columns = run_columns(1, 5, 4)
        noise = drawn_noise(columns, {"top": random_levels(columns, 10.5, 50.0, 5),
                                      "bottom": random_levels(columns, 40.0, 94.5, 6)})
        figures, page = kept_figures(self, analyze.noise_map_markdown, SimpleNamespace(dry_run=False, id="x"), noise,
                                     analyze.Charts())
        self.assertEqual(len(figures), 2)
        boundaries = analyze.map_scale(noise)
        self.assertEqual((boundaries[0], boundaries[-1]), (10.0, 95.0))
        for figure in figures:
            image = figure.axes[0].images[0]
            numpy.testing.assert_array_equal(image.norm.boundaries, boundaries)
            self.assertEqual(image.colorbar.get_ticks().tolist(), [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0])
        self.assertIn("a colour every 5 dB from 10 dB, at or below its quietest band, to 95 dB, above its loudest", page)
        # A narrow scale: every 5 dB labelled.
        narrow = drawn_noise(columns, {"bottom": random_levels(columns, 41.0, 64.0, 7)})
        image = self.map_figure(narrow).axes[0].images[0]
        self.assertEqual(image.colorbar.get_ticks().tolist(), [40.0, 45.0, 50.0, 55.0, 60.0, 65.0])

    def test_each_sweep_named_a_retry_on_a_second_tier(self):
        # A reset after four windows and Retry by id: sweep 1's first attempt holds two columns, too
        # few for its name, so the retry's goes on a second tier; in the chart's own SVG too.
        made = fake_experiment.make_reset_experiment(os.path.join(self.folder, "reset"),
                                                     quiet_setup(sweeps=2, tones_db=TONES_DB), 4, 30_000_000)
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        noise = outcome["noise_map"]
        self.assertEqual(len(noise["columns"]), 22)
        axes = self.map_figure(noise).axes[0]
        heights = {text.get_text(): text.get_position()[1] for text in axes.texts}
        self.assertEqual(sorted(heights), ["sweep 1", "sweep 1, attempt 2", "sweep 2"])
        self.assertAlmostEqual(heights["sweep 1"], 1.06, delta=1e-12)
        self.assertAlmostEqual(heights["sweep 1, attempt 2"], 1.13, delta=1e-12)
        self.assertAlmostEqual(heights["sweep 2"], 1.06, delta=1e-12)
        charts = analyze.Charts()
        analyze.noise_map_markdown(experiment, noise, charts)
        self.assertTrue(any(">sweep 1, attempt 2<" in content for _, content in charts.files))


# --- the bands, the points and the comparisons (doc/analysis.md, "Acoustics" and "Comparisons and verdicts") ---

#: **How close the A-weighted bands, summed by energy, come to a recording's own A-weighted level**:
#: measured on 456 recordings of seven fake shapes, 0.033 dB at worst, +0.0006 dB on average. Welch's
#: method averages 28 Hann windows, which leave a 5 s recording's last 2,432 samples out and weigh the
#: rest unevenly, so the sparse "noise"'s sines a few hertz apart beat a little within them; and a
#: tone's leakage into the bins beside it is weighted at their frequencies, not at its own: each a few
#: hundredths of a dB. A band read as Welch's spectrum, not ÷ 1.5 bins, would be 1.76 dB high, and
#: bands left unweighted tens of dB.
BAND_SUM_TOLERANCE_DB = 0.05


def band_spectrum(counts, rate_hz=48_000, offset_db=0.0):
    """**A test's own signal as the acoustics take a file** ([`analyze.file_spectrum`]'s shape, its rate
    among it), its windows as long in time as 16,384 samples at 48 kHz."""
    segment = max(16, round(analyze.DWELL_SPECTRUM_SEGMENT * rate_hz / 48_000))
    frequencies, power = analyze.welch_power(numpy.asarray(counts, dtype=float), rate_hz, segment)
    return {"frequencies_hz": frequencies, "power": power, "levels_db": analyze.spectrum_levels(power, offset_db),
            "band_hz": float(frequencies[1] - frequencies[0]), "offset_db": offset_db, "rate_hz": rate_hz}


def energy_sum_db(levels):
    """Levels in dB summed by energy: 10 lg of the sum of 10^(L/10)."""
    return 10.0 * math.log10(sum(10.0 ** (level / 10.0) for level in levels))


def wav_bytes(counts, rate_hz):
    """**A 24-bit mono WAV file's bytes** with the board's header, at any rate."""
    values = numpy.asarray(counts, dtype=numpy.int64) & 0xFFFFFF
    return fake_experiment.wav_header(1, rate_hz, 24, len(counts)) + numpy.stack(
        [values & 0xFF, (values >> 8) & 0xFF, (values >> 16) & 0xFF], axis=1).astype(numpy.uint8).tobytes()


class Bands(unittest.TestCase):
    """**The one-third-octave bands and the level above 18 kHz** (analysis.md, "Acoustics"): base
    ten's bands; a band's power its bins' density × the bin width, a bin on an edge shared, so that a
    sine falls in its band at its level and noise reads its density; no value above the Nyquist
    frequency, and none where there is no power; the level above 18 kHz unweighted, to the Nyquist
    frequency of the file's own rate."""

    def test_the_edges_are_base_ten_s(self):
        mids, edges = analyze.third_octave_bands()
        self.assertEqual((len(mids), len(edges), len(analyze.THIRD_OCTAVE_NOMINAL)), (31, 32, 31))
        # 1000 × 10^(x/10) for x from -17 to 13, 1 kHz the eighteenth; each edge the mid frequency ×
        # 10^(±1/20), base ten's, never base two's 2^(±1/6), 0.04 % apart; each band's upper edge the
        # next one's lower, to the last bit.
        self.assertEqual(mids[17], 1000.0)
        for number, mid in enumerate(mids.tolist()):
            self.assertAlmostEqual(mid, 1000.0 * 10.0 ** ((number - 17) / 10.0), delta=mid * 1e-12)
            self.assertAlmostEqual(edges[number], mid * 10.0 ** (-1.0 / 20.0), delta=mid * 1e-12)
            self.assertAlmostEqual(edges[number + 1], mid * 10.0 ** (1.0 / 20.0), delta=mid * 1e-12)
            # Each nominal frequency, which names a column, within 2 % of its exact one.
            self.assertLess(abs(float(analyze.THIRD_OCTAVE_NOMINAL[number]) / mid - 1.0), 0.02, number)
        self.assertEqual((round(edges[0], 4), round(edges[-1], 2)), (17.7828, 22387.21))
        self.assertEqual(analyze.band_columns()[:3] + analyze.band_columns()[-2:],
                         ["z_20", "z_25", "z_31.5", "a_16000", "a_20000"])
        # The bands narrower than three of the spectrum's 2.93 Hz bands, which the captions name.
        self.assertEqual(analyze.rough_bands(48_000 / 16_384), ["20", "25", "31.5"])

    def test_a_sine_falls_in_its_band_within_0_2_db(self):
        # A 70 dB sine at a band's mid frequency, and three and a half bins inside either edge: its
        # band reads 70 dB within 0.2 dB, its neighbours tens of dB below. Read as Welch's spectrum
        # scales it, its power ÷ 1.5 bins left out, it would read 1.76 dB high.
        mids, edges = analyze.third_octave_bands()
        bin_hz = 48_000 / analyze.DWELL_SPECTRUM_SEGMENT
        for band in (10, 17, 25):
            for frequency in (mids[band], edges[band] + 3.5 * bin_hz, edges[band + 1] - 3.5 * bin_hz):
                unweighted, _, _ = analyze.window_bands(band_spectrum(sine_at(frequency, 70.0)))
                self.assertLess(abs(unweighted[band] - 70.0), 0.2, frequency)
                self.assertLess(max(unweighted[band - 1], unweighted[band + 1]), 50.0, frequency)
        # On an edge, its bins shared between the two bands, which add up, by energy, to it.
        for band in (12, 20):
            unweighted, _, _ = analyze.window_bands(band_spectrum(sine_at(edges[band], 70.0)))
            self.assertLess(max(unweighted[band - 1], unweighted[band]), 68.0)
            self.assertLess(abs(energy_sum_db([unweighted[band - 1], unweighted[band]]) - 70.0), 0.2)

    def test_noise_of_a_known_density_reads_its_band_levels(self):
        # White noise of 2,000 counts RMS from 0 to 24 kHz, its density its mean square ÷ 24,000 Hz:
        # each band from 1 kHz reads that density × its width within 0.3 dB, and the bands from 200 Hz
        # on average within 0.1 dB, as Welch's 28 windows leave each band a little scatter, the more
        # the narrower it is. The spectrum's scaling would read noise 1.76 dB high.
        _, edges = analyze.third_octave_bands()
        for seed in (91, 92, 93):
            noise = coloured_noise(5.0, 0.0, 2000.0, seed)
            unweighted, _, _ = analyze.window_bands(band_spectrum(noise))
            density = float(numpy.mean(noise ** 2)) / 24_000.0
            deviations = []
            for band in range(10, 31):
                expected = 10.0 * math.log10(density * (edges[band + 1] - edges[band])) + analyze.NOMINAL_DB
                deviations.append(unweighted[band] - expected)
                if band >= 17:
                    self.assertLess(abs(unweighted[band] - expected), 0.3, (seed, band))
            self.assertLess(abs(sum(deviations) / len(deviations)), 0.1, seed)

    def test_the_a_weighted_bands_weigh_each_bin_by_the_board_s_filter(self):
        # A 70 dB sine at 100 Hz, 1 kHz, 10 kHz and 20 kHz: its A-weighted band reads 70 dB less the
        # board's weighting at its frequency, the unweighted one 70 dB. At 20 kHz the board's filter
        # and IEC 61672-1's curve stand 0.75 dB apart, -8.60 against -9.35 dB: the band is the board's.
        sections, gain = analyze.board_a_weighting()
        for frequency in (100.0, 1000.0, 10_000.0, 20_000.0):
            _, response = signal.sosfreqz(sections, worN=[frequency], fs=48_000)
            weighting_db = 20.0 * math.log10(abs(response[0]) * gain)
            unweighted, weighted, _ = analyze.window_bands(band_spectrum(sine_at(frequency, 70.0)))
            band = int(numpy.argmax(unweighted))
            self.assertLess(abs(weighted[band] - (70.0 + weighting_db)), 0.05, frequency)
        self.assertLess(weighting_db, -8.0)
        # A file at 44.1 kHz, weighted by IEC 61672-1's filter for that rate, its dB(A)'s: its 20 kHz
        # band reaches past 22.05 kHz and has no value, so the loudest band is the one with a value.
        sections, gain = analyze.other_rate_a_weighting(44_100)
        for frequency in (100.0, 16_000.0):
            _, response = signal.sosfreqz(sections, worN=[frequency], fs=44_100)
            weighting_db = 20.0 * math.log10(abs(response[0]) * gain)
            unweighted, weighted, _ = analyze.window_bands(band_spectrum(sine_at(frequency, 70.0, rate_hz=44_100),
                                                                         44_100))
            band = int(numpy.nanargmax(unweighted))
            self.assertLess(abs(weighted[band] - (70.0 + weighting_db)), 0.05, frequency)

    def test_a_file_of_one_value_has_no_level(self):
        # A microphone stuck at one count, or at -1 as a data line held high leaves it, or at full
        # scale: no level, weighted or not, as the board calls it not live, never the A-weighting's
        # rounding read as -230 to -380 dB.
        for value in (1234, -1, 2 ** 23 - 1, 0):
            levels = analyze.sound_levels(numpy.full(240_000, value, dtype=numpy.int64))
            self.assertEqual((levels["a_weighted_db"], levels["unweighted_db"]), (None, None), value)
        # One count apart anywhere, and the file has its levels.
        counts = numpy.full(240_000, 1234, dtype=numpy.int64)
        counts[1000] += 1
        levels = analyze.sound_levels(counts)
        self.assertIsNotNone(levels["unweighted_db"])
        self.assertIsNotNone(levels["a_weighted_db"])

    def test_bands_above_the_nyquist_frequency_have_no_value(self):
        # A band reaching past the file's Nyquist frequency holds only a part of it: no value, NaN, an
        # empty cell; at 44.1 kHz the 20 kHz band, to 22.4 kHz; at 16 kHz every band from 8 kHz.
        for rate, valued in ((48_000, 31), (44_100, 30), (32_000, 29), (16_000, 26)):
            noise = coloured_noise(2.0, 0.0, 200.0, 4, rate_hz=rate)
            unweighted, weighted, _ = analyze.window_bands(band_spectrum(noise, rate))
            self.assertEqual(int(numpy.sum(numpy.isfinite(unweighted))), valued, rate)
            self.assertEqual(int(numpy.sum(numpy.isfinite(weighted))), valued, rate)
            self.assertEqual(analyze.band_cells(unweighted)[valued:], [""] * (31 - valued))

    def test_every_band_at_once_as_each_band_alone(self):
        # The bands' powers from one cumulative sum, each band the difference of its edges', as
        # band_power takes a band alone: a bin straddling an edge shared in proportion, nothing past
        # the last bin; at 48 kHz and at 44.1 kHz, quiet bands of 10⁻¹² counts² beside loud ones.
        _, edges = analyze.third_octave_bands()
        generator = numpy.random.default_rng(4)
        for count, bin_hz in ((8_193, 48_000 / 16_384), (7_527, 44_100 / 15_053), (300, 48_000 / 16_384)):
            power = generator.uniform(0.0, 1e6, count) * (generator.uniform(0.0, 1.0, count) > 0.3)
            power[-50:] *= 1e-12
            together = analyze.band_powers(power, bin_hz, edges)
            for band in range(31):
                alone = analyze.band_power(power, bin_hz, edges[band], edges[band + 1])
                self.assertLessEqual(abs(together[band] - alone), 1e-12 * max(alone, 1e-300), band)
        # A bin's share: a rectangle one bin wide about its frequency, half of bin 4 below 4 bins.
        self.assertEqual(analyze.band_power(numpy.ones(10), 1.0, 0.0, 4.0), 4.0)
        self.assertEqual(analyze.band_power(numpy.ones(10), 1.0, 3.75, 4.25), 0.5)
        self.assertEqual(analyze.band_power(numpy.ones(10), 1.0, 20.0, 30.0), 0.0)

    def test_a_band_with_no_power_is_an_empty_cell(self):
        # A recording of zeros: every band minus infinity, drawn at the floor, written as no value;
        # no level above 18 kHz.
        unweighted, weighted, above = analyze.window_bands(band_spectrum(numpy.zeros(48_000)))
        self.assertTrue(numpy.all(numpy.isneginf(unweighted)) and numpy.all(numpy.isneginf(weighted)))
        self.assertIsNone(above)
        self.assertEqual(analyze.band_cells(weighted), [""] * 31)
        self.assertEqual(analyze.band_cells(None), [""] * 31)

    def test_a_19_5_khz_tone_is_counted_and_one_at_17_khz_is_not(self):
        # A 60 dB tone over a floor of 2 counts RMS: at 19.5 kHz the level above 18 kHz is the tone's,
        # unweighted, where dB(A) would weigh it 8 dB down; at 17 kHz it is the floor's alone.
        floor = coloured_noise(5.0, 0.0, 2.0, 5)
        _, _, above = analyze.window_bands(band_spectrum(floor + sine_at(19_500.0, 60.0)))
        self.assertLess(abs(above - 60.0), 0.05)
        _, _, below = analyze.window_bands(band_spectrum(floor + sine_at(17_000.0, 60.0)))
        self.assertLess(below, -10.0)
        # Less the position's offset, as every level is.
        _, _, offset = analyze.window_bands(band_spectrum(floor + sine_at(19_500.0, 60.0), offset_db=0.4))
        self.assertAlmostEqual(offset, above - 0.4, delta=1e-9)

    def test_a_44_1_khz_file_runs_to_22_05_khz(self):
        # Read as the analyzer reads a file at 44,100 a second: windows of 15,053 samples, their last
        # band reaching 22.05 kHz, the file's Nyquist frequency; a tone at 21.9 kHz counted whole above
        # 18 kHz. At 48 kHz the same level runs to 24 kHz.
        for rate, frequency in ((44_100, 21_900.0), (48_000, 23_800.0)):
            counts = numpy.round(sine_at(frequency, 60.0, rate_hz=rate) + coloured_noise(5.0, 0.0, 2.0, 7, rate_hz=rate))
            data = wav_bytes(counts, rate)
            experiment = SimpleNamespace(files=SimpleNamespace(read=lambda name, data=data: data),
                                         offsets_db={"bottom": 0.0}, sound_readings={}, sound_frequencies={})
            spectrum, why = analyze.file_spectrum(experiment, "at_a_rate.wav", "bottom")
            self.assertIsNone(why)
            self.assertEqual(spectrum["rate_hz"], rate)
            top = float(spectrum["frequencies_hz"][-1]) + spectrum["band_hz"] / 2.0
            self.assertLess(abs(top - rate / 2.0), spectrum["band_hz"], rate)
            _, _, above = analyze.window_bands(spectrum)
            self.assertLess(abs(above - 60.0), 0.05, rate)


class ComparisonVerdicts(unittest.TestCase):
    """**The verdicts and the headlines** (analysis.md, "Comparisons and verdicts"): no difference
    beyond the sweeps' scatter, louder, quieter or mixed; every headline at equal thrust and at equal
    power; with one sweep, no scatter to judge by."""

    def test_louder_quieter_mixed_and_no_difference(self):
        # (x, delta, scatter there) at each point.
        within = analyze.comparison_verdict([(1.0, 0.5, 1.0), (2.0, -0.8, 1.0), (3.0, 1.0, 1.0)], 2)
        self.assertEqual(within["sign"], "within")
        self.assertEqual(analyze.level_verdict_words(within), "no difference beyond the sweeps' scatter")
        # One delta past its scatter: the signs decide, here every one above 0.
        louder = analyze.comparison_verdict([(1.0, 0.5, 1.0), (2.0, 1.5, 1.0)], 2)
        self.assertEqual((louder["sign"], analyze.level_verdict_words(louder)), ("above", "louder"))
        quieter = analyze.comparison_verdict([(1.0, -0.5, 0.1), (2.0, -1.5, 0.1)], 2)
        self.assertEqual((quieter["sign"], analyze.level_verdict_words(quieter)), ("below", "quieter"))
        mixed = analyze.comparison_verdict([(1.0, -0.4, 0.1), (2.0, 0.6, 0.1), (5.0, 0.2, 0.1)], 2)
        self.assertEqual(analyze.level_verdict_words(mixed), "mixed, from -0.40 to +0.60 dB")
        self.assertEqual((mixed["points"], mixed["x_low"], mixed["x_high"]), (3, 1.0, 5.0))
        self.assertAlmostEqual(mixed["mean_delta"], 0.4 / 3.0, delta=1e-12)
        self.assertEqual((mixed["least_delta"], mixed["greatest_delta"]), (-0.4, 0.6))
        # The scatter unknown at one point, a point one sweep measured: never no difference, and said.
        unknown = analyze.comparison_verdict([(1.0, 0.1, None), (2.0, 0.2, 1.0)], 2)
        self.assertEqual(analyze.level_verdict_words(unknown), "louder; the sweeps' scatter is not known at every point")
        # A loud one, its scatter wider: no difference.
        self.assertEqual(analyze.comparison_verdict([(1.0, 3.0, 3.5)], 2)["sign"], "within")
        # A delta exactly as wide as the scatter lies within it.
        self.assertEqual(analyze.comparison_verdict([(1.0, -0.5, 0.5)], 2)["sign"], "within")
        # The range a verdict of one sign names runs from the delta nearest 0 to the furthest.
        self.assertEqual((quieter["nearest_delta"], quieter["furthest_delta"]), (-0.5, -1.5))
        self.assertIsNone(analyze.comparison_verdict([], 2))
        self.assertEqual(analyze.level_verdict_words(None), "not compared: no point lies within the base's range")

    def test_the_scatter_at_a_point_is_the_larger_of_the_experiment_s_and_its_base_s(self):
        # (target, x, value, scatter, sweeps): the experiment's point between the base's two, its
        # scatter there the largest of its own and theirs; unknown where any is.
        base = [(1, 10.0, 60.0, 0.5, 2), (2, 20.0, 70.0, 0.2, 2)]
        for own, theirs, expected in ((0.1, base, 0.5), (0.9, base, 0.9), (None, base, None),
                                      (0.1, [base[0], (2, 20.0, 70.0, None, 1)], None)):
            rows, entries, sweeps = analyze.compare_points([(5, 15.0, 66.0, own, 2)], theirs, False)
            self.assertEqual((rows[0]["base_value"], rows[0]["delta"]), (65.0, 1.0))
            self.assertEqual(entries, [(15.0, 1.0, expected)])
        # A load's percentage, of the base value's size; none of a level's.
        rows, _, _ = analyze.compare_points([(5, 15.0, 66.0, None, 1)], base, True)
        self.assertAlmostEqual(rows[0]["delta_percent"], 100.0 / 65.0, delta=1e-12)
        rows, _, _ = analyze.compare_points([(5, 25.0, 66.0, None, 1)], base, True)
        self.assertEqual((rows[0]["note"], rows[0]["delta"], rows[0]["delta_percent"]), ("no_base", None, None))

    def test_the_base_s_point_nearest_in_speed_within_5_percent(self):
        # Beside each point's spectrum, the base's point nearest in speed: 350 RPM from 7,000 is 5 %,
        # accepted; 351 is not; a tie the first in the base's speed order; none without a speed.
        def points(*speeds):
            return [{"rpm": speed, "target_rpm": number} for number, speed in enumerate(speeds)]

        matched = analyze.nearest_base_points(points(7000.0, 7000.0, 7000.0, None),
                                              points(6650.0, 7400.0))
        self.assertEqual(matched[0]["rpm"], 6650.0)
        self.assertIsNone(matched[3])
        self.assertIsNone(analyze.nearest_base_points(points(7000.0), points(6649.0))[0])
        self.assertEqual(analyze.nearest_base_points(points(7000.0), points(7100.0, 6900.0))[0]["rpm"], 7100.0)
        self.assertIsNone(analyze.nearest_base_points(points(7000.0), points(None))[0])

    def test_the_one_sweep_words(self):
        verdict = analyze.comparison_verdict([(1.0, 0.5, None), (2.0, 0.7, None)], 1)
        self.assertEqual(analyze.level_verdict_words(verdict), "louder; one sweep, no scatter to judge by")
        comparison = self.comparison("thrust_g", verdict, self.load("above"))
        self.assertTrue(analyze.headline_words(comparison, "thrust_g")["words"].endswith(
            " With one sweep, there is no scatter to judge by."))

    @staticmethod
    def load(sign, mean=9.8):
        """A load's verdicts, in its unit and in %, of `sign`."""
        unit = {"sign": sign, "points": 2, "scatter_known": True, "one_sweep": False}
        deltas = {"above": (7.1, 12.0), "below": (-7.1, -12.0), "mixed": (-3.0, 4.0), "within": (-0.5, 0.5)}[sign]
        percent = {"sign": sign, "points": 2, "x_low": 1.0, "x_high": 2.0, "mean_delta": mean if sign == "above"
                   else -mean, "least_delta": min(deltas), "greatest_delta": max(deltas), "nearest_delta": deltas[0],
                   "furthest_delta": deltas[1], "scatter_known": True, "one_sweep": False}
        return {"verdict": unit, "percent": percent}

    @staticmethod
    def loudness(sign):
        """The microphones' mean's A-weighted verdict of `sign`, over 6.8 to 24.5 g at four points."""
        deltas = {"above": (0.9, 2.4), "below": (-0.9, -2.4), "mixed": (-0.4, 0.6), "within": (-0.2, 0.3)}[sign]
        return {"sign": sign, "points": 4, "x_low": 6.8, "x_high": 24.5, "mean_delta": 1.6 if sign == "above" else -1.6,
                "least_delta": min(deltas), "greatest_delta": max(deltas), "nearest_delta": deltas[0],
                "furthest_delta": deltas[1], "scatter_known": True, "one_sweep": False}

    @staticmethod
    def comparison(axis, loud, load):
        """A comparison holding an axis's loudness verdict and its load's, the power's at equal thrust and
        the thrust's at equal power."""
        quantity = "power_w" if axis == "thrust_g" else "thrust_g"
        return {"verdicts": [{"axis": axis, "quantity": "a_weighted_db", "position": analyze.MEAN_POSITION,
                              "verdict": loud}],
                "loads": [dict(load, axis=axis, quantity=quantity)]}

    def test_each_headline_at_equal_thrust_and_at_equal_power(self):
        # At equal thrust with the power, less of it more efficient; at equal power with the thrust.
        cases = {("thrust_g", "below", "below"): "quieter and more efficient",
                 ("thrust_g", "above", "below"): "louder but more efficient",
                 ("thrust_g", "below", "above"): "quieter but less efficient",
                 ("thrust_g", "above", "above"): "louder and less efficient",
                 ("power_w", "below", "above"): "quieter and stronger",
                 ("power_w", "above", "above"): "louder but stronger",
                 ("power_w", "below", "below"): "quieter but weaker",
                 ("power_w", "above", "below"): "louder and weaker",
                 # A mixed side, or one within the scatter, said as it is.
                 ("thrust_g", "mixed", "below"): "mixed in loudness, and more efficient",
                 ("thrust_g", "below", "within"): "quieter, and as efficient within the sweeps' scatter",
                 ("power_w", "within", "mixed"): "no louder or quieter beyond the sweeps' scatter, and mixed in thrust"}
        for (axis, loud, load), words in cases.items():
            headline = analyze.headline_words(self.comparison(axis, self.loudness(loud), self.load(load)), axis)
            self.assertTrue(headline["words"].endswith(f": {words}."), (axis, loud, load, headline["words"]))
        # The example: quieter on the mean, more power.
        headline = analyze.headline_words(self.comparison("thrust_g", self.loudness("below"), self.load("above")),
                                          "thrust_g")
        self.assertEqual(headline["words"], "At equal thrust (6.8 to 24.5 g, 4 points): 1.6 dB(A) quieter on the "
                                            "microphones' mean (from -0.9 to -2.4), and 9.8 % more electrical power "
                                            "(from +7.1 to +12.0 %): quieter but less efficient.")
        self.assertEqual(headline["short"], "-1.6 dB(A), +9.8 % W")
        self.assertEqual(headline["above_18khz"], "Above 18 kHz: not compared, as no level there lies within the base's "
                                                  "range.")
        # At equal power, the short headline is the table's at equal thrust alone.
        self.assertIsNone(analyze.headline_words(self.comparison("power_w", self.loudness("below"), self.load("above")),
                                                 "power_w")["short"])

    def test_a_delta_of_0_and_deltas_all_0(self):
        # A delta of exactly 0 is neither above 0 nor below it: beside others above 0 the verdict is
        # mixed, never louder; beside others below, never quieter.
        self.assertEqual(analyze.comparison_verdict([(1.0, 0.0, None), (2.0, 0.5, None)], 2)["sign"], "mixed")
        self.assertEqual(analyze.comparison_verdict([(1.0, 0.0, None), (2.0, -0.5, None)], 2)["sign"], "mixed")
        # Every delta exactly 0, as two runs alike to a converter's last step make a load: the same,
        # whatever the scatter, and said so, never mixed from +0.00 to +0.00.
        same = analyze.comparison_verdict([(1.0, 0.0, None), (2.0, 0.0, None)], 1)
        self.assertEqual(same["sign"], "same")
        self.assertEqual(analyze.comparison_verdict([(1.0, 0.0, 0.3)], 2)["sign"], "same")
        self.assertEqual(analyze.level_verdict_words(same), "the same at every point")
        self.assertEqual(analyze.loudness_words(same), "the same on the microphones' mean at every point")
        self.assertEqual(analyze.load_words({"verdict": same, "percent": same}, "power_w"),
                         "the same electrical power at every point")
        self.assertEqual(analyze.above_hearing_words(same), "Above 18 kHz: the same at every point.")

    @staticmethod
    def verdict(sign, mean, near, far, least=None, greatest=None, points=4):
        """A verdict of `sign` with its numbers, as comparison_verdict gives one."""
        return {"sign": sign, "points": points, "x_low": 6.8, "x_high": 24.5, "mean_delta": mean, "nearest_delta": near,
                "furthest_delta": far, "least_delta": min(near, far) if least is None else least,
                "greatest_delta": max(near, far) if greatest is None else greatest, "scatter_known": True,
                "one_sweep": False}

    def test_the_words_in_full(self):
        # Each branch of the headline's words, whole: louder and quieter from the delta nearest 0 to
        # the furthest; mixed from the least to the greatest, to a hundredth, as the verdicts' table;
        # within the scatter with the mean.
        loud = {sign: self.loudness(sign) for sign in ("above", "below", "mixed", "within")}
        self.assertEqual(analyze.loudness_words(loud["above"]),
                         "1.6 dB(A) louder on the microphones' mean (from +0.9 to +2.4)")
        self.assertEqual(analyze.loudness_words(loud["below"]),
                         "1.6 dB(A) quieter on the microphones' mean (from -0.9 to -2.4)")
        self.assertEqual(analyze.loudness_words(loud["mixed"]),
                         "mixed on the microphones' mean, from -0.40 to +0.60 dB(A), -1.6 on average")
        self.assertEqual(analyze.loudness_words(loud["within"]),
                         "no louder or quieter on the microphones' mean beyond the sweeps' scatter, -1.6 dB(A) on "
                         "average")
        self.assertEqual(analyze.load_words(self.load("above"), "power_w"),
                         "9.8 % more electrical power (from +7.1 to +12.0 %)")
        self.assertEqual(analyze.load_words(self.load("below"), "power_w"),
                         "9.8 % less electrical power (from -7.1 to -12.0 %)")
        self.assertEqual(analyze.load_words(self.load("mixed"), "thrust_g"), "thrust mixed, from -3.00 to +4.00 %")
        self.assertEqual(analyze.load_words(self.load("within"), "thrust_g"),
                         "thrust within the sweeps' scatter, -9.8 % on average")
        self.assertEqual(analyze.load_words(None, "thrust_g"), "no thrust to compare")
        self.assertEqual(analyze.above_hearing_words(loud["above"]),
                         "Above 18 kHz: louder by 1.6 dB (from +0.9 to +2.4).")
        self.assertEqual(analyze.above_hearing_words(loud["below"]),
                         "Above 18 kHz: quieter by 1.6 dB (from -0.9 to -2.4).")
        self.assertEqual(analyze.above_hearing_words(loud["mixed"]),
                         "Above 18 kHz: mixed, from -0.40 to +0.60 dB, -1.6 on average.")
        self.assertEqual(analyze.above_hearing_words(loud["within"]),
                         "Above 18 kHz: no difference beyond the sweeps' scatter, -1.6 dB on average.")
        self.assertEqual(analyze.above_hearing_words(None, "the base has no level at this microphone"),
                         "Above 18 kHz: not compared, as the base has no level at this microphone.")

    def test_no_small_delta_reads_minus_0_0(self):
        # A tenth, or a hundredth where a tenth would read 0.0; 0 unsigned; a mixed range to a
        # hundredth; a thousands separator in a share of a near-nothing.
        small = self.verdict("below", -0.04, -0.03, -0.12)
        self.assertEqual(analyze.loudness_words(small),
                         "0.04 dB(A) quieter on the microphones' mean (from -0.03 to -0.12)")
        self.assertEqual(analyze.loudness_words(self.verdict("below", -0.07, -0.03, -0.12)),
                         "0.1 dB(A) quieter on the microphones' mean (from -0.03 to -0.12)")
        tiny = self.verdict("mixed", 0.004, 0.002, -0.04, least=-0.04, greatest=0.02)
        self.assertEqual(analyze.above_hearing_words(tiny),
                         "Above 18 kHz: mixed, from -0.04 to +0.02 dB, 0.00 on average.")
        self.assertEqual(analyze.loudness_words(self.verdict("within", -0.04, -0.01, -0.06)),
                         "no louder or quieter on the microphones' mean beyond the sweeps' scatter, -0.04 dB(A) on "
                         "average")
        self.assertEqual(analyze.signed_words(-0.0001), "0.00")
        self.assertEqual(analyze.signed_words(-0.04), "-0.04")
        self.assertEqual(analyze.signed_words(0.06), "+0.1")
        self.assertEqual(analyze.size_words(-0.04), "0.04")
        self.assertEqual(analyze.range_words(-0.04, -2.4), "from -0.04 to -2.40")
        thousands = self.verdict("above", 12126.1, 7390.1, 17499.3)
        self.assertEqual(analyze.load_words({"verdict": thousands, "percent": thousands}, "thrust_g"),
                         "12,126.1 % more thrust (from +7,390.1 to +17,499.3 %)")
        # In the load's own unit, as against a baseline.
        grams = {"verdict": self.verdict("above", 13.04, 8.21, 20.1), "percent": thousands}
        self.assertEqual(analyze.load_words(grams, "thrust_g", in_units=True),
                         "13.0 g more thrust (from +8.2 to +20.1 g)")
        self.assertEqual(analyze.shown_delta(-0.004, 2), "0.00")
        self.assertEqual(analyze.shown_delta(-0.04, 2), "-0.04")

    def test_every_pair_of_judgements(self):
        # Loudness and the load's verdict, each of their signs, on both axes: the four joined, the
        # rest each side said as it is.
        loudness = {"above": "louder", "below": "quieter", "mixed": "mixed in loudness",
                    "within": "no louder or quieter beyond the sweeps' scatter", "same": "as loud"}
        sides = {"thrust_g": {"above": "less efficient", "below": "more efficient", "mixed": "mixed in efficiency",
                              "within": "as efficient within the sweeps' scatter", "same": "as efficient",
                              None: "nothing to weigh it against"},
                 "power_w": {"above": "stronger", "below": "weaker", "mixed": "mixed in thrust",
                             "within": "as strong within the sweeps' scatter", "same": "as strong",
                             None: "nothing to weigh it against"}}
        joined = {("thrust_g", "below", "below"): "quieter and more efficient",
                  ("thrust_g", "above", "below"): "louder but more efficient",
                  ("thrust_g", "below", "above"): "quieter but less efficient",
                  ("thrust_g", "above", "above"): "louder and less efficient",
                  ("power_w", "below", "above"): "quieter and stronger",
                  ("power_w", "above", "above"): "louder but stronger",
                  ("power_w", "below", "below"): "quieter but weaker",
                  ("power_w", "above", "below"): "louder and weaker"}
        for axis in ("thrust_g", "power_w"):
            for loud_sign in loudness:
                for load_sign in sides[axis]:
                    entry = None if load_sign is None else {"verdict": {"sign": load_sign}}
                    expected = joined.get((axis, loud_sign, load_sign),
                                          f"{loudness[loud_sign]}, and {sides[axis][load_sign]}")
                    self.assertEqual(analyze.judgement_words({"sign": loud_sign}, entry, axis), expected,
                                     (axis, loud_sign, load_sign))

    def test_one_point_and_no_load(self):
        # One point, said as one; at equal thrust with no power verdict, the headline says so, and the
        # experiments table's short one is none.
        one = self.verdict("below", -1.6, -1.6, -1.6, points=1)
        headline = analyze.headline_words(self.comparison("thrust_g", one, self.load("above")), "thrust_g")
        self.assertTrue(headline["words"].startswith("At equal thrust (6.8 to 24.5 g, 1 point): "), headline["words"])
        comparison = {"verdicts": [{"axis": "thrust_g", "quantity": "a_weighted_db", "position": analyze.MEAN_POSITION,
                                    "verdict": self.loudness("below")}], "loads": []}
        headline = analyze.headline_words(comparison, "thrust_g")
        self.assertEqual(headline["words"], "At equal thrust (6.8 to 24.5 g, 4 points): 1.6 dB(A) quieter on the "
                                            "microphones' mean (from -0.9 to -2.4), and no electrical power to compare: "
                                            "quieter, and nothing to weigh it against.")
        self.assertIsNone(headline["short"])
        # Against a baseline, at equal speed, the loads in their own units.
        speeds = dict(self.loudness("above"), x_low=3000.0, x_high=7000.0, points=9)
        baseline = {"baseline": True, "verdicts": [{"axis": "rpm", "quantity": "a_weighted_db",
                                                    "position": analyze.MEAN_POSITION, "verdict": speeds}],
                    "loads": [{"axis": "rpm", "quantity": "thrust_g", "verdict": self.verdict("above", 13.0, 8.2, 20.1),
                               "percent": self.verdict("above", 12126.1, 7390.1, 17499.3)},
                              {"axis": "rpm", "quantity": "power_w", "verdict": self.verdict("above", 5.1, 3.0, 7.2),
                               "percent": self.verdict("above", 625.0, 161.9, 1192.1)}]}
        self.assertEqual(analyze.headline_words(baseline, "rpm")["words"],
                         "At equal speed (3,000 to 7,000 RPM, 9 points): 1.6 dB(A) louder on the microphones' mean "
                         "(from +0.9 to +2.4), 13.0 g more thrust (from +8.2 to +20.1 g) and 5.1 W more electrical power "
                         "(from +3.0 to +7.2 W).")
        # Not compared, the reason found; without a mean at all, the comparison's.
        missing = {"verdicts": [{"axis": "thrust_g", "quantity": "a_weighted_db", "position": analyze.MEAN_POSITION,
                                 "verdict": None, "why": "this experiment has no settled point with a thrust"}],
                   "loads": [], "mean_why": None}
        self.assertEqual(analyze.headline_words(missing, "thrust_g")["words"],
                         "At equal thrust: not compared, as this experiment has no settled point with a thrust.")
        disjoint = {"verdicts": [], "loads": [], "mean_why": "the two have no microphone in common"}
        headline = analyze.headline_words(disjoint, "power_w")
        self.assertEqual(headline["words"], "At equal electrical power: not compared, as the two have no microphone in "
                                            "common.")
        self.assertEqual(headline["above_18khz"], "Above 18 kHz: not compared, as the two have no microphone in common.")

    def test_drawn_base_and_the_nearest_point(self):
        # A chart draws the base only where the two are compared along its axis; without a comparison,
        # one not made, or another axis, none.
        base = SimpleNamespace(id="base")
        self.assertIsNone(analyze.drawn_base({}, "rpm", base))
        self.assertIsNone(analyze.drawn_base({"comparison": {"compared": False, "axes": []}}, "rpm", base))
        self.assertIsNone(analyze.drawn_base({"comparison": {"compared": True, "axes": ["rpm"]}}, "thrust_g", base))
        self.assertIsNone(analyze.drawn_base({"comparison": {"compared": True, "axes": ["rpm"]}}, "rpm", None))
        self.assertIs(analyze.drawn_base({"comparison": {"compared": True, "axes": ["rpm"]}}, "rpm", base), base)

        def points(*speeds):
            return [{"rpm": speed, "target_rpm": number} for number, speed in enumerate(speeds)]

        # A base point without a speed passed over, the nearest after it still found; none at a speed
        # of 0, whose 5 % is nothing.
        self.assertEqual(analyze.nearest_base_points(points(7000.0), points(None, 7000.0))[0]["rpm"], 7000.0)
        self.assertIsNone(analyze.nearest_base_points(points(0.0), points(0.0))[0])

    def test_a_base_of_0_or_below_and_the_sweeps_counted(self):
        # A base value of exactly 0 has no percentage, its delta all the same; a pushing base's
        # percentage is of its size, so that pushing less than it is more.
        rows, _, _ = analyze.compare_points([(5, 15.0, 1.0, None, 1)],
                                            [(1, 10.0, 0.0, None, 1), (2, 20.0, 0.0, None, 1)], True)
        self.assertEqual((rows[0]["delta"], rows[0]["delta_percent"]), (1.0, None))
        rows, _, _ = analyze.compare_points([(5, 15.0, -1.0, None, 1)], [(1, 10.0, -2.0, None, 1),
                                                                         (2, 20.0, -4.0, None, 1)], True)
        self.assertAlmostEqual(rows[0]["delta_percent"], 200.0 / 3.0, delta=1e-12)
        # The sweeps a point is judged by: the fewest of the point's and the base's two neighbours'.
        base = [(1, 10.0, 60.0, 0.5, 2), (2, 20.0, 70.0, 0.2, 2)]
        self.assertEqual(analyze.compare_points([(5, 15.0, 66.0, None, 1)], base, False)[2], 1)
        self.assertEqual(analyze.compare_points([(5, 15.0, 66.0, None, 2)], base, False)[2], 2)
        for number in range(2):
            one_sweep = list(base)
            one_sweep[number] = base[number][:3] + (None, 1)
            self.assertEqual(analyze.compare_points([(5, 15.0, 66.0, 0.1, 2)], one_sweep, False)[2], 1, number)

    def test_a_base_whose_thrust_turns_back(self):
        # A base whose thrust falls between its 5,500 and 7,000 RPM points, as a blade flexing at the
        # top of its sweep makes it: walked in the order of its targets, a thrust two stretches hold
        # has no base value; one a single stretch holds is interpolated along that stretch, never
        # between two points far apart in speed, as points sorted by their thrust would be.
        base = [(5000.0, 12.317, 72.799, None, 2), (7000.0, 13.795, 76.591, None, 2),
                (5500.0, 14.909, 73.813, None, 2)]
        walked = sorted(base, key=lambda point: point[0])
        # 13.55 g lies on the base's rising stretch alone, from 5,000 to 5,500 RPM; sorted by thrust,
        # the pair would be its 5,000 and 7,000 RPM points, 3.2 dB higher.
        value, below, above, turned = analyze.interpolation_along(walked, 13.55)
        self.assertEqual((below[0], above[0], turned), (5000.0, 5500.0, False))
        self.assertAlmostEqual(value, 72.799 + (13.55 - 12.317) / (14.909 - 12.317) * (73.813 - 72.799), delta=1e-12)
        self.assertAlmostEqual(analyze.interpolation(base, 13.55)[0], 75.962, delta=0.001)
        # From 13.795 to 14.909 g, two stretches hold it, 5,000 to 5,500 and 5,500 to 7,000 RPM: none;
        # at the turn itself, 14.909 g, the two meet at one point, its own value.
        self.assertEqual(analyze.interpolation_along(walked, 14.0), (None, None, None, True))
        self.assertAlmostEqual(analyze.interpolation_along(walked, 14.909)[0], 73.813, delta=1e-12)
        rows, entries, _ = analyze.compare_points([(5000.0, 13.55, 75.0, None, 2), (5200.0, 14.0, 74.0, None, 2),
                                                   (3000.0, 11.0, 70.0, None, 2)], base, False, "thrust_g")
        self.assertEqual([row["note"] for row in rows], ["", analyze.BASE_TURNS_BACK, analyze.NO_BASE])
        self.assertEqual(len(entries), 1)
        self.assertAlmostEqual(rows[0]["delta"], 75.0 - value, delta=1e-12)
        # Along the speed, the base's points sorted by it, as deltas.csv takes them.
        rows, _, _ = analyze.compare_points([(6000.0, 6000.0, 75.0, None, 2)],
                                            [(5000.0, 5000.0, 72.0, None, 2), (7000.0, 7000.0, 76.0, None, 2)], False)
        self.assertEqual((rows[0]["base_value"], rows[0]["note"]), (74.0, ""))


class PointArithmetic(unittest.TestCase):
    """**Each settled point's numbers, from dwells made by hand** (analysis.md, "Acoustics" and
    "Comparisons and verdicts"), as BaseInterpolation makes its rows: a dwell without the level, the
    microphone or the bands left out and the dwells after it still counted; each point the mean of
    its dwells, its scatter the greatest less the least of its sweeps' means; its bands band by band;
    the points in speed order; a base whose thrust turns back sorted by x, its line joined in the
    order of its targets, and a note naming where it falls."""

    @staticmethod
    def entry(level=None, unweighted=None, bands=None, tones=None):
        """A window's acoustics at a microphone, as window_acoustics keeps them."""
        return {"file": None, "a_weighted_db": level, "unweighted_db": unweighted, "above_18khz_db": None,
                "z_bands_db": bands, "a_bands_db": bands, "spectrum_db": bands, "tones_db": dict(tones or {})}

    @staticmethod
    def row(target, sweep, thrust, acoustics, rpm=None, flags=()):
        """A settled dwell as chart_value reads it, points.csv's own values, and its acoustics."""
        return SimpleNamespace(kind="dwell", leg="up", target_rpm=target, sweep=sweep, flags=list(flags), derived={},
                               recomputed={}, board={"rpm": rpm, "thrust_g": thrust}, acoustics=acoustics)

    @staticmethod
    def experiment(rows, identifier="made"):
        return SimpleNamespace(id=identifier, rows=rows, dry_run=False, kind="propeller", config={}, parameters={})

    def test_a_point_s_mean_and_its_sweeps_scatter(self):
        level = analyze.level_of("a_weighted_db", "top", [])
        rows = [self.row(5000.0, 1, 10.0, {"top": self.entry(60.0)}),
                # Without the level, without the microphone, or not settled: left out, and the
                # dwells after them still count.
                self.row(5000.0, 1, 10.0, {"top": self.entry(None)}),
                self.row(5000.0, 1, 10.0, {}),
                self.row(5000.0, 1, 10.0, {"top": self.entry(99.0)}, flags=("unsettled",)),
                self.row(5000.0, 1, 12.0, {"top": self.entry(62.0)}),
                self.row(5000.0, 2, 11.0, {"top": self.entry(61.5)})]
        points = analyze.settled_along(self.experiment(rows), "thrust_g", level)
        self.assertEqual(len(points), 1)
        target, x, value, scatter, sweeps = points[0]
        self.assertEqual((target, sweeps), (5000.0, 2))
        self.assertAlmostEqual(x, 11.0, delta=1e-12)
        self.assertAlmostEqual(value, (60.0 + 62.0 + 61.5) / 3.0, delta=1e-12)
        # Sweep 1's mean 61, sweep 2's 61.5.
        self.assertAlmostEqual(scatter, 0.5, delta=1e-12)

    def test_a_base_whose_thrust_turns_back_is_sorted_by_x_and_drawn_in_speed_order(self):
        level = analyze.level_of("a_weighted_db", "top", [])
        base = self.experiment([self.row(5000.0, 1, 12.3, {"top": self.entry(72.8)}, rpm=5000.0),
                                self.row(5500.0, 1, 14.9, {"top": self.entry(73.8)}, rpm=5500.0),
                                self.row(7000.0, 1, 13.8, {"top": self.entry(76.6)}, rpm=7000.0)], "base")
        points = analyze.settled_along(base, "thrust_g", level)
        self.assertEqual([point[0] for point in points], [5000.0, 7000.0, 5500.0])
        # Joined in the order of its targets, its line turns back, never zigzags.
        self.assertEqual(analyze.target_ordered(points), [(12.3, 72.8), (14.9, 73.8), (13.8, 76.6)])
        lines = analyze.point_lines(base, "thrust_g", level, base, level)
        self.assertEqual([line[3] for line in lines], [[(12.3, 72.8), (14.9, 73.8), (13.8, 76.6)]] * 2)
        # As the charts draw them: each line's points in that order, never sorted again.
        figures, _ = kept_figures(self, analyze.points_panels_chart, [("top", lines)], "Thrust (g)", "Level (dB)", None,
                                  analyze.SVG)
        self.assertEqual([list(line.get_xdata()) for line in figures[0].axes[0].lines], [[12.3, 14.9, 13.8]] * 2)
        # The experiments together take each leg's points apart ([`leg_series`]): one leg here.
        series = [("made", analyze.SERIES[0], False, {"up": lines[0][3], "down": [], "unsettled": [], "bounds": []}),
                  ("base", analyze.MUTED_INK, True, {"up": lines[1][3], "down": [], "unsettled": [], "bounds": []})]
        figures, _ = kept_figures(self, analyze.together_chart, series, "Thrust (g)", "Level (dB)", analyze.SVG)
        self.assertEqual([list(line.get_xdata()) for line in figures[0].axes[0].lines], [[12.3, 14.9, 13.8]] * 2)
        # A note names the base's speeds where it falls; none along the speed, nor where it only rises.
        self.assertEqual(analyze.turning_back_notes(base, "thrust_g"),
                         ["the base base's thrust falls as its speed rises, from 5500 to 7000 RPM: a point whose thrust "
                          "two stretches of the base hold, at two speeds, has no base value there (base_turns_back)"])
        self.assertEqual(analyze.turning_back_notes(base, "rpm"), [])
        self.assertEqual(analyze.turning_back_notes(base, "power_w"), [])
        # A fall over two steps one after the other is one stretch; two apart, two.
        steps = self.experiment([self.row(target, 1, thrust, {}, rpm=target) for target, thrust in
                                 ((3000.0, 5.0), (4000.0, 9.0), (5000.0, 8.0), (6000.0, 7.0), (7000.0, 9.5),
                                  (8000.0, 9.0))], "steps")
        self.assertIn("from 4000 to 6000 RPM and from 7000 to 8000 RPM",
                      analyze.turning_back_notes(steps, "thrust_g")[0])

    def test_each_band_s_mean_and_x(self):
        rows = [self.row(4000.0, 1, 4.0, {"top": self.entry(60.0, bands=numpy.array([50.0, numpy.nan]))}),
                self.row(4000.0, 1, 5.0, {"top": self.entry(60.0, bands=None)}),
                self.row(4000.0, 1, 5.0, {}),
                self.row(4000.0, 2, 6.0, {"top": self.entry(60.0, bands=numpy.array([52.0, 44.0]))})]
        found = analyze.settled_bands_along(self.experiment(rows), "thrust_g", "top", "a_bands_db")
        self.assertEqual(len(found), 1)
        target, xs, levels = found[0]
        self.assertEqual(target, 4000.0)
        numpy.testing.assert_allclose(xs, [5.0, 6.0], rtol=0, atol=1e-12)
        numpy.testing.assert_allclose(levels, [51.0, 44.0], rtol=0, atol=1e-12)
        # The mean in dB band by band, a dwell without a value there left out; no power at every
        # dwell minus infinity; arrays of other lengths held to the longest.
        means = analyze.band_means_db([numpy.array([60.0, -numpy.inf, numpy.nan, 50.0]), None,
                                       numpy.array([62.0, -numpy.inf, 40.0])])
        numpy.testing.assert_array_equal(means, numpy.array([61.0, -numpy.inf, 40.0, 50.0]))
        numpy.testing.assert_array_equal(analyze.band_means_db([numpy.array([numpy.nan, 1.0])]),
                                         numpy.array([numpy.nan, 1.0]))
        self.assertIsNone(analyze.band_means_db([None, None]))

    def test_a_band_is_set_against_the_base_s_points_sorted_by_its_own_speed(self):
        # The base's speed falls from its 5,000 to its 6,000 RPM point, as a motor that cannot follow
        # does: along the speed, a band's base points sorted by their speed, as deltas.csv takes them.
        made = self.experiment([self.row(5000.0, 1, 1.0, {"top": self.entry(60.0, bands=numpy.full(31, 50.0))},
                                         rpm=5000.0)])
        base = self.experiment([self.row(5000.0, 1, 1.0, {"top": self.entry(60.0, bands=numpy.full(31, 48.0))},
                                         rpm=5100.0),
                                self.row(6000.0, 1, 1.0, {"top": self.entry(60.0, bands=numpy.full(31, 44.0))},
                                         rpm=4900.0)], "base")
        compared = analyze.compare_bands(made, base, "rpm", "top", "a_bands_db")
        self.assertEqual(len(compared), 31)
        for band, rows in compared:
            self.assertEqual(len(rows), 1, band)
            self.assertAlmostEqual(rows[0]["base_value"], 46.0, delta=1e-9)
            self.assertAlmostEqual(rows[0]["delta"], 4.0, delta=1e-9)

    def test_the_points_in_speed_order_and_the_microphones_with_levels(self):
        # By the mean speed, then those without one by their targets.
        rows = [self.row(3000.0, 1, 1.0, {"top": self.entry(60.0)}, rpm=3100.0),
                self.row(5000.0, 1, 1.0, {"top": self.entry(60.0)}),
                self.row(4000.0, 1, 1.0, {"top": self.entry(60.0)}, rpm=2900.0),
                self.row(2000.0, 1, 1.0, {"top": self.entry(60.0)})]
        points = analyze.settled_point_acoustics(self.experiment(rows))
        self.assertEqual([point["target_rpm"] for point in points], [4000.0, 3000.0, 2000.0, 5000.0])
        # A microphone with an unweighted level alone has none to set against the base.
        rows = [self.row(3000.0, 1, 1.0, {"top": self.entry(None, unweighted=70.0), "bottom": self.entry(60.0)})]
        self.assertEqual(analyze.positions_with_levels(self.experiment(rows)), ["bottom"])

    def test_a_window_s_tones(self):
        # Each order at order × the speed ÷ 60, read from the spectrum by the loudest point's rules; one
        # above 20 kHz not read, exactly 20 kHz read; none at a speed of 0 or without one.
        frequencies = numpy.arange(8193) * (48_000 / 16_384)
        levels = 40.0 + frequencies / 1000.0
        spectrum = {"frequencies_hz": frequencies, "levels_db": levels}
        tones = analyze.window_tones([1, 200, 201], 6000.0, spectrum)
        self.assertEqual(list(tones), [1, 200])
        self.assertEqual(tones[200], analyze.tone_level(frequencies, levels, 20_000.0))
        self.assertEqual(tones[1], analyze.tone_level(frequencies, levels, 100.0))
        self.assertEqual(analyze.window_tones([1, 2], 0.0, spectrum), {})
        self.assertEqual(analyze.window_tones([1, 2], None, spectrum), {})


def csv_rows(folder, name):
    """A CSV file of an output folder: (its header, its rows as dicts)."""
    with open(os.path.join(folder, name), newline="", encoding="utf-8") as file:
        reader = csv.DictReader(file)
        rows = list(reader)
        return reader.fieldnames, rows


def a_later_propeller(setup, name, hours, **changes):
    """**Another propeller's setup** for a comparison: `setup`'s, `hours` later, named `name`, changed so."""
    return dataclasses.replace(setup, name=name, started=setup.started + datetime.timedelta(hours=hours), **changes)


class Comparisons(Temporary):
    """**A propeller against its base at equal speed, thrust and power** (analysis.md, "Comparisons
    and verdicts"), on the fake's case of one that pulls 1.5 times as hard at every speed and sounds 2
    dB louder (`Setup.thrust_scale`, `sound_db`), against the fake's own propeller, two sweeps each,
    three microphones: each settled point's quantities the mean in dB of its dwells; at equal speed
    deltas.csv's very numbers; the sweeps' scatter; the base's value interpolated along thrust and
    power, never outside its range; louder at equal speed but quieter at equal thrust; the report's
    sections, charts and column; the new tables and analysis.json; and the seven earlier tables the
    same to the byte without them."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = fake_experiment.Setup(name="p08a", sweeps=2, tones_db=TONES_DB)
        cls.base = fake_experiment.make_experiment(cls.folder, setup)
        cls.made = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            setup, "p09b", 1, thrust_scale=1.5, sound_db=2.0, base=cls.base.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, _ = run_main([cls.made.folder, cls.base.folder, "--out", cls.out])
        cls.report = report_of(cls.out)
        analysis = analyze.analyze([cls.made.folder, cls.base.folder])
        by_id = {experiment.id: (experiment, outcome) for experiment, outcome in analysis.experiments}
        cls.experiment, cls.outcome = by_id[cls.made.id]
        cls.base_experiment, cls.base_outcome = by_id[cls.base.id]
        cls.comparison = cls.outcome["comparison"]

    def rows(self, axis, quantity, position):
        """The comparison's rows of a quantity at a position along an axis, in speed order."""
        return [row for row in self.comparison["rows"]
                if (row["axis"], row["quantity"], row["position"]) == (axis, quantity, position)]

    def test_each_quantity_the_mean_in_db_of_its_dwells(self):
        # A settled point pools its two sweeps' dwells: each level, band and tone their arithmetic mean
        # in dB, never their energy mean; its loads each over the dwells that have them.
        point = self.outcome["points"][2]
        self.assertEqual((point["target_rpm"], len(point["rows"]), point["sweeps"]), (4000.0, 2, 2))
        for position in analyze.POSITIONS:
            entries = [row.acoustics[position] for row in point["rows"]]
            levels = point["positions"][position]
            for quantity in analyze.COMPARED_LEVELS:
                self.assertEqual(levels[quantity], sum(entry[quantity] for entry in entries) / len(entries))
            for member in ("z_bands_db", "a_bands_db", "spectrum_db"):
                expected = numpy.mean([entry[member] for entry in entries], axis=0)
                numpy.testing.assert_allclose(levels[member], expected, rtol=0, atol=1e-9)
            energy = 10.0 * numpy.log10(numpy.mean([10.0 ** (entry["z_bands_db"] / 10.0) for entry in entries], axis=0))
            self.assertGreater(float(numpy.max(numpy.abs(energy - levels["z_bands_db"]))), 0.01)
            orders = dict(analyze.tone_orders(2, 7))
            self.assertEqual(levels["tones_db"]["BPF"],
                             sum(entry["tones_db"][orders["BPF"]] for entry in entries) / len(entries))
        thrusts = [analyze.chart_value(row, "thrust_g", self.experiment) for row in point["rows"]]
        self.assertEqual(point["thrust_g"], sum(thrusts) / len(thrusts))
        # In speed order, as the speeds measured.
        speeds = [point["rpm"] for point in self.outcome["points"]]
        self.assertEqual(speeds, sorted(speeds))

    def test_the_a_weighted_deltas_at_equal_speed_are_deltas_csv_s(self):
        # Each microphone's A-weighted level at equal speed, as comparisons.csv writes it: deltas.csv's
        # speed, value, base value and delta, to the last digit printed.
        _, deltas = csv_rows(self.out, "deltas.csv")
        _, compared = csv_rows(self.out, "comparisons.csv")
        for position in analyze.POSITIONS:
            expected = [(row["target_rpm"], row["rpm"], row["value"], row["base_value"], row["delta"], row["note"])
                        for row in deltas if row["quantity"] == f"sound_{position}_dba" and row["experiment"] == self.made.id]
            found = [(row["target_rpm"], row["x"], row["value"], row["base_value"], row["delta"], row["note"])
                     for row in compared if (row["axis"], row["quantity"], row["position"]) == ("rpm", "a_weighted_db",
                                                                                               position)]
            self.assertEqual(len(expected), 9)
            self.assertEqual(found, expected, position)

    def test_the_sweeps_scatter(self):
        # Each sweep's value at a point the mean of its settled dwells; the scatter the greatest less
        # the least of them, with two sweeps or more, as settled_ranges takes it.
        level = analyze.level_of("a_weighted_db", "bottom", [])
        ranges = analyze.settled_ranges(self.experiment, "sound_bottom_dba")
        for target, _, _, scatter, sweeps in analyze.settled_along(self.experiment, "rpm", level):
            self.assertEqual(sweeps, 2)
            self.assertEqual(scatter, ranges[target]["high"] - ranges[target]["low"])
            self.assertGreater(scatter, 0.0)
        # One sweep's dwells alone: no scatter.
        first = analyze.settled_along(self.experiment, "rpm", lambda row: level(row) if row.sweep == 1 else None)
        self.assertTrue(first and all(point[3] is None and point[4] == 1 for point in first))

    def test_matching_along_thrust_and_power(self):
        # At each point's mean thrust, or power, the base's value is the straight line between its two
        # settled points nearest along that axis, sorted by it, worked out here by hand.
        for axis in ("thrust_g", "power_w"):
            level = analyze.level_of("a_weighted_db", "plane", [])
            base_points = analyze.settled_along(self.base_experiment, axis, level)
            xs = [point[1] for point in base_points]
            self.assertEqual(xs, sorted(xs))
            matched = 0
            for row in self.rows(axis, "a_weighted_db", "plane"):
                if row["note"] == "no_base":
                    continue
                below = max((point for point in base_points if point[1] <= row["x"]), key=lambda point: point[1])
                above = min((point for point in base_points if point[1] >= row["x"]), key=lambda point: point[1])
                share = 0.0 if above[1] == below[1] else (row["x"] - below[1]) / (above[1] - below[1])
                self.assertAlmostEqual(row["base_value"], below[2] + share * (above[2] - below[2]), delta=1e-9)
                self.assertAlmostEqual(row["delta"], row["value"] - row["base_value"], delta=1e-12)
                matched += 1
            self.assertGreater(matched, 4, axis)
        # The x a point is matched at: its dwells' mean thrust, over those with the level too.
        point = self.outcome["points"][0]
        row = self.rows("thrust_g", "a_weighted_db", "plane")[0]
        thrusts = [analyze.chart_value(dwell, "thrust_g", self.experiment) for dwell in point["rows"]]
        self.assertEqual(row["x"], sum(thrusts) / len(thrusts))

    def test_none_outside_the_range_never_extrapolated(self):
        # The test's three fastest points pull harder than the base ever does: no base at equal
        # thrust, its value empty, never a line drawn on past the base's last point.
        rows = self.rows("thrust_g", "a_weighted_db", "bottom")
        self.assertEqual([row["note"] for row in rows], [""] * 6 + ["no_base"] * 3)
        self.assertTrue(all(row["base_value"] is None and row["delta"] is None for row in rows[6:]))
        base_top = max(point[1] for point in analyze.settled_along(
            self.base_experiment, "thrust_g", analyze.level_of("a_weighted_db", "bottom", [])))
        self.assertTrue(all(row["x"] > base_top for row in rows[6:]))
        # The rule itself: none either side of the range, the ends' own values at them, a base of one
        # point that point's value at its x alone.
        points = [(1, 10.0, 60.0, None, 1), (2, 20.0, 70.0, None, 1)]
        self.assertEqual(analyze.interpolation(points, 9.999), (None, None, None))
        self.assertEqual(analyze.interpolation(points, 20.001), (None, None, None))
        self.assertEqual(analyze.interpolation(points, 10.0)[0], 60.0)
        self.assertEqual(analyze.interpolation(points, 15.0), (65.0, points[0], points[1]))
        self.assertEqual(analyze.interpolated([(1, 10.0, 60.0)], 10.0), 60.0)
        self.assertIsNone(analyze.interpolated([(1, 10.0, 60.0)], 10.5))
        # The two points a value is taken between, whose scatter the verdict weighs: at the first
        # point's x, the first stretch's two ends; at a tie, the first of the tied pair and the next.
        self.assertEqual(analyze.interpolation(points, 10.0), (60.0, points[0], points[1]))
        self.assertEqual(analyze.interpolation(points, 20.0), (70.0, points[0], points[1]))
        tied = [(1, 10.0, 60.0, 0.1, 2), (2, 10.0, 70.0, 0.9, 2), (3, 20.0, 80.0, 0.2, 2)]
        self.assertEqual(analyze.interpolation(tied, 10.0), (60.0, tied[0], tied[1]))
        # Walked in the order of their targets along thrust or power, a base whose x only rises gives
        # the same, the tie too.
        self.assertEqual(analyze.interpolation_along(points, 15.0), (65.0, points[0], points[1], False))
        self.assertEqual(analyze.interpolation_along(points, 10.0), (60.0, points[0], points[1], False))
        self.assertEqual(analyze.interpolation_along(tied, 10.0), (60.0, tied[0], tied[1], False))
        self.assertEqual(analyze.interpolation_along(points, 20.001), (None, None, None, False))
        self.assertEqual(analyze.interpolation_along(points[:1], 10.0), (60.0, points[0], points[0], False))

    def test_louder_at_equal_speed_but_quieter_at_equal_thrust(self):
        # 2 dB louder at every speed, but at a thrust the base reaches only at 1.22 times the speed,
        # where its sound has grown more: quieter there, and it draws less power; at equal power it
        # turns as fast as the base, so 2 dB louder and 50 % stronger.
        headlines = self.comparison["headlines"]
        self.assertEqual(self.comparison["axes"], ["thrust_g", "power_w", "rpm"])
        self.assertTrue(headlines["rpm"]["words"].startswith("At equal speed (3,000 to 7,000 RPM, 9 points): 2.0 dB(A) "
                                                             "louder on the microphones' mean (from +2.0 to +2.0), 50.0 "
                                                             "% more thrust"), headlines["rpm"]["words"])
        self.assertRegex(headlines["thrust_g"]["words"], r"^At equal thrust \([0-9.]+ to [0-9.]+ g, 6 points\): [0-9.]+ "
                                                         r"dB\(A\) quieter on the microphones' mean .*: quieter and more "
                                                         r"efficient\.$")
        self.assertTrue(headlines["power_w"]["words"].endswith(": louder but stronger."), headlines["power_w"]["words"])
        for axis, sign in (("rpm", "above"), ("thrust_g", "below"), ("power_w", "above")):
            verdict = analyze.verdict_of(self.comparison, axis, "a_weighted_db", analyze.MEAN_POSITION)
            self.assertEqual(verdict["sign"], sign, axis)
        verdict = analyze.verdict_of(self.comparison, "rpm", "a_weighted_db", analyze.MEAN_POSITION)
        self.assertLess(abs(verdict["mean_delta"] - 2.0), 0.01)
        # The size of it, so that a change to the matching shows: at equal thrust 0.28 dB(A) quieter
        # on the microphones' mean, worked out again by hand at 11.825 g to 71.676 dB; at equal speed
        # the power is the same to the converter's last step, so the same at every point.
        verdict = analyze.verdict_of(self.comparison, "thrust_g", "a_weighted_db", analyze.MEAN_POSITION)
        self.assertLess(abs(verdict["mean_delta"] + 0.283), 0.01)
        self.assertEqual(headlines["thrust_g"]["words"],
                         "At equal thrust (6.7 to 22.4 g, 6 points): 0.3 dB(A) quieter on the microphones' mean (from "
                         "-0.2 to -0.3), and 41.0 % less electrical power (from -36.7 to -43.5 %): quieter and more "
                         "efficient.")
        self.assertEqual(headlines["rpm"]["words"],
                         "At equal speed (3,000 to 7,000 RPM, 9 points): 2.0 dB(A) louder on the microphones' mean (from "
                         "+2.0 to +2.0), 50.0 % more thrust (from +49.9 to +50.0 %) and the same electrical power at "
                         "every point.")
        self.assertEqual(headlines["thrust_g"]["short"], "-0.3 dB(A), -41.0 % W")
        # Above 18 kHz both are as quiet, the deltas a few hundredths: never -0.0 nor +0.0.
        for axis in ("thrust_g", "power_w", "rpm"):
            self.assertNotRegex(headlines[axis]["above_18khz"], r"[-+]0\.0\b")
        # The headlines in the report, each with its line above 18 kHz, where both are as quiet.
        section = section_of(section_of(self.report, f"## `{self.made.id}`"), "### Which is louder")
        for axis in ("thrust_g", "power_w", "rpm"):
            self.assertIn(f"\n- {headlines[axis]['words']} Above 18 kHz: ", section)

    def test_the_tones_at_equal_speed(self):
        # The fake raises each of its tones 2 dB with the rest of the sound: at equal speed each tone's
        # delta is 2 dB, the base's read at the same order of its own speed.
        for name in ("shaft", "BPF", "2×BPF", "electrical"):
            for position in analyze.POSITIONS:
                rows = self.rows("rpm", f"tone_{name}_db", position)
                self.assertEqual(len(rows), 9, (name, position))
                for row in rows:
                    self.assertLess(abs(row["delta"] - 2.0), 0.01, (name, position, row["target_rpm"]))

    def test_a_base_whose_thrust_turns_back(self):
        # The base's thrust at 7,000 RPM made 14/24.5 of itself, 13.8 g, below its 6,500 RPM point's
        # 20.8 g, as a blade flexing at the top of its sweep turns back: from 13.8 to 20.8 g two
        # stretches of the base hold a thrust, so the test's points at 15.0 and 18.5 g have no base
        # value there, never a blend of two points far apart in speed, and a note says where it falls.
        real = analyze.dwell_load

        def turned(experiment, row, quantity):
            value = real(experiment, row, quantity)
            if (experiment is self.base_experiment and quantity == "thrust_g" and row.target_rpm == 7000.0
                    and value is not None):
                return value * 14.0 / 24.5
            return value

        with mock.patch.object(analyze, "dwell_load", turned):
            comparison = analyze.compare_with_base(self.experiment, self.base_experiment, self.outcome["points"])
        rows = [row for row in comparison["rows"] if (row["axis"], row["quantity"], row["position"]) ==
                ("thrust_g", "a_weighted_db", analyze.MEAN_POSITION)]
        self.assertEqual([row["note"] for row in rows], [""] * 3 + [analyze.BASE_TURNS_BACK] * 2 + [analyze.NO_BASE] * 4)
        self.assertTrue(comparison["headlines"]["thrust_g"]["words"].startswith("At equal thrust (6.7 to 11.8 g, 3 "
                                                                                "points): "))
        self.assertIn(f"the base {self.base.id}'s thrust falls as its speed rises, from 6500 to 7000 RPM: a point whose "
                      "thrust two stretches of the base hold, at two speeds, has no base value there (base_turns_back)",
                      comparison["notes"])
        # Along the speed nothing moves but the base's thrust itself: deltas.csv's very levels still.
        self.assertEqual([row for row in comparison["rows"] if row["axis"] == "rpm" and row["quantity"] != "thrust_g"],
                         [row for row in self.comparison["rows"]
                          if row["axis"] == "rpm" and row["quantity"] != "thrust_g"])

    def test_every_section_and_chart_is_drawn_and_linked(self):
        made = section_of(self.report, f"## `{self.made.id}`")
        order = ["### Against the base", "### Which is louder", "### Loudness against thrust and power",
                 "### Sound per frequency", "### Spectra per point", "### The loudest point"]
        places = [made.index(f"\n{heading}\n") for heading in order]
        self.assertEqual(places, sorted(places))
        links = [link for link in image_links(made)]
        kinds = [re.sub(r"^charts/.*_[0-9]{2,}_", "", link) for link in links]
        for kind in ("level_against_thrust.svg", "level_against_power.svg", "grams_per_watt_against_thrust.svg",
                     "above_18khz_against_speed.svg", "bpf_against_speed.svg", "third_octave_map.svg",
                     "band_deltas_at_equal_speed.svg", "band_deltas_at_equal_thrust.svg"):
            self.assertEqual(kinds.count(kind), 1, kind)
        self.assertEqual(kinds.count("point_spectrum.svg"), len(self.outcome["points"]))
        charts = chart_files(self.out)
        for link in links:
            self.assertIn(link[len("charts/"):], charts)
        # Every point's comparison, folded with its summary; the verdicts' table not.
        self.assertIn("\n\n<details>\n<summary>Each point against the base: 9 rows</summary>\n\n| Target (RPM) |", made)
        header, alignments, rows = table_after(made, "Every verdict: each level along each axis, at each microphone and "
                                                     "at their mean, over the points the base covers.")
        self.assertEqual(header, ["Axis", "Level", "Microphone", "Points", "Range", "Mean Δ (dB)", "Least Δ (dB)",
                                  "Greatest Δ (dB)", "Verdict"])
        self.assertIn("\n|---|---|---|---:|---|---:|---:|---:|---|\n", made)
        self.assertEqual(len(rows), 3 * 3 * 4)
        self.assertEqual(rows[3], ["equal thrust", "A-weighted", "mean", "6", "6.7 to 22.4 g", "-0.28", "-0.33", "-0.25",
                                   "quieter"])
        header, _, rows = table_after(made, "<summary>Each point against the base: 9 rows</summary>")
        self.assertEqual(header, ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Power (W)", "dB(A), mean",
                                  "Base at equal thrust", "Δ (dB)", "Base at equal electrical power", "Δ (dB)",
                                  "Base at equal speed", "Δ (dB)", "Δ electrical power at equal thrust (%)",
                                  "Δ g/W less idle at equal thrust (%)", "Δ speed at equal thrust (RPM)",
                                  "Δ thrust at equal electrical power (%)", "Δ g/W less idle at equal electrical power (%)",
                                  "Δ speed at equal electrical power (RPM)", "Δ thrust at equal speed (%)",
                                  "Δ electrical power at equal speed (%)", "Δ g/W less idle at equal speed (%)"])
        self.assertEqual(rows[0], ["3000", "3000", "6.65", "1.43", "69.08", "69.33", "-0.25", "67.08", "2.00", "67.08",
                                   "2.00", "-36.7", "82.0", "-665", "50.0", "50.0", "0", "50.0", "0.0", "50.0"])
        self.assertEqual(rows[8], ["7000", "7000", "36.21", "12.73", "78.80", "no base", "–", "76.80", "2.00", "76.80",
                                   "2.00", "–", "–", "–", "50.0", "50.0", "0", "50.0", "0.0", "50.0"])
        # Past the base's thrust, from 6,000 RPM on, no base at equal thrust.
        self.assertEqual([row[5] for row in rows[6:]], ["no base"] * 3)
        # The level above 18 kHz's caption and the spectra's words carry the microphones' caution, and
        # the words of the bands the rough ones' and how a point's bands add up.
        caution = ("The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz "
                   "reads low, by an amount the part does not specify: set propeller against propeller at one "
                   "microphone, both meet the same response.")
        loudness = section_of(made, "### Loudness against thrust and power")
        above = [line for line in loudness.split("\n") if line.startswith("**The level above 18 kHz against speed.**")]
        self.assertEqual(len(above), 1)
        self.assertIn(caution, above[0])
        # Each chart's points joined as its lines are drawn, in the order of their targets.
        self.assertEqual(loudness.count("each settled point the mean of its dwells, its legs and sweeps pooled, joined "
                                        "in the order of their target speeds"), 5)
        rough = ("The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read "
                 "roughly.")
        for heading in ("### Sound per frequency", "### Spectra per point"):
            part = section_of(made, heading)
            self.assertIn(rough, part, heading)
            self.assertIn(analyze.POINT_BANDS_WORDS, part, heading)
        self.assertIn("the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does "
                      "not specify", section_of(made, "### Spectra per point"))
        sound = section_of(made, "### Sound per frequency")
        self.assertIn("so that each window's bands add up, by energy, to its A-weighted level.", sound)
        self.assertNotIn("a point's bands add up", sound)
        # Each delta map's caption: a cell with no base value hatched, and why an A-weighted delta is not
        # an unweighted one.
        self.assertIn("; a cell with no base value, outside its range, hatched. An A-weighted delta equals the "
                      "unweighted one only where the sound sits at the same frequencies on both sides", sound)
        self.assertIn("; a cell with no base value, outside its range or where its thrust turns back, hatched.", sound)
        self.assertNotIn("as the weighting cancels at one frequency", sound)
        # And each delta map hatched as its caption says: its SVG holds the hatching's pattern.
        hatched = [name for name in chart_files(self.out) if "_band_deltas_at_equal_" in name]
        self.assertEqual(len(hatched), 2)
        for name in hatched:
            self.assertIn("<pattern ", chart_files(self.out)[name], name)
        # The spectra per point, folded, a chart each, the base's point dotted.
        self.assertIn("\n<details>\n<summary>Spectra per point: 9 charts</summary>\n\n", made)
        self.assertIn("; dotted, the base's point of 4000 RPM, 4,000 RPM measured, +0.0 %.", made)
        # The base, which has none of its own: its charts and spectra, no comparison.
        base = section_of(self.report, f"## `{self.base.id}`")
        self.assertNotIn("\n### Which is louder\n", base)
        self.assertIn("\n### Loudness against thrust and power\n", base)
        self.assertNotIn("band_deltas", base)
        self.assertNotIn("dotted", section_of(base, "### Spectra per point"))

    def test_the_new_column(self):
        header, _, rows = table_after(self.report, "## Experiments")
        self.assertEqual(header[-1], "At equal thrust")
        cells = {held_text(re.fullmatch(r"\[(.+)\]\(#.+\)", row[0]).group(1), in_table=True): row[-1] for row in rows}
        self.assertEqual(cells[self.base.id], "—")
        self.assertEqual(cells[self.made.id], self.comparison["headlines"]["thrust_g"]["short"])
        self.assertRegex(cells[self.made.id], r"^-[0-9]+\.[0-9] dB\(A\), -[0-9]+\.[0-9] % W$")

    def test_each_new_csv_s_header_and_rows(self):
        bands = ["z_" + nominal for nominal in analyze.THIRD_OCTAVE_NOMINAL] + ["a_" + nominal
                                                                              for nominal in analyze.THIRD_OCTAVE_NOMINAL]
        header, rows = csv_rows(self.out, "bands.csv")
        self.assertEqual(header, ["experiment", "sweep", "attempt", "leg", "index", "kind", "target_rpm", "rpm", "flags",
                                  "position", "a_weighted_db", "unweighted_db", "above_18khz_db"] + bands
                         + ["record_id", "file"])
        # Every recorded window at every microphone: each silence and each dwell, two sweeps of nine;
        # the last two columns a loose file's alone.
        recorded = sum(1 for window in self.made.windows if window.records())
        self.assertEqual(len(rows), 2 * recorded * 3)
        self.assertTrue(all(row["record_id"] == "" and row["file"] == "" for row in rows))
        silences = [row for row in rows if row["kind"] in analyze.SILENCES]
        self.assertTrue(silences and all(row["rpm"] == "" and row["z_1000"] != "" for row in silences))
        # Each A-weighted level the file's own less its offset, as recordings.csv writes it.
        _, recordings = csv_rows(self.out, "recordings.csv")
        own = {(row["experiment"], row["position"], row["window"]): row["a_weighted_less_offset_db"]
               for row in recordings}
        dwell = [row for row in rows if row["experiment"] == self.made.id and row["kind"] == "dwell"][0]
        label = analyze.window_label("dwell", 1, 1, dwell["leg"], int(dwell["index"]), float(dwell["target_rpm"]))
        self.assertEqual(dwell["a_weighted_db"], own[(self.made.id, dwell["position"], label)])
        header, rows = csv_rows(self.out, "point_bands.csv")
        self.assertEqual(header, ["experiment", "target_rpm", "rpm", "thrust_g", "power_w", "grams_per_watt", "position",
                                  "a_weighted_db", "unweighted_db", "above_18khz_db"] + bands
                         + [f"tone_{name}_db" for name in analyze.TONE_NAMES])
        self.assertEqual(len(rows), 2 * 9 * 3)
        made = [row for row in rows if row["experiment"] == self.made.id]
        self.assertTrue(all(row["tone_BPF_db"] != "" and row["tone_2×shaft_db"] == "" for row in made))
        header, rows = csv_rows(self.out, "point_spectra.csv")
        self.assertEqual(header, ["experiment", "target_rpm", "rpm", "position", "frequency_hz", "level_db",
                                  "base_target_rpm", "base_rpm", "base_level_db"])
        # From the band holding 20 Hz to the one holding 24 kHz, the Nyquist frequency at 48 kHz.
        bands_drawn = len(analyze.map_bands(range(analyze.MAP_BAND_NUMBERS.start, 111))[0])
        self.assertEqual(len(rows), 2 * 9 * 3 * bands_drawn)
        frequencies = [float(row["frequency_hz"]) for row in rows[:bands_drawn]]
        self.assertTrue(frequencies[0] < 20.6 and 23_600 < frequencies[-1] < 24_400, (frequencies[0], frequencies[-1]))
        # The base's point beside each of the test's, at its own speed; none beside the base's own.
        self.assertTrue(all(row["base_target_rpm"] == row["target_rpm"] and row["base_level_db"] != ""
                            for row in rows if row["experiment"] == self.made.id))
        self.assertTrue(all(row["base_target_rpm"] == "" for row in rows if row["experiment"] == self.base.id))
        header, rows = csv_rows(self.out, "comparisons.csv")
        self.assertEqual(header, ["experiment", "base", "axis", "target_rpm", "rpm", "x", "quantity", "position", "value",
                                  "base_value", "delta", "delta_percent", "note"])
        # Per point and axis: three levels at three microphones and their mean, 62 bands and 7 tones at
        # each microphone, three loads, and the wake and its loading ratio.
        self.assertEqual(len(rows), 9 * 3 * (3 * 4 + 62 * 3 + 7 * 3 + 3 + 2))
        loads = [row for row in rows if row["position"] == ""]
        self.assertTrue(loads and all(row["delta_percent"] != "" or row["note"] == "no_base" for row in loads))
        self.assertTrue(all(row["delta_percent"] == "" for row in rows if row["position"] != ""))
        header, rows = csv_rows(self.out, "verdicts.csv")
        self.assertEqual(header, ["experiment", "base", "axis", "quantity", "position", "points", "x_low", "x_high",
                                  "mean_delta", "least_delta", "greatest_delta", "scatter_known", "words"])
        self.assertEqual(len(rows), 3 * 3 * 4)
        self.assertEqual({row["scatter_known"] for row in rows if row["quantity"] != "above_18khz_db"}, {"yes"})
        # Above 18 kHz both lie at their rooms' floors, the fake's sound reaching 15 kHz: no verdict.
        above = [row for row in rows if row["quantity"] == "above_18khz_db"]
        self.assertEqual(len(above), 3 * 4)
        self.assertEqual({(row["points"], row["scatter_known"], row["words"]) for row in above},
                         {("0", "", "not compared: both lie within 3 dB of their rooms' floors at every point, neither "
                                    "with a level of its own")})
        # A row's numbers, the equal-thrust A-weighted mean's: the words exactly, the numbers to 1e-9.
        mean = [row for row in rows if (row["axis"], row["quantity"], row["position"]) ==
                ("thrust_g", "a_weighted_db", analyze.MEAN_POSITION)]
        self.assertEqual(len(mean), 1)
        self.assertEqual([mean[0][name] for name in ("experiment", "base", "points", "scatter_known", "words")],
                         [self.made.id, self.base.id, "6", "yes", "quieter"])
        for name, expected in (("x_low", 6.650709524836804), ("x_high", 22.362420868609526),
                               ("mean_delta", -0.28282259208504), ("least_delta", -0.32945656253541244),
                               ("greatest_delta", -0.24959174426143704)):
            self.assertAlmostEqual(float(mean[0][name]), expected, delta=1e-9, msg=name)
        # Each row's level among the comparisons: equal at equal speed to the point's own bands, at
        # 1 kHz, the eighteenth band, unweighted and A-weighted, the mean of its dwells'.
        _, compared = csv_rows(self.out, "comparisons.csv")
        for point in self.outcome["points"]:
            for position in analyze.POSITIONS:
                for prefix, member in (("z", "z_bands_db"), ("a", "a_bands_db")):
                    found = [row for row in compared if (row["axis"], row["quantity"], row["position"], row["target_rpm"])
                             == ("rpm", f"{prefix}_1000", position, repr(point["target_rpm"]))]
                    self.assertEqual(len(found), 1)
                    self.assertEqual(float(found[0]["value"]), float(point["positions"][position][member][17]))
                    # Its experiment, its base and its speed, the point's mean.
                    self.assertEqual((found[0]["experiment"], found[0]["base"], float(found[0]["rpm"])),
                                     (self.made.id, self.base.id, point["rpm"]))

    def test_the_base_given_first(self):
        # A folder's listing sorted puts the base first: the same verdicts and comparisons, whichever
        # comes first.
        out = os.path.join(self.folder, "base_first")
        run_main([self.base.folder, self.made.folder, "--out", out])
        for name in ("verdicts.csv", "comparisons.csv"):
            _, first = csv_rows(out, name)
            _, second = csv_rows(self.out, name)
            self.assertEqual(len(first), len(second), name)
            self.assertEqual(first, second, name)

    def test_analysis_json_members(self):
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = {entry["summary"]["experiment"]: entry for entry in json.load(file)["experiments"]}
        comparisons = document[self.made.id]["comparisons"]
        self.assertEqual(list(comparisons), ["base", "compared", "why", "positions", "axes", "notes"])
        self.assertEqual((comparisons["base"], comparisons["compared"], comparisons["why"]), (self.base.id, True, None))
        self.assertEqual(comparisons["positions"], list(analyze.POSITIONS))
        self.assertEqual(list(comparisons["axes"]), ["thrust_g", "power_w", "rpm"])
        axis = comparisons["axes"]["thrust_g"]
        self.assertEqual(list(axis), ["headline", "above_18khz", "short", "verdicts", "loads"])
        self.assertEqual(axis["headline"], self.comparison["headlines"]["thrust_g"]["words"])
        self.assertEqual(len(axis["verdicts"]), 3 * 4)
        # Every axis its twelve verdicts, the three levels at three microphones and their mean, and its
        # three loads, each with its headline.
        for name, each in comparisons["axes"].items():
            self.assertEqual(len(each["verdicts"]), 3 * 4, name)
            self.assertEqual([load["quantity"] for load in each["loads"]], list(analyze.COMPARED_LOADS[name]), name)
            self.assertEqual(each["headline"], self.comparison["headlines"][name]["words"], name)
            self.assertEqual(each["above_18khz"], self.comparison["headlines"][name]["above_18khz"], name)
        self.assertEqual(list(axis["verdicts"][0]), ["quantity", "position", "words", "verdict"])
        self.assertEqual(list(axis["verdicts"][0]["verdict"]), ["points", "x_low", "x_high", "mean_delta", "least_delta",
                                                                "greatest_delta", "scatter_known", "one_sweep", "sign",
                                                                "bound", "floor_points"])
        self.assertEqual([load["quantity"] for load in axis["loads"]], ["power_w", "grams_per_watt", "rpm"])
        # A load's percentages its numbers alone, its sign and scatter its verdict's in its unit.
        self.assertEqual(list(axis["loads"][0]["percent"]), ["points", "x_low", "x_high", "mean_delta", "least_delta",
                                                             "greatest_delta"])
        self.assertEqual(axis["loads"][0]["verdict"]["sign"], "below")
        self.assertIsNone(document[self.base.id]["comparisons"])
        bands = document[self.made.id]["bands"]
        self.assertEqual(len(bands), 31)
        self.assertEqual(bands[17], {"nominal_hz": 1000.0, "centre_hz": 1000.0})
        self.assertAlmostEqual(bands[2]["centre_hz"], 31.6228, delta=1e-4)

    def test_a_settled_dwell_without_a_window_keeps_its_level(self):
        # points.csv gives sweep 1's 4,000 RPM dwell a speed and levels but no window: it has no file,
        # and its level is points.csv's, as deltas.csv counts it, so that the comparisons at equal
        # speed are deltas.csv's to the last digit still.
        folder = self.copy_of(self.made, "no_window")

        def without_a_window(row):
            if row["kind"] == "dwell" and row["sweep"] == "1" and row["leg"] == "up" and row["index"] == "2":
                row["start_us"] = ""
                row["end_us"] = ""

        rewrite_points(folder, without_a_window)
        out = os.path.join(self.folder, "no_window_report")
        run_main([folder, self.base.folder, "--out", out])
        _, deltas = csv_rows(out, "deltas.csv")
        _, compared = csv_rows(out, "comparisons.csv")
        for position in analyze.POSITIONS:
            expected = [(row["target_rpm"], row["rpm"], row["value"], row["base_value"], row["delta"])
                        for row in deltas
                        if row["quantity"] == f"sound_{position}_dba" and row["experiment"] == self.made.id]
            found = [(row["target_rpm"], row["x"], row["value"], row["base_value"], row["delta"])
                     for row in compared if (row["axis"], row["quantity"], row["position"]) == ("rpm", "a_weighted_db",
                                                                                               position)]
            self.assertEqual(len(expected), 9)
            self.assertEqual(found, expected, position)
        # The dwell itself: its level, no file, no bands.
        _, bands = csv_rows(out, "bands.csv")
        self.assertEqual([row for row in bands if row["experiment"] == self.made.id and row["sweep"] == "1"
                          and row["leg"] == "up" and row["index"] == "2"], [])

    def test_no_nan_or_infinity_anywhere(self):
        # A copy whose dwell at 4,000 RPM holds zeros at the top microphone: no level and bands of no
        # power there, an empty cell and a null each, never NaN or an infinity; its point's mean from
        # the other sweep's dwell alone.
        folder = self.copy_of(self.made, "zeros")
        path = os.path.join(folder, "audio", "sweep1_up_02_top.wav")
        frames = (os.path.getsize(path) - 512) // 3
        fake_experiment.write_audio(path, numpy.zeros(frames, dtype=numpy.int64))
        out = os.path.join(self.folder, "zeros_report")
        run_main([folder, self.base.folder, "--out", out])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            text = file.read()

        def refuse(word):
            raise ValueError(word)

        json.loads(text, parse_constant=refuse)
        for name in sorted(os.listdir(out)):
            if name.endswith(".csv"):
                numbers, bad = finite_cells(os.path.join(out, name))
                self.assertEqual(bad, [], name)
        self.assertIsNone(re.search(r"\b(nan|NaN|inf|Infinity)\b", report_of(out)))
        _, rows = csv_rows(out, "bands.csv")
        silent = [row for row in rows if row["experiment"] == self.made.id and row["position"] == "top"
                  and row["sweep"] == "1" and row["leg"] == "up" and row["index"] == "2"]
        self.assertEqual(len(silent), 1)
        self.assertEqual([silent[0][column] for column in ("unweighted_db", "above_18khz_db", "z_1000", "a_1000")],
                         ["", "", "", ""])
        # Its A-weighted level as the charts take it: the file gives none, so points.csv's.
        self.assertNotEqual(silent[0]["a_weighted_db"], "")
        _, rows = csv_rows(out, "point_bands.csv")
        point = [row for row in rows if row["experiment"] == self.made.id and row["position"] == "top"
                 and row["target_rpm"] == "4000.0"][0]
        self.assertNotEqual(point["z_1000"], "")

    def test_the_seven_files_the_same_with_the_comparisons_or_without(self):
        # The analyzer's earlier seven tables, written once as it runs and once with the bands, the
        # points and the comparisons left out, are the same to the byte.
        with_them = os.path.join(self.folder, "with_comparisons")
        analyze.write_outputs(analyze.analyze([self.made.folder, self.base.folder]), with_them)
        without_them = os.path.join(self.folder, "without_comparisons")
        def not_compared(experiment, base_experiment, points):
            return {"base": base_experiment.id, "compared": False, "why": "left out", "axes": [], "positions": [],
                    "rows": [], "verdicts": [], "loads": [], "headlines": {}, "notes": []}

        # Each window's acoustics left out: its rows keep none, whatever the orders read at.
        with mock.patch.object(analyze, "window_acoustics", lambda experiment, orders=None: None), \
                mock.patch.object(analyze, "compare_with_base", not_compared):
            analyze.write_outputs(analyze.analyze([self.made.folder, self.base.folder]), without_them)
        for name in ("points.csv", "deltas.csv", "experiments.csv", "check.csv", "recordings.csv", "tones.csv",
                     "loudest_spectra.csv"):
            with open(os.path.join(with_them, name), "rb") as first, open(os.path.join(without_them, name), "rb") as second:
                self.assertEqual(first.read(), second.read(), name)

    def test_the_a_weighted_bands_add_up_to_the_recording_s_level(self):
        # Every recording of both experiments, the silences among them: its A-weighted bands, summed by
        # energy, within BAND_SUM_TOLERANCE_DB of its own A-weighted level, less its offset as they are.
        checked = 0
        for experiment, outcome in ((self.experiment, self.outcome), (self.base_experiment, self.base_outcome)):
            levels = {record["file"]: record["a_weighted_db"] - record["offset_db"] for record in outcome["recordings"]}
            for row in experiment.rows:
                for entry in row.acoustics.values():
                    if entry["a_bands_db"] is None:
                        continue
                    total = energy_sum_db(entry["a_bands_db"].tolist())
                    self.assertLess(abs(total - levels[entry["file"]]), BAND_SUM_TOLERANCE_DB, (row.label, entry["file"]))
                    checked += 1
        self.assertEqual(checked, 2 * sum(1 for window in self.made.windows if window.records()) * 3)

    def test_the_noise_map_takes_each_window_s_bands_as_read(self):
        # Each column of the noise map the window's 1/24-octave bands as window_acoustics read them,
        # its first 240, the very numbers band_levels gives of the file's spectrum.
        noise = self.outcome["noise_map"]
        for number, column in enumerate(noise["columns"]):
            for position in analyze.POSITIONS:
                name = analyze.file_for(self.experiment, column["row"], position)
                spectrum, _ = analyze.file_spectrum(self.experiment, name, position)
                numpy.testing.assert_array_equal(noise["levels"][position][:, number],
                                                 analyze.band_levels(spectrum, spectrum["offset_db"]))
        # And past 20 kHz, the bands of the point's spectrum to the Nyquist frequency.
        entry = noise["columns"][3]["row"].acoustics["top"]
        self.assertEqual(len(entry["spectrum_db"]), len(analyze.map_bands()[0]) + 6)

    def test_each_file_is_read_once(self):
        # Every microphone's file read once, its levels and its Welch power shared by the check, the
        # loudest point, the noise map, the bands and the comparisons; the vibration's none here.
        reads = []
        read = analyze.Folder.read

        def counted(files, name):
            reads.append((files.path, name))
            return read(files, name)

        with mock.patch.object(analyze.Folder, "read", counted):
            analysis = analyze.analyze([self.made.folder, self.base.folder])
        audio = [entry for entry in reads if entry[1].startswith("audio/")]
        self.assertEqual(len(audio), len(set(audio)))
        self.assertEqual(len(audio), 2 * sum(1 for window in self.made.windows if window.records()) * 3)
        # Each reading let go once the analysis is done.
        self.assertTrue(all(experiment.sound_readings == {} for experiment, _ in analysis.experiments))

    def test_each_reading_let_go_once_no_step_reads_it(self):
        # The base given first, as a sorted folder listing puts it: the test is read first all the
        # same, so that once the base is read too, its loudest point's dwell is found among the base's
        # readings and the base's are let go at once. After the test's files: its loudest dwell's
        # three readings alone, kept for its loudest point; after the base's, none of either.
        held = []
        release = analyze.release_readings

        def recorded(experiments, read, waiting):
            release(experiments, read, waiting)
            held.append({experiment.id: len(experiment.sound_readings) for experiment in experiments})

        with mock.patch.object(analyze, "release_readings", recorded):
            analysis = analyze.analyze([self.base.folder, self.made.folder])
        self.assertEqual(held, [{self.base.id: 0, self.made.id: 3}, {self.base.id: 0, self.made.id: 0}])
        self.assertEqual([experiment.id for experiment in analyze.check_order([self.base_experiment, self.experiment])],
                         [self.made.id, self.base.id])
        # Each loudest point found all the same, the test's against the base's dwell at its speed.
        outcomes = {experiment.id: outcome for experiment, outcome in analysis.experiments}
        self.assertEqual(outcomes[self.made.id]["loudest_point"]["base"]["experiment"], self.base.id)
        self.assertIsNone(outcomes[self.base.id]["loudest_point"]["base"])


class ComparisonShapes(Temporary):
    """**The comparisons and the report in every other shape**: a baseline compared at equal speed
    alone, a dry run not at all, one microphone, one sweep, no base, a run of its silences alone,
    and three experiments with their baseline drawn together, a dry run left out."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.setup = quiet_setup(tones_db=TONES_DB)
        cls.baseline = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(cls.setup))
        cls.propeller = fake_experiment.make_experiment(cls.folder, a_later_propeller(cls.setup, "p08a", 0))

    def test_a_baseline_is_compared_at_equal_speed_only(self):
        # The propeller against the baseline, and the baseline against the propeller: the speed alone,
        # and the words say why.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "on_a_baseline"), a_later_propeller(
            self.setup, "p09b", 1, base=self.baseline.id))
        for experiment_folder, base_folder, whose in ((made.folder, self.baseline.folder, f"the base {self.baseline.id} is"),
                                                      (self.baseline.folder, self.propeller.folder, "this experiment is")):
            analysis = analyze.analyze([experiment_folder, base_folder])
            experiment, outcome = analysis.experiments[0]
            comparison = analyze.compare_with_base(experiment, analysis.experiments[1][0], outcome["points"])
            self.assertEqual(comparison["axes"], ["rpm"])
            self.assertEqual({row["axis"] for row in comparison["rows"]}, {"rpm"})
            self.assertEqual(list(comparison["headlines"]), ["rpm"])
            # The note names which is the baseline, the base or this experiment.
            self.assertIn(f"{whose} a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at "
                          "a speed is the drive's, a background", comparison["notes"])
        # Each tone by its order of the shaft: the baseline, which has no blades, read at the
        # propeller's 3 × BPF, 4 × BPF and 5 × BPF, the shaft's sixth, eighth and tenth orders, which
        # its own tones do not list, each at its settled dwell's own measured speed, when its windows
        # were read; none at a dwell that is not settled.
        unsettled = fake_experiment.make_experiment(os.path.join(self.folder, "unsettled_baseline"), dataclasses.replace(
            fake_experiment.baseline_setup(self.setup), flags={(1, "up", 2): "unsettled"}))
        analysis = analyze.analyze([made.folder, unsettled.folder])
        experiment, outcome = analysis.experiments[0]
        baseline = analysis.experiments[1][0]
        third = [row for row in outcome["comparison"]["rows"] if row["quantity"] == "tone_3×BPF_db"]
        self.assertTrue(third and all(row["base_value"] is not None for row in third[:-1]))
        checked = 0
        for row in baseline.rows:
            entry = row.acoustics.get("bottom")
            if row.kind != "dwell" or entry is None:
                continue
            if not analyze.is_settled(row):
                self.assertEqual(entry["tones_db"], {}, row.label)
                checked += 1
                continue
            speed = analyze.chart_value(row, "rpm", baseline)
            spectrum, _ = analyze.file_spectrum(baseline, entry["file"], "bottom")
            for order in (6, 8, 10):
                expected = analyze.tone_level(spectrum["frequencies_hz"], spectrum["levels_db"], order * speed / 60.0)
                self.assertEqual(entry["tones_db"][order], expected, (row.label, order))
                checked += 1
        self.assertEqual(checked, 1 + 3 * 8)
        out = os.path.join(self.folder, "on_a_baseline_report")
        run_main([made.folder, self.baseline.folder, "--out", out])
        section = section_of(section_of(report_of(out), f"## `{made.id}`"), "### Which is louder")
        self.assertIn("As the base, `2026-12-06_1420_base01`, is a baseline, the two are compared at equal speed only: a "
                      "baseline makes no thrust, and its sound at a speed is the drive's, a background.", section)
        self.assertEqual(section.count("\n- At equal "), 1)
        # Against a baseline, whose thrust is the cell's noise, the loads in their own units, never
        # in % of its near nothing, in the headline and in each point's row.
        headline = outcome["comparison"]["headlines"]["rpm"]["words"]
        self.assertRegex(headline, r", [0-9.]+ g more thrust \(from \+[0-9.]+ to \+[0-9.]+ g\) and [0-9.]+ W more "
                                   r"electrical power \(from \+[0-9.]+ to \+[0-9.]+ W\)\.")
        self.assertNotIn("%", headline)
        self.assertIn("\n| equal speed | A-weighted | mean | 9 | 3,000 to 7,000 RPM | ", section)
        header, _, rows = table_after(section, "<summary>Each point against the base: 9 rows</summary>")
        self.assertEqual(header, ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Power (W)", "dB(A), mean",
                                  "Base at equal speed", "Δ (dB)", "Δ thrust at equal speed (g)",
                                  "Δ electrical power at equal speed (W)",
                                  "Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W)"])
        _, compared = csv_rows(out, "comparisons.csv")
        thrusts = [row for row in compared if row["experiment"] == made.id and row["quantity"] == "thrust_g"]
        self.assertEqual([row[-3] for row in rows], [f"{float(entry['delta']):.2f}" for entry in thrusts])
        # Along the speed alone the base is drawn; at equal thrust and power the caption says why not.
        loudness = section_of(section_of(report_of(out), f"## `{made.id}`"), "### Loudness against thrust and power")
        self.assertEqual(loudness.count("The base is not set against this axis, so it is not drawn."), 3)
        self.assertEqual(loudness.count("as a thin grey line without markers"), 2)
        # The baseline's own section draws nothing against thrust, its cell's noise, and says why.
        own = section_of(section_of(report_of(out), f"## `{self.baseline.id}`"), "### Loudness against thrust and power")
        self.assertIn("\n\nNot drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.\n",
                      own)
        kinds = [re.sub(r"^charts/.*_[0-9]{2,}_", "", link) for link in image_links(own)]
        self.assertEqual(kinds, ["level_against_power.svg", "above_18khz_against_speed.svg"])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)["experiments"][0]["comparisons"]
        self.assertEqual(list(document["axes"]), ["rpm"])
        self.assertIsNone(document["axes"]["rpm"]["short"])

    def test_a_dry_run_is_not_compared(self):
        # A dry run against a propeller, and a propeller against a dry run: nothing turned, nothing
        # compared, one line in the report, no rows.
        dry = fake_experiment.make_experiment(os.path.join(self.folder, "dry"), a_later_propeller(
            self.setup, "p09b", 1, dry_run=True, base=self.propeller.id))
        against_dry = fake_experiment.make_experiment(os.path.join(self.folder, "against_dry"), a_later_propeller(
            self.setup, "p10c", 2, base=dry.id))
        out = os.path.join(self.folder, "dry_report")
        run_main([dry.folder, self.propeller.folder, against_dry.folder, "--out", out])
        report = report_of(out)
        for made, words in ((dry, "**Not compared:** This experiment is a dry run: nothing turned."),
                            (against_dry, f"**Not compared:** The base, `{dry.id}`, is a dry run: nothing turned.")):
            section = section_of(section_of(report, f"## `{made.id}`"), "### Which is louder")
            self.assertEqual(section, f"### Which is louder\n\n{words}\n")
        _, rows = csv_rows(out, "comparisons.csv")
        self.assertEqual(rows, [])
        _, rows = csv_rows(out, "verdicts.csv")
        self.assertEqual(rows, [])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            documents = {entry["summary"]["experiment"]: entry for entry in json.load(file)["experiments"]}
        self.assertEqual(documents[dry.id]["comparisons"]["why"], "this experiment is a dry run: nothing turned, so "
                                                                  "nothing is compared")
        self.assertFalse(documents[against_dry.id]["comparisons"]["compared"])
        self.assertEqual(documents[against_dry.id]["comparisons"]["why"], f"the base {dry.id} is a dry run: nothing "
                                                                          "turned, so nothing is compared")
        # A dry run's spectra per point carry no tone, and no base is drawn beside them.
        section = section_of(section_of(report, f"## `{dry.id}`"), "### Spectra per point")
        self.assertIn("A dry run: its speeds are simulated, so no tone is marked.", section)
        self.assertNotIn("dotted, the base", section)
        # Nor any tone read at a dry run's dwells, whose speeds are simulated.
        analysis = analyze.analyze([dry.folder, self.propeller.folder])
        self.assertEqual([row.acoustics["bottom"]["tones_db"] for row in analysis.experiments[0][0].rows
                          if row.kind == "dwell"], [{}] * 9)
        # Its loudness charts: none against its thrust, the cell's noise, and on each of the others
        # the base not drawn, the caption saying why; the propeller set against the dry run likewise,
        # every chart, along the speed too.
        not_drawn = "is not drawn: a dry run is set against nothing, as nothing turned."
        loudness = section_of(section_of(report, f"## `{dry.id}`"), "### Loudness against thrust and power")
        self.assertIn("\n\nNot drawn against thrust: a dry run turns nothing, so its cell reads only its own noise.\n",
                      loudness)
        kinds = [re.sub(r"^charts/.*_[0-9]{2,}_", "", link) for link in image_links(loudness)]
        self.assertEqual(kinds, ["level_against_power.svg", "above_18khz_against_speed.svg"])
        self.assertEqual(loudness.count(f"The base, `{self.propeller.id}`, {not_drawn}"), 2)
        loudness = section_of(section_of(report, f"## `{against_dry.id}`"), "### Loudness against thrust and power")
        self.assertEqual(loudness.count(f"The base, `{dry.id}`, {not_drawn}"), len(image_links(loudness)))
        self.assertEqual(len(image_links(loudness)), 5)
        self.assertNotIn("The base is not set against this axis", loudness)

    def test_one_microphone_one_sweep_and_the_level_above_18_khz(self):
        # The bottom microphone alone, one sweep each, a tone at 19.5 kHz 6 dB louder than the base's,
        # and a drive drawing 0.8 times the base's load current: the microphones' mean is the bottom's;
        # no scatter to judge by; above 18 kHz louder by the tone's 6 dB, less the noise beneath.
        base = fake_experiment.make_experiment(os.path.join(self.folder, "single"), dataclasses.replace(
            self.setup, ultrasound_db=60.0))
        made = fake_experiment.make_experiment(os.path.join(self.folder, "single"), a_later_propeller(
            self.setup, "p09b", 1, ultrasound_db=66.0, power_scale=0.8, base=base.id))
        out = os.path.join(self.folder, "single_report")
        run_main([made.folder, base.folder, "--out", out])
        analysis = analyze.analyze([made.folder, base.folder])
        experiment, outcome = analysis.experiments[0]
        comparison = outcome["comparison"]
        self.assertEqual(comparison["positions"], ["bottom"])
        for axis in comparison["axes"]:
            mean = [row for row in comparison["rows"] if (row["axis"], row["quantity"], row["position"]) ==
                    (axis, "a_weighted_db", analyze.MEAN_POSITION)]
            own = [row for row in comparison["rows"] if (row["axis"], row["quantity"], row["position"]) ==
                   (axis, "a_weighted_db", "bottom")]
            self.assertEqual([row["value"] for row in mean], [row["value"] for row in own])
            words = analyze.level_verdict_words(analyze.verdict_of(comparison, axis, "a_weighted_db", "bottom"))
            self.assertTrue(words.endswith("; one sweep, no scatter to judge by"), words)
            self.assertTrue(comparison["headlines"][axis]["words"].endswith(
                " With one sweep, there is no scatter to judge by."), axis)
        verdict = analyze.verdict_of(comparison, "rpm", "above_18khz_db", analyze.MEAN_POSITION)
        self.assertEqual(verdict["sign"], "above")
        self.assertLess(abs(verdict["mean_delta"] - 6.0), 0.1)
        self.assertTrue(comparison["headlines"]["rpm"]["above_18khz"].startswith("Above 18 kHz: louder by 6.0 dB"))
        # At equal speed the drive draws less: power and g/W apart, the thrust the same.
        power = analyze.load_verdict_of(comparison, "rpm", "power_w")
        self.assertEqual(power["verdict"]["sign"], "below")
        self.assertIn("% less electrical power", comparison["headlines"]["rpm"]["words"])
        # Each level's chart one panel, the bottom microphone's.
        report = report_of(out)
        self.assertIn("the microphones' mean is the energy mean of the levels at the bottom microphone, which both "
                      "have.", report)
        charts = analyze.Charts()
        figures, _ = kept_figures(self, analyze.loudness_markdown, experiment, outcome, analysis.experiments[1][0], charts)
        self.assertEqual([len(figure.axes) for figure in figures], [1, 1, 1, 1, 1])

    def test_the_microphones_either_side(self):
        # The base at the plane and bottom microphones, the test at all three: the microphones' mean over
        # the two both have, the note saying so; the top microphone's verdicts not compared, as the base
        # has no level there, and its bands and tones without a base at every point and axis.
        folder = os.path.join(self.folder, "microphones")
        base = fake_experiment.make_experiment(folder, dataclasses.replace(self.setup, microphones=("plane", "bottom")))
        made = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p09b", 1,
                                                                         microphones=analyze.POSITIONS, base=base.id))
        analysis = analyze.analyze([made.folder, base.folder])
        experiment, outcome = analysis.experiments[0]
        comparison = outcome["comparison"]
        self.assertEqual(comparison["positions"], ["plane", "bottom"])
        self.assertIsNone(comparison["mean_why"])
        self.assertIn(f"the base {base.id} has no settled dwell with a level at the top microphone(s): the "
                      "microphones' mean is taken over plane and bottom", comparison["notes"])
        for axis in comparison["axes"]:
            for quantity in analyze.COMPARED_LEVELS:
                positions = [entry["position"] for entry in comparison["verdicts"]
                             if (entry["axis"], entry["quantity"]) == (axis, quantity)]
                self.assertEqual(positions, ["top", "plane", "bottom", "mean"])
                top = analyze.verdict_entry(comparison, axis, quantity, "top")
                self.assertEqual((top["verdict"], top["why"]), (None, "the base has no level at this microphone"))
        # Its words in verdicts.csv and the report's table.
        self.assertEqual(analyze.level_verdict_words(None, why=top["why"]),
                         "not compared: the base has no level at this microphone")
        # The mean, each dwell's energy mean of its plane and bottom levels, a point's the mean of its
        # dwells'; each row's experiment, base and speed, the point's mean.
        means = [row for row in comparison["rows"] if (row["axis"], row["quantity"], row["position"]) ==
                 ("rpm", "a_weighted_db", analyze.MEAN_POSITION)]
        self.assertEqual(len(means), 9)
        for row in means:
            point = [point for point in outcome["points"] if point["target_rpm"] == row["target_rpm"]][0]
            dwells = []
            for dwell in point["rows"]:
                dwells.append(analyze.energy_mean_db([dwell.acoustics[position]["a_weighted_db"]
                                                      for position in ("plane", "bottom")]))
            self.assertAlmostEqual(row["value"], sum(dwells) / len(dwells), delta=1e-12)
            self.assertEqual((row["experiment"], row["base"], row["rpm"]), (made.id, base.id, point["rpm"]))
        top = [row for row in comparison["rows"]
               if row["position"] == "top" and row["quantity"] not in analyze.COMPARED_LEVELS]
        self.assertEqual(len(top), 3 * 9 * (62 + 7))
        self.assertEqual({row["note"] for row in top}, {analyze.NO_BASE})
        # Without a base, nothing.
        self.assertIsNone(analyze.compare_with_base(experiment, None, outcome["points"]))
        # The delta maps leave the top microphone out, as no band of it is set against the base, and
        # say so: a panel all hatching would read as a microphone never heard.
        figures, words = kept_figures(self, analyze.sound_per_frequency_markdown, experiment, outcome, analyze.Charts())
        self.assertEqual([[axes.get_title() for axes in figure.axes if axes.get_title()] for figure in figures],
                         [["top", "plane", "bottom"], ["plane", "bottom"], ["plane", "bottom"]])
        self.assertEqual(words.count("The top microphone has no band set against the base, so no panel."), 2)
        # No microphone in common, bottom against top: no mean, and the headlines say why.
        top_only = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p10c", 2, microphones=("top",)))
        bottom = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p11d", 3, base=top_only.id))
        analysis = analyze.analyze([bottom.folder, top_only.folder])
        comparison = analysis.experiments[0][1]["comparison"]
        self.assertIn("; the two have no microphone in common, so no mean.",
                      analyze.comparison_markdown(analysis.experiments[0][0], analysis.experiments[0][1],
                                                  analysis.experiments[1][0]))
        self.assertEqual((comparison["positions"], comparison["mean_why"]), ([], "the two have no microphone in common"))
        self.assertIsNone(analyze.verdict_entry(comparison, "thrust_g", "a_weighted_db", analyze.MEAN_POSITION))
        self.assertEqual(comparison["headlines"]["thrust_g"]["words"],
                         "At equal thrust: not compared, as the two have no microphone in common.")
        self.assertEqual(comparison["headlines"]["rpm"]["above_18khz"],
                         "Above 18 kHz: not compared, as the two have no microphone in common.")
        # A base whose microphones' offsets are unknown, its calibration no object: the note says each
        # difference carries that microphone's offset.
        unknown = self.copy_of(self.propeller, "offsets_unknown")
        path = os.path.join(unknown, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["calibration"] = "unknown"
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        against = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p12e", 4,
                                                                            base=self.propeller.id))
        comparison = analyze.analyze([against.folder, unknown]).experiments[0][1]["comparison"]
        self.assertIn("the offsets of one side's microphones are unknown, its levels at the INMP441's nominal sensitivity "
                      "and the other's less their offsets: each difference carries that microphone's offset",
                      comparison["notes"])

    def test_why_a_level_is_not_compared(self):
        # The reason found: this experiment, or the base, without a load cell has no settled point
        # with a thrust; one of its silences alone has no settled dwell with a level, either side.
        folder = os.path.join(self.folder, "why_not")
        cellless = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p09b", 1, cell=False,
                                                                             base=self.propeller.id))
        comparison = analyze.analyze([cellless.folder, self.propeller.folder]).experiments[0][1]["comparison"]
        self.assertEqual(comparison["headlines"]["thrust_g"]["words"],
                         "At equal thrust: not compared, as this experiment has no settled point with a thrust.")
        self.assertEqual(analyze.verdict_entry(comparison, "thrust_g", "unweighted_db", "bottom")["why"],
                         "this experiment has no settled point with a thrust")
        # Its own report: each point's thrust at equal speed no load row, a dash, never a failure.
        out = os.path.join(self.folder, "cellless_report")
        run_main([cellless.folder, self.propeller.folder, "--out", out])
        section = section_of(section_of(report_of(out), f"## `{cellless.id}`"), "### Which is louder")
        header, _, rows = table_after(section, "<summary>Each point against the base: 9 rows</summary>")
        for column in ("Base at equal thrust", "Δ thrust at equal speed (%)"):
            self.assertEqual({row[header.index(column)] for row in rows}, {"–"}, column)
        made = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p10c", 2, base=cellless.id))
        out = os.path.join(self.folder, "why_not_report")
        run_main([made.folder, cellless.folder, "--out", out])
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)["experiments"][0]["comparisons"]
        self.assertEqual(document["axes"]["thrust_g"]["headline"],
                         "At equal thrust: not compared, as the base has no settled point with a thrust.")
        # The charts against thrust say why the base is not drawn there: it has no thrust.
        loudness = section_of(section_of(report_of(out), f"## `{made.id}`"), "### Loudness against thrust and power")
        self.assertIn(f"The base, `{cellless.id}`, has no settled point with both a thrust and an A-weighted level, so it "
                      "is not drawn.", loudness)
        self.assertIn(f"The base, `{cellless.id}`, has no settled point with both a thrust and a g/W less idle, so it is "
                      "not drawn.", loudness)
        self.assertEqual(loudness.count("as a thin grey line without markers"), 3)
        # Its silences alone, against a base, and as one.
        silences = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p11d", 3, sweeps=0,
                                                                             base=self.propeller.id))
        comparison = analyze.analyze([silences.folder, self.propeller.folder]).experiments[0][1]["comparison"]
        self.assertEqual(comparison["mean_why"], "this experiment has no settled dwell with a level")
        self.assertEqual(comparison["headlines"]["power_w"]["words"],
                         "At equal electrical power: not compared, as this experiment has no settled dwell with a level.")
        against = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p12e", 4, base=silences.id))
        comparison = analyze.analyze([against.folder, silences.folder]).experiments[0][1]["comparison"]
        self.assertEqual(comparison["mean_why"], "the base has no settled dwell with a level")
        self.assertIn(f"the base {silences.id} has no settled dwell with a level at any microphone: no level is compared",
                      comparison["notes"])
        self.assertEqual(comparison["headlines"]["thrust_g"]["words"],
                         "At equal thrust: not compared, as the base has no settled dwell with a level.")

    def test_a_point_whose_files_hold_only_zeros(self):
        # Every microphone's file at one point of a single sweep holds zeros: nothing to draw, nor a
        # scale to draw it on, so its line says so in its chart's place.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "zeros"), a_later_propeller(
            self.setup, "p13f", 5, microphones=analyze.POSITIONS))
        for position in analyze.POSITIONS:
            path = os.path.join(made.folder, "audio", f"sweep1_up_02_{position}.wav")
            frames = (os.path.getsize(path) - 512) // 3
            fake_experiment.write_audio(path, numpy.zeros(frames, dtype=numpy.int64))
        out = os.path.join(self.folder, "zeros_report")
        run_main([made.folder, "--out", out])
        section = section_of(report_of(out), "### Spectra per point")
        self.assertIn("\n\n**The point of 4000 RPM.** 4,000 RPM measured, 1 dwell: every microphone's file here holds "
                      "only zeros, so there is no spectrum to draw.\n\n", section)
        self.assertIn("<summary>Spectra per point: 8 charts, 1 point of zeros</summary>", section)
        kinds = [re.sub(r"^charts/.*_[0-9]{2,}_", "", link) for link in image_links(section)]
        self.assertEqual(kinds, ["point_spectrum.svg"] * 8)

    def test_a_base_further_than_5_percent_in_speed(self):
        # The test's points a quarter of a step from the base's, 3,250, 3,750, 4,250 and 4,750 RPM
        # against the base's every 500 from 3,000: no base point within 5 %, so none is drawn and the
        # caption says so; from 5,250 RPM, 250 is within 5 %.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "apart"), a_later_propeller(
            self.setup, "p14g", 6, start_rpm=3250, down_offset_rpm=250, base=self.propeller.id))
        out = os.path.join(self.folder, "apart_report")
        run_main([made.folder, self.propeller.folder, "--out", out])
        section = section_of(section_of(report_of(out), f"## `{made.id}`"), "### Spectra per point")
        for target in (3250, 3750, 4250, 4750):
            self.assertIn(f"**The point of {target} RPM.** {target:,} RPM measured, 1 dwell; the base has no settled "
                          "point within 5 % of its speed, so it is not drawn.", section)
        for target in (5250, 5750, 6250, 6750):
            self.assertIn(f"**The point of {target} RPM.** {target:,} RPM measured, 1 dwell; dotted, the base's point "
                          "of ", section)

    def test_no_base(self):
        # The propeller alone: no comparison, no delta maps, no base beside its spectra; its charts
        # and its bands all the same.
        out = os.path.join(self.folder, "alone_report")
        run_main([self.propeller.folder, "--out", out])
        report = report_of(out)
        self.assertNotIn("### Which is louder", report)
        self.assertNotIn("## The experiments together", report)
        for heading in ("### Loudness against thrust and power", "### Sound per frequency", "### Spectra per point"):
            self.assertIn(f"\n{heading}\n", report)
        self.assertNotIn("thin grey line", section_of(report, "### Loudness against thrust and power"))
        self.assertNotIn("band_deltas", report)
        self.assertNotIn("dotted, the base", report)
        self.assertNotIn("At equal thrust", table_after(report, "## Experiments")[0])
        for name in ("comparisons.csv", "verdicts.csv"):
            header, rows = csv_rows(out, name)
            self.assertTrue(header and rows == [], name)
        _, rows = csv_rows(out, "point_spectra.csv")
        self.assertTrue(rows and all(row["base_level_db"] == "" for row in rows))

    def test_a_run_of_its_silences_alone(self):
        # No settled point: none of the new sections, their tables a header each; bands.csv the two
        # silences' rows.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "silences"), quiet_setup(sweeps=0))
        out = os.path.join(self.folder, "silences_report")
        self.assertEqual(run_main([made.folder, "--out", out])[0], 0)
        report = report_of(out)
        for heading in ("Which is louder", "Loudness against thrust and power", "Sound per frequency",
                        "Spectra per point"):
            self.assertNotIn(f"### {heading}", report)
        for name in ("point_bands.csv", "point_spectra.csv", "comparisons.csv", "verdicts.csv"):
            header, rows = csv_rows(out, name)
            self.assertTrue(header and rows == [], name)
        _, rows = csv_rows(out, "bands.csv")
        self.assertEqual([row["kind"] for row in rows], ["silence", "silence_after"])

    def test_three_experiments_and_their_baseline_together(self):
        # Three propellers and their baseline, and a dry run: after the experiments table, the four
        # charts, each experiment in its series colour in the table's order, the baseline dashed in
        # grey; the dry run left out and named.
        folder = os.path.join(self.folder, "three")
        made = []
        for number, (name, thrust, sound) in enumerate((("p08a", 1.0, 0.0), ("p09b", 1.3, 1.0), ("p10c", 0.8, -1.5))):
            made.append(fake_experiment.make_experiment(folder, a_later_propeller(
                self.setup, name, number, thrust_scale=thrust, sound_db=sound, base=self.baseline.id)))
        dry = fake_experiment.make_experiment(folder, a_later_propeller(self.setup, "p11d", 4, dry_run=True))
        inputs = [experiment.folder for experiment in made] + [self.baseline.folder, dry.folder]
        out = os.path.join(self.folder, "three_report")
        run_main([*inputs, "--out", out])
        report = report_of(out)
        headings = [text for level, text in heading_texts(report) if level == 2]
        self.assertEqual(headings[:5], ["In short", "The runs", "Experiments", "The experiments together",
                                        "Every run against the base"])
        section = section_of(report, "## The experiments together")
        # Named in each chart's caption, the wake's three too.
        self.assertEqual(section.count(f" Left out, as a dry run turns nothing: `{dry.id}`.\n"), 7)
        self.assertIn("the levels the microphones' energy mean over the bottom microphone, which every one has.", section)
        # The baseline's column at 0 g against thrust is said to be the cell's noise.
        self.assertIn("a baseline a thin grey line, its down leg dashed, its points against thrust a column near 0 g, the "
                      "cell's noise, as a baseline makes no thrust; the levels", section)
        kinds = [re.sub(r"^charts/together_[0-9]{2,}_", "", link) for link in image_links(section)]
        self.assertEqual(kinds, ["level_against_thrust.svg", "level_against_power.svg",
                                 "grams_per_watt_against_thrust.svg", "above_18khz_against_thrust.svg",
                                 "wake_against_speed.svg", "wake_against_thrust.svg",
                                 "local_loading_against_thrust.svg"])
        # Each caption says what its values are; the level above 18 kHz's carries the microphones'
        # caution, as the experiment's own chart of it does.
        captions = {line[2:line.index(".**")]: line for line in section.split("\n") if line.startswith("**")}
        levels = ("the mean in dB of its dwells', each dwell's the energy mean of its levels at the bottom microphone, in "
                  "dB SPL less each position's offset")
        self.assertIn(f"4 experiments, each settled point's A-weighted level {levels}, against its mean thrust from the "
                      "zero line over the dwells that have both.", captions["The A-weighted level against thrust"])
        self.assertIn(f"4 experiments, each settled point's A-weighted level {levels}, against its mean electrical "
                      "power, V × I at the ESC, over the dwells that have both.",
                      captions["The A-weighted level against electrical power"])
        self.assertIn("4 experiments, each settled point's thrust per watt, the zero line's thrust over its electrical "
                      "power less the ESC's idle draw, the mean of its dwells', against its mean thrust from the zero "
                      "line over the dwells that have both.", captions["Thrust per watt against thrust"])
        self.assertIn("The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz "
                      "reads low, by an amount the part does not specify: set propeller against propeller at one "
                      "microphone, both meet the same response.", captions["The level above 18 kHz against thrust"])
        analysis = analyze.analyze(inputs)
        figures, _ = kept_figures(self, analyze.together_markdown, analysis, analyze.Charts())
        names = analyze.run_labels([experiment for experiment, _ in analysis.experiments])
        # The levels' four, then the wake's three: the last, the local loading's ratio, the propellers'
        # alone, each its two legs, and the average's dotted line at 1 before them.
        self.assertEqual(len(figures), 7)
        lines = figures[6].axes[0].lines
        self.assertEqual(list(lines[0].get_ydata()), [1.0, 1.0])
        self.assertEqual([line.get_color() for line in lines[1:]],
                         [colour for colour in analyze.SERIES[:3] for _ in ("up", "down")])
        figures = figures[:6]
        # Without a baseline among them, nothing stands at 0 g, and the words say nothing of it.
        propellers_only = analyze.together_markdown(analyze.analyze(inputs[:3]), analyze.Charts())
        self.assertIn("a baseline a thin grey line, its down leg dashed; the levels", propellers_only)
        self.assertNotIn("near 0 g", propellers_only)
        for figure in figures:
            # The baseline's two legs first, thin and grey, then each propeller's in its colour: each
            # up leg solid and each down leg dashed, never one line through both.
            lines = figure.axes[0].lines
            self.assertEqual([line.get_color() for line in lines],
                             [analyze.MUTED_INK] * 2 + [colour for colour in analyze.SERIES[:3] for _ in ("up", "down")])
            self.assertEqual([line.get_linestyle() for line in lines], ["-", "--"] * 4)
            labels = [text.get_text() for text in figure.axes[0].get_legend().get_texts()]
            self.assertEqual(labels, [names[made[0].id], names[made[1].id], names[made[2].id],
                                      f"{names[self.baseline.id]}, baseline", "up leg", "down leg"])
        # Each run named by its propeller, its diameter and its name where they differ, never by its id.
        self.assertEqual(names[made[0].id], "p08a, 100 mm")
        # Each experiment's points the mean of its dwells, along thrust: the one that pulls hardest
        # reaches furthest, over both its legs.
        tops = []
        for colour in analyze.SERIES[:3]:
            tops.append(max(max(line.get_xdata()) for line in figures[0].axes[0].lines if line.get_color() == colour))
        self.assertEqual(sorted(range(3), key=lambda number: tops[number]), [2, 0, 1])
        # Against the motor alone there is no thrust to be equal to: no column "At equal thrust".
        header, _, _ = table_after(report, "## Experiments")
        self.assertNotIn("At equal thrust", header)


class ComparisonCharts(Temporary):
    """**The new charts as drawn**, each figure kept and read: the panels' shared level axis and the
    base's thin grey line; the band maps' images, a row per band and a column per point; the delta
    maps' diverging scale, symmetric about 0, each step centred on a multiple of itself, red louder
    and blue quieter; the spectra per point on one frequency axis, the region above 18 kHz shaded,
    the tones marked, the bands as steps."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup(tones_db=TONES_DB)
        cls.base = fake_experiment.make_experiment(cls.folder, setup)
        cls.made = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            setup, "p09b", 1, thrust_scale=1.5, sound_db=2.0, base=cls.base.id))
        analysis = analyze.analyze([cls.made.folder, cls.base.folder])
        cls.experiment, cls.outcome = analysis.experiments[0]
        cls.base_experiment = analysis.experiments[1][0]

    def test_the_panels_share_their_axis_and_draw_the_base_in_grey(self):
        lines = analyze.point_lines(self.experiment, "thrust_g", analyze.acoustic_value("a_weighted_db", "bottom"),
                                    self.base_experiment, analyze.acoustic_value("a_weighted_db", "bottom"))
        self.assertEqual([(label, colour, is_base, len(points)) for label, colour, is_base, points in lines],
                         [(self.made.id, analyze.SERIES[0], False, 9), (f"base {self.base.id}", analyze.MUTED_INK, True,
                                                                        9)])
        panels = [("top", lines), ("bottom", lines)]
        figures, _ = kept_figures(self, analyze.points_panels_chart, panels, "Thrust (g)", "A-weighted level (dB)", None,
                                  analyze.SVG)
        first, second = figures[0].axes
        self.assertIs(first.get_shared_y_axes().joined(first, second), True)
        self.assertEqual([axes.get_title() for axes in figures[0].axes], ["top", "bottom"])
        base_line = first.lines[1]
        self.assertEqual((base_line.get_color(), base_line.get_linewidth(), base_line.get_marker()),
                         (analyze.MUTED_INK, analyze.BASE_LINE_WIDTH, "None"))
        # Sorted along the axis, each the point's mean.
        self.assertEqual(list(first.lines[0].get_xdata()), sorted(first.lines[0].get_xdata()))

    def test_the_band_map_and_the_delta_maps(self):
        charts = analyze.Charts()
        figures, _ = kept_figures(self, analyze.sound_per_frequency_markdown, self.experiment, self.outcome, charts)
        self.assertEqual(len(figures), 3)
        level_map, at_speed, at_thrust = figures
        image = level_map.axes[0].images[0]
        self.assertEqual(image.get_array().shape, (31, 9))
        self.assertEqual(image.get_interpolation(), "none")
        self.assertEqual(image.get_cmap().name.split("_")[0], analyze.MAP_COLOURS)
        self.assertEqual([label.get_text() for label in level_map.axes[0].get_yticklabels()],
                         ["31.5", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"])
        # The delta at equal speed: 2 dB, the middle of its step, on a scale symmetric about 0.
        norm = at_speed.axes[0].images[0].norm
        boundaries = list(norm.boundaries)
        self.assertEqual(boundaries, [-value for value in reversed(boundaries)])
        step = boundaries[1] - boundaries[0]
        self.assertAlmostEqual(boundaries[len(boundaries) // 2], step / 2.0, delta=1e-12)
        self.assertTrue(at_speed.axes[0].images[0].get_cmap().name.startswith(analyze.DELTA_COLOURS))
        deltas = at_speed.axes[0].images[0].get_array()
        middle = [value for value in numpy.ma.compressed(deltas) if abs(value - 2.0) < 0.05]
        self.assertGreater(len(middle), 200)
        # The colourbar named for its colours.
        self.assertTrue(any("red louder, blue quieter" in axes.get_ylabel() for axes in at_speed.axes))
        # At equal thrust a third of the points lie past the base's range: their columns blank.
        blank = numpy.ma.getmaskarray(at_thrust.axes[0].images[0].get_array())
        self.assertEqual([bool(blank[:, column].all()) for column in range(9)], [False] * 6 + [True] * 3)

    def test_the_delta_scale(self):
        # The step the smallest that keeps 90 % of the deltas within eight steps of 0, each centred on
        # a multiple of itself; a delta beyond, the end's colour.
        # Twenty deltas within 2.1 dB, a blank, and one of 40 dB, where a tone moved into a band.
        values = numpy.append(numpy.linspace(-2.1, 2.0, 20), [numpy.nan, 40.0]).reshape(2, 11)
        boundaries, beyond = analyze.delta_scale([values])
        self.assertEqual(boundaries.tolist(), [-2.25, -1.75, -1.25, -0.75, -0.25, 0.25, 0.75, 1.25, 1.75, 2.25])
        self.assertTrue(beyond)
        wide, beyond = analyze.delta_scale([numpy.array([[12.0, -20.0, 3.0]])])
        self.assertEqual((float(wide[1] - wide[0]), float(wide[-1]), beyond), (5.0, 22.5, False))
        self.assertEqual(analyze.delta_scale([numpy.full((2, 2), numpy.nan)]), (None, False))
        self.assertEqual(analyze.delta_ticks(boundaries), [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0])

    def test_a_point_s_spectrum_and_its_bands(self):
        points = self.outcome["points"]
        matched = self.outcome["base_points"]
        tones = [(name, frequency) for name, _, frequency in analyze.dwell_tones(analyze.tone_orders(2, 7),
                                                                                    points[4]["rpm"])]
        figures, _ = kept_figures(self, analyze.point_spectrum_chart, points[4], matched[4], "base x, 5,000 RPM", tones,
                                  analyze.SVG)
        top, bottom = figures[0].axes
        # One frequency axis for both, from the lowest band's edge to the Nyquist frequency's band.
        self.assertIs(top.get_shared_x_axes().joined(top, bottom), True)
        self.assertEqual(top.get_xscale(), "log")
        low, high = top.get_xlim()
        self.assertAlmostEqual(low, 17.7828, delta=1e-3)
        self.assertGreater(high, 23_500.0)
        # The region above 18 kHz shaded in both, and named.
        for axes in (top, bottom):
            shaded = [patch for patch in axes.patches if patch.get_facecolor()[:3] == analyze.matplotlib.colors.to_rgb(
                analyze.GRID)]
            self.assertEqual(len(shaded), 1)
        self.assertIn("above\n18 kHz", [text.get_text() for text in top.texts])
        # The tones named at their frequencies; the microphone's line and the base's dotted one.
        names = {text.get_text(): text.get_position()[0] for text in top.texts if text.get_text() != "above\n18 kHz"}
        self.assertEqual(names, {name: frequency for name, frequency in tones if frequency <= high})
        colour = analyze.SERIES[analyze.POSITIONS.index("bottom")]
        drawn = [line for line in top.lines if line.get_color() == colour]
        # Dotted, a custom dash, which matplotlib reports as "--".
        self.assertEqual(sorted(line.get_linestyle() for line in drawn), ["-", "--"])
        # The bands as steps, the point's and the base's, the point's dB(A) in the legend.
        steps = [patch for patch in bottom.patches if isinstance(patch, analyze.matplotlib.patches.StepPatch)]
        self.assertEqual(len(steps), 2)
        legend = [text.get_text() for text in top.get_legend().get_texts()]
        level = points[4]["positions"]["bottom"]["a_weighted_db"]
        self.assertEqual(legend, [f"bottom {level:.1f} dB(A)", "base x, 5,000 RPM"])

    def test_a_point_s_chart_holds_its_texts(self):
        # Laid out to hold its texts and drawn at its own size: every text, the tones' names in their
        # tiers, the legend and the level axes' labels, lies inside the figure; its file the figure.
        points = self.outcome["points"]
        orders = analyze.tone_orders(2, 7)
        for point, base_point, label in ((points[0], None, None), (points[8], self.outcome["base_points"][2],
                                                                    "base " + "x" * 64 + ", 12,345 RPM")):
            tones = [(name, frequency) for name, _, frequency in analyze.dwell_tones(orders, point["rpm"])]
            figures, _ = kept_figures(self, analyze.point_spectrum_chart, point, base_point, label, tones, analyze.SVG)
            figure = figures[0]
            renderer = figure.canvas.get_renderer()
            width, height = figure.get_size_inches() * figure.dpi
            box = figure.get_tightbbox(renderer).transformed(analyze.matplotlib.transforms.Affine2D().scale(figure.dpi))
            self.assertTrue(box.x0 >= -0.5 and box.y0 >= -0.5 and box.x1 <= width + 0.5 and box.y1 <= height + 0.5,
                            (box, width, height))
        content = analyze.point_spectrum_chart(points[0], None, None, [(name, frequency) for name, _, frequency in
                                                                         analyze.dwell_tones(orders, points[0]["rpm"])],
                                               analyze.SVG)
        root = ElementTree.fromstring(content.encode("utf-8"))
        self.assertEqual(root.get("viewBox").split()[:2], ["0", "0"])

    def test_svg_numbers_kept_to_a_tenth_of_a_point(self):
        # Every number in a chart's tags to one decimal at most, alike in the figure's size, its
        # viewBox and its paths, which still meet; no text rotated by 0.
        content = analyze.point_spectrum_chart(self.outcome["points"][3], None, None, [], analyze.SVG)
        tags = re.findall(r"<[A-Za-z][^<>]*>", content)
        self.assertEqual([number for tag in tags for number in re.findall(r"[0-9]+\.[0-9]{2,}", tag)], [])
        self.assertFalse(any("rotate(-0 " in tag for tag in tags))
        self.assertEqual(analyze.compact_tag('<path d="M 1.23456 -0.001 \nL 2.5 3.999999 z" x="12.34"/>'),
                         '<path d="M 1.2 0 L 2.5 4 z" x="12.3"/>')
        # An image's tag as matplotlib writes it, its transform scaling each of its pixels.
        image = '<image transform="matrix(0.325659 0 0 -0.927172 43.465625 250.052096)" width="1172" height="240"/>'
        self.assertEqual(analyze.compact_tag(image), image)
        # A text that reads like a tag's numbers stays as it is: it lies between the tags.
        with analyze.matplotlib.rc_context(analyze.chart_style()):
            figure, axes = analyze.pyplot.subplots(figsize=(2.0, 1.0))
            axes.text(0.5, 0.5, "1.23456")
            content = analyze.chart_content(figure, analyze.SVG)
        self.assertIn(">1.23456<", content)

    def test_a_map_s_image_fills_its_axes_as_drawn(self):
        # A noise map of ten sweeps of 59 and 58 dwells, 1,172 columns: its image as wide and as tall as
        # matplotlib draws it, to a hundredth of a point, whether the chart's tags are written compactly
        # or not, so that each column stands under its own tone marks. Its transform scales each pixel:
        # cut to a tenth there, the image would end some 30 points, ninety columns, short of its axes.
        columns = run_columns(10, 59, 58)
        self.assertEqual(len(columns), 1172)
        noise = drawn_noise(columns, {"top": random_levels(columns, 20.0, 80.0, 5)})
        boundaries = analyze.map_scale(noise)

        def extent(content):
            tag = re.search(r"<image[^>]*>", content).group(0)
            matrix = [float(number) for number in re.search(r"matrix\(([^)]*)\)", tag).group(1).split()]
            width = float(re.search(r' width="([0-9.]+)"', tag).group(1))
            height = float(re.search(r' height="([0-9.]+)"', tag).group(1))
            return width * matrix[0], height * abs(matrix[3]), matrix[4], matrix[5]

        compact = extent(analyze.noise_map_chart(noise, "top", boundaries, analyze.SVG))
        with mock.patch.object(analyze, "compact_tag", lambda tag: tag):
            whole = extent(analyze.noise_map_chart(noise, "top", boundaries, analyze.SVG))
        for found, drawn in zip(compact, whole):
            self.assertLess(abs(found - drawn), 0.01, (compact, whole))

    def test_a_cell_without_a_base_value_is_hatched(self):
        # The diverging scale's middle step, about 0, is all but the surface's white: a cell with no
        # base value is hatched, so that a band never compared never reads as one that did not change.
        values = numpy.zeros((len(analyze.THIRD_OCTAVE_NOMINAL), 4))
        values[:, 2] = numpy.nan
        boundaries, beyond = analyze.delta_scale([values])
        figures, _ = kept_figures(self, analyze.band_map_chart, ["3000", "4000", "5000", "6000"], [("top", values)],
                                  boundaries, analyze.DELTA_COLOURS, "Δ dB", analyze.delta_ticks(boundaries), beyond,
                                  analyze.SVG, True)
        figure = figures[0]
        figure.canvas.draw()
        pixels = numpy.asarray(figure.canvas.buffer_rgba())[:, :, :3].astype(int)
        height = pixels.shape[0]
        axes = figure.axes[0]
        steps = len(boundaries) - 1
        middle = numpy.array(analyze.matplotlib.colormaps[analyze.DELTA_COLOURS].resampled(steps)(steps // 2)[:3]) * 255

        def cell(column, band):
            # The pixels of a cell's middle, five either way: display places count up from the bottom.
            x, y = axes.transData.transform((column + 0.5, band + 0.5))
            row, place = int(round(height - y)), int(round(x))
            return pixels[row - 5:row + 6, place - 5:place + 6].reshape(-1, 3)

        for band in (5, 15, 25):
            compared = numpy.abs(cell(1, band) - middle).max(axis=1)
            blank = numpy.abs(cell(2, band) - middle).max(axis=1)
            # A delta of 0 the middle step's colour throughout; the hatching's lines far from it.
            self.assertLess(int(compared.max()), 3, band)
            self.assertGreater(int(blank.max()), 60, band)

    def test_flat_runs_are_drawn_by_their_ends(self):
        frequencies = numpy.arange(8.0)
        levels = numpy.array([1.0, 1.0, 1.0, 1.0, 2.0, numpy.nan, numpy.nan, 3.0])
        kept_frequencies, kept_levels = analyze.without_flat_runs(frequencies, levels)
        self.assertEqual(kept_frequencies.tolist(), [0.0, 3.0, 4.0, 5.0, 6.0, 7.0])


class FakeComparisonFields(Temporary):
    """**The fake's other propeller** (fake_experiment.py, `Setup.thrust_scale`, `power_scale`,
    `sound_db`, `ultrasound_db`): each off by default; each changing what it says, and the board's
    numbers and levels still the fake's own."""

    def test_off_by_default(self):
        setup = fake_experiment.Setup()
        self.assertEqual((setup.thrust_scale, setup.power_scale, setup.sound_db, setup.ultrasound_db),
                         (1.0, 1.0, 0.0, None))

    def test_each_field_and_the_check_still_passes(self):
        plain = fake_experiment.make_experiment(os.path.join(self.folder, "plain"), quiet_setup(tones_db=TONES_DB))
        louder = fake_experiment.make_experiment(os.path.join(self.folder, "louder"), quiet_setup(
            tones_db=TONES_DB, sound_db=2.0))
        changed = fake_experiment.make_experiment(os.path.join(self.folder, "changed"), quiet_setup(
            tones_db=TONES_DB, thrust_scale=1.5, power_scale=0.8, ultrasound_db=70.0))
        label = SECOND_POINT
        self.assertAlmostEqual(changed.means[label]["thrust_g"] / plain.means[label]["thrust_g"], 1.5, delta=0.002)
        # The current's load part, above the armed ESC's 50 mA, 0.8 times as large, to the INA226's steps.
        load = (changed.means[label]["current_a"] - 0.050) / (plain.means[label]["current_a"] - 0.050)
        self.assertAlmostEqual(load, 0.8, delta=0.002)
        # 2 dB louder at every dwell, but for the room's rumble, which A-weighting all but drops; the
        # silences as they were.
        raised = louder.levels[(label, "bottom")] - plain.levels[(label, "bottom")]
        self.assertLess(abs(raised - 2.0), 0.001)
        self.assertEqual(louder.levels[("the silence", "bottom")], plain.levels[("the silence", "bottom")])
        # The tone at 19.5 kHz in the fake's own level: the board's numbers, the levels among them, as
        # the analyzer finds them.
        self.assertGreater(changed.levels[(label, "bottom")], plain.levels[(label, "bottom")] + 0.1)
        for made in (louder, changed):
            self.assertEqual(analyze.analyze([made.folder]).experiments[0][1]["verdict"], "passed")
        experiment, outcome = analyze.analyze([changed.folder]).experiments[0]
        for row in experiment.rows:
            if row.records():
                above = row.acoustics["bottom"]["above_18khz_db"]
                offset = changed.setup.offsets_db["bottom"]
                if row.kind == "dwell":
                    self.assertLess(abs(above - (70.0 - offset)), 0.05, row.label)
                else:
                    self.assertLess(above, 0.0, row.label)


#: **Texts made to be read as Markdown or as HTML**, for an experiment's description, name and state,
#: a column of points.csv (a problem with the folder's files) and its id (a note, and a heading it
#: cannot be): between them, each of CommonMark's constructs at a line's start and inside one -- a
#: heading, a list, a quote, a fence, a table's row, emphasis, code, a link, an image, an autolink --
#: HTML and entities; what GitHub, GitLab and Obsidian read on their own -- an address, an emoji's
#: name, a mention, a reference, maths, a strikethrough, a highlight, a page's link; a backtick at
#: an end, spaces at an end, a pipe in a table's cell and a backslash before one; and line ends.
HOSTILE_DESCRIPTION = ("# a heading\n- a list\n1. a list\n> a quote\n```\na fence\n```\n| a | table |\n|---|---|\n"
                       "*emphasis* _emphasis_ **strong** `code` ``more code`` [a link](http://example.com) "
                       "![an image](picture.png) <http://example.com> www.example.com someone@example.com "
                       ":smile: @someone #1 $x$ ~~struck~~ ==marked== [[a page]] trailing  ")
HOSTILE_NAME = "`<script>alert(1)</script> <b>bold</b> &amp; &#169; &copy; \\*not emphasis\\*\r\nline two"
HOSTILE_STATE = "done | not done \\| <i>x</i>\n# a heading in a cell"
HOSTILE_COLUMN = "*x* | <b>y</b>\n- z &lt;"
HOSTILE_ID = "x/../y <i>z</i> `id` | проба"
#: **A base's id**, which the report gives in the experiments table, the facts, the captions, the
#: deltas and the loudest point, and the charts draw in their legends; **the member of config.json's
#: calibration that holds the offsets**, which the report names wherever it says where they come
#: from; and **a kind of zero protocol.md does not give**, in the dwells' table and the zeros'.
HOSTILE_BASE_ID = "base | [a link](x) <b>bold</b> $x$ `code`\nline two"
HOSTILE_OFFSETS = "offsets | [a link](x) <i>z</i> _emphasis_"
HOSTILE_ZERO = "zero | `code` [a link](x)"
#: **Names made to be read as Markdown that Windows takes too**, which allows none of `*`, `|`, `<`,
#: `>`, `"`, `:`, `?`, `\` and `/` in a name: the folder an experiment lies in, which the report gives
#: as its place and among the inputs, two loose recordings' files and an input that is missing.
HOSTILE_FOLDER = "where `code` [a link](x) _emphasis_ &amp; #1 ~~struck~~ ![an image](y)"
HOSTILE_RECORDING = "a `code` [a link](x) _emphasis_ &amp; #1 ~~struck~~.wav"
HOSTILE_VIBRATION = "vibration `code` [a link](x) _emphasis_ &amp; #1 ~~struck~~.wav"
HOSTILE_MISSING = "missing `code` [a link](x) _emphasis_.zip"
#: **What of them must never be read as Markdown**: each must stand inside a code span, never
#: outside one.
HOSTILE_PARTS = ("# a heading", "- a list", "1. a list", "> a quote", "a fence", "| a | table |", "*emphasis*",
                 "_emphasis_", "**strong**", "`code`", "more code", "[a link]", "http://example.com", "![an image]",
                 "<http", "www.example.com", "someone@example.com", ":smile:", "@someone", "#1 ", "$x$",
                 "~~struck~~", "==marked==", "[[a page]]", "<script>", "alert(1)", "<b>bold</b>", "&amp;", "&#169;",
                 "&copy;", "not emphasis", "line two", "not done", "<i>x</i>", "a heading in a cell", "*x*",
                 "<b>y</b>", "- z", "&lt;", "x/../y", "<i>z</i>", "проба")
#: **The name each of the hostile id's charts begins with**: its characters but ASCII letters,
#: digits, `-` and `_` each turned into `_`; the hostile base's, likewise.
HOSTILE_CHART_NAME = "x____y__i_z__i___id_________"
HOSTILE_BASE_CHART_NAME = "base____a_link__x___b_bold__b___x___code__line_two"


class AirArithmetic(unittest.TestCase):
    """**The room's air and the wake's arithmetic** (tools/analyzer/air.py): the air's density by
    CIPM-2007 at five conditions, each input missing replaced alone and named, the BMP280's offset
    added to its pressure, the SDP810's correction 966 ÷ p, the average loading, and the ring the
    mouth samples through tools/stand.py's own contraction and place."""

    def test_density_by_cipm_2007(self):
        # The formula's values at five conditions, to 1e-5 kg/m³: dry air at two temperatures, so
        # that the humidity's term and the temperature's each move it, and three moist ones.
        for (pressure_pa, temperature_c, humidity_percent), expected in (((101_325.0, 20.0, 50.0), 1.19931),
                                                                          ((101_325.0, 20.0, 0.0), 1.20456),
                                                                          ((101_325.0, 15.0, 0.0), 1.22552),
                                                                          ((100_000.0, 25.0, 60.0), 1.16043),
                                                                          ((101_325.0, 21.5, 45.0), 1.19326)):
            self.assertAlmostEqual(analyze.air.density(pressure_pa, temperature_c, humidity_percent), expected,
                                   delta=1e-5)

    def test_each_input_missing_is_replaced_alone(self):
        measured = analyze.air.room_air(100_000.0, 25.0, 60.0)
        self.assertEqual(measured["from"], "measured")
        self.assertEqual(measured["density_kg_m3"], analyze.air.density(100_000.0, 25.0, 60.0))
        no_pressure = analyze.air.room_air(None, 25.0, 60.0)
        self.assertEqual((no_pressure["pressure_pa"], no_pressure["from"]), (101_325.0, "standard pressure"))
        no_sht45 = analyze.air.room_air(100_000.0, None, None, typed_temperature_c=22.0)
        self.assertEqual((no_sht45["temperature_c"], no_sht45["humidity_percent"], no_sht45["from"]),
                         (22.0, 50.0, "config.json's temperature; assumed humidity"))
        nothing = analyze.air.room_air(None, None, None)
        self.assertEqual((nothing["temperature_c"], nothing["from"]),
                         (20.0, "standard pressure; assumed temperature; assumed humidity"))
        self.assertEqual(nothing["density_kg_m3"], analyze.air.density(101_325.0, 20.0, 50.0))

    def test_the_offset_is_added_to_the_bmp280_s_pressure(self):
        # calibration.room_pressure_offset_pa: the BMP280 reads that much low; +100 Pa raises the
        # density by about 0.1 % and lowers the SDP810's correction as much.
        plain = analyze.air.room_air(101_225.0, 21.5, 45.0)
        offset = analyze.air.room_air(101_225.0, 21.5, 45.0, offset_pa=100.0)
        self.assertEqual(offset["pressure_pa"], 101_325.0)
        self.assertAlmostEqual(offset["density_kg_m3"] / plain["density_kg_m3"] - 1.0, 0.000_99, delta=0.000_01)

    def test_the_sdp810_s_correction(self):
        # Calibrated at 966 hPa: there it reads true; at sea level × 0.9534, about 5 % lower.
        self.assertEqual(analyze.air.wake_factor(96_600.0), 1.0)
        self.assertAlmostEqual(analyze.air.wake_factor(101_325.0), 966.0 / 1013.25, places=12)
        self.assertLess(analyze.air.wake_factor(101_325.0), 1.0)

    def test_the_average_loading(self):
        # 10 g on a 100 mm disc: 0.0980665 N over 7.854e-3 m².
        self.assertAlmostEqual(analyze.air.average_loading(10.0, 100.0), 0.098_066_5 / (math.pi * 0.05 ** 2),
                               places=9)
        self.assertAlmostEqual(analyze.air.average_loading(10.0, 100.0), 12.486, places=3)

    def test_the_ring_is_stand_py_s(self):
        # The ring through stand.py's contraction and sizes, the same as stand.py's own sampling, which
        # stand.md quotes: a mouth 15 mm out and 102 mm up samples 0.39 R of a 100 mm disc, further
        # out than itself, as the slipstream narrows below the disc.
        stand = analyze.air.stand
        for diameter in (50.0, 75.0, 100.0, 102.9):
            ring = analyze.air.sampled_ring(stand.WAKE_RADIUS, 102.0, diameter)
            depth, ring_mm, share, _, _, edge = stand.sampling(102.0, stand.BARB_BORE[1], diameter)
            self.assertEqual((ring["depth_share"], ring["ring_mm"], ring["share"], ring["edge_mm"]),
                             (depth, ring_mm, share, edge))
            self.assertGreater(ring["ring_mm"], stand.WAKE_RADIUS)
        self.assertAlmostEqual(analyze.air.sampled_ring(15.0, 102.0, 100.0)["share"], 0.390, places=3)
        # A mouth at the plane or above it samples no slipstream.
        self.assertIsNone(analyze.air.sampled_ring(15.0, stand.PROPELLER_PLANE, 100.0))
        # The cautions: outside the slipstream, past 0.9 R, within the motor's radius.
        self.assertTrue(analyze.air.sampled_ring(30.0, 102.0, 50.0)["outside"])
        self.assertTrue(analyze.air.sampled_ring(19.0, 102.0, 50.0)["tip"])
        self.assertTrue(analyze.air.sampled_ring(5.0, 102.0, 100.0)["core"])
        # stand.md's own place on a 100 mm disc, 0.39 R, is clear of all three.
        clear = analyze.air.sampled_ring(15.0, 102.0, 100.0)
        self.assertEqual((clear["outside"], clear["tip"], clear["core"]), (False, False, False))

    def test_the_least_loading_for_a_ratio(self):
        # Four times the larger zero's uncertainty: the wake's 0.5 Pa while the cell's zeros hold,
        # 2 Pa; the cell's where its step is more, 1.19 g on a 100 mm disc being 1.486 Pa, so 5.94 Pa.
        self.assertEqual(analyze.air.ratio_least_pa(0.0, 100.0), 2.0)
        self.assertEqual(analyze.air.ratio_least_pa(0.3, 100.0), 2.0)
        self.assertAlmostEqual(analyze.air.ratio_least_pa(1.19, 100.0), 4.0 * analyze.air.average_loading(1.19, 100.0),
                               places=12)
        self.assertAlmostEqual(analyze.air.ratio_least_pa(1.19, 100.0), 5.943, places=3)
        # A step is a size: the zero moving down is as uncertain as moving up.
        self.assertEqual(analyze.air.ratio_least_pa(-1.19, 100.0), analyze.air.ratio_least_pa(1.19, 100.0))
        # The same step on a smaller disc is more pascals.
        self.assertGreater(analyze.air.ratio_least_pa(1.19, 75.0), analyze.air.ratio_least_pa(1.19, 100.0))

    def test_stand_md_s_place_is_stand_py_s(self):
        # protocol.md: without config.json's members the board takes 15 mm and 102 mm, as stand.md
        # places the mouth; the analyzer takes them from stand.py itself, never typed again.
        self.assertEqual(analyze.air.stand_mouth(), (15.0, 102.0))


class Wake(Temporary):
    """**The wake's loading and the room's air** (analysis.md, "Thrust and efficiency", "Local
    loading"), on fakes whose wake is the fake's law, 0.35 × (the target in thousands of RPM)² Pa
    as read, against a thrust of 0.5 × that² g, sweep 2's thrust 3 % lower, or whose wake follows
    the thrust, k × T ÷ A (`wake_from_thrust`): each dwell's ratio the law's × 966 ÷ p at its
    window's pressure; a point's, a sweep's and the run's a ratio of sums; the sweeps compared at
    the targets they share; the least average loading a ratio is given at, the wake's zero's and
    the cell's; a probe lifted out, a faint wake and a light propeller told apart; a pushing
    propeller; a window at full scale a bound, by its lines and by a warning in its own boot, and
    left out of the aggregates; the air's inputs replaced alone; a baseline, a dry run, no cell and
    no SDP810; a propeller set against another at equal thrust and against a baseline at equal
    speed; the tables' values; the report's sections; and the experiments together."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = fake_experiment.Setup(name="p08a", sweeps=2, microphones=("bottom",))
        cls.setup = setup
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        # Another propeller of the same diameter whose ring is loaded 1.2 times as much at every
        # thrust, set against the first.
        cls.other = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            setup, "p09b", 2, sweeps=1, wake_scale=1.2, base=cls.made.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, _ = run_main([cls.other.folder, cls.made.folder, cls.base.folder, "--out", cls.out])
        cls.report = report_of(cls.out)
        analysis = analyze.analyze([cls.other.folder, cls.made.folder, cls.base.folder])
        cls.analysis = analysis
        cls.by_id = {experiment.id: (experiment, outcome) for experiment, outcome in analysis.experiments}

    def part(self, identifier, report=None):
        """An experiment's section of the report, from its heading to the next of its level."""
        return section_of(report if report is not None else self.report, f"## `{identifier}`")

    def made_alone(self, name, **changes):
        """A single-sweep propeller of the fake's, changed so: its `Made`."""
        return fake_experiment.make_experiment(os.path.join(self.folder, name), fake_experiment.Setup(
            name=name, microphones=("bottom",), **changes))

    def one(self, name, **changes):
        """A single-sweep propeller of the fake's, changed so, analysed alone: (experiment, outcome)."""
        return analyze.analyze([self.made_alone(name, **changes).folder]).experiments[0]

    def report_alone(self, name, **changes):
        """A single-sweep propeller of the fake's, changed so, its report written: (experiment,
        outcome, report.md's text)."""
        made = self.made_alone(name, **changes)
        out = os.path.join(self.folder, name + "_report")
        run_main([made.folder, "--out", out])
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        return experiment, outcome, report_of(out)

    @staticmethod
    def settled_by_target(experiment):
        """The settled dwells of an experiment by their target, in points.csv's order."""
        found = {}
        for row in experiment.rows:
            if analyze.is_settled(row):
                found.setdefault(row.target_rpm, []).append(row)
        return found

    @staticmethod
    def sum_ratio(rows):
        """The ratio of sums worked out here, from the dwells' wakes and the thrusts under them."""
        wakes = sum(row.derived["wake_corrected_pa"] for row in rows)
        loadings = sum(analyze.air.average_loading(row.derived["thrust_zero_line_g"], 100.0) for row in rows)
        return wakes / loadings

    def test_each_dwell_s_ratio_is_the_fake_s_law(self):
        # The law's ratio: 0.35 Pa over 0.5 g's loading on a 100 mm disc, × 966 ÷ p at the window's
        # own pressure, × 1.03 in sweep 2, whose thrust is 3 % lower; within 0.5 %, as the zero line
        # leaves the zeros' few millipascals and the cell's rounding.
        experiment, _ = self.by_id[self.made.id]
        law = 0.35 / (0.5e-3 * 9.806_65 / (math.pi * 0.05 ** 2))
        checked = 0
        for row in experiment.rows:
            if not analyze.is_settled(row):
                continue
            pressure_hpa = row.unchecked_columns["room_pressure_pa"] / 100.0
            expected = law * 966.0 / pressure_hpa * 1.03 ** (row.sweep - 1)
            self.assertAlmostEqual(row.derived["local_loading_ratio"] / expected, 1.0, delta=0.005)
            # The wake corrected is the wake from the zero line × 966 ÷ p, no other: the same
            # operations in the same order, so the very double.
            self.assertEqual(row.derived["wake_corrected_pa"],
                             row.derived["wake_zero_line_pa"] * 966.0 / pressure_hpa)
            checked += 1
        self.assertEqual(checked, 2 * 9)

    def test_the_ratio_follows_the_thrust_s_law(self):
        # The wake as read k × T ÷ A: the analyzer's ratio is k × 966 ÷ p at every point and sweep,
        # whatever the speed, and the sweeps agree though sweep 2's thrust is 3 % lower.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "law"), fake_experiment.Setup(
            name="law", sweeps=2, microphones=("bottom",), wake_from_thrust=1.25, wake_height_mm=102))
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        for row in experiment.rows:
            if analyze.is_settled(row):
                expected = 1.25 * 966.0 / (row.unchecked_columns["room_pressure_pa"] / 100.0)
                self.assertAlmostEqual(row.derived["local_loading_ratio"] / expected, 1.0, delta=0.004)
        sweeps = outcome["wake"]["sweeps"]
        self.assertAlmostEqual(sweeps["ratio"], 1.25 * 966.0 / 1013.3, delta=0.003)
        self.assertLess(sweeps["spread_percent"], 0.3)
        # config.json's mouth at stand.md's place: 0.39 R of the 100 mm disc.
        self.assertAlmostEqual(outcome["wake"]["ring"]["share"], 0.390, places=3)

    def test_the_average_loading_is_the_zero_line_s(self):
        # The thrust under the ratio is the zero line's, as the charts take it, not points.csv's from
        # the last zero, which the fake's drifting zeros set apart.
        experiment, _ = self.by_id[self.made.id]
        apart = 0
        for row in experiment.rows:
            if row.kind != "dwell":
                continue
            self.assertEqual(row.derived["average_loading_pa"],
                             analyze.air.average_loading(row.derived["thrust_zero_line_g"], 100.0))
            if row.derived["thrust_zero_line_g"] != row.recomputed["thrust_g"]:
                apart += 1
        self.assertGreater(apart, 0)

    def test_a_point_s_ratio_is_its_wake_over_its_loading(self):
        # A ratio of sums: with every dwell of a point given a ratio, the table's wake over its
        # average loading is its ratio, which a mean of the dwells' ratios is not.
        experiment, outcome = self.by_id[self.made.id]
        dwells = self.settled_by_target(experiment)
        for point in outcome["wake"]["points"]:
            rows = dwells[point["target_rpm"]]
            self.assertAlmostEqual(point["local_loading_ratio"], self.sum_ratio(rows), places=12)
            self.assertAlmostEqual(point["local_loading_ratio"], point["wake_corrected_pa"] / point["average_loading_pa"],
                                   places=12)
            # Each sweep's own across the sweeps.
            per_sweep = [self.sum_ratio([row for row in rows if row.sweep == sweep]) for sweep in (1, 2)]
            self.assertEqual((point["local_loading_ratio_low"], point["local_loading_ratio_high"]),
                             (min(per_sweep), max(per_sweep)))

    def test_the_sweeps_and_their_spread(self):
        experiment, outcome = self.by_id[self.made.id]
        sweeps = outcome["wake"]["sweeps"]
        self.assertTrue(sweeps["shared"])
        self.assertEqual([(entry["sweep"], entry["points"], entry["dwells"]) for entry in sweeps["sweeps"]],
                         [(1, 9, 9), (2, 9, 9)])
        settled = [row for row in experiment.rows if analyze.is_settled(row)]
        first, second = (entry["local_loading_ratio"] for entry in sweeps["sweeps"])
        self.assertAlmostEqual(first, self.sum_ratio([row for row in settled if row.sweep == 1]), places=12)
        self.assertAlmostEqual(second, self.sum_ratio([row for row in settled if row.sweep == 2]), places=12)
        self.assertAlmostEqual(sweeps["ratio"], self.sum_ratio(settled), places=12)
        self.assertAlmostEqual(second / first, 1.03, delta=0.001)
        self.assertAlmostEqual(sweeps["spread_percent"], 100.0 * (second - first) / sweeps["ratio"], places=9)
        self.assertAlmostEqual(sweeps["spread_percent"], 3.01, delta=0.05)
        # wake_sweeps.csv: each sweep against the run's, sweep 1 below it and sweep 2 above.
        _, rows = csv_rows(self.out, "wake_sweeps.csv")
        made = [row for row in rows if row["experiment"] == self.made.id]
        self.assertEqual([row["sweep"] for row in made], ["1", "2"])
        for row, ratio in zip(made, (first, second)):
            self.assertEqual(float(row["local_loading_ratio"]), ratio)
            self.assertEqual(float(row["run_local_loading_ratio"]), sweeps["ratio"])
            self.assertAlmostEqual(float(row["against_run_percent"]), 100.0 * (ratio - sweeps["ratio"]) / sweeps["ratio"],
                                   places=9)
        self.assertLess(float(made[0]["against_run_percent"]), 0.0)
        self.assertGreater(float(made[1]["against_run_percent"]), 0.0)

    def test_the_sweeps_are_set_at_the_targets_they_share(self):
        # Sweep 2's 5,000 RPM, the up leg's third point, unsettled: both sweeps' ratios over the
        # eight targets they share, so that neither has a speed the other has not.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "shared"), fake_experiment.Setup(
            name="shared", sweeps=2, microphones=("bottom",), flags={(2, "up", 3): "unsettled"}))
        experiment, outcome = analyze.analyze([made.folder]).experiments[0]
        sweeps = outcome["wake"]["sweeps"]
        self.assertTrue(sweeps["shared"])
        self.assertEqual([(entry["sweep"], entry["points"]) for entry in sweeps["sweeps"]], [(1, 8), (2, 8)])
        settled = [row for row in experiment.rows if analyze.is_settled(row) and row.target_rpm != 5000.0]
        self.assertAlmostEqual(sweeps["sweeps"][0]["local_loading_ratio"],
                               self.sum_ratio([row for row in settled if row.sweep == 1]), places=12)
        self.assertAlmostEqual(sweeps["ratio"], self.sum_ratio(settled), places=12)

    def test_the_ring_from_config_json_s_place(self):
        # The fake's config.json puts the mouth 15 mm out and 58 mm up: 92 mm below the plane.
        _, outcome = self.by_id[self.made.id]
        wake = outcome["wake"]
        self.assertEqual((wake["radius_mm"], wake["height_mm"], wake["diameter_mm"]), (15.0, 58.0, 100.0))
        self.assertEqual(wake["ring"], analyze.air.sampled_ring(15.0, 58.0, 100.0))
        self.assertEqual(wake["state"], "reads")

    def test_the_mouth_s_place_with_a_member_missing(self):
        # Each member config.json lacks is stand.md's, from tools/stand.py, the other kept.
        def place(stand):
            return analyze.mouth_place(SimpleNamespace(config={"stand": stand}))

        self.assertEqual(place({"wake_radius_mm": 15, "wake_height_mm": 58})[:2], (15.0, 58.0))
        self.assertEqual(place({"wake_radius_mm": 20})[:2], (20.0, 102.0))
        self.assertIn("stand.md's height", place({"wake_radius_mm": 20})[2])
        self.assertEqual(place({"wake_height_mm": 90})[:2], (15.0, 90.0))
        self.assertIn("stand.md's distance from the axis", place({"wake_height_mm": 90})[2])
        self.assertEqual(place({})[:2], (15.0, 102.0))

    def test_stand_md_s_place_is_clear_of_the_cautions(self):
        # The real stand's mouth, 102 mm up, samples 0.39 R of a 100 mm disc: no tip, core or outside
        # words for it.
        _, outcome = self.one("high", wake_height_mm=102)
        words = analyze.ring_words(outcome["wake"])
        self.assertIn("**r/R = 0.39**.", words)
        self.assertTrue(words.endswith("**r/R = 0.39**."))
        for caution in ("tip vortices", "outside the slipstream", "the hub's radius"):
            self.assertNotIn(caution, words)

    def test_a_probe_lifted_out_reads_zero_throughout(self):
        experiment, outcome, report = self.report_alone("lifted", wake_scale=0.0)
        wake = outcome["wake"]
        self.assertEqual((wake["state"], wake["loading"], wake["why_not"], wake["ring"]),
                         ("zero", False, "the wake reads zero throughout", None))
        self.assertTrue(all(row.derived.get("local_loading_ratio") is None for row in experiment.rows))
        own = self.part(experiment.id, report)
        # The banner with the others, before the facts.
        banner = own.index("> **The wake reads zero throughout:**")
        self.assertLess(banner, own.index("- **Kind:**"))
        self.assertIn("though its thrust loads the disc up to", own)
        self.assertIn("The probe was lifted out of the wake", own)
        # Its section: one sentence and the chart against speed, nothing of a loading not there.
        section = section_of(own, "### The wake")
        self.assertIn("The probe was lifted out of the wake, as the banner at the top", section)
        self.assertEqual([re.sub(r"^.*_[0-9]{2,}_", "", link) for link in image_links(section)],
                         ["wake_against_speed.svg"])
        for absent in ("r/R", "What the wake cannot tell", "| Target (RPM)", "No local loading", "momentum"):
            self.assertNotIn(absent, section)

    def test_a_faint_wake_is_no_lifted_probe(self):
        # × 0.1: the slow dwells' wakes within ±0.5 Pa of their zero line, the fast ones beyond it;
        # a wake that reads at any dwell reads.
        experiment, outcome = self.one("faint", wake_scale=0.1)
        wakes = [abs(row.derived["wake_zero_line_pa"]) for row in experiment.rows if row.kind == "dwell"]
        self.assertTrue(any(value <= 0.5 for value in wakes) and any(value > 0.5 for value in wakes))
        self.assertEqual(outcome["wake"]["state"], "reads")

    def test_a_light_propeller_s_still_wake_is_no_lifted_probe(self):
        # A hundredth of the thrust and no wake: the greatest average loading, 0.3 Pa, is under
        # 2 Pa, where even a ring loaded at a quarter of the average would read nothing, so a still
        # wake tells nothing of the probe, and no dwell is given a ratio.
        experiment, outcome = self.one("still", wake_scale=0.0, thrust_scale=0.01)
        wake = outcome["wake"]
        loadings = [row.derived["average_loading_pa"] for row in experiment.rows if row.kind == "dwell"]
        self.assertLess(max(loadings), 2.0)
        self.assertEqual((wake["state"], wake["loading"]), ("reads", True))
        self.assertEqual(wake["light"], len(loadings))
        self.assertIsNone(wake["sweeps"]["ratio"])
        self.assertIn("No settled point reaches it: no ratio is given.", analyze.ratio_words(experiment, wake))

    def test_a_dwell_under_2_pa_has_no_ratio(self):
        # A tenth of the thrust: from 0.56 Pa of average loading at 3,000 RPM to 3.1 Pa at 7,000; the
        # cell's zeros a few hundredths of a gram apart, so the wake's zero sets the least, 2 Pa.
        experiment, outcome = self.one("light", thrust_scale=0.1)
        given = []
        for row in experiment.rows:
            if row.kind != "dwell":
                continue
            under = row.derived["average_loading_pa"] < 2.0
            self.assertEqual(row.derived["local_loading_ratio"] is None, under, row.label)
            given.append(not under)
        self.assertTrue(any(given) and not all(given))
        self.assertEqual(outcome["wake"]["light"], given.count(False))
        self.assertTrue(all(entry["least_pa"] == 2.0 for entry in outcome["wake"]["zeros"]))

    def test_the_cell_s_zero_step_raises_the_least_loading(self):
        # The zeros 400 counts down at the turn and 900 after: the largest step, 500 counts, is
        # 1.212 g, 1.513 Pa on the disc, so a ratio from 6.05 Pa, which leaves 3,000 RPM's 5.6 Pa out.
        # A step is a size, whichever way the zero moved.
        experiment, outcome = self.one("drifting", zero_drift_counts=(-400, -900))
        wake = outcome["wake"]
        [zeros] = wake["zeros"]
        self.assertAlmostEqual(zeros["step_g"], 500 / 412.5, places=9)
        self.assertEqual(zeros["least_pa"], analyze.air.ratio_least_pa(zeros["step_g"], 100.0))
        self.assertTrue(zeros["drift"])
        light = 0
        for row in experiment.rows:
            if row.kind != "dwell":
                continue
            under = row.derived["average_loading_pa"] < zeros["least_pa"]
            light += under
            self.assertEqual(row.derived["local_loading_ratio"] is None, under, row.label)
        self.assertEqual(wake["light"], light)
        self.assertGreater(light, 0)
        words = analyze.ratio_words(experiment, wake)
        self.assertIn("sweep 1's 1.212 g, its zero after flagged `zero_drift`, 1.51 Pa at this diameter, so 6.05 Pa "
                      "(*The zeros*)", words)
        self.assertIn(f"{light} dwell(s) lie under it and have no ratio.", words)

    def test_a_reading_past_full_scale_is_a_bound(self):
        # × 40: at 6,000 RPM the board reads 504 Pa, past the range, and from 6,500 its lines rail at
        # 546: the up leg's 6,000 and 7,000 and the down leg's 6,500.
        experiment, outcome = self.one("railing", wake_scale=40.0)
        bounds = [(row.leg, row.target_rpm) for row in experiment.rows if row.derived.get("wake_bound")]
        self.assertEqual(bounds, [("up", 6000.0), ("up", 7000.0), ("down", 6500.0)])
        wake = outcome["wake"]
        self.assertEqual(wake["bounds"], 3)
        words = analyze.wake_markdown(experiment, outcome, None, analyze.Charts())
        self.assertIn("**3 dwell(s) reached the SDP810's full scale**, ±500 Pa", words)
        # The table after its paragraph, which begins in bold.
        opening = next(line for line in words.split("\n") if line.startswith("**Each settled point**"))
        header, _, rows = table_after(words, opening)
        self.assertEqual(header, ["Target (RPM)", "Speed (RPM)", "Thrust (g)", "Less zero (Pa)", "× 966 ÷ p",
                                  "Wake (Pa)", "Deviation as read (Pa)", "Pressure (hPa)", "Density (kg/m³)",
                                  "Average loading (Pa)", "Ratio"])
        marked = [row[0] for row in rows if row[header.index("Wake (Pa)")].startswith("≥ ")]
        self.assertEqual(marked, ["6000", "6500", "7000"])
        self.assertTrue(all(row[header.index("Ratio")].startswith("≥ ") for row in rows if row[0] in marked))
        # Left out of every aggregate: the run's ratio over the other six points' dwells alone, the
        # range over their ratios, and the three said to be left out.
        settled = [row for row in experiment.rows if analyze.is_settled(row) and not row.derived["wake_bound"]]
        self.assertEqual(wake["sweeps"]["bounds_left_out"], 3)
        self.assertAlmostEqual(wake["sweeps"]["ratio"], self.sum_ratio(settled), places=12)
        measured = [point["local_loading_ratio"] for point in wake["points"] if not point["bound"]]
        self.assertIn(f"runs {min(measured):.2f} to {max(measured):.2f} (3 bound point(s) left out, marked ≥)",
                      analyze.ratio_words(experiment, wake))

    def test_a_bound_is_noted_against_the_base_either_side(self):
        # The railing propeller against a baseline at equal speed, its three bounds noted; a
        # propeller against it at equal thrust, the base's bounds noted wherever they stand beside
        # the point.
        parent = os.path.join(self.folder, "bound_pairs")
        setup = fake_experiment.Setup(name="rail", microphones=("bottom",), wake_scale=40.0)
        base = fake_experiment.make_experiment(parent, fake_experiment.baseline_setup(setup))
        railing = fake_experiment.make_experiment(parent, dataclasses.replace(setup, base=base.id))
        plain = fake_experiment.make_experiment(parent, a_later_propeller(setup, "plain", 2, wake_scale=1.0,
                                                                          base=railing.id))
        analysis = analyze.analyze([plain.folder, railing.folder, base.folder])
        outcomes = {experiment.id: outcome for experiment, outcome in analysis.experiments}
        rows = [row for row in outcomes[railing.id]["comparison"]["rows"] if row["quantity"] == "wake_corrected_pa"]
        noted = {row["target_rpm"]: row["note"] for row in rows}
        self.assertEqual({target for target, note in noted.items() if note == analyze.EXPERIMENT_AT_FULL_SCALE},
                         {6000.0, 6500.0, 7000.0})
        self.assertTrue(all(note == "" for target, note in noted.items() if target < 6000.0))
        rows = [row for row in outcomes[plain.id]["comparison"]["rows"]
                if row["quantity"] in analyze.WAKE_COMPARED and row["axis"] == "thrust_g" and row["base_value"] is not None]
        self.assertTrue(rows)
        for row in rows:
            beside = any(target >= 6000.0 for target in row["neighbours"])
            self.assertEqual(row["note"] == analyze.BASE_AT_FULL_SCALE, beside, row)
        experiment = next(each for each, _ in analysis.experiments if each.id == railing.id)
        words = analyze.wake_comparison_markdown(experiment, outcomes[railing.id], base)
        self.assertIn("| 7000 | 7000 | ≥ ", words)

    def test_a_full_scale_warning_inside_a_window_makes_it_a_bound(self):
        # The board's warning for one read past ±500 Pa, which a line's mean of three can hide: at the
        # third dwell's middle it marks that window alone.
        folder = self.copy_of(self.other, "warned")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        third = [row for row in experiment.rows if row.kind == "dwell"][2]
        middle = (third.start_us + third.end_us) // 2
        with open(os.path.join(folder, "events.csv"), "a", newline="", encoding="utf-8") as file:
            csv.writer(file, lineterminator="\n").writerow(
                [middle, "", "warning", f"warning time_us={middle} code=wake_full_scale text=a read of 512.0 Pa"])
        experiment, _ = analyze.analyze([folder]).experiments[0]
        marked = [row.label for row in experiment.rows if row.derived.get("wake_bound")]
        self.assertEqual(marked, [third.label])

    def warned_after_a_reset(self, name, unmatched=False):
        """**A reset, Retry by id, and `wake_full_scale` warnings by boot**: one in boot 2, at the
        middle of its first dwell; one in a boot 3 with no retry, which wrote no line, at the middle
        of boot 2's second dwell; with `unmatched`, a boot 4 whose retry wrote no line either, so
        that events.csv's boots that wrote are one more than telemetry.csv's runs. (the analysed
        experiment, boot 2's first dwell's label)."""
        made = fake_experiment.make_reset_experiment(os.path.join(self.folder, name), quiet_setup(), 4, 30_000_000)
        experiment, _ = analyze.analyze([made.folder]).experiments[0]
        second = [row for row in experiment.rows if row.kind == "dwell" and row.segment == 1]
        first_middle = (second[0].start_us + second[0].end_us) // 2
        other_middle = (second[1].start_us + second[1].end_us) // 2
        # Boot 1 has a dwell at that very time of its own clock, which must not be marked.
        self.assertTrue(any(row.segment == 0 and row.start_us <= first_middle <= row.end_us
                            for row in experiment.rows if row.kind == "dwell"))

        def warning(time_us):
            return [str(time_us), "", "warning", f"warning time_us={time_us} code=wake_full_scale text=a read of 512 Pa"]

        def boot():
            return ["1000000", "", "boot", f"boot protocol=1 firmware={fake_experiment.FIRMWARE} reset_reason=brownout"]

        def change(rows):
            changed = []
            for row in rows:
                changed.append(row)
                if row[2] == "event" and "kind=retry" in row[3]:
                    changed.append(warning(first_middle))
            changed += [boot(), warning(other_middle)]
            if unmatched:
                changed += [boot(), ["2000000", "", "event", "event time_us=2000000 kind=retry text=nothing left to run"]]
            return changed

        rewrite_rows(os.path.join(made.folder, "events.csv"), change)
        experiment, _ = analyze.analyze([made.folder]).experiments[0]
        return experiment, second[0].label

    def test_a_full_scale_warning_is_placed_in_its_own_boot(self):
        # Boot 2's warning marks boot 2's dwell, not boot 1's at the same time of its own clock; boot
        # 3's, from a boot that wrote no line, marks nothing.
        experiment, label = self.warned_after_a_reset("boots")
        self.assertEqual([row.label for row in experiment.rows if row.derived.get("wake_bound")], [label])

    def test_a_later_boot_s_warning_is_placed_nowhere_when_the_boots_do_not_match(self):
        # One more boot that wrote than telemetry.csv has runs: no later boot's warning can be told
        # to a window, so none is placed.
        experiment, _ = self.warned_after_a_reset("unmatched", unmatched=True)
        self.assertEqual([row.label for row in experiment.rows if row.derived.get("wake_bound")], [])

    def test_the_air_s_inputs_replaced_alone(self):
        experiment, outcome = self.one("no_room", room_sensors=())
        for row in experiment.rows:
            self.assertEqual(row.derived["density_from"], "standard pressure; config.json's temperature; assumed humidity")
            self.assertEqual(row.derived["density_kg_m3"], analyze.air.density(101_325.0, 21.5, 50.0))
        # The wake corrected at standard pressure.
        dwell = [row for row in experiment.rows if row.kind == "dwell"][0]
        self.assertEqual(dwell.derived["wake_corrected_pa"], dwell.derived["wake_zero_line_pa"] * 966.0 / 1013.25)
        words = analyze.air_words(analyze.air_summary(experiment))
        self.assertTrue(words.endswith(": no room sensor read, so standard pressure (1013.25 hPa), config.json's "
                                       "temperature (typed at setup or read at Start) and 50 % humidity (assumed) in "
                                       "every window"), words)
        self.assertNotIn("offset", words)
        # Each window's density from points.csv's own columns, where the sensors answered.
        measured, _ = self.by_id[self.made.id]
        for row in measured.rows:
            columns = row.unchecked_columns
            self.assertEqual(row.derived["density_kg_m3"],
                             analyze.air.density(columns["room_pressure_pa"], columns["room_temperature_c"],
                                                 columns["room_humidity_percent"]))

    def test_without_the_bmp280(self):
        experiment, outcome = self.one("no_bmp", room_sensors=("SHT45",))
        self.assertTrue(all(row.derived["density_from"] == "standard pressure" for row in experiment.rows))
        dwell = [row for row in experiment.rows if row.kind == "dwell"][0]
        self.assertEqual(dwell.derived["wake_corrected_pa"], dwell.derived["wake_zero_line_pa"] * 966.0 / 1013.25)
        words = analyze.air_words(analyze.air_summary(experiment))
        self.assertTrue(words.endswith(": from the SHT45's temperature and humidity, but standard pressure "
                                       "(1013.25 hPa) in place of the BMP280's in every window"), words)
        self.assertNotIn("offset", words)
        self.assertIn("× 966 ÷ p for the window's pressure p in hPa, standard pressure, 1013.25 hPa, for want of the "
                      "BMP280:", analyze.correction_words(experiment, outcome["wake"]["points"]))

    def test_the_air_fact_with_every_sensor(self):
        experiment, _ = self.by_id[self.made.id]
        words = analyze.air_words(analyze.air_summary(experiment))
        windows = [row for row in experiment.rows if row.has_window()]
        pressures = [row.unchecked_columns["room_pressure_pa"] / 100.0 for row in windows]
        densities = [row.derived["density_kg_m3"] for row in windows]
        self.assertTrue(words.startswith(f"ρ {min(densities):.4f} to {max(densities):.4f} kg/m³ over the run (CIPM-2007), "
                                         f"from {min(pressures):.2f} to {max(pressures):.2f} hPa, "), words)
        self.assertIn(f"over its {len(windows)} windows: from the BMP280's pressure as read -- its offset, "
                      "`calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station", words)
        self.assertTrue(words.endswith("and the SHT45's temperature and humidity"), words)

    def test_a_baseline_s_wake_is_the_motor_s_own(self):
        experiment, outcome = self.by_id[self.base.id]
        wake = outcome["wake"]
        self.assertEqual((wake["state"], wake["loading"], wake["ring"]), ("zero", False, None))
        self.assertTrue(all(row.derived.get("average_loading_pa") is None for row in experiment.rows
                            if row.kind == "dwell"))
        own = self.part(self.base.id)
        self.assertNotIn("> **The wake reads zero throughout:**", own)
        section = section_of(own, "### The wake")
        self.assertIn("as it should -- the probe in place and the probe lifted out read alike.", section)
        for absent in ("r/R", "momentum", "No local loading", "Thrust (g)", "What the wake cannot tell"):
            self.assertNotIn(absent, section)
        # Its points folded, the background a propeller's stands on.
        self.assertIn("<details>\n<summary>The wake at each settled point: 9 rows</summary>", section)

    def test_a_dry_run_s_wake_is_still_air(self):
        experiment, outcome = self.one("dry", dry_run=True)
        wake = outcome["wake"]
        self.assertEqual((wake["state"], wake["ring"], wake["loading"], wake["why_not"]),
                         ("dry", None, False, "a dry run turns nothing"))
        self.assertEqual(analyze.wake_markdown(experiment, outcome, None, analyze.Charts()),
                         "### The wake\n\nNot drawn: a dry run turns nothing, so the wake is still air's.")

    def test_without_the_cell(self):
        experiment, outcome, report = self.report_alone("no_cell", cell=False)
        wake = outcome["wake"]
        self.assertEqual((wake["state"], wake["loading"], wake["why_not"]),
                         ("reads", False, "the cell was not read, so the disc's loading is unknown"))
        section = section_of(self.part(experiment.id, report), "### The wake")
        self.assertIn("No local loading: the cell was not read, so the disc's loading is unknown.", section)
        self.assertNotIn("Average loading (Pa)", section)
        _, rows = csv_rows(os.path.join(self.folder, "no_cell_report"), "wake.csv")
        self.assertTrue(rows and all(row["note"] == wake["why_not"] for row in rows))

    def pushing(self, name, wake_scale):
        """A propeller turned the wrong way for its blades: its config.json's `counts_per_gram`
        negated, so that every thrust is below zero, its wake × `wake_scale`."""
        made = self.made_alone(name, wake_scale=wake_scale)
        path = os.path.join(made.folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["parameters"]["counts_per_gram"] = -config["parameters"]["counts_per_gram"]
        with open(path, "w", encoding="utf-8") as file:
            json.dump(config, file)
        return analyze.analyze([made.folder]).experiments[0]

    def test_a_pushing_propeller_samples_no_ring(self):
        # Its slipstream leaves upward: a still mouth is no probe lifted out, a suction at it no
        # ring's loading, and neither is given a ring or a ratio.
        for name, wake_scale in (("pushing_still", 0.0), ("pushing_suction", -1.0)):
            experiment, outcome = self.pushing(name, wake_scale)
            wake = outcome["wake"]
            self.assertTrue(all(row.derived["thrust_zero_line_g"] < 0 for row in experiment.rows if row.kind == "dwell"))
            self.assertEqual((wake["state"], wake["ring"], wake["loading"]), ("pushing", None, False), name)
            self.assertTrue(wake["why_not"].startswith("the propeller pushes"))
            self.assertTrue(all(row.derived["local_loading_ratio"] is None for row in experiment.rows
                                if row.kind == "dwell"))
            self.assertIsNone(analyze.lifted_out_banner(experiment, wake))
            words = analyze.wake_markdown(experiment, outcome, None, analyze.Charts())
            self.assertTrue(words.startswith("### The wake\n\n"))
            self.assertIn("**The propeller pushes**", words)
            for absent in ("r/R", "lifted out", "came through the disc"):
                self.assertNotIn(absent, words)

    def test_at_equal_thrust_against_another_propeller(self):
        # p09b's ring is loaded 1.2 times p08a's at every thrust: its wake and its ratio 20 % above.
        _, outcome = self.by_id[self.other.id]
        rows = [row for row in outcome["comparison"]["rows"] if row["axis"] == "thrust_g"]
        ratios = [row for row in rows if row["quantity"] == "local_loading_ratio" and row["note"] == ""]
        wakes = [row for row in rows if row["quantity"] == "wake_corrected_pa" and row["note"] == ""]
        self.assertGreaterEqual(len(ratios), 7)
        for row in ratios + wakes:
            self.assertAlmostEqual(row["value"] / row["base_value"], 1.2, delta=0.02)
            self.assertAlmostEqual(row["delta_percent"], 20.0, delta=2.0)
        # Each side's value the ratio of sums at its points, as the table gives it.
        experiment, own = self.by_id[self.other.id]
        points = {point["target_rpm"]: point["local_loading_ratio"] for point in own["wake"]["points"]}
        for row in ratios:
            self.assertEqual(row["value"], points[row["target_rpm"]])
        section = section_of(self.part(self.other.id), "### The wake's loading")
        self.assertIn("**Against the base at equal thrust.**", section)
        self.assertIn("**r/R = 0.", section)

    def test_against_a_baseline_the_wake_in_pascals_alone(self):
        _, outcome = self.by_id[self.made.id]
        rows = [row for row in outcome["comparison"]["rows"] if row["quantity"] in analyze.WAKE_COMPARED]
        self.assertTrue(rows)
        self.assertEqual({(row["axis"], row["quantity"]) for row in rows}, {("rpm", "wake_corrected_pa")})
        self.assertTrue(all(row["delta_percent"] is None for row in rows))
        # The table folded: the wake again, beside a base of about 0 Pa.
        section = section_of(self.part(self.made.id), "### The wake's loading")
        self.assertIn("<details>\n<summary>The wake against the base: 9 rows</summary>", section)

    def test_wake_csv_holds_each_point_s_values(self):
        # Each value worked out here from points.csv's own room columns and the dwells' wakes and
        # thrusts, never from the analyzer's air.
        header, rows = csv_rows(self.out, "wake.csv")
        self.assertEqual(header, ["experiment", "dry_run", "kind"] + list(analyze.WAKE_COLUMNS)
                         + ["diameter_mm", "ring_mm", "ring_share", "wake_state", "note"])
        experiment, outcome = self.by_id[self.made.id]
        written = {float(row["target_rpm"]): row for row in rows if row["experiment"] == self.made.id}
        self.assertEqual(len(written), 9)

        def mean(values):
            return sum(values) / len(values)

        for target, dwells in self.settled_by_target(experiment).items():
            row = written[target]
            pressures = [dwell.unchecked_columns["room_pressure_pa"] for dwell in dwells]
            temperatures = [dwell.unchecked_columns["room_temperature_c"] for dwell in dwells]
            wakes = [dwell.derived["wake_zero_line_pa"] * 966.0 / (pressure / 100.0)
                     for dwell, pressure in zip(dwells, pressures)]
            loadings = [analyze.air.average_loading(dwell.derived["thrust_zero_line_g"], 100.0) for dwell in dwells]
            for name, expected in (("air_pressure_hpa", mean(pressures) / 100.0),
                                   ("air_temperature_c", mean(temperatures)), ("air_humidity_percent", 45.0),
                                   ("density_kg_m3", mean([analyze.air.density(pressure, temperature, 45.0)
                                                           for pressure, temperature in zip(pressures, temperatures)])),
                                   ("correction", 966.0 / (mean(pressures) / 100.0)),
                                   ("wake_corrected_pa", mean(wakes)),
                                   ("wake_zero_line_pa", mean([dwell.derived["wake_zero_line_pa"] for dwell in dwells])),
                                   ("average_loading_pa", mean(loadings)),
                                   ("local_loading_ratio", sum(wakes) / sum(loadings))):
                self.assertAlmostEqual(float(row[name]), expected, delta=1e-9 * max(1.0, abs(expected)),
                                       msg=f"{target} {name}")
            self.assertEqual((row["sweeps"], row["dwells"], row["wake_bound"], row["density_from"]),
                             ("2", "2", "no", "measured"))
            self.assertEqual((row["diameter_mm"], row["wake_state"], row["note"]), ("100.0", "reads", ""))
        base = [row for row in rows if row["experiment"] == self.base.id]
        self.assertTrue(all(row["local_loading_ratio"] == "" and row["note"].startswith("a baseline") for row in base))

    def test_points_and_experiments_csv_gain_their_air_and_wake_columns(self):
        experiment, outcome = self.by_id[self.made.id]
        header, rows = csv_rows(self.out, "points.csv")
        # The room sensors' own readings come after these, then each made the room's
        # (test_room_sensors.py), and the watch's vibration column, appended after them, last.
        own = len(analyze.air.ROOM_SENSOR_COLUMNS) + len(analyze.air.ROOM_CORRECTED_COLUMNS)
        appended = len(analyze.APPENDED_UNCHECKED_COLUMNS)
        self.assertEqual(header[-appended:], list(analyze.APPENDED_UNCHECKED_COLUMNS))
        self.assertEqual(header[-own - appended:-appended],
                         list(analyze.air.ROOM_SENSOR_COLUMNS + analyze.air.ROOM_CORRECTED_COLUMNS))
        self.assertEqual(header[-own - appended - len(analyze.AIR_AND_WAKE_COLUMNS):-own - appended],
                         ["air_pressure_pa", "air_temperature_c", "air_humidity_percent", "density_kg_m3",
                          "density_from", "wake_bound", "average_loading_pa", "local_loading_ratio"])
        written = [row for row in rows if row["experiment"] == self.made.id]
        self.assertEqual(len(written), len(experiment.rows))
        for row, window in zip(written, experiment.rows):
            columns = window.unchecked_columns
            self.assertEqual(float(row["air_pressure_pa"]), columns["room_pressure_pa"])
            self.assertEqual(float(row["air_temperature_c"]), columns["room_temperature_c"])
            self.assertEqual(float(row["air_humidity_percent"]), 45.0)
            self.assertEqual(float(row["density_kg_m3"]),
                             analyze.air.density(columns["room_pressure_pa"], columns["room_temperature_c"], 45.0))
            self.assertEqual(row["density_from"], "measured")
            if window.kind == "dwell":
                self.assertEqual(row["wake_bound"], "no")
                self.assertEqual(float(row["average_loading_pa"]),
                                 analyze.air.average_loading(window.derived["thrust_zero_line_g"], 100.0))
                self.assertEqual(float(row["local_loading_ratio"]), window.derived["local_loading_ratio"])
            else:
                self.assertEqual((row["average_loading_pa"], row["local_loading_ratio"]), ("", ""))
        header, rows = csv_rows(self.out, "experiments.csv")
        # The board's health's four columns come after these (tools/analyzer/health.py), then the room
        # sensors', then each made the room's (test_room_sensors.py), then each core's load, last.
        sensors = (len(analyze.air.SENSOR_SUMMARY_COLUMNS) + len(analyze.air.CORRECTED_SUMMARY_COLUMNS)
                   + len(analyze.health.CORE_SUMMARY_COLUMNS))
        self.assertEqual(header[-sensors:],
                         list(analyze.air.SENSOR_SUMMARY_COLUMNS + analyze.air.CORRECTED_SUMMARY_COLUMNS
                              + analyze.health.CORE_SUMMARY_COLUMNS))
        header = header[:-sensors]
        self.assertEqual(header[-4:], list(analyze.health.SUMMARY_COLUMNS))
        self.assertEqual(header[-17:-4], ["air_pressure_low_hpa", "air_pressure_high_hpa", "density_low_kg_m3",
                                        "density_high_kg_m3", "density_from", "room_pressure_offset_pa", "diameter_mm",
                                        "wake_state", "wake_ring_mm", "wake_ring_share", "wake_bounds",
                                        "local_loading_ratio", "local_loading_ratio_spread_percent"])
        row = next(row for row in rows if row["experiment"] == self.made.id)
        windows = [window for window in experiment.rows if window.has_window()]
        pressures = [window.unchecked_columns["room_pressure_pa"] / 100.0 for window in windows]
        densities = [analyze.air.density(window.unchecked_columns["room_pressure_pa"],
                                         window.unchecked_columns["room_temperature_c"], 45.0) for window in windows]
        self.assertEqual((float(row["air_pressure_low_hpa"]), float(row["air_pressure_high_hpa"])),
                         (min(pressures), max(pressures)))
        self.assertEqual((float(row["density_low_kg_m3"]), float(row["density_high_kg_m3"])),
                         (min(densities), max(densities)))
        self.assertLess(min(densities), max(densities))
        self.assertEqual((row["density_from"], row["room_pressure_offset_pa"], row["diameter_mm"], row["wake_state"],
                          row["wake_bounds"]), ("measured", "0.0", "100.0", "reads", "0"))
        self.assertEqual(float(row["wake_ring_share"]), outcome["wake"]["ring"]["share"])
        self.assertEqual(float(row["local_loading_ratio"]), outcome["wake"]["sweeps"]["ratio"])
        self.assertAlmostEqual(float(row["local_loading_ratio_spread_percent"]), 3.01, delta=0.05)
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        for experiment_document in document["experiments"]:
            self.assertIn("air", experiment_document)
            self.assertIn("wake", experiment_document)
        settings = document["analyzer"]["settings"]
        self.assertEqual((settings["sdp810_calibration_hpa"], settings["wake_full_scale_pa"], settings["wake_zero_pa"],
                          settings["ratio_loading_least_pa"]), (966.0, 500.0, 0.5, 2.0))

    def test_the_room_s_air_table(self):
        experiment, _ = self.by_id[self.made.id]
        own = self.part(self.made.id)
        # The room sensors' table first (test_room_sensors.py), then each window's air after its words.
        header, _, _ = table_after(own, "### The room's air")
        self.assertEqual(header[0], "Sensor")
        words = next(line for line in own.split("\n") if line.startswith("Each window's air"))
        header, _, rows = table_after(own, words)
        self.assertEqual(header, ["Window", "Pressure (hPa)", "Temperature (°C)", "Humidity (%)", "Density (kg/m³)",
                                  "From"])
        windows = [window for window in experiment.rows if window.has_window()]
        self.assertEqual(len(rows), len(windows))
        for row, window in zip(rows, windows):
            columns = window.unchecked_columns
            self.assertEqual(row[1:5], [f"{columns['room_pressure_pa'] / 100.0:.2f}", f"{columns['room_temperature_c']:.2f}",
                                        "45.00", f"{window.derived['density_kg_m3']:.4f}"])
            self.assertEqual(row[5], "measured")

    def test_the_report(self):
        self.assertEqual(self.status, analyze.EXIT_PASSED)
        own = self.part(self.made.id)
        section = section_of(own, "### The wake's loading")
        for chart in ("wake_against_speed", "wake_against_thrust", "local_loading_against_thrust"):
            self.assertIn(f"_{chart}.svg)", section)
        self.assertIn("**Each sweep's ratio**", section)
        self.assertIn("- **Air:** ρ ", own)
        self.assertIn("- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`", own)
        self.assertIn("### The room's air", own)
        header, _, _ = table_after(own, "### The dwells and the silences")
        self.assertIn("Wake (Pa)", header)
        # After the acoustics, so that the deltas and the headlines that sum them up stay together,
        # and before the vibration, here its one sentence without the sensor, and the dwells' table.
        headings = [text for level, text in heading_texts(own) if level == 3]
        self.assertEqual(headings[headings.index("Against the base") + 1], "Which is louder")
        self.assertLess(headings.index("The noise across the run"), headings.index("The wake's loading"))
        after = headings.index("The wake's loading") + 1
        self.assertEqual(headings[after:after + 2], ["Vibration", "The dwells and the silences"])
        # What the wake cannot tell, said once, under the first propeller, p09b; p08a's links to it.
        self.assertEqual(self.report.count("**What the wake cannot tell.**"), 1)
        self.assertIn("**What the wake cannot tell.**", self.part(self.other.id))
        _, anchor, _ = analyze.experiment_headings([self.other.id, self.made.id, self.base.id])[0]
        self.assertIn(f"**What the wake cannot tell:** as under [`{self.other.id}`](#{anchor})'s wake.", section)
        # Every experiment's wake together, the baseline among them; the ratio of the two propellers.
        together = section_of(self.report, "## The experiments together")
        for chart in ("together_05_wake_against_speed", "together_06_wake_against_thrust",
                      "together_07_local_loading_against_thrust"):
            self.assertIn(chart, together)
        self.assertIn("**The wake.** The wake probe's reading at its mouth, less its zero line and × 966 ÷ p, of every "
                      "experiment that turned with the probe in place: against speed, against thrust and each "
                      "propeller's local loading's ratio against thrust.", together)

    def test_without_the_sdp810(self):
        experiment, outcome, report = self.report_alone("no_wake", wake=False)
        self.assertEqual(outcome["wake"]["state"], "none")
        charts = analyze.Charts()
        words = analyze.wake_markdown(experiment, outcome, None, charts)
        self.assertIn("No wake's pressure: config.json names no SDP810", words)
        self.assertEqual(charts.files, [])
        header, _, _ = table_after(self.part(experiment.id, report), "### The dwells and the silences")
        self.assertNotIn("Wake (Pa)", header)
        _, rows = csv_rows(os.path.join(self.folder, "no_wake_report"), "wake.csv")
        self.assertTrue(rows and all(row["correction"] == "" and row["wake_corrected_pa"] == "" for row in rows))

    def test_the_experiments_together_leave_out_a_lifted_probe(self):
        lifted = self.made_alone("together_lifted", wake_scale=0.0, started=self.setup.started
                                 + datetime.timedelta(hours=5))
        analysis = analyze.analyze([lifted.folder, self.other.folder, self.made.folder])
        words = analyze.together_wake_markdown(analysis, analyze.Charts())
        self.assertIn(f"Left out, as its wake reads zero throughout, the probe lifted out: `{lifted.id}`.", words)

    def test_the_experiments_together_name_each_diameter(self):
        parent = os.path.join(self.folder, "diameters")
        large = fake_experiment.make_experiment(parent, dataclasses.replace(self.setup, sweeps=1))
        small = fake_experiment.make_experiment(parent, a_later_propeller(self.setup, "p75", 3, sweeps=1,
                                                                          diameter_mm=75, base=large.id))
        analysis = analyze.analyze([large.folder, small.folder])
        figures, words = kept_figures(self, analyze.together_wake_markdown, analysis, analyze.Charts())
        self.assertIn("**Their diameters differ**, 75 and 100 mm, each named in the legends", words)
        self.assertEqual(words.count("Their diameters differ"), 1)
        self.assertEqual(len(figures), 3)
        ratio = figures[2].axes[0]
        labels = [text.get_text() for text in ratio.get_legend().get_texts()]
        # Each run named by its propeller and diameter, its legs' marks, then the average's line.
        names = analyze.run_labels([experiment for experiment, _ in analysis.experiments])
        self.assertEqual((names[large.id], names[small.id]), ("p08a, 100 mm", "p75, 75 mm"))
        self.assertEqual(labels, [names[large.id], names[small.id], "up leg", "down leg", "the average loading"])
        # The average's dotted line at 1.
        self.assertTrue(any(list(line.get_ydata()) == [1.0, 1.0] for line in ratio.lines))
        # Each experiment's own chart of the ratio draws a base of another diameter not at all, and
        # says why; its wake against thrust draws it.
        experiment, outcome = next((each, found) for each, found in analysis.experiments if each.id == small.id)
        base = next(each for each, _ in analysis.experiments if each.id == large.id)
        figures, drawn = kept_figures(self, analyze.wake_charts, experiment, outcome["wake"], base, True,
                                      analyze.Charts())
        bases = [any(text.get_text().startswith("base ") for text in figure.axes[0].get_legend().get_texts())
                 for figure in figures]
        self.assertEqual(bases, [True, True, False])
        self.assertIn("is not drawn: its diameter, 100 mm, is not this one's, 75 mm, so its mouth samples another "
                      "ring.", drawn[2])

    def test_a_baseline_is_drawn_against_the_speed_alone(self):
        experiment, outcome = self.by_id[self.made.id]
        base, _ = self.by_id[self.base.id]
        figures, drawn = kept_figures(self, analyze.wake_charts, experiment, outcome["wake"], base, True,
                                      analyze.Charts())
        bases = [any(text.get_text().startswith("base ") for text in figure.axes[0].get_legend().get_texts())
                 for figure in figures]
        self.assertEqual(bases, [True, False, False])
        self.assertIn("The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against "
                      "speed.", drawn[1])
        # Between propellers of one diameter, the ratio's chart draws the base.
        other, own = self.by_id[self.other.id]
        figures, _ = kept_figures(self, analyze.wake_charts, other, own["wake"], experiment, True, analyze.Charts())
        bases = [any(text.get_text().startswith("base ") for text in figure.axes[0].get_legend().get_texts())
                 for figure in figures]
        self.assertEqual(bases, [True, True, True])


def one_line_as_written(text):
    """A hostile text as the report must show it: each of its line ends a space, as it holds no other
    control character."""
    return text.replace("\r", " ").replace("\n", " ")


def heading_texts(report):
    """**report.md's headings**, as (level, the text a viewer shows), in order: each code span's
    text in place of the span."""
    found = []
    for line in report.split("\n"):
        heading = re.fullmatch(r"(#{1,6}) (.+)", line)
        if heading is None:
            continue
        shown = re.sub(r"(`+)(.+?)\1", lambda span: held_text(span.group(0)), heading.group(2))
        found.append((len(heading.group(1)), shown))
    return found


def github_anchors(texts):
    """**The anchors GitHub gives headings**, in order, as its github-slugger makes them: the text in
    lower case, everything but a letter, a digit, `_`, `-` and a space left out, each space a hyphen;
    an anchor given before numbered `-1`, `-2` ..., the first number not taken."""
    occurrences = {}
    anchors = []
    for text in texts:
        slug = re.sub(r"[^\w\- ]", "", text.lower()).replace(" ", "-")
        anchor = slug
        while anchor in occurrences:
            occurrences[slug] += 1
            anchor = f"{slug}-{occurrences[slug]}"
        occurrences[anchor] = 0
        anchors.append(anchor)
    return anchors


#: **The punctuation VS Code's preview leaves out of an anchor** (its githubSlugifier's list).
CODE_PUNCTUATION = re.compile("[\\]\\[!/'\"#$%&()*+,.:;<=>?@\\\\^{|}~`。，、；：？！…—·ˉ¨‘’“”々～‖∶＂＇｀｜〃〔〕〈〉《》「」『』．〖〗【】（）［］｛｝]")


def code_slug(text):
    """**VS Code's preview's slug of a heading's text**: trimmed and in lower case, each run of white
    space a hyphen, its punctuation left out, the hyphens at either end taken off, and encoded as
    JavaScript's encodeURI encodes."""
    slug = re.sub(r"\s+", "-", text.strip().lower())
    slug = CODE_PUNCTUATION.sub("", slug)
    slug = re.sub(r"^-+", "", slug)
    slug = re.sub(r"-+$", "", slug)
    return urllib.parse.quote(slug, safe="-_.!~*'();/?:@&=+$,#")


def code_anchors(texts):
    """**The anchors VS Code's preview gives headings**, in order: a slug given before numbered `-1`,
    `-2` ..., counted by the slug alone, a numbered one never itself kept."""
    counts = {}
    anchors = []
    for text in texts:
        slug = code_slug(text)
        if slug in counts:
            counts[slug] += 1
            slug = code_slug(f"{slug}-{counts[slug]}")
        else:
            counts[slug] = 0
        anchors.append(slug)
    return anchors


def png_chunks(data):
    """**A PNG file's chunks**, (type, data), in order, after its eight-byte signature."""
    chunks = []
    position = 8
    while position < len(data):
        length = struct.unpack(">I", data[position:position + 4])[0]
        chunks.append((data[position + 4:position + 8], data[position + 8:position + 8 + length]))
        position += 12 + length
    return chunks


class MarkdownReport(Temporary):
    """**The report in Markdown, and its charts** (doc/analysis.md, "The analyzer"): every text from
    an input literal, by its rule on the raw text, and the notes named apart from the problems; each
    chart a file of its own in charts/, its name safe whatever the id, linked once, and an earlier
    run's chart never; each SVG standalone and opaque, or a PNG at 150 dots an inch with --png; a
    base's id drawn in the legends as it is, whatever it holds; the same bytes from two runs; the
    experiments table's links the anchors GitHub and VS Code make of its headings; a table of more
    than 40 rows folded; and every line ending with a newline and none with a space."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        # A propeller with its tones against its baseline, one microphone each, and loose recordings,
        # a microphone's and the vibration's: every kind of chart.
        setup = quiet_setup(tones_db=TONES_DB)
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.manual = os.path.join(cls.folder, "manual")
        os.makedirs(cls.manual)
        fake_experiment.write_audio(os.path.join(cls.manual, "31_bottom.wav"), tone(1000.0, 42_042.6, seconds=2.0))
        swing = 100 * numpy.sin(numpy.arange(1880) / 5.0)
        axes = [numpy.round(swing + offset).astype(numpy.int64) for offset in (0, 0, 2048)]
        fake_experiment.write_vibration(os.path.join(cls.manual, "32_vibration.wav"), axes, numpy.arange(1880), 1880.0)
        cls.inputs = [cls.made.folder, cls.base.folder, cls.manual]
        cls.out = os.path.join(cls.folder, "report")
        cls.status, cls.printed = run_main([*cls.inputs, "--out", cls.out])
        cls.report = report_of(cls.out)

    def test_a_text_from_an_input_is_a_code_span_by_its_rule(self):
        # The fence a backtick longer than the longest run inside; a space either end where the text
        # begins or ends with a backtick or a space, not where it is all spaces; each control
        # character and line separator a space; nothing for none.
        cases = (("p08a", "`p08a`"), ("a`b", "``a`b``"), ("``a", "``` ``a ```"), ("a`", "`` a` ``"),
                 (" a", "`  a `"), ("a ", "` a  `"), ("   ", "`   `"), ("a\nb\r\nc\td\u2028e\x00f", "`a b  c d e f`"),
                 (5, "`5`"), (None, ""), ("", ""))
        for text, written in cases:
            self.assertEqual(analyze.literal(text), written, repr(text))
        # In a table, each `|` escaped, a backslash before it in the text too.
        self.assertEqual(analyze.literal("a|b"), "`a|b`")
        self.assertEqual(analyze.literal("a|b", in_table=True), "`a\\|b`")
        self.assertEqual(analyze.literal("a\\|b", in_table=True), "`a\\\\|b`")
        # Each read back as CommonMark reads a code span, and a table its cell, is the text.
        for text in ("p08a", "a`b", "``a", "a`", " a", "a ", "a|b `|` c ", "x\\|y"):
            self.assertEqual(held_text(analyze.literal(text)), text, text)
            self.assertEqual(held_text(analyze.literal(text, in_table=True), in_table=True), text, text)
        # An image's description: each ASCII punctuation character after a backslash.
        self.assertEqual(analyze.alt_text("31_bottom.wav"), "31\\_bottom\\.wav")
        self.assertEqual(analyze.alt_text("a]b\n(c) ä"), "a\\]b \\(c\\) ä")

    def test_hostile_text_comes_out_literal(self):
        # An experiment whose every text from an input is made to be read as Markdown or HTML: in
        # config.json its description, name, state, id, kind, propeller, firmware, start, sweeps,
        # dwell, wake sensor, microphones, base and the member its offsets are in; the folder it lies
        # in; in points.csv a column, a kind of zero and the flags of a dwell and of a zero; and a
        # row of events.csv. Beside it its base by that id, the source of its kv made so too, and two
        # loose recordings and a missing input, each under such a name. In report.md each is a code
        # span holding the text on one line, nothing of any of them outside one, every table's row
        # as many cells as its header, and no line beginning with what followed a line end in them;
        # each chart is named safely and is XML, and those that draw the base name it on one line.
        folder = self.copy_of(self.made, HOSTILE_FOLDER)
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config.update(description=HOSTILE_DESCRIPTION, name=HOSTILE_NAME, state=HOSTILE_STATE, id=HOSTILE_ID,
                      kind=HOSTILE_NAME, firmware=HOSTILE_STATE, started=HOSTILE_STATE, wake_sensor=HOSTILE_STATE,
                      microphones=["top", HOSTILE_STATE, "bottom"], base=HOSTILE_BASE_ID)
        config["propeller"]["id"] = HOSTILE_NAME
        config["sweep"].update(sweeps=HOSTILE_STATE, dwell_s=HOSTILE_NAME)
        # The offsets' member renamed in its place: the analyzer takes the first member of
        # calibration whose name says offset and which holds the positions.
        calibration = {}
        for name, value in config["calibration"].items():
            calibration[HOSTILE_OFFSETS if name == "microphone_offsets_db" else name] = value
        config["calibration"] = calibration
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)

        def hostile_points(rows):
            # A column protocol.md does not give, its cells empty; the flag after the first dwell's
            # own and the first zero's; and a row of a kind of zero protocol.md does not give, as
            # the first zero's.
            header = rows[0]
            kind = header.index("kind")
            flags = header.index("flags")
            firsts = {}
            for row in rows[1:]:
                firsts.setdefault(row[kind], row)
            for wanted in ("dwell", "zero_before"):
                row = firsts[wanted]
                row[flags] = ";".join(word for word in (row[flags], HOSTILE_STATE) if word)
            odd_zero = list(firsts["zero_before"])
            odd_zero[kind] = HOSTILE_ZERO
            rows.append(odd_zero)
            header.append(HOSTILE_COLUMN)
            for row in rows[1:]:
                row.append("")
            return rows

        def with_a_note(rows):
            # A note after the last event, its client and its text made to be read as Markdown.
            header = rows[0]
            note = [""] * len(header)
            note[header.index("time_us")] = rows[-1][header.index("time_us")]
            note[header.index("client")] = HOSTILE_STATE
            note[header.index("kind")] = "note"
            note[header.index("text")] = HOSTILE_DESCRIPTION
            rows.append(note)
            return rows

        rewrite_rows(os.path.join(folder, "points.csv"), hostile_points)
        rewrite_rows(os.path.join(folder, "events.csv"), with_a_note)
        base = self.copy_of(self.base, "hostile_base")
        path = os.path.join(base, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["id"] = HOSTILE_BASE_ID
        config["parameters"]["kv_source"] = HOSTILE_STATE
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        loose = os.path.join(self.folder, "hostile_loose")
        os.makedirs(loose)
        recording = os.path.join(loose, HOSTILE_RECORDING)
        vibration = os.path.join(loose, HOSTILE_VIBRATION)
        shutil.copyfile(os.path.join(self.manual, "31_bottom.wav"), recording)
        shutil.copyfile(os.path.join(self.manual, "32_vibration.wav"), vibration)
        missing = os.path.join(self.folder, HOSTILE_MISSING)
        out = os.path.join(self.folder, "hostile_report")
        status, _ = run_main([folder, base, recording, vibration, missing, "--out", out])
        # The column is a problem with the folder's files, the missing input one with the inputs.
        self.assertEqual(status, analyze.EXIT_FAILED)
        report = report_of(out)
        # What a viewer reads as Markdown: the text outside every code span, less each ASCII
        # punctuation character after a backslash, which CommonMark reads as itself and an image's
        # description holds, a loose recording's name there.
        outside = re.sub("\\\\[" + re.escape(string.punctuation) + "]", "", outside_code_spans(report))
        for part in HOSTILE_PARTS:
            self.assertNotIn(part, outside, part)
        self.assertNotIn("\r", report)
        lines = report.split("\n")
        for text in (HOSTILE_DESCRIPTION, HOSTILE_NAME, HOSTILE_STATE, HOSTILE_COLUMN, HOSTILE_ID, HOSTILE_BASE_ID):
            for line in re.split(r"\r?\n", text)[1:]:
                begun = [written for written in lines if written == line or written.startswith(line + " ")]
                self.assertEqual(begun, [], line)
        for number, line in enumerate(lines):
            if line.startswith("|"):
                table_header = number
                while lines[table_header - 1].startswith("|"):
                    table_header -= 1
                self.assertEqual(len(table_cells(line)), len(table_cells(lines[table_header])), line)
        # No HTML but the folding of a long table, no entity, and every line clean at its end.
        self.assertEqual([tag for tag in re.findall(r"<[^>]*>", outside)
                          if tag not in ("<details>", "</details>", "<summary>", "</summary>")], [])
        self.assertNotIn("&", outside)
        self.assertTrue(report.endswith("\n") and not report.endswith("\n\n"))
        self.assertEqual([line for line in lines if line != line.rstrip()], [])

        # Each text where the report gives it. The experiment's heading is its place, as its id gives
        # no anchor both viewers agree on, the id under it; the base's likewise.
        self.assertIn(f"\n## Experiment 1\n\n{analyze.literal(HOSTILE_ID)}\n\n", report)
        self.assertIn(f"\n## Experiment 2\n\n{analyze.literal(HOSTILE_BASE_ID)}\n\n", report)
        section = section_of(report, "## Experiment 1")

        def fact(name, part=section):
            """The value of the fact `name` among the facts of an experiment's section `part`, those
            before its first part, as the loudest point has facts of its own."""
            start = f"- **{name}:** "
            facts = part[:part.index("\n### ")]
            found = [line[len(start):] for line in facts.split("\n") if line.startswith(start)]
            self.assertEqual(len(found), 1, name)
            return found[0]

        for name, text in (("Kind", HOSTILE_NAME), ("Name", HOSTILE_NAME), ("Propeller", HOSTILE_NAME),
                           ("State", HOSTILE_STATE), ("Firmware", HOSTILE_STATE), ("Started", HOSTILE_STATE),
                           ("Sweeps", HOSTILE_STATE), ("Dwell", HOSTILE_NAME + " s"),
                           ("Description", HOSTILE_DESCRIPTION), ("Where", folder)):
            self.assertEqual(held_text(fact(name)), one_line_as_written(text), name)
        microphones = analyze.literal(", ".join(["top", HOSTILE_STATE, "bottom"]))
        self.assertEqual(fact("Sensors"), f"cell: calibrated; wake: {analyze.literal(HOSTILE_STATE)}; vibration: none; "
                                          f"microphones: {microphones}")
        self.assertEqual(fact("Base"), f"{analyze.literal(HOSTILE_BASE_ID)} (from config.json; drawn in grey)")
        self.assertIn(one_line_as_written(HOSTILE_STATE),
                      held_text(fact("kv measured", section_of(report, "## Experiment 2"))))
        # The base where the charts draw it, thrust, power and the microphone's level, and in the
        # deltas' words; where the offsets come from, under the files and in the acoustics' words.
        # Named by its run's label, the motor alone and its name, its id beside, each literal.
        named = f"The base, {analyze.literal('the motor alone (base01)')} ({analyze.literal(HOSTILE_BASE_ID)}), "
        # Thrust, power and the microphone's level against speed, and the level above 18 kHz; the
        # blade-passing tone's caption goes on.
        self.assertEqual(section.count(named + "as a thin grey line without markers."), 4)
        self.assertEqual(section.count(named + "as a thin grey line without markers, its tone at the same order of its "
                                               "own speed."), 1)
        self.assertIn(named + "at each settled point's mean speed", section)
        offsets = analyze.literal(f"config.json's calibration.{HOSTILE_OFFSETS}")
        self.assertIn(f"Microphone offsets: {offsets}.", section)
        self.assertIn(f"dB SPL less the position's offset ({offsets})", section)
        # The comparison with the base (analysis.md, "Comparisons and verdicts"): the base where "Which
        # is louder" names it and in its note, and where the spectra per point do, each literal.
        louder = section_of(section, "### Which is louder")
        self.assertIn(f"Each settled point against the base, {analyze.literal(HOSTILE_BASE_ID)}, at equal thrust",
                      louder)
        # Its levels in its own offsets' words, never the base's.
        self.assertIn(f"Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset ({offsets})",
                      louder)
        self.assertIn(f" As the base, {analyze.literal(HOSTILE_BASE_ID)}, is a baseline, the two are compared at equal "
                      "speed only", louder)
        notes = [line[2:] for line in louder.split("\n") if line.startswith("* ")]
        self.assertEqual([held_text(span) for span in notes],
                         [f"the base {one_line_as_written(HOSTILE_BASE_ID)} is a baseline, compared at equal speed only: "
                          "a baseline makes no thrust, and its sound at a speed is the drive's, a background"])
        self.assertIn(f"Dotted, in each microphone's colour, the base's, {analyze.literal(HOSTILE_BASE_ID)}'s, settled "
                      "point nearest in speed", section_of(section, "### Spectra per point"))
        problem = [line[2:] for line in lines if line.startswith("- ") and "points.csv has column(s)" in line]
        self.assertEqual([held_text(span) for span in problem],
                         [f"points.csv has column(s) protocol.md does not give it: {one_line_as_written(HOSTILE_COLUMN)}"])
        note = [line[2:] for line in lines if line.startswith("* ") and "config.json's id is" in line]
        self.assertEqual([held_text(span) for span in note],
                         [f"config.json's id is {HOSTILE_ID}, its folder {self.made.id}",
                          f"config.json's id is {one_line_as_written(HOSTILE_BASE_ID)}, its folder {self.base.id}"])
        # The experiments table: the kind, the state and the base, pipes escaped, and the link.
        header, _, rows = table_after(report, "## Experiments")
        self.assertEqual(len(rows), 2)
        self.assertEqual(held_text(rows[0][header.index("Kind")], in_table=True), one_line_as_written(HOSTILE_NAME))
        self.assertEqual(held_text(rows[0][header.index("State")], in_table=True), one_line_as_written(HOSTILE_STATE))
        # The base named by its run's label first, its id beside, each literal.
        self.assertEqual(rows[0][header.index("Base")], analyze.literal("the motor alone (base01)", in_table=True)
                         + ", " + analyze.literal(HOSTILE_BASE_ID, in_table=True) + " (here)")
        link = re.fullmatch(r"\[(.+)\]\(#experiment-1\)", rows[0][0])
        self.assertIsNotNone(link, rows[0][0])
        self.assertEqual(held_text(link.group(1), in_table=True), HOSTILE_ID)
        # The odd zero by its kind, and the flags, in the dwells' table and the zeros'.
        for heading in ("### The dwells and the silences", "### The zeros"):
            header, _, rows = table_after(section, heading)
            labels = [held_text(row[0], in_table=True) for row in rows]
            self.assertIn(f"sweep 1, {HOSTILE_ZERO}", labels, heading)
            flags = [held_text(row[header.index("Flags")], in_table=True) for row in rows if row[header.index("Flags")]]
            self.assertTrue(any(flag.endswith(one_line_as_written(HOSTILE_STATE)) for flag in flags), heading)
        # The note's kind, its client and its text.
        _, _, rows = table_after(section, "### Events")
        self.assertEqual([held_text(cell, in_table=True) for cell in rows[-1][1:]],
                         ["note", one_line_as_written(HOSTILE_STATE), one_line_as_written(HOSTILE_DESCRIPTION)])
        # The inputs, in the lead and the missing one among their problems, and the loose
        # recordings' files in their table, the vibration's in the vibration files' too.
        inputs = ", ".join(analyze.literal(path) for path in (folder, base, recording, vibration, missing))
        self.assertIn(f" from {inputs}.\n", report)
        self.assertIn(f"\n- {analyze.literal(missing + ': not found')}\n", report)
        _, _, rows = table_after(report, "## Loose recordings")
        self.assertEqual([held_text(row[0], in_table=True) for row in rows], [recording, vibration])
        self.assertEqual(report.count(analyze.literal(vibration)), 3)
        # Each chart named inside charts/ from its owner's safe characters, each XML, and the base's
        # id on one line in the legend of each of the experiment's charts that draws it: thrust,
        # power and the microphone's level against speed, and the loudest point's spectrum.
        charts = chart_files(out)
        self.assertEqual(sorted(os.listdir(os.path.join(out, analyze.CHARTS_FOLDER))), sorted(charts))
        legend = "base " + one_line_as_written(HOSTILE_BASE_ID)
        drawn = []
        for name, content in charts.items():
            self.assertIsNotNone(re.fullmatch(r"[A-Za-z0-9_-]{1,64}_[0-9]{2,}_[a-z0-9_]+\.svg", name), name)
            self.assertTrue(name.startswith((HOSTILE_CHART_NAME + "_", HOSTILE_BASE_CHART_NAME + "_", "loose_",
                                             "together_")), name)
            root = ElementTree.fromstring(content.encode("utf-8"))
            texts = [element.text for element in root.iter("{http://www.w3.org/2000/svg}text")]
            # The charts against the speed name a baseline the motor alone after its id.
            if legend in texts or legend + ", the motor alone" in texts:
                drawn.append(re.sub(r"^.*_[0-9]{2,}_", "", name))
        self.assertEqual(sorted(drawn), ["above_18khz_against_speed.svg", "bpf_against_speed.svg",
                                         "loudest_spectrum.svg", "power_against_speed.svg",
                                         "sound_bottom_against_speed.svg", "thrust_against_speed.svg",
                                         "wake_against_speed.svg"])
        # The experiments together name each experiment in their legends, the baseline as one; each
        # point's spectrum names the base's point by the base's id and its speed: on one line, as it is.
        together = [content for name, content in charts.items() if name.startswith("together_")]
        self.assertGreaterEqual(len(together), 3)
        spectra = [content for name, content in charts.items()
                   if name.startswith(HOSTILE_CHART_NAME + "_") and name.endswith("_point_spectrum.svg")]
        self.assertEqual(len(spectra), 9)
        # The experiments together name each run as the table of the runs does, its propeller's text
        # from config.json, on one line, as it is ([`analyze.run_labels`], analysis.json's `labels`).
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            names = json.load(file)["labels"]
        self.assertIn(HOSTILE_NAME, names[HOSTILE_ID])
        for content in together + spectra:
            texts = [element.text for element in ElementTree.fromstring(content.encode("utf-8")).iter(
                "{http://www.w3.org/2000/svg}text")]
            if content in together:
                self.assertIn(analyze.legend_text(names[HOSTILE_ID]), texts)
                self.assertIn(analyze.legend_text(names[HOSTILE_BASE_ID]) + ", baseline", texts)
            else:
                self.assertTrue(any(text.startswith(legend + ", ") and text.endswith(" RPM") for text in texts if text))

    def test_the_experiments_together_name_a_dry_run_literally(self):
        # A dry run among the inputs, its id made to be read as Markdown: left out of the experiments
        # together, and named there as a code span, nothing of it outside one.
        dry = fake_experiment.make_experiment(os.path.join(self.folder, "together_dry"), quiet_setup(
            dry_run=True, tones_db=TONES_DB))
        path = os.path.join(dry.folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["id"] = HOSTILE_STATE
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        out = os.path.join(self.folder, "together_dry_report")
        run_main([self.made.folder, self.base.folder, dry.folder, "--out", out])
        section = section_of(report_of(out), "## The experiments together")
        self.assertIn(f"Left out, as a dry run turns nothing: {analyze.literal(HOSTILE_STATE)}.", section)
        outside = outside_code_spans(section)
        for part in HOSTILE_PARTS:
            self.assertNotIn(part, outside, part)

    def test_the_comparisons_words_hold_an_id_literally(self):
        # Where the comparisons name an experiment in words of their own: why a chart leaves the base
        # out, each of its reasons; whose microphones' offsets are unknown among the experiments
        # together; and the note where the base's thrust turns back, as the report lists it. Each id a
        # code span holding it on one line, nothing of it outside one.
        base = SimpleNamespace(id=HOSTILE_BASE_ID)
        held = analyze.literal(HOSTILE_BASE_ID)
        texts = {
            "failed": analyze.base_not_drawn_words({"comparison": None}, "thrust_g", base, "an A-weighted level"),
            "dry run": analyze.base_not_drawn_words({"comparison": {"compared": False}}, "rpm", base,
                                                    "a level above 18 kHz"),
            "no thrust": analyze.base_not_drawn_words({"comparison": {"compared": True, "axes": ["thrust_g"]}},
                                                      "thrust_g", base, "an A-weighted level"),
            "offsets": analyze.together_offsets_words([SimpleNamespace(id=HOSTILE_ID, offsets_known=False),
                                                       SimpleNamespace(id=HOSTILE_STATE, offsets_known=True)])}
        rows = []
        for target, thrust in ((5000.0, 12.3), (5500.0, 14.9), (7000.0, 13.8)):
            rows.append(SimpleNamespace(kind="dwell", leg="up", target_rpm=target, sweep=1, flags=[], derived={},
                                        recomputed={}, board={"rpm": target, "thrust_g": thrust}, acoustics={}))
        notes = analyze.turning_back_notes(SimpleNamespace(id=HOSTILE_BASE_ID, rows=rows), "thrust_g")
        texts["turning"] = analyze.list_markdown(notes, bullet="*")
        self.assertEqual(texts["failed"], f" The base, {held}, is not drawn: the comparison with it could not be made.")
        self.assertEqual(texts["dry run"], f" The base, {held}, is not drawn: a dry run is set against nothing, as "
                                           "nothing turned.")
        self.assertEqual(texts["no thrust"], f" The base, {held}, has no settled point with both a thrust and an "
                                             "A-weighted level, so it is not drawn.")
        self.assertEqual(texts["offsets"], "dB SPL less each position's offset, but at the INMP441's nominal sensitivity "
                                           f"for {analyze.literal(HOSTILE_ID)}, whose microphones' offsets are unknown")
        self.assertEqual(held_text(texts["turning"][2:]),
                         f"the base {one_line_as_written(HOSTILE_BASE_ID)}'s thrust falls as its speed rises, from 5500 to "
                         "7000 RPM: a point whose thrust two stretches of the base hold, at two speeds, has no base "
                         "value there (base_turns_back)")
        for name, text in texts.items():
            self.assertNotIn("\n", text, name)
            outside = outside_code_spans(text)
            for part in HOSTILE_PARTS:
                self.assertNotIn(part, outside, (name, part))

    def test_the_notes_named_apart_from_the_problems(self):
        # A folder with a problem, a column points.csv should not have, and a note, its id in
        # config.json not its folder's: the problem's item, then the notes' own paragraph and the
        # note, as a viewer draws both lists' marks alike and would show the note as one more problem.
        folder = self.copy_of(self.made, "problem_and_note")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["id"] = "noted"
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)

        def with_a_column(rows):
            rows[0].append("extra")
            for row in rows[1:]:
                row.append("")
            return rows

        rewrite_rows(os.path.join(folder, "points.csv"), with_a_column)
        out = os.path.join(self.folder, "problem_and_note_report")
        run_main([folder, "--out", out])
        problem = analyze.literal("points.csv has column(s) protocol.md does not give it: extra")
        note = analyze.literal(f"config.json's id is noted, its folder {self.made.id}")
        self.assertIn(f"\n\n- {problem}\n\n**Notes:**\n\n* {note}\n\n", report_of(out))

    def test_a_base_s_id_drawn_as_it_is(self):
        # A base's id is the text from an input that the charts draw, in their legends: one that
        # reads as a font, as a style attribute names it in matplotlib 3.10 and later and in 3.6 to
        # 3.9, and one 3,000 characters long with TeX between two `$` and a lone surrogate, which an
        # undecodable byte of a name becomes. Each an experiment's base: the report and every chart
        # it links written, as SVG, and the last as PNG too, where so long a legend would be wider
        # than matplotlib's Agg can draw; each SVG XML, the legend of each chart that draws the base
        # its id on one line, its `$` as they are, `?` for the surrogate, cut to 64 characters, the
        # last `…`.
        cases = (("font-family:x", "font-family:x"), ("font: 10px x font-family:y", "font: 10px x font-family:y"),
                 ("$\\foo{$ x$y$ \udcff" + "a" * 3000, "$\\foo{$ x$y$ ?" + "a" * 49 + "…"))
        inputs = []
        for number, (identifier, _) in enumerate(cases, start=1):
            base = self.copy_of(self.base, f"legend_base_{number}")
            made = self.copy_of(self.made, f"legend_{number}")
            for folder, changes in ((base, {"id": identifier}), (made, {"id": f"legend_{number}", "base": identifier})):
                path = os.path.join(folder, "config.json")
                with open(path, encoding="utf-8") as file:
                    config = json.load(file)
                config.update(changes)
                # json.dump writes the lone surrogate as the escape `\udcff`, which JSON allows.
                with open(path, "w", newline="\n", encoding="utf-8") as file:
                    json.dump(config, file)
            inputs += [made, base]
        for options, given in (([], inputs), (["--png"], inputs[-2:])):
            out = os.path.join(self.folder, "legends" + "".join(options))
            status, _ = run_main([*given, "--out", out, *options])
            self.assertEqual(status, analyze.EXIT_PASSED, options)
            charts = chart_files(out)
            self.assertEqual(sorted(image_links(report_of(out))), [f"charts/{name}" for name in charts], options)
            if options:
                self.assertTrue(all(data[:8] == b"\x89PNG\r\n\x1a\n" for data in charts.values()))
                continue
            for number, (_, shown) in enumerate(cases, start=1):
                drawn = []
                for name, content in charts.items():
                    root = ElementTree.fromstring(content.encode("utf-8"))
                    texts = [element.text for element in root.iter("{http://www.w3.org/2000/svg}text")]
                    # The charts against the speed name a baseline the motor alone after its id.
                    if name.startswith(f"legend_{number}_") and ("base " + shown in texts
                                                                 or f"base {shown}, the motor alone" in texts):
                        drawn.append(re.sub(r"^.*_[0-9]{2,}_", "", name))
                # A baseline is set against the experiment at equal speed alone, so the charts along
                # the speed draw it, the level above 18 kHz's, the blade-passing tone's and the wake's
                # among them.
                self.assertEqual(sorted(drawn), ["above_18khz_against_speed.svg", "bpf_against_speed.svg",
                                                 "loudest_spectrum.svg", "power_against_speed.svg",
                                                 "sound_bottom_against_speed.svg", "thrust_against_speed.svg",
                                                 "wake_against_speed.svg"], shown)

    def test_a_chart_s_name(self):
        # `<experiment>_<NN>_<what>.<format>`: the id's safe characters, at most 64, the rest `_`;
        # `experiment` when none is kept; `loose` for a loose recording's; NN two digits or more.
        cases = ((("2026-12-06_1510_p08a", 3, "thrust_against_speed", "svg"),
                  "2026-12-06_1510_p08a_03_thrust_against_speed.svg"),
                 (("x", 123, "loudest_spectrum", "png"), "x_123_loudest_spectrum.png"),
                 ((None, 7, "spectrum", "svg"), "loose_07_spectrum.svg"),
                 (("../../etc/passwd", 1, "noise_map_top", "svg"), "______etc_passwd_01_noise_map_top.svg"),
                 (("C:\\a b.c", 2, "spectrum", "svg"), "C__a_b_c_02_spectrum.svg"),
                 (("проба", 1, "spectrum", "svg"), "experiment_01_spectrum.svg"),
                 (("", 1, "spectrum", "svg"), "experiment_01_spectrum.svg"),
                 (("a" * 100, 1, "spectrum", "svg"), "a" * 64 + "_01_spectrum.svg"),
                 ((HOSTILE_ID, 4, "noise_map_bottom", "svg"), HOSTILE_CHART_NAME + "_04_noise_map_bottom.svg"))
        for arguments, name in cases:
            self.assertEqual(analyze.chart_name(*arguments), name, arguments)
        # Numbered in the order kept, each linked by its path from report.md.
        charts = analyze.Charts(analyze.PNG)
        self.assertEqual(charts.add("a/b", "thrust_against_speed", b""), "charts/a_b_01_thrust_against_speed.png")
        self.assertEqual(charts.add(None, "spectrum", b""), "charts/loose_02_spectrum.png")
        self.assertEqual([name for name, _ in charts.files], ["a_b_01_thrust_against_speed.png", "loose_02_spectrum.png"])
        with self.assertRaises(ValueError):
            analyze.Charts("gif")

    def test_every_link_names_a_chart_this_run_wrote_once(self):
        # An earlier run's chart in charts/ is left as it was and never linked; every chart this
        # run wrote is linked once, in the order written, as an image after its title and caption.
        out = os.path.join(self.folder, "links")
        earlier = os.path.join(out, analyze.CHARTS_FOLDER, "old_01_thrust_against_speed.svg")
        os.makedirs(os.path.dirname(earlier))
        with open(earlier, "wb") as file:
            file.write(b"an earlier run's chart")
        written, charts = analyze.write_outputs(analyze.analyze(self.inputs), out)
        self.assertEqual(written[0], "report.md")
        report = report_of(out)
        links = image_links(report)
        self.assertEqual(links, [f"charts/{name}" for name in charts])
        self.assertEqual(len(set(links)), len(links))
        self.assertEqual(sorted(os.listdir(os.path.dirname(earlier))), sorted(charts + ["old_01_thrust_against_speed.svg"]))
        with open(earlier, "rb") as file:
            self.assertEqual(file.read(), b"an earlier run's chart")
        # Each an image described by the title in bold above it, a paragraph of its own.
        for match in re.finditer(r"\n\n\*\*(.+?)\.\*\* [^\n]+\n\n!\[([^\n]*)\]\((charts/[^)]+)\)\n", report):
            title, description = match.group(1), match.group(2)
            self.assertTrue(description == title or description == analyze.alt_text(held_text(title)), match.group(0))
        self.assertEqual(len(re.findall(r"\n\n\*\*.+?\.\*\* [^\n]+\n\n!\[", report)), len(links))
        # Every kind of chart, and as many as the run's printed line says.
        kinds = {re.sub(r"^.*_[0-9]{2,}_", "", name) for name in charts}
        self.assertTrue({"thrust_against_speed.svg", "power_against_speed.svg", "sound_bottom_against_speed.svg",
                         "loudest_spectrum.svg", "noise_map_bottom.svg", "spectrum.svg",
                         "vibration_spectra.svg"} <= kinds, kinds)
        self.assertIn(f", and {len(charts)} chart(s), SVG, into {os.path.join(self.out, 'charts')}\n", self.printed)

    def test_each_svg_chart_stands_on_its_own(self):
        # Every kind of chart: XML with an svg root, a width, a height and a viewBox; no page's
        # variable, the light palette's colours as they are; drawn on an opaque background of the
        # surface colour, the figure's first shape, which covers the whole viewBox.
        charts = chart_files(self.out)
        self.assertEqual(len(charts), len(image_links(self.report)))
        for name, content in charts.items():
            self.assertTrue(name.endswith(".svg"), name)
            self.assertTrue(content.startswith('<?xml version="1.0" encoding="utf-8"'), name)
            self.assertNotIn("var(", content, name)
            root = ElementTree.fromstring(content.encode("utf-8"))
            self.assertEqual(root.tag, "{http://www.w3.org/2000/svg}svg", name)
            for attribute in ("width", "height", "viewBox"):
                self.assertIsNotNone(root.get(attribute), (name, attribute))
            self.assertTrue(root.get("width").endswith("pt") and root.get("height").endswith("pt"), name)
            left, top, width, height = (float(value) for value in root.get("viewBox").split())
            self.assertEqual((left, top), (0.0, 0.0), name)
            self.assertTrue(width > 0 and height > 0, name)
            background = root.find("{http://www.w3.org/2000/svg}g[@id='figure_1']/"
                                   "{http://www.w3.org/2000/svg}g[@id='patch_1']/{http://www.w3.org/2000/svg}path")
            self.assertIsNotNone(background, name)
            self.assertEqual(background.get("style"), f"fill: {analyze.SURFACE}", name)
            corners = [float(value) for value in re.findall(r"-?[0-9.]+", background.get("d"))]
            self.assertEqual((min(corners[0::2]), max(corners[0::2]), min(corners[1::2]), max(corners[1::2])),
                             (0.0, width, 0.0, height), name)
            # matplotlib's own TeX drawn as what it says, a loose spectrum's logarithmic axis's 10²
            # among it, never as its raw text, as it would be were TeX turned off for every text.
            texts = [element.text or "" for element in root.iter("{http://www.w3.org/2000/svg}text")]
            self.assertEqual([text for text in texts if "\\mathdefault" in text], [], name)
        # No date: two charts of the same inputs are the same bytes (test_two_runs_the_same_bytes).
        self.assertFalse(any("<dc:date>" in content for content in charts.values()))

    def test_png_charts_with_their_option(self):
        # --png: each chart a PNG file, by its signature, at 150 dots an inch, opaque, and the ones
        # report.md links; --help says what each choice writes.
        out = os.path.join(self.folder, "png")
        status, printed = run_main([*self.inputs, "--out", out, "--png"])
        self.assertEqual(status, analyze.EXIT_PASSED)
        charts = chart_files(out)
        self.assertEqual(sorted(image_links(report_of(out))), [f"charts/{name}" for name in charts])
        self.assertEqual(len(charts), len(image_links(self.report)))
        for name, data in charts.items():
            self.assertTrue(name.endswith(".png"), name)
            self.assertEqual(data[:8], b"\x89PNG\r\n\x1a\n", name)
            chunks = dict(png_chunks(data))
            per_metre_x, per_metre_y, unit = struct.unpack(">IIB", chunks[b"pHYs"])
            self.assertEqual(unit, 1, name)
            self.assertAlmostEqual(per_metre_x * 0.0254, 150.0, delta=0.05, msg=name)
            self.assertAlmostEqual(per_metre_y * 0.0254, 150.0, delta=0.05, msg=name)
            pixels = matplotlib_image.imread(io.BytesIO(data))
            self.assertTrue(pixels.shape[2] == 3 or bool(numpy.all(pixels[:, :, 3] == 1.0)), name)
        self.assertIn(f", and {len(charts)} chart(s), PNG, into {os.path.join(out, 'charts')}\n", printed)
        helped = io.StringIO()
        with redirect_stdout(helped), self.assertRaises(SystemExit):
            analyze.main(["--help"])
        words = " ".join(helped.getvalue().split())
        self.assertIn("--png write each chart as a PNG file, 150 dots an inch, for a viewer that cannot show SVG; "
                      "without it, each chart is an SVG file", words)

    def test_two_runs_the_same_bytes(self):
        # The same inputs twice: the same report.md, the moment it was made aside, and the same
        # charts, byte for byte, SVG and PNG alike.
        for options in ([], ["--png"]):
            first = os.path.join(self.folder, "first" + "".join(options))
            second = os.path.join(self.folder, "second" + "".join(options))
            run_main([*self.inputs, "--out", first, *options])
            run_main([*self.inputs, "--out", second, *options])
            reports = [re.sub(r", made [^ ]+: ", ", made <made>: ", report_of(out)) for out in (first, second)]
            self.assertEqual(reports[0], reports[1], options)
            self.assertEqual(chart_files(first), chart_files(second), options)

    def test_the_anchor_rule(self):
        # A heading of plain text -- each of the report's own, a plain id, `Experiment <n>` -- gives
        # the same anchor in GitHub and in VS Code's preview, the rule's; an id that is not plain
        # may not, which is why such an id is never a heading.
        plain = list(analyze.REPORT_HEADINGS) + ["2026-12-06_1510_p08a", "P08A_x-1", "Experiment 3"]
        for text in plain:
            self.assertEqual(github_anchors([text]), [analyze.heading_anchor(text)], text)
            self.assertEqual(code_anchors([text]), [analyze.heading_anchor(text)], text)
        for text in ("-x", "x-", "a  b", "°C", "✓ x"):
            self.assertNotEqual(github_anchors([text]), code_anchors([text]), text)
        identifiers = ["2026-12-06_1510_p08a", "2026-12-06_1510_P08A", "files-1", "Experiment-4", "events", "a--b", "-x",
                       "x y", "", "the_room", "files-a", "x/y"]
        headings = analyze.experiment_headings(identifiers)
        named = [(identifier, heading[2]) for identifier, heading in zip(identifiers, headings)]
        self.assertEqual(named, [("2026-12-06_1510_p08a", True), ("2026-12-06_1510_P08A", False), ("files-1", False),
                                 ("Experiment-4", False), ("events", False), ("a--b", False), ("-x", False),
                                 ("x y", False), ("", False), ("the_room", True), ("files-a", True), ("x/y", False)])
        self.assertEqual(headings[0], ("`2026-12-06_1510_p08a`", "2026-12-06_1510_p08a", True))
        self.assertEqual(headings[1], ("Experiment 2", "experiment-2", False))
        anchors = [anchor for _, anchor, _ in headings]
        self.assertEqual(len(set(anchors)), len(anchors))

    def test_the_experiments_table_links_each_section(self):
        # Experiments whose ids give anchors of every kind: plain, the same but for case, a repeated
        # heading's numbered anchor, one with a hyphen at its end. Each table's link is the anchor
        # GitHub and VS Code each give its section's heading first, counted over every heading.
        identifiers = ["2026-12-06_1510_p08a", "2026-12-06_1510_P08A", "files-1", "p08a-", "plain_one"]
        folders = []
        for number, identifier in enumerate(identifiers):
            folder = self.copy_of(self.made, f"anchor_{number}")
            path = os.path.join(folder, "config.json")
            with open(path, encoding="utf-8") as file:
                config = json.load(file)
            config["id"] = identifier
            with open(path, "w", newline="\n", encoding="utf-8") as file:
                json.dump(config, file)
            folders.append(folder)
        out = os.path.join(self.folder, "anchors")
        run_main([*folders, "--out", out])
        report = report_of(out)
        headings = heading_texts(report)
        texts = [text for _, text in headings]
        for anchors in (github_anchors(texts), code_anchors(texts)):
            # Every heading's anchor the rule's, but where a repeated part's is numbered.
            for (level, text), anchor in zip(headings, anchors):
                if level < 3:
                    self.assertEqual(anchor, analyze.heading_anchor(text), text)
            _, _, rows = table_after(report, "## Experiments")
            self.assertEqual(len(rows), len(identifiers))
            for number, (row, identifier) in enumerate(zip(rows, identifiers), start=1):
                link = re.fullmatch(r"\[(.+)\]\(#(.+)\)", row[0])
                self.assertEqual(held_text(link.group(1), in_table=True), identifier)
                section = anchors.index(link.group(2))
                level, text = headings[section]
                self.assertEqual(level, 2)
                if text == identifier:
                    self.assertIn(f"\n## `{identifier}`\n", report)
                else:
                    # A heading of its place, the id under it.
                    self.assertEqual(text, f"Experiment {number}")
                    self.assertIn(f"\n## Experiment {number}\n\n{analyze.literal(identifier)}\n\n", report)
        self.assertEqual([text for level, text in headings if level == 2 and text.startswith("Experiment ")],
                         ["Experiment 2", "Experiment 3", "Experiment 4"])

    def test_the_headings(self):
        # `#` the title, `##` the summary's parts, each experiment and the loose recordings, `###` an
        # experiment's parts, each of these the report's own words.
        headings = heading_texts(self.report)
        self.assertEqual(headings[0], (1, "Propeller analysis"))
        identifiers = [self.made.id, self.base.id]
        for level, text in headings[1:]:
            if level == 2:
                self.assertTrue(text in ("Inputs", "The runs", "Experiments", "The experiments together",
                                         "Loose recordings") or text in identifiers, text)
            else:
                self.assertEqual(level, 3, text)
                self.assertIn(text, analyze.REPORT_HEADINGS)
        self.assertEqual([text for level, text in headings if level == 2],
                         ["The runs", "Experiments", "The experiments together", self.made.id, self.base.id,
                          "Loose recordings"])

    def test_a_table_of_more_than_40_rows_is_folded(self):
        # Inside <details>, its summary naming the table and its rows, a blank line either side of
        # the table so that it is read as Markdown; 40 rows are not folded.
        header = ["Point", "Speed (RPM)"]
        for count, folded in ((40, False), (41, True)):
            rows = [[f"`{number}`", str(number)] for number in range(count)]
            table = analyze.table_markdown("The dwells and the silences", header, rows, numeric=(1,))
            lines = table.split("\n")
            if folded:
                self.assertEqual(lines[:3], ["<details>", f"<summary>The dwells and the silences: {count} rows</summary>",
                                             ""])
                self.assertEqual(lines[-2:], ["", "</details>"])
                lines = lines[3:-2]
            self.assertEqual(lines[:2], ["| Point | Speed (RPM) |", "|---|---:|"])
            self.assertEqual(len(lines), 2 + count)
        self.assertEqual(analyze.table_markdown("a < b & c", header, [["x", "1"]] * 41).split("\n")[1],
                         "<summary>a &lt; b &amp; c: 41 rows</summary>")
        # Five sweeps: 47 dwells and silences, folded in the report; its 11 zeros, each sweep's zero
        # after the next one's zero before, are not.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "five_sweeps"), quiet_setup(sweeps=5))
        kinds = [window.kind for window in made.windows]
        self.assertEqual((kinds.count("dwell") + 2, sum(1 for kind in kinds if kind.startswith("zero"))), (47, 11))
        out = os.path.join(self.folder, "five_sweeps_report")
        run_main([made.folder, "--out", out])
        report = report_of(out)
        self.assertIn("\n### The dwells and the silences\n\nThe analyzer's values, from telemetry.csv and the WAV files; "
                      "a dry run's speed is points.csv's, simulated.", report)
        self.assertIn("\n\n<details>\n<summary>The dwells and the silences: 47 rows</summary>\n\n| Point |", report)
        # Folded too, whatever their count: the spectra per point, a chart each.
        self.assertIn("\n\n<details>\n<summary>Spectra per point: 9 charts</summary>\n\n**The point of 3000 RPM.** ",
                      report)
        # And the room's air, a row for every window, the 11 zeros too.
        self.assertEqual(report.count("<details>"), 3)
        self.assertIn("\n\n<details>\n<summary>The room&#x27;s air: 58 rows</summary>\n\n| Window |", report)
        _, _, rows = table_after(report, "### The dwells and the silences")
        self.assertEqual(len(rows), 47)
        _, _, rows = table_after(report, "### The zeros")
        self.assertEqual(len(rows), 11)


class PageTags(html.parser.HTMLParser):
    """**report.html read back**, as a browser's parser reads it: every tag opened, in order, and
    whether each closed in its turn; each heading's id; each link's target and image's source; and
    each text, with whether it lies inside a code span."""

    #: Tags HTML writes without an end.
    VOID = ("meta", "img", "hr", "br", "link", "input")

    def __init__(self, page):
        super().__init__(convert_charrefs=True)
        self.tags = []
        self.open = []
        self.balanced = True
        self.ids = []
        self.links = []
        self.sources = []
        self.texts = []
        self.feed(page)
        self.close()
        if self.open:
            self.balanced = False

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        self.tags.append(tag)
        if tag not in self.VOID:
            self.open.append(tag)
        if re.fullmatch(r"h[1-6]", tag) and "id" in attributes:
            self.ids.append(attributes["id"])
        if tag == "a":
            self.links.append(attributes.get("href"))
        if tag == "img":
            self.sources.append(attributes.get("src"))

    def handle_endtag(self, tag):
        if tag in self.VOID:
            return
        if not self.open or self.open[-1] != tag:
            self.balanced = False
            return
        self.open.pop()

    def handle_data(self, data):
        self.texts.append((data, "code" in self.open))


#: **The tags report.html may hold**: the renderer's own, and none from an input.
PAGE_TAGS = {"html", "head", "meta", "title", "style", "body", "main", "nav", "section", "h1", "h2", "h3", "h4", "h5",
             "h6", "p", "ul", "li", "blockquote", "div", "table", "thead", "tbody", "tr", "th", "td", "details",
             "summary", "hr", "code", "strong", "em", "a", "img"}


class ReportPage(Temporary):
    """**report.html, the report for a browser** (doc/analysis.md, "The analyzer"; tools/analyzer/
    report_html.py): always written beside report.md and made from it alone; its tags balanced and its
    own, none from an input; every link of report.md's reaching a heading's id, the anchors GitHub
    gives, every chart a file in charts/; no script and nothing from the network; every text from an
    input literal; the same bytes from the same report.md; and each construct of the Markdown the
    analyzer writes rendered as CommonMark renders it."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup(tones_db=TONES_DB, sweeps=5)
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, cls.printed = run_main([cls.made.folder, cls.base.folder, "--out", cls.out])
        cls.report = report_of(cls.out)
        cls.page = read_text(os.path.join(cls.out, analyze.REPORT_HTML_FILE))

    def test_written_beside_report_md(self):
        self.assertEqual(self.status, analyze.EXIT_PASSED)
        self.assertTrue(self.page.startswith("<!doctype html>\n<html lang=\"en\">\n"))
        self.assertTrue(self.page.endswith("</html>\n"))
        self.assertEqual(self.page, page_of(self.out, self.report))
        self.assertIn(f"wrote report.md, report.html, points.csv,", self.printed)

    def test_each_chart_s_box_reserved_at_its_own_size(self):
        # Each chart's width and height its SVG's, points × 4/3 in CSS pixels, read here from the file
        # by ElementTree, so that a browser keeps its place before it loads it.
        images = re.findall(r'<img src="([^"]+)" alt="[^"]*" width="([0-9]+)" height="([0-9]+)" loading="lazy">',
                            self.page)
        self.assertEqual([source for source, _, _ in images], image_links(self.report))
        for source, width, height in images:
            root = ElementTree.parse(os.path.join(self.out, *source.split("/"))).getroot()
            points = [float(root.get(name).removesuffix("pt")) for name in ("width", "height")]
            self.assertEqual((int(width), int(height)), tuple(round(value * 4 / 3) for value in points), source)
        # A PNG's pixels from its header; nothing else has a size.
        header = b"\x89PNG\r\n\x1a\n" + struct.pack(">I", 13) + b"IHDR" + struct.pack(">II", 1131, 503) + b"\x08\x06"
        self.assertEqual(analyze.chart_pixels(header), (1131, 503))
        svg = '<svg xmlns:xlink="x" width="543.1pt" height="241.5pt" viewBox="0 0 543.1 241.5"'
        self.assertEqual(analyze.chart_pixels(svg), (724, 322))
        for other in (None, b"GIF89a", "<svg width=\"100%\">", ""):
            self.assertIsNone(analyze.chart_pixels(other), other)

    def test_a_code_span_keeps_its_heading_s_size_and_an_id_whole(self):
        # An experiment's heading is its id as a code span: sized relative to the heading, its weight
        # the heading's, not the shorthand's fixed size and normal weight; and broken inside a word
        # only where a line has no room (break-word), never in every column of a narrow table.
        rule = re.search(r"\ncode \{([^}]*)\}", analyze.report_html.STYLE).group(1)
        self.assertNotRegex(rule, r"(^|[;\s])font:")
        self.assertRegex(rule, r"font-size: [0-9.]+em;")
        self.assertNotIn("font-weight", rule)
        self.assertIn("overflow-wrap: break-word;", rule)
        self.assertNotIn("anywhere", rule)

    def test_its_tags_balanced_and_its_own(self):
        parsed = PageTags(self.page)
        self.assertTrue(parsed.balanced)
        self.assertLessEqual(set(parsed.tags), PAGE_TAGS)
        # A long table and the spectra per point folded, as in report.md.
        self.assertEqual(parsed.tags.count("details"), self.report.count("<details>"))
        self.assertEqual(parsed.tags.count("table"), len(re.findall(r"\n\|[-:|]+\|\n", self.report)))
        # Nothing runs and nothing loads from elsewhere.
        for word in ("<script", "javascript:", "http:", "https:", "url(", "@import", "<link", "<iframe"):
            self.assertNotIn(word, self.page.lower(), word)

    def test_every_link_reaches_its_heading_and_every_chart_its_file(self):
        parsed = PageTags(self.page)
        # Each heading's id the anchor GitHub gives it: the rule's, a repeated one numbered.
        texts = [text for _, text in heading_texts(self.report)]
        self.assertEqual(parsed.ids, github_anchors(texts))
        self.assertEqual(len(set(parsed.ids)), len(parsed.ids))
        anchors = re.findall(r"\]\(#([^)]+)\)", self.report)
        # Each experiment's section linked twice: from the table of the runs and from the experiments table.
        self.assertEqual(len(anchors), 4)
        for anchor in anchors:
            self.assertIn(anchor, parsed.ids)
            self.assertIn(f"#{anchor}", parsed.links)
        # Every chart report.md links, as an image and a link to it at full size, a file in charts/.
        self.assertEqual(parsed.sources, image_links(self.report))
        for source in parsed.sources:
            self.assertIn(source, parsed.links)
            self.assertTrue(os.path.isfile(os.path.join(self.out, *source.split("/"))), source)
        # The contents link each `##` heading.
        seconds = [anchor for (level, _), anchor in zip(heading_texts(self.report), parsed.ids) if level == 2]
        contents = self.page[self.page.index("<nav"):self.page.index("</nav>")]
        self.assertEqual(re.findall(r"href=\"#([^\"]+)\"", contents), seconds)

    def test_the_same_bytes_from_the_same_report(self):
        out = os.path.join(self.folder, "again")
        run_main([self.made.folder, self.base.folder, "--out", out])
        made = re.compile(r", made [^ ]+: ")
        self.assertEqual(made.sub(", made <made>: ", read_text(os.path.join(out, analyze.REPORT_HTML_FILE))),
                         made.sub(", made <made>: ", self.page))

    def test_an_earlier_report_html_is_replaced(self):
        # report.html is this analyzer's own again: an earlier one in the folder is written over,
        # and nothing is said of it.
        out = os.path.join(self.folder, "earlier")
        os.makedirs(out)
        with open(os.path.join(out, "report.html"), "wb") as file:
            file.write(b"<!doctype html><p>an earlier analyzer's report</p>\n")
        status, printed = run_main([self.made.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertEqual(read_text(os.path.join(out, "report.html")), page_of(out, report_of(out)))
        self.assertNotIn("earlier analyzer", printed)

    def test_each_construct_as_commonmark_renders_it(self):
        # Every construct report.md holds, in a Markdown made by hand, and the HTML CommonMark and
        # GitHub's tables make of it (markdown-it-py's, checked by hand), the page's own additions
        # aside: the contents, the sections, the tables' boxes and alignments, the links around charts.
        markdown = "\n".join([
            "# Propeller analysis", "", "The lead, `a ``b`` c`` d` and ` x ` and `  `.", "",
            "## Experiments", "",
            "| A | B | `C\\|D` |", "|---|---:|:---:|", "| [`x-1`](#x-1) | 1.5 | `a\\|b` |", "| *y* | **2** |", "",
            "## `x-1`", "", "> **Dry run:** the motor\n>\n> Marked by: `README.txt`.", "",
            "- **Kind:** `propeller`", "- second", "-", "", "**Notes:**", "", "* `a note`", "",
            "### Files", "", "Two\nlines with 3 \\* 4 and a \\_ b < c & d.", "",
            "**Thrust.** A caption.", "", "![The \\_title\\_](charts/x_01_thrust.svg)", "",
            "<details>", "<summary>a &lt; b &amp; c: 41 rows</summary>", "", "| A |", "|---|", "| 1 |", "",
            "</details>", "", "### Files", "", "---", "", "The footer."])
        page = analyze.report_html.render(markdown, analyze.heading_anchor)
        body = page[page.index("<main>"):]
        sized = analyze.report_html.render(markdown, analyze.heading_anchor,
                                           lambda target: (724, 322) if target == "charts/x_01_thrust.svg" else None)
        self.assertIn('<img src="charts/x_01_thrust.svg" alt="The _title_" width="724" height="322" loading="lazy">',
                      sized)
        self.assertEqual(sized.replace(' width="724" height="322"', ""), page)
        for expected in (
                '<h1 id="propeller-analysis">Propeller analysis</h1>',
                # A run of one backtick closed by the next run of one alone, the longer runs inside it held.
                "<p>The lead, <code>a ``b`` c`` d</code> and <code>x</code> and <code>  </code>.</p>",
                '<h2 id="experiments">Experiments</h2>',
                '<th>A</th>', '<th class="right">B</th>', '<th class="centre"><code>C|D</code></th>',
                '<td><a href="#x-1"><code>x-1</code></a></td>', '<td class="right">1.5</td>',
                '<td class="centre"><code>a|b</code></td>',
                # A row short of cells gets empty ones.
                '<tr><td><em>y</em></td><td class="right"><strong>2</strong></td><td class="centre"></td></tr>',
                '<h2 id="x-1"><code>x-1</code></h2>',
                "<blockquote>\n<p><strong>Dry run:</strong> the motor</p>\n<p>Marked by: <code>README.txt</code>.</p>"
                "\n</blockquote>",
                "<ul>\n<li><strong>Kind:</strong> <code>propeller</code></li>\n<li>second</li>\n<li></li>\n</ul>",
                "<p><strong>Notes:</strong></p>\n<ul>\n<li><code>a note</code></li>\n</ul>",
                '<h3 id="files">Files</h3>', "<p>Two\nlines with 3 * 4 and a _ b &lt; c &amp; d.</p>",
                "<p><strong>Thrust.</strong> A caption.</p>",
                '<p class="chart"><a href="charts/x_01_thrust.svg"><img src="charts/x_01_thrust.svg" alt="The _title_" '
                'loading="lazy"></a></p>',
                "<details>\n<summary>a &lt; b &amp; c: 41 rows</summary>",
                # A repeated heading numbered as GitHub numbers it.
                '<h3 id="files-1">Files</h3>', "</section>\n<hr>\n<p>The footer.</p>"):
            self.assertIn(expected, body)
        # The `##` headings each a section; the contents after the lead.
        self.assertEqual(body.count("<section>"), 2)
        self.assertIn("The lead", page[:page.index("<nav")])
        self.assertIn('<li><a href="#x-1">x-1</a></li>', page)

    def test_a_link_or_an_image_elsewhere_is_left_as_text(self):
        # report.md holds none, but were one there it would never be followed: its Markdown as text.
        page = analyze.report_html.render("# T\n\n[a](http://example.com) ![b](../x.svg) [c](javascript:x)\n",
                                          analyze.heading_anchor)
        self.assertNotIn("<a ", page)
        self.assertNotIn("<img", page)
        self.assertIn("[a](http://example.com) ![b](../x.svg) [c](javascript:x)", page)

    def test_hostile_text_comes_out_literal(self):
        # An experiment whose name, description, id and base hold HTML, entities and Markdown: in
        # report.html every one of them is text inside a code span, never a tag of its own, and the
        # page's tags are the renderer's alone.
        folder = self.copy_of(self.made, "hostile")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        hostile = "<script>alert(1)</script> & \"x\" | *y* <b>"
        config.update(name=hostile, description=hostile + " " + HOSTILE_DESCRIPTION, id=HOSTILE_ID,
                      base=HOSTILE_BASE_ID)
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file)
        out = os.path.join(self.folder, "hostile_report")
        run_main([folder, "--out", out])
        page = read_text(os.path.join(out, analyze.REPORT_HTML_FILE))
        parsed = PageTags(page)
        self.assertTrue(parsed.balanced)
        self.assertLessEqual(set(parsed.tags), PAGE_TAGS)
        self.assertNotIn("script", parsed.tags)
        self.assertNotIn("<script", page)
        self.assertIn("<code>" + html.escape(hostile) + "</code>", page)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;x&quot; | *y* &lt;b&gt;", page)
        # Each text from an input, wherever it is, inside a code span: the name, the id and the base.
        for text in (hostile, one_line_as_written(HOSTILE_ID), one_line_as_written(HOSTILE_BASE_ID)):
            held = [inside for data, inside in parsed.texts if text in data]
            self.assertTrue(held and all(held), text)
        for part in HOSTILE_PARTS:
            outside = "".join(data for data, inside in parsed.texts if not inside)
            self.assertNotIn(part, outside, part)


class StudentCommandLine(Temporary):
    """**The command line as a student meets it** (doc/analysis.md, "The analyzer"): the report's
    absolute path printed, and --open handing report.html to the system's browser; the output folder
    named after the input when --out is not given, and a line when it replaces another input's
    analysis; plain words for a ZIP file cut short, an absent base and the exit status."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup()
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.pack = fake_experiment.write_pack(os.path.join(cls.folder, "pack.zip"), [cls.base.folder, cls.made.folder])

    def run_caught(self, arguments):
        """analyze.main with both its streams caught: (exit status, standard output, standard error)."""
        printed, said = io.StringIO(), io.StringIO()
        with redirect_stdout(printed), redirect_stderr(said):
            try:
                status = analyze.main(arguments)
            except SystemExit as leaving:
                status = leaving.code
        return status, printed.getvalue(), said.getvalue()

    def test_the_report_s_path_and_the_exit_status_last(self):
        out = os.path.join(self.folder, "path")
        status, printed, said = self.run_caught([self.pack, "--out", out])
        self.assertEqual((status, said), (analyze.EXIT_PASSED, ""))
        lines = printed.rstrip("\n").split("\n")
        self.assertEqual(lines[-2], "the report, to open in a browser: "
                                    + os.path.abspath(os.path.join(out, "report.html")))
        self.assertEqual(lines[-1], "exit status 0: every check passed, the board's numbers trusted")
        # A disagreement: what made the 1, in words.
        folder = self.copy_of(self.made, "disagreeing")
        rewrite_points(folder, lambda row: row.update(rpm="1") if is_second_point(row) else None)
        status, printed, _ = self.run_caught([folder, "--out", os.path.join(self.folder, "disagreeing_report")])
        self.assertEqual(status, analyze.EXIT_FAILED)
        # The speed changed in points.csv disagrees with index.csv's too, a problem with the files.
        self.assertEqual(printed.rstrip("\n").split("\n")[-1],
                         "exit status 1: something needs looking at: the board's numbers disagree in 1 experiment(s) "
                         "and 1 problem(s) with the experiments' files, each named above and in the report")
        # --quiet: nothing at all.
        status, printed, said = self.run_caught([self.pack, "--out", out, "--quiet"])
        self.assertEqual((status, printed, said), (analyze.EXIT_PASSED, "", ""))

    def test_open_hands_report_html_to_the_browser(self):
        out = os.path.join(self.folder, "opened")
        report = os.path.abspath(os.path.join(out, "report.html"))
        expected = pathlib.Path(report).as_uri()
        system = analyze.platform.system()
        # Not opened: the system's own command to open it, the path quoted, as the setup gives it.
        command = analyze.open_command(system, system == "Linux" and analyze.is_wsl(analyze.platform.release()), report)
        self.assertIn(f'"{report}"', command)
        for answer, words in ((True, f"the report, opened in the browser: {report}\n"),
                              (False, f"the report, not opened, as no browser starts from this terminal: {report}\n"
                                      f"open it with: {command}\n")):
            with mock.patch.object(analyze.webbrowser, "open", return_value=answer) as opened:
                status, printed, _ = self.run_caught([self.pack, "--out", out, "--open"])
            self.assertEqual(status, analyze.EXIT_PASSED)
            opened.assert_called_once_with(expected)
            self.assertIn(words + "exit status 0: ", printed)
        # A browser that fails to start is the same as none.
        with mock.patch.object(analyze.webbrowser, "open", side_effect=analyze.webbrowser.Error("none")):
            status, printed, _ = self.run_caught([self.pack, "--out", out, "--open"])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertIn(f"open it with: {command}\n", printed)
        # Without --open, no browser is asked.
        with mock.patch.object(analyze.webbrowser, "open") as opened:
            self.run_caught([self.pack, "--out", out])
        opened.assert_not_called()
        # --quiet with --open: nothing printed, the browser asked all the same.
        with mock.patch.object(analyze.webbrowser, "open", return_value=True) as opened:
            status, printed, said = self.run_caught([self.pack, "--out", out, "--open", "--quiet"])
        opened.assert_called_once_with(expected)
        self.assertEqual((status, printed, said), (analyze.EXIT_PASSED, "", ""))

    def test_the_default_output_folder(self):
        # Each run of characters a shell would need quoted one `_`, none at either end; any script's
        # letters kept, an accent written apart (as macOS writes a name) joined to its letter.
        cases = ((["pack.zip"], "pack_analysis"), ([os.path.join("downloads", "pack (1).zip")], "pack_1_analysis"),
                 (["pack_of_2_experiments (1).zip"], "pack_of_2_experiments_1_analysis"),
                 (["a  b&c's [2].zip"], "a_b_c_s_2_analysis"), (["(1)"], "1_analysis"),
                 (["2026-12-06_1510_пропеллер"], "2026-12-06_1510_пропеллер_analysis"),
                 (["cafe\u0301.zip"], "caf\u00e9_analysis"), (["( ).zip"], "input_analysis"),
                 ([os.path.join("card", "")], "card_analysis"), (["a.ZIP", "b.zip", "c"], "a_and_2_more_analysis"),
                 ([os.path.join("manual", "31_bottom.WAV")], "31_bottom_analysis"),
                 (["2026-12-06_1510_p08a"], "2026-12-06_1510_p08a_analysis"), (["run.v2"], "run.v2_analysis"),
                 ([".zip"], ".zip_analysis"),
                 (["."], os.path.basename(os.path.abspath(".")) + "_analysis"))
        for paths, name in cases:
            self.assertEqual(analyze.default_output_folder(paths), name, paths)
        # A root has no name of its own.
        root = os.path.abspath(os.sep)
        self.assertEqual(analyze.default_output_folder([root]), "input_analysis")
        # Run without --out in a folder of its own: the folder made there, after the pack.
        place = os.path.join(self.folder, "default_place")
        os.makedirs(place)
        status, printed, said = run_tool("analyze.py", [self.pack], cwd=place)
        self.assertEqual(status, analyze.EXIT_PASSED, said)
        self.assertEqual(sorted(os.listdir(place)), ["pack_analysis"])
        for name in ("report.md", "report.html", "analysis.json"):
            self.assertTrue(os.path.isfile(os.path.join(place, "pack_analysis", name)), name)
        # The path printed whole, as the folder's real name: a temporary folder's name may run through a
        # link, as macOS's /var does to /private/var.
        lines = [line for line in printed.decode("utf-8").split("\n") if line.startswith("the report, ")]
        self.assertEqual(len(lines), 1)
        shown_path = lines[0].split(": ", 1)[1]
        self.assertTrue(os.path.isabs(shown_path))
        self.assertTrue(os.path.samefile(shown_path, os.path.join(place, "pack_analysis", "report.html")))
        # The folder the analyzer runs in, given as the input, would hold its own output: refused,
        # with what to do.
        status, _, said = run_tool("analyze.py", ["."], cwd=place)
        self.assertEqual(status, analyze.EXIT_USAGE)
        self.assertIn(b"name another folder with --out", said)

    def test_a_line_when_another_input_s_analysis_is_replaced(self):
        keep = "; to keep each analysis, give each run a folder of its own with --out\n"
        out = os.path.join(self.folder, "replaced")
        status, printed, _ = self.run_caught([self.pack, "--out", out])
        self.assertNotIn("now replaced", printed)
        # The same inputs again, or the same pack typed another way: a run again, nothing said.
        for again in (self.pack, os.path.join(os.path.dirname(self.pack), ".", os.path.basename(self.pack)),
                      os.path.relpath(self.pack)):
            status, printed, _ = self.run_caught([again, "--out", out])
            self.assertNotIn("now replaced", printed, again)
        # Other experiments' analysis in the folder: said, naming what it was of, with how to keep each.
        status, printed, _ = self.run_caught([self.made.folder, "--out", out])
        self.assertIn(f"{out} held the analysis of {self.base.id} and {self.made.id}, now replaced by this one{keep}",
                      printed)
        # A pack of other experiments by the same name, as every pack of a base and a propeller is
        # pack_of_2_experiments.zip: the same path, other experiments, said.
        others = os.path.join(self.folder, "same_name")
        os.makedirs(others)
        second = fake_experiment.make_experiment(others, a_later_propeller(quiet_setup(base=self.base.id), "p09b", 1))
        named = os.path.join(others, "pack_of_2_experiments.zip")
        fake_experiment.write_pack(named, [self.base.folder, self.made.folder])
        out = os.path.join(self.folder, "same_name_report")
        self.run_caught([named, "--out", out])
        fake_experiment.write_pack(named, [self.base.folder, second.folder])
        status, printed, _ = self.run_caught([named, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertIn(f"{out} held the analysis of {self.base.id} and {self.made.id}, now replaced by this one{keep}",
                      printed)
        # Many named in part, the rest counted.
        words = analyze.replaced_words("out", [f"{number}.wav" for number in range(6)],
                                       SimpleNamespace(experiments=[], recordings=[]))
        self.assertTrue(words.startswith("out held the analysis of 0.wav, 1.wav, 2.wav and 3 more, now replaced"),
                        words)
        # An analysis.json that cannot be read is still an earlier analysis.
        with open(os.path.join(out, "analysis.json"), "w", encoding="utf-8") as file:
            file.write("not JSON")
        status, printed, _ = self.run_caught([self.made.folder, "--out", out])
        self.assertIn(f"{out} held an earlier analysis, now replaced by this one{keep}", printed)

    def test_a_zip_file_cut_short(self):
        # A pack cut to part of its length, as a download stopped part way leaves it: plain words, and
        # exit status 1, an input that could not be read, where an input holding nothing is 4.
        with open(self.pack, "rb") as file:
            data = file.read()
        cut = os.path.join(self.folder, "cut.zip")
        with open(cut, "wb") as file:
            file.write(data[:len(data) // 2])
        status, printed, said = self.run_caught([cut, "--out", os.path.join(self.folder, "cut_report")])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertIn(f"{cut} is a ZIP file that is not whole, cut short while downloading: download it again\n", said)
        self.assertEqual(said.rstrip("\n").split("\n")[-1],
                         "exit status 1: something needs looking at: an input could not be read, as said above")
        # A download that stopped at once: empty, or the first bytes of the signature alone.
        for name, start in (("empty.zip", b""), ("tiny.zip", b"PK")):
            short = os.path.join(self.folder, name)
            with open(short, "wb") as file:
                file.write(start)
            status, _, said = self.run_caught([short, "--out", os.path.join(self.folder, name + "_report")])
            self.assertEqual(status, analyze.EXIT_FAILED, name)
            self.assertIn(f"{short} is a ZIP file that is not whole, cut short while downloading: download it again\n",
                          said)
        # Whole in length, its directory damaged, as a copy may leave it: zipfile reads its end but
        # not its directory. The same exit status, in words that say what to do. The directory's
        # second record is the one damaged: from Python 3.14, is_zipfile checks the first record's
        # signature as well as the end, and a file failing that is taken for one cut short.
        damaged = os.path.join(self.folder, "damaged.zip")
        end = data.rindex(b"PK\x05\x06")
        directory = int.from_bytes(data[end + 16:end + 20], "little")
        self.assertEqual(data[directory:directory + 4], b"PK\x01\x02")
        second = data.index(b"PK\x01\x02", directory + 4)
        with open(damaged, "wb") as file:
            file.write(data[:second] + b"PK\x00\x00" + data[second + 4:])
        self.assertTrue(zipfile.is_zipfile(damaged))
        status, _, said = self.run_caught([damaged, "--out", os.path.join(self.folder, "damaged_report")])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertIn(f"{damaged} is a ZIP file that cannot be read, damaged while downloading or copying: download it "
                      "again (", said)
        self.assertEqual(said.rstrip("\n").split("\n")[-1],
                         "exit status 1: something needs looking at: an input could not be read, as said above")
        # In a folder beside an experiment: a problem with the inputs, the experiment analysed.
        holder = os.path.join(self.folder, "holder")
        os.makedirs(holder)
        shutil.copyfile(cut, os.path.join(holder, "cut.zip"))
        shutil.copytree(self.made.folder, os.path.join(holder, self.made.id))
        out = os.path.join(self.folder, "holder_report")
        status, printed, _ = self.run_caught([holder, "--out", out])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertIn(analyze.literal(f"{os.path.join(holder, 'cut.zip')} is a ZIP file that is not whole, cut short "
                                      "while downloading: download it again"), report_of(out))
        # A file named .zip that never was one: nothing to analyze, 4, as before.
        other = os.path.join(self.folder, "other.zip")
        with open(other, "wb") as file:
            file.write(b"not a pack")
        status, _, said = self.run_caught([other, "--out", os.path.join(self.folder, "other_report")])
        self.assertEqual(status, analyze.EXIT_NOTHING)
        self.assertIn(f"{other}: not a folder, a ZIP pack or a WAV file\n", said)
        self.assertTrue(said.endswith("exit status 4: nothing to analyze\n"))

    def test_a_tilde_the_shell_left_is_the_home_folder(self):
        # Typed inside quotes, "~/Downloads/pack (1).zip", the shell leaves the ~ as it is: the
        # analyzer reads it as the home folder, for the input and for --out alike.
        home = os.path.join(self.folder, "home")
        os.makedirs(os.path.join(home, "Downloads"))
        shutil.copyfile(self.pack, os.path.join(home, "Downloads", "pack (1).zip"))
        with mock.patch.dict(os.environ, {"HOME": home, "USERPROFILE": home}):
            status, printed, _ = self.run_caught([os.path.join("~", "Downloads", "pack (1).zip"), "--out",
                                                  os.path.join("~", "analyses", "first")])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertTrue(os.path.isfile(os.path.join(home, "analyses", "first", "report.html")))
        self.assertIn(os.path.join(home, "analyses", "first", "report.html"), printed)
        # A path that exists as typed is kept, and one not found anywhere is said not found.
        self.assertEqual(analyze.home_expanded(self.pack), self.pack)
        self.assertEqual(analyze.home_expanded("~nobody"), "~nobody")
        with mock.patch.dict(os.environ, {"HOME": home, "USERPROFILE": home}):
            self.assertEqual(analyze.home_expanded("~/nowhere.zip"), os.path.join(home, "nowhere.zip"))

    def test_the_exit_status_in_words(self):
        # A command-line mistake and a refused folder end as every run does, with the words.
        status, _, said = self.run_caught(["--no-such-option"])
        self.assertEqual(status, analyze.EXIT_USAGE)
        self.assertTrue(said.endswith("exit status 2: a command-line mistake, said above\n"), said)
        status, _, said = self.run_caught([self.made.folder, "--out", self.made.folder])
        self.assertEqual(status, analyze.EXIT_USAGE)
        self.assertTrue(said.endswith("exit status 2: a command-line mistake, said above\n"), said)
        # Loose recordings alone: no board's number, so none is said trusted.
        wav = os.path.join(self.made.folder, "audio", sorted(os.listdir(os.path.join(self.made.folder, "audio")))[0])
        status, printed, _ = self.run_caught([wav, "--out", os.path.join(self.folder, "loose_alone")])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertEqual(printed.rstrip("\n").split("\n")[-1],
                         "exit status 0: every recording read; no experiment, so no board's number to check")
        # Status 3, and a 1 made by results.json alone, each in its own words.
        self.assertEqual(analyze.exit_words(analyze.EXIT_PARTLY_CHECKED),
                         "nothing disagrees, but some numbers could not be checked, so the board's numbers are not "
                         "trusted")
        analysis = SimpleNamespace(experiments=[(SimpleNamespace(problems=[]), {"verdict": "passed",
                                                                                "results": {"verdict": "failed"}})],
                                   problems=[])
        self.assertEqual(analyze.exit_words(analyze.EXIT_FAILED, analysis),
                         "something needs looking at: results.json disagrees in 1 experiment(s), each named above and "
                         "in the report")

    def test_a_python_without_the_libraries_is_told_to_use_uv(self):
        # Python's own site-packages left out (-S), as a computer's own python3 without numpy: what to
        # type, not a traceback, and exit status 2.
        status, printed, said = run_tool("analyze.py", ["pack.zip"], flags=("-S",))
        said = said.decode("utf-8")
        self.assertEqual((status, printed), (analyze.EXIT_USAGE, b""), said)
        self.assertNotIn("Traceback", said)
        self.assertIn("numpy is not installed for this Python", said)
        self.assertIn("    uv run --locked --python 3.13 tools/analyze.py <pack.zip> --open\n", said)
        self.assertTrue(said.endswith("exit status 2: a command-line mistake: the analyzer runs through uv, as "
                                      "doc/operator.md says\n"), said)

    def test_an_absent_base_said_once_per_experiment(self):
        # Two propellers naming the baseline, which is not among the inputs: one line each on standard
        # error, with what to do, and the exit status as without it.
        second = fake_experiment.make_experiment(os.path.join(self.folder, "second"), a_later_propeller(
            quiet_setup(base=self.base.id), "p09b", 1))
        pack = fake_experiment.write_pack(os.path.join(self.folder, "without_base.zip"), [self.made.folder, second.folder])
        status, _, said = self.run_caught([pack, "--out", os.path.join(self.folder, "without_base")])
        self.assertEqual(status, analyze.EXIT_PASSED)
        lines = said.rstrip("\n").split("\n")
        self.assertEqual(sorted(lines), sorted(
            f"{made}'s base {self.base.id} is not among the inputs: tick it with {made} on the experiments page, or "
            "add its pack or folder" for made in (self.made.id, second.id)))
        # Named with --base and absent: that option's words.
        status, _, said = self.run_caught([self.made.folder, "--base", "nowhere", "--out",
                                           os.path.join(self.folder, "base_nowhere")])
        self.assertEqual(said, f"{self.made.id}'s base nowhere is not among the inputs: add its pack or folder, or give "
                               "--base the id of an experiment among them\n")
        # With the base among the inputs, nothing.
        status, _, said = self.run_caught([self.pack, "--out", os.path.join(self.folder, "with_base")])
        self.assertEqual(said, "")


class ZeroRuleAuto(Temporary):
    """**The zero rule found for each experiment** (`--zero-rule auto`, the default): the numbers a
    zero changes compared under both rules, the check held to the one they all agree with, "last"
    when both or neither do; said in the experiment's section, the footer and check.csv; a rule given
    on the command line as before."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        drift = (40, 90)
        cls.last = fake_experiment.make_experiment(os.path.join(cls.folder, "last"), quiet_setup(zero_drift_counts=drift))
        cls.line = fake_experiment.make_experiment(os.path.join(cls.folder, "line"),
                                                   quiet_setup(zero_drift_counts=drift, zero_rule="line"))

    def test_each_board_s_rule_found(self):
        for made, rule in ((self.last, "last"), (self.line, "line")):
            experiment, outcome = analyze.analyze([made.folder]).experiments[0]
            chosen = outcome["zero_rule"]
            self.assertEqual((chosen["option"], chosen["used"], chosen["found"]), ("auto", rule, rule), rule)
            self.assertEqual(outcome["verdict"], "passed", rule)
            other = "line" if rule == "last" else "last"
            self.assertEqual(chosen[rule]["disagree"], 0)
            self.assertGreater(chosen[other]["disagree"], 0)
            self.assertEqual(chosen[rule]["compared"], chosen[other]["compared"])
            # The same check as with that rule given, number for number.
            _, given = analyze.analyze([made.folder], zero_rule=rule).experiments[0]
            self.assertEqual([(entry["where"], entry["quantity"], entry["recomputed"]) for entry in outcome["comparisons"]],
                             [(entry["where"], entry["quantity"], entry["recomputed"]) for entry in given["comparisons"]])

    def test_said_in_the_report_and_check_csv(self):
        out = os.path.join(self.folder, "line_report")
        status, _ = run_main([self.line.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        report = report_of(out)
        found = re.findall(r"\n\*\*The zero:\*\* [^\n]+\n", report)
        self.assertEqual(len(found), 1)
        self.assertIn("agree reckoned against the zero line, straight between the zeros either side, as this board "
                      "wrote them, and are held to it; against the last zero before each window, the engine's decision "
                      "D2, ", found[0])
        self.assertNotIn("as the board writes them", found[0])
        self.assertIn("points.csv's thrust, idle draw and wake are held against the zero they agree with, as each "
                      "experiment's section says", report)
        _, rows = csv_rows(out, "check.csv")
        self.assertEqual({row["zero_rule"] for row in rows if row["where"] != "files"}, {"line"})
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        self.assertEqual(document["analyzer"]["settings"]["zero_rule"], "auto")
        self.assertEqual(document["experiments"][0]["check"]["zero_rule"]["found"], "line")
        # A rule given: no paragraph of its own, the footer's words for it, every row that rule's.
        out = os.path.join(self.folder, "given_report")
        status, _ = run_main([self.last.folder, "--out", out, "--zero-rule", "last"])
        report = report_of(out)
        self.assertNotIn("**The zero:**", report)
        self.assertIn("points.csv's thrust, idle draw and wake are held against the last zero before each window (the "
                      "engine's decision D2); the charts draw the zero line.", report)
        _, rows = csv_rows(out, "check.csv")
        self.assertEqual({row["zero_rule"] for row in rows}, {"last"})

    def test_both_and_neither(self):
        # No cell and no wake: the idle draw alone, its zeros alike, the same under both rules, held
        # against the last zero.
        bare = fake_experiment.make_experiment(os.path.join(self.folder, "bare"), quiet_setup(cell=False, wake=False))
        _, outcome = analyze.analyze([bare.folder]).experiments[0]
        self.assertEqual((outcome["zero_rule"]["found"], outcome["zero_rule"]["used"]), ("both", "last"))
        self.assertGreater(outcome["zero_rule"]["line"]["compared"], 0)
        self.assertIn("agree reckoned either way", analyze.zero_rule_words(outcome["zero_rule"]))
        # A dwell's thrust changed: neither rule agrees, and the check holds the last zero's and fails.
        folder = self.copy_of(self.last, "neither")
        rewrite_points(folder, lambda row: row.update(thrust_g="99") if is_second_point(row) else None)
        _, outcome = analyze.analyze([folder]).experiments[0]
        self.assertEqual((outcome["zero_rule"]["found"], outcome["zero_rule"]["used"]), ("neither", "last"))
        self.assertEqual(outcome["verdict"], "failed")
        self.assertIn("agree under neither zero", analyze.zero_rule_words(outcome["zero_rule"]))
        # Nothing a zero changes compared: said, and held against the last zero.
        nothing = {"option": "auto", "used": "last", "found": "none", "last": {"compared": 0, "disagree": 0},
                   "line": {"compared": 0, "disagree": 0}}
        self.assertIn("none could be compared, so nothing tells the two zeros apart",
                      analyze.zero_rule_words(nothing))
        # A rule given: no words of its own.
        self.assertEqual(analyze.zero_rule_words({"option": "last", "used": "last", "found": None}), "")

    def test_each_rule_found_counts_the_other_s(self):
        # Each paragraph counts the other rule's numbers, or under neither both: each count its own.
        counts = {"option": "auto", "last": {"compared": 38, "disagree": 3}, "line": {"compared": 37, "disagree": 12}}
        opening = "**The zero:** points.csv's thrust, idle draw and wake"
        self.assertEqual(analyze.zero_rule_words(dict(counts, found="last")),
                         f"{opening} agree reckoned against the last zero before each window, as the board writes "
                         "them; against the zero line, 12 of the 37 would disagree.")
        self.assertEqual(analyze.zero_rule_words(dict(counts, found="line")),
                         f"{opening} agree reckoned against the zero line, straight between the zeros either side, as "
                         "this board wrote them, and are held to it; against the last zero before each window, the "
                         "engine's decision D2, 3 of the 38 would disagree.")
        self.assertEqual(analyze.zero_rule_words(dict(counts, found="neither")),
                         f"{opening} agree under neither zero, and are held against the last zero before each window, "
                         "as the board writes them: 3 of the 38 disagree there, and against the zero line 12 of the 37 "
                         "would.")

    def test_a_board_writing_each_leg_s_closing_zero_first_across_a_reset(self):
        # Its rows out of the windows' order, and telemetry.csv split by a reset: the trial places the
        # rows as the rule "line" does, and the check passes as with that rule given.
        made = fake_experiment.make_reset_experiment(
            os.path.join(self.folder, "zero_first_reset"),
            quiet_setup(zero_drift_counts=(40, 90), zero_rule="line", zero_first=True), 13, 30_000_000)
        experiment, auto = analyze.analyze([made.folder]).experiments[0]
        self.assertGreater(len(experiment.telemetry.segments), 1)
        _, given = analyze.analyze([made.folder], zero_rule="line").experiments[0]
        self.assertEqual((auto["zero_rule"]["used"], auto["zero_rule"]["found"]), ("line", "line"))
        self.assertEqual((auto["verdict"], auto["compared"]), ("passed", given["compared"]))
        self.assertEqual(given["verdict"], "passed")

    def test_the_trial_leaves_the_experiment_as_it_was(self):
        # The trial reads a copy: the experiment's own problems and notes the same with it or without.
        experiment = analyze.Experiment(analyze.Folder(self.line.folder))
        before = (list(experiment.problems), list(experiment.notes), [row.recomputed for row in experiment.rows])
        analyze.zero_rule_trial(experiment)
        self.assertEqual((experiment.problems, experiment.notes, [row.recomputed for row in experiment.rows]), before)


def baseline_on_propeller(folder, propeller_id):
    """**A baseline whose config.json names a propeller as its base**, made once in `folder`: the one
    way a baseline is set against a propeller, as `--base` never sets the motor alone against one."""
    where = os.path.join(folder, "baseline_on_propeller")
    setup = dataclasses.replace(fake_experiment.baseline_setup(quiet_setup()), name="base02", base=propeller_id)
    if os.path.isdir(where):
        return fake_experiment.make_experiment(os.path.join(folder, "baseline_on_propeller_again"), setup)
    return fake_experiment.make_experiment(where, setup)


class DeltasAsCompared(Temporary):
    """**deltas.csv as the comparisons rule** (doc/analysis.md, "Comparisons and verdicts"): a dry run,
    either side, a point each with the note `dry_run` and no number; against a baseline, the thrust in
    grams alone; the report's "Against the base" alike."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup()
        cls.base = fake_experiment.make_experiment(cls.folder, fake_experiment.baseline_setup(setup))
        cls.made = fake_experiment.make_experiment(cls.folder, dataclasses.replace(setup, base=cls.base.id))
        cls.dry = fake_experiment.make_experiment(cls.folder, a_later_propeller(setup, "dry1", 1, dry_run=True,
                                                                                base=cls.made.id))
        cls.on_dry = fake_experiment.make_experiment(cls.folder, a_later_propeller(setup, "p09b", 2, base=cls.dry.id))
        cls.out = os.path.join(cls.folder, "report")
        cls.status, _ = run_main([cls.made.folder, cls.base.folder, cls.dry.folder, cls.on_dry.folder, "--out", cls.out])
        _, cls.rows = csv_rows(cls.out, "deltas.csv")
        cls.report = report_of(cls.out)

    def test_a_dry_run_either_side_is_a_note_and_no_number(self):
        analysis = analyze.analyze([self.made.folder, self.dry.folder])
        dry = [experiment for experiment, _ in analysis.experiments if experiment.id == self.dry.id][0]
        targets = [target for target, _, _ in analyze.settled_points(dry, "rpm")]
        for experiment in (self.dry.id, self.on_dry.id):
            rows = [row for row in self.rows if row["experiment"] == experiment]
            self.assertTrue(rows, experiment)
            self.assertTrue(all(row["note"] == "dry_run" for row in rows), experiment)
            for name in ("quantity", "unit", "value", "base_value", "delta", "delta_percent"):
                self.assertEqual({row[name] for row in rows}, {""}, (experiment, name))
        self.assertEqual([float(row["target_rpm"]) for row in self.rows if row["experiment"] == self.dry.id], targets)
        for identifier in (self.dry.id, self.on_dry.id):
            section = section_of(section_of(self.report, f"## `{identifier}`"), "### Against the base")
            self.assertIn("**Not compared:** ", section)
            self.assertNotIn("| Target (RPM) |", section)
        self.assertIn("This experiment is a dry run: nothing turned, so no point is set against the base.",
                      section_of(self.report, f"## `{self.dry.id}`"))
        self.assertIn(f"The base, `{self.dry.id}`, is a dry run: nothing turned, so no point is set against the base.",
                      section_of(self.report, f"## `{self.on_dry.id}`"))

    def test_against_a_baseline_the_thrust_in_grams_alone(self):
        rows = [row for row in self.rows if row["experiment"] == self.made.id and row["note"] == ""]
        thrust = [row for row in rows if row["quantity"] == "thrust_g"]
        power = [row for row in rows if row["quantity"] in ("power_w", "power_less_idle_w")]
        self.assertTrue(thrust and power)
        self.assertTrue(all(row["delta"] != "" and row["delta_percent"] == "" for row in thrust))
        self.assertTrue(all(row["delta_percent"] != "" for row in power))
        section = section_of(section_of(self.report, f"## `{self.made.id}`"), "### Against the base")
        header, _, table = table_after(section, "### Against the base")
        self.assertNotIn("Δ thrust (%)", header)
        self.assertIn("Δ thrust (g)", header)
        self.assertTrue(all(len(row) == len(header) for row in table))
        self.assertIn("Against a baseline, the thrust in grams alone", section)
        # Between two propellers, the thrust's percentage as before.
        later = fake_experiment.make_experiment(os.path.join(self.folder, "propellers"), a_later_propeller(
            quiet_setup(), "p10c", 3, base=self.made.id))
        analysis = analyze.analyze([later.folder, self.made.folder])
        experiment = [experiment for experiment, _ in analysis.experiments if experiment.id == later.id][0]
        deltas = [entry for entry in analyze.base_deltas(experiment, experiment.base_experiment)
                  if entry["quantity"] == "thrust_g" and entry["note"] == ""]
        self.assertTrue(deltas and all(entry["delta_percent"] is not None for entry in deltas))
        self.assertIn("Δ thrust (%)", analyze.deltas_markdown(experiment, experiment.base_experiment))
        # A baseline against a propeller, the baseline on the experiment's side, as its config.json
        # names it: grams alone too.
        on_propeller = baseline_on_propeller(self.folder, self.made.id)
        analysis = analyze.analyze([on_propeller.folder, self.made.folder])
        baseline = [experiment for experiment, _ in analysis.experiments if experiment.id == on_propeller.id][0]
        self.assertEqual((baseline.kind, baseline.base_experiment.kind), ("baseline", "propeller"))
        deltas = [entry for entry in analyze.base_deltas(baseline, baseline.base_experiment)
                  if entry["quantity"] == "thrust_g" and entry["note"] == ""]
        self.assertTrue(deltas and all(entry["delta_percent"] is None for entry in deltas))
        markdown = analyze.deltas_markdown(baseline, baseline.base_experiment)
        self.assertIn("Δ thrust (g)", markdown)
        self.assertNotIn("Δ thrust (%)", markdown)

    def test_the_comparisons_give_a_baseline_s_thrust_and_g_w_in_their_units(self):
        # comparisons.csv and analysis.json as deltas.csv: against a baseline, either side, the thrust
        # and g/W with no percentage; the power keeps its own.
        _, rows = csv_rows(self.out, "comparisons.csv")
        loads = [row for row in rows if row["experiment"] == self.made.id and row["base"] == self.base.id
                 and row["position"] == "" and row["note"] == ""]
        for quantity, percent in (("thrust_g", False), ("grams_per_watt", False), ("power_w", True)):
            chosen = [row for row in loads if row["quantity"] == quantity]
            self.assertTrue(chosen and all(row["delta"] != "" for row in chosen), quantity)
            self.assertEqual({row["delta_percent"] != "" for row in chosen}, {percent}, quantity)
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        made = [entry for entry in document["experiments"] if entry["summary"]["experiment"] == self.made.id][0]
        percents = {entry["quantity"]: entry["percent"] for entry in made["comparisons"]["axes"]["rpm"]["loads"]}
        self.assertIsNone(percents["thrust_g"])
        self.assertIsNone(percents["grams_per_watt"])
        self.assertIsNotNone(percents["power_w"])
        # The baseline on the experiment's side, as its config.json names it, and between two
        # propellers the percentages as before.
        on_propeller = baseline_on_propeller(self.folder, self.made.id)
        analysis = analyze.analyze([on_propeller.folder, self.made.folder])
        for experiment, outcome in analysis.experiments:
            if experiment.id == on_propeller.id:
                rows = [row for row in outcome["comparison"]["rows"]
                        if row["quantity"] in ("thrust_g", "grams_per_watt") and row["delta"] is not None]
                self.assertTrue(rows and all(row["delta_percent"] is None for row in rows))
        later = fake_experiment.make_experiment(os.path.join(self.folder, "two_propellers"), a_later_propeller(
            quiet_setup(), "p10c", 3, base=self.made.id))
        analysis = analyze.analyze([later.folder, self.made.folder])
        outcome = [outcome for experiment, outcome in analysis.experiments if experiment.id == later.id][0]
        rows = [row for row in outcome["comparison"]["rows"]
                if row["quantity"] == "thrust_g" and row["delta"] is not None]
        self.assertTrue(rows and all(row["delta_percent"] is not None for row in rows))


class ReadmeFormat(Temporary):
    """**README.txt's format version** (protocol.md, "Data files"): 1 read, another or none a problem
    with the folder that names it."""

    def test_the_format_version(self):
        made = fake_experiment.make_experiment(self.folder, quiet_setup())
        self.assertEqual(analyze.readme_format_version(["DRY RUN: x", f"propeller_prober experiment {made.id}, format "
                                                        "version 1", ""]), "1")
        self.assertIsNone(analyze.readme_format_version(["propeller_prober experiment x", "format version 1"]))
        experiment, _ = analyze.analyze([made.folder]).experiments[0]
        self.assertEqual(experiment.problems, [])
        cases = (("format version 2", "README.txt says format version 2, where this analyzer reads format version 1: the "
                                      "folder's files may mean something else, and need an analyzer that reads that "
                                      "format"),
                 # The whole version, not its first digit.
                 ("format version 10", "README.txt says format version 10, where this analyzer reads format version 1: "
                                       "the folder's files may mean something else, and need an analyzer that reads "
                                       "that format"),
                 (None, "README.txt names no format version, where the board's names format version 1: a folder the "
                        "board did not write, or a README.txt changed since"))
        for number, (version, problem) in enumerate(cases):
            folder = self.copy_of(made, f"version_{number}")
            path = os.path.join(folder, "README.txt")
            with open(path, encoding="utf-8") as file:
                text = file.read()
            if version is None:
                text = text.replace(", format version 1", "")
            else:
                text = text.replace("format version 1", version)
            with open(path, "w", newline="\n", encoding="utf-8") as file:
                file.write(text)
            out = os.path.join(self.folder, f"version_{number}_report")
            status, _ = run_main([folder, "--out", out])
            self.assertEqual(status, analyze.EXIT_FAILED)
            experiment, _ = analyze.analyze([folder]).experiments[0]
            self.assertEqual(experiment.problems, [problem])
            self.assertIn(analyze.literal(problem), report_of(out))


class LevelsAtTheFloor(Temporary):
    """**A level within 3 dB of its room's floor is a bound** (doc/analysis.md, "Comparisons and
    verdicts"): against a base at its floor a delta is at least what it reads, at this experiment's
    floor at most, and with both there nothing; such points left out of a verdict with others; a
    propeller with a tone above 18 kHz against a base with nothing there louder by at least what it
    reads, never by exactly that."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        setup = quiet_setup(sweeps=2, tones_db=TONES_DB)
        cls.base = fake_experiment.make_experiment(cls.folder, setup)
        cls.made = fake_experiment.make_experiment(cls.folder, a_later_propeller(setup, "p09b", 1, ultrasound_db=60.0,
                                                                                 base=cls.base.id))
        cls.same = fake_experiment.make_experiment(cls.folder, a_later_propeller(setup, "p10c", 2, base=cls.base.id))
        cls.out = os.path.join(cls.folder, "report")
        run_main([cls.made.folder, cls.same.folder, cls.base.folder, "--out", cls.out])
        analysis = analyze.analyze([cls.made.folder, cls.same.folder, cls.base.folder])
        cls.outcomes = {experiment.id: outcome for experiment, outcome in analysis.experiments}

    def test_a_tone_above_18_khz_against_a_base_with_nothing_there(self):
        comparison = self.outcomes[self.made.id]["comparison"]
        for axis in comparison["axes"]:
            verdict = analyze.verdict_of(comparison, axis, "above_18khz_db", analyze.MEAN_POSITION)
            self.assertEqual((verdict["sign"], verdict["bound"], verdict["floor_points"]), ("above", "lower", 0), axis)
            words = comparison["headlines"][axis]["above_18khz"]
            self.assertRegex(words, r"^Above 18 kHz: louder by at least [0-9.]+ dB \(from \+[0-9.]+ to \+[0-9.]+\), as "
                                    r"the base lies within 3 dB of its room's floor\.$")
            self.assertNotRegex(words, r"louder by [0-9]")
        rows = [row for row in comparison["rows"] if row["quantity"] == "above_18khz_db" and row["note"] != "no_base"]
        self.assertTrue(rows and all(row["note"] == analyze.BASE_AT_FLOOR for row in rows))
        # The A-weighted level stands well above both floors: judged as before.
        verdict = analyze.verdict_of(comparison, "rpm", "a_weighted_db", analyze.MEAN_POSITION)
        self.assertEqual((verdict["bound"], verdict["floor_points"]), (None, 0))
        _, rows = csv_rows(self.out, "comparisons.csv")
        self.assertIn("base_at_floor", {row["note"] for row in rows if row["experiment"] == self.made.id})
        _, rows = csv_rows(self.out, "verdicts.csv")
        words = [row["words"] for row in rows if row["experiment"] == self.made.id and row["quantity"] == "above_18khz_db"]
        self.assertTrue(words and all(word.startswith("louder, by at least each delta: the base lies within 3 dB of its "
                                                      "room's floor") for word in words), words)

    def test_both_at_their_floors_say_nothing(self):
        comparison = self.outcomes[self.same.id]["comparison"]
        for axis in comparison["axes"]:
            entry = analyze.verdict_entry(comparison, axis, "above_18khz_db", analyze.MEAN_POSITION)
            self.assertIsNone(entry["verdict"])
            self.assertEqual(entry["why"], "both lie within 3 dB of their rooms' floors at every point, neither with a "
                                           "level of its own")
            self.assertEqual(comparison["headlines"][axis]["above_18khz"],
                             "Above 18 kHz: not compared, as both lie within 3 dB of their rooms' floors at every point, "
                             "neither with a level of its own.")
        self.assertIn("A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly "
                      "the room's", section_of(report_of(self.out), f"## `{self.same.id}`"))

    def test_each_side_held_to_its_own_floor(self):
        # The same propeller, its room 30 dB louder in the silence after: its own floor rises past its
        # slowest points, the base's stays. Those points are at this experiment's floor, never the
        # base's, and the verdict, the same at every other point, leaves them out and says so.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "louder_room"), a_later_propeller(
            quiet_setup(sweeps=2, tones_db=TONES_DB), "p11r", 3, room_change_db={"bottom": 30.0}, base=self.base.id))
        analysis = analyze.analyze([made.folder, self.base.folder])
        comparison = [outcome for experiment, outcome in analysis.experiments if experiment.id == made.id][0]["comparison"]
        notes = [(row["target_rpm"], row["note"]) for row in comparison["rows"]
                 if (row["axis"], row["quantity"], row["position"]) == ("rpm", "a_weighted_db", "bottom")]
        self.assertEqual(notes, [(3000.0, analyze.EXPERIMENT_AT_FLOOR), (3500.0, analyze.EXPERIMENT_AT_FLOOR)]
                         + [(float(target), "") for target in range(4000, 7001, 500)])
        verdict = analyze.verdict_of(comparison, "rpm", "a_weighted_db", "bottom")
        self.assertEqual((verdict["points"], verdict["floor_points"], verdict["sign"], verdict["x_low"] > 3900),
                         (7, 2, "same", True))
        self.assertEqual(analyze.level_verdict_words(verdict),
                         "the same at every point; 2 points within 3 dB of a room's floor left out")
        self.assertIn("the same on the microphones' mean at every point, 2 points within 3 dB of a room's floor left "
                      "out", comparison["headlines"]["rpm"]["words"])

    def test_the_margin_and_the_bounds(self):
        # 3 dB above the floor exactly is a level; a hair less, the floor's.
        rows = [{"value": 63.0, "base_value": 43.0, "note": ""}, {"value": 63.0, "base_value": 42.999, "note": ""},
                {"value": 42.5, "base_value": 60.0, "note": ""}, {"value": 41.0, "base_value": 41.0, "note": ""},
                {"value": 63.0, "base_value": None, "note": "no_base"}]
        notes = analyze.mark_floors(rows, own_floor=40.0, base_floor=40.0)
        self.assertEqual(notes, ["", analyze.BASE_AT_FLOOR, analyze.EXPERIMENT_AT_FLOOR, analyze.BOTH_AT_FLOOR])
        self.assertEqual(rows[-1]["note"], "no_base")
        self.assertEqual(analyze.mark_floors([dict(rows[0])], None, None), [""])
        # Each delta beyond its scatter, 0.5 dB, so that a sign is judged.
        entries = [(3000.0, 2.0, 0.5), (4000.0, 3.0, 0.5), (5000.0, -1.0, 0.5)]
        # Points above both floors judge alone, the others counted.
        verdict, why = analyze.floor_verdict(entries, ["", "", analyze.BASE_AT_FLOOR], 2)
        self.assertEqual((verdict["points"], verdict["sign"], verdict["floor_points"], verdict["bound"], why),
                         (2, "above", 1, None, None))
        self.assertEqual(analyze.level_verdict_words(verdict), "louder; 1 point within 3 dB of a room's floor left out")
        # Every point at the base's floor: louder by at least, only when every delta is above 0.
        verdict, why = analyze.floor_verdict(entries[:2], [analyze.BASE_AT_FLOOR] * 2, 2)
        self.assertEqual((verdict["sign"], verdict["bound"]), ("above", "lower"))
        self.assertEqual(analyze.loudness_words(verdict), "at least 2.5 dB(A) louder on the microphones' mean (from +2.0 "
                                                          "to +3.0), as the base lies within 3 dB of its room's floor")
        verdict, why = analyze.floor_verdict(entries, [analyze.BASE_AT_FLOOR] * 3, 2)
        self.assertIsNone(verdict)
        self.assertIn("the base lies within 3 dB of its room's floor at every point", why)
        # Every point at this experiment's floor: quieter by at least, only when every delta is below 0.
        verdict, why = analyze.floor_verdict([(3000.0, -2.0, 0.5)], [analyze.EXPERIMENT_AT_FLOOR], 2)
        self.assertEqual((verdict["sign"], verdict["bound"]), ("below", "upper"))
        self.assertEqual(analyze.above_hearing_words(verdict), "Above 18 kHz: quieter by at least 2.0 dB (from -2.0 to "
                                                               "-2.0), as this experiment lies within 3 dB of its room's "
                                                               "floor.")
        # Both, or a mix: nothing.
        verdict, why = analyze.floor_verdict(entries[:2], [analyze.BASE_AT_FLOOR, analyze.EXPERIMENT_AT_FLOOR], 2)
        self.assertIsNone(verdict)
        self.assertIn("one side or both", why)
        self.assertEqual(analyze.floor_verdict([], [], 2), (None, None))

    def test_the_report_marks_each_bound(self):
        # The A-weighted mean itself at a floor, one microphone so that it is that microphone's: a base
        # whose room was 38 dB louder in the silence after, against a propeller 12 dB louder, "≥" in
        # each point's cell and "at least" in the experiments table's headline; the mirror, this
        # experiment's room the louder and it 12 dB quieter, "≤" and "at most"; both rooms louder,
        # "both at floor" and no headline.
        folder = os.path.join(self.folder, "marks")
        normal = fake_experiment.make_experiment(folder, quiet_setup())
        loud = fake_experiment.make_experiment(folder, a_later_propeller(quiet_setup(), "b38", 1,
                                                                         room_change_db={"bottom": 38.0}))
        louder = fake_experiment.make_experiment(folder, a_later_propeller(quiet_setup(), "p20a", 2, sound_db=12.0,
                                                                           base=loud.id))
        quieter = fake_experiment.make_experiment(folder, a_later_propeller(
            quiet_setup(), "p21b", 3, sound_db=-12.0, room_change_db={"bottom": 38.0}, base=normal.id))
        both = fake_experiment.make_experiment(folder, a_later_propeller(quiet_setup(), "p22c", 4,
                                                                         room_change_db={"bottom": 38.0}, base=loud.id))
        out = os.path.join(self.folder, "marks_report")
        status, _ = run_main([made.folder for made in (normal, loud, louder, quieter, both)] + ["--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        report = report_of(out)
        header, _, rows = table_after(report, "## Experiments")
        short = {row[0]: row[header.index("At equal thrust")] for row in rows}
        for made, words in ((louder, "at least +12.0 dB(A), 0.00 % W"), (quieter, "at most -12.0 dB(A), 0.00 % W"),
                            (both, "—")):
            self.assertEqual(short[f"[`{made.id}`](#{analyze.heading_anchor(made.id)})"], words, made.id)
        # Each of the nine points at each of the three axes: its mark before its delta.
        for made, mark, other in ((louder, r"≥ [0-9.]+", "≤"), (quieter, r"≤ -[0-9.]+", "≥"),
                                  (both, r"both at floor", "≥")):
            section = section_of(report, f"## `{made.id}`")
            self.assertEqual(len(re.findall(r"\| " + mark + r" (?=\|)", section)), 27, made.id)
            self.assertNotRegex(section, r"\| " + other + r" ", made.id)

    def test_the_floor_the_silences_energy_mean(self):
        rows = [SimpleNamespace(kind="silence", start_us=0, end_us=1, has_window=lambda: True, acoustics={"top": 50.0}),
                SimpleNamespace(kind="silence_after", start_us=2, end_us=3, has_window=lambda: True,
                                acoustics={"top": 40.0})]
        experiment = SimpleNamespace(rows=rows)
        self.assertAlmostEqual(analyze.level_floor(experiment, lambda row: row.acoustics["top"]),
                               10.0 * math.log10((1e5 + 1e4) / 2.0), places=12)
        self.assertEqual(analyze.level_floor(SimpleNamespace(rows=rows[:1]), lambda row: row.acoustics["top"]), 50.0)
        self.assertIsNone(analyze.level_floor(SimpleNamespace(rows=[]), lambda row: 1.0))


class FakeCommandLine(Temporary):
    """**The fake's command line** (fake_experiment.py, `main`): an experiment's folder that
    exists already is refused before anything is written."""

    def test_a_folder_that_exists_is_refused_before_anything_is_written(self):
        # The README's command run again into the same folder: argparse's status 2, the folder
        # named, every file as the first run left it. Then the experiment alone written first and
        # the baseline asked for after: refused too, and the baseline's folder never made.
        def files_in(place):
            found = []
            for walked, _, names in os.walk(place):
                for name in names:
                    status = os.stat(os.path.join(walked, name))
                    found.append((os.path.relpath(os.path.join(walked, name), place), status.st_size,
                                  status.st_mtime_ns))
            return sorted(found)

        def refused(arguments):
            said = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(said):
                with self.assertRaises(SystemExit) as leaving:
                    fake_experiment.main(arguments)
            self.assertEqual(leaving.exception.code, 2)
            return said.getvalue()

        place = os.path.join(self.folder, "twice")
        arguments = [place, "--microphones", "bottom", "--with-base", "--pack", os.path.join(place, "pack.zip")]
        with redirect_stdout(io.StringIO()):
            self.assertEqual(fake_experiment.main(arguments), 0)
        before = files_in(place)
        said = refused(arguments)
        self.assertIn(f"{os.path.join(place, '2026-12-06_1420_base01')} already exists", said)
        self.assertEqual(files_in(place), before)

        alone = os.path.join(self.folder, "alone")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(fake_experiment.main([alone, "--microphones", "bottom"]), 0)
        said = refused([alone, "--microphones", "bottom", "--with-base"])
        self.assertIn(f"{os.path.join(alone, '2026-12-06_1510_p08a')} already exists", said)
        self.assertEqual(os.listdir(alone), ["2026-12-06_1510_p08a"])


class FakeTones(Temporary):
    """**The fake's tones** (fake_experiment.py, `Setup.tones_db`): off by default; every other
    sine as it was without them; and the analyzer's A-weighted level still the fake's own."""

    def test_off_by_default(self):
        self.assertEqual(fake_experiment.Setup().tones_db, {})

    def test_a_dry_run_turns_nothing_and_carries_none(self):
        plain = fake_experiment.make_experiment(os.path.join(self.folder, "dry_plain"), quiet_setup(dry_run=True))
        toned = fake_experiment.make_experiment(os.path.join(self.folder, "dry_toned"),
                                                quiet_setup(dry_run=True, tones_db=TONES_DB))
        for name in plain.files:
            # A name in the experiment, `/` between its parts, joined as a path on this computer.
            with open(fake_experiment.on_disk(plain.folder, name), "rb") as first, \
                    open(fake_experiment.on_disk(toned.folder, name), "rb") as second:
                self.assertEqual(first.read(), second.read(), name)

    def test_every_other_sine_as_without_them_and_the_levels_still_known(self):
        plain = fake_experiment.make_experiment(os.path.join(self.folder, "plain"), quiet_setup())
        toned = fake_experiment.make_experiment(os.path.join(self.folder, "toned"), quiet_setup(tones_db=TONES_DB))
        for name in plain.files:
            if not name.startswith("audio/"):
                continue
            first = analyze.read_wav(analyze.read_file(fake_experiment.on_disk(plain.folder, name))).counts(0)
            second = analyze.read_wav(analyze.read_file(fake_experiment.on_disk(toned.folder, name))).counts(0)
            if "silence" in name:
                # The silences are still: no tone, and the same sound.
                numpy.testing.assert_array_equal(first, second)
                continue
            # A dwell's recording less the plain one's is the tones alone, to the rounding of each.
            window = [window for window in toned.windows if name.startswith(
                f"audio/sweep{window.sweep}_{window.leg}_{window.index or 0:02d}")][0]
            frames = len(first)
            tones = numpy.zeros(frames)
            times = numpy.arange(frames) / 48_000
            for tone, level in TONES_DB.items():
                order = fake_experiment.TONE_ORDERS[tone]
                frequency = round(window.target_rpm / 60.0 * order * window_seconds(window)) / window_seconds(window)
                amplitude = math.sqrt(2.0 * 10.0 ** ((level - analyze.NOMINAL_DB) / 10.0))
                tones += amplitude * numpy.cos(2.0 * math.pi * frequency * times + order)
            self.assertLessEqual(float(numpy.max(numpy.abs(second - first - tones))), 1.0 + 1e-6, name)
        # The analyzer's A-weighted levels are still the fake's own, within the check's 0.01 dB.
        experiment, outcome = analyze.analyze([toned.folder]).experiments[0]
        self.assertEqual(outcome["verdict"], "passed")
        for row in experiment.rows:
            if row.records():
                expected = toned.levels[(row.label, "bottom")] - toned.setup.offsets_db["bottom"]
                self.assertAlmostEqual(row.recomputed["sound_bottom_dba"], expected, delta=0.01, msg=row.label)


def window_seconds(window):
    """A fake window's length in seconds."""
    return (window.end_us - window.start_us) / 1e6


def windows_open(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None, closefd=True,
                 opener=None):
    """**open() with Windows' defaults, on any system**: a text file opened without an encoding is
    in the ANSI code page, cp1252, and one written without a newline has CR LF for each LF, as
    Python's open() has them there."""
    if "b" not in mode:
        if encoding is None:
            encoding = "cp1252"
        if newline is None and ("w" in mode or "a" in mode or "x" in mode):
            newline = "\r\n"
    return builtins.open(file, mode, buffering, encoding, errors, newline, closefd, opener)


def run_tool(script, arguments, environment=None, flags=(), cwd=None):
    """**One of this folder's programs run on its own**, by the Python running the tests, with
    Python's `flags` before the script, in the folder `cwd` or this process's own: (exit status, what
    it printed, what it said on standard error), as bytes, each into a file of its own, as a shell's
    `>` and `2>` put them. -B, so that no compiled module is left in tools/."""
    with tempfile.TemporaryFile() as printed, tempfile.TemporaryFile() as said:
        status = subprocess.call([sys.executable, "-B", *flags, os.path.join(TOOLS, script), *arguments],
                                 stdout=printed, stderr=said, env=environment, cwd=cwd)
        printed.seek(0)
        said.seek(0)
        return status, printed.read(), said.read()


#: **Python's own check of the encodings**: a warning at every text file opened without one, which on
#: Windows would be its code page's, made an error. matplotlib's font cache alone is let through:
#: matplotlib's own file, which it opens without an encoding, 3.10 and 3.11 among its releases.
ENCODING_CHECK = ("-X", "warn_default_encoding", "-W", "error::EncodingWarning",
                  "-W", "ignore::EncodingWarning:matplotlib.font_manager")

#: **Every `/` the two programs join by hand**, as (the program, the function, the expression):
#: each a name inside an experiment or a pack, or a link inside report.md, never a path on disk.
#: Such a name keeps its `/`, as index.csv and the ZIP format have it; fake_experiment's `on_disk`
#: and the analyzer's Folder split it into parts for os.path.join. A link from report.md to a
#: chart, `charts/<name>`, is a URL's path, whose `/` is the same on every system; the chart's own
#: path on disk is os.path.join's.
SLASHES_JOINED_BY_HAND = {
    ("analyze.py", "add", 'f"{CHARTS_FOLDER}/{name}"'),
    ("analyze.py", "expected_audio_name", 'f"vibration/{stem}.wav"'),
    ("analyze.py", "expected_audio_name", 'f"audio/{stem}_{position}.wav"'),
    ("analyze.py", "scan_pack", 'folder + "/"'),
    ("fake_experiment.py", "make_experiment", 'f"audio/{stem}_{position}.wav"'),
    ("fake_experiment.py", "make_experiment", 'f"vibration/{stem}.wav"'),
    ("fake_experiment.py", "write_pack", 'f"{identifier}/{inside}"'),
    ("fake_experiment.py", "write_pack", 'f"{identifier}/config.json"'),
}


def joins_a_slash(node):
    """**Whether a node of Python's syntax tree joins a `/` by hand**: a `+` beside a string that
    begins or ends with `/`; a `%` format whose string has a `/` beside a placeholder; an f-string
    whose literal part begins or ends with `/` beside a value; or `join` or `format` called on a
    string with a `/` between its parts."""
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        for side in (node.left, node.right):
            if isinstance(side, ast.Constant) and isinstance(side.value, str):
                if side.value.startswith("/") or side.value.endswith("/"):
                    return True
        return False
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mod):
        # printf-style formatting, "%s/%s" % (folder, name): a `/` after a placeholder's letter,
        # `%s/` or `%(name)s/`, or before its `%`.
        if isinstance(node.left, ast.Constant) and isinstance(node.left.value, str):
            return re.search(r"%[^%/]*[a-z]/|/%", node.left.value) is not None
        return False
    if isinstance(node, ast.JoinedStr):
        # An f-string's parts: ast.Constant for its literal text, ast.FormattedValue for each {value}.
        parts = node.values
        for index, part in enumerate(parts):
            if not (isinstance(part, ast.Constant) and isinstance(part.value, str)):
                continue
            value_before = index > 0 and isinstance(parts[index - 1], ast.FormattedValue)
            value_after = index + 1 < len(parts) and isinstance(parts[index + 1], ast.FormattedValue)
            if value_before and part.value.startswith("/"):
                return True
            if value_after and part.value.endswith("/"):
                return True
        return False
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
        owner = node.func.value
        if isinstance(owner, ast.Constant) and isinstance(owner.value, str):
            if node.func.attr == "join" and owner.value.strip() == "/":
                return True
            if node.func.attr == "format" and ("}/" in owner.value or "/{" in owner.value):
                return True
    return False


def slashes_joined_by_hand(path):
    """**Each place a program's source joins a `/` by hand** (`joins_a_slash`), as a set of (the
    function it is in, the expression's own text), read with Python's parser, the ast module."""
    with open(path, encoding="utf-8") as file:
        source = file.read()
    found = set()
    # Each node with the function around it, the tree walked from its root by a list of the
    # nodes still to see rather than by a call for each.
    pending = [(ast.parse(source), "<module>")]
    while pending:
        node, function = pending.pop()
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            function = node.name
        if joins_a_slash(node):
            found.add((function, ast.get_source_segment(source, node)))
        for child in ast.iter_child_nodes(node):
            pending.append((child, function))
    return found


class AnySystem(Temporary):
    """**The analyzer and the fake as they run on Windows, macOS and Linux**: every text file the
    same bytes with Windows' defaults for open(); their printing never failing on another code
    page, into a file; no text file opened in the system's own encoding; the output folder refused
    by another case of its name, as on Windows, or by another name of the same file, as on macOS;
    no two names they write differing only in case; no `/` joined by hand into a path on disk; and
    matplotlib's Agg backend, whatever the system asks for."""

    def test_the_same_bytes_with_windows_defaults(self):
        # The same experiments, pack and analysis made twice in one place, the second time with
        # open() taking Windows' defaults in both programs: every file the same, byte for byte. The
        # experiment's name is Cyrillic, which cp1252 has no letter for, in its folder's name, its
        # files and the analyzer's tables.
        place = os.path.join(self.folder, "same_bytes")

        def written(open_function):
            with mock.patch.object(fake_experiment, "open", open_function, create=True), \
                    mock.patch.object(analyze, "open", open_function, create=True):
                setup = quiet_setup(name="проба")
                base = fake_experiment.make_experiment(place, fake_experiment.baseline_setup(setup))
                made = fake_experiment.make_experiment(place, dataclasses.replace(setup, base=base.id))
                pack = fake_experiment.write_pack(os.path.join(place, "pack.zip"), [base.folder, made.folder])
                analysis = analyze.analyze([pack])
                # The moment of the analysis, the one thing two runs differ in.
                analysis.made = "2026-12-16T12:00:00+00:00"
                analyze.write_outputs(analysis, os.path.join(place, "analysis"))
            files = {}
            for walked, _, names in os.walk(place):
                for name in names:
                    with open(os.path.join(walked, name), "rb") as file:
                        files[os.path.relpath(os.path.join(walked, name), place)] = file.read()
            shutil.rmtree(place)
            return files

        here = written(builtins.open)
        on_windows = written(windows_open)
        self.assertEqual(sorted(on_windows), sorted(here))
        for name, data in here.items():
            self.assertTrue(on_windows[name] == data, name)
        tables = here[os.path.join("analysis", "experiments.csv")]
        self.assertIn("проба".encode("utf-8"), tables)
        # The text files written with `newline="\n"`: analysis.json, report.md and every SVG chart.
        charts = [name for name in here if name.startswith(os.path.join("analysis", "charts", ""))]
        self.assertTrue(charts and all(name.endswith(".svg") for name in charts), charts)
        for name in [os.path.join("analysis", name) for name in ("analysis.json", "report.md", "report.html")] + charts:
            self.assertNotIn(b"\r\n", here[name], name)
            self.assertIn(b"\n", here[name], name)

    def test_printing_on_another_code_page(self):
        # Both programs as on Windows with their output in a file: PYTHONIOENCODING cp1252, a code
        # page with no Cyrillic letter, and standard output a file. The fake names its experiment
        # in Cyrillic; config.json then holds a description written on a computer, in UTF-8 with a
        # "Δ"; both programs finish, and what they printed is UTF-8.
        place = os.path.join(self.folder, "code_page")
        pack = os.path.join(place, "pack.zip")
        environment = dict(os.environ, PYTHONIOENCODING="cp1252")
        status, printed, said = run_tool("fake_experiment.py", [place, "--name", "проба", "--microphones", "bottom",
                                                                "--with-base"], environment)
        self.assertEqual(status, 0, said.decode("utf-8", errors="replace"))
        self.assertIn("2026-12-06_1510_проба: ".encode("utf-8"), printed)
        folder = os.path.join(place, "2026-12-06_1510_проба")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["description"] = "Δ thrust against the base, проба"
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file, indent=2, ensure_ascii=False)
        fake_experiment.write_pack(pack, [os.path.join(place, "2026-12-06_1420_base01"), folder])
        out = os.path.join(place, "analysis")
        status, printed, said = run_tool("analyze.py", [pack, "--out", out], environment)
        self.assertEqual(status, 0, said.decode("utf-8", errors="replace"))
        self.assertIn("2026-12-06_1510_проба: the board's numbers trusted".encode("utf-8"), printed)
        self.assertEqual(said, b"")
        self.assertIn("Δ thrust against the base, проба", report_of(out))
        # Standard error too: an input named in Cyrillic and missing, which the analyzer says
        # there, in UTF-8, where cp1252 would have written `\u043d` and the like for each letter.
        missing = os.path.join(place, "нет.zip")
        status, _, said = run_tool("analyze.py", [missing, "--out", os.path.join(place, "none")], environment)
        self.assertEqual(status, analyze.EXIT_NOTHING)
        self.assertIn(f"{missing}: not found".encode("utf-8"), said)

    def test_printing_replaces_what_utf8_cannot_carry(self):
        # Each program's standard output and standard error as text files on cp1252, reconfigured:
        # "Δ" in UTF-8 on both, and a lone surrogate -- what an undecodable byte of a file's name
        # becomes -- written `?`, where a strict encoder would stop the program.
        for module in (analyze, fake_experiment):
            printed = io.TextIOWrapper(io.BytesIO(), encoding="cp1252", newline="\n")
            said = io.TextIOWrapper(io.BytesIO(), encoding="cp1252", newline="\n")
            with mock.patch.object(sys, "stdout", printed), mock.patch.object(sys, "stderr", said):
                module.print_in_utf8()
                print("\udcff Δ")
                print("\udcff Δ", file=sys.stderr)
            for name, stream in (("standard output", printed), ("standard error", said)):
                stream.flush()
                self.assertEqual(stream.buffer.getvalue(), b"? \xce\x94\n", (module.__name__, name))

    def test_no_text_file_in_the_systems_own_encoding(self):
        # ENCODING_CHECK over the fake's every kind of file -- a baseline, a reset and its retry,
        # the vibration's files, a pack -- and the analyzer's every output, from the pack: nothing
        # said on standard error, where the warning, made an error, would stop the program.
        place = os.path.join(self.folder, "encodings")
        pack = os.path.join(place, "pack.zip")
        status, _, said = run_tool("fake_experiment.py", [place, "--microphones", "bottom", "--vibration", "--with-base",
                                                          "--reset-after", "4", "--pack", pack],
                                   flags=ENCODING_CHECK)
        self.assertEqual((status, said.decode("utf-8", errors="replace")), (0, ""))
        status, _, said = run_tool("analyze.py", [pack, "--out", os.path.join(place, "analysis")], flags=ENCODING_CHECK)
        self.assertEqual((status, said.decode("utf-8", errors="replace")), (0, ""))
        # And its charts as PNG.
        status, _, said = run_tool("analyze.py", [pack, "--out", os.path.join(place, "png"), "--png"],
                                   flags=ENCODING_CHECK)
        self.assertEqual((status, said.decode("utf-8", errors="replace")), (0, ""))

    def test_the_output_refused_by_another_case_of_its_name(self):
        # os.path.normcase folding case, as Windows' does: the output folder named in another case
        # is the input, lies inside it or holds it, as there it would be.
        holder = os.path.join(self.folder, "Case")
        card = os.path.join(holder, "Card")
        os.makedirs(card)
        same = os.path.join(self.folder, "case", "card")
        inside = os.path.join(self.folder, "CASE", "CARD", "analysis")
        holding = os.path.join(self.folder, "case")
        with mock.patch("os.path.normcase", lambda path: path.lower()):
            self.assertEqual(analyze.output_refusal(same, [card]), f"the output folder {same} is the input {card}")
            self.assertEqual(analyze.output_refusal(inside, [card]),
                             f"the output folder {inside} lies inside the input {card}")
            self.assertEqual(analyze.output_refusal(holding, [card]),
                             f"the output folder {holding} holds the input {card}")
            self.assertIsNone(analyze.output_refusal(os.path.join(self.folder, "case_report"), [card]))

    def test_the_output_refused_by_another_name_of_the_same_file(self):
        # Two names of one file, a hard link, as macOS's names in two cases are of one folder: the
        # names differ, and the file system says they are one.
        folder = os.path.join(self.folder, "linked")
        os.makedirs(folder)
        recording = os.path.join(folder, "tone.wav")
        fake_experiment.write_audio(recording, tone(1000.0, 42_042.6))
        alias = os.path.join(folder, "alias.wav")
        try:
            os.link(recording, alias)
        except OSError as error:
            self.skipTest(f"no hard link on this file system: {error}")
        self.assertTrue(analyze.same_place(recording, alias))
        self.assertEqual(analyze.output_refusal(alias, [recording]), f"the output folder {alias} is the input {recording}")

    def test_a_pack_zipped_with_backslashes(self):
        # PowerShell 5.1's Compress-Archive on Windows writes `\` between a member's folders, which
        # Python's zipfile turns into `/` as it reads them on Windows alone: the same pack, its
        # members so named, holds the same experiments on every system, each checked and trusted,
        # its base found by index.json, and no recording loose.
        place = os.path.join(self.folder, "backslashes")
        setup = quiet_setup()
        base = fake_experiment.make_experiment(place, fake_experiment.baseline_setup(setup))
        made = fake_experiment.make_experiment(place, dataclasses.replace(setup, base=base.id))
        pack = fake_experiment.write_pack(os.path.join(place, "pack.zip"), [base.folder, made.folder])
        windows_pack = os.path.join(place, "windows_pack.zip")
        with zipfile.ZipFile(pack) as source, zipfile.ZipFile(windows_pack, "w") as target:
            for information in source.infolist():
                renamed = zipfile.ZipInfo(information.filename, information.date_time)
                # Named after the ZipInfo is made, which on Windows would turn `\` back into `/`.
                renamed.filename = information.filename.replace("/", "\\")
                target.writestr(renamed, source.read(information))
        with zipfile.ZipFile(windows_pack) as archive:
            # `orig_filename` is the name as the pack holds it, before zipfile's own change.
            self.assertIn(f"{made.id}\\points.csv", [information.orig_filename for information in archive.infolist()])
        inputs = analyze.find_inputs([windows_pack])
        try:
            self.assertEqual(sorted(files.leaf for files in inputs.experiments), sorted([base.id, made.id]))
            self.assertEqual((inputs.recordings, inputs.problems), ([], []))
            self.assertEqual(inputs.pack_bases, {made.id: base.id})
        finally:
            inputs.close()
        status, printed = run_main([windows_pack, "--out", os.path.join(place, "analysis")])
        self.assertEqual(status, analyze.EXIT_PASSED, printed)
        self.assertIn(f"{made.id}: the board's numbers trusted", printed)
        self.assertIn(f"{base.id}: the board's numbers trusted", printed)

    def test_files_a_computer_adds_are_not_read(self):
        # A folder copied to a Mac and shown in its Finder gains .DS_Store, and on a FAT card a
        # `._<name>` beside a file; Windows' Explorer adds Thumbs.db and desktop.ini; a ZIP that
        # macOS makes holds its `._<name>` files under __MACOSX/. In an experiment's folder none
        # counts in results.json's card_bytes or is held to index.csv, and beside a loose recording
        # none is one: the folder, the recording and the pack all check as without them.
        place = os.path.join(self.folder, "computers")
        card = os.path.join(place, "card")
        made = fake_experiment.make_experiment(card, quiet_setup())
        experiment = analyze.analyze([made.folder]).experiments[0][0]
        write_results(made.folder, analyze.expected_results(experiment))
        # macOS's AppleDouble header, its magic and version, padded to the 4,096 bytes it writes.
        apple_double = struct.pack(">II", 0x00051607, 0x00020000).ljust(4096, b"\0")
        recording = [name for name in made.files if name.startswith("audio/")][0]
        folder, _, leaf = recording.rpartition("/")
        added = {".DS_Store": b"\0\0\0\1Bud1".ljust(6148, b"\0"), "Thumbs.db": b"\xd0\xcf\x11\xe0".ljust(512, b"\0"),
                 "desktop.ini": b"[.ShellClassInfo]\r\n", "._points.csv": apple_double,
                 f"{folder}/._{leaf}": apple_double, f"{folder}/.DS_Store": b"\0\0\0\1Bud1".ljust(6148, b"\0")}
        for name, data in added.items():
            with open(fake_experiment.on_disk(made.folder, name), "wb") as file:
                file.write(data)
        manual = os.path.join(place, "manual")
        os.makedirs(manual)
        fake_experiment.write_audio(os.path.join(manual, "31_bottom.wav"), tone(1000.0, 42_042.6))
        for name in ("._31_bottom.wav", ".DS_Store"):
            with open(os.path.join(manual, name), "wb") as file:
                file.write(apple_double)
        # The pack as macOS's Archive Utility makes one of the card's folders: each file, and each
        # file's attributes under __MACOSX/.
        pack = os.path.join(place, "mac.zip")
        with zipfile.ZipFile(pack, "w") as archive:
            for top in (made.folder, manual):
                for walked, _, names in os.walk(top):
                    for name in sorted(names):
                        path = os.path.join(walked, name)
                        inside = os.path.relpath(path, os.path.dirname(top)).replace(os.sep, "/")
                        archive.write(path, inside)
                        archive.writestr(f"__MACOSX/{os.path.dirname(inside)}/._{name}", apple_double)
        for inputs_given in ([made.folder, manual], [pack]):
            inputs = analyze.find_inputs(inputs_given)
            try:
                self.assertEqual([recording.name for recording in inputs.recordings], ["31_bottom.wav"])
                self.assertEqual(inputs.problems, [])
            finally:
                inputs.close()
            status, printed = run_main([*inputs_given, "--out", os.path.join(place, "analysis")])
            self.assertEqual(status, analyze.EXIT_PASSED, printed)
            self.assertIn(f"{made.id}: the board's numbers trusted", printed)
            self.assertIn("  results.json: agrees with the analyzer's reference", printed)

    def test_an_output_that_cannot_be_written(self):
        # A file of the output folder that cannot be opened for writing, as on Windows a CSV file a
        # spreadsheet holds open: said on standard error, exit status 1, never a traceback. A
        # folder where deltas.csv would be stands in for it on every system.
        place = os.path.join(self.folder, "held")
        made = fake_experiment.make_experiment(place, quiet_setup())
        out = os.path.join(place, "analysis")
        os.makedirs(os.path.join(out, "deltas.csv"))
        said = io.StringIO()
        with redirect_stdout(io.StringIO()), redirect_stderr(said):
            status = analyze.main([made.folder, "--out", out])
        self.assertEqual(status, analyze.EXIT_FAILED)
        self.assertIn(f"{out}: not all written", said.getvalue())
        self.assertIn("deltas.csv", said.getvalue())

    def test_a_folder_name_utf8_cannot_carry(self):
        # Linux takes any bytes for a name, and Python reads a byte that is not UTF-8 as a lone
        # surrogate; Windows takes the lone surrogate itself. The tables and the report write it
        # `?`, analysis.json escapes it, and the analyzer finishes. macOS refuses such a name: the
        # test is skipped there, saying so.
        place = os.path.join(self.folder, "undecodable")
        card = os.path.join(place, "card_\udcff")
        try:
            os.makedirs(card)
        except (OSError, UnicodeError) as error:
            self.skipTest(f"this file system takes no name that is not UTF-8: {error}")
        if os.listdir(place) != [os.path.basename(card)]:
            # macOS's older HFS+ keeps such a byte as `%FF`, a name UTF-8 carries.
            self.skipTest(f"this file system changed the name, to {os.listdir(place)}")
        fake_experiment.make_experiment(card, quiet_setup())
        out = os.path.join(place, "analysis")
        status, printed = run_main([card, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED, printed)
        for name in ("experiments.csv", "report.md"):
            with open(os.path.join(out, name), encoding="utf-8") as file:
                self.assertIn("card_?", file.read(), name)
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            self.assertIn("card_\\udcff", file.read())

    def test_no_two_names_differ_only_in_case(self):
        # On Windows and macOS two names differing only in case are one file: each folder's names,
        # a pack's members and the analyzer's outputs are told apart from one another in case too.
        place = os.path.join(self.folder, "names")
        setup = quiet_setup(vibration=True)
        base = fake_experiment.make_experiment(place, fake_experiment.baseline_setup(setup))
        made = fake_experiment.make_reset_experiment(place, dataclasses.replace(setup, base=base.id), 4, 30_000_000)
        pack = fake_experiment.write_pack(os.path.join(place, "pack.zip"), [base.folder, made.folder])
        out = os.path.join(place, "analysis")
        written, charts = analyze.write_outputs(analyze.analyze([pack]), out)
        with zipfile.ZipFile(pack) as archive:
            members = archive.namelist()
        self.assertTrue(charts)
        for names in (base.files, made.files, members, written, charts, os.listdir(out),
                      os.listdir(os.path.join(out, analyze.CHARTS_FOLDER)), os.listdir(place)):
            folded = {}
            for name in names:
                folded.setdefault(name.casefold(), []).append(name)
            clashes = [group for group in folded.values() if len(group) > 1]
            self.assertEqual(clashes, [])

    def test_no_slashed_name_handed_to_os_path_join(self):
        # A name in an experiment or a pack has `/` between its parts, which is not Windows'
        # separator: each part goes to os.path.join on its own, so that no part after the first
        # holds a `/`. Every join of the two programs is watched while the fake makes a retried
        # experiment with its vibration's files and a pack, and the analyzer reads both and writes.
        joined_by_hand = []
        join = os.path.join

        def watched(first, *rest):
            # Only the programs' own joins: os.walk, shutil and the others join their own parts.
            caller = sys._getframe(1).f_globals.get("__name__")
            if caller in ("analyze", "fake_experiment"):
                for part in rest:
                    if "/" in os.fspath(part):
                        joined_by_hand.append((caller, part))
            return join(first, *rest)

        place = os.path.join(self.folder, "joins")
        with mock.patch("os.path.join", watched):
            made = fake_experiment.make_reset_experiment(place, quiet_setup(vibration=True), 4, 30_000_000)
            pack = fake_experiment.write_pack(os.path.join(place, "pack.zip"), [made.folder])
            analyze.write_outputs(analyze.analyze([made.folder, pack]), os.path.join(place, "analysis"))
        self.assertEqual(joined_by_hand, [])

    def test_no_slash_joined_by_hand(self):
        # A path joined by hand, `folder + "/" + name` or f"{folder}/{name}", reaches os.path.join
        # no more than open() does, so the two programs' source is read instead: every `/` joined
        # by hand is one of SLASHES_JOINED_BY_HAND, each a name inside an experiment or a pack.
        found = set()
        for program in ("analyze.py", "fake_experiment.py", os.path.join("analyzer", "report_html.py"),
                        os.path.join("analyzer", "bringup.py")):
            for function, expression in slashes_joined_by_hand(os.path.join(TOOLS, program)):
                found.add((program, function, expression))
        self.assertEqual(found, SLASHES_JOINED_BY_HAND,
                         "a `/` joined by hand: os.path.join for a path on disk; a name inside an experiment or a "
                         "pack keeps its `/` and goes into SLASHES_JOINED_BY_HAND")

    def test_matplotlib_draws_with_agg_whatever_the_system_asks(self):
        # A computer may ask matplotlib for another backend, and on a Mac matplotlib's own choice
        # is macOS's window: the analyzer still draws with Agg, chosen before pyplot is imported.
        # The backend asked for here is the SVG one, which matplotlib keeps; an interactive one it
        # would leave by itself on a computer without a screen, where these tests may run.
        environment = dict(os.environ, MPLBACKEND="svg")
        program = "import sys; sys.path.insert(0, sys.argv[1]); import analyze, matplotlib; print(matplotlib.get_backend())"
        completed = subprocess.run([sys.executable, "-B", "-c", program, TOOLS], env=environment, capture_output=True,
                                   encoding="utf-8", errors="replace")
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertEqual(completed.stdout.strip().lower(), "agg")



# --- bring-up's loose recordings (tools/analyzer/bringup.py; doc/bringup.md) -----------------------------

#: The microphones' rate, and the vibration sensor's in the tap test's and the checks' files.
BENCH_RATE_HZ = 48_000
BENCH_VIBRATION_HZ = 1_880


def amplitude_for(level_db):
    """**A sine's amplitude in counts for its level in dB SPL** at the nominal sensitivity: a mean
    square of A² ÷ 2."""
    return math.sqrt(2.0) * 10.0 ** ((level_db - analyze.NOMINAL_DB) / 20.0)


def noise_for(level_db, count, seed):
    """**White noise of a level in dB SPL**, unweighted, at the nominal sensitivity, as counts."""
    generator = numpy.random.default_rng(seed)
    return generator.normal(0.0, 10.0 ** ((level_db - analyze.NOMINAL_DB) / 20.0), count)


def sines(seconds, *tones):
    """**A sum of sines**, each (Hz, dB SPL), `seconds` long at 48 kHz, as counts."""
    times = numpy.arange(int(seconds * BENCH_RATE_HZ)) / BENCH_RATE_HZ
    total = numpy.zeros(len(times))
    for frequency_hz, level_db in tones:
        total += amplitude_for(level_db) * numpy.sin(2.0 * math.pi * frequency_hz * times)
    return total


def write_microphone(folder, name, samples):
    """A microphone's file in the board's format, its samples rounded to whole counts."""
    fake_experiment.write_audio(os.path.join(folder, name), numpy.round(samples).astype(numpy.int64))


def write_vibration_axes(folder, name, x, y, z, counter=None, rate_hz=BENCH_VIBRATION_HZ):
    """A vibration file in the board's format, each axis in counts (2,048 a g), the counter stepping
    by one unless given."""
    axes = [numpy.round(values).astype(numpy.int64) for values in (x, y, z)]
    if counter is None:
        counter = numpy.arange(len(axes[0]))
    fake_experiment.write_vibration(os.path.join(folder, name), axes, counter, rate_hz)


def pulse_train(seconds, frequency_hz, height, noise_db, seed):
    """**Short pulses at `frequency_hz`**, each one sample of `height` counts at the nearest sample, in
    white noise: every harmonic of the rate at the same level, as a beacon's comb."""
    samples = noise_for(noise_db, int(seconds * BENCH_RATE_HZ), seed)
    period = BENCH_RATE_HZ / frequency_hz
    for number in range(int(seconds * frequency_hz) + 1):
        index = int(round(number * period))
        if index < len(samples):
            samples[index] += height
    return samples


def ring(seconds, rate_hz, frequency_hz, zeta, taps, height):
    """**A mode's ring-down after each tap**: a decaying sine of natural frequency `frequency_hz` and
    damping ratio `zeta`, `height` counts at its start, from each tap's moment on."""
    times = numpy.arange(int(seconds * rate_hz)) / rate_hz
    omega = 2.0 * math.pi * frequency_hz
    sigma = zeta * omega
    damped = omega * math.sqrt(1.0 - zeta ** 2)
    total = numpy.zeros(len(times))
    for moment in taps:
        after = times >= moment
        total[after] += height * numpy.exp(-sigma * (times[after] - moment)) * numpy.sin(damped * (times[after] - moment))
    return total


def pink_noise(seconds, lowest_hz, highest_hz, level_db, seed):
    """**Pink noise between two frequencies**, its power falling 3 dB an octave, nothing outside, its
    unweighted level `level_db`: white noise shaped in the frequency domain."""
    count = int(seconds * BENCH_RATE_HZ)
    generator = numpy.random.default_rng(seed)
    spectrum = numpy.fft.rfft(generator.normal(0.0, 1.0, count))
    frequencies = numpy.fft.rfftfreq(count, 1.0 / BENCH_RATE_HZ)
    shape = numpy.zeros(len(frequencies))
    inside = (frequencies >= lowest_hz) & (frequencies <= highest_hz)
    shape[inside] = 1.0 / numpy.sqrt(frequencies[inside])
    samples = numpy.fft.irfft(spectrum * shape, n=count)
    return samples / numpy.std(samples) * 10.0 ** ((level_db - analyze.NOMINAL_DB) / 20.0)


#: **The swap test's modules and field**: each module's sensitivity, the top's 0 dB, and the field at
#: each place, the top's 2 dB louder; the offsets to find are the plane's 1.5 dB and the bottom's
#: −0.8 dB, the field's difference 2.0 dB both times.
SWAP_SENSITIVITY_DB = {"top": 0.0, "plane": 1.5, "bottom": -0.8}
SWAP_FIELD_DB = {"top": 2.0, "plane": 0.0, "bottom": 0.0}


def write_swap_test(folder, ids=(36, 37, 38, 39, 40), seconds=4.0, sensitivity=None, weak_db=None):
    """**A swap test's five records**: the silence, the microphones' own noise alone, each file its
    own; then the same pink noise, 200 Hz to 5 kHz, at each place through the module there, before and
    after the top's module trades places with the plane's, then with the bottom's. The bands from 100
    to 160 Hz and from 6.3 to 10 kHz hold only the microphones' own noise, which no sensitivity
    scales: so the swap test must leave them out. `sensitivity` each module's, the top's 0 dB, by
    default [`SWAP_SENSITIVITY_DB`]'s; `weak_db`, pink noise from 7 to 11 kHz too at that level, which
    stands 13 to 18 dB above the silence in the 8 and 10 kHz bands, short of the 20 dB asked."""
    if sensitivity is None:
        sensitivity = SWAP_SENSITIVITY_DB
    pink = pink_noise(seconds, 200.0, 5_000.0, 75.0, seed=5)
    if weak_db is not None:
        pink = pink + pink_noise(seconds, 7_000.0, 11_000.0, weak_db, seed=6)
    modules = {ids[1]: {"top": "top", "plane": "plane", "bottom": "bottom"},
               ids[2]: {"top": "plane", "plane": "top", "bottom": "bottom"},
               ids[3]: {"top": "top", "plane": "plane", "bottom": "bottom"},
               ids[4]: {"top": "bottom", "plane": "plane", "bottom": "top"}}
    seed = 100
    for position in analyze.POSITIONS:
        seed += 1
        write_microphone(folder, f"{ids[0]}_{position}.wav", noise_for(30.0, len(pink), seed))
    for record, at in modules.items():
        for place, module in at.items():
            seed += 1
            gain = 10.0 ** ((sensitivity[module] + SWAP_FIELD_DB[place]) / 20.0)
            write_microphone(folder, f"{record}_{place}.wav", gain * pink + noise_for(30.0, len(pink), seed))


def write_pole_count(folder, rpms=(8_400, 11_200, 14_000), ids=(21, 22, 23), seconds=10.0):
    """**The pole count's three records**: the blade-passing tone of two blades and seven pole pairs,
    2 × E ÷ (60 × 7) Hz at 76 dB, the motor's electrical tone E ÷ 60 Hz at 62 dB, in noise, for each
    electrical RPM E; and the mains' 120 Hz at 80 dB, the loudest line, which does not move with the
    throttle, as the stand's own first files hold one."""
    for number, (record, rpm) in enumerate(zip(ids, rpms)):
        samples = sines(seconds, (2.0 * rpm / (60.0 * 7.0), 76.0), (rpm / 60.0, 62.0), (120.0, 80.0))
        samples += noise_for(40.0, len(samples), 200 + number)
        write_microphone(folder, f"{record}_bottom.wav", samples)


#: **The tap test's modes**: the vertical one in z at 180 Hz with a damping ratio of 0.02, an
#: answer known by hand; the rocking ones in y and x at 420 and 610 Hz.
TAP_MODES = {41: ("z", 180.0, 0.02), 42: ("y", 420.0, 0.03), 43: ("x", 610.0, 0.03)}
TAP_MOMENTS = (0.5, 1.5, 2.5, 3.5)


def write_tap_test(folder, seconds=5.0):
    """**The tap test's three records**: each a vibration file at 1,880 Hz, its own axis ringing after
    four taps a second apart, the others still, z at +1 g; and the motor's top's record a bottom
    microphone's file ringing too, beginning as the stand's microphones do, from an offset of 0.29 of
    full scale falling 20 dB in 0.2 s, then returning slowly, whose tail would be a tap of its own."""
    count = int(seconds * BENCH_VIBRATION_HZ)
    for number, (record, (axis, frequency_hz, zeta)) in enumerate(sorted(TAP_MODES.items())):
        generator = numpy.random.default_rng(300 + number)
        axes = {name: generator.normal(0.0, 3.0, count) for name in ("x", "y", "z")}
        axes["z"] = axes["z"] + 2048.0
        axes[axis] = axes[axis] + ring(seconds, BENCH_VIBRATION_HZ, frequency_hz, zeta, TAP_MOMENTS, 1500.0)
        write_vibration_axes(folder, f"{record}_vibration.wav", axes["x"], axes["y"], axes["z"])
    sound = ring(seconds, BENCH_RATE_HZ, 180.0, 0.02, TAP_MOMENTS, amplitude_for(80.0))
    times = numpy.arange(len(sound)) / BENCH_RATE_HZ
    # The offset's fast fall, then its slow return, 0.02 of full scale falling over 0.7 s.
    offset = 2.0 ** 23 * (0.29 * numpy.exp(-times / 0.087) + 0.02 * numpy.exp(-times / 0.7))
    write_microphone(folder, "41_bottom.wav", sound + offset + noise_for(55.0, len(sound), 310))


def write_vibration_checks(folder):
    """**Two still stand's vibration files**: record 51 as bring-up expects it, 3.4 mg in x and y and
    4.4 mg in z, +1 g on z; record 52 with a sample lost from its counter and z at 1.3 g."""
    count = 2 * BENCH_VIBRATION_HZ
    generator = numpy.random.default_rng(400)
    x, y, z = (generator.normal(0.0, deviation, count) for deviation in (7.0, 7.0, 9.0))
    write_vibration_axes(folder, "51_vibration.wav", x, y, z + 2048.0)
    counter = numpy.arange(count)
    counter[count // 2:] += 1
    write_vibration_axes(folder, "52_vibration.wav", x, y, z + 1.3 * 2048.0, counter=counter)


def write_display_test(folder, seconds=10.0):
    """**The display's two records**, 34 its jumpers off and 35 on: the same room, a 1 kHz tone at 50 dB
    and a line of the room's own at 75 Hz, 45 dB, in noise; 35 with the panel's frame rate's line,
    70 Hz at 60 dB, added."""
    room = sines(seconds, (1_000.0, 50.0), (75.0, 45.0)) + noise_for(40.0, int(seconds * BENCH_RATE_HZ), 500)
    write_microphone(folder, "34_bottom.wav", room)
    write_microphone(folder, "35_bottom.wav", room + sines(seconds, (70.0, 60.0)))


def write_room_test(folder, levels=(45.0, 46.0, 47.0), record=33, seconds=4.0):
    """**Record 33**: at each microphone a 1 kHz tone, which the A-weighting passes at 0 dB, at its
    level, in quiet noise."""
    for number, (position, level) in enumerate(zip(analyze.POSITIONS, levels)):
        samples = sines(seconds, (1_000.0, level)) + noise_for(10.0, int(seconds * BENCH_RATE_HZ), 600 + number)
        write_microphone(folder, f"{record}_{position}.wav", samples)


def write_tones(folder, name, seconds, tones, noise_db=40.0, seed=900):
    """**A microphone's file of tones in noise**: each (Hz, dB SPL), white noise at `noise_db`."""
    samples = sines(seconds, *tones) + noise_for(noise_db, int(seconds * BENCH_RATE_HZ), seed)
    write_microphone(folder, name, samples)


def write_pole_lines(folder, lines_of, rpms=(8_400, 11_200, 14_000), ids=(21, 22, 23), seconds=4.0):
    """**A pole count's records**, each a bottom microphone's file of the lines `lines_of(rpm)` gives,
    each (Hz, dB SPL), in noise at 40 dB."""
    for number, (record, rpm) in enumerate(zip(ids, rpms)):
        write_tones(folder, f"{record}_bottom.wav", seconds, lines_of(rpm), seed=800 + number)


def write_tap_file(folder, record, axis, modes, taps=TAP_MOMENTS, seconds=5.0, seed=320, clip=None, bounce_s=None):
    """**A tap test's vibration file**: its own axis ringing after each tap with each of `modes`, (Hz,
    damping ratio, height in counts), the others still, z at +1 g, 3 counts of noise; `clip`, a
    sample of the first tap at that many counts, as the file holds full scale; `bounce_s`, each tap
    hitting again that long after it at half its strength, as a pencil bounces."""
    count = int(seconds * BENCH_VIBRATION_HZ)
    generator = numpy.random.default_rng(seed)
    axes = {name: generator.normal(0.0, 3.0, count) for name in ("x", "y", "z")}
    axes["z"] = axes["z"] + 2048.0
    for frequency_hz, zeta, height in modes:
        axes[axis] = axes[axis] + ring(seconds, BENCH_VIBRATION_HZ, frequency_hz, zeta, taps, height)
        if bounce_s is not None:
            bounces = [moment + bounce_s for moment in taps]
            axes[axis] = axes[axis] + ring(seconds, BENCH_VIBRATION_HZ, frequency_hz, zeta, bounces, height / 2.0)
    if clip is not None:
        axes[axis][int(taps[0] * BENCH_VIBRATION_HZ) + 2] = clip
    write_vibration_axes(folder, f"{record}_vibration.wav", axes["x"], axes["y"], axes["z"])


def rows_of(analysis, check, record=None, where=None):
    """**bringup.csv's rows of a check**, of a record and a position or axis when given."""
    found = []
    for entry in analysis.bringup["rows"]:
        if entry["check"] != check:
            continue
        if record is not None and str(record) not in entry["record_ids"].split(";"):
            continue
        if where is not None and entry["position_or_axis"] != where:
            continue
        found.append(entry)
    return found


class BringUp(Temporary):
    """**Bring-up's checks on loose recordings** (doc/bringup.md), each on synthetic files in the
    board's own format whose answer is known: the beacons' comb, the display's lines, the pole count,
    the swap test, the tap test, the vibration files, record 33, two recordings overlaid, each file's
    peaks, a loose file's bands as a window's, and a microphone's start left out."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.bench = os.path.join(cls.folder, "manual")
        os.makedirs(cls.bench)
        write_pole_count(cls.bench)
        write_swap_test(cls.bench)
        write_tap_test(cls.bench)
        write_vibration_checks(cls.bench)
        write_display_test(cls.bench)
        write_room_test(cls.bench)
        cls.settings = analyze.bringup.Settings(electrical_rpm={21: 8_400.0, 22: 11_200.0, 23: 14_000.0},
                                                moving_mass_g=20.0, listen={"top": 45.5, "plane": 46.0,
                                                                            "bottom": 46.0})
        cls.analysis = analyze.analyze([cls.bench], settings=cls.settings)

    def record(self, name):
        for record in self.analysis.recordings:
            if record["name"] == name:
                return record
        raise KeyError(name)

    def test_record_ids_from_the_names(self):
        record_of = analyze.bringup.record_of
        self.assertEqual(record_of("31_top.wav"), (31, "top"))
        self.assertEqual(record_of("31_VIBRATION.WAV"), (31, "vibration"))
        self.assertEqual(record_of("65535_plane.wav"), (65535, "plane"))
        for name in ("good.wav", "0_top.wav", "65536_top.wav", "31_side.wav", "31_top.wav.bak", "x31_top.wav"):
            self.assertEqual(record_of(name), (None, None), name)
        self.assertEqual(self.record("21_bottom.wav")["record_id"], 21)

    def test_the_comb_of_the_beacons(self):
        # Pulses every 102.4 ms in noise: a line at every multiple of 9.765625 Hz, each read between
        # the bins, so that all of them, not every third one on a bin, fall within ±0.3 Hz.
        found = analyze.bringup.sound_file(pulse_train(10.0, 1.0 / 0.1024, 200_000.0, 34.0, 1), BENCH_RATE_HZ,
                                           analyze.NOMINAL_DB)
        self.assertTrue(found["comb"]["comb"])
        self.assertGreaterEqual(len(found["comb"]["lines"]), 190)
        self.assertGreaterEqual(found["comb"]["run"], 190)
        # White noise: no comb.
        noise = analyze.bringup.sound_file(noise_for(60.0, 10 * BENCH_RATE_HZ, 2), BENCH_RATE_HZ, analyze.NOMINAL_DB)
        self.assertFalse(noise["comb"]["comb"])
        self.assertEqual(noise["comb"]["lines"], [])
        # Pulses every 100 ms: lines 10 Hz apart, the first within 0.3 Hz of the beacons' (0.23 Hz off),
        # three more in a row by coincidence about 1,250 Hz, 125 of one and 128 of the other, never five;
        # within 2 Hz, the first eight would be, in a row.
        near = analyze.bringup.sound_file(pulse_train(10.0, 10.0, 200_000.0, 34.0, 3), BENCH_RATE_HZ,
                                          analyze.NOMINAL_DB)
        self.assertFalse(near["comb"]["comb"])
        self.assertLessEqual(near["comb"]["run"], 3)
        self.assertEqual(near["comb"]["lines"][0][0], 1)

    def test_the_display_s_lines(self):
        # A 70 Hz sine is the panel's frame rate's line; the record with the jumpers on has it, the one
        # with them off does not. The room's own line at 75 Hz is in both, and so not the display's.
        found = self.record("35_bottom.wav")["fine"]["display"]
        self.assertEqual(len(found), 2)
        self.assertAlmostEqual(found[0][0], 70.0, delta=0.05)
        self.assertAlmostEqual(found[1][0], 75.0, delta=0.05)
        (room,) = self.record("34_bottom.wav")["fine"]["display"]
        self.assertAlmostEqual(room[0], 75.0, delta=0.05)
        (on,) = rows_of(self.analysis, "display_lines", 35)
        self.assertEqual((on["verdict"], on["measured"]), (analyze.bringup.NOT_AS_EXPECTED, 1))
        self.assertIn("70.0 Hz", on["note"])
        self.assertNotIn("75.0 Hz", on["note"])
        (off,) = rows_of(self.analysis, "display_lines", 34)
        self.assertEqual((off["verdict"], off["measured"]), (analyze.bringup.NOT_JUDGED, 1))

    def test_the_pole_count(self):
        found = self.analysis.bringup["pole_count"]
        self.assertTrue(found["agree"])
        self.assertEqual(found["whole"], 7)
        for entry in found["records"]:
            self.assertAlmostEqual(entry["pole_pairs"], 7.0, delta=0.01)
            self.assertTrue(entry["scales"])
        (verdict,) = rows_of(self.analysis, "pole_count")
        self.assertEqual((verdict["verdict"], verdict["to_set"]), (analyze.bringup.AS_EXPECTED, "set pole_pairs=7"))
        # One electrical RPM typed 5 % high: its line does not scale with the others', and the
        # disagreement is named, nothing to set.
        settings = dataclasses.replace(self.settings, electrical_rpm={21: 8_400.0, 22: 11_200.0, 23: 14_700.0})
        groups, _ = analyze.bringup.grouped(self.analysis.recordings)
        wrong = analyze.bringup.pole_count(groups, settings)
        self.assertFalse(wrong["agree"])
        by_id = {entry["record_id"]: entry for entry in wrong["records"]}
        self.assertFalse(by_id[23]["scales"])
        self.assertAlmostEqual(by_id[23]["pole_pairs"], 7.35, delta=0.01)
        self.assertAlmostEqual(by_id[21]["pole_pairs"], 7.0, delta=0.01)
        rows = analyze.bringup.pole_count_rows(wrong, settings)
        summary = [entry for entry in rows if entry["check"] == "pole_count"]
        self.assertEqual(summary[0]["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertEqual(summary[0]["to_set"], "")
        self.assertIn("disagree", summary[0]["note"])
        record_23 = [entry for entry in rows if entry["record_ids"] == "23"][0]
        self.assertIn("does not scale", record_23["note"])
        # One record alone: its strongest line, here the mains' 120 Hz, which only its standing still as
        # the throttle moves tells from the blades', so nothing to set.
        settings = dataclasses.replace(self.settings, electrical_rpm={22: 11_200.0})
        alone = analyze.bringup.pole_count(groups, settings)
        self.assertAlmostEqual(alone["records"][0]["frequency_hz"], 120.0, delta=0.05)
        self.assertAlmostEqual(alone["records"][0]["pole_pairs"], 2 * 11_200.0 / (60.0 * 120.0), delta=0.01)
        self.assertFalse(alone["agree"])
        summary = [entry for entry in analyze.bringup.pole_count_rows(alone, settings) if entry["check"] == "pole_count"]
        self.assertEqual((summary[0]["verdict"], summary[0]["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("one record", summary[0]["note"])

    def test_the_swap_test(self):
        (test,) = self.analysis.bringup["swap_tests"]
        pairs = {pair["other"]: pair for pair in test["pairs"]}
        self.assertAlmostEqual(pairs["plane"]["module_db"], 1.5, delta=0.05)
        self.assertAlmostEqual(pairs["bottom"]["module_db"], -0.8, delta=0.05)
        self.assertAlmostEqual(pairs["plane"]["field_db"], 2.0, delta=0.1)
        self.assertAlmostEqual(pairs["bottom"]["field_db"], 2.0, delta=0.1)
        # The bands that hold only the microphones' own noise are left out: 100, 125 and 160 Hz, and
        # 6.3, 8 and 10 kHz.
        nominal = [analyze.THIRD_OCTAVE_NOMINAL[band] for band in pairs["plane"]["bands"]]
        self.assertEqual(nominal, ["200", "250", "315", "400", "500", "630", "800", "1000", "1250", "1600", "2000",
                                   "2500", "3150", "4000", "5000"])
        self.assertEqual(len(pairs["plane"]["per_band"]), 21)
        # Fifteen bands of the 21 bring-up asks for: louder noise, said in its own row.
        (bands,) = rows_of(self.analysis, "swap_bands", where="plane")
        self.assertEqual((bands["measured"], bands["verdict"]), (15, analyze.bringup.NOT_AS_EXPECTED))
        self.assertIn("louder pink noise", bands["note"])
        # Bands 13 to 18 dB above the silence are left out too: 20 dB is asked.
        weak = os.path.join(self.folder, "swap_weak")
        os.makedirs(weak)
        write_swap_test(weak, weak_db=37.5)
        (test,) = analyze.analyze([weak]).bringup["swap_tests"]
        for pair in test["pairs"]:
            self.assertEqual([analyze.THIRD_OCTAVE_NOMINAL[band] for band in pair["bands"]], nominal)
        commands = [entry["to_set"] for entry in rows_of(self.analysis, "swap_offset")]
        self.assertIn("config set name=calibration.microphone_offsets_db.plane text=1.5", commands)
        self.assertIn("config set name=calibration.microphone_offsets_db.bottom text=-0.8", commands)
        self.assertIn("config set name=calibration.microphone_offsets_db.top text=0", commands)
        for entry in rows_of(self.analysis, "swap_offset"):
            self.assertEqual(entry["verdict"], analyze.bringup.AS_EXPECTED)

    def test_a_swap_test_repeated(self):
        repeat = os.path.join(self.folder, "repeat")
        os.makedirs(repeat)
        write_swap_test(repeat)
        write_swap_test(repeat, ids=(136, 137, 138, 139, 140))
        settings = analyze.bringup.Settings(swap_tests=[(36, 37, 38, 39, 40), (136, 137, 138, 139, 140)])
        analysis = analyze.analyze([repeat], settings=settings)
        rows = rows_of(analysis, "swap_repeat")
        self.assertEqual(len(rows), 2)
        for entry in rows:
            self.assertEqual(entry["verdict"], analyze.bringup.AS_EXPECTED)
            self.assertLess(entry["measured"], 0.05)
        # One command a microphone, on the repeat's row, the tests' mean; none on each test's own.
        commands = [entry["to_set"] for entry in analysis.bringup["rows"] if entry["to_set"]]
        self.assertEqual(commands, ["config set name=calibration.microphone_offsets_db.plane text=1.5",
                                    "config set name=calibration.microphone_offsets_db.bottom text=-0.8",
                                    "config set name=calibration.microphone_offsets_db.top text=0"])
        # A repeat 0.8 dB from the first: not as expected, nothing to set for the plane; the bottom's
        # repeats agree, and its mean is set.
        apart = os.path.join(self.folder, "repeat_apart")
        os.makedirs(apart)
        write_swap_test(apart)
        write_swap_test(apart, ids=(136, 137, 138, 139, 140), sensitivity={"top": 0.0, "plane": 2.3, "bottom": -0.6})
        analysis = analyze.analyze([apart], settings=settings)
        plane = rows_of(analysis, "swap_repeat", where="plane")[0]
        self.assertAlmostEqual(plane["measured"], 0.8, delta=0.05)
        self.assertEqual((plane["verdict"], plane["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("repeat the swap test", plane["note"])
        bottom = rows_of(analysis, "swap_repeat", where="bottom")[0]
        self.assertEqual((bottom["verdict"], bottom["to_set"]),
                         (analyze.bringup.AS_EXPECTED, "config set name=calibration.microphone_offsets_db.bottom text=-0.7"))
        self.assertFalse(any("offsets_db.plane" in entry["to_set"] for entry in analysis.bringup["rows"]))

    def test_an_offset_beyond_three_db_is_not_set(self):
        # The plane's module 4 dB more sensitive than the top's: a faulty module or a blocked port, not
        # a calibration; nothing to set for it, while the bottom's offset is set.
        faulty = os.path.join(self.folder, "faulty")
        os.makedirs(faulty)
        write_swap_test(faulty, sensitivity={"top": 0.0, "plane": 4.0, "bottom": -0.8})
        analysis = analyze.analyze([faulty])
        (plane,) = rows_of(analysis, "swap_offset", where="plane")
        self.assertAlmostEqual(plane["measured"], 4.0, delta=0.05)
        self.assertEqual((plane["verdict"], plane["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("replace the module or clear its port", plane["note"])
        commands = [entry["to_set"] for entry in analysis.bringup["rows"] if entry["to_set"]]
        self.assertEqual(commands, ["config set name=calibration.microphone_offsets_db.bottom text=-0.8",
                                    "config set name=calibration.microphone_offsets_db.top text=0"])
        # Both places 4 dB off the same way: the top's module, the reference, is the suspect.
        top = os.path.join(self.folder, "faulty_top")
        os.makedirs(top)
        write_swap_test(top, sensitivity={"top": -4.0, "plane": 0.0, "bottom": 0.0})
        analysis = analyze.analyze([top])
        self.assertIn("the top's module", rows_of(analysis, "swap_offset", where="bottom")[0]["note"])
        self.assertEqual([entry["to_set"] for entry in analysis.bringup["rows"] if entry["to_set"]], [])

    def test_the_tap_test(self):
        found = self.analysis.bringup["tap_test"]
        vertical = found["records"][0]
        self.assertEqual((vertical["record_id"], vertical["axis"], vertical["taps"]), (41, "z", 4))
        self.assertAlmostEqual(vertical["mode_hz"], 180.0, delta=1.0)
        self.assertAlmostEqual(vertical["zeta"], 0.020, delta=0.002)
        # The vibration file's spectra after the taps in mg, as analysis.json's modes say: in counts,
        # 2,048 a g, the same taps' levels would stand 20 lg(2.048) dB higher.
        record = self.record("41_vibration.wav")
        counts = fake_experiment_samples_of(self.bench, "41_vibration.wav")[:, 2]
        in_counts = analyze.bringup.tap_spectrum(counts, BENCH_VIBRATION_HZ, record["tap"]["taps"])
        in_mg = record["tap"]["channels"]["z"]["spectrum"]
        self.assertAlmostEqual(float(numpy.max(in_counts["levels_db"])) - float(numpy.max(in_mg["levels_db"])),
                               20.0 * math.log10(2.048), delta=1e-6)
        # k = (20 g + 1.4 g) × (2π × 180 Hz)² = 27,370 N/m, and exactly so of the mode found.
        self.assertAlmostEqual(found["stiffness_n_per_m"], 0.0214 * (2.0 * math.pi * 180.0) ** 2, delta=273.7)
        self.assertAlmostEqual(found["stiffness_n_per_m"], 0.0214 * (2.0 * math.pi * vertical["mode_hz"]) ** 2,
                               delta=1e-6)
        self.assertAlmostEqual(found["deflection_um_per_g"], 9.80665e-3 / found["stiffness_n_per_m"] * 1e6, delta=1e-9)
        for entry, (record, (axis, frequency_hz, zeta)) in zip(found["records"], sorted(TAP_MODES.items())):
            self.assertEqual((entry["record_id"], entry["axis"], entry["taps"]), (record, axis, 4))
            self.assertAlmostEqual(entry["mode_hz"], frequency_hz, delta=1.0)
            self.assertAlmostEqual(entry["zeta"], zeta, delta=0.003)
        # In the sound too, the offset's fall and its tail, below 10 Hz, taken for no tap: as on the
        # stand's own files, nothing above 10 Hz stands out at the start, and nothing is left out.
        sound = found["records"][0]["sound"]["bottom"]
        self.assertEqual(sound["taps"], 4)
        record = self.record("41_bottom.wav")
        numpy.testing.assert_allclose(numpy.asarray(record["tap"]["tap_seconds"]) + record["start_left_out_s"],
                                      TAP_MOMENTS, atol=0.002)
        self.assertAlmostEqual(sound["modes"][0][0], 180.0, delta=1.0)
        self.assertLess(self.record("41_bottom.wav")["start_left_out_s"], TAP_MOMENTS[0])
        (modes,) = rows_of(self.analysis, "stand_modes")
        self.assertEqual(modes["to_set"], "config set name=stand.modes_hz text=" + modes["measured"])
        self.assertEqual([round(float(mode)) for mode in modes["measured"].split(",")], [180, 420, 610])
        for entry in rows_of(self.analysis, "tap_mode"):
            self.assertEqual(entry["verdict"], analyze.bringup.AS_EXPECTED)

    def test_the_vibration_files(self):
        verdicts = {(entry["record_ids"], entry["check"], entry["position_or_axis"]): entry["verdict"]
                    for entry in self.analysis.bringup["rows"] if entry["check"].startswith("vibration")}
        expected = analyze.bringup.AS_EXPECTED
        for check, where in (("vibration_gaps", "counter"), ("vibration_rate", "header"), ("vibration_mean", "x"),
                             ("vibration_mean", "y"), ("vibration_mean", "z"), ("vibration_rms", "x"),
                             ("vibration_rms", "y"), ("vibration_rms", "z"), ("vibration_rms_most_in_z", "z")):
            self.assertEqual(verdicts[("51", check, where)], expected, (check, where))
        # A sample lost, and z at 1.3 g.
        self.assertEqual(verdicts[("52", "vibration_gaps", "counter")], analyze.bringup.NOT_AS_EXPECTED)
        self.assertEqual(verdicts[("52", "vibration_mean", "z")], analyze.bringup.NOT_AS_EXPECTED)
        self.assertEqual(verdicts[("52", "vibration_mean", "x")], expected)
        # The files' axes are the stand's as written: z at +1 g reads +1 g, never turned again.
        self.assertAlmostEqual(self.record("51_vibration.wav")["vibration_z_mean_g"], 1.0, delta=0.01)
        # The tap test's stand moves by design: its RMS is not judged.
        self.assertEqual(verdicts[("41", "vibration_rms", "x, y, z")], analyze.bringup.NOT_JUDGED)

    def test_record_33(self):
        rows = {entry["position_or_axis"]: entry for entry in rows_of(self.analysis, "room_level", 33)}
        for position, level in zip(analyze.POSITIONS, (45.0, 46.0, 47.0)):
            self.assertAlmostEqual(rows[position]["measured"], level, delta=0.05)
            self.assertEqual(rows[position]["verdict"], analyze.bringup.AS_EXPECTED)
        # Each within 3 dB of listen's level, the room's: top 45.5, plane 46, bottom 46.
        listened = {entry["position_or_axis"]: entry for entry in rows_of(self.analysis, "room_listen", 33)}
        for position, difference in zip(analyze.POSITIONS, (-0.5, 0.0, 1.0)):
            self.assertAlmostEqual(listened[position]["measured"], difference, delta=0.05)
            self.assertEqual(listened[position]["verdict"], analyze.bringup.AS_EXPECTED)
        (spread,) = rows_of(self.analysis, "room_spread", 33)
        self.assertAlmostEqual(spread["measured"], 1.0, delta=0.05)
        self.assertEqual(spread["verdict"], analyze.bringup.AS_EXPECTED)
        self.assertEqual(spread["position_or_axis"], "top, plane, bottom")
        # One microphone 9 dB high: 9 dB from listen's level, and the three apart by 6 dB from their
        # mean; a spread of 4 dB is apart too, as 3 dB is the most.
        loud = os.path.join(self.folder, "loud")
        os.makedirs(loud)
        write_room_test(loud, levels=(45.0, 46.0, 55.0))
        analysis = analyze.analyze([loud], settings=self.settings)
        listened = {entry["position_or_axis"]: entry for entry in rows_of(analysis, "room_listen", 33)}
        self.assertEqual(listened["bottom"]["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("the board's own A-weighted levels", listened["bottom"]["note"])
        self.assertEqual(listened["top"]["verdict"], analyze.bringup.AS_EXPECTED)
        (spread,) = rows_of(analysis, "room_spread", 33)
        self.assertEqual(spread["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("a faulty module", spread["note"])
        # Listen's level 12 dB above the file's, as a board whose own levels are wrong gives it: no longer
        # as bring-up expects, though the file's level lies below listen's.
        settings = dataclasses.replace(self.settings, listen={"top": 57.0})
        analysis = analyze.analyze([loud], settings=settings)
        (top,) = rows_of(analysis, "room_listen", 33, "top")
        self.assertAlmostEqual(top["measured"], -12.0, delta=0.05)
        self.assertEqual(top["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        # A room at 30 dB(A), below the microphones' own 33 dB(A): the conversion; and a spread of 4 dB.
        quiet = os.path.join(self.folder, "quiet")
        os.makedirs(quiet)
        write_room_test(quiet, levels=(30.0, 38.0, 38.0))
        analysis = analyze.analyze([quiet])
        (top,) = rows_of(analysis, "room_level", 33, "top")
        self.assertEqual(top["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("the conversion", top["note"])
        self.assertEqual(rows_of(analysis, "room_listen"), [])
        (spread,) = rows_of(analysis, "room_spread", 33)
        self.assertAlmostEqual(spread["measured"], 5.33, delta=0.1)
        apart = os.path.join(self.folder, "apart")
        os.makedirs(apart)
        write_room_test(apart, levels=(41.0, 41.0, 47.0))
        (spread,) = rows_of(analyze.analyze([apart]), "room_spread", 33)
        self.assertAlmostEqual(spread["measured"], 4.0, delta=0.1)
        self.assertEqual(spread["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        # Differences that round to nothing are 0, never -0.00.
        self.assertEqual(analyze.bringup.signed_words(-0.001), "0.00")
        self.assertEqual(analyze.bringup.offset_value(-0.04), "0.0")

    def test_the_peaks_and_the_display_s_overlay(self):
        # Record 35's strongest peak, the 70 Hz line, read between the bins; then the 1 kHz tone.
        peaks = self.record("35_bottom.wav")["fine"]["peaks"]
        self.assertAlmostEqual(peaks[0]["frequency_hz"], 70.0, delta=0.05)
        self.assertAlmostEqual(peaks[0]["level_db"], 60.0, delta=0.2)
        self.assertAlmostEqual(peaks[1]["frequency_hz"], 1_000.0, delta=0.05)
        self.assertGreater(peaks[0]["above_floor_db"], 6.0)
        # 34 with 35 overlaid without being asked: the largest difference in the 63 Hz band, which
        # holds 70 Hz.
        (overlay,) = [found for found in self.analysis.bringup["overlays"] if found["records"] == (34, 35)]
        (bottom,) = overlay["positions"]
        self.assertEqual(bottom["largest"][0], "63")
        self.assertGreater(bottom["largest"][1], 10.0)
        (entry,) = rows_of(self.analysis, "overlay", 35)
        self.assertEqual(entry["position_or_axis"], "bottom")

    def test_a_loose_file_s_bands_are_a_window_s(self):
        # An experiment's own recording given as a loose file: the same bands and level above 18 kHz
        # as its window's, the offset put back, as the window's are less it.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "experiment"), quiet_setup())
        experiment_analysis = analyze.analyze([made.folder])
        (experiment, _), = experiment_analysis.experiments
        row = [row for row in experiment.rows if row.kind == "dwell"][1]
        entry = row.acoustics["bottom"]
        loose = os.path.join(self.folder, "loose_copy")
        os.makedirs(loose)
        shutil.copyfile(os.path.join(made.folder, *entry["file"].split("/")), os.path.join(loose, "77_bottom.wav"))
        analysis = analyze.analyze([loose])
        (record,) = analysis.recordings
        self.assertEqual(record["start_left_out_s"], 0.0)
        offset = experiment.offsets_db["bottom"]
        numpy.testing.assert_array_equal(numpy.asarray(record["z_bands_db"]), numpy.asarray(entry["z_bands_db"]) + offset)
        numpy.testing.assert_array_equal(numpy.asarray(record["a_bands_db"]), numpy.asarray(entry["a_bands_db"]) + offset)
        self.assertEqual(record["above_18khz_db"], entry["above_18khz_db"] + offset)
        # In bands.csv, a row of kind `loose`, its experiment empty, its record id and file last.
        out = os.path.join(self.folder, "loose_copy_analysis")
        analyze.write_outputs(analysis, out)
        with open(os.path.join(out, "bands.csv"), newline="", encoding="utf-8") as file:
            (written,) = list(csv.DictReader(file))
        self.assertEqual((written["experiment"], written["kind"], written["position"], written["record_id"]),
                         ("", "loose", "bottom", "77"))
        self.assertEqual(float(written["z_1000"]), record["z_bands_db"][analyze.THIRD_OCTAVE_NOMINAL.index("1000")])

    def test_a_microphone_s_start_is_left_out(self):
        # A start whose sound above 10 Hz is unsettled: an offset of 0.29 of full scale falling 20 dB in
        # 0.2 s, as the stand's files begin, and a swing, here broadband, 30 dB above the room at first,
        # falling 35 dB in 0.2 s; then the room, 50 dB SPL of noise, a 1 kHz tone at 55 dB and, as the
        # stand's room has, 60 dB of pink noise from 20 to 80 Hz.
        seconds = 4.0
        count = int(seconds * BENCH_RATE_HZ)
        times = numpy.arange(count) / BENCH_RATE_HZ
        room = noise_for(50.0, count, 700) + sines(seconds, (1_000.0, 55.0)) + pink_noise(seconds, 20.0, 80.0, 60.0, 702)
        start = 0.29 * 2.0 ** 23 * numpy.exp(-times / 0.087)
        swing = noise_for(85.0, count, 701) * numpy.exp(-times / 0.05)
        place = os.path.join(self.folder, "start")
        os.makedirs(place)
        write_microphone(place, "61_top.wav", start + swing + room)
        write_microphone(place, "62_top.wav", room)
        # The offset alone, as on the stand's six files: below 10 Hz, its swing never above the room's
        # there, and nothing left out.
        write_microphone(place, "63_top.wav", 0.29 * 2.0 ** 23 * numpy.exp(-(times + 0.5) / 0.087)
                         + 0.02 * 2.0 ** 23 * numpy.exp(-times / 0.7) + room)
        analysis = analyze.analyze([place])
        settling, steady, offset = (self.record_in(analysis, name) for name in ("61_top.wav", "62_top.wav",
                                                                                 "63_top.wav"))
        # The swing falls 8.7 dB a block: the third lies within 6 dB of the room above 10 Hz, 61 dB, and
        # the start is the first two, 0.1 s.
        self.assertAlmostEqual(settling["start_left_out_s"], 0.1, delta=0.026)
        self.assertEqual(steady["start_left_out_s"], 0.0)
        self.assertEqual(offset["start_left_out_s"], 0.0)
        # A block that happens to be quiet amid the settling, as the offset swings through it, does not
        # end the start: two settled blocks in a row do. A slower swing, 2.9 dB a block, quiet in its
        # third block.
        slow = noise_for(85.0, count, 703) * numpy.exp(-times / 0.15)
        settled = analyze.bringup.unsettled_start(start + slow + room, BENCH_RATE_HZ)
        slow[BENCH_RATE_HZ // 10:3 * BENCH_RATE_HZ // 20] = 0.0
        quiet_one = analyze.bringup.unsettled_start(start + slow + room, BENCH_RATE_HZ)
        self.assertGreater(settled / BENCH_RATE_HZ, 0.25)
        self.assertAlmostEqual(quiet_one / BENCH_RATE_HZ, settled / BENCH_RATE_HZ, delta=0.051)
        # The rest is the room: its A-weighted level and its bands within a few tenths of the steady
        # file's, where the whole file's A-weighted level would be the swing's; its unweighted level and
        # peak, above 10 Hz, the room's, where the whole file's are the offset's, tens of dB above.
        whole = analyze.sound_levels(fake_experiment_samples(place, "61_top.wav"))
        for record in (settling, offset):
            self.assertAlmostEqual(record["a_weighted_db"], steady["a_weighted_db"], delta=0.3)
            self.assertAlmostEqual(record["unweighted_db"], steady["unweighted_db"], delta=0.5)
        self.assertGreater(whole["a_weighted_db"] - steady["a_weighted_db"], 3.0)
        self.assertGreater(whole["peak_dbfs"] - settling["peak_dbfs"], 15.0)
        self.assertGreater(whole["unweighted_db"] - settling["unweighted_db"], 15.0)
        # The bands to 100 Hz, a few bins each, scatter by a dB between two stretches of the same noise,
        # as the start moves the windows, or the offset's fall leaks into them through the window; above
        # it, within a few tenths.
        hundred = analyze.THIRD_OCTAVE_NOMINAL.index("125")
        for record in (settling, offset):
            for name in ("z_bands_db", "a_bands_db"):
                numpy.testing.assert_allclose(record[name][:hundred], steady[name][:hundred], atol=1.5)
                numpy.testing.assert_allclose(record[name][hundred:], steady[name][hundred:], atol=0.3)
            self.assertAlmostEqual(record["above_18khz_db"], steady["above_18khz_db"], delta=0.3)
        # Said in the file's notes, recordings.csv and the report.
        self.assertTrue(any("left out" in note for note in settling["notes"]))

    @staticmethod
    def record_in(analysis, name):
        for record in analysis.recordings:
            if record["name"] == name:
                return record
        raise KeyError(name)

    def test_the_outputs(self):
        out = os.path.join(self.folder, "bench_analysis")
        status, printed = run_main([self.bench, "--out", out, "--electrical-rpm", "21=8400,22=11200,23=14000",
                                    "--moving-mass-g", "20", "--listen", "top=45.5,plane=46,bottom=46"])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertIn("  to set: set pole_pairs=7, then save", printed)
        self.assertIn("  to set: config set name=calibration.microphone_offsets_db.plane text=1.5", printed)
        with open(os.path.join(out, "bringup.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        self.assertEqual(tuple(rows[0]), analyze.bringup.COLUMNS)
        self.assertEqual(len(rows) - 1, len(self.analysis.bringup["rows"]))
        with open(os.path.join(out, "loose_peaks.csv"), newline="", encoding="utf-8") as file:
            peaks = list(csv.DictReader(file))
        self.assertEqual([row["rank"] for row in peaks if row["record_id"] == "35"][:2], ["1", "2"])
        with open(os.path.join(out, "recordings.csv"), newline="", encoding="utf-8") as file:
            reader = csv.DictReader(file)
            recordings = list(reader)
        self.assertEqual(reader.fieldnames[-4:], ["record_id", "start_left_out_s", "turned_samples",
                                                  "as_read_a_weighted_db"])
        self.assertEqual({row["record_id"] for row in recordings}, {str(record) for record in
                                                                     (21, 22, 23, 33, 34, 35, 36, 37, 38, 39, 40, 41,
                                                                      42, 43, 51, 52)})
        report = report_of(out)
        for heading in ("### Bring-up's checks", "### The pole count", "### The swap test", "### The tap test",
                        "### Recordings overlaid", "### The strongest peaks", "### Each file's spectrum"):
            self.assertIn("\n" + heading + "\n", report)
        names = [os.path.basename(link) for link in image_links(report)]
        for ending in ("_pole_count.svg", "_swap_test.svg", "_tap_41_z.svg", "_tap_42_y.svg", "_tap_43_x.svg",
                       "_overlay_34_35.svg"):
            self.assertEqual(sum(1 for name in names if name.startswith("loose_") and name.endswith(ending)), 1, ending)
        self.assertIn("`set pole_pairs=7`", report)
        # The footer says what bring-up's checks leave out.
        self.assertIn("It leaves out what a loose recording cannot show", report)
        page = read_text(os.path.join(out, analyze.REPORT_HTML_FILE))
        self.assertIn("Bring-up", page)
        # No NaN or infinity in the new tables or in analysis.json.
        for name in ("bringup.csv", "loose_peaks.csv", "bands.csv", "recordings.csv"):
            text = read_text(os.path.join(out, name))
            self.assertNotIn("nan", text.lower().replace("nanoseconds", ""))
            self.assertNotIn("inf", text.replace("info", ""))
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            json.load(file, parse_constant=lambda name: self.fail(f"{name} in analysis.json"))

    def test_the_pole_count_s_other_tones(self):
        settings = analyze.bringup.Settings(electrical_rpm={21: 8_400.0, 22: 11_200.0, 23: 14_000.0})

        def counted(name, lines_of, rpms=(8_400, 11_200, 14_000), chosen=settings):
            folder = os.path.join(self.folder, name)
            os.makedirs(folder)
            write_pole_lines(folder, lines_of, rpms)
            analysis = analyze.analyze([folder], settings=chosen)
            (verdict,) = rows_of(analysis, "pole_count")
            return analysis.bringup["pole_count"], verdict

        def blades(rpm):
            return 2.0 * rpm / (60.0 * 7.0)

        # The motor's electrical tone, E ÷ 60, 14 dB louder than the blades': it scales as well and would
        # give 2 pole pairs, a whole number; it is the motor's own tone, left out and named, and 7 is set.
        found, verdict = counted("electrical", lambda rpm: [(blades(rpm), 62.0), (rpm / 60.0, 76.0)])
        self.assertEqual((found["whole"], verdict["verdict"], verdict["to_set"]),
                         (7, analyze.bringup.AS_EXPECTED, "set pole_pairs=7"))
        self.assertEqual(found["electrical_orders"], [1])
        self.assertIn("the motor's own electrical tones, 1 ×", verdict["note"])
        # Its second harmonic, 2 E ÷ 60, as the stand's own pole count records hold it, louder than the
        # blades' at 70 dB: 1 pole pair, never set.
        found, verdict = counted("second_harmonic", lambda rpm: [(blades(rpm), 70.0), (2.0 * rpm / 60.0, 76.0)])
        self.assertEqual((found["whole"], verdict["to_set"]), (7, "set pole_pairs=7"))
        for entry in found["records"]:
            self.assertAlmostEqual(entry["pole_pairs"], 7.0, delta=0.01)
        (check,) = [entry for entry in analyze.bringup.pole_count_rows(found, settings)
                    if entry["check"] == "pole_count_check"]
        self.assertTrue(check["to_set"].startswith("config set name=motor.pole_pairs_check text=blade-passing tone"))
        self.assertLessEqual(len(check["measured"]), 80)
        # The motor's tones alone, as with no propeller mounted: nothing to set, and the propeller asked of.
        _, verdict = counted("no_propeller", lambda rpm: [(rpm / 60.0, 70.0), (2.0 * rpm / 60.0, 76.0)])
        self.assertEqual((verdict["verdict"], verdict["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("is the propeller mounted?", verdict["note"])
        # The shaft's once-a-turn tone louder than the blades': both scale, 14 and 7, another order of the
        # tone, and nothing to set. At these speeds the shaft's line lies above 20 Hz in every record.
        rpms = (11_200, 14_000, 16_800)
        faster = dataclasses.replace(settings, electrical_rpm=dict(zip((21, 22, 23), map(float, rpms))))
        found, verdict = counted("shaft", lambda rpm: [(blades(rpm), 66.0), (blades(rpm) / 2.0, 72.0)], rpms, faster)
        self.assertEqual((found["whole"], verdict["verdict"], verdict["to_set"]), (14, analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("another order of the tone", verdict["note"])
        self.assertIn("7 from the line at 53.3", verdict["note"])
        # The same shaft's tone 16 dB weaker than the blades', as a propeller's slight imbalance gives it:
        # the blades' 7 set, the weaker line named.
        found, verdict = counted("shaft_weak", lambda rpm: [(blades(rpm), 76.0), (blades(rpm) / 2.0, 60.0)], rpms,
                                 faster)
        self.assertEqual((found["whole"], verdict["to_set"]), (7, "set pole_pairs=7"))
        self.assertIn("dB weaker at 26.6", verdict["note"])
        self.assertIn("gives 14, another order of the tone", verdict["note"])
        # The blades' second harmonic louder: 3.5, not a whole number, and the blades' own line named.
        found, verdict = counted("harmonic", lambda rpm: [(blades(rpm), 70.0), (2.0 * blades(rpm), 76.0)])
        self.assertAlmostEqual(found["mean"], 3.5, delta=0.01)
        self.assertEqual((found["whole"], verdict["to_set"]), (None, ""))
        self.assertIn("7 from the line at 40.0", verdict["note"])
        # 7.3 pole pairs in every record, as a line no order of the blades' gives: not within 1 % of a
        # whole number, nothing to set.
        found, verdict = counted("not_whole", lambda rpm: [(2.0 * rpm / (60.0 * 7.3), 76.0)])
        self.assertAlmostEqual(found["mean"], 7.3, delta=0.01)
        self.assertEqual((found["whole"], verdict["to_set"]), (None, ""))
        # Each line within 1 % of where the first record puts it, but the pole pairs 1.8 % apart: no
        # agreement.
        typed = dataclasses.replace(settings, electrical_rpm={21: 8_400.0, 22: 11_200.0 * 1.009, 23: 14_000.0 * 0.991})
        found, verdict = counted("spread", lambda rpm: [(blades(rpm), 76.0)], chosen=typed)
        self.assertTrue(all(entry["scales"] for entry in found["records"]))
        self.assertGreater(found["spread"], 0.01)
        self.assertEqual((verdict["verdict"], verdict["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        # A louder line that moves with the throttle in two records only, 95 dB, is not taken over the
        # blades' in all three, 60 dB: the most records first.

        def two_only(rpm):
            lines = [(blades(rpm), 60.0)]
            if rpm < 14_000:
                lines.append((rpm / 60.0 * 0.37, 95.0))
            return lines

        found, verdict = counted("two_only", two_only)
        self.assertEqual((found["whole"], verdict["to_set"]), (7, "set pole_pairs=7"))
        # Three blades, the motor's third electrical tone, 3 E ÷ 60, 10 dB louder than the blades': it would
        # give 1 pole pair, a whole number, and is left out as the motor's own; 7 is set.
        three = dataclasses.replace(settings, blades=3)
        found, verdict = counted("three_blades", lambda rpm: [(3.0 * rpm / (60.0 * 7.0), 66.0), (3.0 * rpm / 60.0, 76.0)],
                                 chosen=three)
        self.assertEqual((found["whole"], verdict["to_set"]), (7, "set pole_pairs=7"))
        self.assertEqual(found["electrical_orders"], [3])
        # Seven records, their ids apart: the check's words, at most 80 characters as the member takes them,
        # shortened to leave the records out.
        ids = (21, 23, 25, 27, 29, 31, 33)
        rpms = (8_400, 9_800, 11_200, 12_600, 14_000, 15_400, 16_800)
        folder = os.path.join(self.folder, "seven")
        os.makedirs(folder)
        write_pole_lines(folder, lambda rpm: [(blades(rpm), 76.0)], rpms, ids, seconds=2.0)
        seven = analyze.bringup.Settings(electrical_rpm=dict(zip(ids, map(float, rpms))))
        (check,) = rows_of(analyze.analyze([folder], settings=seven), "pole_count_check")
        self.assertLessEqual(len(check["measured"]), 80)
        self.assertEqual(check["to_set"], "config set name=motor.pole_pairs_check text=" + check["measured"])

    def test_the_pole_count_s_missing_records(self):
        # Records 21 and 23 agree; 22 has no file: the words say so, not that the recordings disagree.
        folder = os.path.join(self.folder, "pole_missing")
        os.makedirs(folder)
        write_pole_count(folder, rpms=(8_400, 14_000), ids=(21, 23), seconds=4.0)
        settings = analyze.bringup.Settings(electrical_rpm={21: 8_400.0, 22: 11_200.0, 23: 14_000.0})
        analysis = analyze.analyze([folder], settings=settings)
        (verdict,) = rows_of(analysis, "pole_count")
        self.assertEqual((verdict["verdict"], verdict["to_set"]), (analyze.bringup.NOT_AS_EXPECTED, ""))
        self.assertIn("record(s) 22 without a file among the inputs", verdict["note"])
        self.assertNotIn("disagree", verdict["note"])
        (missing,) = rows_of(analysis, "pole_count_record", 22)
        self.assertIn("leave it out of --electrical-rpm", missing["note"])
        # Its file there, all zeros: it holds no line.
        write_microphone(folder, "22_bottom.wav", numpy.zeros(4 * BENCH_RATE_HZ))
        analysis = analyze.analyze([folder], settings=settings)
        (silent,) = rows_of(analysis, "pole_count_record", 22)
        self.assertIn("its files hold no line", silent["note"])
        # Without --electrical-rpm, bring-up's records 21 to 23 are named, and how to give their speeds.
        analysis = analyze.analyze([folder])
        (verdict,) = rows_of(analysis, "pole_count")
        self.assertEqual(verdict["verdict"], analyze.bringup.NOT_JUDGED)
        self.assertIn("--electrical-rpm 21=RPM,22=RPM,23=RPM", verdict["note"])
        self.assertEqual(rows_of(analysis, "pole_count_record"), [])

    def test_a_tap_test_s_harder_cases(self):
        # Damped modes, a damping ratio of 0.05 at 180 Hz in z and at 420 Hz in y: each a clear peak,
        # its ζ read high by the band's own ring, as its row says.
        damped = os.path.join(self.folder, "tap_damped")
        os.makedirs(damped)
        write_tap_file(damped, 41, "z", [(180.0, 0.05, 1500.0)])
        write_tap_file(damped, 42, "y", [(420.0, 0.05, 1500.0)], seed=321)
        found = analyze.analyze([damped]).bringup["tap_test"]
        for entry, frequency_hz in zip(found["records"][:2], (180.0, 420.0)):
            self.assertAlmostEqual(entry["mode_hz"], frequency_hz, delta=2.0)
            self.assertGreater(entry["zeta"], 0.05)
            self.assertLess(entry["zeta"], 0.07)
        # A tap that bounces, a second hit at half its strength 0.2 s after each: four taps still.
        bounce = os.path.join(self.folder, "tap_bounce")
        os.makedirs(bounce)
        write_tap_file(bounce, 41, "z", [(180.0, 0.02, 1500.0)], bounce_s=0.2)
        found = analyze.analyze([bounce]).bringup["tap_test"]
        self.assertEqual(found["records"][0]["taps"], 4)
        # A light one, 0.002, ringing through the whole file: its four taps found, and one mode, no
        # sidelobe of the window's taken for another.
        light = os.path.join(self.folder, "tap_light")
        os.makedirs(light)
        write_tap_file(light, 41, "z", [(180.0, 0.002, 1500.0)])
        found = analyze.analyze([light]).bringup["tap_test"]
        vertical = found["records"][0]
        self.assertEqual(vertical["taps"], 4)
        self.assertEqual(len(vertical["modes"]["z"]), 1)
        self.assertAlmostEqual(vertical["zeta"], 0.002, delta=0.0002)
        # Two modes in z, the stronger at 180 Hz: it is the vertical one. Then the same 180 Hz in 43's
        # x: set once. And two taps alone: too few.
        two = os.path.join(self.folder, "tap_two")
        os.makedirs(two)
        write_tap_file(two, 41, "z", [(300.0, 0.02, 400.0), (180.0, 0.02, 1500.0)])
        write_tap_file(two, 42, "y", [(420.0, 0.02, 1500.0)], taps=(0.5, 1.5), seed=322)
        write_tap_file(two, 43, "x", [(180.0, 0.02, 1500.0)], seed=323)
        analysis = analyze.analyze([two])
        found = analysis.bringup["tap_test"]
        self.assertAlmostEqual(found["records"][0]["mode_hz"], 180.0, delta=1.0)
        self.assertAlmostEqual(found["records"][0]["modes"]["z"][1][0], 300.0, delta=1.0)
        self.assertEqual([round(mode) for mode in found["modes_hz"]], [180, 420])
        (taps,) = rows_of(analysis, "tap_taps", 42)
        self.assertEqual((taps["measured"], taps["verdict"]), (2, analyze.bringup.NOT_AS_EXPECTED))
        # A check not as expected: the modes listed, nothing to set.
        (modes,) = rows_of(analysis, "stand_modes")
        self.assertEqual(modes["to_set"], "")
        self.assertEqual(rows_of(analysis, "stand_modes_date"), [])
        # The vertical mode at 80 Hz, far below stand.md's; a rocking one at 150 Hz, far lower than
        # several hundred hertz; a tap at full scale.
        far = os.path.join(self.folder, "tap_far")
        os.makedirs(far)
        write_tap_file(far, 41, "z", [(80.0, 0.02, 1500.0)], clip=32_767.0)
        write_tap_file(far, 42, "y", [(150.0, 0.02, 1500.0)], seed=324)
        analysis = analyze.analyze([far])
        (vertical,) = rows_of(analysis, "tap_mode", 41)
        self.assertEqual(vertical["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("far below", vertical["note"])
        (rocking,) = rows_of(analysis, "tap_mode", 42)
        self.assertEqual(rocking["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("not clamped firmly", rocking["note"])
        (clipped,) = rows_of(analysis, "tap_full_scale", 41)
        self.assertEqual((clipped["measured"], clipped["verdict"]), (1, analyze.bringup.NOT_AS_EXPECTED))
        self.assertIn("a lighter tap", clipped["note"])

    def test_full_scale_on_a_turned_round_axis(self):
        # The board writes a loose file in the stand's axes, as it does a dwell's: on an axis that
        # `stand.vibration_axes` turns round, the chip's 32,767 is the file's −32,767, at the rail as
        # much as −32,768 and 32,767 are; −32,766 is not.
        values = numpy.array([-32_768, -32_767, -32_766, 0, 32_766, 32_767])
        expected = [True, True, False, False, False, True]
        for array in (values.astype(numpy.int16), values.astype(numpy.float64), values.tolist()):
            self.assertEqual(analyze.bringup.at_rail(array).tolist(), expected, type(array))
        # A file's columns at once, each sample on its own.
        self.assertEqual(analyze.bringup.at_rail(values.reshape(2, 3)).tolist(), [expected[:3], expected[3:]])
        # A tap too hard on z turned round: its one sample at the rail found, the tap's row not as
        # expected, as on an axis the chip's own way round.
        turned = os.path.join(self.folder, "tap_turned")
        os.makedirs(turned)
        write_tap_file(turned, 41, "z", [(180.0, 0.02, 1500.0)], clip=-32_767.0)
        analysis = analyze.analyze([turned])
        (record,) = [record for record in analysis.recordings if record.get("kind") == "vibration"]
        self.assertEqual(record["vibration_full_scale"], 1)
        (clipped,) = rows_of(analysis, "tap_full_scale", 41)
        self.assertEqual((clipped["measured"], clipped["verdict"]), (1, analyze.bringup.NOT_AS_EXPECTED))

    def test_the_holder_s_sway(self):
        # The side's taps: in 42's sound, the rocking mode at 420 Hz, 108 dB, which the vibration file
        # holds too; the holder's sway at 810 Hz, 86 dB, in the sound alone; and the room's steady line
        # at 1,283.7 Hz, 88 dB, as loud before the taps as after them. The sway is 810 Hz. In 43's
        # sound, the rocking mode at 610 Hz and a sway at 300 Hz: far lower than stand.md's 702 Hz, the
        # base not clamped firmly.
        folder = os.path.join(self.folder, "sway")
        os.makedirs(folder)
        seconds = 5.0
        write_tap_file(folder, 41, "z", [(180.0, 0.02, 1500.0)])
        write_tap_file(folder, 42, "y", [(420.0, 0.02, 1500.0)], seed=325)
        write_tap_file(folder, 43, "x", [(610.0, 0.02, 1500.0)], seed=326)
        count = int(seconds * BENCH_RATE_HZ)
        room = sines(seconds, (1_283.7, 88.0)) + noise_for(40.0, count, 327)
        for record, rocking_hz, sway_hz in ((42, 420.0, 810.0), (43, 610.0, 300.0)):
            sound = (ring(seconds, BENCH_RATE_HZ, rocking_hz, 0.01, TAP_MOMENTS, amplitude_for(108.0))
                     + ring(seconds, BENCH_RATE_HZ, sway_hz, 0.01, TAP_MOMENTS, amplitude_for(86.0)))
            write_microphone(folder, f"{record}_bottom.wav", sound + room)
        analysis = analyze.analyze([folder])
        (across,) = rows_of(analysis, "tap_sway", 42)
        self.assertAlmostEqual(across["measured"], 810.0, delta=3.0)
        self.assertEqual(across["verdict"], analyze.bringup.AS_EXPECTED)
        (along,) = rows_of(analysis, "tap_sway", 43)
        self.assertAlmostEqual(along["measured"], 300.0, delta=3.0)
        self.assertEqual(along["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("not clamped firmly", along["note"])
        # Both sways among the stand's modes, which are not set while the second is not as expected.
        found = analysis.bringup["tap_test"]
        numpy.testing.assert_allclose(found["modes_hz"], [180.0, 300.0, 420.0, 610.0, 810.0], atol=3.0)
        (modes,) = rows_of(analysis, "stand_modes")
        self.assertEqual(modes["to_set"], "")
        # 42's alone, as expected: set with its day.
        os.remove(os.path.join(folder, "43_bottom.wav"))
        analysis = analyze.analyze([folder])
        (modes,) = rows_of(analysis, "stand_modes")
        self.assertEqual(modes["to_set"], "config set name=stand.modes_hz text=" + modes["measured"])
        numpy.testing.assert_allclose([float(mode) for mode in modes["measured"].split(",")], [180.0, 420.0, 610.0, 810.0],
                                      atol=3.0)
        (day,) = rows_of(analysis, "stand_modes_date")
        self.assertEqual(day["to_set"], analyze.bringup.MODES_DATE_COMMAND)

    def test_a_microphone_s_slow_return_is_not_its_level(self):
        # As the stand's pole count files begin: the start's fast fall, then the offset's slow swing,
        # 0.26 of full scale at 0.5 Hz, flat at its top at 0.2 s, where the start's rule stops; then the
        # room, 50 dB SPL of noise and a 1 kHz tone at 55 dB. The unweighted level and the peak are the
        # room's, within a dB or two, taken above 10 Hz; the bands and the A-weighted level as before.
        seconds = 2.0
        count = int(seconds * BENCH_RATE_HZ)
        times = numpy.arange(count) / BENCH_RATE_HZ
        room = noise_for(50.0, count, 710) + sines(seconds, (1_000.0, 55.0))
        start = 0.29 * 2.0 ** 23 * numpy.exp(-times / 0.087) + noise_for(85.0, count, 711) * numpy.exp(-times / 0.05)
        swing = 0.26 * 2.0 ** 23 * numpy.cos(2.0 * math.pi * 0.5 * (times - 0.2))
        place = os.path.join(self.folder, "slow")
        os.makedirs(place)
        write_microphone(place, "71_bottom.wav", start + swing + room)
        write_microphone(place, "72_bottom.wav", room)
        analysis = analyze.analyze([place])
        moving, steady = (self.record_in(analysis, name) for name in ("71_bottom.wav", "72_bottom.wav"))
        self.assertGreater(moving["start_left_out_s"], 0.0)
        self.assertAlmostEqual(moving["unweighted_db"], steady["unweighted_db"], delta=1.5)
        # The peak within the start's rule's own 6 dB of the room's, where the swing's is 45 dB above it.
        self.assertLess(moving["peak_dbfs"] - steady["peak_dbfs"], 10.0)
        self.assertAlmostEqual(moving["a_weighted_db"], steady["a_weighted_db"], delta=0.3)
        # Without the filter the swing would be the level, some 60 dB above the room's.
        whole = analyze.sound_levels(fake_experiment_samples(place, "71_bottom.wav")[int(moving["start_left_out_s"]
                                                                                         * BENCH_RATE_HZ):])
        self.assertGreater(whole["unweighted_db"] - moving["unweighted_db"], 40.0)
        self.assertGreater(whole["peak_dbfs"] - moving["peak_dbfs"], 30.0)
        # A start longer than a tenth of a 2 s file is left out whole; one longer than half of it, half.
        late = os.path.join(self.folder, "late")
        os.makedirs(late)
        decay = noise_for(95.0, count, 712)
        write_microphone(late, "73_top.wav", room + decay * numpy.exp(-times / 0.06))
        write_microphone(late, "74_top.wav", room + decay * numpy.where(times < 1.1, 1.0, 0.0) * numpy.exp(-times / 0.25))
        analysis = analyze.analyze([late])
        self.assertGreater(self.record_in(analysis, "73_top.wav")["start_left_out_s"], 0.2)
        self.assertEqual(self.record_in(analysis, "74_top.wav")["start_left_out_s"], 1.0)

    def test_more_vibration_files(self):
        folder = os.path.join(self.folder, "vibration_more")
        os.makedirs(folder)
        count = 2 * BENCH_VIBRATION_HZ
        generator = numpy.random.default_rng(410)
        times = numpy.arange(count) / BENCH_VIBRATION_HZ
        # Record 53, as the stand's record 31: 8 to 17 mg, the most in y, which a line at 428 Hz holds,
        # and z's line at 92 Hz, below stand.md's vertical mode.
        line = 7.4e-3 * 2048.0 * math.sqrt(2.0) * numpy.sin(2.0 * math.pi * 428.0 * times)
        vertical = 6.0e-3 * 2048.0 * math.sqrt(2.0) * numpy.sin(2.0 * math.pi * 92.0 * times)
        x, y, z = (generator.normal(0.0, deviation, count) for deviation in (16.0, 10.0, 8.0))
        write_vibration_axes(folder, "53_vibration.wav", x, y + line, z + vertical + 2048.0)
        # Record 56, a still stand shaking 2 mg on each axis: below bring-up's 3 mg.
        write_vibration_axes(folder, "56_vibration.wav", *(generator.normal(0.0, 4.1, count) + offset
                                                          for offset in (0.0, 0.0, 2048.0)))
        # Record 54 at 1,650 samples a second; record 55 a twentieth of a second long.
        write_vibration_axes(folder, "54_vibration.wav", x, y, z + 2048.0, rate_hz=1_650)
        write_vibration_axes(folder, "55_vibration.wav", x[:94], y[:94], z[:94] + 2048.0)
        # Record 22, the pole count's, its motor turning: 40 mg, listed, not judged.
        write_vibration_axes(folder, "22_vibration.wav", 20.0 * x, 20.0 * y, 20.0 * z + 2048.0)
        analysis = analyze.analyze([folder])
        (y_rms,) = rows_of(analysis, "vibration_rms", 53, "y")
        self.assertEqual(y_rms["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertIn("the bench shakes it at 428.0 Hz (7.", y_rms["note"])
        (most,) = rows_of(analysis, "vibration_rms_most_in_z", 53)
        self.assertEqual(most["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        (near,) = rows_of(analysis, "vibration_vertical_line", 53)
        self.assertAlmostEqual(near["measured"], 92.0, delta=0.5)
        self.assertEqual(near["verdict"], analyze.bringup.NOT_JUDGED)
        self.assertIn("outside stand.md's 95-236 Hz", near["note"])
        for axis in ("x", "y", "z"):
            (quiet,) = rows_of(analysis, "vibration_rms", 56, axis)
            self.assertLess(quiet["measured"], 3.0)
            self.assertEqual(quiet["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        (rate,) = rows_of(analysis, "vibration_rate", 54)
        self.assertEqual(rate["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        (short,) = rows_of(analysis, "vibration_rms", 55)
        self.assertEqual(short["verdict"], analyze.bringup.NOT_JUDGED)
        self.assertIn("too short", short["note"])
        (turning,) = rows_of(analysis, "vibration_rms", 22)
        self.assertEqual(turning["verdict"], analyze.bringup.NOT_JUDGED)
        self.assertIn("the pole count's motor turns", turning["note"])
        # --vibration-test names others: record 22 held to the still stand's RMS too.
        settings = analyze.bringup.Settings(vibration_test=(22, 53))
        analysis = analyze.analyze([folder], settings=settings)
        self.assertEqual(rows_of(analysis, "vibration_rms", 22, "x")[0]["verdict"], analyze.bringup.NOT_AS_EXPECTED)
        self.assertEqual(rows_of(analysis, "vibration_rms", 54)[0]["verdict"], analyze.bringup.NOT_JUDGED)
        # What a vibration file not as expected asks, in its note.
        (gaps,) = rows_of(self.analysis, "vibration_gaps", 52)
        self.assertIn("only the firmware can shorten", gaps["note"])
        (mean,) = rows_of(self.analysis, "vibration_mean", 52, "z")
        self.assertIn("stand.vibration_axes", mean["note"])

    def test_the_comb_s_run_and_a_silent_file(self):
        comb_lines = analyze.bringup.comb_lines
        spacing = analyze.bringup.COMB_SPACING_HZ

        def peaks(orders):
            return [{"frequency_hz": order * spacing + 0.1, "level_db": 50.0} for order in orders]

        # Five in a row a comb; four in a row and four more, eight in all, none.
        self.assertTrue(comb_lines(peaks(range(10, 15)))["comb"])
        found = comb_lines(peaks([1, 2, 3, 4, 6, 7, 8, 9]))
        self.assertEqual((found["run"], found["comb"], len(found["lines"])), (4, False, 8))
        # A microphone's file of zeros, its lead off: no sound, so no comb judged.
        folder = os.path.join(self.folder, "silent")
        os.makedirs(folder)
        write_microphone(folder, "61_top.wav", numpy.zeros(2 * BENCH_RATE_HZ))
        (comb,) = rows_of(analyze.analyze([folder]), "comb", 61)
        self.assertEqual(comb["verdict"], analyze.bringup.NOT_JUDGED)
        # Two files of one record and position, as a folder and its ZIP give them: the first read by the
        # checks, and only it.
        first = {"record_id": 61, "record_position": "top", "file": "a/61_top.wav"}
        second = {"record_id": 61, "record_position": "top", "file": "b/61_top.wav"}
        groups, repeated = analyze.bringup.grouped([first, second])
        self.assertEqual(repeated, ["b/61_top.wav"])
        self.assertEqual(analyze.bringup.checked_files([first, second], groups), [first])
        # The same through the whole analysis: a folder and its ZIP give the file twice, and the comb's row
        # names the microphone once.
        twice = os.path.join(self.folder, "twice_given")
        os.makedirs(twice)
        write_microphone(twice, "62_top.wav", noise_for(50.0, 2 * BENCH_RATE_HZ, 530))
        packed = os.path.join(self.folder, "twice_given.zip")
        with zipfile.ZipFile(packed, "w") as archive:
            archive.write(os.path.join(twice, "62_top.wav"), "manual/62_top.wav")
        analysis = analyze.analyze([twice, packed])
        (comb,) = rows_of(analysis, "comb", 62)
        self.assertEqual(comb["position_or_axis"], "top")

    def test_a_display_line_against_the_record_without(self):
        # The display's line rate, 22.7 kHz, in record 35 alone: flagged. A room's line at 68.3 Hz in both
        # records, 4 dB weaker in 34, where it stands too little above its floor to be listed: no display
        # line, as 35's stands less than 6 dB above 34's spectrum there.
        folder = os.path.join(self.folder, "display_more")
        os.makedirs(folder)
        seconds = 4.0
        count = int(seconds * BENCH_RATE_HZ)
        room = noise_for(40.0, count, 510)
        write_microphone(folder, "34_top.wav", room + sines(seconds, (68.3, 6.0)))
        write_microphone(folder, "35_top.wav", room + sines(seconds, (68.3, 10.0), (22_700.0, 45.0)))
        analysis = analyze.analyze([folder])
        listed = [line for line, _ in self.record_in(analysis, "35_top.wav")["fine"]["display"]]
        self.assertTrue(any(abs(line - 68.3) < 0.2 for line in listed), listed)
        self.assertFalse(any(abs(line - 68.3) < 0.2 for line, _ in self.record_in(analysis, "34_top.wav")["fine"]["display"]))
        (on,) = rows_of(analysis, "display_lines", 35)
        self.assertEqual((on["measured"], on["verdict"]), (1, analyze.bringup.NOT_AS_EXPECTED))
        self.assertIn("22,700.0 Hz", on["note"])
        self.assertNotIn("68.3", on["note"])

    def test_ten_peaks_are_listed(self):
        found = analyze.bringup.sound_file(sines(4.0, *[(250.0 * number, 60.0 - number) for number in range(1, 13)])
                                           + noise_for(20.0, 4 * BENCH_RATE_HZ, 520), BENCH_RATE_HZ, analyze.NOMINAL_DB)
        self.assertEqual([round(peak["frequency_hz"]) for peak in found["peaks"]],
                         [250 * number for number in range(1, 11)])

    def test_options_given_twice_and_the_report_s_words(self):
        out = os.path.join(self.folder, "twice_analysis")
        status, printed = run_main([self.bench, "--out", out, "--electrical-rpm", "21=8400,22=11200",
                                    "--electrical-rpm", "23=14000", "--listen", "top=45.5", "--listen",
                                    "plane=46,bottom=46", "--vibration-test", "51-52"])
        self.assertEqual(status, analyze.EXIT_PASSED)
        self.assertIn("  to set: set pole_pairs=7, then save", printed)
        self.assertIn(" not judged, in the report and bringup.csv", printed)
        for arguments in (["--electrical-rpm", "21=8400", "--electrical-rpm", "21=8500"],
                          ["--listen", "top=40", "--listen", "top=41"], ["--vibration-test", "60-51"]):
            status, _ = run_main([self.bench, "--out", os.path.join(self.folder, "twice_mistyped")] + arguments)
            self.assertEqual(status, analyze.EXIT_USAGE, arguments)
        self.assertEqual(analyze.bringup.record_ranges_words("51-53,60"), (51, 52, 53, 60))
        # Each file's own chart keeps the number it had before bring-up's charts were drawn: the first
        # file's spectrum is the first chart.
        report = report_of(out)
        names = [os.path.basename(link) for link in image_links(report)]
        self.assertIn("loose_01_spectrum.svg", names)
        # A file's name with a | in the list of what is not as expected: literal, no backslash added.
        folder = os.path.join(self.folder, "pipe")
        os.makedirs(folder)
        write_microphone(folder, "a|b.wav", pulse_train(10.0, 1.0 / 0.1024, 200_000.0, 34.0, 1))
        out = os.path.join(self.folder, "pipe_analysis")
        analyze.write_outputs(analyze.analyze([folder]), out)
        report = report_of(out)
        self.assertIn("- `a|b.wav`: the beacons' comb", report)
        # What a comb asks, as bring-up's Wi-Fi row says it.
        self.assertIn("a lower power_dbm", report)

    def test_a_mistyped_option_is_a_command_line_mistake(self):
        for arguments in (["--electrical-rpm", "21:8400"], ["--electrical-rpm", "21=-5"], ["--swap-test", "36,37"],
                          ["--tap-test", "41,41,43"], ["--listen", "side=40"], ["--blades", "0"],
                          ["--moving-mass-g", "-1"], ["--overlay", "70000,3"]):
            status, _ = run_main([self.bench, "--out", os.path.join(self.folder, "mistyped")] + arguments)
            self.assertEqual(status, analyze.EXIT_USAGE, arguments)

    def test_an_experiment_alone_has_no_bring_up(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "alone"), quiet_setup())
        out = os.path.join(self.folder, "alone_analysis")
        analysis = analyze.analyze([made.folder])
        self.assertIsNone(analysis.bringup)
        analyze.write_outputs(analysis, out)
        self.assertEqual(read_text(os.path.join(out, "bringup.csv")), ",".join(analyze.bringup.COLUMNS) + "\n")
        self.assertNotIn("Loose recordings", report_of(out))
        with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
            self.assertIsNone(json.load(file)["bringup"])


class VibrationLimits(Temporary):
    """**The vibration's watch and ceiling, the thrust rule's floor and the run's stops** (doc/
    analysis.md, "The analyzer"; tools/analyzer/vibration.py): config.json's own `vibration`, its
    kept `watch_thrust_floor_g`, and each of its `stops` among the report's facts, a reason the
    analyzer does not know shown as the board wrote it and never an error; points.csv's
    `watch_vibration` column taken, and a folder without it as an earlier firmware's; and the
    section on vibration's part of them, each dwell's levels against the ceiling with the watch's
    share."""

    def vibration_rows(self, report):
        """The section *Vibration*'s table of each dwell, its rows' cells, from the first run's
        section of report.md."""
        section = report.split("### Vibration", 1)[1].split("\n### ", 1)[0]
        _, _, rows = table_after(section, next(line for line in section.split("\n")
                                               if line.startswith("<summary>The vibration of each dwell")))
        return section, rows

    def made_with(self, name, *options):
        """A fake experiment made by the fake's command line with `options`, one microphone: its
        folder."""
        place = os.path.join(self.folder, name)
        with redirect_stdout(io.StringIO()):
            self.assertEqual(fake_experiment.main([place, "--microphones", "bottom", *options]), 0)
        return os.path.join(place, "2026-12-06_1510_p08a")

    def reported(self, folder, name):
        """The analyzer run on `folder`: its exit status and report.md."""
        out = os.path.join(self.folder, f"{name}_out")
        status, _ = run_main([folder, "--out", out])
        return status, report_of(out)

    def test_a_run_the_watch_s_vibration_rule_stopped(self):
        folder = self.made_with("watch", "--stopped-by", "watch_vibration", "--vibration")
        status, report = self.reported(folder, "watch")
        self.assertEqual(status, 0)
        self.assertIn("- **Stops:** the watch's vibration rule, `+140.0` % (sweep 1, up leg, point 5)", report)
        self.assertIn("Stopped by the watch: vibration y rose 140 % in 0.5 s at 7,000 RPM, sweep 1, up leg, point 5. "
                      "Unplug the charger to inspect the propeller.", report)
        section, rows = self.vibration_rows(report)
        self.assertIn("| `sweep 1, up leg, point 5 (7000 RPM)` |", section)
        row = [cells for cells in rows if cells[0] == "`sweep 1, up leg, point 5 (7000 RPM)`"][0]
        # The watch's column, before the flags: its share past 1, where the rule fired.
        self.assertEqual(row[8], "1.400")

    def test_a_run_the_vibration_ceiling_stopped(self):
        folder = self.made_with("ceiling", "--stopped-by", "vibration_high", "--vibration")
        status, report = self.reported(folder, "ceiling")
        self.assertEqual(status, 0)
        self.assertIn("- **Stops:** the vibration ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, at "
                      "7,000 RPM (sweep 1, up leg, point 5)", report)
        with open(os.path.join(folder, "config.json"), encoding="utf-8") as file:
            stops = json.load(file)["stops"]
        self.assertEqual([(stop["reason"], stop["value"]) for stop in stops], [("vibration_high", "y:11.42:11:7000")])
        # The levels from the files, each dwell's highest against the 11 g ceiling, in the one
        # table beside the rail's share.
        section, rows = self.vibration_rows(report)
        self.assertIn("| x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |",
                      section)
        self.assertRegex(section, r"\| [0-9]+ % \(x\) \|")
        self.assertIn("The ceiling acts on 0.5 s", section)

    def test_a_stop_the_analyzer_does_not_know_is_shown_never_an_error(self):
        folder = self.copy_of(fake_experiment.make_experiment(os.path.join(self.folder, "unknown_made"),
                                                              quiet_setup(stopped_by="vibration_high")), "unknown")
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["stops"].append({"time_us": 1, "reason": "a_new_limit", "value": "7|7", "sweep": None, "attempt": None,
                                "leg": None, "point": None, "inspected_us": None})
        config["stops"].append("not a stop")
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file, indent=2)
        status, report = self.reported(folder, "unknown")
        self.assertEqual(status, 0)
        self.assertIn("; `a_new_limit`, a reason this analyzer does not know, value `7|7` (outside a sweep); an item "
                      "that is not a stop", report)

    def test_the_settings_among_the_facts_and_a_firmware_before_them(self):
        folder = self.made_with("settings")
        status, report = self.reported(folder, "settings")
        self.assertEqual(status, 0)
        self.assertIn("- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`)", report)
        self.assertIn("- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs "
                      "over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor "
                      "wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own", report)
        self.assertNotIn("- **Stops:**", report)
        # Both off, set so for the experiment.
        path = os.path.join(folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["vibration"].update(watch_vibration_percent=0, vibration_limit_g=0)
        config["parameters"]["watch_thrust_floor_g"] = 0
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file, indent=2)
        status, report = self.reported(folder, "settings_off")
        self.assertEqual(status, 0)
        self.assertIn("the watch's rule off (`watch_vibration_percent` 0); the ceiling off (`vibration_limit_g` 0)",
                      report)
        self.assertIn("- **Thrust's floor:** 0 g: the thrust rule's band its percentage alone", report)
        # An earlier firmware's folder: no member, no kept parameters, no column, and no problem.
        earlier = self.made_with("earlier", "--no-vibration-limits", "--vibration")
        with open(os.path.join(earlier, "points.csv"), encoding="utf-8") as file:
            self.assertNotIn("watch_vibration", file.readline())
        status, report = self.reported(earlier, "earlier")
        self.assertEqual(status, 0)
        self.assertIn("- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member", report)
        self.assertIn("- **Thrust's floor:** none in config.json", report)
        section, rows = self.vibration_rows(report)
        self.assertEqual(len(rows), 9)
        # No ceiling and no watch's column: a dash in each of theirs, and the words say so.
        self.assertTrue(all(cells[7:9] == ["–", "–"] for cells in rows), section)
        self.assertIn("With no ceiling, the table's column of it is a dash.", section)

    def test_the_column_is_taken_and_never_checked(self):
        folder = self.made_with("column", "--vibration")
        analysis = analyze.analyze([folder])
        experiment, outcome = analysis.experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["verdict"], "passed")
        dwell = [row for row in experiment.rows if row.kind == "dwell"][0]
        self.assertEqual(dwell.unchecked_columns["watch_vibration"], 0.2)

    def test_the_analyzer_s_points_csv_appends_the_column_last(self):
        # The watch's vibration column comes after each room sensor's reading made the room's in the
        # analyzer's points.csv too, so that every column before keeps its place for a reader that
        # counts them.
        folder = self.made_with("appended", "--stopped-by", "watch_vibration", "--vibration")
        out = os.path.join(self.folder, "appended_out")
        status, _ = run_main([folder, "--out", out])
        self.assertEqual(status, 0)
        with open(os.path.join(out, "points.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        header = rows[0]
        self.assertEqual(header[-1], vibration.WATCH_COLUMN)
        self.assertEqual(header.index("zero_line"), header.index("watch_speed") + 1)
        self.assertEqual(header.count(vibration.WATCH_COLUMN), 1)
        stopped = [row for row in rows[1:] if row[header.index("flags")].startswith("aborted")]
        self.assertEqual([row[-1] for row in stopped], ["1.4"])

    def test_the_section_marks_a_dwell_near_the_ceiling_and_never_divides_by_an_off_one(self):
        # 10.0 g is 91 % of the 11 g ceiling, near; 9.8 g is 89 %, not.
        self.assertEqual(vibration.ceiling_cell((1000.0, 10000.0, 2000.0), 11.0), "91 % (y) near")
        self.assertEqual(vibration.ceiling_cell((1000.0, 9800.0, 2000.0), 11.0), "89 % (y)")
        # 9.85 g is 89.55 %, shown as 90 %: near is judged on the number shown, so it is marked.
        self.assertEqual(vibration.ceiling_cell((1000.0, 9850.0, 2000.0), 11.0), "90 % (y) near")
        # A dwell with a level at the rail: its share a bound, marked ≥.
        self.assertEqual(vibration.ceiling_cell((1000.0, 11030.0, 2000.0), 11.0, bound=True), "≥ 100 % (y) near")
        # The ceiling off or unknown, or no level: none, never a division by zero.
        for levels, limit_g in (((1000.0, 10000.0, 2000.0), 0.0), ((1000.0, 10000.0, 2000.0), None),
                                ((None, None, None), 11.0)):
            self.assertIsNone(vibration.ceiling_cell(levels, limit_g), (levels, limit_g))
        self.assertEqual(vibration.highest((None, 3.0, 2.0)), (3.0, "y"))
        # No dwell with a level, no sensor: the sentence alone, no table, no chart and no limits.
        folder = self.made_with("silent")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        section = analyze.vibration_markdown(experiment, None, analyze.Charts(), {})
        self.assertEqual(section, f"### Vibration\n\n{vibration.NO_LEVEL_WORDS}")
        # A text where config.json should hold a number is no setting.
        self.assertEqual(vibration.settings({"vibration": {"watch_vibration_percent": "100", "watch_vibration_floor_g": 1,
                                                           "vibration_limit_g": True}}),
                         {"watch_vibration_percent": None, "watch_vibration_floor_g": 1.0, "vibration_limit_g": None})

    def test_the_thrust_floor_is_none_in_a_baseline(self):
        # The thrust rule is off in a baseline, nothing lifting: its floor is said so, whatever
        # config.json keeps, and a propeller's is the kept value.
        parameters = {"watch_thrust_floor_g": 0.1}
        self.assertEqual(vibration.thrust_floor_words(parameters, "baseline"),
                         "none: the thrust rule is off in a baseline")
        self.assertTrue(vibration.thrust_floor_words(parameters, "propeller").startswith("0.1 g"))
        folder = self.made_with("baseline", "--kind", "baseline")
        status, report = self.reported(folder, "baseline")
        self.assertEqual(status, 0)
        self.assertIn("- **Thrust's floor:** none: the thrust rule is off in a baseline", report)

    def test_a_full_scale_warning_inside_a_dwell_marks_its_levels(self):
        # The board's warning for a sample at ±16 g, at the third dwell's middle, placed in that dwell
        # alone. Its file read and holding no sample at the rail, the file decides: nothing is a
        # bound. Without its file, the warning alone marks its three levels ≥, its share "warned".
        folder = self.made_with("clipped", "--vibration")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        third = [row for row in experiment.rows if row.kind == "dwell"][2]
        middle = (third.start_us + third.end_us) // 2
        with open(os.path.join(folder, "events.csv"), "a", newline="", encoding="utf-8") as file:
            csv.writer(file, lineterminator="\n").writerow(
                [middle, "", "warning", f"warning time_us={middle} code=vibration_full_scale text=a sample at ±16 g"])
        status, report = self.reported(folder, "clipped")
        self.assertEqual(status, 0)
        section, rows = self.vibration_rows(report)
        self.assertEqual([cells for cells in rows if any("≥" in cell for cell in cells)], [], section)
        self.assertIn("No dwell reached the rail.", section)
        experiment, _ = analyze.analyze([folder]).experiments[0]
        dwells = [row for row in experiment.rows if row.kind == "dwell"]
        self.assertEqual([row.derived["vibration_warned"] for row in dwells],
                         [number == 2 for number in range(len(dwells))])
        self.assertTrue(all(analyze.clipped_axes(row) == () for row in dwells))
        # The third's file not read: the warning marks it, all three axes, and no other dwell.
        third = dwells[2]
        for key in ("vibration_samples", "vibration_x_rail", "vibration_y_rail", "vibration_z_rail"):
            third.derived.pop(key)
        self.assertEqual(analyze.clipped_axes(third), ("x", "y", "z"))
        section = analyze.vibration_markdown(experiment, None, analyze.Charts(), {})
        _, _, rows = table_after(section, "<summary>The vibration of each dwell: 9 rows</summary>")
        marked = [cells for cells in rows if any("≥" in cell for cell in cells)]
        self.assertEqual(len(marked), 1, section)
        self.assertEqual(marked[0][0], analyze.literal(third.label, in_table=True))
        self.assertTrue(all(cell.startswith("≥ ") for cell in marked[0][3:6]), marked[0])
        self.assertEqual(marked[0][6], "warned")
        self.assertTrue(marked[0][7].startswith("≥ "), marked[0])
        self.assertIn(f"1 dwell of 9 reached the rail: {analyze.literal(third.label)}.", section)

    def test_the_rail_is_both_ends_as_the_file_holds_them(self):
        # The board writes the file in the stand's axes, an axis marked `-` turned round: the chip's
        # 32,767 there is the file's −32,767, at the rail as much as −32,768 and 32,767 are.
        samples = numpy.array([[-32_767, 0, 0, 0], [32_767, -32_768, 0, 0], [-32_766, 5, 32_766, 0]],
                              dtype=numpy.int16)
        self.assertEqual(analyze.rail_counts(SimpleNamespace(samples=samples)),
                         {"vibration_x_rail": 2, "vibration_y_rail": 1, "vibration_z_rail": 0})

    def test_the_base_s_largest_is_a_bound_where_a_point_it_is_taken_from_is(self):
        # The run's largest at a middle dwell, the base's at that speed interpolated between its two
        # settled points either side: ≥ where a dwell of either reached the rail, as its value reads
        # low there, and plain where only a dwell of another point did.
        folder = self.made_with("base_rail", "--vibration")
        experiment, _ = analyze.analyze([folder]).experiments[0]
        base, _ = analyze.analyze([folder]).experiments[0]
        middle = [row for row in experiment.rows if analyze.is_settled(row) and row.leg == "up"][2]
        middle.recomputed["vibration_x_mg"] = 50_000.0
        speed = analyze.chart_value(middle, "rpm", experiment)
        value, below, above = analyze.interpolation(
            analyze.settled_along(base, "rpm", analyze.largest_vibration(base)), speed, near=True)
        self.assertIsNotNone(value)
        self.assertNotEqual(below[0], above[0])
        plain = f"; the base's largest at that speed {value:,.0f} mg."
        bound = f"; the base's largest at that speed ≥ {value:,.0f} mg."
        settled = [row for row in base.rows if analyze.is_settled(row)]
        self.assertTrue(all(row.derived.get("vibration_samples") for row in settled))

        def words(railed_target):
            # One settled dwell of the base at that target at the rail on x, as its file would count
            # it; every other at none.
            for row in settled:
                row.derived["vibration_x_rail"] = 0
            next(row for row in settled if row.target_rpm == railed_target).derived["vibration_x_rail"] = 3
            return analyze.vibration_markdown(experiment, base, analyze.Charts(), {})

        self.assertIn(f"The largest: x 50,000 mg at {speed:,.0f} RPM", words(below[0]))
        for railed_target in (below[0], above[0]):
            self.assertIn(bound, words(railed_target), railed_target)
        other = next(row.target_rpm for row in settled if row.target_rpm not in (below[0], above[0]))
        self.assertIn(plain, words(other))

    def test_each_stop_in_its_words(self):
        literal = analyze.literal
        stop = {"reason": "power_high", "value": "41.2", "sweep": 2, "attempt": 2, "leg": "down", "point": 3}
        self.assertEqual(vibration.stop_words(stop, literal),
                         "the hard power limit, `41.2` W (sweep 2, attempt 2, down leg, point 3)")
        self.assertEqual(vibration.stop_words({"reason": "client", "value": "usb"}, literal),
                         "a client's stop, `usb` (outside a sweep)")
        self.assertEqual(vibration.stop_words({"reason": "vibration_high", "value": "z:16.00:15.5:-"}, literal),
                         "the vibration ceiling: the z axis at 16.00 g RMS over 0.5 s, above its 15.5 g (outside a sweep)")
        self.assertEqual(vibration.stop_words({"reason": "vibration_high", "value": "loud"}, literal),
                         "the vibration ceiling: value `loud` (outside a sweep)")
        for value in ("y:1:1", "w:1:1:1", "y:a:1:1", "y:1:1:x", "y:nan:1:1"):
            self.assertIsNone(vibration.ceiling_value(value), value)
        self.assertEqual(vibration.ceiling_value("x:1.5:11:2200"), ("x", 1.5, 11.0, 2200.0))
        # Every reason the board's stop line may carry, the crate's StopReason's words, is known.
        for reason in ("overspeed", "force_limit", "esc_silent", "ina226_silent", "no_rotation", "supply_high",
                       "supply_low", "current_high", "power_high", "vibration_high", "heartbeat", "watch_thrust",
                       "watch_power", "watch_sound", "watch_speed", "watch_vibration", "trip", "client"):
            self.assertIn(reason, vibration.REASONS)


def fake_experiment_samples(folder, name):
    """A microphone's file's samples in counts, as the analyzer reads them."""
    with open(os.path.join(folder, name), "rb") as file:
        return analyze.read_wav(file.read()).counts(0)


def fake_experiment_samples_of(folder, name):
    """A file's samples, every channel, in counts, as the analyzer reads them."""
    with open(os.path.join(folder, name), "rb") as file:
        return analyze.read_wav(file.read()).samples



def legs_of(series):
    """**A [`analyze.leg_series`] with one leg's points**, the rest empty, as a chart takes it."""
    return {"up": series, "down": [], "unsettled": [], "bounds": []}


def second_run(test):
    """**The second run of [`EveryRunAgainstOneBase`]**, as the class's own analysis read it."""
    return test.experiment(test.second)


class EveryRunAgainstOneBase(Temporary):
    """**Every run against one base** (analysis.md, "Every run against one base"), on three fakes: the
    motor alone as the base, and two propellers set against it -- the first with its top dwell
    unsettled and throttle-limited, its vibration there at the sensor's rail, and a declared mass;
    the second at 15 V against the base's 9 V, its zero moving 1 g between its readings, the setup
    check's warning at Start and a note typed with its escapes -- and a third, analysed apart, each
    speed 3 RPM past its target, its zero moving, a settled dwell at the rail. Who is who first; each
    run named by its propeller and supply; no run set against another, the base alone the
    reference; the composite charts and the common tables at the base's speeds, worked by hand; a
    speed a few RPM past the base's end the same target; the base's supply flagged; the dwells that
    did not settle marked apart; the run's line and its throttle; the propeller's own thrust per
    watt; the range the zeros allow, the run's and the base's; the legs apart; the headlines over
    the range the runs share; the vibration, its rail and the down leg's banner; each run at equal
    thrust; a propeller as the base, at equal thrust, never extrapolated, and the motor alone never
    set against it; and the older folders as they were."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.setup = fake_experiment.Setup(name="base01", kind="baseline", vibration=True, microphones=("bottom",))
        cls.base = fake_experiment.make_experiment(cls.folder, cls.setup)
        cls.first = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            cls.setup, "p08a", 1, kind="propeller", base=cls.base.id, mass_g=3.0, vibration_rail=((1, "up", 5),),
            flags={(1, "up", 5): "unsettled"}))
        cls.second = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            cls.setup, "t09b", 2, kind="propeller", base=cls.base.id, thrust_scale=1.4, power_scale=2.0, sound_db=2.0,
            supply_v=15.0, diameter_mm=110, mass_g=6.0, notes=("15%20V%20from%20a%20charger;%20100%25%20sure",),
            check_warnings=(("base_supply", "the supply is at 14986 mV today and was 8986 mV at the base, over 10 % "
                                            "apart"),), zero_drift_counts=(400, 300)))
        # A third, analysed apart from the report: each speed 3 RPM past its target, so that its top
        # lies just past the base's; its zero moving as the second's; its 4,000 RPM dwell, settled, at
        # the rail.
        cls.third = fake_experiment.make_experiment(cls.folder, a_later_propeller(
            cls.setup, "u12c", 3, kind="propeller", base=cls.base.id, thrust_scale=1.2, speed_offset_rpm=3,
            zero_drift_counts=(400, 300), vibration_rail=((1, "up", 2),)))
        cls.inputs = [cls.first.folder, cls.second.folder, cls.base.folder]
        cls.out = os.path.join(cls.folder, "report")
        cls.status, _ = run_main([*cls.inputs, "--out", cls.out])
        cls.report = report_of(cls.out)
        cls.analysis = analyze.analyze(cls.inputs)
        cls.by_id = {experiment.id: (experiment, outcome) for experiment, outcome in cls.analysis.experiments}
        cls.names = analyze.run_labels([experiment for experiment, _ in cls.analysis.experiments])

    def experiment(self, made):
        return self.by_id[made.id][0]

    def analysed(self, *made):
        """Each of `made` analysed together, {id: experiment}, kept for the class: each analysis is a
        few seconds."""
        key = tuple(each.id for each in made)
        found = type(self).__dict__.get("_analysed", {})
        if key not in found:
            analysis = analyze.analyze([each.folder for each in made])
            found[key] = {experiment.id: experiment for experiment, _ in analysis.experiments}
            type(self)._analysed = found
        return found[key]

    def test_the_check_passes(self):
        self.assertEqual(self.status, analyze.EXIT_PASSED)

    def test_who_is_who_first(self):
        # The table of the runs before the checks: each run's name, its id linked, the propeller, its
        # diameter, both masses, the supply, the firmware, the dwells settled, the top, what ended
        # the climb and the notes as typed.
        headings = [text for level, text in heading_texts(self.report) if level == 2]
        self.assertEqual(headings[:5], ["In short", "The runs", "Experiments",
                                        "The experiments together", "Every run against the base"])
        header, _, rows = table_after(self.report, "## The runs")
        self.assertEqual(header, ["Run", "Experiment", "Propeller", "Diameter (mm)", "Mass (g)", "Weighed (g)",
                                  "Blades", "Material", "Supply (V)", "Firmware", "Settled", "Top reached",
                                  "What ended the climb", "Notes"])
        cells = {held_text(re.fullmatch(r"\[(.+)\]\(#.+\)", row[1]).group(1), in_table=True): row for row in rows}
        first, second, base = cells[self.first.id], cells[self.second.id], cells[self.base.id]
        self.assertEqual(held_text(first[0], in_table=True), "p08a, 100 mm, 9.0 V")
        self.assertEqual(held_text(second[0], in_table=True), "t09b, 110 mm, 15.0 V")
        self.assertEqual(held_text(base[0], in_table=True), "the motor alone, 9.0 V (base01)")
        self.assertEqual(first[3:6], ["100", "3", "3.021"])
        # The weighing far from the declared mass, said so.
        self.assertEqual(second[4:6], ["6", "3.021, 3.0 g under the declared"])
        self.assertEqual((base[2], base[4]), ("none", "–"))
        self.assertEqual([first[8], second[8]], ["8.99", "14.99"])
        # One dwell did not settle: 8 of 9; its top the unsettled dwell's.
        self.assertEqual([first[10], second[10], base[10]], ["8 of 9 (9 planned)", "9 of 9 (9 planned)",
                                                             "9 of 9 (9 planned)"])
        # Its top a dwell that did not settle, said in the cell; a settled top not.
        self.assertTrue(first[11].startswith("7,000 RPM, ") and first[11].endswith(", not settled"), first[11])
        self.assertFalse(second[11].endswith(", not settled"), second[11])
        self.assertEqual(first[12], "its planned top, 7,000 RPM")
        # The note's escapes undone, %20 a space and %25 a percent sign, and the fake's own note after it.
        self.assertTrue(second[13].startswith("`15 V from a charger; 100% sure`; "), second[13])
        self.assertIn("- **Notes:** `15 V from a charger; 100% sure`; ", section_of(self.report,
                                                                                  f"## `{self.second.id}`"))

    def test_each_run_named_by_its_propeller(self):
        # Each label the propeller, its diameter, its supply as the runs' differ, and its name where
        # the propeller's id is not already it; the same propeller twice told apart by its id.
        self.assertEqual(self.names[self.first.id], "p08a, 100 mm, 9.0 V")
        same = analyze.run_labels([self.experiment(self.first), self.experiment(self.base)])
        self.assertEqual(same, {self.first.id: "p08a, 100 mm", self.base.id: "the motor alone (base01)"})
        again = copy.copy(self.experiment(self.first))
        again.id = "again"
        twice = analyze.run_labels([self.experiment(self.first), again])
        self.assertEqual(twice, {self.first.id: f"p08a, 100 mm, {self.first.id}", "again": "p08a, 100 mm, again"})
        # A propeller without an id is called by the run's name, said once.
        unnamed = copy.copy(self.experiment(self.first))
        unnamed.propeller = None
        unnamed.name = "q_tip"
        self.assertEqual(analyze.run_label(unnamed), "q_tip, 100 mm")
        # The experiments table keeps the id, and names the run beside it.
        header, _, rows = table_after(self.report, "## Experiments")
        self.assertEqual(header[:2], ["Experiment", "Run"])
        self.assertEqual({held_text(row[1], in_table=True) for row in rows}, set(self.names.values()))
        # Every legend of the charts together and against the base names the runs so, never by id.
        charts = chart_files(self.out)
        together = [content for name, content in charts.items() if name.startswith("together_")]
        self.assertGreaterEqual(len(together), 10)
        for content in together:
            texts = [element.text for element in ElementTree.fromstring(content.encode("utf-8")).iter(
                "{http://www.w3.org/2000/svg}text")]
            self.assertTrue(any(text in (self.names[self.first.id], self.names[self.second.id]) for text in texts))
            self.assertFalse(any(text in (self.first.id, self.second.id) for text in texts))

    def test_no_run_set_against_another(self):
        # The base alone is the reference: no section or table names one run against the other.
        section = section_of(self.report, "## Every run against the base")
        self.assertIn("No run is set against another: the base alone is the reference, and to set one run against "
                      "another, make that one the base (`--base`) and analyse the two.", section)
        _, compared = csv_rows(self.out, "comparisons.csv")
        self.assertEqual({row["base"] for row in compared}, {self.base.id})
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            together = json.load(file)["against_base"]
        self.assertEqual(together, [{"base": self.base.id, "runs": [self.first.id, self.second.id]}])

    def test_the_composite_charts(self):
        # The plain quantities with the base beside them, then each run's delta at equal speed, the
        # propeller's own g/W against the motor alone, the levels a panel per microphone and their
        # mean, and the vibration a panel per axis; no chart at equal thrust against the motor alone.
        section = section_of(self.report, "## Every run against the base")
        kinds = [re.sub(r"^charts/together_[0-9]{2,}_", "", link) for link in image_links(section)]
        self.assertEqual(kinds, ["thrust_against_speed.svg", "power_against_speed.svg", "level_against_speed.svg",
                                 "vibration_against_speed.svg", "delta_thrust_against_speed.svg",
                                 "delta_power_against_speed.svg", "delta_less_idle_against_speed.svg",
                                 "propeller_grams_per_watt.svg", "delta_level_against_speed.svg",
                                 "delta_vibration_against_speed.svg"])
        base = self.experiment(self.base)
        figures, _ = kept_figures(self, analyze.against_base_markdown, self.analysis, analyze.Charts(), self.names)
        self.assertEqual(len(figures), 10)
        # The delta of power: each run's up leg and down leg apart, in its colour, the base's 0 dotted
        # first; each value the run's power less the base's interpolated at its speed, worked here.
        lines = figures[5].axes[0].lines
        self.assertEqual(list(lines[0].get_ydata()), [0.0, 0.0])
        base_points = analyze.settled_along(base, "rpm", analyze.load_of(base, "power_w"))
        second = self.experiment(self.second)
        drawn = [line for line in lines[1:] if line.get_color() == analyze.SERIES[1]]
        self.assertEqual([line.get_linestyle() for line in drawn], ["-", "--"])
        for line, leg in zip(drawn, ("up", "down")):
            points = sorted(analyze.settled_along(second, "rpm", analyze.load_of(second, "power_w"), leg))
            expected = [value - analyze.interpolation(base_points, x)[0] for _, x, value, _, _ in points]
            numpy.testing.assert_allclose(line.get_ydata(), expected, rtol=0, atol=1e-9)
        # The propeller's own thrust per watt: each run's thrust over its power less idle less the
        # base's at its speed, worked here.
        base_less_idle = analyze.settled_along(base, "rpm", analyze.load_of(base, "power_less_idle_w"))
        drawn = [line for line in figures[7].axes[0].lines if line.get_color() == analyze.SERIES[1]]
        self.assertEqual(len(drawn), 2)
        for line, leg in zip(drawn, ("up", "down")):
            thrusts = sorted(analyze.settled_along(second, "rpm", analyze.load_of(second, "thrust_g"), leg))
            less_idle = {target: value for target, _, value, _, _ in
                         analyze.settled_along(second, "rpm", analyze.load_of(second, "power_less_idle_w"), leg)}
            expected = [thrust / (less_idle[target] - analyze.interpolation(base_less_idle, x)[0])
                        for target, x, thrust, _, _ in thrusts]
            numpy.testing.assert_allclose(line.get_ydata(), expected, rtol=1e-12, atol=0)
        # The level's panels, the bottom microphone's and their mean, sharing the y axis.
        self.assertEqual([axes.get_title() for axes in figures[8].axes], ["bottom", "the microphones' mean"])
        # The vibration's three panels; the first run's rail ringed, a lower bound.
        self.assertEqual([axes.get_title() for axes in figures[3].axes], ["x", "y", "z"])
        markers = [line.get_marker() for line in figures[3].axes[1].lines]
        self.assertIn("^", markers)
        legend = [text.get_text() for text in figures[3].axes[-1].get_legend().get_texts()]
        self.assertIn("at the rail: a lower bound", legend)
        self.assertIn("did not settle: unsettled or aborted", legend)

    def test_the_common_tables(self):
        # A row per settled point of the base, a column per run, each run's value between its own two
        # settled points nearest in speed, its leg's mark after it, and the base's own beside it.
        section = section_of(self.report, "## Every run against the base")
        header, _, rows = table_after(section, "**Δ electrical power at the base's speeds (W).** Each run's electrical "
                                               "power less the base's, the base's own beside it.")
        self.assertEqual(header, ["Base's point (RPM)", "Its leg", "Speed (RPM)", "Base",
                                  analyze.literal(self.names[self.first.id], in_table=True),
                                  analyze.literal(self.names[self.second.id], in_table=True)])
        base = self.experiment(self.base)
        second = self.experiment(self.second)
        base_power = {target: value for target, _, value, _, _ in
                      analyze.settled_along(base, "rpm", analyze.load_of(base, "power_w"))}
        legs = analyze.target_legs(base)
        for row in rows:
            target = float(row[0])
            self.assertEqual(row[1], legs[target])
            value, below, above = analyze.run_at(second, "rpm", analyze.load_of(second, "power_w"),
                                                 float(row[2].replace(",", "")))
            # The same grid: each run's point at the base's very speed, its own leg's mark.
            self.assertEqual(row[5], f"{value - base_power[target]:+.2f} {analyze.LEG_MARKS[legs[target]]}")
        # The first run's top did not settle: its column a dash at 7,000 RPM, never extrapolated.
        self.assertEqual([row[4] for row in rows if row[0] == "7000"], ["–"])
        # The thrust with the range its zeros allow, for the run whose zero moved alone.
        _, _, rows = table_after(section, "**Thrust at the base's speeds (g).** Each run's thrust from the zero line, "
                                          "with the range its zeros allow where the zero moved by more than 0.1 g; the "
                                          "base's own beside it so.")
        self.assertTrue(all(re.fullmatch(r"[0-9.]+ \([0-9.]+ to [0-9.]+\) [↑↓↕]", row[5]) for row in rows), rows)
        self.assertFalse(any("(" in row[4] for row in rows))

    def test_a_base_whose_supply_differs(self):
        # Flagged beside the base in the experiments table, said in a sentence under "Against the
        # base", and the setup check's warning in the run's events.
        _, _, rows = table_after(self.report, "## Experiments")
        bases = {held_text(re.fullmatch(r"\[(.+)\]\(#.+\)", row[0]).group(1), in_table=True): row[-1] for row in rows}
        # The base named as the table of the runs names it, its id beside.
        named = analyze.literal(self.names[self.base.id], in_table=True)
        self.assertEqual(bases[self.second.id], f"{named}, `{self.base.id}` (here); ✗ its supply 8.99 V, this run's "
                                                "14.99 V")
        self.assertEqual(bases[self.first.id], f"{named}, `{self.base.id}` (here)")
        section = section_of(section_of(self.report, f"## `{self.second.id}`"), "### Against the base")
        base_idle = analyze.idle_draw_w(self.experiment(self.base))
        own_idle = analyze.idle_draw_w(self.experiment(self.second))
        self.assertIn(f"The base ran at 8.99 V and this run at 14.99 V, more than 10 % apart, past what the board's "
                      f"setup check warns of: the ESC's idle draw was {base_idle:.3f} W at the base's voltage and "
                      f"{own_idle:.3f} W at this run's", section)
        # The fake's idle current, 50 mA, at each supply sagging under it.
        self.assertAlmostEqual(own_idle / base_idle, (15.0 - 0.006) / (9.0 - 0.006), delta=0.01)
        self.assertNotIn("The base ran at", section_of(self.report, f"## `{self.first.id}`"))
        events = section_of(section_of(self.report, f"## `{self.second.id}`"), "### Events")
        self.assertIn("| `reply` | `browser1` | `check level=warning code=base_supply text=the supply is at 14986 mV "
                      "today and was 8986 mV at the base, over 10 % apart` |", events)
        self.assertEqual(analyze.base_supply_apart(self.experiment(self.first), self.experiment(self.base))[2], False)

    def test_the_dwells_that_did_not_settle(self):
        # Their own mark in the charts against speed, never a point of a leg's line, named in the
        # legend and the caption; the run's line counts and names them, with the throttle's ceiling;
        # the loudest point names a louder one.
        experiment = self.experiment(self.first)
        groups = analyze.chart_groups(experiment, "thrust_g")
        figures, _ = kept_figures(self, analyze.chart_against_speed, groups, "Thrust (g)", False, analyze.SVG)
        lines = figures[0].axes[0].lines
        unsettled = [row for row in experiment.rows if "unsettled" in row.flags][0]
        top = analyze.chart_value(unsettled, "thrust_g", experiment)
        up_line = [line for line in lines if line.get_linestyle() == "-" and line.get_marker() == "o"][0]
        self.assertNotIn(top, list(up_line.get_ydata()))
        crosses = [line for line in lines if line.get_marker() == "x"]
        self.assertEqual([list(line.get_ydata()) for line in crosses], [[top]])
        self.assertEqual(crosses[0].get_color(), analyze.sweep_colour(1))
        labels = [text.get_text() for text in figures[0].axes[0].get_legend().get_texts()]
        self.assertIn("did not settle: unsettled or aborted", labels)
        section = section_of(self.report, f"## `{self.first.id}`")
        self.assertIn("A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.",
                      section_of(section, "### Against speed"))
        summary = analyze.run_summary(experiment)
        throttle = summary["not_settled"][0]["throttle"]
        # The fake's throttle steady over the dwell, below the ceiling config.json gives: said so.
        self.assertIn(f"**The run:** 8 of the 9 dwells recorded settled, of 9 planned; 1 did not, aimed at 7,000 RPM "
                      f"and reaching 7,000 RPM; throttle-limited, the throttle ceiling {summary['throttle_ceiling']} of "
                      f"1999 at the run's voltage, the throttle over it {throttle:,.0f} on average and {throttle:,.0f} "
                      "at most (a greatest below it where the throttle never reached the ceiling config.json gives at "
                      "the run's voltage)", section)
        self.assertIn("the top reached 7,000 RPM", section)
        self.assertIn(", a dwell that did not settle; the climb ended: its planned top, 7,000 RPM.", section)
        loudest = section_of(section, "### The loudest point")
        self.assertIn("- **Louder, not settled:** `sweep 1, up leg, point 5 (7000 RPM)`, 7,000 RPM measured, "
                      "`unsettled, throttle_limited`: bottom ", loudest)
        # Two points in a row unsettled turn the up leg, which the board gives no event of its own: on
        # a copy read again, as the class's own is every test's.
        self.assertEqual(analyze.climb_ends(experiment), [(1, 1, "its planned top, 7,000 RPM")])
        experiment = analyze.analyze([self.first.folder]).experiments[0][0]
        for row in experiment.rows:
            if row.kind == "dwell" and row.leg == "up" and row.index in (4, 5):
                row.flags = ["unsettled"]
        self.assertEqual(analyze.climb_ends(experiment), [(1, 1, "two points in a row unsettled, the last at 7,000 "
                                                                 "RPM")])
        # A rule that turned the leg, in the analyzer's own words, its speed with a thousands separator.
        experiment.events = list(experiment.events) + [
            {"time_us": "1", "client": "", "kind": "event",
             "text": "event time_us=1 kind=power text=sweep 1 of 1: the soft power limit reached at 11200 RPM: the up "
                     "leg turns"}]
        self.assertEqual(analyze.climb_ends(experiment), [(1, 1, "the soft power limit reached at 11,200 RPM")])

    def test_the_propeller_s_own_thrust_per_watt(self):
        # Against the motor alone, the thrust over its power less idle less the base's: in its own
        # column, worked here from deltas.csv, and in analysis.json; none against a propeller.
        _, deltas = csv_rows(self.out, "deltas.csv")
        by_point = {}
        for row in deltas:
            if row["experiment"] == self.first.id:
                by_point.setdefault(float(row["target_rpm"]), {})[row["quantity"]] = row
        section = section_of(section_of(self.report, f"## `{self.first.id}`"), "### Against the base")
        header, _, rows = table_after(section, "### Against the base")
        column = header.index("Thrust ÷ Δ less idle (g/W)")
        checked = 0
        for row in rows:
            entries = by_point[float(row[0])]
            if entries["power_less_idle_w"]["note"] == "no_base":
                continue
            share = float(entries["thrust_g"]["value"]) / float(entries["power_less_idle_w"]["delta"])
            self.assertEqual(row[column], f"{share:.2f}")
            checked += 1
        self.assertEqual(checked, 8)
        self.assertIn("Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and "
                      "it also carries the load's own losses in the motor's windings and the ESC", section)
        louder = section_of(section_of(self.report, f"## `{self.first.id}`"), "### Which is louder")
        self.assertIn("| Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |", louder)
        self.assertNotIn("Δ g/W less idle at equal speed", louder)
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            documents = {entry["summary"]["experiment"]: entry for entry in json.load(file)["experiments"]}
        shares = documents[self.first.id]["propeller_shares"]
        self.assertEqual(len(shares), 8)
        self.assertEqual(documents[self.base.id]["propeller_shares"], [])
        # Against a propeller, none: the two g/W are set side by side instead.
        self.assertEqual(analyze.propeller_shares(self.experiment(self.second), self.experiment(self.first)), [])

    def test_the_range_the_zeros_allow(self):
        # Each dwell's thrust against the zero before alone and against the zero after alone, worked
        # here from the zeros' cell means, where the zero moved by more than 0.1 g between them; the
        # zero line's thrust between the two; each point's the mean of its dwells'.
        second = self.experiment(self.second)
        counts_per_gram = second.parameter("counts_per_gram")
        zeros = sorted((row for row in second.rows if row.kind.startswith("zero")), key=lambda row: row.start_us)
        worked = {}
        for row in second.rows:
            if row.kind != "dwell":
                continue
            before = [zero for zero in zeros if zero.start_us < row.start_us][-1]
            after = [zero for zero in zeros if zero.start_us > row.start_us][0]
            ends = sorted(((before.recomputed["cell_mean"] - row.recomputed["cell_mean"]) / counts_per_gram,
                           (after.recomputed["cell_mean"] - row.recomputed["cell_mean"]) / counts_per_gram))
            self.assertGreater(ends[1] - ends[0], analyze.ZERO_DRIFT_G)
            found = analyze.dwell_zero_range(row)
            self.assertAlmostEqual(found[0], ends[0], delta=1e-9)
            self.assertAlmostEqual(found[1], ends[1], delta=1e-9)
            thrust = analyze.chart_value(row, "thrust_g", second)
            self.assertTrue(ends[0] <= thrust <= ends[1])
            if analyze.is_settled(row):
                worked.setdefault(row.target_rpm, []).append(ends)
        ranges = analyze.zero_ranges(second)
        self.assertEqual(set(ranges), set(worked))
        for target, found in worked.items():
            self.assertAlmostEqual(ranges[target][0], sum(low for low, _ in found) / len(found), delta=1e-9)
            self.assertAlmostEqual(ranges[target][1], sum(high for _, high in found) / len(found), delta=1e-9)
        # A run whose zeros held has none.
        self.assertEqual(analyze.zero_ranges(self.experiment(self.first)), {})
        # Against the base: the thrust with its range, and the delta with the base's taken off, the
        # base's zero held here, so the delta's range is the thrust's less the base's value.
        section = section_of(section_of(self.report, f"## `{self.second.id}`"), "### Against the base")
        header, _, rows = table_after(section, "### Against the base")
        base_thrusts = {target: value for target, _, value in analyze.settled_points(self.experiment(self.base),
                                                                                     "thrust_g")}
        thrusts = {target: value for target, _, value in analyze.settled_points(second, "thrust_g")}
        for row in rows:
            target = float(row[0])
            low, high = ranges[target]
            places = analyze.uncertain_places((high - low) / 2.0, 2)
            self.assertEqual(row[header.index("Thrust (g)")],
                             f"{thrusts[target]:.{places}f} ({low:.{places}f} to {high:.{places}f})")
            base_value = base_thrusts[target]
            self.assertEqual(row[header.index("Δ thrust (g)")],
                             f"{thrusts[target] - base_value:.{places}f} ({low - base_value:.{places}f} to "
                             f"{high - base_value:.{places}f})")
        self.assertIn("a thrust is given with, in brackets, the least and the greatest its zeros allow", section)
        # The propeller's own g/W moved with its thrust, over the delta of power less idle the zero leaves.
        for target, _, _, delta, share in analyze.propeller_shares(second, self.experiment(self.base)):
            low, high = ranges[target]
            row = [row for row in rows if float(row[0]) == target][0]
            self.assertEqual(row[header.index("Thrust ÷ Δ less idle (g/W)")],
                             analyze.ranged_cell(share, low / delta, high / delta, 2))
        # The same in Which is louder's points, and at the loudest point and in the vibration's table.
        louder = section_of(section_of(self.report, f"## `{self.second.id}`"), "### Which is louder")
        header, _, rows = table_after(louder, "<summary>Each point against the base: 9 rows</summary>")
        for row in rows:
            low, high = ranges[float(row[0])]
            self.assertEqual(row[header.index("Thrust (g)")], analyze.ranged_cell(thrusts[float(row[0])], low, high, 2))
        loudest = section_of(section_of(self.report, f"## `{self.second.id}`"), "### The loudest point")
        self.assertRegex(loudest, r"- \*\*Loads:\*\* thrust [0-9.]+ \([0-9.]+ to [0-9.]+\) g by the zeros either side;")
        vibration = section_of(section_of(self.report, f"## `{self.second.id}`"), "### Vibration")
        header, _, rows = table_after(vibration, "<summary>The vibration of each dwell: 9 rows</summary>")
        cells = {held_text(row[0], in_table=True): row for row in rows}
        dwell = [row for row in second.rows if row.label == SECOND_POINT][0]
        self.assertEqual(cells[SECOND_POINT][header.index("Thrust (g)")],
                         analyze.ranged_cell(analyze.chart_value(dwell, "thrust_g", second),
                                             *analyze.dwell_zero_range(dwell), 2))
        # Each dwell's own in the dwells' table, its g/W moved by the same share as its thrust.
        dwells = section_of(section_of(self.report, f"## `{self.second.id}`"), "### The dwells and the silences")
        header, _, rows = table_after(dwells, "### The dwells and the silences")
        cells = {held_text(row[0], in_table=True): row for row in rows}
        dwell = [row for row in second.rows if row.label == SECOND_POINT][0]
        low, high = analyze.dwell_zero_range(dwell)
        thrust = analyze.chart_value(dwell, "thrust_g", second)
        places = analyze.uncertain_places((high - low) / 2.0, 3)
        self.assertEqual(cells[SECOND_POINT][header.index("Thrust (g)")],
                         f"{thrust:.{places}f} ({low:.{places}f} to {high:.{places}f})")
        grams = dwell.derived["grams_per_watt"]
        grams_low, grams_high = grams * low / thrust, grams * high / thrust
        places = analyze.uncertain_places((grams_high - grams_low) / 2.0, 3)
        self.assertEqual(cells[SECOND_POINT][header.index("g/W less idle")],
                         f"{grams:.{places}f} ({grams_low:.{places}f} to {grams_high:.{places}f})")
        # The rule's numbers: one significant digit of half the width, rounded to it first, never
        # more than asked; no -0.0; a delta's and a percentage's ranges at the corners.
        self.assertEqual([analyze.uncertain_places(half, 2) for half in (0.78, 0.06, 1.5, 0.004, None)], [1, 2, 0, 2, 2])
        self.assertEqual([analyze.uncertain_places(half, 3) for half in (0.0977, 0.0098, 0.96)], [1, 2, 0])
        self.assertEqual(analyze.ranged_cell(7.447, 6.11, 7.67), "7.4 (6.1 to 7.7)")
        self.assertEqual(analyze.ranged_cell(2.9512, 2.8535, 3.0489, 2), "3.0 (2.9 to 3.0)")
        self.assertEqual(analyze.ranged_cell(0.93, 0.926, 0.934), "0.93")
        self.assertEqual(analyze.ranged_cell(14.494), "14.49")
        self.assertEqual(analyze.ranged_cell(-0.016, -0.4, 0.02, 2), "0.0 (-0.4 to 0.0)")
        self.assertEqual(analyze.ranged_cell(5.0, 4.0, None, 1, signed=True), "+5 (+4 to …)")
        self.assertEqual(analyze.number_text(-0.004, 2, signed=True), "0.00")
        numpy.testing.assert_allclose(analyze.delta_range(7.4, (6.1, 7.7), 0.0, (-0.4, 0.0)), (6.1, 8.1), rtol=0,
                                      atol=1e-12)
        self.assertIsNone(analyze.delta_range(7.4, None, 0.0, None))
        low, high = analyze.percent_range(4.0, (3.4, 4.1), 7.45, (6.11, 7.67))
        self.assertAlmostEqual(low, 100.0 * (3.4 - 7.67) / 7.67, delta=1e-9)
        self.assertAlmostEqual(high, 100.0 * (4.1 - 6.11) / 6.11, delta=1e-9)

    def test_the_legs_apart(self):
        # One sweep, its down leg offset: no speed on both legs, said in the run's line and the
        # section; each leg its own line; the common tables mark each value's leg.
        first = self.experiment(self.first)
        self.assertEqual(set(analyze.target_legs(first).values()), {"up", "down"})
        self.assertFalse(analyze.both_legs_measured(first))
        self.assertIn("No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's "
                      "own effect", section_of(self.report, f"## `{self.first.id}`"))
        series = analyze.leg_series(first, "rpm", analyze.load_of(first, "thrust_g"))
        self.assertEqual([round(x) for x, _ in series["up"]], [3000, 4000, 5000, 6000])
        self.assertEqual([round(x) for x, _ in series["down"]], [3500, 4500, 5500, 6500])
        self.assertEqual([round(x) for x, _ in series["unsettled"]], [7000])
        # The marks: a point's own leg near it, one of each between two legs apart.
        legs = {3000.0: "up", 3500.0: "down", 4000.0: "up"}
        self.assertEqual(analyze.leg_mark(legs, (3000.0, 3000.0), (3500.0, 3500.0), 3010.0), "↑")
        self.assertEqual(analyze.leg_mark(legs, (3000.0, 3000.0), (3500.0, 3500.0), 3250.0), "↕")
        self.assertEqual(analyze.leg_mark(legs, (3500.0, 3500.0), (4000.0, 4000.0), 3499.0), "↓")
        # A run that measured its targets on both legs: each such point pooled, both its legs.
        both = fake_experiment.make_experiment(os.path.join(self.folder, "both_legs"), dataclasses.replace(
            self.setup, name="p20b", kind="propeller", down_offset_rpm=0, vibration=False))
        experiment = analyze.analyze([both.folder]).experiments[0][0]
        self.assertTrue(analyze.both_legs_measured(experiment))
        self.assertEqual(analyze.target_legs(experiment)[4000.0], "both")
        self.assertEqual(analyze.leg_mark(analyze.target_legs(experiment), (4000.0, 4000.0), (5000.0, 5000.0),
                                          4000.0), "↕")

    def test_the_headlines_over_the_range_the_runs_share(self):
        # Each run's headline over the speeds every run against the base reached, not over its own.
        third = fake_experiment.make_experiment(os.path.join(self.folder, "short"), a_later_propeller(
            self.setup, "s05c", 3, kind="propeller", base=self.base.id, top_rpm=5000, vibration=False))
        analysis = analyze.analyze([self.first.folder, third.folder, self.base.folder])
        outcomes = {experiment.id: outcome for experiment, outcome in analysis.experiments}
        shared = outcomes[self.first.id]["comparison"]["shared"]["rpm"]
        self.assertEqual((round(shared["low"]), round(shared["high"]), shared["runs"]), (3000, 5000, 2))
        own = outcomes[self.first.id]["comparison"]["headlines"]["rpm"]["words"]
        self.assertTrue(own.startswith("At equal speed (3,000 to 6,500 RPM, 8 points): "), own)
        self.assertTrue(shared["headline"]["words"].startswith("At equal speed (3,000 to 5,000 RPM, 5 points): "))
        section = analyze.comparison_markdown(analysis.experiments[0][0], outcomes[self.first.id],
                                              analysis.experiments[2][0])
        self.assertIn("- Over the range of speed the 2 runs against this base share, each end widened by 1 %, so that "
                      "their headlines read alike. At equal speed (3,000 to 5,000 RPM, 5 points): ", section)
        self.assertNotIn("6,500 RPM, 8 points", section.split("Every verdict")[0])
        # The table of every verdict keeps the run's own range, and says so.
        self.assertIn("along this run's own range, not the range the runs against the base share", section)
        # Where the runs share no range, the run's own headline, said so, not a line without one.
        alone = copy.deepcopy(outcomes[self.first.id])
        alone["comparison"]["shared"]["rpm"] = {"low": None, "high": None, "runs": 2, "headline": None}
        section = analyze.comparison_markdown(analysis.experiments[0][0], alone, analysis.experiments[2][0])
        self.assertIn(f"- The 2 runs against this base share no range of speed, so this run's headline at equal speed "
                      f"is over its own range alone, not set beside theirs. {own}", section)
        # The verdict judged again over the range: the deltas within it alone.
        rows = [row for row in outcomes[self.first.id]["comparison"]["rows"]
                if (row["axis"], row["quantity"], row["position"]) == ("rpm", "a_weighted_db", "mean")
                and 3000 - 1 <= row["x"] <= 5000 + 1]
        verdict = analyze.verdict_of(analyze.restricted_comparison(outcomes[self.first.id]["comparison"], "rpm",
                                                                   shared["low"], shared["high"]),
                                     "rpm", "a_weighted_db", "mean")
        self.assertAlmostEqual(verdict["mean_delta"], sum(row["delta"] for row in rows) / len(rows), delta=1e-12)
        # A point within 1 % beyond an end counts in, as one target measured by two runs lands a few RPM
        # apart; one further out does not.
        comparison = outcomes[self.first.id]["comparison"]
        for high, points in ((4960.0, 5), (4940.0, 4)):
            narrowed = analyze.restricted_comparison(comparison, "rpm", shared["low"], high)
            self.assertEqual(analyze.verdict_of(narrowed, "rpm", "a_weighted_db", "mean")["points"], points, high)
        # A base with one run: no shared range.
        alone = analyze.analyze([self.first.folder, self.base.folder])
        self.assertNotIn("shared", alone.experiments[0][1]["comparison"])

    def test_the_vibration(self):
        # Each axis's RMS against speed and thrust, the share of each dwell's samples at the rail
        # worked here from its file, ≥ before a clipped value, and its section.
        first = self.experiment(self.first)
        dwell = [row for row in first.rows if row.kind == "dwell" and (row.sweep, row.leg, row.index) == (1, "up", 5)][0]
        samples = fake_experiment_samples_of(self.first.folder, "vibration/sweep1_up_05.wav")
        rail = int(numpy.sum((samples[:, 1] <= -32_767) | (samples[:, 1] >= 32_767)))
        self.assertGreater(rail, 0)
        self.assertEqual((dwell.derived["vibration_y_rail"], dwell.derived["vibration_x_rail"]), (rail, 0))
        self.assertEqual(dwell.derived["vibration_samples"], len(samples))
        share = 100.0 * rail / len(samples)
        self.assertEqual(analyze.rail_shares(first, dwell), {"y": share})
        section = section_of(section_of(self.report, f"## `{self.first.id}`"), "### Vibration")
        self.assertIn(f"{share:.1f} % of its samples at the rail, so at least that", section)
        self.assertIn("1 dwell of 9 reached the rail: `sweep 1, up leg, point 5 (7000 RPM)`.", section)
        _, _, rows = table_after(section, "<summary>The vibration of each dwell: 9 rows</summary>")
        clipped = [row for row in rows if row[0] == "`sweep 1, up leg, point 5 (7000 RPM)`"][0]
        y_mg = analyze.chart_value(dwell, "vibration_y_mg", first)
        self.assertEqual(clipped[3:7], [f"{analyze.chart_value(dwell, 'vibration_x_mg', first):,.0f}",
                                        f"≥ {y_mg:,.0f}", f"{analyze.chart_value(dwell, 'vibration_z_mg', first):,.0f}",
                                        f"y {share:.1f}"])
        kinds = [re.sub(r"^charts/.*_[0-9]{2,}_", "", link) for link in image_links(section)]
        self.assertEqual(kinds, ["vibration_against_speed.svg", "vibration_against_thrust.svg"])
        self.assertIn("No dwell reached the rail.", section_of(section_of(self.report, f"## `{self.second.id}`"),
                                                               "### Vibration"))
        # A down leg shaking past twice its up leg is said, once, as a banner.
        self.assertEqual(analyze.down_leg_shakes(first), [])
        self.assertEqual(analyze.share_words(0.016), "0.02")
        self.assertEqual(analyze.share_words(0.004), "< 0.01")

    def test_a_propeller_as_the_base(self):
        # Two propellers against the first: at equal speed and at equal thrust, each run's power at the
        # base's thrusts interpolated along its own, never extrapolated; the column "At equal thrust"
        # filled; no propeller's own g/W.
        folder = os.path.join(self.folder, "propeller_base")
        stronger = fake_experiment.make_experiment(folder, a_later_propeller(
            self.setup, "q10a", 3, kind="propeller", base=self.first.id, thrust_scale=1.2, power_scale=0.9,
            vibration=False))
        weaker = fake_experiment.make_experiment(folder, a_later_propeller(
            self.setup, "q11b", 4, kind="propeller", base=self.first.id, thrust_scale=0.8, vibration=False))
        out = os.path.join(folder, "report")
        # The motor alone among the inputs, --base naming the first propeller: never set against it.
        status, _ = run_main([stronger.folder, weaker.folder, self.first.folder, self.base.folder, "--base",
                              self.first.id, "--out", out])
        self.assertEqual(status, analyze.EXIT_PASSED)
        report = report_of(out)
        header, _, rows = table_after(report, "## Experiments")
        self.assertEqual(header[-1], "At equal thrust")
        self.assertRegex(rows[0][-1], r"^[+-]?[0-9.]+ dB\(A\), -[0-9.]+ % W$")
        bases = {held_text(re.fullmatch(r"\[(.+)\]\(#.+\)", row[0]).group(1), in_table=True): row[-2] for row in rows}
        self.assertEqual(bases[self.base.id], "")
        self.assertIn(f"- **Base:** none: the motor alone is not set against the propeller given with `--base`, "
                      f"`{self.first.id}`, as it makes no thrust to compare", section_of(report, f"## `{self.base.id}`"))
        analysis = analyze.analyze([stronger.folder, self.first.folder, self.base.folder], base=self.first.id)
        by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
        self.assertIsNone(by_id[self.base.id].base_experiment)
        self.assertIs(by_id[stronger.id].base_experiment, by_id[self.first.id])
        section = section_of(report, "## Every run against the base")
        # The two propellers alone are the runs; the motor alone named as left out.
        self.assertIn("The motor alone, `the motor alone (base01)`, is not set against this propeller", section)
        header, _, _ = table_after(section, "**Δ electrical power at the base's speeds (W).** Each run's electrical "
                                            "power less the base's, the base's own beside it.")
        self.assertEqual(len(header), 6)
        kinds = [re.sub(r"^charts/together_[0-9]{2,}_", "", link) for link in image_links(section)]
        self.assertIn("delta_power_at_equal_thrust.svg", kinds)
        self.assertIn("delta_grams_per_watt_against_speed.svg", kinds)
        self.assertNotIn("propeller_grams_per_watt.svg", kinds)
        title = "**Δ electrical power at the base's thrusts (%).**"
        header, _, rows = table_after(section, f"{title} Each run's electrical power at equal thrust against the "
                                               "base's, in %, with the range both runs' zeros allow, the base's thrust "
                                               "and the run's own each moved to the ends of theirs; the base's column "
                                               "its own, in W.")
        analysis = analyze.analyze([stronger.folder, weaker.folder, self.first.folder])
        by_id = {experiment.id: experiment for experiment, _ in analysis.experiments}
        base = by_id[self.first.id]
        run = by_id[weaker.id]
        # The base's own thrust and power at each of its points, by target: the row's thrust is printed
        # to a tenth, the arithmetic takes it whole.
        base_points = {target: (x, value) for target, x, value, _, _ in
                       analyze.settled_along(base, "thrust_g", analyze.load_of(base, "power_w"))}
        base_power = {target: value for target, (_, value) in base_points.items()}
        run_points = sorted(analyze.settled_along(run, "thrust_g", analyze.load_of(run, "power_w")))
        thrusts = [x for _, x, _, _, _ in run_points]
        checked = 0
        for row in rows:
            x = base_points[float(row[0])][0]
            cell_text = row[5]
            if x < min(thrusts) or x > max(thrusts):
                # Outside the run's thrusts: nothing extrapolated.
                self.assertEqual(cell_text, "–", x)
                continue
            # The run walked by its targets, the one stretch holding x, worked here by hand.
            for first, second in zip(run_points, run_points[1:]):
                if first[1] <= x <= second[1]:
                    value = first[2] + (x - first[1]) / (second[1] - first[1]) * (second[2] - first[2])
                    break
            expected = 100.0 * (value - base_power[float(row[0])]) / base_power[float(row[0])]
            self.assertEqual(cell_text.split(" ")[0], f"{expected:+.1f}")
            checked += 1
        self.assertGreater(checked, 3)
        self.assertTrue(any(row[5] == "–" for row in rows))
        # No propeller's own g/W against a propeller: the first itself, against the motor alone by its
        # own config.json, has it in its section.
        for made in (stronger, weaker):
            self.assertNotIn("Thrust ÷ Δ less idle", section_of(report, f"## `{made.id}`"))
        self.assertNotIn("Thrust ÷ Δ less idle", section)

    def test_a_speed_a_few_rpm_past_the_end(self):
        # The third run's speeds sit 3 RPM past its targets: its top, 7,003 RPM, lies past the base's
        # 7,000 by less than 1 %, the same target measured again, and is set against that point's own
        # value -- in deltas.csv's numbers, the comparisons, the propeller's own g/W, a delta drawn and
        # the tables at the base's speeds -- where 1 % further out nothing is.
        found = self.analysed(self.third, self.base)
        third, base = found[self.third.id], found[self.base.id]
        top = [x for target, x, _, _, _ in analyze.settled_along(third, "rpm", analyze.load_of(third, "rpm"))
               if target == 7000.0][0]
        self.assertAlmostEqual(top, 7003.0, delta=0.01)
        base_thrusts = {target: value for target, _, value in analyze.settled_points(base, "thrust_g")}
        entries = [entry for entry in analyze.base_deltas(third, base)
                   if entry["target_rpm"] == 7000.0 and entry["quantity"] == "thrust_g"]
        self.assertEqual([entry["note"] for entry in entries], [""])
        self.assertEqual(entries[0]["base_value"], base_thrusts[7000.0])
        analysis = analyze.analyze([self.third.folder, self.base.folder])
        outcome = [outcome for experiment, outcome in analysis.experiments if experiment.id == self.third.id][0]
        rows = [row for row in outcome["comparison"]["rows"] if row["axis"] == "rpm" and row["target_rpm"] == 7000.0
                and row["quantity"] == "a_weighted_db" and row["position"] == analyze.MEAN_POSITION]
        self.assertEqual(len(rows), 1)
        self.assertIsNotNone(rows[0]["base_value"])
        shares = {target: share for target, _, _, _, share in analyze.propeller_shares(third, base)}
        self.assertIsNotNone(shares[7000.0])
        base_power = {target: value for target, _, value, _, _ in
                      analyze.settled_along(base, "rpm", analyze.load_of(base, "power_w"))}
        transform = analyze.base_transform(base, "rpm", analyze.load_of(base, "power_w"), "delta")
        self.assertEqual(transform(top, 10.0), 10.0 - base_power[7000.0])
        self.assertIsNone(transform(7000.0 * 1.0101, 10.0))
        # The run at the base's 3,000 RPM, 3 RPM below its own first point: that point's own value.
        third_power = {target: value for target, _, value, _, _ in
                       analyze.settled_along(third, "rpm", analyze.load_of(third, "power_w"))}
        self.assertEqual(analyze.run_at(third, "rpm", analyze.load_of(third, "power_w"), 3000.0)[0], third_power[3000.0])
        markdown = analyze.common_tables_markdown(base, [third], analyze.run_labels([third, base]), ["bottom"])
        _, _, rows = table_after(markdown, "**Δ electrical power at the base's speeds (W).** Each run's electrical "
                                           "power less the base's, the base's own beside it.")
        cells = {row[0]: row[4] for row in rows}
        self.assertEqual(cells["3000"], f"{third_power[3000.0] - base_power[3000.0]:+.2f} ↑")
        # At the base's 7,000 RPM, between its own 6,503 and 7,003, within 1 % of the up leg's top: by hand.
        speeds = {target: x for target, x, _, _, _ in analyze.settled_along(third, "rpm", analyze.load_of(third, "rpm"))}
        value = third_power[6500.0] + (7000.0 - speeds[6500.0]) / (speeds[7000.0] - speeds[6500.0]) * (
            third_power[7000.0] - third_power[6500.0])
        self.assertEqual(cells["7000"], f"{value - base_power[7000.0]:+.2f} ↑")

    def test_the_common_tables_worked_by_hand(self):
        # At the base's 3,500 RPM the third run lies between its own 3,003 and 3,503 RPM points: each
        # cell its value there, interpolated by hand, its thrust's range the two points' interpolated
        # alike, the share over the delta of power less idle, the level less the base's, the largest
        # axis's vibration, ≥ beside a dwell at the rail.
        found = self.analysed(self.first, self.third, self.base)
        first, third, base = found[self.first.id], found[self.third.id], found[self.base.id]
        labels = analyze.run_labels([first, third, base])
        markdown = analyze.common_tables_markdown(base, [first, third], labels, ["bottom"])

        def by_target(experiment, value_of):
            return {target: (x, value) for target, x, value, _, _ in analyze.settled_along(experiment, "rpm", value_of)}

        def at(points, below, above, x):
            # Linear between two points (x, value) by hand.
            (x0, v0), (x1, v1) = points[below], points[above]
            return v0 + (x - x0) / (x1 - x0) * (v1 - v0)

        x = 3500.0
        thrust = by_target(third, analyze.load_of(third, "thrust_g"))
        self.assertAlmostEqual(thrust[3000.0][0], 3003.0, delta=0.01)
        self.assertAlmostEqual(thrust[3500.0][0], 3503.0, delta=0.01)
        value = at(thrust, 3000.0, 3500.0, x)
        ranges = analyze.zero_ranges(third)
        low = ranges[3000.0][0] + (x - thrust[3000.0][0]) / (thrust[3500.0][0] - thrust[3000.0][0]) * (
            ranges[3500.0][0] - ranges[3000.0][0])
        high = ranges[3000.0][1] + (x - thrust[3000.0][0]) / (thrust[3500.0][0] - thrust[3000.0][0]) * (
            ranges[3500.0][1] - ranges[3000.0][1])
        # The two points' ranges differ, so a range taken from one of them alone would read otherwise.
        self.assertNotAlmostEqual(ranges[3000.0][1] - ranges[3000.0][0], ranges[3500.0][1] - ranges[3500.0][0],
                                  delta=0.05)

        def cell(title, words):
            _, _, rows = table_after(markdown, f"**{title}.** {words}")
            return {row[0]: row for row in rows}

        rows = cell("Thrust at the base's speeds (g)", "Each run's thrust from the zero line, with the range its "
                    "zeros allow where the zero moved by more than 0.1 g; the base's own beside it so.")
        # Within 1 % of the 3,503 RPM point, on the down leg: its mark.
        self.assertEqual(rows["3500"][5], analyze.ranged_cell(value, low, high, 2) + " ↓")
        less_idle = by_target(third, analyze.load_of(third, "power_less_idle_w"))
        base_less_idle = by_target(base, analyze.load_of(base, "power_less_idle_w"))
        delta = at(less_idle, 3000.0, 3500.0, x) - base_less_idle[3500.0][1]
        rows = cell("The propeller's own thrust per watt at the base's speeds (g/W)", "Each run's thrust over its power "
                    "less idle less the base's, with the thrust's range by its zeros: the propeller's share of the "
                    "power, with the drive's extra losses under its load; the base's column its power less idle, in W.")
        self.assertEqual(rows["3500"][5], analyze.ranged_cell(value / delta, low / delta, high / delta, 2) + " ↓")
        level = by_target(third, analyze.level_of("a_weighted_db", analyze.MEAN_POSITION, ["bottom"]))
        base_level = by_target(base, analyze.level_of("a_weighted_db", analyze.MEAN_POSITION, ["bottom"]))
        rows = cell("Δ A-weighted level at the base's speeds (dB)", "Each run's A-weighted level, the microphones' "
                    "energy mean over the bottom microphone, less the base's; the base's column its own, in dB.")
        self.assertEqual(rows["3500"][5], f"{at(level, 3000.0, 3500.0, x) - base_level[3500.0][1]:+.2f} ↓")

        def largest(row):
            return max(analyze.chart_value(row, f"vibration_{axis}_mg", third) for axis in ("x", "y", "z"))

        means = {}
        for row in third.rows:
            if analyze.is_settled(row):
                means.setdefault(row.target_rpm, []).append(largest(row))
        rows = cell("The largest vibration at the base's speeds (mg)", "Each run's largest RMS of its three axes, ≥ "
                    "where a dwell beside it reached the sensor's rail, a lower bound; the base's beside it so.")
        shaking = {target: sum(values) / len(values) for target, values in means.items()}
        shaken = at({target: (thrust[target][0], value) for target, value in shaking.items()}, 3000.0, 3500.0, x)
        self.assertEqual(rows["3500"][5], f"{shaken:,.0f} ↓")
        # Its 4,003 RPM dwell at the rail, its y axis the largest there: ≥ before it.
        railed = [row for row in third.rows if analyze.is_settled(row) and row.target_rpm == 4000.0][0]
        self.assertGreater(railed.derived["vibration_y_rail"], 0)
        self.assertEqual(largest(railed), analyze.chart_value(railed, "vibration_y_mg", third))
        shaken = at({target: (thrust[target][0], value) for target, value in shaking.items()}, 3500.0, 4000.0, 4000.0)
        self.assertEqual(rows["4000"][5], f"≥ {shaken:,.0f} ↑")
        self.assertEqual(rows["4000"][3], f"{by_target(base, analyze.largest_vibration(base))[4000.0][1]:,.0f}")
        # A base at the rail: its column marked so, with its thousands separator.
        markdown = analyze.common_tables_markdown(third, [first], labels, ["bottom"])
        _, _, rows = table_after(markdown, "**The largest vibration at the base's speeds (mg).** Each run's largest RMS "
                                           "of its three axes, ≥ where a dwell beside it reached the sensor's rail, a "
                                           "lower bound; the base's beside it so.")
        self.assertEqual({row[0]: row[3] for row in rows}["4000"], f"≥ {shaking[4000.0]:,.0f}")
        self.assertGreaterEqual(shaking[4000.0], 1000.0)
        # A row no run reaches is left out: a run that stops at 5,000 RPM, against the base's 7,000.
        short = fake_experiment.make_experiment(os.path.join(self.folder, "short_common"), a_later_propeller(
            self.setup, "s06d", 6, kind="propeller", base=self.base.id, top_rpm=5000, vibration=False))
        short_run = analyze.analyze([short.folder]).experiments[0][0]
        markdown = analyze.common_tables_markdown(base, [short_run], analyze.run_labels([short_run, base]), ["bottom"])
        _, _, rows = table_after(markdown, "**Δ electrical power at the base's speeds (W).** Each run's electrical "
                                           "power less the base's, the base's own beside it.")
        self.assertEqual([row[0] for row in rows], ["3000", "3500", "4000", "4500", "5000"])

    def test_each_run_at_equal_thrust(self):
        # Against the motor alone, each propeller's own values at round thrusts every one reaches,
        # each along its own points walked by target, worked here by hand for the first.
        section = section_of(self.report, "## Every run against the base")
        self.assertIn("**Nothing here is at equal thrust:** the motor alone makes none", section)
        first, second = self.experiment(self.first), self.experiment(self.second)
        lows, highs = [], []
        for run in (first, second):
            thrusts = [x for _, x, _, _, _ in analyze.settled_along(run, "thrust_g", analyze.load_of(run, "power_w"))]
            lows.append(min(thrusts))
            highs.append(max(thrusts))
        ladder = analyze.thrust_ladder(max(lows), min(highs))
        header, _, rows = table_after(section, "**Electrical power at equal thrust (W).**")
        self.assertEqual(header, ["Thrust (g)", analyze.literal(self.names[self.first.id], in_table=True),
                                  analyze.literal(self.names[self.second.id], in_table=True)])
        self.assertEqual([float(row[0]) for row in rows], ladder)
        walked = sorted(analyze.settled_along(first, "thrust_g", analyze.load_of(first, "power_w")))
        for row in rows:
            thrust = float(row[0])
            for below, above in zip(walked, walked[1:]):
                if min(below[1], above[1]) <= thrust <= max(below[1], above[1]):
                    value = below[2] + (thrust - below[1]) / (above[1] - below[1]) * (above[2] - below[2])
                    break
            self.assertEqual(row[1].split(" ")[0], f"{value:.2f}")
        _, _, rows = table_after(section, "**g/W less idle at equal thrust.**")
        walked = sorted(analyze.settled_along(first, "thrust_g", analyze.load_of(first, "power_less_idle_w")))
        thrust = float(rows[0][0])
        for below, above in zip(walked, walked[1:]):
            if min(below[1], above[1]) <= thrust <= max(below[1], above[1]):
                value = below[2] + (thrust - below[1]) / (above[1] - below[1]) * (above[2] - below[2])
                break
        self.assertEqual(rows[0][1].split(" ")[0], f"{thrust / value:.2f}")
        # Round thrusts: the multiples of the smallest step that gives at most eight.
        self.assertEqual(analyze.thrust_ladder(7.45, 14.49), [8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0])
        self.assertEqual(analyze.thrust_ladder(2.0, 30.0), [5.0, 10.0, 15.0, 20.0, 25.0, 30.0])
        self.assertEqual(analyze.thrust_ladder(5.0, 4.0), [])

    def a_run_that_stopped_early(self):
        """The first run again, as if it had reached only the lower half of its thrusts; and the most
        thrust it kept."""
        first = self.experiment(self.first)
        points = analyze.settled_along(first, "thrust_g", analyze.load_of(first, "power_w"))
        kept = points[:len(points) // 2]
        short_run = copy.copy(first)
        short_run.id = "stopped_early"
        short_run.rows = [row for row in first.rows if row.target_rpm in {point[0] for point in kept}]
        return short_run, kept[-1][1]

    def test_a_short_run_does_not_shorten_the_others(self):
        # A run that stopped early has its values as far as it went, a dash above; the other two are
        # set side by side to their own top, as without it.
        first, second = self.experiment(self.first), self.experiment(self.second)
        short_run, its_top = self.a_run_that_stopped_early()
        without = [thrust for thrust, _ in analyze.shared_thrusts([first, second])]
        with_it = analyze.shared_thrusts([first, second, short_run])
        self.assertEqual(with_it[-1], (without[-1], 2))
        self.assertGreater(without[-1], its_top)
        self.assertEqual({reached for thrust, reached in with_it if thrust > its_top}, {2})
        self.assertIn(3, {reached for thrust, reached in with_it if thrust <= its_top})
        labels = analyze.run_labels([first, second, short_run])
        _, _, rows = table_after(analyze.equal_thrust_markdown([first, second, short_run], labels, ["bottom"]),
                                 "**Electrical power at equal thrust (W).**")
        # Each run a value inside its own settled thrusts and a dash outside them, whichever run is
        # the shorter.
        dashes = 0
        for column, run in enumerate((first, second, short_run), start=1):
            thrusts = [x for _, x, _, _, _ in analyze.settled_along(run, "thrust_g", analyze.load_of(run, "power_w"))]
            for row in rows:
                outside = not min(thrusts) <= float(row[0]) <= max(thrusts)
                self.assertEqual(row[column] == "–", outside, (column, row))
                dashes += outside
        self.assertGreater(dashes, 0)
        # One run alone has nothing beside it, and no first table.
        self.assertEqual(analyze.shared_thrusts([first]), [])
        self.assertEqual(analyze.in_short_markdown(SimpleNamespace(experiments=[(first, {})]), labels), "")

    def test_in_short(self):
        # The first table: each propeller's power and level at the same thrust, the values those of
        # the tables at equal thrust below it, the motor alone not in it, the least power first and
        # in bold, the levels never.
        header, _, rows = table_after(self.report, "## In short")
        thrusts = [name.split(" ")[2] for name in header if name.startswith("W at ")]
        self.assertGreaterEqual(len(thrusts), 1)
        self.assertEqual(header, ["Run", "Thrust, settled (g)"] + [f"W at {each} g" for each in thrusts]
                         + ["Legs apart, at most (W)"] + [f"dB(A) at {each} g" for each in thrusts]
                         + ["Legs apart, at most (dB(A))"])
        cells = {held_text(row[0], in_table=True): row for row in rows}
        self.assertEqual(set(cells), {self.names[self.first.id], self.names[self.second.id]})
        section = section_of(self.report, "## Every run against the base")
        compared = 0
        for title, unit in (("Electrical power at equal thrust (W)", "W"),
                            ("A-weighted level at equal thrust (dB)", "dB(A)")):
            below_header, _, below = table_after(section, f"**{title}.**")
            for row in below:
                if row[0] not in thrusts:
                    continue
                column = header.index(f"{unit} at {row[0]} g")
                for run, cell in zip(below_header[1:], row[1:]):
                    shown_here = cells[held_text(run, in_table=True)][column]
                    self.assertAlmostEqual(float(shown_here.strip("*")), float(cell.split(" ")[0]), delta=0.0501)
                    compared += 1
        self.assertEqual(compared, 2 * 2 * len(thrusts))
        first_power = [float(row[2].strip("*")) for row in rows]
        self.assertEqual(first_power, sorted(first_power))
        for column, name in enumerate(header):
            marked = [float(row[column].strip("*")) for row in rows if row[column].startswith("**")]
            if name.startswith("W at "):
                self.assertEqual(set(marked), {min(float(row[column].strip("*")) for row in rows)})
            else:
                self.assertEqual(marked, [])

    def observed(self, propellers, chosen, mean_level):
        """The sentences under the first table, joined, for these runs at these thrusts; and the name
        each run has in them: its propeller where no other run has the same, else its whole label."""
        labels = analyze.run_labels(propellers)
        words = "\n".join(analyze.observations(propellers, labels, chosen, mean_level))
        propeller_ids = [run.propeller for run in propellers]
        names = {}
        for run in propellers:
            names[run.id] = run.propeller if propeller_ids.count(run.propeller) == 1 else labels[run.id]
        return words, names

    def test_what_stands_out(self):
        # Each sentence only where the data shows it, its numbers those of the runs.
        first, second = self.experiment(self.first), self.experiment(self.second)
        short_run, its_top = self.a_run_that_stopped_early()
        thrusts = [thrust for thrust, _ in analyze.shared_thrusts([first, second, short_run])]
        chosen = [thrusts[0], thrusts[-1]]

        def level_by_leg(down_db):
            return lambda row: 80.0 + (down_db if row.leg == "down" else 0.0)

        words, labels = self.observed([first, second, short_run], chosen, level_by_leg(-4.0))
        named = analyze.literal(labels[short_run.id])
        self.assertIn(f"Compared only as far as they settled: {named} {its_top:.1f} g.", words)
        self.assertIn(f"{analyze.literal(labels[first.id])} 4.0 dB quieter at ", words)
        self.assertIn(f"At {chosen[-1]:g} g the least power is ", words)
        # The levels no further apart than the legs: no propeller quieter, and said so.
        self.assertIn("no propeller is shown to be quieter than another", words)
        # Legs alike, runs apart: nothing of the kind said.
        apart, _ = self.observed([first, second], [thrusts[-1]], level_by_leg(0.0))
        self.assertNotIn("quieter at ", apart)
        self.assertNotIn("Compared only", apart)
        # Without a shared microphone nothing on levels at all.
        silent, _ = self.observed([first, second], chosen, None)
        self.assertNotIn("dB", silent)

    def test_the_weighing_and_the_ceiling_stand_out(self):
        # The second run weighed 3 g under its declared 6 g, the first as declared; the ceiling named
        # only for a run it held, and never one at the throttle's full scale, the supply's own limit.
        first, second = self.experiment(self.first), self.experiment(self.second)
        thrusts = [thrust for thrust, _ in analyze.shared_thrusts([first, second])]
        words, labels = self.observed([first, second], thrusts[-1:], None)
        self.assertIn(f"in 1 of 2 runs, by up to 3.0 g: {analyze.literal(labels[second.id])}.", words)
        self.assertIsNone(analyze.mass_apart(first))
        self.assertAlmostEqual(analyze.mass_apart(second), 3.021 - 6.0)
        real = analyze.run_summary

        def held_at(ceiling):
            def summary(run):
                found = dict(real(run), throttle_ceiling=ceiling)
                found["not_settled"] = [{"flags": {"throttle_limited"}, "motor_v": 4.26}] if run is first else []
                return found
            return summary

        for ceiling, said in ((570, True), (analyze.THROTTLE_FULL_SCALE, False), (None, False)):
            with mock.patch.object(analyze, "run_summary", held_at(ceiling)):
                words, labels = self.observed([first, second], thrusts[-1:], None)
            self.assertEqual("The throttle's ceiling held" in words, said, ceiling)
            self.assertEqual(f"on the motor: {analyze.literal(labels[first.id])} 4.3 V." in words, said, ceiling)

    def test_how_far_a_run_s_legs_are_apart(self):
        # The down leg made 0.7 above the up leg, or below it: that much, with its sign, at a thrust
        # of the down leg; a run with no down leg none.
        first = self.experiment(self.first)
        louder, thrust = analyze.legs_apart(first, lambda row: 5.7 if row.leg == "down" else 5.0)
        self.assertAlmostEqual(louder, 0.7)
        self.assertIn(thrust, [x for _, x, _, _, _ in analyze.settled_along(
            first, "thrust_g", analyze.load_of(first, "power_w"), "down")])
        self.assertAlmostEqual(analyze.legs_apart(first, lambda row: 4.3 if row.leg == "down" else 5.0)[0], -0.7)
        climb = copy.copy(first)
        climb.rows = [row for row in first.rows if row.leg == "up"]
        self.assertIsNone(analyze.legs_apart(climb, lambda row: 5.0))

    def test_the_run_line_s_throttle(self):
        # The throttle over a dwell that did not settle, from telemetry.csv by hand: a copy whose
        # throttle steps from 650 to 700 halfway through the dwell's window, across the ceiling.
        copied = os.path.join(self.folder, "throttle_copy")
        shutil.copytree(self.first.folder, copied)
        _, points = csv_rows(copied, "points.csv")
        window = [row for row in points if row["kind"] == "dwell" and row["leg"] == "up" and row["index"] == "5"][0]
        start, end = int(window["start_us"]), int(window["end_us"])
        middle = (start + end) // 2
        kept = []

        def step(rows):
            header = rows[0]
            time_column, throttle_column = header.index("time_us"), header.index("throttle")
            for row in rows[1:]:
                time_us = int(row[time_column])
                if start <= time_us <= end and row[throttle_column] != "":
                    row[throttle_column] = "600" if time_us < middle else "700"
                    kept.append(float(row[throttle_column]))
            return rows

        rewrite_rows(os.path.join(copied, "telemetry.csv"), step)
        experiment = analyze.analyze([copied]).experiments[0][0]
        summary = analyze.run_summary(experiment)
        entry = summary["not_settled"][0]
        self.assertAlmostEqual(entry["throttle"], sum(kept) / len(kept), delta=1e-9)
        self.assertEqual(entry["throttle_greatest"], 700.0)
        row = [row for row in experiment.rows if row.label == entry["label"]][0]
        supply = analyze.chart_value(row, "supply_v", experiment)
        self.assertAlmostEqual(entry["motor_v"], sum(kept) / len(kept) / 1999 * supply, delta=1e-9)
        words = analyze.run_summary_words(experiment, summary)
        ceiling = summary["throttle_ceiling"]
        self.assertTrue(sum(kept) / len(kept) < ceiling < 700)
        self.assertIn(f"the throttle over it {sum(kept) / len(kept):,.0f} on average and 700 at most (a mean below the "
                      "ceiling where the throttle reached it for part of the window; a greatest above it where the "
                      "ceiling rose as the loaded supply sagged), about "
                      f"{sum(kept) / len(kept) / 1999 * supply:.1f} V to the motor on average", words)

    def test_the_down_leg_banner(self):
        # A down leg shaking past twice its up leg at the same speed, said as a banner; where a dwell
        # there or beside it reached the rail, the ratio of two lower bounds not decided.
        experiment = analyze.analyze([self.second.folder]).experiments[0][0]
        for row in experiment.rows:
            if row.kind == "dwell" and row.leg == "down":
                for axis in ("x", "y", "z"):
                    row.recomputed[f"vibration_{axis}_mg"] = 3.0 * analyze.chart_value(row, f"vibration_{axis}_mg",
                                                                                         experiment)
        shakes = analyze.down_leg_shakes(experiment)
        value_of = analyze.largest_vibration(experiment)
        up = analyze.settled_along(experiment, "rpm", value_of, "up")
        down = analyze.settled_along(experiment, "rpm", value_of, "down")
        expected = []
        for _, speed, value, _, _ in down:
            up_value = analyze.interpolation(up, speed)[0]
            if up_value is not None and value > 2.0 * up_value:
                expected.append((speed, value, up_value, True))
        self.assertTrue(expected)
        self.assertEqual(shakes, expected)
        markdown = analyze.vibration_markdown(experiment, None, analyze.Charts(), {})
        speeds = analyze.joined_words([f"{speed:,.0f}" for speed, _, _, _ in expected])
        self.assertIn(f"> **The down leg shakes harder:** at {speeds} RPM its largest RMS", markdown)
        # One down dwell at the rail: its speed left out of the banner, said undecided.
        railed = [row for row in experiment.rows if row.kind == "dwell" and row.leg == "down"
                  and analyze.is_settled(row)][0]
        railed.derived["vibration_y_rail"] = 10
        shakes = analyze.down_leg_shakes(experiment)
        speed = analyze.chart_value(railed, "rpm", experiment)
        self.assertEqual([found[3] for found in shakes if abs(found[0] - speed) < 1.0], [False])
        markdown = analyze.vibration_markdown(experiment, None, analyze.Charts(), {})
        self.assertIn(f"At {speed:,.0f} RPM the down leg reads past twice the up leg's too, but a dwell there or beside "
                      "it reached the rail, so the ratio of two lower bounds is not decided.", markdown)
        decided = analyze.joined_words([f"{found[0]:,.0f}" for found in shakes if found[3]])
        self.assertIn(f"> **The down leg shakes harder:** at {decided} RPM its largest RMS", markdown)

    def test_the_masses_set_apart(self):
        # The declared mass and the weighing set apart only past 1 g and 20 %: 1.2 g declared and
        # 1.7 g weighed are not, 6 g and 12.995 g are.
        # A shallow copy with its own config.json, so that the class's experiment stays as it is.
        experiment = copy.copy(self.experiment(self.first))
        experiment.config = copy.deepcopy(experiment.config)
        experiment.config["propeller"]["mass_g"] = 1.2
        experiment.config["propeller"]["weighed_mass_g"] = 1.7
        self.assertEqual(analyze.weighed_cell(experiment), "1.7")
        experiment.config["propeller"]["mass_g"] = 6
        experiment.config["propeller"]["weighed_mass_g"] = 12.995
        self.assertEqual(analyze.weighed_cell(experiment), "12.995, 7.0 g over the declared")
        experiment.config["propeller"]["weighed_mass_g"] = 4.5
        self.assertEqual(analyze.weighed_cell(experiment), "4.5, 1.5 g under the declared")

    def test_the_charts_against_the_base(self):
        # Against speed, the x axis the runs' span and a twentieth either side, the base clipped to
        # it at the chart's edge; the vibration on a logarithmic scale.
        self.assertEqual(analyze.clipped_line([(1000.0, 1.0), (3000.0, 3.0), (9000.0, 9.0)], 2000.0, 5000.0),
                         [(2000.0, 2.0), (3000.0, 3.0), (5000.0, 5.0)])
        run = {"up": [(3000.0, 100.0), (5000.0, 400.0)], "down": [], "unsettled": [(5500.0, 900.0)], "bounds": []}
        base = {"up": [(2000.0, 50.0), (10000.0, 60.0), (20000.0, 80.0)], "down": [], "unsettled": [], "bounds": []}
        figures, _ = kept_figures(self, analyze.against_base_chart, [(None, [("a run", analyze.SERIES[0], run)],
                                                                     ("the base", base))],
                                  "Speed (RPM)", "Vibration RMS (mg)", analyze.SVG, False, None, True, True)
        axes = figures[0].axes[0]
        low, high = axes.get_xlim()
        self.assertAlmostEqual(low, 3000.0 - 125.0, delta=1e-6)
        self.assertAlmostEqual(high, 5500.0 + 125.0, delta=1e-6)
        self.assertEqual(axes.get_yscale(), "log")
        grey = [line for line in axes.lines if line.get_color() == analyze.MUTED_INK]
        self.assertEqual(max(grey[0].get_xdata()), high)
        # In the report: the composite's vibration on a logarithmic scale, the delta's linear; the
        # experiments together's vibration against thrust, every propeller's.
        figures, _ = kept_figures(self, analyze.against_base_markdown, self.analysis, analyze.Charts(), self.names)
        self.assertEqual([axes.get_yscale() for axes in figures[3].axes], ["log"] * 3)
        self.assertEqual([axes.get_yscale() for axes in figures[9].axes], ["linear"] * 3)
        together = section_of(self.report, "## The experiments together")
        self.assertIn("charts/together_", together)
        self.assertTrue(any(link.endswith("_vibration_against_thrust.svg") for link in image_links(together)))
        figures, markdown = kept_figures(self, analyze.together_vibration_markdown, self.analysis, analyze.Charts())
        self.assertTrue(markdown.startswith("**The vibration against thrust.** 2 propellers"))
        self.assertEqual([axes.get_title() for axes in figures[0].axes], ["x", "y", "z"])
        self.assertEqual(figures[0].axes[0].get_yscale(), "log")

    def test_each_section_and_caption_names_its_run(self):
        # The run's label first under its heading; the base named so in a run's captions and in its
        # vibration's legends, as the table of the runs names it: with its supply, as the report's
        # runs' differ, although the first run's and the base's are the same.
        section = section_of(self.report, f"## `{self.first.id}`")
        self.assertIn(f"\n**Run:** {analyze.literal(self.names[self.first.id])}, as the legends and tables name it.\n",
                      section)
        self.assertEqual(self.names[self.base.id], "the motor alone, 9.0 V (base01)")
        named = f"The base, {analyze.literal(self.names[self.base.id])} ({analyze.literal(self.base.id)}), "
        self.assertIn(named + "as a thin grey line", section_of(section, "### Against speed"))
        self.assertIn(named + "at each settled point's mean speed", section_of(section, "### Against the base"))
        self.assertIn(named + "as a thin grey line", section_of(section, "### Vibration"))
        (content,) = [content for name, content in chart_files(self.out).items()
                      if name.startswith(self.first.id) and name.endswith("_vibration_against_speed.svg")]
        texts = [element.text for element in ElementTree.fromstring(content.encode("utf-8")).iter(
            "{http://www.w3.org/2000/svg}text")]
        self.assertIn(self.names[self.first.id], texts)
        self.assertIn(self.names[self.base.id] + ", the base", texts)
        # The base named by the map given; its id not given again where its label ends in it, as
        # two runs that would read alike are named; without a map, by its own label.
        base = self.experiment(self.base)
        alike = f"the motor alone (base01), {base.id}"
        self.assertEqual(analyze.base_name_words(base, {base.id: alike}), analyze.literal(alike))
        self.assertEqual(analyze.base_name_words(base, self.names),
                         f"{analyze.literal(self.names[base.id])} ({analyze.literal(base.id)})")
        self.assertEqual(analyze.base_name_words(base),
                         f"{analyze.literal('the motor alone (base01)')} ({analyze.literal(base.id)})")

    def test_a_base_whose_zero_moved(self):
        # The third run, its zero moving, as the base of the first: its own thrust given with its
        # range, and the first's delta taking it -- the first's least less the base's greatest.
        found = self.analysed(self.first, self.third, self.base)
        first, third, base = found[self.first.id], found[self.third.id], found[self.base.id]
        labels = analyze.run_labels([first, second_run(self), third, base])
        ranges = analyze.zero_ranges(third)
        thrusts = {target: value for target, _, value in analyze.settled_points(third, "thrust_g")}
        markdown = analyze.common_tables_markdown(third, [first, second_run(self)], labels, ["bottom"])
        _, _, rows = table_after(markdown, "**Thrust at the base's speeds (g).** Each run's thrust from the zero line, "
                                           "with the range its zeros allow where the zero moved by more than 0.1 g; the "
                                           "base's own beside it so.")
        cells = {row[0]: row[3] for row in rows}
        self.assertEqual(cells["4000"], analyze.ranged_cell(thrusts[4000.0], *ranges[4000.0], 2))
        markdown = analyze.deltas_markdown(first, third)
        header, _, rows = table_after(markdown, "### Against the base")
        row = [row for row in rows if row[0] == "4000"][0]
        own = {target: value for target, _, value in analyze.settled_points(first, "thrust_g")}[4000.0]
        speed = float(row[1].replace(",", ""))
        base_value = analyze.interpolated(analyze.settled_points(third, "thrust_g"), speed)
        low, high = analyze.zero_range_at(third, "thrust_g", speed)
        self.assertEqual(row[header.index("Base (g)")], analyze.ranged_cell(base_value, low, high, 2))
        self.assertEqual(row[header.index("Δ thrust (g)")], analyze.ranged_cell(own - base_value, own - high, own - low, 2))
        corners = [100.0 * (own - each) / each for each in (low, high)]
        self.assertEqual(row[header.index("Δ thrust (%)")],
                         analyze.ranged_cell(100.0 * (own - base_value) / base_value, min(corners), max(corners), 1))
        # The base named among those whose zero moved.
        self.assertIn(" and the base, `u12c, 100 mm, 9.0 V`: the tables give each such thrust",
                      analyze.against_base_group_markdown(third, [first, second_run(self)], labels, analyze.Charts()))
        # The first's g/W against the base's in %, the base's own moved with its thrust, by hand: each
        # dwell's g/W times its least and its greatest thrust over its thrust, the mean of each.
        lows, highs = [], []
        for row in third.rows:
            if analyze.is_settled(row) and row.target_rpm == 4000.0:
                grams, thrust = row.derived["grams_per_watt"], analyze.chart_value(row, "thrust_g", third)
                ends = analyze.dwell_zero_range(row)
                lows.append(min(grams * ends[0] / thrust, grams * ends[1] / thrust))
                highs.append(max(grams * ends[0] / thrust, grams * ends[1] / thrust))
        base_low, base_high = sum(lows) / len(lows), sum(highs) / len(highs)
        base_grams = {target: (x, value) for target, x, value, _, _ in
                      analyze.settled_along(third, "rpm", analyze.load_of(third, "grams_per_watt"))}
        own = {target: (x, value) for target, x, value, _, _ in
               analyze.settled_along(first, "rpm", analyze.load_of(first, "grams_per_watt"))}
        x = base_grams[4000.0][0]
        value = own[4000.0][1] + (x - own[4000.0][0]) / (own[4500.0][0] - own[4000.0][0]) * (own[4500.0][1] - own[4000.0][1])
        percent = 100.0 * (value - base_grams[4000.0][1]) / base_grams[4000.0][1]
        corners = [100.0 * (value - each) / each for each in (base_low, base_high)]
        markdown = analyze.common_tables_markdown(third, [first, base], labels, ["bottom"])
        _, _, rows = table_after(markdown, "**Δ g/W less idle at the base's speeds (%).** Each run's thrust per watt "
                                           "less idle against the base's, in %, with the range both runs' zeros allow; "
                                           "the base's column its own, in g/W.")
        self.assertEqual({row[0]: row[4] for row in rows}["4000"],
                         analyze.ranged_cell(percent, min(corners), max(corners), 1, signed=True) + " ↑")
        # A baseline's g/W, the cell's noise, set against a propeller's: a dash, never -100 %.
        _, _, rows = table_after(markdown, "**Δ g/W less idle at the base's speeds (%).** Each run's thrust per watt "
                                           "less idle against the base's, in %, with the range both runs' zeros allow; "
                                           "the base's column its own, in g/W.")
        self.assertTrue(rows and all(row[4] != "–" and row[5] == "–" for row in rows))

    def test_the_motor_alone_never_against_a_propeller(self):
        # Whatever names the base, a baseline is no run of a propeller base's section.
        found = self.analysed(self.first, self.third, self.base)
        first, third, base = (copy.copy(found[made.id]) for made in (self.first, self.third, self.base))
        for experiment in (first, base):
            experiment.base = self.third.id
        third.base = None
        analysis = SimpleNamespace(experiments=[(first, {}), (third, {}), (base, {})])
        self.assertEqual(analyze.against_base_groups(analysis), [])
        second = copy.copy(found[self.first.id])
        second.id = "again"
        second.base = self.third.id
        analysis = SimpleNamespace(experiments=[(first, {}), (second, {}), (third, {}), (base, {})])
        self.assertEqual([(base_experiment.id, [run.id for run in runs])
                          for base_experiment, runs in analyze.against_base_groups(analysis)],
                         [(self.third.id, [self.first.id, "again"])])

    def test_a_value_at_an_uncertain_thrust(self):
        # The run's value at a thrust, its points moved to each end of what its zeros allow and the
        # thrust to each end of its own, worked by hand: a run whose zero held moves only with x.
        found = self.analysed(self.first, self.third, self.base)
        first, third = found[self.first.id], found[self.third.id]

        def walked_at(points, x):
            for below, above in zip(points, points[1:]):
                if min(below[1], above[1]) <= x <= max(below[1], above[1]):
                    return below[2] + (x - below[1]) / (above[1] - below[1]) * (above[2] - below[2])
            return None

        points = sorted(analyze.settled_along(first, "thrust_g", analyze.load_of(first, "power_w")))
        low, high = analyze.along_thrust_range(first, analyze.load_of(first, "power_w"), (8.0, 9.0))
        self.assertAlmostEqual(low, walked_at(points, 8.0), delta=1e-9)
        self.assertAlmostEqual(high, walked_at(points, 9.0), delta=1e-9)
        self.assertIsNone(analyze.along_thrust_range(first, analyze.load_of(first, "power_w"), (8.0, 8.0)))
        points = sorted(analyze.settled_along(third, "thrust_g", analyze.load_of(third, "power_w")))
        ranges = analyze.zero_ranges(third)
        moved = [[(point[0], ranges[point[0]][end]) + tuple(point[2:]) for point in points] for end in (0, 1)]
        values = [walked_at(curve, 10.0) for curve in moved]
        low, high = analyze.along_thrust_range(third, analyze.load_of(third, "power_w"), (10.0, 10.0))
        self.assertAlmostEqual(low, min(values), delta=1e-9)
        self.assertAlmostEqual(high, max(values), delta=1e-9)

    def test_older_folders_as_they_were(self):
        # A folder without health.csv, without vibration, without the room sensors' columns, a
        # baseline alone, one experiment alone: no problem, no section of every run against a base,
        # and the table of the runs.
        older = fake_experiment.make_experiment(os.path.join(self.folder, "older"), quiet_setup(
            health=False, sensor_columns=False))
        for number, inputs in enumerate(([older.folder], [self.base.folder], [self.second.folder])):
            out = os.path.join(self.folder, f"older_report_{number}")
            status, _ = run_main([*inputs, "--out", out])
            self.assertEqual(status, analyze.EXIT_PASSED, inputs)
            report = report_of(out)
            self.assertIn("\n## The runs\n", report)
            self.assertNotIn("## Every run against the base", report)
            self.assertNotIn("At equal thrust", table_after(report, "## Experiments")[0])
            if number == 0:
                # No vibration sensor: its section the one sentence, no table, no chart, and nothing
                # said of its rail.
                section = section_of(report, "### Vibration")
                self.assertEqual(section.strip(), f"### Vibration\n\n{vibration.NO_LEVEL_WORDS}")
                self.assertNotIn("rail", section)

    def test_the_fake_s_new_fields_change_only_what_they_say(self):
        # Each off by default; each changing its own file alone: the declared mass config.json, the
        # notes and the warnings events.csv, the supply config.json and the INA226's numbers.
        plain = fake_experiment.make_experiment(os.path.join(self.folder, "plain"), quiet_setup())
        setup = fake_experiment.Setup()
        self.assertEqual((setup.supply_v, setup.mass_g, setup.notes, setup.check_warnings, setup.vibration_rail,
                          setup.speed_offset_rpm), (None, None, (), (), (), 0))
        # A speed offset: each dwell's measured speed its target and 3 RPM, the board's numbers agreeing.
        _, points = csv_rows(self.third.folder, "points.csv")
        dwells = [row for row in points if row["kind"] == "dwell"]
        self.assertTrue(dwells)
        for row in dwells:
            self.assertAlmostEqual(float(row["rpm"]), float(row["target_rpm"]) + 3.0, delta=0.01)
        self.assertEqual(self.analysed(self.third, self.base) and analyze.analyze([self.third.folder]).experiments[0][1][
            "verdict"], "passed")
        for name, changes, files in (("mass", {"mass_g": 3.0}, {"config.json"}),
                                     ("notes", {"notes": ("a%20note",), "check_warnings": (("x", "y"),)},
                                      {"events.csv"})):
            made = fake_experiment.make_experiment(os.path.join(self.folder, name), quiet_setup(**changes))
            differing = {each for each in plain.files
                         if read_text_or_bytes(plain.folder, each) != read_text_or_bytes(made.folder, each)}
            self.assertEqual(differing, files, name)
        made = fake_experiment.make_experiment(os.path.join(self.folder, "supply"), quiet_setup(supply_v=15.0))
        with open(os.path.join(made.folder, "config.json"), encoding="utf-8") as file:
            self.assertEqual(json.load(file)["supply"], {"voltage_mv": 14986, "setting_v": 15, "start_mv": 14986,
                                                         "end_mv": 14979})
        self.assertAlmostEqual(made.means[SECOND_POINT]["supply_v"] - plain.means[SECOND_POINT]["supply_v"], 6.0,
                               delta=0.002)
        self.assertEqual(analyze.analyze([made.folder]).experiments[0][1]["verdict"], "passed")


def read_text_or_bytes(folder, name):
    """A file's bytes, for the fake's tests that compare two folders' files."""
    with open(os.path.join(folder, name), "rb") as file:
        return file.read()


if __name__ == "__main__":
    unittest.main()
