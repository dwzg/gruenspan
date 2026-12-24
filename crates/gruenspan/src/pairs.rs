//! Two faults, each of which is harmless alone.
//!
//! [`sabotage`](crate::fault::sabotage) breaks one thing at a time. What nobody misses then may still be what holds the rest up once a second thing breaks, and as nobody missed the first there was no reason to repair it.
//! [`pairs`] plays each two of those.
//!
//! Most of that could be known without playing it: if one fault takes half of what is left to a limit, and the other the rest, then both together are too much. So each pair also gets told what one would say who has
//! only seen the single faults, and adds up. What is worth playing is where that is wrong.
use crate::circuit::Circuit;
use crate::fault::{Fault, sabotage};
use crate::scene::{PATIENCE, Scene, Verdict};
use crate::sim::each;
use std::collections::{BTreeMap, BTreeSet};

/// What came of two faults, neither of which does any harm alone.
#[derive(Clone, Debug)]
pub struct Pair {
    pub faults: [Fault; 2],
    /// In which scenes something went wrong, and what. `None` for what: nobody can tell.
    pub wrong: Vec<(String, Option<String>)>,
    /// Who adds up what each of them takes from every limit would have said so.
    pub foretold: bool,
}

/// What came of [`pairs`].
pub struct Pairs {
    /// The faults that are harmless alone. What is the same to the circuit is there once.
    pub harmless: Vec<Fault>,
    /// Each two of them.
    pub all: Vec<Pair>,
}

impl Pairs {
    /// Those that do harm for sure.
    pub fn deadly(&self) -> impl Iterator<Item = &Pair> {
        self.all.iter().filter(|p| p.wrong.iter().any(|w| w.1.is_some()))
    }
}

/// So many decks are written before they are played.
const AT_ONCE: usize = 400;

/// Take from the faults those that are harmless in every scene, and play each scene with each two of them. A fault of which a scene cannot tell counts as not harmless.
pub fn pairs(c: &Circuit, scenes: &[Scene], faults: &[Fault]) -> Result<Pairs, String> {
    let single = sabotage(c, scenes, faults)?;
    let healthy = &single.healthy;
    let of = |name: &String| faults.iter().copied().find(|f| f.name(c) == *name);
    let harmless: Vec<Fault> =
        single.cases.iter().filter(|c| c.noticed() == Some(false)).filter_map(|c| of(&c.faults[0])).collect();
    let alone = play(c, scenes, &harmless.iter().map(|f| vec![*f]).collect::<Vec<_>>())?;

    let two: Vec<(usize, usize)> = (0..harmless.len()).flat_map(|a| (0..a).map(move |b| (b, a))).collect();
    let both: Vec<_> = two.iter().map(|(a, b)| vec![harmless[*a], harmless[*b]]).collect();
    let played = play(c, scenes, &both)?;
    let mut all = vec![];
    for ((a, b), verdicts) in two.into_iter().zip(played) {
        let of = |n: usize, s: usize| alone[n][s].as_ref().ok().map(|v| &v.room);
        let foretold = (0..scenes.len()).any(|s| {
            let left = |what: &String, whole: &f64| {
                let of = |n| of(n, s).and_then(|room| room.get(what)).copied().unwrap_or(*whole);
                whole.is_finite() && of(a) + of(b) - whole < 0.0
            };
            healthy[s].room.iter().any(|(what, whole)| left(what, whole))
        });
        let wrong = verdicts.iter().zip(scenes).filter_map(|(v, scene)| match v {
            Ok(v) if v.held() => None,
            Ok(v) => Some((scene.name.clone(), Some(scene.tell(v)))),
            Err(_) => Some((scene.name.clone(), None)),
        });
        all.push(Pair { faults: [harmless[a], harmless[b]], wrong: wrong.collect(), foretold });
    }
    Ok(Pairs { harmless, all })
}

/// Each scene with all of these broken at once, for as many such lots as there are.
pub fn play(c: &Circuit, scenes: &[Scene], all: &[Vec<Fault>]) -> Result<Vec<Vec<Result<Verdict, String>>>, String> {
    // (that a part suffers from its own fault is no news)
    let own = |faults: &[Fault]| -> BTreeSet<String> {
        let of = |f: &Fault| {
            let (Fault::Open(a) | Fault::Bridge(a, _)) = *f;
            c.parts().find(|p| p.pins.contains(&a)).map(|p| p.path.clone())
        };
        faults.iter().filter_map(of).collect()
    };
    let mut out = vec![];
    for some in all.chunks(AT_ONCE.div_ceil(scenes.len().max(1))) {
        let mut plays = vec![];
        let mut decks = vec![];
        for faults in some {
            for scene in scenes {
                let sim = faults.iter().fold(scene.sim.clone(), |s, f| {
                    let f = scene.sim.beyond_the_bench(*f);
                    s.broken(f)
                });
                decks.push(scene.deck(&sim)?);
                plays.push((scene, sim, own(faults)));
            }
        }
        let mut done = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            let (scene, sim, own) = &plays[i];
            let verdict = scene.judge(sim, result).map(|mut v| {
                v.dead.retain(|(who, _)| !own.contains(who));
                v
            });
            done.insert(i, verdict);
        });
        let mut done = done.into_values();
        out.extend(some.iter().map(|_| done.by_ref().take(scenes.len()).collect::<Vec<_>>()));
    }
    Ok(out)
}
