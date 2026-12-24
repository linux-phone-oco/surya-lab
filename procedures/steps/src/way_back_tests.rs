//! The way back against a stand-in `fastboot` that takes the same words, keeps each partition as a file by its name,
//! refuses a name it has not, and takes a large image in pieces of at most its download size.

use super::*;
use crate::keep::sha256_hex;
use std::cell::{Cell, RefCell};
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;

const BOOT_SIZE: u64 = 64 << 10;
const USERDATA_SIZE: u64 = 1 << 20;
const MOST: u64 = 128 << 10;

/// image-install's own log of a write of `userdata`, written by its code against its stand-in device (lab-tools
/// 3ae7416b, `tests/partition_write.rs`, `run_partition_logged`).
const WRITE_LOG: &str = include_str!("../tests/fixtures/write-userdata.cap");

struct Standin {
    dir: PathBuf,
    /// what `getvar` answers
    vars: RefCell<Vec<(&'static str, String)>>,
    /// every `fastboot` call, as its words
    calls: RefCell<Vec<String>>,
    /// the pieces of writes so far; the cable is cut before the piece of this number
    pieces: Cell<u32>,
    cut_at: Cell<Option<u32>>,
    leased: Cell<bool>,
    ssh: bool,
    ping: bool,
    /// something else holds the old system's address
    other_answers: bool,
    /// the lease is another's once this many pieces are written
    lease_lost_after: Cell<Option<u32>>,
    clock: Cell<u64>,
    /// the logs under the folder our write is run from
    write_logs: RefCell<Vec<String>>,
}

impl Standin {
    fn said(ok: bool, err: &str) -> Said {
        Said {
            ok,
            out: String::new(),
            err: format!("{err}\n"),
        }
    }

    fn part(&self, name: &str) -> PathBuf {
        self.dir.join("part").join(name)
    }

    fn partition(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.part(name)).unwrap()
    }

    fn flash(&self, name: &str, file: &str) -> Said {
        let Ok(target) = std::fs::OpenOptions::new()
            .write(true)
            .open(self.part(name))
        else {
            return Self::said(
                false,
                &format!("FAILED (remote: 'no such partition {name}')"),
            );
        };
        let bytes = std::fs::read(file).unwrap();
        let size = target.metadata().unwrap().len();
        if bytes.len() as u64 > size {
            return Self::said(false, "FAILED (remote: 'image too large')");
        }
        let mut target = target;
        for (n, piece) in bytes.chunks(MOST as usize).enumerate() {
            self.pieces.set(self.pieces.get() + 1);
            if self.cut_at.get() == Some(self.pieces.get()) {
                return Self::said(false, "FAILED (Status read failed (No such device))");
            }
            target.seek(SeekFrom::Start(n as u64 * MOST)).unwrap();
            target.write_all(piece).unwrap();
        }
        Self::said(true, "OKAY\nFinished. Total time: 0.1s")
    }
}

impl Rig for Standin {
    fn fastboot(&self, args: &[String]) -> Said {
        self.calls.borrow_mut().push(args.join(" "));
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["getvar", name] => match self.vars.borrow().iter().find(|(n, _)| n == name) {
                Some((_, value)) => Self::said(true, &format!("{name}: {value}\nFinished.")),
                None => Self::said(false, "getvar FAILED (remote: 'unknown variable')"),
            },
            ["flash", name, file] => self.flash(name, file),
            ["reboot"] => Self::said(true, "Rebooting"),
            _ => Self::said(false, "FAILED (remote: 'unknown command')"),
        }
    }
    fn file(&self, path: &str) -> Result<(u64, String), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        Ok((bytes.len() as u64, sha256_hex(&bytes)))
    }
    fn sums(&self) -> Result<String, String> {
        std::fs::read_to_string(self.dir.join("SHA256SUMS")).map_err(|e| e.to_string())
    }
    fn lease(&self) -> Result<(), String> {
        let lost = self
            .lease_lost_after
            .get()
            .is_some_and(|pieces| self.pieces.get() >= pieces);
        (self.leased.get() && !lost)
            .then_some(())
            .ok_or_else(|| "kept by another".into())
    }
    fn ssh_answers(&self) -> bool {
        self.ssh
    }
    /// The address answers once the phone has restarted, or before, where something else holds it.
    fn pings(&self) -> bool {
        self.other_answers || (self.ping && self.calls.borrow().contains(&"reboot".to_string()))
    }
    fn seconds(&self) -> u64 {
        self.clock.get()
    }
    fn pause(&self, seconds: u64) {
        self.clock.set(self.clock.get() + seconds);
    }
    fn say(&self, _: &str) {}
    fn write_logs(&self) -> Result<(String, Vec<String>), String> {
        Ok(("the-write-folder".into(), self.write_logs.borrow().clone()))
    }
}

/// Bytes that differ along the file and between files, so that a piece in the wrong place shows.
fn bytes(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u32).wrapping_mul(2_654_435_761).to_le_bytes()[2] ^ seed)
        .collect()
}

/// A lab folder of its own: the two files, their list, and the phone's partitions holding something else.
fn rig(name: &str) -> (Standin, Facts) {
    let dir = std::env::temp_dir().join(format!("surya-way-back-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("part")).unwrap();
    let mut list = String::new();
    let mut keep = |name: &str, content: Vec<u8>| {
        let path = dir.join(name);
        std::fs::write(&path, &content).unwrap();
        let sha256 = sha256_hex(&content);
        list.push_str(&format!("{sha256}  {name}\n"));
        Kept {
            name: name.into(),
            path: path.to_string_lossy().into_owned(),
            sha256,
        }
    };
    let boot = keep("u-boot.img", bytes(40 << 10, 1));
    let userdata = keep("image.img", bytes(600 << 10, 2));
    std::fs::write(dir.join("SHA256SUMS"), list).unwrap();
    std::fs::write(dir.join("part/boot"), bytes(BOOT_SIZE as usize, 7)).unwrap();
    std::fs::write(dir.join("part/userdata"), bytes(USERDATA_SIZE as usize, 8)).unwrap();
    let facts = Facts {
        serial: "fcbd04b4".into(),
        product: "surya".into(),
        boot,
        userdata,
        boot_size: BOOT_SIZE,
        userdata_size: USERDATA_SIZE,
        battery_floor: 3700,
        back_wait: 600,
    };
    let vars = [
        ("product", "surya".to_string()),
        ("serialno", "fcbd04b4".into()),
        ("unlocked", "yes".into()),
        ("partition-size:boot", format!("0x{BOOT_SIZE:X}")),
        ("partition-size:userdata", format!("0x{USERDATA_SIZE:X}")),
        ("max-download-size", MOST.to_string()),
        ("battery-voltage", "4100".into()),
        ("battery-soc-ok", "yes".into()),
    ];
    let standin = Standin {
        dir,
        vars: RefCell::new(vars.to_vec()),
        calls: RefCell::default(),
        pieces: Cell::new(0),
        cut_at: Cell::new(None),
        leased: Cell::new(true),
        ssh: false,
        ping: true,
        other_answers: false,
        lease_lost_after: Cell::new(None),
        clock: Cell::new(0),
        write_logs: RefCell::new(vec![WRITE_LOG.into()]),
    };
    (standin, facts)
}

/// The run as the entry file walks it.
fn run(rig: &Standin, facts: &Facts, form: Form) -> Result<(), String> {
    files(rig, facts)?;
    may_erase(rig, form)?;
    leased(rig)?;
    phone(rig, facts)?;
    silent(rig, form)?;
    for target in form.writes() {
        write(rig, facts, form, *target)?;
    }
    restart(rig)?;
    old_system_seen(rig, facts, form)
}

fn writes(rig: &Standin) -> Vec<String> {
    rig.calls
        .borrow()
        .iter()
        .filter(|c| !c.starts_with("getvar") && *c != "reboot")
        .cloned()
        .collect()
}

fn holds_the_file(rig: &Standin, facts: &Facts, target: Target) -> bool {
    let file = std::fs::read(&facts.kept(target).path).unwrap();
    rig.partition(target.partition()).starts_with(&file)
}

#[test]
fn boot_alone_writes_boot_and_leaves_userdata_as_it_was() {
    let (mut rig, facts) = rig("boot");
    rig.ssh = true;
    let before = rig.partition("userdata");
    assert_eq!(run(&rig, &facts, Form::Boot), Ok(()));
    assert_eq!(writes(&rig), [format!("flash boot {}", facts.boot.path)]);
    assert!(holds_the_file(&rig, &facts, Target::Boot));
    assert_eq!(rig.partition("userdata"), before);
}

#[test]
fn both_go_back_userdata_first_and_read_back_equal() {
    let (rig, facts) = rig("both");
    assert_eq!(run(&rig, &facts, Form::BootAndUserdata), Ok(()));
    assert_eq!(
        writes(&rig),
        [
            format!("flash userdata {}", facts.userdata.path),
            format!("flash boot {}", facts.boot.path),
        ]
    );
    assert!(holds_the_file(&rig, &facts, Target::Boot));
    assert!(holds_the_file(&rig, &facts, Target::Userdata));
    // five pieces of the image and one of boot
    assert_eq!(rig.pieces.get(), 6);
}

#[test]
fn a_cable_cut_at_every_piece_is_said_by_its_letter_and_a_second_run_ends_it() {
    for cut in 1..=6 {
        let (rig, facts) = rig(&format!("cut-{cut}"));
        let boot_before = rig.partition("boot");
        rig.cut_at.set(Some(cut));
        let why = run(&rig, &facts, Form::BootAndUserdata).unwrap_err();
        let letter = if cut <= 5 {
            "OUTCOME (w)"
        } else {
            "OUTCOME (b)"
        };
        assert!(why.starts_with(letter), "{cut}: {why}");
        assert!(!rig.calls.borrow().contains(&"reboot".to_string()), "{cut}");
        // while userdata is half written, boot is untouched: it still holds the image that goes to the bootloader
        if cut <= 5 {
            assert_eq!(rig.partition("boot"), boot_before, "{cut}");
        }
        rig.cut_at.set(None);
        assert_eq!(run(&rig, &facts, Form::BootAndUserdata), Ok(()), "{cut}");
        assert!(holds_the_file(&rig, &facts, Target::Userdata));
        assert!(holds_the_file(&rig, &facts, Target::Boot));
    }
}

#[test]
fn a_wrong_phone_size_sum_list_battery_or_lease_is_refused_before_the_first_write() {
    let refused = |name: &str, spoil: &dyn Fn(&Standin, &mut Facts), word: &str| {
        let (rig, mut facts) = rig(name);
        spoil(&rig, &mut facts);
        for form in [Form::Boot, Form::BootAndUserdata] {
            let why = run(&rig, &facts, form).unwrap_err();
            assert!(why.starts_with("OUTCOME (g)"), "{name}: {why}");
            assert!(why.contains(word), "{name}: {why}");
        }
        assert_eq!(writes(&rig), Vec::<String>::new(), "{name}");
    };
    let var = |name: &'static str, value: &'static str| {
        move |rig: &Standin, _: &mut Facts| {
            for v in rig.vars.borrow_mut().iter_mut().filter(|v| v.0 == name) {
                v.1 = value.into();
            }
        }
    };
    refused("product", &var("product", "walleye"), "product is walleye");
    refused("serial", &var("serialno", "FA81N1A00790"), "serialno is");
    refused("locked", &var("unlocked", "no"), "unlocked is no");
    refused(
        "boot-size",
        &var("partition-size:boot", "0x4000000"),
        "read off",
    );
    refused(
        "userdata-size",
        &var("partition-size:userdata", "0x1000"),
        "read off",
    );
    refused(
        "battery",
        &var("battery-voltage", "3500"),
        "under the floor",
    );
    refused("soc", &var("battery-soc-ok", "no"), "battery-soc-ok is no");
    refused(
        "sum",
        &|_, facts| facts.userdata.sha256 = "00".into(),
        "has not the sha256",
    );
    refused(
        "list",
        &|rig, _| std::fs::write(rig.dir.join("SHA256SUMS"), "").unwrap(),
        "does not list",
    );
    refused("lease", &|rig, _| rig.leased.set(false), "lease");
}

#[test]
fn a_file_changed_after_the_checks_is_not_written() {
    let (rig, facts) = rig("changed");
    files(&rig, &facts).unwrap();
    std::fs::write(&facts.userdata.path, b"another").unwrap();
    let why = write(&rig, &facts, Form::BootAndUserdata, Target::Userdata).unwrap_err();
    assert!(why.contains("has not the sha256"), "{why}");
    assert_eq!(writes(&rig), Vec::<String>::new());
}

/// The log up to the line before the writer's first byte on `userdata`: what a write refused before it began leaves.
fn before_the_clearing() -> String {
    WRITE_LOG
        .lines()
        .take_while(|l| !l.contains("> dd if=/dev/zero of="))
        .map(|l| format!("{l}\n"))
        .collect()
}

#[test]
fn both_writes_wait_for_the_writers_word_that_userdata_was_cleared() {
    assert!(cleared_userdata(WRITE_LOG));
    let before = before_the_clearing();
    assert!(before.contains("PARTNAME=userdata "), "{before}");
    for (name, logs) in [("no-log", vec![]), ("not-begun", vec![before])] {
        let (rig, facts) = rig(name);
        *rig.write_logs.borrow_mut() = logs;
        let why = run(&rig, &facts, Form::BootAndUserdata).unwrap_err();
        assert!(why.starts_with("OUTCOME (g)"), "{name}: {why}");
        assert!(why.contains("under the-write-folder"), "{name}: {why}");
        assert_eq!(writes(&rig), Vec::<String>::new(), "{name}");
    }
    // one log among several that says it is enough
    let (rig, facts) = rig("among");
    *rig.write_logs.borrow_mut() = vec![before_the_clearing(), WRITE_LOG.into()];
    assert_eq!(run(&rig, &facts, Form::BootAndUserdata), Ok(()));
}

#[test]
fn a_clearing_counts_only_by_its_own_status() {
    // the captured log, its first clearing line's answer changed; the lines after it are cut, so no other one counts
    let lines: Vec<&str> = WRITE_LOG.lines().collect();
    let sent = lines
        .iter()
        .position(|l| l.contains("> dd if=/dev/zero of="))
        .expect("the clearing");
    let answer = lines[sent + 1];
    assert!(answer.ends_with(" shell status 0"), "{answer}");
    let with = |after: &[String]| {
        let mut log: Vec<String> = lines[..=sent].iter().map(|l| l.to_string()).collect();
        log.extend_from_slice(after);
        cleared_userdata(&log.join("\n"))
    };
    assert!(with(&[answer.to_string()]));
    assert!(!with(&[]));
    assert!(!with(&[answer.replace("status 0", "status 1")]));
    assert!(!with(&[
        answer.replace("shell status 0", "shell failed: no answer")
    ]));
    // the lease's own lines between the clearing and its answer change nothing
    let other = "[    0.2 s] second: > mkdir -p /run/x".to_string();
    let answered = "[    0.2 s] second: < (up to 10 s) shell status 1".to_string();
    assert!(with(&[other, answered, answer.to_string()]));
}

#[test]
fn an_old_system_that_answers_is_never_erased_and_boot_alone_needs_no_log() {
    let (mut rig, facts) = rig("old-answers");
    rig.ssh = true;
    let why = run(&rig, &facts, Form::BootAndUserdata).unwrap_err();
    assert!(
        why.starts_with("OUTCOME (g)") && why.contains("stands whole"),
        "{why}"
    );
    assert_eq!(writes(&rig), Vec::<String>::new());
    rig.write_logs.borrow_mut().clear();
    assert_eq!(run(&rig, &facts, Form::Boot), Ok(()));
}

#[test]
fn a_stand_in_refuses_a_partition_it_has_not() {
    let (rig, _) = rig("unknown");
    let said = rig.fastboot(&["flash", "xbl", "x"].map(String::from));
    assert!(
        !said.ok && said.err.contains("no such partition"),
        "{said:?}"
    );
}

#[test]
fn nothing_seen_after_the_restart_is_n_and_a_ping_is_not_enough_for_boot_alone() {
    let (rig, facts) = rig("silent");
    // boot alone leaves the old userdata, whose sshd answers: a ping alone is not the old system
    let why = old_system_seen(&rig, &facts, Form::Boot).unwrap_err();
    assert!(why.starts_with("OUTCOME (n)"), "{why}");
    assert!(rig.clock.get() >= 600);
}

#[test]
fn an_answer_before_the_write_is_refused_where_it_would_be_the_only_sign() {
    let (mut rig, facts) = rig("other");
    rig.other_answers = true;
    let why = run(&rig, &facts, Form::BootAndUserdata).unwrap_err();
    assert!(
        why.starts_with("OUTCOME (g)") && why.contains("off the cable"),
        "{why}"
    );
    assert_eq!(writes(&rig), Vec::<String>::new());
}

#[test]
fn a_lease_lost_between_the_two_writes_does_not_say_that_nothing_was_written() {
    let (rig, facts) = rig("lost-between");
    rig.lease_lost_after.set(Some(5));
    let why = run(&rig, &facts, Form::BootAndUserdata).unwrap_err();
    assert!(why.starts_with("OUTCOME (b)"), "{why}");
    assert!(why.contains("boot was not written, though"), "{why}");
    assert!(!why.contains("nothing was written"), "{why}");
    assert_eq!(writes(&rig).len(), 1);
}

#[test]
fn a_writing_stage_runs_whole_or_not_at_all() {
    let args = |words: &[&str]| whole(words.iter().map(|w| w.to_string()));
    assert_eq!(
        args(&["x", "--stage", "put-back-boot", "--dry-run"]),
        Ok(())
    );
    for skipping in [&["--from", "write boot"][..], &["--from=write boot"]] {
        assert!(args(skipping).is_err(), "{skipping:?}");
    }
}
