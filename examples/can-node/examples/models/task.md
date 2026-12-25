# What this is about

`parts.md` holds some electronic parts as a simulation knows them: a model in the language of ngspice, and a list of what each stands. Beside it is the datasheet of each, as PDF and as text (figures are only in the PDF).

The simulation is about boards at a car's battery: from a microsecond to some seconds, all at 25 degrees, in ordinary use, with the surges of a car, and with faults: any pin open, any two pins beside each other joined, the supply too high, too low or the wrong way round. After each run it looks whether the board does what it should, and whether a part gets more than what is listed under it.

# What is asked

Hold each model against its datasheet. Where does it say something else than the datasheet, or nothing at all where the datasheet has a number, so that somebody who believes the simulation comes to a wrong end? That may be a value, a behaviour, or a limit that is wrong or not listed.

- At most eight for each part, the most important first. Fewer are fine, and so is none: a model does not have to know everything, and what makes no difference for the use above is not worth a line.
- Each has to stand in the datasheet: give the page and the table or figure, and the number there with its conditions. What you know from elsewhere does not count.
- Work out what the model does under the same conditions, and give the number. You may calculate with whatever you like, but do not run a circuit simulator, neither ngspice nor one that you write.
- Read the files in this folder and no others.

# How to answer

Write `findings.tsv` in this folder: words separated by tabs, one finding on a line, with this first line:

part	page	datasheet	model	kind or harsh	sure	why it matters

- `part`: its name as in `parts.md`, up to the comma
- `page`: of the PDF, with the table or figure
- `datasheet`: what stands there, with its number and conditions
- `model`: what the model does under the same conditions, with its number
- `kind or harsh`: `kind` if the simulation finds less harm than there is, `harsh` if it finds more, `both` or `neither`
- `sure`: from 50 to 100, how sure you are that the model really contradicts the datasheet or lacks what is there
- `why it matters`: one sentence, for the use above

Then say in two sentences what you have found.
