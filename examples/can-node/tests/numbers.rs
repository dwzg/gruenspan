//! What the numbers find: nothing on the board as it is, and the mistakes put in here.
use can_node::{CanNode, circuit};
use gruenspan::{Circuit, Report, State, volts};
use gruenspan_parts::{Buck, CanBus, Esp32C3, Wanted};

fn failed(report: &Report) -> Vec<String> {
    report.failed().map(|c| c.to_string()).collect()
}

#[test]
fn the_board_as_it_is_holds() {
    let report = circuit(&CanNode::default()).0.check();
    assert_eq!(failed(&report), [""; 0]);
    assert_eq!(report.count(State::NotChecked), 0, "{report}");
    assert!(report.unchecked().is_empty(), "every number has a source: {report}");
    // the guard lets more through for a moment than the transceiver stands for good, and the report says so
    let leaning: Vec<_> =
        report.claims.iter().filter(|c| c.state() == State::LeansOn).map(|c| c.path.as_str()).collect();
    assert_eq!(leaning, ["bus"]);
}

/// A lorry has 24 V. The TVS at the supply and the two guards on the bus, with two lines each, are for 12 V.
#[test]
fn it_is_not_for_a_lorry() {
    let failed = failed(&circuit(&CanNode { battery: volts(18.0).to(32.0), ..CanNode::default() }).0.check());
    let about = |what: &str| failed.iter().any(|f| f.contains(what));
    assert!(about("the surge stopper lets pass"), "{failed:?}");
    assert_eq!(failed.iter().filter(|f| f.contains("bus.guard") && f.contains("-24 to 24 V")).count(), 4, "{failed:?}");
    assert!(!about("bus.ic"), "the transceiver itself stands it: {failed:?}");
}

/// Where the ignition counts as on has to lie above what is left of it when it is off, and below the emptiest battery.
#[test]
fn an_ignition_that_never_counts_is_found() {
    let low = CanNode { battery: volts(3.0).to(16.0), ..CanNode::default() };
    let failed = failed(&circuit(&low).0.check());
    assert!(failed.iter().any(|f| f.contains("the ignition is on from")), "{failed:?}");
}

#[test]
fn a_transceiver_on_five_volts_is_found() {
    let mut c = Circuit::new();
    let supply = c.block("supply", &Buck(Wanted { volts: 5.0, amps: Esp32C3::DRAWS, from: volts(8.0).to(16.0) }));
    let bus = c.block("bus", &CanBus { faults: volts(0.0).to(16.0), twice: false });
    c.join((supply.vout, bus.supply));
    let failed = failed(&c.check());
    assert!(failed.iter().any(|f| f.contains("allowed 3 to 3.6 V")), "{failed:?}");
}
