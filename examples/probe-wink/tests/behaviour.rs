//! What the module does, in ngspice. As good as the models in gruenspan-parts, which are simple ones.
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan::{Circuit, State, ohms, seconds};
use probe_wink::{Ports, ProbeWink, circuit};

/// The battery is connected at the start.
fn bench<'a>(c: &'a Circuit, p: &Ports) -> Sim<'a> {
    Sim::new(c).drive(p.lead.battery, Wave::step(0.0, 12.6, 0.0, 1e-4))
}

#[test]
fn the_supply_comes_up_and_holds_while_the_radio_sends() {
    let (c, p) = circuit(&ProbeWink::default());
    let sim = bench(&c, &p)
        .drive(p.swap.control, Wave::Steady(0.0))
        .draw(p.logic, Wave::pulse(0.0, 0.28, 12e-3, 14e-3, 1e-5));
    let traces = sim.run(seconds(16e-3), seconds(5e-6)).unwrap();
    let v = traces.of(p.logic);
    assert!(v.max() < 3.6, "overshoot to {} V", v.max());
    assert!((v.between(10e-3, 11.9e-3).mean() - 3.29).abs() < 0.07, "{} V", v.between(10e-3, 11.9e-3).mean());
    assert!(v.between(12e-3, 16e-3).min() > 3.0, "down to {} V in a burst", v.between(12e-3, 16e-3).min());
}

/// The relay is on from 15 to 30 ms, with UP live and a load on both lines to the retractor.
fn swap<'a>(c: &'a Circuit, p: &Ports) -> Traces<'a> {
    let sim = bench(c, p)
        .drive(p.swap.control, Wave::pulse(0.0, 3.3, 15e-3, 30e-3, 1e-6))
        .drive(p.lead.harness_up, Wave::Steady(12.0))
        .drive(p.lead.harness_down, Wave::Steady(0.0))
        .load(p.lead.retractor_up, ohms(300.0))
        .load(p.lead.retractor_down, ohms(300.0));
    sim.run(seconds(45e-3), seconds(5e-6)).unwrap()
}

#[test]
fn the_relay_crosses_the_lines_and_lets_them_go() {
    let (c, p) = circuit(&ProbeWink::default());
    let traces = swap(&c, &p);
    let (up, down) = (traces.of(p.lead.retractor_up), traces.of(p.lead.retractor_down));
    for (from, till, up_live) in [(12e-3, 14e-3, true), (27e-3, 29e-3, false), (43e-3, 45e-3, true)] {
        let (up, down) = (up.between(from, till).mean(), down.between(from, till).mean());
        let (live, dead) = if up_live { (up, down) } else { (down, up) };
        assert!(live > 11.0 && dead < 0.1, "from {from} s: up {up} V, down {down} V");
    }
    assert!(traces.of(p.swap.collector).max() < 20.0, "{} V", traces.of(p.swap.collector).max());
}

#[test]
fn without_the_flyback_diode_the_coil_kills_the_transistor() {
    let (c, p) = circuit(&ProbeWink { flyback: false, ..ProbeWink::default() });
    let peak = swap(&c, &p).of(p.swap.collector).max();
    assert!(peak > 80.0, "only {peak} V"); // an MMBTA06 stands 80 V
}

#[test]
fn a_live_line_is_seen_and_a_burst_on_it_does_no_harm() {
    let (c, p) = circuit(&ProbeWink::default());
    let points =
        vec![(0.0, 0.0), (0.1, 0.0), (0.1001, 12.0), (0.3, 12.0), (0.3001, 100.0), (0.34, 100.0), (0.3401, 12.0)];
    let sim = bench(&c, &p)
        .drive(p.swap.control, Wave::Steady(0.0))
        .drive(p.lead.harness_up, Wave::Points(points))
        .drive(p.lead.harness_down, Wave::Steady(0.0));
    let traces = sim.run(seconds(0.5), seconds(2e-4)).unwrap();
    let (out, gate) = (traces.of(p.up.out), traces.of(p.up.gate).max());
    assert!(out.between(0.09, 0.099).mean() > 3.0, "dead line: {} V", out.between(0.09, 0.099).mean());
    assert!(out.between(0.25, 0.299).mean() < 0.5, "live line: {} V", out.between(0.25, 0.299).mean());
    assert!(gate < 20.0, "{gate} V at the gate");
}

/// The relay switched on and off, both lines live in turn, the radio, and up to 16 V for good.
#[test]
fn every_part_outlives_it_at_the_ends_of_all_tolerances() {
    let (c, p) = circuit(&ProbeWink::default());
    let sim = Sim::new(&c)
        .drive_behind(p.lead.battery, Wave::step(0.0, 16.0, 0.0, 1e-4), ohms(0.05))
        .drive_behind(p.swap.control, Wave::pulse(0.0, 3.3, 12e-3, 22e-3, 1e-6), ohms(33.0))
        .drive(p.lead.harness_up, Wave::Steady(16.0))
        .drive(p.lead.harness_down, Wave::Steady(0.0))
        .load(p.lead.retractor_up, ohms(300.0))
        .load(p.lead.retractor_down, ohms(300.0))
        .draw(p.logic, Wave::pulse(0.0, 0.28, 11e-3, 30e-3, 1e-5));
    let runs = sim.corners(5, seconds(30e-3), seconds(5e-6)).unwrap();
    // while the relay is on, and that may be for ever
    let report = stands(&runs, (17e-3, 22e-3));
    assert!(report.ok(), "{report}");
    let open: Vec<_> = report.claims.iter().filter(|c| c.state() == State::NotChecked).map(|c| &c.path).collect();
    assert_eq!(open, ["swap.relay"], "nobody has said yet what the relay stands");
}
