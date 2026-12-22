#!/usr/bin/env python3
# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
"""The Run view, Settings' config.json and Sensors panels, Set up's check, the Results view and the
Experiments view at a run's end, driven in JavaScriptCore: fake elements for index.html's ids, a
scripted stand, and a scripted `fetch` for the files the Results view reads, which can hold an
answer back.
python3 -B run_view.py <pages>"""
import json
import re
import sys
from pathlib import Path

import bundle
import jsc

pages = Path(sys.argv[1])
here = Path(__file__).parent
index = (pages / "index.html").read_text()
elements = []
for match in re.finditer(r"<([a-zA-Z0-9]+)((?:\s[^>]*?)?)\sid=\"([^\"]+)\"([^>]*)>", index):
    attributes = match.group(2) + match.group(4)
    elements.append([match.group(1), match.group(3), bool(re.search(r"\shidden(?:\s|$|>|=)", attributes + " "))])

context = jsc.Context()
context.evaluate((here / "prelude.js").read_text(), "prelude.js")
context.evaluate(f"makeElements({json.dumps(elements)});")
context.evaluate((here / "fake_connection.js").read_text(), "fake_connection.js")
context.evaluate(bundle.bundle(pages, replace_connection="fakeConnection"), "bundle.js")

steps = (here / "scenarios.js").read_text().split("\n// ---\n")
for number, step in enumerate(steps, 1):
    try:
        context.evaluate(step, f"step {number}")
    except RuntimeError as error:
        print(f"step {number} threw: {error}")
        print(step[:300])
        break
results = json.loads(context.evaluate("JSON.stringify(checks)"))
for line in results:
    if not line.startswith("pass"):
        print(line)
print(f"{sum(1 for line in results if line.startswith('pass'))} of {len(results)} passed")
