# propeller_prober

Probes small propellers for static thrust, electrical power and sound by frequency, over a ladder
of speeds held in turn, up and then down. It is built for iterations of 3D-printed propellers 50 to
100 mm across, to tell whether the next print is better than the last.

<p>
  <img src="doc/actions/running.jpg" width="32%" alt="The caged stand lit green, its control box with the screen in front">
  <a href="doc/actions/running_2K.mp4"><img src="doc/actions/running_climb.webp" width="32%" alt="The screen while the speed climbs from 2,000 to 3,500 RPM"></a>
  <img src="doc/actions/running_panel_2.jpg" width="32%" alt="The screen at 5,640 RPM: 17.0 g of thrust, 17.4 W">
</p>

*The stand at work on the four-blade toroidal propeller: in its cage; climbing from 2,000 to 3,500
RPM ([the video, with sound](doc/actions/running_2K.mp4)); and at its throttle's ceiling, 5,640
RPM of the 6,500 asked for. [This run's
results](propellers/consolidated_7_report/report.md#2026-12-26_1030_toroidal_4fins_110mm).*

## From the command line

The stand's first experiments were run this way, from a Linux computer on the board's USB, `<port>`
being the board's `/dev/serial/by-id/` path ([the tools](#the-firmware-and-the-tools)) and
`<folder>` a folder of yours outside the repository; the analyzer runs on any computer
([below](#the-analyzer-on-any-computer)). The stand is made ready first, as [Using it](#using-it)'s
steps 1 to 3 say, with [the safety rules](doc/readme.md#safety): the cage closed, nothing on the
shaft for the base, and the propeller mounted, the charger out, before its own run. [The
operator's guide](doc/operator.md) gives the student's way, and
[protocol.md](doc/protocol.md#commands) every command and field.

```
tools/flash.sh <port>                       # only for new firmware: build, then write the bootloader, the table and the app
tools/console.py <port>                     # the console, typed: help, probe, experiment list ...; Ctrl-C stops the motor
mkdir -p <folder>                           # for the logs, then the experiments fetched
tools/console.py --seconds 540 --log <folder>/base.log <port> "sleep 15" "show telemetry=off status=on" \
    "experiment new kind=baseline" \
    "experiment set name=base start_rpm=2200 top_rpm=20000 step_up_rpm=1500 step_down_rpm=1500 down_offset_rpm=750" \
    "experiment check" "experiment start"   # the base, the motor alone: 25 points in about 8 minutes, a status line every 0.5 s
uv run --locked --python 3.13 tools/propeller_check.py propellers/standard_3fins_100mm.stl   # before printing: what to change (here the bore, so exit 1) and the fields to type at setup
tools/console.py --seconds 420 --log <folder>/std3f100.log <port> "sleep 15" "show telemetry=off status=on" \
    "experiment new kind=propeller" "experiment set name=std3f100 base=<base id> copy_points=yes" \
    "experiment set top_rpm=14200 propeller=standard_3fins_100mm diameter_mm=102.9 blades=3 material=PLA vibration_limit_g=0 watch_vibration_percent=0" \
    "experiment check" "experiment start"   # a propeller on its base's points, the top below its strength limit, the vibration's ceiling and watch off: its resonance passes both (doc/operator.md); <base id> from base.log's `ok experiment start id=`
tools/fetch.py <port> --list                # the card's experiments, a row each, their ids; the report column says whether results.json is there
tools/console.py <port> "sleep 15" "report id=<id>" "report id=<base id>"   # results.json, where the run's end could not write it
tools/fetch.py <port> <id> <folder>         # its folder into <folder>/<id>/; run again, it fetches only what is not yet whole
tools/fetch.py <port> <base id> <folder>    # and its base's, which the analysis reads beside it
uv run --locked --python 3.13 tools/analyze.py <folder>/<id> <folder>/<base id> --open   # against its base, among the inputs: <id>_and_1_more_analysis/
uv run --locked --python 3.13 tools/analyze.py <folder>/<id> <folder>/<other id> <folder>/<base id> --base <base id> --out compare_analysis --open   # two or more, each fetched as above, every one against one base: who is who, their charts and tables against it
uv run --locked --python 3.13 tools/analyze.py <folder>/<other id> <folder>/<id> --base <id> --out other_against_id_analysis   # <other id> against <id>: <id> as the base, at equal speed and at equal thrust
uv run --locked --python 3.13 tools/analyze.py propellers/standard_3fins_100mm_data propellers/base_data --base 2026-12-22_2038_base080 --out std3f100_analysis --open   # the worked example, from the repository's own data, against the base kept there
xdg-open propellers/standard_3fins_100mm_report/report.html   # its report as committed; report.md is the same in Markdown
```

Each attach restarts the board, which forgets a draft: an experiment is set up, checked and started
in one command, after `sleep 15` for the boot's card and weighing; a refusal in the check refuses
the start too, and Ctrl-C then leaves without waiting. `--seconds` holds the console through the
run, well past the check's `minutes=`: the console sends `stop` as it leaves, which would halt a run
still going ([after a stop](doc/protocol.md#after-a-stop-or-a-reset)), and once the run's last
line, `event ... kind=report`, has come, Ctrl-C leaves at once. The Run page follows the run in a
browser on the stand's Wi-Fi.

## How it works

The motor stands on the free end of a single bar load cell, axis vertical, with the propeller on top
pulling up: thrust unloads the cell, and a propeller that comes off flies up into the lid of the
cage, a printed lattice that stands over the motor and the cell like an upside-down bin and carries
the microphones. The electronics sit on the bench outside: a perfboard with the PD trigger, the ESC,
the cell's amplifier, the power monitor and the room's pressure sensor, the screen on a stand over
it, the board under it and the room's temperature and humidity sensor beside it; the cage holds two
more parts, the wake's pressure sensor and the vibration sensor under the motor, and
[plugs](doc/assembly.md#the-plugs-between-the-tower-and-the-perfboard) join it and the base to
the electronics. Each speed of a sweep is held for a dwell, 10 s by default; the board averages
thrust, power and speed over every dwell, records the sound and the vibration, measures the sound's
level, and writes each run's summary, which its results page draws with basic charts; the host's
analyzer compares the experiment with its base, any saved experiment
([the base](doc/protocol.md#the-base)).

![The stand from the side](doc/stand_overview.svg)

*The stand from the side: the motor on its load cell inside the cage, the electronics on the bench.*

## The hardware

- **Drive:** a C10 brushless outrunner, sold as MM1404A, on a Lumenier Razor Pro AM32 ESC, which
  reports the motor's speed back over bidirectional DShot, and its own temperature on its telemetry
  pad.
- **Thrust:** a TAL221 100 g bar load cell, read by an HX711.
- **Power:** an INA226 on the ESC's supply: the voltage, and the current of the ESC and the motor.
- **Sound:** three I2S MEMS microphones (INMP441 class) on the cage's wall, one at each height, each
  on its own lead and its own I2S bus.
- **Wake pressure:** an SDP810-500Pa differential pressure sensor in the wake, its P- in still air.
- **Vibration:** a QMI8658C six-axis sensor under the motor, its accelerometer read about 1,880
  times a second over I2C at 384 kHz, on a bus it shares with the SDP810.
- **The room's air:** the BMP280 of an AHT20 and BMP280 module under the screen, and an SHT45 in a
  slot of its own beside the electronics, for the air's density; the module's AHT20, in the
  electronics' warm air there, is read when `probe` or `sensor` asks and every 2 s in a run, never
  for the room. Each part has a temperature offset of its own in config.json, found against one
  reference thermometer; the room's temperature is the SHT45's plus its offset, or while the SHT45
  does not answer the BMP280's plus its own, and each part's own reading and its reading made the
  room's go into points.csv beside the room's.
- **Board:** an ESP32-P4 board with a Wi-Fi co-processor and a microSD slot, here a DFRobot
  FireBeetle 2 ESP32-P4 on its IO board, with firmware in Rust on ESP-IDF.
- **Screen:** a 2.8-inch ILI9341 display, 320 by 240 pixels, on a printed stand over the perfboard.
- **Supply:** a USB-C PD charger, and a PD trigger that asks it for one voltage, 9 V by default
  ([the supply](doc/protocol.md#the-supply)); a small panel voltmeter shows what the trigger
  delivers; a Mini360 step-down converter and a diode feed the board.
- **Storage:** a 64 GB microSD card: [config.json](doc/protocol.md#configjson) and the experiments.
- **Clients:** a browser on the stand's own Wi-Fi access point is the working interface: setup,
  runs, results and STOP. A computer on the board's USB, with the Python tools, is for bring-up,
  scripted experiments and copying them off the card ([above](#from-the-command-line)), debugging
  the firmware and testing.

## Using it

1. **Mount the propeller** with the charger and the three microphone plugs out.
2. **Close the cage** over the stand, twist it home and plug each microphone in by its label.
3. **Plug in the charger**: the voltmeter shows the trigger's voltage, the lamps in the cage light,
   the board boots and the ESC plays its tones; the screen shows the logo, then two codes.
4. **Join the stand's Wi-Fi** with the screen's join code, the left one: its page opens by itself in
   a captive-portal window, a limited browser, so for an experiment open the address the screen then
   shows, `http://192.168.71.1/` with the defaults, in a browser
   ([the network](doc/bringup.md#the-web-pages)). The page shows the propeller's mass, weighed on
   the cell. Set up the experiment or keep the last setup.
5. **Press Start** ([an experiment](doc/protocol.md#an-experiment)).

Nothing starts by itself: only Start, or `experiment start` on the console, starts an experiment.
**Unplugging the charger is the hard stop and the safe state for hands**: it switches the motor
off, and the board too unless a computer on its USB keeps it up.

## What it produces

Each experiment is one folder on the card: its config.json with the setup, the telemetry, a row per
dwell, the events, the board's own health once a second, and a WAV file per dwell and microphone and
one of the vibration ([data files](doc/protocol.md#data-files)). The experiments page packs any set
into one ZIP, and the host's analyzer turns it into report.html, for any browser, and report.md, for
any Markdown viewer, both offline, their charts in files beside them ([the operator's
guide](doc/operator.md)): thrust, power and each microphone's level against measured RPM beside the base, with
the differences; which propeller is louder at equal speed, equal thrust and equal electrical
power, the headlines at equal thrust and at equal power joining loudness and efficiency; each
settled point's A-weighted one-third-octave bands (both weightings in point_bands.csv), its level
above 18 kHz and its spectrum; the loudest point's spectra and tones against the base's at equal
speed; the noise across the run, every recorded window's spectrum in the order measured; the
wake's pressure at the probe, corrected for the room's pressure, against speed and thrust, and for
a propeller its local loading's ratio to the average ([analysis.md](doc/analysis.md#thrust-and-efficiency));
the room's pressure, temperature and humidity and the air's density per window; the board's own
health over the run, its CPU's load, its free memory and its chip's temperature, with what to look
at flagged; each run's vibration, the stand's safety view, with what reached the sensor's rail,
beside the run's own ceiling and watch, and its stops in words; first of all, the propellers' power
and level at the same thrust, in one table, and who is who; with
two experiments or more that turned, all of them drawn together, and with several runs against one
base, each one against it on one chart and in tables common to them all ([every run against one
base](doc/analysis.md#every-run-against-one-base)); and, of bring-up's loose
recordings, each check [bring-up](doc/bringup.md) reads from the analyzer -- the pole count, the
swap test, the tap test, the vibration files, the beacons' comb, the display's lines -- with what to
set on the stand. The rest of the detailed analysis is design ([analysis.md](doc/analysis.md)).

An experiment's folder, copied over USB by tools/fetch.py ([above](#from-the-command-line)) or off
the card, goes to the analyzer as a pack does. [propellers/](propellers) keeps each propeller's STL
file and, once it has run, its experiment's folder as the board wrote it, `<the STL file's
name>_data/`, and the analyzer's output for it, `<the STL file's name>_report/`, made with the
base's folder, `base_data/`, among the inputs and the base named with `--base`; the base's own
analysis is `base_report/`. `consolidated_<number>_report/` is that many runs against the base in
one report, its first section the propellers at the same thrust ([the seven
runs](propellers/consolidated_7_report/report.md)).

## Safety

The cage keeps large pieces in and its lid catches a propeller that comes off; even so, eye
protection for everyone near is the rule, and nobody stands in the rotor plane. The big red STOP on
every page, the Escape key or `stop` on the console stops the motor, and so do the board's own
limits, its watch for a propeller failing during a dwell, and the loss of the last page or console
following a run. Read [the rules](doc/readme.md#safety) before the first run.

## Status

Built, and running whole experiments, as of 2026-12-21, when the first base and the first
propeller ran. The propeller is kept in [propellers/](propellers) with its analysis, against the
base kept there, run again on 2026-12-22 once the empty cell's reading, moved by about 7 g, had
been set again. The base is the motor alone, nothing on its shaft, from 2,200 to 20,000 RPM at
9 V, 13 points up and 12 down, every one settled. The propeller, the standard three-blade 100 mm
print in PLA, ran on the first base's points, the same targets, until the soft power limit,
20.55 W, turned the up leg at its 11,200 RPM point, where the motor held about 10,790 RPM and 38 g
of thrust; at equal speed it was 6 dB(A) louder than the motor alone on the microphones' mean, on
average, from 4 dB quieter to 12 dB louder, in one sweep.

**Working on the board:** the load cell's HX711, calibrated; the INA226; the three microphones;
the vibration sensor, the QMI8658C, which a propeller drives to its ±16 g full scale; the ESC on
bidirectional DShot, with 6 pole pairs; the speed loop, from 1,800 RPM; a planned stop's ramp
down; the watch; the card; the screen; and the Wi-Fi, ESP-Hosted 3.1.0 on the P4 and the C6
alike, with the pages, the telnet console and the card's
[downloads](doc/protocol.md#download).

**Wired and answering, but not yet brought up:** the SDP810, its probe's place and its answer to
a breath not yet checked ([bring-up](doc/bringup.md#the-wake-probe)); the AHT20 and BMP280
module, the BMP280's pressure offset not yet set from a weather station's; and the SHT45, its
temperature not yet held to a thermometer's ([bring-up](doc/bringup.md#the-rooms-air)). Their
readings are in every experiment's files, but not yet to be trusted. Bring-up's microphone swap
test and tap test are still to do too, and kv is still the nominal 2,900 RPM/V where the base
measured 3,209, to be set from it ([bring-up](doc/bringup.md#the-first-baseline)).

**Open:**

- **results.json at a run's end** is refused for want of internal RAM, as the run's last event
  says; `report id=<id>` writes it after a restart ([above](#from-the-command-line)). A fix is
  being built.
- **The ESC's own voltage and current**, in its telemetry packets, mean nothing: the INA226
  measures the power ([protocol.md](doc/protocol.md#the-escs-speed-and-packet)).
- **An idle ESC chirps** every 2.6 s ([its settings](doc/bringup.md#the-escs-settings)).
- **The analysis** beyond [what the analyzer does](#what-it-produces): the rest of
  [analysis.md](doc/analysis.md).

**Two cores.** From firmware 0.7 the P4 runs both of its cores: the Wi-Fi, the card, the web
server and the display on core 0, the DShot line, the sensors and the main loop on core 1. 0.7.0's
dry run lost 13 % of the vibration samples, most likely as each of the many critical sections of
ESP-IDF's I2C master driver costs more on two; from 0.7.1 the tower's bus makes its own transfers,
and their dry run, beside one of an image left on the master driver, is to confirm the cause
([two cores](doc/readme.md#open-questions)).

The documents' figures come from datasheets, sellers' listings, measurements and computation, each
marked where it is used; what is still to measure is in
[open questions](doc/readme.md#open-questions).

## The documents

| Page | Holds |
|---|---|
| [doc/readme.md](doc/readme.md) | the design and the method: what is measured, the numbers to expect, resolution, comparing propellers, sound, printed-propeller strength, safety, risks, open questions |
| [doc/stand.md](doc/stand.md) | the mechanics: the holder, the cell and its support, the wake probe, the vibration sensor under the motor, the motor on the cell, the cage, the microphones' places, the SHT45's slot and the propeller mount, with the stand's dimensions and checks |
| [doc/pinmap.md](doc/pinmap.md) | the wiring, section by section: the board's pins, power, the ESC, the INA226, the SDP810, the AHT20 and BMP280 module and the SHT45, the HX711, the vibration sensor, the microphones, the display, the host, grounds and levels |
| [doc/assembly.md](doc/assembly.md) | the parts list, the plugs that join the cage and the base to the electronics, and the build in stages, each with its steps and checks, to the first power-on |
| [doc/bringup.md](doc/bringup.md) | the one-time procedures after the build: the web pages and the stand's network, the screen, the ESC's settings, calibration, the shunt, the wake probe, the room's air, first turns and stops, the pole count, the speed loop, the microphones, the vibration sensor, the tap test, the first baseline, the watch, the cage's effect |
| [doc/protocol.md](doc/protocol.md) | operation: the flow on the web pages, the screen, the sweep and its rules, the base, limits, the watch and stops, the supply, the files on the card, the board's means and report, and the console and scripting reference |
| [doc/analysis.md](doc/analysis.md) | the analysis: what an experiment collects, what the board computes and why only that, and what the host's analyzer computes from the ZIP packs: thrust and efficiency, acoustics, vibration, diagnostics, comparisons |
| [doc/operator.md](doc/operator.md) | the operator's guide, for a student: installing the analyzer on a computer, getting an experiment off the stand, analysing it, reading its report, what to do when something goes wrong, keeping and sharing, updating |

### Where to look, for a review

The stand is built and has run its first base and its first propeller, so a review helps most on
what they show, the choices behind them and the estimates still standing:

- **The data:** [the base's report](propellers/base_report/report.md) and [the first
  propeller's](propellers/standard_3fins_100mm_report/report.md), each beside the folder it was
  made from.
- **By interest:** propellers, [readme.md](doc/readme.md) and [analysis.md](doc/analysis.md);
  mechanics, [stand.md](doc/stand.md) with its drawings, then [assembly.md](doc/assembly.md);
  electronics, [pinmap.md](doc/pinmap.md); use and firmware, [protocol.md](doc/protocol.md), its
  seven steps first; safety, [the rules](doc/readme.md#safety) and
  [the limits](doc/protocol.md#limits-the-watch-and-stops).
- **Open choices:** the motor's seat on the cell, still a first idea
  ([stand.md](doc/stand.md#the-motor-on-the-cell)); the wake probe's optional sleeve
  ([stand.md](doc/stand.md#the-holder-the-cell-and-the-support)); microphone leads unplugged before
  the cage lifts off ([stand.md](doc/stand.md#the-microphones-places)); an optical blade counter,
  not built ([readme.md](doc/readme.md#what-each-sensor-resolves)).
- **Estimates still waiting for a measurement:** the cell's bend, the motor's screws, the
  propeller adapter's thread, length and mass, the cage's drop test, the two I2C buses' rise times
  and the I2C driver's gap between transactions on the tower's bus
  ([protocol.md](doc/protocol.md#analysis)), and the display's current; each is marked where it is
  used, and [open questions](doc/readme.md#open-questions) lists what is left to measure.

The drawings are generated, never edited by hand: change their source, the parameters in
tools/stand.py or the connections in doc/pinmap.md, and run the script. Both scripts use the
Python 3 standard library only, run from any folder and write SVG into doc/:

```
python3 tools/stand.py     # the stand's drawings, and the numbers doc/stand.md quotes
python3 tools/wiring.py    # the wiring drawings that doc/pinmap.md shows
```

## The firmware and the tools

The firmware is Rust on ESP-IDF, in firmware/: each part's driver in firmware/src/drivers/, each
with a self-test that the console's `probe` lists, every device started in one ordered list,
`setup` in firmware/src/drivers/mod.rs, and every GPIO it uses named once, in
firmware/src/pinmap.rs, where each driver takes its pins and which crates/firmware_host holds to
[pinmap.md's table](doc/pinmap.md#the-p4s-pins). What every screen shows is crates/screen, which
draws the same on the board and in a desktop preview. Eight of the firmware's files that need no
ESP-IDF are tested on the desktop too: crates/firmware_host compiles firmware/src/config.rs,
parameters.rs, captive.rs, boot_button.rs, report.rs, drivers/crc8.rs, drivers/aht20_frame.rs and
drivers/bmp280_search.rs there as they are, and checks config.json's rules -- the buses, offsets
and axes an experiment's config.json records, read back as Retry by id reads them, the defaults a
`save` writes, and `config set`'s writer -- the captive portal's DNS answer and redirect, the BOOT
button's 5 s hold, the board's report, results.json, written into a folder standing in for the
card, the AHT20's measurement and its self-test's verdict, with the CRC-8 it shares with the
SHT45, and which of its two addresses the BMP280 answers at. The shared pieces come from the
`garden` submodule: clone with `--recurse-submodules`, or run `git submodule update --init`. The
bench's flash.sh, console.py and fetch.py are [at the top](#from-the-command-line); fetch.py
takes the current folder when `<folder>` is left out.

```
telnet 192.168.71.1                      # the USB console's lines over the stand's Wi-Fi
cd crates/screen && cargo run --example preview   # every screen to PNG, each label measured
cd crates/pack && cargo test             # the ZIP packs' format, checked by Python's zipfile
cd crates/experiment && cargo test       # the experiment's rules, a whole run on a simulated motor
cd crates/firmware_host && cargo test    # the firmware's rules on the desktop: config.json, DNS, BOOT, the report, the air sensors, the pins
cd crates/firmware_host && MIRIFLAGS="-Zmiri-many-seeds=0..8" cargo +nightly miri test --test channels   # the channels' memory orderings, under Miri
```

The pages are the files under firmware/pages/, compressed into the image when it is built; the
plain console page at `/console` needs none of them. `tools/pages.py` serves them from disk and
relays the WebSocket to the stand, so that a page can be changed and reloaded without a flash
(`tools/pages_selftest.py` checks the proxy, `tools/check_pages.py` the scripts statically);
`/assets/tests.html` runs the pages' own checks in a browser, and `tools/pages_js/run_tests.py
firmware/pages` runs them on a computer without one, through WebKitGTK's JavaScriptCore library,
as `tools/pages_js/run_view.py firmware/pages` drives the Run view through scripted runs,
Settings' config.json panel through a scripted list of members, Set up's check, the Results view
through a scripted board's answers to its fetch of results.json, and the Experiments view through a
run's end.

The port is the board's `/dev/serial/by-id/` path, and only a board named in `devices.list` at
the repository's root is opened (garden's `devices.list.example` gives the format).

**Where each tool runs.** The analyzer, tools/analyze.py, the fake experiment,
tools/fake_experiment.py, and the setup, tools/setup_host.py, with their tests, are host tools on
Windows, macOS and Linux alike ([below](#the-analyzer-on-any-computer)); so is tools/privacy.py, wherever git is, on Windows in
Python's UTF-8 mode (`uv run python -X utf8 tools/privacy.py`), as garden's checker reads each file
in the system's own encoding. The propeller check, tools/propeller_check.py, with its tests, runs
through uv as the analyzer does. Everything else is used and checked on Linux only: the bench's
flash.sh, board.sh, power.sh, console.py, fetch.py and portlock.py, which reach the board by its
`/dev/serial/by-id/` path; stand.py and wiring.py, the drawings; pages.py, pages_selftest.py and
check_pages.py; pages_js, the pages' runner in WebKitGTK's JavaScriptCore; and the crates' own
`cargo test` and preview. tools/test_results.py builds two of their examples with cargo wherever
cargo is installed, on any system.

### The analyzer on any computer

The analyzer runs on Windows, macOS and Linux through [uv](https://docs.astral.sh/uv/), which
brings Python, numpy, scipy, matplotlib and [MOSQITO](https://github.com/Eomys/MoSQITo), for the
psychoacoustics to come, at the versions uv.lock pins, the same on every system for the same
Python. [The operator's guide](doc/operator.md) takes a student through it step by step. Install
uv once, with your system's line from [uv's installation
page](https://docs.astral.sh/uv/getting-started/installation/), then open a new terminal:

```
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"   # Windows
curl -LsSf https://astral.sh/uv/install.sh | sh                                      # macOS and Linux
wget -qO- https://astral.sh/uv/install.sh | sh                                       # Linux without curl
```

Then, in the repository's folder, a clone or a downloaded copy, run the setup until it says Ready:
it checks the computer, installs the libraries with `uv sync --locked --python 3.13` and proves
them, MOSQITO's loudness of a known tone and a fake experiment analysed from end to end among the
proof. It needs the internet once; the analyzer then runs without it, as on the stand's Wi-Fi:

```
uv run --python 3.13 tools/setup_host.py                                # check, install, prove: "Ready."
uv run --locked --python 3.13 tools/analyze.py pack.zip --open          # report.html, report.md, charts, CSV and JSON in pack_analysis/
```

`--locked` keeps uv.lock as it is: plain `uv run` would write it again whenever pyproject.toml
changed, a change git then refuses to pull over. `--python 3.13` gives every computer the same set
of uv.lock's libraries, from the computer's own Python 3.13 or from one uv downloads once; there is
no .python-version file. The developer's commands, the fake and the tests, may keep plain `uv run`:

```
uv run tools/fake_experiment.py fake --with-base --pack fake/pack.zip      # a synthetic pack to try it on
uv run python -B -m unittest tools/test_analyze.py tools/test_health.py tools/test_late_bit.py tools/test_room_sensors.py tools/test_results.py tools/test_setup_host.py   # the tests
```

The tests skip what needs a tool that is missing: cargo, for the crates' examples and the
firmware's host build, WebKitGTK's JavaScriptCore library, for the results page's drawing, which
Windows and macOS have not, and an older Python than 3.10, for the setup's advice there. With `-v`,
unittest prints each skip's reason.

Without uv: Python 3.10 or later with numpy, scipy, matplotlib and MOSQITO at the versions
pyproject.toml names or later, and pyuff, which MOSQITO needs, before 2.5.4, as uv.lock holds it.
Debian 12 and Ubuntu 24.04, and their later releases, have numpy, scipy and matplotlib as the
system's packages, but not MOSQITO: a virtual environment that sees the system's packages takes
MOSQITO beside them. Elsewhere everything goes into a virtual environment. Its own Python then runs
the analyzer and the tests:

```
sudo apt install python3-numpy python3-scipy python3-matplotlib python3-venv   # Debian 12 or later, Ubuntu 24.04 or later,
python3 -m venv --system-site-packages .venv                                   # with the system's libraries,
.venv/bin/pip install mosqito "pyuff<2.5.4"                                    # and MOSQITO beside them
python3 -m venv .venv                                                          # elsewhere; on Windows, py -m venv .venv
.venv/bin/pip install numpy scipy matplotlib mosqito "pyuff<2.5.4"             # on Windows, .venv\Scripts\pip
.venv/bin/python tools/analyze.py pack.zip --open                              # the analyzer; .venv\Scripts\python on Windows
.venv/bin/python -B -m unittest tools/test_analyze.py tools/test_health.py tools/test_late_bit.py tools/test_room_sensors.py tools/test_results.py tools/test_setup_host.py
```

## License

MIT License: see [LICENSE](LICENSE).
