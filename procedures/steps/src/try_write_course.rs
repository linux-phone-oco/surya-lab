//! The course of the rehearsal, one start of W per stage: the real storage locked, the disk made in memory, the
//! released tool run on it as on the day, and the way out of W. Asked of a [`TryRig`], so the phone (try_write_rig.rs),
//! the virtual machine (tests/write-on-virtual-disks) and the unit tests walk the same steps.

use crate::root_start::{written_question, written_wrong, BLOCK_CLASS};
use crate::try_write::*;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// What is different from one stage to the next: what happens to the tool while it writes the data partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// both partitions written and read back, as on the day
    Good,
    /// the tool killed in the middle of the data partition
    Cut,
    /// the tool stopped in the middle of the data partition: its lease is no longer renewed
    Lapse,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Good => "good",
            Stage::Cut => "cut",
            Stage::Lapse => "lapse",
        }
    }

    pub fn of(name: &str) -> Option<Stage> {
        [Stage::Good, Stage::Cut, Stage::Lapse]
            .into_iter()
            .find(|s| s.name() == name)
    }
}

/// The files and values of a run.
#[derive(Debug, Clone)]
pub struct Plan {
    pub bounds: Bounds,
    /// device.toml as it reads
    pub declaration: String,
    /// stands for install.way_back.back_on where the run is not on the phone
    pub back_on: Option<Vec<String>>,
    /// W, the writer started from memory, and its declared sum
    pub writer: PathBuf,
    pub writer_sha256: String,
    /// D, the image the day writes to `boot`, and its declared sum
    pub d_image: PathBuf,
    pub d_sha256: String,
    /// the day's root image
    pub rootfs: PathBuf,
    pub rootfs_sha256: String,
    /// the released write tool
    pub tool: PathBuf,
    pub tool_sha256: String,
    /// a static aarch64 losetup that sets the block size, which W's busybox cannot
    pub losetup: PathBuf,
    pub ext4_label: String,
    /// seconds a lease written on W reaches ahead
    pub reach: u64,
    /// seconds the phone may take to show once W is gone
    pub back_wait: u64,
    /// the port the tool streams to, and the one this program pushes its own files to
    pub tool_port: u16,
    pub push_port: u16,
    /// seconds one image may take to reach half of the data partition, at most
    pub half_wait: u64,
    /// the tool's `send_wait` and `wait`: the phone's, which only an emulated machine replaces by its own
    pub tool_wait: u32,
}

pub trait TryRig {
    fn say(&self, line: &str);
    /// Keep what was read, in the run's folder on the lab machine.
    fn keep(&self, name: &str, text: &str) -> Result<(), String>;
    /// What is measured before W is started, by reading only. A phone lost here keeps its own letter, f or h.
    fn conditions(&self) -> Result<(), Stop>;
    /// W started from memory by the declared serial, and its shell answering.
    fn start_writer(&self) -> Result<(), String>;
    fn shell(&self, command: &str, wait: u64) -> Result<String, String>;
    /// The address W answers on.
    fn address(&self) -> String;
    /// `bytes` as a file on W, sent over the cable and held to their sum there.
    fn push(&self, bytes: &[u8], remote: &str, port: u16) -> Result<(), String> {
        push_over(self, bytes, remote, port)
    }
    fn hold(&self) -> Result<(), String>;
    fn let_go(&self) -> String;
    /// The run's folder for what the tool is handed.
    fn work(&self) -> &Path;
    /// The write tool started in [`TryRig::work`], its words into `log`, with no `fastboot` of the machine's in
    /// its reach.
    fn tool(&self, args: &[&str], log: &str) -> Result<Child, String>;
    /// Whether W's kernel names a temperature (a virtual machine names none).
    fn has_thermometer(&self) -> bool;
    /// W told to restart to the fastboot screen, by the word.
    fn restart(&self);
    /// Wait for W to be gone: the seconds it took and where the phone showed. An error: W still answers.
    fn come_home(&self, bound: u64) -> Result<(u64, Where), String>;
}

/// Where the phone showed once W was gone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Where {
    Fastboot,
    OldSystem,
    /// neither within the bound
    Unseen,
}

impl Where {
    fn words(self) -> &'static str {
        match self {
            Where::Fastboot => "at its fastboot screen",
            Where::OldSystem => "on its old system",
            Where::Unseen => {
                "gone from W; neither fastboot nor its old system showed within the bound"
            }
        }
    }
}

/// The push of [`TryRig::push`] over a real connection.
pub fn push_over<R: TryRig + ?Sized>(
    rig: &R,
    bytes: &[u8],
    remote: &str,
    port: u16,
) -> Result<(), String> {
    rig.shell(
        &format!("rm -f {remote}; nc -l -p {port} </dev/null >{remote} &"),
        20,
    )?;
    rig.shell(
        &format!("n=0; until netstat -tln | grep -q ':{port} '; do n=$((n+1)); [ $n -lt 50 ] || exit 1; usleep 100000; done"),
        20,
    )?;
    let to = format!("{}:{port}", rig.address());
    let mut stream = TcpStream::connect(&to).map_err(|e| format!("{to}: {e}"))?;
    stream
        .write_all(bytes)
        .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
        .map_err(|e| format!("{to}: {e}"))?;
    let want = sha256_of(bytes);
    let mut said = String::new();
    for _ in 0..50 {
        said = rig.shell(&format!("sha256sum {remote}"), 30)?;
        if says_sum(&said, &want) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(format!("{remote} did not arrive whole: {}", said.trim()))
}

/// What a run saw, for its report.
#[derive(Debug, Default)]
pub struct Notes {
    pub lines: Vec<String>,
    /// W was started
    pub started: bool,
    /// W is gone
    pub home: bool,
}

struct Course<'a> {
    rig: &'a dyn TryRig,
    plan: &'a Plan,
    began: Instant,
    notes: Notes,
    hottest: Option<u64>,
    /// lock readings kept so far: each is a file of its own, the run's folder writes none over
    locks: u32,
}

/// One stage, from the conditions to the way out of W: its report, or why it stopped. However it ends, W is sent to
/// fastboot unless the letter says to leave the phone: then nothing more is sent.
pub fn run(rig: &dyn TryRig, plan: &Plan, stage: Stage) -> (Letter, String) {
    let mut course = Course {
        rig,
        plan,
        began: Instant::now(),
        notes: Notes::default(),
        hottest: None,
        locks: 0,
    };
    let mut ended = match course.walk(stage) {
        Ok(()) => stop(
            Letter::A,
            format!("stage {}: every step held", stage.name()),
        ),
        Err(why) => why,
    };
    if course.notes.started && !course.notes.home && !ended.letter.leaves_the_phone() {
        if ended.letter != Letter::A {
            ended = course.the_sectors_of_a_stopped_run(ended);
        }
        if !ended.letter.leaves_the_phone() {
            let off = rig.let_go();
            rig.say(&format!("  {off}"));
            rig.restart();
        }
        match (!ended.letter.leaves_the_phone()).then(|| rig.come_home(plan.reach + plan.back_wait))
        {
            None => course.note("nothing more is sent to the phone".to_string()),
            Some(Ok((s, at))) => {
                course.note(format!(
                    "{s} s after W was told to restart to fastboot the phone was {}",
                    at.words()
                ));
                let lost = match at {
                    Where::Unseen => Some(Letter::F),
                    Where::OldSystem if ended.letter == Letter::A => Some(Letter::I),
                    _ => None,
                };
                if let Some(letter) = lost {
                    ended = stop(
                        letter,
                        format!("{}\nthe phone was {}", ended.why, at.words()),
                    );
                }
            }
            // W still answers: the petter's fault, and nothing more is sent
            Some(Err(why)) => {
                ended = stop(Letter::H, format!("{}\n{why}", ended.why));
            }
        }
    } else if ended.letter.leaves_the_phone() {
        course.note("nothing more is sent to the phone".to_string());
    }
    let (hottest, seconds) = (course.hottest, course.began.elapsed().as_secs());
    course.note(format!(
        "{}; the run took {seconds} s",
        says_hottest(hottest)
    ));
    let letter = ended.letter;
    let report = format!(
        "{}\n{}\nOUTCOME ({}): {}\nNEXT ({}): {}",
        course.notes.lines.join("\n"),
        ended.why,
        letter.letter(),
        letter.words(),
        letter.letter(),
        letter.next()
    );
    if let Err(why) = rig.keep(&format!("outcome-{}.txt", stage.name()), &report) {
        rig.say(&format!("  the outcome was not kept: {why}"));
    }
    rig.say(&report);
    (letter, report)
}

impl Course<'_> {
    /// The sectors written, read again on a stop: a written one outranks the stop. A W that does not answer says
    /// nothing of them.
    fn the_sectors_of_a_stopped_run(&mut self, ended: Stop) -> Stop {
        let Ok(said) = self.rig.shell(&written_question(BLOCK_CLASS), 60) else {
            self.note("the sectors written could not be read after the stop".into());
            return ended;
        };
        match written_wrong(&said) {
            Some(why) => stop(Letter::W, format!("{}\n{why}", ended.why)),
            None => ended,
        }
    }

    fn note(&mut self, line: String) {
        self.rig.say(&format!("  {line}"));
        self.notes.lines.push(line);
    }

    fn ask(&self, command: &str, wait: u64) -> Result<String, Stop> {
        self.rig
            .shell(command, wait)
            .map_err(|why| stop(Letter::I, why))
    }

    fn walk(&mut self, stage: Stage) -> Result<(), Stop> {
        let plan = self.plan;
        let bounds = &plan.bounds;
        self.the_names_are_try_names()?;
        self.the_files_are_the_declared_ones()?;
        self.rig.conditions()?;
        // from here the phone may be in W, started or not: its way out is watched
        self.notes.started = true;
        self.rig
            .start_writer()
            .map_err(|why| stop(Letter::I, why))?;
        self.rig.hold().map_err(|why| stop(Letter::I, why))?;
        // nothing of ours is on W yet, and the tool has not been started: this comes first
        let real = self.the_real_storage_is_locked(true)?;
        judge_no_try_name(&real, bounds)?;
        self.no_sector_was_written()?;
        self.the_temperature_holds("locked")?;
        if stage == Stage::Good {
            self.the_real_storage_is_read(&real);
        }
        let meminfo = self.ask("cat /proc/meminfo", 20)?;
        self.rig
            .keep("memory.txt", &meminfo)
            .map_err(|why| stop(Letter::I, why))?;
        let data = data_mib(&meminfo, bounds)?;
        self.note(format!(
            "the try disk: {} MiB boot, {data} MiB data (floor {} MiB of MemAvailable)",
            bounds.boot_mib,
            bounds.floor_mib()
        ));
        self.the_disk_is_made(data)?;
        let targets = self.the_target_is_a_loop_device_in_memory(data)?;
        self.the_tool_is_handed(data)?;

        self.before_a_write("boot")?;
        self.the_tool_writes(&bounds.try_boot.clone(), "tool-boot.log")?;
        self.the_partition_holds(&targets.boot, &plan.d_image)?;

        self.before_a_write("data")?;
        match stage {
            Stage::Good => {
                self.the_tool_writes(&bounds.try_data.clone(), "tool-data.log")?;
                self.the_partition_holds(&targets.data, &plan.rootfs)?;
                self.at_the_end()
            }
            Stage::Cut | Stage::Lapse => self.the_tool_is_ended_in_the_middle(stage, &targets),
        }
    }

    fn the_names_are_try_names(&self) -> Result<(), Stop> {
        for name in self.plan.bounds.names() {
            if REAL_NAMES.contains(&name) || !name.starts_with("surya-try-") {
                return Err(stop(
                    Letter::N,
                    format!("the try disk would have a partition named {name}"),
                ));
            }
        }
        Ok(())
    }

    fn the_files_are_the_declared_ones(&self) -> Result<(), Stop> {
        let plan = self.plan;
        for (file, sum) in [
            (&plan.writer, &plan.writer_sha256),
            (&plan.d_image, &plan.d_sha256),
            (&plan.rootfs, &plan.rootfs_sha256),
            (&plan.tool, &plan.tool_sha256),
        ] {
            let bytes = std::fs::read(file)
                .map_err(|e| stop(Letter::G, format!("{}: {e}", file.display())))?;
            if sha256_of(&bytes) != *sum {
                return Err(stop(
                    Letter::G,
                    format!("{} has not the declared sha256", file.display()),
                ));
            }
        }
        if !plan.losetup.is_file() {
            return Err(stop(
                Letter::G,
                format!("{} is not there", plan.losetup.display()),
            ));
        }
        Ok(())
    }

    /// Every real block device read-only, read back; with `set`, told to be first.
    fn the_real_storage_is_locked(&mut self, set: bool) -> Result<Vec<Real>, Stop> {
        let said = self
            .rig
            .shell(&lock_question(BLOCK_CLASS, set), 60)
            .map_err(|why| stop(Letter::L, why))?;
        self.locks += 1;
        let kept = self.rig.keep(&format!("locked-{}.txt", self.locks), &said);
        let real = judge_locked(&said)?;
        kept.map_err(|why| stop(Letter::I, why))?;
        self.note(format!(
            "{} real block devices read back read-only",
            real.len()
        ));
        Ok(real)
    }

    fn no_sector_was_written(&mut self) -> Result<(), Stop> {
        let said = self
            .rig
            .shell(&written_question(BLOCK_CLASS), 60)
            .map_err(|why| stop(Letter::W, why))?;
        match written_wrong(&said) {
            None => {
                self.note("sectors written or discarded on the real storage: none".into());
                Ok(())
            }
            Some(why) => Err(stop(Letter::W, why)),
        }
    }

    fn the_temperature_holds(&mut self, at: &str) -> Result<(), Stop> {
        if !self.rig.has_thermometer() {
            return Ok(());
        }
        let said = self.ask(TEMPERATURES, 30)?;
        let highest = judge_temperature(&said, self.plan.bounds.hot)?;
        self.hottest = self.hottest.max(Some(highest));
        let seconds = self.began.elapsed().as_secs();
        self.note(format!("{at}: {highest} millidegrees at {seconds} s"));
        Ok(())
    }

    /// Reading only, to bound the day's read-back; only the number is kept.
    fn the_real_storage_is_read(&mut self, real: &[Real]) {
        let mib = self.plan.bounds.speed_read_mib;
        let seconds = real.iter().find(|r| r.name == REAL_NAMES[1]).and_then(|r| {
            self.rig
                .shell(&speed_question(&r.node, mib), 300)
                .ok()
                .and_then(|said| speed_seconds(&said))
        });
        match seconds {
            Some(s) if s > 0.0 => self.note(format!(
                "read {mib} MiB of the real userdata in {s:.2} s: {:.0} MiB/s",
                mib as f64 / s
            )),
            _ => self.note("the real storage's reading speed was not measured".into()),
        }
    }

    fn the_disk_is_made(&mut self, data: u64) -> Result<(), Stop> {
        let plan = self.plan;
        let disk = plan.bounds.boot_mib + data + DISK_EDGES_MIB;
        let (head, tail) =
            gpt(self.rig.work(), &plan.bounds, data).map_err(|why| stop(Letter::I, why))?;
        let losetup = std::fs::read(&plan.losetup).map_err(|e| stop(Letter::I, e.to_string()))?;
        for (bytes, remote) in [
            (&head, "/tmp/try-head"),
            (&tail, "/tmp/try-tail"),
            (&losetup, "/tmp/losetup"),
        ] {
            self.rig
                .push(bytes, remote, plan.push_port)
                .map_err(|why| stop(Letter::I, why))?;
        }
        let seek = disk - 1;
        let said = self.ask(
            &format!(
                "mkdir -p {TRY_DIR} && mount -t tmpfs -o size={size}m surya-try {TRY_DIR} && \
                 truncate -s {disk}M {TRY_DIR}/disk && \
                 dd if=/tmp/try-head of={TRY_DIR}/disk bs=1M conv=notrunc 2>/dev/null && \
                 dd if=/tmp/try-tail of={TRY_DIR}/disk bs=1M seek={seek} conv=notrunc 2>/dev/null && \
                 chmod 755 /tmp/losetup && /tmp/losetup --sector-size {BLOCK} -P --show -f {TRY_DIR}/disk && \
                 rm /tmp/try-head /tmp/try-tail",
                size = disk + 8
            ),
            60,
        )?;
        let device = said
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("/dev/loop"));
        self.note(format!("the try disk is {}", device.unwrap_or("not said")));
        Ok(())
    }

    fn the_target_is_a_loop_device_in_memory(&mut self, data: u64) -> Result<Targets, Stop> {
        let bounds = &self.plan.bounds;
        let said = self.ask(&target_question(BLOCK_CLASS, bounds), 60)?;
        self.rig
            .keep("target.txt", &said)
            .map_err(|why| stop(Letter::I, why))?;
        let targets = judge_target(&said, bounds, data)?;
        self.note(format!(
            "the targets are {} and {}, on a loop device over a file in a tmpfs",
            targets.boot, targets.data
        ));
        Ok(targets)
    }

    /// The declaration and the images in the run's folder, the tool's plan made of them, and both read for a real
    /// name before the tool is told to run.
    fn the_tool_is_handed(&mut self, data: u64) -> Result<(), Stop> {
        let failed = |why: String| stop(Letter::U, why);
        let work = self.rig.work();
        let declared = declaration(self.plan, data).map_err(failed)?;
        judge_handed("the declaration", &declared)?;
        std::fs::write(work.join("device.toml"), &declared).map_err(|e| failed(e.to_string()))?;
        image_set(self.plan, &work.join("set")).map_err(failed)?;
        let mut child = self
            .rig
            .tool(
                &[
                    "plan",
                    "now",
                    "--device",
                    "device.toml",
                    "--set",
                    "set/image-set.json",
                ],
                "tool-plan.log",
            )
            .map_err(failed)?;
        let status = child.wait().map_err(|e| failed(e.to_string()))?;
        if !status.success() {
            return Err(failed(format!(
                "the tool made no plan: {}",
                self.tail("tool-plan.log")
            )));
        }
        let made = work.join("set/install-write.toml");
        let made = std::fs::read_to_string(&made).map_err(|e| failed(e.to_string()))?;
        judge_handed("the tool's plan", &made)?;
        self.note("neither the declaration nor the tool's plan names a real partition".into());
        Ok(())
    }

    fn tail(&self, log: &str) -> String {
        let said = std::fs::read_to_string(self.rig.work().join(log)).unwrap_or_default();
        let lines: Vec<&str> = said.lines().collect();
        lines[lines.len().saturating_sub(6)..].join("\n")
    }

    /// The bounds that are read again before each partition is written.
    fn before_a_write(&mut self, which: &str) -> Result<(), Stop> {
        let real = self.the_real_storage_is_locked(false)?;
        judge_no_try_name(&real, &self.plan.bounds)?;
        self.no_sector_was_written()?;
        self.the_temperature_holds(&format!("before {which}"))
    }

    fn start_tool(&self, partition: &str, log: &str) -> Result<Tool, Stop> {
        self.rig
            .tool(
                &[
                    "run",
                    "now",
                    "--plan",
                    "set/install-write.toml",
                    "--partition",
                    partition,
                ],
                log,
            )
            .map(Tool)
            .map_err(|why| stop(Letter::U, why))
    }

    /// The tool keeps the lease while it runs; ours is taken up again as soon as it ends.
    fn the_tool_writes(&mut self, partition: &str, log: &str) -> Result<(), Stop> {
        let off = self.rig.let_go();
        self.rig.say(&format!("  {off}"));
        let began = Instant::now();
        let status = self
            .start_tool(partition, log)?
            .0
            .wait()
            .map_err(|e| stop(Letter::U, e.to_string()))?;
        // before the lease: a tool that failed restarts W itself
        if !status.success() {
            return Err(stop(
                Letter::U,
                format!("the tool did not write {partition}: {}", self.tail(log)),
            ));
        }
        self.rig.hold().map_err(|why| stop(Letter::I, why))?;
        self.note(format!(
            "the tool wrote {partition} and read it back in {} s",
            began.elapsed().as_secs()
        ));
        Ok(())
    }

    /// Read by this program itself, past the kernel's cache.
    fn the_partition_holds(&mut self, node: &str, image: &Path) -> Result<(), Stop> {
        let bytes = std::fs::read(image).map_err(|e| stop(Letter::I, e.to_string()))?;
        let said = self.ask(
            &format!(
                "blockdev --flushbufs /dev/{node}; head -c {} /dev/{node} | sha256sum",
                bytes.len()
            ),
            120,
        )?;
        if !says_sum(&said, &sha256_of(&bytes)) {
            return Err(stop(
                Letter::U,
                format!("{node} does not hold {}", image.display()),
            ));
        }
        self.note(format!(
            "{node} holds {} bytes equal to the image",
            bytes.len()
        ));
        Ok(())
    }

    fn received_bytes(&self) -> Result<u64, Stop> {
        Ok(received(&self.ask("cat /proc/net/dev", 30)?))
    }

    fn the_tool_is_ended_in_the_middle(
        &mut self,
        stage: Stage,
        targets: &Targets,
    ) -> Result<(), Stop> {
        let plan = self.plan;
        let half = std::fs::metadata(&plan.rootfs)
            .map_err(|e| stop(Letter::I, e.to_string()))?
            .len()
            / 2;
        let off = self.rig.let_go();
        self.rig.say(&format!("  {off}"));
        let before = self.received_bytes()?;
        let mut tool = self.start_tool(&plan.bounds.try_data.clone(), "tool-data.log")?;
        let began = Instant::now();
        let sent = loop {
            let sent = self.received_bytes()?.saturating_sub(before);
            if let Ok(Some(status)) = tool.0.try_wait() {
                return Err(stop(
                    Letter::I,
                    format!(
                        "the tool ended ({status}) before the middle: {}",
                        self.tail("tool-data.log")
                    ),
                ));
            }
            if sent >= half {
                break sent;
            }
            if began.elapsed().as_secs() > plan.half_wait {
                return Err(stop(Letter::I, format!("{sent} bytes arrived, not half")));
            }
            std::thread::sleep(Duration::from_millis(300));
        };
        let ended_how = match stage {
            Stage::Cut => tool.0.kill().map(|()| "killed"),
            _ => signal(&tool.0, "STOP").map(|()| "stopped, its connections open"),
        }
        .map_err(|e| stop(Letter::I, e.to_string()))?;
        let ended_at = Instant::now();
        self.note(format!(
            "the tool was {ended_how} with {sent} bytes of the data sent"
        ));
        let seen = self.after_the_tool(targets);
        // no lease is renewed from here: W must restart by itself
        let home = seen.and_then(|()| {
            self.rig
                .come_home(plan.reach + plan.back_wait)
                .map_err(|why| stop(Letter::H, why))
        });
        drop(tool);
        let (_, at) = home?;
        self.notes.home = true;
        self.note(format!(
            "with nothing renewing its lease, {} s after the tool was {ended_how} the phone was {}",
            ended_at.elapsed().as_secs(),
            at.words()
        ));
        Ok(())
    }

    /// Read within the lease's reach: what the try disk holds, and that the real storage is as it was.
    fn after_the_tool(&mut self, targets: &Targets) -> Result<(), Stop> {
        let data = &targets.data;
        let said = self.ask(
            &format!("blockdev --flushbufs /dev/{data}; head -c {MIB} /dev/{data} | sha256sum"),
            60,
        )?;
        if !says_sum(&said, &sha256_of(&vec![0; MIB as usize])) {
            return Err(stop(
                Letter::U,
                "the data partition's first MiB is not zeros: a half written partition could pass for an image",
            ));
        }
        self.note("the data partition's first MiB is zeros: it reads as no image".into());
        let d_image = self.plan.d_image.clone();
        self.the_partition_holds(&targets.boot, &d_image)?;
        self.at_the_end()
    }

    fn at_the_end(&mut self) -> Result<(), Stop> {
        self.the_real_storage_is_locked(false)?;
        self.no_sector_was_written()?;
        self.the_temperature_holds("at the end")
    }
}

/// The write tool as a program of the lab machine: ended with the run, whatever ends it. One left behind would go on
/// writing the try disk and renewing the lease that brings the phone home.
struct Tool(Child);

impl Drop for Tool {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A signal to the tool's process.
fn signal(tool: &Child, name: &str) -> std::io::Result<()> {
    let status = Command::new("kill")
        .args([format!("-{name}"), tool.id().to_string()])
        .status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| std::io::Error::other(format!("kill -{name}: {status}")))
}

/// The GPT of the try disk, made on the lab machine for blocks of [`BLOCK`] bytes: the disk's first and last MiB.
pub fn gpt(work: &Path, bounds: &Bounds, data: u64) -> Result<(Vec<u8>, Vec<u8>), String> {
    let file = work.join("try-disk.img");
    let at = |e: std::io::Error| format!("{}: {e}", file.display());
    let size = (bounds.boot_mib + data + DISK_EDGES_MIB) * MIB;
    File::create(&file)
        .and_then(|f| f.set_len(size))
        .map_err(at)?;
    let mut child = Command::new("sfdisk")
        .args(["-q", "--sector-size"])
        .arg(BLOCK.to_string())
        .arg(&file)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("sfdisk: {e}"))?;
    let script = format!(
        "label: gpt\nsize={}MiB, name={}\nsize={data}MiB, name={}\n",
        bounds.boot_mib, bounds.try_boot, bounds.try_data
    );
    child
        .stdin
        .take()
        .ok_or("sfdisk's input")?
        .write_all(script.as_bytes())
        .map_err(at)?;
    if !child.wait().map_err(at)?.success() {
        return Err("sfdisk made no table".into());
    }
    let mut disk = File::open(&file).map_err(at)?;
    let (mut head, mut tail) = (vec![0; MIB as usize], vec![0; MIB as usize]);
    disk.read_exact(&mut head).map_err(at)?;
    disk.seek(SeekFrom::Start(size - MIB)).map_err(at)?;
    disk.read_exact(&mut tail).map_err(at)?;
    std::fs::remove_file(&file).map_err(at)?;
    Ok((head, tail))
}

/// The copy of device.toml the tool reads: the phone's own `[install]`, with the writes declared on the try names
/// alone, and no `[procedures]`, which the tool does not read.
pub fn declaration(plan: &Plan, data_mib: u64) -> Result<String, String> {
    use toml::{Table, Value};
    let table = |pairs: Vec<(&str, Value)>| {
        Value::Table(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    };
    let text = |v: &str| Value::String(v.into());
    let path = |v: &Path| Value::String(v.display().to_string());
    let bytes = |mib: u64| Value::Integer(i64::try_from(mib * MIB).unwrap_or(i64::MAX));
    let bounds = &plan.bounds;
    let mut device: Table =
        toml::from_str(&plan.declaration).map_err(|e| format!("device.toml: {e}"))?;
    device.remove("procedures");
    let install = device
        .get_mut("install")
        .and_then(Value::as_table_mut)
        .ok_or("device.toml has no [install]")?;
    if let Some(back_on) = &plan.back_on {
        install
            .get_mut("way_back")
            .and_then(Value::as_table_mut)
            .ok_or("device.toml has no [install.way_back]")?
            .insert(
                "back_on".into(),
                Value::Array(back_on.iter().map(|w| text(w)).collect()),
            );
    }
    let write = table(vec![
        (
            "allow",
            Value::Array(vec![text(&bounds.try_boot), text(&bounds.try_data)]),
        ),
        ("port", Value::Integer(plan.tool_port.into())),
        ("send_wait", Value::Integer(plan.tool_wait.into())),
        ("stall_wait", Value::Integer(60)),
        ("wait", Value::Integer(plan.tool_wait.into())),
        ("ready_log", text("lpoco-lease-petter: GUARDED: ")),
        (
            "way_back_files",
            Value::Array(vec![table(vec![
                ("file", path(&plan.d_image)),
                ("sha256", text(&plan.d_sha256)),
                ("partlabel", text(&bounds.try_boot)),
            ])]),
        ),
        (
            "writer",
            table(vec![
                ("file", path(&plan.writer)),
                ("sha256", text(&plan.writer_sha256)),
                ("lease", text(LEASE)),
            ]),
        ),
        (
            "partition",
            Value::Array(vec![
                table(vec![
                    ("write", text("boot")),
                    ("partlabel", text(&bounds.try_boot)),
                    ("size", bytes(bounds.boot_mib)),
                ]),
                table(vec![
                    ("write", text("rootfs")),
                    ("partlabel", text(&bounds.try_data)),
                    ("size", bytes(data_mib)),
                    ("discard", Value::Boolean(true)),
                    ("ext4_label", text(&plan.ext4_label)),
                    // a disk in memory: the tool must be told, and there is nothing to put back
                    ("nothing_puts_it_back", Value::Boolean(true)),
                ]),
            ]),
        ),
    ]);
    install.insert("partition_write".into(), write);
    toml::to_string(&device).map_err(|e| format!("the copy of device.toml: {e}"))
}

/// The writer's lease, by the name `[install.lease]` gives it; the set's image has that name.
const LEASE: &str = "surya-root";

/// The set the tool writes from: D as `boot`, the day's root image as `rootfs`, and a stand-in for the archive the
/// tool's other plan asks for.
pub fn image_set(plan: &Plan, set: &Path) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", set.display());
    std::fs::create_dir_all(set).map_err(at)?;
    std::fs::copy(&plan.d_image, set.join("boot.img")).map_err(at)?;
    std::fs::copy(&plan.rootfs, set.join("rootfs.img")).map_err(at)?;
    std::fs::write(
        set.join("root.tar.gz"),
        b"a stand-in for the root's archive",
    )
    .map_err(at)?;
    let entry = |name: &str, file: &str, format: &str| -> Result<serde_json::Value, String> {
        let bytes = std::fs::read(set.join(file)).map_err(at)?;
        Ok(serde_json::json!({
            "name": name, "filename": file, "format": format,
            "size": bytes.len(), "sha256": sha256_of(&bytes),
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
    std::fs::write(set.join("image-set.json"), described.to_string()).map_err(at)
}

#[cfg(test)]
#[path = "try_write_course_tests.rs"]
mod tests;
