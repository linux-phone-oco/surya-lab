//! The real rig of `procedures/write-day.rs` and its steps: the day's folder, the writer W started from memory and
//! asked, D's wait answered, the written system asked through the lab's door. What is asked and judged is in
//! write_day.rs; values come from device.toml. The writes themselves are image-install's, run by the keeper between
//! these.

use crate::from_memory::{conditions, Facts, Rig};
use crate::from_memory_rig::{image_connection, lab_machine_is_ready, Bench, Image};
use crate::keep::{sha256_hex, Folder};
use crate::reach::{declared_path, run, Said};
use crate::root_start::{HEALTH_REPORT, HEALTH_STATUS};
use crate::speaks;
use crate::to_fastboot::bring_to_fastboot;
use crate::way_to_fastboot::Cable;
use crate::way_to_fastboot_rig::Port;
use crate::write_day::{self, Partition, Proof, Sum};

use crate::write_day_values::{find, Root, Values};
use lpoco_attended::dev;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// The baselines, one a day's folder, in write_runs beside `current`; the rest are files of a day's folder.
const BEFORE: &str = "sums-before-";
const CURRENT: &str = "current";
/// In a folder made for the way back.
const WAY_BACK: &str = "way-back";
const AFTER: &str = "sums-after.txt";
const COMPARED: &str = "sums-compare.txt";
const RECORD: &str = "record.txt";
const SET: &str = "image-set.json";
/// The declaration the day's write was planned from, device.toml and write.toml composed.
const PLANNED_FROM: &str = "device-write.toml";
/// image-install's plan of a write, in the folder, and the log it appends beside it. A way back's folder is planned
/// with `--put-back`, whose plan goes on where the battery's floor is not passed.
const PLAN_WRITE: &str = "install-write.toml";
const PLAN_PUT_BACK: &str = "install-write-put-back.toml";
const INSTALL_LOG: &str = "install.log";
const LOG_FROM: &str = "install-log-from";

/// The plan `--stage folder` or `folder-back` made in `day`.
fn plan_of(day: &Path) -> PathBuf {
    let name = if day.join(WAY_BACK).is_file() {
        PLAN_PUT_BACK
    } else {
        PLAN_WRITE
    };
    day.join(name)
}

/// The declaration as the lab's two files have it now.
fn declared_now() -> Result<String, String> {
    toml::to_string(&crate::write_declaration::of_the_lab()?).map_err(|e| e.to_string())
}

/// The plan of `day` is of what is declared `now`, or the writes it names are not what is declared.
fn planned_from(day: &Path, now: &str) -> Result<(), String> {
    let kept = day.join(PLANNED_FROM);
    let planned = std::fs::read_to_string(&kept).map_err(|e| format!("{}: {e}", kept.display()))?;
    (planned == now).then_some(()).ok_or_else(|| {
        "device.toml or write.toml changed since the plan was made: make the day's folder again (`--stage folder`)"
            .into()
    })
}

fn text(key: &str) -> String {
    dev(key).text()
}

fn secs(key: &str) -> u64 {
    u64::try_from(dev(key).int()).unwrap_or_else(|_| panic!("{key} is negative"))
}

/// What `pgrep` said of a running write: only "none found" lets a stage that restarts the writer go on.
fn no_write_is_running(found: &Said) -> Result<(), String> {
    match (found.ok, found.err.trim()) {
        (false, "") => Ok(()),
        (true, _) => Err(
            "image-install is still running: a restart now would cut its write. Let it end, or stop it first"
                .into(),
        ),
        (false, why) => Err(format!("whether image-install runs could not be asked: {why}")),
    }
}

fn file_bytes(file: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))
}

/// The bytes of `file`, which must have the sum `sha256` device.toml declares for it.
fn declared_bytes(file: &Path, sha256: &str) -> Result<Vec<u8>, String> {
    let bytes = file_bytes(file)?;
    (sha256_hex(&bytes) == sha256)
        .then_some(bytes)
        .ok_or_else(|| format!("{} has not the sum device.toml declares", file.display()))
}

/// The day's folder: the one `current` names, which `--stage folder` and `--stage back` write. Every stage after
/// works on it, so a run made again after a cut finds the same images.
pub fn current_day(root: &Path) -> Result<PathBuf, String> {
    let pointer = root.join(CURRENT);
    let name = std::fs::read_to_string(&pointer)
        .map_err(|e| format!("{}: {e}; `--stage folder` writes it", pointer.display()))?;
    let day = root.join(name.trim());
    day.join(SET)
        .is_file()
        .then_some(day.clone())
        .ok_or_else(|| format!("{}: no day's folder is there", day.display()))
}

fn make_current(root: &Path, day: &Path) -> Result<(), String> {
    let name = day
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("a day's folder has no name")?;
    let pointer = root.join(CURRENT);
    std::fs::write(&pointer, name).map_err(|e| format!("{}: {e}", pointer.display()))
}

/// The latest folder `--stage folder-back` made, which `--stage back` makes the current one.
fn latest_way_back(root: &Path) -> Result<PathBuf, String> {
    std::fs::read_dir(root)
        .map_err(|e| format!("{}: {e}", root.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join(SET).is_file() && p.join(WAY_BACK).is_file())
        .max()
        .ok_or_else(|| {
            format!(
                "{}: no way back's folder; `--stage folder-back` makes it",
                root.display()
            )
        })
}

/// The set's own sums, from its root.tar.gz: what a system started from it answers.
fn set_sums(folder: &Path) -> Result<speaks::SetSums, String> {
    let own = |file: &str| {
        let mut tar = Command::new("tar");
        tar.arg("-xzOf")
            .arg(folder.join("root.tar.gz"))
            .arg(format!("./usr/share/osfact/{file}"));
        run(tar, "").and_then(|s| s.ok.then_some(s.out).ok_or(s.err))
    };
    Ok(speaks::SetSums::of(&own("composition")?, &own("packages")?))
}

fn today() -> Result<String, String> {
    let mut date = Command::new("date");
    date.arg("+%F");
    Ok(run(date, "")?.out.trim().to_string())
}

/// The baseline of one write, named by its day's folder.
fn baseline_of(day: &Path) -> Result<PathBuf, String> {
    let (runs, name) = day
        .parent()
        .zip(day.file_name().and_then(|n| n.to_str()))
        .ok_or_else(|| format!("{}: not a day's folder", day.display()))?;
    Ok(runs.join(format!("{BEFORE}{name}.txt")))
}

fn no_baseline_yet(file: &Path) -> Result<(), String> {
    (!file.exists()).then_some(()).ok_or_else(|| {
        format!(
            "{} is there: a folder's baseline is not written over. A write cut after it goes on without a new one",
            file.display()
        )
    })
}

/// image-install appends to `install.log` beside the plan: a folder that has one was written from already.
fn no_write_yet(day: &Path) -> Result<(), String> {
    (!day.join(INSTALL_LOG).exists()).then_some(()).ok_or_else(|| {
        format!(
            "{}: a write has run from this folder, so no baseline is taken: a write that was cut goes on with the one there is",
            day.display()
        )
    })
}

/// How long `install.log` was when `--stage after` started, beside the run it is to judge; nothing before it.
fn log_mark(day: &Path) -> usize {
    std::fs::read_to_string(day.join(LOG_FROM))
        .ok()
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(0)
}

fn keep_log_mark(day: &Path) -> Result<(), String> {
    let length = std::fs::metadata(day.join(INSTALL_LOG)).map_or(0, |m| m.len());
    let mark = day.join(LOG_FROM);
    std::fs::write(&mark, length.to_string()).map_err(|e| format!("{}: {e}", mark.display()))
}

fn latest_baseline(write_runs: &Path) -> Result<PathBuf, String> {
    std::fs::read_dir(write_runs)
        .map_err(|e| format!("{}: {e}", write_runs.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(BEFORE) && n.ends_with(".txt"))
        })
        // without ".txt": "DATE-002" is after "DATE", though "DATE-002.txt" sorts before "DATE.txt"
        .max_by_key(|p| p.file_stem().map(ToOwned::to_owned))
        .ok_or_else(|| {
            format!(
                "{}: no baseline; `--stage before` writes it",
                write_runs.display()
            )
        })
}

/// The sums taken before a write, the latest: made once for a day's folder, never written over.
fn baseline_sums(write_runs: &Path) -> Result<Vec<Sum>, String> {
    let file = latest_baseline(write_runs)?;
    write_day::sums_read(
        &std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?,
    )
}

/// A private file of sums, mode 600; a baseline that is there already is never written over.
fn put_private(file: &Path, sums: &[Sum]) -> Result<(), String> {
    use std::os::unix::fs::OpenOptionsExt;
    let baseline = file
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with(BEFORE));
    // a comparison made again is made of new reads
    if !baseline && file.exists() {
        std::fs::remove_file(file).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)
        .and_then(|mut f| std::io::Write::write_all(&mut f, write_day::sums_text(sums).as_bytes()))
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The way home after a failure: the writer this run started is told the word, then surya is seen.
fn send_home(
    started: bool,
    tell: impl FnOnce(),
    see: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if started {
        tell();
    }
    see()
}

/// W started from memory, its lease the pushed root's own (`[install.lease.surya-root]`), as image-install keeps it.
fn bench(folder: &str) -> Bench {
    let mut bench = Bench::from_device(folder);
    let lease = |key: &str| secs(&format!("install.lease.surya-root.{key}"));
    let port = u16::try_from(secs("install.connection.shell_port")).expect("a port");
    let net = dev("procedures.surya-pack-small-image.net").int();
    let wait = u32::try_from(secs("install.connection.wait")).unwrap_or(u32::MAX);
    let w = |key: &str| format!("procedures.surya-start-root-from-memory.{key}");
    bench.facts.image = declared_path(&text(&w("image"))).expect("W's image");
    bench.facts.image_sha256 = Some(text(&w("image_sha256")));
    let seconds = |key: &str| u32::try_from(lease(key)).unwrap_or(u32::MAX);
    bench.image = Image::new(
        &bench.facts.serial,
        image_connection(net, port, wait),
        osfact::lease::Lease {
            path: text("install.lease.surya-root.path"),
            reach: seconds("reach"),
            period: seconds("period"),
            hard_limit: seconds("hard_limit"),
        },
    );
    bench
}

struct Run {
    bench: Bench,
    /// the day's folder; `--stage folder` makes a new one
    day: RefCell<Option<PathBuf>>,
    /// whether this run has headed its lines in the day's record
    headed: Cell<bool>,
    /// whether this run has started a writer: one it did not start is never told to restart on a failure
    started: Cell<bool>,
    /// `[health] gaps`
    gaps: Vec<String>,
    values: Values,
}

/// The steps of the entry file.
#[derive(Clone)]
pub struct Day(Rc<Run>);

impl Day {
    pub fn from_device() -> Day {
        let declared = crate::write_declaration::of_the_lab().unwrap_or_else(|why| panic!("{why}"));
        let values =
            Values::read(&mut |key| find(&declared, key)).unwrap_or_else(|why| panic!("{why}"));
        Day(Rc::new(Run {
            bench: bench("write-day"),
            day: RefCell::default(),
            headed: Cell::default(),
            started: Cell::default(),
            gaps: crate::health::declared_gaps().unwrap_or_else(|why| panic!("{why}")),
            values,
        }))
    }

    fn step(
        &self,
        f: impl FnOnce(&Run) -> Result<(), String> + 'static,
    ) -> impl FnOnce() -> Result<(), String> {
        let run = self.0.clone();
        move || f(&run)
    }

    pub fn the_images_are_the_declared_ones_and_a_new_folder_holds_them(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::make_folder)
    }

    pub fn image_install_makes_its_plan_from_the_folder(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::plan)
    }

    pub fn the_lab_machine_and_the_writer_are_ready(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::ready)
    }

    pub fn surya_is_brought_to_fastboot_and_the_writer_started(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::start_writer)
    }

    pub fn every_other_partition_is_summed_before_the_first_write(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::before)
    }

    /// The way home of a stage run beside a write: a writer it started is told the word, D is answered at its wait,
    /// and surya is seen in fastboot. A writer it did not start is image-install's, and is left alone.
    pub fn surya_is_sent_home_beside_a_write(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| {
            send_home(
                run.started.get(),
                // nothing is waited for ahead of D, which waits less long than a writer takes to come up
                || run.leave(true),
                || run.keep_out_of_the_root(false, run.values.word_wait),
            )
        })
    }

    /// Beside a write: D is waited for, however long image-install holds the writer, and told `bootloader`.
    pub fn d_is_waited_for_and_answered_beside_the_write(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| {
            // a run of the tool that adds nothing to the log after this is no write of this one
            keep_log_mark(&run.day()?)?;
            run.keep_out_of_the_root(true, run.values.word_wait)
        })
    }

    pub fn the_partitions_that_must_stay_are_compared(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::compare)
    }

    /// The way home of a reading stage that failed: a writer it started is told the word, then surya is seen in
    /// fastboot, or a hand is asked for.
    pub fn surya_is_sent_home_after_a_reading(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| {
            send_home(
                run.started.get(),
                || run.tell_a_writer_that_may_still_be_coming_up(),
                || run.surya_is_in_fastboot_again(),
            )
        })
    }

    /// From the written system, or our root on storage, to fastboot: the way there before the way back is written.
    pub fn surya_is_brought_to_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| {
            let mut tale = Default::default();
            let facts = run.facts_of_the_running_system();
            bring_to_fastboot(&run.bench, &facts, &mut tale).map_err(|e| e.why)?;
            run.record("surya is in fastboot")
        })
    }

    /// A writer left running, image-install gone, is told to restart to fastboot, ahead of its plain restart.
    pub fn a_writer_left_running_is_told_to_restart_to_fastboot(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::leave_a_writer_left_running)
    }

    pub fn the_written_system_is_restarted_once_and_asked_again(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::reboot)
    }

    pub fn the_partitions_are_compared_and_the_written_one_proven(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::after)
    }

    pub fn the_system_on_storage_is_asked(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::health)
    }

    pub fn a_new_folder_holds_the_root_userdata_has_now(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::make_way_back_folder)
    }

    pub fn the_way_back_s_folder_is_made_the_current_one(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::back)
    }
}

impl Run {
    fn day(&self) -> Result<PathBuf, String> {
        if let Some(day) = self.day.borrow().clone() {
            return Ok(day);
        }
        let found = current_day(&self.values.write_runs)?;
        self.day.replace(Some(found.clone()));
        println!("  the day's folder: {}", found.display());
        Ok(found)
    }

    /// One line of the day's record: a verdict, never a sum. A run's first line is headed by its stage and time, so
    /// that runs are told apart.
    fn record(&self, line: &str) -> Result<(), String> {
        if !self.headed.replace(true) {
            let mut date = Command::new("date");
            date.arg("-Is");
            let at = run(date, "")?.out.trim().to_string();
            let stage = lpoco_attended::prelude::stage().unwrap_or_default();
            self.append(&format!("== {stage} {at}"))?;
        }
        println!("  {line}");
        self.append(line)
    }

    fn append(&self, line: &str) -> Result<(), String> {
        let day = self.day()?;
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(day.join(RECORD))
            .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{line}\n").as_bytes()))
            .map_err(|e| format!("{}: {e}", day.join(RECORD).display()))
    }

    /// A new folder with `root`'s set and D in it, its sums checked first.
    fn new_folder(&self, root: &Root) -> Result<PathBuf, String> {
        let v = &self.values;
        declared_bytes(&root.set.join("rootfs.img"), &root.rootfs_sha256)?;
        declared_bytes(&root.set.join("root.tar.gz"), &root.root_tar_sha256)?;
        let d = declared_bytes(&v.d_image.file, &v.d_image.sha256)?;
        let day = Folder::new_in(&v.write_runs, &today()?)?
            .path()
            .to_path_buf();
        crate::default_set::put(&root.set, &d, &day)?;
        println!("  the day's folder: {}", day.display());
        self.day.replace(Some(day.clone()));
        Ok(day)
    }

    /// The folder of the write: the proven root's, and the current one from here on.
    fn make_folder(&self) -> Result<(), String> {
        let day = self.new_folder(&self.values.proven)?;
        make_current(&self.values.write_runs, &day)
    }

    /// The folder of the way back, made and planned before the write: the root `userdata` holds now. It is not the
    /// current one until `--stage back`.
    fn make_way_back_folder(&self) -> Result<(), String> {
        let day = self.new_folder(&self.values.on_userdata)?;
        std::fs::write(day.join(WAY_BACK), "").map_err(|e| format!("{}: {e}", day.display()))
    }

    /// The latest way back's folder, only if it is one this write's way back can be: it holds the root `userdata` held
    /// before, and its plan was made from the declarations as they are.
    fn way_back_ready(&self) -> Result<PathBuf, String> {
        let day = latest_way_back(&self.values.write_runs)?;
        let v = &self.values;
        declared_bytes(&day.join("rootfs.img"), &v.on_userdata.rootfs_sha256)
            .and_then(|_| planned_from(&day, &declared_now()?))
            .and_then(|()| {
                plan_of(&day)
                    .is_file()
                    .then_some(())
                    .ok_or_else(|| "it has no plan of a write that puts back".into())
            })
            .map_err(|e| {
                format!(
                    "the way back is not ready: {}: {e}. `--stage folder-back` makes it",
                    day.display()
                )
            })?;
        Ok(day)
    }

    fn back(&self) -> Result<(), String> {
        let day = self.way_back_ready()?;
        make_current(&self.values.write_runs, &day)?;
        self.day.replace(Some(day));
        self.record("the way back's folder is the current one")
    }

    fn plan(&self) -> Result<(), String> {
        let tool = &self.values.image_install.file;
        declared_bytes(tool, &self.values.image_install.sha256)?;
        let day = self.day()?;
        // the plan names this copy, so image-install's own refusal of a changed declaration holds it to the copy
        // alone: what holds it to device.toml and write.toml is `planned_from`, asked by `--stage before`
        let declaration = day.join(PLANNED_FROM);
        std::fs::write(&declaration, declared_now()?)
            .map_err(|e| format!("{}: {e}", declaration.display()))?;
        let mut plan = Command::new("timeout");
        plan.arg("120")
            .arg(tool)
            .args(["plan", "now", "--device"])
            .arg(&declaration)
            .arg("--set")
            .arg(day.join(SET));
        if day.join(WAY_BACK).is_file() {
            plan.arg("--put-back");
        }
        let said = run(plan, "")?;
        print!("{}{}", said.out, said.err);
        said.ok.then_some(()).ok_or("image-install made no plan")?;
        let serial = &self.values.serial;
        println!(
            "  the write, with --dry-run first; beside the real write, in a second shell started before it: \
             `--stage after`. A write is preceded by `--stage before`; a write that was cut, and the way back after \
             one, go on the baseline there is"
        );
        for partition in &self.values.written {
            println!(
                "    XIAOMI_SURYA_SERIAL={serial} {} run now --plan {} --partition {partition}",
                tool.display(),
                plan_of(&day).display()
            );
        }
        Ok(())
    }

    fn ready(&self) -> Result<(), String> {
        let facts = &self.bench.facts;
        facts.check()?;
        facts.image_is_declared(|| std::fs::read(&facts.image).ok())?;
        facts.tool_is_declared(self.bench.tool().as_deref())?;
        lab_machine_is_ready(self.bench.folder())?;
        self.day().map(drop)
    }

    /// The facts of the start, the kept Debian taken as whichever of our systems answers: [own_system] until it is
    /// moved, or either declared root, which a write may have put there since. The way to fastboot asks for that one.
    fn facts_of_the_running_system(&self) -> Facts {
        let rig: &dyn Rig = &self.bench;
        let mut facts = self.bench.facts.clone();
        let answered = rig
            .base(speaks::QUESTION)
            .and_then(|said| speaks::read(&said.out));
        if let Ok(speaking) = answered {
            for root in [&self.values.proven, &self.values.on_userdata] {
                if let Ok(set) = set_sums(&root.set) {
                    if speaking.kept_base(&set).is_ok() {
                        facts.kept = set;
                    }
                }
            }
        }
        facts
    }

    fn start_writer(&self) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let facts = &self.facts_of_the_running_system();
        let mut tale = Default::default();
        bring_to_fastboot(rig, facts, &mut tale).map_err(|e| e.why)?;
        conditions(rig, facts, &mut tale).map_err(|e| e.why)?;
        // before the start itself: one that fails half way may still have a writer up
        self.started.set(true);
        rig.boot()?;
        rig.answers(facts.answer_wait)?;
        rig.hold()
    }

    fn ask(&self, question: &str, wait: u64) -> Result<String, String> {
        self.bench.shell(question, wait)
    }

    /// The writer is left by the word for fastboot, or restarted as the bootloader starts `boot`.
    fn leave(&self, to_fastboot: bool) {
        let command = if to_fastboot {
            self.values.to_fastboot.clone()
        } else {
            self.bench.facts.restart.clone()
        };
        // the shell dies with the restart: what it says then is nothing
        let _ = self.ask(&command, 10);
        self.bench.let_go();
    }

    /// A start that was sent and failed may have a writer whose shell is not up yet: it is waited for, as long as a
    /// start is, and then told. One that never answers lapses by itself.
    fn tell_a_writer_that_may_still_be_coming_up(&self) {
        let rig: &dyn Rig = &self.bench;
        let _ = rig.answers(self.bench.facts.answer_wait);
        self.leave(true);
    }

    fn listed(&self) -> Result<Vec<Partition>, String> {
        let said = self.ask(write_day::PARTITIONS, self.values.ask_wait)?;
        write_day::partitions(&said, &self.values.must_be_there)
    }

    /// Every partition but the written ones, summed. One that cannot be read fails the whole.
    fn sums(&self, listed: &[Partition]) -> Result<Vec<Sum>, String> {
        let skipped = &self.values.written;
        listed
            .iter()
            .filter(|p| !skipped.contains(&p.name))
            .map(|p| {
                // a shell's error carries what it had said, which may be the sum: it is not passed on
                let said = self
                    .ask(&write_day::sum_question(&p.node), self.values.sum_wait)
                    .map_err(|_| format!("{}: not heard", p.name))?;
                let sha256 = write_day::sum(&said).map_err(|e| format!("{}: {e}", p.name))?;
                Ok(Sum {
                    name: p.name.clone(),
                    sectors: p.sectors,
                    sha256,
                })
            })
            .collect()
    }

    fn vbmeta_and_dtbo(&self, listed: &[Partition], sums: &[Sum]) -> Result<(), String> {
        let node = &write_day::named(listed, "vbmeta")?.node;
        let said = self.ask(&write_day::vbmeta_question(node), 30)?;
        let flags = self.values.vbmeta_flags;
        let vbmeta = write_day::vbmeta(&said, flags);
        let dtbo = write_day::named(listed, "dtbo")?;
        let zero = write_day::zeroes_sha256(dtbo.sectors * 512);
        let erased = sums.iter().any(|s| s.name == "dtbo" && s.sha256 == zero);
        self.record(&format!(
            "vbmeta flags {flags}: {}",
            vbmeta.as_ref().map_or_else(Clone::clone, |()| "yes".into())
        ))?;
        self.record(&format!(
            "dtbo all zero: {}",
            if erased { "yes" } else { "NO" }
        ))?;
        vbmeta?;
        erased
            .then_some(())
            .ok_or_else(|| "dtbo is not all zero".into())
    }

    /// Which declared root the current folder holds, said before a write: a way back's folder writes the old one.
    fn record_the_image(&self, day: &Path) -> Result<(), String> {
        let sum = sha256_hex(&file_bytes(&day.join("rootfs.img"))?);
        let what = if sum == self.values.on_userdata.rootfs_sha256 {
            "the root userdata holds now"
        } else if sum == self.values.proven.rootfs_sha256 {
            "the proven root"
        } else {
            return Err("the day's rootfs.img is neither of the roots device.toml declares".into());
        };
        self.record(&format!("the write to come puts {what} on userdata"))
    }

    fn before(&self) -> Result<(), String> {
        let planned = self.day().and_then(|day| {
            planned_from(&day, &declared_now()?)?;
            no_write_yet(&day)?;
            self.way_back_ready()?;
            self.record_the_image(&day)
        });
        let free = planned.and_then(|()| no_baseline_yet(&baseline_of(&self.day()?)?));
        let done = free.and_then(|()| self.listed()).and_then(|listed| {
            self.starts_from_what_is_declared(&listed)?;
            let sums = self.sums(&listed)?;
            self.vbmeta_and_dtbo(&listed, &sums)?;
            put_private(&baseline_of(&self.day()?)?, &sums)?;
            self.record(&format!("before: {} partitions read and kept", sums.len()))
        });
        self.left_for_fastboot(done)
    }

    /// The writer is told the word for fastboot, whatever was found, and surya is seen there.
    fn left_for_fastboot(&self, done: Result<(), String>) -> Result<(), String> {
        self.leave(true);
        match (done, self.surya_is_in_fastboot_again()) {
            (done, Ok(())) => {
                // the writer is gone: a way back that follows has nobody to wait for
                self.started.set(false);
                done
            }
            (Ok(()), Err(back)) => Err(back),
            (Err(why), Err(back)) => Err(format!("{why}; {back}")),
        }
    }

    /// The baseline is of the phone as the write starts from it: `boot` begins with D and `userdata` with the root
    /// [procedures.surya-on-userdata] declares (D mounts it read-only, so a started phone still holds it byte for byte).
    fn starts_from_what_is_declared(&self, listed: &[Partition]) -> Result<(), String> {
        let v = &self.values;
        let d = declared_bytes(&v.d_image.file, &v.d_image.sha256)?;
        let root = declared_bytes(
            &v.on_userdata.set.join("rootfs.img"),
            &v.on_userdata.rootfs_sha256,
        )?;
        for (partition, bytes, what) in [
            ("boot", &d, "D"),
            (
                "userdata",
                &root,
                "the root [procedures.surya-on-userdata] declares",
            ),
        ] {
            let node = &write_day::named(listed, partition)?.node;
            if self.begins_with(node, bytes) != Proof::Equal {
                return Err(format!("{partition} does not begin with {what}"));
            }
        }
        Ok(())
    }

    /// Whether the partition begins with `bytes`, read past the cache.
    fn begins_with(&self, node: &str, bytes: &[u8]) -> Proof {
        let question = write_day::proof_question(node, bytes.len() as u64);
        let said = self.ask(&question, self.values.sum_wait).ok();
        Proof::of(said.as_deref(), &sha256_hex(bytes))
    }

    /// D, waiting for the lab's word before it enters a root, is told `bootloader`. Nothing is said that lets D
    /// enter. A phone already in fastboot ends it, unless `for_d`: then the word is still to be said, as when this
    /// stage runs beside the write and D has not started yet.
    fn keep_out_of_the_root(&self, for_d: bool, wait: u64) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let serial = self.bench.facts.serial.clone();
        let d = Port::at(format!(
            "172.16.{}.1:{}",
            self.values.net, self.values.d_port
        ));
        let word = self.values.word.clone();
        let until = rig.seconds() + wait;
        let mut told = false;
        while (for_d && !told) || !rig.serials().is_ok_and(|s| s.contains(&serial)) {
            if rig.seconds() >= until {
                // nothing entered a root: D never came, and surya waits at fastboot
                if rig.serials().is_ok_and(|s| s.contains(&serial)) {
                    break;
                }
                return Err(format!(
                    "surya is neither at D's wait nor in fastboot after {wait} s: tell the lane coordinator"
                ));
            }
            told |= d.exchange(Some(&word)).is_ok();
            rig.pause(2);
        }
        self.record(if told {
            "D was told bootloader at its wait"
        } else {
            "surya is in fastboot; no D was answered"
        })
    }

    fn after(&self) -> Result<(), String> {
        let done = self.compare_and_prove();
        // only a proven write lets the bootloader start `boot`, so D enters; anything else stays out
        self.leave(done.is_err());
        match done {
            Ok(()) => Ok(()),
            // the word for fastboot may not have been heard: then the lapse starts D, which is answered
            Err(why) => Err(
                match self.keep_out_of_the_root(false, self.values.word_wait) {
                    Ok(()) => why,
                    Err(out) => format!(
                        "{why}; {out}. Whether the write is proven is not known: nothing says surya may stay in its root"
                    ),
                },
            ),
        }
    }

    /// The latest baseline, named in the record so that it is known which one a comparison was held against.
    fn baseline(&self) -> Result<Vec<Sum>, String> {
        let file = latest_baseline(&self.values.write_runs)?;
        self.record(&format!(
            "baseline: {}",
            file.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("no name")
        ))?;
        baseline_sums(&self.values.write_runs)
    }

    /// Every partition that must stay, summed into `kept_as` in the day's folder and held against the baseline,
    /// with vbmeta and dtbo.
    fn compare_with(
        &self,
        before: &[Sum],
        listed: &[Partition],
        kept_as: &str,
    ) -> Result<(), String> {
        let now = self.sums(listed)?;
        put_private(&self.day()?.join(kept_as), &now)?;
        let different = write_day::not_equal(before, &now);
        self.record(&format!(
            "partitions compared: {}; not equal: {}",
            now.len(),
            if different.is_empty() {
                "none".into()
            } else {
                different.join(" ")
            }
        ))?;
        self.vbmeta_and_dtbo(listed, &now)?;
        write_day::unchanged(before, &now)
    }

    /// The comparison alone, with no proof of a written partition, so it says yes before a write too. The writer is
    /// left by the word for fastboot whatever it finds.
    fn compare(&self) -> Result<(), String> {
        let done = self.baseline().and_then(|before| {
            let listed = self.listed()?;
            self.compare_with(&before, &listed, COMPARED)
        });
        self.left_for_fastboot(done)
    }

    /// Minutes, not the wait of a write: a lapse of the writer's lease and a start fit in them. A D that waits
    /// meanwhile is answered.
    fn surya_is_in_fastboot_again(&self) -> Result<(), String> {
        let wait = self.values.lease_reach + self.values.fastboot_wait;
        self.keep_out_of_the_root(false, wait).map_err(|why| {
            format!(
                "{why}. U-Boot may be standing at its menu: a hand holding Volume Down and Power brings surya to \
                 fastboot"
            )
        })
    }

    /// Only with no write running. Whether a writer was still up to hear the word is not known, and not said.
    fn leave_a_writer_left_running(&self) -> Result<(), String> {
        let mut pgrep = Command::new("pgrep");
        // any run of the tool, however its arguments stand: matching too much only refuses
        pgrep.args(["-f", "--", "image-install[^ ]* run "]);
        no_write_is_running(&run(pgrep, "")?)?;
        self.leave(true);
        self.surya_is_in_fastboot_again()?;
        self.record("after --stage leave surya is in fastboot")
    }

    /// What a write must show: every written partition reads as the day's image, every other one as it was, and
    /// image-install's own log that it wrote.
    fn compare_and_prove(&self) -> Result<(), String> {
        let day_folder = self.day()?;
        let before = self.baseline()?;
        let listed = self.listed()?;
        let mut proofs = Vec::new();
        for name in &self.values.written {
            proofs.push((name.clone(), self.proof(&listed, &day_folder, name)?));
        }
        self.compare_with(&before, &listed, AFTER)?;
        let log = day_folder.join(INSTALL_LOG);
        let shown = std::fs::read_to_string(&log)
            .map_err(|e| format!("no write is shown: {}: {e}", log.display()))
            .and_then(|log| {
                write_day::shows_a_write(log.get(log_mark(&day_folder)..).unwrap_or_default())
            });
        self.record(&format!(
            "the write in install.log: {}",
            shown
                .as_ref()
                .map_or_else(Clone::clone, |()| "shown".into())
        ))?;
        shown?;
        write_day::proven(&proofs)
    }

    /// Whether `userdata` begins with the image the day's folder holds, which must be one of the two declared roots.
    fn proof(
        &self,
        listed: &[Partition],
        day_folder: &Path,
        partition: &str,
    ) -> Result<Proof, String> {
        let file = day_folder.join("rootfs.img");
        let bytes = file_bytes(&file)?;
        let sum = sha256_hex(&bytes);
        let v = &self.values;
        if sum != v.proven.rootfs_sha256 && sum != v.on_userdata.rootfs_sha256 {
            return Err(format!(
                "{} is neither of the roots device.toml declares",
                file.display()
            ));
        }
        let node = &write_day::named(listed, partition)?.node;
        let proof = self.begins_with(node, &bytes);
        self.record(&format!("proof {partition}: {proof}"))?;
        Ok(proof)
    }

    /// What the written system says to `script`, through the lab's own door (`lpoco lab phone root`): a short command,
    /// no session held open.
    fn asked(&self, script: &str) -> Result<Said, String> {
        let rig: &dyn Rig = &self.bench;
        let said = rig.base(script)?;
        said.ok
            .then_some(said.clone())
            .ok_or_else(|| format!("the written system: {}", said.err.trim()))
    }

    /// One restart asked of the written system, which must come back by itself and pass its health check again.
    fn reboot(&self) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let start = || {
            let said = self.asked("cat /proc/sys/kernel/random/boot_id").ok()?;
            write_day::boot_id(&said.out)
        };
        // only the system on storage, shown to be the set, is restarted
        let before = self
            .written_system()
            .map_err(|why| format!("nothing was asked: {why}"))?
            .boot;
        // the link dies with it: what it answers then is nothing
        let _ = self.asked(&format!("{}systemctl reboot", speaks::guard(&before)));
        let until = rig.seconds() + self.values.health_wait;
        while !start().is_some_and(|now| now != before) {
            if rig.seconds() >= until {
                return Err(
                    "no new start of the written system was heard after one reboot was asked: it may not have \
                     restarted, or not come back. Nothing was written. Look for surya in fastboot; a hand holding \
                     Volume Down and Power brings it there; tell the lane coordinator"
                        .into(),
                );
            }
            rig.pause(10);
        }
        self.record("one reboot was asked of the written system: it came back by itself")?;
        self.health()
    }

    /// The written system, once its health check has ended: that it runs from `userdata`, is the set, and passes.
    fn health(&self) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let until = rig.seconds() + self.values.health_wait;
        let status = loop {
            let said = self.asked(HEALTH_STATUS);
            let status = said.as_ref().ok().and_then(|s| {
                s.out
                    .lines()
                    .find_map(|l| l.strip_prefix("@health=")?.trim().parse::<i32>().ok())
            });
            match status {
                Some(status) => break status,
                None if rig.seconds() >= until => {
                    return Err(format!(
                        "no health check ended in the system on storage: {}",
                        said.map_or_else(|why| why, |s| s.out)
                    ))
                }
                None => rig.pause(10),
            }
        };
        let day_folder = self.day()?;
        let speaking = self.written_system();
        self.record(&format!(
            "runs from userdata and is the set: {}",
            speaking
                .as_ref()
                .map_or_else(Clone::clone, |_| "yes".into())
        ))?;
        let boot = speaking?.boot;
        let report = self
            .asked(&format!("{}{HEALTH_REPORT}", speaks::guard(&boot)))?
            .out;
        std::fs::write(day_folder.join("health.txt"), &report)
            .map_err(|e| format!("health.txt: {e}"))?;
        let judged = crate::health::well(&status.to_string(), &report, &self.gaps)
            .map_err(|why| why.replace('\n', "; "));
        self.record(&judged.as_ref().map_or_else(
            |why| format!("health: NOT passed: {why}"),
            |()| "health: passed".into(),
        ))?;
        judged.map_err(|why| format!("the written system is not well: {why}"))
    }

    /// The system that answers, where it is the one on storage with the day's set; otherwise why it is not.
    fn written_system(&self) -> Result<speaks::Speaking, String> {
        let day_folder = self.day()?;
        let asked = self.asked(speaks::QUESTION)?.out;
        let set = set_sums(&day_folder)?;
        let speaking = speaks::read(&asked)?;
        speaking.kept_base(&set).map(|()| speaking)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_write_found_not_running_lets_the_writer_be_restarted() {
        let said = |ok, err: &str| Said {
            ok,
            out: String::new(),
            err: err.into(),
        };
        assert!(no_write_is_running(&said(false, "")).is_ok());
        assert!(no_write_is_running(&said(true, "")).is_err());
        assert!(no_write_is_running(&said(false, "pgrep: not found")).is_err());
    }

    fn folders(name: &str, held: &[(&str, &[&str])]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("surya-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (folder, files) in held {
            std::fs::create_dir_all(root.join(folder)).unwrap();
            for file in *files {
                std::fs::write(root.join(folder).join(file), "{}").unwrap();
            }
        }
        root
    }

    /// The way back's folder is made before the write's own, which must stay the current one until `back` says
    /// otherwise.
    #[test]
    fn the_current_folder_is_the_one_named_and_the_way_back_s_is_found_apart() {
        let root = folders(
            "current",
            &[
                ("2026-12-29", &[SET, WAY_BACK]),
                ("2026-12-29-002", &[SET]),
                ("2026-12-30", &[WAY_BACK]),
            ],
        );
        assert!(current_day(&root).is_err(), "nothing is current yet");
        make_current(&root, &root.join("2026-12-29-002")).unwrap();
        assert_eq!(current_day(&root).unwrap(), root.join("2026-12-29-002"));
        assert_eq!(latest_way_back(&root).unwrap(), root.join("2026-12-29"));
        // only the way back's folder is run by the plan that puts back
        for (day, plan) in [
            ("2026-12-29", "install-write-put-back.toml"),
            ("2026-12-29-002", "install-write.toml"),
        ] {
            assert_eq!(plan_of(&root.join(day)), root.join(day).join(plan));
        }
        make_current(&root, &root.join("2026-12-30")).unwrap();
        assert!(current_day(&root).is_err(), "a folder with no set");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_baseline_is_the_latest_dated_one_and_the_first_write_s_is_not_taken() {
        let root = folders("baseline", &[]);
        std::fs::write(root.join("sums-before.txt"), "").unwrap();
        assert!(baseline_sums(&root).is_err());
        std::fs::write(root.join("sums-before-2026-12-29.txt"), "xbl 1 aa\n").unwrap();
        std::fs::write(root.join("sums-before-2026-12-30.txt"), "xbl 1 bb\n").unwrap();
        assert_eq!(baseline_sums(&root).unwrap()[0].sha256, "bb");
        // a day's second folder is later than its first, though "-002.txt" sorts before ".txt"
        std::fs::write(root.join("sums-before-2026-12-31.txt"), "xbl 1 cc\n").unwrap();
        std::fs::write(root.join("sums-before-2026-12-31-002.txt"), "xbl 1 dd\n").unwrap();
        assert_eq!(baseline_sums(&root).unwrap()[0].sha256, "dd");
        let day = baseline_of(&root.join("2026-12-30")).unwrap();
        assert!(no_baseline_yet(&day)
            .unwrap_err()
            .contains("not written over"));
        assert!(no_baseline_yet(&baseline_of(&root.join("2027-01-01")).unwrap()).is_ok());
        assert!(put_private(&day, &[]).is_err(), "written over");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_declaration_changed_since_the_plan_is_refused() {
        let day = std::env::temp_dir().join(format!("surya-planned-{}", std::process::id()));
        std::fs::create_dir_all(&day).unwrap();
        assert!(planned_from(&day, "wait = 600\n").is_err(), "no plan yet");
        // an earlier run's lines are not this run's: after the mark, a log that gained nothing shows nothing
        std::fs::write(day.join(INSTALL_LOG), "[  1.0 s] > an earlier run\n").unwrap();
        assert!(no_write_yet(&day).unwrap_err().contains("has run"));
        keep_log_mark(&day).unwrap();
        let log = std::fs::read_to_string(day.join(INSTALL_LOG)).unwrap();
        assert_eq!(log.get(log_mark(&day)..), Some(""));
        std::fs::write(day.join(PLANNED_FROM), "wait = 600\n").unwrap();
        assert!(planned_from(&day, "wait = 600\n").is_ok());
        let refused = planned_from(&day, "wait = 700\n").unwrap_err();
        assert!(refused.contains("changed since the plan"), "{refused}");
        std::fs::remove_dir_all(day).unwrap();
    }

    /// What the declaration of the write names is what the rest of device.toml says: `userdata` alone is written, the
    /// way back is what is on it, the writer the proven start image. One value in two places is held equal here.
    #[test]
    fn the_write_s_declaration_names_the_images_the_lab_names() {
        let d = crate::write_declaration::of_the_lab().unwrap();
        let write = &d["install"]["partition_write"];
        let s = |v: &toml::Value| v.as_str().unwrap().to_string();
        let labels = |key: &str| -> Vec<String> {
            let entries = write[key].as_array().unwrap();
            entries.iter().map(|e| s(&e["partlabel"])).collect()
        };
        // `boot` keeps D: nothing in the declaration may name it
        assert_eq!(write["allow"].as_array().unwrap().len(), 1);
        assert_eq!(s(&write["allow"][0]), "userdata");
        assert_eq!(labels("partition"), ["userdata"]);
        assert_eq!(labels("way_back_files"), ["userdata"]);
        assert_eq!(
            s(&write["way_back_files"][0]["sha256"]),
            s(&d["procedures"]["surya-on-userdata"]["rootfs_sha256"])
        );
        assert_eq!(
            s(&write["writer"]["sha256"]),
            s(&d["procedures"]["surya-start-root-from-memory"]["image_sha256"])
        );
        assert_eq!(
            write["partition"][0]["size"].as_integer(),
            d["procedures"]["surya-way-back"]["userdata_size"].as_integer()
        );
    }

    #[test]
    fn a_writer_this_run_started_is_told_the_word_before_surya_is_looked_for() {
        for (started, heard) in [(true, vec!["word", "look"]), (false, vec!["look"])] {
            let said = RefCell::new(Vec::new());
            let done = send_home(
                started,
                || said.borrow_mut().push("word"),
                || {
                    said.borrow_mut().push("look");
                    Err("not seen".into())
                },
            );
            assert_eq!(said.into_inner(), heard, "started {started}");
            assert_eq!(done, Err("not seen".into()));
        }
    }
}
