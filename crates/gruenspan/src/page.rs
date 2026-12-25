//! A page about a device that nobody has written: what the circuit itself has to say to whoever builds it, buys it or repairs it.
//!
//! A designer writes down what they have thought of. This goes through all that can be asked of a [`Guest`] in some [`Surroundings`], and says each answer as a sentence, be it welcome or not: how far its supply may go, what happens to it there,
//! what each fault does, which faults nobody notices until something else happens, what it draws, and who is close to what they stand. What is the same is said once.
use crate::fault::{Fault, distinct, tells};
use crate::guest::{Asks, Event, Guest, Happens, Surroundings};
use crate::quantity::{amps, volts};
use crate::scene::{PATIENCE, Scene, Verdict};
use crate::sim::{Corner, Sim, each};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// One thing that the circuit has to say.
#[derive(Clone, Debug)]
pub struct Sentence {
    /// What it is about, as a heading.
    pub on: &'static str,
    pub text: String,
}

pub struct Page {
    pub sentences: Vec<Sentence>,
}

/// Who has less than this left to what they stand is close to it.
const CLOSE: f64 = 0.2;

/// What a designer is the least likely to have written.
const LATER: &str = "What breaks unnoticed, and shows later";

const CORNERS: [Corner; 3] = [Corner::Middle, Corner::Lows, Corner::Highs];

fn play(plays: &[(&Scene, Sim)]) -> Result<Vec<Result<Verdict, String>>, String> {
    let decks = plays.iter().map(|(scene, sim)| scene.deck(sim)).collect::<Result<Vec<_>, _>>()?;
    let mut done = BTreeMap::new();
    each(&decks, Some(PATIENCE), |i, result| drop(done.insert(i, plays[i].0.judge(&plays[i].1, result))));
    Ok(done.into_values().collect())
}

/// `a, b or c`.
fn any(names: &[String], word: &str) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [all @ .., last] => format!("{} {word} {last}", all.join(", ")),
    }
}

/// What is the same for two verdicts if they go wrong in the same way: which expectations are missed, whether below or above, and who dies.
type Way = (Vec<(usize, bool, bool)>, Vec<String>);

fn way(scene: &Scene, v: &Verdict) -> Way {
    let mut dead: Vec<String> = v.dead.iter().map(|d| d.0.clone()).collect();
    dead.sort();
    dead.dedup();
    let missed =
        v.unmet.iter().map(|(i, _)| (*i, v.seen[*i].0 < scene.expected[*i].lo, v.seen[*i].1 > scene.expected[*i].hi));
    (missed.collect(), dead)
}

/// The least that is left to any limit, but for those of the parts that are broken themselves.
fn left(v: &Verdict, broken: &BTreeSet<String>) -> f64 {
    let own = |what: &str| what.split_once(": ").is_some_and(|(who, _)| broken.contains(who));
    v.room.iter().filter(|(what, _)| !own(what)).map(|r| *r.1).fold(f64::INFINITY, f64::min)
}

/// The same thing said of several, in the order in which they came: by what they have in common, their names, and how it was with the one where the least was left.
struct Said<K>(Vec<(K, Vec<String>, f64, String)>);

impl<K: PartialEq> Said<K> {
    fn add(&mut self, key: K, names: Vec<String>, left: f64, what: String) {
        match self.0.iter_mut().find(|s| s.0 == key) {
            Some(s) => {
                s.1.extend(names);
                if left < s.2 {
                    (s.2, s.3) = (left, what);
                }
            }
            None => self.0.push((key, names, left, what)),
        }
    }
}

/// Before what is said of the worst of several.
fn worst(names: &[String]) -> &'static str {
    if names.len() > 1 { "at worst " } else { "" }
}

/// A fault that nobody notices on an ordinary day, until something happens.
pub struct Sleeper {
    pub fault: Fault,
    /// Several faults may be the same to the circuit.
    pub names: Vec<String>,
    /// When, in what way, what was left, and what is seen.
    later: Vec<(String, Way, f64, String)>,
}

impl Sleeper {
    /// What wakes it, and what is seen then.
    pub fn wakes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.later.iter().map(|(when, .., what)| (when.as_str(), what.as_str()))
    }
}

/// What breaks unnoticed on an ordinary day, and shows when something happens that the guest stands as long as it is whole.
pub fn asleep(place: &Surroundings, guest: &Guest, faults: &[Fault]) -> Result<Vec<Sleeper>, String> {
    let names = place.happens(guest).into_iter().zip(place.stands(guest)?);
    let stood: Vec<String> = names.filter(|(_, wrong)| wrong.is_none()).map(|h| h.0).collect();
    Ok(Broken::of(place, guest, faults, &stood)?.asleep)
}

struct Broken {
    seen: Said<Way>,
    asleep: Vec<Sleeper>,
    never: Vec<String>,
    untold: Vec<String>,
}

impl Broken {
    fn of(place: &Surroundings, guest: &Guest, faults: &[Fault], stood: &[String]) -> Result<Self, String> {
        let c = guest.circuit();
        let day = guest.day(place.at_rest());
        let all = place.applies(guest);
        let scenes: Vec<(&str, Scene)> = all
            .iter()
            .filter(|h| stood.contains(&h.name))
            .map(|h| (h.name.as_str(), guest.meets(place.at_rest(), h, h.event.asked, Corner::Middle)))
            .collect();
        let (mut untold, mut silent, mut plays, mut whose) = (vec![], vec![], vec![], vec![]);
        for (fault, names, parts) in distinct(c, faults) {
            let shows = |scene: &Scene| tells(c, &scene.sim, scene.sim.beyond_the_bench(fault));
            if shows(&day) {
                plays.push((&day, day.sim.clone().broken(day.sim.beyond_the_bench(fault))));
                whose.push((fault, names, parts));
            } else if scenes.iter().any(|s| shows(&s.1)) {
                // (what nothing else is connected to does nothing by itself, but a hand may come)
                silent.push((fault, names, parts));
            } else {
                untold.extend(names);
            }
        }
        // (that a part suffers from its own fault is no news)
        let others = |v: &mut Verdict, parts: &BTreeSet<String>| v.dead.retain(|d| !parts.contains(&d.0));
        let mut seen = Said(vec![]);
        for ((fault, names, parts), verdict) in whose.into_iter().zip(play(&plays)?) {
            match verdict {
                Err(_) => untold.extend(names),
                Ok(mut v) => {
                    others(&mut v, &parts);
                    match v.held() {
                        true => silent.push((fault, names, parts)),
                        false => seen.add(way(&day, &v), names, left(&v, &parts), day.tell(&v)),
                    }
                }
            }
        }

        let (mut plays, mut whose) = (vec![], vec![]);
        for (n, (fault, ..)) in silent.iter().enumerate() {
            for (when, scene) in &scenes {
                let fault = scene.sim.beyond_the_bench(*fault);
                if !tells(c, &scene.sim, fault) {
                    continue;
                }
                plays.push((scene, scene.sim.clone().broken(fault)));
                whose.push((n, *when));
            }
        }
        let mut later = vec![vec![]; silent.len()];
        for (((n, when), (scene, _)), verdict) in whose.iter().zip(&plays).zip(play(&plays)?) {
            let (_, names, parts) = &silent[*n];
            match verdict {
                Err(_) => untold.extend(names.iter().map(|name| format!("{name} when {when}"))),
                Ok(mut v) => {
                    others(&mut v, parts);
                    if !v.held() {
                        later[*n].push((when.to_string(), way(scene, &v), left(&v, parts), scene.tell(&v)));
                    }
                }
            }
        }
        let (mut asleep, mut never) = (vec![], vec![]);
        for ((fault, names, _), later) in silent.into_iter().zip(later) {
            match later.is_empty() {
                true => never.extend(names),
                false => asleep.push(Sleeper { fault, names, later }),
            }
        }
        Ok(Broken { seen, asleep, never, untold })
    }
}

impl Page {
    /// Whatever can be said of this guest in this place, with these faults. It takes a minute or some.
    pub fn of(place: &Surroundings, guest: &Guest, faults: &[Fault]) -> Result<Page, String> {
        let mut page = Page { sentences: vec![] };
        page.range(place, guest)?;
        let stood = page.events(place, guest)?;
        page.draws(place, guest)?;
        page.broken(place, guest, faults, &stood)?;
        page.harm(place, guest, faults)?;
        // (two readers were asked what of such a page changes what they do. What does, and what no designer had written, stood here)
        page.sentences.sort_by_key(|s| s.on != LATER);
        Ok(page)
    }

    fn say(&mut self, on: &'static str, text: String) {
        self.sentences.push(Sentence { on, text });
    }

    /// How far the supply may go down and up, for as long as one likes.
    fn range(&mut self, place: &Surroundings, guest: &Guest) -> Result<(), String> {
        let rest = place.at_rest();
        for (word, wild) in [("down", 0.0), ("up", 3.0 * rest.volts)] {
            let mut told = vec![];
            for corner in CORNERS {
                let event = Event::for_good("its supply has", volts(rest.volts));
                let world = crate::edge::World::plain("supply", rest.volts, wild, event.show, |level| {
                    guest.meets(rest, &Happens { event: &event, name: String::new(), between: None }, level, corner)
                });
                told.push(world.reach()?.remove(0));
            }
            let worst = |a: f64, b: f64| if wild < rest.volts { a.max(b) } else { a.min(b) };
            let end = told.iter().map(|r| r.holds).reduce(worst).unwrap_or(f64::NAN);
            let why = told.iter().find(|r| r.holds == end).and_then(|r| r.fails.as_ref());
            let why = why.map_or("nothing goes wrong".to_string(), |(at, what)| {
                format!("at {} this goes wrong: {what}", volts(*at))
            });
            let middle = volts(told[0].holds);
            self.say("How far its supply may go", format!("With a supply {word} to {middle} it does all that it should; with the most unlucky parts {word} to {}, and {why}.", volts(end)));
        }
        Ok(())
    }

    /// What happens to it there. Returned are the names of what it stands.
    fn events(&mut self, place: &Surroundings, guest: &Guest) -> Result<Vec<String>, String> {
        let on = "What happens to it";
        let all = place.applies(guest);
        let wrong = place.stands(guest)?;
        let mut stood = vec![];
        for event in &place.events {
            let level = (event.show)(event.asked);
            let (mut good, mut bad) = (vec![], Said(vec![]));
            for (h, wrong) in all.iter().zip(&wrong).filter(|(h, _)| h.event.name == event.name) {
                let between = h.name.strip_prefix(&format!("{}, ", event.name)).unwrap_or_default().to_string();
                match wrong {
                    None => {
                        good.push(between);
                        stood.push(h.name.clone());
                    }
                    Some(what) => bad.add(what.clone(), vec![between], 0.0, what.clone()),
                }
            }
            let joins = |names: &[String]| match names.iter().all(String::is_empty) {
                true => String::new(),
                false => format!(" between {}", any(names, "or between")),
            };
            if !good.is_empty() {
                let then = if event.asks == Asks::ToWork {
                    "it goes on as if nothing was"
                } else {
                    "it stands that, and works again by itself when it is over"
                };
                self.say(on, format!("{} ({level}){}: {then}.", event.name, joins(&good)));
            }
            for (what, names, ..) in bad.0 {
                self.say(on, format!("{} ({level}){}: this goes wrong: {what}.", event.name, joins(&names)));
            }
        }
        // who is close to what they stand
        let scenes: Vec<Scene> = all
            .iter()
            .filter(|h| stood.contains(&h.name))
            .flat_map(|h| CORNERS.map(|c| guest.meets(place.at_rest(), h, h.event.asked, c)))
            .collect();
        let plays: Vec<_> = scenes.iter().map(|s| (s, s.sim.clone())).collect();
        let mut close: BTreeMap<String, (f64, String)> = BTreeMap::new();
        for (scene, verdict) in scenes.iter().zip(play(&plays)?) {
            // (an expectation has the limits that somebody has thought of: only those of parts are meant)
            let room = verdict.map(|v| v.room).unwrap_or_default();
            for (what, left) in room.into_iter().filter(|(what, _)| scene.expected.iter().all(|e| e.what != *what)) {
                let least = close.entry(what).or_insert((f64::INFINITY, String::new()));
                if left < least.0 {
                    *least = (left, scene.name.clone());
                }
            }
        }
        for (what, (left, when)) in close.into_iter().filter(|c| c.1.0 < CLOSE) {
            self.say(
                "Who is close to what they stand",
                format!("{what}: {:.0} % are left to its limit when {when}.", left * 100.0),
            );
        }
        Ok(stood)
    }

    fn draws(&mut self, place: &Surroundings, guest: &Guest) -> Result<(), String> {
        let on = "What it draws";
        let rest = place.at_rest();
        let amps_of = |rounds: bool| -> Result<(f64, f64), String> {
            let scene = guest.day(rest);
            let sim = if rounds { scene.sim.clone() } else { guest.idle(rest) };
            let deck = scene.deck(&sim)?;
            let mut out = Err(String::new());
            each(&[deck], Some(PATIENCE), |_, result| {
                out = sim.traces(result).map(|t| {
                    let v = t.of(guest.supply()).between(scene.time.mid() - guest.round(), scene.time.mid());
                    ((rest.volts - v.mean()) / rest.ohms, (rest.volts - v.min()) / rest.ohms)
                });
            });
            out
        };
        let (mean, most) = amps_of(true)?;
        self.say(
            on,
            format!(
                "On an ordinary day it takes {} from its supply in the mean, and up to {}.",
                amps(mean),
                amps(most)
            ),
        );
        self.say(on, format!("While nobody does anything with it, it takes {}.", amps(amps_of(false)?.0)));
        Ok(())
    }

    /// What each fault does, and which of those that nobody notices do harm later.
    fn broken(
        &mut self,
        place: &Surroundings,
        guest: &Guest,
        faults: &[Fault],
        stood: &[String],
    ) -> Result<(), String> {
        let found = Broken::of(place, guest, faults, stood)?;
        for (_, names, _, what) in found.seen.0 {
            let text = format!("{}: {}{what}.", any(&names, "or"), worst(&names));
            self.say("What is seen at once when something breaks", text);
        }
        let mut said = Said(vec![]);
        for Sleeper { names, later, .. } in found.asleep {
            let mut by = Said(vec![]);
            for (when, way, left, what) in &later {
                by.add(way.clone(), vec![when.clone()], *left, what.clone());
            }
            let text = by.0.iter().map(|(_, when, _, what)| format!("when {}: {}{what}", any(when, "or"), worst(when)));
            let key: Vec<_> = later.iter().map(|(when, way, ..)| (when.clone(), way.clone())).collect();
            let least = later.iter().map(|l| l.2).fold(f64::INFINITY, f64::min);
            said.add(key, names, least, text.collect::<Vec<_>>().join("; and "));
        }
        for (_, names, _, what) in said.0 {
            let worst = if names.len() > 1 { ", and this is the worst of them" } else { "" };
            let text = format!("{}: on an ordinary day nobody notices. But {what}{worst}.", any(&names, "or"));
            self.say(LATER, text);
        }
        if !found.never.is_empty() {
            let all = found.never.join(", ");
            let text = format!(
                "Whatever happens there, as far as anybody can tell it goes on as before with each of these: {all}."
            );
            self.say("What nobody ever notices", text);
        }
        if !found.untold.is_empty() {
            let text = format!("Nobody can tell what these do: {}.", found.untold.join(", "));
            self.say("What nobody can tell", text);
        }
        Ok(())
    }

    /// What it does to the place.
    fn harm(&mut self, place: &Surroundings, guest: &Guest, faults: &[Fault]) -> Result<(), String> {
        if place.demands.is_empty() {
            return Ok(());
        }
        let on = "What it does to where it is";
        let suffers = place.suffers(guest, faults)?;
        for (what, draws, bears) in &suffers.whole {
            let word = if draws.mid() > bears.mid() { "that is too much" } else { "that is allowed" };
            self.say(
                on,
                format!("If {what}: with nothing broken it draws {draws}, and {word}, as the limit is {bears}."),
            );
        }
        for (what, by, seen) in suffers.by.iter().filter(|b| b.1 != ["nothing broken"]) {
            self.say(on, format!("{}: {what}, {seen}.", any(by, "or")));
        }
        Ok(())
    }
}

/// In Markdown, each sentence under what it is about, with a number.
impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut on = "";
        for (i, s) in self.sentences.iter().enumerate() {
            if s.on != on {
                on = s.on;
                writeln!(f, "\n## {on}\n")?;
            }
            writeln!(f, "{}. {}", i + 1, s.text)?;
        }
        Ok(())
    }
}
