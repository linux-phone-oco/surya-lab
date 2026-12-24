//! The kernel names a partition of a partition table in its uevent (`PARTNAME=`, block/partitions/core.c). The
//! node's letters move from start to start; the name does not.

use std::fs;
use std::path::Path;

/// The kernel names of the partitions called `name`. An error: the list itself could not be read, or no partition
/// in it has any name - the loop and ram devices are listed with no storage at all.
pub fn named(sys: &Path, name: &str) -> Result<Vec<String>, String> {
    let class = sys.join("class/block");
    let entries = fs::read_dir(&class).map_err(|e| format!("{}: {e}", class.display()))?;
    let wanted = format!("PARTNAME={name}");
    let (mut any, mut found) = (false, Vec::new());
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", class.display()))?;
        let uevent = entry.path().join("uevent");
        let text = fs::read_to_string(&uevent).map_err(|e| format!("{}: {e}", uevent.display()))?;
        any |= text.lines().any(|line| line.starts_with("PARTNAME="));
        if text.lines().any(|line| line == wanted) {
            found.push(
                entry.file_name().into_string().map_err(|name| {
                    format!("{}: the name {name:?} is not UTF-8", class.display())
                })?,
            );
        }
    }
    if !any {
        return Err(format!(
            "{} lists no partition with a name",
            class.display()
        ));
    }
    found.sort();
    Ok(found)
}
