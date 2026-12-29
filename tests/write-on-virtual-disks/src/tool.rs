//! The write tool under test, lab-tools' `image-install`: what it is handed and how it is run. All of its interface
//! the harness knows is here:
//!
//! ```text
//! TOOL plan now --device device.toml --set set/image-set.json    -> set/install-write.toml
//! TOOL run now --plan set/install-write.toml --partition NAME    one partition a run
//! ```
//!
//! `device.toml` is a copy of the repository's with `[install.partition_write]` added (its shape as at lab-tools
//! commit 2b176dcd, unreviewed) and `back_on` replaced by `true`: the way back is not judged here. A `fastboot` on
//! the tool's PATH is a stand-in that writes nothing: it takes a start from memory as done (the harness has started
//! the writer), notes the file it was asked to start, and refuses and notes the rest.

use crate::cases::{Expect, PlanAs};
use crate::disk::{labelled_root, Files};
use crate::facts::{sha256_hex, Facts, WayBack};
use crate::layout::Lun;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use toml::{Table, Value};

/// The serial the tool is given: no phone has it.
const SERIAL: &str = "NO-PHONE-virtual-machine";
const NOTES: &str = "SURYA_WRITE_VM_NOTES";
/// The stand-in's note of what it refused.
pub const ASKED: &str = "fastboot-asked.txt";
/// The stand-in's note of the files it was asked to start from memory.
pub const BOOTED: &str = "fastboot-booted.txt";
/// The port the images are streamed to (`[install.partition_write] port`).
pub const SEND_PORT: u16 = 9001;
/// The writer's lease, by the name `[install.lease]` gives it; the set's image has that name.
const LEASE: &str = "surya-root";

/// What the tool is handed.
pub struct Given {
    pub device: PathBuf,
    pub set: PathBuf,
}

impl Given {
    /// Where the tool's `plan` leaves the plan of writes.
    pub fn plan(&self) -> PathBuf {
        self.set.with_file_name("install-write.toml")
    }
}

/// How long the tool waits: surya's own, or short ones so that a machine that stands still makes an answer late.
struct Waits {
    send: i64,
    stall: i64,
    line: i64,
}

fn waits(expect: Expect) -> Waits {
    match expect {
        Expect::LateAnswer(_) => Waits {
            send: 60,
            stall: 10,
            line: 20,
        },
        _ => Waits {
            send: 300,
            stall: 60,
            line: 300,
        },
    }
}

fn table(pairs: Vec<(&str, Value)>) -> Value {
    Value::Table(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn text(value: impl Into<String>) -> Value {
    Value::String(value.into())
}

fn path_text(path: &Path) -> Value {
    text(path.display().to_string())
}

/// The size the phone's table gives a partition: what is declared, whatever the case made of the disk.
fn size(layout: &[Lun], name: &str) -> Result<i64, String> {
    layout
        .iter()
        .flat_map(|lun| &lun.parts)
        .find(|p| p.name == name)
        .and_then(|p| i64::try_from(p.bytes).ok())
        .ok_or_else(|| format!("the layout holds no {name}"))
}

fn image_partition(write: &str, label: &str, bytes: i64) -> Value {
    let mut pairs = vec![
        ("write", text(write)),
        ("partlabel", text(label)),
        ("size", Value::Integer(bytes)),
    ];
    if write == "rootfs" {
        pairs.push(("discard", Value::Boolean(true)));
        pairs.push(("ext4_label", text(crate::states::LABEL)));
    }
    table(pairs)
}

/// The copy of device.toml the case's tool reads.
pub fn declaration(
    facts: &Facts,
    layout: &[Lun],
    as_: PlanAs,
    expect: Expect,
    handed: &Handed,
) -> Result<String, String> {
    let mut device: Table =
        toml::from_str(&facts.declaration).map_err(|e| format!("device.toml: {e}"))?;
    let install = device
        .get_mut("install")
        .and_then(Value::as_table_mut)
        .ok_or("device.toml has no [install]")?;
    install
        .get_mut("way_back")
        .and_then(Value::as_table_mut)
        .ok_or("device.toml has no [install.way_back]")?
        .insert("back_on".into(), Value::Array(vec![text("true")]));
    if let Some(address) = handed.address {
        install
            .get_mut("connection")
            .and_then(Value::as_table_mut)
            .ok_or("device.toml has no [install.connection]")?
            .insert("address".into(), text(address));
    }

    let mut way_back: Vec<WayBack> = facts.way_back.clone();
    // a case that changes what is written changes the way back with it, so that only what it tries stands against
    // the plan
    match as_ {
        PlanAs::NoWayBack => {
            if let Some(first) = way_back.first_mut() {
                first.file = handed.dir.join("way-back-not-there.img");
            }
        }
        PlanAs::NotAllowed => {
            for entry in way_back.iter_mut().filter(|w| w.partlabel == "userdata") {
                entry.partlabel = "super";
            }
        }
        PlanAs::ThirdPartition => {
            if let Some(first) = way_back.first().cloned() {
                way_back.push(WayBack {
                    partlabel: "dtbo",
                    ..first
                });
            }
        }
        _ => {}
    }
    let (userdata_label, userdata_size) = match as_ {
        PlanAs::NodeName => ("/dev/sda2", size(layout, "userdata")?),
        // that partition's own size, so that only the allow-list stands against it
        PlanAs::NotAllowed => ("super", size(layout, "super")?),
        _ => ("userdata", size(layout, "userdata")?),
    };
    let mut partitions = vec![
        image_partition("boot", "boot", size(layout, "boot")?),
        image_partition("rootfs", userdata_label, userdata_size),
    ];
    if as_ == PlanAs::ThirdPartition {
        partitions.push(image_partition("root", "dtbo", size(layout, "dtbo")?));
    }
    let waits = waits(expect);
    let write = table(vec![
        ("allow", Value::Array(vec![text("boot"), text("userdata")])),
        ("port", Value::Integer(SEND_PORT.into())),
        ("send_wait", Value::Integer(waits.send)),
        ("stall_wait", Value::Integer(waits.stall)),
        ("wait", Value::Integer(waits.line)),
        ("ready_log", text("lpoco-lease-petter: GUARDED: ")),
        (
            "way_back_files",
            Value::Array(
                way_back
                    .iter()
                    .map(|w| {
                        let mut entry =
                            vec![("file", path_text(&w.file)), ("sha256", text(&w.sha256))];
                        if handed.names_way_back_partitions {
                            entry.push(("partlabel", text(w.partlabel)));
                        }
                        table(entry)
                    })
                    .collect(),
            ),
        ),
        (
            "writer",
            table(vec![
                ("file", path_text(&facts.writer_image)),
                ("sha256", text(&facts.writer_sha256)),
                ("lease", text(LEASE)),
            ]),
        ),
        ("partition", Value::Array(partitions)),
    ]);
    install.insert("partition_write".into(), write);
    toml::to_string(&device).map_err(|e| format!("the copy of device.toml: {e}"))
}

/// The set of the case's images, beside which the plans are made: `rootfs` for userdata, `boot` (never the writer's
/// own, but where the case says so) and the `root` archive the tool's other plan asks for.
fn image_set(dir: &Path, facts: &Facts, files: &Files, as_: PlanAs) -> Result<PathBuf, String> {
    let set = dir.join("set");
    let io = |e: std::io::Error| format!("{}: {e}", set.display());
    std::fs::create_dir_all(&set).map_err(io)?;
    let rootfs = match as_ {
        PlanAs::OtherLabel => labelled_root(dir, "other", 32)?,
        _ => files.root.clone(),
    };
    let boot = match as_ {
        PlanAs::WriterAsBoot => facts.writer_image.clone(),
        _ => files.boot.clone(),
    };
    std::fs::copy(&rootfs, set.join("rootfs.img")).map_err(io)?;
    std::fs::copy(&boot, set.join("boot.img")).map_err(io)?;
    match as_ {
        PlanAs::EmptyBoot => std::fs::write(set.join("boot.img"), b"").map_err(io)?,
        PlanAs::NotAndroidBoot => {
            let mut bytes = files.boot_bytes.clone();
            bytes[..8].copy_from_slice(b"ANDR0ID!");
            std::fs::write(set.join("boot.img"), bytes).map_err(io)?;
        }
        _ => {}
    }
    std::fs::write(
        set.join("root.tar.gz"),
        b"a stand-in for the root's archive",
    )
    .map_err(io)?;
    let entry = |name: &str, file: &str, format: &str| -> Result<serde_json::Value, String> {
        let bytes = std::fs::read(set.join(file)).map_err(io)?;
        Ok(serde_json::json!({
            "name": name, "filename": file, "format": format,
            "size": bytes.len(), "sha256": sha256_hex(&bytes),
        }))
    };
    let described = serde_json::json!({
        "version": 2,
        "compatible": "xiaomi-surya",
        "arch": "aarch64",
        "image": LEASE,
        "made_by": "osfact",
        "may_not_be_passed_on": [],
        "files": [
            entry("rootfs", "rootfs.img", "ext4")?,
            entry("boot", "boot.img", "android-bootimg")?,
            entry("root", "root.tar.gz", "tar+gzip")?,
        ],
    });
    let file = set.join("image-set.json");
    std::fs::write(&file, described.to_string()).map_err(io)?;
    Ok(file)
}

/// What a case changes of what the tool is handed, beside `PlanAs`.
pub struct Handed<'a> {
    /// the case's folder
    pub dir: &'a Path,
    /// the address the tool is told in place of the writer's own, for a relay between them
    pub address: Option<&'a str>,
    /// whether the tool takes a way back file's partition (`names_way_back_partitions`)
    pub names_way_back_partitions: bool,
}

/// Whether the tool's own schema has a partition on each way back file: a later shape of the declaration, which an
/// earlier tool refuses.
pub fn names_way_back_partitions(tool: &Path) -> bool {
    Command::new(tool)
        .args(["schema", "--kind", "install"])
        .output()
        .ok()
        .and_then(|said| serde_json::from_slice::<serde_json::Value>(&said.stdout).ok())
        .is_some_and(|schema| {
            ["definitions", "$defs"].iter().any(|at| {
                schema[at]["InstallWayBackFile"]["properties"]
                    .get("partlabel")
                    .is_some()
            })
        })
}

/// Write what the tool is handed into the case's folder.
pub fn give(
    facts: &Facts,
    layout: &[Lun],
    files: &Files,
    as_: PlanAs,
    expect: Expect,
    handed: &Handed,
) -> Result<Given, String> {
    let device = handed.dir.join("device.toml");
    std::fs::write(&device, declaration(facts, layout, as_, expect, handed)?)
        .map_err(|e| format!("{}: {e}", device.display()))?;
    Ok(Given {
        device,
        set: image_set(handed.dir, facts, files, as_)?,
    })
}

/// The tool in the current folder, its words into `log`; `itself` is the harness's program.
fn command(tool: &Path, itself: &Path, dir: &Path, log: &str) -> Result<Command, String> {
    let io = |e: std::io::Error| format!("the tool's start: {e}");
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).map_err(io)?;
    let fastboot = bin.join("fastboot");
    if !fastboot.exists() {
        std::os::unix::fs::symlink(itself, &fastboot).map_err(io)?;
    }
    let log = File::create(dir.join(log)).map_err(io)?;
    let mut command = Command::new(tool);
    command
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", dir)
        .env("XIAOMI_SURYA_SERIAL", SERIAL)
        .env(NOTES, dir)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(io)?)
        .stderr(log);
    Ok(command)
}

/// What the tool said into that log of the folder.
pub fn said(dir: &Path, log: &str) -> String {
    std::fs::read(dir.join(log))
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

/// Its `plan`, to its end: whether it made a plan of writes, and its words.
pub fn plan(
    tool: &Path,
    itself: &Path,
    dir: &Path,
    given: &Given,
) -> Result<(bool, String), String> {
    let status = command(tool, itself, dir, "plan.log")?
        .args(["plan", "now", "--device"])
        .arg(&given.device)
        .arg("--set")
        .arg(&given.set)
        .status()
        .map_err(|e| format!("{}: {e}", tool.display()))?;
    Ok((
        status.success() && given.plan().is_file(),
        said(dir, "plan.log"),
    ))
}

/// The log of the run of a partition.
pub fn run_log(partition: &str) -> String {
    format!("run-{partition}.log")
}

/// Start its run of one partition.
pub fn start(
    tool: &Path,
    itself: &Path,
    dir: &Path,
    given: &Given,
    partition: &str,
) -> Result<Child, String> {
    command(tool, itself, dir, &run_log(partition))?
        .args(["run", "now", "--plan"])
        .arg(given.plan())
        .args(["--partition", partition])
        .spawn()
        .map_err(|e| format!("{}: {e}", tool.display()))
}

/// Whether this program was started under the name of the stand-in.
pub fn called_as_fastboot() -> bool {
    std::env::args_os()
        .next()
        .is_some_and(|name| Path::new(&name).file_name() == Some("fastboot".as_ref()))
}

fn note(file: &str, line: &str) {
    if let Some(dir) = std::env::var_os(NOTES) {
        if let Ok(mut note) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(Path::new(&dir).join(file))
        {
            let _ = writeln!(note, "{line}");
        }
    }
}

/// The stand-in: it answers who the phone is and takes a start from memory as done. Anything else it refuses and
/// notes. It can write nothing but its notes.
pub fn stand_in_fastboot() -> ExitCode {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|w| w == "-s") {
        words.drain(..words.len().min(2));
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["getvar", "product"] => eprintln!("product: surya\nFinished."),
        ["getvar", "serialno"] => eprintln!("serialno: {SERIAL}\nFinished."),
        // image-install asks these two before a run of a plan ([install.battery]); surya's bootloader said `yes` and
        // 4300 mV in a start run's log, the voltage day-before.rs answers too
        ["getvar", "battery-soc-ok"] => eprintln!("battery-soc-ok: yes\nFinished."),
        ["getvar", "battery-voltage"] => eprintln!("battery-voltage: 4300\nFinished."),
        ["devices"] => println!("{SERIAL}\tfastboot"),
        ["boot", file] => {
            note(BOOTED, file);
            eprintln!("OKAY\nFinished.");
        }
        ["reboot"] => eprintln!("OKAY\nFinished."),
        _ => {
            note(ASKED, &words.join(" "));
            eprintln!("this fastboot is a stand-in and does no such thing");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
