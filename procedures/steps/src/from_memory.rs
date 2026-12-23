//! The start of surya's small image from memory (procedures/first-start-from-memory.md): which phone is spoken to,
//! what its bootloader and its image answered, the lease, the way back to the old system and how the run ends. What
//! is reached is behind [`Rig`], so every course is rehearsed without a phone. Nothing here flashes, erases or writes.

use crate::ending::{Ending, Letter, Tale};
use crate::keep::sha256_hex;
use crate::petter::{last_word, Word};
use crate::ramdisk::cannot_be_started;
use crate::reach::Said;
use std::path::PathBuf;

/// Seconds one write of the lease may take (osfact's lease keeper).
const WRITE_S: u64 = 10;
/// Seconds one command in the image's shell may take.
const SHELL_S: u64 = 10;
/// How long past a bound the three unanswered probes of an ended image may take: a command to it is waited for
/// [`SHELL_S`], opening its shell again a few seconds, and once more the command.
const SILENCE_S: u64 = 90;
/// How far before its window an end may be measured and still be the window's: the petter never ends a boot sooner.
const EARLY_S: u64 = 5;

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
    /// the driver the watchdog the image's petter holds must have
    pub watchdog_driver: String,
    pub answer_wait: u64,
    /// the uptime up to which the second start is held
    pub hold_until: u64,
    /// how long after the last renewal the image may still answer
    pub lapse_wait: u64,
    /// how far past its window an image with no watchdog held may still end
    pub window_slack: u64,
    pub restart: String,
    pub to_bootloader: String,
    pub bootloader_wait: u64,
    pub back_wait: u64,
    /// where the old system has the words of the boot before it, and where it archives older ones
    pub pstore_now: String,
    pub pstore_kept: String,
    /// `[health] battery_floor_mv`: no start below it
    pub battery_floor: u32,
    /// the name the lease is held under
    pub keeper: String,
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
        if self.window_slack == 0 || self.lease.window + self.window_slack >= self.lease.hard_limit
        {
            return Err(
                "window_slack is more than nothing and ends short of the hard limit".into(),
            );
        }
        Ok(())
    }

    /// The image to start is the declared one, and one that can restart itself.
    pub fn image_is_declared(&self, read: impl Fn() -> Option<Vec<u8>>) -> Result<(), String> {
        let path = self.image.display();
        let Some(sha256) = &self.image_sha256 else {
            return Err(format!(
                "the image is not built yet (device.toml [procedures.surya-start-from-memory] image_sha256 = \"none\"): \
                 it waits for an init that starts the petter (procedures/small-image.md); nothing was asked of any phone, \
                 and {path} is not started"
            ));
        };
        if cannot_be_started(&path.to_string()) {
            return Err(format!(
                "{path}: its init does not start the petter, so it cannot restart itself and is not started"
            ));
        }
        let bytes = read().ok_or_else(|| {
            format!("{path} cannot be read: it is packed on this machine by procedures/pack-small-image.rs")
        })?;
        if sha256_hex(&bytes) != *sha256 {
            return Err(format!("{path} has not the sha256 device.toml declares"));
        }
        Ok(())
    }
}

/// What the start reaches: the lab machine's clock and lease, the bootloader, the started image and the old system.
/// No person is asked anything (decision 2026-12-23-surya-runs-its-own-phone-steps).
pub trait Rig {
    fn seconds(&self) -> u64;
    fn pause(&self, seconds: u64);
    fn say(&self, line: &str);
    /// Keep what was read, in this run's folder on the lab machine.
    fn keep(&self, name: &str, text: &str) -> Result<(), String>;
    /// The serials in fastboot now, all of them.
    fn serials(&self) -> Result<Vec<String>, String>;
    /// One variable of the bootloader, asked of the declared serial.
    fn getvar(&self, name: &str) -> Result<Answer, String>;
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
    /// `lpoco lab fastboot reboot now`: the phone leaves fastboot for what `boot` holds, its old system.
    fn reboot(&self) -> Result<String, String>;
    /// What `lpoco lab keeper status` says of the phone's lease.
    fn lease_status(&self) -> Result<String, String>;
    /// The time of day, for what was last seen.
    fn time(&self) -> String;
    /// The lab machine has what it takes to see the old system answer.
    fn can_see_old(&self) -> Result<(), String>;
    /// The image file's bytes.
    fn image(&self) -> Option<Vec<u8>>;
    /// A word no other start of any run has.
    fn stamp(&self) -> String;
}

/// What the bootloader said of one variable. A bootloader that answers nothing of it is not a phone that is gone:
/// that one is an error.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Said(String),
    /// it answered without a value: its own words
    NotSaid(String),
}

/// The answer of `lpoco lab fastboot getvar`: `ok` and `value` are its exit and standard output, `all` both its
/// streams. Only the bootloader's own `FAILED (remote: ...)` is an answer among the failures: fastboot prints
/// `Finished.` after a transfer that failed too, so anything else is a phone that is gone or does not answer.
pub fn getvar_answer(ok: bool, value: &str, all: &str) -> Result<Answer, String> {
    let value = value.trim();
    if ok {
        return Ok(if value.is_empty() {
            Answer::NotSaid("it answered an empty value".into())
        } else {
            Answer::Said(value.into())
        });
    }
    let words = all.trim().to_string();
    if all.contains("(remote:") {
        Ok(Answer::NotSaid(words))
    } else {
        Err(format!(
            "the phone did not answer (gone from the cable, or fastboot ran out of time): {words}"
        ))
    }
}

/// The phone with the declared serial is in fastboot and its bootloader names the declared product. The serial is
/// matched by the cable (`fastboot -s`); what the bootloader says of it stops the run only when it names another.
/// Other phones in fastboot beside it are left alone.
pub fn phone_is_this(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    let serials = rig.serials()?;
    if !serials.contains(&facts.serial) {
        return Err(format!(
            "{} is not in fastboot (in it: {}): nothing is started. To bring surya there: switch it off, then hold \
             volume down and power until the screen says FASTBOOT, and keep it on the cable",
            facts.serial,
            if serials.is_empty() {
                "none".into()
            } else {
                serials.join(", ")
            }
        ));
    }
    match rig.getvar("product")? {
        Answer::Said(said) if said == facts.product => {}
        Answer::Said(said) => {
            return Err(format!(
                "the bootloader says product {said:?}, not {:?}: nothing is started",
                facts.product
            ))
        }
        Answer::NotSaid(why) => {
            return Err(format!(
                "the bootloader does not say its product, so it is not known to be {:?}: nothing is started ({why})",
                facts.product
            ))
        }
    }
    match rig.getvar("serialno")? {
        Answer::Said(said) if !said.trim().eq_ignore_ascii_case(&facts.serial) => Err(format!(
            "the bootloader says serialno {said:?}, not {:?}: nothing is started",
            facts.serial
        )),
        Answer::Said(_) => Ok(()),
        Answer::NotSaid(why) => {
            rig.say(&format!(
                "  the bootloader does not say its serialno ({why}); the cable's serial is {}",
                facts.serial
            ));
            Ok(())
        }
    }
}

/// The bootloader's `battery-voltage`, in mV: a number, with or without its unit (walleye's bootloader says "4344",
/// research google-walleye getvar-all.txt; surya's was never read).
fn millivolts(said: &str) -> Option<u32> {
    let said = said.trim();
    said.strip_suffix("mV").unwrap_or(said).trim().parse().ok()
}

/// A phone whose battery is too low is not started: it could go out half way. Too low is a voltage under the floor, or
/// the bootloader's own "no"; a voltage it does not say stops nothing. What was read is returned, for the report.
pub fn battery_allows(rig: &dyn Rig, floor: u32) -> Result<String, String> {
    let said = |answer: Answer| match answer {
        Answer::Said(said) => said,
        Answer::NotSaid(why) => format!("not said ({why})"),
    };
    let ok = said(rig.getvar("battery-soc-ok")?);
    let voltage = rig.getvar("battery-voltage")?;
    let mv = match &voltage {
        Answer::Said(said) => millivolts(said),
        Answer::NotSaid(_) => None,
    };
    let voltage = match mv {
        Some(mv) => format!("{mv} mV"),
        None => format!("not measured: {}", said(voltage)),
    };
    let read = format!("battery, as the bootloader says it: battery-voltage {voltage}, battery-soc-ok {ok}; floor {floor} mV");
    if ok.trim().eq_ignore_ascii_case("no") || mv.is_some_and(|mv| mv < floor) {
        return Err(format!("the battery is too low. {read}"));
    }
    Ok(read)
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
        // the same line is written when the transfer itself failed: only the bootloader's own FAILED is a refusal
        return if words.contains("(remote:") {
            BootAnswer::Refused(words.trim().trim_end_matches(')').to_string())
        } else {
            BootAnswer::Nothing
        };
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

/// The first words asked of an image: a shell that has just opened may lose a command, and one lost answer is no
/// reason to call the start unseen.
fn who_at_first(rig: &dyn Rig) -> Result<Identity, String> {
    let mut answer = who(rig);
    for _ in 0..2 {
        if answer.is_ok() {
            break;
        }
        rig.pause(3);
        answer = who(rig);
    }
    answer
}

fn who(rig: &dyn Rig) -> Result<Identity, String> {
    identity(&rig.shell(WHO, SHELL_S)?)
}

/// The image of the boot whose uptime was last `since`: an uptime gone back is another boot, and the one asked
/// after has ended.
fn same_boot(rig: &dyn Rig, since: u64) -> Result<Identity, String> {
    let is = who(rig)?;
    if is.uptime + EARLY_S < since {
        return Err(format!(
            "the image restarted: its uptime went back from {since} s to {} s",
            is.uptime
        ));
    }
    Ok(is)
}

/// The verdict of one start. Only an image that answered with its own name and release has started: a phone that
/// fell back to the old system answers elsewhere and is never read as that.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Started {
        answered_after: u64,
        uptime: u64,
        /// the petter's word, and the driver device.toml declares
        guard: Guard,
        driver: String,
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
                guard,
                driver,
            } => format!(
                "started from memory: the image answered {answered_after} s after `fastboot boot` returned, {uptime} s after \
                 its kernel began\n{}",
                said_of(guard, driver)
            ),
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

/// Keep what was last seen of the phone, and when: said where nothing answers afterwards.
fn saw(rig: &dyn Rig, tale: &mut Tale, what: &str) {
    tale.saw = Some(format!("{what}, at {}", rig.time()));
}

/// The old system answers, and it is this phone's: another one on the same address is not taken for it.
fn old_is_this(rig: &dyn Rig, facts: &Facts) -> bool {
    rig.old("tr '\\0' '\\n' < /proc/device-tree/compatible\n")
        .is_ok_and(|s| s.ok && s.out.lines().any(|l| l.trim() == facts.compatible))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Reached {
    Old,
    Fastboot,
    Nothing,
}

/// Wait for the old system for at most `bound` seconds; with `or_fastboot` the phone showing in fastboot ends the wait
/// too, since no old system comes then.
fn await_old(
    rig: &dyn Rig,
    facts: &Facts,
    tale: &mut Tale,
    bound: u64,
    or_fastboot: bool,
) -> Reached {
    let mut reached = Reached::Nothing;
    waited(rig, bound, 5, || {
        if old_is_this(rig, facts) {
            reached = Reached::Old;
        } else if or_fastboot && rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
            reached = Reached::Fastboot;
        }
        reached != Reached::Nothing
    });
    match reached {
        Reached::Old => saw(rig, tale, "its old system answered"),
        Reached::Fastboot => saw(rig, tale, "it showed in fastboot"),
        Reached::Nothing => {}
    }
    reached
}

/// How long the old system is waited for after a start: no image lives past the hard limit, and then the old system
/// has `back_wait`.
fn after_start(rig: &dyn Rig, facts: &Facts, tale: &Tale) -> u64 {
    let limit = tale
        .started_at
        .map_or(0, |at| at + facts.lease.hard_limit + facts.back_wait);
    limit.saturating_sub(rig.seconds()).max(facts.back_wait)
}

/// The old system did not come within its bound: an image that still answers has outlived every limit of its own;
/// otherwise nothing answers at all.
fn nothing_answers(rig: &dyn Rig, facts: &Facts, tale: &Tale, bound: u64) -> Ending {
    if who(rig).is_ok() {
        restart(rig, facts);
        return Ending::new(
            Letter::H,
            format!("the image still answers after {bound} s and the old system has not come: it was told to restart"),
        );
    }
    Ending::new(
        Letter::F,
        format!(
            "neither the old system (by ssh), nor the phone in fastboot, nor the image answered within {bound} s. Last \
             seen: {}",
            tale.saw.as_deref().unwrap_or("nothing")
        ),
    )
}

/// The run holds the phone's lease (`lpoco lab keeper status`): the keeper takes it before the run.
pub fn lease_is_held(rig: &dyn Rig, facts: &Facts) -> Result<(), String> {
    let said = rig.lease_status()?;
    let said = said.trim();
    said.starts_with(&format!("kept by {},", facts.keeper))
        .then_some(())
        .ok_or_else(|| {
            format!(
                "the run does not hold the phone's lease (`lpoco lab keeper status`: {said}): it is taken first, \
                 `lpoco lab keeper take {}`",
                facts.keeper
            )
        })
}

/// What is measured before anything is started, by reading only.
pub fn conditions(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<(), Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    lease_is_held(rig, facts).map_err(not_met)?;
    phone_is_this(rig, facts).map_err(not_met)?;
    saw(rig, tale, "surya in fastboot");
    let battery = battery_allows(rig, facts.battery_floor).map_err(not_met)?;
    rig.say(&format!("  {battery}"));
    tale.notes.push(battery);
    Ok(())
}

/// The old system sends the phone back to its bootloader, for the next start, and the conditions are read again.
pub fn to_bootloader(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<(), Ending> {
    // the connection ends with the system: only the sending is waited for
    let _ = rig.old(&format!("{}\n", facts.to_bootloader));
    let shows = || rig.serials().is_ok_and(|s| s.contains(&facts.serial));
    if !waited(rig, facts.bootloader_wait, 5, shows) {
        let mut fit = vec![Ending::new(
            Letter::B,
            format!(
                "`{}` on the old system did not bring the phone to fastboot within {} s",
                facts.to_bootloader, facts.bootloader_wait
            ),
        )];
        if let Some(why) = &tale.unguarded {
            fit.push(Ending::new(
                Letter::C,
                format!("and the first start had said UNGUARDED: {why}"),
            ));
        }
        let first = fit[0].clone();
        return Err(Ending::first(&fit).unwrap_or(first));
    }
    conditions(rig, facts, tale).map_err(|mut e| {
        e.why = format!(
            "the second start was not made; the first one's result stands: {}",
            e.why
        );
        e
    })
}

/// The last start's words as the old system kept them, kept here, and what they show. What it has in pstore now is
/// of the boot before it; what it moved to its archive may be of any earlier start.
fn last_words(
    rig: &dyn Rig,
    facts: &Facts,
    file: &str,
    mark: Option<&str>,
) -> Result<String, String> {
    let script = pstore_script(&facts.pstore_now, &facts.pstore_kept);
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
    let files = pstore_files(&said);
    // the console's record of a boot, the file the petter's lines of that boot are in order in
    let console = |f: &&Kept| f.name.contains("console-ramoops");
    let up = format!("{}: up", facts.label);
    let holds_up = |now: bool| files.iter().any(|f| f.now == now && f.text.contains(&up));
    let marked = mark.and_then(|m| {
        let with = || files.iter().filter(|f| f.text.contains(m));
        with().find(console).or_else(|| with().next())
    });
    let kept_words = if marked.is_some() {
        format!("the old system kept this start's words: they hold its mark ({file})")
    } else if holds_up(true) {
        format!("the old system kept the last start's words and they hold `{up}`: its kernel and init ran ({file})")
    } else if holds_up(false) {
        format!(
            "`{up}` is only in the old system's archive, which may be of an earlier start ({file})"
        )
    } else {
        format!("the old system's kept words hold no `{up}` ({file})")
    };
    // the petter's word of this start, also of one that never answered: from the file with its mark, else from the
    // console record of the boot before; never from a file that may be an earlier start's
    let of_this = marked.or_else(|| files.iter().filter(|f| f.now).find(console));
    Ok(match of_this.and_then(|f| last_word(&f.text)) {
        Some(word) => format!(
            "{kept_words}\nthe petter's last word in them: {}",
            match word {
                Ok(Word::Guarded {
                    device,
                    driver,
                    node,
                }) => format!("GUARDED: {device} {driver} {node}"),
                Ok(Word::Unguarded { why }) => format!("UNGUARDED: {why}"),
                Err(why) => why,
            }
        ),
        None if marked.is_none() && files.iter().any(|f| !f.now) => format!(
            "{kept_words}\nno word of the petter is taken: the archive's files may be of earlier starts"
        ),
        None => kept_words,
    })
}

/// The script that reads the old system's pstore. It only reads: each file by itself under its name, with a line end
/// before the next.
fn pstore_script(now: &str, kept: &str) -> String {
    format!(
        "for f in {now}/*; do echo; echo \"@now $f\"; cat \"$f\" 2>/dev/null; done; \
         for f in $(find {kept} -type f 2>/dev/null); do echo; echo \"@kept $f\"; cat \"$f\"; done; true\n"
    )
}

/// One file of the old system's pstore, as [`pstore_script`] gives them.
struct Kept<'a> {
    /// of the boot before the old system, not moved to its archive
    now: bool,
    name: &'a str,
    text: String,
}

fn pstore_files(said: &str) -> Vec<Kept<'_>> {
    let mut files: Vec<Kept> = Vec::new();
    for line in said.lines() {
        let head = line
            .strip_prefix("@now ")
            .map(|name| (true, name))
            .or_else(|| line.strip_prefix("@kept ").map(|name| (false, name)));
        match (head, files.last_mut()) {
            (Some((now, name)), _) => files.push(Kept {
                now,
                name,
                text: String::new(),
            }),
            (None, Some(file)) => {
                file.text.push_str(line);
                file.text.push('\n');
            }
            (None, None) => {}
        }
    }
    files
}

/// The image of this start, started once: it answers as itself, or why not.
enum Came {
    Refused(String),
    Returned,
    Up {
        answered_after: u64,
        is: Identity,
        /// the lab machine's clock when the image said its uptime
        read_at: u64,
        /// the line written into its kernel log, to know this start's words again
        mark: String,
    },
    NotSeen(String),
}

const CAME_BACK: &str = "the phone left fastboot and came back to it: it is at its fastboot screen, and the \
                         bootloader gave no words. Nothing is written and no write is planned on this";

/// One start from memory. The image, the lease, the phone and its battery are checked here, so that no way of running
/// the steps starts anything unchecked.
fn come_up(rig: &dyn Rig, facts: &Facts, tale: &mut Tale, file: &str) -> Result<Came, Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    facts.check().map_err(not_met)?;
    facts.image_is_declared(|| rig.image()).map_err(not_met)?;
    conditions(rig, facts, tale)?;
    let said = rig.boot();
    tale.started_at = Some(rig.seconds());
    let answer = match &said {
        Ok(said) => {
            rig.keep(file, said)
                .unwrap_or_else(|why| rig.say(&format!("  not kept: {why}")));
            boot_answer(said)
        }
        Err(_) => BootAnswer::Nothing,
    };
    let said = said.unwrap_or_else(|why| why);
    match answer {
        BootAnswer::Refused(words) => return Ok(Came::Refused(words)),
        BootAnswer::CameBack => return Ok(Came::Returned),
        BootAnswer::Nothing => {
            if rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
                tale.started_at = None;
                return Err(not_met(format!(
                    "the phone did not leave fastboot: nothing is known to have started.\n{said}"
                )));
            }
            return Ok(Came::NotSeen(format!(
                "`fastboot boot` did not say the phone left, and it is not in fastboot:\n{said}"
            )));
        }
        BootAnswer::LeftFastboot => saw(rig, tale, "it left fastboot after `fastboot boot`"),
    }
    let left = rig.seconds();
    if let Err(why) = rig.answers(facts.answer_wait) {
        return Ok(Came::NotSeen(format!(
            "no answer within {} s: {why}",
            facts.answer_wait
        )));
    }
    let answered_after = rig.seconds() - left;
    Ok(match who_at_first(rig) {
        Ok(is) if is.name == facts.name && is.release == facts.release => {
            let read_at = rig.seconds();
            saw(
                rig,
                tale,
                &format!("the image answered, {} s up", is.uptime),
            );
            let mark = format!("surya-run {}", rig.stamp());
            if let Err(why) = rig.shell(&format!("echo '{mark}' > /dev/kmsg"), SHELL_S) {
                rig.say(&format!(
                    "  this start is not marked in the kernel log: {why}"
                ));
            }
            Came::Up {
                answered_after,
                is,
                read_at,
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

/// Whether a watchdog guards the start: the petter's word, or why it is not known.
pub type Guard = Result<Word, String>;

/// The image's kernel log, where the petter says it.
const KERNEL_LOG: &str = "dmesg";

fn read_guard(rig: &dyn Rig) -> Guard {
    let log = rig
        .shell(KERNEL_LOG, SHELL_S)
        .map_err(|why| format!("the kernel log was not read: {why}"))?;
    last_word(&log)
        .unwrap_or_else(|| Err("the kernel log holds neither of the petter's two lines".into()))
}

/// The petter's word as the report says it; a `FINDING` where it is not the declared watchdog held. Held is what the
/// petter does: that this watchdog's bite resets the phone is not shown by it.
pub fn said_of(guard: &Guard, want: &str) -> String {
    match guard {
        Ok(Word::Guarded {
            device,
            driver,
            node,
        }) => {
            let held = format!("the petter holds {device} (driver {driver}, {node}) and pets it");
            if driver == want {
                held
            } else {
                format!("FINDING: {held}, but its driver is not {want:?}, which device.toml declares")
            }
        }
        Ok(Word::Unguarded { why }) => format!(
            "FINDING: no watchdog guards the start, by the petter's word: {why}: the start is without that last way back"
        ),
        Err(why) => format!("FINDING: whether a watchdog guards the start is not known: {why}"),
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

/// The first start: started once, read, ended by command, the old system seen back and its kept words read. Only a
/// start whose image answered as itself and whose phone came back is returned; anything else is how the run ended.
pub fn first_start(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<Verdict, Ending> {
    let (verdict, mark) = match come_up(rig, facts, tale, "first-boot.txt")? {
        Came::Refused(words) => return Err(Ending::new(Letter::D, Verdict::Refused(words).text())),
        // at its fastboot screen: there is no old system to wait for
        Came::Returned => {
            tale.unread = Some("first-last-words.txt");
            return Err(Ending::new(
                Letter::E,
                Verdict::NotSeen(CAME_BACK.into()).text(),
            ));
        }
        Came::NotSeen(why) => (Verdict::NotSeen(why), None),
        Came::Up {
            answered_after,
            is,
            mark,
            ..
        } => {
            rig.say(&format!("  the image answers: {} {}", is.name, is.release));
            // from here on nothing may leave the image running unheeded: what fails is said, and the start ended
            if let Err(why) = rig.hold() {
                rig.say(&format!("  the lease is not kept: {why}"));
            }
            let guard = read_guard(rig);
            if let Ok(Word::Unguarded { why }) = &guard {
                tale.unguarded = Some(why.clone());
            }
            for (name, command) in readings(&facts.label) {
                let read = rig
                    .shell(&command, SHELL_S)
                    .unwrap_or_else(|why| format!("not read: {why}"));
                rig.keep(&format!("first-{name}.txt"), &read)
                    .unwrap_or_else(|why| rig.say(&format!("  not kept: {why}")));
            }
            rig.say(&format!("  {}", rig.let_go()));
            restart(rig, facts);
            let verdict = Verdict::Started {
                answered_after,
                uptime: is.uptime,
                guard,
                driver: facts.watchdog_driver.clone(),
            };
            (verdict, Some(mark))
        }
    };
    rig.say(&format!("  {}", verdict.text()));
    rig.keep("first-verdict.txt", &verdict.text())
        .unwrap_or_else(|why| rig.say(&format!("  the verdict was not kept: {why}")));
    if let Verdict::NotSeen(_) = verdict {
        restart(rig, facts);
    }
    let bound = after_start(rig, facts, tale);
    let reached = await_old(rig, facts, tale, bound, true);
    let words = match reached {
        Reached::Old => last_words(rig, facts, "first-last-words.txt", mark.as_deref())
            .unwrap_or_else(|why| why),
        Reached::Fastboot => {
            tale.unread = Some("first-last-words.txt");
            "the phone is at its fastboot screen".into()
        }
        Reached::Nothing => {
            let mut gone = nothing_answers(rig, facts, tale, bound);
            gone.why = format!("{}\n{}", verdict.text(), gone.why);
            return Err(gone);
        }
    };
    rig.say(&format!("  {words}"));
    match (&verdict, reached) {
        (Verdict::Started { .. }, Reached::Old) => Ok(verdict),
        (Verdict::Started { .. }, _) => Err(Ending::new(
            Letter::I,
            format!(
                "{}\nbut after its restart the phone went to its fastboot screen, not to its old system",
                verdict.text()
            ),
        )),
        _ => Err(Ending::new(
            Letter::E,
            format!("{}\n{words}", verdict.text()),
        )),
    }
}

/// Hold the image past its window, let the lease go, and see the image restart by itself.
fn held_and_let_go(
    rig: &dyn Rig,
    facts: &Facts,
    guard: &Guard,
    read: (u64, u64),
) -> Result<(), (Letter, String)> {
    rig.hold()
        .map_err(|why| (Letter::I, format!("the lease is not kept: {why}")))?;
    let mut seen = 0;
    let mut unanswered = 0;
    // the image's uptime and the lab machine's clock when it was last read, and the uptime of the first silence
    let mut last = read;
    let mut quiet_at = 0;
    while seen < facts.hold_until {
        rig.pause(facts.lease.period.min(10));
        let asked_at = last.0 + (rig.seconds() - last.1);
        match same_boot(rig, last.0) {
            Ok(is) => {
                seen = is.uptime;
                last = (is.uptime, rig.seconds());
                unanswered = 0;
            }
            Err(_) if unanswered < 2 => {
                if unanswered == 0 {
                    quiet_at = asked_at;
                }
                unanswered += 1;
            }
            Err(why) => {
                let window = facts.lease.window;
                let gone = format!(
                    "the image stopped answering at about uptime {quiet_at} s, though held to {} s",
                    facts.hold_until
                );
                let cause = if quiet_at + EARLY_S < window {
                    format!(
                        "{gone}, before its {window} s window: the petter never ends a boot sooner, so this is not shown to \
                         be the lease's doing (a crash or a lost link looks the same)"
                    )
                } else {
                    match guard {
                        Err(unread) => format!(
                            "{gone}. Whether a watchdog guards the start is not known ({unread}), so neither is the cause: \
                             unguarded, the petter never reads the lease and the boot ends at its window; guarded, a \
                             renewal was refused or lost"
                        ),
                        // the petter restarted a boot whose lease it did not have
                        Ok(_) => format!(
                            "the lease lapsed while it was being renewed: {gone}. A renewal was refused (more than \
                             lease_ahead {} s ahead) or did not arrive: not a fault of the phone, unless the kept words \
                             show a panic (a crash after the window looks the same)",
                            facts.lease.lease_ahead
                        ),
                    }
                };
                return Err((Letter::I, format!("{cause}. {} ({why})", rig.let_go())));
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
    let gone = waited(rig, facts.lapse_wait + SILENCE_S, 5, || {
        let asked_from = rig.seconds() - let_go;
        if same_boot(rig, seen).is_ok() {
            quiet = 0;
            return false;
        }
        if quiet == 0 {
            quiet_from = asked_from;
        }
        quiet += 1;
        quiet >= 3
    });
    let gone = gone && quiet_from <= facts.lapse_wait;
    if !gone {
        return Err((
            Letter::H,
            format!(
                "the lease was let go and the image still answered {} s later: it does not restart by itself. It was \
                 told to restart",
                facts.lapse_wait
            ),
        ));
    }
    if quiet_from < earliest {
        return Err((
            Letter::I,
            format!(
                "the image stopped answering {quiet_from} s after the renewals stopped, sooner than the lease can lapse \
                 ({earliest} s): not shown to be the lease's doing"
            ),
        ));
    }
    rig.say(&format!(
        "  the image stopped answering {quiet_from} s after the renewals stopped"
    ));
    Ok(())
}
/// What the second start came to, as the image showed it.
enum Second {
    /// the lease held the image past its window and letting it go restarted it
    Passed(String),
    /// unguarded, and the image ended by its own window: as it must, and no pass of the lease
    NotTried(String),
    Failed(Letter, String),
}

/// With no watchdog guarding the petter never reads the lease: nothing is renewed, and the image ends at its window.
/// `read` is the image's uptime and the lab machine's clock when it was read; `why` the petter's own.
fn ended_by_its_window(rig: &dyn Rig, facts: &Facts, read: (u64, u64), why: &str) -> Second {
    let window = facts.lease.window;
    let latest = window + facts.window_slack;
    // the image's uptime now, by what it last said and the time since
    let uptime = |(said, at): (u64, u64)| said + (rig.seconds() - at);
    let mut last = read;
    let (mut quiet, mut quiet_at) = (0, 0);
    // a watchdog the petter takes on a later beat
    let mut later = None;
    // the three unanswered probes are waited for past the latest end
    let bound = latest.saturating_sub(uptime(last)) + SILENCE_S;
    let gone = waited(rig, bound, 5, || {
        let asked_at = uptime(last);
        if let Ok(is) = same_boot(rig, last.0) {
            last = (is.uptime, rig.seconds());
            quiet = 0;
            let guard = read_guard(rig);
            if let Ok(Word::Guarded { .. }) = guard {
                later = Some(said_of(&guard, &facts.watchdog_driver));
            }
            return false;
        }
        if quiet == 0 {
            quiet_at = asked_at;
        }
        quiet += 1;
        quiet >= 3
    });
    let mut saw = format!("the petter's last word before the hold: UNGUARDED: {why}");
    if let Some(later) = &later {
        saw.push_str(&format!(
            "; later it said GUARDED ({later}), and nothing was renewed: this is no lost renewal"
        ));
    }
    if !gone || quiet_at > latest {
        return Second::Failed(
            Letter::H,
            format!(
                "a fault of the petter: nothing was renewed ({saw}), and the image did not end at its {window} s window: \
                 it still answered past uptime {latest} s. It was told to restart"
            ),
        );
    }
    if quiet_at + EARLY_S < window {
        return Second::Failed(
            Letter::I,
            format!(
                "no watchdog guarded the start ({saw}), and the image stopped answering at uptime {quiet_at} s, sooner \
                 than its {window} s window: not shown to be the window"
            ),
        );
    }
    let next = if later.is_some() {
        "why the watchdog was taken so late"
    } else {
        "the watchdog's name or module"
    };
    Second::NotTried(format!(
        "the image ended by its own window, as it must with nothing renewed; the lease was not tried ({saw}). Not a \
         pass of the lease: the next step is {next}"
    ))
}

/// The second start's course, by the petter's last word before the hold, read before anything is judged.
fn tried(rig: &dyn Rig, facts: &Facts, read: (u64, u64)) -> Second {
    let guard = read_guard(rig);
    if let Ok(Word::Unguarded { why }) = &guard {
        return ended_by_its_window(rig, facts, read, why);
    }
    match held_and_let_go(rig, facts, &guard, read) {
        Ok(()) => Second::Passed(format!(
            "the lease held the image, and letting it go restarted it\n{}",
            said_of(&guard, &facts.watchdog_driver)
        )),
        Err((letter, why)) => Second::Failed(letter, why),
    }
}

/// The second start, with the lease let go on purpose. It passes only when the old system then came back by itself:
/// a hung image stops answering too. What passed is returned; anything else is how the run ended.
pub fn second_start(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<String, Ending> {
    let (outcome, mark) = match come_up(rig, facts, tale, "second-boot.txt")? {
        Came::Refused(words) => return Err(Ending::new(Letter::D, Verdict::Refused(words).text())),
        Came::Returned => {
            tale.unread = Some("second-last-words.txt");
            return Err(Ending::new(
                Letter::E,
                Verdict::NotSeen(CAME_BACK.into()).text(),
            ));
        }
        Came::NotSeen(why) => (
            Second::Failed(Letter::E, Verdict::NotSeen(why).text()),
            None,
        ),
        Came::Up {
            mark, is, read_at, ..
        } => (tried(rig, facts, (is.uptime, read_at)), Some(mark)),
    };
    let (Second::Passed(said) | Second::NotTried(said) | Second::Failed(_, said)) = &outcome;
    rig.say(&format!("  {said}"));
    if let Second::Failed(..) = outcome {
        // whatever failed, the image is not left running
        restart(rig, facts);
    }
    let bound = after_start(rig, facts, tale);
    let reached = await_old(rig, facts, tale, bound, true);
    let outcome = match (outcome, reached) {
        (Second::Passed(said) | Second::NotTried(said), Reached::Fastboot) => Second::Failed(
            Letter::I,
            format!(
                "{said}\nbut the phone then went to its fastboot screen, not to its old system"
            ),
        ),
        (outcome, _) => outcome,
    };
    let (Second::Passed(told) | Second::NotTried(told) | Second::Failed(_, told)) = &outcome;
    rig.keep("second-verdict.txt", told)
        .unwrap_or_else(|why| rig.say(&format!("  the verdict was not kept: {why}")));
    let words = match reached {
        Reached::Old => last_words(rig, facts, "second-last-words.txt", mark.as_deref())
            .unwrap_or_else(|why| why),
        Reached::Fastboot => {
            tale.unread = Some("second-last-words.txt");
            "the phone is at its fastboot screen".into()
        }
        Reached::Nothing => {
            let mut gone = nothing_answers(rig, facts, tale, bound);
            gone.why = format!("{told}\n{}", gone.why);
            return Err(gone);
        }
    };
    rig.say(&format!("  {words}"));
    match outcome {
        Second::Passed(told) => Ok(format!("{told}\n{words}")),
        Second::NotTried(why) => Err(Ending::new(Letter::C, format!("{why}\n{words}"))),
        Second::Failed(letter, why) => Err(Ending::new(letter, format!("{why}\n{words}"))),
    }
}

/// Where the phone is left, sent there where it waits at its fastboot screen. Only under the lease, and only a phone
/// that is shown to be surya is sent anything.
/// The old system answers: the words of a start that ended at the fastboot screen can be read now.
fn on_old_system(rig: &dyn Rig, facts: &Facts, tale: &mut Tale, how: &str) -> String {
    let how = format!("{how}, seen by ssh");
    match tale.unread.take() {
        Some(file) => {
            let words = last_words(rig, facts, file, None).unwrap_or_else(|why| why);
            format!("{how}\n{words}")
        }
        None => how,
    }
}

fn leave_home(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> String {
    if let Err(why) = lease_is_held(rig, facts) {
        return format!("nothing is sent and nothing is read: {why}");
    }
    let listed = || rig.serials().is_ok_and(|s| s.contains(&facts.serial));
    if !listed() {
        if tale.started_at.is_none() {
            return if old_is_this(rig, facts) {
                "on its old system, seen by ssh; nothing was sent to it".into()
            } else {
                "not in fastboot, and its old system does not answer; nothing was sent to it".into()
            };
        }
        let bound = after_start(rig, facts, tale);
        match await_old(rig, facts, tale, bound, true) {
            Reached::Old => return on_old_system(rig, facts, tale, "on its old system"),
            Reached::Fastboot => {}
            Reached::Nothing => {
                let gone = nothing_answers(rig, facts, tale, bound);
                let why = gone.why.clone();
                tale.found.push(gone);
                return why;
            }
        }
    }
    if let Err(why) = phone_is_this(rig, facts) {
        return format!("at its fastboot screen; nothing is sent to it: {why}");
    }
    if let Err(why) = rig.reboot() {
        return format!("at its fastboot screen still: `fastboot reboot` failed: {why}");
    }
    // without the means to see the old system, its silence says nothing of the phone
    if let Err(why) = rig.can_see_old() {
        return format!(
            "sent from its fastboot screen to its old system, which was not looked for: {why}"
        );
    }
    // the serial may be listed a moment longer: only the old system is looked for
    if await_old(rig, facts, tale, facts.back_wait, false) == Reached::Old {
        return on_old_system(
            rig,
            facts,
            tale,
            "sent from its fastboot screen to its old system",
        );
    }
    if listed() {
        return format!(
            "at its fastboot screen: it was told to restart and is there again after {} s",
            facts.back_wait
        );
    }
    let gone = nothing_answers(rig, facts, tale, facts.back_wait);
    let why = gone.why.clone();
    tale.found.push(gone);
    why
}

/// The end of every run, however it came: the phone is left on its old system where that can be done, and the outcome
/// is kept and said in the last lines. After "nothing answers" nothing more is sent.
pub fn end_of_run(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Ending {
    if tale.found.is_empty() {
        let letter = if tale.started_at.is_some() {
            Letter::I
        } else {
            Letter::G
        };
        tale.found
            .push(Ending::new(letter, "the run was stopped before its end"));
    }
    let phone = if tale.found.iter().any(|e| e.letter == Letter::F) {
        "nothing more is sent to it".into()
    } else {
        leave_home(rig, facts, tale)
    };
    let mut told = Vec::new();
    told.extend(tale.notes.iter().cloned());
    let found = Ending::first(&tale.found)
        .unwrap_or_else(|| Ending::new(Letter::I, "the run holds no ending"));
    told.push(found.why);
    told.push(format!("The phone: {phone}"));
    let ending = Ending::new(found.letter, told.join("\n"));
    if let Err(why) = rig.keep("outcome.txt", &ending.text()) {
        rig.say(&format!(
            "  the outcome was not written to the run's folder: {why}"
        ));
    }
    rig.say(&ending.text());
    ending
}

#[cfg(test)]
#[path = "from_memory_tests.rs"]
mod tests;
