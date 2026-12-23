//! The start rehearsed without a phone: a stand-in [`Rig`] with a clock of its own, a stand-in petter and the
//! texts captured from `lpoco lab`, the ramdisk's shell and its kernel. Nothing here reaches a device.

use super::*;
use crate::ramdisk::image_name;
use std::cell::RefCell;

// captured: research/surya-bare-root-first-boot/2026-12-23-boot-answers/README.md
const LEFT: &str = include_str!(
    "../../../research/surya-bare-root-first-boot/2026-12-23-boot-answers/walleye-boot-left-fastboot.txt"
);
const REFUSED: &str = include_str!(
    "../../../research/surya-bare-root-first-boot/2026-12-23-boot-answers/walleye-boot-refused.txt"
);
// captured from this ramdisk's shell under QEMU: research surya-start-shell-emulated
const WHO_SAID: &str =
    include_str!("../../../research/surya-bare-root-first-boot/2026-12-23-start-shell/who.txt");
const NO_WATCHDOG_SAID: &str = include_str!(
    "../../../research/surya-bare-root-first-boot/2026-12-23-start-shell/watchdog.txt"
);
// the kernel log of this ramdisk: research surya-small-image-emulated
const KERNEL_WORDS: &str = include_str!(
    "../../../research/surya-bare-root-first-boot/2026-12-23-emulated/emulated-start.txt"
);

const SURYA: &str = "fcbd04b4";
const WALLEYE: &str = "FA81N1A00790";
const RELEASE: &str = "7.1.0-sm7150-calls+";

fn facts() -> Facts {
    Facts {
        serial: SURYA.into(),
        product: "surya".into(),
        compatible: "xiaomi,surya".into(),
        image: "/x/boot-surya-small.img".into(),
        image_sha256: Some(sha256_hex(b"ANDROID!")),
        name: "surya-small".into(),
        release: RELEASE.into(),
        label: "surya-small".into(),
        lease: Lease {
            window: 180,
            hard_limit: 900,
            lease_ahead: 120,
            reach: 90,
            period: 30,
        },
        watchdog: "/dev/watchdog0".into(),
        watchdog_driver: "qcom_wdt".into(),
        answer_wait: 60,
        hold_until: 240,
        lapse_wait: 150,
        window_slack: 30,
        restart: "sync; echo b > /proc/sysrq-trigger".into(),
        to_bootloader: "systemctl reboot --reboot-argument=bootloader".into(),
        bootloader_wait: 60,
        back_wait: 240,
        pstore_now: "/sys/fs/pstore".into(),
        pstore_kept: "/var/lib/systemd/pstore".into(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Back {
    Itself,
    AfterThePerson,
    Never,
}

/// How this rehearsal's phone behaves.
#[derive(Clone)]
struct Course {
    serials: Vec<&'static str>,
    product: &'static str,
    refuses: bool,
    image_answers: bool,
    answers_as: &'static str,
    /// the petter takes no renewal: it was further ahead than lease_ahead
    refuses_the_lease: bool,
    /// the image does not restart when its lease lapses
    stays: bool,
    old: Back,
    reboots_to_bootloader: bool,
    holds_watchdog: bool,
    /// the image is gone the moment the renewals stop: not the lease's doing
    dies_at_once: bool,
    comes_back_to_fastboot: bool,
    watchdog_unreadable: bool,
    /// the image ends at this uptime by something that is not its petter
    ends_at: Option<u64>,
    /// seconds the watchdog's reading takes beyond a command's one
    slow_watchdog_read: u64,
}

fn accepted() -> Course {
    Course {
        serials: vec![SURYA],
        product: "surya",
        refuses: false,
        image_answers: true,
        answers_as: "surya-small",
        refuses_the_lease: false,
        stays: false,
        old: Back::Itself,
        reboots_to_bootloader: true,
        holds_watchdog: true,
        dies_at_once: false,
        comes_back_to_fastboot: false,
        watchdog_unreadable: false,
        ends_at: None,
        slow_watchdog_read: 0,
    }
}

#[derive(Clone, Copy)]
enum Phone {
    Fastboot,
    Image { since: u64, deadline: u64 },
    Restarting { old_at: u64 },
    Old,
}

struct State {
    clock: u64,
    phone: Phone,
    holding: bool,
    image_ran: bool,
    marks: String,
    booted: u32,
    holds: u32,
    asked: Vec<String>,
    kept: Vec<(String, String)>,
}

struct Stand {
    course: Course,
    state: RefCell<State>,
}

impl Stand {
    fn new(course: Course) -> Stand {
        Stand {
            course,
            state: RefCell::new(State {
                clock: 0,
                phone: Phone::Fastboot,
                holding: false,
                image_ran: false,
                booted: 0,
                holds: 0,
                asked: vec![],
                marks: String::new(),
                kept: vec![],
            }),
        }
    }

    /// Time passes: the stand-in petter and the old system's start happen by the clock.
    fn pass(&self, seconds: u64) {
        let lease = facts().lease;
        for _ in 0..seconds {
            let mut s = self.state.borrow_mut();
            s.clock += 1;
            let now = s.clock;
            // with no watchdog held the petter does not read the lease at all
            let holding = s.holding && self.course.holds_watchdog && !self.course.refuses_the_lease;
            match &mut s.phone {
                Phone::Image { since, deadline } => {
                    let up = now - *since;
                    if holding {
                        *deadline = up + lease.reach;
                    }
                    let lapsed = up >= lease.window && up > *deadline && !self.course.stays;
                    if lapsed || up >= self.course.ends_at.unwrap_or(lease.hard_limit) {
                        s.phone = Phone::Restarting { old_at: now + 40 };
                    }
                }
                Phone::Restarting { old_at }
                    if now >= *old_at && self.course.old == Back::Itself =>
                {
                    s.phone = Phone::Old;
                }
                _ => {}
            }
        }
    }

    fn asked(&self) -> Vec<String> {
        self.state.borrow().asked.clone()
    }

    fn booted(&self) -> u32 {
        self.state.borrow().booted
    }
}

impl Rig for Stand {
    fn seconds(&self) -> u64 {
        self.state.borrow().clock
    }
    fn pause(&self, seconds: u64) {
        self.pass(seconds);
    }
    fn say(&self, _line: &str) {}
    fn keep(&self, name: &str, text: &str) -> Result<(), String> {
        self.state
            .borrow_mut()
            .kept
            .push((name.into(), text.into()));
        Ok(())
    }
    fn serials(&self) -> Result<Vec<String>, String> {
        let fastboot = matches!(self.state.borrow().phone, Phone::Fastboot);
        Ok(self
            .course
            .serials
            .iter()
            .filter(|s| **s != SURYA || fastboot)
            .map(|s| s.to_string())
            .collect())
    }
    fn getvar(&self, name: &str) -> Result<String, String> {
        match name {
            "product" => Ok(self.course.product.into()),
            "serialno" => Ok(SURYA.into()),
            other => Err(format!("no variable {other}")),
        }
    }
    fn boot(&self) -> Result<String, String> {
        if self.course.refuses {
            return Ok(REFUSED.into());
        }
        if self.course.comes_back_to_fastboot {
            // no capture of this answer exists: the lines lab-tools' `boot` writes (devlab/src/fastboot.rs)
            return Ok("left fastboot after 3 s\nback in fastboot after 9 s\n".into());
        }
        let mut s = self.state.borrow_mut();
        assert!(
            matches!(s.phone, Phone::Fastboot),
            "booted outside fastboot"
        );
        s.booted += 1;
        s.image_ran = true;
        s.phone = Phone::Image {
            since: s.clock,
            deadline: 0,
        };
        drop(s);
        self.pass(18);
        Ok(LEFT.into())
    }
    fn answers(&self, wait: u64) -> Result<(), String> {
        if !self.course.image_answers {
            self.pass(wait);
            return Err("172.16.44.1:23 did not answer".into());
        }
        self.pass(5);
        Ok(())
    }
    fn shell(&self, command: &str, _wait: u64) -> Result<String, String> {
        if command == watchdog_command("/dev/watchdog0") {
            self.pass(self.course.slow_watchdog_read);
        }
        self.pass(1);
        let mut s = self.state.borrow_mut();
        let Phone::Image { since, .. } = s.phone else {
            return Err("the shell closed the connection".into());
        };
        if command == facts().restart {
            s.phone = Phone::Restarting {
                old_at: s.clock + 40,
            };
            return Err("the shell closed the connection".into());
        }
        Ok(if command == WHO {
            format!(
                "@name={}\n@release={RELEASE}\n@uptime={}\n",
                self.course.answers_as,
                s.clock - since
            )
        } else if command == watchdog_command("/dev/watchdog0") {
            if self.course.watchdog_unreadable {
                return Err("the shell did not end in time".into());
            }
            if self.course.holds_watchdog {
                // no capture of a held qcom_wdt exists yet: the two lines the command writes
                "@driver=qcom_wdt\n@holders=1\n".into()
            } else {
                NO_WATCHDOG_SAID.into()
            }
        } else {
            if command.starts_with("echo 'surya-run ") {
                s.marks
                    .push_str(command.split('\'').nth(1).unwrap_or_default());
            }
            String::new()
        })
    }
    fn hold(&self) -> Result<(), String> {
        self.state.borrow_mut().holds += 1;
        self.state.borrow_mut().holding = true;
        self.pass(1);
        Ok(())
    }
    fn let_go(&self) -> String {
        let mut s = self.state.borrow_mut();
        s.holding = false;
        if self.course.dies_at_once {
            s.phone = Phone::Restarting {
                old_at: s.clock + 40,
            };
        }
        "the lease is no longer renewed".into()
    }
    fn image(&self) -> Option<Vec<u8>> {
        Some(b"ANDROID!".to_vec())
    }
    fn stamp(&self) -> String {
        self.state.borrow().booted.to_string()
    }
    fn old(&self, script: &str) -> Result<Said, String> {
        self.pass(2);
        let mut s = self.state.borrow_mut();
        if !matches!(s.phone, Phone::Old) {
            return Err("no route to host".into());
        }
        let out = if script.contains("compatible") {
            "xiaomi,surya\nqcom,sm7150\n".to_string()
        } else if script.starts_with("systemctl reboot") {
            if self.course.reboots_to_bootloader {
                s.phone = Phone::Fastboot;
            }
            String::new()
        } else {
            let words = if s.image_ran {
                format!("{KERNEL_WORDS}{}", s.marks)
            } else {
                String::new()
            };
            format!("@now\n{words}\n@kept\n")
        };
        Ok(Said {
            ok: true,
            out,
            err: String::new(),
        })
    }
    fn ask_person(&self, what: &str) -> Result<(), String> {
        let mut s = self.state.borrow_mut();
        s.asked.push(what.into());
        if what.contains("volume down") {
            s.phone = Phone::Fastboot;
        } else if self.course.old == Back::AfterThePerson {
            s.phone = Phone::Old;
        }
        Ok(())
    }
}

fn first(course: Course) -> (Stand, Result<Verdict, String>) {
    let stand = Stand::new(course);
    let verdict = first_start(&stand, &facts());
    (stand, verdict)
}

/// Both starts, as the entry file runs them.
fn both(course: Course) -> (Stand, Result<(), String>) {
    let stand = Stand::new(course);
    let f = facts();
    let done = phone_is_this(&stand, &f)
        .and_then(|()| match first_start(&stand, &f)? {
            Verdict::Started { .. } => Ok(()),
            other => Err(other.text()),
        })
        .and_then(|()| to_bootloader(&stand, &f))
        .and_then(|()| phone_is_this(&stand, &f))
        .and_then(|()| second_start(&stand, &f));
    (stand, done)
}

#[test]
fn accepted_both_starts_pass_and_nobody_is_asked() {
    let (stand, done) = both(accepted());
    done.unwrap();
    assert_eq!(stand.booted(), 2);
    assert!(stand.asked().is_empty(), "{:?}", stand.asked());
    let (_, verdict) = first(accepted());
    assert!(matches!(
        verdict,
        Ok(Verdict::Started {
            watchdog: Watchdog::Held,
            ..
        })
    ));
}

#[test]
fn a_second_phone_in_fastboot_is_left_alone() {
    let (stand, done) = both(Course {
        serials: vec![WALLEYE, SURYA],
        ..accepted()
    });
    done.unwrap();
    assert!(stand.asked().is_empty());
}

#[test]
fn another_product_or_no_such_serial_starts_nothing() {
    for course in [
        Course {
            product: "walleye",
            ..accepted()
        },
        Course {
            serials: vec![WALLEYE],
            ..accepted()
        },
        Course {
            serials: vec![],
            ..accepted()
        },
    ] {
        let (stand, done) = both(course);
        let why = done.unwrap_err();
        assert!(why.contains("nothing is started"), "{why}");
        assert_eq!(stand.booted(), 0);
    }
}

#[test]
fn a_refusal_says_the_bootloaders_words_and_the_plan() {
    let (stand, verdict) = first(Course {
        refuses: true,
        ..accepted()
    });
    let verdict = verdict.unwrap();
    let Verdict::Refused(words) = &verdict else {
        panic!("{verdict:?}");
    };
    assert!(
        words.contains("Failed to load/authenticate boot image: Load Error"),
        "{words}"
    );
    assert!(verdict.text().contains("This program writes nothing"));
    assert!(stand.asked().is_empty());
}

#[test]
fn an_image_that_does_not_answer_is_not_seen_and_the_phone_still_comes_back() {
    let (stand, verdict) = first(Course {
        image_answers: false,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(
        text.starts_with("started but not seen: no answer"),
        "{text}"
    );
    assert!(text.contains("its kernel and init ran"), "{text}");
    assert!(stand.asked().is_empty(), "the window ends it by itself");
}

#[test]
fn another_image_answering_is_never_read_as_a_start() {
    let (_, verdict) = first(Course {
        answers_as: "postmarketOS",
        ..accepted()
    });
    assert!(matches!(verdict, Ok(Verdict::NotSeen(_))), "{verdict:?}");
}

#[test]
fn a_refused_renewal_is_a_lapsed_lease_and_not_the_phones_fault() {
    let (stand, done) = both(Course {
        refuses_the_lease: true,
        ..accepted()
    });
    let why = done.unwrap_err();
    assert!(
        why.contains("the lease lapsed while it was being renewed"),
        "{why}"
    );
    assert!(why.contains("the phone itself is not at fault"), "{why}");
    assert!(stand.asked().is_empty(), "{:?}", stand.asked());
}

#[test]
fn an_image_that_stays_after_its_lease_is_said_and_told_to_restart() {
    let (stand, done) = both(Course {
        stays: true,
        ..accepted()
    });
    let why = done.unwrap_err();
    assert!(why.contains("does not restart by itself"), "{why}");
    assert!(stand.asked().is_empty());
}

#[test]
fn coming_back_to_fastboot_is_no_refusal_and_plans_no_write() {
    let (stand, verdict) = first(Course {
        comes_back_to_fastboot: true,
        ..accepted()
    });
    let verdict = verdict.unwrap();
    assert!(matches!(verdict, Verdict::NotSeen(_)), "{verdict:?}");
    assert!(!verdict.text().contains("only `boot` is written"));
    assert!(stand.asked().is_empty());
}

#[test]
fn the_second_start_checks_the_image_and_the_phone_itself() {
    // as with `--from`, where the steps before it were skipped
    for (course, facts) in [
        (
            accepted(),
            Facts {
                image_sha256: Some(sha256_hex(b"other")),
                ..facts()
            },
        ),
        (
            Course {
                product: "walleye",
                ..accepted()
            },
            facts(),
        ),
    ] {
        let stand = Stand::new(course);
        assert!(second_start(&stand, &facts).is_err());
        assert_eq!(stand.booted(), 0);
    }
}

#[test]
fn a_hung_image_that_needs_the_key_does_not_pass_as_a_lapse() {
    let stand = Stand::new(Course {
        old: Back::AfterThePerson,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("did not restart by itself"), "{why}");
}

#[test]
fn an_image_gone_sooner_than_its_lease_can_lapse_is_not_the_leases_doing() {
    let stand = Stand::new(Course {
        dies_at_once: true,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("sooner than the lease can lapse"), "{why}");
}

#[test]
fn the_kept_words_are_known_by_this_starts_mark() {
    let (stand, verdict) = first(accepted());
    verdict.unwrap();
    let kept = &stand.state.borrow().kept;
    let (_, words) = kept
        .iter()
        .find(|(name, _)| name == "first-last-words.txt")
        .unwrap();
    assert!(words.contains("surya-run 1"));
}

#[test]
fn the_person_is_asked_only_when_the_bound_has_run_out() {
    let (stand, verdict) = first(Course {
        old: Back::AfterThePerson,
        ..accepted()
    });
    assert!(
        matches!(verdict, Ok(Verdict::Started { .. })),
        "{verdict:?}"
    );
    assert_eq!(stand.asked().len(), 1);
    assert!(stand.asked()[0].contains("power key"));
    assert!(stand.seconds() >= facts().back_wait);
}

#[test]
fn an_old_system_that_never_comes_back_ends_the_run_with_the_verdict_kept() {
    let (stand, verdict) = first(Course {
        old: Back::Never,
        ..accepted()
    });
    let why = verdict.unwrap_err();
    assert!(
        why.contains("the old system did not come within 240 s"),
        "{why}"
    );
    assert_eq!(stand.asked().len(), 1);
    let kept = &stand.state.borrow().kept;
    assert!(
        kept.iter()
            .any(|(name, text)| name == "first-verdict.txt"
                && text.starts_with("started from memory"))
    );
}

#[test]
fn without_a_reboot_word_the_person_brings_the_phone_to_fastboot() {
    let (stand, done) = both(Course {
        reboots_to_bootloader: false,
        ..accepted()
    });
    done.unwrap();
    assert_eq!(stand.asked().len(), 1);
    assert!(stand.asked()[0].contains("volume down"));
}

#[test]
fn a_start_without_a_watchdog_held_says_so_as_a_finding() {
    let (_, verdict) = first(Course {
        holds_watchdog: false,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(text.starts_with("started from memory"), "{text}");
    assert!(text.contains("FINDING: no watchdog held"), "{text}");
    // the wrong driver held open is no watchdog either: the petter does not open it
    assert!(matches!(
        Watchdog::read("@driver=pm8916_wdt\n@holders=1\n", "qcom_wdt"),
        Watchdog::NotHeld { .. }
    ));
    assert!(matches!(
        Watchdog::read("@driver=qcom_wdt\n", "qcom_wdt"),
        Watchdog::NotKnown(_)
    ));
}

#[test]
fn with_no_watchdog_held_the_second_start_renews_nothing_and_waits_for_the_window() {
    let stand = Stand::new(Course {
        holds_watchdog: false,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(
        why.contains("the image ended by its own window, as it must; the lease was not tried"),
        "{why}"
    );
    assert!(why.contains("processes holding it: 0"), "{why}");
    assert!(why.contains("the watchdog's name or module"), "{why}");
    assert!(!why.contains("lapsed"), "{why}");
    assert_eq!(stand.state.borrow().holds, 0);
    assert!(stand.asked().is_empty(), "{:?}", stand.asked());
}

#[test]
fn an_end_before_the_window_is_not_called_the_window() {
    // a panic at 160 s, which `panic=5` restarts: the petter never ends a boot sooner than its window
    let stand = Stand::new(Course {
        holds_watchdog: false,
        ends_at: Some(160),
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("sooner than its 180 s window"), "{why}");
}

#[test]
fn a_slow_watchdog_reading_does_not_hide_an_image_that_outstayed_its_window() {
    let stand = Stand::new(Course {
        holds_watchdog: false,
        stays: true,
        ends_at: Some(222),
        slow_watchdog_read: 14,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("a fault of the petter"), "{why}");
}

#[test]
fn what_was_found_stays_said_when_the_person_had_to_be_asked() {
    let stand = Stand::new(Course {
        holds_watchdog: false,
        old: Back::AfterThePerson,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("the lease was not tried"), "{why}");
    assert!(why.contains("came only after you were asked"), "{why}");
}

#[test]
fn an_image_past_its_window_with_no_watchdog_held_is_the_petters_fault() {
    let stand = Stand::new(Course {
        holds_watchdog: false,
        stays: true,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("a fault of the petter"), "{why}");
    assert_eq!(stand.state.borrow().holds, 0);
    assert!(
        stand.asked().is_empty(),
        "told to restart: {:?}",
        stand.asked()
    );
}

#[test]
fn a_watchdog_reading_that_fails_is_said_to_be_not_known_and_nothing_is_guessed() {
    let stand = Stand::new(Course {
        watchdog_unreadable: true,
        refuses_the_lease: true,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(
        why.contains("Whether a watchdog is held is not known"),
        "{why}"
    );
    assert!(why.contains("neither is the cause"), "{why}");
    assert!(!why.contains("the lease lapsed while"), "{why}");
    // held past the window all the same: it passes, and the failed reading is still said
    let stand = Stand::new(Course {
        watchdog_unreadable: true,
        ..accepted()
    });
    second_start(&stand, &facts()).unwrap();
    let kept = &stand.state.borrow().kept;
    assert!(kept.iter().any(|(name, text)| name == "second-verdict.txt"
        && text.contains("Whether a watchdog is held is not known")));
}

#[test]
fn the_captured_texts_are_read() {
    let is = identity(WHO_SAID).unwrap();
    assert_eq!(is.name, image_name("surya-small"));
    assert_eq!(is.release, RELEASE);
    assert!(is.uptime > 90, "{is:?}");
    assert_eq!(boot_answer(LEFT), BootAnswer::LeftFastboot);
    assert!(matches!(boot_answer(REFUSED), BootAnswer::Refused(w) if !w.contains("after:")));
    assert_eq!(boot_answer(""), BootAnswer::Nothing);
}

#[test]
fn the_leases_values_are_one_set_and_hold_each_other() {
    let f = facts();
    f.check().unwrap();
    for broken in [
        Lease {
            lease_ahead: 90,
            ..f.lease.clone()
        },
        Lease {
            reach: 70,
            ..f.lease.clone()
        },
        Lease {
            period: 60,
            ..f.lease.clone()
        },
        Lease {
            window: 900,
            ..f.lease.clone()
        },
    ] {
        assert!(broken.check().is_err(), "{broken:?}");
    }
}

#[test]
fn an_image_not_built_without_a_petter_or_of_other_bytes_is_not_started() {
    let bytes = || Some(b"ANDROID!".to_vec());
    facts().image_is_declared(bytes).unwrap();
    let none = Facts {
        image_sha256: None,
        ..facts()
    };
    assert!(none
        .image_is_declared(bytes)
        .unwrap_err()
        .contains("not built yet"));
    let nopetter = Facts {
        image: "/x/boot-surya-small-nopetter.img".into(),
        ..facts()
    };
    assert!(nopetter
        .image_is_declared(bytes)
        .unwrap_err()
        .contains("no petter"));
    assert!(facts()
        .image_is_declared(|| Some(b"other".to_vec()))
        .unwrap_err()
        .contains("sha256"));
}

#[test]
fn this_bases_device_toml_holds_a_set_that_holds() {
    let text = std::fs::read_to_string(crate::reach::base().join("device.toml")).unwrap();
    let file: toml::Value = toml::from_str(&text).unwrap();
    let p = &file["procedures"]["surya-start-from-memory"];
    let secs = |key: &str| p[key].as_integer().unwrap() as u64;
    let f = Facts {
        lease: Lease {
            window: secs("window"),
            hard_limit: secs("hard_limit"),
            lease_ahead: secs("lease_ahead"),
            reach: secs("reach"),
            period: secs("period"),
        },
        hold_until: secs("hold_until"),
        lapse_wait: secs("lapse_wait"),
        window_slack: secs("window_slack"),
        ..facts()
    };
    f.check().unwrap();
    assert_eq!(p["watchdog_driver"].as_str(), Some("qcom_wdt"));
    assert_eq!(file["fastboot"]["serial"].as_str(), Some(SURYA));
}
