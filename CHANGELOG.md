# Changelog

## Unreleased

- `gruenspan`: quantities with units and origins, parts, blocks, circuits, checks by numbers, simulation with ngspice, `design.json`.
- `gruenspan`: the rule `past(guard, a, b, stub)`: what comes in at `a` meets the guard before it reaches `b`. A limit on the length
  cannot say that. The simulation takes a resistor between two nets (`Sim::across`).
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
- `examples/can-node`: a second board, from the blocks of the first one and `CanBus`.
- `examples/probe-wink`: the board of Leiterbahn's example, from blocks, with its finished layout.
