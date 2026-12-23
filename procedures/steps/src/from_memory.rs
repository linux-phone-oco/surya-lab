//! The start of surya's small image from memory (procedures/first-start-from-memory.md): which phone is spoken to,
//! what its bootloader and its image answered, the lease, the way back to the old system and the verdict. What is
//! reached is behind [`Rig`], so every course is rehearsed without a phone. Nothing here flashes, erases or writes.

use crate::keep::sha256_hex;
use crate::ramdisk::lacks_petter;
use crate::reach::Said;
use std::path::PathBuf;

/// Seconds one write of the lease may take (osfact's lease keeper).
const WRITE_S: u64 = 10;
/// Seconds one command in the image's shell may take.
const SHELL_S: u64 = 10;

/// The lease and the bounds of the image's petter: one set of values, tied to each other by [`Lease::check`].
#[derive(Debug, Clone)]
pub struct Lease {
    /// the image restarts by itself at this uptime when no lease is ahead
    pub window: u64,
    /// no lease holds it past this uptime
    pub hard_limit: u64,
    /// the petter refuses a deadline further ahead than this, and never weighs that one again
    pub lease_ahead: u64,
    /// the host writes its deadline this far ahead
    pub reach: u64,
    /// seconds between two writes
    pub period: u64,
}

impl Lease {
    pub fn check(&self) -> Result<(), String> {
        let least = 2 * self.period + WRITE_S;
        let rules = [
            (
                self.reach < self.lease_ahead,
                "reach is short of lease_ahead",
            ),
            (self.reach > least, "reach is more than 2 x period + 10 s"),
            (
                self.lease_ahead > least,
                "lease_ahead is more than 2 x period + 10 s",
            ),
            (
                self.window < self.hard_limit,
                "window is short of hard_limit",
            ),
        ];
        rules.iter().try_for_each(|(holds, rule)| {
            holds
                .then_some(())
                .ok_or_else(|| format!("the lease's values do not hold: {rule}"))
        })
    }
}

/// What device.toml says of the start.
#[derive(Debug, Clone)]
pub struct Facts {
    pub serial: String,
    pub product: String,
    /// what the old system's device tree says of the phone
    pub compatible: String,
    pub image: PathBuf,
    /// none: the image is not built yet
    pub image_sha256: Option<String>,
    /// `/etc/image-name` in the image
    pub name: String,
    pub release: String,
    /// the word the image's kernel log lines start with
    pub label: String,
    pub lease: Lease,
    /// the watchdog the image's petter is told to hold, and the driver it must have
    pub watchdog: String,
    pub watchdog_driver: String,
    pub answer_wait: u64,
    /// the uptime up to which the second start is held
    pub hold_until: u64,
    /// how long after the last renewal the image may still answer
    pub lapse_wait: u64,
    pub restart: String,
    pub to_bootloader: String,
    pub bootloader_wait: u64,
    pub back_wait: u64,
    /// where the old system has the words of the boot before it, and where it archives older ones
    pub pstore_now: String,
    pub pstore_kept: String,
}

impl Facts {
    pub fn check(&self) -> Result<(), String> {
        self.lease.check()?;
        if self.hold_until <= self.lease.window || self.hold_until >= self.lease.hard_limit {
            return Err("hold_until lies between the window and the hard limit".into());
        }
        if self.lapse_wait <= self.lease.reach {
            return Err("lapse_wait is more than reach".into());
        }
        Ok(())
    }

    /// The image to start is the declared one, and one that can restart itself.
    pub fn image_is_declared(&self, read: impl Fn() -> Option<Vec<u8>>) -> Result<(), String> {
        let path = self.image.display();
        let Some(sha256) = &self.image_sha256 else {
            return Err(format!(
                "the image is not built yet (device.toml [procedures.surya-start-from-memory] image_sha256 = \"none\"): \
                 it waits for the petter, procedures/small-image.md. Nothing was asked of any phone; {path} is not started"
            ));
        };
        if lacks_petter(&path.to_string()) {
            return Err(format!(
                "{path} has no petter in it: it cannot restart itself and is not started"
            ));
        }
        let bytes = read().ok_or_else(|| format!("{path} cannot be read"))?;
        if sha256_hex(&bytes) != *sha256 {
            return Err(format!("{path} has not the sha256 device.toml declares"));
        }
        Ok(())
    }
}

/// What the start reaches: the lab machine's clock, the person, the bootloader, the started image and the old system.
pub trait Rig {
    fn seconds(&self) -> u64;
    fn pause(&self, seconds: u64);
    fn say(&self, line: &str);
    /// Keep what was read, in this run's folder on the lab machine.
    fn keep(&self, name: &str, text: &str) -> Result<(), String>;
    /// The serials in fastboot now, all of them.
    fn serials(&self) -> Result<Vec<String>, String>;
    /// One variable of the bootloader, asked of the declared serial.
    fn getvar(&self, name: &str) -> Result<String, String>;
    /// `lpoco lab fastboot boot now` of the image: what it said.
    fn boot(&self) -> Result<String, String>;
    /// The started image's shell answers within `wait` seconds.
    fn answers(&self, wait: u64) -> Result<(), String>;
    /// One command in the started image's shell.
    fn shell(&self, command: &str, wait: u64) -> Result<String, String>;
    /// Keep the lease from now on.
    fn hold(&self) -> Result<(), String>;
    /// Stop renewing it: what was written.
    fn let_go(&self) -> String;
    /// A root script on the old system.
    fn old(&self, script: &str) -> Result<Said, String>;
    fn ask_person(&self, what: &str) -> Result<(), String>;
    /// The image file's bytes.
    fn image(&self) -> Option<Vec<u8>>;
    /// A word no other start of any run has.
    fn stamp(&self) -> String;
}

/// The phone with the declared serial is in fastboot and its bootloader names the declared product and serial.
/// Other phones in fastboot beside it are left alone.
pub fn phone_is_this(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    let serials = rig.serials()?;
    if !serials.contains(&facts.serial) {
        return Err(format!(
            "{} is not in fastboot (in it: {}): nothing is started",
            facts.serial,
            if serials.is_empty() {
                "none".into()
            } else {
                serials.join(", ")
            }
        ));
    }
    [("product", &facts.product), ("serialno", &facts.serial)]
        .iter()
        .try_for_each(|(name, want)| {
            let said = rig.getvar(name)?;
            (said == **want).then_some(()).ok_or_else(|| {
                format!("the bootloader says {name} {said:?}, not {want:?}: nothing is started")
            })
        })
}

/// What `lpoco lab fastboot boot now` said (lab-tools devlab/src/fastboot.rs, `boot`).
#[derive(Debug, PartialEq)]
pub enum BootAnswer {
    /// with the bootloader's words
    Refused(String),
    /// it left fastboot and came back: no words, and not told apart from an image that started and fell over
    CameBack,
    LeftFastboot,
    /// neither: nothing is known to have been started
    Nothing,
}

pub fn boot_answer(said: &str) -> BootAnswer {
    if let Some((_, words)) = said.split_once("did not start (fastboot said: ") {
        let words = words.split("\nafter:").next().unwrap_or(words);
        return BootAnswer::Refused(words.trim().trim_end_matches(')').to_string());
    }
    if said.contains("back in fastboot after") {
        return BootAnswer::CameBack;
    }
    if said.contains("left fastboot after") {
        BootAnswer::LeftFastboot
    } else {
        BootAnswer::Nothing
    }
}

/// What a shell at the image's address says it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Identity {
    pub name: String,
    pub release: String,
    pub uptime: u64,
}

/// The command whose answer [`identity`] reads; the `@` marks keep the shell's echo of the line from being read.
pub const WHO: &str = "echo \"@name=$(cat /etc/image-name)\"; echo \"@release=$(uname -r)\"; \
                       echo \"@uptime=$(cut -d. -f1 /proc/uptime)\"";

pub fn identity(said: &str) -> Result<Identity, String> {
    // the last such line: the shell's echo of the command, which it wraps where it likes, comes before the answer
    let field = |key: &str| {
        said.lines()
            .rev()
            .find_map(|l| l.trim().strip_prefix(key))
            .map(str::to_string)
            .ok_or_else(|| format!("the shell did not say {key}: {said:?}"))
    };
    Ok(Identity {
        name: field("@name=")?,
        release: field("@release=")?,
        uptime: field("@uptime=")?
            .parse()
            .map_err(|_| format!("the shell's uptime is no number: {said:?}"))?,
    })
}

fn who(rig: &dyn Rig) -> Result<Identity, String> {
    identity(&rig.shell(WHO, SHELL_S)?)
}

/// The verdict of one start. Only an image that answered with its own name and release has started: a phone that
/// fell back to the old system answers elsewhere and is never read as that.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Started {
        answered_after: u64,
        uptime: u64,
        /// a finding of its own: the start worked, without its last way back
        no_watchdog: Option<String>,
    },
    Refused(String),
    NotSeen(String),
}

impl Verdict {
    pub fn text(&self) -> String {
        match self {
            Verdict::Started {
                answered_after,
                uptime,
                no_watchdog,
            } => {
                let started = format!(
                    "started from memory: the image answered {answered_after} s after `fastboot boot` returned, {uptime} s after its kernel began"
                );
                match no_watchdog {
                    Some(finding) => format!("{started}\nFINDING: {finding}"),
                    None => started,
                }
            }
            Verdict::Refused(words) => format!(
                "refused, with the bootloader's words: {words}\nThe plan (procedures/first-start-from-memory.md, \"It refuses\"): \
                 writing comes first then, but not the wipe - only `boot` is written, with the same small image, whose fall back \
                 goes to the bootloader, on the author's own go. This program writes nothing."
            ),
            Verdict::NotSeen(why) => format!("started but not seen: {why}"),
        }
    }
}

/// Wait until `ready` holds, asking every `every` seconds, for at most `bound` seconds.
fn waited(rig: &dyn Rig, bound: u64, every: u64, mut ready: impl FnMut() -> bool) -> bool {
    let start = rig.seconds();
    loop {
        if ready() {
            return true;
        }
        if rig.seconds() - start >= bound {
            return false;
        }
        rig.pause(every);
    }
}

/// Wait for something within its bound; only when the bound has run out is the person asked, and then the same
/// bound once more.
fn waited_or_asked(
    rig: &dyn Rig,
    what: &str,
    bound: u64,
    hands: &str,
    mut ready: impl FnMut() -> bool,
) -> Result<bool, String> {
    if waited(rig, bound, 5, &mut ready) {
        return Ok(false);
    }
    rig.ask_person(&format!("{what} did not come within {bound} s: {hands}"))?;
    waited(rig, bound, 5, &mut ready)
        .then_some(true)
        .ok_or_else(|| format!("{what} did not come within {bound} s, nor after you were asked"))
}

/// The old system answers, and it is this phone's: another one on the same address is not taken for it. Whether the
/// person had to be asked.
pub fn old_system_back(rig: &dyn Rig, facts: &Facts) -> Result<bool, String> {
    waited_or_asked(
        rig,
        "the old system",
        facts.back_wait,
        "hold the power key until the phone restarts",
        || {
            rig.old("tr '\\0' '\\n' < /proc/device-tree/compatible\n")
                .is_ok_and(|s| s.ok && s.out.lines().any(|l| l.trim() == facts.compatible))
        },
    )
}

/// The old system sends the phone back to its bootloader, for the next start.
pub fn to_bootloader(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    // the connection ends with the system: only the sending is waited for
    let _ = rig.old(&format!("{}\n", facts.to_bootloader));
    waited_or_asked(
        rig,
        "the bootloader",
        facts.bootloader_wait,
        "hold volume down and power until the fastboot screen is there",
        || rig.serials().is_ok_and(|s| s.contains(&facts.serial)),
    )
    .map(drop)
}

/// The last start's words as the old system kept them, kept here, and what they show. What it has in pstore now is
/// of the boot before it; what it moved to its archive may be of any earlier start.
fn last_words(
    rig: &dyn Rig,
    facts: &Facts,
    file: &str,
    mark: Option<&str>,
) -> Result<String, String> {
    let script = format!(
        "echo @now; cat {}/* 2>/dev/null; echo; echo @kept; find {} -type f -exec cat {{}} + 2>/dev/null; true\n",
        facts.pstore_now, facts.pstore_kept
    );
    let said = match rig.old(&script) {
        Ok(said) if said.ok => said.out,
        Ok(said) => {
            return Ok(format!(
                "the old system's words were not read: {}",
                said.err.trim()
            ))
        }
        Err(why) => return Ok(format!("the old system's words were not read: {why}")),
    };
    rig.keep(file, &said)?;
    let (now, kept) = said.split_once("\n@kept\n").unwrap_or((&said, ""));
    let up = format!("{}: up", facts.label);
    Ok(if mark.is_some_and(|m| said.contains(m)) {
        format!("the old system kept this start's words: they hold its mark ({file})")
    } else if now.contains(&up) {
        format!("the old system kept the last start's words and they hold `{up}`: its kernel and init ran ({file})")
    } else if kept.contains(&up) {
        format!(
            "`{up}` is only in the old system's archive, which may be of an earlier start ({file})"
        )
    } else {
        format!("the old system's kept words hold no `{up}` ({file})")
    })
}

/// The image of this start, started once: it answers as itself, or why not.
enum Came {
    Refused(String),
    Returned,
    Up {
        answered_after: u64,
        is: Identity,
        /// the line written into its kernel log, to know this start's words again
        mark: String,
    },
    NotSeen(String),
}

const CAME_BACK: &str = "the phone left fastboot and came back to it: it is at its fastboot screen, and the \
                         bootloader gave no words. Nothing is written and no write is planned on this";

/// One start from memory. The image and the phone are checked here, so that no way of running the steps starts
/// anything unchecked.
fn come_up(rig: &dyn Rig, facts: &Facts, file: &str) -> Result<Came, String> {
    facts.check()?;
    facts.image_is_declared(|| rig.image())?;
    phone_is_this(rig, facts)?;
    let said = rig.boot()?;
    rig.keep(file, &said)?;
    match boot_answer(&said) {
        BootAnswer::Refused(words) => return Ok(Came::Refused(words)),
        BootAnswer::CameBack => return Ok(Came::Returned),
        BootAnswer::Nothing => {
            return Err(format!(
            "the phone was not seen to leave fastboot: nothing is known to have started.\n{said}"
        ))
        }
        BootAnswer::LeftFastboot => {}
    }
    let left = rig.seconds();
    if let Err(why) = rig.answers(facts.answer_wait) {
        return Ok(Came::NotSeen(format!(
            "no answer within {} s: {why}",
            facts.answer_wait
        )));
    }
    let answered_after = rig.seconds() - left;
    Ok(match who(rig) {
        Ok(is) if is.name == facts.name && is.release == facts.release => {
            let mark = format!("surya-run {}", rig.stamp());
            if let Err(why) = rig.shell(&format!("echo '{mark}' > /dev/kmsg"), SHELL_S) {
                rig.say(&format!(
                    "  this start is not marked in the kernel log: {why}"
                ));
            }
            Came::Up {
                answered_after,
                is,
                mark,
            }
        }
        Ok(is) => Came::NotSeen(format!(
            "something else answered: image {:?}, kernel {:?}, not {:?} and {:?}",
            is.name, is.release, facts.name, facts.release
        )),
        Err(why) => Came::NotSeen(why),
    })
}

/// Which driver `watchdog0` has and how many processes hold the node open. The kernel has no watchdog sysfs
/// attributes (CONFIG_WATCHDOG_SYSFS is not set), so this is read from the device's link and the open files.
pub fn watchdog_command(node: &str) -> String {
    format!(
        "echo \"@driver=$(basename \"$(readlink /sys/class/watchdog/watchdog0/device/driver)\")\"; \
         echo \"@holders=$(ls -l /proc/[0-9]*/fd 2>/dev/null | grep -c ' {node}$')\""
    )
}

/// The watchdog's finding: none when the declared driver's watchdog is held open.
pub fn watchdog_finding(said: &str, driver: &str) -> Option<String> {
    let field = |key: &str| {
        said.lines()
            .find_map(|l| l.trim().strip_prefix(key))
            .map(str::to_string)
    };
    let has = field("@driver=").unwrap_or_default();
    let holders: u32 = field("@holders=").and_then(|n| n.parse().ok()).unwrap_or(0);
    (has != driver || holders == 0).then(|| {
        format!(
            "no watchdog held (watchdog0's driver: {has:?}, not necessarily {driver:?}; processes holding it: {holders}): \
             the start worked, but without its last way back"
        )
    })
}

fn no_watchdog(rig: &dyn Rig, facts: &Facts) -> Option<String> {
    match rig.shell(&watchdog_command(&facts.watchdog), SHELL_S) {
        Ok(said) => watchdog_finding(&said, &facts.watchdog_driver),
        Err(why) => Some(format!("the watchdog was not read: {why}")),
    }
}

/// What the run reads from the image (procedures/small-image.md), each under its name.
pub fn readings(label: &str) -> [(&'static str, String); 3] {
    [
        ("complaints", "dmesg -r | grep '^<[0-3]>' || true".into()),
        ("init-began", format!("dmesg | grep -m1 '{label}: up'")),
        ("kernel-log", "dmesg".into()),
    ]
}

/// The restart by command: the shell ends with the image, so only the sending is waited for.
fn restart(rig: &dyn Rig, facts: &Facts) {
    let _ = rig.shell(&facts.restart, 5);
}

/// The first start: started once, read, ended by command, the old system seen back and its kept words read.
pub fn first_start(rig: &dyn Rig, facts: &Facts) -> Result<Verdict, String> {
    let (verdict, mark) = match come_up(rig, facts, "first-boot.txt")? {
        Came::Refused(words) => return Ok(Verdict::Refused(words)),
        // at its fastboot screen: there is no old system to wait for
        Came::Returned => return Ok(Verdict::NotSeen(CAME_BACK.into())),
        Came::NotSeen(why) => (Verdict::NotSeen(why), None),
        Came::Up {
            answered_after,
            is,
            mark,
        } => {
            rig.say(&format!("  the image answers: {} {}", is.name, is.release));
            // from here on nothing may leave the image running unheeded: what fails is said, and the start ended
            if let Err(why) = rig.hold() {
                rig.say(&format!("  the lease is not kept: {why}"));
            }
            let no_watchdog = no_watchdog(rig, facts);
            for (name, command) in readings(&facts.label) {
                let read = rig
                    .shell(&command, SHELL_S)
                    .unwrap_or_else(|why| format!("not read: {why}"));
                rig.keep(&format!("first-{name}.txt"), &read)?;
            }
            rig.say(&format!("  {}", rig.let_go()));
            restart(rig, facts);
            let verdict = Verdict::Started {
                answered_after,
                uptime: is.uptime,
                no_watchdog,
            };
            (verdict, Some(mark))
        }
    };
    rig.say(&format!("  {}", verdict.text()));
    rig.keep("first-verdict.txt", &verdict.text())?;
    if let Verdict::NotSeen(_) = verdict {
        restart(rig, facts);
    }
    let asked = old_system_back(rig, facts)?;
    let mut words = last_words(rig, facts, "first-last-words.txt", mark.as_deref())?;
    if asked {
        words.push_str("\nthe old system came only after you were asked: the phone did not come back by itself");
    }
    Ok(match verdict {
        Verdict::NotSeen(why) => Verdict::NotSeen(format!("{why}\n{words}")),
        other => {
            rig.say(&format!("  {words}"));
            other
        }
    })
}

/// Hold the image past its window, let the lease go, and see the image restart by itself.
fn held_and_let_go(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    rig.hold()?;
    let mut seen = 0;
    let mut unanswered = 0;
    while seen < facts.hold_until {
        rig.pause(facts.lease.period.min(10));
        match who(rig) {
            Ok(is) => {
                seen = is.uptime;
                unanswered = 0;
            }
            Err(_) if unanswered < 2 => unanswered += 1,
            // the petter restarted a boot whose lease it did not have: a renewal refused or lost, not the phone
            Err(why) => {
                return Err(format!(
                    "the lease lapsed while it was being renewed: the image stopped answering after uptime {seen} s, \
                     though held to {} s. A renewal was refused (more than lease_ahead {} s ahead) or did not arrive; \
                     the phone itself is not at fault. {} ({why})",
                    facts.hold_until,
                    facts.lease.lease_ahead,
                    rig.let_go()
                ))
            }
        }
    }
    rig.say(&format!(
        "  held past the {} s window, at uptime {seen} s; {}",
        facts.lease.window,
        rig.let_go()
    ));
    let let_go = rig.seconds();
    // the last write is at most a period old and reaches `reach` ahead: no lapse can come sooner than this
    let earliest = facts.lease.reach - facts.lease.period;
    let (mut quiet, mut quiet_from) = (0, 0);
    let gone = waited(rig, facts.lapse_wait, 5, || {
        if who(rig).is_ok() {
            quiet = 0;
            return false;
        }
        if quiet == 0 {
            quiet_from = rig.seconds() - let_go;
        }
        quiet += 1;
        quiet >= 3
    });
    if !gone {
        return Err(format!(
            "the lease was let go and the image still answered {} s later: it does not restart by itself. It was told to restart",
            facts.lapse_wait
        ));
    }
    if quiet_from < earliest {
        return Err(format!(
            "the image stopped answering {quiet_from} s after the renewals stopped, sooner than the lease can lapse ({earliest} s): \
             not shown to be the lease's doing"
        ));
    }
    rig.say(&format!(
        "  the image stopped answering {quiet_from} s after the renewals stopped"
    ));
    Ok(())
}

/// The second start, with the lease let go on purpose. It passes only when the old system then came back by itself:
/// a hung image stops answering too.
pub fn second_start(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    let (outcome, mark) = match come_up(rig, facts, "second-boot.txt")? {
        Came::Refused(words) => return Err(Verdict::Refused(words).text()),
        Came::Returned => return Err(Verdict::NotSeen(CAME_BACK.into()).text()),
        Came::NotSeen(why) => (Err(Verdict::NotSeen(why).text()), None),
        Came::Up { mark, .. } => (held_and_let_go(rig, facts), Some(mark)),
    };
    if let Err(why) = &outcome {
        rig.say(&format!("  {why}"));
        // whatever failed, the image is not left running
        restart(rig, facts);
    }
    let asked = old_system_back(rig, facts).map_err(|back| match &outcome {
        Ok(()) => back,
        Err(why) => format!("{why}\n{back}"),
    })?;
    let outcome = match outcome {
        Ok(()) if asked => Err(
            "the image stopped answering, but the old system came only after you were asked: it did not restart by itself"
                .to_string(),
        ),
        other => other,
    };
    let told = match &outcome {
        Ok(()) => "the lease held the image, and letting it go restarted it",
        Err(why) => why,
    };
    rig.say(&format!("  {told}"));
    rig.keep("second-verdict.txt", told)?;
    let words = last_words(rig, facts, "second-last-words.txt", mark.as_deref())?;
    rig.say(&format!("  {words}"));
    outcome.map_err(|why| format!("{why}\n{words}"))
}

#[cfg(test)]
#[path = "from_memory_tests.rs"]
mod tests;
