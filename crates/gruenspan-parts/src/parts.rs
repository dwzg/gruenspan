//! What one can buy.
use gruenspan::prelude::*;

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

impl Part for Coil22u {
    type Pins = TwoPins;
    sold_as!("L", "Inductor_SMD:L_Sunlord_SWPA5040S", "22u", "C68434", "SWPA5040S220MT");
    simulated!();
}

impl Spice<TwoPins> for Coil22u {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        let inner = deck.inner("coil");
        deck.inductor(&deck.net(pins.a), &inner, henries(22e-6));
        deck.resistor(&inner, &deck.net(pins.b), ohms(0.1).unchecked("resistance of the coil, a guess"));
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
        blocks Some(volts(1000.0).unchecked("M7, reverse voltage")), model "D(is=1n n=1.8 rs=0.05)" }
    /// Small and fast.
    Diode4148 { "D", "Diode_SMD:D_SOD-123", "1N4148W", "C81598", "1N4148W",
        blocks Some(volts(75.0).unchecked("1N4148W, reverse voltage")), model "D(is=1n n=1.8 rs=0.05)" }
    /// 100 V, 1 A, with little leakage when hot.
    SchottkyPmeg10010 { "D", "Diode_SMD:Nexperia_CFP3_SOD-123W", "PMEG10010ELR", "C179426", "PMEG10010ELRX",
        blocks Some(volts(100.0).unchecked("PMEG10010ELR, reverse voltage")), model "D(is=1u n=1.05 rs=0.08)" }
    /// 12 V at 5 mA.
    Zener12 { "D", "Diode_SMD:D_SOD-323", "BZT52C12S", "C14643", "BZT52C12S",
        blocks None, model "D(is=1n n=1.8 bv=12 ibv=5m rs=5)" }
    RedLed { "D", "LED_SMD:LED_0805_2012Metric", "red", "C84256", "NCD0805R1",
        blocks None, model "D(is=1e-18 n=2 rs=2)" }
}

impl M7 {
    pub const DROP: Volts = volts(0.6).to(1.1).unchecked("M7, forward voltage from a few mA to 1 A");
}
impl Diode4148 {
    pub const DROP: Volts = volts(0.6).to(1.1).unchecked("1N4148W, forward voltage at some 15 mA");
}
impl Zener12 {
    pub const CLAMPS: Volts = volts(11.4).to(12.7).unchecked("BZT52C12S, zener voltage at 5 mA");
}

pins! { pub struct TvsPins { cathode: Passive "A1" [1], anode: Passive "A2" [2] } }

/// Stops surges: 1.5 kW.
pub struct Smcj30a;

impl Smcj30a {
    pub const PASSES: Volts = volts(0.0).to(30.0).unchecked("SMCJ30A, stand-off voltage");
    pub const CLAMPS: Volts = volts(33.3).to(48.4).unchecked("SMCJ30A, from breakdown to clamping");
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

impl Part for Mmbta06 {
    type Pins = NpnPins;
    sold_as!("Q", SOT23, "MMBTA06", "C77760", "MMBTA06LT1G");
    fn ratings(&self, pins: &NpnPins) -> Vec<Rating> {
        let stands = volts(-0.5).to(80.0).unchecked("MMBTA06, collector to emitter");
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
    pub const THRESHOLD: Volts = volts(1.0).to(2.5).unchecked("2N7002, gate threshold at 25 degrees");
}

impl Part for Nmos2n7002 {
    type Pins = NmosPins;
    sold_as!("Q", SOT23, "2N7002", "C8545", "2N7002");
    fn ratings(&self, pins: &NmosPins) -> Vec<Rating> {
        vec![
            Rating {
                from: pins.gate,
                to: pins.source,
                volts: volts(-20.0).to(20.0).unchecked("2N7002, gate to source"),
            },
            Rating {
                from: pins.drain,
                to: pins.source,
                volts: volts(-0.5).to(60.0).unchecked("2N7002, drain to source"),
            },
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
    pub const COIL: Ohms = ohms(926.0).to(1132.0).unchecked("IM06GR, 1029 ohm; the 10 % are a guess");
    /// At 23 degrees, and at 85.
    pub const PULLS_IN: Volts = volts(9.0).to(11.3).unchecked("IM06GR, pull-in voltage as in probe-wink's notes");
    /// At 85 degrees.
    pub const MOST: Volts = volts(20.0).unchecked("IM06GR, coil voltage at 85 degrees as in probe-wink's notes");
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
        // a guess that gives about 0.5 ms: no datasheet at hand says it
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
    pub const TAKES: Volts = volts(4.0).to(60.0).unchecked("LMR16006, input voltage, from the title of its datasheet");
    pub const GIVES: Amps = amps(0.6).unchecked("LMR16006, output current, from the title of its datasheet");
    pub const FEEDBACK: Volts = volts(0.7497).to(0.7803).unchecked("LMR16006, 0.765 V at FB; the 2 % are a guess");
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
        let (x, most, reference) = (deck.inner("x"), deck.inner("most"), Self::FEEDBACK.mid());
        deck.element(
            'B',
            format!(
                "0 {x} I = v({on}) > 1.2 && v({vin}) > 4 ? max(-1m, min(1m, 1m*({reference}-v({fb})))) : -10m*v({x})"
            ),
        );
        deck.capacitor(&x, "0", farads(20e-9));
        let clip = deck.model("D(is=1n n=0.1)");
        deck.element('D', format!("{x} {most} {clip}"));
        deck.element('V', format!("{most} 0 1.0"));
        deck.element('D', format!("0 {x} {clip}"));
        let current = format!("max(0, min(1.2, v({x}) + 6*({reference}-v({fb}))))");
        deck.element('B', format!("0 {sw} I = {current}"));
        deck.element('B', format!("{vin} 0 I = v({vin}) > 4 ? {current}*max(v({sw}),0)/v({vin})/0.85 : 0"));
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
    pub const TAKES: Volts = volts(3.0).to(3.6).unchecked("ESP32-C3-WROOM-02, supply voltage");
    pub const DRAWS: Amps = amps(0.35).unchecked("ESP32-C3-WROOM-02, peak while it sends");
    pub const ADC: Volts = volts(0.0).to(2.5).unchecked("ESP32-C3, ADC range at 12 dB");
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
    /// A mark by which the machine finds the board.
    Fiducial(()) { "FID", "Fiducial:Fiducial_1mm_Mask2mm" }
}
