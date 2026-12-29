//! A start from memory plans from device.toml alone, and image-install plans every declared write beside an install:
//! a write declared there refused the starts, whose boot image is the writer's own (research surya-first-beside,
//! 2026-12-28). Here the pinned release plans the declaration as it is, from a pack of stand-in files.
//!
//! Skipped where the pinned binary is not there (procedures/pack-root.rs fetches it); CI fetches it first and sets
//! IMAGE_INSTALL_REQUIRED.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

const BOOT: &[u8] = b"ANDROID! a stand-in boot image";
const OTHER_BOOT: &[u8] = b"ANDROID! the image a write puts into boot";

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn lab(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn pinned() -> Option<PathBuf> {
    let file: toml::Value = toml::from_str(&lab("device.toml")).unwrap();
    let pack = &file["procedures"]["surya-pack-root"];
    let said = |key: &str| pack[key].as_str().unwrap();
    let out = said("out").replacen('~', &std::env::var("HOME").unwrap(), 1);
    let path = PathBuf::from(out)
        .join(".tools")
        .join(format!("image-install-{}", said("image_install")))
        .join("image-install");
    match std::fs::read(&path) {
        Ok(bytes) if sha256(&bytes) == said("image_install_sha256") => Some(path),
        _ => {
            assert!(
                std::env::var_os("IMAGE_INSTALL_REQUIRED").is_none(),
                "{} is not the pinned image-install",
                path.display()
            );
            eprintln!("skipped: {} is not there", path.display());
            None
        }
    }
}

/// The writer the declaration names, if it names one, made to be `boot`: the real one is not in a clone.
fn with_the_writer(mut declaration: toml::Value, boot: &[u8]) -> toml::Value {
    if let Some(writer) = declaration
        .get_mut("install")
        .and_then(|i| i.get_mut("partition_write"))
        .and_then(|w| w.get_mut("writer"))
    {
        writer["sha256"] = toml::Value::String(sha256(boot));
    }
    declaration
}

/// The pinned release's plan of `declaration` over a pack whose boot image is `boot`: what it said, and whether it
/// made a plan of writes.
fn plan(
    program: &Path,
    name: &str,
    declaration: &toml::Value,
    boot: &[u8],
) -> (bool, String, Option<String>) {
    let dir = std::env::temp_dir().join(format!("surya-plan-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<String> = [
        ("rootfs", "rootfs.img", "ext4", &b"a stand-in rootfs"[..]),
        ("boot", "boot.img", "android-bootimg", boot),
        ("root", "root.tar.gz", "tar+gzip", &b"a stand-in root"[..]),
    ]
    .into_iter()
    .map(|(name, file, format, bytes)| {
        std::fs::write(dir.join(file), bytes).unwrap();
        format!(
            r#"{{"name":"{name}","filename":"{file}","format":"{format}","size":{},"sha256":"{}"}}"#,
            bytes.len(),
            sha256(bytes)
        )
    })
    .collect();
    let set = format!(
        r#"{{"version":2,"compatible":"xiaomi-surya","arch":"aarch64","image":"surya-root","made_by":"a test","may_not_be_passed_on":[],"files":[{}]}}"#,
        files.join(",")
    );
    std::fs::write(dir.join("image-set.json"), set).unwrap();
    std::fs::write(
        dir.join("device.toml"),
        toml::to_string(declaration).unwrap(),
    )
    .unwrap();
    let done = Command::new("timeout")
        .arg("60")
        .arg(program)
        .args(["plan", "now", "--device"])
        .arg(dir.join("device.toml"))
        .arg("--set")
        .arg(dir.join("image-set.json"))
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
    let writes = std::fs::read_to_string(dir.join("install-write.toml")).ok();
    std::fs::remove_dir_all(&dir).unwrap();
    (done.status.success(), said, writes)
}

#[test]
fn a_start_plans_a_pack_whose_boot_image_is_the_writers() {
    let Some(program) = pinned() else { return };
    let device = with_the_writer(toml::from_str(&lab("device.toml")).unwrap(), BOOT);
    let (made, said, writes) = plan(&program, "start", &device, BOOT);
    assert!(made, "{said}");
    assert_eq!(writes, None, "a start's plan carries a write: {said}");
}

/// `boot` keeps D: the write's plan names `userdata` and no other partition, whatever boot image the pack holds.
#[test]
fn a_write_is_planned_from_its_own_declaration_and_writes_userdata_alone() {
    let Some(program) = pinned() else { return };
    let composed =
        surya_steps::write_declaration::composed(&lab("device.toml"), &lab("write.toml")).unwrap();

    let (made, said, writes) = plan(
        &program,
        "write",
        &with_the_writer(composed, BOOT),
        OTHER_BOOT,
    );
    let writes: toml::Value = toml::from_str(&writes.unwrap_or_else(|| panic!("{said}"))).unwrap();
    assert!(made, "{said}");
    let parts: Vec<&str> = writes["install"]["partition_write"]["partition"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["partlabel"].as_str())
        .collect();
    assert_eq!(parts, ["userdata"], "{writes}");
}
