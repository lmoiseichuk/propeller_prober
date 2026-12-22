#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The stand's USB console: the Python tool's first part.

    tools/console.py <port>                          # type commands; Ctrl-C stops the motor and leaves
    tools/console.py <port> --seconds 20 probe "show status=on"   # each command, then 20 s of lines
    tools/console.py <port> --log run.log ...        # every line also into a file, host-stamped
    tools/console.py <port> --seconds 6 --mute-heartbeat-after 3 arm   # bring-up: the heartbeat stop
    tools/console.py <port> "sleep 6" probe          # `sleep <s>` is the tool's own: it waits, sends nothing
    tools/console.py <port> --into recordings "sleep 6" "file get path=manual/2_bottom.wav"   # a file from the card

It speaks doc/protocol.md's console: on connecting it sends `hello` and
`time`, then `heartbeat` every 250 ms for as long as it runs, so that the
board's liveness rule (heartbeat_usb_ms) stops the motor when this tool is
gone. Each line from the board is printed with the host's time, and so is
each of the tool's own notes, in square brackets; --log keeps both.

In the scripted form each command waits for its reply, `ok <command>` or
`error <command>`, before the next goes: 10 s, and longer for a command that
asks the board to take longer (reply_wait): an `average`, a `zero` or a
`record` its `duration_ms` more, a `wifi scan` its `duration_s` more (11 s
when it names none). A `record` then waits on, within the same time, for its
`saved` line, as the board answers anything that needs the card `busy` until
the files are closed. A `file get` waits for as long as its pieces keep
coming, and fails, naming what came, when they stop with no answer. A
restart of the board ends the wait at once: the command was lost
with it. At the end, and at Ctrl-C, the tool sends `stop` and `disarm`, so
the motor never outlives it.

**`file get` is checked piece by piece** (FileReceiver): each `file_data`
line must hold exactly its index and its data, each index the one after the
last, each piece 3,072 bytes but the last; then `file_end`'s size and CRC-32
judge the whole. A line that cannot be read is counted and described, and
never stops the reading; the pieces that never came are named. The file is
saved only when every check passed, and only then does its `file get` count
as answered; otherwise the tool says why, in plain words, and goes on.

**Only a board of propeller_prober's, and one tool per board**: portlock.py
asks garden whether the board behind the port is on this repository's
devices.list, then takes the board's lock, before the port is opened.
**Opening the port restarts the board** (the P4's USB Serial/JTAG follows DTR
and RTS): settings not yet saved are lost, so attach between experiments.

The line handling needs no port: tools/test_console.py runs it on lines it
makes, with or without pyserial installed.
"""
import argparse
import base64
import binascii
import datetime
import os
import queue
import sys
import threading
import time
import zlib

# **pyserial only where a port is opened**: the line handling below, and its tests, run without
# it, and main() says what is missing. An `import` inside `try` binds the name when the library
# is there; the `except` binds None when it is not.
try:
    import serial
except ImportError:
    serial = None

HEARTBEAT_SECONDS = 0.25
BOOT_WAIT_SECONDS = 3.0
# How long any command's reply may take; a command that asks the board to take longer waits that
# much more (reply_wait).
REPLY_WAIT_SECONDS = 10.0
# protocol.md, `wifi scan`: 11 s in all when the command names no duration_s.
WIFI_SCAN_DEFAULT_SECONDS = 11.0
# protocol.md, `file get`: each `file_data` line carries 3,072 bytes of the file, 4,096 characters
# of base64; the last line the rest.
PIECE_BYTES = 3072
PIECE_CHARACTERS = PIECE_BYTES // 3 * 4
# A board's line is at most 4,200 bytes (protocol.md, the Lines row): this many without a line end
# is no line of the board's, and is dropped rather than kept growing.
LONGEST_LINE_BYTES = 16384
# Problems a `file get` prints as it finds them; its verdict counts them all.
PROBLEMS_SHOWN = 10
# How much of the text that ran into a cut line is shown, in characters.
TAIL_SHOWN = 120


def stamp():
    return datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3]


def fields_of(words):
    """The `key=value` words of a line, as a dict; words without `=` are left out."""
    fields = {}
    for word in words:
        if "=" not in word:
            continue
        key, value = word.split("=", 1)
        fields[key] = value
    return fields


def reply_wait(line):
    """**How long a scripted command waits for its reply**, in seconds.

    REPLY_WAIT_SECONDS for any command, plus the time the command itself asks the board to
    spend: an `average` or a `zero` answers only after its `duration_ms`, a `record` saves only
    after it, and a `wifi scan` answers after its `duration_s`, 11 s when it names none. A
    `file get` waits on beyond this for as long as its pieces keep coming (Console.command)."""
    words = line.split()
    if not words:
        return REPLY_WAIT_SECONDS
    fields = fields_of(words[1:])
    asked = 0.0
    if words[0] in ("average", "zero", "record") and "duration_ms" in fields:
        try:
            asked = int(fields["duration_ms"]) / 1000.0
        except ValueError:
            # Not a number: the board answers `bad_argument` at once.
            asked = 0.0
    if words[0] == "wifi" and len(words) > 1 and words[1] == "scan":
        asked = WIFI_SCAN_DEFAULT_SECONDS
        if "duration_s" in fields:
            try:
                asked = float(fields["duration_s"])
            except ValueError:
                asked = WIFI_SCAN_DEFAULT_SECONDS
    return REPLY_WAIT_SECONDS + max(asked, 0.0)


def piece_ranges(indices):
    """Piece numbers in plain words, runs joined: [3, 5, 6, 7] reads `3, 5-7`."""
    runs = []
    for number in sorted(set(indices)):
        if runs and number == runs[-1][1] + 1:
            runs[-1][1] = number
            continue
        runs.append([number, number])
    words = []
    for first, last in runs:
        if first == last:
            words.append(f"{first}")
        else:
            words.append(f"{first}-{last}")
    return ", ".join(words)


def counted(count, singular, many):
    """`1 piece`, `3 pieces`."""
    if count == 1:
        return f"1 {singular}"
    return f"{count} {many}"


class FileReceiver:
    """**One `file get`'s pieces**, checked as they come and judged at its `file_end`.

    A receipt begins when this tool sends `file get` (begin), or at a piece that comes with none
    open: one typed by hand, or one left from an earlier get. Each `file_data` line is checked
    whole: its words exactly `file_data`, `index=<n>` and `data=<base64>`, the base64 strict, and
    the index the one after the last piece kept. A line that fails is counted unreadable, with
    why; an index past the next names the pieces it skipped; one already kept is counted and
    dropped. Then `file_end`, the board's size and CRC-32, judges the whole: how many pieces the
    size makes, which of them never came, each one's size (3,072 bytes but the last), and the
    CRC-32 of what came. The receipt is good only when nothing at all went wrong; the board's CRC
    is still the last judge, so a damaged piece that happened to read as base64 is caught there.

    Each method answers the notes to print, in plain words; the caller prints them."""

    def __init__(self):
        self.reset(None)
        # Closed until a `file get` or a piece opens it.
        self.open = False

    def reset(self, path):
        self.path = path
        self.open = True
        self.pieces = {}
        self.next_index = 0
        self.unreadable = 0
        self.repeated = 0
        self.problems = []
        # (good, words) once the receipt has ended; None while it is open.
        self.verdict = None
        # What a good receipt held, for the caller to save.
        self.data = None

    def begin(self, path):
        """A `file get` was sent: a new receipt, for this path."""
        self.reset(path)

    def name(self):
        if self.path is None:
            return "(a file this tool did not ask for)"
        return self.path

    def last_kept(self):
        """The last piece kept, in words, for where a problem fell."""
        if not self.pieces:
            return "before any piece"
        return f"after piece {max(self.pieces)}"

    def problem(self, words):
        """One problem found: kept for the verdict, and shown while few have been."""
        self.problems.append(words)
        if len(self.problems) <= PROBLEMS_SHOWN:
            return [f"[file get {self.name()}: {words}]"]
        if len(self.problems) == PROBLEMS_SHOWN + 1:
            return [f"[file get {self.name()}: more problems, counted and not shown]"]
        return []

    def unreadable_line(self, words):
        self.unreadable += 1
        return self.problem(words)

    def data_line(self, words):
        """A `file_data` line, split into its words. Answers the notes to print."""
        if not self.open:
            self.begin(None)
        # The line's own words, by place: `fields_of` would take the last of a key, which, where a
        # second line ran into this one, is that line's.
        if len(words) < 2 or not words[1].startswith("index="):
            return self.unreadable_line(f"a file_data line without its piece number, {self.last_kept()}")
        try:
            index = int(words[1][len("index="):])
        except ValueError:
            index = -1
        if index < 0:
            return self.unreadable_line(f"a file_data line whose piece number is {words[1]}, {self.last_kept()}")
        if len(words) < 3 or not words[2].startswith("data="):
            return self.unreadable_line(f"piece {index}'s line has no data")
        data_text = words[2][len("data="):]
        # A line the board wrote whole has three words. More means another line's text ran into
        # this one where its end should have been: the line was cut, and the cut is the problem.
        if len(words) > 3:
            tail = " ".join(words[3:])
            if len(tail) > TAIL_SHOWN:
                tail = tail[:TAIL_SHOWN] + "..."
            return self.unreadable_line(
                f"piece {index}'s line is cut after {len(data_text)} data characters and goes on "
                f"with another line's text: \"{tail}\"")
        try:
            # validate=True: a character outside base64's alphabet is an error, not skipped.
            piece = base64.b64decode(data_text, validate=True)
        except (binascii.Error, ValueError) as error:
            return self.unreadable_line(
                f"piece {index}'s line is not whole: {len(data_text)} data characters, where a full "
                f"piece has {PIECE_CHARACTERS} ({error})")
        if index in self.pieces:
            self.repeated += 1
            return self.problem(f"piece {index} came again; the first kept")
        notes = []
        if index > self.next_index:
            skipped = list(range(self.next_index, index))
            notes += self.problem(
                f"{counted(len(skipped), 'piece', 'pieces')} {piece_ranges(skipped)} never came: "
                f"piece {index} came {self.last_kept()}")
        self.pieces[index] = piece
        self.next_index = max(self.next_index, index + 1)
        return notes

    def end_line(self, words):
        """The `file_end` line: the receipt judged. Answers the notes to print."""
        if not self.open:
            self.begin(None)
        fields = fields_of(words[1:])
        try:
            expected_bytes = int(fields["bytes"])
            expected_crc = int(fields["crc32"], 16)
        except (KeyError, ValueError):
            return self.end(False, f"its file_end line could not be read, \"{' '.join(words)[:TAIL_SHOWN]}\"; nothing saved")
        # The pieces the size makes: its bytes in 3,072s, the last one partly filled.
        count = (expected_bytes + PIECE_BYTES - 1) // PIECE_BYTES if expected_bytes > 0 else 0
        missing = [index for index in range(count) if index not in self.pieces]
        beyond = [index for index in self.pieces if index >= count]
        wrong_size = []
        for index in range(count):
            if index not in self.pieces:
                continue
            size = PIECE_BYTES if index < count - 1 else expected_bytes - PIECE_BYTES * (count - 1)
            if len(self.pieces[index]) != size:
                wrong_size.append(f"piece {index} holds {len(self.pieces[index])} bytes, not {size}")
        data = b"".join(self.pieces[index] for index in sorted(self.pieces) if index < count)
        crc = zlib.crc32(data) & 0xFFFFFFFF
        heading = f"file_end bytes={expected_bytes} crc32={expected_crc:08x}"
        faults = []
        if self.unreadable:
            faults.append(f"{counted(self.unreadable, 'line', 'lines')} unreadable")
        if missing:
            faults.append(f"{counted(len(missing), 'piece', 'pieces')} {piece_ranges(missing)} missing of {count}")
        if beyond:
            faults.append(f"{counted(len(beyond), 'piece', 'pieces')} {piece_ranges(beyond)} past the file's end")
        if self.repeated:
            faults.append(f"{counted(self.repeated, 'piece', 'pieces')} sent again")
        faults.extend(wrong_size)
        if len(data) != expected_bytes:
            faults.append(f"{len(data)} of its {expected_bytes} bytes came")
        if crc != expected_crc:
            faults.append(f"crc32 {crc:08x} where the board's is {expected_crc:08x}")
        if faults:
            return self.end(False, f"{heading}: BAD -- {'; '.join(faults)}; nothing saved")
        self.data = data
        return self.end(True, f"{heading}: good")

    def interrupted(self, why):
        """The receipt ended without its `file_end`: the board restarted, or answered the get with
        an error on the way. Answers the notes to print; none when no receipt was open."""
        if not self.open:
            return []
        return self.end(False, f"{why}, after {counted(len(self.pieces), 'piece', 'pieces')}; nothing saved")

    def end(self, good, words):
        self.open = False
        self.verdict = (good, words)
        if good:
            return [f"[{words}]"]
        return [f"[file get {self.name()} failed: {words}]"]


class Console:
    """The port, a reader thread that prints and routes replies, and the heartbeat."""

    def __init__(self, link, log_path, mute_after=None, into=None):
        # The link is the board's port (Console.open), or anything with its read(), write() and
        # close(): tools/test_console.py hands it a scripted one.
        self.link = link
        self.log = open(log_path, "a", encoding="utf-8") if log_path else None
        self.replies = queue.Queue()
        self.booted = threading.Event()
        self.running = True
        # For bring-up's heartbeat check: heartbeats stop this many seconds in,
        # while the lines go on being read, so the board's stop shows.
        self.mute_at = time.monotonic() + mute_after if mute_after is not None else None
        self.write_lock = threading.Lock()
        self.print_lock = threading.Lock()
        # `file get`: where received files go, and the receipt of the one under way, which the
        # reader and the sender both reach, under its lock.
        self.into = into
        self.receipt = FileReceiver()
        self.receipt_lock = threading.Lock()
        # When the last piece of a file arrived: a `file get` answers only after its last piece,
        # about a minute for a 4 MB file at the console's 70 KB/s, so its wait runs from that.
        self.last_piece_at = 0.0
        threading.Thread(target=self.read_lines, daemon=True).start()

    @classmethod
    def open(cls, port, log_path, mute_after=None, into=None):
        """The board's port opened, and the console on it."""
        link = serial.Serial()
        link.port = port
        link.baudrate = 115200
        link.timeout = 0.1
        # Both lines released before opening: whatever the open does, the board
        # is not held in its download mode afterwards.
        link.dtr = False
        link.rts = False
        link.open()
        return cls(link, log_path, mute_after, into)

    def port_errors(self):
        """The errors that mean the port itself is gone: pyserial's, and the system's. A tuple,
        which an `except` takes as any of them."""
        if serial is None:
            return (OSError,)
        return (serial.SerialException, OSError)

    def say(self, words):
        """A line, the board's or one of this tool's notes: host-stamped, printed and logged."""
        with self.print_lock:
            print(f"{stamp()} {words}", flush=True)
            if self.log:
                self.log.write(f"{stamp()} {words}\n")
                self.log.flush()

    def read_lines(self):
        pending = b""
        while self.running:
            try:
                pending += self.link.read(4096)
            except self.port_errors() as error:
                self.say(f"[port lost: {error}]")
                self.running = False
                return
            while b"\n" in pending:
                raw, pending = pending.split(b"\n", 1)
                self.take(raw)
            if len(pending) > LONGEST_LINE_BYTES:
                self.say(f"[{len(pending)} bytes without a line end: no line of the board's, dropped]")
                pending = b""

    def take(self, raw):
        """One line from the board, its end taken off. **Never raises**: whatever one line holds,
        the reader goes on to the next, as every reply after it depends on that."""
        try:
            self.route(raw.decode("utf-8", "replace").rstrip("\r"))
        except Exception as error:  # noqa: BLE001 -- the reader must outlive any one line
            self.say(f"[a line could not be handled ({type(error).__name__}: {error}); reading on]")

    def route(self, line):
        words = line.split()
        # A file's pieces are kept and checked, not printed: 4 KB lines each.
        if words and words[0] == "file_data":
            with self.receipt_lock:
                notes = self.receipt.data_line(words)
            for note in notes:
                self.say(note)
            # Pieces still coming: the `file get` waiting for its reply waits on.
            self.last_piece_at = time.monotonic()
            return
        if words and words[0] == "file_end":
            with self.receipt_lock:
                notes = self.receipt.end_line(words)
            for note in notes:
                self.say(note)
            self.save_received()
            return
        self.say(line)
        if not words:
            return
        if words[0] == "boot":
            # A restart ends a receipt, and the wait of a command sent before it.
            with self.receipt_lock:
                notes = self.receipt.interrupted("the board restarted")
            for note in notes:
                self.say(note)
            self.booted.set()
            self.replies.put(("boot", "", line))
            return
        if words[0] == "saved":
            self.replies.put(("saved", fields_of(words[1:]).get("id", ""), line))
            return
        if words[0] in ("ok", "error") and len(words) > 1:
            if words[0] == "error" and words[1] == "file":
                with self.receipt_lock:
                    notes = self.receipt.interrupted("the board answered it with an error")
                for note in notes:
                    self.say(note)
            self.replies.put((words[0], words[1], line))

    def save_received(self):
        """A good receipt into --into, under the name the board's path ends with."""
        with self.receipt_lock:
            good, _ = self.receipt.verdict
            path = self.receipt.path
            data = self.receipt.data
        if not good or not self.into:
            return
        if path is None:
            self.say("[not saved: no `file get` of this tool's asked for it, so it has no name]")
            return
        target = os.path.join(self.into, os.path.basename(path))
        try:
            os.makedirs(self.into, exist_ok=True)
            with open(target, "wb") as out:
                out.write(data)
        except OSError as error:
            # The file came whole and is not on the disk: its `file get` failed all the same.
            with self.receipt_lock:
                self.receipt.verdict = (False, f"came whole and could not be saved as {target}: {error}")
            self.say(f"[file get {path} came whole and could not be saved as {target}: {error}]")
            return
        self.say(f"[saved {target}]")

    def send(self, line):
        # A `file get`, sent by a script or typed: its receipt begins before its first piece can
        # come back.
        words = line.split()
        if len(words) >= 2 and words[0] == "file" and words[1] == "get":
            with self.receipt_lock:
                self.receipt.begin(fields_of(words[2:]).get("path"))
        with self.write_lock:
            self.link.write((line + "\n").encode("ascii"))

    def command(self, line, wait=None):
        """Send a command and wait for its `ok` or `error`; `heartbeat` has none.

        Answers whether it was answered `ok`; for a `file get`, whether the file also came whole;
        for a `record`, whether its `saved` line also came."""
        words = line.split()
        word = words[0]
        if wait is None:
            wait = reply_wait(line)
        # Replies to earlier commands are not this one's.
        while not self.replies.empty():
            self.replies.get_nowait()
        self.send(line)
        if word == "heartbeat":
            return True
        deadline = time.monotonic() + wait
        reply = None
        while reply is None:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                # A file's pieces still arriving keep its `file get` waiting.
                if word == "file" and self.last_piece_at + REPLY_WAIT_SECONDS > time.monotonic():
                    deadline = self.last_piece_at + REPLY_WAIT_SECONDS
                    continue
                self.say(f"[no reply to {word} in {wait:.0f} s]")
                # A get whose pieces stopped with no answer, as when the board's `error file
                # code=stalled` was written while this tool still read nothing: the receipt ends
                # here, with what came, so that the get fails in words and not by silence alone.
                if word == "file" and len(words) > 1 and words[1] == "get":
                    with self.receipt_lock:
                        notes = self.receipt.interrupted("no reply from the board")
                    for note in notes:
                        self.say(note)
                return False
            try:
                kind, name, _ = self.replies.get(timeout=min(remaining, 0.1))
            except queue.Empty:
                continue
            if kind == "boot":
                self.say(f"[the board restarted before {word} was answered]")
                return False
            if kind in ("ok", "error") and name == word:
                reply = kind
        if reply != "ok":
            return False
        if word == "file" and len(words) > 1 and words[1] == "get":
            # The board's `ok` follows its `file_end`, so the receipt has its verdict by now.
            with self.receipt_lock:
                verdict = self.receipt.verdict
            if verdict is None:
                self.say("[ok file get came with no file_end before it: nothing saved]")
                return False
            return verdict[0]
        if word == "record":
            return self.wait_for_saved(fields_of(words[1:]).get("id", ""), deadline, wait)
        return True

    def wait_for_saved(self, recording, deadline, wait):
        """After `ok record`: its `saved` line, by the same deadline. Until then the board answers
        `busy` to anything that needs the card."""
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                self.say(f"[no saved line for record id={recording} in {wait:.0f} s]")
                return False
            try:
                kind, name, _ = self.replies.get(timeout=min(remaining, 0.1))
            except queue.Empty:
                continue
            if kind == "boot":
                self.say(f"[the board restarted before record id={recording} was saved]")
                return False
            if kind == "saved" and name == recording:
                return True

    def heartbeat(self):
        while self.running:
            if self.mute_at is not None and time.monotonic() >= self.mute_at:
                self.say("[heartbeats stopped, as asked]")
                return
            try:
                self.send("heartbeat")
            except self.port_errors():
                return
            time.sleep(HEARTBEAT_SECONDS)

    def greet(self):
        """Wait for a boot the open may have caused, then hello and the time."""
        self.booted.wait(BOOT_WAIT_SECONDS)
        threading.Thread(target=self.heartbeat, daemon=True).start()
        self.command("hello")
        offset = datetime.datetime.now().astimezone().utcoffset()
        offset_minutes = int(offset.total_seconds() // 60) if offset else 0
        self.command(f"time unix_ms={int(time.time() * 1000)} utc_offset_min={offset_minutes}")

    def close(self):
        # Whatever happened, the motor does not outlive the tool.
        try:
            self.command("stop", wait=2)
            self.command("disarm", wait=2)
        except self.port_errors():
            pass
        self.running = False
        time.sleep(0.2)
        self.link.close()
        if self.log:
            self.log.close()


def main():
    parser = argparse.ArgumentParser(description="The stand's USB console.")
    parser.add_argument("port", help="the board's /dev/serial/by-id/... path")
    parser.add_argument("commands", nargs="*", help="commands to send in turn, each after the last one's reply")
    parser.add_argument("--seconds", type=float, default=None, help="after the commands, print lines this long, then leave")
    parser.add_argument("--log", help="also append every line to this file")
    parser.add_argument("--into", help="save each file a `file get` sends into this folder, checked by its CRC-32")
    parser.add_argument("--mute-heartbeat-after", type=float, default=None,
                        help="bring-up: stop sending heartbeats this many seconds after connecting")
    # Intermixed: the options may come anywhere among the words, `<port> --seconds 20 probe` too.
    # Plain parse_args() takes the commands only up to the first option before Python 3.12, and
    # then refuses the rest as unrecognized arguments.
    arguments = parser.parse_intermixed_args()

    if serial is None:
        raise SystemExit("console.py: pyserial is missing (python3 -m pip install pyserial, or the "
                         "system's python3-serial); the port was not opened.")
    # This directory's portlock.py, loaded here and not at the top: it loads garden's when
    # imported, and refuses every port when the submodule is missing, which the line handling's
    # tests have no need of.
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import portlock  # noqa: E402  (this directory's, loaded after the path is set)

    # Before the port is opened: garden's check and the board's lock. The
    # holder must live as long as the port is open.
    holder = portlock.claim(arguments.port)
    console = Console.open(arguments.port, arguments.log, arguments.mute_heartbeat_after, arguments.into)
    try:
        console.greet()
        for line in arguments.commands:
            # `sleep <seconds>` waits here, the heartbeat going on: the board
            # restarts at each attach, and some checks want it settled first.
            words = line.split()
            if len(words) == 2 and words[0] == "sleep":
                time.sleep(float(words[1]))
                continue
            console.command(line)
        if arguments.seconds is not None:
            time.sleep(arguments.seconds)
            return
        if arguments.commands:
            return
        # Interactive: each typed line goes to the board.
        for typed in sys.stdin:
            typed = typed.strip()
            if typed:
                console.send(typed)
    except KeyboardInterrupt:
        pass
    finally:
        console.close()
        del holder


if __name__ == "__main__":
    main()
