# The way of working

What the hands of the test get, word for word. The [rules](../rules.md) say why.

- `letters/`: one for each hand. Each starts with "read `letter.md` in your folder and do what it says", and nothing else.
- `round/`: how to put a strange board through gruenspan, for the describer. Written by somebody who knew neither the boards nor the mistakes. `template/` is no part of the workspace: it is copied to `examples/board` first.
- `tools/`: `compare.py` holds two copies of a drawing against each other, `text.py` writes the text that everybody works from, `mix.py` puts all findings in one form and one order, `count.py` puts the judges side by side, `elsewhere.py` looks through the commands of a hand for the web and for folders not its own.
  `eagle.py`, `altium.py` and `kinet.py` (from KiCad's netlist) read drawings, `merge.py` joins the sheets of one project, `cut.py` lists the parts of a cut, `pic.py` cuts a picture into tiles for the copyists.
