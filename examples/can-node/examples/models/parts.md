# The parts

Each as the simulation has it: its pins, its model in the language of SPICE, and what we say that it stands. In a model the pin's own name is its voltage's name. A value in braces has a tolerance: {in the middle | with all values low | with all values high}; in a mixture each value is at one of its two ends. What is not here the simulation does not know: a limit that is not listed is not checked.

## LMR16006XDDCR, step-down converter

pins: gnd, cb, fb, shutdown, vin, sw

    Bp0_1 0 p0_soft I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*5e-4*max(0, min(1, (1.05-v(p0_soft))/0.05)) - (1-(v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0))*10m*v(p0_soft)
    Cp0_2 p0_soft 0 1e-6
    Bp0_3 0 shutdown I = 1u*max(0, min(1, v(vin)-v(shutdown)))
    Bp0_4 0 p0_x I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(-1m, min(1m, 1m*({0.7645 | 0.747 | 0.782}*min(1, v(p0_soft))-v(fb)))) - (1-(v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0))*10m*v(p0_x)
    Cp0_5 p0_x 0 2.0833e-9
    .model m0_6 D(is=1n n=0.1)
    Dp0_7 p0_x p0_most m0_6
    Vp0_8 p0_most 0 1.0
    Dp0_9 0 p0_x m0_6
    Bp0_10 0 sw I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(0, min(min(1.2, (0.96*v(vin)-v(sw))/0.9), v(p0_x) + 16*({0.7645 | 0.747 | 0.782}*min(1, v(p0_soft))-v(fb))))
    Bp0_11 vin 0 I = (v(shutdown) > 1.2 ? max(0, min(1, (v(vin)-3.55)/0.45)) : 0)*max(0, min(min(1.2, (0.96*v(vin)-v(sw))/0.9), v(p0_x) + 16*({0.7645 | 0.747 | 0.782}*min(1, v(p0_soft))-v(fb))))*max(v(sw),0)/max(v(vin),1)/0.85
    Rp0_12 cb 0 1e6

- sees from vin to gnd: allowed -0.3 to 65 V
- takes at sw for good: allowed -600 to 0 mA

## SWPA5040S220MT, coil

pins: a, b

    Lp0_1 a p0_coil {2.2e-5 | 1.76e-5 | 2.64e-5}
    Rp0_2 p0_coil b {1.4850e-1 | 1.29e-1 | 1.68e-1}

- takes at a at any moment: allowed -1.6 to 1.6 A

## SMCJ30A, surge stopper

pins: cathode, anode

    .model m0_1 D(is=1n n=1.8 bv={35.05 | 33.3 | 36.8} ibv=1m rs=3.7419e-1 cjo=1n)
    Dp0_2 anode cathode m0_1

- takes at cathode at any moment: allowed -200 to 31 A
- turns into heat within 1 ms: allowed 0 to 1.5 kW
- turns into heat within 10 ms: allowed 0 to 480 W
- turns into heat within 100 ms: allowed 0 to 100 W
- turns into heat within 400 ms: allowed 0 to 39 W
- turns into heat for good: allowed 0 to 1 W

## ESP32-C3-WROOM-02-N4, controller

pins: gnd, v33, en, io0, io1, io2, io3, io4, io5, io6, io7, io8, io9, io10, io18, io19, io20, io21

    Rp0_1 v33 gnd 4.7e1
    Rp0_2 en gnd 6.6e7
    Rp0_3 io0 gnd 6.6e7
    Rp0_4 io1 gnd 6.6e7
    Rp0_5 io2 gnd 6.6e7
    Rp0_6 io3 gnd 6.6e7
    Rp0_7 io4 gnd 6.6e7
    Rp0_8 io5 gnd 6.6e7
    Rp0_9 io6 gnd 6.6e7
    Rp0_10 io7 gnd 6.6e7
    Rp0_11 io8 gnd 6.6e7
    Rp0_12 io9 gnd 6.6e7
    Rp0_13 io10 gnd 6.6e7
    Rp0_14 io18 gnd 6.6e7
    Rp0_15 io19 gnd 6.6e7
    Rp0_16 io20 gnd 6.6e7
    Rp0_17 io21 gnd 6.6e7
    Rp0_18 v33 io9 4.5e4

- sees from v33 to gnd: allowed -0.3 to 3.6 V

## M7, diode

pins: cathode, anode

    .model m0_1 D(is=1n n=1.8 rs=0.05 cjo=15p)
    Dp0_2 anode cathode m0_1

- sees from cathode to anode: allowed up to 1 kV
- takes at anode for good: allowed up to 1 A
- takes at anode in a surge, as if it were a half sine of 8.3 ms: allowed up to 30 A

## 1N4148W, diode

pins: cathode, anode

    .model m0_1 D(is=1n n=1.8 rs=0.05 cjo=2p)
    Dp0_2 anode cathode m0_1

- sees from cathode to anode: allowed up to 75 V
- takes at anode for good: allowed up to 150 mA
- takes at anode at any moment: allowed up to 1 A
- turns into heat for good: allowed 0 to 400 mW

## NCD0805R1, red LED

pins: cathode, anode

    .model m0_1 D(is=1e-18 n=2 rs=2)
    Dp0_2 anode cathode m0_1

- sees from cathode to anode: allowed up to 5 V
- takes at anode for good: allowed up to 25 mA

## 0805W8F1002T5E, resistor of 10 k

pins: a, b

    Rp0_1 a b {1e4 | 9.9e3 | 1.01e4}

- turns into heat for good: allowed 0 to 125 mW

## SN65HVD233DR, CAN transceiver

pins: gnd, d, vcc, r, loopback, canl, canh, slope

    Rp0_1 vcc d 1e5
    Rp0_2 vcc gnd 5.5e2
    Rp0_3 canh canl {7e4 | 4e4 | 1e5}
    Cp0_4 canh canl 2e-11
    Cp0_5 canh gnd 4e-11
    Cp0_6 canl gnd 4e-11
    Bp0_7 canh vcc I = max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1))*max(-0.25, min(0.001, (v(canh)-v(vcc))/19.5))
    Bp0_8 canh gnd I = (1-max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1)))*(v(canh)-v(gnd)-0.7*(v(vcc)-v(gnd)))/{3.5e4 | 2e4 | 5e4}
    Bp0_9 canl gnd I = max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1))*max(-0.001, min(0.25, (v(canl)-v(gnd))/19.5)) + (1-max(0, min(1, ((v(vcc)-v(gnd))-2.4)/0.2))*max(0, min(1, (1.45-v(d)+v(gnd))/0.1)))*(v(canl)-v(gnd)-0.7*(v(vcc)-v(gnd)))/{3.5e4 | 2e4 | 5e4}
    Bp0_10 r gnd I = max(0, min(1, ((v(vcc)-v(gnd))-1.5)/0.5))*(v(r)-v(gnd)-(v(vcc)-v(gnd))*max(0, min(1, (0.77-(v(canh)-v(canl)))/0.04)))/50

- sees from canh to gnd: allowed -36 to 36 V
- sees from canl to gnd: allowed -36 to 36 V

## NUP2105LT1G, surge stopper for two lines

pins: gnd, one, two

    .model m0_1 D(is=1n n=1.8 bv=28 ibv=1m rs=1 cjo=60p)
    Dp0_2 p0_one one m0_1
    Dp0_3 p0_one gnd m0_1
    Dp0_4 p0_two two m0_1
    Dp0_5 p0_two gnd m0_1

- sees from one to gnd for good: allowed -24 to 24 V
- takes at one at any moment: allowed -8 to 8 A
- sees from two to gnd for good: allowed -24 to 24 V
- takes at two at any moment: allowed -8 to 8 A

## 2N7002, MOSFET

pins: gate, source, drain

    .model m0_1 NMOS(level=1 vto={1.75 | 1 | 2.5} kp={1.5195e-1 | 4.5455e-1 | 1.1429e-1})
    Mp0_2 p0_channel gate source source m0_1
    Rp0_3 drain p0_channel {2.025e0 | 5.5e-1 | 3.5e0}
    Cp0_4 gate source 4.5e-11
    Cp0_5 gate drain 5e-12
    .model m0_6 D(is=1n n=1.5 rs=0.02 cjo=2e-11)
    Dp0_7 source drain m0_6

- sees from gate to source: allowed -20 to 20 V
- sees from drain to source: allowed -1 to 60 V
- takes at drain for good: allowed -115 to 115 mA
- turns into heat for good: allowed 0 to 225 mW

## IM06GR, relay

pins: coil_plus, coil_minus, nc1, com1, no1, nc2, com2, no2

    Rp0_1 coil_plus p0_warm {1.029e3 | 9.26e2 | 1.132e3}
    Lp0_2 p0_warm p0_end 5e-1
    Vp0_3 p0_end coil_minus 0
    Bp0_4 p0_pull 0 V = i(Vp0_3) > 0.0075 ? 1 : 0
    Rp0_5 p0_pull p0_armature 1e3
    Cp0_6 p0_armature 0 1e-6
    .model m0_7 SW(vt=0.6 vh=0.05 ron=0.05 roff=1e9)
    .model m0_8 SW(vt=-0.4 vh=0.05 ron=0.05 roff=1e9)
    Sp0_9 com1 no1 p0_armature 0 m0_7
    Sp0_10 com1 nc1 0 p0_armature m0_8
    Sp0_11 com2 no2 p0_armature 0 m0_7
    Sp0_12 com2 nc2 0 p0_armature m0_8


## MMBTA06LT1G, NPN transistor

pins: base, emitter, collector

    .model m0_1 NPN(is=1e-14 bf=100 rb=10 rc=0.5 cjc=6p cje=12p)
    Qp0_2 collector base emitter m0_1

- sees from collector to emitter: allowed -0.5 to 80 V
- takes at collector for good: allowed up to 500 mA
- turns into heat for good: allowed 0 to 225 mW

## PMEG10010ELRX, Schottky diode

pins: cathode, anode

    .model m0_1 D(is=1u n=1.05 rs=0.08 cjo=80p)
    Dp0_2 anode cathode m0_1

- sees from cathode to anode: allowed up to 100 V
- takes at anode for good: allowed up to 1 A
- takes at anode in a surge, as if it were a half sine of 8.3 ms: allowed up to 50 A

## BZT52C12S, zener

pins: cathode, anode

    .model m0_1 D(is=1n n=1.8 bv={12.05 | 11.4 | 12.7} ibv=5m rs={15 | 5 | 25} cjo=80p)
    Dp0_2 anode cathode m0_1

- turns into heat for good: allowed 0 to 200 mW

## CC0805KRX7R9BB104, ceramic capacitor

pins: a, b

    Cp0_1 a b {1e-7 | 8e-8 | 1.2e-7}

- sees from a to b: allowed -50 to 50 V

## RVT63V22M6X5, electrolytic capacitor

pins: a, b

    Cp0_1 a p0_foil {2.2e-5 | 1.76e-5 | 2.6400e-5}
    Rp0_2 p0_foil b {4.2205e0 | 1e-3 | 8.4400e0}

- sees from a to b: allowed 0 to 63 V
