//! Does our image, started from memory with the old system in place, find no root of ours and reach the bootloader by
//! the word, by itself? (procedures/way-to-fastboot.md; item surya-starts-from-boot, moment 0 of first-write.md.) The
//! decisions; what is reached is behind [`Rig`] and [`Cable`]. Nothing here flashes, erases or writes.

use crate::ending::{self, Tale};
use crate::from_memory::{
    await_base, boot_answer, conditions, kept_answers, leave_home, left, phone_is_this, waited,
    AtFastboot, BootAnswer, Facts, Reached, Rig,
};
use crate::to_fastboot::bring_to_fastboot;
use lpoco_root_finder::{Reason, Report, Verdict};

/// The values of `[procedures.surya-way-to-fastboot]` this run reads.
#[derive(Debug, Clone)]
pub struct Way {
    pub partition: String,
    pub word: String,
    pub starts: u32,
    /// seconds for the line on the port, from the moment the phone left fastboot
    pub line_wait: u64,
    /// seconds for the phone in fastboot again, from the word
    pub fastboot_wait: u64,
    /// the run begins at the fastboot screen and leaves surya there: its old system is not started
    pub stays_in_fastboot: bool,
}

/// The finder's port on the started image.
pub trait Cable {
    /// Connect, read the finder's one line, and answer with `word` when given.
    fn exchange(&self, word: Option<&str>) -> Result<String, String>;
}

/// The letters a run ends on. The first that happens ends the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Letter {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    N,
}

impl Letter {
    pub fn letter(self) -> char {
        match self {
            Letter::A => 'a',
            Letter::B => 'b',
            Letter::C => 'c',
            Letter::D => 'd',
            Letter::E => 'e',
            Letter::F => 'f',
            Letter::G => 'g',
            Letter::H => 'h',
            Letter::I => 'i',
            Letter::N => 'n',
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Letter::A => "every start: no root of ours on userdata, nothing written, and surya in fastboot by itself",
            Letter::B => "from our image surya came back to its old system, not to fastboot",
            Letter::C => "the image could not read userdata",
            Letter::D => "the start was refused, with the bootloader's words",
            Letter::E => "surya came to fastboot and the finder's line was not read",
            Letter::F => "surya is not seen where it should be: nothing answers, or the old system did not come back",
            Letter::G => "a condition not met: the start it was for was not made",
            Letter::H => "the image did not leave: the word did not restart it",
            Letter::I => "the run was stopped before its end",
            Letter::N => "the finder said something else than expected",
        }
    }

    pub fn next(self) -> &'static str {
        match self {
            Letter::A => "moments 0, 2 and 3 of procedures/first-write.md are shown: record it on the item surya-starts-from-boot",
            Letter::B => "read the run's folder (boot-N.txt, dmesg-N.txt, line-N.txt): whether restart2 was reached; the word from our image is not shown, nothing is written until it is",
            Letter::C => "read line-N.txt and dmesg-N.txt for the storage; no other start",
            Letter::D => "read the words; no other start",
            Letter::E => "whether the image ran is not shown: read boot-N.txt and the lab's USB log, then run again",
            Letter::F => "stop, touch nothing, tell the lane coordinator: the author is asked for one key press",
            Letter::G => "put right what the run says was not met, then the run may be made",
            Letter::H => "the petter ends the image at its window; read the run's folder; no other start",
            Letter::I => "read the run's folder; the run may be made again when the reason it stopped is known",
            Letter::N => "read line-N.txt: a root found, another reason or a sector written is a finding; nothing is written to the phone until it is explained",
        }
    }
}

/// What ended a run short of (a).
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub letter: Letter,
    pub why: String,
}

impl Stop {
    pub fn new(letter: Letter, why: impl Into<String>) -> Stop {
        Stop {
            letter,
            why: why.into(),
        }
    }
}
/// surya at its fastboot screen, sent there from its old system where it was there. A run that stays in fastboot
/// begins there: nothing is sent to an old system.
pub fn brought_to_fastboot(
    rig: &dyn Rig,
    facts: &Facts,
    way: &Way,
    tale: &mut Tale,
) -> Result<(), Stop> {
    if way.stays_in_fastboot && !rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
        return Err(Stop::new(
            Letter::G,
            format!(
                "this run begins at the fastboot screen and {} is not there: nothing is sent to it",
                facts.serial
            ),
        ));
    }
    bring_to_fastboot(rig, facts, tale).map_err(|e| {
        let letter = match e.letter {
            ending::Letter::F => Letter::F,
            ending::Letter::H => Letter::H,
            _ => Letter::G,
        };
        Stop::new(letter, e.why)
    })
}

/// The starts in a row, each from fastboot to fastboot.
pub fn starts(
    rig: &dyn Rig,
    cable: &dyn Cable,
    facts: &Facts,
    way: &Way,
    tale: &mut Tale,
) -> Result<(), Stop> {
    (1..=way.starts).try_for_each(|n| {
        one_start(rig, cable, facts, way, tale, n)
            .map_err(|s| Stop::new(s.letter, format!("start {n} of {}: {}", way.starts, s.why)))
    })
}

fn one_start(
    rig: &dyn Rig,
    cable: &dyn Cable,
    facts: &Facts,
    way: &Way,
    tale: &mut Tale,
    n: u32,
) -> Result<(), Stop> {
    conditions(rig, facts, tale).map_err(|e| Stop::new(Letter::G, e.why))?;
    started(rig, facts, tale, n)?;
    let line = line_read(rig, cable, facts, way);
    kept_log(rig, n);
    let report = report(rig, &line?, n)?;
    expected(&report, way)?;
    // the word ends the finder's wait; without it the finder restarts by itself when its time is up
    let _ = cable.exchange(Some(&way.word));
    in_fastboot_again(rig, facts, way, tale)?;
    rig.say(&format!("  start {n}: in fastboot by itself"));
    Ok(())
}

/// The image is started. A `fastboot boot` that failed may have started it all the same: the serial decides.
fn started(rig: &dyn Rig, facts: &Facts, tale: &mut Tale, n: u32) -> Result<(), Stop> {
    let said = rig.boot();
    tale.started_at = Some(rig.seconds());
    let answer = said
        .as_ref()
        .map_or(BootAnswer::Nothing, |said| boot_answer(said));
    let said = said.unwrap_or_else(|why| why);
    rig.say(&said);
    keep(rig, &format!("boot-{n}.txt"), &said);
    match answer {
        BootAnswer::Refused(words) => Err(Stop::new(Letter::D, words)),
        BootAnswer::CameBack => Err(Stop::new(
            Letter::E,
            "the phone left fastboot and came back to it before it was seen as ours",
        )),
        BootAnswer::Nothing if rig.serials().is_ok_and(|s| s.contains(&facts.serial)) => {
            tale.started_at = None;
            Err(Stop::new(
                Letter::G,
                format!(
                    "the phone did not leave fastboot: nothing is known to have started: {said}"
                ),
            ))
        }
        BootAnswer::Nothing | BootAnswer::LeftFastboot => Ok(()),
    }
}

/// A record of the run; one that cannot be kept is said and ends nothing: the phone is what matters.
fn keep(rig: &dyn Rig, name: &str, text: &str) {
    if let Err(why) = rig.keep(name, text) {
        rig.say(&format!("  {name} not kept: {why}"));
    }
}

/// The finder's line, or what the phone did instead.
fn line_read(rig: &dyn Rig, cable: &dyn Cable, facts: &Facts, way: &Way) -> Result<String, Stop> {
    let mut line = None;
    let mut last = String::from("never asked");
    waited(rig, way.line_wait, 3, || {
        match cable.exchange(None) {
            Ok(said) => line = Some(said),
            Err(why) => last = why,
        }
        line.is_some() || rig.serials().is_ok_and(|s| s.contains(&facts.serial))
    });
    line.ok_or_else(|| without_a_line(rig, facts, &last))
}

fn report(rig: &dyn Rig, line: &str, n: u32) -> Result<Report, Stop> {
    keep(rig, &format!("line-{n}.txt"), line);
    rig.say(&format!("  the image says: {}", line.trim()));
    serde_json::from_str(line.trim())
        .map_err(|e| Stop::new(Letter::N, format!("not a finder's line ({e}): {line:?}")))
}

fn without_a_line(rig: &dyn Rig, facts: &Facts, last: &str) -> Stop {
    let in_fastboot = || Stop::new(Letter::E, format!("surya is in fastboot; the port: {last}"));
    if rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
        return in_fastboot();
    }
    if rig.shell("true", 4).is_ok() {
        return Stop::new(
            Letter::H,
            format!("the image answers its shell and not the finder's port: {last}"),
        );
    }
    match await_base(rig, facts, &mut Tale::default(), facts.back_wait, true) {
        Reached::Fastboot => in_fastboot(),
        Reached::Kept => Stop::new(
            Letter::B,
            format!("the kept Debian is back and no line was read; the port: {last}"),
        ),
        Reached::Nothing => Stop::new(Letter::F, format!("the port: {last}")),
    }
}

/// The image's kernel log, taken while it still answers; a log that is not there stops nothing.
fn kept_log(rig: &dyn Rig, n: u32) {
    match rig.shell("dmesg", 8) {
        Ok(log) => keep(rig, &format!("dmesg-{n}.txt"), &log),
        Err(why) => rig.say(&format!("  the image's log was not taken: {why}")),
    }
}

/// No ext filesystem at the head of userdata (the old system's is a partition table), and no sector written.
fn expected(report: &Report, way: &Way) -> Result<(), Stop> {
    if let Verdict::Unread { why } = &report.verdict {
        return Err(Stop::new(Letter::C, why.clone()));
    }
    let no_root = Verdict::NoRoot {
        reason: Reason::NoExtFilesystem {},
    };
    let untouched = report
        .sectors
        .is_some_and(|s| s.written == 0 && s.discarded == 0);
    (report.partition == way.partition && report.verdict == no_root && untouched)
        .then_some(())
        .ok_or_else(|| Stop::new(Letter::N, report.line()))
}

fn in_fastboot_again(rig: &dyn Rig, facts: &Facts, way: &Way, tale: &mut Tale) -> Result<(), Stop> {
    match await_base(rig, facts, tale, way.fastboot_wait, true) {
        Reached::Fastboot => Ok(()),
        Reached::Kept => Err(Stop::new(
            Letter::B,
            "after the finder's line the kept Debian came, not fastboot",
        )),
        Reached::Nothing if rig.shell("true", 4).is_ok() => Err(Stop::new(
            Letter::H,
            format!("the image still answers {} s on", way.fastboot_wait),
        )),
        Reached::Nothing => Err(Stop::new(
            Letter::F,
            format!(
                "neither fastboot nor the old system in {} s",
                way.fastboot_wait
            ),
        )),
    }
}

/// The end of every run: surya is left on its old system (as the start from memory leaves it: under the lease, and
/// only the phone that says it is surya), or, where the run stays in fastboot, at its fastboot screen with nothing
/// sent to it over fastboot; and the outcome is written. `ran` is None for a run cut short, which is never (a); a run
/// that passed but whose phone is not seen where it is to be left is (f).
pub fn closed(
    rig: &dyn Rig,
    facts: &Facts,
    way: &Way,
    tale: &mut Tale,
    ran: Option<&Result<(), Stop>>,
) -> (Letter, String) {
    let (mut letter, mut why) = match ran {
        Some(Ok(())) => (Letter::A, "all starts passed".to_string()),
        Some(Err(stop)) => (stop.letter, stop.why.clone()),
        None => (Letter::I, "the run was stopped before its end".to_string()),
    };
    let left = if letter == Letter::F {
        "nothing more is sent to it".to_string()
    } else if way.stays_in_fastboot {
        left(rig, facts, tale, AtFastboot::Stay)
    } else {
        leave_home(rig, facts, tale)
    };
    if letter == Letter::A {
        let missing = if way.stays_in_fastboot {
            phone_is_this(rig, facts)
                .err()
                .map(|e| format!("surya is not at its fastboot screen after them: {e}"))
        } else {
            (!kept_answers(rig, facts))
                .then(|| "surya's old system does not answer after them".into())
        };
        if let Some(missing) = missing {
            letter = Letter::F;
            why = format!("all starts passed, and {missing}");
        }
    }
    let text = format!(
        "{why}\nOUTCOME ({c}): {}\nNEXT ({c}): {}\n{left}\n",
        letter.words(),
        letter.next(),
        c = letter.letter()
    );
    (letter, text)
}

#[cfg(test)]
#[path = "way_to_fastboot_tests.rs"]
mod tests;
