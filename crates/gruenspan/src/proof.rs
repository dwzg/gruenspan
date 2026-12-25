//! The test before it leaves the house: what to do to a finished board from outside, so that a fault shows that nobody would notice.
//!
//! A board that works may have a guard that is broken, and whoever switches it on once to see its light will not find out. A [`Bench`] is somebody with a supply, a few resistors, a wire and a meter, and with the points that they reach. [`Bench::search`]
//! goes through all that can be done with these, leaves out what a good board does not stand, and keeps the fewest [tests](Test) that show the most faults.
use crate::circuit::{Circuit, Node};
use crate::fault::{Fault, tells};
use crate::quantity::{amps, ohms, seconds, volts};
use crate::scene::PATIENCE;
use crate::sim::{Columns, Corner, Sim, Traces, Wave, each, stands};
use std::collections::BTreeSet;
use std::fmt;

/// Somebody at a table with a finished board.
pub struct Bench<'a> {
    circuit: &'a Circuit,
    /// What they reach, and what it is called. The supply's other clip is at ground.
    points: Vec<(String, Node)>,
    /// What the supply can be set to. Below 0 it is clipped on the other way round.
    pub volts: Vec<f64>,
    /// What there is to put in series with it, in ohm.
    pub behind: Vec<f64>,
    /// So long after it is switched on they read, in seconds, give or take a tenth.
    pub after: f64,
}

/// One thing that is done: the supply at a point, and two points joined with a wire or not. Points go by their number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doing {
    pub at: usize,
    pub volts: f64,
    pub behind: f64,
    pub joined: Option<(usize, usize)>,
}

/// Something to do, and between what each reading has to lie: what the supply gives, in ampere, and the voltage at each point.
#[derive(Clone, Debug)]
pub struct Test {
    pub doing: Doing,
    pub allowed: Vec<Between>,
}

/// How a board does in a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// As a good one.
    Fits,
    /// Something is beyond its limits, and no more than that.
    Off,
    /// So far beyond that it does not hang on how good the models are: see [`CLEAR`].
    FarOff,
}

/// So far beyond its limit a reading is clear, whatever a diode has at some nanoampere, of which no datasheet speaks: volts, amperes, and of a current this share of its limit.
pub const CLEAR: (f64, f64, f64) = (0.25, 5e-6, 0.5);

/// What a search came to.
pub struct Found {
    pub tests: Vec<Test>,
    /// For each test the numbers of the faults that it shows.
    pub shows: Vec<BTreeSet<usize>>,
    /// The numbers of those that nothing shows.
    pub hidden: Vec<usize>,
    /// How many things to do there were, and how many of them a good board stands.
    pub tried: (usize, usize),
}

/// A wire with its clips.
const WIRE: f64 = 0.1;
/// What the meter has inside when it measures volts.
const METER: f64 = 10e6;
/// It is so far off, as a share, and so many ampere or volts more.
const OFF: (f64, f64, f64) = (0.01, 1e-6, 1e-3);
/// What the limits leave on each side, as a share of what lies between the good boards.
const SPARE: f64 = 0.1;

impl<'a> Bench<'a> {
    pub fn new(circuit: &'a Circuit, volts: &[f64], behind: &[f64], after: f64) -> Self {
        Bench { circuit, points: vec![], volts: volts.to_vec(), behind: behind.to_vec(), after }
    }

    /// Something that they reach.
    pub fn reaches(mut self, what: &str, node: impl Into<Node>) -> Self {
        self.points.push((what.into(), node.into()));
        self
    }

    /// The number of a point.
    pub fn point(&self, what: &str) -> Option<usize> {
        self.points.iter().position(|p| p.0 == what)
    }

    /// What a point is called.
    pub fn name(&self, point: usize) -> &str {
        &self.points[point].0
    }

    fn grounded(&self, point: usize) -> bool {
        self.circuit.ground_net().is_some_and(|g| self.circuit.joined(g, self.points[point].1))
    }

    /// Is it the same to the circuit?
    fn same(&self, a: usize, b: usize) -> bool {
        self.circuit.joined(self.points[a].1, self.points[b].1)
    }

    /// Each point once, whatever it is called.
    fn distinct(&self) -> Vec<usize> {
        (0..self.points.len()).filter(|i| (0..*i).all(|j| !self.same(*i, j))).collect()
    }

    /// Each two of them.
    fn pairs(&self) -> impl Iterator<Item = (usize, usize)> {
        let points = self.distinct();
        (1..points.len()).flat_map(move |b| (0..b).map(|a| (points[a], points[b])).collect::<Vec<_>>())
    }

    /// All that can be done with nothing joined.
    pub fn doings(&self) -> Vec<Doing> {
        let mut out = vec![];
        for at in self.distinct().into_iter().filter(|p| !self.grounded(*p)) {
            for &volts in &self.volts {
                out.extend(self.behind.iter().map(|&behind| Doing { at, volts, behind, joined: None }));
            }
        }
        out
    }

    fn sim(&self, doing: &Doing) -> Sim<'a> {
        let up = Wave::Points(vec![(0.0, 0.0), (1e-3, 0.0), (2e-3, doing.volts)]);
        let sim = Sim::new(self.circuit).drive_through(self.points[doing.at].1, up, Wave::Steady(doing.behind + WIRE));
        let mut met: Vec<usize> = vec![];
        let sim = (0..self.points.len()).fold(sim, |sim, p| {
            if self.grounded(p) || met.iter().any(|m| self.same(*m, p)) {
                return sim;
            }
            met.push(p);
            sim.load(self.points[p].1, ohms(METER))
        });
        match doing.joined {
            Some((a, b)) => sim.across(self.points[a].1, self.points[b].1, ohms(WIRE)),
            None => sim,
        }
    }

    /// Play these, and hand each result to `take` with its number.
    fn play(&self, all: &[Sim<'a>], mut take: impl FnMut(usize, Result<Traces<'a>, String>)) -> Result<(), String> {
        let long = 1.1 * self.after;
        let decks: Result<Vec<_>, String> =
            all.iter().map(|s| Ok((s.deck(seconds(long), seconds(long / 300.0))?, long))).collect();
        each(&decks?, Some(PATIENCE), |i, result: Result<Columns, String>| take(i, all[i].traces(result)));
        Ok(())
    }

    /// What they read: the lowest and the highest while the time is about right.
    fn read(&self, doing: &Doing, t: &Traces) -> Vec<Between> {
        let (from, till) = (0.9 * self.after, 1.1 * self.after);
        let (lo, hi) = t.of(self.points[doing.at].1).between(from, till).range();
        let ohm = doing.behind + WIRE;
        let gives = ((doing.volts - hi) / ohm, (doing.volts - lo) / ohm);
        let volts = self.points.iter().map(|p| match self.circuit.ground_net() {
            Some(g) if self.circuit.joined(g, p.1) => (0.0, 0.0),
            _ => t.of(p.1).between(from, till).range(),
        });
        [gives].into_iter().chain(volts).collect()
    }

    /// What a good board does not stand of each of these, with all values in the middle, at their lowest and at their highest.
    pub fn hurts(&self, doings: &[Doing]) -> Result<Vec<Option<String>>, String> {
        let corners = [Corner::Middle, Corner::Lows, Corner::Highs];
        let sims: Vec<_> = doings.iter().flat_map(|d| corners.map(|corner| self.sim(d).at(corner).metered())).collect();
        let mut out = vec![None; doings.len()];
        self.play(&sims, |i, t| {
            let told = match t {
                Err(e) => Some(format!("nobody can tell: {}", e.lines().next().unwrap_or_default())),
                Ok(t) => {
                    let report = stands(std::slice::from_ref(&t), (0.9 * self.after, 1.1 * self.after));
                    report.failed().next().map(|c| format!("{} {}", c.path, c.text))
                }
            };
            let out = &mut out[i / corners.len()];
            *out = out.take().or(told);
        })?;
        Ok(out)
    }

    /// The limits for each of these, from good boards with these tolerances. `None` where the equations of one of them have no solution.
    pub fn limits(&self, doings: &[Doing], good: &[Corner]) -> Result<Vec<Option<Test>>, String> {
        let sims: Vec<_> = doings.iter().flat_map(|d| good.iter().map(|corner| self.sim(d).at(*corner))).collect();
        let nothing = (f64::INFINITY, f64::NEG_INFINITY);
        let mut out = vec![Some(vec![nothing; self.points.len() + 1]); doings.len()];
        self.play(&sims, |i, t| {
            let d = i / good.len();
            match t {
                Err(_) => out[d] = None,
                Ok(t) => {
                    for (all, one) in out[d].iter_mut().flatten().zip(self.read(&doings[d], &t)) {
                        *all = (all.0.min(one.0), all.1.max(one.1));
                    }
                }
            }
        })?;
        let widen = |(i, (lo, hi)): (usize, (f64, f64))| {
            let off = |x: f64| OFF.0 * x.abs() + if i == 0 { OFF.1 } else { OFF.2 };
            let spare = SPARE * (hi - lo);
            (lo - spare - off(lo), hi + spare + off(hi))
        };
        let test = |(doing, seen): (&Doing, Option<Vec<_>>)| {
            Some(Test { doing: *doing, allowed: seen?.into_iter().enumerate().map(widen).collect() })
        };
        Ok(doings.iter().zip(out).map(test).collect())
    }

    /// For each of these boards (what is broken, and its tolerances) and each test: how does it read? `None` where nobody can tell.
    pub fn reads(&self, tests: &[Test], boards: &[(Option<Fault>, Corner)]) -> Result<Vec<Vec<Option<Reads>>>, String> {
        let (mut sims, mut whose) = (vec![], vec![]);
        for (b, (fault, corner)) in boards.iter().enumerate() {
            for (n, test) in tests.iter().enumerate() {
                let sim = self.sim(&test.doing).at(*corner);
                let sim = match fault.map(|f| sim.beyond_the_bench(f)) {
                    None => sim,
                    Some(fault) if tells(self.circuit, &sim, fault) => sim.broken(fault),
                    Some(_) => continue,
                };
                sims.push(sim);
                whose.push((b, n));
            }
        }
        let mut out = vec![vec![None; tests.len()]; boards.len()];
        self.play(&sims, |i, t| {
            let (b, n) = whose[i];
            out[b][n] = t.ok().map(|t| {
                let read = self.read(&tests[n].doing, &t);
                let far = |(i, (r, a)): (usize, (&Between, &Between))| {
                    let beyond = (a.0 - r.1).max(r.0 - a.1);
                    let clear = if i == 0 { CLEAR.1.max(CLEAR.2 * a.0.abs().max(a.1.abs())) } else { CLEAR.0 };
                    if beyond > clear { 2 } else { u8::from(beyond > 0.0) }
                };
                match read.iter().zip(&tests[n].allowed).enumerate().map(far).max() {
                    Some(2) => Reads::FarOff,
                    Some(1) => Reads::Off,
                    _ => Reads::Fits,
                }
            });
        })?;
        Ok(out)
    }

    /// The fewest tests that show the most of these faults. What a good board does not stand is out.
    ///
    /// First all that can be done without a wire. Then each two points are joined in what has shown something: that brings two tests into one, or shows what was hidden. All that can be done with a wire would be too much on a board with ten points.
    ///
    /// `boards`: so many good ones make the limits, and so many with each fault have to be found, all of them and clearly.
    pub fn search(&self, faults: &[Fault], boards: (u32, u32)) -> Result<Found, String> {
        let all = self.doings();
        let (stood, first) = self.hopeful(faults, &all)?;
        let mut bases: Vec<Doing> = vec![];
        for (n, (_, shows)) in first.iter().enumerate() {
            if first[..n].iter().all(|f| f.1 != *shows) {
                bases.extend(spread(first.iter().filter(|f| f.1 == *shows).map(|f| f.0).collect()));
            }
        }
        if bases.is_empty() {
            bases = spread(all.clone());
        }
        let wired: Vec<_> = bases.iter().flat_map(|d| self.pairs().map(|p| Doing { joined: Some(p), ..*d })).collect();
        let (stood_wired, second) = self.hopeful(faults, &wired)?;
        let candidates = self.sure(faults, [first, second].concat(), boards)?;
        let shown: BTreeSet<usize> = candidates.iter().flat_map(|c| &c.1).copied().collect();
        let chosen = fewest(&candidates.iter().map(|c| c.1.clone()).collect::<Vec<_>>());
        let (tests, shows) = chosen.into_iter().map(|n| candidates[n].clone()).unzip();
        let hidden = (0..faults.len()).filter(|f| !shown.contains(f)).collect();
        Ok(Found { tests, shows, hidden, tried: (all.len() + wired.len(), stood + stood_wired) })
    }

    /// How many of these a good board stands, and those that seem to show something, by a look at a few boards.
    fn hopeful(&self, faults: &[Fault], all: &[Doing]) -> Result<(usize, Vec<Shows>), String> {
        let stood = all.iter().zip(self.hurts(all)?).filter(|(_, hurts)| hurts.is_none());
        let stood: Vec<_> = stood.map(|d| *d.0).collect();
        let tests: Vec<_> = self.limits(&stood, &Corner::all(4))?.into_iter().flatten().collect();
        let broken: Vec<_> = faults.iter().map(|f| (Some(*f), Corner::Middle)).collect();
        let read = self.reads(&tests, &broken)?;
        let shows = |n: usize| (0..faults.len()).filter(|f| read[*f][n] == Some(Reads::FarOff)).collect();
        let out = (0..tests.len()).map(|n| (tests[n].doing, shows(n))).filter(|t: &Shows| !t.1.is_empty());
        Ok((stood.len(), out.collect()))
    }

    /// Of these the ones that are worth it, with limits from many good boards, and only what they show of each broken one.
    fn sure(
        &self,
        faults: &[Fault],
        mut hopeful: Vec<Shows>,
        boards: (u32, u32),
    ) -> Result<Vec<(Test, BTreeSet<usize>)>, String> {
        // of those that promise the same a few are enough, from the gentlest to the roughest. In the end the gentlest stays
        let mut kept: Vec<Shows> = vec![];
        while let Some((_, set)) = hopeful.first().cloned() {
            let (mut same, rest) = hopeful.into_iter().partition::<Vec<_>, _>(|h| h.1 == set);
            // (no wire where it does nothing)
            if same.iter().any(|h| h.0.joined.is_none()) {
                same.retain(|h| h.0.joined.is_none());
            }
            kept.extend(spread(same.into_iter().map(|h| h.0).collect()).into_iter().map(|d| (d, set.clone())));
            hopeful = rest;
        }
        kept.sort_by(|a, b| hard(&a.0).total_cmp(&hard(&b.0)));
        let doings: Vec<_> = kept.iter().map(|k| k.0).collect();
        let tests = self.limits(&doings, &Corner::all(boards.0))?;
        let mut out = vec![];
        for (test, (_, shows)) in tests.into_iter().zip(kept) {
            let Some(test) = test else { continue };
            let all =
                |f: &usize| (0..boards.1).map(|i| (Some(faults[*f]), Corner::Mixed(1000 + i))).collect::<Vec<_>>();
            let found: Vec<bool> = {
                let asked: Vec<_> = shows.iter().flat_map(all).collect();
                self.reads(std::slice::from_ref(&test), &asked)?.iter().map(|f| f[0] == Some(Reads::FarOff)).collect()
            };
            let each = found.chunks(boards.1 as usize);
            let shows: BTreeSet<_> =
                shows.into_iter().zip(each).filter(|(_, f)| f.iter().all(|x| *x)).map(|s| s.0).collect();
            if !shows.is_empty() {
                out.push((test, shows));
            }
        }
        Ok(out)
    }

    /// What is done, in words.
    pub fn tell(&self, doing: &Doing) -> String {
        let name = |p| self.name(p);
        let joined = doing.joined.map_or(String::new(), |(a, b)| format!(", with {} and {} joined", name(a), name(b)));
        format!("{} behind {} at {}{joined}", volts(doing.volts), ohms(doing.behind), name(doing.at))
    }

    /// A test in words: what is done, and what may be read.
    pub fn says(&self, test: &Test) -> String {
        let gives = amps(test.allowed[0].0).to(test.allowed[0].1);
        let read = self.points.iter().zip(&test.allowed[1..]).enumerate();
        let read = read.filter(|(p, _)| !self.grounded(*p) && (0..*p).all(|q| !self.same(q, *p)));
        let read: Vec<_> = read.map(|(_, ((what, _), (lo, hi)))| format!("{what} {}", volts(*lo).to(*hi))).collect();
        format!("{}: it gives {gives}; {}", self.tell(&test.doing), read.join(", "))
    }
}

/// The lowest and the highest.
pub type Between = (f64, f64);

/// What is done, and the numbers of the faults that it shows.
type Shows = (Doing, BTreeSet<usize>);

/// How rough it is.
fn hard(d: &Doing) -> f64 {
    (d.volts / (d.behind + 100.0)).abs()
}

/// Eight of them, from the gentlest to the roughest.
fn spread(mut all: Vec<Doing>) -> Vec<Doing> {
    all.sort_by(|a, b| hard(a).total_cmp(&hard(b)));
    let step = (all.len().max(1) - 1) as f64 / 7.0;
    let mut at: Vec<_> = (0..8).map(|i| (f64::from(i) * step).round() as usize).collect();
    at.dedup();
    at.into_iter().filter_map(|i| all.get(i).copied()).collect()
}

/// The smallest choice of sets that has all that is in any of them. Up to four are tried in every way, and beyond that the largest first.
fn fewest(sets: &[BTreeSet<usize>]) -> Vec<usize> {
    let all: BTreeSet<usize> = sets.iter().flatten().copied().collect();
    // (what another one shows as well is no choice. Of two alike the first stays)
    let beaten =
        |i: usize| (0..sets.len()).any(|j| i != j && sets[j].is_superset(&sets[i]) && (sets[j] != sets[i] || j < i));
    let left: Vec<usize> = (0..sets.len()).filter(|i| !beaten(*i)).collect();
    fn choose(sets: &[BTreeSet<usize>], from: &[usize], many: usize, missing: &BTreeSet<usize>) -> Option<Vec<usize>> {
        if missing.is_empty() {
            return Some(vec![]);
        }
        let needed = missing.first()?;
        if many == 0 {
            return None;
        }
        from.iter().filter(|i| sets[**i].contains(needed)).find_map(|i| {
            let rest = choose(sets, from, many - 1, &(missing - &sets[*i]))?;
            Some([vec![*i], rest].concat())
        })
    }
    if let Some(found) = (0..=4).find_map(|many| choose(sets, &left, many, &all)) {
        return found;
    }
    let (mut missing, mut out) = (all, vec![]);
    while let Some(best) = left.iter().max_by_key(|i| (sets[**i].intersection(&missing).count(), usize::MAX - **i)) {
        if missing.is_empty() {
            break;
        }
        missing = &missing - &sets[*best];
        out.push(*best);
    }
    out
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (all, stood) = self.tried;
        write!(f, "{} tests, from {all} things to do of which a good board stands {stood}", self.tests.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fewest_are_not_always_the_largest() {
        let sets: Vec<BTreeSet<usize>> = [vec![1, 2, 3, 4], vec![1, 2, 5], vec![3, 4, 6], vec![5], vec![6]]
            .into_iter()
            .map(|s| s.into_iter().collect())
            .collect();
        assert_eq!(fewest(&sets), [1, 2]);
        assert!(fewest(&[]).is_empty());
    }
}
