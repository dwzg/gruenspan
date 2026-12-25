# What will these boards do?

Each board runs on three AA cells and has one push button and red LEDs. The lists of parts are written as in parts.md. There may be mistakes in them, in some or in none. Take each board as it is written, and not as it was perhaps meant.

For each board, twelve numbers:

| | In words | Unit |
|---|---|---|
| 1 | The button is pushed for 0.2 s, long after the cells have been put in. How much current flows through all LEDs together, one second after the push began? | mA |
| 2 | After the same push: how long, from the push, until half of the current of question 1 is left? | s |
| 3 | The same: until a tenth of it is left? | s |
| 4 | The same: what does the board take from the cells 15 minutes after the push? | uA |
| 5 | The button is stuck: closed, and never opened again. How much current flows through all LEDs together 15 minutes later? | mA |
| 6 | The same: what does the board take from the cells 15 minutes later? | uA |
| 7 | A push of 0.2 s, and 120 s later a second one. How long, from the second push, until half of the current is left that flows one second after the second push? | s |
| 8 | As question 1, with fresh cells | mA |
| 9 | As question 1, with empty cells | mA |
| 10 | As question 2, with empty cells | s |
| 11 | The cells are put in, and nobody pushes the button. How much current flows through all LEDs together one second later? | mA |
| 12 | Fresh cells are put in the wrong way round, all three. What flows through the cells 25 minutes later, whichever way? | uA |

The cells: 3.9 V behind 0.6 ohm where nothing else is said, fresh ones 4.8 V behind 0.45 ohm, empty ones 2.4 V behind 3 ohm. Before the cells are put in every capacitor is empty.

A time that is longer than 15 minutes is 900. Less than 0.01 mA through the LEDs is no light: write 0, and where there is no light write `-` for how long. Less than 1 uA from the cells is nothing: write 0. Capacitors and MOSFETs that are off do not leak.

A number is right if it is at most a quarter beyond what the board does with the tolerances of its parts.
