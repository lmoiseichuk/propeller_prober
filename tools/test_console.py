#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The USB console tool's tests: tools/console.py's line handling, without a port.

    python3 -B -m unittest tools/test_console.py               # from the repository's root

A `file get` is made here from bytes, as the board sends it (protocol.md: `file_data` lines of
3,072 bytes each, then `file_end` with the size and the CRC-32), and then damaged the ways the
USB console has damaged it: a line cut part-way and run into by the next line's text, as a
restart's first words ran into one on the bench; a line cut part-way and ended, its base64 short
by a number of characters that does or does not still decode; a piece never sent; a piece sent
twice; a byte changed. Each must be counted, named and judged bad, the file never saved, and the
reader must go on reading: the next command still gets its reply. Then the waits: how long each
command waits for its reply, a `file get` that outlasts that wait while its pieces keep coming, a
`record` that waits on for its `saved` line, and a restart that ends a wait at once; a file that
came whole and could not be saved, and a fault of the tool's own on one line, which the reader
outlives. The console runs on a scripted port, whose answers the tests write; pyserial is not
needed.
"""
import base64
import contextlib
import io
import os
import queue
import sys
import tempfile
import threading
import time
import unittest
import zlib

TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import console  # noqa: E402  (this directory's, found once the path is set)

# The first line of the task watchdog's report, as it ran into a piece's line on the bench.
WATCHDOG_WORDS = ("E (18871) task_wdt: Task watchdog got triggered. The following tasks/users did "
                  "not reset the watchdog in time:")


def file_bytes(size):
    """A file's bytes, different at every place, so that a piece out of place changes the CRC."""
    return bytes((index * 7 + index // 251) % 256 for index in range(size))


def file_lines(data):
    """The board's lines for a `file get` of these bytes: its pieces, then its `file_end`."""
    lines = []
    for index, start in enumerate(range(0, len(data), console.PIECE_BYTES)):
        piece = data[start:start + console.PIECE_BYTES]
        lines.append(f"file_data index={index} data={base64.b64encode(piece).decode('ascii')}")
    lines.append(f"file_end bytes={len(data)} crc32={zlib.crc32(data) & 0xFFFFFFFF:08x}")
    return lines


def receive(lines, path="manual/33_top.wav"):
    """A receipt fed these lines, as the reader routes them. Answers it and every note it made."""
    receipt = console.FileReceiver()
    receipt.begin(path)
    notes = []
    for line in lines:
        words = line.split()
        if words[0] == "file_data":
            notes += receipt.data_line(words)
        else:
            notes += receipt.end_line(words)
    return receipt, notes


class PieceNames(unittest.TestCase):
    def test_runs_are_joined(self):
        self.assertEqual(console.piece_ranges([7, 3, 5, 6]), "3, 5-7")
        self.assertEqual(console.piece_ranges([12]), "12")
        self.assertEqual(console.piece_ranges([]), "")


class ReplyWaits(unittest.TestCase):
    def test_a_plain_command_waits_the_usual_time(self):
        self.assertEqual(console.reply_wait("hello"), console.REPLY_WAIT_SECONDS)
        self.assertEqual(console.reply_wait("file get path=manual/1_top.wav"), console.REPLY_WAIT_SECONDS)

    def test_a_window_adds_its_duration(self):
        # The bench's `average duration_ms=10000` waited 10 s and was answered just after.
        for command in ("average", "zero"):
            self.assertEqual(console.reply_wait(f"{command} duration_ms=10000"), console.REPLY_WAIT_SECONDS + 10.0)
        self.assertEqual(console.reply_wait("record id=33 duration_ms=30000"), console.REPLY_WAIT_SECONDS + 30.0)

    def test_a_wifi_scan_adds_its_duration_or_eleven_seconds(self):
        self.assertEqual(console.reply_wait("wifi scan"), console.REPLY_WAIT_SECONDS + 11.0)
        self.assertEqual(console.reply_wait("wifi scan from=1 to=6 duration_s=30"), console.REPLY_WAIT_SECONDS + 30.0)

    def test_a_bad_duration_adds_nothing(self):
        self.assertEqual(console.reply_wait("average duration_ms=ten"), console.REPLY_WAIT_SECONDS)


class Receipts(unittest.TestCase):
    """The FileReceiver alone, on a 10 s WAV's size: 1,440,512 bytes, 469 pieces, the last of 2,816."""

    SIZE = 1_440_512

    def setUp(self):
        self.data = file_bytes(self.SIZE)
        self.lines = file_lines(self.data)

    def assert_bad(self, receipt, *words):
        good, verdict = receipt.verdict
        self.assertFalse(good, verdict)
        self.assertIsNone(receipt.data)
        self.assertIn("nothing saved", verdict)
        for word in words:
            self.assertIn(word, verdict)

    def test_a_whole_file_is_good(self):
        receipt, notes = receive(self.lines)
        self.assertEqual(len(self.lines), 470)
        self.assertEqual(receipt.verdict[0], True)
        self.assertEqual(receipt.data, self.data)
        self.assertEqual(notes, [f"[{self.lines[-1]}: good]"])

    def test_an_empty_file_is_good(self):
        receipt, _ = receive(file_lines(b""))
        self.assertEqual(receipt.verdict[0], True)
        self.assertEqual(receipt.data, b"")

    def test_a_line_cut_and_run_into_by_another_names_its_piece(self):
        # The bench's line: 2,188 characters of piece 213's data, then a restart's first words.
        cut = self.lines[213][:len("file_data index=213 data=") + 2188] + WATCHDOG_WORDS
        receipt, notes = receive(self.lines[:213] + [cut])
        self.assertEqual(receipt.unreadable, 1)
        self.assertIn("piece 213's line is cut after 2189 data characters", notes[0])
        self.assertIn("(18871) task_wdt: Task watchdog", notes[0])
        self.assertEqual(receipt.interrupted("the board restarted"),
                         ["[file get manual/33_top.wav failed: the board restarted, after 213 pieces; nothing saved]"])
        self.assert_bad(receipt)

    def test_a_line_cut_short_names_its_piece_and_the_pieces_missing(self):
        # Ended where it was cut: "Incorrect padding" stopped the reader on the bench.
        lines = list(self.lines)
        lines[100] = lines[100][:len("file_data index=100 data=") + 2190]
        receipt, notes = receive(lines)
        self.assertEqual(receipt.unreadable, 1)
        self.assertIn("piece 100's line is not whole: 2190 data characters, where a full piece has 4096", notes[0])
        self.assert_bad(receipt, "1 line unreadable", "1 piece 100 missing of 469")

    def test_a_line_cut_where_it_still_decodes_is_caught_by_its_size(self):
        lines = list(self.lines)
        lines[5] = lines[5][:len("file_data index=5 data=") + 2188]
        receipt, notes = receive(lines)
        # Read as a piece, quietly: its verdict alone says what is wrong.
        self.assertEqual(len(notes), 1)
        self.assert_bad(receipt, "piece 5 holds 1641 bytes, not 3072", "crc32")

    def test_a_piece_never_sent_is_named(self):
        receipt, notes = receive(self.lines[:7] + self.lines[10:])
        self.assertEqual(notes[0], "[file get manual/33_top.wav: 3 pieces 7-9 never came: piece 10 came after piece 6]")
        self.assert_bad(receipt, "3 pieces 7-9 missing of 469")

    def test_the_last_piece_missing_is_named_at_the_end(self):
        receipt, notes = receive(self.lines[:-2] + self.lines[-1:])
        self.assertEqual(len(notes), 1)
        self.assert_bad(receipt, "1 piece 468 missing of 469")

    def test_a_piece_past_the_end_is_named(self):
        # Every piece whole and the CRC good: only the count the size makes can tell.
        extra = f"file_data index=469 data={base64.b64encode(b'x' * 10).decode('ascii')}"
        receipt, _ = receive(self.lines[:-1] + [extra] + self.lines[-1:])
        self.assert_bad(receipt, "1 piece 469 past the file's end")

    def test_a_piece_sent_again_is_counted(self):
        receipt, _ = receive(self.lines[:4] + [self.lines[3]] + self.lines[4:])
        self.assert_bad(receipt, "1 piece sent again")

    def test_a_changed_byte_is_caught_by_the_crc(self):
        changed = bytearray(self.data)
        changed[1_000_000] ^= 0x01
        lines = file_lines(bytes(changed))[:-1] + self.lines[-1:]
        receipt, notes = receive(lines)
        self.assertEqual(notes[:-1], [])
        self.assert_bad(receipt, "where the board's is")

    def test_an_unreadable_end_fails_the_file(self):
        receipt, _ = receive(self.lines[:-1] + ["file_end bytes=14"])
        self.assert_bad(receipt, "its file_end line could not be read")

    def test_a_line_without_its_number_is_counted(self):
        receipt, notes = receive(["file_data data=AAAA", "file_data index=x data=AAAA"] + self.lines)
        self.assertEqual(receipt.unreadable, 2)
        self.assertIn("without its piece number, before any piece", notes[0])
        self.assert_bad(receipt, "2 lines unreadable")

    def test_only_the_first_problems_are_shown_and_all_are_counted(self):
        lines = [line[:-3] for line in self.lines[:40]] + self.lines[40:]
        receipt, notes = receive(lines)
        self.assertEqual(len(notes), console.PROBLEMS_SHOWN + 2)
        self.assertIn("more problems", notes[console.PROBLEMS_SHOWN])
        self.assert_bad(receipt, "40 lines unreadable", "40 pieces 0-39 missing of 469")


class ScriptedLink:
    """A port that answers: each line written is handed to `answer`, and the lines it feeds come
    back through read(), as the board's would."""

    def __init__(self, answer=None):
        self.incoming = queue.Queue()
        self.written = []
        self.answer = answer

    def feed(self, *lines):
        for line in lines:
            self.incoming.put((line + "\r\n").encode("ascii"))

    def feed_later(self, seconds, *lines):
        threading.Timer(seconds, self.feed, lines).start()

    def read(self, size):
        try:
            return self.incoming.get(timeout=0.02)
        except queue.Empty:
            return b""

    def write(self, data):
        line = data.decode("ascii").rstrip("\n")
        self.written.append(line)
        if self.answer is not None and line != "heartbeat":
            self.answer(self, line)

    def close(self):
        pass


class ConsoleWaits(unittest.TestCase):
    """The Console on a scripted port: its reader, its replies and its waits. The usual wait is
    shortened to 0.4 s, so that a wait that ends too soon or too late shows in under a second."""

    def setUp(self):
        self.usual = console.REPLY_WAIT_SECONDS
        console.REPLY_WAIT_SECONDS = 0.4
        self.output = io.StringIO()
        self.consoles = []

    def tearDown(self):
        for each in self.consoles:
            each.running = False
        time.sleep(0.05)
        console.REPLY_WAIT_SECONDS = self.usual

    def console_on(self, answer, into=None):
        each = console.Console(ScriptedLink(answer), None, into=into)
        self.consoles.append(each)
        return each

    def run_command(self, each, line):
        with contextlib.redirect_stdout(self.output):
            answered = each.command(line)
            time.sleep(0.05)
        return answered

    def test_the_reader_survives_a_cut_piece_and_the_next_command_is_answered(self):
        data = file_bytes(3 * console.PIECE_BYTES + 100)
        lines = file_lines(data)
        cut = lines[1][:len("file_data index=1 data=") + 2189]

        def answer(link, line):
            if line.startswith("file get"):
                link.feed(lines[0], cut, *lines[2:], "ok file get path=manual/x.wav bytes=9316 crc32=0")
            if line == "status":
                link.feed("status state=idle", "ok status")

        each = self.console_on(answer)
        self.assertFalse(self.run_command(each, "file get path=manual/x.wav"))
        self.assertTrue(self.run_command(each, "status"))
        printed = self.output.getvalue()
        self.assertIn("piece 1's line is not whole: 2189 data characters", printed)
        self.assertIn("file get manual/x.wav failed: file_end bytes=9316", printed)
        self.assertIn("1 piece 1 missing of 4", printed)
        self.assertIn("ok status", printed)
        self.assertNotIn("could not be handled", printed)

    def test_a_good_get_is_saved_and_answered(self):
        data = file_bytes(2 * console.PIECE_BYTES + 5)
        lines = file_lines(data)

        def answer(link, line):
            link.feed(*lines, "ok file get path=manual/31_top.wav")

        with tempfile.TemporaryDirectory() as folder:
            each = self.console_on(answer, into=folder)
            self.assertTrue(self.run_command(each, "file get path=manual/31_top.wav"))
            with open(os.path.join(folder, "31_top.wav"), "rb") as saved:
                self.assertEqual(saved.read(), data)

    def test_a_bad_get_saves_nothing(self):
        lines = file_lines(file_bytes(2 * console.PIECE_BYTES))

        def answer(link, line):
            link.feed(lines[1], lines[2], "ok file get path=manual/31_top.wav")

        with tempfile.TemporaryDirectory() as folder:
            each = self.console_on(answer, into=folder)
            self.assertFalse(self.run_command(each, "file get path=manual/31_top.wav"))
            self.assertEqual(os.listdir(folder), [])

    def test_a_get_waits_while_its_pieces_keep_coming(self):
        # Pieces every 0.1 s for 1.2 s, three times the shortened wait, then the end and the reply.
        data = file_bytes(12 * console.PIECE_BYTES)
        lines = file_lines(data)

        def answer(link, line):
            for number, piece in enumerate(lines[:-1]):
                link.feed_later(0.1 * number, piece)
            link.feed_later(1.25, lines[-1], "ok file get path=manual/x.wav")

        each = self.console_on(answer)
        self.assertTrue(self.run_command(each, "file get path=manual/x.wav"))

    def test_an_average_waits_its_duration(self):
        def answer(link, line):
            link.feed_later(0.7, "average start_us=1 end_us=2 samples=5 mean=1.0 deviation=0.1", "ok average")

        each = self.console_on(answer)
        # The shortened wait, 0.4 s, and 0.5 s more for the window: answered at 0.7 s.
        self.assertTrue(self.run_command(each, "average duration_ms=500"))

    def test_a_record_waits_for_its_saved_line(self):
        def answer(link, line):
            link.feed("ok record id=33")
            link.feed_later(0.6, "recorded id=33 start_us=1 end_us=2 frames=3 dropped=0")
            link.feed_later(0.7, "saved id=33 files=4 bytes=4465824")

        each = self.console_on(answer)
        started = time.monotonic()
        self.assertTrue(self.run_command(each, "record id=33 duration_ms=500"))
        self.assertGreater(time.monotonic() - started, 0.65)

    def test_a_restart_ends_the_wait_at_once(self):
        def answer(link, line):
            link.feed_later(0.1, "boot protocol=1 firmware=0.1.test reset_reason=TASK_WDT")

        each = self.console_on(answer)
        started = time.monotonic()
        self.assertFalse(self.run_command(each, "average duration_ms=5000"))
        self.assertLess(time.monotonic() - started, 1.0)
        self.assertIn("[the board restarted before average was answered]", self.output.getvalue())

    def test_a_restart_during_a_get_fails_it(self):
        lines = file_lines(file_bytes(4 * console.PIECE_BYTES))
        cut = lines[2][:len("file_data index=2 data=") + 1000] + WATCHDOG_WORDS

        def answer(link, line):
            link.feed(lines[0], lines[1], cut, "boot protocol=1 firmware=0.1.test reset_reason=TASK_WDT")

        each = self.console_on(answer)
        self.assertFalse(self.run_command(each, "file get path=manual/33_top.wav"))
        printed = self.output.getvalue()
        self.assertIn("piece 2's line is cut after 1001 data characters", printed)
        self.assertIn("failed: the board restarted, after 2 pieces; nothing saved", printed)

    def test_a_refused_get_ends_its_receipt(self):
        def answer(link, line):
            link.feed("error file code=stalled text=manual/x.wav: the USB console took nothing for 500 ms")

        each = self.console_on(answer)
        self.assertFalse(self.run_command(each, "file get path=manual/x.wav"))
        self.assertIn("failed: the board answered it with an error, after 0 pieces", self.output.getvalue())

    def test_a_get_whose_pieces_stop_with_no_answer_fails_in_words(self):
        # A stalled host's lot: a piece cut, and the board's `error file code=stalled` lost while
        # the host read nothing.
        lines = file_lines(file_bytes(4 * console.PIECE_BYTES))
        cut = lines[2][:len("file_data index=2 data=") + 1001]

        def answer(link, line):
            if line.startswith("file get"):
                link.feed(lines[0], lines[1], cut)
            if line == "status":
                link.feed("ok status")

        each = self.console_on(answer)
        self.assertFalse(self.run_command(each, "file get path=manual/33_top.wav"))
        self.assertTrue(self.run_command(each, "status"))
        printed = self.output.getvalue()
        self.assertIn("[no reply to file in 0 s]", printed)
        self.assertIn("[file get manual/33_top.wav failed: no reply from the board, after 2 pieces; nothing saved]",
                      printed)

    def test_a_save_that_fails_fails_the_get(self):
        # --into names a file, not a folder: the file came whole, and cannot be saved there.
        lines = file_lines(file_bytes(100))

        def answer(link, line):
            if line.startswith("file get"):
                link.feed(*lines, "ok file get path=manual/x.wav")
            if line == "status":
                link.feed("ok status")

        with tempfile.NamedTemporaryFile() as not_a_folder:
            each = self.console_on(answer, into=not_a_folder.name)
            self.assertFalse(self.run_command(each, "file get path=manual/x.wav"))
            self.assertTrue(self.run_command(each, "status"))
        self.assertIn("came whole and could not be saved", self.output.getvalue())

    def test_whatever_one_line_raises_the_reader_reads_on(self):
        def answer(link, line):
            link.feed("file_data index=0 data=AAAA", "ok status")

        each = self.console_on(answer)

        def broken(words):
            raise ZeroDivisionError("a fault of the tool's own")

        each.receipt.data_line = broken
        self.assertTrue(self.run_command(each, "status"))
        self.assertIn("[a line could not be handled (ZeroDivisionError: a fault of the tool's own); reading on]",
                      self.output.getvalue())

    def test_an_endless_line_is_dropped_and_reading_goes_on(self):
        def answer(link, line):
            link.incoming.put(b"x" * (console.LONGEST_LINE_BYTES + 1))
            link.feed("", "ok hello protocol=1")

        each = self.console_on(answer)
        self.assertTrue(self.run_command(each, "hello"))
        self.assertIn("without a line end", self.output.getvalue())


if __name__ == "__main__":
    unittest.main()
