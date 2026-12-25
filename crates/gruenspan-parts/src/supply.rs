//! What makes one voltage out of another.
use crate::circuits::{CarInput, CarInputPorts, Divider};
use crate::parts::*;
use gruenspan::guest::Guest;
use gruenspan::prelude::*;

const TI: &str = "TI LMR16006 datasheet (SNVSA24), 11.1 layout guidelines";

pub struct SupplyPorts {
    pub vin: Node,
    pub vout: Node,
    pub gnd: Node,
    /// What it gives, by the tolerances of its parts.
    pub gives: Volts,
    /// Where the current comes in, and where it leaves.
    pub input: Pin,
    pub output: Pin,
    /// Nets that noise from elsewhere must not reach.
    pub quiet: Vec<Node>,
}

/// What a supply is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Wanted {
    pub volts: f64,
    pub amps: Amps,
    /// What it sees at its input.
    pub from: Volts,
}

/// Any circuit that makes a voltage. One can stand in for the other.
pub trait Supply: Block<Ports = SupplyPorts> {}

/// LMR16006X, 0.7 MHz: up to 0.6 A out of 4 to 60 V. For a truck as well as for a car.
pub struct Buck(pub Wanted);
impl Supply for Buck {}

impl Block for Buck {
    type Ports = SupplyPorts;

    fn build(&self, c: &mut Circuit) -> SupplyPorts {
        let Wanted { volts: out, amps: drawn, from } = self.0;
        let divider = Divider::giving(out / Lmr16006x::FEEDBACK.mid(), 100e3);
        let gives = Lmr16006x::FEEDBACK * divider.times();
        let taken = amps(0.0).to(out * drawn.hi / 0.8 / from.lo); // (0.8: its efficiency at the worst)
        let vin = c.load("vin", Lmr16006x::TAKES, taken);
        let vout = c.source("vout", gives, Lmr16006x::GIVES);
        let (gnd, sw, cb) = (c.node("gnd"), c.node("sw"), c.node("cb"));

        let ic = c.part("ic", Lmr16006x);
        let cin = c.part("cin", Capacitor::ceramic(100e-9, 100.0));
        let cin2 = c.part("cin2", Capacitor::ceramic(2.2e-6, 100.0).size_1206());
        let cin3 = c.part("cin3", Capacitor::ceramic(2.2e-6, 100.0).size_1206());
        let boot = c.part("boot", Capacitor::small());
        let enable = c.part("enable", Resistor::new(100e3));
        let diode = c.part("diode", SchottkyPmeg10010);
        let coil = c.part("coil", Coil22u);
        let cout = c.part("cout", Capacitor::ceramic(10e-6, 25.0));
        let cout2 = c.part("cout2", Capacitor::ceramic(10e-6, 25.0));
        let d = c.block("divider", &divider);

        c.join((vin, ic.vin, cin.a, cin2.a, cin3.a, enable.a));
        c.join((enable.b, ic.shutdown));
        c.join((sw, ic.sw, boot.b, diode.cathode, coil.a));
        c.join((cb, ic.cb, boot.a));
        c.join((vout, coil.b, cout.a, cout2.a, d.top));
        c.join((d.out, ic.fb));
        c.join((gnd, ic.gnd, diode.anode, d.gnd, [cin.b, cin2.b, cin3.b, cout.b, cout2.b]));
        c.lines(sw).track(0.6);
        c.lines(cb).track(0.4);
        c.volts(sw, volts(-1.0).to(from.hi + 0.5));
        c.volts_between(cb, sw, Lmr16006x::BOOT);
        c.volts(ic.fb, Lmr16006x::FEEDBACK.with(volts(0.0)));
        c.volts(ic.shutdown, volts(0.0).with(from));

        c.require(path(cin.a, ic.vin, 3.0), &format!("{TI}: Cin close to VIN"));
        let why = format!("{TI}: short ground between diode, Cin and Cout; what switches there radiates");
        c.require(path(cin.b, diode.anode, 5.0), &why);
        c.require(path(diode.cathode, ic.sw, 4.0), &why);
        c.require(path(coil.a, ic.sw, 8.0), &format!("{TI}: short switch node"));
        let why = "the boot capacitor drives the switch: right at CB and SW".to_string();
        c.require(path(boot.b, ic.sw, 3.0), &why);
        c.require(path(boot.a, ic.cb, 3.0), &why);
        let why = format!("{TI}: Cout at the junction of the coil and the diode");
        c.require(path(cout.b, diode.anode, 5.0), &why);
        c.require(path(cout.a, coil.b, 6.0), &why);
        let why = "a high-ohmic node beside a switch node: the divider at the FB pin";
        c.require(path(d.low.a, ic.fb, 3.0), why);
        c.require(path(d.high.b, ic.fb, 4.5), why);
        c.require(path(d.low.b, ic.gnd, 10.0), "ground between divider and converter is in the output voltage");
        c.require(path(cin3.a, cin2.a, 5.0), "bulk ceramics behind the small one");
        c.require(path(cin2.a, ic.vin, 7.0), "bulk ceramics behind the small one");
        c.require(near(cout2.a, cout.a, 3.0), "the second output capacitor beside the first");
        c.require(width(sw, 0.4), "it carries the peaks of the coil's current");
        let hot = [cin.a, cin.b, ic.vin, ic.sw, diode.cathode, diode.anode];
        c.require(clear(hot, (vin, sw, cb, gnd), 0.0), "the loop that switches is no place for other nets");
        let all = [
            cin.a,
            cin.b,
            ic.cb,
            ic.gnd,
            ic.fb,
            ic.shutdown,
            ic.vin,
            ic.sw,
            diode.cathode,
            diode.anode,
            coil.a,
            coil.b,
        ];
        c.require(
            clear(all, gnd, 0.0).on(&["back"]),
            "whole ground under the converter: what switches there comes back the shortest way",
        );

        // the ripple is greatest with the highest input, the slowest switching and the smallest coil
        let swing = (from.hi - out) * (out / from.hi) / (Lmr16006x::SWITCHES * Coil22u::INDUCTANCE.lo);
        let peak = drawn + amps(0.0).to(swing / 2.0).source(sheet!(LMR16006, "page 12, equations 1 to 4"));
        c.claim("peak current of the coil", peak, amps(0.0).to(Coil22u::SATURATES.hi).source(sheet!(SWPA, "page 12")))
            .why("beyond it the coil is hardly one any more; the converter itself stops only at 1.2 to 1.7 A");

        SupplyPorts { vin, vout, gnd, gives, input: cin3.a, output: coil.b, quiet: vec![d.out] }
    }
}

/// A linear regulator that needs little more than it gives: behind a cell, or behind another supply.
///
/// `wanted.volts` has to be what the regulator gives: 3.3 V.
pub struct LowDrop {
    pub wanted: Wanted,
    pub ic: Ldo,
    /// At its output, beside the 1 uF it wants. What it needs depends on what hangs on it.
    pub bulk: Option<Capacitor>,
}
impl Supply for LowDrop {}

impl Block for LowDrop {
    type Ports = SupplyPorts;

    fn build(&self, c: &mut Circuit) -> SupplyPorts {
        let (Wanted { volts: out, amps: drawn, from }, ic) = (self.wanted, self.ic);
        let vin = c.load("vin", ic.takes, drawn + ic.draws);
        let vout = c.source("vout", ic.gives, ic.carries);
        let gnd = c.node("gnd");
        let part = c.part("ic", ic);
        let (cin, cout) =
            (c.part("cin", Capacitor::ceramic(1e-6, 50.0)), c.part("cout", Capacitor::ceramic(1e-6, 50.0)));
        c.join((vin, part.input, part.enable, cin.a));
        c.join((vout, part.out, cout.a));
        c.join((gnd, part.gnd, cin.b, cout.b));
        c.open([part.nc]);
        if let Some(bulk) = &self.bulk {
            let bulk = c.part("bulk", bulk.clone());
            c.join((vout, bulk.a));
            c.join((gnd, bulk.b));
        }
        c.claim("is to give", volts(out), ic.gives);
        c.claim("has at its input", from, (ic.gives.most() + ic.least.most() * drawn.most()).with(ic.takes.most()))
            .why("with less it gives less than it should: its input less what it loses");
        c.claim("turns into heat", (from - ic.gives) * drawn, ic.heat.up_to());
        c.require(path(cin.a, part.input, 3.0), "the regulator's datasheet: 1 uF right at its input");
        c.require(path(cout.a, part.out, 3.0), "the regulator's datasheet: 1 uF right at its output");
        SupplyPorts { vin, vout, gnd, gives: ic.gives, input: part.input, output: part.out, quiet: vec![] }
    }
}

/// A linear regulator for 3.3 V: far fewer parts, and what it takes away becomes heat.
pub struct Linear(pub Wanted);
impl Supply for Linear {}

impl Block for Linear {
    type Ports = SupplyPorts;

    fn build(&self, c: &mut Circuit) -> SupplyPorts {
        let Wanted { amps: drawn, from, .. } = self.0;
        let gives = volts(3.3).tol(0.02);
        let vin = c.load("vin", volts(4.5).to(40.0), drawn);
        let vout = c.source("vout", gives, amps(0.5));
        let gnd = c.node("gnd");
        let ic = c.part("ic", AnyLinear33);
        let cout = c.part("cout", Capacitor::ceramic(10e-6, 25.0));
        c.join((vin, ic.input));
        c.join((vout, ic.out, cout.a));
        c.join((gnd, ic.gnd, cout.b));
        c.claim("turns into heat", (from - gives) * drawn, watts(0.0).to(1.2).unchecked("SOT-223 on 2 cm2, a guess"))
            .why("SOT-223 on 2 cm2 of copper, 85 degrees around it");
        SupplyPorts { vin, vout, gnd, gives, input: ic.input, output: ic.out, quiet: vec![] }
    }
}

/// All of the way from a car's battery to a controller's supply: [`CarInput`] and what makes the voltage.
pub struct CarSupply {
    pub input: CarInput,
    pub volts: f64,
    pub amps: Amps,
    pub makes: fn(Wanted) -> Box<dyn Supply>,
}

impl CarSupply {
    /// 3.3 V out of 9 to 16 V.
    pub fn new(amps: Amps) -> Self {
        CarSupply {
            input: CarInput::new(volts(9.0).to(16.0)),
            volts: 3.3,
            amps,
            makes: |wanted| Box::new(Buck(wanted)),
        }
    }
}

pub struct CarSupplyPorts {
    pub lead: Node,
    pub vout: Node,
    pub gnd: Node,
    pub gives: Volts,
    pub input: CarInputPorts,
    pub supply: SupplyPorts,
}

impl Block for CarSupply {
    type Ports = CarSupplyPorts;

    fn build(&self, c: &mut Circuit) -> CarSupplyPorts {
        let input = c.block("input", &self.input);
        let wanted = Wanted { volts: self.volts, amps: self.amps, from: input.gives };
        let supply = c.block("supply", &*(self.makes)(wanted));
        input.feeds(c, &supply);
        CarSupplyPorts { lead: input.lead, vout: supply.vout, gnd: input.gnd, gives: supply.gives, input, supply }
    }
}

impl CarSupplyPorts {
    /// Ready to be sent anywhere. It has to carry `amps`, and give what it says by its own numbers.
    pub fn guest<'a>(&'a self, c: &'a Circuit, amps: f64) -> Guest<'a> {
        let (vout, gives) = (self.vout, self.gives.mid());
        let from = self.input.reverse.anode;
        Guest::new(c, self.lead, seconds(20e-3), seconds(2e-3))
            .busy(move |sim, _| sim.load(vout, ohms(gives / amps)))
            .always("it gives", self.gives, move |t, a, b| t.of(vout).between(a, b).range())
            .always("it takes from the battery", gruenspan::amps(0.0).to(0.5), move |t, a, b| {
                let mean = t.current(from).between(a, b).mean();
                (mean, mean)
            })
    }
}
