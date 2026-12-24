//! A node on the CAN bus of a car with 12 V: it listens and talks, and tells by radio. It knows the ignition and the battery's
//! voltage.
//!
//! It is here to find out how much of a second board comes from blocks that were made for the first one.
use gruenspan::design::{Area, Design, Edge, Text, rectangle};
use gruenspan::prelude::*;
use gruenspan::{Names, pins};
use gruenspan_parts::*;

pub mod inside;
pub mod scenes;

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

/// The fields are what the trials change.
pub struct CanNode {
    pub battery: Volts,
    /// The bus's two lines are the wrong way round at the plug.
    pub crossed: bool,
    /// Two pins only listen, so that it knows more of itself: at the ignition and at the LED.
    pub ears: bool,
}

impl Default for CanNode {
    fn default() -> Self {
        CanNode { battery: volts(9.0).to(16.0), crossed: false, ears: true }
    }
}

/// What the test bench and the board take hold of.
pub struct Ports {
    pub plug: Placed<Plug>,
    pub mcu: ControllerPorts,
    pub bus: CanBusPorts,
    pub ignition: LineSensePorts,
    pub level: SupplySensePorts,
    /// The ignition as an ear hears it.
    pub ear: Option<SupplySensePorts>,
    pub logic: Node,
    pub pads: [Placed<TestPad>; 6],
}

impl Block for CanNode {
    type Ports = Ports;

    fn build(&self, c: &mut Circuit) -> Ports {
        let input = c.block("input", &CarInput::new(self.battery));
        let drawn = Esp32C3::DRAWS + Sn65hvd233::DRAWS;
        let converter = c.block("converter", &Buck(Wanted { volts: 3.3, amps: drawn, from: input.gives }));
        let mcu = c.block("mcu", &Controller { supply: converter.gives, light: true });
        let bus = c.block("bus", &CanBus { faults: volts(0.0).with(self.battery) });
        let ignition = c.block(
            "ignition",
            &LineSense {
                live: self.battery,
                dead: volts(0.0).to(1.4),
                logic: converter.gives,
                divider: Divider { high: 330e3, low: 220e3 },
            },
        );
        let level = c.block(
            "level",
            &SupplySense { rail: input.gives, adc: Esp32C3::ADC_FINE, divider: Divider { high: 1e6, low: 68e3 } },
        );
        let plug = c.part("plug", Plug);
        let pads = [("en", "EN"), ("boot", "BOOT"), ("dm", "D-"), ("dp", "D+"), ("t3v3", "3V3"), ("tgnd", "GND")]
            .map(|(name, text)| c.part(name, TestPad(text)));
        let [en, boot, dm, dp, t3v3, tgnd] = &pads;

        // ---- supplies
        input.comes_in(c, plug.battery, plug.gnd);
        input.feeds(c, &converter);
        input.is_seen_by(c, &level);
        converter.feeds(c, &mcu);
        c.join((plug.gnd, bus.gnd, ignition.gnd, plug.shield, tgnd.pad));
        c.ground(plug.gnd);
        c.join((converter.vout, bus.supply, ignition.logic, t3v3.pad));

        // ---- the car's lines
        let (high, low) = if self.crossed { (plug.low, plug.high) } else { (plug.high, plug.low) };
        c.join((bus.high, high));
        c.join((bus.low, low));
        c.join((ignition.line, plug.ignition));

        // ---- the module's pins
        // (IO21 will not do for tx: it tells of the start before any program runs. IO4 and IO5 sit behind the supply's capacitors)
        c.join((mcu.ic.io10, bus.tx));
        c.join((mcu.ic.io20, bus.rx));
        c.join((mcu.ic.io1, ignition.out)); // one of those that wake it
        mcu.measures(c, mcu.ic.io3, &level);
        mcu.talks_usb(c, dm.pad, dp.pad);
        c.join((mcu.en, en.pad));
        c.join((mcu.boot, boot.pad));
        c.open([mcu.ic.io5, mcu.ic.io6, mcu.ic.io21]);
        let ear = self.ears.then(|| {
            let (rail, divider) = (volts(0.0).with(self.battery), Divider { high: 1e6, low: 100e3 });
            let ear = c.block("ear", &SupplySense { rail, adc: Esp32C3::ADC, divider });
            c.join((plug.ignition, ear.rail));
            c.join((plug.gnd, ear.gnd));
            mcu.measures(c, mcu.ic.io0, &ear);
            c.join((mcu.led, mcu.ic.io4));
            ear
        });
        if ear.is_none() {
            c.open([mcu.ic.io0, mcu.ic.io4]);
        }

        // what the firmware makes of its reading takes the resistors and the diode as they are in the middle
        let (times, diode) = (level.times, M7::DROP);
        let off = Esp32C3::ADC_FINE_OFF * times + input.gives * (times / times.mid() - ratio(1.0)) + diode
            - volts(diode.mid());
        c.claim("the battery's voltage is told wrong by", off, volts(-1.2).to(1.2))
            .why("enough to tell an empty battery from a full one, and that from one that is charged; most of it is the diode");

        // ---- how the nets are laid
        c.lines(input.lead).name("VBAT_IN").track(0.6);
        c.lines(input.rail).name("+12V").track(0.4);
        c.lines(converter.vout).name("+3V3").track(0.4);
        c.lines(plug.gnd).name("GND").track(0.5);
        c.lines(bus.high).name("CAN_H").track(0.25);
        c.lines(bus.low).name("CAN_L").track(0.25);
        c.lines(plug.ignition).name("IGNITION").track(0.25);

        // ---- what must be true of the board as a whole
        let guard = "TI SN65HVD233 datasheet (SLLS557H), 13.1: the guard as close to the plug as possible";
        c.require(path(plug.high, bus.guard.one, 15.0), guard);
        c.require(path(plug.low, bus.guard.two, 15.0), guard);
        c.require(
            length((bus.high, bus.low), 45.0),
            "a stub on the bus, of the 30 cm it may have at most (SLLS557H, page 24)",
        );
        c.require(gap((bus.high, bus.low), converter.quiet, 0.5), "surges from the harness");

        Ports { plug, mcu, bus, ignition, level, ear, logic: converter.vout, pads }
    }
}

/// The circuit alone, for numbers and simulation.
pub fn circuit(node: &CanNode) -> (Circuit, Ports) {
    let mut c = Circuit::new();
    let ports = node.build(&mut c);
    (c, ports)
}

/// What the firmware has to know of the board: which pin is what, and how to get from a reading to the battery's voltage.
pub fn for_firmware(c: &Circuit, p: &Ports) -> Result<String, String> {
    let mut out = String::from(
        "//! Which pin is what, and what the board does to the battery's voltage. Written by `cargo run -p can-node`.\n\n\
         /// `pin!(peripherals.led)` is the pin of the chip on which the board has its LED.\n#[macro_export]\nmacro_rules! pin {\n",
    );
    let signals = [
        ("ignition", p.ignition.out),
        ("battery", p.level.out),
        ("can_tx", p.bus.tx),
        ("can_rx", p.bus.rx),
        ("led", p.mcu.led),
    ];
    for (name, node) in signals {
        let pin = Esp32C3::gpio(c, &p.mcu.ic, node).map_err(|e| format!("{name}: {e}"))?;
        out += &format!("    ($p:ident.{name}) => {{\n        $p.GPIO{pin}\n    }};\n");
    }
    out += "}\n\n";
    let (times, lost) = ((p.level.times.mid() * 1000.0).round(), (M7::DROP.mid() * 1000.0).round());
    out += &format!(
        "/// The voltage behind the input's diode, in thousandths of the reading.\npub const TIMES: u32 = {times};\n"
    );
    out += &format!("/// About what the diode takes, in mV.\npub const DIODE: u32 = {lost};\n");
    Ok(out)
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
    jlcpcb::two_layers(&mut d, "GND");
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
    Ok((c, d))
}
