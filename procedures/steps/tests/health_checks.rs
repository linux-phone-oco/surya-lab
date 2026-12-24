//! surya's own checks of its Debian root that depend on what the root has: run by `sh` as the suite runs them, with the
//! suite's library of lpoco-health 0.65.6 (captured from its .deb) and, under LPOCO_HEALTH_ROOT, what the root started
//! in a virtual machine said in /proc/mounts and /proc/swaps (captured, research surya-root-health-vm).

use std::path::{Path, PathBuf};
use std::process::Command;

const MOUNTS: &str = include_str!("fixtures/root-in-memory-mounts.cap");
const MOUNTS_LOOP: &str = include_str!("fixtures/root-with-a-loop-mounted-mounts.cap");
const SWAPS: &str = include_str!("fixtures/root-in-memory-swaps.cap");
const LIBRARY: &str = "lpoco-health-0.65.6-lib.sh.cap";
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
    let library = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(LIBRARY);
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

/// A disk's `stat` as the kernel writes it, seventeen fields (Documentation/block/stat.rst): read, nothing written
/// (field 7) and nothing discarded (field 14).
const UNWRITTEN: &str =
    "     120        0     9600       40        0        0        0        0        0       60       40        0        0        0        0        0        0\n";

/// The files of a root in memory with one disk and one partition, then `change` laid over them.
fn with_disks(change: &[(&str, &str)]) -> String {
    let mut files = vec![
        ("proc/mounts", MOUNTS),
        ("proc/swaps", SWAPS),
        ("sys/class/block/sda/stat", UNWRITTEN),
        ("sys/class/block/sda/ro", "1\n"),
        ("sys/class/block/sda/queue/iostats", "1\n"),
        ("sys/class/block/sda7/stat", UNWRITTEN),
        ("sys/class/block/sda7/ro", "1\n"),
    ];
    files.extend_from_slice(change);
    storage(&files)
}

#[test]
fn a_root_in_memory_has_touched_no_storage() {
    let line = with_disks(&[]);
    assert!(
        line.starts_with("pass ") && line.contains("2 block devices"),
        "{line}"
    );
}

#[test]
fn a_write_a_discard_a_writable_or_an_uncounted_device_fails_and_is_named() {
    let written = UNWRITTEN.replace(
        "        0        0        0        0        0       60",
        "        0        0        8        0        0       60",
    );
    let discarded = UNWRITTEN.replace(
        "       40        0        0        0        0        0        0\n",
        "       40        0        0       16        0        0        0\n",
    );
    for (path, text, word) in [
        (
            "sys/class/block/sda7/stat",
            written.as_str(),
            "sda7: 8 sectors written",
        ),
        (
            "sys/class/block/sda7/stat",
            discarded.as_str(),
            "16 discarded",
        ),
        ("sys/class/block/sda7/stat", "", "sda7: counters unread"),
        ("sys/class/block/sda7/ro", "0\n", "sda7: not read-only"),
        (
            "sys/class/block/sda/queue/iostats",
            "0\n",
            "sda: not counted",
        ),
    ] {
        let line = with_disks(&[(path, text)]);
        assert!(
            line.starts_with("fail ") && line.contains(word),
            "{word}: {line}"
        );
    }
}

#[test]
fn a_mounted_device_and_a_swap_fail_and_are_named() {
    let line = with_disks(&[("proc/mounts", MOUNTS_LOOP)]);
    assert!(
        line.starts_with("fail ") && line.contains("/dev/loop0 on /mnt"),
        "{line}"
    );
    let line = with_disks(&[(
        "proc/swaps",
        "Filename Type Size Used Priority\n/dev/sda3 partition 1 0 -2\n",
    )]);
    assert!(
        line.starts_with("fail ") && line.contains("swap: /dev/sda3"),
        "{line}"
    );
}

#[test]
fn what_cannot_be_read_fails() {
    let line = storage(&[("proc/mounts", MOUNTS)]);
    assert!(line.starts_with("fail "), "{line}");
    // no /sys/class/block: nothing is shown
    let line = storage(&[("proc/mounts", MOUNTS), ("proc/swaps", SWAPS)]);
    assert!(line.starts_with("fail "), "{line}");
    // and no block device in it, but the memory's own
    let line = storage(&[
        ("proc/mounts", MOUNTS),
        ("proc/swaps", SWAPS),
        ("sys/class/block/ram0/ro", "0\n"),
    ]);
    assert!(
        line.starts_with("fail ") && line.contains("none to read"),
        "{line}"
    );
}

#[test]
fn the_captured_library_is_of_the_release_the_root_takes() {
    let device: toml::Value = toml::from_str(include_str!("../../../device.toml")).unwrap();
    let package = device["package_files"]["debian"]["lpoco-health"]["file"]
        .as_str()
        .unwrap();
    // LIBRARY's name says the release it was captured from
    assert!(
        LIBRARY.contains(&format!("-{}-", package.split('_').nth(1).unwrap())),
        "{LIBRARY} is not of {package}: capture lib.sh out of the new .deb"
    );
}

#[test]
fn a_clock_is_measured_only_where_somebody_set_it() {
    let clock = |files: &[(&str, &str)]| says("clock-rests-on.sh", "clock-measured", files);
    let line = clock(&[]);
    assert!(
        line.starts_with("skip ") && line.contains("floor alone"),
        "{line}"
    );
    let line = clock(&[("run/clock-measured", "set from the lab machine at T\n")]);
    assert!(
        line.starts_with("pass ") && line.contains("lab machine at T"),
        "{line}"
    );
    let line = clock(&[("run/systemd/timesync/synchronized", "")]);
    assert!(
        line.starts_with("pass ") && line.contains("over the network"),
        "{line}"
    );
    // the start program writes the mark the check reads
    assert_eq!(surya_steps::root_start::CLOCK_MARK, "/run/clock-measured");
}

/// The start program's own script, run by `sh` with a `date` that takes a new time or refuses it: the mark is left
/// only by a clock that was set.
#[test]
fn a_clock_that_was_not_set_leaves_no_mark() {
    use std::os::unix::fs::PermissionsExt;
    for (on_set, marked) in [("exit 0", true), ("exit 1", false)] {
        let dir = std::env::temp_dir().join(format!("surya-clock-{}-{marked}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let date = dir.join("date");
        std::fs::write(
            &date,
            format!("#!/bin/sh\ncase \"$*\" in *-s*) {on_set} ;; *) echo 7 ;; esac\n"),
        )
        .unwrap();
        std::fs::set_permissions(&date, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mark = dir.join("mark");
        let script = surya_steps::root_start::set_clock_marked(1, mark.to_str().unwrap());
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
        let out = Command::new("sh")
            .args(["-c", &script])
            .env("PATH", path)
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(mark.exists(), marked, "{on_set}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_partition_is_named_by_its_label() {
    let written = UNWRITTEN.replace(
        "        0        0        0        0        0       60",
        "        0        0        8        0        0       60",
    );
    let line = with_disks(&[
        ("sys/class/block/sda7/stat", written.as_str()),
        (
            "sys/class/block/sda7/uevent",
            "MAJOR=8\nDEVNAME=sda7\nPARTNAME=modemst1\n",
        ),
    ]);
    assert!(
        line.starts_with("fail ") && line.contains("modemst1: 8 sectors written"),
        "{line}"
    );
}

/// The kernel log while the ramdisk has no panel firmware, and across the hand-over to the root (captured, the root's
/// first start of 2026-12-24); the lines of a chip that took its firmware (captured from the old system, 2026-12-23).
const NO_FIRMWARE: &str = include_str!("fixtures/nt36xxx-no-firmware.cap");
const LOADED: &str = include_str!("fixtures/nt36xxx-loaded.cap");

/// The line `touch-firmware.sh` says of a kernel log, read as the suite's `klog` reads it: by `journalctl`; `absent` is
/// `[health] absent`, as the phone's `health.env` carries it.
fn touch_says(log: &str, absent: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "surya-touch-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("klog"), log).unwrap();
    std::fs::create_dir_all(dir.join("etc/lpoco-health")).unwrap();
    std::fs::write(
        dir.join("etc/lpoco-health/health.env"),
        format!("ABSENT='{absent}'\n"),
    )
    .unwrap();
    let journalctl = dir.join("journalctl");
    std::fs::write(
        &journalctl,
        format!("#!/bin/sh\ncat '{}'\n", dir.join("klog").display()),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&journalctl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new("sh")
        .arg(lab().join("tests/health/base/touch-firmware.sh"))
        .env(
            "LPOCO_HEALTH_LIB",
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(LIBRARY),
        )
        .env("LPOCO_HEALTH_ROOT", &dir)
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
fn the_touch_firmware_is_loaded_only_when_the_chip_says_so() {
    let line = touch_says(NO_FIRMWARE, "");
    assert!(
        line.starts_with("fail touch-firmware-loaded touchscreen") && line.contains("3 tries"),
        "{line}"
    );
    // the phone's expected order: the ramdisk's tries, then the root's firmware
    let line = touch_says(&format!("{NO_FIRMWARE}{LOADED}"), "");
    assert!(
        line.starts_with("pass ") && line.contains("after 3 tries"),
        "{line}"
    );
    let line = touch_says(LOADED, "");
    assert!(
        line.starts_with("pass ") && line.contains("after 0 tries"),
        "{line}"
    );
    let line = touch_says("", "");
    assert!(line.starts_with("fail "), "{line}");
    // a root that declares no touchscreen is not measured, never failing
    let line = touch_says(NO_FIRMWARE, "wifi touchscreen jack");
    assert!(line.starts_with("skip "), "{line}");
    // once the chip ran its firmware, no try may fail again
    let line = touch_says(&format!("{LOADED}{NO_FIRMWARE}"), "");
    assert!(
        line.starts_with("fail ") && line.contains("3 tries after that"),
        "{line}"
    );
}

/// The kernel's error lines of a start, as `journalctl -p err -o cat` gives them: here the captured messages of the
/// tries, without the stream's own head.
fn errors(count: usize) -> String {
    let message = NO_FIRMWARE
        .lines()
        .find(|l| l.contains("request fw fail"))
        .and_then(|l| l.split_once(';'))
        .expect("a captured try")
        .1;
    format!("{message}\n").repeat(count)
}

#[test]
fn an_error_that_repeats_itself_without_end_fails_and_is_named() {
    let says_of = |log: &str| {
        let dir = std::env::temp_dir().join(format!(
            "surya-errors-{}-{}-{:?}",
            std::process::id(),
            log.len(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("klog"), log).unwrap();
        std::fs::write(
            dir.join("journalctl"),
            format!("#!/bin/sh\ncat '{}'\n", dir.join("klog").display()),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            dir.join("journalctl"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        let out = Command::new("sh")
            .arg(lab().join("tests/health/base/no-endless-error.sh"))
            .env(
                "LPOCO_HEALTH_LIB",
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures")
                    .join(LIBRARY),
            )
            .env(
                "PATH",
                format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
            )
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let line = says_of(&errors(910));
    assert!(
        line.starts_with("fail no-error-without-end kernel") && line.contains("910 times"),
        "{line}"
    );
    let line = says_of(&errors(20));
    assert!(line.starts_with("pass "), "{line}");
    // invented addresses of the documentation ranges (RFC 7042, 5737, 3849): none of their letters stays in the line
    let line = says_of(
        &"wlan0: station 00:00:5e:00:53:af gone, 192.0.2.7 via 2001:db8::ab:1, fe80::200:5eff:fe00:53af%wlan0\n"
            .repeat(21),
    );
    assert!(
        line.starts_with("fail ") && line.ends_with("station ADDR gone, ADDR via ADDR, ADDR"),
        "{line}"
    );
    let line = says_of("");
    assert!(
        line.starts_with("pass ") && line.contains("0 times"),
        "{line}"
    );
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
