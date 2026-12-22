# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**The board's health over a run** (doc/analysis.md, "The board's health"; doc/protocol.md, "The
board's health").

From firmware 0.2 on, the board reads its own health once a second -- how busy its core was,
its internal RAM free now and the least since boot, its PSRAM free, and its chip's temperature --
and an experiment keeps every second's in health.csv. From firmware 0.7 on the board runs two
cores: the load is then the busier core's, and each core's own follows in two columns of their
own, appended ([`CORE_COLUMNS`]). This module reads that file, sums it up and writes the report's
section on it; tools/analyze.py calls it and places what it gives:

- [`examine`]: health.csv read and checked, a malformed line a problem with the folder, and summed
  up, the outcome's `health`; an experiment without the file, as every one before firmware 0.2,
  gets [`MISSING_WORDS`] and nothing else;
- [`summary_columns`]: experiments.csv's columns, appended after the others, and
  [`core_summary_columns`], each core's, appended after every other;
- [`document`]: analysis.json's `health`;
- [`markdown`]: the report's section, "Board health", after the experiment's "Files": a chart of
  the four values over the run, each core's load in the CPU's panel where the file has them, a
  table of each value's least, greatest and mean, and the flags in plain words.

**The flags** ([`flags_of`]): the internal RAM's lowest under 48 KB, the least the board's report
is begun with at a run's end (firmware/src/report.rs), or under 32 KB; the core, or the busier of
two, over 90 % busy for more than a second, each row's load covering the time since the row before
it; the chip over 70 °C.

Nothing here imports the analyzer, which is the program: the analyzer hands in its experiment, as
read, and its own writers of Markdown and charts ([`Writers`]), so that the section reads and looks
as the rest of the report.
"""
import csv
import dataclasses
import io
import math
import re

import matplotlib
from matplotlib import pyplot
from matplotlib.lines import Line2D
from matplotlib.patches import Patch

# --- health.csv (doc/protocol.md, "The board's health") ---------------------------------------------

#: The file, in the experiment's folder.
HEALTH_CSV = "health.csv"
#: **Its columns**, the crate's `HealthRow::COLUMNS` but the last two: the time the values were
#: read, then the five values, whose names the status line's last fields carry too. Every file has
#: them.
COLUMNS = ("time_us", "cpu_percent", "internal_free_kb", "internal_min_kb", "psram_free_kb", "chip_c")
#: **Each core's load**, the crate's last two columns, from firmware 0.7 on, which runs two cores:
#: core 0 the system's, core 1 the measurement's. A file of an earlier firmware, one core's, has
#: neither, and reads as it always did: its rows have no such values, not empty ones. With them,
#: `cpu_percent` is the busier core's.
CORE_COLUMNS = ("cpu0_percent", "cpu1_percent")
#: **The first firmware with two cores**, as `<major>.<minor>`.
FIRST_TWO_CORE_FIRMWARE = "0.7"
VALUES = COLUMNS[1:] + CORE_COLUMNS
#: The values counted in whole KB, 0 or more; the others are numbers to 0.1.
KILOBYTE_VALUES = ("internal_free_kb", "internal_min_kb", "psram_free_kb")
#: **The other values' ranges**, outside which a cell is malformed: a load is a share, and the
#: sensor reads -40 to 125 °C.
VALUE_RANGES = {"cpu_percent": (0.0, 100.0), "chip_c": (-40.0, 125.0), "cpu0_percent": (0.0, 100.0),
                "cpu1_percent": (0.0, 100.0)}
#: **A whole number as the board prints one**: digits alone, as `time_us` and every KB are.
WHOLE = re.compile(r"[0-9]+")
#: **A number as the board prints one**: digits, a minus sign before them for a value below 0, a
#: point and decimals after them; never an exponent, `nan` or `inf`, which it never prints.
NUMBER = re.compile(r"-?[0-9]+(?:\.[0-9]+)?")
#: **The report's section's heading**, an experiment's `###` part (the analyzer's `REPORT_HEADINGS`).
HEADING = "Board health"
#: **The first firmware that writes health.csv**, as `<major>.<minor>`.
FIRST_FIRMWARE = "0.2"
#: **What an experiment without health.csv says**, and nothing more.
MISSING_WORDS = f"no health.csv: recorded from firmware {FIRST_FIRMWARE} on"
#: **The malformed lines named one by one**, at most; the rest counted in one more problem.
MALFORMED_NAMED_MOST = 5

# --- the flags --------------------------------------------------------------------------------------

#: **The least internal RAM the board's report is begun with**, in KB: under it, at a run's end,
#: results.json is not written and `report id=<id>` writes it later (firmware/src/report.rs,
#: `LEAST_FREE_HEAP_BYTES`).
REPORT_GUARD_KB = 48
#: **Internal RAM this low** leaves little before an allocation of the Wi-Fi's, the web server's or
#: the card's fails.
LOW_RAM_KB = 32
#: **The core this busy for longer than a second** leaves the main loop and the lower threads
#: little: rows in a row over it, each row's load covering the time since the row before it, which
#: is a second unless the main loop, on which the board reads it, was held up.
BUSY_PERCENT = 90.0
BUSY_LONGER_THAN_S = 1.0
#: **The longest time a row's load is taken to cover**: the board reads its health every second
#: whatever runs, so within a boot the row before is the reading before, the load's start, however
#: late a busy core made this one. Rows further apart than this are not two readings in a row -- a
#: restart whose clock ran on past the last boot's -- and the later one covers a second alone.
ROW_SPAN_MOST_US = 10_000_000
#: A row's load with no row before it to start from covers the second before it.
ONE_SECOND_US = 1_000_000
#: **The chip this hot** is past what a board in a box at room temperature reaches.
HOT_C = 70.0

# --- the chart ------------------------------------------------------------------------------------

#: **The most points each line of the chart draws**, from as many buckets of rows as half of it,
#: each bucket's least and greatest kept in the order they came: a run of hours keeps its spikes,
#: and its chart's file stays small.
CHART_POINTS_MOST = 1000
#: Between two boots' rows on the chart's time axis, this many seconds, a rule marking the restart.
BOOT_GAP_S = 2.0
#: A run longer than this is drawn in minutes, a shorter one in seconds.
MINUTES_FROM_S = 1200.0
#: The panels, top to bottom: the load and the temperature, then the two memories.
PANELS = (("cpu_percent", "CPU load (%)"), ("chip_c", "Chip (°C)"), ("internal_free_kb", "Internal RAM free (KB)"),
          ("psram_free_kb", "PSRAM free (KB)"))
#: **Each panel's dotted thresholds**, the flags' own, with their labels: above the line for a
#: ceiling, which the values stay under, below it for a floor, which they stay over.
THRESHOLDS = {"cpu_percent": ((BUSY_PERCENT, f"{BUSY_PERCENT:g} %", "above"),),
              "chip_c": ((HOT_C, f"{HOT_C:g} °C", "above"),),
              "internal_free_kb": ((REPORT_GUARD_KB, f"{REPORT_GUARD_KB} KB, the report's guard", "below"),
                                   (LOW_RAM_KB, f"{LOW_RAM_KB} KB", "below"))}
#: The CPU's panel always spans 0 to 100 %, so that a load reads as the share it is.
CPU_AXIS = (0.0, 100.0)
#: **The memories' panels begin at 0 KB**, so that a wobble of a few KB in thousands reads as the
#: little it is, and the room left is to scale.
MEMORY_PANELS = ("internal_free_kb", "psram_free_kb")
#: **A second line in a panel**, muted behind its own, with both lines' words: the internal RAM's
#: least since boot, the heaps' low-water marks summed, under what was free at each read.
SECOND_LINES = {"internal_free_kb": ("internal_min_kb", "free", "least since boot")}

#: **The table's rows**: each value with its words and the decimals it is shown to. Each core's
#: own only where some row has it, from firmware 0.7 on; the CPU's then named the busier core's
#: ([`TWO_CORE_WORDS`]).
TABLE_ROWS = (("cpu_percent", "CPU load (%)", 1), ("cpu0_percent", "Core 0 load, the system's (%)", 1),
              ("cpu1_percent", "Core 1 load, the measurement's (%)", 1),
              ("internal_free_kb", "Internal RAM free (KB)", None),
              ("internal_min_kb", "Internal RAM, least since boot (KB)", None),
              ("psram_free_kb", "PSRAM free (KB)", None), ("chip_c", "Chip temperature (°C)", 1))
#: **What a two-core file changes in the words**: the CPU's row in the table, the CPU's panel's two
#: lines, core 1's and core 0's muted, with their legend's words, in place of the one.
TWO_CORE_WORDS = {"cpu_percent": "CPU load, the busier core (%)"}
CORE_LINES = (("cpu1_percent", "core 1, the measurement's"), ("cpu0_percent", "core 0, the system's"))


@dataclasses.dataclass
class Writers:
    """**The analyzer's own writers**, handed in so that the section reads and looks as the rest of
    the report: `table(name, header, rows, numeric)`, a pipe table; `figure(title, caption, link)`,
    a chart's paragraph and image; `chart_style()`, the charts' matplotlib settings;
    `chart_content(figure, chart_format)`, a figure as its file holds it; and `colours`, the
    palette's inks by name: `line`, `up`, `down`, `silence`, `muted` and `secondary`."""
    table: object
    figure: object
    chart_style: object
    chart_content: object
    colours: dict


# --- reading ----------------------------------------------------------------------------------------


def malformed_words(row_cells, header):
    """**Why a line of health.csv is malformed**, or None for a good one, and its values: more
    cells than the header has, a time that is not a whole number of µs, a value that is not a
    number as the board prints one, a KB that is not whole or is below 0, a load or a temperature
    outside its range. An empty cell, or `-`, is no value, not a problem."""
    if len(row_cells) > len(header):
        return f"{len(row_cells)} cells where the header has {len(header)}", None
    cells = {name: (row_cells[position] if position < len(row_cells) else "") for position, name in enumerate(header)}
    time_text = cells.get("time_us", "").strip()
    if not WHOLE.fullmatch(time_text):
        return f"time_us {time_text or 'empty'} is not a whole number of µs", None
    values = {"time_us": int(time_text)}
    for name in VALUES:
        # A core's column only where the file has it: a file of one core's has no such value at all.
        if name in CORE_COLUMNS and name not in header:
            continue
        text = cells.get(name, "").strip()
        if text in ("", "-"):
            values[name] = None
            continue
        if not NUMBER.fullmatch(text):
            return f"{name} {text} is not a number", None
        if name in KILOBYTE_VALUES:
            # The board prints a KB as digits alone: a point or a minus sign is not its.
            if "." in text:
                return f"{name} {text} is not a whole number of KB", None
            if text.startswith("-"):
                return f"{name} {text} is below 0 KB", None
            values[name] = int(text)
            continue
        value = float(text)
        lowest, highest = VALUE_RANGES[name]
        if not lowest <= value <= highest:
            return f"{name} {text} is outside {lowest:g} to {highest:g}", None
        values[name] = value
    return None, values


def read(data):
    """**health.csv's rows, by boot, and the problems with the file**: (each boot's rows, a list of
    dicts by column in the file's order, a new boot where the time goes back; the problems, each a
    sentence). A last line without its line end was cut while it was written, and is left out, as
    the board's recovery cuts a file back to its last whole line; a malformed line is left out,
    named."""
    problems = []
    if data and not data.endswith(b"\n"):
        problems.append(f"{HEALTH_CSV}'s last line is cut short, without its line end: left out")
        data = data[:data.rfind(b"\n") + 1]
    try:
        lines = list(csv.reader(io.StringIO(data.decode("utf-8", errors="replace"))))
    except csv.Error as error:
        return [], [f"{HEALTH_CSV} could not be read: {error}"]
    if not lines:
        return [], [f"{HEALTH_CSV} is empty: not even its header"]
    header = [name.strip() for name in lines[0]]
    missing = [name for name in COLUMNS if name not in header]
    unknown = [name for name in header if name not in COLUMNS + CORE_COLUMNS]
    twice = sorted(set(name for name in header if header.count(name) > 1))
    if missing:
        problems.append(f"{HEALTH_CSV} lacks the column(s) protocol.md gives it: {', '.join(missing)}")
    if unknown:
        problems.append(f"{HEALTH_CSV} has column(s) protocol.md does not give it: "
                        f"{', '.join(name or '(no name)' for name in unknown)}")
    if twice:
        problems.append(f"{HEALTH_CSV} names a column twice: {', '.join(twice)}")
    if "time_us" not in header or twice:
        # Without a time, or with a column read twice, no row can be placed or trusted.
        return [], problems
    boots = []
    malformed = 0
    last_time = None
    for number, cells in enumerate(lines[1:], start=2):
        if not any(cell.strip() for cell in cells):
            continue
        why, values = malformed_words(cells, header)
        if why is not None:
            malformed += 1
            if malformed <= MALFORMED_NAMED_MOST:
                problems.append(f"{HEALTH_CSV} line {number}: {why}: left out")
            continue
        if last_time is None or values["time_us"] < last_time:
            boots.append([])
        boots[-1].append(values)
        last_time = values["time_us"]
    if malformed > MALFORMED_NAMED_MOST:
        problems.append(f"{HEALTH_CSV}: {malformed - MALFORMED_NAMED_MOST} more malformed line(s) left out")
    return boots, problems


# --- summing up -------------------------------------------------------------------------------------


def statistics(boots, name):
    """**One value's least, greatest and mean** over every row that has it, and how many do; None
    when none does, as for a core's load in a file of one core's, whose rows have no such key. In
    plain Python numbers, as experiments.csv and analysis.json write them."""
    values = [row[name] for rows in boots for row in rows if row.get(name) is not None]
    if not values:
        return None
    return {"least": min(values), "greatest": max(values), "mean": sum(values) / len(values), "rows": len(values)}


#: **Where the internal RAM's lowest came from**, in analysis.json: the once-a-second reads of what
#: was free, or the heaps' low-water marks, each internal heap's least since boot summed.
FROM_READS = "reads"
FROM_LOW_WATER_MARKS = "low_water_marks"


def lowest_internal(boots):
    """**The internal RAM's lowest during the run**, in KB, and where it came from: the least of the
    once-a-second reads of what was free ([`FROM_READS`]), and of the heaps' low-water marks where
    they fell during the run ([`FROM_LOW_WATER_MARKS`]) -- below their value at the boot's first
    row, as before that they may be the boot's own, each boot from its own first row. The marks
    are each heap's least summed, which can be less than was ever free at one moment: they win
    only where they are lower than every read. (None, None) without a value."""
    reads = [row["internal_free_kb"] for rows in boots for row in rows if row["internal_free_kb"] is not None]
    marks = []
    for rows in boots:
        first_mark = None
        for row in rows:
            mark = row["internal_min_kb"]
            if mark is None:
                continue
            if first_mark is None:
                first_mark = mark
            elif mark < first_mark:
                marks.append(mark)
    least_read = min(reads, default=None)
    least_mark = min(marks, default=None)
    if least_mark is not None and (least_read is None or least_mark < least_read):
        return least_mark, FROM_LOW_WATER_MARKS
    if least_read is not None:
        return least_read, FROM_READS
    return None, None


def busy_spells(boots):
    """**Each spell of the core over [`BUSY_PERCENT`] for longer than a second**: rows in a row
    within a boot, each over it, each row's load covering the time since the row before it, the
    board's reading before, up to [`ROW_SPAN_MOST_US`], else the second before it; a spell runs from
    its first row's start to its last row. Each as its boot from 1, its start in seconds from the
    boot's first row, its length in seconds, and its greatest load."""
    spells = []
    for boot, rows in enumerate(boots, start=1):
        if not rows:
            continue
        first_us = rows[0]["time_us"]
        # The spell under way: [its start, its end, both in µs, its greatest load], or None.
        spell = None
        found = []
        previous_us = None
        for row in rows:
            time_us = row["time_us"]
            # Where this row's load begins: at the row before, the reading before, unless the two
            # are too far apart to be readings in a row.
            if previous_us is not None and time_us - previous_us <= ROW_SPAN_MOST_US:
                covers_from_us = previous_us
            else:
                covers_from_us = time_us - ONE_SECOND_US
            previous_us = time_us
            load = row["cpu_percent"]
            busy = load is not None and load > BUSY_PERCENT
            if not busy:
                if spell is not None:
                    found.append(spell)
                spell = None
                continue
            # A busy row joins the spell whose last row its load begins at; else it begins one.
            if spell is not None and spell[1] == covers_from_us:
                spell[1] = time_us
                spell[2] = max(spell[2], load)
                continue
            if spell is not None:
                found.append(spell)
            spell = [covers_from_us, time_us, load]
        if spell is not None:
            found.append(spell)
        for start_us, end_us, greatest in found:
            seconds = (end_us - start_us) / 1e6
            if seconds <= BUSY_LONGER_THAN_S:
                continue
            spells.append({"boot": boot, "from_s": max((start_us - first_us) / 1e6, 0.0), "seconds": seconds,
                           "greatest": greatest})
    return spells


def moment_words(boot, seconds, boots):
    """When something began, in words: seconds into the run, or into a later boot's rows."""
    if boots == 1 or boot == 1:
        return f"{seconds:.0f} s into the run"
    return f"{seconds:.0f} s into boot {boot}'s rows"


def internal_words(lowest, source):
    """**The internal RAM's lowest, in words**, saying where it came from: what was free at a read,
    or the heaps' low-water marks, which the note under the table says can sum below what was ever
    free at once."""
    if source == FROM_LOW_WATER_MARKS:
        return f"internal RAM fell to {lowest} KB by its heaps' low-water marks"
    return f"internal RAM fell to {lowest} KB"


def cpu_words(summary):
    """**What the CPU's load is the load of**, in words: "the CPU" for a file of one core's, "the
    busier core" for one of two, whose `cpu_percent` is the busier core's."""
    if summary.get("cores", 1) == 2:
        return "the busier core"
    return "the CPU"


def flags_of(summary):
    """**The flags, in plain words** (doc/analysis.md, "The board's health"), each with its code:
    `report_guard` and `low_ram` for the internal RAM's lowest under [`REPORT_GUARD_KB`] or
    [`LOW_RAM_KB`] (the second in place of the first), `busy` for each spell of the core, or the
    busier of two, over [`BUSY_PERCENT`] for longer than a second, `hot` for the chip over
    [`HOT_C`]."""
    flags = []
    lowest = summary["lowest_internal_kb"]
    said = internal_words(lowest, summary["lowest_internal_from"])
    if lowest is not None and lowest < LOW_RAM_KB:
        flags.append({"code": "low_ram",
                      "words": f"{said}, under {LOW_RAM_KB} KB: little was left before an allocation of the Wi-Fi's, "
                               "the web server's or the card's would fail"})
    elif lowest is not None and lowest < REPORT_GUARD_KB:
        flags.append({"code": "report_guard",
                      "words": f"{said}, under the {REPORT_GUARD_KB} KB the board's report is begun with: had that "
                               "been the run's end, results.json would have been left for `report id=<id>`"})
    for spell in summary["busy"]:
        flags.append({"code": "busy",
                      "words": f"{cpu_words(summary)} was over {BUSY_PERCENT:g} % busy for {spell['seconds']:.0f} s from "
                               f"{moment_words(spell['boot'], spell['from_s'], summary['boots'])}, "
                               f"{spell['greatest']:.1f} % at most"})
    chip = summary["values"].get("chip_c")
    if chip is not None and chip["greatest"] > HOT_C:
        flags.append({"code": "hot", "words": f"the chip reached {chip['greatest']:.1f} °C, over {HOT_C:g} °C"})
    return flags


def summarize(boots):
    """**health.csv summed up**: its rows, boots and seconds, each value's least, greatest and mean,
    how many cores the board ran, 2 where some row has a core's own load (firmware 0.7 on) and 1
    otherwise, the internal RAM's lowest during the run and where it came from, the busy spells and
    the flags."""
    rows = sum(len(each) for each in boots)
    seconds = sum((each[-1]["time_us"] - each[0]["time_us"]) / 1e6 for each in boots if each)
    lowest, source = lowest_internal(boots)
    values = {name: statistics(boots, name) for name in VALUES}
    cores = 2 if any(values[name] is not None for name in CORE_COLUMNS) else 1
    summary = {"recorded": True, "rows": rows, "boots": len(boots), "seconds": seconds, "values": values,
               "cores": cores, "lowest_internal_kb": lowest, "lowest_internal_from": source,
               "busy": busy_spells(boots)}
    summary["flags"] = flags_of(summary)
    return summary


#: **How far one boot's health.csv rows may reach past its telemetry.csv lines**, at either end:
#: both are taken from Start to the run's last rows, the health a second at a time.
RUN_MARGIN_US = 2_000_000


def boot_runs(experiment, boots):
    """**Which run of telemetry.csv's lines each boot of health.csv's rows is**, an index into its
    runs, or None where that cannot be told. Both files split where the clock goes back at a boot:
    with as many boots as runs, the k-th is the k-th. With another count -- a folder begun on a
    firmware before health.csv and resumed by Retry by id on one after, whose first boots have no
    rows here, or a boot that wrote telemetry lines and no health row -- each boot is the one run
    whose times hold its rows' within [`RUN_MARGIN_US`], and none where no run or several do, or
    where another boot is that run too."""
    spans = experiment.telemetry.spans
    if len(spans) == len(boots):
        return list(range(len(boots)))
    runs = []
    for rows in boots:
        first_us = rows[0]["time_us"]
        last_us = rows[-1]["time_us"]
        holding = [index for index, (first, last) in enumerate(spans)
                   if first - RUN_MARGIN_US <= first_us and last_us <= last + RUN_MARGIN_US]
        runs.append(holding[0] if len(holding) == 1 else None)
    claimed = [run for run in runs if run is not None]
    return [run if run is not None and claimed.count(run) == 1 else None for run in runs]


def phases(experiment, boots):
    """**The run's phases for the chart**, from points.csv's rows: the two silences, and each
    sweep's legs, from a leg's first dwell's start to its last dwell's end; each as (kind, its
    boot's index, start_us, end_us), kind `silence`, `up` or `down`. A row goes to the boot of
    health.csv that is the run of telemetry.csv the analyzer placed it in ([`boot_runs`]); a row
    in no run goes to health.csv's one boot only where telemetry.csv has no lines to tell boots
    apart; any other row is left out, never shaded on another boot's time."""
    boot_of_run = {run: boot for boot, run in enumerate(boot_runs(experiment, boots)) if run is not None}
    no_runs = not experiment.telemetry.spans

    def boot_of(row):
        run = getattr(row, "segment", None)
        if run is not None:
            return boot_of_run.get(run)
        if no_runs and len(boots) == 1:
            return 0
        return None

    found = []
    leg = None
    for row in experiment.rows:
        if not row.has_window():
            continue
        boot = boot_of(row)
        if row.kind in ("silence", "silence_after"):
            leg = None
            if boot is not None:
                found.append(("silence", boot, row.start_us, row.end_us))
            continue
        if row.kind != "dwell" or row.leg not in ("up", "down") or boot is None:
            continue
        key = (boot, row.sweep, row.attempt, row.leg)
        if leg is not None and leg[0] == key:
            leg[1][3] = max(leg[1][3], row.end_us)
            leg[1][2] = min(leg[1][2], row.start_us)
            continue
        span = [row.leg, boot, row.start_us, row.end_us]
        found.append(span)
        leg = (key, span)
    return [tuple(span) for span in found]


def examine(experiment):
    """**The outcome's `health`**: health.csv read, its problems added to the experiment's, and
    summed up with the run's phases for its chart; for an experiment without the file, as every one
    before firmware 0.2, `recorded` false and [`MISSING_WORDS`] alone."""
    if HEALTH_CSV not in experiment.names:
        return {"recorded": False, "words": MISSING_WORDS}
    try:
        data = experiment.files.read(HEALTH_CSV)
    except OSError as error:
        experiment.problems.append(f"{HEALTH_CSV} could not be read: {error}")
        return {"recorded": False, "words": f"{HEALTH_CSV} could not be read"}
    boots, problems = read(data)
    experiment.problems.extend(problems)
    summary = summarize(boots)
    summary["series"] = boots
    summary["phases"] = phases(experiment, boots)
    return summary


# --- the outputs --------------------------------------------------------------------------------------


#: **experiments.csv's columns**, appended after the others, empty without health.csv: the core's
#: greatest load, the internal RAM's lowest during the run ([`lowest_internal`]), the PSRAM's
#: least free and the chip's greatest temperature.
SUMMARY_COLUMNS = ("cpu_percent_max", "internal_free_min_kb", "psram_free_min_kb", "chip_c_max")


def summary_columns(health):
    """**The experiment's row's columns in experiments.csv**, in [`SUMMARY_COLUMNS`]' order, each
    None, an empty cell, where nothing was read."""
    columns = dict.fromkeys(SUMMARY_COLUMNS)
    if not health or not health.get("recorded"):
        return columns
    values = health["values"]
    if values["cpu_percent"] is not None:
        columns["cpu_percent_max"] = values["cpu_percent"]["greatest"]
    columns["internal_free_min_kb"] = health["lowest_internal_kb"]
    if values["psram_free_kb"] is not None:
        columns["psram_free_min_kb"] = values["psram_free_kb"]["least"]
    if values["chip_c"] is not None:
        columns["chip_c_max"] = values["chip_c"]["greatest"]
    return columns


#: **experiments.csv's columns of each core's greatest load**, appended after every other column,
#: so that every column before keeps its place; empty without health.csv, and for a folder of a
#: firmware before 0.7, one core's.
CORE_SUMMARY_COLUMNS = ("cpu0_percent_max", "cpu1_percent_max")


def core_summary_columns(health):
    """**The experiment's row's columns of each core's load in experiments.csv**, in
    [`CORE_SUMMARY_COLUMNS`]' order, each None, an empty cell, where nothing was read."""
    columns = dict.fromkeys(CORE_SUMMARY_COLUMNS)
    if not health or not health.get("recorded"):
        return columns
    for name, column in zip(CORE_COLUMNS, CORE_SUMMARY_COLUMNS):
        statistics_of = health["values"].get(name)
        if statistics_of is not None:
            columns[column] = statistics_of["greatest"]
    return columns


def document(health):
    """**analysis.json's `health`**: whether health.csv was there, and, when it was, its rows, boots
    and seconds, each value's least, greatest, mean and rows, each core's null for a file of one
    core's, how many cores the board ran, the internal RAM's lowest during the run and where it came
    from ([`FROM_READS`] or [`FROM_LOW_WATER_MARKS`]), the busy spells and the flags; without it,
    the words the report gives. The rows themselves stay in health.csv."""
    if not health:
        return None
    if not health.get("recorded"):
        return {"recorded": False, "words": health["words"]}
    return {name: health[name] for name in ("recorded", "rows", "boots", "seconds", "values", "cores",
                                            "lowest_internal_kb", "lowest_internal_from", "busy", "flags")}


def thinned(times, values):
    """**A line's points, at most [`CHART_POINTS_MOST`]**: the points with a value; past that many,
    in buckets of rows, each bucket's least and greatest in the order they came, so that a spike of
    one second still reaches the line."""
    points = [(time, value) for time, value in zip(times, values) if value is not None]
    if len(points) <= CHART_POINTS_MOST:
        return points
    buckets = CHART_POINTS_MOST // 2
    size = math.ceil(len(points) / buckets)
    kept = []
    for start in range(0, len(points), size):
        bucket = points[start:start + size]
        least = min(range(len(bucket)), key=lambda index: bucket[index][1])
        greatest = max(range(len(bucket)), key=lambda index: bucket[index][1])
        for index in sorted({least, greatest}):
            kept.append(bucket[index])
    return kept


def timeline(boots):
    """**Each boot's rows on one time axis**, in seconds from the run's first row: a later boot
    after the one before it, [`BOOT_GAP_S`] apart. Returns (each boot's offset, in s, and its first
    time, in µs; where each later boot begins on the axis)."""
    offsets = []
    starts = []
    offset = 0.0
    for rows in boots:
        if not rows:
            offsets.append((offset, 0))
            continue
        if offsets:
            starts.append(offset)
        offsets.append((offset, rows[0]["time_us"]))
        offset += (rows[-1]["time_us"] - rows[0]["time_us"]) / 1e6 + BOOT_GAP_S
    return offsets, starts


def panel_lines(name, cores, colours):
    """**A panel's lines**, each (its value, its colour, its order on the panel), and its legend's
    words, (colour, words) each, none for a panel of one line: the panel's value; with the internal
    RAM's, its least since boot, muted under it ([`SECOND_LINES`]); and in the CPU's panel of a
    two-core file, each core's load, core 1's and core 0's muted under it ([`CORE_LINES`]), in
    place of the busier core's, which is the higher of the two at every moment."""
    if name == "cpu_percent" and cores == 2:
        (first, first_words), (second, second_words) = CORE_LINES
        return ([(first, colours["line"], 3), (second, colours["muted"], 2.5)],
                [(colours["line"], first_words), (colours["muted"], second_words)])
    second = SECOND_LINES.get(name)
    if second is None:
        return [(name, colours["line"], 3)], []
    return ([(name, colours["line"], 3), (second[0], colours["muted"], 2.5)],
            [(colours["line"], second[1]), (colours["muted"], second[2])])


def chart(health, writers, chart_format):
    """**The board's health over the run**: four panels on one time axis, top to bottom the CPU's
    load, each core's of a two-core file, the chip's temperature, the internal RAM free and the
    PSRAM free, each a line of its own on an axis of its own, the memories' from 0, the internal
    RAM's least since boot a muted line under what was free, the flags' thresholds dotted, a panel
    with no value saying so; the silences and the legs shaded behind, a restart a rule. Its file's
    content in `chart_format`."""
    boots = health["series"]
    offsets, restarts = timeline(boots)
    total_s = max((offset + (rows[-1]["time_us"] - first_us) / 1e6 for (offset, first_us), rows in zip(offsets, boots)
                   if rows), default=0.0)
    minutes = total_s > MINUTES_FROM_S
    scale = 60.0 if minutes else 1.0
    colours = writers.colours
    shades = {"silence": (colours["silence"], "the silences"), "up": (colours["up"], "up legs"),
              "down": (colours["down"], "down legs")}
    with matplotlib.rc_context(writers.chart_style()):
        figure, axes_list = pyplot.subplots(len(PANELS), 1, sharex=True, figsize=(7.2, 6.4))
        shown_kinds = set()
        for axes, (name, label) in zip(axes_list, PANELS):
            for kind, boot, start_us, end_us in health["phases"]:
                offset, first_us = offsets[boot]
                axes.axvspan((offset + (start_us - first_us) / 1e6) / scale, (offset + (end_us - first_us) / 1e6) / scale,
                             color=shades[kind][0], alpha=0.14, linewidth=0, zorder=0)
                shown_kinds.add(kind)
            for start in restarts:
                axes.axvline(start / scale, color=colours["secondary"], linewidth=1.0, zorder=1)
            # The panel's own line, and its second, muted, under it, where it has one.
            lines, legend_words = panel_lines(name, health.get("cores", 1), colours)
            drawn = False
            for value_name, colour, order in lines:
                for (offset, first_us), rows in zip(offsets, boots):
                    times = [(offset + (row["time_us"] - first_us) / 1e6) / scale for row in rows]
                    # `get`: a core's load is no key at all in a row of a one-core file.
                    points = thinned(times, [row.get(value_name) for row in rows])
                    if points:
                        axes.plot([point[0] for point in points], [point[1] for point in points], color=colour,
                                  linewidth=1.5, solid_joinstyle="round", zorder=order)
                        drawn = True
            if not drawn:
                # Above the middle, where no threshold's line runs on any panel's own axis.
                axes.text(0.5, 0.72, "not read", transform=axes.transAxes, ha="center", va="center", fontsize=9,
                          color=colours["muted"])
            for value, words, side in THRESHOLDS.get(name, ()):
                axes.axhline(value, color=colours["muted"], linewidth=1.0, linestyle=(0, (1, 2)), zorder=2)
                above = side == "above"
                axes.annotate(words, (0.0, value), xycoords=("axes fraction", "data"), xytext=(2, 2 if above else -2),
                              textcoords="offset points", fontsize=8, color=colours["secondary"],
                              va="bottom" if above else "top")
            if name == "cpu_percent":
                axes.set_ylim(CPU_AXIS[0] - 2.0, CPU_AXIS[1] + 2.0)
            if name in MEMORY_PANELS:
                _, top = axes.get_ylim()
                axes.set_ylim(0.0, top)
            # Every tick the number itself: never matplotlib's offset, `+1.821e4` above the panel and
            # 0 2 4 beside it, for values that vary by a few in thousands.
            axes.ticklabel_format(axis="y", style="plain", useOffset=False)
            if legend_words:
                # Beside the panel, as the report's other charts place a legend, clear of the lines.
                legend = axes.legend(handles=[Line2D([], [], color=colour, linewidth=1.5, label=words)
                                              for colour, words in legend_words],
                                     loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=8,
                                     labelcolor=colours["secondary"], handlelength=1.6)
                # Kept as one of the panel's own artists: matplotlib keeps one `legend()` a panel, and
                # the run's phases' legend, made on the top panel last, would otherwise replace the
                # CPU's two cores' there.
                axes.add_artist(legend)
            axes.set_ylabel(label, fontsize=9)
            for side in ("top", "right"):
                axes.spines[side].set_visible(False)
            axes.tick_params(length=0)
            axes.set_axisbelow(True)
        axes_list[-1].set_xlabel("Time into the run (min)" if minutes else "Time into the run (s)")
        handles = [Patch(color=shades[kind][0], alpha=0.35, label=shades[kind][1]) for kind in ("silence", "up", "down")
                   if kind in shown_kinds]
        if restarts:
            handles.append(Line2D([], [], color=colours["secondary"], linewidth=1.0, label="a restart"))
        if handles:
            axes_list[0].legend(handles=handles, loc="lower left", bbox_to_anchor=(0.0, 1.02), ncol=len(handles),
                                fontsize=8, labelcolor=colours["secondary"], handlelength=1.6)
        figure.align_ylabels(axes_list)
        return writers.chart_content(figure, chart_format)


def shown(value, places):
    """A number for the table: a dash for none, else to `places` decimals, or whole."""
    if value is None:
        return "–"
    if places is None:
        return f"{value:.0f}" if isinstance(value, float) else str(value)
    return f"{value:.{places}f}"


def markdown(experiment_id, health, charts, writers):
    """**The report's section "Board health"**, after the experiment's "Files": for an experiment
    without health.csv, [`MISSING_WORDS`] alone; with it, a line on its rows, the flags in plain
    words or that there are none, the chart, drawn into `charts`, and the table of each value's
    least, greatest and mean."""
    parts = [f"### {HEADING}"]
    if not health or not health.get("recorded"):
        words = health["words"] if health else MISSING_WORDS
        parts.append(words[0].upper() + words[1:] + ".")
        return "\n\n".join(parts)
    boots = health["boots"]
    two_cores = health.get("cores", 1) == 2
    if two_cores:
        load_words = ("The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle "
                      "task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web "
                      "server and the display, and core 1 the measurement's, the DShot line, the sensors and the "
                      "main loop")
    else:
        load_words = "The CPU's load is the share of each second its one core spent outside FreeRTOS's idle task"
    parts.append(f"The main board's own state, once a second, from health.csv: {health['rows']} rows over "
                 f"{health['seconds']:.0f} s" + (f" in {boots} boots" if boots > 1 else "") + f". {load_words}; "
                 "the chip's temperature is its own sensor's, the silicon's, above the board's.")
    if not health["rows"]:
        parts.append("No row with a time: nothing to draw.")
        return "\n\n".join(parts)
    if health["flags"]:
        parts.append("**Flags:**")
        parts.append("\n".join(f"- {flag['words']}" for flag in health["flags"]))
    else:
        parts.append(nothing_to_flag_words(health))
    link = charts.add(experiment_id, "board_health", chart(health, writers, charts.format))
    cores_words = ", core 0's load muted under core 1's" if two_cores else ""
    parts.append(writers.figure("The board's health over the run",
                                "Each value as read once a second, a long run's lines thinned to each stretch's least "
                                f"and greatest{cores_words}, the internal RAM's least since boot muted under what was "
                                "free; the flags' thresholds dotted; the silences and the legs shaded, from "
                                "points.csv.", link))
    rows = []
    for name, words, places in TABLE_ROWS:
        # Each core's row only for a two-core file; the CPU's then named the busier core's.
        if name in CORE_COLUMNS and not two_cores:
            continue
        if two_cores:
            words = TWO_CORE_WORDS.get(name, words)
        values = health["values"][name]
        if values is None:
            rows.append([words, "–", "–", "–", "0"])
            continue
        mean_places = 1 if places is None else places
        rows.append([words, shown(values["least"], places), shown(values["greatest"], places),
                     shown(values["mean"], mean_places), str(values["rows"])])
    parts.append(writers.table(HEADING, ["Value", "Least", "Greatest", "Mean", "Rows"], rows,
                               numeric=(1, 2, 3, 4)))
    lowest = health["lowest_internal_kb"]
    if lowest is not None:
        parts.append(lowest_words(lowest, health["lowest_internal_from"]))
    return "\n\n".join(parts)


def nothing_to_flag_words(health):
    """**What a run with no flag kept to**, said only of the values some row has, and the values no
    row has named as not read: a check mark claims nothing that was not measured."""
    kept = []
    unread = []
    if health["lowest_internal_kb"] is not None:
        kept.append(f"internal RAM stayed at {REPORT_GUARD_KB} KB or more")
    else:
        unread.append("the internal RAM")
    if health["values"]["cpu_percent"] is not None:
        kept.append(f"{cpu_words(health)} under {BUSY_PERCENT:g} % or there for a second at most")
    else:
        unread.append("the CPU's load")
    if health["values"]["chip_c"] is not None:
        kept.append(f"the chip at {HOT_C:g} °C or less")
    else:
        unread.append("the chip's temperature")
    if kept:
        words = "✓ Nothing to flag: " + ", ".join(kept) + "."
    else:
        words = "Nothing to flag, as nothing a flag looks at was read."
    if unread:
        words += " Not read in any row: " + ", ".join(unread) + "."
    return words


def lowest_words(lowest, source):
    """**The note under the table on the internal RAM's lowest**: its value and where it came
    from."""
    if source == FROM_LOW_WATER_MARKS:
        where = ("the heaps' low-water marks, each internal heap's least since boot summed, which fell below every "
                 "once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less "
                 "than was ever free at once")
    else:
        where = ("the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during "
                 "the run")
    return (f"The internal RAM's lowest during the run, {lowest} KB, comes from {where}. A mark counts only where it "
            "fell during the run: before the boot's first row it may be the boot's own.")
