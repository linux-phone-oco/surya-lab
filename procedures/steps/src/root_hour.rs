//! The root held for an hour (`--stage hour`) and the lease let lapse (`--stage lapse`), after the steps of
//! [`crate::root_start`]: what a check at boot alone does not see (docs research one-flow-and-lab-layout, section 13).

use crate::cable;
use crate::from_memory::Reached;
use crate::hour_notes::{self, beside, idle_percent, top, PROCS};
use crate::root_ending::Letter;
use crate::root_start::{
    ask, back_on_the_kept, next_beat, written_last, RootFacts, RootRig, RootTale, HEALTH_S,
};
use crate::root_way_out::made_unwell;

/// Seconds between two notes of what the phone says of itself.
const NOTE_EVERY_S: u64 = 60;
/// Seconds before a question that was not answered is asked the second time.
const RETRY_AFTER_S: u64 = 5;
/// A kernel that began this much sooner than the lease reaches still began by the lapse: the petter looks in
/// beats, and both uptimes are whole seconds.
const LAPSE_SLACK_S: u64 = 10;

/// One note: uptime, memory, every temperature the kernel names, what each power supply says of the battery, and the
/// cores' time so far (the idle share since the last note is worked out here).
pub const NOTE: &str = "echo \"@up=$(cut -d. -f1 /proc/uptime)\"\n\
     echo \"@mem=$(sed -n 's/^MemAvailable: *//p' /proc/meminfo)\"\n\
     echo \"@temp=$(for z in /sys/class/thermal/thermal_zone*; do t=$(cat $z/temp 2>/dev/null) && printf '%s:%s ' \"$(cat $z/type)\" \"$t\"; done)\"\n\
     echo \"@battery=$(grep -hE '_(CAPACITY|VOLTAGE_NOW|TEMP|STATUS)=' /sys/class/power_supply/*/uevent 2>/dev/null | tr '\\n' ' ')\"\n\
     echo \"@stat=$(sed -n 1p /proc/stat)\"\n\
     echo \"@lease=$(cat /run/surya/lease 2>/dev/null)\"\n";
/// The beat of the timer of a root that writes its own lease (parts/up.toml, `OnUnitActiveSec`).
pub const RENEWER_BEAT_S: u64 = 30;

/// The processes with the most CPU time, as held.txt keeps them under `word`; a root that does not answer this keeps
/// none, and the hold is judged by its notes alone.
fn keep_the_top(rig: &dyn RootRig, facts: &RootFacts, tale: &RootTale, word: &str) {
    if let Ok(said) = asked(rig, facts, tale, PROCS) {
        let lines = top(&said);
        if !lines.is_empty() {
            rig.add("held.txt", &format!("{word}\n{}\n", lines.join("\n")));
        }
    }
}

/// The check run once more, by its own service: the moment the last run ended is said first, so that this run's end is
/// told from it.
const AGAIN: &str = "echo \"@was=$(systemctl show -P ExecMainExitTimestampMonotonic lpoco-health.service)\"; systemctl start --no-block lpoco-health.service";
const ENDED: &str = "echo \"@end=$(systemctl show -P ExecMainExitTimestampMonotonic lpoco-health.service)\"; echo \"@health=$(systemctl show -P ExecMainStatus lpoco-health.service)\"";

fn value<'a>(said: &'a str, key: &str) -> Option<&'a str> {
    said.lines()
        .find_map(|l| l.trim().strip_prefix(key))
        .map(str::trim)
}

fn asked(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &RootTale,
    script: &str,
) -> Result<String, String> {
    ask(rig, facts, tale, script).map(|said| said.out)
}

/// One dropped link is no dead root: asked once more, still inside the lease's reach.
fn asked_twice(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &RootTale,
    script: &str,
) -> Result<String, String> {
    asked(rig, facts, tale, script).or_else(|_| {
        rig.pause(RETRY_AFTER_S);
        asked(rig, facts, tale, script)
    })
}

/// Held for `[procedures.surya-start-root-from-memory] hold` seconds by lease renewals, a note each minute in
/// held.txt. A root that stops answering, or that shows a younger uptime, ends the run on (m).
pub fn held(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let began = rig.seconds();
    // judged at the end against this (cable_kept); a cable that cannot be read now is one that cannot be told then
    tale.cable_at_hold = rig.cable().ok().map(|cable| cable::Start {
        at: rig.time_of_day(),
        own: cable.own,
    });
    let mut next_note = began;
    let mut up = 0;
    // the notes as they are kept, for the line at the end, and the last reading of the cores' time
    let (mut notes, mut stat) = (String::new(), String::new());
    keep_the_top(rig, facts, tale, "@top at the hold's start:");
    loop {
        let due = rig.seconds() >= next_note;
        let passed = rig.seconds().saturating_sub(began);
        // the keeper's own lease lapses in 90 minutes, and the hour with its start and end can pass that
        if due {
            if let Err(why) = rig.renew_keeper() {
                return Err(tale.end_on(
                    Letter::I,
                    format!("{passed} s into the hold the phone's lease was not renewed: {why}"),
                ));
            }
        }
        let script = if due { NOTE } else { "" };
        let said = asked_twice(rig, facts, tale, script);
        let restarted = said.as_ref().ok().and_then(|said| {
            let is: u64 = value(said, "@up=")?.parse().ok()?;
            let was = std::mem::replace(&mut up, is);
            (is < was).then(|| format!("its uptime went from {was} s to {is} s"))
        });
        match (said, restarted) {
            (Ok(said), None) => {
                if due {
                    next_note += NOTE_EVERY_S;
                    let now = value(&said, "@stat=").unwrap_or_default();
                    let mut note = said.clone();
                    if let Some(idle) = idle_percent(&stat, now) {
                        note.push_str(&format!("@idle={idle:.1}\n"));
                    }
                    stat = now.to_string();
                    notes.push_str(&note);
                    rig.add("held.txt", &note);
                }
            }
            (Err(why), _) | (Ok(_), Some(why)) => {
                return Err(tale.end_on(
                    Letter::M,
                    format!("the root ended {passed} s into its hold: {why}"),
                ));
            }
        }
        if passed >= facts.hold {
            keep_the_top(rig, facts, tale, "@top at the hold's end:");
            let proven = rig
                .proven_hour()
                .map(|(name, held)| (name, hour_notes::hour(&held)));
            let line = beside(&hour_notes::hour(&notes), proven.as_ref());
            rig.say(&format!("  {line}"));
            rig.add(
                "held.txt",
                &format!("{line}\nheld {passed} s, uptime {up} s\n"),
            );
            return Ok(());
        }
        next_beat(rig, facts);
    }
}

/// The health check run again at the end of the hold, its report kept as health-end.txt.
pub fn health_at_the_end(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    let gone = |tale: &mut RootTale, why: String| {
        Err(tale.end_on(
            Letter::M,
            format!("the root ended under the check at the hold's end: {why}"),
        ))
    };
    let was = match asked(rig, facts, tale, AGAIN) {
        Ok(said) => value(&said, "@was=").unwrap_or_default().to_string(),
        Err(why) => return gone(tale, why),
    };
    let began = rig.seconds();
    let status = loop {
        next_beat(rig, facts);
        let said = match asked(rig, facts, tale, ENDED) {
            Ok(said) => said,
            Err(why) => return gone(tale, why),
        };
        let ended = value(&said, "@end=").is_some_and(|e| !matches!(e, "" | "0") && e != was);
        if ended {
            break value(&said, "@health=").map(String::from);
        }
        if rig.seconds().saturating_sub(began) >= HEALTH_S {
            break None;
        }
    };
    let report = match asked(rig, facts, tale, "lpoco-health latest") {
        Ok(said) => said,
        Err(why) => return gone(tale, why),
    };
    rig.keep("health-end.txt", &report);
    match status.as_deref() {
        Some(status) => {
            if let Err(why) = crate::health::well(status, &report, &facts.gaps) {
                tale.end_on(Letter::N, format!("at the hold's end: {why}"));
            }
        }
        None => {
            tale.end_on(
                Letter::N,
                format!("the health check at the hold's end did not end within {HEALTH_S} s"),
            );
        }
    }
    Ok(())
}

/// What the cable's judge asks the phone: only whether it answers.
pub const ANSWERS: &str = "true # does the phone answer over the cable";

/// The cable at the hold's end: did the link and the address on it stay (cable.rs), and does the phone answer over
/// it? A loss, or a journal that cannot say, is (n) and the run goes on.
pub fn cable_kept(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let said = rig.cable().and_then(|cable| {
        let start = tale.cable_at_hold.as_ref().ok_or(
            "it cannot be told whether the cable was kept: it was not read when the hold began",
        )?;
        let kept = cable::kept(&cable, start, rig.time_of_day())?;
        asked_twice(rig, facts, tale, ANSWERS).map_err(|why| {
            format!(
                "the phone did not answer over the cable at {} at the hold's end: {why}",
                cable.phone
            )
        })?;
        Ok(format!("{kept}; the phone answered at {}", cable.phone))
    });
    let line = match said {
        Ok(line) => line,
        Err(why) => {
            tale.end_on(Letter::N, why.clone());
            why
        }
    };
    rig.say(&format!("  {line}"));
    rig.keep("cable.txt", &format!("{line}\n"));
    Ok(())
}

/// What a password login as `user` came to, against the run: let in, refused in other words, or refused by a server
/// that would take a password.
pub fn login_wrong(user: &str, let_in: bool, said: &str) -> Option<String> {
    if let_in {
        return Some(format!("a password login as {user} was let in"));
    }
    let methods = said
        .split_once("Permission denied (")
        .and_then(|(_, after)| after.split_once(')'))
        .map(|(methods, _)| methods);
    match methods {
        Some(methods) if methods.split(',').all(|m| m == "publickey") => None,
        Some(methods) => Some(format!(
            "the root's sshd offers {user} more than keys: {methods}"
        )),
        None => Some(format!(
            "the password login as {user} was not refused by sshd's own word: {}",
            said.trim()
        )),
    }
}

/// A user the root does not have.
const MADE_UP: &str = "nobody-of-ours";

/// A password login is tried as root and as a made-up user, and both must be refused. No password is sent: the server
/// must not offer the method.
pub fn passwords_refused(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    let mut kept = String::new();
    for user in ["root", MADE_UP] {
        if let Err(why) = asked(rig, facts, tale, "") {
            return Err(tale.end_on(Letter::M, format!("the root ended: {why}")));
        }
        let (let_in, said) = match rig.password_login(user) {
            Ok(answer) => answer,
            Err(why) => (false, why),
        };
        kept.push_str(&format!("{user}: let in {let_in}: {}\n", said.trim()));
        if let Some(why) = login_wrong(user, let_in, &said) {
            tale.end_on(Letter::N, why);
        }
    }
    rig.keep("logins.txt", &kept);
    Ok(())
}

/// `--stage default-lapse`: nothing renews the lease after the last question; under D's petter line surya goes to
/// fastboot by the word, no sooner than the lease reaches, and nothing on its storage starts. A root that writes its
/// own lease is made unwell first: the unit it calls well is stopped.
pub fn lapsed_into_fastboot(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    let asked_at = rig.seconds();
    written_last(rig, facts, tale);
    let reach = match facts.own_reach {
        None => {
            rig.say(&format!(
                "  the lease is not renewed any more: it lapses {} s from here, or at the window where that is later",
                facts.reach
            ));
            facts.reach
        }
        Some(own) => {
            if let Err(why) = made_unwell(rig, facts, tale) {
                return Err(tale.end_on(Letter::P, format!("the root was not made unwell: {why}")));
            }
            rig.say(&format!(
                "  the unit the root calls well is stopped: its own lease lapses within {own} s from here"
            ));
            // its last write was at most one beat of its timer before the stop
            own.saturating_sub(RENEWER_BEAT_S)
        }
    };
    match rig.await_base(&mut tale.shared) {
        Reached::Fastboot => {
            let seen = rig.seconds().saturating_sub(asked_at);
            if let Err(why) = rig.phone_is_this() {
                return Err(tale.end_on(
                    Letter::I,
                    format!("a phone is in fastboot and it is not shown to be surya: {why}"),
                ));
            }
            if seen + LAPSE_SLACK_S < reach {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "surya showed in fastboot {seen} s after the lapse was asked for, sooner than the lease reaches \
                         ({reach} s): something else ended the root"
                    ),
                ));
            }
            tale.shared.notes.push(format!(
                "nothing was told to restart: the lease was let lapse inside Debian, and surya was in fastboot by the \
                 word {seen} s later"
            ));
            tale.by_the_word = true;
            tale.passed = true;
            Ok(())
        }
        Reached::Kept => Err(tale.end_on(
            Letter::O,
            "after the lapse surya started its kept Debian, not fastboot",
        )),
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}

/// Nothing renews the lease after the last question: the petter restarts the phone by itself, and the kept Debian must
/// come back, no sooner than the lease reaches.
pub fn lapsed(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let asked_at = rig.seconds();
    written_last(rig, facts, tale);
    rig.say(&format!(
        "  the lease is not renewed any more: it lapses {} s from here",
        facts.reach
    ));
    match rig.await_base(&mut tale.shared) {
        Reached::Kept => {
            let began = match rig.kept_uptime() {
                Ok(up) => rig.seconds().saturating_sub(up).saturating_sub(asked_at),
                Err(why) => {
                    return Err(tale.end_on(
                        Letter::I,
                        format!("the kept Debian is back and its uptime was not read: {why}"),
                    ))
                }
            };
            if began + LAPSE_SLACK_S < facts.reach {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "the kept Debian's kernel began {began} s after the last write, sooner than the lease reaches \
                         ({} s): something else ended the root",
                        facts.reach
                    ),
                ));
            }
            tale.shared.notes.push(
                "nothing was told to restart: the lease was let lapse inside Debian, and the kept Debian came back \
                 by itself"
                    .into(),
            );
            back_on_the_kept(tale);
            tale.passed = true;
            Ok(())
        }
        Reached::Fastboot => Err(tale.end_on(
            Letter::I,
            "after the lapse the phone is at its fastboot screen, not on its kept Debian",
        )),
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}
