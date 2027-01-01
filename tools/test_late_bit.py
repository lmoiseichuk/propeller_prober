#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Recordings read one bit late: tools/analyzer/late_bit.py, on sounds whose every sample is known and
on experiments tools/fake_experiment.py makes.

    python3 -B -m unittest tools/test_late_bit.py               # from the repository's root
    uv run python -B -m unittest tools/test_late_bit.py         # through uv, on any system

Every firmware before 0.9 read its microphones one bit late (doc/analysis.md, "Recordings read one
bit late"). The tests: which files are found late, and which are not; a quiet sound put right by
halving, a loud one with every sample beyond half of full scale turned back, one that begins inside a
peak, and one pushed to the microphone's limit for milliseconds, as the propeller's air stream does
to the microphone in it; the same experiment recorded in both ways, whose check passes in both and
whose tables of levels, bands and tones are the same bytes, a run read in step against a base read
late among them; what recordings.csv and the report say of it; the board's own levels held to the
file as it read it; a level only points.csv or `listen` gives less the 6.02 dB; and a loose file. Each
class makes its folders in a temporary folder of its own and removes it afterwards.
"""
import csv
import dataclasses
import io
import json
import math
import os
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
import numpy  # noqa: E402
from scipy import signal  # noqa: E402

from analyzer import late_bit  # noqa: E402

#: Full scale of a 24-bit sample, in counts.
FULL_SCALE = 2 ** 23
#: What a doubled value stands too high, in dB.
TOO_HIGH_DB = 20.0 * math.log10(2.0)


def read_one_bit_late(samples):
    """**A sound as the board read it before firmware 0.9**: each sample doubled, cut to 24 bits."""
    return (2 * numpy.asarray(samples, dtype=numpy.int64) + FULL_SCALE) % (2 * FULL_SCALE) - FULL_SCALE


def wav_of(samples, bits=24, channels=1):
    """**Samples as the analyzer reads them from a file** of so many bits and channels, each channel
    the same."""
    wav = analyze.Wav()
    wav.format_code, wav.bits, wav.channels, wav.rate_hz = 1, bits, channels, 48_000
    wav.full_scale = 2.0 ** (bits - 1)
    wav.frames = len(samples)
    wav.samples = numpy.repeat(numpy.asarray(samples, dtype=numpy.float64)[:, None], channels, axis=1)
    return wav


def propeller_sound(loudness, hiss=0.05, gusts=0, seconds=2.0, seed=1):
    """**A sound with a propeller's spectrum**, in whole counts within 24 bits: noise falling by 6 dB an
    octave from 150 Hz; `hiss`, noise as strong at every frequency, its RMS a share of the first's; and
    a tone at 200 Hz with its harmonics; `loudness` their RMS in full scales. On top, `gusts` pushes of
    the air, each 1 to 8 ms long and most of full scale high, all of it then low-passed at 6 kHz, so
    that one rises within a few samples. Beyond full scale it is cut, as a microphone pushed past its
    limit cuts it."""
    frames = int(seconds * 48_000)
    generator = numpy.random.default_rng(seed)
    pole = math.exp(-2.0 * math.pi * 150.0 / 48_000)
    # The first second lets the filter settle.
    deep = signal.lfilter([1.0], [1.0, -pole], generator.normal(size=frames + 48_000))[48_000:]
    sound = deep / numpy.std(deep) + hiss * generator.normal(size=frames)
    times = numpy.arange(frames) / 48_000
    for harmonic in range(1, 6):
        sound += 0.2 / harmonic * numpy.sin(2.0 * math.pi * 200.0 * harmonic * times + harmonic)
    sound *= loudness / numpy.std(sound)
    if gusts:
        for _ in range(gusts):
            start, length = int(generator.integers(1_000, frames - 2_000)), int(generator.integers(50, 400))
            sound[start:start + length] += generator.choice([-1.0, 1.0]) * generator.uniform(0.8, 1.6)
        sound = signal.lfilter(*signal.butter(2, 6_000.0, fs=48_000), sound)
    return numpy.clip(numpy.round(sound * FULL_SCALE), -FULL_SCALE, FULL_SCALE - 1).astype(numpy.int64)


def first_guess_wrong(sound):
    """How many samples the repair's first guess alone gets wrong, the smaller step from each to the
    next: what its weighing of whole runs is for."""
    near = read_one_bit_late(sound) / (2.0 * FULL_SCALE)
    beyond = late_bit.first_guess(near, numpy.where(near >= 0.0, -1.0, 1.0))
    return int(numpy.sum(beyond != beyond_half(sound)))


def beyond_half(sound):
    """Which samples lie beyond half of full scale, whose signs a late reading turns."""
    return (sound >= FULL_SCALE // 2) | (sound < -(FULL_SCALE // 2))


def a_weighted_db(samples):
    """A sound's A-weighted level as the analyzer gives a file's."""
    return analyze.sound_levels(numpy.asarray(samples, dtype=numpy.float64))["a_weighted_db"]


def run_main(arguments):
    """analyze.main with its printing caught: (exit status, what it printed)."""
    printed = io.StringIO()
    with redirect_stdout(printed), redirect_stderr(io.StringIO()):
        status = analyze.main(arguments)
    return status, printed.getvalue()


def table(folder, name):
    """A CSV file's rows, each a dict by its header."""
    with open(os.path.join(folder, name), newline="", encoding="utf-8") as file:
        return list(csv.DictReader(file))


def text_of(folder, name):
    """A text file, in UTF-8, as the analyzer writes every one."""
    with open(os.path.join(folder, name), encoding="utf-8") as file:
        return file.read()


class TheMark(unittest.TestCase):
    """**Which files are found late**: a microphone's, mono and of 24 bits, with no sample odd."""

    def test_a_file_read_late_and_one_read_in_step(self):
        sound = propeller_sound(0.01)
        self.assertFalse(late_bit.read_late(wav_of(sound)))
        self.assertTrue(late_bit.read_late(wav_of(read_one_bit_late(sound))))

    def test_one_odd_sample_anywhere_is_enough(self):
        for place in (0, 50_000, -1):
            late = read_one_bit_late(propeller_sound(0.01))
            late[place] += 1
            self.assertFalse(late_bit.read_late(wav_of(late)), place)

    def test_no_file_without_a_sound_of_its_own(self):
        # Even all of them, none of them a microphone's: zeros, one value, and a 16-bit file's samples
        # kept in 24 bits.
        count = 48_000
        for name, samples in (("zeros", numpy.zeros(count, dtype=numpy.int64)),
                              ("one value", numpy.full(count, 6)),
                              ("sixteen bits", (propeller_sound(0.01) >> 8) << 8)):
            self.assertFalse(late_bit.read_late(wav_of(samples)), name)

    def test_other_formats_and_a_few_samples_are_left_alone(self):
        late = read_one_bit_late(propeller_sound(0.01))
        self.assertFalse(late_bit.read_late(wav_of(late, channels=2)))
        self.assertFalse(late_bit.read_late(wav_of(late >> 8 << 1, bits=16)))
        self.assertFalse(late_bit.read_late(wav_of(late << 8, bits=32)))
        self.assertFalse(late_bit.read_late(wav_of(late[:late_bit.FEWEST_SAMPLES - 1])))
        self.assertTrue(late_bit.read_late(wav_of(late[:late_bit.FEWEST_SAMPLES])))

    def test_a_file_in_step_comes_back_as_it_is(self):
        sound = propeller_sound(0.3)
        counts, turned = late_bit.sound(wav_of(sound))
        self.assertIsNone(turned)
        numpy.testing.assert_array_equal(counts, sound)


class PutRight(unittest.TestCase):
    """**Every sample as the microphone sent it**, on sounds whose samples are known."""

    def put_right(self, sound):
        """The sound read late and put right: (the samples, how many were turned), each sample checked
        to be one of its two readings."""
        late = read_one_bit_late(sound)
        kept = late.copy()
        samples, turned = late_bit.sound(wav_of(late))
        self.assertIsNotNone(turned)
        numpy.testing.assert_array_equal(late, kept)
        numpy.testing.assert_array_equal(read_one_bit_late(numpy.round(samples)), late)
        self.assertLess(float(numpy.max(numpy.abs(samples - numpy.round(samples)))), 1e-6)
        return numpy.round(samples).astype(numpy.int64), turned

    def test_a_quiet_sound_is_halved(self):
        sound = propeller_sound(0.05)
        self.assertLess(int(numpy.max(numpy.abs(sound))), FULL_SCALE // 2)
        samples, turned = self.put_right(sound)
        numpy.testing.assert_array_equal(samples, sound)
        self.assertEqual(turned, 0)

    def test_every_sample_beyond_half_is_turned_back(self):
        for loudness in (0.15, 0.2, 0.25):
            for seed in (1, 2):
                sound = propeller_sound(loudness, seed=seed)
                beyond = int(numpy.sum(beyond_half(sound)))
                self.assertGreater(beyond, 50)
                samples, turned = self.put_right(sound)
                numpy.testing.assert_array_equal(samples, sound, f"{loudness} {seed}")
                self.assertEqual(turned, beyond)

    def test_a_hissing_sound(self):
        # Steps from one sample to the next of more than half of full scale: the smaller step is then
        # the wrong one, for a few samples or for hundreds, until the runs are weighed.
        for seed in (1, 2):
            sound = propeller_sound(0.3, hiss=0.3, seed=seed)
            self.assertGreater(first_guess_wrong(sound), 20)
            samples, _ = self.put_right(sound)
            numpy.testing.assert_array_equal(samples, sound, str(seed))

    def test_gusts_that_push_the_microphone_to_its_limit(self):
        # A wrong step into a gust turns all of it, as the propeller's air stream's did.
        for seed in (1, 2, 3):
            sound = propeller_sound(0.35, hiss=0.4, gusts=20, seed=seed)
            self.assertGreater(first_guess_wrong(sound), 200)
            samples, _ = self.put_right(sound)
            numpy.testing.assert_array_equal(samples, sound, str(seed))

    def test_a_sound_that_begins_inside_a_peak(self):
        sound = propeller_sound(0.2)
        # From the middle of the longest stretch beyond half of full scale on.
        edges = numpy.flatnonzero(numpy.diff(beyond_half(sound).astype(int), prepend=0, append=0))
        starts, ends = edges[0::2], edges[1::2]
        longest = int(numpy.argmax(ends - starts))
        begins = sound[(starts[longest] + ends[longest]) // 2:]
        samples, _ = self.put_right(begins)
        numpy.testing.assert_array_equal(samples, begins)

    def test_the_microphone_at_its_limit(self):
        # Cut at full scale again and again, for most of a millisecond, under as much hiss: no sample
        # there tells its neighbour's sign, and a few in a thousand stay wrong; the level holds to 0.1 dB.
        sound = propeller_sound(0.4, hiss=0.35, seconds=4.0)
        at_the_end = (sound == FULL_SCALE - 1) | (sound == -FULL_SCALE)
        edges = numpy.flatnonzero(numpy.diff(at_the_end.astype(int), prepend=0, append=0))
        self.assertGreater(int(numpy.max(edges[1::2] - edges[0::2])), 32)
        samples, turned = self.put_right(sound)
        self.assertGreater(turned, 10_000)
        self.assertGreater(first_guess_wrong(sound), 5_000)
        self.assertLess(float(numpy.mean(samples != sound)), 5e-3)
        true_db = a_weighted_db(sound)
        # As read: the doubling, and the turned signs' noise above it.
        self.assertGreater(a_weighted_db(read_one_bit_late(sound)) - true_db, TOO_HIGH_DB + 0.3)
        self.assertAlmostEqual(a_weighted_db(samples), true_db, delta=0.1)

    def test_a_square_wave_that_never_crosses_zero_gently(self):
        # Nothing certain to begin from, and no predictor for so few samples: left halved, no failure.
        square = numpy.where(numpy.arange(100) // 10 % 2 == 0, 6_000_001, -6_000_002) + numpy.arange(100) % 4
        samples, _ = self.put_right(square)
        self.assertEqual(len(samples), 100)


class BothWays(unittest.TestCase):
    """**One experiment, its microphones read in step and read one bit late**: the same tables of
    levels, bands and tones from both, and the board's check passed by both."""

    #: The tables whose every level is the analyzer's own.
    TABLES = ("bands.csv", "point_bands.csv", "tones.csv", "deltas.csv")

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="late_bit_test_")
        # Loud enough for the top speeds to pass half of full scale, and never full scale itself.
        run = fake_experiment.Setup(microphones=("bottom",), sound_db=31.0, tones_db=dict(fake_experiment.TONES_DB))
        base = dataclasses.replace(fake_experiment.baseline_setup(run), sound_db=0.0, tones_db={})
        cls.made, cls.outputs, cls.printed = {}, {}, {}
        for name, late_base, late_run in (("in_step", False, False), ("late", True, True), ("late_base", True, False)):
            place = os.path.join(cls.folder, name)
            made_base = fake_experiment.make_experiment(place, dataclasses.replace(base, late_bit=late_base))
            made = fake_experiment.make_experiment(place, dataclasses.replace(run, late_bit=late_run, base=made_base.id))
            out = os.path.join(cls.folder, name + "_analysis")
            status, printed = run_main([made_base.folder, made.folder, "--out", out])
            assert status == analyze.EXIT_PASSED, printed
            cls.made[name], cls.outputs[name], cls.printed[name] = made, out, printed

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def test_the_sound_passes_half_of_full_scale(self):
        # What the rest rests on: samples turned in the late files, and none in step.
        turned = [row["turned_samples"] for row in table(self.outputs["late"], "recordings.csv")]
        self.assertGreater(sum(1 for count in turned if int(count) > 0), 2)
        self.assertGreater(sum(1 for count in turned if int(count) == 0), 2)
        self.assertTrue(all(row["turned_samples"] == "" and row["as_read_a_weighted_db"] == ""
                            for row in table(self.outputs["in_step"], "recordings.csv")))

    def test_the_same_tables(self):
        for name in self.TABLES:
            expected = text_of(self.outputs["in_step"], name)
            self.assertGreater(len(expected.splitlines()), 5, name)
            for way in ("late", "late_base"):
                self.assertEqual(text_of(self.outputs[way], name), expected, f"{name}, {way}")

    def test_the_board_s_level_is_held_to_the_file_as_it_read_it(self):
        rows = [row for row in table(self.outputs["late"], "check.csv") if row["quantity"] == "sound_bottom_dba"
                and row["recomputed"]]
        self.assertGreater(len(rows), 10)
        for row in rows:
            self.assertEqual(row["verdict"], "agrees")
            self.assertEqual(row["reason"], "the file as the board read it, one bit late")
        in_step = [row for row in table(self.outputs["in_step"], "check.csv") if row["quantity"] == "sound_bottom_dba"
                   and row["recomputed"]]
        self.assertEqual(len(in_step), len(rows))
        self.assertTrue(all(row["reason"] == "" for row in in_step))

    def test_a_wrong_level_of_a_late_board_is_caught(self):
        copied = os.path.join(self.folder, "wrong", self.made["late"].id)
        shutil.copytree(self.made["late"].folder, copied)
        path = os.path.join(copied, "points.csv")
        with open(path, newline="", encoding="utf-8") as file:
            rows = list(csv.reader(file))
        column = rows[0].index("sound_bottom_dba")
        dwell = [row for row in rows if row[rows[0].index("kind")] == "dwell"][-1]
        # The microphone's true level, which this board never printed.
        dwell[column] = f"{float(dwell[column]) - TOO_HIGH_DB:.3f}"
        with open(path, "w", newline="", encoding="utf-8") as file:
            file.write("".join(",".join(row) + "\n" for row in rows))
        _, outcome = analyze.analyze([copied]).experiments[0]
        wrong = [entry for entry in outcome["comparisons"] if entry["verdict"] == "disagrees"
                 and entry["quantity"] == "sound_bottom_dba"]
        self.assertEqual(len(wrong), 1)

    def test_recordings_csv_gives_both_levels(self):
        late = {(row["experiment"], row["file"]): row for row in table(self.outputs["late"], "recordings.csv")}
        in_step = {(row["experiment"], row["file"]): row for row in table(self.outputs["in_step"], "recordings.csv")}
        self.assertEqual(set(late), set(in_step))
        louder = []
        for key, row in late.items():
            self.assertEqual(row["a_weighted_db"], in_step[key]["a_weighted_db"], key)
            louder.append(float(row["as_read_a_weighted_db"]) - float(row["a_weighted_db"]))
            if row["turned_samples"] == "0":
                self.assertAlmostEqual(louder[-1], TOO_HIGH_DB, delta=1e-6, msg=key)
        # The turned signs' noise, on top of the doubling.
        self.assertGreater(max(louder), TOO_HIGH_DB + 1.0)

    def test_the_report_says_so(self):
        late = text_of(self.outputs["late"], "report.md")
        in_step = text_of(self.outputs["in_step"], "report.md")
        self.assertNotIn("one bit late", in_step)
        facts = [line for line in late.split("\n") if line.startswith("- **Microphones' recordings:** ")]
        # The base's, which stayed quiet, and the run's.
        self.assertEqual(len(facts), 2)
        for fact in facts:
            self.assertIn("all 11 read one bit late by this firmware and put right here, so that each level is 6.02 dB "
                          "below points.csv's", fact)
        rows = table(self.outputs["late"], "recordings.csv")
        turned = [int(row["turned_samples"]) for row in rows if row["experiment"] == self.made["late"].id]
        self.assertEqual(sum(1 for fact in facts if "turned back" in fact), 1)
        self.assertTrue(any(f"in the {sum(1 for count in turned if count)} loud enough to pass half" in fact
                            and f"{sum(turned):,} samples turned back" in fact for fact in facts))
        self.assertIn("levels within 0.01 dB of the files as it read them, one bit late;", late)
        mixed = text_of(self.outputs["late_base"], "report.md")
        self.assertEqual(mixed.count("- **Microphones' recordings:** "), 1)

    def test_the_words_for_a_part_of_the_files(self):
        self.assertIsNone(late_bit.words(3, []))
        self.assertTrue(late_bit.words(3, [0, 0]).startswith("2 of 3 read one bit late by this firmware"))
        self.assertNotIn("turned back", late_bit.words(3, [0, 0]))
        self.assertTrue(late_bit.words(3, [0, 1_200, 7]).startswith("all 3 read one bit late"))
        self.assertIn("in the 2 loud enough to pass half", late_bit.words(3, [0, 1_200, 7]))
        self.assertIn("1,207 samples turned back", late_bit.words(3, [0, 1_200, 7]))

    def test_a_level_only_the_board_has(self):
        # No file to read: the board's level, less the 6.02 dB when it read its microphones late.
        row = types.SimpleNamespace(derived={}, recomputed={}, board={"sound_top_dba": 70.0, "rpm": 5_000.0})
        for late, level in (({}, 70.0), ({"audio/silence_top.wav": 0}, 70.0 - TOO_HIGH_DB)):
            experiment = types.SimpleNamespace(dry_run=False, late_recordings=late)
            self.assertAlmostEqual(analyze.chart_value(row, "sound_top_dba", experiment), level, delta=1e-9)
            self.assertEqual(analyze.chart_value(row, "rpm", experiment), 5_000.0)

    def test_the_listen_before_start(self):
        heard = {}
        for name in ("in_step", "late"):
            copied = os.path.join(self.folder, "listened_" + name, self.made[name].id)
            shutil.copytree(self.made[name].folder, copied)
            path = os.path.join(copied, "config.json")
            with open(path, encoding="utf-8") as file:
                config = json.load(file)
            config["room_noise"].update({"listen_dba": {"top": None, "plane": None, "bottom": 44.4}, "listen_age_s": 60})
            with open(path, "w", newline="\n", encoding="utf-8") as file:
                json.dump(config, file, indent=2)
            experiment, _ = analyze.analyze([copied]).experiments[0]
            heard[name] = analyze.listen_before_start(experiment)["levels_dba"]["bottom"]
        self.assertEqual(heard["in_step"], 44.4)
        self.assertAlmostEqual(heard["late"], 44.4 - TOO_HIGH_DB, delta=1e-9)


class LooseFiles(unittest.TestCase):
    """**A loose recording read late**: put right with a note, and bring-up's test of the room held to
    `listen`'s level as the same board heard it."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="late_bit_loose_test_")
        cls.sound = {position: propeller_sound(0.002, seconds=5.0, seed=seed)
                     for seed, position in enumerate(("top", "plane", "bottom"), start=1)}
        for name, change in (("in_step", lambda samples: samples), ("late", read_one_bit_late)):
            os.makedirs(os.path.join(cls.folder, name))
            for position, samples in cls.sound.items():
                fake_experiment.write_audio(os.path.join(cls.folder, name, f"33_{position}.wav"), change(samples))

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def records(self, name, listen=None):
        """The folder's recordings by position, and bring-up's verdicts against `listen`'s levels."""
        settings = analyze.bringup.Settings(listen=listen or {})
        analysis = analyze.analyze([os.path.join(self.folder, name)], settings=settings)
        verdicts = [row["verdict"] for row in analysis.bringup["rows"] if row["check"] == "room_listen"]
        return {record["position"]: record for record in analysis.recordings}, verdicts

    def test_put_right_with_a_note(self):
        in_step, _ = self.records("in_step")
        late, _ = self.records("late")
        for position, record in late.items():
            self.assertEqual(record["turned_samples"], 0)
            self.assertAlmostEqual(record["a_weighted_db"], in_step[position]["a_weighted_db"], delta=1e-9)
            self.assertAlmostEqual(record["as_read_a_weighted_db"] - record["a_weighted_db"], TOO_HIGH_DB, delta=1e-6)
            self.assertTrue(any("read one bit late by a firmware before 0.9" in note for note in record["notes"]))
            self.assertNotIn("turned_samples", in_step[position])
            self.assertFalse(any("one bit late" in note for note in in_step[position]["notes"]))

    def test_the_room_against_listen_as_the_board_heard_it(self):
        in_step, _ = self.records("in_step")
        true = {position: record["a_weighted_db"] for position, record in in_step.items()}
        doubled = {position: level + TOO_HIGH_DB for position, level in true.items()}
        for name, listen, verdict in (("in_step", true, "as expected"), ("late", doubled, "as expected"),
                                      ("late", true, "not as expected")):
            _, verdicts = self.records(name, listen)
            self.assertEqual(verdicts, [verdict] * 3, f"{name}, {verdict}")


if __name__ == "__main__":
    unittest.main()
