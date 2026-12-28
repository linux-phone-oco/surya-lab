//! Whether three starts of a root agree: three in a row, each as it should be and given the same things, each health
//! report held against the first one's test by test, one of them held for the hour and checked again at its end. Read
//! from the folders the keeper's runs kept (procedures/start-root-from-memory.rs); nothing is asked of any phone.

use crate::root_start;
use std::collections::BTreeMap;
use std::path::Path;

/// Starts in a row that prove a root.
const STARTS: usize = 3;

/// The file of a run's folder that names what it was given to start: written by the run before anything is sent.
pub const DECLARED: &str = "declared.txt";

/// What one run kept: its folder's name and the files read of it, empty where it has none.
#[derive(Debug, Clone, Default)]
pub struct Run {
    pub name: String,
    pub declared: String,
    pub outcome: String,
    pub health: String,
    /// root.txt: the root's answers to the run's questions
    pub root: String,
    /// held.txt and health-end.txt: of a run held for the hour (`--stage hour`)
    pub held: String,
    pub health_end: String,
}

impl Run {
    /// `DATE`, then `DATE-002`, ... as [`crate::keep::Folder::new_in`] names them (an earlier run's: `DATE-2`).
    fn order(&self) -> (&str, u32) {
        let day = self.name.get(..10).unwrap_or(&self.name);
        let nth = self
            .name
            .get(11..)
            .and_then(|n| n.parse().ok())
            .unwrap_or(1);
        (day, nth)
    }

    fn letter(&self) -> Option<&str> {
        let (_, after) = self.outcome.split_once("OUTCOME (")?;
        after.split_once(')').map(|(letter, _)| letter)
    }
}

/// What a run of `root_sha256` that started the phone, or may have, is: a run refused before anything was sent (g) and
/// one that never reached fastboot (b) started nothing, and break no row.
fn starts<'a>(runs: &'a [Run], root_sha256: &str) -> Vec<&'a Run> {
    let line = format!("root {root_sha256}");
    let mut of_it: Vec<&Run> = runs
        .iter()
        .filter(|r| r.declared.lines().any(|l| l == line))
        .filter(|r| !matches!(r.letter(), Some("g" | "b")))
        .collect();
    of_it.sort_by(|a, b| a.order().cmp(&b.order()));
    of_it
}

/// Each test of a report and how it ended. A line that is no test of the report is passed over.
fn outcomes(report: &str) -> BTreeMap<String, String> {
    report
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            let word = |key: &str| v[key].as_str().map(String::from);
            Some((
                format!("{} {}", word("component")?, word("test")?),
                word("outcome")?,
            ))
        })
        .collect()
}

/// The seconds a hold ran to its end, from held.txt's last line `held N s, ...`; none where it did not end.
fn held_for(held: &str) -> Option<u64> {
    held.lines()
        .find_map(|l| l.strip_prefix("held "))?
        .split_once(" s")?
        .0
        .parse()
        .ok()
}

/// The names of the three starts that prove `root_sha256`: its last three, or what stands against them, a line each.
/// `hold`: the seconds one of them must have been held.
pub fn judge(runs: &[Run], root_sha256: &str, hold: u64) -> Result<Vec<String>, Vec<String>> {
    let of_it = starts(runs, root_sha256);
    if of_it.len() < STARTS {
        return Err(vec![format!(
            "{} starts of this root are kept, {STARTS} in a row prove it",
            of_it.len()
        )]);
    }
    let last = &of_it[of_it.len() - STARTS..];
    let first = outcomes(&last[0].health);
    let mut against = Vec::new();
    for run in last {
        let name = &run.name;
        if run.letter() != Some("a") {
            against.push(format!(
                "{name}: ended on ({}), not on (a)",
                run.letter().unwrap_or("none")
            ));
        }
        if run.declared != last[0].declared {
            against.push(format!(
                "{name}: declared.txt: it was given other things than {}",
                last[0].name
            ));
        }
        match root_start::judge(&run.root) {
            None => against.push(format!("{name}: root.txt: not whole")),
            Some(wrong) => against.extend(
                wrong
                    .into_iter()
                    .map(|why| format!("{name}: root.txt: {why}")),
            ),
        }
        let held = !run.held.is_empty() || !run.health_end.is_empty();
        let mut reports = vec![("health.txt", &run.health)];
        if held {
            reports.push(("health-end.txt", &run.health_end));
        }
        for (file, report) in reports {
            let these = outcomes(report);
            if these.is_empty() {
                against.push(format!("{name}: {file}: no health report"));
                continue;
            }
            let tests: std::collections::BTreeSet<&String> =
                first.keys().chain(these.keys()).collect();
            for test in tests {
                let word = |m: &BTreeMap<String, String>| {
                    m.get(test)
                        .map_or("not there".to_string(), |o| o.to_string())
                };
                let (was, is) = (word(&first), word(&these));
                if was != is {
                    against.push(format!(
                        "{name}: {file}: {test}: {is}, where {} has {was}",
                        last[0].name
                    ));
                }
            }
        }
    }
    if !last
        .iter()
        .any(|r| held_for(&r.held) >= Some(hold) && !r.health_end.is_empty())
    {
        against.push(
            "none of the three was held for the hour and checked again at its end (--stage hour)"
                .to_string(),
        );
    }
    if against.is_empty() {
        Ok(last.iter().map(|r| r.name.clone()).collect())
    } else {
        Err(against)
    }
}

/// The root a run starts, as `[procedures.surya-start-root-from-memory]` declares it: the proven one, or, while a
/// change is tried, the `candidate_*` keys beside it. The proven root's keys stay until the change has passed. Keys and
/// not a table of their own: the runner's manifest takes no table inside a procedure's.
#[derive(Debug, PartialEq, Eq)]
pub struct Declared {
    pub set: String,
    pub root_sha256: String,
    pub before: Option<Before>,
}

/// What a candidate is held against.
#[derive(Debug, PartialEq, Eq)]
pub struct Before {
    pub root_sha256: String,
    /// the checks of the added part (its file's `health`): each must pass
    pub must_pass: Vec<String>,
    /// what each of the candidate's reports must say it was written on
    pub says: Says,
}

/// What a report says it was written on (lab-tools health/README.md, "What a report was written on"), for a root
/// started from memory: the two sums of its set and the kernel.
#[derive(Debug, PartialEq, Eq)]
pub struct Says {
    pub composition_sha256: String,
    pub packages_sha256: String,
    pub kernel_release: String,
    pub kernel_version: String,
    pub kernel_build_id: String,
}

impl Says {
    fn declared(table: &toml::Value) -> Result<Says, String> {
        let word = |name: &str| said(table, &format!("candidate_{name}"));
        Ok(Says {
            composition_sha256: word("composition_sha256")?,
            packages_sha256: word("packages_sha256")?,
            kernel_release: word("kernel_release")?,
            kernel_version: word("kernel_version")?,
            kernel_build_id: word("kernel_build_id")?,
        })
    }

    /// Each field of a report line and what it must hold.
    fn fields(&self) -> [(&'static str, serde_json::Value); 5] {
        [
            (
                "set_sums",
                serde_json::json!({"composition_sha256": self.composition_sha256, "packages_sha256": self.packages_sha256}),
            ),
            ("root", serde_json::json!({"kind": "memory"})),
            ("kernel", self.kernel_release.as_str().into()),
            ("kernel_version", self.kernel_version.as_str().into()),
            ("kernel_build_id", self.kernel_build_id.as_str().into()),
        ]
    }
}

/// What stands against the words of a report about what it was written on, a line a field: each is as declared in every
/// line of the report that is a test.
pub fn not_said(report: &str, says: &Says) -> Vec<String> {
    let rows: Vec<serde_json::Value> = report
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["test"].is_string())
        .collect();
    says.fields()
        .into_iter()
        .filter_map(|(field, want)| {
            let row = rows.iter().find(|row| row[field] != want)?;
            Some(format!("{field}: {}, declared is {want}", row[field]))
        })
        .collect()
}

pub fn declared(table: &toml::Value) -> Result<Declared, String> {
    let proven = proven(table)?;
    if !CANDIDATE.iter().any(|key| table.get(key).is_some()) {
        return Ok(proven);
    }
    let [set, root_sha256, must_pass, ..] = CANDIDATE;
    Ok(Declared {
        set: said(table, set)?,
        root_sha256: said(table, root_sha256)?,
        before: Some(Before {
            root_sha256: proven.root_sha256,
            must_pass: said(table, must_pass)?
                .split_whitespace()
                .map(String::from)
                .collect(),
            says: Says::declared(table)?,
        }),
    })
}

/// The proven root, whatever candidate is declared beside it.
pub fn proven(table: &toml::Value) -> Result<Declared, String> {
    Ok(Declared {
        set: said(table, "set")?,
        root_sha256: said(table, "root_sha256")?,
        before: None,
    })
}

fn said(table: &toml::Value, key: &str) -> Result<String, String> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .map(String::from)
        .ok_or_else(|| format!("[procedures.surya-start-root-from-memory] says no {key}"))
}

/// The keys that name a candidate: its pack's folder, its root.tar.gz, the added part's checks and what its reports say
/// ([`Says`]).
const CANDIDATE: [&str; 8] = [
    "candidate_set",
    "candidate_root_sha256",
    "candidate_must_pass",
    "candidate_composition_sha256",
    "candidate_packages_sha256",
    "candidate_kernel_release",
    "candidate_kernel_version",
    "candidate_kernel_build_id",
];

/// What stands against a report of the next root, held against one of the proven root's, a line each: no test is worse
/// (a pass stays a pass, nothing else becomes a fail, none that passed or failed is gone) and each of the added part's
/// checks passes. A new kernel warning is a fail of the report's own `boot-warnings`. A test that was not measured and
/// is gone is not worse; `gone_unmeasured` says it.
pub fn against_the_root_before(before: &str, after: &str, must_pass: &[String]) -> Vec<String> {
    let (was, is) = (outcomes(before), outcomes(after));
    let mut against = Vec::new();
    let of_the_part = |test: &str| must_pass.iter().any(|m| test.split(' ').nth(1) == Some(m));
    for (test, was) in &was {
        let now = is.get(test).map_or("not there", String::as_str);
        let worse = match now {
            "pass" => false,
            "fail" => was != "fail",
            "not there" => was == "pass" || was == "fail",
            _ => was == "pass",
        };
        if worse && !of_the_part(test) {
            against.push(format!("{test}: {now}, where the root before has {was}"));
        }
    }
    for (test, now) in &is {
        if !was.contains_key(test) && now == "fail" && !of_the_part(test) {
            against.push(format!("{test}: fail, a test the root before has not"));
        }
    }
    for name in must_pass {
        let found: Vec<(&String, &String)> = is
            .iter()
            .filter(|(test, _)| test.split(' ').nth(1) == Some(name))
            .collect();
        if found.is_empty() {
            against.push(format!(
                "{name}: not there, the added part's check must pass"
            ));
        }
        for (test, now) in found {
            if now != "pass" {
                against.push(format!("{test}: {now}, the added part's check must pass"));
            }
        }
    }
    against
}

/// The line that says which tests of the proven root's report are gone and were not measured there, `component test`
/// each; none where every one is still there. No test goes quietly.
pub fn gone_unmeasured(before: &str, after: &str) -> Option<String> {
    let is = outcomes(after);
    let gone: Vec<String> = outcomes(before)
        .into_iter()
        .filter(|(test, was)| !is.contains_key(test) && !matches!(was.as_str(), "pass" | "fail"))
        .map(|(test, _)| test)
        .collect();
    (!gone.is_empty()).then(|| {
        format!(
            "no longer there, was not measured before: {}",
            gone.join(", ")
        )
    })
}

/// The runs kept under `root`, one folder each.
pub fn kept(root: &Path) -> Result<Vec<Run>, String> {
    let at = |path: &Path, why: std::io::Error| format!("{}: {why}", path.display());
    let mut runs = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| at(root, e))? {
        let folder = entry.map_err(|e| at(root, e))?.path();
        if !folder.is_dir() {
            continue;
        }
        let read = |file: &str| {
            let path = folder.join(file);
            match std::fs::read(&path) {
                Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                Err(e) => Err(at(&path, e)),
            }
        };
        runs.push(Run {
            name: folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            declared: read(DECLARED)?,
            outcome: read("outcome.txt")?,
            health: read("health.txt")?,
            root: read("root.txt")?,
            held: read("held.txt")?,
            health_end: read("health-end.txt")?,
        });
    }
    Ok(runs)
}

/// The step of `procedures/compare-starts.rs`: the declared root's last three starts agree and, where it is a
/// candidate, each of their reports is held against the proven root's.
pub fn the_last_three_starts_agree() -> Result<(), String> {
    let facts = crate::root_start_rig::root_facts();
    let root = facts.root_sha256;
    let folder = crate::reach::declared_path("~/.local/share/devlab/xiaomi-surya")?
        .join("start-root-from-memory");
    let runs = kept(&folder)?;
    let of = |sha256: &str| {
        judge(&runs, sha256, facts.hold).map_err(|against| {
            format!(
                "the starts do not agree: root.tar.gz {sha256}\n{}",
                against.join("\n")
            )
        })
    };
    let starts = of(&root)?;
    println!(
        "the three starts agree: root.tar.gz {root}, starts {}: each ended on (a), every test as in {}",
        starts.join(", "),
        starts[0]
    );
    let Some(before) = crate::root_start_rig::declared_root().before else {
        return Ok(());
    };
    let proven = of(&before.root_sha256)?;
    let report = |name: &String| runs.iter().find(|r| &r.name == name);
    let base = report(&proven[0]).ok_or("the proven root's run is gone")?;
    let mut against = Vec::new();
    let mut gone = std::collections::BTreeSet::new();
    for run in starts.iter().filter_map(report) {
        let ends = [
            ("health.txt", &run.health),
            ("health-end.txt", &run.health_end),
        ];
        for (file, after) in ends.into_iter().filter(|(_, r)| !r.is_empty()) {
            gone.extend(gone_unmeasured(&base.health, after));
            against.extend(
                against_the_root_before(&base.health, after, &before.must_pass)
                    .into_iter()
                    .chain(not_said(after, &before.says))
                    .map(|why| format!("{}: {file}: {why}", run.name)),
            );
        }
    }
    for line in &gone {
        println!("{line}");
    }
    if against.is_empty() {
        println!(
            "no worse than root.tar.gz {} (start {}), every report says what it was written on as declared, and the \
             added part's checks pass: {}",
            before.root_sha256,
            base.name,
            before.must_pass.join(" ")
        );
        Ok(())
    } else {
        Err(format!(
            "the candidate is refused against root.tar.gz {}\n{}",
            before.root_sha256,
            against.join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // two lines in the shape lpoco-health writes (lab-tools health/src/main.rs: component, test, outcome, detail)
    const REPORT: &str = "{\"component\":\"kernel\",\"test\":\"linux-runs\",\"outcome\":\"pass\",\"detail\":\"up 120 s\"}\n\
        Sat lpoco-health: 2 tests\n\
        {\"component\":\"storage\",\"test\":\"storage-untouched\",\"outcome\":\"pass\",\"detail\":\"d\"}\n";

    // the root's answers of run 20261223-210618, its command line the one device.toml [boot] declares
    const ROOT_TXT: &str = include_str!("../tests/fixtures/proof/root-210618.txt");
    // the health reports of tonight's two runs, as the phone wrote them
    const WITH_TIMER: &str = include_str!(
        "../../../research/surya-bare-root-first-boot/2026-12-23-root-timer/health.txt"
    );
    const WITHOUT_TIMER: &str = include_str!(
        "../../../research/surya-bare-root-first-boot/2026-12-23-root-from-memory/health.txt"
    );

    fn run(name: &str, letter: &str, health: &str) -> Run {
        Run {
            name: name.into(),
            declared: "image i\nroot abc\nset s\nkernel k\n".into(),
            outcome: format!("x\nOUTCOME ({letter}): words\n"),
            health: health.into(),
            root: ROOT_TXT.into(),
            held: String::new(),
            health_end: String::new(),
        }
    }

    fn held(run: Run, end: &str) -> Run {
        Run {
            held: "held 3600 s, uptime 3700 s\n".into(),
            health_end: end.into(),
            ..run
        }
    }

    #[test]
    fn tonights_reports_agree_with_themselves_and_the_one_without_the_timer_is_named() {
        let of = |third: &str| {
            [
                run("2026-12-24", "a", WITH_TIMER),
                held(run("2026-12-24-2", "a", WITH_TIMER), WITH_TIMER),
                run("2026-12-24-3", "a", third),
            ]
        };
        assert!(judge(&of(WITH_TIMER), "abc", 3600).is_ok());
        let against = judge(&of(WITHOUT_TIMER), "abc", 3600).unwrap_err();
        assert!(
            against.iter().any(|l| l.contains(
                "2026-12-24-3: health.txt: kernel clock-measured: not there, where 2026-12-24 has pass"
            )),
            "{against:?}"
        );
    }

    #[test]
    fn what_the_hour_broke_what_another_thing_given_and_a_bad_root_answer_are_named() {
        let broken = REPORT.replace(
            "\"linux-runs\",\"outcome\":\"pass\"",
            "\"linux-runs\",\"outcome\":\"fail\"",
        );
        let three = |second: Run, third: Run| [run("2026-12-24", "a", REPORT), second, third];
        let hour = || held(run("2026-12-24-2", "a", REPORT), REPORT);
        let plain = || run("2026-12-24-3", "a", REPORT);
        let against = |runs: [Run; 3]| judge(&runs, "abc", 3600).unwrap_err().join("\n");
        assert!(against(three(held(hour(), &broken), plain()))
            .contains("health-end.txt: kernel linux-runs: fail"));
        let other = Run {
            declared: "image j\nroot abc\n".into(),
            ..plain()
        };
        assert!(against(three(hour(), other)).contains("2026-12-24-3: declared.txt"));
        let swapping = Run {
            root: ROOT_TXT.replace("@swaps=0", "@swaps=1"),
            ..plain()
        };
        assert!(against(three(hour(), swapping)).contains("2026-12-24-3: root.txt: swaps: 1"));
        assert!(
            against(three(run("2026-12-24-2", "a", REPORT), plain())).contains("held for the hour")
        );
        // a hold that did not reach its end is no hour
        let short = Run {
            held: "@up=40\nheld 600 s, uptime 700 s\n".into(),
            ..hour()
        };
        assert!(against(three(short, plain())).contains("held for the hour"));
    }

    #[test]
    fn three_starts_alike_prove_the_root_and_their_times_do_not_count() {
        let later = REPORT.replace("up 120 s", "up 121 s");
        let runs = [
            run("2026-12-24-10", "a", &later),
            held(run("2026-12-24", "a", REPORT), REPORT),
            run("2026-12-24-2", "a", REPORT),
            // nothing was started: it breaks no row
            run("2026-12-24-3", "g", ""),
            // another root's start is not this one's
            Run {
                declared: "root def\n".into(),
                ..run("2026-12-25", "n", REPORT)
            },
        ];
        assert_eq!(
            judge(&runs, "abc", 3600),
            Ok(vec![
                "2026-12-24".into(),
                "2026-12-24-2".into(),
                "2026-12-24-10".into()
            ])
        );
    }

    #[test]
    fn too_few_a_bad_end_a_missing_report_and_a_changed_test_are_each_said() {
        let good = || run("2026-12-24", "a", REPORT);
        let two = [good(), run("2026-12-24-2", "a", REPORT)];
        assert!(judge(&two, "abc", 3600).unwrap_err()[0].contains("2 starts"));
        let failed = REPORT.replace(
            "\"storage-untouched\",\"outcome\":\"pass\"",
            "\"storage-untouched\",\"outcome\":\"fail\"",
        );
        let short = REPORT.lines().next().unwrap();
        for (third, word) in [
            (run("2026-12-24-3", "n", REPORT), "ended on (n)"),
            (run("2026-12-24-3", "a", ""), "no health report"),
            (
                run("2026-12-24-3", "a", &failed),
                "storage storage-untouched: fail, where 2026-12-24 has pass",
            ),
            (run("2026-12-24-3", "a", short), "not there"),
        ] {
            let runs = [good(), run("2026-12-24-2", "a", REPORT), third];
            let against = judge(&runs, "abc", 3600).unwrap_err();
            assert!(
                against.iter().any(|l| l.contains(word)),
                "{word}: {against:?}"
            );
        }
        // a bad start between breaks the row, though three good ones are kept
        let broken = [
            good(),
            run("2026-12-24-2", "n", REPORT),
            run("2026-12-24-3", "a", REPORT),
            run("2026-12-24-4", "a", REPORT),
        ];
        assert!(judge(&broken, "abc", 3600).is_err());
    }

    /// The line the phone wrote of the part's check on proven/1 (health.txt of run 2026-12-23-2), and the line its
    /// check writes where it passes (lab-tools health/suite/checks/base/81-console-readable.sh).
    fn console(outcome: &str) -> String {
        format!("{{\"component\":\"display-panel\",\"test\":\"console-readable\",\"outcome\":\"{outcome}\"}}\n")
    }

    #[test]
    fn the_next_root_has_nothing_worse_and_its_parts_check_passes() {
        let before = WITH_TIMER.to_string();
        let added = ["console-readable".to_string()];
        assert_eq!(
            against_the_root_before(&before, &(before.clone() + &console("pass")), &added),
            Vec::<String>::new()
        );
        assert_eq!(
            against_the_root_before(&before, &before, &added),
            ["display-panel console-readable: skip, the added part's check must pass"]
        );
        let worse = (before.clone() + &console("pass")).replace(
            "\"outcome\":\"pass\",\"run\":\"20261223-210618\",\"shell\":\"none\",\"test\":\"boot-warnings\"",
            "\"outcome\":\"fail\",\"run\":\"20261223-210618\",\"shell\":\"none\",\"test\":\"boot-warnings\"",
        );
        assert_eq!(
            against_the_root_before(&before, &worse, &added),
            ["kernel boot-warnings: fail, where the root before has pass"]
        );
    }

    /// The lines the suite wrote of a root that names no signal processors and of one whose ADSP runs
    /// (lab-tools health/suite/checks/base/30-processors.sh): the first is gone in the second.
    #[test]
    fn a_gone_test_is_worse_only_if_it_was_measured_and_is_said_where_it_was_not() {
        let line = |test: &str, outcome: &str| {
            format!("{{\"component\":\"kernel\",\"test\":\"{test}\",\"outcome\":\"{outcome}\"}}\n")
        };
        let before = line("remoteprocs", "skip") + &line("linux-runs", "pass");
        let after = line("adsp-running", "pass") + &line("linux-runs", "pass");
        assert_eq!(
            against_the_root_before(&before, &after, &[]),
            Vec::<String>::new()
        );
        assert_eq!(
            gone_unmeasured(&before, &after).as_deref(),
            Some("no longer there, was not measured before: kernel remoteprocs")
        );
        assert_eq!(gone_unmeasured(&before, &before), None);
        // a test that passed or failed and is gone stays worse, and is not said as unmeasured
        for outcome in ["pass", "fail"] {
            let before = line("linux-runs", outcome);
            assert_eq!(
                against_the_root_before(&before, &after.replace("linux-runs", "x"), &[]),
                [format!(
                    "kernel linux-runs: not there, where the root before has {outcome}"
                )]
            );
            assert_eq!(gone_unmeasured(&before, &line("x", "pass")), None);
        }
    }

    #[test]
    fn a_candidate_is_named_beside_the_proven_root_and_does_not_replace_it() {
        let table = |text: &str| toml::from_str::<toml::Value>(text).unwrap();
        let proven = "set = \"~/root/aaa\"\nroot_sha256 = \"n\"\n";
        let only = declared(&table(proven)).unwrap();
        assert_eq!(
            (only.set.as_str(), only.root_sha256.as_str()),
            ("~/root/aaa", "n")
        );
        assert!(only.before.is_none());
        let both = format!(
            "{proven}candidate_set = \"~/root/bbb\"\ncandidate_root_sha256 = \"m\"\ncandidate_must_pass = \"console-readable\"\n{SAYS}"
        );
        let next = declared(&table(&both)).unwrap();
        assert_eq!(
            (next.set.as_str(), next.root_sha256.as_str()),
            ("~/root/bbb", "m")
        );
        let before = next.before.unwrap();
        assert_eq!(before.root_sha256, "n");
        assert_eq!(before.must_pass, ["console-readable"]);
        assert_eq!(before.says.kernel_build_id, "b");
        // one of the words its reports must say is missing: refused, never a check passed over
        let mute = both.replace("candidate_kernel_build_id = \"b\"\n", "");
        assert!(declared(&table(&mute))
            .unwrap_err()
            .contains("candidate_kernel_build_id"));
        // a candidate half said is refused, never taken for the proven root
        let half = format!("{proven}candidate_set = \"~/root/bbb\"\n");
        assert!(declared(&table(&half)).is_err());
    }

    const SAYS: &str = "candidate_composition_sha256 = \"c\"\ncandidate_packages_sha256 = \"p\"\n\
        candidate_kernel_release = \"r\"\ncandidate_kernel_version = \"v\"\ncandidate_kernel_build_id = \"b\"\n";

    // The report lpoco-health 0.67.2 itself wrote (the release's x86_64 runner, sum checked) of a made-up phone put
    // together from lab-tools' captured surya files (health/tests/fixtures/system): one made-up check, root in memory.
    const SAYS_ITS_SYSTEM: &str =
        include_str!("../tests/fixtures/proof/report-lpoco-health-0.67.2.jsonl");

    fn surya() -> Says {
        Says {
            composition_sha256: "fbb6430f6b310ed646f49041d035f08667dd537675b4def399ad924f79e4bfd5"
                .into(),
            packages_sha256: "1ab25d85251a7fc312b1fa9e0bd2ddf5d997963beb3556205b886bc986bb55d6"
                .into(),
            kernel_release: "7.1.0-sm7150-proven-3".into(),
            kernel_version: "#1 SMP PREEMPT 2026-12-25 00:00:00 UTC".into(),
            kernel_build_id: "674cfcaff8d2d390c7c2a691c3c1101f54ab8fd8".into(),
        }
    }

    #[test]
    fn a_report_says_the_set_the_kernel_and_a_root_in_memory_as_declared() {
        assert_eq!(not_said(SAYS_ITS_SYSTEM, &surya()), Vec::<String>::new());
        let other = Says {
            packages_sha256: "0".into(),
            ..surya()
        };
        assert!(not_said(SAYS_ITS_SYSTEM, &other)[0].starts_with("set_sums: "));
        let on_storage = SAYS_ITS_SYSTEM.replace(
            "{\"kind\":\"memory\"}",
            "{\"kind\":\"storage\",\"partition\":\"userdata\"}",
        );
        assert!(not_said(&on_storage, &surya())[0].starts_with("root: "));
        // a report of a root before lpoco-health said any of it
        let mute = not_said(WITH_TIMER, &surya());
        // four fields are not there and its kernel is another
        assert_eq!(mute.len(), 5, "{mute:?}");
    }

    /// The runner reads device.toml through lpoco-manifest before any step: a candidate it cannot read stops every
    /// start (seen in a virtual machine when the candidate was a table of its own).
    #[test]
    fn the_runner_reads_a_device_toml_that_names_a_candidate() {
        let device = include_str!("../../../device.toml");
        let header = "[procedures.surya-start-root-from-memory]\n";
        let with = if device.contains("\ncandidate_set = ") {
            device.to_string()
        } else {
            device.replace(
                header,
                &format!("{header}candidate_set = \"a\"\ncandidate_root_sha256 = \"b\"\ncandidate_must_pass = \"c\"\n{SAYS}"),
            )
        };
        lpoco_manifest::Manifest::parse(&with).expect("the manifest");
    }

    #[test]
    fn the_runs_folders_are_read_and_a_missing_file_is_empty() {
        let root = std::env::temp_dir().join(format!("surya-proof-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("2026-12-24")).unwrap();
        std::fs::write(root.join("2026-12-24/health.txt"), REPORT).unwrap();
        let runs = kept(&root).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            (runs[0].health.as_str(), runs[0].outcome.as_str()),
            (REPORT, "")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
