//! Nothing of ours names a disk or a partition by its letter: surya's sdX letters are not the same from one start to
//! the next (read on the phone, 2026-12-23: boot, dtbo and vbmeta were on sde in the read-off and on sdf later). A
//! partition is named by its label, /dev/disk/by-partlabel/. Read: `parts/`, `rootfs/` and `procedures/`, but not test
//! code, which hands such names to what must refuse them.

use std::path::{Path, PathBuf};

/// `/dev/sd` and a letter, anywhere in `text`.
fn names_a_letter(text: &str) -> bool {
    text.match_indices("/dev/sd")
        .any(|(at, word)| text[at + word.len()..].starts_with(|c: char| c.is_ascii_lowercase()))
}

fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy();
        if path.is_dir() {
            if !["tests", "target"].contains(&name.as_ref()) {
                files(&path, found);
            }
        } else if !name.ends_with("_tests.rs") && !name.ends_with("_rig.rs") {
            found.push(path);
        }
    }
}

#[test]
fn a_letter_is_seen_and_a_label_is_not() {
    assert!(names_a_letter("dd if=/dev/sda of=x"));
    assert!(!names_a_letter("/dev/disk/by-partlabel/persist /dev/sd*"));
}

#[test]
fn parts_rootfs_and_procedures_name_no_disk_by_its_letter() {
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    for dir in ["parts", "rootfs", "procedures"] {
        files(&lab.join(dir), &mut all);
    }
    let found: Vec<String> = all
        .iter()
        .filter_map(|path| {
            let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
            // a source's tests stand at its end
            let code = text.split("#[cfg(test)]").next().unwrap_or("");
            names_a_letter(code).then(|| path.display().to_string())
        })
        .collect();
    assert!(found.is_empty(), "named by a letter: {found:?}");
}
