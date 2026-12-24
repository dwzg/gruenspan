//! The other way round: not what a place does to its guest, but what the guest does to the place.
//!
//! A car asks whether the device lives. Whoever holds a toy asks whether they do: what comes out of the cells, and where does it stay, if something on the board breaks? Only what happens to the supply
//! is asked here, as that has numbers. How hot a part gets, and what is near it, nobody can say from a circuit.
use crate::fault::{Fault, distinct, tells};
use crate::guest::{Guest, Rest, Surroundings};
use crate::quantity::{Amps, Ohms, Volts, Watts, amps, watts};
use crate::scene::{PATIENCE, Scene};
use crate::sim::{Sim, Traces, each};
use std::fmt;

/// Something that a place asks for itself.
#[derive(Clone, Debug)]
pub struct Demand {
    pub name: String,
    /// With this supply, and what that has in series.
    pub volts: Volts,
    pub behind: Ohms,
    pub spares: Spares,
    /// Who says so, and where.
    pub source: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Spares {
    /// The supply itself turns no more than this into heat, whatever single thing is broken, and whatever two things a hand joins.
    Heat(Watts),
    /// A whole guest draws no more than this. For a supply that is empty.
    Drain(Amps),
}

/// What a place would suffer.
pub struct Suffers {
    /// What of the demand, by what (several faults may be the same to the circuit), and what was seen.
    pub by: Vec<(String, Vec<String>, String)>,
    /// The most that a whole guest draws at each demand, and what the place bears there.
    pub whole: Vec<(String, Amps, Amps)>,
    /// How many different things were tried.
    pub tried: usize,
    /// What nobody can tell, as the model takes no notice of the pin or the equations have no solution.
    pub untold: Vec<String>,
}

/// So long something has to go on to count, in seconds, or for one round of what the guest does if that is shorter. A radio's bursts are shorter, and count in their mean.
const LONG: f64 = 0.2;

impl Surroundings {
    /// What does the guest do to the place, whole and with each of these faults?
    pub fn suffers(&self, guest: &Guest, faults: &[Fault]) -> Result<Suffers, String> {
        let c = guest.circuit();
        let mut out = Suffers { by: vec![], whole: vec![], tried: 0, untold: vec![] };
        let mut plays: Vec<(&Demand, Vec<String>, Scene, Sim)> = vec![];
        for demand in &self.demands {
            let scene = || guest.day(Rest { volts: demand.volts.mid(), ohms: demand.behind.mid() });
            let whole = scene();
            let sim = whole.sim.clone();
            plays.push((demand, vec![], whole, sim));
            if matches!(demand.spares, Spares::Drain(_)) {
                continue;
            }
            for (fault, names, _) in distinct(c, faults) {
                let scene = scene();
                let fault = scene.sim.beyond_the_bench(fault);
                if !tells(c, &scene.sim, fault) {
                    out.untold.extend(names);
                    continue;
                }
                let sim = scene.sim.clone().broken(fault);
                plays.push((demand, names, scene, sim));
            }
            for touch in self.applies(guest).into_iter().filter(|h| h.between.is_some()) {
                let scene = guest.meets(
                    Rest { volts: demand.volts.mid(), ohms: demand.behind.mid() },
                    &touch,
                    touch.event.asked,
                    crate::sim::Corner::Middle,
                );
                let sim = scene.sim.clone();
                plays.push((demand, vec![touch.name], scene, sim));
            }
        }
        let decks = plays.iter().map(|(_, _, scene, sim)| scene.deck(sim)).collect::<Result<Vec<_>, _>>()?;
        let mut drawn = vec![None; plays.len()];
        each(&decks, Some(PATIENCE), |i, result| {
            let (demand, _, _, sim) = &plays[i];
            drawn[i] = sim.traces(result).ok().map(|t| draws(&t, guest, demand));
        });
        out.tried = plays.len();
        for ((demand, names, ..), drawn) in plays.iter().zip(drawn) {
            let Some(i) = drawn else {
                out.untold.extend(names.iter().cloned());
                continue;
            };
            let ohm = demand.behind.mid();
            let (bears, seen) = match demand.spares {
                Spares::Heat(most) => ((most.mid() / ohm).sqrt(), format!("{} at {}", watts(i * i * ohm), amps(i))),
                Spares::Drain(most) => (most.mid(), amps(i).to_string()),
            };
            if names.is_empty() {
                out.whole.push((demand.name.clone(), amps(i), amps(bears)));
            }
            if i > bears {
                let by = if names.is_empty() { vec!["nothing broken".to_string()] } else { names.clone() };
                out.by.push((demand.name.clone(), by, seen));
            }
        }
        Ok(out)
    }
}

/// The current out of the supply: that of which the square has the largest mean over a stretch, and for what is empty the largest mean.
fn draws(t: &Traces, guest: &Guest, demand: &Demand) -> f64 {
    let (v, long) = (t.of(guest.supply()), LONG.min(guest.round()));
    let amps = |v: f64| ((demand.volts.mid() - v) / demand.behind.mid()).max(0.0);
    // (the supply comes up in the first tenth of a millisecond, and until then lies below what it is held against)
    let own = |f: fn(f64) -> f64| {
        let points: Vec<_> = v.points().map(|(at, v)| if at < 1e-3 { 0.0 } else { f(amps(v)) }).collect();
        t.trace(points).densest(long)
    };
    match demand.spares {
        Spares::Heat(_) => own(|i| i * i).sqrt(),
        Spares::Drain(_) => own(|i| i),
    }
}

/// As a table in Markdown.
impl fmt::Display for Suffers {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (what, draws, bears) in &self.whole {
            writeln!(f, "{what}: whole it draws {draws}, and {bears} would be too much")?;
        }
        writeln!(f, "{} tried", self.tried)?;
        if !self.untold.is_empty() {
            writeln!(f, "nobody can tell what they do: {}", self.untold.join(", "))?;
        }
        writeln!(f, "\n| What suffers | By | Seen |\n|---|---|---|")?;
        for (what, by, seen) in &self.by {
            writeln!(f, "| {what} | {} | {seen} |", by.join(", "))?;
        }
        Ok(())
    }
}
