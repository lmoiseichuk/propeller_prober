# Pins and connections

This page holds every P4 pin the stand uses and every wire between the parts, section by section;
the parts are listed in [assembly.md](assembly.md#parts). Dupont jumpers join the perfboard and the
display to the IO board's pins, one for each P4 end below; the tower's leads, from the cage and the
base, end in [plugs](assembly.md#the-plugs-between-the-tower-and-the-perfboard). The drawings follow
the tables: change one, then run [tools/wiring.py](../tools/wiring.py). The firmware takes its pins
from [firmware/src/pinmap.rs](../firmware/src/pinmap.rs), which a test holds to the table below.

![Every part and wire](wiring.svg)

*The bench from above, not to scale; each wire is one row of a table below.*

Colours: red for a positive supply, black for ground, yellow for clocks, blue for data, purple for
word select and the display's CS, DC and RESET, orange for the DShot line, brown for the motor's
phases, grey for USB cables; the load cell's leads keep their own (red E+, black E-, green S+,
white S-). Heavy leads are 0.5 mm² (20 AWG) or thicker.

## The P4's pins

| pin | use | goes to |
|---|---|---|
| GPIO4 | the display's SPI clock (SCK) | DISPLAY.SCK |
| GPIO5 | the display's SPI data out (MOSI) | DISPLAY.SDI |
| GPIO7 | the internal bus's I2C data (SDA), 100 kHz | INA226.SDA, AHT20_BMP280.SDA, SHT45.SDA |
| GPIO8 | the internal bus's I2C clock (SCL), 100 kHz | INA226.SCL, AHT20_BMP280.SCL, SHT45.SCL |
| GPIO20 | the HX711's data out (DT) | HX711.DT |
| GPIO21 | the HX711's clock (SCK) | HX711.SCK |
| GPIO22 | the tower's I2C data (SDA), 384 kHz | TOWER_I2C_SOCKET.SDA |
| GPIO23 | the tower's I2C clock (SCL), 384 kHz | TOWER_I2C_SOCKET.SCL |
| GPIO28 | I2S bus 0, bit clock (SCK) | MIC_PLANE_SOCKET.SCK |
| GPIO29 | I2S bus 0, word select (WS) | MIC_PLANE_SOCKET.WS |
| GPIO30 | I2S bus 0, data in (SD) | MIC_PLANE_SOCKET.SD |
| GPIO31 | I2S bus 2, bit clock (SCK) | MIC_BOTTOM_SOCKET.SCK |
| GPIO32 | I2S bus 2, word select (WS) | MIC_BOTTOM_SOCKET.WS |
| GPIO33 | I2S bus 2, data in (SD) | MIC_BOTTOM_SOCKET.SD |
| GPIO34 | the ESC's telemetry in: UART1's RX, 115200 baud | ESC.TLM |
| GPIO36 | the display's chip select (CS), held high through reset by the board's pull-up | DISPLAY.CS |
| GPIO37 | the display's data in (SDO), read back for its probe; the ROM's boot print goes out here while the display's SDO is open | DISPLAY.SDO |
| GPIO38 | the display's data or command select (DC); UART0's RX, so the console runs on USB Serial/JTAG only | DISPLAY.DC |
| GPIO49 | I2S bus 1, bit clock (SCK) | MIC_TOP_SOCKET.SCK |
| GPIO50 | I2S bus 1, word select (WS) | MIC_TOP_SOCKET.WS |
| GPIO51 | I2S bus 1, data in (SD) | MIC_TOP_SOCKET.SD |
| GPIO52 | DShot: the ESC's commands out and its speed back, on one wire | ESC.PWM |
| VIN | the board's 5 V input | DIODE.K |
| USB_CDC | the USB console and flashing | HOST.USB |

GPIO7 and GPIO8 are the P4's I2C controller 0, GPIO22 and GPIO23 its controller 1, the board's own
parts on neither. GPIO4 and GPIO5 are the pad JTAG's MTMS and MTDO, idle with JTAG on USB. Of the
strapping pins
([ESP32-P4 datasheet](https://www.espressif.com/sites/default/files/documentation/esp32-p4_datasheet_en.pdf),
tables 3-3 and 3-7), GPIO34 is read only with an eFuse never burnt, so the ESC may hold it at reset;
GPIO36 is read only with BOOT held, and GPIO38 only with GPIO35 and GPIO36 both low, which the
board's pull-up on GPIO36 (its R3) rules out while nothing pulls GPIO36 low at reset; GPIO35 is
BOOT, read for its 5 s hold with its own pull-up on, the board's R24 not fitted: never loaded.
Spare: GPIO48, on the card's IO supply (only a load that takes it); RST stays empty. The board itself uses GPIO3 (its LED), GPIO9 and GPIO12 (its
microphone), GPIO6, GPIO14 to GPIO19 and GPIO54 (Wi-Fi), GPIO24 and GPIO25 (USB) and GPIO39 to
GPIO45 (the card).

## Power

![The power wiring](wiring_power.svg)

*The charger, trigger, voltmeter, Mini360, diode, INA226, ESC and P4 in colour, the rest faded.*

The charger's cable goes into the PD trigger, which asks for one fixed voltage
([protocol.md](protocol.md#the-supply)), set by its three switches as [its guide](usb_pd.png)
shows, and passes it to its output. The voltmeter across that
output shows what the charger and the trigger's switches produced, without the pages; ahead of the
INA226, its own draw is not counted. Heavy leads carry the ESC's supply from the trigger through
the INA226 to the ESC and back; the Mini360 takes a thin branch and feeds the board's VIN through
the diode, which keeps a computer's USB from driving back into it. Two fixes, on the perfboard, if
ever needed: if the charger trips at plug-in on the capacitor's charge, a soft start ahead of the
INA226, a P-channel MOSFET whose gate ramps on over 5-10 ms; if the board resets when the motor
starts, about 100 µF across the diode's cathode and the Mini360's OUT-, or a ferrite in the VIN lead.

| from | to | colour | note |
|---|---|---|---|
| CHARGER.USB-C | PD_TRIGGER.IN | grey | the USB-C cable of [the parts list](assembly.md#parts) |
| PD_TRIGGER.OUT+ | VOLTMETER.+ | red | the meter's red lead; a 3-wire meter's measuring lead too |
| PD_TRIGGER.OUT- | VOLTMETER.- | black | the meter's black lead |
| PD_TRIGGER.OUT+ | INA226.IN+ | red | heavy lead, twisted with the return |
| ESC.LiPo- | PD_TRIGGER.OUT- | black | heavy lead: the return of the ESC's and the Mini360's currents |
| PD_TRIGGER.OUT+ | MINI360.IN+ | red | 0.25 mm² or thicker |
| MINI360.IN- | ESC.LiPo- | black | on the pad with the return lead: the one ground joint ([below](#grounds-and-levels)) |
| MINI360.OUT+ | DIODE.A | red | on the perfboard |
| DIODE.K | P4.VIN | red | power block, row 2; twisted with the next |
| MINI360.OUT- | P4.GND | black | power block, row 2: the GND beside VIN; RST, in row 1, stays empty |

## The ESC and the motor

![The ESC's wiring](wiring_esc.svg)

*The ESC, its capacitor, MOTOR_PLUG, the motor, the Mini360 and the P4 in colour, the rest faded.*

The ESC takes the supply on its LiPo pads, with the capacitor across them, and drives the motor's
three phases on heavy leads through MOTOR_PLUG (pins A, B, C), a latched servo connector beside it
that fixes their order: the direction is AM32's setting ([bring-up](bringup.md#the-escs-settings)).
Each phase carries up to about 3 A RMS through the plug in steady running at 9 V, more above it
(estimates). GPIO52 sends bidirectional DShot and hears the ESC's electrical speed on the same wire:
it transmits push-pull, then is released to an input with the P4's internal pull-up while the ESC
answers. The ESC has no signal-ground pad, so the signal's return is a wire from the Mini360's OUT-
to the GND pin beside GPIO52 on its row, twisted with the signal as far as the perfboard. The
firmware holds the line low while the ESC is unpowered ([protocol.md](protocol.md#states)). If the
ESC's replies do not decode, add a 1 kΩ pull-up from the signal to 3.3 V on the perfboard.

GPIO34 hears the ESC's telemetry pad, TLM: a 10-byte packet at 115200 baud, sent by AM32 whenever a
DShot frame sets its telemetry bit, which the firmware does once a telemetry line
([protocol.md](protocol.md#telemetry-and-status-lines)). It holds the ESC's temperature, which
nothing else on the stand measures, and its voltage, current, consumption and speed, which the
INA226 and the DShot replies measure finer; the board keeps the temperature alone, as this ESC's
voltage and current are not measurements ([protocol.md](protocol.md#the-escs-speed-and-packet)).
GPIO37 would pass the ROM's boot print to the pad, and
GPIO48 is on the card's supply, so neither takes it. AM32 drives the line only while it sends and holds
it up with its own pull-up between packets, so GPIO34 takes no pull-up and puts no current into the
pad of an unpowered ESC. Its return is a wire of its own, as the DShot signal's is.

| from | through | to | colour | note |
|---|---|---|---|---|
| CAPACITOR.+ | | ESC.LiPo+ | red | the capacitor's own lead, as short as it goes |
| CAPACITOR.- | | ESC.LiPo- | black | the capacitor's own lead, on its striped side |
| ESC.A | MOTOR_PLUG.A | MOTOR.A | brown | heavy lead, short from the ESC to the plug, then through the channel to the motor |
| ESC.B | MOTOR_PLUG.B | MOTOR.B | brown | heavy lead, as A |
| ESC.C | MOTOR_PLUG.C | MOTOR.C | brown | heavy lead, as A |
| P4.GPIO52 | | ESC.PWM | orange | row 52's IO pin; under 0.2 m, twisted with the next |
| P4.GND | | MINI360.OUT- | black | row 52's GND pin: the signal's return |
| P4.GPIO34 | | ESC.TLM | blue | row 34's IO pin; under 0.2 m, twisted with the next |
| P4.GND | | MINI360.OUT- | black | row 34's GND pin: the telemetry's return |

## The INA226

![The INA226's wiring](wiring_ina226.svg)

*The INA226, the ESC and the P4 in colour, the rest faded.*

The INA226 module sits in the ESC's supply lead: the current passes its shunt from IN+ to IN-, and
VBS, joined to IN- on the module, reads the supply's voltage there. Its shunt is the R010 that
replaces the module's R100 ([parts](assembly.md#parts)). Its logic, at 0x40, takes column 3 of the
I2C block, nearest the board's edge, on the internal bus
([below](#the-aht20-the-bmp280-and-the-sht45)).

| from | to | colour | note |
|---|---|---|---|
| INA226.IN- | ESC.LiPo+ | red | heavy lead, short |
| INA226.VBS | INA226.IN- | red | a short wire on the module; left out if the module joins them |
| P4.3V3 | INA226.VCC | red | I2C block, column 3 |
| P4.GND | INA226.GND | black | I2C block, column 3 |
| P4.GPIO7 | INA226.SDA | blue | I2C block, column 3, printed 7/D |
| P4.GPIO8 | INA226.SCL | yellow | I2C block, column 3, printed 8/C |

## The SDP810

![The SDP810's wiring](wiring_sdp810.svg)

*The SDP810, its lamp and TOWER_I2C_SOCKET in colour, the rest faded.*

The SDP810-500Pa stands barbs up on [the wake probe](stand.md#the-holder-the-cell-and-the-support)
in the cage: **P+, opposite the "1"** as blowing into it shows, is the mouth, and P- is tubed out to
still air. Its 4-core lead, longer than the 20 cm Sensirion advises, SDA and SCL apart in it
([UM10204](https://www.nxp.com/docs/en/user-guide/UM10204.pdf), 7.5), joins the vibration sensor's
ribbon behind TOWER_I2C_SOCKET's plug, on the tower's bus at 0x25 ([below](#the-qmi8658c)).

| from | to | colour | note |
|---|---|---|---|
| TOWER_I2C_SOCKET.3V3 | SDP810.VDD | red | the lead's core, joined to the ribbon's 3V3 core behind the plug |
| TOWER_I2C_SOCKET.GND | SDP810.GND | black | joined to the ribbon's GND core, as VDD's |
| TOWER_I2C_SOCKET.SDA | SDP810.SDA | blue | joined to the ribbon's SDA core |
| TOWER_I2C_SOCKET.SCL | SDP810.SCL | yellow | joined to the ribbon's SCL core |
| SDP810.VDD | SDP810_LAMP_RESISTOR.1 | red | the [lamp](#the-microphones), on the lead's VDD core low on the post's outer face, above the groove |
| SDP810_LAMP_RESISTOR.2 | SDP810_LAMP.+ | red | end to end, under clear heat-shrink |
| SDP810_LAMP.- | SDP810.GND | black | on the lead's GND core, beside the resistor |

## The AHT20, the BMP280 and the SHT45

![The room's air sensors' wiring](wiring_air.svg)

*The AHT20 and BMP280 module, the SHT45 and the P4 in colour, the rest faded.*

An AHT20 and BMP280 module, under the display's stand, and an SHT45 in its own slot beside the
perfboard, out of the electronics' box ([stand.md](stand.md#overview)), share the internal bus, each
on its own column of the I2C block, 1 and 2. The module's BMP280 reads the room's pressure at 0x76
or 0x77, as the module's strap on its SDO pin sets: the firmware looks at both for its chip id,
0x58, and `scan` shows which answers. Its AHT20, at 0x38, is read by `probe` and `sensor` and every
2 s in a run, for points.csv's own columns, never for the room: under the stand it reads the
electronics' warm air, so the room's temperature and humidity are the SHT45's, at 0x44, and while
the SHT45 does not answer the room's temperature is the BMP280's, each with its offset
([protocol.md](protocol.md#analysis)). Both take 3.3 V: the module at its VCC, where a regulator,
if it has one, passes a little less, within both chips' ranges; the SHT45 breakout with its pull-ups
cut. Each line's pull-ups are the board's 2.2 kΩ (its R18 and R19) and the modules' own, usually
4.7 or 10 kΩ where they have any: the AHT20 and BMP280 module's, to the chips' supply, behind its
regulator where it has one, and the INA226 module's, if it has them. A line sinks under UM10204's
3 mA at 0.4 V while all of them together stay at 970 Ω or more, 2.9 V ÷ 3 mA: the two modules'
together, in parallel, 1.75 kΩ or more beside the board's. Two of 4.7 kΩ make 1.1 kΩ in all and
sink 2.6 mA, two of 10 kΩ 1.5 kΩ and 1.9 mA, none 2.2 kΩ and 1.3 mA; with the leads and jumpers,
100-250 pF a line (estimates), a line rises in 100-470 ns, under the 1,000 ns of 100 kHz
(computed). [Assembly](assembly.md#6-the-ina226) measures both modules' pull-ups, and
[bring-up](bringup.md#the-rooms-air) checks SCL. **This bus stays at 100 kHz**, and neither bus
ever takes a general call, which would stop the SDP810's stream and clear the INA226's
calibration: each part is reset by its own command.

| from | to | colour | note |
|---|---|---|---|
| P4.3V3 | AHT20_BMP280.VCC | red | I2C block, column 1; the module's VCC pin, printed VCC, VDD or VIN |
| P4.GND | AHT20_BMP280.GND | black | I2C block, column 1 |
| P4.GPIO7 | AHT20_BMP280.SDA | blue | I2C block, column 1, printed 7/D |
| P4.GPIO8 | AHT20_BMP280.SCL | yellow | I2C block, column 1, printed 8/C |
| P4.3V3 | SHT45.VCC | red | I2C block, column 2: the SHT45's own 4-core lead |
| P4.GND | SHT45.GND | black | I2C block, column 2 |
| P4.GPIO7 | SHT45.SDA | blue | I2C block, column 2, printed 7/D |
| P4.GPIO8 | SHT45.SCL | yellow | I2C block, column 2, printed 8/C |

## The HX711 and the load cell

![The load cell's wiring](wiring_hx711.svg)

*The HX711, LOAD_CELL_SOCKET, the load cell and the P4 in colour, the rest faded.*

The HX711 reads the cell on channel A at a gain of 128, its RATE pin low for 10 samples/s: it pulls
DT low when a result is ready, and the firmware clocks it out on SCK. On 3.3 V the module excites
the bridge at about 3.1-3.2 V, which costs only signal: the reading is ratiometric. The cell's four
leads join a shielded 4-core extension, colours kept, that ends in LOAD_CELL_SOCKET's plug (pins 1
to 4: E+, E-, S+, S-), its shield joined there to E-, the module's ground; TOWER_I2C_SOCKET has 3V3
and GND where this has E+ and E-, so swapping their plugs only silences the sensors. The plug adds
under 0.004 % to the bridge's 1.09 kΩ, which calibration absorbs, as it takes out a reversed sign.

| from | through | to | colour | note |
|---|---|---|---|---|
| P4.3V3 | | HX711.VCC | red | row 20's 3V3 pin |
| P4.GND | | HX711.GND | black | row 20's GND pin |
| P4.GPIO20 | | HX711.DT | blue | row 20's IO pin |
| P4.GPIO21 | | HX711.SCK | yellow | row 21's IO pin |
| HX711.E+ | LOAD_CELL_SOCKET.E+ | LOAD_CELL.E+ | red | E+ and E- on one twisted pair of the extension |
| HX711.E- | LOAD_CELL_SOCKET.E- | LOAD_CELL.E- | black | as E+; the extension's shield joined to it in the plug |
| HX711.A+ | LOAD_CELL_SOCKET.S+ | LOAD_CELL.S+ | green | S+ and S- on the other pair |
| HX711.A- | LOAD_CELL_SOCKET.S- | LOAD_CELL.S- | white | as S+ |

## The QMI8658C

![The vibration sensor's wiring](wiring_qmi8658c.svg)

*The QMI8658C, TOWER_I2C_SOCKET with its pull-ups, and the P4 in colour, the rest faded.*

The vibration sensor, a QMI8658C on a module screwed parts down under the motor's seat
([stand.md](stand.md#the-holder-the-cell-and-the-support)), clear of the motor's metal, which
follows the windings' switching, shares the tower's bus with the SDP810 at 384 kHz, fast mode; a
breakout bringing out CS would give 7,520 samples/s over SPI. XDA and XCL, a magnetometer's bus,
ADO, pulled down on the module, and INT stay unwired: the board polls the chip
([protocol.md](protocol.md#analysis)). Its regulator gives 3.2-3.3 V (an estimate) to the chip and
its 4.7 kΩ pull-ups. The 4-core ribbon, in UM10204's order (SDA, 3V3, GND, SCL), meets the SDP810's
lead behind TOWER_I2C_SOCKET's plug (pins 1 to 4: 3V3, GND, SDA, SCL). Its bow lies across the cell
from the phase leads' loop, and they part at once: a phase's switching edges put steps on SDA and
SCL longer than fast mode's 50 ns filter, which the QMI8658C does not specify, nor do its samples
carry a CRC; so apart, about 0.02 V against a margin of 0.8 V or more, touching over 25 mm at 15 V,
0.22-0.31 V. Both leads, jumpers and pins put 60-120 pF on the bus (estimates), which the module's
4.7 kΩ alone would raise in 240-480 ns, past fast mode's 300 ns: 2.2 kΩ from each line to 3V3 make
1.5 kΩ, a rise of 80-150 ns and a sink of 1.9 mA at 0.4 V (UM10204 allows 3 mA), and hold GPIO22 and
GPIO23 high with the tower unplugged; [bring-up](bringup.md#the-vibration-sensor) measures the rise.

| from | through | to | colour | note |
|---|---|---|---|---|
| P4.GPIO22 | TOWER_I2C_SOCKET.SDA | QMI8658C.SDA | blue | row 22's IO pin; the ribbon's core 1 |
| P4.3V3 | TOWER_I2C_SOCKET.3V3 | QMI8658C.VCC | red | row 22's 3V3 pin; core 2 |
| P4.GND | TOWER_I2C_SOCKET.GND | QMI8658C.GND | black | row 22's GND pin; core 3 |
| P4.GPIO23 | TOWER_I2C_SOCKET.SCL | QMI8658C.SCL | yellow | row 23's IO pin; core 4 |
| TOWER_I2C_SOCKET.3V3 | | TOWER_SDA_PULLUP.1 | red | on the perfboard, at the socket: 2.2 kΩ |
| TOWER_SDA_PULLUP.2 | | TOWER_I2C_SOCKET.SDA | blue | the SDA pull-up |
| TOWER_I2C_SOCKET.3V3 | | TOWER_SCL_PULLUP.1 | red | as SDA's |
| TOWER_SCL_PULLUP.2 | | TOWER_I2C_SOCKET.SCL | yellow | the SCL pull-up |

## The microphones

![The microphones' wiring](wiring_microphones.svg)

*The three microphones, their sockets and lamps, and the P4 in colour, the rest faded.*

I2S has no addresses, unlike I2C: a bus carries one frame with a left and a right slot, so two
microphones at most can share one. Here each has a bus of its own, so the three are wired alike: a
5-pin socket on the perfboard (pins 1 to 5: SCK, WS, GND, 3V3, SD) takes its 5-core lead, each core
to the module's pad of the same name (VCC for 3V3). Each module's L/R pad is tied to its GND pad on
the module, which puts every microphone in the left slot of its bus and keeps the leads and the
modules interchangeable; the table gives each socket's pins, the firmware's I2S bus 1 for the
top's, 0 for the plane's and 2 for the bottom's, as [config.json](protocol.md#configjson)'s
`microphone_buses` names them: the firmware records each position on the bus that member gives it,
so a microphone moved to another socket is named there. SD needs no resistor: the P4's internal
pull-down holds it outside the microphone's slot. Each lead is under 1 m, for the module's weak
data output; if samples come back corrupted, try a shorter lead or a lower rate first, then 33 Ω in
series with SCK and WS on the perfboard, where the jumpers from the P4 land.

The lamps: a green LED in series with 1.5 kΩ across a lead's 3V3 and GND near its far end, on each
microphone's module and on the SDP810's lead: lit while its plug is in; a supply core broken before
it leaves it dark, or a microphone's dimmer, fed by its clocks through the chip's input diodes. A
plain green of about 2 V draws about 0.95 mA of the 3.3 V buck's spare ([below](#the-display)); a
blue, white or InGaN green one lights too, at 0.4-0.6 mA. The vibration sensor, which the boot
checks show if missing, has none, nor the cell, whose excitation it would load, nor the motor.

| from | through | to | colour | note |
|---|---|---|---|---|
| P4.GPIO49 | MIC_TOP_SOCKET.SCK | MIC_TOP.SCK | yellow | |
| P4.GPIO50 | MIC_TOP_SOCKET.WS | MIC_TOP.WS | purple | |
| P4.GPIO51 | MIC_TOP_SOCKET.SD | MIC_TOP.SD | blue | |
| P4.3V3 | MIC_TOP_SOCKET.3V3 | MIC_TOP.VCC | red | row 49's 3V3 pin |
| P4.GND | MIC_TOP_SOCKET.GND | MIC_TOP.GND | black | row 49's GND pin |
| MIC_TOP.L/R | | MIC_TOP.GND | black | tied on the module: the left slot |
| MIC_TOP.VCC | | MIC_TOP_LAMP_RESISTOR.1 | red | the lamp, on the module, clear of its sound port and taped face |
| MIC_TOP_LAMP_RESISTOR.2 | | MIC_TOP_LAMP.+ | red | end to end |
| MIC_TOP_LAMP.- | | MIC_TOP.GND | black | on the module |
| P4.GPIO28 | MIC_PLANE_SOCKET.SCK | MIC_PLANE.SCK | yellow | SPI port, printed 28/SCK |
| P4.GPIO29 | MIC_PLANE_SOCKET.WS | MIC_PLANE.WS | purple | SPI port, printed 29/MO |
| P4.GPIO30 | MIC_PLANE_SOCKET.SD | MIC_PLANE.SD | blue | SPI port, printed 30/MI |
| P4.3V3 | MIC_PLANE_SOCKET.3V3 | MIC_PLANE.VCC | red | SPI port |
| P4.GND | MIC_PLANE_SOCKET.GND | MIC_PLANE.GND | black | SPI port |
| MIC_PLANE.L/R | | MIC_PLANE.GND | black | tied on the module: the left slot |
| MIC_PLANE.VCC | | MIC_PLANE_LAMP_RESISTOR.1 | red | the lamp, on the module, clear of its sound port and taped face |
| MIC_PLANE_LAMP_RESISTOR.2 | | MIC_PLANE_LAMP.+ | red | end to end |
| MIC_PLANE_LAMP.- | | MIC_PLANE.GND | black | on the module |
| P4.GPIO31 | MIC_BOTTOM_SOCKET.SCK | MIC_BOTTOM.SCK | yellow | |
| P4.GPIO32 | MIC_BOTTOM_SOCKET.WS | MIC_BOTTOM.WS | purple | |
| P4.GPIO33 | MIC_BOTTOM_SOCKET.SD | MIC_BOTTOM.SD | blue | |
| P4.3V3 | MIC_BOTTOM_SOCKET.3V3 | MIC_BOTTOM.VCC | red | row 31's 3V3 pin |
| P4.GND | MIC_BOTTOM_SOCKET.GND | MIC_BOTTOM.GND | black | row 31's GND pin |
| MIC_BOTTOM.L/R | | MIC_BOTTOM.GND | black | tied on the module: the left slot |
| MIC_BOTTOM.VCC | | MIC_BOTTOM_LAMP_RESISTOR.1 | red | the lamp, on the module, clear of its sound port and taped face |
| MIC_BOTTOM_LAMP_RESISTOR.2 | | MIC_BOTTOM_LAMP.+ | red | end to end |
| MIC_BOTTOM_LAMP.- | | MIC_BOTTOM.GND | black | on the module |

## The display

![The display's wiring](wiring_display.svg)

*The display, its reset resistor and capacitor, and the P4 in colour, the rest faded.*

The display, a 2.8-inch ILI9341 module of the red SPI kind ([parts](assembly.md#parts)), stands over
the perfboard, its jumpers, about 25 cm (an estimate), plugged onto its header. It takes 3.3 V only,
having no regulator. It has the SPI2 host to itself, with DMA, in mode 0 at 10 MHz, the 100 ns write
cycle of the ILI9341's [datasheet](https://cdn-shop.adafruit.com/datasheets/ILI9341.pdf) (18.3.4).
At the header, 10 kΩ from VCC and 1 µF to GND hold RESET low for about 7 ms at power-up, to its 50 %
point, as the ILI9341 asks (12.2), and the firmware's software reset covers a restart. SDO goes to
GPIO37, so that the board reads the panel's power mode back for its probe: a write alone succeeds
whether a panel is there or not. The ROM prints its boot lines on GPIO37, but the panel's SDO is open
while CS is high, which the board's pull-up holds through reset, so the two never drive each other.
The firmware drives CS itself, low around each command, its arguments, a run of pixels or a read,
since a read needs DC low for its command and high for the answer inside one low period of CS; it
reads at 1 MHz, as the panel's 150 ns read cycle asks (18.3.4), and GPIO37 takes the P4's pull-up,
so a missing panel reads 0xFF. The SD socket stays unwired. The 3.3 V buck, rated 1.5 A, keeps about 670 mA spare with every peak at
once, the display's 60-95 mA included (estimates; [bring-up](bringup.md#the-screen) measures it).

| from | to | colour | note |
|---|---|---|---|
| P4.GPIO4 | DISPLAY.SCK | yellow | row 4's IO pin; twisted with the next |
| P4.GND | DISPLAY.GND | black | row 4's GND pin: SCK's return |
| P4.GPIO5 | DISPLAY.SDI | blue | row 5's IO pin; printed SDI (MOSI) |
| P4.GPIO36 | DISPLAY.CS | purple | row 36's IO pin |
| P4.GPIO37 | DISPLAY.SDO | blue | UART port, printed 37/T: the panel's data out |
| P4.GPIO38 | DISPLAY.DC | purple | UART port, printed 38/R |
| P4.3V3 | DISPLAY.VCC | red | row 36's 3V3 pin; 3.3 V only |
| DISPLAY.VCC | DISPLAY.LED | red | at the header: the backlight always on |
| DISPLAY.VCC | RESET_RESISTOR.1 | red | at the header: 10 kΩ |
| RESET_RESISTOR.2 | DISPLAY.RESET | purple | the power-on reset |
| DISPLAY.RESET | RESET_CAPACITOR.1 | purple | 1 µF: low about 7 ms after power-up |
| RESET_CAPACITOR.2 | DISPLAY.GND | black | at the header |

## The host: USB and Wi-Fi

A computer joins on the FireBeetle's USB CDC socket, for flashing, the console and the Python tool;
a browser joins over the stand's Wi-Fi ([protocol.md](protocol.md#transport)). The board's VIN is
that socket's VBUS, with no diode on the board, so a plain lead would let the Mini360 drive the
computer's port: with the charger in, use a lead with its VBUS wire cut, or set the trigger to 5 V,
where the Mini360 stays under the computer's 5 V and the diode blocks it. The OTG socket stays empty.

| from | to | colour | note |
|---|---|---|---|
| HOST.USB | P4.USB_CDC | grey | USB-C cable; with the charger in, its VBUS wire cut or the trigger at 5 V |

## Grounds and levels

The motor's ground meets the logic ground at one place only: the Mini360's IN- lead on the ESC's
LiPo- pad, where the return lead starts. Anywhere else it would put the return lead's drop, tens of
millivolts at 3 A, into the DShot signal's ground and the INA226's reading, and a second joint would
close a loop; so each logic ground is its own wire to an IO-board GND pin, never a shared strip on
the perfboard, the tower's two I2C parts sharing theirs, joined behind their plug. The charger's
output floats, and a computer joins only at its USB socket.

The P4's pins are 3.3 V (high above 2.47 V, low below 0.82 V, at most 3.6 V): nothing drives 5 V
into one. Every logic part takes the IO board's 3.3 V, the display never 5 V; the board's 2.2 kΩ
pull GPIO7 and GPIO8 up to it, the 2.2 kΩ at TOWER_I2C_SOCKET GPIO22 and GPIO23. The INA226's IN+,
IN- and VBS take the supply's voltage, under 36 V; VIN takes 5 V from the diode or USB.
