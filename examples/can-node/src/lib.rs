//! A node on the CAN bus of a car with 12 V: it listens and talks, and tells by radio. It knows the ignition and the battery's
//! voltage.
//!
//! It is here to find out how much of a second board comes from blocks that were made for the first one.
use gruenspan::design::{Area, Design, Edge, Fill, Limits, Text, Usual, rectangle};
use gruenspan::prelude::*;
use gruenspan::{Names, pins};
use gruenspan_parts::*;

pins! {
    /// What goes to the car.
    pub struct PlugPins {
        battery: Passive "Pin_1" [1], gnd: Passive "Pin_2" [2], ignition: Passive "Pin_3" [3], high: Passive "Pin_4" [4],
        low: Passive "Pin_5" [5], shield: Passive "Pin_6" [6],
    }
}

/// JST XH with 6 pins.
pub struct Plug;

impl Part for Plug {
    type Pins = PlugPins;
    fn prefix(&self) -> &str {
        "J"
    }
    fn footprint(&self) -> &str {
        "Connector_JST:JST_XH_B6B-XH-A_1x06_P2.50mm_Vertical"
    }
    fn value(&self) -> String {
        "CAR".into()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        vec![("LCSC", "C144397"), ("MPN", "B6B-XH-A(LF)(SN)")]
    }
    fn spice(&self) -> Option<&dyn Spice<PlugPins>> {
        Some(self)
    }
}

/// What is on the other end is for the test bench to say.
impl Spice<PlugPins> for Plug {
    fn spice(&self, _: &PlugPins, _: &mut Deck) {}
}

/// The field is what the trials change.
pub struct CanNode {
    pub battery: Volts,
}

impl Default for CanNode {
    fn default() -> Self {
        CanNode { battery: volts(9.0).to(16.0) }
    }
}

/// What the test bench and the board take hold of.
pub struct Ports {
    pub plug: Placed<Plug>,
    pub mcu: ControllerPorts,
    pub bus: CanBusPorts,
    pub ignition: LineSensePorts,
    pub logic: Node,
    pub pads: [Placed<TestPad>; 6],
}

impl Block for CanNode {
    type Ports = Ports;

    fn build(&self, c: &mut Circuit) -> Ports {
        let input = c.block("input", &CarInput { battery: self.battery });
        let drawn = Esp32C3::DRAWS + Sn65hvd233::DRAWS;
        let converter = c.block("converter", &Buck(Wanted { volts: 3.3, amps: drawn, from: input.gives }));
        let mcu = c.block("mcu", &Controller { supply: converter.gives });
        let bus = c.block("bus", &CanBus { faults: volts(0.0).with(self.battery) });
        let ignition =
            c.block("ignition", &LineSense { live: self.battery, dead: volts(0.0).to(1.4), logic: converter.gives });
        let level = c.block("level", &SupplySense { rail: input.gives, adc: Esp32C3::ADC });
        let plug = c.part("plug", Plug);
        let pads = [("en", "EN"), ("boot", "BOOT"), ("dm", "D-"), ("dp", "D+"), ("t3v3", "3V3"), ("tgnd", "GND")]
            .map(|(name, text)| c.part(name, TestPad(text)));
        let [en, boot, dm, dp, t3v3, tgnd] = &pads;

        // ---- supplies
        c.join((input.gnd, converter.gnd, mcu.gnd, bus.gnd, ignition.gnd, level.gnd, plug.gnd, plug.shield, tgnd.pad));
        c.ground(plug.gnd);
        c.join((input.lead, plug.battery));
        c.join((input.rail, converter.vin, level.rail));
        c.join((converter.vout, mcu.supply, bus.supply, ignition.logic, t3v3.pad));

        // ---- the car's lines
        c.join((bus.high, plug.high));
        c.join((bus.low, plug.low));
        c.join((ignition.line, plug.ignition));

        // ---- the module's pins
        // (IO21 will not do for tx: it tells of the start before any program runs. IO4 and IO5 sit behind the supply's capacitors)
        c.join((mcu.ic.io10, bus.tx));
        c.join((mcu.ic.io20, bus.rx));
        c.join((mcu.ic.io1, ignition.out)); // one of those that wake it
        c.join((mcu.ic.io3, level.out));
        c.join((mcu.ic.io18, dm.pad));
        c.join((mcu.ic.io19, dp.pad));
        c.join((mcu.en, en.pad));
        c.join((mcu.boot, boot.pad));
        c.open([mcu.ic.io0, mcu.ic.io4, mcu.ic.io5, mcu.ic.io6, mcu.ic.io21]);

        // ---- how the nets are laid
        c.lines(input.lead).name("VBAT_IN").track(0.6);
        c.lines(input.rail).name("+12V").track(0.4);
        c.lines(converter.vout).name("+3V3").track(0.4);
        c.lines(plug.gnd).name("GND").track(0.5);
        c.lines(bus.high).name("CAN_H").track(0.25);
        c.lines(bus.low).name("CAN_L").track(0.25);
        c.lines(plug.ignition).name("IGNITION").track(0.25);

        // ---- what must be true of the board as a whole
        let surge = "the surge goes through the diode to the TVS before it reaches the rest";
        c.require(path(input.reverse.anode, plug.battery, 15.0), surge);
        // (belongs into `CarInput`, which only limits the length. It is left as it was, to count what a second board can use)
        let first = "the surge meets the TVS before the converter and its capacitors";
        c.require(past(input.surge.cathode, input.reverse.cathode, converter.input, 2.0), first);
        c.require(past(input.surge.cathode, input.reverse.cathode, input.bulk.a, 2.0), first);
        let back = "the TVS sends its surge back into the plug, not through the ground of the rest";
        c.require(path(input.surge.anode, plug.gnd, 25.0), back);
        let fed = "the converter is fed from the bulk capacitor";
        c.require(path(converter.input, input.bulk.a, 25.0).vias(1), fed);
        let bursts = "345 mA in transmit bursts: no long way round";
        c.require(path(converter.output, mcu.ic.v33, 45.0).vias(2), bursts);
        c.require(near(dm.pad, mcu.ic.io18, 6.0), "USB without a long stub");
        c.require(near(dp.pad, mcu.ic.io19, 6.0), "USB without a long stub");
        c.require(near(level.filter.a, mcu.ic.io3, 8.0), "an ADC input behind 1 M: its filter at the pin");
        c.require(width((input.lead, input.rail), 0.4), "the fuse in the lead has to blow first");
        let guard = "TI SN65HVD233 datasheet (SLLS557H), 13.1: the guard as close to the plug as possible";
        c.require(path(plug.high, bus.guard.one, 15.0), guard);
        c.require(path(plug.low, bus.guard.two, 15.0), guard);
        let first = "TI SN65HVD233 datasheet (SLLS557H), 13.1: a surge is not to turn off its way to reach the guard";
        c.require(past(bus.guard.one, plug.high, bus.ic.canh, 0.3), first);
        c.require(past(bus.guard.two, plug.low, bus.ic.canl, 0.3), first);
        c.require(
            length((bus.high, bus.low), 45.0),
            "a stub on the bus, of the 30 cm it may have at most (SLLS557H, page 24)",
        );
        c.require(gap((bus.high, bus.low), converter.quiet, 0.5), "surges from the harness");

        Ports { plug, mcu, bus, ignition, logic: converter.vout, pads }
    }
}

/// The circuit alone, for numbers and simulation.
pub fn circuit(node: &CanNode) -> (Circuit, Ports) {
    let mut c = Circuit::new();
    let ports = node.build(&mut c);
    (c, ports)
}

/// The board: 58 x 40 mm, with four holes for M3.
pub fn board(names: &mut Names) -> Result<(Circuit, Design), Vec<String>> {
    let (mut c, p) = circuit(&CanNode::default());

    // the module's antenna hangs over the right edge
    c.place(&p.mcu.ic).at(51.14, 20.0, 270.0);
    c.place(&p.plug).at(5.0, 26.25, 90.0).by_hand();
    // screws are metal: 15 mm from the antenna at least
    for (n, (x, y)) in [(3.5, 3.5), (36.5, 3.5), (3.5, 36.5), (36.5, 36.5)].into_iter().enumerate() {
        let hole = c.part(&format!("hole{}", n + 1), MountingHole(""));
        c.place(&hole).at(x, y, 0.0).unfitted();
    }
    for (n, (x, y)) in [(8.5, 1.8), (56.2, 38.2), (8.5, 38.2)].into_iter().enumerate() {
        let mark = c.part(&format!("mark{}", n + 1), Fiducial(""));
        c.place(&mark).at(x, y, 0.0).unfitted();
    }
    c.place(&p.bus.ends).on(Side::Front).unfitted();
    for pad in &p.pads {
        c.place(pad).on(Side::Back).unfitted();
    }
    // straight behind the plug, both lines past it to the transceiver
    c.place(&p.bus.guard).at(11.3, 17.5, 180.0);
    c.assemble_on(Side::Front, "only one side is soldered by machine");

    let mut d = c.design("can-node", names)?;
    d.edge = Edge { size: Some([58.0, 40.0]), radius: 2.0, ..Edge::default() };
    // JLCPCB, two layers, 1 oz, as for probe-wink
    d.limits = Limits {
        clearance: 0.15,
        track: 0.15,
        via: 0.5,
        ring: 0.13,
        drill: 0.2,
        edge: 0.3,
        hole: 0.25,
        hole_to_hole: 0.5,
    };
    d.usual = Usual { track: 0.25, ..Usual::default() };
    let ground =
        Fill { net: "GND".into(), stitch: Some(3.0), clearance: 0.2, least: 0.25, spoke: 0.4, ..Fill::default() };
    d.fills.push(ground);
    d.areas.push(Area {
        area: rectangle(44.0, 12.0, 58.0, 28.0),
        bans: vec!["track".into()],
        name: "under the module: ground only".into(),
        ..Area::default()
    });

    // ---- print
    let mut beside = |text: &str, by: String, side: Side| {
        d.texts.push(Text { text: text.into(), by, side, ..Text::default() });
    };
    let plug = &p.plug;
    for (text, pin) in [
        ("12V", plug.battery),
        ("GND", plug.gnd),
        ("IGN", plug.ignition),
        ("H", plug.high),
        ("L", plug.low),
        ("SH", plug.shield),
    ] {
        // on the back, where it is soldered: the plug hides the front
        beside(text, pin.pads(&c, names).remove(0), Side::Back);
    }
    for pad in &p.pads {
        beside(pad.part().0, pad.reference(&c, names).into(), Side::Back);
    }
    beside("120R", p.bus.ends.reference(&c, names).into(), Side::Front);
    // probe-wink's preview at JLCPCB showed these for the same footprints
    for footprint in ["Package_TO_SOT_SMD:SOT-23", "Package_TO_SOT_SMD:TSOT-23-6"] {
        d.assembly.turns.insert(footprint.into(), 180.0);
    }
    Ok((c, d))
}
