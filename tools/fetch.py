#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Copy one experiment's folder off the stand over USB, a file at a time, with `file get`.

    tools/fetch.py <port> --list                                     # the card's experiments, oldest first
    tools/fetch.py <port> 2026-12-06_1510_p08a                        # into ./2026-12-06_1510_p08a/
    tools/fetch.py <port> 2026-12-06_1510_p08a runs                   # into runs/2026-12-06_1510_p08a/
    tools/fetch.py <port> 2026-12-06_1510_p08a runs --log fetch.log   # every console line also into a file

The folder comes as the card holds it (protocol.md, "Data files"), ready for tools/analyze.py:
first its top files, README.txt, index.csv, config.json, telemetry.csv, points.csv, events.csv,
health.csv and results.json, then every recording index.csv names, each into its own place under audio/ or
vibration/. The experiments page's ZIP over the stand's Wi-Fi is several times faster
(doc/operator.md); this is the way without the radio: on the bench, a 68 MB experiment came in 9
minutes, its restarts included.

**Run it again after anything stopped it.** A file is asked for only when it is not here whole,
and whole means the size the board's `file_end` gave when it came, which this tool keeps in
`<parent>/<id>.fetched`: never its existence alone, as a save cut part-way leaves a short file
under the right name. The record lies beside the folder, not in it, so that the folder holds the
card's files alone: the analyzer counts every file in it against results.json's `card_bytes`.
Delete a file to have it fetched again, as after a `report id=<id>` that wrote results.json anew.

**Many files to an attach.** Opening the port restarts the board (console.py), and the card can
be read only once it has mounted and the boot's zero of the load cell has ended, about 11 s on:
until then `file get` answers `busy`, and is asked again every second, for 30 s at most. Twelve
files go to an attach, a few minutes of transfer to each restart; a file that fails, cut or
interrupted by a restart, is asked for once more, in a later attach, after the rest. Attach
between experiments: the restart interrupts one that runs.

**Then the check**: every top file and every file index.csv names must be here whole, or the tool
names what is missing and exits with 1. Two may be absent from the card. results.json: a run's
end without the internal RAM a report takes leaves it unwritten, and `report id=<id>` on the
console writes it, after which a run of this tool again fetches it. health.csv: the board records
it from firmware 0.2 on, so an older run has none. One the card has and that did not come whole is
missing like any other file.

It speaks through console.py's Console, its `file get` checked piece by piece and by its CRC-32,
and so reaches only a board on this repository's devices.list, held through garden's portlock for
the whole fetch; pyserial is needed where a port is opened. Linux, as console.py. The fetching
needs no port: tools/test_fetch.py runs it on a fake board.
"""
import argparse
import contextlib
import csv
import os
import re
import sys
import time

# This directory's console.py, found whichever way this file was started: `python3 -I` leaves
# the script's own directory off sys.path.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import console  # noqa: E402  (this directory's, found once the path is set)

# protocol.md, "Data files": the files at the top of an experiment's folder, in the order asked
# for. index.csv comes early, as it names the recordings; results.json last, as the run writes it
# last, and a run's end without the RAM for it leaves it to `report id=<id>`. health.csv is counted
# in results.json's `card_bytes` like the rest, so a folder without it reads as one the report
# disagrees with.
TOP_FILES = ("README.txt", "index.csv", "config.json", "telemetry.csv", "points.csv", "events.csv",
             "health.csv", "results.json")
RESULTS_JSON = "results.json"
HEALTH_CSV = "health.csv"
# **The top files a folder may lack**, when the card answers that it has none: results.json, which
# `report id=<id>` writes later, and health.csv, which a run before firmware 0.2 never had.
MAY_BE_ABSENT = (RESULTS_JSON, HEALTH_CSV)
# The folders of an experiment's recordings, which index.csv's `file` column names.
RECORDING_FOLDERS = ("audio", "vibration")
# A recording's own name: the board's are letters, digits, `_` and `.wav`. Nothing that could
# climb out of the folder (`..`), or split the console's line (a space), is asked for.
RECORDING_NAME = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.-]*")
# An experiment's id: `<YYYY-MM-DD>_<HHMM>_<name>`, the name letters, digits, `-` and `_`
# (protocol.md, `experiment set`; a dry run's starts `dry_`). Nothing else reaches the console's
# line or the folder's name.
EXPERIMENT_ID = re.compile(r"\d{4}-\d{2}-\d{2}_\d{4}_[A-Za-z0-9_-]+")
# Files asked for in one attach, as on the bench. Each attach restarts the board: about 11 s until
# its card can be read, some 15 s an attach with the port's open and close; twelve recordings of
# 10 s, 17 MB, came in under two minutes, so the restarts cost about an eighth of the time, and a
# port or console that wedges costs one attach.
FILES_PER_ATTACH = 12
# A file that fails is asked for once more, in a later attach: two rounds in all.
ROUNDS = 2
# `busy`: the card still mounting after the attach's restart, or the boot's zero of the load cell
# running (firmware, console.rs's card_busy), together about 11 s. Asked again this often, for this
# long at most, well past the boot; a `busy` that lasts longer stops the fetch, in the board's own
# words, which say what holds the card: a recording, a listen or a report asked for over the Wi-Fi.
BUSY_PAUSE_SECONDS = 1.0
BUSY_WAIT_SECONDS = 30.0
# Answers that hold for every file, not the one asked for: the fetch stops at once on them.
STOPPING_CODES = ("experiment_running", "no_card")
# Files named in a line about missing ones; the rest are counted.
NAMES_SHOWN = 10
# `experiment list`'s columns, in the order shown, from its `item experiment` lines.
LIST_COLUMNS = ("id", "kind", "state", "propeller", "base", "dry_run", "report")


class Stop(Exception):
    """The fetch cannot go on, in words: the card held for long, or no card."""


class Stand(console.Console):
    """**console.py's Console, its lines kept rather than printed**: this tool prints its own
    progress, a line a file, and reads the board's answers from what the Console heard. --log
    still gets every line, host-stamped, as console.py's does.

    A subclass: `class Stand(console.Console)` takes every method of Console and replaces `say`
    alone, which the reader thread and the commands call for each line and note."""

    def __init__(self, link, log_path, mute_after=None, into=None):
        # Set before Console's own __init__, whose last act starts the reader thread that fills it.
        self.heard = []
        # `super()` is Console: its __init__ opens the log, the queues and the locks, and starts
        # the reader.
        super().__init__(link, log_path, mute_after, into)

    def say(self, words):
        # print_lock, Console's own: the reader thread and this one both say things.
        with self.print_lock:
            self.heard.append(words)
            if self.log:
                self.log.write(f"{console.stamp()} {words}\n")
                self.log.flush()

    def take_heard(self):
        """The lines heard since the last call, and a fresh list for the next."""
        with self.print_lock:
            lines = self.heard
            self.heard = []
        return lines


@contextlib.contextmanager
def attached(port, log_path):
    """**One attach**: garden's check of the port, the board's lock, the port opened (which
    restarts the board), `hello` and the time, and at the end `stop`, `disarm` and the port closed.

    `@contextlib.contextmanager` turns this generator into what a `with` statement takes: the code
    before `yield` runs on the way in, the `with` block's body at the `yield`, and the `finally`
    on the way out, whatever ended the body."""
    # This directory's portlock.py, loaded here and not at the top, as console.py loads it: it
    # loads garden's when imported, which the tests have no need of.
    import portlock  # noqa: E402

    # Asked again at every attach, just before the open: the answer is good only for its moment.
    # Within this process the claim shares the lock main() already holds.
    holder = portlock.claim(port)
    try:
        stand = Stand.open(port, log_path)
        try:
            stand.greet()
            yield stand
        finally:
            # `stop` and `disarm`, then the port closed: the motor never outlives the attach.
            stand.close()
    finally:
        holder.close()


def refusal(heard, word):
    """**The board's refusal of a command**, from the lines heard while it waited: the code and
    the text of its last `error <word> code=<code> text=<words>` line; (None, None) for none."""
    code = None
    text = None
    for line in heard:
        words = line.split()
        if len(words) < 3 or words[0] != "error" or words[1] != word:
            continue
        fields = console.fields_of(words[2:])
        code = fields.get("code")
        # `text` is the line's last field and alone holds spaces: everything after `text=`.
        start = line.find(" text=")
        text = line[start + len(" text="):] if start >= 0 else None
    return code, text


def ask(stand, line, into=None):
    """**A command, asked again while the board answers it `busy`**, every BUSY_PAUSE_SECONDS for
    BUSY_WAIT_SECONDS at most. Answers whether it was answered `ok` (for a `file get`, whether the
    file also came whole and was saved into `into`), and the lines heard while it was asked.

    Raises Stop on a `busy` that lasts, and on an answer that holds for every file
    (STOPPING_CODES)."""
    word = line.split()[0]
    deadline = time.monotonic() + BUSY_WAIT_SECONDS
    while True:
        # What came before this command is not its answer.
        stand.take_heard()
        # Where Console saves a good `file get`: read when the file's `file_end` comes.
        stand.into = into
        answered = stand.command(line)
        heard = stand.take_heard()
        if answered:
            return True, heard
        code, text = refusal(heard, word)
        if code in STOPPING_CODES:
            raise Stop(f"the board answered {line} with {code}: {text}")
        if code != "busy":
            return False, heard
        if time.monotonic() >= deadline:
            # The board's words say what holds the card; this tool adds only what to do.
            raise Stop(f"the board answered {line} busy for {BUSY_WAIT_SECONDS:.0f} s: {text}. Run this again "
                       "once that has ended")
        time.sleep(BUSY_PAUSE_SECONDS)


def failure_words(heard):
    """**Why a command failed**, from the lines heard while it waited, the file's path left out,
    as the progress line names the file: the board's `error` line when it refused; else the
    verdict console.py gave the `file get`'s pieces, `[file get <path> failed: <why>]`; else
    console.py's last note, as `[no reply to ...]`."""
    error = None
    verdict = None
    note = None
    for line in heard:
        if line.startswith("error "):
            error = line
            continue
        if line.startswith("[file get ") and " failed: " in line:
            # `rstrip`, not `strip`: the verdict's own words may hold a `[`.
            verdict = line[line.index(" failed: ") + len(" failed: "):].rstrip("]")
            continue
        if line.startswith("["):
            note = line.strip("[]")
    if error is not None:
        return error
    if verdict is not None:
        return verdict
    if note is not None:
        return note
    return "no answer"


class Record:
    """**What came whole**: each file's size as the board's `file_end` gave it, by its path in
    the folder, in `<parent>/<id>.fetched`, a CSV file of `file,bytes`.

    A file is whole when it is in the record and its size on the disk is the recorded one. The
    record is written again after each file, through `<record>.new` and a rename, so that a run
    stopped at any moment leaves the record as it was or with that file in it, never cut."""

    def __init__(self, path, folder):
        self.path = path
        self.folder = folder
        self.sizes = {}
        try:
            with open(path, encoding="ascii", newline="") as file:
                for row in csv.DictReader(file):
                    name = row.get("file") or ""
                    size = row.get("bytes") or ""
                    # A row that does not read is no file whole: it is fetched again.
                    if name and size.isdigit():
                        self.sizes[name] = int(size)
        except FileNotFoundError:
            # The first run: nothing is whole yet.
            pass
        except (OSError, UnicodeDecodeError, csv.Error):
            # A record that does not read keeps nothing: every file is fetched again.
            self.sizes = {}

    def local(self, name):
        """A file's path on this computer, from its path in the folder, `/` between."""
        return os.path.join(self.folder, *name.split("/"))

    def whole(self, name):
        size = self.sizes.get(name)
        if size is None:
            return False
        try:
            return os.path.getsize(self.local(name)) == size
        except OSError:
            # Deleted since: fetched again.
            return False

    def bytes(self, name):
        return self.sizes.get(name, 0)

    def keep(self, name, size):
        self.sizes[name] = size
        draft = self.path + ".new"
        with open(draft, "w", encoding="ascii", newline="") as file:
            writer = csv.writer(file, lineterminator="\n")
            writer.writerow(("file", "bytes"))
            for each in sorted(self.sizes):
                writer.writerow((each, self.sizes[each]))
        # os.replace renames over an existing file in one step, on every system.
        os.replace(draft, self.path)


def recordings_named(index_path):
    """**The recordings index.csv names**, by their paths in the folder, sorted, each once (the
    silences' files are named on several rows), and the problems found reading it, in words."""
    names = set()
    problems = []
    try:
        with open(index_path, encoding="ascii", newline="") as file:
            reader = csv.DictReader(file)
            if reader.fieldnames is None or "file" not in reader.fieldnames:
                return [], ["index.csv has no `file` column, so the recordings it names are not known"]
            for row in reader:
                name = (row.get("file") or "").strip()
                # A row that names no file names nothing to fetch; the analyzer says so.
                if not name:
                    continue
                parts = name.split("/")
                if len(parts) != 2 or parts[0] not in RECORDING_FOLDERS or not RECORDING_NAME.fullmatch(parts[1]):
                    problems.append(f"index.csv names {name}, which is no recording under audio/ or vibration/: "
                                    "not fetched")
                    continue
                names.add(name)
    except (OSError, UnicodeDecodeError, csv.Error) as error:
        return [], [f"index.csv could not be read: {error}"]
    return sorted(names), problems


def names_shown(names):
    """The first few of a list of files, for a line: the rest counted."""
    shown = ", ".join(names[:NAMES_SHOWN])
    if len(names) > NAMES_SHOWN:
        shown += f" and {len(names) - NAMES_SHOWN} more"
    return shown


def fetch_files(attach, record, identifier, names, counter):
    """**Each of these files not whole here**, FILES_PER_ATTACH to an attach, a file that failed
    asked for once more after the rest. Answers the names the board does not have (`not_found`).

    `counter` is [done, of], the files of the whole fetch, for the progress lines."""
    absent = []
    waiting = [name for name in names if not record.whole(name)]
    for round_number in range(ROUNDS):
        if not waiting:
            break
        if round_number > 0:
            print(f"asking again for the {console.counted(len(waiting), 'file', 'files')} that failed", flush=True)
        failed = []
        for start in range(0, len(waiting), FILES_PER_ATTACH):
            batch = waiting[start:start + FILES_PER_ATTACH]
            print("attaching: the board restarts, and its card is read once mounted, about 11 s on", flush=True)
            with attach() as stand:
                for name in batch:
                    local = record.local(name)
                    answered, heard = ask(stand, f"file get path=experiments/{identifier}/{name}",
                                          into=os.path.dirname(local))
                    if answered:
                        # The receipt holds what came, whole and checked: its size is the board's.
                        with stand.receipt_lock:
                            size = len(stand.receipt.data)
                        record.keep(name, size)
                        counter[0] += 1
                        print(f"{counter[0]:4d} of {counter[1]}  {name}  {size:,} bytes", flush=True)
                        continue
                    code, text = refusal(heard, "file")
                    if code == "not_found":
                        absent.append(name)
                        counter[0] += 1
                        print(f"{counter[0]:4d} of {counter[1]}  {name}  not on the card", flush=True)
                        continue
                    failed.append(name)
                    print(f"        {name}  failed: {failure_words(heard)}", flush=True)
        waiting = failed
    return absent


def fetch_experiment(attach, identifier, parent):
    """**One experiment's folder into `<parent>/<id>/`**, then the check. Answers the exit status:
    0 when every file is here whole, results.json and health.csv allowed to be absent from the
    card, and 1 otherwise. A folder nothing came into is taken away again, as for an id the card does not
    have, so that an empty folder never reads as an experiment fetched."""
    folder = os.path.join(parent, identifier)
    record = Record(os.path.join(parent, identifier + ".fetched"), folder)
    # `try` and `finally`: the empty folder goes whatever ended the fetch, Ctrl-C included.
    try:
        try:
            os.makedirs(folder, exist_ok=True)
            return fetch_and_check(attach, record, identifier, folder)
        except Stop as stop:
            print(f"stopped: {stop}", flush=True)
        except OSError as error:
            # The port lost, or this computer's disk: what came whole is kept and recorded.
            print(f"stopped: {error}", flush=True)
        print(f"What came whole is kept in {folder}: run this again for the rest.", flush=True)
        return 1
    finally:
        remove_if_empty(folder)


def remove_if_empty(folder):
    """The folder taken away when it holds nothing. os.rmdir removes an empty folder alone: one
    that holds anything, or is not there, raises OSError and is left as it is."""
    try:
        os.rmdir(folder)
    except OSError:
        pass


def fetch_and_check(attach, record, identifier, folder):
    """fetch_experiment's body, which may raise Stop or OSError: the top files, the recordings
    index.csv names, then the check."""
    index_path = record.local("index.csv")
    # When index.csv is here already, the recordings are known before anything is asked for, and
    # a run with nothing left to fetch attaches not at all: the board is not restarted for nothing.
    recordings = []
    if record.whole("index.csv"):
        # Its problems are said once, after the fetch, from the index.csv the fetch leaves.
        recordings, _ = recordings_named(index_path)
    counter = [0, sum(1 for name in TOP_FILES + tuple(recordings) if not record.whole(name))]
    if counter[1] == 0:
        print(f"{folder}: every file is here whole already", flush=True)
    # The top files in an attach of their own: the recordings are known only once index.csv is
    # here whole. Filling the rest of that attach with recordings would save one restart, some
    # 15 s of a first fetch's minutes, for a list that grows while it is worked through.
    absent = fetch_files(attach, record, identifier, TOP_FILES, counter)
    if all(name in absent for name in TOP_FILES):
        print(f"The card has no experiment {identifier}: --list lists those it has.", flush=True)
        return 1
    if "index.csv" in absent:
        print(f"The card's {identifier} has no index.csv, so the recordings it holds are not known.", flush=True)
        return 1
    if not record.whole("index.csv"):
        print("index.csv did not come, so the recordings it names are not known: run this again.", flush=True)
        return 1
    recordings, problems = recordings_named(index_path)
    counter[1] = counter[0] + sum(1 for name in recordings if not record.whole(name))
    absent += fetch_files(attach, record, identifier, recordings, counter)

    # The check: every file the folder must hold, here whole. results.json and health.csv are let off
    # only when the card answered that it has none: one the card has and that did not come is missing
    # like any other.
    missing = []
    for name in TOP_FILES + tuple(recordings):
        if record.whole(name):
            continue
        if name in MAY_BE_ABSENT and name in absent:
            continue
        missing.append(name)
    for problem in problems:
        print(problem, flush=True)
    if RESULTS_JSON in absent:
        print("results.json is not on the card: the run's end did not write it, as it does without the "
              f"internal RAM a report takes. `report id={identifier}` on the console writes it; then run "
              "this again to fetch it. The analyzer reads the folder without it.", flush=True)
    if HEALTH_CSV in absent:
        print("health.csv is not on the card: the board records it from firmware 0.2 on, so an older run has "
              "none. The analyzer reads the folder without it.", flush=True)
    not_on_card = [name for name in missing if name in absent]
    not_whole = [name for name in missing if name not in absent]
    if not_on_card:
        print(f"{folder}: MISSING {console.counted(len(not_on_card), 'file', 'files')} the folder must hold and "
              f"the card does not have: {names_shown(not_on_card)}", flush=True)
    if not_whole:
        print(f"{folder}: MISSING {console.counted(len(not_whole), 'file', 'files')} that did not come whole: "
              f"{names_shown(not_whole)}; run this again for them", flush=True)
    if missing:
        return 1
    if problems:
        return 1
    present = [name for name in TOP_FILES + tuple(recordings) if record.whole(name)]
    total = sum(record.bytes(name) for name in present)
    # Whole, or whole but for the files the card does not have, said above.
    state = "whole"
    lacking = [name for name in MAY_BE_ABSENT if name in absent]
    if lacking:
        state = "whole but for " + " and ".join(lacking)
    print(f"{folder}: {state}, {console.counted(len(present), 'file', 'files')} of {total:,} bytes, "
          f"{console.counted(len(recordings), 'recording', 'recordings')} as index.csv names them", flush=True)
    return 0


def list_experiments(attach):
    """**The board's `experiment list`**, a row an experiment, oldest first. Answers the exit
    status: 0 when the board answered, 1 otherwise."""
    try:
        with attach() as stand:
            answered, heard = ask(stand, "experiment list")
    except (Stop, OSError) as error:
        print(f"stopped: {error}", flush=True)
        return 1
    if not answered:
        print(f"experiment list was not answered: {failure_words(heard)}", flush=True)
        return 1
    rows = []
    for line in heard:
        words = line.split()
        if len(words) < 2 or words[0] != "item" or words[1] != "experiment":
            continue
        fields = console.fields_of(words[2:])
        rows.append([fields.get(column, "-") for column in LIST_COLUMNS])
    if not rows:
        print("The card holds no experiment.", flush=True)
        return 0
    heading = [column.replace("_", " ") for column in LIST_COLUMNS]
    widths = [max(len(row[place]) for row in rows + [heading]) for place in range(len(LIST_COLUMNS))]
    for row in [heading] + rows:
        print("  ".join(cell.ljust(width) for cell, width in zip(row, widths)).rstrip(), flush=True)
    return 0


def main():
    parser = argparse.ArgumentParser(description="Copy one experiment's folder off the stand over USB.")
    parser.add_argument("port", help="the board's /dev/serial/by-id/... path")
    parser.add_argument("experiment", nargs="?", help="the experiment's id, <YYYY-MM-DD>_<HHMM>_<name>")
    parser.add_argument("parent", nargs="?", default=".",
                        help="the folder to fetch it into, as <parent>/<id>/: the current folder unless given")
    parser.add_argument("--list", action="store_true", help="list the card's experiments, and fetch nothing")
    parser.add_argument("--log", help="also append every console line to this file, host-stamped")
    # Intermixed: the options may come anywhere among the words, `--log x <id>` too. Plain
    # parse_args() takes the optional positionals only up to the first option, before Python 3.12.
    arguments = parser.parse_intermixed_args()

    if not arguments.list and arguments.experiment is None:
        parser.error("name an experiment's id, or give --list")
    if arguments.list and arguments.experiment is not None:
        parser.error("--list fetches nothing: give it the port alone")
    if arguments.experiment is not None and not EXPERIMENT_ID.fullmatch(arguments.experiment):
        parser.error(f"{arguments.experiment} is no experiment's id, <YYYY-MM-DD>_<HHMM>_<name>: --list lists them")
    if console.serial is None:
        raise SystemExit("fetch.py: pyserial is missing (python3 -m pip install pyserial, or the system's "
                         "python3-serial); the port was not opened.")

    import portlock  # noqa: E402  (this directory's, as in attached())

    # The board held for the whole fetch, between its attaches too, so that no other tool takes
    # the port while this one waits for the next.
    with portlock.claim(arguments.port):
        # A lambda: attach() makes a new attach each time it is called.
        attach = lambda: attached(arguments.port, arguments.log)  # noqa: E731
        try:
            if arguments.list:
                status = list_experiments(attach)
            else:
                status = fetch_experiment(attach, arguments.experiment, arguments.parent)
        except KeyboardInterrupt:
            # The attach's own `finally` has stopped the motor and closed the port by now.
            print("\nstopped: what came whole is kept; run this again for the rest.", flush=True)
            status = 1
    sys.exit(status)


if __name__ == "__main__":
    main()
