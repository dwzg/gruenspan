# The papers of can-node

Written by `cargo run --release -p can-node --example papers` from the circuit and its [scenes](src/scenes.rs). As good as the models are, and in the middle of all tolerances but where a scene says otherwise.

## How far it goes

Each of these alone, with all others as on any day:

- the battery at: holds to 30.7 V, fails at 30.8 V: input.surge sees from cathode to anode for good: 30.1 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30.1 V, allowed up to 30 V
- sinks to: holds to 0 V, the end of the scale
- for: holds to 20 ms, the end of the scale
- a harness with: holds to 50 ohm, the end of the scale
- a controller that takes: holds to 594 mA, fails at 596 mA: converter.ic takes at sw for good: -602 to 0 mA, allowed -600 to 0 mA
- a bus with: holds to 32.8 ohm, fails at 32.7 ohm: a word on the bus: 1.5 V, allowed 1.5 to 3 V

Harmless one by one, and too much together:

- sinks to 4.02 V, for 15.1 ms: the controller's supply: 1.06 to 3.29 V, allowed 3 to 3.6 V
- a harness with 23 ohm, a controller that takes 380 mA: the controller's supply: 2.24 to 3.29 V, allowed 3 to 3.6 V; input.bulk turns into heat for good: 16.5 mW, allowed 0 to 15.7 mW; input.bulk2 turns into heat for good: 16.5 mW, allowed 0 to 15.7 mW; converter.ic takes at sw for good: -365 to 0.785 mA, allowed -600 to 0 mA

127 combinations were tried. That no other is here is no proof that there is none.

## Where it lives

Sent to [places](../../crates/gruenspan-worlds/src/lib.rs) that know nothing of it. "asked" is played with all values in the middle, at their lowest and at their highest; how far it goes, in the middle.

### a car with 12 V

| a car with 12 V | asked | | goes to |
|---|---|---|---|
| an ordinary day | 14 V | works on | 14 V, the end of the scale |
| the battery is low | 6 V | works on | 4.4 V, at 4.38 V it fails: the controller's supply: 2.99 to 3.43 V, allowed 3 to 3.6 V |
| the battery is full | 16 V | works on | 30.8 V, at 30.8 V it fails: input.surge sees from cathode to anode for good: 30 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30 V, allowed up to 30 V |
| the alternator's regulator is broken | 18 V | recovers | 30.8 V, at 30.8 V it fails: input.surge sees from cathode to anode for good: 30 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30 V, allowed up to 30 V |
| a fuse blows somewhere else | 4.5 V | recovers | 0 V, the end of the scale |
| the engine starts, warm | 8 V | works on | 4.35 V, at 4.32 V it fails: the controller's supply: 2.98 to 3.3 V, allowed 3 to 3.6 V |
| the engine starts, ice-cold | 3 V | recovers | 0 V, the end of the scale |
| the battery comes off while it is charged | 35 V | recovers | 39.6 V, at 39.7 V it fails: mcu.ic sees from io0 to gnd: 0 to 3.61 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: 0 to 3.61 V, allowed -0.3 to 3.6 V |
| the battery is the wrong way round | -14 V | recovers | -42.8 V, at -42.9 V it fails: mcu.ic sees from io0 to gnd: -0.3 to 1.27 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: -0.3 to 1.27 V, allowed -0.3 to 3.6 V |
| a loose contact, for | 200 ms | recovers | 400 ms, the end of the scale |
| the supply is cut off beside a motor | -150 V | recovers | -227 V, at -228 V it fails: mcu.ic sees from io0 to gnd: -0.3 to 1.27 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: -0.3 to 1.27 V, allowed -0.3 to 3.6 V |
| somebody beside it is switched off | 112 V | works on | 336 V, the end of the scale |
| a signal's line is chafed and touches the battery's | 16 V | recovers | 24 V, at 24 V it fails: bus.guard sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 24 V, allowed -24 to 24 V; bus.guard2 sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard2 sees from two to gnd for good: 24 V, allowed -24 to 24 V |
| a signal's line is chafed and touches ground | 0 V | recovers | 0 V, the end of the scale |
| somebody helps with a truck's battery | 24 V | recovers | 30.8 V, at 30.9 V it fails: input.surge sees from cathode to anode for good: 30.1 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30.1 V, allowed up to 30 V |

### a truck with 24 V

| a truck with 24 V | asked | | goes to |
|---|---|---|---|
| an ordinary day | 28 V | works on | 28 V, the end of the scale |
| the battery is low | 10 V | works on | 4.43 V, at 4.38 V it fails: the controller's supply: 2.99 to 3.43 V, allowed 3 to 3.6 V |
| the battery is full | 32 V | **no:** input.surge sees from cathode to anode for good: 31.2 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 31.2 V, allowed up to 30 V | 30.8 V, at 30.8 V it fails: input.surge sees from cathode to anode for good: 30 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30 V, allowed up to 30 V |
| the alternator's regulator is broken | 36 V | **no:** input.surge sees from cathode to anode for good: 35.2 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 35.2 V, allowed up to 30 V | 30.8 V, at 30.8 V it fails: input.surge sees from cathode to anode for good: 30 V, allowed up to 30 V; input.surge2 sees from cathode to anode for good: 30 V, allowed up to 30 V |
| a fuse blows somewhere else | 9 V | recovers | 0 V, the end of the scale |
| the engine starts, warm | 10 V | works on | 1.91 V, at 1.86 V it fails: it knows that the ignition is on: 0.357 to 2.54 V, allowed 0.359 to 3.6 V |
| the engine starts, ice-cold | 6 V | recovers | 0 V, the end of the scale |
| the battery comes off while it is charged | 58 V | **no:** mcu.ic sees from io0 to gnd: 0 to 5.27 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: 0 to 5.27 V, allowed -0.3 to 3.6 V; input.surge turns into heat within 100 ms: 182 W, allowed 0 to 100 W; input.surge turns into heat within 400 ms: 116 W, allowed 0 to 39 W; input.surge2 turns into heat within 100 ms: 182 W, allowed 0 to 100 W; input.surge2 turns into heat within 400 ms: 116 W, allowed 0 to 39 W | 39.5 V, at 39.7 V it fails: mcu.ic sees from io0 to gnd: 0 to 3.61 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: 0 to 3.61 V, allowed -0.3 to 3.6 V |
| the battery is the wrong way round | -28 V | **no:** with everything at its highest: mcu.ic sees from io0 to gnd: -0.316 to 2.54 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: -0.316 to 2.54 V, allowed -0.3 to 3.6 V | -42.9 V, at -43.1 V it fails: mcu.ic sees from io0 to gnd: -0.3 to 2.54 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: -0.3 to 2.54 V, allowed -0.3 to 3.6 V |
| a loose contact, for | 200 ms | recovers | 400 ms, the end of the scale |
| the supply is cut off beside a motor | -600 V | recovers | -689 V, at -693 V it fails: mcu.ic sees from io0 to gnd: -0.3 to 2.54 V, allowed -0.3 to 3.6 V; mcu.ic sees from io1 to gnd: -0.3 to 2.54 V, allowed -0.3 to 3.6 V |
| somebody beside it is switched off | 112 V | works on | 336 V, the end of the scale |
| a signal's line is chafed and touches the battery's | 32 V | **no:** bus.guard sees from one to gnd for good: 31.6 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 31.6 V, allowed -24 to 24 V; bus.guard turns into heat from one to gnd within 2 ms: 57.9 W, allowed 0 to 21.2 W; bus.guard turns into heat from two to gnd within 2 ms: 57.9 W, allowed 0 to 21.2 W; bus.guard2 sees from one to gnd for good: 31.6 V, allowed -24 to 24 V; bus.guard2 sees from two to gnd for good: 31.6 V, allowed -24 to 24 V; bus.guard2 turns into heat from one to gnd within 2 ms: 57.9 W, allowed 0 to 21.2 W; bus.guard2 turns into heat from two to gnd within 2 ms: 57.9 W, allowed 0 to 21.2 W | 23.9 V, at 24 V it fails: bus.guard sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 24 V, allowed -24 to 24 V; bus.guard2 sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard2 sees from two to gnd for good: 24 V, allowed -24 to 24 V |
| a signal's line is chafed and touches ground | 0 V | recovers | 0 V, the end of the scale |

## What breaks it

In the scenes works, starts, parked, surge, harness, reversed, gap: 165 faults: 103 noticed, 48 by nobody, 14 nobody can tell of.

| Fault | What it does | Parts it takes with it |
|---|---|---|
| converter.coil open | the controller's supply: -58.9 to 0.0317 V; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.guard, bus.guard2, bus.ic, bus.quiet, bus.small, converter.cout, converter.cout2, converter.diode, converter.ic, mcu.bulk, mcu.ic, mcu.small |
| converter.diode open | the controller's supply: -58.8 to 0.0306 V; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 5.9 mV; EN waits for the supply: never | bus.guard, bus.guard2, bus.ic, bus.quiet, bus.small, converter.cout, converter.cout2, converter.ic, mcu.bulk, mcu.ic, mcu.small |
| input.reverse shorted | it knows the battery: 800 mV; the controller's supply: -0.645 to 3.29 V | bus.ic, converter.ic, input.bulk, input.bulk2, input.surge, input.surge2, mcu.ic |
| converter.ic.vin to sw | the controller's supply: 11.4 to 11.6 V; a word on the bus: 6.95 to 6.96 V; it hears silence: 11.5 V; IO2, IO8 and IO9 are high, so it starts its program: 11.6 V | bus.ic, converter.coil, converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| converter.ic.fb open | the controller's supply: 10.5 to 10.9 V; a word on the bus: 6.38 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V | bus.ic, converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| converter.ic.gnd to fb, converter.divider.low shorted | the controller's supply: 10.5 to 10.9 V; a word on the bus: 6.38 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V | bus.ic, converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| converter.divider.high open | the controller's supply: 10.5 to 10.9 V; a word on the bus: 6.38 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V | bus.ic, converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| input.surge shorted, input.bulk shorted, input.surge2 shorted, input.bulk2 shorted, converter.cin shorted, converter.cin2 shorted, converter.cin3 shorted | the controller's supply: -644 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; it knows the battery: 45.4 mV; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.ic, input.reverse, mcu.ic |
| converter.boot open | the controller's supply: -644 to 31.6 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: -441 to 0 uV; EN waits for the supply: never | bus.ic, converter.ic, mcu.ic |
| ear.divider.high shorted | it knows that the ignition is on: 12 V; it knows that the ignition is off: 1.4 V | ear.below, ear.filter, mcu.ic |
| twin.divider.high shorted |  | mcu.ic, twin.below, twin.filter |
| input.reverse open | the controller's supply: -644 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; it knows the battery: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.ic.cb open | the controller's supply: -645 to 31.6 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: -441 to 0 uV; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.ic.vin open | the controller's supply: -644 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.ic.sw open | the controller's supply: -642 to 32.7 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 to 546 uV; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.ic.cb to gnd | the controller's supply: -643 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: -148 to 0 uV; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.ic.fb to shutdown | the controller's supply: -644 to 33.2 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 1.51 to 1.56 mV; EN waits for the supply: never | bus.ic, mcu.ic |
| converter.boot shorted | the controller's supply: -0.642 to 1.04 V; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 224 to 956 mV; EN waits for the supply: never | bus.ic, mcu.ic |
| plug.battery open | the controller's supply: -644 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; it knows the battery: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.ic, mcu.ic |
| plug.battery to gnd | the controller's supply: -644 to 31.7 mV; a word on the bus: 0 V; it hears silence: 0 V; it knows the battery: 37.5 to 37.7 mV; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never | bus.ic, mcu.ic |
| plug.ignition to high | a word on the bus: 3.97 V | bus.guard, bus.guard2 |
| converter.diode shorted | the controller's supply: -135 to 64.8 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 13.5 mV; EN waits for the supply: never | converter.ic |
| converter.cout shorted, converter.cout2 shorted, mcu.small shorted, mcu.bulk shorted, bus.ic.gnd to vcc, bus.small shorted | the controller's supply: 11.5 to 13.5 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 13.5 mV; EN waits for the supply: never | converter.ic |
| mcu.ic.io10 to io20 | a word on the bus: 0 V; it hears a word: 1.65 V | bus.ic |
| level.divider.high shorted | it knows the battery: 11.7 V | mcu.ic |
| level.divider.low open | it knows the battery: 3.76 to 3.87 V | mcu.ic |
| ear.divider.low open | it knows that the ignition is on: 1.36 to 3.95 V; it knows that the ignition is off: 673 to 763 mV | mcu.ic |
| ear.filter open |  | mcu.ic |
| ear.below open |  | mcu.ic |
| twin.divider.low open |  | mcu.ic |
| twin.filter open |  | mcu.ic |
| twin.below open |  | mcu.ic |
| converter.divider.high shorted | the controller's supply: 754 to 765 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 764 to 765 mV; EN waits for the supply: never |  |
| converter.divider.low open | the controller's supply: 754 to 765 mV; a word on the bus: 0 V; it hears silence: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 765 mV; EN waits for the supply: never |  |
| mcu.ic.v33 open | the controller's supply: -9.39 to 0.00281 V; EN waits for the supply: never |  |
| mcu.ic.en open | EN waits for the supply: never |  |
| mcu.ic.io7 open | its light: 0 A |  |
| mcu.ic.io8 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.gnd open | the controller's supply: 0 V |  |
| mcu.ic.io10 open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| mcu.ic.io20 open | it hears silence: 0 V |  |
| mcu.ic.io3 open | it knows the battery: 0 V |  |
| mcu.ic.io2 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.io0 open | it knows that the ignition is on: 0 V; it knows that the ignition is off: 3.01 V |  |
| mcu.ic.v33 to en, mcu.pull_en shorted | EN waits for the supply: -1.32 ms |  |
| mcu.ic.en to io4 | EN waits for the supply: never |  |
| mcu.ic.io7 to io8 | IO2, IO8 and IO9 are high, so it starts its program: 1.89 to 3.29 V |  |
| mcu.ic.io9 to gnd | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.gnd to io10, bus.ic.d to gnd | silence on the bus: 1.99 V; it hears silence: 0 V; it keeps off the bus: 0 to 1.99 V |  |
| mcu.ic.io3 to io2 | it knows the battery: 2.94 V |  |
| mcu.ic.io0 to gnd, ear.divider.low shorted, ear.filter shorted, ear.below shorted | it knows that the ignition is on: 0 V |  |
| mcu.wait open | EN waits for the supply: -1.32 ms |  |
| mcu.wait shorted | EN waits for the supply: never |  |
| mcu.pull_en open | EN waits for the supply: never |  |
| mcu.strap2 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.strap8 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.led open | its light: 0 A |  |
| mcu.led shorted | its light: 0 A |  |
| mcu.led_r open | its light: 0 A |  |
| mcu.led_r shorted | its light: 24.6 mA |  |
| bus.ic.d open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| bus.ic.gnd open | a word on the bus: 0 V; it hears silence: 0 V |  |
| bus.ic.vcc open | a word on the bus: 0 V; it hears silence: 0 V |  |
| bus.ic.r open | it hears silence: 0 V |  |
| bus.ic.canl open | a word on the bus: 0 V |  |
| bus.ic.canh open | a word on the bus: 0 V |  |
| bus.ic.slope open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| bus.ic.vcc to r | it hears a word: 3.29 V |  |
| bus.ic.r to loopback | it hears silence: 657 uV |  |
| bus.ic.canl to canh, bus.guard.one to two, bus.guard2.one to two, plug.high to low | a word on the bus: 843 uV; it hears a word: 3.29 V |  |
| bus.ic.canh to slope | a word on the bus: 1.24 V |  |
| bus.guard.one to gnd, bus.guard2.one to gnd | a word on the bus: 1.27 mV; it hears a word: 3.29 V |  |
| bus.slope open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| bus.quiet shorted | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| level.divider.high open | it knows the battery: 0 V |  |
| level.divider.low shorted, level.filter shorted | it knows the battery: 0 V |  |
| plug.ignition open | it knows that the ignition is on: 0 V |  |
| plug.high open | a word on the bus: 0 V |  |
| plug.low open | a word on the bus: 0 V |  |
| plug.gnd to ignition | it knows that the ignition is on: 0 V |  |
| ear.divider.high open | it knows that the ignition is on: 0 V |  |

## What nobody misses, and why

- input.surge open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- input.bulk open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- input.surge2 open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- input.bulk2 open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- converter.ic.gnd open: not known: no datasheet says what the chip does without its ground, and its model goes on as if it had it
- converter.ic.shutdown open: the converter pulls the pin up by itself: the resistor could go
- converter.ic.shutdown to vin: it runs, but TI recommends 100 k between the pin and VIN to protect it
- converter.enable shorted: it runs, but TI recommends 100 k between the pin and VIN to protect it
- converter.cin open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cin2 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cin3 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.enable open: the converter pulls the pin up by itself: the resistor could go
- converter.coil shorted: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cout open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cout2 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- mcu.ic.io4 open: it only listens, to tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- mcu.ic.io9 open: then the pull-up inside is alone, and that is enough
- mcu.ic.io1 open: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either
- mcu.ic.io8 to io9: high at the start is what they have to be, and nobody uses them later
- mcu.ic.io2 to io1: IO2 has to be high at the start, and its 10 k are stronger than a divider of 100 k
- mcu.ic.io1 to io0: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either
- mcu.small open: tracks have no inductance here; its datasheet asks for the capacitor
- mcu.bulk open: tracks have no inductance here; its datasheet asks for the capacitor
- mcu.strap2 shorted: high at the start is what they have to be, and nobody uses them later
- mcu.strap8 shorted: high at the start is what they have to be, and nobody uses them later
- mcu.strap9 open: IO9 has a pull-up of its own, 45 k: this one is for noise
- mcu.strap9 shorted: only who pulls BOOT low to load a program would notice, and no scene does
- bus.ic.loopback open: the transceiver pulls it down by itself, with 100 k: page 21, table 2
- bus.ic.loopback to canl: with the low line at ground there is still enough between the two
- bus.guard.two to gnd: with the low line at ground there is still enough between the two
- bus.guard2.two to gnd: with the low line at ground there is still enough between the two
- plug.low to shield: with the low line at ground there is still enough between the two
- bus.guard.one open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- bus.guard.two open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- bus.guard.gnd open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- bus.small open: tracks have no inductance here; its datasheet asks for the capacitor
- bus.slope shorted: without a resistor it is as fast as it can be, and too fast is only what somebody hears who listens to the harness
- bus.end open: the termination is not soldered in, and one more is not too much for the bus
- bus.ends shorted: the termination is not soldered in, and one more is not too much for the bus
- bus.quiet open: the transceiver pulls its input up by itself, with 100 k: this one is for noise
- bus.guard2.one open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- bus.guard2.two open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- bus.guard2.gnd open: there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is
- level.filter open: against noise in the harness, of which no scene has any
- twin.divider.high open: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either
- twin.divider.low shorted: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either
- twin.filter shorted: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either
- twin.below shorted: a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either

Nobody can tell of: mcu.ic.io18 open, mcu.ic.io19 open, mcu.ic.io18 to io19, mcu.ic.io19 to io3, bus.end shorted, bus.ends open, plug.gnd open, plug.shield open, en.pad open, boot.pad open, dm.pad open, dp.pad open, t3v3.pad open, tgnd.pad open.

## How to find a fault

With a voltmeter at the plug and the pads on the back, while the node works and the ignition is on. The voltages are those between two words.

- **H at the plug has -28.9 V**
  - converter.coil open; converter.diode open
- **H at the plug has -0.4 V**
  - **it knows the battery: wrong**
    - **12V at the plug has 0.0 V**
      - plug.battery open
    - **12V at the plug has 1.1 V**
      - plug.battery to gnd
    - **12V at the plug has 5.5 V**
      - input.surge shorted or input.bulk shorted or input.surge2 shorted or input.bulk2 shorted or converter.cin shorted or converter.cin2 shorted or converter.cin3 shorted
    - **12V at the plug has 12.6 V**
      - input.reverse open
  - **it knows the battery: right**
    - converter.ic.cb open; converter.boot open; converter.ic.cb to gnd; converter.ic.vin open; converter.ic.sw open; converter.ic.fb to shutdown; converter.boot shorted
- **H at the plug has 0.0 to 0.1 V**
  - **the controller's supply: wrong**
    - converter.diode shorted; converter.cout shorted or converter.cout2 shorted or mcu.small shorted or mcu.bulk shorted or bus.ic.gnd to vcc or bus.small shorted
  - **the controller's supply: right**
    - **it hears a word: wrong**
      - bus.guard.one to gnd or bus.guard2.one to gnd
    - **it hears a word: right**
      - bus.ic.vcc open
- **H at the plug has 0.5 V**
  - converter.divider.high shorted; converter.divider.low open
- **H at the plug has 0.9 V**
  - bus.ic.canh to slope
- **H at the plug has 2.3 V**
  - **a word on the bus: wrong**
    - **it hears a word: wrong**
      - bus.quiet shorted; mcu.ic.io10 open; mcu.ic.io10 to io20; bus.ic.d open; bus.ic.canl to canh or bus.guard.one to two or bus.guard2.one to two or plug.high to low; bus.ic.slope open; bus.slope open
    - **it hears a word: right**
      - plug.low open; bus.ic.canh open; bus.ic.canl open; plug.high open
  - **a word on the bus: right**
    - **it knows that the ignition is on: wrong**
      - **IGN at the plug has 0.0 V**
        - plug.ignition open; plug.gnd to ignition
      - **IGN at the plug has 12.0 V**
        - ear.divider.high shorted; mcu.ic.io0 to gnd or ear.divider.low shorted or ear.filter shorted or ear.below shorted; mcu.ic.io0 open; ear.divider.low open; ear.divider.high open
    - **it knows that the ignition is on: right**
      - **it knows the battery: wrong**
        - mcu.ic.io3 to io2; level.divider.low open; input.reverse shorted; level.divider.high shorted; level.divider.low shorted or level.filter shorted; level.divider.high open; mcu.ic.io3 open
      - **it knows the battery: right**
        - **its light: wrong**
          - mcu.ic.io7 open; mcu.led shorted; mcu.led_r shorted; mcu.led open; mcu.led_r open
        - **its light: right**
          - **it hears silence: wrong**
            - bus.ic.r to loopback; mcu.ic.io20 open; bus.ic.r open
          - **it hears silence: right**
            - **BOOT has 0.0 V**
              - mcu.ic.io9 to gnd
            - **BOOT has 1.0 V**
              - mcu.ic.v33 open
            - **BOOT has 3.3 V**
              - **EN has 0.0 V**
                - mcu.pull_en open; mcu.wait shorted
              - **EN has 3.2 to 3.3 V**
                - **the controller's supply: wrong**
                  - mcu.ic.gnd open
                - **the controller's supply: right**
                  - **it hears a word: wrong**
                    - bus.ic.vcc to r
                  - **it hears a word: right**
                    - mcu.ic.en open; mcu.ic.io7 to io8; twin.filter open; ear.filter open; ear.below open; mcu.strap8 open; mcu.strap2 open; twin.divider.low open; mcu.ic.io2 open; mcu.ic.io8 open; twin.divider.high shorted; nothing that shows here; twin.below open; mcu.ic.en to io4; mcu.wait open; mcu.ic.v33 to en or mcu.pull_en shorted
- **H at the plug has 2.6 V**
  - mcu.ic.gnd to io10 or bus.ic.d to gnd
- **H at the plug has 3.3 V**
  - bus.ic.gnd open
- **H at the plug has 7.5 V**
  - converter.ic.gnd to fb or converter.divider.low shorted; converter.ic.fb open; converter.divider.high open
- **H at the plug has 8.1 V**
  - converter.ic.vin to sw
- **H at the plug has 11.9 V**
  - plug.ignition to high

6.4 suspects are left on average. One more pad would help the most at twin.out: 5.7 would be left.

## Three on one bus

The node in front is broken, and the other two want to talk. These faults keep them from it:

- front.mcu.ic.gnd to io10, front.bus.ic.d to gnd
- front.bus.ic.canl to canh, front.bus.guard.one to two, front.bus.guard2.one to two, front.plug.high to low
- front.bus.guard.one to gnd, front.bus.guard2.one to gnd
- front.plug.battery to gnd
