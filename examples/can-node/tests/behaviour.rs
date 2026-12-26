//! The bus in ngspice. As good as the models in gruenspan-parts, which are simple ones: without slope and delay.
use can_node::{CanNode, Ports, circuit};
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan::{Circuit, ohms, seconds};

const TALKS: (f64, f64) = (14e-3, 16e-3);

/// The battery comes at 0, the node says something from 14 to 16 ms. The rest of the bus is its two terminations.
fn talk<'a>(c: &'a Circuit, p: &Ports, tx: Option<Wave>, fault: Option<f64>) -> Traces<'a> {
    let mut sim = Sim::new(c).drive(p.plug.battery, Wave::step(0.0, 12.6, 0.0, 1e-4));
    sim = sim.drive(p.plug.ignition, Wave::Steady(12.0));
    if let Some(tx) = tx {
        sim = sim.drive(p.bus.tx, tx);
    }
    if let Some(volts) = fault {
        sim = sim.drive(p.plug.low, Wave::Steady(volts));
    }
    // 120 ohm at each end
    sim.across(p.plug.high, p.plug.low, ohms(60.0)).run(seconds(18e-3), seconds(5e-6)).unwrap()
}

fn between(t: &Traces, p: &Ports, from: f64, till: f64) -> f64 {
    t.of(p.plug.high).between(from, till).mean() - t.of(p.plug.low).between(from, till).mean()
}

#[test]
fn it_says_and_hears() {
    let (c, p) = circuit(&CanNode::default());
    let t = talk(&c, &p, Some(Wave::pulse(3.3, 0.0, TALKS.0, TALKS.1, 1e-6)), None);
    let (says, rests) = (between(&t, &p, 14.5e-3, 15.5e-3), between(&t, &p, 16.5e-3, 17.5e-3));
    assert!((1.5..3.0).contains(&says), "{says} V while it says something"); // SLLS557H, page 7
    assert!(rests.abs() < 0.05, "{rests} V at rest");
    let rx = t.of(p.bus.rx);
    assert!(rx.between(14.5e-3, 15.5e-3).max() < 0.4 && rx.between(16.5e-3, 17.5e-3).min() > 2.4);
}

/// Nobody drives tx while the controller starts: the bus belongs to the others.
#[test]
fn it_keeps_off_the_bus_while_it_starts() {
    let (c, p) = circuit(&CanNode::default());
    let t = talk(&c, &p, None, None);
    let most = t.of(p.plug.high).points().zip(t.of(p.plug.low).points()).map(|(h, l)| h.1 - l.1).fold(0.0, f64::max);
    assert!(most < 0.5, "{most} V between the lines"); // 0.5 V: nobody takes that for a word, page 8
}

#[test]
fn a_bus_line_on_the_battery_does_no_harm_to_the_supply() {
    let (c, p) = circuit(&CanNode::default());
    let t = talk(&c, &p, None, Some(16.0));
    let supply = t.of(p.logic).between(12e-3, 18e-3);
    assert!(supply.min() > 3.0 && supply.max() < 3.6, "{} to {} V", supply.min(), supply.max());
}

/// Up to 16 V for good, the ignition and the bus alive, and a surge of 60 V behind 2 ohm for 2 ms on the way.
#[test]
fn every_part_outlives_it_at_the_ends_of_all_tolerances() {
    let (c, p) = circuit(&CanNode::default());
    let points = vec![(0.0, 0.0), (1e-3, 16.0), (17e-3, 16.0), (17.01e-3, 60.0), (19e-3, 60.0), (19.01e-3, 16.0)];
    let mut talk = vec![(0.0, 3.3)];
    for i in 0..20 {
        let at = 12e-3 + f64::from(i) * 1e-3;
        talk.extend([(at, 3.3), (at + 1e-6, 0.0), (at + 0.5e-3, 0.0), (at + 0.501e-3, 3.3)]);
    }
    let sim = Sim::new(&c)
        .drive(p.plug.ignition, Wave::Steady(16.0))
        .drive(p.bus.tx, Wave::Points(talk))
        .draw(p.logic, Wave::pulse(0.0, 0.28, 13e-3, 32e-3, 1e-5))
        .across(p.plug.high, p.plug.low, ohms(60.0))
        .drive_behind(p.plug.battery, Wave::Points(points), ohms(2.0));
    let runs = sim.corners(5, seconds(32e-3), seconds(5e-6)).unwrap();
    // for good is what was before the surge: after it the capacitors take longer than this to sink from 34 V
    let report = stands(&runs, (14e-3, 17e-3));
    assert!(report.ok(), "{report}");
    for t in &runs {
        let v = t.of(p.logic).between(12e-3, 32e-3);
        assert!(v.min() > 3.0 && v.max() < 3.6, "{} to {} V with {}", v.min(), v.max(), t.corner);
    }
}
