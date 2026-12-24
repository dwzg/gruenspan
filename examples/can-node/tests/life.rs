//! What the node goes through, with every fault there is, and how far its surroundings may go.
use can_node::scenes::{broken, car, gap, guest, harness, node, scenes, surge, talk_of_two, three};
use can_node::{CanNode, Ignition, circuit, scenes};
use gruenspan::fault::sabotage;
use gruenspan_worlds::{car_12v, truck_24v};

#[test]
fn it_holds_in_every_scene() {
    let (c, p) = node();
    for scene in scenes(&c, &p) {
        let verdict = scene.play().unwrap();
        assert!(verdict.held(), "{}: {}", scene.name, scene.tell(&verdict));
    }
}

/// Each part is missed by somebody, or there is a reason in `scenes.rs` why not.
#[test]
fn no_part_is_there_for_nothing() {
    let (c, p) = node();
    let s = broken(&c, &p).unwrap();
    assert!(s.questions().is_empty() && s.outdated().is_empty() && s.idle().is_empty(), "{s}");
    // what the scenes were made for. (The other guards are there twice: see below)
    let missed = |name: &str| s.cases.iter().any(|c| c.faults.iter().any(|f| f == name) && c.noticed() == Some(true));
    for name in ["input.reverse shorted", "mcu.strap8 open"] {
        assert!(missed(name), "nobody misses {name}");
    }
    let guide = s.guide(&c, 0, &[("12V", p.plug.battery.into()), ("CAN H", p.plug.high.into()), ("EN", p.mcu.en)]);
    assert!(guide.left < 10.0, "a voltmeter leaves {} suspects", guide.left);
}

/// The battery sinks while the engine is started: neither how deep nor how long is too much alone, both together are.
#[test]
fn it_knows_how_far_it_goes() {
    let (c, p) = node();
    let car = car(&c, &p);
    let reach = car.reach().unwrap();
    let of = |name: &str| reach.iter().find(|r| r.knob == name).unwrap();
    assert!(of("the battery at").holds > 24.0, "somebody starts it from a truck: {}", of("the battery at"));
    assert!(of("sinks to").fails.is_none() && of("for").fails.is_none());
    let search = car.trouble(&reach, 0).unwrap();
    let knobs = |t: &gruenspan::edge::Trouble| t.settings.iter().map(|s| s.0.clone()).collect::<Vec<_>>();
    assert!(search.troubles.iter().any(|t| knobs(t) == ["sinks to", "for"]), "{search}");
}

/// Which fault in one node keeps the other two from talking? The transceiver has nothing that stops it when its input stays low, and
/// that input is beside a ground pin.
#[test]
fn one_node_can_silence_the_others() {
    let (c, nodes) = three();
    let s = sabotage(&c, &[talk_of_two(&c, &nodes)], &c.faults("front.")).unwrap();
    let silent: Vec<_> = s.cases.iter().filter(|c| c.scenes.iter().flatten().any(|v| !v.unmet.is_empty())).collect();
    let names: Vec<&str> = silent.iter().map(|c| c.faults[0].as_str()).collect();
    assert!(names.contains(&"front.mcu.ic.gnd to io10") && names.contains(&"front.bus.ic.canl to canh"), "{names:?}");
    // and no fault in it breaks anything in the others
    let beyond = |c: &gruenspan::fault::Case| c.victims().iter().any(|v| !v.starts_with("front."));
    assert!(!s.cases.iter().any(beyond), "{}", s.effects());
    assert!(silent.len() <= 6, "{names:?}");
}

/// The same car as for probe-wink, without a changed line. As long as a transistor told of the ignition, an empty battery made it look off: it may need 2.5 V at
/// its gate, and got 2.4. In a truck the node dies, and it says of what.
#[test]
fn it_lives_in_a_car_and_not_in_a_truck() {
    let (c, p) = node();
    let guest = guest(&c, &p);
    let wrong: Vec<_> = car_12v().stands(&guest).unwrap().into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (c, p) = circuit(&CanNode { ignition: Ignition::SwitchedAndHeard, ..CanNode::default() });
    let wrong: Vec<_> = car_12v().stands(&scenes::guest(&c, &p)).unwrap().into_iter().flatten().collect();
    assert!(wrong.len() == 1 && wrong[0].contains("it knows that the ignition is on"), "{wrong:#?}");
    let truck = truck_24v();
    let named: Vec<_> = truck.events.iter().zip(truck.stands(&guest).unwrap()).collect();
    let wrong: Vec<_> = named.iter().filter(|(_, w)| w.is_some()).map(|(e, _)| e.name.as_str()).collect();
    let dump = "the battery comes off while it is charged";
    let chafed = "a signal's line is chafed and touches the battery's";
    assert_eq!(
        wrong,
        ["the alternator's regulator is broken", dump, chafed],
        "{named:?}",
        named = { named.iter().filter_map(|(e, w)| Some(format!("{}: {}", e.name, w.as_ref()?))).collect::<Vec<_>>() }
    );
}

/// Each alone does no harm. Without the second one it does.
#[test]
fn one_of_two_guards_may_be_broken() {
    let first =
        ["bus.guard.gnd open", "bus.guard.one open", "bus.guard.two open", "input.bulk open", "input.surge open"];
    let harmful = |node: &CanNode| {
        let (c, p) = circuit(node);
        let ours = |f: &String| first.iter().any(|g| *f == *g || f.replace("2.", ".").replace("2 ", " ") == *g);
        let faults: Vec<_> = c.faults("").into_iter().filter(|f| ours(&f.name(&c))).collect();
        let days = vec![surge(&c, &p), harness(&c, &p), gap(&c, &p)];
        let found = sabotage(&c, &days, &faults).unwrap();
        (faults.len(), found.cases.iter().filter(|c| c.noticed() != Some(false)).map(|c| c.faults.len()).sum::<usize>())
    };
    assert_eq!(harmful(&CanNode::default()), (10, 0));
    assert_eq!(harmful(&CanNode { twice: Default::default(), ..CanNode::default() }), (5, 5));
}

/// Somebody closes the jumper, as the node is the end of the bus. (The scenes have both other ends too: that is one more than there will be.) It works as well, and one fault does harm that does none elsewhere.
#[test]
fn it_may_be_the_end_of_the_bus() {
    let (c, p) = node();
    let &[end] = c.settings() else { panic!("there is one jumper: {:?}", c.settings()) };
    assert_eq!(end.name(&c), "bus.ends shorted");
    for scene in scenes(&c, &p) {
        let scene = scene.set(end);
        let verdict = scene.play().unwrap();
        assert!(verdict.held(), "{}: {}", scene.name, scene.tell(&verdict));
    }
    let wrong: Vec<_> = car_12v().stands(&guest(&c, &p).set(end)).unwrap().into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let one: Vec<_> = c.faults("").into_iter().filter(|f| f.name(&c) == "bus.ic.loopback to canl").collect();
    let harmful = |scene| sabotage(&c, &[scene], &one).unwrap().cases[0].noticed();
    assert_eq!((harmful(harness(&c, &p)), harmful(harness(&c, &p).set(end))), (Some(false), Some(true)));
}
