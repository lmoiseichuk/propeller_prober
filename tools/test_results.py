#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The board's report, results.json, made by the crate's own code and held to the host's analyzer.

    python3 -B -m unittest tools/test_results.py               # from the repository's root
    uv run python -B -m unittest tools/test_results.py         # the same through uv, on any system

crates/experiment's `results::write` is the code the board runs at an experiment's end and on `report
id=`: the run's summary and every dwell, format 2. Its example, `cargo run --example results`, runs it
on the desktop over a folder. Each test here makes fake experiments (tools/fake_experiment.py) on a
card in a temporary folder -- `<card>/experiments/<id>/`, as the board lays them out -- runs the
example on the experiment's folder, and then the analyzer, whose check of results.json works the
whole document out again from the same files (analyze.py's `expected_results`) and compares every
member. **The firmware's own file work writes it too**: crates/firmware_host's example, `cargo run
--example report -- <card folder> <id>`, runs the firmware's report.rs on the same card, and its
results.json must be the crate example's byte for byte, `made` null and `made_by` `host` in both.
**And the results page draws it**: report.js, run in JavaScriptCore on tools/pages_js's fake
document, reads and draws every results.json the examples write, its table opened, without a
failure, a NaN, an `undefined` or a `null` shown, a row for each dwell and no summary line a dash
where the document holds its member. Each shape must pass, every member compared:

1. three sweeps and three microphones, one dwell `unsettled`, one `aborted` and one `in_range`, the
   base its config.json names on the card beside it and never read;
2. a reset and Retry by id, a retried sweep's attempt 2, its clock going back from boot 1's or
   running on past it;
3. a dry run, every row's `dry_run` counted under `other`;
4. no cell, one microphone and no ESC telemetry;
5. one sweep with no silence after;
6. a room 4 dB louder in the silence after;
7. points.csv reckoned from protocol.md's zero line, its own thrust copied;
8. a cell never calibrated, so no thrust and no g/W;
9. 171 distinct targets, every dwell written;
10. a run of its silence alone, as every run that is not a dry run while real runs are off;
11. a run with a stop and warnings in its events.csv, an aborted dwell among its rows;
12. 10,000 dwell rows, timed, the examples' memory held to a small run's;
13. a points.csv without its optional column `esc_temperature_c`, its range null and a note;
14. the experiment read from a ZIP pack, the folder's size from the pack's members;
15. the end of a run, its report's event, a warning and a line said while it wrote added to
    events.csv after the report read it, which `card_bytes` and the warnings agree with all the same;
16. a config.json the board cannot read -- a byte that is not UTF-8, a file past the 16 KB a
    config.json may have, more than 4,096 values, more than 16 levels, and config.json.new alone --
    each written the same by both writers, the board's note in both, the analyzer's reference reading
    it by the board's rule;
17. long and broken rows: an events.csv warning of 4,250 bytes, read; in events.csv and in
    points.csv, a row longer than the longest the board reads and one whose quote never closes,
    passed over by both;
18. a down step unlike the up step, each leg's points planned by its own.

Then a number copied and one worked out, each changed in the crate's results.json, are named by the
analyzer, as are members missing, one the format does not have and members out of the format's
order. Each example is built once, with `cargo build --example results` and `cargo build --example
report`, wherever CARGO_TARGET_DIR puts it: cargo's own report of what it built names the
executable. Each class's folders are removed afterwards. **What needs a tool is skipped without it,
its reason said**: the shapes without cargo on the PATH; each drawing without WebKitGTK's
JavaScriptCore library, which Windows and macOS have not; the examples' memory off Linux, whose
/proc alone gives it. Where the tool is, what needs it runs. The rest runs on any system.
"""
import csv
import ctypes
import dataclasses
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
sys.path.insert(0, os.path.join(TOOLS, "pages_js"))
import analyze  # noqa: E402  (this folder's, loaded after the path is set)
import bundle  # noqa: E402  (tools/pages_js's: the pages' scripts as one)
import fake_experiment  # noqa: E402

# **JavaScriptCore**, which draws a results.json as the results page does: tools/pages_js's jsc.py
# loads WebKitGTK's library as it is imported, and ctypes raises OSError where the library is not,
# on Windows, macOS or a Linux without WebKitGTK. Then the drawing alone is skipped, saying so.
try:
    import jsc  # noqa: E402  (tools/pages_js's: JavaScriptCore)
except OSError:
    jsc = None

#: **Why the shapes are skipped**: cargo builds the two examples that write results.json on the
#: desktop, the crate's and the firmware's report.rs through crates/firmware_host.
NO_CARGO = "cargo is not on the PATH: the crates' examples, which write results.json on the desktop, are not built"
#: **Why a results.json's drawing is skipped** where WebKitGTK's JavaScriptCore library is missing.
NO_JAVASCRIPTCORE = "WebKitGTK's JavaScriptCore library, which draws results.json as the results page does, is missing"
#: **Why an example's memory goes unmeasured**: its peak is read from Linux's /proc alone.
NO_PROC = "a program's peak memory is read from Linux's /proc, which this system has not"

#: The repository's crates: the one whose example writes results.json, and the one whose example
#: runs the firmware's own report.rs on a card's folder; and the board's pages.
CRATES = os.path.join(os.path.dirname(TOOLS), "crates")
CRATE = os.path.join(CRATES, "experiment")
FIRMWARE_HOST = os.path.join(CRATES, "firmware_host")
PAGES = os.path.join(os.path.dirname(TOOLS), "firmware", "pages")

#: **The results page's drawing of a results.json**, run in JavaScriptCore (`%s` the document's text
#: as a JSON string): report.js's `readResults` and `drawReport` into an element of the fake
#: document, every `<details>` opened, as a click opens it, so that the table of dwells is made;
#: then the page's text, the rows of every table's body, and the summary's lines.
DRAW = """(() => {
  const results = module_report.readResults(%s);
  const container = document.createElement("div");
  module_report.drawReport(container, results);
  const walk = (element, found) => {
    for (const child of element.children) {
      if (typeof child !== "string") {
        found.push([child, element]);
        walk(child, found);
      }
    }
    return found;
  };
  for (const [element] of walk(container, [])) {
    if (element.tagName === "DETAILS") {
      element.open = true;
      element.fire("toggle");
    }
  }
  const rows = walk(container, []).filter(([element, parent]) => element.tagName === "TR" && parent.tagName === "TBODY");
  return JSON.stringify({ text: container.textContent, rows: rows.length,
    lines: module_report.summaryLines(results).map((line) => [line.term, line.text]) });
})()"""

#: **The summary's lines and the members they show**: a line must not be a dash, or say none, where
#: the document's summary holds a value for its member.
SUMMARY_LINES = {"Run": "duration_s", "Points": "points", "Card": "card_bytes", "g/W": "best_grams_per_watt",
                 "Flags": "flags", "Stops": "stops", "Warnings": "warnings"}
RANGE_LINES = {"Speed": "rpm", "Thrust": "thrust_g", "Power": "power_w", "Power less idle": "power_less_idle_w",
               "Current": "current_a", "Supply": "supply_v", "ESC": "esc_temperature_c",
               "Top microphone": "sound_top_dba", "Plane microphone": "sound_plane_dba",
               "Bottom microphone": "sound_bottom_dba"}


def page_context():
    """**The board's pages' scripts in JavaScriptCore**, on tools/pages_js's fake document."""
    context = jsc.Context()
    with open(os.path.join(TOOLS, "pages_js", "prelude.js"), encoding="utf-8") as file:
        context.evaluate(file.read(), "prelude.js")
    context.evaluate(bundle.bundle(PAGES), "bundle.js")
    return context


def shapes_skip_reason():
    """**Why the shapes cannot run here**, or None where they can: each runs both examples, which
    cargo builds, so cargo missing from the PATH is the one reason."""
    if shutil.which("cargo") is None:
        return NO_CARGO
    return None


def results_page():
    """**The results page in JavaScriptCore**, or None where WebKitGTK's library is missing, and
    only there: each drawing is then skipped."""
    if jsc is None:
        return None
    return page_context()


#: **The most each example may hold for 10,000 dwell rows beyond what it holds for 1,000**, in kB
#: of resident memory: 9,000 rows more are about 1.8 MB of points.csv, so a writer that held its
#: rows would pass this.
MORE_MEMORY_KB = 1024

#: **The longest each example may take for 10,000 dwell rows** on the desktop, in s, a debug build.
LONGEST_S = 60.0


def build_example(crate=CRATE, name="results"):
    """**An example built**, once: its executable's path, from the `compiler-artifact` message
    `cargo build --message-format=json` prints for it, so that any CARGO_TARGET_DIR is found."""
    completed = subprocess.run(["cargo", "build", "--example", name, "--message-format=json"], cwd=crate,
                               capture_output=True, encoding="utf-8", errors="replace")
    if completed.returncode != 0:
        raise RuntimeError(f"cargo build --example {name} failed:\n{completed.stderr}")
    for line in completed.stdout.splitlines():
        message = json.loads(line)
        target = message.get("target", {})
        if (message.get("reason") == "compiler-artifact" and target.get("name") == name
                and "example" in target.get("kind", [])):
            return message["executable"]
    raise RuntimeError(f"cargo built no {name} example")


def run_measured(arguments, scratch):
    """**A program run, timed and its memory watched**: (exit status, standard output, standard
    error, seconds, the most resident memory it held in kB, None where it could not be read). The
    peak is the kernel's own high-water mark, /proc/<pid>/status's VmHWM, read every millisecond
    while the program runs, and only once it is the program -- before its `exec` the child is a copy
    of this process, whose memory is not the program's. Each reading is the most so far, so the last
    one before the end is the program's peak, to within what a millisecond adds. /proc is Linux's
    alone: on another system the peak is None and only the time is measured. The program writes
    its bytes into two files, read back as UTF-8."""
    out_path = os.path.join(scratch, "out.txt")
    error_path = os.path.join(scratch, "error.txt")
    program = os.path.basename(arguments[0])[:15]
    on_linux = sys.platform.startswith("linux")
    peak_kb = None
    started = time.monotonic()
    with open(out_path, "wb") as out, open(error_path, "wb") as error:
        child = subprocess.Popen(arguments, stdout=out, stderr=error)
        while child.poll() is None:
            fields = {}
            if on_linux:
                try:
                    with open(os.path.join(os.sep, "proc", str(child.pid), "status"), encoding="utf-8") as status:
                        for line in status:
                            name, _, value = line.partition(":")
                            fields[name] = value.strip()
                except OSError:
                    pass
            if fields.get("Name") == program and "VmHWM" in fields:
                reading = int(fields["VmHWM"].split()[0])
                peak_kb = reading if peak_kb is None else max(peak_kb, reading)
            time.sleep(0.001)
    seconds = time.monotonic() - started
    with open(out_path, "rb") as out, open(error_path, "rb") as error:
        printed = out.read().decode("utf-8", errors="replace")
        said = error.read().decode("utf-8", errors="replace")
    return child.returncode, printed, said, seconds, peak_kb


def rows_of(path):
    """A CSV file's rows, its header first."""
    with open(path, newline="", encoding="utf-8") as file:
        return list(csv.reader(file))


def write_rows(path, rows):
    """A CSV file written as the board writes one: commas, LF ends, RFC 4180's quotes where needed."""
    with open(path, "w", newline="", encoding="utf-8") as file:
        csv.writer(file, lineterminator="\n").writerows(rows)


def events_row(time_us, kind, line):
    """An events.csv row of the board's: its time, no client, its kind, the line said."""
    return [str(time_us), "", kind, line]


class Shapes(unittest.TestCase):
    """**Each shape's results.json passes the analyzer's check**, every member compared."""

    @classmethod
    def setUpClass(cls):
        # Every shape runs both examples, which cargo builds: without it on the PATH the class is
        # skipped, its reason said, as unittest takes a SkipTest from setUpClass.
        reason = shapes_skip_reason()
        if reason is not None:
            raise unittest.SkipTest(reason)
        cls.example = build_example()
        cls.firmware_example = build_example(FIRMWARE_HOST, "report")
        # Without JavaScriptCore no page: each drawing is then skipped, and the rest of each test runs.
        cls.page = results_page()
        cls.folder = tempfile.mkdtemp(prefix="results_test_")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def card(self, name):
        """A card of its own for a shape: the folder fake experiments are made in, its `experiments`."""
        return os.path.join(self.folder, name, "experiments")

    def write_results(self, folder):
        """**Both examples run on a folder**: the crate's, then the firmware's report.rs through
        crates/firmware_host's, on the same card, which must write the same results.json byte for
        byte -- the crate's taken away first, so that the firmware's is its own. What the crate's
        printed; a failure stops the test with its words."""
        completed = subprocess.run([self.example, folder], capture_output=True, encoding="utf-8", errors="replace")
        self.assertEqual(completed.returncode, 0, completed.stderr)
        path = os.path.join(folder, "results.json")
        with open(path, "rb") as file:
            crates = file.read()
        os.remove(path)
        arguments = [os.path.dirname(os.path.dirname(folder)), os.path.basename(folder)]
        firmware = subprocess.run([self.firmware_example, *arguments], capture_output=True, encoding="utf-8",
                                  errors="replace")
        self.assertEqual(firmware.returncode, 0, firmware.stderr)
        self.assertTrue(firmware.stdout.startswith(f"{os.path.basename(folder)}: results.json written, "),
                        firmware.stdout)
        with open(path, "rb") as file:
            self.assertTrue(file.read() == crates, f"{path}: the firmware's results.json is not the crate's")
        self.assert_drawn(crates.decode("ascii"))
        return completed.stdout

    def assert_drawn(self, text):
        """**The results page draws a results.json**, report.js in JavaScriptCore (DRAW): nothing
        thrown, as `evaluate` raises what the script threw; no NaN, `undefined` or `null` in the page's
        text; a row of the table for each dwell; and no summary line a dash, or none, where the
        document's summary holds its member -- a member renamed on one side alone shows so. Without
        JavaScriptCore the drawing is a subtest skipped with its reason, and the test goes on; with
        it, a page never made is a failure, not a skip."""
        if self.page is None:
            self.assertIsNone(jsc, "WebKitGTK's JavaScriptCore library is here, yet no page was made")
            with self.subTest("the results page's drawing"):
                self.skipTest(NO_JAVASCRIPTCORE)
            return
        drawn = json.loads(self.page.evaluate(DRAW % json.dumps(text), "draw"))
        for word in ("NaN", "undefined", "null"):
            self.assertNotIn(word, drawn["text"])
        document = json.loads(text)
        self.assertEqual(drawn["rows"], len(document["dwells"]["rows"]))
        lines = dict(drawn["lines"])
        summary = document["summary"]
        for term, member in SUMMARY_LINES.items():
            if summary[member] is not None:
                self.assertNotIn(lines.get(term), (None, "-", "not counted"), term)
        for term, member in RANGE_LINES.items():
            if summary["ranges"][member]["min"] is not None:
                self.assertNotIn(lines.get(term), (None, "-", "none"), term)

    def checked(self, made, problems=()):
        """**The analyzer's check of the experiment's results.json**: the check's outcome, after the
        folder's own problems are asserted the ones given, none by default."""
        analysis = analyze.analyze([made.folder])
        experiment, outcome = analysis.experiments[0]
        self.assertEqual(experiment.problems, list(problems))
        return outcome["results"]

    def assert_passed(self, results):
        """Every member compared and agreeing."""
        words = [analyze.results_words(entry) for entry in results["disagreements"]]
        self.assertEqual(words, [])
        self.assertEqual(results["verdict"], "passed")
        self.assertGreater(results["compared"], 0)

    def document(self, made):
        """The results.json the example wrote, read."""
        with open(os.path.join(made.folder, "results.json"), encoding="utf-8") as file:
            return json.load(file)

    def test_three_sweeps_their_flags_and_a_base_never_read(self):
        card = self.card("three_sweeps")
        setup = fake_experiment.Setup(sweeps=3, flags={(1, "up", 2): "unsettled", (2, "down", 3): "aborted",
                                                       (1, "up", 5): "in_range"})
        base = fake_experiment.make_experiment(card, fake_experiment.baseline_setup(setup))
        made = fake_experiment.make_experiment(card, dataclasses.replace(setup, base=base.id))
        printed = self.write_results(made.folder)
        self.assertIn("27 dwells, 0 notes", printed)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        self.assertEqual(document["format"], "propeller_prober results 2")
        self.assertEqual(document["experiment"]["base"], base.id)
        summary = document["summary"]
        self.assertEqual(summary["points"], {"planned": 27, "recorded": 27, "settled": 25, "unsettled": 1,
                                             "aborted": 1})
        self.assertEqual((summary["flags"]["in_range"], summary["flags"]["other"]), (1, 0))
        self.assertEqual(summary["ranges"]["rpm"]["dwells"], 26)
        self.assertEqual((summary["stops"], summary["warnings"]), ({}, {"card_slow": 1}))
        self.assertIsNotNone(summary["best_grams_per_watt"])
        self.assertEqual(len(document["dwells"]["rows"]), 27)
        self.assertEqual(document["notes"], [])
        # The base beside it on the card changes nothing: removed, the report is the same.
        with open(os.path.join(made.folder, "results.json"), "rb") as file:
            with_base = file.read()
        shutil.rmtree(base.folder)
        self.write_results(made.folder)
        with open(os.path.join(made.folder, "results.json"), "rb") as file:
            self.assertEqual(file.read(), with_base)

    def test_a_reset_and_retry_by_id(self):
        # Boot 1 runs the silence, the zero before and the five up points, and resets in the zero at
        # the turn (7 windows completed); or runs on through the first down point and resets in the
        # second (9). Retry by id runs sweep 1 again as attempt 2, 30 s into boot 2, its clock going
        # back from boot 1's, or 600 s into it, running on past boot 1's.
        for completed, retry_s in ((7, 30), (7, 600), (9, 30)):
            with self.subTest(completed=completed, retry_s=retry_s):
                card = self.card(f"reset_{completed}_{retry_s}")
                made = fake_experiment.make_reset_experiment(card, fake_experiment.Setup(sweeps=2), completed,
                                                             retry_s * 1_000_000)
                self.write_results(made.folder)
                self.assert_passed(self.checked(made))
                rows = self.document(made)["dwells"]["rows"]
                self.assertEqual({(row[0], row[1]) for row in rows}, {(1, 1), (1, 2), (2, 1)})
                recorded = self.document(made)["summary"]["points"]["recorded"]
                self.assertEqual(recorded, len(rows))
                self.assertGreater(recorded, 18)

    def test_a_dry_run(self):
        card = self.card("dry_run")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(dry_run=True, microphones=("bottom",)))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        self.assertIs(document["experiment"]["dry_run"], True)
        self.assertEqual(document["summary"]["flags"]["other"], document["summary"]["points"]["recorded"])

    def test_no_cell_one_microphone_and_no_esc_telemetry(self):
        card = self.card("no_cell")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(cell=False, microphones=("bottom",),
                                                                           esc_telemetry=False))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        summary = self.document(made)["summary"]
        for quantity in ("thrust_g", "esc_temperature_c", "sound_top_dba"):
            self.assertEqual(summary["ranges"][quantity], {"min": None, "max": None, "dwells": 0}, quantity)
        self.assertIsNone(summary["best_grams_per_watt"])
        self.assertEqual(summary["room"]["top"], {"before_dba": None, "after_dba": None, "floor_dba": None,
                                                  "changed": None})

    def test_one_sweep_without_the_silence_after(self):
        card = self.card("no_silence_after")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(closing_silence=False))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        room = self.document(made)["summary"]["room"]
        self.assertTrue(all(levels["after_dba"] is None and levels["changed"] is None for levels in room.values()))
        self.assertTrue(all(levels["floor_dba"] == levels["before_dba"] for levels in room.values()))

    def test_a_room_four_db_louder(self):
        card = self.card("louder_room")
        changes = {position: 4.0 for position in fake_experiment.POSITIONS}
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(room_change_db=changes))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        room = self.document(made)["summary"]["room"]
        self.assertEqual([room[position]["changed"] for position in fake_experiment.POSITIONS], [True] * 3)
        self.assertEqual(self.document(made)["summary"]["warnings"], {"card_slow": 1, "room_changed": 1})

    def test_a_board_reckoning_from_the_zero_line(self):
        # A board printing each row from protocol.md's zero line: its own thrust, copied.
        made = fake_experiment.make_experiment(self.card("zero_line"), fake_experiment.Setup(sweeps=2,
                                                                                            zero_rule="line"))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))

    def test_a_cell_never_calibrated(self):
        card = self.card("uncalibrated")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(sweeps=2, calibrated=False))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        self.assertTrue(all(row[6] is None and row[13] is None for row in document["dwells"]["rows"]))
        self.assertIsNone(document["summary"]["best_grams_per_watt"])

    def test_many_targets_every_dwell_written(self):
        # 1,012 to 5,262 RPM in steps of 50 up, the down leg 25 off them: 171 distinct targets, past
        # the 160 an earlier report kept, every dwell written.
        card = self.card("many_targets")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(
            start_rpm=1012, top_rpm=5262, step_up_rpm=50, step_down_rpm=50, down_offset_rpm=25,
            microphones=("bottom",)))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        self.assertEqual(len(document["dwells"]["rows"]), 171)
        # 86 points up, past the 60 a leg may have: no plan the board would make, none counted.
        self.assertIsNone(document["summary"]["points"]["planned"])

    def test_a_run_of_its_silence_alone(self):
        # As every run that is not a dry run while real runs are off: its silence recorded, then
        # ended; its config.json plans a sweep that never ran.
        card = self.card("silence_alone")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(sweeps=0, closing_silence=False))
        path = os.path.join(made.folder, "config.json")
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
        config["sweep"]["sweeps"] = 1
        config["state"] = "ended"
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            json.dump(config, file, indent=2)
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        document = self.document(made)
        summary = document["summary"]
        self.assertEqual(summary["points"], {"planned": 9, "recorded": 0, "settled": 0, "unsettled": 0, "aborted": 0})
        self.assertTrue(all(span == {"min": None, "max": None, "dwells": 0} for span in summary["ranges"].values()))
        self.assertIsNone(summary["best_grams_per_watt"])
        self.assertEqual(document["dwells"]["rows"], [])
        self.assertTrue(all(levels["before_dba"] is not None and levels["after_dba"] is None
                            for levels in summary["room"].values()))

    def test_a_stop_and_warnings(self):
        # Sweep 1's fourth up dwell aborted by a stop at its force limit; the ESC's replies failing
        # twice before it; events.csv holds each line, in time order.
        card = self.card("stop_and_warnings")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(flags={(1, "up", 4): "aborted"}))
        path = os.path.join(made.folder, "events.csv")
        rows = rows_of(path)
        dwell = [window for window in made.windows if (window.kind, window.leg, window.index) == ("dwell", "up", 4)][0]
        stop_us = dwell.end_us - 1
        added = [events_row(dwell.start_us + 10, "warning",
                            f"warning time_us={dwell.start_us + 10} code=bad_replies text=12 % failed, in a second"),
                 events_row(dwell.start_us + 20, "warning",
                            f"warning time_us={dwell.start_us + 20} code=bad_replies text=11 % failed"),
                 events_row(stop_us, "stop", f"stop time_us={stop_us} reason=force_limit value=110.5")]
        body = sorted(rows[1:] + added, key=lambda row: int(row[0]))
        write_rows(path, [rows[0]] + body)
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        summary = self.document(made)["summary"]
        self.assertEqual(summary["stops"], {"force_limit": 1})
        # In the order each first came: the fake's slow write after the second up dwell, then the
        # replies failing in the fourth.
        self.assertEqual(list(summary["warnings"].items()), [("card_slow", 1), ("bad_replies", 2)])
        self.assertEqual(summary["points"]["aborted"], 1)

    def many_dwells(self, name, count):
        """**A fake run whose points.csv holds `count` dwell rows**, the fake's own dwells repeated,
        each with a place of its own and a thrust of its own, between its silence and its zero
        before and its other zeros and the silence after."""
        made = fake_experiment.make_experiment(self.card(name), fake_experiment.Setup(microphones=("bottom",)))
        path = os.path.join(made.folder, "points.csv")
        rows = rows_of(path)
        header, body = rows[0], rows[1:]
        dwells = [row for row in body if row[header.index("kind")] == "dwell"]
        many = []
        for number in range(count):
            row = list(dwells[number % len(dwells)])
            row[header.index("sweep")] = str(number // 1000 + 1)
            row[header.index("index")] = str(number % 1000 + 1)
            row[header.index("thrust_g")] = f"{1 + number / 10_000:.6f}"
            many.append(row)
        others = [row for row in body if row[header.index("kind")] != "dwell"]
        write_rows(path, [header] + others[:2] + many + others[2:])
        return made

    def test_ten_thousand_dwell_rows(self):
        # 10,000 dwell rows, past anything a run plans, points.csv about 2 MB: both examples write
        # them within LONGEST_S, holding no more memory than for 1,000 rows but MORE_MEMORY_KB, and
        # the analyzer's check of the file passes.
        made = self.many_dwells("ten_thousand", 10_000)
        fewer = self.many_dwells("one_thousand", 1_000)
        self.assertGreater(os.path.getsize(os.path.join(made.folder, "points.csv")), 1_500_000)
        scratch = os.path.join(self.folder, "measured")
        os.makedirs(scratch, exist_ok=True)
        measured = {}
        for name, folder in (("1,000", fewer.folder), ("10,000", made.folder)):
            card_folder = os.path.dirname(os.path.dirname(folder))
            for example, arguments in ((self.example, [folder]),
                                       (self.firmware_example, [card_folder, os.path.basename(folder)])):
                status, _, error, seconds, peak_kb = run_measured([example, *arguments], scratch)
                self.assertEqual(status, 0, error)
                measured[(name, os.path.basename(example))] = (round(seconds, 3), peak_kb)
        print(f"\n(dwell rows, example): (s, peak kB): {measured}", file=sys.stderr)
        for example in (self.example, self.firmware_example):
            seconds, peak_kb = measured[("10,000", os.path.basename(example))]
            _, fewer_kb = measured[("1,000", os.path.basename(example))]
            self.assertLess(seconds, LONGEST_S, example)
            if peak_kb is None or fewer_kb is None:
                # Off Linux no peak is read: the memory's check skipped, saying so, the time's held.
                with self.subTest(f"{os.path.basename(example)}'s memory"):
                    self.skipTest(NO_PROC)
                continue
            self.assertLess(peak_kb - fewer_kb, MORE_MEMORY_KB, f"{example}: {peak_kb} kB against {fewer_kb}")
        self.write_results(made.folder)
        experiment = analyze.Experiment(analyze.Folder(made.folder))
        self.assert_passed(analyze.check_results(experiment))
        document = self.document(made)
        self.assertEqual(len(document["dwells"]["rows"]), 10_000)
        self.assertEqual(document["summary"]["points"]["recorded"], 10_000)
        self.assertEqual(document["summary"]["ranges"]["thrust_g"]["max"], 1.9999)

    def test_a_points_csv_without_its_optional_column(self):
        # The ESC's temperature, a column an older points.csv may lack: its range null, a note, the
        # rest as it was; the analyzer names the column missing as a problem with the folder.
        card = self.card("optional_column")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup())
        path = os.path.join(made.folder, "points.csv")
        rows = rows_of(path)
        place = rows[0].index("esc_temperature_c")
        write_rows(path, [row[:place] + row[place + 1:] for row in rows])
        self.write_results(made.folder)
        results = self.checked(made, ["points.csv lacks the column(s) protocol.md gives it: esc_temperature_c"])
        self.assert_passed(results)
        document = self.document(made)
        self.assertEqual(document["summary"]["ranges"]["esc_temperature_c"], {"min": None, "max": None, "dwells": 0})
        self.assertEqual(document["notes"], ["points.csv has no column esc_temperature_c: no range of it"])

    def test_from_a_pack(self):
        # The folder's results.json, then the folder packed as the board's `GET /pack` packs it: the
        # analyzer reads the pack's members, their sizes the folder's.
        card = self.card("packed")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        self.write_results(made.folder)
        pack = fake_experiment.write_pack(os.path.join(self.folder, "packed.zip"), [made.folder])
        analysis = analyze.analyze([pack])
        experiment, outcome = analysis.experiments[0]
        self.assertEqual(experiment.problems, [])
        self.assert_passed(outcome["results"])
        compared = [entry for entry in outcome["results"]["comparisons"] if entry["quantity"] == "card_bytes"]
        self.assertEqual([entry["verdict"] for entry in compared], ["agrees"])

    def test_the_end_of_a_run_adds_its_report_to_events_csv(self):
        # The board counts the folder and reads events.csv's stops and warnings as it writes the
        # report; the run's end then adds the report's event to events.csv, and the lines said while
        # it wrote before that, a warning among them: the analyzer's count is larger by those rows,
        # and card_bytes and the warnings agree with the files as they were before them.
        card = self.card("run_end")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        self.write_results(made.folder)
        path = os.path.join(made.folder, "events.csv")
        rows = rows_of(path)
        end_us = int(rows[-1][0]) + 2_000_000
        said = (f"event time_us={end_us} kind=report text={made.id}: results.json written, 9 dwells, in 312 ms; the "
                "card's thread kept 7810 bytes of its stack")
        client_us = end_us - 200_000
        warning_us = end_us - 100_000
        write_rows(path, rows + [events_row(client_us, "client", f"event time_us={client_us} kind=client text=browser2 "
                                                                  "joined"),
                                 events_row(warning_us, "warning", f"warning time_us={warning_us} code=card_low "
                                                                   "text=0.9 GB left on the card"),
                                 events_row(end_us, "event", said)])
        results = self.checked(made)
        self.assert_passed(results)
        entry = [entry for entry in results["comparisons"] if entry["quantity"] == "card_bytes"][0]
        self.assertEqual(entry["reason"], "the folder's bytes before a run's end added its report's rows to events.csv")
        # The warning said while the report was written is in events.csv, not in results.json.
        self.assertEqual(self.document(made)["summary"]["warnings"], {"card_slow": 1})
        self.assertEqual(analyze.event_codes(analyze.Experiment(analyze.Folder(made.folder)))[1],
                         [["card_slow", 1], ["card_low", 1]])
        # One byte off is named, whatever events.csv gained.
        document = self.document(made)
        document["summary"]["card_bytes"] += 1
        with open(os.path.join(made.folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump(document, file)
        results = self.checked(made)
        self.assertEqual(results["verdict"], "failed")
        self.assertEqual([(entry["where"], entry["quantity"]) for entry in results["disagreements"]],
                         [("results.json: summary", "card_bytes")])

    def test_a_config_json_the_board_cannot_read(self):
        # A byte that is not UTF-8 inside a key; a file past the 16 KB a config.json may have; 4,200
        # small values in 11 KB, past the 4,096 the board's reader takes; members nested 20 levels
        # deep, past its 16; a propeller of 200 members more, past the 128 values the report keeps
        # of the members it reads; and config.json missing, config.json.new alone, which the board
        # never reads. Both writers read config.json as the board does, so that they note the same and
        # write the same bytes, every member of config.json `null`; the analyzer's reference reads
        # it by the same rule, and its check passes. Its own analysis reads the file its own way.
        card = self.card("config_unreadable")
        for name, ending, problems in (
                ("not_text", "it is not text", []),
                ("too_large", "larger than the 16384 bytes one may have", []),
                ("many_values", "too many values for a config.json", []),
                ("too_deep", "nested too deeply for a config.json", []),
                ("kept_values", f"kept members hold more than {analyze.RESULTS_FACTS_MOST_VALUES} values", []),
                # A missing file: Rust words the system's error 2 in the system's own words, "No
                # such file or directory" on Linux and macOS, "The system cannot find the file
                # specified." on Windows, in its own language; the number alone is the same.
                ("only_new", "(os error 2)",
                 ["config.json is missing: config.json.new read in its place, as a power cut came between its write "
                  "and its rename"])):
            with self.subTest(name=name):
                made = fake_experiment.make_experiment(card, fake_experiment.Setup(name=name,
                                                                                   microphones=("bottom",)))
                path = os.path.join(made.folder, "config.json")
                with open(path, "rb") as file:
                    raw = file.read()
                config = json.loads(raw)
                if name == "not_text":
                    # Just after the first key's opening quote.
                    at = raw.index(b'"') + 1
                    raw = raw[:at] + b"\xff" + raw[at:]
                elif name == "too_large":
                    config["padding"] = "x" * (16 * 1024)
                    raw = json.dumps(config, indent=2).encode("ascii")
                elif name == "many_values":
                    config["padding"] = [0] * 4200
                    raw = json.dumps(config, indent=2).encode("ascii").replace(b"\n    0", b"0")
                elif name == "too_deep":
                    nested = 0
                    for _ in range(20):
                        nested = [nested]
                    config["padding"] = nested
                    raw = json.dumps(config, indent=2).encode("ascii")
                elif name == "kept_values":
                    config["propeller"].update({f"m{number}": number for number in range(200)})
                    raw = json.dumps(config, indent=2).encode("ascii")
                if name == "only_new":
                    os.rename(path, path + ".new")
                else:
                    with open(path, "wb") as file:
                        file.write(raw)
                    self.assertLessEqual(len(raw), 16 * 1024 if name != "too_large" else len(raw))
                self.write_results(made.folder)
                document = self.document(made)
                self.assertEqual(len(document["notes"]), 1, document["notes"])
                note = document["notes"][0]
                self.assertTrue(note.startswith("config.json unreadable: ") and note.endswith(ending), note)
                self.assertIsNone(document["experiment"]["id"])
                self.assertIsNone(document["summary"]["points"]["planned"])
                self.assertIsNone(document["summary"]["duration_s"])
                self.assert_passed(self.checked(made, problems))

    def test_long_and_broken_rows_are_read_as_the_board_reads_them(self):
        # events.csv's rows past the fake's own, in time order: a `config` warning naming every
        # parameter refused, 4,250 bytes, past the 4,096 an earlier report read and within the
        # longest it reads now; a warning longer than that, passed over; and a warning whose quoted
        # text never closes, then one more. The board reads a line at a time, so the quote is left
        # out with its line alone, where Python's csv would carry it on and swallow the next row.
        # points.csv gains two dwell rows the board leaves out: one longer than the longest row,
        # an empty cell past its columns making it so, and, last, one whose quote never closes,
        # which Python's csv would read to the file's end.
        card = self.card("long_rows")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        path = os.path.join(made.folder, "events.csv")
        rows = rows_of(path)
        last_us = int(rows[-1][0])
        start = f"warning time_us={last_us + 1} code=config text="
        long_line = start + "refused: " + "x" * (4250 - len(start) - 9)
        longer = f"warning time_us={last_us + 2} code=too_long text=" + "y" * analyze.RESULTS_LONGEST_ROW
        write_rows(path, rows + [events_row(last_us + 1, "warning", long_line),
                                 events_row(last_us + 2, "warning", longer)])
        with open(path, "a", newline="\n", encoding="utf-8") as file:
            file.write(f'{last_us + 3},,warning,"warning time_us={last_us + 3} code=open text=a quote, never closed\n')
            file.write(f"{last_us + 4},,warning,warning time_us={last_us + 4} code=after text=the next row\n")
        points_path = os.path.join(made.folder, "points.csv")
        points = rows_of(points_path)
        header = points[0]
        dwell = [row for row in points[1:] if row[header.index("kind")] == "dwell"][0]
        too_long = list(dwell)
        too_long[header.index("index")] = "98"
        too_long.append(" " * analyze.RESULTS_LONGEST_ROW)
        write_rows(points_path, points + [too_long])
        open_quote = list(dwell)
        open_quote[header.index("index")] = "99"
        open_quote[header.index("flags")] = '"unsettled'
        with open(points_path, "a", newline="\n", encoding="utf-8") as file:
            file.write(",".join(open_quote) + "\n")
        printed = self.write_results(made.folder)
        self.assertIn(" 4 notes", printed)
        # The analyzer's own reading of the damaged points.csv may find problems of its own: the
        # check of results.json is the one asked about here.
        experiment = analyze.Experiment(analyze.Folder(made.folder))
        self.assert_passed(analyze.check_results(experiment))
        document = self.document(made)
        self.assertEqual(document["summary"]["warnings"], {"card_slow": 1, "config": 1, "after": 1})
        self.assertEqual(document["summary"]["points"]["recorded"], 9)
        self.assertEqual(document["notes"], [
            f"points.csv holds a line longer than {analyze.RESULTS_LONGEST_ROW} bytes: left out",
            "points.csv holds a row whose quoted cell runs past the line's end: left out",
            f"events.csv holds a line longer than {analyze.RESULTS_LONGEST_ROW} bytes: left out",
            "events.csv holds a row whose quoted cell runs past the line's end: left out"])

    def test_hand_made_cells_and_numbers_read_as_the_board_reads_them(self):
        # Cells only a hand puts in points.csv, each a number to Python and none to Rust: digits
        # with an underscore, Arabic-Indic digits, full-width digits, and a number or a leg after
        # U+001F, which Python's strip() trims and Rust's trim() keeps. In config.json, a device's
        # member of 4,400 digits, past the 4,300 Python's int() reads, which the board reads as a
        # number like any other, and a propeller's diameter of 2⁵³ + 1, which the board copies as
        # the double it reads, 2⁵³. Both writers agree, and so does the analyzer's check.
        card = self.card("hand_made")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        points_path = os.path.join(made.folder, "points.csv")
        points = rows_of(points_path)
        header = points[0]
        dwells = [row for row in points[1:] if row[header.index("kind")] == "dwell"]
        separator = chr(0x1F)
        for row, column, text in ((dwells[0], "thrust_g", "1_0"),
                                  (dwells[1], "power_w", chr(0x661) + chr(0x662)),
                                  (dwells[2], "current_a", chr(0xFF11) + chr(0xFF12)),
                                  (dwells[3], "supply_v", separator + "8.9"),
                                  (dwells[4], "leg", separator + "up")):
            row[header.index(column)] = text
        write_rows(points_path, points)
        config_path = os.path.join(made.folder, "config.json")
        with open(config_path, encoding="utf-8") as file:
            config = json.load(file)
        config["propeller"]["diameter_mm"] = 2 ** 53 + 1
        # json.dumps writes no integer past 4,300 digits either: the member goes in as text.
        raw = json.dumps(config, indent=2)
        raw = raw[:raw.rindex("}")].rstrip() + ',\n  "device_padding": 1' + "0" * 4400 + "\n}\n"
        self.assertLessEqual(len(raw), 16 * 1024)
        with open(config_path, "w", newline="\n", encoding="utf-8") as file:
            file.write(raw)
        self.write_results(made.folder)
        experiment = analyze.Experiment(analyze.Folder(made.folder))
        self.assert_passed(analyze.check_results(experiment))
        document = self.document(made)
        self.assertEqual(document["experiment"]["propeller"]["diameter_mm"], 2 ** 53)
        rows = document["dwells"]["rows"]
        columns = document["dwells"]["columns"]
        self.assertIsNone(rows[0][columns.index("thrust_g")])
        self.assertIsNone(rows[1][columns.index("power_w")])
        self.assertIsNone(rows[2][columns.index("current_a")])
        self.assertIsNone(rows[4][columns.index("leg")])
        self.assertEqual(document["summary"]["ranges"]["supply_v"]["dwells"], len(rows) - 1)

    def test_a_down_step_unlike_the_up_step(self):
        # 3,000 to 7,000 RPM in steps of 1,000 up, five points; 6,500 down in steps of 500, eight:
        # each leg planned by its own step, by the crate and by the analyzer alike.
        card = self.card("down_step")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(step_down_rpm=500, microphones=("bottom",)))
        self.write_results(made.folder)
        self.assert_passed(self.checked(made))
        points = self.document(made)["summary"]["points"]
        self.assertEqual((points["planned"], points["recorded"]), (13, 13))

    def test_the_members_named_and_in_the_formats_order(self):
        # results.json without `made_by` and `notes`, with a member the format does not have, and
        # its dwells before its summary: each named, though the values of the board's own members
        # are never compared.
        card = self.card("members")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        self.write_results(made.folder)
        document = self.document(made)
        changed = {"format": document["format"], "made": "not the board's clock", "experiment": document["experiment"],
                   "dwells": document["dwells"], "summary": document["summary"], "extra": {"head": 1}}
        with open(os.path.join(made.folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump(changed, file)
        results = self.checked(made)
        self.assertEqual(results["verdict"], "failed")
        self.assertEqual(sorted((entry["where"], entry["quantity"], entry["reason"])
                                for entry in results["disagreements"]),
                         [("results.json: document", "extra", "a member the format does not have"),
                          ("results.json: document", "made_by", "results.json lacks this member"),
                          ("results.json: document", "members", "results.json's members are not in the format's order"),
                          ("results.json: document", "notes", "results.json lacks this member")])

    def test_a_number_changed_is_named(self):
        # A dwell's speed, copied from points.csv, moved by its last bit; and its g/W, worked out, by
        # a ten-thousandth: each named by its row and its column. Within the printing, g/W agrees.
        card = self.card("changed_number")
        made = fake_experiment.make_experiment(card, fake_experiment.Setup(microphones=("bottom",)))
        self.write_results(made.folder)
        path = os.path.join(made.folder, "results.json")
        with open(path, encoding="utf-8") as file:
            text = file.read()
        lines = text.split("\n")
        rpm = analyze.DWELL_COLUMNS.index("rpm")
        ratio = analyze.DWELL_COLUMNS.index("grams_per_watt")
        for number, line in enumerate(lines):
            if line.startswith("[1, 1, \"up\", 2, "):
                comma = line.endswith(",")
                row = json.loads(line.rstrip(","))
                row[rpm] = float.fromhex(float(row[rpm]).hex()) * (1 + 2 ** -52)
                row[ratio] *= 1.0 + 1e-4
                lines[number] = json.dumps(row) + ("," if comma else "")
                break
        else:
            self.fail("no second up dwell")
        with open(path, "w", newline="\n", encoding="utf-8") as file:
            file.write("\n".join(lines))
        results = self.checked(made)
        self.assertEqual(results["verdict"], "failed")
        label = "sweep 1, up leg, point 2 (4000 RPM)"
        self.assertEqual(sorted((entry["where"], entry["quantity"]) for entry in results["disagreements"]),
                         [(f"results.json: dwells, {label}", "grams_per_watt"),
                          (f"results.json: dwells, {label}", "rpm")])


class Formats(unittest.TestCase):
    """**Another format**: an earlier firmware's results.json is a note, never checked; one of no
    format this analyzer knows is refused, not compared."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.mkdtemp(prefix="results_formats_")
        cls.made = fake_experiment.make_experiment(os.path.join(cls.folder, "card"),
                                                   fake_experiment.Setup(microphones=("bottom",)))

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def test_an_earlier_format_is_a_note(self):
        with open(os.path.join(self.made.folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump({"format": "propeller_prober results 1", "head": {}, "points": {}}, file)
        experiment, outcome = analyze.analyze([self.made.folder]).experiments[0]
        self.assertIsNone(outcome["results"])
        self.assertIn(f"results.json: made by an earlier firmware: report id={self.made.id} makes it again",
                      experiment.notes)
        self.assertEqual(experiment.problems, [])

    def test_another_format_is_refused(self):
        with open(os.path.join(self.made.folder, "results.json"), "w", newline="\n", encoding="utf-8") as file:
            json.dump({"format": "propeller_prober results 3"}, file)
        _, outcome = analyze.analyze([self.made.folder]).experiments[0]
        self.assertEqual(outcome["results"]["verdict"], "not run")
        self.assertEqual(outcome["results"]["refused_part"], "format")
        self.assertIn("not \"propeller_prober results 2\"", outcome["results"]["refused"])


class WithoutTheirTools(unittest.TestCase):
    """**What needs a tool is skipped without it, its reason said, and nothing else is**: the
    shapes without cargo on the PATH, as on a computer with no Rust; only the drawing of each
    results.json without JavaScriptCore, as on Windows or macOS; only the examples' memory off
    Linux, whose /proc alone gives a program's peak. The shapes and the drawing run here into a
    result of their own. **Where the tool is, what needs it runs**: each decision held to the tool
    looked for apart from it."""

    def test_without_cargo_the_shapes_are_skipped(self):
        # The PATH an empty folder, so that no cargo is found on it, and none could run.
        empty = tempfile.mkdtemp(prefix="no_cargo_")
        try:
            with mock.patch.dict(os.environ, {"PATH": empty}):
                result = unittest.TestResult()
                unittest.defaultTestLoader.loadTestsFromTestCase(Shapes).run(result)
        finally:
            shutil.rmtree(empty, ignore_errors=True)
        self.assertEqual(result.errors + result.failures, [])
        self.assertEqual([reason for _, reason in result.skipped], [NO_CARGO])
        self.assertEqual(result.testsRun, 0)

    def test_without_javascriptcore_only_the_drawing_is_skipped(self):
        # A test of the shapes' kind with no page, as setUpClass leaves it without the library,
        # the library taken away here too: its drawing a subtest skipped with its reason, and the
        # test running on after it.
        went_on = []

        class Drawing(unittest.TestCase):
            page = None

            def runTest(self):
                Shapes.assert_drawn(self, "{}")
                went_on.append(True)

        result = unittest.TestResult()
        # This module's own `jsc`, as an import that failed leaves it.
        with mock.patch.object(sys.modules[__name__], "jsc", None):
            Drawing().run(result)
        self.assertEqual(result.errors + result.failures, [])
        self.assertEqual([reason for _, reason in result.skipped], [NO_JAVASCRIPTCORE])
        self.assertEqual(went_on, [True])

    def test_off_linux_no_peak_is_read(self):
        # As on macOS: no /proc read, the peak None, and the run still timed and its output read.
        scratch = tempfile.mkdtemp(prefix="measured_")
        try:
            with mock.patch.object(sys, "platform", "darwin"):
                status, printed, said, seconds, peak_kb = run_measured(
                    [sys.executable, "-c", "print('measured')"], scratch)
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
        self.assertEqual((status, said, peak_kb), (0, "", None))
        self.assertEqual(printed.strip(), "measured")
        self.assertGreater(seconds, 0.0)

    def test_where_the_tools_are_nothing_is_skipped(self):
        # The rule's other half, or a skip that came everywhere would leave the suite green with
        # the shapes never run: WebKitGTK's library loaded here by the name jsc.py gives it, jsc.py
        # is imported and the page is made; cargo found on the PATH, the shapes' own setUpClass
        # runs without a skip, their page made too; on Linux, a program's peak memory is read.
        try:
            ctypes.CDLL("libjavascriptcoregtk-4.1.so.0")
            library_loads = True
        except OSError:
            library_loads = False
        if library_loads:
            self.assertIsNotNone(jsc)
            self.assertIsNotNone(results_page())
        if shutil.which("cargo") is not None:
            self.assertIsNone(shapes_skip_reason())
            try:
                Shapes.setUpClass()
            except unittest.SkipTest as skipped:
                # Raised out of a test, a SkipTest would mark this one skipped: a failure instead.
                self.fail(f"cargo is on the PATH, yet the shapes are skipped: {skipped}")
            try:
                if library_loads:
                    self.assertIsNotNone(Shapes.page)
            finally:
                Shapes.tearDownClass()
        if sys.platform.startswith("linux"):
            scratch = tempfile.mkdtemp(prefix="measured_")
            try:
                # Long enough for the program to run past its start, where its peak is read.
                peak_kb = run_measured([sys.executable, "-c", "import time; time.sleep(0.2)"], scratch)[4]
            finally:
                shutil.rmtree(scratch, ignore_errors=True)
            self.assertIsNotNone(peak_kb)


if __name__ == "__main__":
    unittest.main()
