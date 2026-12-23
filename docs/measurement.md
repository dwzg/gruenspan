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
