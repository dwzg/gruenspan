//! What the numbers say about a circuit.
use crate::quantity::{Basis, Quantity, Unit};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Met,
    /// Met, but by a number that nobody has looked up.
    Unproven,
    /// Not met by the circuit alone; something outside it sees to it.
    LeansOn,
    /// Nobody has said what would be needed to tell.
    NotChecked,
    Failed,
}

impl State {
    fn text(self) -> &'static str {
        match self {
            State::Met => "met",
            State::Unproven => "met, by numbers nobody has checked",
            State::LeansOn => "leans on something else",
            State::NotChecked => "not checked",
            State::Failed => "FAILED",
        }
    }
}

/// Something that must be true, and what the numbers give.
#[derive(Clone, Debug)]
pub struct Claim {
    /// The block or part that says so.
    pub path: String,
    pub text: String,
    pub why: String,
    pub(crate) ok: Option<bool>,
    pub(crate) basis: Basis,
    pub(crate) leans_on: String,
    /// What is left to the nearer end of what is allowed, as a share of that end.
    pub(crate) left: f64,
}

impl Claim {
    pub(crate) fn new<U: Unit>(path: String, what: &str, value: Quantity<U>, allowed: Quantity<U>) -> Self {
        let basis = match (value.basis, allowed.basis) {
            (u @ Basis::Unchecked(_), _) | (_, u @ Basis::Unchecked(_)) => u,
            (a, _) => a,
        };
        let text = format!("{what}: {value}, allowed {allowed}");
        let side = |room: f64, end: f64| if end.is_finite() && end != 0.0 { room / end.abs() } else { f64::INFINITY };
        let left = side(value.lo - allowed.lo, allowed.lo).min(side(allowed.hi - value.hi, allowed.hi));
        let ok = Some(value.within(allowed));
        Claim { path, text, why: String::new(), ok, basis, leans_on: String::new(), left }
    }

    pub(crate) fn plain(path: String, text: String, ok: Option<bool>) -> Self {
        Claim { path, text, why: String::new(), ok, basis: Basis::Given, leans_on: String::new(), left: f64::INFINITY }
    }

    /// The reason for the limit.
    pub fn why(&mut self, why: &str) -> &mut Self {
        self.why = why.into();
        self
    }

    /// Where the circuit alone does not see to it: what does.
    pub fn leans_on(&mut self, what: &str) -> &mut Self {
        self.leans_on = what.into();
        self
    }

    pub fn state(&self) -> State {
        match (self.ok, self.basis) {
            (None, _) => State::NotChecked,
            (Some(false), _) if self.leans_on.is_empty() => State::Failed,
            (Some(false), _) => State::LeansOn,
            (Some(true), Basis::Unchecked(_)) => State::Unproven,
            (Some(true), _) => State::Met,
        }
    }
}

impl fmt::Display for Claim {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: ", self.state().text())?;
        if !self.path.is_empty() {
            write!(f, "{}: ", self.path)?;
        }
        write!(f, "{}", self.text)?;
        match (self.state(), self.basis) {
            (State::LeansOn, _) => write!(f, " ({})", self.leans_on),
            (State::Unproven, Basis::Unchecked(what)) => write!(f, " (unchecked: {what})"),
            (State::Failed, _) if !self.why.is_empty() => write!(f, " ({})", self.why),
            _ => Ok(()),
        }
    }
}

/// All claims of a circuit.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub claims: Vec<Claim>,
}

impl Report {
    pub fn count(&self, state: State) -> usize {
        self.claims.iter().filter(|c| c.state() == state).count()
    }

    pub fn failed(&self) -> impl Iterator<Item = &Claim> {
        self.claims.iter().filter(|c| c.state() == State::Failed)
    }

    /// Numbers nobody has looked up, and how many claims rest on each. A claim that rests on several names one of them, so
    /// others may show once these are done.
    pub fn unchecked(&self) -> BTreeMap<&'static str, usize> {
        let mut out = BTreeMap::new();
        for claim in &self.claims {
            if let Basis::Unchecked(what) = claim.basis {
                *out.entry(what).or_default() += 1;
            }
        }
        out
    }

    /// Nothing failed. That does not say that everything was checked.
    pub fn ok(&self) -> bool {
        self.failed().next().is_none()
    }
}

/// The counts, then what is not met, the worst first, then the numbers to be looked up. `{:#}` has all claims.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let states = [State::Failed, State::NotChecked, State::LeansOn, State::Unproven, State::Met];
        let counts: Vec<_> = states.iter().map(|s| format!("{} {}", self.count(*s), s.text().to_lowercase())).collect();
        writeln!(f, "{} claims: {}", self.claims.len(), counts.join("; "))?;
        for state in &states[..if f.alternate() { 5 } else { 3 }] {
            for claim in self.claims.iter().filter(|c| c.state() == *state) {
                writeln!(f, "  {claim}")?;
            }
        }
        for (what, claims) in self.unchecked() {
            writeln!(f, "  to be looked up: {what} ({claims} claims)")?;
        }
        Ok(())
    }
}
