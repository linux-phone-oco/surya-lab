//! The part sound without a phone: `speakers-heard.sh` run by `sh` with stand-ins for the phone's programs, and what
//! `parts/sound.toml` places. The stand-in mixer keeps the amplifiers' volumes; the stand-in finder hears a tone while
//! one of them is up.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The library of the lpoco-health release the root takes (health_checks.rs holds its name to the package).
const LIBRARY: &str = "tests/fixtures/lpoco-health-0.66.11-lib.sh.cap";
const PART: &str = include_str!("../../../parts/sound.toml");

/// What `speakers-heard.sh` said, and every mixer call, with `cards` as /proc/asound/cards and `finder` as the body of
/// the finder's verdict (a shell test: true is heard); `arecord` is the body of the stand-in recorder.
fn heard(name: &str, cards: &str, finder: &str, arecord: &str) -> (Vec<String>, String) {
    let root = std::env::temp_dir().join(format!("surya-sound-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::create_dir_all(root.join("proc/asound")).unwrap();
    std::fs::write(root.join("proc/asound/cards"), cards).unwrap();
    let state = root.display().to_string();
    let program = |name: &str, script: String| {
        let path = root.join("bin").join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    program(
        "amixer",
        format!(
            r#"echo "$*" >>{state}/mixer.log
case "$*" in
*"Left Digital Volume Control"*) for v; do :; done; echo "$v" >{state}/left ;;
*"Right Digital Volume Control"*) for v; do :; done; echo "$v" >{state}/right ;;
esac"#
        ),
    );
    program("alsactl", format!(r#"echo "$*" >>{state}/alsactl.log"#));
    program("arecord", arecord.into());
    program("aplay", ":".into());
    program("sleep", ":".into());
    program(
        "lpoco-health",
        format!(
            r#"[ "$2" = make ] && echo "$*" >>{state}/tones.log
[ "$2" = find ] || exit 0
L=$(cat {state}/left) R=$(cat {state}/right)
if {finder}; then echo '{{"level_dbfs":-30.5,"noise_dbfs":-90.0,"found":true}}'; else echo '{{"level_dbfs":-89.0,"noise_dbfs":-90.0,"found":false}}'; exit 1; fi"#
        ),
    );
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new("sh")
        .arg(lab.join("tests/health/base/speakers-heard.sh"))
        .env(
            "PATH",
            format!(
                "{}:{}",
                root.join("bin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env(
            "LPOCO_HEALTH_LIB",
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(LIBRARY),
        )
        .env("LPOCO_HEALTH_ROOT", &root)
        .env("TEST_TONE_DBFS", "-6")
        .env("TEST_VOLUME", "20%")
        .output()
        .unwrap();
    let read = |log: &str| std::fs::read_to_string(root.join(log)).unwrap_or_default();
    let calls = format!(
        "{}{}{}",
        read("tones.log"),
        read("mixer.log"),
        read("alsactl.log")
    );
    let _ = std::fs::remove_dir_all(&root);
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(String::from)
        .collect();
    (lines, calls)
}

const CARD: &str = " 0 [X3             ]: sm8250 - POCO X3\n";
const AMPS: &str = r#"[ "$L" -gt 0 ] || [ "$R" -gt 0 ]"#;

fn outcomes(lines: &[String]) -> Vec<(String, String)> {
    lines
        .iter()
        .map(|l| {
            let mut w = l.split_whitespace();
            let outcome = w.next().unwrap().to_string();
            (w.next().unwrap().to_string(), outcome)
        })
        .collect()
}

fn of(lines: &[String]) -> Vec<String> {
    outcomes(lines)
        .into_iter()
        .map(|(test, outcome)| format!("{test} {outcome}"))
        .collect()
}

#[test]
fn each_speaker_and_the_earpiece_are_heard_quietly_and_gone_with_the_amplifiers_off() {
    let (lines, calls) = heard("good", CARD, AMPS, ":");
    // every tone is made quiet, never at the tool's own level
    let made: Vec<&str> = calls
        .lines()
        .filter(|l| l.starts_with("tone make"))
        .collect();
    assert_eq!(made.len(), 4, "{calls}");
    assert!(
        made.iter()
            .all(|l| l.contains("--raw --channels 2 ") && l.contains("--level -47.9 ")),
        "{made:?}"
    );
    assert_eq!(
        of(&lines),
        [
            "speaker-left-heard pass",
            "speaker-right-heard pass",
            "earpiece-heard pass",
            "speakers-silent-amps-off pass"
        ]
    );
    // -6 dBFS at 20 % on a cubic volume curve: never full scale
    assert!(lines.iter().all(|l| l.contains("-47.9 dBFS")), "{lines:?}");
    // the mixer is saved before and put back after
    assert!(
        calls.contains("store 0") && calls.trim_end().ends_with("restore 0"),
        "{calls}"
    );
    // one amplifier at a time: the other is at its lowest
    assert!(
        calls.contains("cset name=Right Digital Volume Control 0"),
        "{calls}"
    );
}

#[test]
fn a_microphone_that_hears_nothing_fails_the_speakers() {
    let (lines, _) = heard("deaf", CARD, "false", ":");
    let said = of(&lines);
    assert_eq!(said[0], "speaker-left-heard fail");
    assert_eq!(said[2], "earpiece-heard fail");
}

#[test]
fn a_tone_found_with_the_amplifiers_off_fails_that_it_went_through_the_air() {
    let (lines, _) = heard("digital", CARD, "true", ":");
    assert_eq!(of(&lines)[3], "speakers-silent-amps-off fail");
}

#[test]
fn without_a_card_each_test_fails() {
    let (lines, calls) = heard("nocard", "--- no soundcards ---\n", AMPS, ":");
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|l| l.starts_with("fail ")), "{lines:?}");
    assert!(calls.is_empty(), "{calls}");
}

/// A recording that failed is judged never heard and never gone: the last one is not listened to again.
#[test]
fn a_failed_recording_fails_every_test() {
    let (lines, _) = heard("norec", CARD, AMPS, "exit 1");
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|l| l.starts_with("fail ")), "{lines:?}");
}

#[test]
fn the_hifi_verb_sets_no_voice_control_which_only_the_calls_topic_has() {
    let part: toml::Value = toml::from_str(PART).unwrap();
    let hifi = part["file"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"].as_str() == Some("usr/share/alsa/ucm2/Xiaomi/surya/HiFi.conf"))
        .and_then(|f| f["content"].as_str())
        .unwrap();
    assert!(!hifi.contains("VoiceMMode1"), "{hifi}");
}
