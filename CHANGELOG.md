# Changelog

## Unreleased

- `gruenspan`: quantities with units and origins, parts, blocks, circuits, checks by numbers, simulation with ngspice, `design.json`.
- `gruenspan-parts`: the parts and circuits of probe-wink, for any board.
- `gruenspan-route`: placer and router of Leiterbahn 0.47.0 (commit `9ed6157`), without its KiCad reader.
- `gruenspan-board`: reads footprints (its own format and KiCad's), puts a finished board together as geometry and judges it against
  the design. It fills the pours itself. The program `gruenspan-board` has `judge`, `problems` and `take`. After Leiterbahn 0.47.0, written anew.
  Unlike there, the gaps asked for between nets are compared with the board's rules, and a pour keeps its own net's clearance
  from a plated hole that has no copper round it.
- `examples/probe-wink`: the board of Leiterbahn's example, from blocks, with its finished layout.
