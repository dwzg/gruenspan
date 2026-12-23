# can-node

A node on the CAN bus of a car with 12 V: ESP32-C3, CAN transceiver, and inputs for the ignition and the battery's voltage. It is
here to find out how much of a second board comes from blocks that were made for the first one,
[probe-wink](../probe-wink). The answer is in [docs/concept.md](../../docs/concept.md#the-way-there), step 4.

Nobody has made this board yet, and it has no firmware.

| | |
|---|---|
| `src/lib.rs` | the node and its board |
| `names.json` | which part has which reference; kept, like a lock file |
| `design.json` | written by `cargo run -p can-node` |
| `parts/footprints/` | the footprints |
| `layout.json` | the finished board: places, tracks, vias. Made by `gruenspan-build`, which puts the files to order it by in `fab/` |
| `tests/` | the numbers, the bus in ngspice, the finished board |

## The plug (JST XH, 6 pins)

| Pin | On the board | |
|---|---|---|
| 1 | 12V | battery, 9 to 16 V, behind a fuse in the lead |
| 2 | GND | |
| 3 | IGN | ignition |
| 4, 5 | H, L | CAN high and low |
| 6 | SH | shield. It is on the board's ground: connect it at one node of the bus only |

If the node is at the end of the bus, close the solder jumper marked 120R. The pads on the back are for the programmer: EN, BOOT, D-, D+,
3V3, GND.

Before you order: the turns of the SO-8 and of the two SOT-23 in the placement file have to be looked at in the assembler's preview. The plug is
soldered by hand.

## Licence

The footprints in `parts/` were converted from KiCad's libraries (CC-BY-SA 4.0 with KiCad's exception for designs).
The rest is under the repository's MIT licence.
