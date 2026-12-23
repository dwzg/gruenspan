//! gruenspan-route problem.json result.json
//!     Routes a problem (see `problem.rs`) and writes the tracks as grid paths.
//!
//! gruenspan-route place problem.json result.json
//!     Improves a placement (see `place.rs`): parts are shifted, turned and exchanged where that
//!     shortens the connections, within the rules given.
use gruenspan_route::{place, problem::Problem, route};
use std::{env, fs, process};

fn fail(message: String) -> ! {
    eprintln!("{}", message);
    process::exit(2);
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| fail(format!("{}: {}", path, e)))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 4 && args[1] == "place" {
        let problem: place::Problem = serde_json::from_str(&read(&args[2])).unwrap_or_else(|e| fail(format!("{}: {}", args[2], e)));
        let result = place::place(&problem, &mut |line| eprintln!("{}", line)).unwrap_or_else(|e| fail(format!("{}: {}", args[2], e)));
        fs::write(&args[3], serde_json::to_string(&result).unwrap()).unwrap_or_else(|e| fail(format!("{}: {}", args[3], e)));
        return;
    }
    if args.len() != 3 {
        fail("usage: gruenspan-route problem.json result.json\n       gruenspan-route place problem.json result.json".to_string());
    }
    let problem: Problem = serde_json::from_str(&read(&args[1])).unwrap_or_else(|e| fail(format!("{}: {}", args[1], e)));
    let result = route(&problem, &mut |line| eprintln!("{}", line));
    fs::write(&args[2], serde_json::to_string(&result).unwrap()).unwrap_or_else(|e| fail(format!("{}: {}", args[2], e)));
}
