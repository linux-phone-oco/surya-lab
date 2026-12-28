//! The part power-key without a phone: what `parts/power-key.toml` tells logind, and surya's health check of it, run by
//! `sh` with the suite's library, a `busctl` that answers and a root with a bus or without one.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const PART: &str = include_str!("../../../parts/power-key.toml");

// busctl's own lines for these two properties, read off a lab machine's logind (systemd 262), whose two values are the
// defaults: the short press's there is the word the long press's must be here, and the other way round
const SAID_POWEROFF: &str = r#"s "poweroff""#;
const SAID_IGNORE: &str = r#"s "ignore""#;

fn part() -> toml::Value {
    toml::from_str(PART).expect("a part")
}

/// The value the part's drop-in of logind's configuration gives `key`.
fn set_by_the_part(key: &str) -> String {
    let part = part();
    let file = &part["file"][0];
    let path = file["path"].as_str().expect("path");
    assert!(path.starts_with("etc/systemd/logind.conf.d/"), "{path}");
    let mut lines = file["content"].as_str().expect("content").lines();
    assert!(lines.any(|l| l == "[Login]"), "no [Login] section");
    lines
        .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
        .unwrap_or_else(|| panic!("no {key} under [Login]"))
        .to_string()
}

/// The check's line in a root with `bus` in usr/bin, or none, when `busctl`, asked logind for the two properties,
/// says `short` and `long`.
fn check(name: &str, bus: Option<&str>, short: &str, long: &str) -> String {
    let dir = std::env::temp_dir().join(format!("surya-power-key-{}-{name}", std::process::id()));
    std::fs::create_dir_all(dir.join("usr/bin")).unwrap();
    if let Some(bus) = bus {
        std::fs::write(dir.join("usr/bin").join(bus), "").unwrap();
    }
    let busctl = dir.join("busctl");
    std::fs::write(
        &busctl,
        format!(
            "#!/bin/sh\ncase \"$*\" in\n*' HandlePowerKey') echo '{short}' ;;\n*' HandlePowerKeyLongPress') echo '{long}' ;;\nesac\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&busctl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("sh")
        .arg(base.join("../../tests/health/base/power-key.sh"))
        .env("LPOCO_HEALTH_ROOT", &dir)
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

#[test]
fn the_part_brings_the_bus_and_the_setting_together() {
    assert_eq!(set_by_the_part("HandlePowerKey"), "ignore");
    assert_eq!(set_by_the_part("HandlePowerKeyLongPress"), "poweroff");
    assert_eq!(part()["packages"][0].as_str(), Some("dbus"));
    assert_eq!(part()["health"][0].as_str(), Some("power-key"));
}

#[test]
fn with_a_bus_the_check_passes_only_on_what_the_part_sets() {
    for bus in ["dbus-daemon", "dbus-broker"] {
        let line = check(bus, Some(bus), SAID_IGNORE, SAID_POWEROFF);
        assert!(line.starts_with("pass power-key input"), "{line}");
    }
    for (name, short, long) in [
        ("defaults", SAID_POWEROFF, SAID_IGNORE),
        ("nothing-long", SAID_IGNORE, SAID_IGNORE),
        ("no-logind", "", ""),
    ] {
        let line = check(name, Some("dbus-daemon"), short, long);
        assert!(line.starts_with("fail power-key input"), "{name}: {line}");
    }
}

#[test]
fn without_a_bus_nothing_is_measured() {
    let line = check("no-bus", None, "", "");
    assert!(line.starts_with("skip power-key input"), "{line}");
}
