//! Firmware on a simulated board.
//!
//! The firmware is written against [`embedded_hal`] and [`embedded_can`]. On the chip it gets the chip's pins, here it gets
//! these, which are nets of a [`Circuit`]. Its delays let simulated time pass; everything else takes none.
//!
//! ngspice runs a circuit from start to end and does not wait for firmware. So both are run in turn: the firmware sees the
//! voltages of the last simulation, and what it did goes into the next one. An effect never comes before its cause, so all
//! that was seen until the firmware first does something else than the last time was right. Each round makes that part
//! longer, and once a round changes nothing, all of it is right. What comes after the first change is a guess, and only
//! saves rounds.
mod can;

pub use can::{Frame, Heard, Port};

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{ErrorType, InputPin, OutputPin};
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan::{Circuit, Node, Ohms, Volts, ohms, seconds};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;

/// How long a pin takes from one level to the other.
const EDGE: f64 = 10e-9;
/// Two moments that count as one: the simulation puts its points a little elsewhere each time.
const SAME: f64 = 50e-9;
/// So often may the firmware look at something without letting time pass.
const PATIENCE: usize = 1_000_000;

/// What a chip needs to run, and how it takes and gives a level.
#[derive(Clone, Debug)]
pub struct Chip {
    pub supply: Node,
    /// It runs while this is high.
    pub enable: Node,
    pub takes: Volts,
    /// Shares of its supply: from here up it sees a high, from there down a low. Between them nobody knows.
    pub high: f64,
    pub low: f64,
    /// Of a pin that drives.
    pub drives: Ohms,
    /// Of its weak resistors, up or down.
    pub pulls: Ohms,
    /// From the enable to the first line of the firmware, in seconds.
    pub boots_in: f64,
}

/// A run of some firmware on a board.
pub struct Bench<'a> {
    circuit: &'a Circuit,
    chip: Chip,
    till: f64,
    step: f64,
    guess: bool,
    off: f64,
    most: usize,
    others: Vec<Other>,
}

struct Other {
    high: Node,
    low: Node,
    rate: f64,
    says: Vec<(f64, Frame)>,
}

/// What came of it.
pub struct Run<'a> {
    pub traces: Traces<'a>,
    /// When the firmware started, in seconds.
    pub started: f64,
    /// When the chip lost its supply or its enable, and with that the firmware its life.
    pub died: Option<f64>,
    /// When it read a pin that was neither high nor low.
    pub unsure: Vec<f64>,
    /// For each of the other nodes on the bus, what it heard.
    pub heard: Vec<Heard>,
    pub rounds: usize,
}

impl<'a> Bench<'a> {
    /// `step` is the longest step of the simulation; around edges it takes shorter ones by itself.
    pub fn new(circuit: &'a Circuit, chip: Chip, till: f64, step: f64) -> Self {
        Bench { circuit, chip, till, step, guess: false, off: 0.0, others: vec![], most: 20 }
    }

    /// What it reads from a pin that is neither high nor low. Nobody knows, so try both.
    pub fn guess(self, high: bool) -> Self {
        Bench { guess: high, ..self }
    }

    /// Give up after so many rounds. Without this, 20.
    pub fn rounds(self, most: usize) -> Self {
        Bench { most, ..self }
    }

    /// How far its analogue inputs are off, as a share of the error that they may have: -1 to 1.
    pub fn off(self, share: f64) -> Self {
        Bench { off: share, ..self }
    }

    /// Another node on a CAN bus, right in all it does: it confirms what it hears, and says something at some moments.
    pub fn node(mut self, high: impl Into<Node>, low: impl Into<Node>, rate: f64, says: &[(f64, Frame)]) -> Self {
        self.others.push(Other { high: high.into(), low: low.into(), rate, says: says.to_vec() });
        self
    }

    /// Run it. `world` does to the board what the world does; `firmware` may return or go on for ever.
    pub fn run(self, world: impl Fn(Sim<'a>) -> Sim<'a>, firmware: impl Fn(&Mcu)) -> Result<Run<'a>, String> {
        let mut said = Said::default();
        let mut reached = vec![];
        for rounds in 1..=self.most {
            let sim =
                said.wires.iter().fold(world(Sim::new(self.circuit)), |s, (w, l)| w.lay(s, &self.chip, &l.events));
            let traces = sim.run(seconds(self.till), seconds(self.step))?;
            let (started, dies) = self.lives(&traces)?;
            let state = State {
                now: 0.0,
                looks: 0,
                traces: Some(traces),
                before: said,
                said: Said::default(),
                changed: None,
                news: false,
                speak: 0,
                began: 0.0,
                quiet: false,
                dies,
                died: None,
                unsure: vec![],
                machines: vec![],
                chip: self.chip.clone(),
                till: self.till,
                guess: self.guess,
                off: self.off,
            };
            let mcu = Mcu { state: Rc::new(RefCell::new(state)) };
            let others: Vec<_> = self.others.iter().enumerate().map(|(n, o)| can::other(&mcu, n, o)).collect();
            let ended = catch_unwind(AssertUnwindSafe(|| {
                mcu.wait_until(started);
                mcu.state.borrow_mut().looks = 0;
                firmware(&mcu);
            }));
            if let Err(why) = &ended
                && !why.is::<End>()
                && mcu.state.borrow().changed.is_none()
            {
                let text = why.downcast_ref::<String>().cloned();
                let text = text.or(why.downcast_ref::<&str>().map(|s| s.to_string()));
                let at = mcu.state.borrow().now;
                return Err(format!("the firmware panicked at {at:.6} s: {}", text.unwrap_or_default()));
            }
            // the rest of the world goes on without it
            let _ = catch_unwind(AssertUnwindSafe(|| mcu.wait_until(f64::INFINITY)));
            let mut state = mcu.state.borrow_mut();
            state.leave(f64::INFINITY);
            let Some(changed) = state.changed else {
                let heard = others.iter().map(|o| o.borrow().heard.clone()).collect();
                let traces = state.traces.take().expect("put there above");
                let unsure = std::mem::take(&mut state.unsure);
                return Ok(Run { traces, started, died: state.died, unsure, heard, rounds });
            };
            reached.push(format!("{:.7} s", changed));
            said = std::mem::take(&mut state.said);
        }
        let last = reached.split_off(reached.len().saturating_sub(5)).join(", ");
        Err(format!("{} rounds, and still something changes. The last ones were right up to {last}", self.most))
    }

    /// When the chip has its supply and its enable and has booted, and when it loses one of them.
    fn lives(&self, traces: &Traces) -> Result<(f64, Option<f64>), String> {
        let chip = &self.chip;
        let of = |n: Node, what: &str| traces.get(n).ok_or(format!("nothing in the simulation touches the {what}"));
        let (supply, enable) = (of(chip.supply, "chip's supply")?, of(chip.enable, "chip's enable")?);
        let all = || supply.points().zip(enable.points()).map(|((t, s), (_, e))| (t, s, e));
        let enough = |s: f64| s >= chip.takes.lo;
        let on = all().find(|&(_, s, e)| enough(s) && e >= chip.high * s);
        let at = on.ok_or("the chip never gets its supply and its enable")?.0;
        // (to 10 us: when it starts is not known that well anyway, and it has to be the same in each round)
        let start = ((at + chip.boots_in) * 1e5).ceil() / 1e5;
        if start >= self.till {
            return Err(format!("the chip is up at {start:.4} s, after the end"));
        }
        let off = all().find(|&(t, s, e)| t > at && (!enough(s) || e <= chip.low * s));
        match off {
            Some((t, s, _)) if t <= start => {
                Err(format!("the chip loses its supply while it starts: {s:.2} V at {t:.4} s"))
            }
            _ => Ok((start, off.map(|o| o.0))),
        }
    }
}

/// Something that the firmware or another node drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wire {
    Pin(Node),
    /// A pin's weak resistor: true is up.
    Pull(Node),
    /// A pair of a CAN bus: true pulls the lines apart, false lets go.
    Bus(Node, Node, usize),
}

impl Wire {
    fn lay<'a>(&self, sim: Sim<'a>, chip: &Chip, events: &[(f64, Option<bool>)]) -> Sim<'a> {
        let on = |level: bool| {
            let mut points = vec![(0.0, 0.0)];
            for (i, &(at, to)) in events.iter().enumerate() {
                // (two at one moment: the last one counts)
                if events.get(i + 1).is_none_or(|next| next.0 > at + EDGE) {
                    let (last, value) = (points[points.len() - 1], if to == Some(level) { 1.0 } else { 0.0 });
                    let at = at.max(last.0 + EDGE / 10.0);
                    points.extend([(at, last.1), (at + EDGE, value)]);
                }
            }
            Wave::Points(points)
        };
        match *self {
            Wire::Pin(n) => sim.switch(n, chip.supply, chip.drives, on(true)).pull(n, 0.0, chip.drives, on(false)),
            Wire::Pull(n) => sim.switch(n, chip.supply, chip.pulls, on(true)).pull(n, 0.0, chip.pulls, on(false)),
            // two resistors to 3.3 V and to ground, that make 2 V on 60 ohm
            Wire::Bus(high, low, _) => sim.pull(high, 3.3, ohms(19.5), on(true)).pull(low, 0.0, ohms(19.5), on(true)),
        }
    }
}

/// All that was driven, with the moments. Nothing: let go.
#[derive(Default)]
struct Said {
    wires: BTreeMap<Wire, Line>,
}

#[derive(Default)]
struct Line {
    events: Vec<(f64, Option<bool>)>,
    /// So many of them are held against the round before.
    checked: usize,
}

/// The end of the simulated time, thrown through firmware that never returns.
struct End;

/// Something that goes on beside the firmware: a peripheral, another node.
trait Machine {
    /// When it wants to do something next.
    fn due(&self) -> f64;
    fn go(&mut self, state: &mut State);
    /// The voltages are not to be trusted from here on, or somebody has begun to speak since.
    fn hears_news(&mut self, state: &State);
    /// Somebody has spoken and stopped.
    fn hears_silence(&mut self);
    /// Whether it dies with the chip.
    fn is_chips(&self) -> bool;
    /// Whether it says dominant just now.
    fn is_loud(&self) -> bool;
}

struct State<'a> {
    now: f64,
    looks: usize,
    traces: Option<Traces<'a>>,
    before: Said,
    said: Said,
    /// Something is different from the last round: from here on the voltages are not to be trusted.
    changed: Option<f64>,
    /// The other machines have to hear of something: that nothing is to be trusted from here on, or that somebody speaks.
    news: bool,
    /// How many hold the bus dominant, by what they say. A guess for as long as the voltages are not to be trusted.
    speak: usize,
    /// The last of them has just stopped.
    quiet: bool,
    /// When the first of them began.
    began: f64,
    /// When the chip will lose its supply, by this round's voltages, and when it did.
    dies: Option<f64>,
    died: Option<f64>,
    unsure: Vec<f64>,
    machines: Vec<Rc<RefCell<dyn Machine + 'a>>>,
    chip: Chip,
    till: f64,
    guess: bool,
    off: f64,
}

impl<'a> State<'a> {
    fn look(&mut self) {
        self.looks += 1;
        assert!(self.looks < PATIENCE, "it goes round and round without letting time pass");
    }

    fn volts(&self, node: Node) -> f64 {
        let trace = self.traces.as_ref().expect("there while it runs").get(node);
        trace.unwrap_or_else(|| panic!("it reads a pin that is joined to nothing in the simulation")).at(self.now)
    }

    /// High or low. If neither, the guess.
    fn level(&mut self, node: Node) -> bool {
        let share = self.volts(node) / self.volts(self.chip.supply);
        if share > self.chip.low && share < self.chip.high {
            self.unsure.push(self.now);
            return self.guess;
        }
        share >= self.chip.high
    }

    fn drive(&mut self, wire: Wire, to: Option<bool>) {
        let now = self.now;
        let events = &mut self.said.wires.entry(wire).or_default().events;
        if events.last().is_some_and(|e| e.0 == now) {
            events.pop();
        }
        if events.last().map_or(to.is_some(), |e| e.1 != to) {
            events.push((now, to));
        }
    }

    /// Time goes on to `next`: was all that was done until now as in the round before?
    fn leave(&mut self, next: f64) {
        if self.changed.is_some() {
            return;
        }
        let mut changed = false;
        for (wire, line) in &mut self.said.wires {
            let before = self.before.wires.get(wire).map_or(&[][..], |l| &l.events);
            while let Some(event) = line.events.get_mut(line.checked) {
                let same = |e: &(f64, Option<bool>)| e.1 == event.1 && (e.0 - event.0).abs() < SAME;
                match before.get(line.checked).filter(|e| same(e)) {
                    // to the last digit: only then the next simulation is the same up to here
                    Some(was) => event.0 = was.0,
                    None => changed = true,
                }
                line.checked += 1;
            }
            changed |= before.get(line.checked).is_some_and(|e| e.0 + SAME < next);
        }
        let mut gone = self.before.wires.iter().filter(|(w, _)| !self.said.wires.contains_key(w));
        changed |= gone.any(|(_, l)| l.events.first().is_some_and(|e| e.0 + SAME < next));
        if changed {
            self.changed = Some(self.now);
            self.news = true;
        }
    }

    /// Whether the voltages come from something of the round before that nobody has done in this one.
    fn haunted(&self) -> bool {
        self.changed.is_none()
            && self.before.wires.iter().any(|(wire, line)| {
                let done = self.said.wires.get(wire).map_or(0, |l| l.events.len());
                line.events.get(done).is_some_and(|e| e.0 < self.now)
            })
    }

    /// The first moment from now on at which what is made of the voltages of two nets is above 0.
    fn first(&self, a: Node, b: Node, what: impl Fn(f64, f64) -> f64) -> f64 {
        let mut last = (self.now, what(self.volts(a), self.volts(b)));
        if last.1 > 0.0 {
            return self.now;
        }
        let traces = self.traces.as_ref().expect("there while it runs");
        let of = |n| traces.of(n).between(self.now, f64::INFINITY);
        // (ground has one point only)
        let (a, b) = (of(a), of(b));
        for (t, v) in a.points() {
            let new = (t, what(v, b.at(t)));
            if new.1 > 0.0 {
                return last.0 + (t - last.0) * last.1 / (last.1 - new.1);
            }
            last = new;
        }
        f64::INFINITY
    }
}

/// The chip as the firmware gets it: its pins by the nets they are on.
#[derive(Clone)]
pub struct Mcu<'a> {
    state: Rc<RefCell<State<'a>>>,
}

impl<'a> Mcu<'a> {
    /// A pin that drives from now on.
    pub fn output(&self, node: impl Into<Node>, high: bool) -> Output<'a> {
        let pin = Output { mcu: self.clone(), node: node.into() };
        pin.set(high);
        pin
    }

    pub fn input(&self, node: impl Into<Node>) -> Input<'a> {
        Input { mcu: self.clone(), node: node.into() }
    }

    /// A pin with which the firmware does this and that: let go of, for now.
    pub fn pad(&self, node: impl Into<Node>) -> Pad<'a> {
        Pad { mcu: self.clone(), node: node.into() }
    }

    /// An analogue input for voltages in `range`, which may be off by so much either way.
    pub fn analog(&self, node: impl Into<Node>, range: Volts, error: Volts) -> Analog<'a> {
        Analog { mcu: self.clone(), node: node.into(), range, error }
    }

    /// The chip's CAN controller, with so many bits a second.
    pub fn can(&self, tx: impl Into<Node>, rx: impl Into<Node>, rate: f64) -> can::Port<'a> {
        can::Port::new(self, tx.into(), rx.into(), rate)
    }

    pub fn delay(&self) -> Delay<'a> {
        Delay { mcu: self.clone() }
    }

    /// Seconds since the board got its supply.
    pub fn now(&self) -> f64 {
        self.state.borrow().now
    }

    fn wait_until(&self, time: f64) {
        loop {
            let (machine, next) = {
                let state = self.state.borrow();
                let due = |m: &Rc<RefCell<dyn Machine + 'a>>| m.borrow().due();
                let first = state.machines.iter().min_by(|a, b| due(a).total_cmp(&due(b)));
                let at = first.map_or(f64::INFINITY, due);
                (first.filter(|_| at <= time).cloned(), at.min(time))
            };
            let mut state = self.state.borrow_mut();
            let end = state.dies.unwrap_or(state.till);
            let next = next.max(state.now);
            if next >= end {
                if next > state.now {
                    state.leave(end);
                    state.now = end;
                }
                if state.dies.take().is_some() {
                    state.dead();
                }
                drop(state);
                resume_unwind(Box::new(End));
            }
            if next > state.now {
                state.leave(next);
                if std::mem::take(&mut state.news) {
                    // (what they had planned came from voltages that will not come)
                    state.machines.iter().for_each(|m| m.borrow_mut().hears_news(&state));
                    continue;
                }
                (state.now, state.looks) = (next, 0);
            }
            match machine {
                Some(m) => m.borrow_mut().go(&mut state),
                None => return,
            }
            if std::mem::take(&mut state.quiet) {
                state.machines.iter().for_each(|m| m.borrow_mut().hears_silence());
            }
            if std::mem::take(&mut state.news) {
                state.machines.iter().for_each(|m| m.borrow_mut().hears_news(&state));
            }
        }
    }
}

impl State<'_> {
    /// The chip lets go of its pins, and what it did by itself stops.
    fn dead(&mut self) {
        self.died = Some(self.now);
        let pins: Vec<Wire> =
            self.said.wires.keys().copied().filter(|w| matches!(w, Wire::Pin(_) | Wire::Pull(_))).collect();
        pins.into_iter().for_each(|w| self.drive(w, None));
        self.speak -= self.machines.iter().filter(|m| m.borrow().is_chips() && m.borrow().is_loud()).count();
        self.machines.retain(|m| !m.borrow().is_chips());
    }
}

/// A pin that drives.
pub struct Output<'a> {
    mcu: Mcu<'a>,
    node: Node,
}

impl Output<'_> {
    fn set(&self, high: bool) {
        let mut state = self.mcu.state.borrow_mut();
        state.look();
        state.drive(Wire::Pin(self.node), Some(high));
    }
}

impl ErrorType for Output<'_> {
    type Error = Infallible;
}

impl OutputPin for Output<'_> {
    fn set_low(&mut self) -> Result<(), Infallible> {
        self.set(false);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        self.set(true);
        Ok(())
    }
}

/// A pin with which the firmware does this and that.
pub struct Pad<'a> {
    mcu: Mcu<'a>,
    node: Node,
}

impl Pad<'_> {
    /// Drive it. `None`: let go.
    pub fn drive(&mut self, high: Option<bool>) {
        self.on(Wire::Pin(self.node), high);
    }

    /// Pull at it with the weak resistor, up or down.
    pub fn pull(&mut self, up: Option<bool>) {
        self.on(Wire::Pull(self.node), up);
    }

    fn on(&self, wire: Wire, to: Option<bool>) {
        let mut state = self.mcu.state.borrow_mut();
        state.look();
        state.drive(wire, to);
    }

    pub fn is_high(&mut self) -> bool {
        let mut state = self.mcu.state.borrow_mut();
        state.look();
        state.level(self.node)
    }

    /// As [`Mcu::analog`].
    pub fn millivolts(&mut self, range: Volts, error: Volts) -> u16 {
        self.mcu.analog(self.node, range, error).millivolts()
    }
}

/// A pin that is read.
pub struct Input<'a> {
    mcu: Mcu<'a>,
    node: Node,
}

impl ErrorType for Input<'_> {
    type Error = Infallible;
}

impl InputPin for Input<'_> {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        let mut state = self.mcu.state.borrow_mut();
        state.look();
        Ok(state.level(self.node))
    }

    fn is_low(&mut self) -> Result<bool, Infallible> {
        self.is_high().map(|high| !high)
    }
}

/// An analogue input.
pub struct Analog<'a> {
    mcu: Mcu<'a>,
    node: Node,
    range: Volts,
    error: Volts,
}

impl Analog<'_> {
    /// What the chip gives after its calibration. `embedded_hal` has no trait for that.
    pub fn millivolts(&mut self) -> u16 {
        let mut state = self.mcu.state.borrow_mut();
        state.look();
        let seen = state.volts(self.node) + state.off * self.error.hi;
        (seen.clamp(self.range.lo, self.range.hi) * 1000.0).round() as u16
    }
}

/// Lets simulated time pass.
pub struct Delay<'a> {
    mcu: Mcu<'a>,
}

impl DelayNs for Delay<'_> {
    fn delay_ns(&mut self, ns: u32) {
        let until = self.mcu.now() + f64::from(ns) * 1e-9;
        self.mcu.wait_until(until);
    }
}
