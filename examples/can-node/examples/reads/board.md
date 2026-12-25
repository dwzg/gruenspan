# The board

A node on the CAN bus of a car. Each part as the simulation has it: its pins and the nets they are on, its model in the language of SPICE, and what it stands. In a model the pin's own name is its voltage's name. A value in braces has a tolerance: {in the middle | with all values low | with all values high}; with a mixture each value is at one of its two ends. Of a part without a model there is only the copper: a pad, a plug, or a jumper that is not soldered.

## input.reverse

pins: cathode on +12V, anode on VBAT_IN

    .model m0_1 D(is=1n n=1.8 rs=0.05 cjo=15p)
    Dp0_2 anode cathode m0_1

- sees from cathode to anode: allowed up to 1 kV
- takes at anode for good: allowed up to 1 A
- takes at anode in a surge, as if it were a half sine of 8.3 ms: allowed up to 30 A

## input.surge

pins: cathode on +12V, anode on GND

    .model m1_1 D(is=1n n=1.8 bv={35.05 | 33.3 | 36.8} ibv=1m rs=3.7419e-1 cjo=1n)
    Dp1_2 anode cathode m1_1

- takes at cathode at any moment: allowed -200 to 31 A
- turns into heat within 1 ms: allowed 0 to 1.5 kW
- turns into heat within 10 ms: allowed 0 to 480 W
- turns into heat within 100 ms: allowed 0 to 100 W
- turns into heat within 400 ms: allowed 0 to 39 W
- turns into heat for good: allowed 0 to 1 W

## input.bulk

pins: a on +12V, b on GND

    Cp2_1 a p2_foil {4.7e-5 | 3.76e-5 | 5.6400e-5}
    Rp2_2 p2_foil b {1.9758e0 | 1e-3 | 3.9507e0}

- sees from a to b: allowed 0 to 63 V

## input.surge2

pins: anode on GND, cathode on +12V

    .model m3_1 D(is=1n n=1.8 bv={35.05 | 33.3 | 36.8} ibv=1m rs=3.7419e-1 cjo=1n)
    Dp3_2 anode cathode m3_1

- takes at cathode at any moment: allowed -200 to 31 A
- turns into heat within 1 ms: allowed 0 to 1.5 kW
- turns into heat within 10 ms: allowed 0 to 480 W
- turns into heat within 100 ms: allowed 0 to 100 W
- turns into heat within 400 ms: allowed 0 to 39 W
- turns into heat for good: allowed 0 to 1 W

## input.bulk2

pins: a on +12V, b on GND

    Cp4_1 a p4_foil {4.7e-5 | 3.76e-5 | 5.6400e-5}
    Rp4_2 p4_foil b {1.9758e0 | 1e-3 | 3.9507e0}

- sees from a to b: allowed 0 to 63 V

## converter.ic

pins: cb on CB, gnd on GND, fb on FB, shutdown on SHDN, vin on +12V, sw on SW

    Bp5_1 0 p5_soft I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*5e-4*max(0, min(1, (1.05-v(p5_soft))/0.05)) - (1-(v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0))*10m*v(p5_soft)
    Cp5_2 p5_soft 0 1e-6
    Bp5_3 0 shutdown I = 1u*max(0, min(1, v(vin)-v(shutdown)))
    Bp5_4 0 p5_x I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(-1m, min(1m, {1m*(0.7645*min(1, | 1m*(0.747*min(1, | 1m*(0.782*min(1,} v(p5_soft))-v(fb)))) - (1-(v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0))*10m*v(p5_x)
    Cp5_5 p5_x 0 2.0833e-9
    .model m5_6 D(is=1n n=0.1)
    Dp5_7 p5_x p5_most m5_6
    Vp5_8 p5_most 0 1.0
    Dp5_9 0 p5_x m5_6
    Bp5_10 0 sw I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(0, min(min(1.2, (0.96*v(vin)-v(sw))/0.9), v(p5_x) + {16*(0.7645*min(1, | 16*(0.747*min(1, | 16*(0.782*min(1,} v(p5_soft))-v(fb))))
    Bp5_11 vin 0 I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(0, min(min(1.2, (0.96*v(vin)-v(sw))/0.9), v(p5_x) + {16*(0.7645*min(1, | 16*(0.747*min(1, | 16*(0.782*min(1,} v(p5_soft))-v(fb))))*max(v(sw),0)/max(v(vin),1)/0.85
    Rp5_12 cb 0 1e6

- sees from vin to gnd: allowed -0.3 to 65 V
- takes at sw for good: allowed -600 to 0 mA

## converter.cin

pins: a on +12V, b on GND

    Cp6_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -100 to 100 V

## converter.cin2

pins: a on +12V, b on GND

    Cp7_1 a b {2.2e-6 | 1.76e-6 | 2.64e-6}

- sees from a to b: allowed -100 to 100 V

## converter.cin3

pins: a on +12V, b on GND

    Cp8_1 a b {2.2e-6 | 1.76e-6 | 2.64e-6}

- sees from a to b: allowed -100 to 100 V

## converter.boot

pins: a on CB, b on SW

    Cp9_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## converter.enable

pins: a on +12V, b on SHDN

    Rp10_1 a b {1e5 | 9.9e4 | 1.01e5}

- turns into heat for good: allowed 0 to 125 mW

## converter.diode

pins: cathode on SW, anode on GND

    .model m11_1 D(is=1u n=1.05 rs=0.08 cjo=80p)
    Dp11_2 anode cathode m11_1

- sees from cathode to anode: allowed up to 100 V
- takes at anode for good: allowed up to 1 A
- takes at anode in a surge, as if it were a half sine of 8.3 ms: allowed up to 50 A

## converter.coil

pins: a on SW, b on +3V3

    Lp12_1 a p12_coil {2.2e-5 | 1.76e-5 | 2.64e-5}
    Rp12_2 p12_coil b {1.4850e-1 | 1.29e-1 | 1.68e-1}

- takes at a at any moment: allowed -1.6 to 1.6 A

## converter.cout

pins: a on +3V3, b on GND

    Cp13_1 a b {1e-5 | 8e-6 | 1.2e-5}

- sees from a to b: allowed -25 to 25 V

## converter.cout2

pins: a on +3V3, b on GND

    Cp14_1 a b {1e-5 | 8e-6 | 1.2e-5}

- sees from a to b: allowed -25 to 25 V

## converter.divider.high

pins: a on +3V3, b on FB

    Rp15_1 a b {3.3e5 | 3.267e5 | 3.333e5}

- turns into heat for good: allowed 0 to 125 mW

## converter.divider.low

pins: a on FB, b on GND

    Rp16_1 a b {1e5 | 9.9e4 | 1.01e5}

- turns into heat for good: allowed 0 to 125 mW

## mcu.ic

pins: v33 on +3V3, en on EN, io4 on LED, io5 on nothing, io6 on nothing, io7 on LED, io8 on IO8, io9 on BOOT, gnd on GND, io10 on TX, io20 on RX, io21 on nothing, io18 on DM, io19 on DP, io3 on LEVEL, io2 on IO2, io1 on TWIN, io0 on EAR

    Rp17_1 v33 gnd 4.7e1
    Rp17_2 en gnd 6.6e7
    Rp17_3 io0 gnd 6.6e7
    Rp17_4 io1 gnd 6.6e7
    Rp17_5 io2 gnd 6.6e7
    Rp17_6 io3 gnd 6.6e7
    Rp17_7 io4 gnd 6.6e7
    Rp17_8 io5 gnd 6.6e7
    Rp17_9 io6 gnd 6.6e7
    Rp17_10 io7 gnd 6.6e7
    Rp17_11 io8 gnd 6.6e7
    Rp17_12 io9 gnd 6.6e7
    Rp17_13 io10 gnd 6.6e7
    Rp17_14 io18 gnd 6.6e7
    Rp17_15 io19 gnd 6.6e7
    Rp17_16 io20 gnd 6.6e7
    Rp17_17 io21 gnd 6.6e7
    Rp17_18 v33 io9 4.5e4

- sees from v33 to gnd: allowed -0.3 to 3.6 V

## mcu.small

pins: a on +3V3, b on GND

    Cp18_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## mcu.bulk

pins: a on +3V3, b on GND

    Cp19_1 a b {1e-5 | 8e-6 | 1.2e-5}

- sees from a to b: allowed -25 to 25 V

## mcu.wait

pins: a on EN, b on GND

    Cp20_1 a b {1e-6 | 8e-7 | 1.2e-6}

- sees from a to b: allowed -50 to 50 V

## mcu.pull_en

pins: a on +3V3, b on EN

    Rp21_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## mcu.strap2

pins: a on +3V3, b on IO2

    Rp22_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## mcu.strap8

pins: a on +3V3, b on IO8

    Rp23_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## mcu.strap9

pins: a on +3V3, b on BOOT

    Rp24_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## mcu.led

pins: cathode on GND, anode on LED_K

    .model m25_1 D(is=1e-18 n=2 rs=2)
    Dp25_2 anode cathode m25_1

- sees from cathode to anode: allowed up to 5 V
- takes at anode for good: allowed up to 25 mA

## mcu.led_r

pins: a on LED, b on LED_K

    Rp26_1 a b {1e3 | 9.9e2 | 1.01e3}

- turns into heat for good: allowed 0 to 125 mW

## bus.ic

pins: slope on SLOPE, d on TX, gnd on GND, vcc on +3V3, r on RX, loopback on GND, canl on CAN_L, canh on CAN_H

    Rp27_1 vcc d 1e5
    Rp27_2 vcc gnd 5.5e2
    Rp27_3 canh canl {7e4 | 4e4 | 1e5}
    Cp27_4 canh canl 2e-11
    Cp27_5 canh gnd 4e-11
    Cp27_6 canl gnd 4e-11
    Bp27_7 canh vcc I = max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1))*(v(canh)-v(vcc))/19.5
    Bp27_8 canh gnd I = (1-max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, {(1.45-v(d)+v(gnd))/0.1)))*(v(canh)-v(gnd)-0.7*(v(vcc)-v(gnd)))/3.5e4 | (1.45-v(d)+v(gnd))/0.1)))*(v(canh)-v(gnd)-0.7*(v(vcc)-v(gnd)))/2e4 | (1.45-v(d)+v(gnd))/0.1)))*(v(canh)-v(gnd)-0.7*(v(vcc)-v(gnd)))/5e4}
    Bp27_9 canl gnd I = max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1))*(v(canl)-v(gnd))/19.5 + (1-max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, {(1.45-v(d)+v(gnd))/0.1)))*(v(canl)-v(gnd)-0.7*(v(vcc)-v(gnd)))/3.5e4 | (1.45-v(d)+v(gnd))/0.1)))*(v(canl)-v(gnd)-0.7*(v(vcc)-v(gnd)))/2e4 | (1.45-v(d)+v(gnd))/0.1)))*(v(canl)-v(gnd)-0.7*(v(vcc)-v(gnd)))/5e4}
    Bp27_10 r gnd I = max(0, min(1, ((v(vcc)-v(gnd))-1.5)/0.5))*(v(r)-v(gnd)-(v(vcc)-v(gnd))*max(0, min(1, (0.77-(v(canh)-v(canl)))/0.04)))/50

- sees from canh to gnd: allowed -36 to 36 V
- sees from canl to gnd: allowed -36 to 36 V

## bus.guard

pins: one on CAN_H, two on CAN_L, gnd on GND

    .model m28_1 D(is=1n n=1.8 bv=28 ibv=1m rs=1 cjo=60p)
    Dp28_2 p28_one one m28_1
    Dp28_3 p28_one gnd m28_1
    Dp28_4 p28_two two m28_1
    Dp28_5 p28_two gnd m28_1

- sees from one to gnd for good: allowed -24 to 24 V
- takes at one at any moment: allowed -8 to 8 A
- sees from two to gnd for good: allowed -24 to 24 V
- takes at two at any moment: allowed -8 to 8 A

## bus.small

pins: a on +3V3, b on GND

    Cp29_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## bus.slope

pins: a on SLOPE, b on GND

    Rp30_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## bus.end

pins: a on CAN_H, b on END

    Rp31_1 a b {1.2e2 | 1.188e2 | 1.212e2}

- turns into heat for good: allowed 0 to 125 mW

## bus.ends

pins: a on END, b on CAN_L



## bus.quiet

pins: a on +3V3, b on TX

    Rp33_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## bus.guard2

pins: one on CAN_H, two on CAN_L, gnd on GND

    .model m34_1 D(is=1n n=1.8 bv=28 ibv=1m rs=1 cjo=60p)
    Dp34_2 p34_one one m34_1
    Dp34_3 p34_one gnd m34_1
    Dp34_4 p34_two two m34_1
    Dp34_5 p34_two gnd m34_1

- sees from one to gnd for good: allowed -24 to 24 V
- takes at one at any moment: allowed -8 to 8 A
- sees from two to gnd for good: allowed -24 to 24 V
- takes at two at any moment: allowed -8 to 8 A

## level.divider.high

pins: a on +12V, b on LEVEL

    Rp35_1 a b {1e6 | 9.9e5 | 1.01e6}

- turns into heat for good: allowed 0 to 125 mW

## level.divider.low

pins: a on LEVEL, b on GND

    Rp36_1 a b {6.8e4 | 6.732e4 | 6.868e4}

- turns into heat for good: allowed 0 to 125 mW

## level.filter

pins: a on LEVEL, b on GND

    Cp37_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## plug

pins: battery on VBAT_IN, gnd on GND, ignition on IGNITION, high on CAN_H, low on CAN_L, shield on GND



## en

pins: pad on EN



## boot

pins: pad on BOOT



## dm

pins: pad on DM



## dp

pins: pad on DP



## t3v3

pins: pad on +3V3



## tgnd

pins: pad on GND



## ear.divider.high

pins: a on IGNITION, b on EAR

    Rp45_1 a b {1e6 | 9.9e5 | 1.01e6}

- turns into heat for good: allowed 0 to 125 mW

## ear.divider.low

pins: a on EAR, b on GND

    Rp46_1 a b {1e5 | 9.9e4 | 1.01e5}

- turns into heat for good: allowed 0 to 125 mW

## ear.filter

pins: a on EAR, b on GND

    Cp47_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## twin.divider.high

pins: a on IGNITION, b on TWIN

    Rp48_1 a b {1e6 | 9.9e5 | 1.01e6}

- turns into heat for good: allowed 0 to 125 mW

## twin.divider.low

pins: a on TWIN, b on GND

    Rp49_1 a b {1e5 | 9.9e4 | 1.01e5}

- turns into heat for good: allowed 0 to 125 mW

## twin.filter

pins: a on TWIN, b on GND

    Cp50_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V
