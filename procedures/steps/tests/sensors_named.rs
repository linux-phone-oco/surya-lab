//! `/usr/libexec/surya-sensors-named` of part sensors without a phone, run by `sh` with an `ssccli` and a `sleep`
//! that answer. ssccli 0.4.4 exits 0 for a sensor it found and enabled, and not 0 for one the DSP does not name
//! (src/libssc-cli.c).

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const PART: &str = include_str!("../../../parts/sensors.toml");

fn script() -> String {
    let part: toml::Value = toml::from_str(PART).expect("a part");
    part["file"]
        .as_array()
        .expect("files")
        .iter()
        .find(|f| f["path"].as_str() == Some("usr/libexec/surya-sensors-named"))
        .expect("the script")["content"]
        .as_str()
        .expect("content")
        .to_string()
}

/// What the script says and how it ends, with an `ssccli` that is this `sh` text, and `bound` seconds where given.
fn run(name: &str, ssccli: &str, bound: Option<&str>) -> String {
    let dir = std::env::temp_dir().join(format!("surya-named-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (tool, text) in [
        (
            "ssccli",
            format!(
                "#!/bin/sh\nasked={}\n{ssccli}\n",
                dir.join("asked").display()
            ),
        ),
        ("sleep", "#!/bin/sh\n".into()),
        ("timeout", "#!/bin/sh\nshift\nexec \"$@\"\n".into()),
    ] {
        std::fs::write(dir.join(tool), text).unwrap();
        std::fs::set_permissions(dir.join(tool), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(dir.join("named"), script()).unwrap();
    let mut command = Command::new("sh");
    if let Some(bound) = bound {
        command.env("SURYA_NAMED_S", bound);
    }
    let out = command
        .arg(dir.join("named"))
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .output()
        .unwrap();
    assert!(out.status.success(), "the proxy starts all the same");
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn it_ends_when_every_sensor_is_named_and_says_the_round() {
    assert_eq!(
        run("all", "exit 0", None),
        "surya-sensors-named: the DSP names all, at round 1"
    );
    // light is named from its second asking on
    let late = r#"[ "$2" != light ] || { [ -e "$asked" ] || { : > "$asked"; exit 1; }; }"#;
    assert_eq!(
        run("late", late, None),
        "surya-sensors-named: the DSP names all, at round 2"
    );
}

#[test]
fn at_the_bound_the_missing_ones_are_named() {
    assert_eq!(
        run("never", r#"[ "$2" = accelerometer ]"#, Some("0")),
        "surya-sensors-named: not named after 0 s, 1 rounds: light proximity"
    );
}

#[test]
fn how_the_registry_answered_the_first_question_of_all_is_said_once() {
    // libssc 0.4.4's own words, read out of libssc.so.2 of the packed root
    let empty =
        r#"echo "(ssccli:1): libssc-DEBUG: 'registry' sensor unavailable, retrying... (1/100)""#;
    let said = run("registry", empty, None);
    assert_eq!(
        said.matches("'registry' sensor unavailable").count(),
        1,
        "{said}"
    );
    assert!(said.ends_with("at round 1"), "{said}");
}
