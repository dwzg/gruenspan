//! Circuits one needs again and again.
use crate::parts::*;
use gruenspan::prelude::*;

/// A share of a voltage.
#[derive(Clone, Copy, Debug)]
pub struct Divider {
    pub high: f64,
    pub low: f64,
}

pub struct DividerPorts {
    pub top: Node,
    pub out: Node,
    pub gnd: Node,
    pub high: Placed<Resistor>,
    pub low: Placed<Resistor>,
}

impl Divider {
    /// The one whose upper resistor from the E24 row comes nearest: `times` is top over out.
    pub fn giving(times: f64, low: f64) -> Self {
        let wanted = low * (times - 1.0);
        let all = Self::e24();
        let high = all.min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs())).unwrap_or(wanted);
        Divider { high: high.round(), low }
    }

    /// The smallest from the E24 row that brings all of `from` under the most of `to`, by the tolerances.
    pub fn below(from: Volts, to: Volts, low: f64) -> Self {
        let fits = |d: &Divider| (from.most() / d.times()).hi <= to.hi;
        let all = Self::e24().map(|high| Divider { high: high.round(), low });
        all.into_iter().find(fits).unwrap_or(Divider { high: 1e7, low })
    }

    fn e24() -> impl Iterator<Item = f64> {
        const E24: [f64; 24] = [
            1.0, 1.1, 1.2, 1.3, 1.5, 1.6, 1.8, 2.0, 2.2, 2.4, 2.7, 3.0, 3.3, 3.6, 3.9, 4.3, 4.7, 5.1, 5.6, 6.2, 6.8,
            7.5, 8.2, 9.1,
        ];
        (0..7).flat_map(|e| E24.map(|m| m * 10f64.powi(e)))
    }

    /// What the voltage at `out` is to be multiplied by for that at `top`.
    pub fn times(&self) -> Ratio {
        Resistor::new(self.high).ohms / Resistor::new(self.low).ohms + 1.0
    }
}

impl Block for Divider {
    type Ports = DividerPorts;

    fn build(&self, c: &mut Circuit) -> DividerPorts {
        let (top, out, gnd) = (c.node("top"), c.node("out"), c.node("gnd"));
        let high = c.part("high", Resistor::new(self.high));
        let low = c.part("low", Resistor::new(self.low));
        c.join((top, high.a));
        c.join((out, high.b, low.a));
        c.join((gnd, low.b));
        DividerPorts { top, out, gnd, high, low }
    }
}

/// Reverse diode, surge stopper and bulk capacitor behind the lead from a battery.
///
/// ```
/// use gruenspan::prelude::*;
/// use gruenspan_parts::*;
/// let car = CarInput::new(volts(9.0).to(16.0));
/// let with_more = CarInput { bulk: Capacitor::electrolytic(47e-6, 63.0), ..car };
/// ```
pub struct CarInput {
    pub battery: Volts,
    /// It has to pass the battery, and what it leaves of a surge is what the rest has to stand.
    pub stopper: Tvs,
    pub bulk: Capacitor,
    /// What there are two of, so that one may be broken.
    pub twice: Twice,
}

/// Of which guards at an input there are two.
#[derive(Clone, Copy, Default)]
pub struct Twice {
    /// One behind the other, as a broken diode mostly conducts.
    pub reverse: bool,
    /// Side by side.
    pub surge: bool,
    /// Side by side.
    pub bulk: bool,
}

impl CarInput {
    /// For a car with 12 V. The stopper passes 24 V for good: somebody will start it from a truck.
    pub fn new(battery: Volts) -> Self {
        CarInput { battery, stopper: Tvs::SMCJ30A, bulk: Capacitor::electrolytic(22e-6, 63.0), twice: Twice::default() }
    }

    /// For a truck with 24 V. When its battery comes off there are 58 V for a third of a second, and no stopper outlives stopping
    /// that: this one lets it pass, so all behind it has to stand it, as [`Buck`] does. What is short, the bulk capacitor swallows.
    /// Found by trying 25 inputs in `gruenspan_worlds::truck_24v`: see `examples/truck.rs`. With 4.7 uF a surge gets through, and with
    /// 220 uF that lose nothing what flows into them is too much for the diode. One of 47 uF, the largest there is for 100 V, loses so much
    /// that a surge gets through, so there are two.
    pub fn for_24v(battery: Volts) -> Self {
        CarInput {
            battery,
            stopper: Tvs::SMCJ58A,
            bulk: Capacitor::electrolytic(47e-6, 100.0).size_10x11(),
            twice: Twice { bulk: true, ..Twice::default() },
        }
    }
}

pub struct CarInputPorts {
    pub lead: Node,
    pub rail: Node,
    pub gnd: Node,
    /// What the rail has: a diode less than the battery.
    pub gives: Volts,
    pub reverse: Placed<M7>,
    pub surge: Placed<Tvs>,
    pub surge2: Option<Placed<Tvs>>,
    pub bulk: Placed<Capacitor>,
}

impl Block for CarInput {
    type Ports = CarInputPorts;

    fn build(&self, c: &mut Circuit) -> CarInputPorts {
        let gives = if self.twice.reverse { self.battery - M7::DROP - M7::DROP } else { self.battery - M7::DROP };
        let (lead, gnd) = (c.node("lead"), c.node("gnd"));
        let rail = c.source("rail", gives, M7::CARRIES);
        let (reverse, surge) = (c.part("reverse", M7), c.part("surge", self.stopper));
        let bulk = c.part("bulk", self.bulk.clone());
        c.join((lead, reverse.anode));
        c.join((rail, surge.cathode, bulk.a));
        if self.twice.reverse {
            let second = c.part("reverse2", M7);
            c.join((reverse.cathode, second.anode));
            c.join((rail, second.cathode));
        } else {
            c.join((rail, reverse.cathode));
        }
        let surge2 = self.twice.surge.then(|| {
            let second = c.part("surge2", self.stopper);
            c.join((rail, second.cathode));
            c.join((gnd, second.anode));
            c.require(
                path(second.cathode, reverse.cathode, 25.0),
                "it has to do the same as the first one if that is gone",
            );
            second
        });
        if self.twice.bulk {
            let second = c.part("bulk2", self.bulk.clone());
            c.join((rail, second.a));
            c.join((gnd, second.b));
            c.require(
                path(second.a, reverse.cathode, 40.0),
                "on the way from the lead to the converter, like the first",
            );
        }
        c.join((gnd, surge.anode, bulk.b));
        c.volts(lead, self.battery);
        c.claim("the surge stopper lets pass", self.battery, self.stopper.passes);
        c.claim("the bulk capacitor sees in a surge", self.stopper.clamps(), bulk.part().stands);
        let why = "the surge goes through the diode to the TVS before it reaches the rest";
        c.require(path(surge.cathode, reverse.cathode, 12.0), why);
        let first = "the surge meets the TVS before anything else on the rail";
        c.require(past(surge.cathode, reverse.cathode, bulk.a, 2.0), first);
        c.require(behind(surge.cathode, reverse.cathode, 2.0), first);
        c.require(width((lead, rail), 0.4), "the fuse in the lead has to blow first");
        c.require(path(bulk.a, reverse.cathode, 22.0), "the bulk capacitor on the way from the lead to the converter");
        CarInputPorts { lead, rail, gnd, gives, reverse, surge, surge2, bulk }
    }
}

/// An NPN that switches a relay's coil, off while nobody drives it.
pub struct CoilDriver {
    pub supply: Volts,
    /// The supply of whatever drives it.
    pub logic: Volts,
    /// What keeps the relay from being switched where its supply is too low for it, if not this circuit.
    pub guarded_by: Option<&'static str>,
    /// Without it the coil's current has nowhere to go, and the transistor pays.
    pub flyback: bool,
}

pub struct CoilDriverPorts {
    pub control: Node,
    pub rail: Node,
    pub gnd: Node,
    pub collector: Node,
    pub relay: Placed<RelayIm06>,
}

impl Block for CoilDriver {
    type Ports = CoilDriverPorts;

    fn build(&self, c: &mut Circuit) -> CoilDriverPorts {
        let coil = self.supply / RelayIm06::COIL;
        let (control, gnd, base) = (c.node("control"), c.node("gnd"), c.node("base"));
        let rail = c.load("rail", RelayIm06::MOST.with(volts(0.0)), coil);
        let relay = c.part("relay", RelayIm06);
        let switch = c.part("switch", Mmbta06);
        let series = c.part("series", Resistor::new(2.2e3));
        let hold_off = c.part("hold_off", Resistor::new(100e3));
        c.join((rail, relay.coil_plus));
        c.join((relay.coil_minus, switch.collector));
        c.join((control, series.a));
        c.join((base, series.b, hold_off.a, switch.base));
        c.join((gnd, switch.emitter, hold_off.b));
        c.lines(switch.collector).track(0.4);
        c.volts(control, volts(0.0).with(self.logic));
        c.volts(base, volts(0.0).with(Mmbta06::BASE));

        // (0.8: a pin that drives gives at least so much of its supply; ESP32-C3-WROOM-02, v1.7, page 21, table 6-3)
        let on = Mmbta06::BASE;
        let drive = (self.logic * 0.8 - on) / series.part().ohms - on / hold_off.part().ohms;
        c.claim("coil current over base current", coil.most() / drive.least(), ratio(0.0).to(50.0))
            .why("its gain is at least 100 at 25 degrees (onsemi MMBTA05LT1/D, page 2); half of that for cold and for saturation");
        let left = self.supply - Mmbta06::LEAVES;
        let enough = c.claim("the coil gets", left, RelayIm06::PULLS_IN.most().with(RelayIm06::MOST));
        if let Some(guard) = self.guarded_by {
            enough.leans_on(guard);
        }
        c.require(near(hold_off.a, switch.base, 5.0), "holds the relay off in reset: no long base line");
        if self.flyback {
            let catch = c.part("catch", Diode4148);
            c.join((rail, catch.cathode));
            c.join((relay.coil_minus, catch.anode));
            c.volts(relay.coil_minus, volts(0.0).with(self.supply + Diode4148::DROP));
            c.require(path(catch.cathode, relay.coil_plus, 9.0), "a small loop of coil and flyback diode");
            c.require(path(catch.anode, relay.coil_minus, 9.0), "a small loop of coil and flyback diode");
        }
        CoilDriverPorts { control, rail, gnd, collector: switch.collector.into(), relay }
    }
}

/// Tells a 3.3 V pin whether a line of a car is live. Low: live.
pub struct LineSense {
    /// A live line.
    pub live: Volts,
    /// What a line may have that is not live.
    pub dead: Volts,
    pub logic: Volts,
    /// From the line to a gate that switches at 1.0 to 2.5 V.
    pub divider: Divider,
}

impl LineSense {
    /// With a divider that switches halfway between dead and live, as ratios go. Whether that is good enough, the claim tells.
    pub fn new(live: Volts, dead: Volts, logic: Volts) -> Self {
        let threshold = Nmos2n7002::THRESHOLD;
        let halfway = (live.lo * dead.hi.max(0.1)).sqrt() / (threshold.lo * threshold.hi).sqrt();
        LineSense { live, dead, logic, divider: Divider::giving(halfway, 220e3) }
    }
}

pub struct LineSensePorts {
    pub line: Node,
    pub gate: Node,
    pub out: Node,
    pub logic: Node,
    pub gnd: Node,
}

impl Block for LineSense {
    type Ports = LineSensePorts;

    fn build(&self, c: &mut Circuit) -> LineSensePorts {
        let (line, gate, out) = (c.node("line"), c.node("gate"), c.node("out"));
        let (logic, gnd) = (c.node("logic"), c.node("gnd"));
        let divider = self.divider;
        let d = c.block("divider", &divider);
        let filter = c.part("filter", Capacitor::small());
        let clamp = c.part("clamp", Zener12);
        let switch = c.part("switch", Nmos2n7002);
        let pull_up = c.part("pull_up", Resistor::new(330e3));
        c.join((line, d.top));
        c.join((gate, d.out, filter.a, clamp.cathode, switch.gate));
        c.join((out, switch.drain, pull_up.b));
        c.join((logic, pull_up.a));
        c.join((gnd, d.gnd, filter.b, clamp.anode, switch.source));
        c.volts(line, volts(0.0).with(self.dead).with(self.live));
        c.volts(gate, volts(0.0).with(Zener12::CLAMPS));
        c.volts(out, volts(0.0).with(self.logic));
        let between = volts(self.dead.hi).to(self.live.lo);
        c.claim("switches at", Nmos2n7002::THRESHOLD * divider.times(), between);
        for pin in [filter.a, clamp.cathode, d.high.b] {
            c.require(near(pin, switch.gate, 9.0), "a gate behind 330 k: all of it in one cell");
        }
        LineSensePorts { line, gate, out, logic, gnd }
    }
}

/// A share of a supply for an ADC.
pub struct SupplySense {
    pub rail: Volts,
    pub adc: Volts,
    pub divider: Divider,
    /// The rail may be the wrong way round, or a motor pulls it below ground: a diode keeps that from the ADC. What is behind a diode of its own does not need it.
    pub below: bool,
}

impl SupplySense {
    /// With the divider that uses the most of what the ADC takes.
    pub fn new(rail: Volts, adc: Volts) -> Self {
        SupplySense { rail, adc, divider: Divider::below(rail, adc, 68e3), below: false }
    }
}

pub struct SupplySensePorts {
    pub rail: Node,
    pub out: Node,
    pub gnd: Node,
    pub filter: Placed<Capacitor>,
    /// The rail over what it gives.
    pub times: Ratio,
}

impl Block for SupplySense {
    type Ports = SupplySensePorts;

    fn build(&self, c: &mut Circuit) -> SupplySensePorts {
        let (rail, out, gnd) = (c.node("rail"), c.node("out"), c.node("gnd"));
        let divider = self.divider;
        let d = c.block("divider", &divider);
        let filter = c.part("filter", Capacitor::small());
        c.join((rail, d.top));
        c.join((out, d.out, filter.a));
        c.join((gnd, d.gnd, filter.b));
        if self.below {
            // a controller stands 0.3 V below ground, and these few microamps drop less in a Schottky diode
            let d = c.part("below", SchottkyPmeg10010);
            c.join((out, d.cathode));
            c.join((gnd, d.anode));
            c.require(
                near(d.cathode, filter.a, 12.0),
                "what comes from the harness goes to ground before it gets to the pin",
            );
        }
        let gives = self.rail / divider.times();
        c.volts(out, gives);
        c.claim("gives", gives, self.adc);
        let why = "an ADC input behind 1 M: its divider at the filter";
        c.require(near(d.low.a, filter.a, 5.0), why);
        c.require(near(d.high.b, filter.a, 6.0), why);
        SupplySensePorts { rail, out, gnd, filter, times: divider.times() }
    }
}

const ESP: &str = "Espressif, ESP32-C3 hardware design guidelines, schematic checklist";

/// An ESP32-C3 module with what it needs to start.
pub struct Controller {
    pub supply: Volts,
    /// A light at IO7.
    pub light: bool,
}

pub struct ControllerPorts {
    pub ic: Placed<Esp32C3>,
    pub supply: Node,
    pub gnd: Node,
    pub en: Node,
    /// Low while it starts: it waits for a program.
    pub boot: Node,
    /// IO7. With a light: it shines while this is high.
    pub led: Node,
    /// The light's own pin, for its current.
    pub light: Option<Pin>,
}

impl Block for Controller {
    type Ports = ControllerPorts;

    fn build(&self, c: &mut Circuit) -> ControllerPorts {
        let supply = c.load("supply", Esp32C3::TAKES, Esp32C3::NEEDS);
        let (gnd, en, boot) = (c.node("gnd"), c.node("en"), c.node("boot"));
        let ic = c.part("ic", Esp32C3);
        let small = c.part("small", Capacitor::small());
        let bulk = c.part("bulk", Capacitor::ceramic(10e-6, 25.0));
        let (wait, pull_en) = (c.part("wait", Capacitor::ceramic(1e-6, 50.0)), c.part("pull_en", Resistor::new(10e3)));
        let [strap2, strap8, strap9] = ["strap2", "strap8", "strap9"].map(|n| c.part(n, Resistor::new(10e3)));
        c.join((supply, ic.v33, small.a, bulk.a, pull_en.a, [strap2.a, strap8.a, strap9.a]));
        c.join((en, ic.en, pull_en.b, wait.a));
        c.join((boot, ic.io9, strap9.b));
        c.join((ic.io2, strap2.b));
        c.join((ic.io8, strap8.b));
        c.join((gnd, ic.gnd, small.b, bulk.b, wait.b));
        let mut light = None;
        if self.light {
            let (led, led_r) = (c.part("led", RedLed), c.part("led_r", Resistor::new(1e3)));
            c.join((ic.io7, led_r.a));
            c.join((led_r.b, led.anode));
            c.join((gnd, led.cathode));
            c.volts(led.anode, volts(0.0).with(self.supply));
            light = Some(led.anode);
        }
        // what it drives itself, and what pulls at a pin here, has its supply at the most
        for pin in [en, boot, ic.io2.into(), ic.io7.into(), ic.io8.into()] {
            c.volts(pin, volts(0.0).with(self.supply));
        }
        c.require(path(small.a, ic.v33, 4.0), &format!("{ESP}: 100 nF at the supply pin"));
        c.require(path(bulk.a, ic.v33, 7.0), &format!("{ESP}: 10 uF at the supply pin"));
        c.require(path(wait.a, ic.en, 6.0), &format!("{ESP}: RC at EN, away from noise"));
        c.require(path(pull_en.b, ic.en, 10.0), &format!("{ESP}: RC at EN, away from noise"));
        ControllerPorts { led: ic.io7.into(), light, ic, supply, gnd, en, boot }
    }
}

const HVD: &str = "TI SN65HVD233 datasheet (SLLS557H)";

/// A CAN bus on 3.3 V, up to 1 Mbit/s, with its guard and a termination one can solder in.
pub struct CanBus {
    /// What a broken harness may put on the lines, for good.
    pub faults: Volts,
    /// There are two guards, so that one may be broken.
    pub twice: bool,
}

pub struct CanBusPorts {
    pub supply: Node,
    pub gnd: Node,
    /// From the controller, low: dominant.
    pub tx: Node,
    /// To the controller.
    pub rx: Node,
    pub high: Node,
    pub low: Node,
    pub ic: Placed<Sn65hvd233>,
    pub guard: Placed<Nup2105>,
    pub guard2: Option<Placed<Nup2105>>,
    /// Closed: this node ends the bus.
    pub ends: Placed<SolderJumper>,
}

impl Block for CanBus {
    type Ports = CanBusPorts;

    fn build(&self, c: &mut Circuit) -> CanBusPorts {
        let supply = c.load("supply", Sn65hvd233::TAKES, Sn65hvd233::DRAWS);
        let (gnd, high, low) = (c.node("gnd"), c.node("high"), c.node("low"));
        let (ic, guard) = (c.part("ic", Sn65hvd233), c.part("guard", Nup2105));
        let small = c.part("small", Capacitor::small());
        let slope = c.part("slope", Resistor::new(10e3));
        let (end, ends) = (c.part("end", Resistor::new(120.0)), c.part("ends", SolderJumper("120R")));
        let quiet = c.part("quiet", Resistor::new(10e3));
        c.join((supply, ic.vcc, small.a, quiet.a));
        c.join((ic.d, quiet.b)); // off the bus while the controller starts
        c.join((gnd, ic.gnd, ic.loopback, small.b, slope.b, guard.gnd));
        c.join((ic.slope, slope.a));
        c.join((high, ic.canh, guard.one, end.a));
        c.join((low, ic.canl, guard.two, ends.b));
        c.join((end.b, ends.a));
        let guard2 = self.twice.then(|| {
            let second = c.part("guard2", Nup2105);
            c.join((high, second.one));
            c.join((low, second.two));
            c.join((gnd, second.gnd));
            second
        });
        c.volts(high, self.faults);
        c.volts(low, self.faults);
        for pin in [ic.d, ic.r, ic.slope] {
            c.volts(pin, volts(0.0).to(Sn65hvd233::TAKES.hi));
        }

        c.claim("sees in a surge", Nup2105::CLAMPS, Sn65hvd233::STANDS)
            .leans_on("only for a moment, for which it stands 100 V through 100 ohm: its datasheet, page 5");
        let says = Sn65hvd233::SAYS;
        let heat = says.most() * (says.most() / end.part().ohms);
        c.claim("the termination turns into heat", heat, Resistor::HEAT.with(watts(0.0)))
            .why("while the bus works; a line shorted to the battery and the other to ground is far too much for it");

        c.require(path(small.a, ic.vcc, 3.0), &format!("{HVD}, 12: 100 nF as close to VCC as possible"));
        c.require(path(small.b, ic.gnd, 6.0), &format!("{HVD}, 12: 100 nF as close to VCC as possible"));
        let first = "TI SN65HVD233 datasheet (SLLS557H), 13.1: a surge is not to turn off its way to reach the guard";
        c.require(behind(guard.one, ic.canh, 0.3), first);
        c.require(behind(guard.two, ic.canl, 0.3), first);
        c.require(near(slope.a, ic.slope, 6.0), "10 k set the slope: noise on them is noise on the bus");
        CanBusPorts { supply, gnd, tx: ic.d.into(), rx: ic.r.into(), high, low, ic, guard, guard2, ends }
    }
}
