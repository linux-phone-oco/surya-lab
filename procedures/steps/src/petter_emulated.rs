//! The released `lpoco-lease-petter` on an emulated machine, asked with this program's own reader (petter.rs) and
//! held with its own lease keeper (osfact's, through [`Image`]). Never a phone: the address is the lab machine's
//! loopback. One test is one boot; research surya-petter-emulated says how the machines are started.
//!
//! `SURYA_PETTER_AT=127.0.0.1:PORT SURYA_PETTER_LOG=SERIAL_LOG cargo test NAME -- --ignored --nocapture`

use super::*;
use crate::petter::{last_word, Word};

struct Machine {
    image: Image,
    log: std::path::PathBuf,
}

impl Machine {
    fn reach(reach: u32) -> Machine {
        let at = std::env::var("SURYA_PETTER_AT").unwrap();
        let (address, port) = at.split_once(':').unwrap();
        assert_eq!(address, "127.0.0.1", "an emulated machine only");
        let connection = Connection {
            address: address.into(),
            shell_port: port.parse().unwrap(),
            wait: 60,
            started_slot: None,
        };
        let lease = osfact::lease::Lease {
            path: "/run/surya/lease".into(),
            reach,
            period: 30,
            hard_limit: 900,
        };
        let image = Image::new("no-phone", connection, lease);
        let machine = Machine {
            image,
            log: std::env::var("SURYA_PETTER_LOG").unwrap().into(),
        };
        // the container's forwarder takes the connection before the machine listens: the shell's answer counts
        let start = Instant::now();
        while machine.image.answers(5).is_err() || machine.uptime().is_none() {
            assert!(start.elapsed() < Duration::from_secs(150), "no shell");
            std::thread::sleep(Duration::from_secs(3));
        }
        assert_eq!(machine.boots(), 1);
        machine
    }

    fn uptime(&self) -> Option<u64> {
        let said = self
            .image
            .shell("echo \"@up=$(cut -d. -f1 /proc/uptime)\"", 10)
            .ok()?;
        said.lines()
            .rev()
            .find_map(|l| l.trim().strip_prefix("@up="))?
            .parse()
            .ok()
    }

    /// Start the petter by hand, as the init will: its line as agreed, but for the values given.
    fn petter(&self, window: u64, hard_limit: u64, driver: &str) {
        let line = format!(
            "mkdir -p /run/surya; /bin/lpoco-lease-petter --window {window} --hard-limit {hard_limit} --lease-ahead 120 \
             --lease /run/surya/lease --watchdog /dev/watchdog0 --watchdog-driver {driver} >/dev/null 2>&1 &"
        );
        println!("at uptime {:?}: {line}", self.uptime());
        self.image.shell(&line, 10).unwrap();
        std::thread::sleep(Duration::from_secs(4));
    }

    fn word(&self) -> Option<Result<Word, String>> {
        last_word(&self.image.shell("dmesg", 10).unwrap())
    }

    fn serial(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(&self.log).unwrap()).into_owned()
    }

    /// How many times a kernel has begun on the serial line.
    fn boots(&self) -> usize {
        self.serial()
            .matches("Booting Linux on physical CPU")
            .count()
    }

    /// What the petter wrote on the serial line before the second boot.
    fn said_before_the_restart(&self) -> String {
        let serial = self.serial();
        let first = serial.split("Booting Linux on physical CPU").nth(1);
        first
            .unwrap_or_default()
            .lines()
            .filter(|l| l.contains("lpoco-lease-petter") || l.contains("watchdog"))
            .map(|l| format!("{}\n", l.trim()))
            .collect()
    }

    /// The seconds until a second boot shows on the serial line, at most `bound`.
    fn restarted_within(&self, bound: u64) -> Option<u64> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(bound) {
            if self.boots() > 1 {
                return Some(start.elapsed().as_secs());
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        None
    }
}

/// The petter's line of the fall back: the uptime it fell back at, within a beat or two of the bound, and why.
fn fell_back(said: &str, bound: u64, why: &str) {
    let line = said
        .lines()
        .find(|l| l.contains("lpoco-lease-petter: falling back at "))
        .unwrap_or_else(|| panic!("no fall back: {said}"));
    let at: u64 = line
        .split("falling back at ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap();
    assert!((bound..=bound + 2).contains(&at), "{line}");
    assert!(line.contains(why), "{line}");
}

/// Unguarded: the line is read, a renewed lease is not, and the machine restarts at the window.
fn unguarded(window: u64) {
    let m = Machine::reach(90);
    m.petter(window, 900, "qcom_wdt");
    let word = m.word();
    println!("the last word: {word:?}");
    assert!(matches!(word, Some(Ok(Word::Unguarded { .. }))), "{word:?}");
    m.image.hold().unwrap();
    let up = m.uptime().unwrap();
    assert!(up < window, "started too late: {up} s");
    let after = m.restarted_within(window - up + 40);
    println!("renewals: {}", m.image.let_go());
    let said = m.said_before_the_restart();
    println!("restarted {after:?} s after uptime {up}; the petter said:\n{said}");
    assert!(after.is_some_and(|s| s + up + 3 >= window), "{after:?}");
    fell_back(&said, window, "the window ended with no watchdog held");
    assert!(!said.contains("lease taken"), "{said}");
}

/// lab-tools' restart2 as the image holds it. The emulated machine knows no `bootloader` word: all this shows is
/// that the machine restarts. Never run it under user-mode emulation: there it asks the lab machine to restart.
#[test]
#[ignore = "needs an emulated machine"]
fn restart2_restarts_the_machine() {
    let m = Machine::reach(90);
    // the shell ends with the machine: only the sending is waited for
    let _ = m.image.shell("sync; /bin/restart2 --command bootloader", 5);
    let after = m.restarted_within(60);
    println!("restarted {after:?} s after the command");
    assert!(after.is_some());
}

#[test]
#[ignore = "needs an emulated machine"]
fn unguarded_with_a_short_window() {
    unguarded(125);
}

#[test]
#[ignore = "needs an emulated machine"]
fn unguarded_with_the_real_window() {
    unguarded(180);
}

fn guarded(m: &Machine) {
    let word = m.word();
    println!("the last word: {word:?}");
    assert_eq!(
        word,
        Some(Ok(Word::Guarded {
            device: "/dev/watchdog0".into(),
            driver: "imx2-wdt".into(),
            node: "30280000.watchdog".into(),
        }))
    );
}

#[test]
#[ignore = "needs an emulated machine"]
fn guarded_held_past_the_window_then_let_go() {
    let m = Machine::reach(90);
    let window = m.uptime().unwrap() + 30;
    m.petter(window, 900, "imx2-wdt");
    guarded(&m);
    m.image.hold().unwrap();
    assert_eq!(m.restarted_within(120), None, "restarted while held");
    let up = m.uptime().unwrap();
    println!(
        "held: uptime {up} s, window {window} s; {}",
        m.image.let_go()
    );
    assert!(up > window + 60);
    let after = m.restarted_within(100);
    println!(
        "restarted {after:?} s after the lease was let go; the petter said:\n{}",
        m.said_before_the_restart()
    );
    // the last write is at most a period (30 s) old and reaches 90 s; then a beat, the sync and the next boot's first line
    assert!(after.is_some_and(|s| (55..=105).contains(&s)), "{after:?}");
    assert!(m.said_before_the_restart().contains("the lease lapsed at"));
}

#[test]
#[ignore = "needs an emulated machine"]
fn guarded_a_deadline_too_far_ahead_is_refused() {
    let m = Machine::reach(200);
    let window = m.uptime().unwrap() + 45;
    m.petter(window, 900, "imx2-wdt");
    guarded(&m);
    m.image.hold().unwrap();
    let up = m.uptime().unwrap();
    let after = m.restarted_within(window - up + 40);
    println!("renewals: {}", m.image.let_go());
    let said = m.said_before_the_restart();
    println!("restarted {after:?} s after uptime {up}, window {window}; the petter said:\n{said}");
    assert!(after.is_some());
    assert!(said.contains("is further ahead than a lease may reach"));
    fell_back(&said, window, "the window ended and no lease was taken");
}

#[test]
#[ignore = "needs an emulated machine"]
fn guarded_the_hard_limit_ends_a_renewed_boot() {
    let m = Machine::reach(90);
    let up = m.uptime().unwrap();
    let (window, hard) = (up + 30, up + 130);
    m.petter(window, hard, "imx2-wdt");
    guarded(&m);
    m.image.hold().unwrap();
    let after = m.restarted_within(170);
    println!("renewals: {}", m.image.let_go());
    let said = m.said_before_the_restart();
    println!(
        "restarted {after:?} s after uptime {up}, hard limit {hard}; the petter said:\n{said}"
    );
    fell_back(&said, hard, "the hard limit");
}

#[test]
#[ignore = "needs an emulated machine"]
fn another_driver_asked_opens_and_arms_nothing() {
    let m = Machine::reach(90);
    m.petter(m.uptime().unwrap() + 600, 900, "qcom_wdt");
    let word = m.word();
    println!("the last word: {word:?}");
    assert!(matches!(word, Some(Ok(Word::Unguarded { .. }))), "{word:?}");
    let holders = m.image.shell(
        "ls -l /proc/[0-9]*/fd 2>/dev/null | grep -c 'dev/watchdog' || true",
        10,
    );
    println!("handles on the watchdog's node while it runs: {holders:?}");
    m.image
        .shell("kill -9 $(pidof lpoco-lease-petter)", 10)
        .unwrap();
    // the emulated watchdog's own time is 60 s: an armed one would have bitten well before this
    let after = m.restarted_within(150);
    println!(
        "after the kill: restarted {after:?}, uptime now {:?}",
        m.uptime()
    );
    assert_eq!(after, None);
}

#[test]
#[ignore = "needs an emulated machine"]
fn guarded_the_petter_killed_the_watchdog_ends_the_machine() {
    let m = Machine::reach(90);
    m.petter(m.uptime().unwrap() + 600, 900, "imx2-wdt");
    guarded(&m);
    println!(
        "the watchdog's own time: {:?}",
        m.image.shell(
            "cat /sys/class/watchdog/watchdog0/timeout /sys/class/watchdog/watchdog0/state",
            10
        )
    );
    assert_eq!(m.restarted_within(90), None, "bitten while petted");
    m.image
        .shell("kill -9 $(pidof lpoco-lease-petter)", 10)
        .unwrap();
    let after = m.restarted_within(200);
    println!(
        "after the kill: restarted {after:?} s; the serial line:\n{}",
        m.said_before_the_restart()
    );
    assert!(after.is_some(), "the watchdog did not end the machine");
}
