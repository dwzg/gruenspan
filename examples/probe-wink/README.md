# probe-wink

One module for each pop-up headlamp of a Ford Probe: a relay swaps the retractor's UP and DOWN lines. The circuit is that of
[dwzg/probe-wink](https://github.com/dwzg/probe-wink) (CERN-OHL-P-2.0).

| | |
|---|---|
| `src/lib.rs` | the module and its board |
| `names.json` | which part has which reference; kept, like a lock file |
| `design.json` | written by `cargo run -p probe-wink` |
| `parts/footprints/` | the footprints |
| `layout.json` | the finished board: places, tracks, vias. Made by Leiterbahn |
| `fills.json` | its filled ground, made by Leiterbahn too, until gruenspan can fill |
| `tests/numbers.rs` | the numbers, and mistakes they have to find |
| `tests/behaviour.rs` | the same in ngspice |
| `tests/board.rs` | the finished board, and broken ones the checker must not pass |

It has the parts, nets and layout rules of
[Leiterbahn's example](https://github.com/dwzg/leiterbahn/tree/main/examples/probe-wink), and asks in addition that every part the machine
fits is on the front.

## Licence

The circuit and the requirements are under CERN-OHL-P-2.0. The footprints in `parts/` were converted from KiCad's libraries
(CC-BY-SA 4.0 with KiCad's exception for designs), but for the pads of J2, which are probe-wink's own.
