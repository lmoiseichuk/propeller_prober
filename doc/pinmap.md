# Pins and connections

This page holds every P4 pin the stand uses and every wire between the parts, section by section;
the parts are listed in [assembly.md](assembly.md#parts). Dupont jumpers join the perfboard and the
display to the IO board's pins, one for each P4 end below, the split lead's branches sharing one.
The drawings follow the tables: change one, then run [tools/wiring.py](../tools/wiring.py).

![Every part and wire](wiring.svg)

*The bench from above, not to scale; each wire is one row of a table below.*

Colours: red for a positive supply, black for ground, yellow for clocks, blue for data, purple for
word select and the display's CS, DC and RESET, pink for the vibration sensor's interrupt, orange
for the DShot line, brown for the motor's phases, grey for USB cables; the load cell's leads keep
their own (red E+, black E-, green S+, white S-). Heavy leads are 0.5 mm² (20 AWG) or thicker.

## The P4's pins

| pin | use | goes to |
|---|---|---|
| GPIO4 | the display's SPI clock (SCK) | DISPLAY.SCK |
| GPIO5 | the display's SPI data out (MOSI) | DISPLAY.SDI |
| GPIO7 | I2C data (SDA), 100 kHz | INA226.SDA, SDP810.SDA, SEN0253.SDA, SHT45.SDA |
| GPIO8 | I2C clock (SCL), 100 kHz | INA226.SCL, SDP810.SCL, SEN0253.SCL, SHT45.SCL |
| GPIO20 | the HX711's data out (DT) | HX711.DT |
| GPIO21 | the HX711's clock (SCK) | HX711.SCK |
| GPIO22 | the vibration sensor's I2C data (SDA), its own bus at 400 kHz | QMI8658C_SOCKET.SDA |
| GPIO23 | the vibration sensor's I2C clock (SCL) | QMI8658C_SOCKET.SCL |
| GPIO28 | I2S bus 0, bit clock (SCK) | MIC_PLANE_SOCKET.SCK |
| GPIO29 | I2S bus 0, word select (WS) | MIC_PLANE_SOCKET.WS |
| GPIO30 | I2S bus 0, data in (SD) | MIC_PLANE_SOCKET.SD |
| GPIO31 | I2S bus 2, bit clock (SCK) | MIC_BOTTOM_SOCKET.SCK |
| GPIO32 | I2S bus 2, word select (WS) | MIC_BOTTOM_SOCKET.WS |
| GPIO33 | I2S bus 2, data in (SD) | MIC_BOTTOM_SOCKET.SD |
| GPIO34 | the vibration sensor's interrupt (INT), an input with the P4's pull-down | QMI8658C_SOCKET.INT |
| GPIO36 | the display's chip select (CS), held high through reset by the board's pull-up | DISPLAY.CS |
| GPIO38 | the display's data or command select (DC); UART0's RX, so the console runs on USB Serial/JTAG only | DISPLAY.DC |
| GPIO49 | I2S bus 1, bit clock (SCK) | MIC_TOP_SOCKET.SCK |
| GPIO50 | I2S bus 1, word select (WS) | MIC_TOP_SOCKET.WS |
| GPIO51 | I2S bus 1, data in (SD) | MIC_TOP_SOCKET.SD |
| GPIO52 | DShot: the ESC's commands out and its speed back, on one wire | ESC.PWM |
| VIN | the board's 5 V input | DIODE.K |
| USB_CDC | the USB console and flashing | HOST.USB |

GPIO7 and GPIO8 are the P4's I2C controller 0 at 100 kHz, GPIO22 and GPIO23 its controller 1 at
400 kHz, the board's own parts on neither. GPIO4 and GPIO5 are the pad JTAG's MTMS and MTDO, idle
with JTAG on USB. Of the strapping pins
([ESP32-P4 datasheet](https://www.espressif.com/sites/default/files/documentation/esp32-p4_datasheet_en.pdf),
tables 3-3 and 3-7), GPIO34 is read only with an eFuse never burnt, GPIO36 only with BOOT held, and
GPIO38 only with GPIO35 and GPIO36 both low, which the board's pull-up on GPIO36 (its R3) rules out
while nothing pulls GPIO36 low at reset; GPIO35 is BOOT, read for its 5 s hold with its own pull-up
on, the board's R24 not fitted: never loaded. Spare: GPIO37, the UART port's 37/T, where the ROM
prints at every boot (never shorted), and GPIO48, on the card's IO supply (only a load that takes
it); RST stays empty. The board itself uses GPIO3 (its LED), GPIO9 and GPIO12 (its microphone),
GPIO6, GPIO14 to GPIO19 and GPIO54 (Wi-Fi), GPIO24 and GPIO25 (USB) and GPIO39 to GPIO45 (the card).

## Power

![The power wiring](wiring_power.svg)

*The charger, trigger, voltmeter, Mini360, diode, INA226, ESC and P4 in colour, the rest faded.*

The charger's cable goes into the PD trigger, which asks for one fixed voltage
([protocol.md](protocol.md#the-supply)) and passes it to its output. The voltmeter across that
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

*The ESC, its capacitor, the motor, the Mini360 and the P4 in colour, the rest faded.*

The ESC takes the supply on its LiPo pads, with the capacitor across them, and drives the motor's
three phases on heavy leads twisted together as far as the base's edge. GPIO52 sends bidirectional
DShot and hears the ESC's electrical speed on the same wire: it transmits push-pull, then is
released to an input with the P4's internal pull-up while the ESC answers. The ESC has no
signal-ground pad, so the signal's return is a wire from the Mini360's OUT- to the GND pin beside
GPIO52 on its row, twisted with the signal as far as the perfboard. The firmware holds the line low
while the ESC is unpowered ([protocol.md](protocol.md#states)). If the ESC's replies do not decode,
add a 1 kΩ pull-up from the signal to 3.3 V on the perfboard.

| from | to | colour | note |
|---|---|---|---|
| CAPACITOR.+ | ESC.LiPo+ | red | the capacitor's own lead, as short as it goes |
| CAPACITOR.- | ESC.LiPo- | black | the capacitor's own lead, on its striped side |
| ESC.A | MOTOR.A | brown | heavy lead into the cage |
| ESC.B | MOTOR.B | brown | heavy lead into the cage |
| ESC.C | MOTOR.C | brown | heavy lead into the cage |
| P4.GPIO52 | ESC.PWM | orange | row 52's IO pin; under 0.2 m, twisted with the next |
| P4.GND | MINI360.OUT- | black | row 52's GND pin: the signal's return |

## The INA226

![The INA226's wiring](wiring_ina226.svg)

*The INA226, the ESC and the P4 in colour, the rest faded.*

The INA226 module sits in the ESC's supply lead: the current passes its shunt from IN+ to IN-, and
VBS, joined to IN- on the module, reads the supply's voltage there. Its shunt is the R010 that
replaces the module's R100 ([parts](assembly.md#parts)). Its logic, at address 0x40, plugs into any
of the I2C block's three identical columns (the table names the one nearest the board's edge).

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

*The SDP810 in the cage and the P4 in colour, the rest faded.*

The SDP810-500Pa stands barbs up on [the wake probe](stand.md#the-holder-the-cell-and-the-support)
in the cage: **P+, opposite the "1"** as blowing into it shows, is the mouth, and P- is tubed out to
still air. Its 550 mm 4-core lead, beyond the 20 cm Sensirion advises, joins the INA226's bus, which
the FireBeetle pulls up with 2.2 kΩ (its R18 and R19): the SDP810 answers at 0x25, the INA226 at
0x40. SDA and SCL lie apart in the lead ([UM10204](https://www.nxp.com/docs/en/user-guide/UM10204.pdf),
7.5); the bus's load and speed are [below](#the-sen0253-and-the-sht45).

| from | to | colour | note |
|---|---|---|---|
| P4.3V3 | SDP810.VDD | red | I2C block, column 2 |
| P4.GND | SDP810.GND | black | I2C block, column 2 |
| P4.GPIO7 | SDP810.SDA | blue | I2C block, column 2, printed 7/D |
| P4.GPIO8 | SDP810.SCL | yellow | I2C block, column 2, printed 8/C |

## The SEN0253 and the SHT45

![The room's air sensors' wiring](wiring_air.svg)

*The SEN0253, the SHT45 and the P4 in colour, the rest faded.*

The BMP280 of a DFRobot SEN0253, under the display's stand, and an SHT45 on a post at the base's
corner ([stand.md](stand.md#overview)) read the room's air, both on I2C column 1 by a split lead
that branches at the perfboard. The BMP280 answers at 0x76, the SHT45 at 0x44; the BNO055, at 0x28,
is kept asleep. Both take 3.3 V only: the SEN0253's pull-ups go to its VCC, and the SHT45 breakout's
are cut. A line sinks 2.2-2.5 mA, under UM10204's 3 mA, and with 200-410 pF (estimates, the top past
its 400 pF) rises in 306-626 ns through the board's 2.2 kΩ and the SEN0253's bus-side 10 kΩ, under
the 1,000 ns of 100 kHz unless the level shifter slows it: [bring-up](bringup.md#the-rooms-air)
checks SCL. **The bus stays at 100 kHz** and never takes a general call, which stops the SDP810's
stream and clears the INA226's calibration: each part is reset by its own command.

| from | to | colour | note |
|---|---|---|---|
| P4.3V3 | SEN0253.VCC | red | I2C block, column 1: the split lead; the module's + pin |
| P4.GND | SEN0253.GND | black | I2C block, column 1; the module's - pin |
| P4.GPIO7 | SEN0253.SDA | blue | I2C block, column 1, printed 7/D; the module's D pin |
| P4.GPIO8 | SEN0253.SCL | yellow | I2C block, column 1, printed 8/C; the module's C pin |
| P4.3V3 | SHT45.VCC | red | I2C block, column 1: the split lead's long branch, along the base's edge |
| P4.GND | SHT45.GND | black | I2C block, column 1, as the SHT45's VCC |
| P4.GPIO7 | SHT45.SDA | blue | I2C block, column 1, as the SHT45's VCC |
| P4.GPIO8 | SHT45.SCL | yellow | I2C block, column 1, as the SHT45's VCC |

## The HX711 and the load cell

![The load cell's wiring](wiring_hx711.svg)

*The HX711, the load cell and the P4 in colour, the rest faded.*

The HX711 reads the cell on channel A at a gain of 128, its RATE pin low for 10 samples/s: it pulls
DT low when a result is ready, and the firmware clocks it out on SCK. On 3.3 V the module excites
the bridge at about 3.1-3.2 V, which costs only signal: the reading is ratiometric. The cell's four
leads join a shielded 4-core extension, colours kept; calibration takes out a reversed sign.

| from | to | colour | note |
|---|---|---|---|
| P4.3V3 | HX711.VCC | red | row 20's 3V3 pin |
| P4.GND | HX711.GND | black | row 20's GND pin; the extension's shield goes on the HX711's GND pad |
| P4.GPIO20 | HX711.DT | blue | row 20's IO pin |
| P4.GPIO21 | HX711.SCK | yellow | row 21's IO pin |
| HX711.E+ | LOAD_CELL.E+ | red | E+ and E- on one twisted pair of the extension |
| HX711.E- | LOAD_CELL.E- | black | as E+ |
| HX711.A+ | LOAD_CELL.S+ | green | S+ and S- on the other pair |
| HX711.A- | LOAD_CELL.S- | white | as S+ |

## The QMI8658C

![The vibration sensor's wiring](wiring_qmi8658c.svg)

*The QMI8658C, its socket and the P4 in colour, the rest faded.*

The vibration sensor, a QMI8658C on a module screwed to the holder
([stand.md](stand.md#the-holder-the-cell-and-the-support)), has a bus of its own at 400 kHz, the
chip's fast mode, for its reads ([protocol.md](protocol.md#analysis)); a breakout bringing out CS
would give 7,520 samples/s over SPI. XDA and XCL, a magnetometer's bus, and ADO, pulled down on the
module for address 0x6B, stay unwired. The module's regulator passes 3.2-3.3 V (an estimate) to the
chip, within its 1.71-3.6 V, and to its 4.7 kΩ pull-ups. INT, on GPIO34 with the P4's pull-down on,
is the chip's INT1 by the seller's account; [bring-up](bringup.md#the-vibration-sensor) checks it.
The ribbon keeps UM10204's order, and its lines rise in 180-220 ns (estimates), under fast mode's
300 ns; if bring-up measures more, 4.7 kΩ from each line to row 22's 3V3 halves that.

| from | through | to | colour | note |
|---|---|---|---|---|
| P4.GPIO22 | QMI8658C_SOCKET.SDA | QMI8658C.SDA | blue | row 22's IO pin; the ribbon's core 1 |
| P4.3V3 | QMI8658C_SOCKET.3V3 | QMI8658C.VCC | red | row 22's 3V3 pin; core 2 |
| P4.GND | QMI8658C_SOCKET.GND | QMI8658C.GND | black | row 22's GND pin; core 3 |
| P4.GPIO23 | QMI8658C_SOCKET.SCL | QMI8658C.SCL | yellow | row 23's IO pin; core 4 |
| P4.GPIO34 | QMI8658C_SOCKET.INT | QMI8658C.INT | pink | row 34's IO pin; core 5 |

## The microphones

![The microphones' wiring](wiring_microphones.svg)

*The three microphones, their sockets and the P4 in colour, the rest faded.*

I2S has no addresses, unlike I2C: a bus carries one frame with a left and a right slot, so two
microphones at most can share one. Here each has a bus of its own, so the three are wired alike: a
6-pin socket on the perfboard (pins 1 to 6: SCK, WS, L/R, GND, 3V3, SD) takes its 6-wire lead, each
wire to the module's pad of the same name (VCC for 3V3). The socket's L/R pin is tied to its GND
pin, which puts every microphone in the left slot of its bus and makes the leads and the modules
interchangeable; the table gives the default buses, which [config.json](protocol.md#configjson) can
change. SD needs no resistor: the P4's internal pull-down holds it outside the microphone's slot.
Each lead is under 1 m, for the module's weak data output; if samples come back corrupted, try a
shorter lead or a lower rate first, then 33 Ω in series with SCK and WS on the perfboard, where the
jumpers from the P4 land.

| from | through | to | colour | note |
|---|---|---|---|---|
| P4.GPIO49 | MIC_TOP_SOCKET.SCK | MIC_TOP.SCK | yellow | |
| P4.GPIO50 | MIC_TOP_SOCKET.WS | MIC_TOP.WS | purple | |
| P4.GPIO51 | MIC_TOP_SOCKET.SD | MIC_TOP.SD | blue | |
| P4.3V3 | MIC_TOP_SOCKET.3V3 | MIC_TOP.VCC | red | row 49's 3V3 pin |
| P4.GND | MIC_TOP_SOCKET.GND | MIC_TOP.GND | black | row 49's GND pin |
| MIC_TOP.L/R | MIC_TOP_SOCKET.L/R | MIC_TOP_SOCKET.GND | black | tied at the socket: the left slot |
| P4.GPIO28 | MIC_PLANE_SOCKET.SCK | MIC_PLANE.SCK | yellow | SPI port, printed 28/SCK |
| P4.GPIO29 | MIC_PLANE_SOCKET.WS | MIC_PLANE.WS | purple | SPI port, printed 29/MO |
| P4.GPIO30 | MIC_PLANE_SOCKET.SD | MIC_PLANE.SD | blue | SPI port, printed 30/MI |
| P4.3V3 | MIC_PLANE_SOCKET.3V3 | MIC_PLANE.VCC | red | SPI port |
| P4.GND | MIC_PLANE_SOCKET.GND | MIC_PLANE.GND | black | SPI port |
| MIC_PLANE.L/R | MIC_PLANE_SOCKET.L/R | MIC_PLANE_SOCKET.GND | black | tied at the socket: the left slot |
| P4.GPIO31 | MIC_BOTTOM_SOCKET.SCK | MIC_BOTTOM.SCK | yellow | |
| P4.GPIO32 | MIC_BOTTOM_SOCKET.WS | MIC_BOTTOM.WS | purple | |
| P4.GPIO33 | MIC_BOTTOM_SOCKET.SD | MIC_BOTTOM.SD | blue | |
| P4.3V3 | MIC_BOTTOM_SOCKET.3V3 | MIC_BOTTOM.VCC | red | row 31's 3V3 pin |
| P4.GND | MIC_BOTTOM_SOCKET.GND | MIC_BOTTOM.GND | black | row 31's GND pin |
| MIC_BOTTOM.L/R | MIC_BOTTOM_SOCKET.L/R | MIC_BOTTOM_SOCKET.GND | black | tied at the socket: the left slot |

## The display

![The display's wiring](wiring_display.svg)

*The display, its reset resistor and capacitor, and the P4 in colour, the rest faded.*

The display, a 2.8-inch ILI9341 module of the red SPI kind ([parts](assembly.md#parts)), stands over
the perfboard, its jumpers, about 25 cm (an estimate), plugged onto its header. It takes 3.3 V only,
having no regulator. It has the SPI2 host to itself, with DMA, in mode 0 at 10 MHz, the 100 ns write
cycle of the ILI9341's [datasheet](https://cdn-shop.adafruit.com/datasheets/ILI9341.pdf) (18.3.4).
At the header, 10 kΩ from VCC and 1 µF to GND hold RESET low for about 7 ms at power-up, to its 50 %
point, as the ILI9341 asks (12.2), and the firmware's software reset covers a restart; SDO and the
SD socket stay unwired. The 3.3 V buck, rated 1.5 A, keeps about 670 mA spare with every peak at
once, the display's 60-95 mA included (estimates; [bring-up](bringup.md#the-screen) measures it).

| from | to | colour | note |
|---|---|---|---|
| P4.GPIO4 | DISPLAY.SCK | yellow | row 4's IO pin; twisted with the next |
| P4.GND | DISPLAY.GND | black | row 4's GND pin: SCK's return |
| P4.GPIO5 | DISPLAY.SDI | blue | row 5's IO pin; printed SDI (MOSI) |
| P4.GPIO36 | DISPLAY.CS | purple | row 36's IO pin |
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
the perfboard, the SEN0253 and the SHT45 sharing their split lead's. The charger's output floats,
and a computer joins only at its USB socket.

The P4's pins are 3.3 V (high above 2.47 V, low below 0.82 V, at most 3.6 V): nothing drives 5 V
into one. Every logic part takes the IO board's 3.3 V, the display never 5 V; the board's 2.2 kΩ
pull GPIO7 and GPIO8 up to it, the vibration module's 4.7 kΩ GPIO22 and GPIO23. The INA226's IN+,
IN- and VBS take the supply's voltage, under 36 V; VIN takes 5 V from the diode or USB.
