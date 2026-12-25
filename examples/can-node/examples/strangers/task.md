# What this is about

Somebody simulates boards at a car's battery with ngspice, and needs models of the parts. In this folder are the datasheets of some parts, as PDF and as text (figures are only in the PDF), and `parts.md` with their pins. Write a model of each part, and what it stands.

The boards are simulated from a microsecond to some seconds, all at 25 degrees: in ordinary use, asleep (where a microampere counts), with the surges of a car, and with faults: any pin open, any two pins beside each other joined, the supply too high, too low or the wrong way round, any other part broken. After each run it is looked at whether the board does what it should, and whether a part gets more than it stands. So a model has to be right not only where the part is used as it is meant to be: also what flows backwards, what leaks, what happens above a breakdown, and what a chip does with too little supply or none, or with a pin left open.

# What is asked

One file for each part, `<name>.lib`, with the name and the pins from `parts.md`:

```
* what the model leaves out, in a sentence or two
*! plays Diode4148 1N4148W          as in parts.md
*! pick leak 1e-9 5e-9              a value with a tolerance, from the least to the most: {leak} below
*! rating cathode anode -1.3 75     volts from the first pin to the second at any moment, from the least to the most
*! across cathode anode - 60        the same in the mean, for good. `-`: no limit on that side
*! steady anode - 0.15              amperes into a pin in the mean, for good (out of it: negative)
*! peak anode - 4                   and at any moment
*! surge anode 30 8.3e-3            the peak of one half sine into a pin, and how long that is
*! heat 0.4                         watts in the whole part in the mean, for good
*! pulse 10 1e-3                    and in the mean over any stretch of so many seconds
*! pulseat anode cathode 80 1e-3    the same only for what flows into the first pin, times the volts to the second
.subckt diode cathode anode
D1 anode cathode dmod
.model dmod D(is={leak})
.ends
```

- Only the nine kinds of `*!` lines above. After a `|` you say where a number is from: `*! heat 0.4 | page 2, maximum ratings`. Every number that the datasheet gives has its page, in the `*!` line or in a comment line (`*`) above it. What the datasheet does not give and you have chosen, say so.
- `pick` for what the datasheet gives with a least and a most, or that you hold to be uncertain. Each board gets all picks in the middle, all at the least, all at the most, or a mixture. Names of picks: long enough not to be anything else in ngspice, such as `ron_v` and not `is`.
- What a part stands comes from its maximum ratings and from what else the datasheet says that it must not get. Any limit that matters for the use above, and none that you would not find in the datasheet.
- The pins of `.subckt` are exactly those of `parts.md`, all of them. A pin that does nothing can just be left unused in the body; a pin that you do use has to behave when nothing at all is connected to it.
- Node `0` only for inner nodes that carry no current of the part, such as control voltages: the part's own ground may be cut off. All voltages in expressions are between pins, `v(out,gnd)`.
- ngspice's own elements and `B` sources; no `.include`, no code models, no `.lib` from a maker.

# What the simulation does

- The options are `reltol=0.003 trtol=2 gmin=1e-11 rshunt=1e12` and `method=gear`, transient analysis with `uic`: all begins at 0 V, and then the supply rises. No `.op`.
- Steps are between 1 and 20 us, and thousands of runs have to be done: whatever switches faster than some 20 kHz has to be in the model as its mean, not as its switching. A run of 40 ms with one part and a simple load should take less than a second or so.
- Hard corners in loops (`v(a)>1 ? 5 : 0`, comparators without any width, ideal switches with hysteresis) end in "timestep too small". Give a change some width (`max(0, min(1, (v(a)-1)/0.1))`) and some time (a small capacitor at an inner node). Current sources that go on whatever the voltage is, or negative resistances, need a limit. Exponentials in `B` sources overflow: use diodes, or limit them.
- `python3 check.py <name>.lib` looks whether a file is written as described and whether it runs with nothing much connected, at the least, in the middle and at the most. Beyond that, try your models on benches of your own (`ngspice -b`), each against what the datasheet says: the typical application, the figures, the limits, a pin open, two pins joined, the supply backwards. Do that; it is the larger part of the work.

# What we ask of you

Everything has to come from these datasheets and your own head. Read the files in this folder and no others on this machine, and look for no models elsewhere: somebody will hold yours against another set, and that is worth something only if the two know nothing of each other.

Write only in this folder. When all files are there and `check.py` passes each, say in a few sentences what you are least sure of.
