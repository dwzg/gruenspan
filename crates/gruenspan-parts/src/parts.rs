//! What one can buy.
use gruenspan::prelude::*;
use std::f64::consts::TAU;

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
    (X7R, $at:literal) => {
        concat!("Yageo X7R, for CC0805KRX7R9BB104, ", $at)
    };
    (RVT, $at:literal) => {
        concat!("RVT series, LCSC C51018397, ", $at)
    };
    (SWPA, $at:literal) => {
        concat!("Sunlord SWPA series, 1 April 2019, ", $at)
    };
    (AO3400, $at:literal) => {
        concat!("AOS AO3400A, Rev 3, December 2011, ", $at)
    };
    (AO3401, $at:literal) => {
        concat!("AOS AO3401A, Rev 3.1, December 2023, ", $at)
    };
    (DMP6023, $at:literal) => {
        concat!("Diodes DMP6023LE, DS37199 Rev. 3 - 2, ", $at)
    };
    (IRLML0060, $at:literal) => {
        concat!("Infineon IRLML0060TRPbF, 20 December 2016, ", $at)
    };
    (SS34, $at:literal) => {
        concat!("MDD SS32 thru SS3200, Rev. 2024A5, ", $at)
    };
    (AP2112, $at:literal) => {
        concat!("Diodes AP2112, DS39724 Rev. 2 - 2, ", $at)
    };
    (RT9080, $at:literal) => {
        concat!("Richtek RT9080, DS9080-05, June 2017, ", $at)
    };
    (LED, $at:literal) => {
        concat!("NCD0805R1, LCSC C84256, ", $at)
    };
}
pub(crate) use sheet;

const R0805: &str = "Resistor_SMD:R_0805_2012Metric";
const C0805: &str = "Capacitor_SMD:C_0805_2012Metric";
const C1206: &str = "Capacitor_SMD:C_1206_3216Metric";
const SOT23_5: &str = "Package_TO_SOT_SMD:SOT-23-5";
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
        // (and 50 milliohm, which are nothing here)
        let source = sheet!(R0805, "page 7: 1 % after 1000 h with the most voltage, on for 1.5 h of each 2");
        Resistor { ohms: ohms(value).tol(0.01).drifts(0.01, Life { hours: 1000.0, at: 70.0, cooler: None, source }) }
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
    fn limits(&self, _: &TwoPins) -> Vec<Limit> {
        vec![Limit::Heat(Self::HEAT)]
    }
    fn roles(&self, pins: &TwoPins) -> Vec<Role> {
        vec![Role::Resists(pins.a, pins.b, self.ohms)]
    }
    simulated!();
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(pins.a), &deck.net(pins.b), self.ohms);
    }
}

/// With less voltage than in the test it lasts longer still. That is left out, as the makers of these say neither.
const CERAMIC: Life = Life {
    hours: 1000.0,
    at: 125.0,
    cooler: Some(Cooler {
        twice: 8.0,
        most: f64::INFINITY,
        source: "Murata, FAQ \"Are there any methods for estimating the lifetime of a capacitor?\": an example, and it depends on the ceramic",
    }),
    source: sheet!(X7R, "page 25: 15 %, and 20 % where much is in little room, with 1.5 or 2 times its voltage"),
};

const ELECTROLYTIC: Life = Life {
    hours: 2000.0,
    at: 105.0,
    cooler: Some(Cooler {
        twice: 10.0,
        most: 15.0,
        source: "Chemi-Con, FAQ \"Lifetime of Aluminum Electrolytic Capacitors\", equation 8 and 3-3",
    }),
    source: sheet!(RVT, "page 1: with its voltage, 30 % of what it holds, and three times the losses"),
};

/// Tan of the angle of an electrolytic capacitor's losses at 120 Hz, at most.
const LOSES: f64 = 0.14;

/// Ceramic, or electrolytic with plus at `a`.
#[derive(Clone, Debug)]
pub struct Capacitor {
    pub farads: Farads,
    pub stands: Volts,
    pub footprint: &'static str,
    /// As it is printed, and as the supplier's numbers are found by.
    pub value: String,
    /// Quick enough for what switches: a ceramic one.
    pub quick: bool,
    /// What it has in series with itself.
    pub loses: Option<Ohms>,
}

impl Capacitor {
    /// 0805 where nothing else is said.
    pub fn ceramic(farads_: f64, stands: f64) -> Self {
        Capacitor {
            farads: farads(farads_).tol(0.2).drifts(0.2, CERAMIC),
            stands: volts(-stands).to(stands),
            footprint: C0805,
            value: format!("{} {stands}V", short(farads_)),
            quick: true,
            loses: None,
        }
    }

    pub fn size_1206(self) -> Self {
        Capacitor { footprint: C1206, ..self }
    }

    /// 100 nF, 50 V: the one beside every supply pin.
    pub fn small() -> Self {
        Capacitor { value: "100n".into(), ..Self::ceramic(100e-9, 50.0) }
    }

    /// For 35 V or more, 6.3 mm wide and 5.4 high where nothing else is said.
    pub fn electrolytic(farads_: f64, stands: f64) -> Self {
        let footprint = "Capacitor_SMD:CP_Elec_6.3x5.4";
        // at 120 Hz. With what is quicker it loses less, and nobody says how much
        let ohms = ohms(1e-3).to(LOSES / (TAU * 120.0 * farads_)).source(sheet!(RVT, "page 1: tan 0.14 from 35 V up"));
        Capacitor {
            stands: volts(0.0).to(stands),
            footprint,
            quick: false,
            farads: farads(farads_).tol(0.2).drifts(0.3, ELECTROLYTIC),
            loses: Some(ohms.drifts(2.0, ELECTROLYTIC)),
            ..Self::ceramic(farads_, stands)
        }
    }

    /// As wide, and 7.7 mm high: room for 47 uF at 63 V.
    pub fn size_6x8(self) -> Self {
        Capacitor { footprint: "Capacitor_SMD:CP_Elec_6.3x7.7", ..self }
    }

    /// 10 mm wide and 10.5 high: 47 uF at 100 V.
    pub fn size_10x11(self) -> Self {
        Capacitor { footprint: "Capacitor_SMD:CP_Elec_10x10.5", ..self }
    }

    const STOCK: Stock = &[
        ("100n", "C49678", "CC0805KRX7R9BB104"),
        ("100n 100V", "C28233", "CL21B104KCFNNNE"),
        ("1u 50V", "C28323", "CL21B105KBFNNNE"),
        ("2.2u 100V", "C577211", "CC1206KKX7R0BB225"),
        ("10u 25V", "C3039694", "CL21B106KAYQNNE"),
        ("22u 63V", "C51018397", "RVT63V22M6X5"),
        ("47u 63V", "C47023121", "RVT63V47M6X8"),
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
    fn roles(&self, pins: &TwoPins) -> Vec<Role> {
        if self.quick { vec![Role::Decouples(pins.a, pins.b, self.farads)] } else { vec![] }
    }
    simulated!();
}

impl Spice<TwoPins> for Capacitor {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        let (a, b) = (deck.net(pins.a), deck.net(pins.b));
        let Some(ohms) = self.loses else { return deck.capacitor(&a, &b, self.farads) };
        let inner = deck.inner("foil");
        deck.capacitor(&a, &inner, self.farads);
        deck.resistor(&inner, &b, ohms);
    }
}

/// Sunlord SWPA5040S, 22 uH.
pub struct Coil22u;

impl Coil22u {
    /// How it ages is said of another coil of the same series.
    pub const INDUCTANCE: Henries = henries(17.6e-6).to(26.4e-6).source(sheet!(SWPA, "page 12")).drifts(
        0.1,
        Life {
            hours: 1000.0,
            at: 85.0,
            cooler: None,
            source: "Sunlord SWPA3015S221MT, SWPA0705260037 Rev. 07, 7.12: 10 % with the current it is made for",
        },
    );
    pub const RESISTANCE: Ohms = ohms(0.129).to(0.168).source(sheet!(SWPA, "page 12"));
    /// Where it has lost some 30 % of its inductance.
    pub const SATURATES: Amps = amps(1.6).source(sheet!(SWPA, "pages 12 and 20"));
}

impl Part for Coil22u {
    type Pins = TwoPins;
    sold_as!("L", "Inductor_SMD:L_Sunlord_SWPA5040S", "22u", "C68434", "SWPA5040S220MT");
    fn limits(&self, pins: &TwoPins) -> Vec<Limit> {
        vec![Limit::Peak(pins.a, Self::SATURATES.either_way())]
    }
    fn roles(&self, pins: &TwoPins) -> Vec<Role> {
        vec![Role::Chokes(pins.a, pins.b, Self::INDUCTANCE)]
    }
    simulated!();
}

impl Spice<TwoPins> for Coil22u {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        let inner = deck.inner("coil");
        deck.inductor(&deck.net(pins.a), &inner, Self::INDUCTANCE);
        deck.resistor(&inner, &deck.net(pins.b), Self::RESISTANCE);
    }
}

/// Half a wave of 60 Hz: so long is the surge by which diodes are sold.
const HALF_WAVE: Seconds = seconds(8.3e-3);

/// A diode of any kind, by its model and by what it stands.
macro_rules! diodes {
    ($($(#[$doc:meta])* $name:ident { $prefix:literal, $footprint:literal, $value:literal, $lcsc:literal, $mpn:literal,
        blocks $blocks:expr, limits $limits:expr, model $model:expr })*) => {$(
        $(#[$doc])*
        pub struct $name;

        impl Part for $name {
            type Pins = DiodePins;
            sold_as!($prefix, $footprint, $value, $lcsc, $mpn);
            fn ratings(&self, pins: &DiodePins) -> Vec<Rating> {
                let blocks: Option<Volts> = $blocks;
                blocks.map(|v| Rating { from: pins.cathode, to: pins.anode, volts: v.up_to() }).into_iter().collect()
            }
            fn limits(&self, pins: &DiodePins) -> Vec<Limit> {
                let limits: fn(Pin) -> Vec<Limit> = $limits;
                limits(pins.anode)
            }
            fn roles(&self, pins: &DiodePins) -> Vec<Role> {
                vec![Role::Rectifies(pins.anode, pins.cathode)]
            }
            simulated!();
        }

        impl Spice<DiodePins> for $name {
            fn spice(&self, pins: &DiodePins, deck: &mut Deck) {
                let model: fn(&mut Deck) -> String = $model;
                let model = model(deck);
                let model = deck.model(&model);
                deck.element('D', format!("{} {} {model}", deck.net(pins.anode), deck.net(pins.cathode)));
            }
        }
    )*};
}

/// So many volts at 5 mA, and so many ohms more or less from there.
fn zener(deck: &mut Deck, clamps: Volts, ohms: Ohms) -> String {
    format!("D(is=1n n=1.8 bv={} ibv=5m rs={} cjo=80p)", deck.pick(clamps), deck.pick(ohms))
}

diodes! {
    /// 1 A, 1000 V, slow.
    M7 { "D", "Diode_SMD:D_SMA", "M7", "C95872", "M7",
        blocks Some(volts(1000.0).source(sheet!(M7, "page 1"))),
        limits |a| vec![
            Limit::Steady(a, M7::CARRIES.up_to()),
            Limit::Surge(a, amps(30.0).source(sheet!(M7, "page 1")), HALF_WAVE),
        ],
        model |_| "D(is=1n n=1.8 rs=0.05 cjo=15p)".into() }
    /// Small and fast.
    Diode4148 { "D", "Diode_SMD:D_SOD-123", "1N4148W", "C81598", "1N4148W",
        blocks Some(volts(75.0).source(sheet!(D4148, "page 1"))),
        limits |a| vec![
            Limit::Steady(a, amps(0.15).source(sheet!(D4148, "page 1")).up_to()),
            Limit::Peak(a, amps(1.0).source(sheet!(D4148, "page 1, for 1 ms")).up_to()),
            Limit::Heat(watts(0.4).source(sheet!(D4148, "page 1"))),
        ],
        model |_| "D(is=1n n=1.8 rs=0.05 cjo=2p)".into() }
    /// 100 V, 1 A, with little leakage when hot.
    SchottkyPmeg10010 { "D", "Diode_SMD:Nexperia_CFP3_SOD-123W", "PMEG10010ELR", "C179426", "PMEG10010ELRX",
        blocks Some(volts(100.0).source(sheet!(PMEG10010, "page 2, table 5"))),
        limits |a| vec![
            Limit::Steady(a, amps(1.0).source(sheet!(PMEG10010, "page 2, table 5")).up_to()),
            Limit::Surge(a, amps(50.0).source(sheet!(PMEG10010, "page 2, table 5")), HALF_WAVE),
        ],
        model |_| "D(is=1u n=1.05 rs=0.08 cjo=80p)".into() }
    /// 40 V, 3 A, and leaks when hot.
    SchottkySs34 { "D", "Diode_SMD:D_SMA", "SS34", "C8678", "SS34",
        blocks Some(volts(40.0).source(sheet!(SS34, "page 1"))),
        limits |a| vec![
            Limit::Steady(a, amps(3.0).source(sheet!(SS34, "page 1")).up_to()),
            Limit::Surge(a, amps(80.0).source(sheet!(SS34, "page 1")), HALF_WAVE),
        ],
        model |_| "D(is=1u n=1.02 rs=0.04 cjo=300p)".into() }
    /// 12 V at 5 mA.
    Zener12 { "D", "Diode_SMD:D_SOD-323", "BZT52C12S", "C14643", "BZT52C12S",
        blocks None,
        limits |_| vec![Limit::Heat(watts(0.2).source(sheet!(BZT52, "page 1")))],
        model |d| zener(d, Zener12::CLAMPS, ohms(5.0).to(25.0)) }
    RedLed { "D", "LED_SMD:LED_0805_2012Metric", "red", "C84256", "NCD0805R1",
        blocks Some(volts(5.0).source(sheet!(LED, "page 1"))),
        limits |a| vec![Limit::Steady(a, amps(0.025).source(sheet!(LED, "page 1")).up_to())],
        model |_| "D(is=1e-18 n=2 rs=2)".into() }
}

/// 5.6 V at 5 mA. LCSC's number for it has not been looked up.
pub struct Zener5v6;

impl Zener5v6 {
    /// At 5 mA and 25 degrees.
    pub const CLAMPS: Volts = volts(5.2).to(6.0).source(sheet!(BZT52, "page 2"));
}

impl Part for Zener5v6 {
    type Pins = DiodePins;
    fn prefix(&self) -> &str {
        "D"
    }
    fn footprint(&self) -> &str {
        "Diode_SMD:D_SOD-323"
    }
    fn value(&self) -> String {
        "BZT52C5V6S".into()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        vec![("MPN", "BZT52C5V6S")]
    }
    fn limits(&self, _: &DiodePins) -> Vec<Limit> {
        vec![Limit::Heat(watts(0.2).source(sheet!(BZT52, "page 1")))]
    }
    simulated!();
}

impl Spice<DiodePins> for Zener5v6 {
    fn spice(&self, pins: &DiodePins, deck: &mut Deck) {
        // below 5 mA it is soft, unlike one of 12 V: 40 ohm at 5 mA and 400 at 1 mA, at most (page 2)
        let (clamps, soft) = (deck.pick(Self::CLAMPS), deck.pick(ohms(10.0).to(40.0)) * 5e-3 / 0.02585);
        let model = deck.model(format!("D(is=1n n=1.8 bv={clamps} ibv=5m nbv={soft} rs=2 cjo=80p)"));
        deck.element('D', format!("{} {} {model}", deck.net(pins.anode), deck.net(pins.cathode)));
    }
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

/// Stops surges: 1.5 kW for a millisecond. Littelfuse's SMCJ series, by the voltage that it passes.
#[derive(Clone, Copy, Debug)]
pub struct Tvs {
    name: &'static str,
    lcsc: Option<&'static str>,
    pub passes: Volts,
    /// Where it begins, with 1 mA.
    pub breaks: Volts,
    /// The most it leaves, with the most it takes.
    pub leaves: Volts,
    pub takes: Amps,
    /// The same either way round: for a line that may be negative.
    pub both_ways: bool,
}

/// name, passes, breaks from, to, leaves, takes
macro_rules! smcj {
    ($($name:ident $both:literal $lcsc:expr, $passes:literal $from:literal $to:literal $leaves:literal $takes:literal;)*) => {$(
        pub const $name: Tvs = Tvs {
            name: stringify!($name),
            lcsc: $lcsc,
            passes: if $both { volts(-$passes).to($passes) } else { volts(0.0).to($passes) }.source(sheet!(SMCJ, "page 2")),
            breaks: volts($from).to($to).source(sheet!(SMCJ, "page 2")),
            leaves: volts($leaves).source(sheet!(SMCJ, "page 2")),
            takes: amps($takes).source(sheet!(SMCJ, "page 2")),
            both_ways: $both,
        };
    )*};
}

impl Tvs {
    smcj! {
        SMCJ18A false None, 18.0 20.0 22.1 29.2 51.4;
        SMCJ24A false None, 24.0 26.7 29.5 38.9 38.6;
        SMCJ26A false None, 26.0 28.9 31.9 42.1 35.7;
        SMCJ30A false Some("C224048"), 30.0 33.3 36.8 48.4 31.0;
        SMCJ33A false None, 33.0 36.7 40.6 53.3 28.2;
        SMCJ36A false None, 36.0 40.0 44.2 58.1 25.9;
        SMCJ18CA true None, 18.0 20.0 22.1 29.2 51.4;
        SMCJ24CA true None, 24.0 26.7 29.5 38.9 38.6;
        SMCJ26CA true None, 26.0 28.9 31.9 42.1 35.7;
        SMCJ30CA true None, 30.0 33.3 36.8 48.4 31.0;
        SMCJ33CA true None, 33.0 36.7 40.6 53.3 28.2;
        SMCJ36CA true None, 36.0 40.0 44.2 58.1 25.9;
    }

    pub const SMCJ40A: Tvs = Tvs::by_st("SMCJ40A", 40.0, 44.4, 46.7, 64.5, 24.0);
    pub const SMCJ48A: Tvs = Tvs::by_st("SMCJ48A", 48.0, 53.3, 56.1, 77.4, 20.0);
    pub const SMCJ58A: Tvs = Tvs::by_st("SMCJ58A", 58.0, 64.4, 67.8, 93.6, 16.0);

    /// ST's sheet has where it begins at the least and typically: at the most it is taken to be as far from that on the other side.
    const fn by_st(name: &'static str, passes: f64, least: f64, typical: f64, leaves: f64, takes: f64) -> Tvs {
        const SHEET: &str = "STMicroelectronics SMCJ, DS1284 Rev 11, page 3";
        Tvs {
            name,
            lcsc: None,
            passes: volts(0.0).to(passes).source(SHEET),
            breaks: volts(least).to(2.0 * typical - least).source(SHEET),
            leaves: volts(leaves).source(SHEET),
            takes: amps(takes).source(SHEET),
            both_ways: false,
        }
    }

    /// From where it begins to the most it leaves.
    pub fn clamps(&self) -> Volts {
        self.breaks.with(self.leaves)
    }
}

const ST: &str = "STMicroelectronics SMCJ, DS1284 Rev 11, page 4, figure 4";

impl Part for Tvs {
    type Pins = TvsPins;
    fn prefix(&self) -> &str {
        "D"
    }
    fn footprint(&self) -> &str {
        "Diode_SMD:D_SMC"
    }
    fn value(&self) -> String {
        self.name.into()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        match self.lcsc {
            Some(number) => vec![("LCSC", number), ("MPN", "SMCJ30A (Littelfuse)")],
            None => vec![("MPN", self.name)],
        }
    }
    fn ratings(&self, _: &TvsPins) -> Vec<Rating> {
        vec![] // it may see more than it passes for a moment: that is what it is for
    }
    fn limits(&self, pins: &TvsPins) -> Vec<Limit> {
        // forwards one that works one way is a diode: 200 A for 8.3 ms, page 1
        let back = if self.both_ways { self.takes.hi } else { 200.0 };
        vec![
            Limit::Peak(pins.cathode, amps(-back).to(self.takes.hi).source(sheet!(SMCJ, "pages 1 and 2"))),
            Limit::Pulse(watts(1500.0).source(sheet!(SMCJ, "page 1")), seconds(1e-3)),
            // longer ones by ST's sheet for the same series: page 4, figure 4, which ends at 100 ms
            Limit::Pulse(watts(480.0).source(ST), seconds(10e-3)),
            Limit::Pulse(watts(100.0).source(ST), seconds(0.1)),
            Limit::Pulse(watts(39.0).unchecked("ST's figure 4, drawn on from 100 ms"), seconds(0.4)),
            // 75 K/W to the air: 1 W makes it 75 degrees hotter
            Limit::Heat(watts(1.0).source(sheet!(SMCJ, "page 1, 75 C/W to the air around it"))),
        ]
    }
    simulated!();
}

impl Spice<TvsPins> for Tvs {
    fn spice(&self, pins: &TvsPins, deck: &mut Deck) {
        let (a, k) = (deck.net(pins.anode), deck.net(pins.cathode));
        let rs = (self.leaves.hi - self.breaks.hi) / self.takes.hi;
        let bv = deck.pick(self.breaks);
        // both ways round it is two of them, and the one that conducts forwards has its share: 0.64 V with 1 mA
        let (bv, rs) = if self.both_ways { (bv - 0.64, rs / 2.0) } else { (bv, rs) };
        let model = deck.model(format!("D(is=1n n=1.8 bv={bv} ibv=1m rs={rs:e} cjo=1n)"));
        if self.both_ways {
            let middle = deck.inner("middle");
            deck.element('D', format!("{middle} {k} {model}"));
            deck.element('D', format!("{middle} {a} {model}"));
        } else {
            deck.element('D', format!("{a} {k} {model}"));
        }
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
    fn limits(&self, pins: &NpnPins) -> Vec<Limit> {
        vec![
            Limit::Steady(pins.collector, amps(0.5).source(sheet!(MMBTA06, "page 1")).up_to()),
            Limit::Heat(watts(0.225).source(sheet!(MMBTA06, "page 1"))),
        ]
    }
    simulated!();
}

impl Spice<NpnPins> for Mmbta06 {
    fn spice(&self, pins: &NpnPins, deck: &mut Deck) {
        let model = deck.model("NPN(is=1e-14 bf=100 rb=10 rc=0.5 cjc=6p cje=12p)");
        let (c, b, e) = (deck.net(pins.collector), deck.net(pins.base), deck.net(pins.emitter));
        deck.element('Q', format!("{c} {b} {e} {model}"));
    }
}

pins! { pub struct NmosPins { gate: Input "G" [1], source: Passive "S" [2], drain: Passive "D" [3] } }
pins! { pub struct PowerFetPins { gate: Input "G" [1], drain: Passive "D" [2, 4], source: Passive "S" [3] } }

/// What is known of a MOSFET, as if it were N-channel: a P-channel one has all voltages and currents the other way round.
#[derive(Clone, Copy, Debug)]
pub struct Fet {
    pub stands: Volts,
    pub gate: Volts,
    pub threshold: Volts,
    /// While on, with so many volts at the gate: from the typical to the most.
    pub on: Ohms,
    pub on_at: Volts,
    pub carries: Amps,
    /// For a moment.
    pub peak: Option<Amps>,
    pub heat: Watts,
    /// In all from the gate, from gate to drain, and in all from the drain.
    pub farads: [f64; 3],
}

impl Fet {
    fn ratings(&self, p_channel: bool, gate: Pin, source: Pin, drain: Pin) -> Vec<Rating> {
        let (high, low) = if p_channel { (source, drain) } else { (drain, source) };
        let stands = self.stands.with(volts(-1.0).like(self.stands)); // its body diode conducts the other way
        vec![
            Rating { from: gate, to: source, volts: self.gate.either_way() },
            Rating { from: high, to: low, volts: stands },
        ]
    }

    fn limits(&self, drain: Pin) -> Vec<Limit> {
        let peak = self.peak.map(|i| Limit::Peak(drain, i.either_way()));
        let good = [Limit::Steady(drain, self.carries.either_way()), Limit::Heat(self.heat)];
        good.into_iter().chain(peak).collect()
    }

    /// Half of what is left while it is on is a resistor, the other half the channel, so that it comes out right at `on_at`
    /// whatever the threshold.
    fn spice(&self, p_channel: bool, [g, s, d]: [String; 3], deck: &mut Deck) {
        let (threshold, on) = (deck.pick(self.threshold), deck.pick(self.on));
        let gain = 2.0 / on / (self.on_at.mid() - threshold);
        let (kind, vto) = if p_channel { ("PMOS", -threshold) } else { ("NMOS", threshold) };
        let inner = deck.inner("channel");
        let model = deck.model(format!("{kind}(level=1 vto={vto} kp={gain:e})"));
        deck.element('M', format!("{inner} {g} {s} {s} {model}"));
        deck.element('R', format!("{d} {inner} {:e}", on / 2.0));
        let [ciss, crss, coss] = self.farads;
        deck.element('C', format!("{g} {s} {:e}", ciss - crss));
        deck.element('C', format!("{g} {d} {crss:e}"));
        let body = deck.model(format!("D(is=1n n=1.5 rs=0.02 cjo={:e})", coss - crss));
        deck.element('D', if p_channel { format!("{d} {s} {body}") } else { format!("{s} {d} {body}") });
    }
}

macro_rules! fets {
    ($($(#[$doc:meta])* $name:ident($pins:ty) $p_channel:literal
        { $footprint:expr, $value:literal, [$($field:literal $number:literal),+], $fet:expr })*) => {$(
        $(#[$doc])*
        pub struct $name;

        impl $name {
            pub const FET: Fet = $fet;
        }

        impl Part for $name {
            type Pins = $pins;
            fn prefix(&self) -> &str {
                "Q"
            }
            fn footprint(&self) -> &str {
                $footprint
            }
            fn value(&self) -> String {
                $value.into()
            }
            fn fields(&self) -> Vec<(&str, &str)> {
                vec![$(($field, $number)),+]
            }
            fn ratings(&self, p: &$pins) -> Vec<Rating> {
                Self::FET.ratings($p_channel, p.gate, p.source, p.drain)
            }
            fn limits(&self, p: &$pins) -> Vec<Limit> {
                Self::FET.limits(p.drain)
            }
            simulated!();
        }

        impl Spice<$pins> for $name {
            fn spice(&self, p: &$pins, deck: &mut Deck) {
                let nets = [p.gate, p.source, p.drain].map(|p| deck.net(p));
                Self::FET.spice($p_channel, nets, deck);
            }
        }
    )*};
}

fets! {
    /// N-channel, 60 V, for signals.
    Nmos2n7002(NmosPins) false { SOT23, "2N7002", ["LCSC" "C8545", "MPN" "2N7002"], Fet {
        stands: volts(60.0).source(sheet!(N7002, "page 1")),
        gate: volts(20.0).source(sheet!(N7002, "page 1")),
        threshold: Nmos2n7002::THRESHOLD,
        on: ohms(1.1).to(7.0).source(sheet!(N7002, "page 2")),
        on_at: volts(5.0),
        carries: amps(0.115).source(sheet!(N7002, "page 1")),
        peak: None,
        heat: watts(0.225).source(sheet!(N7002, "page 1")),
        farads: [50e-12, 5e-12, 25e-12], // page 2
    } }
    /// N-channel, 30 V, on with 2.5 V at the gate.
    NmosAo3400a(NmosPins) false { SOT23, "AO3400A", ["LCSC" "C20917", "MPN" "AO3400A"], Fet {
        stands: volts(30.0).source(sheet!(AO3400, "page 1")),
        gate: volts(12.0).source(sheet!(AO3400, "page 1")),
        threshold: volts(0.65).to(1.45).source(sheet!(AO3400, "page 2")),
        on: ohms(0.024).to(0.048).source(sheet!(AO3400, "page 2")),
        on_at: volts(2.5),
        carries: amps(4.7).source(sheet!(AO3400, "page 1, at 70 degrees")),
        peak: Some(amps(30.0).source(sheet!(AO3400, "page 1"))),
        heat: watts(0.9).source(sheet!(AO3400, "page 1, at 70 degrees")),
        farads: [630e-12, 50e-12, 75e-12], // page 2
    } }
    /// N-channel, 60 V, on with 4.5 V at the gate. Of less its datasheet says nothing.
    NmosIrlml0060(NmosPins) false { SOT23, "IRLML0060", ["MPN" "IRLML0060TRPBF"], Fet {
        stands: volts(60.0).source(sheet!(IRLML0060, "page 1")),
        gate: volts(16.0).source(sheet!(IRLML0060, "page 1")),
        threshold: volts(1.0).to(2.5).source(sheet!(IRLML0060, "page 2")),
        on: ohms(0.098).to(0.116).source(sheet!(IRLML0060, "page 2")),
        on_at: volts(4.5),
        carries: amps(2.1).source(sheet!(IRLML0060, "page 1, at 70 degrees")),
        peak: Some(amps(11.0).source(sheet!(IRLML0060, "page 1"))),
        heat: watts(0.8).source(sheet!(IRLML0060, "page 1, at 70 degrees")),
        farads: [290e-12, 21e-12, 37e-12], // page 2
    } }
    /// P-channel, 30 V, on with 2.5 V at the gate.
    PmosAo3401a(NmosPins) true { SOT23, "AO3401A", ["LCSC" "C15127", "MPN" "AO3401A"], Fet {
        stands: volts(30.0).source(sheet!(AO3401, "page 1")),
        gate: volts(12.0).source(sheet!(AO3401, "page 1")),
        threshold: volts(0.5).to(1.3).source(sheet!(AO3401, "page 2")),
        on: ohms(0.060).to(0.085).source(sheet!(AO3401, "page 2")),
        on_at: volts(2.5),
        carries: amps(3.2).source(sheet!(AO3401, "page 1, at 70 degrees")),
        peak: Some(amps(27.0).source(sheet!(AO3401, "page 1"))),
        heat: watts(0.9).source(sheet!(AO3401, "page 1, at 70 degrees")),
        farads: [645e-12, 55e-12, 80e-12], // page 2
    } }
    /// P-channel, 60 V, SOT-223, on with 4.5 V at the gate.
    PmosDmp6023le(PowerFetPins) true { "Package_TO_SOT_SMD:SOT-223-3_TabPin2", "DMP6023LE", ["MPN" "DMP6023LE-13"], Fet {
        stands: volts(60.0).source(sheet!(DMP6023, "page 2")),
        gate: volts(20.0).source(sheet!(DMP6023, "page 2")),
        threshold: volts(1.0).to(3.0).source(sheet!(DMP6023, "page 2")),
        on: ohms(0.025).to(0.035).source(sheet!(DMP6023, "page 2")),
        on_at: volts(4.5),
        carries: amps(5.6).source(sheet!(DMP6023, "page 2, at 70 degrees")),
        peak: Some(amps(50.0).source(sheet!(DMP6023, "page 2, for 10 us"))),
        heat: watts(1.3).source(sheet!(DMP6023, "page 2, at 70 degrees")),
        farads: [2569e-12, 143e-12, 179e-12], // page 2
    } }
}

impl Nmos2n7002 {
    /// At 25 degrees. The datasheet does not say how it moves with heat.
    pub const THRESHOLD: Volts = volts(1.0).to(2.5).source(sheet!(N7002, "page 2"));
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
    /// How it answers when FB is off: so many amperes for each volt, and so many more for each second that it stays so. Read off figure 11 on page 15: 5 V on 10 uF sink by
    /// 75 mV while the load goes up by 0.5 A in 85 us, and come back with a time constant of 34 us.
    pub const ANSWERS: (f64, f64) = (16.0, 480e3);
}

impl Part for Lmr16006x {
    type Pins = Lmr16006Pins;
    sold_as!("U", "Package_TO_SOT_SMD:TSOT-23-6", "LMR16006XDDCR", "C87080", "LMR16006XDDCR");
    fn ratings(&self, pins: &Lmr16006Pins) -> Vec<Rating> {
        let stands = volts(-0.3).to(65.0).source(sheet!(LMR16006, "page 4, 7.1"));
        vec![Rating { from: pins.vin, to: pins.gnd, volts: stands }]
    }
    fn limits(&self, pins: &Lmr16006Pins) -> Vec<Limit> {
        vec![Limit::Steady(pins.sw, amps(-Self::GIVES.hi).to(0.0).like(Self::GIVES))]
    }
    fn needs(&self, p: &Lmr16006Pins) -> Vec<(Need, &'static str)> {
        let (coil, behind) = (henries(15e-6), farads(4.7e-6));
        vec![
            (Need::Decoupled(p.vin, p.gnd, farads(1e-6)), sheet!(LMR16006, "page 13, 9.2.2.5: 1 to 10 uF, ceramic")),
            (Need::Decoupled(p.cb, p.sw, farads(100e-9)), sheet!(LMR16006, "page 14, 9.2.2.6")),
            (Need::Rectifier(p.gnd, p.sw), sheet!(LMR16006, "page 3: connect SW to coil, diode and Cboot")),
            // (for 3.3 V out of 16 with a ripple of 40 % of 0.6 A it comes to 15.6 uH: the next smaller usual size)
            (
                Need::Choke(p.sw, coil, p.gnd, behind),
                sheet!(LMR16006, "page 12, equation 1, and page 13: 4.7 to 100 uF"),
            ),
        ]
    }
    simulated!();
}

/// Averaged, without the switching: a current into the coil that keeps FB where it belongs, and the power it takes.
impl Spice<Lmr16006Pins> for Lmr16006x {
    fn spice(&self, pins: &Lmr16006Pins, deck: &mut Deck) {
        let [vin, sw, fb, on] = [pins.vin, pins.sw, pins.fb, pins.shutdown].map(|p| deck.net(p));
        let (x, most, soft) = (deck.inner("x"), deck.inner("most"), deck.inner("soft"));
        // The real one comes at 4 V and goes at 3.55 (page 5, 7.5, and page 6, figure 6). This one gives the less the nearer it is to
        // that: a hard step makes it come and go without end behind a long lead, and that is hard to solve
        let awake = format!("(v({on}) > 1.2 ? max(0, min(1, (v({vin})-3.55)/0.45)) : 0)");
        // the soft start: 1 V on 1 uF after `STARTS`
        let (up, full) = (1e-6 / Self::STARTS, format!("max(0, min(1, (1.05-v({soft}))/0.05))"));
        deck.element('B', format!("0 {soft} I = {awake}*{up:e}*{full} - (1-{awake})*10m*v({soft})"));
        deck.capacitor(&soft, "0", farads(1e-6));
        // left open, its own current pulls it up (page 5: 1 to 4 uA; page 11, 8.3.4)
        deck.element('B', format!("0 {on} I = 1u*max(0, min(1, v({vin})-v({on})))"));
        let feedback = deck.pick(Self::FEEDBACK);
        let wrong = format!("({feedback}*min(1, v({soft}))-v({fb}))");
        deck.element('B', format!("0 {x} I = {awake}*max(-1m, min(1m, 1m*{wrong})) - (1-{awake})*10m*v({x})"));
        let (at_once, later) = Self::ANSWERS;
        deck.capacitor(&x, "0", farads(1e-3 / later));
        let clip = deck.model("D(is=1n n=0.1)");
        deck.element('D', format!("{x} {most} {clip}"));
        deck.element('V', format!("{most} 0 1.0"));
        deck.element('D', format!("0 {x} {clip}"));
        let current = {
            // it cannot give more than it has: 0.9 ohm, at most 96 % of the time (page 5, 7.5 and 7.6)
            let left = format!("(0.96*v({vin})-v({sw}))/0.9");
            format!("{awake}*max(0, min(min(1.2, {left}), v({x}) + {at_once}*{wrong}))")
        };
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
    pub struct LdoPins {
        input: PowerIn "VIN" [1], gnd: PowerIn "GND" [2], enable: Input "EN" [3], nc: NoConnect "NC" [4],
        out: PowerOut "VOUT" [5],
    }
}

/// A linear regulator that needs little more than it gives, with an input that turns it on.
#[derive(Clone, Copy, Debug)]
pub struct Ldo {
    name: &'static str,
    fields: [(&'static str, &'static str); 2],
    pub gives: Volts,
    /// It works with this much at its input, and stands the other for a moment.
    pub takes: Volts,
    pub stands: Volts,
    pub carries: Amps,
    /// Out of input less output, at its lowest: in proportion to the current.
    pub least: Ohms,
    /// For itself.
    pub draws: Amps,
    /// Over this it is on for certain, up to that off.
    pub on: Volts,
    pub off: Volts,
    pub heat: Watts,
    /// What it still gives into a short.
    pub folds: Amps,
    /// It turns itself off when its chip has so many degrees.
    pub trips: f64,
    /// At its input and at its output.
    pub wants: Farads,
}

impl Ldo {
    /// 3.3 V, 55 uA for itself. An own resistor of 3 M holds EN low.
    pub const AP2112K_33: Ldo = Ldo {
        name: "AP2112K-3.3",
        fields: [("LCSC", "C51118"), ("MPN", "AP2112K-3.3TRG1")],
        gives: volts(3.2175).to(3.3825).source(sheet!(AP2112, "page 8: 1.5 %, and 1 % for the load")),
        takes: volts(2.5).to(6.0).source(sheet!(AP2112, "page 3")),
        stands: volts(-0.3).to(6.5).source(sheet!(AP2112, "page 3")),
        carries: amps(0.6).source(sheet!(AP2112, "page 8")),
        least: ohms(0.417).to(0.667).source(sheet!(AP2112, "page 8: 250 to 400 mV at 600 mA")),
        draws: amps(55e-6).to(80e-6).source(sheet!(AP2112, "page 8")),
        on: volts(1.5).source(sheet!(AP2112, "page 8")),
        off: volts(0.4).source(sheet!(AP2112, "page 8")),
        heat: watts(0.43).source(sheet!(AP2112, "page 3: 184 C/W, 80 K hotter than what is around it")),
        folds: amps(0.05).source(sheet!(AP2112, "page 8, typical")),
        trips: 160.0, // page 8, typical
        wants: farads(1e-6).source(sheet!(AP2112, "page 8")),
    };
    /// 3.3 V, 2 uA for itself.
    pub const RT9080_33: Ldo = Ldo {
        name: "RT9080-33GJ5",
        fields: [("LCSC", "C841192"), ("MPN", "RT9080-33GJ5")],
        gives: volts(3.201).to(3.366).source(sheet!(RT9080, "pages 4 and 5: 2 %, and 1 % less with the load")),
        takes: volts(1.2).to(5.5).source(sheet!(RT9080, "page 4")),
        stands: volts(-0.3).to(6.5).source(sheet!(RT9080, "page 4")),
        carries: amps(0.6).source(sheet!(RT9080, "page 5")),
        least: ohms(0.517).to(0.883).source(sheet!(RT9080, "page 4: 0.31 to 0.53 V at 600 mA")),
        draws: amps(2e-6).to(4e-6).source(sheet!(RT9080, "page 4")),
        on: volts(0.9).source(sheet!(RT9080, "page 5")),
        off: volts(0.4).source(sheet!(RT9080, "page 5")),
        heat: watts(0.35).source(sheet!(RT9080, "page 4: 231 C/W, 80 K hotter than what is around it")),
        folds: amps(0.6).unchecked("Richtek RT9080, DS9080-09, page 14: \"around 0.6 A\""),
        trips: 150.0, // DS9080-09, page 7, typical
        wants: farads(1e-6).source(sheet!(RT9080, "page 5")),
    };
}

impl Part for Ldo {
    type Pins = LdoPins;
    fn prefix(&self) -> &str {
        "U"
    }
    fn footprint(&self) -> &str {
        SOT23_5
    }
    fn value(&self) -> String {
        self.name.into()
    }
    fn fields(&self) -> Vec<(&str, &str)> {
        self.fields.to_vec()
    }
    fn ratings(&self, pins: &LdoPins) -> Vec<Rating> {
        [pins.input, pins.enable].map(|p| Rating { from: p, to: pins.gnd, volts: self.stands }).into()
    }
    fn limits(&self, pins: &LdoPins) -> Vec<Limit> {
        let out = amps(-self.carries.hi).to(0.0).like(self.carries);
        vec![Limit::Steady(pins.out, out), Limit::Heat(self.heat)]
    }
    simulated!();
}

/// A current from input to output that keeps the voltage where it belongs: not more than the input leaves room for, and up to
/// twice what it carries for good, less the lower its output is pulled. Datasheets say little of how it limits. Nothing flows backwards.
///
/// When its chip gets too hot it gives less, as much as it does in its mean when it turns itself off and on. A real one takes seconds to get there, and here it is a tenth of one.
impl Spice<LdoPins> for Ldo {
    fn spice(&self, pins: &LdoPins, deck: &mut Deck) {
        let [vin, en, out, gnd] = [pins.input, pins.enable, pins.out, pins.gnd].map(|p| deck.net(p));
        let (gives, least, draws) = (deck.pick(self.gives), deck.pick(self.least), deck.pick(self.draws));
        let middle = (self.on.mid() + self.off.mid()) / 2.0;
        let on = format!("max(0, min(1, (v({en})-v({gnd})-{middle})/0.1+0.5))");
        let wanted = format!("min(({gives}-v({out})+v({gnd}))/0.02, (v({vin})-v({out}))/{least})");
        let folds = deck.pick(self.folds);
        let most = format!("({folds}+{}*max(0, min(1, (v({out})-v({gnd}))/{gives})))", 2.0 * self.carries.hi - folds);
        // its warmth over what is around it, in kelvin: 80 are what `heat` makes of it
        let (warm, per_watt) = (deck.inner("warm"), 80.0 / self.heat.hi);
        let gives_way = format!("max(0, min(1, ({}-v({warm}))/5+0.5))", self.trips - 25.0);
        let flows = format!("{on}*{gives_way}*max(0, min({most}, {wanted}))");
        deck.element('B', format!("{vin} {out} I = {flows}"));
        deck.element('B', format!("0 {warm} I = {per_watt}*({flows})*max(0, v({vin})-v({out}))"));
        deck.element('R', format!("{warm} 0 1"));
        deck.element('C', format!("{warm} 0 0.1"));
        deck.element('B', format!("{vin} {gnd} I = {on}*{draws}*max(0, min(1, v({vin})-v({gnd})))"));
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

    /// Its weak resistors, up or down. The datasheet gives 45 k as typical and no limits.
    pub const PULLS: Ohms =
        ohms(31.5e3).to(58.5e3).unchecked("45 k typical, ESP32-C3-WROOM-02, v1.7, page 21, table 6-3; 30 % is a guess");

    /// Its ADC takes 100,000 samples a second at most (ESP32-C3 series datasheet, v2.5, page 57, table 5-5).
    pub const SAMPLES: f64 = 1e-5;

    /// The number of the pin that is on a net. If there are more, `node` has to be the one that is meant.
    pub fn gpio(c: &Circuit, ic: &Placed<Self>, node: impl Into<Node>) -> Result<u8, String> {
        let node = node.into();
        let on = c.pin_of(ic, node).map_or_else(|| c.pins_on(ic, node), |p| vec![p]);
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
    fn ratings(&self, pins: &Esp32C3Pins) -> Vec<Rating> {
        let stands = volts(-0.3).to(3.6).source(sheet!(WROOM02, "page 21, table 6-1"));
        vec![Rating { from: pins.v33, to: pins.gnd, volts: stands }]
    }
    fn needs(&self, p: &Esp32C3Pins) -> Vec<(Need, &'static str)> {
        let small = sheet!(WROOM02, "page 33, peripheral schematics: C2");
        vec![
            (Need::Decoupled(p.v33, p.gnd, farads(10e-6)), sheet!(WROOM02, "page 33, peripheral schematics: C1")),
            (Need::Decoupled(p.v33, p.gnd, farads(100e-9)), small),
        ]
    }
    simulated!();
}

/// 70 mA, and pins that only listen: what they say is for the test bench. They leak 50 nA at most (v1.7, page 21, table 6-3), here to
/// ground, and IO9 has a weak pull-up of its own, 45 k.
impl Spice<Esp32C3Pins> for Esp32C3 {
    fn spice(&self, p: &Esp32C3Pins, deck: &mut Deck) {
        let (v33, gnd) = (deck.net(p.v33), deck.net(p.gnd));
        deck.resistor(&v33, &gnd, ohms(47.0));
        let pins = [p.en, p.io0, p.io1, p.io2, p.io3, p.io4, p.io5, p.io6, p.io7, p.io8, p.io9, p.io10, p.io18, p.io19];
        for pin in pins.into_iter().chain([p.io20, p.io21]) {
            deck.resistor(&deck.net(pin), &gnd, ohms(66e6));
        }
        deck.resistor(&v33, &deck.net(p.io9), ohms(45e3));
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
    /// Of these, for itself.
    pub const IDLES: Amps = amps(0.006).source(sheet!(HVD233, "page 7, 8.6: ICC, no load"));
    /// Its outputs into a short: so much the right way round, and so much backwards. A battery at the bus does not feed its supply.
    pub const SHORTED: Amps = amps(0.25).source(sheet!(HVD233, "page 7, 8.6: IOS"));
    pub const BACKWARDS: Amps = amps(0.001).source(sheet!(HVD233, "page 7, 8.6: IOS, CANH at 12 V and CANL at -7 V"));
    /// What each line has to ground, and the two to each other: when nobody says a word, only this brings them back together, and the bus's two ends.
    pub const LEANS: Ohms = ohms(20e3).to(50e3).source(sheet!(HVD233, "page 8, 8.7: RIN"));
    pub const TIES: Ohms = ohms(40e3).to(100e3).source(sheet!(HVD233, "page 8, 8.7: RID"));
    pub const HOLDS: Farads = farads(40e-12).source(sheet!(HVD233, "page 8, 8.7: CI, typical"));
    pub const HOLDS_BETWEEN: Farads = farads(20e-12).source(sheet!(HVD233, "page 8, 8.7: CID, typical"));
}

impl Part for Sn65hvd233 {
    type Pins = Sn65hvd233Pins;
    sold_as!("U", "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm", "SN65HVD233", "C61643", "SN65HVD233DR");
    fn ratings(&self, pins: &Sn65hvd233Pins) -> Vec<Rating> {
        [pins.canh, pins.canl].map(|line| Rating { from: line, to: pins.gnd, volts: Self::STANDS }).into()
    }
    fn needs(&self, p: &Sn65hvd233Pins) -> Vec<(Need, &'static str)> {
        vec![
            (Need::Decoupled(p.vcc, p.gnd, farads(100e-9)), sheet!(HVD233, "page 28, 12")),
            // (with 0.75 of its supply there it only listens)
            (Need::Tied(p.slope, p.gnd, ohms(100e3)), sheet!(HVD233, "pages 21 and 25: 0 to 100 k from RS to ground")),
        ]
    }
    simulated!();
}

/// Two resistors that give 2 V between the lines with 60 ohm, or 2.3 V behind some 35 k on both. Slope and delay are left out. Without a supply it leaves
/// the bus alone, says the datasheet, and of its output R it says nothing: here that lets go too.
impl Spice<Sn65hvd233Pins> for Sn65hvd233 {
    fn spice(&self, pins: &Sn65hvd233Pins, deck: &mut Deck) {
        let [d, vcc, r, high, low, gnd] =
            [pins.d, pins.vcc, pins.r, pins.canh, pins.canl, pins.gnd].map(|p| deck.net(p));
        deck.resistor(&vcc, &d, ohms(1e5));
        // slopes and no steps: one that says a word as soon as its supply suffices, and takes it away by that, has no solution
        let slope = |x: String| format!("max(0, min(1, {x}))");
        // all of it from its own ground: with that pin off it has no supply either
        let supply = format!("(v({vcc})-v({gnd}))");
        let says = format!("{}*{}", slope(format!("({supply}-2.4)/0.2")), slope(format!("(1.45-v({d})+v({gnd}))/0.1")));
        let leans = deck.pick(Self::LEANS);
        let rests = |node: &str| format!("(1-{says})*(v({node})-v({gnd})-0.7*{supply})/{leans:e}");
        deck.resistor(&vcc, &gnd, ohms(3.3 / Self::IDLES.mid()));
        deck.resistor(&high, &low, Self::TIES);
        deck.capacitor(&high, &low, Self::HOLDS_BETWEEN);
        deck.capacitor(&high, &gnd, Self::HOLDS);
        deck.capacitor(&low, &gnd, Self::HOLDS);
        // what it says comes out of its supply
        let (most, back) = (Self::SHORTED.mid(), Self::BACKWARDS.mid());
        deck.element('B', format!("{high} {vcc} I = {says}*max(-{most}, min({back}, (v({high})-v({vcc}))/19.5))"));
        deck.element('B', format!("{high} {gnd} I = {}", rests(&high)));
        deck.element(
            'B',
            format!("{low} {gnd} I = {says}*max(-{back}, min({most}, (v({low})-v({gnd}))/19.5)) + {}", rests(&low)),
        );
        let hears = slope(format!("(0.77-(v({high})-v({low})))/0.04"));
        let on = slope(format!("({supply}-1.5)/0.5"));
        deck.element('B', format!("{r} {gnd} I = {on}*(v({r})-v({gnd})-{supply}*{hears})/50"));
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
    fn limits(&self, pins: &BusGuardPins) -> Vec<Limit> {
        let takes = amps(8.0).source(sheet!(NUP2105, "page 2, for 8/20 us")).either_way();
        let of = |line| [Limit::Across(line, pins.gnd, Self::PASSES), Limit::Peak(line, takes)];
        [of(pins.one), of(pins.two)].concat()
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
    /// A hole for an M3 screw.
    MountingHole(()) { "H", "MountingHole:MountingHole_3.2mm_M3" }
    /// A mark by which the machine finds the board.
    Fiducial(()) { "FID", "Fiducial:Fiducial_1mm_Mask2mm" }
}

/// Two pads that a drop of solder joins. With its name.
pub struct SolderJumper(pub &'static str);

impl Part for SolderJumper {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "JP"
    }
    fn footprint(&self) -> &str {
        "Jumper:SolderJumper-2_P1.3mm_Open_RoundedPad1.0x1.5mm"
    }
    fn value(&self) -> String {
        self.0.into()
    }
    fn sets(&self, pins: &TwoPins) -> Vec<(Pin, Pin)> {
        vec![(pins.a, pins.b)]
    }
    simulated!();
}

impl Spice<TwoPins> for SolderJumper {
    fn spice(&self, _: &TwoPins, _: &mut Deck) {}
}

/// Screw terminals, 5 mm apart. With the name.
macro_rules! terminals {
    ($($name:ident $pins:ident $footprint:literal { $($pin:ident $pad:literal),+ })*) => {$(
        pins! { pub struct $pins { $($pin: Passive "" [$pad]),+ } }

        bare! {
            #[doc = "Screw terminals, 5 mm apart. With its name."]
            $name($pins) { "J", $footprint }
        }
    )*};
}

terminals! {
    Terminals2 Terminals2Pins "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-2_1x02_P5.00mm_Horizontal" { p1 1, p2 2 }
    Terminals3 Terminals3Pins "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-3_1x03_P5.00mm_Horizontal" { p1 1, p2 2, p3 3 }
    Terminals4 Terminals4Pins "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-4_1x04_P5.00mm_Horizontal" { p1 1, p2 2, p3 3, p4 4 }
    Terminals5 Terminals5Pins "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-5_1x05_P5.00mm_Horizontal"
        { p1 1, p2 2, p3 3, p4 4, p5 5 }
    Terminals6 Terminals6Pins "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-6_1x06_P5.00mm_Horizontal"
        { p1 1, p2 2, p3 3, p4 4, p5 5, p6 6 }
}
