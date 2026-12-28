//! The way from surya's kept Debian to its fastboot screen. The released `restart2` (lab-tools, device.toml
//! `restart2_sha256`) is put into the root's /run, which is all in memory, its sum checked there, and run with the word
//! `bootloader`. Where that brings no fastboot, the Debian is restarted plainly and the word is said to D, which
//! listens at every start of its own before it enters the root (device.toml [procedures.surya-way-to-fastboot]).
//! Nothing is written to a partition.

use crate::ending::{Ending, Letter, Tale};
use crate::from_memory::{
    kept_reading, lease_is_held, millivolts, nothing_answers, saw, waited, Facts, Rig,
};
use crate::keep::sha256_hex;
use crate::speaks;
use base64::Engine;

/// Where the tool is put in the root, and what it left where it came back.
pub(crate) const TOOL: &str = "/run/surya/restart2";

/// Seconds the root waits before it runs the tool, so that the answer to the question that put it arrives.
const APART_S: u64 = 2;

/// What [`word_script`] says when the unit that runs the tool was started.
pub(crate) const SENT: &str = "@sent=restart2 --command bootloader";

/// Where the kernel's power supplies are.
const SUPPLIES: &str = "/sys/class/power_supply";

/// The script that puts the tool at `to`, checks its sum there and runs it apart from the connection. It says
/// `@stop=` where the word is not given, or [`SENT`].
pub(crate) fn word_script(tool: &[u8], to: &str) -> String {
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
         {run}",
        run = run_apart(to, to)
    )
}

/// The script that runs the root's own restart2 at `own`, what it says kept beside `to`. Its dry run is asked first: one
/// that is missing or does not run is said, and no other is put in its place.
pub(crate) fn own_word_script(own: &str, to: &str) -> String {
    let folder = to.rsplit_once('/').map_or("/run", |(folder, _)| folder);
    format!(
        "mkdir -p {folder}\n\
         {own} --command bootloader --dry-run > {to}.said 2>&1 \
         || {{ echo \"@stop=the root's own {own} is missing or does not run: $(cat {to}.said 2>/dev/null)\" | tr '\\n' ' '; echo; exit 0; }}\n\
         {run}",
        run = run_apart(own, to)
    )
}

/// `tool` run with the word, apart from the connection: `@stop=` or [`SENT`].
fn run_apart(tool: &str, to: &str) -> String {
    format!(
        "said=$(systemd-run -q --collect --unit=surya-to-fastboot sh -c 'sleep {APART_S}; exec {tool} --command bootloader > {to}.said 2>&1' 2>&1) \
         || {{ echo \"@stop=systemd-run did not take the restart: $said\" | tr '\\n' ' '; echo; exit 0; }}\n\
         echo '{SENT}'\n"
    )
}

/// Every supply of the type `Battery`, with what it says of itself (parts/lab/health.toml reads them so).
pub fn battery_script(supplies: &str) -> String {
    format!(
        "for d in {supplies}/*; do [ \"$(cat $d/type 2>/dev/null)\" = Battery ] || continue; \
         echo \"@battery=${{d##*/}} $(cat $d/voltage_now 2>/dev/null) capacity $(cat $d/capacity 2>/dev/null)\"; done; true\n"
    )
}

/// The kept Debian's battery held to the floor: `voltage_now` is in microvolts (the kernel's power_supply class). The
/// lowest voltage of the batteries it names is judged; one that says none stops nothing, as in the bootloader.
pub fn kept_battery_allows(said: &str, floor: u32) -> Result<String, String> {
    let batteries: Vec<&str> = said
        .lines()
        .filter_map(|l| l.trim().strip_prefix("@battery="))
        .collect();
    let lowest = batteries
        .iter()
        .filter_map(|b| b.split_whitespace().nth(1)?.parse::<u64>().ok())
        .filter_map(|uv| millivolts(&(uv / 1000).to_string()))
        .min();
    let read = format!(
        "battery, as the kept Debian says it: {}; lowest {}; floor {floor} mV",
        if batteries.is_empty() {
            "no supply of the type Battery".into()
        } else {
            batteries.join("; ")
        },
        lowest.map_or("not measured".into(), |mv| format!("{mv} mV"))
    );
    if lowest.is_some_and(|mv| mv < floor) {
        return Err(format!("the battery is too low. {read}"));
    }
    Ok(read)
}

/// surya is at its fastboot screen when this returns: it was there already, or its kept Debian, shown to be that one
/// and its battery enough, sent it there. The lease is held before anything is asked.
pub fn bring_to_fastboot(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<(), Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    lease_is_held(rig, facts).map_err(not_met)?;
    let shows = || rig.serials().is_ok_and(|s| s.contains(&facts.serial));
    if shows() {
        saw(rig, tale, "surya in fastboot");
        return Ok(());
    }
    let Some(base) = kept_reading(rig, facts) else {
        return Err(not_met(format!(
            "{} is not in fastboot, and surya's kept Debian does not answer as itself: nothing is sent to it",
            facts.serial
        )));
    };
    saw(
        rig,
        tale,
        &format!("its kept Debian answered (boot id {})", base.boot),
    );
    let said = rig
        .base(&for_start(&base.boot, &battery_script(SUPPLIES)))
        .and_then(|said| {
            said.ok
                .then_some(said.out)
                .ok_or_else(|| said.err.trim().to_string())
        })
        .map_err(|why| not_met(format!("the kept Debian's battery was not read: {why}")))?;
    let battery = kept_battery_allows(&said, facts.battery_floor).map_err(not_met)?;
    rig.say(&format!("  {battery}"));
    tale.notes.push(battery);
    send(rig, facts, tale, &base.boot)
}

/// `script` for the start `boot` of the kept Debian and no other: a system that answers in its place refuses it.
fn for_start(boot: &str, script: &str) -> String {
    format!("{}{script}", speaks::guard(boot))
}

/// The phone shows in fastboot within `bound` s. While it does not, the word is said on D's port: a kept Debian that
/// restarted plainly is heard there, and nothing else listens.
fn fastboot_shows(rig: &dyn Rig, facts: &Facts, tale: &mut Tale, bound: u64) -> bool {
    let mut told = false;
    let shown = waited(rig, bound, 2, || {
        if rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
            return true;
        }
        told |= rig.say_word().is_ok();
        false
    });
    if told {
        tale.notes
            .push("D was told the word at its wait: it heard it".into());
    }
    shown
}

fn send(rig: &dyn Rig, facts: &Facts, tale: &mut Tale, boot: &str) -> Result<(), Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    let tool = rig.tool();
    let tool = facts.tool_is_declared(tool.as_deref()).map_err(not_met)?;
    let said = match rig.base(&for_start(boot, &word_script(tool, TOOL))) {
        Ok(said) => format!("{}{}", said.out, said.err),
        Err(why) => why,
    };
    rig.keep("to-fastboot.txt", &said)
        .unwrap_or_else(|why| rig.say(&format!("  not kept: {why}")));
    let sent = said.lines().any(|l| l == SENT);
    if sent {
        tale.sent_by_restart2 = true;
        if fastboot_shows(rig, facts, tale, facts.bootloader_wait) {
            saw(rig, tale, "it showed in fastboot");
            return Ok(());
        }
    }
    let gave = if sent {
        format!(
            "`restart2 --command bootloader` did not bring the phone to fastboot within {} s",
            facts.bootloader_wait
        )
    } else {
        format!("restart2 was not started: {}", said.trim())
    };
    // asked again: a wait has passed, and only the kept Debian that answers now is restarted
    if let Some(now) = kept_reading(rig, facts) {
        rig.say(&format!(
            "  {gave}: it is restarted plainly and D is told the word"
        ));
        tale.notes.push(format!("{gave}; it was restarted plainly"));
        // the answer goes with the restart
        let _ = rig.base(&for_start(&now.boot, &format!("{}\n", facts.restart)));
    } else {
        rig.say(&format!(
            "  {gave}: the kept Debian does not answer as itself, so nothing is sent to it; D is told the word"
        ));
        tale.notes.push(format!(
            "{gave}; the kept Debian did not answer as itself and was sent nothing"
        ));
    }
    if fastboot_shows(rig, facts, tale, facts.back_wait) {
        saw(
            rig,
            tale,
            "it showed in fastboot after a plain restart and the word to D",
        );
        return Ok(());
    }
    match kept_reading(rig, facts) {
        Some(base) => Err(Ending::new(
            Letter::B,
            format!(
                "{gave}, and after a plain restart D did not take the word: its kept Debian answers (boot id {})",
                base.boot
            ),
        )),
        None => Err(nothing_answers(rig, facts, tale, facts.back_wait)),
    }
}

impl Facts {
    /// The tool to send is the declared release's.
    pub fn tool_is_declared<'a>(&self, bytes: Option<&'a [u8]>) -> Result<&'a [u8], String> {
        let path = self.restart2.display();
        let bytes = bytes.ok_or_else(|| {
            format!("{path} cannot be read: it is lab-tools' released restart2 (device.toml [procedures.surya-pack-small-image])")
        })?;
        if sha256_hex(bytes) != self.restart2_sha256 {
            return Err(format!("{path} has not the sha256 device.toml declares"));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
#[path = "to_fastboot_tests.rs"]
mod tests;
