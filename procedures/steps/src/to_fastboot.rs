//! The way from surya's old system to its fastboot screen: the shared `restart2` (lab-tools, device.toml
//! `restart2_sha256`) put into the old system's tmpfs, asked its dry run, the root made read-only, then
//! reboot(2) RESTART2 with the word `bootloader`. walleye's procedures send their tool the same way (its
//! reboot_tool.rs); what is added here is what surya's old system needs before the restart and what is read
//! around it. Nothing is written to a partition by us: a sync and a read-only remount are what any stop does.

use crate::ending::{Ending, Letter, Tale};
use crate::from_memory::{
    await_old, lease_is_held, millivolts, nothing_answers, old_is_this, saw, waited, Facts,
    Reached, Rig,
};
use crate::keep::sha256_hex;
use base64::Engine;

/// Seconds after which the phone restarts itself plainly when `restart2` came back and the lab machine never
/// spoke to it again: its root is read-only by then. Longer than the lab machine waits before it reads the old
/// system again, so that "did not restart" is read from the same boot.
const FALLBACK_S: u64 = 150;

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
    format!(
        "echo \"@boot=$(cat {boot_id})\"\n\
         tr '\\0' '\\n' < {device_tree} | grep -qx '{compatible}' || {{ echo '@stop=this system is not surya by its device tree'; exit 0; }}\n\
         rm -f {to} {to}.said {to}.sh\n\
         base64 -d > {to} <<'SURYA_RESTART2'\n{packed}\nSURYA_RESTART2\n\
         got=$(sha256sum {to} | cut -d' ' -f1)\n\
         [ \"$got\" = {sha256} ] || {{ echo \"@stop=the tool on the phone has sha256 $got, not the declared {sha256}\"; exit 0; }}\n\
         chmod 755 {to} || {{ echo '@stop=the tool was not made runnable'; exit 0; }}\n\
         dry=$({to} --command bootloader --dry-run 2>&1); code=$?\n\
         echo \"@dry=$dry\"\n\
         [ $code = 0 ] && [ \"$dry\" = '{DRY_RUN_SAID}' ] || {{ echo \"@stop=the tool's dry run ended with $code and not with its own words\"; exit 0; }}\n\
         sync\n\
         echo s > {sysrq}\n\
         echo u > {sysrq}\n\
         echo '@asked=read-only'\n\
         n=0; while :; do\n{read_only}\
         [ $ro = yes ] && break; n=$((n + 1)); [ $n -lt 15 ] || break; sleep 1; done\n\
         echo \"@ro=$ro\"\n\
         [ $ro = yes ] || {{ echo '@stop=the root was asked to be read-only and is not confirmed to be'; exit 0; }}\n\
         {register}\
         printf '%s\\n' 'sleep 3' '{to} --command bootloader > {to}.said 2>&1' 'echo \"exit $?\" >> {to}.said' \
         'sleep {FALLBACK_S}' 'sync; echo b > {sysrq}' > {to}.sh\n\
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
    format!(
        "{boot}\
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
    /// what `restart2` left where it came back
    pub said: Option<String>,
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
        }
    }
    read
}

impl Read {
    fn register_said(&self) -> &str {
        self.register.as_deref().unwrap_or("not read")
    }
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
        "the phone restarted and came up as its old system again (another boot id)".into()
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
    let mut why = if started {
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
        if started { Letter::B } else { Letter::G },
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
