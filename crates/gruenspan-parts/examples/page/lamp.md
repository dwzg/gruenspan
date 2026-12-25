# The lamp

## What breaks unnoticed, and shows later

1. Q1.gate open or Q1.source to drain: on an ordinary day nobody notices. But when all cells are the wrong way round: C1 sees from a to b: -4.8 to 4.46 V, allowed 0 to 10 V; U1 sees from input to gnd: -4.8 to 4.46 V, allowed -0.3 to 6.5 V; U1 sees from enable to gnd: -4.8 to 4.46 V, allowed -0.3 to 6.5 V, and this is the worst of them.
2. Q1.gate to source or R1 open: on an ordinary day nobody notices. But when one empty cell among fresh ones: the controller's supply: 2.81 to 3.28 V, allowed 3 to 3.6 V, and this is the worst of them.
3. Q1.gate to drain: on an ordinary day nobody notices. But when one empty cell among fresh ones: the controller's supply: 2.81 to 3.28 V, allowed 3 to 3.6 V; and when all cells are the wrong way round: C1 sees from a to b: -3.9 to 3.76 V, allowed 0 to 10 V; U1 sees from input to gnd: -3.9 to 3.76 V, allowed -0.3 to 6.5 V; U1 sees from enable to gnd: -3.9 to 3.76 V, allowed -0.3 to 6.5 V.
4. R6 shorted: on an ordinary day nobody notices. But when a pin or a coin, one dome and the cells' plus: U2 sees from v33 to gnd: 0 to 4.43 V, allowed -0.3 to 3.6 V; and when a pin or a coin, one dome and the cells' minus: U1 turns into heat for good: 553 mW, allowed 0 to 350 mW.

## How far its supply may go

5. With a supply down to 3.45 V it does all that it should; with the most unlucky parts down to 3.52 V, and at 3.51 V this goes wrong: the controller's supply: 3 to 3.36 V, allowed 3 to 3.6 V.
6. With a supply up to 6.54 V it does all that it should; with the most unlucky parts up to 6.54 V, and at 6.56 V this goes wrong: U1 sees from input to gnd: 0 to 6.51 V, allowed -0.3 to 6.5 V; U1 sees from enable to gnd: 0 to 6.51 V, allowed -0.3 to 6.5 V.

## What happens to it

7. an ordinary day (4.5 V): it goes on as if nothing was.
8. the cells are fresh (4.8 V): it goes on as if nothing was.
9. the cells are lithium cells (5.49 V): it goes on as if nothing was.
10. a fifth is left in the cells (3.51 V): this goes wrong: the controller's supply: 2.75 to 3.28 V, allowed 3 to 3.6 V.
11. one empty cell among fresh ones (4.05 V): it goes on as if nothing was.
12. one cell is the wrong way round (1.6 V): it stands that, and works again by itself when it is over.
13. all cells are the wrong way round (-4.8 V): it stands that, and works again by itself when it is over.
14. it falls, and the cells jump off their contacts for (200 ms): it stands that, and works again by itself when it is over.
15. a wet finger (7.1 kohm) between one dome and the other dome, one dome and the cells' plus, one dome and the cells' minus, the other dome and the cells' plus, the other dome and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
16. a mouth (170 ohm) between one dome and the other dome, one dome and the cells' plus, one dome and the cells' minus, the other dome and the cells' plus, the other dome and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
17. salt water (60 ohm) between one dome and the other dome, one dome and the cells' plus, one dome and the cells' minus, the other dome and the cells' plus, the other dome and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
18. a pin or a coin (10 mohm) between one dome and the other dome, one dome and the cells' plus, one dome and the cells' minus, the other dome and the cells' plus or between the other dome and the cells' minus: it stands that, and works again by itself when it is over.
19. a pin or a coin (10 mohm) between the cells' plus and the cells' minus: this goes wrong: with everything at its lowest: Q1 takes at drain at any moment: -40.4 to 5.09 A, allowed -27 to 27 A.

## Who is close to what they stand

20. Q1: sees from source to drain: 10 % are left to its limit when it falls, and the cells jump off their contacts for 200 ms.
21. U2: sees from v33 to gnd: 5 % are left to its limit when it falls, and the cells jump off their contacts for 200 ms.
22. U1: sees from enable to gnd: 16 % are left to its limit when the cells are lithium cells 5.49 V.
23. U1: sees from input to gnd: 16 % are left to its limit when the cells are lithium cells 5.49 V.

## What it draws

24. On an ordinary day it takes 71 mA from its supply in the mean, and up to 345 mA.
25. While nobody does anything with it, it takes 69.8 mA.

## What is seen at once when something breaks

26. Q1.source open, Q1.drain open, U1.input open, U1.gnd open, U1.enable open, U1.out open, U1.nc to out, C3 shorted, C4 shorted or C5 shorted: at worst the controller's supply: 0 V, allowed 3 to 3.6 V; it feels the hands: 0 V, allowed 0.8 to 2.5 V.
27. C1 shorted, C2 shorted or U1.input to gnd: at worst the controller's supply: 0 V, allowed 3 to 3.6 V; it feels the hands: 0 V, allowed 0.8 to 2.5 V; Q1 takes at drain for good: 0 to 5.23 A, allowed -3.2 to 3.2 A; Q1 turns into heat for good: 4.8 W, allowed 0 to 900 mW.
28. U2.v33 open: the controller's supply: 0.571 to 2.8 mV, allowed 3 to 3.6 V; the pin at the domes, over the supply: -0.00217 to 1.33 V, allowed -3.9 to 0.3 V.
29. U2.gnd open: the controller's supply: 0 V, allowed 3 to 3.6 V.
30. U2.io3 open, R6 open, R7 open, C7 shorted, C8 shorted, D2 shorted, R8 shorted, R9 open or C9 shorted: at worst it feels the hands: 0 V, allowed 0.8 to 2.5 V.
31. U2.io3 to io2, D1 shorted or R8 open: at worst it feels the hands: 3.28 V, allowed 0.8 to 2.5 V; it feels that they are gone: 3.28 V, allowed -100 to 500 mV.

## What nobody ever notices

32. Whatever happens there, as far as anybody can tell it goes on as before with each of these: R1 shorted, C1 open, C2 open, C3 open, C4 open, C5 open, U2.en open, U2.io8 open, U2.io9 open, U2.io10 open, U2.io2 open, U2.v33 to en, R2 shorted, U2.io8 to io9, U2.io9 to gnd, U2.gnd to io10, C6 open, C6 shorted, R2 open, R3 open, R3 shorted, R4 open, R4 shorted, R5 open, R5 shorted, R7 shorted, C7 open, C8 open, D1 open, D2 open, R9 shorted, C9 open, R10 open, R10 shorted, LED1 open, LED1 shorted.

## What nobody can tell

33. Nobody can tell what these do: cells_plus.pad open, cells_minus.pad open, U1.nc open, touch_one.pad open, touch_two.pad open.

## What it does to where it is

34. If the cells get hot: with nothing broken it draws 87.5 mA, and that is allowed, as the limit is 3.37 A.
35. If the cells are empty, and it goes on: with nothing broken it draws 52.1 mA, and that is too much, as the limit is 100 uA.
36. C1 shorted, C2 shorted or U1.input to gnd: the cells get hot, 31.1 W at 8.32 A.
37. a pin or a coin, the cells' plus and the cells' minus: the cells get hot, 49 W at 10.4 A.

