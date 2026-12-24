//! What the hour's notes (held.txt) say of how much the cores work: the idle share between two notes, the processes
//! with the most CPU time at the hold's two ends, and one line that sets the hour beside the proven root's. A
//! comparison for the reader, no verdict: a run is judged by its checks.

use crate::proof::Run;

/// Every process's own line of its CPU time, read where nothing but a shell and `cat` is asked of the root.
/// A process that ends between the listing and `cat` makes `cat` fail; the others' lines came all the same.
pub const PROCS: &str = "echo '@procs'; cat /proc/[0-9]*/stat 2>/dev/null; true\n";

/// The seconds of one tick of `/proc/PID/stat`: the kernel tells user space in hundredths (proc_pid_stat(5)).
const TICKS_PER_S: f64 = 100.0;
const TOP: usize = 10;

/// The ticks of all cores and, of them, the idle ones (idle and iowait), from the `cpu ` line of `/proc/stat`
/// (proc_stat(5): user nice system idle iowait irq softirq steal; guest is already in user).
fn ticks(cpu_line: &str) -> Option<(u64, u64)> {
    let fields: Vec<u64> = cpu_line
        .strip_prefix("cpu ")?
        .split_whitespace()
        .take(8)
        .map(|f| f.parse().ok())
        .collect::<Option<_>>()?;
    (fields.len() == 8).then(|| (fields.iter().sum(), fields[3] + fields[4]))
}

/// The percent of all cores' time that was idle between two `cpu ` lines.
pub fn idle_percent(before: &str, now: &str) -> Option<f64> {
    let ((total, idle), (total_now, idle_now)) = (ticks(before)?, ticks(now)?);
    let passed = total_now.checked_sub(total).filter(|d| *d > 0)?;
    Some(idle_now.saturating_sub(idle) as f64 * 100.0 / passed as f64)
}

/// The processes with the most CPU time of those in `said` (lines of `/proc/PID/stat`), one line each, most first.
pub fn top(said: &str) -> Vec<String> {
    let mut found: Vec<(u64, &str, &str)> = said
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.split_once(" (")?;
            let (name, rest) = rest.rsplit_once(") ")?;
            let fields: Vec<&str> = rest.split_whitespace().collect();
            // utime and stime are fields 14 and 15 of the line; `rest` begins at field 3
            let time =
                fields.get(11)?.parse::<u64>().ok()? + fields.get(12)?.parse::<u64>().ok()?;
            Some((time, name, pid))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    found
        .into_iter()
        .take(TOP)
        .map(|(time, name, pid)| {
            format!("@top={:.1} s {name} (pid {pid})", time as f64 / TICKS_PER_S)
        })
        .collect()
}

/// The middle and the highest of a measure over the hour's notes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    pub median: f64,
    pub highest: f64,
}

fn spread(mut values: Vec<f64>) -> Option<Spread> {
    values.sort_by(f64::total_cmp);
    let highest = *values.last()?;
    let n = values.len();
    let median = (values[(n - 1) / 2] + values[n / 2]) / 2.0;
    Some(Spread { median, highest })
}

/// What one hour's notes say, each measure only where a note has it.
#[derive(Debug, Default, PartialEq)]
pub struct Hour {
    /// degrees C: the warmest core zone of each note
    pub cpu: Option<Spread>,
    pub ddr: Option<Spread>,
    pub battery: Option<Spread>,
    /// percent of all cores' time
    pub idle: Option<Spread>,
    /// MiB (/proc/meminfo's kB are 1024 bytes)
    pub available: Option<Spread>,
}

/// The `name:millidegrees` words of a note's `@temp=` line whose name `wanted` takes, in degrees.
fn zones<'a>(line: &'a str, wanted: impl Fn(&str) -> bool + 'a) -> impl Iterator<Item = f64> + 'a {
    line.split_whitespace().filter_map(move |word| {
        let (name, milli) = word.split_once(':')?;
        wanted(name)
            .then(|| milli.parse::<f64>().ok())
            .flatten()
            .map(|m| m / 1000.0)
    })
}

/// The notes of held.txt, read measure by measure.
pub fn hour(held: &str) -> Hour {
    let (mut cpu, mut ddr, mut battery, mut idle, mut available) =
        (vec![], vec![], vec![], vec![], vec![]);
    for line in held.lines() {
        if let Some(temps) = line.strip_prefix("@temp=") {
            cpu.extend(zones(temps, |n| n.starts_with("cpu")).reduce(f64::max));
            ddr.extend(zones(temps, |n| n == "ddr-thermal").next());
        } else if let Some(words) = line.strip_prefix("@battery=") {
            // tenths of a degree (the kernel's power supply class)
            battery.extend(
                words
                    .split_whitespace()
                    .find_map(|w| w.strip_prefix("POWER_SUPPLY_TEMP="))
                    .and_then(|t| t.parse::<f64>().ok())
                    .map(|t| t / 10.0),
            );
        } else if let Some(share) = line.strip_prefix("@idle=") {
            idle.extend(share.parse::<f64>().ok());
        } else if let Some(mem) = line.strip_prefix("@mem=") {
            available.extend(
                mem.split_whitespace()
                    .next()
                    .and_then(|kb| kb.parse::<f64>().ok())
                    .map(|kb| kb / 1024.0),
            );
        }
    }
    Hour {
        cpu: spread(cpu),
        ddr: spread(ddr),
        battery: spread(battery),
        idle: spread(idle),
        available: spread(available),
    }
}

/// The day and the number of a run's folder (`2026-12-24`, then `2026-12-24-2` ...), by which the later run is the
/// greater: by their names `-9` would come after `-18`.
fn order(folder: &str) -> (&str, u32) {
    match folder.rsplit_once('-') {
        Some((day, number)) if day.len() == 10 => (day, number.parse().unwrap_or(1)),
        _ => (folder, 1),
    }
}

/// The notes of the latest run of the root `proven` (its root.tar.gz's sha256) whose hold ran to its end, `this` run
/// left out: the folder's name and held.txt.
pub fn latest_hour<'a>(runs: &'a [Run], proven: &str, this: &str) -> Option<(&'a str, &'a str)> {
    let root = format!("root {proven}");
    runs.iter()
        .filter(|r| r.name != this)
        .filter(|r| r.declared.lines().any(|l| l == root))
        .filter(|r| r.held.lines().any(|l| l.starts_with("held ")))
        .max_by_key(|r| order(&r.name))
        .map(|r| (r.name.as_str(), r.held.as_str()))
}

/// `this` hour beside the proven root's: median and highest of each, the proven one's in brackets, on one line.
pub fn beside(this: &Hour, proven: Option<&(String, Hour)>) -> String {
    let none = Hour::default();
    let (name, other) = proven.map_or(("none kept", &none), |(n, h)| (n.as_str(), h));
    let said = |s: Option<Spread>| {
        s.map_or("not noted".to_string(), |s| {
            format!("{:.1}/{:.1}", s.median, s.highest)
        })
    };
    let one = |label: &str, a: Option<Spread>, b: Option<Spread>| {
        format!("{label} {} ({})", said(a), said(b))
    };
    format!(
        "hour, median/highest, beside the proven root's ({name}): {}",
        [
            one("cpu C", this.cpu, other.cpu),
            one("ddr C", this.ddr, other.ddr),
            one("battery C", this.battery, other.battery),
            one("idle %", this.idle, other.idle),
            one("MemAvailable MiB", this.available, other.available),
        ]
        .join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three notes and the last line of surya's hour 2026-12-24-18 (the sensors), as held.txt kept them.
    const HELD: &str = include_str!("../tests/fixtures/held-hour.cap");
    /// The `cpu ` line of the lab machine's /proc/stat twice, five seconds apart while it was busy, 2026-12-24; the
    /// kernel's format is the phone's.
    const STAT: &str = include_str!("../tests/fixtures/proc-stat.cap");
    /// `/proc/{1,2}/stat` and one kworker's, the lab machine, 2026-12-24.
    const PIDS: &str = include_str!("../tests/fixtures/proc-pid-stat.cap");

    #[test]
    fn the_idle_share_is_of_the_ticks_between_two_readings() {
        let lines: Vec<&str> = STAT.lines().collect();
        // no core was idle in those five seconds
        assert_eq!(idle_percent(lines[0], lines[1]), Some(0.0));
        // since boot: idle and iowait of all of the eight
        let since_boot = idle_percent("cpu  0 0 0 0 0 0 0 0", lines[0]).unwrap();
        assert!((since_boot - 55.9).abs() < 1.0, "{since_boot}");
        assert_eq!(idle_percent(lines[0], lines[0]), None);
        assert_eq!(idle_percent("intr 1 2", lines[1]), None);
    }

    #[test]
    fn the_most_cpu_time_comes_first_and_a_name_with_brackets_or_slashes_is_whole() {
        let top = top(PIDS);
        assert_eq!(top.len(), 3, "{top:?}");
        assert!(top[0].ends_with("systemd (pid 1)"), "{top:?}");
        assert!(top[1].ends_with("kthreadd (pid 2)"), "{top:?}");
        assert!(top[2].contains("kworker/R-writeback (pid "), "{top:?}");
        // (3708 + 2693) ticks
        assert!(top[0].starts_with("@top=64.0 s "), "{top:?}");
    }

    #[test]
    fn the_proven_roots_hour_is_its_latest_finished_one_and_never_this_run() {
        let run = |name: &str, root: &str, held: &str| Run {
            name: name.into(),
            declared: format!("image x\nroot {root}\n"),
            held: held.into(),
            ..Run::default()
        };
        let runs = [
            run("2026-12-24-9", "aa", HELD),
            run("2026-12-24-18", "aa", HELD),
            run("2026-12-24-19", "aa", "@up=1\n"),
            run("2026-12-24-20", "bb", HELD),
        ];
        let name = |this| latest_hour(&runs, "aa", this).map(|(n, _)| n);
        assert_eq!(name("2026-12-24-21"), Some("2026-12-24-18"));
        assert_eq!(name("2026-12-24-18"), Some("2026-12-24-9"));
        assert_eq!(latest_hour(&runs, "cc", ""), None);
    }

    #[test]
    fn a_kept_hour_is_read_and_set_beside_another() {
        let proven = hour(HELD);
        let cpu = proven.cpu.expect("cpu");
        assert!(
            cpu.highest >= cpu.median && cpu.median > 30.0 && cpu.highest < 50.0,
            "{cpu:?}"
        );
        assert_eq!(proven.battery.map(|b| b.highest), Some(30.8));
        assert_eq!(proven.idle, None);
        // this hour has its idle share noted, the older proven one has none
        let this = hour(&HELD.replace("@mem=", "@idle=97.5\n@mem="));
        let line = beside(&this, Some(&("2026-12-24-9".into(), proven)));
        assert!(
            line.starts_with(
                "hour, median/highest, beside the proven root's (2026-12-24-9): cpu C "
            ),
            "{line}"
        );
        assert!(line.contains("idle % 97.5/97.5 (not noted)"), "{line}");
        assert!(!line.contains('\n'));
        assert!(beside(&this, None).contains("(none kept)"));
    }
}
