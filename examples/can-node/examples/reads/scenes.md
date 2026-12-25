# What is done to the board, and what is asked of it

All voltages are against GND, all times from the start. Everything begins with empty capacitors. Between two points in time a voltage goes in a straight line.

What the bench does, it does at the pin that is named, and what is asked is seen at the pin that is named. If that pin has come loose, the bench stays with the pin and not with the net. "The controller's supply" is the voltage from mcu.ic.v33 to mcu.ic.gnd. "The bus" is the voltage from plug.high to plug.low, and in every scene the rest of the car has 60 ohm between these two. "IO10 says" is a source behind 50 ohm at mcu.ic.io10.

A fault is there from the start. A loose pin touches nothing but 1 Gohm to GND. Two pins that touch each other have 0.01 ohm between them.

A part has to outlive each scene: see its list in board.md. Voltages, peaks, surges and "within so many ms" count from the start of a scene to its end. What a part stands "for good" counts in its mean over the *last stretch* of the scene. What a fault does to the part that has it is not asked.

## The seven scenes

Unless something else is said: plug.battery is 0 at first and 12.6 V from 0.1 ms on, behind 0.1 ohm. The last stretch is the last 1.5 ms of the scene. **In every scene but "reversed" the controller's supply has to be 3.0 to 3.6 V from 12 ms to the end.**

**works**, 40 ms. plug.ignition has 12 V behind 100 ohm. IO10 says 3.3 V, and 0 V from 14 to 16 ms (a word). mcu.ic.io7 gets 3.3 V behind 50 ohm from 10 ms on. From 12 ms on something draws 0.2 A from mcu.ic.v33 to GND, whatever the voltage. Asked:
- a word on the bus: 1.5 to 3 V, from 14.5 to 15.5 ms
- silence on the bus: -0.05 to 0.05 V, from 16.5 to 17.5 ms
- it hears a word: mcu.ic.io20 has 0 to 0.8 V, from 14.5 to 15.5 ms
- it hears silence: mcu.ic.io20 has 2.5 to 3.6 V, from 16.5 to 17.5 ms
- it knows that the ignition is on: mcu.ic.io0 has at least 0.3590 V and at most 3.6 V, from 12 to 40 ms
- it knows the battery: mcu.ic.io3 has 0.65 to 0.80 V, from 38.5 to 40 ms
- its light: 0.8 to 2 mA through mcu.led, from 12 to 40 ms

**starts**, 40 ms. plug.ignition has 12 V behind 100 ohm. Nobody drives a pin of the controller or draws anything. Asked:
- it keeps off the bus: -0.5 to 0.5 V, from the start to the end
- IO2, IO8 and IO9 are high, so it starts its program: mcu.ic.io2, io8 and io9 all have 2.5 to 3.6 V, from 12 to 40 ms
- EN waits for the supply: mcu.ic.en gets above 2.475 V between 50 us and 20 ms later than mcu.ic.v33 gets above 3.0 V

**parked**, 60 ms. plug.ignition has 1.4 V behind 100 ohm. Nobody drives a pin. "In the middle" this one scene is played with all values low. Asked:
- it knows that the ignition is off: mcu.ic.io0 has -0.3 V to 0.2774 V, from 50 to 60 ms

**surge**, 22 ms. plug.battery is behind 4 ohm: 14 V from 1 ms on, 100 V from 13.01 to 15 ms, and 14 V again from 15.01 ms on. plug.ignition has the same behind 4 ohm of its own, with 13.9 V for 14. IO10 says 3.3 V. Asked: only the controller's supply.

**harness**, 18 ms. IO10 says 3.3 V. plug.high and plug.low each have a source behind 10 ohm: 0 V until 13 ms, 60 V from 13.001 to 13.05 ms, and 16 V from 13.06 ms to the end. Nothing is at plug.ignition. Asked: only the controller's supply.

**reversed**, 18 ms. plug.battery has -14 V behind 0.1 ohm, and plug.ignition -14 V behind 100 ohm. The last stretch is the last 3 ms. Nothing is asked but that every part outlives it.

**gap**, 18 ms. The battery is 12.6 V until 14 ms, 0 V from 14.01 to 15 ms (with its 0.1 ohm), and 12.6 V again from 15.01 ms on. IO10 says 3.3 V. From 12 ms on something draws 0.2 A from mcu.ic.v33 to GND. Nothing is at plug.ignition. Asked: only the controller's supply.
