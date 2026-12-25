#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The board's health in the analyzer: tools/analyzer/health.py, on experiments tools/fake_experiment.py
makes.

    python3 -B -m unittest tools/test_health.py               # from the repository's root
    uv run python -B -m unittest tools/test_health.py         # through uv, on any system

From firmware 0.2 on, each experiment's health.csv holds the board's own load, free memory and chip
temperature once a second (doc/protocol.md, "The board's health"); the fake writes a plausible one
unless told not to. The tests: the section "Board health" after the experiment's files, its chart
linked and drawn, its table, experiments.csv's appended columns and analysis.json's `health`, each
from the fake's own rows; an experiment without health.csv saying so and nothing more; each flag --
the internal RAM under the report's 48 KB and under 32 KB, from the reads or the heaps' low-water
marks, the CPU over 90 % for longer than a second, a late reading covering the time since the row
before, the chip over 70 °C -- raised at its edge and not short of it; "nothing to flag" claiming
only what was read; a line the board would not print a problem with the folder, named and left
out; two boots on one time axis; the phases shaded on the boot they happened in, legs merged per
sweep and never across a reset; the chart's axes, its restart rule and its empty panels; a long
run's chart thinned to each stretch's least and greatest; a run with no dwell, its sentence under
its own heading; the fake's other files the same bytes with health.csv or without; and a file of
firmware 0.7 on, two cores', each core's load read, checked, drawn, tabled and summed, the busier
core's flagged, a one-core file read as before. Each class makes its folders in a temporary folder
of its own and removes it afterwards.
"""
import csv
import dataclasses
import io
import json
import os
import re
import shutil
import sys
import tempfile
import types
import unittest
from contextlib import redirect_stderr, redirect_stdout

#: This folder, tools/: the analyzer's and the fake's.
TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import fake_experiment  # noqa: E402
from analyzer import health  # noqa: E402


def quiet_setup(**changes):
    """The fake's default setup with one microphone, which keeps the files small, and `changes`."""
    return dataclasses.replace(fake_experiment.Setup(microphones=("bottom",)), **changes)


def read_text(path):
    """A text file, in UTF-8, as the analyzer writes every one."""
    with open(path, encoding="utf-8") as file:
        return file.read()


def health_rows(folder):
    """health.csv's rows, the header first, as lists of cells."""
    with open(os.path.join(folder, "health.csv"), newline="", encoding="utf-8") as file:
        return list(csv.reader(file))


def write_health(folder, rows):
    """health.csv written again from its rows, the header first, as the board writes it: LF ends."""
    with open(os.path.join(folder, "health.csv"), "w", newline="", encoding="utf-8") as file:
        file.write("".join(",".join(row) + "\n" for row in rows))


def change_health(folder, change):
    """**health.csv changed in place**: `change(rows)` edits the rows, the header first, by column name
    through each row's dict, and the file is written back in the header's order."""
    rows = health_rows(folder)
    header = rows[0]
    as_dicts = [dict(zip(header, row)) for row in rows[1:]]
    change(as_dicts)
    write_health(folder, [header] + [[row[name] for name in header] for row in as_dicts])


def section_of(report, heading):
    """A part of report.md: from the line `heading` up to the next heading of its level or above."""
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


class Temporary(unittest.TestCase):
    """A temporary folder for the class's experiments, removed after its last test."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="health_test_")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def copy_of(self, made, name):
        """A copy of an experiment's folder to change, under a parent of its own: the id stays."""
        parent = os.path.join(self.folder, name)
        copied = os.path.join(parent, made.id)
        shutil.copytree(made.folder, copied)
        return copied

    @classmethod
    def analyzed(cls, folder, name):
        """The folder analysed and its outputs written: (its experiment, its outcome, the output
        folder, report.md's text)."""
        analysis = analyze.analyze([folder])
        experiment, outcome = analysis.experiments[0]
        out = os.path.join(cls.folder, name)
        analyze.write_outputs(analysis, out)
        return experiment, outcome, out, read_text(os.path.join(out, analyze.REPORT_FILE))


class WithHealth(Temporary):
    """**An experiment with health.csv**: the section after its files, the chart, the table, the
    columns and analysis.json, each from the file's own rows."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup())
        analysis = analyze.analyze([cls.made.folder])
        cls.experiment, cls.outcome = analysis.experiments[0]
        cls.out = os.path.join(cls.folder, "out")
        cls.written, cls.charts = analyze.write_outputs(analysis, cls.out)
        cls.report = read_text(os.path.join(cls.out, analyze.REPORT_FILE))
        rows = health_rows(cls.made.folder)
        cls.header, cls.rows = rows[0], rows[1:]

    def column(self, name, kind=float):
        """A column of the fake's health.csv, as numbers."""
        position = self.header.index(name)
        return [kind(row[position]) for row in self.rows]

    def test_the_fake_writes_health_csv_and_lists_it(self):
        self.assertIn("health.csv", self.made.files)
        self.assertEqual(tuple(self.header), health.COLUMNS)
        self.assertGreater(len(self.rows), 60)
        self.assertIn("  health.csv", read_text(os.path.join(self.made.folder, "README.txt")))
        # A row a second, on the board's own second, from Start to the run's end.
        times = self.column("time_us", int)
        self.assertEqual({later - earlier for earlier, later in zip(times, times[1:])}, {1_000_000})
        self.assertLess(times[0] - self.made.setup.start_us, 1_000_000)
        self.assertGreater(times[0], self.made.setup.start_us)
        self.assertLessEqual(times[-1], self.made.windows[-1].end_us + 100_000)

    def test_no_problem_with_the_folder(self):
        self.assertEqual(self.experiment.problems, [])
        self.assertEqual(self.outcome["verdict"], "passed")

    def test_the_section_comes_after_the_files_and_before_the_charts(self):
        headings = [line for line in self.report.split("\n") if line.startswith("### ")]
        files = headings.index("### Files")
        self.assertEqual(headings[files + 1], "### Board health")
        self.assertEqual(headings[files + 2], "### Against speed")

    def test_the_section_says_the_rows_and_draws_the_chart(self):
        section = section_of(self.report, "### Board health")
        self.assertIn(f"{len(self.rows)} rows over", section)
        links = re.findall(r"!\[The board's health over the run\]\((charts/[^)]+)\)", section)
        self.assertEqual(len(links), 1)
        self.assertTrue(links[0].endswith("_board_health.svg"), links[0])
        self.assertTrue(os.path.isfile(os.path.join(self.out, *links[0].split("/"))))
        self.assertIn(links[0].split("/")[1], self.charts)
        chart = read_text(os.path.join(self.out, *links[0].split("/")))
        for label in ("CPU load (%)", "Chip (°C)", "Internal RAM free (KB)", "PSRAM free (KB)", "up legs",
                      "down legs", "the silences", "48 KB, the report's guard", "90 %", "70 °C"):
            self.assertIn(label, chart)

    def test_the_table_holds_each_values_least_greatest_and_mean(self):
        section = section_of(self.report, "### Board health")
        cpu = self.column("cpu_percent")
        chip = self.column("chip_c")
        internal = self.column("internal_free_kb", int)
        self.assertIn(f"| CPU load (%) | {min(cpu):.1f} | {max(cpu):.1f} | {sum(cpu) / len(cpu):.1f} | "
                      f"{len(cpu)} |", section)
        self.assertIn(f"| Chip temperature (°C) | {min(chip):.1f} | {max(chip):.1f} | {sum(chip) / len(chip):.1f} |",
                      section)
        self.assertIn(f"| Internal RAM free (KB) | {min(internal)} | {max(internal)} |", section)
        self.assertIn("| PSRAM free (KB) | 18214 | 18214 | 18214.0 |", section)

    def test_experiments_csv_gains_four_columns_after_the_wakes(self):
        with open(os.path.join(self.out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        # Its four together, the room sensors' appended after them since.
        first = rows[0].index(health.SUMMARY_COLUMNS[0])
        self.assertEqual(tuple(rows[0][first:first + 4]), health.SUMMARY_COLUMNS)
        self.assertEqual(rows[0][first + 4], analyze.air.SENSOR_SUMMARY_COLUMNS[0])
        # After the room's air and the wake's columns, which the analyzer appended before them.
        self.assertEqual(rows[0][first - 1], "local_loading_ratio_spread_percent")
        values = dict(zip(rows[0], rows[1]))
        self.assertEqual(float(values["cpu_percent_max"]), max(self.column("cpu_percent")))
        self.assertEqual(float(values["chip_c_max"]), max(self.column("chip_c")))
        self.assertEqual(int(values["psram_free_min_kb"]), min(self.column("psram_free_kb", int)))
        # The lowest during the run: the reads, and the low-water mark where it fell below its first.
        least = self.column("internal_min_kb", int)
        expected = min(self.column("internal_free_kb", int) + [value for value in least if value < least[0]])
        self.assertEqual(int(values["internal_free_min_kb"]), expected)

    def test_analysis_json_holds_the_summary_and_the_flags(self):
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        member = document["experiments"][0]["health"]
        self.assertEqual(set(member), {"recorded", "rows", "boots", "seconds", "values", "cores", "lowest_internal_kb",
                                       "lowest_internal_from", "busy", "flags"})
        self.assertTrue(member["recorded"])
        # The fake writes a one-core file, as firmware before 0.7: no core's own load.
        self.assertEqual(member["cores"], 1)
        self.assertIsNone(member["values"]["cpu0_percent"])
        self.assertIsNone(member["values"]["cpu1_percent"])
        # The fake's marks fall below every read: the lowest is theirs, and says so.
        self.assertEqual(member["lowest_internal_from"], "low_water_marks")
        self.assertEqual(member["rows"], len(self.rows))
        self.assertEqual(member["boots"], 1)
        self.assertEqual(member["values"]["chip_c"]["greatest"], max(self.column("chip_c")))
        self.assertEqual(member["values"]["internal_min_kb"]["rows"], len(self.rows))
        # The fake's saves dip the internal RAM under the report's 48 KB.
        self.assertEqual([flag["code"] for flag in member["flags"]], ["report_guard"])
        self.assertEqual(document["experiments"][0]["summary"]["cpu_percent_max"], max(self.column("cpu_percent")))

    def test_the_flag_is_said_in_the_report(self):
        section = section_of(self.report, "### Board health")
        lowest = self.outcome["health"]["lowest_internal_kb"]
        self.assertLess(lowest, health.REPORT_GUARD_KB)
        self.assertIn("**Flags:**", section)
        self.assertIn(f"- internal RAM fell to {lowest} KB by its heaps' low-water marks, under the 48 KB the board's "
                      "report is begun with", section)
        self.assertNotIn("Nothing to flag", section)
        self.assertIn(f"The internal RAM's lowest during the run, {lowest} KB, comes from the heaps' low-water marks",
                      section)

    def test_report_html_shows_the_section(self):
        page = read_text(os.path.join(self.out, analyze.REPORT_HTML_FILE))
        self.assertIn(">Board health</h3>", page)
        self.assertIn("_board_health.svg", page)


class WithoutHealth(Temporary):
    """**An experiment without health.csv**, as every one before firmware 0.2: one sentence, and
    nothing else."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup(health=False))
        cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(cls.made.folder, "out")

    def test_the_fake_leaves_it_out(self):
        self.assertNotIn("health.csv", self.made.files)
        self.assertNotIn("health.csv", read_text(os.path.join(self.made.folder, "README.txt")))

    def test_the_section_says_why_and_nothing_more(self):
        self.assertEqual(section_of(self.report, "### Board health"),
                         "### Board health\n\nNo health.csv: recorded from firmware 0.2 on.\n")
        self.assertEqual(self.experiment.problems, [])
        self.assertFalse(any(name.endswith("_board_health.svg") for name in os.listdir(os.path.join(self.out,
                                                                                                    "charts"))))

    def test_the_columns_are_empty_and_analysis_json_says_why(self):
        with open(os.path.join(self.out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        first = rows[0].index(health.SUMMARY_COLUMNS[0])
        self.assertEqual(tuple(rows[0][first:first + 4]), health.SUMMARY_COLUMNS)
        self.assertEqual(rows[1][first:first + 4], ["", "", "", ""])
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            member = json.load(file)["experiments"][0]["health"]
        self.assertEqual(member, {"recorded": False, "words": "no health.csv: recorded from firmware 0.2 on"})

    def test_an_outcome_without_health_says_the_same(self):
        # An outcome made before the health was looked at, as a test's own, reads as no file.
        self.assertEqual(health.markdown("x", None, None, None),
                         "### Board health\n\nNo health.csv: recorded from firmware 0.2 on.")
        self.assertEqual(health.summary_columns(None), dict.fromkeys(health.SUMMARY_COLUMNS))
        self.assertIsNone(health.document(None))


class TheFakesOtherFiles(Temporary):
    """**health.csv changes no other file**: the fake's values come from the time alone, never from its
    generator, so every other file is the same bytes with it or without, README.txt but its line."""

    def test_the_same_bytes_with_health_csv_or_without(self):
        files = {}
        for health_on in (True, False):
            made = fake_experiment.make_experiment(os.path.join(self.folder, str(health_on)),
                                                   quiet_setup(health=health_on, vibration=True))
            found = {}
            for walked, _, names in os.walk(made.folder):
                for name in names:
                    path = os.path.join(walked, name)
                    with open(path, "rb") as file:
                        found[os.path.relpath(path, made.folder)] = file.read()
            files[health_on] = found
        self.assertEqual(set(files[True]) - set(files[False]), {"health.csv"})
        for name, data in files[False].items():
            if name == "README.txt":
                continue
            self.assertEqual(files[True][name], data, name)
        with_line = files[True]["README.txt"].decode("utf-8").split("\n")
        without_line = files[False]["README.txt"].decode("utf-8").split("\n")
        self.assertEqual([line for line in with_line if not line.startswith("  health.csv")], without_line)


class Flags(Temporary):
    """**Each flag at its edge**: raised past it, not at it."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup())

    def flags_after(self, name, change):
        """The flags' codes and words, and the outcome, once `change` has edited a copy's health.csv,
        its rows first made calm, nothing near a flag: 70 KB free, 66 KB the least since boot, the CPU
        at 40 %, the chip at 50 °C."""
        folder = self.copy_of(self.made, name)

        def calm_then_changed(rows):
            for row in rows:
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "66"
                row["cpu_percent"] = "40.0"
                row["chip_c"] = "50.0"
            change(rows)

        change_health(folder, calm_then_changed)
        experiment, outcome, out, report = self.analyzed(folder, name + "_out")
        self.assertEqual(experiment.problems, [])
        flags = outcome["health"]["flags"]
        return [flag["code"] for flag in flags], [flag["words"] for flag in flags], outcome, report

    def test_plenty_of_internal_ram_flags_nothing(self):
        def roomy(rows):
            for row in rows:
                row["internal_free_kb"] = str(max(int(row["internal_free_kb"]), 64))
                row["internal_min_kb"] = "64"
        codes, _, _, report = self.flags_after("roomy", roomy)
        self.assertEqual(codes, [])
        self.assertIn("✓ Nothing to flag", section_of(report, "### Board health"))

    def test_internal_ram_under_the_reports_guard(self):
        def one_dip(rows):
            for row in rows:
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "66"
            rows[20]["internal_free_kb"] = "47"
        codes, words, outcome, _ = self.flags_after("guard", one_dip)
        self.assertEqual(codes, ["report_guard"])
        self.assertIn("internal RAM fell to 47 KB, under the 48 KB the board's report is begun with", words[0])
        self.assertEqual(outcome["health"]["lowest_internal_kb"], 47)

    def test_internal_ram_at_48_kb_flags_nothing(self):
        def at_the_guard(rows):
            rows[20]["internal_free_kb"] = "48"
        codes, _, outcome, _ = self.flags_after("at_guard", at_the_guard)
        self.assertEqual(codes, [])
        self.assertEqual(outcome["health"]["lowest_internal_kb"], 48)

    def test_internal_ram_at_32_kb_is_under_the_guard_alone(self):
        def at_the_floor(rows):
            rows[30]["internal_free_kb"] = "32"
        codes, words, _, _ = self.flags_after("at_floor", at_the_floor)
        self.assertEqual(codes, ["report_guard"])
        self.assertTrue(words[0].startswith("internal RAM fell to 32 KB, under the 48 KB"), words[0])

    def test_internal_ram_under_32_kb(self):
        def starved(rows):
            for row in rows:
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "66"
            rows[30]["internal_free_kb"] = "31"
        codes, words, _, _ = self.flags_after("starved", starved)
        # The lower flag in place of the higher one: one flag for one dip.
        self.assertEqual(codes, ["low_ram"])
        self.assertIn("internal RAM fell to 31 KB, under 32 KB", words[0])

    def test_the_low_water_mark_counts_only_where_it_fell_during_the_run(self):
        # A mark already low at the first row is the boot's own: no flag.
        def booted_low(rows):
            for row in rows:
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "30"
        codes, _, outcome, _ = self.flags_after("booted_low", booted_low)
        self.assertEqual(codes, [])
        self.assertEqual(outcome["health"]["lowest_internal_kb"], 70)

        # A mark that fell during the run, between two reads that saw nothing of it: flagged.
        def fell(rows):
            for number, row in enumerate(rows):
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "66" if number < 40 else "40"
        codes, words, outcome, _ = self.flags_after("fell", fell)
        self.assertEqual(codes, ["report_guard"])
        self.assertEqual(outcome["health"]["lowest_internal_kb"], 40)

    def test_each_boots_marks_from_its_own_first_row(self):
        # The second boot's mark begins lower than the first's ended: its boot's own, not a fall in
        # the run, as its first row says what it was at its start.
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": 30.0, "internal_free_kb": 70, "internal_min_kb": 66,
                   "psram_free_kb": 100, "chip_c": 40.0} for second in range(10, 40)],
                 [{"time_us": 1_000_000 * second, "cpu_percent": 30.0, "internal_free_kb": 70, "internal_min_kb": 40,
                   "psram_free_kb": 100, "chip_c": 40.0} for second in range(2, 20)]]
        summary = health.summarize(boots)
        self.assertEqual((summary["lowest_internal_kb"], summary["lowest_internal_from"]), (70, "reads"))
        self.assertEqual(summary["flags"], [])
        # Falling within the second boot, it counts.
        boots[1][5]["internal_min_kb"] = 39
        summary = health.summarize(boots)
        self.assertEqual((summary["lowest_internal_kb"], summary["lowest_internal_from"]), (39, "low_water_marks"))
        self.assertEqual([flag["code"] for flag in summary["flags"]], ["report_guard"])
        # A read as low as the marks: the read's, a value the board did have free at once.
        boots[0][7]["internal_free_kb"] = 39
        summary = health.summarize(boots)
        self.assertEqual((summary["lowest_internal_kb"], summary["lowest_internal_from"]), (39, "reads"))
        self.assertTrue(summary["flags"][0]["words"].startswith("internal RAM fell to 39 KB, under the 48 KB"),
                        summary["flags"][0]["words"])

    def test_nothing_to_flag_claims_only_what_was_read(self):
        def no_chip(rows):
            for row in rows:
                row["chip_c"] = ""
        codes, _, _, report = self.flags_after("no_chip", no_chip)
        self.assertEqual(codes, [])
        section = section_of(report, "### Board health")
        self.assertIn("✓ Nothing to flag: internal RAM stayed at 48 KB or more, the CPU under 90 % or there for a "
                      "second at most. Not read in any row: the chip's temperature.", section)
        self.assertNotIn("70 °C or less", section)

        def nothing(rows):
            for row in rows:
                for name in health.VALUES:
                    row[name] = ""
        codes, _, outcome, report = self.flags_after("nothing", nothing)
        self.assertEqual(codes, [])
        self.assertEqual((outcome["health"]["lowest_internal_kb"], outcome["health"]["lowest_internal_from"]),
                         (None, None))
        section = section_of(report, "### Board health")
        self.assertIn("Nothing to flag, as nothing a flag looks at was read. Not read in any row: the internal RAM, the "
                      "CPU's load, the chip's temperature.", section)
        self.assertNotIn("✓", section)

    def test_the_cpu_over_90_for_longer_than_a_second(self):
        def busy(rows):
            for row in rows:
                row["cpu_percent"] = "40.0"
            for number in (10, 11, 12):
                rows[number]["cpu_percent"] = "95.5"
        codes, words, outcome, _ = self.flags_after("busy", busy)
        self.assertEqual(codes, ["busy"])
        self.assertEqual(words, ["the CPU was over 90 % busy for 3 s from 9 s into the run, 95.5 % at most"])
        self.assertEqual(outcome["health"]["busy"], [{"boot": 1, "from_s": 9.0, "seconds": 3.0, "greatest": 95.5}])

    def test_the_cpu_over_90_for_one_second_or_at_90_flags_nothing(self):
        def short(rows):
            for row in rows:
                row["cpu_percent"] = "40.0"
            rows[10]["cpu_percent"] = "99.9"
            # 90 % itself is not over 90.
            for number in (20, 21, 22):
                rows[number]["cpu_percent"] = "90.0"
        codes, _, _, _ = self.flags_after("short", short)
        self.assertEqual(codes, [])

    def test_a_late_reading_covers_the_time_since_the_row_before(self):
        # A core held busy delays the main loop that reads it: one row over 90 % that came 1.6 s
        # after the row before is 1.6 s over it, longer than a second.
        def late(rows):
            rows[30]["cpu_percent"] = "97.0"
            for later in range(30, len(rows)):
                rows[later]["time_us"] = str(int(rows[later]["time_us"]) + 600_000)
        codes, words, outcome, _ = self.flags_after("late", late)
        self.assertEqual(codes, ["busy"])
        self.assertEqual(words, ["the CPU was over 90 % busy for 2 s from 29 s into the run, 97.0 % at most"])
        spell = outcome["health"]["busy"][0]
        self.assertAlmostEqual(spell["seconds"], 1.6)
        self.assertAlmostEqual(spell["from_s"], 29.0)

        # Two rows over it, the second 3 s late: one spell of 4 s, the rows joined whatever the gap.
        def held(rows):
            rows[10]["cpu_percent"] = "99.0"
            rows[11]["cpu_percent"] = "95.0"
            for later in range(11, len(rows)):
                rows[later]["time_us"] = str(int(rows[later]["time_us"]) + 3_000_000)
        codes, words, _, _ = self.flags_after("held", held)
        self.assertEqual(words, ["the CPU was over 90 % busy for 5 s from 9 s into the run, 99.0 % at most"])

    def test_the_first_rows_load_covers_the_second_before_it(self):
        # The file's first row has no row before it: its load is the second before, the reading
        # before Start, so two busy rows from the first are a spell of 2 s, from the run's start.
        def from_the_start(rows):
            rows[0]["cpu_percent"] = "96.0"
            rows[1]["cpu_percent"] = "96.0"
        codes, words, outcome, _ = self.flags_after("start", from_the_start)
        self.assertEqual(words, ["the CPU was over 90 % busy for 2 s from 0 s into the run, 96.0 % at most"])
        self.assertEqual(outcome["health"]["busy"][0]["from_s"], 0.0)

    def test_a_spell_to_the_last_row(self):
        def to_the_end(rows):
            rows[-2]["cpu_percent"] = "93.0"
            rows[-1]["cpu_percent"] = "94.0"
        codes, words, outcome, _ = self.flags_after("end", to_the_end)
        self.assertEqual(codes, ["busy"])
        self.assertEqual(outcome["health"]["busy"][0]["seconds"], 2.0)

    def test_rows_too_far_apart_are_not_readings_in_a_row(self):
        # 11 s between two rows is not one reading late: the later covers its own second alone.
        def apart(rows):
            rows[10]["cpu_percent"] = "99.0"
            rows[11]["cpu_percent"] = "99.0"
            for later in range(11, len(rows)):
                rows[later]["time_us"] = str(int(rows[later]["time_us"]) + 10_000_000)
        codes, _, _, _ = self.flags_after("apart", apart)
        self.assertEqual(codes, [])

        # 10 s between them is still the reading before: one spell from row 9 to row 11.
        def within(rows):
            rows[10]["cpu_percent"] = "99.0"
            rows[11]["cpu_percent"] = "99.0"
            for later in range(11, len(rows)):
                rows[later]["time_us"] = str(int(rows[later]["time_us"]) + 9_000_000)
        codes, words, _, _ = self.flags_after("within", within)
        self.assertEqual(words, ["the CPU was over 90 % busy for 11 s from 9 s into the run, 99.0 % at most"])

    def test_two_seconds_over_90_in_a_row_flag(self):
        def two(rows):
            for row in rows:
                row["cpu_percent"] = "40.0"
            rows[5]["cpu_percent"] = "90.1"
            rows[6]["cpu_percent"] = "91.0"
        codes, words, _, _ = self.flags_after("two", two)
        self.assertEqual(codes, ["busy"])
        self.assertIn("for 2 s from 4 s into the run, 91.0 % at most", words[0])

    def test_a_hot_chip(self):
        def hot(rows):
            for row in rows:
                row["chip_c"] = "55.0"
            rows[40]["chip_c"] = "72.5"
        codes, words, _, _ = self.flags_after("hot", hot)
        self.assertEqual(codes, ["hot"])
        self.assertEqual(words, ["the chip reached 72.5 °C, over 70 °C"])

    def test_a_chip_at_70_is_not_hot(self):
        def warm(rows):
            for row in rows:
                row["chip_c"] = "70.0"
        codes, _, _, _ = self.flags_after("warm", warm)
        self.assertEqual(codes, [])

    def test_every_flag_at_once_in_order(self):
        def everything(rows):
            for row in rows:
                row["internal_free_kb"] = "70"
                row["internal_min_kb"] = "66"
                row["cpu_percent"] = "40.0"
                row["chip_c"] = "50.0"
            rows[3]["internal_free_kb"] = "20"
            rows[7]["cpu_percent"] = "99.0"
            rows[8]["cpu_percent"] = "99.0"
            rows[9]["chip_c"] = "80.0"
        codes, _, _, report = self.flags_after("everything", everything)
        self.assertEqual(codes, ["low_ram", "busy", "hot"])
        section = section_of(report, "### Board health")
        self.assertEqual(section.count("\n- "), 3)


class Malformed(Temporary):
    """**A malformed health.csv is a problem with the folder**, each line named and left out."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup())

    def test_a_malformed_line_is_named_and_left_out(self):
        folder = self.copy_of(self.made, "bad_cell")
        rows = health_rows(folder)
        rows[4][1] = "busy"
        write_health(folder, rows)
        experiment, outcome, out, _ = self.analyzed(folder, "bad_cell_out")
        self.assertEqual(experiment.problems, ["health.csv line 5: cpu_percent busy is not a number: left out"])
        self.assertEqual(outcome["health"]["rows"], len(rows) - 2)
        with open(os.path.join(out, "check.csv"), newline="", encoding="utf-8") as file:
            checked = list(csv.DictReader(file))
        self.assertIn("health.csv line 5", " ".join(row["reason"] for row in checked if row["verdict"] == "problem"))
        # A problem with the folder makes the exit status 1.
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            status = analyze.main([folder, "--out", os.path.join(self.folder, "bad_cell_main")])
        self.assertEqual(status, analyze.EXIT_FAILED)

    def test_each_kind_of_malformed_line(self):
        folder = self.copy_of(self.made, "kinds")
        rows = health_rows(folder)
        rows[2][0] = "12.5"           # a time that is not whole
        rows[3][2] = "70.5"           # a KB that is not whole
        rows[4][5] = "130.0"          # a temperature the sensor cannot read
        rows[5][1] = "-1.0"           # a load below 0
        rows[6][4] = "nan"            # not a number
        rows[7] = rows[7] + ["9"]     # a cell more than the header
        rows[8][3] = "-3"             # memory below 0
        write_health(folder, rows)
        experiment, outcome, _, _ = self.analyzed(folder, "kinds_out")
        self.assertEqual(experiment.problems, [
            "health.csv line 3: time_us 12.5 is not a whole number of µs: left out",
            "health.csv line 4: internal_free_kb 70.5 is not a whole number of KB: left out",
            "health.csv line 5: chip_c 130.0 is outside -40 to 125: left out",
            "health.csv line 6: cpu_percent -1.0 is outside 0 to 100: left out",
            "health.csv line 7: psram_free_kb nan is not a number: left out",
            "health.csv: 2 more malformed line(s) left out"])
        self.assertEqual(outcome["health"]["rows"], len(rows) - 1 - 7)

    def test_numbers_only_as_the_board_prints_them(self):
        # Every one of these reads as a number in Python, and none is one the board prints.
        header = ",".join(health.COLUMNS)
        lines = ["1e6,10.0,70,66,100,40.0", "-5,10.0,70,66,100,40.0", "2000000,1e1,70,66,100,40.0",
                 "3000000,10.0,66.0,66,100,40.0", "4000000,10.0,-3,66,100,40.0", "5000000,10.0,70,66,-1,40.0",
                 "6000000,+5,70,66,100,40.0", "7000000,10.0,70,66,100,inf", "8000000, 12.5 ,70,66,100,-12.5"]
        boots, problems = health.read((header + "\n" + "\n".join(lines) + "\n").encode())
        self.assertEqual(problems, [
            "health.csv line 2: time_us 1e6 is not a whole number of µs: left out",
            "health.csv line 3: time_us -5 is not a whole number of µs: left out",
            "health.csv line 4: cpu_percent 1e1 is not a number: left out",
            "health.csv line 5: internal_free_kb 66.0 is not a whole number of KB: left out",
            "health.csv line 6: internal_free_kb -3 is below 0 KB: left out",
            "health.csv: 3 more malformed line(s) left out"])
        # The one good line, its spaces around a cell let go, a temperature below 0 kept.
        self.assertEqual(boots, [[{"time_us": 8_000_000, "cpu_percent": 12.5, "internal_free_kb": 70,
                                   "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": -12.5}]])
        # The three past the first five, each its own kind.
        _, problems = health.read((header + "\n" + "\n".join(lines[5:]) + "\n").encode())
        self.assertEqual(problems, ["health.csv line 2: psram_free_kb -1 is below 0 KB: left out",
                                    "health.csv line 3: cpu_percent +5 is not a number: left out",
                                    "health.csv line 4: chip_c inf is not a number: left out"])

    def test_a_header_naming_a_column_twice_reads_no_row(self):
        data = ("time_us,cpu_percent,internal_free_kb,internal_free_kb,psram_free_kb,chip_c\n"
                "1000000,10.0,70,66,100,40.0\n").encode()
        boots, problems = health.read(data)
        self.assertEqual(boots, [])
        self.assertEqual(problems, ["health.csv lacks the column(s) protocol.md gives it: internal_min_kb",
                                    "health.csv names a column twice: internal_free_kb"])

    def test_a_header_with_spaces_is_read_by_name(self):
        data = (" time_us , cpu_percent,internal_free_kb,internal_min_kb,psram_free_kb,chip_c \n"
                "1000000,10.0,70,66,100,40.0\n").encode()
        boots, problems = health.read(data)
        self.assertEqual(problems, [])
        self.assertEqual(boots[0][0]["chip_c"], 40.0)

    def test_empty_cells_are_no_value_not_a_problem(self):
        folder = self.copy_of(self.made, "empty_cells")
        rows = health_rows(folder)
        for row in rows[1:]:
            row[1] = ""
            row[5] = ""
        write_health(folder, rows)
        experiment, outcome, _, report = self.analyzed(folder, "empty_cells_out")
        self.assertEqual(experiment.problems, [])
        self.assertIsNone(outcome["health"]["values"]["cpu_percent"])
        self.assertIn("| CPU load (%) | – | – | – | 0 |", section_of(report, "### Board health"))

    def test_a_cut_last_line_and_the_header(self):
        folder = self.copy_of(self.made, "cut")
        path = os.path.join(folder, "health.csv")
        with open(path, "rb") as file:
            data = file.read()
        with open(path, "wb") as file:
            file.write(data[:-7])
        experiment, outcome, _, _ = self.analyzed(folder, "cut_out")
        self.assertEqual(experiment.problems, ["health.csv's last line is cut short, without its line end: left out"])
        self.assertEqual(outcome["health"]["rows"], len(health_rows(self.made.folder)) - 2)

        folder = self.copy_of(self.made, "header")
        rows = health_rows(folder)
        rows[0][1] = "load"
        write_health(folder, rows)
        experiment, _, _, _ = self.analyzed(folder, "header_out")
        self.assertEqual(experiment.problems, ["health.csv lacks the column(s) protocol.md gives it: cpu_percent",
                                               "health.csv has column(s) protocol.md does not give it: load"])

        folder = self.copy_of(self.made, "empty")
        write_health(folder, [])
        experiment, outcome, _, report = self.analyzed(folder, "empty_out")
        self.assertEqual(experiment.problems, ["health.csv is empty: not even its header"])
        self.assertIn("No row with a time: nothing to draw.", section_of(report, "### Board health"))


class Boots(Temporary):
    """**An experiment a reset cut**: health.csv's rows of two boots, on one time axis, a restart
    marked."""

    def test_two_boots(self):
        made = fake_experiment.make_reset_experiment(self.folder, quiet_setup(), 4, 30_000_000)
        rows = health_rows(made.folder)[1:]
        times = [int(row[0]) for row in rows]
        self.assertEqual(sum(1 for earlier, later in zip(times, times[1:]) if later < earlier), 1)
        experiment, outcome, out, report = self.analyzed(made.folder, "boots_out")
        self.assertEqual(experiment.problems, [])
        self.assertEqual(outcome["health"]["boots"], 2)
        self.assertEqual(outcome["health"]["rows"], len(rows))
        section = section_of(report, "### Board health")
        self.assertIn(f"{len(rows)} rows over", section)
        self.assertIn(" in 2 boots.", section)
        link = re.findall(r"\((charts/[^)]+_board_health\.svg)\)", section)[0]
        self.assertIn("a restart", read_text(os.path.join(out, *link.split("/"))))
        # Every phase placed in one boot or the other.
        self.assertEqual({boot for _, boot, _, _ in outcome["health"]["phases"]}, {0, 1})

    def test_a_busy_spell_in_the_second_boot(self):
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": 30.0, "internal_free_kb": 70, "internal_min_kb": 66,
                   "psram_free_kb": 100, "chip_c": 40.0} for second in range(10, 40)],
                 [{"time_us": 1_000_000 * second, "cpu_percent": 95.0 if second in (5, 6) else 30.0,
                   "internal_free_kb": 70, "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.0}
                  for second in range(2, 20)]]
        summary = health.summarize(boots)
        self.assertEqual(summary["boots"], 2)
        self.assertEqual([flag["words"] for flag in summary["flags"]],
                         ["the CPU was over 90 % busy for 2 s from 2 s into boot 2's rows, 95.0 % at most"])


class TwoCores(Temporary):
    """**A health.csv of firmware 0.7 on**, two cores': each core's load in two columns appended,
    `cpu_percent` the busier core's. Read, drawn, tabled and summed as such; a one-core file reads
    as it always did."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup())
        cls.folder_two = cls.two_core_copy(cls.made, "two")
        cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(cls.folder_two, "two_out")

    @classmethod
    def two_core_copy(cls, made, name):
        """A copy of the experiment whose health.csv has each core's load appended: core 1's the
        fake's `cpu_percent`, the busier, and core 0's half of it; an empty load empty in both."""
        parent = os.path.join(cls.folder, name)
        copied = os.path.join(parent, made.id)
        shutil.copytree(made.folder, copied)
        rows = health_rows(copied)
        load = rows[0].index("cpu_percent")
        written = [rows[0] + list(health.CORE_COLUMNS)]
        for row in rows[1:]:
            core_1 = row[load]
            core_0 = f"{float(core_1) / 2:.1f}" if core_1 else ""
            written.append(row + [core_0, core_1])
        write_health(copied, written)
        return copied

    def loads(self, name):
        """A column of the two-core health.csv, as numbers, its empty cells left out."""
        rows = health_rows(self.folder_two)
        position = rows[0].index(name)
        return [float(row[position]) for row in rows[1:] if row[position]]

    def test_read_with_no_problem_each_core_summed(self):
        self.assertEqual(self.experiment.problems, [])
        member = self.outcome["health"]
        self.assertEqual(member["cores"], 2)
        for name in health.CORE_COLUMNS:
            values = self.loads(name)
            self.assertEqual(member["values"][name]["greatest"], max(values), name)
            self.assertEqual(member["values"][name]["rows"], len(values), name)

    def test_the_section_names_both_cores(self):
        section = section_of(self.report, "### Board health")
        self.assertIn("The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle "
                      "task, each core's own beside it", section)
        self.assertNotIn("its one core", section)
        core_0 = self.loads("cpu0_percent")
        self.assertIn(f"| Core 0 load, the system's (%) | {min(core_0):.1f} | {max(core_0):.1f} |", section)
        self.assertIn("| Core 1 load, the measurement's (%) |", section)
        self.assertIn("| CPU load, the busier core (%) |", section)
        self.assertIn("core 0's load muted under core 1's", section)
        link = re.findall(r"\((charts/[^)]+_board_health\.svg)\)", section)[0]
        chart = read_text(os.path.join(self.out, *link.split("/")))
        for label in ("core 1, the measurement", "core 0, the system", "CPU load (%)"):
            self.assertIn(label, chart)

    def test_experiments_csv_ends_with_each_cores_greatest(self):
        with open(os.path.join(self.out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        count = len(health.CORE_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-count:]), health.CORE_SUMMARY_COLUMNS)
        values = dict(zip(rows[0], rows[1]))
        self.assertEqual(float(values["cpu0_percent_max"]), max(self.loads("cpu0_percent")))
        self.assertEqual(float(values["cpu1_percent_max"]), max(self.loads("cpu1_percent")))
        # The busier core's greatest stays where it was, the first of the health's four.
        self.assertEqual(float(values["cpu_percent_max"]), max(self.loads("cpu_percent")))

    def test_a_one_core_file_reads_as_before(self):
        _, outcome, out, report = self.analyzed(self.made.folder, "one_out")
        self.assertEqual(outcome["health"]["cores"], 1)
        section = section_of(report, "### Board health")
        self.assertIn("its one core spent outside FreeRTOS's idle task", section)
        self.assertNotIn("Core 0 load", section)
        self.assertIn("| CPU load (%) |", section)
        with open(os.path.join(out, "experiments.csv"), newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        self.assertEqual(rows[1][-len(health.CORE_SUMMARY_COLUMNS):], [""] * len(health.CORE_SUMMARY_COLUMNS))
        self.assertEqual(health.core_summary_columns(None), dict.fromkeys(health.CORE_SUMMARY_COLUMNS))

    def test_a_busy_spell_names_the_busier_core(self):
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": 95.0 if second in (5, 6, 7) else 30.0,
                   "internal_free_kb": 70, "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.0,
                   "cpu0_percent": 20.0, "cpu1_percent": 95.0 if second in (5, 6, 7) else 30.0}
                  for second in range(2, 20)]]
        summary = health.summarize(boots)
        self.assertEqual(summary["cores"], 2)
        self.assertEqual([flag["words"] for flag in summary["flags"]],
                         ["the busier core was over 90 % busy for 3 s from 2 s into the run, 95.0 % at most"])
        calm = [[dict(row, cpu_percent=30.0, cpu1_percent=30.0) for row in boots[0]]]
        summary = health.summarize(calm)
        summary["series"] = calm
        self.assertIn("the busier core under 90 % or there for a second at most",
                      health.nothing_to_flag_words(summary))

    def test_a_cores_load_is_checked_as_the_cpus(self):
        header = ",".join(health.COLUMNS + health.CORE_COLUMNS)
        lines = ["1000000,40.0,70,66,100,40.0,12.5,40.0", "2000000,40.0,70,66,100,40.0,100.5,40.0",
                 "3000000,40.0,70,66,100,40.0,12.5,busy", "4000000,,70,66,100,40.0,,"]
        boots, problems = health.read((header + "\n" + "\n".join(lines) + "\n").encode())
        self.assertEqual(problems, ["health.csv line 3: cpu0_percent 100.5 is outside 0 to 100: left out",
                                    "health.csv line 4: cpu1_percent busy is not a number: left out"])
        self.assertEqual(boots, [[{"time_us": 1_000_000, "cpu_percent": 40.0, "internal_free_kb": 70,
                                   "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.0,
                                   "cpu0_percent": 12.5, "cpu1_percent": 40.0},
                                  {"time_us": 4_000_000, "cpu_percent": None, "internal_free_kb": 70,
                                   "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.0,
                                   "cpu0_percent": None, "cpu1_percent": None}]])
        # One core's column alone is no problem either: each is read where it is.
        boots, problems = health.read((",".join(health.COLUMNS + ("cpu1_percent",)) + "\n"
                                       "1000000,40.0,70,66,100,40.0,40.0\n").encode())
        self.assertEqual(problems, [])
        self.assertEqual(boots[0][0]["cpu1_percent"], 40.0)
        self.assertNotIn("cpu0_percent", boots[0][0])


class Reading(unittest.TestCase):
    """**health.py's own rules**, on rows given here."""

    def test_rows_split_where_the_time_goes_back(self):
        data = ("time_us,cpu_percent,internal_free_kb,internal_min_kb,psram_free_kb,chip_c\n"
                "5000000,10.0,70,66,100,40.0\n6000000,,70,66,,\n\n2000000,12.5,69,65,100,41.5\n").encode()
        boots, problems = health.read(data)
        self.assertEqual(problems, [])
        self.assertEqual([[row["time_us"] for row in rows] for rows in boots], [[5_000_000, 6_000_000], [2_000_000]])
        self.assertIsNone(boots[0][1]["cpu_percent"])
        self.assertIsNone(boots[0][1]["psram_free_kb"])
        self.assertIsInstance(boots[1][0]["internal_free_kb"], int)

    def test_a_time_that_repeats_starts_no_boot(self):
        # As telemetry.csv's runs, a boot begins only where the clock goes back.
        data = ("time_us,cpu_percent,internal_free_kb,internal_min_kb,psram_free_kb,chip_c\n"
                "5000000,10.0,70,66,100,40.0\n5000000,11.0,70,66,100,40.0\n4999999,12.0,70,66,100,40.0\n").encode()
        boots, problems = health.read(data)
        self.assertEqual(problems, [])
        self.assertEqual([len(rows) for rows in boots], [2, 1])

    def test_boots_on_one_time_axis_a_gap_apart(self):
        boots = [[{"time_us": 1_000_000 * second} for second in range(5, 16)],
                 [{"time_us": 1_000_000 * second} for second in range(2, 7)]]
        offsets, starts = health.timeline(boots)
        # The second boot begins 2 s after the first's 10 s of rows.
        self.assertEqual(offsets, [(0.0, 5_000_000), (12.0, 2_000_000)])
        self.assertEqual(starts, [12.0])

    def test_columns_in_another_order_read_by_name(self):
        data = ("chip_c,time_us,psram_free_kb,internal_min_kb,internal_free_kb,cpu_percent\n"
                "40.5,1000000,100,66,70,12.0\n").encode()
        boots, problems = health.read(data)
        self.assertEqual(problems, [])
        self.assertEqual(boots[0][0], {"time_us": 1_000_000, "cpu_percent": 12.0, "internal_free_kb": 70,
                                       "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.5})

    def test_a_long_run_is_thinned_and_keeps_its_spikes(self):
        # A ripple, so that every stretch has a least and a greatest of its own, and two spikes.
        times = list(range(20_001))
        values = [50.0 + time % 7 for time in times]
        values[12_345] = 99.0
        values[54] = 1.0
        kept = health.thinned(times, values)
        # 1,000 at most, as doc/analysis.md says, whatever the count's remainder.
        self.assertLessEqual(len(kept), 1000)
        self.assertIn((12_345, 99.0), kept)
        self.assertIn((54, 1.0), kept)
        self.assertEqual(kept, sorted(kept))
        # A short run whole; a missing value left out.
        self.assertEqual(health.thinned([1, 2, 3], [5.0, None, 6.0]), [(1, 5.0), (3, 6.0)])

    def test_a_long_runs_chart_stays_small(self):
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": 30.0 + (second % 7), "internal_free_kb": 70,
                   "internal_min_kb": 66, "psram_free_kb": 100, "chip_c": 40.0} for second in range(30_000)]]
        summary = health.summarize(boots)
        summary["series"] = boots
        summary["phases"] = []
        content = health.chart(summary, analyze.health_writers(), analyze.SVG)
        self.assertLess(len(content.encode("utf-8")), 200_000)
        self.assertIn("Time into the run (min)", content)

    def test_the_columns_take_each_values_extreme(self):
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": 20.0 + second, "internal_free_kb": 80 - second,
                   "internal_min_kb": 70, "psram_free_kb": 18_000 + 10 * (second % 3), "chip_c": 40.0 + second / 10}
                  for second in range(10)]]
        columns = health.summary_columns(health.summarize(boots))
        self.assertEqual(columns, {"cpu_percent_max": 29.0, "internal_free_min_kb": 71, "psram_free_min_kb": 18_000,
                                   "chip_c_max": 40.9})
        self.assertEqual(list(columns), list(health.SUMMARY_COLUMNS))

    def test_seconds_and_rows(self):
        boots = [[{"time_us": 1_000_000 * second, "cpu_percent": None, "internal_free_kb": None,
                   "internal_min_kb": None, "psram_free_kb": None, "chip_c": None} for second in range(5)]]
        summary = health.summarize(boots)
        self.assertEqual((summary["rows"], summary["seconds"], summary["lowest_internal_kb"], summary["flags"]),
                         (5, 4.0, None, []))


def window_row(kind, run, start_s, end_s, sweep=None, leg=None, attempt=None):
    """**A points.csv row as `phases` reads one**: its kind, the run of telemetry.csv the analyzer
    placed it in (None for none), its window in seconds, and its sweep, leg and attempt."""
    return types.SimpleNamespace(kind=kind, segment=run, start_us=int(start_s * 1e6), end_us=int(end_s * 1e6),
                                 sweep=sweep, leg=leg, attempt=attempt, has_window=lambda: True)


def boot_rows(first_s, last_s):
    """A boot's health.csv rows, a second apart from `first_s` to `last_s`, only their times."""
    return [{"time_us": 1_000_000 * second} for second in range(first_s, last_s + 1)]


class Phases(unittest.TestCase):
    """**The phases shaded behind the chart**, each on the boot it happened in: the silences, and
    each sweep's legs merged from their dwells."""

    @staticmethod
    def experiment(rows, runs):
        """An experiment as `phases` reads one: its rows, and its telemetry.csv's runs' spans in µs."""
        return types.SimpleNamespace(rows=rows, telemetry=types.SimpleNamespace(
            spans=[(first * 1e6, last * 1e6) for first, last in runs]))

    def test_two_sweeps_legs_and_both_silences(self):
        rows = [window_row("silence", 0, 1, 6), window_row("zero_before", 0, 7, 8)]
        for sweep, start in ((1, 10), (2, 50)):
            rows += [window_row("dwell", 0, start + 5 * point, start + 5 * point + 4, sweep, "up", 1)
                     for point in range(3)]
            rows += [window_row("dwell", 0, start + 20 + 5 * point, start + 20 + 5 * point + 4, sweep, "down", 1)
                     for point in range(2)]
        rows.append(window_row("silence_after", 0, 90, 95))
        found = health.phases(self.experiment(rows, [(0, 100)]), [boot_rows(1, 99)])
        self.assertEqual(found, [("silence", 0, 1_000_000, 6_000_000), ("up", 0, 10_000_000, 24_000_000),
                                 ("down", 0, 30_000_000, 39_000_000), ("up", 0, 50_000_000, 64_000_000),
                                 ("down", 0, 70_000_000, 79_000_000), ("silence", 0, 90_000_000, 95_000_000)])

    def test_a_leg_is_not_merged_across_sweeps(self):
        # Two sweeps of up legs alone, one after the other: a leg each.
        rows = [window_row("dwell", 0, 10, 14, 1, "up", 1), window_row("dwell", 0, 15, 19, 1, "up", 1),
                window_row("dwell", 0, 30, 34, 2, "up", 1), window_row("dwell", 0, 35, 39, 2, "up", 1)]
        found = health.phases(self.experiment(rows, [(0, 50)]), [boot_rows(1, 49)])
        self.assertEqual(found, [("up", 0, 10_000_000, 19_000_000), ("up", 0, 30_000_000, 39_000_000)])

    def test_a_leg_is_not_merged_across_boots(self):
        # The same sweep, attempt and leg on either side of a reset: two legs, one on each boot.
        rows = [window_row("dwell", 0, 10, 14, 1, "up", 1), window_row("dwell", 0, 15, 19, 1, "up", 1),
                window_row("dwell", 1, 5, 9, 1, "up", 1), window_row("dwell", 1, 10, 14, 1, "up", 1)]
        found = health.phases(self.experiment(rows, [(0, 30), (0, 20)]), [boot_rows(1, 29), boot_rows(1, 19)])
        self.assertEqual(found, [("up", 0, 10_000_000, 19_000_000), ("up", 1, 5_000_000, 14_000_000)])

    def test_a_folder_resumed_from_before_health_csv(self):
        # Boot 1 wrote telemetry and no health row; boot 2 both: boot 1's rows are on no boot of
        # the chart, never on boot 2's time.
        rows = [window_row("silence", 0, 30, 35), window_row("dwell", 0, 40, 45, 1, "up", 1),
                window_row("dwell", 1, 12, 17, 1, "up", 2), window_row("silence_after", 1, 60, 65)]
        boots = [boot_rows(6, 70)]
        experiment = self.experiment(rows, [(28, 50), (5, 71)])
        self.assertEqual(health.boot_runs(experiment, boots), [1])
        # Rows a second or two past the lines at either end, as their seconds fall, still that run's.
        self.assertEqual(health.boot_runs(self.experiment(rows, [(28, 50), (8, 68)]), boots), [1])
        self.assertEqual(health.boot_runs(self.experiment(rows, [(28, 50), (8, 67)]), boots), [None])
        self.assertEqual(health.phases(experiment, boots), [("up", 0, 12_000_000, 17_000_000),
                                                             ("silence", 0, 60_000_000, 65_000_000)])

    def test_a_boot_two_runs_could_be_is_none(self):
        # One boot of rows that either run's span would hold: no phase rather than a guess.
        experiment = self.experiment([window_row("dwell", 0, 10, 14, 1, "up", 1)], [(0, 100), (0, 90)])
        self.assertEqual(health.boot_runs(experiment, [boot_rows(5, 60)]), [None])
        self.assertEqual(health.phases(experiment, [boot_rows(5, 60)]), [])
        # Two boots that both fit one run, and no other: neither is it.
        experiment = self.experiment([], [(0, 100), (200, 300), (400, 500)])
        self.assertEqual(health.boot_runs(experiment, [boot_rows(5, 60), boot_rows(10, 50)]), [None, None])

    def test_as_many_boots_as_runs_pair_in_order(self):
        experiment = self.experiment([window_row("silence", 1, 3, 8)], [(0, 100), (0, 100)])
        self.assertEqual(health.boot_runs(experiment, [boot_rows(1, 99), boot_rows(1, 99)]), [0, 1])
        self.assertEqual(health.phases(experiment, [boot_rows(1, 99), boot_rows(1, 99)]),
                         [("silence", 1, 3_000_000, 8_000_000)])

    def test_rows_in_no_run(self):
        # No telemetry lines at all, one boot of health: by time, the one boot there is.
        experiment = self.experiment([window_row("silence", None, 3, 8)], [])
        self.assertEqual(health.phases(experiment, [boot_rows(1, 20)]), [("silence", 0, 3_000_000, 8_000_000)])
        # A row the analyzer could not place among two runs: left out, even with one boot of health
        # rows, which could be either run's.
        experiment = self.experiment([window_row("silence", None, 3, 8)], [(0, 30), (0, 20)])
        self.assertEqual(health.phases(experiment, [boot_rows(1, 29), boot_rows(1, 19)]), [])
        self.assertEqual(health.phases(experiment, [boot_rows(1, 19)]), [])

    def test_on_a_fake_of_two_sweeps(self):
        folder = tempfile.mkdtemp(prefix="health_phases_")
        try:
            made = fake_experiment.make_experiment(folder, quiet_setup(sweeps=2))
            _, outcome = analyze.analyze([made.folder]).experiments[0]
        finally:
            shutil.rmtree(folder, ignore_errors=True)
        kinds = [kind for kind, _, _, _ in outcome["health"]["phases"]]
        self.assertEqual(kinds, ["silence", "up", "down", "up", "down", "silence"])
        legs = [window for window in made.windows if window.kind == "dwell"]
        ups = [window for window in legs if window.leg == "up" and window.sweep == 1]
        self.assertEqual(outcome["health"]["phases"][1], ("up", 0, min(window.start_us for window in ups),
                                                          max(window.end_us for window in ups)))


class Chart(unittest.TestCase):
    """**The chart as drawn**: the CPU on 0 to 100 %, the memories from 0 without an offset, the
    low-water marks drawn, a restart a rule on every panel, an empty panel saying so."""

    @staticmethod
    def drawn(boots, phases=()):
        summary = health.summarize(boots)
        summary["series"] = boots
        summary["phases"] = list(phases)
        svg = health.chart(summary, analyze.health_writers(), analyze.SVG)
        return svg, re.findall(r"<text[^>]*>([^<]*)</text>", svg)

    @staticmethod
    def rows(first_s, count, psram=lambda second: 18_210 + second % 5, chip=lambda second: 45.0):
        return [{"time_us": 1_000_000 * (first_s + second), "cpu_percent": 30.0, "internal_free_kb": 70,
                 "internal_min_kb": 66, "psram_free_kb": psram(second), "chip_c": chip(second)}
                for second in range(count)]

    def test_axes(self):
        svg, texts = self.drawn([self.rows(3, 300)])
        # The CPU's panel up to 100 %, though the load stays at 30.
        self.assertEqual(texts[texts.index("CPU load (%)") - 1], "100")
        # The PSRAM's few KB of wobble in thousands: plain ticks from 0 to its level, no offset
        # above the panel. Its ticks come after the time axis's, the panel's own the last.
        self.assertFalse([text for text in texts if "e+" in text or text.startswith("+")], texts)
        psram = texts[texts.index("Time into the run (s)") + 1:texts.index("PSRAM free (KB)")]
        self.assertEqual(psram[0], "0")
        self.assertGreaterEqual(max(int(text) for text in psram), 10_000)
        # The internal RAM's least since boot drawn, a solid muted line clipped to its panel, not
        # dotted as a threshold, and named beside the panel.
        self.assertIn("least since boot", texts)
        solid = re.findall(r'<path d="([^"]+)" clip-path="[^"]+" style="fill: none; stroke: '
                           + analyze.MUTED_INK + r'; stroke-width: 1.5', svg)
        self.assertEqual(len(solid), 1)

    def test_memory_panels_begin_at_0(self):
        _, texts = self.drawn([self.rows(3, 60)])
        ram = texts[texts.index("70 °C") + 1:texts.index("Internal RAM free (KB)")]
        self.assertEqual(ram[0], "0")
        tail = texts[texts.index("Time into the run (s)") + 1:texts.index("PSRAM free (KB)")]
        self.assertEqual(tail[0], "0")

    def test_a_restart_is_a_rule_on_every_panel(self):
        svg, texts = self.drawn([self.rows(3, 20), self.rows(2, 20)])
        self.assertIn("a restart", texts)
        rules = re.findall(r'<path d="M ([0-9.]+) [0-9.]+ L ([0-9.]+) [0-9.]+ "[^>]*stroke: '
                           + analyze.SECONDARY_INK, svg)
        vertical = [rule for rule in rules if rule[0] == rule[1]]
        self.assertEqual(len(vertical), len(health.PANELS))
        self.assertEqual(len({rule[0] for rule in vertical}), 1)

    def test_an_empty_panel_says_not_read(self):
        _, texts = self.drawn([self.rows(3, 30, chip=lambda second: None)])
        self.assertEqual(texts.count("not read"), 1)


class NoDwell(Temporary):
    """**A run with no dwell**: the sentence saying nothing was drawn against speed is under that
    heading, after the board's health, never read as part of it."""

    def test_the_sentence_is_not_in_the_health_section(self):
        for health_on in (True, False):
            made = fake_experiment.make_experiment(os.path.join(self.folder, str(health_on)),
                                                   quiet_setup(sweeps=0, health=health_on))
            _, _, _, report = self.analyzed(made.folder, f"out_{health_on}")
            self.assertNotIn("No dwell with a speed", section_of(report, "### Board health"))
            self.assertIn("### Against speed\n\nNo dwell with a speed: nothing to draw.\n", report)
            headings = [line for line in report.split("\n") if line.startswith("### ")]
            files = headings.index("### Files")
            self.assertEqual(headings[files + 1:files + 3], ["### Board health", "### Against speed"])


class DryRun(Temporary):
    """**A dry run records its health too**: the section and the columns, as any run's."""

    def test_a_dry_run(self):
        made = fake_experiment.make_experiment(self.folder, quiet_setup(dry_run=True))
        self.assertIn("health.csv", made.files)
        experiment, outcome, _, report = self.analyzed(made.folder, "dry_out")
        self.assertTrue(experiment.dry_run)
        self.assertTrue(outcome["health"]["recorded"])
        self.assertIn("rows over", section_of(report, "### Board health"))


if __name__ == "__main__":
    unittest.main()
