//! The steps of the round. Nothing in here knows your board: you should not have to change it, but you may.
#![allow(dead_code)]
use crate::board;
use gruenspan::fault::{Fault, sabotage};
use gruenspan::guest::Guest;
use gruenspan::pairs::play;
use gruenspan::prelude::*;
use gruenspan::scene::{Scene, Verdict};
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan::{Pins, State, Unit};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// A circuit whose nets are found by their names.
#[derive(Default)]
pub struct Board {
    pub c: Circuit,
    nets: BTreeMap<String, Node>,
}

/// gruenspan allows neither dots nor spaces in a name.
fn plain(net: &str) -> String {
    net.replace(['.', ' '], "_")
}

impl Board {
    pub fn net(&mut self, name: &str) -> Node {
        let (name, c) = (plain(name), &mut self.c);
        *self.nets.entry(name.clone()).or_insert_with(|| c.node(&name))
    }

    /// A part with the nets of its pins. `"5V GND"`: in the order of its table. `"1=5V 2,7=GND FB=FB 9=nc"`: by pad, by the datasheet's name or by field.
    /// `nc`: left open on purpose, as the netlist says. What is not named at all `check` complains of.
    #[track_caller]
    pub fn put<P: Part>(&mut self, name: &str, part: P, pins: &str) -> Placed<P> {
        let placed = self.c.part(name, part);
        for (i, word) in pins.split_whitespace().enumerate() {
            let (keys, net) = word.split_once('=').unwrap_or(("", word));
            let find = |key: &str| {
                let is = |of: fn(&gruenspan::PinInfo, &str) -> bool| P::Pins::TABLE.iter().position(|t| of(t, key));
                is(|t, k| t.pads.iter().any(|p| p.trim_matches('"') == k)).or(is(|t, k| t.name == k || t.field == k))
            };
            let at = if keys.is_empty() {
                vec![(i < P::Pins::TABLE.len()).then_some(i)]
            } else {
                keys.split(',').map(find).collect()
            };
            for at in at {
                let field = P::Pins::TABLE[at.unwrap_or_else(|| panic!("{name} has no such pin: {word}"))].field;
                let pin = self.c.pin(&format!("{name}.{field}")).expect("it has just been added");
                if net == "nc" {
                    self.c.open([pin]);
                } else {
                    let node = self.net(net);
                    self.c.join((node, pin));
                }
            }
        }
        placed
    }

    /// `U2.int` is a pin, `5V` a net.
    #[track_caller]
    pub fn at(&self, name: &str) -> Node {
        let found = self.c.pin(name).map(Node::from).or(self.nets.get(&plain(name)).copied());
        found.unwrap_or_else(|| panic!("no pin and no net is called {name}"))
    }

    #[track_caller]
    pub fn pin(&self, name: &str) -> Pin {
        self.c.pin(name).unwrap_or_else(|| panic!("no pin is called {name}"))
    }

    /// Something that a datasheet asks and that is a yes or a no.
    pub fn asks(&mut self, what: &str, is: bool, why: &str) {
        self.c.claim(what, ratio(f64::from(is)), ratio(1.0)).why(why);
    }
}

/// Something by which one can tell that the board works: it has to be so for as long as it does.
pub struct Look {
    pub what: &'static str,
    /// `3V3`: a net or a pin against ground. `U2.vdd U2.gnd`: from the second to the first. `-> D1.a`: the current into a pin.
    pub at: &'static str,
    pub from: f64,
    pub to: f64,
}

impl Look {
    pub fn seen(&self, b: &Board, t: &Traces, from: f64, till: f64) -> (f64, f64) {
        match self.at.split_whitespace().collect::<Vec<_>>()[..] {
            ["->", pin] => t.current(b.pin(pin)).between(from, till).range(),
            [a, b_] => t.across(b.at(a), b.at(b_)).between(from, till).range(),
            [a] => t.of(b.at(a)).between(from, till).range(),
            _ => panic!("{}: what is {}?", self.what, self.at),
        }
    }
    fn amps(&self) -> bool {
        self.at.starts_with("->")
    }
}

/// Where a supply comes in, best by a pin of its plug, so that a loose pin there is tried too. Its least, usual and most volts, and what is in series.
pub struct Supply {
    pub at: &'static str,
    pub volts: [f64; 3],
    pub ohms: f64,
}

type Seen<'a> = Rc<dyn Fn(&Traces) -> (f64, f64) + 'a>;
type Asks<'a> = (String, Rc<dyn Fn(f64, f64) -> String>, (f64, f64), Seen<'a>, bool);

/// What is done to the board, and what is asked of it then. In seconds. `steady`: the stretch that would go on for ever.
#[derive(Clone)]
pub struct Story<'a> {
    pub name: String,
    pub sim: Sim<'a>,
    pub long: f64,
    pub steady: (f64, f64),
    asks: Vec<Asks<'a>>,
}

impl<'a> Story<'a> {
    pub fn new(name: &str, sim: Sim<'a>, long: f64, steady: (f64, f64)) -> Self {
        Story { name: name.into(), sim, long, steady, asks: vec![] }
    }

    pub fn expect<U: Unit>(
        mut self,
        what: &str,
        allowed: Quantity<U>,
        seen: impl Fn(&Traces) -> (f64, f64) + 'a,
    ) -> Self {
        let show = |lo, hi| Quantity::<U>::new(lo, hi).to_string();
        let amps = U::SYMBOL == "A";
        self.asks.push((what.into(), Rc::new(show), (allowed.lo, allowed.hi), Rc::new(seen), amps));
        self
    }

    /// All that `board::LOOKS` has, in this stretch.
    pub fn works(self, b: &'a Board, from: f64, till: f64) -> Self {
        board::LOOKS.iter().fold(self, |s, l| {
            let seen = move |t: &Traces| l.seen(b, t, from, till);
            if l.amps() {
                s.expect(l.what, amps(l.from).to(l.to), seen)
            } else {
                s.expect(l.what, volts(l.from).to(l.to), seen)
            }
        })
    }

    /// The same on another bench: something broken, or old.
    pub fn with(self, how: &str, what: impl FnOnce(Sim<'a>) -> Sim<'a>) -> Self {
        Story { name: format!("{}, {how}", self.name), sim: what(self.sim), ..self }
    }

    pub fn scene(&self) -> Scene<'a> {
        let step = seconds(self.long / 1500.0);
        let scene = Scene::new(&self.name, self.sim.clone(), seconds(self.long), step, self.steady);
        self.asks.iter().fold(scene, |scene, (what, _, (lo, hi), seen, is_amps)| {
            let seen = seen.clone();
            if *is_amps {
                scene.expect(what, amps(*lo).to(*hi), move |t| seen(t))
            } else {
                scene.expect(what, volts(*lo).to(*hi), move |t| seen(t))
            }
        })
    }

    /// With values in the middle, all low, all high, and so many mixtures. One that has no solution does not take the others with it.
    pub fn runs(&self, mixed: u32) -> Vec<Traces<'a>> {
        let (long, step) = (seconds(self.long), seconds(self.long / 1500.0));
        self.sim.clone().corners(mixed, long, step).unwrap_or_else(|_| {
            let one = |c| self.sim.clone().metered().at(c).run(long, step);
            let all = Corner::all(mixed).into_iter().map(|c| (c, one(c)));
            all.filter_map(|(c, run)| run.map_err(|e| println!("  ?? no solution with {c}: {e}")).ok()).collect()
        })
    }
}

/// How the supplies come and go: for each the volts and what is in series. `whole`: in the end all are there.
pub struct Way {
    pub name: String,
    pub waves: Vec<(Wave, Wave)>,
    pub whole: bool,
    pub long: f64,
}

const AWAY: f64 = 1e9;

/// All at once, at their least and at their most, slowly, each order, each away, each at 0 V, each leaving.
pub fn ways() -> Vec<Way> {
    let (all, settles) = (board::SUPPLIES, board::SETTLES);
    let there =
        |s: &Supply, volts: f64, at: f64, within: f64| (Wave::step(0.0, volts, at, within), Wave::Steady(s.ohms));
    let way = |name: String, waves, whole, long| Way { name, waves, whole, long };
    let mut out = vec![];
    for (i, name) in ["at their least", "as usual", "at their most"].into_iter().enumerate() {
        let waves = all.iter().map(|s| there(s, s.volts[i], 0.0, 1e-4)).collect();
        out.push(way(format!("supplies {name}"), waves, true, 2.0 * settles));
    }
    let slow = all.iter().map(|s| there(s, s.volts[1], 0.0, 0.1)).collect();
    out.push(way("supplies come within 0.1 s".into(), slow, true, 0.1 + settles));
    if all.len() > 1 {
        for (n, one) in all.iter().enumerate() {
            let order = |first: bool| {
                let at = |i: usize| if (i == n) == first { 0.0 } else { settles };
                all.iter().enumerate().map(|(i, s)| there(s, s.volts[1], at(i), 1e-4)).collect()
            };
            out.push(way(format!("{} comes first", one.at), order(true), true, 2.0 * settles));
            if all.len() > 2 {
                out.push(way(format!("{} comes last", one.at), order(false), true, 2.0 * settles));
            }
        }
    }
    for (n, one) in all.iter().enumerate() {
        let but = |this: (Wave, Wave)| {
            let other = |(i, s): (usize, &Supply)| if i == n { this.clone() } else { there(s, s.volts[2], 0.0, 1e-4) };
            all.iter().enumerate().map(other).collect::<Vec<_>>()
        };
        let (name, v, ohm) = (one.at, one.volts[1], one.ohms);
        if all.len() > 1 {
            out.push(way(
                format!("{name} is not connected"),
                but((Wave::Steady(0.0), Wave::Steady(AWAY))),
                false,
                settles,
            ));
            out.push(way(format!("{name} is at 0 V"), but((Wave::Steady(0.0), Wave::Steady(ohm))), false, settles));
        }
        let gone = Wave::Points(vec![(0.0, ohm), (settles, ohm), (settles + 1e-5, AWAY)]);
        let volts = Wave::step(0.0, v, 0.0, 1e-4);
        out.push(way(format!("{name} is pulled out"), but((volts, gone)), false, 3.0 * settles));
        let pulse =
            Wave::Points(vec![(0.0, 0.0), (1e-4, v), (settles, v), (settles + 1e-3, 0.0), (2.0 * settles, 0.0)]);
        out.push(way(format!("{name} goes to 0 V"), but((pulse, Wave::Steady(ohm))), false, 2.0 * settles));
    }
    out
}

/// One of these with the board at work, asked to work where all is there in the end, and else only to live.
pub fn story<'a>(b: &'a Board, w: &Way) -> Story<'a> {
    let from = w.long - board::ROUND;
    let sim = board::SUPPLIES
        .iter()
        .zip(&w.waves)
        .fold(Sim::new(&b.c), |sim, (s, (volts, ohms))| sim.drive_through(b.at(s.at), volts.clone(), ohms.clone()));
    let story = Story::new(&w.name, board::busy(b, sim, &[from]), w.long, (from, w.long));
    if w.whole { story.works(b, from, w.long) } else { story }
}

/// An ordinary day, the board's own stories, and an ordinary day with each jumper closed.
pub fn stories(b: &Board) -> Vec<Story<'_>> {
    let day = || {
        let usual = ways().into_iter().find(|w| w.name == "supplies as usual").expect("there is one");
        story(b, &usual)
    };
    let set = |s: &Fault| day().with(&format!("{} on purpose", s.name(&b.c)), |sim| sim.broken(*s));
    [day()].into_iter().chain(board::stories(b)).chain(b.c.settings().iter().map(set)).collect()
}

/// All ways of its supplies too: what guards against one of them shows only there.
pub fn everything(b: &Board) -> Vec<Story<'_>> {
    stories(b).into_iter().chain(ways().iter().filter(|w| w.name != "supplies as usual").map(|w| story(b, w))).collect()
}

/// The board as something that can be sent anywhere. Its first supply is the one that the place has; the others are there all the time.
pub fn guest(b: &Board) -> Guest<'_> {
    let (first, others) = board::SUPPLIES.split_first().expect("a board has a supply");
    let guest =
        Guest::new(&b.c, b.at(first.at), seconds(board::SETTLES), seconds(board::ROUND)).busy(move |sim, rounds| {
            let sim = others
                .iter()
                .fold(sim, |sim, s| sim.drive_behind(b.at(s.at), Wave::step(0.0, s.volts[1], 0.0, 1e-4), ohms(s.ohms)));
            board::busy(b, sim, rounds)
        });
    let guest = board::LOOKS.iter().fold(guest, |g, l| {
        let seen = move |t: &Traces, from, till| l.seen(b, t, from, till);
        if l.amps() {
            g.always(l.what, amps(l.from).to(l.to), seen)
        } else {
            g.always(l.what, volts(l.from).to(l.to), seen)
        }
    });
    let guest = board::SIGNALS.iter().fold(guest, |g, s| g.signal(b.at(s)));
    board::REACHED.iter().fold(guest, |g, s| g.reached(s, b.at(s)))
}

/// Play a story at the ends of all tolerances, and say what goes wrong. With `all`: everything that was held against a limit.
/// With `nets`: what each net has in the steady stretch, over all runs.
pub fn tell(b: &Board, story: &Story, mixed: u32, all: bool, nets: bool) {
    println!("== {}", story.name);
    let runs = story.runs(mixed);
    for (what, show, (lo, hi), seen, _) in &story.asks {
        let each: Vec<_> = runs.iter().map(|t| (seen(t), t.corner)).collect();
        let (a, z) = each.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |r, x| (r.0.min(x.0.0), r.1.max(x.0.1)));
        let bad = each.iter().find(|((a, z), _)| !(lo <= a && a <= z && z <= hi));
        if all || bad.is_some() {
            let with = bad.map_or("ok".into(), |x| format!("WRONG, with {}", x.1));
            println!("  {what}: {}, allowed {}: {with}", show(a, z), show(*lo, *hi));
        }
    }
    let report = stands(&runs, story.steady);
    for claim in &report.claims {
        if all || claim.state() == State::Failed {
            println!("  {claim}");
        }
    }
    println!(
        "  {} limits held, {} not",
        report.claims.len() - report.count(State::Failed) - report.count(State::NotChecked),
        report.count(State::Failed)
    );
    if nets {
        for (name, node) in &b.nets {
            let seen = runs.iter().filter_map(|t| Some(t.get(*node)?.between(story.steady.0, story.steady.1).range()));
            let Some((lo, hi)) = seen.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else { continue };
            println!("  {name:>12} {}", volts(lo).to(hi));
        }
    }
}

/// What the report cannot say anything of: parts of which nobody has said what they stand, limits that no net tells of, numbers without a page.
pub fn silent(b: &Board) {
    let day = &stories(b)[0];
    let (report, numbers) = (stands(&day.runs(0), day.steady), b.c.check());
    let known: BTreeSet<_> = report.claims.iter().map(|c| c.path.to_string()).collect();
    let parts = b.c.parts().into_iter().map(|p| p.path.to_string()).filter(|p| !known.contains(p));
    println!("Nobody has said what these stand: {}", parts.collect::<Vec<_>>().join(", "));
    report.claims.iter().filter(|c| c.state() == State::NotChecked).for_each(|c| println!("{c}"));
    println!("Numbers without a page:");
    let all: BTreeSet<_> = [&report, &numbers].iter().flat_map(|r| r.unchecked().into_keys()).collect();
    all.iter().for_each(|u| println!("- {u}"));
}

/// Every single fault in every story, with all values in the middle. A board that goes wrong with nothing broken is no obstacle: then what counts
/// is what goes wrong more. (`sabotage` itself refuses such a board, and as soon as a fault shows in some of the scenes only, its `effects` and
/// `idle` take one scene for another. So the plays are counted here.)
pub fn faults(b: &Board, stories: &[Story], under: &str) -> Result<(), String> {
    let (scenes, faults): (Vec<Scene>, _) = (stories.iter().map(Story::scene).collect(), b.c.faults(under));
    // it is still good for this: what do the models take no notice of? (for one microsecond, so that nothing can go wrong)
    let blinks = stories.iter().map(|s| Scene::new(&s.name, s.sim.clone(), seconds(1e-6), seconds(1e-7), (0.0, 1e-6)));
    let blind = sabotage(&b.c, &blinks.collect::<Vec<_>>(), &faults)?;
    let blind: BTreeSet<&str> = blind.untold().into_iter().collect();

    let lots: Vec<Vec<Fault>> = [vec![]].into_iter().chain(faults.iter().map(|f| vec![*f])).collect();
    let played = play(&b.c, &scenes, &lots)?;
    // (who and which limit, and how that is said)
    let all = |v: &Verdict, story: &Story| -> BTreeMap<String, String> {
        let limit = |how: &str| how.split(": ").next().unwrap_or("").to_string();
        let dead = v.dead.iter().map(|(who, how)| (format!("{who} {}", limit(how)), format!("{who} {how}")));
        let unmet = v.unmet.iter().map(|(i, seen)| (story.asks[*i].0.clone(), format!("{}: {seen}", story.asks[*i].0)));
        unmet.chain(dead).collect()
    };
    for (whole, story) in played[0].iter().zip(stories) {
        match whole {
            Ok(v) if v.held() => {}
            Ok(v) => println!(
                "with nothing broken, in {}: {}",
                story.name,
                all(v, story).into_values().collect::<Vec<_>>().join("; ")
            ),
            Err(why) => println!("?? with nothing broken, {} has no solution: {why}", story.name),
        }
    }
    // the same trouble in several stories, and of several faults, is said once
    let mut does: Vec<(Vec<String>, Vec<String>, Vec<String>)> = vec![];
    let mut nothing = vec![];
    for (fault, verdicts) in faults.iter().zip(&played[1..]) {
        let (name, mut seen) = (fault.name(&b.c), BTreeMap::new());
        for ((v, whole), story) in verdicts.iter().zip(&played[0]).zip(stories) {
            let before = whole.as_ref().map(|v| all(v, story)).unwrap_or_default();
            let now = v.as_ref().map_or([("?".into(), "no solution".into())].into(), |v| all(v, story));
            for (key, how) in now.into_iter().filter(|(k, _)| !before.contains_key(k)) {
                seen.entry(key).or_insert(format!("{how} ({})", story.name));
            }
        }
        let keys: Vec<String> = seen.keys().cloned().collect();
        match does.iter_mut().find(|d| d.1 == keys) {
            _ if blind.contains(name.as_str()) => {}
            _ if keys.is_empty() => nothing.push(name),
            Some(same) => same.0.push(name),
            None => does.push((vec![name], keys, seen.into_values().collect())),
        }
    }
    for (names, _, how) in does {
        println!("- {}: {}", names.join(", "), how.join("; "));
    }
    println!("\nNobody notices: {}", nothing.join(", "));
    println!("\nNo model takes notice of: {}", blind.into_iter().collect::<Vec<_>>().join(", "));
    Ok(())
}
