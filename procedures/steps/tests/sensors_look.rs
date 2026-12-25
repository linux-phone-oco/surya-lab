//! `/usr/libexec/surya-sensors-look` of part sensors (a trial's) without a phone, run by `sh` with tools that answer.

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const PART: &str = include_str!("../../../parts/sensors.toml");

fn script() -> String {
    let part: toml::Value = toml::from_str(PART).expect("a part");
    part["file"]
        .as_array()
        .expect("files")
        .iter()
        .find(|f| f["path"].as_str() == Some("usr/libexec/surya-sensors-look"))
        .expect("the script")["content"]
        .as_str()
        .expect("content")
        .to_string()
}

/// What the script says when `ssccli` is this `sh` text and hexagonrpcd is active or not.
fn run(name: &str, when: &str, ssccli: &str, active: bool) -> String {
    let dir = std::env::temp_dir().join(format!("surya-look-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let systemctl = format!(
        "[ \"$1\" != is-active ] && echo \"asked: $*\" >&2 && exit 0\nexit {}",
        i32::from(!active)
    );
    for (tool, text) in [
        ("qrtr-lookup", "echo '  400 1 0 5 9'"),
        ("ssccli", ssccli),
        ("systemctl", &systemctl),
        ("journalctl", "echo 'Service SSC not found'"),
        ("sleep", ""),
        ("cut", "echo 90"),
        ("timeout", "shift\nexec \"$@\""),
    ] {
        std::fs::write(dir.join(tool), format!("#!/bin/sh\n{text}\n")).unwrap();
        std::fs::set_permissions(dir.join(tool), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(dir.join("look"), script()).unwrap();
    let out = Command::new("sh")
        .arg(dir.join("look"))
        .arg(when)
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .output()
        .unwrap();
    assert!(out.status.success(), "it holds nothing up");
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned()
}

#[test]
fn as_the_proxy_starts_one_process_lists_the_services_and_holds_nothing_up() {
    assert!(PART.contains("\nExecStartPre=-/usr/bin/qrtr-lookup\n"));
}

#[test]
fn late_with_every_sensor_named_it_changes_nothing() {
    let said = run("good", "late", "exit 0", true);
    assert!(
        said.contains("surya-look late: ssccli proximity: exit 0"),
        "{said}"
    );
    assert!(!said.contains("restart"), "{said}");
}

#[test]
fn late_with_one_missing_it_looks_first_and_then_restarts_the_daemon_once() {
    let said = run(
        "bad",
        "late",
        r#"[ "$2" != proximity ] || { echo why; exit 1; }"#,
        true,
    );
    let step = said.find("CURE STEP").expect("the step");
    assert!(
        said.find("ssccli proximity: exit 1").unwrap() < step,
        "{said}"
    );
    assert!(said.contains("Service SSC not found"), "{said}");
    assert_eq!(
        said.matches("asked: restart hexagonrpcd-adsp-sensorspd")
            .count(),
        1
    );
    assert!(
        said.contains("surya-look after-restart: ssccli proximity: exit 1"),
        "{said}"
    );
}

#[test]
fn a_daemon_that_never_started_is_not_started_by_it() {
    let said = run("never", "late", "exit 1", false);
    assert!(!said.contains("asked: restart"), "{said}");
    assert!(!said.contains("ssccli"), "{said}");
    assert!(said.contains("qrtr-lookup"), "{said}");
}
