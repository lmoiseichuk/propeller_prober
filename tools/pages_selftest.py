#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The self-test of tools/pages.py, on this computer alone: no board, no network but the loopback.

    python3 -B tools/pages_selftest.py

It writes a small pages folder into a temporary folder, starts a fake board on a free port of
127.0.0.1 (a tiny WebSocket echo server, with /files/ and /pack answers, its WebSocket code written
out here apart from pages.py's, so that one mistake cannot hide in both), starts pages.py between
the two, and checks what a browser would see: the pages for /, /device, /results/<id> and
/assets/..., 404 for an unknown path and for one that leads out of the folder; the WebSocket's
handshake; a line relayed both ways; pings answered, the browser's by pages.py and the board's by
the browser through it; both sides closed together, whichever closes first, with or without a close
frame; the Origin and Host rules; the board's refusal; /files/ and /pack relayed byte for byte with
no Origin sent to the board; and no relayed line in pages.py's log. A few of pages.py's functions
are checked first against RFC 6455's own examples. Each check is printed; the exit status is 1 if
any failed.
"""

import base64
import hashlib
import http.client
import importlib.util
import os
import queue
import re
import select
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
PAGES_TOOL = os.path.join(HERE, "pages.py")
# Long enough for a loaded computer; everything here happens on the loopback in milliseconds.
WAIT_SECONDS = 3.0
WEBSOCKET_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"

OPCODE_TEXT = 0x1
OPCODE_CLOSE = 0x8
OPCODE_PING = 0x9
OPCODE_PONG = 0xA

# What the fake board sends for any /files/ path: not text, and longer than one read.
FILE_BODY = bytes((index * 7 + 3) % 256 for index in range(300_000))
# A line whose words must never reach pages.py's log.
SECRET = "never-in-a-log-4711"

ENDED = "ended"


class Checks:
    """Each check printed as it is made, and the count kept."""

    def __init__(self):
        self.passed = 0
        self.failed = []

    def check(self, name, condition, detail=""):
        if condition:
            self.passed += 1
            print(f"ok    {name}", flush=True)
        else:
            self.failed.append(name)
            print(f"FAIL  {name}: {detail}", flush=True)
        return condition


# ============================================================== WebSocket and HTTP, written out apart from pages.py


def expected_accept(key):
    return base64.b64encode(hashlib.sha1((key + WEBSOCKET_GUID).encode()).digest()).decode()


def make_frame(opcode, payload, masked):
    """One whole frame; a browser masks its frames, a board does not."""
    if isinstance(payload, str):
        payload = payload.encode()
    head = bytearray([0x80 | opcode])
    mask_bit = 0x80 if masked else 0
    length = len(payload)
    if length < 126:
        head.append(mask_bit | length)
    elif length < 65536:
        head.append(mask_bit | 126)
        head += struct.pack("!H", length)
    else:
        head.append(mask_bit | 127)
        head += struct.pack("!Q", length)
    if not masked:
        return bytes(head) + payload
    mask = os.urandom(4)
    return bytes(head) + mask + bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))


def close_payload(code, reason=b""):
    return struct.pack("!H", code) + reason


def read_head(link):
    """A head up to its blank line and the bytes past it; (None, b"") if the connection ends first."""
    received = b""
    deadline = time.monotonic() + WAIT_SECONDS
    while b"\r\n\r\n" not in received:
        left = deadline - time.monotonic()
        if left <= 0:
            return None, b""
        link.settimeout(left)
        try:
            chunk = link.recv(65536)
        except OSError:
            return None, b""
        if not chunk:
            return None, b""
        received += chunk
    head, _, rest = received.partition(b"\r\n\r\n")
    return head.decode("latin-1"), rest


def parse_head(head):
    lines = head.split("\r\n")
    fields = {}
    for line in lines[1:]:
        name, _, value = line.partition(":")
        fields[name.strip().lower()] = value.strip()
    return lines[0], fields


class Peer:
    """One end of a WebSocket: the test's browser (it masks what it sends) or the fake board."""

    def __init__(self, link, pending, masks):
        self.link = link
        self.pending = bytearray(pending)
        self.masks = masks
        self.send_lock = threading.Lock()
        # Frames that came masked the wrong way for this end: a slip of pages.py's.
        self.wrong_masking = 0

    def send(self, opcode, payload=b""):
        """False when the connection has gone: the frames that should have followed then show it."""
        with self.send_lock:
            try:
                self.link.sendall(make_frame(opcode, payload, self.masks))
                return True
            except OSError:
                return False

    def receive(self, timeout=WAIT_SECONDS):
        """The next frame as (opcode, payload); None when none came in time, ENDED when the
        connection ended."""
        deadline = time.monotonic() + timeout
        while True:
            parsed = self.take_frame()
            if parsed is not None:
                return parsed
            left = deadline - time.monotonic()
            if left <= 0:
                return None
            try:
                ready, _, _ = select.select([self.link], [], [], left)
            except (OSError, ValueError):
                return ENDED
            if not ready:
                return None
            try:
                chunk = self.link.recv(65536)
            except OSError:
                chunk = b""
            if not chunk:
                return ENDED
            self.pending += chunk

    def take_frame(self):
        if len(self.pending) < 2:
            return None
        opcode = self.pending[0] & 0x0F
        masked = bool(self.pending[1] & 0x80)
        length = self.pending[1] & 0x7F
        at = 2
        if length == 126:
            if len(self.pending) < 4:
                return None
            length = struct.unpack("!H", self.pending[2:4])[0]
            at = 4
        elif length == 127:
            if len(self.pending) < 10:
                return None
            length = struct.unpack("!Q", self.pending[2:10])[0]
            at = 10
        mask = b""
        if masked:
            if len(self.pending) < at + 4:
                return None
            mask = bytes(self.pending[at:at + 4])
            at += 4
        if len(self.pending) < at + length:
            return None
        payload = bytes(self.pending[at:at + length])
        del self.pending[:at + length]
        if masked:
            payload = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
        # A browser gets plain frames and a board masked ones: the opposite of what each sends.
        if masked == self.masks:
            self.wrong_masking += 1
        return opcode, payload


# ============================================================== the fake board


class BoardSide:
    """The fake board's end of one WebSocket: each line echoed as "echo <line>", pings answered,
    and everything it hears put in `events`, for the checks to wait on."""

    def __init__(self, link, rest, headers):
        self.peer = Peer(link, rest, masks=False)
        self.headers = headers
        self.events = queue.Queue()
        self.closing = False
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            frame = self.peer.receive(timeout=60)
            if frame is None:
                continue
            if frame == ENDED:
                self.peer.link.close()
                self.events.put((ENDED, None))
                return
            opcode, payload = frame
            if opcode == OPCODE_TEXT:
                line = payload.decode()
                self.events.put(("line", line))
                self.peer.send(OPCODE_TEXT, "echo " + line)
            elif opcode == OPCODE_PING:
                self.events.put(("ping", payload))
                self.peer.send(OPCODE_PONG, payload)
            elif opcode == OPCODE_PONG:
                self.events.put(("pong", payload))
            elif opcode == OPCODE_CLOSE:
                self.events.put(("close", payload))
                if not self.closing:
                    # A close to answer, as ESP-IDF answers one.
                    self.peer.send(OPCODE_CLOSE, payload[:2])
                self.peer.link.close()
                self.events.put((ENDED, None))
                return

    def close_from_board(self, code, reason):
        self.closing = True
        self.peer.send(OPCODE_CLOSE, close_payload(code, reason))

    def drop(self):
        """The connection cut with no close frame, as a board restarting or out of range."""
        try:
            self.peer.link.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass

    def next_event(self, timeout=WAIT_SECONDS):
        try:
            return self.events.get(timeout=timeout)
        except queue.Empty:
            return None

    def events_within(self, seconds):
        """Every event within this long."""
        found = []
        deadline = time.monotonic() + seconds
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                return found
            event = self.next_event(left)
            if event is None:
                return found
            found.append(event)


class FakeBoard:
    """A tiny stand on 127.0.0.1: /ws as BoardSide does it; GET /files/<path> answers FILE_BODY
    with the board's own fields; GET /pack answers its own request target. Every request's head is
    kept, and a WebSocket's handshake may be refused without a word, as the board refuses a fifth
    browser."""

    def __init__(self):
        self.listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen(16)
        self.port = self.listener.getsockname()[1]
        self.heads = []
        self.heads_lock = threading.Lock()
        self.sides = queue.Queue()
        self.refuse_next = False
        threading.Thread(target=self.accept_forever, daemon=True).start()

    def accept_forever(self):
        while True:
            try:
                link, _ = self.listener.accept()
            except OSError:
                return
            threading.Thread(target=self.serve, args=(link,), daemon=True).start()

    def serve(self, link):
        head, rest = read_head(link)
        if head is None:
            link.close()
            return
        request_line, fields = parse_head(head)
        with self.heads_lock:
            self.heads.append((request_line, fields))
        if fields.get("upgrade", "").lower() == "websocket":
            if self.refuse_next:
                self.refuse_next = False
                link.close()
                return
            link.settimeout(None)
            link.sendall(("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                          f"Sec-WebSocket-Accept: {expected_accept(fields['sec-websocket-key'])}\r\n\r\n").encode())
            self.sides.put(BoardSide(link, rest, fields))
            return
        target = request_line.split(" ")[1]
        try:
            self.answer(link, target)
        except OSError:
            # The other end left in the middle: what pages.py did then is for the checks to say.
            pass
        link.close()

    def answer(self, link, target):
        if target.startswith("/files/"):
            head = ("HTTP/1.1 200 OK\r\nContent-Type: text/csv; charset=utf-8\r\n"
                    f"Content-Length: {len(FILE_BODY)}\r\nCache-Control: no-store\r\nConnection: close\r\n"
                    "Content-Security-Policy: sandbox allow-scripts\r\nX-Content-Type-Options: nosniff\r\n\r\n")
            link.sendall(head.encode())
            # In pieces, as the board's download thread sends 16 KB at a time.
            for start in range(0, len(FILE_BODY), 16384):
                link.sendall(FILE_BODY[start:start + 16384])
        elif target.startswith("/pack"):
            body = f"a pack for {target}".encode()
            link.sendall(f"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {len(body)}\r\n"
                         f"Connection: close\r\n\r\n".encode() + body)
        else:
            link.sendall(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")

    def head_count(self):
        with self.heads_lock:
            return len(self.heads)

    def last_head(self):
        with self.heads_lock:
            return self.heads[-1]

    def next_side(self):
        try:
            return self.sides.get(timeout=WAIT_SECONDS)
        except queue.Empty:
            return None

    def close(self):
        self.listener.close()


# ============================================================== pages.py, run, and a browser


class Proxy:
    """pages.py running between the fake board and the test's browser, its log kept."""

    def __init__(self, pages, board_port):
        self.process = subprocess.Popen(
            [sys.executable, "-B", PAGES_TOOL, "--board", f"127.0.0.1:{board_port}", "--port", "0", "--pages", pages],
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        )
        self.lines = []
        self.port = None
        found = queue.Queue()
        threading.Thread(target=self.read_log, args=(found,), daemon=True).start()
        try:
            self.port = found.get(timeout=10)
        except queue.Empty:
            self.port = None

    def read_log(self, found):
        # The log read to its end, so that pages.py never waits on a full pipe.
        for line in self.process.stdout:
            self.lines.append(line.rstrip("\n"))
            match = re.search(r"http://127\.0\.0\.1:(\d+)/", line)
            if match and self.port is None:
                found.put(int(match.group(1)))

    def stop(self):
        self.process.terminate()
        try:
            self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()


def get(port, target, host=None):
    """A GET through pages.py: (status, fields by lowercased name, body). A body cut short comes
    back as far as it came, and no answer at all as status None, so that a check fails rather
    than the test."""
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=WAIT_SECONDS)
    try:
        if host is None:
            connection.request("GET", target)
        else:
            connection.putrequest("GET", target, skip_host=True)
            connection.putheader("Host", host)
            connection.endheaders()
        response = connection.getresponse()
        fields = {name.lower(): value for name, value in response.getheaders()}
        try:
            body = response.read()
        except http.client.IncompleteRead as cut:
            body = cut.partial
        except OSError:
            body = b""
        return response.status, fields, body
    except (http.client.HTTPException, OSError):
        return None, {}, b""
    finally:
        connection.close()


def open_browser(port, origin="own"):
    """A WebSocket through pages.py, its handshake as a browser writes it (an Origin, Firefox's
    Connection field, an extension offered): (Peer or None, status line, fields, key)."""
    link = socket.create_connection(("127.0.0.1", port), timeout=WAIT_SECONDS)
    key = base64.b64encode(os.urandom(16)).decode()
    lines = [
        "GET /ws HTTP/1.1",
        f"Host: 127.0.0.1:{port}",
        "Upgrade: websocket",
        "Connection: keep-alive, Upgrade",
        f"Sec-WebSocket-Key: {key}",
        "Sec-WebSocket-Version: 13",
        "Sec-WebSocket-Extensions: permessage-deflate; client_max_window_bits",
    ]
    if origin == "own":
        origin = f"http://127.0.0.1:{port}"
    if origin is not None:
        lines.append(f"Origin: {origin}")
    link.sendall(("\r\n".join(lines) + "\r\n\r\n").encode())
    head, rest = read_head(link)
    if head is None:
        link.close()
        return None, "no answer", {}, key
    status_line, fields = parse_head(head)
    if status_line.split(" ")[1] != "101":
        link.close()
        return None, status_line, fields, key
    link.settimeout(None)
    return Peer(link, rest, masks=True), status_line, fields, key


def make_pages(folder):
    """A pages folder, a file beside it that must never be served, and a link out to that file."""
    pages = os.path.join(folder, "pages")
    os.makedirs(os.path.join(pages, "js"))
    files = {
        "index.html": b"<!doctype html><title>stand</title><p>the one document</p>\n",
        "stand.css": b"body { font-family: sans-serif; }\n",
        "js/shell.js": b"export const views = 5;\n",
    }
    for relative, content in files.items():
        with open(os.path.join(pages, relative), "wb") as file:
            file.write(content)
    with open(os.path.join(folder, "outside.txt"), "wb") as file:
        file.write(b"not a page\n")
    os.symlink(os.path.join("..", "..", "outside.txt"), os.path.join(pages, "js", "out.txt"))
    return pages, files


# ============================================================== the checks


def check_functions(checks):
    """pages.py's own pieces, against RFC 6455's examples (sections 1.3 and 5.7)."""
    specification = importlib.util.spec_from_file_location("pages_under_test", PAGES_TOOL)
    pages = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(pages)
    checks.check("accept_key gives RFC 6455's answer for its example key",
                 pages.accept_key("dGhlIHNhbXBsZSBub25jZQ==") == "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=")
    masked_hello = bytes([0x81, 0x85, 0x37, 0xFA, 0x21, 0x3D, 0x7F, 0x9F, 0x4D, 0x51, 0x58])
    reader = pages.FrameReader("browser", masked=True)
    taken = []
    # A byte at a time: a frame is taken only once whole.
    for byte in masked_hello:
        reader.feed(bytes([byte]))
        frame = reader.next_frame()
        if frame is not None:
            taken.append(frame)
    checks.check("FrameReader reads RFC 6455's masked \"Hello\", fed a byte at a time",
                 taken == [pages.Frame(True, OPCODE_TEXT, b"Hello")], repr(taken))
    checks.check("encode_frame writes RFC 6455's plain \"Hello\"",
                 pages.encode_frame(OPCODE_TEXT, b"Hello") == bytes([0x81, 0x05]) + b"Hello")
    checks.check("encode_frame writes the 16-bit and 64-bit lengths",
                 pages.encode_frame(0x2, bytes(256))[:4] == bytes([0x82, 0x7E, 0x01, 0x00])
                 and pages.encode_frame(0x2, bytes(65536))[:10] == bytes([0x82, 0x7F, 0, 0, 0, 0, 0, 1, 0, 0]))
    # A frame masked for the board, read back as a server reads a client's masked frames.
    masked = pages.encode_frame(OPCODE_TEXT, b"stop", masked=True)
    masked_reader = pages.FrameReader("browser", masked=True)
    masked_reader.feed(masked)
    checks.check("a frame pages.py masks reads back", masked_reader.next_frame() == pages.Frame(True, OPCODE_TEXT, b"stop"))
    unmasked_from_browser = pages.FrameReader("browser", masked=True)
    unmasked_from_browser.feed(bytes([0x81, 0x05]) + b"Hello")
    try:
        unmasked_from_browser.next_frame()
        refused = False
    except pages.ProtocolError:
        refused = True
    checks.check("an unmasked frame from a browser is refused", refused)
    routes = {"/": "view", "/device": "view", "/results/12": "view", "/assets/js/shell.js": "asset",
              "/files/a/b.csv": "board", "/pack": "board", "/console": "board", "/ws": "websocket",
              "/index.html": "missing", "/files": "missing", "/nothing": "missing"}
    wrong = {path: pages.route(path) for path, kind in routes.items() if pages.route(path) != kind}
    checks.check("route decides as the board's routes do", not wrong, repr(wrong))
    origins = [
        (None, "127.0.0.1:8071", True),
        ("http://127.0.0.1:8071", "127.0.0.1:8071", True),
        ("http://localhost:9000", "localhost:9000", True),
        ("http://evil.example", "127.0.0.1:8071", False),
        ("null", "127.0.0.1:8071", False),
    ]
    wrong = [case for case in origins if pages.origin_is_allowed(case[0], case[1]) != case[2]]
    checks.check("origin_is_allowed takes none or its own pages' only", not wrong, repr(wrong))
    hosts = [("127.0.0.1:8071", True), ("localhost:8071", True), ("[::1]:8071", True),
             ("evil.example:8071", False), ("127.0.0.1.evil.example", False), (None, False)]
    wrong = [case for case in hosts if pages.host_is_loopback(case[0]) != case[1]]
    checks.check("host_is_loopback takes this computer's names only", not wrong, repr(wrong))


def check_pages(checks, port, files):
    index = files["index.html"]
    status, fields, body = get(port, "/")
    checks.check("GET / gives index.html as text/html, asked again at each load, the connection closed",
                 status == 200 and body == index and fields.get("content-type") == "text/html; charset=utf-8"
                 and fields.get("cache-control") == "no-cache" and fields.get("connection") == "close",
                 f"{status} {fields}")
    status, fields, body = get(port, "/device")
    checks.check("GET /device gives index.html", status == 200 and body == index, f"{status}")
    statuses = [get(port, target)[0] for target in ("/setup?kind=baseline", "/run", "/experiments", "/results/12")]
    checks.check("GET /setup?kind=baseline, /run, /experiments and /results/12 give index.html",
                 statuses == [200, 200, 200, 200], repr(statuses))
    status, fields, body = get(port, "/assets/stand.css")
    checks.check("GET /assets/stand.css gives the file as text/css",
                 status == 200 and body == files["stand.css"]
                 and fields.get("content-type") == "text/css; charset=utf-8", f"{status} {fields}")
    status, fields, body = get(port, "/assets/js/shell.js")
    checks.check("GET /assets/js/shell.js gives the module as text/javascript",
                 status == 200 and body == files["js/shell.js"]
                 and fields.get("content-type") == "text/javascript; charset=utf-8", f"{status} {fields}")
    status, fields, body = get(port, "/assets/usb_pd.png")
    with open(os.path.join(HERE, "..", "doc", "usb_pd.png"), "rb") as picture:
        expected = picture.read()
    checks.check("GET /assets/usb_pd.png gives doc/'s picture as image/png, as the board serves it",
                 status == 200 and body == expected and fields.get("content-type") == "image/png",
                 f"{status} {fields}")
    status, fields, body = get(port, "/no/such/page")
    checks.check("GET /no/such/page is 404", status == 404, f"{status}")
    statuses = [get(port, target)[0] for target in ("/assets/missing.css", "/index.html", "/assets/js/")]
    checks.check("GET /assets/missing.css, /index.html and /assets/js/ are 404", statuses == [404, 404, 404],
                 repr(statuses))
    statuses = [get(port, target)[0] for target in ("/assets/../outside.txt", "/assets/%2e%2e/outside.txt",
                                                    "/assets/js/out.txt")]
    checks.check("a path or a link out of the pages folder is 404", statuses == [404, 404, 404], repr(statuses))
    status, _, _ = get(port, "/", host=f"evil.example:{port}")
    checks.check("a request by another host's name is refused (403)", status == 403, f"{status}")


def open_pair(checks, port, board, scenario):
    """A browser through pages.py and the fake board's side of it; (None, None), and a failed
    check, when either did not open."""
    browser, status_line, _, _ = open_browser(port)
    side = board.next_side() if browser is not None else None
    if browser is None or side is None:
        checks.check(f"{scenario}: the WebSocket opened", False, status_line)
        return None, None
    return browser, side


def check_websockets(checks, port, board):
    # ---- one browser: the handshake, a line both ways, the pings, then the browser closes
    browser, status_line, fields, key = open_browser(port)
    checks.check("the WebSocket's handshake: 101, the right Sec-WebSocket-Accept, no extension taken",
                 browser is not None and fields.get("sec-websocket-accept") == expected_accept(key)
                 and "sec-websocket-extensions" not in fields, f"{status_line} {fields}")
    side = board.next_side()
    if browser is None or side is None:
        checks.check("the board's side opened", False, "no WebSocket reached the fake board")
        return
    checks.check("the board's handshake came with no Origin, and the board's own Host",
                 "origin" not in side.headers and side.headers.get("host") == f"127.0.0.1:{board.port}",
                 repr(side.headers))
    browser.send(OPCODE_TEXT, "hello")
    checks.check("a line from the browser reached the board", side.next_event() == ("line", "hello"))
    checks.check("the board's line reached the browser", browser.receive() == (OPCODE_TEXT, b"echo hello"))
    browser.send(OPCODE_TEXT, f"wifi set passphrase={SECRET}")
    side.next_event()
    browser.receive()
    long_line = "x" * 4200
    side.peer.send(OPCODE_TEXT, long_line)
    checks.check("a 4,200-byte line from the board arrived whole", browser.receive() == (OPCODE_TEXT, long_line.encode()))
    browser.send(OPCODE_PING, b"are you there")
    checks.check("the browser's ping answered by pages.py, with its payload",
                 browser.receive() == (OPCODE_PONG, b"are you there"))
    checks.check("the browser's ping not passed on to the board", side.events_within(0.3) == [])
    side.peer.send(OPCODE_PING, b"beat 1")
    checks.check("the board's ping reached the browser", browser.receive() == (OPCODE_PING, b"beat 1"))
    browser.send(OPCODE_PONG, b"beat 1")
    checks.check("the browser's pong reached the board", side.next_event() == ("pong", b"beat 1"))
    browser.send(OPCODE_CLOSE, close_payload(1000, b"bye"))
    answer = browser.receive()
    checks.check("the browser closes: its close answered (1000), then its connection ended",
                 answer == (OPCODE_CLOSE, close_payload(1000)) and browser.receive() == ENDED, repr(answer))
    events = [side.next_event(), side.next_event()]
    checks.check("the browser closes: the board got the close (1000, its reason too), then its connection ended",
                 events == [("close", close_payload(1000, b"bye")), (ENDED, None)], repr(events))
    checks.check("frames masked as each side expects", browser.wrong_masking == 0 and side.peer.wrong_masking == 0,
                 f"browser {browser.wrong_masking}, board {side.peer.wrong_masking}")

    # ---- the board closes first
    browser, side = open_pair(checks, port, board, "the board closes")
    if browser is None:
        return
    side.close_from_board(4000, b"board leaves")
    closed = browser.receive()
    checks.check("the board closes: the browser got its close (4000 and its reason)",
                 closed == (OPCODE_CLOSE, close_payload(4000, b"board leaves")), repr(closed))
    browser.send(OPCODE_CLOSE, close_payload(4000))
    checks.check("the board closes: the browser's connection ended", browser.receive() == ENDED)
    events = [side.next_event(), side.next_event()]
    checks.check("the board closes: the board got pages.py's answer (4000), then its connection ended",
                 events == [("close", close_payload(4000)), (ENDED, None)], repr(events))

    # ---- connections that drop without a close frame
    browser, side = open_pair(checks, port, board, "the browser's connection drops")
    if browser is None:
        return
    browser.link.close()
    checks.check("the browser's connection drops: the board's ends too, with no close frame",
                 side.next_event() == (ENDED, None))
    browser, side = open_pair(checks, port, board, "the board's connection drops")
    if browser is None:
        return
    side.drop()
    checks.check("the board's connection drops: the browser's ends too, with no close frame",
                 browser.receive() == ENDED)

    # ---- refusals
    heads_before = board.head_count()
    refused, status_line, _, _ = open_browser(port, origin="http://evil.example")
    time.sleep(0.3)
    checks.check("a WebSocket from another site's page is refused (403) and never reaches the board",
                 refused is None and " 403 " in status_line + " " and board.head_count() == heads_before,
                 status_line)
    script, status_line, _, _ = open_browser(port, origin=None)
    checks.check("a WebSocket with no Origin, a script's, is taken", script is not None, status_line)
    if script is not None:
        board.next_side()
        script.link.close()
    board.refuse_next = True
    refused, status_line, _, _ = open_browser(port)
    checks.check("the board refusing a WebSocket (a fifth browser) gives the browser 502",
                 refused is None and " 502 " in status_line + " ", status_line)


def check_downloads(checks, port, board):
    status, fields, body = get(port, "/files/experiments/7/points.csv?download=1")
    checks.check("GET /files/... relayed byte for byte, with the board's own fields",
                 status == 200 and body == FILE_BODY and fields.get("content-length") == str(len(FILE_BODY))
                 and fields.get("content-security-policy") == "sandbox allow-scripts",
                 f"{status}, {len(body)} bytes, {fields}")
    request_line, fields = board.last_head()
    checks.check("the board got /files/...?download=1 as asked, with no Origin and its own Host",
                 request_line == "GET /files/experiments/7/points.csv?download=1 HTTP/1.1"
                 and "origin" not in fields and fields.get("host") == f"127.0.0.1:{board.port}",
                 f"{request_line} {fields}")
    status, fields, body = get(port, "/pack?id=7&id=8")
    checks.check("GET /pack?id=7&id=8 relayed", status == 200 and body == b"a pack for /pack?id=7&id=8",
                 f"{status} {body[:60]!r}")


def main():
    checks = Checks()
    check_functions(checks)
    with tempfile.TemporaryDirectory() as folder:
        pages, files = make_pages(folder)
        board = FakeBoard()
        proxy = Proxy(pages, board.port)
        try:
            if checks.check("pages.py started", proxy.port is not None, "\n".join(proxy.lines)):
                check_pages(checks, proxy.port, files)
                check_websockets(checks, proxy.port, board)
                check_downloads(checks, proxy.port, board)
        except Exception:
            # A surprise in the test is a failure to report, with pages.py's log, not a crash.
            checks.check("the checks ran to their end", False, traceback.format_exc())
        finally:
            proxy.stop()
            board.close()
        time.sleep(0.2)
        checks.check("pages.py's log never shows a relayed line", not any(SECRET in line for line in proxy.lines))
    if checks.failed:
        print("\npages.py's log:")
        for line in proxy.lines:
            print(f"    {line}")
        print(f"\npages_selftest: {len(checks.failed)} of {checks.passed + len(checks.failed)} checks failed")
        sys.exit(1)
    print(f"\npages_selftest: all {checks.passed} checks passed")


if __name__ == "__main__":
    main()
