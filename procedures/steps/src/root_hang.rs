//! `--stage hang` and `--stage hang-control`: the root's restart made to hang, to see what ends it (item
//! surya-reboot-hang-ends), after the steps of [`crate::root_start`]. The run puts into the running root, in memory and
//! never into a part, a hook that systemd-shutdown runs after its final kill and pings no watchdog for: it starts a
//! sender of the kernel log of its own (the image's was killed), says it begins, sleeps [`HOOK_S`] s, says so and lets
//! the restart go on. It cannot hang without end: it waits for nothing but its sleep, and systemd-shutdown ends its
//! hooks after 90 s (systemd 257.13, src/shared/exec-util.c, do_execute's alarm).

use crate::root_ending::Letter;
use crate::root_start::{leased, old_system_back, written_last, RootFacts, RootRig, RootTale};
use std::ops::RangeInclusive;

/// The part whose work is shown: the stage `hang` asks a root with it, `hang-control` one without.
pub const PART: &str = "hung-restart-ends";

/// Seconds the hook holds the restart: twice the watchdog's 30, and short of the 90 s systemd-shutdown gives its hooks,
/// at which the hook would be ended before it could say its sleep was over.
pub const HOOK_S: u64 = 60;

const BEGINS: &str = "surya-hang: the hook begins";
const OVER: &str = "surya-hang: the sleep is over";

/// systemd-shutdown's own words once it holds the watchdog with the part's time, and once the driver refused its own
/// default (systemd 257.13, src/shared/watchdog.c).
const TOOK: &str = "Watchdog running with a hardware timeout of 30s.";
const REFUSED: &str = "Failed to set watchdog hardware timeout to 10min";

/// Seconds after the hook began in which the watchdog's end of it lies: 30, the petter's beat and the run's own looks
/// about them.
const BITTEN_S: RangeInclusive<u64> = 20..=45;
/// Seconds after `reboot` was asked by which the phone has gone, whatever holds its restart.
const GONE_S: u64 = 150;

const BUSYBOX: &str = "/usr/local/lib/surya-hang/busybox";
const HOOK: &str = "/usr/lib/systemd/system-shutdown/surya-hang";

/// The hook itself. Its sender is left running behind it and reads the log from its beginning.
fn hook(port: u16) -> String {
    format!(
        "#!/bin/sh\n\
         # put here by the run that makes this root's restart hang; never part of a root\n\
         [ \"$1\" = reboot ] || exit 0\n\
         setsid {BUSYBOX} nc -l -p {port} < /dev/kmsg > /dev/null 2>&1 &\n\
         echo \"{BEGINS} and sleeps {HOOK_S} s\" > /dev/kmsg\n\
         sleep {HOOK_S}\n\
         echo \"{OVER}: the restart goes on\" > /dev/kmsg\n\
         sleep 2\n"
    )
}

/// What the root is asked to do before its restart. The root has no program that listens, so the hook's sender is the
/// image's own busybox, copied out of the sender of the log that still runs.
fn put_script(port: u16) -> String {
    let folder = BUSYBOX.rsplit_once('/').map_or("/", |(folder, _)| folder);
    let hooks = HOOK.rsplit_once('/').map_or("/", |(folder, _)| folder);
    format!(
        "set -e\n\
         mkdir -p {folder} {hooks}\n\
         for p in /proc/[0-9]*; do case \"$(tr '\\0' ' ' < $p/cmdline 2>/dev/null)\" in 'nc -l -p {port} ') cp $p/exe {BUSYBOX}; break ;; esac; done\n\
         {BUSYBOX} true\n\
         cat > {HOOK} <<'END_OF_HOOK'\n\
         {}END_OF_HOOK\n\
         chmod 755 {HOOK}\n\
         echo @hook=ready\n",
        hook(port)
    )
}

/// Before anything is sent: the root that is to be started is the one the stage is about.
pub fn root_fits(tale: &mut RootTale, with_part: bool) -> Result<(), String> {
    let has = tale
        .composition
        .lines()
        .any(|l| l.split_whitespace().take(2).eq(["part", PART]));
    if has == with_part {
        return Ok(());
    }
    let why = if with_part {
        format!("--stage hang asks a root with the part {PART}, and the declared one has none")
    } else {
        format!(
            "--stage hang-control asks a root without the part {PART}, and the proven one has it"
        )
    };
    Err(tale.end_on(Letter::G, why))
}

/// The hook put into the running root, to run at its restart.
pub fn hook_put(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let why = match rig.ask(&leased(facts, &put_script(facts.log_port))) {
        Ok(said) if said.out.lines().any(|l| l.trim() == "@hook=ready") => return Ok(()),
        Ok(said) => format!("{}{}", said.out, said.err),
        Err(why) => why,
    };
    Err(tale.end_on(
        Letter::I,
        format!("the hook was not put into the root: {}", why.trim()),
    ))
}

/// What was seen of the hung restart, in the run's seconds.
#[derive(Debug, Default, Clone, Copy)]
struct Seen {
    /// the hook's first line was read
    begun: Option<u64>,
    /// its line after the sleep was read
    over: bool,
    /// the first of two looks in a row that nothing answered
    gone: Option<u64>,
}

fn watched(rig: &dyn RootRig, asked_at: u64) -> Seen {
    let mut seen = Seen::default();
    while rig.seconds().saturating_sub(asked_at) < GONE_S {
        let now = rig.seconds();
        let log = rig.hook_log();
        if seen.begun.is_none() && log.contains(BEGINS) {
            seen.begun = Some(now);
        }
        seen.over |= log.contains(OVER);
        // before the hook's words, a silent phone may only be between two senders
        if seen.begun.is_some() && !rig.answers() && !rig.answers() {
            seen.gone = Some(now);
            break;
        }
        rig.pause(1);
    }
    seen
}

/// Whether what was seen is what a root with the part, or without it, should do.
fn judged(with_part: bool, seen: Seen, log: &str) -> Result<String, String> {
    let Some(begun) = seen.begun else {
        return Err(
            "the hung restart: the hook's words were not read, so it is not known that it ran"
                .into(),
        );
    };
    let held = seen.gone.map(|gone| gone.saturating_sub(begun));
    let after = held.map_or_else(
        || format!("not within {GONE_S} s of the restart"),
        |s| format!("{s} s after the hook began"),
    );
    if with_part {
        if seen.over {
            return Err("the hung restart: the hook's sleep ran out, so no watchdog ended it: the part did not hold".into());
        }
        if !held.is_some_and(|s| BITTEN_S.contains(&s)) {
            return Err(format!(
                "the hung restart: the phone went {after}, not about 30 s"
            ));
        }
        if !log.contains(TOOK) {
            return Err(format!(
                "the hung restart ended {after}, but systemd did not say it holds the watchdog with 30 s: not shown that the part ended it"
            ));
        }
        Ok(format!(
            "the hung restart: systemd held the watchdog with 30 s, and the phone went {after}"
        ))
    } else {
        if !seen.over {
            return Err(format!(
                "the hung restart, without the part: the phone went {after}, before the hook's sleep ran out: the watchdog was not disarmed, and the part is not what ends a hung restart"
            ));
        }
        if !log.contains(REFUSED) {
            return Err("the hung restart, without the part: the sleep ran out, but systemd did not say the watchdog refused its 10 min".into());
        }
        Ok(format!(
            "the hung restart, without the part: the watchdog refused systemd's 10 min, the hook's sleep ran out, and the phone went {after}"
        ))
    }
}

/// The lines of the log that say what the watchdog and the hook did.
fn evidence(log: &str) -> String {
    log.lines()
        .filter(|l| l.contains("surya-hang:") || l.contains("atchdog"))
        .filter(|l| !l.contains("lpoco-lease-petter: GUARDED: "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The root is told to restart plainly, with its hook in place: how the hung restart ends, then the old system back.
/// A plain restart is what this stage shows, so it goes through the old system.
pub fn restarted(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
    with_part: bool,
) -> Result<(), String> {
    written_last(rig, facts, tale);
    tale.shared
        .notes
        .push("a plain restart is what this stage shows: it goes through the old system".into());
    let asked_at = rig.seconds();
    // the link goes with the restart: its answer says nothing
    let _ = rig.ask(&leased(facts, "reboot"));
    let seen = watched(rig, asked_at);
    let log = rig.hook_log();
    let told = match judged(with_part, seen, &log) {
        Ok(said) => {
            tale.shared.notes.push(said.clone());
            said
        }
        Err(why) => tale.end_on(Letter::N, why),
    };
    rig.say(&format!("  {told}"));
    rig.keep("hang.txt", &format!("{told}\n{}\n", evidence(&log)));
    // the petter is dead by then, and the hook's time comes on top of an ordinary restart's
    old_system_back(rig, tale, asked_at, facts.reach + HOOK_S)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// The hook run by `sh` as systemd-shutdown runs it, its kernel log a file and its programs stand-ins.
    fn hooked(verb: &str) -> (String, String) {
        let dir =
            std::env::temp_dir().join(format!("surya-hang-hook-{}-{verb}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let slept = dir.join("slept");
        for (name, text) in [
            (
                "sleep",
                format!("#!/bin/sh\necho \"$1\" >> {}\n", slept.display()),
            ),
            ("setsid", "#!/bin/sh\nexit 0\n".into()),
        ] {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(dir.join(name), text).unwrap();
            std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
        let kmsg = dir.join("kmsg");
        std::fs::write(&kmsg, "").unwrap();
        // appended, as each write to /dev/kmsg is its own record
        let script = hook(9002)
            .replace("> /dev/kmsg", &format!(">> {}", kmsg.display()))
            .replace("< /dev/kmsg", "< /dev/null");
        std::fs::write(dir.join("hook"), script).unwrap();
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
        let status = Command::new("sh")
            .arg(dir.join("hook"))
            .arg(verb)
            .env("PATH", path)
            .status()
            .unwrap();
        assert!(status.success());
        let said = std::fs::read_to_string(&kmsg).unwrap();
        let slept = std::fs::read_to_string(&slept).unwrap_or_default();
        std::fs::remove_dir_all(dir).unwrap();
        (said, slept)
    }

    #[test]
    fn the_hook_holds_a_restart_alone_and_says_both_ends_of_it() {
        let (said, slept) = hooked("reboot");
        assert!(said.contains(BEGINS) && said.contains(OVER), "{said}");
        assert!(said.find(BEGINS) < said.find(OVER), "{said}");
        assert_eq!(slept, "60\n2\n");
        assert_eq!(hooked("poweroff"), (String::new(), String::new()));
    }

    #[test]
    fn the_hook_is_put_whole_with_the_log_sender_s_own_program() {
        let script = put_script(9002);
        assert!(script.contains("'nc -l -p 9002 ') cp $p/exe "), "{script}");
        assert!(
            script.contains(&format!("\n{}END_OF_HOOK\n", hook(9002))),
            "{script}"
        );
        // short of what systemd-shutdown gives its hooks
        const { assert!(HOOK_S + 2 < 90) };
    }
}
