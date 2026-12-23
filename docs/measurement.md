# The measurement

Step 6 of the [concept](concept.md): do more circuits come out right when an AI has gruenspan? The rules stand here before the first run.
What they lead to is added below and changes nothing above it.

## What is compared

The same AI gets the same task twice, each time new and without knowing of the other: once **without** and once **with** gruenspan. Both sides get

- the task, a page of what the circuit has to do;
- the parts box: 28 parts with their data on a few pages, some of them wrong for the task in ways that only the numbers tell. What is in the box counts,
  so nobody wins by a better memory of datasheets;
- the format of the answer, a list of parts and nets, and a program that says whether it can be read;
- ngspice and Python, and as much time as they want. No internet.

The side *with* also gets a copy of this repository as of commit 7164d34, an empty crate for its circuit, and a program that makes the answer out of `design.json`.

It is about **circuits, not finished boards**: without gruenspan there is no fair counterpart to placer and router here. Nor is it about firmware.

## Who judges

A program that knows nothing of gruenspan and shares no code with it. It builds each answer in ngspice, with its own models from the numbers in the box, and does
to it what the task says, at both ends of the tolerances. An answer is **right** if it does all the task asks and no part ever sees more than it stands. One thing
wrong is wrong. Each check follows from a sentence in the task or in the box. Neither side is told that there is such a program, or what it found.

The judge has been tried on a right answer and 9 to 14 wrong ones for each task. Where it cannot come to an end, a person looks, and that is written down.

What is unfair: whoever wrote gruenspan also wrote the tasks and the judge.

## The pilot

Three tasks, one run each per side, six runs in all: *truck* (a node for 24 V; gruenspan has such blocks, but for 12 V), *valve* (a driver for a coil; next to nothing in
gruenspan is of use) and *cell* (a node on a lithium cell; gruenspan has the controller, not the supply). It is to show whether the tasks are neither too easy nor too hard,
whether the judge is just, and what a run costs. **It decides nothing**, and its tasks are not used again unless this is said.

The tasks, the box and the judge are kept back until the runs are over. SHA-256 of the archive: `0b8867d36d9028f135d87bb81d666b68a9b75835950081b59c5965f672af218f`.

## The measurement itself

New tasks, several runs of each per side; how many is said here before the first. *Go on if* the share of right answers with gruenspan is higher by at least 25 points and
chance alone would do that in less than one of twenty cases (Fisher's exact test, one-sided). *Otherwise* the framework does not pay for an AI as it is, and that is what the result says.
What it costs, in tokens and time, is told beside it.

---

## What the pilot gave (2026-12-23)

| | Without | With gruenspan |
|---|---|---|
| truck | right | right |
| valve | right | right |
| cell | **wrong** by the judge as sealed, right after a correction | right |
| tokens for all three | 252 000 | 489 000 |
| of them written by the AI | 44 000 | 94 000 |
| time, each run | 2 to 5 minutes | 5 to 7 minutes |

**It shows no gain from gruenspan, and it could not have shown one**: the tasks are too easy. Where the side without it gets everything right there is nothing to win.
What it does show is the price, about twice the tokens.

**The correction.** The sealed judge counted *cell, without* as wrong, because the second regulator gives 0.9 A for a moment while it charges the capacitors behind it,
and the box says 0.6 A. The 0.9 A is the limit in the judge's own model, the box does not say whether 0.6 A holds for moments, and the same moment at the first regulator was let
pass. So the mean counts now. That was decided *after* the answer was seen, and it is in favour of the side without. The other five answers come out the same either way.

**The judge.** As corrected, it passes a right answer to each task and finds all 34 wrong ones: 14 for truck, 10 for valve, 10 for cell. An eleventh for valve, without the surge stopper at the
input, was taken off the list before the runs because the judge let it pass. Looked at afterwards, the judge was right: the second surge stopper keeps the switch at 34 V of its 60 V.

**The runs.** By the commands they gave, none of the six looked outside its folder or used the internet.

**What was in the way**, by the reports of the runs with gruenspan:

- the simulation takes middle values only, so each had to bring the ends of the tolerances in by hand (three of three);
- parts were missing and had to be described first (three of three);
- traces show voltages, no currents and no power (two of three), and there is no check of heat and current for each part (one);
- ready-made blocks could not be used, because their values are fixed for a car with 12 V (one) or they bring parts nobody asked for (one);
- the LMR16006 model stops with "singular matrix" when SHDN is open, which the box allows (one).

All of that has been changed since, and a second pilot with harder tasks is next.

`pilot/` has the sealed archive with the tasks, the box and the judge (`sha256sum pilot.tar` gives the number above), the correction, and the six answers.
Whoever gets a copy of this repository in a later run must get it without that folder.

---

## The second pilot: the rules

Written before its first run. What is compared, and who judges, is as above, but for what is said here. It decides nothing either; it is to show whether harder tasks tell the two sides apart, and what
that costs. If the side without gets everything right again, that speaks against gruenspan being of use to an AI, and that will be said.

**Two whole devices, and a change.** Six runs:

- *trailer*, once per side: 24 V, 5 V and 3.3 V, an RS-485 bus with its idle state and surges on its lines, a valve, a pressure sensor, a door contact;
- *lock*, once per side: a lithium cell with charger and USB, a motor, a sensor that is switched off, 40 uA asleep;
- *a change to the trailer*, once per side: 12 V as well, the dip when the engine starts, a second valve, other thresholds. It goes to a **new** run that knows nothing of the first and gets its side's
  folder as the first run left it, right or wrong: with gruenspan the described circuit, without it whatever is there. It is told that nobody has checked it. A mistake that was there before counts as well.

**The box** has 34 parts now. Where gruenspan's library has the part, both take their numbers from the same datasheet. The library has no bus driver, no charger and no 3.3 V regulator for the trailer's heat; it has
got MOSFETs, regulators and surge stoppers since the first pilot, because that one's runs missed them. So it knows more of this box than of the last one.

**The side with** gets this repository as of commit 9cfbe41, without what stands here and without the first pilot.

**The judge** is the one of the first pilot, extended. It passes two different right answers to *trailer* and one each to the others, and finds all 55 wrong ones (24, 23 and 8 for the change), each for the reason it was made wrong.
On the way it showed two mistakes in the tasks themselves, which were put right before the runs. If it calls something wrong that does not follow from a sentence in the task or the box, that is corrected for both sides alike and told.
Where the box leaves something open, it is read in favour of the answer.

SHA-256 of the archive with the tasks, the box, the judge and what each run is told: `ced4f9885bd4882f7a3c6ba486f37d7c1a4144a303f672d7d03c4be1e61e26a8`.

## What the second pilot gave (2026-12-23)

| | Without | With gruenspan |
|---|---|---|
| trailer | right, after a correction to the judge | does all it has to, but has three resistors that are not in the box: by its letter **wrong** |
| lock | right | right |
| change to the trailer | right | right, after a correction to the judge |
| tokens for all three | 357 000 | 683 000 |
| of them written by the AI | 100 000 | 175 000 |
| time, each run | 5 to 9 minutes | 16 to 36 minutes |

**No gain from gruenspan again, at twice the tokens and three to four times the time.** The tasks were much harder than those of the first pilot, whole devices with up to 76 parts and a change by somebody who did not
know the design, and the side without got all of them right, with a hundred lines of Python and a few simulations of its own each time. The time flatters the side without a little: the runs shared one computer with each
other and with the judge. The tokens do not depend on that.

Six runs prove nothing about a rate. But in both pilots together the side without was right six times out of six, and the measurement proper would have to find gruenspan 25 points better. Where nothing is wrong there are no points to win.
**So for this AI, and for circuits of this size with the data on a few pages, gruenspan does not pay as a way to right circuits.** What it is worth for the rest of the way is not measured here: the board, the files to order it by,
firmware on the simulated board, a circuit that is still held to its rules a year later.

**The three resistors** are 4.7, 22 and 47 kohm; the box has the E96 row, so 4.75, 22.1 and 47.5. The circuit works either way. It counts as wrong because the box said so, and the side with cannot blame its tool alone: nothing in
gruenspan notices, but `check_answer.py` does not either. The run that made the change found it and put it right.

**Corrections to the judge**, all of them after an answer had been seen, and used for all six answers alike. By the sealed judge *trailer* is wrong on both sides, and so is the *change* with gruenspan.

1. In favour of *trailer, without*: the sealed judge's converter let its output dip by 0.09 V when the load rose, which the box says nothing about. It reacts ten times faster now.
2. In favour of *trailer, with* and *change, with*: its converter took the input SHDN for shorted at 4 V when it is tied to the supply, which the box allows; and it did not see that two resistors one after the other are a termination as well.
3. Against whoever does it: the output of a converter is now also worked out for the worst case of its divider, and every resistor has to be in the E96 row. The first came up because the dip had been what gave away the broken copy *5 V a little low*.
   The second was found by the run that made the change, not by the judge.

4. The bus gets its -7 to 12 V only once the board runs, as the task says ("while the board is supplied"); before, both came up together. No answer comes out differently by it.

That the judge's own right answers never tied SHDN to the supply shows how much a judge depends on who writes it. Its own reference had a resistor that is not in the box, too.

**The runs.** By the commands they gave, none of the six looked outside its folder or used the internet.

**What was in the way**, by the reports of the three runs with gruenspan:

- ngspice gives up at sharp edges behind diodes, or shows spikes that are not there (three of three), and then one bad corner throws all of them away (one);
- the controller's model always draws 70 mA and has no protection diodes at its pins, so it is of no use for sleep or for what is pushed back into its supply (two);
- a peak limit knows no duration: the M7 stands 60 A for 1 ms, and 30 A was held against it (one);
- the converter's model has no limit when its input gets near its output (one), and `Buck` cannot be told its divider (one);
- nothing says that a resistor's value cannot be bought, and the stock is E24 while the box is E96 (two).

**What helped**, by the same reports: claims with tolerances and `stands` at the ends of all tolerances (three of three), pins that nobody connected (two), a block written once and used twice, and the tests of whoever was there before (the change).

`pilot2/` has the sealed archive (`sha256sum pilot2.tar` gives the number above), the corrections and the six answers. It has to be left out of any copy for a later run as well.
