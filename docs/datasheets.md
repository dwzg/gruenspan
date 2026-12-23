# Datasheets

Where the numbers in `gruenspan-parts` are from. The code names document, revision and page beside each number (`.source(…)`);
this page says where to get the document, and what is still open. All of them were read on 2026-12-23. They are not in this repository: they belong to their makers.

TE, Nexperia and Littelfuse turn away programs, so their documents, like those of MDD, JSCJ and Semtech, were read as LCSC offers them
with the part. A maker may have a newer revision.

| Part (LCSC) | Document | From |
|---|---|---|
| LMR16006XDDCR (C87080) | TI, SNVSA24, October 2014 | [ti.com](https://www.ti.com/lit/pdf/snvsa24) |
| ESP32-C3-WROOM-02-N4 (C2934560) | Espressif, module datasheet v1.7 | [espressif.com](https://www.espressif.com/sites/default/files/documentation/esp32-c3-wroom-02_datasheet_en.pdf) |
| its chip, for the ADC | Espressif, ESP32-C3 series datasheet v2.5 | [espressif.com](https://www.espressif.com/sites/default/files/documentation/esp32-c3_datasheet_en.pdf) |
| MMBTA06LT1G (C77760) | onsemi, MMBTA05LT1/D, Rev. 12 | [onsemi.com](https://www.onsemi.com/download/data-sheet/pdf/mmbta05lt1-d.pdf) |
| IM06GR (C2153106) | TE, IM relay, 108-98001, Rev. 0116 | [lcsc.com](https://www.lcsc.com/product-detail/C2153106.html) |
| PMEG10010ELRX (C179426) | Nexperia, 1 January 2023 | [lcsc.com](https://www.lcsc.com/product-detail/C179426.html) |
| SMCJ30A (C224048) | Littelfuse, SMCJ series, 20 November 2015 | [lcsc.com](https://www.lcsc.com/product-detail/C224048.html) |
| M7 (C95872) | MDD, M1 thru M7, Rev. 2025A5 | [lcsc.com](https://www.lcsc.com/product-detail/C95872.html) |
| 1N4148W (C81598) | Semtech, Rev. 05 | [lcsc.com](https://www.lcsc.com/product-detail/C81598.html) |
| BZT52C12S (C14643) | JSCJ, D, January 2014 | [lcsc.com](https://www.lcsc.com/product-detail/C14643.html) |
| 2N7002 (C8545) | JSCJ, J, September 2016 | [lcsc.com](https://www.lcsc.com/product-detail/C8545.html) |
| SN65HVD233DR (C61643) | TI, SLLS557H, November 2018 | [ti.com](https://www.ti.com/lit/pdf/slls557h) |
| NUP2105LT1G (C14486) | onsemi, NUP2105L/D, Rev. 13 | [onsemi.com](https://www.onsemi.com/download/data-sheet/pdf/nup2105l-d.pdf) |
| SWPA5040S220MT (C68434) | Sunlord, SWPA series, 1 April 2019 | [szlcsc.com](https://atta.szlcsc.com/upload/public/pdf/source/20260722/2E1AF3DDC73E718387934E6B7AB7AF01.pdf) |

## What was different from what we had

| Number | Before | Datasheet |
|---|---|---|
| LMR16006, voltage at FB | 0.750 to 0.780 V | 0.747 to 0.782 V |
| ESP32-C3-WROOM-02, what its supply has to give | its peak, 0.35 A | 0.5 A (the peak is 0.345 A) |
| IM06GR, most on the coil at 85 degrees | 20 V | 20 V only without current through the contacts; 16.8 V with 1 A in each, both read off a curve |
| IM06GR, pull-in voltage at 85 degrees | 11.3 V | 11.4 V, read off a curve |
| SWPA5040S220MT, resistance | 0.1 ohm | 0.129 to 0.168 ohm |
| M7 and 1N4148W, least forward voltage | 0.6 V | not given: now 0 |
| M7, 1N4148W, MMBTA06: most while they conduct | for the current they carry here | for more than that, as in the tables: 1.1, 1.25 and 0.25 V |

The rest was right. New is a check of the coil's peak current against its 1.6 A. In a short circuit the converter stops at 1.2 A, 1.7 A at
most: there the coil may be past its limit for a moment. TI itself recommends a coil of 1.6 A (page 12).

## Still open

- **Ceramic capacitors** have less than their name says under voltage, X7R among them. How much is not looked up; the simulation takes 20 % either
  way. The general datasheets of Samsung and Yageo that LCSC offers give no curve for our parts.
- **Logic levels** from one part to the next are not compared. On `can-node` the transceiver promises 2.4 V for a high with 4 mA
  taken from it, and the ESP32-C3 asks for 0.75 of its supply, 2.48 V. It takes next to no current, so the real level is higher, but no
  number here says so.
- **Voltage and power of resistors** are not checked, but for the power of the termination in `CanBus`: 150 V for UNI-ROYAL's 0805 (page 5 of its datasheet).
- **The gate threshold of the 2N7002** is given at 25 degrees only.
- **The inductance of the relay's coil** (0.5 H) is a guess: the datasheet has none. The simulation uses it, the numbers do not.
- **The models for the simulation** of diodes, transistors and LED are our own and have not been held against the curves.
- **The LMR16006 in the simulation:** its soft start of 2 ms is read off a figure (page 15, figure 12), and it stops below 4 V, where the real one
  goes on until about 3.5 V. How long the ESP32-C3 takes to boot (30 ms) is a guess in can-node's tests.
- **Rules of thumb:** 0.8 as the converter's efficiency, half the gain of a transistor that is cold and saturated.
- **The heat of a linear regulator** in SOT-223 is marked as unchecked. No product stands behind it: it is there to be compared with.
- **Distances in the layout rules** are ours. The datasheets only say "close".
