#!/usr/bin/env python3
# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
"""tests.html's checks, run in JavaScriptCore: python3 -B run_tests.py <pages>"""
import json
import re
import sys
from pathlib import Path

import bundle
import jsc

pages = Path(sys.argv[1])
here = Path(__file__).parent
context = jsc.Context()
context.evaluate((here / "prelude.js").read_text(), "prelude.js")
context.evaluate("makeElements([['p', 'summary', false], ['ol', 'results', false]]);")
context.evaluate(bundle.bundle(pages), "bundle.js")
context.evaluate(bundle.tests_script(pages), "tests.html")
# The checks run in promise jobs, drained once the evaluation above returned.
results = json.loads(context.evaluate("JSON.stringify([document.getElementById('summary').textContent, document.getElementById('results').children.map((item) => `${item.className} ${item.textContent}`)])"))
summary, items = results
for item in items:
    if not item.startswith("pass "):
        print(item)
print(f"{sum(1 for item in items if item.startswith('pass '))} passed; summary: {summary}")
