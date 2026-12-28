//! The part hung-restart-ends without a phone: the time `parts/hung-restart-ends.toml` gives systemd for the watchdog of
//! a restart, and surya's health check of it, run by `sh` with the suite's library and a `systemctl` that answers.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const PART: &str = include_str!("../../../parts/hung-restart-ends.toml");

/// The time the part's drop-in of systemd's own configuration sets, as written there.
fn set_by_the_part() -> String {
    let part: toml::Value = toml::from_str(PART).expect("a part");
    let file = &part["file"][0];
    let path = file["path"].as_str().expect("path");
    assert!(path.starts_with("etc/systemd/system.conf.d/"), "{path}");
    let mut lines = file["content"].as_str().expect("content").lines();
    assert!(lines.any(|l| l == "[Manager]"), "no [Manager] section");
    lines
        .find_map(|l| l.strip_prefix("RebootWatchdogSec="))
        .expect("RebootWatchdogSec under [Manager]")
        .to_string()
}

/// The check's line when `systemctl`, asked for the manager's RebootWatchdogUSec, says `said`. To anything else it is
/// asked, it says nothing.
fn check(said: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "surya-hung-restart-{}-{said:?}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let systemctl = dir.join("systemctl");
    std::fs::write(
        &systemctl,
        format!(
            "#!/bin/sh\n[ \"$*\" = \"show -p RebootWatchdogUSec --value\" ] && echo '{said}'\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&systemctl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("sh")
        .arg(base.join("../../tests/health/base/hung-restart-ends.sh"))
        .env(
            "LPOCO_HEALTH_LIB",
            base.join("tests/fixtures/lpoco-health-0.66.11-lib.sh.cap"),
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

/// systemd writes the time back as a span, and `30s` as `30s`; `10min` is its default, more than surya's watchdog
/// holds.
#[test]
fn the_check_passes_only_on_the_time_the_part_sets() {
    let line = check(&set_by_the_part());
    assert!(line.starts_with("pass hung-restart-ends kernel"), "{line}");
    for other in ["10min", "0", ""] {
        let line = check(other);
        assert!(
            line.starts_with("fail hung-restart-ends kernel"),
            "{other:?}: {line}"
        );
    }
}
