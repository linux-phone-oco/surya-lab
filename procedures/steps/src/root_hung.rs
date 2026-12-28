//! `--stage hung-reboot`, `hung-poweroff` and `hung-poweroff-a-person-by`: the kernel's shutdown of the root's devices
//! made to hang, to see what ends it (item surya-hung-poweroff), after the steps of [`crate::root_start`]. lab-tools'
//! test module `lpoco_hang_shutdown`, loaded into the running root's memory and never into a part, makes
//! `device_shutdown()` never return; a hook systemd-shutdown runs for that verb alone starts a sender of the kernel log
//! and a look at what the PMIC was told. `hung-reboot` is the known case: a hung restart ends by the petter's watchdog,
//! about 30 s on. The other two are refused until a run of it ended so with the same module.
//!
//! `pm8941-pwrkey` tells the PMIC, before any device's shutdown, to switch off at a power-off when the SoC resets: a
//! watchdog's bite would then leave surya off. So `hung-poweroff`, whose question is whether the WATCHDOG ends a hung
//! power-off, first unbinds that driver from both its devices (power key and volume down), which takes its reboot
//! notifier away. We write no PMIC register: PS_HOLD stays as the bootloader left it, read before the unbind, after it
//! and in the hang, and the verb is not sent where it reads otherwise or as "shutdown". `hung-poweroff-a-person-by` is
//! the power-off as it is in life, the driver bound: its question is only whether surya goes off or restarts, and a
//! person must be at the phone. It is off where the PMIC was told so.
//!
//! No verb is sent unless the root says, in the script that sends it, that the module is armed with its guards (it
//! restarts after `backstop_s`, and restarts where every device's shutdown returned) and takes an RTC alarm `alarm_s`
//! on. The guards restart only where PS_HOLD says so.

use crate::root_ending::Letter;
use crate::root_start::{ask, kept_base_back, written_last, RootFacts, RootRig, RootTale};
use base64::Engine as _;
use std::ops::RangeInclusive;

/// The line the module says when it is loaded, armed and guarded.
pub fn loaded_line(backstop_s: u64) -> String {
    format!("lpoco_hang_shutdown: loaded, armed=1 backstop_s={backstop_s} poweroff_restarts=1")
}

/// The module of the stage, its bytes already held to their sha256, and the times of its guards.
#[derive(Debug, Clone)]
pub struct Module {
    pub bytes: Vec<u8>,
    pub sha256: String,
    pub backstop_s: u64,
    /// the RTC alarm, later than the backstop by enough that a phone started by it is told from one that restarted
    pub alarm_s: u64,
}

/// A kept run's two files the prerequisite reads.
#[derive(Debug, Clone, Default)]
pub struct KeptRun {
    pub name: String,
    pub hung: String,
    pub outcome: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Course {
    Reboot,
    /// a power-off with the power key's driver unbound from both its devices
    Poweroff,
    /// a power-off as it is in life, the driver bound, with a person at the phone
    PoweroffBound,
}

impl Course {
    /// what systemd is asked
    pub fn token(self) -> &'static str {
        match self {
            Course::Reboot => "reboot",
            Course::Poweroff | Course::PoweroffBound => "poweroff",
        }
    }

    pub fn unbinds(self) -> bool {
        self == Course::Poweroff
    }

    fn keys(self) -> &'static str {
        if self.unbinds() {
            "unbound"
        } else {
            "bound"
        }
    }
}

const BEGINS: &str = "surya-hung: the hook begins";
const PMIC: &str = "surya-hung: pmic:";
const ENTERED: &str = "lpoco_hang_shutdown: shutdown entered, never returning";
const STILL: &str = "lpoco_hang_shutdown: still in shutdown after ";
const FIRED: &str = "lpoco_hang_shutdown: backstop: nothing ended the shutdown";
const REACHED: &str = "lpoco_hang_shutdown: backstop: power-off reached";
const PRETIMEOUT: &str = "watchdog0: pretimeout event";
const REFUSED: &str = "surya-hung: not sent";

/// Seconds after the hook began in which the watchdog's end of the hang lies: 30 from the petter's last pet, which is
/// some seconds before the hook, and the run's own looks about it.
const BITTEN_S: RangeInclusive<u64> = 20..=45;
/// Seconds the module must have said it was still hung for the watchdog to be what ended it: the petter's last pet is
/// before the hang begins, so its 30 s do not all lie in it.
const HUNG_S: u64 = 20;
/// Seconds after the verb was asked until which the phone's going is waited for: past the backstop.
const GONE_S: u64 = 150;

const MODULE_AT: &str = "/run/surya-hung/lpoco_hang_shutdown.ko";
const BUSYBOX: &str = "/run/surya-hung/busybox";
const HOOK: &str = "/usr/lib/systemd/system-shutdown/surya-hung";
const ALARM: &str = "/sys/class/rtc/rtc0/wakealarm";
/// drivers/input/misc/pm8941-pwrkey.c at proven/3: the driver of `pon@800/pwrkey` and `pon@800/resin`, both of which
/// register its reboot notifier (`supports_ps_hold_poff_config`)
const KEY_DRIVER: &str = "/sys/bus/platform/drivers/pm8941-pwrkey";
const KEY_DEVICES: u32 = 2;
/// the PMIC's registers as the health check pon-reason reads them; PS_HOLD's control is 0x85a (the type: 1 warm reset,
/// 4 shutdown, 7 hard reset) and 0x85b (bit 7, enabled)
const REGISTERS: &str = "/sys/kernel/debug/regmap/0-00/registers";
const PSHOLD_AT: &str = "/run/surya-hung/pshold";

/// A shell function that says PS_HOLD's two registers on one line. No single quote in it: the hook puts it in one.
fn pshold_fn() -> String {
    format!(
        "pshold() {{ sed -n \"/^085a: /p;/^085b: /{{p;q;}}\" {REGISTERS} | tr \"\\n\" \" \"; }}"
    )
}

/// Both of the key driver's devices unbound, PS_HOLD read before and after and unchanged: no register is written. Only
/// what reads as an enabled reset goes on: type 1 (warm), 7 (hard) or 8 (DVDD hard), and 0x85b's bit 7.
fn unbind_script() -> String {
    let pshold = pshold_fn();
    let refuse = |why: &str| format!("{{ echo '{REFUSED}: {why}' >&2; exit 1; }}");
    format!(
        "mount -t debugfs none /sys/kernel/debug 2>/dev/null || true\n\
         {pshold}\n\
         before=\"$(pshold)\"\n\
         case \"$before\" in '085a: '?[178]' 085b: '[89a-f]?' ') ;; *) {no_reset} ;; esac\n\
         n=0\n\
         for d in {KEY_DRIVER}/*:*; do [ -L \"$d\" ] || continue; echo \"${{d##*/}}\" > {KEY_DRIVER}/unbind; n=$((n+1)); done\n\
         [ $n = {KEY_DEVICES} ] || {count}\n\
         [ \"$(pshold)\" = \"$before\" ] || {moved}\n\
         printf '%s' \"$before\" > {PSHOLD_AT}\n\
         echo \"@pshold=$before\"\n\
         echo @keys=unbound\n",
        no_reset = refuse("PS_HOLD does not read as an enabled reset, so a bite may not restart surya: $before"),
        count = refuse("the power key driver did not have its two devices"),
        moved = refuse("the unbind changed PS_HOLD"),
    )
}

/// The hook systemd-shutdown runs after its final kill. It only starts what watches and exits at once: what hangs is
/// the kernel, after it. The PMIC's PS_HOLD control (0x85a, 0x85b) is read where the hang has begun.
fn hook(verb: Course, port: u16) -> String {
    let verb = verb.token();
    let pshold = pshold_fn();
    format!(
        "#!/bin/sh\n\
         # put here by a run that hangs this root's shutdown; never part of a root\n\
         [ \"$1\" = {verb} ] || exit 0\n\
         setsid {BUSYBOX} nc -l -p {port} < /dev/kmsg > /dev/null 2>&1 &\n\
         echo \"{BEGINS}: $1\" > /dev/kmsg\n\
         setsid sh -c '{pshold}; mount -t debugfs none /sys/kernel/debug; sleep 5; \
         echo \"{PMIC} $(pshold)\" > /dev/kmsg' < /dev/null > /dev/null 2>&1 &\n"
    )
}

/// What the root is asked before its shutdown: the hook, the module's bytes held to their sum, loaded and armed. The
/// hook's sender is the image's own busybox, copied out of the sender of the log that still runs.
pub fn arm_script(verb: Course, port: u16, module: &Module) -> String {
    let folder = BUSYBOX.rsplit_once('/').map_or("/", |(folder, _)| folder);
    let hooks = HOOK.rsplit_once('/').map_or("/", |(folder, _)| folder);
    let bytes = base64::engine::general_purpose::STANDARD.encode(&module.bytes);
    let Module {
        sha256, backstop_s, ..
    } = module;
    let loaded = loaded_line(*backstop_s);
    format!(
        "set -e\n\
         mkdir -p {folder} {hooks}\n\
         for p in /proc/[0-9]*; do case \"$(tr '\\0' ' ' < $p/cmdline 2>/dev/null)\" in 'nc -l -p {port} ') cp $p/exe {BUSYBOX}; break ;; esac; done\n\
         {BUSYBOX} true\n\
         cat > {HOOK} <<'END_OF_HOOK'\n\
         {}END_OF_HOOK\n\
         chmod 755 {HOOK}\n\
         echo @hook=ready\n\
         base64 -d > {MODULE_AT} <<'END_OF_MODULE'\n\
         {bytes}\n\
         END_OF_MODULE\n\
         echo '{sha256}  {MODULE_AT}' | sha256sum -c --quiet -\n\
         insmod {MODULE_AT} armed=1 backstop_s={backstop_s} poweroff_restarts=1\n\
         dmesg | grep -F '{loaded}'\n\
         echo @module=armed\n{}",
        hook(verb, port),
        if verb.unbinds() {
            unbind_script()
        } else {
            String::new()
        }
    )
}

/// What the send script asks of a root whose key driver was unbound, at the moment of the verb.
fn still_unbound() -> String {
    let pshold = pshold_fn();
    format!(
        "{pshold}\n\
         for d in {KEY_DRIVER}/*:*; do [ ! -L \"$d\" ] || {{ echo '{REFUSED}: a power key device is bound' >&2; exit 1; }}; done\n\
         [ -s {PSHOLD_AT} ] && [ \"$(pshold)\" = \"$(cat {PSHOLD_AT})\" ] || \
         {{ echo '{REFUSED}: PS_HOLD is not as it was read before the unbind' >&2; exit 1; }}\n"
    )
}

/// The verb, sent only where the root itself says at that moment that the module is armed with its guards, the key
/// driver is as the course wants it and the RTC took an alarm.
pub fn send_script(verb: Course, module: &Module) -> String {
    let loaded = loaded_line(module.backstop_s);
    let alarm = module.alarm_s;
    let keys = if verb.unbinds() {
        still_unbound()
    } else {
        String::new()
    };
    format!(
        "dmesg | grep -qF '{loaded}' || {{ echo '{REFUSED}: the module is not armed' >&2; exit 1; }}\n\
         {keys}\
         echo 0 > {ALARM} && echo +{alarm} > {ALARM} && grep -q . {ALARM} || \
         {{ echo '{REFUSED}: the RTC took no alarm' >&2; exit 1; }}\n\
         systemctl {}\n",
        verb.token()
    )
}

/// What the run saw, in its own seconds.
#[derive(Debug, Default, Clone, Copy)]
pub struct Seen {
    /// the hook's first line was read
    pub begun: Option<u64>,
    /// the first of two looks in a row that nothing answered
    pub gone: Option<u64>,
}

/// What the kernel log that came over the cable says of the hang.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Said {
    pub entered: bool,
    /// the last `still in shutdown after N s`
    pub hung_s: u64,
    pub backstop: bool,
    pub reached: bool,
    pub pretimeout: bool,
    pub pmic: Option<String>,
}

pub fn said(log: &str) -> Said {
    let mut said = Said::default();
    for line in log.lines() {
        said.entered |= line.contains(ENTERED);
        said.backstop |= line.contains(FIRED);
        said.reached |= line.contains(REACHED);
        // only the hang's own: a petter's earlier bark is not this one
        said.pretimeout |= said.entered && line.contains(PRETIMEOUT);
        if let Some((_, rest)) = line.split_once(STILL) {
            let n = rest.split_whitespace().next().and_then(|n| n.parse().ok());
            said.hung_s = said.hung_s.max(n.unwrap_or(0));
        }
        if let Some((_, rest)) = line.split_once(PMIC) {
            said.pmic = Some(rest.trim().to_string()).filter(|r| !r.is_empty());
        }
    }
    said
}

/// What ended the hung shutdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// the watchdog the petter left armed
    Watchdog,
    /// the module's own restart, `backstop_s` on: the watchdog did not end it
    Backstop,
    /// every device's shutdown returned: nothing hung
    NotHeld,
    /// still answering when the run stopped looking
    Nothing,
    NotToldApart,
}

impl End {
    pub fn token(self) -> &'static str {
        match self {
            End::Watchdog => "watchdog",
            End::Backstop => "backstop",
            End::NotHeld => "not-held",
            End::Nothing => "nothing",
            End::NotToldApart => "not-told-apart",
        }
    }
}

/// The end of the hang and why it is taken for it.
pub fn judged(seen: Seen, said: &Said, backstop_s: u64) -> (End, String) {
    let Some(begun) = seen.begun else {
        return (
            End::NotToldApart,
            "the hook's words were not read, so it is not known that the shutdown got that far"
                .into(),
        );
    };
    if said.reached {
        return (
            End::NotHeld,
            "every device's shutdown returned and the power-off was reached: the module did not hang it".into(),
        );
    }
    let Some(held) = seen.gone.map(|gone| gone.saturating_sub(begun)) else {
        return (
            End::Nothing,
            format!("surya still answered {GONE_S} s after the verb: neither the watchdog nor the backstop ended it"),
        );
    };
    let lines = format!(
        "the module said it was hung for {} s, surya went {held} s after the hook began, {}",
        said.hung_s,
        if said.pretimeout {
            "and the watchdog said its pretimeout"
        } else {
            "with no pretimeout line read"
        }
    );
    if said.backstop || said.hung_s + 5 >= backstop_s {
        return (End::Backstop, lines);
    }
    if said.entered && said.hung_s >= HUNG_S && BITTEN_S.contains(&held) {
        return (End::Watchdog, lines);
    }
    (End::NotToldApart, lines)
}

/// What the kept Debian says of the start that brought it: the bootloader's mode where it says one, and the PMIC's
/// reason registers (the health check pon-reason reads the same ones).
pub const BACK_QUESTION: &str = "grep -o 'androidboot.mode=[a-z_]*' /proc/cmdline || echo 'androidboot.mode: none'\n\
    echo \"pon: $(sed -n '/^0*80[8ace]: /p;/^0*80f: /q' /sys/kernel/debug/regmap/0-00/registers | tr '\\n' ' ')\"\n";

fn not_told_apart(started_by: &str, began: u64) -> String {
    format!(
        "restart, or off and started by {started_by}, NOT TOLD APART by these readings: its kernel began {began} s after \
         the verb, in no charger mode; compare the reboot run's back and pon lines"
    )
}

/// Whether surya restarted or switched off and was started again, as far as the readings tell. `began` is the kept
/// Debian's kernel's start, in seconds after the verb was asked.
pub fn came_back(verb: Course, began: u64, alarm_s: u64, back: &str) -> String {
    if back.contains("androidboot.mode=charger") {
        return format!("it had SWITCHED OFF: the charger's start brought it, its kernel {began} s after the verb");
    }
    // a start by the alarm cannot begin before it; a few seconds are the run's own measure
    if began + 5 >= alarm_s {
        return format!("it had SWITCHED OFF: its kernel began only {began} s after the verb, at the RTC alarm's {alarm_s} s");
    }
    match verb {
        Course::Reboot => format!("it restarted: its kernel began {began} s after the verb"),
        Course::Poweroff => not_told_apart("the cable", began),
        Course::PoweroffBound => not_told_apart("the cable or the person's key", began),
    }
}

/// The runs kept in this stage's folder.
pub fn kept_runs_in(folder: &std::path::Path) -> Result<Vec<KeptRun>, String> {
    let at = |path: &std::path::Path, why: std::io::Error| format!("{}: {why}", path.display());
    let mut runs = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|e| at(folder, e))? {
        let run = entry.map_err(|e| at(folder, e))?.path();
        let read = |file: &str| {
            let path = run.join(file);
            match std::fs::read(&path) {
                Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                Err(e) => Err(at(&path, e)),
            }
        };
        if run.is_dir() {
            runs.push(KeptRun {
                name: run.file_name().unwrap_or_default().to_string_lossy().into(),
                hung: read("hung.txt")?,
                outcome: read("outcome.txt")?,
            });
        }
    }
    Ok(runs)
}

/// `hung-poweroff` asks first: a run of `hung-reboot` with this module ended by the watchdog, (a). Its name and lines.
pub fn reboot_seen(runs: &[KeptRun], sha256: &str) -> Result<(String, String), String> {
    let module = format!("module sha256: {sha256}");
    runs.iter()
        .filter(|run| run.outcome.contains("OUTCOME (a)"))
        .filter(|run| {
            [module.as_str(), "verb: reboot", "end: watchdog"]
                .iter()
                .all(|want| run.hung.lines().any(|l| l == *want))
        })
        .max_by(|a, b| a.name.cmp(&b.name))
        .map(|run| (run.name.clone(), run.hung.clone()))
        .ok_or_else(|| {
            format!(
                "no run of --stage hung-reboot with the module {sha256} ended by the watchdog, (a): the known case comes first"
            )
        })
}

/// Before anything is sent to the phone.
pub fn the_known_case_is_seen(rig: &dyn RootRig, tale: &mut RootTale) -> Result<(), String> {
    let seen = rig
        .hung_module()
        .and_then(|module| reboot_seen(&rig.kept_runs()?, &module.sha256));
    match seen {
        Ok((name, _)) => {
            tale.shared
                .notes
                .push(format!("the known case: the hung restart of run {name}"));
            Ok(())
        }
        Err(why) => Err(tale.end_on(Letter::G, why)),
    }
}

/// The hook and the module put into the running root, the module armed.
pub fn armed(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
    verb: Course,
) -> Result<(), String> {
    let module = rig
        .hung_module()
        .map_err(|why| tale.end_on(Letter::G, why))?;
    let script = arm_script(verb, facts.log_port, &module);
    let wanted: &[&str] = if verb.unbinds() {
        &["@module=armed", "@keys=unbound"]
    } else {
        &["@module=armed"]
    };
    let why = match ask(rig, facts, tale, &script) {
        Ok(said)
            if wanted
                .iter()
                .all(|w| said.out.lines().any(|l| l.trim() == *w)) =>
        {
            if let Some(read) = said.out.lines().find_map(|l| l.strip_prefix("@pshold=")) {
                tale.shared.notes.push(format!(
                    "the power key driver unbound from both devices; PS_HOLD before and after: {}",
                    read.trim()
                ));
            }
            return Ok(());
        }
        Ok(said) => format!("{}{}", said.out, said.err),
        Err(why) => why,
    };
    Err(tale.end_on(
        Letter::I,
        format!(
            "the module was not loaded and armed with the keys {}: {}",
            verb.keys(),
            why.trim()
        ),
    ))
}

fn watched(rig: &dyn RootRig, asked_at: u64) -> Seen {
    let mut seen = Seen::default();
    while rig.seconds().saturating_sub(asked_at) < GONE_S {
        let now = rig.seconds();
        if seen.begun.is_none() && rig.hook_log().contains(BEGINS) {
            seen.begun = Some(now);
        }
        // before the hook's words, a silent phone may only be between two senders
        if seen.begun.is_some() && !rig.answers() && !rig.answers() {
            seen.gone = Some(now);
            break;
        }
        rig.pause(1);
    }
    seen
}

/// The lines of the log that say what the hang, its end and the watchdog did.
fn evidence(log: &str) -> String {
    log.lines()
        .filter(|l| {
            ["surya-hung:", "lpoco_hang_shutdown:", "atchdog"]
                .iter()
                .any(|w| l.contains(w))
        })
        .filter(|l| !l.contains("lpoco-lease-petter: GUARDED: "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The root is told the verb with its shutdown made to hang: what ended it, the kept Debian back, and how it came.
pub fn shutdown_hangs(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
    verb: Course,
) -> Result<(), String> {
    let module = rig
        .hung_module()
        .map_err(|why| tale.end_on(Letter::G, why))?;
    let known = match verb {
        Course::Reboot => None,
        Course::Poweroff | Course::PoweroffBound => Some(
            rig.kept_runs()
                .and_then(|runs| reboot_seen(&runs, &module.sha256))
                .map_err(|why| tale.end_on(Letter::G, why))?,
        ),
    };
    written_last(rig, facts, tale);
    tale.shared.notes.push(format!(
        "a plain {} with the shutdown hung: the way home is the kept Debian; the petter here is the memory image's",
        verb.token()
    ));
    let asked_at = rig.seconds();
    // the link goes with the shutdown: its answer says nothing, unless the root refused to send the verb
    if let Err(why) = ask(rig, facts, tale, &send_script(verb, &module)) {
        if why.contains(REFUSED) {
            return Err(tale.end_on(Letter::N, why));
        }
    }
    let seen = watched(rig, asked_at);
    let log = rig.hook_log();
    let read = said(&log);
    let (end, why) = judged(seen, &read, module.backstop_s);
    let told = format!("the hung {} ended by: {}: {why}", verb.token(), end.token());
    rig.say(&format!("  {told}"));
    tale.shared.notes.push(told.clone());
    if end != End::Watchdog {
        tale.end_on(Letter::N, told.clone());
    }
    let mut lines = vec![
        format!("module sha256: {}", module.sha256),
        format!("verb: {}", verb.token()),
        format!("keys: {}", verb.keys()),
        format!("end: {}", end.token()),
        format!("why: {why}"),
        format!(
            "pmic PS_HOLD control while hung: {}",
            read.pmic.as_deref().unwrap_or("not read")
        ),
    ];
    // kept before the wait too: a run stopped while it waits still says what it saw
    rig.keep(
        "hung-seen.txt",
        &format!("{}\n{}\n", lines.join("\n"), evidence(&log)),
    );
    let within = module.alarm_s + facts.reach;
    let home = kept_base_back(rig, tale, asked_at, within);
    lines.push(match &home {
        Ok(()) => back_read(rig, verb, asked_at, module.alarm_s),
        Err(not) => format!(
            "came back: not as asked: {not}. {}",
            match (seen.begun, seen.gone) {
                (None, _) => "the shutdown was not watched",
                (_, Some(_)) => "surya had left the cable",
                (_, None) => "surya had not left the cable",
            }
        ),
    });
    if let Some((name, hung)) = known {
        lines.push(format!("beside the reboot run {name}:"));
        lines.extend(
            hung.lines()
                .filter(|l| {
                    ["came back", "pon:", "androidboot", "pmic "]
                        .iter()
                        .any(|w| l.starts_with(w))
                })
                .map(|l| format!("  {l}")),
        );
    }
    lines.push(evidence(&log));
    rig.keep("hung.txt", &format!("{}\n", lines.join("\n")));
    home
}

fn back_read(rig: &dyn RootRig, verb: Course, asked_at: u64, alarm_s: u64) -> String {
    let began = rig
        .kept_uptime()
        .map(|up| rig.seconds().saturating_sub(up).saturating_sub(asked_at));
    match (began, rig.ask_kept(BACK_QUESTION)) {
        (Ok(began), Ok(said)) => format!(
            "came back: {}\n{}",
            came_back(verb, began, alarm_s, &said.out),
            said.out.trim()
        ),
        (began, said) => format!(
            "came back: yes, how is not read: {} {}",
            began.err().unwrap_or_default(),
            said.err().unwrap_or_default()
        ),
    }
}

#[cfg(test)]
#[path = "root_hung_tests.rs"]
mod tests;
