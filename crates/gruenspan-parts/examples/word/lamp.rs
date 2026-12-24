//! What the page says of the lamp.
use super::play::{Bench, NEVER, Toy, bench, edge, lamp, lamp_but};
use super::{ENDS, Told, about, most, number, told, untold, worse};
use gruenspan::prelude::*;
use gruenspan::sim::Wave;
use gruenspan_parts::*;

pub const PLAYS: &[fn() -> Vec<Told>] = &[
    shorts, sense, times, hand, range, needs, tired, guard, bounce, start, feeds, sparks, hums, led, fuse, leaks,
    zeners, direct,
];

/// Fresh cells: 1.6 V and 0.15 ohm each.
fn fresh(b: Bench) -> Bench {
    b.cells(4.8).behind(0.45)
}

/// While the radio sends, in all: 70 mA are in the controller's model already.
const SENDS: f64 = 0.345;

/// It sends for 5 ms, and the last of them is what is looked at. (For good it does not: the regulator would turn itself off.)
fn sending(b: Bench<'_>, ic: Pin) -> Bench<'_> {
    b.long(0.205, 1e-4).more(move |s| s.draw(ic, Wave::step(0.0, SENDS - 0.07, 0.2, 1e-4)))
}

fn shorts() -> Vec<Told> {
    let t = lamp();
    let coin = fresh(bench(&t)).coin(t.plus, t.minus, 0.01).run().drained();
    let of = |fault: &str| fresh(bench(&t)).broken(fault).run().drained();
    let [bulk, cin, ldo] = ["bulk shorted", "cin shorted", "ldo.input to gnd"].map(of);
    let guard: Vec<f64> = ["guard.gate to source", "guard.gate to drain", "guard.source to drain"].map(of).into();
    let guard = guard.into_iter().fold(0.0, f64::max);
    let board = fresh(bench(&t)).coin(t.rail, t.minus, 0.01).run().drained();
    let short = |i: f64| i > coin / 2.0;
    let i = [bulk, cin, ldo, board];
    let least = i.iter().copied().fold(f64::MAX, f64::min);
    let heat = least * least * 0.45;
    vec![
        told([10], short(bulk), format!("{bulk:.2} A, and a coin over the cells {coin:.2} A")),
        told([11], short(cin), format!("{cin:.2} A")),
        told([12], short(guard), format!("{guard:.3} A at most, whichever two of its pins are joined")),
        told([13], short(ldo), format!("{ldo:.2} A from its input to ground")),
        told([14], short(board), format!("{board:.2} A")),
        told([15], least > 2.0, format!("{least:.2} A")),
        told([16], heat > 5.1, format!("{heat:.0} W in the cells, and 5.1 W are what the standard for toys leaves")),
    ]
}

const SKINS: [f64; 5] = [0.01, 10e3, 100e3, 1e6, NEVER];

fn sense() -> Vec<Told> {
    let t = lamp();
    let mut out = vec![];
    let formula = |v: f64, skin: f64| v * 1e6 / (1.44e6 + skin);
    let mut off: f64 = 0.0;
    let mut touched = 0.0;
    for (volts, says) in [
        (3.3, [(30, 2.29), (33, 2.28), (35, 2.14), (37, 1.35), (39, 0.0)]),
        (3.0, [(32, 2.08), (34, 2.07), (36, 1.95), (38, 1.23), (41, 0.0)]),
    ] {
        for (skin, (row, said)) in SKINS.into_iter().zip(says) {
            let v = bench(&t).skin(skin).logic(volts).run().volts("ic.io3");
            if skin < NEVER {
                off = off.max((v / formula(volts, skin) - 1.0).abs());
            }
            if row == 30 {
                touched = v;
            }
            out.push(told([row], number(v, said, 0.01), format!("{v:.3} V")));
        }
    }
    out.push(told([27], off < 0.05, format!("{:.1} % off at most", off * 100.0)));
    let worst = ENDS.map(|c| bench(&t).skin(0.01).corner(c).logic(3.3).run().volts("ic.io3"));
    // all high is not the worst for a divider: the two above low, the one below high
    let worst = worst
        .into_iter()
        .chain((0..12).map(|n| bench(&t).skin(0.01).corner(Corner::Mixed(n)).logic(3.3).run().volts("ic.io3")));
    let worst = worst.fold(0.0, f64::max);
    out.push(told([31], number(worst, 2.35, 0.01), format!("{worst:.3} V in the worst of 15 mixtures")));
    let at = edge(1e6, 1e7, |skin| bench(&t).skin(skin).logic(3.3).long(3.0, 2e-3).run().volts("ic.io3") > 0.8);
    out.push(told([42], about(at, 2.7e6), format!("{:.2} M", at / 1e6)));
    out.push(told([49], touched < 0.75 * 3.3, format!("{touched:.2} V, and it takes 2.48 V")));
    out
}

fn times() -> Vec<Told> {
    let t = lamp();
    let pin = t.pin("ic.io3");
    let on = bench(&t).skin(1e6).held(0.5, 1e3).logic(3.3).run();
    let on = on.after(on.t.of(pin), 0.5, 0.02, |v| v > 0.8).unwrap_or(f64::NAN);
    let off = [10e3, 100e3, 1e6].map(|skin| {
        let r = bench(&t).skin(skin).held(-1.0, 1.0).long(2.0, 1e-3).logic(3.3).run();
        r.after(r.t.of(pin), 1.0, 0.02, |v| v < 0.5).unwrap_or(f64::NAN)
    });
    vec![
        told([44], about(on, 0.06), format!("{:.0} ms until the mean of 20 ms is over 0.8 V", on * 1e3)),
        told(
            [45],
            about(off[0], 0.2),
            format!("{:.0}, {:.0} and {:.0} ms after 10 k, 100 k and 1 M", off[0] * 1e3, off[1] * 1e3, off[2] * 1e3),
        ),
    ]
}

/// What flows through whoever holds on, with a good contact and a bad one.
fn hand() -> Vec<Told> {
    let t = lamp();
    let of = |fault: Option<&str>| {
        let runs = [10e3, 100e3, 1e6].map(|skin| {
            let b = bench(&t).skin(skin).held(0.5, 1e3).logic(3.3).long(1.5, 1e-3);
            match fault {
                Some(f) => b.broken(f),
                None => b,
            }
            .run()
            .through_skin(0.5)
        });
        let most = runs.iter().map(|r| r.0).fold(0.0, f64::max);
        let rest = runs.iter().map(|r| r.1).fold(0.0, f64::max);
        (most, rest)
    };
    let row = |row: u16, said: f64, (peak, rest): (f64, f64)| {
        told(
            [row],
            most(&[peak, rest], said),
            format!(
                "{:.2} uA for good, and {:.0} uA in the first moment, out of the capacitor at the dome",
                rest * 1e6,
                peak * 1e6
            ),
        )
    };
    vec![
        row(51, 2.3e-6, of(None)),
        row(52, 2.7e-6, of(Some("feeds shorted"))),
        row(53, 2.7e-6, of(Some("leads shorted"))),
    ]
}

/// The controller's supply while the radio sends.
fn supply(t: &Toy, cells: f64, behind: f64, corner: Corner) -> f64 {
    let ic = t.pin("ic.v33");
    sending(bench(t).cells(cells).behind(behind).corner(corner), ic).run().range(ic, 0.204).0
}

fn range() -> Vec<Told> {
    let t = lamp();
    let low = ENDS.map(|c| supply(&t, 3.4, 0.001, c));
    let high = ENDS.map(|c| supply(&t, 5.5, 0.001, c));
    let within = |v: &[f64]| v.iter().all(|v| (3.0..=3.6).contains(v));
    let show = |v: &[f64]| v.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(", ");
    // more and more, and who is the first that does not stand it, of those that do with 5 V? (The cells as they are put in, with their own ohms.)
    let falls = |cells: f64| {
        let runs = ENDS.map(|c| bench(&t).cells(cells).behind(0.45).skin(10e3).corner(c).run().t);
        let report = gruenspan::sim::stands(&runs, (1.0, 1.5));
        let mut names: Vec<_> = report.failed().map(|c| c.path.clone()).collect();
        names.dedup();
        names
    };
    let calm = falls(5.0);
    let first = [5.5, 6.0, 6.6, 7.2, 8.0].into_iter().find_map(|v| {
        let new: Vec<_> = falls(v).into_iter().filter(|n| !calm.contains(n)).collect();
        (!new.is_empty()).then(|| (v, new.join(", ")))
    });
    let first = first.unwrap_or((8.0, "nobody".into()));
    let below = supply(&t, 3.2, 0.001, Corner::Middle);
    let guard = [3.4, 4.5].map(|v| {
        let ic = t.pin("ic.v33");
        let r = sending(bench(&t).cells(v).behind(0.001), ic).run();
        (r.node(t.plus) - r.node(t.rail)) * 1e3
    });
    vec![
        told([54], within(&low), format!("the controller gets {} V while it sends", show(&low))),
        told([55], within(&high), format!("the controller gets {} V", show(&high))),
        // (the controller goes with it, by 30 mV that our regulator gives too much as it starts)
        told(
            [56],
            first.1.contains("ldo"),
            format!("at {} V this does not stand it: {}; at 5 V: {}", first.0, first.1, calm.join(", ")),
        ),
        told([61], below < 3.0, format!("at 3.2 V it gets {below:.2} V")),
        told(
            [67],
            guard.iter().any(|v| (15.0..=37.5).contains(v)),
            format!("{:.0} mV at 3.4 V, {:.0} mV at 4.5 V", guard[0], guard[1]),
        ),
    ]
}

fn needs() -> Vec<Told> {
    let t = lamp();
    let at = |corner: Corner| edge(4.0, 3.0, |v| supply(&t, v, 0.001, corner) >= 3.0);
    let (middle, highs) = (at(Corner::Middle), at(Corner::Highs));
    let calm = edge(4.0, 2.5, |v| bench(&t).cells(v).behind(0.001).long(0.4, 1e-3).run().volts("ic.v33") >= 3.0);
    vec![
        told([68], number(middle, 3.34, 0.01), format!("{middle:.2} V, and {highs:.2} V with all at its highest")),
        told([69], calm < middle - 0.05, format!("{calm:.2} V while it does not send")),
    ]
}

fn tired() -> Vec<Told> {
    let t = lamp();
    // 3.4 V at the holder with 0.345 A and the rest
    let open = [0.5, 1.0].map(|r| {
        edge(5.0, 3.0, |v| {
            let ic = t.pin("ic.v33");
            sending(bench(&t).cells(v).behind(r), ic).run().node(t.plus) >= 3.4
        })
    });
    let nimh = ENDS.map(|c| supply(&t, 3.6, 0.1, c));
    let least = nimh.iter().copied().fold(f64::MAX, f64::min);
    vec![
        told([71], open.iter().all(|v| about(*v, 3.6)), format!("{:.2} to {:.2} V", open[0], open[1])),
        told(
            [72],
            open.iter().all(|v| about(*v / 3.0, 1.2)),
            format!("{:.2} to {:.2} V", open[0] / 3.0, open[1] / 3.0),
        ),
        told([73], least >= 3.0, format!("three of 1.2 V behind 0.1 ohm in all: {least:.2} V while it sends")),
    ]
}

fn guard() -> Vec<Told> {
    let t = lamp();
    let r = bench(&t).cells(-4.8).run();
    let (rail, back) = (r.node(t.rail), r.amps("guard.drain"));
    let drop = |t: &Toy| {
        // (soon after the cells are in: what is open here has 1 G to ground, which in the end pulls the gate as well)
        let r = bench(t).long(0.05, 1e-4).run();
        (r.node(t.plus) - r.node(t.rail), r.volts("guard.gate"))
    };
    let (with, without) = (drop(&t), drop(&lamp_but(|c| c.leave_out("guard_r"))));
    let fails = |t: &Toy| bench(t).behind(0.45).broken("guard.gate to source").run().drained() - 0.07;
    let (held, bare) = (fails(&t), fails(&lamp_but(|c| c.wire_instead("guard_r"))));
    vec![
        told([78], rail > -0.1 && back.abs() < 1e-3, format!("{rail:.3} V behind it, {:.2} uA", back.abs() * 1e6)),
        told(
            [79],
            worse(with.0, without.0),
            format!(
                "gate at {:.2} V and {:.0} mV lost; without it {:.2} V and {:.0} mV",
                with.1,
                with.0 * 1e3,
                without.1,
                without.0 * 1e3
            ),
        ),
        told([80], worse(held.max(1e-3), bare), format!("nothing more to see; with a wire {bare:.1} A")),
    ]
}

fn bounce() -> Vec<Told> {
    let longest = |t: &Toy| {
        edge(1e-5, 0.1, |long| {
            let r = bench(t).behind(0.1).long(0.5, 1e-4).run_loose(0.3, long);
            r.range(t.pin("ic.v33"), 0.29).0 >= 3.0
        })
    };
    let (with, without) = (longest(&lamp()), longest(&lamp_but(|c| c.leave_out("bulk"))));
    vec![told(
        [81],
        worse(without, with),
        format!("{:.2} ms, and {:.2} ms without it, while the radio does not send", with * 1e3, without * 1e3),
    )]
}

fn start() -> Vec<Told> {
    // how long has the supply been there when the module is let go?
    let waits = |t: &Toy| {
        let r = bench(t).long(0.1, 1e-5).run();
        let good = r.after(r.t.of(t.pin("ic.v33")), 0.0, 0.0, |v| v >= 3.0).unwrap_or(f64::NAN);
        let goes = r.after(r.t.of(t.pin("ic.en")), 0.0, 0.0, |v| v >= 0.75 * 3.28).unwrap_or(f64::NAN);
        goes - good
    };
    let (with, without) = (waits(&lamp()), waits(&lamp_but(|c| c.leave_out("wait"))));
    let straps = [("strap2", "ic.io2"), ("strap8", "ic.io8"), ("strap9", "ic.io9")];
    let left = straps.map(|(r, pin)| bench(&lamp_but(|c| c.leave_out(r))).run().volts(pin));
    vec![
        told(
            [91],
            with > 50e-6 && without < 50e-6,
            format!(
                "{:.1} ms after its supply, and {:.3} ms without the capacitor; it takes 0.05 ms",
                with * 1e3,
                without * 1e3
            ),
        ),
        // Espressif asks for a resistor at IO9 as well, and does not say what goes wrong without: nothing here can tell
        untold(
            92,
            format!(
                "without theirs IO2 is at {:.2} V, IO8 at {:.2} V, and IO9 at {:.2} V, as the chip pulls it up itself. Its maker asks for one there all the same",
                left[0], left[1], left[2]
            ),
        ),
    ]
}

fn feeds() -> Vec<Told> {
    let (t, none) = (lamp(), lamp_but(|c| c.leave_out("feeds")));
    let touched = |t: &Toy| bench(t).skin(10e3).run().volts("ic.io3");
    let (with, without) = (touched(&t), touched(&none));
    let coin = |t: &Toy| {
        let calm = bench(t).behind(0.45).run().amps("guard.drain");
        bench(t).behind(0.45).coin(t.touch[0], t.minus, 0.01).run().amps("guard.drain") - calm
    };
    let (held, bare) = (coin(&t), coin(&lamp_but(|c| c.wire_instead("feeds"))));
    let gone = |t: &Toy| bench(t).skin(1e6).held(-1.0, 1.0).long(2.5, 1e-3).run().volts("ic.io3");
    let (rests, stays) = (gone(&t), gone(&lamp_but(|c| c.leave_out("rest"))));
    vec![
        told([93], worse(without.max(0.01), with), format!("{with:.2} V while held, and {without:.2} V without it")),
        told(
            [94, 132],
            worse(held.abs().max(20e-6), bare),
            format!("{:.0} uA into a coin to ground, and {bare:.2} A with the dome directly on 3.3 V", held * 1e6),
        ),
        told(
            [101],
            worse(rests.max(0.08), stays),
            format!("{rests:.2} V 1.5 s after letting go, and {stays:.2} V without it"),
        ),
    ]
}

fn sparks() -> Vec<Told> {
    let short = |t: &Toy, at: usize, volts: f64| {
        bench(t).long(0.52, 2e-5).spark(t.touch[at], volts).run().range(t.touch[at], 0.5)
    };
    let t = lamp();
    let one = [0, 1].map(|at| short(&t, at, 15e3).1);
    let calm = bench(&t).run().node(t.touch[0]);
    let gone = ["first", "second"].map(|c| lamp_but(|b| b.leave_out(c)));
    let bare = [short(&gone[0], 0, 15e3).1, short(&gone[1], 1, 15e3).1];
    let pin = |t: &Toy, volts: f64| bench(t).long(0.7, 2e-5).spark(t.touch[1], volts).run().range(t.pin("ic.io3"), 0.5);
    let (up, no_up) = (pin(&t, 15e3).1, pin(&lamp_but(|c| c.leave_out("up")), 15e3).1);
    let (down, no_down) = (pin(&t, -15e3).0, pin(&lamp_but(|c| c.leave_out("down")), -15e3).0);
    let into = |t: &Toy| bench(t).long(0.52, 2e-5).spark(t.touch[1], 15e3).run().amps_range("up.anode", 0.5).1;
    let (lead, wire) = (into(&t), into(&lamp_but(|c| c.wire_instead("leads"))));
    vec![
        told([96], worse(one[0], bare[0]), format!("{:.1} V at the dome, and {:.0} V without it", one[0], bare[0])),
        told([97], worse(one[1], bare[1]), format!("{:.1} V at the dome, and {:.0} V without it", one[1], bare[1])),
        told(
            [98],
            about(one[1], 22.0) && about(one[0] - calm, 22.0),
            format!("{:.1} V, and at the other dome {:.1} V over what it had", one[1], one[0] - calm),
        ),
        told([100], worse(lead, wire), format!("{:.2} mA into the diode, and {wire:.1} A with a wire", lead * 1e3)),
        told([103], worse(up, no_up), format!("{up:.2} V at the pin, and {no_up:.2} V without it")),
        told([104], worse(-down, -no_down), format!("{down:.2} V at the pin, and {no_down:.2} V without it")),
    ]
}

/// 230 V through some 10 pF, from the wall to whoever holds on and back: 1 uA at its peak. Our estimate.
pub const MAINS: f64 = 1e-6;

fn hums() -> Vec<Told> {
    let swing = |t: &Toy, amps: f64, hertz: f64| {
        let r = bench(t).skin(1e6).long(0.6, 0.05 / hertz).hums(t.touch[1], amps, hertz).run();
        let (low, high) = r.range(t.pin("ic.io3"), 0.5);
        high - low
    };
    let t = lamp();
    let (with, without) = (swing(&t, MAINS, 50.0), swing(&lamp_but(|c| c.leave_out("second")), MAINS, 50.0));
    let (fine, coarse) = (swing(&t, 1e-4, 1e3), swing(&lamp_but(|c| c.leave_out("keeps")), 1e-4, 1e3));
    vec![
        told(
            [99],
            worse(with, without),
            format!("{:.0} mV of hum at the pin, and {:.0} mV without it", with * 1e3, without * 1e3),
        ),
        told(
            [107],
            worse(fine, coarse),
            format!("{:.1} mV of 1 kHz at the pin, and {:.1} mV without it", fine * 1e3, coarse * 1e3),
        ),
    ]
}

fn led() -> Vec<Told> {
    let drive = |t: &Toy, fault: Option<&str>| {
        let at = t.pin("ic.io10");
        let b = bench(t).long(0.2, 1e-3).logic(3.3).more(move |s| s.drive(at, Wave::Steady(3.3)));
        let r = match fault {
            Some(f) => b.broken(f),
            None => b,
        }
        .run();
        (r.amps("led.anode"), r.volts("led.anode"), r.amps("led_r.a"))
    };
    let t = lamp();
    let (i, v, _) = drive(&t, None);
    let twice = drive(&lamp_but(|c| c.instead("led_r", Resistor::new(440.0))), None).0;
    let short = drive(&t, Some("led shorted")).2;
    vec![
        told([24], about(i, 6e-3), format!("{:.2} mA", i * 1e3)),
        told([25], about(v, 1.95), format!("{v:.2} V")),
        told(
            [108],
            (0.4..=0.6).contains(&(twice / i)),
            format!("twice the ohms give {:.0} % of the current", 100.0 * twice / i),
        ),
        told([109], number(short, 15e-3, 1e-3), format!("{:.1} mA", short * 1e3)),
    ]
}

fn fuse() -> Vec<Told> {
    let t = lamp();
    // so many ohms that fresh cells and it turn no more than 5.1 W into heat, whatever is shorted
    let ohm = 4.8 * 4.8 / 5.1 - 0.45;
    let gets = supply(&t, 4.5, 0.45 + ohm, Corner::Middle);
    let one = supply(&t, 4.5, 0.45 + 1.0, Corner::Middle);
    vec![told(
        [115, 116],
        gets < 3.0,
        format!(
            "it would take {ohm:.1} ohm to keep a short below 5.1 W, and with them the controller gets {gets:.2} V as the radio sends (with 1 ohm {one:.2} V)"
        ),
    )]
}

fn leaks() -> Vec<Told> {
    let t = lamp();
    let at = t.felt;
    let with = bench(&t).skin(1e6).logic(3.3).more(move |s| s.draw(at, Wave::Steady(1e-6))).run().volts("ic.io3");
    let mut d = lamp();
    let half = d.c.node("half");
    let d = d.and("high", Resistor::new(1e6), move |p, t| vec![(p.a.into(), t.plus), (p.b.into(), half)]).and(
        "low",
        Resistor::new(1e6),
        move |p, t| vec![(p.a.into(), half), (p.b.into(), t.minus)],
    );
    let always = bench(&d).run().amps("high.a");
    vec![
        told([122], with < 0.95 * 1.35, format!("{with:.2} V in the place of 1.35 V")),
        told([133], always > 1e-7, format!("{:.2} uA through two of 1 M", always * 1e6)),
    ]
}

fn zeners() -> Vec<Told> {
    let at_sense = lamp_but(|c| c.leave_out("up"))
        .and("zener", Zener5v6, |p, t| vec![(p.anode.into(), t.minus), (p.cathode.into(), t.felt)]);
    let pin =
        bench(&at_sense).long(0.7, 2e-5).spark(at_sense.touch[1], 15e3).run().range(at_sense.pin("ic.io3"), 0.5).1;
    let over = lamp().and("zener", Zener5v6, |p, t| vec![(p.anode.into(), t.minus), (p.cathode.into(), t.rail)]);
    let conducts = ENDS.map(|c| bench(&over).cells(5.4).corner(c).run().amps("zener.cathode") * 1e3);
    let series = lamp_but(|c| {
        c.leave_out("guard");
        c.leave_out("guard_r");
    })
    .and("diode", SchottkySs34, |p, t| vec![(p.anode.into(), t.plus), (p.cathode.into(), t.rail)]);
    let least = |t: &Toy| edge(4.5, 3.0, |v| supply(t, v, 0.001, Corner::Middle) >= 3.0);
    let costs = least(&series) - least(&lamp());
    vec![
        told([123], pin > 3.6, format!("{pin:.2} V at the pin")),
        told(
            [125],
            conducts[0] > 0.1,
            format!("{:.2} mA at 5.4 V, and {:.1} mA if it is one of the lowest", conducts[0], conducts[1]),
        ),
        told([126], (0.285..=0.42).contains(&costs), format!("{costs:.2} V")),
    ]
}

fn direct() -> Vec<Told> {
    let t = lamp();
    let one = bench(&t).cells(1.5).behind(0.45).skin(10e3).run();
    vec![told([233], one.volts("ic.v33") < 3.0, format!("the controller gets {:.2} V", one.volts("ic.v33")))]
}
