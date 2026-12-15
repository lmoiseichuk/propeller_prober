#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The stand's pages on this computer: firmware/pages/ from disk, everything else from the board.

    python3 -B tools/pages.py                  # then open http://127.0.0.1:8071/ in a browser
    python3 -B tools/pages.py --board 192.168.71.1 --port 8071 --pages firmware/pages
    python3 -B tools/pages_selftest.py         # its self-test, against a fake board on this computer

A page edit needs no flash: this serves the pages folder from disk as the board serves it from its
flash, and relays everything else to the board, so a reload shows the edit at once. Run it from the
repository's root on a computer joined to the stand's Wi-Fi. It reaches the board only when a page
asks, and it changes nothing on this computer: no network setting, no file.

Served from the pages folder, as the board serves them (firmware/src/web.rs and pages.rs):
  /, /setup, /run, /experiments, /device, /results/<id>
                    index.html, the one document, whose views these addresses are
  /assets/<path>    the folder's <path>: /assets/stand.css, /assets/js/shell.js; the JavaScript
                    tests are /assets/tests.html
  /assets/<name>    for the pictures of doc/ that build.rs puts beside the pages (its
                    DOC_PICTURES, and DOC_PICTURES here): doc/<name>, /assets/usb_pd.png
  anything else     404
each with its Content-Type from the board's table (html, css, js, json, svg, png, ico, txt),
Cache-Control: no-cache and Connection: close, without the board's gzip.

Relayed to the board at --board:
  /ws               each browser's WebSocket gets its own WebSocket to the board's /ws, opened
                    before the browser's is answered, so that the board's refusal (a fifth
                    browser) reaches the browser as one; the two close together, whichever side
                    closes first, and a connection that drops drops the other. Frames are copied
                    both ways as they came, but for two kinds: a ping from the browser, which this
                    answers as the browser's server, and a close, answered on its own side and
                    passed on to the other. The board's pings travel to the browser and the
                    browser's own pongs back, so the board's heartbeat hears the browser itself,
                    as it would without this tool. No Origin is sent: the board takes none, or
                    its own.
  GET /files/<path>, GET /pack?..., GET /console
                    streamed back as the board sends them, head and all, so a download keeps the
                    board's status, length, type and sandbox.

Who may connect: it listens on 127.0.0.1 alone. As the board refuses a WebSocket from another
site's page, so does this tool: a WebSocket only from its own pages, or from a script that sends no
Origin; and every request only by a name of this computer (127.0.0.1, localhost, [::1]), so that no
web page elsewhere can drive the stand through it. From another computer: ssh -L
8071:127.0.0.1:8071 to this one, then open http://127.0.0.1:8071/ there.

It prints each request and each WebSocket's start and end, never a line relayed: a `wifi set` line
carries the network's passphrase. Ctrl-C stops it and closes every relayed WebSocket, which the
board takes as those browsers leaving: in an experiment with no other client live, a heartbeat stop,
as closing the browser would be.

Python 3 standard library only: the WebSocket protocol (RFC 6455) is written out below.
"""

import argparse
import base64
import hashlib
import os
import select
import signal
import socket
import socketserver
import sys
import threading
import time
import traceback
from collections import namedtuple

# ============================================================== settings

DEFAULT_BOARD = "192.168.71.1"
DEFAULT_PORT = 8071
# The pages folder found from this file's own place, so that the tool runs from any folder.
DEFAULT_PAGES = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "firmware", "pages"))
# The pictures of doc/ that the pages show, served at /assets/<name> as the board serves them:
# firmware/build.rs's DOC_PICTURES, which tools/check_pages.py holds this list to.
DOC_PICTURES = ("usb_pd.png",)
DOC_FOLDER = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "doc"))
# This computer alone: the docstring's "Who may connect".
LISTEN_ADDRESS = "127.0.0.1"
LOOPBACK_NAMES = ("127.0.0.1", "localhost", "[::1]")

# The views' addresses (pages.rs, `view`): each answers index.html, as does any address under
# /results/. The query never chooses the view.
VIEWS = ("/", "/setup", "/run", "/experiments", "/device")
RESULTS_PREFIX = "/results/"
ASSETS_PREFIX = "/assets/"
WEBSOCKET_PATH = "/ws"
# The board's other routes (web.rs, `start`), relayed to it.
FILES_PREFIX = "/files/"
BOARD_PATHS = ("/pack", "/console")

# A page's type from its extension: build.rs's table, which the board's answers carry. ES modules
# are refused by browsers under any type but a JavaScript one.
CONTENT_TYPES = {
    ".html": "text/html; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".js": "text/javascript; charset=utf-8",
    ".json": "application/json",
    ".svg": "image/svg+xml",
    ".png": "image/png",
    ".ico": "image/x-icon",
    ".txt": "text/plain; charset=utf-8",
}
OTHER_TYPE = "application/octet-stream"

# The board's words for a missing page and a missing file (web.rs, `serve_view`, `serve_asset`).
NO_SUCH_PAGE = "no such page: the stand's are /, /setup, /run, /experiments and /device"
NO_SUCH_FILE = "no such file among the pages"

STATUS_WORDS = {
    400: "Bad Request",
    403: "Forbidden",
    404: "Not Found",
    405: "Method Not Allowed",
    426: "Upgrade Required",
    502: "Bad Gateway",
}

# Waits, in seconds.
HEAD_WAIT_SECONDS = 10.0      # for a request's head: a browser opens spare connections ahead
CONNECT_WAIT_SECONDS = 5.0    # to reach the board and have its handshake's answer
SEND_WAIT_SECONDS = 10.0      # for a side to take a frame; past it, that side is gone
CLOSE_WAIT_SECONDS = 1.0      # for the answer to a close frame
DOWNLOAD_WAIT_SECONDS = 60.0  # of silence in a download (the board's own sends wait 20 s)

# Sizes, in bytes.
HEAD_LONGEST_BYTES = 16 * 1024
RECEIVE_BYTES = 64 * 1024
# Far above either side's longest line, 200 bytes from a page and 4,200 from the board: a guard
# against a stream that is not WebSocket frames at all.
FRAME_LONGEST_BYTES = 1024 * 1024

# ============================================================== the WebSocket protocol (RFC 6455)

# The fixed string joined to a handshake's key before hashing it (section 1.3).
WEBSOCKET_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"

OPCODE_CONTINUATION = 0x0
OPCODE_TEXT = 0x1
OPCODE_BINARY = 0x2
OPCODE_CLOSE = 0x8
OPCODE_PING = 0x9
OPCODE_PONG = 0xA
KNOWN_OPCODES = (OPCODE_CONTINUATION, OPCODE_TEXT, OPCODE_BINARY, OPCODE_CLOSE, OPCODE_PING, OPCODE_PONG)

# Close codes this tool sends itself (section 7.4.1).
CLOSE_PROTOCOL_ERROR = 1002
CLOSE_TOO_BIG = 1009

# One frame: FIN (whether it ends its message), the opcode, and the payload, unmasked.
Frame = namedtuple("Frame", "final opcode payload")


def accept_key(key):
    """The handshake's Sec-WebSocket-Accept for a Sec-WebSocket-Key (section 4.2.2): the SHA-1 of
    the key and the fixed string, in base64."""
    digest = hashlib.sha1((key + WEBSOCKET_GUID).encode("ascii")).digest()
    return base64.b64encode(digest).decode("ascii")


def key_is_valid(key):
    """Whether a Sec-WebSocket-Key is 16 bytes in base64, as section 4.1 asks."""
    try:
        return len(base64.b64decode(key, validate=True)) == 16
    except ValueError:
        # binascii.Error, base64's complaint, is a kind of ValueError.
        return False


def apply_mask(payload, mask):
    """The payload XORed with the 4-byte mask, repeated (section 5.3): masking and unmasking are
    the same operation. Python's integers grow as long as needed, so one XOR of two big integers
    does every byte at once, much faster than a loop over the bytes."""
    length = len(payload)
    if length == 0:
        return b""
    repeated = (mask * (length // 4 + 1))[:length]
    value = int.from_bytes(payload, "big") ^ int.from_bytes(repeated, "big")
    return value.to_bytes(length, "big")


def encode_frame(opcode, payload, final=True, masked=False):
    """One frame (section 5.2): FIN and the opcode; the length in 7 bits, or 126 and 16 bits, or
    127 and 64 bits; for a client's frame, the mask bit and a fresh random mask; the payload."""
    first = opcode | (0x80 if final else 0)
    mask_bit = 0x80 if masked else 0
    length = len(payload)
    if length <= 125:
        head = bytes([first, mask_bit | length])
    elif length <= 0xFFFF:
        head = bytes([first, mask_bit | 126]) + length.to_bytes(2, "big")
    else:
        head = bytes([first, mask_bit | 127]) + length.to_bytes(8, "big")
    if not masked:
        return head + bytes(payload)
    mask = os.urandom(4)
    return head + mask + apply_mask(payload, mask)


class ProtocolError(Exception):
    """A frame the protocol forbids: the side it came from, the code to close with, and why."""

    def __init__(self, side, code, reason):
        super().__init__(reason)
        self.side = side
        self.code = code
        self.reason = reason


class FrameReader:
    """The frames in one side's byte stream, taken whole as the bytes arrive: a browser's frames
    come masked, the board's never (section 5.1)."""

    def __init__(self, side, masked):
        self.side = side
        self.masked = masked
        # A bytearray grows at its end and drops a taken frame from its front in place.
        self.buffer = bytearray()

    def feed(self, received):
        self.buffer += received

    def next_frame(self):
        """The next whole frame, or None until more bytes arrive; ProtocolError for a frame the
        protocol forbids."""
        if len(self.buffer) < 2:
            return None
        first = self.buffer[0]
        second = self.buffer[1]
        final = bool(first & 0x80)
        opcode = first & 0x0F
        if first & 0x70:
            raise ProtocolError(self.side, CLOSE_PROTOCOL_ERROR, "reserved bits set, with no extension agreed")
        if opcode not in KNOWN_OPCODES:
            raise ProtocolError(self.side, CLOSE_PROTOCOL_ERROR, f"an unknown opcode, {opcode}")
        if bool(second & 0x80) != self.masked:
            raise ProtocolError(self.side, CLOSE_PROTOCOL_ERROR, "a frame masked the wrong way for its side")
        length = second & 0x7F
        at = 2
        if length == 126:
            if len(self.buffer) < 4:
                return None
            length = int.from_bytes(self.buffer[2:4], "big")
            at = 4
        elif length == 127:
            if len(self.buffer) < 10:
                return None
            length = int.from_bytes(self.buffer[2:10], "big")
            at = 10
        # Control frames are short and whole (section 5.5).
        if opcode >= OPCODE_CLOSE and (length > 125 or not final):
            raise ProtocolError(self.side, CLOSE_PROTOCOL_ERROR, "a control frame over 125 bytes or in pieces")
        if length > FRAME_LONGEST_BYTES:
            raise ProtocolError(self.side, CLOSE_TOO_BIG, f"a frame of {length} bytes")
        mask = b""
        if self.masked:
            if len(self.buffer) < at + 4:
                return None
            mask = bytes(self.buffer[at:at + 4])
            at += 4
        if len(self.buffer) < at + length:
            return None
        payload = bytes(self.buffer[at:at + length])
        del self.buffer[:at + length]
        if self.masked:
            payload = apply_mask(payload, mask)
        return Frame(final, opcode, payload)


def close_code(payload):
    """The status code a close frame's payload starts with, or None for an empty one."""
    if len(payload) < 2:
        return None
    return int.from_bytes(payload[:2], "big")


def close_to_pass_on(payload):
    """The payload of the close that carries one side's close to the other: the same code and
    reason when the code is one a frame may carry (section 7.4), else none."""
    code = close_code(payload)
    if code is None:
        return b""
    may_be_sent = 1000 <= code <= 1003 or 1007 <= code <= 1014 or 3000 <= code <= 4999
    if may_be_sent:
        return bytes(payload)
    return b""


def close_answer(payload):
    """The answer to a close frame: its code alone, echoed, as endpoints usually do (5.5.1)."""
    return close_to_pass_on(payload)[:2]


def describe_close(payload):
    """A close's code in words, for the log; never its reason, which a side wrote."""
    code = close_code(payload)
    if code is None:
        return "with no code"
    return f"with code {code}"


# ============================================================== who may connect, and what a path asks for


def host_is_loopback(host):
    """Whether a Host field names this computer, on any port: 127.0.0.1, localhost or [::1]. A
    web page whose own name a DNS trick points at this computer still sends its own name here."""
    if host is None:
        return False
    host = host.strip().lower()
    if host.startswith("["):
        # An IPv6 address keeps its colons inside the brackets: the name ends at the bracket.
        name = host[:host.find("]") + 1]
    else:
        name = host.split(":", 1)[0]
    return name in LOOPBACK_NAMES


def origin_is_allowed(origin, host):
    """A WebSocket's Origin: none, as a script or a tool sends, or this tool's own pages', which is
    "http://" and the Host field the browser reached it by. As the board takes none or its own: a
    page from another site, or a sandboxed file from the card ("null"), may not drive the stand."""
    if origin is None:
        return True
    return origin.strip().lower() == "http://" + host.strip().lower()


def route(path):
    """What a path, without its query, asks for, as the board decides it: "websocket", "board"
    (relayed to it), "asset" (a file of the pages folder), "view" (index.html) or "missing"."""
    if path == WEBSOCKET_PATH:
        return "websocket"
    if path.startswith(FILES_PREFIX) or path in BOARD_PATHS:
        return "board"
    if path.startswith(ASSETS_PREFIX):
        return "asset"
    if path in VIEWS or path.startswith(RESULTS_PREFIX):
        return "view"
    return "missing"


def asset_file(pages, relative):
    """The file of the pages folder that /assets/<relative> names, or None. As on the board the
    path is taken as written, never %-decoded; a part that is empty, `.` or `..` names no file, and
    the real path must stay inside the folder, so that neither `..` nor a symbolic link leads out.
    A picture of DOC_PICTURES, named exactly, is doc/'s: the board has it beside the pages."""
    if relative in DOC_PICTURES:
        candidate = os.path.join(DOC_FOLDER, relative)
        return candidate if os.path.isfile(candidate) else None
    parts = relative.split("/")
    for part in parts:
        if part in ("", ".", "..") or "\\" in part or "\0" in part:
            return None
    root = os.path.realpath(pages)
    candidate = os.path.realpath(os.path.join(root, *parts))
    if os.path.commonpath([root, candidate]) != root:
        return None
    if not os.path.isfile(candidate):
        return None
    return candidate


def content_type(path):
    """A file's Content-Type from its extension, as build.rs gives it."""
    extension = os.path.splitext(path)[1].lower()
    return CONTENT_TYPES.get(extension, OTHER_TYPE)


# ============================================================== HTTP, by hand

LOG_LOCK = threading.Lock()


def log(text):
    """A line on the terminal, stamped with this computer's time. Never a relayed line: a `wifi
    set` line carries the network's passphrase, which is never logged (protocol.md, Transport)."""
    with LOG_LOCK:
        print(f"{time.strftime('%H:%M:%S')} {text}", flush=True)


class Ended(Exception):
    """A connection that closed, went quiet or grew too long before its head was whole."""


def read_head(link, wait_seconds):
    """A request's or an answer's head, up to its blank line, and the bytes read past it."""
    deadline = time.monotonic() + wait_seconds
    received = b""
    while b"\r\n\r\n" not in received:
        if len(received) > HEAD_LONGEST_BYTES:
            raise Ended("a head over 16 KB")
        left = deadline - time.monotonic()
        if left <= 0:
            raise Ended(f"no whole head in {wait_seconds:.0f} s")
        link.settimeout(left)
        try:
            chunk = link.recv(RECEIVE_BYTES)
        except socket.timeout:
            raise Ended(f"no whole head in {wait_seconds:.0f} s")
        if not chunk:
            raise Ended("the connection closed")
        received += chunk
    head, _, rest = received.partition(b"\r\n\r\n")
    return head, rest


def parse_head(head):
    """A head's first line, and its fields by lowercased name; a field given twice is joined with a
    comma, as HTTP allows. ValueError for a line that is not a field."""
    lines = head.decode("latin-1").split("\r\n")
    fields = {}
    for line in lines[1:]:
        name, colon, value = line.partition(":")
        # A space before the colon, or a line that starts with one, is not a field (RFC 9112).
        if not colon or not name or name != name.strip():
            raise ValueError(f"not a field: {line[:40]!r}")
        name = name.lower()
        value = value.strip()
        if name in fields:
            fields[name] = fields[name] + ", " + value
        else:
            fields[name] = value
    return lines[0], fields


def has_token(value, token):
    """Whether a comma-separated field, as Firefox's "Connection: keep-alive, Upgrade", holds a
    word, in any case."""
    if value is None:
        return False
    return token in [part.strip().lower() for part in value.split(",")]


def send_all(link, data):
    """Send every byte; False when the other end has gone."""
    try:
        link.sendall(data)
        return True
    except OSError:
        return False


def close_quietly(link):
    try:
        link.close()
    except OSError:
        pass


def respond(link, status, text, more_fields=()):
    """A short text answer, then the connection closes: the board's own `reply`, with its fields."""
    body = text.encode("utf-8")
    fields = [
        f"HTTP/1.1 {status} {STATUS_WORDS[status]}",
        "Content-Type: text/plain; charset=utf-8",
        f"Content-Length: {len(body)}",
        "Cache-Control: no-store",
        "Connection: close",
    ]
    fields.extend(more_fields)
    send_all(link, ("\r\n".join(fields) + "\r\n\r\n").encode("ascii") + body)


# ============================================================== the pages, from disk


def serve_page(link, kind, path, settings):
    """A view's address answers index.html and /assets/<path> the folder's file, with the head the
    board's pages thread writes, less its gzip; anything else 404, in the board's words. Returns the
    outcome for the log."""
    if kind == "view":
        file_path = asset_file(settings.pages, "index.html")
        missing = NO_SUCH_PAGE
    elif kind == "asset":
        file_path = asset_file(settings.pages, path[len(ASSETS_PREFIX):])
        missing = NO_SUCH_FILE
    else:
        file_path = None
        missing = NO_SUCH_PAGE
    body = None
    if file_path is not None:
        try:
            with open(file_path, "rb") as file:
                body = file.read()
        except OSError:
            body = None
    if body is None:
        respond(link, 404, missing)
        return "404"
    head = (
        "HTTP/1.1 200 OK\r\n"
        f"Content-Type: {content_type(file_path)}\r\n"
        f"Content-Length: {len(body)}\r\n"
        # Asked again at each load, so that a reload always shows the file as it is on disk now.
        "Cache-Control: no-cache\r\n"
        "Connection: close\r\n"
        "X-Content-Type-Options: nosniff\r\n"
        "\r\n"
    )
    if not send_all(link, head.encode("ascii") + body):
        return "200, the browser left before the end"
    return "200"


# ============================================================== the board's routes, relayed


def relay_download(link, target, settings):
    """GET /files/<path>, /pack?... or /console: the request sent on to the board, and its answer
    streamed back byte for byte, head and all, until the board closes the connection, as it does
    after each answer. Nothing is held whole: a pack can be hundreds of megabytes. Returns the
    outcome for the log."""
    try:
        board = socket.create_connection((settings.board_host, settings.board_port), timeout=CONNECT_WAIT_SECONDS)
    except OSError as error:
        respond(link, 502, f"the board at {settings.board_authority} did not answer: {error}")
        return f"502, the board did not answer: {error}"
    try:
        # The board's own address as the Host, so that its server takes the request as its own,
        # and no Origin, as a script's request has none.
        request = f"GET {target} HTTP/1.1\r\nHost: {settings.board_authority}\r\nConnection: close\r\n\r\n"
        if not send_all(board, request.encode("latin-1")):
            respond(link, 502, "the board closed the connection before the request went")
            return "502, the board closed the connection"
        board.settimeout(DOWNLOAD_WAIT_SECONDS)
        link.settimeout(DOWNLOAD_WAIT_SECONDS)
        status = None
        copied = 0
        while True:
            try:
                chunk = board.recv(RECEIVE_BYTES)
            except OSError as error:
                if copied == 0:
                    respond(link, 502, f"no answer from the board: {error}")
                    return f"502, no answer from the board: {error}"
                return f"{status} from the board, cut after {copied} bytes: {error}"
            if not chunk:
                break
            if status is None:
                # The first line of the board's answer, as "HTTP/1.1 200 OK", for the log.
                status = chunk.split(b"\r\n", 1)[0].decode("latin-1").partition(" ")[2]
            if not send_all(link, chunk):
                return f"{status} from the board, the browser left after {copied} bytes"
            copied += len(chunk)
        if copied == 0:
            respond(link, 502, "the board closed the connection without an answer")
            return "502, the board closed the connection without an answer"
        return f"{status} from the board, {copied} bytes"
    finally:
        close_quietly(board)


class BoardRefused(Exception):
    """The board's WebSocket did not open: why, in words."""


def open_board_websocket(settings):
    """This tool's own WebSocket to the board's /ws, opened as a script opens one, with no Origin:
    the board takes none, or its own, so a page served from this computer could not join it
    directly. Returns the connection and any bytes read past the board's answer."""
    try:
        board = socket.create_connection((settings.board_host, settings.board_port), timeout=CONNECT_WAIT_SECONDS)
    except OSError as error:
        raise BoardRefused(f"no connection to {settings.board_authority}: {error}")
    opened = False
    try:
        key = base64.b64encode(os.urandom(16)).decode("ascii")
        request = (
            f"GET {WEBSOCKET_PATH} HTTP/1.1\r\n"
            f"Host: {settings.board_authority}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n"
            "\r\n"
        )
        if not send_all(board, request.encode("ascii")):
            raise BoardRefused("the board closed the connection before the handshake went")
        try:
            head, rest = read_head(board, CONNECT_WAIT_SECONDS)
        except Ended as ended:
            # The board closes a handshake it refuses without a word: a fifth browser.
            raise BoardRefused(f"no answer to the handshake ({ended}): the board takes four browsers at most")
        except OSError as error:
            raise BoardRefused(f"the handshake failed: {error}")
        try:
            status_line, fields = parse_head(head)
        except ValueError as error:
            raise BoardRefused(f"an answer that is not HTTP: {error}")
        words = status_line.split(" ")
        if len(words) < 2 or words[1] != "101":
            raise BoardRefused(f"the board answered {status_line!r}")
        if fields.get("sec-websocket-accept") != accept_key(key):
            raise BoardRefused("the board's answer carried the wrong Sec-WebSocket-Accept")
        opened = True
        return board, rest
    finally:
        if not opened:
            close_quietly(board)


# ============================================================== the WebSocket relay


class SideLost(Exception):
    """A side's connection failed while this tool wrote to it: that side is gone."""

    def __init__(self, side):
        super().__init__(side)
        self.side = side


def receive_quietly(link):
    """What a connection has for us now; b"" when it has ended or failed."""
    try:
        return link.recv(RECEIVE_BYTES)
    except OSError:
        return b""


def await_close(link, reader):
    """After a close frame sent on a connection: wait up to CLOSE_WAIT_SECONDS for the answering
    close, or the connection's end, dropping any other frame, which has nowhere to go now."""
    deadline = time.monotonic() + CLOSE_WAIT_SECONDS
    while True:
        try:
            frame = reader.next_frame()
        except ProtocolError:
            return
        if frame is not None:
            if frame.opcode == OPCODE_CLOSE:
                return
            continue
        left = deadline - time.monotonic()
        if left <= 0:
            return
        try:
            readable, _, _ = select.select([link], [], [], left)
        except (OSError, ValueError):
            # Closed already: select takes no closed socket, and there is nothing left to wait for.
            return
        if not readable:
            return
        received = receive_quietly(link)
        if not received:
            return
        reader.feed(received)


class Relay:
    """One browser's WebSocket joined to its own WebSocket to the board, both already open.

    Every frame is copied to the other side as it came, the browser's masked afresh as a client's
    must be, but two kinds: a ping from the browser, which this answers as the browser's server
    (browsers send none; a script may), and a close, answered on its own side and passed on to the
    other, so that the two close together. A connection that ends without a close frame ends the
    other side's the same way, as a link that died. The board's pings reach the browser, whose own
    pongs come back to the board: the board's heartbeat hears the browser, not this tool."""

    def __init__(self, browser, board, browser_rest, board_rest):
        self.browser = browser
        self.board = board
        self.from_browser = FrameReader("browser", masked=True)
        self.from_board = FrameReader("board", masked=False)
        # Bytes that arrived with the handshakes are the first frames' beginnings.
        self.from_browser.feed(browser_rest)
        self.from_board.feed(board_rest)
        for link in (browser, board):
            # Each frame leaves at once rather than after the last one's acknowledgement (Nagle's
            # rule): a `stop` never waits.
            link.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            # A frame a side does not take in this long means the side is gone.
            link.settimeout(SEND_WAIT_SECONDS)

    def run(self):
        """Copy frames until either side ends, then close both; how it ended, in words."""
        try:
            return self.copy()
        except SideLost as lost:
            return f"the {lost.side}'s connection failed; the other was dropped with it"
        except ProtocolError as error:
            # The side that broke the protocol is told why (section 7.1.7), then both end.
            payload = error.code.to_bytes(2, "big")
            if error.side == "browser":
                send_all(self.browser, encode_frame(OPCODE_CLOSE, payload))
            else:
                send_all(self.board, encode_frame(OPCODE_CLOSE, payload, masked=True))
            return f"the {error.side} broke the WebSocket protocol ({error.reason}); both closed"
        finally:
            close_quietly(self.browser)
            close_quietly(self.board)

    def copy(self):
        while True:
            ending = self.pass_on_waiting_frames()
            if ending is not None:
                return ending
            # Waits, with no time limit, until either side has bytes: the board pings every
            # 500 ms, and a page's own watchdog closes a socket that has gone quiet.
            readable, _, _ = select.select([self.browser, self.board], [], [])
            # The browser's bytes first: its `stop` goes ahead of anything the board sends.
            if self.browser in readable:
                received = receive_quietly(self.browser)
                if not received:
                    return "the browser's connection ended without a close; the board's was dropped with it"
                self.from_browser.feed(received)
            if self.board in readable:
                received = receive_quietly(self.board)
                if not received:
                    return "the board's connection ended without a close; the browser's was dropped with it"
                self.from_board.feed(received)

    def pass_on_waiting_frames(self):
        """Every whole frame received so far passed on, the browser's first; how it ended, when a
        close came, else None."""
        while True:
            frame = self.from_browser.next_frame()
            if frame is None:
                break
            ending = self.take_from_browser(frame)
            if ending is not None:
                return ending
        while True:
            frame = self.from_board.next_frame()
            if frame is None:
                break
            ending = self.take_from_board(frame)
            if ending is not None:
                return ending
        return None

    def take_from_browser(self, frame):
        if frame.opcode == OPCODE_PING:
            # The browser's server answers its pings (section 5.5.2).
            self.to_browser(OPCODE_PONG, frame.payload)
            return None
        if frame.opcode == OPCODE_CLOSE:
            # Answered, and the browser's connection closed at once, as a server closes it; then
            # the board's side closed with the browser's own code, and its answer awaited.
            send_all(self.browser, encode_frame(OPCODE_CLOSE, close_answer(frame.payload)))
            close_quietly(self.browser)
            send_all(self.board, encode_frame(OPCODE_CLOSE, close_to_pass_on(frame.payload), masked=True))
            await_close(self.board, self.from_board)
            return f"the browser closed {describe_close(frame.payload)}; so did the board's side"
        # A line, a piece of one, or a pong answering one of the board's pings.
        self.to_board(frame.opcode, frame.payload, frame.final)
        return None

    def take_from_board(self, frame):
        if frame.opcode == OPCODE_CLOSE:
            # Answered on the board's side, then passed on to the browser, whose answer is awaited
            # before its connection closes, as a server closes it.
            send_all(self.board, encode_frame(OPCODE_CLOSE, close_answer(frame.payload), masked=True))
            send_all(self.browser, encode_frame(OPCODE_CLOSE, close_to_pass_on(frame.payload)))
            await_close(self.browser, self.from_browser)
            return f"the board closed {describe_close(frame.payload)}; so did the browser's side"
        # A line, a piece of one, or a ping, which the browser answers below its page's scripts.
        self.to_browser(frame.opcode, frame.payload, frame.final)
        return None

    def to_browser(self, opcode, payload, final=True):
        """A frame to the browser, plain, as a server's are."""
        if not send_all(self.browser, encode_frame(opcode, payload, final)):
            raise SideLost("browser")

    def to_board(self, opcode, payload, final=True):
        """A frame to the board, masked, as a client's must be (section 5.3)."""
        if not send_all(self.board, encode_frame(opcode, payload, final, masked=True)):
            raise SideLost("board")


def handshake_problem(fields):
    """What is wrong with a browser's WebSocket handshake, as (status, words, more fields), or
    None. Extensions and subprotocols offered are left unanswered, so none is agreed."""
    if not has_token(fields.get("upgrade"), "websocket") or not has_token(fields.get("connection"), "upgrade"):
        return 400, "/ws is the WebSocket: it takes Upgrade: websocket and Connection: Upgrade", []
    if fields.get("sec-websocket-version") != "13":
        return 426, "WebSocket version 13 only", ["Sec-WebSocket-Version: 13"]
    if not key_is_valid(fields.get("sec-websocket-key", "")):
        return 400, "a Sec-WebSocket-Key of 16 bytes in base64 is needed", []
    return None


def serve_websocket(link, fields, rest, settings):
    """A browser's WebSocket: checked, then joined to its own WebSocket to the board, opened first."""
    problem = handshake_problem(fields)
    if problem is not None:
        status, words, more_fields = problem
        respond(link, status, words, more_fields)
        return f"{status}, {words}"
    if not origin_is_allowed(fields.get("origin"), fields["host"]):
        respond(link, 403, "a page from another site may not drive the stand")
        return f"403, refused to a page from {fields.get('origin')}"
    number = settings.next_browser()
    try:
        board, board_rest = open_board_websocket(settings)
    except BoardRefused as refused:
        respond(link, 502, f"the board's WebSocket did not open: {refused}")
        return f"502, browser {number} not joined: {refused}"
    answer = (
        "HTTP/1.1 101 Switching Protocols\r\n"
        "Upgrade: websocket\r\n"
        "Connection: Upgrade\r\n"
        f"Sec-WebSocket-Accept: {accept_key(fields['sec-websocket-key'])}\r\n"
        "\r\n"
    )
    if not send_all(link, answer.encode("ascii")):
        close_quietly(board)
        return f"browser {number} left before its WebSocket opened"
    log(f"browser {number} joined, with its own WebSocket to the board")
    return f"browser {number} left: {Relay(link, board, rest, board_rest).run()}"


# ============================================================== the server


class Settings:
    """What every connection needs: the pages folder, the board's address, the browsers' count."""

    def __init__(self, pages, board_host, board_port, port):
        self.pages = pages
        self.board_host = board_host
        self.board_port = board_port
        self.port = port
        # The Host field for the board: the address alone on HTTP's own port, as a browser has it.
        self.board_authority = board_host if board_port == 80 else f"{board_host}:{board_port}"
        self.browsers_lock = threading.Lock()
        self.browsers_counted = 0

    def next_browser(self):
        """A number for the log, one per WebSocket, from 1."""
        with self.browsers_lock:
            self.browsers_counted += 1
            return self.browsers_counted


def serve_connection(link, settings):
    """One connection: one request, answered, then closed, as the board answers each; or a
    WebSocket, relayed until it ends."""
    try:
        head, rest = read_head(link, HEAD_WAIT_SECONDS)
    except (Ended, OSError):
        # A spare connection a browser opened ahead and never used: nothing to answer.
        return
    # Reading the head left its own shrinking wait on the connection: answers get a whole one.
    link.settimeout(SEND_WAIT_SECONDS)
    try:
        request_line, fields = parse_head(head)
        method, target, version = request_line.split(" ")
    except ValueError:
        respond(link, 400, "not an HTTP request")
        return
    if not version.startswith("HTTP/1.") or not target.startswith("/"):
        respond(link, 400, "an HTTP/1 request for a path is needed")
        return
    # Browsers %-encode everything else, and the target goes into a request to the board as it
    # is: a control character there, a lone line feed above all, could write a field of its own.
    if not all("!" <= character <= "~" for character in target):
        respond(link, 400, "a path of printable ASCII is needed")
        return
    if not host_is_loopback(fields.get("host")):
        respond(link, 403, "this tool answers only to 127.0.0.1, localhost and [::1]")
        log(f"{method} {target}: 403, asked for as {fields.get('host')}")
        return
    if method != "GET":
        # The board's routes are all GET.
        respond(link, 405, "GET only, as on the board", ["Allow: GET"])
        log(f"{method} {target}: 405")
        return
    path = target.split("?", 1)[0]
    kind = route(path)
    if kind == "websocket":
        outcome = serve_websocket(link, fields, rest, settings)
    elif kind == "board":
        outcome = relay_download(link, target, settings)
    else:
        outcome = serve_page(link, kind, path, settings)
    log(f"GET {target}: {outcome}")


class Connection(socketserver.BaseRequestHandler):
    """One connection from a browser, on its own thread."""

    def handle(self):
        try:
            serve_connection(self.request, self.server.settings)
        except Exception:
            # One connection's failure, a bug included, must not end the tool: it is printed,
            # and the connection closes.
            log("a connection failed:\n" + traceback.format_exc().rstrip())


class Server(socketserver.ThreadingTCPServer):
    """A thread per connection, so that a WebSocket held open never holds up a page's load."""

    # The port can be taken again at once when the tool restarts.
    allow_reuse_address = True
    # Ctrl-C ends the tool without waiting for the WebSockets still open, and closing the server
    # does not wait for their threads either.
    daemon_threads = True
    block_on_close = False
    # A browser opens several connections at once to load a page.
    request_queue_size = 32

    def __init__(self, settings):
        self.settings = settings
        super().__init__((LISTEN_ADDRESS, settings.port), Connection)


def board_address(text):
    """--board's value: the board's address, with ":<port>" for one not on port 80."""
    host, colon, port = text.rpartition(":")
    if not colon:
        return text, 80
    if not host or not port.isdigit() or not 0 < int(port) < 65536:
        raise argparse.ArgumentTypeError(f"{text!r}: an address, or address:port")
    return host, int(port)


def main():
    parser = argparse.ArgumentParser(
        prog="tools/pages.py", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--board", type=board_address, default=DEFAULT_BOARD, metavar="ADDRESS",
                        help=f"the stand's address on its Wi-Fi (default {DEFAULT_BOARD}); address:port for one "
                             "not on port 80, as the self-test's fake board")
    parser.add_argument("--port", type=int, default=DEFAULT_PORT, metavar="PORT",
                        help=f"the port on 127.0.0.1 to serve on (default {DEFAULT_PORT}; 0 takes a free one)")
    parser.add_argument("--pages", default=DEFAULT_PAGES, metavar="FOLDER",
                        help="the pages folder (default: firmware/pages in this tool's repository)")
    arguments = parser.parse_args()
    pages = os.path.abspath(arguments.pages)
    if not os.path.isdir(pages):
        parser.error(f"no pages folder at {arguments.pages}: run from the repository's root, or give --pages")
    if not 0 <= arguments.port < 65536:
        parser.error(f"--port {arguments.port}: a port is 0 to 65535")
    board_host, board_port = arguments.board
    settings = Settings(pages, board_host, board_port, arguments.port)
    try:
        server = Server(settings)
    except OSError as error:
        sys.exit(f"pages.py: port {arguments.port} on {LISTEN_ADDRESS} is not free: {error}")
    # The port taken, which --port 0 leaves to the system.
    port = server.server_address[1]
    # The folder as seen from here, firmware/pages when run from the repository's root; in full
    # when it is not under the folder the tool runs from.
    shown = os.path.relpath(pages)
    if shown.startswith(".."):
        shown = pages
    if not os.path.isfile(os.path.join(pages, "index.html")):
        log(f"no index.html in {shown} yet: the views answer 404 until there is one")
    log(f"the pages from {shown} at http://{LISTEN_ADDRESS}:{port}/ ; /ws, /files/, /pack and "
        f"/console relayed to the board at {settings.board_authority}. Ctrl-C stops.")

    # `kill`, as Ctrl-C: the same ending, the same last line.
    def stop_on_signal(number, frame):
        raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, stop_on_signal)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        log("stopped: every relayed WebSocket closes with this tool, as a closed browser's would")
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
