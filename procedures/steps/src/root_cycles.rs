//! `--stage cycles`: the sensor part of the running root started again and again, [`CYCLES`] times, to see how often
//! light or proximity is missing and why (item surya-part-sensors). A trial's stage: each cycle stops the proxy and
//! hexagonrpcd, restarts the audio DSP (without which it keeps its names and the race cannot be met), makes the DSP's
//! file folder anew as at a start, starts both together and reads what the proxy serves and what libssc said. Nothing
//! is written to the phone. Restarting the ADSP removes its glink channels, fastrpc and audio APR devices (no audio
//! driver is composed); should the kernel hang there, the image's petter and lease bring the old system back.

use crate::root_ending::Letter;
use crate::root_start::{leased, RootFacts, RootRig, RootTale};

/// Cycles a run makes: at the one miss in three seen over starts, twenty without one by luck is 1 in 3000.
pub const CYCLES: usize = 20;

/// Seconds one cycle's question may take: the DSP's device at most 30 s, the wait before the proxy at most about 35 s
/// (part sensors' surya-sensors-named, where the root has it), the proxy's answer at most 15 s. Below the lease's reach,
/// 115 s, so that the one renewal at the question's start holds through it.
const CYCLE_S: u64 = 105;

/// The sensors the part `sensors` declares, by iio-sensor-proxy's own names.
const DECLARED: [&str; 3] = ["Accelerometer", "AmbientLight", "Proximity"];

// libssc 0.4.4's own words (read out of libssc.so.2 of the packed root): the registry answered empty and is asked
// again in a second, or it answered and the sensors are asked for now
const RETRYING: &str = "'registry' sensor unavailable, retrying";
const AVAILABLE: &str = "'registry' sensor available, discovering sensor now";

const SCRIPT: &str = r#"set -u
has() { busctl --system get-property net.hadess.SensorProxy /net/hadess/SensorProxy net.hadess.SensorProxy "Has$1" 2>/dev/null | grep -q true && echo "$1"; }
a=
for r in /sys/class/remoteproc/remoteproc*; do [ "$(cat $r/name)" = adsp ] && a=$r; done
systemctl stop iio-sensor-proxy hexagonrpcd-adsp-sensorspd
echo stop > $a/state
rm -rf /run/hexagonrpcd-sensors
systemd-tmpfiles --create /etc/tmpfiles.d/surya-sensors.conf
echo start > $a/state
t=0; until [ -e /dev/fastrpc-adsp ] || [ $t -ge 30 ]; do sleep 1; t=$((t + 1)); done
systemctl stop iio-sensor-proxy
c=$(journalctl -n0 --show-cursor | sed -n 's/^-- cursor: //p')
systemctl start hexagonrpcd-adsp-sensorspd iio-sensor-proxy
t=0; until { [ -n "$(has AmbientLight)" ] && [ -n "$(has Proximity)" ]; } || [ $t -ge 15 ]; do sleep 1; t=$((t + 1)); done
echo "@adsp=$(cat $a/state)"
echo "@have=$(has Accelerometer) $(has AmbientLight) $(has Proximity)"
journalctl --after-cursor="$c" -u iio-sensor-proxy -o cat --no-pager | grep -E "registry|Discovering|available|surya-sensors-named" | sed 's/^/@log /'
echo @whole
"#;

/// How the registry answered libssc's first question of a cycle.
#[derive(Debug, PartialEq, Clone, Copy)]
enum First {
    /// empty: asked again a second later
    Waited,
    /// at once: the sensors were asked for with it
    AtOnce,
    /// neither was said
    Unsaid,
}

#[derive(Debug)]
struct Cycle {
    adsp: String,
    missing: Vec<&'static str>,
    first: First,
    log: String,
}

/// One cycle's answer read; none when it is not whole.
fn parsed(out: &str) -> Option<Cycle> {
    let said = |key: &str| {
        out.lines()
            .find_map(|l| l.strip_prefix(key).map(str::to_string))
    };
    if !out.lines().any(|l| l == "@whole") {
        return None;
    }
    let have = said("@have=")?;
    let log: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("@log "))
        .collect();
    let first = log
        .iter()
        .find_map(|l| {
            if l.contains(RETRYING) {
                Some(First::Waited)
            } else if l.contains(AVAILABLE) {
                Some(First::AtOnce)
            } else {
                None
            }
        })
        .unwrap_or(First::Unsaid);
    Some(Cycle {
        adsp: said("@adsp=")?,
        missing: DECLARED
            .into_iter()
            .filter(|s| !have.split_whitespace().any(|h| h == *s))
            .collect(),
        first,
        log: log.join("\n"),
    })
}

fn told(number: usize, cycle: &Cycle) -> String {
    let missing = if cycle.missing.is_empty() {
        "all served".into()
    } else {
        format!("missing {}", cycle.missing.join(" "))
    };
    let first = match cycle.first {
        First::Waited => "registry empty at first, asked again",
        First::AtOnce => "registry answered at once",
        First::Unsaid => "nothing said of the registry",
    };
    format!("cycle {number}: {missing}; {first}")
}

/// The counts over the cycles: how many missed a sensor, split by how the registry first answered.
fn summed(cycles: &[Cycle]) -> String {
    let of = |first: First| {
        let these: Vec<&Cycle> = cycles.iter().filter(|c| c.first == first).collect();
        let missed = these.iter().filter(|c| !c.missing.is_empty()).count();
        (these.len(), missed)
    };
    let (at_once, at_once_missed) = of(First::AtOnce);
    let (waited, waited_missed) = of(First::Waited);
    let (unsaid, unsaid_missed) = of(First::Unsaid);
    format!(
        "{} cycles, {} missed a sensor: registry answered at once {at_once} ({at_once_missed} missed), empty at first {waited} ({waited_missed} missed), nothing said {unsaid} ({unsaid_missed} missed)",
        cycles.len(),
        at_once_missed + waited_missed + unsaid_missed
    )
}

/// The cycles, one question each, the lease renewed with each; every cycle's line and libssc's words are kept in
/// `cycles.txt`. A missed sensor is (n) and the run goes on; a phone that does not answer is (l); a DSP that does not
/// come back is (n) and says to measure by whole starts.
pub fn cycled(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let mut cycles = Vec::new();
    for number in 1..=CYCLES {
        let out = match rig.ask_within(&leased(facts, SCRIPT), CYCLE_S) {
            Ok(said) => said.out,
            Err(why) => {
                return Err(tale.end_on(
                    Letter::L,
                    format!(
                        "cycle {number}: the root does not answer, the petter ends it: {why}; {}",
                        summed(&cycles)
                    ),
                ))
            }
        };
        let Some(cycle) = parsed(&out) else {
            return Err(tale.end_on(
                Letter::I,
                format!("cycle {number}: the answer is not whole: {}", out.trim()),
            ));
        };
        let line = told(number, &cycle);
        rig.say(&format!("  {line}"));
        rig.add("cycles.txt", &format!("{line}\n{}\n", cycle.log));
        if cycle.adsp != "running" {
            return Err(tale.end_on(
                Letter::N,
                format!(
                    "cycle {number}: the ADSP did not come back ({}): measure by whole starts; {}",
                    cycle.adsp,
                    summed(&cycles)
                ),
            ));
        }
        cycles.push(cycle);
    }
    let sum = summed(&cycles);
    rig.say(&format!("  {sum}"));
    rig.add("cycles.txt", &format!("{sum}\n"));
    if cycles.iter().any(|c| !c.missing.is_empty()) {
        tale.end_on(Letter::N, sum);
    } else {
        tale.shared.notes.push(sum);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn answer(have: &str, registry: &str) -> String {
        format!(
            "@adsp=running\n@have={have}\n@log {registry}\n@log Discovering sensor UID for data type 'accel'\n@whole\n"
        )
    }

    #[test]
    fn a_cycle_says_what_is_missing_and_how_the_registry_first_answered() {
        let bad = parsed(&answer("Accelerometer", AVAILABLE)).expect("whole");
        assert_eq!(bad.missing, ["AmbientLight", "Proximity"]);
        assert_eq!(bad.first, First::AtOnce);
        let retrying = "'registry' sensor unavailable, retrying... (1/100)";
        let good =
            parsed(&answer("Accelerometer AmbientLight Proximity", retrying)).expect("whole");
        assert!(good.missing.is_empty());
        assert_eq!(good.first, First::Waited);
        assert_eq!(
            summed(&[bad, good]),
            "2 cycles, 1 missed a sensor: registry answered at once 1 (1 missed), empty at first 1 (0 missed), nothing said 0 (0 missed)"
        );
    }

    #[test]
    fn an_answer_cut_short_is_not_read() {
        assert!(parsed("@adsp=running\n@have=Accelerometer\n").is_none());
    }

    #[test]
    fn the_cycle_s_script_is_a_shell_s() {
        let status = Command::new("sh")
            .args(["-n", "-c", SCRIPT])
            .status()
            .unwrap();
        assert!(status.success());
    }
}
