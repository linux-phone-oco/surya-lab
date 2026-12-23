//! The scripts of the way to fastboot run by the lab machine's own `sh`, on files and a `systemd-run` made here:
//! no file of the lab machine's kernel is touched and nothing restarts. The tool is a stand-in that says restart2's
//! words.

use super::*;
use crate::reach::{run, Said};
use std::path::PathBuf;
use std::process::Command;

struct Bench {
    at: PathBuf,
    places: Places,
}

impl Bench {
    fn new(name: &str, mounts: &str) -> Bench {
        let at = std::env::temp_dir().join(format!("surya-send-{name}-{}", std::process::id()));
        std::fs::create_dir_all(at.join("bin")).unwrap();
        std::fs::create_dir_all(at.join("supplies/fg")).unwrap();
        std::fs::write(at.join("boot_id"), "1111-aaaa\n").unwrap();
        std::fs::write(at.join("mounts"), mounts).unwrap();
        std::fs::write(at.join("registers"), "088e: 12\n088f: 00\n0890: 01\n").unwrap();
        // a systemd-run that only keeps what it was asked to run
        Bench::program(
            &at.join("bin/systemd-run"),
            &format!("echo \"$@\" > {}/started\n", at.display()),
        );
        std::fs::write(at.join("compatible"), "xiaomi,surya\0qcom,sm7150\0").unwrap();
        let path = |file: &str| at.join(file).display().to_string();
        let places = Places {
            sysrq: path("sysrq"),
            boot_id: path("boot_id"),
            mounts: path("mounts"),
            regmaps: path("registers"),
            supplies: path("supplies"),
            device_tree: path("compatible"),
        };

        Bench { at, places }
    }

    fn program(file: &std::path::Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(file, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn path(&self, file: &str) -> String {
        self.at.join(file).display().to_string()
    }

    fn send(&self, tool: &[u8], sha256: &str) -> String {
        send_script(
            &self.places,
            "xiaomi,surya",
            tool,
            sha256,
            &self.path("restart2"),
        )
    }

    fn sh(&self, script: &str) -> Said {
        let mut sh = Command::new("sh");
        let path = std::env::var("PATH").unwrap();
        sh.arg("-s")
            .env("PATH", format!("{}:{path}", self.path("bin")));
        run(sh, script).unwrap()
    }

    fn holds(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.at.join(file)).ok()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

const RO: &str = "rootfs / rootfs rw 0 0\n/dev/loop0p2 / ext4 ro,relatime 0 0\n";
const RW: &str = "/dev/loop0p2 / ext4 rw,relatime 0 0\n";
/// A tool that says restart2's dry run and keeps what else it was asked.
fn tool() -> Vec<u8> {
    format!("#!/bin/sh\ncase \"$3\" in --dry-run) echo '{DRY_RUN_SAID}' ;; *) echo \"ran $*\" ;; esac\n")
        .into_bytes()
}

#[test]
fn a_read_only_root_is_confirmed_the_register_read_and_the_restart_started_apart() {
    let bench = Bench::new("goes", RO);
    let to = bench.path("restart2");
    let said = bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
    assert!(said.ok, "{}", said.err);
    let read = read(&said.out);
    assert_eq!(read.stop, None, "{}", said.out);
    assert!(
        read.read_only && read.remount_asked && read.sent,
        "{}",
        said.out
    );
    assert_eq!(read.boot_id.as_deref(), Some("1111-aaaa"));
    assert_eq!(read.register.as_deref(), Some("088f: 00"));

    // the last word of sysrq is the remount
    assert_eq!(bench.holds("sysrq").unwrap(), "u\n");
    assert_eq!(std::fs::read(&to).unwrap(), tool());
    assert_eq!(
        bench.holds("started").unwrap(),
        format!("--collect --unit=surya-to-fastboot sh {to}.sh\n")
    );
    // what that unit runs: the restart, its words kept, and the plain restart where it came back
    let later = bench.holds("restart2.sh").unwrap();
    assert_eq!(
        later,
        format!(
            "sleep 3\n{to} --command bootloader > {to}.said 2>&1\necho \"exit $?\" >> {to}.said\nsleep 150\n\
             sync; echo b > {}\n",
            bench.places.sysrq
        )
    );
}

#[test]
fn another_tool_than_the_declared_one_stops_before_anything_is_asked_of_the_kernel() {
    let bench = Bench::new("sum", RO);
    let said = bench.sh(&bench.send(&tool(), &sha256_hex(b"other")));
    let read = read(&said.out);

    assert!(
        read.stop.unwrap().contains("not the declared"),
        "{}",
        said.out
    );
    assert!(!read.read_only);
    assert_eq!(bench.holds("sysrq"), None);
    assert_eq!(bench.holds("started"), None);
}

#[test]
fn a_dry_run_that_says_something_else_stops_with_the_root_untouched() {
    let bench = Bench::new("dry", RO);
    let other = b"#!/bin/sh\necho 'restart2: the command is not allowed'; exit 1\n";
    let said = bench.sh(&bench.send(other, &sha256_hex(other)));
    let read = read(&said.out);

    assert!(
        read.stop.unwrap().contains("dry run ended with 1"),
        "{}",
        said.out
    );
    assert_eq!(bench.holds("sysrq"), None);
}

#[test]
fn a_root_that_stays_writable_stops_with_no_restart() {
    let bench = Bench::new("rw", RW);
    let said = bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
    let read = read(&said.out);
    assert!(read.stop.unwrap().contains("not confirmed"), "{}", said.out);
    assert!(!read.read_only);
    // asked for all the same: what follows is a plain restart
    assert!(read.remount_asked);
    assert!(!read.sent);
    assert_eq!(bench.holds("started"), None);
}

#[test]
fn a_system_that_is_not_surya_by_its_own_device_tree_is_given_nothing() {
    let bench = Bench::new("other", RO);
    std::fs::write(bench.at.join("compatible"), "google,walleye\0").unwrap();
    let said = bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
    assert!(
        read(&said.out).stop.unwrap().contains("not surya"),
        "{}",
        said.out
    );
    assert_eq!(bench.holds("restart2"), None);
    assert_eq!(bench.holds("sysrq"), None);
}

#[test]
fn what_is_read_after_a_trip_that_failed() {
    let bench = Bench::new("after", RO);
    let to = bench.path("restart2");
    std::fs::write(
        format!("{to}.said"),
        "restart2: reboot(RESTART2, \"bootloader\") returned: x\nexit 1\n",
    )
    .unwrap();
    let said = bench.sh(&after_script(&bench.places, &to));
    let read = read(&said.out);
    assert_eq!(read.boot_id.as_deref(), Some("1111-aaaa"));
    assert!(read.read_only);
    assert!(read.ran);
    assert_eq!(read.register.as_deref(), Some("088f: 00"));
    assert!(read.said.unwrap().ends_with("exit 1"));
    // nothing to read is said as not read
    std::fs::remove_file(bench.at.join("registers")).unwrap();
    let again = super::read(
        &bench
            .sh(&after_script(&bench.places, &bench.path("none")))
            .out,
    );
    assert_eq!(again.register, None);
    assert_eq!(again.said, None);
}

#[test]
fn the_old_systems_battery_is_read_and_held_to_the_floor() {
    let bench = Bench::new("battery", RO);
    // no capture of surya's own exists: the kernel's power_supply files, voltage_now in microvolts
    for (file, holds) in [
        ("type", "Battery"),
        ("voltage_now", "3812000"),
        ("capacity", "41"),
    ] {
        std::fs::write(
            bench.at.join("supplies/fg").join(file),
            format!("{holds}\n"),
        )
        .unwrap();
    }
    std::fs::create_dir_all(bench.at.join("supplies/usb")).unwrap();
    std::fs::write(bench.at.join("supplies/usb/type"), "USB\n").unwrap();
    let said = bench.sh(&battery_script(&bench.places)).out;
    assert_eq!(said, "@battery=fg 3812000 capacity 41\n");
    let read = old_battery_allows(&said, 3700).unwrap();
    assert!(read.contains("lowest 3812 mV"), "{read}");
    assert!(old_battery_allows(&said, 3813)
        .unwrap_err()
        .contains("too low"));
    for silent in ["", "@battery=fg  capacity \n"] {
        assert!(old_battery_allows(silent, 3700)
            .unwrap()
            .contains("not measured"));
    }
    // of two, the lower is judged
    let two = "@battery=a 4100000 capacity 90\n@battery=b 3600000 capacity 5\n";
    assert!(old_battery_allows(two, 3700).is_err());
}
