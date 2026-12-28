//! The real rig of `procedures/write-day.rs` and its steps: the day's folder, the writer W started from memory and
//! asked, D's wait answered, the written system asked over ssh. What is asked and judged is in write_day.rs; values
//! come from device.toml. The writes themselves are image-install's, run by the keeper between these.

use crate::from_memory::{conditions, Rig};
use crate::from_memory_rig::{image_connection, lab_machine_is_ready, Bench, Image};
use crate::keep::{sha256_hex, Folder};
use crate::reach::{declared_path, run, Said};
use crate::root_start::{HEALTH_REPORT, HEALTH_STATUS};
use crate::speaks;
use crate::to_fastboot::bring_to_fastboot;
use crate::way_to_fastboot::Cable;
use crate::way_to_fastboot_rig::Port;
use crate::write_day::{self, Partition, Proof, Proven, Sum};
use crate::write_day_values::{find, Values};
use lpoco_attended::dev;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// The baseline, one for the phone, in write_runs; the rest are files of a day's folder.
const BEFORE: &str = "sums-before.txt";
const AFTER: &str = "sums-after.txt";
const COMPARED: &str = "sums-compare.txt";
const RECORD: &str = "record.txt";
const SET: &str = "image-set.json";
/// The declaration the day's write was planned from, device.toml and write.toml composed.
const PLANNED_FROM: &str = "device-write.toml";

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

/// Seconds one question over ssh may take.
const SSH_S: &str = "90";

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

/// The day's folder: the latest of `root` that holds a set.
pub fn latest_day(root: &Path) -> Result<PathBuf, String> {
    let mut days: Vec<PathBuf> = std::fs::read_dir(root)
        .map_err(|e| format!("{}: {e}", root.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join(SET).is_file())
        .collect();
    days.sort();
    days.pop().ok_or_else(|| {
        format!(
            "{}: no day's folder; `--stage folder` makes it",
            root.display()
        )
    })
}

/// The sums taken before the first write: made once, never written over.
fn baseline_sums(write_runs: &Path) -> Result<Vec<Sum>, String> {
    let file = write_runs.join(BEFORE);
    write_day::sums_read(
        &std::fs::read_to_string(&file)
            .map_err(|e| format!("{}: {e}; `--stage before` writes it", file.display()))?,
    )
}

/// A private file of sums, mode 600; one that is there already is never written over.
fn put_private(file: &Path, sums: &[Sum]) -> Result<(), String> {
    use std::os::unix::fs::OpenOptionsExt;
    // a comparison made again is made of new reads
    if file.file_name().is_some_and(|n| n != BEFORE) && file.exists() {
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
    /// whether `prove` found surya between the two writes and left it in fastboot
    between: Cell<bool>,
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
            between: Cell::default(),
            gaps: crate::health::declared_gaps().unwrap_or_else(|why| panic!("{why}")),
            values,
        }))
    }

    /// The end of a `prove` that found surya between the two writes: its own word and its own exit, ahead of the
    /// library's "all steps passed". Any other run goes on to that.
    pub fn a_proof_between_the_two_writes_ends_with_its_own_word(&self) {
        if self.0.between.get() {
            let word = write_day::BETWEEN_THE_WRITES_SAYS;
            lpoco_attended::record("end", "", word);
            lpoco_attended::say_line(format_args!("surya write day: {word}"));
            std::process::exit(write_day::BETWEEN_THE_WRITES);
        }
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
        self.step(|run| run.keep_out_of_the_root(true, run.values.word_wait))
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

    pub fn the_partitions_are_compared_and_the_written_ones_proven(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| run.after(false))
    }

    /// The same for `prove`, which may also stand between the two writes.
    pub fn the_partitions_are_compared_and_what_is_written_so_far_proven(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(|run| run.after(true))
    }

    pub fn the_system_on_storage_is_asked(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(Run::health)
    }
}

impl Run {
    fn day(&self) -> Result<PathBuf, String> {
        if let Some(day) = self.day.borrow().clone() {
            return Ok(day);
        }
        let found = latest_day(&self.values.write_runs)?;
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

    fn make_folder(&self) -> Result<(), String> {
        let v = &self.values;
        crate::write_day_values::may_be_written(&v.unproven)?;
        declared_bytes(&v.pack_set.join("rootfs.img"), &v.rootfs_sha256)?;
        declared_bytes(&v.pack_set.join("root.tar.gz"), &v.root_tar_sha256)?;
        let d = declared_bytes(&v.d_image.file, &v.d_image.sha256)?;
        let mut date = Command::new("date");
        date.arg("+%F");
        let date = run(date, "")?.out.trim().to_string();
        let day = Folder::new_in(&v.write_runs, &date)?.path().to_path_buf();
        crate::default_set::put(&v.pack_set, &d, &day)?;
        println!("  the day's folder: {}", day.display());
        self.day.replace(Some(day));
        Ok(())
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
        let said = run(plan, "")?;
        print!("{}{}", said.out, said.err);
        said.ok.then_some(()).ok_or("image-install made no plan")?;
        let serial = &self.values.serial;
        println!(
            "  the writes, after `--stage before`, each with --dry-run first; beside the real write of userdata, \
             in a second shell started before it: `--stage after`"
        );
        for partition in &self.values.written {
            println!(
                "    XIAOMI_SURYA_SERIAL={serial} {} run now --plan {}/install-write.toml --partition {partition}",
                tool.display(),
                day.display()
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

    fn start_writer(&self) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let facts = &self.bench.facts;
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

    fn before(&self) -> Result<(), String> {
        let planned = self
            .day()
            .and_then(|day| planned_from(&day, &declared_now()?));
        let done = planned.and_then(|()| self.listed()).and_then(|listed| {
            self.nothing_is_written_yet(&listed)?;
            let sums = self.sums(&listed)?;
            self.vbmeta_and_dtbo(&listed, &sums)?;
            put_private(&self.values.write_runs.join(BEFORE), &sums)?;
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

    /// The baseline is of a phone no write has touched: `boot` still begins with the kept image it holds.
    fn nothing_is_written_yet(&self, listed: &[Partition]) -> Result<(), String> {
        let kept = &self.values.kept_boot;
        let bytes = declared_bytes(&kept.file, &kept.sha256)?;
        let node = &write_day::named(listed, "boot")?.node;
        (self.begins_with(node, &bytes) == Proof::Equal)
            .then_some(())
            .ok_or_else(|| "boot no longer begins with the image kept from before any write".into())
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

    /// `may_be_between`: the stage may run between the two writes, with `boot` alone proven.
    fn after(&self, may_be_between: bool) -> Result<(), String> {
        let done = self.compare_and_prove(may_be_between);
        if done == Ok(Proven::BootAlone) {
            self.left_for_fastboot(Ok(()))?;
            self.record(write_day::BETWEEN_THE_WRITES_SAYS)?;
            self.between.set(true);
            return Ok(());
        }
        // only a proven write lets the bootloader start `boot`, so D enters; anything else stays out
        self.leave(done.is_err());
        match done {
            Ok(_) => Ok(()),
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
        let done = baseline_sums(&self.values.write_runs).and_then(|before| {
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

    fn compare_and_prove(&self, may_be_between: bool) -> Result<Proven, String> {
        let day_folder = self.day()?;
        let before = baseline_sums(&self.values.write_runs)?;
        let listed = self.listed()?;
        let mut proofs = Vec::new();
        for name in &self.values.written {
            proofs.push((name.clone(), self.proof(&listed, &day_folder, name)?));
        }
        self.compare_with(&before, &listed, AFTER)?;
        write_day::proven(&proofs, may_be_between)
    }

    /// Whether the partition begins with the image the day's set names for it.
    fn proof(
        &self,
        listed: &[Partition],
        day_folder: &Path,
        partition: &str,
    ) -> Result<Proof, String> {
        let (file, sum) = if partition == "boot" {
            ("boot.img", &self.values.d_image.sha256)
        } else {
            ("rootfs.img", &self.values.rootfs_sha256)
        };
        let bytes = declared_bytes(&day_folder.join(file), sum)?;
        let node = &write_day::named(listed, partition)?.node;
        let proof = self.begins_with(node, &bytes);
        self.record(&format!("proof {partition}: {proof}"))?;
        Ok(proof)
    }

    fn ssh(&self, script: &str) -> Result<Said, String> {
        let mut ssh = Command::new("timeout");
        ssh.arg(SSH_S)
            .args(["ssh", "-F", "/dev/null", "-i", &self.values.root_key])
            .args([
                "-o",
                "IdentitiesOnly=yes",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=5",
            ])
            .args([
                "-o",
                "StrictHostKeyChecking=no",
                "-o",
                "UserKnownHostsFile=/dev/null",
            ])
            .args(["-o", "LogLevel=ERROR", "-o", "IdentityAgent=none"])
            .arg(format!(
                "{}@{}",
                self.values.root_user, self.values.root_address
            ))
            .arg("sh");
        let said = run(ssh, script)?;
        said.ok
            .then_some(said.clone())
            .ok_or_else(|| format!("ssh: {}", said.err.trim()))
    }

    /// One restart asked of the written system, which must come back by itself and pass its health check again.
    fn reboot(&self) -> Result<(), String> {
        let rig: &dyn Rig = &self.bench;
        let start = || {
            let said = self.ssh("cat /proc/sys/kernel/random/boot_id").ok()?;
            write_day::boot_id(&said.out)
        };
        // only the system on storage, shown to be the set, is restarted
        let before = self
            .written_system()
            .map_err(|why| format!("nothing was asked: {why}"))?
            .boot;
        // the link dies with it: what it answers then is nothing
        let _ = self.ssh(&format!("{}systemctl reboot", speaks::guard(&before)));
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
            let said = self.ssh(HEALTH_STATUS);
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
            .ssh(&format!("{}{HEALTH_REPORT}", speaks::guard(&boot)))?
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
        let asked = self.ssh(speaks::QUESTION)?.out;
        let own = |file: &str| {
            let mut tar = Command::new("tar");
            tar.arg("-xzOf")
                .arg(day_folder.join("root.tar.gz"))
                .arg(format!("./usr/share/osfact/{file}"));
            run(tar, "").and_then(|s| s.ok.then_some(s.out).ok_or(s.err))
        };
        let set = speaks::SetSums::of(&own("composition")?, &own("packages")?);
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

    #[test]
    fn the_day_s_folder_is_the_latest_that_holds_a_set() {
        let root = std::env::temp_dir().join(format!("surya-day-{}", std::process::id()));
        for (name, set) in [
            ("2026-12-27", true),
            ("2026-12-28", true),
            ("2026-12-28-002", false),
        ] {
            std::fs::create_dir_all(root.join(name)).unwrap();
            if set {
                std::fs::write(root.join(name).join(SET), "{}").unwrap();
            }
        }
        assert_eq!(latest_day(&root).unwrap(), root.join("2026-12-28"));
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::create_dir_all(&root).unwrap();
        assert!(latest_day(&root).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_declaration_changed_since_the_plan_is_refused() {
        let day = std::env::temp_dir().join(format!("surya-planned-{}", std::process::id()));
        std::fs::create_dir_all(&day).unwrap();
        assert!(planned_from(&day, "wait = 600\n").is_err(), "no plan yet");
        std::fs::write(day.join(PLANNED_FROM), "wait = 600\n").unwrap();
        assert!(planned_from(&day, "wait = 600\n").is_ok());
        let refused = planned_from(&day, "wait = 700\n").unwrap_err();
        assert!(refused.contains("changed since the plan"), "{refused}");
        std::fs::remove_dir_all(day).unwrap();
    }

    /// What the declaration of the write names is what the rest of device.toml says: the way back is D's proven image
    /// and what is on userdata, the writer the proven start image. One value in two places is held equal here.
    #[test]
    fn the_write_s_declaration_names_the_images_the_lab_names() {
        let d = crate::write_declaration::of_the_lab().unwrap();
        let write = &d["install"]["partition_write"];
        let s = |v: &toml::Value| v.as_str().unwrap().to_string();
        let way = |partlabel: &str| {
            let files = write["way_back_files"].as_array().unwrap();
            s(&files
                .iter()
                .find(|f| s(&f["partlabel"]) == partlabel)
                .unwrap()["sha256"])
        };
        assert_eq!(
            way("boot"),
            s(&d["procedures"]["surya-default-boot"]["image_sha256"])
        );
        assert_eq!(
            way("userdata"),
            s(&d["procedures"]["surya-on-userdata"]["rootfs_sha256"])
        );
        assert_eq!(
            s(&write["writer"]["sha256"]),
            s(&d["procedures"]["surya-start-root-from-memory"]["image_sha256"])
        );
        let size = |name: &str| {
            let parts = write["partition"].as_array().unwrap();
            parts.iter().find(|p| s(&p["partlabel"]) == name).unwrap()["size"]
                .as_integer()
                .unwrap()
        };
        assert_eq!(Some(size("boot")), d["boot"]["partition_size"].as_integer());
        assert_eq!(
            Some(size("userdata")),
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
