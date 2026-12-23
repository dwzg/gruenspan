//! The files for whoever makes a board and puts its parts on, from the same geometry the checker looked at.
//!
//! - [`gerber`]: copper, mask, paste, print and edge as Gerber X2, the holes as Excellon.
//! - [`assembly`]: parts list and placement file with the columns JLCPCB reads, and a drawing of each side.
pub mod assembly;
pub mod gerber;

use gruenspan::design::{Design, Side, Spot};
use gruenspan_board::layout::Layout;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// Endings of what [`files`] makes.
const ENDINGS: [&str; 5] = [".gbr", ".drl", ".zip", ".csv", ".svg"];

/// A name as the start of a file's name.
fn stem(name: &str) -> String {
    let plain = |c: char| if c.is_alphanumeric() || "-_ ".contains(c) { c } else { '_' };
    name.chars().map(plain).collect()
}

/// Everything, by file name. `spots`: where the parts are that the design does not fix. The same board gives the same
/// bytes. An error is a board whose outline is not closed.
pub fn files(
    design: &Design,
    spots: &BTreeMap<String, Spot>,
    layout: &Layout,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let name = stem(&design.name);
    let gerbers = gerber::files(layout).ok_or("the board's outline is not closed: there is nothing to make")?;
    let mut out: BTreeMap<String, Vec<u8>> =
        gerbers.into_iter().map(|(n, text)| (format!("{name}-{n}"), text.into_bytes())).collect();
    let pack = packed(&out).map_err(|e| e.to_string())?;
    out.insert(format!("{name}-gerbers.zip"), pack);
    if !assembly::machine(design).is_empty() {
        out.insert(format!("{name}-bom.csv"), assembly::bom(design).into());
        out.insert(format!("{name}-placement.csv"), assembly::placement(design, spots).into());
    }
    for side in [Side::Front, Side::Back] {
        let drawing = assembly::drawing(design, spots, layout, side);
        out.insert(format!("{name}-assembly-{}.svg", side.name()), drawing.into());
    }
    Ok(out)
}

fn packed(files: &BTreeMap<String, Vec<u8>>) -> zip::result::ZipResult<Vec<u8>> {
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    // (always the same date: the same board, the same file)
    let how = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (name, data) in files {
        out.start_file(name.as_str(), how)?;
        out.write_all(data)?;
    }
    Ok(out.finish()?.into_inner())
}

/// Take away what an earlier [`write`] left in the folder for this design: files that no longer fit the board must not
/// be sent to anyone.
pub fn clear(design: &Design, folder: &Path) -> std::io::Result<()> {
    if !folder.is_dir() {
        return Ok(());
    }
    let start = stem(&design.name) + "-";
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.starts_with(&start) && ENDINGS.iter().any(|e| name.ends_with(e)) {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Write files into a folder, in place of those an earlier board of this design left there.
pub fn write(design: &Design, files: &BTreeMap<String, Vec<u8>>, folder: &Path) -> std::io::Result<()> {
    clear(design, folder)?;
    std::fs::create_dir_all(folder)?;
    files.iter().try_for_each(|(name, data)| std::fs::write(folder.join(name), data))
}
