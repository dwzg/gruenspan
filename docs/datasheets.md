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
| AO3400A (C20917) | AOS, Rev 3, December 2011 | [lcsc.com](https://www.lcsc.com/product-detail/C20917.html) |
| AO3401A (C15127) | AOS, Rev 3.1, December 2023 | [lcsc.com](https://www.lcsc.com/product-detail/C15127.html) |
| IRLML0060TRPBF | Infineon, 20 December 2016 | [infineon.com](https://www.infineon.com/dgdl/irlml0060pbf.pdf?fileId=5546d462533600a401535664b7fb25ee) |
| DMP6023LE-13 | Diodes, DS37199 Rev. 3 - 2 | [diodes.com](https://www.diodes.com/assets/Datasheets/DMP6023LE.pdf) |
| AP2112K-3.3TRG1 (C51118) | Diodes, DS39724 Rev. 2 - 2 | [lcsc.com](https://www.lcsc.com/product-detail/C51118.html) |
| RT9080-33GJ5 (C841192) | Richtek, DS9080-05, June 2017 | [lcsc.com](https://www.lcsc.com/product-detail/C841192.html) |
| RT9080, how it looks after itself | Richtek, DS9080-09 | [richtek.com](https://www.richtek.com/assets/product_file/RT9080/DS9080-09.pdf) |
| SS34 (C8678) | MDD, SS32 thru SS3200, Rev. 2024A5 | [lcsc.com](https://www.lcsc.com/product-detail/C8678.html) |
| SWPA5040S220MT (C68434) | Sunlord, SWPA series, 1 April 2019 | [szlcsc.com](https://atta.szlcsc.com/upload/public/pdf/source/20260722/2E1AF3DDC73E718387934E6B7AB7AF01.pdf) |
| RVT63V47M6X8 (C47023121) and the others of its kind | JIERR, RVT series | [lcsc.com](https://www.lcsc.com/product-detail/C47023121.html) |
| how ceramic capacitors get old | Yageo, X7R, as offered with C49678 | [lcsc.com](https://www.lcsc.com/product-detail/C49678.html) |
| how the coil gets old | Sunlord, SWPA3015S221MT, SWPA0705260037 Rev. 07: another of the same series | from LCSC |
| SMCJ40A, 48A, 58A, and how long any SMCJ stands how much heat | STMicroelectronics, SMCJ series, DS1284 Rev 11 | [st.com](https://www.st.com/resource/en/datasheet/smcj30a.pdf) |

What happens in a car and in a truck is from T. Hegarty (Texas Instruments), "The Engineer's Guide To EMI In DC-DC Converters (Part 19)",
[How2Power Today, May 2022](https://www.how2power.com/newsletters/2205/articles/H2PToday2205_design_TexasInstruments_part1.pdf?NOREDIR=1), which quotes ISO 16750-2 and ISO 7637-2. We have not read the standards.

How much longer something lasts where it is cooler is from Chemi-Con, ["Lifetime of Aluminum Electrolytic Capacitors"](https://www.chemi-con.co.jp/en/faq/detail.php?id=29BDBH5), and from an example of Murata's,
["Are there any methods for estimating the lifetime of a capacitor?"](https://www.murata.com/en-global/support/faqs/capacitor/ceramiccapacitor/qlty/0010). The makers of our parts say nothing of it.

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
- **Ceramic capacitors lose something with the logarithm of time**, without any load. Samsung draws that (page 107 of its catalogue) with no number at the axis, so it is not in the simulation. Heat brings it back.
- **How long surge stoppers, diodes and chips last** no datasheet of ours says. Some name the tests that they have passed.
- **Logic levels** from one part to the next are not compared. On `can-node` the transceiver promises 2.4 V for a high with 4 mA
  taken from it, and the ESP32-C3 asks for 0.75 of its supply, 2.48 V. It takes next to no current, so the real level is higher, but no
  number here says so.
- **The voltage of resistors** is not checked: 150 V for UNI-ROYAL's 0805 (page 5 of its datasheet). Their heat is, in the simulation.
- **How long a surge stopper takes how much**: ST's curve ends at 100 ms. For the 400 ms of a battery that comes off it is drawn on, to 39 W.
- **Numbers for ordering** (LCSC) are missing for most surge stoppers, the 5.6 V zener, the IRLML0060 and the DMP6023LE.
- **What the relay's contacts switch** nobody has entered: it falls with the voltage (page 1, a curve). What they carry for good is there, 2 A. It does not bounce either (1 to 5 ms, says page 1).
- **An ESP32-C3's pin beyond its supply:** whether diodes hold it there no datasheet says, so the model lets it go as far as it is driven, and says that this is too far.
- **An LMR16006 without its ground, or with a short for a coil**: its datasheet does not say what it does then. The model goes on as if nothing were wrong, and that is hardly right.
- **Turning off when too hot**: the LMR16006 and the SN65HVD233 do it, and their models do not. The simulation reports the heat before.
- **The slopes and delays of the SN65HVD233**, and what its RS pin makes of them. The 2N7002 gives less in the middle than the curve on page 3 once it saturates.
- **What the ESP32-C3 finds at IO2, IO8 and IO9 when it starts** its model does not ask. The scenes of both boards do.
- **How a linear regulator limits its current**, and how fast it follows a load: the model gives up to twice what it carries for good, at once, and less into a short (typical values only). It turns itself off a tenth of a second after it got too hot; a real one takes longer.
- **How much heat a cell bears**: 1.7 W for 45 K is worked out from one figure for a lithium cell alone in the air. For alkaline cells, and for three side by side in a box, nobody says it.
- **How much an AA cell holds**: 3 Ah at 25 mA, by eye from figure 6 of Energizer's Alkaline Handbook. Only the example `word` uses it.
- **The hum that a finger brings**: 1 uA, for 230 V through some 10 pF. Our estimate, and only for the example `word`.
- **How much an empty cell may still give**: its maker names 0.8 V, and no current. The 0.1 mA are ours.
- **The gate threshold of the 2N7002** is given at 25 degrees only.
- **What the red LED holds at some 40 uA** nobody says: its datasheet has one point, at 20 mA. Our model goes down from there with 2 ohm in series, a guess. can-node looks at just that when it looks at itself, and with 8 ohm it calls a third of whole boards broken.
- **The inductance of the relay's coil** (0.5 H) is a guess: the datasheet has none. The simulation uses it, the numbers do not.
- **The models for the simulation** are our own. MOSFETs, zeners, surge stoppers, regulators, diodes, NPN, LED, relay,
  coil and the two chips at the bus are held against single numbers of their datasheets (`gruenspan-parts/tests/models.rs` and `sheets.rs`), few of them read off curves.
- **The LMR16006 in the simulation:** its soft start is read off figures (12, 14 and 17). It starts at 3.48 V and stops at 3.17, by figure 6. After a short it is back somewhat sooner than the 4 ms of figure 17. How long the ESP32-C3 takes to boot (30 ms) is a guess in can-node's tests.
- **Rules of thumb:** 0.8 as the converter's efficiency, half the gain of a transistor that is cold and saturated.
- **The heat of a linear regulator** in SOT-223 is marked as unchecked. No product stands behind it: it is there to be compared with.
- **Skin, a mouth, salt water** between two contacts: 7.1 kohm is what a review for NASA has measured on fingers in salt water. 170 and 60 ohm are worked out from how well saliva and water with 1 % salt conduct,
  for 1 cm2 at 1 cm. Nobody has measured them.
- **How little an electrolytic capacitor loses** its maker does not say, only how much. The simulation goes down to 1 milliohm, and so sees 40 A when a coin lies over it.
- **Distances in the layout rules** are ours. The datasheets only say "close".
