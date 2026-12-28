//! The two judgements of which system answers, and the guard run by the lab machine's own `sh`.
//! The values of `/`: `overlay` is what the write day read of the written system (2026-12-28, its record), `tmpfs` what
//! the health check of a root started from memory said of `/` (start-root-from-memory 2026-12-26-9, health.txt).

use super::*;
use std::process::Command;

const ID: &str = "fd644f4d-15cf-4e37-a840-30ee15339ebb";

fn set() -> SetSums {
    SetSums::of("c", "p")
}

fn said(root: &str, ext4: &str) -> String {
    let set = set();
    format!(
        "@boot={ID}\n@root={root}\n@ext4={ext4}\n@composition={}\n@packages={}\n@whole\n",
        set.composition, set.packages
    )
}

fn speaking(root: &str, ext4: &str) -> Speaking {
    read(&said(root, ext4)).unwrap()
}

#[test]
fn only_the_set_over_userdata_is_the_kept_base() {
    speaking("overlay", "userdata ").kept_base(&set()).unwrap();
    for (root, ext4) in [
        ("tmpfs", "userdata "),
        ("overlay", ""),
        ("overlay", "userdata super "),
        ("tmpfs", ""),
    ] {
        assert!(
            speaking(root, ext4).kept_base(&set()).is_err(),
            "{root} {ext4}"
        );
    }
}

#[test]
fn only_the_set_in_memory_and_off_userdata_is_a_root_started_from_memory() {
    speaking("tmpfs", "").from_memory(&set()).unwrap();
    assert!(speaking("overlay", "userdata ")
        .from_memory(&set())
        .is_err());
    // the same set in memory, but with the storage's root mounted under it
    assert!(speaking("tmpfs", "userdata ")
        .from_memory(&set())
        .unwrap_err()
        .contains("stands on userdata"));
}

#[test]
fn another_set_is_neither() {
    let other = SetSums::of("other", "p");
    assert!(speaking("tmpfs", "")
        .from_memory(&other)
        .unwrap_err()
        .contains("composition"));
    assert!(speaking("overlay", "userdata ")
        .kept_base(&SetSums::of("c", "other"))
        .unwrap_err()
        .contains("packages"));
}

#[test]
fn a_cut_answer_or_one_without_a_boot_id_tells_nothing() {
    let whole = said("tmpfs", "");
    assert!(read(&whole.replace("@whole\n", "")).is_err());
    assert!(read(&whole.replace(ID, "")).is_err());
    // an id that could leave its quotes in the guard is no id
    assert!(read(&whole.replace(ID, "';reboot;'-'-'-'-aaaaaaaaaaaaaaaaaaaaa")).is_err());
}

#[test]
fn what_stands_after_the_guard_runs_on_its_own_start_alone() {
    let own = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
    let run = |boot: &str| {
        Command::new("sh")
            .args(["-c", &format!("{}echo ran", guard(boot))])
            .output()
            .unwrap()
    };
    assert_eq!(String::from_utf8_lossy(&run(own.trim()).stdout), "ran\n");
    let other = run(ID);
    assert_eq!(other.status.code(), Some(ANOTHER_SYSTEM));
    assert!(other.stdout.is_empty());
    assert!(String::from_utf8_lossy(&other.stderr).contains("another system answers"));
}
