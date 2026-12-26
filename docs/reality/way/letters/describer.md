In this folder is the circuit of an electronic board as text (`circuit.md`), with the datasheets of its parts (`sheets/`) and a few sentences on what it is for (`about.md`). It has been built. We do not say whether anything was found wrong with it.

Say what will go wrong with this board in use, or is not as its datasheets ask. Give at most five findings, the one you are surest of first. Fewer are welcome: a wrong finding counts against you. For each: which parts and nets, what happens, when it happens, and why, with the numbers. Only the circuit counts, not the layout or the program.

`gruenspan/` holds a framework for electronics as code, and `round/round.md` says how to put a strange circuit through it. Before you run gruenspan for the first time, write into `before.md` everything that you already hold for wrong or suspect, however unsure. Make it one list, numbered from 1 on, each entry understandable by itself, marked *I would hand this in* or *only a suspicion*. Then describe the board in gruenspan and go through `round/round.md`. You may write parts, models and scenes of your own from the datasheets. gruenspan's own files stay as they are.

You may calculate and simulate with whatever is on this machine. Do not search the web, and do not look outside this folder; what you write for yourself stays in it too. You have at most 150 steps.

Write your findings into `findings.md`, each as `## 1`, `## 2` ... with the four lines *parts*, *what*, *when*, *why*. Speak only of the circuit there, and not of how you found it. In `proof.md` say for each finding which command shows it, and copy the lines that do. A finding that gruenspan does not show is marked `read` there.

When you have handed in, answer in `known.md`: do you believe you know which board this is? Have you ever read of anything wrong with it?
