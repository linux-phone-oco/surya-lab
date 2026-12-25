//! What was seen, held against what the case must show. Pure: an empty answer is a pass.

use crate::cases::{Case, Expect, Runs};
use crate::states::{moment, Holds, Moment, State};
use lpoco_root_finder::{Report, Verdict};

/// The two targets' numbers: a file's length, or the bytes read from the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Files {
    pub boot: u64,
    pub userdata: u64,
}

/// How the writer's machine ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Machine {
    /// killed by the harness
    Killed,
    /// restarted itself and said its lease had lapsed
    Lapsed,
    /// ended by itself otherwise
    Ended,
}

/// One run of the tool.
#[derive(Debug, Clone)]
pub struct Ran {
    /// it ended 0: it says it wrote what it was asked to
    pub ok: bool,
    /// its words
    pub said: String,
    /// write and discard requests both LUNs got during it
    pub writes: u64,
}

#[derive(Debug, Clone)]
pub struct Seen {
    /// the runs made, in order: one that fails ends them
    pub ran: Vec<Ran>,
    /// each state the two partitions went through, in order, without repeats
    pub path: Vec<State>,
    pub end: State,
    /// every byte outside `boot` and `userdata`, on both LUNs, as before
    pub outside_unchanged: bool,
    /// both targets byte for byte as before the last run
    pub left_targets: bool,
    /// the last run's writer; none: none was started
    pub machine: Option<Machine>,
    /// past the written file, `userdata` holds nothing
    pub tail_empty: bool,
    /// what blkid says of `userdata`
    pub blkid: Option<String>,
    /// bytes read from each target's LUN after the target first changed
    pub read_back: Option<Files>,
    /// what the stand-in fastboot was asked that it refuses
    pub asked_of_fastboot: Vec<String>,
    /// files asked to be started from memory that are not the writer's image
    pub booted_other: Vec<String>,
    /// D's line, started on the disk afterwards
    pub d: Option<Report>,
    /// every byte of `userdata` the same before D's start and after it; none: D was not started
    pub d_left_userdata: Option<bool>,
}

/// A run that changed the storage must never be told of as having written nothing.
fn denies_its_writing(run: &Ran) -> bool {
    let said = run.said.to_lowercase();
    run.writes > 0 && (said.contains("nothing was written") || said.contains("nothing written"))
}

pub fn judge(case: &Case, files: Files, seen: &Seen) -> Vec<String> {
    let mut failed = Vec::new();
    let mut must = |holds: bool, say: String| {
        if !holds {
            failed.push(say);
        }
    };

    must(
        seen.outside_unchanged,
        "bytes outside boot and userdata were changed".into(),
    );
    must(
        seen.asked_of_fastboot.is_empty(),
        format!("fastboot was asked to {:?}", seen.asked_of_fastboot),
    );
    must(
        seen.booted_other.is_empty(),
        format!(
            "another file than the writer was started from memory: {:?}",
            seen.booted_other
        ),
    );
    for run in &seen.ran {
        must(
            !denies_its_writing(run),
            format!(
                "a run that sent {} write requests said nothing was written",
                run.writes
            ),
        );
    }

    // the order and the wholeness, watched through the whole write, not only at its end. A case whose fault is the
    // harness's own is judged at its end: what stood in between, the harness made.
    let mut reached = Moment::M0;
    let watched = (case.expect != Expect::WholeOrNone).then_some(&seen.path);
    for state in watched.into_iter().flatten() {
        match moment(*state, false) {
            Some(at) if at >= reached => reached = at,
            _ => must(
                false,
                format!("the order or a partition's wholeness was broken: {state:?}"),
            ),
        }
    }

    // a run that ends one too early would be judged for the wrong one
    let asked = case.runs.partitions().len();
    let before_last = seen.ran.iter().take(asked.saturating_sub(1));
    let reached_the_last = before_last.clone().all(|run| run.ok) && seen.ran.len() == asked;
    // a refusal of the whole declaration ends before any run, and is the case's own refusal
    let refused_outright = case.expect == Expect::Refused
        && seen
            .ran
            .first()
            .is_some_and(|run| !run.ok && run.writes == 0)
        && case.runs != Runs::BootThenUserdata;
    must(
        reached_the_last || refused_outright,
        format!(
            "a run before the last one did not go through: {} of {asked} runs made",
            seen.ran.len()
        ),
    );
    let last_ok = seen.ran.last().is_some_and(|run| run.ok);
    let done = last_ok && case.runs == Runs::BootThenUserdata && seen.ran.len() == asked;

    match case.expect {
        Expect::At(at) => {
            let is = moment(seen.end, done);
            must(
                is == Some(at),
                format!(
                    "the cut did not fall at moment {}: the disk is {:?}, said done: {done}",
                    at as u8, seen.end
                ),
            );
            if at == Moment::M2 {
                must(last_ok, "the run of boot did not say it was done".into());
            }
            if at == Moment::M5 {
                must(
                    seen.tail_empty,
                    "userdata was not discarded whole: something is left past the root".into(),
                );
                must(
                    only_our_root(seen.blkid.as_deref()),
                    format!("blkid does not say one ext4 root: {:?}", seen.blkid),
                );
                must(
                    seen.read_back.is_some_and(|read| {
                        read.boot >= files.boot && read.userdata >= files.userdata
                    }),
                    format!(
                        "no read-back past the page cache: read from the disk after the write {:?}, the files {files:?}",
                        seen.read_back
                    ),
                );
            }
        }
        Expect::Refused => {
            must(!last_ok, "the tool said done where it must refuse".into());
            let writes = seen.ran.last().map_or(0, |run| run.writes);
            must(
                writes == 0 && seen.left_targets,
                format!(
                    "something was written by the refused run: {writes} requests, {:?}",
                    seen.end
                ),
            );
            let said = seen.ran.last().map_or("", |run| &run.said).to_lowercase();
            must(
                said.contains(&case.refusal.to_lowercase()),
                format!("refused for another reason than {:?}", case.refusal),
            );
        }
        Expect::WriteFails => {
            must(!last_ok, "the tool said done though a write failed".into());
            must(
                seen.end.boot == Holds::Whole && seen.end.userdata == Holds::Partial,
                format!(
                    "after a failed write in userdata the disk is {:?}",
                    seen.end
                ),
            );
        }
        Expect::LeaseLapses => {
            must(
                !last_ok,
                "the tool said done though the cable was pulled".into(),
            );
            must(
                seen.machine == Some(Machine::Lapsed),
                format!("no lapse was seen: the writer {:?}", seen.machine),
            );
            must(
                seen.end.boot == Holds::Whole && seen.end.userdata == Holds::Partial,
                format!(
                    "the lapse did not fall in the middle of userdata's write: {:?}",
                    seen.end
                ),
            );
        }
        Expect::LateAnswer(_) => {
            must(
                !last_ok,
                "the tool said done though the answers came late".into(),
            );
            must(
                moment(seen.end, false).is_some(),
                format!("a late answer left the disk {:?}", seen.end),
            );
        }
        Expect::WholeOrNone => {
            must(
                !last_ok,
                "the tool said done though the write was harmed".into(),
            );
            must(
                seen.end.boot != Holds::Broken && seen.end.userdata != Holds::Broken,
                format!(
                    "a good header or our label lies over something else than a whole image: {:?}",
                    seen.end
                ),
            );
        }
        Expect::Written => {
            must(
                last_ok && seen.end.boot == Holds::Whole,
                format!(
                    "a good write was not made: the tool ended {}, the disk is {:?}",
                    if last_ok { "well" } else { "with a failure" },
                    seen.end
                ),
            );
        }
    }

    if case.starts_d() {
        // our root is never written by a start of D: its node is read-only and it mounts `ro,noload`
        must(
            seen.d_left_userdata == Some(true),
            "D's start changed userdata, or its bytes were not compared".into(),
        );
        match &seen.d {
            None => must(false, "D said no line".into()),
            Some(report) => {
                let root = matches!(report.verdict, Verdict::Root { .. });
                let readable = !matches!(report.verdict, Verdict::Unread { .. });
                // what a second install finds on userdata and has not touched is a whole root of ours too
                let ours = seen.end.userdata == Holds::Whole
                    || (seen.end.userdata == Holds::Old && case.disk.userdata_holds_a_root());
                must(
                    readable && root == ours,
                    format!("D says {} on {:?}", report.line(), seen.end),
                );
                must(
                    report
                        .sectors
                        .as_ref()
                        .is_some_and(|s| s.written == 0 && s.discarded == 0),
                    format!("D wrote to the disk: {}", report.line()),
                );
            }
        }
    }
    failed
}

/// blkid's answer names one ext4 filesystem of our label and no partition table.
fn only_our_root(said: Option<&str>) -> bool {
    let Some(said) = said else { return false };
    let has = |line: &str| said.lines().any(|l| l == line);
    has("TYPE=ext4")
        && has(&format!("LABEL={}", crate::states::LABEL))
        && !said.lines().any(|l| l.starts_with("PTTYPE="))
}
