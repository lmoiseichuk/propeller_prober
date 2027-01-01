# propeller_prober: bring-up

The one-time procedures after the build ([assembly.md](assembly.md)), in the order they are done.

## The web pages

After the [first power-on](assembly.md#9-first-power-on) the board serves
[the pages](protocol.md#the-pages), the stand's working interface, on its own Wi-Fi network.

| Do | Expect | If not |
|---|---|---|
| Join the stand's network with the screen's join code, the left one ([below](#the-screen)), or by [its default name and passphrase](protocol.md#transport) | the home page opens by itself in a captive-portal window, a limited browser that may not download, and closing it in an experiment with no other page open stops the motor: work in a browser at [the stand's address](protocol.md#transport), which the idle screen shows once the window's page has taken the codes off the screen | no window: the page's code, the right one, still on the screen, opens the home page in a browser, as the address does; a phone that will not load the page needs its mobile data off |
| On the device page, or with `wifi set` over USB ([protocol.md](protocol.md#commands)): a new name and passphrase, since the default one is public, and the channel, the transmit power or the address if needed | the settings kept on the board, never on the card, for its next start ([protocol.md](protocol.md#transport) says where, and that the network reaches nothing beyond the stand); until then the stand stays on the old network | — |
| Restart the board, with Restart on the device page or by unplugging the charger and plugging it in again; join the new network with the screen's join code | the codes carry the new name and passphrase; the home page, at the address set | `wifi defaults` over USB, or [the BOOT button](protocol.md#transport) held for 5 s while the board runs, brings the defaults back at the next start; held while it powers up, BOOT starts the chip's download mode instead |

## The screen

Its rules are [protocol.md](protocol.md#the-screen)'s.

| Do | Expect | If not |
|---|---|---|
| The charger in, and a phone at the join code, as at the [first power-on](assembly.md#9-first-power-on) | what that stage's checks expect | a white screen: the display's signal jumpers or its RESET network; a dark one: its VCC, or LED's link to VCC at the header; a part missing: its section in [pinmap.md](pinmap.md); no offer to join: the settings the code carries ([above](#the-web-pages)) |
| Restart on the device page, then the page closed and the phone's Wi-Fi off | the logo and the codes again | gone at once: a phone rejoined and opened the page, or a console is attached |
| The charger out, a meter in series with the display's VCC jumper; the charger in | at most about 95 mA, the budget's bound, likely less: note it in place of [pinmap.md](pinmap.md#the-display)'s estimate | far more: a short at the display's header |

## Before the first run

The board needs the charger's current and a tested card; the procedures below then fill the device's
[config.json](protocol.md#configjson) with the ESC's settings, the calibration, the shunt, the wake
probe's place, the room's pressure offset, the motor's resistance, the pole pairs, the lowest steady
speed, the 5 V test, the loop's gains, the microphones' offsets, the vibration sensor's axes, the
stand's modes, kv and the Wi-Fi heartbeat. **Where each goes:** a parameter on the device page
(Settings), in its Parameters list, then Save, or `set <name>=<value>`, then `save`, on a console,
which writes the kept ones into config.json's `parameters`; config.json's own members, each named
below as the file names it, on the device page's config.json panel, or
`config set name=<name> text=<value>` on a console, each kept in the file at once, `-` clearing it
([protocol.md](protocol.md#configjson) gives each one's range). Neither writes over the other's, and
neither is taken while an experiment runs. **The charger's current** at each voltage it offers goes
from its label into `charger_current_ma.5`, `charger_current_ma.9`, `charger_current_ma.12`,
`charger_current_ma.15` and `charger_current_ma.20`, not into the Parameters row
`charger_current_ma`, which each arming replaces: `arm` sets the stand's current and power limits
from it ([protocol.md](protocol.md#the-supply)).

**The console** is the Python tool on a computer's USB ([protocol.md](protocol.md#transport)), on
the lead [pinmap.md](pinmap.md#the-host-usb-and-wi-fi) gives for the charger in or out; the same
computer runs the [analyzer](analysis.md#the-analyzer). Hands go on the stand only with the charger
out ([readme.md](readme.md#safety)), and the cage lifts off only with its three microphone plugs out
([protocol.md](protocol.md#using-the-stand)).

**The card**, a 64 GB microSDXC, comes as exFAT, which ESP-IDF's FatFs has switched off, with no
menuconfig option to turn it on ([Espressif](https://docs.espressif.com/projects/esp-idf/en/stable/esp32p4/api-reference/storage/fatfs.html#optional-exfat-support)).
It becomes one FAT32 volume of 64 KB clusters, a 3.9 MB FAT, which FatFs reads once for the free
space when its ffconf.h sets FF_FS_NOFSINFO to 1: `mkfs.fat -F 32 -s 128` on Linux. A FAT32 card
serves with clusters of 32 KB or more (`sudo fsck.fat -n -v`). It goes in with the board unplugged.

| Do | Expect | If not |
|---|---|---|
| `card test size_mb=100`: 100 MB written and read back | `piece_kb=32`, or 16, 8 or 4 when the internal RAM the DMA reaches had no longer piece free for the test's buffer, a lower rate then; `write_mb_per_s` 2 or more, so that a dwell's recordings reach the card while the next point settles; `longest_write_ms` under the 250 ms a card may take ([protocol.md](protocol.md#audio)) | erase it with the SD Association's formatter and its overwrite option, make it FAT32 again, then try another card; under 2 MB/s with a piece under 32 KB: the test again later, or after a restart with the Wi-Fi off, before the card is judged; `busy`, `no 4 KB of DMA-capable internal RAM in one piece for the test's buffer`, its words giving the heap: that RAM is short, never a card fault, and the board must still be up -- a restart instead, `reset_reason=PANIC` after `memory allocation of ... bytes failed`, is a buffer the heap was not asked for, the firmware to fix |
| `probe card`: the 512-byte file written and read back from internal RAM, then from the LP RAM and the TCM, where malloc() puts a buffer once internal RAM is short, each of which the SD driver must copy through its own buffer | `ok probe problems=0`, with no `esp_cache_msync` line on the console | `written from LP RAM could not be written and read back`, with `esp_cache_msync(113): invalid addr or null pointer` on the console: the image lacks the card's buffer check (drivers/card.rs, "Buffers the DMA cannot take"), and a run's end can lose a write the same way; `never went through the card's buffer check`: the file read back, but the probe no longer tests the check, as FatFs no longer hands the driver the probe's own buffer |
| Power cuts, since unplugging the charger is the hard stop: `record id=1 duration_ms=2000`, then ten times `record id=<2 to 11> duration_ms=30000`, the charger unplugged each time between its `recorded` and `saved` lines | the board boots and the card mounts each time; afterwards, in a card reader, `fsck.vfat -n` finds no errors and recording 1's files are whole, each microphone's 288,512 bytes | twice unmountable: retire the card; errors on a second card too: the firmware's order of writes |

## The ESC's settings

Set once, so that the motor coasts whenever the throttle falls, as every stop assumes
([protocol.md](protocol.md#a-stop)). With the charger out, the DShot lead and its ground wire come
off the board's pins onto a one-wire link, such as AM32's
[Arduino PC link](https://github.com/AlkaMotors/AM32-MultiRotor-ESC-firmware/wiki/Arduino-PC-Link)
(a Nano, the signal on its D3); with the charger in, AM32's configuration tool reads the ESC's
firmware version and settings through it. No ESC found: the link's wiring.

Set "3D mode", the reversible one, off, and "Reversed" off until the motor's first turns show its
direction ([below](#first-turns-and-stops)), since MOTOR_PLUG fixes the leads' order; zero throttle
to coast where the firmware offers that, otherwise brake on stop and complementary PWM off; any
other brake off; sine start-up off, as AM32 reports no speed while it turns the motor that way,
which the `no_rotation` stop ([protocol.md](protocol.md#limits)) would take for a motor that does
not turn; the beacon off, to keep the silence recordings silent; telemetry on a timer off, where
offered, as the board asks for each packet ([pinmap.md](pinmap.md#the-esc-and-the-motor)); a current
limit near the charger's current at 9 V, if offered. Stuck-rotor protection may stay on: AM32 then
also cuts a motor it steps blindly too long, and the [spin-up](protocol.md#states)'s attempts, each
from zero throttle, and the loop's hold after them keep within its count. Note its setting and the
startup power with the rest, as both decide how a heavy propeller starts. Write them, read them
back, then the charger out and the leads back on their pins. **Leaves in config.json**, on the
device page's config.json panel, or `config set name=<name> text=<value>`
([above](#before-the-first-run)): the firmware and its version as `esc.firmware`, these settings as
`esc.settings`.

An unarmed AM32 ESC that gets no frame for 2 s restarts and plays its 0.6 s start-up tune at every
start, so in `idle`, when the board sends no frames, it may chirp about every 2.6 s (computed from
[AM32's source](https://github.com/am32-firmware/AM32)). The silence after the sweeps waits 3 s
past their `disarm`, so that the first restart's tune is over before it
([protocol.md](protocol.md#steps)); chirps every 2.6 s would fall in both silences alike. Before
the first silence is recorded, listen by ear for 10 s with the charger in and the board idle. If it
chirps, both silences would catch it: what to do is still to settle
([open questions](readme.md#open-questions)).

## Calibrating the load cell

Three numbers come from a known weight and the cell itself, with the board on for 15 minutes first
so that the cell is warm: `counts_per_gram`, `moving_mass_g` and `empty_counts`, the empty cell's
reading, against which the board weighs the propeller ([protocol.md](protocol.md#using-the-stand)).
[The parts](assembly.md#parts) list the weight, a printed pan and a printed rest.

1. The charger out: `get cell_rating_g` answers `cell_rating_g=100`, the TAL221's rating; if not,
   `set cell_rating_g=100` first, since a change clears the calibration.
2. Holding the seat, so the beam takes no push or twist: the vibration sensor off, hanging on its
   ribbon, and the seat's two screws out ([stand.md](stand.md#the-motor-on-the-cell)); the assembly
   raised just enough to slide the rest under, short of its floor meeting the cell, and set on it,
   every plug joined, paper passing all round the end block: `zero duration_ms=5000`, its mean E.
3. The rest out as it went in; holding the seat, its screws and the sensor's back in, the phase
   leads' loop and the ribbon's bow on their routes: `average duration_ms=10000`, its mean A.
4. Holding the bell, the pan in the propeller's place, under the washer and the lock nut: P, the
   same way; then the weight, m grams, centred on the pan: W.
5. `set counts_per_gram=<(W − P) ÷ m> moving_mass_g=<(A − E) ÷ counts_per_gram> empty_counts=<E>`,
   then `save`, and the pan off.

| Check | Expect | If not |
|---|---|---|
| `counts_per_gram`; `moving_mass_g` | 9,700-16,100, of either sign (computed from the cell's rated output, ±25 %, at the HX711's gain of 128); about 20 g, [stand.md](stand.md#the-motor-on-the-cell)'s estimate | far outside: another gain or channel, or a cell lead on the wrong pad; more than about 3 g off: something touches the free end, or a wire pulls |
| Each `average` line's `deviation` | about 35 counts, the HX711's own noise ([readme.md](readme.md#what-each-sensor-resolves)) | more: a loose lead, the cell's lead near the phase leads, or the ribbon's traffic, which TOWER_I2C_SOCKET's plug out silences |
| The pan as the cell weighs it, (P − A) ÷ `counts_per_gram`; the weight off, then on again | within about 0.1 g of its mass on the 0.01 g scale; `counts_per_gram` again within about 0.2 % | far off: a wrong m; a little: the cell still warming, or something touching the free end |
| `average duration_ms=10000` with no propeller on, then again with one weighed first on the 0.01 g scale, each time reading the setup page's "Last weighed on the stand": the page weighs nothing itself, it shows the last `zero`'s, `average`'s or start's weighing | a propeller of about 0 g, then of the scale's mass, each within the weighing's accuracy ([protocol.md](protocol.md#using-the-stand)) | far off: something touching the free end; "The stand has not weighed yet" after a restart: the calibration not saved |

The weight acts where thrust does, with the wires attached, so `counts_per_gram` takes in their
share of the load as thrust does; calibrated on the bare cell, thrust would read low by that share.
Its class matters little: the cell's repeatability and creep, about 0.1 % of 50 g, limit the result.
Calibrate again after any change to the moving parts or the wires' routes. **Leaves in
config.json:** the three numbers, with `save`; on the device page's config.json panel, or
`config set name=<name> text=<value>` ([above](#before-the-first-run)), the date as
`calibration.date`, the weight's mass as `calibration.known_mass_g` and the four averages as
`calibration.averages_counts.empty` (E), `calibration.averages_counts.assembly` (A),
`calibration.averages_counts.pan` (P) and `calibration.averages_counts.weight` (W).

## The INA226's shunt

The INA226's current comes from the shunt's value, the R010 fitted in the build
([assembly.md](assembly.md#6-the-ina226)): `get shunt_milliohm` answers `shunt_milliohm=10`, the
default; for another shunt, `set shunt_milliohm=<its value>` and `save`. The ESC's idle current
checks it ([First turns and stops](#first-turns-and-stops)). **Leaves in config.json:** the value.

## The wake probe

| Do | Expect | If not |
|---|---|---|
| The charger out, the board on a computer's USB, the cage off, the probe home in its socket: the mouth's place measured at the P+ barb's end, sleeve or not ([stand.md](stand.md#the-holder-the-cell-and-the-support)); `show telemetry=on`, then a gentle blow at the mouth from a hand's breadth | the place as stand.md gives it, or `stand.wake_radius_mm` and `stand.wake_height_mm` set to the place measured, on the device page's config.json panel, or `config set name=<name> text=<value>` ([above](#before-the-first-run)); `wake_pa` rising with each breath and falling back; a hard blow pins it near +546 Pa, with a `wake_full_scale` warning, harmlessly | negative: the tube on P+, the barb opposite the "1", instead of on P-, at the "1" ([pinmap.md](pinmap.md#the-sdp810)); unchanged: the P- tube kinked or its end closed, so that no air passes the sensor; `-` with a `wake_silent` warning: the SDP810's lead or TOWER_I2C_SOCKET's plug |

## The room's air

The BMP280 of the AHT20 and BMP280 module and the SHT45 give the air's density per dwell and the
pressure that corrects the wake's reading ([protocol.md](protocol.md#analysis)) once the BMP280's
offset is known; the module's AHT20, in the electronics' warm air, is read by `probe`, when
`sensor command=get` asks and every 2 s in a run, never for the room: each run's points.csv keeps
the three parts' own readings beside the room's, which the analyzer sets side by side
([analysis.md](analysis.md#the-rooms-sensors)). **The SHT45's slot is among the electronics too**, in
a perforated box whose air runs a few degrees warmer than the room's
([stand.md](stand.md#overview)): so the room's temperature is the SHT45's plus
`calibration.room_temperature_offset_c`, found below against a reference thermometer, and the room's
humidity the SHT45's moved to that temperature ([protocol.md](protocol.md#configjson), the
`calibration` row). **The BMP280 and the AHT20 have offsets of their own**, found from the same
reference reading: `calibration.bmp280_temperature_offset_c`, whose sum with the BMP280's own is the
room's temperature while the SHT45 does not answer -- a lead off, a failed part -- so that a run then
still has the room's temperature rather than one typed, though no humidity; and
`calibration.aht20_temperature_offset_c`, whose sum goes to the AHT20's columns made the room's alone, never the room's. Each run's
points.csv keeps each part made the room's beside its own, and the analyzer sets them against the
room's, so that a run shows whether the three still agree. An offset holds for the warmth it was
found in; moving the SHT45 out of the electronics' air is the better cure, its offset then set back
to 0.

| Do | Expect | If not |
|---|---|---|
| `scan` | an `item device` line for each part on the internal bus: 0x38 `aht20`, 0x40 `ina226`, 0x44 `sht45`, and 0x76 or 0x77 `bmp280`, whichever the module's strap sets, which the board finds by itself; then `ok scan devices=4` | an address missing: that part's jumpers on its column ([pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)), 0x38 and the BMP280's both missing, the module's VCC or GND; an address with `part=-`: a chip the stand does not expect, a module with other chips than the parts list's; `bmp280` at both 0x76 and 0x77: another chip at one of them, the board reading the one that answers a BMP280's chip id, 0x76 first |
| `probe aht20`, then `probe bmp280` | `ok probe problems=0` each, after one `item probe part=<part> problem=no ... text=well` line giving the reading the self-test took: the AHT20's temperature and humidity, the BMP280's pressure and its own temperature | an `item probe ... problem=yes` line saying what is wrong, a BMP280's naming the address it uses: not answering, its jumpers; a failed checksum, with the byte sent and the one computed: a sent byte that changes from probe to probe, the bus's rise below, the same every time, an AHT20 whose last byte is no CRC; a temperature outside -10 to 60 °C, a broken part |
| `get room_pressure_pa`, beside a nearby weather station's pressure reduced to sea level, less about 12 Pa for each metre the bench stands above the sea; again yearly, and whenever the BMP280 changes, the offset found for another chip set to 0 until then (`config set name=calibration.room_pressure_offset_pa text=0`) | within about 4 hPa: the station's less the reading, in Pa, as `calibration.room_pressure_offset_pa`, on the device page's config.json panel, or `config set name=<name> text=<value>` ([above](#before-the-first-run)), which the analyzer adds to the BMP280's pressure | `-` with a `room_silent` warning: the module's jumpers on column 1, or, the warning naming another chip id, no BMP280 at that address, another module (0x60 is a BME280's); further off: a station's pressure not reduced to sea level, or the bench's height |
| `sensor command=get`, or the device page's Sensors panel opened, the charger in for 15 minutes, so that the electronics are as warm as in a run, a reference thermometer in still air beside the cage at the propeller's height, outside the wall: the `sht45` line's `temperature_c`, the SHT45's own, beside the `bmp280`'s and the `aht20`'s, each its own part's, and its `room_temperature_c`, the room's, which the experiments take | `room_temperature_c` within a few tenths of a degree of the reference; the BMP280's and the AHT20's warmer, among the electronics; the BMP280's the room's only while the SHT45 does not answer, the AHT20's never | `-` with a `room_silent` warning: the SHT45's lead on column 2; a steady difference: the electronics' warm air reaching the SHT45's slot ([stand.md](stand.md#overview)), so set the reference less the SHT45's `temperature_c`, to 0.1 °C, as `calibration.room_temperature_offset_c`, -10 to 10 °C, on the device page's config.json panel or `config set name=calibration.room_temperature_offset_c text=-3.0` ([above](#before-the-first-run)), the SHT45 reading 28.1 °C beside a reference's 25.1 °C; the same `sensor command=get` then shows `room_temperature_c` at the reference's and the room's humidity above the SHT45's own, and the SHT45's own reading beside them for the next check, yearly and whenever the SHT45 or the box changes; a difference that wanders: the sun or a draught on one of them |
| The same reading, the reference beside the three: **each part's offset is the reference less its own `temperature_c`**, three subtractions from one reading, each to 0.1 °C or finer, as hundredths are kept: the SHT45's as above, the `bmp280` line's as `calibration.bmp280_temperature_offset_c` and the `aht20` line's as `calibration.aht20_temperature_offset_c`, each -10 to 10 °C, on the device page's config.json panel or `config set name=calibration.bmp280_temperature_offset_c text=-2.65`; for example, the reference 25.1 °C, the SHT45 28.1, the BMP280 27.75 and the AHT20 27.5 give -3.0, -2.65 and -2.4. An offset may stay at 0, the template's, until it is checked: its part's columns made the room's are then its own, and the report's "Above the room's" shows its warmth over the room's rather than a calibration's error. `sensor command=get` then | each line's `offset_c` the one set and, where it was found, its `room_temperature_c` within a few tenths of the reference: the SHT45's `room=yes`, the BMP280's `room=no`; `get room_temperature_from` `sht45` | an `error config set ... code=bad_argument` naming the member and its range: a typing mistake, or a part in the sun; a line's `room_temperature_c` still its own: the member's name mistyped, which `config` lists |
| The SHT45's lead off its column, a few seconds, then back, the Sensors panel open | `room_silent` for the SHT45; the `sht45` line `room=no` and empty, the `bmp280` line `room=yes`, `get room_temperature_from` `bmp280` and `get room_temperature_c` the BMP280's own plus its offset, the room's humidity `-`, the setup page's room line naming the BMP280 and asking no typed temperature; the lead back, the SHT45 the room's again at its next read | the room's temperature `-` with the SHT45 off: the BMP280 silent too, its jumpers on column 1; never the BMP280's: a firmware before 0.5 |
| The oscilloscope on SCL at the I2C block, the INA226, the AHT20 and BMP280 module and the SHT45 on it | each rise, from 30 to 70 % of 3.3 V, under 1,000 ns, near [pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)'s estimate | slower: more capacitance than estimated, the SHT45's lead the longest: a lower clock in the firmware |

## First turns and stops

The motor's first turns, without a propeller and under open-loop throttle, and every way of stopping
it, each stop with the motor turning. The adapter and its nut on, the cage home, the charger in; the
console sends `heartbeat` every 250 ms, since under manual control its silence stops the motor.
Until the pole count is set, `speed` is refused, so the motor turns by `throttle value=<n>`, held
low by `throttle_manual_max`; `set current_max_ma=1000` after each `arm` stops a stall at 1 A.

| Do | Expect | If not |
|---|---|---|
| The charger out, MOTOR_PLUG latched: a bench supply set to 1 V and 1 A across each pair of the ESC's motor pads, a meter's millivolts on the same two pads | the three alike, about 400 mV (an estimate): their mean, in ohms at 1 A, as `motor.resistance_ohm`, on the device page's config.json panel, or `config set name=<name> text=<value>` ([above](#before-the-first-run)) | one higher: a poor contact in the plug or a joint |
| Plug the charger in ten times, a few seconds apart | each time the voltmeter at 9 V, the ESC's tones once, no second set within about a second (later repeats, about every 2.6 s, are AM32 without frames: [the ESC's settings](#the-escs-settings)), and `supply_setting_v=9` in the `status` line | a second set within a second, a lower voltage or a restart: the trigger does not reach its setting with the ESC's capacitor on the rail ([the fix](pinmap.md#power)) |
| `status` | `state=idle`; `supply_mv` at the charger's voltage; `current_ma` about 15-40, the ESC's idle current (an estimate) | no voltage: the INA226's wiring; ten times the current: the module's R100 still on; negative: its IN+ and IN- swapped |
| `arm` | `ok arm`; after `show telemetry=on status=on`, `good_replies` about 50 in each `telemetry` line, `bad_replies` near 0; in each line too, `esc_temperature_c` near the room's temperature and `esc_voltage_mv` within a few hundred millivolts of `supply_mv` | `esc_silent`: the DShot lead, then, if frames leave and no reply decodes, the pull-up of [pinmap.md](pinmap.md#the-esc-and-the-motor); `supply`: no supply, more than the stand's 21 V, or the supply still settling, when arming a second later goes through; the `esc_` values `-` and an `esc_telemetry_silent` warning: the telemetry lead on row 34, or its return |
| `throttle value=40`, then up by 20 to the lowest throttle that turns the motor steadily | smooth; about 18,000 electrical RPM at 10 % if the motor has 7 pole pairs (an estimate); the current well under the seller's no-load 0.5 A; the cell's reading as with the motor still | stutters or will not start: a phase lead (a `no_rotation` stop if it will not start); near 1 A: something drags; the cell's reading moves: a lead pulls on the cell |
| The lowest throttle at which the bare motor holds its electrical speed within about 1 % for 10 s | it holds: note that speed for [the pole count](#the-pole-count) | no steady low speed: a poor joint in the phase leads |
| With the charger out, tape a light thread to the support so that its free end rests on the bell; the cage home, the charger in, the motor at that speed | the thread dragged counter-clockwise seen from above, through the lid, the way a usual propeller turns ([stand.md](stand.md#the-propeller-mount)) | the other way: "Reversed" ticked at [the ESC's settings](#the-escs-settings), then this row again |
| `stop` | `stop` with `reason=client value=usb`; the motor coasting, `supply_mv` steady; `arm` accepted at once: a client's own stop needs no inspection | it brakes, or the voltage rises: [the ESC's settings](#the-escs-settings) |
| The big red STOP on a phone's page, then the Escape key on a laptop's | each time a `stop` naming that page's client, the motor coasting | go no further |
| The heartbeats stopped with the motor turning: `tools/console.py <port> --seconds 12 --mute-heartbeat-after 8 arm "set current_max_ma=1000" "throttle value=<n>"`, n a throttle that turns the motor (the tool closed with Ctrl-C, or at the end of its commands, sends `stop` and `disarm` first: a `client` stop, not this one) | a `heartbeat` stop just over `heartbeat_usb_ms` after the last heartbeat, before the tool's own closing `stop` | go no further |
| `disarm` | the ESC's own failsafe stops the motor once the frames stop: note how long it takes | it runs on: the board's last resort cannot work ([protocol.md](protocol.md#a-stop)) |
| With the charger out, MOTOR_PLUG parted, all three phases open; the charger in, `arm`, `throttle value=40` | a `no_rotation` stop about 0.6 s after the throttle rises, nothing turning; `arm` then answers `inspection_needed` until the charger is unplugged; the charger out, the plug joined again | no stop within a second: go no further |
| The charger unplugged | the motor coasts and the board restarts; with the charger back, nothing turns until `arm` | go no further |
| The INA226's I2C lead unplugged at the board | an `ina226_silent` stop within about 0.3 s ([protocol.md](protocol.md#limits)); the lead back in, `supply_mv` back; then `arm` answers `inspection_needed`, as after any limit, until the charger is unplugged, as the next rows do | it runs on: the voltage, current and power limits are blind: go no further |
| Before a setting above 9 V is first used: the ten plug-ins again at it | as at 9 V, and the alarm: a banner on every page, `above_9v` among the flags | a trip: [the fix](pinmap.md#power); no alarm: go no further |
| The 5 V setting, below the ESC's rated range: the charger out, the trigger's switches at 5 V, a plain lead, which 5 V allows, the charger in; `arm`, then `throttle value=40` up to `throttle_manual_max`; the plain lead out before 9 V again | the voltmeter near 5 V; the motor turning steadily, or the ESC refusing to arm or cutting out (a `no_rotation` stop follows, as AM32 answers frames before it arms; `esc_silent` if it restarts): note it as `motor.runs_at_5_v` | — |

**Leaves in config.json**, on the device page's config.json panel, or
`config set name=<name> text=<value>` ([above](#before-the-first-run)): `motor.resistance_ohm` and
`motor.runs_at_5_v`, `yes` or `no`.

## The pole count

The board divides the ESC's electrical speed by the motor's pole pairs, which the blade-passing tone
confirms: a wrong count is a whole-ratio error on every speed. With the charger out, mount the first
propeller, a sturdy two-blade 100 mm print in PETG, inspected and balanced
([readme.md](readme.md#safety)), as [stand.md](stand.md#the-propeller-mount) shows; cage home,
charger in. `zero duration_ms=5000`; `arm`; then `throttle value=120`, then 160 and 200, recording
10 s at each (`record id=21 duration_ms=10000`, then 22 and 23) and noting the telemetry's
`electrical_rpm`. In each spectrum, from the analyzer, the blade-passing tone f is the strongest
line that moves with the throttle; for two blades, pole pairs = 2 × electrical RPM ÷ (60 × f).

Expect the same whole number at every throttle within 1 %, most likely 7, half the magnets seen
through the bell, and the thrust positive. A ratio that drifts: a motor tone taken for the blades';
twice or half the expected count: another order of the tone; thrust negative: the direction or the
propeller upside down. `stop` and `disarm`, then `set pole_pairs=<n>` and `save`, again after any
change to the motor or the ESC. **Leaves in config.json:** `pole_pairs`, with `save`; on the device
page's config.json panel, or `config set name=<name> text=<value>` ([above](#before-the-first-run)),
its check as `motor.pole_pairs_check` and the lowest steady speed, now in RPM, as
`motor.lowest_steady_rpm`.

**In the analyzer** ([operator.md](operator.md#bring-ups-recordings)): the three records with the
electrical RPM noted for each, `--electrical-rpm 21=<rpm>,22=<rpm>,23=<rpm>`, and `--blades <n>` for
a propeller of other than two blades; it gives the pole pairs at each throttle and, when they agree
on a whole number, `set pole_pairs=<n>` and the words for `motor.pole_pairs_check`. It leaves out
the motor's own electrical tones, whole multiples of the electrical RPM ÷ 60, which move with the
throttle too, and sets nothing when another line that moves with it, within 10 dB of the first,
gives another whole number, as
the shaft's once-a-turn tone does.

## The speed loop

The loop's gains, `kp` and `ki`, are tuned once on the motor alone, and the [throttle
ceiling](protocol.md#the-supply) is shown to hold. The propeller off, the cage home; disarmed,
`set speed_cap_rpm=<n>` a little above the top speed to try, within a [motor-alone run's
limit](protocol.md#points); `arm`; `speed rpm=3000`, then 10 % higher each time to the cap and
back down.

| Check | Expect | If not |
|---|---|---|
| The start from rest, `show telemetry=on status=on` before the first `speed` | the [spin-up](protocol.md#states)'s throttle, 136 at 9 V, in every `telemetry` line until the set point leaves 0, within about 0.2 s, `electrical_rpm` above 0 from the first line; no `throttle_limited` among the `status` line's flags in the seconds after, the hold at 252 after a spin-up never reached | a `no_rotation` warning, a start attempt failed, the throttle 0 and then 204: the motor alone starts at once, so a phase lead or [the ESC's settings](#the-escs-settings); the flag just after the start: the hold reached, by a `ramp_up_rpm_per_s` above its default or a kv far from the motor's |
| Each step | settled ([the settle test](protocol.md#steps)) in about 5 s with little overshoot | it swings: halve `kp`; it creeps: raise `ki`; it starts far off: kv is far from the motor's |
| Every step up to the cap | no `throttle_limited` among the `status` line's flags; no restart | the flag: a low voltage, or kv far above the motor's; a restart: a lower `ramp_up_rpm_per_s` |
| The ceiling: disarmed, `set throttle_margin=0.8`; `arm`, `speed rpm=<the cap>`; afterwards `speed rpm=0` and `disarm`, then `throttle_margin` back to its default | the throttle held at `throttle_max`, `throttle_limited` among the flags, the speed near 0.8 times the cap | the speed at the cap: there is no ceiling: go no further |
| A spin-up that never turns: `disarm`, the charger out, MOTOR_PLUG parted, all three phases open; the charger in, `arm`, `show telemetry=on`, `speed rpm=3000` | in the `telemetry` lines, `electrical_rpm` 0 throughout and the throttle 136 to 0.5 s, 0 to 0.8 s, 204 to 1.3 s, 0 to 1.6 s, then 252, at 9 V, a `no_rotation` warning at each failed attempt; a `no_rotation` stop 2.1 s after the throttle first rose, `value=2100` or a few ms more as the passes fall, the last warning after it naming the throttles 136, 204 and 252; `arm` then answers `inspection_needed` until the charger is unplugged; the charger out, the plug joined again | no stop by 2.6 s, or a throttle above 252: go no further |
| A spin-up against a held rotor: the charger out, the bell blocked against turning by something fixed in place, a strap or a wedge, never a hand; the cage home, the charger in, `arm`, `set current_max_ma=1000`, `show telemetry=on status=on`, `speed rpm=3000`; the charger out before the block comes off | the throttle 136, 204 and 252, 0.5 s each, 0 for 0.3 s between them; `current_ma` at most about 0.4 A (an estimate); a `no_rotation` stop 2.1 s after the throttle first rose, `value=2100` or a few ms more; the bell barely warm | a `current_high` stop: the stall draws far more than estimated, so look at the motor's resistance before a heavy propeller; no stop by 2.6 s: go no further |

`save` keeps the gains. **Leaves in config.json:** `kp` and `ki`.

## The microphones

That each microphone records cleanly at its [place](stand.md#the-microphones-places), on the bus
config.json's `microphone_buses.top`, `microphone_buses.plane` and `microphone_buses.bottom` give
it, as [pinmap.md](pinmap.md#the-microphones) wires them, how the three differ in sensitivity, and
that the lamps in the cage light.
Recordings land in the card's `manual/`, where the Python tool fetches them with `file get`.

| Do | Expect | If not |
|---|---|---|
| The charger in, every plug in | MIC_TOP_LAMP, MIC_PLANE_LAMP, MIC_BOTTOM_LAMP and SDP810_LAMP lit alike, each by the part it shows; with its plug out, each is dark | one dark, or clearly dimmer than the others, with its plug in: a supply core broken on its lead (a microphone's clocks then feed it through the chip), the plug, or the LED the wrong way round |
| `record id=31 duration_ms=2000` | `recorded` with `dropped=0`, then `saved` with `files=4`: three of 288,512 bytes and the vibration's, about 30 kB | dropped frames: the firmware; a position missing: `microphones`, or a `microphone` or `audio_overrun` warning naming it (a kept microphone whose bus is not running refuses the whole `record`, and `probe` says why); `files=3`, the three microphones' files whole: the vibration sensor not streaming, which its `vibration_silent` warning, given once, at boot when the sensor is missing, has already told ([the vibration sensor](#the-vibration-sensor)) |
| Fingers snapped by each microphone in turn, during `record id=32 duration_ms=10000` | a clean signal, loudest in that position's file | silence: that microphone's lead or socket; loudest in another's file: two plugs swapped at the sockets, or `microphone_buses` not as the sockets are wired, or a `config` warning, said when the file was read or a bus set, that it could not be taken; spikes: the lead ([pinmap.md](pinmap.md#the-microphones)) |
| `record id=33 duration_ms=10000`, the motor still and the ESC unarmed; the A-weighted levels from the analyzer | between the microphones' own 33 dB(A) ([readme.md](readme.md#what-each-sensor-resolves)) and the room's level, the three within a few dB | far below: the conversion; all about 6 dB off: one bit misaligned, which `probe` names; one high: a faulty module |
| `listen`, the motor still and the ESC unarmed | `ok listen` with a level for each microphone, between the microphones' own 33 dB(A) and the room's | `-` for one: `probe` says why; a level plus that microphone's offset in config.json far from the analyzer's for `record id=33`, the room as it was: the board's own A-weighted levels. `listen` takes the offsets off, and the analyzer takes none off a loose `manual/` file, so the two levels are equal as they stand only before the swap test has set the offsets |
| The board on a plain lead with `wifi off`, then, after `wifi on`, on the charger with a page open: each time `average duration_ms=10000` and 10 s recorded | the cell's `deviation` about 35 counts both times; no comb of lines 9.77 Hz apart, the access point's beacons | the comb, or more noise with the radio on: a lower `power_dbm`; more noise on the charger: the Mini360 further from the HX711 and the leads |
| The motor still, the display's jumpers off at its header, then on again, the board unplugged for each change: each time `average duration_ms=10000` and 10 s recorded (`record id=34 duration_ms=10000`, then `id=35`) | the cell's `deviation` about 35 counts both times; in the analyzer, the same spectra | a line at the panel's frame rate, about 70 Hz, or its line rate, about 22.7 kHz: the display's jumpers further from the microphones' sockets; more noise on the cell: further from the HX711 |

**The swap test**, once per build and after a microphone changes: a small loudspeaker on the base
plays pink noise, every one-third-octave band from 100 Hz to 10 kHz 20 dB above the silence. Record
10 s; swap two modules, each with its lead, between their outlines, and plug each lead into the
socket of its new place, so that each place keeps its bus; record 10 s; swap back. Half the change
in the two places' level difference is the microphones' difference, within
[±3 dB](readme.md#what-each-sensor-resolves) and within a few tenths of a dB on a repeat; more: a
faulty module or a blocked port. The third against the first the same way. **Leaves in
config.json**, on the device page's config.json panel, or `config set name=<name> text=<value>`
([above](#before-the-first-run)): the offsets in dB, as `calibration.microphone_offsets_db.top`,
`calibration.microphone_offsets_db.plane` and `calibration.microphone_offsets_db.bottom`. The board
takes each off its microphone's levels from then on -- the status line's, `listen`'s and every
experiment's points.csv -- as the analyzer takes it off its own, so that the analyzer's check of
points.csv's levels agrees.

**In the analyzer** ([operator.md](operator.md#bring-ups-recordings)), the swap test's records are
`record id=36 duration_ms=10000`, the silence with the loudspeaker off; 37 and 38, the pink noise
before and after top and plane are swapped; 39 and 40, before and after top and bottom are swapped;
`--swap-test <silence>,<before>,<after>,<before>,<after>` names other records, and given twice is a
repeat. It gives each offset as the `config set` that sets it, in the board's sign, none beyond
±3 dB, and a repeat's as the mean of the two. Record 33 is held to `listen`'s levels with
`--listen top=<dB(A)>,plane=<dB(A)>,bottom=<dB(A)>`, each as `ok listen` gave it before the swap test
set the offsets, or after it plus that microphone's offset, and `--room-test <id>` names another
record; records 34 and 35 are overlaid and the second held to no display line the first lacks,
`--display-test <off>,<on>` naming others and `--overlay <a>,<b>` any two. The Wi-Fi row's two
recordings, `record id=44 duration_ms=10000` with `wifi off` and `id=45` with it on, are overlaid with
`--overlay 44,45`; every microphone's file is held to no beacons' comb.

## The vibration sensor

That the vibration sensor answers, reads every sample once and lies as mounted, and that the
SDP810's reads fit between its own on the tower's bus at 384 kHz; the motor still, the logic
analyzer and the oscilloscope at TOWER_I2C_SOCKET on the perfboard.

| Do | Expect | If not |
|---|---|---|
| The charger in | the QMI8658C among the screen's boot checks; no `vibration_silent` warning after `boot`; telemetry's `vibration_mg` a number, not `-` | the ribbon, TOWER_I2C_SOCKET's plug or the order of its cores ([pinmap.md](pinmap.md#the-qmi8658c)) |
| The logic analyzer on SDA and SCL, the SDP810 streaming | polls of the counter's low byte at address 0x6A or 0x6B, which ADO's level and the chip's version pick (the firmware tries both) and, at each step, one 6-byte burst from register 0x35; three SDP810 reads at 0x25 in each 50 ms, each straight after a burst, never between a poll and its burst; every gap between two transactions under about 46 µs at 1,880 samples/s, 62 µs at 1,793.6 and 38 µs at 1,974, with the SDP810's reads (computed; [protocol.md](protocol.md#analysis)), the rate as the vibration file's header gives it | no bursts: the ribbon's SDA or SCL; longer gaps: the firmware's I2C driver |
| The oscilloscope on SDA and SCL, the SDP810 streaming | each rise, from 30 to 70 % of 3.3 V, under fast mode's 300 ns, near [pinmap.md](pinmap.md#the-qmi8658c)'s estimate; the real SCL frequency, noted | slower: the 2.2 kΩ pull-ups at TOWER_I2C_SOCKET |
| A page open, `show telemetry=on`: `record id=<51 to 60> duration_ms=30000` ten times, the card writing between them | in the analyzer, no gap in any vibration file's counter channel and no `vibration_lost` flag in the telemetry; each file's rate within 1,700-1,975 Hz; 3-5 mg RMS on each axis, more in z, with a peak near the vertical mode, if the bench shakes; the means, z within ±0.2 g of +1 g, x and y within ±0.2 g of 0 | gaps: the gaps between transactions of the second row, which only the firmware can shorten; z off: the module not flat under the seat, or not mounted parts down with its pins towards the holder as [stand.md](stand.md#the-holder-the-cell-and-the-support) has it, or `stand.vibration_axes` not as it lies: the firmware writes the files in the axes that member gives, `-x,y,-z` until it is set and when it is not a right-handed set, with a `config` warning |

**In the analyzer**, with no option ([operator.md](operator.md#bring-ups-recordings)), every loose
vibration file is held to the last row's gaps, rate and means in the axes the board wrote it, the
stand's; its RMS only in records 51 to 60, or those `--vibration-test` names, with the lines that
hold it named and z's line near the vertical mode listed: any other record's stand moves or is not
asked about.

## The tap test

The stand's resonances, which no dwell should sit on ([the setup warns](protocol.md#points) near
one), ring in the recordings. The charger out, a plain lead, the cage home, its lid off: tap with a
pencil three or four times, a second apart, while recording; read the spectrum just after each tap.

| Tap | Expect | If not |
|---|---|---|
| The motor's top, during `record id=41 duration_ms=5000` | a clear peak near the vertical mode that [stand.md](stand.md#checks) estimates, strongest in the vibration file's z, then in the sound; with `moving_mass_g` and the part of the cell that moves with it, as stand.md adds it, the cell's stiffness, the mass times the square of the mode's angular frequency, and so its [deflection](readme.md#open-questions); the ring-down in z, its damping | far below it: a loose screw at the free end, a cell softer than estimated, or the glue joint; `vibration_full_scale`: a lighter tap |
| The motor's side, across the cell and then along it (ids 42 and 43) | the motor rocking on the cell, several hundred hertz, in the vibration file's y, then x; the holder's sway that [stand.md](stand.md#checks) estimates, in the sound | many peaks in a band, or the sway far lower: the base is not clamped firmly |

**Leaves in config.json**, on the device page's config.json panel, or
`config set name=<name> text=<value>` ([above](#before-the-first-run)): the peaks in Hz as
`stand.modes_hz`, separated by commas, and the day as `stand.modes_date`; again after a change to
the moving parts.

**In the analyzer** ([operator.md](operator.md#bring-ups-recordings)): `--moving-mass-g <grams>`,
the parameter `moving_mass_g` as `get moving_mass_g` gives it, for the cell's stiffness, and
`--tap-test <top>,<across>,<along>` for other records; it reads the holder's sway in the side's
sound, and gives the modes to set as `stand.modes_hz`, with `stand.modes_date` to type, when every
check of the tap test is as expected.

## The first baseline

The whole chain on the motor alone: its points give kv, which this firmware does not work out yet
(the kv row below), and it becomes the first propeller's base. On the
setup page, a new experiment with nothing on the shaft, a baseline, at 9 V: start at 1.2 times the
lowest steady speed, top as high as the page accepts ([protocol.md](protocol.md#points)), 1,500 RPM
steps, down leg offset by half a step.

**Real runs** are on (`REAL_RUNS` in firmware/src/sequencer.rs; [protocol.md](protocol.md#steps)),
since the first runs with the motor and the cell; with it off, a baseline that is not a dry run
records its silence and ends. This section, [the watch](#the-watch) and the cage's effect need it
on.

| Check | Expect | If not |
|---|---|---|
| The run page through the sweep, and a console with `show status=on`, attached before Start, as opening the USB port can reset the board, or over telnet | every point settled, most in about 5 s; no `event kind=zero_drift`, points.csv's `zero_after` rows unflagged; thrust near zero; power rising with speed; the status lines' `supply_mv`, the home page's Voltage, steady, the down legs too | unsettled: [the speed loop](#the-speed-loop); `zero_drift`: the motor's warmth, or a lead moved; thrust rising with speed: the bell's draught on the cell, or a touch; the voltage rising: the ESC brakes, or a slower `ramp_down_rpm_per_s` |
| The logic analyzer on the display's CS, DC, SCK and SDI through a dwell | no activity inside the dwell's window; a redraw before it | a redraw inside: the firmware |
| points.csv's `cell_deviation` | near the motor-still value, about 35 counts | rising with speed: the phase leads near the cell's lead |
| kv, which this firmware does not measure yet: the analyzer's for the baseline, the report's "kv measured" or experiments.csv's `kv_rpm_per_v` ([protocol.md](protocol.md#the-base)'s slope, [analysis.md](analysis.md#the-analyzer)), then `set kv=<value>` and `save` | within about 10 % of the motor's rating | 12-17 % off: the pole count |
| The files | a WAV file for every dwell and position, a vibration file for every dwell, and both for each silence; no `card_error` | [the card](#before-the-first-run) |
| The report the run ended with ([protocol.md](protocol.md#the-report)): `experiment list`, and the baseline's events.csv | `report=yes` beside the baseline; events.csv's last row its `event kind=report`, `results.json written`, every dwell counted, in under 3,000 ms, `begun with <m> KB of internal RAM free, <d> KB of it DMA-capable, <k> KB in one piece`: m well above the 48 KB a report begins with, some 5 to 10 KB under what the Wi-Fi start event said at boot -- the run's sequence, the journal's copy of the device's settings and its channel of events.csv's rows, held until the run's files close -- d at least 15 and k at least 5, the report's three 4 KB buffers; d and k, never measured before this image, noted beside the Wi-Fi start event's, to set the 20 KB the guard keeps for the Wi-Fi on the RAM the DMA reaches. m counts the LP RAM and the TCM, which no DMA reaches and malloc() hands out last, 32,628 and 8,080 bytes in the boot's heap, at most about 40 KB free together (its log rounds them down to 31 and 7 KiB): the runs' ends that said 54 to 56 KB free, before the watch gave its last dwell's samples back, left the L2 memory, d, at least about 14 to 16 KB of it, and with those 12 KB back d should be some 27 to 29 KB, about m less 40 while the LP RAM and the TCM are still free | `results.json not written, <n> KB free`, or `..., <d> KB of it DMA-capable, <k> KB in one piece`, or `(busy)`: the internal RAM short, or the part of it the DMA reaches, `report id=<id>` writes it now; m, or n, 15 KB or more under the Wi-Fi start event's: something held through the run that is not given back, as the watch's samples of the last dwell once were, the firmware's RAM to look at; d well under the Wi-Fi start event's while m is not: the run's blocks went to the RAM the DMA reaches, which the card's and esp_hosted's buffers need; another reason: its words |
| `report id=<id>` for the baseline on the console; the Wi-Fi start event's free internal RAM, `<m> KB of internal RAM free, <d> KB of it DMA-capable, <k> KB in one piece`, noted with this image and with the one before it | `ok report id=<id> duration_ms=<n>`, n under 3,000, its results.json the same but for `made`, and for `card_bytes` and `warnings`, which take in the rows the run's end added to events.csv after its report, a warning said while it was written among them; about as much free as with the one before it: the card thread's stack is 16 KB, as before the report, which takes its RAM only while it writes, beside what the images between the two keep; and well above the 48 KB a report begins with, d well above 15 and k above 5 | over 3,000 ms: a slow card, or more rows than planned; several KB less: what else this image keeps; near or under 48 KB, or d near 15: the run's end and `report` will say so or answer `busy`, the firmware's RAM to look at |
| The card thread's stack, in the words of each report's event: `the card's thread kept <n> bytes of its stack`, the least it has had free since the boot, the report's path the deepest it runs | n about 7,000: the report's deepest path, summed from the image's stack frames, leaves about 7 KB of the 16 KB | under 6,000: the path deeper than its frames say, or another job's deeper, `STACK_BYTES` in firmware/src/drivers/card.rs to raise; about 4 KB or less, at once |
| The ZIP from the experiments page, timed | about 940 KB/s ([protocol.md](protocol.md#download)) | well under it, about 500 KB/s or less: a weak signal, or take the card to a reader |
| The analyzer on the ZIP | its check of the board's means passes, and its check of results.json, `results_json` passed in experiments.csv ([analysis.md](analysis.md#the-analyzer)) | the board's numbers are not trusted until they agree |
| `clients` | each page's `longest_gap_ms` under 1,000 | longer: a busy channel, or a device's power saving |
| The motor, the charger out | warm, not hot | over about 50 °C: longer pauses between runs |

`set heartbeat_wifi_ms=<three times the longest gap>`, within its [range](protocol.md#parameters),
then `save`. **Leaves in the device's config.json:** `kv` and `heartbeat_wifi_ms`, with `save`;
beside `kv`, the baseline's id as `parameters.kv_source`, on the device page's config.json panel, or
`config set name=<name> text=<value>` ([above](#before-the-first-run)).

## The watch

The watch's rules, the inspection after its stops and the pages' link-loss stops, tried on the motor
alone before a propeller turns in an experiment, in short baselines with dwells near 10,000 RPM. The
console is attached before each that uses `trip` ([protocol.md](protocol.md#transport)). The rows
below need real runs, on since the first runs with the motor and the cell
([protocol.md](protocol.md#steps)): with them off, a baseline that is not a dry run ends after its
silence, and `trip` answers `not_armed`.

| Do | Expect | If not |
|---|---|---|
| `trip rule=watch_power` in a dwell ([protocol.md](protocol.md#commands)) | `stop` with `reason=trip value=watch_power`; zero throttle in the next frame; the speed falling with `supply_mv` flat; the recording written as it stands; the run page's red banner | the motor brakes: [the ESC's settings](#the-escs-settings) |
| `experiment retry` | refused, `inspection_needed`; then `experiment retry inspected=yes` accepted, as is the page's Retry once its confirmation is given | accepted without: go no further |
| `trip rule=watch_sound`, then `trip rule=watch_speed`, then `trip rule=watch_vibration`, each after a retry | each a stop naming its rule | — |
| The vibration ceiling, the motor alone under manual control: `set vibration_limit_g=1`, `arm`, then `speed rpm=17000`; afterwards `set vibration_limit_g=11` | a `stop` with `reason=vibration_high value=y:1.<nn>:1:<rpm>` between about 9,700 and 12,700 RPM, where the motor alone's y passes 1 g in the base kept now, of 2026-12-22 (0.59 g at 9,700 RPM, 1.03 g at 11,200, only just over, and 1.46 g at 12,700; the ceiling judges the last half second, 1,000 RPM of the ramp, so the stop may come past 11,200; the base of 2026-12-21 passed 2 g between 14,750 and 15,700 RPM, before the screws holding the motor were replaced); zero throttle in the next frame | the motor reaches 17,000 RPM: go no further |
| A trip, then the charger unplugged and plugged in again | the board boots with the experiment `interrupted`; Retry on the run page ("Retry the interrupted experiment ...") asks for the inspection, then continues it from that sweep | Retry without the confirmation: go no further |
| The console detached and one page open: close it | a `heartbeat` stop at once | it runs on: go no further |
| Lock the phone, or carry it out of range | a `heartbeat` stop within `heartbeat_wifi_ms` | it runs on: go no further |
| The page in a background tab | no stop | that browser does not answer the board's pings in the background: use another |
| The headroom, after [the cage's effect](#the-cages-effect): points.csv over the baseline's and the first propeller's sweeps | each rule's largest excursion at a point under about half its band | find the cause before widening a band, on the device page (Settings) or with `set` and `save` |

`trip rule=watch_thrust` comes in the cage's effect, the rule being off on the motor alone.
**Leaves in config.json:** any threshold changed. Again after a change to the ESC or the firmware.

## The cage's effect

What the cage itself changes in thrust and power, measured with the first propeller, whose
first experiments also show the range and power rules at work. A pen line across its hub and the
adapter shows a slip; the rules of [readme.md](readme.md#safety) hold throughout.

| Experiment | Expect | If not |
|---|---|---|
| The cage home, 9 V, the first baseline as base, a top low enough that the unloaded speed the throttle ceiling allows stays under the propeller's strength limit, as the setup page shows (for 100 mm, 12,000 RPM at most); `trip rule=watch_thrust` in one dwell, then Retry | thrust positive and within ±50 % of [readme.md](readme.md#ranges-and-expected-numbers)'s numbers; every point settled; in the analyzer, the once-per-revolution tone within 6 dB of the baseline's and the bottom microphone like the others below a few hundred hertz | unsettled: tune `kp` and `ki` again under load; a louder tone: balance the propeller again; broadband noise at the bottom microphone, growing fast with speed: wind on its port, so a thicker foam cap |
| The same with the cage lifted off and set beside the base, its microphones unplugged (a `microphone_silent` warning each, and no sound watch), the first as its base; nobody near, the operator on the pages out of the rotor plane | the analyzer's thrust and power deltas to the base ([analysis.md](analysis.md#the-analyzer)): the cage's effect, the same in every run of one diameter | — |
| The cage home, the same top as above (for 100 mm, 12,000 RPM at most), `range_percent` at 30 on the device page (Settings, its Parameters list, or `set range_percent=30` on a console) before Start, if `moving_mass_g` is under about 24 g (a heavier assembly passes 30 % at rest, or turns above this top: then the power rule alone); then again with `power_soft_percent` at 25 instead (about 6.8 W at 9 V with a 3 A charger, near 11,000-11,700 RPM by [readme.md](readme.md#ranges-and-expected-numbers)'s model); each back to its default after, the same way | the up leg turns once the thrust passes the moving mass plus 30 g, near 11,600 RPM (an estimate), then once the power passes the soft limit; the down leg goes on, and the page and the report name the limit | a stop, or a leg that climbs past a point whose thrust in points.csv passed the moving mass plus 30 g, or whose power passed the soft limit: the firmware |
| The first experiment's setup again, three sweeps, no trip; in one dwell, a cup set over P-'s hood for a few seconds, `show telemetry=on` | points.csv's `wake_pa` within about ±0.5 Pa at the zeros, positive and rising with speed at every dwell; in the analyzer, its ratio to the average loading ([analysis.md](analysis.md#thrust-and-efficiency)) the same from sweep to sweep within a few percent; telemetry's `wake_pa` with no step under the cup; no `i2c` warning or `i2c_error` flag | a zero off: a draught at P-'s hood; negative: the tube on the wrong barb; near zero throughout: the probe lifted out, the P- tube kinked or its end sealed, or the mouth out of the wake; a drifting ratio: a leak at the P- barb, or the probe not home in its socket; a step under the cup: the cage's outflow reaches P-, so turn the hood's opening away; an `i2c` warning: the SDP810's lead too near the phase leads, or a poor joint on it |

**Leaves in the device's config.json:** nothing; the experiments and their reports stay on the card.
