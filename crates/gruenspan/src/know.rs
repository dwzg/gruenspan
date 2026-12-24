//! What a device can find out about itself, from inside and by its own pins.
//!
//! Whoever repairs a board has a voltmeter and a [`Guide`](crate::fault::Guide). The chip on it has only its pins, but it can do something a voltmeter
//! cannot: pull at one of them and look what the others do. Nobody writes that test here. [`Insider::learn`] lets the chip do all it can
//! with its pins, one thing after the other, on the whole board and on each that has something broken, in each situation it may be in and with the values
//! at the ends of their tolerances. Then it keeps the few readings that tell the most apart.
//!
//! What comes of that is [`Knowledge`]: for each fault, between what each reading lies. To ask it is to cross out all that does not fit. If
//! nothing is left, something is wrong that nobody has thought of, and it says so.
use crate::circuit::{Circuit, Node};
use crate::fault::Fault;
use crate::part::Pin;
use crate::quantity::{Ohms, Volts};
use crate::scene::PATIENCE;
use crate::sim::{Corner, Sim, Traces, Wave, each};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// What a chip does with a pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// With its weak resistors.
    PullUp,
    PullDown,
    /// With all it has.
    High,
    Low,
}

impl Act {
    pub const ALL: [Act; 4] = [Act::PullUp, Act::PullDown, Act::High, Act::Low];
}

/// The chip, as far as its pins go.
#[derive(Clone, Copy, Debug)]
pub struct Chip {
    pub supply: Pin,
    pub pulls: Ohms,
    pub drives: Ohms,
    /// Shares of its supply: from here up it sees a high, from there down a low. Between them nobody knows.
    pub high: f64,
    pub low: f64,
}

struct Hand {
    name: String,
    pin: Pin,
    /// What it can measure there, and how far that may be off.
    measures: Option<(Volts, Volts)>,
}

/// One thing the chip does: nothing, or an act at one of its pins for so many seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// The number of the pin among those it was given.
    pub act: Option<(usize, Act)>,
    pub long: f64,
}

struct Situation<'a> {
    name: String,
    sims: Vec<Sim<'a>>,
}

/// A chip that looks at the board it sits on.
pub struct Insider<'a> {
    circuit: &'a Circuit,
    chip: Chip,
    hands: Vec<Hand>,
    steps: Vec<Step>,
    situations: Vec<Situation<'a>>,
    runs: Box<dyn Fn(&Traces, f64, f64) -> bool + 'a>,
    /// When it begins, and how long it leaves all alone after each act.
    from: f64,
    rest: f64,
}

/// Between what a reading lies: mV, or 0 and 1 for a low and a high.
type Range = (i32, i32);

/// How it looks from inside with one thing broken, in one situation.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// 0: nothing is broken.
    pub fault: usize,
    pub situation: usize,
    pub ranges: Vec<Range>,
}

/// What a device knows of itself.
pub struct Knowledge {
    /// The first is: nothing. Several names are the same to the circuit.
    pub faults: Vec<Vec<String>>,
    pub situations: Vec<String>,
    pub hands: Vec<String>,
    /// What it does.
    pub steps: Vec<Step>,
    /// What it looks at: at the end of which step, and at which pin.
    pub readings: Vec<(usize, usize)>,
    pub looks: Vec<Look>,
    /// In so many of its situations the program does not run with this fault.
    pub silent: Vec<usize>,
}

/// What it makes of its readings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// This looks like a board with nothing broken. Some faults do too.
    Nothing,
    /// One of these is broken, by their numbers.
    OneOf(Vec<usize>),
    /// Something is wrong, and it is nothing that anybody has thought of.
    Unknown,
}

impl<'a> Insider<'a> {
    /// `from`: so many seconds after the board gets its supply the chip begins. `runs` tells whether its program runs, between two moments.
    pub fn new(circuit: &'a Circuit, chip: Chip, from: f64, runs: impl Fn(&Traces, f64, f64) -> bool + 'a) -> Self {
        let steps = vec![Step { act: None, long: 1e-3 }];
        Insider { circuit, chip, hands: vec![], steps, situations: vec![], runs: Box::new(runs), from, rest: 1e-3 }
    }

    /// A pin at which it may pull either way, for so long, and see a high or a low.
    pub fn pin(self, name: &str, pin: Pin, long: f64) -> Self {
        self.hand(name, pin, None, long)
    }

    /// One at which it can measure as well.
    pub fn analog(self, name: &str, pin: Pin, range: Volts, error: Volts, long: f64) -> Self {
        self.hand(name, pin, Some((range, error)), long)
    }

    fn hand(mut self, name: &str, pin: Pin, measures: Option<(Volts, Volts)>, long: f64) -> Self {
        self.hands.push(Hand { name: name.into(), pin, measures });
        let n = self.hands.len() - 1;
        self.steps.extend([Act::PullDown, Act::PullUp].map(|act| Step { act: Some((n, act)), long }));
        self
    }

    /// It may drive this one of its pins too: where nothing is broken, that must harm nobody.
    pub fn drives(mut self, name: &str, act: Act, long: f64) -> Self {
        let n = self.hands.iter().position(|h| h.name == name).expect("a pin that it was given before");
        self.steps.push(Step { act: Some((n, act)), long });
        self
    }

    /// Something that may be so or otherwise around the board, and that it does not know. Several benches for the same: what lies between them
    /// belongs to it too.
    pub fn situation(mut self, name: &str, sims: Vec<Sim<'a>>) -> Self {
        self.situations.push(Situation { name: name.into(), sims });
        self
    }

    /// The bench with all that these steps do, the moments at which it looks, and the end.
    fn bench(&self, sim: &Sim<'a>, steps: &[Step]) -> (Sim<'a>, Vec<f64>, f64) {
        const EDGE: f64 = 1e-8;
        let (mut at, mut looks) = (self.from, vec![]);
        let mut waves: BTreeMap<(usize, Act), Vec<(f64, f64)>> = BTreeMap::new();
        for step in steps {
            let till = at + step.long;
            if let Some(what) = step.act {
                let wave = waves.entry(what).or_insert_with(|| vec![(0.0, 0.0)]);
                wave.extend([(at, 0.0), (at + EDGE, 1.0), (till, 1.0), (till + EDGE, 0.0)]);
            }
            looks.push(till - EDGE);
            at = till + if step.act.is_some() { self.rest } else { EDGE };
        }
        let mut sim = sim.clone();
        for ((hand, act), wave) in waves {
            let (pin, wave) = (self.hands[hand].pin, Wave::Points(wave));
            sim = match act {
                Act::PullUp => sim.switch(pin, self.chip.supply, self.chip.pulls, wave),
                Act::PullDown => sim.pull(pin, 0.0, self.chip.pulls, wave),
                Act::High => sim.switch(pin, self.chip.supply, self.chip.drives, wave),
                Act::Low => sim.pull(pin, 0.0, self.chip.drives, wave),
            };
        }
        (sim, looks, at)
    }

    /// What it sees at these moments, at each pin. `None`: the program does not run.
    fn sees(&self, t: &Traces, looks: &[f64], end: f64) -> Option<Vec<Range>> {
        if !(self.runs)(t, self.from, end) {
            return None;
        }
        let mut out = vec![];
        for at in looks {
            let supply = t.get(self.chip.supply)?.at(*at);
            for hand in &self.hands {
                let v = t.get(hand.pin).map_or(0.0, |w| w.at(*at));
                out.push(match hand.measures {
                    Some((range, error)) => {
                        let mv = |v: f64| (v.clamp(range.lo, range.hi) * 1000.0).round() as i32;
                        (mv(v + error.lo), mv(v + error.hi))
                    }
                    None if v >= self.chip.high * supply => (1, 1),
                    None if v <= self.chip.low * supply => (0, 0),
                    None => (0, 1),
                });
            }
        }
        Some(out)
    }

    /// Each of these faults on each of these benches: what the chip sees.
    #[allow(clippy::type_complexity)]
    fn play(
        &self,
        steps: &[Step],
        all: &[(Option<Fault>, &Sim<'a>, Corner)],
    ) -> Result<Vec<Option<Vec<Range>>>, String> {
        let mut sims = vec![];
        let mut decks = vec![];
        for (fault, sim, corner) in all {
            let (sim, looks, end) = self.bench(sim, steps);
            let sim = sim.at(*corner);
            let sim = match fault {
                Some(f) => {
                    let f = sim.beyond_the_bench(*f);
                    sim.broken(f)
                }
                None => sim,
            };
            decks.push((sim.deck(crate::seconds(end), crate::seconds(end / 300.0))?, end));
            sims.push((sim, looks, end));
        }
        let mut done = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            // (what cannot be solved nobody can tell of: as if it did not run)
            let (sim, looks, end) = &sims[i];
            done.insert(i, sim.traces(result).ok().and_then(|t| self.sees(&t, looks, *end)));
        });
        Ok(done.into_values().collect())
    }

    /// Faults that are the same to the circuit, once each. The first is none.
    fn different(&self, faults: &[Fault]) -> Vec<(Option<Fault>, Vec<String>)> {
        let c = self.circuit;
        let mut out: Vec<(Option<Fault>, Vec<String>)> = vec![(None, vec!["nothing".into()])];
        let mut bridges: BTreeMap<(Node, Node), usize> = BTreeMap::new();
        for fault in faults {
            if let Fault::Bridge(a, b) = fault {
                let (a, b) = (c.root(*a), c.root(*b));
                let at = *bridges.entry((a.min(b), a.max(b))).or_insert(out.len());
                if let Some(same) = out.get_mut(at) {
                    same.1.push(fault.name(c));
                    continue;
                }
            }
            out.push((Some(*fault), vec![fault.name(c)]));
        }
        out
    }

    fn look(
        &self,
        steps: &[Step],
        faults: &[Option<Fault>],
        corners: &[Corner],
    ) -> Result<(Vec<Look>, Vec<usize>), String> {
        let mut all = vec![];
        let mut whose = vec![];
        for (n, fault) in faults.iter().enumerate() {
            for (s, situation) in self.situations.iter().enumerate() {
                for sim in &situation.sims {
                    all.extend(corners.iter().map(|corner| (*fault, sim, *corner)));
                    whose.extend(corners.iter().map(|_| (n, s)));
                }
            }
        }
        let mut looks: BTreeMap<(usize, usize), Vec<Range>> = BTreeMap::new();
        for (who, seen) in whose.into_iter().zip(self.play(steps, &all)?) {
            let Some(seen) = seen else { continue };
            let look = looks.entry(who).or_insert_with(|| seen.clone());
            look.iter_mut().zip(seen).for_each(|(a, b)| *a = (a.0.min(b.0), a.1.max(b.1)));
        }
        let runs = |n: usize| looks.keys().filter(|k| k.0 == n).count();
        let silent = (0..faults.len()).map(|n| self.situations.len() - runs(n)).collect();
        let looks = looks.into_iter().map(|((fault, situation), ranges)| Look { fault, situation, ranges });
        Ok((looks.collect(), silent))
    }

    /// Do everything on every board, and keep what tells the most apart. More corners make it surer and take longer.
    pub fn learn(&self, faults: &[Fault], corners: &[Corner]) -> Result<Knowledge, String> {
        let all = self.different(faults);
        let broken: Vec<_> = all.iter().map(|f| f.0).collect();
        let (looks, _) = self.look(&self.steps, &broken, &corners[..corners.len().min(2)])?;
        let healthy = looks.iter().filter(|l| l.fault == 0).count();
        if healthy < self.situations.len() {
            return Err("with nothing broken the program does not run everywhere".into());
        }
        let chosen = self.choose(&looks);
        // only what it needs, and once more with that alone: what a pin was pulled to before may still be there
        let steps: BTreeSet<usize> = chosen.iter().map(|r| r / self.hands.len()).collect();
        let steps: Vec<usize> = steps.into_iter().collect();
        let place = |r: usize| {
            let step = steps.iter().position(|s| *s == r / self.hands.len()).expect("one of them");
            (step, r % self.hands.len())
        };
        let readings: Vec<(usize, usize)> = chosen.iter().map(|r| place(*r)).collect();
        let steps: Vec<Step> = steps.iter().map(|s| self.steps[*s]).collect();
        let (looks, silent) = self.look(&steps, &broken, corners)?;
        let looks = looks
            .into_iter()
            .map(|l| Look {
                ranges: readings.iter().map(|(s, h)| self.wider(l.ranges[s * self.hands.len() + h], *h)).collect(),
                ..l
            })
            .collect();
        Ok(Knowledge {
            faults: all.into_iter().map(|f| f.1).collect(),
            situations: self.situations.iter().map(|s| s.name.clone()).collect(),
            hands: self.hands.iter().map(|h| h.name.clone()).collect(),
            steps,
            readings,
            looks,
            silent,
        })
    }

    /// A few corners are not all there are.
    fn wider(&self, r: Range, hand: usize) -> Range {
        if self.hands[hand].measures.is_none() {
            return r;
        }
        let more = |v: i32| 5 + v / 50;
        (r.0 - more(r.0), r.1 + more(r.1))
    }

    /// One reading after the other, each time the one that tells the most apart of what is not yet.
    fn choose(&self, looks: &[Look]) -> Vec<usize> {
        let count = looks.first().map_or(0, |l| l.ranges.len());
        let wide: Vec<Vec<Range>> = looks
            .iter()
            .map(|l| l.ranges.iter().enumerate().map(|(i, r)| self.wider(*r, i % self.hands.len())).collect())
            .collect();
        // each two that are not the same fault. That something is broken at all is worth more than what
        let mut pairs: Vec<(usize, usize, u64)> = vec![];
        for (i, a) in looks.iter().enumerate() {
            for (j, b) in looks.iter().enumerate().skip(i + 1).filter(|(_, b)| b.fault != a.fault) {
                pairs.push((i, j, if a.fault == 0 { looks.len() as u64 } else { 1 }));
                let _ = b;
            }
        }
        let mut chosen = vec![];
        loop {
            let apart = |r: usize, i: usize, j: usize| wide[i][r].1 < wide[j][r].0 || wide[j][r].1 < wide[i][r].0;
            let worth = |r: usize| pairs.iter().filter(|(i, j, _)| apart(r, *i, *j)).map(|p| p.2).sum::<u64>();
            let best = (0..count).map(|r| (worth(r), std::cmp::Reverse(r))).max();
            let Some((1.., std::cmp::Reverse(r))) = best else { break };
            pairs.retain(|(i, j, _)| !apart(r, *i, *j));
            chosen.push(r);
        }
        chosen
    }

    /// Break something on benches that it has not learned from, and let it say what it is. For each: the number of the fault, what the chip read,
    /// or `None` if its program did not run. Where nobody knows whether a pin is high or low, `guess` says.
    pub fn ask(
        &self,
        known: &Knowledge,
        all: &[(Option<Fault>, Sim<'a>, Corner)],
        guess: bool,
    ) -> Result<Vec<Option<Vec<i32>>>, String> {
        let all: Vec<_> = all.iter().map(|(f, s, c)| (*f, s, *c)).collect();
        let one = |r: Range| {
            if r == (0, 1) {
                i32::from(guess)
            } else if guess {
                r.1
            } else {
                r.0
            }
        };
        let read = |seen: Vec<Range>| known.readings.iter().map(|(s, h)| one(seen[s * self.hands.len() + h])).collect();
        Ok(self.play(&known.steps, &all)?.into_iter().map(|seen| seen.map(read)).collect())
    }
}

impl Knowledge {
    /// What fits these readings, one for each of [`Knowledge::readings`]. `told`: somebody outside knows in which situations it may be.
    pub fn found(&self, read: &[i32], told: impl Fn(usize) -> bool) -> Found {
        let fits = |l: &&Look| told(l.situation) && l.ranges.iter().zip(read).all(|(r, v)| r.0 <= *v && *v <= r.1);
        let all: BTreeSet<usize> = self.looks.iter().filter(fits).map(|l| l.fault).collect();
        match all.first() {
            None => Found::Unknown,
            Some(0) => Found::Nothing,
            Some(_) => Found::OneOf(all.into_iter().collect()),
        }
    }

    /// The number of a fault by one of its names.
    pub fn number(&self, name: &str) -> Option<usize> {
        self.faults.iter().position(|f| f.iter().any(|n| n == name))
    }
}

impl fmt::Display for Knowledge {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{} steps, {} readings, {} looks", self.steps.len(), self.readings.len(), self.looks.len())?;
        for (step, hand) in &self.readings {
            let does = match self.steps[*step].act {
                None => "at rest".to_string(),
                Some((h, act)) => {
                    let does = match act {
                        Act::PullUp => "pull up",
                        Act::PullDown => "pull down",
                        Act::High => "drive high",
                        Act::Low => "drive low",
                    };
                    format!("{does} {} for {}", self.hands[h], crate::seconds(self.steps[*step].long))
                }
            };
            writeln!(f, "  {does}: look at {}", self.hands[*hand])?;
        }
        Ok(())
    }
}
