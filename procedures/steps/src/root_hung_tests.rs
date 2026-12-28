use super::*;
use std::path::{Path, PathBuf};
use std::process::Command;

fn module() -> Module {
    Module {
        bytes: b"not a module".to_vec(),
        sha256: "0".repeat(64),
        backstop_s: 90,
        alarm_s: 240,
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("surya-hung-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder of its own");
    dir
}

/// A stand-in program on the PATH of the script under test.
fn stand_in(dir: &Path, name: &str, text: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let at = dir.join(name);
    std::fs::write(&at, format!("#!/bin/sh\n{text}\n")).expect("written");
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).expect("runs");
}

fn sh(dir: &Path, script: &str, args: &[&str]) -> std::process::Output {
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("hook")
        .args(args)
        .env("PATH", path)
        .output()
        .expect("sh runs")
}

/// The hook as systemd-shutdown runs it, its kernel log, registers and sender stand-ins.
fn hooked(verb: Course, asked: &str) -> String {
    let dir = scratch(&format!("hook-{}-{asked}", verb.token()));
    let kmsg = dir.join("kmsg");
    let registers = dir.join("registers");
    // drivers/base/regmap/regmap-debugfs.c writes a register and its value as `%x: %x`
    std::fs::write(&registers, "0859: 00\n085a: 04\n085b: 80\n085c: 00\n").expect("written");
    std::fs::write(&kmsg, "").expect("written");
    stand_in(&dir, "nc", ":");
    stand_in(&dir, "sleep", ":");
    stand_in(&dir, "mount", ":");
    stand_in(&dir, "setsid", "exec \"$@\"");
    let script = hook(verb, 9002)
        // a log that is a file is added to; the temporary folder's path needs no quoting
        .replace("> /dev/kmsg", &format!(">> {}", kmsg.display()))
        .replace("< /dev/kmsg", &format!("< {}", kmsg.display()))
        .replace(BUSYBOX, "")
        .replace(
            "/sys/kernel/debug/regmap/0-00/registers",
            &registers.display().to_string(),
        )
        // the look at the PMIC runs beside the hook: here it is waited for
        .replace("' < /dev/null > /dev/null 2>&1 &", "'");
    let ran = sh(&dir, &script, &[asked]);
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = std::fs::read_to_string(&kmsg).expect("read");
    std::fs::remove_dir_all(&dir).expect("cleared");
    said
}

#[test]
fn the_hook_speaks_for_its_own_verb_and_reads_what_the_pmic_was_told() {
    let said = hooked(Course::Poweroff, "poweroff");
    assert!(
        said.contains("surya-hung: the hook begins: poweroff"),
        "{said}"
    );
    assert!(
        said.contains("surya-hung: pmic: 085a: 04 085b: 80"),
        "{said}"
    );
}

#[test]
fn the_hook_of_one_verb_does_nothing_at_another() {
    assert_eq!(hooked(Course::Poweroff, "reboot"), "");
    assert_eq!(hooked(Course::Reboot, "kexec"), "");
}

#[test]
fn the_module_is_loaded_only_after_its_sum_held_and_the_hook_is_up() {
    let script = arm_script(Course::Reboot, 9002, &module());
    let at = |what: &str| {
        script
            .find(what)
            .unwrap_or_else(|| panic!("no {what}: {script}"))
    };
    assert!(script.starts_with("set -e\n"));
    assert!(at("@hook=ready") < at("sha256sum -c"));
    assert!(at("sha256sum -c") < at("insmod "));
    assert!(at("insmod ") < at("@module=armed"));
    assert!(script.contains("armed=1 backstop_s=90 poweroff_restarts=1\n"));
    assert!(Command::new("sh")
        .args(["-n", "-c", &script])
        .status()
        .expect("sh runs")
        .success());
}

/// The send script against a root whose log and clock are stand-ins: what it asked of systemd, and its words.
fn sent(dmesg: &str, rtc_takes: bool) -> (bool, String, String) {
    let dir = scratch(&format!("send-{}-{rtc_takes}", dmesg.len()));
    let alarm = dir.join("wakealarm");
    let asked = dir.join("asked");
    stand_in(&dir, "dmesg", &format!("echo '{dmesg}'"));
    stand_in(
        &dir,
        "systemctl",
        &format!("echo \"$1\" > {}", asked.display()),
    );
    let at = if rtc_takes {
        alarm.display().to_string()
    } else {
        // a write that goes nowhere, as an RTC that sets no alarm reads back empty
        "/dev/null".into()
    };
    let script = send_script(Course::PoweroffBound, &module()).replace(ALARM, &at);
    let ran = sh(&dir, &script, &[]);
    let told = std::fs::read_to_string(&asked).unwrap_or_default();
    std::fs::remove_dir_all(&dir).expect("cleared");
    (
        ran.status.success(),
        told,
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

/// The key driver's folder as sysfs has it (the two names as surya's kernel log gives them) and the PMIC's registers.
struct Keys {
    dir: PathBuf,
}

const PWRKEY: &str = "c440000.spmi:pmic@0:pon@800:pwrkey";
const RESIN: &str = "c440000.spmi:pmic@0:pon@800:resin";
const LOADED: &str = "lpoco_hang_shutdown: loaded, armed=1 backstop_s=90 poweroff_restarts=1";

impl Keys {
    fn new(name: &str, devices: &[&str], pshold: &str) -> Self {
        let dir = scratch(&format!("keys-{name}"));
        std::fs::create_dir_all(dir.join("driver")).expect("made");
        std::fs::write(dir.join("driver/uevent"), "").expect("written");
        for device in devices {
            std::os::unix::fs::symlink(&dir, dir.join("driver").join(device)).expect("linked");
        }
        let keys = Keys { dir };
        keys.registers(pshold);
        stand_in(&keys.dir, "mount", ":");
        // a write to the driver's `unbind` takes the device's link away, as the kernel's driver core does
        keys.unbinding("");
        keys
    }

    fn registers(&self, pshold: &str) {
        self.say(&format!("085a: {pshold}\n085b: 80\n"));
    }

    fn say(&self, pshold: &str) {
        std::fs::write(
            self.dir.join("registers"),
            format!("0859: 00\n{pshold}085c: 00\n"),
        )
        .expect("written");
    }

    fn unbinding(&self, besides: &str) {
        let driver = self.dir.join("driver");
        stand_in(
            &self.dir,
            "unbinds",
            &format!("read name; rm \"{}/$name\"; {besides}", driver.display()),
        );
    }

    fn here(&self, script: &str) -> String {
        let driver = self.dir.join("driver").display().to_string();
        script
            .replace(KEY_DRIVER, &driver)
            .replace(&format!("> {driver}/unbind"), "| unbinds")
            .replace(REGISTERS, &self.dir.join("registers").display().to_string())
            .replace(PSHOLD_AT, &self.dir.join("pshold").display().to_string())
            .replace(ALARM, &self.dir.join("wakealarm").display().to_string())
    }

    fn unbind(&self) -> (bool, String, String) {
        let ran = sh(
            &self.dir,
            &self.here(&format!("set -e\n{}", unbind_script())),
            &[],
        );
        (
            ran.status.success(),
            String::from_utf8_lossy(&ran.stdout).into_owned(),
            String::from_utf8_lossy(&ran.stderr).into_owned(),
        )
    }

    fn send(&self) -> (bool, bool, String) {
        let asked = self.dir.join("asked");
        stand_in(&self.dir, "dmesg", &format!("echo '{LOADED}'"));
        stand_in(
            &self.dir,
            "systemctl",
            &format!("echo \"$1\" > {}", asked.display()),
        );
        let ran = sh(
            &self.dir,
            &self.here(&send_script(Course::Poweroff, &module())),
            &[],
        );
        (
            ran.status.success(),
            asked.exists(),
            String::from_utf8_lossy(&ran.stderr).into_owned(),
        )
    }

    fn bound(&self) -> usize {
        [PWRKEY, RESIN]
            .iter()
            .filter(|d| self.dir.join("driver").join(d).is_symlink())
            .count()
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn both_keys_are_unbound_with_ps_hold_as_it_was_and_only_then_the_verb_goes() {
    let keys = Keys::new("well", &[PWRKEY, RESIN], "07");
    let (went, said, why) = keys.unbind();
    assert!(went, "{why}");
    assert_eq!(said, "@pshold=085a: 07 085b: 80 \n@keys=unbound\n");
    assert_eq!(keys.bound(), 0);
    assert_eq!(keys.send(), (true, true, String::new()));
}

#[test]
fn what_does_not_read_as_an_enabled_reset_refuses_before_anything_is_unbound() {
    // shutdown, DVDD shutdown, reserved, a read the PMIC did not answer (regmap says X), the reset switched off
    for (name, pshold, control) in [
        ("off", "04", "80"),
        ("dvdd-off", "05", "80"),
        ("reserved", "00", "80"),
        ("failed", "XX", "XX"),
        ("disabled", "07", "00"),
    ] {
        let keys = Keys::new(name, &[PWRKEY, RESIN], pshold);
        keys.say(&format!("085a: {pshold}\n085b: {control}\n"));
        let (went, _, why) = keys.unbind();
        assert!(
            !went && why.contains("does not read as an enabled reset"),
            "{name}: {why}"
        );
        assert_eq!(keys.bound(), 2, "{name}");
    }
}

#[test]
fn a_driver_without_its_two_devices_or_a_register_that_moved_refuses() {
    let keys = Keys::new("one", &[PWRKEY], "07");
    let (went, _, why) = keys.unbind();
    assert!(!went && why.contains("two devices"), "{why}");

    let keys = Keys::new("moved", &[PWRKEY, RESIN], "07");
    let registers = keys.dir.join("registers");
    keys.unbinding(&format!(
        "sed -i s/^085a:.*/085a:\\ 04/ {}",
        registers.display()
    ));
    let (went, said, why) = keys.unbind();
    assert!(!went && why.contains("changed PS_HOLD"), "{why}");
    assert!(!said.contains("@keys=unbound"), "{said}");

    let keys = Keys::new("unread", &[PWRKEY, RESIN], "07");
    std::fs::remove_file(keys.dir.join("registers")).expect("removed");
    let (went, _, why) = keys.unbind();
    assert!(!went && why.contains("does not read as"), "{why}");
    assert_eq!(keys.bound(), 2);
}

#[test]
fn no_poweroff_goes_with_a_key_bound_or_ps_hold_read_otherwise_at_the_verb() {
    let keys = Keys::new("never", &[PWRKEY, RESIN], "07");
    let (went, asked, why) = keys.send();
    assert!(!went && !asked && why.contains("is bound"), "{why}");

    let keys = Keys::new("later", &[PWRKEY, RESIN], "07");
    assert!(keys.unbind().0);
    keys.registers("04");
    let (went, asked, why) = keys.send();
    assert!(
        !went && !asked && why.contains("PS_HOLD is not as"),
        "{why}"
    );
}

#[test]
fn a_poweroff_goes_only_with_the_module_armed_and_an_alarm_set() {
    let loaded =
        "[    1.212694] lpoco_hang_shutdown: loaded, armed=1 backstop_s=90 poweroff_restarts=1";
    assert_eq!(
        sent(loaded, true),
        (true, "poweroff\n".into(), String::new())
    );
    let (went, told, why) = sent(loaded, false);
    assert!(!went && told.is_empty() && why.contains(REFUSED), "{why}");
    let unguarded = "lpoco_hang_shutdown: loaded, armed=1 backstop_s=0 poweroff_restarts=0";
    let (went, told, why) = sent(unguarded, true);
    assert!(
        !went && told.is_empty() && why.contains("not armed"),
        "{why}"
    );
}

// the module's and the watchdog's own lines, captured: surya's proven/3 Image in QEMU 11.1.2 (research
// surya-hung-shutdown-instrument) and the hook stream of run 2026-12-28-014
const HELD: &str = "[    7.332182] lpoco_hang_shutdown: shutdown entered, never returning\n\
    [    7.341733] watchdog: watchdog0: watchdog did not stop!\n\
    [   35.953946] lpoco_hang_shutdown: still in shutdown after 28 s\n";
const BARKED: &str = "1,1248,161109102,-;watchdog0: pretimeout event\n";

fn seen(held: Option<u64>) -> Seen {
    Seen {
        begun: Some(100),
        gone: held.map(|h| 100 + h),
    }
}

fn end_of(log: &str, seen: Seen) -> End {
    judged(seen, &said(log), 90).0
}

#[test]
fn a_hang_that_ends_at_the_watchdogs_time_is_the_watchdogs() {
    assert_eq!(said(HELD).hung_s, 28);
    assert!(said(&format!("{HELD}{BARKED}")).pretimeout);
    assert!(!said(&format!("{BARKED}{HELD}")).pretimeout);
    assert_eq!(end_of(HELD, seen(Some(30))), End::Watchdog);
}

#[test]
fn the_backstop_is_not_taken_for_the_watchdog() {
    let fired = format!(
        "{HELD}[   99.389808] lpoco_hang_shutdown: backstop: nothing ended the shutdown within 90 s, restarting\n"
    );
    assert_eq!(end_of(&fired, seen(Some(92))), End::Backstop);
    let counted = format!("{HELD}lpoco_hang_shutdown: still in shutdown after 89 s\n");
    assert_eq!(end_of(&counted, seen(Some(92))), End::Backstop);
}

#[test]
fn what_the_readings_do_not_tell_is_said_so() {
    // gone soon after the hook: nothing shows the hang lasted to the watchdog's time
    let short = "lpoco_hang_shutdown: shutdown entered, never returning\n\
        lpoco_hang_shutdown: still in shutdown after 3 s\n";
    assert_eq!(end_of(short, seen(Some(5))), End::NotToldApart);
    assert_eq!(end_of("", seen(Some(30))), End::NotToldApart);
    assert_eq!(end_of(HELD, Seen::default()), End::NotToldApart);
    assert_eq!(end_of(HELD, seen(None)), End::Nothing);
    let reached =
        "[    1.252517] lpoco_hang_shutdown: backstop: power-off reached, restarting instead\n";
    assert_eq!(end_of(reached, seen(Some(2))), End::NotHeld);
}

#[test]
fn off_is_told_from_restarted_only_where_a_reading_tells() {
    let charger = "androidboot.mode=charger\npon: 0808: 03";
    let plain = "androidboot.mode: none\npon: 0808: 03";
    assert!(came_back(Course::Poweroff, 40, 240, charger).contains("SWITCHED OFF"));
    assert!(came_back(Course::Poweroff, 250, 240, plain).contains("SWITCHED OFF"));
    assert!(came_back(Course::Poweroff, 40, 240, plain).contains("NOT TOLD APART"));
    assert!(came_back(Course::Poweroff, 215, 240, plain).contains("NOT TOLD APART"));
    assert!(came_back(Course::Reboot, 40, 240, plain).starts_with("it restarted"));
}

#[test]
fn the_poweroff_waits_for_the_known_case_with_the_same_module() {
    let dir = scratch("runs");
    let sha = "a".repeat(64);
    let keep = |name: &str, hung: &str, outcome: &str| {
        let run = dir.join(name);
        std::fs::create_dir_all(&run).expect("made");
        std::fs::write(run.join("hung.txt"), hung).expect("written");
        std::fs::write(run.join("outcome.txt"), outcome).expect("written");
    };
    let watchdog =
        |verb: &str, sha: &str| format!("module sha256: {sha}\nverb: {verb}\nend: watchdog\n");
    keep(
        "2026-12-29-001",
        &watchdog("poweroff", &sha),
        "OUTCOME (a): x",
    );
    keep(
        "2026-12-29-002",
        &watchdog("reboot", &"b".repeat(64)),
        "OUTCOME (a): x",
    );
    keep(
        "2026-12-29-003",
        &watchdog("reboot", &sha),
        "OUTCOME (b): x",
    );
    std::fs::create_dir_all(dir.join("2026-12-29-004")).expect("a run with neither file");
    let runs = kept_runs_in(&dir).expect("read");
    assert!(reboot_seen(&runs, &sha).is_err());
    keep(
        "2026-12-29-005",
        &watchdog("reboot", &sha),
        "OUTCOME (a): x",
    );
    let runs = kept_runs_in(&dir).expect("read");
    assert_eq!(reboot_seen(&runs, &sha).expect("seen").0, "2026-12-29-005");
    std::fs::remove_dir_all(&dir).expect("cleared");
}
