#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Draw the propeller_prober's wiring from doc/pinmap.md.

    python3 tools/wiring.py                       # from any folder
    python3 tools/wiring.py doc/pinmap.md doc     # or name the page and the folder to write in

With no arguments it reads doc/pinmap.md beside this script's own folder and
writes the drawings beside the page, so it runs the same from the repository
root, from tools/ or from anywhere else. It writes SVG only, and prints each
file it wrote with the counts its caption gives. Python 3 standard library only.

Why a generator
---------------
pinmap.md is the only copy of the P4's pins and of the wires. A drawing made by
hand would be a second copy, free to disagree with the first. These drawings
are views of the page, redrawn whenever it changes: never edit one, change
pinmap.md and run this script.

What it reads
-------------
- Every table with the columns from, to and colour is a connections table: one
  row per wire, each end written REF.PAD, the wire belonging to the level-2
  section (## heading) its table sits in. A wire that runs through a
  connector's pin names that pin in a through column: it stays one row, drawn
  as two runs, one on each face of the connector. A note that says "heavy"
  draws the thickest line, one that says "cable" a USB cable's.
- The table with the columns pin, use and goes to, the P4's pins: each row has
  to name every pad its pin's wires reach, commas between them where a bus
  reaches several, and every P4 pin a wire reaches, 3V3 and GND aside, needs
  its row.
- The sentence that starts "Colours:", for the legend.
- The pictures the page embeds, ![...](wiring....svg): the one above the first
  section is the whole drawing, and one inside a section is that section's.

P4.3V3 and P4.GND are pins in many places of the board, so a wire's note has to
say which: "row 20's 3V3 pin", "SPI port", "I2C block, column 3", "power
block, row 2" (the power block has a GND in each row). GPIO7 and GPIO8 come out
on all three columns of the I2C block, so their note names the column too;
column 3 is the one nearest the board's edge with the ports.

What the page does not hold lives here: PARTS, a small library of the parts
(each one's look, its pads in their order along its edges, and where it sits:
in the cage, on the perfboard or on the bench), and LAYOUT, where each part is
drawn. A connection naming a part or a pad PARTS does not know stops the script
with a message naming the page's line, as does a part LAYOUT does not place.

What it draws
-------------
A wiring view, not a schematic: the bench seen from above, not to scale, with
the cables leaving the cage on the side facing the electronics, to the right.
Every part is drawn roughly as it looks (the IO board with the FireBeetle
seated on it, the green HX711 module, the round microphone boards, the bar
load cell, the motor's bell from above, the SDP810 from its side, barbs up as
it stands in the cage, the purple vibration sensor from above as it hangs parts
down under the motor's seat, its back up and its axes as they lie, the AHT20
and BMP280 module with its two chips and its header, the SHT45's breakout in
its slot, the motor's servo connector, each lamp's green LED and its resistor
beside the part the lamp shows, the display from its back, where its header and
the parts soldered at it are) with its pads in their physical order, but the
AHT20 and BMP280 module's, a placeholder until the module in hand gives its
own, and placed where it sits. Three differ from the bench, as the whole
drawing's subtitle says: the IO board is drawn beside the perfboard, not under
it as it is built, the AHT20 and BMP280 module by the I2C block, not under the
display's stand, and the display flat, not on its stand: the drawing shows
wires, not the stack. Two in the cage differ too, as its notes say: the SDP810,
drawn from its side, and the vibration sensor, drawn beside the motor whose
seat it hangs under, where the motor would hide it. Two outlines follow the
parts: a circle, the cage, centred on the motor's axis, round every part in it,
and a rectangle, the perfboard, round every part on it, the plugs at its edge
facing the cage. A socket is drawn
with its plug in it, and the motor's plug as its two halves joined, each pin
straight through, with an end on either face. Wires are polylines in the
table's colours, supply wires thicker and heavy leads thicker still; they
carry no labels, since each runs from a named pad to a named pad.

The whole drawing has everything in colour. Each section's drawing has the
same layout and the same routes, so that the drawings compare at a glance: the
section's wires and the parts they reach in colour, and the rest faded. The
script then checks its drawing and reports any lettering that touches other
lettering or that a wire runs over, any wire through a part, any part over
another part, and any part drawn inside an outline it does not sit in. It
prints each file it wrote with its counts, the crossings, and those warnings.

How the wires find their way
----------------------------
The cables of parts with leads are laid out, not routed: a microphone's lead
fans from the module's two rows of pads into its socket's order, and the load
cell's four leads run side by side to their socket, both nested so that no
wire of the cable crosses another; the vibration sensor's ribbon runs flat in
its socket's order and fans out to the module's pads, crossing only where a
core must reach a pad out of that order; the SDP810's lead leaves the cage as
one bundle below it and joins the ribbon at the tower's I2C plug, each core
turning in beside its pin, where the two cables cross as they must; and the
wires soldered at the display's header run in the strip behind it, nested
round the reset resistor and capacitor (lead_paths below). A lamp across a
lead's supply cores near its far end gets a pocket between them: under the
SDP810 the pocket holds the lamp, whose wires reach both pins without
crossing a core; under a microphone it holds only the lamp's two wires, which
cross the innermost core to reach the lamp beside the module. Everything else
is routed around them.

Every pad sits on a grid point. Each wire is routed in turn with A*, a
shortest-path search that also charges for bends, for crossing another wire
and for running right next to one or next to a part, so wires come out
straight, cross rarely and keep a lane apart where there is room. Wires that
join the same two parts are one cable and run side by side at no charge. A
lane taken by one wire cannot be shared lengthwise by another, so wires never
lie on top of each other; they may only cross at right angles, and never turn
where they cross. Part bodies and lettering are closed to wires, and so are
the drawing's edges and the cage's outline except on the side facing the
perfboard, where the cables cross it; inside the cage is closed to every wire
that ends nowhere in it. The IO board is open (on the bench the jumpers run
above it) but costs a little, so wires leave it by the shortest way; three
rules keep it readable:

- inside the IO block wires run only between its rows, and inside the I2C
  block only between its columns, after a stub of at most two lanes from the
  pin, so no wire lies along a line of pins;
- a port's frame (SPI, UART, power) is closed except for a lane three wide
  from each pin to the board's edge, so no wire threads between its pins;
- two wires on one pin arrive from different sides.

Which wire goes first changes what the later ones can do, so a few orders are
tried, each with the heavy leads first so that the thickest wires take the
straightest ways; in each, the wires that cross most are then taken out and
routed again with all the others in place, and kept only where they now cross
fewer, and a cable that still crosses itself is routed again: one of two to
four wires in every order of its wires, a larger one shortest first and longest
first. The order with the fewest crossings, then bends, then length, is drawn;
a fixed seed makes every run draw the same.
"""

import argparse
import heapq
import itertools
import math
import os
import random
import re
import sys

# ---------------------------------------------------------------------------
# Sizes and colours

GRID = 10                        # px between two routing lanes; every pad sits on a grid point
PAD_TEXT = 8.5                   # px, a pad's name printed on its part
FONT = "DejaVu Sans, Verdana, Arial, sans-serif"
FADED = 0.2                      # opacity of what a section's drawing leaves out

# The table's colour words, drawn as a core line over a slightly wider casing.
# The casing keeps a wire visible where it crosses another or runs over the
# dark IO board; white wires get a grey casing so they show on the page.
WIRE_COLOURS = {
    "red": ("#d0312d", "#ffffff"),
    "black": ("#1b1b1b", "#ffffff"),
    "yellow": ("#e0a800", "#ffffff"),
    "blue": ("#1f66d1", "#ffffff"),
    "purple": ("#8e44ad", "#ffffff"),
    "orange": ("#f07800", "#ffffff"),
    "brown": ("#8b5a2b", "#ffffff"),
    "grey": ("#8c8c8c", "#ffffff"),
    "green": ("#2e9e44", "#ffffff"),
    "white": ("#ffffff", "#6f6f6f"),
}
THIN, SUPPLY, CABLE, HEAVY = 2.4, 3.2, 4.2, 5.6      # px, stroke widths
# The display's header: three lanes between pins, two of them for the wires soldered at the
# header to leave a pin between its neighbours' rows; and the strip behind it, deep enough
# for those wires, the parts they reach and a strap round them.
DISPLAY_PITCH = 3 * GRID
DISPLAY_STRIP = 11.5 * GRID

GOLD = "#c9a227"
GOLD_DARK = "#8f7420"
SILK = "#f2f2f2"                 # silkscreen on a dark board
BOARD = "#2b3036"                # the IO board's black solder mask, lightened so black wires show on it
INK = "#1d1d1f"
MUTED = "#5b6168"
CONTEXT = "#8d959d"              # the cage's outline, drawn faintly behind the wiring

# ---------------------------------------------------------------------------
# Measuring text
#
# An SVG names its fonts and does not carry them, so the width of a label
# depends on the font the viewer has. These are the advance widths of DejaVu
# Sans, in 1/2048 of the font size: about as wide as Verdana and wider than
# Arial or Helvetica, so lettering that fits here fits in a browser too.

WIDTH_CHARACTERS = (" !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ"
                    "[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~µΩ°±·–—→×²≈−")
WIDTH_REGULAR = (
    651, 821, 942, 1716, 1303, 1946, 1597, 563, 799, 799, 1024, 1716, 651, 739, 651, 690,
    1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 690, 690, 1716, 1716, 1716,
    1087, 2048, 1401, 1405, 1430, 1577, 1294, 1178, 1587, 1540, 604, 604, 1343, 1141, 1767,
    1532, 1612, 1235, 1612, 1423, 1300, 1251, 1499, 1401, 2025, 1403, 1251, 1403, 799, 690,
    799, 1716, 1024, 1024, 1255, 1300, 1126, 1300, 1260, 721, 1300, 1298, 569, 569, 1186,
    569, 1995, 1298, 1253, 1300, 1300, 842, 1067, 803, 1298, 1212, 1675, 1212, 1212, 1075,
    1303, 690, 1303, 1716, 1303, 1565, 1024, 1716, 651, 1024, 2048, 1716, 1716, 821, 1716, 1716)
WIDTH_BOLD = (
    713, 934, 1067, 1716, 1425, 2052, 1786, 627, 936, 936, 1071, 1716, 778, 850, 778, 748,
    1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 819, 819, 1716, 1716, 1716,
    1188, 2048, 1585, 1561, 1503, 1700, 1399, 1399, 1681, 1714, 762, 762, 1587, 1305, 2038,
    1714, 1741, 1501, 1741, 1577, 1475, 1397, 1663, 1585, 2259, 1579, 1483, 1485, 936, 748,
    936, 1716, 1024, 1024, 1382, 1466, 1214, 1466, 1389, 891, 1466, 1458, 702, 702, 1362,
    702, 2134, 1458, 1407, 1466, 1466, 1010, 1219, 979, 1458, 1335, 1892, 1321, 1335, 1192,
    1458, 748, 1458, 1716, 1507, 1741, 1024, 1716, 778, 1024, 2048, 1716, 1716, 897, 1716, 1716)
REGULAR_WIDTHS = dict(zip(WIDTH_CHARACTERS, WIDTH_REGULAR))
BOLD_WIDTHS = dict(zip(WIDTH_CHARACTERS, WIDTH_BOLD))


def text_width(text, size, bold=False):
    """Width in px of one line of text at a font size in px."""
    table = BOLD_WIDTHS if bold else REGULAR_WIDTHS
    units = 0
    for character in text:
        units += table.get(character, 1600)     # anything unlisted: as wide as a capital
    return units * size / 2048.0


def text_box(x, y, text, size, bold=False, anchor="middle", vertical=False, margin=0.0):
    """The rectangle a line of text covers when its middle line passes through y."""
    width = text_width(text, size, bold)
    height = size * 1.2
    if vertical:
        # Turned a quarter to the left about (x, y); only centred text is turned.
        return (x - height / 2 - margin, y - width / 2 - margin,
                x + height / 2 + margin, y + width / 2 + margin)
    if anchor == "middle":
        left = x - width / 2
    elif anchor == "start":
        left = x
    else:
        left = x - width
    return (left - margin, y - height / 2 - margin, left + width + margin, y + height / 2 + margin)


# ---------------------------------------------------------------------------
# Writing SVG

def escape(text):
    return (str(text).replace("&", "&amp;").replace("<", "&lt;")
            .replace(">", "&gt;").replace('"', "&quot;"))


def number(value):
    """At most two decimals and no trailing zeros, so the file stays small and stable."""
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("", "-0") else text


def svg_text(x, y, text, size, fill=INK, weight="normal", anchor="middle", vertical=False,
             italic=False, halo=False):
    """One line of text whose middle line passes through y; vertical text reads upwards.

    A halo is a white outline painted under the letters, so they stay legible
    where a faint line runs behind them."""
    baseline = y + size * 0.35
    attributes = [f'x="{number(x)}"', f'y="{number(baseline)}"', f'font-size="{number(size)}"',
                  f'fill="{fill}"']
    if weight != "normal":
        attributes.append(f'font-weight="{weight}"')
    if anchor != "start":
        attributes.append(f'text-anchor="{anchor}"')
    if italic:
        attributes.append('font-style="italic"')
    if halo:
        attributes.append('stroke="#ffffff" stroke-width="3" stroke-linejoin="round" '
                          'paint-order="stroke"')
    if vertical:
        attributes.append(f'transform="rotate(-90 {number(x)} {number(y)})"')
    return f"<text {' '.join(attributes)}>{escape(text)}</text>"


def svg_polyline(points, colour, width, dash=None, cap="round"):
    text = " ".join(f"{number(x)},{number(y)}" for x, y in points)
    extra = f' stroke-dasharray="{dash}"' if dash else ""
    return (f'<polyline points="{text}" fill="none" stroke="{colour}" stroke-width="{number(width)}" '
            f'stroke-linecap="{cap}" stroke-linejoin="round"{extra}/>')


def svg_rect(rect, fill, stroke="none", width=0.0, radius=0.0, dash=None):
    x0, y0, x1, y1 = rect
    extra = ""
    if radius:
        extra += f' rx="{number(radius)}"'
    if stroke != "none":
        extra += f' stroke="{stroke}" stroke-width="{number(width)}"'
    if dash:
        extra += f' stroke-dasharray="{dash}"'
    return (f'<rect x="{number(x0)}" y="{number(y0)}" width="{number(x1 - x0)}" '
            f'height="{number(y1 - y0)}" fill="{fill}"{extra}/>')


def svg_circle(x, y, radius, fill, stroke="none", width=0.0, dash=None):
    extra = ""
    if stroke != "none":
        extra += f' stroke="{stroke}" stroke-width="{number(width)}"'
    if dash:
        extra += f' stroke-dasharray="{dash}"'
    return f'<circle cx="{number(x)}" cy="{number(y)}" r="{number(radius)}" fill="{fill}"{extra}/>'


def overlaps(first, second):
    return not (first[2] <= second[0] or second[2] <= first[0] or
                first[3] <= second[1] or second[3] <= first[1])


def grow(rect, margin):
    return (rect[0] - margin, rect[1] - margin, rect[2] + margin, rect[3] + margin)


def snap(value):
    return int(round(value / GRID)) * GRID


# ---------------------------------------------------------------------------
# The parts
#
# Each part has a look (which builder below draws it), its pads in their order
# along its edges, one list per edge, where it sits ('cage', 'perfboard' or
# 'bench'), and a few words of lettering. The pads' names are the ones printed
# on the part, or on its leads, as the tables on the page write them.

class Part:
    def __init__(self, ref, kind, edges, zone, words="", leads=None, pitch=2, ink=INK):
        self.ref = ref
        self.kind = kind
        self.edges = [list(edge) for edge in edges]
        self.zone = zone
        self.words = words
        self.leads = leads or {}        # a lead's colour, for parts with leads of their own
        self.pitch = pitch              # a socket: lanes from one pin to the next
        self.ink = ink                  # a small part's lettering: SILK where it lies on a board

    def pad_names(self):
        return [name for edge in self.edges for name in edge]


# The P4: DFRobot's IO expansion board with the FireBeetle 2 ESP32-P4 seated on
# it. The IO block's rows, from the end away from the I2C block, each with an
# IO, a 3V3 and a GND pin; the SPI, UART and power ports down the board's edge;
# the I2C block, three columns of the same four pins; the FireBeetle's two
# USB-C sockets. The prints are the board's own lettering where it is not the
# pad's name.
P4_IO_ROWS = ("GPIO4", "GPIO5", "GPIO20", "GPIO21", "GPIO22", "GPIO23", "GPIO31", "GPIO32",
              "GPIO33", "GPIO34", "GPIO35", "GPIO36", "GPIO48", "GPIO49", "GPIO50", "GPIO51",
              "GPIO52")
P4_IO_COLUMNS = ("IO", "3V3", "GND")
P4_PORTS = {
    "spi": ("GPIO30", "GPIO29", "GPIO28", "GND", "3V3"),
    "uart": ("GPIO37", "GPIO38", "GND", "3V3"),
    "power": ("RST", "GND", "VIN", "GND"),          # two rows of two: RST and GND, VIN and GND
}
P4_I2C = ("3V3", "GND", "GPIO8", "GPIO7")
P4_I2C_COLUMNS = 3
P4_USB = ("USB_CDC", "USB_OTG")
P4_UNUSED = ("USB_OTG",)
P4_PRINTS = {"GPIO30": "30/MI", "GPIO29": "29/MO", "GPIO28": "28/SCK", "GPIO37": "37/T",
             "GPIO38": "38/R", "VIN": "VIN:5V", "GPIO8": "8/C", "GPIO7": "7/D"}

MICROPHONE_PADS = (("SCK", "WS", "L/R"), ("SD", "VCC", "GND"))
SOCKET_PADS = (("SCK", "WS", "GND", "3V3", "SD"),)            # pin 1 to pin 5
# The tower's I2C socket and the load cell's, pin 1 to pin 4: alike, so their orders match 3V3
# with E+ and GND with E-, and swapping their plugs harms nothing.
TOWER_SOCKET_PADS = (("3V3", "GND", "SDA", "SCL"),)
CELL_SOCKET_PADS = (("E+", "E-", "S+", "S-"),)
# A lamp's two parts, chips each between two pads: its resistor's ends, 1 on the 3V3 side and 2
# to the LED, and the LED's anode, +, and cathode, -.
LAMP_RESISTOR_PADS = (("1",), ("2",))
LED_PADS = (("+",), ("-",))
# The display's header, pin 1 to pin 9.
DISPLAY_PADS = (("VCC", "GND", "CS", "RESET", "DC", "SDI", "SCK", "LED", "SDO"),)

PARTS = [
    Part("P4", "p4", [P4_IO_ROWS + P4_IO_COLUMNS[1:]] + list(P4_PORTS.values()) +
         [P4_I2C, P4_USB], "bench", "FireBeetle 2 ESP32-P4"),
    Part("HOST", "computer", [("USB",)], "bench", "console, Python tool"),
    Part("CHARGER", "charger", [("USB-C",)], "bench", "USB-C PD charger"),
    Part("PD_TRIGGER", "pd_trigger", [("IN",), ("OUT+", "OUT-")], "perfboard", "USB-C PD"),
    Part("VOLTMETER", "voltmeter", [("-", "+")], "perfboard", "3-30 V",
         leads={"+": "red", "-": "black"}),
    Part("MINI360", "step_down", [("IN+", "IN-"), ("OUT+", "OUT-")], "perfboard", "Mini360"),
    Part("DIODE", "diode", [("A", "K")], "perfboard", "1N5817"),
    Part("INA226", "ina226", [("VCC", "GND", "SCL", "SDA", "ALE", "VBS"), ("IN+", "IN-")],
         "perfboard", "R010"),
    Part("SDP810", "sdp810", [("SDA", "GND", "VDD", "SCL")], "cage", "±500 Pa"),
    Part("ESC", "esc", [("LiPo+", "LiPo-"), ("PWM", "TLM", "LED"), ("A", "B", "C")], "perfboard",
         "AM32"),
    Part("CAPACITOR", "capacitor", [("+", "-")], "perfboard", "220 µF 35 V"),
    Part("MOTOR", "motor", [("A", "B", "C")], "cage", "2900 KV"),
    # The motor's plug, a servo extension lead's latched connector, sits at the perfboard's
    # edge facing the cage, by the ESC.
    Part("MOTOR_PLUG", "servo_connector", [("A", "B", "C")], "perfboard", "servo lead, latched"),
    Part("HX711", "hx711", [("E+", "E-", "A-", "A+", "B-", "B+"), ("GND", "DT", "SCK", "VCC")],
         "perfboard", "reads the load cell"),
    # The cell's leads, in the order of its socket's pins.
    Part("LOAD_CELL", "load_cell", [("E+", "E-", "S+", "S-")], "cage", "TAL221 100 g",
         leads={"E+": "red", "E-": "black", "S+": "green", "S-": "white"}),
    Part("LOAD_CELL_SOCKET", "socket", CELL_SOCKET_PADS, "perfboard"),
    Part("MIC_TOP", "microphone", MICROPHONE_PADS, "cage"),
    Part("MIC_PLANE", "microphone", MICROPHONE_PADS, "cage"),
    Part("MIC_BOTTOM", "microphone", MICROPHONE_PADS, "cage"),
    Part("MIC_TOP_SOCKET", "socket", SOCKET_PADS, "perfboard"),
    Part("MIC_PLANE_SOCKET", "socket", SOCKET_PADS, "perfboard"),
    Part("MIC_BOTTOM_SOCKET", "socket", SOCKET_PADS, "perfboard"),
    # The vibration sensor, its pads in their printed order, and the tower's I2C socket, which
    # its ribbon shares with the SDP810's lead: three lanes from pin to pin, room for the wires
    # that meet at 3V3, the ribbon's and the SDP810's cores behind the plug and the P4's and
    # the pull-ups' on the board. Its pull-ups stand beside it on the perfboard.
    Part("QMI8658C", "imu", [("VCC", "GND", "SCL", "SDA", "XDA", "XCL", "ADO", "INT")], "cage",
         "six-axis"),
    Part("TOWER_I2C_SOCKET", "socket", TOWER_SOCKET_PADS, "perfboard", pitch=3),
    Part("TOWER_SDA_PULLUP", "resistor", [("2",), ("1",)], "perfboard", "2.2 kΩ"),
    Part("TOWER_SCL_PULLUP", "resistor", [("2",), ("1",)], "perfboard", "2.2 kΩ"),
    # The lamps, each a green LED and its resistor in series near the far end of a lead, by the
    # part it shows: on each microphone's module, and on the SDP810's lead low on its post.
    Part("MIC_TOP_LAMP", "led", LED_PADS, "cage", "green"),
    Part("MIC_TOP_LAMP_RESISTOR", "chip_resistor", LAMP_RESISTOR_PADS, "cage", "1.5 kΩ"),
    Part("MIC_PLANE_LAMP", "led", LED_PADS, "cage", "green"),
    Part("MIC_PLANE_LAMP_RESISTOR", "chip_resistor", LAMP_RESISTOR_PADS, "cage", "1.5 kΩ"),
    Part("MIC_BOTTOM_LAMP", "led", LED_PADS, "cage", "green"),
    Part("MIC_BOTTOM_LAMP_RESISTOR", "chip_resistor", LAMP_RESISTOR_PADS, "cage", "1.5 kΩ"),
    Part("SDP810_LAMP", "led", LED_PADS, "cage", "green"),
    Part("SDP810_LAMP_RESISTOR", "chip_resistor", LAMP_RESISTOR_PADS, "cage", "1.5 kΩ"),
    # The room's air: the AHT20 and BMP280 module on the perfboard and the SHT45 in its slot
    # beside it, out of the electronics' box. The module's header is drawn VCC, GND, SCL, SDA, a
    # placeholder: makers order its four pins in their own ways, so its own order replaces this
    # once the module in hand gives it (assembly.md reads its printed names).
    Part("AHT20_BMP280", "air_module", [("VCC", "GND", "SCL", "SDA")], "perfboard",
         "the room's pressure"),
    Part("SHT45", "breakout", [("VCC", "GND", "SCL", "SDA")], "bench", "in its slot"),
    # The display stands on the perfboard; its reset resistor and capacitor are soldered at its
    # header and drawn there, after it, so that they lie on it, lettered in its silkscreen's white.
    Part("DISPLAY", "display", DISPLAY_PADS, "perfboard", "2.8-inch ILI9341"),
    Part("RESET_RESISTOR", "resistor", [("1",), ("2",)], "perfboard", "10 kΩ", ink=SILK),
    Part("RESET_CAPACITOR", "ceramic", [("2",), ("1",)], "perfboard", "1 µF", ink=SILK),
]
# The kinds a wire can run through, a pin on each face.
CONNECTORS = ("socket", "servo_connector")


# ---------------------------------------------------------------------------
# Reading pinmap.md

PAGE = "pinmap.md"          # the page being read, as messages name it; set from the command line


def refuse(message):
    """Stop with a message for the person editing the page; nothing is written."""
    sys.stderr.write("wiring.py: " + message + "\n")
    sys.exit(1)


def split_cells(line):
    """'| a | b |' -> ['a', 'b']; a backslash-escaped pipe stays inside its cell."""
    text = line.strip()
    if text.startswith("|"):
        text = text[1:]
    if text.endswith("|") and not text.endswith("\\|"):
        text = text[:-1]
    return [cell.strip().replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", text)]


def read_tables(text):
    """Every markdown table of the page, with the level-2 section it sits in.

    A row is a dict keyed by the lower-cased column names, plus '_line', its
    line number in the page, for messages."""
    tables = []
    section = ""
    lines = text.splitlines()
    rule = re.compile(r"^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*$")
    index = 0
    while index < len(lines):
        line = lines[index]
        heading = re.match(r"^##\s+(.*?)\s*$", line)       # '##' and not '###'
        if heading:
            section = heading.group(1)
        if line.lstrip().startswith("|") and index + 1 < len(lines) and rule.match(lines[index + 1]):
            headers = [cell.lower() for cell in split_cells(line)]
            rows = []
            index += 2
            while index < len(lines) and lines[index].lstrip().startswith("|"):
                row = dict(zip(headers, split_cells(lines[index])))
                row["_line"] = index + 1
                rows.append(row)
                index += 1
            tables.append({"section": section, "headers": headers, "rows": rows})
            continue
        index += 1
    return tables


# A picture the page embeds: ![words](wiring.svg) or ![words](wiring_power.svg).
PICTURE = re.compile(r"!\[[^\]]*\]\((wiring[A-Za-z0-9_]*\.svg)\)")


def read_pictures(text):
    """Which drawing each section embeds: '' for the whole drawing, above the first section."""
    pictures = {}
    section = ""
    for number_, line in enumerate(text.splitlines(), 1):
        heading = re.match(r"^##\s+(.*?)\s*$", line)
        if heading:
            section = heading.group(1)
        for name in PICTURE.findall(line):
            if section in pictures and pictures[section] != name:
                where = f'under "## {section}"' if section else "above the first section"
                refuse(f"{PAGE} line {number_}: two drawings {where}, {pictures[section]} and {name}")
            if name in pictures.values() and pictures.get(section) != name:
                refuse(f"{PAGE} line {number_}: {name} is embedded in two sections")
            pictures[section] = name
    return pictures


class Connection:
    """One row of a connections table: a wire, from one pad to another, perhaps through a
    connector's pin."""

    def __init__(self, number_, row, section):
        self.number = number_                   # the row's place among all the page's rows
        self.line = row["_line"]
        self.section = section
        self.start = row["from"].strip()
        self.end = row["to"].strip()
        self.through = row.get("through", "").strip()
        self.colour = row["colour"].strip().lower()
        self.note = row.get("note", "").strip()


class Wire:
    """What the router draws: a whole connection, or one of the two runs of a connection
    that goes through a connector's pin, from its start to the pin or from the pin on."""

    def __init__(self, index, connection):
        self.index = index                      # this run's own number: the router knows a wire by it
        self.connection = connection
        self.row = connection.number            # two runs of one row share it
        self.line = connection.line
        self.section = connection.section
        self.start_text = connection.start
        self.end_text = connection.end
        self.colour = connection.colour
        self.note = connection.note
        self.via = None                         # 'REF.PAD' of the pin a run goes through
        self.run = 0                            # 0: the whole row; 1: start to the pin; 2: the pin on
        self.start = None                       # Pad
        self.end = None                         # Pad
        self.points = []                        # the routed polyline, px
        note = self.note.lower()
        if "heavy" in note:
            self.width = HEAVY
        elif self.colour in ("red", "black"):
            self.width = SUPPLY
        elif "cable" in note:
            self.width = CABLE
        else:
            self.width = THIN


def read_page(path, parts):
    """The page's text, its connections, the router's wires, the P4's pins and its pictures."""
    try:
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
    except OSError as error:
        refuse(f"cannot read {path}: {error}")
    tables = read_tables(text)

    def check_end(line, end):
        match = re.fullmatch(r"([A-Za-z0-9_]+)\.(.+)", end)
        if not match:
            refuse(f"{PAGE} line {line}: '{end}' is not written REF.PAD")
        ref, pad = match.group(1), match.group(2)
        if ref not in parts:
            refuse(f"{PAGE} line {line}: {end} names the part {ref}, which tools/wiring.py's "
                   f"PARTS does not know (it knows {', '.join(parts)})")
        if pad not in parts[ref].pad_names():
            names = sorted(set(parts[ref].pad_names()), key=natural)
            refuse(f"{PAGE} line {line}: {end} names the pad {pad}, which {ref} does not have "
                   f"(its pads: {', '.join(names)})")

    connections = []
    for table in tables:
        if not all(column in table["headers"] for column in ("from", "to", "colour")):
            continue
        if not table["section"]:
            refuse(f"{PAGE} line {table['rows'][0]['_line'] if table['rows'] else 0}: a connections "
                   "table above the first section belongs to no section")
        for row in table["rows"]:
            connection = Connection(len(connections), row, table["section"])
            if connection.colour not in WIRE_COLOURS:
                refuse(f"{PAGE} line {connection.line}: the colour '{row['colour']}' is not one the "
                       f"drawing knows ({', '.join(WIRE_COLOURS)})")
            for end in (connection.start, connection.end):
                check_end(connection.line, end)
            if connection.through:
                check_end(connection.line, connection.through)
                if connection.through in (connection.start, connection.end):
                    refuse(f"{PAGE} line {connection.line}: the wire ends at {connection.through}, "
                           "so it cannot run through it")
                if parts[connection.through.split(".", 1)[0]].kind not in CONNECTORS:
                    refuse(f"{PAGE} line {connection.line}: {connection.through} is not a socket's "
                           "or a plug's pin, so no wire can run through it")
            connections.append(connection)
    if not connections:
        refuse(f"{PAGE} has no connections table (columns from, to, colour)")

    # The router's wires: a connection through a pin is two runs that meet at the pin,
    # each drawn as a wire of its own.
    wires = []
    for connection in connections:
        wire = Wire(len(wires), connection)
        if not connection.through:
            wires.append(wire)
            continue
        wire.end_text, wire.via, wire.run = connection.through, connection.through, 1
        wires.append(wire)
        second = Wire(len(wires), connection)
        second.start_text, second.via, second.run = connection.through, connection.through, 2
        wires.append(second)

    pins = None
    for table in tables:
        if all(column in table["headers"] for column in ("pin", "use", "goes to")):
            pins = table["rows"]
    if pins is None:
        refuse(f"{PAGE} has no table of the P4's pins (columns pin, use, goes to)")
    check_pins(pins, connections)
    return text, connections, wires, read_pictures(text)


def check_pins(pins, connections):
    """The table of the P4's pins and the connections tables are two views of one set of
    wires: each pin's row must name every pad its wires reach and nothing else, and each
    wire to a P4 pin, but for its 3V3 and GND pins, must have its row."""
    listed = {}
    for row in pins:
        pin = row["pin"].strip()
        if pin in listed:
            refuse(f"{PAGE} line {row['_line']}: the pin {pin} has two rows")
        listed[pin] = row
    reached = {}
    for connection in connections:
        for here, there in ((connection.start, connection.end), (connection.end, connection.start)):
            if not here.startswith("P4."):
                continue
            pad = here.split(".", 1)[1]
            if pad in ("3V3", "GND"):
                continue
            # A wire through a pin goes to that pin first, and that is where the P4's pin goes.
            reached.setdefault(pad, []).append((connection, connection.through or there, there))
    for pin, row in listed.items():
        # A pin on a bus goes to several pads: the cell names each, with commas between them.
        targets = [target.strip() for target in row["goes to"].split(",") if target.strip()]
        if pin not in reached:
            refuse(f"{PAGE} line {row['_line']}: P4.{pin} goes to {', '.join(targets)}, but no "
                   f"connection has P4.{pin} at an end")
        others = ", ".join(first for _, first, _ in reached[pin])
        for target in targets:
            if not any(target in (first, final) for _, first, final in reached[pin]):
                refuse(f"{PAGE} line {row['_line']}: P4.{pin} goes to {target} here, but its "
                       f"connections go to {others}")
        # And the other way: each wire from the pin has to be named in its row, so a second
        # part on a bus cannot be left out of the table.
        for connection, first, final in reached[pin]:
            if first not in targets and final not in targets:
                refuse(f"{PAGE} line {row['_line']}: P4.{pin} has a wire to {first} (line "
                       f"{connection.line}), which its row does not name")
    for pin, ends in reached.items():
        if pin not in listed:
            refuse(f"{PAGE} line {ends[0][0].line}: P4.{pin} has a wire but no row in the table "
                   "of the P4's pins")


def colour_meanings(page):
    """What each colour stands for, read from the page's sentence that starts 'Colours:', and
    what a heavy lead is, from the sentence that says 'heavy lead is' or 'heavy leads are'."""
    prose = " ".join(page.split())
    names = "|".join(WIRE_COLOURS)
    meanings = {}
    sentence = re.search(r"Colours?:\s*(.*?)(?:\.\s|\.$)", prose)
    if sentence:
        body = sentence.group(1)
        lead = re.search(r"\(([^)]*)\)", body)
        if lead:
            for colour, what in re.findall(rf"\b({names}) ([^,)]+)", lead.group(1)):
                meanings.setdefault("lead " + colour, what.strip())
        body = re.sub(r"\([^)]*\)", "", body)
        # A meaning runs to the next colour's "for", so it may hold a comma of its own:
        # "purple for word select and the display's CS, DC and RESET, orange for ...".
        pattern = rf"\b({names}) for (.+?)(?=,? and (?:{names}) for |, (?:{names}) for |;|$)"
        for colour, meaning in re.findall(pattern, body):
            meanings.setdefault(colour, meaning.strip())
    heavy = re.search(r"[Hh]eavy leads? (?:is|are) (.*?)(?:\.\s|\.$)", prose)
    if heavy:
        meanings["heavy"] = heavy.group(1).strip()
    return meanings


def natural(name):
    """A sort key that puts GPIO4 before GPIO20."""
    return [int(piece) if piece.isdigit() else piece for piece in re.split(r"(\d+)", name)]


# ---------------------------------------------------------------------------
# Drawing a part
#
# Every part is drawn in its own coordinates (u to the right, v down, pads on
# the edges as the part is usually held) and then turned by a multiple of 90
# degrees and moved onto the canvas by a Frame. Lettering stays upright
# whatever the turn.

class Frame:
    def __init__(self, x, y, width, height, turn):
        if turn % 90:
            raise ValueError("parts turn in quarter turns")
        self.x, self.y = x, y
        self.width, self.height = width, height
        self.turn = turn % 360

    def size(self):
        """Width and height on the canvas."""
        if self.turn in (90, 270):
            return self.height, self.width
        return self.width, self.height

    def point(self, u, v):
        """A point of the part on the canvas; turns are clockwise."""
        if self.turn == 0:
            return self.x + u, self.y + v
        if self.turn == 90:
            return self.x + self.height - v, self.y + u
        if self.turn == 180:
            return self.x + self.width - u, self.y + self.height - v
        return self.x + v, self.y + self.width - u

    def vector(self, du, dv):
        x0, y0 = self.point(0, 0)
        x1, y1 = self.point(du, dv)
        return x1 - x0, y1 - y0

    def rect(self, u0, v0, u1, v1):
        ax, ay = self.point(u0, v0)
        bx, by = self.point(u1, v1)
        return (min(ax, bx), min(ay, by), max(ax, bx), max(ay, by))

    def side(self, side):
        order = "NESW"
        return order[(order.index(side) + self.turn // 90) % 4]


class Pad:
    def __init__(self, ref, name, x, y, side):
        self.ref = ref
        self.name = name
        self.x, self.y = x, y           # the anchor: a grid point just outside the part
        self.side = side                # the side of the part it is on, on the canvas
        self.wires = []
        self.block = ""                 # P4 only: which block, row and column
        self.row = ""
        self.column = 0
        self.mark = None                # where the pad itself is drawn, if not at the anchor


class Sketch:
    """One part's drawing on the canvas, with what the router and the checks must avoid."""

    def __init__(self, ref, kind, frame):
        self.ref = ref
        self.kind = kind
        self.frame = frame
        self.elements = []          # SVG, drawn under the wires
        self.bodies = []            # rects closed to wires
        self.discs = []             # circles closed to wires
        self.letters = []           # rects of lettering, closed to wires
        self.lettering = []         # (rect, text) of every piece of lettering, for the overlap check
        self.captions = []          # rects of the lettering outside the part, for the overlap check
        self.surfaces = []          # rects open to wires at a small cost (the IO board)
        self.keepouts = []          # rects closed to wires but for corridors (a port's frame)
        self.corridors = []         # grid points reopened inside a keep-out: a pin's way out
        self.one_way = []           # (rect, 'vertical' or 'horizontal'): the only way wires run there
        self.pads = {}
        self.extra_pads = []        # the P4: several pins share a name; a socket: its second faces
        self.faces = {}             # a socket: pin -> (its lead's end, its board's end)

    def caption(self, side, lines, gap=None, on_canvas=False):
        """Lines of lettering just outside the part, on one of its own sides (N, E, S or W),
        or on a side of the canvas when on_canvas is set.

        Whatever the turn, the lettering stays upright and clear of the part."""
        gap = GRID * 0.8 if gap is None else gap
        width, height = self.frame.size()
        x0, y0 = self.frame.x, self.frame.y
        x1, y1 = x0 + width, y0 + height
        canvas_side = side if on_canvas else self.frame.side(side)
        widths = [text_width(text, size, weight == "bold") for text, size, _, weight in lines]
        heights = [size * 1.25 for _, size, _, _ in lines]
        block_width, block_height = max(widths), sum(heights)
        if canvas_side == "N":
            cx, top = (x0 + x1) / 2, y0 - gap - block_height
        elif canvas_side == "S":
            cx, top = (x0 + x1) / 2, y1 + gap
        elif canvas_side == "W":
            cx, top = x0 - gap - block_width / 2, (y0 + y1) / 2 - block_height / 2
        else:
            cx, top = x1 + gap + block_width / 2, (y0 + y1) / 2 - block_height / 2
        for (text, size, fill, weight), line_height in zip(lines, heights):
            self.write_at(cx, top + line_height / 2, text, size, fill, weight, halo=True)
            top += line_height

    # Shapes, in the part's own coordinates.
    def box(self, u0, v0, u1, v1, fill, stroke="none", width=0.0, radius=0.0, body=False,
            dash=None):
        rect = self.frame.rect(u0, v0, u1, v1)
        self.elements.append(svg_rect(rect, fill, stroke, width, radius, dash))
        if body:
            self.bodies.append(rect)
        return rect

    def disc(self, u, v, radius, fill, stroke="none", width=0.0, body=False, dash=None):
        x, y = self.frame.point(u, v)
        self.elements.append(svg_circle(x, y, radius, fill, stroke, width, dash))
        if body:
            self.discs.append((x, y, radius))

    def line(self, points, colour, width, dash=None, cap="round"):
        canvas = [self.frame.point(u, v) for u, v in points]
        self.elements.append(svg_polyline(canvas, colour, width, dash, cap))

    def polygon(self, points, fill, stroke="none", width=0.0):
        canvas = " ".join(f"{number(x)},{number(y)}" for x, y in
                          (self.frame.point(u, v) for u, v in points))
        extra = f' stroke="{stroke}" stroke-width="{number(width)}"' if stroke != "none" else ""
        self.elements.append(f'<polygon points="{canvas}" fill="{fill}"{extra}/>')

    def write(self, u, v, text, size, fill=INK, weight="normal", vertical=False, keep_clear=True,
              italic=False):
        """Centred lettering at a point of the part; it stays upright on the canvas."""
        x, y = self.frame.point(u, v)
        self.write_at(x, y, text, size, fill, weight, vertical, keep_clear, italic)

    def write_at(self, x, y, text, size, fill=INK, weight="normal", vertical=False,
                 keep_clear=True, italic=False, halo=False):
        self.elements.append(svg_text(x, y, text, size, fill, weight, "middle", vertical, italic,
                                      halo))
        if halo:
            self.captions.append(text_box(x, y, text, size, weight == "bold", "middle", vertical))
        box = text_box(x, y, text, size, weight == "bold", "middle", vertical, 0.0)
        self.lettering.append((box, text))
        if keep_clear:
            self.letters.append(grow(box, 1.0))

    def pad(self, name, u, v, side, pin_from=None, colour=GOLD, label=None, label_at=None,
            label_fill=SILK, label_size=PAD_TEXT, pitch=2 * GRID, vertical=None):
        """A pad whose wires end at (u, v), a grid point just outside the part.

        pin_from, a point on the part's edge, draws the pin out to that point. The
        pad's name, printed at label_at, turns to read upwards when the pads run
        along a horizontal edge too close together for it to lie flat."""
        x, y = self.frame.point(u, v)
        if pin_from is not None:
            self.line([pin_from, (u, v)], colour, 5, cap="butt")
        canvas_side = self.frame.side(side)
        pad = Pad(self.ref, name, int(round(x)), int(round(y)), canvas_side)
        self.pads[name] = pad
        if label is not None and label_at is not None:
            if vertical is None:
                vertical = canvas_side in "NS" and text_width(label, label_size) > pitch - 3
            self.write(label_at[0], label_at[1], label, label_size, label_fill, keep_clear=False,
                       vertical=vertical)
        return pad

    def all_pads(self):
        return list(self.pads.values()) + self.extra_pads


def spread(count, centre, pitch):
    """count grid positions, pitch apart, centred on centre (all on the grid)."""
    first = centre - (count - 1) * pitch / 2.0
    return [snap(first + index * pitch) for index in range(count)]


def edge_pads(part, index):
    if index < len(part.edges):
        return part.edges[index]
    return []


def build_diode(part, frame_at):
    """A diode in a lead: a dark body with a light band at the cathode, K."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 8 * g, 2 * g, frame_at[2])
    sketch = Sketch(part.ref, "diode", frame)
    sketch.line([(0, g), (8 * g, g)], "#9a9a9a", 2)
    sketch.bodies.append(frame.rect(0.6 * g, 0.35 * g, 7.4 * g, 1.65 * g))
    sketch.box(1.6 * g, 0.35 * g, 6.4 * g, 1.65 * g, "#2b2b2b", "#000000", 1, 2)
    # The band marks the cathode, as it is printed on the part: the second pad, K, at the east
    # end, or at the west end for a part that lists K first.
    names = part.pad_names()
    band = 1.8 * g if names[0].upper() == "K" else 5.7 * g
    sketch.box(band, 0.35 * g, band + 0.5 * g, 1.65 * g, "#d9d9d9")
    sketch.pad(names[0], 0, g, "W")
    sketch.pad(names[1], 8 * g, g, "E")
    sketch.caption("N", [(f"{part.ref} {part.words}".strip(), 10, INK, "normal")], gap=2)
    return sketch


def build_capacitor(part, frame_at):
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 9 * g, 4 * g, frame_at[2])
    sketch = Sketch(part.ref, "capacitor", frame)
    positive, negative = part.pad_names()[:2]
    sketch.line([(0, g), (2.4 * g, g)], "#9a9a9a", 2)
    sketch.line([(0, 3 * g), (2.4 * g, 3 * g)], "#9a9a9a", 2)
    sketch.box(2.2 * g, 0.2 * g, 9 * g, 3.8 * g, "#24477e", "#13294d", 1, 6, body=True)
    # The stripe on the negative side, as on the can.
    sketch.box(2.6 * g, 2.6 * g, 8.6 * g, 3.5 * g, "#c9d3e3", radius=2)
    sketch.bodies.append(frame.rect(0.6 * g, 0.2 * g, 2.4 * g, 3.8 * g))
    sketch.pad(positive, 0, g, "W")
    sketch.pad(negative, 0, 3 * g, "W")
    sketch.caption("S", [(part.ref, 10, INK, "bold"), (part.words, 9, MUTED, "normal")], gap=4,
                   on_canvas=True)
    return sketch


def build_load_cell(part, frame_at):
    """A bar load cell, its cable leaving one end and fanning out to its four leads."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 19 * g, 8 * g, frame_at[2])
    sketch = Sketch(part.ref, "load_cell", frame)
    sketch.box(0, 2.5 * g, 13 * g, 5.5 * g, "#cfd4d9", "#8d959d", 1.2, 3, body=True)
    for u in (1.1 * g, 2.4 * g, 10.6 * g, 11.9 * g):
        sketch.disc(u, 4 * g, 3.5, "#6c737a")
    sketch.box(3.6 * g, 2.85 * g, 9.4 * g, 5.15 * g, "#ffffff", "#b5bcc3", 0.8, 2)
    sketch.write(6.5 * g, 4 * g, part.words, 7.5, MUTED, keep_clear=False)
    sketch.box(13 * g, 3.5 * g, 14.6 * g, 4.5 * g, "#4a4f55", radius=2)
    sketch.bodies.append(frame.rect(13 * g, 0.4 * g, 17.6 * g, 7.6 * g))
    names = part.pad_names()
    for name, v in zip(names, spread(len(names), 4 * g, 2 * g)):
        colour = WIRE_COLOURS[part.leads.get(name, "grey")][0]
        route = [(14.6 * g, 4 * g), (16.2 * g, v), (19 * g, v)]
        if colour == "#ffffff":
            sketch.line(route, "#6f6f6f", 3.4)
        sketch.line(route, colour, 2.2)
        sketch.pad(name, 19 * g, v, "E")
    sketch.caption("N", [(part.ref, 10.5, INK, "bold")], gap=-1.2 * g)
    return sketch


def build_hx711(part, frame_at):
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 17 * g, 14 * g, frame_at[2])
    sketch = Sketch(part.ref, "hx711", frame)
    sketch.box(1 * g, 0, 16 * g, 14 * g, "#1d6b35", "#0f4220", 1.2, 5, body=True)
    sketch.box(6 * g, 4.6 * g, 11 * g, 9.4 * g, "#141414", radius=1.5)
    sketch.write(8.5 * g, 7 * g, "HX711", 8.5, "#e6e6e6", keep_clear=False)
    cell_end, logic_end = edge_pads(part, 0), edge_pads(part, 1)
    for name, v in zip(cell_end, spread(len(cell_end), 7 * g, 2 * g)):
        sketch.pad(name, 0, v, "W", pin_from=(1.2 * g, v), label=name, label_at=(2.6 * g, v))
    for name, v in zip(logic_end, spread(len(logic_end), 7 * g, 2 * g)):
        sketch.pad(name, 17 * g, v, "E", pin_from=(15.8 * g, v), label=name, label_at=(14.1 * g, v))
    sketch.write(8.5 * g, 1.6 * g, part.ref, 12, "#ffffff", "bold", keep_clear=False)
    sketch.write(8.5 * g, 12.2 * g, part.words, 8.5, "#d7ead9", keep_clear=False)
    return sketch


def build_microphone(part, frame_at):
    """The round microphone board seen from its pins' side: three pads along its top edge
    and three along its bottom edge, the sound port at its middle."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 12 * g, 14 * g, frame_at[2])
    sketch = Sketch(part.ref, "microphone", frame)
    centre_u, centre_v, radius = 6 * g, 7 * g, 4.7 * g
    sketch.disc(centre_u, centre_v, radius, "#2c3e8f", "#17225a", 1.4, body=True)
    # The sound port, underneath the board: a ring at the middle.
    sketch.disc(centre_u, centre_v, 0.9 * g, "#9aa4c8", "#17225a", 1)
    sketch.disc(centre_u, centre_v, 0.3 * g, "#17225a")
    top, bottom = edge_pads(part, 0), edge_pads(part, 1)
    columns = (3 * g, 6 * g, 9 * g)
    for name, u in zip(top, columns):
        edge = centre_v - math.sqrt(max(radius ** 2 - (u - centre_u) ** 2, 0))
        sketch.pad(name, u, g, "N", pin_from=(u, edge + 2), label=name,
                   label_at=(u, edge + 1.05 * g), label_size=8)
    for name, u in zip(bottom, columns):
        edge = centre_v + math.sqrt(max(radius ** 2 - (u - centre_u) ** 2, 0))
        sketch.pad(name, u, 13 * g, "S", pin_from=(u, edge - 2), label=name,
                   label_at=(u, edge - 1.05 * g), label_size=8)
    # The pins' legs, between each row of pads and the board, are closed to wires: a wire
    # there would seem to touch the legs it passes, so each reaches its pad from outside.
    sketch.bodies.append(frame.rect(2.6 * g, 1.6 * g, 9.4 * g, 3.4 * g))
    sketch.bodies.append(frame.rect(2.6 * g, 10.6 * g, 9.4 * g, 12.4 * g))
    # Above it, whatever its turn, its name, with two lanes and a half of room under the
    # lettering for the wires leaving the top pads.
    sketch.caption("N", [(part.ref, 10.5, INK, "bold")], gap=2.6 * g, on_canvas=True)
    return sketch


def build_ina226(part, frame_at):
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 16 * g, 16 * g, frame_at[2])
    sketch = Sketch(part.ref, "ina226", frame)
    sketch.box(1 * g, 0, 15 * g, 16 * g, "#4a3d8f", "#2a2160", 1.2, 5, body=True)
    header, shunt = edge_pads(part, 0), edge_pads(part, 1)
    for name, v in zip(header, spread(len(header), 8 * g, 2 * g)):
        sketch.pad(name, 0, v, "W", pin_from=(1.2 * g, v), label=name, label_at=(3.1 * g, v))
    places = spread(len(shunt), 8 * g, 8 * g)
    for name, v in zip(shunt, places):
        sketch.box(13.4 * g, v - 1.2 * g, 15 * g, v + 1.2 * g, GOLD, GOLD_DARK, 1)
        sketch.pad(name, 16 * g, v, "E", pin_from=(14.8 * g, v), label=name,
                   label_at=(11.8 * g, v))
    if len(places) == 2:
        # The shunt between the two terminals, with its marking.
        sketch.line([(12.6 * g, places[0] + 1.2 * g), (12.6 * g, places[1] - 1.2 * g)], GOLD, 3)
        sketch.box(11.4 * g, 6.0 * g, 13.8 * g, 10.0 * g, "#151515", radius=1)
        sketch.write(12.6 * g, 8 * g, part.words, 6.5, "#e6e6e6", vertical=True, keep_clear=False)
    sketch.box(6.0 * g, 9.6 * g, 8.6 * g, 12.2 * g, "#151515", radius=1)
    cx, cy = frame.point(7.4 * g, 5.6 * g)
    sketch.write_at(cx, cy - 7, part.ref, 11, "#ffffff", "bold", keep_clear=False)
    return sketch


def build_sdp810(part, frame_at):
    """Sensirion's SDP810 seen from its side, as its datasheet draws it: the black housing,
    its four pins along one edge between the two clips that would hold it in a board, and
    its two barbs along the other edge. The pins are the pads; a barb takes air, not a
    wire, so it is drawn and marked but has no pad.

    The pins count from the one with a "1" beside it, SCL. The barbs are named by the
    pins, never as left and right, which swap with the side the part is seen from: P+,
    at the end away from the "1", is the mouth itself, open in the propeller's wake, and
    P-, at the "1", takes the tube out of the cage to still air (found by blowing into
    one). The edge lists the pins in their order along the housing, from either end."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 16 * g, 12 * g, frame_at[2])
    sketch = Sketch(part.ref, "sdp810", frame)
    names = edge_pads(part, 0)
    # Three lanes from pin to pin: room between two pins for a wire from each, as the lamp
    # across two of them has.
    pitch = 3 * g
    places = spread(len(names), 8.5 * g, pitch)
    # The clips at the ends of the pin face, then the housing over their feet.
    for u in (0.9 * g, 14.3 * g):
        sketch.box(u, 0.6 * g, u + 0.8 * g, 1.8 * g, "#2a2d31", "#000000", 0.8, 1, body=True)
    sketch.box(0.3 * g, 1.6 * g, 15.7 * g, 7.0 * g, "#1f2225", "#000000", 1.2, 3, body=True)
    for u in (1.6 * g, 14.4 * g):
        sketch.disc(u, 5.0 * g, 0.55 * g, "#5b6168", "#000000", 0.8)    # the screw bosses' ends
    # One orientation for the whole row of pin names: upright if any of them needs it.
    upright = frame.side("N") in "NS" and any(text_width(name, 7) > pitch - 3 for name in names)
    for name, u in zip(names, places):
        sketch.pad(name, u, 0, "N", pin_from=(u, 1.6 * g), label=name, label_at=(u, 2.7 * g),
                   label_size=7, vertical=upright)
    # The pins' legs, between the housing and the pads, are closed to wires, as on the
    # microphone: a wire along them would seem to touch each pin it passes.
    sketch.bodies.append(frame.rect(places[0] - 0.6 * g, 0.4 * g, places[-1] + 0.6 * g, 1.6 * g))
    # The "1" on the housing, beside SCL on the side away from the other pins; the barb at
    # that end is P-, the one at the far end P+.
    scl = places[names.index("SCL")]
    mark_at_far_end = scl > 8 * g
    sketch.write(scl + (1.1 * g if mark_at_far_end else -1.1 * g), 2.7 * g, "1", 7, "#ffffff",
                 "bold", keep_clear=False)
    near, far = 3.2 * g, 12.8 * g
    barbs = ((near, "P+ the mouth", "bold"), (far, "P- tube to still air", "normal"))
    if not mark_at_far_end:
        barbs = ((far, "P+ the mouth", "bold"), (near, "P- tube to still air", "normal"))
    for u, words, weight in barbs:
        # The flange, the neck and the barb, a cone widest at its ridge by the neck, which a
        # tube is pushed over; closed to wires together.
        sketch.box(u - 1.3 * g, 7.0 * g, u + 1.3 * g, 7.5 * g, "#1f2225", "#000000", 1.0, 1)
        sketch.polygon([(u - 0.65 * g, 7.5 * g), (u - 0.65 * g, 8.1 * g), (u - 0.95 * g, 8.1 * g),
                        (u - 0.6 * g, 10.4 * g), (u + 0.6 * g, 10.4 * g), (u + 0.95 * g, 8.1 * g),
                        (u + 0.65 * g, 8.1 * g), (u + 0.65 * g, 7.5 * g)],
                       "#1f2225", "#000000", 1.0)
        sketch.bodies.append(frame.rect(u - 1.3 * g, 7.0 * g, u + 1.3 * g, 10.4 * g))
        # The barb's name just beyond its end, in line with it whatever the turn: below or
        # above it when it points down or up, beside it when it points sideways.
        x, y = frame.point(u, 10.4 * g)
        dx, dy = frame.vector(0, 1)
        if dx:
            x += math.copysign(3 + text_width(words, 9, weight == "bold") / 2, dx)
        else:
            y += math.copysign(3 + 9 * 0.6, dy)
        sketch.write_at(x, y, words, 9, INK, weight)
    # The name over the range, stacked on the canvas whatever the turn: on the housing when
    # it lies across the drawing, above it when it stands upright, too narrow for the name.
    if frame.turn in (90, 270):
        sketch.caption("N", [(part.ref, 10, INK, "bold"), (part.words, 8, MUTED, "normal")],
                       gap=4, on_canvas=True)
    else:
        cx, cy = frame.point(8 * g, 5.2 * g)
        sketch.write_at(cx, cy - 6, part.ref, 10.5, "#ffffff", "bold", keep_clear=False)
        sketch.write_at(cx, cy + 7, part.words, 7.5, "#cfcfcf", keep_clear=False)
    return sketch


def build_esc(part, frame_at):
    """The ESC seen from above: the supply's pads at one end, the motor's three at the other,
    two lanes apart as the motor's plug's pins are, so the phases run straight to it, and the
    signal pads along one long edge."""
    g = GRID
    length = 24 * g
    frame = Frame(frame_at[0], frame_at[1], length, 12 * g, frame_at[2])
    sketch = Sketch(part.ref, "esc", frame)
    sketch.box(1 * g, 1 * g, length - g, 11 * g, "#1f1f1f", "#000000", 1.2, 4, body=True)
    supply, signal, motor = edge_pads(part, 0), edge_pads(part, 1), edge_pads(part, 2)
    for name, v in zip(supply, spread(len(supply), 6 * g, 6 * g)):
        sketch.box(length - 4.4 * g, v - 1.4 * g, length - g, v + 1.4 * g, GOLD, GOLD_DARK, 1, 2)
        sketch.pad(name, length, v, "E", label=name, label_at=(length - 6.8 * g, v),
                   label_size=8)
    # The signal pads towards the supply end, so the signal leaves beside its ground.
    # One orientation for the whole row of names: upright if any of them needs it.
    side = frame.side("N")
    upright = side in "NS" and any(text_width(name, 7.5) > 2 * g - 3 for name in signal)
    for name, u in zip(signal, spread(len(signal), 13 * g, 2 * g)):
        sketch.pad(name, u, 0, "N", pin_from=(u, 1.6 * g), label=name, label_at=(u, 2.8 * g),
                   label_size=7.5, vertical=upright)
    for name, v in zip(motor, spread(len(motor), 6 * g, 2 * g)):
        sketch.box(1 * g, v - 0.8 * g, 4 * g, v + 0.8 * g, GOLD, GOLD_DARK, 1, 2)
        sketch.pad(name, 0, v, "W", label=name, label_at=(5.4 * g, v), label_size=8)
    sketch.box(7 * g, 3.4 * g, 10 * g, 6.4 * g, "#3a3a3a", radius=1)
    for u in (7 * g, 9.5 * g):
        sketch.box(u, 7.4 * g, u + 1.6 * g, 8.8 * g, "#333333")
    cx, cy = frame.point(13 * g, 6.6 * g)
    sketch.write_at(cx, cy - 7, part.ref, 11, "#ffffff", "bold", keep_clear=False)
    sketch.write_at(cx, cy + 8, part.words, 8.5, "#cfcfcf", keep_clear=False)
    return sketch


def build_motor(part, frame_at):
    """The outrunner seen from above, as it stands with its axis vertical: the bell with
    the shaft's end at its middle, and the leads leaving from under it."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 15 * g, 12 * g, frame_at[2])
    sketch = Sketch(part.ref, "motor", frame)
    centre_u, centre_v, radius = 6 * g, 6 * g, 5.4 * g
    names = part.pad_names()
    rows = spread(len(names), centre_v, 2 * g)
    # The leads first, so that the bell covers where they come out from under it.
    for name, v in zip(names, rows):
        sketch.line([(centre_u + radius - g, centre_v), (13.4 * g, v), (15 * g, v)], "#3a3a3a", 2)
        sketch.pad(name, 15 * g, v, "E")
        sketch.write(14.3 * g, v - 0.6 * g, name, 7, MUTED, keep_clear=False)
    sketch.bodies.append(frame.rect(centre_u + radius, rows[0] - 0.6 * g, 14.5 * g,
                                    rows[-1] + 0.6 * g))
    sketch.disc(centre_u, centre_v, radius, "#3d4247", "#1d2023", 1.2, body=True)
    sketch.disc(centre_u, centre_v, 0.75 * radius, "#484e54", "#2a2e33", 1.0)
    sketch.disc(centre_u, centre_v, 0.5 * g, "#b9bfc6", "#1d2023", 0.8)       # the shaft's end
    # The name over the speed constant, either side of the shaft, stacked on the canvas
    # whatever the turn.
    cx, cy = frame.point(centre_u, centre_v)
    sketch.write_at(cx, cy - 1.9 * g, part.ref, 10.5, "#ffffff", "bold", keep_clear=False)
    sketch.write_at(cx, cy + 1.9 * g, part.words, 8, "#d0d4d8", keep_clear=False)
    return sketch


def build_pd_trigger(part, frame_at):
    """A USB-C PD trigger board: the receptacle at one end, the output pads at the other.

    The first edge is the input, the second the output."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 18 * g, 8 * g, frame_at[2])
    sketch = Sketch(part.ref, "pd_trigger", frame)
    sketch.box(1 * g, 1 * g, 17 * g, 7 * g, "#1d4f91", "#0e2a52", 1.2, 3, body=True)
    inputs, outputs = edge_pads(part, 0), edge_pads(part, 1)
    # The receptacle overhangs the board's end, as on the modules; the pad is the cable's end,
    # just clear of the receptacle's mouth.
    for name, v in zip(inputs, spread(len(inputs), 4 * g, 4 * g)):
        sketch.box(0.6 * g, v - 1.5 * g, 4.4 * g, v + 1.5 * g, "#b9bfc6", "#6c737a", 1, 3, body=True)
        sketch.box(1.0 * g, v - 0.6 * g, 3.2 * g, v + 0.6 * g, "#5b6168", radius=2)
        sketch.pad(name, 0, v, "W", label=name, label_at=(5.4 * g, v), label_size=8, pitch=4 * g)
    # The sink controller, the one chip on the board.
    sketch.box(6.8 * g, 1.8 * g, 8.6 * g, 3.2 * g, "#151515", radius=1)
    for name, v in zip(outputs, spread(len(outputs), 4 * g, 4 * g)):
        sketch.box(15 * g, v - 0.8 * g, 16.6 * g, v + 0.8 * g, GOLD, GOLD_DARK, 1, 1)
        sketch.pad(name, 18 * g, v, "E", pin_from=(16.4 * g, v), label=name,
                   label_at=(13.4 * g, v), label_size=7, pitch=4 * g)
    # The name over the kind: on the board when it lies flat, beside it when it stands
    # upright, too narrow for the name.
    if frame.turn in (90, 270):
        sketch.caption("E", [(part.ref, 10, INK, "bold"), (part.words, 8, MUTED, "normal")],
                       gap=6, on_canvas=True)
    else:
        cx, cy = frame.point(10 * g, 5.1 * g)
        sketch.write_at(cx, cy - 7, part.ref, 10, "#ffffff", "bold", keep_clear=False)
        sketch.write_at(cx, cy + 7, part.words, 7.5, "#cfdcf0", keep_clear=False)
    return sketch


def build_step_down(part, frame_at):
    """A step-down converter module of the Mini360 kind: the input pads at one end, the
    output pads at the other, the inductor and the trimmer that sets the voltage between.

    The first edge is the input, the second the output."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 16 * g, 8 * g, frame_at[2])
    sketch = Sketch(part.ref, "step_down", frame)
    sketch.box(1 * g, 0.5 * g, 15 * g, 7.5 * g, "#2a7a3b", "#14451f", 1.2, 3, body=True)
    inputs, outputs = edge_pads(part, 0), edge_pads(part, 1)
    for name, v in zip(inputs, spread(len(inputs), 4 * g, 4 * g)):
        sketch.box(1.0 * g, v - 0.8 * g, 2.6 * g, v + 0.8 * g, GOLD, GOLD_DARK, 1, 1)
        sketch.pad(name, 0, v, "W", pin_from=(1.2 * g, v), label=name, label_at=(4.0 * g, v),
                   label_size=7.5, pitch=4 * g)
    for name, v in zip(outputs, spread(len(outputs), 4 * g, 4 * g)):
        sketch.box(13.4 * g, v - 0.8 * g, 15.0 * g, v + 0.8 * g, GOLD, GOLD_DARK, 1, 1)
        sketch.pad(name, 16 * g, v, "E", pin_from=(14.8 * g, v), label=name,
                   label_at=(11.9 * g, v), label_size=7.5, pitch=4 * g)
    # The inductor, the largest part on the module, and the trimmer, a small square with a
    # cross-slotted screw.
    sketch.box(5.2 * g, 1.1 * g, 8.2 * g, 4.1 * g, "#2b2b2b", "#000000", 1, 2)
    sketch.box(8.8 * g, 1.3 * g, 10.2 * g, 2.7 * g, "#2f6fd0", "#16407e", 0.8, 1)
    sketch.line([(9.1 * g, 2.0 * g), (9.9 * g, 2.0 * g)], "#ffffff", 1.2)
    sketch.line([(9.5 * g, 1.6 * g), (9.5 * g, 2.4 * g)], "#ffffff", 1.2)
    cx, cy = frame.point(7.8 * g, 5.95 * g)
    sketch.write_at(cx, cy - 6.5, part.ref, 10, "#ffffff", "bold", keep_clear=False)
    sketch.write_at(cx, cy + 6.5, part.words, 7.5, "#d7ead9", keep_clear=False)
    return sketch


def build_voltmeter(part, frame_at):
    """A small panel voltmeter of the 2-wire kind, powered from what it measures: a red
    display in a black bezel, its two leads leaving one end, each in its own colour."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 18 * g, 7 * g, frame_at[2])
    sketch = Sketch(part.ref, "voltmeter", frame)
    sketch.box(0, 0.5 * g, 12 * g, 6.5 * g, "#1b1b1b", "#000000", 1.2, 3, body=True)
    sketch.box(0.9 * g, 1.3 * g, 11.1 * g, 4.6 * g, "#3a0b0b", radius=1.5)
    cx, cy = frame.point(6 * g, 2.95 * g)
    sketch.write_at(cx, cy, "9.00", 17, "#ff4a3d", "bold", keep_clear=False)
    cx, cy = frame.point(6 * g, 5.55 * g)
    sketch.write_at(cx, cy, f"{part.ref} {part.words}", 7.5, "#d0d4d8", keep_clear=False)
    names = part.pad_names()
    rows = spread(len(names), 3.5 * g, 2 * g)
    for name, v in zip(names, rows):
        colour = WIRE_COLOURS[part.leads.get(name, "grey")][0]
        sketch.line([(12 * g, 3.5 * g + (v - 3.5 * g) * 0.3), (14.6 * g, v), (18 * g, v)],
                    colour, 2.2)
        sketch.pad(name, 18 * g, v, "E")
        sketch.write(16.6 * g, v - 0.75 * g, name, 8, MUTED, keep_clear=False)
    sketch.bodies.append(frame.rect(12 * g, rows[0] - 0.5 * g, 17.4 * g, rows[-1] + 0.5 * g))
    return sketch


def build_socket(part, frame_at):
    """A socket on the perfboard with the plug of a lead in it, drawn as one block, pin 1 at
    the top: the plug (grey, its pin-1 triangle moulded on) on the west, where the lead leaves
    for the cage, and the socket (black) on the east, where the board's wires arrive. Each pin
    has an end on either face: a wire that runs through the pin arrives on one face and leaves
    by the other, and a wire that only ends at a pin takes the face towards its other end. The
    pins are the part's pitch apart, two lanes, or three where three wires meet at a pin's end,
    one from each side open to it."""
    g = GRID
    names = part.pad_names()
    pitch = part.pitch * g
    height = (len(names) + 1) * pitch
    frame = Frame(frame_at[0], frame_at[1], 7 * g, height, frame_at[2])
    sketch = Sketch(part.ref, "socket", frame)
    sketch.box(1 * g, 0, 2.4 * g, height, "#8a9097", "#30353a", 1.2, 2, body=True)
    sketch.box(2.4 * g, 0, 5.8 * g, height, "#1d1d1f", "#000000", 1.2, 2, body=True)
    sketch.polygon([(1.2 * g, 0.35 * g), (2.2 * g, 0.35 * g), (1.7 * g, 1.15 * g)], "#ffffff")
    for index, name in enumerate(names):
        v = (index + 1) * pitch
        sketch.line([(0, v), (1.4 * g, v)], GOLD, 3, cap="butt")
        sketch.line([(5.4 * g, v), (7 * g, v)], GOLD, 3, cap="butt")
        board = sketch.pad(name, 7 * g, v, "E")
        x, y = frame.point(0, v)
        lead = Pad(part.ref, name, int(round(x)), int(round(y)), frame.side("W"))
        sketch.extra_pads.append(lead)
        sketch.faces[name] = (lead, board)
        sketch.write(4.0 * g, v, name, 7.5, SILK, keep_clear=False)
    sketch.caption("N", [(part.ref, 10, INK, "bold")], gap=4, on_canvas=True)
    return sketch


def build_servo_connector(part, frame_at):
    """A servo extension lead's connector pair, of the JR or Futaba kind, joined and seen from
    above, pin 1 at the top: two dark housings, the male's, its pins, on the west, where the
    motor's leads come from the cage, and the female's, its shrouded sockets, on the east,
    towards the ESC; the latch, a light arm along the top from the male housing over the joint,
    its hook down over the female's edge. A pin runs straight through for each phase, with an
    end on either face, as a socket's do (build_socket). The two lanes beyond its east face,
    between its pins and past the end ones, are closed to wires: the short leads to the part
    beside it run there, and nothing passes between to cross them."""
    g = GRID
    names = part.pad_names()
    pitch = 2 * g
    height = (len(names) + 1) * pitch
    frame = Frame(frame_at[0], frame_at[1], 7 * g, height, frame_at[2])
    sketch = Sketch(part.ref, "servo_connector", frame)
    # The two housings, the male's a shade lighter, joined in the middle.
    sketch.box(1 * g, 0.4 * g, 3.6 * g, height - 0.4 * g, "#3b4046", "#111315", 1.2, 2, body=True)
    sketch.box(3.6 * g, 0.4 * g, 6 * g, height - 0.4 * g, "#1d1f22", "#000000", 1.2, 2, body=True)
    # The latch: the arm over the joint, then its hook.
    sketch.box(2.2 * g, 0, 5.1 * g, 0.6 * g, "#aab1b8", "#4a4f55", 0.8, 1)
    sketch.box(4.6 * g, 0, 5.1 * g, 1.0 * g, "#aab1b8", "#4a4f55", 0.8, 0.5)
    # The east face's two lanes, closed between the pins and past the end ones; each closed
    # strip covers one lane, the pins' own lanes staying open.
    for index in range(len(names) + 1):
        v = (index + 0.5) * pitch
        sketch.bodies.append(frame.rect(7 * g, v - 0.15 * pitch, 8.5 * g, v + 0.15 * pitch))
    for index, name in enumerate(names):
        v = (index + 1) * pitch
        sketch.line([(0, v), (1.4 * g, v)], GOLD, 3, cap="butt")
        sketch.line([(5.6 * g, v), (7 * g, v)], GOLD, 3, cap="butt")
        board = sketch.pad(name, 7 * g, v, "E")
        x, y = frame.point(0, v)
        lead = Pad(part.ref, name, int(round(x)), int(round(y)), frame.side("W"))
        sketch.extra_pads.append(lead)
        sketch.faces[name] = (lead, board)
        sketch.write(2.4 * g, v, name, 7.5, SILK, "bold", keep_clear=False)
    sketch.caption("N", [(part.ref, 10, INK, "bold"), (part.words, 8, MUTED, "normal")], gap=4,
                   on_canvas=True)
    return sketch


def chip_body(sketch, middle, fill, stroke):
    """A chip of size 1206 standing on a part's axis, its middle given: a body twice as long as
    it is wide, closed to wires, and its two tinned ends, which the wires are soldered to. The
    grey lines from the pads to those ends, drawn first, are the wires' own tinned ends."""
    g = GRID
    sketch.box(1.4 * g, middle - 1.2 * g, 2.6 * g, middle + 1.2 * g, fill, stroke, 0.8, 1,
               body=True)
    for v0, v1 in ((middle - 1.2 * g, middle - 0.85 * g), (middle + 0.85 * g, middle + 1.2 * g)):
        sketch.box(1.4 * g, v0, 2.6 * g, v1, "#c6c9cc", "#8e9296", 0.6)


def build_led(part, frame_at):
    """A lamp's LED, a chip of size 1206, standing between two pads as its resistor does
    (build_chip_resistor): its anode, the first pad, at the top and its cathode at the bottom;
    its white body with its lens in its colour and a dark bar across the cathode's end, for the
    polarity mark such a chip carries; and its name and colour along it."""
    g = GRID
    span = 9 * g
    frame = Frame(frame_at[0], frame_at[1], 3 * g, span, frame_at[2])
    sketch = Sketch(part.ref, "led", frame)
    anode, cathode = edge_pads(part, 0)[0], edge_pads(part, 1)[0]
    middle = span / 2
    sketch.line([(2 * g, 0), (2 * g, span)], "#9a9a9a", 1.6)
    chip_body(sketch, middle, "#f1eee4", "#a39e8f")
    # The lens over the die, then the mark at the cathode's end.
    sketch.box(1.6 * g, middle - 0.7 * g, 2.4 * g, middle + 0.35 * g, "#7ddc84", "#2f8a3a", 0.6, 2)
    sketch.box(1.6 * g, middle + 0.5 * g, 2.4 * g, middle + 0.75 * g, "#17521f")
    sketch.pad(anode, 2 * g, 0, "N")
    sketch.pad(cathode, 2 * g, span, "S")
    letter_along(sketch, part, span)
    return sketch


def build_imu(part, frame_at):
    """The vibration sensor's module, of the common purple kind, seen from above as it hangs
    under the motor's seat, parts down: its back, so its regulator, chip and power LED are out
    of sight underneath. Its pads in one row along a long edge, VCC's square one first in the
    part's list, the ribbon's cores soldered into them with no header pins; its two mounting
    holes at the far corners; and the chip's axes as they lie, X away from the pads, Y along
    them towards VCC and Z, out of the parts' side, down into the page, so that the drawing
    shows which way round it hangs.

    Seen from the back, the row of pads runs the other way from the module's printed face:
    held with its pads at the bottom, that face has VCC at the left end, the back at the
    right."""
    g = GRID
    names = edge_pads(part, 0)
    frame = Frame(frame_at[0], frame_at[1], 18 * g, 14 * g, frame_at[2])
    sketch = Sketch(part.ref, "imu", frame)
    sketch.box(0.5 * g, 0, 17.5 * g, 13 * g, "#6e2a85", "#3a0f4c", 1.2, 4, body=True)
    for u in (2.2 * g, 15.8 * g):
        sketch.disc(u, 1.8 * g, 0.95 * g, "#ffffff", "#b58cc6", 1.4)
    # The axes, an arrow each, X up, away from the pads, and Y to the right, towards VCC; and Z
    # into the page, a cross in a ring at their origin, as an arrow seen from behind is drawn.
    origin_u, origin_v, ring = 8.8 * g, 2.6 * g, 0.4 * g
    sketch.line([(origin_u, origin_v - ring), (origin_u, 0.9 * g)], "#ffffff", 1.2)
    sketch.polygon([(8.45 * g, 1.2 * g), (9.15 * g, 1.2 * g), (8.8 * g, 0.6 * g)], "#ffffff")
    sketch.line([(origin_u + ring, origin_v), (10.7 * g, origin_v)], "#ffffff", 1.2)
    sketch.polygon([(10.4 * g, 2.25 * g), (10.4 * g, 2.95 * g), (11.0 * g, 2.6 * g)], "#ffffff")
    sketch.disc(origin_u, origin_v, ring, "none", "#ffffff", 1.0)
    reach = ring * 0.7
    sketch.line([(origin_u - reach, origin_v - reach), (origin_u + reach, origin_v + reach)],
                "#ffffff", 1.0)
    sketch.line([(origin_u - reach, origin_v + reach), (origin_u + reach, origin_v - reach)],
                "#ffffff", 1.0)
    sketch.write(8.05 * g, 1.1 * g, "X", 7, "#ffffff", "bold", keep_clear=False)
    sketch.write(10.6 * g, 1.75 * g, "Y", 7, "#ffffff", "bold", keep_clear=False)
    sketch.write(7.9 * g, 3.5 * g, "Z", 7, "#ffffff", "bold", keep_clear=False)
    # The pads: plated holes near the edge, each with its core leaving over the edge, in the
    # order of the part's list from the right, as the back shows them.
    places = list(reversed(spread(len(names), 9 * g, 2 * g)))
    upright = frame.side("S") in "NS" and any(text_width(name, 7) > 2 * g - 3 for name in names)
    for index, (name, u) in enumerate(zip(names, places)):
        if index == 0:
            sketch.box(u - 0.55 * g, 11.65 * g, u + 0.55 * g, 12.75 * g, GOLD, GOLD_DARK, 1)
        else:
            sketch.disc(u, 12.2 * g, 0.55 * g, GOLD, GOLD_DARK, 1)
        sketch.pad(name, u, 14 * g, "S", pin_from=(u, 12.2 * g), label=name,
                   label_at=(u, 10.4 * g), label_size=7, vertical=upright)
    cx, cy = frame.point(8.6 * g, 6.4 * g)
    sketch.write_at(cx, cy - 6, part.ref, 9, "#ffffff", "bold", keep_clear=False)
    sketch.write_at(cx, cy + 6, part.words, 7, "#e3cdeb", keep_clear=False)
    return sketch


def build_air_module(part, frame_at):
    """An AHT20 and BMP280 module, seen from above: a small board with a mounting hole at one
    end and its four header pins in a row at the other, each printed with its name; between
    them the AHT20, a 3 mm square with its opening, and the BMP280, a 2 by 2.5 mm metal lid with
    its vent hole, each named under it. Makers print the pins' names and order them in their
    own ways: the page's table names them as such modules print them."""
    g = GRID
    names = edge_pads(part, 0)
    frame = Frame(frame_at[0], frame_at[1], 16 * g, 12 * g, frame_at[2])
    sketch = Sketch(part.ref, "air_module", frame)
    sketch.box(0, 0, 14.6 * g, 12 * g, "#1f4f8f", "#0d2a52", 1.2, 4, body=True)
    sketch.disc(2.0 * g, 2.0 * g, 1.1 * g, GOLD, GOLD_DARK, 1)
    sketch.disc(2.0 * g, 2.0 * g, 0.6 * g, "#ffffff")
    sketch.box(4.0 * g, 3.0 * g, 7.0 * g, 6.0 * g, "#2b2e33", "#000000", 0.8, 1)     # the AHT20
    sketch.disc(5.5 * g, 4.5 * g, 0.55 * g, "#c9cdd2")
    sketch.box(8.0 * g, 3.4 * g, 10.0 * g, 5.9 * g, "#c9cdd2", "#5b6168", 0.8, 1)    # the BMP280
    sketch.disc(8.5 * g, 3.9 * g, 0.22 * g, "#3a3d42")
    sketch.write(5.5 * g, 7.0 * g, "AHT20", 6, SILK, keep_clear=False)
    sketch.write(9.0 * g, 7.0 * g, "BMP280", 6, SILK, keep_clear=False)
    places = spread(len(names), 6 * g, 2 * g)
    for name, v in zip(names, places):
        sketch.disc(13.4 * g, v, 0.5 * g, GOLD, GOLD_DARK, 1)
        sketch.pad(name, 16 * g, v, "E", pin_from=(13.4 * g, v), label=name,
                   label_at=(11.6 * g, v), label_size=7)
    # The pins' legs beyond the board are closed to wires, as on the SHT45's breakout.
    sketch.bodies.append(frame.rect(14.6 * g, places[0] - 0.6 * g, 15.4 * g, places[-1] + 0.6 * g))
    cx, cy = frame.point(6.0 * g, 9.3 * g)
    sketch.write_at(cx, cy, part.ref, 9.5, "#ffffff", "bold", keep_clear=False)
    cx, cy = frame.point(6.0 * g, 10.6 * g)
    sketch.write_at(cx, cy, part.words, 6.5, "#c8d4e6", keep_clear=False)
    return sketch


def build_breakout(part, frame_at):
    """A small sensor breakout, the SHT45 here: a dark board with the sensor, a 1.5 mm square
    with its opening, at one end, and its pins in a row at the other."""
    g = GRID
    names = edge_pads(part, 0)
    frame = Frame(frame_at[0], frame_at[1], 11 * g, 10 * g, frame_at[2])
    sketch = Sketch(part.ref, "breakout", frame)
    sketch.box(0, 0.6 * g, 9.6 * g, 9.4 * g, "#20262c", "#000000", 1.2, 3, body=True)
    sketch.box(1.4 * g, 4.2 * g, 2.8 * g, 5.8 * g, "#c9cdd2", "#5b6168", 0.8, 1)
    sketch.disc(2.1 * g, 5.0 * g, 0.3 * g, "#3a3d42")
    places = spread(len(names), 5 * g, 2 * g)
    for name, v in zip(names, places):
        sketch.disc(8.4 * g, v, 0.5 * g, GOLD, GOLD_DARK, 1)
        sketch.pad(name, 11 * g, v, "E", pin_from=(8.4 * g, v), label=name,
                   label_at=(6.2 * g, v), label_size=7)
    # The pins' legs beyond the board are closed to wires, as on the microphone: a wire across
    # them would seem to touch each pin it passes.
    sketch.bodies.append(frame.rect(9.6 * g, places[0] - 0.6 * g, 10.4 * g, places[-1] + 0.6 * g))
    sketch.caption("N", [(part.ref, 10, INK, "bold"), (part.words, 8, MUTED, "normal")], gap=4,
                   on_canvas=True)
    return sketch


def build_display(part, frame_at):
    """The display: a 2.8-inch SPI module of the red ILI9341 kind, seen from its back, where
    its header, its SD socket and its prints are. Held with the header at the bottom, its
    pins run from SDO at the left to VCC, pin 1, at the right, as the back prints them; the
    SD socket's own pins, at the far end, are not used.

    The header's pins are holes a lane in from the board's edge, and every wire ends at its
    pin's hole: a jumper leaves over the edge, and a wire soldered at the header runs back over
    the board, between two pins' rows, to the small parts soldered there (header_wiring lays
    those out). The strip behind the header where they run is closed to every other wire, and
    the pins' names are printed in it, clear of them."""
    g = GRID
    names = edge_pads(part, 0)
    pitch = DISPLAY_PITCH
    width = (len(names) - 1) * pitch + 4 * g
    height = 36 * g
    frame = Frame(frame_at[0], frame_at[1], width, height, frame_at[2])
    sketch = Sketch(part.ref, "display", frame)
    header = height - g
    strip = header - DISPLAY_STRIP
    sketch.box(0, 0, width, height, "#c42b2b", "#7a1616", 1.2, 4)
    sketch.bodies.append(frame.rect(0, 0, width, strip))
    sketch.keepouts.append(frame.rect(0, strip, width, header - 0.5 * g))
    for u in (2.2 * g, width - 2.2 * g):
        for v in (2.2 * g, strip - 2.2 * g):
            sketch.disc(u, v, 1.1 * g, "#ffffff", "#e4b4b4", 1.4)
    # The SD socket, a metal shell, and its own four pins at the board's far end.
    sketch.box(width * 0.5, 4.0 * g, width - 3.6 * g, 15.0 * g, "#c3c8cd", "#7d848b", 1, 2)
    sketch.box(width * 0.5 + 1.0 * g, 5.0 * g, width - 4.6 * g, 14.0 * g, "#aeb4ba", radius=1.5)
    cx, cy = frame.point(width * 0.75 - 1.8 * g, 9.5 * g)
    sketch.write_at(cx, cy, "SD socket, not used", 7, "#3a3f45", keep_clear=False)
    for u in spread(4, width * 0.3, 2 * g):
        sketch.box(u - 0.45 * g, 0.75 * g, u + 0.45 * g, 1.65 * g, GOLD, GOLD_DARK, 0.8)
    # The header.
    for index, name in enumerate(names):
        u = width - 2 * g - index * pitch
        if index == 0:
            sketch.box(u - 0.6 * g, header - 0.6 * g, u + 0.6 * g, header + 0.6 * g, GOLD,
                       GOLD_DARK, 1)
        else:
            sketch.disc(u, header, 0.6 * g, GOLD, GOLD_DARK, 1)
        sketch.pad(name, u, header, "S")
        sketch.write(u, header - 2 * g, name, 7.5, SILK)
    cx, cy = frame.point(width * 0.42, strip * 0.72)
    sketch.write_at(cx, cy - 8, part.ref, 12, "#ffffff", "bold", keep_clear=False)
    sketch.write_at(cx, cy + 8, part.words + ", from its back", 8, "#f1d3d3", keep_clear=False)
    return sketch


# A resistor's colour bands, the digits 0 to 9: black, brown, red, orange, yellow, green, blue,
# violet, grey, white.
BAND_COLOURS = ("#1b1b1b", "#7b4a1e", "#d0312d", "#f07800", "#e8cf1c", "#2e9e44", "#1f66d1",
                "#8e44ad", "#8c8c8c", "#ffffff")


def resistor_digits(words):
    """The value a part's words give, '10 kΩ' or '2.2 kΩ', as its first two digits and the power
    of ten that follows them: 10 kΩ is 10 and 3, 1.5 kΩ 15 and 2."""
    value = re.search(r"([0-9.]+)\s*([kM]?)Ω", words)
    if not value:
        refuse(f"tools/wiring.py: no resistance in '{words}' to draw the value of")
    ohms = float(value.group(1)) * {"": 1, "k": 1e3, "M": 1e6}[value.group(2)]
    power = int(math.floor(math.log10(ohms))) - 1
    return int(round(ohms / 10 ** power)), power


def resistor_bands(words):
    """The first three colour bands of the value a part's words give: its first two digits, then
    the power of ten that follows them (10 kΩ: brown, black, orange)."""
    digits, power = resistor_digits(words)
    return BAND_COLOURS[digits // 10], BAND_COLOURS[digits % 10], BAND_COLOURS[power]


def resistor_code(words):
    """The three digits a chip resistor of the value a part's words give carries on its top: its
    first two digits, then the power of ten that follows them (1.5 kΩ: 152)."""
    digits, power = resistor_digits(words)
    return f"{digits}{power}"


def letter_along(sketch, part, span):
    """A small part's name along it, beside its body, with its words after the name where the
    two run less than a lane past either end: upright when the part stands, level when it
    lies."""
    text = f"{part.ref} {part.words}".strip()
    if text_width(text, 7) > span + 2 * GRID:
        text = part.ref
    sketch.write(0.7 * GRID, span / 2, text, 7, part.ink, vertical=sketch.frame.turn in (0, 180))


def build_resistor(part, frame_at):
    """A through-hole resistor between two pins, standing or lying: its leads to its first pad
    at the top, as it stands unturned, and its second at the bottom, its colour bands, the
    value's three and then gold, and its name, and its value where it fits, along it."""
    g = GRID
    span = 9 * g
    frame = Frame(frame_at[0], frame_at[1], 3 * g, span, frame_at[2])
    sketch = Sketch(part.ref, "resistor", frame)
    top, bottom = edge_pads(part, 0)[0], edge_pads(part, 1)[0]
    sketch.line([(2 * g, 0), (2 * g, span)], "#9a9a9a", 1.6)
    sketch.box(1.55 * g, 1.6 * g, 2.45 * g, span - 1.6 * g, "#d9c08f", "#8f7a4f", 0.8, 3, body=True)
    for v, colour in zip((2.6 * g, 3.4 * g, 4.2 * g, span - 2.6 * g),
                         resistor_bands(part.words) + (GOLD,)):
        sketch.box(1.55 * g, v - 0.25 * g, 2.45 * g, v + 0.25 * g, colour)
    sketch.pad(top, 2 * g, 0, "N")
    sketch.pad(bottom, 2 * g, span, "S")
    letter_along(sketch, part, span)
    return sketch


def build_chip_resistor(part, frame_at):
    """A lamp's resistor, a chip of size 1206, standing between two pads as the lamp's LED does
    (build_led): its first pad at the top, as it stands unturned, and its second at the bottom;
    its black body with its value's code printed on it, 152 for 1.5 kΩ, along it as the chip
    lies; and its name, and its value where it fits, along it."""
    g = GRID
    span = 9 * g
    frame = Frame(frame_at[0], frame_at[1], 3 * g, span, frame_at[2])
    sketch = Sketch(part.ref, "chip_resistor", frame)
    top, bottom = edge_pads(part, 0)[0], edge_pads(part, 1)[0]
    middle = span / 2
    sketch.line([(2 * g, 0), (2 * g, span)], "#9a9a9a", 1.6)
    chip_body(sketch, middle, "#1d1d1d", "#000000")
    sketch.write(2 * g, middle, resistor_code(part.words), 5.5, "#ffffff",
                 vertical=frame.turn in (0, 180), keep_clear=False)
    sketch.pad(top, 2 * g, 0, "N")
    sketch.pad(bottom, 2 * g, span, "S")
    letter_along(sketch, part, span)
    return sketch


def build_ceramic(part, frame_at):
    """A ceramic capacitor standing between two of a header's pins: a small dipped body on two
    leads, its value on it and its name along it."""
    g = GRID
    span = 4 * g
    frame = Frame(frame_at[0], frame_at[1], 3 * g, span, frame_at[2])
    sketch = Sketch(part.ref, "ceramic", frame)
    top, bottom = edge_pads(part, 0)[0], edge_pads(part, 1)[0]
    sketch.line([(2 * g, 0), (2 * g, span)], "#9a9a9a", 1.6)
    sketch.box(1.5 * g, 0.7 * g, 2.5 * g, span - 0.7 * g, "#2f6fd0", "#16407e", 0.8, 4, body=True)
    sketch.write(2 * g, span / 2, part.words, 5.5, "#ffffff", vertical=True, keep_clear=False)
    sketch.pad(top, 2 * g, 0, "N")
    sketch.pad(bottom, 2 * g, span, "S")
    sketch.write(0.7 * g, span / 2, part.ref, 7, part.ink, vertical=True)
    return sketch


def build_charger(part, frame_at):
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 14 * g, 9 * g, frame_at[2])
    sketch = Sketch(part.ref, "charger", frame)
    sketch.box(0, 1 * g, 14 * g, 9 * g, "#f4f5f6", "#8d959d", 1.2, 8, body=True)
    names = part.pad_names()
    for name, u in zip(names, spread(len(names), 7 * g, 2 * g)):
        sketch.pad(name, u, 0, "N", pin_from=(u, 1 * g), colour="#6f6f6f")
    cx, cy = frame.point(7 * g, 5 * g)
    sketch.write_at(cx, cy - 9, part.ref, 11, INK, "bold", keep_clear=False)
    sketch.write_at(cx, cy + 9, part.words, 8, MUTED, keep_clear=False)
    return sketch


def build_computer(part, frame_at):
    """A laptop seen from above, its USB port on its near edge, towards the board it serves."""
    g = GRID
    frame = Frame(frame_at[0], frame_at[1], 26 * g, 18 * g, frame_at[2])
    sketch = Sketch(part.ref, "computer", frame)
    sketch.box(0, 0, 26 * g, 17 * g, "#dfe3e7", "#8d959d", 1.2, 10, body=True)
    sketch.box(1 * g, 0.6 * g, 25 * g, 2.0 * g, "#30353a", radius=3)
    for row in range(4):
        for column in range(11):
            u = 6 * g + column * 1.6 * g
            v = 4.6 * g + row * 1.6 * g
            sketch.box(u, v, u + 1.3 * g, v + 1.3 * g, "#c5cbd1", radius=1.5)
    sketch.box(9.5 * g, 11.6 * g, 15.5 * g, 15.6 * g, "#cfd4d9", "#aab1b8", 0.8, 3)
    names = part.pad_names()
    for name, u in zip(names, spread(len(names), 5 * g, 4 * g)):
        sketch.box(u - 0.6 * g, 15.8 * g, u + 0.6 * g, 17 * g, "#6c737a", radius=1)
        sketch.pad(name, u, 18 * g, "S", label=name, label_at=(u + 2.4 * g, 15.2 * g),
                   label_fill=MUTED, label_size=8, vertical=False)
    sketch.write(20.5 * g, 13 * g, part.ref, 12, INK, "bold", keep_clear=False)
    sketch.write(20.5 * g, 14.8 * g, part.words, 8, MUTED, keep_clear=False)
    return sketch


# ---------------------------------------------------------------------------
# The P4: DFRobot's IO expansion board with the FireBeetle 2 ESP32-P4 seated on it
#
# Drawn from DFRobot's board drawing of the IO board (DFR1237, 2025-06-05):
# millimetres, x to the right and y down with the IO block on the right and
# the FireBeetle's end with its two USB-C sockets at the bottom, as the
# drawing is printed. The FireBeetle sits P4 side up (DFRobot's photos of the
# kit): its CDC socket opens at the bottom edge, its OTG socket at the left
# edge near the bottom. P4_IO_ROWS and the rest above give the pins in each
# block; this table gives where the blocks are.

P4_SCALE = 4 * GRID / 2.54          # px per mm: one header pitch is four lanes, three wires between pins
P4_SIZE = (45.0, 60.0)
P4_BLOCKS = {
    # first pin's centre, the step from row to row and from column to column, mm
    "io": ((29.92, 4.17), (0.0, 2.54), (2.65, 0.0)),
    "spi": ((43.20, 12.41), (0.0, 2.55), (0.0, 0.0)),
    "uart": ((43.15, 28.63), (0.0, 2.56), (0.0, 0.0)),
    "power": ((40.63, 42.33), (0.0, 2.52), (2.57, 0.0)),
    "i2c": ((30.18, 50.05), (0.0, 2.66), (2.52, 0.0)),
}
P4_FRAMES = {
    "io": (28.58, 2.88, 36.56, 46.24),
    "spi": (41.92, 11.12, 44.54, 23.94),
    "uart": (41.87, 27.34, 44.54, 37.64),
    "power": (39.34, 40.99, 44.54, 46.14),
    "i2c": (28.84, 48.71, 36.56, 59.37),
}
P4_SOCKETS = {
    # rect of the socket, mm, and the side of the board it opens to
    "USB_CDC": ((6.4, 53.2, 15.0, 61.0), "S"),
    "USB_OTG": ((-1.0, 41.5, 6.3, 50.5), "W"),
}


def build_p4(part, frame_at):
    scale = P4_SCALE

    def mm(value):
        return value * scale

    frame = Frame(frame_at[0], frame_at[1], mm(P4_SIZE[0]), mm(P4_SIZE[1]), frame_at[2])
    sketch = Sketch(part.ref, "p4", frame)
    board = sketch.box(0, 0, mm(45), mm(60), BOARD, "#0d0f11", 1.5, mm(1.6))
    sketch.surfaces.append(board)
    for hole_x, hole_y in ((41.45, 3.5), (41.45, 56.54)):    # the other two are under the FireBeetle
        sketch.disc(mm(hole_x), mm(hole_y), mm(3.1), "#b39028")
        sketch.disc(mm(hole_x), mm(hole_y), mm(1.6), "#ffffff")

    def frame_box(kind):
        x0, y0, x1, y1 = P4_FRAMES[kind]
        sketch.box(mm(x0), mm(y0), mm(x1), mm(y1), "none", SILK, 1.0, 1.5)

    def silk(x_mm, y_mm, text, size=9.0, vertical=False, weight="normal"):
        sketch.write(mm(x_mm), mm(y_mm), text, size, SILK, weight, vertical)

    def print_beside(x_mm, y_mm, text):
        """A port pin's print, on the strip's side of its pin, starting clear of the pin's ring
        so that a wire's end never covers a letter."""
        shift = (4.2 + 2.6 + text_width(text, 7.5) / 2) / scale
        silk(x_mm - shift, y_mm, text, 7.5)

    def port_frame(kind, first_print):
        """A port's frame, drawn round its pins and their prints. The board prints them just
        outside its frame, in the strip beside it where the jumpers run, so here they stay
        inside it and the frame grows to hold them, closed to wires as the frame is."""
        x0, y0, x1, y1 = P4_FRAMES[kind]
        box = frame.rect(mm(x0), mm(y0), mm(x1), mm(y1))
        for printed, _ in sketch.lettering[first_print:]:
            box = (min(box[0], printed[0] - 2), min(box[1], printed[1]),
                   max(box[2], printed[2] + 2), max(box[3], printed[3]))
        sketch.elements.append(svg_rect(box, "none", SILK, 1.0, 1.5 * scale / 4))
        sketch.keepouts.append(box)

    def grid_pins(kind, rows, columns):
        """Canvas anchors of a block's pins, on the grid: [row][column]."""
        first, row_step, column_step = P4_BLOCKS[kind]
        origin = frame.point(mm(first[0]), mm(first[1]))
        origin = (snap(origin[0]), snap(origin[1]))
        row_vector = frame.vector(mm(row_step[0]), mm(row_step[1]))
        row_vector = (snap(row_vector[0]), snap(row_vector[1]))
        column_vector = frame.vector(mm(column_step[0]), mm(column_step[1]))
        column_vector = (snap(column_vector[0]), snap(column_vector[1]))
        return [[(origin[0] + r * row_vector[0] + c * column_vector[0],
                  origin[1] + r * row_vector[1] + c * column_vector[1])
                 for c in range(columns)] for r in range(rows)]

    def add_pin(name, x, y, kind, row="", column=0):
        pad = Pad(part.ref, name, x, y, "")
        pad.block, pad.row, pad.column = kind, row, column
        sketch.extra_pads.append(pad)
        return pad

    def keep_out(kind):
        """A port's frame is closed to wires, so none threads between its pins."""
        x0, y0, x1, y1 = P4_FRAMES[kind]
        rect = frame.rect(mm(x0), mm(y0), mm(x1), mm(y1))
        sketch.keepouts.append(rect)
        return rect

    def corridor(pad, rect):
        """Reopen a lane three wide from a pin out of its port's frame, towards the board's
        edge: room for the two wires a pin may carry, and nothing between two pins."""
        dx, dy = frame.vector(GRID, 0)
        dx, dy = int(round(dx)), int(round(dy))
        sx, sy = abs(dy), abs(dx)                 # one lane to either side
        x, y = pad.x, pad.y
        for _ in range(12):
            for side in (-1, 0, 1):
                sketch.corridors.append((x + side * sx, y + side * sy))
            x, y = x + dx, y + dy
            if not (rect[0] - 4 <= x <= rect[2] + 4 and rect[1] - 4 <= y <= rect[3] + 4):
                for side in (-1, 0, 1):
                    sketch.corridors.append((x + side * sx, y + side * sy))
                break

    def lanes(kind, rows, columns, along):
        """Inside a block of pins, wires may run only one way, so none lies along a line of
        pins and every wire can be followed to its pin: in the IO block they run between
        its rows (along a row's three pins), in the I2C block between its columns."""
        first, row_step, column_step = P4_BLOCKS[kind]
        corners = [frame.point(mm(first[0] + c * column_step[0]), mm(first[1] + r * row_step[1]))
                   for r in (0, rows - 1) for c in (0, columns - 1)]
        x0 = min(x for x, _ in corners) - 12
        x1 = max(x for x, _ in corners) + 12
        y0 = min(y for _, y in corners) - 12
        y1 = max(y for _, y in corners) + 12
        step = column_step if along == "column" else row_step
        dx, dy = frame.vector(mm(step[0]), mm(step[1]))
        axis = "vertical" if abs(dy) > abs(dx) else "horizontal"
        sketch.one_way.append(((x0, y0, x1, y1), axis))

    # The IO block: a row for each GPIO, each with its IO, 3V3 and GND pins.
    names, column_names = P4_IO_ROWS, P4_IO_COLUMNS
    pins = grid_pins("io", len(names), len(column_names))
    lanes("io", len(names), len(column_names), "column")
    first, row_step, column_step = P4_BLOCKS["io"]
    # The board prints the column names at the row-4 end. They are drawn at the other end
    # instead, inside the block's frame stretched a little to hold them, so the wires from
    # row 4 run straight in.
    x0, y0, x1, y1 = P4_FRAMES["io"]
    far_end = first[1] + (len(names) - 1) * row_step[1] + 1.8
    sketch.box(mm(x0), mm(y0), mm(x1), mm(far_end + 1.15), "none", SILK, 1.0, 1.5)
    for c, column_name in enumerate(column_names):
        silk(first[0] + c * column_step[0], far_end, column_name, 7.5, weight="bold")
    for r, row_name in enumerate(names):
        digits = re.sub(r"^GPIO", "", row_name)
        silk(27.55, first[1] + r * row_step[1], digits, 8.5)
        for c, column_name in enumerate(column_names):
            pin_name = row_name if column_name == "IO" else column_name
            add_pin(pin_name, pins[r][c][0], pins[r][c][1], "io", digits, c)

    # The SPI and UART ports: a column of pins down the board's edge.
    for kind in ("spi", "uart"):
        names = P4_PORTS[kind]
        pins = grid_pins(kind, len(names), 1)
        closed = keep_out(kind)
        first, row_step, _ = P4_BLOCKS[kind]
        x0, y0, x1, y1 = P4_FRAMES[kind]
        if kind == "spi":
            # The port's name; the UART's is left off, it is not used and its place is a way out.
            silk((x0 + x1) / 2, y0 - 0.95, kind.upper(), 8, weight="bold")
        first_print = len(sketch.lettering)
        for r, name in enumerate(names):
            printed = P4_PRINTS.get(name, name)
            print_beside(first[0], first[1] + r * row_step[1], printed)
            pad = add_pin(name, pins[r][0][0], pins[r][0][1], kind, printed, 0)
            corridor(pad, closed)
        port_frame(kind, first_print)

    # The power port: two rows of two pins.
    names = P4_PORTS["power"]
    pins = grid_pins("power", (len(names) + 1) // 2, 2)
    closed = keep_out("power")
    first, row_step, column_step = P4_BLOCKS["power"]
    first_print = len(sketch.lettering)
    for index, name in enumerate(names):
        r, c = divmod(index, 2)
        printed = P4_PRINTS.get(name, name)
        print_beside(first[0] + c * column_step[0], first[1] + r * row_step[1], printed)
        # Rows are counted from 1, as a note names them: "power block, row 2".
        pad = add_pin(name, pins[r][c][0], pins[r][c][1], "power", str(r + 1), c)
        corridor(pad, closed)
    port_frame("power", first_print)

    # The I2C block: three columns of the same four pins.
    names = P4_I2C
    pins = grid_pins("i2c", len(names), P4_I2C_COLUMNS)
    frame_box("i2c")
    lanes("i2c", len(names), P4_I2C_COLUMNS, "row")
    first, row_step, column_step = P4_BLOCKS["i2c"]
    x0, y0, x1, y1 = P4_FRAMES["i2c"]
    silk(x0 - 2.75, (first[1] + (first[1] + (len(names) - 1) * row_step[1])) / 2, "I2C", 8,
         weight="bold")
    for r, name in enumerate(names):
        printed = P4_PRINTS.get(name, name)
        silk(x0 - 1.75, first[1] + r * row_step[1], printed, 7.5)
        for c in range(P4_I2C_COLUMNS):
            add_pin(name, pins[r][c][0], pins[r][c][1], "i2c", printed, c + 1)

    # The FireBeetle's USB-C sockets: a cable ends at the first grid point clear of the mouth.
    usb_labels = []
    for name in P4_USB:
        (x0, y0, x1, y1), opens = P4_SOCKETS[name]
        mouth = {"S": ((x0 + x1) / 2, y1), "W": (x0, (y0 + y1) / 2)}[opens]
        mx, my = frame.point(mm(mouth[0]), mm(mouth[1]))
        dx, dy = {"N": (0, -1), "E": (1, 0), "S": (0, 1), "W": (-1, 0)}[frame.side(opens)]
        x = snap(mx + dx * GRID * 0.6)
        y = snap(my + dy * GRID * 0.6)
        pad = add_pin(name, x, y, "usb", name, 0)
        pad.side = frame.side(opens)
        pad.mark = (mx + dx * 3, my + dy * 3)
        usb_labels.append((name, name.replace("_", " ") + (" (not used)" if name in P4_UNUSED else "")))

    # The FireBeetle, P4 side up, over the left part of the board.
    fire = sketch.box(0, 0, mm(25.4), mm(60), "#17191c", "#000000", 1.2, mm(1.2), body=True)
    for x_mm, count in ((1.27, 14), (24.13, 18)):
        for index in range(count):
            y_mm = 5.15 + index * 2.54
            sketch.box(mm(x_mm - 0.7), mm(y_mm - 0.7), mm(x_mm + 0.7), mm(y_mm + 0.7), "#8f7420")
    for x0, label in ((4.8, "CSI"), (12.4, "DSI")):
        sketch.box(mm(x0), mm(2.6), mm(x0 + 4.4), mm(20.0), "#e6dcc4", "#9c8f6e", 0.8, 1)
        sketch.box(mm(x0 + 1.6), mm(3.4), mm(x0 + 2.8), mm(19.2), "#3d382c")
        silk(x0 + 2.2, 21.4, label, 7)
    sketch.box(mm(6.0), mm(26.0), mm(16.0), mm(36.0), "#33373b", "#000000", 1, 1)
    silk(11.0, 31.0, "ESP32-P4", 8, weight="bold")
    for name, ((x0, y0, x1, y1), opens) in P4_SOCKETS.items():
        sketch.box(mm(x0), mm(y0), mm(x1), mm(y1), "#b9bfc6", "#6c737a", 1, 3, body=True)
        sketch.box(mm(x0 + 1.2), mm(y0 + 1.2), mm(x1 - 1.2), mm(y1 - 1.2), "#8a9097", radius=2)
    for x0 in (1.6, 20.8):
        sketch.box(mm(x0), mm(52.4), mm(x0 + 3), mm(55.2), "#9aa1a8", "#5b6168", 0.8, 1)
    silk(20.6, 24.0, part.words, 11, weight="bold")
    for name, text in usb_labels:
        if name == "USB_CDC":
            silk(10.7, 50.4, text, 8, weight="bold")
        else:
            silk(8.6, 46.0, text, 8, weight="bold")
    sketch.surfaces.append(fire)
    return sketch


BUILDERS = {
    "p4": build_p4, "hx711": build_hx711, "load_cell": build_load_cell,
    "microphone": build_microphone, "ina226": build_ina226, "sdp810": build_sdp810,
    "esc": build_esc, "capacitor": build_capacitor, "motor": build_motor,
    "pd_trigger": build_pd_trigger,
    "step_down": build_step_down, "charger": build_charger, "computer": build_computer,
    "diode": build_diode, "voltmeter": build_voltmeter, "socket": build_socket,
    "servo_connector": build_servo_connector, "led": build_led,
    "imu": build_imu, "air_module": build_air_module, "breakout": build_breakout,
    "display": build_display, "resistor": build_resistor, "chip_resistor": build_chip_resistor,
    "ceramic": build_ceramic,
}


# ---------------------------------------------------------------------------
# Where the parts sit
#
# The bench seen from above, not to scale, the cables leaving the cage on its
# side facing the electronics, to the right. From left to right: the cage with
# the motor at its middle, the vibration sensor that hangs under its seat drawn
# beside it, the SDP810 above it, the cell from the motor towards the
# electronics and the microphones on the wall on that side, each lamp beside
# the part it shows;
# the perfboard, with the plugs at its edge facing the cage; the P4, turned so
# its IO block and ports face the perfboard; and around them the bench's
# charger, computer and, beside the I2C block, the SHT45 in its slot. The
# cables leave the cage in this order, from the top: the SDP810's lead and the
# vibration sensor's ribbon, which meet at the tower's I2C socket, the phase
# leads (to MOTOR_PLUG and the ESC beside it, which sits with the motor's
# supply, by the I2C block, the power block and row 52, its DShot pin), the
# microphones' leads and the cell's (to its socket beside the HX711, by rows 20
# and 21, at the perfboard's far end from the ESC); the cage's contents sit in
# that order, so no cable crosses another on its way out. The SDP810 stands
# barbs up on its post beside the motor; it is drawn from its side, above the
# motor here, its P+ barb, the mouth, level with the motor's axis and its P-
# barb away from the holder, as the plan shows them, and its lamp lies on
# its lead below it, in the pocket between the two cores the lamp spans. The
# vibration sensor hangs under the motor's seat, parts down, its pads towards
# the electronics; from above the motor would hide it, so it is drawn beside
# the motor on the side away from the electronics, where it reaches out from
# under the motor. Its ribbon climbs between it and the motor and runs to the
# tower's I2C socket between the SDP810's lead and the phase leads, so that it
# crosses neither on its way out. The three microphones stand
# one over another on the wall; seen from above they are drawn apart, in the
# order of their heights: MIC_TOP, MIC_PLANE (the SPI port's bus), MIC_BOTTOM
# (rows 31 to 33), which also routes with fewer crossings than the order of
# their pins. Each one's lamp, its LED and then its resistor, stands beside the
# module on the side of the cage's wall, between the two halves of its lead.
# Each entry is the canvas position of the part's top-left corner once turned,
# and the turn in degrees clockwise; positions are multiples of GRID so every
# pad lands on a lane.

CANVAS = (3000, 2260)
LEGEND = (40, 100, 1180, 310)            # the legend's box; the caption runs along the bottom
DISPLAY_AT = (1780, 1800, 270)
LAYOUT = {
    # the cage: the motor at its middle, the vibration sensor that hangs under its seat
    # beside it, its pads towards the motor and the electronics, the cell from the motor
    # towards the electronics, the SDP810 above the motor, its pins down, high enough for the
    # ribbon to pass between its lead and the phase leads, and the microphones on the wall
    # on that side
    "MOTOR": (640, 1110, 270),
    "SDP810": (590, 560, 180),
    "LOAD_CELL": (770, 1160, 0),
    "QMI8658C": (460, 1110, 270),
    "MIC_TOP": (1010, 1020, 0),
    "MIC_PLANE": (1010, 1250, 0),
    "MIC_BOTTOM": (1010, 1480, 0),
    # the lamps: each microphone's LED and resistor standing beside its module, level with
    # each other, the LED nearer; the SDP810's lying in its lead below it, the resistor on
    # the side of the pins, as close under the pins as its pocket allows
    "MIC_TOP_LAMP": (1140, 1050, 0),
    "MIC_TOP_LAMP_RESISTOR": (1180, 1050, 180),
    "MIC_PLANE_LAMP": (1140, 1280, 0),
    "MIC_PLANE_LAMP_RESISTOR": (1180, 1280, 180),
    "MIC_BOTTOM_LAMP": (1140, 1510, 0),
    "MIC_BOTTOM_LAMP_RESISTOR": (1180, 1510, 180),
    "SDP810_LAMP_RESISTOR": (700, 750, 270),
    "SDP810_LAMP": (810, 750, 270),
    # the perfboard's top: the trigger under the charger with its voltmeter, the INA226 by
    # the P4's I2C block, the AHT20 and BMP280 module under it, whose wires reach column 1
    # from under the block, the ESC with its capacitor by the cage, and the Mini360 and its
    # diode by the P4's power block
    "PD_TRIGGER": (1680, 380, 90),
    "VOLTMETER": (1780, 340, 180),
    "INA226": (1970, 420, 180),
    "AHT20_BMP280": (1970, 600, 0),
    "ESC": (1570, 880, 0),
    "CAPACITOR": (1830, 900, 0),
    "MINI360": (1940, 880, 0),
    "DIODE": (2110, 820, 270),
    # the plugs at the perfboard's edge facing the cage, each level with its lead, the
    # tower's I2C socket with its pull-ups beside it and the motor's plug by the ESC; the
    # HX711 by rows 20 and 21, away from the ESC and the Mini360, beside its socket
    "TOWER_I2C_SOCKET": (1480, 700, 0),
    "TOWER_SDA_PULLUP": (1640, 740, 0),
    "TOWER_SCL_PULLUP": (1680, 740, 0),
    "MOTOR_PLUG": (1480, 900, 0),
    "MIC_TOP_SOCKET": (1480, 1050, 0),
    "MIC_PLANE_SOCKET": (1480, 1280, 0),
    "MIC_BOTTOM_SOCKET": (1480, 1510, 0),
    "LOAD_CELL_SOCKET": (1480, 1660, 0),
    "HX711": (1620, 1650, 0),
    # the perfboard's far end from the ESC: the display, its header facing the P4, and its
    # reset resistor and capacitor at the header, seven and four lanes behind the pins, each
    # lead a lane off the row of the pin it joins, where header_wiring meets them
    "DISPLAY": DISPLAY_AT,
    "RESET_RESISTOR": (DISPLAY_AT[0] + 260, DISPLAY_AT[1] + 30, 0),
    "RESET_CAPACITOR": (DISPLAY_AT[0] + 290, DISPLAY_AT[1] + 60, 0),
    "P4": (2230, 560, 180),
    # the bench: the charger above the perfboard, the computer above the P4's CDC socket,
    # and the SHT45 in its slot beside the perfboard, over the I2C block
    "CHARGER": (1650, 200, 180),
    "HOST": (2720, 300, 0),
    "SHT45": (2360, 360, 90),
}


# The two outlines follow the parts LAYOUT puts inside them: a rectangle round
# every part on the perfboard, and a circle, the cage seen from above, round
# every part in the cage or on its wall.

ZONE_MARGIN = 3 * GRID          # px between the parts and their outline
CAGE_OPENING = 60               # degrees either side of the perfboard's way where wires cross the cage


def covered(sketch):
    """The rectangles a part covers on the canvas: its frame and each piece of its lettering."""
    width, height = sketch.frame.size()
    frame = (sketch.frame.x, sketch.frame.y, sketch.frame.x + width, sketch.frame.y + height)
    return [frame] + [box for box, _ in sketch.lettering]


def bounds(rects):
    return (min(r[0] for r in rects), min(r[1] for r in rects),
            max(r[2] for r in rects), max(r[3] for r in rects))


def reaches_into(rect, circle):
    """Whether a rectangle reaches inside a circle (centre x, centre y, radius)."""
    nearest_x = min(max(circle[0], rect[0]), rect[2])
    nearest_y = min(max(circle[1], rect[1]), rect[3])
    return math.hypot(nearest_x - circle[0], nearest_y - circle[1]) < circle[2]


def outlines(sketches, parts):
    """The perfboard's rectangle and the cage's circle (centre x, centre y, radius), each
    None when no drawn part sits there. The cage is centred on the motor's axis, as it
    stands, when the motor is in it."""
    members = {"perfboard": [], "cage": []}
    for ref, sketch in sketches.items():
        zone = parts[ref].zone
        if zone in members:
            members[zone].append(sketch)
    board = None
    if members["perfboard"]:
        board = grow(bounds([rect for sketch in members["perfboard"] for rect in covered(sketch)]),
                     ZONE_MARGIN)
    cage = None
    if members["cage"]:
        rects = [rect for sketch in members["cage"] for rect in covered(sketch)]
        motors = [sketch for sketch in members["cage"] if sketch.kind == "motor"]
        if motors:
            cx, cy = motors[0].discs[0][:2]          # the bell's centre: the axis
        else:
            x0, y0, x1, y1 = bounds(rects)
            cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        reach = max(math.hypot(x - cx, y - cy) for r in rects for x in (r[0], r[2])
                    for y in (r[1], r[3]))
        cage = (cx, cy, reach + ZONE_MARGIN)
    return board, cage


def zone_clashes(sketches, parts, board, cage):
    """A part drawn inside an outline it does not sit in reads as sitting there, and two
    outlines that meet read as one."""
    clashes = []
    for ref, sketch in sketches.items():
        zone = parts[ref].zone
        rects = covered(sketch)
        if board and zone != "perfboard" and any(overlaps(rect, board) for rect in rects):
            clashes.append(f"{ref} is drawn on the perfboard but does not sit there; move it in LAYOUT")
        if cage and zone != "cage" and any(reaches_into(rect, cage) for rect in rects):
            clashes.append(f"{ref} is drawn in the cage but does not sit there; move it in LAYOUT")
    if board and cage and reaches_into(grow(board, GRID), cage):
        clashes.append("the cage's outline runs into the perfboard's; move them apart in LAYOUT")
    # An outline grows with the parts in it, so it can run off the drawing, or under the
    # title, the legend or the caption, where its line would cross their lettering.
    width, height = CANVAS
    reserved = [(0, 0, width, 96), LEGEND, (20, height - 44, width - 20, height - 6)]
    for name, shape in (("perfboard", board), ("cage", cage)):
        if not shape:
            continue
        if len(shape) == 4:
            box = shape
            hits = any(overlaps(box, area) for area in reserved)
        else:
            x, y, radius = shape
            box = (x - radius, y - radius, x + radius, y + radius)
            hits = any(reaches_into(area, shape) for area in reserved)
        if box[0] < 0 or box[1] < 0 or box[2] > width or box[3] > height or hits:
            clashes.append(f"the {name}'s outline runs off the drawing or into its title, legend "
                           "or caption; move the parts in it in LAYOUT")
    return clashes


# ---------------------------------------------------------------------------
# Routing

STEP, BEND, CROSS, ALONGSIDE, SURFACE, NEAR, CLOSED = 1.0, 5.0, 10.0, 1.2, 2.0, 1.0, 400.0
DIRECTIONS = ((0, -1), (1, 0), (0, 1), (-1, 0))    # north, east, south, west


class Router:
    """A* over the grid points of the canvas, one wire at a time."""

    def __init__(self, width, height):
        self.columns = width // GRID + 1
        self.rows = height // GRID + 1
        count = self.columns * self.rows
        self.blocked = bytearray(count)
        self.only = bytearray(count)        # 1: wires run only north-south here, 2: only east-west
        self.extra = [0.0] * count
        self.across = [-1] * count          # wire running east-west through the point
        self.down = [-1] * count            # wire running north-south through the point
        self.turned = [-1] * count          # wire turning at the point
        self.anchors = {}                   # point -> wires that end there
        self.ports = {}                     # point -> directions already used there
        self.cables = {}                    # wire -> the pair of parts it joins
        self.inside = bytearray(count)      # 1: inside the cage, closed to the outsiders' wires
        self.outsiders = set()              # wires with neither end in the cage

    def reset(self):
        """Forget every routed wire, keep the parts: ready for another attempt."""
        count = self.columns * self.rows
        self.across = [-1] * count
        self.down = [-1] * count
        self.turned = [-1] * count
        for point in self.ports:
            self.ports[point] = set()

    def crossings(self):
        """How many grid points two different wires cross at."""
        total = 0
        for point in range(len(self.across)):
            if (self.across[point] >= 0 and self.down[point] >= 0 and self.turned[point] < 0 and
                    self.across[point] != self.down[point]):
                total += 1
        return total

    def index(self, x, y):
        return (y // GRID) * self.columns + (x // GRID)

    def point(self, index):
        return (index % self.columns) * GRID, (index // self.columns) * GRID

    def _span(self, rect, clearance):
        x0, y0, x1, y1 = rect
        i0 = max(0, math.ceil((x0 - clearance) / GRID))
        i1 = min(self.columns - 1, math.floor((x1 + clearance) / GRID))
        j0 = max(0, math.ceil((y0 - clearance) / GRID))
        j1 = min(self.rows - 1, math.floor((y1 + clearance) / GRID))
        return i0, i1, j0, j1

    def close(self, rect, clearance=3.0):
        i0, i1, j0, j1 = self._span(rect, clearance)
        for j in range(j0, j1 + 1):
            base = j * self.columns
            for i in range(i0, i1 + 1):
                self.blocked[base + i] = 1

    def close_disc(self, x, y, radius, clearance=3.0):
        reach = radius + clearance
        i0, i1, j0, j1 = self._span((x - reach, y - reach, x + reach, y + reach), 0)
        for j in range(j0, j1 + 1):
            for i in range(i0, i1 + 1):
                if (i * GRID - x) ** 2 + (j * GRID - y) ** 2 <= reach * reach:
                    self.blocked[j * self.columns + i] = 1

    def close_ring(self, x, y, radius, facing, opening):
        """Close a circle to wires except on the arc `opening` degrees either side of the
        direction `facing` (radians). The closed band is a lane and a half wide, wider
        than one step, so no wire can step across it."""
        band = 0.75 * GRID
        i0, i1, j0, j1 = self._span((x - radius, y - radius, x + radius, y + radius), band)
        for j in range(j0, j1 + 1):
            for i in range(i0, i1 + 1):
                dx, dy = i * GRID - x, j * GRID - y
                if abs(math.hypot(dx, dy) - radius) > band:
                    continue
                turn = (math.degrees(math.atan2(dy, dx) - facing) + 180) % 360 - 180
                if abs(turn) > opening:
                    self.blocked[j * self.columns + i] = 1

    def one_way(self, rect, axis):
        i0, i1, j0, j1 = self._span(rect, 0)
        mark = 1 if axis == "vertical" else 2
        for j in range(j0, j1 + 1):
            base = j * self.columns
            for i in range(i0, i1 + 1):
                self.only[base + i] = mark

    def charge_halo(self, cost):
        """A little cost on every open point next to a closed one: wires keep a lane off
        parts and lettering where there is room."""
        columns = self.columns
        halo = []
        for point, closed in enumerate(self.blocked):
            if not closed:
                continue
            i, j = point % columns, point // columns
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    ni, nj = i + di, j + dj
                    if 0 <= ni < columns and 0 <= nj < self.rows:
                        neighbour = nj * columns + ni
                        if not self.blocked[neighbour]:
                            halo.append(neighbour)
        for point in halo:
            self.extra[point] = max(self.extra[point], cost)

    def charge(self, rect, cost):
        i0, i1, j0, j1 = self._span(rect, 0)
        for j in range(j0, j1 + 1):
            base = j * self.columns
            for i in range(i0, i1 + 1):
                self.extra[base + i] = max(self.extra[base + i], cost)

    def anchor(self, x, y, wire=None):
        point = self.index(x, y)
        self.anchors.setdefault(point, set())
        self.ports.setdefault(point, set())
        if wire is not None:
            self.anchors[point].add(wire)
        return point

    def route(self, wire, start, goal, strict=True):
        """Cheapest path of grid points from start to goal, or None."""
        columns, rows = self.columns, self.rows
        blocked, extra, only = self.blocked, self.extra, self.only
        across, down, turned = self.across, self.down, self.turned
        anchors = self.anchors
        # A wire that ends nowhere in the cage stays out of it: the cage is not a short cut.
        inside = self.inside if wire in self.outsiders else None
        # Wires between the same two parts are one cable: they may run side by side.
        cables = self.cables
        cable = cables.get(wire)
        goal_i, goal_j = goal % columns, goal // columns
        start_ports = self.ports.get(start, set())
        goal_ports = self.ports.get(goal, set())
        offsets = (-columns, 1, columns, -1)
        best = {(start, -1): 0.0}
        came = {}
        counter = 0
        heap = [(0.0, 0.0, 0, start, -1)]
        while heap:
            _, cost, _, here, heading = heapq.heappop(heap)
            if here == goal:
                path = [here]
                key = (here, heading)
                while key in came:
                    key = came[key]
                    path.append(key[0])
                path.reverse()
                return path
            if cost > best.get((here, heading), math.inf):
                continue
            i, j = here % columns, here // columns
            # A wire crossing another goes straight over it: no turning on a crossing.
            crossing = here != start and (across[here] >= 0 or down[here] >= 0)
            for direction in range(4):
                if heading >= 0 and direction == (heading + 2) % 4:
                    continue
                if crossing and direction != heading:
                    continue
                if here == start and direction in start_ports:
                    continue
                di, dj = DIRECTIONS[direction]
                ni, nj = i + di, j + dj
                if ni < 0 or nj < 0 or ni >= columns or nj >= rows:
                    continue
                there = here + offsets[direction]
                step = STEP
                if there == goal:
                    if (direction + 2) % 4 in goal_ports:
                        continue
                else:
                    if blocked[there] or there in anchors:
                        continue
                    if inside is not None and inside[there]:
                        continue
                    if only[there] and only[there] != 1 + direction % 2:
                        # Against the one way of a block of pins: allowed only for the two
                        # straight steps that leave a pin or the two that reach one.
                        leaving = here == start or (
                            direction == heading and here - offsets[heading] == start)
                        arriving = there + offsets[direction] == goal
                        if not (leaving or arriving):
                            continue
                    if turned[there] >= 0:
                        if strict:
                            continue
                        step += CLOSED
                    if direction % 2:           # east or west
                        if across[there] >= 0:
                            if strict:
                                continue
                            step += CLOSED
                        if down[there] >= 0:
                            step += CROSS
                        for side in (there - columns, there + columns):
                            # A turn marks across and down both, so across covers it.
                            if 0 <= side < len(across) and across[side] >= 0 and \
                                    cables.get(across[side]) != cable:
                                step += ALONGSIDE
                    else:
                        if down[there] >= 0:
                            if strict:
                                continue
                            step += CLOSED
                        if across[there] >= 0:
                            step += CROSS
                        for side in (there - 1, there + 1):
                            if 0 <= side < len(down) and down[side] >= 0 and \
                                    cables.get(down[side]) != cable:
                                step += ALONGSIDE
                    step += extra[there]
                if heading >= 0 and direction != heading:
                    step += BEND
                total = cost + step
                key = (there, direction)
                if total < best.get(key, math.inf):
                    best[key] = total
                    came[key] = (here, heading)
                    counter += 1
                    estimate = abs(ni - goal_i) + abs(nj - goal_j)
                    heapq.heappush(heap, (total + estimate, total, counter, there, direction))
        return None

    def uncommit(self, wire, path):
        """Take a routed wire out again, to try it another way."""
        for position in range(1, len(path) - 1):
            here = path[position]
            if self.across[here] == wire:
                self.across[here] = -1
            if self.down[here] == wire:
                self.down[here] = -1
            if self.turned[here] == wire:
                self.turned[here] = -1
        self.ports[path[0]].discard(heading(path[0], path[1]))
        self.ports[path[-1]].discard((heading(path[-2], path[-1]) + 2) % 4)

    def crosses_itself(self, members, paths):
        """Whether two wires of one cable cross each other."""
        for wire in members:
            for here in paths[wire][1:-1]:
                if self.turned[here] >= 0:
                    continue
                other = self.down[here] if self.across[here] == wire else self.across[here]
                if other != wire and other in members:
                    return True
        return False

    def crossings_of(self, wire, path):
        """How many other wires this wire's path crosses."""
        total = 0
        for position in range(1, len(path) - 1):
            here = path[position]
            if self.turned[here] >= 0:
                continue
            if self.across[here] == wire and 0 <= self.down[here] != wire:
                total += 1
            elif self.down[here] == wire and 0 <= self.across[here] != wire:
                total += 1
        return total

    def commit(self, wire, path):
        for position in range(1, len(path) - 1):
            here = path[position]
            incoming = heading(path[position - 1], here)
            outgoing = heading(here, path[position + 1])
            if incoming == outgoing:
                if incoming % 2:
                    self.across[here] = wire
                else:
                    self.down[here] = wire
            else:
                self.turned[here] = wire
                self.across[here] = wire
                self.down[here] = wire
        self.ports[path[0]].add(heading(path[0], path[1]))
        self.ports[path[-1]].add((heading(path[-2], path[-1]) + 2) % 4)


def heading(a, b):
    """The direction from one grid point to the next: 0 north, 1 east, 2 south, 3 west."""
    difference = b - a
    if difference == 1:
        return 1
    if difference == -1:
        return 3
    return 2 if difference > 0 else 0


def simplify(points):
    """Drop the points in the middle of straight runs."""
    if len(points) < 3:
        return list(points)
    kept = [points[0]]
    for index in range(1, len(points) - 1):
        a, b, c = kept[-1], points[index], points[index + 1]
        if (a[0] == b[0] == c[0]) or (a[1] == b[1] == c[1]):
            continue
        kept.append(b)
    kept.append(points[-1])
    return kept


def segments_of(points):
    return [(points[k], points[k + 1]) for k in range(len(points) - 1)]


# ---------------------------------------------------------------------------
# Checking the drawing

def lettering_clashes(sketches, context_letters):
    """Every two pieces of lettering that touch: part names, pad names, prints on the
    board and the notes on the outlines; any two parts on top of each other; and a part's
    name outside its body running into another part. The drawing is meant to have none."""
    items = []
    for ref, sketch in sketches.items():
        for box, text in sketch.lettering:
            items.append((grow(box, -0.5), f"{ref} '{text}'"))
    for box in context_letters:
        items.append((grow(box, -1.5), "a note on an outline"))
    clashes = []
    for first in range(len(items)):
        for second in range(first + 1, len(items)):
            if overlaps(items[first][0], items[second][0]):
                clashes.append(f"lettering touches: {items[first][1]} and {items[second][1]}")
    refs = list(sketches)
    for first in range(len(refs)):
        for second in range(first + 1, len(refs)):
            one, other = sketches[refs[first]], sketches[refs[second]]
            if any(overlaps(a, b) for a in one.bodies for b in other.bodies):
                clashes.append(f"parts overlap: {refs[first]} and {refs[second]}; move one in LAYOUT")
    # A part's name outside its body must not run into another part, nor onto the IO
    # board: the board is not a body, and drawn over the name it would hide part of it.
    for ref, sketch in sketches.items():
        for box in sketch.captions:
            for other, other_sketch in sketches.items():
                covers = other_sketch.bodies + other_sketch.surfaces
                if other != ref and any(overlaps(grow(box, -0.5), body) for body in covers):
                    clashes.append(f"{ref}'s lettering runs into {other}")
    # The notes on the outlines are drawn under the parts: a part must not hide one.
    for box in context_letters:
        for ref, sketch in sketches.items():
            if any(overlaps(grow(box, -1.5), body) for body in sketch.bodies):
                clashes.append(f"{ref} hides a note on an outline")
    return clashes


def wire_clashes(wires, sketches):
    """A wire over lettering that is kept clear (a name, a print on the board), or through
    a part it does not end at. The router keeps them off; this checks what it drew."""
    clashes = []
    for wire in wires:
        what = f"{wire.start_text} - {wire.end_text} (line {wire.line})"

        def rects(half):
            return [(min(a[0], b[0]) - half, min(a[1], b[1]) - half,
                     max(a[0], b[0]) + half, max(a[1], b[1]) + half)
                    for a, b in segments_of(wire.points)]

        cased, core = rects(wire.width / 2 + 1.2), rects(wire.width / 2)
        for ref, sketch in sketches.items():
            # A text box is the line's height, a little more than its letters: a casing
            # that grazes its edge touches no letter.
            if any(overlaps(rect, grow(letter, -2.5)) for rect in cased for letter in sketch.letters):
                clashes.append(f"{what} runs over {ref}'s lettering")
            if ref not in (wire.start.ref, wire.end.ref) and any(
                    overlaps(rect, body) for rect in core for body in sketch.bodies):
                clashes.append(f"{what} runs through {ref}")
    return clashes


# ---------------------------------------------------------------------------
# Resolving the wires' ends

def resolve_p4(sketch, wire, pad_name):
    """The physical P4 pin a connection end means, using its note where the name is not enough."""
    pins = [pad for pad in sketch.extra_pads if pad.name == pad_name]
    where = f"{PAGE} line {wire.line}"
    note = wire.note
    # The power block has two rows of two pins, a GND in each: "power block, row 2".
    power_row = re.search(r"power block, row (\d+)", note)
    if power_row:
        chosen = [pad for pad in pins if pad.block == "power" and pad.row == power_row.group(1)]
        if not chosen:
            refuse(f"{where}: P4.{pad_name} is not in the power block's row {power_row.group(1)}")
        return chosen[0]
    row = re.search(r"row (\w+)['’]s (\w+) pin", note)
    if row:
        chosen = [pad for pad in pins if pad.block == "io" and pad.row == row.group(1)]
        column = row.group(2).upper()
        chosen = [pad for pad in chosen
                  if (column == "IO" and pad.name.upper().startswith("GPIO")) or pad.name.upper() == column]
        if not chosen:
            refuse(f"{where}: P4.{pad_name}'s note says row {row.group(1)}'s {row.group(2)} pin, "
                   f"which is not {pad_name}")
        return chosen[0]
    column = re.search(r"I2C block, column (\d+)", note)
    if column:
        chosen = [pad for pad in pins if pad.block == "i2c" and pad.column == int(column.group(1))]
        if not chosen:
            refuse(f"{where}: P4.{pad_name} is not in the I2C block's column {column.group(1)}")
        return chosen[0]
    for block, words in (("spi", "SPI port"), ("uart", "UART port"), ("power", "power block")):
        if words in note:
            chosen = [pad for pad in pins if pad.block == block]
            if len(chosen) == 1:
                return chosen[0]
            if not chosen:
                refuse(f"{where}: the note puts P4.{pad_name} on the {words}, which has no such pin")
            if block == "power":
                forms = " or ".join(f"\"power block, row {pad.row}\"" for pad in chosen)
                refuse(f"{where}: the power block has {len(chosen)} {pad_name} pins, one in each "
                       f"row; the note has to say which: {forms}")
            refuse(f"{where}: the {words} has {len(chosen)} {pad_name} pins; the note has to say which")
    if len(pins) == 1:
        return pins[0]
    # Ambiguous: suggest only the ways of naming a place where this pad really is, one for
    # each block that has it, so every form of note the page can use is shown.
    examples = []
    blocks = []
    for pad in pins:
        if pad.block in blocks:
            continue
        blocks.append(pad.block)
        if pad.block == "io":
            column = "IO" if pad_name.upper().startswith("GPIO") else pad_name
            example = f"\"row {pad.row}'s {column} pin\""
        else:
            example = {"spi": "\"SPI port\"", "uart": "\"UART port\"",
                       "power": f"\"power block, row {pad.row}\"",
                       "i2c": f"\"I2C block, column {pad.column}\""}.get(pad.block)
        if example:
            examples.append(example)
    refuse(f"{where}: P4.{pad_name} is on {len(pins)} pins of the board; the note has to say "
           f"which, for example {' or '.join(examples)}")
    return None


# ---------------------------------------------------------------------------
# The outlines: the perfboard and the cage

def draw_context(board, cage):
    """The perfboard's rectangle and the cage's circle, drawn faintly under the parts, each
    named. The perfboard's name goes over its far end from the cage, clear of the plugs at its
    near end; the cage's notes go in its half away from the perfboard, beyond the vibration
    sensor drawn beside the motor, where nothing else sits."""
    elements = []
    letters = []

    def note(x, y, text, size, colour, weight="normal", anchor="middle"):
        letters.append(text_box(x, y, text, size, weight == "bold", anchor))
        elements.append(svg_text(x, y, text, size, colour, weight, anchor))

    if board:
        elements.append(svg_rect(board, "#f7f1e3", "#c8b48a", 1.4, 10))
        note(board[2] - 4, board[1] - 12, "the perfboard, outside the cage", 12, INK, "bold", "end")
    if cage:
        cx, cy, radius = cage
        elements.append(svg_circle(cx, cy, radius, "#f2f5f8", CONTEXT, 1.6, dash="10 6"))
        x = cx - radius * 0.55
        note(x, cy - 18, "the cage, seen from above", 12, INK, "bold")
        note(x, cy, "the cables leave on the side", 10, MUTED)
        note(x, cy + 14, "facing the electronics", 10, MUTED)
        note(x, cy + 32, "the three microphones stand one over", 10, MUTED)
        note(x, cy + 46, "another on the wall; drawn apart here", 10, MUTED)
        note(x, cy + 60, "in the order of their heights", 10, MUTED)
        note(x, cy + 78, "the SDP810 stands barbs up on its", 10, MUTED)
        note(x, cy + 92, "post; drawn here from its side", 10, MUTED)
        note(x, cy + 110, "the vibration sensor hangs under the", 10, MUTED)
        note(x, cy + 124, "motor's seat, parts down; drawn here", 10, MUTED)
        note(x, cy + 138, "beside the motor, from above", 10, MUTED)
    return elements, letters


# ---------------------------------------------------------------------------
# Writing a drawing

def pad_mark(pad):
    """A ring at a pad: filled when a wire reaches it, hollow when none does."""
    x, y = pad.mark if pad.mark else (pad.x, pad.y)
    if pad.wires:
        return svg_circle(x, y, 4.2, GOLD, GOLD_DARK, 1.0)
    return svg_circle(x, y, 3.6, "#2a2a2a", GOLD, 1.6)


def wire_lines(wire):
    core, casing = WIRE_COLOURS[wire.colour]
    return [svg_polyline(wire.points, casing, wire.width + 2.4),
            svg_polyline(wire.points, core, wire.width)]


def wire_ends(wire):
    core, casing = WIRE_COLOURS[wire.colour]
    edge = "#1d1d1f" if core == "#ffffff" else casing
    return [svg_circle(x, y, wire.width / 2 + 1.4, core, edge, 0.8)
            for x, y in (wire.points[0], wire.points[-1])]


def legend(meanings, wires):
    """Every colour drawn, with what the page says it stands for, and the heavy lead."""
    out = ['<g id="legend">']
    x0, y0 = LEGEND[0] + 20, LEGEND[1] + 16
    out.append(svg_text(x0, y0, "Wire colours, as pinmap.md gives them", 12, INK, "bold", "start"))
    used = []
    for wire in wires:
        if wire.colour not in used:
            used.append(wire.colour)
    entries = []
    for colour in WIRE_COLOURS:
        if colour not in used:
            continue
        meaning = meanings.get(colour) or ""
        lead = meanings.get("lead " + colour)
        if lead and meaning:
            meaning += f"; the load cell's {lead} lead"
        elif lead:
            meaning = f"the load cell's {lead} lead"
        entries.append((colour, meaning))
    column_width = 520
    per_column = (len(entries) + 1) // 2
    for index, (colour, meaning) in enumerate(entries):
        column, row = divmod(index, per_column)
        x = x0 + column * column_width
        y = y0 + 26 + row * 24
        core, casing = WIRE_COLOURS[colour]
        out.append(svg_polyline([(x, y), (x + 44, y)], casing, SUPPLY + 2.4))
        out.append(svg_polyline([(x, y), (x + 44, y)], core, SUPPLY))
        out.append(svg_text(x + 56, y, f"{colour}: {meaning}", 11, INK, anchor="start"))
    y = y0 + 26 + per_column * 24
    out.append(svg_polyline([(x0, y), (x0 + 44, y)], "#ffffff", HEAVY + 2.4))
    out.append(svg_polyline([(x0, y), (x0 + 44, y)], WIRE_COLOURS["red"][0], HEAVY))
    heavy = meanings.get("heavy", "")
    out.append(svg_text(x0 + 56, y, "thickest: a heavy lead" + (f", {heavy}" if heavy else ""), 11,
                        INK, anchor="start"))
    out.append("</g>")
    return out


def drawing(bench, caption, subtitle, runs=None, refs=None):
    """One drawing, as SVG lines. With runs and refs, the wires and parts they name are in
    colour and the rest is faded; without, everything is in colour."""
    width, height = CANVAS

    def full_part(ref):
        return refs is None or ref in refs

    def full_wire(wire):
        return runs is None or wire.index in runs

    out = ['<?xml version="1.0" encoding="UTF-8"?>',
           "<!-- Generated by tools/wiring.py from doc/pinmap.md. Do not edit: change pinmap.md "
           "and run python3 tools/wiring.py. -->",
           f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
           f'viewBox="0 0 {width} {height}" font-family="{FONT}">',
           "<title>propeller_prober wiring</title>",
           f'<rect width="{width}" height="{height}" fill="#ffffff"/>',
           svg_text(40, 34, subtitle[0], 22, INK, "bold", "start"),
           svg_text(40, 60, subtitle[1], 12, MUTED, anchor="start"),
           svg_text(40, 80, "Generated by tools/wiring.py from doc/pinmap.md: do not edit this "
                    "drawing, change the page and run the script.", 12, MUTED, anchor="start")]
    out.append('<g id="outlines">')
    out.extend(bench.context)
    out.append("</g>")

    def group(name, elements, faded):
        if not elements:
            return []
        opening = f'<g id="{name}"' + (f' opacity="{number(FADED)}"' if faded else "") + ">"
        return [opening] + elements + ["</g>"]

    # The parts, the faded ones first; then the wires, so that a wire over the IO board
    # shows; then the pads and the wires' ends over both.
    faded, shown = [], []
    for ref in bench.drawn:
        (shown if full_part(ref) else faded).extend(bench.sketches[ref].elements)
    out.extend(group("parts-faded", faded, True))
    out.extend(group("parts", shown, False))
    faded, shown = [], []
    for wire in sorted(bench.wires, key=lambda wire: -wire.width):
        (shown if full_wire(wire) else faded).extend(wire_lines(wire))
    out.extend(group("wires-faded", faded, True))
    out.extend(group("wires", shown, False))
    faded, shown = [], []
    for ref in bench.drawn:
        for pad in bench.sketches[ref].all_pads():
            if runs is None or any(index in runs for index in pad.wires):
                lit = True
            elif pad.wires:
                lit = False
            else:
                lit = full_part(ref)
            (shown if lit else faded).append(pad_mark(pad))
    for wire in bench.wires:
        (shown if full_wire(wire) else faded).extend(wire_ends(wire))
    out.extend(group("pads-faded", faded, True))
    out.extend(group("pads", shown, False))
    out.extend(legend(bench.meanings, bench.wires))
    out.append(svg_text(40, height - 28, caption, 12, INK, anchor="start"))
    out.append("</svg>")
    return out


# ---------------------------------------------------------------------------
# The whole run: lay the parts out, tie the wires to their pads, route, write

class Bench:
    """What one run draws: the page's connections and wires, the parts on the canvas with
    their wires tied to pads, and the two outlines."""

    def __init__(self, page_path):
        self.parts = {part.ref: part for part in PARTS}
        self.page, self.connections, self.wires, self.pictures = read_page(page_path, self.parts)
        self.meanings = colour_meanings(self.page)
        # The parts a wire reaches, in the library's order; a part with no wire is not drawn.
        reached = set()
        for wire in self.wires:
            for text in (wire.start_text, wire.end_text):
                reached.add(text.split(".", 1)[0])
        self.drawn = [part.ref for part in PARTS if part.ref in reached]
        self.unwired = [part.ref for part in PARTS if part.ref not in reached]
        for ref in self.drawn:
            if ref not in LAYOUT:
                refuse(f"{ref} has wires on {PAGE} but no place in tools/wiring.py's LAYOUT")
        self.sketches = {ref: BUILDERS[self.parts[ref].kind](self.parts[ref], LAYOUT[ref])
                         for ref in self.drawn}
        self.tie_ends()
        self.board, self.cage = outlines(self.sketches, self.parts)
        self.context, self.context_letters = draw_context(self.board, self.cage)

    def tie_ends(self):
        """Tie every wire's ends to pads. A socket's pin has an end on each face: a row
        through it arrives on the face towards its start and leaves by the other, and a wire
        that only ends at a pin takes the face towards its other end."""

        def nearer(faces, pad):
            return min(faces, key=lambda face: abs(face.x - pad.x) + abs(face.y - pad.y))

        arrived = {}                    # the row's number -> the face its first run reached
        for wire in self.wires:
            ends = []
            for text in (wire.start_text, wire.end_text):
                ref, name = text.split(".", 1)
                sketch = self.sketches[ref]
                if ref == "P4":
                    ends.append(resolve_p4(sketch, wire, name))
                elif name in sketch.faces:
                    ends.append(None)   # one face or the other, once the other end is known
                else:
                    ends.append(sketch.pads[name])
            for side in (0, 1):
                if ends[side] is not None:
                    continue
                ref, name = (wire.start_text, wire.end_text)[side].split(".", 1)
                faces = self.sketches[ref].faces[name]
                if wire.run == 2 and side == 0:
                    ends[side] = faces[1] if arrived[wire.row] is faces[0] else faces[0]
                elif ends[1 - side] is not None:
                    ends[side] = nearer(faces, ends[1 - side])
                else:
                    ends[side] = faces[0]
                if wire.run == 1 and side == 1:
                    arrived[wire.row] = ends[side]
            for side in (0, 1):
                if ends[side] is None:
                    # Both ends on one socket's faces: the far one follows the near one.
                    ref, name = (wire.start_text, wire.end_text)[side].split(".", 1)
                    ends[side] = nearer(self.sketches[ref].faces[name], ends[1 - side])
            for pad in ends:
                pad.wires.append(wire.index)
            wire.start, wire.end = ends
            if wire.start is wire.end:
                refuse(f"{PAGE} line {wire.line}: both ends are the same pad")

    def router(self):
        """The routing grid: parts and lettering closed, the IO board open at a cost, the
        cage's outline closed but for the side facing the perfboard, the drawing's edges
        closed, so that no wire goes round the outside of everything, every pad an anchor."""
        width, height = CANVAS
        title_area = (0, 0, width, 96)
        caption_area = (20, height - 44, width - 20, height - 6)
        edge = 2 * GRID
        edges = ((0, 0, edge, height), (width - edge, 0, width, height),
                 (0, height - edge, width, height))
        router = Router(width, height)
        for sketch in self.sketches.values():
            for rect in sketch.bodies:
                router.close(rect, 3.0)
            for x, y, radius in sketch.discs:
                router.close_disc(x, y, radius, 3.0)
            for rect in sketch.letters:
                # Lettering on the IO board sits among the pins and gets the least room.
                router.close(rect, 1.5 if sketch.kind == "p4" else 3.0)
            for rect in sketch.surfaces:
                router.charge(rect, SURFACE)
        for rect in self.context_letters:
            router.close(rect, 1.0)
        for rect in (title_area, LEGEND, caption_area) + edges:
            router.close(rect, 0)
        if self.cage:
            # The cables cross the cage's wall on the side facing the perfboard.
            facing = 0.0
            if self.board:
                board_x = (self.board[0] + self.board[2]) / 2
                board_y = (self.board[1] + self.board[3]) / 2
                facing = math.atan2(board_y - self.cage[1], board_x - self.cage[0])
            router.close_ring(self.cage[0], self.cage[1], self.cage[2], facing, CAGE_OPENING)
            # Inside the wall, for the wires that do not end in the cage.
            cx, cy, radius = self.cage
            for point in range(len(router.inside)):
                x, y = router.point(point)
                if math.hypot(x - cx, y - cy) < radius:
                    router.inside[point] = 1
            caged = {ref for ref in self.drawn if self.parts[ref].zone == "cage"}
            router.outsiders = {wire.index for wire in self.wires
                                if wire.start.ref not in caged and wire.end.ref not in caged}
        router.charge_halo(NEAR)
        for sketch in self.sketches.values():
            for rect, axis in sketch.one_way:
                router.one_way(rect, axis)
        # A port's frame is closed except for each pin's corridor, where nothing else stands.
        open_before = bytes(router.blocked)
        for sketch in self.sketches.values():
            for rect in sketch.keepouts:
                router.close(rect, 2.0)
        for sketch in self.sketches.values():
            for x, y in sketch.corridors:
                if 0 <= x < width and 0 <= y < height:
                    point = router.index(x, y)
                    if not open_before[point]:
                        router.blocked[point] = 0
        for sketch in self.sketches.values():
            for pad in sketch.all_pads():
                point = router.anchor(pad.x, pad.y)
                for index in pad.wires:
                    router.anchors[point].add(index)
                router.blocked[point] = 0
        for wire in self.wires:
            router.cables[wire.index] = frozenset((wire.start.ref, wire.end.ref))
        return router

    def route(self):
        """Route every wire and keep the tidiest of a few orders: the fewest crossings, then
        the fewest bends, then the shortest wires. Returns the order kept, how many were
        tried, the crossings, the bends and the wires that found no clean way."""
        router = self.router()
        fixed = lead_paths(self, router)

        def length(wire):
            return abs(wire.start.x - wire.end.x) + abs(wire.start.y - wire.end.y)

        free = [wire for wire in self.wires if wire.index not in fixed]
        local = [wire for wire in free if wire.start.ref == wire.end.ref]
        others = [wire for wire in free if wire.start.ref != wire.end.ref]
        orders = [
            ("shortest first", sorted(others, key=length)),
            ("longest first", sorted(others, key=lambda wire: -length(wire))),
            ("left to right", sorted(others, key=lambda wire: (min(wire.start.x, wire.end.x),
                                                               length(wire)))),
        ]
        shuffler = random.Random(1)     # a fixed seed: the drawing comes out the same every run
        for attempt in range(3):
            shuffled = list(others)
            shuffler.shuffle(shuffled)
            orders.append((f"shuffled {attempt + 1}", shuffled))
        best = None
        for name, order in orders:
            # In every order the heavy leads go first, so the thickest wires take the
            # straightest ways, and the wires within one part (a strap) before them.
            heavy = [wire for wire in order if wire.width == HEAVY]
            result = route_all(router, local + heavy + [wire for wire in order if wire.width != HEAVY],
                               fixed)
            if best is None or result[0] < best[1][0]:
                best = (name, result)
        name, (score, crossings, bends, problems, routes) = best
        for wire in self.wires:
            wire.points = routes[wire.index]
        return name, len(orders), crossings, bends, problems

    def checks(self):
        return (lettering_clashes(self.sketches, self.context_letters) +
                wire_clashes(self.wires, self.sketches) +
                zone_clashes(self.sketches, self.parts, self.board, self.cage))

    def drawings(self):
        """(file name, SVG lines, caption) for the whole drawing and for each section that
        embeds a picture of its own."""
        through = sum(1 for connection in self.connections if connection.through)
        total = len(self.connections)
        caption = (f"{len(self.drawn)} parts drawn, {total} connections; {through} of them run "
                   "through a socket or a plug and are drawn on both its faces. Drawn by "
                   "tools/wiring.py from doc/pinmap.md.")
        subtitle = ("propeller_prober: the wiring", "The bench seen from above, not to scale: "
                    "each part drawn roughly as it looks and placed where it sits, but the IO "
                    "board, drawn beside the perfboard it sits under, the AHT20 and BMP280 "
                    "module, drawn by the I2C block, not under the display's stand, and the "
                    "display, drawn flat from its back; each wire is one row of a table in "
                    "pinmap.md.")
        result = [(self.pictures.get("", "wiring.svg"),
                   drawing(self, caption, subtitle), caption)]
        sections = []
        for connection in self.connections:
            if connection.section not in sections:
                sections.append(connection.section)
        for section in self.pictures:
            if section and section not in sections:
                refuse(f'{PAGE}: "## {section}" embeds {self.pictures[section]} but has no '
                       "connections table")
        for section in sections:
            if section not in self.pictures:
                continue
            runs = {wire.index for wire in self.wires if wire.section == section}
            refs = set()
            for wire in self.wires:
                if wire.index in runs:
                    refs.add(wire.start.ref)
                    refs.add(wire.end.ref)
            rows = sum(1 for connection in self.connections if connection.section == section)
            caption = (f"{section}: {rows} of the {total} connections, and the {len(refs)} parts "
                       "they reach, in colour; the rest faded. Drawn by tools/wiring.py from "
                       "doc/pinmap.md.")
            subtitle = (f"propeller_prober: {section}", "The section of pinmap.md in colour, "
                        "its wires and the parts they reach, and the rest of wiring.svg faded, "
                        "laid out the same.")
            result.append((self.pictures[section], drawing(self, caption, subtitle, runs, refs),
                           caption))
        return result

    def sections_without_drawing(self):
        sections = []
        for connection in self.connections:
            if connection.section not in sections and connection.section not in self.pictures:
                sections.append(connection.section)
        return sections


def lead_paths(bench, router):
    """The cables of parts with leads, laid out as the cables they are rather than routed,
    their wires side by side and nested so that none crosses another. Returns each
    laid-out run's path of grid points; a cable that does not sit the way round described
    here, or whose way is not clear, is left to the router.

    A microphone's lead: the wires from the module's top pads go up, the innermost from the
    pad nearest the socket, then across, and drop to the socket's upper pins, the innermost
    to the lowest pin and dropping first; the wires from the bottom pads mirror them below,
    leaving a pocket under the innermost for the lamp's wires from VCC and GND, which run
    along it and then across the innermost to the lamp beside the module (pocket_wires).
    The load cell's four leads leave its end side by side, turn down (or up) towards the
    part they reach, the outermost furthest out, and run across to its pads. The vibration
    sensor's ribbon and the SDP810's lead run as ribbon_lead and joint_lead below lay them."""
    plans = []
    microphones = {}
    cells = {}
    for wire in bench.wires:
        for near, far in ((wire.start, wire.end), (wire.end, wire.start)):
            sketch = bench.sketches[near.ref]
            if sketch.kind == "socket" and near in [faces[0] for faces in sketch.faces.values()] \
                    and bench.sketches[far.ref].kind == "microphone":
                microphones.setdefault((near.ref, far.ref), []).append((wire, near, far))
            if sketch.kind == "load_cell" and near.side == "E" and far.side == "W" and far.x > near.x:
                cells.setdefault((near.ref, far.ref), []).append((wire, near, far))

    for (socket_ref, module_ref), members in microphones.items():
        socket, module = bench.sketches[socket_ref], bench.sketches[module_ref]
        width, _ = module.frame.size()
        if socket.frame.turn or module.frame.turn or socket.frame.x < module.frame.x + width + 4 * GRID:
            continue
        lead_x = socket.frame.x
        # The wires turn towards their pins in a column of lanes just clear of the socket
        # and of its name, which is wider than the socket.
        nearest = min([lead_x - GRID] + [box[0] - 5 for box in socket.captions])
        nearest = int(nearest // GRID) * GRID
        # The module's own wires from its pads to another part, a lamp's across VCC and GND,
        # by pad: each leaves its pad between two cores.
        others = {}
        for wire in bench.wires:
            refs = {wire.start.ref, wire.end.ref}
            if module_ref in refs and socket_ref not in refs and len(refs) == 2:
                for pad in (wire.start, wire.end):
                    if pad.ref == module_ref:
                        others.setdefault(pad.name, []).append(wire)
        plan = {}
        for side, step in (("N", -GRID), ("S", GRID)):
            group = [member for member in members if member[2].side == side]
            # The innermost wire goes to the pin nearest the module's middle: the lowest of
            # the upper pins, the highest of the lower ones; its pad must be the one nearest
            # the socket, and so on outwards.
            group.sort(key=lambda member: -member[1].y if side == "N" else member[1].y)
            if [member[2].x for member in group] != sorted((member[2].x for member in group), reverse=True):
                plan = None
                break
            # The cores past the innermost one whose pad has such wires turn a lane further
            # out for each of them: a pocket between the cores, which those wires run along
            # to where they cross the innermost core towards their part.
            marked = [depth for depth, (_, _, pad) in enumerate(group) if pad.name in others]
            pocket = sum(len(others.get(pad.name, [])) for _, _, pad in group)
            for depth, (wire, pin, pad) in enumerate(group):
                lane = pad.y + step * (depth + 1 + (pocket if marked and depth > marked[0] else 0))
                turn_x = nearest - GRID * (len(group) - 1 - depth)
                plan[wire.index] = (wire, [(pad.x, pad.y), (pad.x, lane), (turn_x, lane),
                                           (turn_x, pin.y), (pin.x, pin.y)])
            if len(marked) == 2 and marked[1] == marked[0] + 1:
                inner, outer = group[marked[0]][2], group[marked[1]][2]
                plan.update(pocket_wires(inner, outer, others, inner.y + step * (marked[0] + 1),
                                         step))
        if plan:
            plans.append(plan)

    for members in cells.values():
        members.sort(key=lambda member: member[1].y)
        far_ys = [member[2].y for member in members]
        if far_ys != sorted(far_ys):
            continue
        down = all(far.y >= near.y for _, near, far in members)
        plan = {}
        for rank, (wire, lead, pad) in enumerate(members):
            # Going down, the top lead turns furthest out; going up, the bottom one does.
            column = lead.x + GRID * ((len(members) - rank) if down else (rank + 1))
            plan[wire.index] = (wire, [(lead.x, lead.y), (column, lead.y), (column, pad.y),
                                       (pad.x, pad.y)])
        plans.append(plan)

    fixed = {}
    taken = {}                  # every inner point of the runs laid out so far: how they pass it

    def free(point, way):
        """Whether a run may pass a point, level ('h'), upright ('v') or turning there ('t'):
        clear of parts, lettering and pins, and of the runs laid out before, but for one it
        crosses straight over at a right angle, as the router lets two wires cross."""
        if router.blocked[point] or point in router.anchors:
            return False
        other = taken.get(point)
        return other is None or (way != "t" and other != "t" and way != other)

    def lay(plan):
        """Keep a plan whose runs are all clear: of parts, lettering, pins and the runs laid
        out before it, which they may only cross."""
        laid = {}
        for index, (wire, corners) in plan.items():
            # From the wire's start to its end, as the router would have it.
            if (wire.start.x, wire.start.y) != corners[0]:
                corners = list(reversed(corners))
            points = lane_points(router, corners)
            if not all(free(point, way) for point, way in passes(points)):
                return
            laid[index] = points
        fixed.update(laid)
        for points in laid.values():
            for point, way in passes(points):
                taken[point] = "t" if point in taken else way      # a crossing: closed now

    for plan in plans:
        lay(plan)
    # The ribbon first, then the SDP810's lead, which joins its cores at the plug.
    for ref, sketch in bench.sketches.items():
        if sketch.kind == "imu":
            plan = ribbon_lead(bench, router, ref, taken)
            if plan:
                lay(plan)
    for ref, sketch in bench.sketches.items():
        if sketch.kind == "sdp810":
            plan = joint_lead(bench, router, ref, free, fixed)
            if plan:
                lay(plan)
    for ref, sketch in bench.sketches.items():
        if sketch.kind == "display":
            fixed.update(header_wiring(bench, router, ref))
    return fixed


def header_wiring(bench, router, ref):
    """The wires soldered at a display's header, laid out rather than routed: they run in the
    strip behind the header, which is closed to every other wire, so they are laid out
    through it here.

    A wire from a pin to a part soldered in the strip leaves the pin along the header, one
    lane towards the part, between two pins' rows, then runs straight back to the part's
    lead. A strap from one pin to another leaves each pin on the side away from the other and
    runs round everything between them, three lanes deeper than the deepest part. Nested so,
    none crosses another, and none crosses a jumper, which leaves its pin over the edge.
    Returns each wire's path, or nothing when a wire does not sit this way (an end elsewhere,
    two wires on one lane, a wire over lettering); the router then has them."""
    g = GRID
    sketch = bench.sketches[ref]
    keepouts = sketch.keepouts
    if not keepouts:
        return {}
    strip = keepouts[0]
    # The header's direction (towards pin 1) and the way into the board, one lane each.
    ax, ay = (int(round(value)) for value in sketch.frame.vector(g, 0))
    ix, iy = (int(round(value)) for value in sketch.frame.vector(0, -g))
    origin = sketch.pads[edge_pads(bench.parts[ref], 0)[0]]

    def lanes(pad):
        """A pad's place in lanes: along the header from pin 1, and its depth into the board."""
        dx, dy = pad.x - origin.x, pad.y - origin.y
        return (dx * ax + dy * ay) // (g * g), (dx * ix + dy * iy) // (g * g)

    def point(along, depth):
        return (origin.x + along * ax + depth * ix, origin.y + along * ay + depth * iy)

    # The parts in the strip: every one of their pads inside it.
    def inside(pad):
        return strip[0] <= pad.x <= strip[2] and strip[1] <= pad.y <= strip[3]

    members = {ref}
    for other, other_sketch in bench.sketches.items():
        pads = other_sketch.all_pads()
        if other != ref and pads and all(inside(pad) for pad in pads):
            members.add(other)
    wires = [wire for wire in bench.wires
             if wire.start.ref in members and wire.end.ref in members]
    deepest = max([lanes(pad)[1] for other in members if other != ref
                   for pad in bench.sketches[other].all_pads()] + [0])
    plans = {}
    for wire in wires:
        ends = [wire.start, wire.end]
        on_header = [pad for pad in ends if pad.ref == ref]
        if len(on_header) == 2:
            # A strap: from the pin further along to the other, round the outside.
            near, far = sorted(on_header, key=lambda pad: lanes(pad)[0])
            low, high = lanes(near)[0], lanes(far)[0]
            depth = deepest + 3
            corners = [(near.x, near.y), point(low - 1, 0), point(low - 1, depth),
                       point(high + 1, depth), point(high + 1, 0), (far.x, far.y)]
            if (wire.start.x, wire.start.y) != corners[0]:
                corners.reverse()
        elif len(on_header) == 1:
            pin = on_header[0]
            lead = wire.end if wire.start is pin else wire.start
            along, _ = lanes(pin)
            lead_along, lead_depth = lanes(lead)
            if lead_along == along:
                return {}
            step = 1 if lead_along > along else -1
            corners = [(pin.x, pin.y), point(along + step, 0), point(along + step, lead_depth),
                       (lead.x, lead.y)]
            if wire.start is not pin:
                corners.reverse()
        else:
            return {}
        corners = [corner for k, corner in enumerate(corners) if k == 0 or corner != corners[k - 1]]
        plans[wire.index] = lane_points(router, corners)
    # Every inner point the plans' own, none on a pin or under lettering.
    seen = set()
    letters = [rect for other in members for rect in bench.sketches[other].letters]
    for path in plans.values():
        for here in path[1:-1]:
            x, y = router.point(here)
            if here in seen or here in router.anchors or any(
                    rect[0] - 2 <= x <= rect[2] + 2 and rect[1] - 2 <= y <= rect[3] + 2
                    for rect in letters):
                return {}
            seen.add(here)
    return plans


def passes(points):
    """Each inner point of a run of grid points, with how the run passes it: 'h' level, 'v'
    upright, 't' where it turns."""
    marks = []
    for k in range(1, len(points) - 1):
        incoming, outgoing = heading(points[k - 1], points[k]), heading(points[k], points[k + 1])
        if incoming != outgoing:
            marks.append((points[k], "t"))
        else:
            marks.append((points[k], "h" if incoming % 2 else "v"))
    return marks


def lane_points(router, corners):
    """The grid points a polyline of straight runs between corners passes, in order."""
    points = []
    for (x0, y0), (x1, y1) in segments_of(corners):
        count = (abs(x1 - x0) + abs(y1 - y0)) // GRID
        for k in range(count):
            points.append(router.index(x0 + (x1 - x0) * k // max(count, 1),
                                       y0 + (y1 - y0) * k // max(count, 1)))
    points.append(router.index(*corners[-1]))
    # A corner on a corner (a zero-length segment) would repeat a point.
    return [point for k, point in enumerate(points) if k == 0 or point != points[k - 1]]


def crossings_between(first, second):
    """How often two polylines of level and upright runs cross, inside a run of each."""
    total = 0
    for a, b in segments_of(first):
        for c, d in segments_of(second):
            if a[1] == b[1] and c[0] == d[0]:
                level, upright = (a, b), (c, d)
            elif a[0] == b[0] and c[1] == d[1]:
                level, upright = (c, d), (a, b)
            else:
                continue
            x, y = upright[0][0], level[0][1]
            if (min(level[0][0], level[1][0]) < x < max(level[0][0], level[1][0]) and
                    min(upright[0][1], upright[1][1]) < y < max(upright[0][1], upright[1][1])):
                total += 1
    return total


def ribbon_lead(bench, router, ref, taken):
    """A module's flat lead into its socket (the vibration sensor's ribbon), laid out as the
    cable it is, as a plan lead_paths keeps, or None to leave its wires to the router.

    The pads face the socket across the cage's opening. The ribbon runs as one flat bundle,
    its cores in the socket's order, top to bottom; at each end every core leaves the bundle
    in a column of its own, the module's end just clear of its pads and the socket's just
    clear of its lettering. A core soldered to a pad out of the bundle's order has to cross
    others to reach it, as the cores do on the real module; of every order of the columns,
    the one whose cores cross fewest is kept. The bundle takes the first lanes clear between
    the module and the socket: from the module's top pad down, or, for a module below the
    socket, from just under the socket's lowest pin down towards the module."""
    g = GRID
    members = []
    for wire in bench.wires:
        if ref not in (wire.start.ref, wire.end.ref):
            continue
        pad, pin = (wire.start, wire.end) if wire.start.ref == ref else (wire.end, wire.start)
        socket = bench.sketches[pin.ref]
        if socket.kind != "socket" or pad.side != "E" or pin.side != "W" or pin.x <= pad.x:
            return None
        members.append((wire, pad, pin))
    if not members or len({pin.ref for _, _, pin in members}) != 1:
        return None
    socket = bench.sketches[members[0][2].ref]
    count = len(members)
    # The bundle's order is the socket's, top to bottom.
    members.sort(key=lambda member: member[2].y)
    pad_x = members[0][1].x
    nearest = min([socket.frame.x - g] + [box[0] - 5 for box in socket.captions])
    nearest = int(nearest // g) * g

    def best(order_count, build):
        """The column order whose wires cross least, of every order; the first on a tie."""
        chosen = None
        for order in itertools.permutations(range(order_count)):
            routes = build(order)
            crossed = sum(crossings_between(routes[i], routes[j])
                          for i in range(len(routes)) for j in range(i + 1, len(routes)))
            if chosen is None or crossed < chosen[0]:
                chosen = (crossed, order)
        return chosen[1]

    top_pad = min(pad.y for _, pad, _ in members)
    lowest_pin = max(pin.y for _, _, pin in members)
    if top_pad <= lowest_pin:
        # The module level with the socket or above it: the first lanes clear from the top pad
        # down towards the socket's lowest pin.
        tops = range(top_pad, lowest_pin + g, g)
    else:
        # The module below the socket: the first lanes clear from just under the socket's
        # lowest pin down towards the pads, so that the bundle runs at the socket's level and
        # whatever leaves the cage between the two, the phase leads, passes under it rather
        # than across it. The last top tried keeps the bundle's bottom lane, top + (count - 1)
        # lanes, one lane above the top pad, so that every core climbs from its pad to its lane.
        tops = range(lowest_pin + g, top_pad - count * g + g, g)
    for top in tops:
        lanes = [top + k * g for k in range(count)]
        # The module's end: wire k leaves its pad, turns at column first[k], meets lane k.
        first = best(count, lambda order: [
            [(pad.x, pad.y), (pad_x + (order[k] + 1) * g, pad.y),
             (pad_x + (order[k] + 1) * g, lanes[k]), (pad_x + (count + 1) * g, lanes[k])]
            for k, (_, pad, _) in enumerate(members)])
        # The socket's end: wire k leaves lane k at column last[k] and runs in to its pin.
        last = best(count, lambda order: [
            [(nearest - count * g, lanes[k]), (nearest - order[k] * g, lanes[k]),
             (nearest - order[k] * g, pin.y), (pin.x, pin.y)]
            for k, (_, _, pin) in enumerate(members)])
        routes = []
        for k, (wire, pad, pin) in enumerate(members):
            column_in = pad_x + (first[k] + 1) * g
            column_out = nearest - last[k] * g
            routes.append([(pad.x, pad.y), (column_in, pad.y), (column_in, lanes[k]),
                           (column_out, lanes[k]), (column_out, pin.y), (pin.x, pin.y)])
        if all(not any(router.blocked[point] or point in router.anchors or point in taken
                       for point in lane_points(router, route)[1:-1]) for route in routes):
            return {wire.index: (wire, route) for (wire, _, _), route in zip(members, routes)}
    return None


def joint_lead(bench, router, ref, free, fixed):
    """A part's lead into a socket whose pins another cable's cores reach already, laid out as
    a plan lead_paths keeps, or None to leave it to the router: the SDP810's, which joins the
    ribbon's cores (ribbon_lead) behind the tower's I2C plug.

    The SDP810 stands barbs up, so its pins face down: its cores drop side by side and turn
    towards the perfboard below it, the pin furthest along turning first, so that none
    crosses another, and run along the first lanes clear. A part soldered across two of the
    pins (its lamp) lies in a pocket between their cores: the cores after the first of the two
    turn a lane clear below it, so that its wires, which pocket_wires lays out, reach both pins
    without crossing a core.
    Before the socket each core turns, in a column of its own, to the lane just above or just
    below its pin, which the core arriving level with the pin leaves free, and steps in to the
    pin along the plug's face. Two cables joined pin by pin must cross: of every choice of
    columns and sides, the one whose cores cross least, the runs laid out before (fixed) and
    each other, is kept, then the shortest."""
    g = GRID
    members = []
    others = {}                 # a pin's other wires, to a part across two cores: a lamp
    for wire in bench.wires:
        if ref not in (wire.start.ref, wire.end.ref):
            continue
        pad, pin = (wire.start, wire.end) if wire.start.ref == ref else (wire.end, wire.start)
        if bench.sketches[pin.ref].kind != "socket":
            others.setdefault(pad.name, []).append(wire)
            continue
        if pad.side != "S" or pin.side != "W" or pin.x <= pad.x:
            return None
        members.append((wire, pad, pin))
    if not members or len({pin.ref for _, _, pin in members}) != 1:
        return None
    # From the pin furthest along towards the socket: it turns first and highest below the
    # part, and so is the innermost as far as the columns.
    members.sort(key=lambda member: -member[1].x)
    count = len(members)
    row = max(pad.y for _, pad, _ in members)
    face = members[0][2].x
    # The pocket: the cores after the first pin with other wires turn no higher than the
    # first lane clear below everything those wires reach, lettering included.
    inner = min([k for k, (_, pad, _) in enumerate(members) if pad.name in others] + [count])
    across = {end.ref for wires in others.values() for wire in wires
              for end in (wire.start, wire.end) if end.ref != ref}
    floor = max([row] + [rect[3] for other in across for rect in covered(bench.sketches[other])])
    floor = (int(floor + 4) // g + 1) * g
    laid = [simplify([router.point(point) for point in path]) for path in fixed.values()]

    def apart(first, second):
        """Two leads' points, each with how it passes them: apart unless they meet other than
        crossing straight over each other."""
        return not any(way == "t" or second[point] == "t" or way == second[point]
                       for point, way in first.items() if point in second)

    for top in range(row + g, row + 30 * g, g):
        rows = [top + k * g if k <= inner else max(top + k * g, floor + (k - inner - 1) * g)
                for k in range(count)]
        # Each lead's way for each column and side, if it is clear: its corners, its inner
        # points with how it passes each, and how often it crosses what is laid out already.
        ways = {}
        for k, (_, pad, pin) in enumerate(members):
            head = [(pad.x, pad.y), (pad.x, rows[k])]
            for column in range(face - g, face - 16 * g, -g):
                for side in (g, -g):
                    corners = head + [(column, head[-1][1]), (column, pin.y + side),
                                      (face, pin.y + side), (face, pin.y)]
                    marks = passes(lane_points(router, corners))
                    if not all(free(point, way) for point, way in marks):
                        continue
                    crossed = sum(crossings_between(corners, other) for other in laid)
                    ways[(k, column, side)] = (corners, dict(marks), crossed)
        # Every lead's ways, the cheapest first, tried together depth first: a choice that
        # already costs as much as the best whole one found is dropped.
        options = [sorted((way for key, way in ways.items() if key[0] == k),
                          key=lambda way: (way[2], len(way[1]), way[0]))
                   for k in range(count)]
        best = []

        def search(chosen, crossed, length):
            if best and (crossed, length) >= best[0]:
                return
            if len(chosen) == count:
                best[:] = [(crossed, length), [way[0] for way in chosen]]
                return
            for way in options[len(chosen)]:
                if all(apart(way[1], other[1]) for other in chosen):
                    extra = sum(crossings_between(way[0], other[0]) for other in chosen)
                    search(chosen + [way], crossed + way[2] + extra, length + len(way[1]))

        search([], 0, 0)
        if best:
            plan = {wire.index: (wire, corners)
                    for (wire, _, _), corners in zip(members, best[1])}
            if inner + 1 < count and members[inner + 1][1].name in others:
                plan.update(pocket_wires(members[inner][1], members[inner + 1][1], others,
                                         rows[inner], g))
            return plan
    return None


def pocket_wires(inner, outer, others, lane, step):
    """The wires from two neighbouring pins of a lead to a part soldered across them, a lamp,
    laid out in the pocket the lead leaves beyond the inner pin's core, whose lane is given,
    as runs for a plan lead_paths keeps: nothing unless each pin has one such wire and the
    two are three lanes apart or more. Each wire leaves its pin sideways into the gap between
    the two, runs out along the gap to the pocket, the inner pin's a lane before the outer's,
    along the pocket to its part's pad's column, and on to that pad: so the two never cross,
    and cross the inner core only where their part lies beyond it."""
    if abs(inner.x - outer.x) < 3 * GRID:
        return {}
    side = GRID if inner.x > outer.x else -GRID         # from the outer pin towards the inner
    plan = {}
    for depth, (pin, gap) in enumerate(((inner, inner.x - side), (outer, outer.x + side))):
        wires = others.get(pin.name, [])
        if len(wires) != 1:
            return {}
        wire = wires[0]
        pad = wire.end if wire.start is pin else wire.start
        row = lane + step * (depth + 1)
        corners = [(pin.x, pin.y), (gap, pin.y), (gap, row), (pad.x, row), (pad.x, pad.y)]
        corners = [corner for k, corner in enumerate(corners) if k == 0 or corner != corners[k - 1]]
        plan[wire.index] = (wire, corners)
    return plan


def route_all(router, order, fixed):
    """Route the wires in one order, around the leads laid out already, then improve: the
    most crossed wires are routed again with all the others in place, and a cable that
    crosses itself is routed again in other orders of its wires. Returns the score, the
    crossings, the bends, the wires that found no clean way, and each wire's polyline."""
    router.reset()
    problems = []
    routes = {}
    paths = {}
    for index, path in fixed.items():
        router.commit(index, path)
        routes[index] = simplify([router.point(point) for point in path])
    for wire in order:
        start = router.index(wire.start.x, wire.start.y)
        goal = router.index(wire.end.x, wire.end.y)
        path = router.route(wire.index, start, goal, strict=True)
        if path is None:
            path = router.route(wire.index, start, goal, strict=False)
            problems.append(f"{wire.start_text} - {wire.end_text} (line {wire.line}) shares a lane")
        if path is None:
            problems.append(f"{wire.start_text} - {wire.end_text} (line {wire.line}) found no way")
            routes[wire.index] = [(wire.start.x, wire.start.y), (wire.end.x, wire.start.y),
                                  (wire.end.x, wire.end.y)]
            continue
        router.commit(wire.index, path)
        paths[wire.index] = path
    # Rip up and reroute: a wire routed early could not see the ones routed after it.
    # Route the most crossed wires again with every other wire in place, and keep the
    # new way only where it crosses fewer.
    for _ in range(3):
        worst = sorted(paths, key=lambda index: -router.crossings_of(index, paths[index]))
        improved = False
        for index in worst[:24]:
            old = paths[index]
            before = router.crossings_of(index, old)
            if before == 0:
                break
            router.uncommit(index, old)
            new = router.route(index, old[0], old[-1], strict=True)
            if new is None:
                router.commit(index, old)
                continue
            router.commit(index, new)
            if router.crossings_of(index, new) < before:
                paths[index] = new
                improved = True
            else:
                router.uncommit(index, new)
                router.commit(index, old)
        if not improved:
            break
    # A cable of two to four wires that crosses itself was routed in an unlucky order:
    # each wire took a lane the next one needed. Route its wires again in every order,
    # every other wire in place, and keep the order whose wires cross the fewest.
    members_of = {}
    for index in paths:
        members_of.setdefault(router.cables[index], []).append(index)
    for members in members_of.values():
        if not 2 <= len(members) <= 4 or not router.crosses_itself(members, paths):
            continue

        def crossed(chosen):
            return (sum(router.crossings_of(index, chosen[index]) for index in members),
                    sum(len(chosen[index]) for index in members))

        best_paths = {index: paths[index] for index in members}
        best_score = crossed(best_paths)
        for index in members:
            router.uncommit(index, paths[index])
        for turn in itertools.permutations(members):
            trial = {}
            for index in turn:
                path = router.route(index, paths[index][0], paths[index][-1], strict=True)
                if path is None:
                    break
                router.commit(index, path)
                trial[index] = path
            if len(trial) == len(members) and crossed(trial) < best_score:
                best_score, best_paths = crossed(trial), dict(trial)
            for index, path in trial.items():
                router.uncommit(index, path)
        for index in members:
            router.commit(index, best_paths[index])
            paths[index] = best_paths[index]
    # A larger cable that crosses itself has too many orders to try them all: route its
    # wires again shortest first, then longest first, every other wire in place, and keep
    # whichever crosses the fewest.
    for members in members_of.values():
        if len(members) < 5 or not router.crosses_itself(members, paths):
            continue

        def span(index):
            start, goal = router.point(paths[index][0]), router.point(paths[index][-1])
            return abs(start[0] - goal[0]) + abs(start[1] - goal[1])

        def crossed(chosen):
            return (sum(router.crossings_of(index, chosen[index]) for index in members),
                    sum(len(chosen[index]) for index in members))

        best_paths = {index: paths[index] for index in members}
        best_score = crossed(best_paths)
        ends = {index: (paths[index][0], paths[index][-1]) for index in members}
        for index in members:
            router.uncommit(index, paths[index])
        shortest = sorted(members, key=span)
        for turn in (shortest, list(reversed(shortest))):
            trial = {}
            for index in turn:
                path = router.route(index, ends[index][0], ends[index][1], strict=True)
                if path is None:
                    break
                router.commit(index, path)
                trial[index] = path
            if len(trial) == len(members) and crossed(trial) < best_score:
                best_score, best_paths = crossed(trial), dict(trial)
            for index, path in trial.items():
                router.uncommit(index, path)
        for index in members:
            router.commit(index, best_paths[index])
            paths[index] = best_paths[index]
    for index, path in paths.items():
        routes[index] = simplify([router.point(point) for point in path])
    bends = sum(len(points) - 2 for points in routes.values())
    cells = sum(abs(b[0] - a[0]) + abs(b[1] - a[1]) for points in routes.values()
                for a, b in segments_of(points)) / GRID
    crossings = router.crossings()
    score = 5000 * len(problems) + 30 * crossings + 4 * bends + cells
    return score, crossings, bends, problems, routes


def main():
    # The repository's root is the folder above this script's own, whatever the current folder.
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("pinmap", nargs="?", default=os.path.join(root, "doc", "pinmap.md"))
    parser.add_argument("folder", nargs="?", default=None,
                        help="the folder to write the drawings in (default: the page's own)")
    arguments = parser.parse_args()
    folder = arguments.folder or os.path.dirname(os.path.abspath(arguments.pinmap))
    global PAGE
    PAGE = os.path.basename(arguments.pinmap)

    bench = Bench(arguments.pinmap)
    name, tried, crossings, bends, problems = bench.route()
    print(f"routing: kept '{name}' of {tried} orders: {crossings} crossings, {bends} bends")
    trouble = problems + bench.checks()
    for file_name, lines, caption in bench.drawings():
        path = os.path.join(folder, file_name)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("\n".join(lines) + "\n")
        # Named from the repository's root when it is inside it, whatever the current folder.
        shown = os.path.abspath(path)
        if shown.startswith(root + os.sep):
            shown = os.path.relpath(shown, root)
        print(f"wrote {shown}: {caption.split(' Drawn by')[0]}")
    for section in bench.sections_without_drawing():
        print(f'no drawing for "## {section}": the section embeds none')
    if bench.unwired:
        print("not drawn, having no wire: " + ", ".join(bench.unwired))
    for line in trouble:
        print("warning: " + line)


if __name__ == "__main__":
    main()
