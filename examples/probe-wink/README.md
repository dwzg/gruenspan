# probe-wink

One module for each pop-up headlamp of a Ford Probe: a relay swaps the retractor's UP and DOWN lines. The circuit is that of
[dwzg/probe-wink](https://github.com/dwzg/probe-wink) (CERN-OHL-P-2.0).

| | |
|---|---|
| `src/lib.rs` | the module and its board |
| `names.json` | which part has which reference; kept, like a lock file |
| `design.json` | written by `cargo run -p probe-wink` |
| `tests/numbers.rs` | the numbers, and mistakes they have to find |
| `tests/behaviour.rs` | the same in ngspice |

It has the parts, nets and layout rules of
[Leiterbahn's example](https://github.com/dwzg/leiterbahn/tree/main/examples/probe-wink), and asks in addition that every part the machine
fits is on the front.
