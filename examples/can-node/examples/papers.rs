//! The papers that come with a device, written by the device: how far it goes, what each fault does, how to find it. Nobody has typed
//! a line of `papers.md`. It takes about a minute.
use can_node::scenes::{broken, car, guest, node, scenes, talk_of_two, three};
use gruenspan::Node;
use gruenspan::fault::sabotage;
use gruenspan_worlds::{car_12v, truck_24v};

fn main() -> Result<(), String> {
    let mut out = String::from(
        "# The papers of can-node\n\nWritten by `cargo run --release -p can-node --example papers` from the circuit and its \
         [scenes](src/scenes.rs). As good as the models are, and in the middle of all tolerances but where a scene says otherwise.\n\n",
    );
    let mut say = |text: &str| out += text;

    let (c, p) = node();
    let car = car(&c, &p);
    let reach = car.reach()?;
    say("## How far it goes\n\nEach of these alone, with all others as on any day:\n\n");
    reach.iter().for_each(|r| say(&format!("- {r}\n")));
    let search = car.trouble(&reach, 64)?;
    say("\nHarmless one by one, and too much together:\n\n");
    search.troubles.iter().for_each(|t| say(&format!("- {t}\n")));
    say(&format!(
        "\n{} combinations were tried. That no other is here is no proof that there is none.\n",
        search.tried
    ));

    say("\n## Where it lives\n\n");
    say(
        "Sent to [places](../../crates/gruenspan-worlds/src/lib.rs) that know nothing of it. \"asked\" is played with all values in the \
         middle, at their lowest and at their highest; how far it goes, in the middle.\n",
    );
    let guest = guest(&c, &p);
    for place in [car_12v(), truck_24v()] {
        say(&format!("\n### {}\n\n{}", place.name, place.receive(&guest)?));
    }

    let s = broken(&c, &p)?;
    let names: Vec<_> = scenes(&c, &p).into_iter().map(|s| s.name).collect();
    let first = s.to_string().lines().next().unwrap_or_default().to_string();
    say(&format!("\n## What breaks it\n\nIn the scenes {}: {first}.\n\n{}", names.join(", "), s.effects()));
    say("\n## What nobody misses, and why\n\n");
    s.answers().iter().for_each(|(fault, why)| say(&format!("- {fault}: {why}\n")));
    s.questions().iter().for_each(|fault| say(&format!("- {fault}: **nobody knows why**\n")));
    say(&format!("\nNobody can tell of: {}.\n", s.untold().join(", ")));

    let points: [(&str, Node); 7] = [
        ("12V at the plug", p.plug.battery.into()),
        ("H at the plug", p.plug.high.into()),
        ("L at the plug", p.plug.low.into()),
        ("IGN at the plug", p.plug.ignition.into()),
        ("EN", p.mcu.en),
        ("BOOT", p.mcu.boot),
        ("3V3", p.logic),
    ];
    let guide = s.guide(&c, 0, &points);
    say(
        "\n## How to find a fault\n\nWith a voltmeter at the plug and the pads on the back, while the node works and the ignition is on. The voltages are those between two words.\n\n",
    );
    say(&guide.to_string());
    say(&format!("\n{:.1} suspects are left on average.", guide.left));
    if let Some((left, net)) = &guide.more {
        say(&format!(" One more pad would help the most at {net}: {left:.1} would be left.\n"));
    }

    let (c, nodes) = three();
    let s = sabotage(&c, &[talk_of_two(&c, &nodes)], &c.faults("front."))?;
    say(
        "\n## Three on one bus\n\nThe node in front is broken, and the other two want to talk. These faults keep them from it:\n\n",
    );
    for case in s.cases.iter().filter(|c| c.scenes.iter().flatten().any(|v| !v.unmet.is_empty())) {
        say(&format!("- {}\n", case.faults.join(", ")));
    }
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/papers.md");
    std::fs::write(file, out.trim_end().to_string() + "\n").map_err(|e| format!("{file}: {e}"))
}
