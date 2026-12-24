//! What the page says of the torch.
use super::lamp::MAINS;
use super::play::{Bench, NEVER, Toy, bench, edge, lamp, torch, torch_but};
use super::{ENDS, Told, about, most, number, told, untold, worse};
use gruenspan::prelude::*;
use gruenspan::sim::Deck;
use gruenspan_parts::*;

pub const PLAYS: &[fn() -> Vec<Told>] = &[
    faults,
    table,
    range,
    dimmer,
    times,
    finger,
    guard,
    resistors,
    contacts,
    hums,
    gate,
    bipolar,
    others,
    coins,
    reach,
    one_reversed,
];

fn fresh(b: Bench) -> Bench {
    b.cells(4.8).behind(0.45)
}

fn light(b: Bench) -> f64 {
    b.run().amps("led.anode")
}

fn faults() -> Vec<Told> {
    let t = torch();
    let coin = fresh(bench(&t)).coin(t.plus, t.minus, 0.01).run().drained();
    let all = t.c.faults("").into_iter().map(|f| f.name(&t.c));
    let all = all.map(|f| (fresh(bench(&t)).skin(10e3).long(0.8, 1e-3).broken(&f).run().drained(), f));
    let (worst, name) = all.reduce(|a, b| if b.0 > a.0 { b } else { a }).expect("it has faults");
    let heat = worst * worst * 0.45;
    // whatever stands behind the first transistor is behind it
    let off = torch_but(true, |c| c.leave_out("guard"));
    let left = fresh(bench(&off)).skin(10e3).coin(off.touch[0], off.minus, 0.01).run().drained();
    vec![
        told(
            [18],
            worst < coin / 2.0,
            format!("{worst:.2} A at most, with {name}, and a coin over the cells gives {coin:.1} A"),
        ),
        told(
            [221],
            heat < 5.1,
            format!("{heat:.2} W in the cells at most, with {name}, and 5.1 W are what the standard for toys leaves"),
        ),
        told([222], coin > 2.0, format!("{coin:.1} A")),
        told(
            [207],
            left.abs() < 1e-6,
            format!("{:.3} uA without it, held, and with a coin from a contact to ground", left * 1e6),
        ),
    ]
}

fn table() -> Vec<Told> {
    let t = torch();
    let mut out = vec![];
    let (mut off, mut on): (f64, f64) = (0.0, 0.0);
    let mut shines = vec![];
    let says = [
        (4.5, [(142, 4.11, 143, 7.7), (146, 3.96, 147, 7.7), (150, 2.91, 151, 7.7), (154, 0.0, 155, 0.0)]),
        (2.7, [(144, 2.46, 145, 2.5), (148, 2.38, 149, 2.5), (152, 1.75, 153, 2.5), (156, 0.0, 157, 0.0)]),
    ];
    for (cells, says) in says {
        for (skin, (a, gate, b, led)) in [10e3, 100e3, 1e6, NEVER].into_iter().zip(says) {
            let r = bench(&t).cells(cells).skin(skin).run();
            let (v, i) = (r.volts("switch.gate"), r.amps("led.anode") * 1e3);
            out.push(told([a], number(v, gate, 0.01), format!("{v:.3} V")));
            let right = if led == 0.0 { i.abs() < 1e-4 } else { number(i, led, 0.1) };
            out.push(told([b], right, format!("{i:.3} mA")));
            if skin < NEVER {
                off = off.max((v / (cells * 2.2e6 / (2.4e6 + skin)) - 1.0).abs());
                on = on.max(r.volts("switch.drain") - r.volts("switch.source"));
                shines.push(i);
            }
        }
    }
    let hardly = shines.chunks(3).map(|c| 1.0 - c[2] / c[0]).fold(0.0, f64::max);
    out.push(told([138], off < 0.05, format!("{:.1} % off at most", off * 100.0)));
    out.push(told([139], on < 0.05, format!("{:.1} mV over it at most", on * 1e3)));
    out.push(told([141], hardly < 0.05, format!("{:.2} % less with 1 M than with 10 k", hardly * 100.0)));
    let lithium = light(bench(&t).cells(5.4).skin(10e3)) * 1e3;
    out.push(told([158], about(lithium, 10.4), format!("{lithium:.2} mA")));
    out
}

fn range() -> Vec<Told> {
    let t = torch();
    let shines = |cells: f64, skin: f64| ENDS.map(|c| light(bench(&t).cells(cells).skin(skin).corner(c)) * 1e3);
    let (low, high) = (shines(2.7, 1e6), shines(5.5, 1e6));
    let show = |v: &[f64]| v.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(", ");
    let gates = ENDS.map(|c| bench(&t).cells(2.7).skin(1e6).corner(c).run().volts("switch.gate"));
    let r = bench(&t).cells(2.7).skin(10e3).run();
    let over = r.node(t.rail) - r.volts("led.anode");
    let heat = |fault: bool, c: Corner| {
        let b = bench(&t).cells(5.5).skin(10e3).corner(c);
        let r = if fault { b.broken("led shorted") } else { b }.run();
        r.amps("led_r.a") * (r.volts("led_r.a") - r.volts("led_r.b"))
    };
    let (good, short) = (heat(false, Corner::Middle), heat(true, Corner::Middle));
    let worst = ENDS.map(|c| heat(true, c));
    let tired = bench(&t).cells(3.5).behind(1.0).skin(1e6).run().amps("led.anode");
    let with =
        torch().and("cap", Capacitor::ceramic(10e-6, 10.0), |p, t| vec![(p.a.into(), t.plus), (p.b.into(), t.minus)]);
    let kept = light(bench(&with).cells(3.5).behind(1.0).skin(1e6));
    let cracked = fresh(bench(&with)).broken("cap shorted").run().drained();
    vec![
        told([168], low.iter().all(|i| *i > 1.0), format!("{} mA with 1 M", show(&low))),
        told([169, 176], high.iter().all(|i| (1.0..20.0).contains(i)), format!("{} mA with 1 M at 5.5 V", show(&high))),
        told([172], gates.iter().all(|v| *v > 1.45), format!("{} V, and it takes 1.45 V at most", show(&gates))),
        told([174], about(over, 0.8), format!("{over:.2} V")),
        told([177], about(good, 0.036), format!("{:.1} mW", good * 1e3)),
        told([178], number(short, 0.092, 1e-3), format!("{:.1} mW", short * 1e3)),
        told([179], most(&worst, 0.125), format!("{:.0} mW at most", worst.iter().copied().fold(0.0, f64::max) * 1e3)),
        told(
            [209],
            number(tired, kept, 0.0),
            format!("with cells of 1 ohm {:.2} mA, and with 10 uF {:.2} mA", tired * 1e3, kept * 1e3),
        ),
        told([210], cracked > 2.0, format!("{cracked:.1} A")),
    ]
}

/// Below what it is for: does it get dimmer, or does it go out?
fn dimmer() -> Vec<Told> {
    let t = torch();
    let mut found = None;
    let mut seen = vec![];
    for c in ENDS {
        for cells in [2.6, 2.5, 2.4, 2.3, 2.2, 2.1, 2.0] {
            let [wet, dry] = [10e3, 1e6].map(|skin| light(bench(&t).cells(cells).skin(skin).corner(c)) * 1e3);
            if wet > 0.1 && dry < wet / 2.0 {
                found = found.or(Some((cells, wet, dry, c)));
            }
            seen.push(dry);
        }
    }
    let gives = match found {
        Some((v, wet, dry, c)) => {
            format!("at {v} V, with all at {c:?}, 1 M gives {dry:.3} mA where 10 k gives {wet:.2} mA: it goes out")
        }
        None => "it does".into(),
    };
    vec![told([175], found.is_none(), gives)]
}

fn times() -> Vec<Told> {
    let t = torch();
    let mut on = vec![];
    let mut off = vec![];
    for cells in [2.7, 4.5] {
        for skin in [10e3, 100e3, 1e6] {
            let r = bench(&t).cells(cells).skin(skin).held(0.5, 1.5).long(2.5, 1e-3).run();
            let led = r.t.current(t.pin("led.anode"));
            let full = led.between(1.4, 1.5).mean();
            on.push(r.after(led.clone(), 0.5, 0.0, |i| i > full / 2.0).unwrap_or(f64::NAN) * 1e3);
            off.push(r.after(led, 1.5, 0.0, |i| i < full / 2.0).unwrap_or(f64::NAN) * 1e3);
        }
    }
    let ends = |v: &[f64]| (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(0.0, f64::max));
    let ((a, b), (c, d)) = (ends(&on), ends(&off));
    vec![
        told([166], b <= 125.0, format!("{a:.0} to {b:.0} ms, from 10 k to 1 M and from 2.7 to 4.5 V")),
        told([167], about(d, 300.0), format!("{c:.0} to {d:.0} ms")),
    ]
}

fn finger() -> Vec<Told> {
    let t = torch();
    let runs = [10e3, 100e3, 1e6].map(|skin| bench(&t).cells(5.5).skin(skin).held(0.5, 1e3).run().through_skin(0.5));
    let peak = runs.iter().map(|r| r.0).fold(0.0, f64::max) * 1e6;
    let rest = runs.iter().map(|r| r.1).fold(0.0, f64::max) * 1e6;
    // a contact that is joined to ground in a moment
    let (at, gnd) = (t.touch[0], t.minus);
    let on = gruenspan::sim::Wave::step(0.0, 1.0, 0.5, 1e-6);
    let r = bench(&t).cells(5.5).long(1.0, 1e-4).more(move |s| s.switch(at, gnd, ohms(0.1), on.clone())).run();
    let (first, dead) = (r.range(at, 0.5).1 / 0.1, r.amps("feeds.a"));
    vec![
        told(
            [165],
            most(&[peak, rest], 2.3),
            format!("{rest:.2} uA for good, and {peak:.0} uA in the first moment, out of the capacitor at the contact"),
        ),
        told(
            [195],
            most(&[dead, first], 55e-6),
            format!(
                "{:.1} uA for good, and {first:.0} A into 0.1 ohm in the first moment, out of the capacitor at the contact",
                dead * 1e6
            ),
        ),
    ]
}

fn guard() -> Vec<Told> {
    let t = torch();
    let r = bench(&t).cells(-4.8).skin(10e3).run();
    let (rail, back) = (r.node(t.rail), r.amps("guard.drain"));
    let bare = torch_but(false, |_| {});
    let r = bench(&bare).cells(-5.4).skin(10e3).run();
    let led = r.volts("led.cathode") - r.volts("led.anode");
    // (soon after the cells are in: what is open here has 1 G to ground, which in the end pulls the gate as well)
    let gate = |t: &Toy| {
        let r = bench(t).skin(10e3).long(0.05, 1e-4).run();
        (r.volts("guard.gate"), r.node(t.plus) - r.node(t.rail))
    };
    let (with, without) = (gate(&t), gate(&torch_but(true, |c| c.leave_out("guard_r"))));
    let fails = |t: &Toy| bench(t).behind(0.45).broken("guard.gate to source").run().drained();
    let (held, wire) = (fails(&t), fails(&torch_but(true, |c| c.wire_instead("guard_r"))));
    let diode = |part: usize| {
        let t = torch_but(true, |c| {
            c.leave_out("guard");
            c.leave_out("guard_r");
        });
        let t = match part {
            0 => t.and("diode", Diode4148, |p, t| vec![(p.anode.into(), t.plus), (p.cathode.into(), t.rail)]),
            _ => t.and("diode", M7, |p, t| vec![(p.anode.into(), t.plus), (p.cathode.into(), t.rail)]),
        };
        let r = bench(&t).skin(10e3).run();
        r.node(t.plus) - r.node(t.rail)
    };
    let drops = [diode(0), diode(1)];
    vec![
        told([183], rail > -0.1 && back.abs() < 1e-3, format!("{rail:.3} V behind it, {:.2} uA", back.abs() * 1e6)),
        told([184], most(&[led], 5.0) && led > 3.75, format!("{led:.2} V backwards with lithium cells")),
        told(
            [186],
            worse(with.1.max(1e-3), without.1),
            format!(
                "gate at {:.2} V and {:.1} mV lost; without it {:.2} V and {:.0} mV",
                with.0,
                with.1 * 1e3,
                without.0,
                without.1 * 1e3
            ),
        ),
        told([187], worse(held.max(1e-3), wire), format!("{:.0} uA, and {wire:.1} A with a wire", held * 1e6)),
        // both datasheets name only the most that they drop, and that at other currents
        untold(
            220,
            format!("{:.2} V with a 1N4148W, {:.2} V with an M7, by models of our own making", drops[0], drops[1]),
        ),
    ]
}

fn resistors() -> Vec<Told> {
    let t = torch();
    let wire = torch_but(true, |c| c.wire_instead("led_r"));
    let of = |t: &Toy, fault: &str, cells: f64, c: Corner| {
        bench(t).cells(cells).behind(0.45).skin(10e3).corner(c).broken(fault).run().amps("guard.drain")
    };
    let i = light(bench(&t).skin(10e3));
    let twice = light(bench(&torch_but(true, |c| c.instead("led_r", Resistor::new(660.0)))).skin(10e3));
    let [led, switch] = ["led shorted", "switch.source to drain"]
        .map(|f| (of(&t, f, 5.5, Corner::Middle), of(&wire, f, 5.5, Corner::Middle)));
    let all: Vec<f64> =
        ENDS.iter().flat_map(|c| ["led shorted", "switch.source to drain"].map(|f| of(&t, f, 5.5, *c) * 1e3)).collect();
    let dark = light(bench(&torch_but(true, |c| c.leave_out("switch"))).skin(10e3));
    let unfed = light(bench(&torch_but(true, |c| c.leave_out("feeds"))).skin(10e3));
    let gone = |t: &Toy| light(bench(t).skin(10e3).held(-1.0, 1.0).long(2.5, 1e-3)) * 1e3;
    let (off, stays) = (gone(&t), gone(&torch_but(true, |c| c.leave_out("rest"))));
    vec![
        told(
            [140],
            (0.4..=0.6).contains(&(twice / i)),
            format!("twice the ohms give {:.0} % of the current", 100.0 * twice / i),
        ),
        told([188], worse(led.0, led.1), format!("{:.1} mA, and {:.1} A with a wire", led.0 * 1e3, led.1)),
        told([189], worse(switch.0, switch.1), format!("{:.1} mA, and {:.2} A with a wire", switch.0 * 1e3, switch.1)),
        told([190], most(&all, 17.0), format!("{:.1} mA", all.iter().copied().fold(0.0, f64::max))),
        told([192], dark < 1e-6 && i > 1e-3, format!("{:.1} mA, and {:.3} mA without it", i * 1e3, dark * 1e3)),
        told([194], unfed < 1e-6, format!("{:.3} mA without it", unfed * 1e3)),
        told(
            [202],
            off < 1e-3 && stays > 1.0,
            format!("{off:.3} mA 1.5 s after letting go, and {stays:.2} mA without it"),
        ),
    ]
}

fn contacts() -> Vec<Told> {
    let t = torch();
    let at = |t: &Toy, n: usize| bench(t).long(0.52, 2e-5).spark(t.touch[n], 15e3).run().range(t.touch[n], 0.5).1;
    let with = [at(&t, 0), at(&t, 1)];
    let bare = [at(&torch_but(true, |c| c.leave_out("first")), 0), at(&torch_but(true, |c| c.leave_out("second")), 1)];
    let gate = |t: &Toy, volts: f64| {
        let r = bench(t).behind(0.45).long(0.6, 2e-5).spark(t.touch[1], volts).run();
        let over = r.t.across(t.felt, t.rail).between(0.5, 0.6).max();
        (r.range(t.felt, 0.5), over)
    };
    let (lead, wire) = (gate(&t, 15e3), gate(&torch_but(true, |c| c.wire_instead("leads")), 15e3));
    let under = gate(&t, -15e3).0.0;
    // the one that feeds has failed: what does the other one still hold back?
    let through = |t: &Toy| bench(t).broken("feeds shorted").skin(10e3).run().through_skin(1.0).1 * 1e6;
    let (second, none) = (through(&t), through(&torch_but(true, |c| c.wire_instead("leads"))));
    let ground = |t: &Toy| {
        fresh(bench(t))
            .broken("feeds shorted")
            .coin(t.touch[1], t.touch[0], 0.01)
            .coin(t.touch[0], t.minus, 0.01)
            .run()
            .drained()
    };
    let [a, b] = [ground(&t), ground(&torch_but(true, |c| c.wire_instead("leads")))];
    vec![
        told(
            [198],
            worse(with[0], bare[0]),
            format!("{:.1} V at the contact, and {:.0} V without it", with[0], bare[0]),
        ),
        told(
            [199],
            worse(with[1], bare[1]),
            format!("{:.1} V at the contact, and {:.0} V without it", with[1], bare[1]),
        ),
        told(
            [196],
            worse(lead.0.1, wire.0.1),
            format!("{:.2} V at the gate, and {:.2} V with a wire", lead.0.1, wire.0.1),
        ),
        told(
            [206],
            lead.1 < 0.09 && under > -0.09,
            format!("{:.2} V over the supply, and {:.2} V under ground: as much as the diodes drop", lead.1, -under),
        ),
        told(
            [197],
            worse(second, none),
            format!(
                "{second:.2} uA through the finger, and {none:.2} uA with a wire; from the contact to ground {a:.1} A, and {b:.1} A with a wire"
            ),
        ),
    ]
}

fn hums() -> Vec<Told> {
    // where it is the weakest: empty cells and dry skin
    let of = |t: &Toy, corner: Corner| {
        let b = bench(t).cells(2.7).skin(1e6).corner(corner).long(0.6, 1e-3);
        let r = b.hums(t.touch[1], MAINS, 50.0).run();
        let (gate, led) = (r.range(t.felt, 0.5), r.amps_range("led.anode", 0.5));
        ((gate.1 - gate.0) * 1e3, led.0 * 1e3, led.1 * 1e3)
    };
    let (good, bare) = (torch(), torch_but(true, |c| c.leave_out("second")));
    let (with, without) = (of(&good, Corner::Middle), of(&bare, Corner::Middle));
    let still = |t: &Toy| ENDS.map(|c| of(t, c)).iter().map(|r| r.1 / r.2).fold(1.0, f64::min);
    let (calm, flickers) = (still(&good), still(&bare));
    vec![
        told(
            [200],
            worse(with.0, without.0),
            format!("{:.0} mV at the gate, and {:.0} mV without it", with.0, without.0),
        ),
        // (with a threshold in the middle it does not flicker in either case, by some millivolts)
        told(
            [201],
            calm > 0.8 && flickers < 0.8,
            format!(
                "at its darkest {:.0} % of its brightest, and {:.0} % without it, with the highest threshold",
                calm * 100.0,
                flickers * 100.0
            ),
        ),
    ]
}

fn gate() -> Vec<Told> {
    let t = torch();
    let i = light(bench(&t).cells(2.7).skin(1e6).corner(Corner::Highs)) * 1e3;
    let less = torch_but(true, |c| c.instead("rest", Resistor::new(1e6)));
    let less = light(bench(&less).cells(2.7).skin(1e6).corner(Corner::Highs)) * 1e3;
    vec![told(
        [205],
        i > 1.0,
        format!("{i:.2} mA at 2.7 V with the highest threshold, and {less:.2} mA with 1 M in its place"),
    )]
}

/// An MMBTA06 with a gain of our choice: its datasheet says at least 100.
struct Bipolar(f64);

impl Part for Bipolar {
    type Pins = NpnPins;
    fn prefix(&self) -> &str {
        "Q"
    }
    fn footprint(&self) -> &str {
        ""
    }
    fn value(&self) -> String {
        "MMBTA06".into()
    }
    fn spice(&self) -> Option<&dyn Spice<NpnPins>> {
        Some(self)
    }
}

impl gruenspan::prelude::Spice<NpnPins> for Bipolar {
    fn spice(&self, p: &NpnPins, deck: &mut Deck) {
        let model = deck.model(format!("NPN(is=1e-14 bf={} rb=10 rc=0.5 cjc=6p cje=12p)", self.0));
        let (c, b, e) = (deck.net(p.collector), deck.net(p.base), deck.net(p.emitter));
        deck.element('Q', format!("{c} {b} {e} {model}"));
    }
}

fn bipolar() -> Vec<Told> {
    let with = |gain: f64| {
        let mut t = torch_but(true, |c| c.leave_out("switch"));
        let (gate, drain, source) = (t.pin("switch.gate"), t.pin("switch.drain"), t.pin("switch.source"));
        let q = t.c.part("bipolar", Bipolar(gain));
        t.c.join((q.base, gate));
        t.c.join((q.collector, drain));
        t.c.join((q.emitter, source));
        t
    };
    let t = with(100.0);
    let base = [2.7, 4.5, 5.5].map(|v| bench(&t).cells(v).skin(1e6).run().amps("bipolar.base") * 1e6);
    let [good, dry] = [10e3, 1e6].map(|s| light(bench(&t).skin(s)) * 1e3);
    let more = light(bench(&with(300.0)).skin(1e6)) * 1e3;
    let ends = base[0] >= 0.95 && base[2] <= 4.2;
    vec![
        told([211], ends, format!("{:.2}, {:.2} and {:.2} uA at 2.7, 4.5 and 5.5 V", base[0], base[1], base[2])),
        told([212], worse(dry, good), format!("{good:.2} mA with 10 k, {dry:.2} mA with 1 M")),
        told([213], worse(dry, more), format!("{dry:.2} mA with a gain of 100, {more:.2} mA with 300")),
    ]
}

fn others() -> Vec<Told> {
    let mut t = torch_but(true, |c| c.leave_out("switch"));
    let (gate, drain, source) = (t.pin("switch.gate"), t.pin("switch.drain"), t.pin("switch.source"));
    let q = t.c.part("small", Nmos2n7002);
    t.c.join((q.gate, gate));
    t.c.join((q.drain, drain));
    t.c.join((q.source, source));
    let good = torch();
    let share = |cells: f64, skin: f64| {
        light(bench(&t).cells(cells).skin(skin).corner(Corner::Highs))
            / light(bench(&good).cells(cells).skin(skin).corner(Corner::Highs))
    };
    let (old, dry, both) = (share(2.7, 10e3), share(4.5, 1e6), share(3.6, 1e6));
    vec![
        told(
            [216],
            old < 0.8,
            format!("{:.0} % of the light at 2.7 V with 10 k, with the highest threshold", old * 100.0),
        ),
        told(
            [217],
            // (it names no voltage. At 1.5 V each it just shines, and for most of their life cells have less)
            both < 0.8,
            format!(
                "{:.0} % of the light at 4.5 V with 1 M, with the highest threshold, and {:.0} % at 3.6 V",
                dry * 100.0,
                both * 100.0
            ),
        ),
    ]
}

/// What an AA cell holds at 25 mA, by eye from figure 6 of Energizer's Alkaline Handbook, in Ah.
const HOLDS: f64 = 3.0;

fn coins() -> Vec<Told> {
    let t = torch();
    let of = |skin: f64| light(bench(&t).skin(skin).long(10.0, 1e-2)) * 1e3;
    let (metal, wet) = (of(0.01), [of(1e3), of(100e3)]);
    // it falls from 1.5 to 0.9 V for each cell, as good as straight
    let hours: f64 =
        (0..6).map(|n| HOLDS / 6.0 / light(bench(&t).skin(0.01).cells(3.0 * (1.45 - 0.1 * f64::from(n))))).sum();
    vec![
        told([224], metal > 1.0, format!("{metal:.2} mA after 10 s")),
        told([225], wet.iter().all(|i| *i > 1.0), format!("{:.2} mA with 1 k, {:.2} mA with 100 k", wet[0], wet[1])),
        told([226], about(hours / 24.0, 14.0), format!("{:.0} days", hours / 24.0)),
    ]
}

/// Up to which skin does it still shine?
fn reach() -> Vec<Told> {
    let t = torch();
    let up_to = |cells: f64, c: Corner| {
        let full = light(bench(&t).cells(cells).skin(10e3).corner(c));
        edge(1e6, 1e8, |skin| light(bench(&t).cells(cells).skin(skin).corner(c).long(3.0, 5e-3)) > full / 2.0) / 1e6
    };
    let (middle, extreme) = (up_to(4.5, Corner::Middle), up_to(5.4, Corner::Lows));
    vec![
        told([229], about(middle, 7.0), format!("{middle:.1} M")),
        told([230], about(extreme, 16.0), format!("{extreme:.1} M")),
    ]
}

fn one_reversed() -> Vec<Told> {
    let (l, t) = (lamp(), torch());
    let held = |t: &Toy| bench(t).cells(1.5).behind(0.45).skin(10e3).run().amps("guard.drain") * 1e3;
    let shines = light(bench(&t).cells(1.5).behind(0.45).skin(10e3)) * 1e3;
    let (a, b) = (held(&l), held(&t));
    vec![
        told([234], shines < 0.1, format!("{shines:.4} mA")),
        // our controller is a resistor of 47 ohm, and its datasheet says nothing of what it takes at 1.5 V
        untold(
            235,
            format!("{b:.4} mA in the torch, and {a:.0} mA in the lamp, by a model that knows nothing of so little"),
        ),
    ]
}
