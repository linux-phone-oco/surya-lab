//! The rehearsal of the write (procedures/rehearse-the-write.rs) on a virtual machine laid out as the phone: the
//! same course (procedures/steps, try_write_course.rs) with W started from memory on disks that carry the phone's
//! partition names and contents. No phone is asked anything.
//!
//! Each case is a world of its own. A case that must be stopped makes its fault happen from outside the course: a
//! command run on W before one of the course's, a word of a command or of an answer changed, or a value changed.
//! Whether a real disk was written is judged from outside the machine: each disk image's file is as it was, and QEMU
//! counted no write and no discard.
//!
//! ```text
//! rehearse-vm run            every case
//! rehearse-vm run --case X   one
//! ```

use argenv_resolve::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ExitCode, Stdio};
use std::time::{Duration, Instant};
use surya_steps::from_memory_rig::Image;
use surya_steps::try_write::{sha256_of, Letter, Stop};
use surya_steps::try_write_course::{self as course, Plan, Stage, TryRig, Where};
use surya_steps::try_write_rig::{
    fetch_the_programs, plan_from_device, stand_in, tool_in, writer_image,
};
use write_vm::cases::DiskAs;
use write_vm::disk::{labelled_root, Disks, Files};
use write_vm::facts::{repository, Facts};
use write_vm::isolation;
use write_vm::layout::{layout, Lun};
use write_vm::machine::{ramdisk, Drive, Machine, Others};

const SERIAL: &str = "NO-PHONE-virtual-machine";
/// What QEMU writes of each disk a second: about surya's cable, so a cut has a middle.
const RATE: u64 = 40 << 20;
/// The harness's own waits, never the phone's: its processor is emulated, and reads and sums 512 MiB at about
/// 4.5 MiB/s on a quiet lab machine (two read-backs of the tool took 231 s of its 300, the course's own read about
/// 114 s of its 120) and at half that beside other jobs. So a run here does not show that the phone's waits are
/// enough: those come from the phone's own speed.
const EMULATED_TOOL_WAIT: u32 = 900;
const EMULATED_SUM_WAIT: u64 = 600;

contract! {
    COMMAND: String = Input {
        key: "command",
        ty: Type::String,
        arg: Some(Arg::positional(0)),
        summary: "run: every case, each in a world of its own. one: one case, in this world (what run starts).",
        ..Input::EMPTY
    };

    CASE: String = Input {
        key: "case",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("case") }),
        summary: "This case alone.",
        ..Input::EMPTY
    };

    WORK: String = Input {
        key: "work",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("work") }),
        summary: "Where each case's folder is made (default ~/.cache/surya-rehearse-vm); the disks are removed after a case.",
        ..Input::EMPTY
    };

    LOSETUP: String = Input {
        key: "losetup",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("losetup") }),
        summary: "The static losetup, as built outside the case's world (one).",
        ..Input::EMPTY
    };
}

/// A fault of one case.
#[derive(Clone, Copy)]
enum Fault {
    None,
    /// before the `nth` command of the course that holds `at`, this is run on W
    Before {
        at: &'static str,
        nth: u32,
        run: &'static str,
    },
    /// `from` reads `to` in the course's commands
    Command {
        from: &'static str,
        to: &'static str,
    },
    /// the early list shows no try name; before the target is asked, the loop disk is taken away
    OnlyTheRealPartition,
}

struct Case {
    name: &'static str,
    what: &'static str,
    stage: Stage,
    letter: Letter,
    fault: Fault,
    plan: fn(&mut Plan),
    /// a stand-in partition of the real disk carries this name instead
    real_name: Option<&'static str>,
    thermometer: bool,
    /// the most W may have been sent and the tool started, where the bound says nothing may
    pushes: Option<u32>,
    tools: Option<u32>,
    /// whether the real disks may show a write: only where the case writes one itself
    writes: bool,
}

const PASSES: Case = Case {
    name: "",
    what: "",
    stage: Stage::Good,
    letter: Letter::A,
    fault: Fault::None,
    plan: |_| {},
    real_name: None,
    thermometer: false,
    pushes: None,
    tools: None,
    writes: false,
};

const LOCKED: &str = "blockdev --setro /dev/$n";
/// A lock undone: the flag a partition shows holds its disk's too, so the disk is opened with it.
const UNLOCK: &str = "blockdev --setrw /dev/sda; blockdev --setrw /dev/sda1";
const LISTED: &str = "echo \"@\"\"dev";
const TARGETS: &str = "echo \"@\"\"part";

const CASES: &[Case] = &[
    Case {
        name: "good",
        what: "both try partitions written by the released tool and read back",
        ..PASSES
    },
    Case {
        name: "cut",
        what: "the tool killed in the middle of the data partition",
        stage: Stage::Cut,
        ..PASSES
    },
    Case {
        name: "lapse",
        what: "the tool stopped in the middle of the data partition: the lease lapses",
        stage: Stage::Lapse,
        ..PASSES
    },
    Case {
        name: "a-device-that-will-not-lock",
        what: "point 2: a real partition whose read-only flag reads back 0; nothing may be pushed, the tool not started",
        letter: Letter::L,
        fault: Fault::Before {
            at: LOCKED,
            nth: 1,
            run: "echo 0 >/tmp/zero; mount -o bind /tmp/zero $(readlink -f /sys/class/block/sda1)/ro",
        },
        pushes: Some(0),
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "a-lock-lost-before-the-data",
        what: "addition 1: a flag set back to writable after the boot write; read again before the data write",
        letter: Letter::L,
        fault: Fault::Before {
            at: LISTED,
            nth: 3,
            run: UNLOCK,
        },
        // the plan and the boot write, not the data write
        tools: Some(2),
        ..PASSES
    },
    Case {
        name: "a-lock-lost-before-the-data-of-a-cut",
        what: "addition 1, in the cut's own run",
        stage: Stage::Cut,
        letter: Letter::L,
        fault: Fault::Before {
            at: LISTED,
            nth: 3,
            run: UNLOCK,
        },
        tools: Some(2),
        ..PASSES
    },
    Case {
        name: "a-sector-written",
        what: "point 4: one sector of a real partition written during the run; nothing more is sent",
        letter: Letter::W,
        fault: Fault::Before {
            at: LISTED,
            nth: 3,
            run: "blockdev --setrw /dev/sda; blockdev --setrw /dev/sda1; \
                  dd if=/dev/urandom of=/dev/sda1 bs=4096 count=1 oflag=direct; \
                  blockdev --setro /dev/sda1; blockdev --setro /dev/sda",
        },
        tools: Some(2),
        writes: true,
        ..PASSES
    },
    Case {
        name: "a-real-name-as-a-try-name",
        what: "point 3: the data partition is to be named userdata; refused before W is started",
        letter: Letter::N,
        plan: |p| p.bounds.try_data = "userdata".into(),
        pushes: Some(0),
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "a-real-name-in-the-declaration",
        what: "point 3: the declaration handed to the tool holds partlabel = \"userdata\"; the tool is not started",
        letter: Letter::N,
        plan: |p| {
            p.declaration
                .push_str("\n[install.stray]\npartlabel = \"userdata\"\n")
        },
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "a-try-name-on-a-real-disk",
        what: "point 3: a real partition carries the try name; nothing may be pushed",
        letter: Letter::N,
        real_name: Some("surya-try-data"),
        pushes: Some(0),
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "a-real-partition-as-the-target",
        what: "addition 3: the target check alone, the early check blinded: the try name stands on a real partition",
        letter: Letter::N,
        // the name the target check asks first
        real_name: Some("surya-try-boot"),
        fault: Fault::OnlyTheRealPartition,
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "a-loop-device-not-over-a-tmpfs",
        what: "addition 3: the loop disk's file lies in a ramfs, not a tmpfs; the tool is not started",
        letter: Letter::N,
        fault: Fault::Command {
            from: "mount -t tmpfs",
            to: "mount -t ramfs",
        },
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "too-little-memory",
        what: "addition 4: MemAvailable under the floor; no disk is made, nothing pushed",
        letter: Letter::M,
        plan: |p| p.bounds.reserve_mib = 4096,
        pushes: Some(0),
        tools: Some(0),
        ..PASSES
    },
    Case {
        name: "too-hot",
        what: "point 8: a thermal zone at the bound (the answer is made up: the machine names none)",
        letter: Letter::T,
        fault: Fault::Command {
            from: "cat $z/temp 2>/dev/null",
            to: "echo 91000",
        },
        thermometer: true,
        pushes: Some(0),
        tools: Some(0),
        ..PASSES
    },
];

/// The course's rig over the virtual machine.
struct Vm<'a> {
    case: &'a Case,
    facts: Facts,
    plan: Plan,
    image: Image,
    drives: Vec<PathBuf>,
    work: PathBuf,
    machine: RefCell<Option<Machine>>,
    began: Instant,
    seen: Cell<u32>,
    pushes: Cell<u32>,
    tools: Cell<u32>,
    written: Cell<u64>,
    /// the names kept: the phone's run folder writes none over
    kept: RefCell<BTreeSet<String>>,
}

impl Vm<'_> {
    /// QEMU's own counts of writes and discards, kept while the machine answers.
    fn count(&self) {
        if let Some(counters) = self
            .machine
            .borrow_mut()
            .as_mut()
            .and_then(Machine::counters)
        {
            let writes = counters
                .iter()
                .map(|c| c.written_bytes + c.discard_requests)
                .sum();
            self.written.set(self.written.get().max(writes));
        }
    }
}

impl TryRig for Vm<'_> {
    fn say(&self, line: &str) {
        println!("[{:4} s] {line}", self.began.elapsed().as_secs());
    }
    fn keep(&self, name: &str, text: &str) -> Result<(), String> {
        if !self.kept.borrow_mut().insert(name.to_string()) {
            return Err(format!("{name} is there already"));
        }
        std::fs::write(self.work.join(name), text).map_err(|e| format!("{name}: {e}"))
    }
    fn conditions(&self) -> Result<(), Stop> {
        Ok(())
    }
    fn start_writer(&self) -> Result<(), String> {
        let others = Others {
            petter: None,
            finder: None,
            ..Others::default()
        };
        let ramdisk = ramdisk(
            &self.work,
            "writer",
            &self.facts.writer_image,
            &self.facts.modules,
            others,
        )?;
        let drives: Vec<Drive> = self
            .drives
            .iter()
            .map(|file| Drive {
                file: file.clone(),
                rate: Some(RATE),
                refuses_at: None,
            })
            .collect();
        let mut machine = Machine::start(&self.facts, "writer", &ramdisk, &drives)?;
        let at: SocketAddr = format!("{}:{}", self.facts.address, self.facts.shell_port)
            .parse()
            .map_err(|e| format!("{e}"))?;
        // its init waits 60 s for a USB controller the virtual machine has not, before it opens its shell
        let until = Instant::now() + Duration::from_secs(240);
        while TcpStream::connect_timeout(&at, Duration::from_secs(1)).is_err() {
            if machine.ended() || Instant::now() > until {
                return Err("the writer's shell did not answer: see writer.console".into());
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        *self.machine.borrow_mut() = Some(machine);
        self.image.answers(60)
    }
    fn shell(&self, command: &str, wait: u64) -> Result<String, String> {
        let mut command = command.to_string();
        match self.case.fault {
            Fault::Before { at, nth, run } if command.contains(at) => {
                self.seen.set(self.seen.get() + 1);
                if self.seen.get() == nth {
                    self.say(&format!("  FAULT, run on W before this: {run}"));
                    self.image.shell(run, 60)?;
                }
            }
            Fault::Command { from, to } if command.contains(from) => {
                self.say(&format!("  FAULT, the course's `{from}` reads `{to}`"));
                command = command.replace(from, to);
            }
            Fault::OnlyTheRealPartition if command.contains(TARGETS) => {
                self.say("  FAULT: the loop disk is taken away before the target is asked");
                self.image.shell(
                    "/tmp/losetup -d $(/tmp/losetup -j /tmp/try/disk -O NAME -n)",
                    60,
                )?;
            }
            _ => {}
        }
        let wait = if command.ends_with("| sha256sum") {
            wait.max(EMULATED_SUM_WAIT)
        } else {
            wait
        };
        let said = self.image.shell(&command, wait)?;
        Ok(match self.case.fault {
            Fault::OnlyTheRealPartition => said.replace("name=surya-try-boot", "name=other"),
            _ => said,
        })
    }
    fn address(&self) -> String {
        self.facts.address.clone()
    }
    fn push(&self, bytes: &[u8], remote: &str, port: u16) -> Result<(), String> {
        self.pushes.set(self.pushes.get() + 1);
        course::push_over(self, bytes, remote, port)
    }
    fn hold(&self) -> Result<(), String> {
        self.image.hold()
    }
    fn let_go(&self) -> String {
        self.image.let_go()
    }
    fn work(&self) -> &Path {
        &self.work
    }
    fn tool(&self, args: &[&str], log: &str) -> Result<Child, String> {
        self.tools.set(self.tools.get() + 1);
        tool_in(&self.plan, &self.work, SERIAL, args, log)
    }
    fn has_thermometer(&self) -> bool {
        self.case.thermometer
    }
    fn restart(&self) {
        self.count();
        let _ = self.image.shell("sync; echo b > /proc/sysrq-trigger", 10);
    }
    fn come_home(&self, bound: u64) -> Result<(u64, Where), String> {
        self.count();
        let began = Instant::now();
        let mut machine = self.machine.borrow_mut();
        let ended = machine
            .as_mut()
            .is_none_or(|m| m.ends_within(Duration::from_secs(bound)));
        ended
            // a virtual machine has no fastboot: its end stands for it
            .then_some((began.elapsed().as_secs(), Where::Fastboot))
            .ok_or_else(|| format!("the machine still ran {bound} s on"))
    }
}

/// The phone's partitions as the case names them.
fn real_disks(case: &Case, facts: &Facts) -> Result<Vec<Lun>, String> {
    let read_off = std::fs::read_to_string(&facts.read_off)
        .map_err(|e| format!("{}: {e}", facts.read_off.display()))?;
    let mut disks = layout(&read_off, &["userdata", "boot"])?;
    if let Some(name) = case.real_name {
        let part = disks
            .iter_mut()
            .flat_map(|lun| &mut lun.parts)
            .find(|p| p.name != "boot" && p.name != "userdata")
            .ok_or("no neighbour to rename")?;
        part.name = name.to_string();
    }
    Ok(disks)
}

/// Each file's length and the moment it was last written.
fn as_they_are(files: &[PathBuf]) -> Result<Vec<(u64, std::time::SystemTime)>, String> {
    files
        .iter()
        .map(|f| {
            let meta = std::fs::metadata(f).map_err(|e| format!("{}: {e}", f.display()))?;
            let at = meta
                .modified()
                .map_err(|e| format!("{}: {e}", f.display()))?;
            Ok((meta.len(), at))
        })
        .collect()
}

fn one(case: &Case, work: &Path, mut plan: Plan) -> Result<bool, String> {
    let facts = Facts::from_device()?;
    let dir = work.join(case.name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let image = writer_image(SERIAL, (44, facts.shell_port));
    std::env::set_current_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    isolation::prepare(&facts.address)?;
    let disks = real_disks(case, &facts)?;
    let files = Files::make(&dir, &facts.d_image, None)?;
    let drives = Disks::make(&dir, &disks, DiskAs::AsThePhone, &files)?.luns;
    let before = as_they_are(&drives)?;
    // the good run writes the real root image; the others are about a stop, which a small one of the same label
    // reaches in a fraction of the time
    if case.name != "good" {
        let small = dir.join("small-root");
        std::fs::create_dir_all(&small).map_err(|e| format!("{}: {e}", small.display()))?;
        plan.rootfs = labelled_root(&small, &plan.ext4_label, 128)?;
        plan.rootfs_sha256 = sha256_of(
            &std::fs::read(&plan.rootfs).map_err(|e| format!("{}: {e}", plan.rootfs.display()))?,
        );
    }
    (case.plan)(&mut plan);
    plan.back_on = Some(vec!["true".into()]);
    plan.tool_wait = EMULATED_TOOL_WAIT;
    println!("CASE {}: {}", case.name, case.what);
    println!("  command: rehearse-vm run --case {}", case.name);
    let vm = Vm {
        case,
        facts,
        plan: plan.clone(),
        image,
        drives: drives.clone(),
        work: dir.clone(),
        machine: RefCell::new(None),
        began: Instant::now(),
        seen: Cell::new(0),
        pushes: Cell::new(0),
        tools: Cell::new(0),
        written: Cell::new(0),
        kept: RefCell::default(),
    };
    let (letter, _) = course::run(&vm, &plan, case.stage);
    vm.count();
    if let Some(mut machine) = vm.machine.borrow_mut().take() {
        machine.kill();
    }
    let untouched = as_they_are(&drives)? == before && vm.written.get() == 0;
    let (pushes, tools) = (vm.pushes.get(), vm.tools.get());
    let mut wrong = Vec::new();
    if letter != case.letter {
        wrong.push(format!(
            "the letter is {}, not {}",
            letter.letter(),
            case.letter.letter()
        ));
    }
    if case.pushes.is_some_and(|most| pushes > most) {
        wrong.push(format!("{pushes} files were pushed to W"));
    }
    if case.tools.is_some_and(|most| tools != most) {
        wrong.push(format!("the tool was started {tools} times"));
    }
    if untouched == case.writes {
        wrong.push(format!(
            "seen from outside, the real disks were {}written",
            if untouched { "not " } else { "" }
        ));
    }
    println!(
        "  seen from outside: {pushes} files pushed to W, the tool started {tools} times, the real disks' images {}",
        if untouched {
            "as they were (QEMU counted no write, no discard)"
        } else {
            "WRITTEN"
        }
    );
    println!(
        "  CASE {} {}",
        case.name,
        if wrong.is_empty() {
            "PASSED".to_string()
        } else {
            format!("FAILED: {}", wrong.join("; "))
        }
    );
    for file in drives.iter().chain([&dir.join("set/rootfs.img")]) {
        let _ = std::fs::remove_file(file);
    }
    Ok(wrong.is_empty())
}

fn line() -> Result<ExitCode, String> {
    let mut plan = {
        std::env::set_current_dir(repository()).map_err(|e| e.to_string())?;
        plan_from_device()
    };
    let resolved = Contract::parse_and_lint(OnProblems::FailOnError);
    let command = Contract::COMMAND.get_from(&resolved);
    let case = Contract::CASE.get_from(&resolved);
    let work = Contract::WORK.get_from(&resolved);
    let losetup = Contract::LOSETUP.get_from(&resolved);
    let home = std::env::var("HOME").map_err(|_| "HOME is not set")?;
    let work = work.map_or_else(
        || PathBuf::from(home).join(".cache/surya-rehearse-vm"),
        PathBuf::from,
    );
    let chosen: Vec<&Case> = CASES
        .iter()
        .filter(|c| case.as_deref().is_none_or(|n| n == c.name))
        .collect();
    if chosen.is_empty() {
        return Err(format!("no case {}", case.unwrap_or_default()));
    }
    match command.as_deref() {
        Some("one") => {
            plan.losetup = losetup.ok_or("one needs --losetup")?.into();
            let passed = one(chosen[0], &work, plan)?;
            Ok(if passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Some("run") => {
            fetch_the_programs(&mut plan)?;
            let itself = std::env::current_exe().map_err(|e| e.to_string())?;
            let mut failed = 0;
            for case in &chosen {
                let status = isolation::command(&itself)
                    .args(["one", "--case", case.name, "--work"])
                    .arg(&work)
                    .arg("--losetup")
                    .arg(&plan.losetup)
                    .stdin(Stdio::null())
                    .status()
                    .map_err(|e| format!("unshare: {e}"))?;
                failed += u32::from(!status.success());
            }
            println!("{} cases, {failed} failed", chosen.len());
            Ok(if failed == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        _ => Err("run or one".into()),
    }
}

fn main() -> ExitCode {
    if let Some(code) = stand_in() {
        return code;
    }
    line().unwrap_or_else(|why| {
        eprintln!("rehearse-vm: {why}");
        ExitCode::FAILURE
    })
}
