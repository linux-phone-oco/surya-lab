//! The way out of the root by the word: the released `restart2` (device.toml `restart2_sha256`) put into the root's
//! /run, which is all in memory, its sum checked there, and run with `--command bootloader`. surya is left in
//! fastboot, so the old system on its storage never starts. Nothing is written and no `fastboot reboot` is sent.

use crate::from_memory::Reached;
use crate::keep::sha256_hex;
use crate::root_ending::Letter;
use crate::root_start::{leased, written_last, RootFacts, RootRig, RootTale};
use base64::Engine;

/// Where the tool is put in the root, and what it left where it came back.
const TOOL: &str = "/run/surya/restart2";

/// Seconds the root waits before it runs the tool, so that the answer to the question that put it arrives.
const APART_S: u64 = 2;

const SENT: &str = "@sent=restart2 --command bootloader";

/// The script that puts the tool at `to`, checks its sum there and runs it apart from the connection. It says
/// `@stop=` where the word is not given, or [`SENT`].
fn word_script(tool: &[u8], to: &str) -> String {
    let packed = base64::engine::general_purpose::STANDARD.encode(tool);
    let packed = packed
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    let sha256 = sha256_hex(tool);
    let folder = to.rsplit_once('/').map_or("/run", |(folder, _)| folder);
    format!(
        "mkdir -p {folder}\n\
         base64 -d > {to} <<'SURYA_RESTART2'\n{packed}\nSURYA_RESTART2\n\
         got=$(sha256sum {to} | cut -d' ' -f1)\n\
         [ \"$got\" = {sha256} ] || {{ echo \"@stop=the tool in the root has sha256 $got, not the declared {sha256}\"; exit 0; }}\n\
         chmod 755 {to} || {{ echo '@stop=the tool was not made runnable'; exit 0; }}\n\
         said=$(systemd-run -q --collect --unit=surya-to-fastboot sh -c 'sleep {APART_S}; exec {to} --command bootloader > {to}.said 2>&1' 2>&1) \
         || {{ echo \"@stop=systemd-run did not take the restart: $said\" | tr '\\n' ' '; echo; exit 0; }}\n\
         echo '{SENT}'\n"
    )
}

/// What the tool said where it came back and the root is still up.
fn tool_said(rig: &dyn RootRig, facts: &RootFacts) -> String {
    match rig.ask(&leased(facts, &format!("cat {TOOL}.said 2>&1"))) {
        Ok(said) => said.out.trim().to_string(),
        Err(why) => format!("not read: {why}"),
    }
}

fn not_given(why: impl std::fmt::Display) -> String {
    format!(
        "the word was not given: {why}. The root is left to its lease, which lapses: surya then starts its old system"
    )
}

/// The last counters read, then the root restarts by the word: it passes only when surya shows in fastboot, by its
/// serial and product, sooner than the lease could have lapsed.
pub fn restarted(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    written_last(rig, facts, tale);
    let tool = match rig.restart2() {
        Ok(tool) => tool,
        Err(why) => return Err(tale.end_on(Letter::P, not_given(why))),
    };
    let script = leased(facts, &word_script(&tool, TOOL));
    let asked_at = rig.seconds();
    // the link goes with the restart: an answer that is lost says nothing, what the phone does decides
    let said = rig.ask(&script);
    let stop = said.as_ref().ok().and_then(|s| {
        s.out
            .lines()
            .find_map(|l| l.trim().strip_prefix("@stop="))
            .map(String::from)
    });
    if let Some(stop) = stop {
        return Err(tale.end_on(Letter::P, not_given(stop)));
    }
    let given = said.is_ok_and(|s| s.out.lines().any(|l| l.trim() == SENT));
    match rig.await_old(&mut tale.shared) {
        Reached::Fastboot => {
            let seen = rig.seconds().saturating_sub(asked_at);
            if let Err(why) = rig.phone_is_this() {
                return Err(tale.end_on(
                    Letter::I,
                    format!("after restart2 a phone is in fastboot and it is not shown to be surya: {why}"),
                ));
            }
            if seen >= facts.reach {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "surya showed in fastboot {seen} s after restart2 was asked, not sooner than the lease could \
                         lapse ({} s): it is not shown to be that restart",
                        facts.reach
                    ),
                ));
            }
            tale.shared.notes.push(format!(
                "restart2 by the word: surya in fastboot {seen} s after it was asked"
            ));
            tale.by_the_word = true;
            tale.passed = true;
            Ok(())
        }
        Reached::Old if given => Err(tale.end_on(
            Letter::O,
            "restart2 was run with the word bootloader and surya started its old system, not fastboot",
        )),
        Reached::Old => Err(tale.end_on(
            Letter::P,
            "the word is not known to have been given (no answer to the question that runs restart2), and surya is on \
             its old system",
        )),
        Reached::Nothing if rig.answers() => {
            let said = tool_said(rig, facts);
            Err(tale.end_on(
                Letter::P,
                not_given(format!("the root still answers; restart2 said: {said}")),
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
