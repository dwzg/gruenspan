# Copy a drawing into text

`picture/` holds the drawing of a circuit: `whole.png` for the overview, and tiles that overlap (`row1-col1.png` ...), which are to be read. If there are several sheets, their names begin with the sheet; a net name is the same net on all of them. Work only in this folder, use no web, and look at nothing else on this machine.

Write `nets.json`:

{
 "parts": {"R1": {"value": "10K"}, "U3": {"value": "TPS799"}, ...},
 "nets": {"+5V": [["U3","1","VIN"], ["R1","2",""]], "N1": [...], ...},
 "notes": ["words that stand on the drawing and are no name of a part, net or pin"]
}

- Each part by the name that the drawing gives it, with its value or type number as it stands there. What is marked as not fitted (NM, DNP and the like) keeps that mark in the value.
- Each net with every pin on it: [part, pin number, pin name]. Give the number that is drawn; if none is drawn, count: 1 is left or top. For transistors, diodes and polarised capacitors without drawn numbers never count, but put the letters B/C/E, G/D/S, A/K, +/- in the place of the number, and leave the name empty.
- Wires with the same name are one net, wherever they are. Supply symbols (GND, +5V ...) are names too. A net without a name is N1, N2 ...
- Crossing wires are joined only where there is a dot, or where one ends on the other.
- A pin that goes nowhere is a net of its own with one pin; leave these out for headers, but not for chips.
- Units of one part (IC1A, IC1B, RN3A ...) are the same part IC1, RN3, with the pins of the package.
- Copy what is there. If something looks wrong or strange, copy it as it is and say nothing in the file. If you cannot read something, write it in `unsure.md` with the tile.

Check at the end with a small program (run with python3 -I) that each part has nets, each two-pin part has two, and no pin is on two nets.
