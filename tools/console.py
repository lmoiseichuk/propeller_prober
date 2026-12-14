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
gone. Each line from the board is printed with the host's time.

In the scripted form each command waits for its reply, `ok <command>` or
`error <command>`, before the next goes; `arm` takes its arm_ms. At the end,
and at Ctrl-C, the tool sends `stop` and `disarm`, so the motor never outlives
it.

**Only a board of propeller_prober's, and one tool per board**: portlock.py
asks garden whether the board behind the port is on this repository's
devices.list, then takes the board's lock, before the port is opened.
**Opening the port restarts the board** (the P4's USB Serial/JTAG follows DTR
and RTS): settings not yet saved are lost, so attach between experiments.
"""
import argparse
import base64
import datetime
import os
import queue
import sys
import threading
import time
import zlib

import serial

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import portlock  # noqa: E402  (this directory's, loaded after the path is set)

HEARTBEAT_SECONDS = 0.25
BOOT_WAIT_SECONDS = 3.0
REPLY_WAIT_SECONDS = 10.0


def stamp():
    return datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3]


class Console:
    """The port, a reader thread that prints and routes replies, and the heartbeat."""

    def __init__(self, port, log_path, mute_after=None, into=None):
        self.link = serial.Serial()
        self.link.port = port
        self.link.baudrate = 115200
        self.link.timeout = 0.1
        # Both lines released before opening: whatever the open does, the board
        # is not held in its download mode afterwards.
        self.link.dtr = False
        self.link.rts = False
        self.link.open()
        self.log = open(log_path, "a", encoding="utf-8") if log_path else None
        self.replies = queue.Queue()
        self.booted = threading.Event()
        self.running = True
        # For bring-up's heartbeat check: heartbeats stop this many seconds in,
        # while the lines go on being read, so the board's stop shows.
        self.mute_at = time.monotonic() + mute_after if mute_after is not None else None
        self.write_lock = threading.Lock()
        # `file get`: where received files go, the path asked for, its pieces.
        self.into = into
        self.getting = None
        # When the last piece of a file arrived: a `file get` answers only after its last piece,
        # about a minute for a 4 MB file at the console's 70 KB/s, so its wait runs from that.
        self.last_piece_at = 0.0
        self.pieces = {}
        threading.Thread(target=self.read_lines, daemon=True).start()

    def read_lines(self):
        pending = b""
        while self.running:
            try:
                pending += self.link.read(4096)
            except serial.SerialException as error:
                print(f"{stamp()} [port lost: {error}]", flush=True)
                self.running = False
                return
            while b"\n" in pending:
                raw, pending = pending.split(b"\n", 1)
                line = raw.decode("utf-8", "replace").rstrip("\r")
                words = line.split()
                # A file's pieces are kept, not printed: 4 KB lines each.
                if words and words[0] in ("file_data", "file_end"):
                    self.file_line(words)
                    continue
                print(f"{stamp()} {line}", flush=True)
                if self.log:
                    self.log.write(f"{stamp()} {line}\n")
                    self.log.flush()
                words = line.split()
                if not words:
                    continue
                if words[0] == "boot":
                    self.booted.set()
                if words[0] in ("ok", "error") and len(words) > 1:
                    self.replies.put((words[0], words[1], line))

    def file_line(self, words):
        """A `file_data` piece, or the `file_end` that checks and saves them."""
        fields = dict(word.split("=", 1) for word in words[1:] if "=" in word)
        if words[0] == "file_data":
            self.pieces[int(fields["index"])] = base64.b64decode(fields["data"])
            # Pieces still coming: the `file get` waiting for its reply waits on.
            self.last_piece_at = time.monotonic()
            return
        data = b"".join(self.pieces[index] for index in sorted(self.pieces))
        self.pieces = {}
        expected_bytes = int(fields.get("bytes", "-1"))
        expected_crc = int(fields.get("crc32", "0"), 16)
        crc = zlib.crc32(data) & 0xFFFFFFFF
        good = len(data) == expected_bytes and crc == expected_crc
        verdict = "good" if good else f"BAD: {len(data)} bytes, crc32 {crc:08x}"
        print(f"{stamp()} [file_end bytes={expected_bytes} crc32={expected_crc:08x}: {verdict}]", flush=True)
        if good and self.into and self.getting:
            os.makedirs(self.into, exist_ok=True)
            target = os.path.join(self.into, os.path.basename(self.getting))
            with open(target, "wb") as out:
                out.write(data)
            print(f"{stamp()} [saved {target}]", flush=True)

    def send(self, line):
        with self.write_lock:
            self.link.write((line + "\n").encode("ascii"))

    def command(self, line, wait=REPLY_WAIT_SECONDS):
        """Send a command and wait for its `ok` or `error`; `heartbeat` has none."""
        word = line.split()[0]
        if line.startswith("file get "):
            fields = dict(part.split("=", 1) for part in line.split()[2:] if "=" in part)
            self.getting = fields.get("path")
        # Replies to earlier commands are not this one's.
        while not self.replies.empty():
            self.replies.get_nowait()
        self.send(line)
        if word == "heartbeat":
            return True
        deadline = time.monotonic() + wait
        while time.monotonic() < deadline:
            try:
                kind, command, _ = self.replies.get(timeout=0.1)
            except queue.Empty:
                # A file's pieces still arriving keep its `file get` waiting.
                if word == "file" and self.last_piece_at + wait > deadline:
                    deadline = self.last_piece_at + wait
                continue
            if command == word:
                return kind == "ok"
        print(f"{stamp()} [no reply to {word} in {wait:.0f} s]", flush=True)
        return False

    def heartbeat(self):
        while self.running:
            if self.mute_at is not None and time.monotonic() >= self.mute_at:
                print(f"{stamp()} [heartbeats stopped, as asked]", flush=True)
                return
            try:
                self.send("heartbeat")
            except serial.SerialException:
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
        except serial.SerialException:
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
    arguments = parser.parse_args()

    # Before the port is opened: garden's check and the board's lock. The
    # holder must live as long as the port is open.
    holder = portlock.claim(arguments.port)
    console = Console(arguments.port, arguments.log, arguments.mute_heartbeat_after, arguments.into)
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
