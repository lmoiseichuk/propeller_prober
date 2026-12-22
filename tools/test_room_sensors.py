#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Each room sensor's own reading in the analyzer, and each made the room's by the board: points.csv's
columns after the watch's (the vibration rule's column follows them from firmware 0.6), set side by
side with the room's, on experiments tools/fake_experiment.py makes.

    python3 -B -m unittest tools/test_room_sensors.py         # from the repository's root
    uv run python -B -m unittest tools/test_room_sensors.py   # through uv, on any system

From firmware 0.4 on, points.csv ends with the SHT45's own temperature and humidity, the BMP280's
own temperature and the AHT20's temperature and humidity, each the window's mean before any offset
(doc/protocol.md, "The CSV files"); the fake writes plausible ones unless told not to. The tests: the
fake's columns and their relation to the room's; a folder with them read without a problem, its
table at the head of the report's *The room's air*, every number from the fake's own cells, the
offset in use named, and the words under it and the air's fact naming the room's as the SHT45's
plus it; the analyzer's points.csv, experiments.csv and analysis.json carrying them, appended after
every column before; a folder from a firmware before them read as before, no problem, no table, its
parts' columns empty; a part that gave nothing, its row dashes and its name said, and without the
SHT45 the room's row too, and where the air came from then; the arithmetic on its own numbers, a
sensor set against the room's only over the windows that have both, a humidity moved to the room's
temperature as the board moves the SHT45's; a part missing from some windows, and a row with no
window; a column the board never writes still a problem; and the fake's other files the same bytes
with the columns or without, its config.json's offset a whole 0 unless one is set.

From firmware 0.5 on, points.csv ends with each part's reading made the room's by the board, its own
plus its offset from config.json, and config.json names the BMP280's and the AHT20's offsets and the
part the room's temperature came from at Start; while the SHT45 is silent, the room's temperature is
the BMP280's made the room's. The tests: a folder with them, the BMP280 the room's in three windows,
read without a problem, its table of the parts made the room's -- each one's own, the offset
config.json names, "none set" where it names none, the board's made the room's and that less the
room's, every number from the fake's own cells, and how many windows had the room's temperature from
each part -- the facts naming the BMP280's windows, the analyzer's points.csv, experiments.csv and
analysis.json carrying them, appended after every column before; firmware 0.4's folder read exactly
as before, its report's room section the old table and its new columns empty; the arithmetic on its
own numbers; and the fake's 0.4 folder the same bytes as its 0.5 one but for points.csv's five last
columns and config.json's three members. Each class makes its folders in a temporary folder of its
own and removes it afterwards.
"""
import csv
import dataclasses
import json
import math
import os
import re
import shutil
import sys
import tempfile
import unittest

#: This folder, tools/: the analyzer's and the fake's.
TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import fake_experiment  # noqa: E402
from analyzer import air, health  # noqa: E402

#: The room sensors' table's header in the report.
TABLE_HEADER = ("| Sensor | Temperature (°C) | Its range (°C) | Above the room's (°C) | Humidity (%) | Its range (%) "
                "| At the room's temperature (%) | Windows |")
#: The words after the table, on why the sensors differ.
WHY = "Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand"


#: The table of each part made the room's in the report, from firmware 0.5 on.
CORRECTED_HEADER = ("| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) "
                    "| Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |")


def quiet_setup(**changes):
    """**The fake's default setup with one microphone**, which keeps the files small, **as firmware 0.4
    wrote it**, without the parts made the room's, and `changes`: the classes of firmware 0.5's
    columns ask for them with `corrected_columns=True`. Without the vibration's watch and ceiling
    either, whose `watch_vibration` column firmware 0.6 appends after the parts made the room's, so
    that the room sensors' columns are points.csv's last here, as firmware 0.4 and 0.5 wrote them
    (test_analyze.py's `VibrationLimits` reads a folder with it)."""
    return dataclasses.replace(fake_experiment.Setup(microphones=("bottom",), corrected_columns=False,
                                                     vibration_limits=False), **changes)


def read_text(path):
    """A text file, in UTF-8, as the analyzer writes every one."""
    with open(path, encoding="utf-8") as file:
        return file.read()


def csv_rows(path):
    """A CSV file's rows, the header first, as lists of cells."""
    with open(path, newline="", encoding="utf-8") as file:
        return list(csv.reader(file))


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


def table_rows(section, header=TABLE_HEADER):
    """**The room sensors' table's rows** in a section, each a list of its cells, stripped; empty
    without the table. `header`, the table's header line: the parts' own, or from firmware 0.5 on
    the parts made the room's."""
    lines = section.split("\n")
    if header not in lines:
        return []
    number = lines.index(header) + 2
    rows = []
    while number < len(lines) and lines[number].startswith("|"):
        rows.append([cell.strip() for cell in lines[number].split("|")[1:-1]])
        number += 1
    return rows


def column_values(points, name):
    """**A column of the fake's points.csv as numbers**, None for an empty cell, a row a window."""
    header = points[0]
    position = header.index(name)
    values = []
    for row in points[1:]:
        cell = row[position] if position < len(row) else ""
        values.append(float(cell) if cell != "" else None)
    return values


def assert_in_turn(test, header, names, last=False):
    """**`names` in a CSV header one after another, in their order**, the first found by its name
    wherever the header has it: columns appended in turn, each run after the one before; with
    `last`, the header's last columns too."""
    start = header.index(names[0])
    test.assertEqual(tuple(header[start:start + len(names)]), tuple(names), header)
    if last:
        test.assertEqual(start + len(names), len(header), header)


def cells_named(header, row, names):
    """**A row's cells under the columns `names`**, each found by its name in `header`, never by its
    place, so that a column appended later moves nothing read here; a row cut short reads empty."""
    cells = []
    for name in names:
        position = header.index(name)
        cells.append(row[position] if position < len(row) else "")
    return cells


def present(values):
    """The values that are there."""
    return [value for value in values if value is not None]


def span(low, high):
    """**A range as the report's table prints one**, to 0.01: "37.53 to 37.54", or one number where
    both ends agree there."""
    if f"{low:.2f}" == f"{high:.2f}":
        return f"{low:.2f}"
    return f"{low:.2f} to {high:.2f}"


def moved(percent, from_c, to_c):
    """**A humidity moved from one temperature to another**, the vapour pressure kept, worked here
    from the fake's own Magnus formula (fake_experiment.py's `saturation_hpa`), not the analyzer's."""
    return percent * fake_experiment.saturation_hpa(from_c) / fake_experiment.saturation_hpa(to_c)


def analysis_member(out):
    """analysis.json's first experiment's `room_sensor_readings`."""
    with open(os.path.join(out, "analysis.json"), encoding="utf-8") as file:
        return json.load(file)["experiments"][0]["room_sensor_readings"]


class Temporary(unittest.TestCase):
    """A temporary folder for the class's experiments, removed after its last test."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="room_sensors_test_")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    @classmethod
    def analyzed(cls, setup, name):
        """A fake made with `setup`, analysed and its outputs written: (the `Made`, its experiment,
        its outcome, the output folder, report.md's text)."""
        made = fake_experiment.make_experiment(os.path.join(cls.folder, name), setup)
        return (made,) + cls.analyzed_folder(made.folder, name)

    @classmethod
    def analyzed_folder(cls, folder, name):
        """A folder already made, perhaps changed by hand, analysed and its outputs written: (its
        experiment, its outcome, the output folder, report.md's text)."""
        analysis = analyze.analyze([folder])
        experiment, outcome = analysis.experiments[0]
        out = os.path.join(cls.folder, name + "_out")
        analyze.write_outputs(analysis, out)
        return experiment, outcome, out, read_text(os.path.join(out, analyze.REPORT_FILE))


class WithTheColumns(Temporary):
    """**An experiment from firmware 0.4 on**, the room's temperature 3 °C below the SHT45's own, as
    on the bench: the table, the columns and analysis.json, each from the fake's own cells."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made, cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(
            quiet_setup(room_temperature_offset_c=-3.0), "made")
        cls.points = csv_rows(os.path.join(cls.made.folder, "points.csv"))

    def test_the_fake_appends_the_five_columns_last(self):
        self.assertEqual(tuple(self.points[0][-5:]), air.ROOM_SENSOR_COLUMNS)
        self.assertEqual(self.points[0][-6], "watch_speed")
        room = column_values(self.points, "room_temperature_c")
        room_percent = column_values(self.points, "room_humidity_percent")
        sht45 = column_values(self.points, "sht45_temperature_c")
        sht45_percent = column_values(self.points, "sht45_humidity_percent")
        bmp280 = column_values(self.points, "bmp280_temperature_c")
        aht20 = column_values(self.points, "aht20_temperature_c")
        aht20_percent = column_values(self.points, "aht20_humidity_percent")
        for window in range(len(room)):
            # The room's the SHT45's plus the offset, -3 °C, each printed to 0.01.
            self.assertAlmostEqual(room[window], sht45[window] - 3.0, delta=0.0101)
            # The SHT45's humidity moved to the room's temperature, the vapour pressure kept, is the
            # room's: Magnus over water, as the board moves it.
            moved = sht45_percent[window] * (fake_experiment.saturation_hpa(sht45[window])
                                             / fake_experiment.saturation_hpa(room[window]))
            self.assertAlmostEqual(moved, room_percent[window], delta=0.02)
            self.assertAlmostEqual(bmp280[window] - sht45[window], 0.05, delta=0.0101)
            self.assertAlmostEqual(aht20[window] - sht45[window], -0.3, delta=0.0101)
            self.assertAlmostEqual(aht20_percent[window] - sht45_percent[window], 1.5, delta=0.0101)

    def test_no_problem_with_the_folder(self):
        self.assertEqual(self.experiment.problems, [])
        self.assertEqual(self.outcome["verdict"], "passed")

    def test_the_table_opens_the_rooms_air(self):
        section = section_of(self.report, "### The room's air")
        paragraphs = section.split("\n\n")
        self.assertTrue(paragraphs[1].startswith("Each room sensor's own reading over the run beside the room's"),
                        paragraphs[1])
        self.assertIn("the SHT45's plus the offset in use, -3 °C (`calibration.room_temperature_offset_c` in "
                      "config.json), its humidity moved to that temperature.", paragraphs[1])
        self.assertEqual(paragraphs[2].split("\n")[0], TABLE_HEADER)
        # Why the three differ after it: where each stands, each part's accuracy, a humidity's
        # temperature.
        self.assertTrue(paragraphs[3].startswith(WHY), paragraphs[3])
        for words in ("the SHT45 stands in its slot beside the perfboard", "±0.1 °C and ±1 % for the SHT45",
                      "±0.3 °C and ±2 % for the AHT20", "±0.5 °C at 25 °C for the BMP280, whose temperature is its die's",
                      "the same air reads higher where it is cooler"):
            self.assertIn(words, paragraphs[3])
        # The window's table after them, its words naming the room's columns as the SHT45's plus the
        # offset, as the table above shows the SHT45's own apart.
        self.assertTrue(paragraphs[4].startswith("Each window's air, the means of the BMP280's reads and of the room's "
                                                 "temperature and humidity, the SHT45's plus -3 °C, inside it, "),
                        paragraphs[4])
        self.assertNotIn("No reading at all", section)
        self.assertNotIn("dashes", section)

    def test_the_air_fact_names_the_rooms_as_the_sht45s_plus_the_offset(self):
        fact = [line for line in self.report.split("\n") if line.startswith("- **Air:**")]
        self.assertEqual(len(fact), 1, fact)
        self.assertTrue(fact[0].endswith("and the room's temperature and humidity, the SHT45's plus -3 °C"), fact[0])
        self.assertNotIn("the SHT45's temperature and humidity", fact[0])

    def test_each_row_is_the_fakes_own_cells(self):
        rows = table_rows(section_of(self.report, "### The room's air"))
        self.assertEqual([row[0] for row in rows], ["Room (the SHT45's + offset)", "SHT45, its own",
                                                    "BMP280, its own", "AHT20"])
        room = column_values(self.points, "room_temperature_c")
        room_percent = column_values(self.points, "room_humidity_percent")
        specification = (("room_temperature_c", "room_humidity_percent"),
                         ("sht45_temperature_c", "sht45_humidity_percent"),
                         ("bmp280_temperature_c", None), ("aht20_temperature_c", "aht20_humidity_percent"))
        for row, (temperature_column, humidity_column) in zip(rows, specification):
            temperatures = column_values(self.points, temperature_column)
            self.assertEqual(row[1], f"{sum(temperatures) / len(temperatures):.2f}", row)
            self.assertEqual(row[2], f"{min(temperatures):.2f} to {max(temperatures):.2f}", row)
            self.assertEqual(row[7], str(len(temperatures)), row)
            if humidity_column is None:
                self.assertEqual(row[4:7], ["–", "–", "–"], row)
            else:
                humidities = column_values(self.points, humidity_column)
                self.assertEqual(row[4], f"{sum(humidities) / len(humidities):.2f}", row)
                self.assertEqual(row[5], span(min(humidities), max(humidities)), row)
                # The parts' humidities move by a hundredth or so over the fake's run, as its
                # temperature climbs: a range, its two ends apart; the room's stays at 45 %.
                if humidity_column != "room_humidity_percent":
                    self.assertIn(" to ", row[5], row)
            if temperature_column == "room_temperature_c":
                self.assertEqual((row[3], row[6]), ("–", "–"), row)
                continue
            above = sum(own - room_c for own, room_c in zip(temperatures, room)) / len(room)
            self.assertEqual(row[3], f"{above:.2f}", row)
            if humidity_column is None:
                continue
            at_room = [moved(percent, own, room_c) for percent, own, room_c in zip(humidities, temperatures, room)]
            self.assertEqual(row[6], f"{sum(at_room) / len(at_room):.2f}", row)
        # The SHT45 stands the offset above the room's, as the board made the room's from it, and its
        # humidity at the room's temperature is the room's, as the board moved it there.
        self.assertEqual(rows[1][3], "3.00")
        self.assertEqual(rows[1][6], f"{sum(room_percent) / len(room_percent):.2f}")
        # The AHT20 reads 1.5 % above the SHT45's own, at 0.3 °C cooler: about half of that is its
        # temperature, so at the room's it stands under 1 % above the room's.
        aht20_at_room = float(rows[3][6])
        self.assertGreater(aht20_at_room - float(rows[0][4]), 0.5)
        self.assertLess(aht20_at_room - float(rows[0][4]), 1.0)

    def test_the_analyzers_points_csv_carries_them_last(self):
        rows = csv_rows(os.path.join(self.out, "points.csv"))
        header = rows[0]
        # The parts' own, then each made the room's, then the watch's vibration column alone, which
        # firmware 0.6 appended after them: each found by its name, in its turn, right after the
        # room's air and the wake's columns, which were the last before them, and last of all.
        assert_in_turn(self, header, analyze.AIR_AND_WAKE_COLUMNS[-1:] + air.ROOM_SENSOR_COLUMNS
                       + air.ROOM_CORRECTED_COLUMNS + analyze.APPENDED_UNCHECKED_COLUMNS, last=True)
        # Each made the room's empty for a folder from firmware 0.4, and the vibration's with them.
        later = air.ROOM_CORRECTED_COLUMNS + analyze.APPENDED_UNCHECKED_COLUMNS
        for row in rows[1:]:
            self.assertEqual(cells_named(header, row, later), [""] * len(later))
        for name in air.ROOM_SENSOR_COLUMNS:
            own = column_values(self.points, name)
            written = [float(row[rows[0].index(name)]) for row in rows[1:]]
            self.assertEqual(written, own, name)

    def test_experiments_csv_appends_the_summary_after_the_boards_health(self):
        rows = csv_rows(os.path.join(self.out, "experiments.csv"))
        # Each core's greatest load last of all, empty for a firmware of one core's, as the fake's.
        cores = len(health.CORE_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-cores:]), health.CORE_SUMMARY_COLUMNS)
        self.assertEqual(rows[1][-cores:], [""] * cores)
        rows = [row[:-cores] for row in rows]
        # The parts made the room's last before them, after the parts' own: every one empty for
        # firmware 0.4's.
        corrected = len(air.CORRECTED_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-corrected:]), air.CORRECTED_SUMMARY_COLUMNS)
        self.assertEqual(rows[1][-corrected:], [""] * corrected)
        header = rows[0][:-corrected]
        count = len(air.SENSOR_SUMMARY_COLUMNS)
        self.assertEqual(tuple(header[-count:]), air.SENSOR_SUMMARY_COLUMNS)
        self.assertEqual(tuple(header[-count - len(health.SUMMARY_COLUMNS):-count]), health.SUMMARY_COLUMNS)
        values = dict(zip(header, rows[1]))
        for column, prefix in (("aht20_temperature_c", "aht20_temperature"),
                               ("sht45_humidity_percent", "sht45_humidity"),
                               ("room_temperature_c", "room_temperature")):
            numbers = column_values(self.points, column)
            unit = column.rsplit("_", 1)[1]
            self.assertAlmostEqual(float(values[f"{prefix}_mean_{unit}"]), sum(numbers) / len(numbers), places=9)
            self.assertEqual(float(values[f"{prefix}_low_{unit}"]), min(numbers))
            self.assertEqual(float(values[f"{prefix}_high_{unit}"]), max(numbers))
        self.assertEqual(float(values["room_temperature_offset_c"]), -3.0)
        # Each part's paired numbers against the room's, before the offset's column: the ones to
        # follow run by run.
        self.assertEqual(header[-6:], ["sht45_above_room_c", "bmp280_above_room_c", "aht20_above_room_c",
                                       "sht45_humidity_at_room_percent", "aht20_humidity_at_room_percent",
                                       "room_temperature_offset_c"])
        room = column_values(self.points, "room_temperature_c")
        for part in ("sht45", "bmp280", "aht20"):
            own = column_values(self.points, f"{part}_temperature_c")
            above = sum(value - room_c for value, room_c in zip(own, room)) / len(room)
            self.assertAlmostEqual(float(values[f"{part}_above_room_c"]), above, places=9)
        aht20 = column_values(self.points, "aht20_temperature_c")
        aht20_percent = column_values(self.points, "aht20_humidity_percent")
        at_room = [moved(percent, own, room_c) for percent, own, room_c in zip(aht20_percent, aht20, room)]
        self.assertAlmostEqual(float(values["aht20_humidity_at_room_percent"]), sum(at_room) / len(at_room), places=6)

    def test_analysis_json_holds_each_window_and_the_run(self):
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        member = document["experiments"][0]["room_sensor_readings"]
        # Apart from config.json's own `room_sensors`, the parts found at Start, which stays as it was.
        self.assertEqual(document["experiments"][0]["config"]["room_sensors"], ["BMP280", "SHT45"])
        self.assertTrue(member["recorded"])
        self.assertEqual(member["offset_c"], -3.0)
        self.assertEqual(member["windows"], len(self.points) - 1)
        self.assertEqual([sensor["sensor"] for sensor in member["sensors"]], ["room", "SHT45", "BMP280", "AHT20"])
        self.assertIsNone(member["sensors"][2]["humidity"])
        self.assertAlmostEqual(member["sensors"][1]["above_room_c"], 3.0, delta=0.006)
        room_percent = column_values(self.points, "room_humidity_percent")
        self.assertAlmostEqual(member["sensors"][1]["humidity_at_room_percent"],
                               sum(room_percent) / len(room_percent), delta=0.01)
        self.assertIsNone(member["sensors"][0]["humidity_at_room_percent"])
        self.assertIsNone(member["sensors"][2]["humidity_at_room_percent"])
        windows = document["experiments"][0]["windows"]
        aht20 = column_values(self.points, "aht20_temperature_c")
        self.assertEqual([window["points_csv_room_sensors"]["aht20_temperature_c"] for window in windows], aht20)
        self.assertEqual(document["analyzer"]["version"], analyze.VERSION)


class BeforeTheColumns(Temporary):
    """**An experiment from a firmware before 0.4**: read as before, no problem and no table, its
    parts' columns empty, the room's own given."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made, cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(
            quiet_setup(sensor_columns=False), "older")
        cls.points = csv_rows(os.path.join(cls.made.folder, "points.csv"))

    def test_the_fake_leaves_them_out(self):
        self.assertEqual(self.points[0][-1], "watch_speed")
        for name in air.ROOM_SENSOR_COLUMNS:
            self.assertNotIn(name, self.points[0])

    def test_no_problem_and_no_table(self):
        self.assertEqual(self.experiment.problems, [])
        self.assertEqual(self.outcome["verdict"], "passed")
        section = section_of(self.report, "### The room's air")
        self.assertNotIn(TABLE_HEADER, section)
        self.assertTrue(section.split("\n\n")[1].startswith("Each window's air"))
        self.assertEqual(analyze.room_sensors_markdown(analyze.room_sensors_summary(self.experiment)), "")

    def test_the_parts_columns_are_empty_the_rooms_given(self):
        rows = csv_rows(os.path.join(self.out, "experiments.csv"))
        values = dict(zip(rows[0], rows[1]))
        for name in air.SENSOR_SUMMARY_COLUMNS:
            if name.startswith("room_"):
                self.assertNotEqual(values[name], "", name)
            else:
                self.assertEqual(values[name], "", name)
        room = column_values(self.points, "room_temperature_c")
        self.assertEqual(float(values["room_temperature_low_c"]), min(room))
        # The analyzer's points.csv: the parts' own, then each made the room's, then the watch's
        # vibration column, all empty here, in a folder from before all three.
        points = csv_rows(os.path.join(self.out, "points.csv"))
        header = points[0]
        appended = air.ROOM_SENSOR_COLUMNS + air.ROOM_CORRECTED_COLUMNS + analyze.APPENDED_UNCHECKED_COLUMNS
        assert_in_turn(self, header, appended, last=True)
        for row in points[1:]:
            self.assertEqual(cells_named(header, row, appended), [""] * len(appended))
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            document = json.load(file)
        member = document["experiments"][0]["room_sensor_readings"]
        self.assertFalse(member["recorded"])
        self.assertIsNone(member["sensors"][3]["temperature"])
        self.assertEqual(document["experiments"][0]["windows"][0]["points_csv_room_sensors"], {})


class APartSilent(Temporary):
    """**A part that gave nothing**: its row dashes, its name said, its columns empty, and no problem
    with the folder."""

    def test_the_aht20_and_the_bmp280_silent(self):
        made, experiment, _, out, report = self.analyzed(quiet_setup(aht20=False, room_sensors=("SHT45",)), "two")
        self.assertEqual(experiment.problems, [])
        section = section_of(report, "### The room's air")
        self.assertIn(" No reading at all from the BMP280 and the AHT20: their rows are dashes.", section)
        self.assertNotIn("The air's density took", section)
        rows = table_rows(section)
        self.assertEqual(rows[2], ["BMP280, its own", "–", "–", "–", "–", "–", "–", "0"])
        self.assertEqual(rows[3], ["AHT20", "–", "–", "–", "–", "–", "–", "0"])
        self.assertNotEqual(rows[1][1], "–")
        values = dict(zip(*csv_rows(os.path.join(out, "experiments.csv"))))
        for name in ("aht20_temperature_mean_c", "aht20_humidity_high_percent", "bmp280_temperature_low_c"):
            self.assertEqual(values[name], "", name)
        self.assertNotEqual(values["sht45_temperature_mean_c"], "")

    def test_the_aht20_alone_silent(self):
        _, _, _, _, report = self.analyzed(quiet_setup(aht20=False), "one")
        section = section_of(report, "### The room's air")
        self.assertIn(" No reading at all from the AHT20: its row is dashes.", section)
        self.assertNotIn("No reading at all from the BMP280", section)

    def test_without_the_sht45_the_rooms_goes_with_it(self):
        # No SHT45: the room's temperature and humidity are empty, as the board writes them; the
        # SHT45 is named, the room's row counted among the dashes, and where the air's temperature
        # and humidity came from instead said, as the window table's last column gives it.
        _, experiment, _, _, report = self.analyzed(quiet_setup(room_sensors=("BMP280",)), "no_sht45")
        section = section_of(report, "### The room's air")
        self.assertIn(" No reading at all from the SHT45, and so none for the room's: their rows are dashes. The "
                      "air's density took config.json's temperature in its place, or an assumed one, and 50 % "
                      "humidity, as the window table's last column says.", section)
        rows = table_rows(section)
        self.assertEqual(rows[0][1:], ["–", "–", "–", "–", "–", "–", "0"])
        self.assertEqual(rows[1][1:], ["–", "–", "–", "–", "–", "–", "0"])
        # The AHT20 and the BMP280 stand above no room's temperature: none to set them against.
        self.assertEqual(rows[2][3], "–")
        self.assertEqual(rows[3][3], "–")
        self.assertEqual(rows[3][6], "–")
        self.assertNotEqual(rows[3][4], "–")
        self.assertEqual(experiment.problems, [])

    def test_no_room_sensor_at_all(self):
        # Neither the SHT45 nor the BMP280, the AHT20 still measured: three parts named, four rows of
        # dashes.
        _, experiment, _, _, report = self.analyzed(quiet_setup(room_sensors=()), "none")
        section = section_of(report, "### The room's air")
        self.assertIn(" No reading at all from the SHT45 and the BMP280, and so none for the room's: their rows "
                      "are dashes.", section)
        rows = table_rows(section)
        self.assertEqual([row[7] for row in rows], ["0", "0", "0", str(len(experiment.rows))])
        self.assertEqual(experiment.problems, [])


class Arithmetic(unittest.TestCase):
    """**The numbers on their own** (tools/analyzer/air.py): each part set against the room's only
    over the windows that have both; a mean and a range over the windows that have a value."""

    def window(self, room_c, sht45_c, aht20_c, room_percent=50.0, aht20_percent=None):
        """One window's columns, the BMP280's and the SHT45's humidity left out."""
        return {"room_temperature_c": room_c, "room_humidity_percent": room_percent, "sht45_temperature_c": sht45_c,
                "aht20_temperature_c": aht20_c, "aht20_humidity_percent": aht20_percent}

    def test_above_the_room_only_where_both_are(self):
        # The AHT20's first window has no room's temperature beside it: set against none, so its
        # 30 °C there moves neither its difference nor anything else but its own mean.
        windows = [self.window(None, None, 30.0), self.window(20.0, 23.0, 22.0), self.window(21.0, 24.0, 23.0)]
        found = air.room_sensors(windows, -3.0, True)
        by_name = {sensor["sensor"]: sensor for sensor in found["sensors"]}
        self.assertEqual(by_name["AHT20"]["above_room_c"], 2.0)
        self.assertEqual(by_name["AHT20"]["temperature"], {"mean": 25.0, "low": 22.0, "high": 30.0, "windows": 3})
        self.assertEqual(by_name["SHT45"]["above_room_c"], 3.0)
        self.assertIsNone(by_name["room"]["above_room_c"])
        self.assertEqual(by_name["room"]["temperature"]["windows"], 2)
        # No humidity from the AHT20 in any window, and none ever from the BMP280.
        self.assertIsNone(by_name["AHT20"]["humidity"])
        self.assertIsNone(by_name["BMP280"]["temperature"])
        self.assertIsNone(by_name["BMP280"]["humidity"])
        self.assertIsNone(by_name["BMP280"]["above_room_c"])
        self.assertEqual((found["windows"], found["offset_c"], found["recorded"]), (3, -3.0, True))

    def test_no_window(self):
        found = air.room_sensors([], 0.0, True)
        self.assertEqual(found["windows"], 0)
        self.assertTrue(all(sensor["temperature"] is None for sensor in found["sensors"]))
        self.assertEqual(analyze.room_sensors_markdown(found), "")

    def test_the_summary_columns(self):
        self.assertEqual(air.sensor_summary_columns(None), dict.fromkeys(air.SENSOR_SUMMARY_COLUMNS))
        self.assertEqual(air.SENSOR_SUMMARY_COLUMNS[:3], ("room_temperature_mean_c", "room_temperature_low_c",
                                                          "room_temperature_high_c"))
        self.assertEqual(air.SENSOR_SUMMARY_COLUMNS[-1], "room_temperature_offset_c")
        windows = [self.window(20.0, 23.0, 22.0, 40.0, 45.0), self.window(21.0, 24.0, None, 42.0, None)]
        columns = air.sensor_summary_columns(air.room_sensors(windows, -3.0, True))
        self.assertEqual((columns["room_humidity_mean_percent"], columns["room_humidity_low_percent"],
                          columns["room_humidity_high_percent"]), (41.0, 40.0, 42.0))
        self.assertEqual((columns["aht20_temperature_mean_c"], columns["aht20_humidity_high_percent"]), (22.0, 45.0))
        self.assertIsNone(columns["bmp280_temperature_mean_c"])
        self.assertIsNone(columns["sht45_humidity_mean_percent"])
        self.assertEqual(columns["room_temperature_offset_c"], -3.0)
        # The paired numbers: the SHT45 3 °C above in both windows, the AHT20 2 °C above in its one.
        self.assertEqual((columns["sht45_above_room_c"], columns["aht20_above_room_c"]), (3.0, 2.0))
        self.assertIsNone(columns["bmp280_above_room_c"])
        self.assertAlmostEqual(columns["aht20_humidity_at_room_percent"], moved(45.0, 22.0, 20.0), places=9)
        self.assertIsNone(columns["sht45_humidity_at_room_percent"])
        self.assertEqual(len(air.SENSOR_SUMMARY_COLUMNS), 7 * 3 + 5 + 1)

    def test_a_range_that_is_one_number(self):
        found = air.room_sensors([self.window(20.0, 23.0, 22.0, 40.0, 45.0)] * 2, 0.0, True)
        markdown = analyze.room_sensors_markdown(found)
        rows = table_rows(markdown)
        self.assertEqual(rows[3], ["AHT20", "22.00", "22.00", "2.00", "45.00", "45.00",
                                   f"{moved(45.0, 22.0, 20.0):.2f}", "2"])
        # No offset: the room's is the SHT45's own, its humidity moved nowhere.
        self.assertIn("0 °C, none set (`calibration.room_temperature_offset_c` in config.json), so the room's is the "
                      "SHT45's own. Each value", markdown)
        self.assertNotIn("its humidity moved to that temperature", markdown)

    def test_a_humidity_moved_to_another_temperature(self):
        # protocol.md's example: 41.2 % at the SHT45's 28.1 °C is 49.2 % in a room at 25.1 °C.
        self.assertAlmostEqual(air.humidity_moved_percent(41.2, 28.1, 25.1), 49.2, delta=0.05)
        self.assertAlmostEqual(air.humidity_moved_percent(41.2, 28.1, 25.1), moved(41.2, 28.1, 25.1), places=9)
        # The same temperature moves nothing; cooler air reads higher, warmer lower; never past 100 %.
        self.assertEqual(air.humidity_moved_percent(45.0, 21.5, 21.5), 45.0)
        self.assertLess(air.humidity_moved_percent(45.0, 21.5, 24.5), 45.0)
        self.assertEqual(air.humidity_moved_percent(90.0, 28.0, 20.0), 100.0)

    def test_humidity_at_the_rooms_only_where_all_three_are(self):
        # The AHT20's humidity at the room's temperature from the windows with its temperature, its
        # humidity and the room's temperature: the second window has no humidity, the third no room's;
        # the fourth has no room's humidity, which moving the AHT20's to the room's temperature does
        # not need.
        windows = [self.window(20.0, 23.0, 22.0, 40.0, 45.0), self.window(21.0, 24.0, 23.0, 41.0, None),
                   self.window(None, None, 24.0, None, 60.0), self.window(21.0, 24.0, 23.0, None, 50.0)]
        found = air.room_sensors(windows, -3.0, True)
        by_name = {sensor["sensor"]: sensor for sensor in found["sensors"]}
        self.assertAlmostEqual(by_name["AHT20"]["humidity_at_room_percent"],
                               (moved(45.0, 22.0, 20.0) + moved(50.0, 23.0, 21.0)) / 2, places=9)
        self.assertEqual(by_name["AHT20"]["above_room_c"], 2.0)
        self.assertIsNone(by_name["room"]["humidity_at_room_percent"])
        self.assertIsNone(by_name["BMP280"]["humidity_at_room_percent"])
        # The SHT45's humidity left out of these windows: none at the room's either.
        self.assertIsNone(by_name["SHT45"]["humidity_at_room_percent"])


class FileChecks(Temporary):
    """**points.csv as the analyzer checks it**: the five columns allowed, read by name in any order,
    a cell that is no number no value; a column the board never writes still a problem."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "made"), quiet_setup())

    def changed(self, name, change):
        """A copy of the fake's folder, points.csv's rows changed by `change(rows)`: its experiment."""
        copied = os.path.join(self.folder, name, self.made.id)
        shutil.copytree(self.made.folder, copied)
        path = os.path.join(copied, "points.csv")
        rows = csv_rows(path)
        change(rows)
        with open(path, "w", newline="", encoding="utf-8") as file:
            file.write("".join(",".join(row) + "\n" for row in rows))
        return analyze.analyze([copied]).experiments[0][0]

    def test_columns_in_another_order_and_a_cell_that_is_no_number(self):
        def swap(rows):
            # The AHT20's two columns before the SHT45's, and a dash in the first window's AHT20.
            for row in rows:
                row[-5:] = row[-2:] + row[-5:-2]
            rows[1][-5] = "-"

        experiment = self.changed("swapped", swap)
        self.assertEqual(experiment.problems, [])
        first = experiment.rows[0].room_sensor_columns
        self.assertIsNone(first["aht20_temperature_c"])
        self.assertEqual(first["sht45_temperature_c"], float(csv_rows(os.path.join(
            self.made.folder, "points.csv"))[1][-5]))

    def test_a_part_missing_from_some_windows(self):
        # The AHT20's two cells empty in the first two windows: its Windows count and its numbers
        # against the room's come from the windows it has, never from the run's.
        points = csv_rows(os.path.join(self.made.folder, "points.csv"))

        def blanked(rows):
            for row in rows[1:3]:
                row[-2:] = ["", ""]

        experiment = self.changed("aht20_partly", blanked)
        self.assertEqual(experiment.problems, [])
        markdown = analyze.room_sensors_markdown(analyze.room_sensors_summary(experiment))
        rows = table_rows(markdown)
        windows = len(points) - 1
        self.assertEqual([row[7] for row in rows], [str(windows)] * 3 + [str(windows - 2)])
        room = column_values(points, "room_temperature_c")[2:]
        room_percent = column_values(points, "room_humidity_percent")[2:]
        aht20 = column_values(points, "aht20_temperature_c")[2:]
        aht20_percent = column_values(points, "aht20_humidity_percent")[2:]
        above = sum(own - room_c for own, room_c in zip(aht20, room)) / len(aht20)
        self.assertEqual(rows[3][3], f"{above:.2f}")
        self.assertEqual(rows[3][1], f"{sum(aht20) / len(aht20):.2f}")
        at_room = [moved(percent, own, room_c) for percent, own, room_c in zip(aht20_percent, aht20, room)]
        self.assertEqual(rows[3][6], f"{sum(at_room) / len(at_room):.2f}")
        self.assertEqual(len(room_percent), windows - 2)
        self.assertNotIn("No reading at all", markdown)

    def test_a_row_with_no_window_is_left_out(self):
        # A row whose start_us and end_us are empty gives no window: the run's numbers come from the
        # others alone, as the room's air's table takes them.
        points = csv_rows(os.path.join(self.made.folder, "points.csv"))
        start = points[0].index("start_us")
        end = points[0].index("end_us")

        def no_window(rows):
            rows[1][start] = ""
            rows[1][end] = ""
            rows[1][-5] = "99.00"

        experiment = self.changed("no_window", no_window)
        found = analyze.room_sensors_summary(experiment)
        self.assertEqual(found["windows"], len(points) - 2)
        sht45 = column_values(points, "sht45_temperature_c")[1:]
        by_name = {sensor["sensor"]: sensor for sensor in found["sensors"]}
        self.assertEqual(by_name["SHT45"]["temperature"]["high"], max(sht45))
        self.assertAlmostEqual(by_name["SHT45"]["temperature"]["mean"], sum(sht45) / len(sht45), places=9)

    def test_a_column_the_board_never_writes_is_a_problem(self):
        def renamed(rows):
            rows[0][-1] = "aht20_pressure_pa"

        experiment = self.changed("renamed", renamed)
        self.assertIn("points.csv has column(s) protocol.md does not give it: aht20_pressure_pa", experiment.problems)
        self.assertNotIn("aht20_humidity_percent", experiment.rows[0].room_sensor_columns)


class TheFakesOtherFiles(Temporary):
    """**The columns change no other file**: the fake's values come from the window's number alone,
    never from its generator, so every other file is the same bytes with them or without, and
    points.csv's every line the same up to them."""

    def test_the_same_bytes_with_the_columns_or_without(self):
        files = {}
        for columns_on in (True, False):
            made = fake_experiment.make_experiment(os.path.join(self.folder, str(columns_on)),
                                                   quiet_setup(sensor_columns=columns_on, vibration=True))
            found = {}
            for walked, _, names in os.walk(made.folder):
                for name in names:
                    path = os.path.join(walked, name)
                    with open(path, "rb") as file:
                        found[os.path.relpath(path, made.folder)] = file.read()
            files[columns_on] = found
        self.assertEqual(set(files[True]), set(files[False]))
        for name, data in files[False].items():
            if name == "points.csv":
                continue
            self.assertEqual(files[True][name], data, name)
        with_lines = files[True]["points.csv"].decode("utf-8").split("\n")
        without_lines = files[False]["points.csv"].decode("utf-8").split("\n")
        self.assertEqual(len(with_lines), len(without_lines))
        for with_line, without_line in zip(with_lines, without_lines):
            if not without_line:
                self.assertEqual(with_line, "")
                continue
            self.assertTrue(with_line.startswith(without_line + ","), with_line)
            self.assertEqual(with_line.count(","), without_line.count(",") + 5)

    def test_the_offset_moves_only_the_parts_own(self):
        # An offset set: config.json's member and the parts' columns move; the room's columns stay.
        zero = fake_experiment.make_experiment(os.path.join(self.folder, "zero"), quiet_setup())
        set_three = fake_experiment.make_experiment(os.path.join(self.folder, "three"),
                                                    quiet_setup(room_temperature_offset_c=-3.0))
        for name in ("telemetry.csv", "events.csv", "index.csv", "README.txt"):
            with open(os.path.join(zero.folder, name), "rb") as first, \
                    open(os.path.join(set_three.folder, name), "rb") as second:
                self.assertEqual(first.read(), second.read(), name)
        # The default's offset a whole 0, as the fake has always written it, so that its config.json
        # is the same bytes as before the parts' columns; one set, the number set.
        config_text = read_text(os.path.join(zero.folder, "config.json"))
        self.assertIn('"room_temperature_offset_c": 0,', config_text)
        with open(os.path.join(zero.folder, "config.json"), encoding="utf-8") as file:
            self.assertIs(type(json.load(file)["calibration"]["room_temperature_offset_c"]), int)
        with open(os.path.join(set_three.folder, "config.json"), encoding="utf-8") as file:
            self.assertEqual(json.load(file)["calibration"]["room_temperature_offset_c"], -3.0)
        before = csv_rows(os.path.join(zero.folder, "points.csv"))
        after = csv_rows(os.path.join(set_three.folder, "points.csv"))
        self.assertEqual([row[:-5] for row in before], [row[:-5] for row in after])
        self.assertEqual(column_values(after, "sht45_temperature_c"),
                         [round(value + 3.0, 2) for value in column_values(before, "sht45_temperature_c")])
        self.assertTrue(math.isclose(column_values(before, "sht45_humidity_percent")[0], 45.0))


def fives_setup(**changes):
    """**Firmware 0.5's folder, as on the bench**: the SHT45's and the BMP280's offsets -3 °C, the
    AHT20's none but its template's 0, and the SHT45 silent in windows 4, 5 and 6, where the room's
    temperature is the BMP280's made the room's; `changes` after."""
    setup = {"corrected_columns": True, "room_temperature_offset_c": -3.0, "bmp280_temperature_offset_c": -3.0,
             "sht45_silent_windows": (4, 5, 6)}
    setup.update(changes)
    return quiet_setup(**setup)


class MadeTheRooms(Temporary):
    """**An experiment from firmware 0.5 on**: each part made the room's by the board, read from
    points.csv's own columns beside the offsets config.json names, never added to again; the BMP280
    the room's in the three windows the SHT45 was silent in."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made, cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(fives_setup(), "fives")
        cls.points = csv_rows(os.path.join(cls.made.folder, "points.csv"))
        with open(os.path.join(cls.made.folder, "config.json"), encoding="utf-8") as file:
            cls.config = json.load(file)

    def test_the_fake_appends_the_five_made_the_rooms_last(self):
        self.assertEqual(tuple(self.points[0][-5:]), air.ROOM_CORRECTED_COLUMNS)
        self.assertEqual(tuple(self.points[0][-10:-5]), air.ROOM_SENSOR_COLUMNS)
        self.assertEqual(self.config["calibration"]["bmp280_temperature_offset_c"], -3.0)
        self.assertEqual(self.config["calibration"]["aht20_temperature_offset_c"], 0)
        self.assertEqual(self.config["room_temperature_from"], "SHT45")
        room = column_values(self.points, "room_temperature_c")
        sht45 = column_values(self.points, "sht45_temperature_c")
        sht45_room = column_values(self.points, "sht45_room_temperature_c")
        bmp280 = column_values(self.points, "bmp280_temperature_c")
        bmp280_room = column_values(self.points, "bmp280_room_temperature_c")
        aht20 = column_values(self.points, "aht20_temperature_c")
        aht20_room = column_values(self.points, "aht20_room_temperature_c")
        for window in range(len(room)):
            self.assertAlmostEqual(bmp280_room[window], bmp280[window] - 3.0, delta=0.0101)
            self.assertAlmostEqual(aht20_room[window], aht20[window], delta=0.0001)
            if window in (4, 5, 6):
                # The SHT45 silent: its columns empty, the room's the BMP280's made the room's.
                self.assertIsNone(sht45[window])
                self.assertIsNone(sht45_room[window])
                self.assertEqual(room[window], bmp280_room[window])
            else:
                self.assertEqual(room[window], sht45_room[window])

    def test_no_problem_with_the_folder(self):
        self.assertEqual(self.experiment.problems, [])
        self.assertEqual(self.outcome["verdict"], "passed")

    def test_the_table_of_the_parts_made_the_rooms(self):
        section = section_of(self.report, "### The room's air")
        paragraphs = section.split("\n\n")
        self.assertTrue(paragraphs[1].startswith("Each room sensor's reading made the room's by the board over the "
                                                 "run"), paragraphs[1])
        self.assertIn("nothing is added here", paragraphs[1])
        windows = len(self.points) - 1
        self.assertIn(f"Of its {windows} windows, the room's temperature was the SHT45's in {windows - 3} and the "
                      "BMP280's in 3, where the SHT45 gave nothing.", paragraphs[1])
        self.assertEqual(paragraphs[2].split("\n")[0], CORRECTED_HEADER)
        self.assertNotIn(TABLE_HEADER, section)
        self.assertTrue(paragraphs[3].startswith(WHY), paragraphs[3])
        self.assertIn("three subtractions from one reading", paragraphs[3])
        # The window's table after them names the BMP280's windows, and both parts as the temperature's
        # stand-ins.
        self.assertIn(f"the temperature the BMP280's made the room's in 3 of the {windows} windows, where the SHT45 "
                      "was silent", paragraphs[4])
        self.assertIn("config.json's temperature for the SHT45's and the BMP280's", paragraphs[4])
        # The table's words say no count of 0, and how the BMP280 is set against the room's.
        self.assertNotIn("in 0", paragraphs[1])
        self.assertIn("the BMP280 never set against itself", paragraphs[1])

    def test_each_row_is_the_fakes_own_cells(self):
        rows = table_rows(section_of(self.report, "### The room's air"), CORRECTED_HEADER)
        self.assertEqual([row[0] for row in rows], ["Room, as the experiments take it", "SHT45", "BMP280", "AHT20"])
        room = column_values(self.points, "room_temperature_c")
        room_percent = column_values(self.points, "room_humidity_percent")
        self.assertEqual(rows[0][3], f"{sum(room) / len(room):.2f}")
        self.assertEqual(rows[0][6], f"{sum(present(room_percent)) / len(present(room_percent)):.2f}")
        self.assertEqual(rows[0][8], str(len(room)))
        for row, part, offset in zip(rows[1:], ("sht45", "bmp280", "aht20"), ("-3", "-3", "0")):
            own = present(column_values(self.points, f"{part}_temperature_c"))
            made = column_values(self.points, f"{part}_room_temperature_c")
            self.assertEqual(row[1], f"{sum(own) / len(own):.2f}", row)
            self.assertEqual(row[2], offset, row)
            self.assertEqual(row[3], f"{sum(present(made)) / len(present(made)):.2f}", row)
            self.assertEqual(row[4], f"{min(present(made)):.2f} to {max(present(made)):.2f}", row)
            # Set against the room's where both are there, the BMP280 never in the windows it gave
            # the room's itself, the SHT45 silent there.
            pairs = [(value, room_c) for window, (value, room_c) in enumerate(zip(made, room))
                     if value is not None and not (part == "bmp280" and window in (4, 5, 6))]
            above = sum(value - room_c for value, room_c in pairs) / len(pairs)
            self.assertEqual(row[5], f"{above:.2f}".replace("-0.00", "0.00"), row)
            self.assertEqual(row[8], str(len(present(made))), row)
        # The SHT45 the room's in its own windows: 0 above it; the BMP280 0.05 °C above, as the fake's
        # parts read, over the SHT45's windows alone; the AHT20 with no offset stands its warmth above.
        self.assertEqual(rows[1][5], "0.00")
        self.assertEqual(rows[2][5], "0.05")
        self.assertEqual(rows[1][8], str(len(room) - 3))
        self.assertEqual(rows[2][7], "–")
        aht20_percent = column_values(self.points, "aht20_room_humidity_percent")
        self.assertEqual(rows[3][6], f"{sum(aht20_percent) / len(aht20_percent):.2f}")
        pairs = [(value, room_c) for value, room_c in zip(aht20_percent, room_percent) if room_c is not None]
        self.assertEqual(rows[3][7], f"{sum(value - room_c for value, room_c in pairs) / len(pairs):.2f}")

    def test_the_facts_name_the_bmp280s_windows(self):
        windows = len(self.points) - 1
        fact = [line for line in self.report.split("\n") if line.startswith("- **Room's temperature:**")]
        self.assertEqual(len(fact), 1, fact)
        self.assertIn(f"or in 3 of the {windows} windows, the SHT45 silent, the BMP280's plus -3 °C "
                      "(`calibration.bmp280_temperature_offset_c` in config.json)", fact[0])
        air_fact = [line for line in self.report.split("\n") if line.startswith("- **Air:**")][0]
        self.assertIn(f"the room's temperature and humidity, the SHT45's plus -3 °C, the temperature the BMP280's made "
                      f"the room's in 3 of the {windows} windows, where the SHT45 was silent", air_fact)
        # Its humidity assumed in those three windows, in place of the SHT45's.
        self.assertIn(f"50 % humidity (assumed) in place of the SHT45's in 3 of the {windows} windows", air_fact)

    def test_the_analyzers_points_csv_carries_them_last(self):
        rows = csv_rows(os.path.join(self.out, "points.csv"))
        # After the parts' own, and before the watch's vibration column alone, which firmware 0.6
        # appended after them and a folder from 0.5 leaves empty: each found by its name.
        assert_in_turn(self, rows[0], air.ROOM_SENSOR_COLUMNS + air.ROOM_CORRECTED_COLUMNS
                       + analyze.APPENDED_UNCHECKED_COLUMNS, last=True)
        for row in rows[1:]:
            self.assertEqual(cells_named(rows[0], row, analyze.APPENDED_UNCHECKED_COLUMNS), [""])
        for name in air.ROOM_CORRECTED_COLUMNS:
            made = column_values(self.points, name)
            written = [float(row[rows[0].index(name)]) if row[rows[0].index(name)] else None for row in rows[1:]]
            self.assertEqual(written, made, name)

    def test_experiments_csv_appends_them_last(self):
        rows = csv_rows(os.path.join(self.out, "experiments.csv"))
        # Last but each core's load, which analyzer 0.19 appended after them.
        cores = len(health.CORE_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-cores:]), health.CORE_SUMMARY_COLUMNS)
        rows = [row[:-cores] for row in rows]
        corrected = len(air.CORRECTED_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-corrected:]), air.CORRECTED_SUMMARY_COLUMNS)
        self.assertEqual(tuple(rows[0][-corrected - len(air.SENSOR_SUMMARY_COLUMNS):-corrected]),
                         air.SENSOR_SUMMARY_COLUMNS)
        values = dict(zip(rows[0], rows[1]))
        self.assertEqual(float(values["bmp280_temperature_offset_c"]), -3.0)
        self.assertEqual(float(values["aht20_temperature_offset_c"]), 0.0)
        self.assertEqual(values["room_temperature_bmp280_windows"], "3")
        room = column_values(self.points, "room_temperature_c")
        room_percent = column_values(self.points, "room_humidity_percent")
        for part in ("sht45", "bmp280", "aht20"):
            made = column_values(self.points, f"{part}_room_temperature_c")
            self.assertAlmostEqual(float(values[f"{part}_room_temperature_mean_c"]),
                                   sum(present(made)) / len(present(made)), places=9)
            # The BMP280 never set against the room's it gave itself, in windows 4 to 6.
            pairs = [(value, room_c) for window, (value, room_c) in enumerate(zip(made, room))
                     if value is not None and not (part == "bmp280" and window in (4, 5, 6))]
            self.assertAlmostEqual(float(values[f"{part}_room_above_room_c"]),
                                   sum(value - room_c for value, room_c in pairs) / len(pairs), places=9)
        # The humidities, each part's own column's mean, and the AHT20's against the room's, which is
        # the SHT45's alone: never one taken for another.
        for part in ("sht45", "aht20"):
            made = column_values(self.points, f"{part}_room_humidity_percent")
            self.assertAlmostEqual(float(values[f"{part}_room_humidity_mean_percent"]),
                                   sum(present(made)) / len(present(made)), places=9)
        aht20_percent = column_values(self.points, "aht20_room_humidity_percent")
        pairs = [(value, room_c) for value, room_c in zip(aht20_percent, room_percent) if room_c is not None]
        self.assertAlmostEqual(float(values["aht20_room_humidity_above_room_percent"]),
                               sum(value - room_c for value, room_c in pairs) / len(pairs), places=9)
        self.assertNotAlmostEqual(float(values["aht20_room_humidity_mean_percent"]),
                                  float(values["sht45_room_humidity_mean_percent"]), places=3)
        # Every column of the twelve read.
        for name in air.CORRECTED_SUMMARY_COLUMNS:
            self.assertNotEqual(values[name], "", name)

    def test_analysis_json_holds_them(self):
        member = analysis_member(self.out)
        corrected = member["corrected"]
        windows = len(self.points) - 1
        self.assertEqual(corrected["windows"], windows)
        self.assertEqual(corrected["room_from"], {"SHT45": windows - 3, "BMP280": 3})
        self.assertEqual(corrected["room_none"], 0)
        self.assertEqual([sensor["sensor"] for sensor in corrected["sensors"]], ["SHT45", "BMP280", "AHT20"])
        self.assertEqual([sensor["offset_c"] for sensor in corrected["sensors"]], [-3.0, -3.0, 0.0])
        self.assertEqual([sensor["offset_member"] for sensor in corrected["sensors"]],
                         ["room_temperature_offset_c", "bmp280_temperature_offset_c", "aht20_temperature_offset_c"])
        self.assertIsNone(corrected["sensors"][1]["room_humidity"])
        # The parts' own table's numbers stay beside it, as for firmware 0.4's folder.
        self.assertTrue(member["recorded"])
        with open(os.path.join(self.out, "analysis.json"), encoding="utf-8") as file:
            window = json.load(file)["experiments"][0]["windows"][4]
        self.assertIsNone(window["points_csv_room_sensors"]["sht45_room_temperature_c"])
        self.assertIsNotNone(window["points_csv_room_sensors"]["bmp280_room_temperature_c"])


class AnOffsetNoneSet(Temporary):
    """**An offset config.json does not hold**, as a hand that cleared it with `-` leaves it, null:
    "none set" in the table and null in analysis.json, never a 0 the analyzer made up; the columns
    the board wrote read as they are."""

    def test_none_set_is_said_so(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "cleared"), fives_setup())
        path = os.path.join(made.folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["calibration"]["aht20_temperature_offset_c"] = None
        del config["calibration"]["bmp280_temperature_offset_c"]
        with open(path, "w", encoding="utf-8") as file:
            json.dump(config, file, indent=2)
        analysis = analyze.analyze([made.folder])
        experiment = analysis.experiments[0][0]
        self.assertEqual(analyze.temperature_offsets(experiment), {"SHT45": -3.0, "BMP280": None, "AHT20": None})
        rows = table_rows(analyze.room_sensors_markdown(analyze.room_sensors_summary(experiment)), CORRECTED_HEADER)
        self.assertEqual([row[2] for row in rows], ["–", "-3", "none set", "none set"])
        # experiments.csv writes 0 for one none set, the board's own fallback, as it always has the
        # SHT45's in room_temperature_offset_c; the table and analysis.json keep "none set" apart.
        columns = air.corrected_summary_columns(analyze.room_sensors_summary(experiment)["corrected"])
        self.assertEqual(columns["bmp280_temperature_offset_c"], 0.0)
        self.assertEqual(columns["aht20_temperature_offset_c"], 0.0)
        # The BMP280's windows said with no offset of its own.
        self.assertIn("the BMP280's own, no offset set", analyze.room_temperature_words(experiment))

    def test_a_text_offset_is_read_as_the_board_reads_it(self):
        # A hand wrote the offsets as texts, which the board takes, and copies into the experiment's
        # config.json as written: the analyzer names them as the board used them, never "none set".
        made = fake_experiment.make_experiment(os.path.join(self.folder, "texts"), fives_setup())
        path = os.path.join(made.folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["calibration"]["room_temperature_offset_c"] = " -3 "
        config["calibration"]["bmp280_temperature_offset_c"] = "-3"
        with open(path, "w", encoding="utf-8") as file:
            json.dump(config, file, indent=2)
        experiment = analyze.analyze([made.folder]).experiments[0][0]
        self.assertEqual(analyze.temperature_offsets(experiment), {"SHT45": -3.0, "BMP280": -3.0, "AHT20": 0.0})
        self.assertEqual(analyze.room_temperature_offset(experiment), -3.0)
        rows = table_rows(analyze.room_sensors_markdown(analyze.room_sensors_summary(experiment)), CORRECTED_HEADER)
        self.assertEqual([row[2] for row in rows], ["–", "-3", "-3", "0"])
        self.assertIn("the BMP280's plus -3 °C", analyze.room_temperature_words(experiment))


class TheSht45SilentThroughout(Temporary):
    """**Firmware 0.5's folder without the SHT45**: the room's temperature the BMP280's made the
    room's in every window, said so in every place that names it, never the SHT45's; the BMP280
    never set against itself, so its difference is none rather than a 0 that would look agreed;
    config.json naming the BMP280 as the part at Start. Then the same folder with one window in
    which the BMP280 too gave nothing: that window none's, its temperature config.json's, the BMP280's
    at Start."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.made, cls.experiment, cls.outcome, cls.out, cls.report = cls.analyzed(
            fives_setup(room_sensors=("BMP280",), sht45_silent_windows=()), "no_sht45")
        cls.points = csv_rows(os.path.join(cls.made.folder, "points.csv"))
        with open(os.path.join(cls.made.folder, "config.json"), encoding="utf-8") as file:
            cls.config = json.load(file)

    def test_config_json_names_the_bmp280(self):
        self.assertEqual(self.config["room_temperature_from"], "BMP280")
        # Its temperature at Start the BMP280's made the room's in the first window.
        bmp280_room = column_values(self.points, "bmp280_room_temperature_c")
        self.assertEqual(self.config["room_temperature_c"], bmp280_room[0])
        self.assertEqual(self.experiment.problems, [])

    def test_the_facts_name_the_bmp280_throughout(self):
        fact = [line for line in self.report.split("\n") if line.startswith("- **Room's temperature:**")]
        self.assertEqual(fact, ["- **Room's temperature:** the BMP280's plus -3 °C "
                                "(`calibration.bmp280_temperature_offset_c` in config.json), the SHT45 silent "
                                "throughout: points.csv's room temperature is the room's, as the board corrected it"])
        air_fact = [line for line in self.report.split("\n") if line.startswith("- **Air:**")][0]
        self.assertIn("the room's temperature, the BMP280's made the room's, the SHT45 silent throughout", air_fact)
        self.assertNotIn("the SHT45's temperature and humidity", air_fact)
        self.assertNotIn("the SHT45's plus", air_fact)
        # Throughout, not in some windows of the run.
        self.assertNotIn("where the SHT45 was silent", air_fact)

    def test_the_table_and_its_words(self):
        section = section_of(self.report, "### The room's air")
        windows = len(self.points) - 1
        self.assertIn(f"Of its {windows} windows, the room's temperature was the BMP280's in {windows}, where the "
                      "SHT45 gave nothing.", section)
        self.assertIn("No reading at all from the SHT45: its row is dashes.", section)
        self.assertIn("its temperature made the room's as the SHT45 was silent throughout", section)
        rows = table_rows(section, CORRECTED_HEADER)
        # The BMP280 never set against its own reading: none, not 0.00.
        self.assertEqual(rows[2][5], "–")
        values = dict(zip(*csv_rows(os.path.join(self.out, "experiments.csv"))))
        self.assertEqual(values["bmp280_room_above_room_c"], "")
        self.assertEqual(values["room_temperature_bmp280_windows"], str(windows))
        # The AHT20, never the room's, set against the BMP280's in every window.
        aht20 = column_values(self.points, "aht20_room_temperature_c")
        room = column_values(self.points, "room_temperature_c")
        above = sum(value - room_c for value, room_c in zip(aht20, room)) / len(room)
        self.assertEqual(rows[3][5], f"{above:.2f}")

    def test_a_window_with_neither(self):
        # The BMP280 silent too in window 2: its cells and the room's temperature empty there, as the
        # board writes them; the analyzer takes config.json's temperature, the BMP280's at Start.
        folder = os.path.join(self.folder, "neither")
        shutil.copytree(self.made.folder, folder)
        path = os.path.join(folder, "points.csv")
        rows = csv_rows(path)
        header = rows[0]
        for name in ("room_pressure_pa", "room_temperature_c", "bmp280_temperature_c", "bmp280_room_temperature_c"):
            rows[3][header.index(name)] = ""
        with open(path, "w", newline="", encoding="utf-8") as file:
            csv.writer(file, lineterminator="\n").writerows(rows)
        experiment, _, out, report = self.analyzed_folder(folder, "neither")
        self.assertEqual(experiment.problems, [])
        windows = len(rows) - 1
        self.assertEqual(analyze.room_temperature_sources(experiment), {"SHT45": 0, "BMP280": windows - 1})
        section = section_of(report, "### The room's air")
        self.assertIn(f"Of its {windows} windows, the room's temperature was the BMP280's in {windows - 1}, where the "
                      "SHT45 gave nothing and none in 1, where neither gave one.", section)
        air_fact = [line for line in report.split("\n") if line.startswith("- **Air:**")][0]
        # Still the SHT45 silent throughout, never a claim of its temperature or humidity.
        self.assertIn("the room's temperature, the BMP280's made the room's, the SHT45 silent throughout", air_fact)
        self.assertIn(f"config.json's temperature (the BMP280's at Start) in place of the SHT45's and the BMP280's in 1 "
                      f"of the {windows} windows", air_fact)
        fact = [line for line in report.split("\n") if line.startswith("- **Room's temperature:**")][0]
        self.assertIn("the SHT45 silent throughout", fact)
        # The AHT20 set against the room's only where the room has a temperature: not in window 2.
        aht20 = column_values(rows, "aht20_room_temperature_c")
        room = column_values(rows, "room_temperature_c")
        pairs = [(value, room_c) for value, room_c in zip(aht20, room) if room_c is not None]
        self.assertEqual(len(pairs), windows - 1)
        corrected = analysis_member(out)["corrected"]
        self.assertAlmostEqual(corrected["sensors"][2]["above_room_c"],
                               sum(value - room_c for value, room_c in pairs) / len(pairs), places=9)
        self.assertEqual(corrected["room_none"], 1)


class TheFakesOtherParts(Temporary):
    """**The fake's other parts made the room's**: the AHT20's offset added to its temperature and
    its humidity moved to that temperature by Magnus, as the board moves it; the SHT45 silent at
    Start, config.json naming the BMP280."""

    def test_the_aht20s_offset_and_its_humidity_moved(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "aht20"),
                                               fives_setup(aht20_temperature_offset_c=-2.4))
        points = csv_rows(os.path.join(made.folder, "points.csv"))
        own = column_values(points, "aht20_temperature_c")
        own_percent = column_values(points, "aht20_humidity_percent")
        made_c = column_values(points, "aht20_room_temperature_c")
        made_percent = column_values(points, "aht20_room_humidity_percent")
        for window in range(len(own)):
            # Both printed to 0.01, so within a hundredth and a half of the sum of the printed.
            self.assertAlmostEqual(made_c[window], own[window] - 2.4, delta=0.0151)
            moved = air.humidity_moved_percent(own_percent[window], own[window], own[window] - 2.4)
            self.assertAlmostEqual(made_percent[window], moved, delta=0.05)
            # Cooler air holds less: the humidity made the room's above its own.
            self.assertGreater(made_percent[window], own_percent[window] + 5)
        with open(os.path.join(made.folder, "config.json"), encoding="utf-8") as file:
            self.assertEqual(json.load(file)["calibration"]["aht20_temperature_offset_c"], -2.4)

    def test_the_sht45_silent_at_start(self):
        made = fake_experiment.make_experiment(os.path.join(self.folder, "silent_at_start"),
                                               fives_setup(sht45_silent_windows=(0, 1)))
        with open(os.path.join(made.folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        self.assertEqual(config["room_temperature_from"], "BMP280")
        points = csv_rows(os.path.join(made.folder, "points.csv"))
        self.assertEqual(config["room_temperature_c"], column_values(points, "bmp280_room_temperature_c")[0])
        # Neither part, the typed temperature: firmware 0.5 says so.
        made = fake_experiment.make_experiment(os.path.join(self.folder, "typed"), fives_setup(room_sensors=()))
        with open(os.path.join(made.folder, "config.json"), encoding="utf-8") as file:
            config = json.load(file)
        self.assertEqual((config["room_temperature_from"], config["room_temperature_c"]), ("typed", 21.5))

    def test_neither_part_at_all(self):
        # No room sensor in any window, the SHT45's offset set: no fact of a temperature corrected,
        # as none was measured; the Air fact names the typed temperature as typed, in place of both.
        experiment, _, _, report = self.analyzed(fives_setup(room_sensors=()), "neither_part")[1:]
        self.assertEqual(analyze.room_temperature_sources(experiment), {"SHT45": 0, "BMP280": 0})
        self.assertIsNone(analyze.room_temperature_words(experiment))
        self.assertNotIn("- **Room's temperature:**", report)
        air_fact = [line for line in report.split("\n") if line.startswith("- **Air:**")][0]
        self.assertIn("config.json's temperature (typed at setup)", air_fact)
        self.assertNotIn("the SHT45's plus", air_fact)


class FirmwareFoursReport(Temporary):
    """**A folder from firmware 0.4, without the parts made the room's, read exactly as before**: no
    new arithmetic on it, its room section the parts' own table, its facts as before, its new columns
    in experiments.csv empty and `corrected` null in analysis.json -- whatever offsets its config.json
    may hold."""

    def test_read_as_before(self):
        # The BMP280's offset set in config.json, as a hand might have: still no new arithmetic.
        setup = quiet_setup(room_temperature_offset_c=-3.0, bmp280_temperature_offset_c=-3.0)
        made, experiment, _, out, report = self.analyzed(setup, "fours")
        self.assertIsNone(analyze.room_sensors_summary(experiment)["corrected"])
        self.assertEqual(analyze.bmp280_room_windows(experiment), 0)
        section = section_of(report, "### The room's air")
        self.assertIn(TABLE_HEADER, section)
        self.assertNotIn(CORRECTED_HEADER, section)
        self.assertNotIn("BMP280's made the room's", report)
        fact = [line for line in report.split("\n") if line.startswith("- **Room's temperature:**")][0]
        self.assertEqual(fact, "- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` "
                               "in config.json): points.csv's room temperature and humidity are the room's, as the board "
                               "corrected them")
        values = dict(zip(*csv_rows(os.path.join(out, "experiments.csv"))))
        for name in air.CORRECTED_SUMMARY_COLUMNS:
            self.assertEqual(values[name], "", name)
        self.assertIsNone(analysis_member(out)["corrected"])

    def test_no_offset_no_fact_as_before(self):
        # No offset set and no part made the room's: no "Room's temperature" fact at all, as before;
        # nor for firmware 0.5's folder whose room's temperature was the SHT45's own throughout.
        for corrected in (False, True):
            _, experiment, _, _, report = self.analyzed(quiet_setup(corrected_columns=corrected),
                                                        f"no_offset_{corrected}")
            self.assertIsNone(analyze.room_temperature_words(experiment))
            self.assertNotIn("- **Room's temperature:**", report)


class MadeTheRoomsArithmetic(unittest.TestCase):
    """**The numbers made the room's on their own** (tools/analyzer/air.py): which part gave each
    window's room temperature; each part set against the room's only over the windows that have both;
    an offset none set said so; the summary's columns."""

    def window(self, room_c, sht45_c, bmp280_room_c, sht45_room_c=None, room_percent=None):
        """One window's columns: the room's, the SHT45's own and made the room's, the BMP280's made
        the room's."""
        return {"room_temperature_c": room_c, "room_humidity_percent": room_percent, "sht45_temperature_c": sht45_c,
                "sht45_room_temperature_c": sht45_room_c, "bmp280_room_temperature_c": bmp280_room_c}

    def test_the_part_each_windows_room_came_from(self):
        self.assertEqual(air.room_temperature_from(self.window(21.0, 24.0, 21.1)), "SHT45")
        self.assertEqual(air.room_temperature_from(self.window(21.1, None, 21.1)), "BMP280")
        self.assertIsNone(air.room_temperature_from(self.window(None, None, None)))
        windows = [self.window(21.0, 24.0, 21.1, 21.0), self.window(21.1, None, 21.1), self.window(None, None, None)]
        found = air.corrected_sensors(windows, {"SHT45": -3.0, "BMP280": -3.0, "AHT20": None})
        self.assertEqual((found["room_from"], found["room_none"], found["windows"]), ({"SHT45": 1, "BMP280": 1}, 1, 3))
        by_name = {sensor["sensor"]: sensor for sensor in found["sensors"]}
        # The BMP280 set against the room's only in the window the SHT45 gave it, 0.1 above: never in
        # the window it gave itself, where it would be 0.
        self.assertAlmostEqual(by_name["BMP280"]["above_room_c"], 0.1, places=9)
        self.assertEqual(by_name["BMP280"]["room_temperature"]["windows"], 2)
        self.assertEqual(by_name["SHT45"]["above_room_c"], 0.0)
        self.assertIsNone(by_name["AHT20"]["room_temperature"])
        self.assertIsNone(by_name["AHT20"]["above_room_c"])
        self.assertIsNone(by_name["AHT20"]["offset_c"])
        self.assertEqual(found["room"]["temperature"]["windows"], 2)

    def test_a_window_without_the_rooms_is_never_counted(self):
        # The AHT20 read in a window the room had no temperature in: set against the room's only in
        # the window that has one.
        windows = [dict(self.window(21.0, 24.0, None, 21.0), aht20_room_temperature_c=23.0),
                   dict(self.window(None, None, None), aht20_room_temperature_c=30.0)]
        found = air.corrected_sensors(windows, {"SHT45": -3.0, "BMP280": None, "AHT20": 0.0})
        by_name = {sensor["sensor"]: sensor for sensor in found["sensors"]}
        self.assertEqual(by_name["AHT20"]["above_room_c"], 2.0)
        self.assertEqual(by_name["AHT20"]["room_temperature"]["windows"], 2)
        markdown = analyze.corrected_sensors_markdown(found)
        self.assertIn("Of its 2 windows, the room's temperature was the SHT45's in 1 and none in 1, where neither "
                      "gave one.", markdown)
        # No window with one at all: said so, with no count of 0.
        found = air.corrected_sensors(windows[1:], {"SHT45": None, "BMP280": None, "AHT20": None})
        self.assertIn("Neither the SHT45 nor the BMP280 gave the room's temperature in any window.",
                      analyze.corrected_sensors_markdown(found))

    def test_an_offset_none_set_and_a_part_silent(self):
        windows = [self.window(21.0, 24.0, 21.3, 21.0, 45.0), self.window(21.2, 24.2, 21.5, 21.2, 45.0)]
        found = air.corrected_sensors(windows, {"SHT45": -3.0, "BMP280": None, "AHT20": 0.0})
        markdown = analyze.corrected_sensors_markdown(found)
        rows = table_rows(markdown, CORRECTED_HEADER)
        self.assertEqual(rows[2][2], "none set")
        self.assertEqual(rows[3][2], "0")
        self.assertEqual(rows[2][5], "0.30")
        self.assertEqual(rows[3][1:], ["–", "0", "–", "–", "–", "–", "–", "0"])
        self.assertIn(" No reading at all from the AHT20: its row is dashes.", markdown)
        self.assertIn("Of its 2 windows, the room's temperature was the SHT45's in 2.", markdown)

    def test_the_summary_columns(self):
        self.assertEqual(air.corrected_summary_columns(None), dict.fromkeys(air.CORRECTED_SUMMARY_COLUMNS))
        windows = [self.window(21.0, 24.0, 21.3, 21.0, 45.0), self.window(21.5, None, 21.5, None, None)]
        columns = air.corrected_summary_columns(air.corrected_sensors(windows, {"SHT45": -3.0, "BMP280": -2.7,
                                                                                "AHT20": None}))
        self.assertEqual(columns["bmp280_temperature_offset_c"], -2.7)
        # None set: 0, as room_temperature_offset_c writes the SHT45's.
        self.assertEqual(columns["aht20_temperature_offset_c"], 0.0)
        self.assertEqual(columns["room_temperature_bmp280_windows"], 1)
        self.assertAlmostEqual(columns["bmp280_room_temperature_mean_c"], 21.4, places=9)
        # Against the room's in the SHT45's window alone, 0.3: its own window would have made it 0.15.
        self.assertAlmostEqual(columns["bmp280_room_above_room_c"], 0.3, places=9)
        self.assertEqual(columns["sht45_room_temperature_mean_c"], 21.0)
        self.assertIsNone(columns["aht20_room_temperature_mean_c"])
        self.assertEqual(len(air.CORRECTED_SUMMARY_COLUMNS), 12)


class TheFakesFirmwareFour(Temporary):
    """**The fake's firmware 0.4 folder**, `corrected_columns` False, is the same bytes as its 0.5
    one but for points.csv's five last columns and config.json's three members: the BMP280's and the
    AHT20's offsets, and `room_temperature_from`."""

    def test_the_same_bytes_but_the_five_columns_and_the_three_members(self):
        files = {}
        for corrected in (True, False):
            made = fake_experiment.make_experiment(os.path.join(self.folder, str(corrected)),
                                                   quiet_setup(corrected_columns=corrected, vibration=True))
            found = {}
            for walked, _, names in os.walk(made.folder):
                for name in names:
                    path = os.path.join(walked, name)
                    with open(path, "rb") as file:
                        found[os.path.relpath(path, made.folder)] = file.read()
            files[corrected] = found
        self.assertEqual(set(files[True]), set(files[False]))
        for name, data in files[False].items():
            if name in ("points.csv", "config.json"):
                continue
            self.assertEqual(files[True][name], data, name)
        with_lines = files[True]["points.csv"].decode("utf-8").split("\n")
        without_lines = files[False]["points.csv"].decode("utf-8").split("\n")
        for with_line, without_line in zip(with_lines, without_lines):
            if without_line:
                self.assertTrue(with_line.startswith(without_line + ","), with_line)
                self.assertEqual(with_line.count(","), without_line.count(",") + 5)
        added = [line for line in files[True]["config.json"].decode("utf-8").split("\n")
                 if line not in files[False]["config.json"].decode("utf-8").split("\n")]
        self.assertEqual([line.strip() for line in added], ['"bmp280_temperature_offset_c": 0,',
                                                            '"aht20_temperature_offset_c": 0,',
                                                            '"room_temperature_from": "SHT45",'])


if __name__ == "__main__":
    unittest.main()
