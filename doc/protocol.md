# propeller-prober: protocol

Operation, the line protocol and the files: how the stand is used and an experiment runs, what the
board and its clients say to each other, and what the card holds. The board runs every sweep and
holds every limit, whatever a client does.

## Words

An **experiment** is what one Start does: a silence, then one or more sweeps with one propeller, or
with the motor alone in a **baseline**, kept for reuse; the **base** is the saved experiment another
is compared with. A **sweep** is an up leg, then a down leg, of **points**, each a target speed held
for a **dwell**, one recording. A **client** is a browser on the stand's Wi-Fi or a computer on USB.

## Using the stand

Day to day the stand is used in [the README's five steps](../README.md#using-it); unplugging the
charger is the hard stop ([the rules](readme.md#safety)). The cage comes off only with the charger
and the three microphone plugs out; to change the propeller, unplug them, twist the cage off,
change it and begin again at step 1.

## An experiment

Once started, an experiment runs to its end by itself: **the silence**, every microphone recording
one dwell's length with the motor still and the ESC unarmed; **the sweeps**, 1 by default and up to
10, each as [Steps](#steps) describes; then `disarm`, and the board rebuilds the results and the
report. **Nothing starts by itself:** only Start on the setup page or `experiment start` starts one,
never a boot, a reset or a page connecting, and an interrupted one runs again only on Retry.

## The sweep

### Points

A sweep's points come from five numbers in RPM, set on the setup page or with `experiment set`.
**Up:** `start_rpm`, then `step_up_rpm` higher each time while below `top_rpm`, then `top_rpm`.
**Down:** `top_rpm` − `down_offset_rpm`, then `step_down_rpm` lower each time while at or above
`start_rpm`; the offset is the down step unless set, so that the top is not measured twice, half a
step puts the down points between the up ones, and 0 measures the top again. **The 100 mm example**,
start 3,000, top 14,000, steps 1,000 and a down offset of 500, gives 12 points up and 11 down: about
6.5 minutes (385 s at some 5 s to settle and a 10 s dwell a point, three zeros of 10 s and the
silence; an estimate) and 104 MB ([Sizes](#sizes)); its top needs about 73 g of thrust and 11-12 W
at the ESC ([readme.md](readme.md#ranges-and-expected-numbers)'s model).

**Checks.** `experiment check` rates each finding a refusal, a warning or a note; Start stays
disabled while a refusal stands. **Refused:** a top above the propeller's strength limit
([readme.md](readme.md#printed-propeller-strength)); no clock; no card; less free space than the
experiment plus 64 MB; `pole_pairs` or the cell's calibration not set; over 60 points in a leg; a
field out of range. **Warned:** a top above `supply_top_rpm`; a start below 1.2 times the motor's
lowest steady speed; a point whose rotation frequency, or one of its first three blade-passing
harmonics, is within 5 % of a mode of the stand; a base whose conditions differ; a microphone
reading only zeros, as an unplugged one does.

### Steps

0. **Silence**, once per experiment, first.
1. **Arm:** zero throttle for `arm_ms` (the ESC arms after about 1 s), while the board sets
   `speed_cap_rpm` to the top × 1.03 and its limits from the supply ([The supply](#the-supply)).
2. **Zero before:** the motor still for 3 s, then the cell and the current averaged for 5 s, the
   current being the armed ESC's idle draw.
3. **The up leg**, each point in turn: **ramp** to the target; **settle**, the 0.5 s mean speed
   within ±0.5 % of the target for 2 s (not settled in 15 s, the target is sent once more, then the
   point is flagged `unsettled` and the leg goes on); **dwell**, one recording `dwell_s` long,
   **10 s by default, 5 to 30 s**, thrust, power and speed averaged over exactly its window;
   **save**, as the next point settles: a WAV file per microphone to the card, then the analysis;
   the next dwell waits for both, so a slow card lengthens a settle and costs no sample.
4. **Turn:** `speed rpm=0`, and the motor coasts; once the speed reads 0, 3 s more, then a zero.
5. **The down leg**, as step 3; then **the zero after**, as at the turn, from which the next sweep
   starts; after the last, `disarm`. Zeros more than 0.1 g apart flag the sweep `zero_drift`.

The **zero line** runs straight from each zero to the next, and
thrust = (zero − raw) ÷ `counts_per_gram`: thrust unloads the cell, and a zero taken with the
propeller on and still keeps the weight of the motor and propeller out of the thrust.

### The range rule

The moving parts weigh on the cell and thrust lifts them, so the cell's net load is
|thrust − `moving_mass_g`|. When it passes `range_percent` of `cell_rating_g` in two samples
running, the up leg stops climbing: a dwell in progress finishes, flagged `in_range`, a ramp stops
where it is, and the last point reached becomes the sweep's top, the down leg going on from it; the
motor is not stopped. With the defaults that is a thrust of 90 g plus the moving mass, the
propeller's own weight left out, on the safe side; the page and the report say: *the propeller ran
out of the cell's range: a larger cell would be needed*. The up leg also turns after two unsettled
points in a row, at the throttle ceiling ([The supply](#the-supply)), and by **the power rule**,
flagged `near_power`, when a dwell's mean power at the ESC, the INA226's V × I, passes the soft
limit (*the soft power limit was reached*): `power_soft_percent` of the charger's power,
`charger_current_ma` × the dwell's mean voltage, capped at 90 % of `power_hard_limit_w` so that the
climb turns before the motor is stopped.

## The base

Any saved experiment, a baseline or a propeller's, can be the base of another, picked at setup
(`experiment set base=<id>`) or for a rebuilt report (`report id=<id> base=<id>`); nothing is
refused, and the steps need not match. The report draws both on the same charts against measured
RPM, so they compare by eye even where their points differ. **The deltas** take the base's value at
each point's measured RPM, interpolated linearly between its two nearest settled points (each the
mean of its legs and sweeps), in g, W, % and dB; outside the base's RPM range a point has no delta
(`no_base`): nothing is extrapolated. The setup page shows the base's conditions beside today's and
warns where they differ: its date (over 30 days), the room temperature (over 5 °C, if both were
typed), the supply setting, the firmware, `pole_pairs`, kv, the ESC's settings and its RPM range.
**A baseline** (`experiment new kind=baseline`) has its top refused above 23,000 RPM, the highest
speed a planned propeller uses, and above 90 % of `supply_top_rpm`; it measures kv, the
least-squares slope through the origin of RPM against throttle ÷ 1999 × the measured voltage over
its upper half's settled points.

## Limits, the watch and stops

### Limits

| Condition, whatever a client does | Stop reason | Value in the `stop` line |
|---|---|---|
| the speed above 105 % of `speed_cap_rpm` for 100 ms | `overspeed` | RPM |
| the cell's net load ([The range rule](#the-range-rule)) above `force_limit_percent` of `cell_rating_g` in two samples running | `force_limit` | g |
| the throttle above zero and no good reply from the ESC for 100 ms (an unpowered ESC, a broken signal wire), or no INA226 result for 300 ms, about four, on which every voltage, current and power limit and the throttle ceiling depend | `esc_silent`, `ina226_silent` | ms |
| the supply above `supply_max_mv`, or below `supply_min_mv` while the throttle is above zero ([The supply](#the-supply)) | `supply_high`, `supply_low` | mV |
| the current above `current_max_ma` for 200 ms | `current_high` | mA |
| the power at the ESC above `power_hard_limit_w` for 200 ms: the hard limit | `power_high` | W |
| in an experiment, the last live client lost; under manual control, no line from the USB console for `heartbeat_usb_ms` ([Transport](#transport)) | `heartbeat` | ms since the last sign of life; 0 when the connection closed |
| a rule of the watch, or `trip` at bring-up ([Commands](#commands)) | `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed`; `trip` | the excursion, signed: %, or dB for sound; for `trip`, the rule fired |
| a client's stop: the page's STOP button or the Escape key, or `stop` on the console | `client` | the client: `usb`, `browser1` ... |

### The watch

Four rules, run by the board in a dwell only, client or none. Each compares each new sample with the
running dwell's median, seeded with the settle's last 2 s so that it is armed from the first sample;
no band is narrower than six robust standard deviations (1.4826 × the median absolute deviation).

| Rule | Compares | Default | Must hold for |
|---|---|---|---|
| `watch_thrust` | each thrust sample with the dwell's median; off in a baseline | ±15 % (`watch_thrust_percent`) | two samples |
| `watch_power` | each INA226 result of V × I with the dwell's median | ±12 % (`watch_power_percent`) | two results |
| `watch_sound` | each microphone's A-weighted level in 50 ms blocks with its median | +10 dB (`watch_sound_db`) at two microphones, or at the only one kept | 200 ms (`watch_sound_ms`) |
| `watch_speed` | the speed with its set point | ±5 % and at least 150 RPM (`watch_speed_percent`) | 50 ms (`watch_speed_ms`) |

The thresholds are set on the setup page, each with its default and a restore button, or with `set`;
0 turns a rule off. The defaults rest on a model (estimates): a lost blade takes 33-50 % of the
thrust and 19-47 % of the electrical power at 100 mm; a rattle raises a 50 ms level by about 10 dB.

### A stop

Every stop sets the throttle to zero at once, and the motor coasts, never brakes: a charger cannot
take braking energy, and a brake would load a possibly cracked hub with up to 8 times its working
torque; a coast halves the speed in 0.29-0.37 s (both computed). If the speed has not fallen below
90 % of its value at the stop within 0.5 s, the board stops sending DShot frames and holds the line
low, so that AM32's signal-loss failsafe stops the motor (`warning` `esc_runaway`). The recording in
progress is written as it stands, keeping the stop's sound, and the run page shows a red banner:
*Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, point 11. Unplug
the charger to inspect the propeller.*

### After a stop or a reset

**After a stop** the experiment waits, its stopped points kept and flagged `aborted`: Retry
(`experiment retry`) runs the sweep again from its start, End (`experiment end`) ends it. A client's
own stop and a link-loss stop need nothing more; after any other, Retry first asks the operator to
confirm that the propeller was inspected (`experiment retry inspected=yes`), even after a restart,
and `arm` answers `inspection_needed` until that confirmation or a restart. Unplugging the charger
to inspect restarts the board: the experiment is then interrupted, and Retry continues it from the
interrupted sweep. **After a reset** (a watchdog, a brownout, the charger out or tripping, the USB
console attached) the motor stops; at boot an experiment left running is marked `interrupted` and
its files cut back to their last complete line, and Retry on the experiments page, or
`experiment retry id=<id>`, restarts that sweep: only an unwritten recording is lost.

## The supply

A USB-C PD charger feeds a PD trigger, which asks for one fixed voltage and passes it through
([pinmap.md](pinmap.md#power)): 5, 9, 12, 15 or 20 V, none refused, 9 V the default. The INA226's
bus voltage V, averaged over 1 s, is the supply's; `supply_top_rpm` = kv × V is the motor's unloaded
top speed. At rest the board matches V to a setting within 10 %, room for a charger 5 % low under
the stand's draw; a voltage near none refuses `arm` (`supply`). At every arm it sets from the
setting `supply_max_mv` = the setting × 1.05 + 0.5 V, rounded up to 500 mV; `supply_min_mv` = the
setting × 0.95 − 0.5 V − `current_max_ma` × 0.27 Ω (cable and leads, an estimate), rounded down to
500 mV; and `current_max_ma` = `charger_current_ma` at the setting less 200 mA for the board's
branch. Computed for kv 2,900 RPM/V, the nominal voltages and the default current:

| Setting | Use | `supply_min_mv` to `supply_max_mv` | `current_max_ma` | Soft limit | `supply_top_rpm` |
|---|---|---|---|---|---|
| 5 V | the USB rule ([pinmap.md](pinmap.md#the-host-usb-and-wi-fi)); below the ESC's rated range, so whether the motor runs is a [bring-up](bringup.md#first-turns-and-stops) check | 3,000-6,000 | 2,800 | 11.25 W | 14,500 |
| 9 V | the default; motor work with people near, under a low top that the throttle ceiling holds | 7,000-10,000 | 2,800 | 20.25 W | 26,100 |
| 12 V | when the charger offers it | 10,000-13,500 | 2,800 | 27 W | 34,800 |
| 15 V | a test that needs it | 12,500-16,500 | 2,800 | 33.75 W | 43,500 |
| 20 V | a test that needs it | 17,500-21,500 | 2,800 | 36 W: 75 % of 60 W, capped at 90 % of 40 W | 58,000 |

**Above 9 V an alarm stands:** a banner on every page, the `above_9v` flag, and `supply_top_rpm`
beside the strength limit on the setup and run pages, since full throttle then nears breaking a
print. **The throttle ceiling** holds the motor's own voltage to what
`speed_cap_rpm` × `throttle_margin` needs unloaded, whatever the cable's sag and without reading the
speed: `throttle_max` = 1999 × `speed_cap_rpm` × `throttle_margin` ÷ (kv × V), at most 1999, set at
arm and then from each INA226 result. The margin allows for the load's I × R drop, so a hard load
may end a leg a step early.

## The line protocol

### Transport

- **Clients.** A browser on the stand's Wi-Fi is the working interface: setup, runs, results and
  STOP. A computer on the board's USB, with the Python tool, is for debugging the firmware, testing
  and deep analysis. All clients are equal: any may command, and `stop` always; manual motor control
  is the USB console's alone. Opening the USB port can reset the board (it follows DTR and RTS):
  attach between experiments, in raw mode, and with a plain cable only as
  [pinmap.md](pinmap.md#the-host-usb-and-wi-fi) allows.
- **Wi-Fi.** The board's Wi-Fi co-processor runs a WPA2 access point at 192.168.71.1: a passphrase
  of 12 characters or more, a fixed channel, at most 4 stations, DHCP without DNS, nothing
  forwarded. The WebSocket, `/ws`, carries one line per text frame; a page speaks first,
  with `hello`, and the handshake needs the board's `Origin`, or none.
- **Liveness.** The board pings each browser every 500 ms, answered below the page's scripts, so
  that a background tab is not lost; a browser is lost after `heartbeat_wifi_ms` without a pong, or
  at once when its connection closes, the console after `heartbeat_usb_ms` without a line. In an
  experiment, losing the last live client stops the motor at once, and under manual control so does
  the console's silence.
- **Lines.** ASCII, ended by LF (a CR before it is ignored): a name, then `key=value` fields
  separated by single spaces, `-` for no value; only a last `text` or `description` value holds
  spaces. At most 200 bytes from a client, 4,200 from the board, with no checksum. Replies go to the
  asking client; `stop`, `warning`, `event` and `dwell` lines to all; `telemetry` and `status` lines
  as `show` asks, dropped for a client whose queue is full (`warning` `link_full`).

### Commands

Each command gets one reply, after any `item`, `check` or `file_data` lines:
`ok <command> [key=value ...]`, or `error <command> code=<code> text=<words>` with a code from its
row, `syntax` or `unknown_command`; both go into events.csv with the client (`usb`, `browser1` ...).
Commands marked **USB** are refused from a browser (`usb_only`) and, except `trip`, during an
experiment (`experiment_running`).

| Command | The board | Reply; errors |
|---|---|---|
| `arm` **USB**; `disarm` **USB** | reads the supply, sets its limits and `throttle_max` ([The supply](#the-supply)), then sends zero throttle for `arm_ms`, armed if the ESC answered in the last 500 ms; stops sending frames, and the ESC disarms | `ok arm`; `ok disarm`; `esc_silent`, `not_calibrated`, `supply`, `inspection_needed` |
| `speed rpm=<target>` **USB** | the speed loop's target, through the ramps; 0 sets the throttle to zero at once, and the motor coasts, still armed | `ok speed rpm=<target>`; `no_pole_pairs`, `no_speed_cap`, `above_speed_cap`, `not_armed`, `stopped` |
| `throttle value=<n>` **USB** | open-loop throttle, 0 to `throttle_manual_max` DShot steps, for bring-up; the loop is off until the next `speed` | `ok throttle value=<n>`; `bad_argument`, `not_armed`, `stopped` |
| `zero duration_ms=<ms>`, `average duration_ms=<ms>` **USB** | averages the cell over 100-60,000 ms, the motor still and the ESC disarmed; `zero` keeps the mean as the zero, as the board does at boot | an `average` line, then `ok zero` or `ok average`; `armed` |
| `record id=<n> duration_ms=<ms>` **USB** | records the kept microphones for 100-30,000 ms into `manual/<id>_<position>.wav`; the id 1-65,535 | `ok record id=<n>`, then `recorded` and `saved` lines; `exists`, `busy` (a recording runs), `no_card`, `card_full` |
| `wifi set name=<name> passphrase=<text> channel=<n> power_dbm=<n>`; `wifi on`; `wifi off` **USB** | the access point's settings, kept in the board's flash only; the Wi-Fi on or off, the stand running over USB alone | `ok wifi set name=<name> channel=<n> power_dbm=<n>`, the passphrase never shown or logged; `ok wifi on`; `ok wifi off` |
| `trip rule=<rule>` **USB** | in a dwell, for bring-up: fires a rule of the watch with every consequence ([bringup.md](bringup.md#the-watch)) | a `stop` line, then `ok trip`; `not_armed` |
| `stop` | always, in an experiment too: [a stop](#a-stop) | a `stop` line, then `ok stop` |
| `hello`; `heartbeat`; `time unix_ms=<n> utc_offset_min=<n>` | greets a client and sends it a `card` line; keeps the console live; the wall time and the minutes east of UTC (JavaScript's `getTimezoneOffset()`, sign turned), sent by a page and the Python tool on connecting: the first after boot sets the clock, later ones move it only between experiments | `ok hello protocol=<n> firmware=<version> time_us=<n>`; none; `ok time time_us=<n>` |
| `status`; `show telemetry=on\|off status=on\|off` | sends a `status` line; sets which lines this client receives | `ok status`; `ok show telemetry=<on\|off> status=<on\|off>` |
| `get <name>`; `set <name>=<value> ...`; `save` | a [parameter](#parameters) or a reading; sets parameters; writes the kept ones into config.json | `ok get <name>=<value>`; `ok set <name>=<value> ...`; `ok save`; `bad_argument`, `armed` (one that changes only while disarmed), `experiment_running`, `no_card` |
| `clients`; `help` | lists the live clients; lists the commands | `item client name=<name> address=<address> connected_s=<n> longest_gap_ms=<n>`; `item command text=<the command and its arguments>` |
| `experiment list`; `file list folder=<path>` | lists the experiments; lists a folder | `item experiment id=<id> kind=<kind> state=<state> name=<name>`; `item file path=<path> bytes=<n>` |
| `experiment new kind=propeller\|baseline`; `experiment set <field>=<value> ...` | a draft from the last setup; sets the draft's sweep (`start_rpm`, `top_rpm`, `step_up_rpm`, `step_down_rpm`, `down_offset_rpm`, `dwell_s`, `sweeps`), `base`, `name` (1-40 letters, digits, `-`, `_`), `room_temperature_c`, `description`, and the propeller's `propeller`, `diameter_mm`, `blades`, `mass_g`, `material`, `layer_strength_mpa`, `density_g_cm3` | `ok experiment new`; `ok experiment set <field>=<value> ...`; `experiment_running`, `bad_argument` |
| `experiment check`; `experiment start` | checks the draft ([Points](#points)); checks it again and starts it | a `check level=<refusal\|warning\|note> code=<code> text=<words>` line per finding, then `ok experiment check refusals=<n> warnings=<n> up_points=<n> down_points=<n> minutes=<n> card_mb=<n>`; `ok experiment start id=<id>`; `refused`, `no_clock`, `no_card`, `card_full`, `experiment_running` |
| `experiment retry [id=<id>] [inspected=yes]`; `experiment end`; `experiment note text=<text>` | after a stop, the sweep again from its start, or with an id an interrupted experiment from its interrupted sweep ([After a stop or a reset](#after-a-stop-or-a-reset)); ends the experiment at once (`ended`); an operator's note in events.csv | `ok experiment retry`; `ok experiment end`; `ok experiment note`; `inspection_needed` |
| `file get path=<path>`; `file delete path=<path>` | reads a file back, for the Python tool, not in an experiment; deletes a file or a folder, never the running experiment | `file_data index=<n> data=<base64>` lines of 3,072 bytes each, `file_end bytes=<n> crc32=<hex>`, then `ok file get`; `ok file delete`; `not_found`, `experiment_running`, `refused` |
| `card status`; `card test size_mb=<n>`; `card eject`; `card mount` | the card's state; writes and reads back n MB in 32 KB pieces, not while armed; closes the files and unmounts the card, not in an experiment; mounts it again | `ok card status mounted=<yes\|no> total_mb=<n> free_mb=<n>`; `ok card test size_mb=<n> write_mb_per_s=<x> longest_write_ms=<n> read_mb_per_s=<x>`; `ok card eject`; `ok card mount`; `card_error` |
| `report id=<id> [base=<id>]` | rebuilds results.json and report.html, against another base when one is named | `ok report id=<id> duration_ms=<n>` once written; `experiment_running`, `not_found` |

### Parameters

Kept parameters load from [config.json](#configjson) at boot, and `save` writes them; an experiment
runs with the values it started with; those marked *disarmed* change only while the ESC is disarmed.

| Name | Default | Meaning | Kept |
|---|---|---|---|
| `pole_pairs`, `shunt_milliohm` | none, 10 | RPM = electrical RPM ÷ `pole_pairs`, `speed` refused until it is set ([bringup.md](bringup.md#the-pole-count)); the INA226's shunt in mΩ, R010 on the module ([pinmap.md](pinmap.md#the-ina226)); disarmed | yes |
| `speed_cap_rpm`, `throttle_max`, `throttle_margin`, `throttle_manual_max` | 0, 1999, 1.2, 200 | the speed cap: a higher target refused (`above_speed_cap`), 105 % of it for 100 ms a stop; the throttle ceiling, the loop's highest throttle, set at arm and from each INA226 result, never by `set` ([The supply](#the-supply)); its margin for the load's I × R drop; `throttle`'s limit, 10 %; `speed_cap_rpm` and `throttle_margin` disarmed | `throttle_margin` |
| `feed_forward`, `kp`, `ki` | at arm, 0.05, 0.5 | the loop's throttle per RPM, set at every arm to 1999 ÷ (kv × V); its gains ([bringup.md](bringup.md#the-speed-loop)), `ki` held while the throttle is at a limit | `kp`, `ki` |
| `ramp_up_rpm_per_s`, `ramp_down_rpm_per_s`, `arm_ms`, `dshot_rate`, `dshot_frames_per_s` | 2000, 1000, 1500, 600, 1000 | the ramps, gently down so that no braking energy reaches the charger; ms of zero throttle before the ESC counts as armed; DShot300 or DShot600; frames per second, 500-4,000; the last three disarmed | yes |
| `cell_rating_g`, `counts_per_gram`, `moving_mass_g` | 100, none, none | the cell's rated load in g, the base of the range rule's and the force stop's percentages, which when changed clears `counts_per_gram`, since a new cell needs calibrating anyway; counts per gram of downward load, signed; the motor assembly's weighed mass in g; the last two set by the [calibration](bringup.md#calibrating-the-load-cell), `arm` refused until then (`not_calibrated`); disarmed | yes |
| `range_percent`, `force_limit_percent`, `power_soft_percent`, `power_hard_limit_w` | 90, 110, 75, 40 | % of `cell_rating_g` for [the range rule](#the-range-rule) and the force stop; % of the charger's power for the soft limit, at most 90 % of the hard limit; the hard limit in W, the motor's maximum ([Limits](#limits)) | yes |
| `supply_max_mv`, `supply_min_mv`, `current_max_ma` | 10000, 7000, 2800 | set at every arm from the setting ([The supply](#the-supply)) | no |
| `heartbeat_usb_ms`, `heartbeat_wifi_ms`, `telemetry_period_ms`, `status_period_ms` | 1000, 3000, 50, 500 | the console's [liveness](#transport), and a browser's, 1,000-3,000, set at bring-up to three times the longest pong gap ([bringup.md](bringup.md#the-first-baseline)); the telemetry line's period, 10-50 ms, so that no sample is overwritten unprinted; the status line's, 100-10,000 ms, or 0 for only on `status` | yes |
| `kv`, `dwell_s`, `microphones` | 2900, 10, `top,plane,bottom` | RPM per volt, measured by a baseline ([The base](#the-base)), which sets `kv_source`; the dwell in s a new draft starts with; the positions recorded, not changed during a recording | yes |
| `watch_thrust_percent`, `watch_power_percent`, `watch_sound_db`, `watch_sound_ms`, `watch_speed_percent`, `watch_speed_ms` | as [the watch](#the-watch) gives | its thresholds; 0 turns a rule off | yes |

**Readings**, `get` only: `supply_mv`; `supply_setting_v` (the setting matched at rest, `-` while
none matches); `supply_top_rpm`; `kv_source` (`nominal`, or the baseline that measured kv);
`firmware`, `uptime_s`, `reset_reason`, `clock`, `card_free_mb`, `experiment`, `experiment_state`.

### States

| State | Frames to the ESC | Motor | Leaves by |
|---|---|---|---|
| `idle` | none | still; the ESC disarmed | `arm`: to `arming` |
| `arming` | zero throttle | still | after `arm_ms`: to `armed` if the ESC answered, else to `idle` with `esc_silent` |
| `armed` | zero throttle | still or coasting | a target or throttle above zero: to `run`; `disarm`: to `idle`; a stop: to `stopped` |
| `run` | the speed loop's throttle | turning | `speed rpm=0`: to `armed`; a stop: to `stopped` |
| `stopped` | zero throttle, so that the coast shows in the telemetry; none, the line held low, after `esc_runaway` | coasting, then still | `arm`: to `arming`, answered `inspection_needed` as [After a stop](#after-a-stop-or-a-reset) says; `disarm`: to `idle` |

The board starts in `idle` after every reset and never turns the motor without `arm`, then `speed`
or `throttle`. In every state, while the supply reads below `supply_min_mv` (the ESC unpowered, the
board on USB alone), it sends no frames and holds the line low, so that no current flows into the
ESC's signal pad. The sequencer's `experiment_state` is `idle`, `running`, `waiting` (after a stop)
or `done`, and its `phase` `silence`, `arm`, `zero`, `ramp`, `settle`, `dwell`, `save` or `turn`.

### Telemetry and status lines

At 9 V, in the dwell at 8,000 RPM of the 100 mm example's first sweep; each is one line on the wire:

```
telemetry sequence=5925 time_us=296512340 state=run target_rpm=8000 set_point_rpm=8000 throttle=671
  good_replies=50 bad_replies=0 electrical_rpm=56014 cell_time_us=296471902 cell_raw=104125
  ina226_time_us=296498117 ina226_bus_raw=7189 ina226_shunt_raw=1344 recording=7 flags=watch_armed
status sequence=593 time_us=296750112 clock=2026-12-06T15:12:31+01:00 supply_mv=8986
  supply_setting_v=9 supply_top_rpm=26059 state=run experiment=2026-12-06_1510_p08a
  experiment_state=running phase=dwell sweep=1 sweeps=2 leg=up point=6 points=12 remaining_s=651
  target_rpm=8000 rpm=8002 throttle=671 thrust_g=23.90 current_ma=336 power_mw=3019
  sound_top_dba=68.5 sound_plane_dba=71.2 sound_bottom_dba=66.9 watch_rule=watch_power
  watch_percent=18 clients=1 flags=watch_armed
```

Times are the board's µs since boot. **telemetry**, every `telemetry_period_ms`, is raw: the HX711's
24-bit count and the INA226's registers (1.25 mV and 2.5 µV, signed, per step), each with the time
its sample was ready and `-` in the lines after, so that none is lost at a period of 50 ms or less;
a gap in `sequence` is a dropped line. **status**, every `status_period_ms` and on `status`, is what
the pages show, averaged over its interval: `remaining_s` counts the points to come at the mean time
a point has taken so far, the `sound_` levels are A-weighted over 0.5 s, and `watch_percent` is the
nearest rule's excursion in % of its band. **Flags** are words separated by commas, gathered over
the interval, `-` for none: `in_range`, `near_power`, `throttle_limited`, `above_9v`, `watch_armed`,
`near_speed_cap` (above 95 % of the cap), `heartbeat_late` (past half the liveness timeout),
`hx711_late` (no cell sample for 300 ms), `lost_sample`, `i2c_error`, `audio_overrun`, `card_error`,
`link_drop` (this client's lines dropped). **Checks:** 56,014 ÷ 7 pole pairs = 8,002 RPM; with the
zero at 412,077, (412,077 − 104,125) ÷ 12,885 counts per gram = 23.90 g; 7,189 × 1.25 mV = 8,986 mV;
1,344 × 2.5 µV ÷ 10 mΩ = 336 mA; 8.986 V × 0.336 A = 3,019 mW; 2,900 RPM/V × 8.986 V = 26,059 RPM.

### Other lines

| Line | When |
|---|---|
| `boot protocol=<n> firmware=<version> reset_reason=<reason>`; `card state=<ok\|none\|error> free_mb=<n>` | first after every reset; after `boot`, on `hello`, and when the card's state changes |
| `average start_us=<n> end_us=<n> samples=<n> mean=<counts> deviation=<counts>` | after `zero` and `average`: the window, its samples, their mean and standard deviation |
| `recorded id=<n> start_us=<n> end_us=<n> frames=<n> dropped=<n>`; `saved id=<n> files=<n> bytes=<n>` | when a recording ends (its window, from the latest bus's first frame; frames per microphone; frames lost to DMA overruns, 0 expected), and when its files are closed |
| `event time_us=<n> kind=<kind> text=<words>` | the sequencer's progress: `start`, `silence`, `sweep`, `point`, `turn`, `range` and `power` (the up leg turned by [the range or the power rule](#the-range-rule)), `zero_drift`, `inspected`, `retry`, `done`, `ended`, `interrupted`; and `clock`, `client`, `card`, `report` |
| `dwell sweep=<n> leg=<up\|down> point=<n> rpm=<n> thrust_g=<x> power_w=<x> sound_top_dba=<x> sound_plane_dba=<x> sound_bottom_dba=<x> flags=<words>` | when a dwell's analysis ends: what the run page draws as the sweep goes |
| `stop time_us=<n> reason=<reason> value=<value>` | the board stopped the motor: [Limits](#limits) lists the reasons and values |
| `warning time_us=<n> code=<code> text=<words>` | something is wrong, and the motor runs on: `hx711_late`; `i2c` (naming the device); `bad_replies` (over 10 % of the ESC's replies failed in the last second); `audio_overrun`; `microphone_silent` (a microphone read only zeros through the silence: unplugged, or its lead broken; the experiment goes on without it, its zeros kept out of the watch and the analysis); `link_full` (naming the client); `esc_runaway` (no slowing 0.5 s after a stop: the frames stopped; unplug the charger); `supply` (the voltage near no setting, or the setting changed); `config` (config.json unreadable: the built-in defaults in use); `card` (a write failed or the card is full: the experiment ends after the dwell); `card_slow` (a write over 500 ms); `card_low` (under 1 GB free); `wifi` (the Wi-Fi did not start: USB only) |
| `item`, `check`, `file_data`, `file_end` | in answer to the command that asked, to that client only ([Commands](#commands)) |

### Audio

- **Three buses, always running.** Each microphone is alone on one of the ESP32-P4's three I2S
  controllers, in the left slot, and every bus clocks from boot and never stops, since an INMP441
  sends zeros for about 85 ms after power-up; [pinmap.md](pinmap.md#the-microphones) has the pins.
- **Memory and writes.** The longest dwell's recording, 30 s from three microphones at
  48,000 samples/s and 3 bytes a sample, is 12.96 MB; with telemetry's 256 KB and the FFT's 0.39 MB
  it needs 13.6 MB of PSRAM (computed). No card write falls inside a recording, a zero or an
  average, as a card may stay busy for 250 ms and its current pulses would disturb the measurement.

## The pages

The pages come from the board's flash, gzip-compressed, at `http://192.168.71.1/`; one HTTP server
serves them, the WebSocket and the card's files, and refuses downloads while an experiment runs.

| Address | Holds |
|---|---|
| `/` | home: what runs now; the supply (its voltage, the setting, `supply_top_rpm`, the banner above 9 V); the card's free space; links to set up a new experiment or a baseline |
| `/setup` | the name, the browser's date and time, a description; the propeller (id, diameter, blades, mass, material: PLA unless another's layer strength and density are typed) with its strength limit beside `supply_top_rpm` and the unloaded speed the throttle ceiling allows, `speed_cap_rpm` × `throttle_margin`; the sweep (start, top, step up, step down, down offset, dwell, sweeps); the base, picked from the saved experiments, with its conditions beside today's; an optional room temperature; the watch's thresholds, the cell's rating, the range percentage, the soft power limit's percentage, the hard power limit and `throttle_margin`, each with its default and a restore button, and the thrusts at which the range rule and the force stop act; a summary of points per leg, duration, card space and every finding from `experiment check`. Start stays disabled while a refusal stands |
| `/run` | the progress; live speed and target, throttle, thrust, current, power and each microphone's A-weighted level; bars for speed against the cap, thrust against the range and power against the soft limit; the watch's nearest rule and its share of its band; each dwell's point drawn on the live charts as it finishes; after a stop, a red banner, then Retry or End |
| `/experiments`, `/report/<id>` | the baselines and experiments: kind, date, name, propeller, state; each one's setup, events and files; Download as one ZIP; Report, [the report](#the-report) drawn live against its base, others added on its charts; Use as base; Retry an interrupted one; Delete by typing its name, never the running one |
| `/device` | [config.json](#configjson)'s contents, edited here and kept with Save, never in an experiment; the card (eject, mount); the firmware, the uptime and the last reset's reason; the Wi-Fi clients with their longest pong gap |
| `/ws`, `/assets/...`, `GET /files/<path>`, `GET /zip/<id>` | the WebSocket ([Transport](#transport)); uPlot and the pages' scripts; one file from the card; one experiment as a ZIP ([Download](#download)) |

**The big red STOP** is on every page, always on screen; it sends `stop`, as does the Escape key.
The page says that unplugging the charger is the stop that works when the software does not.

## Data files

Everything goes on the 32 GB microSD card in the board's slot, prepared as
[bringup.md](bringup.md#before-the-first-run) says. A JSON file is written as `<name>.new` and
renamed into place, at boot if a power cut came between.

```
config.json                 the stand's configuration and every default
manual/<id>_<position>.wav  recordings made with `record`
experiments/<id>/           <id> = <YYYY-MM-DD>_<HHMM>_<name>, from its start
  experiment.json           the setup, the base, the configuration it ran with, its state, its stops
  telemetry.csv             every telemetry line
  points.csv                one row per dwell and per zero
  events.csv                commands with their clients, replies, stops, warnings, events, notes
  audio/                    one WAV file per dwell and microphone, and the silence's
  results.json              the board's analysis: every chart's numbers
  report.html               the report, self-contained
```

### config.json

The stand's configuration and every default, one file on the card: read at boot, written by `save`
or the device page's Save, editable on a computer, never changed in an experiment. Without a card,
or with a file it cannot read (`warning` `config`), the board runs on its built-in defaults; without
a card it also refuses experiments, which it could not record. The Wi-Fi name and passphrase stay in
the board's flash, never on the card.

| Key | Holds |
|---|---|
| `parameters` | every kept [parameter](#parameters) with its value, the default until changed, and `kv_source` beside `kv` |
| `microphone_buses` | the I2S bus each position is on, `{"top": 1, "plane": 0, "bottom": 2}` by default ([pinmap.md](pinmap.md#the-microphones)): a microphone moved to another socket is one edit |
| `charger_current_ma` | the charger's current at each setting, from its label, 3,000 at each by default: `current_max_ma` and the soft limit follow ([The supply](#the-supply)) |
| `calibration` | the cell's last calibration: its date, the weighed mass and the two averages behind `counts_per_gram` and `moving_mass_g` ([bringup.md](bringup.md#calibrating-the-load-cell)); each microphone's offset in dB from the swap test ([bringup.md](bringup.md#the-microphones)) |
| `motor`, `esc` | `lowest_steady_rpm`, the lowest speed the bare motor holds, how `pole_pairs` was confirmed, and `runs_at_5_v` (yes or no); the ESC's firmware and its settings ([bringup.md](bringup.md#the-escs-settings)) |
| `stand` | `modes_hz`, the stand's modes from the tap test ([bringup.md](bringup.md#the-tap-test)), and its date |

### experiment.json

One per experiment, written as it goes:

| Key | Holds |
|---|---|
| `kind`, `id`, `name`, `state` | `propeller` or `baseline`; `<YYYY-MM-DD>_<HHMM>_<name>`; the name; `draft`, `running`, `done`, `ended` or `interrupted` |
| `description`, `room_temperature_c`, `started`, `finished` | as typed at setup; the wall times of its start and end |
| `clock` | the board's microsecond 0, dated: the first `time` line arrived at `set_time_us`, at the wall time `unix_ms` with its `utc_offset_min`, from the client `by` |
| `supply`, `propeller`, `sweep`, `base` | the setting, with the voltage at rest at the start and the end; the propeller's fields and its strength limit; the sweep's fields and `speed_cap_rpm`; the base's id |
| `config`, `stops` | config.json at the start, so every parameter the experiment ran with; each stop's reason, value, sweep, leg and point, and when its inspection was confirmed |

### The CSV files

Commas, a header row, UTF-8, a point for decimals, an empty cell for no value; times in µs since
boot, dated by experiment.json's `clock`. **telemetry.csv** holds every telemetry line, its keys the
header; **events.csv** has `time_us`, `client` (empty for the board), `kind` (`command`, `reply`,
`boot`, `stop`, `warning`, `event`, `note`, `clock`, `client`, `card`), `text`; **points.csv** has:

| Column, one row per dwell and per zero | Meaning |
|---|---|
| `sweep`, `leg`, `index`, `kind` | the sweep from 1; `up` or `down`; the point's place in its leg from 1; `dwell`, or `zero_before`, `zero_turn` or `zero_after` with the leg empty |
| `target_rpm`, `start_us`, `end_us`, `samples` | the point's target; the window, and the cell samples in it |
| `flags` | separated by `;`: `unsettled`, `aborted`, `throttle_limited`, `in_range`, `near_power`, `zero_drift`, `card_error` |
| `thrust_g`, `cell_mean`, `cell_deviation`, `rpm`, `supply_v`, `current_a`, `power_w` | the window's means: thrust from the zero line; the cell's raw count, with its standard deviation; speed, voltage, current and V × I |
| `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed` | each rule's largest excursion at the point, signed, as a share of its band: the headroom [bring-up](bringup.md#the-watch) reads |

### Audio files

`audio/sweep<n>_<leg>_<nn>_<position>.wav` (`audio/sweep2_down_07_plane.wav` is sweep 2, the down
leg's seventh point, in the rotor plane) and `audio/silence_<position>.wav`: mono, 24-bit PCM at
48,000 samples/s, with a header of exactly 512 bytes (`fmt `, then a padding chunk) so that the
samples start on a sector; a 10 s file is 10 × 144,000 + 512 = 1,440,512 bytes.

### Sizes

A microphone records 144,000 bytes/s: a dwell with three is 4.32 MB at 10 s and 12.96 MB at 30 s,
the latter written in 2.2-6.5 s at 6-2 MB/s; the 100 mm example's sweep with its silence is 104 MB,
and telemetry.csv adds about 2 kB/s. A card sold as 32 GB holds about 31 GB: about 300 such sweeps.

### Download

Download on the experiments page streams an experiment's folder as one ZIP, stored uncompressed with
a CRC-32 per entry, while no experiment runs: about 35 s for the example's 104 MB at about 3 MB/s
(an estimate, which [bring-up](bringup.md#the-first-baseline) measures). A card reader, after
`card eject`, is the fast way; over USB the Python tool fetches file by file with `file get`.

## Analysis

Each dwell is analysed while the next point settles, and `report` rebuilds every result:

1. **Window means** over the dwell: an HX711 sample counts when ready at least 100 ms after the
   window opens, as it covers the 100 ms before, and an INA226 result at least 68 ms after, as it
   covers 67.7 ms (16 averages of a bus and a shunt conversion, 2.116 ms each).
2. **Thrust** from the zero line ([Steps](#steps)); **speed** n̄, the mean electrical RPM weighted
   by each line's good replies, ÷ `pole_pairs`; **electrical power** P_el, the mean of V × I, with
   V = `ina226_bus_raw` × 1.25 mV and I = `ina226_shunt_raw` × 2.5 µV ÷ `shunt_milliohm`; and
   P_el less V × the idle draw, its line run between the zeros as thrust's is.
3. **Sound**, per dwell and microphone: pascals by the nominal sensitivity
   ([readme.md](readme.md#what-each-sensor-resolves)), p = x × √2 ÷ 420,426 Pa for x counts, less
   the unit's offset from the swap test; Welch's spectrum as `scipy.signal.welch(p, fs=48000,
   window="hann", nperseg=32768, noverlap=16384, detrend="constant", scaling="density",
   average="mean")` computes it; from it 25 one-third-octave bands, 50 Hz to 12.5 kHz (base-10), the
   A-weighted level L_A (IEC 61672-1) and a display spectrum, 32 columns a band, in 0.5 dB steps.
4. **Background:** the experiment's silence. A band under 3 dB above it is an upper bound, left out
   of comparisons; 3-10 dB above it is corrected to L + 10 log10(1 − 10^(−ΔL/10)).
5. **Deltas to the base**, as [The base](#the-base) describes; **sweeps**, with two or more, each
   point's mean and range across them, the legs averaged.

## The report

results.json holds every chart's numbers, and uPlot 1.6.32 (MIT; 22 KB with gzip), built into the
firmware with the charts' script, draws them. **report.html** joins uPlot, the script and
results.json in one page that opens offline; its head gives the supply setting, `supply_top_rpm`,
`cell_rating_g`, `throttle_max` at arm and the soft limit, the base and its warnings, the zeros'
drift and any range, power or stop event. The operator's text goes in as text, never as HTML.

| Chart | Shows |
|---|---|
| Against speed | thrust, electrical power with and without the ESC's idle draw, and each microphone's A-weighted level against measured RPM: every sweep's points, up legs filled and down legs open, the base in grey, the range's limit on the thrust chart |
| Deltas to the base | thrust, power without the ESC's idle draw, and level against speed |
| Spectra | at a point chosen with a slider, each microphone's display spectrum with the blade-passing orders k × B × n̄ marked, over the base at the nearest speed and the silence; the one-third-octave bands as bars beside |
| Comparison | every experiment added, and the base, power always without the ESC's idle draw: thrust, power and level against speed, the comparison asked for; power, thrust per watt (g/W) and level against thrust, the fair one ([readme.md](readme.md#comparing-propellers)) |

**The Python tool is the gate.** It reruns every step from the raw files with scipy; the board's
numbers are trusted once every level agrees within 0.01 dB and every mean within 0.01 %, and again
after any change to the analysis ([bringup.md](bringup.md#the-first-baseline)).
