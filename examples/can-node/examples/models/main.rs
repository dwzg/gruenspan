//! Let readers at the models.
//!
//! [Four readers without a simulator](../reads/main.rs) missed nothing that ours finds, and two of them found an error in it without looking for one. So turn it round: give a reader one model and its datasheet, and ask what the datasheet says and the model denies. *Dead if* no finding changes a verdict, or if more than half of what they find is no error.
//!
//! Written down before anybody has read.
//!
//! **What do they get?** [Each part as the simulation has it](parts.md): its pins, its model in the language of SPICE with its tolerances, and what we say that it stands. And its maker's datasheet. They are told what a simulation here is about (a board at a car's battery, from a microsecond to seconds, at 25 degrees, in ordinary use, with surges, and with any pin open or joined to the one beside it), and not which board it is, what we know already, or what we think. They may calculate, and simulate nothing.
//!
//! **What are they asked?** Where the model says something else than the datasheet, or nothing where the datasheet has a number, so that somebody who believes it comes to a wrong end. Up to eight for each part: the page, what stands there, what the model does under the same conditions, whether that makes it too kind or too harsh, and how sure they are. Each part has two readers who know nothing of each other.
//!
//! **What is an error?** The datasheet says it, where the reader says that it does; and the model, under these conditions, is beyond the least or the most that is given there, or, where only a typical value is given, more than a third away from it, or has nothing at all where the datasheet has a number. Everything that can be measured is measured with the model, and not argued about. What stands under "still open" in [our own list](../../../../docs/datasheets.md) or in the comment of a model is *known*: it is right, but no news, and counts for neither side. The same from two readers is one finding.
//!
//! **What is a verdict?** What [is played here](played.tsv): on both boards every fault in the usual scenes, both without a fault with all values in the middle, low and high, and both in a car and in a truck. For each: is something asked of it that is not met, or does a part get more than it stands? A verdict changes when that goes from yes to no or back. That another number comes out, or another part dies as well, does not count, and is told.
//!
//! The models are mended, each with all that is wrong with it, and everything is played again. Where a verdict has changed and it is not plain which model did it, they are mended one by one.
//!
//! Our guess: some 60 findings for 15 models, a quarter of them no error, a fifth known. The most are about what a part stands: of the pins of the controller, the converter and the transceiver we say next to nothing. So it is these that change verdicts, and all from "nothing happens" to "it breaks": some ten of the faults. No mended current or voltage in a model changes one. It is not dead.
//!
//! **What came of it.** It is not dead, by either rule. [130 findings, 70 of them different](judged.tsv): 51 errors, 13 known and 6 that are none, 9 of 100. Of 1726 verdicts 205 have changed, from [before](played-before.tsv) to [after](played.tsv): 204 from no to yes, and one back.
//!
//! | why a verdict changed | how many |
//! |---|---|
//! | the controller's pins stand 0.3 V below ground, and can-node gave them 1.1 with the battery the wrong way round | 132 |
//! | without its boot capacitor the converter does not run | 41 |
//! | behind a broken divider or filter a pin sees up to 39 V | 24 |
//! | the transceiver: what R gives, RS open, its heat | 7 |
//! | the surge stopper takes more in a short pulse than we had said (the one that went back) | 1 |
//!
//! So the guess was right in what it said of limits and of the direction, and wrong in size: not ten verdicts but 205, and a tenth no error, not a quarter. And it was wrong that no mended behaviour changes one: the capacitor and RS do.
//!
//! **The first line is a mistake of can-node itself**, with nothing broken: the dividers that listen to the ignition are before the diode that guards the rest. It has two more diodes now. [Played with them](played-now.tsv), 134 of the verdicts go back to no.
//!
//! What we did after we had seen the first result: a limit for each line of the bus guard, since its datasheet says "per line" and ours was for both together. That took back two verdicts, and the table is without them. ngspice takes sharper steps now, since a voltage went on by itself where a regulator shut; the same 205 change with and without. And the scene `gap` goes on for 6 ms more in what is here now, as an old capacitor was still being filled at its end.
//!
//! What it does not say: both readers of each part and who wrote the models are one kind of AI, and who judged the findings wrote the models. That the mended models are right only their datasheets say. The relay does not bounce, nothing turns itself off when it is too hot, and the 2N7002 follows its curve no better.
//!
//! `cargo run --release -p can-node --example models -- parts`, `-- play` and `-- now` (minutes each)
mod play;

use can_node::CanNode;
use gruenspan::models::Models;
use gruenspan::prelude::*;
use gruenspan::sim::{Corner, Sim, Wave, stands};
use gruenspan_parts::*;
use play::played;
use std::fmt::Write;

const HERE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/models");

fn main() -> Result<(), String> {
    match std::env::args().nth(1).as_deref() {
        Some("parts") => save("parts.md", &parts()?),
        // the board as it was when the readers got its models, and as it is now
        Some("play") => {
            save("played.tsv", &played(&CanNode { below: false, ..CanNode::default() }, &Models::default(), None)?)
        }
        Some("now") => save("played-now.tsv", &played(&CanNode::default(), &Models::default(), None)?),
        _ => Err("parts, play or now".into()),
    }
}

fn save(name: &str, text: &str) -> Result<(), String> {
    std::fs::write(format!("{HERE}/{name}"), text).map_err(|e| format!("{name}: {e}"))
}

/// Numbers and what is between them.
fn words(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut before = ' ';
    for ch in line.chars() {
        let in_number = out.last().is_some_and(|w| w.starts_with(|c: char| c.is_ascii_digit()));
        let goes_on = ch.is_ascii_digit() || ch == '.' || ch == 'e' || (ch == '-' && before == 'e');
        let begins = ch.is_ascii_digit() && !before.is_ascii_alphanumeric() && before != '_';
        if (in_number && !goes_on) || (!in_number && begins) {
            out.push(String::new());
        }
        out.last_mut().expect("there is one").push(ch);
        before = ch;
    }
    out
}

/// A part alone: its pins, its model and what it stands, in the words of the simulation.
fn alone<P: Part>(title: &str, part: P) -> Result<String, String> {
    let mut c = Circuit::new();
    let _ = c.part("x", part);
    let fields = "gnd a b cathode anode base emitter collector gate source drain coil_plus coil_minus nc1 com1 no1 nc2 com2 no2 cb fb shutdown \
         vin sw v33 en io0 io1 io2 io3 io4 io5 io6 io7 io8 io9 io10 io18 io19 io20 io21 d vcc r loopback canl canh slope one two";
    let pins: Vec<(Pin, String)> =
        fields.split(' ').filter_map(|f| Some((c.pin(&format!("x.{f}"))?, f.into()))).collect();
    // somebody has to be ground: a resistor beside it
    let r = c.part("bench", Resistor::new(1e6));
    c.ground(r.b);
    c.join((r.a, pins[0].0));
    let deck = |corner| Sim::new(&c).metered().at(corner).deck(seconds(1e-3), seconds(1e-6));
    let all = [deck(Corner::Middle)?, deck(Corner::Lows)?, deck(Corner::Highs)?];
    let short = |w: &str| match w.parse::<f64>() {
        Ok(x) if w.len() > 7 => format!("{x:.4e}").replace(".0000e", "e"),
        _ => w.to_string(),
    };
    let mut out = format!("\n## {title}\n\npins: ");
    out += &pins.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join(", ");
    out += "\n\n";
    for ((m, l), h) in all[0].lines().zip(all[1].lines()).zip(all[2].lines()) {
        let mine = m.split([' ', '(', ')']).take(2).any(|w| {
            let w = w.trim_start_matches(|c: char| c.is_ascii_uppercase());
            w.starts_with("p0_") || w.starts_with("m0_")
        });
        if !mine {
            continue;
        }
        let (ms, ls, hs) = (words(m), words(l), words(h));
        let one = |((m, l), h): ((&String, &String), &String)| match m == l && m == h {
            true => short(m),
            false => format!("{{{} | {} | {}}}", short(m), short(l), short(h)),
        };
        let line: String = ms.iter().zip(&ls).zip(&hs).map(one).collect();
        // s18 is a pin
        let mut word = String::new();
        out += "    ";
        for ch in line.chars().chain(['\n']) {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                word.push(ch);
                continue;
            }
            let pin = pins.iter().find(|p| {
                let number: String = format!("{:?}", p.0).chars().filter(char::is_ascii_digit).collect();
                word.strip_prefix('s') == Some(&number)
            });
            out += &pin.map_or(word.clone(), |p| p.1.clone());
            word.clear();
            out.push(ch);
        }
    }
    let t = Sim::new(&c).metered().drive(pins[0].0, Wave::Steady(0.0)).run(seconds(1e-3), seconds(1e-6))?;
    for claim in stands(&[t], (5e-4, 1e-3)).claims.iter().filter(|l| l.path == "x") {
        let what = claim.text.split(": ").next().unwrap_or("");
        if let Some((_, most)) = claim.text.split_once("allowed ") {
            let _ = write!(out, "\n- {what}: allowed {most}");
        }
    }
    Ok(out + "\n")
}

/// All that is on either board and has a datasheet.
fn parts() -> Result<String, String> {
    let mut out = String::from(
        "# The parts\n\nEach as the simulation has it: its pins, its model in the language of SPICE, and what we say that it stands. In a model the pin's own name is its voltage's name. A value in braces has a tolerance: \
         {in the middle | with all values low | with all values high}; in a mixture each value is at one of its two ends. What is not here the simulation does not know: a limit that is not listed is not checked.\n",
    );
    for part in [
        alone("LMR16006XDDCR, step-down converter", Lmr16006x)?,
        alone("SWPA5040S220MT, coil", Coil22u)?,
        alone("SMCJ30A, surge stopper", Tvs::SMCJ30A)?,
        alone("ESP32-C3-WROOM-02-N4, controller", Esp32C3)?,
        alone("M7, diode", M7)?,
        alone("1N4148W, diode", Diode4148)?,
        alone("NCD0805R1, red LED", RedLed)?,
        alone("0805W8F1002T5E, resistor of 10 k", Resistor::new(10e3))?,
        alone("SN65HVD233DR, CAN transceiver", Sn65hvd233)?,
        alone("NUP2105LT1G, surge stopper for two lines", Nup2105)?,
        alone("2N7002, MOSFET", Nmos2n7002)?,
        alone("IM06GR, relay", RelayIm06)?,
        alone("MMBTA06LT1G, NPN transistor", Mmbta06)?,
        alone("PMEG10010ELRX, Schottky diode", SchottkyPmeg10010)?,
        alone("BZT52C12S, zener", Zener12)?,
        alone("CC0805KRX7R9BB104, ceramic capacitor", Capacitor::small())?,
        alone("RVT63V22M6X5, electrolytic capacitor", Capacitor::electrolytic(22e-6, 63.0))?,
    ] {
        out += &part;
    }
    Ok(out)
}
