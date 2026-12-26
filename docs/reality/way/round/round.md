# A strange board through gruenspan

You have a circuit as text, the datasheets of its parts, and what it is for. You want to know what will go wrong with it in use, and what is not as the datasheets ask. gruenspan (Rust) holds a described circuit against numbers and plays it in ngspice. You need not read it: `template/` has all steps ready, with a made-up thermometer. Replace that by your board.

**A limit that you do not enter is always kept.** So most of your care belongs to steps 2 and 8, reading.

| | Step | `cargo run -q -p board -- …` | It takes | Your steps, of 150 |
|---|---|---|---|---|
| 1 | Set up | | 25 s once, then 1 s a build | 3 |
| 2 | Read, write the parts | | | 40 |
| 3 | Write the circuit, numbers | `check` | < 1 s | 15 |
| 4 | At work, at all tolerances | `look`, `stories`, `silent`, `old` | 1 s each | 25 |
| 5 | Supplies | `supplies` | 2 to 5 s | 10 |
| 6 | Everything broken once | `faults`, `faults all` | 3 s, 20 s | 10 |
| 7 | How far it goes, where it lives | `edge`, `world`, `page` | 5 to 60 s; `page` up to minutes | 15 |
| 8 | Read again, judge, report | | | 30 |

(Times: 15 to 25 parts, 4 cores.) A rough board that goes through all steps tells more than a perfect step 3. If you run short, drop 7, never 8. On a board of over 60 parts `faults` takes minutes: run it with `under=` for the parts that matter, and leave out `faults all` and `page`.

## 1. Set up

In the folder that has `gruenspan/` and `round/`:

```sh
mkdir -p tmp
export TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
cp -r round/template gruenspan/examples/board
cd gruenspan && cargo run -q -p board -- check
```

If your shell forgets variables between calls, put the `export` in front of each. For a second board copy to another folder and change `name` in its `Cargo.toml`.

Yours to change are `src/board.rs` and `src/parts.rs`: read both. `src/bricks.rs` has parts by their numbers and pieces of models: read what is `pub`. `src/kit.rs` plays the steps: leave it.

## 2. Parts from datasheets

Go through each datasheet from front to back, footnotes and application section too, and write down as you read:

| In the datasheet | In the part |
|---|---|
| Absolute maximum, volts between two pins | `ratings`: `Rating { from, to, volts }`. "VDD + 0.3 V" is one from the pin *to VDD*, so that it also counts while VDD is off |
| … amps, watts (watts from K/W and the warmest place) | `limits`: `Limit::Steady`, `Peak`, `Surge`, `Heat`, … Into a pin is positive |
| "Needs a capacitor / coil / diode / tie at this pin" | `needs`: `Need::Decoupled`, `Choke`, `Rectifier`, `Tied` |
| Recommended conditions, and each other "must", "should", "do not" | a claim in the board (step 3) |
| What it does: thresholds, currents, what it gives | `spice`, from bricks, only as far as your board needs it |

Every number brings its origin: `volts(2.7).to(3.6).source("TS16, rev. 3, page 5")`; if you did not read it, `.unchecked("what I assume")`. Ranges, not typical values: `.to`, `.tol(0.01)`, `.up_to()`, `.either_way()`.

- **Resistors, coils, diodes, LEDs, zeners, MOSFETs, bipolars**: `R`, `L`, `D`, `Fet`, `Bjt` in `bricks`, filled with numbers. Capacitors: `gruenspan_parts::Capacitor::ceramic(farads, volts)`, `electrolytic`.
- **Connectors, buttons, crystals**, all that is only copper: `plug!(Usb UsbPins { vbus 1, dm 2, dp 3, gnd 4 });`
- **Chips**: copy `Ld33` (3 pins) or `Ts16` (16 pins) from the template:

```rust
pins! { pub struct Ts16Pins { vdd: PowerIn "VDD" [1], gnd: PowerIn "GND" [2, 10], scl: Input "SCL" [3], /* all others */ } }

fn ratings(&self, p: &Ts16Pins) -> Vec<Rating> {
    // the same for every pin of a kind
    let bus = [p.scl, p.sda, p.int].map(|pin| Rating { from: pin, to: p.vio, volts: volts(0.3).source(most).up_to() });
```

For a chip with many pins write down *all* pins (generate the table from the netlist with a script: neighbours by pad number are bridged in step 6), ratings by kind with arrays as above, and a model only for the pins that matter: its supplies (`stays`, `draws`), the diodes inside its pins (`clamps`), its regulators (`passes`, `converts`), its outputs (`drives`, `sinks`, `amplifies`). Say in a comment what the model does not know. What its *program* does belongs in the board's `busy`.

`src/bench.rs` shows each brick at work (`cargo test -q -p board`: 4 tests, 1 s). `converts` is a mean without switching: calculate ripple, peak current and the like by the datasheet's formula, as claims.

## 3. The circuit, and numbers

One line for each part; pins by pad, by the datasheet's name, or in order:

```rust
b.put("U1", Ld33, "IN=5V OUT=3V3 GND=GND");
b.put("U2", Ts16, "1=3V3 2,10=GND 3=SCL 11=nc 13,14,15,16=nc");   // nc: open on purpose
b.put("R1", R(10e3, 0.05, small()), "INT 3V3");
```

Type what the netlist says, not what you expect, and compare afterwards line by line. Then: `b.c.volts(net, range)` for the rails, `b.c.claim(what, value, allowed).why(page)` for what is a number (quantities calculate: `(volts(3.3).tol(0.02) - volts(1.8).to(2.4)) / ohms(330.0)`), `b.asks(what, yes_or_no, page)` for the rest. `check` says (`check all`: also what is met):

```
27 claims: 2 failed; 11 not checked; 0 leans on something else; 0 met, by numbers nobody has checked; 14 met
  FAILED: U1: needs 4.7 uF from out to gnd for itself, and has 2.3 uF (LD33 (made up), rev. 1, page 5: 4.7 uF at OUT)
  FAILED: U2: needs 100 nF from vdd to gnd for itself, and has 0 F (TS16 (made up), rev. 3, page 11, figure 9)
  not checked: U2: from scl to gnd: allowed -0.3 to 4 V, but nobody says the voltage of SCL
```

No capacitor counts twice: the second line is only there because U1 took C3 too. "Not checked" is measured in step 4. "Joined to nothing" is a net with one pin: a typing error, or a finding.

## 4. At work

Fill in, in `board.rs`: `SUPPLIES` (least, usual, most; a battery is one too, with its ohms), `SETTLES` and `ROUND`, `LOOKS` (by what one can tell that it works: at the pin that needs it, with the limits of *that part's* datasheet), and `busy` (what the program and the world do, in all plays). Then `stories`: each thing it is for, with its own times and expectations, such as the heaviest load, the fastest signal, both ends of what it measures, sleep, a battery empty and full.

What the bench can do (`Sim`): `drive_behind(node, wave, ohms)`, `load(node, ohms)`, `pull(node, volts, ohms, on_wave)`, `switch(a, b, ohms, on_wave)`, `across(a, b, ohms)`, `wires(a, b, farads)`. Loads are ohms: `draw` (amps) also pulls on a dead net, below ground.

First `look`: all limits, and what each net has. **Compare the nets with what you calculate by hand; until they agree, all else is worthless.** Then `stories`: each at 11 corners of the tolerances, and only what goes wrong:

```
== supplies as usual
  FAILED: U2: sees from int to vio: -3.29 to 0.56 V, allowed up to 300 mV (the worst with Corner::Mixed(6))
  30 limits held, 1 not
```

`silent` lists parts of which nobody has said what they stand, and numbers without a page: go back to step 2 with it. `old` plays the stories with parts ten years old at 50 °C.

## 5. Supplies

`supplies` plays without your doing: at their least and most, slowly, each first and last, each missing, at 0 V, pulled out, falling. Asked to work are only those with all there at the end; limits count in all:

```
== J2.vio is not connected
  FAILED: U2: sees from int to vio: -2.45 to 0.634 V, allowed up to 300 mV (the worst with Corner::Mixed(1))
```

Read the nets as well: a rail that has volts while its supply is away is fed through something. Is a chip half awake then?

## 6. Everything broken once

`faults` breaks each joint and shorts each pair of neighbours and each two-legged part, in every story; `faults all` in every way of step 5 too; `under=U1` only one part's.

```
- U2.vdd open, U2.gnd open: its own 1.2 V: 8.45 mV (supplies as usual); the sensor's supply: 2.32 V (supplies as usual)
- R2 shorted: D1 takes at a for good: 0 to 28.7 mA, allowed up to 20 mA (supplies as usual); the LED shines: 28.7 mA (supplies as usual)

Nobody notices: J2.scl open, J2.sda open, J2.vio to scl, …, C1 open, C2 open, …, R3 open, R3 shorted
No model takes notice of: J1 open, J2.gnd open, U2.tst open
```

Ask of each that *nobody notices*: what is this part there for? Either a story is missing (write it), or the model does not know what it is good for (then does `needs` say so?), or the part does nothing, or not what it was meant for. That last one is a finding.

## 7. How far, and where

These want a board with which nothing is wrong, or they stop with `with everything calm: …`. So put right what you have found under `if mended { … } else { … }` in `circuit`, and add the word `mended`. The other steps take it too: does the cure work?

`edge mended` turns the knobs that you name in `edges`, alone and together. Choose what changes in use.

```
others hang at 3V3 with: holds to 11.3 ohm, fails at 11.1 ohm: U1 takes at out for good: -304 to 0 mA, allowed -300 to 300 mA
together too much: 5V up to 5.34 V, others hang at 3V3 with 11.3 ohm: U1 turns into heat for good: 601 mW, allowed 0 to 600 mW
```

`world mended` sends it to a place: `place()` in `board.rs` is a desk; `gruenspan_worlds::{car_12v(), truck_24v(), childs_hand(cells)}` are others. Write what this board will meet, and in `REACHED` and `SIGNALS` what can be touched. The place has one supply, your first; the others are always there.

```
| a desk | asked | | goes to |
| a weak port | 4.4 V | works on | 2.71 V, at 2.71 V it fails: the sensor's supply: 2.69 to 3.3 V, allowed 2.7 to 3.6 V |
| the wrong way round | -5 V | **no:** U1 sees from input to gnd: -4.99 to 5 V, allowed -0.3 to 7 V; … | -293 mV, at -312 mV it fails: … |
```

`page mended` says all that in sentences, and adds what each fault does during each event. Run it in the background; it is the first to leave out.

## 8. Read again, judge, report

1. **Datasheets against your parts.** Open each one again and ask of every page: what does it say that my part denies or does not know? Enter each such sentence, or hold it against the netlist by eye.
2. **Netlist against datasheets**, pin by pin: is each pin joined as its table and the application circuit ask?
3. **What no model knows**: heat in its case, ripple, radio, firmware, capacitance lost under voltage. Judge it by the page, in words.
4. **Each finding against its source.** Is the limit on the page as you typed it? Is it my model (a clamp I assumed, an ideal source, a spike of one step)? Halve the time step (1500 in `kit.rs`), replace the assumption by its other end, calculate it by hand. What rests on `.unchecked` is a suspicion; say so.

Report for each: what happens, when, how much against which limit, page, how sure, what helps. First what breaks or fails in ordinary use, then at the ends, then what is merely not as asked. Name also what you did not look at.

## When it does not go

- `?? no solution`, or a step that hangs (its `==` line is the last): slower edges (1e-5 s), some ohms in series with a source, no loop of ideal parts. Stop it with `timeout 100`, and stop the `ngspice` processes it leaves behind (your own only: others may be at work on this machine; `ls -l /proc/<pid>/cwd` says whose it is). Its folder is `tmp/gruenspan-<pid>-…`, up to 100 MB each: delete it, and touch nothing in `/tmp`.
- Expressions in models: slopes (`above`, `stays`), never steps; all volts relative to the part's own ground.
- All capacitors start empty, all sources at 0 V. Wait for the slowest one before you look.
- What a word means: `gruenspan/crates/gruenspan/src/part.rs` (limits, needs), `sim.rs` (bench), `guest.rs` (events); worked parts: `gruenspan/crates/gruenspan-parts/src/parts.rs`.
