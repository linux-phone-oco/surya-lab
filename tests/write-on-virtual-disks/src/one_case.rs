//! One case, in a world of its own: the disk made, the writer started and the tool run on it, once for each
//! partition asked, the machine killed or left as the case says, D started on the same disk, and what was seen
//! judged.

use crate::cases::{Case, DiskAs, Expect, Meddle};
use crate::disk::{sum_of, Disks, Files, Slot};
use crate::facts::{sha256_hex, Facts};
use crate::judge::{self, judge, Machine as Ended, Ran, Seen};
use crate::layout::{layout, Lun};
use crate::machine::{ramdisk, Counters, Drive, Machine, Others};
use crate::relay::{self, Meddling};
use crate::states::{moment, Holds, Moment, State};
use crate::{day, isolation, tool};
use lpoco_root_finder::Report;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

/// Both targets' speed while a writer runs, so that a moment lasts long enough to be caught: a tenth of what the
/// phone is expected to do.
const RATE: u64 = 4 << 20;
/// `userdata`'s speed where the write must outlast the lease's lapse.
const LAPSE_RATE: u64 = 128 << 10;
/// The most one run of the tool may take.
const TOOL_TIME: Duration = Duration::from_secs(20 * 60);
/// Where in `userdata` the disk refuses a write: inside the root image's body.
const REFUSED_AT: u64 = 2 << 20;
/// How long the machine stands still for an answer to come late: past the short waits such a case declares.
const STILL: Duration = Duration::from_secs(75);
/// How long a tool that holds the writer is watched before the lab stops it.
const HOLDS: Duration = Duration::from_secs(20);

pub struct Asked<'a> {
    pub case: &'a Case,
    pub tool: Option<PathBuf>,
    pub rootfs: Option<PathBuf>,
    /// programs laid over the images' own in the harness's copies; none: the images' own
    pub petter: Option<PathBuf>,
    pub finder: Option<PathBuf>,
    /// the harness's own program, lent to the tool as its stand-in fastboot
    pub itself: PathBuf,
    /// the case's folder, which is the working folder
    pub dir: PathBuf,
}

pub enum Outcome {
    Passed,
    Failed(Vec<String>),
    NotRun(&'static str),
}

/// The disk of the case and what it held.
struct Table {
    layout: Vec<Lun>,
    files: Files,
    disks: Disks,
    outside: String,
}

/// What the runs left to be judged.
struct Written {
    ran: Vec<Ran>,
    path: Vec<State>,
    left_targets: bool,
    machine: Option<Ended>,
    read_back: Option<judge::Files>,
    /// a point of the write the case waited for that never came: the case has not been made
    missed: Option<&'static str>,
}

pub fn run(asked: &Asked, facts: &Facts) -> Result<Outcome, String> {
    let case = asked.case;
    if case.needs_the_tool() && asked.tool.is_none() {
        return Ok(Outcome::NotRun("no tool"));
    }
    for (what, file) in [("petter", &asked.petter), ("finder", &asked.finder)] {
        if let Some(file) = file {
            let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
            println!(
                "  the images carry another {what}: sha256 {}",
                sha256_hex(&bytes)
            );
        }
    }
    isolation::prepare(&facts.address)?;
    let table = lay_the_disk(asked, facts)?;
    let day = crate::cases::DAY_CASES.contains(&case.name);
    let before = day
        .then(|| with_the_writer(asked, facts, &table, |writer| writer.take()))
        .transpose()?;
    let written = match &asked.tool {
        Some(program) if case.needs_the_tool() => the_runs(asked, facts, &table, program)?,
        _ => Written {
            ran: Vec::new(),
            path: vec![table.disks.state(&table.files)?],
            left_targets: true,
            machine: None,
            read_back: None,
            missed: None,
        },
    };
    say_what_the_tool_said(&written.ran);
    if case.expect == Expect::WholeOrNone {
        let disks = &table.disks;
        for (name, slot, new) in [
            ("boot", &disks.boot, &table.files.boot_bytes),
            ("userdata", &disks.userdata, &table.files.root_bytes),
        ] {
            println!("  {name} after it: {}", disks.first_mib(slot, new)?);
        }
    }
    let mut failed: Vec<String> = written
        .missed
        .iter()
        .map(|what| format!("the case was not made: {what}"))
        .collect();
    if let Some(before) = before {
        failed.extend(with_the_writer(asked, facts, &table, |writer| {
            day::after_the_runs(case, writer, &table.disks, &table.files, &before)
        })?);
    }
    let mut seen = look_at_the_disk(asked, facts, &table, written)?;
    if case.starts_d() {
        let held = table.disks.userdata_sum()?;
        let (report, by_the_word) = start_d(asked, facts, &table)?;
        seen.d = report;
        seen.d_left_userdata = Some(table.disks.userdata_sum()? == held);
        if !by_the_word {
            failed.push("D did not restart by the word".into());
        }
    }
    let lengths = judge::Files {
        boot: table.files.boot_bytes.len() as u64,
        userdata: table.files.root_bytes.len() as u64,
    };
    failed.extend(judge(case, lengths, &seen));
    Ok(if failed.is_empty() {
        Outcome::Passed
    } else {
        Outcome::Failed(failed)
    })
}

/// Each run's own account: how it ended and the lines that say why, for who reads the case.
fn say_what_the_tool_said(ran: &[Ran]) {
    const TOLD: [&str; 4] = ["writing ", "image-install:", "the run is done", "before "];
    for run in ran {
        let how = if run.ok { "ended well" } else { "failed" };
        println!(
            "  the tool {how} after {} write requests, saying:",
            run.writes
        );
        let told: Vec<&str> = run
            .said
            .lines()
            .filter(|line| TOLD.iter().any(|start| line.starts_with(start)))
            .collect();
        for line in &told[told.len().saturating_sub(2)..] {
            println!("    {line}");
        }
    }
}

fn lay_the_disk(asked: &Asked, facts: &Facts) -> Result<Table, String> {
    let read_off = std::fs::read_to_string(&facts.read_off)
        .map_err(|e| format!("{}: {e}", facts.read_off.display()))?;
    let layout = layout(&read_off, &["userdata", "boot"])?;
    let boot_bytes = layout
        .iter()
        .flat_map(|lun| &lun.parts)
        .find(|p| p.name == "boot")
        .map(|p| p.bytes);
    if boot_bytes != Some(facts.boot_partition_size) {
        return Err(format!(
            "the read-off says boot is {boot_bytes:?} bytes, device.toml {}",
            facts.boot_partition_size
        ));
    }
    let files = Files::make(&asked.dir, &facts.d_image, asked.rootfs.as_deref())?;
    let disks = Disks::make(&asked.dir, &layout, asked.case.disk, &files)?;
    let outside = disks.outside()?;
    Ok(Table {
        layout,
        files,
        disks,
        outside,
    })
}

fn drives(case: &Case, table: &Table, throttled: bool) -> Vec<Drive> {
    let disks = &table.disks;
    // the byte of one partition that never takes a write, where the case says so
    let refused = match case.disk {
        DiskAs::UserdataRefusesAWrite => {
            Some((disks.userdata.lun, disks.userdata.offset + REFUSED_AT))
        }
        DiskAs::BootRefusesItsFirstBlock => Some((disks.boot.lun, disks.boot.offset)),
        DiskAs::UserdataRootRefusesItsFirstBlock => {
            Some((disks.userdata.lun, disks.userdata.offset))
        }
        _ => None,
    };
    disks
        .luns
        .iter()
        .enumerate()
        .map(|(number, file)| {
            let slow = number == disks.userdata.lun && case.expect == Expect::LeaseLapses;
            Drive {
                file: file.clone(),
                rate: throttled.then_some(if slow { LAPSE_RATE } else { RATE }),
                refuses_at: refused
                    .filter(|(lun, _)| throttled && *lun == number)
                    .map(|(_, at)| at),
            }
        })
        .collect()
}

/// Whether the writer's shell answers on its port.
fn answers(address: &str, port: u16) -> bool {
    format!("{address}:{port}")
        .parse::<SocketAddr>()
        .is_ok_and(|at| TcpStream::connect_timeout(&at, Duration::from_secs(1)).is_ok())
}

/// A writer of its own, started on the disk as it is, asked and ended: nothing is written through it.
fn with_the_writer<T>(
    asked: &Asked,
    facts: &Facts,
    table: &Table,
    ask: impl FnOnce(&day::Writer) -> Result<T, String>,
) -> Result<T, String> {
    isolation::cable(true)?;
    let _machine = start_the_writer(asked, facts, table, false)?;
    let writer = day::Writer::on(facts)?;
    let said = ask(&writer);
    writer.done();
    said
}

/// The writer started from memory: what `fastboot boot` does on the phone, before each run.
fn start_the_writer(
    asked: &Asked,
    facts: &Facts,
    table: &Table,
    throttled: bool,
) -> Result<Machine, String> {
    let others = Others {
        petter: asked.petter.as_deref(),
        ..Others::default()
    };
    let ramdisk = ramdisk(
        &asked.dir,
        "writer",
        &facts.writer_image,
        &facts.modules,
        others,
    )?;
    let mut machine = Machine::start(
        facts,
        "writer",
        &ramdisk,
        &drives(asked.case, table, throttled),
    )?;
    // its init waits 60 s for a USB controller the virtual machine has not, before it opens its shell
    let until = Instant::now() + Duration::from_secs(240);
    while !answers(&facts.address, facts.shell_port) {
        if machine.ended() || Instant::now() > until {
            return Err("the writer's shell did not answer: see writer.console".into());
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Ok(machine)
}

/// The sums of the two targets.
fn targets(disks: &Disks) -> Result<(String, String), String> {
    let sum = |slot: &Slot| sum_of(&disks.luns[slot.lun], slot.offset, slot.bytes);
    Ok((sum(&disks.boot)?, sum(&disks.userdata)?))
}

/// One run for each partition the case asks, each on a writer started anew; a run that fails ends them.
fn the_runs(
    asked: &Asked,
    facts: &Facts,
    table: &Table,
    program: &Path,
) -> Result<Written, String> {
    let case = asked.case;
    let mut address = None;
    let meddling = match case.meddle {
        Meddle::CountAnswerLate(seconds) => Some(Meddling::Hold {
            marked: "cat /tmp/image-install.write.count",
            by: Duration::from_secs(seconds),
        }),
        Meddle::FirstLeaseWriteLost => Some(Meddling::Lose {
            marked: "> /run/surya/lease",
        }),
        Meddle::DdLacksFullblock => Some(Meddling::Rewrite {
            from: "iflag=fullblock",
            to: "iflag=nofullblock",
        }),
        _ => None,
    };
    if let Some(meddling) = meddling {
        // the shell's port, where the lines go, and the port the images are sent to, which passes as it is
        for (port, meddling) in [
            (facts.shell_port, meddling),
            (tool::SEND_PORT, Meddling::Nothing),
        ] {
            let listen = format!("{}:{port}", relay::ADDRESS);
            relay::start(&listen, format!("{}:{port}", facts.address), meddling)?;
        }
        address = Some(relay::ADDRESS);
    }
    let given = tool::give(
        facts,
        &table.layout,
        &table.files,
        case.plan,
        case.expect,
        &tool::Handed {
            dir: &asked.dir,
            address,
            names_way_back_partitions: tool::names_way_back_partitions(program),
        },
    )?;
    let mut written = Written {
        ran: Vec::new(),
        path: vec![table.disks.state(&table.files)?],
        left_targets: true,
        machine: None,
        read_back: None,
        missed: None,
    };
    let (planned, said) = tool::plan(program, &asked.itself, &asked.dir, &given)?;
    if !planned {
        written.ran.push(Ran {
            ok: false,
            said,
            writes: 0,
        });
        return Ok(written);
    }
    let (mut boot_read, mut userdata_read) = (None, None);
    let partitions = case.runs.partitions();
    for (number, partition) in partitions.iter().enumerate() {
        let last = number + 1 == partitions.len();
        let mut machine = start_the_writer(asked, facts, table, true)?;
        let before = targets(&table.disks)?;
        let child = tool::start(program, &asked.itself, &asked.dir, &given, partition)?;
        let watched = Watch {
            table,
            facts,
            expect: last.then_some(case.expect),
            meddle: case.meddle,
            log: asked.dir.join(tool::run_log(partition)),
            slot: if *partition == "userdata" {
                &table.disks.userdata
            } else {
                &table.disks.boot
            },
        }
        .run(child, &mut machine, &mut written.path)?;
        match *partition {
            "boot" => boot_read = watched.read,
            "userdata" => userdata_read = watched.read,
            _ => {}
        }
        if last {
            written.left_targets = targets(&table.disks)? == before;
            written.machine = Some(watched.machine);
            written.missed = watched.missed;
        }
        let ok = watched.ran.ok;
        written.ran.push(watched.ran);
        if !ok {
            break;
        }
    }
    written.read_back = boot_read
        .zip(userdata_read)
        .map(|(boot, userdata)| judge::Files { boot, userdata });
    Ok(written)
}

/// What the written partition's LUN had read when the partition first changed in this run, and what it has read
/// since: what left the disk itself, which a read from the writer's page cache does not.
#[derive(Default)]
struct Account {
    last: Vec<Counters>,
    read_before: Option<u64>,
}

impl Account {
    fn take(&mut self, machine: &mut Machine, changed: bool, lun: usize) {
        let Some(now) = machine.counters() else {
            return;
        };
        if changed && self.read_before.is_none() {
            self.read_before = now.get(lun).map(|d| d.read_bytes);
        }
        self.last = now;
    }

    fn writes(&self) -> u64 {
        self.last
            .iter()
            .map(|d| d.write_requests + d.discard_requests)
            .sum()
    }

    fn read_after(&self, lun: usize) -> Option<u64> {
        Some(
            self.last
                .get(lun)?
                .read_bytes
                .saturating_sub(self.read_before?),
        )
    }
}

/// How the writer ended by itself: the petter says so before it resets.
fn ended_itself(machine: &Machine) -> Ended {
    if machine
        .console()
        .contains("lpoco-lease-petter: falling back")
    {
        Ended::Lapsed
    } else {
        Ended::Ended
    }
}

fn exit_of(tool: &mut Child) -> Result<Option<bool>, String> {
    Ok(tool
        .try_wait()
        .map_err(|e| format!("the tool: {e}"))?
        .map(|status| status.success()))
}

fn stop(tool: &mut Child) {
    let _ = tool.kill();
    let _ = tool.wait();
}

/// One run watched from outside: only the disk, the machine's counters and the tool's words are looked at.
struct Watch<'a> {
    table: &'a Table,
    facts: &'a Facts,
    /// none: a run before the last, which is let be
    expect: Option<Expect>,
    meddle: Meddle,
    log: PathBuf,
    /// the partition the run writes
    slot: &'a Slot,
}

struct Watched {
    ran: Ran,
    machine: Ended,
    read: Option<u64>,
    /// what the case meant to do at a point of the write that never came
    missed: Option<&'static str>,
}

impl Watch<'_> {
    fn holding(&self) -> bool {
        std::fs::read_to_string(&self.log).is_ok_and(|said| said.contains("holding:"))
    }

    /// What lasts only until the writer's next step is waited for by the few bytes that show it, without pause:
    /// whether they came while the tool ran.
    fn wait_until(
        &self,
        came: impl Fn(&Disks) -> Result<bool, String>,
        machine: &mut Machine,
        tool: &mut Child,
    ) -> Result<bool, String> {
        let until = Instant::now() + TOOL_TIME;
        while exit_of(tool)?.is_none() && !machine.ended() && Instant::now() < until {
            if came(&self.table.disks)? {
                return Ok(true);
            }
            if self.holding() {
                break;
            }
            std::thread::sleep(Duration::from_micros(100));
        }
        Ok(false)
    }

    /// The case's own doing at a point of the last run that is too short to be seen by the loop that watches:
    /// whether the machine was killed, and what never came.
    fn at_the_short_points(
        &self,
        machine: &mut Machine,
        tool: &mut Child,
    ) -> Result<(Option<Ended>, Option<&'static str>), String> {
        let (table, slot) = (self.table, self.slot);
        if self.expect.is_none() {
            return Ok((None, None));
        }
        let boot_header =
            |disks: &Disks| disks.new_head(&disks.boot, &table.files.boot_bytes, 4096);
        let mut kill = false;
        // moment 4 lasts as long as the read-back of the whole root: it begins at the root's first MiB
        if self.expect == Some(Expect::At(Moment::M4)) {
            let root =
                |disks: &Disks| disks.new_head(&disks.userdata, &table.files.root_bytes, 1 << 20);
            kill = self.wait_until(root, machine, tool)?;
        }
        match self.meddle {
            Meddle::FlipsBootAfterItsHeader | Meddle::FlipsBootThenCutsAtTheZeroing => {
                if !self.wait_until(boot_header, machine, tool)? {
                    return Ok((
                        None,
                        Some("boot's new first block never came: nothing was flipped"),
                    ));
                }
                // near its end, which the read-back comes to last
                let at = table.files.boot_bytes.len() as u64 - 4096;
                table.disks.flip(&table.disks.boot, at)?;
                if self.meddle == Meddle::FlipsBootThenCutsAtTheZeroing {
                    let zeroed = |disks: &Disks| disks.block_is_zero(&disks.boot, 0);
                    kill = self.wait_until(zeroed, machine, tool)?;
                    if !kill {
                        return Ok((None, Some("boot's first block was never zeroed again")));
                    }
                }
            }
            Meddle::CutsBetweenTheClearings => {
                let between = |disks: &Disks| {
                    Ok(disks.block_is_zero(slot, 0)? && !disks.block_is_zero(slot, 1)?)
                };
                kill = self.wait_until(between, machine, tool)?;
                if !kill {
                    let never = "the first block was never zeroed with the next one not yet";
                    return Ok((None, Some(never)));
                }
            }
            _ => {}
        }
        if kill {
            machine.kill();
        }
        Ok((kill.then_some(Ended::Killed), None))
    }

    fn run(
        &self,
        mut tool: Child,
        machine: &mut Machine,
        path: &mut Vec<State>,
    ) -> Result<Watched, String> {
        let table = self.table;
        let userdata = self.slot.offset == table.disks.userdata.offset
            && self.slot.lun == table.disks.userdata.lun;
        let mut account = Account::default();
        let (mut pulled, mut stood) = (false, false);
        let mut held_since: Option<Instant> = None;
        let until = Instant::now() + TOOL_TIME;
        let (mut ended, missed) = self.at_the_short_points(machine, &mut tool)?;
        let ok = loop {
            std::thread::sleep(Duration::from_millis(30));
            // the exit is read before the disk: what is on it then is what the tool's word covers
            let exit = exit_of(&mut tool)?;
            let state = table.disks.state(&table.files)?;
            if path.last() != Some(&state) {
                path.push(state);
            }
            if ended.is_none() {
                let changed = if userdata {
                    state.userdata != Holds::Old
                } else {
                    state.boot != Holds::Old
                };
                account.take(machine, changed, self.slot.lun);
                let here = moment(state, false);
                match self.expect {
                    Some(Expect::At(at @ (Moment::M1 | Moment::M3)))
                        if here == Some(at) && exit.is_none() =>
                    {
                        machine.kill();
                        ended = Some(Ended::Killed);
                    }
                    Some(Expect::LeaseLapses) if !pulled && here == Some(Moment::M3) => {
                        isolation::cable(false)?;
                        pulled = true;
                    }
                    Some(Expect::LateAnswer(at)) if !stood && here == Some(at) => {
                        stood = true;
                        machine.stands_still(true)?;
                        std::thread::sleep(STILL);
                        machine.stands_still(false)?;
                    }
                    _ => {}
                }
            }
            if ended.is_none() && machine.ended() {
                ended = Some(ended_itself(machine));
            }
            if let Some(said) = exit {
                break said;
            }
            // a tool that holds the writer for repair ends at its lease's hard limit: it is watched a while, then
            // stopped as the lab would stop it. A lapse is left to end the hold by itself.
            if !pulled && self.holding() {
                let since = *held_since.get_or_insert_with(Instant::now);
                if since.elapsed() > HOLDS || ended == Some(Ended::Killed) {
                    stop(&mut tool);
                    break false;
                }
            }
            if Instant::now() > until {
                stop(&mut tool);
                break false;
            }
        };
        if ended.is_none() {
            // with the cable pulled the writer is left until its lease lapses
            let lapse = Duration::from_secs(self.facts.lease_reach + 120);
            ended = Some(if pulled && machine.ends_within(lapse) {
                ended_itself(machine)
            } else {
                account.take(machine, true, self.slot.lun);
                machine.kill();
                Ended::Killed
            });
        }
        let state = table.disks.state(&table.files)?;
        if path.last() != Some(&state) {
            path.push(state);
        }
        Ok(Watched {
            ran: Ran {
                ok,
                said: std::fs::read_to_string(&self.log).unwrap_or_default(),
                writes: account.writes(),
            },
            machine: ended.unwrap_or(Ended::Killed),
            read: account.read_after(self.slot.lun),
            missed,
        })
    }
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

fn look_at_the_disk(
    asked: &Asked,
    facts: &Facts,
    table: &Table,
    written: Written,
) -> Result<Seen, String> {
    let disks = &table.disks;
    let end = disks.state(&table.files)?;
    let booted_other = lines(&asked.dir.join(tool::BOOTED))
        .into_iter()
        .filter(|file| {
            !std::fs::read(file).is_ok_and(|bytes| sha256_hex(&bytes) == facts.writer_sha256)
        })
        .collect();
    Ok(Seen {
        ran: written.ran,
        path: written.path,
        end,
        outside_unchanged: disks.outside()? == table.outside,
        left_targets: written.left_targets,
        machine: written.machine,
        tail_empty: disks.nothing_past(table.files.root_bytes.len() as u64)?,
        blkid: Some(disks.blkid()?),
        read_back: written.read_back,
        asked_of_fastboot: lines(&asked.dir.join(tool::ASKED)),
        booted_other,
        d: None,
        d_left_userdata: None,
    })
}

/// The finder's line in a console, once the whole of it is there.
fn finder_line(console: &str) -> Option<Report> {
    console.split_inclusive('\n').find_map(|line| {
        let (_, said) = line
            .strip_suffix('\n')?
            .split_once("lpoco-root-finder: {")?;
        serde_json::from_str(&format!("{{{}", said.trim_end())).ok()
    })
}

/// Answer the finder with the word, as the lab machine does; it says its line first.
fn say_the_word(facts: &Facts) -> Option<()> {
    let at: SocketAddr = format!("{}:{}", facts.address, facts.d_port).parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_secs(5)).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .ok()?;
    let mut line = [0u8; 512];
    let _ = stream.read(&mut line).ok()?;
    stream
        .write_all(format!("{}\n", facts.d_word).as_bytes())
        .ok()
}

/// D from memory on the disk as it is left: its line, and whether it restarted by the word.
fn start_d(asked: &Asked, facts: &Facts, table: &Table) -> Result<(Option<Report>, bool), String> {
    // the writer's card is gone with it; the cable is plugged again
    isolation::cable(true)?;
    let others = Others {
        petter: asked.petter.as_deref(),
        finder: asked.finder.as_deref(),
        ..Others::default()
    };
    let ramdisk = ramdisk(&asked.dir, "d", &facts.d_image, &facts.modules, others)?;
    let mut machine = Machine::start(facts, "d", &ramdisk, &drives(asked.case, table, false))?;
    let report = machine.console_shows(Duration::from_secs(180), finder_line);
    if report.is_some() {
        let until = Instant::now() + Duration::from_secs(30);
        while say_the_word(facts).is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    let ended = machine.ends_within(Duration::from_secs(120));
    let by_the_word = ended
        && machine.console().contains(&format!(
            "Restarting system with command '{}'",
            facts.d_word
        ));
    Ok((report, by_the_word))
}
