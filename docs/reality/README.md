# Held against reality

Everything here has been judged by our own models so far. This is to hold it against mistakes that others have made on real boards, found on real boards, and written down. Nothing is ordered for it.

First only the question whether there are enough of them. The rules for the test itself come after that, and before anybody plays a board: [rules.md](rules.md). Two boards for practice are done; what they showed stands at the end of the rules.

## Which mistakes count

Written before the search (2026-12-26).

1. **It was real.** Somebody built the board and saw it go wrong, and the one who made the board, or somebody they agreed with, says what the cause was. A mistake that somebody has only thought of does not count.
2. **The version before is there**, as a schematic that can be read in full, with the values of the parts. The one after, or a sentence that says what was changed, as well.
3. **It is in the circuit**: parts, values, wires, what a part stands. Not in the layout, the footprint, the housing, the firmware or the soldering.
4. **Volts and amperes can show it**, in up to some 100 parts. Radio, noise, signals faster than some 10 MHz and what a chip does inside do not.
5. **The datasheets are public** for the parts that matter.
6. **We may look at it**: it is published under an open licence.

Whether gruenspan is likely to find it is **no** reason to take a board or to leave it. For each that we leave out it is written which of the six it fails.

## How many

We look at 40 at least, if there are that many. *Go on if* ten hold to all six, from at least five different makers. With six to nine it is a test of single cases, and says so. With fewer it is not worth it.

**Our guess:** of 40, twelve hold. Most fail by 3 (footprints and pins the wrong way round) and by 2 (nobody keeps the version before).

## What we found

Everything we looked at is in [`candidates.tsv`](candidates.tsv): the mistake, where the maker tells of it, each of the six criteria, and what our own look changed. Four searchers took one kind of source each: makers' logs, vendors, projects with lists of errors, and power, motor and battery boards.

| | |
|---|---|
| Looked at | 104 mistakes |
| Hold to all six | **16**, from ten makers |
| Fail at least one | 36 |
| Left open | 52 |

**So we go on**: ten from five makers were asked for. Five of the 16 are SparkFun's own.

The 52 are open because a page would not load, an older drawing was not looked for, or the maker does not say whether it was ever seen. We did not chase them once there were enough. Some of them may well hold.

**Our guess was wrong.** We thought that 12 of 40 would hold, three in ten. It was 16 of 104, not two in ten. The reason was wrong too: of the 36 that fail, 15 have no open licence (or none is named), and only 4 are outside the circuit. The searchers were told what counts and will have passed by most footprints without writing them down, so that last number says little.

## What is weak about it

- **Not all of the 16 are equally sure.** Of two (`c21`, `c22`) we have only the searcher's word, because the server let us in no more. In one (`c07`) the maker writes "probably" for the cause, in one (`b24`) a user worked it out, and in one (`b12`) the maker names the part but not how it does the harm. Without these five there are still 11, from seven makers.
- **On many boards only a part of the circuit is meant**, because the whole is far over 100 parts. Whoever cuts that part out can give away where the mistake is. The rules of the test must say who cuts, and how much is left around it.
- **They are mistakes that somebody saw and wrote down.** Those that nobody noticed are not in the list.
- **They are public.** An AI may have read about them. The test must ask for that, too.
- **We know them now.** Whoever looked for the boards must not write them down for the test, nor touch the models before it. Those who read or describe a board get nothing but the drawing and the datasheets, and never this folder.
- The searchers are all the same kind of AI, and chose by the titles of reports which ones to open.
