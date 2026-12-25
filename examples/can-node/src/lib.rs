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

/// How the node gets to know the ignition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ignition {
    /// By a transistor that switches at a voltage of its own.
    Switched,
    /// The same, and a divider listens beside it.
    SwitchedAndHeard,
    /// By a divider and the ADC, and the transistor is there to agree or not.
    MeasuredAndSwitched,
    /// By a divider and the ADC alone.
    Measured,
    /// By a divider and the ADC, and a second one of these is there to agree or not.
    MeasuredTwice,
}

/// What the ignition's line has to have to be on, where it is measured. Off it has 1.4 V at most, and an empty battery has 6.
pub const COUNTS_FROM: Volts = volts(3.5);

/// The pin that the program asks for the ignition, and what it has there if it is on and if it is off.
pub struct Asked {
    pub pin: Pin,
    pub on: Volts,
    pub off: Volts,
}

/// The fields are what the trials change.
pub struct CanNode {
    pub battery: Volts,
    /// The bus's two lines are the wrong way round at the plug.
    pub crossed: bool,
    pub ignition: Ignition,
    /// A pin listens at the LED, so that it knows more of itself.
    pub light_heard: bool,
    /// Of which guards there are two, at the supply and at the bus.
    pub twice: (Twice, bool),
    /// Diodes keep the pins at the ignition's dividers from what is below ground. Without them a battery the wrong way round is too much for the controller: see examples/models.
    pub below: bool,
}

impl CanNode {
    /// As it was before it had any pin that only listens.
    pub fn deaf() -> Self {
        CanNode { ignition: Ignition::Switched, light_heard: false, ..CanNode::default() }
    }
}

impl Default for CanNode {
    fn default() -> Self {
        CanNode {
            battery: volts(9.0).to(16.0),
            crossed: false,
            ignition: Ignition::MeasuredTwice,
            light_heard: true,
            // (two diodes, one behind the other, take 0.7 V more: see examples/twice.rs)
            twice: (Twice { surge: true, bulk: true, reverse: false }, true),
            below: true,
        }
    }
}

/// What the test bench and the board take hold of.
pub struct Ports {
    pub plug: Placed<Plug>,
    pub mcu: ControllerPorts,
    pub bus: CanBusPorts,
    /// The stoppers at the supply.
    pub stoppers: (Placed<Tvs>, Option<Placed<Tvs>>),
    /// The transistor at the ignition.
    pub ignition: Option<LineSensePorts>,
    pub level: SupplySensePorts,
    /// The divider at the ignition, and its twin.
    pub ear: Option<SupplySensePorts>,
    pub twin: Option<SupplySensePorts>,
    pub asked: Asked,
    pub light_heard: bool,
    pub logic: Node,
    pub pads: [Placed<TestPad>; 6],
}

impl Block for CanNode {
    type Ports = Ports;

    fn build(&self, c: &mut Circuit) -> Ports {
        // 22 uF carry it through a gap as well, but not if one of the two is broken and the other a few years old: `examples/age.rs`
        let bulk = Capacitor::electrolytic(47e-6, 63.0).size_6x8();
        let input = c.block("input", &CarInput { twice: self.twice.0, bulk, ..CarInput::new(self.battery) });
        let drawn = Esp32C3::DRAWS + Sn65hvd233::DRAWS;
        let converter = c.block("converter", &Buck(Wanted { volts: 3.3, amps: drawn, from: input.gives }));
        let mcu = c.block("mcu", &Controller { supply: converter.gives, light: true });
        let bus = c.block("bus", &CanBus { faults: volts(0.0).with(self.battery), twice: self.twice.1 });
        let dead = volts(0.0).to(1.4);
        use Ignition::*;
        let switched = matches!(self.ignition, Switched | SwitchedAndHeard | MeasuredAndSwitched);
        let ignition = switched.then(|| {
            let divider = Divider { high: 330e3, low: 220e3 };
            c.block("ignition", &LineSense { live: self.battery, dead, logic: converter.gives, divider })
        });
        let level = c.block(
            "level",
            &SupplySense {
                rail: input.gives,
                adc: Esp32C3::ADC_FINE,
                divider: Divider { high: 1e6, low: 68e3 },
                below: false,
            },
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
        c.join((plug.gnd, bus.gnd, plug.shield, tgnd.pad));
        c.ground(plug.gnd);
        c.join((converter.vout, bus.supply, t3v3.pad));
        if let Some(i) = &ignition {
            c.join((plug.gnd, i.gnd));
            c.join((converter.vout, i.logic));
        }

        // ---- the car's lines
        let (high, low) = if self.crossed { (plug.low, plug.high) } else { (plug.high, plug.low) };
        c.join((bus.high, high));
        c.join((bus.low, low));

        // ---- the module's pins
        // (IO21 will not do for tx: it tells of the start before any program runs. IO4 and IO5 sit behind the supply's capacitors)
        c.join((mcu.ic.io10, bus.tx));
        c.join((mcu.ic.io20, bus.rx));
        mcu.measures(c, mcu.ic.io3, &level);
        mcu.talks_usb(c, dm.pad, dp.pad);
        c.join((mcu.en, en.pad));
        c.join((mcu.boot, boot.pad));
        c.open([mcu.ic.io5, mcu.ic.io6, mcu.ic.io21]);
        if self.light_heard {
            c.join((mcu.led, mcu.ic.io4));
        } else {
            c.open([mcu.ic.io4]);
        }

        // ---- the ignition
        let measures = |c: &mut Circuit, name: &str, pin: Pin| {
            let (rail, divider) = (volts(0.0).with(self.battery), Divider { high: 1e6, low: 100e3 });
            let ear = c.block(name, &SupplySense { rail, adc: Esp32C3::ADC, divider, below: self.below });
            c.join((plug.ignition, ear.rail));
            c.join((plug.gnd, ear.gnd));
            mcu.measures(c, pin, &ear);
            ear
        };
        let ear = (self.ignition != Switched).then(|| measures(c, "ear", mcu.ic.io0));
        let twin = (self.ignition == MeasuredTwice).then(|| measures(c, "twin", mcu.ic.io1));
        if let Some(i) = &ignition {
            c.join((i.line, plug.ignition));
            c.join((mcu.ic.io1, i.out));
        }
        let asked = match (&ear, self.ignition) {
            (Some(ear), MeasuredAndSwitched | Measured | MeasuredTwice) => {
                let from = COUNTS_FROM / ear.times;
                let sure = |v: f64, sign: f64| v + sign * Esp32C3::ADC_OFF.hi;
                let counts = c.claim("the ignition is on from", COUNTS_FROM, volts(dead.hi).to(self.battery.lo));
                counts.why("above what may be left on the line when it is off, and below what any battery gives");
                let on = volts(sure(from.hi, 1.0)).to(3.6);
                Asked { pin: mcu.ic.io0, on, off: volts(-0.3).to(sure(from.lo, -1.0)) }
            }
            _ => Asked { pin: mcu.ic.io1, on: volts(0.0).to(0.8), off: volts(2.5).to(3.6) },
        };
        if ear.is_none() {
            c.open([mcu.ic.io0]);
        }
        if ignition.is_none() && twin.is_none() {
            c.open([mcu.ic.io1]);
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
        if let Some(second) = &bus.guard2 {
            c.require(path(plug.high, second.one, 22.0), guard);
            c.require(path(plug.low, second.two, 22.0), guard);
        }
        c.require(
            length((bus.high, bus.low), 45.0),
            "a stub on the bus, of the 30 cm it may have at most (SLLS557H, page 24)",
        );
        c.require(gap((bus.high, bus.low), converter.quiet, 0.5), "surges from the harness");

        let light_heard = self.light_heard;
        let stoppers = (input.surge, input.surge2);
        Ports { plug, mcu, bus, stoppers, ignition, level, ear, twin, asked, light_heard, logic: converter.vout, pads }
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
        ("ignition", p.asked.pin.into()),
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
    let ear = p.ear.as_ref().ok_or("the firmware measures the ignition, and here nothing does")?;
    let from = (COUNTS_FROM.mid() / ear.times.mid() * 1000.0).round();
    out += &format!(
        "/// The ignition is on from this reading on, in mV: the line has {COUNTS_FROM} then.\npub const COUNTS_FROM: u16 = {from};\n"
    );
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
    // straight behind the plug, both lines past both of them to the transceiver
    if let Some(second) = &p.bus.guard2 {
        c.place(second).at(15.2, 17.5, 180.0);
    }
    c.place(&p.bus.guard).at(11.3, 17.5, 180.0);
    c.place(&p.stoppers.0).at(13.95, 30.1, 90.0);
    if let Some(second) = &p.stoppers.1 {
        c.place(second).at(20.65, 24.3, 90.0);
    }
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
