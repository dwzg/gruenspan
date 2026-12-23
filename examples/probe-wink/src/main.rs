//! Checks the circuit's numbers and writes `design.json`, with the references in `names.json`.
use gruenspan::Names;
use std::path::Path;
use std::process::ExitCode;

fn run() -> Result<bool, String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = Names::load(folder.join("names.json"))?;
    let (circuit, design) = probe_wink::board(&mut names).map_err(|all| all.join("\n"))?;
    let report = circuit.check();
    print!("{report}");
    let written = names
        .save(folder.join("names.json"))
        .and_then(|_| std::fs::write(folder.join("design.json"), design.to_json()));
    written.map_err(|e| format!("{}: {e}", folder.display()))?;
    println!(
        "design.json: {} parts, {} nets, {} requirements",
        design.parts.len(),
        design.nets.len(),
        design.requirements.len()
    );
    Ok(report.ok())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
