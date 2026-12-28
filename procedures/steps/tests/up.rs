//! The part up without a phone, read from `parts/up.toml`: the unit's own two command lines run at the timer's own
//! beat with a stand-in systemctl and a stand-in /proc/uptime, and what they write judged by the released petter's own
//! rule. That systemd itself runs the units so is shown in a virtual machine (research surya-up-part), not here.

use std::path::{Path, PathBuf};
use std::process::Command;

use lpoco_lease_petter::{beat, Beat, Guard, Held, Limits, Why, Written};

const PART: &str = include_str!("../../../parts/up.toml");
const DEVICE: &str = include_str!("../../../device.toml");
const WELL: &str = "etc/surya-up/well.env";
const SERVICE: &str = "etc/systemd/system/surya-up.service";
const TIMER: &str = "etc/systemd/system/surya-up.timer";
const LIBRARY: &str = "lpoco-health-0.66.11-lib.sh.cap";

/// The default boot's petter line, as research surya-default-boot-design has it: --window 300 --hard-limit none
/// --lease-ahead 660.
const WINDOW: u64 = 300;
const AHEAD: u64 = 660;
/// Seconds between two beats of the petter (lease-petter/README.md, --beat).
const BEAT: u64 = 2;

fn part() -> toml::Value {
    toml::from_str(PART).expect("a part")
}

fn placed() -> Vec<(String, String)> {
    part()["file"]
        .as_array()
        .expect("files")
        .iter()
        .map(|f| {
            let word = |key: &str| f[key].as_str().expect(key).to_string();
            (word("path"), word("content"))
        })
        .collect()
}

/// The value of the one line `KEY=` of a file the part places.
fn said(path: &str, key: &str) -> String {
    let (_, text) = placed()
        .into_iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("the part places no {path}"));
    let mut lines = text.lines().filter_map(|l| {
        l.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix('='))
            .map(String::from)
    });
    let value = lines
        .next()
        .unwrap_or_else(|| panic!("{path} says no {key}"));
    assert!(lines.next().is_none(), "{path} says {key} twice");
    value
}

fn seconds(word: &str) -> u64 {
    word.trim_end_matches('s').parse().expect(word)
}

/// A folder of one test's own, empty.
fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("surya-up-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at
}

/// The phone as the unit's commands see it: an uptime, the state systemd gives the well unit, and the lease's file.
struct Phone {
    at: PathBuf,
}

impl Phone {
    fn new(name: &str) -> Phone {
        let at = folder(name);
        // systemctl(1): `is-active` ends 0 only for an active unit, 3 for any other state
        std::fs::write(
            at.join("systemctl"),
            format!(
                "[ \"$1 $2 $3\" = \"is-active --quiet {}\" ] || exit 4\n[ \"$(cat '{}')\" = active ] || exit 3\n",
                said(WELL, "WELL_UNIT"),
                at.join("state").display()
            ),
        )
        .unwrap();
        Phone { at }
    }

    /// A command line of the unit, with systemd's two substitutions it uses (systemd.service(5), "Command lines":
    /// `${NAME}` from the environment file, `$$` for one `$`) and the phone's paths under this folder.
    fn run(&self, line: &str) -> bool {
        let line = line
            .replace("${WELL_UNIT}", &said(WELL, "WELL_UNIT"))
            .replace("$$", "$")
            .replace(
                "/usr/bin/systemctl",
                &format!("sh '{}'", self.at.join("systemctl").display()),
            )
            .replace(
                "/proc/uptime",
                &self.at.join("uptime").display().to_string(),
            )
            .replace("/run/surya", &self.at.join("run").display().to_string());
        Command::new("sh")
            .args(["-c", &format!("exec {line}")])
            .status()
            .unwrap()
            .success()
    }

    /// One start of the service by the timer: the condition, and where it holds the command.
    fn tick(&self, uptime: u64, state: &str) {
        std::fs::write(self.at.join("uptime"), format!("{uptime}.42 7.00\n")).unwrap();
        std::fs::write(self.at.join("state"), state).unwrap();
        if self.run(&said(SERVICE, "ExecCondition")) {
            assert!(self.run(&said(SERVICE, "ExecStart")), "ExecStart failed");
        }
    }

    fn lease(&self) -> Option<String> {
        std::fs::read_to_string(self.at.join("run/lease")).ok()
    }

    /// The boot under the default petter line until `end`: the timer starting the service every
    /// `OnUnitActiveSec` from `first`, with the well unit's state at each uptime. The uptime and the reason of the
    /// petter's first fall back, if it has one.
    fn boot(
        &self,
        first: u64,
        end: u64,
        state: impl Fn(u64) -> &'static str,
    ) -> Option<(u64, Why)> {
        let every = seconds(&said(TIMER, "OnUnitActiveSec"));
        let limits = Limits::new(WINDOW, None, AHEAD).unwrap();
        let (mut written, mut held) = (Written::default(), Held::default());
        for now in 0..end {
            if now >= first && (now - first).is_multiple_of(every) {
                self.tick(now, state(now));
            }
            if !now.is_multiple_of(BEAT) {
                continue;
            }
            let read = written
                .read(self.lease().as_deref(), now, limits)
                .expect("a lease the petter takes");
            held = held.extended(read);
            if let Beat::FallBack(why) = beat(Some(now), held, Guard::Held, limits) {
                return Some((now, why));
            }
        }
        None
    }
}

/// What systemd says of ssh, killed once at `killed` and started again: `activating` meanwhile. 45 s is far longer
/// than a restart takes, so that two starts of the timer surely find it so.
fn killed_once_at(killed: u64) -> impl Fn(u64) -> &'static str {
    move |now| {
        if (killed..killed + 45).contains(&now) {
            "activating"
        } else {
            "active"
        }
    }
}

#[test]
fn a_well_phone_is_held_and_missed_writes_of_a_restart_cost_nothing() {
    let phone = Phone::new("killed-once");
    assert_eq!(phone.boot(40, 4000, killed_once_at(1000)), None);
}

#[test]
fn a_well_unit_masked_and_stopped_lets_the_lease_lapse_within_its_reach() {
    let phone = Phone::new("masked");
    let stopped = 1000;
    let ended = phone.boot(
        40,
        4000,
        |now| {
            if now < stopped {
                "active"
            } else {
                "inactive"
            }
        },
    );
    let Some((at, Why::LeaseLapsed { deadline })) = ended else {
        panic!("not a lapsed lease: {ended:?}");
    };
    // the last write was at most one period before the stop, and reaches 600 s
    assert!(
        (stopped - 30 + 600..=stopped + 600).contains(&deadline),
        "{deadline}"
    );
    assert!(at >= deadline && at < deadline + BEAT, "{at} {deadline}");
}

/// Why `--stage lapse` and a lost candidate need nothing of the root: under the second image's petter line the part's
/// 600 s lease is further ahead than a lease may reach and is refused, so the run's own writes alone hold the boot and
/// a run that stops is followed by the lapse, however well the root is. A line that took the root's lease would need
/// the root made unwell first.
#[test]
fn the_second_image_s_petter_takes_no_lease_of_the_root_s_own() {
    let device: toml::Value = toml::from_str(DEVICE).unwrap();
    let number = |value: &toml::Value| u64::try_from(value.as_integer().unwrap()).unwrap();
    let lease = &device["install"]["lease"]["surya-root"];
    let (reach, period) = (number(&lease["reach"]), number(&lease["period"]));
    let start = &device["procedures"]["surya-start-from-memory"];
    let limits = Limits::new(
        number(&start["window"]),
        Some(number(&lease["hard_limit"])),
        number(&start["lease_ahead"]),
    )
    .unwrap();

    let phone = Phone::new("second-image");
    std::fs::create_dir_all(phone.at.join("run")).unwrap();
    let (mut written, mut held, mut refused) = (Written::default(), Held::default(), 0);
    let stopped = 1000;
    let ended = (0..4000u64).find_map(|now| {
        // between two of the run's writes, so that the petter reads the root's while the run renews too
        if now >= 45 && (now - 45).is_multiple_of(30) {
            phone.tick(now, "active");
        }
        if now < stopped && now.is_multiple_of(period) {
            std::fs::write(phone.at.join("run/lease"), format!("{}\n", now + reach)).unwrap();
        }
        if !now.is_multiple_of(BEAT) {
            return None;
        }
        let read = written
            .read(phone.lease().as_deref(), now, limits)
            .unwrap_or_else(|_| {
                refused += 1;
                None
            });
        held = held.extended(read);
        match beat(Some(now), held, Guard::Held, limits) {
            Beat::FallBack(why) => Some((now, why)),
            Beat::Pet => None,
        }
    });
    let Some((_, Why::LeaseLapsed { deadline })) = ended else {
        panic!("not a lapsed lease: {ended:?}");
    };
    assert_eq!(deadline, stopped - period + reach);
    assert!(refused > 0, "the root's writes were never read");
}

#[test]
fn a_boot_that_never_comes_up_ends_at_the_window() {
    let phone = Phone::new("never-up");
    assert_eq!(
        phone.boot(20, 4000, |_| "failed"),
        Some((WINDOW, Why::NoLease))
    );
    assert_eq!(phone.lease(), None, "nothing is written while not well");
}

#[test]
fn one_line_says_when_surya_is_well() {
    assert_eq!(said(WELL, "WELL_UNIT"), "ssh.service");
    for (path, text) in placed() {
        if path == WELL {
            continue;
        }
        assert!(
            !text
                .lines()
                .any(|l| !l.starts_with('#') && l.contains("ssh")),
            "{path} names ssh too"
        );
    }
}

/// systemd's own default lets a timer be a minute late (AccuracySec=, systemd.timer(5)), and its messages of each
/// start of a unit would be two lines of the kernel log every 30 s (part lab/words-to-the-kernel-log).
#[test]
fn the_timer_beats_on_time_and_says_nothing_while_all_is_well() {
    assert_eq!(said(TIMER, "OnUnitActiveSec"), "30s");
    assert_eq!(said(TIMER, "AccuracySec"), "1s");
    assert_eq!(said(SERVICE, "LogLevelMax"), "notice");
    assert_eq!(
        part()["services"].as_array().unwrap(),
        &[toml::Value::from("surya-up.timer")]
    );
}

#[test]
fn the_lease_written_is_the_one_the_petter_is_told_to_read() {
    let device: toml::Value = toml::from_str(DEVICE).unwrap();
    let lease = device["procedures"]["surya-start-from-memory"]["lease"]
        .as_str()
        .unwrap();
    let command = said(SERVICE, "ExecStart");
    assert!(command.contains(&format!("> {lease}'")), "{command}");
}

/// The line the part's own health check says, with the timer in `timer` and the lease `lease`.
fn health(name: &str, timer: &str, lease: Option<&str>) -> String {
    let root = folder(name);
    std::fs::create_dir_all(root.join("proc")).unwrap();
    std::fs::create_dir_all(root.join("run/surya")).unwrap();
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::write(root.join("proc/uptime"), "500.10 900.00\n").unwrap();
    if let Some(lease) = lease {
        std::fs::write(root.join("run/surya/lease"), lease).unwrap();
    }
    // `#!` and run by the check's own sh through PATH
    let stand_in = root.join("bin/systemctl");
    std::fs::write(&stand_in, format!("#!/bin/sh\necho {timer}\n")).unwrap();
    std::fs::set_permissions(
        &stand_in,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let path = format!(
        "{}:{}",
        root.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let tests = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("sh")
        .arg(tests.join("../../tests/health/base/surya-up.sh"))
        .env("PATH", path)
        .env(
            "LPOCO_HEALTH_LIB",
            tests.join("tests/fixtures").join(LIBRARY),
        )
        .env("LPOCO_HEALTH_ROOT", &root)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_health_line_passes_only_with_the_timer_on_and_a_lease_ahead() {
    assert_eq!(
        part()["health"].as_array().unwrap(),
        &[toml::Value::from("surya-says-up")]
    );
    let good = health("health-good", "active", Some("1090\n"));
    assert!(good.starts_with("pass surya-says-up "), "{good}");
    for (name, timer, lease) in [
        ("health-no-timer", "inactive", Some("1090\n")),
        ("health-lapsed", "active", Some("499\n")),
        ("health-no-lease", "active", None),
    ] {
        let line = health(name, timer, lease);
        assert!(line.starts_with("fail surya-says-up "), "{name}: {line}");
    }
}

/// The run of D's proofs writes no lease for this root: what it takes the part to reach and to beat is the part's own.
#[test]
fn the_reach_and_the_beat_the_run_reckons_with_are_the_parts_own() {
    let device: toml::Value = toml::from_str(DEVICE).unwrap();
    let reach = device["procedures"]["surya-default-boot"]["renewer_reach"]
        .as_integer()
        .unwrap();
    let command = said(SERVICE, "ExecStart");
    assert!(command.contains(&format!("+ {reach} ))")), "{command}");
    assert_eq!(
        seconds(&said(TIMER, "OnUnitActiveSec")),
        surya_steps::root_hour::RENEWER_BEAT_S
    );
    assert_eq!(said(SERVICE, "TimeoutStartSec"), "25s");
}
