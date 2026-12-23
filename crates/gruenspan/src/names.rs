//! Names that stay: which part is R7.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// References and net names by where they are in the circuit, kept in a file beside the design like a lock file.
/// A resistor that comes later gets a number nobody has, and those that are there keep theirs, because they are
/// on boards and in notes.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Names {
    /// `converter.ic`: U1
    pub parts: BTreeMap<String, String>,
    /// `converter.sw`: BUCK_SW. Nets that are not here are called by where they are.
    pub nets: BTreeMap<String, String>,
}

impl Names {
    /// Empty where there is no such file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Names::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self).expect("texts only") + "\n")
    }

    /// Give each part a reference that has none yet. (where it is, its letter)
    pub(crate) fn assign<'a>(&mut self, parts: impl Iterator<Item = (&'a str, &'a str)>) {
        let mut taken: HashSet<String> = self.parts.values().cloned().collect();
        for (path, prefix) in parts {
            if !self.parts.contains_key(path) {
                let name =
                    (1..).map(|n| format!("{prefix}{n}")).find(|n| !taken.contains(n)).expect("numbers do not end");
                taken.insert(name.clone());
                self.parts.insert(path.into(), name);
            }
        }
    }
}
