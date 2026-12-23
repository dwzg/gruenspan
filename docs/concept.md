# Concept

2026-12-23. gruenspan grew out of [Leiterbahn](https://github.com/dwzg/leiterbahn), which turns a declared design into a checked board
without KiCad. gruenspan puts a framework in front of that: circuits as types, with their electrical limits and behaviour.
Everything is to be Rust in the end, the board part too.

## Why

An AI writes code well, but guesses at physics. On 300 board-level tasks with real datasheets the best model
[passed 8 %](https://arxiv.org/abs/2603.18102). What helps is an answer that is quick and exact: with a checker that names the
wrong pin, a small model [passed 81 %](https://arxiv.org/abs/2602.00510) of another benchmark. So everything here is made to give
such answers, each as early as it can be given:

| When | Finds |
|---|---|
| Compiler | a pin that is not there, units that do not fit, an interface not kept |
| Numbers | a wrong voltage, too much heat, a part that does not stand what it sees, a loose pin |
| Simulation | wrong behaviour |
| Finished board | a broken layout rule |

## How it is built

- **A part is a type** that says its pins, its reference letter and its footprint. More are abilities it may have: `ratings()`,
  `spice()`. One that is missing is reported, never taken for granted.
- **A block is a type** with fields for what may differ and `build()` for what it is made of. It returns ports.
- **An interface is a trait of your own** on top of `Block`. `Buck` and `Linear` are both a `Supply`, and one word changes one for the
  other. There is no inheritance: a circuit is *made of* others.
- **Behaviour is equations.** Current has no direction of call, so `spice()` writes elements and a solver works on all of them
  together. Step by step is for firmware.
- **Rules travel with the block.** The converter brings its datasheet's layout rules to every board it is used on.
- **Every number knows where it is from**: decided, from a source, or unchecked. The worst one wins through any calculation, so a
  report can say "met, by numbers nobody has checked".
- **Names stay.** `names.json` keeps which part is R7, as a lock file does.
- **`design.json` is open.** It is Leiterbahn's format 1, with one more kind of rule (`past`). Whatever writes it can use the placer,
  router and checker, and whatever reads it can use the framework.

A state is never better than what is known: *met*, *met by unchecked numbers*, *leans on something else* (firmware, say),
*not checked*, *failed*.

## What is taken over from Leiterbahn

| | Now | Later |
|---|---|---|
| Design file, requirements with reasons | in Rust, same format | |
| Router and placer | here, without the KiCad reader | |
| Reading footprints, pours, checker | in Rust, written anew (`gruenspan-board`) | |
| The build around placer and router | in Rust, written anew (`gruenspan-build`) | |
| Print, Gerber, assembly files | in Rust, written anew (`gruenspan-board`, `gruenspan-fab`) | |
| Work inside KiCad, skills and agents for it | stays in Leiterbahn | |

## The way there

1. **The framework** (here). *Tested by:* probe-wink comes out as in Leiterbahn, with the same parts and nets.
2. **The board without Python.** First the footprints and the checker, because the checker judges everything after it; then
   pours, Gerber, print and the build. *Go on if* both checkers say the same of good boards and of boards broken on purpose.
   *Footprints and checker are done (2026-12-23):* all 15,473 footprints of KiCad's libraries come out as in Leiterbahn. Both
   checkers found the same on 12,528 small random boards (291,055 findings), and said the same of 125 broken copies of two
   finished probe-wink boards. The length of a way through copper differs by up to 0.2 mm where several are about as short.
   *Pours are done (2026-12-23):* the two finished boards get the same copper as in Leiterbahn. So do 175 broken copies of them
   but for specks on 11, the largest 0.8 mm2: a spoke that reaches the ground or misses it by micrometres. Leiterbahn's checker
   finds nothing wrong with any of these pours.
   *The build is done (2026-12-23):* placer and router get the same problems as from Leiterbahn on 513 changed copies of the
   finished boards, but for two where two slivers of a fill have the same size and either may count as the larger. Of 24 placements of probe-wink 6
   come out with nothing wrong, from Leiterbahn 5, and its checker passes the board that gruenspan makes from nothing.
   *Print, Gerber and assembly files are done (2026-12-23):* on 57 of 58 changed boards every file draws the same as Leiterbahn's
   to 0.003 mm, once ties between equally good places for a text are broken alike; on the last one a text beside a round pad
   goes elsewhere. With that a board needs no Python any more.
3. **Numbers with sources**: each with document and page. *Go on if* probe-wink's report lists none to be looked up.
   *Done (2026-12-23):* it lists none. Of 34 claims 33 are met and one leans on the firmware. Some numbers were off, none by so much
   that a claim failed. What is still open: [datasheets.md](datasheets.md).
4. **A second board** from the same blocks. *Go on if* at least half of it is used without a change. *Otherwise* the blocks are cut
   wrongly, or the idea does not pay.
   *Done (2026-12-23):* [`can-node`](../examples/can-node), a CAN node for a car. 34 of its 41 fitted parts (83 %) come from five blocks of probe-wink
   without a changed line; the plug and the block `CanBus` are new. It was built from nothing with every requirement met. The number flatters:
   the board was chosen by who knew the blocks, and it is for the same car battery with the same controller. What did not fit:
   - `CarInput` and the first `CanBus` limited the length to the surge protector, and nothing said that the surge has to meet it first. The first
     layout had a bus line and the supply with the protector on a stub, and passed. probe-wink met it by luck. Now there is a rule for it (`past`);
     both blocks ask it of whatever will hang on their nets (`behind`).
   - Rules between blocks were written again for each board: the converter's way to the controller, USB pads, the ADC's filter. Now a joint
     brings them (`input.feeds(c, &converter)`). The settings for the board's maker were copied too, and are now in `gruenspan_parts::jlcpcb`.
   - `Controller` had its LED on IO7 whether the board wanted one or not. Now it is asked.
   - The simulation could not put a load between two nets.
   - The machine finds places and ways, but the guard of the bus was put in place by hand.
5. **Firmware against the simulated board**, where it is Rust as well. *Go on if* it finds mistakes, planted in the firmware or the
   circuit, that the compiler and the numbers let through.
   *Done for one board (2026-12-23):* can-node's firmware is written against `embedded-hal` and `embedded-can`. The same source is built for
   the ESP32-C3 and runs in `cargo test` on the board in ngspice, with a second node on the bus
   ([`gruenspan-bench`](../crates/gruenspan-bench)). All five planted mistakes are found: the ignition's input read the wrong way round,
   the factor of another divider, the CAN controller's two pins swapped, half the bit rate, and CAN high and low crossed at the plug.
   Who planted them also wrote the tests, so that says it can be done, not how much it finds in the wild. Two real ones came up by themselves:
   ngspice saw about every fifth fast edge late, which every simulation here suffered from, and the converter's model gave power for nothing once
   its input was gone. What is still open:
   - No chip has run it. `chip/src/main.rs`, which gives the firmware its pins, and the drivers of `esp-hal` are only compiled, not tried.
   - Nothing brings the node back once its controller has left the bus after too many errors, short of switching it off and on.
   - The bench knows pins, an analogue input, CAN and delays. No interrupts, no sleep, no radio, no I2C, no clocks that are off.
   - A node that nobody confirms repeats itself without a pause, and a long simulation of that takes minutes.
6. **The measurement**: the same tasks for an AI with and without this. *Go on if* clearly more boards come out right.
   *Begun (2026-12-23):* [the rules and the pilot](measurement.md). All six answers of the pilot are right, with one correction to the judge: its tasks are too easy to tell anything.
   What the runs with gruenspan complained of is done: the simulation goes to the ends of the tolerances, tells currents and heat, and
   holds each part against its limits; there are MOSFETs, regulators and surge stoppers in the library; the blocks' values can be set.
   A second pilot with whole devices and a change request gave the same: the side without gruenspan got all three right, at half the tokens. For circuits alone
   the framework does not pay for an AI. What it is worth from the circuit to a board that works has not been measured.

## Risks

- **The library is the work, not the framework.** A wrong number is worse than none, because a check then vouches for it.
- **Simple models.** A simulation that passes says the circuit does what the models say, and nothing more.
- **Ranges know nothing of each other.** Two nets that rise together look further apart than they ever are. Where that matters
  the block has to say so (`volts_between`). It makes false alarms, not false passes.
- **More to write** for a single board. It pays from the second one on.
