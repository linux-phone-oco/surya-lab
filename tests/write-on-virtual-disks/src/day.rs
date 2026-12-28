//! The day's own questions (procedures/steps write_day.rs), asked of the writer on the virtual disks: before the runs
//! and after them, however they ended. What it says of each written partition must be what the disk's file holds, and
//! no other partition may be said to differ; where the case says so, a byte of one is changed and must be named.

use crate::cases::Case;
use crate::disk::{Disks, Files, Slot};
use crate::facts::{sha256_hex, Facts};
use std::os::unix::fs::FileExt;
use surya_steps::from_memory_rig::{image_connection, Image};
use surya_steps::write_day::{self, Partition, Sum};

/// The partitions written; the virtual disk holds these, their neighbours and a stand-in.
const WRITTEN: [&str; 2] = ["boot", "userdata"];
/// Seconds one question may take in the emulated machine.
const ASK_S: u64 = 900;

pub struct Writer(Image);

impl Writer {
    /// The writer's shell on the virtual machine, its lease kept as the tool keeps it.
    pub fn on(facts: &Facts) -> Result<Writer, String> {
        let net = facts.address.split('.').nth(2).and_then(|n| n.parse().ok());
        let image = Image::new(
            "virtual",
            image_connection(net.ok_or("the writer's address")?, facts.shell_port, 60),
            osfact::lease::Lease {
                path: "/run/surya/lease".into(),
                reach: 115,
                period: 10,
                hard_limit: 4500,
            },
        );
        image.answers(60)?;
        image.hold()?;
        Ok(Writer(image))
    }

    pub fn done(self) {
        let _ = self.0.let_go();
    }

    fn ask(&self, question: &str) -> Result<String, String> {
        self.0.shell(question, ASK_S)
    }

    /// Asked of the disk as its file now is, not of what the writer still holds of it.
    fn ask_the_disk(&self, question: &str) -> Result<String, String> {
        self.ask("sync; echo 3 > /proc/sys/vm/drop_caches")?;
        self.ask(question)
    }

    fn listed(&self) -> Result<Vec<Partition>, String> {
        let must: Vec<String> = WRITTEN.map(String::from).to_vec();
        write_day::partitions(&self.ask(write_day::PARTITIONS)?, &must)
    }

    fn sums(&self, listed: &[Partition]) -> Result<Vec<Sum>, String> {
        listed
            .iter()
            .filter(|p| !WRITTEN.contains(&p.name.as_str()))
            .map(|p| {
                let sha256 = write_day::sum(&self.ask(&write_day::sum_question(&p.node))?)
                    .map_err(|e| format!("{}: {e}", p.name))?;
                Ok(Sum {
                    name: p.name.clone(),
                    sectors: p.sectors,
                    sha256,
                })
            })
            .collect()
    }

    pub fn take(&self) -> Result<Vec<Sum>, String> {
        let sums = self.sums(&self.listed()?)?;
        println!("  the writer summed {} other partitions", sums.len());
        Ok(sums)
    }
}

/// Bytes of one disk's file are replaced; what was there is given back.
fn replace(disks: &Disks, lun: usize, at: u64, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&disks.luns[lun])
        .map_err(|e| e.to_string())?;
    let mut old = vec![0; bytes.len()];
    file.read_exact_at(&mut old, at)
        .map_err(|e| e.to_string())?;
    file.write_all_at(bytes, at).map_err(|e| e.to_string())?;
    Ok(old)
}

/// The start of a vbmeta with flags 3, laid for one question over the start of `userdata` and taken back: the day's
/// question must read it on this writer's own od, and refuse it for other flags.
fn a_vbmeta_header_is_read(
    writer: &Writer,
    disks: &Disks,
    node: &str,
) -> Result<Option<String>, String> {
    let mut header = [0u8; 124];
    header[..4].copy_from_slice(b"AVB0");
    header[123] = 3;
    let slot: &Slot = &disks.userdata;
    let old = replace(disks, slot.lun, slot.offset, &header)?;
    let said = writer.ask_the_disk(&write_day::vbmeta_question(node));
    replace(disks, slot.lun, slot.offset, &old)?;
    let said = said?;
    let right = write_day::vbmeta(&said, 3).is_ok() && write_day::vbmeta(&said, 2).is_err();
    println!("  a vbmeta header with flags 3 laid on userdata: read right {right}");
    Ok((!right).then(|| "the vbmeta question did not read the header".into()))
}

/// What the writer says of the disk after the runs, held against the disk's file. One line for each thing wrong.
pub fn after_the_runs(
    case: &Case,
    writer: &Writer,
    disks: &Disks,
    files: &Files,
    before: &[Sum],
) -> Result<Vec<String>, String> {
    let mut wrong = Vec::new();
    let listed = writer.listed()?;
    // what `--stage compare` and `after` pass or fail by
    let compared = write_day::unchanged(before, &writer.sums(&listed)?);
    println!("  compare, nothing changed: {compared:?}");
    wrong.extend(compared.err());
    for (name, slot, image) in [
        ("boot", &disks.boot, &files.boot_bytes),
        ("userdata", &disks.userdata, &files.root_bytes),
    ] {
        let node = &write_day::named(&listed, name)?.node;
        let question = write_day::proof_question(node, image.len() as u64);
        let said = write_day::sum(&writer.ask(&question)?).is_ok_and(|s| s == sha256_hex(image));
        let holds = disks.head(slot, image.len())? == *image;
        println!("  proof {name}: said equal {said}, the disk holds the image {holds}");
        if said != holds {
            wrong.push(format!("proof {name} is wrong: said {said}"));
        }
    }
    let node = &write_day::named(&listed, "userdata")?.node;
    wrong.extend(a_vbmeta_header_is_read(writer, disks, node)?);
    if case.name == crate::cases::DAY_NEIGHBOUR {
        // the last byte of the partition just before `boot`
        let beside = &disks.before_boot;
        let last = beside.bytes - 1;
        disks.flip(beside, last)?;
        writer.ask_the_disk("true")?;
        let compared = write_day::unchanged(before, &writer.sums(&writer.listed()?)?);
        disks.flip(beside, last)?;
        println!("  compare, a byte beside boot changed: {compared:?}");
        if compared.is_ok() {
            wrong.push("a changed neighbour passed".into());
        }
    }
    Ok(wrong)
}
