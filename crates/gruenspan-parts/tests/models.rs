//! The models against the numbers of their datasheets.
use gruenspan::guest::Surroundings;
use gruenspan::prelude::*;
use gruenspan::scene::Scene;
use gruenspan::sim::{Sim, Wave};
use gruenspan::version::Record;
use gruenspan_parts::*;
use gruenspan_worlds::{car_12v, truck_24v};

/// The voltage from `from` to `to` in each run, once it has settled, with so many volts at some nets.
fn settled(c: &Circuit, drive: &[(Node, f64)], from: Node, to: Node) -> Vec<f64> {
    let sim = drive.iter().fold(Sim::new(c), |s, (n, v)| s.drive(*n, Wave::step(0.0, *v, 0.0, 1e-4)));
    let runs = sim.corners(6, seconds(20e-3), seconds(2e-5)).unwrap();
    runs.iter().map(|t| t.across(from, to).between(18e-3, 20e-3).mean()).collect()
}

fn all_within(seen: &[f64], lo: f64, hi: f64, what: &str) {
    assert!(seen.iter().all(|v| (lo..=hi).contains(v)), "{what}: {seen:?}, not all in {lo} to {hi}");
}

/// Its source at ground (N) or at 10 V (P), so many volts at the gate from there, and a resistor from the drain to the other.
fn switch<P: Part>(part: P, pins: fn(&P::Pins) -> [Pin; 3], p_channel: bool, gate: f64, load: f64) -> Vec<f64> {
    let mut c = Circuit::new();
    let (q, r) = (c.part("q", part), c.part("r", Resistor { ohms: ohms(load) }));
    let [g, s, d] = pins(&q);
    let gnd = c.node("gnd");
    c.ground(gnd);
    c.join((d, r.a));
    let (supply, sign) = if p_channel {
        c.join((r.b, gnd));
        (s, 10.0 - gate)
    } else {
        c.join((s, gnd));
        (r.b, gate)
    };
    settled(&c, &[(supply.into(), 10.0), (g.into(), sign)], s.into(), d.into()).iter().map(|v| v.abs()).collect()
}

#[test]
fn a_mosfet_is_on_and_off_where_its_datasheet_says() {
    fn small(p: &NmosPins) -> [Pin; 3] {
        [p.gate, p.source, p.drain]
    }
    fn power(p: &PowerFetPins) -> [Pin; 3] {
        [p.gate, p.source, p.drain]
    }
    macro_rules! holds {
        ($($part:ident $pins:ident $p:literal $load:literal;)*) => {$(
            let fet = $part::FET;
            let on = switch($part, $pins, $p, fet.on_at.mid(), $load);
            let ohms: Vec<f64> = on.iter().map(|v| v / ((10.0 - v) / $load)).collect();
            // (1.1: at its lowest gate voltage the channel is a bit more than a resistor)
            all_within(&ohms, fet.on.lo * 0.95, fet.on.hi * 1.1, concat!(stringify!($part), ", ohms while on"));
            let off = switch($part, $pins, $p, fet.threshold.lo * 0.9, 1e4);
            all_within(&off, 9.9, 10.1, concat!(stringify!($part), ", volts while off"));
        )*};
    }
    holds! {
        Nmos2n7002 small false 200.0;
        NmosAo3400a small false 10.0;
        NmosIrlml0060 small false 10.0;
        PmosAo3401a small true 10.0;
        PmosDmp6023le power true 10.0;
    }
}

/// So many volts through a resistor from cathode to anode.
fn stopped<P: Part>(part: P, pins: fn(&P::Pins) -> [Pin; 2], volts: f64, load: f64) -> Vec<f64> {
    let mut c = Circuit::new();
    let (d, r) = (c.part("d", part), c.part("r", Resistor { ohms: ohms(load) }));
    let [k, a] = pins(&d);
    c.join((r.b, k));
    c.ground(a);
    settled(&c, &[(r.a.into(), volts)], k.into(), a.into())
}

#[test]
fn a_surge_stopper_leaves_what_its_datasheet_says() {
    let pins: fn(&TvsPins) -> [Pin; 2] = |p| [p.cathode, p.anode];
    for tvs in [Tvs::SMCJ18A, Tvs::SMCJ33A, Tvs::SMCJ18CA] {
        // so that it takes its most when it leaves its most
        let load = (100.0 - tvs.leaves.hi) / tvs.takes.hi;
        let mut c = Circuit::new();
        let (d, r) = (c.part("d", tvs), c.part("r", Resistor { ohms: ohms(load) }));
        c.join((r.b, d.cathode));
        c.ground(d.anode);
        // up within 10 us and down to half within 1 ms, as the datasheet has it: what lasts makes it hot, and then it leaves more
        let surge = Wave::Points(vec![(0.0, 0.0), (1e-4, 0.0), (1.1e-4, 100.0), (1.1e-3, 50.0), (2e-3, 0.0)]);
        let runs = Sim::new(&c).drive(r.a, surge).corners(6, seconds(2e-3), seconds(2e-6)).unwrap();
        let seen: Vec<_> = runs.iter().map(|t| t.of(d.cathode).at(1.15e-4)).collect();
        all_within(&seen, tvs.breaks.lo, tvs.leaves.hi + 1.5, "in a surge");
        assert!(seen.iter().any(|v| *v > tvs.leaves.hi - 1.5), "{seen:?}: none near {}", tvs.leaves);
        let quiet = stopped(tvs, pins, tvs.passes.hi, 1e3);
        all_within(&quiet, tvs.passes.hi - 0.1, tvs.passes.hi + 0.1, "what it passes");
        let backwards = stopped(tvs, pins, -tvs.passes.hi, 1e3);
        let (lo, hi) = if tvs.both_ways { (-tvs.passes.hi - 0.1, -tvs.passes.hi + 0.1) } else { (-1.2, -0.3) };
        all_within(&backwards, lo, hi, "the wrong way round");
    }
}

#[test]
fn a_zener_is_right_at_5_ma() {
    let pins: fn(&DiodePins) -> [Pin; 2] = |p| [p.cathode, p.anode];
    all_within(&stopped(Zener12, pins, 22.0, 2e3), 11.4, 12.9, "12 V");
    all_within(&stopped(Zener5v6, pins, 15.6, 2e3), 5.2, 6.3, "5.6 V");
    // one of 5.6 V is soft: with a fifth of the current it leaves less, up to 400 ohm for what is missing
    let (full, fifth) = (stopped(Zener5v6, pins, 15.6, 2e3), stopped(Zener5v6, pins, 7.6, 2e3));
    let gives: Vec<f64> = full.iter().zip(&fifth).map(|(a, b)| a - b).collect();
    all_within(&gives, 0.05, 1.6, "5.6 V, from 5 mA to about 1");
}

fn regulated(ic: Ldo, input: f64, load: f64) -> Vec<f64> {
    let mut c = Circuit::new();
    let from = volts(input);
    let supply = c.block("supply", &LowDrop { wanted: Wanted { volts: 3.3, amps: amps(0.3), from }, ic, bulk: None });
    let r = c.part("r", Resistor { ohms: ohms(load) });
    c.join((supply.vout, r.a));
    c.join((supply.gnd, r.b));
    c.ground(supply.gnd);
    settled(&c, &[(supply.vin, input)], supply.vout, supply.gnd)
}

#[test]
fn a_regulator_gives_its_voltage_and_loses_its_dropout() {
    for ic in [Ldo::AP2112K_33, Ldo::RT9080_33] {
        all_within(&regulated(ic, 5.0, 33.0), ic.gives.lo - 0.01, ic.gives.hi + 0.01, "with 5 V");
        // 10 ohm on some 3 V: 0.3 A, so it loses 0.3 times `least`
        let short = regulated(ic, 3.2, 10.0);
        all_within(&short, 3.2 - 0.32 * ic.least.hi, 3.2 - 0.29 * ic.least.lo, "with too little");
    }
}

/// Into a short it gives what its datasheet says, or less where it would get too hot: 5 V times that, and it may be so many degrees over 25.
#[test]
fn a_regulator_looks_after_itself() {
    for (ic, short) in [(Ldo::AP2112K_33, 0.05), (Ldo::RT9080_33, 125.0 * 0.35 / 80.0 / 5.0)] {
        let mut c = Circuit::new();
        let (ldo, r) = (c.part("ldo", ic), c.part("r", Resistor::new(0.1)));
        let input = c.node("input");
        c.join((input, ldo.input, ldo.enable));
        c.join((ldo.out, r.a));
        c.ground(ldo.gnd);
        c.join((ldo.gnd, r.b));
        let sim = Sim::new(&c).metered().drive(input, Wave::step(0.0, 5.0, 0.0, 1e-4));
        let runs = sim.corners(6, seconds(0.8), seconds(2e-4)).unwrap();
        let given: Vec<_> = runs.iter().map(|t| t.current(r.a).between(0.7, 0.8).mean()).collect();
        all_within(&given, 0.9 * short, 1.1 * short, "into a short");
    }
}

#[test]
fn the_numbers_find_a_regulator_that_gets_too_little_or_too_hot() {
    let failed = |from: Volts, drawn: f64| {
        let mut c = Circuit::new();
        let wanted = Wanted { volts: 3.3, amps: amps(drawn), from };
        let p = c.block("x", &LowDrop { wanted, ic: Ldo::RT9080_33, bulk: None });
        let battery = c.source("battery", from, amps(2.0));
        c.join((battery, p.vin));
        c.ground(p.gnd);
        c.check().failed().map(|f| f.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(failed(volts(3.8).to(4.2), 0.3), [""; 0]);
    let low = failed(volts(3.3).to(4.2), 0.3);
    assert!(low.len() == 1 && low[0].contains("has at its input"), "{low:?}");
    let hot = failed(volts(5.0).to(5.4), 0.3);
    assert!(hot.len() == 1 && hot[0].contains("turns into heat"), "{hot:?}");
}

/// The converter with its SHDN on nothing, as its datasheet allows (page 11, 8.3.4).
/// 24 V into 3.3 V, with SHDN left open. With another part in the place of its diode, or not.
fn converted(diode: impl Part<Pins = DiodePins>) -> Vec<f64> {
    let mut c = Circuit::new();
    let ic = c.part("ic", Lmr16006x);
    let (coil, diode) = (c.part("coil", Coil22u), c.part("diode", diode));
    let (cin, boot) = (c.part("cin", Capacitor::ceramic(2.2e-6, 100.0)), c.part("boot", Capacitor::small()));
    let cout = c.part("cout", Capacitor::ceramic(22e-6, 25.0));
    let d = c.block("divider", &Divider { high: 330e3, low: 100e3 });
    c.join((ic.vin, cin.a));
    c.join((ic.sw, coil.a, diode.cathode, boot.b));
    c.join((ic.cb, boot.a));
    c.join((coil.b, cout.a, d.top));
    c.join((ic.fb, d.out));
    c.join((ic.gnd, diode.anode, cin.b, cout.b, d.gnd));
    c.open([ic.shutdown]);
    c.ground(ic.gnd);
    settled(&c, &[(ic.vin.into(), 24.0)], coil.b.into(), ic.gnd.into())
}

#[test]
fn a_converter_runs_with_shutdown_left_open() {
    all_within(&converted(SchottkyPmeg10010), 3.15, 3.45, "3.3 V");
}

/// Its model is a mean over many switchings, in which the diode never conducts. For long it ran as well without one; somebody else's model of the same converter did not.
#[test]
fn a_converter_dies_without_its_diode() {
    struct Gone;
    impl Part for Gone {
        type Pins = DiodePins;
        fn prefix(&self) -> &str {
            "D"
        }
        fn footprint(&self) -> &str {
            ""
        }
        fn spice(&self) -> Option<&dyn Spice<DiodePins>> {
            Some(self)
        }
    }
    impl Spice<DiodePins> for Gone {
        fn spice(&self, pins: &DiodePins, deck: &mut Deck) {
            deck.resistor(&deck.net(pins.cathode), &deck.net(pins.anode), ohms(1e9));
        }
    }
    all_within(&converted(Gone), -0.5, 0.5, "0 V");
}

/// At its threshold of at most 2.5 V 250 uA flow: page 2.
#[test]
fn a_mosfet_begins_where_its_datasheet_says() {
    // 9.9 V across 40 k
    let most = switch(Nmos2n7002, |p| [p.gate, p.source, p.drain], false, 2.5, 40e3);
    all_within(&most, 0.0, 0.6, "volts with 2.5 V at the gate");
}

/// Datasheet, table 6-3: 50 nA at most, high or low.
#[test]
fn a_pin_that_only_listens_leaks_either_way() {
    let mut c = Circuit::new();
    let (ic, r) = (c.part("ic", Esp32C3), c.part("r", Resistor { ohms: ohms(1e6) }));
    let half = c.node("half");
    c.ground(ic.gnd);
    c.join((ic.io4, r.a));
    c.join((r.b, half));
    let seen: Vec<f64> = settled(&c, &[(ic.v33.into(), 3.3), (half.into(), 1.65)], ic.io4.into(), half.into());
    // 1 M and at most 50 nA; with half the supply across the leak it is half of that
    all_within(&seen, -26e-3, 26e-3, "volts across 1 M");
    assert!(seen.iter().any(|v| *v > 5e-3) && seen.iter().any(|v| *v < -5e-3), "only one way: {seen:?}");
}

fn dead(sim: Sim, ebbs: bool) -> String {
    let scene = Scene::new("for good", sim, seconds(20e-3), seconds(2e-5), (15e-3, 20e-3));
    let scene = if ebbs { scene.ebbs() } else { scene };
    let v = scene.play().unwrap();
    v.dead.iter().map(|(who, how)| format!("{who} {how}")).collect::<Vec<_>>().join("; ")
}

/// Datasheet, page 1: 2 A for good through each contact.
#[test]
fn a_relay_says_what_its_contacts_carry() {
    let with = |load: f64| {
        let mut c = Circuit::new();
        let k = c.part("k", RelayIm06);
        let gnd = c.node("gnd");
        c.ground(gnd);
        c.join((k.coil_plus, k.coil_minus, gnd));
        let sim = Sim::new(&c).drive(k.com1, Wave::step(0.0, 12.0, 0.0, 1e-4)).load(k.nc1, ohms(load));
        dead(sim, false)
    };
    assert_eq!(with(8.0), "");
    assert!(with(4.0).contains("k takes at com1 for good"), "{}", with(4.0));
}

/// Datasheet, page 2: it stands off 30 V, and begins somewhere from 33.3 V on. What a capacitor still holds at the end of a surge is nothing for good.
#[test]
fn a_surge_stopper_says_what_it_stands_off() {
    let with = |volts: f64, ebbs: bool| {
        let mut c = Circuit::new();
        let d = c.part("d", Tvs::SMCJ30A);
        c.ground(d.anode);
        dead(Sim::new(&c).drive_behind(d.cathode, Wave::step(0.0, volts, 0.0, 1e-4), ohms(1.0)), ebbs)
    };
    assert_eq!(with(29.0, false), "");
    assert!(with(31.2, false).contains("d sees from cathode to anode for good"), "{}", with(31.2, false));
    assert_eq!(with(31.2, true), "");
}

/// Figure 11 on page 15 of its datasheet: 5 V, 10 uF, 22 uH, and a load that goes from 0.1 to 0.6 A in 85 us, as its coil's current shows. Until it was held against that it sank five times
/// too far.
#[test]
fn a_converter_answers_a_load_as_its_datasheet_shows() {
    let mut c = Circuit::new();
    // (its second capacitor is not there)
    c.instead("supply.cout2", Capacitor::ceramic(1e-12, 25.0));
    let s = c.block("supply", &Buck(Wanted { volts: 5.0, amps: amps(0.6), from: volts(9.0).to(16.0) }));
    c.ground(s.gnd);
    let load = Wave::Points(vec![(0.0, 0.1), (10e-3, 0.1), (10.085e-3, 0.6), (13e-3, 0.6), (13.085e-3, 0.1)]);
    let sim = Sim::new(&c).drive(s.vin, Wave::step(0.0, 12.0, 0.0, 1e-4)).draw(s.vout, load);
    let run = sim.run(seconds(15e-3), seconds(1e-6)).unwrap();
    let out = run.of(s.vout);
    let rest = out.between(9e-3, 10e-3).mean();
    let mv = |v: f64| (v - rest) * 1e3;
    let (low, high) = (mv(out.between(10e-3, 13e-3).min()), mv(out.between(13e-3, 15e-3).max()));
    all_within(&[-low, high], 55.0, 95.0, "75 mV");
    // 0.1 ms after the end of the ramp it is back but for 5 mV
    all_within(&[mv(out.at(10.185e-3)), mv(out.at(13.185e-3))], -10.0, 10.0, "0 mV");
}

/// What goes wrong with this input before a converter, if it is sent there.
fn sent(place: &Surroundings, input: CarInput) -> Vec<String> {
    let mut c = Circuit::new();
    let p = c.block("power", &CarSupply { input, ..CarSupply::new(amps(0.35)) });
    c.ground(p.gnd);
    let wrong = place.stands(&p.guest(&c, 0.35)).unwrap();
    let named = place.events.iter().filter(|e| !e.signals()).zip(wrong);
    named.filter_map(|(e, wrong)| Some(format!("{}: {}", e.name, wrong?))).collect()
}

#[test]
fn an_input_for_a_car_lives_in_a_car_and_one_for_a_truck_in_a_truck() {
    let wrong = sent(&car_12v(), CarInput::new(volts(9.0).to(16.0)));
    assert!(wrong.is_empty(), "{wrong:#?}");
    let wrong = sent(&truck_24v(), CarInput::for_24v(volts(18.0).to(32.0)));
    assert!(wrong.is_empty(), "{wrong:#?}");
    let wrong = sent(&truck_24v(), CarInput::new(volts(18.0).to(32.0)));
    assert!(wrong.iter().any(|w| w.starts_with("the battery comes off while it is charged")), "{wrong:#?}");
}

#[test]
fn a_bulk_capacitor_for_a_truck_may_be_too_small_and_too_large() {
    let with = |bulk| CarInput { bulk, twice: Twice::default(), ..CarInput::for_24v(volts(18.0).to(32.0)) };
    let bulk = |farads| Capacitor::electrolytic(farads, 100.0);
    // the largest that the maker has for 100 V: alone it loses too much, so there are two
    for farads in [4.7e-6, 47e-6] {
        let small = sent(&truck_24v(), with(bulk(farads)));
        assert!(small.len() == 1 && small[0].contains("power.supply.ic sees from vin to gnd"), "{small:#?}");
    }
    // they may lose less than their maker says. Then what flows into a large one is too much for the diode
    let better = |farads| Capacitor { loses: None, ..bulk(farads) };
    let wrong = sent(&truck_24v(), with(better(94e-6)));
    assert!(wrong.is_empty(), "{wrong:#?}");
    let large = sent(&truck_24v(), with(better(220e-6)));
    assert!(!large.is_empty() && large.iter().all(|w| w.contains("power.input.reverse")), "{large:#?}");
}

/// What this block has proven to do is kept in `records`. If it does less now, the next version has to say so by its number.
#[test]
fn the_number_of_the_version_says_what_has_changed() {
    let mut c = Circuit::new();
    let p = c.block("power", &CarSupply::new(amps(0.35)));
    c.ground(p.gnd);
    let now = Record::of(&p.guest(&c, 0.35), env!("CARGO_PKG_VERSION"), &car_12v()).unwrap();
    let kept = concat!(env!("CARGO_MANIFEST_DIR"), "/records/car-supply.json");
    now.check(kept.as_ref()).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_divider_for_an_adc_uses_what_it_takes_and_no_more() {
    for top in [4.2, 16.0, 32.0] {
        let d = Divider::below(volts(0.0).to(top), Esp32C3::ADC, 68e3);
        let most = (volts(top) / d.times()).hi;
        assert!((2.1..=2.5).contains(&most), "{top} V: {most} V from {d:?}");
    }
}

/// 0.1 A into 22 uF. By its datasheet's tan it has up to 8.4 ohm in series with itself, and three times that when it is through its test. A part is old by its whole name:
/// what is called almost the same stays new.
#[test]
fn an_electrolytic_capacitor_dries_out() {
    let mut c = Circuit::new();
    let [one, other] = ["bulk", "bulk2"].map(|name| c.part(name, Capacitor::electrolytic(22e-6, 63.0)));
    c.join((one.b, other.b));
    c.ground(one.b);
    let steps = |who: &str| {
        let sim = Sim::new(&c).at(Corner::Highs).aged("", Age::Lives(5.0)).aged("", Age::Lives(0.0));
        let sim = sim.aged(who, Age::Lives(1.0));
        let jump = Wave::step(0.0, -0.1, 1e-3, 1e-7);
        let run = sim.draw(one.a, jump.clone()).draw(other.a, jump).run(seconds(1.02e-3), seconds(1e-7)).unwrap();
        [one.a, other.a].map(|pin| run.of(pin).at(1.001e-3) / 0.1)
    };
    let [old, new] = steps("bulk");
    assert!((8.3..8.6).contains(&new) && (25.0..25.6).contains(&old), "{old} and {new} ohm");
    let [_, old] = steps("bulk2");
    assert!((25.0..25.6).contains(&old), "{old} ohm");
    assert!(Sim::new(&c).ageing().iter().all(|(_, tests)| tests.len() == 1));
}

/// It works by what lies between its supply and its own ground. It once worked without either, and nobody missed them.
#[test]
fn a_transceiver_needs_its_supply_and_its_ground() {
    let mut c = Circuit::new();
    let (ic, end) = (c.part("ic", Sn65hvd233), c.part("end", Resistor { ohms: ohms(60.0) }));
    let gnd = c.node("gnd");
    c.ground(gnd);
    let (supply, talk) = (c.node("supply"), c.node("talk"));
    c.join((supply, ic.vcc));
    c.join((talk, ic.d));
    c.join((gnd, ic.gnd, ic.slope));
    c.join((ic.canh, end.a));
    c.join((ic.canl, end.b));
    let bus = |says: f64, broken: &str| {
        let sim = Sim::new(&c).drive(supply, Wave::step(0.0, 3.3, 0.0, 1e-4)).drive(talk, Wave::Steady(says));
        let fault = c.faults("").into_iter().find(|f| f.name(&c) == broken);
        assert!(fault.is_some() || broken.is_empty(), "nobody knows {broken}");
        let sim = fault.into_iter().fold(sim, |sim, f| sim.broken(f));
        let run = sim.run(seconds(2e-3), seconds(1e-5)).unwrap();
        run.across(ic.canh, ic.canl).between(1e-3, 2e-3).mean()
    };
    let says = Sn65hvd233::SAYS;
    assert!((says.lo..=says.hi).contains(&bus(0.0, "")), "{}", bus(0.0, ""));
    for (what, volts) in
        [("silent", bus(3.3, "")), ("supply", bus(0.0, "ic.vcc open")), ("ground", bus(0.0, "ic.gnd open"))]
    {
        assert!(volts.abs() < 0.1, "{what}: {volts} V");
    }
}

/// SLLS557H, page 7: into a short 250 mA at most, and backwards 1 mA. It once fed whatever touched the bus into its own supply, and two readers found that, not we.
#[test]
fn a_transceiver_feeds_nothing_from_the_bus_into_its_supply() {
    let mut c = Circuit::new();
    let ic = c.part("ic", Sn65hvd233);
    let (gnd, supply) = (c.node("gnd"), c.node("supply"));
    c.ground(gnd);
    c.join((supply, ic.vcc));
    c.join((gnd, ic.gnd, ic.slope, ic.d));
    let takes = |line: Pin, volts: f64| {
        let sim = Sim::new(&c).metered().drive(supply, Wave::step(0.0, 3.3, 0.0, 1e-4));
        let run = sim.drive(line, Wave::step(0.0, volts, 1e-3, 1e-4)).run(seconds(3e-3), seconds(1e-5)).unwrap();
        run.current(line).between(2e-3, 3e-3).mean()
    };
    // (besides, each line leans on 35 k)
    for (line, volts, amps) in
        [(ic.canh, 12.0, 1e-3), (ic.canh, -7.0, -0.25), (ic.canl, 12.0, 0.25), (ic.canl, -7.0, -1e-3)]
    {
        let is = takes(line, volts);
        assert!((is - amps).abs() < 0.6e-3, "with {volts} V it takes {is} A");
    }
}
