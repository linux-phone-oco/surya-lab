//! surya's light check without a phone, run by `sh` with the suite's library, a `busctl` and a `monitor-sensor` that
//! answer.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

// monitor-sensor 3.9's own lines, its format strings as read out of the packed root's /usr/bin/monitor-sensor
const HAS: &str = "=== Has ambient light sensor (value: 12.000000, unit: lux)";
const CHANGED: &str = "    Light changed: 12.000000 (lux)";

/// The check's line when the proxy says `has` of its light sensor and monitor-sensor says `said`.
fn check(has: &str, said: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "surya-light-{}-{:?}",
        std::process::id(),
        (has, said.len())
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("busctl", format!("#!/bin/sh\necho 'b {has}'\n")),
        ("monitor-sensor", format!("#!/bin/sh\necho '{said}'\n")),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("sh")
        .arg(base.join("../../tests/health/base/light-reads.sh"))
        .env(
            "LPOCO_HEALTH_LIB",
            base.join("tests/fixtures/lpoco-health-0.65.6-lib.sh.cap"),
        )
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_check_passes_only_with_the_sensor_and_a_value() {
    for said in [HAS, CHANGED] {
        let line = check("true", said);
        assert!(line.starts_with("pass light-reads sensors"), "{line}");
    }
    for (has, said) in [("false", HAS), ("true", "Waiting")] {
        let line = check(has, said);
        assert!(line.starts_with("fail light-reads sensors"), "{line}");
    }
}
