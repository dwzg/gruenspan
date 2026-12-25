# can-node

A node on the CAN bus of a car with 12 V: ESP32-C3, CAN transceiver, and inputs for the ignition and the battery's voltage. It is
here to find out how much of a second board comes from blocks that were made for the first one,
[probe-wink](../probe-wink). The answer is in [docs/concept.md](../../docs/concept.md#the-way-there), step 4.

Nobody has made this board yet, and no chip has run its firmware.

Ten times a second, and at once when the ignition changes, it sends a frame of 4 bytes with the id 0x3A1 at 500 kbit/s: ignition (0 or 1),
the battery's voltage in mV (high byte first), and a count. The voltage may be 1.2 V off, most of it by the diode at the input. The LED shines
while the ignition is on.

Several nodes may be on one bus. Each has a number below 16, which is added to its ids: `Node::is`, 1 if nobody says anything.

Before that it looks at itself. If something is broken it sends one frame with the id 0x3B1: 1, how many suspects there are, and the numbers of the first six in `FAULTS` of `firmware/src/know.rs` (of the version that it runs),
or only a 2 if it knows no fault that looks like this. The last number stands for something beyond the plug. The LED then blinks as often as the number of the block in `BLOCKS`. Two pins are there only for this: IO1 measures the ignition a second time, and IO4 listens at the LED.

Later it listens. If for a second it gets no word out, hears nobody, and its CAN controller counts no errors, it gives way to its own echo: one of its own wires to the bus is cut. (If it had got a word out before, somebody may hold the bus instead.) If the others say for a second that the ignition is on, and here it looks off, it does not believe itself. And if with the ignition on nobody confirms for a second what it says, a wire of the bus is cut, its own or one further on, or it is alone: on the bench it will say that. No frame means that it saw nothing, and it does not see everything: about 64 of 165 faults go unnoticed, and some 11 of these do
harm. At the end of the bus, with its jumper closed, it is some 15: if the low line touches ground there and the harness is chafed, the resistor of 120 ohm burns.

Of the diodes at the bus, the surge stopper and the large capacitor there are two each, as the node cannot tell whether they are still there. Either may be broken, and nobody will know that it is.
The two dividers at the ignition have a diode each. They are for a battery the wrong way round: without them the controller's pins get 1.1 V below ground, and they stand 0.3.

| | |
|---|---|
| `src/lib.rs` | the node and its board |
| `src/scenes.rs` | what the node goes through, the car around it, and the reason for each part that nobody would miss |
| `firmware/src/know.rs` | what the firmware knows of its board. Written by `cargo run --release -p can-node --example knows` |
| `papers.md` | how far it goes, what each fault does and how to find it. Written by `cargo run --release -p can-node --example papers` |
| `names.json` | which part has which reference; kept, like a lock file |
| `design.json` | written by `cargo run -p can-node` |
| `parts/footprints/` | the footprints |
| `layout.json` | the finished board: places, tracks, vias. Made by `gruenspan-build`, which puts the files to order it by in `fab/` |
| `firmware/` | what the node does, for the chip and for the simulation. `src/board.rs` is written by `cargo run -p can-node` |
| `chip/` | the firmware with the pins of the ESP32-C3: `cd chip && cargo run --release` builds it and, with `espflash`, puts it on the board |
| `tests/` | the numbers, the bus in ngspice, the firmware on the simulated board, every fault in every scene, the finished board |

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
