#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The fetch tool's tests: tools/fetch.py on a fake board, without a port.

    python3 -B -m unittest tools/test_fetch.py                 # from the repository's root

The fake board holds a card, its files by their paths, and answers console.py's Console as the
board does (protocol.md): `boot` at each attach, `hello`, `time`, `stop` and `disarm`, `experiment
list`'s items, and `file get` in `file_data` pieces and `file_end`, made by test_console.py's own
`file_lines`. Then the ways a fetch has gone wrong, or could: the card still mounting after the
attach's restart, and so `busy`; a card held for good; a refusal that holds for every file; a
piece lost, which fails the file until it is asked for again; a restart in the middle of a file;
the port lost part-way; a results.json the run's end did not write, and one the card has that does
not come; a recording index.csv names and the card does not have; a name in index.csv that would
climb out of the folder; a file left short on the disk, one grown longer, and one present with no
record of its size. Each must end with every file whole, or with what is missing named and the
exit status 1. And the attaches: twelve files to each, and none at all when nothing is left to
fetch. Last, the command line whole, main() through attached(), on a fake port's claim.
"""
import contextlib
import io
import os
import sys
import tempfile
import unittest
import unittest.mock

TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import console  # noqa: E402  (this directory's, found once the path is set)
import fetch  # noqa: E402
from test_console import ScriptedLink, file_bytes, file_lines  # noqa: E402

IDENTIFIER = "2026-12-06_1510_p08a"
FOLDER = f"experiments/{IDENTIFIER}"
BOOT = "boot protocol=1 firmware=0.1.test reset_reason=USB"


def index_csv(recordings):
    """index.csv's text for these recordings: its header as the board writes it, a row each, and the
    silence's files named twice, as on the card (one row per window and source)."""
    lines = ["file,sweep,attempt,leg,point,microphone,target_rpm,rpm,start_us,end_us"]
    for name in recordings:
        source = "vibration" if name.startswith("vibration/") else name.rsplit("_", 1)[-1][:-len(".wav")]
        lines.append(f"{name},1,1,up,1,{source},3000,3001.5,1000,2000")
    lines.append(lines[1])
    return ("\n".join(lines) + "\n").encode("ascii")


def card_of(recordings, results=True, health=True):
    """A card holding one experiment: its top files, index.csv naming these recordings, and each
    recording a few pieces long, its bytes different from every other's. `health=False` is a run
    from before firmware 0.2, which has no health.csv."""
    files = {
        "README.txt": b"propeller_prober experiment, format version 1\n",
        "index.csv": index_csv(recordings),
        "config.json": b'{"kind": "propeller"}\n',
        "telemetry.csv": file_bytes(2 * console.PIECE_BYTES + 17),
        "points.csv": b"kind,target_rpm\ndwell,3000\n",
        "events.csv": b"time_us,kind\n1,start\n",
    }
    if health:
        files["health.csv"] = b"time_us,cpu_percent\n1,30\n"
    if results:
        files["results.json"] = b'{"format": 2}\n'
    for number, name in enumerate(recordings):
        files[name] = bytes([number]) + file_bytes(console.PIECE_BYTES + 100 * number)
    return {f"{FOLDER}/{name}": data for name, data in files.items()}


def recordings(count):
    """Recordings as index.csv names them: three microphones and the vibration a dwell."""
    names = []
    for point in range(count):
        for source in ("bottom", "plane", "top"):
            names.append(f"audio/sweep1_up_{point + 1:02d}_{source}.wav")
        names.append(f"vibration/sweep1_up_{point + 1:02d}.wav")
    return sorted(names)


class LosingLink(ScriptedLink):
    """test_console.py's scripted port, which can be lost: once `lost` is set, read() and write()
    raise OSError, as pyserial's do when the cable is pulled or the port re-enumerates."""

    def __init__(self, answer):
        # `super()` is ScriptedLink: its queue, its written lines and its answer.
        super().__init__(answer)
        self.lost = False

    def read(self, size):
        if self.lost:
            raise OSError(5, "Input/output error")
        return super().read(size)

    def write(self, data):
        if self.lost:
            raise OSError(5, "Input/output error")
        super().write(data)


class FakeBoard:
    """**The stand, as the fetch tool reaches it**: a card of files by their paths, and an attach
    that restarts the board, as opening the port does.

    The ways it goes wrong are set before a fetch: `busy_after_boot`, how many `file get`s after
    each restart answer `busy`, the card still mounting; `busy_for_good`, every one, as a report
    that holds the card would; `refuse_with`, a code every one is refused with; `lose_piece`, paths
    whose first get loses a piece; `restart_during`, paths whose first get the board restarts in the
    middle of; `lose_port_at`, a path whose first get loses the port, unanswered. Each attach and
    each path asked for is counted."""

    def __init__(self, files, experiments=()):
        self.files = dict(files)
        self.experiments = list(experiments)
        self.attaches = 0
        self.asked = []
        self.busy_after_boot = 0
        self.busy_left = 0
        self.busy_for_good = False
        self.lose_piece = set()
        self.restart_during = set()
        self.refuse_with = None
        self.lose_port_at = None

    @contextlib.contextmanager
    def attach(self):
        """fetch.attached() without a port: a Stand on a scripted link, the board's boot first."""
        self.attaches += 1
        self.restarted()
        link = LosingLink(self.answer)
        link.feed(BOOT)
        stand = fetch.Stand(link, None)
        try:
            stand.greet()
            yield stand
        finally:
            stand.close()

    def restarted(self):
        self.busy_left = self.busy_after_boot

    def answer(self, link, line):
        words = line.split()
        if words[0] in ("hello", "time", "stop", "disarm"):
            link.feed(f"ok {words[0]}")
            return
        if line == "experiment list":
            link.feed(*self.experiments, f"ok experiment list count={len(self.experiments)}")
            return
        if words[:2] != ["file", "get"]:
            link.feed(f"error {words[0]} code=unknown_command text=not the fake board's")
            return
        path = console.fields_of(words[2:]).get("path", "")
        self.asked.append(path)
        if self.busy_for_good:
            link.feed("error file code=busy text=a report is being written")
            return
        if self.refuse_with is not None:
            link.feed(f"error file code={self.refuse_with} text=refused by the fake board")
            return
        if self.busy_left > 0:
            self.busy_left -= 1
            link.feed("error file code=busy text=the card is still mounting")
            return
        if path == self.lose_port_at:
            # Lost before any answer: this get waits out its reply, and the next one's write raises.
            self.lose_port_at = None
            link.lost = True
            return
        if path not in self.files:
            link.feed(f"error file code=not_found text={path}: No such file or directory (os error 2)")
            return
        data = self.files[path]
        lines = file_lines(data)
        if path in self.restart_during:
            self.restart_during.discard(path)
            # A piece, then the board's restart: the rest never comes, and the card mounts again.
            link.feed(lines[0], BOOT)
            self.restarted()
            return
        if path in self.lose_piece:
            self.lose_piece.discard(path)
            lines = lines[1:]
        link.feed(*lines, f"ok file get path={path} bytes={len(data)} crc32={lines[-1].split('crc32=')[1]}")


class FetchTests(unittest.TestCase):
    """A fetch into a temporary folder, from a fake board. The console's usual wait is shortened
    to 0.4 s and the busy pause to a hundredth, as test_console.py shortens its waits, so that a
    test runs in a second or two."""

    def setUp(self):
        self.saved = (console.REPLY_WAIT_SECONDS, fetch.BUSY_PAUSE_SECONDS, fetch.BUSY_WAIT_SECONDS)
        console.REPLY_WAIT_SECONDS = 0.4
        fetch.BUSY_PAUSE_SECONDS = 0.01
        fetch.BUSY_WAIT_SECONDS = 0.5
        self.parent = tempfile.TemporaryDirectory()
        self.addCleanup(self.parent.cleanup)
        self.output = io.StringIO()

    def tearDown(self):
        console.REPLY_WAIT_SECONDS, fetch.BUSY_PAUSE_SECONDS, fetch.BUSY_WAIT_SECONDS = self.saved

    def fetch(self, board):
        with contextlib.redirect_stdout(self.output):
            return fetch.fetch_experiment(board.attach, IDENTIFIER, self.parent.name)

    def local(self, name):
        return os.path.join(self.parent.name, IDENTIFIER, *name.split("/"))

    def assert_whole(self, board):
        """Every file of the card here, byte for byte."""
        for path, data in board.files.items():
            name = path[len(FOLDER) + 1:]
            with open(self.local(name), "rb") as file:
                self.assertEqual(file.read(), data, name)

    def printed(self):
        return self.output.getvalue()

    def test_a_whole_experiment_comes_twelve_files_to_an_attach(self):
        board = FakeBoard(card_of(recordings(7)))
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assert_whole(board)
        # The top files in one attach, then 28 recordings, twelve to an attach: 12, 12 and 4.
        self.assertEqual(board.attaches, 1 + 3)
        self.assertEqual(len(board.asked), len(board.files))
        # The folder holds the card's files and nothing else, the record beside it: the analyzer
        # counts the folder's every file against results.json's card_bytes.
        here = set()
        for walked, _, files in os.walk(os.path.join(self.parent.name, IDENTIFIER)):
            for name in files:
                here.add(os.path.relpath(os.path.join(walked, name), self.parent.name).replace(os.sep, "/"))
        self.assertEqual(here, {f"{IDENTIFIER}/{path[len(FOLDER) + 1:]}" for path in board.files})
        record = os.path.join(self.parent.name, IDENTIFIER + ".fetched")
        with open(record, encoding="ascii") as file:
            self.assertEqual(file.readline(), "file,bytes\n")
            self.assertEqual(len(file.readlines()), len(board.files))
        self.assertIn(f"whole, 36 files of {sum(len(data) for data in board.files.values()):,} bytes, "
                      "28 recordings as index.csv names them", self.printed())

    def test_a_second_run_asks_for_nothing_and_does_not_attach(self):
        board = FakeBoard(card_of(recordings(2)))
        self.assertEqual(self.fetch(board), 0)
        board.attaches = 0
        board.asked = []
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assertEqual(board.attaches, 0)
        self.assertEqual(board.asked, [])
        self.assertIn("every file is here whole already", self.printed())

    def test_a_short_file_a_longer_one_and_one_with_no_record_are_fetched_again(self):
        board = FakeBoard(card_of(recordings(2)))
        self.assertEqual(self.fetch(board), 0)
        # A save cut part-way: the right name, too few bytes.
        short = "audio/sweep1_up_01_top.wav"
        with open(self.local(short), "r+b") as file:
            file.truncate(100)
        # Longer than its record, as a file written over by something else: not the board's either.
        longer = "audio/sweep1_up_02_bottom.wav"
        with open(self.local(longer), "ab") as file:
            file.write(b"more")
        # Present and the right size, but nothing recorded it as whole: existence alone is not enough.
        unrecorded = "vibration/sweep1_up_02.wav"
        record = fetch.Record(os.path.join(self.parent.name, IDENTIFIER + ".fetched"),
                              os.path.join(self.parent.name, IDENTIFIER))
        del record.sizes[unrecorded]
        record.keep("index.csv", record.sizes["index.csv"])
        board.asked = []
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assertEqual(sorted(board.asked), sorted(f"{FOLDER}/{name}" for name in (short, longer, unrecorded)))
        self.assert_whole(board)

    def test_the_card_still_mounting_is_asked_again(self):
        board = FakeBoard(card_of(recordings(1)))
        board.busy_after_boot = 3
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assert_whole(board)

    def test_a_card_held_for_good_stops_the_fetch_in_words(self):
        board = FakeBoard(card_of(recordings(1)))
        board.busy_for_good = True
        self.assertEqual(self.fetch(board), 1)
        self.assertIn("busy for", self.printed())
        self.assertIn("a report is being written", self.printed())
        self.assertIn("run this again for the rest", self.printed())

    def test_a_lost_piece_fails_the_file_and_a_later_attach_fetches_it(self):
        board = FakeBoard(card_of(recordings(4)))
        lost = f"{FOLDER}/audio/sweep1_up_02_plane.wav"
        board.lose_piece.add(lost)
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assert_whole(board)
        self.assertEqual(board.asked.count(lost), 2)
        # The verdict alone, the path once, as the progress line gives it.
        self.assertIn("audio/sweep1_up_02_plane.wav  failed: file_end bytes=", self.printed())
        self.assertIn("1 piece 0 missing of 2", self.printed())
        self.assertIn("asking again for the 1 file that failed", self.printed())

    def test_a_restart_in_the_middle_of_a_file_is_survived(self):
        board = FakeBoard(card_of(recordings(3)))
        board.busy_after_boot = 2
        cut = f"{FOLDER}/audio/sweep1_up_01_plane.wav"
        board.restart_during.add(cut)
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assert_whole(board)
        self.assertIn("audio/sweep1_up_01_plane.wav  failed: the board restarted, after 1 piece; nothing saved",
                      self.printed())

    def test_a_file_failing_twice_is_named_missing(self):
        board = FakeBoard(card_of(recordings(1)))
        lost = f"{FOLDER}/vibration/sweep1_up_01.wav"
        board.lose_piece.add(lost)
        original = board.answer

        def lose_always(link, line):
            # Every get of it loses a piece.
            board.lose_piece.add(lost)
            original(link, line)

        board.answer = lose_always
        self.assertEqual(self.fetch(board), 1)
        self.assertIn("MISSING 1 file that did not come whole: vibration/sweep1_up_01.wav", self.printed())

    def test_a_results_json_the_run_did_not_write_is_a_note(self):
        board = FakeBoard(card_of(recordings(1), results=False))
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assertIn("results.json is not on the card", self.printed())
        self.assertIn(f"`report id={IDENTIFIER}` on the console writes it", self.printed())
        self.assertIn("whole but for results.json, 11 files of ", self.printed())
        # Written since by `report id=`: the next run fetches it, and only it.
        board.files[f"{FOLDER}/results.json"] = b'{"format": 2}\n'
        board.asked = []
        self.assertEqual(self.fetch(board), 0)
        self.assertEqual(board.asked, [f"{FOLDER}/results.json"])
        self.assert_whole(board)

    def test_a_run_before_firmware_0_2_has_no_health_csv(self):
        board = FakeBoard(card_of(recordings(1), health=False))
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assertIn("health.csv is not on the card: the board records it from firmware 0.2 on", self.printed())
        self.assertIn("whole but for health.csv, 11 files of ", self.printed())
        self.assert_whole(board)

    def test_a_run_without_health_csv_or_results_json_names_both(self):
        board = FakeBoard(card_of(recordings(1), results=False, health=False))
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assertIn("results.json is not on the card", self.printed())
        self.assertIn("health.csv is not on the card", self.printed())
        self.assertIn("whole but for results.json and health.csv, 10 files of ", self.printed())

    def test_a_health_csv_the_card_has_and_that_fails_is_missing(self):
        board = FakeBoard(card_of(recordings(1)))
        lost = f"{FOLDER}/health.csv"
        original = board.answer

        def lose_always(link, line):
            board.lose_piece.add(lost)
            original(link, line)

        board.answer = lose_always
        self.assertEqual(self.fetch(board), 1, self.printed())
        self.assertIn("MISSING 1 file that did not come whole: health.csv", self.printed())

    def test_a_results_json_the_card_has_and_that_fails_is_missing(self):
        board = FakeBoard(card_of(recordings(1)))
        lost = f"{FOLDER}/results.json"
        original = board.answer

        def lose_always(link, line):
            board.lose_piece.add(lost)
            original(link, line)

        board.answer = lose_always
        self.assertEqual(self.fetch(board), 1, self.printed())
        self.assertIn("MISSING 1 file that did not come whole: results.json", self.printed())
        self.assertNotIn("whole, ", self.printed())

    def test_a_refusal_for_every_file_stops_at_once(self):
        for code in ("experiment_running", "no_card"):
            with self.subTest(code=code):
                board = FakeBoard(card_of(recordings(1)))
                board.refuse_with = code
                self.assertEqual(self.fetch(board), 1)
                self.assertEqual((board.attaches, len(board.asked)), (1, 1))
                self.assertIn(f"with {code}: refused by the fake board", self.printed())

    def test_a_port_lost_part_way_keeps_what_came_and_a_second_run_fetches_the_rest(self):
        board = FakeBoard(card_of(recordings(4)))
        cut = f"{FOLDER}/audio/sweep1_up_03_plane.wav"
        board.lose_port_at = cut
        self.assertEqual(self.fetch(board), 1)
        self.assertIn("audio/sweep1_up_03_plane.wav  failed: no reply from the board", self.printed())
        self.assertIn("stopped: [Errno 5] Input/output error", self.printed())
        self.assertIn("run this again for the rest", self.printed())
        # A second run, the port back: only what the record does not hold as whole is asked for.
        before = set(board.asked)
        board.asked = []
        self.assertEqual(self.fetch(board), 0, self.printed())
        self.assert_whole(board)
        self.assertIn(cut, board.asked)
        self.assertEqual(set(board.asked) & before, {cut})

    def test_a_recording_the_card_lacks_is_named_and_fails_the_fetch(self):
        files = card_of(recordings(2))
        del files[f"{FOLDER}/audio/sweep1_up_02_top.wav"]
        board = FakeBoard(files)
        self.assertEqual(self.fetch(board), 1)
        self.assertIn("MISSING 1 file the folder must hold and the card does not have: audio/sweep1_up_02_top.wav",
                      self.printed())

    def test_an_unknown_experiment_points_at_the_list(self):
        board = FakeBoard({})
        self.assertEqual(self.fetch(board), 1)
        self.assertIn(f"The card has no experiment {IDENTIFIER}: --list lists those it has.", self.printed())
        # Nothing came, so no folder is left to read as an experiment fetched.
        self.assertEqual(os.listdir(self.parent.name), [])

    def test_a_name_outside_the_recordings_folders_is_not_asked_for(self):
        files = card_of(recordings(1))
        files[f"{FOLDER}/index.csv"] += b"../../config.json,,,,,top,,,1,2\naudio/two words.wav,,,,,top,,,1,2\n"
        board = FakeBoard(files)
        self.assertEqual(self.fetch(board), 1)
        self.assertNotIn(f"{FOLDER}/../../config.json", board.asked)
        self.assertIn("index.csv names ../../config.json, which is no recording", self.printed())
        self.assertIn("index.csv names audio/two words.wav, which is no recording", self.printed())
        self.assertFalse(os.path.exists(os.path.join(self.parent.name, "config.json")))

    def test_the_list_is_a_table(self):
        board = FakeBoard({}, experiments=[
            "item experiment id=2026-12-06_1420_base01 kind=baseline state=done name=base01 propeller=- base=- "
            "dry_run=no report=yes",
            "item experiment id=2026-12-06_1510_p08a kind=propeller state=ended name=p08a propeller=p08 "
            "base=2026-12-06_1420_base01 dry_run=no report=no",
        ])
        with contextlib.redirect_stdout(self.output):
            self.assertEqual(fetch.list_experiments(board.attach), 0)
        lines = self.printed().splitlines()
        self.assertEqual(lines[0].split(), ["id", "kind", "state", "propeller", "base", "dry", "run", "report"])
        self.assertEqual(lines[2].split(), ["2026-12-06_1510_p08a", "propeller", "ended", "p08",
                                            "2026-12-06_1420_base01", "no", "no"])

    def test_an_empty_card_lists_nothing(self):
        with contextlib.redirect_stdout(self.output):
            self.assertEqual(fetch.list_experiments(FakeBoard({}).attach), 0)
        self.assertIn("The card holds no experiment.", self.printed())


class Arguments(unittest.TestCase):
    """The command line's refusals, each before pyserial or the port is looked at."""

    def refused(self, *arguments):
        with unittest.mock.patch.object(sys, "argv", ["fetch.py", "/dev/serial/by-id/x", *arguments]):
            with contextlib.redirect_stderr(io.StringIO()) as said:
                with self.assertRaises(SystemExit) as stopped:
                    fetch.main()
        self.assertEqual(stopped.exception.code, 2)
        return said.getvalue()

    def test_an_id_or_the_list_is_needed(self):
        self.assertIn("name an experiment's id, or give --list", self.refused())

    def test_the_list_takes_no_id(self):
        self.assertIn("--list fetches nothing", self.refused("--list", IDENTIFIER))

    def test_an_id_must_be_an_experiments(self):
        self.assertIn("is no experiment's id", self.refused("../x"))


class CommandLine(unittest.TestCase):
    """main() whole, through attached(): the port's claim and the Stand's open replaced, the rest
    the tool's own: the words parsed, a claim held for the run and one for each attach, each attach
    closed, the folder where the words put it, --log written and the exit status."""

    def setUp(self):
        self.saved = (console.REPLY_WAIT_SECONDS, fetch.BUSY_PAUSE_SECONDS)
        console.REPLY_WAIT_SECONDS = 0.4
        fetch.BUSY_PAUSE_SECONDS = 0.01
        self.parent = tempfile.TemporaryDirectory()
        self.addCleanup(self.parent.cleanup)

    def tearDown(self):
        console.REPLY_WAIT_SECONDS, fetch.BUSY_PAUSE_SECONDS = self.saved

    def test_a_fetch_from_the_command_line(self):
        board = FakeBoard(card_of(recordings(1)))
        claims = []
        closed = []
        stands = []

        class Holder:
            def __init__(self, port):
                claims.append(port)

            def close(self):
                closed.append(True)

            def __enter__(self):
                return self

            def __exit__(self, *details):
                self.close()

        # A module made at run time, `type(sys)` being the module type: put in sys.modules below,
        # it is what main()'s and attached()'s `import portlock` find, garden's check left out.
        fake_portlock = type(sys)("portlock")
        fake_portlock.claim = Holder

        # In place of Stand.open, a classmethod that opens the port: a staticmethod, so that
        # `Stand.open(port, log_path)` calls it with those two alone.
        def open_stand(port, log_path):
            board.attaches += 1
            board.restarted()
            link = ScriptedLink(board.answer)
            link.feed(BOOT)
            stand = fetch.Stand(link, log_path)
            stands.append(stand)
            return stand

        log = os.path.join(self.parent.name, "fetch.log")
        words = ["fetch.py", "/dev/serial/by-id/x", "--log", log, IDENTIFIER, self.parent.name]
        # console.serial: any object, so that main() does not refuse for want of pyserial.
        with unittest.mock.patch.dict(sys.modules, {"portlock": fake_portlock}), \
                unittest.mock.patch.object(console, "serial", object()), \
                unittest.mock.patch.object(fetch.Stand, "open", staticmethod(open_stand)), \
                unittest.mock.patch.object(sys, "argv", words), \
                contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaises(SystemExit) as stopped:
                fetch.main()
        self.assertEqual(stopped.exception.code, 0)
        self.assertTrue(os.path.isfile(os.path.join(self.parent.name, IDENTIFIER, "vibration", "sweep1_up_01.wav")))
        # One claim for the run and one for each attach, every one let go.
        self.assertEqual(len(claims), 1 + board.attaches)
        self.assertEqual(len(closed), len(claims))
        # Each attach closed: its `stop` and `disarm` sent.
        for stand in stands:
            self.assertEqual([line for line in stand.link.written if line != "heartbeat"][-2:], ["stop", "disarm"])
        with open(log, encoding="utf-8") as file:
            self.assertIn("ok file get path=", file.read())


class Defaults(unittest.TestCase):
    """The waits the bench depends on, as shipped: every other test shortens them."""

    def test_busy_is_waited_out_well_past_the_boot(self):
        # The card mounts about 5.6 s after a restart and the boot's zero of the load cell ends at
        # about 11 s (fetch.py's docstring): a wait shorter than that would stop every attach.
        self.assertGreaterEqual(fetch.BUSY_WAIT_SECONDS, 20)
        self.assertLess(fetch.BUSY_PAUSE_SECONDS, fetch.BUSY_WAIT_SECONDS / 10)


class Names(unittest.TestCase):
    def test_an_experiment_id(self):
        for good in ("2026-12-21_1809_base05", "2026-12-14_2253_dry_room_dry", "2026-12-21_1901_std3f100"):
            self.assertTrue(fetch.EXPERIMENT_ID.fullmatch(good), good)
        for bad in ("base05", "2026-12-21_1809_", "2026-12-21_1809_a b", "2026-12-21_1809_../x"):
            self.assertFalse(fetch.EXPERIMENT_ID.fullmatch(bad), bad)

    def test_a_refusal_is_read_with_its_text(self):
        heard = ["[file get x failed: the board answered it with an error, after 0 pieces; nothing saved]",
                 "error file code=busy text=the card is still mounting"]
        self.assertEqual(fetch.refusal(heard, "file"), ("busy", "the card is still mounting"))
        self.assertEqual(fetch.refusal(heard, "experiment"), (None, None))

    def test_a_failure_is_said_by_the_board_first_then_by_the_receipt(self):
        refused = ["[file get x failed: the board answered it with an error, after 0 pieces; nothing saved]",
                   "error file code=refused text=x: read failed after 0 bytes"]
        self.assertEqual(fetch.failure_words(refused), "error file code=refused text=x: read failed after 0 bytes")
        restarted = [BOOT, "[file get x failed: the board restarted, after 2 pieces; nothing saved]",
                     "[the board restarted before file was answered]"]
        self.assertEqual(fetch.failure_words(restarted), "the board restarted, after 2 pieces; nothing saved")
        self.assertEqual(fetch.failure_words(["[no reply to experiment in 10 s]"]), "no reply to experiment in 10 s")
        self.assertEqual(fetch.failure_words([]), "no answer")


if __name__ == "__main__":
    unittest.main()
