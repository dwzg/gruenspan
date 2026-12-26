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
    /// How much ripple it stands, in its mean, at 120 Hz.
    pub ripple: Option<Amps>,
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
            ripple: None,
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
        let ripple = Self::RIPPLES.iter().find(|r| (r.0 * 1e-6 / farads_ - 1.0).abs() < 1e-6 && r.1 == stands);
        // at 120 Hz. With what is quicker it loses less, and nobody says how much
        let ohms = ohms(1e-3).to(LOSES / (TAU * 120.0 * farads_)).source(sheet!(RVT, "page 1: tan 0.14 from 35 V up"));
        Capacitor {
            stands: volts(0.0).to(stands),
            footprint,
            quick: false,
            farads: farads(farads_).tol(0.2).drifts(0.3, ELECTROLYTIC),
            loses: Some(ohms.drifts(2.0, ELECTROLYTIC)),
            ripple: ripple.map(|r| amps(r.2).source(sheet!(RVT, "page 6"))),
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

    /// (microfarads, volts, amps): of those that are in stock.
    const RIPPLES: &[(f64, f64, f64)] = &[(22.0, 63.0, 0.028), (47.0, 63.0, 0.063)];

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
    fn limits(&self, _: &TwoPins) -> Vec<Limit> {
        // what its ripple makes of heat in the most that it has in series
        let heat =
            self.ripple.zip(self.loses).map(|(i, r)| watts(i.hi * i.hi * r.hi).source(sheet!(RVT, "pages 1 and 6")));
        heat.map(Limit::Heat).into_iter().collect()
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
        // it leaks 0.01 of what it holds in each second, at the most
        let leaks =
            gruenspan::ohms(100.0 / self.farads.mid()).to(1e9).source(sheet!(RVT, "page 1: 0.01 CV after two minutes"));
        deck.resistor(&a, &b, leaks);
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
    /// For good: then it is 40 K hotter than what is around it.
    pub const CARRIES: Amps = amps(1.5).source(sheet!(SWPA, "pages 12 and 20"));
}

impl Part for Coil22u {
    type Pins = TwoPins;
    sold_as!("L", "Inductor_SMD:L_Sunlord_SWPA5040S", "22u", "C68434", "SWPA5040S220MT");
    fn limits(&self, pins: &TwoPins) -> Vec<Limit> {
        vec![Limit::Peak(pins.a, Self::SATURATES.either_way()), Limit::Steady(pins.a, Self::CARRIES.either_way())]
    }
    fn roles(&self, pins: &TwoPins) -> Vec<Role> {
        vec![Role::Chokes(pins.a, pins.b, Self::INDUCTANCE)]
    }
    simulated!();
}

impl Spice<TwoPins> for Coil22u {
    fn spice(&self, pins: &TwoPins, deck: &mut Deck) {
        let (a, core, inner) = (deck.net(pins.a), deck.inner("core"), deck.inner("coil"));
        deck.inductor(&a, &core, Self::INDUCTANCE);
        let linear = deck.element('V', format!("{core} {inner} 0"));
        // Beside it flows what a core that is full lets through: with `SATURATES`, or with the typical 1.8 A, a bit more current takes 30 % less voltage. How it goes on from
        // there is read off the curves of its sisters (page 24), which fall steeply
        let full = deck.pick(Self::SATURATES.with(amps(1.8))) / (1.0 + 3.0 / 35.0);
        deck.element('B', format!("{a} {inner} I = i({linear})*{:e}*i({linear})^4", 3.0 / 35.0 / full.powi(4)));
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
                let limits: fn(Pin, Pin) -> Vec<Limit> = $limits;
                limits(pins.cathode, pins.anode)
            }
            fn roles(&self, pins: &DiodePins) -> Vec<Role> {
                vec![Role::Rectifies(pins.anode, pins.cathode)]
            }
            simulated!();
        }

        impl Spice<DiodePins> for $name {
            fn spice(&self, pins: &DiodePins, deck: &mut Deck) {
                let model: fn(&mut Deck, &str, &str) = $model;
                let (a, k) = (deck.net(pins.anode), deck.net(pins.cathode));
                model(deck, &a, &k);
            }
        }
    )*};
}

/// One diode from `a` to `k`, by its model.
fn diode(deck: &mut Deck, a: &str, k: &str, model: &str) {
    let model = deck.model(model);
    deck.element('D', format!("{a} {k} {model}"));
}

/// Something that is on or off and stays so: on once `what` has come up to `on`, off once it is down to `off`. Returns the net that is at 1 V while it is on. It takes some `long` seconds to
/// change its mind, as a simulator does not like what jumps.
fn stays(deck: &mut Deck, name: &str, what: &str, [off, on]: [f64; 2], long: f64) -> String {
    let net = deck.inner(name);
    // what it is adds to what it sees, so that it falls to one side
    let goes = format!("max(0, min(1, ({what}-{on:e}+{:e}*v({net}))/{:e}))", 1.1 * (on - off), 0.1 * (on - off));
    deck.element('B', format!("0 {net} I = 1u*({goes}-v({net}))/{long:e}"));
    deck.capacitor(&net, "0", farads(1e-6));
    net
}

/// It stops a voltage from `k` to `a`: so many volts with so many amps, and from there on so many ohms.
struct Stop {
    volts: f64,
    with: f64,
    ohms: f64,
    /// So much later for each kelvin that it has made itself hotter, in parts of the voltage.
    later: f64,
}

/// What stops a voltage, one way or both ways, and does so later when it is hot. Its heat runs off over stages of (kelvin per watt, seconds).
fn stops(deck: &mut Deck, a: &str, k: &str, stop: Stop, both: bool, stages: &[(f64, f64)]) {
    // A bend without a corner, half a tenth of a volt wide, that goes over into a straight line
    const WIDE: f64 = 0.05;
    let shift = WIDE * ((stop.with * stop.ohms / WIDE).exp() - 1.0).ln();
    // the heat goes through all stages, one after the other: the first end of the first is as hot as all of it
    let hot = |n: usize| if n == stages.len() { "0".into() } else { deck.inner(&format!("hot{n}")) };
    let nets: Vec<String> = (0..=stages.len()).map(hot).collect();
    let bv = format!("{:e}*(1+{:e}*v({}))", stop.volts, stop.later, nets[0]);
    let flows = |from: &str, to: &str| {
        // ln(1+exp(x)), and so that nothing large has to go into exp: ngspice does not go beyond exp(228) and does not say so
        let x = format!("((v({from})-v({to})-{bv}+{shift:e})/{WIDE})");
        format!("{:e}*(max({x},0)+ln(1+exp(-abs({x}))))", WIDE / stop.ohms)
    };
    let mut all = flows(k, a);
    if both {
        all = format!("({all}-{})", flows(a, k));
    }
    let way = deck.inner("stops");
    deck.element('B', format!("{k} {way} I = {all}"));
    let meter = deck.element('V', format!("{way} {a} 0"));
    deck.element('B', format!("0 {} I = abs((v({k})-v({a}))*i({meter}))", nets[0]));
    for ((ohms, long), ends) in stages.iter().zip(nets.windows(2)) {
        deck.element('R', format!("{} {} {ohms:e}", ends[0], ends[1]));
        deck.element('C', format!("{} {} {:e}", ends[0], ends[1], long / ohms));
    }
}

diodes! {
    /// 1 A, 1000 V, slow.
    M7 { "D", "Diode_SMD:D_SMA", "M7", "C95872", "M7",
        blocks Some(volts(1000.0).source(sheet!(M7, "page 1"))),
        limits |_, a| vec![
            Limit::Steady(a, M7::CARRIES.up_to()),
            Limit::Surge(a, amps(30.0).source(sheet!(M7, "page 1")), HALF_WAVE),
            // 16 A ten times and 9 A a hundred times, at 60 Hz: the same heat in one half sine as long as all of that
            Limit::Surge(a, amps(11.3).source(sheet!(M7, "page 2, figure 5")), seconds(0.167)),
            Limit::Surge(a, amps(6.4).source(sheet!(M7, "page 2, figure 5")), seconds(1.67)),
        ],
        model |d, a, k| diode(d, a, k, "D(is=1n n=1.8 rs=0.05 cjo=15p)") }
    /// Small and fast.
    Diode4148 { "D", "Diode_SMD:D_SOD-123", "1N4148W", "C81598", "1N4148W",
        blocks Some(volts(100.0).source(sheet!(D4148, "page 1, VRM"))),
        limits |k, a| vec![
            Limit::Across(k, a, volts(75.0).source(sheet!(D4148, "page 1, VR")).up_to()),
            Limit::Steady(a, amps(0.15).source(sheet!(D4148, "page 1")).up_to()),
            Limit::Peak(a, amps(4.0).source(sheet!(D4148, "page 1, for 1 us")).up_to()),
            // 1 A for 1 ms and 0.5 A for 1 s, all the time as much: a half sine as long is as hot with 1.41 times that
            Limit::Surge(a, amps(1.41).source(sheet!(D4148, "page 1")), seconds(1e-3)),
            Limit::Surge(a, amps(0.707).source(sheet!(D4148, "page 1")), seconds(1.0)),
            Limit::Heat(watts(0.4).source(sheet!(D4148, "page 1"))),
        ],
        // 0.71 V at 1 mA, 1.03 at 100 mA and 1.5 at 0.43 A: page 2, forward characteristics
        model |d, a, k| diode(d, a, k, "D(is=0.1n n=1.7 rs=1.2 cjo=2p)") }
    /// 100 V, 1 A, with little leakage when hot.
    SchottkyPmeg10010 { "D", "Diode_SMD:Nexperia_CFP3_SOD-123W", "PMEG10010ELR", "C179426", "PMEG10010ELRX",
        blocks Some(volts(100.0).source(sheet!(PMEG10010, "page 2, table 5"))),
        limits |_, a| vec![
            Limit::Steady(a, amps(1.4).source(sheet!(PMEG10010, "page 2, table 5: direct current")).up_to()),
            Limit::Surge(a, amps(50.0).source(sheet!(PMEG10010, "page 2, table 5")), HALF_WAVE),
            Limit::Heat(watts(0.68).source(sheet!(PMEG10010, "page 2, table 5, on FR4 with the usual pads"))),
        ],
        // Two side by side: 0.36 V at 1 mA, 0.50 at 0.1 A, 0.71 at 1 A, 0.80 at 3 A and 0.89 at 10 A, against 0.35, 0.505, 0.71, 0.82 and 0.96 by table 7 and figure 4. By the table it may be
        // 60 mV more
        model |d, a, k| {
            let more = d.pick(volts(0.0).to(0.06).source(sheet!(PMEG10010, "page 5, table 7")));
            let less = (-more / (1.05 * 0.02585)).exp();
            diode(d, a, k, &format!("D(is={:e} n=1.05 rs=0.2 cjo=80p)", 2e-9 * less));
            diode(d, a, k, &format!("D(is={:e} n=1.05 rs=0.008)", 5e-13 * less));
            d.element('R', format!("{a} {k} 2.5e9")); // 40 nA at 100 V
        } }
    /// 40 V, 3 A, and leaks when hot.
    SchottkySs34 { "D", "Diode_SMD:D_SMA", "SS34", "C8678", "SS34",
        blocks Some(volts(40.0).source(sheet!(SS34, "page 1"))),
        limits |_, a| vec![
            Limit::Steady(a, amps(3.0).source(sheet!(SS34, "page 1")).up_to()),
            Limit::Surge(a, amps(80.0).source(sheet!(SS34, "page 1")), HALF_WAVE),
        ],
        model |d, a, k| diode(d, a, k, "D(is=1u n=1.02 rs=0.04 cjo=300p)") }
    /// 12 V at 5 mA.
    Zener12 { "D", "Diode_SMD:D_SOD-323", "BZT52C12S", "C14643", "BZT52C12S",
        blocks None,
        limits |_, _| vec![Limit::Heat(watts(0.2).source(sheet!(BZT52, "page 1")))],
        model |d, a, k| {
            let per_kelvin = d.pick(volts(6e-3).to(10e-3).source(sheet!(BZT52, "page 2")));
            let (volts, ohms) = (d.pick(Zener12::CLAMPS), d.pick(ohms(5.0).to(25.0)));
            // 625 K/W (page 1). How long it takes nobody says: a second is a guess, for some 2 mg of it
            stops(d, a, k, Stop { volts, with: 5e-3, ohms, later: per_kelvin / volts }, false, &[(625.0, 1.0)]);
            diode(d, a, k, "D(is=1n n=1.8 rs=0.5 cjo=80p)");
        } }
    RedLed { "D", "LED_SMD:LED_0805_2012Metric", "red", "C84256", "NCD0805R1",
        blocks Some(volts(5.0).source(sheet!(LED, "page 1"))),
        limits |_, a| vec![
            Limit::Steady(a, amps(0.025).source(sheet!(LED, "page 1")).up_to()),
            Limit::Peak(a, amps(0.05).source(sheet!(LED, "page 1, for 0.1 ms")).up_to()),
        ],
        model |d, a, k| {
            // so many volts at 20 mA, 40 mV of them in its resistance
            let drops = d.pick(volts(1.5).to(2.6).source(sheet!(LED, "page 1")));
            diode(d, a, k, &format!("D(is={:e} n=2 rs=2)", 0.02 * (-(drops - 0.04) / 0.0517).exp()));
        } }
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
        vec![] // it may see more than it passes for a moment: that is what it is for. For good: see its limits
    }
    fn limits(&self, pins: &TvsPins) -> Vec<Limit> {
        // forwards one that works one way is a diode: 200 A for 8.3 ms, page 1
        let back = if self.both_ways { self.takes.hi } else { 200.0 };
        // what it takes at the most is said for a pulse of 1 ms. Of a shorter one it takes more: 11 kW for 10 us
        let short = 11e3 / self.leaves.hi;
        let back = if self.both_ways { short } else { back };
        // what it stands off: the most that may lie at it for good
        let passes = if self.both_ways { self.passes.either_way() } else { self.passes.up_to() };
        vec![
            Limit::Across(pins.cathode, pins.anode, passes),
            Limit::Peak(pins.cathode, amps(-back).to(short).source(sheet!(SMCJ, "page 1, and page 3, figure 2"))),
            Limit::Pulse(watts(4000.0).source(sheet!(SMCJ, "page 3, figure 2")), seconds(1e-4)),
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

/// How its heat runs off: 0.1 K/W after 1 ms, 1.5 after 0.1 s, 3.2 after 0.4 s and 75 in the end. (kelvin per watt, seconds)
const COOLS: [(f64, f64); 5] = [(0.08, 0.5e-3), (0.12, 8e-3), (1.4, 0.12), (5.0, 1.0), (68.4, 30.0)];

/// Littelfuse's sheet, page 1: it breaks 0.1 % later for each kelvin; and page 4, figure 6.
impl Spice<TvsPins> for Tvs {
    fn spice(&self, pins: &TvsPins, deck: &mut Deck) {
        let (a, k) = (deck.net(pins.anode), deck.net(pins.cathode));
        let rs = (self.leaves.hi - self.breaks.hi) / self.takes.hi;
        let bv = deck.pick(self.breaks);
        stops(deck, &a, &k, Stop { volts: bv, with: 1e-3, ohms: rs, later: 1e-3 }, self.both_ways, &COOLS);
        if self.both_ways {
            deck.capacitor(&a, &k, farads(0.5e-9));
        } else {
            // what is in series with its breakdown is not there forwards: 3.5 V at 100 A at the most (page 1)
            diode(deck, &a, &k, "D(is=1n n=1.4 rs=0.025 cjo=1n)");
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
        let back = volts(4.0).source(sheet!(MMBTA06, "page 1")).up_to();
        vec![
            Rating { from: pins.collector, to: pins.emitter, volts: stands },
            Rating { from: pins.emitter, to: pins.base, volts: back },
        ]
    }
    fn limits(&self, pins: &NpnPins) -> Vec<Limit> {
        vec![
            Limit::Steady(pins.collector, amps(0.5).source(sheet!(MMBTA06, "page 1")).up_to()),
            Limit::Heat(watts(0.225).source(sheet!(MMBTA06, "page 1"))),
            // where it stands the least, with 80 V. With less it is more
            Limit::Peak(pins.collector, amps(1.0).source(sheet!(MMBTA06, "page 4, figure 11")).up_to()),
            Limit::Pulse(watts(8.0).source(sheet!(MMBTA06, "page 4, figure 11")), seconds(1e-3)),
            Limit::Pulse(watts(4.4).source(sheet!(MMBTA06, "page 4, figure 11")), seconds(10e-3)),
            Limit::Pulse(watts(2.0).source(sheet!(MMBTA06, "page 4, figure 11")), seconds(0.1)),
        ]
    }
    simulated!();
}

/// How much it amplifies: from the least, 100 times at 10 and at 100 mA (page 2), and 30 at 500 mA, to what is typical, 260 times at 10 mA, 150 at 100 mA, 26 at 500 mA (page 3, figure 5). What it holds in its base
/// makes it turn off 1 us late with 15 mA (figure 4), and what its junctions hold is in figure 3.
impl Spice<NpnPins> for Mmbta06 {
    fn spice(&self, pins: &NpnPins, deck: &mut Deck) {
        let much = deck.pick(ratio(0.0).to(1.0));
        let (bf, ikf, nk) = (135.0 + 145.0 * much, 0.5 - 0.3 * much, 0.7 - 0.05 * much);
        let model =
            deck.model(format!("NPN(is=1e-14 bf={bf} ikf={ikf} nk={nk} rb=10 rc=0.5 cjc=9p cje=70p tf=0.7n tr=700n)"));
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
    /// With so many amperes it is at its threshold, where somebody has looked it up.
    pub begins: Option<f64>,
    /// While on, with so many volts at the gate: from the typical to the most.
    pub on: Ohms,
    pub on_at: Volts,
    pub carries: Amps,
    /// For a moment.
    pub peak: Option<Amps>,
    pub heat: Watts,
    /// In all from the gate, from gate to drain, and in all from the drain.
    pub farads: [f64; 3],
    /// What its body diode drops with a current, where somebody has looked it up.
    pub body: Option<(Volts, f64)>,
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
        // at its threshold a little flows already: the channel of the model, where nothing does, lies so much lower
        let ohmic = self.begins.unwrap_or(0.0) * on;
        let threshold =
            threshold - (ohmic + (ohmic * ohmic + 4.0 * ohmic * (self.on_at.mid() - threshold)).sqrt()) / 2.0;
        let gain = 2.0 / on / (self.on_at.mid() - threshold);
        let (kind, vto) = if p_channel { ("PMOS", -threshold) } else { ("NMOS", threshold) };
        let inner = deck.inner("channel");
        let model = deck.model(format!("{kind}(level=1 vto={vto} kp={gain:e})"));
        deck.element('M', format!("{inner} {g} {s} {s} {model}"));
        deck.element('R', format!("{d} {inner} {:e}", on / 2.0));
        let [ciss, crss, coss] = self.farads;
        deck.element('C', format!("{g} {s} {:e}", ciss - crss));
        deck.element('C', format!("{g} {d} {crss:e}"));
        let is = self.body.map_or(1e-9, |(drops, amps)| amps * (-deck.pick(drops) / (1.5 * 0.02585)).exp());
        let body = deck.model(format!("D(is={is:e} n=1.5 rs=0.02 cjo={:e})", coss - crss));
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
        begins: Some(250e-6), // page 2
        on: ohms(1.1).to(7.0).source(sheet!(N7002, "page 2")),
        on_at: volts(5.0),
        carries: amps(0.115).source(sheet!(N7002, "page 1")),
        peak: None,
        heat: watts(0.225).source(sheet!(N7002, "page 1")),
        farads: [50e-12, 5e-12, 25e-12], // page 2
        body: Some((volts(0.55).to(1.2).source(sheet!(N7002, "page 2")), 0.115)),
    } }
    /// N-channel, 30 V, on with 2.5 V at the gate.
    NmosAo3400a(NmosPins) false { SOT23, "AO3400A", ["LCSC" "C20917", "MPN" "AO3400A"], Fet {
        stands: volts(30.0).source(sheet!(AO3400, "page 1")),
        gate: volts(12.0).source(sheet!(AO3400, "page 1")),
        threshold: volts(0.65).to(1.45).source(sheet!(AO3400, "page 2")),
        begins: None,
        on: ohms(0.024).to(0.048).source(sheet!(AO3400, "page 2")),
        on_at: volts(2.5),
        carries: amps(4.7).source(sheet!(AO3400, "page 1, at 70 degrees")),
        peak: Some(amps(30.0).source(sheet!(AO3400, "page 1"))),
        heat: watts(0.9).source(sheet!(AO3400, "page 1, at 70 degrees")),
        farads: [630e-12, 50e-12, 75e-12], // page 2
        body: None,
    } }
    /// N-channel, 60 V, on with 4.5 V at the gate. Of less its datasheet says nothing.
    NmosIrlml0060(NmosPins) false { SOT23, "IRLML0060", ["MPN" "IRLML0060TRPBF"], Fet {
        stands: volts(60.0).source(sheet!(IRLML0060, "page 1")),
        gate: volts(16.0).source(sheet!(IRLML0060, "page 1")),
        threshold: volts(1.0).to(2.5).source(sheet!(IRLML0060, "page 2")),
        begins: None,
        on: ohms(0.098).to(0.116).source(sheet!(IRLML0060, "page 2")),
        on_at: volts(4.5),
        carries: amps(2.1).source(sheet!(IRLML0060, "page 1, at 70 degrees")),
        peak: Some(amps(11.0).source(sheet!(IRLML0060, "page 1"))),
        heat: watts(0.8).source(sheet!(IRLML0060, "page 1, at 70 degrees")),
        farads: [290e-12, 21e-12, 37e-12], // page 2
        body: None,
    } }
    /// P-channel, 30 V, on with 2.5 V at the gate.
    PmosAo3401a(NmosPins) true { SOT23, "AO3401A", ["LCSC" "C15127", "MPN" "AO3401A"], Fet {
        stands: volts(30.0).source(sheet!(AO3401, "page 1")),
        gate: volts(12.0).source(sheet!(AO3401, "page 1")),
        threshold: volts(0.5).to(1.3).source(sheet!(AO3401, "page 2")),
        begins: None,
        on: ohms(0.060).to(0.085).source(sheet!(AO3401, "page 2")),
        on_at: volts(2.5),
        carries: amps(3.2).source(sheet!(AO3401, "page 1, at 70 degrees")),
        peak: Some(amps(27.0).source(sheet!(AO3401, "page 1"))),
        heat: watts(0.9).source(sheet!(AO3401, "page 1, at 70 degrees")),
        farads: [645e-12, 55e-12, 80e-12], // page 2
        body: None,
    } }
    /// P-channel, 60 V, SOT-223, on with 4.5 V at the gate.
    PmosDmp6023le(PowerFetPins) true { "Package_TO_SOT_SMD:SOT-223-3_TabPin2", "DMP6023LE", ["MPN" "DMP6023LE-13"], Fet {
        stands: volts(60.0).source(sheet!(DMP6023, "page 2")),
        gate: volts(20.0).source(sheet!(DMP6023, "page 2")),
        threshold: volts(1.0).to(3.0).source(sheet!(DMP6023, "page 2")),
        begins: None,
        on: ohms(0.025).to(0.035).source(sheet!(DMP6023, "page 2")),
        on_at: volts(4.5),
        carries: amps(5.6).source(sheet!(DMP6023, "page 2, at 70 degrees")),
        peak: Some(amps(50.0).source(sheet!(DMP6023, "page 2, for 10 us"))),
        heat: watts(1.3).source(sheet!(DMP6023, "page 2, at 70 degrees")),
        farads: [2569e-12, 143e-12, 179e-12], // page 2
        body: None,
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
    /// At 23 degrees it pulls in with 9 V for certain, and lets go for certain only below 1.2. The other ends nobody says: they are guesses.
    const PULLS: Volts = volts(7.0).to(8.9).unchecked(
        "9 V: IM relay, 108-98001, page 1, coil code 06, and here 0.1 less, so that 9 V get there; 7 V is a guess",
    );
    const DROPS: Volts =
        volts(1.2).to(5.0).unchecked("1.2 V: IM relay, 108-98001, page 1, coil code 06; 5 V is a guess");
    /// At 85 degrees, with 1 A through each contact. (20 V without.)
    pub const MOST: Volts = volts(16.8).source(sheet!(IM, "page 1, curve of its operating range"));
    /// Through each contact, for good.
    pub const CARRIES: Amps = amps(2.0).source(sheet!(IM, "page 1, contact data: limiting continuous current"));
}

impl Part for RelayIm06 {
    type Pins = RelayPins;
    sold_as!("K", "Relay_SMD:Relay_2P2T_10x6mm_TE_IMxxG", "IM06GR", "C2153106", "IM06GR");
    fn limits(&self, pins: &RelayPins) -> Vec<Limit> {
        let carries = Self::CARRIES.either_way();
        vec![
            Limit::Steady(pins.com1, carries),
            Limit::Steady(pins.com2, carries),
            Limit::Across(pins.coil_plus, pins.coil_minus, Self::MOST.either_way()),
        ]
    }
    simulated!();
}

/// Page 1: it pulls in after 1 ms, 3 at the most, and with a diode at its coil it lets go after 3 ms, 5 at the most. That its contacts bounce for up to 5 ms is not here.
impl Spice<RelayPins> for RelayIm06 {
    fn spice(&self, pins: &RelayPins, deck: &mut Deck) {
        let (warm, end) = (deck.inner("warm"), deck.inner("end"));
        let coil = deck.pick(Self::COIL);
        deck.element('R', format!("{} {warm} {coil:e}", deck.net(pins.coil_plus)));
        deck.inductor(&warm, &end, henries(0.5)); // a guess: the datasheet has no inductance
        let current = deck.element('V', format!("{end} {} 0", deck.net(pins.coil_minus)));
        // it holds with much less than it takes to pull it in: in volts at its coil, warm or not
        let (pulls, drops) = (deck.pick(Self::PULLS), deck.pick(Self::DROPS));
        let pull = stays(deck, "pull", &format!("{coil:e}*i({current})"), [drops, pulls], 20e-6);
        let armature = deck.inner("armature");
        // the armature follows: on its way there and on its way back
        let (there, back) = (deck.pick(seconds(0.4e-3).to(2.3e-3)), deck.pick(seconds(3e-3).to(6e-3)));
        let way = format!("(v({pull})-v({armature}))");
        deck.element('B', format!("0 {armature} I = 1u*max(0,{way})/{there:e} + 1u*min(0,{way})/{back:e}"));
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
    /// How its output comes up: at first so many of its volts in a second, and at the end as if it had a time constant of so many seconds. After 2.3 ms it has three quarters, and all after some 6.
    pub const STARTS: (f64, f64) = (330.0, 1.7e-3); // page 16, read off figure 14
    /// The most its switch lets through, at any moment.
    pub const LIMITS: Amps = amps(1.2).to(1.7).source(sheet!(LMR16006, "page 5, 7.5: typical and most, at 12 V"));
    /// Where SHDN turns it on.
    pub const TURNS_ON: Volts = volts(1.05).to(1.38).source(sheet!(LMR16006, "page 5, 7.5"));
    /// How it answers when FB is off: so many amperes for each volt, and so many more for each second that it stays so. Read off figure 11 on page 15: 5 V on 10 uF sink by
    /// 75 mV while the load goes up by 0.5 A in 85 us, and come back with a time constant of 34 us.
    pub const ANSWERS: (f64, f64) = (16.0, 480e3);
}

impl Part for Lmr16006x {
    type Pins = Lmr16006Pins;
    sold_as!("U", "Package_TO_SOT_SMD:TSOT-23-6", "LMR16006XDDCR", "C87080", "LMR16006XDDCR");
    fn ratings(&self, pins: &Lmr16006Pins) -> Vec<Rating> {
        let stands = volts(-0.3).to(65.0).source(sheet!(LMR16006, "page 4, 7.1"));
        let little = volts(-0.3).to(7.0).source(sheet!(LMR16006, "page 4, 7.1"));
        vec![
            Rating { from: pins.vin, to: pins.gnd, volts: stands },
            Rating { from: pins.shutdown, to: pins.gnd, volts: stands },
            Rating { from: pins.fb, to: pins.gnd, volts: little },
            Rating { from: pins.cb, to: pins.sw, volts: little },
            // its diode conducts in each round: the -0.3 V of the table cannot be meant for that, and -2 V it stands for 30 ns
            Rating { from: pins.sw, to: pins.gnd, volts: volts(-2.0).to(65.0).source(sheet!(LMR16006, "page 4, 7.1")) },
        ]
    }
    fn limits(&self, pins: &Lmr16006Pins) -> Vec<Limit> {
        vec![
            Limit::Steady(pins.sw, amps(-Self::GIVES.hi).to(0.0).like(Self::GIVES)),
            Limit::Heat(
                watts(1.225).source(sheet!(LMR16006, "page 4, 7.1 and 7.4: 102 K/W, and 150 degrees at the most")),
            ),
        ]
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

/// Averaged, without the switching: a current into the coil that keeps FB where it belongs, and the power it takes. So its diode has nothing to do but once before each start. It does not turn itself off when it is too hot.
impl Spice<Lmr16006Pins> for Lmr16006x {
    fn spice(&self, pins: &Lmr16006Pins, deck: &mut Deck) {
        let [vin, sw, fb, on, cb] = [pins.vin, pins.sw, pins.fb, pins.shutdown, pins.cb].map(|p| deck.net(p));
        let (x, most, soft) = (deck.inner("x"), deck.inner("most"), deck.inner("soft"));
        let slope = |x: &str| format!("max(0, min(1, {x}))");
        // it comes at 3.48 V and goes at 3.17, typically (page 6, figure 6; page 5, 7.5 has 4 and 3 V as the ends)
        let live = stays(deck, "live", &format!("v({vin})"), [3.17, 3.48], 5e-6);
        let live = slope(&format!("(v({live})-0.4)/0.2"));
        // what is used more than once is a net of its own, so that it is worked out once
        let once = |deck: &mut Deck, name: &str, what: String| {
            let net = deck.inner(name);
            deck.element('B', format!("{net} 0 V = {what}"));
            format!("v({net})")
        };
        // left open, its own current pulls SHDN up: 1 uA, and 3 more once it is on (page 5, 7.5; page 11, 8.3.4)
        let told = slope(&format!("(v({on})-{})/0.02+0.5", deck.pick(Self::TURNS_ON)));
        deck.element('B', format!("0 {on} I = (1u+3u*{told})*max(0, min(1, v({vin})-v({on})))"));
        let dead = deck.inner("dead");
        let awake = once(deck, "awake", format!("{live}*{told}*max(0, 1-v({dead}))"));
        // A mean has no moment in which the switch opens and the coil's current wants to go on through the diode. So before each start there is one: within a few us 0.3 A are pulled out of SW and let
        // go. With the diode SW stays where it is. Without it the coil takes SW some volts below ground, for longer than the 30 ns for which it stands 2 V (page 4, 7.1), and then the chip is dead
        let kick = deck.inner("kick");
        deck.element('B', format!("0 {kick} I = {awake}*1m*(1.05-v({kick})) - (1-{awake})*10m*v({kick})"));
        deck.element('C', format!("{kick} 0 2n"));
        deck.element('B', format!("{sw} 0 I = {awake}*max(0, 1.2*v({kick})*(1-v({kick})))"));
        let gnd = deck.net(pins.gnd);
        let below = slope(&format!("(v({gnd})-v({sw})-1.9)/0.2"));
        deck.element('B', format!("0 {dead} I = 10m*{below}*(1-v({dead}))"));
        deck.element('C', format!("{dead} 0 1n"));
        // Its switch lives from the capacitor between CB and SW: with less than 3 V there it does not turn on (page 9, 8.3.2). What charges that, some 5 V, does so while SW is low, and here
        // at any time. As in each round it takes some charge from there, a bare pin will not do: here it wants to have put 0.2 uC into something
        let charge = deck.inner("charge");
        let fills = once(deck, "fills", format!("{live}*max(0, min(5, 10*(v({sw})+5.2-v({cb}))))"));
        deck.element('B', format!("{vin} {cb} I = 1m*{fills}"));
        deck.element('B', format!("0 {charge} I = 1m*{fills}"));
        deck.element('C', format!("{charge} 0 1u"));
        let turns =
            format!("{}*{}", slope(&format!("(v({cb})-v({sw})-3)/0.2")), slope(&format!("(v({charge})-0.2)/0.05")));
        // the soft start: 1 V on 1 uF. In a short it falls back to about half, and comes from there again: in figure 17 on page 16 within some 4 ms, here within 2 or 3
        let (at_first, late) = Self::STARTS;
        let short = slope(&format!("({}*min(1, v({soft}))-v({fb})-0.3)/0.05", Self::FEEDBACK.mid()));
        deck.element(
            'B',
            format!(
                "0 {soft} I = {awake}*(1u*min({at_first}, (1.05-v({soft}))/{late}) - {short}*1m*max(0, v({soft})-0.45)) - (1-{awake})*10m*v({soft})"
            ),
        );
        deck.capacitor(&soft, "0", farads(1e-6));
        let feedback = deck.pick(Self::FEEDBACK);
        let wrong = format!("({feedback}*min(1, v({soft}))-v({fb}))");
        deck.element('B', format!("0 {x} I = {awake}*max(-1m, min(1m, 1m*{wrong})) - (1-{awake})*10m*v({x})"));
        let (at_once, later) = Self::ANSWERS;
        deck.capacitor(&x, "0", farads(1e-3 / later));
        let clip = deck.model("D(is=1n n=0.1)");
        deck.element('D', format!("{x} {most} {clip}"));
        deck.element('V', format!("{most} 0 1.0"));
        deck.element('D', format!("0 {x} {clip}"));
        // its limit is for the peak, and half of the ripple less for the mean: 0.1 A with 22 uH
        let limit = deck.pick(Self::LIMITS) - 0.1;
        let current = {
            // it cannot give more than it has: 0.9 ohm, at most 96 % of the time (page 5, 7.5 and 7.6)
            let left = format!("(0.96*v({vin})-v({sw}))/0.9");
            let what = format!("{awake}*{turns}*max(0, min(min({limit}, {left}), v({x}) + {at_once}*{wrong}))");
            once(deck, "gives", what)
        };
        deck.element('B', format!("0 {sw} I = {current}"));
        deck.element('B', format!("{vin} 0 I = {current}*max(v({sw}),0)/max(v({vin}),1)/0.85"));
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
        // 0.3 V over its supply: here over the 3.3 V that it is made for, whatever it has just now
        let pin = volts(-0.3).to(3.6).source(sheet!(WROOM02, "page 21, table 6-3: VIH and VIL"));
        let supply = Rating { from: pins.v33, to: pins.gnd, volts: stands };
        let others = pins.listens().map(|p| Rating { from: p, to: pins.gnd, volts: pin });
        [supply].into_iter().chain(others).collect()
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

impl Esp32C3Pins {
    /// All but its supply and its ground.
    fn listens(&self) -> [Pin; 16] {
        let p = self;
        [
            p.en, p.io0, p.io1, p.io2, p.io3, p.io4, p.io5, p.io6, p.io7, p.io8, p.io9, p.io10, p.io18, p.io19, p.io20,
            p.io21,
        ]
    }
}

/// 70 mA while EN is high, and pins that only listen: what they say is for the test bench. They leak 50 nA at most, high or low (v1.7, page 21, table 6-3): each one
/// to ground or from the supply, nobody says which. IO9 has a weak pull-up of its own, 45 k. Inside the module are capacitors at its supply (page 31, figure 8-1). Which program it starts, by IO9, IO8 and IO2, is for the scene to ask.
impl Spice<Esp32C3Pins> for Esp32C3 {
    fn spice(&self, p: &Esp32C3Pins, deck: &mut Deck) {
        let (v33, gnd, en) = (deck.net(p.v33), deck.net(p.gnd), deck.net(p.en));
        // on for certain from 0.75 of its supply on, off for certain below 0.25 (table 6-3), and then it takes 1 uA (table 6-6)
        let supply = format!("(v({v33})-v({gnd}))");
        let on = format!("max(0, min(1, (v({en})-v({gnd})-0.5*{supply})/0.2+0.5))");
        deck.element('B', format!("{v33} {gnd} I = {supply}*({on}/47+0.3u)"));
        deck.capacitor(&v33, &gnd, farads(11.2e-6).tol(0.2));
        for pin in p.listens() {
            // 50 nA with the whole supply across it. In the middle it is nothing, one way as well as the other
            let leaks = deck.pick(ratio(-1.0).to(1.0));
            let to = if leaks < 0.0 { &v33 } else { &gnd };
            deck.resistor(&deck.net(pin), to, ohms(66e6 / leaks.abs().max(1e-3)));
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
    /// And while it only listens, with RS high.
    pub const LISTENS: Amps = amps(200e-6).source(sheet!(HVD233, "page 7, 8.6: ICC, standby, typical"));
    /// Between the lines: less than that is nothing for certain, and more a word.
    pub const HEARS: Volts = volts(0.5).to(0.9).source(sheet!(HVD233, "page 8, 8.7: VIT- and VIT+"));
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
        let supply = volts(-0.3).to(7.0).source(sheet!(HVD233, "page 5, 8.1"));
        let logic = volts(-0.5).to(7.0).source(sheet!(HVD233, "page 5, 8.1"));
        let of = |from, volts| Rating { from, to: pins.gnd, volts };
        let [d, slope, loopback, r] = [pins.d, pins.slope, pins.loopback, pins.r].map(|p| of(p, logic));
        vec![of(pins.vcc, supply), d, slope, loopback, r]
    }
    fn limits(&self, pins: &Sn65hvd233Pins) -> Vec<Limit> {
        // For a moment its lines stand 100 V behind 100 ohm, and stop at some 40 V themselves (page 13, figure 18, and page 18, figure 28). That is said for 15 us, so it is counted as heat: what
        // they hold themselves goes in no time when a wire touches them, and is little
        let line = |p| Limit::Across(p, pins.gnd, Self::STANDS);
        vec![
            line(pins.canh),
            line(pins.canl),
            Limit::Pulse(watts(24.0).source(sheet!(HVD233, "page 5, 8.1: 0.6 A at 40 V for 15 us")), seconds(15e-6)),
            Limit::Peak(pins.r, amps(0.01).source(sheet!(HVD233, "page 5, 8.1")).either_way()),
            Limit::Heat(watts(0.597).source(sheet!(HVD233, "page 6, 8.5: on the board with little copper"))),
        ]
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

/// Two resistors that give 2 V between the lines with 60 ohm, or 2.3 V behind some 35 k on both. With RS high it only listens, and with LBK high it is off the bus and hears itself (page 21, tables 2
/// and 3). Slope and delay are left out, and that it turns itself off when it is too hot. Without a supply it leaves the bus alone, says the datasheet, and of its output R it says nothing: here that lets go too.
impl Spice<Sn65hvd233Pins> for Sn65hvd233 {
    fn spice(&self, pins: &Sn65hvd233Pins, deck: &mut Deck) {
        let [d, vcc, r, high, low, gnd, rs, lbk] =
            [pins.d, pins.vcc, pins.r, pins.canh, pins.canl, pins.gnd, pins.slope, pins.loopback].map(|p| deck.net(p));
        deck.resistor(&vcc, &d, ohms(1e5));
        deck.resistor(&lbk, &gnd, ohms(1e5));
        // slopes and no steps: one that says a word as soon as its supply suffices, and takes it away by that, has no solution
        let slope = |x: String| format!("max(0, min(1, {x}))");
        // all of it from its own ground: with that pin off it has no supply either
        let supply = format!("(v({vcc})-v({gnd}))");
        // RS pulls itself up with 10 uA (page 7, IIRs), so left open it only listens
        deck.element('B', format!("{vcc} {rs} I = 10u*{}", slope(format!("(v({vcc})-v({rs}))/0.1"))));
        // both follow within some 35 ns (page 9, tPLH)
        let soon = |deck: &mut Deck, name: &str, what: String| {
            let net = deck.inner(name);
            deck.element('B', format!("0 {net} I = {what}"));
            deck.element('R', format!("{net} 0 1"));
            deck.element('C', format!("{net} 0 35n"));
            format!("v({net})")
        };
        let awake = soon(deck, "awake", slope(format!("(0.7*{supply}-v({rs})+v({gnd}))/0.1")));
        // low up to 0.8 V, high from 2 V on
        let loops = slope(format!("(v({lbk})-v({gnd})-1.4)/0.1"));
        let low_d = slope(format!("(1.45-v({d})+v({gnd}))/0.1"));
        let works = slope(format!("({supply}-2.4)/0.2"));
        let says = soon(deck, "says", format!("{works}*{low_d}*{awake}*(1-{loops})"));
        let leans = deck.pick(Self::LEANS);
        let rests = |node: &str| format!("(1-{says})*(v({node})-v({gnd})-0.7*{supply})/{leans:e}");
        let (idles, listens) = (Self::IDLES.mid() / 3.3, Self::LISTENS.mid() / 3.3);
        deck.element('B', format!("{vcc} {gnd} I = {supply}*({listens:e}+{:e}*{awake})", idles - listens));
        let clamp = deck.model("D(is=1n n=1.8 bv=39.3 ibv=1m rs=0.5)");
        for (line, middle) in [(&high, deck.inner("stops_h")), (&low, deck.inner("stops_l"))] {
            deck.element('D', format!("{middle} {line} {clamp}"));
            deck.element('D', format!("{middle} {gnd} {clamp}"));
        }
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
        let from = deck.pick(Self::HEARS) + 0.02; // half of the way
        let hears = slope(format!("({from}-(v({high})-v({low})))/0.04"));
        // R is low with a word on the bus, and off the bus with one that it says to itself
        let hears = format!("((1-{loops})*{hears}+{loops}*(1-{low_d}))");
        let on = slope(format!("({supply}-1.5)/0.5"));
        deck.element('B', format!("{r} {gnd} I = {on}*(v({r})-v({gnd})-{supply}*{hears})/50"));
    }
}

pins! { pub struct BusGuardPins { one: Passive "CAN_H" [1], two: Passive "CAN_L" [2], gnd: Passive "GND" [3] } }

/// Two lines of a bus against surges, either way round.
pub struct Nup2105;

impl Nup2105 {
    pub const PASSES: Volts = volts(-24.0).to(24.0).source(sheet!(NUP2105, "page 2"));
    /// With 1 mA.
    pub const BREAKS: Volts = volts(26.2).to(32.0).source(sheet!(NUP2105, "page 2"));
    /// From breakdown at 1 mA to the peak at 5 A.
    pub const CLAMPS: Volts = volts(26.2).to(40.0).source(sheet!(NUP2105, "page 2"));
}

impl Part for Nup2105 {
    type Pins = BusGuardPins;
    sold_as!("D", SOT23, "NUP2105L", "C14486", "NUP2105LT1G");
    fn limits(&self, pins: &BusGuardPins) -> Vec<Limit> {
        let takes =
            amps(50.0).source(sheet!(NUP2105, "page 6, table 2: ISO 7637-3, pulse a and b, 100 ns")).either_way();
        let of = |line| [Limit::Across(line, pins.gnd, Self::PASSES), Limit::Peak(line, takes)];
        // What each line has been tested with. A pulse that is down to a tenth after so long has 0.39 of its peak in its mean
        let tested = [
            (350.0 * 0.7, 20e-6, sheet!(NUP2105, "page 1: 350 W per line for 8/20 us")),
            (9.5 * 42.0 * 0.39, 50e-6, sheet!(NUP2105, "page 6, table 2: pulse 2a, 9.5 A and 42 V")),
            (1.75 * 31.0 * 0.39, 2e-3, sheet!(NUP2105, "page 6, table 2: pulse 1, 1.75 A and 31 V")),
        ];
        let each = |line| {
            tested.map(|(w, long, source)| Limit::PulseAt(line, pins.gnd, watts(w).source(source), seconds(long)))
        };
        [of(pins.one).to_vec(), of(pins.two).to_vec(), each(pins.one).to_vec(), each(pins.two).to_vec()].concat()
    }
    simulated!();
}

/// Two for each line, and the one that conducts forwards has its share: 0.64 V with 1 mA. Together they have 1 ohm (page 2).
impl Spice<BusGuardPins> for Nup2105 {
    fn spice(&self, pins: &BusGuardPins, deck: &mut Deck) {
        let bv = deck.pick(Self::BREAKS) - 0.64;
        let model = deck.model(format!("D(is=1n n=1.8 bv={bv} ibv=1m rs=0.5 cjo=60p)"));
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
