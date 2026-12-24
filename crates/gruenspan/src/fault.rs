//! Sabotage: break a circuit in every way there is, one at a time, and see who notices.
//!
//! That tells four things for the price of one:
//!
//! - **What the requirements forgot.** A part that can go without anybody noticing is there for no reason, or for one that nobody
//!   has written down. Each is a question ([`Sabotage::questions`]), and the answer belongs into the program
//!   ([`Sabotage::because`]).
//! - **Which tests test nothing**: expectations that hold whatever is broken ([`Sabotage::idle`]).
//! - **What each fault does**, and which other parts it takes with it ([`Sabotage::effects`]).
//! - **How to find a fault** with a voltmeter, and where a test pad would help the most ([`Sabotage::guide`]).
//!
//! A fault is a pin that has come loose, or two neighbours with solder between them. All as good as the models are, and in the middle of all
//! tolerances. A loose pin lies at 0 V, as next to nothing pulls it there; a real one lies wherever it likes.
use crate::circuit::{Circuit, Node};
use crate::part::Pin;
use crate::scene::{PATIENCE, Scene, Verdict};
use crate::sim::{Sim, each};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};

/// Something that goes wrong when a board is made or gets old.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// A pin that touches nothing.
    Open(Pin),
    /// Two pins that touch each other.
    Bridge(Pin, Pin),
}

impl Fault {
    /// `bus.quiet open`, `bus.ic.gnd to vcc`.
    pub fn name(self, c: &Circuit) -> String {
        let of = |pin: Pin| c.parts().find(|p| p.pins.contains(&pin)).expect("a pin is a part's");
        match self {
            Fault::Open(a) if of(a).pins.len() == 2 => format!("{} open", of(a).path),
            Fault::Open(a) => format!("{}.{} open", of(a).path, c.field(a)),
            Fault::Bridge(a, b) if of(a).path == of(b).path && of(a).pins.len() == 2 => {
                format!("{} shorted", of(a).path)
            }
            Fault::Bridge(a, b) if of(a).path == of(b).path => {
                format!("{}.{} to {}", of(a).path, c.field(a), c.field(b))
            }
            Fault::Bridge(a, b) => format!("{}.{} to {}.{}", of(a).path, c.field(a), of(b).path, c.field(b)),
        }
    }

    fn pin(self) -> Pin {
        let (Fault::Open(a) | Fault::Bridge(a, _)) = self;
        a
    }
}

impl Circuit {
    /// What somebody may set on the finished board, each as the bridge that it is. Whoever plays only the board as it comes from the factory knows nothing of the other.
    pub fn settings(&self) -> &[Fault] {
        &self.settings
    }

    /// Each pin loose, and each two neighbours of a part joined, for the parts whose path begins with `under`. The pins of a part with two
    /// are one break. Neighbours are pads with numbers that follow each other; of a part with three pads, all.
    pub fn faults(&self, under: &str) -> Vec<Fault> {
        let mut out = vec![];
        for part in self.parts().filter(|p| p.modelled && !p.gone && p.path.starts_with(under)) {
            // a pin that is joined to nothing, and not left open on purpose, is where the block goes on to somewhere else
            let joined: Vec<_> =
                part.pins.iter().copied().filter(|p| !self.alone(*p) || !self.leaves_open(*p)).collect();
            out.extend(joined.iter().take(if part.pins.len() == 2 { 1 } else { usize::MAX }).map(|p| Fault::Open(*p)));
            let pads: BTreeMap<u32, Pin> = part
                .table
                .iter()
                .zip(&part.pins)
                .flat_map(|(info, pin)| info.pads.iter().filter_map(|p| Some((p.parse().ok()?, *pin))))
                .collect();
            let reach = if pads.len() <= 3 { 2 } else { 1 };
            let mut seen = BTreeSet::new();
            for (n, a) in &pads {
                for (_, b) in pads.range(n + 1..=n + reach) {
                    let ends = [self.root(*a), self.root(*b)];
                    let key = (ends[0].min(ends[1]), ends[0].max(ends[1]));
                    if joined.contains(a) && joined.contains(b) && ends[0] != ends[1] && seen.insert(key) {
                        out.push(Fault::Bridge(*a, *b));
                    }
                }
            }
        }
        out
    }
}

/// Something broken, and how each scene went with it.
pub struct Case {
    /// Several faults that are the same to the circuit, such as two capacitors on one supply of which either is shorted.
    pub faults: Vec<String>,
    parts: BTreeSet<String>,
    /// Empty where the model of the part takes no notice of the pin: then nobody can tell.
    pub scenes: Vec<Result<Verdict, String>>,
}

impl Case {
    /// Did any scene go wrong by it? `None`: nobody can tell.
    pub fn noticed(&self) -> Option<bool> {
        match () {
            _ if self.scenes.iter().flatten().any(|v| !v.held()) => Some(true),
            _ if self.scenes.is_empty() || self.scenes.iter().any(Result::is_err) => None,
            _ => Some(false),
        }
    }

    /// The parts it took with it.
    pub fn victims(&self) -> BTreeSet<&str> {
        self.scenes.iter().flatten().flat_map(|v| &v.dead).map(|d| d.0.as_str()).collect()
    }
}

/// What came of [`sabotage`].
pub struct Sabotage {
    pub cases: Vec<Case>,
    pub(crate) healthy: Vec<Verdict>,
    /// Each with its expectations and what they allow.
    scenes: Vec<(String, Vec<(String, String)>)>,
    nets: Vec<(Node, String)>,
    reasons: Vec<(String, String)>,
}

/// What is the same to the circuit is one: each with all of its names, and the parts that have it.
pub(crate) fn distinct(c: &Circuit, faults: &[Fault]) -> Vec<(Fault, Vec<String>, BTreeSet<String>)> {
    let mut out: Vec<(Fault, Vec<String>, BTreeSet<String>)> = vec![];
    let mut bridges: BTreeMap<(Node, Node), usize> = BTreeMap::new();
    for fault in faults {
        let part = c.parts().find(|p| p.pins.contains(&fault.pin())).expect("a pin is a part's").path.clone();
        if let Fault::Bridge(a, b) = fault {
            let (a, b) = (c.root(*a), c.root(*b));
            let at = *bridges.entry((a.min(b), a.max(b))).or_insert(out.len());
            if let Some((_, names, parts)) = out.get_mut(at) {
                names.push(fault.name(c));
                parts.insert(part);
                continue;
            }
        }
        out.push((*fault, vec![fault.name(c)], [part].into()));
    }
    out
}

/// A fault shows only if something else on the net, or on both nets, has a model that takes notice.
pub(crate) fn tells(c: &Circuit, sim: &Sim, fault: Fault) -> bool {
    let felt = |pin: Pin| {
        let part = c.parts().find(|p| p.pins.contains(&pin)).expect("a pin is a part's");
        let others = c.parts().flat_map(|p| &p.pins).filter(|p| !part.pins.contains(p) && c.joined(**p, pin));
        let ground = c.ground_net() == Some(c.root(pin));
        ground || sim.holds(pin) || others.into_iter().any(|p| sim.uses(*p))
    };
    match fault {
        Fault::Open(a) => (sim.uses(a) || sim.names(a)) && felt(a),
        Fault::Bridge(a, b) => felt(a) && felt(b),
    }
}

/// Play each scene with each fault. Without any, all have to go well: otherwise what goes wrong is the error.
pub fn sabotage(c: &Circuit, scenes: &[Scene], faults: &[Fault]) -> Result<Sabotage, String> {
    let mut healthy = vec![];
    for scene in scenes {
        let v = scene.play().map_err(|e| format!("{}: {e}", scene.name))?;
        if !v.held() {
            return Err(format!("with nothing broken, {} goes wrong: {}", scene.name, scene.tell(&v)));
        }
        healthy.push(v);
    }

    let same = distinct(c, faults).into_iter();
    let case = |(fault, names, parts)| (fault, Case { faults: names, parts, scenes: vec![] });
    let mut cases: Vec<(Fault, Case)> = same.map(case).collect();

    let mut plays = vec![];
    let mut decks = vec![];
    for (n, (fault, _)) in cases.iter().enumerate() {
        for scene in scenes {
            let fault = scene.sim.beyond_the_bench(*fault);
            if !tells(c, &scene.sim, fault) {
                continue;
            }
            let sim = scene.sim.clone().broken(fault);
            decks.push(scene.deck(&sim)?);
            plays.push((n, scene, sim));
        }
    }
    let mut done = BTreeMap::new();
    each(&decks, Some(PATIENCE), |i, result| drop(done.insert(i, plays[i].1.judge(&plays[i].2, result))));
    for ((n, ..), verdict) in plays.iter().zip(done.into_values()) {
        let case = &mut cases[*n].1;
        // (that a part suffers from its own fault is no news)
        case.scenes.push(verdict.map(|mut v| {
            v.dead.retain(|(who, _)| !case.parts.contains(who));
            v
        }));
    }
    let said = |s: &Scene| (s.name.clone(), s.expected.iter().map(|e| (e.what.clone(), e.allowed())).collect());
    Ok(Sabotage {
        cases: cases.into_iter().map(|c| c.1).collect(),
        healthy,
        scenes: scenes.iter().map(said).collect(),
        nets: c.nets().into_iter().map(|n| (n, c.title(n).to_string())).collect(),
        reasons: vec![],
    })
}

/// `converter.fast` is the part and all its faults, `converter.fast open` one of them.
fn about(fault: &str, what: &str) -> bool {
    fault.strip_prefix(what).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', ' ']))
}

impl Sabotage {
    /// The answer to a question: why it is right that nobody notices this. `what` is a fault, or a part or block for all of its.
    pub fn because(mut self, what: &str, why: &str) -> Self {
        self.reasons.push((what.into(), why.into()));
        self
    }

    fn unnoticed(&self) -> impl Iterator<Item = &str> {
        self.cases.iter().filter(|c| c.noticed() == Some(false)).flat_map(|c| &c.faults).map(String::as_str)
    }

    /// Faults that nobody notices, and nobody has said why that is right.
    pub fn questions(&self) -> Vec<&str> {
        self.unnoticed().filter(|f| !self.reasons.iter().any(|(what, _)| about(f, what))).collect()
    }

    /// Faults that nobody notices, each with the reason why that is right.
    pub fn answers(&self) -> Vec<(&str, &str)> {
        let why = |f: &str| self.reasons.iter().find(|(what, _)| about(f, what)).map(|r| r.1.as_str());
        self.unnoticed().filter_map(|f| Some((f, why(f)?))).collect()
    }

    /// Answers to questions that are not there any more: somebody does notice, or the part is gone.
    pub fn outdated(&self) -> Vec<&str> {
        let needed = |what: &str| self.unnoticed().any(|f| about(f, what));
        self.reasons.iter().map(|r| r.0.as_str()).filter(|what| !needed(what)).collect()
    }

    /// Faults of which nobody can tell what they do: the model takes no notice of the pin, or the equations have no solution.
    pub fn untold(&self) -> Vec<&str> {
        self.cases.iter().filter(|c| c.noticed().is_none()).flat_map(|c| &c.faults).map(String::as_str).collect()
    }

    /// Expectations that every fault left as they were, with their scene.
    pub fn idle(&self) -> Vec<String> {
        let mut out = vec![];
        for (s, (scene, expected)) in self.scenes.iter().enumerate() {
            for (i, (what, _)) in expected.iter().enumerate() {
                let broken = |c: &Case| matches!(c.scenes.get(s), Some(Ok(v)) if v.unmet.iter().any(|u| u.0 == i));
                if !self.cases.iter().any(broken) {
                    out.push(format!("{scene}: {what}"));
                }
            }
        }
        out
    }

    /// What each fault does, as a table in Markdown: first those that take other parts with them.
    pub fn effects(&self) -> String {
        let mut out = String::from("| Fault | What it does | Parts it takes with it |\n|---|---|---|\n");
        let mut cases: Vec<_> = self.cases.iter().filter(|c| c.noticed() == Some(true)).collect();
        cases.sort_by_key(|c| std::cmp::Reverse(c.victims().len()));
        for case in cases {
            // the same expectation in several scenes: the first one tells enough
            let mut unmet: Vec<(&str, &str)> = vec![];
            for ((_, expected), v) in self.scenes.iter().zip(&case.scenes) {
                for (i, seen) in v.iter().flat_map(|v| &v.unmet) {
                    if unmet.iter().all(|u| u.0 != expected[*i].0) {
                        unmet.push((&expected[*i].0, seen));
                    }
                }
            }
            let unmet: Vec<_> = unmet.into_iter().map(|(what, seen)| format!("{what}: {seen}")).collect();
            let victims: Vec<_> = case.victims().into_iter().collect();
            let _ = writeln!(out, "| {} | {} | {} |", case.faults.join(", "), unmet.join("; "), victims.join(", "));
        }
        out
    }

    /// How to find a fault while a scene goes on, by what it does wrong and with a voltmeter at these points: what to look at first, and
    /// where to go from each answer.
    pub fn guide(&self, c: &Circuit, scene: usize, points: &[(&str, Node)]) -> Guide {
        let points: Vec<(String, Node)> = points.iter().map(|(name, n)| (name.to_string(), c.root(*n))).collect();
        let suspects = self.suspects(scene);
        let expected = &self.scenes[scene].1;
        let seen: Vec<Vec<f64>> = (0..expected.len())
            .map(|i| suspects.iter().map(|s| f64::from(s.1.unmet.iter().all(|u| u.0 != i))).collect())
            .collect();
        let told = |all: &[(String, Node)]| {
            let volts = all.iter().map(|p| self.column(p.1, &suspects));
            step(&seen.iter().cloned().chain(volts).collect::<Vec<_>>(), (0..suspects.len()).collect())
        };
        let start = told(&points);
        let left = start.left();
        // where one more point would help the most
        let more = self.nets.iter().filter(|n| points.iter().all(|p| p.1 != n.0) && c.ground_net() != Some(n.0));
        let more = more.map(|(n, title)| {
            let all: Vec<_> = points.iter().cloned().chain([(title.clone(), *n)]).collect();
            (told(&all).left(), title.clone())
        });
        let more = more.min_by(|a, b| a.0.total_cmp(&b.0));
        Guide {
            seen: expected.len(),
            points: expected.iter().map(|e| e.0.clone()).chain(points.into_iter().map(|p| p.0)).collect(),
            names: suspects.iter().map(|(names, _)| names.join(" or ")).collect(),
            start,
            left,
            more: more.filter(|m| m.0 < left - 1e-9),
        }
    }

    /// What may be wrong, with how it goes then. The first is: nothing.
    fn suspects(&self, scene: usize) -> Vec<(Vec<String>, &Verdict)> {
        let nothing = (vec!["nothing that shows here".to_string()], &self.healthy[scene]);
        let cases = self.cases.iter().filter(|c| c.noticed() == Some(true));
        let cases = cases.filter_map(|c| Some((c.faults.clone(), c.scenes.get(scene)?.as_ref().ok()?)));
        [nothing].into_iter().chain(cases).collect()
    }

    fn column(&self, net: Node, suspects: &[(Vec<String>, &Verdict)]) -> Vec<f64> {
        let at = self.nets.iter().position(|n| n.0 == net);
        suspects.iter().map(|(_, v)| at.map_or(f64::NAN, |i| v.readings[i])).collect()
    }
}

/// How it went, the questions first.
impl fmt::Display for Sabotage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let faults: usize = self.cases.iter().map(|c| c.faults.len()).sum();
        let (untold, unnoticed) = (self.untold(), self.unnoticed().count());
        let noticed = faults - untold.len() - unnoticed;
        writeln!(f, "{faults} faults: {noticed} noticed, {unnoticed} by nobody, {} nobody can tell of", untold.len())?;
        for q in self.questions() {
            writeln!(f, "  nobody notices {q}: what is it there for?")?;
        }
        for what in self.outdated() {
            writeln!(f, "  there is a reason why nobody notices {what}, but it is noticed, or not there")?;
        }
        for what in self.idle() {
            writeln!(f, "  no fault ever breaks this: {what}")?;
        }
        Ok(())
    }
}

/// Which way to go at a measurement.
enum Step {
    /// These are left, and the points do not tell them apart.
    Left(Vec<usize>),
    Measure(usize, Vec<(f64, f64, Step)>),
}

impl Step {
    /// How many suspects are left in the end, on average over all of them.
    fn left(&self) -> f64 {
        fn squares(s: &Step) -> (usize, usize) {
            match s {
                Step::Left(all) => (all.len(), all.len() * all.len()),
                Step::Measure(_, ways) => {
                    ways.iter().map(|w| squares(&w.2)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
                }
            }
        }
        let (n, sum) = squares(self);
        sum as f64 / n.max(1) as f64
    }
}

/// Voltages closer than that are the same: 0.1 V, or 5 % for the tolerances.
fn apart(a: f64, b: f64) -> bool {
    (b - a).abs() > (0.05 * a.abs().max(b.abs())).max(0.1)
}

/// The measurement that leaves the fewest suspects on average, and so on for each of its answers.
fn step(columns: &[Vec<f64>], suspects: Vec<usize>) -> Step {
    let mut best: Option<(usize, usize, Vec<Vec<usize>>)> = None;
    for (point, column) in columns.iter().enumerate() {
        if suspects.iter().any(|s| column[*s].is_nan()) {
            continue;
        }
        let mut all = suspects.clone();
        all.sort_by(|a, b| column[*a].total_cmp(&column[*b]));
        let mut ways: Vec<Vec<usize>> = vec![];
        for s in all {
            match ways.last_mut() {
                Some(way) if !apart(column[way[way.len() - 1]], column[s]) => way.push(s),
                _ => ways.push(vec![s]),
            }
        }
        let score = ways.iter().map(|w| w.len() * w.len()).sum();
        if ways.len() > 1 && best.as_ref().is_none_or(|b| score < b.0) {
            best = Some((score, point, ways));
        }
    }
    let Some((_, point, ways)) = best else { return Step::Left(suspects) };
    let column = &columns[point];
    let ways = ways.into_iter().map(|w| (column[w[0]], column[w[w.len() - 1]], step(columns, w))).collect();
    Step::Measure(point, ways)
}

/// What to look at, where to put the voltmeter, and what is left then. As Markdown, it is a list to go down.
pub struct Guide {
    /// So many of the points are expectations, met (1) or not (0). The others are voltages.
    seen: usize,
    points: Vec<String>,
    names: Vec<String>,
    start: Step,
    /// How many suspects are left in the end, on average.
    pub left: f64,
    /// The net where one more point would help the most, and how many suspects would be left then.
    pub more: Option<(f64, String)>,
}

impl Guide {
    /// What is left when this is what there is at the points: volts, and 1 or 0 for an expectation that is met or not.
    pub fn follow(&self, found: impl Fn(&str) -> f64) -> Vec<&str> {
        let mut at = &self.start;
        while let Step::Measure(point, ways) = at {
            let v = found(&self.points[*point]);
            let off = |w: &(f64, f64, Step)| (w.0 - v).max(v - w.1).max(0.0);
            at = &ways.iter().min_by(|a, b| off(a).total_cmp(&off(b))).expect("a measurement has answers").2;
        }
        let Step::Left(all) = at else { unreachable!("the loop ends at what is left") };
        all.iter().map(|s| self.names[*s].as_str()).collect()
    }

    fn write(&self, f: &mut fmt::Formatter, at: &Step, deep: usize) -> fmt::Result {
        let indent = "  ".repeat(deep);
        match at {
            Step::Left(all) => {
                let names: Vec<_> = all.iter().map(|s| self.names[*s].as_str()).collect();
                writeln!(f, "{indent}- {}", names.join("; "))
            }
            Step::Measure(point, ways) => {
                for (lo, hi, next) in ways {
                    if *point < self.seen {
                        writeln!(
                            f,
                            "{indent}- **{}: {}**",
                            self.points[*point],
                            if *hi > 0.5 { "right" } else { "wrong" }
                        )?;
                        self.write(f, next, deep + 1)?;
                        continue;
                    }
                    let volts = if apart(*lo, *hi) || hi - lo > 0.05 {
                        format!("{lo:.1} to {hi:.1}")
                    } else {
                        format!("{:.1}", (lo + hi) / 2.0)
                    };
                    writeln!(f, "{indent}- **{} has {} V**", self.points[*point], volts.replace("-0.0", "0.0"))?;
                    self.write(f, next, deep + 1)?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for Guide {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.write(f, &self.start, 0)
    }
}
