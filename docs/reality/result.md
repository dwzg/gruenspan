# What came out

2026-12-26, after the first half: eight boards, nine mistakes. The [rules](rules.md) were written before, and hold as they stand.

**gruenspan found nothing that reading had not found.** Not one of the nine mistakes is its own. By the rules we stop here, the second half is not played, and what follows is the last row of the table: **close it**, as a finished experiment, with everything we learned written down.

## The nine mistakes

| Board | What was wrong with it | Readers who found it, of 2 | On the describer's first list, before gruenspan ran | gruenspan's output shows it |
|---|---|---|---|---|
| `a21` guitar tuner | A pull-up of 10 k is too weak for the gates of the output transistors | 1 | yes | yes |
| `b05` RED-V Thing Plus | 100 k instead of 100 ohm in the supply of a PLL | 2 | yes | yes |
| `b23` XIAO nRF54L15 | On battery the main chip feeds the dead helper chip through the serial lines | 2 | yes | yes |
| `c22` Kirdy | An op-amp input floats when no position of a switch is chosen | 2 | yes | yes |
| `b12` BeagleBone A4 | A resistor for a lamp pulls a mode pin of the network chip low | 2 | yes | no: told wrongly |
| `b24` LiPower Shield | It switches off at 2.52 V only, too low for a lithium cell | 2 | **no** | no: told wrongly |
| `b03` IOIO-OTG | 15 V plugged in through a cable rings to some 27 V | 1 | yes, as a suspicion | no scene for it |
| `c07` AFC | The 3.3 V regulator lets current flow back into the 12 V | **0** | yes, as a suspicion | no: played and not seen |
| `c21` Kirdy | The output of a monitor lifts the 3.3 V rail through a diode | **0** | yes, as a suspicion | no scene for it |

`c21` and `c22` are on one board. In all four that gruenspan shows, the lines go with the maker's fix, or change as they should.

| | Guess for 16 | Of these 9 |
|---|---|---|
| Found by reading | 11 | **7** |
| Found while describing, and not before | 2 | **0** |
| Found by gruenspan (not on the first list, and its output shows it) | 5 | **0** |
| Gruenspan's own (and no reader has it) | 1 | **0** |

**It does not hang on how strictly one counts.** One may say that the first list ought not to be held against gruenspan. Then it has four of the nine. The readers have all four too, so its own are still none.

## What gruenspan gave

- **No new finding.** The eight describers handed in 37 findings. A fresh AI, which knew nothing of the test, held them against the lists that the describers had written before gruenspan ran. All 37 were there. 32 were marked to be handed in there already, and five only as a suspicion.
- **Numbers and certainty**, then, and not sight. Four mistakes were played, and it could be seen that the cure helps.
- **Where it could have helped it was not asked.** `b03`, `c07` and `c21` stood on the first lists as suspicions. That is what a simulation is for. For `b03` nobody played the cable. For `c21` the monitor was played up to 1.5 mA, and it takes more than 3.3 mA.
- **Once it played the mistake and said nothing.** In the scenes of `c07` the board sits in its crate and the 12 V plug is empty. We have played one of them again: 2.6 V stand on the 12 V line, from behind through the regulator. No line said so, for nobody had written down that this line has to be dead. gruenspan prints such a voltage only to those who ask for all of them, and the describer never saw it.
- **Twice it took a mistake for right**, because somebody had told it so. For `b24` the drawing says `UVLO=2.52V`, and the describer took that for what is wanted. For `b12` the low level at the mode pin was written down as wanted, so that gruenspan called the *cure* wrong. It holds a circuit against what somebody says is right. Where that comes from the drawing itself, it says yes to the mistake.
- **It costs.** A describer took about twice the tokens of a reader, and between 12 and 47 minutes where a reader took two to six.

We had guessed before that scenes would be missing, and the cable among them. That happened twice. The other three misses we had not foreseen.

## What reading gave

One reader has five of the nine, the other seven, both together seven. The describers' first lists have eight, three of them only as suspicions. But they are longer: 11 to 20 entries, and not five.

Nearly everything that was said is right. Of 77 findings of the readers none is wrong and two cannot be told. Of the describers' 37 one is wrong. So the condition on wrong findings (at most one a board more than a reader) would have been met: 0.1 a board against none.

The two judges agreed on all 230 statements whether they are the mistake. On whether a statement is right they differed three times, each time on an entry of a first list. No third judge was needed for the result. All of it is in [`results.tsv`](results.tsv).

## What went differently from the plan

- **One reader was replaced** (`b24`). They remembered users who had spoken of the low cut-off of a sister board. Their findings are not used.
- **Nearly everybody knew the board.** Only of `a21` most did not. Nobody else remembered its mistake. Some had vague memories near it, and that may have led them: both readers of `b23` of talk about high current from the battery, without place or cause; all three hands of `b12` of another fault in the network part of its successor; the new reader of `b24` of boards that do not start again. The describer of `b24` knew the low cut-off as a fact, and of no complaint. This was decided before the keeper opened any finding.
- **The machine was too busy.** Four describers worked at once in the first half hour. With `a21` three of gruenspan's steps ran out of time, with `c07` one did, and several describers left out a step at the end of the round, mostly `world`. We do not think that it changed the result, for everything that the describers found, or gruenspan could have shown them, stood on their first lists already, but for `b24`. And there all steps were run. But we have not played it again.
- **A slip of ours:** `mix.py` left the findings of one describer blank, because they had written the labels without a colon. Both judges of `b23` were stopped before they had written anything, the program was mended, and two new ones began. The lists of the four boards that had been judged before come out the same.
- **Two fixes are not the maker's own.** The newer drawing of Kirdy was not to be had. For `c21` the runner left out the diode, for `c22` they put in 10 k. The other fixes are from the makers' drawings or words.
- **Numbers of pins.** In `c07` the drawing numbers the regulator's pins otherwise than its datasheet. One reader took that for the mistake and put it first. Whether the real board has it cannot be told from the drawing. In `b23` a diode is numbered so as well.
- **Nobody looked elsewhere.** The commands of all hands were searched: no web, and nothing about the boards outside their own folders.

Which board was in which folder is in [`folders.json`](folders.json). Its checksum is the last line of [`folders.tsv`](folders.tsv), from before the first reading.

## What this says, and what not

It says that for boards of this size (35 to 137 parts), with the datasheets at hand, an AI that reads finds most of what is wrong, and that gruenspan adds no sight to it. That fits everything before: the [two pilots](../measurement.md), and ideas 23 to 25 of the [concept](../concept.md).

It does not say that nothing is left to find. Two of nine were missed by both readers. But they were missed by gruenspan as well.

It was a test on *strange, finished* boards, by somebody who met gruenspan for the first time. Whether it is of use to somebody who writes a design down in it from the start, and keeps it for years, was not asked here. Nine mistakes are few, and another half could have come out otherwise by one or two. The rules knew that when they were written: three in the second half alone would have been more than we would believe in.
