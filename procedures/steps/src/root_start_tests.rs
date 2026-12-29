//! The root's run rehearsed without a phone: a stand-in [`RootRig`] and the plan, dry run and composition captured
//! from the pack of 2026-12-23 (root 3a360b511ba6). The plan and dry run are image-install 0.9.0's, made 2026-12-29 of a
//! copy of that pack's folder (the copy's and the worktree's paths written as the pack's folder and the repository).

use super::*;
use crate::ending::{Ending, Letter as Shared};
use crate::health::tests::{one_more_fails, WRITTEN_ROOT};
use crate::keep::sha256_hex;
use crate::root_hang;
use crate::root_hour;
use crate::root_power_key;
use crate::root_rebind;
use crate::root_storage;
use crate::root_way_out;
use std::cell::RefCell;

const TOOL: &[u8] = b"restart2's bytes";

const PLAN: &str = include_str!("../tests/fixtures/root-start/install.toml");
const DRY_RUN: &str = include_str!("../tests/fixtures/root-start/dry-run.txt");
const COMPOSITION: &str = include_str!("../tests/fixtures/root-start/composition.txt");
// the sums the captured plan names
const BOOT: &str = "d0a78645d333dfdc75ed14049f39efd1a3f4b942998c4d6fa12692f16ba75d40";
const ROOT: &str = "aaa139092e1ed2e4e4183506eb64e691f085544f770fd3dd72726e25819a9bdf";
const IMAGE: &[u8] = b"ANDROID!";
// the petter's line word for word (lab-tools lease-petter/tests/klog.rs), as the kernel log and dmesg show it
const GUARDED: &str =
    "[    4.100000] lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog";
const UNGUARDED: &str = "[    4.000000] lpoco-lease-petter: UNGUARDED: no watchdog at /dev/watchdog0: there is no such device - no watchdog guards the boot and the lease is not read: it ends at the window unless a watchdog is taken first; asked again every beat";

fn facts() -> RootFacts {
    RootFacts {
        image_sha256: Some(BOOT.into()),
        root_sha256: ROOT.into(),
        lease_path: "/run/surya/lease".into(),
        reach: 115,
        period: 10,
        set: "3a360b511ba6".into(),
        hold: 3600,
        log_port: 9002,
        falls_back: false,
        own_reach: None,
        gaps: crate::health::declared_gaps().unwrap(),
        kept: SetSums::of(
            "composition of the kept set\n",
            "packages of the kept set\n",
        ),
    }
}

/// The start ids of the root started from memory and of the kept Debian that answers in its place.
const CANDIDATE_BOOT: &str = "00000000-0000-4000-8000-000000000001";
const KEPT_BOOT: &str = "00000000-0000-4000-8000-000000000002";
const PACKAGES: &str = "packages of the candidate\n";

/// What a root that is as it should be answers to [`questions`].
fn good_answers() -> String {
    format!(
        "@state=running\n@failed=\n@dev=\n@swaps=0\n@cmdline=panic=5\n@panic=5 1\n@keys=3\n@passwords=\n\
         @petter={GUARDED}\n@up=40\n@written=\n@clock={NOW}\n@whole\n"
    )
}

/// The question itself, run by `sh` over a folder in the shape of /sys/class/block.
#[test]
fn the_written_question_names_what_was_written_and_says_when_nothing_was_read() {
    let class = std::env::temp_dir().join(format!("surya-written-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&class);
    std::fs::create_dir_all(&class).unwrap();
    let answer = || {
        let out = std::process::Command::new("sh")
            .args(["-c", &written_question(class.to_str().unwrap())])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    assert_eq!(answer(), "@written=unread");
    let device = |name: &str, stat: &str| {
        std::fs::create_dir_all(class.join(name)).unwrap();
        std::fs::write(class.join(name).join("stat"), stat).unwrap();
    };
    // the memory's own disks are not the phone's
    device("ram0", "0 0 0 0 0 0 8 0 0 0 0 0 0 0\n");
    assert_eq!(answer(), "@written=unread");
    device("sda", "120 0 9600 40 0 0 0 0 0 60 40 0 0 0 0 0 0\n");
    assert_eq!(answer(), "@written=");
    device("sda7", "1 0 8 4 1 0 8 0 0 0 4 0 0 0 0 0 0\n");
    device("sdb", "1 0 8 4 0 0 0 0 0 0 4 0 0 16 0 0 0\n");
    device("sdc", "");
    assert_eq!(answer(), "@written=sda7:8/0 sdb:0/16 sdc:?/?");
    // a partition is named by its label
    std::fs::write(class.join("sda7/uevent"), "MAJOR=8\nPARTNAME=modemst1\n").unwrap();
    assert_eq!(answer(), "@written=modemst1:8/0 sdb:0/16 sdc:?/?");
    std::fs::remove_dir_all(class).unwrap();
}

/// The question itself, run by `sh` with a `systemctl` that shows what systemd does: a service that has not run or
/// is running has no exit moment; one that ended has, and its status.
#[test]
fn the_health_question_tells_an_ended_check_from_one_that_has_not() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("surya-health-status-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let answer = |exited: &str, status: &str| {
        let stub = dir.join("systemctl");
        let script = format!(
            "#!/bin/sh\ncase \"$*\" in *Timestamp*) echo {exited} ;; *ExecMainStatus*) echo {status} ;; esac\n"
        );
        std::fs::write(&stub, script).unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
        let out = std::process::Command::new("sh")
            .args(["-c", HEALTH_STATUS])
            .env("PATH", path)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    assert_eq!(answer("0", "0"), "@health=");
    assert_eq!(answer("''", "0"), "@health=");
    assert_eq!(answer("134000000", "0"), "@health=0");
    assert_eq!(answer("134000000", "1"), "@health=1");
    std::fs::remove_dir_all(dir).unwrap();
}

/// The stand-in lab machine's time of day.
const NOW: u64 = 1_798_000_000;

#[test]
fn the_root_is_given_the_lab_machines_time_before_it_is_asked() {
    assert!(set_clock(NOW).contains("date -u -s @1798000000 "));
    // sent, and before the first thing the root is asked
    let (_, stand) = run(good());
    let asked = stand.asked.borrow();
    let first = &asked[0];
    let set = first.find(&set_clock(NOW)).expect("the clock is set");
    assert!(set < first.find("@state=").unwrap(), "{first}");
    let epoch = good_answers().replace(&format!("@clock={NOW}"), "@clock=1776108000");
    let (letter, stand) = run(Course {
        answers: Ok(epoch),
        ..good()
    });
    assert_eq!(letter, Letter::N);
    assert!(stand
        .kept
        .borrow()
        .iter()
        .any(|k| k.contains("clock was not set")));
    // what it was moved by is in the outcome, beside the lab machine's time
    let (_, stand) = run(Course {
        answers: Ok(format!("@clockwas=1776108000\n{}", good_answers())),
        ..good()
    });
    assert!(stand
        .kept
        .borrow()
        .iter()
        .any(|k| { k.starts_with("outcome.txt: ") && k.contains("moved by 21892000 s") }));
    let unsaid = good_answers().replace(&format!("@clock={NOW}\n"), "");
    assert_eq!(
        ends_on(Course {
            answers: Ok(unsaid),
            ..good()
        }),
        Letter::N
    );
}

#[test]
fn a_block_device_written_to_is_named_and_ends_the_run_on_n() {
    let wrote = good_answers().replace("@written=", "@written=sda7:8/0 ");
    assert!(judge(&wrote).unwrap()[0].contains("sda7:8/0"));
    // written only after the root was read: the health check, say
    let (letter, stand) = run(Course {
        written: "@written=sde:1/0 \n",
        ..good()
    });
    assert_eq!(letter, Letter::N);
    assert!(stand.calls.borrow().contains(&"restart2"));
    // the outcome itself names the device
    assert!(stand
        .kept
        .borrow()
        .iter()
        .any(|k| k.starts_with("outcome.txt: ") && k.contains("sde:1/0")));
    // no answer is not a clean one
    assert_eq!(
        ends_on(Course {
            written: "",
            ..good()
        }),
        Letter::N
    );
}

/// The root's composition once it carries the health check: the captured one and that part's line.
fn with_health() -> String {
    format!("{COMPOSITION}part {HEALTH_PART} unproven\n")
}

fn held() -> Held {
    Held {
        image: Ok(IMAGE.to_vec()),
        init: Ok("mkdir -p /run/handover\npetter --root /mm".into()),
        root_sha256: Ok(ROOT.into()),
        composition: Ok(with_health()),
        packages: Ok(PACKAGES.into()),
        plan: Ok(PLAN.into()),
        dry_run: Ok(DRY_RUN.into()),
    }
}

/// The same files of a root that composes the restart word.
fn held_with_the_word() -> Held {
    Held {
        composition: Ok(format!(
            "{}part boot/restart-word unproven\n",
            with_health()
        )),
        ..held_for_the_stand_in()
    }
}

/// The root that carries restart2 goes out by its own: ours is not put into it, and the run says which it was.
#[test]
fn a_root_with_the_word_goes_out_by_its_own_restart2_and_the_run_says_so() {
    let (letter, stand) = run(Course {
        held: held_with_the_word,
        ..good()
    });
    assert_eq!(letter, Letter::A, "{}", outcome(&stand));
    let calls = stand.calls.borrow();
    assert!(calls.contains(&"own restart2") && !calls.contains(&"restart2"));
    let said = outcome(&stand);
    assert!(said.contains("the root's own /usr/bin/restart2"), "{said}");
    let (_, stand) = run(good());
    let said = outcome(&stand);
    assert!(
        said.contains("the released restart2 put into /run"),
        "{said}"
    );
}

/// A root whose own restart2 does not run, or leaves it up, is said to have failed: ours is not sent after it.
#[test]
fn a_roots_own_restart2_that_fails_is_said_and_not_hidden_behind_ours() {
    for (word, old, letter) in [
        (
            "@stop=the root's own /usr/bin/restart2 is missing or does not run: \n",
            None,
            Letter::P,
        ),
        (SENT_SAID, Some(Reached::Kept), Letter::O),
        (SENT_SAID, Some(Reached::Nothing), Letter::P),
    ] {
        let (is, stand) = run(Course {
            held: held_with_the_word,
            word,
            old,
            ..good()
        });
        let said = outcome(&stand);
        assert_eq!(is, letter, "{said}");
        assert!(said.contains("the root's own /usr/bin/restart2"), "{said}");
        assert!(!stand.calls.borrow().contains(&"restart2"), "{said}");
    }
    // a phone that goes silent after the word: the outcome names the tool it was given by
    let (_, stand) = run(Course {
        held: held_with_the_word,
        word: SENT_SAID,
        old: Some(Reached::Nothing),
        root_answers: false,
        ..good()
    });
    let said = outcome(&stand);
    assert!(said.contains("the root's own /usr/bin/restart2"), "{said}");
}

const SENT_SAID: &str = "@sent=restart2 --command bootloader\n";

fn image_facts() -> RootFacts {
    RootFacts {
        image_sha256: Some(sha256_hex(IMAGE)),
        ..facts()
    }
}

/// The captured plan names the real second image: the same plan naming the stand-in's bytes.
fn held_for_the_stand_in() -> Held {
    let sum = sha256_hex(IMAGE);
    Held {
        plan: Ok(PLAN.replace(BOOT, &sum)),
        ..held()
    }
}

#[test]
fn the_captured_plan_and_dry_run_are_allowed() {
    check_plan(&facts(), BOOT, PLAN, DRY_RUN).unwrap();
}

#[test]
fn a_plan_that_writes_takes_the_root_away_or_names_other_images_is_refused() {
    let refused = |plan: &str, dry: &str| check_plan(&facts(), BOOT, plan, dry).unwrap_err();
    let wrote = format!("{DRY_RUN}fastboot -s $XIAOMI_SURYA_SERIAL flash boot x.img\n");
    assert!(refused(PLAN, &wrote).contains("write"));
    let other = format!("{DRY_RUN}fastboot -s FA81N1A00790 boot x.img\n");
    assert!(refused(PLAN, &other).contains("not ours"));
    // a second call in a line is held to the same: another phone's, or a call that changes something
    for second in ["FA81N1A00790 getvar x", "$XIAOMI_SURYA_SERIAL set_x y"] {
        let line = format!(
            "{DRY_RUN}`fastboot -s $XIAOMI_SURYA_SERIAL getvar x`, then `fastboot -s {second}`\n"
        );
        assert!(refused(PLAN, &line).contains("not ours"), "{second}");
    }
    let away = PLAN.replace("[install]\n", "[install]\nafter = \"way-back\"\n");
    assert!(refused(&away, DRY_RUN).contains("stay"));
    assert!(refused(&PLAN.replace(BOOT, "0"), DRY_RUN).contains("second image"));
    assert!(refused(&PLAN.replace(ROOT, "0"), DRY_RUN).contains("root.tar.gz"));
    let slot = format!("{PLAN}\n[[install.slot_step]]\ndo = \"write\"\n");
    assert!(refused(&slot, DRY_RUN).contains("write to the phone"));
}

#[test]
fn a_root_without_the_health_check_is_a_trial_and_no_phone_is_given_it() {
    let trial = Held {
        composition: Ok(COMPOSITION.into()),
        ..held_for_the_stand_in()
    };
    let why = files_may_be_started(&image_facts(), trial).unwrap_err();
    assert!(why.starts_with("a trial root"), "{why}");
    files_may_be_started(&image_facts(), held_for_the_stand_in()).unwrap();
}

#[test]
fn an_image_that_cannot_hand_over_or_is_not_declared_is_not_started() {
    let without = Held {
        init: Ok("petter --root /mm".into()),
        ..held_for_the_stand_in()
    };
    assert!(files_may_be_started(&image_facts(), without)
        .unwrap_err()
        .contains("hand-over"));
    let none = RootFacts {
        image_sha256: None,
        ..image_facts()
    };
    assert!(files_may_be_started(&none, held_for_the_stand_in())
        .unwrap_err()
        .contains("not declared"));
}

#[test]
fn the_lease_outlives_the_longest_question() {
    let reach = facts().reach;
    assert!(QUESTION_S < reach);
    // the root's own wait is the shorter
    const { assert!(SETTLE_S < QUESTION_S) };
    let asked = leased(&facts(), "true");
    assert!(asked.contains("+ 115 )) > /run/surya/lease"), "{asked}");
}

#[test]
fn what_is_not_as_it_should_be_is_said_line_by_line() {
    assert_eq!(judge(&good_answers()), Some(vec![]));
    let bad = good_answers()
        .replace("@failed=", "@failed=x.service")
        .replace("@dev=", "@dev=/dev/sda1")
        .replace("@swaps=0", "@swaps=1");
    assert_eq!(judge(&bad).map(|w| w.len()), Some(3));
    assert_eq!(judge(&good_answers().replace("@whole\n", "")), None);
}

/// How the stand-in's run goes.
#[derive(Clone)]
struct Course {
    held: fn() -> Held,
    facts: fn() -> RootFacts,
    to_fastboot: Option<Shared>,
    conditions: Option<Shared>,
    in_fastboot: bool,
    install: (bool, &'static str, &'static str),
    answers: Result<String, String>,
    /// what is reached after the last restart asked; none: what the word or a plain restart brings
    old: Option<Reached>,
    /// whether the root still answers where neither comes
    root_answers: bool,
    /// what the root says to the script that runs restart2
    word: &'static str,
    /// whether the phone in fastboot is shown to be surya
    product: Result<(), &'static str>,
    /// the released restart2, or why it is not the declared one
    tool: Result<&'static [u8], &'static str>,
    /// seconds after restart2 at which the run is
    now: u64,
    /// what the health check ends with; empty: it has not ended
    health: &'static str,
    /// seconds the old system takes to be seen after the restart was asked, and its uptime then
    back_after: u64,
    old_uptime: Result<u64, &'static str>,
    /// what the root answers to the last question on the storage
    written: &'static str,
    /// what follows the health check: the entry file's --stage
    then: Then,
    /// what a password login comes to
    login: (bool, &'static str),
    /// the root shows a younger uptime under the hold
    restarts_under_the_hold: bool,
    /// the lab machine's journal shows the cable's address lost
    cable_lost: bool,
    /// the phone does not answer the cable's judge at the hold's end
    cable_silent: bool,
    /// the phone's lease is no longer the run's, under the hold
    keeper_lost: bool,
    /// how a hung restart goes (`Then::Hang`)
    hung: Hung,
    /// the bind at which the kernel faults, after which the root answers no more (`Then::Rebind`)
    faults_at: Option<u64>,
    /// the run's root is gone and the kept Debian on the storage answers at the same address with the same key: from
    /// which question on (the first is 1); none: the root started from memory answers
    kept_base_from: Option<usize>,
    /// what the root answers before the power key is pressed, and after (`Then::PowerKey`)
    power_key: (&'static str, &'static str),
}

/// A root whose logind holds the part's two words and has opened the key's node: busctl's words and logind's line.
const KEY_HELD: &str = "/sys/class/input/event0/device/name:pm8941_pwrkey\n@short=s \"ignore\"\n\
    @long=s \"poweroff\"\nWatching system buttons on /dev/input/event0 (pm8941_pwrkey)\n";
const KEY_SEEN: &str = "@pressed\nPower key pressed short.\n@state=running\n";

#[derive(Clone, Copy, PartialEq)]
enum Then {
    Restart,
    Hour,
    /// the look at the storage, then the word
    Storage,
    Lapse,
    /// D's lapse of a root that writes its own lease
    Unwell,
    /// with the part, or the control without it
    Hang(bool),
    /// the control, or the repaired kernel
    Rebind(bool),
    /// the short press of the power key, then the word
    PowerKey,
}

const REFUSED: &str = "root@172.16.44.1: Permission denied (publickey).";

fn good() -> Course {
    Course {
        held: held_for_the_stand_in,
        facts: image_facts,
        to_fastboot: None,
        conditions: None,
        in_fastboot: false,
        install: (true, "the run is done", GUARDED),
        answers: Ok(good_answers()),
        old: None,
        power_key: (KEY_HELD, KEY_SEEN),
        root_answers: true,
        word: "@sent=restart2 --command bootloader\n",
        product: Ok(()),
        tool: Ok(TOOL),
        now: 200,
        health: "0",
        back_after: 60,
        old_uptime: Ok(20),
        written: "@written=\n",
        then: Then::Restart,
        login: (false, REFUSED),
        restarts_under_the_hold: false,
        cable_lost: false,
        cable_silent: false,
        keeper_lost: false,
        hung: BITTEN,
        faults_at: None,
        kept_base_from: None,
    }
}

struct Stand {
    course: Course,
    /// the binds made so far
    binds: std::cell::Cell<u64>,
    /// what the run has paused, added to the clock
    waited: std::cell::Cell<u64>,
    /// `waited` when the root was told to restart
    restarted_at: std::cell::Cell<Option<u64>>,
    calls: RefCell<Vec<&'static str>>,
    kept: RefCell<Vec<String>>,
    /// every script asked of the root, as it was sent
    asked: RefCell<Vec<String>>,
    /// how many questions have come to the address
    questions: std::cell::Cell<usize>,
    /// the clock at each question that wrote the lease
    wrote: RefCell<Vec<u64>>,
}

impl Stand {
    fn call(&self, what: &'static str) {
        self.calls.borrow_mut().push(what);
    }
}

impl RootRig for Stand {
    fn seconds(&self) -> u64 {
        self.course.now + self.waited.get()
    }
    fn pause(&self, seconds: u64) {
        self.waited.set(self.waited.get() + seconds);
    }
    fn time_of_day(&self) -> u64 {
        NOW
    }
    fn say(&self, _: &str) {}
    fn keep(&self, name: &str, text: &str) {
        // the run's folder writes a file once (keep.rs `put`): a second write of one name is lost there
        let again = format!("{name}: ");
        assert!(
            !self.kept.borrow().iter().any(|k| k.starts_with(&again)),
            "{name} kept twice"
        );
        self.kept.borrow_mut().push(format!("{name}: {text}"));
    }
    fn add(&self, name: &str, text: &str) {
        let start = format!("{name}: ");
        let mut kept = self.kept.borrow_mut();
        match kept.iter_mut().find(|k| k.starts_with(&start)) {
            Some(file) => file.push_str(text),
            None => kept.push(format!("{start}{text}")),
        }
    }
    fn renew_keeper(&self) -> Result<(), String> {
        self.call("renew");
        if self.course.keeper_lost && self.waited.get() > 100 {
            return Err("kept by another".into());
        }
        Ok(())
    }
    fn held(&self) -> Held {
        (self.course.held)()
    }
    fn to_fastboot(&self, _: &mut Tale) -> Result<(), Ending> {
        self.call("to_fastboot");
        self.course
            .to_fastboot
            .map_or(Ok(()), |l| Err(Ending::new(l, "no fastboot")))
    }
    fn conditions(&self, _: &mut Tale) -> Result<(), Ending> {
        self.call("conditions");
        self.course
            .conditions
            .map_or(Ok(()), |l| Err(Ending::new(l, "not met")))
    }
    fn install(&self) -> Installed {
        self.call("install");
        let (ok, output, kernel_log) = self.course.install;
        Installed {
            ok,
            output: output.into(),
            kernel_log: kernel_log.into(),
        }
    }
    fn in_fastboot(&self) -> bool {
        self.course.in_fastboot
    }
    fn phone_is_this(&self) -> Result<(), String> {
        self.course.product.map_err(String::from)
    }
    fn restart2(&self) -> Result<Vec<u8>, String> {
        self.course.tool.map(<[u8]>::to_vec).map_err(String::from)
    }
    fn ask(&self, script: &str) -> Result<Said, String> {
        let nth = self.questions.get() + 1;
        self.questions.set(nth);
        let lost = self.course.kept_base_from.is_some_and(|from| nth >= from);
        let now_answering = if lost { KEPT_BOOT } else { CANDIDATE_BOOT };
        if script == crate::speaks::QUESTION {
            let held = (self.course.held)();
            let (root, ext4, set) = if lost {
                ("overlay", "userdata ", (self.course.facts)().kept)
            } else {
                let set = SetSums::of(
                    held.composition.as_deref().unwrap_or_default(),
                    held.packages.as_deref().unwrap_or_default(),
                );
                ("tmpfs", "", set)
            };
            return Ok(Said {
                ok: true,
                out: format!(
                    "@boot={now_answering}\n@root={root}\n@ext4={ext4}\n@composition={}\n@packages={}\n@whole\n",
                    set.composition, set.packages
                ),
                err: String::new(),
            });
        }
        // every other script is for one start of the phone and no other: its guard refuses the rest
        let (guard, script) = script
            .split_once('\n')
            .filter(|(line, _)| line.starts_with("b=$(cat /proc/sys/kernel/random/boot_id)"))
            .unwrap_or_else(|| panic!("a script without its guard: {script}"));
        if !guard.contains(&format!("'{now_answering}'")) {
            return Ok(Said {
                ok: false,
                out: String::new(),
                err: "another system answers: nothing was run on it".into(),
            });
        }
        // the cable's judge asks its bare question: only whether the phone answers
        if script.ends_with(crate::root_hour::ANSWERS) && self.course.cable_silent {
            return Ok(Said {
                ok: false,
                out: String::new(),
                err: "ssh: connect to host: No route to host".into(),
            });
        }
        if (self.course.facts)().own_reach.is_none() {
            assert!(script.contains("/run/surya/lease"), "no lease: {script}");
            self.wrote.borrow_mut().push(self.seconds());
        } else {
            assert!(
                !script.contains("> /run/surya/lease"),
                "the run wrote the lease of a root that writes its own: {script}"
            );
        }
        let said = |out: String| Said {
            ok: true,
            out,
            err: String::new(),
        };
        if self.faulted() {
            return Err("timed out".into());
        }
        if script.contains("exec /usr/bin/restart2 --command bootloader") {
            self.call("own restart2");
            self.asked.borrow_mut().push(script.to_string());
            return Ok(said(self.course.word.into()));
        }
        if script.contains("> /run/surya/restart2 <<") {
            self.call("restart2");
            self.asked.borrow_mut().push(script.to_string());
            return Ok(said(self.course.word.into()));
        }
        if script.contains("restart2.said 2>&1") && !script.contains("base64") {
            return Ok(said("restart2: it came back\n".into()));
        }
        if script.contains("grep -H . /sys/class/input") {
            return Ok(said(self.course.power_key.0.into()));
        }
        if script.contains("mask --runtime --quiet poweroff.target") {
            self.call("press");
            return Ok(said(self.course.power_key.1.into()));
        }
        if script.contains("storage-look.sh <<") {
            self.call("storage look");
            return Ok(said("@look=on\n".into()));
        }
        if script.contains("grep -qx @done") {
            return Ok(said("@ended\n".into()));
        }
        if script.contains("cat /run/surya/storage.txt") {
            return Ok(said(
                "@life_time_estimation_a=0x01\n@e2fsck-exit=4\n@done\n".into(),
            ));
        }
        if script.contains("@load=on") {
            self.call("load");
            return Ok(said("@load=on\n".into()));
        }
        if script.contains("systemctl stop surya-rebind-load") {
            self.call("load off");
            return Ok(said(String::new()));
        }
        if script.contains("@binds=") {
            // 100 binds a batch, which takes as long as the script says
            let lasts = script
                .split_once("stop=$(( $(cut -d. -f1 /proc/uptime) + ")
                .and_then(|(_, after)| after.split_once(" ))\nwhile"))
                .and_then(|(seconds, _)| seconds.parse().ok())
                .expect("a batch that says how long it takes");
            self.binds.set(self.binds.get() + 100);
            self.pause(lasts);
            if self.faulted() {
                return Err("timed out".into());
            }
            let (binds, up) = (self.binds.get(), self.seconds());
            return Ok(said(format!(
                "@binds={binds}\n@stopped=\n@uptime={up}\n@hot=60000\n"
            )));
        }
        // the check is the root's own timer's: the run only asks whether it has ended. It starts one of its own only
        // at the end of the hold
        assert!(
            !script.contains("lpoco-health run")
                && (!script.contains("systemctl start") || script.contains("@was=")),
            "a second check beside the timer's: {script}"
        );
        if script.contains("@was=") {
            self.call("check again");
            return Ok(said("@was=134000000\n".into()));
        }
        if script.contains("@end=") {
            return Ok(said(format!(
                "@end=3700000000\n@health={}\n",
                self.course.health
            )));
        }
        if script.contains("@battery=") {
            let restarted = self.course.restarts_under_the_hold && self.waited.get() > 100;
            let up = if restarted { 5 } else { self.seconds() };
            return Ok(said(format!(
                "@up={up}\n@mem=900000 kB\n@temp=\n@battery=\n"
            )));
        }
        if script.contains("--unit=surya-unwell") {
            self.call("unwell");
            return Ok(said("@unwell\n".into()));
        }
        // a renewal alone
        if script.is_empty() || (script.ends_with('\n') && script.lines().count() == 1) {
            return Ok(said(String::new()));
        }
        if script.contains("@health=") {
            self.call("health");
            return Ok(said(format!("@health={}\n", self.course.health)));
        }
        if script.contains("lpoco-health latest") {
            return Ok(said(if self.course.health == "0" {
                WRITTEN_ROOT.into()
            } else {
                one_more_fails()
            }));
        }
        self.asked.borrow_mut().push(script.to_string());
        if script.contains("@hook=ready") {
            self.call("hook");
            let put = self.course.hung.put;
            return Ok(said(if put { "@hook=ready\n" } else { "" }.into()));
        }
        if script.contains("@written=") && !script.contains("@whole") {
            return Ok(said(self.course.written.into()));
        }
        if script.contains("reboot") {
            self.restarted_at.set(Some(self.waited.get()));
            self.call("reboot");
        } else {
            self.call("ask");
        }
        self.course.answers.clone().map(said)
    }
    fn password_login(&self, user: &str) -> Result<(bool, String), String> {
        self.call("password");
        let (let_in, said) = self.course.login;
        Ok((let_in, said.replace("root", user)))
    }
    fn await_base(&self, _: &mut Tale) -> Reached {
        self.call("await_base");
        self.waited.set(self.waited.get() + self.course.back_after);
        self.course.old.unwrap_or(
            if self.calls.borrow().iter().any(|c| c.ends_with("restart2")) {
                Reached::Fastboot
            } else {
                Reached::Kept
            },
        )
    }
    fn kept_uptime(&self) -> Result<u64, String> {
        self.course.old_uptime.map_err(String::from)
    }
    fn nothing_answers(&self, _: &Tale) -> Ending {
        Ending::new(Shared::F, "nothing answers")
    }
    fn leave(&self, _: &mut Tale) -> String {
        self.call("leave");
        "on its old system".into()
    }
    fn keep_the_logs(&self) {
        self.call("logs");
    }
    fn proven_hour(&self) -> Option<(String, String)> {
        let held = include_str!("../tests/fixtures/held-hour.cap");
        Some(("2026-12-24-18".into(), held.into()))
    }

    fn cable(&self) -> Result<crate::cable::Cable, String> {
        // NetworkManager's own lines: the lease given an hour and a minute ago, and the loss where the course says so
        let first = NOW - 3660;
        let line = |at: u64, state: &str| {
            format!("x NetworkManager[1]: <info>  [{at}.0001] dhcp4 (usb): state changed {state}\n")
        };
        let mut journal = line(first, "new lease, address=172.16.44.2");
        if self.course.cable_lost {
            // after the hold began, which this stand-in's one time of day puts at NOW
            journal += &line(NOW + 1, "no lease");
        }
        Ok(crate::cable::Cable {
            journal,
            phone: "172.16.44.1".into(),
            interface: "usb".into(),
            own: "172.16.44.2".into(),
        })
    }
    // the hung shutdown's stages are judged by their own tests (root_hung_tests.rs), which need no course here
    fn hung_module(&self) -> Result<crate::root_hung::Module, String> {
        Err("this stand-in has no module".into())
    }
    fn kept_runs(&self) -> Result<Vec<crate::root_hung::KeptRun>, String> {
        Ok(Vec::new())
    }
    fn ask_kept(&self, _: &str) -> Result<Said, String> {
        Err("this stand-in's kept Debian is not asked".into())
    }
    fn hook_log(&self) -> String {
        let hung = &self.course.hung;
        let Some(since) = self.since_the_hook_began() else {
            return String::new();
        };
        let mut log = format!(
            "surya-hang: the hook begins and sleeps 60 s\n{}\n",
            hung.systemd
        );
        if hung.over_after.is_some_and(|after| since >= after) {
            log.push_str("surya-hang: the sleep is over: the restart goes on\n");
        }
        log
    }
    fn kernel_log(&self) -> String {
        match self.course.faults_at.filter(|_| self.faulted()) {
            Some(at) => format!(
                "surya-rebind: bind {at}.\nInternal error: Oops\npc : nt36xxx_download_firmware+0x684/0xac0\n"
            ),
            None => format!("surya-rebind: bind {}.\n", self.binds.get()),
        }
    }
    fn answers(&self) -> bool {
        self.course.root_answers
            && self
                .since_the_hook_began()
                .is_none_or(|since| since < self.course.hung.gone_after)
    }
}

/// Seconds from `reboot` to the hook's first line in the stand-in.
const HOOK_AFTER_S: u64 = 8;

impl Stand {
    fn faulted(&self) -> bool {
        self.course
            .faults_at
            .is_some_and(|at| self.binds.get() >= at)
    }
    fn since_the_hook_began(&self) -> Option<u64> {
        let since = self.waited.get().checked_sub(self.restarted_at.get()?)?;
        since.checked_sub(HOOK_AFTER_S)
    }
}

/// A hung restart as the stand-in's root goes through it.
#[derive(Clone, Copy)]
struct Hung {
    /// whether the hook could be put into the root
    put: bool,
    /// systemd-shutdown's line about the watchdog
    systemd: &'static str,
    /// seconds after the hook began at which its sleep is over; none: it is never said
    over_after: Option<u64>,
    /// seconds after the hook began at which nothing answers any more
    gone_after: u64,
}

// systemd-shutdown's words as the hook's sender carried them from surya's root in a virtual machine, with the part's
// drop-in and without it (research surya-hung-restart-vm)
const SAID_TOOK: &str = include_str!("../tests/fixtures/hung-restart-part-vm.cap");
const SAID_REFUSED: &str = include_str!("../tests/fixtures/hung-restart-control-vm.cap");
/// The part's root: the watchdog ends the restart.
const BITTEN: Hung = Hung {
    put: true,
    systemd: SAID_TOOK,
    over_after: None,
    gone_after: 30,
};
/// The control: the watchdog was disarmed, the hook's sleep runs out.
const SLEPT: Hung = Hung {
    put: true,
    systemd: SAID_REFUSED,
    over_after: Some(60),
    gone_after: 63,
};

/// The stand-in's root with the part hung-restart-ends.
fn held_with_the_part() -> Held {
    Held {
        composition: Ok(format!(
            "{}part hung-restart-ends unproven\n",
            with_health()
        )),
        ..held_for_the_stand_in()
    }
}

/// The stand-in's root with the part up, under D's petter line.
fn held_with_up() -> Held {
    Held {
        composition: Ok(format!("{}part up unproven\n", with_health())),
        ..held_for_the_stand_in()
    }
}

fn renewing_facts() -> RootFacts {
    RootFacts {
        falls_back: true,
        own_reach: Some(600),
        ..image_facts()
    }
}

fn renewing(then: Then) -> Course {
    Course {
        held: held_with_up,
        facts: renewing_facts,
        then,
        ..good()
    }
}

#[test]
fn a_root_that_writes_its_own_lease_is_never_written_one_by_the_run() {
    let (letter, stand) = run(renewing(Then::Hour));
    assert_eq!(letter, Letter::A);
    // every question was asked without the lease's line (the stand-in refuses one); no renewer is stopped after a
    // run that ended by the word
    assert!(!stand.calls.borrow().contains(&"unwell"));
}

#[test]
fn a_run_of_such_a_root_that_ends_without_the_word_stops_its_renewer() {
    let (letter, stand) = run(Course {
        word: "@stop=systemd-run did not take the restart\n",
        ..renewing(Then::Restart)
    });
    assert_eq!(letter, Letter::P);
    let calls = stand.calls.borrow();
    // and fastboot is waited for after the stop, before the phone is left
    let stopped = calls.iter().position(|c| *c == "unwell").expect("stopped");
    assert!(calls[stopped..].contains(&"await_base"), "{calls:?}");
}

#[test]
fn a_run_that_lost_the_phone_stops_no_renewer() {
    let (letter, stand) = run(Course {
        keeper_lost: true,
        back_after: 200,
        ..renewing(Then::Hour)
    });
    assert_ne!(letter, Letter::A);
    assert!(!stand.calls.borrow().contains(&"unwell"));
}

#[test]
fn its_lapse_is_asked_by_making_it_unwell_and_comes_no_sooner_than_its_own_reach() {
    let lapse = |back_after| Course {
        old: Some(Reached::Fastboot),
        back_after,
        ..renewing(Then::Unwell)
    };
    let (letter, stand) = run(lapse(590));
    assert_eq!(letter, Letter::A);
    assert!(stand.calls.borrow().contains(&"unwell"));
    // sooner than the last write could have lapsed: something else ended it
    assert_eq!(ends_on(lapse(400)), Letter::I);
}

#[test]
fn a_pushed_root_that_does_not_agree_on_the_renewer_is_not_started() {
    let course = Course {
        held: held_for_the_stand_in,
        ..renewing(Then::Restart)
    };
    let (letter, stand) = run(course);
    assert_eq!(letter, Letter::G);
    assert!(!stand.calls.borrow().contains(&"install"));
}

fn hang(with_part: bool, hung: Hung) -> (Letter, Stand) {
    let held: fn() -> Held = if with_part {
        held_with_the_part
    } else {
        held_for_the_stand_in
    };
    run(Course {
        held,
        then: Then::Hang(with_part),
        hung,
        ..good()
    })
}

fn told(stand: &Stand) -> String {
    let kept = stand.kept.borrow();
    kept.iter()
        .find(|k| k.starts_with("hang.txt: "))
        .expect("hang.txt")
        .clone()
}

#[test]
fn a_root_with_the_part_whose_hung_restart_the_watchdog_ends_at_30_s_ends_on_a() {
    let (letter, stand) = hang(true, BITTEN);
    assert_eq!(letter, Letter::A, "{}", told(&stand));
    assert!(
        told(&stand).contains("30 s after the hook began"),
        "{}",
        told(&stand)
    );
    let calls = stand.calls.borrow();
    let at = |what: &str| calls.iter().position(|c| *c == what).expect("called");
    assert!(
        at("hook") < at("reboot") && at("reboot") < at("await_base"),
        "{calls:?}"
    );
}

#[test]
fn with_the_part_a_sleep_that_runs_out_a_late_end_or_no_word_of_systemd_is_no_pass() {
    for (hung, word) in [
        (SLEPT, "no watchdog ended it"),
        (
            Hung {
                gone_after: 100,
                ..BITTEN
            },
            "not about 30 s",
        ),
        (
            Hung {
                gone_after: 2,
                ..BITTEN
            },
            "not about 30 s",
        ),
        (
            Hung {
                systemd: "",
                ..BITTEN
            },
            "did not say it holds the watchdog",
        ),
    ] {
        let (letter, stand) = hang(true, hung);
        assert_eq!(letter, Letter::N, "{word}");
        assert!(told(&stand).contains(word), "{word}: {}", told(&stand));
    }
}

#[test]
fn without_the_part_only_a_sleep_that_runs_out_after_a_refused_watchdog_is_the_control() {
    let (letter, stand) = hang(false, SLEPT);
    assert_eq!(letter, Letter::A, "{}", told(&stand));
    for (hung, word) in [
        (BITTEN, "the part is not what ends a hung restart"),
        (
            Hung {
                systemd: "",
                ..SLEPT
            },
            "did not say the watchdog refused",
        ),
    ] {
        let (letter, stand) = hang(false, hung);
        assert_eq!(letter, Letter::N, "{word}");
        assert!(told(&stand).contains(word), "{word}: {}", told(&stand));
    }
}

#[test]
fn a_stage_whose_root_is_not_its_own_sends_nothing_and_a_hook_not_put_restarts_nothing() {
    for (with_part, held) in [
        (true, held_for_the_stand_in as fn() -> Held),
        (false, held_with_the_part as fn() -> Held),
    ] {
        let (letter, stand) = run(Course {
            held,
            then: Then::Hang(with_part),
            ..good()
        });
        assert_eq!(letter, Letter::G);
        assert_eq!(*stand.calls.borrow(), ["leave", "logs"]);
    }
    let (letter, stand) = hang(
        true,
        Hung {
            put: false,
            ..BITTEN
        },
    );
    assert_eq!(letter, Letter::I);
    assert!(!stand.calls.borrow().contains(&"reboot"));
}

fn rebind(control: bool, faults_at: Option<u64>) -> (Letter, Stand) {
    run(Course {
        then: Then::Rebind(control),
        faults_at,
        ..good()
    })
}

#[test]
fn a_repaired_kernel_that_holds_every_bind_ends_on_a_and_restarts_in_its_order() {
    let (letter, stand) = rebind(false, None);
    assert_eq!(letter, Letter::A);
    assert_eq!(stand.binds.get(), root_rebind::REPAIRED);
    let calls = stand.calls.borrow();
    let at = |what: &str| calls.iter().position(|c| *c == what).expect("called");
    assert!(at("load") < at("load off") && at("load off") < at("restart2"));
}

#[test]
fn a_fault_lets_the_lease_lapse_and_restarts_nothing() {
    for (control, words) in [(true, "the test shows the fault"), (false, "does not hold")] {
        let (letter, stand) = rebind(control, Some(170));
        // the root no longer says what was written: that outweighs the rest, and is said beside it
        assert_eq!(letter, Letter::M);
        let kept = stand.kept.borrow();
        assert!(
            kept.iter().any(|k| k.starts_with("rebind.txt: ")
                && k.contains("bind 170")
                && k.contains(words)),
            "{kept:?}"
        );
        let calls = stand.calls.borrow();
        assert!(calls.contains(&"await_base") && !calls.contains(&"restart2"));
    }
}

#[test]
fn a_control_that_does_not_fault_shows_nothing() {
    let (letter, stand) = rebind(true, None);
    assert_eq!(letter, Letter::N);
    assert_eq!(stand.binds.get(), root_rebind::CONTROL);
}

/// The steps in the entry file's order, stopped as the runner stops them, then the end.
fn run(course: Course) -> (Letter, Stand) {
    let stand = Stand {
        course,
        binds: Default::default(),
        waited: Default::default(),
        wrote: Default::default(),
        restarted_at: Default::default(),
        calls: RefCell::default(),
        kept: RefCell::default(),
        asked: RefCell::default(),
        questions: Default::default(),
    };
    let facts = (stand.course.facts)();
    let mut tale = RootTale::default();
    let _ = files_are_declared(&stand, &facts, &mut tale)
        .and_then(|()| match stand.course.then {
            Then::Hang(with_part) => root_hang::root_fits(&mut tale, with_part),
            _ => Ok(()),
        })
        .and_then(|()| brought_to_fastboot(&stand, &mut tale))
        .and_then(|()| may_be_started(&stand, &mut tale))
        .and_then(|()| started_and_entered(&stand, &facts, &mut tale))
        .and_then(|()| read(&stand, &facts, &mut tale))
        .and_then(|()| health(&stand, &facts, &mut tale))
        .and_then(|()| match stand.course.then {
            Then::Restart => root_way_out::restarted(&stand, &facts, &mut tale),
            Then::Storage => root_storage::looked_at(&stand, &facts, &mut tale)
                .and_then(|()| root_way_out::restarted(&stand, &facts, &mut tale)),
            Then::Hour => root_hour::held(&stand, &facts, &mut tale)
                .and_then(|()| root_hour::health_at_the_end(&stand, &facts, &mut tale))
                .and_then(|()| root_hour::cable_kept(&stand, &facts, &mut tale))
                .and_then(|()| root_hour::passwords_refused(&stand, &facts, &mut tale))
                .and_then(|()| root_way_out::restarted(&stand, &facts, &mut tale)),
            Then::Lapse => root_hour::lapsed(&stand, &facts, &mut tale),
            Then::Unwell => root_hour::lapsed_into_fastboot(&stand, &facts, &mut tale),
            Then::Rebind(control) => root_rebind::rebound(&stand, &facts, &mut tale, control),
            Then::PowerKey => root_power_key::short(&stand, &facts, &mut tale)
                .and_then(|()| root_way_out::restarted(&stand, &facts, &mut tale)),
            Then::Hang(with_part) => root_hang::hook_put(&stand, &facts, &mut tale)
                .and_then(|()| root_hang::restarted(&stand, &facts, &mut tale, with_part)),
        });
    root_way_out::renewing_stopped(&stand, &facts, &mut tale);
    let letter = end_of_run(&stand, &mut tale);
    (letter, stand)
}

/// Every wait of a run that holds a lease asks again within the lease's period, so writes it anew.
#[test]
fn every_wait_under_the_lease_writes_it_once_a_period() {
    let waits = [
        ("hour", Then::Hour, "0"),
        ("storage", Then::Storage, "0"),
        ("rebind", Then::Rebind(false), "0"),
        ("health that does not end", Then::Restart, ""),
    ];
    for (stage, then, health) in waits {
        let (_, stand) = run(Course {
            then,
            health,
            ..good()
        });
        let wrote = stand.wrote.borrow();
        let longest = wrote.windows(2).map(|w| w[1] - w[0]).max();
        // 2 s on top: the rebind stage waits so long for the kernel log before its last questions
        assert!(
            longest.is_some_and(|gap| gap <= facts().period + 2),
            "{stage}: {longest:?} s"
        );
    }
}

/// The hour's own writes, against a root that writes its own lease far too far ahead into the same file, as the
/// part up does every 30 s under the second image, wherever the two beats stand to each other: the petter, looking
/// every 2 s at what stands there then, takes enough of the run's writes to hold the boot to the last of them.
#[test]
fn the_hour_is_held_beside_a_second_writer_at_every_phase() {
    use lpoco_lease_petter::{beat, Beat, Guard, Held, Limits, Written};
    let (_, stand) = run(Course {
        then: Then::Hour,
        facts: device_lease_facts,
        ..good()
    });
    let wrote = stand.wrote.borrow().clone();
    assert!(wrote.last().unwrap() - wrote[0] >= 3600, "not the hour");
    let (reach, limits) = (
        device_lease_facts().reach,
        Limits::new(180, Some(4500), 120).unwrap(),
    );
    // the run's question takes time of its own, which the stand's clock does not have; the timer is at most a second
    // late (parts/up.toml AccuracySec)
    for (ask_ms, up_every_ms, up_first_ms) in [0, 300]
        .into_iter()
        .flat_map(|a| [30_000, 30_200, 31_000].map(|p| (a, p)))
        .flat_map(|(a, p)| (0..30_000).step_by(100).map(move |f| (a, p, f)))
    {
        // every write of the file in its order, the run's and the root's: the last one before a look is what it reads
        let mut writes: Vec<(u64, u64)> = (0..)
            .zip(&wrote)
            .map(|(k, at)| (at - wrote[0]) * 1000 + k * ask_ms)
            .map(|t| (t, t / 1000 + reach))
            .collect();
        let end = writes.last().unwrap().0;
        let theirs = (up_first_ms..end).step_by(up_every_ms);
        writes.extend(theirs.map(|t| (t, t / 1000 + 600)));
        writes.sort_unstable();
        let mut writes = writes.into_iter().peekable();
        let (mut written, mut held) = (Written::default(), Held::default());
        let mut file = String::new();
        for look in (0..end).step_by(2000) {
            while let Some((_, deadline)) = writes.next_if(|w| w.0 <= look) {
                file = deadline.to_string();
            }
            let now = look / 1000;
            if let Ok(deadline) = written.read(Some(&file), now, limits) {
                held = held.extended(deadline);
            }
            assert_eq!(
                beat(Some(now), held, Guard::Held, limits),
                Beat::Pet,
                "lapsed at {now} s: a question {ask_ms} ms, the root's beat {up_every_ms} ms from {up_first_ms} ms"
            );
        }
    }
}

/// The second image's lease as device.toml declares it, the rest as [`facts`].
fn device_lease_facts() -> RootFacts {
    let device: toml::Value =
        toml::from_str(include_str!("../../../device.toml")).expect("device.toml");
    let lease = &device["install"]["lease"]["surya-root"];
    let seconds = |key: &str| u64::try_from(lease[key].as_integer().unwrap()).unwrap();
    RootFacts {
        reach: seconds("reach"),
        period: seconds("period"),
        ..image_facts()
    }
}

/// The run's root is lost and the kept Debian, healthy, answers at its address with its key: the run does not take it
/// for the root it started, and sends it nothing but the question which system it is.
#[test]
fn a_lost_candidate_is_not_mistaken_for_the_kept_base_that_answers() {
    let (letter, stand) = run(Course {
        kept_base_from: Some(1),
        ..good()
    });
    assert_eq!(letter, Letter::M, "{:?}", stand.kept.borrow());
    let calls = stand.calls.borrow();
    for sent in ["ask", "restart2", "health", "reboot"] {
        assert!(!calls.contains(&sent), "{sent} to the kept base: {calls:?}");
    }
}

#[test]
fn a_candidate_lost_after_it_was_known_leaves_the_kept_base_untouched() {
    // the first question finds the root this run started; everything after comes to the kept Debian
    let (letter, stand) = run(Course {
        kept_base_from: Some(2),
        ..good()
    });
    assert_eq!(letter, Letter::M, "{:?}", stand.kept.borrow());
    assert!(
        stand.asked.borrow().is_empty(),
        "run on the kept base: {:?}",
        stand.asked.borrow()
    );
}

#[test]
fn a_good_run_ends_on_a_with_the_root_read_and_restarted() {
    let (letter, stand) = run(good());
    assert_eq!(letter, Letter::A);
    assert_eq!(
        *stand.calls.borrow(),
        [
            "to_fastboot",
            "conditions",
            "install",
            "ask",
            "health",
            "restart2",
            "await_base",
            "logs"
        ]
    );
    // left in fastboot: nothing is sent over fastboot, so `leave` is not asked
    let kept = stand.kept.borrow();
    let last = kept.last().expect("the outcome");
    assert!(last.starts_with("outcome.txt: ") && last.contains("OUTCOME (a)"));
    assert!(
        last.contains("The phone: at its fastboot screen, left there"),
        "{last}"
    );
}

fn outcome(stand: &Stand) -> String {
    stand.kept.borrow().last().expect("the outcome").clone()
}

#[test]
fn a_word_that_is_not_heeded_not_given_or_late_has_its_own_letter_and_says_where_the_phone_is() {
    let heeded_not = run(Course {
        old: Some(Reached::Kept),
        ..good()
    });
    assert_eq!(heeded_not.0, Letter::O, "{}", outcome(&heeded_not.1));
    assert!(heeded_not.1.calls.borrow().contains(&"leave"));
    for (course, letter) in [
        (
            Course {
                word: "@stop=the tool in the root has sha256 x\n",
                ..good()
            },
            Letter::P,
        ),
        (
            Course {
                word: "",
                old: Some(Reached::Kept),
                ..good()
            },
            Letter::P,
        ),
        (
            Course {
                old: Some(Reached::Nothing),
                ..good()
            },
            Letter::P,
        ),
        (
            Course {
                product: Err("product walleye"),
                ..good()
            },
            Letter::I,
        ),
        (
            Course {
                back_after: 200,
                ..good()
            },
            Letter::I,
        ),
    ] {
        let (is, stand) = run(course);
        assert_eq!(is, letter, "{}", outcome(&stand));
        assert!(!outcome(&stand).contains("restart2 brought it by the word"));
    }
    let gone = run(Course {
        old: Some(Reached::Nothing),
        root_answers: false,
        ..good()
    });
    assert_eq!(gone.0, Letter::F);
    let said = outcome(&gone.1);
    assert!(
        said.contains("volume down and power until the screen says FASTBOOT"),
        "{said}"
    );
    assert!(!gone.1.calls.borrow().contains(&"leave"));
}

#[test]
fn a_tool_that_is_not_the_declared_one_sends_nothing() {
    let (letter, stand) = run(Course {
        tool: Err("restart2 has not the sha256 device.toml declares"),
        ..good()
    });
    assert_eq!(letter, Letter::G);
    assert_eq!(*stand.calls.borrow(), ["leave", "logs"]);
}

#[test]
fn the_storage_stage_keeps_what_it_read_says_it_and_leaves_by_the_word() {
    let (letter, stand) = run(Course {
        then: Then::Storage,
        ..good()
    });
    assert_eq!(letter, Letter::A, "{}", outcome(&stand));
    let calls = stand.calls.borrow();
    let at = |what: &str| calls.iter().position(|c| *c == what).expect("called");
    assert!(at("storage look") < at("restart2"), "{calls:?}");
    assert!(stand
        .kept
        .borrow()
        .iter()
        .any(|k| k.starts_with("storage.txt: ")));
    assert!(outcome(&stand).contains("e2fsck-exit=4"));
}

#[test]
fn the_power_key_stage_presses_once_keeps_what_logind_said_and_leaves_by_the_word() {
    let (letter, stand) = run(Course {
        then: Then::PowerKey,
        ..good()
    });
    assert_eq!(letter, Letter::A, "{}", outcome(&stand));
    let calls = stand.calls.borrow();
    let at = |what: &str| calls.iter().position(|c| *c == what).expect("called");
    assert!(at("press") < at("restart2"), "{calls:?}");
    assert!(stand
        .kept
        .borrow()
        .iter()
        .any(|k| k.starts_with("power-key.txt: ") && k.contains("Power key pressed short.")));
}

/// logind's default powers the phone off on a short press: none is sent where logind does not hold the part's words,
/// says nothing, or has not opened the key's node.
#[test]
fn no_key_is_pressed_unless_logind_holds_that_a_short_press_does_nothing() {
    for before in [
        "/sys/class/input/event0/device/name:pm8941_pwrkey\n@short=s \"poweroff\"\n@long=s \"ignore\"\n\
         Watching system buttons on /dev/input/event0 (pm8941_pwrkey)\n",
        "/sys/class/input/event0/device/name:pm8941_pwrkey\n@short=\n@long=\n",
        "/sys/class/input/event0/device/name:pm8941_pwrkey\n@short=s \"ignore\"\n@long=s \"poweroff\"\n",
        "/sys/class/input/event0/device/name:gpio-keys\n@short=s \"ignore\"\n@long=s \"poweroff\"\n",
    ] {
        let (letter, stand) = run(Course {
            then: Then::PowerKey,
            power_key: (before, KEY_SEEN),
            ..good()
        });
        assert_eq!(letter, Letter::N, "{before}");
        assert!(!stand.calls.borrow().contains(&"press"), "{before}");
    }
}

#[test]
fn a_press_logind_did_not_see_or_took_for_more_ends_on_n() {
    for after in [
        "@pressed\n@state=running\n",
        "Power key pressed short.\n@state=running\n",
        "@pressed\nPower key pressed short.\nPower key pressed long.\n@state=running\n",
        "@pressed\nPower key pressed short.\nPowering off...\n@state=running\n",
        "@pressed\nPower key pressed short.\n@state=stopping\n",
    ] {
        let (letter, stand) = run(Course {
            then: Then::PowerKey,
            power_key: (KEY_HELD, after),
            ..good()
        });
        assert_eq!(letter, Letter::N, "{after}");
        assert!(stand.calls.borrow().contains(&"restart2"), "{after}");
    }
}

/// The bytes written to the node, made by the same `printf` the root's shell runs: four `struct input_event`s.
#[test]
fn the_bytes_written_are_a_key_down_and_up_each_with_its_report() {
    let out = std::process::Command::new("sh")
        .args(["-c", &format!("printf '{}'", root_power_key::short_press())])
        .output()
        .expect("sh");
    let events: Vec<(u16, u16, i32)> = out
        .stdout
        .chunks(24)
        .map(|e| {
            assert_eq!(e.len(), 24, "{:?}", out.stdout);
            assert_eq!(e[..16], [0; 16]);
            (
                u16::from_le_bytes([e[16], e[17]]),
                u16::from_le_bytes([e[18], e[19]]),
                i32::from_le_bytes([e[20], e[21], e[22], e[23]]),
            )
        })
        .collect();
    assert_eq!(events, [(1, 116, 1), (0, 0, 0), (1, 116, 0), (0, 0, 0)]);
}

#[test]
fn a_trial_root_ends_on_g_with_nothing_sent() {
    let trial = || Held {
        composition: Ok(COMPOSITION.into()),
        ..held_for_the_stand_in()
    };
    let (letter, stand) = run(Course {
        held: trial,
        ..good()
    });
    assert_eq!(letter, Letter::G);
    assert_eq!(*stand.calls.borrow(), ["leave", "logs"]);
}

fn ends_on(course: Course) -> Letter {
    run(course).0
}

fn failed(why: &'static str) -> (bool, &'static str, &'static str) {
    (false, why, GUARDED)
}

#[test]
fn the_hour_holds_checks_again_tries_the_passwords_and_restarts() {
    let hour = || Course {
        then: Then::Hour,
        ..good()
    };
    let (letter, stand) = run(hour());
    assert_eq!(letter, Letter::A);
    let calls = stand.calls.borrow();
    assert_eq!(calls.iter().filter(|c| **c == "password").count(), 2);
    let at = |what: &str| calls.iter().position(|c| *c == what).unwrap();
    assert!(at("check again") < at("password") && at("password") < at("restart2"));
    assert!(calls.iter().filter(|c| **c == "renew").count() >= 60);
    assert_eq!(
        ends_on(Course {
            keeper_lost: true,
            ..hour()
        }),
        Letter::I
    );
    let kept = stand.kept.borrow();
    let held = kept.iter().find(|k| k.starts_with("held.txt: ")).unwrap();
    // one note a minute, and the hold's whole length
    assert!(held.matches("@up=").count() >= 60, "{held}");
    assert!(held.contains("held 3600 s"), "{held}");
    assert!(
        held.contains("beside the proven root's (2026-12-24-18): cpu C "),
        "{held}"
    );
    assert!(kept.iter().any(|k| k.starts_with("health-end.txt: ")));
    assert!(kept.iter().any(|k| k.starts_with("declared.txt: ")));
    let ends = |course: Course| ends_on(course);
    // the cable's address is read at the hold's end: kept past the ramdisk's lease, and a loss is (n) by name
    let cable = kept.iter().find(|k| k.starts_with("cable.txt: ")).unwrap();
    assert!(cable.contains("past the ramdisk's lease"), "{cable}");
    assert_eq!(
        ends(Course {
            cable_lost: true,
            ..hour()
        }),
        Letter::N
    );
    assert_eq!(
        ends(Course {
            cable_silent: true,
            ..hour()
        }),
        Letter::N
    );
    assert_eq!(
        ends(Course {
            login: (true, ""),
            ..hour()
        }),
        Letter::N
    );
    assert_eq!(
        ends(Course {
            login: (false, "root@x: Permission denied (publickey,password)."),
            ..hour()
        }),
        Letter::N
    );
    assert_eq!(
        ends(Course {
            login: (false, "ssh: connect to host x: Connection refused"),
            ..hour()
        }),
        Letter::N
    );
    assert_eq!(
        ends(Course {
            restarts_under_the_hold: true,
            ..hour()
        }),
        Letter::M
    );
}

#[test]
fn a_lease_let_lapse_brings_the_old_system_back_no_sooner_than_it_reaches() {
    let lapse = |back_after, old_uptime| Course {
        then: Then::Lapse,
        back_after,
        old_uptime: Ok(old_uptime),
        ..good()
    };
    // the old system's kernel began 160 s after the last write; the lease reaches 90 s
    let (letter, stand) = run(lapse(180, 20));
    assert_eq!(letter, Letter::A);
    assert!(!stand.calls.borrow().contains(&"reboot"));
    assert_eq!(ends_on(lapse(60, 40)), Letter::I);
}

#[test]
fn every_ending_is_rehearsed() {
    use Letter as L;
    assert_eq!(
        ends_on(Course {
            to_fastboot: Some(Shared::B),
            ..good()
        }),
        L::B
    );
    assert_eq!(
        ends_on(Course {
            conditions: Some(Shared::G),
            in_fastboot: true,
            ..good()
        }),
        L::G
    );
    let unguarded = Course {
        install: (false, "step 2 (push root) failed: x", UNGUARDED),
        ..good()
    };
    assert_eq!(ends_on(unguarded), L::C);
    let refused = Course {
        install: failed("step 1 (boot boot) failed: x\nBooting FAILED (remote: 'y')"),
        in_fastboot: true,
        ..good()
    };
    assert_eq!(ends_on(refused), L::D);
    for (why, letter) in [
        (
            "step 1 (boot boot) failed: no connection to 172.16.44.1:23: x",
            L::E,
        ),
        ("step 2 (push root) failed: x", L::J),
        (
            "step 3 (enter root) failed: `switch_root /mm /sbin/init` ended with status 2: x",
            L::K,
        ),
        (
            "step 3 (enter root) failed: the root's sshd at x did not answer after the handover: y",
            L::L,
        ),
        ("something else (odd) failed: x", L::I),
    ] {
        assert_eq!(
            ends_on(Course {
                install: failed(why),
                ..good()
            }),
            letter,
            "{why}"
        );
    }
    let silent = Course {
        answers: Err("ssh: closed".into()),
        ..good()
    };
    assert_eq!(ends_on(silent), L::M);
    let cut = Course {
        answers: Ok("@state=running\n".into()),
        ..good()
    };
    assert_eq!(ends_on(cut), L::M);
    let degraded = Course {
        answers: Ok(good_answers().replace("@state=running", "@state=degraded")),
        ..good()
    };
    let (letter, stand) = run(degraded);
    assert_eq!(letter, L::N);
    assert!(stand.calls.borrow().contains(&"restart2"));
    let gone = Course {
        old: Some(Reached::Nothing),
        root_answers: false,
        ..good()
    };
    let (letter, stand) = run(gone);
    assert_eq!(letter, L::F);
    assert!(!stand.calls.borrow().contains(&"leave"));
    assert!(stand.calls.borrow().contains(&"logs"));
}

#[test]
fn a_health_check_that_fails_or_never_ends_is_n_and_the_root_is_still_restarted() {
    for status in ["1", ""] {
        let (letter, stand) = run(Course {
            health: status,
            ..good()
        });
        assert_eq!(letter, Letter::N, "{status:?}");
        assert!(stand.calls.borrow().contains(&"restart2"));
    }
}

#[test]
fn what_is_hashed_is_the_boot_file_the_plan_starts() {
    let read = |file: &str| Ok(file.as_bytes().to_vec());
    let image = started_image(PLAN, read).unwrap();
    assert!(image.ends_with(b"/3a360b511ba6/boot.img"));
    // other bytes there under a plan that names the declared sum are refused
    let other = Held {
        image: Ok(b"other bytes".to_vec()),
        ..held_for_the_stand_in()
    };
    assert!(files_may_be_started(&image_facts(), other)
        .unwrap_err()
        .contains("declared sha256"));
    assert!(started_image("[install]\n", read).is_err());
}

#[test]
fn a_root_that_ended_by_its_lease_is_not_said_to_have_restarted_by_command() {
    let (letter, stand) = run(Course {
        back_after: 200,
        ..good()
    });
    assert_eq!(letter, Letter::I);
    assert!(stand.kept.borrow().iter().any(|k| k.contains("lease")));
    let unread = Course {
        then: Then::Lapse,
        old_uptime: Err("no answer"),
        ..good()
    };
    assert_eq!(ends_on(unread), Letter::I);
}
