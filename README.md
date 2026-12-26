# gruenspan

> **This experiment is finished** (2026-12-26). We held gruenspan against eight real open-hardware boards with nine known mistakes. It found none that the same AI had not found without it.
> By rules that we had written before, that closes it: [what came out](docs/reality/result.md). The code works as described below, and is not developed further.

Electronics as code, in Rust. Parts and circuits are types. A type says once what is known about the thing: its pins, what
it stands, how it behaves, and what must be true of the board around it.

```rust
/// An NPN that switches a relay's coil, off while nobody drives it.
impl Block for CoilDriver {
    type Ports = CoilDriverPorts;

    fn build(&self, c: &mut Circuit) -> CoilDriverPorts {
        let relay = c.part("relay", RelayIm06);
        let switch = c.part("switch", Mmbta06);
        let catch = c.part("catch", Diode4148);

        c.join((rail, relay.coil_plus, catch.cathode));             // what is joined
        c.join((relay.coil_minus, switch.collector, catch.anode));

        c.claim("the coil gets", left, RelayIm06::PULLS_IN);        // what the numbers have to give
        c.require(path(catch.cathode, relay.coil_plus, 9.0),        // what must be true of the board
                  "a small loop of coil and flyback diode");
        ...
    }
}
```

(Shortened from [`circuits.rs`](crates/gruenspan-parts/src/circuits.rs).) From one circuit come:

| | |
|---|---|
| **Numbers** | Does each supply suit all that hang on it? Does each part stand what it sees, tolerances included? In milliseconds, before any layout |
| **Behaviour** | The same circuit in ngspice, as ordinary `cargo test`: in the middle of all tolerances and at their ends. Does each part outlive the currents, voltages and heat it sees? |
| **The board** | Parts, nets and layout rules as `design.json`, for placer, router and checker |

Some mistakes do not even compile: a pin the part does not have, amperes added to volts, a part without a footprint.

A simulation is a test bench around the circuit, and `stands` holds every part against what its datasheet says it takes:

```rust
let sim = Sim::new(&c)
    .drive_behind(p.lead, Wave::pulse(16.0, 60.0, 17e-3, 19e-3, 1e-5), ohms(2.0))   // a surge
    .draw(p.logic, Wave::Steady(0.28));
let runs = sim.corners(5, seconds(32e-3), seconds(5e-6))?;                          // middle, lows, highs, and 5 mixed
let report = stands(&runs, (25e-3, 32e-3));                                         // that stretch goes on for ever
assert!(report.ok(), "{report}");                                                   // {report:#} lists what is met as well
assert!(runs.iter().all(|t| t.of(p.logic).between(12e-3, 32e-3).min() > 3.0));
```

What a device goes through can be written as scenes. Then gruenspan attacks it: every pin off its pad, every two neighbours joined, one at a time, and the
surroundings turned up until it fails.

```rust
let s = sabotage(&c, &scenes(&c, &p), &c.faults(""))?;   // nobody notices input.reverse shorted: what is it there for?
let s = s.because("level.filter open", "against noise in the harness, of which no scene has any");
assert!(s.questions().is_empty(), "{s}");                // no part without a reason

let reach = car(&c, &p).reach()?;                        // the battery at: holds to 36 V, fails at 36.1 V: ...
let search = car(&c, &p).trouble(&reach, 64)?;           // together too much: sinks to 4.72 V, for 20 ms: ...
```

Where it is to live is somebody else's knowledge, and comes from a library. What a block has proven is kept, and the next version is held against it:

```rust
let stay = truck_24v().receive(&guest(&c, &p))?;         // the battery comes off while it is charged | 58 V | **no:** input.surge turns into heat ...
now.check("records/car-supply.json".as_ref())?;          // 0.1.1 after 0.1.0 is too little: 0.2.0 at least. breaks: ...
```

And a game asks which parts have to be there at all. One side takes parts out, the other looks for something in that world that kills what is left:

```rust
let grown = Grower::new(&car, build, guest).keep("plug", "the outside").grow(12)?;
println!("{grown}");                                     // converter.enable: nothing instead. converter.diode stays. Without it: ... needs a diode from GND to ...
```

The chip on the board can do more than run its program. It can pull at its own pins and look what the others do. What that tells about each fault is learned, and nobody writes the test:

```rust
let known = insider(&c, &p).learn(&c.faults(""), &corners, 60)?;     // 12 steps, 18 readings
std::fs::write("firmware/src/know.rs", known.to_rust())?;            // bus.ic.d open: "I do not even hear myself"
```

From all that a device writes its own papers, with a guide for whoever has to repair it: [can-node's](examples/can-node/papers.md).

## Where it stands

Finished as an experiment, and left as it is.

- **Works:** describing circuits, the numbers, the simulation, the design file. [`examples/probe-wink`](examples/probe-wink) is a
  real board described this way.
- **Works:** making the board: placing, routing, filling, printing and judging, until every layout rule and requirement is *met*
  or it is said which one is not ([`gruenspan-build`](crates/gruenspan-build)). For probe-wink that takes one to four minutes from nothing,
  and seconds after a small change.
- **Works:** the files to order it by: Gerber X2 and drill files, parts list, placement file and a drawing of each side
  ([`gruenspan-fab`](crates/gruenspan-fab)). No board has been made from them yet: look at them before you order.
- **Works:** every number that probe-wink's report rests on is from a datasheet, with document and page. What is still open:
  [docs/datasheets.md](docs/datasheets.md).
- **Works, for one board:** firmware against the simulated board. [`can-node`](examples/can-node)'s firmware is built for its chip and runs, the same
  source, in `cargo test` on the board in ngspice ([`gruenspan-bench`](crates/gruenspan-bench)). No chip has run it yet.
- **Works, for one board:** sabotage, the edge, and a car of three nodes. The models are simple ones, and only single faults are tried.
- **Works, as a question and not as a designer:** growing against an enemy. On can-node it takes out 12 of 39 parts, 5 of them wrongly by our own judgement.
- **Works, for one board, in simulation:** a device that knows itself. can-node's firmware pulls at its own pins and tells what is broken, or that it does not know. It saw 31 of 150 faults. Then gruenspan said
  where two spare pins should listen, and then it saw 47.
- **Works, for one board, in simulation:** what a part is worth as a witness. By that can-node's ignition input lost a transistor and five parts around it, got a second divider, and is right with an empty battery too.
- **Works, for one board, in simulation:** a node that hears its own bus wires come loose, with no part more: the two resistors at the ends of the bus tell it. And it believes the others about the ignition. Whether anybody confirms what it says tells it next to nothing more.
- **Works, as a question:** whether what happens to a device anyway would tell it that one of its guards is gone, before the day it is needed. For can-node in a car the answer was no, so it has three of its guards twice.
- **Dead, and worth it:** playing each two faults that do no harm alone. It found little that single faults do not say, but that a jumper is a setting, and that nobody had ever tried the board with it closed. Now a part says what may be set on it.
- **Works, for capacitors, resistors and coils:** age. Their makers say how far a value goes in a test, so a board can be played ten years older. can-node's second input capacitor could stand in for the first on a new board, and not on an old one. For what guards a board nobody gives such numbers.
- **Works, for two boards and one block:** a car and a truck to live in, and versions that are measured. We have not read the standards behind them, only what others say of them.

Why it is built this way, and what each idea came to: [docs/concept.md](docs/concept.md).

## Try it

Needs a recent stable Rust, and `ngspice` for the simulations.

```
cargo run -p probe-wink      # check the numbers, write examples/probe-wink/design.json
cargo run -p can-node        # a second board from the same blocks
cargo test                   # everything, simulations included
cargo doc --open -p gruenspan
```

To make the example's board, or look at the one that is there:

```
cd examples/probe-wink
cargo run --release -p gruenspan-build -- design.json            # keeps of layout.json what still fits; --anew: nothing
                                                                 # the files to order it by are in fab/
cargo run --release -p gruenspan-board -- judge design.json layout.json --footprints parts/footprints
```

## The crates

| | |
|---|---|
| `gruenspan` | The framework: quantities, parts, blocks, circuits, checks, simulation, the design file |
| `gruenspan-parts` | Parts and circuits that know of no board |
| `gruenspan-worlds` | Places to live in that know of no device: a car, a truck, what is electrical about a child's hand |
| `gruenspan-bench` | Firmware on a simulated board, by `embedded-hal` and `embedded-can` |
| `gruenspan-board` | Footprints, the finished board as geometry, the filling, the print, and the checker |
| `gruenspan-route` | Placer and router, taken over from Leiterbahn |
| `gruenspan-fab` | Gerber, drill files, parts list, placement, drawings |
| `gruenspan-build` | From a design to a checked board, with all of the above |

MIT. The probe-wink circuit is [CERN-OHL-P-2.0](https://github.com/dwzg/probe-wink), and most footprints in its example come from
KiCad's libraries ([licence](examples/probe-wink/README.md#licence)).
