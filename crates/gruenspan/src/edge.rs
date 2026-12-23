//! The edge: how far the surroundings may go before a circuit fails, and the least trouble that is enough.
//!
//! A test asks whether a circuit holds at a place somebody thought of. A [`World`] has knobs, and the machine looks for the places itself:
//! how far each knob may go alone ([`World::reach`]) is what a datasheet calls operating conditions, found and not promised. Then
//! it looks within these for settings that are harmless one by one and too much together ([`World::trouble`]), and takes away from
//! what it finds all that is not needed for it to fail.
use crate::quantity::{Quantity, Unit};
use crate::scene::{PATIENCE, Scene, Verdict};
use crate::sim::each;
use std::collections::BTreeMap;
use std::fmt;

/// A scene with knobs.
pub struct World<'a> {
    knobs: Vec<Knob>,
    scene: SceneOf<'a>,
}

type SceneOf<'a> = Box<dyn Fn(&[f64]) -> Scene<'a> + 'a>;

struct Knob {
    name: String,
    calm: f64,
    wild: f64,
    show: fn(f64) -> String,
}

impl Knob {
    /// From calm (0) to wild (1). In equal ratios, if it is tenfold or more.
    fn at(&self, share: f64) -> f64 {
        on_the_way(self.calm, self.wild, share)
    }
}

pub(crate) fn on_the_way(calm: f64, wild: f64, share: f64) -> f64 {
    let ratio = wild / calm;
    match share {
        0.0 => calm,
        1.0 => wild,
        _ if ratio.is_finite() && (ratio >= 10.0 || (ratio > 0.0 && ratio <= 0.1)) => calm * ratio.powf(share),
        _ => calm + share * (wild - calm),
    }
}

/// How far one knob goes with all others calm.
pub struct Reach {
    pub knob: String,
    /// The last setting that was tried and held, before the first that did not.
    pub holds: f64,
    /// The first that did not, and what went wrong. `None`: it held to the end.
    pub fails: Option<(f64, String)>,
    share: f64,
    show: fn(f64) -> String,
}

impl Reach {
    /// Without its name: `36 V, at 36.1 V it fails: ...`.
    pub fn how_far(&self) -> String {
        let holds = (self.show)(self.holds);
        match &self.fails {
            None => format!("{holds}, the end of the scale"),
            Some((at, what)) => format!("{holds}, at {} it fails: {what}", (self.show)(*at)),
        }
    }
}

impl fmt::Display for Reach {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.fails {
            None => write!(f, "{}: holds to {}, the end of the scale", self.knob, (self.show)(self.holds)),
            Some((at, what)) => {
                let (holds, at) = ((self.show)(self.holds), (self.show)(*at));
                write!(f, "{}: holds to {holds}, fails at {at}: {what}", self.knob)
            }
        }
    }
}

/// Settings that are harmless one by one and too much together. None of them can be taken away, or made much less.
pub struct Trouble {
    pub settings: Vec<(String, String)>,
    pub what: String,
}

/// What the search for combinations came to. That it found nothing more is no proof that there is nothing.
pub struct Search {
    pub troubles: Vec<Trouble>,
    pub tried: usize,
    /// Of all that held the one with the least margin, and that margin.
    pub closest: (Vec<(String, String)>, f64),
}

fn list(all: &[(String, String)]) -> String {
    all.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", list(&self.settings), self.what)
    }
}

impl fmt::Display for Search {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for trouble in &self.troubles {
            writeln!(f, "together too much: {trouble}")?;
        }
        let (settings, margin) = &self.closest;
        write!(
            f,
            "{} combinations tried; the closest that held had {:.1} % left: {}",
            self.tried,
            margin * 100.0,
            list(settings)
        )
    }
}

impl<'a> World<'a> {
    /// The scene for a setting of the knobs, in the order they are added.
    pub fn new(scene: impl Fn(&[f64]) -> Scene<'a> + 'a) -> Self {
        World { knobs: vec![], scene: Box::new(scene) }
    }

    /// With one knob, that has its numbers already.
    pub(crate) fn plain(
        name: &str,
        calm: f64,
        wild: f64,
        show: fn(f64) -> String,
        scene: impl Fn(f64) -> Scene<'a> + 'a,
    ) -> Self {
        World { knobs: vec![Knob { name: name.into(), calm, wild, show }], scene: Box::new(move |k| scene(k[0])) }
    }

    /// A knob, from an everyday value to one that nobody expects it to stand.
    pub fn knob<U: Unit>(mut self, name: &str, calm: Quantity<U>, wild: Quantity<U>) -> Self {
        let show = |x| Quantity::<U>::new(x, x).to_string();
        self.knobs.push(Knob { name: name.into(), calm: calm.mid(), wild: wild.mid(), show });
        self
    }

    /// `None` where it held, else what went wrong. And the margin.
    fn play(&self, all: &[Vec<f64>]) -> Result<Vec<(Option<String>, f64)>, String> {
        let set = |shares: &Vec<f64>| self.knobs.iter().zip(shares).map(|(k, s)| k.at(*s)).collect::<Vec<_>>();
        let scenes: Vec<Scene> = all.iter().map(|shares| (self.scene)(&set(shares))).collect();
        let decks = scenes.iter().map(|s| s.deck(&s.sim)).collect::<Result<Vec<_>, _>>()?;
        let mut done = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            let verdict = scenes[i].judge(&scenes[i].sim, result);
            // (what nobody can tell is not held)
            let told = |v: Verdict| ((!v.held()).then(|| scenes[i].tell(&v)), v.margin());
            done.insert(i, verdict.map_or_else(|_| (Some("nobody can tell".into()), f64::NEG_INFINITY), told));
        });
        Ok(done.into_values().collect())
    }

    /// Each knob from calm to wild, the others calm. An error if it does not even hold with all of them calm.
    ///
    /// It takes eight steps, and between the last that held and the first that did not it looks closer. A knob that fails in
    /// between and holds again further on may go unnoticed.
    pub fn reach(&self) -> Result<Vec<Reach>, String> {
        let calm = vec![0.0; self.knobs.len()];
        if let (Some(what), _) = &self.play(std::slice::from_ref(&calm))?[0] {
            return Err(format!("with everything calm: {what}"));
        }
        let mut found: Vec<(f64, Option<(f64, String)>)> = vec![(0.0, None); self.knobs.len()];
        let mut width = 1.0;
        for round in 0..3 {
            let (mut settings, mut whose) = (vec![], vec![]);
            for (k, (holds, fails)) in found.iter().enumerate().filter(|(_, f)| round == 0 || f.1.is_some()) {
                // (the far end is known to fail in all rounds but the first)
                for step in 1..=if fails.is_none() { 8 } else { 7 } {
                    let share = holds + width * f64::from(step) / 8.0;
                    let mut setting = calm.clone();
                    setting[k] = share;
                    settings.push(setting);
                    whose.push((k, share));
                }
            }
            let mut stopped = vec![false; self.knobs.len()];
            for ((k, share), (what, _)) in whose.into_iter().zip(self.play(&settings)?) {
                match what {
                    _ if stopped[k] => {}
                    None => found[k].0 = share,
                    Some(what) => {
                        found[k].1 = Some((share, what));
                        stopped[k] = true;
                    }
                }
            }
            width /= 8.0;
        }
        let all = self.knobs.iter().zip(found);
        Ok(all
            .map(|(k, (share, fails))| Reach {
                knob: k.name.clone(),
                holds: k.at(share),
                fails: fails.map(|(at, what)| (k.at(at), what)),
                share,
                show: k.show,
            })
            .collect())
    }

    /// Look for settings within the reach of each knob that are too much together: every choice of knobs turned as far as each may go
    /// alone, and so many settings spread evenly. Of what fails, those stay of which no part fails by itself, each made as small as
    /// it can be.
    pub fn trouble(&self, reach: &[Reach], spread: u32) -> Result<Search, String> {
        const PRIMES: [u32; 8] = [2, 3, 5, 7, 11, 13, 17, 19];
        let n = self.knobs.len();
        assert!(n <= PRIMES.len(), "at most {} knobs", PRIMES.len());
        let within = |shares: Vec<f64>| -> Vec<f64> { shares.iter().zip(reach).map(|(s, r)| s * r.share).collect() };
        let ends = (1..1usize << n).map(|bits| (0..n).map(|k| (bits >> k & 1) as f64).collect());
        let even = (1..=spread).map(|i| (0..n).map(|k| halton(i, PRIMES[k])).collect());
        let settings: Vec<Vec<f64>> = ends.chain(even).map(within).collect();
        let results = self.play(&settings)?;

        let turned = |s: &[f64]| -> Vec<usize> { (0..n).filter(|k| s[*k] > 0.0).collect() };
        let mut failing: Vec<_> = settings.iter().zip(&results).filter(|(_, r)| r.0.is_some()).map(|r| r.0).collect();
        failing.sort_by_key(|s| turned(s).len());
        let mut troubles = vec![];
        let mut known: Vec<Vec<usize>> = vec![];
        for setting in failing {
            if known.iter().any(|k| k.iter().all(|knob| setting[*knob] > 0.0)) {
                continue;
            }
            let (least, what) = self.least(setting.clone())?;
            known.push(turned(&least));
            troubles.push(Trouble { settings: self.tell(&least), what });
        }
        let held = settings.iter().zip(&results).filter(|(_, r)| r.0.is_none());
        let closest = held.min_by(|a, b| a.1.1.total_cmp(&b.1.1)).map(|(s, r)| (self.tell(s), r.1));
        Ok(Search { troubles, tried: results.len(), closest: closest.unwrap_or((vec![], f64::NAN)) })
    }

    /// A setting that fails, brought as close to calm as it still does.
    fn least(&self, mut now: Vec<f64>) -> Result<(Vec<f64>, String), String> {
        let mut what = String::new();
        for round in 0..4 {
            let before = now.clone();
            for k in (0..now.len()).filter(|k| before[*k] > 0.0) {
                // the first time all the way back to calm, later in ever smaller steps
                let from = if round == 0 { 0.0 } else { now[k] * (1.0 - 0.5f64.powi(round)) };
                let step = |i: i32| {
                    let mut s = now.clone();
                    s[k] = from + (now[k] - from) * f64::from(i) / 8.0;
                    s
                };
                let tries: Vec<Vec<f64>> = (0..=8).map(step).collect();
                let first = tries.iter().zip(self.play(&tries)?).find_map(|(s, r)| Some((s.clone(), r.0?)));
                if let Some(found) = first {
                    (now, what) = found;
                }
            }
            if round > 0 && now == before {
                break;
            }
        }
        Ok((now, what))
    }

    /// The knobs that are not calm.
    fn tell(&self, shares: &[f64]) -> Vec<(String, String)> {
        let turned = self.knobs.iter().zip(shares).filter(|(_, s)| **s > 0.0);
        turned.map(|(k, s)| (k.name.clone(), (k.show)(k.at(*s)))).collect()
    }
}

/// Numbers from 0 to 1 that spread evenly, and the same each time.
fn halton(mut i: u32, base: u32) -> f64 {
    let (mut out, mut share) = (0.0, 1.0);
    while i > 0 {
        share /= f64::from(base);
        out += share * f64::from(i % base);
        i /= base;
    }
    out
}
