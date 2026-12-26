//! The bricks on a bench: `cargo test -p board` says that they do what their names say. Also examples of how each is used.
use crate::bricks::*;
use crate::kit::Board;
use crate::{called, plug};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan_parts::Capacitor;

plug!(Plug PlugPins { a 1, b 2, c 3 });

pins! { pub struct ConverterPins { vin: PowerIn "VIN" [1], gnd: PowerIn "GND" [2], to: Output "SW" [3], fb: Input "FB" [4], en: Input "EN" [5] } }
struct Converter {
    down: bool,
}
impl Part for Converter {
    type Pins = ConverterPins;
    called!("U", |_| "any converter".into());
}
impl Spice<ConverterPins> for Converter {
    fn spice(&self, p: &ConverterPins, d: &mut Deck) {
        let [input, to, gnd, sees, en] = [p.vin, p.to, p.gnd, p.fb, p.en].map(|p| d.net(p));
        // it wakes at 2.5 V and falls asleep at 2.3 V, and only while EN is high
        let up = stays(d, "up", &input, &gnd, [2.3, 2.5]);
        let on = format!("{up}*{}", above(&en, &gnd, 1.2, 0.2));
        let way = if self.down { To::Down(ohms(0.15)) } else { To::Up(volts(20.0)) };
        let (input, to, gnd, sees) = (&*input, &*to, &*gnd, &*sees);
        converts(d, &on, Converts { input, to, gnd, sees, wants: volts(0.8), most: amps(1.0), way, efficiency: 0.85 });
    }
}

pins! { pub struct AmpPins { plus: Input "+" [1], minus: Input "-" [2], out: Output "OUT" [3], vcc: PowerIn "V+" [4], gnd: PowerIn "V-" [5] } }
struct Amp;
impl Part for Amp {
    type Pins = AmpPins;
    called!("U", |_| "any op amp".into());
}
impl Spice<AmpPins> for Amp {
    fn spice(&self, p: &AmpPins, d: &mut Deck) {
        let [plus, minus, out, vcc, gnd] = [p.plus, p.minus, p.out, p.vcc, p.gnd].map(|p| d.net(p));
        amplifies(d, &plus, &minus, volts(0.0).tol(0.0), &out, &vcc, &gnd, 1e6, ohms(50.0));
    }
}

pins! { pub struct GatePins { input: Input "IN" [1], out: Output "OUT" [2], low: OpenCollector "OD" [3], vcc: PowerIn "VCC" [4], gnd: PowerIn "GND" [5] } }
struct Gate;
impl Part for Gate {
    type Pins = GatePins;
    called!("U", |_| "any buffer".into());
}
impl Spice<GatePins> for Gate {
    fn spice(&self, p: &GatePins, d: &mut Deck) {
        let [input, out, low, vcc, gnd] = [p.input, p.out, p.low, p.vcc, p.gnd].map(|p| d.net(p));
        let high = above(&input, &gnd, 1.5, 0.3);
        drives(d, &out, &vcc, &gnd, &high, ohms(40.0));
        sinks(d, &low, &gnd, &high, ohms(20.0));
        clamps(d, &out, &vcc, &gnd);
    }
}

fn r(ohm: f64) -> R {
    R(ohm, 0.01, watts(1.0))
}

fn grounded() -> Board {
    let mut b = Board::default();
    let gnd = b.net("GND");
    b.c.ground(gnd);
    b.put("J1", Plug, "a=IN b=GND c=nc");
    b
}

/// 5 V at IN, 20 ms, and what a net has at the end of it, for all corners.
fn after<'a>(b: &'a Board, more: impl Fn(Sim<'a>) -> Sim<'a>) -> Vec<Traces<'a>> {
    let sim = Sim::new(&b.c).drive_behind(b.at("IN"), Wave::step(0.0, 5.0, 0.0, 1e-4), ohms(0.1));
    more(sim).corners(1, seconds(20e-3), seconds(1e-5)).unwrap()
}

#[track_caller]
fn has(runs: &[Traces], b: &Board, net: &str, low: f64, high: f64) {
    for t in runs {
        let (lo, hi) = t.of(b.at(net)).between(15e-3, 19e-3).range();
        assert!(low <= lo && hi <= high, "{net}: {lo} to {hi} V with {}", t.corner);
    }
}

#[test]
fn steps_down() {
    let mut b = grounded();
    b.put("U1", Converter { down: true }, "IN GND SW FB IN");
    let coil = L { henries: henries(4.7e-6), ohms: ohms(0.05), full: amps(2.0), carries: amps(1.5) };
    b.put("L1", coil, "SW OUT");
    b.put("C1", Capacitor::ceramic(22e-6, 6.3), "OUT GND");
    b.put("R1", r(31.6e3), "OUT FB");
    b.put("R2", r(10e3), "FB GND");
    b.put("R3", r(10.0), "OUT GND");
    let runs = after(&b, |s| s);
    has(&runs, &b, "OUT", 3.2, 3.45);
    let takes = -runs[0].current(b.pin("U1.gnd")).between(15e-3, 19e-3).mean();
    println!("ground of the converter: {takes} A");
    // too much is asked: it gives 1 A and no more
    has(&after(&b, |s| s.load(b.at("OUT"), ohms(1.0))), &b, "OUT", 0.7, 1.05);
}

#[test]
fn steps_up() {
    let mut b = grounded();
    b.put("U1", Converter { down: false }, "IN GND OUT FB IN");
    b.put("C1", Capacitor::ceramic(22e-6, 25.0), "OUT GND");
    b.put("R1", r(140e3), "OUT FB");
    b.put("R2", r(10e3), "FB GND");
    b.put("R3", r(120.0), "OUT GND");
    let runs = after(&b, |s| s);
    has(&runs, &b, "OUT", 11.5, 12.6);
    // 1.2 W and 15 % come out of 5 V
    let sees = runs[0].of(b.at("IN")).between(15e-3, 19e-3).mean();
    assert!((0.24..0.33).contains(&((5.0 - sees) / 0.1)), "{sees}");
}

#[test]
fn transistors_and_diodes() {
    let mut b = grounded();
    let fet = |p_channel| Fet {
        name: "any",
        p_channel,
        stands: volts(20.0),
        gate: volts(12.0),
        threshold: volts(0.5).to(1.2),
        on: ohms(0.05),
        on_at: 4.5,
        carries: amps(2.0),
        heat: watts(0.5),
        farads: [500e-12, 50e-12],
    };
    let diode = |breaks| D {
        name: "any",
        drops: volts(0.7),
        with: 0.01,
        n: 1.8,
        carries: amps(1.0),
        surge: None,
        blocks: None,
        breaks,
        heat: None,
    };
    let bjt = |pnp| Bjt {
        name: "any",
        pnp,
        gain: ratio(100.0).to(300.0),
        stands: volts(40.0),
        carries: amps(0.2),
        heat: watts(0.3),
    };
    b.put("Q1", fet(true), "G=GND D=IN S=SAFE"); // against the wrong way round
    b.put("R1", r(10.0), "SAFE GND");
    b.put("Q2", fet(false), "G=IN D=LOW S=GND");
    b.put("R2", r(10.0), "IN LOW");
    b.put("R3", r(1e3), "IN ZENER");
    b.put("D1", diode(Some((volts(3.3), 5e-3, 5.0))), "K=ZENER A=GND");
    b.put("R4", r(1e3), "IN DROP");
    b.put("D2", diode(None), "A=DROP K=GND");
    b.put("R5", r(10e3), "IN BASE");
    b.put("Q3", bjt(false), "B=BASE E=GND C=COLLECTOR");
    b.put("R6", r(1e3), "IN COLLECTOR");
    b.put("R7", r(10e3), "BASE2 GND");
    b.put("Q4", bjt(true), "B=BASE2 E=IN C=COLLECTOR2");
    b.put("R8", r(1e3), "COLLECTOR2 GND");
    let runs = after(&b, |s| s);
    has(&runs, &b, "SAFE", 4.8, 5.0);
    has(&runs, &b, "LOW", 0.0, 0.06);
    has(&runs, &b, "ZENER", 3.1, 3.4);
    has(&runs, &b, "DROP", 0.55, 0.75);
    has(&runs, &b, "COLLECTOR", 0.0, 0.3);
    has(&runs, &b, "COLLECTOR2", 4.6, 5.0);
    let back = Sim::new(&b.c).drive_behind(b.at("IN"), Wave::step(0.0, -5.0, 0.0, 1e-4), ohms(0.1));
    has(&back.corners(0, seconds(20e-3), seconds(1e-5)).unwrap(), &b, "SAFE", -0.01, 0.01);
}

#[test]
fn amplifiers_and_gates() {
    let mut b = grounded();
    b.put("R1", r(9e3), "IN PLUS");
    b.put("R2", r(1e3), "PLUS GND");
    b.put("U1", Amp, "PLUS MINUS OUT IN GND");
    b.put("R3", r(3e3), "OUT MINUS");
    b.put("R4", r(1e3), "MINUS GND");
    b.put("U2", Gate, "IN HIGH LOW IN GND");
    b.put("R5", r(1e3), "IN LOW");
    b.put("R6", r(1e3), "HIGH GND");
    let runs = after(&b, |s| s);
    has(&runs, &b, "OUT", 1.85, 2.15);
    has(&runs, &b, "HIGH", 4.6, 4.9);
    has(&runs, &b, "LOW", 0.05, 0.15);
}
