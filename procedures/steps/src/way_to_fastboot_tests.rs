//! The run rehearsed: a phone that is a few states and restarts by itself when its image's time is up, and the
//! finder's line as the type writes it.

use super::*;
use crate::from_memory::{Answer, Lease};
use crate::reach::Said;
use lpoco_root_finder::Sectors;
use std::cell::{Cell, RefCell};

/// Where the stand-in phone is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum At {
    Fastboot,
    Image,
    Old,
    Nowhere,
}

/// What `lpoco lab fastboot boot` says of the gadget seen after the phone left (captured: a start from memory's run).
const LEFT: &str = "left fastboot after 3 s\ncame back as a USB device 1d6b:0104 (on its USB port 3-2) after 9 s\n";

struct Phone {
    at: Cell<At>,
    /// where the image goes, by the word or when its time is up
    then: At,
    /// seconds the image lives without the word; none: it stays
    own_s: Option<u64>,
    /// where `fastboot reboot` leaves it
    rebooted: At,
    boot: Result<String, String>,
    /// a boot that leaves the phone where it was
    stays: bool,
    lease: &'static str,
    line: String,
    words: RefCell<Vec<String>>,
    seconds: Cell<u64>,
    booted: Cell<u64>,
    starts: Cell<u32>,
    reboots: Cell<u32>,
}

impl Phone {
    fn new(line: String) -> Phone {
        Phone {
            at: Cell::new(At::Fastboot),
            then: At::Fastboot,
            own_s: Some(60),
            rebooted: At::Old,
            boot: Ok(LEFT.into()),
            stays: false,
            lease: "kept by surya-keeper, since now",
            line,
            words: RefCell::default(),
            seconds: Cell::new(0),
            booted: Cell::new(0),
            starts: Cell::new(0),
            reboots: Cell::new(0),
        }
    }
}

impl Cable for Phone {
    fn exchange(&self, word: Option<&str>) -> Result<String, String> {
        if self.at.get() != At::Image || self.line.is_empty() {
            return Err("nothing listens".into());
        }
        if let Some(word) = word {
            self.words.borrow_mut().push(word.into());
            self.at.set(self.then);
        }
        Ok(self.line.clone())
    }
}

impl Rig for Phone {
    fn seconds(&self) -> u64 {
        self.seconds.get()
    }
    fn pause(&self, seconds: u64) {
        self.seconds.set(self.seconds.get() + seconds);
        let over = self
            .own_s
            .is_some_and(|s| self.seconds.get() - self.booted.get() >= s);
        if self.at.get() == At::Image && over {
            self.at.set(self.then);
        }
    }
    fn say(&self, _: &str) {}
    fn keep(&self, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn serials(&self) -> Result<Vec<String>, String> {
        Ok(match self.at.get() {
            At::Fastboot => vec!["fcbd04b4".into()],
            _ => Vec::new(),
        })
    }
    fn getvar(&self, name: &str) -> Result<Answer, String> {
        Ok(Answer::Said(
            match name {
                "product" => "surya",
                "serialno" => "fcbd04b4",
                "battery-voltage" => "4000",
                _ => "yes",
            }
            .into(),
        ))
    }
    fn boot(&self) -> Result<String, String> {
        self.starts.set(self.starts.get() + 1);
        self.booted.set(self.seconds.get());
        if !self.stays {
            self.at.set(At::Image);
        }
        self.boot.clone()
    }
    fn answers(&self, _: u64) -> Result<(), String> {
        Ok(())
    }
    fn shell(&self, _: &str, _: u64) -> Result<String, String> {
        match self.at.get() {
            At::Image => Ok("log".into()),
            _ => Err("no shell".into()),
        }
    }
    fn hold(&self) -> Result<(), String> {
        unreachable!("this run keeps no lease")
    }
    fn let_go(&self) -> String {
        unreachable!("this run keeps no lease")
    }
    fn say_word(&self) -> Result<String, String> {
        Err("nothing listens".into())
    }
    fn base(&self, script: &str) -> Result<Said, String> {
        if self.at.get() != At::Old {
            return Err("unreachable".into());
        }
        assert!(
            script == crate::speaks::QUESTION
                || script.starts_with("b=$(cat /proc/sys/kernel/random/boot_id)"),
            "a script without its guard: {script}"
        );
        let kept = kept_set();
        Ok(Said {
            ok: true,
            out: format!(
                "@boot=00000000-0000-4000-8000-000000000001\n@root=overlay\n@ext4=userdata \n@composition={}\n@packages={}\n@whole\n",
                kept.composition, kept.packages
            ),
            err: String::new(),
        })
    }
    fn reboot(&self) -> Result<String, String> {
        self.reboots.set(self.reboots.get() + 1);
        self.at.set(self.rebooted);
        Ok(String::new())
    }
    fn lease_status(&self) -> Result<String, String> {
        Ok(self.lease.into())
    }
    fn time(&self) -> String {
        "12:00:00".into()
    }
    fn can_see_base(&self) -> Result<(), String> {
        Ok(())
    }
    fn image(&self) -> Option<Vec<u8>> {
        None
    }
    fn tool(&self) -> Option<Vec<u8>> {
        None
    }
}

fn facts() -> Facts {
    Facts {
        serial: "fcbd04b4".into(),
        product: "surya".into(),
        image: Default::default(),
        image_sha256: None,
        name: "surya-word".into(),
        release: "7.1.0-sm7150-proven-1".into(),
        label: "surya-small".into(),
        lease: Lease {
            window: 180,
            hard_limit: 900,
            lease_ahead: 120,
            reach: 90,
            period: 30,
        },
        watchdog_driver: "qcom_wdt".into(),
        answer_wait: 60,
        hold_until: 240,
        lapse_wait: 150,
        window_slack: 30,
        restart: "sync; echo b > /proc/sysrq-trigger".into(),
        restart2: Default::default(),
        restart2_sha256: String::new(),
        bootloader_wait: 60,
        back_wait: 240,
        kept: kept_set(),
        battery_floor: 3700,
        keeper: "surya-keeper".into(),
    }
}

fn kept_set() -> crate::speaks::SetSums {
    crate::speaks::SetSums::of(
        "composition of the kept set\n",
        "packages of the kept set\n",
    )
}

fn way() -> Way {
    Way {
        partition: "userdata".into(),
        word: "bootloader".into(),
        starts: 3,
        line_wait: 90,
        fastboot_wait: 120,
        stays_in_fastboot: false,
    }
}

fn line(verdict: Verdict, written: u64) -> String {
    Report {
        partition: "userdata".into(),
        verdict,
        sectors: Some(Sectors {
            written,
            discarded: 0,
        }),
    }
    .line()
        + "\n"
}

fn old_userdata() -> String {
    line(
        Verdict::NoRoot {
            reason: Reason::NoExtFilesystem {},
        },
        0,
    )
}

/// The starts, then the end of the run: the letter, what was written, and the phone.
fn run(phone: &Phone) -> (Letter, String) {
    let mut tale = Tale::default();
    let ran = starts(phone, phone, &facts(), &way(), &mut tale);
    closed(phone, &facts(), &way(), &mut tale, Some(&ran))
}

#[test]
fn three_starts_that_find_no_root_and_reach_fastboot_are_a() {
    let phone = Phone::new(old_userdata());
    let (letter, text) = run(&phone);
    assert_eq!(letter, Letter::A, "{text}");
    assert_eq!(phone.starts.get(), 3);
    assert_eq!(*phone.words.borrow(), ["bootloader"; 3]);
    assert_eq!(phone.at.get(), At::Old);
}

#[test]
fn a_run_cut_short_is_not_a_and_one_whose_old_system_does_not_return_is_f() {
    let phone = Phone::new(old_userdata());
    let (letter, _) = closed(&phone, &facts(), &way(), &mut Tale::default(), None);
    assert_eq!(letter, Letter::I);

    let mut phone = Phone::new(old_userdata());
    phone.rebooted = At::Nowhere;
    assert_eq!(run(&phone).0, Letter::F);
}

#[test]
fn the_old_system_instead_of_fastboot_is_b_and_ends_the_run() {
    let mut phone = Phone::new(old_userdata());
    phone.then = At::Old;
    assert_eq!(run(&phone).0, Letter::B);
    assert_eq!(phone.starts.get(), 1);
}

/// The image is left to restart by itself; the end of the run finds it at fastboot and sends it home.
#[test]
fn what_the_line_says_decides_and_the_phone_still_gets_home() {
    let unread = Verdict::Unread {
        why: "/dev/sda16: Input/output error".into(),
    };
    let root = Verdict::Root {
        device: "sda16".into(),
    };
    for (said, want) in [
        (line(unread, 0), Letter::C),
        (line(root, 0), Letter::N),
        (
            old_userdata().replace("\"written\":0", "\"written\":8"),
            Letter::N,
        ),
        ("telnetd: ready\n".into(), Letter::N),
    ] {
        let phone = Phone::new(said);
        let (letter, text) = run(&phone);
        assert_eq!(letter, want, "{text}");
        assert_eq!(phone.at.get(), At::Old, "{text}");
        assert_eq!((phone.words.borrow().len(), phone.reboots.get()), (0, 1));
    }
}

#[test]
fn what_the_start_said_and_where_the_phone_is_decide() {
    // refused, with the bootloader's words
    let mut phone = Phone::new(old_userdata());
    phone.stays = true;
    phone.boot = Ok(
        "still in fastboot after a minute: it did not start (fastboot said: FAILED (remote: 'no'))"
            .into(),
    );
    assert_eq!(run(&phone).0, Letter::D);
    // `fastboot boot` failed and the phone never left
    let mut phone = Phone::new(old_userdata());
    phone.stays = true;
    phone.boot = Err("timed out".into());
    assert_eq!(run(&phone).0, Letter::G);
    // it failed, and the phone left all the same: the run goes on
    let mut phone = Phone::new(old_userdata());
    phone.boot = Err("timed out".into());
    assert_eq!(run(&phone).0, Letter::A);
    // back in fastboot before it was seen
    let mut phone = Phone::new(old_userdata());
    phone.stays = true;
    phone.boot = Ok("left fastboot after 3 s\nback in fastboot after 70 s\n".into());
    assert_eq!(run(&phone).0, Letter::E);
}

#[test]
fn an_image_that_stays_is_h_and_one_that_is_gone_is_f() {
    // the word does not restart it
    let mut phone = Phone::new(old_userdata());
    (phone.then, phone.own_s) = (At::Image, None);
    assert_eq!(run(&phone).0, Letter::H);
    // no line, and its shell answers
    let mut phone = Phone::new(String::new());
    phone.own_s = None;
    assert_eq!(run(&phone).0, Letter::H);
    // no line: it restarts into fastboot by itself
    let phone = Phone::new(String::new());
    assert_eq!(run(&phone).0, Letter::E);
    // nothing answers: nothing more is sent
    let mut phone = Phone::new(String::new());
    phone.then = At::Nowhere;
    let (letter, text) = run(&phone);
    assert_eq!(letter, Letter::F, "{text}");
    assert_eq!(phone.reboots.get(), 0);
}

#[test]
fn without_the_lease_nothing_is_started_and_nothing_sent() {
    let mut phone = Phone::new(old_userdata());
    phone.lease = "kept by another, since now";
    let (letter, text) = run(&phone);
    assert_eq!(letter, Letter::G);
    assert!(text.contains("nothing is sent"), "{text}");
    assert_eq!((phone.starts.get(), phone.reboots.get()), (0, 0));
}

fn staying() -> Way {
    Way {
        stays_in_fastboot: true,
        ..way()
    }
}

#[test]
fn a_run_that_stays_in_fastboot_begins_there_and_sends_nothing_to_an_old_system() {
    let phone = Phone::new(old_userdata());
    let mut tale = Tale::default();
    let ran = brought_to_fastboot(&phone, &facts(), &staying(), &mut tale)
        .and_then(|()| starts(&phone, &phone, &facts(), &staying(), &mut tale));
    let (letter, text) = closed(&phone, &facts(), &staying(), &mut tale, Some(&ran));
    assert_eq!(letter, Letter::A, "{text}");
    assert_eq!(phone.reboots.get(), 0);
    assert_eq!(phone.at.get(), At::Fastboot);

    let phone = Phone::new(old_userdata());
    phone.at.set(At::Old);
    let stop = brought_to_fastboot(&phone, &facts(), &staying(), &mut Tale::default()).unwrap_err();
    assert_eq!(stop.letter, Letter::G);
    assert_eq!(phone.at.get(), At::Old);
}
