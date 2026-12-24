//! Growing against an enemy: which parts of a circuit has the world ever asked for?
//!
//! Two programs play against each other. One takes parts out, or puts a wire or a smaller one in their place, for as long as nothing
//! that has happened so far goes wrong. The other looks for something that does: whatever may happen in the
//! [`Surroundings`], less badly too, two things in a row, with the values at any ends of their tolerances. What it finds is kept, the first
//! one has to put something back, and goes on. In program synthesis this is known as counterexample-guided.
//!
//! The circuit as it was is the referee: only what it stands itself, with something to spare, counts against a smaller one. So the enemy
//! cannot ask for the impossible.
//!
//! What is left is the smallest circuit that *this* enemy cannot tell from the first, *in these models*. A part that is there for something no
//! model knows goes at once. So the outcome is a list of questions and no design: see [`Grower::keep`].
use crate::circuit::Circuit;
use crate::edge::on_the_way;
use crate::guest::{Act, Event, Guest, Rest, Surroundings};
use crate::scene::{PATIENCE, Scene};
use crate::sim::{Corner, each};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// What is done to a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cut {
    Out,
    Wire,
    /// One of the others that somebody has offered for it: the number of the offer.
    Other(usize),
}

/// By path, what is different from the circuit as it was.
type Cuts = BTreeMap<String, Cut>;

/// What may be done to a circuit, and what it has to stand.
pub struct Grower<'w, P> {
    build: Box<dyn Fn(&mut Circuit) -> P + 'w>,
    guest: GuestOf<'w, P>,
    scenes: Option<ScenesOf<'w, P>>,
    world: &'w Surroundings,
    keep: Vec<(String, String)>,
    offers: Vec<Offer<'w>>,
    enemy: bool,
    blind: bool,
}

type GuestOf<'w, P> = Box<dyn for<'a> Fn(&'a Circuit, &'a P) -> Guest<'a> + 'w>;
type ScenesOf<'w, P> = Box<dyn for<'a> Fn(&'a Circuit, &'a P) -> Vec<Scene<'a>> + 'w>;

struct Offer<'w> {
    path: String,
    what: String,
    put: Box<dyn Fn(&mut Circuit) + 'w>,
}

/// Something that a circuit has to go through.
#[derive(Clone, Debug, PartialEq)]
pub enum Trial {
    /// One of the circuit's own scenes.
    Own(usize),
    Attack(Attack),
}

/// Can the enemy do that? It has no hands: what joins two things that one can reach it leaves alone.
fn can(event: &Event, signals: bool) -> bool {
    (signals || !event.signals()) && !event.touches()
}

/// Something the enemy does.
#[derive(Clone, Debug, PartialEq)]
pub struct Attack {
    /// The supply's voltage before and after it.
    rest: f64,
    /// The event, how badly from calm (0) to what is asked for (1), and how many seconds after the one before.
    acts: Vec<(usize, f64, f64)>,
    corner: Corner,
}

/// How a trial went.
#[derive(Clone, Debug)]
struct Went {
    /// `None`: it stood it.
    wrong: Option<String>,
    /// What was left to each limit.
    room: BTreeMap<String, f64>,
}

impl Went {
    fn left(&self) -> f64 {
        self.room.values().copied().fold(f64::INFINITY, f64::min)
    }
}

/// What came of the game.
pub struct Growth {
    /// How many parts the game was about.
    pub parts: usize,
    /// The parts that went, and what is there instead.
    pub gone: Vec<(String, String)>,
    /// The parts that stayed, each with what goes wrong without it.
    pub stays: Vec<(String, String)>,
    /// How many times the enemy found something, and how many things it tried.
    pub found: usize,
    pub tried: usize,
    /// What the circuit does not stand as it was, though nothing in it goes beyond what is asked for.
    pub weak: Vec<String>,
    cuts: Cuts,
    asked: Vec<Trial>,
}

/// How often a circuit fails where the first one does not.
pub struct Judgement {
    /// Attacks that the first one stands with something to spare.
    pub fair: usize,
    /// Of these the ones that this one does not stand, and what goes wrong.
    pub lost: Vec<String>,
}

/// SplitMix64: the same numbers each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f64) as usize).min(n - 1)
    }
}

/// What the first circuit has to stand more than what counts against a smaller one, as a share of how bad it is.
const SPARE: f64 = 0.1;
/// Closer than this share to a limit is worth another look.
const CLOSE: f64 = 0.3;
/// So many attacks in one go.
const WAVE: usize = 48;

impl<'w, P> Grower<'w, P> {
    /// `build` puts the circuit together, with its ground, and `guest` sends it anywhere.
    pub fn new(
        world: &'w Surroundings,
        build: impl Fn(&mut Circuit) -> P + 'w,
        guest: impl for<'a> Fn(&'a Circuit, &'a P) -> Guest<'a> + 'w,
    ) -> Self {
        let (build, guest) = (Box::new(build), Box::new(guest));
        Grower { build, guest, scenes: None, world, keep: vec![], offers: vec![], enemy: true, blind: false }
    }

    /// Scenes of its own that it has to stand as well.
    pub fn scenes(mut self, scenes: impl for<'a> Fn(&'a Circuit, &'a P) -> Vec<Scene<'a>> + 'w) -> Self {
        self.scenes = Some(Box::new(scenes));
        self
    }

    /// A part, or a block for all of its, that has to stay, and what for. Say it of whatever the models do not know, and of what the outside
    /// takes hold of.
    pub fn keep(mut self, path: &str, why: &str) -> Self {
        self.keep.push((path.into(), why.into()));
        self
    }

    /// Something smaller that may take the place of a part, by [`Circuit::instead`]. The boldest first.
    pub fn offer(mut self, path: &str, what: &str, put: impl Fn(&mut Circuit) + 'w) -> Self {
        self.offers.push(Offer { path: path.into(), what: what.into(), put: Box::new(put) });
        self
    }

    /// Without the enemy: only what happens in the world, one by one and as bad as is asked for.
    pub fn alone(self) -> Self {
        Grower { enemy: false, ..self }
    }

    /// Believe the models even where what they rest on is gone: without [`Need`](crate::Need). To see what that is good for.
    pub fn blind(self) -> Self {
        Grower { blind: true, ..self }
    }

    fn make(&self, cuts: &Cuts) -> (Circuit, P) {
        let mut c = Circuit::new();
        for (path, cut) in cuts {
            match cut {
                Cut::Out => c.leave_out(path),
                Cut::Wire => c.wire_instead(path),
                Cut::Other(n) => (self.offers[*n].put)(&mut c),
            }
        }
        let ports = (self.build)(&mut c);
        (c, ports)
    }

    fn what(&self, cut: Cut) -> String {
        match cut {
            Cut::Out => "nothing".into(),
            Cut::Wire => "a wire".into(),
            Cut::Other(n) => self.offers[n].what.clone(),
        }
    }

    /// Each circuit in each trial.
    fn play(&self, all: &[(&Cuts, &Trial)]) -> Result<Vec<Went>, String> {
        let mut made: Vec<(&Cuts, (Circuit, P))> = vec![];
        for (cuts, _) in all {
            if !made.iter().any(|m| m.0 == *cuts) {
                made.push((cuts, self.make(cuts)));
            }
        }
        let guests: Vec<_> = made.iter().map(|(_, (c, p))| (self.guest)(c, p)).collect();
        let mut own: Vec<Option<Vec<Option<Scene>>>> = made.iter().map(|_| None).collect();
        let mut scenes = vec![];
        for (cuts, trial) in all {
            let at = made.iter().position(|m| m.0 == *cuts).expect("made above");
            scenes.push(match trial {
                Trial::Own(n) => {
                    let (c, p) = &made[at].1;
                    let list = own[at].get_or_insert_with(|| match &self.scenes {
                        Some(scenes) => scenes(c, p).into_iter().map(Some).collect(),
                        None => vec![],
                    });
                    list[*n].take().expect("nobody asks for the same thing twice")
                }
                Trial::Attack(a) => {
                    let acts: Vec<Act> = a.acts.iter().map(|act| self.act(*act)).collect();
                    {
                        let rest = Rest { volts: a.rest, ..self.world.at_rest() };
                        guests[at].goes_through(rest, &acts, a.corner)
                    }
                }
            });
        }
        let decks = scenes.iter().map(|s| s.deck(&s.sim)).collect::<Result<Vec<_>, _>>()?;
        let mut done = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            let went = match scenes[i].judge(&scenes[i].sim, result) {
                Ok(v) => Went { wrong: (!v.held()).then(|| scenes[i].tell(&v)), room: v.room },
                // (what nobody can tell is not stood)
                Err(_) => {
                    Went { wrong: Some("nobody can tell".into()), room: [(String::new(), f64::NEG_INFINITY)].into() }
                }
            };
            done.insert(i, went);
        });
        Ok(done.into_values().collect())
    }

    fn act(&self, (event, share, after): (usize, f64, f64)) -> Act<'_> {
        let event = &self.world.events[event];
        // (beyond what is asked for it goes on straight)
        let level = on_the_way(event.calm, event.asked, share.min(1.0));
        Act { event, level: level + (share - 1.0).max(0.0) * (event.asked - event.calm), after, between: None }
    }

    /// What the numbers say against this circuit that they do not say against the first.
    fn against(&self, cuts: &Cuts, before: &BTreeSet<String>) -> Option<String> {
        let mut c = self.make(cuts).0;
        if self.blind {
            c.needs.clear();
        }
        let report = c.check();
        report.failed().map(|c| c.to_string()).find(|c| !before.contains(c))
    }

    fn told(&self, trial: &Trial, names: &[String]) -> String {
        match trial {
            Trial::Own(n) => names[*n].clone(),
            Trial::Attack(a) => {
                let acts: Vec<_> = a
                    .acts
                    .iter()
                    .enumerate()
                    .map(|(i, act)| match i {
                        0 => self.act(*act).to_string(),
                        _ => format!("{:.2} ms later {}", act.2 * 1e3, self.act(*act)),
                    })
                    .collect();
                let rest = match a.rest == self.world.rest.mid() {
                    true => String::new(),
                    false => format!("at {:.1} V: ", a.rest),
                };
                let corner = match a.corner {
                    Corner::Middle => String::new(),
                    corner => format!(", with {corner}"),
                };
                format!("{rest}{}{corner}", acts.join(", "))
            }
        }
    }

    /// Play. `waves`: the enemy gives up after so many waves of 48 attacks in which it found nothing. Finding two things that only do harm
    /// together may take ten.
    pub fn grow(&self, waves: usize) -> Result<Growth, String> {
        let first = Cuts::new();
        let (c, p) = self.make(&first);
        let guest = (self.guest)(&c, &p);
        let signals = guest.has_signals();
        let round = guest.round();
        let names: Vec<String> =
            self.scenes.as_ref().map_or(vec![], |s| s(&c, &p).into_iter().map(|s| s.name).collect());
        let before: BTreeSet<String> = c.check().failed().map(|c| c.to_string()).collect();
        let kept = |path: &str| self.keep.iter().any(|(k, _)| path == k || path.starts_with(&format!("{k}.")));
        let parts: Vec<(String, Vec<Cut>)> = c
            .parts()
            .filter(|p| p.modelled && !kept(&p.path))
            .map(|p| {
                let wire = (p.pins.len() == 2 && !c.joined(p.pins[0], p.pins[1])).then_some(Cut::Wire);
                let others = (0..self.offers.len()).filter(|n| self.offers[*n].path == p.path).map(Cut::Other);
                (p.path.clone(), [Cut::Out].into_iter().chain(wire).chain(others).collect())
            })
            .collect();

        // what it has to stand from the start is what the first one stands: its own scenes and an ordinary day, and what the world asks for
        let own: Vec<Trial> = (0..names.len()).map(Trial::Own).collect();
        let world = self.plain(signals);
        let mut all: Vec<Trial> = own;
        all.extend(world.iter().take(1).cloned());
        let results = self.play(&all.iter().map(|t| (&first, t)).collect::<Vec<_>>())?;
        if let Some((t, w)) = all.iter().zip(&results).find_map(|(t, r)| Some((t, r.wrong.as_ref()?))) {
            return Err(format!("as it is, {} goes wrong: {w}", self.told(t, &names)));
        }

        let mut out = Growth {
            parts: parts.len(),
            gone: vec![],
            stays: vec![],
            found: 0,
            tried: 0,
            weak: vec![],
            cuts: Cuts::new(),
            asked: all,
        };
        let mut why: BTreeMap<String, String> = BTreeMap::new();
        let mut dice = Dice(1);
        // for each limit the attack that came closest to it. (The one closest to any is always the same: the narrowest limit, which nothing moves.)
        let mut near: BTreeMap<String, (f64, Attack)> = BTreeMap::new();
        let mut quiet = 0;
        self.shrink(&parts, &before, &names, &mut out, &mut why)?;
        for n in 0.. {
            let wave: Vec<Trial> = match n {
                0 => world.clone(),
                _ if quiet >= waves || !self.enemy => break,
                _ => {
                    let mut close: Vec<&Attack> = vec![];
                    for (_, a) in near.values().filter(|n| n.0 < CLOSE) {
                        if !close.contains(&a) {
                            close.push(a);
                        }
                    }
                    let attack = |i| match i % 4 {
                        1.. if !close.is_empty() => {
                            self.near(close[dice.below(close.len())], round, &mut dice, signals)
                        }
                        _ => self.any(round, &mut dice, signals),
                    };
                    (0..WAVE).map(attack).map(Trial::Attack).collect()
                }
            };
            out.tried += wave.len();
            let results = self.play(&wave.iter().map(|t| (&out.cuts, t)).collect::<Vec<_>>())?;
            let mut killers = vec![];
            for (t, r) in wave.into_iter().zip(results) {
                match (r.wrong, t) {
                    (Some(_), t) => killers.push(t),
                    (None, Trial::Attack(a)) => {
                        for (what, left) in r.room {
                            if near.get(&what).is_none_or(|n| left < n.0) {
                                near.insert(what, (left, a.clone()));
                            }
                        }
                    }
                    _ => {}
                }
            }
            let mut fair = self.fair(killers, &names, &mut out.weak)?;
            if fair.is_empty() {
                quiet += 1;
                continue;
            }
            quiet = 0;
            // one for each thing that happens is enough: the others come again if they are something else
            let mut seen = BTreeSet::new();
            fair.retain(|t| match t {
                Trial::Attack(a) => seen.insert(a.acts.iter().map(|a| a.0).collect::<Vec<_>>()),
                Trial::Own(_) => true,
            });
            out.found += fair.len();
            for t in fair {
                let t = if n == 0 { t } else { self.simpler(&out.cuts, t)? };
                self.heal(t, &names, &mut out, &mut why)?;
            }
            self.shrink(&parts, &before, &names, &mut out, &mut why)?;
            // (in another circuit something else is close)
            near.clear();
        }
        out.gone = out.cuts.iter().map(|(path, cut)| (path.clone(), self.what(*cut))).collect();
        out.stays = parts
            .iter()
            .filter(|(path, _)| !matches!(out.cuts.get(path), Some(Cut::Out | Cut::Wire)))
            .map(|(path, _)| (path.clone(), why.get(path).cloned().unwrap_or_default()))
            .collect();
        Ok(out)
    }

    /// What the world asks for, one by one: the ordinary day first.
    fn plain(&self, signals: bool) -> Vec<Trial> {
        let rest = self.world.rest.mid();
        let events = (0..self.world.events.len()).filter(|n| can(&self.world.events[*n], signals));
        let corners = [Corner::Middle, Corner::Lows, Corner::Highs];
        let of = |n| corners.map(|corner| Trial::Attack(Attack { rest, acts: vec![(n, 1.0, 0.0)], corner }));
        events.flat_map(of).collect()
    }

    /// Of these the ones that the first circuit stands, a bit worse too.
    fn fair(&self, all: Vec<Trial>, names: &[String], weak: &mut Vec<String>) -> Result<Vec<Trial>, String> {
        let first = Cuts::new();
        let harder: Vec<Trial> = all.iter().map(harder).collect();
        let both: Vec<_> = all.iter().chain(&harder).map(|t| (&first, t)).collect();
        let went = self.play(&both)?;
        let mut out = vec![];
        for (i, t) in all.iter().enumerate() {
            match (&went[i].wrong, &went[all.len() + i].wrong) {
                (None, None) => out.push(t.clone()),
                (Some(w), _) => weak.push(format!("{}: {w}", self.told(t, names))),
                _ => {}
            }
        }
        Ok(out)
    }

    /// Anything that may happen here.
    fn any(&self, round: f64, dice: &mut Dice, signals: bool) -> Attack {
        let events = &self.world.events;
        let usable: Vec<usize> = (0..events.len()).filter(|n| can(&events[*n], signals)).collect();
        let passing: Vec<usize> = usable.iter().copied().filter(|n| !events[*n].stays()).collect();
        let two = dice.roll() < 0.5 && !passing.is_empty();
        let from = if two { &passing } else { &usable };
        let act = |first: bool, dice: &mut Dice| {
            let after = if first { dice.roll() * round } else { on_the_way(1e-4, 0.1, dice.roll()) };
            (from[dice.below(from.len())], if dice.roll() < 0.4 { 1.0 } else { dice.roll() }, after)
        };
        let mut acts = vec![act(true, dice)];
        if two {
            acts.push(act(false, dice));
        }
        Attack { rest: self.rest(dice), acts, corner: any_corner(dice) }
    }

    /// Any voltage at which the supply may be for good while the device has to work.
    fn rest(&self, dice: &mut Dice) -> f64 {
        use crate::guest::Asks;
        let calm = self.world.rest.mid();
        let all = self.world.events.iter().filter(|e| e.stays() && can(e, false) && e.asks == Asks::ToWork);
        let (lo, hi) = all.fold((calm, calm), |(lo, hi), e| (lo.min(e.asked), hi.max(e.asked)));
        if dice.roll() < 0.5 { calm } else { lo + dice.roll() * (hi - lo) }
    }

    /// Something close to one that nearly did it.
    fn near(&self, a: &Attack, round: f64, dice: &mut Dice, signals: bool) -> Attack {
        let mut a = a.clone();
        let other = self.any(round, dice, signals);
        let n = dice.below(a.acts.len());
        match dice.below(6) {
            0 => a.rest = other.rest,
            1 => a.corner = other.corner,
            2 => a.acts[n].1 = (a.acts[n].1 + 0.3 * (dice.roll() - 0.5)).clamp(0.0, 1.0),
            3 => a.acts[n].1 = 1.0,
            // the same once more, or something else on top
            4 if a.acts.len() == 1 && !self.world.events[a.acts[0].0].stays() => {
                let next = if dice.roll() < 0.5 { a.acts[0] } else { other.acts[0] };
                if !self.world.events[next.0].stays() {
                    a.acts.push((next.0, next.1, on_the_way(1e-4, 0.1, dice.roll())));
                }
            }
            _ if n > 0 => a.acts[n].2 = (a.acts[n].2 * on_the_way(0.25, 4.0, dice.roll())).clamp(1e-4, 0.1),
            _ => a.acts[0].2 = dice.roll() * round,
        }
        a
    }

    /// The same with less in it, as long as it still tells the two apart.
    fn simpler(&self, cuts: &Cuts, trial: Trial) -> Result<Trial, String> {
        let Trial::Attack(mut now) = trial else { return Ok(trial) };
        let calm = self.world.rest.mid();
        for step in 0..5 {
            let mut next = now.clone();
            match step {
                0 if next.acts.len() == 2 => drop(next.acts.pop()),
                1 if next.acts.len() == 2 => drop(next.acts.remove(0)),
                2 => next.corner = Corner::Middle,
                3 => next.rest = calm,
                4 => next.acts[0].2 = 0.0,
                _ => {}
            }
            if next == now {
                continue;
            }
            let (t, h) = (Trial::Attack(next.clone()), harder(&Trial::Attack(next.clone())));
            let first = Cuts::new();
            let went = self.play(&[(cuts, &t), (&first, &t), (&first, &h)])?;
            if went[0].wrong.is_some() && went[1].wrong.is_none() && went[2].wrong.is_none() {
                now = next;
            }
        }
        Ok(Trial::Attack(now))
    }

    /// Put back what it takes to stand this.
    fn heal(
        &self,
        killer: Trial,
        names: &[String],
        out: &mut Growth,
        why: &mut BTreeMap<String, String>,
    ) -> Result<(), String> {
        let told = self.told(&killer, names);
        loop {
            let now = self.play(&[(&out.cuts, &killer)])?.remove(0);
            let Some(wrong) = now.wrong else { break };
            let less = |path: &String| {
                let mut cuts = out.cuts.clone();
                cuts.remove(path);
                cuts
            };
            let tries: Vec<(String, Cuts)> = out.cuts.keys().map(|p| (p.clone(), less(p))).collect();
            let went = self.play(&tries.iter().map(|(_, cuts)| (cuts, &killer)).collect::<Vec<_>>())?;
            // the one that heals it, or else the one that helps the most
            let best = tries
                .into_iter()
                .zip(went)
                .max_by(|a, b| a.1.wrong.is_none().cmp(&b.1.wrong.is_none()).then(a.1.left().total_cmp(&b.1.left())));
            let Some(((path, cuts), _)) = best else { break };
            why.insert(path, format!("{told}: {wrong}"));
            out.cuts = cuts;
        }
        // what kills most often comes first from now on
        out.asked.insert(0, killer);
        Ok(())
    }

    /// Take out whatever nothing so far has asked for.
    fn shrink(
        &self,
        parts: &[(String, Vec<Cut>)],
        before: &BTreeSet<String>,
        names: &[String],
        out: &mut Growth,
        why: &mut BTreeMap<String, String>,
    ) -> Result<(), String> {
        for (path, ways) in parts {
            let now = out.cuts.get(path).copied();
            for cut in ways.iter().take_while(|w| Some(**w) != now) {
                let mut cuts = out.cuts.clone();
                cuts.insert(path.clone(), *cut);
                let mut wrong = self.against(&cuts, before);
                // a few at a time: most go wrong at the first
                let mut from = 0;
                while wrong.is_none() && from < out.asked.len() {
                    let some = &out.asked[from..(from + 8).min(out.asked.len())];
                    let went = self.play(&some.iter().map(|t| (&cuts, t)).collect::<Vec<_>>())?;
                    wrong =
                        some.iter().zip(went).find_map(|(t, w)| Some(format!("{}: {}", self.told(t, names), w.wrong?)));
                    from += 8;
                }
                match wrong {
                    None => {
                        out.cuts = cuts;
                        break;
                    }
                    // (without it says more than with a wire instead)
                    Some(w) if *cut == Cut::Out => drop(why.insert(path.clone(), w)),
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }

    /// Send what came out of the game through attacks it has never seen: `seed` has to be another one than 1. `beyond`: with values a bit further out than
    /// their tolerances, as if the models themselves were a bit wrong.
    pub fn judge(&self, growth: &Growth, seed: u64, attacks: usize, beyond: bool) -> Result<Judgement, String> {
        let first = Cuts::new();
        let (signals, round) = {
            let (c, p) = self.make(&first);
            let guest = (self.guest)(&c, &p);
            (guest.has_signals(), guest.round())
        };
        let mut dice = Dice(seed);
        let mut all = vec![];
        for _ in 0..attacks {
            let mut a = self.any(round, &mut dice, signals);
            if beyond {
                a.corner = Corner::Beyond(dice.below(1000) as u32);
            }
            all.push(Trial::Attack(a));
        }
        let went = self.play(&all.iter().map(|t| (&growth.cuts, t)).collect::<Vec<_>>())?;
        let hard: Vec<Trial> = all.iter().map(harder).collect();
        let stood = self.play(&all.iter().chain(&hard).map(|t| (&first, t)).collect::<Vec<_>>())?;
        let fair = |i: usize| stood[i].wrong.is_none() && stood[all.len() + i].wrong.is_none();
        let lost = (0..all.len())
            .filter(|i| fair(*i))
            .filter_map(|i| Some(format!("{}: {}", self.told(&all[i], &[]), went[i].wrong.as_ref()?)));
        Ok(Judgement { lost: lost.collect(), fair: (0..all.len()).filter(|i| fair(*i)).count() })
    }

    /// The circuit that came out of it, to look at it with anything else.
    pub fn circuit(&self, growth: &Growth) -> (Circuit, P) {
        self.make(&growth.cuts)
    }
}

fn any_corner(dice: &mut Dice) -> Corner {
    match dice.below(6) {
        0 | 1 => Corner::Middle,
        2 => Corner::Lows,
        3 => Corner::Highs,
        4 => Corner::Mixed(dice.below(1000) as u32),
        _ => Corner::Beyond(dice.below(1000) as u32),
    }
}

/// The same, a bit worse than it is.
fn harder(t: &Trial) -> Trial {
    match t {
        Trial::Own(_) => t.clone(),
        Trial::Attack(a) => {
            let acts = a.acts.iter().map(|(e, share, after)| (*e, share * (1.0 + SPARE), *after)).collect();
            Trial::Attack(Attack { acts, ..a.clone() })
        }
    }
}

impl fmt::Display for Growth {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(
            f,
            "{} of {} parts changed; {} attacks, {} of them told the two apart",
            self.gone.len(),
            self.parts,
            self.tried,
            self.found
        )?;
        for (path, what) in &self.gone {
            writeln!(f, "  {path}: {what} instead")?;
        }
        for (path, why) in &self.stays {
            writeln!(f, "  {path} stays. Without it: {why}")?;
        }
        Ok(())
    }
}
