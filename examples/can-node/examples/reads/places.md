# The car and the truck

Read board.md and scenes.md first: the board, what a part stands, and what "at the pin" means are the same. Here the node does the following all the time, whatever happens:

- between mcu.ic.v33 and mcu.ic.gnd there are 16.5 ohm (the controller at work, besides what its model takes), and 50 ohm between mcu.ic.v33 and mcu.ic.io7;
- mcu.ic.io10 is joined to mcu.ic.v33 by 50 ohm, and while it says a word to mcu.ic.gnd instead, from 1 to 2 ms after the beginning of a round of 4 ms;
- 60 ohm between plug.high and plug.low.

The battery's voltage is at plug.battery behind the resistance that is named, and at plug.ignition behind 10 ohm. Both come up within 0.1 ms. After 66 ms the node has settled, and then the thing happens. Between two points in time the voltage goes in a straight line.

**What is asked.** *Works on*: from then on to the end, all of these: the controller's supply 3.0 to 3.6 V; mcu.ic.io0 has at least 0.3590 V and at most 3.6 V; 0.8 to 2 mA through mcu.led; and in rounds before, in the middle and at the end: a word on the bus is 1.5 to 3 V and silence -0.05 to 0.05 V, and mcu.ic.io20 has 0 to 0.8 V in a word and 2.5 to 3.6 V in silence. *Recovers*: all of this again 66 ms after it is over, for one round. What goes on for good is over after 70 ms: for that it has to work again 66 ms later, without the thing. And every part has to outlive it, in both. What a part stands "for good" counts in the mean of the last 30 percent of the 70 ms of what goes on for good, and else in that of the last round, when all is over.

**The battery at rest** has 14 V in the car and 28 V in the truck, behind 0.1 ohm. "V" below is the voltage that the question names.

| What happens | In the car | In the truck | How | Asked |
|---|---|---|---|---|
| an ordinary day | 14 V | 28 V | nothing | works on |
| the battery is low | 6 V | 10 V | V for good | works on |
| the battery is full | 16 V | 32 V | V for good | works on |
| the alternator's regulator is broken | 18 V | 36 V | V for good | recovers |
| a fuse blows somewhere else | 4.5 V | 9 V | falls to V within 1 ms, until 100 ms | recovers |
| the engine starts, warm | 8 V | 10 V | falls to V within 5 ms, stays until 20 ms, rises until 70 ms to V + 1.5 V (car) or V + 10 V (truck) but no higher than at rest, stays until 370 ms, at rest at 470 ms | works on |
| the engine starts, ice-cold | 3 V | 6 V | the same, with V + 2 V (car) or V + 4 V (truck) | recovers |
| the battery comes off while it is charged | 35 V | 58 V | behind 0.5 ohm (car) or 1.5 ohm (truck): rises to V within 10 ms, stays for 400 ms (car) or 350 ms (truck), at rest 10 ms later | recovers |
| the battery is the wrong way round | -14 V | -28 V | V within 1 ms, until 100 ms, then 0 V, then at rest again | recovers |
| a loose contact, for | 200 ms | 200 ms | 0 V, behind the 0.1 ohm, for so long | recovers |
| the supply is cut off beside a motor | -150 V | -600 V | behind 10 ohm (car) or 50 ohm (truck): from 0 V to V within 1 us, then fades: a tenth is left after 2 ms (car) or 1 ms (truck) | recovers |
| somebody beside it is switched off | 112 V | 112 V | behind 2 ohm: V on top of what it has at rest, within 1 us, then fades: a tenth of V is left after 50 us | works on |
| a signal's line is chafed and touches the battery's | 16 V | 32 V | plug.high and plug.low both get V, each behind 0.1 ohm, for good | recovers |
| a signal's line is chafed and touches ground | 0 V | 0 V | the same with 0 V | recovers |
| somebody helps with a truck's battery | 24 V | | V for good | recovers |

**How far does it go?** For each the thing gets worse and worse, from what is nothing special to the end of a scale, with all values in the middle. How far does the node stand it, by the same demands?
