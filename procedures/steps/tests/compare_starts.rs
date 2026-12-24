//! The step of `procedures/compare-starts.rs` itself, over kept folders: it reads device.toml as that procedure finds
//! it, under its own name and not the start's. A test binary of its own, as it gives the process another HOME.

use surya_steps::proof::the_last_three_starts_agree;

const ROOT_TXT: &str = include_str!("fixtures/proof/root-210618.txt");
const HEALTH: &str =
    include_str!("../../../research/surya-bare-root-first-boot/2026-12-23-root-timer/health.txt");

#[test]
fn three_kept_starts_the_third_ending_on_n_are_refused_for_that_alone() {
    let device: toml::Value = toml::from_str(include_str!("../../../device.toml")).unwrap();
    let start = &device["procedures"]["surya-start-root-from-memory"];
    // the root a start starts: the candidate's while one is declared beside the proven one
    let root = start
        .get("candidate_root_sha256")
        .unwrap_or(&start["root_sha256"])
        .as_str()
        .unwrap();
    let hold = start["hold"].as_integer().unwrap();
    let home = std::env::temp_dir().join(format!("surya-compare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let runs = home.join(".local/share/devlab/xiaomi-surya/start-root-from-memory");
    for (name, letter) in [
        ("2026-12-24-2", "a"),
        ("2026-12-24-3", "a"),
        ("2026-12-24-4", "n"),
    ] {
        let run = runs.join(name);
        std::fs::create_dir_all(&run).unwrap();
        let put = |file: &str, text: &str| std::fs::write(run.join(file), text).unwrap();
        put("declared.txt", &format!("root {root}\n"));
        put("outcome.txt", &format!("OUTCOME ({letter}): words\n"));
        put("health.txt", HEALTH);
        put("root.txt", ROOT_TXT);
        if name == "2026-12-24-3" {
            put("held.txt", &format!("held {hold} s, uptime 3700 s\n"));
            put("health-end.txt", HEALTH);
        }
    }
    std::env::set_var("HOME", &home);
    let said = the_last_three_starts_agree().unwrap_err();
    std::fs::remove_dir_all(home).unwrap();
    assert_eq!(
        said,
        format!(
            "the starts do not agree: root.tar.gz {root}\n2026-12-24-4: ended on (n), not on (a)"
        )
    );
}
