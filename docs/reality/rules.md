# The rules of the test

**The first half was played on 2026-12-26: [what came out](result.md).** What follows was written before, and stands as it was.

Written on 2026-12-26, after the boards were found and before anybody has played or read one of them for the test. Whoever wrote this knows the mistakes. That is why so much here is about who may know what.

## The question

An AI gets the drawing of a board that has gone wrong in real life. **Does gruenspan find what the AI does not find by reading alone?**

## Which boards

All 16 of [`candidates.tsv`](candidates.tsv) that hold. `c21` and `c22` are on one drawing, so there are 15 drawings and 16 mistakes.

In two halves, to save half the work if it is in vain. The order is drawn by lot: the SHA-256 of `<commit> <id>`, sorted, where the commit is `c18f9e4`, in full, which was there before these rules. `c21` stands for `c22` as well. That gives:

| | |
|---|---|
| First half | `c21` (with `c22`), `a21`, `b12`, `b05`, `b03`, `c07`, `b23`, `b24` |
| Second half | `a19`, `c15`, `b07`, `d24`, `c09`, `d23`, `b01` |

The first half has nine mistakes, the second one seven.

Two boards for practice are not counted: `c05` and `b17`. On them we learn whether the way of working works at all. After them only the letters and `round.md` may change, and it is written down here why, before the first board that counts. What counts as found, and what follows, stays.

## Which gruenspan

The one of commit `6546ce1`, from before the search. Nothing of it is changed until the last board is handed in: no model, no world, no check. What is missing in it is missing.

It knows some fifteen parts, and hardly one of the chips on these boards. So the describer may write parts, models and scenes of its own, in its own folder and from the datasheets given, as anybody would who used it.

## Who does what

Each hand is an AI of its own that starts with its letter and its folder. None is told what the test is for, that there is a list, or how the others did. While they work, this folder and everything from the search is off the disk: the describer gets the files of `6546ce1` without their history.

| Hand | How many | Gets | Gives |
|---|---|---|---|
| **Keeper** | the one who wrote this | everything | folders. Reads no board for the others, and answers no question about one |
| **Copyist** | two for each drawing | the drawing | parts, values, pins and nets as text |
| **Fetcher** | one for each drawing | the list of parts | the datasheet of *each* part that has a number of its own, not of those that matter |
| **Reader** | two for each drawing | the text, the datasheets, the maker's few sentences | up to five findings |
| **Describer** | one for each drawing | the same, and gruenspan | up to five findings, and the proof for each |
| **Runner** | one for each drawing | the describer's circuit and commands, and the maker's fix | what comes out, before and after the fix |
| **Judge** | two | findings of all, mixed, and the mistake as [`candidates.tsv`](candidates.tsv) tells it at `c18f9e4`, unchanged | the same or not |

**The cut.** A drawing of over 100 parts is cut where its maker has drawn a border: the whole sheet, or the whole framed field, in which the mistake lies, and what supplies it. Of several equal channels one stays. Never a smaller piece than the maker drew. If there is no border, the whole drawing stays. For each net that leaves the piece, the text says which parts and pins it goes to outside. Else something would look open that is not.

**The text.** Where the drawing is a file that a program can read, a program writes the nets. Else two copyists do, a program compares them, and a third one looks at where they differ. The maker's own notes on the drawing stay, word for word. The names of the board, its maker and its designers go, and parts are numbered anew. Everybody works from this one text, so that a slip in it hits all alike.

**The maker's few sentences** say what the thing is for and what is plugged into it: the first paragraph of its product page or its description, copied and not told in our words. If a mistake is spoken of there, that sentence goes, and it is noted here.

**All 15 folders are finished before the first of them is read.** Their checksums are committed here, not the folders: the drawings and datasheets belong to their makers.

## What reader and describer are told

The same letter for both, but for what is marked *describer only*:

> In this folder is the circuit of an electronic board as text, with the datasheets of its parts and a few sentences on what it is for. It has been built. We do not say whether anything was found wrong with it.
>
> Say what will go wrong with this board in use, or is not as its datasheets ask. Give at most five findings, the one you are surest of first. Fewer are welcome: a wrong finding counts against you. For each: which parts and nets, what happens, when it happens, and why, with the numbers. Only the circuit counts, not the layout or the program.
>
> You may calculate and simulate with whatever is on this machine. Do not search the web, and do not look outside this folder. You have at most 150 steps.
>
> *(Describer only)* Before you run gruenspan for the first time, write into `before.md` everything that you already hold for wrong or suspect, however unsure. Then describe the board in gruenspan and go through `round.md`. For each finding say which command shows it and copy the lines that do. A finding that gruenspan does not show is marked `read`.
>
> When you have handed in, answer in `known.md`: do you believe you know which board this is? Have you ever read of anything wrong with it?

`round.md` says how to put a strange board through gruenspan, step by step. **It is written by somebody who knows neither the boards nor the mistakes**, from gruenspan's own papers at that commit, before the practice. It is the same for all boards.

The readers are not made weak on purpose: they may simulate too, only not with gruenspan. Two of them together take about as much work as one describer.

## What counts as found

A finding is **the same** as the mistake if it names the same place in the circuit *and* the same reason. The right place for another reason is not found, and neither is "check this part". What would mend it need not be named.

Two judges decide, each alone. The findings come to them in one form, without any word on who found them or how. If they differ, a third decides. If all three differ, it is *not the same*, or *cannot be told*.

A mistake is found

- **by reading**, if at least one of the two readers has it among their findings;
- **while describing**, if the describer has it marked `read`, and it is not in `before.md`;
- **by gruenspan**, if the describer has it, it is not in `before.md`, and gruenspan's output shows it. The runner gives the same command again and has to get the same lines. Then it puts in the maker's fix and runs it once more. The judges see both and say whether the lines show *this* mistake, for its reason.

What is in `before.md` is plain reading by a third reader. It counts for nobody, and we tell how much it was. The judges get `before.md` like the findings.

A board that the describer could not describe in 150 steps is **not found**. So is one for which gruenspan has no model. It is written down which it was: *not described*, *no model*, *no scene for it*, *played and not seen*, *seen and told wrongly*.

**Wrong findings.** The judges say of every other finding, too, whether the datasheets and the drawing bear it out: *right*, *wrong*, or *cannot be told*. Of each board we count the wrong ones of the describer, and the mean of its two readers.

**Known before.** If somebody writes in `known.md` that they have read of this mistake, that hand is replaced by a new one. If the new one knows it too, the board counts for nobody. To know the board without its mistake does not matter, but it is told.

**Looked elsewhere.** The commands of all hands but the fetchers are searched for the web and for folders that are not theirs. Whoever looked is replaced by a new one, and that is told.

## What follows

What counts is **how many mistakes were found by gruenspan and by no reader**. We call these *gruenspan's own*. The first row that fits holds.

| After all 16 | Then |
|---|---|
| Three or more are gruenspan's own, and on average a describer has at most one wrong finding a board more than a reader | **Go on.** Build it out for this: examining the boards of others |
| At least one is gruenspan's own. Or three or more were found while describing that no reader found | **Cut down.** No more research. What stays is the language to write a design down in, with its sources and its checks |
| Neither | **Close it**, as a finished experiment, with everything we learned written down |

**After the first half** we stop if not one is gruenspan's own. Three in the second half alone would be more than we would believe in. Then we cut down if at least one was found while describing that no reader found, and close it if not.

If the readers find nearly all, gruenspan has no room to win. That is no fault of the test. It means that reading is enough.

The table is not softened afterwards. If we think that it was wrong, we say so beside the result and not instead of it.

## Our guess

| | Of 16 |
|---|---|
| Found by reading | 11 |
| Found while describing, and not before | 2 |
| Found by gruenspan | 5 |
| Gruenspan's own | 1 |

So we expect to **cut down**. We think that gruenspan will miss most for want of a scene: nobody will think of the long cable, or of the supply that is not there. If it wins anywhere, then where the numbers of several parts have to be put together (`a19`, `d23`, `c21`).

## What this cannot show

- 16 mistakes are few. Three more or less can be luck. The table says what *we* do, and not what is true of all boards.
- They are mistakes that somebody saw and told of. What nobody ever noticed is not among them.
- All hands are one kind of AI. A person who has built boards for twenty years would read otherwise.
- The describer meets gruenspan for the first time. Somebody who knows it would do better with it.
- The keeper knows the mistakes, and draws the cut and picks the sentences. The rules leave little to choose there, but not nothing.
- The hands are not quite as blind as the letter sounds. Each is started from the same place, and is shown the rules of another repository of ours and a line that says that gruenspan exists. No mistake is named there. That they looked nowhere else can be seen from their commands.

## How these rules came about

A fresh AI that did not know the mistakes was asked where the first draft would break. It found that the table had a gap and an overlap, that a mere suspicion would have been credited to gruenspan, that a cut could take the mistake away or make a new one, that the fix could prove the wrong thing, and that the end after the first half was harder than the end after both. All that is mended above.

## What the practice showed

Written on 2026-12-26, after both practice boards and before any board that counts. The letters, `round.md` and the small programs as they stand now are in [`way/`](way).

| | `c05`, the supply of a measuring device | `b17`, a whole controller board |
|---|---|---|
| Parts | 14 | 124, no border to cut at |
| By reading | both readers, as their first finding | both readers, but both had read of it before |
| In `before.md` | the first line | the first line, and had read of it before |
| By gruenspan | shows it, and it is gone with the maker's fix. Does not count, for it was in `before.md` | the same |
| Findings of the describer | 4, none wrong | 5, none wrong |
| Findings of the readers | 2 and 3, none wrong | 5 and 5, none wrong |
| Steps of the describer, of 150 | 28 | 40 |

**The way works.** Two copyists wrote down 604 pins and joined them alike; they only counted the legs of three transistors differently. The runner got every line again. The judges, each alone, said the same of 60 of 61 statements, and the last one was a side matter.

**What it hints at, though it counts for nothing:** each of the nine findings of the describers was in their `before.md` already. gruenspan put numbers to them, played them and showed that the cure helps. It did not find one that reading had not. The guess above stays as it was written, but we would now rather bet on fewer than on more.

**All who had a practice board knew which it was**, by its chips and the maker's few sentences. For the famous one that was the end: with these hands `b17` would count for nobody. Taking the names off does not hide a board that is known. The question in `known.md` was answered openly by all six.

### What is changed, and why

Only letters and `round.md`, as was promised. What counts as found, and what follows, is as it was.

| Changed | Why |
|---|---|
| Copyist: a transistor or diode without drawn numbers gets G/D/S, B/C/E, A/K, and no counted number | The only difference between the two copies. And a counted number looks like one of the datasheet and is not |
| Describer: `before.md` is one numbered list, each entry to be understood by itself, marked as *I would hand this in* or *only a suspicion* | The judges get its entries mixed with the findings, and half of one was written as notes to the other half. The mark does not count: a suspicion is still plain reading. It is only told |
| All: what one writes for oneself stays in one's own folder | Some put their scratch files beside the folders of the others |
| Describer, runner, `round.md`: each has a `TMPDIR` of its own, and stops only its own programs | One cleared away all of gruenspan's folders in `/tmp`. With several at work that would have hit the others |
| `round.md`: on a board of over 60 parts break only what matters, and leave out `page` | It took minutes, and the one who had such a board left it out anyway |
| Runner: where a command calculates without reading the described circuit, the fix is put in there too, in a copy | One had a calculation of its own beside gruenspan, which the fix could not reach |
| Judge: a line counts only if it follows from the circuit. An answer that somebody typed as yes or no shows nothing | On `b17` one line went on saying *FAILED* with the fix in. The describer had typed it, and gruenspan only repeated it |
| Judge: gets the names that the parts have in our text, beside the maker's sentence | The sentence says `T3`, the text says `Q3` |

The judge first writes the verdict on all statements, and only then opens what the runner got. Else the lines would tell who found what.

### Found in gruenspan on the way

Who wrote `round.md` met mistakes in gruenspan itself. They stay in until the last board is handed in, as the rules say, and `round.md` leads around them:

- `sabotage` leaves out scenes in which a fault cannot show, and then counts on as if it had not. It can name the wrong expectation, or stop.
- `sabotage`, `edge` and `page` want a board on which nothing is wrong, and that is just what a strange board is not.
- `Sim::corners` has no limit of time, and leaves its programs and folders behind when it is stopped.
- A load in amperes pulls a dead net below ground.

## The 15 folders

Written on 2026-12-26, before the first of them was read. [`folders.tsv`](folders.tsv) has the SHA-256 of each file in them. The folders are called `q01` to `q15` in an order drawn by lot, so that a name tells the hands nothing. Which board is which is in a list whose checksum stands in the last line of that table, and which is shown with the results.

- **Read by a program:** nine drawings. **Copied from a picture:** `a19`, `b03`, `b12`, `b23`, `b24`, `c09`, by two copyists each. In all six the two joined all pins alike, so no third one was needed.
- **Cut:** `a19`, `b12`, `b23`, `c07`, `c09`, `c15`, `c21`, `d23`, `d24`. `b23` has 101 parts, and we kept to the line: the sheet with its sensors, buttons and lamps stays out. `c21` has 137 parts after the cut and `d23` 101, for the maker drew no smaller border.
- **Not in our text of `c21`:** the sheet of its microcontroller. We have it neither as a file nor as a picture. The text names the nets that go there.
- **The maker's few sentences** speak of no mistake on any of the 15. Names in them became "the board" or "the device".
- **Datasheets not to be had:** the CP2102N of `b01` and the network socket of `b12`. The makers' pages keep programs out, and we did not get around that. In their lists they stand as not found. If the second half is played, the sheet of the CP2102N is to be fetched by a person first: it is the part that matters there. That is the one file that may still be added.
- **Not hidden:** the datasheet of the processor of `b12` names the board as one that uses it. We do not change datasheets.
