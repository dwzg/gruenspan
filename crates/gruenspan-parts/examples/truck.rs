//! Which input lets a supply live in a truck? Five surge stoppers, each with five bulk capacitors, and all that a truck does. A minute.
use gruenspan::prelude::*;
use gruenspan_parts::*;
use gruenspan_worlds::truck_24v;

fn main() -> Result<(), String> {
    let truck = truck_24v();
    let bulks = [4.7, 22.0, 47.0, 100.0, 220.0];
    println!("| stopper | {} |\n|---|{}", bulks.map(|uf| format!("{uf} uF")).join(" | "), "---|".repeat(bulks.len()));
    for stopper in [Tvs::SMCJ33A, Tvs::SMCJ36A, Tvs::SMCJ40A, Tvs::SMCJ48A, Tvs::SMCJ58A] {
        let mut row = vec![];
        for uf in bulks {
            let bulk = Capacitor::electrolytic(uf * 1e-6, 100.0);
            let input = CarInput { stopper, bulk, ..CarInput::new(volts(18.0).to(32.0)) };
            let mut c = Circuit::new();
            let p = c.block("power", &CarSupply { input, ..CarSupply::new(amps(0.35)) });
            c.ground(p.gnd);
            let wrong: Vec<String> = truck.stands(&p.guest(&c, 0.35))?.into_iter().flatten().collect();
            let who = ["input.surge", "input.reverse", "supply.ic"];
            let dead: Vec<&str> =
                who.into_iter().filter(|w| wrong.iter().any(|x| x.contains(&format!("power.{w} ")))).collect();
            row.push(match wrong.is_empty() {
                true => "**lives**".to_string(),
                false => format!("{} too much for {}", wrong.len(), dead.join(", ")),
            });
        }
        println!("| {:.0} V | {} |", stopper.passes.hi, row.join(" | "));
    }
    Ok(())
}
