//! surya's own checks of its Debian root that depend on what the root has: run by `sh` as the suite runs them, with the
//! suite's library of lpoco-health 0.64.2 (captured from its .deb) and, under LPOCO_HEALTH_ROOT, what the root started
//! in a virtual machine said in /proc/mounts and /proc/swaps (captured, research surya-root-health-vm).

use std::path::{Path, PathBuf};
use std::process::Command;

const MOUNTS: &str = include_str!("fixtures/root-in-memory-mounts.cap");
const MOUNTS_LOOP: &str = include_str!("fixtures/root-with-a-loop-mounted-mounts.cap");
const SWAPS: &str = include_str!("fixtures/root-in-memory-swaps.cap");
const PART: &str = include_str!("../../../parts/lab/health.toml");

fn lab() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The line `check` says of `test` with these files under its LPOCO_HEALTH_ROOT.
fn says(check: &str, test: &str, files: &[(&str, &str)]) -> String {
    // one folder a test: they run beside each other
    let thread = std::thread::current().id();
    let root = std::env::temp_dir().join(format!(
        "surya-health-{}-{test}-{thread:?}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let library =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lpoco-health-0.64.2-lib.sh.cap");
    let out = Command::new("sh")
        .arg(lab().join("tests/health/base").join(check))
        .env("LPOCO_HEALTH_LIB", library)
        .env("LPOCO_HEALTH_ROOT", &root)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let said = String::from_utf8_lossy(&out.stdout);
    said.lines()
        .find(|l| l.split_whitespace().nth(1) == Some(test))
        .unwrap_or_else(|| panic!("{check} says nothing of {test}: {said}"))
        .to_string()
}

fn storage(files: &[(&str, &str)]) -> String {
    says("boot-basics.sh", "storage-untouched", files)
}

#[test]
fn a_root_in_memory_has_touched_no_storage() {
    let line = storage(&[("proc/mounts", MOUNTS), ("proc/swaps", SWAPS)]);
    assert!(line.starts_with("pass "), "{line}");
}

#[test]
fn a_mounted_device_fails_and_is_named() {
    let line = storage(&[("proc/mounts", MOUNTS_LOOP), ("proc/swaps", SWAPS)]);
    assert!(
        line.starts_with("fail ") && line.contains("/dev/loop0 on /mnt"),
        "{line}"
    );
}

#[test]
fn what_cannot_be_read_fails() {
    let line = storage(&[("proc/mounts", MOUNTS)]);
    assert!(line.starts_with("fail "), "{line}");
}

#[test]
fn a_root_without_a_modem_asks_no_sim() {
    let part: toml::Value = toml::from_str(PART).unwrap();
    let env = part["file"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"].as_str() == Some("etc/lpoco-health/health.env"))
        .and_then(|f| f["content"].as_str())
        .unwrap();
    let line = says(
        "buttons-rtc-sim.sh",
        "sim-ready",
        &[("etc/lpoco-health/health.env", env)],
    );
    assert!(line.starts_with("skip "), "{line}");
}
