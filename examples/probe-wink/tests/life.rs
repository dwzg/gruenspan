//! The module in a car that knows nothing of it.
use gruenspan_worlds::car_12v;
use probe_wink::guest::guest;
use probe_wink::{ProbeWink, circuit};

/// It is made for 9 to 16 V. A car's battery may be down to 6, and there, with every value at its highest, it is close: the divider leaves the gate just enough for it to
/// know that UP is live. (Our model of the transistor used to begin 0.07 V too late, and said no.) The relay moves only from 10 V up.
#[test]
fn it_lives_in_a_car() {
    let (c, p) = circuit(&ProbeWink::default());
    let car = car_12v();
    // the left one and the right one: that is a jumper
    let [right] = c.settings() else { panic!("there is one: {:?}", c.settings()) };
    for guest in [guest(&c, &p), guest(&c, &p).set(*right)] {
        let wrong = car.stands(&guest).unwrap();
        let wrong: Vec<String> =
            car.events.iter().zip(wrong).filter_map(|(e, w)| Some(format!("{}: {}", e.name, w?))).collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
