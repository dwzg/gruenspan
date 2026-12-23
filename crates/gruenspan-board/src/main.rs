//! `gruenspan-board`: what is wrong with a design, whether a finished board is right, and footprints from KiCad.
use gruenspan::design::Design;
use gruenspan_board::board::{Filled, Routed, draw, footprints, problems};
use gruenspan_board::kicad::take;
use gruenspan_board::verdict::{Outcome, judge};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
gruenspan-board problems design.json --footprints folder
    what is wrong with a design by itself; ends with 1 if anything is
gruenspan-board judge design.json layout.json --footprints folder [--fills fills.json] [--json]
    whether a finished board is right; ends with 0 only if every requirement is met and nothing else was found
gruenspan-board take design.json --footprints folder --from kicad-footprints [--from ...]
    copies the footprints a design needs and the folder does not have from KiCad's libraries";

struct Asked {
    files: Vec<String>,
    footprints: PathBuf,
    fills: Option<String>,
    from: Vec<PathBuf>,
    json: bool,
}

fn asked(mut args: impl Iterator<Item = String>) -> Result<Asked, String> {
    let mut out = Asked { files: vec![], footprints: PathBuf::new(), fills: None, from: vec![], json: false };
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--footprints" => out.footprints = value()?.into(),
            "--fills" => out.fills = Some(value()?),
            "--from" => out.from.push(value()?.into()),
            "--json" => out.json = true,
            a if a.starts_with('-') => return Err(format!("{a} is not known\n{USAGE}")),
            _ => out.files.push(a),
        }
    }
    if out.footprints.as_os_str().is_empty() { Err(format!("--footprints is missing\n{USAGE}")) } else { Ok(out) }
}

fn read<T>(path: &str, parse: impl Fn(&str) -> Result<T, String>) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    parse(&text).map_err(|e| format!("{path}: {e}"))
}

/// Whether all is well.
fn run() -> Result<bool, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    if matches!(command.as_str(), "" | "help" | "-h" | "--help") {
        println!("{USAGE}");
        return Ok(true);
    }
    let a = asked(args)?;
    let design = read(a.files.first().ok_or(USAGE)?, Design::from_json)?;
    if command == "take" {
        let names: std::collections::BTreeSet<_> = design.parts.values().map(|p| &p.footprint).collect();
        let wrong: Vec<String> = names.iter().filter_map(|n| take(&a.footprints, n, &a.from).err()).collect();
        println!("{} footprints, {} of them missing", names.len(), wrong.len());
        wrong.iter().for_each(|w| println!("{w}"));
        return Ok(wrong.is_empty());
    }
    let (prints, mut wrong) = footprints(&design, &a.footprints);
    match (command.as_str(), &a.files[1..]) {
        ("problems", []) => {
            wrong.extend(problems(&design, &prints));
            wrong.iter().for_each(|w| println!("{w}"));
            println!("{} problems", wrong.len());
            Ok(wrong.is_empty())
        }
        ("judge", [routed]) => {
            if !wrong.is_empty() {
                return Err(wrong.join("\n"));
            }
            let routed = read(routed, Routed::from_json)?;
            let fills = a
                .fills
                .as_deref()
                .map(|path| read(path, |text| serde_json::from_str::<Vec<Filled>>(text).map_err(|e| e.to_string())));
            let layout = draw(&design, &prints, &routed, fills.transpose()?.as_deref()).map_err(|w| w.join("\n"))?;
            let verdict = judge(&layout, Some(&design));
            if a.json {
                println!("{}", serde_json::to_string_pretty(&verdict).map_err(|e| e.to_string())?);
            } else {
                print!("{verdict}");
            }
            Ok(verdict.state == Outcome::Passed)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
