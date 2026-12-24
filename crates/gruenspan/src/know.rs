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
    /// So long a voltage has to stay for it to be measured, in seconds.
    pub samples: f64,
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

/// What the chip says to whoever else is at the same wires, bit by bit: true pulls its pin low. Everybody looks at each bit when this share of it is over.
#[derive(Clone, Debug)]
pub struct Says {
    pub bits: Vec<bool>,
    /// How long each takes, in seconds.
    pub bit: f64,
    pub looks: f64,
}

type Hear<'a> = Box<dyn Fn(&Traces, f64) -> Option<bool> + 'a>;
/// The looks, those of each bench alone, and the faults with which its program does not run.
type Looks = (Vec<Look>, Vec<Look>, Vec<usize>);

/// Somebody else at the same wires.
struct Others<'a> {
    says: Says,
    /// The numbers of the pins by which the chip talks and hears.
    mouth: usize,
    ear: usize,
    /// They say a word while the wave is 1.
    answer: Box<dyn Fn(Sim<'a>, Wave) -> Sim<'a> + 'a>,
    /// Whether they hear a word at this moment. Nobody knows: `None`.
    hear: Hear<'a>,
}

/// Something that is broken where the board ends.
struct Beyond<'a> {
    name: String,
    situation: usize,
    sims: Vec<Sim<'a>>,
    cut_off: bool,
}

/// What came of the talk, each 0 or 1: the chip heard itself say what it said; it heard the others say a word; they confirmed what it said.
pub type Talk = [Range; 3];

/// What a device makes of the talk, besides what its own pins tell it.
#[derive(Clone, Debug, Default)]
pub struct Way {
    /// It listens to itself.
    pub itself: bool,
    /// It asks the others.
    pub asks: bool,
    /// In which situations somebody is awake for sure. In all others they may all be asleep, and then nobody answers.
    pub awake: Vec<usize>,
    /// If the others tell it something about the situation, and it hears them: which situations are left then, by a number for each.
    pub told: Option<Vec<usize>>,
}

/// After what the chip says, in bits: when the others say a word of their own, and when all is over.
const OWN: f64 = 100.0;
const LAST: f64 = 115.0;

/// So many percent. Measured on can-node, learned from eight mixtures and judged on some 900 broken boards that it had not seen: with 0 it named a wrong part four times and knew nothing that fits 80 times, with 4 once and three times,
/// and with 6 never. It names 3.9 suspects then, and not 3.6. With 12 it is 5.
/// (Whoever learns from three mixtures only needs more: `tests/know.rs`.)
const UNSURE: i32 = 6;

/// Whether the program runs, between two moments.
type Runs<'a> = dyn Fn(&Traces, f64, f64) -> bool + 'a;

/// A chip that looks at the board it sits on.
pub struct Insider<'a> {
    circuit: &'a Circuit,
    chip: Chip,
    hands: Vec<Hand>,
    steps: Vec<Step>,
    situations: Vec<Situation<'a>>,
    runs: Box<Runs<'a>>,
    /// When it begins, and how long it leaves all alone after each act.
    from: f64,
    rest: f64,
    others: Option<Others<'a>>,
    beyond: Vec<Beyond<'a>>,
}

/// Between what a reading lies: mV, or 0 and 1 for a low and a high.
pub type Range = (i32, i32);

/// How it looks from inside with one thing broken, in one situation.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// 0: nothing is broken.
    pub fault: usize,
    pub situation: usize,
    pub ranges: Vec<Range>,
    /// If there is anybody to talk to.
    pub talk: Option<Talk>,
}

/// What it sees on one bench: at its pins, and in the talk.
type Seen = (Vec<Range>, Option<Talk>);

/// One round of looks, with all that the chip can do.
pub struct Round {
    names: Vec<Vec<String>>,
    situations: usize,
    looks: Vec<Look>,
    /// The same with something broken, for each bench alone.
    each: Vec<Look>,
    beyond: Vec<(String, Look)>,
    /// Which of a look's ranges can be read at all.
    read: Vec<usize>,
}

/// What a device knows of itself.
pub struct Knowledge {
    /// The first is: nothing. Several names are the same to the circuit.
    pub faults: Vec<Vec<String>>,
    pub situations: Vec<String>,
    pub hands: Vec<String>,
    /// What it does.
    pub steps: Vec<Step>,
    /// How long it leaves all alone after each act.
    pub rest: f64,
    /// What it looks at: at the end of which step, and at which pin.
    pub readings: Vec<(usize, usize)>,
    pub looks: Vec<Look>,
    /// How it looks if it is whole and something is broken where the board ends.
    pub beyond: Vec<(String, Look)>,
    /// In so many of its situations the program does not run with this fault.
    pub silent: Vec<usize>,
    /// Nets at which one more pin that measures would show faults that nothing shows now. Those that show the most come first.
    pub more: Vec<(String, Vec<String>)>,
}

/// Where spare pins of the chip would show the most.
#[derive(Clone, Debug)]
pub struct Ears {
    /// The nets, with their names, and through how large a divider: 1 is a wire.
    pub at: Vec<(Node, String, f64)>,
    /// The faults that they show and that nothing shows now.
    pub shows: Vec<String>,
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
        Insider {
            circuit,
            chip,
            hands: vec![],
            steps,
            situations: vec![],
            runs: Box::new(runs),
            from,
            rest: 1e-3,
            others: None,
            beyond: vec![],
        }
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

    /// Somebody else is at the same wires. After all it does with its pins the chip says something by one of them, `mouth`, and hears by another, `ear`. If the others heard all of it, they
    /// confirm it with a word in the second bit after it. And later they say a word of their own, five bits long. `answer` puts that on the bench, and `hear` tells whether they hear a word.
    pub fn others(
        mut self,
        says: Says,
        (mouth, ear): (&str, &str),
        answer: impl Fn(Sim<'a>, Wave) -> Sim<'a> + 'a,
        hear: impl Fn(&Traces, f64) -> Option<bool> + 'a,
    ) -> Self {
        let number = |name| self.hands.iter().position(|h| h.name == name).expect("a pin that it was given before");
        let (mouth, ear) = (number(mouth), number(ear));
        self.others = Some(Others { says, mouth, ear, answer: Box::new(answer), hear: Box::new(hear) });
        self
    }

    /// Something that may be broken where the board ends, in one of the situations. `cut_off`: nobody else can be heard then.
    pub fn beyond(mut self, name: &str, situation: usize, sims: Vec<Sim<'a>>, cut_off: bool) -> Self {
        self.beyond.push(Beyond { name: name.into(), situation, sims, cut_off });
        self
    }

    /// The bench with all that these steps do, the moments at which it looks, when the talk begins, and the end.
    fn bench(&self, sim: &Sim<'a>, steps: &[Step]) -> (Sim<'a>, Vec<f64>, f64, f64) {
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
        let Some(o) = &self.others else { return (sim, looks, at, at) };
        let (from, bit) = (at, o.says.bit);
        let mut waves = [vec![(0.0, 0.0)], vec![(0.0, 0.0)]];
        let mut now = false;
        let till = from + LAST * bit + o.says.bits.len() as f64 * bit;
        // its pin is high before and after
        waves[1].extend([(from - bit, 0.0), (from - bit + EDGE, 1.0)]);
        for (i, low) in o.says.bits.iter().copied().chain([false]).enumerate() {
            if low != now {
                let at = from + i as f64 * bit;
                let (to, off) = (if low { 1.0 } else { 0.0 }, if low { 0.0 } else { 1.0 });
                waves[0].extend([(at, off), (at + EDGE, to)]);
                waves[1].extend([(at, to), (at + EDGE, off)]);
                now = low;
            }
        }
        waves[1].extend([(till - EDGE, 1.0), (till, 0.0)]);
        let [low, high] = waves.map(Wave::Points);
        let pin = self.hands[o.mouth].pin;
        let sim = sim.pull(pin, 0.0, self.chip.drives, low).switch(pin, self.chip.supply, self.chip.drives, high);
        let word = |from: f64, bits: f64| {
            [(from, 0.0), (from + EDGE, 1.0), (from + bits * bit, 1.0), (from + bits * bit + EDGE, 0.0)]
        };
        let end = from + o.says.bits.len() as f64 * bit;
        let words = [(0.0, 0.0)].into_iter().chain(word(end + bit, 1.0)).chain(word(end + OWN * bit, 5.0));
        ((o.answer)(sim, Wave::Points(words.collect())), looks, from, till)
    }

    /// What comes of the talk that begins at this moment.
    fn talk(&self, t: &Traces, from: f64) -> Option<Talk> {
        let o = self.others.as_ref()?;
        let at = |bit: usize| from + (bit as f64 + o.says.looks) * o.says.bit;
        // it hears a word where its pin is low
        let hears = |bit: usize| {
            let (v, supply) = (t.get(self.hands[o.ear].pin)?.at(at(bit)), t.get(self.chip.supply)?.at(at(bit)));
            match v {
                v if v >= self.chip.high * supply => Some(false),
                v if v <= self.chip.low * supply => Some(true),
                _ => None,
            }
        };
        let is = |all: &[(Option<bool>, bool)]| match () {
            _ if all.iter().any(|(is, should)| *is == Some(!should)) => (0, 0),
            _ if all.iter().any(|(is, _)| is.is_none()) => (0, 1),
            _ => (1, 1),
        };
        let n = o.says.bits.len();
        let says: Vec<(usize, bool)> = o.says.bits.iter().copied().chain([false]).enumerate().collect();
        let itself = is(&says.iter().map(|(i, low)| (hears(*i), *low)).collect::<Vec<_>>());
        let they = is(&says.iter().map(|(i, low)| ((o.hear)(t, at(*i)), *low)).collect::<Vec<_>>());
        let word = is(&[(hears(n + 1), true)]);
        let own = n + OWN as usize;
        let others = is(&[(hears(own - 2), false), (hears(own + 4), true), (hears(own + 7), false)]);
        let all = [itself, they, word];
        Some([itself, others, (all.map(|a| a.0).into_iter().min()?, all.map(|a| a.1).into_iter().min()?)])
    }

    /// What it sees at these moments, at each pin. `None`: the program does not run.
    fn sees(&self, t: &Traces, looks: &[f64], from: f64, end: f64) -> Option<Seen> {
        // after those of the pins come those of all nets, at each of these moments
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
        let nets = self.circuit.nets();
        for at in looks {
            out.extend(nets.iter().map(|n| {
                let mv = t.get(*n).map_or(0.0, |w| w.at(*at)) * 1000.0;
                (mv.clamp(-1e6, 1e6).round() as i32, mv.clamp(-1e6, 1e6).round() as i32)
            }));
        }
        Some((out, self.talk(t, from)))
    }

    /// Each of these faults on each of these benches: what the chip sees.
    #[allow(clippy::type_complexity)]
    fn play(&self, steps: &[Step], all: &[(Option<Fault>, &Sim<'a>, Corner)]) -> Result<Vec<Option<Seen>>, String> {
        let mut sims = vec![];
        let mut decks = vec![];
        for (fault, sim, corner) in all {
            let (sim, looks, talk, end) = self.bench(sim, steps);
            let sim = sim.at(*corner);
            let sim = match fault {
                Some(f) => {
                    let f = sim.beyond_the_bench(*f);
                    sim.broken(f)
                }
                None => sim,
            };
            decks.push((sim.deck(crate::seconds(end), crate::seconds(end / 300.0))?, end));
            sims.push((sim, looks, talk, end));
        }
        let mut done = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            // (what cannot be solved nobody can tell of: as if it did not run)
            let (sim, looks, talk, end) = &sims[i];
            done.insert(i, sim.traces(result).ok().and_then(|t| self.sees(&t, looks, *talk, *end)));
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

    /// `whole`: a board with nothing broken gets so many mixtures more. To call it broken is the worst mistake there is.
    fn look(&self, steps: &[Step], faults: &[Option<Fault>], corners: &[Corner], whole: u32) -> Result<Looks, String> {
        let mut all = vec![];
        let mut whose = vec![];
        for (n, fault) in faults.iter().enumerate() {
            for (s, situation) in self.situations.iter().enumerate() {
                let corners: Vec<Corner> = match fault {
                    None => corners.iter().copied().chain((0..whole).map(|n| Corner::Mixed(100 + n))).collect(),
                    Some(_) => corners.to_vec(),
                };
                for sim in &situation.sims {
                    all.extend(corners.iter().map(|corner| (*fault, sim, *corner)));
                    whose.extend(corners.iter().map(|_| (n, s)));
                }
            }
        }
        let seen = self.play(steps, &all)?;
        let hands = steps.len() * self.hands.len();
        let alone = |((fault, situation), seen): (&(usize, usize), &Option<Seen>)| {
            let (ranges, talk) = seen.as_ref().filter(|_| *fault > 0)?;
            Some(Look { fault: *fault, situation: *situation, ranges: ranges[..hands].to_vec(), talk: *talk })
        };
        let each = whose.iter().zip(&seen).filter_map(alone).collect();
        let looks = together(whose.into_iter().zip(seen));
        let runs = |n: usize| looks.keys().filter(|k| k.0 == n).count();
        let silent = (0..faults.len()).map(|n| self.situations.len() - runs(n)).collect();
        let looks =
            looks.into_iter().map(|((fault, situation), (ranges, talk))| Look { fault, situation, ranges, talk });
        Ok((looks.collect(), each, silent))
    }

    /// The same of a board on which nothing is broken, but something where it ends.
    fn look_beyond(&self, steps: &[Step], corners: &[Corner]) -> Result<Vec<(String, Look)>, String> {
        let mut all = vec![];
        let mut whose = vec![];
        for (n, beyond) in self.beyond.iter().enumerate() {
            for sim in &beyond.sims {
                all.extend(corners.iter().map(|corner| (None, sim, *corner)));
                whose.extend(corners.iter().map(|_| (n, beyond.situation)));
            }
        }
        let looks = together(whose.into_iter().zip(self.play(steps, &all)?));
        let look = |((n, situation), (ranges, talk)): ((usize, usize), Seen)| {
            let it = &self.beyond[n];
            let talk = talk.map(|t| if it.cut_off { asleep(t) } else { t });
            (it.name.clone(), Look { fault: 0, situation, ranges, talk })
        };
        Ok(looks.into_iter().map(look).collect())
    }

    /// A number that changes with the circuit, its models and the situations: what was learned from another one is worth nothing.
    pub fn mark(&self) -> Result<u64, String> {
        let mut mark: u64 = 0xcbf29ce484222325;
        for sim in self.situations.iter().flat_map(|s| &s.sims) {
            let (sim, _, _, end) = self.bench(sim, &self.steps);
            for byte in sim.deck(crate::seconds(end), crate::seconds(end / 300.0))?.bytes() {
                mark = (mark ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        Ok(mark)
    }

    /// Do everything on every board, and keep what tells the most apart. More corners make it surer and take longer.
    /// `whole` is how many mixtures of tolerances more a board gets that has nothing broken.
    pub fn learn(&self, faults: &[Fault], corners: &[Corner], whole: u32) -> Result<Knowledge, String> {
        let all = self.different(faults);
        let broken: Vec<_> = all.iter().map(|f| f.0).collect();
        let (looks, ..) = self.look(&self.steps, &broken, &corners[..corners.len().min(2)], whole / 4)?;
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
        let (looks, _, silent) = self.look(&steps, &broken, corners, whole)?;
        let own = |l: &Look| -> Vec<Range> {
            readings.iter().map(|(s, h)| self.wider(l.ranges[s * self.hands.len() + h], *h)).collect()
        };
        let more = self.more(&looks, &own, steps.len(), &all);
        let short = |l: &Look| Look { ranges: own(l), ..*l };
        let looks = looks.iter().map(|l| if l.fault == 0 { short(l) } else { self.unsure(short(l), &readings) });
        let looks = looks.collect();
        let beyond = self.look_beyond(&steps, corners)?;
        let beyond = beyond.iter().map(|(name, l)| (name.clone(), self.unsure(short(l), &readings))).collect();
        Ok(Knowledge {
            faults: all.into_iter().map(|f| f.1).collect(),
            situations: self.situations.iter().map(|s| s.name.clone()).collect(),
            hands: self.hands.iter().map(|h| h.name.clone()).collect(),
            steps,
            rest: self.rest,
            readings,
            looks,
            beyond,
            silent,
            more,
        })
    }

    /// Where one more pin would help. It would see a net by a divider that is right to 2 %.
    fn more(
        &self,
        looks: &[Look],
        own: &dyn Fn(&Look) -> Vec<Range>,
        steps: usize,
        faults: &[(Option<Fault>, Vec<String>)],
    ) -> Vec<(String, Vec<String>)> {
        let wide = |r: Range| (r.0 - 50 - r.0.abs() / 50, r.1 + 50 + r.1.abs() / 50);
        let nets = self.circuit.nets();
        let whole: Vec<(&Look, Vec<Range>)> = looks.iter().filter(|l| l.fault == 0).map(|l| (l, own(l))).collect();
        // does this look like a whole board in no situation, with the readings there are and with one more net?
        let seen = |l: &Look, net: Option<usize>| {
            let ranges = own(l);
            whole.iter().all(|(w, w_ranges)| {
                let more = |n: usize| {
                    let at = |s: usize| steps * self.hands.len() + s * nets.len() + n;
                    (0..steps).any(|s| apart(wide(l.ranges[at(s)]), wide(w.ranges[at(s)])))
                };
                ranges.iter().zip(w_ranges).any(|(a, b)| apart(*a, *b)) || net.is_some_and(more)
            })
        };
        let hidden: BTreeSet<usize> = (1..faults.len())
            .filter(|n| looks.iter().any(|l| l.fault == *n))
            .filter(|n| !looks.iter().any(|l| l.fault == *n && seen(l, None)))
            .collect();
        let mut out = vec![];
        for (n, net) in nets.iter().enumerate() {
            let shown: BTreeSet<usize> =
                looks.iter().filter(|l| hidden.contains(&l.fault) && seen(l, Some(n))).map(|l| l.fault).collect();
            let names: Vec<String> = shown.iter().flat_map(|f| faults[*f].1.clone()).collect();
            if !names.is_empty() {
                out.push((self.circuit.title(*net).to_string(), names));
            }
        }
        out.sort_by_key(|o| std::cmp::Reverse(o.1.len()));
        out
    }

    /// Of a whole board it has seen so many mixtures more. What a broken one reads may lie further out, and then it would fit nothing, or a neighbour that is not to blame.
    fn unsure(&self, mut look: Look, readings: &[(usize, usize)]) -> Look {
        for (r, (_, hand)) in look.ranges.iter_mut().zip(readings) {
            if self.hands[*hand].measures.is_some() {
                *r = (r.0 - r.0.abs() * UNSURE / 100, r.1 + r.1.abs() * UNSURE / 100);
            }
        }
        look
    }

    /// A few corners are not all there are.
    fn wider(&self, r: Range, hand: usize) -> Range {
        if self.hands[hand].measures.is_none() {
            return r;
        }
        (self.more_than(r.0, -1.0), self.more_than(r.1, 1.0))
    }

    fn more_than(&self, v: i32, sign: f64) -> i32 {
        v + sign as i32 * (5 + v / 50)
    }

    /// Whether this step is long enough for this pin to read something. `None`: for any that measures.
    fn can(&self, step: usize, hand: Option<usize>) -> bool {
        hand.is_some_and(|h| self.hands[h].measures.is_none()) || self.steps[step].long >= self.chip.samples
    }

    /// Is the chip itself left out of the circuit? Then nobody looks.
    pub(crate) fn gone(&self) -> bool {
        self.circuit.parts().any(|p| p.gone && p.pins.contains(&self.chip.supply))
    }

    /// Faults with which the program runs and may see nothing amiss, each with the share of its situations in which that is so: 1 if it never notices. Reckoned from one round
    /// of learning, with all it can do: what it learns to do later is less. It asks nobody.
    pub fn blind(&self, faults: &[Fault], corners: &[Corner], whole: u32) -> Result<BTreeMap<String, f64>, String> {
        Ok(self.round(faults, corners, whole)?.blind(&Way::default()))
    }

    /// Look at each of these faults once, with all that the chip can do.
    pub fn round(&self, faults: &[Fault], corners: &[Corner], whole: u32) -> Result<Round, String> {
        let all = self.different(faults);
        let broken: Vec<_> = all.iter().map(|f| f.0).collect();
        let (mut looks, each, silent) = self.look(&self.steps, &broken, corners, whole)?;
        if silent[0] > 0 {
            return Err("with nothing broken the program does not run everywhere".into());
        }
        let mut beyond = self.look_beyond(&self.steps, corners)?;
        let count = self.steps.len() * self.hands.len();
        let wide = |l: &mut Look| {
            l.ranges.truncate(count);
            l.ranges.iter_mut().enumerate().for_each(|(r, range)| *range = self.wider(*range, r % self.hands.len()));
        };
        looks.iter_mut().for_each(wide);
        beyond.iter_mut().for_each(|b| wide(&mut b.1));
        let read = (0..count).filter(|r| self.can(r / self.hands.len(), Some(r % self.hands.len()))).collect();
        let names = all.into_iter().map(|f| f.1).collect();
        Ok(Round { names, situations: self.situations.len(), looks, each, beyond, read })
    }

    /// The circuit made easier to know: at which nets the chip's spare pins would show the most, if `spare` of them could listen there. Each of them measures
    /// `range`, and may be off by `error`. Only nets count of which somebody has said what voltage they may have, or that are at one of its pins already. For each number of ears the best places, and the best of those that need no part. It is reckoned from one round of learning, as if
    /// an ear changed nothing where it listens: build it, and learn again.
    pub fn ears(
        &self,
        faults: &[Fault],
        corners: &[Corner],
        whole: u32,
        spare: usize,
        (range, error): (Volts, Volts),
    ) -> Result<Vec<Ears>, String> {
        let all = self.different(faults);
        let broken: Vec<_> = all.iter().map(|f| f.0).collect();
        let (looks, ..) = self.look(&self.steps, &broken, corners, whole)?;
        let nets: Vec<Node> = self.circuit.nets().into_iter().collect();
        let hands = self.steps.len() * self.hands.len();
        let supply = self.circuit.voltage(self.chip.supply).map_or(range.hi, |v| v.hi);
        let at = |s: usize, n: usize| hands + s * nets.len() + n;
        // the highest that there is with nothing broken: beyond the supply it takes a divider
        let most = |n: usize| {
            let seen = looks
                .iter()
                .filter(|l| l.fault == 0)
                .flat_map(|l| (0..self.steps.len()).map(move |s| l.ranges[at(s, n)].1));
            let said = self.circuit.voltage(nets[n]).map_or(0.0, |v| v.hi);
            said.max(f64::from(seen.max().unwrap_or(0)) / 1000.0)
        };
        let times: Vec<f64> =
            (0..nets.len()).map(|n| if most(n) > supply + 0.1 { most(n) / range.hi } else { 1.0 }).collect();
        // what an ear makes of a net: the ADC's error, and 2 % for a divider's resistors
        let hears = |r: Range, n: usize| {
            let (lo, hi) = (range.lo * times[n] * 1000.0, range.hi * times[n] * 1000.0);
            let two = if times[n] > 1.0 { 0.02 } else { 0.0 };
            let mv = |v: i32, off: f64, sign: f64| {
                let v = f64::from(v).clamp(lo, hi);
                self.more_than((v + off * times[n] * 1000.0 + sign * two * v).round() as i32, sign)
            };
            (mv(r.0, error.lo, -1.0), mv(r.1, error.hi, 1.0))
        };
        let taken: BTreeSet<Node> =
            self.hands.iter().filter(|h| h.measures.is_some()).map(|h| self.circuit.root(h.pin)).collect();
        // where nobody has said what voltage there may be, an ear may be the end of the chip. At its own pins it has always lived
        let at_home: BTreeSet<Node> = self.hands.iter().map(|h| self.circuit.root(h.pin)).collect();
        let said = |n: usize| self.circuit.voltage(nets[n]).is_some() || at_home.contains(&nets[n]);
        let free = |n: usize| !taken.contains(&nets[n]) && self.circuit.ground_net() != Some(nets[n]) && said(n);
        let free: Vec<usize> = (0..nets.len()).filter(|n| free(*n)).collect();
        // for each look with something broken and each whole one: whether its own pins tell them apart, and which nets would
        type Told = (bool, BTreeSet<usize>);
        let tells = |l: &Look, w: &Look| {
            let own = (0..hands).filter(|r| self.can(r / self.hands.len(), Some(r % self.hands.len()))).any(|r| {
                let h = r % self.hands.len();
                apart(self.wider(l.ranges[r], h), self.wider(w.ranges[r], h))
            });
            let net = |n: &usize| {
                let steps = (0..self.steps.len()).filter(|s| self.can(*s, None));
                steps.into_iter().any(|s| apart(hears(l.ranges[at(s, *n)], *n), hears(w.ranges[at(s, *n)], *n)))
            };
            (own, free.iter().copied().filter(|n| net(n)).collect::<BTreeSet<usize>>())
        };
        let tables: Vec<(usize, Vec<Told>)> = looks
            .iter()
            .filter(|l| l.fault != 0)
            .map(|l| (l.fault, looks.iter().filter(|w| w.fault == 0).map(|w| tells(l, w)).collect()))
            .collect();
        let seen = |ears: &[usize]| -> BTreeSet<usize> {
            let shows = |t: &Told| t.0 || ears.iter().any(|n| t.1.contains(n));
            tables.iter().filter(|(_, whole)| whole.iter().all(shows)).map(|t| t.0).collect()
        };
        let own = seen(&[]);
        let mut out: Vec<Ears> = vec![];
        let mut sets: Vec<Vec<usize>> = vec![vec![]];
        for _ in 0..spare {
            let last = |set: &Vec<usize>| set.last().map_or(0, |l| l + 1);
            sets = sets
                .iter()
                .flat_map(|set| free.iter().filter(move |n| **n >= last(set)).map(|n| [set.clone(), vec![*n]].concat()))
                .collect();
            let of: Vec<(Vec<usize>, BTreeSet<usize>)> =
                sets.iter().map(|s| (s.clone(), seen(s).difference(&own).copied().collect())).collect();
            let parts = |set: &[usize]| set.iter().filter(|n| times[**n] > 1.0).count();
            let names = |shown: &BTreeSet<usize>| shown.iter().flat_map(|f| all[*f].1.clone()).collect::<Vec<_>>();
            for without in [false, true] {
                let may = of.iter().filter(|(set, shown)| !shown.is_empty() && (!without || parts(set) == 0));
                let best = may.max_by_key(|(set, shown)| {
                    (names(shown).len(), std::cmp::Reverse(parts(set)), std::cmp::Reverse(set.clone()))
                });
                let Some((set, shown)) = best else { continue };
                let ears = Ears {
                    at: set.iter().map(|n| (nets[*n], self.circuit.title(nets[*n]).to_string(), times[*n])).collect(),
                    shows: names(shown),
                };
                if out.last().is_none_or(|o| o.shows != ears.shows) {
                    out.push(ears);
                }
            }
        }
        Ok(out)
    }

    /// One reading after the other, each time the one that tells the most apart of what is not yet.
    fn choose(&self, looks: &[Look]) -> Vec<usize> {
        let count = self.steps.len() * self.hands.len();
        let wide: Vec<Vec<Range>> = looks
            .iter()
            .map(|l| l.ranges[..count].iter().enumerate().map(|(i, r)| self.wider(*r, i % self.hands.len())).collect())
            .collect();
        // each two that are not the same fault. That something is broken at all is worth more than what
        let mut pairs: Vec<(usize, usize, u64)> = vec![];
        for (i, a) in looks.iter().enumerate() {
            for (j, _) in looks.iter().enumerate().skip(i + 1).filter(|(_, b)| b.fault != a.fault) {
                pairs.push((i, j, if a.fault == 0 { looks.len() as u64 } else { 1 }));
            }
        }
        let can: Vec<usize> =
            (0..count).filter(|r| self.can(r / self.hands.len(), Some(r % self.hands.len()))).collect();
        let mut chosen = vec![];
        loop {
            let apart = |r: usize, i: usize, j: usize| wide[i][r].1 < wide[j][r].0 || wide[j][r].1 < wide[i][r].0;
            let worth = |r: usize| pairs.iter().filter(|(i, j, _)| apart(r, *i, *j)).map(|p| p.2).sum::<u64>();
            let best = can.iter().map(|r| (worth(*r), std::cmp::Reverse(*r))).max();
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
        Ok(self.talk_to(known, all, guess)?.into_iter().map(|seen| seen.map(|s| s.0)).collect())
    }

    /// The same, and what comes of the talk, if there is anybody to talk to.
    #[allow(clippy::type_complexity)]
    pub fn talk_to(
        &self,
        known: &Knowledge,
        all: &[(Option<Fault>, Sim<'a>, Corner)],
        guess: bool,
    ) -> Result<Vec<Option<(Vec<i32>, Option<[i32; 3]>)>>, String> {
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
        let read = |(seen, talk): Seen| {
            let read = known.readings.iter().map(|(s, h)| one(seen[s * self.hands.len() + h])).collect();
            (read, talk.map(|t| t.map(one)))
        };
        Ok(self.play(&known.steps, &all)?.into_iter().map(|seen| seen.map(read)).collect())
    }
}

/// Between what each reading lies, on all benches of the same.
fn together(all: impl Iterator<Item = ((usize, usize), Option<Seen>)>) -> BTreeMap<(usize, usize), Seen> {
    let mut out: BTreeMap<(usize, usize), Seen> = BTreeMap::new();
    let wider = |a: &mut Range, b: Range| *a = (a.0.min(b.0), a.1.max(b.1));
    for (who, seen) in all {
        let Some((ranges, talk)) = seen else { continue };
        let look = out.entry(who).or_insert_with(|| (ranges.clone(), talk));
        look.0.iter_mut().zip(ranges).for_each(|(a, b)| wider(a, b));
        look.1.iter_mut().flatten().zip(talk.into_iter().flatten()).for_each(|(a, b)| wider(a, b));
    }
    out
}

/// Nobody is there to answer.
fn asleep(talk: Talk) -> Talk {
    [talk[0], (0, 0), (0, 0)]
}

fn apart(a: Range, b: Range) -> bool {
    a.1 < b.0 || b.1 < a.0
}

impl Way {
    /// How the talk may go with this look: with somebody awake, and if that is not sure, with nobody.
    fn talks(&self, look: &Look) -> Vec<Option<Talk>> {
        match look.talk {
            Some(talk) if self.asks && !self.awake.contains(&look.situation) => vec![Some(talk), Some(asleep(talk))],
            talk => vec![talk],
        }
    }

    /// Does the talk tell these two apart, each with its situation?
    fn tells(&self, (a, in_a): (Option<Talk>, usize), (b, in_b): (Option<Talk>, usize)) -> bool {
        let (Some(a), Some(b)) = (a, b) else { return false };
        // it is told only what it hears
        let told = self.told.as_ref().is_some_and(|t| a[1] == (1, 1) && b[1] == (1, 1) && t[in_a] != t[in_b]);
        told || self.itself && apart(a[0], b[0]) || self.asks && (apart(a[1], b[1]) || apart(a[2], b[2]))
    }
}

impl Round {
    fn like(&self, way: &Way, (a, talk): (&Look, Option<Talk>), b: &Look) -> bool {
        !self.read.iter().any(|r| apart(a.ranges[*r], b.ranges[*r]))
            && way.talks(b).into_iter().any(|t| !way.tells((talk, a.situation), (t, b.situation)))
    }

    /// Faults with which the program runs and may see nothing amiss, each with the share of its situations in which that is so. Where the others may be awake or asleep, each is
    /// half of it.
    pub fn blind(&self, way: &Way) -> BTreeMap<String, f64> {
        let mut out = BTreeMap::new();
        for look in self.looks.iter().filter(|l| l.fault > 0) {
            let talks = way.talks(look);
            let share = 1.0 / (self.situations * talks.len()) as f64;
            for talk in talks {
                // it knows not in which situation it is: what looks like a whole board in any looks whole
                if self.looks.iter().any(|w| w.fault == 0 && self.like(way, (look, talk), w)) {
                    self.names[look.fault].iter().for_each(|name| *out.entry(name.clone()).or_insert(0.0) += share);
                }
            }
        }
        out
    }

    /// The same, and each with the share of all benches on which it sees nothing amiss: how often, where [`Round::blind`] asks whether it may be.
    pub fn often(&self, way: &Way) -> BTreeMap<String, f64> {
        let mut of: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
        for look in &self.each {
            let talks = way.talks(look);
            let share = 1.0 / talks.len() as f64;
            let whole = |t: &Option<Talk>| self.looks.iter().any(|w| w.fault == 0 && self.like(way, (look, *t), w));
            let quiet = talks.iter().filter(|t| whole(t)).count() as f64 * share;
            let all = of.entry(look.fault).or_default();
            *all = (all.0 + quiet, all.1 + 1.0);
        }
        let quiet = of.into_iter().filter(|(_, (quiet, _))| *quiet > 0.0);
        quiet.flat_map(|(n, (quiet, all))| self.names[n].iter().map(move |f| (f.clone(), quiet / all))).collect()
    }

    /// Faults that may look like something that is broken where the board ends, and like what.
    pub fn or_beyond(&self, way: &Way) -> BTreeMap<String, BTreeSet<String>> {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for look in self.looks.iter().filter(|l| l.fault > 0) {
            for talk in way.talks(look) {
                for (what, _) in self.beyond.iter().filter(|(_, b)| self.like(way, (look, talk), b)) {
                    for name in &self.names[look.fault] {
                        out.entry(name.clone()).or_default().insert(what.clone());
                    }
                }
            }
        }
        out
    }
}

impl Knowledge {
    /// What fits these readings and the talk. `told`: the situation in which the others say they all are, if they say anything. And what fits of all that may be broken where the board ends.
    pub fn found_by(&self, read: &[i32], talk: Option<[i32; 3]>, way: &Way, told: usize) -> (Found, Vec<String>) {
        let talk = talk.map(|t| t.map(|v| (v, v)));
        let fits = |l: &Look| {
            l.ranges.iter().zip(read).all(|(r, v)| r.0 <= *v && *v <= r.1)
                && way.talks(l).into_iter().any(|t| !way.tells((talk, told), (t, l.situation)))
        };
        let all: BTreeSet<usize> = self.looks.iter().filter(|l| fits(l)).map(|l| l.fault).collect();
        let beyond: BTreeSet<String> = self.beyond.iter().filter(|b| fits(&b.1)).map(|b| b.0.clone()).collect();
        let found = match all.first() {
            None => Found::Unknown,
            Some(0) => Found::Nothing,
            Some(_) => Found::OneOf(all.into_iter().collect()),
        };
        (found, beyond.into_iter().collect())
    }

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

    /// What is left if its own pins told it nothing, and the talk then goes like this (`None`: whatever). `here`: may it be in the first of these situations and take it for the second? By their
    /// numbers, and after the last of them: something beyond the end of the board.
    pub fn unseen(&self, talk: [Option<i32>; 3], here: impl Fn(usize, usize) -> bool) -> Vec<usize> {
        let goes = |l: &Look| {
            let fits = |(r, v): (Range, Option<i32>)| v.is_none_or(|v| r.0 <= v && v <= r.1);
            l.talk.is_some_and(|t| t.into_iter().zip(talk).all(fits))
        };
        let whole = |l: &Look| {
            let same = |w: &Look| !l.ranges.iter().zip(&w.ranges).any(|(a, b)| apart(*a, *b));
            self.looks.iter().any(|w| w.fault == 0 && here(l.situation, w.situation) && same(w))
        };
        let own: BTreeSet<usize> =
            self.looks.iter().filter(|l| l.fault > 0 && goes(l) && whole(l)).map(|l| l.fault).collect();
        let beyond = self.beyond.iter().any(|(_, l)| goes(l) && whole(l));
        own.into_iter().chain(beyond.then_some(self.faults.len())).collect()
    }

    /// For firmware: consts `HANDS`, `REST`, `STEPS`, `READINGS`, `BLOCKS` and `FAULTS`, and the static `LOOKS`. If something may be broken where the board ends, that is the last block and the last fault. It has to bring its own `Act`, `Step` and `Look`.
    pub fn to_rust(&self) -> String {
        let mut blocks: Vec<&str> = vec![];
        let mut faults = vec![];
        for names in &self.faults[1..] {
            let block = names[0].split('.').next().unwrap_or_default();
            let n = blocks.iter().position(|b| *b == block).unwrap_or_else(|| {
                blocks.push(block);
                blocks.len() - 1
            });
            faults.push((n, names.join(" = ")));
        }
        if !self.beyond.is_empty() {
            blocks.push("beyond");
            let what: BTreeSet<&str> = self.beyond.iter().map(|b| b.0.as_str()).collect();
            faults.push((blocks.len() - 1, what.into_iter().collect::<Vec<_>>().join(" = ")));
        }
        let us = |s: f64| (s * 1e6).round();
        let mut out = String::new();
        let mut list = |what: &str, name: &str, of: &str, lines: Vec<String>| {
            out += &format!("/// {what}\n#[rustfmt::skip]\npub const {name}: [{of}; {}] = [\n", lines.len());
            lines.iter().for_each(|l| out += &format!("    {l},\n"));
            out += "];\n\n";
        };
        let quoted = |s: &&str| format!("{s:?}");
        list("The pins it uses.", "HANDS", "&str", self.hands.iter().map(|h| quoted(&h.as_str())).collect());
        let step = |s: &Step| match s.act {
            None => format!("Step(None, {})", us(s.long)),
            Some((h, act)) => format!("Step(Some(({h}, Act::{act:?})), {})", us(s.long)),
        };
        list("What it does.", "STEPS", "Step", self.steps.iter().map(step).collect());
        let readings = self.readings.iter().map(|(s, h)| format!("({s}, {h})")).collect();
        list("What it looks at: at the end of which step, and at which pin.", "READINGS", "(u8, u8)", readings);
        list(
            "The parts of the board, in the order of their numbers.",
            "BLOCKS",
            "&str",
            blocks.iter().map(quoted).collect(),
        );
        let faults = faults.iter().map(|(n, name)| format!("({n}, {name:?})"));
        let faults = std::iter::once("(u8::MAX, \"nothing\")".to_string()).chain(faults).collect();
        list(
            "What may be broken, and in which block. What the circuit cannot tell apart is one.",
            "FAULTS",
            "(u8, &str)",
            faults,
        );
        let look = |n: usize, l: &Look| format!("Look({n}, {}, {:?})", l.situation, l.ranges);
        let beyond = self.beyond.iter().map(|(_, l)| look(self.faults.len(), l));
        let looks = self.looks.iter().map(|l| look(l.fault, l)).chain(beyond).collect();
        list("How that looks.", "LOOKS", "Look", looks);
        // the one large table is there once, and not wherever somebody uses it
        let mut out = out.replace("pub const LOOKS", "pub static LOOKS");
        out.truncate(out.trim_end().len());
        out + &format!(
            "\n\n/// Microseconds it leaves all alone after each act.\npub const REST: u32 = {};\n",
            us(self.rest)
        )
    }

    /// The number of a fault by one of its names.
    pub fn number(&self, name: &str) -> Option<usize> {
        self.faults.iter().position(|f| f.iter().any(|n| n == name))
    }
}

impl fmt::Display for Ears {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ear = |(_, name, times): &(Node, String, f64)| match *times {
            1.0 => format!("{name} by a wire"),
            t => format!("{name} through a divider by {t:.1}"),
        };
        let at: Vec<String> = self.at.iter().map(ear).collect();
        write!(f, "{}: {} more, {}", at.join(" and "), self.shows.len(), self.shows.join(", "))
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
