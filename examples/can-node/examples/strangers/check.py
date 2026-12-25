"""Is a model written as task.md says, and does it run with next to nothing connected? python3 check.py x.lib"""
import re, subprocess, sys, tempfile, os

here = os.path.dirname(os.path.abspath(__file__))
parts = {}
for line in open(os.path.join(here, "parts.md")):
    m = re.match(r"- `(.+?)\.lib` .*plays `(.+?)`.*pins: (.+)$", line.strip())
    if m:
        parts[m[1]] = (m[2], re.findall(r"`(\w+)`", m[3]))
SHAPES = {"plays": None, "pick": "wnn", "rating": "ppnn", "across": "ppnn", "steady": "pnn", "peak": "pnn",
          "surge": "pnn", "heat": "n", "pulse": "nn", "pulseat": "ppnn"}


def number(w):
    return w == "-" or re.fullmatch(r"[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?", w) is not None


bad = False
for path in sys.argv[1:]:
    name = os.path.basename(path)[:-4]
    if name not in parts:
        print(f"{path}: not in parts.md"); bad = True; continue
    who, pins = parts[name]
    wrong, picks, plays = [], [], []
    text = open(path).read().replace("\n+", " ")
    for line in text.splitlines():
        if not line.startswith("*!"):
            continue
        words = line[2:].split("|")[0].split()
        shape = SHAPES.get(words[0], "?") if words else "?"
        if shape is None:
            plays.append(" ".join(words[1:])); continue
        if len(shape) != len(words) - 1 or not all(
                (w in pins) if s == "p" else number(w) if s == "n" else True for s, w in zip(shape, words[1:])):
            wrong.append(f"not understood: {line}"); continue
        if words[0] == "pick":
            picks.append((words[1], float(words[2]), float(words[3])))
            if picks[-1][1] > picks[-1][2]:
                wrong.append(f"the least is more than the most: {line}")
    if sorted(plays) != sorted(who.split(", ")):
        wrong.append(f"it has to say `*! plays` for: {who}")
    subs = re.findall(r"(?im)^\.subckt\s+\S+\s+(.*)$", text)
    if len(subs) != 1 or sorted(subs[0].split()) != sorted(pins) or not re.search(r"(?im)^\.ends", text):
        wrong.append(f"one .subckt with exactly these pins: {' '.join(pins)}")
    if not wrong:
        body = re.search(r"(?ims)^\.subckt[^\n]*\n(.*?)^\.ends", text)[1]
        for k, corner in enumerate(["least", "middle", "most"]):
            params = "".join(f".param {n}={[a, (a + b) / 2, b][k]:e}\n" for n, a, b in picks)
            loads = "".join(f"R{i} n{i} {'s' if i == 0 else 0} {10e3 * (i + 1)}\n" for i in range(len(pins)))
            nets = " ".join(f"n{subs[0].split().index(p)}" for p in subs[0].split())
            deck = (f"check\n.subckt x {subs[0]}\n{params}{body}.ends\nX1 {nets} x\n{loads}Vs s 0 pwl(0 0 1m 5)\n"
                    ".options reltol=0.003 trtol=2 gmin=1e-11 minbreak=1e-11 rshunt=1e12 method=gear\n"
                    ".tran 20u 20m 0 20u uic\n.print tran v(n0)\n.end\n")
            with tempfile.NamedTemporaryFile("w", suffix=".cir", delete=False) as f:
                f.write(deck)
            try:
                out = subprocess.run(["ngspice", "-b", f.name], capture_output=True, text=True, timeout=20)
                said = [l for l in (out.stdout + out.stderr).splitlines()
                        if re.search(r"error|too small|aborted|unknown|undefined", l, re.I)]
                if out.returncode or said:
                    wrong.append(f"with all picks at the {corner}: " + ("; ".join(said[:4]) or "ngspice failed"))
            except subprocess.TimeoutExpired:
                wrong.append(f"with all picks at the {corner}: more than 20 s")
            os.unlink(f.name)
    print(f"{path}: " + ("fine" if not wrong else "\n  ".join(["", *wrong])))
    bad |= bool(wrong)
sys.exit(bad)
