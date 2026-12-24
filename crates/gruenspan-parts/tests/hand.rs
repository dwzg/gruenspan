//! Two toys in a child's hand. They were drawn by somebody who did not know what for, and are good. So the mistakes are ours.
use gruenspan::{Block, Circuit};
use gruenspan_worlds::childs_hand;

#[path = "../examples/hand/toys.rs"]
mod toys;

/// What goes wrong of what begins like one of these.
fn wrong(c: &Circuit, p: &toys::TorchPorts, only: &[&str]) -> Vec<String> {
    let mut hand = childs_hand(3);
    hand.events.retain(|e| only.iter().any(|o| e.name.starts_with(o)));
    let guest = toys::torch(c, p);
    let told = hand.happens(&guest).into_iter().zip(hand.stands(&guest).unwrap());
    told.filter_map(|(event, wrong)| Some(format!("{event}: {}", wrong?))).collect()
}

#[test]
fn a_torch_stands_what_a_child_does_to_it() {
    let mut c = Circuit::new();
    let p = toys::Torch { guard: true }.build(&mut c);
    assert_eq!(
        wrong(&c, &p, &["an ordinary day", "one", "all cells", "a fifth", "it falls", "a pin"]),
        Vec::<String>::new()
    );
}

#[test]
fn a_coin_finds_the_resistor_that_is_missing() {
    let mut c = Circuit::new();
    c.wire_instead("feeds");
    let p = toys::Torch { guard: true }.build(&mut c);
    assert_eq!(wrong(&c, &p, &["an ordinary day", "it falls"]), Vec::<String>::new());
    let wrong = wrong(&c, &p, &["a pin"]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(wrong[0].starts_with("a pin or a coin, one contact and the cells' minus: "), "{wrong:?}");
}

#[test]
fn cells_the_wrong_way_round_find_the_transistor_that_is_missing() {
    let mut c = Circuit::new();
    let p = toys::Torch { guard: false }.build(&mut c);
    let wrong = wrong(&c, &p, &["all cells"]);
    assert!(wrong.len() == 1 && wrong[0].contains("up takes at anode"), "{wrong:?}");
}

/// What its designer says of it, and what we do not know: 40 A only if the capacitor has no losses.
#[test]
fn a_lamp_gives_up_where_its_designer_says() {
    let mut c = Circuit::new();
    let p = toys::Lamp { guard: true }.build(&mut c);
    let mut hand = childs_hand(3);
    hand.events.retain(|e| ["the cells are lithium cells", "a fifth is left in the cells"].contains(&e.name.as_str()));
    let wrong = hand.stands(&toys::lamp(&c, &p)).unwrap();
    assert_eq!(wrong[0], None);
    assert!(wrong[1].as_ref().is_some_and(|w| w.contains("the controller's supply")), "{wrong:?}");
}

/// What its designer says, but for the transistor: behind that is the lamp, and not ground.
#[test]
fn three_shorts_in_the_lamp_make_the_cells_hot_and_none_in_the_torch() {
    let mut hand = childs_hand(3);
    hand.events.clear();
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let (lamp, torch) = (toys::Lamp { guard: true }.build(&mut a), toys::Torch { guard: true }.build(&mut b));
    let faults: Vec<_> = ["bulk", "cin", "cout", "guard", "ldo"].iter().flat_map(|p| a.faults(p)).collect();
    let lamp = hand.suffers(&toys::lamp(&a, &lamp), &faults).unwrap();
    let hot = |s: &gruenspan::harm::Suffers| {
        s.by.iter().filter(|b| b.0.contains("hot")).map(|b| b.1.join(", ")).collect::<Vec<_>>()
    };
    assert_eq!(hot(&lamp), ["bulk shorted, cin shorted, ldo.input to gnd"]);
    let faults: Vec<_> = ["guard", "led", "switch", "feeds"].iter().flat_map(|p| b.faults(p)).collect();
    let torch = hand.suffers(&toys::torch(&b, &torch), &faults).unwrap();
    assert_eq!(hot(&torch), Vec::<String>::new());
    // (it shines on with cells that its maker calls empty)
    assert_eq!(torch.by.len(), 1);
}
