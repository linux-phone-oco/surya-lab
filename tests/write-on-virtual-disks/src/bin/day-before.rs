//! `write-day.rs` itself, unchanged (the binary `write-day-as-kept`), and the pinned image-install, run as the keeper
//! runs them, in a world with no way to a phone: `fastboot` and `lpoco` on the program's PATH are this program standing
//! in, the writer is the real image in the virtual machine at the address both dial, and HOME is a folder of the case.
//! The disks start as the phone's: D on `boot`, the root [procedures.surya-on-userdata] declares on `userdata`.
//!
//!   cargo run --release --bin day-before -- whole|reading-fails|start-fails
//!   cargo run --release --bin day-before -- prove-equal|prove-changed|same-written|same-left-out
//!   cargo run --release --bin day-before -- cut-then-again|tool-killed-then-again|way-back|check-fails
//!
//! The stage `before` has two ways home, and each of the first three cases proves one:
//! `whole`: undisturbed; the stage's own word after the reading. `reading-fails`: the writer refuses one sum after
//! others were taken; the stage's own word again, told whatever was found. `start-fails`: the writer comes up and
//! `fastboot boot` then says it failed, so the stage's own word is never reached; the way back (write-day.rs's
//! `way_back` for `before`) tells the word.
//!
//! That `start-fails` can tell is shown once by hand: with that `way_back` taken out of write-day.rs and the binary
//! built again, it must fail, the writer ending by its lapse.
//!
//! The others run `--stage before` for the baseline, then the day's write on the day's own plan and `--stage prove`:
//! `prove-equal`: the proven root written, all equal, the write shown, W ends by the plain restart. `prove-changed`: a
//! byte of `userdata` and one of `persist` changed after the write, W ends by the word. `same-written` and
//! `same-left-out`: the root already on `userdata` is written over itself (the way back's folder) or not at all; the
//! comparisons are equal in both, and only image-install's log tells them apart. `cut-then-again` and
//! `tool-killed-then-again`: the writer or image-install is killed while `userdata` is written, the same plan is run
//! again on the same baseline. `way-back`: the new root written, a second `before` refused, the way back's folder made
//! current, a cut write of it, and the write again. `check-fails`: a check that fails before anything changes ends by
//! the word, and `boot` is not written.
//!
//! `app-dies`: image-install's write of the proven root and `--stage after` beside it, each started over the bridge
//! (`write_vm::app`); the app dies once `userdata` is partly written. The write must end whole, and `after`, D
//! answered, compare, prove and restart, and say so in their files. `app-dies-no-bridge`, its control: the same
//! with pipes, where `after` must fall at its first word.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};
use surya_steps::from_memory_rig::{image_connection, Image};
use write_vm::app::{self, Session};
use write_vm::cases::DiskAs;
use write_vm::disk::{Disks, Files};
use write_vm::facts::{sha256_hex, Facts};
use write_vm::layout::layout;
use write_vm::machine::{ramdisk, Drive, Machine, Others};
use write_vm::{isolation, starts};

/// The case's folder, where the stand-ins and the course leave each other word.
const CASE: &str = "DAY_BEFORE_CASE";
/// Set in the world of its own.
const INSIDE: &str = "DAY_BEFORE_INSIDE";
/// `reading-fails`, run on the writer: its `sha256sum` refuses the eighth sum asked of it and no other. The first is
/// the proof that `boot` is untouched, so six partitions are summed before the refused one. The fault is tried once,
/// and the count begun again.
const REFUSE_A_SUM: &str = r#"p=$(command -v sha256sum); case $p in /*) ;; *) p=/bin/sha256sum;; esac
rm -f $p; cat > $p <<'EOF'
#!/bin/sh
n=$(($(cat /tmp/sums 2>/dev/null) + 1)); echo $n > /tmp/sums
[ $n = 8 ] && exit 1
exec busybox sha256sum "$@"
EOF
chmod 755 $p; echo x | sha256sum > /dev/null; echo "@counted=$(cat /tmp/sums)"; rm /tmp/sums"#;
/// Seconds the machine is waited for after the program has ended: past the lease's reach of 115 s.
const END_S: u64 = 600;
/// Seconds one run of image-install may take here: an emulated machine takes its time over 512 MiB.
const WRITE_S: u64 = 3000;
/// Seconds D is given to start, hear the word and restart, and `after` to end without the bridge.
const D_S: u64 = 600;
/// Set for image-install and what it calls: its `fastboot` is the harness's, not the program's.
const TOOL: &str = "DAY_BEFORE_TOOL";
/// The first three are `--stage before`'s own; the others run it undisturbed for the baseline and go on.
const CASES: [&str; 13] = [
    "whole",
    "reading-fails",
    "start-fails",
    "prove-equal",
    "prove-changed",
    "same-written",
    "same-left-out",
    "cut-then-again",
    "tool-killed-then-again",
    "way-back",
    "check-fails",
    "app-dies",
    "app-dies-no-bridge",
];

fn case_dir() -> Result<PathBuf, String> {
    std::env::var_os(CASE)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{CASE} is not set"))
}

fn said(of: &Path) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", of.display())
}

/// `fastboot` as the program calls it: who is in fastboot. A writer that runs is a phone that is not.
fn fastboot(args: &[String]) -> Result<(), String> {
    let dir = case_dir()?;
    if args != ["devices"] {
        return Err(format!("this fastboot is a stand-in: {args:?}"));
    }
    if !dir.join("w.running").exists() {
        let serial = std::fs::read_to_string(dir.join("serial")).map_err(said(&dir))?;
        println!("{serial}\tfastboot");
    }
    Ok(())
}

/// `lpoco` as the program calls it: the lease held, the manifest read, the bootloader's values, and the start from
/// memory, which the course makes of the virtual machine.
fn lpoco(args: &[String]) -> Result<(), String> {
    let dir = case_dir()?;
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).map_err(said(&dir));
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["lab", "keeper", "status"] => println!("kept by {}, a stand-in", read("keeper")?),
        ["lab", "manifest", "check"] => {}
        ["lab", "fastboot", "getvar", "product"] => println!("{}", read("product")?),
        ["lab", "fastboot", "getvar", "serialno"] => println!("{}", read("serial")?),
        ["lab", "fastboot", "getvar", "battery-soc-ok"] => println!("yes"),
        ["lab", "fastboot", "getvar", "battery-voltage"] => println!("4300"),
        ["lab", "fastboot", "boot", "now", image] => {
            std::fs::write(dir.join("boot.asked"), image).map_err(said(&dir))?;
            let answer = dir.join("boot.answer");
            while !answer.exists() {
                std::thread::sleep(Duration::from_millis(200));
            }
            if read("boot.answer")? != "started" {
                return Err("the call was cut (a stand-in)".into());
            }
        }
        _ => return Err(format!("this lpoco is a stand-in: {args:?}")),
    }
    Ok(())
}

/// The stand-ins' folder for PATH, and the folder that is the program's HOME: the declared files are the lab
/// machine's own, read through links; what the program writes stays in the case.
fn lay_home(dir: &Path, device: &toml::Value) -> Result<(PathBuf, PathBuf), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).map_err(said(&bin))?;
    let link = |from: &Path, to: &Path| {
        std::fs::create_dir_all(to.parent().ok_or("no folder")?).map_err(said(to))?;
        std::os::unix::fs::symlink(from, to).map_err(said(to))
    };
    for name in ["fastboot", "lpoco"] {
        link(&me, &bin.join(name))?;
    }
    // none of these may reach the lab machine's own session
    for (name, stand_in) in [("systemd-inhibit", "true"), ("systemd-run", "false")] {
        let found = Path::new("/usr/bin").join(stand_in);
        link(&found, &bin.join(name))?;
    }
    let real = PathBuf::from(std::env::var_os("HOME").ok_or("HOME is not set")?);
    let home = dir.join("home");
    let text = |key: &str| {
        key.split('.')
            .try_fold(device, |table, part| table.get(part))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("device.toml says no {key}"))
    };
    let codename = text("device.codename")?;
    let devlab = format!(".local/share/devlab/{codename}");
    // every file the day's values name lies under these
    let data = home.join(&devlab);
    let held = real.join(&devlab);
    std::fs::create_dir_all(data.join("write")).map_err(said(&data))?;
    for entry in std::fs::read_dir(&held).map_err(said(&held))? {
        let name = entry.map_err(said(&held))?.file_name();
        if !matches!(name.to_str(), Some("write" | "write-day" | "read-off")) {
            link(&held.join(&name), &data.join(&name))?;
        }
    }
    let password = home.join(format!(".config/devlab/{codename}/password"));
    std::fs::create_dir_all(password.parent().ok_or("no folder")?).map_err(said(&password))?;
    std::fs::write(&password, "a stand-in\n").map_err(said(&password))?;
    Ok((bin, home))
}

/// D, the image `boot` holds, as the program's HOME names it.
fn d_image(device: &toml::Value, home: &Path) -> Result<PathBuf, String> {
    let d = device["procedures"]["surya-default-boot"]["image"]
        .as_str()
        .ok_or("no image of D is declared")?;
    Ok(PathBuf::from(d.replacen(
        '~',
        &home.display().to_string(),
        1,
    )))
}

/// The virtual disks as `before` must find them: `boot` holds the kept image, `vbmeta` its flags, `dtbo` is zero.
/// With them, the number of partitions the day does not write.
fn lay_disks(
    dir: &Path,
    facts: &Facts,
    device: &toml::Value,
    home: &Path,
) -> Result<(Disks, usize), String> {
    let read_off = std::fs::read_to_string(&facts.read_off).map_err(said(&facts.read_off))?;
    // every partition the day asks for is on the virtual disks, each with its neighbours
    let mut held = vec!["userdata", "boot"];
    let must = device["procedures"]["surya-write-day"]["must_be_there"]
        .as_str()
        .ok_or("no partitions are declared that must be there")?;
    held.extend(
        must.split_whitespace()
            .filter(|p| !matches!(*p, "userdata" | "boot")),
    );
    let layout = layout(&read_off, &held)?;
    let files = Files::make(dir, &facts.d_image, None)?;
    let disks = Disks::make(dir, &layout, DiskAs::AsThePhone, &files)?;
    // the phone as it is: D ([procedures.surya-default-boot]) in `boot`, the declared root on `userdata`
    let d = d_image(device, home)?;
    disks.lay(&disks.slot("boot")?, &std::fs::read(&d).map_err(said(&d))?)?;
    let set = device["procedures"]["surya-on-userdata"]["set"]
        .as_str()
        .ok_or("no set is declared on userdata")?;
    let set = PathBuf::from(set.replacen('~', &home.display().to_string(), 1));
    let root = set.join("rootfs.img");
    disks.lay(
        &disks.slot("userdata")?,
        &std::fs::read(&root).map_err(said(&root))?,
    )?;

    let mut header = [0u8; 124];
    header[..4].copy_from_slice(b"AVB0");
    header[123] = 3;
    disks.lay(&disks.slot("vbmeta")?, &header)?;
    let dtbo = disks.slot("dtbo")?;
    let size = usize::try_from(dtbo.bytes).map_err(|e| e.to_string())?;
    disks.lay(&dtbo, &vec![0; size])?;
    // all of the layout but `userdata`, which the day writes
    let summed = layout.iter().map(|lun| lun.parts.len()).sum::<usize>() - 1;
    Ok((disks, summed))
}

/// The writer's image in the virtual machine, its shell answering.
fn start_writer(
    dir: &Path,
    name: &str,
    facts: &Facts,
    disks: &Disks,
) -> Result<(Machine, Image), String> {
    let others = Others {
        petter: None,
        finder: None,
        ..Others::default()
    };
    let ramdisk = ramdisk(dir, name, &facts.writer_image, &facts.modules, others)?;
    let mut machine = Machine::start(facts, name, &ramdisk, &drives(disks))?;
    let net = facts.address.split('.').nth(2).and_then(|n| n.parse().ok());
    let shell = Image::new(
        "virtual",
        image_connection(net.ok_or("the writer's address")?, facts.shell_port, 60),
        osfact::lease::Lease {
            path: "/run/surya/lease".into(),
            reach: 115,
            period: 10,
            hard_limit: 4500,
        },
    );
    let until = Instant::now() + Duration::from_secs(240);
    // asked for a shell and not only for the port: the program dials the moment the start has answered
    while shell.answers(5).is_err() {
        if machine.ended() || Instant::now() > until {
            return Err("the writer's shell did not answer: see writer.console".into());
        }
    }
    Ok((machine, shell))
}

/// D as the bootloader starts it from `boot`, on the case's disks as they are now.
fn start_d(dir: &Path, facts: &Facts, disks: &Disks, image: &Path) -> Result<Machine, String> {
    // the machine has no USB controller, and D enters no root without a bound gadget
    let others = Others {
        gadget_stands_in: true,
        ..Others::default()
    };
    let ramdisk = ramdisk(dir, "d-after", image, &facts.modules, others)?;
    Machine::start(facts, "d-after", &ramdisk, &drives(disks))
}

/// The case's disks as the machine serves them.
fn drives(disks: &Disks) -> Vec<Drive> {
    disks
        .luns
        .iter()
        .map(|file| Drive {
            file: file.clone(),
            rate: None,
            refuses_at: None,
        })
        .collect()
}

/// What the machine wrote and discarded so far.
fn written(machine: &mut Machine) -> u64 {
    machine.counters().map_or(0, |counters| {
        counters
            .iter()
            .map(|c| c.written_bytes + c.discard_requests)
            .sum()
    })
}

struct Seen {
    passed: bool,
    by_word: bool,
    seconds_after_the_program: u64,
    baseline: bool,
    written: u64,
    /// all the program said
    said: String,
}

/// What the program must say in the case: that it went the way the case is about, and failed by its own fault.
fn must_say(case: &str) -> &'static [&'static str] {
    match case {
        "whole" => &["partitions read and kept"],
        "reading-fails" => &["stopped at step 3", ": it could not be read"],
        _ => &[
            "stopped at step 2",
            "lpoco lab fastboot boot now",
            "way back:",
        ],
    }
}

/// Runs the case; what is wrong with it is returned.
fn run_case(case: &str) -> Result<Vec<String>, String> {
    let facts = Facts::from_device()?;
    let repository = write_vm::facts::repository()
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let device: toml::Value =
        toml::from_str(&facts.declaration).map_err(|e| format!("device.toml: {e}"))?;
    isolation::prepare(&facts.address)?;
    let dir = case_dir()?;
    std::env::set_current_dir(&dir).map_err(said(&dir))?;
    let (bin, home) = lay_home(&dir, &device)?;
    for (name, key) in [
        ("serial", ["fastboot", "serial"].as_slice()),
        (
            "product",
            &["procedures", "surya-start-from-memory", "product"],
        ),
        (
            "keeper",
            &["procedures", "surya-start-from-memory", "keeper"],
        ),
    ] {
        let value = key
            .iter()
            .try_fold(&device, |table, part| table.get(part))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("device.toml says no {key:?}"))?;
        std::fs::write(dir.join(name), value).map_err(said(&dir))?;
    }
    let (disks, summed) = lay_disks(&dir, &facts, &device, &home)?;

    let program = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("write-day-as-kept");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").map_err(|e| e.to_string())?
    );
    let tool_bin = dir.join("tool-bin");
    std::fs::create_dir_all(&tool_bin).map_err(said(&tool_bin))?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    std::os::unix::fs::symlink(me, tool_bin.join("fastboot")).map_err(said(&tool_bin))?;
    let codename = device["device"]["codename"].as_str().ok_or("no codename")?;
    let pinned = device["procedures"]["surya-write-day"]["image_install"]
        .as_str()
        .ok_or("no image-install is declared")?;
    let image_install = PathBuf::from(pinned.replacen('~', &home.display().to_string(), 1));
    let kept = home.join(format!(".local/share/devlab/{codename}/write"));
    let home_of_d = home.clone();
    let world = World {
        dir: &dir,
        facts: &facts,
        word: word(&device)?,
        disks,
        program,
        repository,
        home,
        path,
        tool_bin,
        image_install,
        kept,
        d_image: d_image(&device, &home_of_d)?,
    };
    // the folders the keeper makes ahead of the phone, the way back's first
    let back = matches!(case, "same-written" | "same-left-out");
    world.alone("folder-back")?;
    if back {
        world.alone("back")?;
    } else {
        world.alone("folder")?;
    }

    let proving = !matches!(case, "whole" | "reading-fails" | "start-fails");
    let fault = if proving { "whole" } else { case };
    let before = world.run(world.stage("before"), "before", "writer", fault)?;
    let seen = Seen {
        passed: before.exit == Some(0),
        by_word: before.end == starts::End::Word,
        seconds_after_the_program: before.seconds_after_the_program,
        baseline: std::fs::read_dir(&world.kept)
            .map_err(said(&world.kept))?
            .filter_map(|e| e.ok())
            .any(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.starts_with("sums-before-"))
            }),
        written: before.written,
        said: before.said,
    };
    println!(
        "seen: passed {}, ended by the word {}, {} s after the program, baseline {}, written {}",
        seen.passed, seen.by_word, seen.seconds_after_the_program, seen.baseline, seen.written
    );
    let mut wrong = judge(fault, &seen);
    if proving && wrong.is_empty() {
        wrong = after_before(&world, case, summed)?;
    }
    Ok(wrong)
}

/// image-install's words for the keeper's run of `partition` on the plan in `day`.
fn tool_args(day: &Path, partition: &str) -> Vec<OsString> {
    // a way back's folder (the program's `way-back` mark) is planned with `--put-back`, as the page has its run
    let plan = if day.join("way-back").is_file() {
        "install-write-put-back.toml"
    } else {
        "install-write.toml"
    };
    let plan = day.join(plan).into_os_string();
    ["run".into(), "now".into(), "--plan".into(), plan]
        .into_iter()
        .chain(["--partition".into(), partition.into()])
        .collect()
}

/// `done` asked until it says yes, for at most `seconds`.
fn wait_for(
    seconds: u64,
    what: &str,
    mut done: impl FnMut() -> Result<bool, String>,
) -> Result<(), String> {
    let until = Instant::now() + Duration::from_secs(seconds);
    while !done()? {
        if Instant::now() > until {
            return Err(format!("waited {seconds} s for {what}"));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

/// One stage of the program beside the virtual machine.
struct World<'a> {
    dir: &'a Path,
    facts: &'a Facts,
    word: String,
    disks: Disks,
    program: PathBuf,
    repository: PathBuf,
    home: PathBuf,
    /// PATH of the program's stages
    path: String,
    /// PATH of image-install's, ahead of the system's
    tool_bin: PathBuf,
    image_install: PathBuf,
    /// [procedures.surya-way-back] write_runs, in the case's HOME
    kept: PathBuf,
    /// D, what `boot` holds
    d_image: PathBuf,
}

/// How one stage and its writer ended.
struct Ran {
    exit: Option<i32>,
    end: starts::End,
    seconds_after_the_program: u64,
    written: u64,
    /// all the program said
    said: String,
}

impl World<'_> {
    /// The program is run, its start from memory made of the machine `writer`, and both are waited to their end.
    /// `fault` is the `before` case whose fault is laid.
    fn run(
        &self,
        mut stage: Command,
        name: &str,
        writer: &str,
        fault: &str,
    ) -> Result<Ran, String> {
        let dir = self.dir;
        self.forget_the_last_start()?;
        let output = dir.join(format!("{name}.out"));
        let out = std::fs::File::create(&output).map_err(said(dir))?;
        let errors = out.try_clone().map_err(said(dir))?;
        let mut run = stage
            .stdout(out)
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("--stage {name}: {e}"))?;
        self.beside_the_writer(&output, writer, fault, || {
            let status = run.try_wait().map_err(|e| e.to_string())?;
            Ok(status.map(|status| status.code()))
        })
    }

    /// No start from memory asked before this is answered again.
    fn forget_the_last_start(&self) -> Result<(), String> {
        for last in ["boot.asked", "boot.answer"] {
            let last = self.dir.join(last);
            if last.exists() {
                std::fs::remove_file(&last).map_err(said(&last))?;
            }
        }
        Ok(())
    }

    /// The writer's part while a stage runs, its words in `output`: `ended` says the stage's exit once it has ended.
    fn beside_the_writer(
        &self,
        output: &Path,
        writer: &str,
        fault: &str,
        mut ended_with: impl FnMut() -> Result<Option<Option<i32>>, String>,
    ) -> Result<Ran, String> {
        let dir = self.dir;
        let mut machine: Option<Machine> = None;
        let (mut ended, mut most_written) = (false, 0);
        let status = loop {
            let asked = dir.join("boot.asked");
            if machine.is_none() && asked.exists() {
                let image = std::fs::read(std::fs::read_to_string(&asked).map_err(said(&asked))?)
                    .map_err(said(&asked))?;
                if sha256_hex(&image) != self.facts.writer_sha256 {
                    return Err("the image asked to be started is not the writer".into());
                }
                std::fs::write(dir.join("w.running"), "").map_err(said(dir))?;
                let (up, shell) = start_writer(dir, writer, self.facts, &self.disks)?;
                machine = Some(up);
                println!("the writer is up");
                if fault == "reading-fails" {
                    if !shell.shell(REFUSE_A_SUM, 60)?.contains("@counted=1") {
                        return Err(
                            "the writer's sha256sum was not replaced: the fault is not laid".into(),
                        );
                    }
                    println!("the writer refuses its eighth sum");
                }
                let answer = if fault == "start-fails" {
                    "failed"
                } else {
                    "started"
                };
                std::fs::write(dir.join("boot.answer"), answer).map_err(said(dir))?;
            }
            if let Some(machine) = machine.as_mut() {
                most_written = most_written.max(written(machine));
                if !ended && machine.ended() {
                    ended = true;
                    std::fs::remove_file(dir.join("w.running")).map_err(said(dir))?;
                    println!("the writer has ended");
                }
            }
            if let Some(exit) = ended_with()? {
                break exit;
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        let program_ended = Instant::now();
        let said_all = std::fs::read_to_string(output).map_err(said(output))?;
        print!("{said_all}");
        let mut machine = machine.ok_or("the program started no writer")?;
        if !machine.ends_within(Duration::from_secs(END_S)) {
            return Err(format!(
                "the writer still ran {END_S} s after the program had ended"
            ));
        }
        // the program may have ended first: the next stage's stand-in fastboot must see surya again
        if !ended {
            std::fs::remove_file(dir.join("w.running")).map_err(said(dir))?;
        }
        let (end, _) = starts::end_of(&machine.console(), true, &self.word);
        Ok(Ran {
            exit: status,
            end,
            seconds_after_the_program: program_ended.elapsed().as_secs(),
            written: most_written,
            said: said_all,
        })
    }
}

/// The word `--to-fastboot` gives the bootloader, as the writer's console says it.
fn word(device: &toml::Value) -> Result<String, String> {
    device["procedures"]["surya-way-to-fastboot"]["word"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "device.toml says no word".into())
}

/// What a `before` case must show.
fn judge(case: &str, seen: &Seen) -> Vec<String> {
    let whole = case == "whole";
    let mut wrong = Vec::new();
    if seen.passed != whole {
        wrong.push(format!("the program passed: {}", seen.passed));
    }
    if !seen.by_word {
        wrong.push("the writer did not end by the word for fastboot".into());
    }
    if seen.baseline != whole {
        wrong.push(format!("a baseline is kept: {}", seen.baseline));
    }
    if seen.written != 0 {
        wrong.push(format!("the disks were written: {}", seen.written));
    }
    for words in must_say(case) {
        if !seen.said.contains(words) {
            wrong.push(format!("the program does not say: {words}"));
        }
    }
    wrong
}

/// What a `prove` must show: the program's record, how the writer ended, and nothing written by it.
struct Proved {
    /// the program passes: all is equal and the write is shown
    passes: bool,
    userdata: bool,
    not_equal: &'static str,
    /// words the program must say beside those of the comparison
    also: &'static str,
}

const EQUAL: Proved = Proved {
    passes: true,
    userdata: true,
    not_equal: "none",
    also: "the write in install.log: shown",
};

/// `summed` is the number of partitions on the virtual disks that the day does not write.
fn judge_proof(expect: &Proved, summed: usize, ran: &Ran) -> Vec<String> {
    let mut wrong = Vec::new();
    let exit = i32::from(!expect.passes);
    if ran.exit != Some(exit) {
        wrong.push(format!("the program ended with {:?}, not {exit}", ran.exit));
    }
    if ran.said.contains("steps passed") != expect.passes {
        wrong.push("the program says all steps passed only where all is equal".into());
    }
    let end = if expect.passes {
        starts::End::Plain
    } else {
        starts::End::Word
    };
    if ran.end != end {
        wrong.push(format!("the writer ended {:?}, not {end:?}", ran.end));
    }
    // a plain restart that was not heard is a lapse 115 s later, which looks the same on the console
    if expect.passes && ran.seconds_after_the_program >= 60 {
        wrong.push("the writer ended only by its lapse".into());
    }
    if ran.written != 0 {
        wrong.push(format!("the disks were written: {}", ran.written));
    }
    let userdata = if expect.userdata {
        "proof userdata: equal"
    } else {
        "proof userdata: NOT equal"
    };
    // to the line's end: a longer list of names holds the shorter one
    let compared = format!(
        "partitions compared: {summed}; not equal: {}\n",
        expect.not_equal
    );
    for words in [
        userdata,
        &compared,
        "baseline: sums-before-",
        "vbmeta flags 3: yes",
        "dtbo all zero: yes",
        expect.also,
    ] {
        if !ran.said.contains(words) {
            wrong.push(format!("the program does not say: {words:?}"));
        }
    }
    wrong
}

/// What a run of image-install is cut by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cut {
    None,
    /// the writer's machine killed while `userdata` is written
    Machine,
    /// image-install killed while `userdata` is written; the writer is left to its lapse
    Tool,
}

/// How one run of image-install and its writer ended.
struct Wrote {
    ok: bool,
    end: starts::End,
    written: u64,
    said: String,
}

/// Bytes written to the disks after which a run is cut: past the clearing, well inside the stream of a 512 MiB root.
const CUT_AT: u64 = 64 << 20;

impl World<'_> {
    /// image-install, the pinned one, on the current folder's plan as the keeper runs it, on a writer started anew.
    /// `prepare` is run in the writer's shell first.
    fn write(
        &self,
        name: &str,
        partition: &str,
        prepare: Option<&str>,
        cut: Cut,
    ) -> Result<Wrote, String> {
        let dir = self.dir;
        let day = self.current()?;
        let (mut machine, shell) =
            start_writer(dir, &format!("writer-{name}"), self.facts, &self.disks)?;
        if let Some(command) = prepare {
            println!("{}", shell.shell(command, 60)?);
        }
        let output = dir.join(format!("{name}.out"));
        let out = std::fs::File::create(&output).map_err(said(dir))?;
        let errors = out.try_clone().map_err(said(dir))?;
        let mut command = Command::new(&self.image_install);
        command.args(tool_args(&day, partition));
        self.as_the_tool_runs(&mut command);
        let mut tool = command
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("image-install: {e}"))?;
        let until = Instant::now() + Duration::from_secs(WRITE_S);
        let (mut most_written, mut cut_made) = (0, false);
        let status = loop {
            if let Some(counters) = machine.counters() {
                let now: u64 = counters.iter().map(|c| c.written_bytes).sum();
                most_written = most_written.max(now);
            }
            if !cut_made && cut != Cut::None && most_written >= CUT_AT {
                cut_made = true;
                if cut == Cut::Machine {
                    machine.kill();
                    println!("the writer is killed after {most_written} bytes");
                } else {
                    tool.kill().map_err(|e| e.to_string())?;
                    println!("image-install is killed after {most_written} bytes");
                }
            }
            if let Some(status) = tool.try_wait().map_err(|e| e.to_string())? {
                break status;
            }
            if Instant::now() > until {
                let _ = tool.kill();
                return Err(format!("image-install still ran after {WRITE_S} s"));
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        if cut != Cut::None && !cut_made {
            return Err("the case was not made: the run ended before the point of the cut".into());
        }
        if !machine.ends_within(Duration::from_secs(END_S)) {
            return Err(format!(
                "the writer still ran {END_S} s after image-install"
            ));
        }
        let said_all = std::fs::read_to_string(&output).map_err(said(&output))?;
        print!("{said_all}");
        let (end, _) = starts::end_of(&machine.console(), true, &self.word);
        Ok(Wrote {
            ok: status.success(),
            end,
            written: most_written,
            said: said_all,
        })
    }

    /// The environment and folder image-install runs in.
    fn as_the_tool_runs(&self, command: &mut Command) {
        command
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", self.tool_bin.display()))
            .env("HOME", &self.home)
            .env("XIAOMI_SURYA_SERIAL", "NO-PHONE-virtual-machine")
            .env(TOOL, "yes")
            .current_dir(self.dir);
    }

    /// The folder `current` names.
    fn current(&self) -> Result<PathBuf, String> {
        let name = std::fs::read_to_string(self.kept.join("current")).map_err(said(&self.kept))?;
        Ok(self.kept.join(name.trim()))
    }

    /// A stage of the program that must pass without a writer.
    fn alone(&self, name: &str) -> Result<(), String> {
        let status = self.stage(name).status().map_err(|e| e.to_string())?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| format!("`--stage {name}` failed"))
    }

    fn stage(&self, name: &str) -> Command {
        let mut command = Command::new(&self.program);
        command.args(self.stage_args(name)).stdin(Stdio::null());
        self.as_the_program_runs(&mut command);
        command
    }

    fn stage_args(&self, name: &str) -> Vec<OsString> {
        let log = self.dir.join(format!("{name}.log"));
        ["--stage", name, "--log"]
            .into_iter()
            .map(OsString::from)
            .chain([log.into_os_string()])
            .collect()
    }

    /// The environment and folder the day's program runs in.
    fn as_the_program_runs(&self, command: &mut Command) {
        command
            .current_dir(&self.repository)
            .env("HOME", &self.home)
            .env("PATH", &self.path);
    }

    /// `--stage after` and image-install's write of `userdata` beside it, each from a session of its own, and the app
    /// dies once `userdata` is partly written. Then the writer's lapse, D as the bootloader starts it, and whatever
    /// `after` goes on to.
    fn the_app_dies(&self, stdio: app::Stdio, summed: usize) -> Result<Vec<String>, String> {
        let dir = self.dir;
        let day = self.current()?;
        let (mut machine, _) = start_writer(dir, "writer-w1", self.facts, &self.disks)?;

        self.forget_the_last_start()?;
        let mut after_run = Command::new(&self.program);
        after_run.args(self.stage_args("after"));
        self.as_the_program_runs(&mut after_run);
        let mut after = Session::start(stdio, after_run, dir, "after")?;
        wait_for(120, "after to mark the log", || {
            Ok(day.join("install-log-from").exists() || after.status()?.is_some())
        })?;

        let mut write_run = Command::new(&self.image_install);
        write_run.args(tool_args(&day, "userdata"));
        self.as_the_tool_runs(&mut write_run);
        let mut write = Session::start(stdio, write_run, dir, "w1")?;
        let (mut most_written, mut app_died) = (0, false);
        wait_for(WRITE_S, "image-install to end", || {
            if let Some(counters) = machine.counters() {
                let now: u64 = counters.iter().map(|c| c.written_bytes).sum();
                most_written = most_written.max(now);
            }
            if !app_died && most_written >= CUT_AT {
                if after.status()?.is_some() || write.status()?.is_some() {
                    return Err(
                        "the case was not made: a run had ended before the app's death".into(),
                    );
                }
                after.app_dies()?;
                write.app_dies()?;
                app_died = true;
                println!("the app dies after {most_written} bytes");
            }
            Ok(write.status()?.is_some())
        })?;
        if !app_died {
            return Err("the case was not made: the run ended before the app's death".into());
        }
        if !machine.ends_within(Duration::from_secs(END_S)) {
            return Err(format!(
                "the writer still ran {END_S} s after image-install"
            ));
        }
        let (end, _) = starts::end_of(&machine.console(), true, &self.word);
        let status = write.status()?;
        let wrote = Wrote {
            ok: status == Some(0),
            end,
            written: most_written,
            said: std::fs::read_to_string(dir.join("w1.out")).map_err(said(dir))?,
        };
        println!(
            "image-install: status {status:?}, {} bytes, writer ended {:?}\n{}",
            wrote.written, wrote.end, wrote.said
        );

        let mut d = start_d(dir, self.facts, &self.disks, &self.d_image)?;
        if !d.ends_within(Duration::from_secs(D_S)) {
            return Err(format!(
                "D still ran {D_S} s after its start: see d-after.console"
            ));
        }
        let (d_end, entered) = starts::end_of(&d.console(), true, &self.facts.d_word);
        println!("D ended {d_end:?}, entered a root: {entered}");
        let mut wrong = Vec::new();
        if d_end != starts::End::Word || entered {
            wrong.push("D was not kept out of the root by the word".into());
        }
        match stdio {
            app::Stdio::Files => {
                wrong.extend(went_through(&wrote));
                wrong.extend(self.after_went_on(&mut after, summed)?);
            }
            app::Stdio::Pipes => wrong.extend(self.after_fell(&mut after)?),
        }
        Ok(wrong)
    }

    /// Over the bridge: `after` sums, proves, reads the log and restarts, and its files say so.
    fn after_went_on(&self, after: &mut Session, summed: usize) -> Result<Vec<String>, String> {
        let dir = self.dir;
        let output = dir.join("after.out");
        let proof = self.beside_the_writer(&output, "writer-after", "whole", || {
            Ok(after.status()?.map(Some))
        })?;
        println!(
            "seen: exit {:?}, ended {:?}, {} s after the program, written {}",
            proof.exit, proof.end, proof.seconds_after_the_program, proof.written
        );
        let mut wrong = judge_proof(&EQUAL, summed, &proof);
        if !proof.said.contains("D was told bootloader at its wait") {
            wrong.push("`after` does not say that it answered D".into());
        }
        for name in ["after.out", "after.log", "w1.out"] {
            let text = std::fs::read_to_string(dir.join(name)).map_err(said(dir))?;
            if text.contains("panicked") {
                wrong.push(format!("{name}: something panicked"));
            }
        }
        Ok(wrong)
    }

    /// Without the bridge the fault must show, or the case with it proves nothing: `after`, D answered, falls at the
    /// line it would say next, and proves nothing.
    fn after_fell(&self, after: &mut Session) -> Result<Vec<String>, String> {
        let dir = self.dir;
        let mut status = None;
        wait_for(D_S, "after to end without the bridge", || {
            status = after.status()?;
            Ok(status.is_some() || dir.join("boot.asked").exists())
        })?;
        let log = std::fs::read_to_string(dir.join("after.log")).map_err(said(dir))?;
        let record =
            std::fs::read_to_string(self.current()?.join("record.txt")).map_err(said(dir))?;
        println!("after: status {status:?}\n{record}{log}");
        let mut wrong = Vec::new();
        if status.is_none_or(|status| status == 0) {
            wrong.push("the fault did not show: `after` did not fail".into());
        }
        if !log.contains("panicked") {
            wrong.push("the fault did not show: nothing panicked".into());
        }
        // lpoco-attended's line (captured in this case's after.log): the fall is the dead app's, not another
        if !log.contains("not read any more (Broken pipe") {
            wrong.push("the fault did not show: the run did not find its words unread".into());
        }
        if record.contains("proof userdata") {
            wrong.push("the fault did not show: `after` proved the write".into());
        }
        Ok(wrong)
    }

    /// `--stage prove`, held against what it must show.
    fn prove(&self, expect: &Proved, summed: usize, name: &str) -> Result<Vec<String>, String> {
        let proof = self.run(
            self.stage("prove"),
            "prove",
            &format!("writer-{name}"),
            "whole",
        )?;
        println!(
            "seen: exit {:?}, ended {:?}, {} s after the program, written {}",
            proof.exit, proof.end, proof.seconds_after_the_program, proof.written
        );
        Ok(judge_proof(expect, summed, &proof))
    }

    /// The baselines kept, by name, each with its bytes.
    fn baselines(&self) -> Result<std::collections::BTreeMap<String, Vec<u8>>, String> {
        std::fs::read_dir(&self.kept)
            .map_err(said(&self.kept))?
            .filter_map(|e| e.ok())
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
            .filter(|(name, _)| name.starts_with("sums-before-"))
            .map(|(name, path)| Ok((name, std::fs::read(&path).map_err(said(&path))?)))
            .collect()
    }

    /// The same day's next write, as the planned day goes on: folders of its own and a `before` of its own, which passes
    /// and keeps a second baseline beside the first; then the proven root written and proven.
    fn the_new_root_follows(&self, summed: usize) -> Result<Vec<String>, String> {
        let first = self.baselines()?;
        self.alone("folder-back")?;
        self.alone("folder")?;
        let before = self.run(self.stage("before"), "before", "writer-again", "whole")?;
        let mut wrong = Vec::new();
        if before.exit != Some(0) {
            wrong.push(format!("the next write's `before` ended {:?}", before.exit));
        }
        let now = self.baselines()?;
        if first.len() != 1 || now.len() != 2 || first.iter().any(|(n, b)| now.get(n) != Some(b)) {
            wrong.push(format!(
                "the baselines are not the first as it was and one more: {:?}, then {:?}",
                first.keys().collect::<Vec<_>>(),
                now.keys().collect::<Vec<_>>()
            ));
        }
        wrong.extend(went_through(&self.write(
            "w2",
            "userdata",
            None,
            Cut::None,
        )?));
        wrong.extend(self.prove(&EQUAL, summed, "p2")?);
        Ok(wrong)
    }

    /// `userdata` begins with nothing that D would take for a root.
    fn no_root_on_userdata(&self) -> Result<Vec<String>, String> {
        let slot = self.disks.slot("userdata")?;
        Ok(if self.disks.block_is_zero(&slot, 0)? {
            Vec::new()
        } else {
            vec!["userdata's first block is not empty after the cut".into()]
        })
    }
}

/// A write that went through: image-install says so and stays in its writer (the declaration has no other `after`), so
/// the writer's lease lapses and it restarts plainly - into D on the phone, which `--stage after` answers.
fn went_through(wrote: &Wrote) -> Vec<String> {
    let mut wrong = Vec::new();
    if !wrote.ok {
        wrong.push("image-install failed".into());
    }
    if wrote.end != starts::End::Plain {
        wrong.push(format!(
            "its writer ended {:?}, not by its lapse",
            wrote.end
        ));
    }
    if wrote.written < CUT_AT {
        wrong.push(format!("only {} bytes were written", wrote.written));
    }
    wrong
}

/// The writer's `dd` made to refuse `iflag=fullblock`: a check of image-install's that fails before anything changes.
const DD_LACKS_FULLBLOCK: &str = r#"p=$(command -v dd); case $p in /*) ;; *) p=/bin/dd;; esac
rm -f $p; cat > $p <<'EOF'
#!/bin/sh
case "$*" in *iflag=fullblock*) echo "dd: invalid argument" >&2; exit 1;; esac
exec busybox dd "$@"
EOF
chmod 755 $p; echo "@restart2=$(command -v restart2)""#;

/// What the case does after its `before`.
fn after_before(world: &World, case: &str, summed: usize) -> Result<Vec<String>, String> {
    let mut wrong = Vec::new();
    match case {
        "prove-equal" | "same-written" => {
            wrong.extend(went_through(&world.write(
                "w1",
                "userdata",
                None,
                Cut::None,
            )?));
            wrong.extend(world.prove(&EQUAL, summed, "p1")?);
            if case == "same-written" {
                wrong.extend(world.the_new_root_follows(summed)?);
            }
        }
        // the root `userdata` holds already is what was to be written: only the log tells a write from none
        "same-left-out" => wrong.extend(world.prove(
            &Proved {
                passes: false,
                also: "the write in install.log: no write is shown",
                ..EQUAL
            },
            summed,
            "p1",
        )?),
        "prove-changed" => {
            wrong.extend(went_through(&world.write(
                "w1",
                "userdata",
                None,
                Cut::None,
            )?));
            let userdata = world.disks.slot("userdata")?;
            let length = std::fs::metadata(world.current()?.join("rootfs.img"))
                .map_err(said(world.dir))?
                .len();
            world.disks.flip(&userdata, length - 1)?;
            let persist = world.disks.slot("persist")?;
            world.disks.flip(&persist, persist.bytes - 1)?;
            wrong.extend(world.prove(
                &Proved {
                    passes: false,
                    userdata: false,
                    not_equal: "persist",
                    also: "partitions that must stay are not equal: persist",
                },
                summed,
                "p1",
            )?);
        }
        // a cut, then the same plan again on the same baseline, no `before` between them
        "cut-then-again" | "tool-killed-then-again" => {
            let cut = if case == "cut-then-again" {
                Cut::Machine
            } else {
                Cut::Tool
            };
            let cut_off = world.write("w1", "userdata", None, cut)?;
            if cut_off.ok {
                wrong.push("image-install passed though it was cut".into());
            }
            wrong.extend(world.no_root_on_userdata()?);
            wrong.extend(went_through(&world.write(
                "w2",
                "userdata",
                None,
                Cut::None,
            )?));
            wrong.extend(world.prove(&EQUAL, summed, "p1")?);
        }
        // the new root written, held against the old one, then the way back over a half-written and over a whole one
        "way-back" => {
            wrong.extend(went_through(&world.write(
                "w1",
                "userdata",
                None,
                Cut::None,
            )?));
            let again = world.run(world.stage("before"), "before", "writer-again", "whole")?;
            // a folder a write ran from is refused first; the day's baseline is never written over either way
            if again.exit == Some(0) || !again.said.contains("so no baseline is taken") {
                wrong.push(
                    "a second `before` after a write did not refuse to take a baseline".into(),
                );
            }
            wrong.extend(world.prove(&EQUAL, summed, "p1")?);
            world.alone("back")?;
            wrong.extend(world.prove(
                &Proved {
                    passes: false,
                    userdata: false,
                    also: "the write in install.log: no write is shown",
                    ..EQUAL
                },
                summed,
                "p2",
            )?);
            let cut_off = world.write("w2", "userdata", None, Cut::Machine)?;
            if cut_off.ok {
                wrong.push("image-install passed though it was cut".into());
            }
            wrong.extend(world.no_root_on_userdata()?);
            wrong.extend(went_through(&world.write(
                "w3",
                "userdata",
                None,
                Cut::None,
            )?));
            wrong.extend(world.prove(&EQUAL, summed, "p3")?);
        }
        // a check that fails before anything changes ends by the word, and `boot` cannot be asked for at all
        "check-fails" => {
            let failed = world.write("w1", "userdata", Some(DD_LACKS_FULLBLOCK), Cut::None)?;
            if failed.ok
                || failed.written != 0
                || failed.end != starts::End::Word
                || !failed.said.contains("NO dd with iflag=fullblock")
            {
                wrong.push(format!(
                    "a failed check: passed {}, {} bytes written, ended {:?}",
                    failed.ok, failed.written, failed.end
                ));
            }
            let boot = world.write("w2", "boot", None, Cut::None);
            match boot {
                // no writer is waited out where the tool refuses before it starts one
                Ok(boot) if !boot.ok && boot.written == 0 => {}
                Ok(_) => wrong.push("a run of `boot` was not refused".into()),
                Err(why) => println!("the run of boot: {why}"),
            }
        }
        "app-dies" => wrong.extend(world.the_app_dies(app::Stdio::Files, summed)?),
        "app-dies-no-bridge" => wrong.extend(world.the_app_dies(app::Stdio::Pipes, summed)?),
        _ => {}
    }
    Ok(wrong)
}

fn course(case: &str) -> Result<bool, String> {
    let wrong = run_case(case)?;
    for line in &wrong {
        println!("  WRONG: {line}");
    }
    println!(
        "{case}: {}",
        if wrong.is_empty() { "PASSED" } else { "FAILED" }
    );
    Ok(wrong.is_empty())
}

/// The case again in a world of its own, its folder new.
fn in_a_world(case: &str) -> Result<bool, String> {
    let root = std::env::var_os("AGENT_BUILD").ok_or("AGENT_BUILD is not set")?;
    let dir = Path::new(&root).join(format!("day-before/{case}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(said(&dir))?;
    }
    std::fs::create_dir_all(&dir).map_err(said(&dir))?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let status = isolation::command(&me)
        .arg(case)
        .env(CASE, &dir)
        .env(INSIDE, "yes")
        .status()
        .map_err(|e| format!("unshare: {e}"))?;
    Ok(status.success())
}

fn main() -> ExitCode {
    let mut args = std::env::args();
    let name = args.next().unwrap_or_default();
    let args: Vec<String> = args.collect();
    let done = match Path::new(&name).file_name().and_then(|n| n.to_str()) {
        // image-install's `fastboot` is the harness's stand-in, which takes a start from memory as done
        Some("fastboot") if std::env::var_os(TOOL).is_some() => {
            return write_vm::tool::stand_in_fastboot()
        }
        Some("fastboot") => fastboot(&args).map(|()| true),
        Some("lpoco") => lpoco(&args).map(|()| true),
        _ => match args.first().map(String::as_str) {
            Some(case) if CASES.contains(&case) => {
                if std::env::var_os(INSIDE).is_some() {
                    course(case)
                } else {
                    in_a_world(case)
                }
            }
            _ => Err(format!("day-before {}", CASES.join("|"))),
        },
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
