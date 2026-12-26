//! Something that is done to a circuit, and what is expected of it then.
use crate::fault::Fault;
use crate::quantity::{Quantity, Seconds, Unit};
use crate::sim::{Columns, Sim, Traces, outlives};
use std::collections::BTreeMap;
use std::time::Duration;

/// How long one try at a run may take. Usually it is less than a second; equations that a fault has made hard may go on for ever.
pub(crate) const PATIENCE: Duration = Duration::from_secs(20);

/// Something that is done to a circuit, and what is expected of it then. Besides what is said here, every part is expected to
/// outlive it: see [`stands`](crate::sim::stands).
///
/// A test says the same and gets a yes or a no. A scene can be played again and again, with something broken
/// ([`sabotage`](crate::fault::sabotage)) or with other surroundings ([`World`](crate::edge::World)).
pub struct Scene<'a> {
    pub name: String,
    pub(crate) sim: Sim<'a>,
    pub(crate) time: Seconds,
    step: Seconds,
    steady: (f64, f64),
    ebbs: bool,
    pub(crate) expected: Vec<Expected<'a>>,
}

pub(crate) struct Expected<'a> {
    pub what: String,
    pub lo: f64,
    pub hi: f64,
    seen: Seen<'a>,
    show: fn(f64, f64) -> String,
}

type Seen<'a> = Box<dyn Fn(&Traces) -> (f64, f64) + 'a>;

/// How a scene went.
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    /// For each expectation how much was left to its limit, as a share of what is allowed. Below 0: not met.
    pub margins: Vec<f64>,
    /// For each expectation what was seen, from its lowest to its highest.
    pub(crate) seen: Vec<(f64, f64)>,
    /// What was not met: the number of the expectation, and what was seen.
    pub unmet: Vec<(usize, String)>,
    /// The parts that did not outlive it, each with the reason.
    pub dead: Vec<(String, String)>,
    /// What was left to each limit, of an expectation or of a part, as a share.
    pub(crate) room: BTreeMap<String, f64>,
    /// The mean voltage of each net in the steady stretch.
    pub(crate) readings: Vec<f64>,
}

impl Verdict {
    /// The least margin. -1 if a part died and nothing was worse.
    pub fn margin(&self) -> f64 {
        let dead = if self.dead.is_empty() { f64::INFINITY } else { -1.0 };
        self.margins.iter().copied().fold(dead, f64::min)
    }

    pub fn held(&self) -> bool {
        self.unmet.is_empty() && self.dead.is_empty()
    }
}

impl<'a> Scene<'a> {
    /// `sim` is what is done, and `steady` the stretch, in seconds, that would go on for ever.
    pub fn new(name: &str, sim: Sim<'a>, time: Seconds, step: Seconds, steady: (f64, f64)) -> Self {
        Scene { name: name.into(), sim: sim.metered(), time, step, steady, ebbs: false, expected: vec![] }
    }

    /// It ends before the capacitors are empty: what is left in them then goes on to fall. So the volts at the end are nothing that a part has to stand for good. What it takes and how hot it gets still is.
    pub fn ebbs(self) -> Self {
        Scene { ebbs: true, ..self }
    }

    /// What `seen` finds, from its lowest to its highest, has to stay within `allowed`.
    pub fn expect<U: Unit>(
        mut self,
        what: &str,
        allowed: Quantity<U>,
        seen: impl Fn(&Traces) -> (f64, f64) + 'a,
    ) -> Self {
        let show = |lo, hi| Quantity::<U>::new(lo, hi).to_string();
        self.expected.push(Expected { what: what.into(), lo: allowed.lo, hi: allowed.hi, seen: Box::new(seen), show });
        self
    }

    /// The same with one of the board's [settings](crate::Circuit::settings) made.
    pub fn set(self, setting: Fault) -> Self {
        self.with(|sim| sim.broken(setting))
    }

    /// The same on another bench: `with(|sim| sim.at(Corner::Lows).aged("", 1.0))`.
    pub fn with(mut self, what: impl FnOnce(Sim<'a>) -> Sim<'a>) -> Self {
        self.sim = what(self.sim);
        self
    }

    /// Play it as it is.
    pub fn play(&self) -> Result<Verdict, String> {
        let deck = self.deck(&self.sim)?;
        let mut out = Err(String::new());
        crate::sim::each(&[deck], Some(PATIENCE), |_, result| out = self.judge(&self.sim, result));
        out
    }

    /// What went wrong, in words.
    pub fn tell(&self, v: &Verdict) -> String {
        let unmet = v.unmet.iter().map(|(i, seen)| {
            let e = &self.expected[*i];
            format!("{}: {seen}, allowed {}", e.what, e.allowed())
        });
        unmet.chain(v.dead.iter().map(|(who, how)| format!("{who} {how}"))).collect::<Vec<_>>().join("; ")
    }

    pub(crate) fn deck(&self, sim: &Sim<'a>) -> Result<(String, f64), String> {
        Ok((sim.deck(self.time, self.step)?, self.time.mid()))
    }

    pub(crate) fn judge(&self, sim: &Sim<'a>, result: Result<Columns, String>) -> Result<Verdict, String> {
        let t = sim.traces(result)?;
        let mut out = Verdict::default();
        for (i, e) in self.expected.iter().enumerate() {
            let (lo, hi) = (e.seen)(&t);
            // (what is not a number is within nothing)
            let known = lo <= hi;
            let margin = if known { ((lo - e.lo).min(e.hi - hi)) / e.size() } else { f64::NEG_INFINITY };
            // (the solver is no more exact than that: 0 V may be -4 uV)
            let margin = if (-1e-5..0.0).contains(&margin) { 0.0 } else { margin };
            out.margins.push(margin);
            out.seen.push((lo, hi));
            if margin < 0.0 {
                // 69 pV are nothing where volts are asked for
                let seen = |x: f64| if x.abs() < 1e-4 * e.size() { 0.0 } else { x };
                out.unmet.push((i, if known { (e.show)(seen(lo), seen(hi)) } else { "never".into() }));
            }
        }
        let report = outlives(std::slice::from_ref(&t), self.steady, self.ebbs);
        out.dead = report.failed().map(|c| (c.path.clone(), c.text.clone())).collect();
        let parts =
            report.claims.iter().map(|c| (format!("{}: {}", c.path, c.text.split(": ").next().unwrap_or("")), c.left));
        let asked = self.expected.iter().zip(&out.margins).map(|(e, m)| (e.what.clone(), *m));
        for (what, left) in parts.chain(asked) {
            let room = out.room.entry(what).or_insert(left);
            *room = room.min(left);
        }
        let mean = |n| t.net(n).map_or(f64::NAN, |v| v.between(self.steady.0, self.steady.1).mean());
        out.readings = sim.circuit().nets().into_iter().map(mean).collect();
        Ok(out)
    }
}

impl Expected<'_> {
    /// What a margin is a share of.
    pub(crate) fn size(&self) -> f64 {
        let width = self.hi - self.lo;
        let ends = [width, self.hi.abs(), self.lo.abs()];
        ends.into_iter().find(|x| x.is_finite() && *x > 0.0).unwrap_or(1.0)
    }

    pub(crate) fn allowed(&self) -> String {
        (self.show)(self.lo, self.hi)
    }
}
