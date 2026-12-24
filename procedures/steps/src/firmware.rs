//! Which of the phone's own firmware the packed root carries: exactly what device.toml names. The kernel starts a
//! processor where it finds its file, so a file a part did not mean to bring would start one.

use std::path::Path;

/// Where the phone's firmware stands in a root, as the device tree's `firmware-name`s say (under `lib/firmware`).
const OURS: &str = "usr/lib/firmware/qcom/sm7150/xiaomi/surya";

/// The names directly in [`OURS`] of the root in `tree` (none when the folder is not there) are those of `declared`,
/// words apart.
pub fn holds(tree: &Path, declared: &str) -> Result<(), String> {
    let dir = tree.join(OURS);
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut found = Vec::new();
    match std::fs::read_dir(&dir) {
        Ok(entries) => {
            for entry in entries {
                found.push(
                    entry
                        .map_err(at)?
                        .file_name()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(at(e)),
    }
    let mut wanted: Vec<String> = declared.split_whitespace().map(String::from).collect();
    found.sort();
    wanted.sort();
    (found == wanted)
        .then_some(())
        .ok_or_else(|| format!("{OURS} holds {found:?}; device.toml names {wanted:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_carries_the_firmware_named_and_no_other() {
        let tree = std::env::temp_dir().join(format!("surya-firmware-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        std::fs::create_dir_all(&tree).unwrap();
        assert_eq!(holds(&tree, ""), Ok(()));
        assert!(holds(&tree, "novatek_ts_huaxing_fw.bin").is_err());
        let ours = tree.join(OURS);
        std::fs::create_dir_all(&ours).unwrap();
        std::fs::write(ours.join("novatek_ts_huaxing_fw.bin"), b"x").unwrap();
        assert_eq!(holds(&tree, "novatek_ts_huaxing_fw.bin"), Ok(()));
        std::fs::write(ours.join("adsp.mbn"), b"x").unwrap();
        let said = holds(&tree, "novatek_ts_huaxing_fw.bin").unwrap_err();
        assert!(said.contains("adsp.mbn"), "{said}");
        std::fs::remove_dir_all(tree).unwrap();
    }
}
