//! The bench itself: what it lets firmware see, and that it finds firmware that does not come to an end.
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Wave};
use gruenspan_bench::{Bench, Chip, Mcu, Run};

pins! { pub struct Two { a: Passive "" [1], b: Passive "" [2] } }

/// A resistor, or a capacitor.
enum Simple {
    R(f64),
    C(f64),
}

impl Part for Simple {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "X"
    }
    fn footprint(&self) -> &str {
        "lib:X"
    }
    fn spice(&self) -> Option<&dyn Spice<Two>> {
        Some(self)
    }
}

impl Spice<Two> for Simple {
    fn spice(&self, p: &Two, deck: &mut Deck) {
        let (a, b) = (deck.net(p.a), deck.net(p.b));
        match self {
            Simple::R(r) => deck.resistor(&a, &b, ohms(*r)),
            Simple::C(c) => {
                deck.element('C', format!("{a} {b} {c:e}"));
            }
        }
    }
}

/// A pin that drives a second one through 1 kohm and 1 uF.
struct Board {
    circuit: Circuit,
    supply: Node,
    out: Node,
    back: Node,
}

fn board() -> Board {
    let mut c = Circuit::new();
    let (r, x, s) = (c.part("r", Simple::R(1e3)), c.part("x", Simple::C(1e-6)), c.part("s", Simple::R(1e4)));
    c.join((r.b, x.a));
    c.join((x.b, s.b));
    c.ground(x.b);
    Board { supply: s.a.into(), out: r.a.into(), back: r.b.into(), circuit: c }
}

fn bench(b: &Board) -> Bench<'_> {
    let (supply, enable) = (b.supply, b.supply);
    let takes = volts(3.0).to(3.6);
    let chip =
        Chip { supply, enable, takes, high: 0.75, low: 0.25, drives: ohms(30.0), pulls: ohms(45e3), boots_in: 1e-3 };
    Bench::new(&b.circuit, chip, 0.02, 1e-5)
}

fn run<'a>(bench: Bench<'a>, b: &'a Board, firmware: impl Fn(&Mcu)) -> Result<Run<'a>, String> {
    bench.run(|sim: Sim<'a>| sim.drive(b.supply, Wave::step(0.0, 3.3, 0.0, 1e-5)), firmware)
}

/// How long after its own edge the firmware sees it come back, asking every 10 us.
fn waits(mcu: &Mcu, b: &Board) -> f64 {
    let (mut out, mut back, mut delay) = (mcu.output(b.out, false), mcu.input(b.back), mcu.delay());
    delay.delay_ms(1);
    out.set_high().unwrap();
    let from = mcu.now();
    while back.is_low().unwrap() {
        delay.delay_us(10);
    }
    mcu.now() - from
}

#[test]
fn firmware_sees_what_the_circuit_makes_of_its_pins() {
    let b = board();
    for (high, share) in [(false, 0.75f64), (true, 0.25)] {
        let took = std::cell::Cell::new(0.0);
        let done = run(bench(&b).guess(high), &b, |mcu| took.set(waits(mcu, &b))).unwrap();
        // it counts as high from a quarter or from three quarters on, as one guesses
        let wanted = -1030.0 * 1e-6 * (1.0 - share).ln();
        assert!((took.get() - wanted).abs() < 2e-5, "{} instead of {wanted}", took.get());
        assert!(!done.unsure.is_empty(), "it read the pin on its way up");
    }
}

#[test]
fn an_analogue_input_is_off_by_what_it_may_be() {
    let b = board();
    let seen = std::cell::Cell::new(0);
    let read = |mcu: &Mcu| {
        let _out = mcu.output(b.out, true);
        mcu.delay().delay_ms(15);
        seen.set(mcu.analog(b.back, volts(0.0).to(5.0), volts(-0.1).to(0.1)).millivolts());
    };
    for (off, wanted) in [(-1.0, 3200), (0.0, 3300), (1.0, 3400)] {
        run(bench(&b).off(off), &b, read).unwrap();
        assert!(seen.get().abs_diff(wanted) <= 2, "{}", seen.get());
    }
}

#[test]
fn firmware_that_waits_without_letting_time_pass_is_found() {
    let b = board();
    let stuck = run(bench(&b), &b, |mcu| {
        let (_out, mut back) = (mcu.output(b.out, false), mcu.input(b.back));
        while back.is_low().unwrap() {}
    });
    assert!(stuck.is_err_and(|e| e.contains("panicked")));
}

#[test]
fn firmware_that_panics_is_found() {
    let b = board();
    let gone = run(bench(&b), &b, |mcu| {
        mcu.delay().delay_ms(2);
        panic!("no way on");
    });
    assert!(gone.is_err_and(|e| e.contains("0.003") && e.contains("no way on")));
}

#[test]
fn a_chip_without_its_supply_does_not_run() {
    let b = board();
    let low = bench(&b).run(|sim| sim.drive(b.supply, Wave::Steady(2.5)), |_| panic!("it runs"));
    assert!(low.is_err_and(|e| e.contains("never gets its supply")));
}
