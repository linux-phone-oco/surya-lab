//! The way back to the kept image over fastboot: what is checked, what is written and in which order, and how each
//! ending is said. The page procedures/way-back-to-the-kept-image.md says why; way_back_rig.rs is the real rig.
//!
//! Two partitions can be written and no third ([`Target`]). Both go back `userdata` first, then `boot`: while
//! `userdata` is being written `boot` still holds our image, which finds no root there and goes to the bootloader by
//! itself. U-Boot first would stand in its menu over a half written `userdata`, where only a key helps.

use crate::from_memory::{getvar_answer, Answer};
use crate::reach::Said;

/// A writing stage runs from its first step: `--from` would skip the checks, or `userdata`'s write before `boot`'s.
pub fn whole(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    (!args.any(|a| a == "--from" || a.starts_with("--from=")))
        .then_some(())
        .ok_or_else(|| "--from is refused for a writing stage: run the stage again, whole".into())
}

/// What the way back can write. Nothing else is expressible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Boot,
    Userdata,
}

impl Target {
    pub fn partition(self) -> &'static str {
        match self {
            Target::Boot => "boot",
            Target::Userdata => "userdata",
        }
    }
}

/// Which of the two forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// the old `userdata` was never touched
    Boot,
    BootAndUserdata,
}

impl Form {
    /// The writes, in their order.
    pub fn writes(self) -> &'static [Target] {
        match self {
            Form::Boot => &[Target::Boot],
            Form::BootAndUserdata => &[Target::Userdata, Target::Boot],
        }
    }
}

/// One file of the way back, as device.toml declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub name: String,
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct Facts {
    pub serial: String,
    pub product: String,
    pub boot: Kept,
    pub userdata: Kept,
    /// the sizes of the two partitions, as read off the phone
    pub boot_size: u64,
    pub userdata_size: u64,
    pub battery_floor: u64,
    /// seconds the old system is waited for after the restart
    pub back_wait: u64,
}

impl Facts {
    pub fn kept(&self, target: Target) -> &Kept {
        match target {
            Target::Boot => &self.boot,
            Target::Userdata => &self.userdata,
        }
    }

    fn size(&self, target: Target) -> u64 {
        match target {
            Target::Boot => self.boot_size,
            Target::Userdata => self.userdata_size,
        }
    }

    /// The one write of `target`, as it is sent: `fastboot -s SERIAL ...`.
    pub fn flash_args(&self, target: Target) -> Vec<String> {
        ["flash", target.partition(), &self.kept(target).path]
            .map(String::from)
            .to_vec()
    }

    /// The write as a person reads it, for a step's name: the dry run lists these.
    pub fn write_name(&self, target: Target) -> String {
        format!(
            "write {}: fastboot -s {} {}",
            target.partition(),
            self.serial,
            self.flash_args(target).join(" ")
        )
    }
}

/// What the way back reaches: the bootloader, the lab machine's files, the lease and the old system.
pub trait Rig {
    /// `fastboot -s SERIAL ARGS`.
    fn fastboot(&self, args: &[String]) -> Said;
    /// The size and sha256 of a file of the lab machine.
    fn file(&self, path: &str) -> Result<(u64, String), String>;
    /// `SHA256SUMS` beside the files.
    fn sums(&self) -> Result<String, String>;
    /// The phone's lease is this run's keeper's, and renewed.
    fn lease(&self) -> Result<(), String>;
    /// The old system answers over ssh.
    fn ssh_answers(&self) -> bool;
    /// The old system's address on the cable answers a ping.
    fn pings(&self) -> bool;
    fn seconds(&self) -> u64;
    fn pause(&self, seconds: u64);
    fn say(&self, line: &str);
    /// The folder our write is run from, and every `*.log` under it: image-install writes its run's log beside its
    /// plan.
    fn write_logs(&self) -> Result<(String, Vec<String>), String>;
}

/// How a run of the way back ends, when not well: the letter says where the phone is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Letter {
    /// a condition not met: nothing was written
    G,
    /// the write of userdata failed
    W,
    /// the write of boot failed
    B,
    /// the restart was not taken
    R,
    /// restarted, and nothing is seen
    N,
}

impl Letter {
    pub fn letter(self) -> char {
        match self {
            Letter::G => 'g',
            Letter::W => 'w',
            Letter::B => 'b',
            Letter::R => 'r',
            Letter::N => 'n',
        }
    }

    pub fn phone(self) -> &'static str {
        match self {
            Letter::G => "nothing was written: the phone is where it was",
            Letter::W => "the phone is in fastboot and userdata is half written; boot was not touched, so a restart \
                          there ends in fastboot again (our image) or in U-Boot's menu (U-Boot already back). Do not \
                          restart it; run this again",
            Letter::B => "the phone is in fastboot and boot was not put back: it holds what it held, or part of a file. \
                          Do not restart it; run this again",
            Letter::R => "every write succeeded and the phone is at its fastboot screen: fastboot reboot, or hold power",
            Letter::N => "every write succeeded and the phone restarted, and nothing of it is seen: look at its screen. \
                          FASTBOOT: run this again. U-Boot's menu: its boot found no system",
        }
    }

    fn end(self, why: impl std::fmt::Display) -> String {
        format!(
            "OUTCOME ({}): {why}\nThe phone: {}",
            self.letter(),
            self.phone()
        )
    }
}

fn file_holds(rig: &dyn Rig, facts: &Facts, target: Target) -> Result<u64, String> {
    let kept = facts.kept(target);
    let (bytes, sum) = rig.file(&kept.path)?;
    if sum != kept.sha256 {
        return Err(format!(
            "{} has not the sha256 device.toml declares",
            kept.path
        ));
    }
    let listed = format!("{}  {}", kept.sha256, kept.name);
    if !rig.sums()?.lines().any(|l| l.trim() == listed) {
        return Err(format!("SHA256SUMS does not list {listed}"));
    }
    Ok(bytes)
}

/// Whether this log of image-install's write (its `install.log`) says `userdata`'s first MiB was cleared: the first byte
/// of our write that the old system does not survive. The writer looks the partition up by its label, sends the line
/// that zeroes the node it was answered, and logs that line's status (image-install `src/partition_run.rs`,
/// `lookup_line` and `clear`; `src/log.rs`). A clearing sent and not answered with status 0 is none.
pub fn cleared_userdata(log: &str) -> bool {
    let (mut looking, mut node, mut clearing) = (false, None::<String>, false);
    // `[   0.1 s] > SENT` and `[   0.1 s] < ANSWERED`; the lines of a second connection (the lease's), marked
    // `second: `, come between them
    for line in log.lines().filter_map(|l| l.split_once("s] ")) {
        let line = line.1;
        if let Some(sent) = line.strip_prefix("> ") {
            looking = sent.contains("grep -qxF PARTNAME=userdata ");
            clearing = node.as_ref().is_some_and(|node| {
                sent.starts_with(&format!("dd if=/dev/zero of={node} bs=1048576 count=1 "))
            });
        } else if let Some(found) = line.strip_prefix("< PARTITION ") {
            if looking {
                node = found.split_whitespace().next().map(String::from);
                looking = false;
            }
        } else if clearing && line.starts_with("< (") {
            // that line's own answer
            if line.ends_with(" shell status 0") {
                return true;
            }
            clearing = false;
        }
    }
    false
}

/// Before `userdata` may be erased: surya's old system must be gone by our own write. One that answers stands whole,
/// and until the writer's log says it cleared `userdata` there is nothing to bring back.
pub fn may_erase(rig: &dyn Rig, form: Form) -> Result<(), String> {
    if form == Form::Boot {
        return Ok(());
    }
    if rig.ssh_answers() {
        return Err(Letter::G.end(
            "surya's old system answers over ssh: it stands whole, and these two writes would erase it",
        ));
    }
    let (folder, logs) = rig.write_logs().map_err(|why| Letter::G.end(why))?;
    logs.iter()
        .any(|log| cleared_userdata(log))
        .then_some(())
        .ok_or_else(|| {
            Letter::G.end(format!(
                "there is no record that our write has cleared userdata: no *.log under {folder} is image-install's log \
                 of a write that zeroed userdata's first MiB. The old system may stand whole"
            ))
        })
}

/// Both files of the way back, by device.toml's sums and by the list beside them.
pub fn files(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    for target in [Target::Boot, Target::Userdata] {
        let bytes = file_holds(rig, facts, target).map_err(|why| Letter::G.end(why))?;
        rig.say(&format!(
            "  {} for {}: {bytes} bytes, sha256 as declared",
            facts.kept(target).name,
            target.partition()
        ));
    }
    Ok(())
}

fn getvar(rig: &dyn Rig, name: &str) -> Result<String, String> {
    let said = rig.fastboot(&["getvar".to_string(), name.to_string()]);
    // fastboot says the value on stderr as `name: value`
    let all = format!("{}{}", said.out, said.err);
    let value = all
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{name}:")))
        .unwrap_or_default();
    match getvar_answer(said.ok, value, &all)? {
        Answer::Said(value) => Ok(value),
        Answer::NotSaid(why) => Err(format!("getvar {name}: {why}")),
    }
}

fn number(said: &str) -> Option<u64> {
    match said.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => said.parse().ok(),
    }
}

/// What the bootloader says of the phone, by `getvar` alone: every finding that would refuse a write, together.
pub fn phone(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    let mut wrong = Vec::new();
    let mut ask =
        |name: &str, holds: &dyn Fn(&str) -> Result<String, String>| match getvar(rig, name)
            .and_then(|value| holds(&value))
        {
            Ok(line) => rig.say(&format!("  {name}: {line}")),
            Err(why) => wrong.push(why),
        };
    let is = |name: &'static str, want: String| {
        move |value: &str| {
            (value == want)
                .then(|| value.to_string())
                .ok_or_else(|| format!("{name} is {value}, not {want}"))
        }
    };
    ask("product", &is("product", facts.product.clone()));
    ask("serialno", &is("serialno", facts.serial.clone()));
    ask("unlocked", &is("unlocked", "yes".into()));
    for target in [Target::Boot, Target::Userdata] {
        let name = format!("partition-size:{}", target.partition());
        ask(&name, &|value| {
            let size = number(value).ok_or_else(|| format!("{name} is no number: {value}"))?;
            let (bytes, _) = rig.file(&facts.kept(target).path)?;
            if size != facts.size(target) {
                return Err(format!(
                    "{name} is {size}, not the {} read off this phone",
                    facts.size(target)
                ));
            }
            (bytes <= size)
                .then(|| format!("{size}, the file {bytes}"))
                .ok_or_else(|| format!("{name} is {size}: the file of {bytes} bytes does not fit"))
        });
    }
    ask("max-download-size", &|value| {
        let most = number(value)
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("max-download-size is no size: {value}"))?;
        let (bytes, _) = rig.file(&facts.userdata.path)?;
        Ok(format!(
            "{most}: the userdata image of {bytes} bytes is sent in about {} pieces",
            bytes.div_ceil(most)
        ))
    });
    ask("battery-voltage", &|value| {
        let millivolts: u64 = value
            .parse()
            .map_err(|_| format!("battery-voltage is no number: {value}"))?;
        (millivolts >= facts.battery_floor)
            .then(|| format!("{millivolts} mV, floor {} mV", facts.battery_floor))
            .ok_or_else(|| {
                format!(
                    "battery-voltage {millivolts} mV is under the floor of {} mV",
                    facts.battery_floor
                )
            })
    });
    ask("battery-soc-ok", &is("battery-soc-ok", "yes".into()));
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(Letter::G.end(wrong.join("; ")))
    }
}

/// The lease is held: asked before anything of the phone is changed.
pub fn leased(rig: &dyn Rig) -> Result<(), String> {
    rig.lease()
        .map_err(|why| Letter::G.end(format!("the phone's lease is not this run's: {why}")))
}

/// One write of `form`, its file read and summed again just before. A refusal of the first write wrote nothing; of a
/// later one, the earlier writes are on the phone.
pub fn write(rig: &dyn Rig, facts: &Facts, form: Form, target: Target) -> Result<(), String> {
    let letter = match target {
        Target::Userdata => Letter::W,
        Target::Boot => Letter::B,
    };
    let refused = |why: String| {
        if form.writes().first() == Some(&target) {
            Letter::G.end(why)
        } else {
            letter.end(format!(
                "{} was not written, though the write before it was: {why}",
                target.partition()
            ))
        }
    };
    rig.lease()
        .map_err(|why| refused(format!("the phone's lease is not this run's: {why}")))?;
    file_holds(rig, facts, target).map_err(refused)?;
    let said = rig.fastboot(&facts.flash_args(target));
    let all = format!("{}{}", said.out, said.err);
    for line in all.lines() {
        rig.say(&format!("  {line}"));
    }
    said.ok.then_some(()).ok_or_else(|| {
        letter.end(format!(
            "the write of {} failed: {}",
            target.partition(),
            all.trim()
        ))
    })
}

pub fn restart(rig: &dyn Rig) -> Result<(), String> {
    let said = rig.fastboot(&["reboot".to_string()]);
    said.ok
        .then_some(())
        .ok_or_else(|| Letter::R.end(format!("{}{}", said.out, said.err).trim()))
}

/// Nothing may answer at the old system's address before both are written: after the restart an answer there is all
/// there is to see of the downloaded image, so another phone or host at that address would read as success.
pub fn silent(rig: &dyn Rig, form: Form) -> Result<(), String> {
    (form == Form::Boot || !rig.pings()).then_some(()).ok_or_else(|| {
        Letter::G.end("something answers at the old system's address while surya is in fastboot: take it off the cable")
    })
}

/// The old system, waited for. With the old `userdata` it answers over ssh. The downloaded image has sshd off, so
/// after both writes an answer at its address over the cable is what there is to see.
pub fn old_system_seen(rig: &dyn Rig, facts: &Facts, form: Form) -> Result<(), String> {
    let began = rig.seconds();
    loop {
        if rig.ssh_answers() {
            rig.say("  OUTCOME (a): the old system answers over ssh");
            return Ok(());
        }
        if form == Form::BootAndUserdata && rig.pings() {
            rig.say(
                "  OUTCOME (a): every write succeeded and surya ANSWERS OVER THE CABLE at the old address. That is all that \
                 is seen from here: sshd is off in the image as downloaded. LEAVE IT POWERED. Its first start grows its \
                 file system, and its screen may stop at a first-start prompt, `Press Enter to continue` (seen with \
                 this image in a virtual machine, not on the phone): press it there; the screen says whether the system \
                 is up",
            );
            return Ok(());
        }
        if rig.seconds().saturating_sub(began) >= facts.back_wait {
            return Err(Letter::N.end(format!(
                "no old system within {} s of the restart",
                facts.back_wait
            )));
        }
        rig.pause(5);
    }
}

#[cfg(test)]
#[path = "way_back_tests.rs"]
mod tests;
