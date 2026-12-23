//! The probe-wink module: one goes to each pop-up headlamp of a Ford Probe (1989 to 1992). A relay swaps the lamp
//! retractor's UP and DOWN lines; with the relay off the car behaves as built.
//!
//! Circuit, part numbers and limits are those of <https://github.com/dwzg/probe-wink> (CERN-OHL-P-2.0). "rev C" below
//! means the board there and its notes.
use gruenspan::design::{Area, Design, Edge, Fill, Limits, Text, Usual, rectangle};
use gruenspan::prelude::*;
use gruenspan::{Names, pins};
use gruenspan_parts::*;

pins! {
    /// The six wires that leave the housing, by what they are.
    pub struct LeadPins {
        harness_down: Passive "Pin_1" [1], retractor_up: Passive "Pin_2" [2], harness_up: Passive "Pin_3" [3],
        retractor_down: Passive "Pin_4" [4], battery: Passive "Pin_5" [5], gnd: Passive "Pin_6" [6],
    }
}

/// 6 x 0.5 mm2, soldered by hand.
pub struct Lead;

impl Part for Lead {
    type Pins = LeadPins;
    fn prefix(&self) -> &str {
        "J"
    }
    fn footprint(&self) -> &str {
        "Connector_Wire:SolderWire-0.5sqmm_1x06_P4.8mm_D0.9mm_OD2.3mm"
    }
    fn value(&self) -> String {
        "CAR".into()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        vec![("MPN", "LiYY 6x0.5")]
    }
    fn spice(&self) -> Option<&dyn Spice<LeadPins>> {
        Some(self)
    }
}

/// What is on the other end is for the test bench to say.
impl Spice<LeadPins> for Lead {
    fn spice(&self, _: &LeadPins, _: &mut Deck) {}
}

pins! {
    pub struct ClipPins { en: Passive "Pin_1" [1], v33: Passive "Pin_2" [2], boot: Passive "Pin_3" [3], gnd: Passive "Pin_4" [4] }
}

/// Pads for a clip with pogo pins, to load the first program.
pub struct Clip;

impl Part for Clip {
    type Pins = ClipPins;
    fn prefix(&self) -> &str {
        "J"
    }
    fn footprint(&self) -> &str {
        "probe-wink:PogoPads_2x02_P2.54mm"
    }
    fn value(&self) -> String {
        "BOOT".into()
    }
    fn spice(&self) -> Option<&dyn Spice<ClipPins>> {
        Some(self)
    }
}

impl Spice<ClipPins> for Clip {
    fn spice(&self, _: &ClipPins, _: &mut Deck) {}
}

/// One module. The fields are what the trials change.
pub struct ProbeWink {
    pub supply: fn(Wanted) -> Box<dyn Supply>,
    pub logic: f64,
    pub flyback: bool,
}

impl Default for ProbeWink {
    fn default() -> Self {
        ProbeWink { supply: |wanted| Box::new(Buck(wanted)), logic: 3.3, flyback: true }
    }
}

/// What the test bench and the board take hold of.
pub struct Ports {
    pub lead: Placed<Lead>,
    pub clip: Placed<Clip>,
    pub right: Placed<SolderJumper>,
    pub mcu: ControllerPorts,
    pub swap: CoilDriverPorts,
    pub up: LineSensePorts,
    pub down: LineSensePorts,
    pub rail: Node,
    pub logic: Node,
    pub pads: [Placed<TestPad>; 5],
}

const BATTERY: Volts = volts(9.0).to(16.0);

impl Block for ProbeWink {
    type Ports = Ports;

    fn build(&self, c: &mut Circuit) -> Ports {
        let input = c.block("input", &CarInput { battery: BATTERY });
        let wanted = Wanted { volts: self.logic, amps: Esp32C3::DRAWS, from: input.gives };
        let converter = c.block("converter", &*(self.supply)(wanted));
        let mcu = c.block("mcu", &Controller { supply: converter.gives });
        let guard = "the firmware switches it on only from 10.0 to 11.9 V up, by temperature";
        let driver =
            CoilDriver { supply: input.gives, logic: converter.gives, guarded_by: Some(guard), flyback: self.flyback };
        let swap = c.block("swap", &driver);
        let sense = LineSense { live: BATTERY, dead: volts(0.0).to(1.4), logic: converter.gives };
        let (up, down) = (c.block("up", &sense), c.block("down", &sense));
        let level = c.block("level", &SupplySense { rail: input.gives, adc: Esp32C3::ADC });

        let (lead, clip) = (c.part("lead", Lead), c.part("clip", Clip));
        let right = c.part("is_right", SolderJumper("RH"));
        let pads = [("dm", "D-"), ("dp", "D+"), ("t3v3", "3V3"), ("t12v", "12V"), ("tgnd", "GND")]
            .map(|(name, text)| c.part(name, TestPad(text)));
        let [dm, dp, t3v3, t12v, tgnd] = &pads;

        // ---- supplies
        let grounds = [input.gnd, converter.gnd, mcu.gnd, swap.gnd, up.gnd, down.gnd, level.gnd];
        c.join((grounds, lead.gnd, right.b, clip.gnd, tgnd.pad));
        c.ground(lead.gnd);
        c.join((input.lead, lead.battery));
        c.join((input.rail, converter.vin, swap.rail, level.rail, t12v.pad));
        c.join((converter.vout, mcu.supply, up.logic, down.logic, clip.v33, t3v3.pad));

        // ---- the swap: each common touches one line of the harness only, so the two are never bridged
        let relay = &swap.relay;
        c.join((lead.harness_down, relay.nc2, relay.no1, down.line));
        c.join((lead.harness_up, relay.nc1, relay.no2, up.line));
        c.join((lead.retractor_up, relay.com1));
        c.join((lead.retractor_down, relay.com2));

        // ---- the module's pins
        c.join((mcu.ic.io10, swap.control));
        c.join((mcu.ic.io1, up.out));
        c.join((mcu.ic.io0, down.out));
        c.join((mcu.ic.io3, level.out));
        c.join((mcu.ic.io6, right.a));
        c.join((mcu.ic.io18, dm.pad));
        c.join((mcu.ic.io19, dp.pad));
        c.join((mcu.en, clip.en));
        c.join((mcu.boot, clip.boot));
        c.open([mcu.ic.io4, mcu.ic.io5, mcu.ic.io20, mcu.ic.io21]);

        // ---- how the nets are laid
        c.lines(input.lead).name("VBAT_IN").track(0.6);
        c.lines(input.rail).name("+12V").track(0.4);
        c.lines(converter.vout).name("+3V3").track(0.4);
        c.lines(lead.gnd).name("GND").track(0.5);
        let harness = [
            (lead.harness_up, "HARN_UP"),
            (lead.harness_down, "HARN_DOWN"),
            (lead.retractor_up, "RET_UP"),
            (lead.retractor_down, "RET_DOWN"),
        ];
        for (line, name) in harness {
            c.lines(line).name(name).track(0.4).clearance(0.5); // coupled bursts, and no TVS on these lines
        }

        // ---- what must be true of the board as a whole
        let clip_near = "rev C: the pads for the pogo clip right behind the pins they serve";
        c.require(path(clip.en, mcu.ic.en, 15.0).vias(1), clip_near);
        c.require(path(clip.boot, mcu.ic.io9, 15.0).vias(1), clip_near);
        let surge = "the surge goes through the diode to the TVS before it reaches the rest";
        c.require(path(input.reverse.anode, lead.battery, 12.0), surge);
        let back = "the TVS sends its surge back into the lead, not through the ground of the rest";
        c.require(path(input.surge.anode, lead.gnd, 20.0), back);
        let fed = "the converter is fed from the bulk capacitor and not by way of the relay";
        c.require(path(converter.input, input.bulk.a, 25.0).vias(1), fed);
        let bursts = "350 mA in transmit bursts: no long way round";
        c.require(path(converter.output, mcu.ic.v33, 45.0).vias(2), bursts);
        c.require(near(dm.pad, mcu.ic.io18, 6.0), "USB without a long stub");
        c.require(near(dp.pad, mcu.ic.io19, 6.0), "USB without a long stub");
        c.require(near(level.filter.a, mcu.ic.io3, 8.0), "an ADC input behind 1 M: its filter at the pin");
        c.require(width((input.lead, input.rail), 0.4), "the 1 A fuse in the lead has to blow first");
        let quiet = (mcu.en, mcu.boot, converter.quiet, level.out, up.gate, down.gate);
        c.require(gap(harness.map(|h| h.0), quiet, 0.5), "bursts from the car's harness");

        Ports { lead, clip, right, mcu, swap, up, down, rail: input.rail, logic: converter.vout, pads }
    }
}

/// The circuit alone, for numbers and simulation.
pub fn circuit(module: &ProbeWink) -> (Circuit, Ports) {
    let mut c = Circuit::new();
    let ports = module.build(&mut c);
    (c, ports)
}

/// The board: what the housing, the car and the manufacturer add to the circuit.
pub fn board(names: &mut Names) -> Result<(Circuit, Design), Vec<String>> {
    let (mut c, p) = circuit(&ProbeWink::default());

    // ---- what the housing and the car hold in place
    // The module's antenna hangs over the right edge, where the housing leaves 6 mm of air round it.
    c.place(&p.mcu.ic).at(39.14, 19.0, 270.0);
    c.place(&p.lead).at(3.4, 30.0, 90.0).by_hand(); // it comes through the gland in the left wall
    for (n, (x, y)) in [(1.8, 1.8), (44.2, 38.2), (1.8, 38.2)].into_iter().enumerate() {
        let mark = c.part(&format!("mark{}", n + 1), Fiducial(""));
        c.place(&mark).at(x, y, 0.0).unfitted();
    }
    c.place(&p.clip).on(Side::Back).unfitted();
    c.place(&p.right).on(Side::Back).unfitted();
    for (pad, side) in p.pads.iter().zip([Side::Back, Side::Back, Side::Front, Side::Front, Side::Front]) {
        c.place(pad).on(side).unfitted();
    }
    c.assemble_on(Side::Front, "only one side is soldered by machine; the lid is above it");

    let mut d = c.design("probe-wink", names)?;
    d.edge = Edge { size: Some([46.0, 40.0]), radius: 1.5, ..Edge::default() };
    // JLCPCB, two layers, 1 oz; a via's hole may be 0.3 mm at least. The 0.2 mm are the module's own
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

    // ---- ground, and what stays free
    let ground =
        Fill { net: "GND".into(), stitch: Some(3.0), clearance: 0.2, least: 0.25, spoke: 0.4, ..Fill::default() };
    d.fills.push(ground);
    let mut keep = |[x0, y0, x1, y1]: [f64; 4], bans: &str, layers: &[&str], name: &str| {
        let mut area =
            Area { area: rectangle(x0, y0, x1, y1), bans: vec![bans.into()], name: name.into(), ..Area::default() };
        if !layers.is_empty() {
            area.layers = layers.iter().map(|l| l.to_string()).collect();
        }
        d.areas.push(area);
    };
    keep([32.0, 11.0, 46.0, 27.0], "track", &[], "under the module: ground only");
    for finger in [
        [4.0, 0.0, 9.0, 2.0],
        [20.5, 0.0, 25.5, 2.0],
        [39.0, 0.0, 44.0, 2.0],
        [4.0, 38.0, 9.0, 40.0],
        [20.5, 38.0, 25.5, 40.0],
        [36.0, 38.0, 41.0, 40.0],
        [44.0, 31.0, 46.0, 36.0],
    ] {
        keep(finger, "pad", &["front"], "a finger of the housing's lid presses here");
    }
    for ledge in [[0.0, 0.0, 46.0, 1.4], [0.0, 38.6, 46.0, 40.0], [0.0, 1.4, 1.4, 38.6], [44.6, 1.4, 46.0, 38.6]] {
        keep(ledge, "pad", &["back"], "the board lies on the housing's ledge");
    }

    // ---- print: what one needs to know with the board in hand
    let mut beside = |text: &str, by: String, side: Side| {
        d.texts.push(Text { text: text.into(), by, side, ..Text::default() });
    };
    let lead = &p.lead;
    for (text, pin) in [
        ("DN", lead.harness_down),
        ("rU", lead.retractor_up),
        ("UP", lead.harness_up),
        ("rD", lead.retractor_down),
        ("12V", lead.battery),
        ("GND", lead.gnd),
    ] {
        beside(text, pin.pads(&c, names).remove(0), Side::Front);
    }
    let [dm, dp, t3v3, t12v, tgnd] = &p.pads;
    for (part, side) in
        [(t3v3, Side::Front), (tgnd, Side::Front), (t12v, Side::Front), (dm, Side::Back), (dp, Side::Back)]
    {
        beside(part.part().0, part.reference(&c, names).into(), side);
    }
    beside("RH", p.right.reference(&c, names).into(), Side::Back);
    for (text, pin) in [("EN", p.clip.en), ("3V3", p.clip.v33), ("BOOT", p.clip.boot), ("GND", p.clip.gnd)] {
        beside(text, pin.pads(&c, names).remove(0), Side::Back);
    }
    let notes = [
        "PROBE WINK  rev D",
        "github.com/dwzg/probe-wink",
        "CERN-OHL-P-2.0",
        "",
        "J1: 1 DN  2 rU  3 UP  4 rD",
        "5 12V (1 A fuse)  6 GND",
        "UP/DN: from the switch",
        "rU/rD: to the retractor",
        "JP1 bridged = RH (slave)",
    ];
    for (row, text) in notes.into_iter().enumerate().filter(|n| !n.1.is_empty()) {
        let at = Some([31.0, ((12.0 + 1.7 * row as f64) * 100.0).round() / 100.0]);
        d.texts.push(Text { text: text.into(), at, side: Side::Back, align: "left".into(), ..Text::default() });
    }

    // ---- how JLCPCB's models of three footprints lie, against ours: found in their preview for rev C
    for (footprint, turn) in [
        ("Package_TO_SOT_SMD:SOT-23", 180.0),
        ("Package_TO_SOT_SMD:TSOT-23-6", 180.0),
        ("Relay_SMD:Relay_2P2T_10x6mm_TE_IMxxG", -90.0),
    ] {
        d.assembly.turns.insert(footprint.into(), turn);
    }
    Ok((c, d))
}
