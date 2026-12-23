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
        std::fs::write(at.join("uptime"), "34.52 210.11\n").unwrap();
        let places = Places {
            sysrq: path("sysrq"),
            boot_id: path("boot_id"),
            mounts: path("mounts"),
            regmaps: path("registers"),
            supplies: path("supplies"),
            device_tree: path("compatible"),
            uptime: path("uptime"),
            watchdogs: path("watchdogs"),
            dev: path("dev"),
            fuse_watchdog: "17c10000.watchdog".into(),
        };
        // a BusyBox watchdog that stays until it is killed, a sleep that does not wait and both keeping their order
        let log = path("order");
        Bench::program(
            &at.join("bin/watchdog"),
            &format!(
                "[ \"$1\" = --help ] && {{ echo 'BusyBox v1.37.0 multi-call binary.' >&2; exit 0; }}\n\
                 echo \"watchdog $*\" >> {log}\nexec /bin/sleep 5\n"
            ),
        );
        // the fuse's second `sleep 3` waits, bounded, for the watchdog's line: it is not killed before it wrote it
        Bench::program(
            &at.join("bin/sleep"),
            &format!(
                "if [ \"$1\" = 3 ] && [ -s {log} ]; then n=0; until grep -q ^watchdog {log} || [ $n = 40 ]; do n=$((n + 1)); /bin/sleep 0.05; done; fi\n\
                 echo \"sleep $1\" >> {log}\n"
            ),
        );
        let bench = Bench { at, places };
        bench.watchdogs(&["17c10000.watchdog"]);
        bench
    }

    /// The watchdog class made up: `watchdogN` whose `device` link ends in the Nth name, and its node.
    fn watchdogs(&self, devices: &[&str]) {
        let _ = std::fs::remove_dir_all(self.at.join("watchdogs"));
        std::fs::create_dir_all(self.at.join("watchdogs")).unwrap();
        std::fs::create_dir_all(self.at.join("dev")).unwrap();
        for (n, device) in devices.iter().enumerate() {
            let soc = self.at.join("soc").join(device);
            std::fs::create_dir_all(&soc).unwrap();
            let class = self.at.join(format!("watchdogs/watchdog{n}"));
            std::fs::create_dir_all(&class).unwrap();
            std::os::unix::fs::symlink(&soc, class.join("device")).unwrap();
            std::fs::write(self.at.join(format!("dev/watchdog{n}")), "").unwrap();
        }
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
    assert!(said.out.contains("@watchdog="), "{}", said.out);
}

/// What the unit runs, run here: the fuse lit and let go, then restart2, then the plain restart where neither ended it.
#[test]
fn the_fuse_is_lit_after_the_read_only_root_and_before_restart2() {
    let bench = Bench::new("fuse", RO);
    let to = bench.path("restart2");
    // the stand-in tool, keeping its place in the order too
    let tool = String::from_utf8(tool()).unwrap().replace(
        "echo \"ran $*\"",
        &format!(
            "echo \"ran $*\"; echo \"restart2 $*\" >> {}",
            bench.path("order")
        ),
    );
    bench.sh(&bench.send(tool.as_bytes(), &sha256_hex(tool.as_bytes())));
    assert_eq!(bench.holds("sysrq").unwrap(), "u\n");
    assert_eq!(
        bench.holds("order"),
        None,
        "nothing is lit by the script itself"
    );
    let said = bench.sh(&format!("sh {to}.sh\n"));
    assert!(said.ok, "{}", said.err);
    // a sleep is written when it ended
    assert_eq!(
        bench.holds("order").unwrap(),
        format!(
            "sleep 3\nwatchdog -F -T 30 -t 2 {}\nsleep 3\nrestart2 --command bootloader\nsleep 150\n",
            bench.path("dev/watchdog0")
        )
    );
    assert_eq!(
        bench.holds("restart2.said").unwrap(),
        "ran --command bootloader\nexit 0\n"
    );
    assert_eq!(bench.holds("sysrq").unwrap(), "b\n");
}

#[test]
fn a_watchdog_program_that_ends_by_itself_lights_nothing_and_restart2_is_not_run() {
    let bench = Bench::new("unlit", RO);
    let to = bench.path("restart2");
    bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
    Bench::program(
        &bench.at.join("bin/watchdog"),
        "echo 'watchdog: Device or resource busy'; exit 1\n",
    );
    bench.sh(&format!("sh {to}.sh\n"));
    let left = bench.holds("restart2.said").unwrap();
    assert!(left.starts_with(UNLIT), "{left}");
    assert!(left.contains("resource busy"), "{left}");
    assert!(!left.contains("ran --command"), "{left}");
}

#[test]
fn only_the_declared_watchdog_is_taken_and_none_stops_before_the_root_is_touched() {
    let other = "c440000.spmi:pmic@0:watchdog@800";
    let right = "17c10000.watchdog";
    for (name, devices, taken) in [
        ("right", vec![right], Some("watchdog0")),
        ("both", vec![other, right], Some("watchdog1")),
        ("other", vec![other], None),
        ("none", vec![], None),
    ] {
        let bench = Bench::new(name, RO);
        bench.watchdogs(&devices);
        let said = bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
        let read = read(&said.out);
        match taken {
            Some(node) => {
                assert!(read.sent, "{}", said.out);
                let apart = bench.holds("restart2.sh").unwrap();
                assert!(apart.starts_with(&format!("wd={}\n", bench.path("dev") + "/" + node)));
            }
            None => {
                assert!(
                    read.stop.unwrap().contains("no watchdog of"),
                    "{}",
                    said.out
                );
                assert!(!read.remount_asked);
                assert_eq!(bench.holds("sysrq"), None);
                assert_eq!(bench.holds("started"), None);
            }
        }
        // nothing is opened by the choosing
        assert_eq!(bench.holds("order"), None);
    }
}

#[test]
fn a_watchdog_that_is_not_busybox_stops_before_the_root_is_touched() {
    let bench = Bench::new("notbusybox", RO);
    Bench::program(&bench.at.join("bin/watchdog"), "echo 'watchdog 5.16'\n");
    let said = bench.sh(&bench.send(&tool(), &sha256_hex(&tool())));
    assert!(
        read(&said.out).stop.unwrap().contains("BusyBox"),
        "{}",
        said.out
    );
    assert_eq!(bench.holds("sysrq"), None);
}

#[test]
fn the_seconds_to_the_next_kernel_are_read_as_one_of_two() {
    // sent at 100, read at 200: an uptime of 80 s began 20 s after the send
    let soon = restart_reading(100, 200, 80);
    assert!(soon.contains("began 20 s after"), "{soon}");
    assert!(soon.contains("not heeding the word"), "{soon}");
    // the earliest bite: 3 s before the fuse is lit, then its 30
    for (uptime, fits) in [
        (68, "before the fuse could bite"),
        (67, "the fuse having ended it"),
    ] {
        let said = restart_reading(100, 200, uptime);
        assert!(said.contains(fits), "{said}");
    }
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
    assert_eq!(read.uptime, Some(34));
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
