# The torch

## What breaks unnoticed, and shows later

1. Q1.gate to drain or Q1.source to drain: on an ordinary day nobody notices. But when all cells are the wrong way round: D1 takes at anode at any moment: 0 to 4.86 A, allowed up to 1 A; D2 takes at anode at any moment: 0 to 4.86 A, allowed up to 1 A, and this is the worst of them.
2. R3 shorted: on an ordinary day nobody notices. But when a pin or a coin, one contact and the cells' minus: Q1 takes at drain for good: 0 to 5.16 A, allowed -3.2 to 3.2 A; Q1 turns into heat for good: 4.73 W, allowed 0 to 900 mW.

## How far its supply may go

3. With a supply down to 2.13 V it does all that it should; with the most unlucky parts down to 2.33 V, and at 2.32 V this goes wrong: it shines: 0.86 to 7.76 mA, allowed 1 to 20 mA.
4. With a supply up to 8.6 V it does all that it should; with the most unlucky parts up to 8.53 V, and at 8.54 V this goes wrong: it shines: 7.91 to 20 mA, allowed 1 to 20 mA.

## What happens to it

5. an ordinary day (4.5 V): it goes on as if nothing was.
6. the cells are fresh (4.8 V): it goes on as if nothing was.
7. the cells are lithium cells (5.49 V): it goes on as if nothing was.
8. a fifth is left in the cells (3.51 V): it goes on as if nothing was.
9. one empty cell among fresh ones (4.05 V): it goes on as if nothing was.
10. one cell is the wrong way round (1.6 V): it stands that, and works again by itself when it is over.
11. all cells are the wrong way round (-4.8 V): it stands that, and works again by itself when it is over.
12. it falls, and the cells jump off their contacts for (200 ms): it stands that, and works again by itself when it is over.
13. a wet finger (7.1 kohm) between one contact and the other contact, one contact and the cells' plus, one contact and the cells' minus, the other contact and the cells' plus, the other contact and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
14. a mouth (170 ohm) between one contact and the other contact, one contact and the cells' plus, one contact and the cells' minus, the other contact and the cells' plus, the other contact and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
15. salt water (60 ohm) between one contact and the other contact, one contact and the cells' plus, one contact and the cells' minus, the other contact and the cells' plus, the other contact and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.
16. a pin or a coin (10 mohm) between one contact and the other contact, one contact and the cells' plus, one contact and the cells' minus, the other contact and the cells' plus, the other contact and the cells' minus or between the cells' plus and the cells' minus: it stands that, and works again by itself when it is over.

## What it draws

17. On an ordinary day it takes 3.9 mA from its supply in the mean, and up to 7.84 mA.
18. While nobody does anything with it, it takes 1.48 nA.

## What is seen at once when something breaks

19. Q1.source open, Q1.drain open, R2 open, LED1 open, LED1 shorted, Q2.gate open, Q2.source open, Q2.drain open, Q2.gate to source, D2 shorted, R5 shorted, R3 open, R4 open, C1 shorted or C2 shorted: at worst it shines: 0 A, allowed 1 to 20 mA.
20. R2 shorted: it shines: 851 mA, allowed 1 to 20 mA.
21. Q2.gate to drain, Q2.source to drain, D1 shorted or R5 open: at worst it goes out: 7.83 mA, allowed -1 to 100 uA.

## What nobody ever notices

22. Whatever happens there, as far as anybody can tell it goes on as before with each of these: Q1.gate open, Q1.gate to source, R1 open, R1 shorted, R4 shorted, C1 open, C2 open, D1 open, D2 open.

## What nobody can tell

23. Nobody can tell what these do: cells_plus.pad open, cells_minus.pad open, touch_one.pad open, touch_two.pad open.

## What it does to where it is

24. If the cells get hot: with nothing broken it draws 8.73 mA, and that is allowed, as the limit is 3.37 A.
25. If the cells are empty, and it goes on: with nothing broken it draws 1.75 mA, and that is too much, as the limit is 100 uA.
26. a pin or a coin, the cells' plus and the cells' minus: the cells get hot, 49 W at 10.4 A.

