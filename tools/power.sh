#!/usr/bin/env bash

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

# Cut and restore USB power to one of propeller_prober's boards, addressed by its
# MAC -- garden's `tools/power.sh`, from this repository's `garden` submodule.
# A board not on propeller_prober's `devices.list`, or flagged `forbidden` there, is
# refused by MAC, wherever it is plugged in.
#
#   tools/power.sh list               # propeller_prober's boards, where each is, and every other board seen as not ours
#   tools/power.sh cycle prober       # by name, from devices.list
#
# `list` only reads the list and sysfs; it opens no port. `cycle` switches the
# hub port off and on with uhubctl.
#
# **With the charger in, a cut of USB power does not restart the board**: the
# Mini360 feeds its VIN through the diode (doc/pinmap.md, "Power"). Confirm a
# restart by its `boot` line before believing one happened.
#
# See garden's `tools/power.sh` for why it addresses boards by MAC and never by
# port, and garden's `tools/board.sh` for what it refuses.
#
# `exec` replaces this shell with garden's script rather than running it as a
# child, so its exit status is this script's.
exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/../garden/tools/power.sh" "$@"
