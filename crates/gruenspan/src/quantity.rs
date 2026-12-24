//! Quantities: a range, a unit the compiler checks, and where the number comes from.
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, Div, Mul, Sub};

/// Where a number comes from. What is computed from several is only as good as the worst of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// A decision of the design: 3.3 V, 100 k.
    Given,
    /// A datasheet or a measurement somebody has looked at: name it, with the page.
    Source(&'static str),
    /// From memory, from another board, or a guess. Whatever rests on it is reported as such.
    Unchecked(&'static str),
}

impl Basis {
    fn worse(self, other: Basis) -> Basis {
        match (self, other) {
            (Basis::Unchecked(_), _) => self,
            (_, Basis::Unchecked(_)) => other,
            (Basis::Source(_), _) => self,
            _ => other,
        }
    }
}

pub trait Unit: 'static {
    const SYMBOL: &'static str;
}

/// A maker's test of how something gets old.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Life {
    pub hours: f64,
    /// How hot it was, in degrees Celsius.
    pub at: f64,
    /// What it is worth somewhere cooler, if anybody says that.
    pub cooler: Option<Cooler>,
    /// Which test it was, and where it stands.
    pub source: &'static str,
}

/// It lasts twice as long for every so many degrees less, but no longer than so many years.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cooler {
    pub twice: f64,
    pub most: f64,
    pub source: &'static str,
}

const HOURS: f64 = 24.0 * 365.25;

impl Life {
    /// So long is it at so many degrees. `None` if nobody says.
    pub fn years(&self, degrees: f64) -> Option<f64> {
        let years = self.hours / HOURS;
        self.cooler.map(|c| (years * ((self.at - degrees) / c.twice).exp2()).min(c.most))
    }
}

/// How old something is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Age {
    /// So many times as old as at the end of its maker's test, whatever that was.
    Lives(f64),
    /// So many years, at so many degrees Celsius. What nobody can tell in years is as at the end of its test once that many hours are over, and stays there.
    Years(f64, f64),
}

impl Age {
    /// How many lives that are for something with this life.
    pub fn lives(self, life: &Life) -> f64 {
        match self {
            Age::Lives(lives) => lives,
            Age::Years(years, degrees) => match life.years(degrees) {
                Some(one) => years / one,
                None => (years * HOURS / life.hours).min(1.0),
            },
        }
    }
}

/// From `lo` to `hi`, in the unit `U`.
pub struct Quantity<U> {
    pub lo: f64,
    pub hi: f64,
    pub basis: Basis,
    /// How far it may go by the end of its maker's life test, as a share of itself, and what test that is.
    pub drifts: Option<(f64, Life)>,
    unit: PhantomData<U>,
}

impl<U> Clone for Quantity<U> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<U> Copy for Quantity<U> {}

impl<U> PartialEq for Quantity<U> {
    fn eq(&self, other: &Self) -> bool {
        self.lo == other.lo && self.hi == other.hi
    }
}

impl<U> Quantity<U> {
    pub const fn new(lo: f64, hi: f64) -> Self {
        Quantity { lo, hi, basis: Basis::Given, drifts: None, unit: PhantomData }
    }

    /// Up to another value.
    pub const fn to(self, hi: f64) -> Self {
        Quantity { hi, ..self }
    }

    /// More or less by this share: 0.01 is 1 %.
    pub fn tol(self, share: f64) -> Self {
        let (a, b) = (self.lo.abs() * share, self.hi.abs() * share);
        Quantity { lo: self.lo - a, hi: self.hi + b, ..self }
    }

    /// Anything up to this.
    pub const fn up_to(self) -> Self {
        Quantity { lo: f64::NEG_INFINITY, ..self }
    }

    /// Somebody has looked this number up, here.
    pub const fn source(self, place: &'static str) -> Self {
        Quantity { basis: Basis::Source(place), ..self }
    }

    /// Nobody has. Say what it is and where it is from.
    pub const fn unchecked(self, what: &'static str) -> Self {
        Quantity { basis: Basis::Unchecked(what), ..self }
    }

    /// It gets old: by the end of its maker's life test it may be more or less by this share.
    pub const fn drifts(self, share: f64, life: Life) -> Self {
        Quantity { drifts: Some((share, life)), ..self }
    }

    /// Where it may be at that age. The makers give one point, the end of the first: the way there and beyond is taken as straight. What nobody has said anything about stays as it is, and what is above nothing stays so.
    pub fn after(self, age: Age) -> Self {
        let far = self.drifts.map_or(0.0, |(share, life)| share * age.lives(&life));
        let lo = self.lo - self.lo.abs() * far;
        let lo = if self.lo > 0.0 { lo.max(self.lo / 20.0) } else { lo };
        Quantity { lo, hi: self.hi + self.hi.abs() * far, ..self }
    }

    pub fn mid(self) -> f64 {
        (self.lo + self.hi) / 2.0
    }

    /// Only its largest value.
    pub fn most(self) -> Self {
        Quantity { lo: self.hi, ..self }
    }

    /// Only its smallest value.
    pub fn least(self) -> Self {
        Quantity { hi: self.lo, ..self }
    }

    /// The same the other way round as well: 20 V as -20 to 20 V.
    pub fn either_way(self) -> Self {
        let most = self.lo.abs().max(self.hi.abs());
        Quantity { lo: -most, hi: most, ..self }
    }

    /// As good as that number: from the same source.
    pub fn like(self, other: Self) -> Self {
        Quantity { basis: other.basis, ..self }
    }

    /// The range that holds both.
    pub fn with(self, other: Self) -> Self {
        Self::ranged(self.lo.min(other.lo), self.hi.max(other.hi), self.basis.worse(other.basis))
    }

    /// Does all of it lie in the other one? What is not a number lies nowhere.
    pub fn within(self, allowed: Self) -> bool {
        allowed.lo <= self.lo && self.lo <= self.hi && self.hi <= allowed.hi
    }

    fn ranged(lo: f64, hi: f64, basis: Basis) -> Self {
        Quantity { basis, ..Quantity::new(lo, hi) }
    }

    /// The range of what `f` makes of the corners; all there is, where one of them is not a number.
    fn corners<A, B>(a: Quantity<A>, b: Quantity<B>, f: fn(f64, f64) -> f64) -> Self {
        let all = [f(a.lo, b.lo), f(a.lo, b.hi), f(a.hi, b.lo), f(a.hi, b.hi)];
        let basis = a.basis.worse(b.basis);
        if all.iter().any(|x| x.is_nan()) {
            return Self::ranged(f64::NEG_INFINITY, f64::INFINITY, basis);
        }
        Self::ranged(all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(f64::MIN, f64::max), basis)
    }

    fn quotient<A, B>(a: Quantity<A>, b: Quantity<B>) -> Self {
        if b.lo <= 0.0 && 0.0 <= b.hi {
            return Self::ranged(f64::NEG_INFINITY, f64::INFINITY, a.basis.worse(b.basis));
        }
        Self::corners(a, b, |x, y| x / y)
    }
}

impl<U> Add for Quantity<U> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::ranged(self.lo + o.lo, self.hi + o.hi, self.basis.worse(o.basis))
    }
}

impl<U> Sub for Quantity<U> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::ranged(self.lo - o.hi, self.hi - o.lo, self.basis.worse(o.basis))
    }
}

impl<U> std::iter::Sum for Quantity<U> {
    fn sum<I: Iterator<Item = Self>>(all: I) -> Self {
        all.fold(Quantity::new(0.0, 0.0), |a, b| a + b)
    }
}

impl<U> Mul<f64> for Quantity<U> {
    type Output = Self;
    fn mul(self, by: f64) -> Self {
        Self::corners(self, Quantity::<Number>::new(by, by), |x, y| x * y)
    }
}

impl<U> Div<f64> for Quantity<U> {
    type Output = Self;
    fn div(self, by: f64) -> Self {
        Self::quotient(self, Quantity::<Number>::new(by, by))
    }
}

impl<U> Div for Quantity<U> {
    type Output = Ratio;
    fn div(self, o: Self) -> Ratio {
        Ratio::quotient(self, o)
    }
}

impl Ratio {
    /// The natural logarithm: a capacitor is down to a share after `r * c * (from / to).ln()`.
    pub fn ln(self) -> Ratio {
        let of = |x: f64| if x > 0.0 { x.ln() } else { f64::NEG_INFINITY };
        Self::ranged(of(self.lo), of(self.hi), self.basis)
    }
}

impl Add<f64> for Ratio {
    type Output = Ratio;
    fn add(self, o: f64) -> Ratio {
        self + ratio(o)
    }
}

macro_rules! units {
    ($($unit:ident $many:ident $make:ident $symbol:literal;)*) => {$(
        #[derive(Clone, Copy, Debug)]
        pub enum $unit {}
        impl Unit for $unit {
            const SYMBOL: &'static str = $symbol;
        }
        pub type $many = Quantity<$unit>;
        pub const fn $make(value: f64) -> $many {
            Quantity::new(value, value)
        }
    )*};
}

units! {
    Number Ratio ratio "";
    Volt Volts volts "V";
    Amp Amps amps "A";
    Ohm Ohms ohms "ohm";
    Farad Farads farads "F";
    Henry Henries henries "H";
    Second Seconds seconds "s";
    Watt Watts watts "W";
}

macro_rules! products {
    ($($a:ident * $b:ident = $c:ident;)*) => {$(
        impl Mul<Quantity<$b>> for Quantity<$a> {
            type Output = Quantity<$c>;
            fn mul(self, o: Quantity<$b>) -> Quantity<$c> {
                Quantity::corners(self, o, |x, y| x * y)
            }
        }
    )*};
}

macro_rules! quotients {
    ($($a:ident / $b:ident = $c:ident;)*) => {$(
        impl Div<Quantity<$b>> for Quantity<$a> {
            type Output = Quantity<$c>;
            fn div(self, o: Quantity<$b>) -> Quantity<$c> {
                Quantity::quotient(self, o)
            }
        }
    )*};
}

products! {
    Number * Number = Number;
    Volt * Number = Volt; Number * Volt = Volt;
    Amp * Number = Amp; Number * Amp = Amp;
    Ohm * Number = Ohm; Number * Ohm = Ohm;
    Watt * Number = Watt; Number * Watt = Watt;
    Second * Number = Second; Number * Second = Second;
    Amp * Ohm = Volt; Ohm * Amp = Volt;
    Volt * Amp = Watt; Amp * Volt = Watt;
    Ohm * Farad = Second; Farad * Ohm = Second;
}

quotients! {
    Volt / Number = Volt; Amp / Number = Amp; Ohm / Number = Ohm; Watt / Number = Watt; Second / Number = Second;
    Volt / Amp = Ohm; Volt / Ohm = Amp;
    Watt / Volt = Amp; Watt / Amp = Volt;
    Henry / Ohm = Second; Second / Ohm = Farad; Second / Farad = Ohm;
}

/// 0.0033 as "3.3 m".
fn short(value: f64) -> (f64, &'static str) {
    const STEPS: [(f64, &str); 7] =
        [(1e6, "M"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "u"), (1e-9, "n"), (1e-12, "p")];
    let size = value.abs();
    if size == 0.0 || !size.is_finite() {
        return (1.0, "");
    }
    STEPS.into_iter().find(|s| size >= s.0 * 0.9995).unwrap_or(STEPS[6])
}

/// Three digits that count, and no zeros behind them.
fn digits(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return format!("{value}");
    }
    let places = (2 - value.abs().log10().floor() as i32).max(0) as usize;
    let text = format!("{value:.places$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').into() } else { text }
}

impl<U: Unit> fmt::Display for Quantity<U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (by, prefix) = if U::SYMBOL.is_empty() {
            (1.0, "")
        } else {
            short(if self.lo.is_finite() { self.lo.abs().max(self.hi.abs()) } else { self.hi })
        };
        // next to 34 V, 0.2 nV is nothing
        let size = self.lo.abs().max(self.hi.abs());
        let seen = |x: f64| if size.is_finite() && x.abs() < size * 1e-5 { 0.0 } else { x / by };
        let (lo, hi) = (digits(seen(self.lo)), digits(seen(self.hi)));
        let unit = format!("{prefix}{}", U::SYMBOL);
        let space = if unit.is_empty() { "" } else { " " };
        if self.lo == f64::NEG_INFINITY && self.hi.is_finite() {
            return write!(f, "up to {}{space}{unit}", digits(self.hi / by));
        }
        if lo == hi { write!(f, "{lo}{space}{unit}") } else { write!(f, "{lo} to {hi}{space}{unit}") }
    }
}

impl<U: Unit> fmt::Debug for Quantity<U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self} ({:?})", self.basis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2000 h at 105 degrees are 8 times as long at 75, and 180 years at 25, which nobody believes.
    #[test]
    fn a_life_is_longer_where_it_is_cooler() {
        let life =
            Life { hours: 2000.0, at: 105.0, cooler: Some(Cooler { twice: 10.0, most: 15.0, source: "" }), source: "" };
        assert!((life.years(75.0).unwrap() - 16000.0 / 8766.0).abs() < 1e-9);
        assert_eq!(life.years(25.0), Some(15.0));
        assert!((Age::Years(30.0, 25.0).lives(&life) - 2.0).abs() < 1e-9);
        // nobody says what cooler is worth: it is as at the end of its test, and stays so
        let silent = Life { cooler: None, ..life };
        assert_eq!(silent.years(25.0), None);
        assert_eq!(Age::Years(30.0, 25.0).lives(&silent), 1.0);
        assert!((Age::Years(0.1, 25.0).lives(&silent) - 0.4383).abs() < 1e-9);
    }

    #[test]
    fn what_gets_old_lies_further_apart() {
        let life = Life { hours: 1000.0, at: 85.0, cooler: None, source: "" };
        let new = ohms(100.0).tol(0.1);
        let old = new.drifts(0.1, life).after(Age::Lives(2.0));
        assert!((old.lo - 72.0).abs() < 1e-9 && (old.hi - 132.0).abs() < 1e-9);
        // what is above nothing stays so, and what nobody has said anything about stays new
        assert_eq!(new.drifts(0.1, life).after(Age::Lives(20.0)).lo, 4.5);
        assert!(new.after(Age::Lives(20.0)) == new);
    }

    #[test]
    fn a_range_keeps_its_worst_corners() {
        let i = volts(8.0).to(16.0) / ohms(1000.0).tol(0.1);
        assert!((i.lo - 8.0 / 1100.0).abs() < 1e-12 && (i.hi - 16.0 / 900.0).abs() < 1e-12);
        let p = volts(-1.0).to(2.0) * amps(-3.0).to(1.0);
        assert_eq!((p.lo, p.hi), (-6.0, 3.0));
        let d = volts(5.0).to(6.0) - volts(1.0).to(2.0);
        assert_eq!((d.lo, d.hi), (3.0, 5.0));
    }

    #[test]
    fn what_may_be_divided_by_zero_is_within_nothing_finite() {
        let q = volts(1.0) / ohms(0.0).to(1.0);
        assert!(!q.within(amps(-1e9).to(1e9)));
        let undefined = q * ohms(0.0);
        assert!(!undefined.within(volts(-1e9).to(1e9)));
    }

    #[test]
    fn the_worst_basis_wins() {
        let seen = volts(0.765).source("sheet, page 6");
        let guess = ohms(10.0).unchecked("a guess");
        assert_eq!((seen / ohms(1.0)).basis, Basis::Source("sheet, page 6"));
        assert_eq!((seen / guess + amps(1.0)).basis, Basis::Unchecked("a guess"));
    }

    #[test]
    fn it_reads_as_people_write_it() {
        assert_eq!(volts(3.174).to(3.4066).to_string(), "3.17 to 3.41 V");
        assert_eq!(ohms(330e3).to_string(), "330 kohm");
        assert_eq!(amps(0.35).to_string(), "350 mA");
        assert_eq!(farads(100e-9).to_string(), "100 nF");
        assert_eq!(ratio(23.4).to_string(), "23.4");
        assert_eq!(volts(0.0).to(20.0).to_string(), "0 to 20 V");
        assert_eq!(ohms(100.0).to_string(), "100 ohm");
        assert_eq!(watts(1.0).to_string(), "1 W");
        assert_eq!(volts(-1.6e-10).to(34.3).to_string(), "0 to 34.3 V");
        assert_eq!(seconds(50e-6).to(20e-3).to_string(), "0.05 to 20 ms");
    }
}
