//! `--stage power-key`: one short press of the power key without a finger, on a root started from memory, after the
//! health check and before the way out (parts/power-key.toml, item surya-power-key). The press is written to the event
//! node of the phone's own key, so what reads it is what reads a finger's press. Nothing of this is in the root: the
//! root's own shell writes the bytes.
//!
//! No press is sent unless logind itself says that a short one does nothing: its default powers the phone off, and only
//! a hand brings that back. `poweroff.target` is masked in memory around the press besides. There is no long press
//! here, ever.
//!
//! What shows that logind watches the key is logind's own two lines (systemd v257.13 src/login/logind-button.c):
//! `Watching system buttons on NODE (NAME)` when it opens it, and `Power key pressed short.` at the release.

use crate::root_ending::Letter;
use crate::root_start::{ask, RootFacts, RootRig, RootTale};

/// The name of surya's power key's input device (the driver pm8941-pwrkey, pm6150.dtsi).
const KEY: &str = "pm8941_pwrkey";

/// `struct input_event` of `linux/input.h`: its type and code of a key and of a report's end, and the power key's code.
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const SYN_REPORT: u16 = 0;
const KEY_POWER: u16 = 116;

/// The bytes of a short press as `printf` takes them: down, report, up, report, each a `struct input_event` of a 64-bit
/// kernel (two 64-bit words of time, which the kernel does not read from a write, then type, code and value,
/// little-endian).
pub fn short_press() -> String {
    let events: [(u16, u16, i32); 4] = [
        (EV_KEY, KEY_POWER, 1),
        (EV_SYN, SYN_REPORT, 0),
        (EV_KEY, KEY_POWER, 0),
        (EV_SYN, SYN_REPORT, 0),
    ];
    events
        .iter()
        .flat_map(|&(kind, code, value)| {
            [0u8; 16]
                .into_iter()
                .chain(kind.to_le_bytes())
                .chain(code.to_le_bytes())
                .chain(value.to_le_bytes())
        })
        .map(|b| format!("\\{b:03o}"))
        .collect()
}

/// Asked before anything is pressed: every input device's name, what logind holds of the key, and what logind has said.
const LOOKED: &str = r#"grep -H . /sys/class/input/event*/device/name
manager='org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager'
echo "@short=$(busctl get-property $manager HandlePowerKey 2>/dev/null)"
echo "@long=$(busctl get-property $manager HandlePowerKeyLongPress 2>/dev/null)"
journalctl --sync
journalctl -b -u systemd-logind -o cat --no-pager
"#;

/// The press: `poweroff.target` masked in memory, the bytes in one write, longer waited than a long press lasts (5 s),
/// and what logind said since. Where the mask fails nothing is pressed.
fn pressed(node: &str) -> String {
    let bytes = short_press();
    let len = bytes.len() / 4;
    format!(
        r#"systemctl mask --runtime --quiet poweroff.target || {{ echo @masked=no; exit 0; }}
journalctl --sync
since=$(journalctl -n 1 --show-cursor | sed -n 's/^-- cursor: //p')
printf '{bytes}' | dd of={node} bs={len} count=1 iflag=fullblock status=none && echo @pressed
sleep 8
journalctl --sync
journalctl -u systemd-logind --after-cursor="$since" -o cat --no-pager
echo "@state=$(systemctl is-system-running)"
systemctl unmask --runtime --quiet poweroff.target
true
"#
    )
}

fn value<'a>(out: &'a str, key: &str) -> &'a str {
    out.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
        .map_or("", str::trim)
}

/// The node to press, or why none is pressed.
pub fn may_be_pressed(out: &str) -> Result<String, String> {
    let (short, long) = (value(out, "@short"), value(out, "@long"));
    if short != r#"s "ignore""# || long != r#"s "poweroff""# {
        let said = |s: &str| {
            if s.is_empty() {
                "not said".into()
            } else {
                s.to_string()
            }
        };
        return Err(format!(
            "no key was pressed: logind holds short {}, long {} (short ignore, long poweroff)",
            said(short),
            said(long)
        ));
    }
    let number = out.lines().find_map(|l| {
        let (number, name) = l
            .trim()
            .strip_prefix("/sys/class/input/event")?
            .split_once("/device/name:")?;
        (name == KEY && number.parse::<u32>().is_ok()).then_some(number)
    });
    let Some(number) = number else {
        return Err(format!(
            "no key was pressed: no input device is named {KEY}"
        ));
    };
    let node = format!("/dev/input/event{number}");
    let watched = format!("Watching system buttons on {node} ({KEY})");
    if !out.lines().any(|l| l.trim() == watched) {
        return Err(format!(
            "no key was pressed: logind has not said that it watches {node} ({KEY})"
        ));
    }
    Ok(node)
}

/// Why the press does not show what it should; none where it does.
pub fn wrong(out: &str) -> Option<String> {
    let said = |line: &str| out.lines().any(|l| l.trim() == line);
    if said("@masked=no") {
        return Some("no key was pressed: poweroff.target could not be masked".into());
    }
    if !said("@pressed") {
        return Some("the press was not written to the key's node".into());
    }
    if !said("Power key pressed short.") {
        return Some("logind did not say that it saw a short press".into());
    }
    if let Some(line) = out
        .lines()
        .find(|l| l.contains("pressed long") || l.contains("Powering off"))
    {
        return Some(format!(
            "logind took the press for more than a short one: {line}"
        ));
    }
    match value(out, "@state") {
        "running" | "degraded" => None,
        state => Some(format!("after the press the root is not up: {state:?}")),
    }
}

/// One short press, where logind holds that it does nothing; kept as power-key.txt. The way out of the root follows
/// whatever is found.
pub fn short(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let gone = |tale: &mut RootTale, why: String| {
        Err(tale.end_on(
            Letter::M,
            format!("the root ended under the press of its power key: {why}"),
        ))
    };
    let before = match ask(rig, facts, tale, LOOKED) {
        Ok(said) => said.out,
        Err(why) => return gone(tale, why),
    };
    // kept before the press: a root that goes down under it has still said what it held
    rig.keep("power-key-before.txt", &before);
    let node = match may_be_pressed(&before) {
        Ok(node) => node,
        Err(why) => {
            tale.end_on(Letter::N, why);
            return Ok(());
        }
    };
    let after = match ask(rig, facts, tale, &pressed(&node)) {
        Ok(said) => said.out,
        Err(why) => return gone(tale, why),
    };
    rig.keep("power-key.txt", &after);
    match wrong(&after) {
        Some(why) => {
            tale.end_on(Letter::N, why);
        }
        None => tale.shared.notes.push(format!(
            "power key: logind holds short ignore, long poweroff, and saw a short press on {node}; the root stayed up"
        )),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// The press's script run by `sh`, the node a file, `systemctl` and `journalctl` stand-ins that write what was
    /// asked of them into one list: what it said, what reached the node and the list.
    fn run_the_press(name: &str, mask: u8) -> (String, Vec<u8>, String) {
        let dir = std::env::temp_dir().join(format!("surya-press-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (node, asked) = (dir.join("event0"), dir.join("asked"));
        let list = asked.display();
        for (tool, body) in [
            (
                "systemctl",
                format!("echo \"systemctl $1\" >>{list}; case $1 in mask) exit {mask} ;; is-system-running) echo running ;; esac"),
            ),
            (
                "journalctl",
                "case $* in *--show-cursor*) echo '-- cursor: s=1' ;; *-u*) echo 'Power key pressed short.' ;; esac"
                    .to_string(),
            ),
            ("sleep", format!("echo \"sleep $1\" >>{list}")),
        ] {
            let path = dir.join(tool);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let out = std::process::Command::new("sh")
            .args(["-c", &pressed(node.to_str().unwrap())])
            .env(
                "PATH",
                format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
            )
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let written = std::fs::read(&node).unwrap_or_default();
        let asked = std::fs::read_to_string(&asked).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        (String::from_utf8_lossy(&out.stdout).into(), written, asked)
    }

    #[test]
    fn the_press_is_one_write_between_the_mask_and_the_unmask_with_a_long_press_waited_out() {
        let (out, written, asked) = run_the_press("masked", 0);
        assert_eq!(written.len(), 96);
        assert_eq!(wrong(&out), None, "{out}");
        assert_eq!(
            asked,
            "systemctl mask\nsleep 8\nsystemctl is-system-running\nsystemctl unmask\n"
        );
    }

    #[test]
    fn where_the_mask_fails_nothing_is_written() {
        let (out, written, asked) = run_the_press("unmasked", 1);
        assert!(written.is_empty());
        assert_eq!(asked, "systemctl mask\n");
        assert!(
            wrong(&out).unwrap().contains("could not be masked"),
            "{out}"
        );
    }
}
