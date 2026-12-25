//! The firmware on the simulated board: the same source that runs on the chip.
//!
//! The board gets its battery at 0. A second node on the bus, right in all it does, hears what this one says.
use can_node::{CanNode, Ports, circuit};
use can_node_firmware::{Line, Millivolts, Node, RATE, STATUS, TURN};
use embedded_can::{Frame as _, StandardId};
use embedded_hal::delay::DelayNs;
use gruenspan::sim::{Sim, Wave};
use gruenspan::{Circuit, Ohms, ohms};
use gruenspan_bench::{Analog, Bench, Chip, Frame, Heard, Mcu, Port, Run};
use gruenspan_parts::Esp32C3;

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

/// As `chip/src/main.rs`, with the pins of the simulated board.
fn firmware(mcu: &Mcu, p: &Ports) {
    run(mcu, p, key(mcu, p), Can(mcu.can(p.bus.tx, p.bus.rx, RATE.into())));
}

fn key<'a>(mcu: &Mcu<'a>, p: &Ports) -> Adc<'a> {
    Adc(mcu.analog(p.asked.pin, Esp32C3::ADC, Esp32C3::ADC_OFF))
}

fn run(mcu: &Mcu, p: &Ports, ignition: impl Millivolts, can: impl embedded_can::nb::Can<Frame = Frame> + Line) {
    let battery = Adc(mcu.analog(p.level.out, Esp32C3::ADC_FINE, Esp32C3::ADC_FINE_OFF));
    run_with(mcu, p, ignition, battery, can);
}

fn run_with(
    mcu: &Mcu,
    p: &Ports,
    ignition: impl Millivolts,
    battery: impl Millivolts,
    can: impl embedded_can::nb::Can<Frame = Frame> + Line,
) {
    let mut node = Node::new(ignition, battery, mcu.output(p.mcu.led, false), can);
    let mut delay = mcu.delay();
    loop {
        node.turn();
        delay.delay_ms(TURN);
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
        boots_in: 0.03, // a guess: nobody has measured it
    };
    Bench::new(c, chip, till, 20e-6)
}

/// The battery at 12.6 V, the ignition as given, a bus with a termination at each end, and a chip that draws all it may.
fn world<'a>(p: &Ports, ignition: Wave) -> impl Fn(Sim<'a>) -> Sim<'a> {
    let (battery, key) = (p.plug.battery, p.plug.ignition);
    let (high, low, supply) = (p.plug.high, p.plug.low, p.mcu.supply);
    move |sim| {
        let sim = sim.drive(battery, Wave::step(0.0, 12.6, 0.0, 1e-4)).drive(key, ignition.clone());
        sim.across(high, low, ohms(60.0)).load(supply, DRAWS)
    }
}

/// The chip's supply over the most that it draws.
const DRAWS: Ohms = ohms(3.3 / Esp32C3::DRAWS.hi);

/// (when, ignition, battery in V, count) of each status.
fn told(heard: &Heard) -> Vec<(f64, bool, f64, u8)> {
    let read = |(t, f): &(f64, Frame)| match (f.id(), f.data()) {
        (embedded_can::Id::Standard(id), &[on, high, low, count]) if id.as_raw() == STATUS + 1 => {
            (*t, on == 1, f64::from(u16::from_be_bytes([high, low])) / 1000.0, count)
        }
        _ => panic!("nobody expects {f:?}"),
    };
    heard.frames.iter().map(read).collect()
}

/// The ignition is on from 0.15 to 0.3 s.
const ON: f64 = 0.15;
const OFF: f64 = 0.3;

fn drive() -> Wave {
    Wave::pulse(0.0, 12.5, ON, OFF, 1e-6)
}

/// The bus hears within 100 ms of each change of the ignition, and ten times a second all in all. Otherwise what is wrong.
fn right(run: &Run, p: &Ports) -> Result<(), String> {
    let all = told(&run.heard[0]);
    if let Some(e) = run.heard[0].errors.first() {
        return Err(format!("{:?} on the bus at {:.4} s", e.1, e.0));
    }
    let mut last = run.started;
    for (i, &(t, on, volts, count)) in all.iter().enumerate() {
        if t - last > 0.11 || usize::from(count) != i {
            return Err(format!("frame {count} after {:.0} ms", (t - last) * 1e3));
        }
        let (late, is_on) = (0.1, t > ON && t < OFF);
        if on != is_on && !(t > ON && t < ON + late || t > OFF && t < OFF + late) {
            return Err(format!("at {t:.3} s it says that the ignition is {}", if on { "on" } else { "off" }));
        }
        if (volts - 12.6).abs() > 1.2 {
            return Err(format!("it says that the battery has {volts} V"));
        }
        last = t;
    }
    let changes = all.windows(2).filter(|w| w[0].1 != w[1].1).count();
    if changes != 2 {
        return Err(format!("the ignition changed twice, and it told of {changes} changes in {} frames", all.len()));
    }
    let led = run.traces.of(p.mcu.led);
    if led.at(ON + 0.1) < 2.4 || led.at(OFF + 0.1) > 0.4 {
        return Err("the LED does not follow the ignition".into());
    }
    Ok(())
}

fn trip<'a>(c: &'a Circuit, p: &Ports, firmware: impl Fn(&Mcu)) -> Run<'a> {
    let bench = bench(c, p, 0.42).node(p.plug.high, p.plug.low, RATE.into(), &[]);
    bench.run(world(p, drive()), firmware).unwrap()
}

/// Whether the bus hears a first frame. It ends soon after that is due: a node that nobody confirms says the same again and
/// again without a pause, and to simulate that takes long.
fn first(c: &Circuit, p: &Ports, firmware: impl Fn(&Mcu)) -> Result<(), String> {
    let bench = bench(c, p, 0.074).node(p.plug.high, p.plug.low, RATE.into(), &[]);
    let run = bench.run(world(p, Wave::Steady(0.0)), firmware).unwrap();
    assert!(run.started < 0.046, "it has 28 ms for its first frame");
    let heard = &run.heard[0];
    match (heard.errors.first(), told(heard).len()) {
        (Some(e), _) => Err(format!("{:?}", e.1)),
        (None, 0) => Err("silence".into()),
        _ => Ok(()),
    }
}

#[test]
fn the_firmware_knows_this_board() {
    let (c, p) = circuit(&CanNode::default());
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware/src/board.rs");
    let known = std::fs::read_to_string(file).unwrap();
    assert!(known == can_node::for_firmware(&c, &p).unwrap(), "cargo run -p can-node");
}

#[test]
fn it_tells_the_ignition_and_the_battery() {
    let (c, p) = circuit(&CanNode::default());
    let run = trip(&c, &p, |mcu| firmware(mcu, &p));
    right(&run, &p).unwrap();
    assert!(run.died.is_none());
}

/// The key bounces for 10 ms. And the ADC is off by as much as it may be, either way.
#[test]
fn a_key_that_bounces_is_told_of_once() {
    let (c, p) = circuit(&CanNode::default());
    for off in [-1.0, 1.0] {
        let mut points = vec![(0.0, 0.0), (ON, 0.0)];
        for i in 0..10 {
            let at = ON + 1e-3 * f64::from(i);
            points.extend([(at + 1e-6, 12.5), (at + 5e-4, 12.5), (at + 5.01e-4, 0.0), (at + 9.9e-4, 0.0)]);
        }
        points.extend([(ON + 10e-3, 12.5), (OFF, 12.5), (OFF + 1e-6, 0.0)]);
        let bench = bench(&c, &p, 0.42).off(off).node(p.plug.high, p.plug.low, RATE.into(), &[]);
        let run = bench.run(world(&p, Wave::Points(points)), |mcu| firmware(mcu, &p)).unwrap();
        right(&run, &p).unwrap();
    }
}

/// Somebody else has a lot to say just when its first frame is due, and it is more important.
#[test]
fn it_waits_for_its_turn_on_a_busy_bus() {
    let (c, p) = circuit(&CanNode::default());
    let more = Frame::new(StandardId::new(0x100).unwrap(), &[0xff, 0, 0x55, 0, 0, 0, 0, 1]).unwrap();
    let due = 0.0697;
    let says = vec![(due - 1e-3, more.clone()); 12];
    let bench = bench(&c, &p, 0.081).node(p.plug.high, p.plug.low, RATE.into(), &says);
    let bench = bench.node(p.plug.high, p.plug.low, RATE.into(), &[]);
    let run = bench.run(world(&p, Wave::Steady(0.0)), |mcu| firmware(mcu, &p)).unwrap();
    assert!(run.heard.iter().all(|h| h.errors.is_empty()), "{:?}", run.heard);
    let all = &run.heard[1].frames;
    assert!(all.len() == 13 && all[..12].iter().all(|f| f.1 == more), "{all:?}");
    let own = told(&run.heard[0]);
    assert!(own.len() == 1 && own[0].0 > due + 1e-3, "{own:?}");
}

#[test]
fn alone_on_the_bus_it_goes_on_with_the_rest() {
    let (c, p) = circuit(&CanNode::default());
    let run = bench(&c, &p, 0.076).run(world(&p, Wave::Steady(12.5)), |mcu| firmware(mcu, &p)).unwrap();
    let led = run.traces.of(p.mcu.led);
    assert!(led.at(0.065) < 0.4 && led.at(0.0755) > 2.4);
}

/// The battery goes: it stops, and does not hold the bus.
#[test]
fn without_a_supply_it_leaves_the_bus_alone() {
    let (c, p) = circuit(&CanNode::default());
    let (battery, key, high, low) = (p.plug.battery, p.plug.ignition, p.plug.high, p.plug.low);
    let supply = p.mcu.supply;
    let bench = bench(&c, &p, 0.25).node(high, low, RATE.into(), &[]);
    let on = Wave::pulse(0.0, 1.0, 1e-4, 0.12, 1e-6);
    let run = bench.run(
        |sim| {
            let sim = sim.pull(battery, 12.6, ohms(0.1), on.clone()).drive(key, Wave::Steady(0.0));
            sim.across(high, low, ohms(60.0)).load(supply, DRAWS)
        },
        |mcu| firmware(mcu, &p),
    );
    let run = run.unwrap();
    assert!(run.died.is_some_and(|t| t > 0.12), "{:?}", run.died);
    assert!(run.heard[0].errors.is_empty() && !run.heard[0].frames.is_empty());
    assert!((run.traces.of(high).at(0.249) - run.traces.of(low).at(0.249)).abs() < 0.1);
}

// ---- mistakes that the compiler and the numbers let pass

/// As if the line were low while the ignition is on.
struct Not<P>(P);

impl<P: Millivolts> Millivolts for Not<P> {
    fn millivolts(&mut self) -> u16 {
        1200u16.saturating_sub(self.0.millivolts())
    }
}

/// As if the divider were 1 M over 100 k.
struct OtherDivider<'a>(Analog<'a>);

impl Millivolts for OtherDivider<'_> {
    fn millivolts(&mut self) -> u16 {
        self.0.millivolts() / 10 * 7
    }
}

#[test]
fn an_input_the_wrong_way_round_is_found() {
    let (c, p) = circuit(&CanNode::default());
    let run = trip(&c, &p, |m| run(m, &p, Not(key(m, &p)), Can(m.can(p.bus.tx, p.bus.rx, RATE.into()))));
    assert!(right(&run, &p).unwrap_err().contains("the ignition is on"));
}

#[test]
fn a_wrong_divider_is_found() {
    let (c, p) = circuit(&CanNode::default());
    let run = trip(&c, &p, |m| {
        let battery = OtherDivider(m.analog(p.level.out, Esp32C3::ADC_FINE, Esp32C3::ADC_FINE_OFF));
        run_with(m, &p, key(m, &p), battery, Can(m.can(p.bus.tx, p.bus.rx, RATE.into())));
    });
    assert!(right(&run, &p).unwrap_err().contains("the battery has"));
}

#[test]
fn a_bus_the_wrong_way_is_found() {
    let (c, p) = circuit(&CanNode::default());
    let rate = f64::from(RATE);
    let with = |tx, rx, rate| first(&c, &p, |m| run(m, &p, key(m, &p), Can(m.can(tx, rx, rate))));
    assert_eq!(with(p.bus.tx, p.bus.rx, rate), Ok(()));
    assert_eq!(with(p.bus.rx, p.bus.tx, rate), Err("silence".into()), "the controller's two pins swapped");
    let wrong = with(p.bus.tx, p.bus.rx, rate / 2.0);
    assert!(wrong.is_err_and(|e| e != "silence"), "half as fast as the others");
}

/// Neither of the two nets looks wrong by itself.
#[test]
fn a_bus_crossed_at_the_plug_is_found() {
    let (c, p) = circuit(&CanNode { crossed: true, ..CanNode::default() });
    assert!(c.check().ok(), "the numbers have nothing against it");
    assert_eq!(first(&c, &p, |mcu| firmware(mcu, &p)), Err("silence".into()));
}
