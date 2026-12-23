//! What one can buy.
use gruenspan::prelude::*;

/// The datasheets the numbers here are from, each with its revision. Where they are to be had: `docs/datasheets.md`.
/// Every one takes the page, and the table or figure where there are several.
macro_rules! sheet {
    (LMR16006, $at:literal) => {
        concat!("TI LMR16006, SNVSA24, October 2014, ", $at)
    };
    (WROOM02, $at:literal) => {
        concat!("Espressif ESP32-C3-WROOM-02, v1.7, ", $at)
    };
    (ESP32C3, $at:literal) => {
        concat!("Espressif ESP32-C3 series, v2.5, ", $at)
    };
    (IM, $at:literal) => {
        concat!("TE IM relay, 108-98001, Rev. 0116, ", $at)
    };
    (M7, $at:literal) => {
        concat!("MDD M1 thru M7, Rev. 2025A5, ", $at)
    };
    (D4148, $at:literal) => {
        concat!("Semtech 1N4148W, Rev. 05, ", $at)
    };
    (PMEG10010, $at:literal) => {
        concat!("Nexperia PMEG10010ELR, 1 January 2023, ", $at)
    };
    (BZT52, $at:literal) => {
        concat!("JSCJ BZT52C2V4S to BZT52C39S, D, January 2014, ", $at)
    };
    (SMCJ, $at:literal) => {
        concat!("Littelfuse SMCJ series, 20 November 2015, ", $at)
    };
    (MMBTA06, $at:literal) => {
        concat!("onsemi MMBTA05LT1/D, Rev. 12, ", $at)
    };
    (N7002, $at:literal) => {
        concat!("JSCJ 2N7002, J, September 2016, ", $at)
    };
    (HVD233, $at:literal) => {
        concat!("TI SN65HVD233, SLLS557H, November 2018, ", $at)
    };
    (NUP2105, $at:literal) => {
        concat!("onsemi NUP2105L/D, Rev. 13, ", $at)
    };
    (R0805, $at:literal) => {
        concat!("UNI-ROYAL thick film chip resistors, ", $at)
    };
    (SWPA, $at:literal) => {
        concat!("Sunlord SWPA series, 1 April 2019, ", $at)
    };
}
pub(crate) use sheet;

const R0805: &str = "Resistor_SMD:R_0805_2012Metric";
const C0805: &str = "Capacitor_SMD:C_0805_2012Metric";
const C1206: &str = "Capacitor_SMD:C_1206_3216Metric";
const SOT23: &str = "Package_TO_SOT_SMD:SOT-23";

/// What `Part` asks for, for parts that are the same every time.
macro_rules! sold_as {
    ($prefix:literal, $footprint:expr, $value:literal, $lcsc:literal, $mpn:literal) => {
        fn prefix(&self) -> &str {
            $prefix
        }
        fn footprint(&self) -> &str {
            $footprint
        }
        fn value(&self) -> String {
            $value.into()
        }
        fn fields(&self) -> Vec<(&str, &str)> {
            vec![("LCSC", $lcsc), ("MPN", $mpn)]
        }
    };
}

macro_rules! simulated {
    () => {
        fn spice(&self) -> Option<&dyn Spice<Self::Pins>> {
            Some(self)
        }
    };
}

pins! {
    /// Two pins that are alike, or nearly: of an electrolytic capacitor `a` is plus.
    pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] }
}

pins! { pub struct DiodePins { cathode: Passive "K" [1], anode: Passive "A" [2] } }

/// 2200 as "2.2k".
fn short(value: f64) -> String {
    let (by, letter) = [(1e6, "M"), (1e3, "k"), (1.0, ""), (1e-6, "u"), (1e-9, "n"), (1e-12, "p")]
        .into_iter()
        .find(|s| value >= s.0 * 0.9999)
        .unwrap_or((1.0, ""));
    format!("{}{letter}", (value / by * 1000.0).round() / 1000.0)
}

/// (value, supplier's number at LCSC, manufacturer's number), in stock there on 2026-11-01
type Stock = &'static [(&'static str, &'static str, &'static str)];

fn numbers(stock: Stock, value: &str) -> Vec<(&'static str, &'static str)> {
    let found = stock.iter().find(|s| s.0 == value);
    found.map(|s| vec![("LCSC", s.1), ("MPN", s.2)]).unwrap_or_default()
}

/// 0805, 1 %.
#[derive(Clone, Debug)]
pub struct Resistor {
    pub ohms: Ohms,
}

impl Resistor {
    /// What it may turn into heat, up to 70 degrees.
    pub const HEAT: Watts = watts(0.125).source(sheet!(R0805, "page 4"));

    pub fn new(value: f64) -> Self {
        Resistor { ohms: ohms(value).tol(0.01) }
    }

    const STOCK: Stock = &[
        ("330k", "C17629", "0805W8F3303T5E"),
        ("100k", "C149504", "0805W8F1003T5E"),
        ("10k", "C17414", "0805W8F1002T5E"),
        ("1k", "C17513", "0805W8F1001T5E"),
        ("2.2k", "C17520", "0805W8F2201T5E"),
        ("1M", "C17514", "0805W8F1004T5E"),
        ("68k", "C17801", "0805W8F6802T5E"),
        ("220k", "C17556", "0805W8F2203T5E"),
        ("120", "C17437", "0805W8F1200T5E"),
    ];
}

impl Part for Resistor {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        R0805
    }
    fn value(&self) -> String {
        short(self.ohms.mid())
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        numbers(Self::STOCK, &self.value())
    }
    simulated!();
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(pins.a), &deck.net(pins.b), self.ohms);
    }
}

/// Ceramic, or electrolytic with plus at `a`.
#[derive(Clone, Debug)]
pub struct Capacitor {
    pub farads: Farads,
    pub stands: Volts,
    footprint: &'static str,
    value: String,
}

impl Capacitor {
    /// 0805 where nothing else is said.
    pub fn ceramic(farads_: f64, stands: f64) -> Self {
        Capacitor {
            farads: farads(farads_).tol(0.2),
            stands: volts(-stands).to(stands),
            footprint: C0805,
            value: format!("{} {stands}V", short(farads_)),
        }
    }

    pub fn size_1206(self) -> Self {
        Capacitor { footprint: C1206, ..self }
    }

    /// 100 nF, 50 V: the one beside every supply pin.
    pub fn small() -> Self {
        Capacitor { value: "100n".into(), ..Self::ceramic(100e-9, 50.0) }
    }

    /// 6.3 x 5.4 mm
    pub fn electrolytic(farads_: f64, stands: f64) -> Self {
        let footprint = "Capacitor_SMD:CP_Elec_6.3x5.4";
        Capacitor { stands: volts(0.0).to(stands), footprint, ..Self::ceramic(farads_, stands) }
    }

    const STOCK: Stock = &[
        ("100n", "C49678", "CC0805KRX7R9BB104"),
        ("100n 100V", "C28233", "CL21B104KCFNNNE"),
        ("1u 50V", "C28323", "CL21B105KBFNNNE"),
        ("2.2u 100V", "C577211", "CC1206KKX7R0BB225"),
        ("10u 25V", "C3039694", "CL21B106KAYQNNE"),
        ("22u 63V", "C51018397", "RVT63V22M6X5"),
    ];
}

impl Part for Capacitor {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "C"
    }
    fn footprint(&self) -> &str {
        self.footprint
    }
    fn value(&self) -> String {
        self.value.clone()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        numbers(Self::STOCK, &self.value)
    }
    fn ratings(&self, pins: &TwoPins) -> Vec<Rating> {
        vec![Rating { from: pins.a, to: pins.b, volts: self.stands }]
    }
    simulated!();
}

impl Spice<TwoPins> for Capacitor {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        deck.capacitor(&deck.net(pins.a), &deck.net(pins.b), self.farads);
    }
}

/// Sunlord SWPA5040S, 22 uH.
pub struct Coil22u;

impl Coil22u {
    pub const INDUCTANCE: Henries = henries(17.6e-6).to(26.4e-6).source(sheet!(SWPA, "page 12"));
    pub const RESISTANCE: Ohms = ohms(0.129).to(0.168).source(sheet!(SWPA, "page 12"));
    /// Where it has lost some 30 % of its inductance.
    pub const SATURATES: Amps = amps(1.6).source(sheet!(SWPA, "pages 12 and 20"));
}

impl Part for Coil22u {
    type Pins = TwoPins;
    sold_as!("L", "Inductor_SMD:L_Sunlord_SWPA5040S", "22u", "C68434", "SWPA5040S220MT");
    simulated!();
}

impl Spice<TwoPins> for Coil22u {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        let inner = deck.inner("coil");
        deck.inductor(&deck.net(pins.a), &inner, Self::INDUCTANCE);
        deck.resistor(&inner, &deck.net(pins.b), Self::RESISTANCE);
    }
}

/// A diode of any kind, by its model.
macro_rules! diodes {
    ($($(#[$doc:meta])* $name:ident { $prefix:literal, $footprint:literal, $value:literal, $lcsc:literal, $mpn:literal,
        blocks $blocks:expr, model $model:literal })*) => {$(
        $(#[$doc])*
        pub struct $name;

        impl Part for $name {
            type Pins = DiodePins;
            sold_as!($prefix, $footprint, $value, $lcsc, $mpn);
            fn ratings(&self, pins: &DiodePins) -> Vec<Rating> {
                let blocks: Option<Volts> = $blocks;
                blocks.map(|v| Rating { from: pins.cathode, to: pins.anode, volts: v.up_to() }).into_iter().collect()
            }
            simulated!();
        }

        impl Spice<DiodePins> for $name {
            fn spice(&self, pins: &DiodePins, deck: &mut Deck) {
                let model = deck.model($model);
                deck.element('D', format!("{} {} {model}", deck.net(pins.anode), deck.net(pins.cathode)));
            }
        }
    )*};
}

diodes! {
    /// 1 A, 1000 V, slow.
    M7 { "D", "Diode_SMD:D_SMA", "M7", "C95872", "M7",
        blocks Some(volts(1000.0).source(sheet!(M7, "page 1"))), model "D(is=1n n=1.8 rs=0.05)" }
    /// Small and fast.
    Diode4148 { "D", "Diode_SMD:D_SOD-123", "1N4148W", "C81598", "1N4148W",
        blocks Some(volts(75.0).source(sheet!(D4148, "page 1"))), model "D(is=1n n=1.8 rs=0.05)" }
    /// 100 V, 1 A, with little leakage when hot.
    SchottkyPmeg10010 { "D", "Diode_SMD:Nexperia_CFP3_SOD-123W", "PMEG10010ELR", "C179426", "PMEG10010ELRX",
        blocks Some(volts(100.0).source(sheet!(PMEG10010, "page 2, table 5"))), model "D(is=1u n=1.05 rs=0.08)" }
    /// 12 V at 5 mA.
    Zener12 { "D", "Diode_SMD:D_SOD-323", "BZT52C12S", "C14643", "BZT52C12S",
        blocks None, model "D(is=1n n=1.8 bv=12 ibv=5m rs=5)" }
    RedLed { "D", "LED_SMD:LED_0805_2012Metric", "red", "C84256", "NCD0805R1",
        blocks None, model "D(is=1e-18 n=2 rs=2)" }
}

impl M7 {
    /// Up to 1 A. Nobody says how little it is with next to no current, and hot.
    pub const DROP: Volts = volts(0.0).to(1.1).source(sheet!(M7, "page 1"));
    pub const CARRIES: Amps = amps(1.0).source(sheet!(M7, "page 1"));
}
impl Diode4148 {
    /// Up to 150 mA.
    pub const DROP: Volts = volts(0.0).to(1.25).source(sheet!(D4148, "page 1"));
}
impl Zener12 {
    /// At 5 mA and 25 degrees.
    pub const CLAMPS: Volts = volts(11.4).to(12.7).source(sheet!(BZT52, "page 2"));
}

pins! { pub struct TvsPins { cathode: Passive "A1" [1], anode: Passive "A2" [2] } }

/// Stops surges: 1.5 kW.
pub struct Smcj30a;

impl Smcj30a {
    pub const PASSES: Volts = volts(0.0).to(30.0).source(sheet!(SMCJ, "page 2"));
    /// From breakdown at 1 mA to the peak at 31 A.
    pub const CLAMPS: Volts = volts(33.3).to(48.4).source(sheet!(SMCJ, "page 2"));
}

impl Part for Smcj30a {
    type Pins = TvsPins;
    sold_as!("D", "Diode_SMD:D_SMC", "SMCJ30A", "C224048", "SMCJ30A (Littelfuse)");
    simulated!();
}

impl Spice<TvsPins> for Smcj30a {
    fn spice(&self, pins: &TvsPins, deck: &mut Deck) {
        let model = deck.model("D(is=1n n=1.8 bv=35 ibv=1m rs=0.3)");
        deck.element('D', format!("{} {} {model}", deck.net(pins.anode), deck.net(pins.cathode)));
    }
}

pins! { pub struct NpnPins { base: Input "B" [1], emitter: Passive "E" [2], collector: Passive "C" [3] } }

/// NPN, 80 V.
pub struct Mmbta06;

impl Mmbta06 {
    /// Base to emitter while on: at most at 100 mA, at least at some 15 mA and 150 degrees.
    pub const BASE: Volts = volts(0.4).to(1.2).source(sheet!(MMBTA06, "page 2, and page 3, figure 7"));
    /// Collector to emitter while on: at most at 100 mA.
    pub const LEAVES: Volts = volts(0.0).to(0.25).source(sheet!(MMBTA06, "page 2"));
}

impl Part for Mmbta06 {
    type Pins = NpnPins;
    sold_as!("Q", SOT23, "MMBTA06", "C77760", "MMBTA06LT1G");
    fn ratings(&self, pins: &NpnPins) -> Vec<Rating> {
        let stands = volts(-0.5).to(80.0).source(sheet!(MMBTA06, "page 1"));
        vec![Rating { from: pins.collector, to: pins.emitter, volts: stands }]
    }
    simulated!();
}

impl Spice<NpnPins> for Mmbta06 {
    fn spice(&self, pins: &NpnPins, deck: &mut Deck) {
        let model = deck.model("NPN(is=1e-14 bf=100 rb=10 rc=0.5)");
        let (c, b, e) = (deck.net(pins.collector), deck.net(pins.base), deck.net(pins.emitter));
        deck.element('Q', format!("{c} {b} {e} {model}"));
    }
}

pins! { pub struct NmosPins { gate: Input "G" [1], source: Passive "S" [2], drain: Passive "D" [3] } }

/// N-channel, 60 V.
pub struct Nmos2n7002;

impl Nmos2n7002 {
    /// At 25 degrees. The datasheet does not say how it moves with heat.
    pub const THRESHOLD: Volts = volts(1.0).to(2.5).source(sheet!(N7002, "page 2"));
}

impl Part for Nmos2n7002 {
    type Pins = NmosPins;
    sold_as!("Q", SOT23, "2N7002", "C8545", "2N7002");
    fn ratings(&self, pins: &NmosPins) -> Vec<Rating> {
        vec![
            Rating { from: pins.gate, to: pins.source, volts: volts(-20.0).to(20.0).source(sheet!(N7002, "page 1")) },
            Rating { from: pins.drain, to: pins.source, volts: volts(-0.5).to(60.0).source(sheet!(N7002, "page 1")) },
        ]
    }
    simulated!();
}

impl Spice<NmosPins> for Nmos2n7002 {
    fn spice(&self, pins: &NmosPins, deck: &mut Deck) {
        let model = deck.model("NMOS(level=1 vto=1.8 kp=0.2)");
        let (d, g, s) = (deck.net(pins.drain), deck.net(pins.gate), deck.net(pins.source));
        deck.element('M', format!("{d} {g} {s} {s} {model}"));
    }
}

pins! {
    pub struct RelayPins {
        coil_plus: Passive "COIL+" [1], nc1: Passive "NC1" [2], com1: Passive "COM1" [3], no1: Passive "NO1" [4],
        no2: Passive "NO2" [5], com2: Passive "COM2" [6], nc2: Passive "NC2" [7], coil_minus: Passive "COIL-" [8],
    }
}

/// TE IM06GR: two poles that change over, 12 V coil. HFD4/12-SR fits the same pads.
pub struct RelayIm06;

impl RelayIm06 {
    /// 1029 ohm, 10 % either way, at 23 degrees.
    pub const COIL: Ohms = ohms(926.0).to(1132.0).source(sheet!(IM, "page 1, coil code 06"));
    /// At 23 degrees, and at 85.
    pub const PULLS_IN: Volts =
        volts(9.0).to(11.4).source(sheet!(IM, "page 1, coil code 06 and the curve of its operating range"));
    /// At 85 degrees, with 1 A through each contact. (20 V without.)
    pub const MOST: Volts = volts(16.8).source(sheet!(IM, "page 1, curve of its operating range"));
}

impl Part for RelayIm06 {
    type Pins = RelayPins;
    sold_as!("K", "Relay_SMD:Relay_2P2T_10x6mm_TE_IMxxG", "IM06GR", "C2153106", "IM06GR");
    simulated!();
}

impl Spice<RelayPins> for RelayIm06 {
    fn spice(&self, pins: &RelayPins, deck: &mut Deck) {
        let (warm, end) = (deck.inner("warm"), deck.inner("end"));
        deck.resistor(&deck.net(pins.coil_plus), &warm, Self::COIL);
        // a guess: the datasheet has no inductance. With the armature it comes to the 1 to 3 ms it gives for operating
        deck.inductor(&warm, &end, henries(0.5));
        let current = deck.element('V', format!("{end} {} 0", deck.net(pins.coil_minus)));
        // the armature: it follows the current with 1 ms
        let (pull, armature) = (deck.inner("pull"), deck.inner("armature"));
        deck.element('B', format!("{pull} 0 V = i({current}) > 0.0075 ? 1 : 0"));
        deck.resistor(&pull, &armature, ohms(1e3));
        deck.capacitor(&armature, "0", farads(1e-6));
        let on = deck.model("SW(vt=0.6 vh=0.05 ron=0.05 roff=1e9)");
        let off = deck.model("SW(vt=-0.4 vh=0.05 ron=0.05 roff=1e9)");
        for (com, no, nc) in [(pins.com1, pins.no1, pins.nc1), (pins.com2, pins.no2, pins.nc2)] {
            deck.element('S', format!("{} {} {armature} 0 {on}", deck.net(com), deck.net(no)));
            deck.element('S', format!("{} {} 0 {armature} {off}", deck.net(com), deck.net(nc)));
        }
    }
}

pins! {
    pub struct Lmr16006Pins {
        cb: Input "CB" [1], gnd: PowerIn "GND" [2], fb: Input "FB" [3], shutdown: Input "~{SHDN}" [4],
        vin: PowerIn "VIN" [5], sw: Output "SW" [6],
    }
}

/// TI's step-down converter for 0.6 A, the version with 0.7 MHz.
pub struct Lmr16006x;

impl Lmr16006x {
    pub const TAKES: Volts = volts(4.0).to(60.0).source(sheet!(LMR16006, "page 4, 7.3"));
    pub const GIVES: Amps = amps(0.6).source(sheet!(LMR16006, "page 1"));
    /// 0.765 V, from -40 to 125 degrees.
    pub const FEEDBACK: Volts = volts(0.747).to(0.782).source(sheet!(LMR16006, "page 5, 7.5"));
    /// The most the capacitor between CB and SW ever sees.
    pub const BOOT: Volts = volts(0.0).to(7.0).source(sheet!(LMR16006, "page 4, 7.1"));
    /// The slowest it switches.
    pub const SWITCHES: f64 = 595e3; // page 5, 7.6
    /// About how long its output takes to come up, in seconds.
    pub const STARTS: f64 = 2e-3; // page 15, read off figure 12
}

impl Part for Lmr16006x {
    type Pins = Lmr16006Pins;
    sold_as!("U", "Package_TO_SOT_SMD:TSOT-23-6", "LMR16006XDDCR", "C87080", "LMR16006XDDCR");
    simulated!();
}

/// Averaged, without the switching: a current into the coil that keeps FB where it belongs, and the power it takes.
impl Spice<Lmr16006Pins> for Lmr16006x {
    fn spice(&self, pins: &Lmr16006Pins, deck: &mut Deck) {
        let [vin, sw, fb, on] = [pins.vin, pins.sw, pins.fb, pins.shutdown].map(|p| deck.net(p));
        let (x, most, soft) = (deck.inner("x"), deck.inner("most"), deck.inner("soft"));
        // It comes and goes between 3.9 and 4.1 V: a hard step is hard to solve. The real one holds on until about 3.5 V
        // (page 6, figure 6).
        let awake = format!("(v({on}) > 1.2 ? max(0, min(1, (v({vin})-3.9)/0.2)) : 0)");
        // the soft start: 1 V on 1 uF after `STARTS`
        let (up, full) = (1e-6 / Self::STARTS, format!("max(0, min(1, (1.05-v({soft}))/0.05))"));
        deck.element('B', format!("0 {soft} I = {awake}*{up:e}*{full} - (1-{awake})*10m*v({soft})"));
        deck.capacitor(&soft, "0", farads(1e-6));
        let wrong = format!("({}*min(1, v({soft}))-v({fb}))", Self::FEEDBACK.mid());
        deck.element('B', format!("0 {x} I = {awake}*max(-1m, min(1m, 1m*{wrong})) - (1-{awake})*10m*v({x})"));
        deck.capacitor(&x, "0", farads(20e-9));
        let clip = deck.model("D(is=1n n=0.1)");
        deck.element('D', format!("{x} {most} {clip}"));
        deck.element('V', format!("{most} 0 1.0"));
        deck.element('D', format!("0 {x} {clip}"));
        let current = format!("{awake}*max(0, min(1.2, v({x}) + 6*{wrong}))");
        deck.element('B', format!("0 {sw} I = {current}"));
        deck.element('B', format!("{vin} 0 I = {current}*max(v({sw}),0)/max(v({vin}),1)/0.85"));
        deck.resistor(&deck.net(pins.cb), "0", ohms(1e6));
    }
}

pins! { pub struct LinearPins { gnd: PowerIn "GND" [1], out: PowerOut "OUT" [2], input: PowerIn "IN" [3] } }

/// Some linear regulator for 3.3 V in SOT-223. No product: it is here to be compared with.
pub struct AnyLinear33;

impl Part for AnyLinear33 {
    type Pins = LinearPins;
    fn prefix(&self) -> &str {
        "U"
    }
    fn footprint(&self) -> &str {
        "Package_TO_SOT_SMD:SOT-223-3_TabPin2"
    }
}

pins! {
    pub struct Esp32C3Pins {
        v33: PowerIn "3V3" [1], en: Input "EN" [2], io4: Bidirectional "IO4" [3], io5: Bidirectional "IO5" [4],
        io6: Bidirectional "IO6" [5], io7: Bidirectional "IO7" [6], io8: Bidirectional "IO8" [7],
        io9: Bidirectional "IO9" [8], gnd: PowerIn "GND" [9, 19], io10: Bidirectional "IO10" [10],
        io20: Bidirectional "IO20/RXD" [11], io21: Bidirectional "IO21/TXD" [12], io18: Bidirectional "IO18" [13],
        io19: Bidirectional "IO19" [14], io3: Bidirectional "IO3" [15], io2: Bidirectional "IO2" [16],
        io1: Bidirectional "IO1" [17], io0: Bidirectional "IO0" [18],
    }
}

/// ESP32-C3-WROOM-02 with 4 MB.
pub struct Esp32C3;

impl Esp32C3 {
    pub const TAKES: Volts = volts(3.0).to(3.6).source(sheet!(WROOM02, "page 21, table 6-2"));
    /// Its peak while it sends.
    pub const DRAWS: Amps = amps(0.345).source(sheet!(WROOM02, "page 22, table 6-4"));
    /// What its supply has to be good for.
    pub const NEEDS: Amps = amps(0.5).source(sheet!(WROOM02, "page 21, table 6-2"));
    /// What its ADC takes, and how far it may be off: with the most attenuation, and with one step less.
    pub const ADC: Volts = volts(0.0).to(2.5).source(sheet!(ESP32C3, "page 57, table 5-6"));
    pub const ADC_OFF: Volts = volts(-0.035).to(0.035).source(sheet!(ESP32C3, "page 57, table 5-6"));
    pub const ADC_FINE: Volts = volts(0.0).to(1.3).source(sheet!(ESP32C3, "page 57, table 5-6"));
    pub const ADC_FINE_OFF: Volts = volts(-0.01).to(0.01).source(sheet!(ESP32C3, "page 57, table 5-6"));
    /// Shares of its supply: a high for certain, and a low.
    pub const HIGH: Ratio = ratio(0.75).source(sheet!(WROOM02, "page 21, table 6-3"));
    pub const LOW: Ratio = ratio(0.25).source(sheet!(WROOM02, "page 21, table 6-3"));

    /// The number of the pin that is on a net.
    pub fn gpio(c: &Circuit, ic: &Placed<Self>, node: impl Into<Node>) -> Result<u8, String> {
        let on = c.pins_on(ic, node);
        let all: Vec<u8> = on.iter().filter_map(|p| p.strip_prefix("io")?.parse().ok()).collect();
        if let [one] = all[..] {
            Ok(one)
        } else {
            Err(format!("one pin of the controller has to be on this net, not {on:?}"))
        }
    }
}

impl Part for Esp32C3 {
    type Pins = Esp32C3Pins;
    sold_as!("U", "RF_Module:ESP32-C3-WROOM-02", "ESP32-C3-WROOM-02-N4", "C2934560", "ESP32-C3-WROOM-02-N4");
    simulated!();
}

/// 70 mA, and pins that do nothing: what they do is for the test bench to say.
impl Spice<Esp32C3Pins> for Esp32C3 {
    fn spice(&self, pins: &Esp32C3Pins, deck: &mut Deck) {
        deck.resistor(&deck.net(pins.v33), "0", ohms(47.0));
    }
}

pins! {
    pub struct Sn65hvd233Pins {
        d: Input "D" [1], gnd: PowerIn "GND" [2], vcc: PowerIn "VCC" [3], r: Output "R" [4], loopback: Input "LBK" [5],
        canl: Bidirectional "CANL" [6], canh: Bidirectional "CANH" [7], slope: Input "RS" [8],
    }
}

/// TI's CAN transceiver for 3.3 V and 1 Mbit/s, which stands a car's battery on its bus.
pub struct Sn65hvd233;

impl Sn65hvd233 {
    pub const TAKES: Volts = volts(3.0).to(3.6).source(sheet!(HVD233, "page 6, 8.3"));
    /// 6 mA for itself and 50 mA into the bus.
    pub const DRAWS: Amps = amps(0.056).source(sheet!(HVD233, "page 6, 8.3, and page 7, 8.6"));
    /// On each line of the bus, for good.
    pub const STANDS: Volts = volts(-36.0).to(36.0).source(sheet!(HVD233, "page 5, 8.1"));
    /// Between the lines while it says something: the most, and at least with 60 ohm.
    pub const SAYS: Volts = volts(1.5).to(3.0).source(sheet!(HVD233, "page 7, 8.6"));
}

impl Part for Sn65hvd233 {
    type Pins = Sn65hvd233Pins;
    sold_as!("U", "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm", "SN65HVD233", "C61643", "SN65HVD233DR");
    fn ratings(&self, pins: &Sn65hvd233Pins) -> Vec<Rating> {
        [pins.canh, pins.canl].map(|line| Rating { from: line, to: pins.gnd, volts: Self::STANDS }).into()
    }
    simulated!();
}

/// Two resistors that give 2 V between the lines with 60 ohm, or 2.3 V behind 50 k on both. Slope and delay are left out.
impl Spice<Sn65hvd233Pins> for Sn65hvd233 {
    fn spice(&self, pins: &Sn65hvd233Pins, deck: &mut Deck) {
        let [d, vcc, r, high, low, gnd] =
            [pins.d, pins.vcc, pins.r, pins.canh, pins.canl, pins.gnd].map(|p| deck.net(p));
        deck.resistor(&vcc, &d, ohms(1e5));
        let says = format!("v({vcc}) > 2.5 && v({d}) < 1.4");
        deck.element(
            'B',
            format!("{high} {gnd} I = {says} ? (v({high})-v({vcc}))/19.5 : (v({high})-0.7*v({vcc}))/50k"),
        );
        deck.element('B', format!("{low} {gnd} I = {says} ? v({low})/19.5 : (v({low})-0.7*v({vcc}))/50k"));
        let out = deck.inner("out");
        deck.element('B', format!("{out} {gnd} V = v({high})-v({low}) > 0.75 ? 0 : v({vcc})"));
        deck.resistor(&out, &r, ohms(50.0));
    }
}

pins! { pub struct BusGuardPins { one: Passive "CAN_H" [1], two: Passive "CAN_L" [2], gnd: Passive "GND" [3] } }

/// Two lines of a bus against surges, either way round.
pub struct Nup2105;

impl Nup2105 {
    pub const PASSES: Volts = volts(-24.0).to(24.0).source(sheet!(NUP2105, "page 2"));
    /// From breakdown at 1 mA to the peak at 5 A.
    pub const CLAMPS: Volts = volts(26.2).to(40.0).source(sheet!(NUP2105, "page 2"));
}

impl Part for Nup2105 {
    type Pins = BusGuardPins;
    sold_as!("D", SOT23, "NUP2105L", "C14486", "NUP2105LT1G");
    fn ratings(&self, pins: &BusGuardPins) -> Vec<Rating> {
        [pins.one, pins.two].map(|line| Rating { from: line, to: pins.gnd, volts: Self::PASSES }).into()
    }
    simulated!();
}

impl Spice<BusGuardPins> for Nup2105 {
    fn spice(&self, pins: &BusGuardPins, deck: &mut Deck) {
        let model = deck.model("D(is=1n n=1.8 bv=28 ibv=1m rs=1 cjo=60p)");
        for line in [pins.one, pins.two] {
            let middle = deck.inner(if line == pins.one { "one" } else { "two" });
            deck.element('D', format!("{middle} {} {model}", deck.net(line)));
            deck.element('D', format!("{middle} {} {model}", deck.net(pins.gnd)));
        }
    }
}

/// Something of copper only: pads for a probe, a drop of solder, a mark for the machine.
macro_rules! bare {
    ($($(#[$doc:meta])* $name:ident($pins:ty) { $prefix:literal, $footprint:literal })*) => {$(
        $(#[$doc])*
        pub struct $name(pub &'static str);

        impl Part for $name {
            type Pins = $pins;
            fn prefix(&self) -> &str {
                $prefix
            }
            fn footprint(&self) -> &str {
                $footprint
            }
            fn value(&self) -> String {
                self.0.into()
            }
            simulated!();
        }

        impl Spice<$pins> for $name {
            fn spice(&self, _: &$pins, _: &mut Deck) {}
        }
    )*};
}

pins! { pub struct OnePin { pad: Passive "1" [1] } }

bare! {
    /// A round pad of 1.5 mm. With its name.
    TestPad(OnePin) { "TP", "TestPoint:TestPoint_Pad_D1.5mm" }
    /// Two pads that a drop of solder joins. With its name.
    SolderJumper(TwoPins) { "JP", "Jumper:SolderJumper-2_P1.3mm_Open_RoundedPad1.0x1.5mm" }
    /// A hole for an M3 screw.
    MountingHole(()) { "H", "MountingHole:MountingHole_3.2mm_M3" }
    /// A mark by which the machine finds the board.
    Fiducial(()) { "FID", "Fiducial:Fiducial_1mm_Mask2mm" }
}
