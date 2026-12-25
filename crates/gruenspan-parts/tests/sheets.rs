//! What readers found that the datasheets say and the models denied (examples/can-node/examples/models). Each of these failed before.
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan_parts::*;

/// One part and nets that a bench can hold: the names of its pins, and what each is joined to.
fn alone<P: Part>(part: P, join: fn(&mut Circuit, &P::Pins)) -> (Circuit, Placed<P>) {
    let mut c = Circuit::new();
    let p = c.part("it", part);
    join(&mut c, &p);
    (c, p)
}

fn runs<'a>(sim: Sim<'a>, time: f64) -> Vec<Traces<'a>> {
    sim.metered().corners(8, seconds(time), seconds(time / 2000.0)).unwrap()
}

/// The least and the most of all runs.
fn ends(runs: &[Traces], see: impl Fn(&Traces) -> f64) -> (f64, f64) {
    runs.iter().map(see).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
}

fn is_in((lo, hi): (f64, f64), least: f64, most: f64, what: &str) {
    assert!(lo >= least && hi <= most, "{what}: {lo:.4} to {hi:.4}, and not {least} to {most}");
}

/// Does somebody say that this is too much? For good is what lasts for the second half.
fn told(runs: &[Traces], time: f64, words: &str) -> bool {
    stands(runs, (time / 2.0, time)).failed().any(|f| f.to_string().contains(words))
}

/// What it drops from one pin to the other with so much current from the first to the second, for a millisecond.
fn drops<P: Part>(part: P, join: fn(&mut Circuit, &P::Pins), ends_: fn(&P::Pins) -> [Pin; 2], amps: f64) -> (f64, f64) {
    let (c, p) = alone(part, join);
    let [from, to] = ends_(&p);
    let sim = Sim::new(&c).draw(from, Wave::step(0.0, -amps, 1e-4, 1e-5));
    ends(&runs(sim, 1e-3), |t| t.across(from, to).at(3e-4))
}

fn forwards(p: &DiodePins) -> [Pin; 2] {
    [p.anode, p.cathode]
}

fn grounded(c: &mut Circuit, p: &DiodePins) {
    c.ground(p.cathode);
}

#[test]
fn diodes_drop_what_their_datasheets_say() {
    let sees = |amps| drops(Diode4148, grounded, forwards, amps);
    for (amps, most) in [(1e-3, 0.715), (10e-3, 0.855), (50e-3, 1.0), (0.15, 1.25)] {
        is_in(sees(amps), 0.85 * most, most, &format!("1N4148W, {amps} A"));
    }
    is_in(drops(SchottkyPmeg10010, grounded, forwards, 1.0), 0.70, 0.78, "PMEG10010, 1 A");
    let (lo, hi) = drops(RedLed, grounded, forwards, 0.02);
    assert!(lo < 1.6 && hi > 2.5, "a LED: {lo} to {hi} V, and not 1.5 to 2.6");
}

#[test]
fn a_schottky_diode_leaks_little() {
    let (c, p) = alone(SchottkyPmeg10010, |c, p| {
        c.ground(p.anode);
    });
    let all = runs(Sim::new(&c).drive(p.cathode, Wave::step(0.0, 100.0, 0.0, 1e-3)), 10e-3);
    is_in(ends(&all, |t| t.current(p.cathode).at(9e-3)), 10e-9, 0.35e-6, "at 100 V");
}

#[test]
fn a_surge_stopper_has_its_resistance_only_where_it_stops() {
    let join: fn(&mut Circuit, &TvsPins) = |c, p| {
        c.ground(p.cathode);
    };
    is_in(drops(Tvs::SMCJ30A, join, |p| [p.anode, p.cathode], 100.0), 1.0, 3.5, "forwards, 100 A");
}

/// 0.1 % for each kelvin. 40 W for 0.4 s make it some 130 K hotter (figure 6).
#[test]
fn a_surge_stopper_stops_later_when_it_is_hot() {
    let (c, p) = alone(Tvs::SMCJ30A, |c, p| {
        c.ground(p.anode);
    });
    let all = runs(Sim::new(&c).draw(p.cathode, Wave::step(0.0, -40.0 / 35.0, 1e-3, 1e-4)), 0.5);
    is_in(ends(&all, |t| t.of(p.cathode).at(0.4) / t.of(p.cathode).at(3e-3) - 1.0), 0.06, 0.2, "after 0.4 s");
}

#[test]
fn a_transistor_amplifies_less_the_more_it_carries() {
    let gain = |amps: f64| {
        let (c, p) = alone(Mmbta06, |c, p| {
            c.ground(p.emitter);
        });
        // its base gets what its collector needs: from a voltage that rises slowly
        let sim = Sim::new(&c).drive(p.collector, Wave::Steady(1.0));
        let all = runs(sim.drive_behind(p.base, Wave::step(0.0, 25.0, 0.0, 0.1), ohms(300.0)), 0.1);
        ends(&all, |t| {
            let (i, b) = (t.current(p.collector), t.current(p.base));
            i.points().zip(b.points()).find(|(i, _)| i.1 > amps).map_or(0.0, |(i, b)| i.1 / b.1)
        })
    };
    for (amps, least, typical) in [(10e-3, 100.0, 260.0), (0.1, 95.0, 150.0), (0.5, 0.0, 27.0)] {
        let (lo, hi) = gain(amps);
        assert!(lo >= least && (hi / typical - 1.0).abs() < 0.5, "{amps} A: {lo} to {hi} times, typical {typical}");
    }
}

/// It pulls in with 9 V and holds with much less, and with a diode at its coil it takes its time.
#[test]
fn a_relay_holds_with_less_than_it_needs() {
    let mut c = Circuit::new();
    let (k, d) = (c.part("it", RelayIm06), c.part("d", M7));
    let (gnd, from) = (c.node("gnd"), c.node("from"));
    c.ground(gnd);
    c.join((k.coil_plus, d.cathode));
    c.join((gnd, k.coil_minus, d.anode, k.com1));
    c.join((from, k.no1));
    // 12 V, 5.1 V, and then nobody drives it
    let volts = Wave::Points(vec![(0.0, 0.0), (1e-3, 0.0), (1.01e-3, 12.0), (20e-3, 12.0), (21e-3, 5.1), (40e-3, 5.1)]);
    let drive = Wave::Points(vec![(0.0, 1.0), (40e-3, 1.0), (40.001e-3, 0.0)]);
    let hold = c.node("hold");
    let sim = Sim::new(&c).drive_behind(from, Wave::Steady(1.0), ohms(1e3));
    let sim = sim.drive(hold, volts).switch(hold, k.coil_plus, ohms(0.1), drive);
    let all = runs(sim, 60e-3);
    let least = Wave::step(0.0, 9.0, 1e-3, 1e-3);
    let nine = runs(Sim::new(&c).drive_behind(from, Wave::Steady(1.0), ohms(1e3)).drive(k.coil_plus, least), 60e-3);
    assert!(nine.iter().all(|t| t.of(k.no1).at(55e-3) < 0.5), "with 9 V it does not pull in");
    let when = |t: &Traces, from: f64, closed: bool| {
        let v = t.of(k.no1);
        let it = v.points().find(|(at, v)| *at > from && (*v < 0.5) == closed).map_or(1.0, |p| p.0);
        it - from
    };
    is_in(ends(&all, |t| when(t, 1.01e-3, true)), 0.5e-3, 3.2e-3, "it pulls in after");
    assert!(all.iter().all(|t| t.of(k.no1).between(5e-3, 40e-3).max() < 0.5), "it lets go at 5.1 V");
    is_in(ends(&all, |t| when(t, 40e-3, false)), 1e-3, 5.5e-3, "it lets go after");
}

/// Its inductance: what a voltage makes of its current in a moment, at first and where it saturates.
#[test]
fn a_coil_saturates() {
    let (c, p) = alone(Coil22u, |c, p| {
        c.ground(p.b);
    });
    let all = runs(Sim::new(&c).drive(p.a, Wave::Steady(5.0)), 10e-6);
    let gone = |t: &Traces, amps: f64| {
        let i = t.current(p.a);
        let steep = |at: f64| {
            let from = i.points().find(|q| q.1 >= at - 0.02).unwrap();
            let till = i.points().find(|q| q.1 >= at + 0.02).unwrap();
            // (its resistance takes something away)
            (till.1 - from.1) / (till.0 - from.0) / (5.0 - 0.19 * at)
        };
        steep(0.1) / steep(amps)
    };
    is_in(ends(&all, |t| gone(t, 1.0)), 0.88, 1.01, "at 1 A");
    is_in(ends(&all, |t| gone(t, 1.6)), 0.65, 0.85, "at 1.6 A");
}

/// Its output behind a coil, with 5 V wanted.
fn converter(c: &mut Circuit) -> SupplyPorts {
    let s = c.block("supply", &Buck(Wanted { volts: 5.0, amps: amps(0.6), from: volts(9.0).to(16.0) }));
    c.ground(s.gnd);
    s
}

/// Figures 6, 14 and 17: it comes at 3.48 V and goes at 3.17, needs some 6 ms, and after a short some 4.
#[test]
fn a_converter_comes_and_goes_as_its_figures_show() {
    let mut c = Circuit::new();
    let s = converter(&mut c);
    let slow = Wave::Points(vec![(0.0, 3.0), (10e-3, 3.0), (60e-3, 4.0), (110e-3, 3.0)]);
    let all = runs(Sim::new(&c).drive(s.vin, slow).load(s.vout, ohms(100.0)), 0.11);
    let from = |t: &Traces| {
        let at = t.of(s.vout).points().find(|p| p.1 > 0.5).unwrap().0;
        t.of(s.vin).at(at)
    };
    let till = |t: &Traces| {
        // it falls, and nothing holds it
        let v = t.of(s.vout);
        let at = v.points().find(|p| p.0 > 65e-3 && p.1 < 1.5).unwrap().0;
        t.of(s.vin).at(at)
    };
    is_in(ends(&all, from), 3.45, 3.60, "it comes at");
    is_in(ends(&all, till), 3.0, 3.2, "it goes at");

    let shorted = Wave::pulse(0.0, 1.0, 20e-3, 30e-3, 1e-6);
    let sim = Sim::new(&c).drive(s.vin, Wave::step(0.0, 12.0, 0.0, 1e-5)).load(s.vout, ohms(10.0));
    let all = runs(sim.pull(s.vout, 0.0, ohms(0.05), shorted), 45e-3);
    let up = |t: &Traces, from: f64| {
        t.of(s.vout).points().find(|p| p.0 > from + 1e-5 && p.1 > 4.75).map_or(1.0, |p| p.0) - from
    };
    is_in(ends(&all, |t| up(t, 0.0)), 3e-3, 8e-3, "from nothing");
    is_in(ends(&all, |t| up(t, 30e-3)), 1.5e-3, 6e-3, "after a short");
    assert!(all.iter().all(|t| t.of(s.vout).max() < 5.4), "it overshoots");
}

/// With SHDN at 1 V it is off for certain, and with 1.4 V on. Without what its switch lives from it does nothing.
#[test]
fn a_converter_is_off_where_its_datasheet_says() {
    let gives = |shutdown: f64, boot: bool| {
        let mut c = Circuit::new();
        let ic = c.part("ic", Lmr16006x);
        let (coil, diode) = (c.part("coil", Coil22u), c.part("diode", SchottkyPmeg10010));
        let (small, cout) = (c.part("boot", Capacitor::small()), c.part("cout", Capacitor::ceramic(22e-6, 25.0)));
        let d = c.block("divider", &Divider { high: 330e3, low: 100e3 });
        c.join((ic.sw, coil.a, diode.cathode));
        c.join((ic.cb, small.a));
        c.join((coil.b, cout.a, d.top));
        c.join((ic.fb, d.out));
        c.join((ic.gnd, diode.anode, cout.b, d.gnd));
        if boot {
            c.join((small.b, ic.sw));
        } else {
            c.join((small.b, ic.cb, ic.gnd));
        }
        c.ground(ic.gnd);
        let sim = Sim::new(&c).drive(ic.vin, Wave::step(0.0, 12.0, 0.0, 1e-4));
        let all = runs(sim.drive(ic.shutdown, Wave::Steady(shutdown)).load(coil.b, ohms(33.0)), 15e-3);
        ends(&all, |t| t.of(coil.b).at(14.9e-3))
    };
    is_in(gives(1.4, true), 3.1, 3.5, "on");
    is_in(gives(1.0, true), -0.1, 0.1, "off");
    is_in(gives(1.4, false), -0.1, 0.1, "with CB at ground");
}

/// 70 mA of the module are there only while EN is high, and it has capacitors of its own.
#[test]
fn a_controller_sleeps_while_en_is_low() {
    let (c, p) = alone(Esp32C3, |c, p| {
        c.ground(p.gnd);
    });
    let takes = |en: f64| {
        let sim = Sim::new(&c).drive(p.v33, Wave::step(0.0, 3.3, 0.0, 1e-3)).drive(p.en, Wave::Steady(en));
        let all = runs(sim, 3e-3);
        (ends(&all, |t| t.current(p.v33).at(2.9e-3)), ends(&all, |t| t.current(p.v33).at(0.5e-3)))
    };
    is_in(takes(3.3).0, 0.06, 0.08, "on");
    let (off, charge) = takes(0.0);
    is_in(off, 0.0, 5e-6, "off");
    is_in(charge, 0.025, 0.05, "11.2 uF from 0 to 3.3 V in 1 ms");
}

fn transceiver() -> (Circuit, Placed<Sn65hvd233>) {
    alone(Sn65hvd233, |c, p| {
        c.ground(p.gnd);
    })
}

/// Tables 1 to 3 on page 21: what RS and LBK do.
#[test]
fn a_transceiver_listens_and_talks_to_itself() {
    let (c, p) = transceiver();
    let says = |rs: f64, lbk: f64, d: f64| {
        let at = |v: f64| Wave::Steady(v);
        let sim = Sim::new(&c).drive(p.vcc, Wave::step(0.0, 3.3, 0.0, 1e-5)).drive(p.slope, at(rs));
        let sim = sim.drive(p.loopback, at(lbk)).drive(p.d, at(d)).across(p.canh, p.canl, ohms(60.0));
        let all = runs(sim, 1e-3);
        let end = 0.9e-3;
        (ends(&all, |t| t.across(p.canh, p.canl).at(end)), ends(&all, |t| t.of(p.r).at(end)))
    };
    let (bus, r) = says(0.0, 0.0, 0.0);
    is_in(bus, 1.5, 3.0, "a word");
    is_in(r, 0.0, 0.4, "it hears itself");
    let (bus, r) = says(3.0, 0.0, 0.0);
    is_in(bus, -0.05, 0.05, "with RS high");
    is_in(r, 2.4, 3.4, "with RS high it hears nothing");
    let (bus, r) = says(0.0, 3.3, 0.0);
    is_in(bus, -0.05, 0.05, "with LBK high");
    is_in(r, 0.0, 0.4, "with LBK high it hears itself");
}

/// 0.5 V are nothing for certain, 0.9 V a word, and between them it differs.
#[test]
fn a_transceiver_hears_from_somewhere_on() {
    let (c, p) = transceiver();
    let sim = Sim::new(&c).drive(p.vcc, Wave::step(0.0, 3.3, 0.0, 1e-5)).drive(p.d, Wave::Steady(3.3));
    let sim = sim.drive(p.slope, Wave::Steady(0.0)).drive(p.canl, Wave::Steady(1.5));
    let all = runs(sim.drive(p.canh, Wave::step(1.5, 3.5, 1e-3, 9e-3)), 10e-3);
    let from = |t: &Traces| {
        let at = t.of(p.r).points().find(|q| q.0 > 1e-3 && q.1 < 1.6).unwrap().0;
        t.across(p.canh, p.canl).at(at)
    };
    let (lo, hi) = ends(&all, from);
    is_in((lo, hi), 0.495, 0.905, "it hears from");
    assert!(hi - lo > 0.2, "always from {lo} V");
}

/// 100 V behind 100 ohm for 15 us (page 5): it stops that at some 40 V (figure 28).
#[test]
fn a_transceiver_stops_what_is_too_much_for_it() {
    let (c, p) = transceiver();
    let sim = Sim::new(&c).drive(p.vcc, Wave::Steady(3.3)).drive(p.d, Wave::Steady(3.3)).load(p.slope, ohms(1.0));
    let hit = Wave::pulse(0.0, 100.0, 1e-4, 1.15e-4, 1e-6);
    let all = runs(sim.drive_behind(p.canh, hit, ohms(100.0)), 4e-4);
    is_in(ends(&all, |t| t.of(p.canh).max()), 36.0, 45.0, "with 100 V behind 100 ohm");
    assert!(!told(&all, 4e-4, "it"), "{}", stands(&all, (2e-4, 4e-4)));
}

/// 1 ohm in all: 37 V typically and 44 at the most with 8 A, and it begins between 26.2 and 32.
#[test]
fn the_guard_of_a_bus_stops_where_its_datasheet_says() {
    let join: fn(&mut Circuit, &BusGuardPins) = |c, p| {
        c.ground(p.gnd);
    };
    let sees = |amps| drops(Nup2105, join, |p| [p.one, p.gnd], amps);
    is_in(sees(8.0), 33.0, 44.0, "with 8 A");
    let (lo, hi) = sees(1e-3);
    is_in((lo, hi), 26.0, 32.2, "with 1 mA");
    assert!(hi - lo > 4.0, "always {lo} V");
}

#[test]
fn a_mosfet_conducts_backwards_with_some_loss() {
    let join: fn(&mut Circuit, &NmosPins) = |c, p| {
        c.ground(p.drain);
        c.join((p.gate, p.source));
    };
    let (lo, hi) = drops(Nmos2n7002, join, |p| [p.source, p.drain], 0.115);
    is_in((lo, hi), 0.5, 1.25, "0.115 A");
    assert!(hi - lo > 0.4, "always {lo} V");
}

#[test]
fn a_zener_diode_stops_later_when_it_is_hot() {
    let (c, p) = alone(Zener12, |c, p| {
        c.ground(p.anode);
    });
    // 0.1 W with 625 K/W: 62 K more, with 6 to 10 mV for each
    let all = runs(Sim::new(&c).draw(p.cathode, Wave::step(0.0, -8.5e-3, 1e-3, 1e-4)), 10.0);
    is_in(ends(&all, |t| t.of(p.cathode).at(9.9) - t.of(p.cathode).at(10e-3)), 0.3, 0.75, "after 10 s");
}

#[test]
fn an_electrolytic_capacitor_leaks() {
    let (c, p) = alone(Capacitor::electrolytic(22e-6, 63.0), |c, p| {
        c.ground(p.b);
    });
    let all = runs(Sim::new(&c).drive(p.a, Wave::step(0.0, 63.0, 0.0, 1e-2)), 0.1);
    let (_, most) = ends(&all, |t| t.current(p.a).between(0.08, 0.1).mean());
    assert!((10e-6..15e-6).contains(&most), "{most} A, and not up to 14 uA");
}

/// (what, too much for it, the words that say so): each of these went unsaid.
#[test]
fn what_is_too_much_is_told() {
    /// Drives one pin with a wave behind some ohms, and looks for the words. And with the smaller one nobody says anything.
    macro_rules! tells {
        ($part:expr, $gnd:ident, $pin:ident, $ohms:literal, $time:literal, $wave:expr, $fine:literal, $much:literal, $words:literal) => {{
            let (c, p) = alone($part, |c, p| {
                c.ground(p.$gnd);
            });
            let wave: fn(f64) -> Wave = $wave;
            let tried =
                |v: f64| told(&runs(Sim::new(&c).drive_behind(p.$pin, wave(v), ohms($ohms)), $time), $time, $words);
            assert!(
                !tried($fine),
                "{} at {}: {} is no reason for \"{}\"",
                stringify!($part),
                stringify!($pin),
                $fine,
                $words
            );
            assert!(
                tried($much),
                "{} at {}: nobody says that {} is too much",
                stringify!($part),
                stringify!($pin),
                $much
            );
        }};
    }
    let slow: fn(f64) -> Wave = |v| Wave::step(0.0, v, 1e-3, 1e-3);
    tells!(Lmr16006x, gnd, fb, 1.0, 5e-3, slow, 6.5, 7.5, "sees from fb");
    tells!(Lmr16006x, gnd, shutdown, 1.0, 5e-3, slow, 60.0, 70.0, "sees from shutdown");
    tells!(Lmr16006x, gnd, sw, 1.0, 5e-3, slow, -1.0, -3.0, "sees from sw");
    tells!(Esp32C3, gnd, io4, 1.0, 5e-3, slow, 3.5, 5.0, "sees from io4");
    tells!(Esp32C3, gnd, en, 1.0, 5e-3, slow, 3.5, 5.0, "sees from en");
    tells!(Sn65hvd233, gnd, vcc, 1.0, 5e-3, slow, 6.0, 8.0, "sees from vcc");
    tells!(Sn65hvd233, gnd, d, 1.0, 5e-3, slow, 6.0, 8.0, "sees from d");
    tells!(Mmbta06, emitter, base, 100.0, 5e-3, slow, -3.0, -5.0, "sees from emitter to base");
    // for good
    tells!(Coil22u, b, a, 1.0, 5e-3, slow, 1.5, 1.85, "takes at a for good");
    tells!(Diode4148, anode, cathode, 1.0, 1.0, |v| Wave::Steady(v), 70.0, 90.0, "for good");
    // 50 mA for a moment, and 4 A: before it, the most was 1 A however short
    tells!(RedLed, cathode, anode, 100.0, 1e-3, |v| Wave::pulse(0.0, v, 1e-4, 2e-4, 1e-6), 5.0, 12.0, "at any moment");
    let short: fn(f64) -> Wave = |v| Wave::pulse(0.0, v, 1e-4, 1.01e-4, 1e-7);
    tells!(Diode4148, cathode, anode, 10.0, 2e-4, short, 25.0, 100.0, "at any moment");
    // the guard: 8 A are for some 20 us, and not for 1 ms
    tells!(
        Nup2105,
        gnd,
        one,
        10.0,
        5e-3,
        |v| Wave::pulse(0.0, v, 1e-3, 2e-3, 1e-6),
        35.0,
        95.0,
        "turns into heat from one to gnd within"
    );
}
