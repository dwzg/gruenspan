//! What happens anyway is a test that nobody has to make.
//!
//! Some parts are there for one bad day: a diode for a battery the wrong way round, a stopper for a surge. If one of them is broken nobody notices until then ([`sabotage`](crate::fault::sabotage)
//! says that it sleeps), and the chip cannot wake it, as it has nothing that is strong enough. But its [`Surroundings`] have, and do so all the time, if less badly. [`Surroundings::teaches`] plays
//! everything that happens there from harmless to as bad as it may get, with each fault, and says from where on the chip could see at its pins that something is wrong, and from where on it is too late.
//!
//! The chip does not know how bad it was. So a fault shows only if it looks like the whole board at no strength of the same event. That it knows how the whole board looks is taken for granted: with
//! all values in the middle, as if it remembered its first day. How much its supply has when nothing happens it does not know.
use crate::circuit::Node;
use crate::fault::Fault;
use crate::guest::{Act, Guest, Surroundings};
use crate::quantity::{Seconds, Volts};
use crate::scene::PATIENCE;
use crate::sim::{Corner, each};
use std::collections::BTreeMap;
use std::fmt;

/// A pin that measures.
pub struct Ear {
    pub node: Node,
    /// Whatever lies beyond that reads as its end.
    pub takes: Volts,
    /// It may be off by so much either way.
    pub off: f64,
}

/// What an event tells of a fault.
pub struct Lesson {
    pub fault: String,
    pub event: String,
    /// For each strength that a whole board gets through, from harmless to as bad as it may get: the level, whether it shows, and whether it does harm.
    pub at: Vec<(String, bool, bool)>,
}

impl Lesson {
    fn first(&self, what: impl Fn(&(String, bool, bool)) -> bool) -> Option<usize> {
        self.at.iter().position(what)
    }

    /// It shows, and before it does any harm: from that level on.
    pub fn in_time(&self) -> Option<&str> {
        let shows = self.first(|a| a.1)?;
        self.first(|a| a.2).is_none_or(|harm| shows < harm).then_some(&self.at[shows].0)
    }

    /// From this level on it does harm.
    pub fn harms(&self) -> Option<&str> {
        self.first(|a| a.2).map(|n| self.at[n].0.as_str())
    }
}

impl fmt::Display for Lesson {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let harm = self.harms().map_or("never does harm".into(), |l| format!("does harm from {l}"));
        match (self.in_time(), self.at.iter().any(|a| a.1)) {
            (Some(level), _) => write!(f, "{}: {} shows it from {level}, and it {harm}", self.fault, self.event),
            (_, true) => write!(f, "{}: {} shows it too late, as it {harm}", self.fault, self.event),
            _ => write!(f, "{}: {} does not show it, and it {harm}", self.fault, self.event),
        }
    }
}

impl Surroundings {
    /// Everything that happens to the guest there, in so many steps from harmless to as bad as it may get, with each of the faults. The chip looks at the pins `ears` every now and then, and knows of the
    /// supply only that it lies within `rest` when nothing happens.
    pub fn teaches(
        &self,
        guest: &Guest,
        faults: &[Fault],
        ears: &[Ear],
        rest: Volts,
        steps: u32,
        every: Seconds,
    ) -> Result<Vec<Lesson>, String> {
        let events: Vec<_> = self.applies(guest).collect();
        // whole at both ends of what the supply may have and in the middle, and broken there
        let whole = [(None, rest.mid()), (None, rest.lo), (None, rest.hi)];
        let boards: Vec<(Option<Fault>, f64)> =
            whole.into_iter().chain(faults.iter().map(|f| (Some(*f), rest.mid()))).collect();
        // (where nothing happens the supply has what it has)
        let level = |e: usize, n: usize, rest: f64| {
            let calm = if events[e].calm == self.rest.mid() { rest } else { events[e].calm };
            calm + (events[e].asked - calm) * n as f64 / f64::from(steps)
        };
        // (what is as bad as it is harmless has one strength)
        let many = |e: usize| if events[e].calm == events[e].asked { 1 } else { steps as usize + 1 };
        let all: Vec<_> = (0..events.len())
            .flat_map(|e| (0..=many(e)).map(move |n| (e, n)))
            .flat_map(|(e, n)| (0..boards.len()).map(move |b| (e, n, b)))
            // (the whole board also a step beyond what is asked: it may have been even worse)
            .filter(|&(e, n, b)| n < many(e) || b == 1 || b == 2)
            .collect();
        let scene = |&(e, n, b): &(usize, usize, usize)| {
            guest.goes_through(
                boards[b].1,
                &[Act { event: events[e], level: level(e, n, boards[b].1), after: 0.0 }],
                Corner::Middle,
            )
        };
        let scenes: Vec<_> = all.iter().map(scene).collect();
        let sims: Vec<_> = scenes
            .iter()
            .zip(&all)
            .map(|(s, a)| boards[a.2].0.iter().fold(s.sim.clone(), |s, f| s.broken(*f)))
            .collect();
        let decks = scenes.iter().zip(&sims).map(|(s, sim)| s.deck(sim)).collect::<Result<Vec<_>, _>>()?;
        // what it reads, and whether all is well
        let mut seen: BTreeMap<_, (Reads, bool)> = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            let Ok(columns) = result else { return };
            let Ok(t) = sims[i].traces(Ok(columns.clone())) else { return };
            // (what goes on for good is taken back at the end of its scene. That is no part of it)
            let stays = events[all[i].0].stays();
            let long = if stays { guest.wakes() + guest.round() } else { scenes[i].time.mid() - guest.wakes() };
            let looks = (0.99 * long / every.mid()) as usize;
            let read = |ear: &Ear| {
                let at = |k: usize| t.of(ear.node).at(guest.wakes() + k as f64 * every.mid());
                (0..=looks).map(|k| at(k).clamp(ear.takes.lo, ear.takes.hi)).collect::<Vec<_>>()
            };
            let well = scenes[i].judge(&sims[i], Ok(columns)).is_ok_and(|v| v.held());
            seen.insert(all[i], (ears.iter().map(read).collect(), well));
        });

        let c = guest.circuit();
        let mut out = vec![];
        for (b, (fault, _)) in boards.iter().enumerate() {
            let Some(fault) = fault else { continue };
            for (e, event) in events.iter().enumerate() {
                // between one strength and the next, and one supply and another, the whole board looks like something between the four
                let four = |n: usize| {
                    let of = [(n, 1), (n, 2), (n + 1, 1), (n + 1, 2)];
                    of.into_iter().filter_map(|(n, w)| Some(&seen.get(&(e, n, w))?.0)).collect::<Vec<_>>()
                };
                let bands: Vec<_> = (0..many(e)).map(four).filter(|f| !f.is_empty()).collect();
                let stood = |n: &usize| seen.get(&(e, *n, 0)).is_some_and(|w| w.1);
                let at = (0..many(e)).filter(stood).map(|n| {
                    let name = (event.show)(level(e, n, rest.mid()));
                    // nobody can tell: it does not show, and does harm
                    let Some((reads, well)) = seen.get(&(e, n, b)) else { return (name, false, true) };
                    (name, !bands.iter().any(|band| alike(reads, band, ears)), !well)
                });
                out.push(Lesson { fault: fault.name(c), event: event.name.clone(), at: at.collect() });
            }
        }
        Ok(out)
    }
}

/// For each pin what it reads, one look after the other.
type Reads = Vec<Vec<f64>>;

/// Within what the pins may be off it is never out of the band between them for two looks in a row.
fn alike(reads: &Reads, band: &[&Reads], ears: &[Ear]) -> bool {
    ears.iter().enumerate().all(|(k, ear)| {
        let mut out = 0;
        reads[k].iter().enumerate().all(|(i, r)| {
            let all = band.iter().filter_map(|b| b[k].get(i));
            let (lo, hi) = all.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
            let within = lo - 2.0 * ear.off <= *r && *r <= hi + 2.0 * ear.off;
            out = if within { 0 } else { out + 1 };
            out < 2
        })
    })
}
