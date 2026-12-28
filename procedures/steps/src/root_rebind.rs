//! `--stage rebind` and `--stage rebind-control`: the touch driver unbound and bound again and again under load, after
//! the steps of [`crate::root_start`] (item surya-touch-fault-fixed). Every bind makes the driver read its firmware
//! anew, and there the old kernel read it after giving it back (research surya-touch-fault): it faulted in 2 of 82
//! starts, too rarely for three good starts to say anything. The control is the old kernel, which must fault for the
//! test to say anything; the repaired one must then hold for many times as many binds.
//! The load is there because the freed page is usually still found by the processor's memory of it: more work than
//! cores makes the driver lose its core between the freeing and the reading.

use crate::from_memory::Reached;
use crate::root_ending::Letter;
use crate::root_start::{ask, written_last, RootFacts, RootRig, RootTale};

/// Binds the control gets to fault in, and what the repaired kernel must hold: five times that, at which holding by
/// luck alone is under 1 in 100 wherever the control faulted.
pub const CONTROL: u64 = 400;
pub const REPAIRED: u64 = 5 * CONTROL;

/// The root's uptime after which no batch begins: the image's hard limit is 4500 s, and the end needs its time.
const LAST_UPTIME_S: u64 = 3900;
/// Tenths of a second a bind may take to have its firmware loaded.
const LOADED_WITHIN: u64 = 80;

const LOAD: &str = "surya-rebind-load";
const MARK: &str = "surya-rebind: bind";
const FAULT_AT: &str = "nt36xxx_download_firmware";

/// Two writers of 32 MiB for each core, started again and again: they push each other and the driver off the cores.
fn load_script() -> String {
    format!(
        "systemd-run -q --collect --unit={LOAD} sh -c 'for c in $(seq $(($(nproc) * 2))); do while :; do dd if=/dev/zero of=/dev/null bs=32M count=20 2>/dev/null; done & done; wait' && echo @load=on\n"
    )
}

/// Binds from `done` on, for `lasts` s (the lease's period, so the next question writes the lease as soon as any
/// wait does) or up to `most`. Each is marked in the kernel log, so the log alone says how many there were, whatever
/// becomes of the root.
fn batch_script(done: u64, most: u64, lasts: u64) -> String {
    format!(
        "d=/sys/bus/spi/drivers/nt36xxx-spi; n={done}; end=\n\
         stop=$(( $(cut -d. -f1 /proc/uptime) + {lasts} ))\n\
         while [ -z \"$end\" ] && [ $n -lt {most} ] && [ $(cut -d. -f1 /proc/uptime) -lt $stop ]; do\n\
         n=$((n + 1)); echo \"{MARK} $n.\" > /dev/kmsg\n\
         echo spi0.0 > $d/unbind && echo spi0.0 > $d/bind || {{ end=refused; break; }}\n\
         i=0; while :; do\n\
         said=$(dmesg | sed -n \"/{MARK} $n\\./,\\$p\")\n\
         case \"$said\" in *'Internal error'*) end=fault; break ;; *'Touch IC fw loaded ok'*) break ;; esac\n\
         i=$((i + 1)); [ $i -lt {LOADED_WITHIN} ] || {{ end=silent; break; }}; sleep 0.1\n\
         done; done\n\
         echo \"@binds=$n\"; echo \"@stopped=$end\"; echo \"@uptime=$(cut -d. -f1 /proc/uptime)\"\n\
         echo \"@hot=$(cat /sys/class/thermal/thermal_zone*/temp 2>/dev/null | sort -n | tail -1)\"\n"
    )
}

fn value<'a>(said: &'a str, key: &str) -> &'a str {
    said.lines()
        .find_map(|l| l.trim().strip_prefix(key))
        .unwrap_or_default()
        .trim()
}

/// Where the kernel faulted: the first `pc :` after its first `Internal error`.
fn fault(log: &str) -> Option<&str> {
    let (_, after) = log.split_once("Internal error")?;
    after
        .lines()
        .find_map(|l| l.split_once("pc : "))
        .map(|(_, at)| at.trim())
        .or(Some("a place the log does not name"))
}

/// The last bind the kernel log marks.
fn marked(log: &str) -> u64 {
    log.rsplit_once(MARK)
        .and_then(|(_, n)| n.split_once('.'))
        .and_then(|(n, _)| n.trim().parse().ok())
        .unwrap_or_default()
}

/// What the binds came to: a good end with its words, or a letter with them.
fn judged(control: bool, binds: u64, fault: Option<&str>, stopped: &str) -> Result<String, String> {
    match (control, fault) {
        (true, Some(at)) if at.contains(FAULT_AT) => Ok(format!(
            "the control faulted at bind {binds}, in {at}: the test shows the fault"
        )),
        (false, Some(at)) if at.contains(FAULT_AT) => Err(format!(
            "the repaired kernel faulted at bind {binds}, in {at}: the repair does not hold"
        )),
        (_, Some(at)) => Err(format!("another fault at bind {binds}, in {at}")),
        (_, None) if !stopped.is_empty() => Err(format!("the binds ended at {binds}: {stopped}")),
        (true, None) => Err(format!(
            "the control did not fault in {binds} binds: this test cannot show the fault"
        )),
        (false, None) if binds >= REPAIRED => Ok(format!(
            "the repaired kernel held {binds} binds without a fault"
        )),
        (false, None) => Err(format!(
            "the time ended at {binds} binds of {REPAIRED}, without a fault"
        )),
    }
}

/// The binds, and the end of the root where a fault was met: it is not asked to restart, its lease lapses. Without a
/// fault the root is left up, for the ordinary restart.
pub fn rebound(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
    control: bool,
) -> Result<(), String> {
    let most = if control { CONTROL } else { REPAIRED };
    let on = ask(rig, facts, tale, &load_script());
    if !on.as_ref().is_ok_and(|s| s.out.contains("@load=on")) {
        return Err(tale.end_on(Letter::I, "the load was not started: no bind was made"));
    }
    let (mut binds, mut stopped) = (0, String::new());
    while binds < most && stopped.is_empty() {
        if let Err(why) = rig.renew_keeper() {
            stopped = format!("the phone's lease was not renewed: {why}");
            break;
        }
        match ask(rig, facts, tale, &batch_script(binds, most, facts.period)) {
            Ok(said) => {
                rig.add("rebind.txt", &said.out);
                binds = value(&said.out, "@binds=").parse().unwrap_or(binds);
                stopped = value(&said.out, "@stopped=").to_string();
                let up: u64 = value(&said.out, "@uptime=").parse().unwrap_or(u64::MAX);
                if up >= LAST_UPTIME_S {
                    break;
                }
            }
            Err(why) => stopped = format!("the root did not answer: {why}"),
        }
    }
    // the log over the cable says it even where the root no longer answers
    rig.pause(2);
    let log = rig.kernel_log();
    binds = binds.max(marked(&log));
    let met = fault(&log);
    let told = match judged(control, binds, met, &stopped) {
        Ok(said) => {
            tale.shared.notes.push(said.clone());
            said
        }
        Err(why) => tale.end_on(Letter::N, why),
    };
    rig.say(&format!("  {told}"));
    rig.add("rebind.txt", &format!("{told}\n"));
    if met.is_none() {
        let _ = ask(rig, facts, tale, &format!("systemctl stop {LOAD}"));
        return crate::root_way_out::restarted(rig, facts, tale);
    }
    written_last(rig, facts, tale);
    match rig.await_base(&mut tale.shared) {
        Reached::Kept => {
            tale.shared
                .notes
                .push("after the fault nothing was told to restart: the lease lapsed, and surya is on its kept Debian".into());
            tale.passed = true;
            Ok(())
        }
        Reached::Fastboot => Err(tale.end_on(
            Letter::I,
            "after the fault the phone is at its fastboot screen, not on its kept Debian",
        )),
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the lines of start 2026-12-25-52, behind the mark of a bind
    const FAULTED: &str = "4,1,1,-;surya-rebind: bind 6.\n4,1,1,-;surya-rebind: bind 7.\n\
        4,452,2945381,-;pc : clk_core_disable+0x88/0xa8\n\
        0,1072,25734697,-;Internal error: Oops: 0000000096000007 [#1]  SMP\n\
        4,1081,25878291,-;pc : nt36xxx_download_firmware+0x684/0xac0\n";

    #[test]
    fn a_fault_is_named_by_its_own_place_and_the_log_says_the_bind() {
        assert_eq!(
            fault(FAULTED),
            Some("nt36xxx_download_firmware+0x684/0xac0")
        );
        assert_eq!(marked(FAULTED), 7);
        assert_eq!(fault("4,1,1,-;pc : clk_core_disable+0x88/0xa8\n"), None);
        assert_eq!(marked(""), 0);
    }

    #[test]
    fn only_a_control_that_faults_there_and_a_repair_that_holds_them_all_are_good() {
        let at = fault(FAULTED);
        assert!(judged(true, 7, at, "fault").is_ok());
        assert!(judged(false, REPAIRED, None, "").is_ok());
        for (control, binds, met, stopped, word) in [
            (true, CONTROL, None, "", "cannot show"),
            (false, 7, at, "fault", "does not hold"),
            (true, 7, Some("kfree+0x1/0x2"), "fault", "another fault"),
            (false, 7, None, "silent", "silent"),
            (true, 7, None, "refused", "refused"),
            (false, REPAIRED - 1, None, "", "the time ended"),
        ] {
            let why = judged(control, binds, met, stopped).unwrap_err();
            assert!(why.contains(word), "{why}");
        }
    }

    /// The batch run by `sh` on a folder in the shape of the driver's, its kernel log a file.
    fn batch(log_after_a_bind: &str, most: u64) -> String {
        let dir = std::env::temp_dir().join(format!(
            "surya-rebind-{}-{}",
            std::process::id(),
            log_after_a_bind.len()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("kmsg");
        let script = batch_script(3, most, 10)
            .replace("/sys/bus/spi/drivers/nt36xxx-spi", dir.to_str().unwrap())
            .replace("> /dev/kmsg", &format!(">> {}", log.display()))
            .replace(
                "> $d/bind",
                &format!(
                    "> $d/bind && echo '{log_after_a_bind}' >> {}",
                    log.display()
                ),
            )
            .replace("dmesg", &format!("cat {}", log.display()))
            .replace(&format!("-lt {LOADED_WITHIN} "), "-lt 2 ");
        let out = std::process::Command::new("sh")
            .args(["-c", &script])
            .output()
            .unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert!(out.stderr.is_empty(), "{:?}", String::from_utf8(out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }

    #[test]
    fn a_batch_counts_on_ends_at_its_most_and_says_what_stopped_it() {
        let good = batch("nt36xxx-spi spi0.0: Touch IC fw loaded ok", 6);
        assert_eq!(value(&good, "@binds="), "6", "{good}");
        assert_eq!(value(&good, "@stopped="), "", "{good}");
        assert!(!value(&good, "@uptime=").is_empty());
        for (line, end) in [("Internal error: Oops", "fault"), ("nothing", "silent")] {
            let said = batch(line, 6);
            assert_eq!(value(&said, "@binds="), "4", "{said}");
            assert_eq!(value(&said, "@stopped="), end, "{said}");
        }
    }
}
