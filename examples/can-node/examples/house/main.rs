//! The test before it leaves the house.
//!
//! Some parts break unnoticed: the board works as on the first day, until the cells are put in the wrong way round. When somebody who was to build two toys read [which these are](../../../../crates/gruenspan-parts/examples/page/main.rs), they thought of two tests at once. So let the circuit look for them: the fewest things that one
//! can do to a finished board from outside, with a supply and a meter, that show every fault which sleeps, and that a good board stands. *Dead if* a person with the page in hand finds as few tests that show as much, or if what they need cannot be reached from outside.
//!
//! Written down before there was a tool, and before we had seen what sleeps in can-node:
//!
//! **Which boards?** The torch and the lamp in a child's hand, and can-node in a car.
//!
//! **Which faults?** Those that `gruenspan::page` calls asleep: on an ordinary day nobody notices, and something that happens there shows them. What nobody ever notices is not asked for, and neither is what breaks two guards at once. Apart from that we look at the guards of can-node of which there are two.
//!
//! **What may one do?** Somebody at a bench has a supply from 0 to 30 V that can be clipped on either way round, the resistors 1 ohm, 100 ohm and 10 kohm to put in series with it, a wire, and a meter (1 %, and 1 uA or 1 mV; 10 Mohm). They reach what the board shows: the toys' contacts and the clips for their cells, can-node's plug and
//! the pads on its back. No program runs. One clip is at ground, the other one wherever they like, and two points may be joined. After three seconds, give or take a tenth, they read what the supply gives and the voltage at each point. That is one test.
//!
//! **When does a board pass?** Each reading has limits, from 60 good boards with mixed tolerances, and a tenth of that range and the meter's error on each side.
//!
//! **Who is the judge?** 300 other good boards, and 30 boards with each fault, all with tolerances that nobody has seen. A fault is shown if each of the 30 is found.
//!
//! **Against whom?** Two who do not know what for. They get the board's parts, the list of faults that sleep, with what comes of each, and the same bench. They write down their tests, and the same judge plays them. Limits they do not have to give: they come from the 60 good boards as well.
//!
//! **Added when we had seen the first answer:** one test for all of the torch, that told a broken transistor from a good one by some millivolts at 60 nA. No datasheet says what a diode has there, only our model does. So a fault counts as shown only if a reading is clearly beyond its limit, by a quarter of a volt or by half
//! as much current again and 5 uA. For the two persons as well.
//!
//! The idea is dead if one of these is so:
//! - fewer than half of the faults on the three boards can be shown from outside;
//! - more than 3 of 300 good boards are called broken, or a good one gets more than its parts stand;
//! - on none of the three boards the tool beats the better one of the two: more faults shown, or as many with fewer tests.
//!
//! Our guess: for the torch two tests, and the persons have the same two. For the lamp three, and one of its faults stays hidden, as nobody can say what a gate does that hangs in the air; the persons miss the transistor that never quite turns on. In can-node a dozen faults or more sleep, and half of them can be shown; the
//! persons find a third. Of its guards that are there twice the capacitors can be told by the time that they take, and the surge stoppers cannot. So the idea lives, on can-node alone.
//!
//! **What came of it.** In can-node three faults sleep and not a dozen, as its guards are there twice, so there are twelve on the three boards. Both persons ([one](person1.tsv), [two](person2.tsv)) have the same four tests, which show ten of them. The tool needed five for the toys alone. It has lost on both, and even the best tool could do no more than draw:
//! what is left is a filter's capacitor, which no reading after three seconds sees, and a gate that hangs in the air. So the idea is dead, by the third rule. We stopped its search on can-node before it had ended: with a wire there were some 27000 things to do.
//!
//! Then it was given what the persons do: first without a wire, and then one more wire in what is promising. [Now it has](tool.tsv) the same four tests as they, and can-node takes it eight minutes on four cores. No good board of 300 is called broken by any of the three. Of the guards that are there twice it shows none, neither after three seconds nor after one.
//!
//! `house` looks for tests for all three boards, `house torch lamp node` for some of them, `house twice` for the guards that are there twice, and `house judge person1.tsv` plays those of a table.
use can_node::scenes::node;
use gruenspan::fault::Fault;
use gruenspan::proof::{Bench, Doing, Reads};
use gruenspan::sim::Corner;
use gruenspan::{Block, Circuit};

#[path = "../../../../crates/gruenspan-parts/examples/hand/toys.rs"]
mod toys;

/// What sleeps, as `gruenspan::page` has found it: in the toys (`examples/page/*.md`), and in can-node with `page::asleep` in `car_12v`.
const TORCH: &[&str] = &["guard.gate to drain", "guard.source to drain", "feeds shorted"];
const LAMP: &[&str] = &[
    "guard.gate open",
    "guard.source to drain",
    "guard.gate to source",
    "guard_r open",
    "guard.gate to drain",
    "feeds shorted",
];
const CAN: &[&str] = &["input.reverse shorted", "ear.filter open", "twin.divider.high shorted"];
/// Of these there are two, so that nobody ever notices that one is gone.
const TWICE: &[&str] = &[
    "input.surge open",
    "input.surge2 open",
    "input.bulk open",
    "input.bulk2 open",
    "bus.guard.one open",
    "bus.guard.two open",
    "bus.guard.gnd open",
    "bus.guard2.one open",
    "bus.guard2.two open",
    "bus.guard2.gnd open",
];

/// The supply's knob, the resistors and the seconds.
const VOLTS: [f64; 22] = [
    1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.5, -4.5, 6.0, -6.0, 9.0, -9.0, 12.0, -12.0, 16.0, -16.0, 20.0, -20.0, 25.0,
    -25.0, 30.0, -30.0,
];
const OHMS: [f64; 3] = [1.0, 100.0, 10e3];
const AFTER: f64 = 3.0;

fn faults(c: &Circuit, names: &[&str]) -> Vec<Fault> {
    let all = c.faults("");
    let find = |name: &&str| *all.iter().find(|f| f.name(c) == **name).unwrap_or_else(|| panic!("no fault {name}"));
    names.iter().map(find).collect()
}

/// A board on the table, and what sleeps in it.
struct Board<'a> {
    name: &'static str,
    circuit: &'a Circuit,
    bench: Bench<'a>,
    asleep: &'static [&'static str],
}

fn search(b: &Board, names: &[&str]) -> Result<(), String> {
    let found = b.bench.search(&faults(b.circuit, names), (60, 10))?;
    println!("# {}: {found}", b.name);
    let hidden: Vec<_> = found.hidden.iter().map(|n| names[*n]).collect();
    println!("# hidden: {}", if hidden.is_empty() { "none".into() } else { hidden.join(", ") });
    for (test, shows) in found.tests.iter().zip(&found.shows) {
        let Doing { at, volts, behind, joined } = test.doing;
        let name = |p| b.bench.name(p);
        let joined = joined.map_or(String::new(), |(p, q)| format!("{}+{}", name(p), name(q)));
        let shows: Vec<_> = shows.iter().map(|n| names[*n]).collect();
        let why = b.bench.says(test);
        println!("{}\t{}\t{volts}\t{behind}\t{joined}\t{}\t{why}", b.name, name(at), shows.join("; "));
    }
    Ok(())
}

/// Boards that nobody has seen: 300 good ones, and 30 with each fault.
const GOOD: u32 = 300;
const BAD: u32 = 30;

/// Tests from a table, whoever has written them: do they hurt a good board, how many good boards do they call broken, and what do they find?
fn judge(b: &Board, table: &str) -> Result<(), String> {
    let mut doings = vec![];
    for row in table.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[0] == b.name) {
        let point = |name: &str| b.bench.point(name.trim()).ok_or(format!("{}: nobody reaches {name}", b.name));
        let number = |text: &str| text.trim().parse::<f64>().map_err(|e| format!("{text}: {e}"));
        let joined = match row[4].trim().split_once('+') {
            None => None,
            // (D+ has a plus in its name)
            Some(_) => {
                let cut = |(i, _): (usize, &str)| Some((point(&row[4][..i]).ok()?, point(&row[4][i + 1..]).ok()?));
                Some(row[4].match_indices('+').find_map(cut).ok_or(format!("{}: cannot join {}", b.name, row[4]))?)
            }
        };
        doings.push(Doing { at: point(row[1])?, volts: number(row[2])?, behind: number(row[3])?, joined });
    }
    println!("## {}: {} tests", b.name, doings.len());
    let mut kept = vec![];
    for (doing, hurts) in doings.iter().zip(b.bench.hurts(&doings)?) {
        match hurts {
            None => kept.push(*doing),
            Some(what) => println!("- {}: **a good board does not stand it:** {what}", b.bench.tell(doing)),
        }
    }
    let tests: Vec<_> = b.bench.limits(&kept, &Corner::all(60))?.into_iter().flatten().collect();
    let good: Vec<_> = (0..GOOD).map(|i| (None, Corner::Mixed(5000 + i))).collect();
    let alarms = b.bench.reads(&tests, &good)?.iter().filter(|r| r.iter().any(|x| *x != Some(Reads::Fits))).count();
    let all = faults(b.circuit, b.asleep);
    let bad: Vec<_> = all.iter().flat_map(|f| (0..BAD).map(|i| (Some(*f), Corner::Mixed(9000 + i)))).collect();
    let read = b.bench.reads(&tests, &bad)?;
    let found = |rows: &[Vec<Option<Reads>>], by: &dyn Fn(usize) -> bool| {
        rows.iter().filter(|r| r.iter().enumerate().any(|(n, x)| by(n) && *x == Some(Reads::FarOff))).count()
    };
    let rows: Vec<_> = read.chunks(BAD as usize).collect();
    for (n, test) in tests.iter().enumerate() {
        let shows = b.asleep.iter().zip(&rows).filter(|(_, r)| found(r, &|m| m == n) == BAD as usize);
        println!("- {}\n  shows {}", b.bench.says(test), shows.map(|s| *s.0).collect::<Vec<_>>().join(", "));
    }
    let told: Vec<_> = b.asleep.iter().zip(&rows).map(|(name, r)| (name, found(r, &|_| true))).collect();
    let sure = told.iter().filter(|t| t.1 == BAD as usize).count();
    println!(
        "- shown: {sure} of {}, by {} tests; {alarms} of {GOOD} good boards called broken",
        told.len(),
        tests.len()
    );
    told.iter().filter(|t| t.1 < BAD as usize).for_each(|(name, n)| println!("- {name}: {n} of {BAD}"));
    println!();
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let torch = toys::Torch { guard: true }.build(&mut a);
    let lamp = toys::Lamp { guard: true }.build(&mut b);
    let (c, p) = node();
    let table = |c| Bench::new(c, &VOLTS, &OHMS, AFTER);
    let of_torch = table(&a).reaches("plus", torch.plus).reaches("minus", torch.minus);
    let of_torch = of_torch.reaches("contact A", torch.contacts[0]).reaches("contact B", torch.contacts[1]);
    let of_lamp = table(&b).reaches("plus", lamp.plus).reaches("minus", lamp.minus);
    let of_lamp = of_lamp.reaches("dome A", lamp.domes[0]).reaches("dome B", lamp.domes[1]);
    let of_node = table(&c).reaches("12V", p.plug.battery).reaches("GND", p.plug.gnd);
    let of_node = of_node.reaches("IGN", p.plug.ignition).reaches("H", p.plug.high).reaches("L", p.plug.low);
    let pads = ["EN", "BOOT", "D-", "D+", "3V3"].into_iter().zip(&p.pads);
    let of_node = pads.fold(of_node, |b, (name, pad)| b.reaches(name, pad.pad));
    let boards = [
        Board { name: "torch", circuit: &a, bench: of_torch, asleep: TORCH },
        Board { name: "lamp", circuit: &b, bench: of_lamp, asleep: LAMP },
        Board { name: "node", circuit: &c, bench: of_node, asleep: CAN },
    ];
    match &args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["twice"] => search(&boards[2], TWICE),
        // (after another time)
        ["twice", after] => {
            let [.., mut node] = boards;
            node.bench.after = after.parse().map_err(|e| format!("{after}: {e}"))?;
            search(&node, TWICE)
        }
        ["judge", files @ ..] => files.iter().try_for_each(|file| {
            println!("# {file}\n");
            let table = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            boards.iter().try_for_each(|b| judge(b, &table))
        }),
        names => {
            println!("board\tpoint\tvolts\tohm\tjoined\tshows\twhy");
            let asked = |b: &&Board| names.is_empty() || names.contains(&b.name);
            boards.iter().filter(asked).try_for_each(|b| search(b, b.asleep))
        }
    }
}
