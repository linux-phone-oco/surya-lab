//! The start rehearsed without a phone: a stand-in [`Rig`] with a clock of its own, a stand-in petter and the
//! texts captured from `lpoco lab`, the ramdisk's shell and its kernel. Nothing here reaches a device.

use super::*;
use crate::to_fastboot::bring_to_fastboot;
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
const TOOL: &[u8] = b"restart2";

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
        restart2: "/x/restart2".into(),
        restart2_sha256: sha256_hex(TOOL),
        restart2_to: "/run/surya-restart2".into(),

        bootloader_wait: 60,
        back_wait: 240,
        pstore_now: "/sys/fs/pstore".into(),
        pstore_kept: "/var/lib/systemd/pstore".into(),
        battery_floor: 3700,
        keeper: "surya-keeper".into(),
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
    Never,
}

/// What restart2 does on the old system.
#[derive(Clone, Copy, PartialEq)]
enum Trip {
    Reaches,
    /// it reaches fastboot, and the call's words are lost
    OutputLost,
    /// the phone restarts into its old system
    OldAgain,
    /// the shutdown freezes, the fuse ends it, and the old system comes later
    Froze,
    /// the watchdog's program ends by itself: restart2 is not run
    Unlit,
    /// restart2 comes back: nothing restarted, the root read-only
    Returns,
    /// nothing answers afterwards
    /// nothing answers afterwards
    Gone,
    /// a check fails with the root writable
    OtherTool,
    /// a check fails with the root read-only
    NotStarted,
    /// the read-only remount is asked and not confirmed
    Unconfirmed,
    /// the call fails and nothing of the script ran
    SendFails,
}

/// How this rehearsal's phone behaves.

#[derive(Clone)]
struct Course {
    serials: Vec<&'static str>,
    product: &'static str,
    /// the bootloader refuses this start and every later one, counted from 1; none when 0
    refuses_from: u32,
    image_answers: bool,
    answers_as: &'static str,
    /// the petter takes no renewal: it was further ahead than lease_ahead
    refuses_the_lease: bool,
    /// the image does not restart when its lease lapses
    stays: bool,
    /// the restarted phone is the image once more, before it is the old system
    comes_again: bool,
    old: Back,
    /// the run begins with the phone on its old system
    begins_old: bool,
    trip: Trip,
    /// `voltage_now` of the old system's battery, microvolts
    old_voltage: &'static str,
    /// every restart lands in fastboot
    word_sticks: bool,
    /// `fastboot reboot` is taken and the phone stays
    reboot_ignored: bool,
    /// what the old system's pstore gives instead of the stand-in's
    pstore: Option<&'static str>,
    /// the plain restart is sent and nothing restarts
    plain_ignored: bool,
    /// the old system's battery call fails
    battery_unread: bool,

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
    voltage: Option<&'static str>,
    /// what `lpoco lab keeper status` says
    lease: &'static str,
    reboot_fails: bool,
    /// the lab machine cannot see the old system
    lab_blind: bool,
    /// `fastboot boot` fails on the way to the phone, which stays in fastboot
    transfer_fails: bool,
}

fn accepted() -> Course {
    Course {
        serials: vec![SURYA],
        product: "surya",
        refuses_from: 0,
        image_answers: true,
        answers_as: "surya-small",
        refuses_the_lease: false,
        stays: false,
        old: Back::Itself,
        begins_old: false,
        trip: Trip::Reaches,
        old_voltage: "4012000",
        word_sticks: false,
        reboot_ignored: false,
        pstore: None,
        plain_ignored: false,
        battery_unread: false,

        petter: Petter::Guarded("qcom_wdt"),
        dies_at_once: false,
        comes_back_to_fastboot: false,
        ends_at: None,
        slow_log_read: 0,
        moved_to_archive: false,
        old_oops: false,
        comes_again: false,
        battery: Some("yes"),
        voltage: Some("4200"),
        serialno: Some(SURYA),
        product_unknown: false,
        gone_at: None,
        first_words_lost: 0,
        lease: "kept by surya-keeper, renewed 0 min ago",
        reboot_fails: false,
        lab_blind: false,
        transfer_fails: false,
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
    reboots: u32,
    /// how often restart2 was sent to the old system
    sent: u32,
    plain_restarts: u32,
    old_boots: u32,
    /// when the kernel of the old system's latest boot began
    old_kernel_at: u64,
    read_only: bool,
    ran: bool,

    kept: Vec<(String, String)>,
}

struct Stand {
    course: Course,
    state: RefCell<State>,
}

impl Stand {
    fn new(course: Course) -> Stand {
        let course_begins_old = course.begins_old;
        Stand {
            course,

            state: RefCell::new(State {
                clock: 0,
                phone: if course_begins_old {
                    Phone::Old
                } else {
                    Phone::Fastboot
                },
                holding: false,
                image_ran: false,
                booted: 0,
                first_words_lost: 0,
                last_up: 0,
                came_again: false,
                holds: 0,
                reboots: 0,
                sent: 0,
                plain_restarts: 0,
                old_boots: 0,
                old_kernel_at: 0,
                read_only: false,
                ran: false,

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
                    if now >= old_at.saturating_add(20)
                        && self.course.comes_again
                        && !came_again =>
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
                    if self.course.word_sticks {
                        s.phone = Phone::Fastboot;
                    } else {
                        // a start takes about this long to answer
                        let began = *old_at - 20;
                        s.phone = Phone::Old;
                        s.old_boots += 1;
                        s.old_kernel_at = began;
                        s.read_only = false;
                    }
                }

                _ => {}
            }
            s.came_again |= comes;
            if let Some(up) = up_now {
                s.last_up = up;
            }
        }
    }

    fn booted(&self) -> u32 {
        self.state.borrow().booted
    }

    fn on_its_old_system(&self) -> bool {
        matches!(self.state.borrow().phone, Phone::Old)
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
            "battery-voltage" => self.course.voltage,
            other => return Err(format!("no variable {other}")),
        };
        match value {
            Some(value) => getvar_answer(true, value, value),
            None => getvar_answer(false, "", UNKNOWN_VARIABLE),
        }
    }
    fn boot(&self) -> Result<String, String> {
        let nth = self.state.borrow().booted + 1;
        if self.course.transfer_fails {
            return Ok(
                "did not start (fastboot said: FAILED (Write to device failed (No such device)))"
                    .into(),
            );
        }
        if self.course.refuses_from != 0 && nth >= self.course.refuses_from {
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
        s.came_again = false;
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
    fn tool(&self) -> Option<Vec<u8>> {
        Some(TOOL.to_vec())
    }
    fn old(&self, script: &str) -> Result<Said, String> {
        self.pass(2);
        let mut s = self.state.borrow_mut();
        if !matches!(s.phone, Phone::Old) {
            return Err("no route to host".into());
        }
        let boot = format!("@boot=boot-{}", s.old_boots);
        let lost = || Said {
            ok: false,
            out: String::new(),
            err: "timed out".into(),
        };
        let out = if script.contains("base64 -d") {
            s.sent += 1;
            match self.course.trip {
                Trip::Reaches | Trip::OutputLost => s.phone = Phone::Fastboot,
                Trip::OldAgain => {
                    s.phone = Phone::Restarting {
                        old_at: s.clock + 30,
                    }
                }
                Trip::Gone => s.phone = Phone::Restarting { old_at: u64::MAX },
                Trip::Froze => {
                    s.phone = Phone::Restarting {
                        old_at: s.clock + 90,
                    }
                }
                Trip::Returns | Trip::NotStarted | Trip::Unlit => {
                    s.read_only = true;
                    s.ran = self.course.trip != Trip::NotStarted;
                }
                Trip::Unconfirmed | Trip::OtherTool | Trip::SendFails => {}
            }
            let went =
                format!("{boot}\n@asked=read-only\n@ro=yes\n@reg=088f: 00\n@sent=restart2\n");
            match self.course.trip {
                Trip::OtherTool => format!(
                    "{boot}\n@stop=the tool on the phone has sha256 00, not the declared one\n"
                ),
                Trip::NotStarted => format!(
                    "{boot}\n@asked=read-only\n@ro=yes\n@reg=088f: 00\n@stop=systemd-run did not take the restart\n"
                ),
                Trip::Unconfirmed => format!(
                    "{boot}\n@asked=read-only\n@ro=no\n@stop=the root is not confirmed to be read-only\n"
                ),
                Trip::OutputLost | Trip::SendFails => return Ok(lost()),
                _ => went,
            }
        } else if script.starts_with("tr ") {
            "xiaomi,surya\nqcom,sm7150\n".to_string()
        } else if script.contains("@battery") {
            if self.course.battery_unread {
                return Ok(lost());
            }
            // no capture of surya's own exists (to_fastboot_tests.rs runs the script itself)
            format!("@battery=fg {} capacity 72\n", self.course.old_voltage)
        } else if script.contains("@ran") {
            let (ran, said) = match (s.ran, self.course.trip) {
                (true, Trip::Unlit) => (
                    "yes",
                    "the fuse was not lit (watchdog ended with 1), restart2 was not run: stand-in",
                ),
                (true, _) => (
                    "yes",
                    "restart2: reboot(RESTART2) returned: stand-in exit 1",
                ),
                (false, _) => ("no", ""),
            };
            let ro = if s.read_only { "yes" } else { "no" };
            let up = s.clock - s.old_kernel_at;
            format!("{boot}\n@up={up}.04\n@ran={ran}\n@said={said}\n@ro={ro}\n@reg=088f: 00\n")
        } else if script.contains("@boot=") {
            format!("{boot}\n")
        } else if script.trim() == facts().restart {
            s.plain_restarts += 1;
            if !self.course.plain_ignored {
                s.phone = Phone::Restarting {
                    old_at: s.clock + 40,
                };
            }
            String::new()
        } else if let Some(captured) = self.course.pstore {
            captured.to_string()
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

    fn reboot(&self) -> Result<String, String> {
        self.pass(1);
        let mut s = self.state.borrow_mut();
        s.reboots += 1;
        if self.course.reboot_fails {
            return Err("fastboot reboot said: FAILED".into());
        }
        assert!(
            matches!(s.phone, Phone::Fastboot),
            "restarted outside fastboot"
        );
        if !self.course.reboot_ignored {
            s.came_again = true;
            s.phone = Phone::Restarting {
                old_at: s.clock + 40,
            };
        }
        Ok("fcbd04b4 reboots to its active slot".into())
    }

    fn lease_status(&self) -> Result<String, String> {
        Ok(format!("{}\n", self.course.lease))
    }
    fn time(&self) -> String {
        format!("{} s", self.seconds())
    }
    fn can_see_old(&self) -> Result<(), String> {
        if self.course.lab_blind {
            return Err("sshpass is not on the path".into());
        }
        Ok(())
    }
}

fn first(course: Course) -> (Stand, Result<String, Ending>) {
    let stand = Stand::new(course);
    let ran = second(&stand);
    (stand, ran)
}

fn second(stand: &Stand) -> Result<String, Ending> {
    start_and_let_go(stand, &facts(), &mut Tale::default())
}

/// The report's words of a start, passed or not.
fn told(ran: Result<String, Ending>) -> String {
    ran.unwrap_or_else(|ended| ended.why)
}

/// The whole run, its parts in the entry file's order, and its end.
fn whole(course: Course) -> (Stand, Ending) {
    let stand = Stand::new(course);
    let f = facts();
    let mut tale = Tale::default();
    let done = bring_to_fastboot(&stand, &f, &mut tale)
        .and_then(|()| conditions(&stand, &f, &mut tale))
        .and_then(|()| start_and_let_go(&stand, &f, &mut tale));
    tale.found
        .push(done.map_or_else(|ended| ended, |passed| Ending::new(Letter::A, passed)));
    let end = end_of_run(&stand, &f, &mut tale);
    assert!(
        stand
            .state
            .borrow()
            .kept
            .iter()
            .any(|(name, text)| name == "outcome.txt" && *text == end.text()),
        "the outcome is not in the run's folder"
    );
    (stand, end)
}

#[test]
fn accepted_the_lease_is_tried_and_the_run_ends_on_a() {
    let (stand, end) = whole(accepted());
    assert_eq!(end.letter, Letter::A, "{}", end.why);
    assert_eq!(stand.booted(), 1);
    assert_eq!(stand.state.borrow().reboots, 0);
    assert_eq!(stand.state.borrow().sent, 0);
    assert!(stand.on_its_old_system());
    assert!(end.why.contains("the lease held the image"), "{}", end.why);
    assert!(
        end.why.contains("the petter holds /dev/watchdog0"),
        "{}",
        end.why
    );
}

#[test]
fn the_battery_is_judged_by_the_floor_and_by_the_bootloaders_no() {
    let judged = |battery, voltage| {
        let stand = Stand::new(Course {
            battery,
            voltage,
            ..accepted()
        });
        battery_allows(&stand, 3700)
    };
    for soc in ["no", " No "] {
        assert!(judged(Some(soc), Some("4300"))
            .unwrap_err()
            .contains("too low"));
    }
    for voltage in ["3699", "3699mV", " 100 "] {
        assert!(judged(Some("yes"), Some(voltage)).is_err(), "{voltage}");
    }
    // at the floor or above it, and what does not say a voltage, stops nothing
    for voltage in [
        Some("3700"),
        Some("4344"),
        Some("3892mV"),
        Some("3.9V"),
        Some(""),
        None,
    ] {
        for soc in [None, Some(""), Some("yes")] {
            judged(soc, voltage).unwrap();
        }
    }
    let read = judged(None, None).unwrap();
    assert!(read.contains("battery-voltage not measured"), "{read}");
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
    for name in ["product", "serialno", "battery-soc-ok", "battery-voltage"] {
        let stand = Stand::new(Course {
            gone_at: Some(name),
            ..accepted()
        });
        let why = phone_is_this(&stand, &facts())
            .and_then(|()| battery_allows(&stand, 3700).map(drop))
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
    verdict.unwrap();
    let (_, verdict) = first(Course {
        first_words_lost: 3,
        ..accepted()
    });
    assert_eq!(verdict.unwrap_err().letter, Letter::E);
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
    let why = second(&unguarded).unwrap_err().why;
    assert!(why.contains("the image ended by its own window"), "{why}");
    let guarded = Stand::new(Course {
        comes_again: true,
        ..accepted()
    });
    second(&guarded).unwrap();
}

#[test]
fn a_second_phone_in_fastboot_is_left_alone() {
    let (_, end) = whole(Course {
        serials: vec![WALLEYE, SURYA],
        ..accepted()
    });
    assert_eq!(end.letter, Letter::A, "{}", end.why);
}

#[test]
fn an_image_that_does_not_answer_is_not_seen_and_the_phone_still_comes_back() {
    let (_, verdict) = first(Course {
        image_answers: false,
        ..accepted()
    });
    let ended = verdict.unwrap_err();
    assert_eq!(ended.letter, Letter::E);
    let text = ended.why;
    assert!(
        text.starts_with("started but not seen: no answer"),
        "{text}"
    );
    assert!(text.contains("its kernel and init ran"), "{text}");
}

#[test]
fn another_image_answering_is_never_read_as_a_start() {
    let (_, verdict) = first(Course {
        answers_as: "postmarketOS",
        ..accepted()
    });
    assert_eq!(verdict.unwrap_err().letter, Letter::E);
}

#[test]
fn a_refused_renewal_is_a_lapsed_lease_and_not_the_phones_fault() {
    let (_, end) = whole(Course {
        refuses_the_lease: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::I);
    let why = end.why;
    assert!(
        why.contains("the lease lapsed while it was being renewed"),
        "{why}"
    );
    assert!(why.contains("not a fault of the phone"), "{why}");
}

#[test]
fn an_image_that_stays_after_its_lease_is_said_and_told_to_restart() {
    let (_, end) = whole(Course {
        stays: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::H);
    assert!(
        end.why.contains("does not restart by itself"),
        "{}",
        end.why
    );
}

#[test]
fn coming_back_to_fastboot_is_no_refusal_and_plans_no_write() {
    let (stand, end) = whole(Course {
        comes_back_to_fastboot: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::E);
    assert!(!end.why.contains("only `boot` is written"), "{}", end.why);
    // it was at its fastboot screen: it is sent to its old system
    assert_eq!(stand.state.borrow().reboots, 1);
    assert!(stand.on_its_old_system(), "{}", end.why);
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
        let ended = start_and_let_go(&stand, &facts, &mut Tale::default()).unwrap_err();

        assert_eq!(ended.letter, Letter::G);
        assert_eq!(stand.booted(), 0);
    }
}

#[test]
fn an_image_gone_sooner_than_its_lease_can_lapse_is_not_the_leases_doing() {
    let stand = Stand::new(Course {
        dies_at_once: true,
        ..accepted()
    });
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::I);
    assert!(
        ended.why.contains("sooner than the lease can lapse"),
        "{}",
        ended.why
    );
}

#[test]
fn the_kept_words_are_known_by_this_starts_mark() {
    let (stand, verdict) = first(accepted());
    verdict.unwrap();
    let kept = &stand.state.borrow().kept;
    let (_, words) = kept
        .iter()
        .find(|(name, _)| name == "last-words.txt")
        .unwrap();
    assert!(words.contains("surya-run 1"));
}

// ------ every letter, through the whole run and its end ------

#[test]
fn an_old_system_that_never_comes_back_is_f_and_nothing_more_is_sent() {
    let (stand, end) = whole(Course {
        old: Back::Never,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::F);
    assert!(
        end.why.contains("Last seen: the image answered"),
        "{}",
        end.why
    );
    assert!(end.why.contains("nothing more is sent"), "{}", end.why);
    assert_eq!(stand.state.borrow().reboots, 0);
    // as long as an image can live, and then as long as the old system may take
    assert!(stand.seconds() >= facts().lease.hard_limit + facts().back_wait);
    let kept = &stand.state.borrow().kept;
    assert!(kept
        .iter()
        .any(|(name, text)| name == "verdict.txt" && text.starts_with("started from memory")));
}

/// The run that begins on the old system, sent to fastboot by restart2.
fn from_the_old_system(trip: Trip) -> Course {
    Course {
        begins_old: true,
        trip,
        ..accepted()
    }
}

fn names(stand: &Stand) -> Vec<String> {
    let state = stand.state.borrow();
    state.kept.iter().map(|(name, _)| name.clone()).collect()
}

#[test]
fn from_its_old_system_restart2_brings_it_to_fastboot_and_the_lease_is_tried() {
    for trip in [Trip::Reaches, Trip::OutputLost] {
        let (stand, end) = whole(from_the_old_system(trip));
        assert_eq!(end.letter, Letter::A, "{}", end.why);
        assert_eq!(stand.booted(), 1);
        assert!(stand.on_its_old_system());
        assert!(
            end.why
                .contains("battery, as the old system says it: fg 4012000"),
            "{}",
            end.why
        );
        assert!(names(&stand).iter().any(|n| n == "to-fastboot.txt"));
    }
}

#[test]
fn a_low_battery_on_the_old_system_sends_nothing() {
    let (stand, end) = whole(Course {
        old_voltage: "3601000",
        ..from_the_old_system(Trip::Reaches)
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("too low"), "{}", end.why);
    assert_eq!(stand.state.borrow().sent, 0);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_phone_that_restarts_into_its_old_system_again_is_b_and_told_apart_by_its_boot_id() {
    let (stand, end) = whole(from_the_old_system(Trip::OldAgain));
    assert_eq!(end.letter, Letter::B, "{}", end.why);
    assert!(
        end.why.contains("came up as its old system again"),
        "{}",
        end.why
    );
    assert!(
        end.why
            .contains("PMIC 0x88f before 088f: 00, after 088f: 00"),
        "{}",
        end.why
    );
    assert_eq!(stand.booted(), 0);
    assert_eq!(stand.state.borrow().reboots, 0);
    assert_eq!(stand.state.borrow().plain_restarts, 0);
    assert!(names(&stand).iter().any(|n| n == "to-fastboot-after.txt"));
    assert!(stand.on_its_old_system());
}

#[test]
fn a_new_boot_is_read_by_when_its_kernel_began() {
    // soon after the send: before the fuse could bite
    let (_, end) = whole(from_the_old_system(Trip::OldAgain));
    assert!(
        end.why.contains("fits the bootloader not heeding the word"),
        "{}",
        end.why
    );
    // a frozen shutdown: later, waited for past bootloader_wait, and not read as nothing answering
    let (stand, end) = whole(from_the_old_system(Trip::Froze));
    assert_eq!(end.letter, Letter::B, "{}", end.why);
    assert!(
        end.why.contains("fits the fuse having ended it"),
        "{}",
        end.why
    );
    assert_eq!(stand.state.borrow().plain_restarts, 0);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_fuse_that_was_not_lit_is_g_and_restart2_was_not_run() {
    let (stand, end) = whole(from_the_old_system(Trip::Unlit));
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("restart2 was not run"), "{}", end.why);
    assert!(!end.why.contains("did not bring the phone"), "{}", end.why);
    assert_eq!(stand.state.borrow().plain_restarts, 1);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_restart2_that_came_back_is_b_and_the_read_only_system_is_restarted_plainly() {
    let (stand, end) = whole(from_the_old_system(Trip::Returns));
    assert_eq!(end.letter, Letter::B, "{}", end.why);
    assert!(
        end.why.contains("did not restart (the same boot id)"),
        "{}",
        end.why
    );
    assert!(end.why.contains("returned: stand-in exit 1"), "{}", end.why);
    assert!(end.why.contains("restarted plainly"), "{}", end.why);
    assert_eq!(stand.state.borrow().plain_restarts, 1);
    assert!(stand.on_its_old_system());
    assert!(!stand.state.borrow().read_only);
}

#[test]
fn a_check_that_fails_before_the_restart_is_g() {
    // the root still writable: nothing is restarted
    let (stand, end) = whole(from_the_old_system(Trip::OtherTool));
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("nothing was restarted"), "{}", end.why);
    assert_eq!(stand.state.borrow().plain_restarts, 0);
    assert!(stand.on_its_old_system());
    // the root read-only already: restarted plainly, and seen back
    let (stand, end) = whole(from_the_old_system(Trip::NotStarted));
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("restarted plainly"), "{}", end.why);
    assert_eq!(stand.state.borrow().plain_restarts, 1);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_call_that_ran_nothing_is_not_a_restart2_that_missed() {
    let (stand, end) = whole(from_the_old_system(Trip::SendFails));
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(
        end.why
            .contains("whether restart2 was started is not known"),
        "{}",
        end.why
    );
    assert_eq!(stand.state.borrow().plain_restarts, 0);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_remount_asked_and_not_confirmed_is_followed_by_a_plain_restart() {
    let (stand, end) = whole(from_the_old_system(Trip::Unconfirmed));
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(
        end.why.contains("restarted plainly (a new boot)"),
        "{}",
        end.why
    );
    assert_eq!(stand.state.borrow().plain_restarts, 1);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_plain_restart_that_does_not_take_is_not_called_a_restart() {
    let (_, end) = whole(Course {
        plain_ignored: true,
        ..from_the_old_system(Trip::NotStarted)
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("no new boot is seen"), "{}", end.why);
    assert!(
        !end.why.contains("so it was restarted plainly"),
        "{}",
        end.why
    );
}

#[test]
fn a_battery_that_could_not_be_read_sends_nothing() {
    let (stand, end) = whole(Course {
        battery_unread: true,
        ..from_the_old_system(Trip::Reaches)
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(end.why.contains("battery was not read"), "{}", end.why);
    assert_eq!(stand.state.borrow().sent, 0);
}

#[test]
fn another_restart2_on_the_lab_machine_is_not_sent() {
    let stand = Stand::new(from_the_old_system(Trip::Reaches));
    let other = Facts {
        restart2_sha256: sha256_hex(b"other"),
        ..facts()
    };
    let ended = bring_to_fastboot(&stand, &other, &mut Tale::default()).unwrap_err();
    assert_eq!(ended.letter, Letter::G);
    assert_eq!(stand.state.borrow().sent, 0);
}

#[test]
fn a_phone_not_seen_after_restart2_is_f() {
    let (stand, end) = whole(from_the_old_system(Trip::Gone));
    assert_eq!(end.letter, Letter::F, "{}", end.why);
    assert_eq!(stand.booted(), 0);
    assert_eq!(stand.state.borrow().reboots, 0);
}

#[test]
fn neither_in_fastboot_nor_on_its_old_system_nothing_is_sent() {
    let (stand, end) = whole(Course {
        serials: vec![],
        ..accepted()
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert_eq!(stand.state.borrow().sent, 0);
}

#[test]
fn a_word_that_sticks_is_said_plainly() {
    // the image's own restart lands in fastboot, and so does `fastboot reboot`
    let (stand, end) = whole(Course {
        word_sticks: true,
        ..from_the_old_system(Trip::Reaches)
    });
    assert_eq!(end.letter, Letter::I, "{}", end.why);
    assert!(end.why.contains("restart2's word may stick"), "{}", end.why);
    assert!(
        end.why
            .contains("told to restart and came back to fastboot"),
        "{}",
        end.why
    );
    assert_eq!(stand.state.borrow().reboots, 1);
    // and a phone that stays listed after `fastboot reboot`
    let (_, end) = whole(Course {
        reboot_ignored: true,
        refuses_from: 1,
        ..accepted()
    });
    assert!(end.why.contains("is still there after 30 s"), "{}", end.why);
}

#[test]
fn an_empty_pstore_is_said_and_the_images_log_is_on_the_lab_machine() {
    // captured from the run of 2026-12-23: research/surya-bare-root-first-boot/2026-12-23-first-run/README.md
    let empty = include_str!(
        "../../../research/surya-bare-root-first-boot/2026-12-23-first-run/first-last-words.txt"
    );
    assert!(pstore_files(empty).iter().all(|f| f.text.trim().is_empty()));
    let (stand, end) = whole(Course {
        pstore: Some(empty),
        ..accepted()
    });
    assert_eq!(end.letter, Letter::A, "{}", end.why);
    assert!(
        end.why
            .contains("no words are kept over this restart (seen empty on 2026-12-23)"),
        "{}",
        end.why
    );
    let kept = names(&stand);
    assert!(kept.iter().any(|n| n == "kernel-log.txt"), "{kept:?}");
    assert!(
        kept.iter().any(|n| n.starts_with("kernel-log-at-")),
        "{kept:?}"
    );
    // words that are there are said to be
    let (_, end) = whole(accepted());
    assert!(end.why.contains("kept this start's words"), "{}", end.why);
    // and where the start went wrong with the image still answering, its log is taken before it is restarted
    let (stand, end) = whole(Course {
        stays: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::H, "{}", end.why);
    assert!(names(&stand)
        .iter()
        .any(|n| n == "kernel-log-before-restart.txt"));
}

#[test]
fn a_refusal_is_d_and_the_phone_is_sent_to_its_old_system() {
    let (stand, end) = whole(Course {
        refuses_from: 1,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::D);
    assert!(
        end.why
            .contains("Failed to load/authenticate boot image: Load Error"),
        "{}",
        end.why
    );
    assert_eq!(stand.state.borrow().reboots, 1);
    assert!(stand.on_its_old_system());
    // and where the old system does not come after that restart either, it is f
    let (_, end) = whole(Course {
        refuses_from: 1,
        old: Back::Never,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::F, "{}", end.why);
}

#[test]
fn without_the_lease_nothing_is_started_and_nothing_is_sent() {
    for kept_by in ["free", "kept by walleye-keeper, renewed 1 min ago"] {
        let (stand, end) = whole(Course {
            lease: kept_by,
            ..accepted()
        });
        assert_eq!(end.letter, Letter::G);
        assert_eq!(stand.booted(), 0);
        assert_eq!(stand.state.borrow().reboots, 0);
        assert!(end.why.contains("nothing is sent"), "{}", end.why);
    }
}

#[test]
fn a_low_battery_is_g_and_the_phone_is_sent_home_to_charge() {
    for (soc, voltage) in [
        (Some("yes"), Some("3699")),
        (Some("no"), Some("4200")),
        (Some("no"), None),
    ] {
        let (stand, end) = whole(Course {
            battery: soc,
            voltage,
            ..accepted()
        });
        assert_eq!(end.letter, Letter::G, "{soc:?} {voltage:?}");
        assert_eq!(stand.booted(), 0);
        assert_eq!(stand.state.borrow().reboots, 1);
        assert!(stand.on_its_old_system(), "{}", end.why);
    }
}

#[test]
fn a_voltage_the_bootloader_does_not_say_stops_nothing_and_is_reported() {
    let (stand, end) = whole(Course {
        voltage: None,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::A, "{}", end.why);
    assert_eq!(stand.booted(), 1);
    assert!(
        end.why.contains("battery-voltage not measured"),
        "{}",
        end.why
    );
}

#[test]
fn a_phone_not_shown_to_be_surya_is_sent_nothing() {
    for course in [
        Course {
            product: "walleye",
            ..accepted()
        },
        Course {
            serials: vec![WALLEYE],
            ..accepted()
        },
    ] {
        let (stand, end) = whole(course);
        assert_eq!(end.letter, Letter::G, "{}", end.why);
        assert_eq!(stand.booted(), 0);
        assert_eq!(stand.state.borrow().reboots, 0);
    }
}

#[test]
fn a_transfer_that_failed_is_no_refusal_and_plans_no_write() {
    // no capture of this answer exists: lab-tools' `boot` writes the line with whatever fastboot said
    let said =
        "did not start (fastboot said: FAILED (Write to device failed (No such device)))\nafter: x";
    assert_eq!(boot_answer(said), BootAnswer::Nothing);
    let (stand, end) = whole(Course {
        transfer_fails: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert!(!end.why.contains("only `boot` is written"), "{}", end.why);
    assert_eq!(stand.booted(), 0);
    assert!(stand.on_its_old_system());
}

#[test]
fn a_phone_at_its_fastboot_screen_after_a_start_is_sent_home_and_its_words_read() {
    let (stand, end) = whole(Course {
        comes_back_to_fastboot: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::E);
    let kept = &stand.state.borrow().kept;
    assert!(
        kept.iter().any(|(name, _)| name == "last-words.txt"),
        "{}",
        end.why
    );
}

#[test]
fn a_lab_that_cannot_see_the_old_system_still_sends_the_phone_home_and_stays_g() {
    let (stand, end) = whole(Course {
        lab_blind: true,
        battery: Some("no"),
        old: Back::Never,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::G, "{}", end.why);
    assert_eq!(stand.state.borrow().reboots, 1);
    assert!(end.why.contains("was not looked for"), "{}", end.why);
}

#[test]
fn a_restart_that_fails_leaves_the_letter_and_says_where_the_phone_is() {
    let (_, end) = whole(Course {
        refuses_from: 1,
        reboot_fails: true,
        ..accepted()
    });
    assert_eq!(end.letter, Letter::D);
    assert!(
        end.why.contains("at its fastboot screen still"),
        "{}",
        end.why
    );
}

#[test]
fn a_run_cut_short_says_whether_anything_was_started() {
    let stand = Stand::new(accepted());
    let end = end_of_run(&stand, &facts(), &mut Tale::default());
    assert_eq!(end.letter, Letter::G);
    let stand = Stand::new(accepted());
    let mut tale = Tale::default();
    conditions(&stand, &facts(), &mut tale).unwrap();
    stand.boot().unwrap();
    tale.started_at = Some(stand.seconds());
    let end = end_of_run(&stand, &facts(), &mut tale);
    assert_eq!(end.letter, Letter::I, "{}", end.why);
    assert!(stand.on_its_old_system(), "{}", end.why);
}

#[test]
fn the_letters_are_decided_in_one_order_and_each_is_in_the_outcomes_last_lines() {
    use Letter::{A, B, C, D, E, F, G, H, I};
    let order = [F, H, D, G, E, I, C, B, A];
    for (at, first) in order.iter().enumerate() {
        let fit: Vec<Ending> = order[at..]
            .iter()
            .rev()
            .map(|l| Ending::new(*l, l.letter().to_string()))
            .collect();
        let decided = Ending::first(&fit).unwrap();
        assert_eq!(decided.letter, *first);
        let text = decided.text();
        let last: Vec<&str> = text.lines().rev().take(2).collect();
        assert!(
            last[1].starts_with(&format!("OUTCOME ({}): ", first.letter())),
            "{text}"
        );
        assert!(
            last[0].starts_with(&format!("NEXT ({}): ", first.letter())),
            "{text}"
        );
    }
    assert_eq!(Ending::first(&[]), None);
}

#[test]
fn an_unguarded_start_says_so_as_a_finding_in_the_petters_words() {
    let (_, verdict) = first(Course {
        petter: Petter::Unguarded,
        ..accepted()
    });
    let text = told(verdict);
    assert!(text.starts_with("started from memory"), "{text}");
    assert!(
        text.contains("FINDING: no watchdog guards the start, by the petter's word: no watchdog at /dev/watchdog0"),
        "{text}"
    );
}

#[test]
fn a_guarded_start_says_what_the_petter_does_and_no_more() {
    let (_, verdict) = first(accepted());
    let text = told(verdict);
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
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::C);
    let why = ended.why;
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
}

#[test]
fn a_watchdog_taken_on_a_later_beat_is_no_lost_renewal() {
    let stand = Stand::new(Course {
        petter: Petter::GuardedFrom(60),
        ..accepted()
    });
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::C);
    let why = ended.why;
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
    second(&stand).unwrap();
}

#[test]
fn an_end_before_the_window_is_not_called_the_window() {
    // a panic at 160 s, which `panic=5` restarts: the petter never ends a boot sooner than its window
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        ends_at: Some(160),
        ..accepted()
    });
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::I);
    assert!(
        ended.why.contains("sooner than its 180 s window"),
        "{}",
        ended.why
    );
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
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::H);
    assert!(ended.why.contains("a fault of the petter"), "{}", ended.why);
}

#[test]
fn what_was_found_stays_said_when_the_old_system_never_comes() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        old: Back::Never,
        ..accepted()
    });
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::F);
    assert!(
        ended.why.contains("the lease was not tried"),
        "{}",
        ended.why
    );
}

#[test]
fn an_image_past_its_window_with_nothing_renewed_is_the_petters_fault() {
    let stand = Stand::new(Course {
        petter: Petter::Unguarded,
        stays: true,
        ..accepted()
    });
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::H);
    assert!(ended.why.contains("a fault of the petter"), "{}", ended.why);
    assert_eq!(stand.state.borrow().holds, 0);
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
        let why = second(&stand).unwrap_err().why;
        assert!(why.contains("guards the start is not known"), "{why}");
        assert!(why.contains(said), "{why}");
        assert!(why.contains("neither is the cause"), "{why}");
        assert!(!why.contains("the lease lapsed while"), "{why}");
        // held past the window all the same: it passes, and that it is not known stays said
        let stand = Stand::new(Course {
            petter,
            ..accepted()
        });
        second(&stand).unwrap();
        let kept = &stand.state.borrow().kept;
        assert!(kept
            .iter()
            .any(|(name, text)| name == "verdict.txt"
                && text.contains("guards the start is not known")));
    }
}
#[test]
fn another_driver_than_the_declared_one_is_a_finding() {
    let (_, verdict) = first(Course {
        petter: Petter::Guarded("pm8916-wdt"),
        ..accepted()
    });
    let text = told(verdict);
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
    let text = told(verdict);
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
    told(verdict);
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
    let text = told(verdict);
    assert!(!text.contains("the petter's last word"), "{text}");
    let kept = &stand.state.borrow().kept;
    assert!(kept
        .iter()
        .any(|(name, words)| name == "last-words.txt" && words.contains("@kept ")));
}

#[test]
fn never_answered_and_moved_to_the_archive_no_word_is_taken_and_that_is_said() {
    let (_, verdict) = first(Course {
        image_answers: false,
        petter: Petter::Unguarded,
        moved_to_archive: true,
        ..accepted()
    });
    let text = told(verdict);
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
    let text = told(verdict);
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
    let ended = second(&stand).unwrap_err();
    assert_eq!(ended.letter, Letter::I);
    let why = ended.why;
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
