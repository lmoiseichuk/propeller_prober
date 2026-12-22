#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Check a propeller's STL file before it is printed and spun on the stand.

    uv run --locked --python 3.13 tools/propeller_check.py propellers/standard_3fins_100mm.stl
    uv run --locked --python 3.13 tools/propeller_check.py propellers/*.stl

A propeller drawn elsewhere is a claim until it is measured. For each file, ASCII or binary, this
prints what the stand needs to know about the propeller it draws, and a verdict: fit to print and
spin as it is, or what to change first -- the bore, the hub, the direction, the balance -- and what
to type at setup. Lengths are in millimetres, as the file's numbers are taken to be (an STL file
has no unit); the stand's own sizes come from tools/stand.py, so that they are never typed twice.

1. **The surface**: every corner joined to its copies in the triangles that share it, and every
   edge counted. A closed surface has each edge shared by two triangles that run it opposite ways;
   one with open edges or a triangle turned over has no clear inside, and its volume, mass and
   balance are not to be trusted. Edges four triangles share, where parts touch along a line, are
   said and do no harm.
2. **The axis**, from the hub's bore, never from the box round the model: an uneven or three-blade
   propeller is not centred on its box. The first guess is the solid's thinnest direction, as a
   propeller is flat, then the next thinnest; the triangles whose normals lie square to the guess
   are grouped by the edges they share, and each group seen along its own axis, the direction its
   normals are all square to. The bore is the group whose corners lie on a circle, whose triangles
   face that circle's centre (a hub's outside and a blade's edge face out), and which goes round
   the turn: the one nearest the centre of mass when there are several holes. The axis is then
   the bore's own, through its circle's centre, and the bore is found again along it. **Its top**
   is the bore's end towards the model's +Z (+Y when the axis lies square to Z, +X when it lies
   along X): a name for one face, not yet which face goes up.
3. **The bore and the hub** (stand.md, "The propeller mount": a bore to the M5 thread, flat
   parallel faces, about 6 mm thick): the bore's diameter from a circle fitted to its corners, and
   across its flats, the narrowest the thread must pass, against the thread's 5.0 mm less the
   0.1 mm a printed hole loses, as measured on the first prints; the hub's thickness at the bore,
   between its two flat ends, beyond a chamfer at the bore's mouth if it has one, against the thread
   the adapter leaves above its flange for the washer and the lock nut; and how far round the bore
   each of those ends is flat and square to the axis. A wider hole on the bore's line, a recess for
   the nut or a washer, is said, and the narrowest hole there is the bore: the thread passes them all.
4. **The tip diameter** about that axis, against the stand's largest propeller and the microphone
   in the propeller's plane (stand.md, "The cage"), and **the blades**: the pieces the solid falls
   into beyond a radius, at 30 % to 90 % of the tip's, the number found at the most radii. A loop
   blade, a toroidal one, whose two arms join at its tip is one piece; loops that cross one another
   nearer the hub join there and part further out. Where every radius finds one piece, a band
   joining the tips holds the blades together, and each radius's closed curves are counted instead.
5. **Each blade's pitch angle** at 50, 75 and 90 % of the tip radius: the solid's section on the
   cylinder of that radius, unrolled flat, each closed curve a blade's section (a loop blade's two
   arms are two, and near its tip the curve follows its bend); its chord, the line between its two
   points farthest apart, and the chord's slope going counter-clockwise seen from the top, positive
   when it climbs, with the pitch it makes, 2π r tan(angle). **The direction it pulls** follows
   from that sign: a blade whose counter-clockwise edge is the higher, turned counter-clockwise,
   meets the air with its leading edge raised and drives it down, so that it pulls towards its
   top; turned the other way, it pushes. A second, independent look must agree: the air's push on
   the whole surface spinning, by Newton's impact model. Turned over, a propeller keeps its hand,
   as a screw's thread does, so the motor's direction, not the face that is up, decides whether it
   pulls. The face matters to how well it does so: **which face goes up** is read from the
   sections' shape -- the thicker end of a section should lead, and its mean line should bulge
   towards the side it pulls to -- where the sections show either; even sections show neither.
6. **The volume and the mass**, solid, in PLA (1.24 g/cm³) and PETG (1.27 g/cm³): infill and
   walls make a print lighter, and a print's mass is the scale's. **The static imbalance**: the
   centre of mass's distance from the axis times the mass, in g·mm, and the force it shakes the
   stand with once a turn, F = m e ω², in grams-force at 10,000 and 20,000 RPM and at the
   propeller's own strength limit, against the cell's 100 g rating. A model whose force there passes
   10 % of the rating is to be balanced before it is printed: a choice, which a 3 g, 100 mm
   propeller reaches 0.014 mm off the axis, less than a printed bore's play on the thread, so that
   the model adds little to what mounting any print brings. **The strength limit**: readme.md's
   ("Printed-propeller strength"), the setup's arithmetic, from the tip diameter measured here.

The verdict lists every change, notes, and the setup's fields to type: `diameter_mm`, rounded up
so that the limit errs low, `blades` and `direction`. Exit status: 0 when every file is fit to
print and spin as it is, 1 when one needs a change or could not be read or checked, 2 for a
command-line mistake, a Python without numpy among them; the last line says it in words, and its
output is UTF-8 on any system.

numpy, as the analyzer uses it, besides Python's standard library: run it through uv as above.
"""

import argparse
import io
import math
import sys
from pathlib import Path


def run_through_uv(why):
    """**Run by a Python that cannot run the check**, as the computer's own `python3` without
    numpy: what to type instead, in place of Python's traceback, and exit status 2, a command-line
    mistake, as the analyzer does. Only the standard library here: it runs before numpy is
    imported."""
    print(f"{why}, so it cannot run the check. Run it through uv, which brings its own Python and "
          "libraries, in the repository's folder:\n"
          "    uv run --locked --python 3.13 tools/propeller_check.py <propeller.stl> ...\n"
          "exit status 2: a command-line mistake: the check runs through uv, as the analyzer does",
          file=sys.stderr)
    sys.exit(2)


# Run as a program by a Python without numpy: said in words. Imported, as by the tests, the error is
# raised as it is.
try:
    import numpy
except ImportError as missing:
    if __name__ != "__main__":
        raise
    run_through_uv(f"{missing.name or 'numpy'} is not installed for this Python, {sys.executable}")

# The stand's sizes, from tools/stand.py beside this file: Python puts a program's own folder first
# on its path, so that it loads wherever the check is run from; imported, it draws nothing.
import stand  # noqa: E402


# ============================================================== parameters

#: A printed hole comes out about this much smaller than drawn, in mm: measured on the first prints,
#: whose 5.0 mm bores came out too small for the M5 thread by about 0.1 mm.
PRINT_SHRINK = 0.1

#: Lengths compared with a limit may pass it by this much, in mm: a few micrometres, below any
#: print's precision, so that a size drawn to the limit passes whatever its last digit.
TOLERANCE = 0.005

#: The washer under the lock nut, mm thick (tools/stand.py's NUT: the lock nut over a 0.5 mm washer).
WASHER = 0.5

#: The thread the adapter leaves above its flange, for the hub, the washer and the nut: its length
#: from the collet's end, less the collet and the flange (tools/stand.py; the length a retailer's
#: figure, so measure the adapter used).
THREAD_ABOVE_FLANGE = stand.ADAPTER_LENGTH - stand.COLLET[0] - stand.FLANGE[0]

#: The thickest hub at the bore that leaves the whole lock nut on the thread.
THICKEST_HUB = THREAD_ABOVE_FLANGE - WASHER - stand.NUT[0]

#: Round the bore, a ring this wide (mm) must be flat and square to the axis for the hub to sit
#: square on the flange, and the washer on the hub.
FLAT_RING = 1.0

#: A hub's end is flat where its triangles face out along the axis, the way that end does, and lie
#: within this distance (mm) of the bore's end: a triangle whose corners all lie that close to one
#: height lies square to the axis.
FLAT_HEIGHT = 0.01

#: A bore's mouth may be chamfered or rounded: the hub's end is then the flat face nearest the bore's
#: wall's end, no more than this far (mm) beyond it, and its flat ring starts where that face does.
CHAMFER_REACH = 1.5

#: Solid densities, g/cm³: PLA as readme.md and the setup take it; PETG.
DENSITIES = (("PLA", 1.24), ("PETG", 1.27))

#: The strength limit's numbers (readme.md, "Printed-propeller strength"; the firmware's
#: crates/experiment/src/strength.rs): PLA's strength across its layers, in MPa, its density, and
#: the safety factor on the root's stress.
PLA_LAYER_STRENGTH = 15.0
PLA_DENSITY = 1.24
SAFETY_FACTOR = 4.0

#: The speeds the imbalance's force is given at, RPM, besides the strength limit.
SPEEDS = (10_000, 20_000)

#: A model needs balancing when its imbalance's force at its strength limit passes this share of
#: the cell's rating: a choice, about what a printed bore's play on the thread gives on its own.
BALANCE_SHARE = 0.10

#: Standard gravity, m/s²: a gram-force is a gram's weight.
GRAVITY = 9.80665

#: A section's chord sloping less than this, in degrees, neither pulls nor pushes to speak of.
LEAST_PITCH = 1.0

#: A section's shape says which edge should lead when the centre of its area lies this share of its
#: chord off the chord's middle, and which side it bulges to when its mean line lies this share of
#: the chord off the chord, on average.
THICK_END = 0.05
CAMBER = 0.01

#: The shares of the tip radius the blades are counted at, and those their pitch is given at.
COUNT_SHARES = tuple(round(0.30 + 0.05 * k, 2) for k in range(13))
PITCH_SHARES = (0.50, 0.75, 0.90)


# ============================================================== reading an STL file

def read_stl(path):
    """**The triangles of an STL file**, ASCII or binary, as an array of shape (count, 3, 3):
    each triangle's three corners, each corner's three coordinates, as the file holds them.

    A binary file is 80 bytes of header, a 4-byte count, then 50 bytes a triangle; an ASCII one
    starts with `solid` and gives each corner as `vertex x y z`. A binary header may start with
    `solid` too, so the size decides first: a file exactly as long as its count says is binary,
    unless it reads as ASCII text throughout. Raises ValueError, in words, for anything else."""
    data = Path(path).read_bytes()
    binary_size = None
    count = 0
    if len(data) >= 84:
        count = int.from_bytes(data[80:84], "little")
        binary_size = 84 + 50 * count
    looks_ascii = data.lstrip()[:5].lower() == b"solid" and is_text(data)
    if binary_size == len(data) and not looks_ascii:
        return read_binary(data, count)
    if looks_ascii:
        return read_ascii(data)
    raise ValueError("neither an ASCII STL file (it does not start with 'solid' and hold text alone) nor a "
                     "binary one (its size does not match the triangle count in its header)")


def is_text(data):
    """Whether the file holds text alone, as an ASCII STL file does: printable characters and white
    space, no control bytes. Bytes above 127 are let through, as UTF-8 writes a letter outside ASCII
    in a solid's name, such as a name a CAD program in another language gave it; a binary file's
    numbers hold control bytes, zero among them, all but always."""
    # bytes.translate with a table of None and bytes to delete removes every allowed byte: text
    # leaves nothing behind.
    allowed = bytes(range(32, 127)) + b"\t\n\r\f\v" + bytes(range(128, 256))
    return len(data.translate(None, allowed)) == 0


def read_binary(data, count):
    """The triangles of a binary STL file: each record a normal, three corners and two spare
    bytes, all little-endian. The stored normal is not used: the corners' order gives it."""
    record = numpy.dtype([("normal", "<f4", (3,)), ("corners", "<f4", (3, 3)), ("spare", "<u2")])
    records = numpy.frombuffer(data, dtype=record, count=count, offset=84)
    return checked(records["corners"].astype(numpy.float64))


def read_ascii(data):
    """The triangles of an ASCII STL file: every `vertex` keyword and the three numbers after it."""
    words = numpy.array(data.split())
    # A mask over the words, then the positions where it holds: numpy's way of finding every
    # `vertex` without a Python loop over millions of words.
    keyword = (words == b"vertex") | (words == b"VERTEX")
    places = numpy.nonzero(keyword)[0]
    if len(places) == 0:
        raise ValueError("an ASCII STL file with no vertex in it")
    if places[-1] + 3 >= len(words):
        raise ValueError("an ASCII STL file cut short after its last vertex")
    # Each vertex's three following words, picked out at once: an array of positions, one row a
    # vertex, indexes the words.
    numbers = words[places[:, None] + numpy.array([1, 2, 3])]
    try:
        corners = numbers.astype(numpy.float64)
    except ValueError as error:
        raise ValueError(f"an ASCII STL file with a vertex that is not three numbers ({error})") from None
    if len(corners) % 3 != 0:
        raise ValueError(f"an ASCII STL file with {len(corners)} vertices, not three to each triangle")
    return checked(corners.reshape(-1, 3, 3))


def checked(triangles):
    """The triangles, once they are known to be some and every coordinate a finite number."""
    if len(triangles) == 0:
        raise ValueError("an STL file with no triangles")
    if not numpy.isfinite(triangles).all():
        raise ValueError("an STL file with a coordinate that is not a finite number")
    return triangles


# ============================================================== the mesh

#: Corners closer than this, in millimetres, are one corner: an STL file repeats every corner in
#: each triangle that uses it, and the copies may differ in their last printed digit.
WELD = 1e-4


class Mesh:
    """**The triangles joined into a surface**: each corner once (`points`), each triangle as three
    indices into them (`faces`), its unit normal and area, its edges, and which triangles share an
    edge (`neighbours`).

    The normal follows the corners' order, counter-clockwise seen from outside, as the STL format
    defines it; the normal stored in the file is not trusted. A file whose triangles all face
    inward, which its volume shows below zero, is turned outward (`turned`)."""

    def __init__(self, triangles):
        corners = triangles.reshape(-1, 3)
        keys = numpy.round(corners / WELD).astype(numpy.int64)
        # numpy.unique on rows: each distinct key once, where it first appears, and for every
        # corner the index of its key, so that the triangles become indices into the distinct
        # points. reshape(-1) because numpy's versions differ in the shape they give it.
        _, first, inverse = numpy.unique(keys, axis=0, return_index=True, return_inverse=True)
        self.points = corners[first]
        self.faces = inverse.reshape(-1).reshape(-1, 3)
        self.turned = signed_volume(triangles) < 0
        if self.turned:
            # Two corners swapped turn a triangle over: its normal points the other way.
            triangles = triangles[:, [0, 2, 1], :]
            self.faces = self.faces[:, [0, 2, 1]]
        self.triangles = triangles
        cross = numpy.cross(triangles[:, 1] - triangles[:, 0], triangles[:, 2] - triangles[:, 0])
        length = numpy.linalg.norm(cross, axis=1)
        self.areas = length / 2
        # A triangle of no area has no direction; its normal is left at zero and its area weighs
        # nothing anywhere below.
        self.normals = numpy.zeros_like(cross)
        has_area = length > 0
        self.normals[has_area] = cross[has_area] / length[has_area, None]
        # A sliver: a triangle of no area, or one two of whose corners are one point once joined.
        repeated = ((self.faces[:, 0] == self.faces[:, 1]) | (self.faces[:, 1] == self.faces[:, 2])
                    | (self.faces[:, 2] == self.faces[:, 0]))
        self.slivers = int(numpy.count_nonzero(~has_area | repeated))
        table = edge_table(self.faces, len(self.points))
        self.edges, self.edge_of_face, self.open_edges, self.crowded_edges, self.misturned_edges = table
        self.neighbours = shared_edge_pairs(self.edge_of_face)


def signed_volume(triangles):
    """The volume a closed surface encloses, by the divergence theorem: the sum of the signed
    tetrahedra from a point to each triangle, below zero when the triangles face inward."""
    origin = triangles.reshape(-1, 3).mean(axis=0)
    a, b, c = (triangles[:, k] - origin for k in range(3))
    # numpy.einsum("ij,ij->i") is a row-by-row dot product: a · (b × c) for every triangle at once.
    return float(numpy.einsum("ij,ij->i", a, numpy.cross(b, c)).sum() / 6)


def edge_table(faces, point_count):
    """**Every edge of the surface** once, as a pair of point indices, the lower first; for each
    triangle its three edges' indices into that list (edge k from corner k to corner k + 1); and
    the counts that say whether the surface is closed: edges only one triangle uses (open), edges
    more than two share (crowded: parts touching along a line), and edges two triangles run the same
    way (one of them turned over). A closed surface round a solid has only the second, if any. An
    edge whose two ends are one point, a sliver triangle's, is no edge and is not counted."""
    starts = faces.reshape(-1)
    ends = faces[:, [1, 2, 0]].reshape(-1)
    real = starts != ends
    low = numpy.minimum(starts, ends)
    high = numpy.maximum(starts, ends)
    # One integer per edge, the pair (low, high) packed, so that numpy.unique can count them.
    keys = low.astype(numpy.int64) * point_count + high
    unique, inverse, counts = numpy.unique(keys, return_inverse=True, return_counts=True)
    inverse = inverse.reshape(-1)
    edges = numpy.stack((unique // point_count, unique % point_count), axis=1)
    # Run from its lower point to its higher, an edge counts +1, the other way -1: two triangles
    # that share it run it opposite ways, and their sum is 0.
    way = numpy.where(starts < ends, 1, -1)
    sums = numpy.zeros(len(unique), dtype=numpy.int64)
    numpy.add.at(sums, inverse, way)
    counted = numpy.zeros(len(unique), dtype=bool)
    counted[inverse[real]] = True
    open_edges = int(numpy.count_nonzero(counted & (counts == 1)))
    crowded_edges = int(numpy.count_nonzero(counted & (counts > 2)))
    misturned_edges = int(numpy.count_nonzero(counted & (counts == 2) & (sums != 0)))
    return edges, inverse.reshape(-1, 3), open_edges, crowded_edges, misturned_edges


def shared_edge_pairs(edge_of_face):
    """Pairs of triangles that share an edge, as an array of shape (count, 2): the triangles of
    each edge, sorted by edge, each joined to the next."""
    edge = edge_of_face.reshape(-1)
    face = numpy.repeat(numpy.arange(len(edge_of_face)), 3)
    order = numpy.argsort(edge, kind="stable")
    edge = edge[order]
    face = face[order]
    same = numpy.nonzero(edge[1:] == edge[:-1])[0]
    return numpy.stack((face[same], face[same + 1]), axis=1)


def components(count, pairs):
    """**Which group each of `count` items falls in**, where each of `pairs` joins two items: a
    label per item, the smallest index in its group.

    Each round hooks every group onto the smallest group it is joined to, then lets every item jump
    to its group's root until none moves; rounds go on until both items of every pair have one
    label. This keeps the work in numpy, where a loop over hundreds of thousands of triangles in
    Python would be slow, and a few rounds are enough even for long chains, as each jump halves the
    way to the root."""
    labels = numpy.arange(count)
    if len(pairs) == 0:
        return labels
    first = pairs[:, 0]
    second = pairs[:, 1]
    while True:
        low = numpy.minimum(labels[first], labels[second])
        high = numpy.maximum(labels[first], labels[second])
        # numpy.minimum.at applies every pair, several to one root among them, where a plain
        # assignment would keep only the last.
        numpy.minimum.at(labels, high, low)
        while True:
            jumped = labels[labels]
            if numpy.array_equal(jumped, labels):
                break
            labels = jumped
        if numpy.array_equal(labels[first], labels[second]):
            return labels


def groups(labels):
    """The items of each label, as a list of index arrays: the items sorted by label, cut where it
    changes."""
    order = numpy.argsort(labels, kind="stable")
    cuts = numpy.nonzero(numpy.diff(labels[order]))[0] + 1
    return numpy.split(order, cuts)


# ============================================================== the solid

def mass_properties(triangles):
    """**The solid's volume (mm³), centre of mass and spread**, by the divergence theorem over
    signed tetrahedra from a point: each triangle with that point makes one, of volume det ÷ 6, its
    centre of mass the mean of its four corners, and its second moment det ÷ 120 × (Σ vᵢvᵢᵀ +
    (Σ vᵢ)(Σ vᵢ)ᵀ) over its three corners taken from the point. The spread is the second moment
    about the centre of mass over the volume, a 3 × 3 matrix whose least direction is the solid's
    thinnest."""
    origin = triangles.reshape(-1, 3).mean(axis=0)
    a, b, c = (triangles[:, k] - origin for k in range(3))
    determinant = numpy.einsum("ij,ij->i", a, numpy.cross(b, c))
    volume = determinant.sum() / 6
    total = a + b + c
    centre = (determinant[:, None] * total).sum(axis=0) / 24 / volume
    # numpy.einsum("i,ij,ik->jk") sums det × (row ⊗ row) over the triangles in one call.
    second = numpy.zeros((3, 3))
    for vector in (a, b, c, total):
        second += numpy.einsum("i,ij,ik->jk", determinant, vector, vector)
    spread = second / 120 / volume - numpy.outer(centre, centre)
    return float(volume), centre + origin, spread


# ============================================================== the axis, the bore and the hub

#: A triangle lies along the axis, as a bore's wall does, when its normal is this close to square
#: to the axis: the cosine of the angle between them, about 6° off square.
ACROSS = 0.1

#: A bore is a ring of such triangles: at least this many, their corners on a circle to within this
#: share of its radius, this share of their area facing the circle's centre, and round this share
#: of the turn.
BORE_FACES = 6
BORE_ROUNDNESS = 0.02
BORE_INWARD = 0.9
BORE_COVER = 0.9

#: A group's own axis, from its normals, may stray from the guess by no more than this cosine,
#: about 8°.
OWN_AXIS = 0.99

#: Pieces of a bore's wall that the file does not join are one bore when their circles agree to
#: this share of the radius.
SAME_CIRCLE = 0.05


def model_sense(direction):
    """**The direction turned to point along the model's own +Z**, or its +Y when it lies square to
    Z, or its +X when it lies along X: the convention that names the propeller's top. Returns the
    direction and the name of the model's axis it was turned by."""
    for k, name in ((2, "+Z"), (1, "+Y"), (0, "+X")):
        if abs(direction[k]) > 1e-3:
            if direction[k] > 0:
                return direction, name
            return -direction, name
    return direction, "+Z"


def frame_of(axis):
    """**Two directions square to the axis and to each other**, (u, w), with u × w = axis: u is the
    model's X, or its Y when the axis lies along X, set square to the axis. An angle is measured
    from u towards w: counter-clockwise seen from the top, the axis pointing at the viewer."""
    reference = numpy.array([1.0, 0.0, 0.0])
    if abs(reference @ axis) > 0.9:
        reference = numpy.array([0.0, 1.0, 0.0])
    u = reference - (reference @ axis) * axis
    u = u / numpy.linalg.norm(u)
    w = numpy.cross(axis, u)
    return u, w


def wrapped(angle):
    """An angle in radians brought into [-π, π)."""
    return (angle + math.pi) % (2 * math.pi) - math.pi


def cover(starts, spans, bins=360):
    """**The share of the turn some arcs cover**: each arc from its start, in radians,
    counter-clockwise by its span, under a full turn; the turn cut into `bins` equal parts.

    A count goes up where an arc starts and down after it ends, and a running sum then says how many
    arcs cover each part; the parts are laid out twice over, so that an arc past the turn's end needs
    no special case, and the two halves are added."""
    width = 2 * math.pi / bins
    starts = numpy.asarray(starts) % (2 * math.pi)
    first = numpy.floor(starts / width).astype(numpy.int64)
    last = numpy.floor((starts + numpy.asarray(spans)) / width).astype(numpy.int64)
    last = numpy.minimum(last, first + bins - 1)
    steps = numpy.zeros(2 * bins + 1, dtype=numpy.int64)
    numpy.add.at(steps, first, 1)
    numpy.add.at(steps, last + 1, -1)
    running = numpy.cumsum(steps)[:2 * bins]
    covered = (running[:bins] + running[bins:]) > 0
    return float(numpy.count_nonzero(covered)) / bins


def arcs_of(angles):
    """The arc each row spans, from angles of shape (count, corners): its start and its span, the
    short way from its first corner to the others."""
    relative = wrapped(angles - angles[:, :1])
    low = relative.min(axis=1)
    high = relative.max(axis=1)
    return angles[:, 0] + low, high - low


def fit_circle(x, y):
    """**The circle nearest some points**, by least squares on x² + y² + D x + E y + F = 0 (the
    algebraic fit, exact for points on a circle): its centre, its radius, and the points' root mean
    square distance from it."""
    middle_x = x.mean()
    middle_y = y.mean()
    dx = x - middle_x
    dy = y - middle_y
    matrix = numpy.stack((dx, dy, numpy.ones_like(dx)), axis=1)
    target = -(dx * dx + dy * dy)
    (d, e, f), *_ = numpy.linalg.lstsq(matrix, target, rcond=None)
    centre_x = -d / 2
    centre_y = -e / 2
    radius = math.sqrt(max(centre_x * centre_x + centre_y * centre_y - f, 0.0))
    distance = numpy.hypot(dx - centre_x, dy - centre_y)
    residual = float(numpy.sqrt(numpy.mean((distance - radius) ** 2)))
    return (float(centre_x + middle_x), float(centre_y + middle_y)), radius, residual


def find_bore(mesh, origin, axis):
    """**The hub's bore** along `axis`: the ring of triangles that face a common centre, nearest
    `origin` (the centre of mass), as a dictionary of its triangles (`faces`), its points, its
    circle seen along the axis from `origin` in the frame of `frame_of(axis)`, its roundness and
    how much of the turn it covers; or None when the solid has none.

    Triangles whose normals lie square to the axis are grouped by the edges they share; each group's
    corners, seen along the axis, get a circle; a group is a piece of a bore when its corners lie on
    that circle and its triangles face its centre, and pieces on one circle are joined; a bore goes
    round most of the turn."""
    u, w = frame_of(axis)
    across = (numpy.abs(mesh.normals @ axis) < ACROSS) & (mesh.areas > 0)
    chosen = numpy.nonzero(across)[0]
    if len(chosen) < BORE_FACES:
        return None
    position = numpy.full(len(mesh.faces), -1)
    position[chosen] = numpy.arange(len(chosen))
    both = across[mesh.neighbours[:, 0]] & across[mesh.neighbours[:, 1]]
    labels = components(len(chosen), position[mesh.neighbours[both]])
    pieces = []
    for group in groups(labels):
        if len(group) < BORE_FACES:
            continue
        piece = circle_piece(mesh, chosen[group], origin, axis, u, w)
        if piece is not None:
            pieces.append(piece)
    # Pieces on one circle, largest first, joined into bores.
    pieces.sort(key=lambda piece: -piece["area"])
    bores = []
    for piece in pieces:
        home = None
        for bore in bores:
            gap = math.hypot(piece["centre"][0] - bore["centre"][0], piece["centre"][1] - bore["centre"][1])
            alike = abs(piece["radius"] - bore["radius"])
            if gap <= SAME_CIRCLE * bore["radius"] and alike <= SAME_CIRCLE * bore["radius"]:
                home = bore
                break
        if home is None:
            bores.append(piece)
        else:
            home["faces"] = numpy.concatenate((home["faces"], piece["faces"]))
    holes = []
    for bore in bores:
        whole = circle_piece(mesh, bore["faces"], origin, axis, u, w, judge=False)
        if whole["cover"] >= BORE_COVER:
            holes.append(whole)
    if not holes:
        return None
    nearest = None
    for hole in holes:
        distance = math.hypot(hole["centre"][0], hole["centre"][1])
        if nearest is None or distance < nearest[0]:
            nearest = (distance, hole)
    # The thread passes every hole on the bore's line, so the narrowest of them is the bore: a wider one
    # on the same line is a recess, for the nut sunk into the hub or for a washer.
    bore = nearest[1]
    recesses = []
    for hole in holes:
        gap = math.hypot(hole["centre"][0] - nearest[1]["centre"][0], hole["centre"][1] - nearest[1]["centre"][1])
        if gap > SAME_CIRCLE * min(hole["radius"], nearest[1]["radius"]):
            continue
        if hole["radius"] < bore["radius"]:
            recesses.append(bore)
            bore = hole
        elif hole is not bore:
            recesses.append(hole)
    bore["recesses"] = recesses
    return bore


def circle_piece(mesh, faces, origin, guess, u, w, judge=True):
    """**A group of triangles seen along its own axis**: the direction its normals are all square
    to, near the guessed axis, so that a guess a few degrees off does not make a round bore look
    oval. Returns its circle, its centre given from `origin` in the guess's frame (u, w), and how
    far it is a bore's wall; with `judge`, None for a group whose axis strays from the guess, whose
    corners are not on a circle or whose triangles do not face its centre."""
    own = axis_from_bore(mesh, faces, guess)
    if judge and abs(own @ guess) < OWN_AXIS:
        return None
    own_u, own_w = frame_of(own)
    points = numpy.unique(mesh.faces[faces].reshape(-1))
    relative = mesh.points[points] - origin
    centre, radius, residual = fit_circle(relative @ own_u, relative @ own_w)
    if judge and (radius <= 0 or residual > BORE_ROUNDNESS * radius):
        return None
    corners = mesh.points[mesh.faces[faces]] - origin
    corner_x = corners @ own_u
    corner_y = corners @ own_w
    middle_x = corner_x.mean(axis=1)
    middle_y = corner_y.mean(axis=1)
    normal_x = mesh.normals[faces] @ own_u
    normal_y = mesh.normals[faces] @ own_w
    facing = normal_x * (centre[0] - middle_x) + normal_y * (centre[1] - middle_y) > 0
    area = mesh.areas[faces]
    inward = float(area[facing].sum() / area.sum())
    if judge and inward < BORE_INWARD:
        return None
    angles = numpy.arctan2(corner_y - centre[1], corner_x - centre[0])
    starts, spans = arcs_of(angles)
    across = centre[0] * own_u + centre[1] * own_w
    return {"faces": faces, "points": points, "centre": (float(across @ u), float(across @ w)), "radius": radius,
            "roundness": residual, "inward": inward, "cover": cover(starts, spans), "area": float(area.sum())}


def axis_from_bore(mesh, faces, previous):
    """**The axis a bore's wall gives**: the direction its normals are all square to, the least in
    their spread (an eigenvector of Σ area × n nᵀ), turned the way `previous` points."""
    normals = mesh.normals[faces]
    spread = numpy.einsum("i,ij,ik->jk", mesh.areas[faces], normals, normals)
    # numpy.linalg.eigh gives a symmetric matrix's eigenvalues smallest first, their vectors as
    # columns.
    _, vectors = numpy.linalg.eigh(spread)
    axis = vectors[:, 0]
    if axis @ previous < 0:
        axis = -axis
    return axis


def hub_end(mesh, along, radial, height, end, facing, bore_radius):
    """**Where one of the hub's ends is**, beyond the bore's wall's last height that way, `end`
    (`facing` +1 for the top, -1 for the bottom): the height of the nearest face square to the axis
    that faces out of that end, no more than CHAMFER_REACH beyond the wall's end, and the radius its
    flat part starts at: the bore's own, or wider where a chamfer or a rounding opens the bore's
    mouth. Returns (end, bore_radius) when no such face lies near the bore."""
    square = along * facing > 1 - 1e-6
    corners = mesh.faces[square]
    near = (radial[corners] < bore_radius + CHAMFER_REACH + FLAT_RING).any(axis=1)
    beyond = facing * (height[corners] - end)
    within = ((beyond > -FLAT_HEIGHT) & (beyond < CHAMFER_REACH + FLAT_HEIGHT)).all(axis=1)
    candidates = corners[near & within]
    if len(candidates) == 0:
        return end, bore_radius
    levels = height[candidates].mean(axis=1)
    level = float(levels[numpy.argmin(facing * (levels - end))])
    at_level = candidates[numpy.abs(levels - level) < FLAT_HEIGHT]
    return level, max(bore_radius, float(radial[at_level].min()))


def flat_radius(mesh, along, x, y, height, level, facing, inner):
    """**How far out a hub's end is flat**: the radius, in mm, out to which the triangles at
    `level` that face out of that end (`along`, each normal's share along the axis; `facing` +1 for
    the top, -1 for the bottom) cover the whole turn, sampled every 0.25 mm from the bore's edge
    `inner` and every 5° round; `inner` when they do not cover even the first ring."""
    faces = numpy.nonzero((along * facing > 0)
                          & (numpy.abs(height[mesh.faces] - level) < FLAT_HEIGHT).all(axis=1))[0]
    if len(faces) == 0:
        return inner
    corner_x = x[mesh.faces[faces]]
    corner_y = y[mesh.faces[faces]]
    angles = numpy.radians(numpy.arange(0, 360, 5))
    reached = inner
    radius = inner + 0.25
    while radius <= inner + 20:
        sample_x = radius * numpy.cos(angles)
        sample_y = radius * numpy.sin(angles)
        if not inside_any(corner_x, corner_y, sample_x, sample_y).all():
            break
        reached = radius
        radius += 0.25
    return reached


def inside_any(corner_x, corner_y, sample_x, sample_y):
    """For each sample point, whether it lies in any of the triangles: on the same side of all
    three edges, by the sign of each edge's cross product with the point (a small tolerance keeps a
    point on a shared edge inside)."""
    sides = []
    for k in range(3):
        start_x = corner_x[:, k][:, None]
        start_y = corner_y[:, k][:, None]
        end_x = corner_x[:, (k + 1) % 3][:, None]
        end_y = corner_y[:, (k + 1) % 3][:, None]
        sides.append((end_x - start_x) * (sample_y[None, :] - start_y)
                     - (end_y - start_y) * (sample_x[None, :] - start_x))
    tolerance = 1e-9
    left = (sides[0] >= -tolerance) & (sides[1] >= -tolerance) & (sides[2] >= -tolerance)
    right = (sides[0] <= tolerance) & (sides[1] <= tolerance) & (sides[2] <= tolerance)
    return (left | right).any(axis=0)


# ============================================================== the blades

def pieces_beyond(mesh, radial, radius):
    """**How many pieces the solid falls into beyond a radius**: the triangles with a corner at or
    past it, grouped by the edges they share."""
    outside = radial >= radius
    reaches = outside[mesh.faces].any(axis=1)
    chosen = numpy.nonzero(reaches)[0]
    position = numpy.full(len(mesh.faces), -1)
    position[chosen] = numpy.arange(len(chosen))
    both = reaches[mesh.neighbours[:, 0]] & reaches[mesh.neighbours[:, 1]]
    labels = components(len(chosen), position[mesh.neighbours[both]])
    return len(numpy.unique(labels))


def crossings(mesh, x, y, height, radius):
    """**Where the surface's edges cross the cylinder of `radius` about the axis.**

    Along an edge from its lower point to its higher, the distance from the axis squared is a
    quadratic in the share t of the way, A t² + B t + C, which equals radius² at its roots. An edge
    with one end inside the cylinder and one outside crosses once; one with both ends outside can dip
    inside and cross twice. Returns for each edge how many times it crosses (0, 1 or 2), and the
    crossings' places (x, y, height), crossing k of edge e at row 2 e + k."""
    low = mesh.edges[:, 0]
    high = mesh.edges[:, 1]
    x0 = x[low]
    y0 = y[low]
    dx = x[high] - x0
    dy = y[high] - y0
    a = dx * dx + dy * dy
    b = 2 * (x0 * dx + y0 * dy)
    c = x0 * x0 + y0 * y0 - radius * radius
    inside_low = c < 0
    inside_high = x[high] ** 2 + y[high] ** 2 < radius * radius
    discriminant = b * b - 4 * a * c
    root = numpy.sqrt(numpy.maximum(discriminant, 0))
    # numpy.where works out both branches everywhere: the divisor is kept off zero where an edge
    # runs along the axis, and those edges are left out below.
    divisor = numpy.where(a > 0, 2 * a, 1)
    smaller = (-b - root) / divisor
    larger = (-b + root) / divisor
    once = (inside_low != inside_high) & (a > 0)
    twice = ~inside_low & ~inside_high & (a > 0) & (discriminant > 0) & (smaller > 0) & (larger < 1)
    count = numpy.where(once, 1, 0) + numpy.where(twice, 2, 0)
    share = numpy.full((len(low), 2), numpy.nan)
    # Going out, the larger root is the one on the edge; coming in, the smaller.
    share[once, 0] = numpy.where(inside_low[once], larger[once], smaller[once])
    share[twice, 0] = smaller[twice]
    share[twice, 1] = larger[twice]
    places = numpy.full((len(low), 2, 3), numpy.nan)
    for k in (0, 1):
        t = share[:, k]
        places[:, k, 0] = x0 + t * dx
        places[:, k, 1] = y0 + t * dy
        places[:, k, 2] = height[low] + t * (height[high] - height[low])
    return count, places.reshape(-1, 3)


def section(mesh, x, y, height, radius):
    """**The solid's section on the cylinder of `radius` about the axis**: the places where the
    surface's edges cross it, and its closed curves, each a list of cuts, each cut a pair of rows
    into the places.

    A triangle the cylinder cuts is crossed on two of its edges, and the cut joins those two
    crossings; a cut near the axis can cross an edge twice and the triangle four or six times, and
    its crossings are then joined in pairs along its outline, each from where the outline goes out
    to where it comes back in. Neighbouring triangles' cuts meet at the crossing on their shared
    edge, so the cuts chain into closed curves."""
    count, places = crossings(mesh, x, y, height, radius)
    per_face = count[mesh.edge_of_face].sum(axis=1)
    cuts = []
    simple = numpy.nonzero(per_face == 2)[0]
    if len(simple):
        # Each triangle's up to six crossing rows, -1 where there is none; sorted from the largest
        # down, the two real ones come first.
        edges = mesh.edge_of_face[simple]
        rows = numpy.concatenate((numpy.where(count[edges] >= 1, 2 * edges, -1),
                                  numpy.where(count[edges] == 2, 2 * edges + 1, -1)), axis=1)
        rows = -numpy.sort(-rows, axis=1)
        cuts.append(rows[:, :2])
    for face in numpy.nonzero(per_face > 2)[0]:
        pairs = outline_pairs(mesh, face, count, x, y, radius)
        if pairs:
            cuts.append(numpy.array(pairs))
    if not cuts:
        return places, []
    cuts = numpy.concatenate(cuts)
    used, compact = numpy.unique(cuts.reshape(-1), return_inverse=True)
    compact = compact.reshape(-1, 2)
    labels = components(len(used), compact)
    curves = []
    for group in groups(labels[compact[:, 0]]):
        curves.append(cuts[group])
    return places, curves


def outline_pairs(mesh, face, count, x, y, radius):
    """The cuts of one triangle crossed four or six times: its crossings in order round its outline,
    each where the outline goes out of the cylinder joined to the next where it comes back in."""
    corners = mesh.faces[face]
    along = []
    for k in range(3):
        start = corners[k]
        end = corners[(k + 1) % 3]
        edge = mesh.edge_of_face[face, k]
        rows = [2 * edge + j for j in range(count[edge])]
        if start > end:
            # The edge's crossings were found from its lower point; walked the other way, they come
            # in the other order.
            rows.reverse()
        start_inside = x[start] ** 2 + y[start] ** 2 < radius * radius
        for j, row in enumerate(rows):
            if count[edge] == 2:
                going_out = j == 1
            else:
                going_out = start_inside
            along.append((row, going_out))
    pairs = []
    for k, (row, going_out) in enumerate(along):
        if not going_out:
            continue
        for step in range(1, len(along)):
            other, other_out = along[(k + step) % len(along)]
            if not other_out:
                pairs.append((row, other))
                break
    return pairs


def outline(cuts):
    """**A closed curve's crossings in order round it**: each crossing has two cuts, one to each of
    its neighbours, and the walk goes on to the neighbour it did not come from until it is back
    where it began, or finds no new crossing where parts touch along a line."""
    neighbours = {}
    for first, second in cuts.tolist():
        neighbours.setdefault(first, []).append(second)
        neighbours.setdefault(second, []).append(first)
    start = int(cuts[0, 0])
    path = [start]
    seen = {start}
    previous = None
    current = start
    while True:
        following = None
        for candidate in neighbours[current]:
            if candidate != previous and candidate not in seen:
                following = candidate
                break
        if following is None:
            return path
        path.append(following)
        seen.add(following)
        previous = current
        current = following


def measure_curve(places, cuts, radius):
    """**One closed curve of a section, measured**: its angle about the axis (degrees,
    counter-clockwise from the frame's u seen from the top), whether it runs right round (a ring:
    the hub, or a band joining the tips), and for a blade's section its chord, pitch angle and
    shape.

    The cylinder is unrolled into a plane: s = radius × angle round it, against the height. The
    chord is the line between the curve's two points farthest apart; the pitch angle its slope from
    its clockwise end to its counter-clockwise end, above zero when it climbs going counter-clockwise
    seen from the top. Its shape: how far along the chord from the clockwise end the centre of its
    area lies (`along`, 0 to 1), and how far its mean line, half-way between the two sides that run
    from one end of the chord to the other, lies off the chord on average towards the top
    (`camber`), both as shares of the chord."""
    angles = numpy.arctan2(places[cuts, 1], places[cuts, 0])
    starts, spans = arcs_of(angles)
    share = cover(starts, spans)
    every = numpy.unique(cuts.reshape(-1))
    angle = numpy.arctan2(places[every, 1], places[every, 0])
    middle = math.atan2(float(numpy.sin(angle).mean()), float(numpy.cos(angle).mean()))
    result = {"angle": math.degrees(middle) % 360, "ring": share >= 0.95}
    if result["ring"]:
        return result
    path = outline(cuts)
    s = radius * wrapped(numpy.arctan2(places[path, 1], places[path, 0]) - middle)
    h = places[path, 2]
    first, second = farthest_pair(s, h)
    if s[second] < s[first]:
        first, second = second, first
    ds = s[second] - s[first]
    dh = h[second] - h[first]
    chord = math.hypot(ds, dh)
    if chord < WELD:
        # A curve of no length is no blade's section: it is left out as a ring is.
        result["ring"] = True
        return result
    result["chord"] = chord
    result["pitch_angle"] = math.degrees(math.atan2(dh, ds))
    # The centre of the area, by the shoelace formula over the ordered outline.
    following_s = numpy.roll(s, -1)
    following_h = numpy.roll(h, -1)
    cross = s * following_h - following_s * h
    area = cross.sum() / 2
    result["area"] = abs(float(area))
    if abs(area) > 0:
        centre_s = ((s + following_s) * cross).sum() / (6 * area)
        centre_h = ((h + following_h) * cross).sum() / (6 * area)
        result["along"] = float(((centre_s - s[first]) * ds + (centre_h - h[first]) * dh) / (chord * chord))
    else:
        result["along"] = 0.5
    result["camber"] = mean_line_offset(s, h, first, second, ds, dh, chord)
    return result


def mean_line_offset(s, h, first, second, ds, dh, chord):
    """**How far a section's mean line lies off its chord**, on average, as a share of the chord,
    positive towards the top: the outline split at the chord's ends into its two sides, each read
    across the chord at 10 % to 90 % of the way along, and the mean line half-way between them."""
    count = len(s)
    one = [(first + k) % count for k in range(((second - first) % count) + 1)]
    other = [(second + k) % count for k in range(((first - second) % count) + 1)]
    if len(one) < 2 or len(other) < 2:
        return 0.0
    steps = numpy.linspace(0.1, 0.9, 17)
    sides = []
    for side in (one, other):
        relative_s = s[side] - s[first]
        relative_h = h[side] - h[first]
        along = (relative_s * ds + relative_h * dh) / (chord * chord)
        # Towards the top: the chord turned a quarter counter-clockwise points up, as it runs
        # towards larger s.
        across = (relative_h * ds - relative_s * dh) / (chord * chord)
        order = numpy.argsort(along, kind="stable")
        sides.append(numpy.interp(steps, along[order], across[order]))
    return float(((sides[0] + sides[1]) / 2).mean())


def farthest_pair(s, h):
    """The indices of the two points farthest apart. Both lie on the points' outline, each the
    farthest along some direction, so the search keeps the extreme points along 360 directions and
    compares those alone."""
    directions = numpy.linspace(0, math.pi, 180, endpoint=False)
    along = numpy.outer(s, numpy.cos(directions)) + numpy.outer(h, numpy.sin(directions))
    candidates = numpy.unique(numpy.concatenate((along.argmax(axis=0), along.argmin(axis=0))))
    candidate_s = s[candidates]
    candidate_h = h[candidates]
    distance = (candidate_s[:, None] - candidate_s[None, :]) ** 2 + (candidate_h[:, None] - candidate_h[None, :]) ** 2
    first, second = numpy.unravel_index(numpy.argmax(distance), distance.shape)
    return int(candidates[first]), int(candidates[second])


def air_push(mesh, centre, axis):
    """**A second, independent look at which way it pulls**: the solid spun counter-clockwise seen
    from its top, each triangle that moves into the air pushed back along its normal by the square
    of its speed into the air times its area (Newton's impact model: crude in size, but the push's
    sign is the way the air is driven). Returns the push along the axis as a share of all of it:
    above zero when the propeller pulls towards its top turning counter-clockwise."""
    middles = mesh.triangles.mean(axis=1) - centre
    # A point's speed spinning about the axis: ω × r, ω along the axis, counter-clockwise seen
    # from its top by the right-hand rule.
    velocity = numpy.cross(axis, middles)
    into = numpy.einsum("ij,ij->i", mesh.normals, velocity)
    meeting = into > 0
    weights = mesh.areas[meeting] * into[meeting] ** 2
    total = weights.sum()
    if total <= 0:
        return 0.0
    push = -(mesh.normals[meeting] * weights[:, None]).sum(axis=0)
    return float(push @ axis / total)


def blade_count(pieces, loops):
    """**How many blades**: of the pieces counted beyond each radius, the number found at the most
    radii among those over one, the larger of two as common. Where every radius finds one piece, the
    blades' sections are counted the same way instead, a ring left out."""
    for counts, smallest in ((pieces, 2), (loops, 1)):
        tally = {}
        for share in sorted(counts):
            if counts[share] >= smallest:
                tally[counts[share]] = tally.get(counts[share], 0) + 1
        if tally:
            best = None
            for number in sorted(tally):
                if best is None or tally[number] >= tally[best]:
                    best = number
            return best
    return 0


# ============================================================== the whole measure

def measure(triangles):
    """**Every number the check needs, from a file's triangles**: a dictionary, in millimetres,
    degrees, mm³ and grams; see the module's docstring for what each is and how it is found."""
    extent = float((triangles.reshape(-1, 3).max(axis=0) - triangles.reshape(-1, 3).min(axis=0)).max())
    if extent < 1.0:
        # Corners are joined within WELD of each other, which would merge such a model's own: said
        # before, in words.
        raise ValueError(f"it is {extent:g} across, under a millimetre: an STL file has no unit, and one in metres "
                         "is a thousand times too small; scale it to millimetres")
    mesh = Mesh(triangles)
    if abs(signed_volume(mesh.triangles)) < WELD:
        # A surface round no volume, a sheet or a few loose triangles, has no centre of mass to
        # divide out.
        raise ValueError("its triangles enclose no volume: not a solid")
    volume, centre_of_mass, spread = mass_properties(mesh.triangles)
    result = {"triangles": len(triangles), "volume": volume, "turned": mesh.turned,
              "open_edges": mesh.open_edges, "crowded_edges": mesh.crowded_edges,
              "misturned_edges": mesh.misturned_edges, "slivers": mesh.slivers}
    # The first guess at the axis: the solid's thinnest direction, as a propeller is flat, or the
    # next thinnest, as a two-blade propeller's chords can make it thinner across its blades than
    # along its axis; then the bore's, found again along it until it settles.
    _, vectors = numpy.linalg.eigh(spread)
    axis, top_name = model_sense(vectors[:, 0])
    bore = None
    for guess in range(3):
        found = find_bore(mesh, centre_of_mass, model_sense(vectors[:, guess])[0])
        if found is not None:
            axis, top_name = model_sense(vectors[:, guess])
            bore = found
            break
    if bore is not None:
        for _ in range(3):
            axis, top_name = model_sense(axis_from_bore(mesh, bore["faces"], axis))
            found = find_bore(mesh, centre_of_mass, axis)
            if found is None:
                break
            bore = found
    u, w = frame_of(axis)
    result["angle_from"] = "+X"
    if abs(axis[0]) > 0.9:
        result["angle_from"] = "+Y"
    relative = mesh.points - centre_of_mass
    if bore is None:
        centre = centre_of_mass
        result["bore"] = None
    else:
        # The bore's circle seen straight along the final axis, and its middle along it.
        points = bore["points"]
        circle, radius, roundness = fit_circle(relative[points] @ u, relative[points] @ w)
        heights = relative[points] @ axis
        middle = (heights.min() + heights.max()) / 2
        centre = centre_of_mass + circle[0] * u + circle[1] * w + middle * axis
        # Across its flats: a drawn bore is a polygon, its corners on the circle and its flats
        # inside it, and the thread must pass the flats. Each flat's distance from the axis is its
        # plane's, along its normal.
        first_corners = mesh.points[mesh.faces[bore["faces"], 0]] - centre
        across = numpy.abs(numpy.einsum("ij,ij->i", first_corners, mesh.normals[bore["faces"]]))
        result["bore"] = {"diameter": 2 * radius, "narrowest": float(2 * across.min()), "roundness": roundness,
                          "cover": bore["cover"], "length": float(heights.max() - heights.min())}
        # A wider hole on the bore's line, a recess for the nut or a washer: how wide, and from where
        # to where along the axis, from the bore's middle.
        result["bore"]["recesses"] = []
        for recess in bore.get("recesses", []):
            along_recess = relative[recess["points"]] @ axis - middle
            result["bore"]["recesses"].append({"diameter": 2 * recess["radius"],
                                               "from": float(along_recess.min()), "to": float(along_recess.max())})
    result["axis"] = axis
    result["top_name"] = top_name
    result["centre"] = centre
    relative = mesh.points - centre
    x = relative @ u
    y = relative @ w
    height = relative @ axis
    radial = numpy.hypot(x, y)
    tip = float(radial.max())
    result["tip_diameter"] = 2 * tip
    if bore is not None:
        along = mesh.normals @ axis
        bore_radius = result["bore"]["diameter"] / 2
        half = result["bore"]["length"] / 2
        # Each end where the hub's flat face is, beyond a chamfer if the bore has one; the hub's
        # thickness at the bore is between them, which the thread has to pass.
        bottom, bottom_inner = hub_end(mesh, along, radial, height, -half, -1, bore_radius)
        top, top_inner = hub_end(mesh, along, radial, height, half, 1, bore_radius)
        result["bore"]["thickness"] = top - bottom
        result["bore"]["flat_bottom_from"] = 2 * bottom_inner
        result["bore"]["flat_top_from"] = 2 * top_inner
        result["bore"]["flat_bottom"] = 2 * flat_radius(mesh, along, x, y, height, bottom, -1, bottom_inner)
        result["bore"]["flat_top"] = 2 * flat_radius(mesh, along, x, y, height, top, 1, top_inner)
    # The centre of mass seen along the axis: how far off it, and towards which angle.
    off = centre_of_mass - centre
    result["offset"] = math.hypot(off @ u, off @ w)
    result["offset_angle"] = math.degrees(math.atan2(off @ w, off @ u)) % 360
    # The blades: pieces and sections at each radius.
    result["pieces"] = {}
    result["loops"] = {}
    result["sections"] = {}
    for share in sorted(set(COUNT_SHARES) | set(PITCH_SHARES)):
        places, curves = section(mesh, x, y, height, share * tip)
        measured = [measure_curve(places, cuts, share * tip) for cuts in curves]
        measured.sort(key=lambda curve: curve["angle"])
        if share in COUNT_SHARES:
            result["pieces"][share] = pieces_beyond(mesh, radial, share * tip)
            result["loops"][share] = len([curve for curve in measured if not curve["ring"]])
        if share in PITCH_SHARES:
            result["sections"][share] = measured
    result["blades"] = blade_count(result["pieces"], result["loops"])
    result["air_push"] = air_push(mesh, centre, axis)
    return result


# ============================================================== the judgement

def strength_limit(diameter_mm):
    """**The PLA strength limit**, in RPM, of a propeller this many mm across: the root's stress,
    ρ × V_tip² ÷ 2, kept a safety factor under the layers' strength, so V_tip = √(2 σ ÷ (4 ρ)),
    77.8 m/s, and the speed V_tip ÷ (π D) turns a second; as the setup works it, before rounding."""
    tip_speed = math.sqrt(2 * PLA_LAYER_STRENGTH * 1e6 / SAFETY_FACTOR / (PLA_DENSITY * 1000))
    return tip_speed / (math.pi * diameter_mm / 1000) * 60


def force_grams(imbalance, rpm):
    """**The once-a-turn force of an imbalance** of `imbalance` g·mm at `rpm`, in grams-force:
    F = m e ω², a g·mm being 10⁻⁶ kg·m and a gram-force 9.80665 × 10⁻³ N."""
    omega = 2 * math.pi * rpm / 60
    return imbalance * 1e-6 * omega * omega / (GRAVITY * 1e-3)


def blade_sections(result):
    """Every blade section at the pitch radii, rings left out: (share, curve) pairs."""
    found = []
    for share in PITCH_SHARES:
        for curve in result["sections"].get(share, []):
            if not curve["ring"]:
                found.append((share, curve))
    return found


def pull_direction(result):
    """**Which way the propeller pulls**, seen from its top: "counter-clockwise" when every blade
    section's chord climbs going counter-clockwise and the air's push agrees, "clockwise" when every
    one falls and the push agrees, "mixed" when the sections disagree, "disputed" when the push
    disagrees with them, and "flat" when no section slopes by LEAST_PITCH."""
    climbs = []
    for _, curve in blade_sections(result):
        if abs(curve["pitch_angle"]) >= LEAST_PITCH:
            climbs.append(curve["pitch_angle"] > 0)
    if not climbs:
        return "flat"
    if all(climbs):
        if result["air_push"] > 0:
            return "counter-clockwise"
        return "disputed"
    if not any(climbs):
        if result["air_push"] < 0:
            return "clockwise"
        return "disputed"
    return "mixed"


def face_up(result, direction):
    """**Which face goes up**, from the sections' shape: ("top", "over", "either" or "unclear", and
    the votes, a dictionary of four counts).

    Each section may vote twice. Its thicker end, where the centre of its area lies off the chord's
    middle, should lead: the counter-clockwise end when it pulls turning counter-clockwise
    (`thick_top`, else `thick_over`). Its mean line should bulge towards the side it pulls to, its
    top (`camber_top`, else `camber_over`). Turned over, a section's ends and sides both change
    places while the direction it pulls stays, so each vote that fails with the top up holds with it
    turned over. Two votes to one decide; none either way leaves either face."""
    votes = {"thick_top": 0, "thick_over": 0, "camber_top": 0, "camber_over": 0}
    if direction not in ("counter-clockwise", "clockwise"):
        return "unclear", votes
    lead_counter_clockwise = direction == "counter-clockwise"
    for _, curve in blade_sections(result):
        off_middle = curve["along"] - 0.5
        if abs(off_middle) > THICK_END:
            if (off_middle > 0) == lead_counter_clockwise:
                votes["thick_top"] += 1
            else:
                votes["thick_over"] += 1
        if curve["camber"] > CAMBER:
            votes["camber_top"] += 1
        elif curve["camber"] < -CAMBER:
            votes["camber_over"] += 1
    top = votes["thick_top"] + votes["camber_top"]
    over = votes["thick_over"] + votes["camber_over"]
    if top == 0 and over == 0:
        return "either", votes
    if top >= 2 * over:
        return "top", votes
    if over >= 2 * top:
        return "over", votes
    return "unclear", votes


def judge(result):
    """**What the numbers mean for the stand**: the changes to make before the propeller spins, the
    setup's fields to type, notes, and the figures the report prints."""
    judged = {"changes": [], "setup": [], "notes": []}
    changes = judged["changes"]
    notes = judged["notes"]
    diameter = result["tip_diameter"]
    limit = strength_limit(diameter)
    judged["strength_limit"] = limit
    # The surface.
    if result["open_edges"] or result["misturned_edges"]:
        changes.append(f"surface: {result['open_edges']} open edges and {result['misturned_edges']} edges run the "
                       "same way by both their triangles: the surface does not close round a solid, so its volume, "
                       "mass and balance are not to be trusted; repair it (a slicer's or a mesh tool's repair) and "
                       "check it again")
    if result["turned"]:
        notes.append("its triangles faced inward and were turned outward to measure it")
    # The bore and the hub.
    bore = result["bore"]
    if bore is None:
        changes.append("bore: none found round the hub, so the axis is taken through the centre of mass and the "
                       f"balance cannot be judged; draw a {stand.HUB_BORE + PRINT_SHRINK:.1f} mm bore through the "
                       "hub")
    else:
        printed = bore["narrowest"] - PRINT_SHRINK
        if printed < stand.HUB_BORE - TOLERANCE:
            # The circle to draw so that the bore's own polygon, as many-sided as this one, is the
            # thread's size and the shrink across its flats: a polygon's flats lie inside its circle.
            wanted = stand.HUB_BORE + PRINT_SHRINK
            circle = math.ceil(round((wanted - TOLERANCE) * bore["diameter"] / bore["narrowest"] * 100, 6)) / 100
            changes.append(f"bore: drawn {bore['narrowest']:.2f} mm across its flats, it prints about "
                           f"{printed:.2f} mm, {stand.HUB_BORE - printed:.2f} mm under the M5 thread's "
                           f"{stand.HUB_BORE:.1f} mm: draw it {wanted:.1f} mm across its flats, a {circle:.2f} mm "
                           f"circle with as many sides as now, or open the print with a {stand.HUB_BORE:.0f} mm drill")
        elif printed > stand.HUB_BORE + PRINT_SHRINK + TOLERANCE:
            play = printed - stand.HUB_BORE
            pla = result["volume"] * DENSITIES[0][1] / 1000
            loose = force_grams(pla * play / 2, limit)
            notes.append(f"the bore prints about {printed:.2f} mm, {play:.2f} mm loose on the M5 thread: a print can "
                         f"sit {play / 2:.2f} mm off the axis, {loose:.0f} gf once a turn at its limit in PLA; balance "
                         "it on the adapter")
        if bore["thickness"] > THICKEST_HUB + TOLERANCE:
            changes.append(f"hub: {bore['thickness']:.2f} mm thick at the bore, where the adapter's thread stands "
                           f"{THREAD_ABOVE_FLANGE:.1f} mm above its flange and the washer and the lock nut need "
                           f"{WASHER + stand.NUT[0]:.1f} mm of it: at most {THICKEST_HUB:.1f} mm; thin the hub to "
                           f"{stand.HUB[0]:.0f} mm (stand.md), or sink the nut into its top (the thread's length is a "
                           "retailer's figure: measure the adapter)")
        for name, flat, start in (("bottom", bore["flat_bottom"], bore["flat_bottom_from"]),
                                  ("top", bore["flat_top"], bore["flat_top_from"])):
            if flat / 2 < start / 2 + FLAT_RING - 1e-9:
                changes.append(f"hub: its {name} end is not flat and square to the axis for {FLAT_RING:.0f} mm "
                               "round the bore: flatten it, so that the hub sits square on the flange and the washer "
                               "on the hub")
        for recess in bore["recesses"]:
            side = "above"
            if recess["to"] <= 0:
                side = "below"
            notes.append(f"a recess {recess['diameter']:.2f} mm across lies on the bore's line, "
                         f"{recess['to'] - recess['from']:.1f} mm deep {side} it, for the nut or a washer: the hub's "
                         f"thickness is taken to its floor, and the nut, {stand.NUT[1]:.0f} mm across its flats, must "
                         "go into it")
    # The size.
    if diameter < min(stand.DIAMETERS) / 2:
        changes.append(f"size: {diameter:.1f} mm across, far below the stand's {min(stand.DIAMETERS)}-"
                       f"{max(stand.DIAMETERS)} mm: an STL file has no unit, and one in inches is 25.4 times too "
                       "small; scale it to millimetres and check it again")
    largest = max(stand.DIAMETERS)
    microphone = stand.CAGE_INNER / 2 - stand.MODULE[2]
    clear = microphone - diameter / 2
    if clear <= 0:
        changes.append(f"size: its tips reach {diameter / 2:.1f} mm from the axis, past the microphone in the "
                       f"propeller's plane at {microphone:.0f} mm: too large for the cage")
    if diameter > largest + TOLERANCE:
        notes.append(f"its {diameter:.1f} mm is past the stand's largest propeller, {largest} mm (readme.md's "
                     "50-100 mm, for which stand.md's checks are made): the strength limit falls as the diameter "
                     "grows, so type the measured one")
    # Rounded up to the tenth, a larger diameter giving a lower, safer limit; first to the
    # ten-thousandth of a millimetre, so that 100.000004, a binary file's last digit, stays 100.0.
    judged["setup"].append(f"diameter_mm={math.ceil(round(diameter * 10, 3)) / 10:.1f}")
    # The blades and the direction.
    if result["blades"]:
        judged["setup"].append(f"blades={result['blades']}")
    direction = pull_direction(result)
    judged["direction"] = direction
    judged["face"], judged["votes"] = face_up(result, direction)
    if direction == "clockwise":
        changes.append("direction: it pulls only turning clockwise seen from above, either face up, and pushes with "
                       "the motor's normal direction: print it mirrored in any one axis, which turns its twist's hand, "
                       "or set direction=reversed at setup")
        judged["setup"].append("direction=reversed")
    elif direction == "mixed":
        changes.append("direction: its blades slope opposite ways, so some pull while others push: check the model")
    elif direction == "disputed":
        changes.append("direction: its blades' chords and the air's push on its whole surface disagree on the way "
                       "it pulls: check the model")
    elif direction == "flat":
        changes.append(f"direction: no blade section slopes by {LEAST_PITCH:.0f}°: it neither pulls nor pushes")
    else:
        judged["setup"].append("direction=normal")
    # The mass and the balance.
    judged["masses"] = {}
    judged["imbalance"] = {}
    for material, density in DENSITIES:
        mass = result["volume"] * density / 1000
        judged["masses"][material] = mass
        judged["imbalance"][material] = mass * result["offset"]
    pla = judged["imbalance"]["PLA"]
    judged["forces"] = {rpm: force_grams(pla, rpm) for rpm in SPEEDS}
    judged["force_at_limit"] = force_grams(pla, limit)
    allowed = BALANCE_SHARE * stand.CELL_RATING
    if bore is not None and judged["force_at_limit"] > allowed:
        opposite = (result["offset_angle"] + 180) % 360
        hub_radius = stand.HUB[1] / 2
        middle = diameter / 4
        force = judged["force_at_limit"]
        changes.append(f"balance: its centre of mass sits {result['offset']:.3f} mm off the axis towards "
                       f"{result['offset_angle']:.0f}° (from the model's {result['angle_from']}), {pla:.3f} g·mm in "
                       f"PLA, {force:,.0f} gf once a turn at its limit, {force / stand.CELL_RATING * 100:,.0f} % of "
                       f"the cell's {stand.CELL_RATING:.0f} g (more than {BALANCE_SHARE * 100:.0f} %): take "
                       f"{pla:.3f} g·mm away on that side, or add it at {opposite:.0f}°, as {pla / hub_radius:.2f} g "
                       f"at the hub's {hub_radius:.0f} mm or {pla / middle:.3f} g at {middle:.0f} mm")
    judged["fit"] = not changes
    return judged


# ============================================================== the report

def report(name, result, judged):
    """**The printout for one file**: a group of rows, label, value and note, as tools/stand.py
    prints its own, then the verdict."""
    lines = [name]

    def row(label, value, note=""):
        lines.append(f"  {label:<26} {value:<34} {note}".rstrip())

    top = result["top_name"]
    axis = result["axis"]
    centre = result["centre"]
    surface = "closed"
    if result["open_edges"] or result["misturned_edges"]:
        surface = "NOT closed"
    crowded = ""
    if result["crowded_edges"]:
        crowded = f"{result['crowded_edges']} edges shared by four triangles: parts touching along a line"
    row("file", f"{result['triangles']:,} triangles, {surface}", crowded)
    bore = result["bore"]
    if bore is None:
        row("axis", vector(axis), "NO BORE: the solid's thinnest direction, through its centre of mass")
    else:
        row("axis", vector(axis), f"from the bore, through {vector(centre, 2)}; its top the end towards the "
            f"model's {top}")
        printed = bore["narrowest"] - PRINT_SHRINK
        row("bore", f"{bore['diameter']:.3f} mm, {bore['narrowest']:.3f} across flats",
            f"prints about {printed:.2f} mm, against the M5 thread's {stand.HUB_BORE:.1f} mm")
        row("hub at the bore", f"{bore['thickness']:.2f} mm thick",
            f"at most {THICKEST_HUB:.1f}: the thread's {THREAD_ABOVE_FLANGE:.1f} mm above the flange less the washer "
            f"and the nut; stand.md's {stand.HUB[0]:.0f}")
        row("hub's ends, flat", f"{bore['flat_bottom_from']:.1f}-{bore['flat_bottom']:.1f} mm below, "
            f"{bore['flat_top_from']:.1f}-{bore['flat_top']:.1f} above",
            f"square to the axis; the flange {stand.FLANGE[1]:.0f} mm across")
    microphone = stand.CAGE_INNER / 2 - stand.MODULE[2]
    row("tip diameter", f"{result['tip_diameter']:.1f} mm",
        f"the stand's largest {max(stand.DIAMETERS)} mm; {microphone - result['tip_diameter'] / 2:.0f} mm clear of "
        "the plane's microphone")
    pieces = sorted(set(result["pieces"].values()))
    row("blades", f"{result['blades']}",
        f"pieces beyond 30-90 % of the tip radius: {', '.join(str(count) for count in pieces)}")
    for share in PITCH_SHARES:
        radius = share * result["tip_diameter"] / 2
        blades = [curve for curve in result["sections"].get(share, []) if not curve["ring"]]
        if not blades:
            row(f"pitch at {share * 100:.0f} %", "no blade section")
            continue
        angles = ", ".join(f"{curve['pitch_angle']:+.1f}°" for curve in blades)
        places = ", ".join(f"{curve['angle']:.0f}°" for curve in blades)
        pitches = [2 * math.pi * radius * math.tan(math.radians(curve["pitch_angle"])) for curve in blades]
        chords = [curve["chord"] for curve in blades]
        row(f"pitch at {share * 100:.0f} %, {radius:.1f} mm", angles,
            f"pitch {sum(pitches) / len(pitches):.0f} mm, chord {sum(chords) / len(chords):.1f} mm, at {places}")
    direction = judged["direction"]
    if direction in ("counter-clockwise", "clockwise"):
        other = "clockwise"
        if direction == "clockwise":
            other = "counter-clockwise"
        row("pulls", f"turning {direction}", f"seen from its top, and pushes turning {other}; turned over the same, a "
            f"twist keeps its hand; the air's push agrees ({result['air_push']:+.2f})")
        stand_way = "pulls"
        if direction == "clockwise":
            stand_way = "pushes, unless reversed"
        row("on the stand", f"{stand_way}", "the motor turns counter-clockwise seen from above, either face up")
    else:
        row("pulls", f"neither way for sure: {direction}")
    votes = judged["votes"]
    row("its thicker edges lead", f"with its top up in {votes['thick_top']}, turned over in {votes['thick_over']}",
        f"sections whose area's centre lies over {THICK_END * 100:.0f} % of the chord off its middle")
    row("its mean line bulges", f"to its top in {votes['camber_top']}, away in {votes['camber_over']}",
        f"sections whose mean line lies over {CAMBER * 100:.0f} % of the chord off it")
    face = judged["face"]
    if face == "top":
        row("face up", f"its top: the model's {top} end up")
    elif face == "over":
        row("face up", f"turned over: the model's {top} end down")
    elif face == "either":
        row("face up", "either", "its sections show no thicker edge and no camber")
    else:
        row("face up", "not clear", "its sections' shape points both ways: look at which edge is the leading one")
    row("volume", f"{result['volume'] / 1000:.3f} cm³")
    masses = ", ".join(f"{material} {mass:.2f} g" for material, mass in judged["masses"].items())
    row("mass, solid", masses, "infill and walls make a print lighter: weigh it")
    towards = ""
    if result["offset"] >= 0.0005:
        towards = (f"towards {result['offset_angle']:.0f}°, counter-clockwise from the model's "
                   f"{result['angle_from']} seen from its top")
    row("centre of mass", f"{result['offset']:.4f} mm off the axis", towards)
    imbalance = ", ".join(f"{material} {value:.4f} g·mm" for material, value in judged["imbalance"].items())
    row("static imbalance", imbalance)
    forces = ", ".join(f"{force:,.1f} gf at {rpm:,} RPM" for rpm, force in judged["forces"].items())
    row("its force once a turn", forces, f"PLA; the cell is rated {stand.CELL_RATING:.0f} g")
    limit = judged["strength_limit"]
    row("strength limit, PLA", f"{math.floor(limit):,} RPM",
        f"{judged['force_at_limit']:,.1f} gf there; none is assumed for PETG: type its layer strength")
    if judged["fit"]:
        lines.append("  verdict: fit to print and spin as it is")
    else:
        lines.append("  verdict: change it first")
        for change in judged["changes"]:
            lines.append(f"    - {change}")
    for note in judged["notes"]:
        lines.append(f"    note: {note}")
    lines.append(f"    at setup: {' '.join(judged['setup'])}")
    return lines


def vector(values, places=3):
    """A point or a direction as (x, y, z), with this many decimals and no -0."""
    parts = []
    for value in values:
        text = f"{value:.{places}f}"
        if float(text) == 0:
            text = f"{0:.{places}f}"
        parts.append(text)
    return "(" + ", ".join(parts) + ")"


#: **The exit statuses**, and each in words, the last line printed.
EXIT_FIT = 0
EXIT_CHANGE = 1
EXIT_USAGE = 2
EXIT_WORDS = {EXIT_FIT: "every propeller is fit to print and spin as it is",
              EXIT_CHANGE: "a propeller needs a change, or a file could not be read or checked",
              EXIT_USAGE: "a command-line mistake"}


def print_in_utf8():
    """**Printing that never fails**, on any system, as the analyzer's: standard output and standard
    error made UTF-8 before the first print, anything UTF-8 cannot carry replaced by `?`. Python
    otherwise prints in the system's encoding, on Windows into a file or a pipe a code page such as
    cp1252, and a file's name in another alphabet would stop the check with an error. A stream that
    is not a text file, as a test's StringIO, is left as it is."""
    for stream in (sys.stdout, sys.stderr):
        # `reconfigure` belongs to io.TextIOWrapper, which the standard streams are.
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8", errors="replace")


def main(arguments=None):
    """Check each file named, print its report, and return the exit status."""
    print_in_utf8()
    parser = argparse.ArgumentParser(description="Check a propeller's STL file before it is printed and spun.")
    parser.add_argument("files", nargs="+", type=Path, help="STL files, ASCII or binary")
    options = parser.parse_args(arguments)
    status = EXIT_FIT
    for path in options.files:
        try:
            triangles = read_stl(path)
        except (OSError, ValueError) as error:
            print(f"{path}: cannot be read: {error}")
            status = EXIT_CHANGE
            continue
        try:
            result = measure(triangles)
        except ValueError as error:
            print(f"{path}: cannot be checked: {error}")
            status = EXIT_CHANGE
            continue
        judged = judge(result)
        for line in report(str(path), result, judged):
            print(line)
        print()
        if not judged["fit"]:
            status = EXIT_CHANGE
    print(f"exit status {status}: {EXIT_WORDS[status]}")
    return status


if __name__ == "__main__":
    sys.exit(main())
