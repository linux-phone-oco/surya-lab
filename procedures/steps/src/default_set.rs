//! D takes no pushed root, so its proofs from memory start another image and push the proven root to it (research
//! surya-default-boot-proofs). image-install starts the boot image its set names, so the run makes a set of its own
//! beside the pack: the pack's root, this boot image. The named pack folder is read and never written.

use crate::keep::sha256_hex;
use serde_json::Value;
use std::path::{Path, PathBuf};

const SET: &str = "image-set.json";
const BOOT: &str = "boot.img";
/// What the set takes from the pack as it is.
const SHARED: [&str; 2] = ["rootfs.img", "root.tar.gz"];

fn at(path: &Path, why: impl std::fmt::Display) -> String {
    format!("{}: {why}", path.display())
}

/// The pack's image set, its boot image said to be `size` bytes of sum `sha256`.
pub fn with_boot(set: &str, sha256: &str, size: usize) -> Result<String, String> {
    let mut set: Value = serde_json::from_str(set).map_err(|e| format!("{SET}: {e}"))?;
    let boot = set
        .get_mut("files")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .find(|file| file.get("name").and_then(Value::as_str) == Some("boot"))
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("{SET} names no boot file"))?;
    boot.insert("sha256".into(), sha256.into());
    boot.insert("size".into(), size.into());
    serde_json::to_string_pretty(&set).map_err(|e| format!("{SET}: {e}"))
}

/// Where the set of `pack` with the boot image of sum `sha256` lies: named by both, beside the pack.
pub fn folder(pack: &Path, sha256: &str) -> PathBuf {
    let name = pack.file_name().unwrap_or_default().to_string_lossy();
    pack.with_file_name(format!(
        "{name}-boot-{}",
        sha256.get(..12).unwrap_or(sha256)
    ))
}

/// The set made in [`folder`]: the pack's root linked, `image` copied as its boot image. Made again, it is the same.
pub fn made(pack: &Path, image: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(image).map_err(|e| at(image, e))?;
    let sha256 = sha256_hex(&bytes);
    let out = folder(pack, &sha256);
    std::fs::create_dir_all(&out).map_err(|e| at(&out, e))?;
    put(pack, &bytes, &out)?;
    Ok(out)
}

/// The set of `pack` with `bytes` as its boot image, put into `out`, which is there.
pub fn put(pack: &Path, bytes: &[u8], out: &Path) -> Result<(), String> {
    for name in SHARED {
        let (from, to) = (pack.join(name), out.join(name));
        if !to.exists() {
            std::fs::hard_link(&from, &to).map_err(|e| at(&to, e))?;
        }
    }
    let set = pack.join(SET);
    let text = std::fs::read_to_string(&set).map_err(|e| at(&set, e))?;
    let text = with_boot(&text, &sha256_hex(bytes), bytes.len())?;
    std::fs::write(out.join(BOOT), bytes).map_err(|e| at(out, e))?;
    std::fs::write(out.join(SET), text).map_err(|e| at(out, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_set_keeps_the_pack_s_root_and_takes_the_other_boot_image() {
        let dir = std::env::temp_dir().join(format!("surya-default-set-{}", std::process::id()));
        let pack = dir.join("85369a0387bc");
        std::fs::create_dir_all(&pack).unwrap();
        let set = r#"{"files":[{"name":"root","sha256":"r","size":1},{"name":"boot","sha256":"old","size":2}]}"#;
        std::fs::write(pack.join(SET), set).unwrap();
        for name in SHARED {
            std::fs::write(pack.join(name), name).unwrap();
        }
        let image = dir.join("image");
        std::fs::write(&image, b"another boot image").unwrap();
        let out = made(&pack, &image).unwrap();
        assert_eq!(made(&pack, &image).unwrap(), out);
        let sum = sha256_hex(b"another boot image");
        assert_eq!(out, folder(&pack, &sum));
        let made: Value =
            serde_json::from_str(&std::fs::read_to_string(out.join(SET)).unwrap()).unwrap();
        assert_eq!(made["files"][0]["sha256"], "r");
        assert_eq!(made["files"][1]["sha256"], sum.as_str());
        assert_eq!(made["files"][1]["size"], 18);
        assert_eq!(
            std::fs::read(out.join("root.tar.gz")).unwrap(),
            b"root.tar.gz"
        );
        assert_eq!(std::fs::read_to_string(pack.join(SET)).unwrap(), set);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_set_with_no_boot_file_is_refused() {
        assert!(with_boot(r#"{"files":[]}"#, "a", 1).is_err());
    }
}
