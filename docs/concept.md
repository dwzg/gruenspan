# Concept

2026-12-24. gruenspan grew out of [Leiterbahn](https://github.com/dwzg/leiterbahn), which turns a declared design into a checked board
without KiCad. gruenspan puts a framework in front of that: circuits as types, with their electrical limits and behaviour.
Everything is to be Rust in the end, the board part too.

**Finished on 2026-12-26.** Held against real boards, gruenspan found nothing that reading had not found, and by our own rules that closes the experiment: [what came out](reality/result.md). What follows is the way there.

## What it is for

It began as a help for an AI that writes circuits: quick, exact answers, so that it does not guess. The [two pilots](measurement.md) say that this AI needs no such help
for circuits of up to 76 parts whose data fits on a few pages: without gruenspan it was right six times out of six, at half the tokens.

They said something else on the way. The *circuits* were wrong once, by three resistor values. The *judge*, which had to say what is right, had to be put right four times
in the second pilot alone, and by its author it was thought complete. **Making a circuit has become easy. Saying what is right, all of it, is what is left**, and it does not get easier
with better models, because it is not in any datasheet: it is in the head of who wants the thing, and part of it not even there.

So the direction turns round. The AI, or whoever else, writes the circuit. gruenspan does not help with that. It is the one who

- **attacks it**, and shows how little is enough to bring it down;
- **asks**: this part could go and nobody would notice, so what is it there for?
- **keeps the answers** in the program, where they are tested for as long as the circuit lives.

| When | Finds |
|---|---|
| Compiler | a pin that is not there, units that do not fit, an interface not kept |
| Numbers | a wrong voltage, too much heat, a part that does not stand what it sees, a loose pin |
| Simulation | wrong behaviour |
| **Sabotage** | **what the requirements forgot, tests that test nothing, and what each fault does** |
| **The edge** | **how far it goes, and what is harmless one by one and too much together** |
| Finished board | a broken layout rule |

## How it is built

- **A part is a type** that says its pins, its reference letter and its footprint. More are abilities it may have: `ratings()`,
  `spice()`. One that is missing is reported, never taken for granted.
- **A block is a type** with fields for what may differ and `build()` for what it is made of. It returns ports.
- **An interface is a trait of your own** on top of `Block`. `Buck` and `Linear` are both a `Supply`, and one word changes one for the
  other. There is no inheritance: a circuit is *made of* others.
- **Behaviour is equations.** Current has no direction of call, so `spice()` writes elements and a solver works on all of them
  together. Step by step is for firmware.
- **Rules travel with the block.** The converter brings its datasheet's layout rules to every board it is used on.
- **Every number knows where it is from**: decided, from a source, or unchecked. The worst one wins through any calculation, so a
  report can say "met, by numbers nobody has checked".
- **Names stay.** `names.json` keeps which part is R7, as a lock file does.
- **`design.json` is open.** It is Leiterbahn's format 1, with one more kind of rule (`past`). Whatever writes it can use the placer,
  router and checker, and whatever reads it can use the framework.

A state is never better than what is known: *met*, *met by unchecked numbers*, *leans on something else* (firmware, say),
*not checked*, *failed*.

## Twenty-five ideas, tried

What `cargo run --release -p can-node --example papers` finds in some six minutes is in [papers.md](../examples/can-node/papers.md). Nobody has typed a line of it.

### 1. A scene is said once and played a thousand times

A test says: the battery is reversed, and everything lives. As a [`Scene`](../crates/gruenspan/src/scene.rs) that is no yes or no any more, but something that can be done again with a part broken, or with
another battery. The rest of this list is made of that.

### 2. No part without a reason

[`sabotage`](../crates/gruenspan/src/fault.rs) takes every pin off its pad and joins every two neighbours, one at a time, and plays all scenes. In software that is called mutation testing, with chips fault
simulation, and in a car's papers it is an FMEA. Here all of these are one table, and its most useful column is the empty one: *nobody notices*. Then there are three possibilities. The part is there for
nothing. Or a scene is missing. Or the model does not know what the part is for. Which one it is, a human has to say, and the answer stands in the program (`because`). It is
reported as soon as it is not needed any more.

*What it found:* with the five scenes that the old tests came to, nobody missed 48 of 150 faults, and nobody could tell of 28 more. Among the 48:

- the diode against a reversed battery, because no test had ever reversed it;
- the surge stopper: the test's surge was so weak that the board lived without one. The bulk capacitor: no test took the battery away for a moment;
- the resistor at the converter's enable pin, which TI's datasheet does not ask for. Nobody had noticed that on either board;
- a converter that made 47 V out of 12 when its divider was broken. That was the model, which every simulation until then had rested on.

And the bus guard was said to die of any surge that it stops, as its limit was meant for good and taken for every moment. Now there are seven scenes: 97 faults are noticed, 34 have a reason, and of 19 nobody can tell.
**18 of the 97 sleep:** the board works as on the first day, until a surge comes, or the next start.

### 3. The edge

A [`World`](../crates/gruenspan/src/edge.rs) is a scene with knobs. How far each goes alone is what a datasheet promises as operating conditions; here it is found. Then come the combinations, and of
what fails everything is taken away that is not needed for it. For cars and aeroplanes this is known as falsification, and the taking away comes from testing programs with random input.

*What it found* for can-node, with six knobs:

- a battery that sinks to 0 V for a moment, or a little for 10 ms, is harmless. To 4.7 V for 7 ms was too much, and since its input capacitors are larger (14) for 20 ms. That is an engine being started;
- 23 ohm in the harness and a controller that takes 391 mA: either alone is far from any limit.

A third one was a false alarm, and stood here for a day: a battery that comes back after 2.7 ms and sends 30.1 A through the input diode, which stands 30. Those 30 A are for 8.3 ms, and this lasted 0.05. A
limit now knows for how long it is meant (`Limit::Surge`).

### 4. A device is a part

`CanNode` is a block, so a car is a circuit with three of them, 144 parts. Then one can ask what no single board can answer: which fault in one node keeps the *others* from talking?

*What it found:* four, and three are the bus or the battery shorted. The fourth is a bit of solder between two neighbouring pins of the controller, IO10 and ground. The transceiver then says something for ever, as its
datasheet knows no time after which it would stop, and nobody else gets a word in.

### 5. Worlds as a library

A [`Guest`](../crates/gruenspan/src/guest.rs) says once where its supply comes in, what it does all day, and how one can tell that it works. It knows no surroundings.
[`car_12v()` and `truck_24v()`](../crates/gruenspan-worlds/src/lib.rs) know no device: 15 and 14 things that happen there, from an engine being started to a battery that comes off while it is charged, each with its level, where that is from,
and whether the device has to go on working or only to recover. `truck_24v().receive(&guest)` is all that is left to write.

*It was to be dead if* a world fits no second device without changes. The same car took can-node and probe-wink without a changed line, two boards that share the input block and little of what they do.
*What it found:*

- **can-node** [lives in the car](../examples/can-node/papers.md#where-it-lives) but for an empty battery, 6 V, with every value at its highest: then it takes the ignition for off. For a day this said that it lives there without an exception. The
  test had not waited long enough, and the enemy (7) found it. A battery that comes off leaves it little: asked are 35 V, and it goes to 37.3.
- **probe-wink** had the same weakness: with an empty battery it no longer knew that UP is live. That was our transistor's fault, which began a little above its threshold (25), and it is close still. It is made for 9 to 16 V.
- **In a truck** can-node dies, of the 31.2 V of a full battery (its surge stopper stands off 30 V for good; we know that since 25), of a broken alternator's 36 V, of 58 V when the battery comes off, and of a bus line that touches the battery's.
- **Our own example was wrong.** `CarInput`'s documentation had an input "for a truck", with a 33 V surge stopper. It passed all numbers and a test. In the truck its stopper has to turn 384 W into heat for a third of a second.
- **The way out is the opposite of what one reaches for.** [25 inputs](../crates/gruenspan-parts/examples/truck.rs) were tried. A stopper that begins later gets less hot, but up to 48 V each of them burns. The one for 58 V lives, as it
  does not try: it lets the long surge pass to a converter that stands it, and leaves the short ones to the bulk capacitor. That had to have 22 to 100 uF. With 4.7 the converter sees 71 V, and with 220 the current into it is too much for the diode. (That was a capacitor without losses. Since 14 there are two of 47 uF.)
  This is now `CarInput::for_24v`.

### 6. Versions that mean something

For programs, a new minor version promises that nothing breaks, and a human says so. A block can be measured. Its [`Record`](../crates/gruenspan/src/version.rs) holds how far it goes in each event of a world, what it promises, and
the worst that any single fault in it does to that. It [lies beside the block](../crates/gruenspan-parts/records/car-supply.json) like a lock file. `cargo test` measures again, and fails if the version's number says less than what has changed.

*It was to be dead if* harmless changes break the promise all the time. For [28 changes](../crates/gruenspan-parts/examples/versions.rs) to the supply of both boards we wrote down beforehand whether they break something:

| | Harmless, by us | Said to break | Breaking, by us | Said to break |
|---|---|---|---|---|
| Round 1, 16 changes, first rule | 9 | 1 | 7 | 6 |
| Round 1 again, second rule | 9 | 0 | 7 | 6 |
| Round 2, 12 others, second rule | 8 | 0 | 4 | 2 |

The first rule was that nothing may go less far than before. It called smaller input ceramics a break, as a surge was then stood to 211 V and not to 220, where 112 are asked for. The second rule is that all that is *asked for or promised* has to stay; what is there
beyond that may go, and is only told. It was made after round 1, so only round 2 says anything for it. The first round also showed that the supply had promised what a controller takes and not what it gives itself, so 3.45 V passed for 3.3.

The three that the second rule let through are not alike:

- **3.2 V instead of 3.3** *is* no change. The divider takes the nearest resistor from the E24 row, and that is the same one. We had not known.
- **A stopper for 58 V** harms nothing in a car: see the truck above. We were wrong.
- **A bulk capacitor of 2.2 uF instead of 22** still stands all that a car asks, but instead of 220 V of a surge only 132. Whoever had relied on more than was promised gets hurt, and the number does not say so. That is the price of the second rule.

### 7. Growing against an enemy

Two programs play against each other. The [grower](../crates/gruenspan/src/grow.rs) leaves parts out, or puts a wire or a smaller one in their place, for as long as nothing that has happened so far goes wrong. The enemy
looks for something that does: any event of the world, less badly too, two in a row, with values at any ends of their tolerances. What it finds is kept, and something has to be put back. The circuit as it was is
the referee: only what it stands itself, with 10 % to spare, counts. In program synthesis this is known as [counterexample-guided](https://arxiv.org/pdf/2001.09245).

*It was to be dead if* it only learns to please the models. In its first form **it did exactly that.** The converter's model knows no switching, so its coil became a wire, and its diode and all output capacitors went. No enemy helps against that,
as it plays in the same model. Who [evolves circuits](https://projects.csail.mit.edu/fl/ehw/pmwiki/uploads/Private/hot.pdf) knows that simple models only go so far, and tries the candidates on a chip instead. We have none.

**The cure: a model says what it rests on.** `needs()` says what has to be around a part, with its page: at the converter's SW a coil of 15 uH and a diode, at each chip's supply its own 100 nF. If it is not there, the circuit fails
whatever the simulation says, and no capacitor counts for two. That is a check of its own now, for every circuit, with or without a game.

For 34 parts of can-node [it was written down](../examples/can-node/examples/grow.rs) before the first run whether it would be right to take them out:

| can-node, 39 parts | Gone | Rightly, by us | Wrongly, by us |
|---|---|---|---|
| Models believed blindly | 20 | 6 | 13 |
| The same, with the enemy (an earlier, weaker one) | 20 | 6 | 13 |
| Models that say what they rest on | 12 | 6 | 5 |
| The same, with the enemy | 12 | 6 | 5 |

(One part, the resistor that sets the bus's slope, nobody had thought of. TI allows a wire there, and `needs()` learned that after the third row was first run: it had been left out altogether.) Of the five, three are against noise, of which no scene has any. The other two are straps
that became a wire: we had said that the controller would not start without them, and with a wire it does. So the idea lives, narrowly, and as somebody who asks and not as somebody who designs.

**About the parts of a whole board the enemy found nothing**, in 381 attacks: a part is either missed at once or by no model at all. What it did find was **a mistake of ours in the board as it was**. With an empty battery and an unlucky mix of tolerances can-node takes
the ignition for off, as its FET may need 2.5 V at the gate and gets 2.4. Our own test had looked at just that and passed it. It began at 14 V and looked after 36 ms, when the filter at the gate had not come down yet. The enemy began at 6.1 V.

The enemy is worth something as well where the question is *how large*. [Asked for the supply's big capacitor](../crates/gruenspan-parts/examples/smaller.rs), 22 uF, the
car's world alone is content with 10, without a surge stopper. The enemy finds two surges a few milliseconds apart that kill that, and there are two answers: 22 uF without the stopper, or 4.7 with it. It took three tries to build one that searches well enough: it now remembers for *each*
limit what came closest to it. Of nine starts with other dice eight find it, after up to 1,100 attacks. Whether two surges ever come so close together is another question: no source of ours asks for it.

### 8. A device that knows itself

A chip can do something a voltmeter cannot: pull at one of its pins and look what the others do. [`know`](../crates/gruenspan/src/know.rs) lets it do all it can, with nothing broken and with each of 150 things broken, in six situations and
with values at the ends of their tolerances. Then it keeps the few readings that tell the most apart. Nobody writes that test. For can-node 11 steps and 14 readings are left, some 12 ms, and a table of 37 kB for
[the firmware](../examples/can-node/firmware/src/inside.rs). To ask it is to cross out what does not fit. If nothing is left, it says that something is wrong which nobody has thought of.

*It was to be dead if* it calls a whole board broken even once, if more than one in ten of its answers does not have the real fault in it, or if it leaves more suspects than the voltmeter. The rules and a guess for each fault
[were written down](../examples/can-node/examples/knows.rs) before the first run. It is judged on boards it has not learned from: other batteries, other mixtures of tolerances.

**By that rule the first run killed it:** two false alarms with 60 whole boards. It had seen a whole board with too few mixtures of tolerances. Now it learns from 60 more, for the whole board only, and was judged again, with new ones:

| can-node, 150 faults | Alone | Told by its neighbours whether the ignition is on, and what battery they have |
|---|---|---|
| False alarms, of 300 whole boards | 0 | 0 |
| It sees that something is wrong | 31 | 42 |
| It does not start, which tells something too | 34 | 34 |
| **It does not notice** | **85** | **74** |
| Real fault not among the suspects | 0 of 149 answers | 2 of 173 |
| Only "something is wrong" | 7 times | 7 times |
| Suspects left | 2.6 | 3.4 |
| The same with the voltmeter, for the faults both find | 2.6 against 8.7 | 4.0 against 8.8 |

So the idea lives, with a narrow view: what it sees it names well, but most of what can break it does not see. Of the 85, 34 do show to somebody outside. For 142 of the 150 we had guessed right whether it would see them.

- **It cannot tell "the ignition is off" from "my ignition input is dead".** Its neighbours can: that is what the right column is for. Only the left one was in the firmware. All this is the node before it had the ears of the next idea: `knows -- deaf`.
- **Two faults it finds that no scene notices**: the capacitor at the battery's divider and the pull-up that keeps the bus quiet. Both are there against noise, of which no scene has any.
- **It says where it is blind** (and that led to the next idea). One more pin at the ignition's gate would show 6 more, the same net the voltmeter's guide asks for. The LED on a pin that measures: 5 more.
- **The bench found a mistake in the test itself.** To hear itself, the chip says a word on the bus. The first one took 4 us, and the neighbour on the simulated bus called an error. Now it takes 1 us, over before the others read the bit. (Our simulated neighbour then still complained, and was wrong: by the
  [specification](http://esd.cs.ucr.edu/webres/can20.pdf), page 28, a level counts at the sample point.)

The real firmware does this at its start, on the bench: it tells the bus the numbers of the suspects, and blinks the number of the block, as the bus may be what is broken. Whoever turns the key meanwhile is no fault: only what it sees twice counts.
If the circuit changes, a test asks to learn again.

The idea is old. A microcontroller that [tests the analogue circuit at its pins](https://imeko.org/publications/tc10-2013/IMEKO-TC10-2013-006.pdf) with a table of faults computed before was shown for a filter in 2013, and
[decision trees made from a model](https://arxiv.org/pdf/1106.5268) for the controllers in cars in 2003. What is added here is that the test is made from the same source as the board, for all of it, and played with the real firmware.

### 9. A circuit that is easy to know

The other way round: not the test is made to fit the board, but the board to fit the test. can-node had two pins left that measure. While the chip learns, gruenspan sees every net, so [`ears`](../crates/gruenspan/src/know.rs) can reckon from
one round where they would show the most.

*It was to be dead if* the node then notices fewer than 41 of the 150 faults (it was 31), if it calls one of 300 whole boards broken, if what it does not notice, the new parts' own faults included, does not get less by ten, or if it takes more than four
parts or spoils anything the node has to do. [That, and our guess](../examples/can-node/examples/ears.rs), was written down first.

**Its first answer would have killed the chip:** a wire to a line of the bus, behind 120 ohm. A broken harness may put 16 V there, and nobody had said that of this net. Now an ear may only go where somebody has said what voltage there may be.
That showed at once that nobody had said it of the ignition either.

The second answer was one pin at the ignition, through a divider, and one at the LED, by a wire. Built with real parts, learned and judged as before:

| can-node | Before | With two ears | |
|---|---|---|---|
| Parts | 39 | 42 | two resistors and a capacitor, all of kinds that are on it already |
| Notices, of the 150 faults there were | 31 | **47** | reckoned 14 more, got 16; our guess was 13 |
| Does not notice | 85 | **69** | |
| The new parts' own 11 faults | | 0 unnoticed | |
| False alarms, of 300 whole boards | 0 | 0 | |
| Names suspects without the real fault | 0 of 149 | 3 of 228 | |
| Says only that something is wrong | 7 | 24 | with more readings it is easier to fit none of the known ones |

So the idea lives. The board has been laid out anew with the ears, and every rule is met.

- **It needs its neighbours less.** Told by them whether the ignition is on, it noticed 42 before. Now it notices 47 alone, and with them only two more.
- **An ear that cannot hear in time is no ear.** The lines of the bus looked best at first, but the word that the node says to itself lasts 1 us, and its ADC takes 10. What a pin can measure now depends on how long there is something to measure.
- **It sees most where two things must agree:** the ignition as the transistor tells it, and as the ear does.

To choose where to measure so that a table of faults tells the most is a [known problem](https://link.springer.com/article/10.1007/s10836-016-5620-2) of testing analogue circuits. There a technician or a machine measures. Here it is the chip on the board, with pins it has left, and the answer is built in and judged.

### 10. What a part is worth as a witness

A part can be there for two reasons. It does a job, or it is there so that somebody notices when another one is broken. [Growing](#7-growing-against-an-enemy) asks only for the job, and takes every witness out. So
[`witness`](../crates/gruenspan/src/witness.rs) plays each fault twice: does anything go wrong by it that somebody asks for, and does the chip notice? The bad ones are those that do harm and go unnoticed. More of them without a part: it is a witness. Fewer: a burden, that brings
more of them than it shows.

The question came from can-node's ignition. Since idea 9 two circuits tell it: a transistor with five parts around it, which the program asked, and a divider that only listened. We were sure that the transistor could not go, as the node notices so much only because
the two have to agree.

**We were wrong, and so was the first round.** It called the transistor neither, as it shows one bad fault and brings one. The [rules written before](../examples/can-node/examples/witness.rs) asked for a judge with boards that the node has not learned from, and there it was 17 with the
transistor and 18 without. So it was dead. The mistake was to call a fault noticed or not. A divider that has lost its line looks like an ignition that is off, and that is noticed only while it is on. Now each fault counts by how often it goes unnoticed. With a new rule, and new boards for the judge:

| How can-node gets to know the ignition | Parts | Bad ones, reckoned | Judged | With an empty battery |
|---|---|---|---|---|
| The transistor, as at first | 39 | 28.5 | | takes it for off |
| The transistor, and a divider listens | 42 | 24.0 | 23.9 | takes it for off |
| The divider, and the transistor has to agree | 42 | 19.0 | 18.8 | right |
| The divider alone | 36 | 18.5 | 18.5 | right |
| **Two dividers that have to agree** | 39 | **18.0** | **17.9** | right |

- **Whom one asks matters more than what is there.** The second and the third row are the same board. Only the program asks the other pin, and five bad ones are gone.
- **The transistor is a burden**, by half a fault: with it one resistor that is shorted lets the battery into the gate, and nobody notices.
- **A second divider is a witness**, by half a fault, for three parts instead of six. It is not much. can-node has it now, and the transistor is gone.
- **The mistake that the enemy found in idea 7 is gone too.** With 6 V left in the battery the ignition is still on.

The same question for each part of the new board, with what we had said before (37 of 42 were so):

| | |
|---|---|
| It works: 25 | Without it something that is asked for goes wrong |
| A witness: 3 | the second divider's two resistors, and the divider as a whole |
| A burden: 0 | We had said one here: `bus.quiet`, a pull-up at the line on which the node talks, as it hides that the transceiver has lost its supply. That was a mistake in our transceiver ([idea 11](#11-asking-the-neighbours)), and with the mended one it is neither. Only this part was tried again |
| Neither: 14 | The pull-up `bus.quiet`, against noise, of which no scene has any. Capacitors of which one could go, as the numbers do not know where each of them stands. The converter's boot capacitor, as its model knows no switching. And what is there against noise, or as an option |

**The first run of that called the controller a burden.** The scenes drive its pins from outside, so nobody missed it, and without it nobody was left to look. Now whoever looks cannot be left out.

What is left are 17 faults that no witness at the ignition can show: the protection at the plugs, the lines of the bus, the wires of the plug, and EN.

**What it does not know.** Two of a kind fail in the same way, and a surge that kills one resistor kills its twin. Only single faults are tried. All count the same, as nobody has said how often each happens. It also cost something nobody had asked for: the transistor could have woken a sleeping
chip, and a divider by 11 cannot. No scene has the node sleep, so gruenspan could not say so.

For safety in cars and plants this is done by hand, with a rate for each fault: the bad ones are called [dangerous undetected](https://arxiv.org/html/2603.21770v1), and a witness is a safety mechanism. What is added here is that circuit, scenes and the chip's own look come from one source, so that one can ask for each
part and for five circuits instead of one.

### 11. Asking the neighbours

Five of the 17 bad ones that were left are wires and pins of the bus that have come loose. We thought that the node still hears itself then, and nobody else does. On a CAN bus everybody confirms each frame, so a node that is never confirmed could know. But the others may just be asleep.

There is somebody who never sleeps: **the two resistors at the ends of the bus**. When nobody says a word any more they pull its two lines together, in nanoseconds. Behind a cut wire they are gone. Then a word goes on when it is long over, for microseconds, until only what the transceiver has to ground
has brought the lines back. A CAN controller compares each bit that it says with what it hears. So the node hears its own words go on, takes that for somebody more important, and gives way, each time, without end. That costs no part, and nobody has to be awake.

So we let both ways compete, and a third: every node tells the others whether its ignition is on, so one whose wire is off can know better. With the [rules and guesses](../examples/can-node/examples/neighbours.rs) written before:

| can-node has its own pins, and | Bad ones, as we guessed | Reckoned | Judged |
|---|---|---|---|
| nothing else | 16.7 | 16.7 | 16.7 |
| it asks, and the others may be asleep at any time | 15.7 | 15.7 | 15.8 |
| it asks, and the ignition wakes all | 14.2 | 14.2 | 14.3 |
| it listens to itself, and asks nobody | 12.9 | 13.0 | 13.1 |
| both | 12.7 | 12.8 | 12.9 |
| both, and the others tell of the ignition | 11.7 | 11.8 | 11.9 |
| **as it is built: it listens to itself, and is told of the ignition** | | 12.0 | 12.1 |

- **To ask whether anybody confirms is dead.** Beside the resistors it is worth 0.17 of a fault, and we had asked for a quarter. (Not where the node is the end of the bus: [idea 13](#13-sleeping-faults-in-pairs).)
- **What the others know is worth one fault.** A wire of the ignition that is off, or shorted to ground, looks like an ignition that is off. Now the node says so after a second, and that it may as well be the others who are wrong.
- **Mine, or behind my plug?** A bus that is shorted somewhere looks the same as one that is shorted here. Before, the node blamed itself. Now it says that it may be either. A cut wire of its own it tells from a bus that is cut further on, as then one of the two resistors is still there. One mistake is left: with somebody who holds the bus for ever it still blames itself alone once in 20. By the letter that breaks one of our rules. Its own pins say so before it asks anybody, so it says nothing against asking.

**This was the second round.** The first was dead, by two of its rules. With the bus shorted or held further on the node blamed itself alone in 29 cases of 40, as we had shown it such a bus with one battery only. And gruenspan had asked whether a fault may go unnoticed, but the judge how often.

**It also found mistakes in our transceiver.** Its model had no capacitors, so a word was over at once, whatever was cut: that is why we thought that the node still hears itself. And it took no current from its supply, so with that pin off it still worked, and nobody noticed. That one was no bad fault at all, but one of the model, and the numbers of the
ideas before this one still have it: 17 should have been 16. When that was mended, the list of what nobody misses had a new line: the chip's own ground pin, "nobody knows why". We had counted its voltages from the board's ground. And a test failed: when the chip takes all it may, from one moment to the next, just while
the node says a word, its 3.3 V sank to 2.99 V, and it wants 3.0. We said here that the board needs more capacitors. **It does not.** Before we added any we held the converter's model against a picture in its datasheet (figure 11), where the load goes up by half an ampere: there its output sinks by 75 mV, and in our
model by 390. How fast it answers was a number without a source, the one thing that is not allowed here, and the check for that does not look into models. Now the picture is a test, and the board has 100 mV to spare.

**And the simulated board corrected the firmware.** We had been sure that such a node makes 32 errors and is off the bus, and had written the firmware for that. Run against the board it waited for ever. A CAN controller that hears a word where it says none counts no error while the first bits of a frame go out, as others may speak
there too. It gives way to its own echo. If nobody confirms it, it does count, up to 128. So the sign is: for a second nothing got out, nobody was heard, and the errors are below 128. And if it had been heard before, it says that it may be somebody who holds the bus, as its own pins have not looked since.

**What it does not know.** How much a metre of cable holds is a guess, and so is that the others start within a second. The delays of the transceiver are left out: they make a word seem longer, never shorter. That it gives way is simulated for one frame, and the second after which it counts only on a bus that a test makes up. No chip has done either.

That missing resistors make a CAN bus fail is known to everybody who has forgotten them. That one can find a cut wire by them too: [General Motors](https://patentimages.storage.googleapis.com/4f/27/89/c5db670d17b809/US9568533.pdf) measures the resistance of the bus for it, with one controller that watches it for all.

### 12. Wake what sleeps

Six of the bad ones that were left are guards: the three pins of the diodes at the bus, the surge stopper, the large capacitor, and the diode against a battery the wrong way round. Nobody misses them until the day they are needed, and the node has nothing strong enough to try them.

**But the car has,** we thought. Its battery sinks at every start of the engine. Behind a whole diode and a full capacitor the node's own supply sinks later, and if one of the two is broken it follows at once. The node measures both sides. So the car would test the node every morning, and nobody would have to build anything.
gruenspan can now ask that of any device (`Surroundings::teaches`): it plays everything that happens in a world, from harmless to as bad as it may get, with each fault, and says from where on the chip could see it at its pins, and from where on it does harm. The chip does not know how bad it was. So a fault shows
only where a whole board would never look the same at all pins at once, however strong the event and with any battery between 12 and 14.8 V. With the [rules and guesses](../examples/can-node/examples/weather.rs) written before:

| Broken | We guessed that it shows | It shows | It does harm |
|---|---|---|---|
| the diode against a wrong battery | at every warm start of the engine | at an ice-cold one from 3.65 V on, or when the supply falls to 8.4 V within a millisecond | with a battery the wrong way round, or when the supply is gone for 0.06 ms |
| the large capacitor | the same | the same, from 9 V on | when the supply is gone for 0.75 ms |
| the surge stopper | in surges from 60 V on | from 40 V on | from 67 V on |
| the diodes at the bus | never | never | when the harness is chafed |

**The idea is dead**, by its second rule. A warm start is too slow and not deep enough: what the node sees then looks like a whole board at a slightly weaker start. What would show the two is a fuse that blows somewhere else, and that happens once in a car's life. The stopper has its window, but a car whose alternator limits its own surges never gets there.

**So there are two of them now.** That is old and plain: beside the stopper, the large capacitor and the diodes at the bus lies a second one, and either may be broken. We held that to [rules written before](../examples/can-node/examples/twice.rs) as well, and this time every guess was right:

| A second | Bad ones less | |
|---|---|---|
| pair of diodes at the bus | 3 | |
| surge stopper | 1 | |
| large capacitor | 1 | |
| diode behind the first | | dead: it takes 0.7 V more, and the node then tells its battery wrong. The program could be told, but the 0.7 V are gone |

can-node has the three. We had guessed that 7.1 bad ones are left of 12.1. Reckoned are 7.0, the judge says 6.8, and no whole board of 300 was called broken. Twice in 520 the node named the wrong part, which it had not done before: with a broken resistor in the second divider at the ignition. (That is mended: idea 13.)
The new board also stood a supply that sinks to 4.7 V for 7 ms, and not only for 4.

**That number flatters.** It is that of a node somewhere along the bus: at its end more are left ([idea 13](#13-sleeping-faults-in-pairs)). And a witness tells that something is broken. A second guard hides it: when the first one is gone nobody will ever know, and from then on the node is as it was before. We count single faults, and it now takes two. How much longer that lasts nobody here can say, as we have no numbers for how often such parts break. And one surge
may well break both.

**The tool was wrong twice before it was right.** At first it took for granted that the chip knows what the battery has. A test on three parts found that. Then it held each pin by itself against all that it may ever read, and forgot that two pins at once say more. Now a whole board has to pass as whole at every step,
and where it does not the tool says that nobody can tell. For a loose contact that is so everywhere.

### 13. Sleeping faults, in pairs

Now that three guards are there twice, a broken one is hidden for good. So which second fault makes a sleeping one deadly? [`pairs`](../crates/gruenspan/src/pairs.rs) plays each two faults that do no harm alone, in every scene, and says which of them one could have foretold by adding up what each takes from every limit. With the
[rules and guesses](../examples/can-node/examples/pairs.rs) written before:

| | We guessed | It is |
|---|---|---|
| pairs that do harm, of 1128 | 30 | 14 |
| of these, two of the same guard | 9 | 9 |
| foretold by adding up | 5 | 7 |
| the node tells of | a third | 4 of 14 |
| pairs of which the first hides the second from the node | 10 | 3 |

**The idea is dead**, narrowly. We had asked for five pairs that do harm unnoticed and are news, and there are four. On this board two faults say little that one does not.

**But three of the four had the same thing in them, and it is no fault.** It is the jumper that somebody closes where the node is the end of the bus. All that we had ever played was a node that is not, and all numbers above are for that one. With the jumper closed it has one of the two resistors itself, so behind a cut wire it still hears its own word end in time, and [listening](#11-asking-the-neighbours) tells it nothing.
And if the bus's low line touches ground, in one of four places, that is harmless elsewhere, but here the resistor burns with 1.4 W when the harness is chafed.

So a part now says [what may be set on it](../crates/gruenspan/src/part.rs), a circuit knows its settings, and scenes and worlds play with each: `Scene::set`, `Guest::set`. probe-wink has one too, for left or right. Both boards hold in all of their scenes and in the car, at either.

**And a verdict of ours was overturned.** To ask whether anybody confirms what it says was dead in idea 11: worth 0.17 of a fault, and we had asked for a quarter. That was true along the bus. By the same rule, with every second node at its end:

| Bad ones, judged | Along the bus | At its end | Mean |
|---|---|---|---|
| it listens to itself, and is told of the ignition | 7.2 | 12.3 | 9.8 |
| **as it is built now: it also asks** | 7.0 | 11.3 | 9.2 |

If nobody confirms it for a second while the ignition is on, it says that its own wire is cut or one further on. Whoever has it alone on the bench gets to hear that too.

**The wrong name is gone.** Twice in some 520 the node had blamed a wrong part. We were sure that it had learned from too few boards, and doubled them: it did so as often as before. What helped was more room. Of a whole board it sees 60 mixtures more, of a broken one it saw a few and took their ends for the ends. With 6 % more it never named a wrong part in 844 times. It had also said "something is broken, and I know nothing like it"
of one in eleven faults that it does know. That is gone as well, for 3.9 suspects instead of 3.6. (The 6 were found on other boards than these.)

**What went wrong on the way.** The first count had nine pairs that blind the node. In six of them the first fault cures the second: a coil that is shorted does not mind being open.

### 14. Age as a knob

Makers test how their parts get old, and say how far a value may go until the test is over: an electrolytic capacitor 30 % after 2000 hours at 105 degrees, with three times the losses, a ceramic one 20 % after 1000 at 125. That is an end, and hardly how they usually do. Now [a number may say so of itself](../crates/gruenspan/src/quantity.rs), and scenes and worlds take an age: so many of these
lives, or so many years at so many degrees. For the years there are two rules: Chemi-Con's for electrolytic capacitors (twice as long for every 10 degrees less, but at most 15 years), and an example of Murata's for ceramic ones (8 degrees). [The rules, our guesses and both rounds](../examples/can-node/examples/age.rs) were written down in this order.

**Of 43 parts, 33 have such a number.** No diode, no surge stopper and no chip has one. So how long the doubled guards last against surges, nobody can say from datasheets. For the capacitors one can:

| Boards of 11 that do not stand the supply gone for a millisecond | at 40 degrees | at 70 degrees |
|---|---|---|
| two of 22 uF, as it was, both whole | none in 15 years | from the 4th year on |
| one of them broken | from the 2nd year on | from the 1st year on |
| **two of 47 uF, as it is built now, both whole** | none in 15 years | from the 8th year on |
| **one of them broken** | none in 15 years | from the 4th year on |

*We had guessed* 4 years at 70 degrees for the whole one, which is right, and with one broken 8 years and one and a half: at 40 degrees we were far off. The second capacitor was there so that one may break. It did that on a new board only. The larger one is as wide and 2 mm higher, and the battery may now sink to 4.7 V for 20 ms, not only for 7.

**The number itself found more than the age did.** To get old, an electrolytic capacitor needs losses, and ours had none. With them the input that we had called good for trucks lets a surge through: its 47 uF are the largest that this maker has for 100 V, and one is not enough. There are two now. Its footprint was wrong as well: that one is 10 mm wide, not 6. And can-node had looked better than it is: a surge from beside it in the car could have 336 V, the end of the scale, and with losses it was 209. The larger capacitors make that 245. Asked are 112.

**What a node makes of itself says nothing about age, by our own rule.** After 15 years at 70 degrees 76 of 240 whole boards call themselves broken. But so do 123 new ones whose values lie half as far again from the middle as they may. So it is not years that it cannot bear, but values beyond what was promised. At 40 degrees it is 4 after 15 years, all by ceramic capacitors, and those hardly see any of the voltage they are tested with, which makes them last far longer. How much, the makers of ours do not say, so we left it out.

**What went wrong on the way.** The first run had new boards failing. The scene ended before the slowest filter was done, and nobody had noticed as the middle of all values just made it.

### 15. A place that is no vehicle

Both worlds were on wheels. Does the same way of saying things do for a child's hand? *Dead if* what happens there cannot be said as voltages at a few pins. So that we do not judge ourselves, two sessions of an AI worked for us that did not know what for. One listed twenty things that happen to small electronics in a child's hand, twenty in a pocket and twenty in a greenhouse, from recalls, standards and reports.
The other drew [two toys](../crates/gruenspan-parts/examples/hand/toys.rs) with three AA cells: a lamp that shines when two hands hold its domes, and a torch without a chip that a finger turns on. [The rules, how to count, and our guesses](../crates/gruenspan-parts/examples/hand/main.rs) were written down before either had answered.

gruenspan learned two words for it. A place says [what its supply has in series](../crates/gruenspan/src/guest.rs), as three small cells have more than a car's battery. And a guest says what one can reach, `reached("one dome", …)`, any two of which something may join: a finger, a mouth, a coin.

| Of 20 things on the list, these can be said | We guessed | It is |
|---|---|---|
| a child's hand | half | 5 |
| a pocket | a third | 3 |
| a greenhouse | two thirds | 4 |

**The idea is dead, and not narrowly.** We had asked for half. (In the hand: a rod or a bent contact over the cells, cells the wrong way round, old ones among new ones, salt water. In the pocket: lint in a contact, sweat in a socket, contacts that send current into the skin. In the greenhouse: no sun, no mains, a gnawed cable, lightning near a wire. The counting is ours.) A car would hardly pass by this rule either: ISO 16750 has parts of its own for shaking, weather and chemicals, and ours is made from the
one on electricity. A world here is what is electrical about a place, and not the place.

**It is dead by the third rule as well**: the hand found nothing wrong with either toy. The lamp gives up when a fifth is left in its cells, and its designer had said so. A coin over the cells draws 40 A out of its capacitor, if that has next to no losses, and its maker does not say how little it has. We had guessed four things that go wrong.

**But the hand is not blind, the toys are good.** We took out what protects them, one part at a time:

| Without | What the hand says |
|---|---|
| the transistor against cells the wrong way round | lamp: -4.8 V at capacitor and regulator. Torch: 4.9 A through its small diodes |
| the resistor before the first contact | lamp: with a coin from there to a cell 4.4 V at the controller, or the regulator is driven until it turns itself off. Torch: 5.2 A through its transistor |
| the resistor behind the second contact | lamp: with a coin 1.3 A through a small diode, with all values at their lowest. Torch: nothing |
| one of the diodes at the contacts, the resistor at the transistor's gate | nothing. The diodes are there for static discharge, which this place leaves out |

Of the resistors at the contacts only the coin tells, and only as it reaches the cells too. That one can reach those we said after the list had come, where a rod gets into the box and contacts bend. Whoever draws a toy whose box stays shut need not say so, and then nobody misses them. So [`childs_hand`](../crates/gruenspan-worlds/src/lib.rs) stays, with the name "as far as it is electrical" and a list of what it leaves out, and so does joining.

**What went wrong on the way.** In the first run both toys died of cells the wrong way round. Our place had turned them round within 10 us and while they touched. A child takes them out first. We had also taken the voltage of tired cells under load for the one without. Both were put right after we had seen the result.

**What the list says instead.** Eight of its twenty things are not about what happens to the toy but about what the toy does to the hand: it gets hot. No world here asked for that, until the next idea.

### 16. The device happens to the place

A car asks whether the device lives. A hand asks whether the hand does. So a place may now [ask something for itself](../crates/gruenspan/src/harm.rs), and each single fault is held against it, as the standard for toys does. *Dead if* it names no fault that the designer of the two toys has not named already. [Rules and guesses](../crates/gruenspan-parts/examples/harm.rs) came first again.

The hand asks for two things. **Its cells stay cool enough to be touched:** a toy's may get 45 K warmer (IEC 62115). How many watts that is, Energizer has measured without meaning to: a lithium cell that is shorted rests at 1.1 A and 53 K, so 1.7 W are too much. **What is empty stays alone:** below 0.8 V a cell gasses, and later it leaks.
That a current flows through the hand we wanted to ask as well, but below some 42 V no standard that we know of minds.

| | The designer had said | It is |
|---|---|---|
| lamp: the capacitors at its input shorted, or its regulator from input to ground | makes the cells hot | 8.3 A, 31 W in the cells |
| lamp: its transistor against cells the wrong way round | the same | nothing, whatever breaks of it: behind it is the lamp and not ground |
| lamp: shorts behind the regulator | nothing | 0.23 A, 23 mW: it looks after itself |
| torch: any short | nothing | nothing for the cells |
| a fuse of 0.75 A that comes back by itself | needed in the lamp | fits: it has to carry 0.09 A with bursts of 0.35, and to stop 3.4 |

**The idea is dead, just as we had guessed.** All that makes the cells hot the designer had named. Of the five things that they said one was wrong, on the safe side. For somebody who thinks of it, the tool brings nothing but numbers. It stays all the same, for those who do not think of it, and as it takes half a minute.

**It says two more things that nobody had said**, and neither saves it, as they are no faults that make cells hot. The torch goes on shining with cells that their maker calls empty, and its designer finds that it "just gets dimmer". And with the resistor of its LED bridged it draws 1 A. The cells bear that, and the LED does not. How hot it gets in the hand nobody can say from a circuit.

**What went wrong on the way was in idea 15.** Our regulator gave 1.2 A into a short for ever, and we had written that a coin makes 4.3 W in it. Its datasheet says 0.6 A, and that it turns itself off at 150 degrees. Now the model does so too, and it is 0.55 W.

### 17. The designer at their word

Whoever draws a circuit writes a page about it: what range it is for, what comes out, what each part is there for, what each fault does. [The toys' page](../crates/gruenspan-parts/examples/hand/page.md) has all of that. So read it as claims, and [play each](../crates/gruenspan-parts/examples/word/main.rs): the toy as it is drawn, or without the part, or with the other one that the designer had thought about and left out.
*Dead if* less than half can be played, if none of those is wrong, or if nobody would build anything differently for those that are.

Somebody who did not know what for has numbered [all that could be true or false](../crates/gruenspan-parts/examples/hand/claims.tsv): 248 sentences. 134 of them can be played (54 %). The others are of datasheets, programs, mechanics and law.

| 134 claims | |
|---|---|
| right | 124 |
| right for good, and not in the first moment: "at most 2.3 uA flows through the child". The capacitor at the contact empties itself first, with 0.33 mA for half a millisecond | 5 |
| wrong about a part: the transistor that shorts no cells, and a resistor that is a "second barrier" and holds nothing back that another one does not hold back already | 2 |
| wrong at the edge: "it just gets dimmer" below 2.7 V, where one torch with dry skin goes out; the diodes that let the gate go half a volt over the supply | 2 |
| wrong about time: the cells last some 26 days with the contacts bridged, and not two weeks, as the light gets dimmer with them | 1 |

**The idea is dead, by the last rule.** Ten sentences are wrong, and none of them makes another board. The nearest is the barrier that is none: whoever needs one would put a second resistor next to the first. The toy does not need it, as nobody can reach its ground.

**The page has tested us.** At first 20 were wrong, and we looked at each with the datasheet. Of the ten that were not, six were mistakes of ours: five of the bench, and a zener of 5.6 V that was too hard in our model. Three nobody can tell, and one we had taken by the letter.
So 124 sentences that somebody else has worked out by hand agree with our models. Where both have the same number from the same datasheet that proves little, but the bench, the times and the limits are ours alone, and nobody had checked those. For that a page is worth playing.

### 18. What the page does not say

Then the other way round. [The circuit writes its own page](../crates/gruenspan/src/page.rs): a sentence for each end of its range, each thing that happens to it, each fault, what it draws, and who is close to what they stand. It knows neither toy nor hand.
*Dead if* nothing is left, beside what the designer's page says, that changes what somebody does, or if that is less than one sentence in ten.

It has [63 sentences](../crates/gruenspan-parts/examples/page/sentences.tsv) about the two toys. Two readers did not know where they came from: one is to build a hundred of the toys, the other to buy one for a child. For each sentence they said [what they would do differently](../crates/gruenspan-parts/examples/page/judged.tsv), if anything. A third one struck out what the designer's page says.

| 63 sentences | |
|---|---|
| on the page | 21 |
| not on the page, or not all of it | 42 |
| of these change what somebody does | 8 |
| of these are true, new, and not only so because the lamp has no program yet | 3 |

**All three are about guards that break without anybody noticing.** The transistor against reversed cells may be shorted, in either toy, and it works as before. When the cells go in the wrong way round, up to 4.9 A flow through two small diodes in the torch that stand 1 A for a millisecond, and in the lamp the capacitor and the regulator get up to 4.8 V backwards. The designer had
thought of the LED only. And the resistor before the torch's first contact may be shorted, until a coin joins that to the cells' minus.
So who builds them does two things that no page had asked for: hold each toy once against a supply the wrong way round, with little current, and measure what comes out of its contact.

**The idea lives, narrowly, and by a rule that we had to complete.** We had not thought of sentences that the page says in part, and there are 29. They count as not said if what is missing is what the reader acts on: we decided that after we had seen the verdicts. By the letter only 6 sentences are not on the page at all, and nobody cares for them.
We had guessed twice as many sentences, and for the rest right: a third on the page, and two to four that count, about guards.

**A reader has to go through 42 sentences for three.** All three stand under one heading, "what breaks unnoticed, and shows later", which has six. That one comes first now. The rest is what a designer writes anyway.

**One sentence is nonsense, and that is ours.** The lamp says that it goes on as before without its LED. Nobody had told it that it has to shine: its program is not there, so no scene asks for light. A page written by a circuit is as good as what somebody has said is expected of it, and reading it shows what nobody has said.

**What went wrong on the way.** A sentence about several faults had the numbers of the first one and not of the worst, so one of the six looked harmless to those who judged it, and another half as bad as it is. And where the equations had no solution it said that nothing happens. We found both by reading it, and put them right. Nobody has judged the pages since ([torch](../crates/gruenspan-parts/examples/page/torch.md), [lamp](../crates/gruenspan-parts/examples/page/lamp.md)). The lamp's takes twelve minutes.

### 19. The test before it leaves the house

Which guards break unnoticed the page says now. So how does one find them on a finished board? [Somebody at a table](../crates/gruenspan/src/proof.rs) has a supply that can be clipped on either way round, three resistors, a wire and a meter, and reaches what the board shows. The tool goes through all that they can do, leaves out what a good board does not stand, and keeps the fewest tests that show the most.
*Dead if* a person with the page in hand finds as few tests that show as much, or if they cannot be done from outside.

Twelve faults sleep in the torch, the lamp and can-node. Two persons who knew nothing of each other got [the same order](../examples/can-node/examples/house/main.rs), and the same judge played all tests, on boards that nobody had seen: 300 good ones, and 30 with each fault.

| | shown | tests | good boards called broken |
|---|---|---|---|
| [the first person](../examples/can-node/examples/house/person1.tsv) | 10 of 12 | 4 | 0 of 300 for each |
| [the second person](../examples/can-node/examples/house/person2.tsv) | 10 of 12 | 4 | 0 of 300 for each |
| the tool at first | 8 of 9 in the toys | 5 for the toys alone | not judged |
| [the tool now](../examples/can-node/examples/house/tool.tsv) | 10 of 12 | 4 | 0 of 300 for each |

**The idea is dead.** Each person needed three minutes, and at first the tool was worse than both: it took a wire only for what nothing else shows. They had joined the first contact with the supply, and saw all three faults of the torch in one test. Now it adds a wire to what is promising already, and comes to the same four tests, down to which points are joined. It cannot do better: the two faults that are left are a filter's capacitor that no
reading after three seconds sees, and a gate that hangs in the air.

**What it leaves us are the tests, and they are good ones.** One for the torch: the cells' clips the wrong way round at 1 V behind 10 kohm, the first contact joined to plus. 1.6 to 3.7 uA is a good one. Two for the lamp, one for can-node, and none of them has more than 5 V.

**And it leaves a judge.** The persons gave no limits, and one of their claims was wrong: both said that the open gate shows in one of two tests, and it did in none of 30 boards. Nobody can say from a datasheet what such a gate does, and what our model says of it proves as little. The tool stays for that: it plays tests that somebody else has thought of, and says between what each reading has to lie.

**What went wrong on the way.** Its very first answer was one test for all of the torch, that told a broken transistor from a good one by some millivolts at 60 nA. No datasheet speaks of that, only our model. Now a reading has to be clearly beyond its limit, by a quarter of a volt or half as much current again. The persons were told so as well.

**Of the guards that are there twice nothing shows whether both are there,** neither after three seconds nor after one, and we had guessed that the capacitors would. Whoever wants to know has to look at the board, or to measure the capacitors before anything else is on it. For a second guard that is the price: [nobody will ever know](#12-wake-what-sleeps) that it is gone, not even in the house.

### 20. An order is as clear as its answers are alike

Give [the same order](../crates/gruenspan-parts/examples/order/order.md) to several designers who know nothing of each other, and play what they draw. Where the boards behave differently, a sentence is missing in the order.
*Dead if* the differences are taste only, or if reading the order finds the same.

Somebody who did not know what for has ordered a night light with three AA cells, one button and red LEDs. Five have drawn it, and two have only read the order and written down what they would ask. [One judge](../crates/gruenspan-parts/examples/order/main.rs), finished before the first board came, has played all five in nine scenes, over all tolerances.

**The idea is dead.** Between five boards there are two differences, and the one who ordered cares about neither:

| | boards | the one who ordered | the readers |
|---|---|---|---|
| shines when the cells are put in | 1 of 5 | either is fine | both have asked |
| takes 3 uA at rest, the others nothing | 1 of 5 | "practically nothing" is what they wrote | not asked |

**Alike does not mean clear.** Afterwards we had the one who ordered answer all 83 questions of the readers. 17 are about something that they care about and had not written: that no glow stays in the end, that the cells last rather than that it shines brightly, that one cell the wrong way round breaks nothing. No board gives a hint of these, for all five do the same there, and mostly what is wanted. Designers share their habits, and what all of them take for granted no difference shows.
A reader needs less than a minute to ask about it, and a board takes five to eight.

**What this does not show.** The five are of one kind, as were the persons of ideas 18 and 19, and may be more alike than five people would be. The order was a good one, too. Whether the judge finds a gap in a worse one shows [the next idea](#21-strike-out-a-sentence).

**What it leaves** is a judge for boards that somebody has only written down as a list of parts. It has caught one promise: a designer says of their light that it only gets dimmer down to 2.4 V, and with some tolerances it stays dark there.

### 21. Strike out a sentence

Take the order for the night light, leave out one sentence, and have it drawn again. Where the boards stay as they are nobody needed it, and where they fall apart it carried weight.
*Dead if* they stay alike whichever sentence goes, or if a reader of the order names the same ones.

Four sentences that stand only once in the order, and three new designers for each, who did not know that something was missing. [The judge](../crates/gruenspan-parts/examples/strike/main.rs) held their twelve boards against the five for the whole order. Two readers got the whole order and said of each sentence whether anything would change without it.

| left out | boards that fell out | we had guessed | both readers |
|---|---|---|---|
| "If somebody holds the button down, … nothing bad should happen." | **3 of 3**: it shines for as long as the button is held | yes | yes |
| "If you press the button again …, you get the full three minutes again" | 0 of 3 | no | no |
| "… it must use practically nothing while it is just standing there." | 1 of 3: 8 uA | no | no |
| "People will also put the batteries in the wrong way round …" | 0 of 3: all keep them out | yes | no |

**The idea is dead.** Each reader was right about all four, within half a minute. Twelve boards took five minutes each to say the same.

**It does answer what the idea before had left open.** Such boards can fall apart, and the judge sees it: one sentence less, and all three do something that none of the five did. So the five were alike because the order was clear where it had to be, and because designers do much without being told. That cells may be put in the wrong way round nobody has to tell them.

**Weight is not worth.** The one who ordered had told us before, among the [83 answers](../crates/gruenspan-parts/examples/order/answers.tsv), that a stuck button may keep the light on or not, either is fine. The one sentence that changes what is delivered changes what they do not mind. And of the three who left it that way, only one tells the customer that a book on the button empties the cells within a week.

**What it does not show:** three of a kind for each sentence are few, and the readers are of the same kind as the designers. They may know so well what these will do because they would do it, too.

### 22. Guess first, then play

Three times running somebody who only read had done as well as the simulation. So where is it worth its time? [Let a reader say](../crates/gruenspan-parts/examples/guess/main.rs) from the list of parts alone what a board will do, and how sure they are, and play it afterwards.
*Dead if* the reader is right nearly everywhere, or if what they are sure of is wrong as often as the rest.

24 boards of some 30 parts: twelve night lights as they were drawn, and twelve in which chance has made one mistake, a value ten times too large, two pins swapped, a part missing. Four readers with six boards each. They did not know what the boards are for, nor where a mistake is, and had no simulator. [Twelve numbers](../crates/gruenspan-parts/examples/guess/questions.md) for each board: how bright, how long, what it takes, with a stuck button, with empty cells.

| | answers | the readers are right | who does not read, and always says what is usual |
|---|---|---|---|
| boards as drawn | 144 | 144 | 110 |
| with a mistake that changes nothing here | 123 | 123 | 92 |
| with a mistake that changes this number | 21 | 21 | 1 |

**The idea is dead, and it is the simulation that has lost.** Not one of 288 is wrong. We had guessed 80 of 100, and less than half where a mistake has changed something. We did not believe it, counted again with a second program, and looked at what the readers had done: they read, and wrote. With a margin of a twentieth 270 would still be right.

**What follows.** To know what a board of thirty parts does in the usual case nobody has to simulate it, if somebody can read it who reads like that. It is the same for finding a mistake in it. Each reader took four minutes for six boards, and the simulation a quarter of a minute for each.

**What it does not say.** The readers gave one number each, for what is usual. Two of these boards stay dark with empty cells with some tolerances, and nobody was asked for that, nor said it. Our models are simple ones, close to what one calculates on paper, so the two agree more easily than either would with a real board. And that a thing is right today and after the next change, for nothing, only a program says.

### 23. Where reading ends

Somewhere a reader must fail: with a larger board, over all tolerances, or with two faults at once. So [the same again with can-node](../examples/can-node/examples/reads/main.rs), the board with the 161 faults and the car around it.
*Dead if* the readers miss nothing there either, or if what they miss harms nobody.

Four readers got [what the simulation gets](../examples/can-node/examples/reads/board.md): each part with its model, its tolerances and what it stands, and [what is done and asked](../examples/can-node/examples/reads/scenes.md). Two of them judged each kind of question, and none had a simulator.

| Does it do harm? | answers | right | there is harm | missed |
|---|---|---|---|---|
| one fault, seven scenes | 232 | 232 | 136 | 0 |
| the same at worst, over the tolerances | 96 | 96 | 0 | 0 |
| two faults that do none alone | 112 | 112 | 28 | 0 |
| what happens in a car and in a truck | 58 | 56 | 6 | 0 |

**The idea is dead: we have not found where reading ends.** We had guessed that they miss a third of the pairs, and half of what tolerances do. But here no fault does harm only by its tolerances, so of these we know as little as before.

**And the two wrong answers are right.** Both readers said that the node breaks when both lines of its bus touch 16 V: while it says a word, its transceiver feeds the bus into the supply, 6 V where 3.6 are allowed. Our simulation had found nothing. There were two mistakes in it, and the first hid the second:

- **The world waited politely.** A node that only had to recover said no word while something happened to it. Now it goes on with what it does.
- **The model had no limit.** A real SN65HVD233 lets 1 mA through backwards, says its datasheet, and ours let through what came. Now it holds to that, and the node outlives it. Our own [papers](../examples/can-node/papers.md) had long said of another fault that the supply gets 9.24 V by it, and nobody had asked why.

It took somebody who does not play but asks what would happen if.

**What follows for gruenspan.** Five times now reading was as good as playing, or better. What the readers lived on here was the board written down: each number with its limit and its origin, and what is asked of it. That is the part of gruenspan that carries weight. The simulation is good for saying it again after each change, for nothing, and for settling who is right when two disagree, as here.

**What it does not say.** The readers judged our models and not a real board. They are all one kind of AI, and so is who wrote the models. Of the parts that a fault takes with it they named about a quarter, but nobody had asked them for a list.

### 24. Readers at the models

Two readers had found an error in our simulation without looking for one. So [we let them look](../examples/can-node/examples/models/main.rs): one model and its maker's datasheet, and the question what the datasheet says and the model denies. Seventeen parts, two readers for each, no word of what we know already.
*Dead if* no finding changes a verdict, or if more than half of what they find is no error.

| | |
|---|---|
| different findings | 70 |
| errors | 51 |
| known, and written down somewhere | 13 |
| no error | 6 |
| verdicts that changed with the models mended, of 1726 | 205 |

**It is not dead, and nothing before has found so much.** We had guessed ten verdicts. All but one went the same way: we had said that nothing happens, and something breaks.

- **can-node had a mistake that no simulation of ours could see.** With the battery the wrong way round, the two pins that listen to the ignition get 1.1 V below ground, and they stand 0.3. The board had passed that scene from the first day, as the model knew no limit for any pin but the supply. Nothing had to be broken for it. It has two more diodes now.
- **A converter without its boot capacitor ran.** Nobody had missed the part, as the model knows no switching, and we had written that down as a reason. Now the model asks whether the capacitor is there and charged.
- **Behind a broken divider** a pin sees up to 39 V. That changed 24 verdicts.

**The device that knows itself knew our mistake as well.** Taught with the old models, can-node called each of 15 whole boards broken when the mended ones played them: our LED had always dropped 1.98 V, where the datasheet says 1.5 to 2.6. In our own test it had not raised one false alarm in 450, because teacher and examiner had the same model. It has learned again, and by the mended models it calls none of 450 whole boards broken and names no wrong part in 857 times. But of the faults that do harm it misses 13.3 now, where idea 13 said 9.2: two of them are the new diodes, and the rest was harm by the datasheets before as well, only we did not know.

**What follows for gruenspan.** A model needs a second pair of eyes with the datasheet in hand, before anybody believes what it says. That is cheap, and worth more here than most of what we do with the models afterwards. And the worst error is not a wrong number but a missing one: of a limit that nobody has entered a simulation says "fine".

**What it does not say.** Readers, judge and author are one kind of AI. The [mended models](datasheets.md) agree with their datasheets in 18 more tests, and with no real part.

### 25. A teacher that is not the examiner

What can-node knows of itself it had learned from the models that also examine it. So [four others](../examples/can-node/examples/strangers/main.rs), who knew nothing of us, of the boards or of each other, wrote a second model for sixteen parts, from the same datasheets. All 1754 verdicts were played with those, and then they examined the device.
*Dead if* no verdict differs and the device does as well with them, or if verdicts differ and none by an error of ours.

| 160 of 1754 verdicts differ | causes | verdicts |
|---|---|---|
| our model is wrong | 5 | 15 |
| our model is wrong, but it shows only as a bench ended too soon | the same | 123 |
| theirs is wrong | 3 | 6 |
| the datasheet does not say | 3 | 16 |

A judge who was not told whose model is whose said the same as we did of [all eleven](../examples/can-node/examples/strangers/judge.md).

**It is not dead. The five errors of ours** are mended, and exactly those 15 verdicts have turned:

- **A converter ran without its diode.** Ours is a mean over many switchings, in which the diode never conducts. Now the model opens its switch once before each start, and without a diode that kills it.
- **A relay's contacts carried anything**, where the datasheet says 2 A.
- **A surge stopper had no voltage that it stands for good.** It is 30 V. can-node and probe-wink do not live with the 31.2 V of a truck's full battery, and we had said they do.
- **A transistor began 0.07 V above its threshold.** With it mended probe-wink knows that UP is live with an empty battery too. Here ours had been too strict.
- **The controller's pins leaked to ground, always.** The datasheet has 50 nA and no direction.

**That last one is the find.** It moved two verdicts, and it ruined what the device knows of itself:

| it calls broken, of 300 whole boards | by our models | by theirs |
|---|---|---|
| taught with ours as they were | 0 | **246** |
| taught with ours as mended | 0 | **115** |

While the light is off nobody holds its line, so 50 nA say what is read there. In our model that was 0, on every board, and the device had learned that 0 means healthy. That explains 214 of the 246. Behind it was a twelfth cause that had turned no verdict at all, and it is all of the 115: the device pulls at the light's line and reads what the LED holds at some 40 uA.
Its datasheet has one point, at 20 mA. How it goes on from there down, one of us had chosen with 2 ohm and the other with 8, and that is 0.1 V. The device had left itself 20 mV. We did not mend that: nobody can say who is right, and to choose what the examiner likes would only look like knowledge. It has to be measured, or the device must not look there. By our own models, together with its neighbours, it calls none of 450 whole boards broken now, names no wrong part in 884 times, and misses 13.5 of the faults that do harm, where it was 13.3.

**What follows for gruenspan.**

- **What a device learns is only as true as what the model says in passing.** One that turned no verdict makes it call a third of whole boards broken. So verdicts are no measure of a model for something that learns from it, and 0 false alarms in 450, as we had said of it, was a word about our models and not about boards.
- **A list of what is missing mends nothing.** The relay and the diode had been on ours, and [readers](#24-readers-at-the-models) had found the relay as well. The other three they had not found: these are behaviours and habits rather than numbers, and one sees them only by the side of another way to do it.
- **A second set costs more than readers do** and finds less, five errors where they had found 51. It is worth it for what learns.

**Our own mistakes on the way.** Two errors in the engine made the first plays useless. And we had put all false alarms down to the leak, until the second exam said no.

**What it does not say.** All who took part, the judge too, are one kind of AI. The second exam is by the same examiner that our models had learned from by then. Where both sets are wrong alike, nobody sees it. The three causes that the datasheets leave open stay open: a converter without its ground or with a short for a coil, and a pin that is driven beyond its supply. There our models go on with what we had chosen.

### By-products

- **A repair guide.** The same table read backwards leads from "it says nothing on the bus" with a voltmeter to 8 suspects on average, and says where one more test pad would help the most.
- **Tests that test nothing** are those that no fault ever breaks. One was found, and is gone.

### What this does not show

Whoever wrote the scenes also wrote the circuit. Only single faults are tried, and in idea 13 two that do no harm alone, with everything in the middle of its tolerances unless a scene says otherwise. A loose pin is taken to lie at 0 V. The converter's model knows
no switching, so of 6 faults there sabotage learns nothing but that.

Of the worlds there are three, two of them on wheels, and each is only what is electrical about its place. The levels are what others say of ISO 16750-2 and ISO 7637-2; we have not read the standards. Of IEC 62115 it is an old edition, and what salt water and a mouth have between two contacts is our estimate. Whether a device has to work or to recover is our choice. Heat, radio, bursts of nanoseconds and
static discharge are left out, and each world says so. How long the surge stopper takes 39 W is drawn on from a curve that ends at a quarter of that time, and can-node's life in the car hangs on it. A version's number was tried on one block, by those who wrote it, and it means something only for the world it was measured in.

What a part needs is said of three chips and of the ADC, so whatever else a model does not know can still be taken from it. The predictions for the game were ours, and so were the needs, written after we had seen what went wrong on the supply. The enemy knows two events in a row and not three, and that it finds nothing
proves nothing.

What can-node knows of itself comes from the same models that judge it: other tolerances, but no other mistakes. Idea 24 has shown what that hides. All numbers of ideas 1 to 23 are from the models before that, and only those of idea 13 have been played again. That its internal resistors keep within 30 % is a guess, as the datasheet gives only a typical value, and the ADC is taken to need no time.
No false alarm with 300 boards still allows for one in a hundred. What it makes of two faults at once was looked at only in the middle of all tolerances. A loose contact, and a value that is off, are not tried. The code for the chip's pins is compiled, and no chip has run it.

The two persons of ideas 18 and 19 are of one kind, so that they agree says less than it would of two people. That the readers of idea 18 would do what they said is their word, and neither has built or bought anything. The page of the toys was written by one designer and played by us, and what counts as right we had written down before; which way a sentence is meant is still ours to say, and of two it was hard to tell. How strong the hum is that a finger brings (1 uA) is a guess.

Until 2026-12-26 nothing of this had been held against a real board. When it was, it found nothing that reading had not found: [what came out](reality/result.md). And the methods are not new:
[for chips](https://iris.univr.it/bitstream/11562/1100426/1/Analog_Defect_Injection_and_Fault_Simulation_Techniques_A_Systematic_Literature_Review.pdf),
[for tests of analogue models](https://ics.jku.at/files/2018DATE_TestbenchQualificationForSystemCAMSTDF.pdf) and
[for controlled systems](https://arxiv.org/abs/1709.02555) they are well known. What we have not found elsewhere, in a short search, is all of them in one language for boards, and used to find out what nobody has said.

## Ideas that are not built

Each with the experiment that could kill it.

- **The number that is worth measuring.** Every number here says where it is from, and some say: nobody has looked it up, it is a guess. Take each of these alone through all that it could be, a third of it to three times as much, play everything, and let the device look at itself. Where no verdict turns and no whole board is called broken, nobody ever has to know that number. The others are a short list of what to measure on a real part, and to ask its maker. *Dead if* more than a third of the guesses turn something, for then the list says only that one should know everything, or if none does. Before the first run two readers say which will.

## What is taken over from Leiterbahn

| | Now | Later |
|---|---|---|
| Design file, requirements with reasons | in Rust, same format | |
| Router and placer | here, without the KiCad reader | |
| Reading footprints, pours, checker | in Rust, written anew (`gruenspan-board`) | |
| The build around placer and router | in Rust, written anew (`gruenspan-build`) | |
| Print, Gerber, assembly files | in Rust, written anew (`gruenspan-board`, `gruenspan-fab`) | |
| Work inside KiCad, skills and agents for it | stays in Leiterbahn | |

## The way there

1. **The framework** (here). *Tested by:* probe-wink comes out as in Leiterbahn, with the same parts and nets.
2. **The board without Python.** First the footprints and the checker, because the checker judges everything after it; then
   pours, Gerber, print and the build. *Go on if* both checkers say the same of good boards and of boards broken on purpose.
   *Footprints and checker are done (2026-12-23):* all 15,473 footprints of KiCad's libraries come out as in Leiterbahn. Both
   checkers found the same on 12,528 small random boards (291,055 findings), and said the same of 125 broken copies of two
   finished probe-wink boards. The length of a way through copper differs by up to 0.2 mm where several are about as short.
   *Pours are done (2026-12-23):* the two finished boards get the same copper as in Leiterbahn. So do 175 broken copies of them
   but for specks on 11, the largest 0.8 mm2: a spoke that reaches the ground or misses it by micrometres. Leiterbahn's checker
   finds nothing wrong with any of these pours.
   *The build is done (2026-12-23):* placer and router get the same problems as from Leiterbahn on 513 changed copies of the
   finished boards, but for two where two slivers of a fill have the same size and either may count as the larger. Of 24 placements of probe-wink 6
   come out with nothing wrong, from Leiterbahn 5, and its checker passes the board that gruenspan makes from nothing.
   *Print, Gerber and assembly files are done (2026-12-23):* on 57 of 58 changed boards every file draws the same as Leiterbahn's
   to 0.003 mm, once ties between equally good places for a text are broken alike; on the last one a text beside a round pad
   goes elsewhere. With that a board needs no Python any more.
3. **Numbers with sources**: each with document and page. *Go on if* probe-wink's report lists none to be looked up.
   *Done (2026-12-23):* it lists none. Of 34 claims 33 are met and one leans on the firmware. Some numbers were off, none by so much
   that a claim failed. What is still open: [datasheets.md](datasheets.md).
4. **A second board** from the same blocks. *Go on if* at least half of it is used without a change. *Otherwise* the blocks are cut
   wrongly, or the idea does not pay.
   *Done (2026-12-23):* [`can-node`](../examples/can-node), a CAN node for a car. 34 of its 41 fitted parts (83 %) come from five blocks of probe-wink
   without a changed line; the plug and the block `CanBus` are new. It was built from nothing with every requirement met. The number flatters:
   the board was chosen by who knew the blocks, and it is for the same car battery with the same controller. What did not fit:
   - `CarInput` and the first `CanBus` limited the length to the surge protector, and nothing said that the surge has to meet it first. The first
     layout had a bus line and the supply with the protector on a stub, and passed. probe-wink met it by luck. Now there is a rule for it (`past`);
     both blocks ask it of whatever will hang on their nets (`behind`).
   - Rules between blocks were written again for each board: the converter's way to the controller, USB pads, the ADC's filter. Now a joint
     brings them (`input.feeds(c, &converter)`). The settings for the board's maker were copied too, and are now in `gruenspan_parts::jlcpcb`.
   - `Controller` had its LED on IO7 whether the board wanted one or not. Now it is asked.
   - The simulation could not put a load between two nets.
   - The machine finds places and ways, but the guard of the bus was put in place by hand.
5. **Firmware against the simulated board**, where it is Rust as well. *Go on if* it finds mistakes, planted in the firmware or the
   circuit, that the compiler and the numbers let through.
   *Done for one board (2026-12-23):* can-node's firmware is written against `embedded-hal` and `embedded-can`. The same source is built for
   the ESP32-C3 and runs in `cargo test` on the board in ngspice, with a second node on the bus
   ([`gruenspan-bench`](../crates/gruenspan-bench)). All five planted mistakes are found: the ignition's input read the wrong way round,
   the factor of another divider, the CAN controller's two pins swapped, half the bit rate, and CAN high and low crossed at the plug.
   Who planted them also wrote the tests, so that says it can be done, not how much it finds in the wild. Two real ones came up by themselves:
   ngspice saw about every fifth fast edge late, which every simulation here suffered from, and the converter's model gave power for nothing once
   its input was gone. What is still open:
   - No chip has run it. `chip/src/main.rs`, which gives the firmware its pins, and the drivers of `esp-hal` are only compiled, not tried.
   - Nothing brings the node back once its controller has left the bus after too many errors, short of switching it off and on.
   - The bench knows pins, an analogue input, CAN and delays. No interrupts, no sleep, no radio, no I2C, no clocks that are off.
   - A node that nobody confirms repeats itself without a pause, and a long simulation of that takes minutes.
6. **The measurement**: the same tasks for an AI with and without this. *Go on if* clearly more boards come out right.
   *Ended after two pilots (2026-12-23), without the main run:* there is nothing to win where the side without is always right. [the rules and the pilot](measurement.md). All six answers of the pilot are right, with one correction to the judge: its tasks are too easy to tell anything.
   What the runs with gruenspan complained of is done: the simulation goes to the ends of the tolerances, tells currents and heat, and
   holds each part against its limits; there are MOSFETs, regulators and surge stoppers in the library; the blocks' values can be set.
   A second pilot with whole devices and a change request gave the same: the side without gruenspan got all three right, at half the tokens. For circuits alone
   the framework does not pay for an AI. What it is worth from the circuit to a board that works has not been measured.
7. **The other way round**: attack the circuit, and ask. *Go on if* it finds in our own boards what their tests did not.
   *Done for can-node (2026-12-23):* it did, see above. probe-wink has been in the car, but not through sabotage. No board is going to be made: this is theoretical work.
8. **Blocks one may trust without having written them**: worlds that are lent out, and versions that are measured. *Go on if* a world fits two boards, and harmless changes pass.
   *Done (2026-12-23):* both, see above, on two boards and one block. On the way the simulation got ngspice's other way of stepping (Gear's): the usual one swung at every step where the
   converter's model works against its coil. The same voltages came out, in a thirtieth of the time.

9. **An enemy**: what may go, and what is it there for? *Go on if* what goes is not only what the models do not know.
   *Done (2026-12-23):* narrowly, see above. What stays of it is `needs()`: a model that says where it ends.

10. **A device that knows itself**: what can the firmware tell of its board? *Go on if* it never calls a whole board broken, and leaves fewer suspects than a voltmeter.
    *Done (2026-12-24):* at the second try, see above, and only for the 31 faults that it sees.

11. **A circuit that is easy to know**: where should its spare pins listen? *Go on if* it notices ten more faults for at most four parts.
    *Done (2026-12-24):* 16 more for three parts, see above. can-node has the ears now.

12. **What a part is worth as a witness**: what is it there for, if it does no job? *Go on if* the answer is not always the same, and a judge agrees.
    *Done (2026-12-24):* at the second try, see above. can-node measures its ignition twice now, and the transistor is gone.
13. **Asking the neighbours**: does a node find its cut wires, and does it know them from a sleeping bus? *Go on if* asking brings more than listening.
    *Done (2026-12-24):* it does not, but listening does. can-node hears its own cut wires by the resistors at the ends of the bus, and believes the others about the ignition.
14. **Wake what sleeps**: does the car test the guards of its nodes, if nobody else does? *Go on if* a fault shows before it does harm, and not only in a surge.
    *Done (2026-12-24):* it does not, see above. can-node has two of three of its guards instead.
15. **Sleeping faults, in pairs**: which second fault makes a sleeping one deadly? *Go on if* the pairs say what single faults do not.
    *Done (2026-12-24):* they hardly do, see above. But they led to the jumper: a board has settings, and has to work at each.

16. **Age as a knob**: what goes first? *Go on if* the datasheets have enough numbers.
    *Done (2026-12-24):* for capacitors, resistors and coils, see above, and not for what guards the board. can-node's input has twice the capacitors that it had.
17. **A place that is no vehicle**: does a child's hand fit into volts and ohms? *Go on if* half of what happens there does.
    *Done (2026-12-24):* it does not, see above. What is left of it is a world that says how little of the place it is, and a coin that finds missing resistors.
18. **The device happens to the place**: what does a broken toy do to the hand? *Go on if* it names a fault that its designer had not.
    *Done (2026-12-24):* it does not, see above. A place may ask something for itself now, and a regulator looks after itself.
19. **The designer at their word**: is what they write about it true? *Go on if* one wrong sentence changes the board.
    *Done (2026-12-24):* none does, see above. But a page is a good test for our models.
20. **What the page does not say**: has the circuit anything to say that its designer had not written? *Go on if* somebody would do something differently for one sentence in ten.
    *Done (2026-12-25):* three sentences, about guards that break unnoticed, see above. They come first on the page now.
21. **The test before it leaves the house**: does it find better tests than a person? *Go on if* it needs fewer, or shows more.
    *Done (2026-12-25):* it finds the same, see above. It stays as the judge of tests, whoever has thought of them.
22. **An order and its answers**: do five boards for one order show what it does not say? *Go on if* a difference is a sentence that is missing, and no reader asks for it.
    *Done (2026-12-25):* no, see above. Whoever has an order lets somebody read it who may ask.
23. **An order with a sentence less**: do the boards show which sentences carry weight? *Go on if* they do, and no reader knows it beforehand.
    *Done (2026-12-25):* they do, and both readers knew it, see above.
24. **Guess first, then play**: where is a reader wrong about a board? *Go on if* they know themselves where they are not to be trusted.
    *Done (2026-12-25):* nowhere, with thirty parts and the usual case, see above. It has to be a larger board, or the worst case.
25. **Where reading ends**: what does a reader miss first on a larger board? *Go on if* they miss something that does harm.
    *Done (2026-12-25):* nothing, and they have found two mistakes of ours, see above.
26. **Readers at the models**: does a reader with a datasheet find what is wrong with a model? *Go on if* it changes a verdict.
    *Done (2026-12-25):* it changes 205 of 1726, see above. can-node has two more diodes now.
27. **A teacher that is not the examiner**: does the device know itself by somebody else's models as well? *Go on if* a verdict differs by an error of ours.
    *Done (2026-12-26):* it does not, and five errors are ours, see above. It calls 115 of 300 whole boards broken by the strange models, for an LED that nobody has measured at 40 uA.
28. **Real boards**: does gruenspan find mistakes in the boards of others that a reader does not? *Go on if* three of 16 are its own. After eight boards *stop* if none is.
    *Done (2026-12-26):* none of nine, so it stops here: [rules](reality/rules.md), [result](reality/result.md). The readers found seven.

## Risks

- **The library is the work, not the framework.** A wrong number is worse than none, because a check then vouches for it.
- **Simple models.** A simulation that passes says the circuit does what the models say, and nothing more. `needs()` says where they end, as far as somebody has written it down.
- **Ranges know nothing of each other.** Two nets that rise together look further apart than they ever are. Where that matters
  the block has to say so (`volts_between`). It makes false alarms, not false passes.
- **More to write** for a single board. It pays from the second one on.
