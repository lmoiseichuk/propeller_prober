# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**A microphone's recording read one bit late: found, and put right** (doc/analysis.md, "Recordings
read one bit late").

Up to firmware 0.8 the board read every microphone one clock late (firmware/src/drivers/microphone.rs,
"One sample"): of its 24 bits the first, the sign, was lost, and a 0 came in behind the last. A value v
arrived as 2 v cut to 24 bits: 6.02 dB too loud and, beyond half of the microphone's full scale, with
its sign turned.

**Found by the file itself** ([`read_late`]): none of its samples is odd, where a microphone's own
lowest bit is as often 1 as 0.

**Put right** ([`put_right`]): each sample has two readings, its half, within half of full scale, and
that half one full scale further down, or up, beyond it. A recording that never came near half of
full scale is halved, exactly. In a louder one the sound around a sample decides. A linear predictor
learnt from the recording says what each sample should be from the 32 before it, and the reading is
looked for that it misses least, by the sum of the squared misses: from a first guess, which takes
the smaller step on from every certain sample, whole runs of samples are turned to their other
reading wherever that lowers the sum, until none does; then the predictor is learnt again.

Nothing here imports the analyzer, which is the program, and no file is ever written: a recording
stays on the disk as the board made it.
"""
import math

import numpy
from scipy import signal

#: **How much too loud a recording read late is**: every value doubled. More where values were beyond
#: half of full scale, whose turned signs add noise of their own.
TOO_HIGH_DB = 20.0 * math.log10(2.0)
#: The 24-bit range's end: full scale.
FULL_SCALE = 2.0 ** 23
#: **The fewest samples the mark is read from**: that many even ones in a row are no chance.
FEWEST_SAMPLES = 64
#: The samples the predictor looks back on: two thirds of a millisecond.
ORDER = 32
#: A run up to this long is tried at every place; a longer one by its two ends.
SHORT_RUN = 32
#: The predictor learnt again at most so often, and the runs turned in at most so many passes; the
#: loudest recordings of eight experiments took 2 rounds and 6 passes.
ROUNDS = 6
PASSES = 300
#: A sum of squared misses, in full scales squared, lower by less than this is no lower.
ENOUGH = 1e-9


def read_late(wav):
    """**Whether a microphone's file was read one bit late**: mono 24-bit PCM, no sample odd, and the
    next bit alive, set in a quarter to three quarters of the samples, so that a file of zeros, of
    one value or of drawn pulses is none."""
    if (wav.format_code, wav.channels, wav.bits) != (1, 1, 24) or wav.frames < FEWEST_SAMPLES:
        return False
    samples = wav.samples[:, 0].astype(numpy.int64)
    if numpy.any(samples & 1):
        return False
    return 0.25 <= float(numpy.mean((samples >> 1) & 1)) <= 0.75


def sound(wav):
    """**A microphone's file as the microphone sent it**, in the board's 24-bit counts: (counts, None)
    for one read in step, whatever its format; (counts, turned) for one read late and put right,
    `turned` the samples beyond half of full scale, whose sign the file has turned."""
    if not read_late(wav):
        return wav.counts(0), None
    return put_right(wav.samples[:, 0])


def put_right(samples):
    """**A recording read late, put right**: (the samples as the microphone sent them, how many were
    beyond half of full scale). In full scales from here on: `near`, each sample's reading within
    half of it; `step`, the way to its other one; `beyond`, True where that one is taken."""
    near = samples / (2.0 * FULL_SCALE)
    if not numpy.any(numpy.abs(numpy.diff(near)) >= 0.5):
        # A sound that crosses half of full scale leaves a step of about one between two samples.
        return samples / 2.0, 0
    step = numpy.where(near >= 0.0, -1.0, 1.0)
    beyond = first_guess(near, step)
    if len(near) >= 4 * ORDER:
        for _ in range(ROUNDS):
            weights = predictor(near + step * beyond)
            if settle(near, step, beyond, weights) == 0:
                break
    return (near + step * beyond) * FULL_SCALE, int(numpy.sum(beyond))


def first_guess(near, step):
    """**The reading by the smaller step from one sample to the next**, counted from every certain
    sample on, and back from the first: a crossing of zero without a jump, whose other readings
    would lie nearly two full scales apart."""
    rise = numpy.diff(near, prepend=near[0])
    certain = numpy.zeros(len(near), dtype=bool)
    certain[1:] = ((near[1:] >= 0.0) != (near[:-1] >= 0.0)) & (numpy.abs(rise[1:]) < 0.5)
    if not numpy.any(certain):
        return numpy.zeros(len(near), dtype=bool)
    jumps = numpy.cumsum(numpy.round(rise))
    # The last certain sample at or before each one, or the first certain one of all.
    last = numpy.maximum.accumulate(numpy.where(certain, numpy.arange(len(near)), 0))
    last = numpy.maximum(last, numpy.flatnonzero(certain)[0])
    return jumps[last] - jumps == step


def predictor(sound_so_far):
    """**The linear predictor of a recording** (the autocorrelation method): the weights that, laid
    over a sample and the [`ORDER`] before it, newest first, give what the sample is beyond what
    those before it say: 1, then each one's share, negative."""
    size = 1 << math.ceil(math.log2(2 * len(sound_so_far)))
    power = numpy.abs(numpy.fft.rfft(sound_so_far, size)) ** 2
    alike = numpy.fft.irfft(power, size)[:ORDER + 1]
    # A billionth of white noise, so that a pure tone's equations can be solved too.
    alike[0] *= 1.0 + 1e-9
    apart = numpy.abs(numpy.subtract.outer(numpy.arange(ORDER), numpy.arange(ORDER)))
    return numpy.concatenate([[1.0], -numpy.linalg.solve(alike[apart], alike[1:])])


def settle(near, step, beyond, weights):
    """**Runs turned until none lowers the squared misses' sum**: `beyond` changed in place, and how
    many runs were turned. The runs of one pass lie further apart than the predictor reaches, so
    that none changes what another gains."""
    # What a run of 1, 2, ... samples turned adds by itself: the power of the weights' answer to it.
    powers = numpy.array([numpy.sum(numpy.convolve(weights, numpy.ones(length)) ** 2)
                          for length in range(1, SHORT_RUN + 1)])
    turned = 0
    for _ in range(PASSES):
        runs = better_runs(near, step, beyond, weights, powers)
        if not runs:
            break
        taken = numpy.zeros(len(near), dtype=bool)
        for _, start, end in sorted(runs):
            reach = slice(max(0, start - ORDER), end + ORDER)
            if numpy.any(taken[reach]):
                continue
            taken[reach] = True
            beyond[start:end] = ~beyond[start:end]
            turned += 1
    return turned


def better_runs(near, step, beyond, weights, powers):
    """**The runs that would lower the sum if turned**, each (the change, its start, its end).

    A run moves its samples by one full scale, all the same way, `way`. With e the misses and m the
    misses matched with the weights, turning a run changes the sum of e² by 2 × way × (the sum of m
    over the run) + the run's own power, so that a run's gain comes from two values of m's running
    sum."""
    count = len(near)
    misses = signal.lfilter(weights, [1.0], near + step * beyond)
    # The first samples have too little before them to be missed.
    misses[:ORDER] = 0.0
    matched = signal.lfilter(weights, [1.0], misses[::-1])[::-1]
    running = numpy.concatenate([[0.0], numpy.cumsum(matched)])
    way = numpy.where(beyond, -step, step)
    changes = numpy.flatnonzero(way[1:] != way[:-1]) + 1
    starts = numpy.concatenate([[0], changes])
    ends = numpy.append(changes, count)
    return (short_runs(misses, running, way, ends, powers)
            + long_runs(running, way, starts, ends, float(numpy.sum(weights)) ** 2, powers[-1]))


def short_runs(misses, running, way, ends, powers):
    """**The best run of up to [`SHORT_RUN`] samples from each place**, where the misses' own power is
    enough to pay for one: by the Cauchy-Schwarz inequality, a quarter of the run's."""
    count = len(misses)
    power = numpy.concatenate([[0.0], numpy.cumsum(misses * misses)])
    until = numpy.minimum(numpy.arange(count) + SHORT_RUN + ORDER, count)
    places = numpy.flatnonzero(power[until] - power[:count] >= numpy.min(powers) / 4.0)
    if len(places) == 0:
        return []
    room = ends[numpy.searchsorted(ends, places, side="right")] - places
    best = numpy.zeros(len(places))
    lengths = numpy.zeros(len(places), dtype=numpy.int64)
    for length in range(1, SHORT_RUN + 1):
        change = 2.0 * way[places] * (running[numpy.minimum(places + length, count)] - running[places])
        change = numpy.where(room >= length, change + powers[length - 1], numpy.inf)
        better = change < best
        best[better] = change[better]
        lengths[better] = length
    chosen = best < -ENOUGH
    return [(float(change), int(start), int(start + length))
            for change, start, length in zip(best[chosen], places[chosen], lengths[chosen])]


def long_runs(running, way, starts, ends, constant, power):
    """**The best run longer than [`SHORT_RUN`] in each stretch that would move one way**, as a
    microphone pushed to its limit for milliseconds leaves: its own power is a short one's and, for
    each sample more, the predictor's small answer to a constant, so that the best start before each
    end is a running maximum."""
    found = []
    for start, end in zip(starts, ends):
        if end - start <= SHORT_RUN:
            continue
        line = 2.0 * way[start] * running[start:end + 1] + constant * numpy.arange(end - start + 1)
        highest = numpy.maximum.accumulate(line[:-SHORT_RUN])
        change = line[SHORT_RUN:] - highest + power - constant * SHORT_RUN
        last = int(numpy.argmin(change))
        if change[last] < -ENOUGH:
            first = int(numpy.argmax(line[:last + 1]))
            found.append((float(change[last]), int(start) + first, int(start) + last + SHORT_RUN))
    return found


def words(files, turned):
    """**The report's fact on a run's recordings**: of its `files`, those read late, `turned` holding
    how many samples of each were turned back; None when none was read late."""
    if not turned:
        return None
    which = f"all {files}" if len(turned) == files else f"{len(turned)} of {files}"
    text = (f"{which} read one bit late by this firmware and put right here, so that each level is {TOO_HIGH_DB:.2f} dB "
            "below points.csv's")
    loud = [count for count in turned if count]
    if loud:
        text += (f"; lower still in the {len(loud)} loud enough to pass half of the microphone's full scale, where such a "
                 f"file turns the sign: {sum(loud):,} samples turned back")
    return text
