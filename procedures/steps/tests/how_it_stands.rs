//! What a visitor reads first (docs/composed/stands.md, written from the summary `debian-on-surya`) does not fall
//! behind the proven root: the summary names the pack device.toml declares proven. A candidate that takes its place
//! changes that name, so the change that records it renews the summary too.

use std::path::{Path, PathBuf};

const SUBJECT: &str = "debian-on-surya";

/// The proven pack's folder name: the end of `[procedures.surya-start-root-from-memory] set`.
fn proven(device: &str) -> Result<String, String> {
    let file: toml::Value = toml::from_str(device).map_err(|e| format!("device.toml: {e}"))?;
    file["procedures"]["surya-start-root-from-memory"]["set"]
        .as_str()
        .and_then(|set| set.rsplit('/').next())
        .map(String::from)
        .ok_or_else(|| {
            "device.toml says no [procedures.surya-start-root-from-memory] set".to_string()
        })
}

/// What the summary of `SUBJECT` says, from the base's rows (one JSON object a line).
fn says(summaries: &str) -> Result<String, String> {
    summaries
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|row| row["about"] == SUBJECT)
        .and_then(|row| row["says"].as_str().map(String::from))
        .ok_or_else(|| format!("there is no summary of {SUBJECT}"))
}

fn keeps_up(device: &str, summaries: &str) -> Result<(), String> {
    let proven = proven(device)?;
    // the sentence itself: a name elsewhere in the text (a candidate tried) does not say it is the proven one
    says(summaries)?
        .contains(&format!("The proven root is {proven}."))
        .then_some(())
        .ok_or_else(|| {
            format!(
                "the proven root is {proven} and the summary of {SUBJECT} does not name it: a visitor reads an older \
                 state. Renew it (ikb summary --about {SUBJECT} --says ...; ikb compose)"
            )
        })
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn lab() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn what_a_visitor_reads_first_names_the_proven_root() {
    let held = keeps_up(
        &read(lab().join("device.toml")),
        &read(lab().join("data/summaries.json")),
    );
    assert_eq!(held, Ok(()));
}

#[test]
fn a_proven_root_the_summary_does_not_name_is_said() {
    let device = "[procedures.surya-start-root-from-memory]\nset = \"~/x/root/0123456789ab\"\n";
    let row = |says: &str| format!("{{\"about\":\"{SUBJECT}\",\"says\":\"{says}\"}}\n");
    assert_eq!(
        keeps_up(
            device,
            &row("Three starts. The proven root is 0123456789ab.")
        ),
        Ok(())
    );
    let elsewhere = row("The proven root is ba9876543210. Tried in 0123456789ab: not proven.");
    assert!(keeps_up(device, &elsewhere).is_err());
    let behind = keeps_up(device, &row("The proven root is ba9876543210.")).unwrap_err();
    assert!(behind.contains("0123456789ab"), "{behind}");
    let none = keeps_up(device, "{\"about\":\"deep-sleep\",\"says\":\"x\"}\n").unwrap_err();
    assert!(none.contains("no summary"), "{none}");
}
