//! The start rehearsed without a phone: a stand-in [`Rig`] with a clock of its own, a stand-in petter and the
//! texts captured from `lpoco lab`, the ramdisk's shell and its kernel. Nothing here reaches a device.

use super::*;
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
// the kernel log of this ramdisk: research surya-small-image-emulated
const KERNEL_WORDS: &str = include_str!(
    "../../../research/surya-bare-root-first-boot/2026-12-23-emulated/emulated-start.txt"
);
// the petter's two records word for word (lab-tools lease-petter/tests/klog.rs at a9110915), as `dmesg` shows them
const GUARDED_LINE: &str =
    "[    4.100000] lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog";
const UNGUARDED_LINE: &str = "[    4.000000] lpoco-lease-petter: UNGUARDED: no watchdog at /dev/watchdog0: there is no such device - no watchdog guards the boot and the lease is not read: it ends at the window unless a watchdog is taken first; asked again every beat";

const SURYA: &str = "fcbd04b4";
// fastboot's words for a variable its bootloader does not have, as `lpoco lab fastboot getvar` passes them on
// (lab-tools devlab/src/fastboot.rs): no capture of surya's own exists
const UNKNOWN_VARIABLE: &str = "fastboot getvar x said: getvar:x FAILED (remote: 'GetVar Variable Not found')\nFinished. Total time: 0.001s";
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

/// What the stand-in petter says, and so whether it reads the lease.
#[derive(Clone, Copy, PartialEq)]
enum Petter {
    Guarded(&'static str),
    Unguarded,
    /// unguarded, and a watchdog taken on a beat at this uptime
    GuardedFrom(u64),
    /// neither line, though it reads the lease
    Silent,
    /// the kernel log cannot be read
    Unreadable,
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
    /// the restarted phone is the image once more, before it is the old system
    comes_again: bool,
    old: Back,
    reboots_to_bootloader: bool,
    petter: Petter,
    /// the image is gone the moment the renewals stop: not the lease's doing
    dies_at_once: bool,
    comes_back_to_fastboot: bool,
    /// the image ends at this uptime by something that is not its petter
    ends_at: Option<u64>,
    /// seconds the kernel log's reading takes beyond a command's one
    slow_log_read: u64,
    /// the old system has already moved the last start's words out of its pstore
    moved_to_archive: bool,
    /// the old system's pstore also holds an older start's oops
    old_oops: bool,
    /// what the bootloader says of `battery-soc-ok`
    battery: Option<&'static str>,
    /// none: the bootloader does not know the variable
    serialno: Option<&'static str>,
    product_unknown: bool,
    /// the variable at which the phone is gone
    gone_at: Option<&'static str>,
    /// how many of the first answers of a fresh shell are lost
    first_words_lost: u32,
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
        petter: Petter::Guarded("qcom_wdt"),
        dies_at_once: false,
        comes_back_to_fastboot: false,
        ends_at: None,
        slow_log_read: 0,
        moved_to_archive: false,
        old_oops: false,
        comes_again: false,
        battery: Some("yes"),
        serialno: Some(SURYA),
        product_unknown: false,
        gone_at: None,
        first_words_lost: 0,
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
    first_words_lost: u32,
    last_up: u64,
    came_again: bool,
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
                first_words_lost: 0,
                last_up: 0,
                came_again: false,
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
            // unguarded the petter does not read the lease at all
            let reads = |up| match self.course.petter {
                Petter::Unguarded => false,
                Petter::GuardedFrom(at) => up >= at,
                _ => true,
            };
            let holding = s.holding && !self.course.refuses_the_lease;
            let mut up_now = None;
            let came_again = s.came_again;
            let mut comes = false;
            match &mut s.phone {
                Phone::Image { since, deadline } => {
                    let up = now - *since;
                    up_now = Some(up);
                    if holding && reads(up) {
                        *deadline = up + lease.reach;
                    }
                    let lapsed = up >= lease.window && up > *deadline && !self.course.stays;
                    // the second life is kept short, so that the old system is back within its bound
                    if lapsed
                        || (came_again && up >= 60)
                        || up >= self.course.ends_at.unwrap_or(lease.hard_limit)
                    {
                        s.phone = Phone::Restarting { old_at: now + 40 };
                    }
                }
                // as on an emulated machine that boots the same image again: a new boot answers at the address
                Phone::Restarting { old_at }
                    if now >= *old_at + 20 && self.course.comes_again && !came_again =>
                {
                    comes = true;
                    s.phone = Phone::Image {
                        since: now,
                        deadline: 0,
                    };
                }
                Phone::Restarting { old_at }
                    if now >= *old_at
                        && self.course.old == Back::Itself
                        && (!self.course.comes_again || came_again) =>
                {
                    s.phone = Phone::Old;
                }
                _ => {}
            }
            s.came_again |= comes;
            if let Some(up) = up_now {
                s.last_up = up;
            }
        }
    }

    fn asked(&self) -> Vec<String> {
        self.state.borrow().asked.clone()
    }

    fn booted(&self) -> u32 {
        self.state.borrow().booted
    }

    /// The kernel log at this uptime: the captured one of the ramdisk and the petter's lines.
    fn log(&self, up: u64) -> String {
        let lines = match self.course.petter {
            Petter::Guarded(driver) => GUARDED_LINE.replace("qcom_wdt", driver),
            Petter::Unguarded => UNGUARDED_LINE.into(),
            Petter::GuardedFrom(at) if up >= at => format!("{UNGUARDED_LINE}\n{GUARDED_LINE}"),
            Petter::GuardedFrom(_) => UNGUARDED_LINE.into(),
            Petter::Silent | Petter::Unreadable => String::new(),
        };
        format!("{KERNEL_WORDS}{lines}\n")
    }
}

impl Rig for Stand {
    fn seconds(&self) -> u64 {
        self.state.borrow().clock
    }
    fn pause(&self, seconds: u64) {
        self.pass(seconds);
    }
    fn say(&self, line: &str) {
        self.state
            .borrow_mut()
            .kept
            .push(("said".into(), line.into()));
    }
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
    fn getvar(&self, name: &str) -> Result<Answer, String> {
        // through the real reading of `lpoco lab`'s answer, as each would come
        if self.course.gone_at == Some(name) {
            return getvar_answer(false, "", "< waiting for fcbd04b4 >");
        }
        let value = match name {
            "product" => (!self.course.product_unknown).then_some(self.course.product),
            "serialno" => self.course.serialno,
            "battery-soc-ok" => self.course.battery,
            other => return Err(format!("no variable {other}")),
        };
        match value {
            Some(value) => getvar_answer(true, value, value),
            None => getvar_answer(false, "", UNKNOWN_VARIABLE),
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
        if command == "dmesg" {
            self.pass(self.course.slow_log_read);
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
        let up = s.clock - since;
        if command == WHO && s.first_words_lost < self.course.first_words_lost {
            s.first_words_lost += 1;
            return Ok(String::new());
        }
        Ok(if command == WHO {
            format!(
                "@name={}\n@release={RELEASE}\n@uptime={up}\n",
                self.course.answers_as
            )
        } else if command == "dmesg" {
            if self.course.petter == Petter::Unreadable {
                return Err("the shell did not end in time".into());
            }
            self.log(up)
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
                format!("{}{}", self.log(s.last_up), s.marks)
            } else {
                String::new()
            };
            // an earlier start's words in the archive
            let earlier = format!("surya-small: up\n{GUARDED_LINE}\n");
            let console = "/sys/fs/pstore/console-ramoops-0";
            let kept = "/var/lib/systemd/pstore/1/console-ramoops-0";
            let oops = if self.course.old_oops {
                // a record of an older start's oops, listed after the console's
                format!("@now /sys/fs/pstore/dmesg-ramoops-0\n{GUARDED_LINE}\n")
            } else {
                String::new()
            };
            if self.course.moved_to_archive {
                format!("\n@kept {kept}.old\n{earlier}\n@kept {kept}\n{words}\n")
            } else {
                format!("\n@now {console}\n{words}\n{oops}\n@kept {kept}\n{earlier}\n")
            }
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
            guard: Ok(Word::Guarded { .. }),
            ..
        })
    ));
}

#[test]
fn a_battery_the_bootloader_calls_too_low_starts_nothing() {
    for said in ["no", " No "] {
        let low = Stand::new(Course {
            battery: Some(said),
            ..accepted()
        });
        assert!(battery_allows(&low).unwrap_err().contains("charge"));
    }
    // only that "no" stops: an unknown variable, an empty or an odd answer do not
    for battery in [None, Some(""), Some("yes"), Some("3.9V")] {
        let stand = Stand::new(Course {
            battery,
            ..accepted()
        });
        battery_allows(&stand).unwrap();
    }
}

#[test]
fn the_serial_the_bootloader_says_stops_the_run_only_when_it_is_another_ones() {
    for serialno in [Some("FCBD04B4"), Some(" fcbd04b4 "), Some(""), None] {
        let stand = Stand::new(Course {
            serialno,
            ..accepted()
        });
        phone_is_this(&stand, &facts()).unwrap();
    }
    let stand = Stand::new(Course {
        serialno: Some(WALLEYE),
        ..accepted()
    });
    let why = phone_is_this(&stand, &facts()).unwrap_err();
    assert!(why.contains("says serialno \"FA81N1A00790\""), "{why}");
}

#[test]
fn the_product_must_be_said_and_be_surya() {
    for (product, silent) in [
        ("walleye", false),
        ("Surya", false),
        ("", false),
        ("surya", true),
    ] {
        let stand = Stand::new(Course {
            product,
            product_unknown: silent,
            ..accepted()
        });
        let why = phone_is_this(&stand, &facts()).unwrap_err();
        assert!(why.contains("nothing is started"), "{why}");
    }
}

#[test]
fn a_phone_that_stops_answering_is_not_taken_for_a_bootloader_that_says_nothing() {
    for name in ["product", "serialno", "battery-soc-ok"] {
        let stand = Stand::new(Course {
            gone_at: Some(name),
            ..accepted()
        });
        let why = phone_is_this(&stand, &facts())
            .and_then(|()| battery_allows(&stand))
            .unwrap_err();
        assert!(why.contains("the phone did not answer"), "{name}: {why}");
    }
    // the bootloader's own FAILED is an answer
    assert!(matches!(
        getvar_answer(false, "", UNKNOWN_VARIABLE),
        Ok(Answer::NotSaid(_))
    ));
    // fastboot says `Finished.` after a transfer that failed too: that line makes nothing an answer
    for words in [
        "< waiting for fcbd04b4 >",
        "getvar:serialno FAILED (Status read failed (No such device))\nFinished. Total time: 0.001s",
        "FAILED (Write to device failed (No such device))\nFinished. Total time: 0.001s",
        "Finished. Total time: 0.001s",
        "",
    ] {
        assert!(getvar_answer(false, "", words).is_err(), "{words}");
    }
}

#[test]
fn one_lost_answer_of_a_fresh_shell_is_no_unseen_start() {
    let (_, verdict) = first(Course {
        first_words_lost: 2,
        ..accepted()
    });
    assert!(
        matches!(verdict, Ok(Verdict::Started { .. })),
        "{verdict:?}"
    );
    let (_, verdict) = first(Course {
        first_words_lost: 3,
        ..accepted()
    });
    assert!(matches!(verdict, Ok(Verdict::NotSeen(_))), "{verdict:?}");
}

/// Seen on the emulated machine, which boots the same image again: the new boot answered before three probes of the
/// ended one had failed, and was taken for the image staying up.
#[test]
fn a_new_boot_of_the_image_at_the_same_address_is_not_the_boot_that_ended() {
    let unguarded = Stand::new(Course {
        petter: Petter::Unguarded,
        comes_again: true,
        ..accepted()
    });
    let why = second_start(&unguarded, &facts()).unwrap_err();
    assert!(why.contains("the image ended by its own window"), "{why}");
    let guarded = Stand::new(Course {
        comes_again: true,
        ..accepted()
    });
    second_start(&guarded, &facts()).unwrap();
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
    assert!(why.contains("not a fault of the phone"), "{why}");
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
fn an_unguarded_start_says_so_as_a_finding_in_the_petters_words() {
    let (_, verdict) = first(Course {
        petter: Petter::Unguarded,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(text.starts_with("started from memory"), "{text}");
    assert!(
        text.contains("FINDING: no watchdog guards the start, by the petter's word: no watchdog at /dev/watchdog0"),
        "{text}"
    );
}

#[test]
fn a_guarded_start_says_what_the_petter_does_and_no_more() {
    let (_, verdict) = first(accepted());
    let text = verdict.unwrap().text();
    assert!(
        text.contains(
            "the petter holds /dev/watchdog0 (driver qcom_wdt, 17c10000.watchdog) and pets it"
        ),
        "{text}"
    );
    assert!(!text.contains("FINDING"), "{text}");
}

#[test]
fn unguarded_the_second_start_renews_nothing_and_waits_for_the_window() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(
        why.contains("the image ended by its own window, as it must with nothing renewed; the lease was not tried"),
        "{why}"
    );
    assert!(
        why.contains("UNGUARDED: no watchdog at /dev/watchdog0"),
        "{why}"
    );
    assert!(why.contains("the watchdog's name or module"), "{why}");
    assert!(!why.contains("lapsed"), "{why}");
    assert_eq!(stand.state.borrow().holds, 0);
    assert!(stand.asked().is_empty(), "{:?}", stand.asked());
}

#[test]
fn a_watchdog_taken_on_a_later_beat_is_no_lost_renewal() {
    let stand = Stand::new(Course {
        petter: Petter::GuardedFrom(60),
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("later it said GUARDED"), "{why}");
    assert!(why.contains("this is no lost renewal"), "{why}");
    assert!(why.contains("why the watchdog was taken so late"), "{why}");
    assert!(!why.contains("lapsed"), "{why}");
    assert_eq!(stand.state.borrow().holds, 0);
    // taken before the hold is judged: the last word is GUARDED and the start runs its whole course
    let stand = Stand::new(Course {
        petter: Petter::GuardedFrom(3),
        ..accepted()
    });
    second_start(&stand, &facts()).unwrap();
}

#[test]
fn an_end_before_the_window_is_not_called_the_window() {
    // a panic at 160 s, which `panic=5` restarts: the petter never ends a boot sooner than its window
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        ends_at: Some(160),
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("sooner than its 180 s window"), "{why}");
}

#[test]
fn a_slow_log_reading_does_not_hide_an_image_that_outstayed_its_window() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        stays: true,
        ends_at: Some(222),
        slow_log_read: 14,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("a fault of the petter"), "{why}");
}

#[test]
fn what_was_found_stays_said_when_the_person_had_to_be_asked() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        old: Back::AfterThePerson,
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("the lease was not tried"), "{why}");
    assert!(why.contains("came only after you were asked"), "{why}");
}

#[test]
fn an_image_past_its_window_with_nothing_renewed_is_the_petters_fault() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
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
fn without_the_petters_line_nothing_is_guessed() {
    for (petter, said) in [
        (Petter::Silent, "holds neither of the petter's two lines"),
        (Petter::Unreadable, "the kernel log was not read"),
    ] {
        let stand = Stand::new(Course {
            petter,
            refuses_the_lease: true,
            ..accepted()
        });
        let why = second_start(&stand, &facts()).unwrap_err();
        assert!(why.contains("guards the start is not known"), "{why}");
        assert!(why.contains(said), "{why}");
        assert!(why.contains("neither is the cause"), "{why}");
        assert!(!why.contains("the lease lapsed while"), "{why}");
        // held past the window all the same: it passes, and that it is not known stays said
        let stand = Stand::new(Course {
            petter,
            ..accepted()
        });
        second_start(&stand, &facts()).unwrap();
        let kept = &stand.state.borrow().kept;
        assert!(kept.iter().any(|(name, text)| name == "second-verdict.txt"
            && text.contains("guards the start is not known")));
    }
}

#[test]
fn another_driver_than_the_declared_one_is_a_finding() {
    let (_, verdict) = first(Course {
        petter: Petter::Guarded("pm8916-wdt"),
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(
        text.contains("FINDING: the petter holds /dev/watchdog0"),
        "{text}"
    );
    assert!(text.contains("its driver is not \"qcom_wdt\""), "{text}");
}

#[test]
fn a_start_that_never_answered_still_has_the_petters_last_word() {
    let (_, verdict) = first(Course {
        image_answers: false,
        petter: Petter::Unguarded,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(
        text.contains("the petter's last word in them: UNGUARDED: no watchdog at /dev/watchdog0"),
        "{text}"
    );
    // the same where the old system has moved the words to its archive: this start's file is found by its mark, and
    // the earlier start's GUARDED beside it is not taken
    let (stand, verdict) = first(Course {
        moved_to_archive: true,
        petter: Petter::Unguarded,
        ..accepted()
    });
    verdict.unwrap();
    let kept = &stand.state.borrow().kept;
    let said = kept
        .iter()
        .find(|(name, text)| name == "said" && text.contains("hold its mark"))
        .map(|(_, text)| text.as_str())
        .unwrap();
    assert!(said.contains("last word in them: UNGUARDED"), "{said}");
}

#[test]
fn an_earlier_starts_word_in_the_archive_is_not_reported_as_this_ones() {
    let (stand, verdict) = first(Course {
        image_answers: false,
        petter: Petter::Silent,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(!text.contains("the petter's last word"), "{text}");
    let kept = &stand.state.borrow().kept;
    assert!(kept
        .iter()
        .any(|(name, words)| name == "first-last-words.txt" && words.contains("@kept ")));
}

#[test]
fn never_answered_and_moved_to_the_archive_no_word_is_taken_and_that_is_said() {
    let (_, verdict) = first(Course {
        image_answers: false,
        petter: Petter::Unguarded,
        moved_to_archive: true,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(!text.contains("the petter's last word"), "{text}");
    assert!(text.contains("no word of the petter is taken"), "{text}");
}

#[test]
fn an_older_oops_record_beside_the_console_does_not_give_its_word_for_this_start() {
    let (_, verdict) = first(Course {
        image_answers: false,
        petter: Petter::Unguarded,
        old_oops: true,
        ..accepted()
    });
    let text = verdict.unwrap().text();
    assert!(
        text.contains("the petter's last word in them: UNGUARDED"),
        "{text}"
    );
}

#[test]
fn the_pstore_script_gives_each_file_by_itself() {
    // run by the lab machine's own sh on folders made here: files without a last line end, one in a subfolder
    let at = std::env::temp_dir().join(format!("surya-pstore-{}", std::process::id()));
    let (now, kept) = (at.join("now"), at.join("kept"));
    std::fs::create_dir_all(&now).unwrap();
    std::fs::create_dir_all(kept.join("1")).unwrap();
    std::fs::write(now.join("console-ramoops-0"), "of this boot").unwrap();
    std::fs::write(now.join("dmesg-ramoops-0"), "an oops\n").unwrap();
    std::fs::write(kept.join("1/console-ramoops-0"), "earlier").unwrap();
    let mut sh = std::process::Command::new("sh");
    sh.arg("-s");
    let script = pstore_script(now.to_str().unwrap(), kept.to_str().unwrap());
    let said = crate::reach::run(sh, &script).unwrap();
    std::fs::remove_dir_all(&at).unwrap();
    assert!(said.ok, "{}", said.err);
    let files: Vec<(bool, &str, String)> = pstore_files(&said.out)
        .iter()
        .map(|f| {
            let name = f.name.rsplit('/').next().unwrap();
            (f.now, name, f.text.trim().to_string())
        })
        .collect();
    assert_eq!(
        files,
        [
            (true, "console-ramoops-0", "of this boot".into()),
            (true, "dmesg-ramoops-0", "an oops".into()),
            (false, "console-ramoops-0", "earlier".into()),
        ]
    );
}

#[test]
fn a_guarded_image_lost_before_its_window_is_not_called_a_lapsed_lease() {
    let stand = Stand::new(Course {
        ends_at: Some(100),
        ..accepted()
    });
    let why = second_start(&stand, &facts()).unwrap_err();
    assert!(why.contains("before its 180 s window"), "{why}");
    assert!(why.contains("not shown to be the lease's doing"), "{why}");
    assert!(!why.contains("the lease lapsed"), "{why}");
}

#[test]
fn the_captured_texts_are_read() {
    let is = identity(WHO_SAID).unwrap();
    // captured from the image as it was then named
    assert_eq!(is.name, "surya-small-nopetter");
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
    let not_started = Facts {
        image: "/x/boot-surya-small-petter-not-started.img".into(),
        ..facts()
    };
    assert!(not_started
        .image_is_declared(bytes)
        .unwrap_err()
        .contains("does not start the petter"));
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
