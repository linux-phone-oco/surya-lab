//! D started from storage, as the phone would start it from `boot` (item surya-starts-from-boot): on virtual disks laid
//! out as surya's, `userdata` holding a root or none, D's own ramdisk in the machine of `machine.rs`. Each case says how
//! the start must end; the machine's end stands for the restart, and `bootloader` on its console for the bootloader's
//! stand-in. No phone is asked anything.
//!
//! `init-hangs` and `without-sshd` end at the petter's window, as every root that renews no lease does: they say
//! something about their fault only where `good-root` stayed past the window on the same root image.
//!
//! What the machine is not: the bootloader (D is not started from `boot`), UFS, the USB gadget and the real watchdog.

use crate::disk::{Disks, Files};
use crate::facts::Facts;
use crate::layout::layout;
use crate::machine::{ramdisk, Drive, Machine, Others};
use crate::{cases::DiskAs, isolation};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// What `userdata` holds when D starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Userdata {
    /// the root image given, as it is
    Root,
    /// that root without a `/sbin/init`
    NoInit,
    /// that root whose init ends with status 1
    InitCrashes,
    /// that root whose init never ends and writes no lease
    InitHangs,
    /// that root with `ssh.service` masked
    NoSshd,
    /// that root with its journal left to be replayed
    Unclean,
    /// an ext4 of another label
    OtherLabel,
    /// the old system's: the captured head of surya's `userdata`
    OldSystem,
}

/// How a start ends, as the machine's console and life say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// restarted by the word `bootloader`: the bootloader's stand-in
    Word,
    /// a kernel panic restarted it, with no word
    Panic,
    /// restarted with no word and no panic
    Plain,
    /// still running when the case's time was over
    Running,
}

#[derive(Clone, Copy)]
pub struct Start {
    pub name: &'static str,
    pub userdata: Userdata,
    /// the lab machine answers D's wait with the word
    pub says_the_word: bool,
    pub ends: End,
    /// whether the root is handed over to
    pub entered: bool,
    /// seconds of the guest the start is watched
    pub watched: u64,
    /// what the console must hold: the init's own words for the way it took
    pub says: &'static str,
    pub why: &'static str,
}

/// The init's words when the finder found no root, or ended for the lab machine's word.
const NO_ROOT: &str = "no root entered: the finder ended";

const fn gives_up(name: &'static str, userdata: Userdata, why: &'static str) -> Start {
    Start {
        name,
        userdata,
        says_the_word: false,
        ends: End::Word,
        entered: false,
        watched: 240,
        says: NO_ROOT,
        why,
    }
}

const fn entered(name: &'static str, userdata: Userdata, ends: End, why: &'static str) -> Start {
    Start {
        name,
        userdata,
        says_the_word: false,
        ends,
        entered: true,
        watched: 420,
        says: "handing over",
        why,
    }
}

/// The guest's seconds the good root is watched: past the petter's window and past the old hard limit of 4500 s.
pub const LONG: u64 = 4700;

pub const STARTS: &[Start] = &[
    Start {
        watched: LONG,
        ..entered(
            "good-root",
            Userdata::Root,
            End::Running,
            "Debian is up by itself, stays past the window and past 4500 s; userdata is not written",
        )
    },
    entered(
        "init-hangs",
        Userdata::InitHangs,
        End::Word,
        "no lease is ever written: the petter falls back at its window",
    ),
    entered(
        "without-sshd",
        Userdata::NoSshd,
        End::Word,
        "the root does not say it is well: the petter falls back at its window",
    ),
    entered(
        "init-crashes",
        Userdata::InitCrashes,
        End::Panic,
        "PID 1 ends after the hand-over: a panic restarts with no word (lab-tools names it); D's wait catches the circle",
    ),
    Start {
        says: "refused, this init stays",
        ..gives_up(
            "no-init",
            Userdata::NoInit,
            "the hand-over is refused before anything is let go",
        )
    },
    gives_up("other-label", Userdata::OtherLabel, "no root of ours"),
    gives_up("old-system", Userdata::OldSystem, "no root of ours"),
    gives_up("unclean", Userdata::Unclean, "ours and unclean is no root"),
    Start {
        says_the_word: true,
        ..gives_up(
            "word-keeps-d-out",
            Userdata::Root,
            "the lab machine's word keeps D out of a root that is there",
        )
    },
];

/// What was seen of one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub end: End,
    pub entered: bool,
    /// seconds of the lab machine from the machine's start to its end, or the time watched
    pub seconds: u64,
    /// the console holds the start's `says`
    pub said: bool,
    /// bytes written to either LUN, by the machine's counters
    pub written: u64,
    /// `userdata`'s bytes are those it began with
    pub userdata_unchanged: bool,
    /// an sshd answered at D's address at the end (a root that runs on)
    pub sshd: bool,
}

pub fn judge(start: &Start, seen: &Seen) -> Vec<String> {
    let mut failed = Vec::new();
    if seen.end != start.ends {
        failed.push(format!("ended {:?}, not {:?}", seen.end, start.ends));
    }
    if seen.entered != start.entered {
        failed.push(match start.entered {
            true => "the root was not entered".into(),
            false => "the root was entered".into(),
        });
    }
    if !seen.said {
        failed.push(format!("the console does not say: {}", start.says));
    }
    if seen.written != 0 || !seen.userdata_unchanged {
        failed.push(format!(
            "storage was written: {} bytes, userdata unchanged: {}",
            seen.written, seen.userdata_unchanged
        ));
    }
    if start.ends == End::Running && !seen.sshd {
        failed.push("no sshd answered: Debian is not up".into());
    }
    failed
}

/// How the console says a start ended, and whether it was handed over.
pub fn end_of(console: &str, machine_ended: bool, word: &str) -> (End, bool) {
    let entered = console.contains("handing over - udhcpd");
    let end = if !machine_ended {
        End::Running
    } else if console.contains(&format!("Restarting system with command '{word}'")) {
        End::Word
    } else if console.contains("Kernel panic") {
        End::Panic
    } else {
        End::Plain
    };
    (end, entered)
}

fn debugfs(image: &Path, request: &str) -> Result<(), String> {
    let done = Command::new("debugfs")
        .args(["-w", "-R", request])
        .arg(image)
        .output()
        .map_err(|e| format!("debugfs: {e}"))?;
    let said = String::from_utf8_lossy(&done.stderr);
    // debugfs ends 0 whatever a request did: its errors are lines beside its banner
    let wrong = said.lines().any(|l| !l.starts_with("debugfs "));
    (done.status.success() && !wrong)
        .then_some(())
        .ok_or_else(|| format!("debugfs {request}: {said}"))
}

/// The root's init replaced by a shell script of that text.
fn init_is(dir: &Path, image: &Path, script: &str) -> Result<(), String> {
    let file = dir.join("init.sh");
    std::fs::write(&file, format!("#!/bin/sh\n{script}\n")).map_err(|e| format!("init: {e}"))?;
    debugfs(image, "rm /usr/sbin/init")?;
    debugfs(image, &format!("write {} /usr/sbin/init", file.display()))?;
    debugfs(image, "sif /usr/sbin/init mode 0100755")
}

/// The image that lies at `userdata`'s start, or none where what `Disks::make` put there stays.
fn content(dir: &Path, start: &Start, root: &Path) -> Result<Option<PathBuf>, String> {
    let image = dir.join("userdata.img");
    let copy = || {
        // sparse, so that a root of a GiB takes what it holds
        let done = Command::new("cp")
            .arg("--sparse=always")
            .arg(root)
            .arg(&image)
            .status()
            .map_err(|e| format!("cp: {e}"))?;
        done.success()
            .then_some(())
            .ok_or_else(|| format!("cp: {done}"))
    };
    match start.userdata {
        Userdata::OldSystem => return Ok(None),
        Userdata::OtherLabel => return crate::disk::labelled_root(dir, "other", 32).map(Some),
        Userdata::Root => copy()?,
        Userdata::NoInit => {
            copy()?;
            debugfs(&image, "rm /usr/sbin/init")?;
        }
        Userdata::InitCrashes => {
            copy()?;
            init_is(dir, &image, "exit 1")?;
        }
        Userdata::InitHangs => {
            copy()?;
            init_is(dir, &image, "while :; do sleep 3600; done")?;
        }
        Userdata::NoSshd => {
            copy()?;
            debugfs(&image, "symlink /etc/systemd/system/ssh.service /dev/null")?;
        }
        Userdata::Unclean => {
            copy()?;
            debugfs(&image, "feature needs_recovery")?;
        }
    }
    Ok(Some(image))
}

/// Everything of `image` that is not zeros written at `at` of `disk`.
fn put(image: &Path, disk: &Path, at: u64) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", disk.display());
    let mut from = std::fs::File::open(image).map_err(io)?;
    let to = std::fs::OpenOptions::new()
        .write(true)
        .open(disk)
        .map_err(io)?;
    let mut block = vec![0u8; 1 << 20];
    let mut offset = at;
    loop {
        let n = from.read(&mut block).map_err(io)?;
        if n == 0 {
            return Ok(());
        }
        // the old content must go: zeros are written too where the disk holds something
        to.write_all_at(&block[..n], offset).map_err(io)?;
        offset += n as u64;
    }
}

fn answer_sshd(address: &str) -> bool {
    let Ok(at) = format!("{address}:22").parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&at, Duration::from_secs(20)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    let mut banner = [0u8; 8];
    stream.read_exact(&mut banner).is_ok() && banner.starts_with(b"SSH-2.0")
}

fn say_the_word(facts: &Facts) -> bool {
    let Ok(at) = format!("{}:{}", facts.address, facts.d_port).parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&at, Duration::from_secs(5)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut line = [0u8; 512];
    if stream.read(&mut line).is_err() {
        return false;
    }
    stream
        .write_all(format!("{}\n", facts.d_word).as_bytes())
        .is_ok()
}

/// One start of D, `d_image`, in this world (`isolation::prepare` done), in the current folder `dir`.
pub fn run(
    start: &Start,
    facts: &Facts,
    d_image: &Path,
    root: &Path,
    dir: &Path,
) -> Result<Seen, String> {
    let read_off = std::fs::read_to_string(&facts.read_off)
        .map_err(|e| format!("{}: {e}", facts.read_off.display()))?;
    let lun = layout(&read_off, &["boot", "userdata"])?;
    let files = Files::make(dir, d_image, None)?;
    let disks = Disks::make(dir, &lun, DiskAs::AsThePhone, &files)?;
    if let Some(image) = content(dir, start, root)? {
        put(
            &image,
            &disks.luns[disks.userdata.lun],
            disks.userdata.offset,
        )?;
    }
    let before = disks.userdata_sum()?;
    isolation::cable(true)?;
    let others = Others {
        gadget_stands_in: true,
        ..Others::default()
    };
    let ramdisk = ramdisk(dir, "d", d_image, &facts.modules, others)?;
    let drives: Vec<Drive> = disks
        .luns
        .iter()
        .map(|file| Drive {
            file: file.clone(),
            rate: None,
            refuses_at: None,
        })
        .collect();
    let mut machine = Machine::start(facts, "d", &ramdisk, &drives)?;
    let began = Instant::now();
    if start.says_the_word {
        while !say_the_word(facts) && !machine.ended() && began.elapsed().as_secs() < 180 {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    let watched = Duration::from_secs(start.watched);
    let mut written = 0;
    while began.elapsed() < watched && !machine.ended() {
        if let Some(counters) = machine.counters() {
            written = counters.iter().map(|c| c.written_bytes).sum();
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let seconds = began.elapsed().as_secs();
    let ended = machine.ended();
    let sshd = !ended && answer_sshd(&facts.address);
    let console = machine.console();
    let (end, entered) = end_of(&console, ended, &facts.d_word);
    machine.kill();
    Ok(Seen {
        end,
        entered,
        said: console.contains(start.says),
        seconds,
        written,
        userdata_unchanged: disks.userdata_sum()? == before,
        sshd,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(end: End, entered: bool) -> Seen {
        Seen {
            end,
            entered,
            said: true,
            seconds: 1,
            written: 0,
            userdata_unchanged: true,
            sshd: true,
        }
    }

    #[test]
    fn a_start_passes_only_as_it_says_it_ends() {
        let hangs = &STARTS[1];
        assert!(judge(hangs, &seen(End::Word, true)).is_empty());
        assert_eq!(judge(hangs, &seen(End::Running, true)).len(), 1);
        assert_eq!(judge(hangs, &seen(End::Word, false)).len(), 1);
        let written = Seen {
            written: 4096,
            ..seen(End::Word, true)
        };
        assert!(judge(hangs, &written)[0].contains("written"));
    }

    #[test]
    fn a_good_root_must_answer_as_debian() {
        let silent = Seen {
            sshd: false,
            ..seen(End::Running, true)
        };
        assert!(judge(&STARTS[0], &silent)[0].contains("sshd"));
    }

    #[test]
    fn the_console_says_how_it_ended() {
        let word = "reboot: Restarting system with command 'bootloader'";
        assert_eq!(end_of(word, true, "bootloader"), (End::Word, false));
        assert_eq!(
            end_of(
                "handing over - udhcpd\nKernel panic - not syncing",
                true,
                "bootloader"
            ),
            (End::Panic, true)
        );
        assert_eq!(
            end_of("reboot: Restarting system", true, "bootloader").0,
            End::Plain
        );
        assert_eq!(end_of("", false, "bootloader").0, End::Running);
    }
}
