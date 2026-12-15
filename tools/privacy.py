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
  lists; without it nothing inside `garden/` is read. **Left out when garden's
  object format is not this repository's**: this repository is SHA-256 and
  garden SHA-1, and git cannot read a submodule's index across hash formats --
  `git ls-files --recurse-submodules` dies with "unknown index entry format",
  and garden's gate then checks nothing at all. So this project's own files
  are checked, a line says garden was not, and garden's files are checked in
  its own checkout, or from a project that shares its hash.
* `--coordinates prose`: coordinate-shaped numbers looked for in `.md`, `.txt`
  and `.html` only. The drawings and the scripts that make them are full of
  pairs of decimal numbers, each the shape of a latitude and longitude; a
  location pasted by mistake lands in a note or a document, where the pattern
  still runs.

A missing file is exit 2, "nothing was checked", never a pass.
"""
import os
import runpy
import subprocess
import sys

_root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
_garden = os.path.join(_root, "garden")
_path = os.path.join(_garden, "tools", "privacy.py")
if not os.path.isfile(_path):
    print(f"privacy: {_path} is missing -- nothing was checked (git submodule update --init)", file=sys.stderr)
    sys.exit(2)


def _object_format(path):
    """The checkout's hash, `sha1` or `sha256`; None when git cannot say."""
    try:
        result = subprocess.run(["git", "-C", path, "rev-parse", "--show-object-format"],
                                capture_output=True, text=True, check=False)
    except OSError:
        return None
    if result.returncode != 0:
        return None
    return result.stdout.strip()


_options = ["--coordinates", "prose"]
_ours = _object_format(_root)
_theirs = _object_format(_garden)
if _ours is not None and _ours == _theirs:
    _options.insert(0, "--recurse-submodules")
elif "--quiet" not in sys.argv[1:]:
    print(f"privacy: garden/ not read: it is {_theirs or 'unknown'} and this repository {_ours or 'unknown'}, "
          "which git cannot list together; check garden in its own checkout", file=sys.stderr)
sys.argv[1:1] = _options
runpy.run_path(_path, run_name="__main__")
