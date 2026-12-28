//! The way out of the root by the word: its own /usr/bin/restart2 where it composes `boot/restart-word`; for a root
//! without it the released `restart2` (device.toml `restart2_sha256`) put into the root's /run, which is all in memory,
//! its sum checked there. Either is run with `--command bootloader` (to_fastboot.rs has the scripts), and the run says
//! which. surya is left in fastboot, so nothing on its storage starts. Nothing is written and no `fastboot reboot` is
//! sent.

use crate::from_memory::Reached;
use crate::ramdisk::PETTER;
use crate::root_ending::Letter;
use crate::root_start::{ask, has_part, identify, written_last, RootFacts, RootRig, RootTale};
use crate::to_fastboot::{own_word_script, word_script, SENT, TOOL};

/// Seconds the root waits before it kills the petter, so that the answer to the question that asked it arrives.
const APART_S: u64 = 2;

/// What the tool said where it came back and the root is still up.
fn tool_said(rig: &dyn RootRig, facts: &RootFacts, tale: &RootTale) -> String {
    match ask(rig, facts, tale, &format!("cat {TOOL}.said 2>&1")) {
        Ok(said) => said.out.trim().to_string(),
        Err(why) => format!("not read: {why}"),
    }
}

fn not_given(facts: &RootFacts, why: impl std::fmt::Display) -> String {
    if facts.own_reach.is_some() {
        return format!(
            "the word was not given: {why}. The root writes its own lease: the run stops the unit it calls well at \
             its end"
        );
    }
    let then = if facts.falls_back {
        "surya then goes to fastboot by the petter's word"
    } else {
        "surya then starts its kept Debian"
    };
    format!("the word was not given: {why}. The root is left to its lease, which lapses: {then}")
}

/// Run in the root, apart from the connection: the one unit it calls well (parts/up.toml) is stopped, so that it
/// writes its lease no more.
const UNWELL: &str = "said=$(systemd-run -q --collect --unit=surya-unwell sh -c 'sleep 2; . /etc/surya-up/well.env; \
     systemctl stop \"$WELL_UNIT\"' 2>&1) || { echo \"@stop=systemd-run did not take the stop: $said\" | tr '\\n' ' '; \
     echo; exit 0; }\necho '@unwell'\n";

/// The root that writes its own lease is made unwell: an error says why it is not known to be.
pub fn made_unwell(rig: &dyn RootRig, facts: &RootFacts, tale: &RootTale) -> Result<(), String> {
    let said = ask(rig, facts, tale, UNWELL)?;
    if said.out.lines().any(|l| l.trim() == "@unwell") {
        return Ok(());
    }
    Err(said.out.trim().to_string())
}

/// A run that ends without the word leaves a root that writes its own lease up for good under D's line, which has no
/// end of its own: its renewer is stopped, so that the lease lapses and surya goes to fastboot, and that is waited for
/// as long as the root's own lease reaches. Nothing is sent by a run that no longer holds the phone.
pub fn renewing_stopped(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) {
    let Some(own) = facts.own_reach else { return };
    if tale.by_the_word || tale.shared.started_at.is_none() || rig.in_fastboot() {
        return;
    }
    if let Err(why) = rig.renew_keeper() {
        let line = format!(
            "nothing is sent, the root's own lease is left as it is ({why}): surya stays up while its unit is well"
        );
        rig.say(&format!("  {line}"));
        tale.shared.notes.push(line);
        return;
    }
    let known = match tale.boot {
        Some(_) => Ok(()),
        None => identify(rig, facts, tale).map_err(|(_, why)| why),
    };
    let stopped = known.and_then(|()| made_unwell(rig, facts, tale));
    let line = match &stopped {
        Ok(()) => format!(
            "the root's own lease is written no more: surya goes to fastboot by the petter's word within {own} s"
        ),
        Err(why) => format!(
            "the root's own lease was not stopped ({why}): a surya still in Debian stays up until it is restarted"
        ),
    };
    rig.say(&format!("  {line}"));
    tale.shared.notes.push(line);
    if stopped.is_ok() {
        // the leaving after this waits no longer than the run's own writes reach: what it finds there it says
        rig.await_base(&mut tale.shared);
    }
}

/// Asked in the root: `Pid:` and `PPid:` of each process started as the petter. The grep's own line does not begin so.
fn petters_script() -> String {
    format!(
        "grep -h -E '^P?Pid:' $(grep -l -a '^/bin/{PETTER}' /proc/[0-9]*/cmdline 2>/dev/null | sed 's/cmdline$/status/') /dev/null"
    )
}

/// The petter's petting child among [`petters_script`]'s answer: the one of them whose parent is another of them.
fn petting_child(said: &str) -> Option<u32> {
    let number = |line: &str, key: &str| line.strip_prefix(key)?.trim().parse::<u32>().ok();
    let mut processes = Vec::new();
    let mut pid = None;
    for line in said.lines() {
        if let Some(read) = number(line, "Pid:") {
            pid = Some(read);
        } else if let (Some(parent), Some(pid)) = (number(line, "PPid:"), pid.take()) {
            processes.push((pid, parent));
        }
    }
    processes
        .iter()
        .find(|(_, parent)| processes.iter().any(|(pid, _)| pid == parent))
        .map(|(pid, _)| *pid)
}

/// Run in the root: `child` is killed, apart from the connection. It says `@stop=` or [`KILLED`].
fn kill_script(child: u32) -> String {
    format!(
        "said=$(systemd-run -q --collect --unit=surya-kill-petter sh -c 'sleep {APART_S}; kill -9 {child}' 2>&1) \
         || {{ echo \"@stop=systemd-run did not take the kill: $said\" | tr '\\n' ' '; echo; exit 0; }}\n\
         echo '{KILLED}'\n"
    )
}

const KILLED: &str = "@killed";

/// After an end asked for at `asked_at` in an image under D's line: surya in fastboot by the word, sooner than the
/// lease could have lapsed.
fn fallen_back(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
    asked_at: u64,
) -> Result<(), String> {
    match rig.await_base(&mut tale.shared) {
        Reached::Fastboot => {
            let seen = rig.seconds().saturating_sub(asked_at);
            if let Err(why) = rig.phone_is_this() {
                return Err(tale.end_on(
                    Letter::I,
                    format!("a phone is in fastboot and it is not shown to be surya: {why}"),
                ));
            }
            if seen >= facts.reach {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "surya showed in fastboot {seen} s after the petter was killed, not sooner than the lease could \
                         lapse ({} s): it is not shown to be that end",
                        facts.reach
                    ),
                ));
            }
            tale.shared.notes.push(format!(
                "the petting child killed: surya in fastboot {seen} s after it was asked"
            ));
            tale.by_the_word = true;
            tale.passed = true;
            Ok(())
        }
        Reached::Kept => Err(tale.end_on(
            Letter::O,
            "the petting child was killed and surya started its kept Debian: the word of the fall-back was lost",
        )),
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}

/// `--stage default-kill`: the petter in the root is killed; its other process is expected to restart the phone by the
/// fall-back word at once.
pub fn petter_killed(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    written_last(rig, facts, tale);
    let petters = match ask(rig, facts, tale, &petters_script()) {
        Ok(said) => said.out,
        Err(why) => return Err(tale.end_on(Letter::M, format!("the root ended: {why}"))),
    };
    let Some(child) = petting_child(&petters) else {
        return Err(tale.end_on(
            Letter::P,
            format!("the petter was not killed: no petting child among: {petters:?}"),
        ));
    };
    let asked_at = rig.seconds();
    let said = ask(rig, facts, tale, &kill_script(child));
    let line = |mark: &str| {
        said.as_ref().ok().and_then(|s| {
            s.out
                .lines()
                .find_map(|l| l.trim().strip_prefix(mark))
                .map(String::from)
        })
    };
    if let Some(stop) = line("@stop=") {
        return Err(tale.end_on(Letter::P, format!("the petter was not killed: {stop}")));
    }
    if line(KILLED).is_none() {
        return Err(tale.end_on(
            Letter::P,
            "the petter is not known to have been killed: no answer to the question that kills it",
        ));
    }
    fallen_back(rig, facts, tale, asked_at)
}

/// The part that gives a root its own restart2 (lab-tools parts/boot/restart-word.toml), and where its package puts it.
const WORD_PART: &str = "boot/restart-word";
const OWN: &str = "/usr/bin/restart2";

/// The restart2 the word is given by, as the run says it, and the script that runs it: the root's own where its
/// composition has the part, ours put into its memory only for a root without one.
fn way_out(rig: &dyn RootRig, tale: &RootTale) -> Result<(&'static str, String), String> {
    if has_part(&tale.composition, WORD_PART) {
        return Ok((
            "the root's own /usr/bin/restart2",
            own_word_script(OWN, TOOL),
        ));
    }
    let tool = rig.restart2()?;
    Ok((
        "the released restart2 put into /run (the root has none of its own)",
        word_script(&tool, TOOL),
    ))
}

/// The last counters read, then the root restarts by the word: it passes only when surya shows in fastboot, by its
/// serial and product, sooner than the lease could have lapsed.
pub fn restarted(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    written_last(rig, facts, tale);
    let (tool, script) = match way_out(rig, tale) {
        Ok(way) => way,
        Err(why) => return Err(tale.end_on(Letter::P, not_given(facts, why))),
    };
    // said before it is asked: an end that no message of this step words, a silent phone, still names the tool
    tale.shared
        .notes
        .push(format!("the word is given by {tool}"));
    let asked_at = rig.seconds();
    // the link goes with the restart: an answer that is lost says nothing, what the phone does decides
    let said = ask(rig, facts, tale, &script);
    let stop = said.as_ref().ok().and_then(|s| {
        s.out
            .lines()
            .find_map(|l| l.trim().strip_prefix("@stop="))
            .map(String::from)
    });
    if let Some(stop) = stop {
        return Err(tale.end_on(Letter::P, not_given(facts, stop)));
    }
    let given = said.is_ok_and(|s| s.out.lines().any(|l| l.trim() == SENT));
    match rig.await_base(&mut tale.shared) {
        Reached::Fastboot => {
            let seen = rig.seconds().saturating_sub(asked_at);
            if let Err(why) = rig.phone_is_this() {
                return Err(tale.end_on(
                    Letter::I,
                    format!("after {tool} a phone is in fastboot and it is not shown to be surya: {why}"),
                ));
            }
            if seen >= facts.reach {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "surya showed in fastboot {seen} s after {tool} was asked, not sooner than the lease could \
                         lapse ({} s): it is not shown to be that restart",
                        facts.reach
                    ),
                ));
            }
            tale.shared.notes.push(format!(
                "{tool}, by the word: surya in fastboot {seen} s after it was asked"
            ));
            tale.by_the_word = true;
            tale.passed = true;
            Ok(())
        }
        Reached::Kept if given => Err(tale.end_on(
            Letter::O,
            format!("{tool} was run with the word bootloader and surya started its kept Debian, not fastboot"),
        )),
        Reached::Kept => Err(tale.end_on(
            Letter::P,
            format!(
                "the word is not known to have been given (no answer to the question that runs {tool}), and surya is \
                 on its kept Debian"
            ),
        )),
        Reached::Nothing if rig.answers() => {
            let said = tool_said(rig, facts, tale);
            Err(tale.end_on(
                Letter::P,
                not_given(facts, format!("something still answers at the root's address; {tool} said: {said}")),
            ))
        }
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keep::sha256_hex;
    use std::os::unix::fs::PermissionsExt;

    /// The script run by `sh`, its `systemd-run` a stand-in that writes what it was given.
    fn run(tool: &[u8], sent_tool: &[u8]) -> (String, String, Vec<u8>) {
        let dir = std::env::temp_dir().join(format!(
            "surya-way-out-{}-{}",
            std::process::id(),
            sent_tool.len()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ran = dir.join("ran");
        let stub = dir.join("systemd-run");
        std::fs::write(
            &stub,
            format!("#!/bin/sh\necho \"$@\" > {}\n", ran.display()),
        )
        .unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        let to = dir.join("run/restart2");
        // the sum in the script is the declared tool's; what arrives may differ
        let declared = sha256_hex(tool);
        let script =
            word_script(sent_tool, to.to_str().unwrap()).replace(&sha256_hex(sent_tool), &declared);
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
        let out = std::process::Command::new("sh")
            .args(["-c", &script])
            .env("PATH", path)
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        let ran = std::fs::read_to_string(ran).unwrap_or_default();
        let put = std::fs::read(&to).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        (said, ran, put)
    }

    /// Two processes named as the petter's two are (research surya-default-boot-proofs: a child that pets, its parent):
    /// what the script reads of them names the child, not the parent.
    #[test]
    fn the_petting_child_is_the_one_killed() {
        use std::os::unix::process::CommandExt;
        let mut parent = std::process::Command::new("bash")
            .arg0(format!("/bin/{PETTER}"))
            .args([
                "-c",
                &format!("bash -c 'exec -a /bin/{PETTER} sleep 20' & echo $!; wait"),
            ])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut child = String::new();
        std::io::BufRead::read_line(
            &mut std::io::BufReader::new(parent.stdout.take().unwrap()),
            &mut child,
        )
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let out = std::process::Command::new("sh")
            .args(["-c", &petters_script()])
            .output()
            .unwrap();
        let _ = std::process::Command::new("kill")
            .arg(child.trim())
            .status();
        parent.wait().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(petting_child(&said), child.trim().parse().ok(), "{said:?}");
        assert_eq!(petting_child("Pid:\t7\nPPid:\t1\n"), None);
    }

    /// The root's own tool is asked its dry run first; missing or broken it is said, and nothing is started.
    #[test]
    fn the_roots_own_restart2_is_run_only_where_it_runs() {
        let dir = std::env::temp_dir().join(format!("surya-own-word-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let program = |name: &str, body: &str| {
            let at = dir.join(name);
            std::fs::write(&at, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
            at.display().to_string()
        };
        let ran = dir.join("ran");
        program("systemd-run", &format!("echo \"$@\" >> {}", ran.display()));
        let good = program("good", "exit 0");
        let broken = program("broken", "echo 'restart2: no kernel' >&2; exit 1");
        let missing = dir.join("none").display().to_string();
        let asked = |own: &str| {
            let script = own_word_script(own, dir.join("run/restart2").to_str().unwrap());
            let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
            let out = std::process::Command::new("sh")
                .args(["-c", &script])
                .env("PATH", path)
                .output()
                .unwrap();
            String::from_utf8(out.stdout).unwrap()
        };
        for (own, why) in [(&broken, "no kernel"), (&missing, "none")] {
            let said = asked(own);
            assert!(said.starts_with("@stop=the root's own "), "{said}");
            assert!(said.contains(why), "{said}");
        }
        assert!(!ran.exists(), "nothing is started for a tool that fails");
        assert_eq!(asked(&good).trim(), SENT);
        let started = std::fs::read_to_string(&ran).unwrap();
        assert!(
            started.contains(&format!("exec {good} --command bootloader")),
            "{started}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_tool_is_put_whole_checked_there_and_run_with_the_word_only_then() {
        let tool: Vec<u8> = (0..=255u8).cycle().take(5000).collect();
        let (said, ran, put) = run(&tool, &tool);
        assert_eq!(said.trim(), SENT);
        assert_eq!(put, tool);
        assert!(ran.contains("--command bootloader"), "{ran}");
        let (said, ran, _) = run(&tool, b"another");
        assert!(
            said.starts_with("@stop=the tool in the root has sha256"),
            "{said}"
        );
        assert_eq!(ran, "");
    }
}
