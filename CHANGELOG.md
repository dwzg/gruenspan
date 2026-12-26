# Changelog

## Unreleased

- `gruenspan`: `models::Models` reads models that somebody else has written, in the language of ngspice, with what the part stands in lines that begin with `*!`. `Circuit::play_with` puts them in the place of the parts' own. The example `strangers` of can-node has sixteen.
- `gruenspan-parts`: five models mended by what those have shown. A surge stopper has a voltage for good, the relay has limits, the ESP32-C3's pins leak either way, the 2N7002 begins at its threshold, and the LMR16006 dies without its diode. A board that passed may fail now: in a truck with a full battery, 31.2 V are too much for a stopper for 30 V.
- `gruenspan`: `Scene::ebbs`, for a scene that ends before the capacitors are empty: what is left in them is no voltage for good. All events that pass are played like that.
- `gruenspan`: where ngspice's steps get too small, it looks less closely at picoamperes. Some boards had no solution for that.
- `gruenspan-parts`: the models are mended where two readers with the datasheets found them wrong, in 51 points (the example `models` of can-node). Pins of chips have limits, the LMR16006 needs its boot capacitor and starts and stops where it should, the coil saturates, diodes, LED and NPN follow their datasheets, surge stoppers and guards take more in a short pulse and less when hot, electrolytic capacitors leak and have a limit for their ripple. A board that passed may fail now.
- `gruenspan`: `Limit::PulseAt`, heat in one way through a part that has several. A pin that is declared `open` is not asked for its voltage.
- `gruenspan`: ngspice takes sharper steps (`trtol=2`). Where a regulator shut, the voltage behind it went on by itself, by 0.2 V. It costs up to a third more time.
- `gruenspan-parts` is 0.1.1: `CarSupply` goes further in four things that happen to it, as its models do.
- `gruenspan-parts`: `SupplySense::below`, a diode for a divider that hangs before the one against a reversed battery.
- `gruenspan`: a guest goes on with what it does (`Guest::busy`) while something happens from which it only has to recover. Before it did nothing until all was over.
- `gruenspan-parts`: the SN65HVD233 gives 250 mA at most, and lets 1 mA through backwards, as its datasheet says. Before a battery at the bus fed the supply through it.
- `gruenspan`: `proof::Bench` finds the fewest tests that show, from outside and with a supply and a meter, what breaks unnoticed. It also gives the limits for tests that somebody else has thought of (`limits`), and plays them (`reads`, `hurts`). `page::asleep` lists what breaks unnoticed. The example `house` of can-node has tests for three boards.
- `gruenspan`: `page::Page::of` writes a page about a guest in a place: how far its supply goes, what each fault does, what breaks unnoticed and shows later, what it draws. The example `page` has the toys' own pages.
- `gruenspan`: `Circuit::pin` finds a pin by its name in the program: `converter.ic.enable`.
- `gruenspan-parts`: the model of the 5.6 V zener is as soft as its datasheet says. The example `word` plays 134 sentences that a designer has written about two toys.
- `gruenspan`: `harm`: what a guest does to its place. `Surroundings::demands` says what a place asks for itself, `Surroundings::suffers` holds each single fault against it.
- `gruenspan-parts`: linear regulators give less into a short and turn themselves off when they get too hot. Before they gave twice what they carry, for ever.
- `gruenspan`: a place says what its supply has in series (`Surroundings::behind`), and `Event::joins` joins any two things that a guest calls `reached`. `Surroundings::happens` names what happens to a guest.
- `gruenspan-worlds`: `childs_hand`, as far as it is electrical.
- `gruenspan`: numbers that get old: `Quantity::drifts`, `Life`, `Age`. `Sim::aged` and `Guest::aged` play a part, a block or all of a circuit so many years older, and `Sim::ageing` says of whom nobody knows how.
- `gruenspan-parts`: electrolytic capacitors have losses. `CarInput::for_24v` therefore has two of them, and the right size.
- `gruenspan`: quantities with units and origins, parts, blocks, circuits, checks by numbers, simulation with ngspice, `design.json`.
- `gruenspan`: the rule `past(guard, a, b, stub)`: what comes in at `a` meets the guard before it reaches `b`. A limit on the length
  cannot say that. With `behind(guard, pin, stub)` a block asks it of all that joins its net from outside. The simulation takes a resistor between two nets (`Sim::across`).
- `gruenspan`: ngspice no longer sees some fast edges late. Without help it stepped over about every fifth one.
  `Sim::pull` and `Sim::switch` tie nets together for as long as a wave says.
- `gruenspan-bench`: firmware written against `embedded-hal` and `embedded-can` on a simulated board: pins, an analogue input, CAN with
  other nodes on the bus, the loss of the supply.
- `gruenspan-parts`: the model of the LMR16006 takes the power that it gives, also when its input goes, and has the soft start.
- `gruenspan-parts`: the parts and circuits of probe-wink, for any board. Its numbers are from datasheets, with document and page
  (`docs/datasheets.md`).
- `gruenspan-route`: placer and router of Leiterbahn 0.47.0 (commit `9ed6157`), without its KiCad reader. `race` tries several orders of
  the nets side by side.
- `gruenspan-board`: reads footprints (its own format and KiCad's), puts a finished board together as geometry and judges it
  against the design. It fills the pours and prints references and texts itself. The program `gruenspan-board` has `judge`,
  `problems` and `take`. After Leiterbahn 0.47.0, written anew. Unlike there, the gaps asked for between nets are compared with
  the board's rules, and a pour keeps its own net's clearance from a plated hole that has no copper round it. A text by a part
  without a courtyard keeps off all its pads, not only the first.
- `gruenspan-fab`: Gerber X2, Excellon, parts list, placement file and drawings from the geometry that was checked. After
  Leiterbahn 0.47.0. Unlike there, a drawing also shows what hangs over the board's edge.
- `gruenspan-build`: from `design.json` to a checked board, as `layout.json`, `verdict.json` and the files to order it by in `fab/`:
  places, routes, fills, prints, judges, and keeps of an earlier layout what still fits. After Leiterbahn 0.47.0. It makes 24
  placements at most, not 12.
- `gruenspan-parts`: `CanBus`, a CAN transceiver with its guard and a termination to solder in.
- `gruenspan-parts`: joints between circuits (`feeds`, `measures`, `talks_usb`, `comes_in`), which join the nets and bring the rules for the way
  between them; `jlcpcb`, what every board made there starts from.
- `examples/can-node`: a second board, from the blocks of the first one and `CanBus`, with firmware.
- `examples/probe-wink`: the board of Leiterbahn's example, from blocks, with its finished layout.
