//! Versions that mean something.
//!
//! Whoever takes a block from somebody else does not want to look into it, and wants to get the next version without fear. For
//! programs there is an agreement for that, [semantic versioning](https://semver.org): the number says whether something that worked may
//! stop working. Its weak spot is that a human says so. A circuit can be asked: how far does it go, and what is the worst that
//! any single fault in it does to its neighbours? A [`Record`] holds that, and lies beside the block like a lock file. The next
//! version is held against it, and what comes out is the least that the number has to change.
//!
//! Only what can be seen from outside counts. Which parts are in it, and how many, is the block's own business.
use crate::fault::sabotage;
use crate::guest::{Guest, Surroundings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// What a block has proven to do in one place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub version: String,
    /// The surroundings.
    pub place: String,
    /// By event.
    pub goes: BTreeMap<String, Goes>,
    /// By expectation.
    pub shows: BTreeMap<String, Shows>,
}

/// How far it goes when something happens.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Goes {
    /// It stood what the surroundings ask for, at the ends of all tolerances too.
    pub stood: bool,
    pub calm: f64,
    /// The last level it was known to stand.
    pub to: f64,
    /// That was the end of the scale.
    pub end: bool,
}

/// What one sees of it from outside, from its lowest to its highest.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shows {
    /// What it promises. `None`: without a limit.
    pub allowed: (Option<f64>, Option<f64>),
    pub on_a_day: (f64, f64),
    /// The most that any single fault in it makes of that.
    pub broken: (f64, f64),
}

/// How much a change matters to whoever uses the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    /// All that was asked for or promised is as it was. What was there beyond that may have moved.
    Patch,
    /// It does more than before, and nothing less.
    Minor,
    /// Something that worked with the old one may not work with the new one.
    Major,
}

/// What is different, and what that means.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub because: Vec<(Weight, String)>,
}

/// Less than this share is no difference: the search for a limit has its steps, and the solver its errors.
const BLUR: f64 = 0.02;

impl Record {
    /// Try it out: in all that happens there, and with every single fault on an ordinary day.
    pub fn of(guest: &Guest, version: &str, place: &Surroundings) -> Result<Record, String> {
        let stay = place.receive(guest)?;
        let mut goes = BTreeMap::new();
        for (met, happens) in stay.met.iter().zip(place.applies(guest)) {
            let event = happens.event;
            let (to, end) = met.reach.as_ref().map_or((f64::NAN, false), |r| (r.holds, r.fails.is_none()));
            let to = if to.is_nan() { event.calm } else { to };
            goes.insert(met.event.clone(), Goes { stood: met.wrong.is_none(), calm: event.calm, to: round(to), end });
        }
        let day = guest.day(place.at_rest());
        let c = guest.circuit();
        let broken = sabotage(c, std::slice::from_ref(&day), &c.faults(""))?;
        let healthy = day.play()?;
        let mut shows = BTreeMap::new();
        for (i, e) in day.expected.iter().enumerate() {
            let all = broken.cases.iter().flat_map(|c| &c.scenes).flatten().map(|v| v.seen[i]);
            let all = all.filter(|(lo, hi)| lo.is_finite() && hi.is_finite());
            let worst = all.fold(healthy.seen[i], |a, b| (a.0.min(b.0), a.1.max(b.1)));
            let limit = |x: f64| x.is_finite().then(|| round(x));
            // (1e-19 A are nothing where amperes are asked for)
            let clean = |x: f64| if x.abs() < 1e-5 * e.size() { 0.0 } else { round(x) };
            let both = |r: (f64, f64)| (clean(r.0), clean(r.1));
            let allowed = (limit(e.lo), limit(e.hi));
            shows.insert(e.what.clone(), Shows { allowed, on_a_day: both(healthy.seen[i]), broken: both(worst) });
        }
        Ok(Record { version: version.into(), place: place.name.clone(), goes, shows })
    }

    /// What it means for whoever uses this one to get that one.
    pub fn to(&self, new: &Record) -> Change {
        let mut because = vec![];
        let mut say = |weight, text: String| because.push((weight, text));
        for (event, old) in &self.goes {
            let Some(new) = new.goes.get(event) else {
                say(Weight::Major, format!("{event}: nobody has tried that any more"));
                continue;
            };
            match (old.stood, new.stood) {
                (true, false) => say(Weight::Major, format!("{event}: it does not stand that any more")),
                (false, true) => say(Weight::Minor, format!("{event}: it stands that now")),
                _ => {}
            }
            // how much farther from calm than the old one
            let (was, is) = ((old.to - old.calm).abs(), (new.to - old.calm).abs());
            if is < was * (1.0 - BLUR) {
                // beyond what is asked for nobody has promised anything: what is there is good to have, and may go again
                say(
                    if new.stood { Weight::Patch } else { Weight::Major },
                    format!("{event}: only to {}, and not to {}", new.to, old.to),
                );
            } else if is > was * (1.0 + BLUR) {
                say(Weight::Minor, format!("{event}: to {}, and not only to {}", new.to, old.to));
            }
        }
        for event in new.goes.keys().filter(|e| !self.goes.contains_key(*e)) {
            say(Weight::Minor, format!("{event}: tried for the first time"));
        }
        for (what, old) in &self.shows {
            let Some(new) = new.shows.get(what) else {
                say(Weight::Major, format!("{what}: not promised any more"));
                continue;
            };
            let ends = |s: &Shows| (s.allowed.0.unwrap_or(f64::NEG_INFINITY), s.allowed.1.unwrap_or(f64::INFINITY));
            // (what has no limit on one side has no width)
            let width = |(a, b): (f64, f64)| if (b - a).is_finite() { b - a } else { 0.0 };
            let sides = [
                ("promised", ends(old), ends(new), BLUR * width(ends(old))),
                ("with a fault in it", old.broken, new.broken, BLUR * (old.broken.1 - old.broken.0)),
            ];
            for (when, (a, b), (c, d), blur) in sides {
                let text = |more| format!("{what}, {when}: {more} {c} to {d}, and not {a} to {b}");
                if c < a - blur || d > b + blur {
                    say(Weight::Major, text("now"));
                } else if c > a + blur || d < b - blur {
                    say(Weight::Minor, text("only"));
                }
            }
            let (a, b) = old.on_a_day;
            let (c, d) = new.on_a_day;
            let blur = BLUR * a.abs().max(b.abs());
            if (c - a).abs() > blur || (d - b).abs() > blur {
                // it was never promised to stay where it was within what is allowed
                say(Weight::Patch, format!("{what}: {c} to {d}, and not {a} to {b}, within what is promised"));
            }
        }
        for what in new.shows.keys().filter(|w| !self.shows.contains_key(*w)) {
            say(Weight::Minor, format!("{what}: promised for the first time"));
        }
        because.sort_by_key(|b| std::cmp::Reverse(b.0));
        Change { because }
    }

    /// May this version take the place of that one under its number? If not, why, and which number would do.
    pub fn follows(&self, old: &Record) -> Result<(), String> {
        let change = old.to(self);
        if change.weight() == Weight::Patch && numbers(&self.version)? >= numbers(&old.version)? {
            return Ok(());
        }
        let least = change.weight().after(&old.version)?;
        match numbers(&self.version)? >= numbers(&least)? {
            true => Ok(()),
            false => Err(format!("{} after {} is too little: {least} at least\n{change}", self.version, old.version)),
        }
    }

    /// Hold it against the record kept in this file, or, where the environment variable `GRUENSPAN_KEEP` is set, keep it there instead: that is for
    /// the moment at which a version goes out.
    pub fn check(&self, file: &std::path::Path) -> Result<(), String> {
        let name = file.display();
        if std::env::var_os("GRUENSPAN_KEEP").is_some() {
            return std::fs::write(file, self.text()).map_err(|e| format!("{name}: {e}"));
        }
        let old = std::fs::read_to_string(file).map_err(|e| format!("{name}: {e}"))?;
        self.follows(&Record::read(&old).map_err(|e| format!("{name}: {e}"))?)
    }

    pub fn text(&self) -> String {
        serde_json::to_string_pretty(self).expect("a record is plain data") + "\n"
    }

    pub fn read(text: &str) -> Result<Record, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }
}

/// Three digits: more is not known, and would make a new record of every new version of ngspice.
fn round(x: f64) -> f64 {
    format!("{x:.2e}").parse().expect("a number written is one that can be read")
}

fn numbers(version: &str) -> Result<[u64; 3], String> {
    let all: Vec<u64> = version.split('.').filter_map(|n| n.parse().ok()).collect();
    all.try_into().map_err(|_| format!("{version:?} is no version: it takes three numbers"))
}

impl Weight {
    /// The next number, as cargo reads it: before 1.0 the second one is what may break something.
    pub fn after(self, version: &str) -> Result<String, String> {
        let [a, b, c] = numbers(version)?;
        let next = match (self, a, b) {
            (Weight::Major, 0, 0) => [0, 0, c + 1],
            (Weight::Major, 0, _) => [0, b + 1, 0],
            (Weight::Major, ..) => [a + 1, 0, 0],
            (Weight::Minor, 1.., _) => [a, b + 1, 0],
            _ => [a, b, c + 1],
        };
        Ok(next.map(|n| n.to_string()).join("."))
    }
}

impl Change {
    pub fn weight(&self) -> Weight {
        self.because.iter().map(|b| b.0).max().unwrap_or(Weight::Patch)
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (weight, text) in &self.because {
            let sign = match weight {
                Weight::Major => "breaks",
                Weight::Minor => "better",
                Weight::Patch => "inside",
            };
            writeln!(f, "  {sign}  {text}")?;
        }
        Ok(())
    }
}
