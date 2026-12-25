//! surya's partitions as the read-off before the wipe says them: from its `system.txt`, the `/proc/partitions` table
//! and the links of `/dev/disk/by-partlabel`. Only names and sizes are taken; the read-off is private and stays where
//! it is. The sdX letters serve only to find who lies beside whom: they are not stable across starts.

use std::collections::BTreeMap;

/// What is put beside a target that is the first or last of its LUN, so that an overrun has somewhere to be seen.
const STAND_IN_BYTES: u64 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub bytes: u64,
    /// not on the phone: added by the harness
    pub stand_in: bool,
}

/// One LUN of the virtual machine: each target on it with the partition before and after, in the table's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lun {
    pub parts: Vec<Part>,
}

/// A partition by its place: the disk's letters and its number.
type Place = (String, u32);

fn place(node: &str) -> Option<Place> {
    let digits = node.find(|c: char| c.is_ascii_digit())?;
    let number = node[digits..].parse().ok()?;
    Some((node[..digits].to_string(), number))
}

/// `major minor #blocks name`, the blocks of 1 KiB.
fn sizes(read_off: &str) -> BTreeMap<Place, u64> {
    read_off
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [major, minor, blocks, name] = words[..] else {
                return None;
            };
            major.parse::<u32>().ok()?;
            minor.parse::<u32>().ok()?;
            Some((place(name)?, blocks.parse::<u64>().ok()? * 1024))
        })
        .collect()
}

/// `... NAME -> ../../sdXN`, as `ls -l` lists a link.
fn names(read_off: &str) -> BTreeMap<Place, String> {
    read_off
        .lines()
        .filter(|line| line.starts_with('l'))
        .filter_map(|line| {
            let (before, target) = line.split_once(" -> ../../")?;
            let name = before.split_whitespace().last()?;
            Some((place(target.trim())?, name.to_string()))
        })
        .collect()
}

/// The LUNs the targets lie on, each target with a neighbour on each side; a LUN that holds two targets is one.
pub fn layout(read_off: &str, targets: &[&str]) -> Result<Vec<Lun>, String> {
    let (sizes, names) = (sizes(read_off), names(read_off));
    let part = |at: &Place| -> Option<Part> {
        Some(Part {
            name: names.get(at)?.clone(),
            bytes: *sizes.get(at)?,
            stand_in: false,
        })
    };
    let mut disks: BTreeMap<String, BTreeMap<u32, Part>> = BTreeMap::new();
    for target in targets {
        let (at, _) = names
            .iter()
            .find(|(_, name)| name == target)
            .ok_or_else(|| format!("the read-off names no partition {target}"))?;
        let (disk, number) = at;
        let own = part(at).ok_or_else(|| format!("the read-off says no size of {target}"))?;
        let parts = disks.entry(disk.clone()).or_default();
        parts.insert(*number, own);
        for (beside, word) in [
            (number.checked_sub(1), "stand-in-before"),
            (number.checked_add(1), "stand-in-after"),
        ] {
            let beside = beside.ok_or_else(|| format!("{target}: no number beside it"))?;
            let neighbour = part(&(disk.clone(), beside)).unwrap_or_else(|| Part {
                name: word.to_string(),
                bytes: STAND_IN_BYTES,
                stand_in: true,
            });
            parts.entry(beside).or_insert(neighbour);
        }
    }
    // the LUN of the first target first, as the targets are asked
    let mut luns = Vec::new();
    for target in targets {
        let found = disks
            .iter()
            .find(|(_, parts)| parts.values().any(|p| &p.name == target))
            .map(|(disk, _)| disk.clone());
        if let Some(parts) = found.and_then(|disk| disks.remove(&disk)) {
            luns.push(Lun {
                parts: parts.into_values().collect(),
            });
        }
    }
    Ok(luns)
}
