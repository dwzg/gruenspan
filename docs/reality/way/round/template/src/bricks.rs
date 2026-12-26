//! Parts by their numbers, and bricks to build the model of a chip from. Take, change, throw away.
//!
//! Every number that goes in brings its origin: `.source("sheet, page")` if you have read it, `.unchecked("what it is")` if not.
#![allow(dead_code)] // no board needs them all
use gruenspan::prelude::*;

const VT: f64 = 0.02585;

/// What `Part` wants of every part: its letter, its footprint (nobody looks at it here), its value, and that it has a model.
#[macro_export]
macro_rules! called {
    ($prefix:literal, $value:expr) => {
        fn prefix(&self) -> &str {
            $prefix
        }
        fn footprint(&self) -> &str {
            "not:looked_at"
        }
        fn value(&self) -> String {
            let value: fn(&Self) -> String = $value;
            value(self)
        }
        fn spice(&self) -> Option<&dyn Spice<Self::Pins>> {
            Some(self)
        }
    };
}

/// A plug, a row of pins, a pad: copper only. The second name is that of its pins: `plug!(Usb UsbPins { vbus 1, dm 2, dp 3, gnd 4 });`
#[macro_export]
macro_rules! plug {
    ($name:ident $pins:ident { $($pin:ident $pad:literal),+ $(,)? }) => {
        gruenspan::pins! { pub struct $pins { $($pin: Passive "" [$pad]),+ } }
        pub struct $name;
        impl Part for $name {
            type Pins = $pins;
            $crate::called!("J", |_| String::new());
        }
        impl Spice<$pins> for $name {
            fn spice(&self, _: &$pins, _: &mut Deck) {}
        }
    };
}

pins! { pub struct Two { a: Passive "A" [1], b: Passive "B" [2] } }

/// A resistor of any size: ohms, tolerance (0.01 is 1 %), watts.
pub struct R(pub f64, pub f64, pub Watts);

impl Part for R {
    type Pins = Two;
    called!("R", |r| ohms(r.0).to_string());
    fn limits(&self, _: &Two) -> Vec<Limit> {
        vec![Limit::Heat(self.2)]
    }
    fn roles(&self, p: &Two) -> Vec<Role> {
        vec![Role::Resists(p.a, p.b, ohms(self.0))]
    }
}
impl Spice<Two> for R {
    fn spice(&self, p: &Two, d: &mut Deck) {
        d.resistor(&d.net(p.a), &d.net(p.b), ohms(self.0).tol(self.1));
    }
}

/// A coil: what it has, what it loses, at what peak it is full, what it carries for good.
pub struct L {
    pub henries: Henries,
    pub ohms: Ohms,
    pub full: Amps,
    pub carries: Amps,
}

impl Part for L {
    type Pins = Two;
    called!("L", |l| l.henries.to_string());
    fn limits(&self, p: &Two) -> Vec<Limit> {
        vec![Limit::Peak(p.a, self.full.either_way()), Limit::Steady(p.a, self.carries.either_way())]
    }
    fn roles(&self, p: &Two) -> Vec<Role> {
        vec![Role::Chokes(p.a, p.b, self.henries)]
    }
}
impl Spice<Two> for L {
    fn spice(&self, p: &Two, d: &mut Deck) {
        let inner = d.inner("coil");
        d.inductor(&d.net(p.a), &inner, self.henries);
        d.resistor(&inner, &d.net(p.b), self.ohms);
    }
}

pins! { pub struct DiodeKA { k: Passive "K" [1], a: Passive "A" [2] } }

/// Any diode: rectifier, Schottky, LED, zener, surge stopper.
#[derive(Clone)]
pub struct D {
    pub name: &'static str,
    /// Forwards: so many volts with so many amps.
    pub drops: Volts,
    pub with: f64,
    /// How soft it is: 1.05 Schottky, 1.8 silicon, 2 to 4 an LED.
    pub n: f64,
    pub carries: Amps,
    /// One half sine, and how long that is.
    pub surge: Option<(Amps, Seconds)>,
    /// Backwards, at any moment. `None` for one that is there to break through.
    pub blocks: Option<Volts>,
    /// Breaks through: so many volts with so many amps, and what is in series then.
    pub breaks: Option<(Volts, f64, f64)>,
    pub heat: Option<Watts>,
}

impl Part for D {
    type Pins = DiodeKA;
    called!("D", |d| d.name.into());
    fn ratings(&self, p: &DiodeKA) -> Vec<Rating> {
        self.blocks.map(|v| Rating { from: p.k, to: p.a, volts: v.up_to() }).into_iter().collect()
    }
    fn limits(&self, p: &DiodeKA) -> Vec<Limit> {
        let back = if self.breaks.is_some() { self.carries.either_way() } else { self.carries.up_to() };
        let surge = self.surge.map(|(most, long)| Limit::Surge(p.a, most, long));
        [Limit::Steady(p.a, back)].into_iter().chain(surge).chain(self.heat.map(Limit::Heat)).collect()
    }
    fn roles(&self, p: &DiodeKA) -> Vec<Role> {
        vec![Role::Rectifies(p.a, p.k)]
    }
}
impl Spice<DiodeKA> for D {
    fn spice(&self, p: &DiodeKA, d: &mut Deck) {
        let (a, k, drops) = (d.net(p.a), d.net(p.k), d.pick(self.drops));
        diode(d, &a, &k, drops, self.with, self.n);
        if let Some((volts, with, ohm)) = self.breaks {
            let (bv, way) = (d.pick(volts), d.inner("breaks"));
            let model = d.model(format!("D(is=1e-15 n=1 bv={:e} ibv={with:e} rs={ohm:e})", bv - with * ohm));
            // (forwards it has the other one)
            d.element('D', format!("{way} {k} {model}"));
            let one_way = d.model("D(is=1n n=0.1)");
            d.element('D', format!("{way} {a} {one_way}"));
        }
    }
}

/// From `a` to `k`, by one point of its curve.
pub fn diode(d: &mut Deck, a: &str, k: &str, drops: f64, with: f64, n: f64) {
    let rs = 0.03 * drops / with;
    let is = with * (-(drops - with * rs) / (n * VT)).exp();
    let model = d.model(format!("D(is={is:e} n={n} rs={rs:e} cjo=10p)"));
    d.element('D', format!("{a} {k} {model}"));
}

pins! { pub struct Gsd { g: Input "G" [1], s: Passive "S" [2], d: Passive "D" [3] } }

/// A MOSFET with its body diode. All numbers as if it were N-channel. Join its pins by letter: packages differ.
pub struct Fet {
    pub name: &'static str,
    pub p_channel: bool,
    pub stands: Volts,
    pub gate: Volts,
    pub threshold: Volts,
    /// While on, with so many volts at the gate.
    pub on: Ohms,
    pub on_at: f64,
    pub carries: Amps,
    pub heat: Watts,
    /// Ciss, Crss.
    pub farads: [f64; 2],
}

impl Part for Fet {
    type Pins = Gsd;
    called!("Q", |q| q.name.into());
    fn ratings(&self, p: &Gsd) -> Vec<Rating> {
        let (high, low) = if self.p_channel { (p.s, p.d) } else { (p.d, p.s) };
        let gate = Rating { from: p.g, to: p.s, volts: self.gate.either_way() };
        vec![gate, Rating { from: high, to: low, volts: self.stands.up_to() }]
    }
    fn limits(&self, p: &Gsd) -> Vec<Limit> {
        vec![Limit::Steady(p.d, self.carries.either_way()), Limit::Heat(self.heat)]
    }
}
impl Spice<Gsd> for Fet {
    fn spice(&self, p: &Gsd, d: &mut Deck) {
        let ([g, s, dr], channel) = ([p.g, p.s, p.d].map(|p| d.net(p)), d.inner("channel"));
        let (vt, on) = (d.pick(self.threshold), d.pick(self.on));
        let (kind, vto) = if self.p_channel { ("PMOS", -vt) } else { ("NMOS", vt) };
        // half of what is left while it is on is a resistor, the other half the channel
        let model = d.model(format!("{kind}(level=1 vto={vto} kp={:e})", 2.0 / on / (self.on_at - vt)));
        d.element('M', format!("{channel} {g} {s} {s} {model}"));
        d.element('R', format!("{dr} {channel} {:e}", on / 2.0));
        d.element('C', format!("{g} {s} {:e}", self.farads[0] - self.farads[1]));
        d.element('C', format!("{g} {dr} {:e}", self.farads[1]));
        let (a, k) = if self.p_channel { (&dr, &s) } else { (&s, &dr) };
        diode(d, a, k, 0.8, 0.1, 1.5);
    }
}

pins! { pub struct Bec { b: Input "B" [1], e: Passive "E" [2], c: Passive "C" [3] } }

/// A bipolar transistor. Voltages and currents as if it were an NPN. Join its pins by letter.
pub struct Bjt {
    pub name: &'static str,
    pub pnp: bool,
    pub gain: Ratio,
    pub stands: Volts,
    pub carries: Amps,
    pub heat: Watts,
}

impl Part for Bjt {
    type Pins = Bec;
    called!("Q", |q| q.name.into());
    fn ratings(&self, p: &Bec) -> Vec<Rating> {
        let ((from, to), (base, emitter)) = if self.pnp { ((p.e, p.c), (p.b, p.e)) } else { ((p.c, p.e), (p.e, p.b)) };
        let back = volts(5.0).unchecked("base backwards: 5 V, as most small ones");
        vec![Rating { from, to, volts: self.stands.up_to() }, Rating { from: base, to: emitter, volts: back.up_to() }]
    }
    fn limits(&self, p: &Bec) -> Vec<Limit> {
        vec![Limit::Steady(p.c, self.carries.either_way()), Limit::Heat(self.heat)]
    }
}
impl Spice<Bec> for Bjt {
    fn spice(&self, p: &Bec, d: &mut Deck) {
        let ([c, b, e], gain) = ([p.c, p.b, p.e].map(|p| d.net(p)), d.pick(self.gain));
        let kind = if self.pnp { "PNP" } else { "NPN" };
        let model = d.model(format!("{kind}(is=1e-14 bf={gain} rb=10 rc=0.5 cjc=8p cje=20p tf=0.5n)"));
        d.element('Q', format!("{c} {b} {e} {model}"));
    }
}

// ---- Bricks. They take names of nets (`deck.net(pin)`). What says "on" is an expression from 0 to 1. Slopes and no steps: a simulator does not like what jumps.

/// 0 to 1, as the voltage from `gnd` to `net` goes past `at`, within so many volts.
pub fn above(net: &str, gnd: &str, at: f64, within: f64) -> String {
    format!("max(0,min(1,(v({net})-v({gnd})-{at:e})/{within:e}+0.5))")
}

/// The same with a memory: on above `on`, off below `off`. For a supply that is watched, or a Schmitt trigger.
pub fn stays(d: &mut Deck, name: &str, net: &str, gnd: &str, [off, on]: [f64; 2]) -> String {
    let (held, wide) = (d.inner(name), 0.1 * (on - off));
    let goes = format!("max(0,min(1,(v({net})-v({gnd})-{on:e}+{:e}*v({held}))/{wide:e}))", on - off + wide);
    d.element('B', format!("0 {held} I = 1u*({goes}-v({held}))/5u"));
    d.element('C', format!("{held} 0 1u"));
    format!("max(0,min(1,(v({held})-0.4)/0.2))")
}

/// It takes a current from its supply: all of it from `from` volts on, less below.
pub fn draws(d: &mut Deck, vcc: &str, gnd: &str, takes: Amps, from: f64) {
    let takes = d.pick(takes);
    d.element('B', format!("{vcc} {gnd} I = {takes:e}*max(0,min(1,(v({vcc})-v({gnd}))/{from:e}))"));
}

/// The two diodes inside most pins: to its supply and from its ground. Through these a chip is fed that has no supply.
pub fn clamps(d: &mut Deck, pin: &str, vcc: &str, gnd: &str) {
    diode(d, pin, vcc, 0.7, 1e-3, 1.5);
    diode(d, gnd, pin, 0.7, 1e-3, 1.5);
}

/// Current from `input` to `out` until `out` has `gives`: a linear regulator, a charger, a load switch (then `gives` is more than there ever is).
/// `least` is what is left between the two when it is wide open, `most` where it stops.
#[allow(clippy::too_many_arguments)]
pub fn passes(d: &mut Deck, input: &str, out: &str, gnd: &str, on: &str, gives: Volts, least: Ohms, most: Amps) {
    let (gives, least, most) = (d.pick(gives), d.pick(least), d.pick(most));
    // (with all it can give it is 1 % low)
    let wants = format!("({gives:e}-v({out})+v({gnd}))*{:e}", 100.0 * most / gives);
    d.element('B', format!("{input} {out} I = {on}*max(0,min({most:e},min({wants},(v({input})-v({out}))/{least:e})))"));
}

pub enum To {
    /// Down, and so much is between input and output when it is wide open.
    Down(Ohms),
    /// Up, or both. It stops at so many volts: its overvoltage protection, or what its switch bears.
    Up(Volts),
}

/// A switching converter as a mean over many switchings.
pub struct Converts<'n> {
    pub input: &'n str,
    /// Where its current comes out. When it steps down: SW, and the coil carries it on. When it steps up: VOUT, and the coil carries nothing in
    /// the model (through it the simulator gets stuck), so say in `needs()` that it has to be there, and in a claim what it carries.
    pub to: &'n str,
    pub gnd: &'n str,
    /// What it holds at `wants`: FB, or its output where the divider is inside.
    pub sees: &'n str,
    pub wants: Volts,
    pub most: Amps,
    pub way: To,
    pub efficiency: f64,
}

pub fn converts(d: &mut Deck, on: &str, c: Converts) {
    let Converts { input, to, gnd, sees, .. } = c;
    let (wants, most) = (d.pick(c.wants), d.pick(c.most));
    let (soft, flows) = (d.inner("soft"), d.inner("flows"));
    // it starts within some ms, and answers within some us
    d.element('B', format!("0 {soft} I = {on}*(1.02-v({soft}))*1m-(1-{on})*v({soft})*10m"));
    d.element('C', format!("{soft} 0 1u"));
    let wrong = format!("({wants:e}*min(1,v({soft}))-v({sees})+v({gnd}))/{:e}", 0.02 * wants);
    d.element('B', format!("0 {flows} I = 1m*({on}*{most:e}*max(0,min(1,{wrong}))-v({flows}))"));
    d.element('C', format!("{flows} 0 5n"));
    let room = match c.way {
        To::Down(least) => format!("max(0,(v({input})-v({to}))/{:e})", d.pick(least)),
        To::Up(tops) => format!("{most:e}*(1-{})", above(to, gnd, d.pick(tops), 0.2)),
    };
    let current = d.inner("current");
    d.element('B', format!("{current} 0 V = max(0,min(v({flows}),{room}))"));
    d.element('B', format!("{gnd} {to} I = v({current})"));
    // (and nothing can be drawn from an input that has nothing left)
    let takes = format!(
        "{}*max(0,v({to})-v({gnd}))/max(v({input})-v({gnd}),0.5)/{}",
        above(input, gnd, 0.5, 0.5),
        c.efficiency
    );
    d.element('B', format!("{input} {gnd} I = v({current})*{takes}"));
}

/// An output that pushes and pulls: high while `high` is 1. What it gives comes out of its supply, and without one it lets go.
pub fn drives(d: &mut Deck, out: &str, vcc: &str, gnd: &str, high: &str, through: Ohms) {
    let (through, lives) = (d.pick(through), above(vcc, gnd, 1.0, 0.5));
    d.element('B', format!("{vcc} {out} I = {lives}*({high})*(v({vcc})-v({out}))/{through:e}"));
    d.element('B', format!("{out} {gnd} I = {lives}*(1-({high}))*(v({out})-v({gnd}))/{through:e}"));
}

/// An output that only pulls down (open drain): while `low` is 1.
pub fn sinks(d: &mut Deck, out: &str, gnd: &str, low: &str, through: Ohms) {
    let through = d.pick(through);
    d.element('B', format!("{out} {gnd} I = ({low})*(v({out})-v({gnd}))/{through:e}"));
}

/// An amplifier: its two inputs, so many hertz at which it amplifies once no more, and what is in series with its output.
#[allow(clippy::too_many_arguments)]
pub fn amplifies(
    d: &mut Deck,
    plus: &str,
    minus: &str,
    off: Volts,
    out: &str,
    vcc: &str,
    gnd: &str,
    hertz: f64,
    through: Ohms,
) {
    let (off, through, x) = (d.pick(off), d.pick(through), d.inner("x"));
    let per_volt = std::f64::consts::TAU * hertz * 1e-9;
    let back = format!("1m*max(0,v({x})-v({vcc}))-1m*max(0,v({gnd})-v({x}))");
    d.element('B', format!("0 {x} I = max(-1m,min(1m,{per_volt:e}*(v({plus})-v({minus})+{off:e})))-{back}"));
    d.element('C', format!("{x} 0 1n"));
    let lives = above(vcc, gnd, 1.0, 0.5);
    let to = format!("max(v({gnd}),min(v({vcc}),v({x})))");
    d.element('B', format!("{vcc} {out} I = {lives}*max(0,({to}-v({out}))/{through:e})"));
    d.element('B', format!("{out} {gnd} I = {lives}*max(0,(v({out})-{to})/{through:e})"));
}
