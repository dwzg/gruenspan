//! The round, step by step: see round.md. `cargo run -p board -- <step> [mended] [all] [under=U2]`
#[cfg(test)]
mod bench;
mod board;
mod bricks;
mod kit;
mod parts;
use gruenspan::page::Page;
use gruenspan::prelude::*;
use kit::{everything, faults, guest, silent, stories, story, tell, ways};

fn main() -> Result<(), String> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |w: &str| words.iter().any(|x| x == w);
    let (all, mended) = (has("all"), has("mended"));
    let under = words.iter().find_map(|w| w.strip_prefix("under=")).unwrap_or("");
    let b = board::circuit(mended);
    match words.first().map_or("", String::as_str) {
        "check" if all => println!("{:#}", b.c.check()),
        "check" => println!("{}", b.c.check()),
        "look" => tell(&b, &stories(&b)[0], 0, true, true),
        "stories" => stories(&b).iter().for_each(|s| tell(&b, s, 8, all, all)),
        "supplies" => ways().iter().for_each(|w| tell(&b, &story(&b, w), 2, all, true)),
        "silent" => silent(&b),
        "old" => {
            for s in stories(&b) {
                tell(&b, &s.with("ten years old", |sim| sim.aged("", Age::Years(10.0, 50.0))), 8, all, false);
            }
        }
        "faults" => faults(&b, &if all { everything(&b) } else { stories(&b) }, under)?,
        "edge" => {
            let world = board::edges(&b);
            let reach = world.reach()?;
            reach.iter().for_each(|r| println!("{r}"));
            println!("{}", world.trouble(&reach, 32)?);
        }
        "world" => println!("{}", board::place().receive(&guest(&b))?),
        "page" => println!("{}", Page::of(&board::place(), &guest(&b), &b.c.faults(under))?),
        _ => println!("check, look, stories, silent, supplies, faults, edge, world, page, old"),
    }
    Ok(())
}
