All figures below are calculated by hand; nothing has been simulated or built. I read the RT9080, AO3401A, ESP32-C3 and ESP32-C3-WROOM-02 datasheets. The AO3400A figures come from a search excerpt of its datasheet. The 1N4148W, SMCJ, BZT52C5V6, 2N7002 and electrolytic-leakage figures are from memory.

**Must be solved before Toy 1 is sold:** its battery path has no fuse, because no fuse or PTC is in the allowed kinds. A shorted C1, C2, Q1 or U1, or a short on the board ahead of U1, would short three AA cells (several amps, hot). Put a resettable PTC (about 0.75 A hold, low ohms) or a fuse in the lead from BATT_PLUS. Toy 2 does not have this problem with any single failed part.

In both toys **BATT_MINUS is the circuit's ground (0 V)**. There is no separate GND net.

---

# TOY 1: HANDSHAKE LAMP

## 1. Parts table

| Name | Kind | Value | Pins → nets |
|---|---|---|---|
| BT1 | 3×AA holder | 4.5 V nominal | plus → BATT_PLUS; minus → BATT_MINUS |
| Q1 | P-MOSFET | AO3401A | drain → BATT_PLUS; source → VBAT; gate → Q1_GATE |
| R1 | resistor 0805 1 % | 100 k | 1 → Q1_GATE; 2 → BATT_MINUS |
| C1 | aluminium electrolytic | 100 uF 10 V | plus → VBAT; minus → BATT_MINUS |
| C2 | ceramic X7R | 1 uF 16 V | 1 → VBAT; 2 → BATT_MINUS |
| U1 | regulator, SOT-23-5 | RT9080-33 (without SNS pin) | 1 VIN → VBAT; 2 GND → BATT_MINUS; 3 EN → VBAT; 4 NC → BATT_MINUS; 5 VOUT → V3V3 |
| C3 | ceramic X5R | 22 uF 10 V | 1 → V3V3; 2 → BATT_MINUS |
| C4 | ceramic X7R/X5R | 10 uF 10 V | 1 → V3V3; 2 → BATT_MINUS |
| C5 | ceramic X7R | 100 nF 50 V | 1 → V3V3; 2 → BATT_MINUS |
| R2 | resistor 0805 1 % | 10 k | 1 → V3V3; 2 → ESP_EN |
| C6 | ceramic X7R | 1 uF 16 V | 1 → ESP_EN; 2 → BATT_MINUS |
| R3 | resistor 0805 1 % | 10 k | 1 → V3V3; 2 → IO2_PULLUP |
| R4 | resistor 0805 1 % | 10 k | 1 → V3V3; 2 → IO8_PULLUP |
| R5 | resistor 0805 1 % | 10 k | 1 → V3V3; 2 → IO9_PULLUP |
| R6 | resistor 0805 1 % | 220 k | 1 → V3V3; 2 → DOME_A |
| C7 | ceramic X7R 0805 | 100 nF 50 V | 1 → DOME_A; 2 → BATT_MINUS |
| DOME1 | metal dome (touch contact) | – | → DOME_A |
| DOME2 | metal dome (touch contact) | – | → DOME_B |
| C8 | ceramic X7R 0805 | 100 nF 50 V | 1 → DOME_B; 2 → BATT_MINUS |
| R7 | resistor 0805 1 % | 220 k | 1 → DOME_B; 2 → SENSE |
| R8 | resistor 0805 1 % | 1 M | 1 → SENSE; 2 → BATT_MINUS |
| D1 | diode | 1N4148W | anode → SENSE; cathode → V3V3 |
| D2 | diode | 1N4148W | anode → BATT_MINUS; cathode → SENSE |
| R9 | resistor 0805 1 % | 10 k | 1 → SENSE; 2 → ADC_IN |
| C9 | ceramic X7R | 10 nF 50 V | 1 → ADC_IN; 2 → BATT_MINUS |
| R10 | resistor 0805 1 % | 220 ohm | 1 → LED_DRIVE; 2 → LED_ANODE |
| LED1 | red LED | Vf about 1.95 V | anode → LED_ANODE; cathode → BATT_MINUS |
| U2 | module | ESP32-C3-WROOM-02 | see below |

U2 pins:

| Pin | Net |
|---|---|
| 1 3V3 | V3V3 |
| 2 EN | ESP_EN |
| 3 IO4, 4 IO5, 5 IO6, 6 IO7 | each open |
| 7 IO8 | IO8_PULLUP |
| 8 IO9 | IO9_PULLUP |
| 9 GND, 19 GND (pad) | BATT_MINUS |
| 10 IO10 | LED_DRIVE |
| 11 RXD | UART_RX (test pad only) |
| 12 TXD | UART_TX (test pad only) |
| 13 IO18, 14 IO19 | each open |
| 15 IO3 | ADC_IN |
| 16 IO2 | IO2_PULLUP |
| 17 IO1, 18 IO0 | each open |

For the simulator, put the "child" as a resistor between DOME_A and DOME_B.

## 2. IO pins and ADC voltage

- **IO3 (ADC1_CH3):** analog input, 12 dB attenuation (0 to 2.5 V), no internal pull-up or pull-down.
- **IO10:** LED output, high = on, about 6 mA ((3.3 − 1.95) / 220).
- **IO2, IO8, IO9:** only their pull-ups. IO9 also goes to a test pad inside, for programming.

V(ADC) = V3V3 × 1 M / (1.44 M + R_skin)

| Between the domes | ADC at V3V3 = 3.3 V | ADC at V3V3 = 3.0 V (battery nearly empty) |
|---|---|---|
| short (coin, spoon) | 2.29 V (worst tolerances 2.35 V) | 2.08 V |
| 10 k | **2.28 V** | 2.07 V |
| 100 k | **2.14 V** | 1.95 V |
| 1 M | **1.35 V** | 1.23 V |
| nothing | **0 V** (below about 0.08 V with diode and pin leakage) | 0 V |

**Firmware**
- LED on above 0.8 V (about 2.7 M), off below 0.5 V.
- Average over 20 ms (one mains period).
- Reaction time is about 60 ms at 1 M; release takes about 0.2 s.
- If the contact is held for more than about 60 s (toy lying on metal, wet), LED off until it is released.
- Sleep between samples and wake by timer. The touch cannot wake the chip through the pin: 2.29 V is below the guaranteed logic high of 0.75 × 3.3 = 2.48 V.

**Current through the child:** at most 3.3 V / 1.44 M = 2.3 uA, and 2.7 uA if R6 or R7 fails short.

## 4. Battery range: 3.4 V to 5.5 V at the holder, under load

- **Top, 5.5 V:** the RT9080's operating limit (absolute maximum 6.5 V). Three fresh alkalines give about 4.9 V, three fresh lithium AA about 5.4 V.
- **Bottom, 3.4 V:** the module needs 3.0 V. At 0.35 A the regulator drops up to about 0.31 V (0.53 V max at 0.6 A, scaled) and Q1 about 0.03 V. That makes 3.34 V *during a radio peak*.
- With tired cells (0.5 to 1 ohm in total) this means about 3.6 V at rest, or 1.2 V per cell. NiMH works, but does not use the last part of the charge.
- Below that, the brown-out detector must be on, and the firmware must go to deep sleep after a brown-out instead of restarting for ever.

## 5. Why each part is there

- **Q1:** blocks when the batteries are in backwards; loses only about 20 to 30 mV at 0.35 A.
- **R1:** pulls Q1's gate to ground and limits the current if the gate fails.
- **C1:** bridges short contact bounce and damps the plug-in overshoot that C2 alone would give.
- **C2:** the regulator's input capacitor.
- **U1:** makes 3.3 V. Its 2 uA own consumption suits a toy without a switch.
- **C3:** reserve on 3.3 V for the fast edge of the radio peak; the regulator's output capacitor.
- **C4, C5:** the module's required supply capacitors; place them at pin 1.
- **R2, C6:** clean delayed start of the module.
- **R3, R4, R5:** defined boot mode.
- **R6:** feeds dome A and limits the current; no accessible metal sits directly on a supply.
- **C7, C8:** take electrostatic discharge at the domes (15 kV from 150 pF becomes about 22 V); C8 also filters mains hum.
- **R7:** limits current from dome B into the electronics.
- **R8:** pulls the input to 0 V when nobody touches; lower half of the divider.
- **D1, D2:** clamp what is left of a discharge to the 3.3 V rail and ground.
- **R9:** protects the ADC pin beyond the clamp.
- **C9:** charge reservoir for the ADC, small noise filter.
- **R10:** sets the LED current; still under the pin's limit if the LED shorts (15 mA).
- **LED1:** the lamp.
- **U2:** measures, decides, radio.

## 6. Thought about and left out

- **Fuse/PTC:** not in the allowed kinds, but needed (see top). A series resistor cannot replace it, because the radio peak needs the voltage.
- **SMCJ TVS on the battery:** the 5 V type leaks up to about 1 mA at 5 V, which would empty the cells in months. Its clamping voltage (about 9 V) is also above what U1 survives.
- **5.6 V zener at the sense input or battery:** up to about 1 uA leakage falsifies a megohm measurement; it clamps too high for a 3.6 V pin; across the battery it would conduct with lithium cells.
- **SS34 against reverse polarity:** costs 0.3 to 0.4 V of the battery range.
- **AP2112K:** works to 6 V, but draws 55 uA all the time.
- **LED transistor:** 6 mA is fine for the pin.
- **Dome directly on ground or 3.3 V:** simpler, but gives discharges and faults a direct path.
- **Battery voltage measurement and an on/off switch:** a divider would draw current permanently, and no switch is in the list. With light sleep and short sampling I estimate 0.2 to 0.4 mA on average, so very roughly a year on alkalines. This depends on firmware and has to be measured.

---

# TOY 2: TOUCH TORCH

## 1. Parts table

| Name | Kind | Value | Pins → nets |
|---|---|---|---|
| BT1 | 3×AA holder | 4.5 V nominal | plus → BATT_PLUS; minus → BATT_MINUS |
| Q1 | P-MOSFET | AO3401A | drain → BATT_PLUS; source → VBAT; gate → Q1_GATE |
| R1 | resistor 0805 1 % | 100 k | 1 → Q1_GATE; 2 → BATT_MINUS |
| R2 | resistor 0805 1 % | 330 ohm | 1 → VBAT; 2 → LED_ANODE |
| LED1 | red LED | Vf about 1.95 V | anode → LED_ANODE; cathode → LED_CATHODE |
| Q2 | N-MOSFET | AO3400A | drain → LED_CATHODE; source → BATT_MINUS; gate → TOUCH_GATE |
| R3 | resistor 0805 1 % | 100 k | 1 → VBAT; 2 → CONTACT_A |
| C1 | ceramic X7R 0805 | 100 nF 50 V | 1 → CONTACT_A; 2 → BATT_MINUS |
| TP1 | metal contact outside | – | → CONTACT_A |
| TP2 | metal contact outside | – | → CONTACT_B |
| C2 | ceramic X7R 0805 | 100 nF 50 V | 1 → CONTACT_B; 2 → BATT_MINUS |
| R4 | resistor 0805 1 % | 100 k | 1 → CONTACT_B; 2 → TOUCH_GATE |
| R5 | resistor 0805 1 % | 2.2 M | 1 → TOUCH_GATE; 2 → BATT_MINUS |
| D1 | diode | 1N4148W | anode → TOUCH_GATE; cathode → VBAT |
| D2 | diode | 1N4148W | anode → BATT_MINUS; cathode → TOUCH_GATE |

For the simulator, put the finger as a resistor between CONTACT_A and CONTACT_B.

## 3. LED current

V(TOUCH_GATE) = V_bat × 2.2 M / (2.4 M + R_finger). Q2 is fully on in all touched cases, so R2 sets the current and the skin hardly matters.

| Between the contacts | Gate at 4.5 V | LED at 4.5 V | Gate at 2.7 V | LED at 2.7 V |
|---|---|---|---|---|
| 10 k | 4.11 V | **7.7 mA** | 2.46 V | 2.5 mA |
| 100 k | 3.96 V | **7.7 mA** | 2.38 V | 2.5 mA |
| 1 M | 2.91 V | **7.7 mA** | 1.75 V | 2.5 mA |
| nothing | 0 V | **0** | 0 V | 0 |

- At 5.4 V (fresh lithium) the LED gets about 10.4 mA.
- **Battery current with nothing between the contacts:** only leakage, typically well below 0.1 uA at room temperature. The guaranteed limit is about 1 uA at 25 °C (Q2's limit, specified at 30 V) and about 5 uA at 55 °C. That is below the cells' own self-discharge.
- **Through the finger:** at most about 2.3 uA (5.5 V / 2.4 M).
- The light comes on within about 0.05 to 0.1 s and goes off about 0.3 s after release.

## 4. Battery range: 2.7 V to 5.5 V

- **Bottom, 2.7 V (0.9 V per cell, alkaline empty):** the gate still gets 1.75 V through 1 M, or 1.65 V with worst-case leakage. That is above Q2's highest threshold of 1.45 V, and the LED still has about 0.8 V across its resistor. Below this it just gets dimmer.
- **Top, 5.5 V:** covers three fresh lithium cells (5.4 V). R2 then dissipates about 36 mW, and 92 mW if the LED shorts, both under 125 mW. The MOSFETs themselves would stand 12 V at the gate.

## 5. Why each part is there

- **Q1:** blocks reversed batteries. Without it the LED would get up to about 5 V backwards, which is its usual limit.
- **R1:** holds Q1's gate at ground; limits the current if Q1's gate fails.
- **R2:** sets the LED current and limits it if LED1 or Q2 shorts (max 17 mA).
- **LED1:** the light.
- **Q2:** switches the LED; chosen because it is fully specified at a 2.5 V gate and its threshold is at most 1.45 V.
- **R3:** feeds contact A and limits its current to 55 uA even into a dead short.
- **R4:** protects the gate; second barrier if R3 fails.
- **C1, C2:** take electrostatic discharge from the fingers; C2 also removes hum, so the LED does not flicker.
- **R5:** pulls the gate to 0 V when nobody touches. 2.2 M is low enough that diode leakage at room temperature (about 55 mV) cannot turn Q2 on, and high enough for 1 M skin.
- **D1, D2:** keep the gate within the supply after a discharge.

**Single faults:** no single shorted or open part in Toy 2 shorts the battery. Every path from it begins with Q1 and then runs through 330 ohm or 100 k.

## 6. Thought about and left out

- **Capacitor across the battery:** nothing needs it, and a cracked ceramic would be an unfused short across the cells.
- **Bipolar transistor (MMBTA06):** 1 M gives it only 1 to 4 uA of base current, so brightness would depend on skin and gain. A second stage would add leakage.
- **2N7002:** its threshold can be 2.5 V, so it would fail with old batteries or dry skin.
- **Zener at the gate, TVS at the battery:** leakage, as in Toy 1.
- **Series diode against reverse polarity:** takes 0.6 V from the LED.
- **Fuse:** not needed for part failures. A board short directly between the battery contacts remains, so keep those tracks well apart, or add a PTC here too.
- **Automatic switch-off:** if metal or a wet cloth bridges the contacts, the LED stays on and empties the cells in roughly two weeks. Harmless, but it can only be prevented by recessing the contacts.
- **Higher sensitivity:** as built it triggers somewhere around 7 M (up to about 16 M with an extreme Q2 and fresh lithium cells). More would make damp plastic light it.

---

# BOTH TOYS: WHAT THE CIRCUIT CANNOT DO

- **One cell of three reversed:** leaves about 1.5 V; neither toy works, and nearly no current flows.
- **Mechanics:** battery compartment that opens only with a tool, no small parts, domes and contacts in stainless steel (nickel release), LED behind a closed window, at least several mm of clean plastic between the contacts.
- **Approval:** electric toy safety (EN 62115 / ASTM F963), EMC and ESD tests, and radio approval for Toy 1. The ESD protection is a calculation; it needs a test on the real toy.

Sources:
- [RT9080](https://www.richtek.com/assets/product_file/RT9080/DS9080-09.pdf)
- [ESP32-C3-WROOM-02](https://documentation.espressif.com/esp32-c3-wroom-02_datasheet_en.pdf)
- [ESP32-C3](https://documentation.espressif.com/esp32-c3_datasheet_en.pdf)
- [AO3401A](https://www.aosmd.com/res/datasheets/AO3401A.pdf)
- [AO3400A](https://www.aosmd.com/res/datasheets/AO3400A.pdf)
- [AP2112 product page](https://www.diodes.com/part/view/AP2112)
