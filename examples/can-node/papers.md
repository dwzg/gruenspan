# The papers of can-node

Written by `cargo run --release -p can-node --example papers` from the circuit and its [scenes](src/scenes.rs). As good as the models are, and in the middle of all tolerances but where a scene says otherwise.

## How far it goes

Each of these alone, with all others as on any day:

- the battery at: holds to 36 V, fails at 36.1 V: input.surge turns into heat for good: 2.1 W, allowed 0 to 1 W
- sinks to: holds to 0 V, the end of the scale
- for: holds to 10 ms, the end of the scale
- a harness with: holds to 50 ohm, the end of the scale
- a controller that takes: holds to 578 mA, fails at 580 mA: the controller's supply: 3 to 3.29 V, allowed 3 to 3.6 V
- a bus with: holds to 32.8 ohm, fails at 32.7 ohm: a word on the bus: 1.5 V, allowed 1.5 to 3 V

Harmless one by one, and too much together:

- sinks to 4.72 V, for 5.16 ms: the controller's supply: 1.68 to 3.31 V, allowed 3 to 3.6 V
- a harness with 23 ohm, a controller that takes 385 mA: the controller's supply: 2.94 to 3.29 V, allowed 3 to 3.6 V

127 combinations were tried. That no other is here is no proof that there is none.

## Where it lives

Sent to [places](../../crates/gruenspan-worlds/src/lib.rs) that know nothing of it. "asked" is played with all values in the middle, at their lowest and at their highest; how far it goes, in the middle.

### a car with 12 V

| a car with 12 V | asked | | goes to |
|---|---|---|---|
| an ordinary day | 14 V | works on | 14 V, the end of the scale |
| the battery is low | 6 V | **no:** with everything at its highest: it knows that the ignition is on: 0 to 3.35 V, allowed 0 to 800 mV | 4.92 V, at 4.89 V it fails: the controller's supply: 2.82 to 3.3 V, allowed 3 to 3.6 V |
| the battery is full | 16 V | works on | 36 V, the end of the scale |
| the alternator's regulator is broken | 18 V | recovers | 36 V, the end of the scale |
| a fuse blows somewhere else | 4.5 V | recovers | 0 V, the end of the scale |
| the engine starts, warm | 8 V | works on | 4.92 V, at 4.89 V it fails: the controller's supply: 2.82 to 3.29 V, allowed 3 to 3.6 V |
| the engine starts, ice-cold | 3 V | recovers | 0 V, the end of the scale |
| the battery comes off while it is charged | 35 V | recovers | 37.3 V, at 37.4 V it fails: input.surge turns into heat within 400 ms: 40.3 W, allowed 0 to 39 W |
| the battery is the wrong way round | -14 V | recovers | -56 V, the end of the scale |
| a loose contact, for | 200 ms | recovers | 400 ms, the end of the scale |
| the supply is cut off beside a motor | -150 V | recovers | -450 V, the end of the scale |
| somebody beside it is switched off | 112 V | works on | 220 V, at 221 V it fails: input.surge takes at cathode at any moment: 0 to 31 A, allowed -200 to 31 A |
| a signal's line is chafed and touches the battery's | 16 V | recovers | 24 V, at 24 V it fails: bus.guard sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 24 V, allowed -24 to 24 V |
| a signal's line is chafed and touches ground | 0 V | recovers | 0 V, the end of the scale |
| somebody helps with a truck's battery | 24 V | recovers | 36 V, at 36.1 V it fails: input.surge turns into heat for good: 1.82 W, allowed 0 to 1 W |

### a truck with 24 V

| a truck with 24 V | asked | | goes to |
|---|---|---|---|
| an ordinary day | 28 V | works on | 28 V, the end of the scale |
| the battery is low | 10 V | works on | 4.92 V, at 4.87 V it fails: the controller's supply: 2.39 to 3.3 V, allowed 3 to 3.6 V; its light: 0.601 to 1.43 mA, allowed 0.8 to 2 mA; a word on the bus: 0 to 1.99 V, allowed 1.5 to 3 V; it hears a word: 0 to 2.39 V, allowed 0 to 800 mV; it hears silence: 2.39 to 3.29 V, allowed 2.5 to 3.6 V |
| the battery is full | 32 V | works on | 36 V, at 36.1 V it fails: input.surge turns into heat for good: 1.26 W, allowed 0 to 1 W |
| the alternator's regulator is broken | 36 V | **no:** with everything at its lowest: input.reverse takes at anode for good: 0 to 2.55 A, allowed up to 1 A; input.surge turns into heat for good: 87.3 W, allowed 0 to 1 W | 36 V, at 36.1 V it fails: input.surge turns into heat for good: 1.26 W, allowed 0 to 1 W |
| a fuse blows somewhere else | 9 V | recovers | 0 V, the end of the scale |
| the engine starts, warm | 10 V | works on | 4.92 V, at 4.87 V it fails: the controller's supply: 2.39 to 3.31 V, allowed 3 to 3.6 V; its light: 0.602 to 1.43 mA, allowed 0.8 to 2 mA |
| the engine starts, ice-cold | 6 V | recovers | 0 V, the end of the scale |
| the battery comes off while it is charged | 58 V | **no:** input.surge turns into heat within 100 ms: 441 W, allowed 0 to 100 W; input.surge turns into heat within 400 ms: 393 W, allowed 0 to 39 W | 38.7 V, at 38.8 V it fails: input.surge turns into heat within 400 ms: 39.8 W, allowed 0 to 39 W |
| the battery is the wrong way round | -28 V | recovers | -112 V, the end of the scale |
| a loose contact, for | 200 ms | recovers | 400 ms, the end of the scale |
| the supply is cut off beside a motor | -600 V | recovers | -970 V, at -974 V it fails: input.reverse sees from cathode to anode: -0.0015 to 1 kV, allowed up to 1 kV |
| somebody beside it is switched off | 112 V | works on | 165 V, at 166 V it fails: input.surge takes at cathode at any moment: 0 to 31.1 A, allowed -200 to 31 A |
| a signal's line is chafed and touches the battery's | 32 V | **no:** bus.guard sees from one to gnd for good: 31.9 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 31.9 V, allowed -24 to 24 V | 23.9 V, at 24 V it fails: bus.guard sees from one to gnd for good: 24 V, allowed -24 to 24 V; bus.guard sees from two to gnd for good: 24 V, allowed -24 to 24 V |
| a signal's line is chafed and touches ground | 0 V | recovers | 0 V, the end of the scale |

## What breaks it

In the scenes works, starts, parked, surge, harness, reversed, gap: 161 faults: 100 noticed, 42 by nobody, 19 nobody can tell of.

| Fault | What it does | Parts it takes with it |
|---|---|---|
| converter.ic.vin to sw | the controller's supply: 11.4 to 11.6 V; a word on the bus: 6.99 V; it hears silence: 11.5 V; IO2, IO8 and IO9 are high, so it starts its program: 11.6 V; it knows that the ignition is off: 11.6 V | converter.coil, converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| input.reverse shorted | the controller's supply: -0.457 to 3.31 V | converter.ic, input.bulk, input.surge, mcu.ic |
| converter.ic.fb open | the controller's supply: 10.7 to 10.9 V; a word on the bus: 6.48 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V; it knows that the ignition is off: 10.9 V | converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| converter.ic.gnd to fb, converter.divider.low shorted | the controller's supply: 10.7 to 10.9 V; a word on the bus: 6.48 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V; it knows that the ignition is off: 10.9 V | converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| converter.divider.high open | the controller's supply: 10.7 to 10.9 V; a word on the bus: 6.48 V; it hears silence: 10.7 V; IO2, IO8 and IO9 are high, so it starts its program: 10.9 V; it knows that the ignition is off: 10.9 V | converter.cout, converter.cout2, mcu.bulk, mcu.ic |
| ignition.divider.high shorted | it knows that the ignition is off: 0 V | ignition.clamp, ignition.filter, ignition.switch |
| input.surge open |  | converter.ic, input.bulk |
| input.surge shorted, input.bulk shorted, converter.cin shorted, converter.cin2 shorted, converter.cin3 shorted | the controller's supply: -460 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; it knows the battery: 42 to 42.8 mV; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | input.reverse, mcu.ic |
| ignition.pull_up shorted | it knows that the ignition is on: 3.17 to 3.28 V | converter.ic, ignition.switch |
| plug.ignition to high |  | bus.guard, bus.ic |
| input.reverse open | the controller's supply: -460 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; it knows the battery: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| input.bulk open | the controller's supply: -0.372 to 3.31 V | mcu.ic |
| converter.ic.vin open | the controller's supply: -460 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| converter.ic.sw open | the controller's supply: -458 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| converter.ic.fb to shutdown | the controller's supply: -460 to 17.6 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 748 to 749 uV; EN waits for the supply: never; it knows that the ignition is off: 749 to 750 uV | mcu.ic |
| converter.diode shorted | the controller's supply: -163 to 77.3 mV; a word on the bus: 0 V; it hears a word: -19.7 to -19.6 mV; it hears silence: -19.6 mV; IO2, IO8 and IO9 are high, so it starts its program: 12 mV; EN waits for the supply: never; it knows that the ignition is off: 11.8 mV | converter.ic |
| converter.coil open | the controller's supply: -9.17 to 0.0168 V; a word on the bus: 0 V; it hears a word: -8.53 to -7.73 V; it hears silence: -9.12 to -8.93 V; it knows that the ignition is on: -162 to 0 uV; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| converter.cout shorted, converter.cout2 shorted, mcu.small shorted, mcu.bulk shorted, bus.ic.gnd to vcc, bus.small shorted | the controller's supply: 10 to 12 mV; a word on the bus: 0 V; it hears silence: 10 mV; IO2, IO8 and IO9 are high, so it starts its program: 12 mV; EN waits for the supply: never; it knows that the ignition is off: 11.9 mV | converter.ic |
| mcu.led_r shorted | its light: 25.9 mA | mcu.led |
| bus.guard.one open |  | bus.ic |
| bus.guard.two open |  | bus.ic |
| bus.guard.gnd open |  | bus.ic |
| plug.battery open | the controller's supply: -460 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; it knows the battery: 0 V; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| plug.battery to gnd | the controller's supply: -460 to 16.8 mV; a word on the bus: 0 V; it hears a word: -374 mV; it hears silence: -374 mV; it knows that the ignition is on: 0 V; it knows the battery: 35.3 to 36.2 mV; IO2, IO8 and IO9 are high, so it starts its program: 0 V; EN waits for the supply: never; it knows that the ignition is off: 0 V | mcu.ic |
| ear.divider.high shorted |  | ear.filter |
| converter.divider.high shorted | the controller's supply: 734 to 765 mV; a word on the bus: 0 V; it hears silence: 764 to 765 mV; IO2, IO8 and IO9 are high, so it starts its program: 764 mV; EN waits for the supply: never; it knows that the ignition is off: 743 mV |  |
| converter.divider.low open | the controller's supply: 734 to 765 mV; a word on the bus: 0 V; it hears silence: 765 mV; IO2, IO8 and IO9 are high, so it starts its program: 764 mV; EN waits for the supply: never; it knows that the ignition is off: 743 mV |  |
| mcu.ic.v33 open | the controller's supply: -9.39 to 0.00281 V; EN waits for the supply: never |  |
| mcu.ic.en open | EN waits for the supply: never |  |
| mcu.ic.io7 open | its light: 0 A |  |
| mcu.ic.io8 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.gnd open | the controller's supply: 0 V |  |
| mcu.ic.io10 open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| mcu.ic.io20 open | it hears silence: 0 V |  |
| mcu.ic.io3 open | it knows the battery: 0 V |  |
| mcu.ic.io2 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.io1 open | it knows that the ignition is off: 0 V |  |
| mcu.ic.v33 to en, mcu.pull_en shorted | EN waits for the supply: -324 us |  |
| mcu.ic.en to io4 | EN waits for the supply: never |  |
| mcu.ic.io7 to io8 | IO2, IO8 and IO9 are high, so it starts its program: 1.83 to 3.29 V |  |
| mcu.ic.io9 to gnd | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.ic.gnd to io10, bus.ic.d to gnd | silence on the bus: 1.99 V; it hears silence: 0 V; it keeps off the bus: 0 to 2.01 V |  |
| mcu.ic.io10 to io20 | a word on the bus: 0 V; it hears a word: 1.65 V |  |
| mcu.ic.io3 to io2 | it knows the battery: 2.94 V |  |
| mcu.ic.io2 to io1 | IO2, IO8 and IO9 are high, so it starts its program: 0.00191 to 3.29 V |  |
| mcu.ic.io1 to io0 | it knows that the ignition is off: 792 mV |  |
| mcu.wait open | EN waits for the supply: -324 us |  |
| mcu.wait shorted | EN waits for the supply: never |  |
| mcu.pull_en open | EN waits for the supply: never |  |
| mcu.strap2 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.strap8 open | IO2, IO8 and IO9 are high, so it starts its program: 0 to 3.29 V |  |
| mcu.led open | its light: 0 A |  |
| mcu.led shorted | its light: 0 A |  |
| mcu.led_r open | its light: 0 A |  |
| bus.ic.d open | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| bus.ic.gnd open | it hears a word: -183 to -106 mV; it hears silence: 70.2 to 90 mV |  |
| bus.ic.vcc open | a word on the bus: 0 V |  |
| bus.ic.r open | it hears silence: 0 V |  |
| bus.ic.canl open | a word on the bus: 0 V |  |
| bus.ic.canh open | a word on the bus: 0 V |  |
| bus.ic.vcc to r | it hears a word: 3.29 V |  |
| bus.ic.r to loopback | it hears silence: 657 uV |  |
| bus.ic.canl to canh, bus.guard.one to two, plug.high to low | a word on the bus: 843 uV; it hears a word: 3.29 V |  |
| bus.guard.one to gnd | a word on the bus: 1.27 mV; it hears a word: 3.29 V |  |
| bus.quiet shorted | a word on the bus: 0 V; it hears a word: 3.29 V |  |
| ignition.divider.high open | it knows that the ignition is on: 3.16 to 3.27 V |  |
| ignition.divider.low open | it knows that the ignition is off: 0 to 118 uV |  |
| ignition.divider.low shorted, ignition.filter shorted, ignition.clamp shorted, ignition.switch.gate to source | it knows that the ignition is on: 3.16 to 3.27 V |  |
| ignition.switch.gate open | it knows that the ignition is on: 3.16 to 3.27 V |  |
| ignition.switch.source open | it knows that the ignition is on: 3.16 to 3.27 V |  |
| ignition.switch.drain open | it knows that the ignition is on: 3.16 to 3.27 V |  |
| ignition.switch.gate to drain | it knows that the ignition is on: 1.77 V; it knows that the ignition is off: 1 V |  |
| ignition.switch.source to drain | it knows that the ignition is off: 0 V |  |
| ignition.pull_up open | it knows that the ignition is off: 0 V |  |
| level.divider.high open | it knows the battery: 0 V |  |
| level.divider.high shorted | it knows the battery: 11.7 V |  |
| level.divider.low open | it knows the battery: 1.79 to 1.93 V |  |
| level.divider.low shorted, level.filter shorted | it knows the battery: 0 V |  |
| plug.ignition open | it knows that the ignition is on: 3.16 to 3.27 V |  |
| plug.high open | a word on the bus: 0 V |  |
| plug.low open | a word on the bus: 0 V |  |
| plug.gnd to ignition | it knows that the ignition is on: 3.16 to 3.27 V |  |

## What nobody misses, and why

- converter.ic.cb open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.ic.shutdown open: the converter pulls the pin up by itself: the resistor could go
- converter.ic.cb to gnd: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.ic.shutdown to vin: it runs, but TI recommends 100 k between the pin and VIN to protect it
- converter.enable shorted: it runs, but TI recommends 100 k between the pin and VIN to protect it
- converter.cin open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cin2 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cin3 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.boot open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.boot shorted: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.enable open: the converter pulls the pin up by itself: the resistor could go
- converter.diode open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.coil shorted: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cout open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- converter.cout2 open: the converter's model is a mean over many switchings: it has neither the switch nor the ripple
- mcu.ic.io4 open: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- mcu.ic.io9 open: then the pull-up inside is alone, and that is enough
- mcu.ic.io0 open: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- mcu.ic.io8 to io9: high at the start is what they have to be, and nobody uses them later
- mcu.ic.io0 to gnd: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- ear.divider.low shorted: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- ear.filter shorted: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- mcu.small open: tracks have no inductance here; its datasheet asks for the capacitor
- mcu.bulk open: tracks have no inductance here; its datasheet asks for the capacitor
- mcu.strap2 shorted: high at the start is what they have to be, and nobody uses them later
- mcu.strap8 shorted: high at the start is what they have to be, and nobody uses them later
- mcu.strap9 open: IO9 has a pull-up of its own, 45 k: this one is for noise
- mcu.strap9 shorted: only who pulls BOOT low to load a program would notice, and no scene does
- bus.ic.loopback to canl: with the low line at ground there is still enough between the two
- bus.guard.two to gnd: with the low line at ground there is still enough between the two
- plug.low to shield: with the low line at ground there is still enough between the two
- bus.ic.canh to slope: the model knows nothing of RS. The real one is off the bus with RS high
- bus.small open: tracks have no inductance here; its datasheet asks for the capacitor
- bus.end open: the termination is not soldered in, and one more is not too much for the bus
- bus.ends shorted: the termination is not soldered in, and one more is not too much for the bus
- bus.quiet open: the transceiver pulls its input up by itself, with 100 k: this one is for noise
- ignition.filter open: against noise in the harness, of which no scene has any
- ignition.clamp open: for more than 50 V that stay: no scene has them. Without such a car it could go
- level.filter open: against noise in the harness, of which no scene has any
- ear.divider.high open: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- ear.divider.low open: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too
- ear.filter open: an ear: it does nothing but tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too

Nobody can tell of: converter.ic.gnd open, mcu.ic.io18 open, mcu.ic.io19 open, mcu.ic.io18 to io19, mcu.ic.io19 to io3, bus.ic.loopback open, bus.ic.slope open, bus.slope open, bus.slope shorted, bus.end shorted, bus.ends open, plug.gnd open, plug.shield open, en.pad open, boot.pad open, dm.pad open, dp.pad open, t3v3.pad open, tgnd.pad open.

## How to find a fault

With a voltmeter at the plug and the pads on the back, while the node works and the ignition is on. The voltages are those between two words.

- **a word on the bus: wrong**
  - **H at the plug has -6.3 V**
    - converter.coil open
  - **H at the plug has -0.3 V**
    - **12V at the plug has 0.0 V**
      - plug.battery open
    - **12V at the plug has 1.1 V**
      - plug.battery to gnd
    - **12V at the plug has 5.5 V**
      - input.surge shorted or input.bulk shorted or converter.cin shorted or converter.cin2 shorted or converter.cin3 shorted
    - **12V at the plug has 12.6 V**
      - **it knows the battery: wrong**
        - input.reverse open
      - **it knows the battery: right**
        - converter.ic.fb to shutdown; converter.ic.sw open; converter.ic.vin open
  - **H at the plug has 0.0 V**
    - **the controller's supply: wrong**
      - **it hears a word: wrong**
        - converter.diode shorted
      - **it hears a word: right**
        - converter.cout shorted or converter.cout2 shorted or mcu.small shorted or mcu.bulk shorted or bus.ic.gnd to vcc or bus.small shorted
    - **the controller's supply: right**
      - bus.guard.one to gnd
  - **H at the plug has 0.5 V**
    - converter.divider.high shorted; converter.divider.low open
  - **H at the plug has 2.3 V**
    - **it hears a word: wrong**
      - bus.ic.canl to canh or bus.guard.one to two or plug.high to low; mcu.ic.io10 open; mcu.ic.io10 to io20; bus.ic.d open; bus.quiet shorted
    - **it hears a word: right**
      - bus.ic.canh open; plug.low open; bus.ic.canl open; plug.high open; bus.ic.vcc open
  - **H at the plug has 7.5 V**
    - converter.ic.gnd to fb or converter.divider.low shorted; converter.ic.fb open; converter.divider.high open
  - **H at the plug has 8.1 V**
    - converter.ic.vin to sw
- **a word on the bus: right**
  - **it knows that the ignition is on: wrong**
    - **IGN at the plug has 0.0 V**
      - plug.ignition open; plug.gnd to ignition
    - **IGN at the plug has 12.0 V**
      - ignition.divider.low shorted or ignition.filter shorted or ignition.clamp shorted or ignition.switch.gate to source; ignition.switch.gate to drain; ignition.switch.drain open; ignition.pull_up shorted; ignition.switch.source open; ignition.switch.gate open; ignition.divider.high open
  - **it knows that the ignition is on: right**
    - **it knows the battery: wrong**
      - mcu.ic.io3 open; mcu.ic.io3 to io2; level.divider.high open; level.divider.high shorted; level.divider.low open; level.divider.low shorted or level.filter shorted
    - **it knows the battery: right**
      - **EN has 0.0 V**
        - mcu.pull_en open; mcu.wait shorted
      - **EN has 2.6 V**
        - **it hears silence: wrong**
          - **silence on the bus: wrong**
            - mcu.ic.gnd to io10 or bus.ic.d to gnd
          - **silence on the bus: right**
            - **it hears a word: wrong**
              - bus.ic.gnd open
            - **it hears a word: right**
              - mcu.ic.io20 open; bus.ic.r open; bus.ic.r to loopback
        - **it hears silence: right**
          - **its light: wrong**
            - mcu.ic.io7 open; mcu.led open; mcu.led shorted; mcu.led_r open; mcu.led_r shorted
          - **its light: right**
            - **BOOT has 0.0 V**
              - mcu.ic.io9 to gnd
            - **BOOT has 1.0 V**
              - mcu.ic.v33 open
            - **BOOT has 3.3 V**
              - **the controller's supply: wrong**
                - mcu.ic.gnd open
              - **the controller's supply: right**
                - **it hears a word: wrong**
                  - bus.ic.vcc to r
                - **it hears a word: right**
                  - **H at the plug has 2.3 V**
                    - bus.guard.gnd open; mcu.ic.io2 to io1; input.reverse shorted; ignition.divider.high shorted; mcu.ic.io1 open; nothing that shows here; mcu.ic.io8 open; mcu.ic.io2 open; mcu.strap2 open; mcu.strap8 open; ear.divider.high shorted; ignition.divider.low open; mcu.ic.io1 to io0; ignition.switch.source to drain; ignition.pull_up open; input.surge open; mcu.ic.en open; mcu.ic.io7 to io8; input.bulk open; bus.guard.one open; bus.guard.two open
                  - **H at the plug has 12.0 V**
                    - plug.ignition to high
      - **EN has 3.2 to 3.3 V**
        - mcu.ic.en to io4; mcu.wait open; mcu.ic.v33 to en or mcu.pull_en shorted

8.0 suspects are left on average. One more pad would help the most at ignition.gate: 6.7 would be left.

## Three on one bus

The node in front is broken, and the other two want to talk. These faults keep them from it:

- front.mcu.ic.gnd to io10, front.bus.ic.d to gnd
- front.bus.ic.canl to canh, front.bus.guard.one to two, front.plug.high to low
- front.bus.guard.one to gnd
- front.plug.battery to gnd
