//! A board from the lines that a designer wrote: see parts.md.
use gruenspan::prelude::*;
use gruenspan_parts::*;
use std::collections::BTreeMap;

pub struct Board {
    pub c: Circuit,
    /// Between these the cells are put in, and between those the button closes.
    pub cells: [Node; 2],
    pub button: [Node; 2],
    pub leds: Vec<Pin>,
    /// Between the cells and the board: 1 milliohm.
    pub meter: Pin,
}

/// `4k7`, `4.7k`, `10M`, `100n`, `2.2u`, `470`.
fn number(text: &str) -> Result<f64, String> {
    let bad = || format!("{text} is no value");
    let Some(at) = text.find(|c: char| c.is_ascii_alphabetic()) else { return text.parse().map_err(|_| bad()) };
    let times = match &text[at..=at] {
        "p" => 1e-12,
        "n" => 1e-9,
        "u" => 1e-6,
        "m" => 1e-3,
        "R" => 1.0,
        "k" => 1e3,
        "M" => 1e6,
        _ => return Err(bad()),
    };
    let (whole, rest) = (&text[..at], &text[at + 1..]);
    let digits = if rest.is_empty() { whole.to_string() } else { format!("{whole}.{rest}") };
    digits.parse::<f64>().map(|x| x * times).map_err(|_| bad())
}

impl Board {
    pub fn read(text: &str) -> Result<Board, String> {
        let mut c = Circuit::new();
        let mut nets: BTreeMap<String, Node> = BTreeMap::new();
        let (mut cells, mut button, mut leds) = (None, None, vec![]);
        for line in text.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|l| !l.is_empty()) {
            let mut words: Vec<&str> = line.split_whitespace().collect();
            let bad = |why: &str| format!("{line}: {why}");
            if words.len() < 4 {
                return Err(bad("too short"));
            }
            let (name, kind) = (words.remove(0), words.remove(0).to_lowercase());
            let value = if ["r", "c", "cp"].contains(&kind.as_str()) { number(words.remove(0))? } else { 0.0 };
            let mut net = |c: &mut Circuit, n: &str| *nets.entry(n.into()).or_insert_with(|| c.node(n));
            let n: Vec<Node> = words.iter().map(|n| net(&mut c, n)).collect();
            macro_rules! put {
                ($part:expr, $($pin:ident)+) => {{
                    let part = c.part(name, $part);
                    let pins = [$(part.$pin),+];
                    if pins.len() != n.len() {
                        return Err(bad("it has another number of pins"));
                    }
                    pins.iter().zip(&n).for_each(|(pin, net)| c.join((*net, *pin)));
                    pins[0]
                }};
            }
            match kind.as_str() {
                "cells" => cells = Some([n[0], n[1]]),
                "button" => button = Some([n[0], n[1]]),
                "led" => leds.push(put!(RedLed, anode cathode)),
                "r" => _ = put!(Resistor::new(value), a b),
                "c" => _ = put!(Capacitor::ceramic(value, 16.0), a b),
                "cp" => {
                    // (0.1 V the wrong way round is allowed: the simulation is no more exact, and it hurts none)
                    let part = Capacitor { stands: volts(-0.1).to(10.0), ..Capacitor::electrolytic(value, 10.0) };
                    _ = put!(part, a b)
                }
                "1n4148" => _ = put!(Diode4148, anode cathode),
                "ss34" => _ = put!(SchottkySs34, anode cathode),
                "z5v6" => _ = put!(Zener5v6, anode cathode),
                "mmbta06" => _ = put!(Mmbta06, base emitter collector),
                "2n7002" => _ = put!(Nmos2n7002, gate source drain),
                "ao3400a" => _ = put!(NmosAo3400a, gate source drain),
                "ao3401a" => _ = put!(PmosAo3401a, gate source drain),
                _ => return Err(bad("no such part")),
            }
        }
        let cells = cells.ok_or("no cells")?;
        c.ground(cells[1]);
        // (nothing but a resistor, to have a pin whose current can be read)
        let (far, meter) = (c.node("cells_far"), c.part("meter", Resistor::new(1e-3)));
        c.join((far, meter.a));
        c.join((cells[0], meter.b));
        Ok(Board { c, cells: [far, cells[1]], meter: meter.a, button: button.ok_or("no button")?, leds })
    }
}
