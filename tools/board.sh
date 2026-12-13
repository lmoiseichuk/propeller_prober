# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

# propeller_prober's boards, and the rules for touching one -- garden's
# `tools/board.sh`, from this repository's `garden` submodule, reading
# propeller_prober's own `devices.list` at the repository's root. Each project works
# with its own boards: one not on that list is refused, and so is one flagged
# `forbidden`. See `board_refusal` and `board_port_refusal` there; this file
# only reaches them.
#
# Sourced, never run:
#
#     . tools/board.sh || exit 1
#     board_port_forbidden <port>      # true: do not open it -- asked of sysfs, never of the port
#     board_port_forbidden_why <port>  # why, for a message
#     board_forbidden <MAC>            # true: do not open, flash, reset or cut it
#     board_name_of <MAC>              # its name, or nothing when it is not on the list
#
# Python tools, and `tools/flash.sh`, go through `tools/portlock.py`, which is
# garden's: it asks garden's `tools/board.py`, which runs garden's `board.sh`
# and refuses when a function it calls is missing. `tools/power.sh` runs
# garden's own. One copy of the rule, garden's; this file is for a shell
# script that asks garden itself.
#
# `${BASH_SOURCE[0]}` is this file, even while it is being sourced -- `$0` would
# be the script that sourced it -- so this is the directory `tools/` wherever the
# caller runs from. `../garden` is the submodule, at the commit this repository
# pins; an empty one (a clone without `--recurse-submodules`) makes this `.`
# fail, and the check below fails with it.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/../garden/tools/board.sh"

# **A guard that is missing must not read as a guard that passed.** garden's
# refusal functions succeed when they refuse, so a caller's
# `if board_port_forbidden "$port"` takes "command not found" -- status 127,
# from an empty, old or broken garden -- as "not forbidden", and would let
# every port through. So every function propeller_prober calls has to exist, or
# this file fails as a whole:
#
# * `board_port_forbidden`, `board_port_forbidden_why`, `board_forbidden` and
#   `board_name_of`, which CLAUDE.md and the lines above tell a script to call;
# * `board_of_port` and `board_port_refusal`, which name the board behind a
#   port and decide whether it may be opened -- the two answers portlock gets
#   from garden, for a script that wants them without Python.
#
# `declare -F name...` succeeds only when every name is a defined function;
# its output, the names, is not wanted. `return`, not `exit`: this file is
# sourced, and `exit` would end the caller's shell, an interactive one too.
#
# **A script that sources this must stop when it fails**: `. tools/board.sh ||
# exit 1`. Carried on, it reaches the same "command not found".
if ! declare -F board_port_forbidden board_port_forbidden_why board_forbidden \
        board_name_of board_of_port board_port_refusal >/dev/null; then
    echo "garden's tools/board.sh is missing, or lacks a function propeller_prober calls -- refusing." >&2
    echo "    git submodule update --init" >&2
    return 1
fi
