# Parts you may use, and how to write the circuit down

One line for each part: a name of your own, the kind, its value if it has one, and then the net of each pin in the order given here.
Nets have names of your own. The ground is called `gnd`. Lines that begin with `#` are remarks.

| Kind | Line | What it is |
|---|---|---|
| `cells` | `BAT cells plus minus` | the three AA cells in series. Exactly one |
| `button` | `S1 button a b` | the push button, closed while pressed. Exactly one |
| `led` | `D1 led anode cathode` | red LED, 25 mA at most, some 1.8 V at 2 mA and 1.9 V at 10 mA |
| `r` | `R1 r 100k a b` | resistor, 1 %, 0.125 W, 1 ohm to 10 M |
| `c` | `C1 c 1u a b` | ceramic capacitor, 20 %, 16 V, up to 22 uF |
| `cp` | `C2 cp 100u plus minus` | electrolytic capacitor, 20 %, 10 V, up to 1000 uF |
| `1n4148` | `D2 1n4148 anode cathode` | small silicon diode |
| `ss34` | `D3 ss34 anode cathode` | Schottky diode, 40 V, 3 A; 20 mA at 0.25 V, leaks some uA |
| `z5v6` | `D4 z5v6 anode cathode` | Zener diode, 5.6 V |
| `mmbta06` | `Q1 mmbta06 base emitter collector` | NPN transistor, gain about 100 |
| `2n7002` | `Q2 2n7002 gate source drain` | N-channel MOSFET, threshold 1.0 to 2.5 V, 115 mA |
| `ao3400a` | `Q3 ao3400a gate source drain` | N-channel MOSFET, threshold 0.65 to 1.45 V, 0.05 ohm with 2.5 V at the gate |
| `ao3401a` | `Q4 ao3401a gate source drain` | P-channel MOSFET, threshold -0.5 to -1.3 V, 0.09 ohm with -2.5 V at the gate |

The MOSFETs have their body diode, and stand 12 V (2N7002: 20 V) from gate to source. There are no other parts.

Values: `4k7`, `4.7k`, `10M`, `100n`, `2.2u`, `470`.
