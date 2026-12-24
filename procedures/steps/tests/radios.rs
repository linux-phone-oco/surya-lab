//! The radios' parts without a phone: the script `parts/wifi.toml` places holds every block device read-only before the
//! modem's servers start or fails, and the checks say a count and a firmware revision and nothing else. The scripts are
//! run by `sh` with stand-ins for the programs of the phone on PATH.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The library of the lpoco-health release the root takes (health_checks.rs holds its name to the package).
const LIBRARY: &str = "tests/fixtures/lpoco-health-0.65.6-lib.sh.cap";

fn lab() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder of the test's own.
struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let root = std::env::temp_dir().join(format!("surya-radios-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("bin")).unwrap();
        Tree(root)
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn program(&self, name: &str, script: &str) {
        self.put(&format!("bin/{name}"), &format!("#!/bin/sh\n{script}\n"));
        std::fs::set_permissions(
            self.0.join("bin").join(name),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }

    /// `sh script` with the tree's programs first on PATH; its exit and both streams.
    fn sh(&self, script: &Path, env: &[(&str, &Path)]) -> (bool, String) {
        let path = format!(
            "{}:{}",
            self.0.join("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let out = Command::new("sh")
            .arg(script)
            .env("PATH", path)
            .envs(env.iter().copied())
            .output()
            .unwrap();
        let said = [out.stdout, out.stderr].concat();
        (out.status.success(), String::from_utf8_lossy(&said).into())
    }

    fn check(&self, name: &str) -> String {
        self.sh(
            &lab().join("tests/health/base").join(name),
            &[
                (
                    "LPOCO_HEALTH_LIB",
                    &Path::new(env!("CARGO_MANIFEST_DIR")).join(LIBRARY),
                ),
                ("LPOCO_HEALTH_ROOT", &self.0),
            ],
        )
        .1
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The text `parts/wifi.toml` places at `path`.
fn placed(path: &str) -> String {
    let part: toml::Value = toml::from_str(include_str!("../../../parts/wifi.toml")).unwrap();
    let file = part["file"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"].as_str() == Some(path))
        .unwrap_or_else(|| panic!("{path} is not placed"));
    // the two it places for a shell to run are executable
    if path.starts_with("usr/libexec/") {
        assert_eq!(file["mode"].as_integer(), Some(0o755), "{path}");
    }
    file["content"].as_str().unwrap().to_string()
}

/// The lock run over a tree with the four partitions rmtfs reads (their labels: walleye's and surya's names, research
/// surya-old-as-reference) and two block devices; `blockdev --setro` marks the device's `ro` as the kernel does.
fn locked(name: &str, labels: &[&str], setro: &str) -> (bool, String, Vec<String>) {
    let tree = Tree::new(name);
    for label in labels {
        tree.put(&format!("dev/disk/by-partlabel/{label}"), "");
    }
    for device in ["sda", "sde2", "loop0"] {
        tree.put(&format!("sys/class/block/{device}/ro"), "0\n");
    }
    tree.program("udevadm", "exit 0");
    let sys = tree.0.join("sys");
    tree.program(
        "blockdev",
        &setro.replace("SYS", &sys.display().to_string()),
    );
    let script = tree.0.join("lock");
    tree.put("lock", &placed("usr/libexec/surya-storage-read-only"));

    let wait = Path::new("0");
    let (ok, said) = tree.sh(
        &script,
        &[
            ("SURYA_DEV", &tree.0.join("dev")),
            ("SURYA_SYS", &sys),
            ("SURYA_WAIT", wait),
        ],
    );
    let ro = ["sda", "sde2", "loop0"]
        .iter()
        .map(|d| std::fs::read_to_string(sys.join(format!("class/block/{d}/ro"))).unwrap())
        .collect();
    (ok, said, ro)
}

const FOUR: [&str; 4] = ["modemst1", "modemst2", "fsg", "fsc"];
const SETS: &str = r#"echo 1 > "SYS/class/block/${2##*/}/ro""#;

#[test]
fn every_block_device_is_read_only_and_the_memorys_are_left_alone() {
    let (ok, said, ro) = locked("locks", &FOUR, SETS);
    assert!(ok && said.contains("2 block devices read-only"), "{said}");
    assert_eq!(ro, ["1\n", "1\n", "0\n"]);
}

#[test]
fn a_missing_partition_or_a_device_left_writable_starts_no_server() {
    let (ok, said, _) = locked("partition", &FOUR[..3], SETS);
    assert!(!ok && said.contains("no partition fsc"), "{said}");
    let (ok, said, _) = locked("writable", &FOUR, "exit 0");
    assert!(
        !ok && said.contains("does not say it is read-only"),
        "{said}"
    );
    let (ok, said, _) = locked("refused", &FOUR, "exit 1");
    assert!(!ok && said.contains("not set read-only"), "{said}");
}

/// `iw dev W scan` prints one line `BSS <address>(on W)` a network, and lines of it indented (iw scan.c,
/// print_bss_handler); the addresses here are of no network.
#[test]
fn a_scan_is_a_count_and_nothing_else() {
    let tree = Tree::new("scan");
    tree.put("sys/class/net/wlan0/operstate", "down\n");
    tree.program("ip", "exit 0");
    tree.program(
        "iw",
        r#"[ "$*" = "dev wlan0 scan passive" ] || exit 9
printf 'BSS 00:00:00:00:00:00(on wlan0)\n\tSSID: nobody\n\tBSS Load:\nBSS 00:00:00:00:00:01(on wlan0)\n'"#,
    );
    let line = tree.check("wifi-scans.sh");
    assert_eq!(
        line.trim(),
        "pass wifi-scans wifi 2 networks heard by a passive scan"
    );
    tree.program("iw", "exit 0");
    assert!(tree.check("wifi-scans.sh").starts_with("fail "));
    tree.program("iw", "exit 1");
    assert!(tree.check("wifi-scans.sh").contains("did not run"));
    tree.put("etc/lpoco-health/health.env", "ABSENT='wifi'\n");
    assert!(tree.check("wifi-scans.sh").starts_with("skip "));
}

/// ModemManager's words of surya's modem, the lines of no identifier: `mmcli -m any` on the old system 2026-12-23
/// (research surya-old-as-reference, the private capture radios-touch-sound-sensors-modem.txt).
const MMCLI: &str = "\
  Hardware |      manufacturer: QUALCOMM INCORPORATED
           |             model: 0
           | firmware revision: MPSS.AT.4.4.c6-00071-RENNELL_GEN_PACK-3.30805.9  1  [May 30 2023 08:00:00]
           |      h/w revision: 10000
           |         supported: gsm-umts, lte
";

#[test]
fn the_modems_firmware_revision_is_said_alone() {
    let tree = Tree::new("firmware");
    tree.program("mmcli", &format!("cat <<'EOF'\n{MMCLI}EOF"));
    assert_eq!(
        tree.check("modem-firmware.sh").trim(),
        "pass modem-firmware modem-data firmware revision: MPSS.AT.4.4.c6-00071-RENNELL_GEN_PACK-3.30805.9  1  [May 30 2023 08:00:00]"
    );
    tree.program("mmcli", "echo 'error: couldn'\\''t find modem' >&2; exit 1");
    assert!(tree.check("modem-firmware.sh").starts_with("fail "));
}

/// The text a part places at `path`, of the two parts whose services' words the run's kernel log must not carry.
fn drop_in(part: &str, path: &str) -> String {
    let part: toml::Value = toml::from_str(part).unwrap();
    let files = part["file"].as_array().unwrap();
    let file = files.iter().find(|f| f["path"].as_str() == Some(path));
    file.unwrap_or_else(|| panic!("{path} is not placed"))["content"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The root forwards every service's info lines to the kernel log, which the lab machine keeps: ModemManager's own
/// words (they hold the SIM's identity) go to a journal of their own, and tqftpserv's lines of the carrier's folder are
/// dropped. A virtual machine shows that systemd does it (research surya-radio-storage-vm's run.sh).
#[test]
fn what_names_a_sim_stays_out_of_the_log_the_run_captures() {
    let modem = drop_in(
        include_str!("../../../parts/modem-manager.toml"),
        "etc/systemd/system/ModemManager.service.d/surya-log.conf",
    );
    assert!(modem.lines().any(|l| l == "LogNamespace=radio"), "{modem}");
    let tftp = drop_in(
        include_str!("../../../parts/wifi.toml"),
        "etc/systemd/system/tqftpserv.service.d/surya.conf",
    );
    assert!(
        tftp.lines().any(|l| l == "LogFilterPatterns=~modem_pr"),
        "{tftp}"
    );
}
