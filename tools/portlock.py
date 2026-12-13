# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Claim a board's serial port: only a port garden allows, and one tool at a time.

    import portlock
    holder = portlock.claim(port)   # keep it for as long as you use the port

    python3 tools/portlock.py <port>  # for a shell script: the board's name and its lock file

**garden's `tools/portlock.py`, from this repository's `garden` submodule**,
reached in a few lines so that propeller_prober's tools keep writing
`portlock.claim(port)` and keep one copy of the rule, garden's. That file says
what is checked, and why it is checked before the port is opened: whether
propeller_prober may open the port, asked of garden's `board.py` and propeller_prober's
own `devices.list`, and the board's lock, named after the board rather than its
ttyACM number. Opening the port resets an ESP32-P4, so a refusal has to come
first.

**Loaded from its path, not imported by name.** `import portlock` here would
find this file again, and on another `sys.path` some other module of that
name. `spec_from_file_location` names the file itself; `module_from_spec`
makes an empty module for it, and `exec_module` runs the file's code to fill
it in, which is what an import does once it has found the file.

**The path as the caller reached it**, `os.path.abspath` and not
`Path.resolve()`: garden finds the project's list two levels above itself, and
resolving a symbolic link on the way could land in another project's tree.
"""
import importlib.util
import os
import pathlib
import sys

_path = pathlib.Path(os.path.abspath(__file__)).parent.parent / "garden" / "tools" / "portlock.py"

# An empty submodule -- a clone without `--recurse-submodules` -- leaves no
# file here, and then nothing can say whose a board is: every port is refused.
if not _path.is_file():
    raise SystemExit(
        f"portlock: {_path} is missing -- refusing every port (git submodule update --init)\n"
        "  The port was not opened, so nothing has been reset."
    )

_specification = importlib.util.spec_from_file_location("garden_portlock", _path)
if _specification is None or _specification.loader is None:
    raise SystemExit(f"portlock: {_path} could not be loaded -- refusing every port.")
_module = importlib.util.module_from_spec(_specification)
_specification.loader.exec_module(_module)

# The names propeller_prober's tools call, handed on from garden's module.
claim = _module.claim
lock_path = _module.lock_path
main = _module.main

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
