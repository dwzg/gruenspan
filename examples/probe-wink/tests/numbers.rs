//! What the numbers find before there is any layout: nothing on the board as it is, and the mistakes put in here.
use gruenspan::{Report, State, amps};
use gruenspan_parts::{Buck, Linear, Supply, Wanted};
use probe_wink::{ProbeWink, circuit};

fn report(module: ProbeWink) -> Report {
    circuit(&module).0.check()
}

fn failed(report: &Report) -> Vec<String> {
    report.failed().map(|c| c.to_string()).collect()
}

#[test]
fn the_board_as_it_is_holds() {
    let report = report(ProbeWink::default());
    assert_eq!(failed(&report), [""; 0]);
    assert_eq!(report.count(State::NotChecked), 0, "{report}");
    assert!(report.unchecked().is_empty(), "every number has a source: {report}");
    // a hot relay may not pull in at the lowest battery voltage: the firmware sees to that, and the report says so
    let leaning: Vec<_> =
        report.claims.iter().filter(|c| c.state() == State::LeansOn).map(|c| c.path.as_str()).collect();
    assert_eq!(leaning, ["swap"]);
}

#[test]
fn five_volts_are_too_much_for_the_module() {
    let failed = failed(&report(ProbeWink { logic: 5.0, ..ProbeWink::default() }));
    // for its supply, and for each pin that something on the board may pull up to there
    assert!(failed.len() > 5 && failed.iter().all(|f| f.starts_with("FAILED: mcu.")), "{failed:?}");
    assert!(failed[0].contains("mcu.supply: on +3V3: 4.8") && failed[0].contains("allowed 3 to 3.6 V"), "{failed:?}");
    assert!(failed[1].contains("mcu.ic: from v33 to gnd"), "{failed:?}");
}

#[test]
fn a_coil_that_gets_too_much_current_is_found() {
    let greedy = |wanted| Box::new(Buck(Wanted { amps: amps(1.5), ..wanted })) as Box<dyn Supply>;
    let failed = failed(&report(ProbeWink { supply: greedy, ..ProbeWink::default() }));
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].contains("peak current of the coil: 1.5 to 1.63 A, allowed 0 to 1.6 A"), "{failed:?}");
}

#[test]
fn a_linear_regulator_fits_and_gets_too_hot() {
    let linear = ProbeWink { supply: |wanted| Box::new(Linear(wanted)) as Box<dyn Supply>, ..ProbeWink::default() };
    let failed = failed(&report(linear));
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].contains("turns into heat"), "{failed:?}");
}

#[test]
fn without_the_flyback_diode_nobody_can_say_what_the_transistor_sees() {
    let report = report(ProbeWink { flyback: false, ..ProbeWink::default() });
    let open: Vec<_> =
        report.claims.iter().filter(|c| c.state() == State::NotChecked).map(|c| c.path.as_str()).collect();
    // the simulation says it: see behaviour.rs. What the coil sees for good is not known by the numbers either
    assert_eq!(open, ["swap.switch", "swap.relay"]);
}
