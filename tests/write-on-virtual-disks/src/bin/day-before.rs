//! `write-day.rs --stage before` itself, unchanged (the binary `write-day-as-kept`), run as the keeper runs it, in a
//! world with no way to a phone: `fastboot` and `lpoco` on its PATH are this program standing in, the writer is the
//! real image in the virtual machine at the address the program dials, and its HOME is a folder of the case. It shows
//! how the run ends: by the word for fastboot or by the writer's lapse, with a baseline kept or not, and that nothing
//! was written.
//!
//!   cargo run --release --bin day-before -- whole|reading-fails|start-fails
//!   cargo run --release --bin day-before -- prove-equal|prove-changed|prove-boot-only
//!
//! The stage has two ways home, and each case proves one:
//! `whole`: undisturbed; the stage's own word after the reading. `reading-fails`: the writer refuses one sum after
//! others were taken; the stage's own word again, told whatever was found. `start-fails`: the writer comes up and
//! `fastboot boot` then says it failed, so the stage's own word is never reached; the way back (write-day.rs's
//! `way_back` for `before`) tells the word.
//!
//! That `start-fails` can tell is shown once by hand: with that `way_back` taken out of write-day.rs and the binary
//! built again, it must fail, the writer ending by its lapse.
//!
//! The `prove` cases run `--stage before` for the baseline, lay on the disks what the day's writes would leave (D on
//! `boot`, the set's root on `userdata`, both from the day's folder; no write tool runs), and run `--stage prove`:
//! `prove-equal`: all equal, W ends by the plain restart. `prove-changed`: one byte of `persist` changed, W ends by
//! the word. `prove-boot-only`: `userdata` still the old one, the day's step between the two writes: everything
//! holds but `userdata`, W ends by the word, and the program ends with that state's own word and exit.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};
use surya_steps::from_memory_rig::{image_connection, Image};
use surya_steps::write_day::{BETWEEN_THE_WRITES, BETWEEN_THE_WRITES_SAYS};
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
/// The first three are `--stage before`'s own; the `prove` cases run it undisturbed for the baseline, then `prove`.
const CASES: [&str; 6] = [
    "whole",
    "reading-fails",
    "start-fails",
    "prove-equal",
    "prove-changed",
    "prove-boot-only",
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
    let kept = device["images"]["u-boot-huaxing"]["path"]
        .as_str()
        .ok_or("no kept boot image is declared")?;
    let codename = device["device"]["codename"].as_str().ok_or("no codename")?;
    let kept = home.join(format!(".local/share/devlab/{codename}/way-back/{kept}"));
    disks.lay(
        &disks.slot("boot")?,
        &std::fs::read(&kept).map_err(said(&kept))?,
    )?;
    let mut header = [0u8; 124];
    header[..4].copy_from_slice(b"AVB0");
    header[123] = 3;
    disks.lay(&disks.slot("vbmeta")?, &header)?;
    let dtbo = disks.slot("dtbo")?;
    let size = usize::try_from(dtbo.bytes).map_err(|e| e.to_string())?;
    disks.lay(&dtbo, &vec![0; size])?;
    // all of the layout but `boot` and `userdata`, which the day writes
    let summed = layout.iter().map(|lun| lun.parts.len()).sum::<usize>() - 2;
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
    let drives: Vec<Drive> = disks
        .luns
        .iter()
        .map(|file| Drive {
            file: file.clone(),
            rate: None,
            refuses_at: None,
        })
        .collect();
    let mut machine = Machine::start(facts, name, &ramdisk, &drives)?;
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
    let stage = |name: &str| {
        let mut command = Command::new(&program);
        command
            .args(["--stage", name, "--log"])
            .arg(dir.join(format!("{name}.log")))
            .current_dir(&repository)
            .env("HOME", &home)
            .env("PATH", &path)
            .stdin(Stdio::null());
        command
    };
    if !stage("folder")
        .status()
        .map_err(|e| e.to_string())?
        .success()
    {
        return Err("`--stage folder` failed".into());
    }

    let world = World {
        dir: &dir,
        facts: &facts,
        word: word(&device)?,
        disks,
    };
    let codename = device["device"]["codename"].as_str().ok_or("no codename")?;
    let kept = home.join(format!(".local/share/devlab/{codename}/write"));
    let proving = case.starts_with("prove");
    let fault = if proving { "whole" } else { case };
    let before = world.run(stage("before"), "before", "writer", fault)?;
    let seen = Seen {
        passed: before.exit == Some(0),
        by_word: before.end == starts::End::Word,
        seconds_after_the_program: before.seconds_after_the_program,
        baseline: std::fs::read_dir(&kept)
            .map_err(said(&kept))?
            .filter_map(|e| e.ok())
            .any(|e| e.path().is_file()),
        written: before.written,
        said: before.said,
    };
    println!(
        "seen: passed {}, ended by the word {}, {} s after the program, baseline {}, written {}",
        seen.passed, seen.by_word, seen.seconds_after_the_program, seen.baseline, seen.written
    );
    let wrong = judge(fault, &seen);
    if !proving || !wrong.is_empty() {
        return Ok(wrong);
    }

    // what the day's writes would have left, laid from the day's folder
    let day = std::fs::read_dir(&kept)
        .map_err(said(&kept))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.is_dir())
        .ok_or("there is no day's folder")?;
    let mut written = vec![("boot", "boot.img")];
    if case != "prove-boot-only" {
        written.push(("userdata", "rootfs.img"));
    }
    for (partition, file) in written {
        let file = day.join(file);
        let bytes = std::fs::read(&file).map_err(said(&file))?;
        world.disks.lay(&world.disks.slot(partition)?, &bytes)?;
    }
    // the last byte of each, where a sum of a part only would not look
    if case == "prove-changed" {
        for (partition, file) in [("boot", "boot.img"), ("userdata", "rootfs.img")] {
            let file = day.join(file);
            let length = std::fs::metadata(&file).map_err(said(&file))?.len();
            world
                .disks
                .flip(&world.disks.slot(partition)?, length - 1)?;
        }
        let persist = world.disks.slot("persist")?;
        world.disks.flip(&persist, persist.bytes - 1)?;
    }
    let proof = world.run(stage("prove"), "prove", "writer-prove", "whole")?;
    println!(
        "seen: exit {:?}, ended {:?}, {} s after the program, written {}",
        proof.exit, proof.end, proof.seconds_after_the_program, proof.written
    );
    Ok(judge_proof(case, summed, &proof))
}

/// One stage of the program beside the virtual machine.
struct World<'a> {
    dir: &'a Path,
    facts: &'a Facts,
    word: String,
    disks: Disks,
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
        for last in ["boot.asked", "boot.answer"] {
            let last = dir.join(last);
            if last.exists() {
                std::fs::remove_file(&last).map_err(said(&last))?;
            }
        }
        let output = dir.join(format!("{name}.out"));
        let out = std::fs::File::create(&output).map_err(said(dir))?;
        let errors = out.try_clone().map_err(said(dir))?;
        let mut run = stage
            .stdout(out)
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("--stage {name}: {e}"))?;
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
            if let Some(status) = run.try_wait().map_err(|e| e.to_string())? {
                break status;
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        let program_ended = Instant::now();
        let said_all = std::fs::read_to_string(&output).map_err(said(&output))?;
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
            exit: status.code(),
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

/// What a `prove` case must show: the program's record, how the writer ended, and nothing written. `summed` is the
/// number of partitions on the virtual disks that the day does not write.
fn judge_proof(case: &str, summed: usize, ran: &Ran) -> Vec<String> {
    let mut wrong = Vec::new();
    let equal = case == "prove-equal";
    let between = case == "prove-boot-only";
    let exit = match case {
        "prove-equal" => 0,
        "prove-boot-only" => BETWEEN_THE_WRITES,
        _ => 1,
    };
    if ran.exit != Some(exit) {
        wrong.push(format!("the program ended with {:?}, not {exit}", ran.exit));
    }
    if ran.said.contains("steps passed") != equal {
        wrong.push("the program says all steps passed only where all is equal".into());
    }
    if ran.said.contains(BETWEEN_THE_WRITES_SAYS) != between {
        wrong.push("the program says it stands between the two writes only where it does".into());
    }
    let end = if equal {
        starts::End::Plain
    } else {
        starts::End::Word
    };
    if ran.end != end {
        wrong.push(format!("the writer ended {:?}, not {end:?}", ran.end));
    }
    // a plain restart that was not heard is a lapse 115 s later, which looks the same on the console
    if equal && ran.seconds_after_the_program >= 60 {
        wrong.push("the writer ended only by its lapse".into());
    }
    if ran.written != 0 {
        wrong.push(format!("the disks were written: {}", ran.written));
    }
    let boot = if case == "prove-changed" {
        "proof boot: NOT equal"
    } else {
        "proof boot: equal"
    };
    let userdata = if equal {
        "proof userdata: equal"
    } else {
        "proof userdata: NOT equal"
    };
    // to the line's end: a longer list of names holds the shorter one
    let not_equal = if case == "prove-changed" {
        "persist"
    } else {
        "none"
    };
    let compared = format!("partitions compared: {summed}; not equal: {not_equal}\n");
    let mut must = vec![
        boot,
        userdata,
        &compared,
        "vbmeta flags 3: yes",
        "dtbo all zero: yes",
    ];
    match case {
        "prove-boot-only" => must.push("surya is in fastboot; no D was answered"),
        // the program stops at the comparison, ahead of its line on what is not proven
        "prove-changed" => must.push("partitions that must stay are not equal: persist"),
        _ => {}
    }
    for words in must {
        if !ran.said.contains(words) {
            wrong.push(format!("the program does not say: {words:?}"));
        }
    }
    wrong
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
