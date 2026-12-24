//! The toys on a bench: one of them, perhaps with something changed, some cells, a finger, and what is looked at.
use super::toys::{Lamp, Torch};
use gruenspan::fault::Fault;
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Trace, Traces, Wave};

pub const NEVER: f64 = 1e12;

/// Either of the two.
pub struct Toy {
    pub c: Circuit,
    pub plus: Node,
    pub minus: Node,
    pub rail: Node,
    pub felt: Node,
    pub touch: [Node; 2],
}

pub fn lamp_but(change: impl FnOnce(&mut Circuit)) -> Toy {
    let mut c = Circuit::new();
    change(&mut c);
    let p = Lamp { guard: true }.build(&mut c);
    Toy { c, plus: p.plus, minus: p.minus, rail: p.rail, felt: p.felt, touch: p.domes }
}

pub fn lamp() -> Toy {
    lamp_but(|_| {})
}

pub fn torch_but(guard: bool, change: impl FnOnce(&mut Circuit)) -> Toy {
    let mut c = Circuit::new();
    change(&mut c);
    let p = Torch { guard }.build(&mut c);
    Toy { c, plus: p.plus, minus: p.minus, rail: p.rail, felt: p.felt, touch: p.contacts }
}

pub fn torch() -> Toy {
    torch_but(true, |_| {})
}

impl Toy {
    pub fn pin(&self, name: &str) -> Pin {
        self.c.pin(name).unwrap_or_else(|| panic!("no pin {name}"))
    }

    pub fn fault(&self, name: &str) -> Fault {
        self.c.faults("").into_iter().find(|f| f.name(&self.c) == name).unwrap_or_else(|| panic!("no fault {name}"))
    }

    /// One more part between two nets.
    pub fn and<P: Part>(mut self, name: &str, part: P, joins: impl Fn(&P::Pins, &Toy) -> Vec<(Node, Node)>) -> Self {
        let placed = self.c.part(name, part);
        for (a, b) in joins(&placed, &self) {
            self.c.join((a, b));
        }
        self
    }
}

type More<'a> = Box<dyn Fn(Sim<'a>) -> Sim<'a> + 'a>;

/// What is done to a toy.
pub struct Bench<'a> {
    toy: &'a Toy,
    pub cells: f64,
    pub behind: f64,
    pub skin: f64,
    /// Held from here to there.
    pub held: (f64, f64),
    pub long: f64,
    pub step: f64,
    pub corner: Corner,
    broken: Vec<Fault>,
    more: Vec<More<'a>>,
}

pub fn bench(toy: &Toy) -> Bench<'_> {
    Bench {
        toy,
        cells: 4.5,
        behind: 0.01,
        skin: NEVER,
        held: (-1.0, 1e3),
        long: 1.5,
        step: 1e-3,
        corner: Corner::Middle,
        broken: vec![],
        more: vec![],
    }
}

impl<'a> Bench<'a> {
    pub fn cells(self, cells: f64) -> Self {
        Bench { cells, ..self }
    }
    pub fn behind(self, behind: f64) -> Self {
        Bench { behind, ..self }
    }
    /// From the start to the end.
    pub fn skin(self, skin: f64) -> Self {
        Bench { skin, ..self }
    }
    pub fn held(self, from: f64, till: f64) -> Self {
        Bench { held: (from, till), ..self }
    }
    pub fn long(self, long: f64, step: f64) -> Self {
        Bench { long, step, ..self }
    }
    pub fn corner(self, corner: Corner) -> Self {
        Bench { corner, ..self }
    }
    pub fn broken(mut self, name: &str) -> Self {
        self.broken.push(self.toy.fault(name));
        self
    }
    pub fn more(mut self, more: impl Fn(Sim<'a>) -> Sim<'a> + 'a) -> Self {
        self.more.push(Box::new(more));
        self
    }
    /// The supply of the lamp's controller, given from outside.
    pub fn logic(self, volts: f64) -> Self {
        let at = self.toy.pin("ic.v33");
        self.cells(volts).more(move |s| s.drive(at, Wave::Steady(volts)))
    }
    /// One end of the charged person of the test, 150 pF behind 330 ohm: all of the charge within 50 ns.
    pub fn spark(self, at: Node, volts: f64) -> Self {
        let ohms = vec![(0.0, NEVER), (0.5, NEVER), (0.5 + 1e-9, 330.0), (0.5 + 50e-9, 330.0), (0.5 + 51e-9, NEVER)];
        self.more(move |s| s.drive_through(at, Wave::Steady(volts), Wave::Points(ohms.clone())))
    }
    /// So much current to and fro, as the mains does it.
    pub fn hums(self, at: Node, amps: f64, hertz: f64) -> Self {
        let (long, points) = (self.long, 16.0);
        let n = (long * hertz * points) as usize;
        let wave = (0..n).map(|i| {
            let turns = i as f64 / points;
            (turns / hertz, amps * (std::f64::consts::TAU * turns).sin())
        });
        let wave = Wave::Points(wave.collect());
        self.more(move |s| s.draw(at, wave.clone()))
    }
    /// Two nets joined by a coin.
    pub fn coin(self, a: Node, b: Node, ohm: f64) -> Self {
        self.more(move |s| s.across(a, b, ohms(ohm)))
    }

    pub fn run(self) -> Seen<'a> {
        let sim = Sim::new(&self.toy.c).at(self.corner).metered().drive_behind(
            self.toy.plus,
            Wave::Steady(self.cells),
            ohms(self.behind),
        );
        self.finish(sim)
    }

    /// The same, with cells that lose their contact from a moment on for so long.
    pub fn run_loose(self, at: f64, long: f64) -> Seen<'a> {
        let (on, off) = (self.behind, 1e9);
        let ohms = Wave::Points(vec![(0.0, on), (at, on), (at + 1e-6, off), (at + long, off), (at + long + 1e-6, on)]);
        let sim = Sim::new(&self.toy.c).at(self.corner).metered().drive_through(
            self.toy.plus,
            Wave::Steady(self.cells),
            ohms,
        );
        self.finish(sim)
    }

    fn finish(self, mut sim: Sim<'a>) -> Seen<'a> {
        if self.skin < NEVER {
            let (from, till) = self.held;
            let on = match from < 0.0 && till > self.long {
                true => Wave::Steady(1.0),
                false => {
                    let start = f64::from(from <= 0.0);
                    let mut points = vec![(0.0, start)];
                    if from > 0.0 {
                        points.extend([(from, 0.0), (from + 1e-5, 1.0)]);
                    }
                    if till < self.long {
                        points.extend([(till, 1.0), (till + 1e-5, 0.0)]);
                    }
                    Wave::Points(points)
                }
            };
            sim = sim.switch(self.toy.touch[0], self.toy.touch[1], ohms(self.skin), on);
        }
        for fault in self.broken {
            sim = sim.broken(fault);
        }
        for more in &self.more {
            sim = more(sim);
        }
        let t = sim.run(seconds(self.long), seconds(self.step)).unwrap_or_else(|e| panic!("{e}"));
        Seen { toy: self.toy, t, cells: self.cells, behind: self.behind, skin: self.skin, long: self.long }
    }
}

pub struct Seen<'a> {
    toy: &'a Toy,
    pub t: Traces<'a>,
    cells: f64,
    behind: f64,
    skin: f64,
    long: f64,
}

impl Seen<'_> {
    fn last(&self, trace: Trace) -> f64 {
        // (the radio sends for 5 ms at the end of a short run)
        let tail = if self.long < 0.3 { 1e-3 } else { self.long * 0.05 };
        trace.between(self.long - tail, self.long).mean()
    }
    /// At rest, at the end: a net's voltage, by one of its pins.
    pub fn volts(&self, pin: &str) -> f64 {
        self.last(self.t.of(self.toy.pin(pin)))
    }
    pub fn node(&self, node: Node) -> f64 {
        self.last(self.t.of(node))
    }
    /// What flows into a pin at the end.
    pub fn amps(&self, pin: &str) -> f64 {
        self.last(self.t.current(self.toy.pin(pin)))
    }
    /// Out of the cells at the end, for what is large.
    pub fn drained(&self) -> f64 {
        (self.cells - self.node(self.toy.plus)) / self.behind
    }
    /// Through whoever holds on: from a moment on the most, and at the end.
    pub fn through_skin(&self, from: f64) -> (f64, f64) {
        let i = self.t.across(self.toy.touch[0], self.toy.touch[1]);
        (i.between(from, self.long).max() / self.skin, self.last(i) / self.skin)
    }
    /// The most and the least of a net from a moment on.
    pub fn range(&self, node: impl Into<Node>, from: f64) -> (f64, f64) {
        self.t.of(node).between(from, self.long).range()
    }
    /// Of the current into a pin.
    pub fn amps_range(&self, pin: &str, from: f64) -> (f64, f64) {
        self.t.current(self.toy.pin(pin)).between(from, self.long).range()
    }
    /// How long after a moment the mean of the last `over` seconds is on this side of a value.
    pub fn after(&self, trace: Trace, from: f64, over: f64, there: impl Fn(f64) -> bool) -> Option<f64> {
        let steps = 2000;
        (1..=steps).map(|i| (self.long - from) * f64::from(i) / f64::from(steps)).find(|t| {
            let at = from + t;
            there(if over > 0.0 { trace.between(at - over, at).mean() } else { trace.at(at) })
        })
    }
}

/// Where between two values, one of which does and the other does not, it turns: by halving the ratio.
pub fn edge(mut does: f64, mut not: f64, is: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..9 {
        let middle = (does * not).sqrt();
        if is(middle) { does = middle } else { not = middle }
    }
    (does * not).sqrt()
}
