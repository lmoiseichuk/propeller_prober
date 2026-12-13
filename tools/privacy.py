#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Fail if anything private has leaked into a tracked file.

    tools/privacy.py            # report and exit non-zero on a hit
    tools/privacy.py --quiet    # exit status only

**garden's `tools/privacy.py`, from this repository's `garden` submodule**,
run with the options propeller_prober needs. That file says what it looks for:
every value in the gitignored `devices.list` and `private.list` at this
repository's root, and MAC- and coordinate-shaped strings, in every tracked
file.

The options, put in front of whatever the caller typed:

* `--recurse-submodules`: garden's files too, checked against this project's
  lists; without it nothing inside `garden/` is read.
* `--coordinates prose`: coordinate-shaped numbers looked for in `.md`, `.txt`
  and `.html` only. The drawings and the scripts that make them are full of
  pairs of decimal numbers, each the shape of a latitude and longitude; a
  location pasted by mistake lands in a note or a document, where the pattern
  still runs.

A missing file is exit 2, "nothing was checked", never a pass.
"""
import os
import runpy
import sys

_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "garden", "tools", "privacy.py")
if not os.path.isfile(_path):
    print(f"privacy: {_path} is missing -- nothing was checked (git submodule update --init)", file=sys.stderr)
    sys.exit(2)
sys.argv[1:1] = ["--recurse-submodules", "--coordinates", "prose"]
runpy.run_path(_path, run_name="__main__")
