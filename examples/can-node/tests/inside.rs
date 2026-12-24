//! can-node looks at itself: the firmware's own look, on the simulated board, whole and broken.
use can_node::inside::insider;
use can_node::{CanNode, Ports, circuit};
use can_node_firmware::inside::{Act, Found, Hands, know};
use can_node_firmware::know::{BLOCKS, FAULTS, HANDS, MARK, OFF_HERE, ON_HERE};
use can_node_firmware::{BROKEN, Line, Millivolts, Node, RATE, STATUS, STRANGE, TURN};
use embedded_can::{Frame as _, Id};
use embedded_hal::delay::DelayNs;
use gruenspan::sim::{Corner, Sim, Wave};
use gruenspan::{Circuit, Ohms, ohms};
use gruenspan_bench::{Analog, Bench, Chip, Frame, Mcu, Pad, Port, Run};
use gruenspan_parts::Esp32C3;
use std::cell::RefCell;

/// The pins with the names of `know.rs`, and whether they measure.
struct Pins<'a>(Vec<(Pad<'a>, bool)>);

impl<'a> Pins<'a> {
    fn new(mcu: &Mcu<'a>, p: &Ports) -> Self {
        let ic = &p.mcu.ic;
        let of = |name: &str| match name {
            "IO0" => (ic.io0, true),
            "IO1" => (ic.io1, true),
            "IO2" => (ic.io2, true),
            "IO3" => (ic.io3, true),
            "IO4" => (ic.io4, true),
            "IO7" => (ic.io7, false),
            "IO8" => (ic.io8, false),
            "IO9" => (ic.io9, false),
            "IO10" => (ic.io10, false),
            "IO20" => (ic.io20, false),
            _ => panic!("no pin {name}"),
        };
        Pins(HANDS.iter().map(|h| of(h)).map(|(pin, measures)| (mcu.pad(pin), measures)).collect())
    }
}

impl Hands for Pins<'_> {
    fn act(&mut self, pin: u8, act: Option<Act>) {
        let pad = &mut self.0[usize::from(pin)].0;
        pad.pull(match act {
            Some(Act::PullUp) => Some(true),
            Some(Act::PullDown) => Some(false),
            _ => None,
        });
        pad.drive(match act {
            Some(Act::High) => Some(true),
            Some(Act::Low) => Some(false),
            _ => None,
        });
    }

    fn read(&mut self, pin: u8) -> i16 {
        match &mut self.0[usize::from(pin)] {
            (pad, true) => pad.millivolts(Esp32C3::ADC, Esp32C3::ADC_OFF) as i16,
            (pad, false) => pad.is_high().into(),
        }
    }
}

struct Adc<'a>(Analog<'a>);

impl Millivolts for Adc<'_> {
    fn millivolts(&mut self) -> u16 {
        self.0.millivolts()
    }
}

/// The CAN controller, as on the chip.
struct Can<'a>(Port<'a>);

impl Line for Can<'_> {
    fn errors(&self) -> u8 {
        self.0.errors().min(255) as u8
    }

    fn is_off(&self) -> bool {
        self.0.is_off()
    }
}

impl embedded_can::nb::Can for Can<'_> {
    type Frame = Frame;
    type Error = <Port<'static> as embedded_can::nb::Can>::Error;

    fn transmit(&mut self, frame: &Frame) -> nb::Result<Option<Frame>, Self::Error> {
        self.0.transmit(frame)
    }

    fn receive(&mut self) -> nb::Result<Frame, Self::Error> {
        self.0.receive()
    }
}

fn bench<'a>(c: &'a Circuit, p: &Ports, till: f64) -> Bench<'a> {
    let chip = Chip {
        supply: p.mcu.supply,
        enable: p.mcu.en,
        takes: Esp32C3::TAKES,
        high: Esp32C3::HIGH.mid(),
        low: Esp32C3::LOW.mid(),
        drives: ohms(30.0),
        pulls: Esp32C3::PULLS,
        boots_in: 0.03,
    };
    Bench::new(c, chip, till, 20e-6)
}

/// A battery of 13.1 V, a bus with its ends, a chip that draws all it may, and one thing broken.
fn world<'a>(c: &'a Circuit, p: &Ports, key: Wave, broken: &str) -> impl Fn(Sim<'a>) -> Sim<'a> {
    const DRAWS: Ohms = ohms(3.3 / Esp32C3::DRAWS.hi);
    let fault = c.faults("").into_iter().find(|f| f.name(c) == broken);
    assert!(fault.is_some() || broken.is_empty(), "nobody knows {broken}");
    let (battery, ignition) = (p.plug.battery, p.plug.ignition);
    let (high, low, supply) = (p.plug.high, p.plug.low, p.mcu.supply);
    move |sim| {
        let sim = sim.drive_behind(battery, Wave::step(0.0, 13.1, 0.0, 1e-4), ohms(0.1));
        let sim = sim.drive_behind(ignition, key.clone(), ohms(100.0));
        let sim = sim.across(high, low, ohms(60.0)).load(supply, DRAWS).at(Corner::Mixed(77));
        match fault {
            Some(f) => sim.broken(f),
            None => sim,
        }
    }
}

/// What it finds with this broken, by itself and before it says a word.
fn finds(broken: &str, key: Wave) -> Found {
    let (c, p) = circuit(&CanNode::default());
    let found = RefCell::new(None);
    let run = bench(&c, &p, 0.18).run(world(&c, &p, key, broken), |mcu| {
        *found.borrow_mut() = None;
        *found.borrow_mut() = Some(know(&mut Pins::new(mcu, &p), &mut mcu.delay()));
    });
    run.unwrap();
    found.into_inner().expect("it has long been through")
}

fn on() -> Wave {
    Wave::step(0.0, 13.0, 0.0, 1e-4)
}

fn has(found: Found, fault: &str) -> bool {
    let is = |n: u8| FAULTS[usize::from(n)].1.split(" = ").any(|f| f == fault);
    matches!(found, Found::OneOf(all) if all.all().any(is))
}

/// All of it, as on the chip. It ends when all is said that is of interest here.
fn trip<'a>(c: &'a Circuit, p: &Ports, till: f64, broken: &str) -> Run<'a> {
    let bench = bench(c, p, till).node(p.plug.high, p.plug.low, RATE.into(), &[]);
    let run = bench.run(world(c, p, on(), broken), |mcu| {
        let mut delay = mcu.delay();
        let found = know(&mut Pins::new(mcu, p), &mut delay);
        let mut node = node(mcu, p).knows(found);
        loop {
            node.turn();
            delay.delay_ms(TURN);
        }
    });
    run.unwrap()
}

/// If the bus is what is broken, the bus does not hear of it. The LED blinks as often as the number of the block.
#[test]
fn what_the_bus_cannot_tell_the_led_does() {
    let blinks = |found: Found| {
        let shines: Vec<bool> = (0..).map_while(|turn| found.shines(turn)).collect();
        shines.windows(2).filter(|w| !w[0] && w[1]).count()
    };
    let bus = 1 + BLOCKS.iter().position(|b| *b == "bus").unwrap();
    let found = finds("bus.ic.d open", on());
    let Found::OneOf(all) = found else { panic!("{found:?}") };
    let mut blocks: Vec<usize> = all.all().map(|f| 1 + usize::from(FAULTS[usize::from(f)].0)).collect();
    blocks.dedup();
    assert!(blocks.contains(&bus) && blinks(found) == blocks.iter().sum::<usize>(), "{blocks:?}");
    assert_eq!((blinks(Found::Nothing), blinks(Found::Unknown)), (0, 10));
}

/// Learned from the circuit as it is.
#[test]
fn it_knows_this_circuit() {
    let (c, p) = can_node::scenes::node();
    assert!(insider(&c, &p).mark().unwrap() == MARK, "cargo run --release -p can-node --example knows");
}

#[test]
fn with_nothing_broken_it_says_so() {
    for key in [on(), Wave::Steady(0.0)] {
        assert_eq!(finds("", key), Found::Nothing);
    }
}

#[test]
fn it_finds_what_is_broken() {
    for broken in ["bus.ic.d open", "level.filter open", "mcu.strap8 open", "plug.high to low"] {
        let found = finds(broken, on());
        assert!(has(found, broken), "{broken}: {found:?}");
    }
    // a divider that has lost its line looks like an ignition that is off, as long as it is off
    let broken = "ear.divider.high open";
    assert_eq!(finds(broken, Wave::Steady(0.0)), Found::Nothing);
    assert!(has(finds(broken, on()), broken));
}

/// What its witnesses are for: without the other divider the first of these looks like an ignition that is off, and nobody would know of the second.
#[test]
fn it_hears_what_it_could_not_see() {
    for broken in ["ear.divider.high open", "twin.divider.high open"] {
        let found = finds(broken, on());
        assert!(has(found, broken), "{broken}: {found:?}");
    }
    assert_ne!(finds("mcu.led open", on()), Found::Nothing);
}

/// Somebody turns the key just as it looks at the ignition.
#[test]
fn a_key_that_turns_is_no_fault() {
    for at in [0.055, 0.07, 0.08] {
        assert_eq!(finds("", Wave::step(0.0, 13.0, at, 1e-4)), Found::Nothing, "at {at} s");
    }
}

#[test]
fn a_whole_board_says_nothing_of_it_and_disturbs_nobody() {
    let (c, p) = circuit(&CanNode::default());
    let heard = &trip(&c, &p, 0.13, "").heard[0];
    assert!(heard.errors.is_empty(), "{:?}", heard.errors);
    assert!(!heard.frames.is_empty() && heard.frames.iter().all(|f| f.1.id() == id(STATUS + 1)), "{:?}", heard.frames);
}

/// Why the word that it says to itself is so short: the others read a bit after 1.6 us.
#[test]
fn a_longer_word_would_disturb_the_others() {
    let (c, p) = circuit(&CanNode::default());
    let errors = |us: u32| {
        let bench = bench(&c, &p, 0.06).node(p.plug.high, p.plug.low, RATE.into(), &[]);
        let run = bench.run(world(&c, &p, on(), ""), |mcu| {
            let mut tx = mcu.pad(p.bus.tx);
            tx.drive(Some(false));
            mcu.delay().delay_us(us);
            tx.drive(None);
        });
        run.unwrap().heard[0].errors.len()
    };
    assert_eq!((errors(1), errors(4)), (0, 1));
}

fn id(n: u16) -> Id {
    embedded_can::StandardId::new(n).unwrap().into()
}

#[test]
fn a_broken_one_tells_the_others() {
    let (c, p) = circuit(&CanNode::default());
    let run = trip(&c, &p, 0.22, "level.filter open");
    let frames = &run.heard[0].frames;
    let told = &frames[0].1;
    assert!(told.id() == id(BROKEN + 1) && told.data()[0] == 1, "{told:?}");
    let names: Vec<&str> = told.data()[2..].iter().map(|n| FAULTS[usize::from(*n)].1).collect();
    assert!(names.contains(&"level.filter open"), "{names:?}");
    assert!(frames[1..].iter().any(|f| f.1.id() == id(STATUS + 1)), "and goes on with its work: {frames:?}");
}

/// A wire of the bus is cut. The two resistors at its ends never sleep, and without them its own word goes on when it is long over: its CAN controller soon has enough of that. (Nobody
/// else can be told of it but whoever looks at the LED.)
#[test]
fn a_cut_wire_is_known_without_asking() {
    let (c, p) = circuit(&CanNode::default());
    for broken in ["plug.high open", "plug.low open", "bus.ic.canh open"] {
        assert_eq!(finds(broken, on()), Found::Nothing, "{broken}: its pins know nothing of it");
        let found = RefCell::new(Found::Nothing);
        let run = bench(&c, &p, 0.12).run(world(&c, &p, on(), broken), |mcu| {
            let mut delay = mcu.delay();
            let mut node = node(mcu, &p);
            loop {
                node.turn();
                *found.borrow_mut() = node.found();
                delay.delay_ms(TURN);
            }
        });
        run.unwrap();
        let found = found.into_inner();
        assert!(has(found, broken) && !beyond(found), "{broken}: {found:?}");
    }
}

fn node<'a>(mcu: &Mcu<'a>, p: &Ports) -> Node<Adc<'a>, Adc<'a>, gruenspan_bench::Output<'a>, Can<'a>> {
    let battery = Adc(mcu.analog(p.level.out, Esp32C3::ADC_FINE, Esp32C3::ADC_FINE_OFF));
    let can = Can(mcu.can(p.bus.tx, p.bus.rx, RATE.into()));
    let key = Adc(mcu.analog(p.asked.pin, Esp32C3::ADC, Esp32C3::ADC_OFF));
    Node::new(key, battery, mcu.output(p.mcu.led, false), can)
}

/// May it be something behind the plug?
fn beyond(found: Found) -> bool {
    matches!(found, Found::OneOf(all) if all.has(FAULTS.len() as u8 - 1))
}

// ---- what takes seconds, without a simulated board

/// A bus of which somebody says how it goes.
#[derive(Clone, Default)]
struct Told {
    errors: u8,
    /// What the others say in each turn.
    says: Option<Frame>,
    sent: std::rc::Rc<RefCell<Vec<Frame>>>,
    fresh: bool,
}

impl Line for Told {
    fn errors(&self) -> u8 {
        self.errors
    }

    fn is_off(&self) -> bool {
        false
    }
}

impl embedded_can::nb::Can for Told {
    type Frame = Frame;
    type Error = embedded_can::ErrorKind;

    fn transmit(&mut self, frame: &Frame) -> nb::Result<Option<Frame>, Self::Error> {
        self.fresh = true;
        self.sent.borrow_mut().push(frame.clone());
        Ok(None)
    }

    fn receive(&mut self) -> nb::Result<Frame, Self::Error> {
        self.fresh = !self.fresh;
        self.says.clone().filter(|_| self.fresh).ok_or(nb::Error::WouldBlock)
    }
}

struct Always(u16);

impl Millivolts for Always {
    fn millivolts(&mut self) -> u16 {
        self.0
    }
}

struct Lamp;

impl embedded_hal::digital::ErrorType for Lamp {
    type Error = std::convert::Infallible;
}

impl embedded_hal::digital::OutputPin for Lamp {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// What it makes of that, after so many turns.
fn hears(on: bool, bus: &Told, turns: u16) -> Found {
    let mut node = Node::new(Always(if on { 1100 } else { 0 }), Always(800), Lamp, bus.clone());
    (0..turns).for_each(|_| node.turn());
    node.found()
}

fn status(who: u16, on: bool) -> Option<Frame> {
    Frame::new(embedded_can::StandardId::new(STATUS + who).unwrap(), &[on.into(), 0x31, 0, 7])
}

/// Nobody confirms what it says. While the ignition is off that means nothing: they are asleep.
#[test]
fn alone_it_blames_nobody_who_sleeps() {
    let bus = Told { errors: 128, ..Told::default() };
    assert_eq!(hears(false, &bus, 10 * STRANGE), Found::Nothing);
    assert_eq!(hears(true, &bus, STRANGE), Found::Nothing, "they may start later");
    let found = hears(true, &bus, 2 * STRANGE);
    assert!(has(found, "bus.ic.canl open") && beyond(found), "{found:?}");
    assert_eq!(hears(true, &Told { errors: 127, ..Told::default() }, 10 * STRANGE), Found::Nothing);
}

/// The wire of the ignition has come off. By itself it cannot know, and the others say that it is on.
#[test]
fn the_others_know_better_whether_the_ignition_is_on() {
    let bus = Told { says: status(2, true), ..Told::default() };
    assert_eq!(hears(true, &bus, 10 * STRANGE), Found::Nothing);
    assert_eq!(hears(false, &bus, STRANGE / 2), Found::Nothing, "somebody turns the key");
    let found = hears(false, &bus, 2 * STRANGE);
    assert_eq!(found, Found::one_of(OFF_HERE));
    assert!(has(found, "plug.ignition open") && has(found, "plug.gnd to ignition"), "{found:?}");
    let told = |f: &Frame| f.id() == id(BROKEN + 1);
    assert_eq!(bus.sent.borrow().iter().filter(|f| told(f)).count(), 1, "it says so, once");
    assert_eq!(hears(true, &Told { says: status(2, false), ..Told::default() }, 2 * STRANGE), Found::one_of(ON_HERE));
    // what it says itself is no news
    assert_eq!(hears(false, &Told { says: status(1, true), ..Told::default() }, 10 * STRANGE), Found::Nothing);
}
