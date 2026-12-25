//! Models that somebody else has written, in place of the parts' own.
//!
//! Whoever writes the models of a circuit and then asks it whether it is right examines themselves. With a second set, written from the same datasheets by somebody who has not seen the first
//! one, a circuit plays twice: where the two do not agree one of them is wrong, or the datasheet leaves it open.
//!
//! A model is a file in the language of ngspice, and what is only for gruenspan stands in it as a comment that begins with `*!`:
//!
//! ```text
//! *! plays Diode4148 1N4148W          the type and the value of the part
//! *! pick leak 1e-9 5e-9              a value with a tolerance: `{leak}` below
//! *! rating cathode anode -1.3 75     volts from one pin to another at any moment (`-`: no limit on that side)
//! *! across cathode anode - 60        the same for good
//! *! steady anode - 0.15              amps into a pin for good
//! *! peak anode - 4                   and at any moment
//! *! surge anode 30 8.3e-3            the peak of one half sine, and how long that is
//! *! heat 0.4                         watts for good
//! *! pulse 10 1e-3                    and in the mean over so many seconds
//! *! pulseat one gnd 80 1e-3          the same for one way through it
//! .subckt x cathode anode
//! D1 anode cathode d
//! .model d D(is={leak})
//! .ends
//! ```
use crate::circuit::Circuit;
use crate::part::{Limit, Pin, Rating};
use crate::sim::words;
use crate::{amps, ratio, seconds, volts, watts};
use std::fmt::Write as _;
use std::path::Path;

/// A set of models.
#[derive(Clone, Debug, Default)]
pub struct Models(Vec<Model>);

#[derive(Clone, Debug)]
struct Model {
    file: String,
    plays: Vec<String>,
    pins: Vec<String>,
    picks: Vec<(String, f64, f64)>,
    stands: Vec<Vec<String>>,
    body: String,
}

impl Models {
    /// All files in a folder that end in `.lib`.
    pub fn read(folder: impl AsRef<Path>) -> Result<Models, String> {
        let folder = folder.as_ref();
        let told = |e: std::io::Error| format!("{}: {e}", folder.display());
        let mut files: Vec<_> = std::fs::read_dir(folder).map_err(told)?.flatten().map(|f| f.path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "lib"));
        files.sort();
        let one = |f: &std::path::PathBuf| {
            let name = f.file_stem().unwrap_or_default().to_string_lossy();
            Model::parse(&name, &std::fs::read_to_string(f).map_err(told)?)
        };
        Ok(Models(files.iter().map(one).collect::<Result<_, _>>()?))
    }

    /// One model from its text. `name` is for complaints.
    pub fn with(mut self, name: &str, text: &str) -> Result<Models, String> {
        self.0.push(Model::parse(name, text)?);
        Ok(self)
    }

    /// The names of their files.
    pub fn names(&self) -> Vec<&str> {
        self.0.iter().map(|m| m.file.as_str()).collect()
    }

    /// Only these files, by their names.
    pub fn only(&self, names: &[&str]) -> Models {
        Models(self.0.iter().filter(|m| names.contains(&m.file.as_str())).cloned().collect())
    }
}

impl Model {
    fn parse(file: &str, text: &str) -> Result<Model, String> {
        let wrong = |line: &str, what: &str| format!("{file}: {what}: {line}");
        let mut out = Model {
            file: file.into(),
            plays: vec![],
            pins: vec![],
            picks: vec![],
            stands: vec![],
            body: String::new(),
        };
        // a line that begins with a plus goes on with the one before
        let text = text.replace("\r", "").replace("\n+", " ");
        let mut inside = None;
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if let Some(told) = line.strip_prefix("*!") {
                let told = told.split('|').next().unwrap_or("");
                let all: Vec<&str> = told.split_whitespace().collect();
                let number = |w: &str| w.parse::<f64>().map_err(|_| wrong(line, "no number"));
                match all[..] {
                    ["plays", ref who @ ..] if !who.is_empty() => out.plays.push(who.join(" ")),
                    ["pick", name, lo, hi] => {
                        let (lo, hi) = (number(lo)?, number(hi)?);
                        if lo > hi {
                            return Err(wrong(line, "the least is more than the most"));
                        }
                        out.picks.push((name.into(), lo, hi));
                    }
                    [what, ref rest @ ..] if !rest.is_empty() && what != "plays" && what != "pick" => {
                        out.stands.push(all.iter().map(|w| w.to_string()).collect());
                    }
                    _ => return Err(wrong(line, "not understood")),
                }
                continue;
            }
            if line.starts_with('*') {
                continue;
            }
            let lower = line.to_lowercase();
            if lower.starts_with(".subckt") {
                if inside.replace(true).is_some() {
                    return Err(wrong(line, "a second .subckt"));
                }
                out.pins = line.split_whitespace().skip(2).map(str::to_string).collect();
            } else if lower.starts_with(".ends") {
                inside = Some(false);
            } else if inside == Some(true) {
                let line = line.split(';').next().unwrap_or("").trim_end();
                // in the expression of a source ngspice forgets the brackets: `{a-b}*c` is a-b*c to it
                let source = lower.starts_with('b');
                out.body += &if source { line.replace('{', "({").replace('}', "})") } else { line.to_string() };
                out.body.push('\n');
            } else {
                return Err(wrong(line, "outside of .subckt"));
            }
        }
        // ngspice takes a node called gnd for its own node 0, a pin of a .subckt too: a part whose ground is cut off would still have one
        out.body = with_ground(&out.body);
        if inside != Some(false) || out.plays.is_empty() {
            return Err(format!("{file}: it needs `*! plays`, `.subckt` and `.ends`"));
        }
        Ok(out)
    }

    /// A line of what it stands, with the pins of a part.
    fn stands(&self, line: &[String], pin: &dyn Fn(&str) -> Option<Pin>) -> Result<Stands, String> {
        let wrong = || format!("{}: not understood: {}", self.file, line.join(" "));
        let at = |n: usize| line.get(n).and_then(|w| pin(w)).ok_or_else(wrong);
        let end = |n: usize, none: f64| match line.get(n).map(String::as_str) {
            Some("-") => Ok(none),
            Some(w) => w.parse::<f64>().map_err(|_| wrong()),
            None => Err(wrong()),
        };
        let range = |n: usize| Ok::<_, String>((end(n, f64::NEG_INFINITY)?, end(n + 1, f64::INFINITY)?));
        const WHO: &str = "somebody else's model";
        let (stands, long) = match line[0].as_str() {
            what @ ("rating" | "across") => {
                let (from, to, (lo, hi)) = (at(1)?, at(2)?, range(3)?);
                let volts = volts(lo).to(hi).source(WHO);
                let across = Stands::Limit(Limit::Across(from, to, volts));
                (if what == "rating" { Stands::Rating(Rating { from, to, volts }) } else { across }, 5)
            }
            what @ ("steady" | "peak") => {
                let (pin, (lo, hi)) = (at(1)?, range(2)?);
                let most = amps(lo).to(hi).source(WHO);
                (Stands::Limit(if what == "peak" { Limit::Peak(pin, most) } else { Limit::Steady(pin, most) }), 4)
            }
            "surge" => {
                let (most, long) = (amps(end(2, f64::INFINITY)?).source(WHO), seconds(end(3, 0.0)?));
                (Stands::Limit(Limit::Surge(at(1)?, most, long)), 4)
            }
            "heat" => (Stands::Limit(Limit::Heat(watts(end(1, f64::INFINITY)?).source(WHO))), 2),
            "pulse" => {
                let most = watts(end(1, f64::INFINITY)?).source(WHO);
                (Stands::Limit(Limit::Pulse(most, seconds(end(2, 0.0)?))), 3)
            }
            "pulseat" => {
                let most = watts(end(3, f64::INFINITY)?).source(WHO);
                (Stands::Limit(Limit::PulseAt(at(1)?, at(2)?, most, seconds(end(4, 0.0)?))), 5)
            }
            _ => return Err(wrong()),
        };
        if line.len() == long { Ok(stands) } else { Err(wrong()) }
    }
}

/// With another name for `gnd`.
fn with_ground(text: &str) -> String {
    let mut out = String::new();
    let (mut rest, mut word) = (text, words(text));
    while let Some(w) = word.next() {
        let at = rest.find(w).expect("a word of this text");
        out += &rest[..at];
        out += if w.eq_ignore_ascii_case("gnd") { "gnd_pin" } else { w };
        rest = &rest[at + w.len()..];
    }
    out + rest
}

enum Stands {
    Rating(Rating),
    Limit(Limit),
}

impl Circuit {
    /// Let these models play their parts from now on, and hold the parts to what the models say that they stand. What is in no model keeps its own. Gives the paths of the parts that have
    /// another one now.
    pub fn play_with(&mut self, models: &Models) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for id in 0..self.parts.len() {
            let who = self.parts[id].called();
            let Some(model) = models.0.iter().find(|m| m.plays.contains(&who)) else { continue };
            let part = &self.parts[id];
            let pins: Vec<(&'static str, Pin)> =
                part.table.iter().map(|i| i.field).zip(part.pins.iter().copied()).collect();
            let pin = |name: &str| pins.iter().find(|p| p.0 == name).map(|p| p.1);
            let of = |name: &String| pin(name).ok_or_else(|| format!("{}: {who} has no pin {name}", model.file));
            let nets: Vec<Pin> = model.pins.iter().map(of).collect::<Result<_, _>>()?;
            let stands: Vec<Stands> = model.stands.iter().map(|l| model.stands(l, &pin)).collect::<Result<_, _>>()?;
            let path = part.path.clone();
            self.ratings.retain(|r| r.0 != path);
            self.limits.retain(|l| l.0.0 != id);
            for s in stands {
                match s {
                    Stands::Rating(r) => self.ratings.push((path.clone(), r)),
                    Stands::Limit(l) => self.limits.push((crate::circuit::PartId(id), l)),
                }
            }
            let model = model.clone();
            self.parts[id].modelled = true;
            self.parts[id].spice = Box::new(move |deck| {
                // a pin that the model does not care for is not in the simulation, so that a break there is not taken for tried
                let used: Vec<bool> =
                    model.pins.iter().map(|p| words(&model.body).any(|w| w == with_ground(p))).collect();
                let all: Vec<String> = nets
                    .iter()
                    .zip(&model.pins)
                    .zip(used)
                    .map(|((net, name), used)| if used { deck.net(*net) } else { deck.inner(&format!("no_{name}")) })
                    .collect();
                let mut text = format!(".subckt {} {}\n", deck.inner("x"), with_ground(&model.pins.join(" ")));
                for (name, lo, hi) in &model.picks {
                    let value = deck.pick(ratio(*lo).to(*hi));
                    let _ = writeln!(text, ".param {name}={value:e}");
                }
                deck.write(&format!("{text}{}.ends\n", model.body));
                let name = deck.inner("x");
                deck.element('X', format!("{} {name}", all.join(" ")));
            });
            out.push(path);
        }
        Ok(out)
    }
}
