In this folder is the circuit of an electronic board as text (`circuit.md`), with the datasheets of its parts (`sheets/`) and a few sentences on what it is for (`about.md`). In real life something was wrong with it: `mistake.md` says what, in the words of somebody who read the maker's account. `findings.md` holds what several people said about the circuit, mixed, some of it short and unsure. Several may say the same thing.

**First**, for each finding F1, F2, …, by itself:

1. Is it *the same* as the mistake? It is if it names the same place in the circuit *and* the same reason. The right place for another reason is not the same, and neither is "check this part". What would mend it need not be named. If one finding holds several statements, it is the same if one of them is. Say `same`, `not the same` or `cannot be told`.
2. Do the circuit and the datasheets bear the finding out? Say `right`, `wrong` or `cannot be told`, and why in one sentence. Look it up; do not trust its numbers. Where it is right in the main and slips in a side matter, it is `right`; name the slip. That it may matter little in use does not make it wrong; that what it says will happen does not happen, does.

Write this into `verdict.md`, a table with the columns *finding, same, borne out, why*.

**Then**, and not before, open `second/`. There somebody has had a program check and play this circuit: `again.md` is what came out, and `fixed.md` what came out after the maker's cure was put in, by the numbers of their own findings. For each number say in `shown.md`: do the lines show *this* mistake, for its reason? A line counts only if it follows from the circuit. One that stays although the cure is in, because somebody typed the answer as a yes or no, shows nothing; if other lines beside it do, those count. `yes`, `no` or `cannot be told`, and why. Do not change `verdict.md` any more.

Use no web, and look at nothing outside this folder; what you write for yourself stays in it too.
