//! The invocation surface, declared once with argenv.

use argenv_resolve::*;
use std::path::PathBuf;
use write_vm::cases::{Case, CASES};
use write_vm::starts::{Start, STARTS};

contract! {
    COMMAND: String = Input {
        key: "command",
        ty: Type::String,
        arg: Some(Arg::positional(0)),
        summary: "run: every case of the write, each in a world of its own. starts: D started from storage (--rootfs; src/starts.rs). one, start-one: one of them, in this world.",
        ..Input::EMPTY
    };

    TOOL: String = Input {
        key: "tool",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("tool") }),
        summary: "The write tool under test. None: the cases that need it say \"not run: no tool\".",
        ..Input::EMPTY
    };

    ROOTFS: String = Input {
        key: "rootfs",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("rootfs") }),
        summary: "The root filesystem image written to userdata, label debian (a pack's rootfs.img); none: a made-up one of 32 MiB.",
        ..Input::EMPTY
    };

    PETTER: String = Input {
        key: "petter",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("petter") }),
        summary: "An arm64 lpoco-lease-petter laid over the images' own, in the harness's copies of them alone.",
        ..Input::EMPTY
    };

    FINDER: String = Input {
        key: "finder",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("finder") }),
        summary: "An arm64 lpoco-root-finder laid over D's own, in the harness's copy of it alone.",
        ..Input::EMPTY
    };

    CASE: String = Input {
        key: "case",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("case") }),
        summary: "This case alone.",
        ..Input::EMPTY
    };

    WORK: String = Input {
        key: "work",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("work") }),
        summary: "Where each case's folder is made (default ~/.cache/surya-write-on-virtual-disks); the disks are removed after a case.",
        ..Input::EMPTY
    };

    WATCHED: String = Input {
        key: "watched",
        ty: Type::String,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("watched") }),
        summary: "starts: how long each start is watched, instead of its own time (a good root past the petter's window: 900).",
        ..Input::EMPTY
    };

    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        arg: Some(Arg { short: Some('h'), ..Arg::long("help") }),
        summary: "Print this usage and stop.",
        ..Input::EMPTY
    };
}

/// What one line of arguments asks.
pub enum Line {
    /// every case, or the one named
    Run {
        cases: Vec<&'static Case>,
        rest: Rest,
    },
    One {
        case: &'static Case,
        rest: Rest,
    },
    /// D from storage, each start or the one named
    Starts {
        starts: Vec<&'static Start>,
        rest: Rest,
    },
    StartOne {
        start: &'static Start,
        rest: Rest,
    },
    Help,
}

fn start_named(name: &str) -> Result<&'static Start, String> {
    STARTS
        .iter()
        .find(|start| start.name == name)
        .ok_or_else(|| format!("no start {name}"))
}

pub struct Rest {
    pub tool: Option<PathBuf>,
    pub rootfs: Option<PathBuf>,
    pub watched: Option<u64>,
    pub petter: Option<PathBuf>,
    pub finder: Option<PathBuf>,
    pub work: PathBuf,
}

/// A file named on the line, as it is from anywhere.
fn file(path: Option<String>, what: &str) -> Result<Option<PathBuf>, String> {
    path.map(|path| std::fs::canonicalize(&path).map_err(|e| format!("{what} {path}: {e}")))
        .transpose()
}

fn named(name: &str) -> Result<&'static Case, String> {
    CASES
        .iter()
        .find(|case| case.name == name)
        .ok_or_else(|| format!("no case {name}"))
}

pub fn line() -> Result<Line, String> {
    let r = Contract::parse_and_lint(OnProblems::FailOnError);
    if Contract::HELP.get_from(&r).unwrap_or(false) {
        return Ok(Line::Help);
    }
    let work = match Contract::WORK.get_from(&r) {
        Some(work) => PathBuf::from(work),
        None => PathBuf::from(std::env::var_os("HOME").ok_or("HOME is not set")?)
            .join(".cache/surya-write-on-virtual-disks"),
    };
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let rest = Rest {
        tool: file(Contract::TOOL.get_from(&r), "--tool")?,
        rootfs: file(Contract::ROOTFS.get_from(&r), "--rootfs")?,
        watched: Contract::WATCHED
            .get_from(&r)
            .map(|s| {
                s.parse()
                    .map_err(|e| format!("--watched {s}: seconds: {e}"))
            })
            .transpose()?,
        petter: file(Contract::PETTER.get_from(&r), "--petter")?,
        finder: file(Contract::FINDER.get_from(&r), "--finder")?,
        work: work
            .canonicalize()
            .map_err(|e| format!("{}: {e}", work.display()))?,
    };
    let case = Contract::CASE.get_from(&r);
    match Contract::COMMAND.get_from(&r).as_deref() {
        Some("run") => Ok(Line::Run {
            cases: match case {
                Some(name) => vec![named(&name)?],
                None => CASES.iter().collect(),
            },
            rest,
        }),
        Some("one") => Ok(Line::One {
            case: named(&case.ok_or("one needs --case")?)?,
            rest,
        }),
        Some("starts") => Ok(Line::Starts {
            starts: match case {
                Some(name) => vec![start_named(&name)?],
                None => STARTS.iter().collect(),
            },
            rest,
        }),
        Some("start-one") => Ok(Line::StartOne {
            start: start_named(&case.ok_or("start-one needs --case")?)?,
            rest,
        }),
        _ => Err("say run or starts (--help)".into()),
    }
}

pub fn usage() -> String {
    let mut out = String::from(
        "Usage: surya-write-on-virtual-disks run [--tool FILE] [--rootfs FILE] [--petter FILE] [--finder FILE] [--case NAME]\n       [--work DIR]\n\nsurya's write of boot and userdata, tried on a virtual machine laid out as the phone. No phone is asked anything.\nExit: 0 every case passed, 1 a case failed, 3 a case was not run.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<16} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out.push_str("\nCases:\n");
    for case in CASES {
        out.push_str(&format!("  {:<26} {}\n", case.name, case.must_see));
    }
    out.push_str("\nStarts of D from storage (starts --rootfs FILE):\n");
    for start in STARTS {
        out.push_str(&format!("  {:<26} {}\n", start.name, start.why));
    }
    out
}
