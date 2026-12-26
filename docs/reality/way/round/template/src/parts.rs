//! The parts of this board that gruenspan-parts and `bricks` do not have. These two are made up, and so are their datasheets.
//!
//! The order for each: go through its datasheet once from front to back, and write down as you read
//! absolute maximum -> `ratings` and `limits`; recommended and electrical -> constants, for the model and for claims;
//! pins and application -> `needs`, and `asks` in the board; what it does -> `spice`, only as far as the board and its stories need it.
use crate::bricks::*;
use crate::called;
use gruenspan::prelude::*;

macro_rules! ld33 {
    ($at:literal) => {
        concat!("LD33 (made up), rev. 1, ", $at)
    };
}

pins! { pub struct Ld33Pins { gnd: PowerIn "GND" [1], out: PowerOut "OUT" [2], input: PowerIn "IN" [3] } }

/// A linear regulator, 3.3 V.
pub struct Ld33;

impl Part for Ld33 {
    type Pins = Ld33Pins;
    called!("U", |_| "LD33".into());
    fn ratings(&self, p: &Ld33Pins) -> Vec<Rating> {
        vec![Rating { from: p.input, to: p.gnd, volts: volts(-0.3).to(7.0).source(ld33!("page 2, absolute maximum")) }]
    }
    fn limits(&self, p: &Ld33Pins) -> Vec<Limit> {
        vec![
            Limit::Steady(p.out, amps(0.3).source(ld33!("page 2")).either_way()),
            Limit::Heat(watts(0.6).source(ld33!("page 2: 110 K/W, so 66 K more than what is around it"))),
        ]
    }
    fn needs(&self, p: &Ld33Pins) -> Vec<(Need, &'static str)> {
        vec![
            (Need::Decoupled(p.input, p.gnd, farads(1e-6)), ld33!("page 5: 1 uF at IN")),
            (Need::Decoupled(p.out, p.gnd, farads(4.7e-6)), ld33!("page 5: 4.7 uF at OUT")),
        ]
    }
}

impl Spice<Ld33Pins> for Ld33 {
    fn spice(&self, p: &Ld33Pins, d: &mut Deck) {
        let [input, out, gnd] = [p.input, p.out, p.gnd].map(|p| d.net(p));
        let on = above(&input, &gnd, 1.5, 0.5);
        let gives = volts(3.3).tol(0.02).source(ld33!("page 3"));
        let least = ohms(1.0).to(2.0).source(ld33!("page 3: 0.3 to 0.6 V at 300 mA"));
        passes(d, &input, &out, &gnd, &on, gives, least, amps(0.35).to(0.6).source(ld33!("page 3")));
        draws(d, &input, &gnd, amps(40e-6).to(90e-6).source(ld33!("page 3")), 2.0);
        diode(d, &out, &input, 0.8, 0.1, 1.5); // page 6: "a diode from OUT to IN"
    }
}

macro_rules! ts16 {
    ($at:literal) => {
        concat!("TS16 (made up), rev. 3, ", $at)
    };
}

pins! {
    /// All pins, by pad: two neighbours are only tried if both are here. Pads that are one inside the chip are one pin with several pads, and only those.
    pub struct Ts16Pins {
        vdd: PowerIn "VDD" [1], gnd: PowerIn "GND" [2, 10], scl: Input "SCL" [3], sda: Bidirectional "SDA" [4],
        int: OpenCollector "INT" [5], led: OpenCollector "LED" [6], mode: Input "MODE" [7], cap: PowerOut "CAP" [8],
        vio: PowerIn "VIO" [9], en: Input "EN" [11], tst: Input "TST" [12], io13: Bidirectional "IO13" [13],
        io14: Bidirectional "IO14" [14], io15: Bidirectional "IO15" [15], io16: Bidirectional "IO16" [16],
    }
}

/// A sensor with many pins, of which some matter here.
pub struct Ts16;

impl Part for Ts16 {
    type Pins = Ts16Pins;
    called!("U", |_| "TS16".into());
    fn ratings(&self, p: &Ts16Pins) -> Vec<Rating> {
        let most = ts16!("page 4, absolute maximum");
        let supply = volts(-0.3).to(4.0).source(most);
        // the same for every pin of a kind: against ground, and against the supply it belongs to
        let low = [p.scl, p.sda, p.int, p.led, p.mode, p.en].map(|pin| Rating { from: pin, to: p.gnd, volts: supply });
        let bus =
            [p.scl, p.sda, p.int].map(|pin| Rating { from: pin, to: p.vio, volts: volts(0.3).source(most).up_to() });
        let own = [p.mode, p.en].map(|pin| Rating { from: pin, to: p.vdd, volts: volts(0.3).source(most).up_to() });
        let supplies = [p.vdd, p.vio].map(|pin| Rating { from: pin, to: p.gnd, volts: supply });
        [&supplies[..], &low, &bus, &own].concat()
    }
    fn limits(&self, p: &Ts16Pins) -> Vec<Limit> {
        let pin = amps(0.01).source(ts16!("page 4: into any pin"));
        let sinks = [p.int, p.scl, p.sda].map(|p| Limit::Peak(p, pin.either_way()));
        let led = Limit::Steady(p.led, amps(0.02).source(ts16!("page 4")).up_to());
        [&sinks[..], &[led, Limit::Heat(watts(0.3).source(ts16!("page 4")))]].concat()
    }
    fn needs(&self, p: &Ts16Pins) -> Vec<(Need, &'static str)> {
        vec![
            (Need::Decoupled(p.vdd, p.gnd, farads(100e-9)), ts16!("page 11, figure 9")),
            (Need::Decoupled(p.vio, p.gnd, farads(100e-9)), ts16!("page 11, figure 9")),
            (Need::Decoupled(p.cap, p.gnd, farads(1e-6)), ts16!("page 11: 1 uF at CAP, and nothing else")),
            (Need::Tied(p.tst, p.gnd, ohms(0.0)), ts16!("page 3: TST to ground")),
        ]
    }
}

impl Ts16 {
    pub const VDD: Volts = volts(2.7).to(3.6).source(ts16!("page 5, recommended"));
}

/// Its supplies, what its pins do by themselves, and its own 1.2 V. What its program does with INT and LED is for the board's `busy`.
/// Not here: SDA talks to nobody, IO13 to IO16 are left open, and what it measures.
impl Spice<Ts16Pins> for Ts16 {
    fn spice(&self, p: &Ts16Pins, d: &mut Deck) {
        let [vdd, gnd, vio, cap, en] = [p.vdd, p.gnd, p.vio, p.cap, p.en].map(|p| d.net(p));
        d.resistor(&vdd, &en, ohms(70e3).to(130e3).source(ts16!("page 6: EN has 100 k to VDD, 30 %")));
        // awake from 2.4 V on, asleep again below 2.2 V (page 6), and while EN is low
        let up = stays(d, "up", &vdd, &gnd, [2.2, 2.4]);
        let on = format!("{up}*{}", above(&en, &gnd, 1.2, 0.2));
        draws(d, &vio, &gnd, amps(1e-6).to(20e-6).source(ts16!("page 6")), 1.5);
        passes(d, &vdd, &cap, &gnd, &on, volts(1.14).to(1.26).source(ts16!("page 6")), ohms(5.0), amps(0.03));
        draws(d, &cap, &gnd, amps(4e-3).to(6e-3).source(ts16!("page 6")), 1.0); // its inside lives from CAP
        // page 8, figure 4 shows the two diodes in its pins
        for pin in [p.scl, p.sda, p.int] {
            clamps(d, &d.net(pin), &vio, &gnd);
        }
        clamps(d, &d.net(p.mode), &vdd, &gnd);
    }
}
