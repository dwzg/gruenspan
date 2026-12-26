//! Behaviour: a circuit in ngspice.
//!
//! Parts say how they behave as elements of an equation system, not step by step, because current has no direction of
//! call. A result is as good as the models are: it says that the circuit does what the models say.
//!
//! One run takes one value out of each range. [`Sim::at`] says which, [`Sim::corners`] tries many, and [`stands`] holds
//! every part against what it saw. Currents and heat are there after [`Sim::metered`] and [`Sim::corners`].
use crate::circuit::{Circuit, Node, PartId, PartInfo, Placed};
use crate::fault::Fault;
use crate::part::{Limit, Part, Pin};
use crate::quantity::{Age, Farads, Henries, Ohms, Quantity, Seconds, Unit, amps, volts, watts};
use crate::report::{Claim, Report};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

/// A part that can be simulated. Name it in [`Part::spice`](crate::Part::spice).
pub trait Spice<P> {
    /// Write its elements. [`Deck::pick`] takes the value out of a range that this run is about.
    fn spice(&self, pins: &P, deck: &mut Deck);
}

/// Where in their ranges the values of a run lie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    #[default]
    Middle,
    Lows,
    Highs,
    /// Each value at one end of its range or the other, as this number has it: the same number, the same ends.
    Mixed(u32),
    /// The same, but half as far again from the middle as the range goes: what if the numbers themselves are a bit wrong?
    Beyond(u32),
}

impl Corner {
    /// The middle, all low, all high, and so many mixed ones.
    pub fn all(mixed: u32) -> Vec<Corner> {
        [Corner::Middle, Corner::Lows, Corner::Highs].into_iter().chain((0..mixed).map(Corner::Mixed)).collect()
    }

    /// `who` and `count` tell one value of the circuit from the other.
    fn pick<U>(self, q: Quantity<U>, who: &str, count: usize) -> f64 {
        let high = match self {
            _ if !q.lo.is_finite() => true,
            _ if !q.hi.is_finite() => false,
            Corner::Middle => return q.mid(),
            Corner::Lows => false,
            Corner::Highs => true,
            Corner::Mixed(seed) | Corner::Beyond(seed) => {
                // FNV-1a, and its upper bits: the lowest one is hardly mixed
                let bytes = seed.to_le_bytes().into_iter().chain(count.to_le_bytes()).chain(who.bytes());
                let hash = bytes.fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
                (hash ^ (hash >> 29)) >> 40 & 1 == 1
            }
        };
        let end = if high { q.hi } else { q.lo };
        match self {
            // (what is above nothing stays so)
            Corner::Beyond(_) if q.lo.is_finite() && q.hi.is_finite() => {
                let far = q.mid() + 1.5 * (end - q.mid());
                if q.lo > 0.0 { far.max(q.lo / 2.0) } else { far }
            }
            _ => end,
        }
    }
}

impl fmt::Display for Corner {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Corner::Middle => write!(f, "everything in the middle"),
            Corner::Lows => write!(f, "everything at its lowest"),
            Corner::Highs => write!(f, "everything at its highest"),
            Corner::Mixed(seed) => write!(f, "Corner::Mixed({seed})"),
            Corner::Beyond(seed) => write!(f, "Corner::Beyond({seed})"),
        }
    }
}

/// What a part writes its elements to. Names are its own; two parts do not get in each other's way.
pub struct Deck<'a> {
    circuit: &'a Circuit,
    id: usize,
    corner: Corner,
    age: Age,
    /// Each value of the part: what test says how it ages.
    tests: Vec<Option<&'static str>>,
    /// The pins of the part that have a name of their own: where the current is asked for, or where it is broken.
    own: Vec<Pin>,
    count: usize,
    picked: usize,
    text: String,
}

impl Deck<'_> {
    /// How ngspice calls the net of a pin. Where currents are metered or something is broken, a pin of this part has a name
    /// of its own.
    pub fn net(&self, node: impl Into<Node>) -> String {
        let node = node.into();
        let own = self.own.iter().any(|p| Node::from(*p) == node);
        if own { format!("s{}", node.0) } else { name_of(self.circuit, node) }
    }

    /// The value out of a range that this run is about: see [`Corner`]. Each call is a value of its own, so ask once for each.
    pub fn pick<U>(&mut self, q: Quantity<U>) -> f64 {
        self.picked += 1;
        let path = self.circuit.parts().nth(self.id).map_or("", |p| p.path.as_str());
        self.tests.push(q.drifts.map(|d| d.1.source));
        self.corner.pick(q.after(self.age), path, self.picked)
    }

    /// A net inside the part.
    pub fn inner(&self, name: &str) -> String {
        format!("p{}_{name}", self.id)
    }

    /// Lines as they are.
    pub(crate) fn write(&mut self, text: &str) {
        self.text += text;
    }

    /// An element by ngspice's letter: `element('D', "a b model")`. Returns its name.
    pub fn element(&mut self, letter: char, rest: impl AsRef<str>) -> String {
        self.count += 1;
        let name = format!("{letter}p{}_{}", self.id, self.count);
        let _ = writeln!(self.text, "{name} {}", rest.as_ref());
        name
    }

    /// A model of the part's own, `model("D(is=1n)")`. Returns its name.
    pub fn model(&mut self, what: impl AsRef<str>) -> String {
        self.count += 1;
        let name = format!("m{}_{}", self.id, self.count);
        let _ = writeln!(self.text, ".model {name} {}", what.as_ref());
        name
    }

    pub fn resistor(&mut self, a: &str, b: &str, ohms: Ohms) {
        let value = self.pick(ohms);
        self.element('R', format!("{a} {b} {value:e}"));
    }

    pub fn capacitor(&mut self, a: &str, b: &str, farads: Farads) {
        let value = self.pick(farads);
        self.element('C', format!("{a} {b} {value:e}"));
    }

    pub fn inductor(&mut self, a: &str, b: &str, henries: Henries) {
        let value = self.pick(henries);
        self.element('L', format!("{a} {b} {value:e}"));
    }
}

/// Is it this part, or one in this block? Nothing is all there is.
fn under(path: &str, block: &str) -> bool {
    block.is_empty() || path.strip_prefix(block).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

fn name_of(c: &Circuit, node: Node) -> String {
    let root = c.root(node);
    if c.ground_net() == Some(root) { "0".into() } else { format!("n{}", root.0) }
}

/// A node in a line of the bench, until it is known what is broken.
fn held(node: Node) -> String {
    format!("@{}@", node.0)
}

/// A voltage or a current over time.
#[derive(Clone, Debug)]
pub enum Wave {
    Steady(f64),
    /// (seconds, value), straight between them.
    Points(Vec<(f64, f64)>),
}

impl Wave {
    /// From one value to another at a moment, within so many seconds.
    pub fn step(from: f64, to: f64, at: f64, within: f64) -> Wave {
        Wave::Points(vec![(0.0, from), (at, from), (at + within, to)])
    }

    /// `rest`, and `high` from one moment to another.
    pub fn pulse(rest: f64, high: f64, from: f64, till: f64, within: f64) -> Wave {
        Wave::Points(vec![(0.0, rest), (from, rest), (from + within, high), (till, high), (till + within, rest)])
    }

    /// The moments at which it bends.
    fn corners(&self) -> impl Iterator<Item = f64> + '_ {
        let all: &[(f64, f64)] = if let Wave::Points(all) = self { all } else { &[] };
        all.iter().map(|p| p.0)
    }

    fn text(&self) -> String {
        match self {
            Wave::Steady(v) => format!("{v:e}"),
            Wave::Points(all) => {
                let points: Vec<_> = all.iter().map(|(t, v)| format!("{t:e} {v:e}")).collect();
                format!("PWL({})", points.join(" "))
            }
        }
    }
}

/// A test bench: the circuit and what is done to it.
#[derive(Clone)]
pub struct Sim<'a> {
    circuit: &'a Circuit,
    corner: Corner,
    metered: bool,
    /// Each with a resistance to be put where it says `{ohms}`.
    lines: Vec<(String, Option<Ohms>)>,
    count: usize,
    without: Vec<String>,
    corners: Vec<f64>,
    broken: Vec<Fault>,
    /// How old which parts or blocks are. The last one counts.
    ages: Vec<(String, Age)>,
}

impl<'a> Sim<'a> {
    pub fn new(circuit: &'a Circuit) -> Self {
        Sim {
            circuit,
            corner: Corner::Middle,
            metered: false,
            lines: vec![],
            count: 0,
            without: vec![],
            corners: vec![],
            broken: vec![],
            ages: vec![],
        }
    }

    pub(crate) fn circuit(&self) -> &'a Circuit {
        self.circuit
    }

    /// Where in their ranges the values lie. In the middle, where nothing is said.
    pub fn at(self, corner: Corner) -> Self {
        Sim { corner, ..self }
    }

    /// This part, or all in this block, or all if it is `""`: they are that old: see [`Quantity::drifts`]. Said more than once, the last one counts. Where nobody has said how a value ages it stays new: [`Sim::ageing`].
    pub fn aged(mut self, who: &str, age: Age) -> Self {
        self.ages.push((who.into(), age));
        self
    }

    /// For each part that has values in the simulation, or nobody knows of: the tests that say how these age. Empty where nobody says anything.
    pub fn ageing(&self) -> Vec<(&'a str, BTreeSet<&'static str>)> {
        let mut out = vec![];
        for (id, part) in self.circuit.parts().enumerate().filter(|(_, p)| !p.gone && p.modelled) {
            let deck = self.part(id, part, vec![]);
            if !deck.text.is_empty() {
                out.push((part.path.as_str(), deck.tests.into_iter().flatten().collect()));
            }
        }
        out
    }

    /// Meter the current into every pin. It takes about twice as long.
    pub fn metered(self) -> Self {
        Sim { metered: true, ..self }
    }

    fn add(mut self, letter: char, node: Node, value: &str, ohms: Option<Ohms>) -> Self {
        self.count += 1;
        self.lines.push((format!("{letter}bench{} {} 0 {value}", self.count, held(node)), ohms));
        self
    }

    /// Hold a net at a voltage.
    pub fn drive(mut self, node: impl Into<Node>, wave: Wave) -> Self {
        self.corners.extend(wave.corners());
        self.add('V', node.into(), &wave.text(), None)
    }

    /// Hold a net at a voltage through a resistor: a battery, a surge, the pin of a controller.
    pub fn drive_behind(mut self, node: impl Into<Node>, wave: Wave, ohms: Ohms) -> Self {
        self.corners.extend(wave.corners());
        self.count += 1;
        let (n, node) = (self.count, held(node.into()));
        self.lines.push((format!("Vbench{n} bench{n}_far 0 {}", wave.text()), None));
        self.lines.push((format!("Rbench{n} bench{n}_far {node} {{ohms}}"), Some(ohms)));
        self
    }

    /// The same, and the resistance changes as well: a battery behind next to nothing, and a surge behind a few ohm.
    pub fn drive_through(mut self, node: impl Into<Node>, wave: Wave, ohms: Wave) -> Self {
        self.corners.extend(wave.corners());
        self.corners.extend(ohms.corners());
        self.count += 1;
        let (n, node) = (self.count, held(node.into()));
        self.lines.push((format!("Vbench{n} bench{n}_far 0 {}", wave.text()), None));
        self.lines.push((format!("Vohms{n} bench{n}_ohms 0 {}", ohms.text()), None));
        let current = format!("(v(bench{n}_far)-v({node}))/v(bench{n}_ohms)");
        self.lines.push((format!("Bbench{n} 0 {node} I = {current}"), None));
        self
    }

    /// Take a current out of a net.
    pub fn draw(mut self, node: impl Into<Node>, wave: Wave) -> Self {
        self.corners.extend(wave.corners());
        self.add('I', node.into(), &wave.text(), None)
    }

    /// A resistor from a net to ground.
    pub fn load(self, node: impl Into<Node>, ohms: Ohms) -> Self {
        self.add('R', node.into(), "{ohms}", Some(ohms))
    }

    /// A resistor from one net to another: the far end of a bus.
    pub fn across(mut self, a: impl Into<Node>, b: impl Into<Node>, ohms: Ohms) -> Self {
        self.count += 1;
        let (a, b) = (held(a.into()), held(b.into()));
        self.lines.push((format!("Rbench{} {a} {b} {{ohms}}", self.count), Some(ohms)));
        self
    }

    /// What a cable has between two of its wires, or one of them and ground.
    pub fn wires(mut self, a: impl Into<Node>, b: impl Into<Node>, farads: Farads) -> Self {
        self.count += 1;
        let (a, b) = (held(a.into()), held(b.into()));
        self.lines.push((format!("Cbench{} {a} {b} {:e}", self.count, farads.mid()), None));
        self
    }

    /// A net tied to a voltage through a resistor, as far as `on` says: 1 is on, 0 is off.
    pub fn pull(mut self, node: impl Into<Node>, volts: f64, ohms: Ohms, on: Wave) -> Self {
        let node = held(node.into());
        self.switched(&format!("(v({node})-{volts:e})"), &format!("{node} 0"), ohms, on);
        self
    }

    /// The same between two nets.
    pub fn switch(mut self, a: impl Into<Node>, b: impl Into<Node>, ohms: Ohms, on: Wave) -> Self {
        let (a, b) = (held(a.into()), held(b.into()));
        self.switched(&format!("(v({a})-v({b}))"), &format!("{a} {b}"), ohms, on);
        self
    }

    fn switched(&mut self, across: &str, nets: &str, ohms: Ohms, on: Wave) {
        self.count += 1;
        self.corners.extend(on.corners());
        let n = self.count;
        self.lines.push((format!("Vbench{n} bench{n}_on 0 {}", on.text()), None));
        self.lines.push((format!("Bbench{n} {nets} I = v(bench{n}_on)*{across}/{{ohms}}"), Some(ohms)));
    }

    /// Go on without a part of which nobody has said how it behaves: `converter.ic`.
    pub fn without(mut self, path: &str) -> Self {
        self.without.push(path.into());
        self
    }

    /// Something in the circuit is broken from the start. More than once: all of these are.
    pub fn broken(mut self, fault: Fault) -> Self {
        self.broken.push(fault);
        self
    }

    /// Can a break at this pin be told? Only if the part's model takes notice of the pin.
    pub(crate) fn uses(&self, pin: Pin) -> bool {
        let Some((id, part)) = self.circuit.parts().enumerate().find(|(_, p)| p.pins.contains(&pin)) else {
            return false;
        };
        if part.gone {
            return false;
        }
        words(&self.elements(id, part, vec![pin])).any(|w| w == format!("s{}", pin.0))
    }

    /// A part with two pins is as open at one as at the other. If the bench holds one of them, the break is at the other: it would
    /// go on feeding the part behind the break.
    pub fn beyond_the_bench(&self, fault: Fault) -> Fault {
        let Fault::Open(pin) = fault else { return fault };
        match self.circuit.parts().find(|p| p.pins.contains(&pin)).map(|p| &p.pins[..]) {
            Some([a, b]) if self.names(pin) => Fault::Open(if pin == *a { *b } else { *a }),
            _ => fault,
        }
    }

    /// Does the bench take hold of this very pin?
    pub(crate) fn names(&self, pin: Pin) -> bool {
        self.lines.iter().any(|l| l.0.contains(&held(pin.into())))
    }

    /// Does the bench do something to the net of this pin?
    pub(crate) fn holds(&self, pin: Pin) -> bool {
        let on = |text: &str| text.parse().is_ok_and(|n| self.circuit.joined(Node(n), pin));
        self.lines.iter().any(|l| l.0.split('@').skip(1).step_by(2).any(on))
    }

    /// The net of a node, but a pin that is open has a name of its own.
    fn side_of(&self, node: Node) -> String {
        let open = self.broken.iter().any(|f| matches!(f, Fault::Open(p) if Node::from(*p) == node));
        if open { format!("s{}", node.0) } else { name_of(self.circuit, node) }
    }

    /// What a part writes, with names of their own for these of its pins.
    fn elements(&self, id: usize, part: &PartInfo, own: Vec<Pin>) -> String {
        self.part(id, part, own).text
    }

    fn part(&self, id: usize, part: &PartInfo, own: Vec<Pin>) -> Deck<'a> {
        let (circuit, corner) = (self.circuit, self.corner);
        let age = self.ages.iter().rev().find(|a| under(&part.path, &a.0)).map_or(Age::Lives(0.0), |a| a.1);
        let mut deck = Deck { circuit, id, corner, age, tests: vec![], own, count: 0, picked: 0, text: String::new() };
        (part.spice)(&mut deck);
        deck
    }

    /// A source tied to nothing that bends just before and just after each corner of the others.
    ///
    /// ngspice learns of a source's next corner when it is at the one before. If its time is a rounding error short of
    /// that, it takes the same corner for the next one, and goes on in a step that may be longer than the whole edge: it
    /// saw about every fifth edge late. With a corner of another source close by, that step is short.
    fn watch(&self, time: f64) -> String {
        const BESIDE: f64 = 0.3e-9;
        let corners = self.corners.iter().filter(|t| **t > BESIDE && **t < time);
        let mut at: Vec<f64> = corners.flat_map(|t| [t - BESIDE, t + BESIDE]).collect();
        at.sort_by(f64::total_cmp);
        at.dedup_by(|b, a| *b - *a < BESIDE / 10.0);
        if at.is_empty() {
            return String::new();
        }
        let points: Vec<_> = at.iter().enumerate().map(|(i, t)| format!("{t:e} {}", (i + 1) % 2)).collect();
        format!("Vwatch watch 0 PWL(0 0 {})\nRwatch watch 0 1e3\n", points.join(" "))
    }

    /// What ngspice gets.
    pub fn deck(&self, time: Seconds, step: Seconds) -> Result<String, String> {
        if self.circuit.ground_net().is_none() {
            return Err("no ground: say which net it is with Circuit::ground()".into());
        }
        let silent: Vec<_> = self
            .circuit
            .parts()
            .filter(|p| !p.modelled && !p.gone && !self.without.contains(&p.path))
            .map(|p| p.path.as_str())
            .collect();
        if !silent.is_empty() {
            return Err(format!("nobody has said how these behave: {}", silent.join(", ")));
        }
        let mut out = String::from("* gruenspan\n");
        // the pads of a part that is not there are still there
        let left: BTreeSet<String> = self
            .circuit
            .parts()
            .filter(|p| p.gone)
            .flat_map(|p| &p.pins)
            .map(|p| name_of(self.circuit, (*p).into()))
            .collect();
        for net in left.iter().filter(|n| *n != "0") {
            let _ = writeln!(out, "Rleft_{net} {net} 0 1e9");
        }
        for (id, part) in self.circuit.parts().enumerate().filter(|(_, p)| !p.gone) {
            let open = |p: &Pin| self.broken.contains(&Fault::Open(*p));
            let own = part.pins.iter().copied().filter(|p| self.metered || open(p)).collect();
            let text = self.elements(id, part, own);
            let used: BTreeSet<&str> = words(&text).collect();
            for pin in &part.pins {
                let _ = match open(pin) {
                    // where it goes nobody knows. Next to nothing pulls it, and that to ground
                    true => writeln!(out, "Ro{0} s{0} 0 1e9", pin.0),
                    false if !used.contains(format!("s{}", pin.0).as_str()) => Ok(()),
                    false => writeln!(out, "Vs{0} {1} s{0} 0", pin.0, name_of(self.circuit, (*pin).into())),
                };
            }
            out += &text;
        }
        for (i, fault) in self.broken.iter().enumerate() {
            if let Fault::Bridge(a, b) = fault {
                let (a, b) = (name_of(self.circuit, (*a).into()), name_of(self.circuit, (*b).into()));
                let _ = writeln!(out, "Rbridge{i} {a} {b} 0.01");
            }
        }
        for (i, (line, ohms)) in self.lines.iter().enumerate() {
            let value = ohms.map(|q| format!("{:e}", self.corner.pick(q, "bench", i))).unwrap_or_default();
            // what the bench takes hold of is the pin, if a pin is named, and not what is left of the net without it
            let named = line.split('@').enumerate().map(|(i, text)| match text.parse::<u32>() {
                Ok(n) if i % 2 == 1 => self.side_of(Node(n)),
                _ => text.to_string(),
            });
            let _ = writeln!(out, "{}", named.collect::<String>().replace("{ohms}", &value));
        }
        let (time, step) = (time.mid(), step.mid());
        out += &self.watch(time);
        // (trtol: with the usual 7 a voltage goes on by itself for some steps where a regulator shuts, and a pin seems to get 0.2 V too much)
        let _ = write!(
            out,
            ".options reltol=0.003 trtol=2 gmin=1e-11 minbreak=1e-11 rshunt=1e12\n.tran {step:e} {time:e} 0 {step:e} uic\n"
        );
        Ok(out)
    }

    /// Run it from everything at rest: no voltage on any capacitor.
    pub fn run(self, time: Seconds, step: Seconds) -> Result<Traces<'a>, String> {
        let deck = self.deck(time, step)?;
        self.traces(ngspice(&deck, time.mid(), None))
    }

    /// Run it with everything in the middle, at its lowest, at its highest, and with so many mixtures of the two: see
    /// [`Corner`]. As many at a time as the computer has cores.
    ///
    /// Currents are metered. The worst case is one of the ends for most circuits, but nobody promises that a few mixtures hit it.
    pub fn corners(self, mixed: u32, time: Seconds, step: Seconds) -> Result<Vec<Traces<'a>>, String> {
        let sims: Vec<_> = Corner::all(mixed).into_iter().map(|c| self.clone().metered().at(c)).collect();
        let decks: Vec<String> = sims.iter().map(|s| s.deck(time, step)).collect::<Result<_, _>>()?;
        let decks: Vec<_> = decks.into_iter().map(|d| (d, time.mid())).collect();
        let mut done: BTreeMap<usize, Result<Traces, String>> = BTreeMap::new();
        each(&decks, None, |i, result| drop(done.insert(i, sims[i].traces(result))));
        done.into_values().collect()
    }

    pub(crate) fn traces(&self, result: Result<Columns, String>) -> Result<Traces<'a>, String> {
        let c = self.circuit;
        let (times, mut columns) = result.map_err(|e| format!("with {}: {}", self.corner, self.for_people(&e)))?;
        let mut currents = BTreeMap::new();
        for pin in c.parts().flat_map(|p| &p.pins) {
            if let Some(i) = columns.remove(&format!("i(vs{})", pin.0)) {
                currents.insert(*pin, i);
            }
        }
        let nets = columns.into_iter().map(|(k, v)| (k[2..k.len() - 1].to_string(), v)).collect();
        let open = self.broken.iter().filter_map(|f| if let Fault::Open(p) = f { Some(*p) } else { None }).collect();
        let traces = Traces { circuit: c, corner: self.corner, times, nets, currents, metered: self.metered, open };
        Ok(traces)
    }

    /// What ngspice says, with the nets and parts it means.
    fn for_people(&self, said: &str) -> String {
        let mut out = said.to_string();
        let all: BTreeSet<&str> = words(said).collect();
        let named = |word: &str| -> Option<String> {
            let id = |text: &str| text.split('_').next()?.parse::<usize>().ok();
            let node = word.strip_prefix(['n', 's']).or(word.strip_prefix("vs")).and_then(|n| n.parse::<u32>().ok());
            if let Some(n) = node.filter(|n| self.circuit.has(Node(*n))) {
                return Some(self.circuit.title(self.circuit.root(Node(n))).into());
            }
            let part = word.split_once('p').filter(|(letter, _)| letter.len() <= 1).and_then(|(_, rest)| id(rest))?;
            self.circuit.parts().nth(part).map(|p| p.path.clone())
        };
        let known: Vec<String> = all.iter().filter_map(|w| Some(format!("{w} is {}", named(w)?))).collect();
        if !known.is_empty() {
            let _ = write!(out, "\n({})", known.join(", "));
        }
        out
    }
}

/// The moments, and by its name in ngspice each voltage and current.
pub(crate) type Columns = (Vec<f64>, BTreeMap<String, Vec<f64>>);

pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|w| !w.is_empty())
}

/// Run decks, each up to its time in seconds, as many at a time as the computer has cores. `take` gets each result as it comes.
/// One that takes longer than `patience` is given up.
pub(crate) fn each(
    decks: &[(String, f64)],
    patience: Option<Duration>,
    mut take: impl FnMut(usize, Result<Columns, String>),
) {
    let next = AtomicUsize::new(0);
    let (send, got) = channel();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from).min(decks.len()) {
            let (send, next) = (send.clone(), &next);
            s.spawn(move || {
                while let Some((i, (deck, time))) =
                    Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, decks.get(i)?)))
                {
                    // (nobody listens any more only if this thread's parent has panicked)
                    let _ = send.send((i, ngspice(deck, *time, patience)));
                }
            });
        }
        drop(send);
        got.iter().for_each(|(i, result)| take(i, result));
    });
}

/// Run a deck. Where its equations cannot be solved in the usual way, try others that are slower or a bit less sharp.
fn ngspice(deck: &str, time: f64, patience: Option<Duration>) -> Result<Columns, String> {
    // Gear's method first: the trapezoidal one rings at every step where a current source works against a coil, and takes thirty times as long
    // Then what lets it go on where a wave turns a corner while a pin floats between two diodes: it looks at a picoampere there, and makes its steps smaller for nothing
    const OTHERS: [&str; 5] = [
        ".options method=gear\n",
        ".options method=gear itl4=50 abstol=1e-9 minbreak=1e-9\n",
        ".options method=gear itl4=50\n",
        ".options method=gear itl4=100 cshunt=1e-12\n",
        "",
    ];
    let mut said = String::new();
    for options in OTHERS {
        match once(&format!("{deck}{options}"), time, patience) {
            Ok(columns) => return Ok(columns),
            Err(e) if said.is_empty() => said = e,
            Err(_) => {}
        }
    }
    Err(said)
}

/// The lines of a deck that are in no `.subckt`.
fn outside(deck: &str) -> impl Iterator<Item = &str> {
    let mut within = false;
    deck.lines().filter(move |line| {
        let was = within;
        let word = line.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
        within = word == ".subckt" || within && word != ".ends";
        !was && !within
    })
}

fn once(deck: &str, time: f64, patience: Option<Duration>) -> Result<Columns, String> {
    static RUNS: AtomicU32 = AtomicU32::new(0);
    // only nets that some element touches are in ngspice's results (a node inside a part's model may have the name of a net, and is none)
    let open = |w: &str| w.strip_prefix('s').is_some_and(|n| deck.contains(&format!("\nRo{n} ")));
    let nets: BTreeSet<&str> = outside(deck).flat_map(words).filter(|w| is_net(w) || open(w)).collect();
    let meters = deck.lines().filter_map(|l| l.split(' ').next()).filter(|w| w.starts_with("Vs"));
    let meters = meters.map(|w| format!("i({})", w.to_lowercase()));
    let columns: Vec<String> = nets.iter().map(|n| format!("v({n})")).chain(meters).collect();
    let stem = format!("gruenspan-{}-{}", std::process::id(), RUNS.fetch_add(1, Ordering::Relaxed));
    let folder = std::env::temp_dir().join(stem);
    let all = columns.join(" ");
    let end = format!(".control\nset wr_singlescale\nset numdgt=9\nrun\nwrdata out {all}\nquit\n.endc\n.end\n");
    std::fs::create_dir_all(&folder)
        .and_then(|_| std::fs::write(folder.join("deck.cir"), format!("{deck}{end}")))
        .map_err(|e| e.to_string())?;
    let ran = std::fs::File::create(folder.join("said")).and_then(|said| {
        let mut command = Command::new("ngspice");
        command.args(["-b", "deck.cir"]).current_dir(&folder).stdin(Stdio::null());
        let mut run = command.stderr(said.try_clone()?).stdout(said).spawn()?;
        let start = Instant::now();
        while let (None, Some(patience)) = (run.try_wait()?, patience) {
            if start.elapsed() > patience {
                run.kill()?;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        run.wait()
    });
    let said = std::fs::read(folder.join("said")).unwrap_or_default();
    let data =
        std::fs::read_to_string(folder.join("out.data")).or_else(|_| std::fs::read_to_string(folder.join("out")));
    let _ = std::fs::remove_dir_all(&folder);
    ran.map_err(|e| format!("ngspice does not start: {e}"))?;
    let said = String::from_utf8_lossy(&said);
    let lines: Vec<_> = said.lines().collect();
    let tail = lines[lines.len().saturating_sub(15)..].join("\n");
    let data = data.map_err(|_| format!("ngspice gave no result:\n{tail}"))?;
    let mut times = vec![];
    let mut values = vec![vec![]; columns.len()];
    for line in data.lines() {
        let row: Vec<f64> = line.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        if row.len() == columns.len() + 1 {
            times.push(row[0]);
            values.iter_mut().zip(&row[1..]).for_each(|(all, v)| all.push(*v));
        }
    }
    // (where the equations cannot be solved ngspice writes what it has and stops)
    if times.last().is_none_or(|end| *end < time * 0.999) {
        return Err(format!("ngspice stopped at {:?} s:\n{tail}", times.last()));
    }
    Ok((times, columns.into_iter().zip(values).collect()))
}

fn is_net(word: &str) -> bool {
    word.strip_prefix('n').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The voltages of all nets over time, the currents into all pins, and the heat of all parts.
pub struct Traces<'a> {
    circuit: &'a Circuit,
    /// Where in their ranges the values lay.
    pub corner: Corner,
    times: Vec<f64>,
    nets: BTreeMap<String, Vec<f64>>,
    currents: BTreeMap<Pin, Vec<f64>>,
    metered: bool,
    /// Pins that are off their nets: they have voltages of their own.
    open: Vec<Pin>,
}

impl Traces<'_> {
    pub(crate) fn trace<'t>(&'t self, values: impl Into<Cow<'t, [f64]>>) -> Trace<'t> {
        Trace { times: &self.times, values: values.into(), from: 0.0, till: f64::INFINITY }
    }

    /// The voltage of a net against ground, if anything in the simulation touches the net.
    pub fn get(&self, node: impl Into<Node>) -> Option<Trace<'_>> {
        let node = node.into();
        let open = self.open.iter().any(|p| Node::from(*p) == node);
        if open { Some(self.trace(self.nets.get(&format!("s{}", node.0))?.as_slice())) } else { self.net(node) }
    }

    /// The voltage of a net, whatever pin has come off it.
    pub(crate) fn net(&self, node: Node) -> Option<Trace<'_>> {
        let name = name_of(self.circuit, node);
        if name == "0" {
            return Some(self.trace(vec![0.0; self.times.len()]));
        }
        Some(self.trace(self.nets.get(&name)?.as_slice()))
    }

    /// The voltage of a net against ground. Panics where nothing in the simulation touches the net.
    #[track_caller]
    pub fn of(&self, node: impl Into<Node>) -> Trace<'_> {
        self.get(node).unwrap_or_else(|| panic!("nothing in the simulation touches this net"))
    }

    /// The voltage from one net to another. Panics where nothing in the simulation touches one of them.
    #[track_caller]
    pub fn across(&self, from: impl Into<Node>, to: impl Into<Node>) -> Trace<'_> {
        let (a, b) = (self.of(from), self.of(to));
        self.trace(a.values.iter().zip(b.values.iter()).map(|(a, b)| a - b).collect::<Vec<_>>())
    }

    /// The current into a pin of a part, in amps. What flows out is negative. 0 where its model does not use the pin. Panics
    /// without [`Sim::metered`].
    #[track_caller]
    pub fn current(&self, pin: Pin) -> Trace<'_> {
        assert!(self.metered, "no currents: ask for them with Sim::metered()");
        match self.currents.get(&pin) {
            Some(i) => self.trace(i.as_slice()),
            None => self.trace(vec![0.0; self.times.len()]),
        }
    }

    /// What a part takes from the circuit, in watts. In its mean that is what it turns into heat; what goes into a coil or a
    /// capacitor comes back. Panics without [`Sim::metered`].
    #[track_caller]
    pub fn heat<P: Part>(&self, part: &Placed<P>) -> Trace<'_> {
        assert!(self.metered, "no currents: ask for them with Sim::metered()");
        self.heat_of(part.id())
    }

    fn heat_of(&self, id: PartId) -> Trace<'_> {
        let pins = self.circuit.parts().nth(id.0).map_or(&[][..], |p| &p.pins);
        let mut out = vec![0.0; self.times.len()];
        for pin in pins {
            if let (Some(i), Some(v)) = (self.currents.get(pin), self.get(*pin)) {
                out.iter_mut().zip(i.iter().zip(v.values.iter())).for_each(|(p, (i, v))| *p += i * v);
            }
        }
        self.trace(out)
    }
}

/// Does each part outlive what it saw in these runs? Voltages and peaks count from the start, what a part stands for good
/// counts in its mean from one moment to another, in seconds: the stretch that would go on for ever.
///
/// A part that says nothing of what it stands is reported as not checked.
pub fn stands(runs: &[Traces], steady: (f64, f64)) -> Report {
    outlives(runs, steady, false)
}

/// The same. If all `ebbs`, the volts at the end are what is left in the capacitors: no part has to stand them for good.
pub(crate) fn outlives(runs: &[Traces], steady: (f64, f64), ebbs: bool) -> Report {
    let Some(c) = runs.first().map(|r| r.circuit) else { return Report::default() };
    let mut claims = vec![];
    for (path, r) in &c.ratings {
        let what = format!("sees from {} to {}", c.field(r.from), c.field(r.to));
        if runs.iter().any(|t| t.get(r.from).is_none() || t.get(r.to).is_none()) {
            claims.push(Claim::plain(path.clone(), format!("{what}: not in the simulation"), None));
            continue;
        }
        let seen = |t: &Traces| {
            let v = t.across(r.from, r.to);
            (v.min(), v.max())
        };
        claims.push(worst(runs, path, &what, r.volts, volts, seen));
    }
    let named: Vec<_> = c.parts().collect();
    let metered = runs.iter().all(|t| t.metered);
    for (id, limit) in &c.limits {
        let path = &named[id.0].path;
        if let Limit::Across(from, to, most) = *limit {
            if ebbs {
                continue;
            }
            let what = format!("sees from {} to {} for good", c.field(from), c.field(to));
            if runs.iter().any(|t| t.get(from).is_none() || t.get(to).is_none()) {
                claims.push(Claim::plain(path.clone(), format!("{what}: not in the simulation"), None));
                continue;
            }
            claims.push(worst(runs, path, &what, most, volts, |t| {
                let v = t.across(from, to).between(steady.0, steady.1).mean();
                (v, v)
            }));
            continue;
        }
        if !metered {
            let text = "its currents and heat: not metered, see Sim::metered()";
            claims.push(Claim::plain(path.clone(), text.into(), None));
            continue;
        }
        match *limit {
            Limit::Across(..) => {} // above, as it needs no currents
            Limit::Peak(pin, most) => {
                let what = format!("takes at {} at any moment", c.field(pin));
                claims.push(worst(runs, path, &what, most, amps, |t| {
                    let i = t.current(pin);
                    (i.min(), i.max())
                }));
            }
            Limit::Surge(pin, most, long) => {
                let what = format!("takes at {} in a surge, as if it were a half sine of {long}", c.field(pin));
                claims.push(worst(runs, path, &what, most.up_to(), amps, |t| {
                    let i = t.current(pin);
                    let square = t.trace(i.points().map(|(_, i)| i.max(0.0).powi(2)).collect::<Vec<_>>());
                    let long = long.mid();
                    // each stretch half as long as the one before
                    let all = std::iter::successors(Some(long), |d| Some(d / 2.0)).take_while(|d| *d > 1e-4);
                    // a half sine has half the square of its peak in its mean
                    let like = |d: f64| (2.0 * square.densest(d) * (d / long).sqrt()).sqrt();
                    let most = all.chain([long.min(1e-4)]).map(like).fold(0.0, f64::max);
                    (most, most)
                }));
            }
            Limit::Steady(pin, most) => {
                let what = format!("takes at {} for good", c.field(pin));
                claims.push(worst(runs, path, &what, most, amps, |t| {
                    let i = t.current(pin).between(steady.0, steady.1);
                    (i.mean_of(|x| x.min(0.0)), i.mean_of(|x| x.max(0.0)))
                }));
            }
            Limit::Heat(most) => {
                claims.push(worst(
                    runs,
                    path,
                    "turns into heat for good",
                    watts(0.0).to(most.hi).like(most),
                    watts,
                    |t| {
                        let w = t.heat_of(*id).between(steady.0, steady.1).mean().max(0.0);
                        (w, w)
                    },
                ));
            }
            Limit::PulseAt(from, to, most, long) => {
                let what = format!("turns into heat from {} to {} within {long}", c.field(from), c.field(to));
                claims.push(worst(runs, path, &what, watts(0.0).to(most.hi).like(most), watts, |t| {
                    let (i, v) = (t.current(from), t.across(from, to));
                    let heat = t.trace(i.points().zip(v.points()).map(|((_, i), (_, v))| i * v).collect::<Vec<_>>());
                    let w = heat.densest(long.mid()).max(0.0);
                    (w, w)
                }));
            }
            Limit::Pulse(most, long) => {
                let what = format!("turns into heat within {long}");
                claims.push(worst(runs, path, &what, watts(0.0).to(most.hi).like(most), watts, |t| {
                    let w = t.heat_of(*id).densest(long.mid()).max(0.0);
                    (w, w)
                }));
            }
        }
    }
    for (id, part) in named.iter().enumerate() {
        let busy = runs.iter().any(|t| part.pins.iter().any(|p| t.currents.contains_key(p)));
        let said = c.limits.iter().any(|l| l.0.0 == id) || c.ratings.iter().any(|r| r.0 == part.path);
        if busy && !said {
            claims.push(Claim::plain(part.path.clone(), "nobody says what it stands".into(), None));
        }
    }
    Report { claims }
}

/// The range over all runs, and which run was the worst.
fn worst<U: Unit>(
    runs: &[Traces],
    path: &str,
    what: &str,
    allowed: Quantity<U>,
    unit: fn(f64) -> Quantity<U>,
    seen: impl Fn(&Traces) -> (f64, f64),
) -> Claim {
    let all: Vec<_> = runs.iter().map(|t| (t.corner, seen(t))).collect();
    let over = |(lo, hi): (f64, f64)| (allowed.lo - lo).max(hi - allowed.hi);
    let at = all.iter().max_by(|a, b| over(a.1).total_cmp(&over(b.1))).expect("there is a run").0;
    let (lo, hi) = all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |s, (_, x)| (s.0.min(x.0), s.1.max(x.1)));
    // the solver is no more exact than that: a capacitor at 0 V may have -4 uV
    let ends = [allowed.lo, allowed.hi].into_iter().filter(|x| x.is_finite());
    let blur = 1e-5 * ends.map(f64::abs).fold(0.0, f64::max);
    let round = |x: f64| if x < allowed.lo { (x + blur).min(allowed.lo) } else { (x - blur).max(allowed.hi.min(x)) };
    let mut claim = Claim::new(path.into(), what, unit(round(lo)).to(round(hi)), allowed);
    claim.why(&format!("the worst with {at}"));
    claim
}

/// One voltage, current or heat over time.
#[derive(Clone, Debug)]
pub struct Trace<'a> {
    times: &'a [f64],
    values: Cow<'a, [f64]>,
    from: f64,
    till: f64,
}

impl<'a> Trace<'a> {
    /// Only from one moment to another, in seconds.
    pub fn between(&self, from: f64, till: f64) -> Trace<'a> {
        Trace { from, till, ..self.clone() }
    }

    /// (seconds, volts)
    pub fn points(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let all = self.times.iter().copied().zip(self.values.iter().copied());
        all.filter(|(t, _)| self.from <= *t && *t <= self.till)
    }

    /// The voltage at a moment, straight between two points.
    pub fn at(&self, time: f64) -> f64 {
        let i = self.times.partition_point(|t| *t <= time);
        match (i.checked_sub(1), self.times.get(i)) {
            (Some(k), Some(next)) => {
                let (t, v) = (self.times[k], self.values[k]);
                v + (self.values[i] - v) * (time - t) / (next - t)
            }
            (Some(k), None) => self.values[k],
            (None, _) => self.values.first().copied().unwrap_or(f64::NAN),
        }
    }

    /// Its lowest and its highest.
    pub fn range(&self) -> (f64, f64) {
        (self.min(), self.max())
    }

    pub fn max(&self) -> f64 {
        self.points().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max)
    }

    pub fn min(&self) -> f64 {
        self.points().map(|p| p.1).fold(f64::INFINITY, f64::min)
    }

    /// Over time, not over points: the simulation takes small steps where much happens.
    pub fn mean(&self) -> f64 {
        self.mean_of(|v| v)
    }

    fn mean_of(&self, f: impl Fn(f64) -> f64) -> f64 {
        let all: Vec<_> = self.points().map(|(t, v)| (t, f(v))).collect();
        let area: f64 = all.windows(2).map(|w| (w[1].0 - w[0].0) * (w[0].1 + w[1].1) / 2.0).sum();
        match (all.first(), all.last()) {
            (Some(a), Some(b)) if b.0 > a.0 => area / (b.0 - a.0),
            (Some(a), _) => a.1,
            _ => f64::NAN,
        }
    }

    /// The highest mean over any stretch so long.
    pub(crate) fn densest(&self, long: f64) -> f64 {
        let all: Vec<_> = self.points().collect();
        let mut area = vec![0.0];
        for w in all.windows(2) {
            area.push(area[area.len() - 1] + (w[1].0 - w[0].0) * (w[0].1 + w[1].1) / 2.0);
        }
        let mut most: f64 = 0.0;
        let mut a = 0;
        for b in 0..all.len() {
            while all[b].0 - all[a].0 > long {
                a += 1;
            }
            // (from one point before the stretch, for the part of a step that lies in it)
            let before = a.saturating_sub(1);
            let step = all[a].0 - all[before].0;
            let part = if step > 0.0 { ((long - (all[b].0 - all[a].0)) / step).clamp(0.0, 1.0) } else { 0.0 };
            most = most.max((area[b] - area[a] + part * (area[a] - area[before])) / long);
        }
        most
    }
}
