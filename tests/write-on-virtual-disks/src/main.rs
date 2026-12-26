//! surya's write of `boot` and `userdata`, tried on a virtual machine (procedures/first-write.md; item
//! surya-write-read-back). Each case: a disk of the phone's partitions is made, the writer is started from memory and
//! the tool run on it, the machine is killed where the case says, D is started on the same disk, and what was seen is
//! judged. No phone is asked anything.

mod cli;

use cli::{Line, Rest};
use std::process::{ExitCode, Stdio};
use write_vm::cases::Case;
use write_vm::facts::{default_boot_image, Facts};
use write_vm::one_case::{self, Asked, Outcome};
use write_vm::starts::{self, Start};
use write_vm::{isolation, tool};

const NOT_RUN: u8 = 3;

fn main() -> ExitCode {
    if tool::called_as_fastboot() {
        return tool::stand_in_fastboot();
    }
    let done = cli::line().and_then(|line| match line {
        Line::Help => {
            print!("{}", cli::usage());
            Ok(0)
        }
        Line::Run { cases, rest } => every_case_in_a_world_of_its_own(&cases, &rest),
        Line::One { case, rest } => this_case_in_this_world(case, &rest),
        Line::Starts { starts, rest } => each_start_in_a_world_of_its_own(&starts, &rest),
        Line::StartOne { start, rest } => this_start_in_this_world(start, &rest),
    });
    match done {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("surya-write-on-virtual-disks: {why}");
            ExitCode::from(1)
        }
    }
}

fn every_case_in_a_world_of_its_own(cases: &[&Case], rest: &Rest) -> Result<u8, String> {
    let itself = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let (mut failed, mut not_run) = (0, 0);
    for case in cases {
        let dir = a_folder_of_its_own(case, rest)?;
        let mut world = isolation::command(&itself);
        world
            .args(["one", "--case", case.name, "--work"])
            .arg(&rest.work)
            .stdin(Stdio::null());
        for (flag, file) in [
            ("--tool", &rest.tool),
            ("--rootfs", &rest.rootfs),
            ("--petter", &rest.petter),
            ("--finder", &rest.finder),
        ] {
            if let Some(file) = file {
                world.arg(flag).arg(file);
            }
        }
        let status = world.status().map_err(|e| format!("unshare: {e}"))?;
        match status.code() {
            Some(0) => {}
            Some(3) => not_run += 1,
            _ => failed += 1,
        }
        remove_the_disks(&dir)?;
    }
    println!(
        "{} cases: {} passed, {failed} failed, {not_run} not run",
        cases.len(),
        cases.len() - failed - not_run
    );
    Ok(match (failed, not_run) {
        (0, 0) => 0,
        (0, _) => NOT_RUN,
        _ => 1,
    })
}

fn a_folder_of_its_own(case: &Case, rest: &Rest) -> Result<std::path::PathBuf, String> {
    let dir = rest.work.join(case.name);
    let io = |e: std::io::Error| format!("{}: {e}", dir.display());
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(io)?;
    }
    std::fs::create_dir_all(&dir).map_err(io)?;
    Ok(dir)
}

/// The disks, the images and the ramdisks go; the consoles, the plan and the tool's words stay.
fn remove_the_disks(dir: &std::path::Path) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", dir.display());
    for entry in std::fs::read_dir(dir).map_err(io)? {
        let path = entry.map_err(io)?.path();
        if path
            .extension()
            .is_some_and(|e| e == "img" || e == "ramdisk")
        {
            std::fs::remove_file(&path).map_err(io)?;
        }
    }
    Ok(())
}

fn this_case_in_this_world(case: &Case, rest: &Rest) -> Result<u8, String> {
    let dir = rest.work.join(case.name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::env::set_current_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let asked = Asked {
        case,
        tool: rest.tool.clone(),
        rootfs: rest.rootfs.clone(),
        petter: rest.petter.clone(),
        finder: rest.finder.clone(),
        itself: std::env::current_exe().map_err(|e| format!("this program: {e}"))?,
        dir,
    };
    let outcome = Facts::from_device().and_then(|facts| one_case::run(&asked, &facts));
    Ok(say(case, outcome))
}

fn say(case: &Case, outcome: Result<Outcome, String>) -> u8 {
    let name = case.name;
    let code = match outcome {
        Ok(Outcome::Passed) => {
            println!("{name}: passed");
            0
        }
        Ok(Outcome::NotRun(why)) => {
            println!("{name}: not run: {why}");
            NOT_RUN
        }
        Ok(Outcome::Failed(failed)) => {
            println!("{name}: FAILED");
            for what in failed {
                println!("    {what}");
            }
            1
        }
        Err(why) => {
            println!("{name}: FAILED: the harness could not: {why}");
            1
        }
    };
    println!("    must be seen: {}", case.must_see);
    println!("    not shown here: {}", case.not_shown);
    code
}

fn each_start_in_a_world_of_its_own(starts: &[&Start], rest: &Rest) -> Result<u8, String> {
    let itself = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let root = rest.rootfs.as_ref().ok_or("starts needs --rootfs")?;
    let mut failed = 0;
    for start in starts {
        let status = isolation::command(&itself)
            .args(["start-one", "--case", start.name])
            .arg("--rootfs")
            .arg(root)
            .arg("--work")
            .arg(&rest.work)
            .args(
                rest.watched
                    .iter()
                    .flat_map(|s| ["--watched".into(), s.to_string()]),
            )
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("unshare: {e}"))?;
        failed += usize::from(!status.success());
    }
    println!("{} of {} starts failed", failed, starts.len());
    Ok(u8::from(failed > 0))
}

fn this_start_in_this_world(start: &Start, rest: &Rest) -> Result<u8, String> {
    let dir = rest.work.join(start.name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::env::set_current_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let facts = Facts::from_device()?;
    isolation::prepare(&facts.address)?;
    let root = rest.rootfs.as_ref().ok_or("start-one needs --rootfs")?;
    let start = &Start {
        watched: rest.watched.unwrap_or(start.watched),
        ..*start
    };
    let seen = starts::run(start, &facts, &default_boot_image()?, root, &dir)?;
    let missed = starts::judge(start, &seen);
    let verdict = if missed.is_empty() {
        "passed"
    } else {
        "FAILED"
    };
    println!(
        "{}: {verdict} - {:?}, {} s, entered {}, {} bytes written, userdata unchanged {}, sshd {}",
        start.name,
        seen.end,
        seen.seconds,
        seen.entered,
        seen.written,
        seen.userdata_unchanged,
        seen.sshd,
    );
    for what in &missed {
        println!("    {what}");
    }
    for file in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        if file.path().extension().is_some_and(|e| e == "img") {
            let _ = std::fs::remove_file(file.path());
        }
    }
    Ok(u8::from(!missed.is_empty()))
}
