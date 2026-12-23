//! The way from surya's old system to its fastboot screen: the shared `restart2` (lab-tools, device.toml
//! `restart2_sha256`) put into the old system's tmpfs, asked its dry run, the root made read-only, then
//! reboot(2) RESTART2 with the word `bootloader`. walleye's procedures send their tool the same way (its
//! reboot_tool.rs); what is added here is what surya's old system needs before the restart and what is read
//! around it. Nothing is written to a partition by us: a sync and a read-only remount are what any stop does.
//!
//! restart2 passes the drivers' shutdown, where one restart in about ten of this system froze (research
//! 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus), so a fuse on the SoC's watchdog is lit just before it: the
//! way of research 2026-11-17-way-back-measured (sleep/way-back.sh at a75c906). `qcom_wdt` has no stop on reboot and
//! no shutdown hook (mainline drivers/watchdog/qcom-wdt.c), so it stays lit through them. Not certain to end every
//! freeze (research 2026-11-18-try4-read-back).

use crate::ending::{Ending, Letter, Tale};
use crate::from_memory::{
    await_old, lease_is_held, millivolts, nothing_answers, old_is_this, saw, waited, Facts,
    Reached, Rig,
};
use crate::keep::sha256_hex;
use base64::Engine;

/// Seconds the script run apart waits before it lights the fuse, so that all that was read arrives first.
const APART_S: u64 = 3;

/// The fuse: the watchdog's timeout in seconds (the driver takes 32 at most, research 2026-11-17-way-back-measured).
const FUSE_S: u64 = 30;

/// The earliest a restart can come from the fuse, in seconds after the script was started: it is lit after `APART_S`
/// and fed only from then on.
const FUSE_EARLIEST_S: u64 = APART_S + FUSE_S;

/// Seconds after which the phone restarts itself plainly when the fuse did not bite and the lab machine never spoke
/// to it again: its root is read-only by then. Longer than the lab machine waits before it reads the old system
/// again, so that "did not restart" is read from the same boot.
const FALLBACK_S: u64 = 150;

/// What is kept where the watchdog's program ended by itself: the fuse is not lit, and restart2 is not run without it.
const UNLIT: &str = "the fuse was not lit";

/// What `restart2 --command bootloader --dry-run` says (lab-tools ffs-acm/src/restart2/main.rs; the released
/// binary's own words: research surya-to-fastboot-emulated).
pub const DRY_RUN_SAID: &str = "restart2: dry run: sync, then reboot(RESTART2, \"bootloader\")";

/// The files of the old system these scripts read and write, so that they are run without a phone in the tests.
#[derive(Debug, Clone)]
pub struct Places {
    pub sysrq: String,
    pub boot_id: String,
    pub mounts: String,
    /// the PMIC's registers as the regmap debugfs gives them: the paths tried, words apart (tests/health/base/pon-reason.sh)
    pub regmaps: String,
    pub supplies: String,
    pub device_tree: String,
    pub uptime: String,
    /// the watchdog class, its device nodes, and what the SoC watchdog's `device` link ends in: opening a watchdog
    /// arms it, so no other one is opened (the PMIC's leaves a restart loop, sleep/way-back.sh at a75c906)
    pub watchdogs: String,
    pub dev: String,
    pub fuse_watchdog: String,
}

impl Places {
    pub fn phone() -> Places {
        Places {
            sysrq: "/proc/sysrq-trigger".into(),
            boot_id: "/proc/sys/kernel/random/boot_id".into(),
            mounts: "/proc/mounts".into(),
            regmaps: "/sys/kernel/debug/regmap/0-00/registers /sys/kernel/debug/regmap/spmi*0-00/registers".into(),
            supplies: "/sys/class/power_supply".into(),
            device_tree: "/proc/device-tree/compatible".into(),
            uptime: "/proc/uptime".into(),
            watchdogs: "/sys/class/watchdog".into(),
            dev: "/dev".into(),
            // read on the phone 2026-12-23: watchdog0's device link ends so
            fuse_watchdog: "17c10000.watchdog".into(),
        }
    }
}

/// Sets `ro` to yes when the root is mounted read-only.
fn root_is_read_only(places: &Places) -> String {
    format!(
        "root=; while read -r _ at _ opts _; do [ \"$at\" = / ] && root=$opts; done < {}\n\
         case \",$root,\" in *,ro,*) ro=yes ;; *) ro=no ;; esac\n",
        places.mounts
    )
}

/// Says the PON's reboot-reason byte, PMIC register 0x88f, as the regmap shows it; empty where it cannot be read.
fn reason_register(places: &Places) -> String {
    format!(
        "reg=; for f in {}; do [ -r \"$f\" ] && {{ reg=$(sed -n '/^0*88f: /{{p;q;}}' \"$f\" 2>/dev/null); break; }}; done\n\
         echo \"@reg=$reg\"\n",
        places.regmaps
    )
}

/// Sets `wd` to the node of the watchdog whose `device` link ends as declared, and `fuse` to BusyBox's watchdog; says
/// `@stop=` where either is missing. Nothing is opened.
fn pick_fuse(places: &Places) -> String {
    let Places {
        watchdogs,
        dev,
        fuse_watchdog,
        ..
    } = places;
    format!(
        "wd=; for w in {watchdogs}/watchdog*; do case \"$(readlink -f \"$w/device\" 2>/dev/null)\" in */{fuse_watchdog}) wd={dev}/${{w##*/}} ;; esac; done\n\
         [ -n \"$wd\" ] && [ -e \"$wd\" ] || {{ echo '@stop=no watchdog of {fuse_watchdog}: no fuse can be lit'; exit 0; }}\n\
         fuse=$(command -v watchdog) && \"$fuse\" --help 2>&1 | grep -q BusyBox || {{ echo \"@stop=BusyBox's watchdog is not there: no fuse can be lit\"; exit 0; }}\n\
         echo \"@watchdog=$wd\"\n"
    )
}

/// The script run apart from the connection, `{to}.sh`: the fuse lit and left unfed, then restart2. BusyBox's watchdog
/// is killed hard 3 s after it opened the device, so there is no magic close and the watchdog stays armed; one that
/// ended by itself armed nothing. Written after `pick_fuse`, whose `wd` and `fuse` it takes.
fn write_apart(places: &Places, to: &str) -> String {
    let sysrq = &places.sysrq;
    format!(
        "printf 'wd=%s\\nfuse=%s\\n' \"$wd\" \"$fuse\" > {to}.sh\n\
         printf '%s\\n' 'sleep {APART_S}' '\"$fuse\" -F -T {FUSE_S} -t 2 \"$wd\" > {to}.fuse 2>&1 &' 'p=$!' 'sleep 3' \
         'kill -9 $p' 'wait $p; f=$?' \
         'if [ $f = 137 ]; then {to} --command bootloader > {to}.said 2>&1; echo \"exit $?\" >> {to}.said' \
         'else echo \"{UNLIT} (watchdog ended with $f), restart2 was not run: $(cat {to}.fuse)\" > {to}.said; fi' \
         'sleep {FALLBACK_S}' 'sync; echo b > {sysrq}' >> {to}.sh\n"
    )
}

/// The one script of the way to fastboot, run as root on the old system. Every line it says begins with `@`; where
/// a check fails it says `@stop=` and ends with nothing restarted. The restart itself runs a little later, apart
/// from the connection, so that everything read before it arrives.
pub fn send_script(
    places: &Places,
    compatible: &str,
    tool: &[u8],
    sha256: &str,
    to: &str,
) -> String {
    let packed = base64::engine::general_purpose::STANDARD.encode(tool);
    let lines: Vec<&str> = packed
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    let packed = lines.join("\n");
    let Places {
        sysrq,
        boot_id,
        device_tree,
        ..
    } = places;

    let read_only = root_is_read_only(places);
    let register = reason_register(places);
    let pick = pick_fuse(places);
    let apart = write_apart(places, to);
    format!(
        "echo \"@boot=$(cat {boot_id})\"\n\
         tr '\\0' '\\n' < {device_tree} | grep -qx '{compatible}' || {{ echo '@stop=this system is not surya by its device tree'; exit 0; }}\n\
         rm -f {to} {to}.said {to}.sh {to}.fuse\n\
         base64 -d > {to} <<'SURYA_RESTART2'\n{packed}\nSURYA_RESTART2\n\
         got=$(sha256sum {to} | cut -d' ' -f1)\n\
         [ \"$got\" = {sha256} ] || {{ echo \"@stop=the tool on the phone has sha256 $got, not the declared {sha256}\"; exit 0; }}\n\
         chmod 755 {to} || {{ echo '@stop=the tool was not made runnable'; exit 0; }}\n\
         dry=$({to} --command bootloader --dry-run 2>&1); code=$?\n\
         echo \"@dry=$dry\"\n\
         [ $code = 0 ] && [ \"$dry\" = '{DRY_RUN_SAID}' ] || {{ echo \"@stop=the tool's dry run ended with $code and not with its own words\"; exit 0; }}\n\
         {pick}\
         sync\n\
         echo s > {sysrq}\n\
         echo u > {sysrq}\n\
         echo '@asked=read-only'\n\
         n=0; while :; do\n{read_only}\
         [ $ro = yes ] && break; n=$((n + 1)); [ $n -lt 15 ] || break; sleep 1; done\n\
         echo \"@ro=$ro\"\n\
         [ $ro = yes ] || {{ echo '@stop=the root was asked to be read-only and is not confirmed to be'; exit 0; }}\n\
         {register}\
         {apart}\
         said=$(systemd-run --collect --unit=surya-to-fastboot sh {to}.sh 2>&1) || {{ echo \"@stop=systemd-run did not take the restart: $said\" | tr '\\n' ' '; echo; exit 0; }}\n\
         echo \"@sent=restart2 --command bootloader\"\n"
    )
}

/// This boot's id, asked by itself.
pub fn boot_script(places: &Places) -> String {
    format!("echo \"@boot=$(cat {})\"\n", places.boot_id)
}

/// What the old system is asked when it answers again and the phone did not reach fastboot.
pub fn after_script(places: &Places, to: &str) -> String {
    let boot = boot_script(places);
    let read_only = root_is_read_only(places);
    let register = reason_register(places);
    let uptime = &places.uptime;
    format!(
        "{boot}\
         echo \"@up=$(cut -d' ' -f1 {uptime})\"\n\
         echo \"@ran=$([ -e {to}.said ] && echo yes || echo no)\"\n\
         echo \"@said=$(tr '\\n' ' ' < {to}.said 2>/dev/null)\"\n\
         {read_only}echo \"@ro=$ro\"\n{register}"
    )
}

/// Every supply of the type `Battery`, with what it says of itself (parts/lab/health.toml reads them so).
pub fn battery_script(places: &Places) -> String {
    format!(
        "for d in {}/*; do [ \"$(cat $d/type 2>/dev/null)\" = Battery ] || continue; \
         echo \"@battery=${{d##*/}} $(cat $d/voltage_now 2>/dev/null) capacity $(cat $d/capacity 2>/dev/null)\"; done; true\n",
        places.supplies
    )
}

/// The old system's battery held to the floor: `voltage_now` is in microvolts (the kernel's power_supply class). The
/// lowest voltage of the batteries it names is judged; one that says none stops nothing, as in the bootloader.
pub fn old_battery_allows(said: &str, floor: u32) -> Result<String, String> {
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
        "battery, as the old system says it: {}; lowest {}; floor {floor} mV",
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

/// What one of the scripts said.
#[derive(Debug, Default, PartialEq)]
pub struct Read {
    pub boot_id: Option<String>,
    /// `@stop=`: a check failed, the restart was not sent
    pub stop: Option<String>,
    pub read_only: bool,
    /// `@asked=`: the read-only remount was asked for
    pub remount_asked: bool,
    /// `@sent=`: the unit that runs restart2 was started
    pub sent: bool,
    /// `@ran=yes`: restart2 was run in this boot, by what it leaves
    pub ran: bool,
    /// the regmap's line of 0x88f, where it was read
    pub register: Option<String>,
    /// what `restart2` left where it came back, or why it was not run
    pub said: Option<String>,
    /// `@up=`: the whole seconds of this boot's uptime
    pub uptime: Option<u64>,
}

pub fn read(out: &str) -> Read {
    let mut read = Read::default();
    let value = |v: &str| Some(v.trim().to_string()).filter(|v| !v.is_empty());
    for line in out.lines() {
        if let Some(v) = line.strip_prefix("@boot=") {
            read.boot_id = value(v);
        } else if let Some(v) = line.strip_prefix("@stop=") {
            read.stop = value(v);
        } else if let Some(v) = line.strip_prefix("@ro=") {
            read.read_only = v.trim() == "yes";
        } else if line.starts_with("@asked=") {
            read.remount_asked = true;
        } else if line.starts_with("@sent=") {
            read.sent = true;
        } else if let Some(v) = line.strip_prefix("@ran=") {
            read.ran = v.trim() == "yes";
        } else if let Some(v) = line.strip_prefix("@reg=") {
            read.register = value(v);
        } else if let Some(v) = line.strip_prefix("@said=") {
            read.said = value(v);
        } else if let Some(v) = line.strip_prefix("@up=") {
            read.uptime = v.trim().split('.').next().and_then(|s| s.parse().ok());
        }
    }
    read
}

impl Read {
    fn register_said(&self) -> &str {
        self.register.as_deref().unwrap_or("not read")
    }
}

/// What the time of the old system's next kernel says of a restart sent at `sent_at` that brought no fastboot: its
/// kernel began `uptime` seconds before `read_at`, both of the lab machine's clock (the phone's is not trusted). A
/// kernel that began before the fuse could bite was not the fuse's doing; a later one fits it.
pub fn restart_reading(sent_at: u64, read_at: u64, uptime: u64) -> String {
    let began = read_at.saturating_sub(uptime).saturating_sub(sent_at);
    let fits = if began < FUSE_EARLIEST_S {
        format!(
            "before the fuse could bite ({FUSE_EARLIEST_S} s at the earliest): fits the bootloader not heeding the word, \
             the phone restarting by itself"
        )
    } else {
        format!(
            "no sooner than the fuse could bite ({FUSE_EARLIEST_S} s): fits the fuse having ended it, after a shutdown \
             that froze or a restart2 that came back (its words are lost with the restart); a slow restart of its own is \
             not ruled out"
        )
    };
    format!(
        "its kernel began {began} s after the restart was sent, by this machine's clock, {fits}"
    )
}

/// Run a script on the old system and keep what it said, whole.
fn asked(rig: &dyn Rig, script: &str, file: &str) -> Read {
    let text = match rig.old(script) {
        Ok(said) if said.ok => said.out,
        Ok(said) => format!("{}\n{}", said.out, said.err),
        Err(why) => why,
    };
    rig.keep(file, &text)
        .unwrap_or_else(|why| rig.say(&format!("  not kept: {why}")));
    read(&text)
}

/// The old system's root is read-only, or was asked to be: it is restarted plainly, and what came of it is looked
/// for, so that it is not left so unsaid.
fn restart_plainly(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<String, Ending> {
    let script = boot_script(&Places::phone());
    let was = asked(rig, &script, "to-fastboot-plain.txt").boot_id;
    let _ = rig.old(&format!("{}\n", facts.restart));
    let mut done = None;
    waited(rig, facts.back_wait, 5, || {
        if rig.serials().is_ok_and(|s| s.contains(&facts.serial)) {
            done = Some("it was restarted plainly and is at its fastboot screen");
        } else if old_is_this(rig, facts) {
            let is = rig.old(&script).ok().and_then(|s| read(&s.out).boot_id);
            if was.is_some() && is.is_some() && was != is {
                done = Some("its root was read-only, so it was restarted plainly (a new boot)");
            }
        }
        done.is_some()
    });
    if let Some(done) = done {
        saw(rig, tale, done);
        return Ok(done.into());
    }
    if old_is_this(rig, facts) {
        return Ok(format!(
            "a plain restart was sent and no new boot is seen after {} s: the old system may still run with its root \
             read-only, which the next restart ends",
            facts.back_wait
        ));
    }
    Err(nothing_answers(rig, facts, tale, facts.back_wait))
}

/// surya is at its fastboot screen when this returns: it was there already, or its old system, shown to be surya's
/// and its battery enough, sent it there. The lease is held before anything is asked.
pub fn bring_to_fastboot(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<(), Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    lease_is_held(rig, facts).map_err(not_met)?;
    let shows = || rig.serials().is_ok_and(|s| s.contains(&facts.serial));
    if shows() {
        saw(rig, tale, "surya in fastboot");
        return Ok(());
    }
    if !old_is_this(rig, facts) {
        return Err(not_met(format!(
            "{} is not in fastboot, and surya's old system does not answer: nothing is sent to it",
            facts.serial
        )));
    }
    saw(rig, tale, "its old system answered");
    let said = rig
        .old(&battery_script(&Places::phone()))
        .and_then(|said| {
            said.ok
                .then_some(said.out)
                .ok_or_else(|| said.err.trim().to_string())
        })
        .map_err(|why| not_met(format!("the old system's battery was not read: {why}")))?;
    let battery = old_battery_allows(&said, facts.battery_floor).map_err(not_met)?;

    rig.say(&format!("  {battery}"));
    tale.notes.push(battery);
    send(rig, facts, tale)
}

fn send(rig: &dyn Rig, facts: &Facts, tale: &mut Tale) -> Result<(), Ending> {
    let not_met = |why: String| Ending::new(Letter::G, why);
    let tool = rig.tool();
    let tool = facts.tool_is_declared(tool.as_deref()).map_err(not_met)?;
    let script = send_script(
        &Places::phone(),
        &facts.compatible,
        tool,
        &facts.restart2_sha256,
        &facts.restart2_to,
    );
    tale.sent_by_restart2 = true;
    // read by itself first: what the script says is lost whole when its call is cut
    let boot_before = asked(rig, &boot_script(&Places::phone()), "to-fastboot-boot.txt").boot_id;
    let before = asked(rig, &script, "to-fastboot.txt");
    let sent_at = rig.seconds();
    tale.restart2_at = Some(sent_at);
    rig.say(&format!(
        "  before the restart: boot id {}, PMIC 0x88f {}",
        boot_before.as_deref().unwrap_or("not read"),
        before.register_said()
    ));
    if let Some(stop) = &before.stop {
        let done = if before.remount_asked || before.read_only {
            restart_plainly(rig, facts, tale)?
        } else {
            "nothing was restarted".into()
        };
        return Err(not_met(format!(
            "the phone was not sent to fastboot: {stop}; {done}"
        )));
    }
    let shows = || rig.serials().is_ok_and(|s| s.contains(&facts.serial));
    if waited(rig, facts.bootloader_wait, 5, shows) {
        saw(rig, tale, "it showed in fastboot after restart2");
        return Ok(());
    }
    match await_old(rig, facts, tale, facts.back_wait, true) {
        Reached::Fastboot => return Ok(()),
        Reached::Nothing => return Err(nothing_answers(rig, facts, tale, facts.back_wait)),
        Reached::Old => {}
    }
    let read_at = rig.seconds();
    let after = asked(
        rig,
        &after_script(&Places::phone(), &facts.restart2_to),
        "to-fastboot-after.txt",
    );
    let boots = (
        boot_before.or(before.boot_id.clone()),
        after.boot_id.clone(),
    );
    let same_boot = matches!(&boots, (Some(was), Some(is)) if was == is);
    let another_boot = matches!(&boots, (Some(was), Some(is)) if was != is);
    // only a restart2 that is shown to have been started says anything of this way
    let started = before.sent || after.ran || another_boot;
    let restarted = if another_boot {
        let when = match after.uptime {
            Some(up) if before.sent => restart_reading(sent_at, read_at, up),
            _ => "when its kernel began against the restart sent is not known".into(),
        };
        format!("the phone restarted and came up as its old system again (another boot id); {when}")
    } else if same_boot {
        format!(
            "the old system did not restart (the same boot id); restart2 said: {}",
            after.said.as_deref().unwrap_or("nothing that was read")
        )
    } else {
        "whether it restarted is not known: a boot id was not read".into()
    };
    let registers = format!(
        "PMIC 0x88f before {}, after {}",
        before.register_said(),
        after.register_said()
    );
    let unlit = after.said.as_deref().filter(|s| s.contains(UNLIT));
    let mut why = if let Some(unlit) = unlit {
        format!("the phone was not sent to fastboot: {unlit}. {registers}")
    } else if started {
        format!(
            "`restart2 --command bootloader` did not bring the phone to fastboot within {} s: {restarted}. {registers}",
            facts.bootloader_wait
        )
    } else {
        format!(
            "the phone was not sent to fastboot, or whether restart2 was started is not known (the script's words and \
             what restart2 leaves were not there): {restarted}. {registers}"
        )
    };
    if after.read_only {
        why = format!("{why}; {}", restart_plainly(rig, facts, tale)?);
    }
    Err(Ending::new(
        if started && unlit.is_none() {
            Letter::B
        } else {
            Letter::G
        },
        why,
    ))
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
