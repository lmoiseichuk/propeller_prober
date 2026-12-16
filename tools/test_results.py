#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The board's report, results.json, made by the crate's own code and held to the host's analyzer.

    python3 -B -m unittest tools/test_results.py               # from the repository's root

crates/experiment's `results::write` is the code the board runs at an experiment's end and on
`report id=`; its example, `cargo run --example results`, runs it on the desktop over a folder. Each
test here makes fake experiments (tools/fake_experiment.py) on a card in a temporary folder --
`<card>/experiments/<id>/`, as the board lays them out -- runs the example on the experiment's
folder, which finds its base beside it as the board does, and then the analyzer, whose check of
results.json works the whole document out again from its own functions (analyze.py's
`expected_results`) and compares every number. Each shape must pass with nothing left unchecked:

1. three sweeps and three microphones, one dwell `unsettled`, one `aborted` and one `in_range`,
   against a baseline of other points, 3,500 to 6,500 RPM in steps of 1,500, so that the deltas are
   interpolated and the experiment's 3,000 and 7,000 RPM have no base at either end;
2. a reset in the zero at the turn, and one in the first sweep's down leg, where boot 1's last zero
   and boot 2's first differ, so that a zero line drawn across the reset would show; then Retry by
   id in a second boot, the `attempt` column written, once with boot 2's clock going back from boot
   1's and once running on past it;
3. a dry run against a dry-run base;
4. no cell, one microphone and no ESC telemetry;
5. one sweep with no silence after;
6. a room 4 dB louder in the silence after;
7. a base config.json names that the card lacks: no deltas, `found` false;
8. points.csv reckoned from protocol.md's zero line (`zero_rule="line"`), whose results.json must be
   the last-zero board's, byte for byte, as the report takes thrust from the cell's means;
9. a cell never calibrated against a base whose cell is, so that each side's thrust is reckoned
   with its own calibration;
10. 171 distinct targets on each side, past the 160 the board keeps, so that its points and its
    deltas, the base's interpolated between its kept points alone, are held to the analyzer's at
    the same bound.

Then one delta changed in the crate's results.json is named by the analyzer. The example is built
once, with `cargo build --example results`, wherever CARGO_TARGET_DIR puts it: cargo's own report
of what it built names the executable. Each class's folders are removed afterwards.
"""
import dataclasses
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import fake_experiment  # noqa: E402

#: The crate whose example writes results.json.
CRATE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "crates", "experiment")


def build_example():
    """**The example built**, once: its executable's path, from the `compiler-artifact` message
    `cargo build --message-format=json` prints for it, so that any CARGO_TARGET_DIR is found."""
    completed = subprocess.run(["cargo", "build", "--example", "results", "--message-format=json"], cwd=CRATE,
                               capture_output=True, text=True)
    if completed.returncode != 0:
        raise RuntimeError(f"cargo build --example results failed:\n{completed.stderr}")
    for line in completed.stdout.splitlines():
        message = json.loads(line)
        target = message.get("target", {})
        if (message.get("reason") == "compiler-artifact" and target.get("name") == "results"
                and "example" in target.get("kind", [])):
            return message["executable"]
    raise RuntimeError("cargo built no results example")


def baseline_of_other_points(setup, **changes):
    """**The base of the first shape**: a baseline of one sweep, 3,500 to 6,500 RPM in steps of
    1,500, down offset 750, so that the experiment's lowest and highest points lie outside it."""
    return dataclasses.replace(fake_experiment.baseline_setup(setup), sweeps=1, flags={}, start_rpm=3500,
                               top_rpm=6500, step_up_rpm=1500, step_down_rpm=1500, down_offset_rpm=750, **changes)


class Shapes(unittest.TestCase):
    """**Each shape's results.json passes the analyzer's check**, every number compared."""

    @classmethod
    def setUpClass(cls):
        cls.example = build_example()
        cls.folder = tempfile.mkdtemp(prefix="results_test_")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def card(self, name):
        """A card of its own for a shape: the folder fake experiments are made in, its `experiments`."""
        return os.path.join(self.folder, name, "experiments")

    def write_results(self, folder, *options):
        """**The example run on a folder**: what it printed; a failure stops the test with its words."""
        completed = subprocess.run([self.example, folder, *options], capture_output=True, text=True)
        self.assertEqual(completed.returncode, 0, completed.stderr)
        return completed.stdout

    def checked(self, made, *others):
        """**The analyzer's check of the experiment's results.json**, its base and any others among
        the inputs: the check's outcome, after the folder's own problems are asserted none."""
        analysis = analyze.analyze([made.folder] + [other.folder for other in others])
        by_id = {experiment.id: (experiment, outcome) for experiment, outcome in analysis.experiments}
        experiment, outcome = by_id[made.id]
        self.assertEqual(experiment.problems, [])
        return outcome["results"]

    def assert_passed(self, results):
        """Every number compared and agreeing, nothing left unchecked."""
        words = [analyze.results_words(entry) for entry in results["disagreements"]]
        self.assertEqual(words, [])
        self.assertEqual(results["not_checked"], [])
        self.assertEqual(results["verdict"], "passed")
        self.assertGreater(results["compared"], 0)

    def document(self, made):
        """The results.json the example wrote, read."""
        with open(os.path.join(made.folder, "results.json")) as file:
            return json.load(file)

    def test_three_sweeps_against_a_base_of_other_points(self):
        card = self.card("three_sweeps")
        setup = fake_experiment.Setup(sweeps=3, flags={(1, "up", 2): "unsettled", (2, "down", 3): "aborted",
                                                       (1, "up", 5): "in_range"})
        base = fake_experiment.make_experiment(card, baseline_of_other_points(setup))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        printed = self.write_results(made.folder)
        self.assertIn(f"against the base {base.id}", printed)
        results = self.checked(made, base)
        self.assert_passed(results)
        self.assertEqual(results["base"], base.id)
        document = self.document(made)
        notes = [row[7] for row in document["deltas"]["rows"]]
        self.assertIn("no_base", notes)
        targets = {row[0] for row in document["deltas"]["rows"] if row[7] == "no_base"}
        self.assertEqual(targets, {3000, 7000})
        self.assertEqual([entry["flag"] for entry in document["flagged"]], ["in_range"])
        self.assertEqual(document["notes"], [])

    def test_a_reset_and_retry_by_id(self):
        # Boot 1 runs the silence, the zero before and the five up points, and resets in the zero at
        # the turn (7 windows completed); or runs on through the zero at the turn and the first
        # down point, and resets in the second (9), so that boot 1's last zero, the zero at the
        # turn, is not boot 2's first, the retry's zero before, and a line drawn across the reset
        # would move the down point's thrust. Retry by id runs sweep 1 again as attempt 2, 30 s into
        # boot 2, its clock going back from boot 1's, or 600 s into it, running on past boot 1's.
        for completed, retry_s in ((7, 30), (7, 600), (9, 30)):
            with self.subTest(completed=completed, retry_s=retry_s):
                card = self.card(f"reset_{completed}_{retry_s}")
                made = fake_experiment.make_reset_experiment(card, fake_experiment.Setup(sweeps=2), completed,
                                                             retry_s * 1_000_000)
                self.write_results(made.folder)
                self.assert_passed(self.checked(made))
                attempts = {(row[0], row[1]) for row in self.document(made)["dwells"]["rows"]}
                self.assertEqual(attempts, {(1, 1), (1, 2), (2, 1)})

    def test_a_dry_run_against_a_dry_run_base(self):
        card = self.card("dry_run")
        setup = fake_experiment.Setup(dry_run=True, microphones=("bottom",))
        base = fake_experiment.make_experiment(card, dataclasses.replace(fake_experiment.baseline_setup(setup),
                                                                         dry_run=True))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made, base))
        document = self.document(made)
        self.assertIs(document["experiment"]["dry_run"], True)
        self.assertIs(document["base"]["dry_run"], True)

    def test_no_cell_one_microphone_and_no_esc_telemetry(self):
        card = self.card("no_cell")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(cell=False, microphones=("bottom",),
                                                                           esc_telemetry=False))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        self.assertEqual(document["zeros"], [])
        self.assertTrue(all(row[6] is None for row in document["dwells"]["rows"]))

    def test_one_sweep_without_the_silence_after(self):
        card = self.card("no_silence_after")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(closing_silence=False))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        self.assertEqual(self.document(made)["room"]["silences"], 1)

    def test_a_room_four_db_louder(self):
        card = self.card("louder_room")
        changes = {position: 4.0 for position in fake_experiment.POSITIONS}
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(room_change_db=changes))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        self.assertEqual(self.document(made)["room"]["changed"], list(fake_experiment.POSITIONS))

    def test_a_base_the_card_lacks(self):
        card = self.card("base_missing")
        missing = "2026-12-06_1420_base01"
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(base=missing))
        printed = self.write_results(made.folder)
        self.assertIn(f"the base {missing} is not beside it", printed)
        self.assert_passed(self.checked(made))
        base = self.document(made)["base"]
        self.assertEqual((base["id"], base["source"], base["found"]), (missing, "config.json", False))
        self.assertEqual(self.document(made)["deltas"]["rows"], [])

    def test_the_zero_line_board_gives_the_same_results(self):
        # Two boards, one printing each row from the last zero, one from protocol.md's zero line:
        # their points.csv differ in thrust and the idle draw, and their reports not at all.
        last = fake_experiment.make_experiment(self.card("zero_last"), fake_experiment.Setup(sweeps=2))
        line = fake_experiment.make_experiment(self.card("zero_line"),
                                               fake_experiment.Setup(sweeps=2, zero_rule="line"))
        with open(os.path.join(last.folder, "points.csv")) as first, open(os.path.join(line.folder,
                                                                                       "points.csv")) as second:
            self.assertNotEqual(first.read(), second.read())
        self.write_results(last.folder)
        self.write_results(line.folder)
        self.assert_passed(self.checked(line))
        with open(os.path.join(last.folder, "results.json"), "rb") as first, open(
                os.path.join(line.folder, "results.json"), "rb") as second:
            self.assertEqual(first.read(), second.read())

    def test_an_uncalibrated_cell_against_a_calibrated_base(self):
        # Each side's thrust is reckoned with its own calibration: none for the experiment's cell,
        # never calibrated, and the base's own for the base's dwells and its points.
        card = self.card("uncalibrated")
        setup = fake_experiment.Setup(sweeps=2, calibrated=False)
        base = fake_experiment.make_experiment(card, fake_experiment.baseline_setup(
            dataclasses.replace(setup, calibrated=True)))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made, base))
        document = self.document(made)
        self.assertTrue(all(row[6] is None for row in document["dwells"]["rows"]))
        self.assertTrue(all(row[6] is not None for row in document["base"]["dwells"]["rows"]))

    def test_past_the_bound_of_targets(self):
        # The base 1,000 to 5,250 RPM in steps of 50 up, its down leg 25 off them: 86 targets up and
        # 85 down, 171 in all; the experiment the same 12 RPM higher; one microphone, to keep the
        # folders small. The board keeps the first 160 targets of each in points.csv's order, the
        # up leg's and the down leg's first 74, and says so. Each of the experiment's points below
        # 1,550 RPM lies between two of the base's up points, 50 RPM apart, which the base's kept
        # points alone give, where its down points left out, 1,025 to 1,525, would put one 25 RPM
        # nearer.
        card = self.card("past_the_bound")
        setup = fake_experiment.Setup(start_rpm=1012, top_rpm=5262, step_up_rpm=50, step_down_rpm=50,
                                      down_offset_rpm=25, microphones=("bottom",))
        base = fake_experiment.make_experiment(card, fake_experiment.baseline_setup(
            dataclasses.replace(setup, start_rpm=1000, top_rpm=5250)))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made, base))
        document = self.document(made)
        self.assertEqual(len(document["points"]["thrust_g"]), analyze.RESULTS_TARGETS_MOST)
        words = "settled dwells at more than 160 distinct targets: the 11 past them are left out"
        self.assertEqual([note.startswith(words) for note in document["notes"]], [False, True])
        self.assertTrue(document["notes"][0].startswith("the base's " + words))

    def test_a_delta_changed_is_named(self):
        card = self.card("changed_delta")
        setup = fake_experiment.Setup(sweeps=2, microphones=("bottom",))
        base = fake_experiment.make_experiment(card, baseline_of_other_points(setup))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made, base))
        # The thrust delta at 3,500 RPM, its row on a line of its own, moved by a tenth of a gram.
        path = os.path.join(made.folder, "results.json")
        with open(path) as file:
            lines = file.read().split("\n")
        for number, line in enumerate(lines):
            if line.startswith("[3500, ") and '"thrust_g"' in line:
                comma = line.endswith(",")
                row = json.loads(line.rstrip(","))
                row[5] += 0.1
                lines[number] = json.dumps(row) + ("," if comma else "")
                break
        else:
            self.fail("no thrust delta at 3,500 RPM")
        with open(path, "w") as file:
            file.write("\n".join(lines))
        results = self.checked(made, base)
        self.assertEqual(results["verdict"], "failed")
        named = [(entry["where"], entry["quantity"]) for entry in results["disagreements"]]
        self.assertEqual(named, [("results.json: deltas, thrust_g at 3500 RPM", "delta")])


if __name__ == "__main__":
    unittest.main()
