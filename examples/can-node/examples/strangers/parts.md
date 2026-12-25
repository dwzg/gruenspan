# The parts

By the four who wrote a model of them; each saw only their own. `(1)` is the number of the pin in the datasheet.

## 1

- `lmr16006.lib` LMR16006XDDCR, step-down converter, the version with 0.7 MHz. plays `Lmr16006x LMR16006XDDCR`. pins: `cb` (1), `gnd` (2), `fb` (3), `shutdown` (4), `vin` (5), `sw` (6)
- `coil.lib` SWPA5040S220MT, coil. plays `Coil22u 22u`. pins: `a`, `b`

On the board the two stand as in the datasheet's typical application, with a boot capacitor, a Schottky diode from ground to `sw`, 22 uH, and a divider at `fb` for 3.3 V. All of these are there as parts of their own, and any of them may be broken. `sw` is to have the mean over the switching. What the converter takes at `vin` has to fit what it gives, with the efficiency that the datasheet shows. The simulation takes steps of up to 20 us and has no time to follow 0.7 MHz.

## 2

- `esp32.lib` ESP32-C3-WROOM-02-N4, controller with radio. plays `Esp32C3 ESP32-C3-WROOM-02-N4`. pins: `v33` (1), `en` (2), `io4` (3), `io5` (4), `io6` (5), `io7` (6), `io8` (7), `io9` (8), `gnd` (9, 19), `io10` (10), `io20` (11), `io21` (12), `io18` (13), `io19` (14), `io3` (15), `io2` (16), `io1` (17), `io0` (18)
- `sn65hvd233.lib` SN65HVD233DR, CAN transceiver. plays `Sn65hvd233 SN65HVD233`. pins: `d` (1), `gnd` (2), `vcc` (3), `r` (4), `loopback` (5), `canl` (6), `canh` (7), `slope` (8: RS)

What the controller's program does with its pins is played from outside: a pin that it drives gets 30 ohm to the supply or to ground, and one with a weak pull 45 k. So here all of its pins only listen. While `en` is high its program runs and its radio is on without sending; what it takes on top while it sends is played from outside as well. There is a datasheet of the module and one of the chip in it.

## 3

- `smcj30a.lib` SMCJ30A, stops surges. plays `Tvs SMCJ30A`. pins: `cathode`, `anode`
- `m7.lib` M7, rectifier. plays `M7 M7`. pins: `cathode`, `anode`
- `diode4148.lib` 1N4148W. plays `Diode4148 1N4148W`. pins: `cathode`, `anode`
- `pmeg10010.lib` PMEG10010ELR, Schottky diode. plays `SchottkyPmeg10010 PMEG10010ELR`. pins: `cathode`, `anode`
- `zener12.lib` BZT52C12S, Zener diode. plays `Zener12 BZT52C12S`. pins: `cathode`, `anode`
- `nup2105.lib` NUP2105LT1G, guards the two lines of a CAN bus. plays `Nup2105 NUP2105L`. pins: `one` (1), `two` (2), `gnd` (3)

## 4

- `fet2n7002.lib` 2N7002, N-channel MOSFET. plays `Nmos2n7002 2N7002`. pins: `gate` (1), `source` (2), `drain` (3)
- `mmbta06.lib` MMBTA06LT1G, NPN transistor. plays `Mmbta06 MMBTA06`. pins: `base` (1), `emitter` (2), `collector` (3)
- `relay.lib` IM06GR, relay with two poles that change over, 12 V. plays `RelayIm06 IM06GR`. pins: `coil_plus` (1), `nc1` (2), `com1` (3), `no1` (4), `no2` (5), `com2` (6), `nc2` (7), `coil_minus` (8)
- `led.lib` NCD0805R1, red LED. plays `RedLed red`. pins: `cathode`, `anode`
- `cap22u.lib` RVT63V22M6X5, electrolytic capacitor, 22 uF 63 V, 6.3 x 5.4 mm. plays `Capacitor 22u 63V`. pins: `a` (plus), `b`
- `cap47u.lib` RVT63V47M6X8, the same with 47 uF, 6.3 x 7.7 mm. plays `Capacitor 47u 63V`. pins: `a` (plus), `b`

The relay switches lines of a car, and its contacts are left open or closed for good as often as not.
