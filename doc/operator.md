# propeller_prober: the operator's guide

For whoever analyses the stand's experiments on a computer: install the tools once, get an
experiment off the stand, analyse it and read its report. The commands are typed in a terminal;
each is the same on Linux and macOS, and Windows differs only where it says so. Running the stand
itself is [protocol.md](protocol.md#using-the-stand); what the analyzer works out, and why, is
[analysis.md](analysis.md#the-analyzer).

## What you need

- **A 64-bit computer**: Linux with glibc 2.27 or later (Ubuntu 18.04, Debian 10 or later
  releases), macOS 12 or later (10.15 or later on an Intel Mac), or Windows 10 or 11. A 32-bit
  system has no prebuilt libraries for the analyzer.
- **About 1 GB free** for the tools, and room for the packs: about 103 MB a sweep each.
- **The internet, once**, for the setup. The stand's own Wi-Fi has none: set up at home or on the
  school's network before going to the stand. After that, everything runs without the internet.
- **A terminal**: on Ubuntu, Terminal (Ctrl+Alt+T); on macOS, Terminal, in Applications, Utilities;
  on Windows, PowerShell, from the Start menu.

## Install uv

uv brings Python and the libraries the analyzer needs (numpy, scipy, matplotlib and MOSQITO), at
the versions the repository's uv.lock names, without touching the computer's own Python. Install it
with the one line for your system:

```
curl -LsSf https://astral.sh/uv/install.sh | sh                                      # Linux and macOS
wget -qO- https://astral.sh/uv/install.sh | sh                                       # Linux without curl
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"   # Windows
```

Ubuntu's desktop has wget and no curl; with neither, `sudo apt install curl` first. Ubuntu's own
suggestion when `uv` is typed before it is installed, the astral-uv snap, works as well. Then
**close the terminal and open a new one**, which finds uv: `uv --version` prints its version.

## Get the repository

Whoever looks after the stand says which of the two ways is yours.

**A clone, with git**, which one command updates. Install git if `git --version` finds none
(`sudo apt install git`; macOS offers its command-line tools at the first `git`; on Windows,
`winget install --id Git.Git -e`). Then, with the repository's address, the HTTPS one its page shows
under Code, ending in `propeller_prober.git`:

```
cd ~
git clone <the repository's address> propeller_prober
cd propeller_prober
```

A private repository asks for your GitHub name and, as the password, an access token, which
GitHub's settings make (Settings, Developer settings, Personal access tokens); its owner first gives
your account access.

**A downloaded copy**, which needs no git: on the repository's page, Code, then Download ZIP. It
lands in Downloads as `propeller_prober-main.zip`; unpack it in your home folder, where it becomes
the folder `propeller_prober-main`, the one that holds README.md and tools/, and go there:

```
cd ~
unzip ~/Downloads/propeller_prober-main.zip
cd ~/propeller_prober-main
```

Without `unzip`, `python3 -m zipfile -e ~/Downloads/propeller_prober-main.zip ~` does the same.
Safari unpacks it by itself into Downloads: then `mv ~/Downloads/propeller_prober-main ~` in its
place. On Windows, in PowerShell, `Expand-Archive "$HOME\Downloads\propeller_prober-main.zip"
-DestinationPath $HOME`, then `cd "$HOME\propeller_prober-main"`: Explorer's Extract All puts a
second folder of the same name inside the first. To update it, you download a new copy
([Update](#update)).

Either way, keep it in a folder of your own: not in one that OneDrive, Dropbox, iCloud or Google
Drive synchronises, which would upload the 250 MB of libraries and can lock their files, and on
Windows with WSL, in the Linux home folder rather than on a Windows drive.

## Set up

In the repository's folder, which a new terminal is not in: go there first.

```
cd ~/propeller_prober                         # a downloaded copy: cd ~/propeller_prober-main
uv run --python 3.13 tools/setup_host.py
```

It checks the computer, installs the libraries, then proves them: every library imported with its
version, MOSQITO's loudness of a known tone (1 kHz at 40 dB SPL is 1 sone), and a fake experiment
with its base analysed from end to end, without the internet, as on the stand. The first run
downloads about 75 MB, and Python 3.13 too where the computer has none; a minute or two in all.
Each line names a step, then `ok`, `note`, `warning` or `FIX`:

```
Python      ok       3.13.5 runs this script
Repository  ok       ..., a git clone
uv          ok       0.13.17 at ..., installed with its installer
...
MOSQITO     ok       a 1 kHz tone at 40 dB SPL is 1.006 sone, as it must be (1 within 2 %)
Proof       ok       a fake experiment and its base written in 1.6 s, analysed offline in 6.2 s: ...
Ready. Analyse a pack:
    uv run --locked --python 3.13 tools/analyze.py <pack.zip> --open
```

At a `FIX` it stops: the lines under it say what is wrong and end with the command to run next, as
the table below does. Run the setup again until it says **Ready.**, and again after every update.
With `--check-only` it checks the computer and installs nothing; `--keep` keeps the proof's report
for you to look at. It ends with exit status 0 when ready, 1 when something is to fix.

Typed as `python3 tools/setup_host.py` before uv is installed, it says how to install uv; a Python
older than 3.10, such as Ubuntu 20.04's, gets the same advice, as uv brings its own.

## Check a propeller before printing

A propeller's STL file, drawn by anyone, is a claim until it is measured. Run the check on it
before printing, and again on each change:

```
uv run --locked --python 3.13 tools/propeller_check.py propellers/standard_3fins_100mm.stl
```

It says whether the print can be spun as it is, or what to change first, and the fields to type at
setup. Type the diameter it measures, not the one in the file's name. What it most often asks:

- **The bore**, too small for the M5 thread once a print loses about 0.1 mm: draw it 5.1 mm across
  its flats (the check names the circle to draw for the bore's own number of sides), or open the
  print with a 5 mm drill. A nut sunk into the hub is fine: the narrowest hole on the axis is the
  bore.
- **The unit**: an STL file has none. A model far under 50 mm across is probably in inches; scale
  it to millimetres.
- **The direction** comes from the model alone: a model that pulls turning counter-clockwise seen
  from above pulls on the stand either face up. If a print pushes, check the motor's direction
  ([First turns and stops](bringup.md#first-turns-and-stops)) before mirroring the model.

It ends with exit status 0 when the propeller can be spun as it is, 1 when something is to change,
2 for a mistake in the command line.

## Set the vibration's limits for a propeller

The board stops a run on its own when the stand shakes too hard ([the watch and the
limits](protocol.md#limits-the-watch-and-stops)), two ways, each a stop that asks for the
propeller's inspection before Retry, its words on the run page and on the screen:

- **The watch on vibration**, in each dwell: an axis's level over 50 ms more than twice its median
  at that point, and at least 1 g above it, for half a second: a propeller loosening or cracking.
  `watch_vibration_percent` is how far above the median, 100 % by default, and
  `watch_vibration_floor_g` the least rise, 1 g, so that the motor alone's low speeds, 0.03 to
  0.4 g, do not stop on a doubling of nothing.
- **The vibration ceiling**, wherever the motor turns, between points too: any axis above
  `vibration_limit_g`, 11 g RMS by default, over half a second.

**What the stand has measured**, each axis's RMS: the motor alone, in the base of 2026-12-21, from
0.03-0.18 g at 2,200 RPM to 5.3-5.6 g on y at 18,700-19,250 RPM (x 1.4 g, z 1.0 g); in the base
kept now, of 2026-12-22, after the screws holding the motor were replaced, 1.1 g on y at 18,700 RPM
and 2.4 g at most, at 14,200 RPM; the standard three-blade 100 mm propeller
0.15 g at 2,200 RPM and 0.9 g at 5,200, then a resonance at 6,700 RPM going up, where y rose within
the dwell from 3 g to 12 g over half a second, the dwell's whole window reading 9.9 g; 11.15 g over
half a second coming down at 5,950 RPM; and, in an earlier run, 14.5 g over a whole dwell at
9,700 RPM, its samples at the sensor's ±16 g, so the true levels were higher. It finished both runs
without damage. **The defaults stop it** going up at 6,700 RPM, the ceiling and the watch both: the
watch sees x rise fourfold within the dwell, as a loosening would. For a propeller that shakes like
it, turn both off for its experiment, or raise them; a ceiling of 16 g is never reached, as no RMS
the sensor reads can pass it, so it is the same as 0, and anything under about 15 g may stop this
one. Every number here is a first guess from those runs, to be refined as more propellers are
measured.

**For one experiment**: the Set up page's step 4, *The vibration's watch and ceiling*, its three
fields, each with its "?"; or on the console, after `experiment new`, as
[the README](../README.md#from-the-command-line)'s standard propeller does:

```
experiment set vibration_limit_g=0 watch_vibration_percent=0
```

The experiment's config.json keeps what it ran with, in `vibration`, and Retry by id uses it.

**As the defaults** every new experiment starts from: the Settings page, its parameters of the same
names, then Save; or `set vibration_limit_g=12` and `save` on the console. A draft made before the
change keeps its own; make a new one to take them.

**The thrust's floor**, `watch_thrust_floor_g`, 0.1 g by default, is a default only: the watch on
thrust needs a fall or a rise of 15 % and of 0.1 g at least, so that a dry run, whose thrust is the
load cell's noise about 0 g, runs to its end.

## Get an experiment off the stand

At the stand, with [the safety rules](readme.md#safety): run the experiment from the pages
([protocol.md](protocol.md#using-the-stand)). Then one of three ways:

**Download a pack** over the stand's Wi-Fi: on the Experiments page, tick the experiment, which
ticks its base too, and press Download ([how packs are made](protocol.md#download)). The file lands
in Downloads: `<id>.zip` for one experiment, `pack_of_<n>_experiments.zip` for several, an id being
the date, the time and the name, as `2026-12-06_1510_p08a`. It comes at about 1 MB a second, about 2
minutes per 100 MB. A second download of the same name gets ` (1)` added, as
`pack_of_2_experiments (1).zip`: a name with a space is typed in quotes after `~/`, as
[Analyse](#analyse) shows. Safari unpacks a ZIP file into a folder by itself; the analyzer takes
that folder as well.

**Copy off the card**, faster for a large pack: on the Settings page, Eject the card; take it out
and put it in a card reader on the computer; copy the experiment's folder and its base's from the
card's `experiments/` folder (each `experiments/<id>/`) into a folder of yours. Copy, never move:
the card keeps the originals. Put the card back and press Mount on the Settings page.

**Copy over USB**, from the stand's own Linux computer with the board on its USB: a clone of the
repository with its `garden` submodule (`git submodule update --init`), a devices.list at its root
that names the board ([the README](../README.md#the-firmware-and-the-tools)), and pyserial, the
system's python3-serial; `<port>` is the board's `/dev/serial/by-id/` path. Only between
experiments: each batch of files restarts the board. In the repository's folder:

```
tools/fetch.py <port> --list                          # the card's experiments, a row each; the report column says whether results.json is there
tools/console.py <port> "sleep 15" "report id=<id>"   # where it says no: writes its results.json
tools/fetch.py <port> <id> ~/Downloads                # its folder into ~/Downloads/<id>/
tools/fetch.py <port> <base id> ~/Downloads           # and its base's
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/<id> ~/Downloads/<base id> --open   # into <id>_and_1_more_analysis/
```

It is slower than the Wi-Fi: 68 MB came in about 9 minutes. Stopped part way, it is run again, and
fetches only the files not yet whole, as `<id>.fetched` beside the folder records them: leave that
file there while a fetch of the experiment is still to come. When a file the experiment's
index.csv lists is still missing at the end, it says so and ends with an exit status other than 0.
A results.json the card does not have is said, and is no failure: the `report` line above writes
it, its attach having restarted the board, and a fetch after it brings it. The analyzer takes the
folders as ones copied off the card ([Analyse](#analyse)).

## Analyse

In the repository's folder, which a new terminal is not in, with the pack's path (drag the file into
the terminal to type it):

```
cd ~/propeller_prober                         # a downloaded copy: cd ~/propeller_prober-main
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/pack_of_2_experiments.zip --open
```

A name with a space or a bracket, as a second download's ` (1)`, is typed in quotes, after the
`~/`, which the shell reads as your home folder only outside them:

```
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/"pack_of_2_experiments (1).zip" --open
```

On Windows, in PowerShell:

```
cd "$HOME\propeller_prober"                   # a downloaded copy: cd "$HOME\propeller_prober-main"
uv run --locked --python 3.13 tools/analyze.py "$HOME\Downloads\pack_of_2_experiments (1).zip" --open
```

The results go into a folder named after the input, here `pack_of_2_experiments_analysis`, in the
folder you are in, spaces and brackets made `_`: `pack_of_2_experiments (1).zip` gives
`pack_of_2_experiments_1_analysis`. It holds report.html and report.md, the charts in charts/, the
CSV tables and analysis.json. `--open` opens report.html in the browser.

Every pack of a propeller and its base is named `pack_of_2_experiments.zip`, so the next one would
go into the same folder and replace this analysis, which a line then says. Rename each pack after
its experiment before analysing it, `mv ~/Downloads/pack_of_2_experiments.zip ~/Downloads/p08a.zip`
giving `p08a_analysis`, or give `--out` a folder of your own.

Several inputs go in one command: packs, folders copied from the card, the card's whole
`experiments/` folder, or loose WAV files from its `manual/` folder. `--out <folder>` writes
elsewhere, and `--png` draws the charts as PNG, for a viewer without SVG. `--locked` keeps uv.lock
as it is, and `--python 3.13` uses the libraries the setup proved; it runs without the internet.

## Read the terminal

One line per experiment comes first, as `2026-12-06_1510_p08a: the board's numbers trusted, 209
numbers compared, ...`: the analyzer worked the board's numbers out again from the recordings, and
they agree. Instead of "trusted" it may say how many numbers disagree, "partly checked, not trusted"
when some could not be worked out, or "not checked". Then where it wrote, the report's path, and,
last, the exit status in words:

| Exit status | Means |
|---|---|
| 0 | every check passed: the board's numbers are trusted |
| 1 | something needs looking at: a number disagrees, a file has a problem, an input could not be read, or an output could not be written; each is named above it and in the report |
| 2 | the command was mistyped, the output folder would overwrite an input, or the analyzer was typed with `python3` rather than through uv |
| 3 | nothing disagrees, but some numbers could not be checked, so the board's numbers are not trusted |
| 4 | nothing to analyze: no experiment and no WAV file in what was given |

## Open the report

`--open` opens report.html in the browser; where no browser starts from the terminal, as over SSH
or in WSL, the analyzer prints the command that opens it. Without `--open`, open it by hand, from
the repository's folder: `xdg-open pack_of_2_experiments_analysis/report.html` on Linux, `open
pack_of_2_experiments_analysis/report.html` on macOS, `start
pack_of_2_experiments_analysis\report.html` on Windows, and in WSL `explorer.exe .` in the analysis
folder, which shows it in Windows; or double-click it in the file manager.
report.md is the same report in Markdown, for GitHub, VS Code's preview (Ctrl+Shift+V) or any
Markdown viewer. Both link the charts in charts/, so the folder stays together.

## Read the first lines of the report

- **The line under the title**: the analyzer's version, when it ran, and what it read.
- **The experiments table**, one row each: its kind (a propeller or a baseline) and whether it was a
  dry run; *The board's numbers*, ✓ trusted when every number the board wrote was worked out again
  and agrees; *Files*, ✓ when every file is whole and as the format says; *The room*, steady, or
  changed when the room was more than 3 dB louder or quieter after the sweeps than before; *Base*,
  the experiment it is compared with, "(here)" when that was among the inputs; *At equal thrust*,
  the headline in short.
- **Which is louder**, for an experiment with its base: the headlines at equal thrust and at equal
  power, which join loudness and efficiency, then the charts.
- **The wake's loading**, after the acoustics: the pressure at the wake probe's mouth against speed
  and thrust, and for a propeller its ratio to the average loading, the ring of the disc the mouth
  samples, and what the wake cannot tell; the air, its density and the room's pressure, temperature
  and humidity, and the diameter the ratio rests on are among the experiment's facts.
- **Vibration**, after the wake: each axis against speed and thrust, the base's beside it, and each
  dwell against the run's own ceiling and watch, with what reached the sensor's ±16 g. A banner
  that the down leg shakes harder says to inspect the print and its seat before the next run.
- **The room's sensors**, at the head of *The room's air*: from firmware 0.5 on, each of the three
  room sensors made the room's by the board with its own offset from config.json, beside the room's,
  and how many windows had the room's temperature from the BMP280 because the SHT45 gave nothing. A
  part with an offset set whose "Above the room's" drifts from 0 run after run wants its offset
  found again against a reference thermometer, three subtractions from one reading
  ([bring-up](bringup.md#the-rooms-air)); the offsets are set on the device page's config.json
  panel. A part whose offset is still 0, the template's, stands its own warmth above the room's
  there, a few degrees, as expected. A run without the SHT45 still has the room's temperature, the
  BMP280's, but no humidity: the air's density then takes 50 %, as the window table's last column
  says, and the setup's check warns of it before Start.

Distrust what the report flags: numbers not trusted, a room that changed, a base absent, a
propeller's wake that reads zero throughout (the probe lifted out of the wake), a wake marked ≥
(past the sensor's range), a vibration marked ≥ (at the sensor's rail) or near the ceiling.
A dry run's speeds are simulated, and it is never compared. What each table and chart holds is
[analysis.md](analysis.md#the-analyzer)'s.

## Bring-up's recordings

While the stand is [brought up](bringup.md), its checks record loose files with `record id=<n>`,
each check its own record ids: 21 to 23 for the pole count, 31 to 35 for the microphones, 36 to 40
for the swap test, 41 to 43 for the tap test, 44 and 45 for the Wi-Fi off and on, and 51 to 60 for
the vibration sensor. They land in the
card's `manual/` folder, as `<id>_top.wav`, `<id>_plane.wav`, `<id>_bottom.wav` and
`<id>_vibration.wav`. To get them, on the stand's Wi-Fi, open `http://192.168.71.1/pack?folder=manual`
in the browser, which downloads them as `manual.zip`; or copy the card's `manual/` folder as [Get an
experiment off the stand](#get-an-experiment-off-the-stand) copies an experiment's.

The analyzer groups the files by the record id in their names and holds each to what bring-up
expects. In the report, under **Loose recordings**, **Bring-up's checks** lists first what is not as
expected, then what to set on the stand, then every check, each with what was measured, what
bring-up expects, and ✓ or ✗; bringup.csv holds the same rows. What no file holds is typed after the
pack, as these three examples do, one option or several:

```
cd ~/propeller_prober                         # a downloaded copy: cd ~/propeller_prober-main
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/manual.zip --open
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/manual.zip --electrical-rpm 21=8400,22=11200,23=14000 --open
uv run --locked --python 3.13 tools/analyze.py ~/Downloads/manual.zip --moving-mass-g 20.4 --listen top=45.1,plane=44.8,bottom=46.0 --open
```

| Option | What it gives the analyzer | What it gives back |
|---|---|---|
| `--electrical-rpm 21=<rpm>,22=<rpm>,23=<rpm>` | the pole count: each record's electrical RPM, as the telemetry showed it; without it, records 21 to 23 are only named | the pole pairs at each throttle, and `set pole_pairs=<n>` when they agree |
| `--blades <n>` | the pole count's propeller, when it has other than two blades | |
| `--moving-mass-g <grams>` | the tap test: the parameter `moving_mass_g`, as `get moving_mass_g` gives it | the cell's stiffness |
| `--listen top=<dB(A)>,plane=<dB(A)>,bottom=<dB(A)>` | record 33: the levels `ok listen` gave before the swap test set the offsets; after it, each plus its `calibration.microphone_offsets_db` | record 33 held to the room's level too |
| `--swap-test <silence>,<before>,<after>,<before>,<after>` | the swap test under other ids than 36 to 40; given twice, a repeat | the microphones' offsets |
| `--tap-test 41,42,43`, `--room-test 33`, `--display-test 34,35`, `--vibration-test 51-60` | those checks under other ids | |
| `--overlay <a>,<b>` | any two records, as `--overlay 44,45` for the Wi-Fi off and on; given again for another pair | their spectra drawn together, and each band's difference |

What to set is given as the stand takes it, to type on its console or to enter on the device page's
config.json panel, in the board's own sign: `set pole_pairs=7` then `save`, or
`config set name=calibration.microphone_offsets_db.plane text=1.5`. The terminal lists the same
commands after `to set:`; type the day in place of `<the tap test's day, YYYY-MM-DD>`. Nothing is
given to set while its check is not as expected: see to what the check names, and record again. A
microphone's file begins where the board started that microphone, whose output first falls from a
large offset and returns slowly, below 10 Hz: the analyzer takes a loose file's unweighted level and
peak above 10 Hz, and leaves out a start whose sound above it has not settled, as the report's table
of loose recordings says.

## When something goes wrong

| What you see | What it means | What to do |
|---|---|---|
| `uv: command not found`, Ubuntu's `Command 'uv' not found`, or on Windows `'uv' is not recognized` | uv is not installed, or this terminal was open before it was | open a new terminal; if that does not help, [install uv](#install-uv) (the astral-uv snap Ubuntu suggests works as well) |
| `uv          warning ... this terminal does not find it yet` | uv is installed, but this terminal was open before it was | open a new terminal, or run the line under it, then the command again |
| `Failed to spawn: tools/analyze.py`, with or without quotes around the name, or `` `--locked` has no effect when used outside of a project `` | the terminal is not in the repository's folder | `cd ~/propeller_prober` (a downloaded copy: `cd ~/propeller_prober-main`), then the command again |
| `numpy is not installed for this Python`, or `No module named 'numpy'` | the analyzer was typed with `python3`, which lacks its libraries | the uv command under it: `uv run --locked --python 3.13 tools/analyze.py ...` |
| uv's own `error:` before the setup's first line, naming a download, `dns error` or `No interpreter found for Python 3.13` | uv could not download Python 3.13: no internet | join a network with internet, then run the setup again |
| `Python      FIX      3.8.20 runs this script` | the setup was started with an old Python | `uv run --python 3.13 tools/setup_host.py` |
| `uv          FIX      not installed` | no uv | the lines under it: install uv, open a new terminal, run the setup again |
| `Lock        FIX      this copy's pyproject.toml or uv.lock was changed`, or the analyzer's `needs to be updated, but --locked was provided` | the two files no longer match the libraries checked for them | a clone: `git checkout -- pyproject.toml uv.lock`; a downloaded copy: download a new one |
| `Network     FIX` or `Install     FIX` with no internet | the libraries cannot be downloaded here, as on the stand's Wi-Fi | join a network with internet once, then run the setup again |
| `Install     FIX      this network checks encrypted connections with a certificate of its own` | a school's network may look inside encrypted connections, which uv does not trust by itself | the command under it, which runs the setup with the computer's own certificates; or set up on another network |
| `System      FIX` | this computer has no prebuilt libraries | another computer, as [What you need](#what-you-need) says |
| `matplotlib  warning` | matplotlib cannot write its folder, so every analysis starts slower | the command under it |
| `Folder      warning` | the repository is in a synchronised folder | move it to a folder of your own, then run the setup again |
| `... is a ZIP file that is not whole`, or `that cannot be read` | the download stopped part way, or a copy damaged it | download the pack again |
| `... base ... is not among the inputs` | the experiment's base was not in the pack | tick the base with the experiment on the Experiments page, or add its pack or folder to the command |
| `the output folder ... is the input` or `lies inside the input` (exit status 2) | the results would overwrite what is analysed | give another folder with `--out` |
| `not all written ... a file open in another program` (Windows) | a CSV file is open in a spreadsheet | close it, then run the analyzer again |
| exit status 3 | some numbers could not be checked | the report names each, and why |
| `...: not found`, then exit status 4 | no file or folder has that path | check it: drag the file into the terminal to type its path; a name with a space in quotes after `~/`, as [Analyse](#analyse) shows |
| `not a folder, a ZIP pack or a WAV file`, or exit status 4 | the path holds no experiment | check the path: a pack, a folder from the card's `experiments/`, or WAV files |
| `the report, not opened, as no browser starts from this terminal` | no browser this terminal can start, as over SSH or in WSL without a Linux browser | the `open it with:` command under it, or as [Open the report](#open-the-report) says |
| `... held the analysis of ..., now replaced by this one` | the folder held an analysis of other experiments, as a pack of the same name leaves it | analyse that pack again to have its analysis back, renamed or with `--out` naming a folder of its own, as [Analyse](#analyse) says |
| report.md shows as plain text without charts | the viewer does not draw Markdown | open report.html |
| `argument --electrical-rpm: ... is not <record id>=<electrical RPM>`, or another of bring-up's options, then exit status 2 | the option's value is mistyped | type it as [Bring-up's recordings](#bring-ups-recordings) shows: ids and numbers separated by commas, no spaces |

## Keep and share

Keep each pack beside its analysis: the pack is what was measured, and the same analyzer makes the
same analysis from it again. Never add packs or analyses to the repository: they hold the
experiments' ids, names and recordings, and git ignores ZIP files and `_analysis` folders at the
repository's top. To share an analysis, zip its whole folder, report.html, report.md and charts/
together. It holds the experiments' ids and names, and the line under the report's title holds the
input's full path on your computer: share it only with those who may see them.

## Update

**A clone**: in the repository's folder, `git pull`, then run the setup again.

**A downloaded copy**: every new copy unpacks into a folder of the same name,
`propeller_prober-main`, so rename the old one first. Delete the old ZIP from Downloads, so that the
new download keeps its name, download the new copy, then:

```
mv ~/propeller_prober-main ~/propeller_prober_old
cd ~
unzip ~/Downloads/propeller_prober-main.zip
cd ~/propeller_prober-main
uv run --python 3.13 tools/setup_host.py
```

Move your packs and `_analysis` folders from `~/propeller_prober_old` into the new folder with the
file manager, and once the setup says Ready, delete the old folder: `rm -rf ~/propeller_prober_old`.
On Windows, rename the old folder in the file manager and unpack as in [Get the
repository](#get-the-repository).

The setup installs whatever the update changed, which needs the internet if a library changed; when
uv itself is too old, it says how to update it, in the way uv was installed.
