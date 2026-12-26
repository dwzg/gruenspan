<!-- What a judge got who knew nothing of us, and below it what they answered. -->
# Two descriptions of the same parts

Two people have each described some electronic parts for a simulator, from the makers' datasheets. In the points below the two do not agree. You do not know who they are, and who is A and who is B is thrown anew
for each point. Say for each point who is wrong **by the datasheet**, and give the page.

Somebody's description is *wrong* at a point if
- a number or behaviour lies beyond the least or the most that the datasheet gives, or
- it is more than a third off, where only a typical value is given, or
- it has nothing, where the datasheet has a number that matters in the case that is told.

If the datasheet does not say it, the point is *open*, however likely one of them is in practice. Both can be wrong. A limit that the datasheet gives for one thing (a time, a temperature, a waveform) and that somebody
applies to something else is wrong too, if the datasheet has a number that fits the case better.

The datasheets are in `sheets/`, as PDF and as text. Figures are only in the PDF. Use no other source.

Write `verdicts.md` in this folder: for each point one of `A wrong`, `B wrong`, `both wrong`, `open`, then the pages and one to three sentences of reasons.

## The points

1. **SMCJ30A, suppressor diode, cathode to anode.** A: there is a limit of 30 V for good. B: no limit in volts; there are the current and the watts by duration (4 kW for 0.1 ms, 1.5 kW for 1 ms, 480 W for 10 ms, 100 W for
   0.1 s), 1 W for good, and a breakdown between 33.3 and 36.8 V at 1 mA. The case: it lies for good at a truck's battery that is being charged, 31.2 V.
2. **LMR16006, switching converter, its diode outside is broken off.** A: goes on working as if nothing were wrong. B: without the diode its pin SW goes to -2.3 to -3 V as soon as its switch opens, and that destroys it. The case: exactly that.
3. **LMR16006, its coil is a short** (SW joined to the output with its 22 uF). A: it does not get to its output voltage, stays between 2.4 and 3.3 V, and turns up to 2 W into heat. B: it holds the output voltage as if nothing were wrong.
4. **LMR16006, its pin GND is cut off.** A: it goes on working as if nothing were wrong. B: it stops working.
5. **LMR16006, an ordinary start**, everything healthy, the battery comes back after 0.2 s without it, and there is still or no longer something in the output capacitor. A: it may take what is connected at SW for a short, and then
   gives only 2.4 to 3.3 V for good and gets hot. B: it starts softly and comes to its output voltage.
6. **IM06GR, relay.** A: no limit of any kind for what its contacts carry. B: 2 A for good through each. The case: 3.05 A flow through a contact for good.
7. **ESP32-C3-WROOM-02-N4, a pin that is an input and that nothing else holds.** A: it leaks 50 nA at most, always towards ground, so it comes to rest at a low. B: it leaks up to 50 nA, towards ground or from the supply, so it can come to rest at a high.
8. **ESP32-C3-WROOM-02-N4, IO9 while it starts, with nothing connected.** A: nothing holds it. B: it has a pull-up of 45 k of its own.
9. **ESP32-C3-WROOM-02-N4, a pin that is driven beyond its supply or below ground through some 60 k or more.** A: the pin takes nothing, so it goes as far as it is driven (4.26 V, or -0.32 V), and that is beyond its limit of -0.3 to 3.6 V. B: inside
   are diodes to the supply and to ground which hold it, and the limit is -0.3 V to supply + 0.3 V in the mean over some ms, and 200 mA at any moment.
10. **NUP2105L, protection for a bus, a line that touches a battery of 12 to 16 V.** A: no more than 8 A at any moment. B: 50 A at any moment, and 245 W for 20 us. The case: as the line touches, 8.4 A flow for 20 ps into its own capacitance.
11. **2N7002, MOSFET, at the highest threshold there is.** A: with exactly 2.5 V from gate to source nothing flows yet, 250 uA only with 2.57 V. B: with 2.5 V 250 uA flow, and with 2.4 V still some 35 uA. The case: 2.4 V at the gate, and 25 uA have to flow.

---

(Who was who, which the judge was not told: ours are B, A, B, A, B, A, A, B, A, B and A, from the first point to the last.)

# What the judge said

Page numbers are PDF pages (same as the printed ones on the pages cited). "Module" is ESP32-C3-WROOM-02-N4.pdf, "chip" is ESP32-C3-chip.pdf.

1. **B wrong.** SMCJ30A p. 2 (table), p. 3 (definitions, Fig. 2), p. 4 (Fig. 6). The sheet gives a stand-off voltage VR of 30.0 V and defines it as "Maximum voltage that can be applied to the TVS without operation". B says there is no limit in volts, so B lacks the one number that matters at 31.2 V for good; A has it. B's other numbers do not contradict the sheet (33.3 to 36.8 V at 1 mA; about 4 kW, 1.5 kW and 0.55 kW read from Fig. 2). Caveat: VR is not in the maximum ratings, so the sheet does not say that 31.2 V destroys the part.

2. **A wrong.** LMR16006 p. 10 (8.4.1), p. 9 (8.3.2), p. 4 (7.1). In the second half of each cycle the diode has to carry the inductor current, which "cannot instantaneously change direction", and the boot capacitor is refreshed while the diode conducts. SW may go no lower than -0.3 V, or -2 V for less than 30 ns. "As if nothing were wrong" leaves all of this out. B's figure of -2.3 to -3 V is not in the sheet but is not contradicted either; beyond the limit the sheet says "may cause permanent damage", not that it surely destroys.

3. **open.** LMR16006 p. 5 (current limit 1200/1700 mA), p. 9 (8.3.5), p. 12 (9.2.2.2, inductor choice). The sheet says how to size the coil and that the switch is limited cycle by cycle, but not what happens with a shorted coil. Neither A's 2.4 to 3.3 V and 2 W nor B's undisturbed output voltage can be found there.

4. **open.** LMR16006 p. 3 (pin table: "Ground connection"), p. 4 (VIN 4 to 60 V), p. 8 (block diagram). The sheet does not say what the part does with GND cut off. That all voltages are given against GND makes A unlikely, but no number or sentence decides it.

5. **A wrong.** LMR16006 p. 8 (8.1, internal soft-start), p. 9 (8.3.4), p. 5 (VFB 0.747 to 0.782 V), p. 16 (Figs. 14 and 17). The part starts softly to 5 V. The UVLO "ensures that the regulator is not latched into an unknown state during low input voltage conditions", and it powers up once the input is back. Fig. 17 shows it climbing to 5 V from a partly charged output after a short. Staying at 2.4 to 3.3 V for good in a healthy circuit contradicts this.

6. **A wrong.** IM06GR p. 1 (Contact Data), p. 5 (IM06GR is the standard version, 12 V). Rated current and limiting continuous current are 2 A for the standard version. 3.05 A for good is beyond that, and A has no limit at all.

7. **A wrong.** Module p. 21 (Table 6-3); also chip p. 56 (Table 5-4). There are two maxima, 50 nA of high-level input current and 50 nA of low-level input current, both without a sign or a direction. Nothing supports "always towards ground", and a current at a low level points to the supply side. B's "can" stays within what is given.

8. **A wrong.** Module p. 12 (Table 4-1: GPIO9 "Weak pull-up", bit value 1), p. 21 (RPU 45 kOhm typ.); also chip p. 16 (GPIO9: IE, WPU at and after reset). The pull-up is there by default when nothing is connected.

9. **open.** Module p. 21 (Tables 6-1 and 6-3); chip p. 55, 56, 59. Neither sheet says whether a pin has diodes to the supply and to ground, or what a pin takes when it is driven beyond them, and that is the core of the disagreement. On the limits, neither is clean: A's -0.3 to 3.6 V is the rating of the supply pin (for a pin the sheet has -0.3 V to VDD + 0.3 V as input levels, which is the same 3.6 V at 3.3 V). B's limit has the right form, but the mean over some ms is not in the sheet, and 200 mA appears only as the trigger current of the latch-up test (chip p. 59), not as a rating.

10. **A wrong.** NUP2105L p. 1 (maximum ratings, features), p. 2 (TLP), p. 6 (Table 2). The 8.0 A hold for the 8/20 us waveform only. For much shorter pulses the sheet has numbers that fit better: 50 A for ISO 7637 pulses 3a/b (5 ns rise, 100 ns long), and TLP values up to 20 A. 8.4 A for 20 ps lie within those. B's 50 A is that number, and 245 W for 20 us is below the 350 W (8/20 us) that the sheet allows.

11. **A wrong.** 2N7002 p. 2 (Vth(GS) max. 2.5 V at VDS = VGS, ID = 250 uA). At the highest threshold 250 uA flow at 2.5 V. A needs 2.57 V for that, beyond the maximum, and has no current at 2.5 V. B meets the maximum exactly. B's 35 uA at 2.4 V are neither given nor contradicted: the sheet has no curve below the threshold.
