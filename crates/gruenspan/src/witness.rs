//! What a part is worth as a witness.
//!
//! A part can be there for two reasons. It does a job: without it something goes wrong that somebody asks for. Or it does none, and only by it the
//! device notices when another one is broken. Who asks only for the job takes the second kind out, and never hears of what is lost.
//!
//! So a circuit is tried with each fault there is, twice: what goes wrong then (its [scenes](crate::scene::Scene)), and whether the chip on it sees
//! anything amiss ([`Insider::blind`]). The bad ones are those that do harm and that it does not see. If there are more of them without a part, that part is a
//! witness. If there are fewer, it is a burden: it brings more of them than it shows. In the language of functional safety these are dangerous undetected faults, and as there, a
//! witness that is itself broken counts as well.
//!
//! A fault counts by the share of situations in which it goes unnoticed: a line that is cut and looks like one that is off is noticed only while it should be on. Otherwise all faults count the same,
//! as nobody has said how often each one happens.
use crate::circuit::Circuit;
use crate::fault::sabotage;
use crate::know::Insider;
use crate::scene::Scene;
use crate::sim::Corner;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

type ScenesOf<'w, P> = Box<dyn for<'a> Fn(&'a Circuit, &'a P) -> Vec<Scene<'a>> + 'w>;
type InsiderOf<'w, P> = Box<dyn for<'a> Fn(&'a Circuit, &'a P) -> Insider<'a> + 'w>;

/// Where witnesses are heard: a circuit, what is expected of it, and the chip that looks at it from inside.
pub struct Court<'w, P> {
    build: Box<dyn Fn(&mut Circuit) -> P + 'w>,
    scenes: ScenesOf<'w, P>,
    insider: InsiderOf<'w, P>,
    corners: Vec<Corner>,
    whole: u32,
}

/// Less than this share of a fault, one way or the other, is nothing.
const SLIGHT: f64 = 0.25;

/// What a device does not notice, by the names of the faults, and in which share of its situations.
#[derive(Clone, Debug, Default)]
pub struct Blind {
    pub parts: usize,
    pub faults: usize,
    /// Something goes wrong by it, and the device does not know.
    pub harmful: BTreeMap<String, f64>,
    /// Nothing that anybody asks for goes wrong.
    pub harmless: BTreeMap<String, f64>,
    failed: BTreeSet<String>,
}

impl Blind {
    /// How many harmful faults go unnoticed, on average.
    pub fn bad(&self) -> f64 {
        self.harmful.values().sum()
    }
}

/// What a part, or a block with all of its parts, is there for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Without it this goes wrong.
    Works(String),
    /// Without it nothing goes wrong, but more that does harm is not noticed.
    Witness,
    /// Without it nothing goes wrong, and less that does harm goes unnoticed.
    Burden,
    /// Neither the one nor the other. Perhaps it is there for something that nobody has said.
    Neither,
}

pub struct Worth {
    pub path: String,
    pub parts: usize,
    pub verdict: Verdict,
    /// Harmful faults that go unnoticed more often without it, and by how much.
    pub shows: Vec<(String, f64)>,
    /// Harmful faults that go unnoticed more often with it.
    pub brings: Vec<(String, f64)>,
}

fn within(path: &str, under: &str) -> bool {
    path.strip_prefix(under).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

impl<'w, P> Court<'w, P> {
    /// `build` puts the circuit together, with its ground.
    pub fn new(
        build: impl Fn(&mut Circuit) -> P + 'w,
        scenes: impl for<'a> Fn(&'a Circuit, &'a P) -> Vec<Scene<'a>> + 'w,
        insider: impl for<'a> Fn(&'a Circuit, &'a P) -> Insider<'a> + 'w,
    ) -> Self {
        let corners = vec![Corner::Lows, Corner::Highs];
        Court { build: Box::new(build), scenes: Box::new(scenes), insider: Box::new(insider), corners, whole: 15 }
    }

    fn make(&self, without: &[String]) -> (Circuit, P) {
        let mut c = Circuit::new();
        without.iter().for_each(|path| c.leave_out(path));
        let ports = (self.build)(&mut c);
        (c, ports)
    }

    /// What the device does not notice as it is. Something may already go wrong with nothing broken: that is the error.
    pub fn whole(&self) -> Result<Blind, String> {
        self.look(&[], &BTreeSet::new())?.map_err(|wrong| format!("with nothing broken: {wrong}"))
    }

    /// The outer result is ours, the inner one the circuit's: what goes wrong without these parts, whatever else is broken or not.
    fn look(&self, without: &[String], known: &BTreeSet<String>) -> Result<Result<Blind, String>, String> {
        let (c, p) = self.make(without);
        let report = c.check();
        let failed: BTreeSet<String> = report.failed().map(|c| c.to_string()).collect();
        if let (Some(new), false) = (failed.iter().find(|f| !known.contains(*f)), without.is_empty()) {
            return Ok(Err(new.clone()));
        }
        let scenes = (self.scenes)(&c, &p);
        for scene in &scenes {
            match scene.play() {
                Ok(v) if v.held() => {}
                Ok(v) => return Ok(Err(format!("{}: {}", scene.name, scene.tell(&v)))),
                Err(_) => return Ok(Err(format!("{}: nobody can tell", scene.name))),
            }
        }
        let faults = c.faults("");
        let insider = (self.insider)(&c, &p);
        // (scenes may drive the chip's pins from outside, and then they do not miss it)
        if insider.gone() {
            return Ok(Err("nobody is left to look".into()));
        }
        let blind = match insider.blind(&faults, &self.corners, self.whole) {
            Ok(blind) => blind,
            Err(e) => return Ok(Err(e)),
        };
        let cases = sabotage(&c, &scenes, &faults)?.cases;
        let harm: BTreeSet<String> =
            cases.into_iter().filter(|c| c.noticed() == Some(true)).flat_map(|c| c.faults).collect();
        let (harmful, harmless) = blind.into_iter().partition(|(f, _)| harm.contains(f));
        let parts = c.parts().filter(|p| !p.gone && p.modelled).count();
        Ok(Ok(Blind { parts, faults: faults.len(), harmful, harmless, failed }))
    }

    /// What the part or block is there for. `whole` comes from [`Court::whole`].
    pub fn hear(&self, whole: &Blind, path: &str) -> Result<Worth, String> {
        let (c, _) = self.make(&[]);
        let gone: Vec<String> = c.parts().map(|p| p.path.clone()).filter(|p| within(p, path)).collect();
        if gone.is_empty() {
            return Err(format!("there is no {path}"));
        }
        let (mut shows, mut brings) = (vec![], vec![]);
        let verdict = match self.look(&gone, &whole.failed)? {
            Err(wrong) => Verdict::Works(wrong),
            Ok(without) => {
                let of = |b: &Blind, f: &str| b.harmful.get(f).copied().unwrap_or(0.0);
                let names: BTreeSet<&String> = whole.harmful.keys().chain(without.harmful.keys()).collect();
                for name in names {
                    let more = of(&without, name) - of(whole, name);
                    match more {
                        _ if more > 1e-9 => shows.push((name.clone(), more)),
                        _ if more < -1e-9 => brings.push((name.clone(), -more)),
                        _ => {}
                    }
                }
                match without.bad() - whole.bad() {
                    more if more >= SLIGHT => Verdict::Witness,
                    more if more <= -SLIGHT => Verdict::Burden,
                    _ => Verdict::Neither,
                }
            }
        };
        Ok(Worth { path: path.into(), parts: gone.len(), verdict, shows, brings })
    }
}

impl fmt::Display for Worth {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Worth { path, parts, verdict, shows, brings } = self;
        match verdict {
            Verdict::Works(wrong) => return write!(f, "{path}: it works. Without it, {wrong}"),
            Verdict::Witness => write!(f, "{path}: a witness")?,
            Verdict::Burden => write!(f, "{path}: a burden")?,
            Verdict::Neither => write!(f, "{path}: neither")?,
        }
        if *parts > 1 {
            write!(f, ", {parts} parts")?;
        }
        for (what, all) in [("shows", shows), ("brings", brings)] {
            if !all.is_empty() {
                let each: Vec<String> = all.iter().map(|(name, share)| format!("{name} ({share:.2})")).collect();
                write!(f, "; {what} {:.2}: {}", all.iter().map(|a| a.1).sum::<f64>(), each.join(", "))?;
            }
        }
        Ok(())
    }
}
