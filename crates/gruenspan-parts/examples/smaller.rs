//! How small may the supply's big capacitor be? Asked of the car's world alone, and of an enemy that plays in it.
//!
//! `cargo run --release -p gruenspan-parts --example smaller`
use gruenspan::grow::Grower;
use gruenspan::prelude::*;
use gruenspan_parts::*;
use gruenspan_worlds::car_12v;

fn main() -> Result<(), String> {
    let car = car_12v();
    let build = |c: &mut Circuit| {
        let p = c.block("power", &CarSupply::new(amps(0.35)));
        c.ground(p.gnd);
        p
    };
    let bulk = |uf: f64| move |c: &mut Circuit| c.instead("power.input.bulk", Capacitor::electrolytic(uf * 1e-6, 63.0));
    let grower = || {
        Grower::new(&car, build, |c, p: &CarSupplyPorts| p.guest(c, 0.35))
            .keep("power.supply.ic", "it is the converter")
            .offer("power.input.bulk", "4.7 uF", bulk(4.7))
            .offer("power.input.bulk", "10 uF", bulk(10.0))
    };
    for (name, g) in [("the world alone", grower().alone()), ("against an enemy", grower())] {
        let start = std::time::Instant::now();
        let out = g.grow(12)?;
        println!("## {name}\n{out}");
        for beyond in [false, true] {
            let j = g.judge(&out, 7, 150, beyond)?;
            println!(
                "judged{}: {} of {} lost",
                if beyond { ", beyond the tolerances" } else { "" },
                j.lost.len(),
                j.fair
            );
            j.lost.iter().take(3).for_each(|l| println!("  {l}"));
        }
        println!("{:.0} s\n", start.elapsed().as_secs_f64());
    }
    Ok(())
}
