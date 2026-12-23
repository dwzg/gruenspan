//! `gruenspan-build`: from `design.json` to a checked board, `layout.json`, `verdict.json` and the files to order it by.
use gruenspan::design::Design;
use gruenspan_board::board::{Routed, footprints};
use gruenspan_board::verdict::Outcome;
use gruenspan_build::{Options, build};
use gruenspan_fab::clear;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
gruenspan-build design.json [--footprints folder] [--out folder] [--anew] [--tries n]
    places, routes, fills, prints and judges; writes layout.json and verdict.json, and into fab/ what is needed to order
    the board: Gerbers, parts list, placement, drawings. Of a board that failed there are no such files
    --footprints  parts/footprints beside the design if left out
    --out         where all this goes; beside the design if left out
    --anew        does not begin from the layout.json that is there
    --tries       placements that are made and routed at most (24)
ends with 0: passed, 1: failed, 2: something was not checked, 3: no board was made";

fn run() -> Result<Outcome, String> {
    let (mut design, mut folder, mut out, mut anew) = (None, None, None, false);
    let mut tries = Options::default().tries;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--footprints" => folder = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--anew" => anew = true,
            "--tries" => tries = value()?.parse().map_err(|_| "--tries needs a number")?,
            a if a.starts_with('-') => return Err(format!("{a} is not known\n{USAGE}")),
            _ if design.is_none() => design = Some(PathBuf::from(a)),
            _ => return Err(USAGE.into()),
        }
    }
    let path = design.ok_or(USAGE)?;
    let here = path.parent().unwrap_or(Path::new("")).to_path_buf();
    let (folder, out) = (folder.unwrap_or_else(|| here.join("parts/footprints")), out.unwrap_or(here));
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let design = Design::from_json(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    let (prints, missing) = footprints(&design, &folder);
    if !missing.is_empty() {
        return Err(missing.join("\n"));
    }
    let (layout, verdict) = (out.join("layout.json"), out.join("verdict.json"));
    let before = match layout.exists() && !anew {
        true => Some(Routed::from_json(&read(&layout)?).map_err(|e| format!("{}: {e}", layout.display()))?),
        false => None,
    };
    let built = build(&design, &prints, before.as_ref(), &Options { tries, say: &|text| eprintln!("{text}") })?;
    let write = |p: &Path, text: String| std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()));
    let said = serde_json::to_string_pretty(&built.verdict).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    write(&layout, built.routed.to_json())?;
    write(&verdict, said + "\n")?;
    let (fab, state) = (out.join("fab"), built.verdict.state);
    let made = match state {
        Outcome::Failed => BTreeMap::new(),
        _ => gruenspan_fab::files(&design, &built.routed.spots, &built.layout)?,
    };
    let done = if made.is_empty() { clear(&design, &fab) } else { gruenspan_fab::write(&design, &made, &fab) };
    done.map_err(|e| format!("{}: {e}", fab.display()))?;
    print!("{}", built.verdict);
    built.notes.iter().for_each(|n| println!("note: {n}"));
    match made.len() {
        0 => println!("no files to order it by, as it failed"),
        n => println!("{n} files to order it by in {}", fab.display()),
    }
    Ok(state)
}

fn main() -> ExitCode {
    if std::env::args().nth(1).is_some_and(|a| ["help", "-h", "--help"].contains(&a.as_str())) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run() {
        Ok(Outcome::Passed) => ExitCode::SUCCESS,
        Ok(Outcome::Failed) => ExitCode::from(1),
        Ok(Outcome::Open) => ExitCode::from(2),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(3)
        }
    }
}
