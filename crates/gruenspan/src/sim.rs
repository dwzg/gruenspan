//! Behaviour: a circuit in ngspice.
//!
//! Parts say how they behave as elements of an equation system, not step by step, because current has no direction of
//! call. A result is as good as the models are: it says that the circuit does what the models say.
use crate::circuit::{Circuit, Node};
use crate::quantity::{Farads, Henries, Ohms, Seconds};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// A part that can be simulated. Name it in [`Part::spice`](crate::Part::spice).
pub trait Spice<P> {
    /// Write its elements. Ranges stand for what is there most likely: their middle.
    fn spice(&self, pins: &P, deck: &mut Deck);
}

/// What a part writes its elements to. Names are its own; two parts do not get in each other's way.
pub struct Deck<'a> {
    circuit: &'a Circuit,
    id: usize,
    count: usize,
    text: String,
}

impl Deck<'_> {
    /// How ngspice calls the net of a pin.
    pub fn net(&self, node: impl Into<Node>) -> String {
        name_of(self.circuit, node.into())
    }

    /// A net inside the part.
    pub fn inner(&self, name: &str) -> String {
        format!("p{}_{name}", self.id)
    }

    /// An element by ngspice's letter: `element('D', "a b model")`. Returns its name.
    pub fn element(&mut self, letter: char, rest: impl AsRef<str>) -> String {
        self.count += 1;
        let name = format!("{letter}p{}_{}", self.id, self.count);
        let _ = writeln!(self.text, "{name} {}", rest.as_ref());
        name
    }

    /// A model of the part's own, `model("D(is=1n)")`. Returns its name.
    pub fn model(&mut self, what: &str) -> String {
        self.count += 1;
        let name = format!("m{}_{}", self.id, self.count);
        let _ = writeln!(self.text, ".model {name} {what}");
        name
    }

    pub fn resistor(&mut self, a: &str, b: &str, ohms: Ohms) {
        self.element('R', format!("{a} {b} {:e}", ohms.mid()));
    }

    pub fn capacitor(&mut self, a: &str, b: &str, farads: Farads) {
        self.element('C', format!("{a} {b} {:e}", farads.mid()));
    }

    pub fn inductor(&mut self, a: &str, b: &str, henries: Henries) {
        self.element('L', format!("{a} {b} {:e}", henries.mid()));
    }
}

fn name_of(c: &Circuit, node: Node) -> String {
    let root = c.root(node);
    if c.ground_net() == Some(root) { "0".into() } else { format!("n{}", root.0) }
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
pub struct Sim<'a> {
    circuit: &'a Circuit,
    text: String,
    count: usize,
    without: Vec<String>,
}

impl<'a> Sim<'a> {
    pub fn new(circuit: &'a Circuit) -> Self {
        Sim { circuit, text: String::new(), count: 0, without: vec![] }
    }

    fn add(mut self, letter: char, node: Node, value: &str) -> Self {
        self.count += 1;
        let _ = writeln!(self.text, "{letter}bench{} {} 0 {value}", self.count, name_of(self.circuit, node));
        self
    }

    /// Hold a net at a voltage.
    pub fn drive(self, node: impl Into<Node>, wave: Wave) -> Self {
        self.add('V', node.into(), &wave.text())
    }

    /// Take a current out of a net.
    pub fn draw(self, node: impl Into<Node>, wave: Wave) -> Self {
        self.add('I', node.into(), &wave.text())
    }

    /// A resistor from a net to ground.
    pub fn load(self, node: impl Into<Node>, ohms: Ohms) -> Self {
        self.add('R', node.into(), &format!("{:e}", ohms.mid()))
    }

    /// A resistor from one net to another: the far end of a bus.
    pub fn across(mut self, a: impl Into<Node>, b: impl Into<Node>, ohms: Ohms) -> Self {
        self.count += 1;
        let (a, b) = (name_of(self.circuit, a.into()), name_of(self.circuit, b.into()));
        let _ = writeln!(self.text, "Rbench{} {a} {b} {:e}", self.count, ohms.mid());
        self
    }

    /// Go on without a part of which nobody has said how it behaves: `converter.ic`.
    pub fn without(mut self, path: &str) -> Self {
        self.without.push(path.into());
        self
    }

    /// What ngspice gets.
    pub fn deck(&self, time: Seconds, step: Seconds) -> Result<String, String> {
        if self.circuit.ground_net().is_none() {
            return Err("no ground: say which net it is with Circuit::ground()".into());
        }
        let silent: Vec<_> = self
            .circuit
            .parts()
            .filter(|p| !p.modelled && !self.without.contains(&p.path))
            .map(|p| p.path.as_str())
            .collect();
        if !silent.is_empty() {
            return Err(format!("nobody has said how these behave: {}", silent.join(", ")));
        }
        let mut out = String::from("* gruenspan\n");
        for (id, part) in self.circuit.parts().enumerate() {
            let mut deck = Deck { circuit: self.circuit, id, count: 0, text: String::new() };
            (part.spice)(&mut deck);
            out += &deck.text;
        }
        let (time, step) = (time.mid(), step.mid());
        let _ = write!(out, "{}.options reltol=0.003 gmin=1e-11\n.tran {step:e} {time:e} 0 {step:e} uic\n", self.text);
        Ok(out)
    }

    /// Run it from everything at rest: no voltage on any capacitor.
    pub fn run(self, time: Seconds, step: Seconds) -> Result<Traces<'a>, String> {
        static RUNS: AtomicU32 = AtomicU32::new(0);
        let mut deck = self.deck(time, step)?;
        // only nets that some element touches are in ngspice's results
        let words = deck.split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        let nets: BTreeSet<String> = words.filter(|w| is_net(w)).map(String::from).collect();
        let columns: Vec<_> = nets.iter().map(|n| format!("v({n})")).collect();
        let stem = format!("gruenspan-{}-{}", std::process::id(), RUNS.fetch_add(1, Ordering::Relaxed));
        let folder = std::env::temp_dir().join(stem);
        let _ = write!(
            deck,
            ".control\nset wr_singlescale\nset numdgt=7\nrun\nwrdata out {}\nquit\n.endc\n.end\n",
            columns.join(" ")
        );
        std::fs::create_dir_all(&folder)
            .and_then(|_| std::fs::write(folder.join("deck.cir"), deck))
            .map_err(|e| e.to_string())?;
        let ran = Command::new("ngspice").args(["-b", "deck.cir"]).current_dir(&folder).output();
        let data =
            std::fs::read_to_string(folder.join("out.data")).or_else(|_| std::fs::read_to_string(folder.join("out")));
        let _ = std::fs::remove_dir_all(&folder);
        let ran = ran.map_err(|e| format!("ngspice does not start: {e}"))?;
        let said = String::from_utf8_lossy(&ran.stdout) + String::from_utf8_lossy(&ran.stderr);
        let lines: Vec<_> = said.lines().collect();
        let tail = lines[lines.len().saturating_sub(15)..].join("\n");
        let data = data.map_err(|_| format!("ngspice gave no result:\n{tail}"))?;
        let mut times = vec![];
        let mut values = vec![vec![]; nets.len()];
        for line in data.lines() {
            let row: Vec<f64> = line.split_whitespace().filter_map(|w| w.parse().ok()).collect();
            if row.len() == nets.len() + 1 {
                times.push(row[0]);
                values.iter_mut().zip(&row[1..]).for_each(|(all, v)| all.push(*v));
            }
        }
        // (where the equations cannot be solved ngspice writes what it has and stops)
        if times.last().is_none_or(|end| *end < time.mid() * 0.999) {
            return Err(format!("ngspice stopped at {:?} s:\n{tail}", times.last()));
        }
        Ok(Traces { circuit: self.circuit, times, nets: nets.into_iter().zip(values).collect() })
    }
}

fn is_net(word: &str) -> bool {
    word.strip_prefix('n').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The voltages of all nets over time.
pub struct Traces<'a> {
    circuit: &'a Circuit,
    times: Vec<f64>,
    nets: BTreeMap<String, Vec<f64>>,
}

impl Traces<'_> {
    /// The voltage of a net against ground. Panics where nothing in the simulation touches the net.
    #[track_caller]
    pub fn of(&self, node: impl Into<Node>) -> Trace<'_> {
        let name = name_of(self.circuit, node.into());
        let values = self.nets.get(&name).unwrap_or_else(|| panic!("nothing in the simulation touches this net"));
        Trace { times: &self.times, values, from: 0.0, till: f64::INFINITY }
    }
}

/// One voltage over time.
#[derive(Clone, Copy, Debug)]
pub struct Trace<'a> {
    times: &'a [f64],
    values: &'a [f64],
    from: f64,
    till: f64,
}

impl Trace<'_> {
    /// Only from one moment to another, in seconds.
    pub fn between(self, from: f64, till: f64) -> Self {
        Trace { from, till, ..self }
    }

    /// (seconds, volts)
    pub fn points(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let all = self.times.iter().copied().zip(self.values.iter().copied());
        all.filter(|(t, _)| self.from <= *t && *t <= self.till)
    }

    pub fn max(&self) -> f64 {
        self.points().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max)
    }

    pub fn min(&self) -> f64 {
        self.points().map(|p| p.1).fold(f64::INFINITY, f64::min)
    }

    /// Over time, not over points: the simulation takes small steps where much happens.
    pub fn mean(&self) -> f64 {
        let all: Vec<_> = self.points().collect();
        let area: f64 = all.windows(2).map(|w| (w[1].0 - w[0].0) * (w[0].1 + w[1].1) / 2.0).sum();
        match (all.first(), all.last()) {
            (Some(a), Some(b)) if b.0 > a.0 => area / (b.0 - a.0),
            (Some(a), _) => a.1,
            _ => f64::NAN,
        }
    }
}
