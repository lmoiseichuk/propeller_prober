#!/usr/bin/env bash

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

#
# Build the firmware and flash it -- bootloader, partition table and app, every
# time.
#
#     tools/flash.sh /dev/serial/by-id/usb-Espressif_USB_JTAG_serial_debug_unit_<MAC>-if00
#
# Anything after the port goes to `cargo build`: `--features tower_on_master_driver`
# builds and flashes the comparison image, the tower's bus on ESP-IDF's I2C
# master driver (firmware/Cargo.toml, firmware/src/drivers/tower_bus.rs); the
# next flash without it puts the default image back.
#
# Shaped after my color_point project's tools/flash.sh. Three rules:
#
# * **All three pieces, every time.** `espflash flash <app>` on its own keeps
#   whatever partition table the board had, and a table that disagrees with
#   the firmware leaves its storage unmounted.
# * **Only a port garden allows.** tools/portlock.py asks garden, which reads
#   the board behind the port from sysfs and refuses every port it cannot tie
#   to a board on this repository's devices.list. Asked before the build, so a
#   refusal is quick, and again after it, just before the write.
# * **One tool per board**: the board's lock, the one tools/console.py takes,
#   so a flash cannot start under a running console.
#
# With the charger in, flash with the ESC disarmed: the reset stops the frames,
# and the line is held low again from the new image's first moment.
#
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(dirname "$HERE")"
FIRMWARE="$ROOT/firmware"
OUT="$FIRMWARE/target/riscv32imafc-esp-espidf/release"

PORT="${1:-}"
if [[ -z "$PORT" ]]; then
    echo "usage: $0 <port> [cargo build's arguments, such as --features tower_on_master_driver]" >&2
    echo >&2
    echo "The port is required -- there is no safe default with several boards attached." >&2
    exit 2
fi
# The arguments after the port, for cargo build.
shift

# The board check and the lock path, from the one place that knows them; into
# a variable first, so that portlock's own exit status decides.
CHECK="$(python3 -B "$HERE/portlock.py" "$PORT")" || exit 1
read -r BOARD LOCK_FILE <<<"$CHECK"
echo "board : $BOARD"

# Build first, so a compile error never leaves a half-flashed board.
( cd "$FIRMWARE" && cargo build --release "$@" )

# esp-idf-sys leaves the bootloader and the table beside the build it made.
for f in "$OUT/build/bootloader.bin" "$OUT/build/partition-table.bin" "$OUT/propeller_prober"; do
    [[ -f "$f" ]] || { echo "missing $f -- did the build finish?" >&2; exit 1; }
done

# No image that links ESP-IDF's legacy I2C driver: the internal bus runs on
# its master driver (firmware/src/drivers/bus.rs), and the legacy one, linked
# beside it, stops the board at every start with this message. Its text is in
# the image whenever the legacy driver is; firmware/Cargo.toml keeps it out.
if grep -q -a 'driver_ng is not allowed' "$OUT/propeller_prober"; then
    echo "the image links ESP-IDF's legacy I2C driver, which would stop the board at start-up -- refusing to flash (see firmware/Cargo.toml)." >&2
    exit 1
fi

# Checked again now that the build is done: a port can belong to another
# board after a replug, and the lock is the board's that is there now.
CHECK="$(python3 -B "$HERE/portlock.py" "$PORT")" || exit 1
read -r BOARD_NOW LOCK_FILE <<<"$CHECK"
if [[ "$BOARD_NOW" != "$BOARD" ]]; then
    echo "the port was $BOARD before the build and is $BOARD_NOW now -- refusing to flash." >&2
    exit 1
fi
if [[ -z "$LOCK_FILE" ]]; then
    echo "portlock gave no lock file -- refusing to flash; the port was not opened." >&2
    exit 1
fi
exec 9>>"$LOCK_FILE" || exit 1
if ! flock -n 9; then
    echo "the port is held by another tool (a console?) -- refusing to flash." >&2
    exit 1
fi

# `--chip esp32p4`, so espflash refuses any other chip before writing.
espflash flash --chip esp32p4 --port "$PORT" \
    --bootloader "$OUT/build/bootloader.bin" \
    --partition-table "$OUT/build/partition-table.bin" \
    "$OUT/propeller_prober"

echo
echo "flashed. The console:"
echo "    $HERE/console.py <port>"
