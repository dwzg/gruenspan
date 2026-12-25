//! What a circuit says of itself, on one small enough to know what it has to say.
use gruenspan::guest::{Asks, Event, Guest, Surroundings};
use gruenspan::page::Page;
use gruenspan::prelude::*;
use gruenspan::sim::Traces;

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

/// It turns 1 W into heat for good.
#[derive(Clone)]
struct Resistor(f64);

impl Part for Resistor {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "Resistor_SMD:R_0805_2012Metric"
    }
    fn limits(&self, _: &TwoPins) -> Vec<Limit> {
        vec![Limit::Heat(watts(1.0))]
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(self.0));
    }
}

/// Half of what comes in, behind 1 ohm, and a contact that a hand can reach behind `feeds`.
fn page(feeds: f64) -> Page {
    let mut c = Circuit::new();
    let parts = [("first", 1.0), ("top", 100.0), ("bottom", 100.0), ("feeds", feeds)];
    let [first, top, bottom, feeds] = parts.map(|(name, ohm)| c.part(name, Resistor(ohm)));
    let (input, half, contact) = (c.node("input"), c.node("half"), c.node("contact"));
    c.join((input, first.a));
    c.join((first.b, top.a, feeds.a));
    c.join((half, top.b, bottom.a));
    c.join((contact, feeds.b));
    c.ground(bottom.b);
    let place = Surroundings {
        name: "here".into(),
        rest: volts(10.0),
        behind: ohms(0.1),
        events: vec![
            Event::for_good("an ordinary day", volts(10.0)),
            Event::joins("a coin", ohms(0.01)).asks(Asks::ToRecover).from(ohms(1e6), ohms(1e-3)),
        ],
        demands: vec![],
        left_out: vec![],
    };
    let seen = move |t: &Traces, from: f64, till: f64| t.of(half).between(from, till).range();
    let guest = Guest::new(&c, input, seconds(1e-3), seconds(1e-3)).always("half", volts(3.0).to(7.0), seen);
    let guest = guest.reached("the contact", contact).reached("the minus", bottom.b);
    Page::of(&place, &guest, &c.faults("")).unwrap()
}

fn on<'p>(page: &'p Page, what: &str) -> Vec<&'p str> {
    page.sentences.iter().filter(|s| s.on == what).map(|s| s.text.as_str()).collect()
}

/// `feeds` is there for the coin. Shorted it is missed by nobody, until there is one: then all goes through `first`.
#[test]
fn a_page_says_what_breaks_unnoticed_and_what_comes_of_it() {
    let page = page(200.0);
    let later = on(&page, "What breaks unnoticed, and shows later");
    assert_eq!(later.len(), 1, "{page}");
    let begins = "feeds shorted: on an ordinary day nobody notices. But when a coin, the contact and the minus: first turns into heat for good";
    assert!(later[0].starts_with(begins), "{page}");
    let never = on(&page, "What nobody ever notices");
    assert!(never.len() == 1 && never[0].contains("first shorted") && never[0].contains("feeds open"), "{page}");
    // the least welcome comes first
    assert_eq!(page.sentences[0].text, later[0]);
    // (missing the one way and missing the other are two sentences)
    let once = on(&page, "What is seen at once when something breaks");
    assert_eq!(once.len(), 2, "{page}");
    assert!(
        once[0].starts_with("first open, top open or bottom shorted: at worst ")
            && once[1].starts_with("top shorted or bottom open: at worst "),
        "{page}"
    );
    // 10 V at 201.1 ohm, and half of 14 V are too much
    assert!(on(&page, "What it draws")[1].contains("49.7 mA"), "{page}");
    assert!(on(&page, "How far its supply may go")[1].starts_with("With a supply up to 14"), "{page}");
}

/// 10 V at 80 ohm are 1.25 W: the coin does not need a fault.
#[test]
fn a_page_says_what_it_does_not_stand() {
    let page = page(80.0);
    let happens = on(&page, "What happens to it");
    assert!(
        happens.iter().any(|s| s.starts_with("a coin (10 mohm) between the contact and the minus: this goes wrong: ")
            && s.contains("feeds turns into heat")),
        "{page}"
    );
    assert_eq!(on(&page, "What breaks unnoticed, and shows later"), Vec::<&str>::new(), "{page}");
}
