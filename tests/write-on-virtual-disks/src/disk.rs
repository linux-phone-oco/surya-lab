//! The virtual disks: the LUNs `boot` and `userdata` sit on, as sparse files with surya's partition names and sizes
//! and made-up contents, and what is read off them afterwards. The partition table is `sfdisk`'s, the root image
//! `mkfs.ext4`'s, its type and label `blkid`'s.

use crate::cases::DiskAs;
use crate::layout::{Lun, Part};
use crate::states::{boot_holds, userdata_holds, State, LABEL};
use rustix::fs::{seek, SeekFrom};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// UFS's sector; the virtual disks say the same.
pub const SECTOR: u64 = 4096;
const MIB: u64 = 1 << 20;
/// The image in `boot` today is U-Boot: the made-up one is as long.
const OLD_BOOT: usize = 630_784;
/// Head of surya's old `userdata`, captured (lab-tools root-finder/tests/fixtures/SOURCES.md): a partition table.
const OLD_USERDATA_HEAD: &[u8] = include_bytes!("../tests/fixtures/head-old-userdata.bin");

/// The files given to be written, held in memory to compare with.
pub struct Files {
    pub boot: PathBuf,
    pub boot_bytes: Vec<u8>,
    pub root: PathBuf,
    pub root_bytes: Vec<u8>,
}

/// Made-up bytes, the same for the same seed, none of them zero.
fn made_up(len: usize, seed: &str) -> Vec<u8> {
    let mut block = Sha256::digest(seed.as_bytes());
    let mut bytes = Vec::with_capacity(len + 32);
    while bytes.len() < len {
        bytes.extend(block.iter().map(|b| b | 1));
        block = Sha256::digest(block);
    }
    bytes.truncate(len);
    bytes
}

fn run(command: &mut Command) -> Result<Vec<u8>, String> {
    let done = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "{command:?}: {}",
            String::from_utf8_lossy(&done.stderr)
        ));
    }
    Ok(done.stdout)
}

fn said<E: std::fmt::Display>(of: &Path) -> impl FnOnce(E) -> String + '_ {
    move |e| format!("{}: {e}", of.display())
}

/// A root filesystem of the right shape: ext4 of that label with some data, `mib` MiB.
pub fn labelled_root(dir: &Path, label: &str, mib: u64) -> Result<PathBuf, String> {
    let stage = dir.join("stage");
    std::fs::create_dir_all(&stage).map_err(said(&stage))?;
    let data = stage.join("data");
    std::fs::write(&data, made_up((mib * MIB / 2) as usize, label)).map_err(said(&data))?;
    let image = dir.join(format!("root-{label}.img"));
    run(Command::new("mkfs.ext4")
        .args(["-q", "-F", "-b", "4096", "-L", label, "-d"])
        .arg(&stage)
        .arg(&image)
        .arg(format!("{mib}M")))?;
    std::fs::remove_dir_all(&stage).map_err(said(&stage))?;
    Ok(image)
}

impl Files {
    /// The boot image is D's; the root is `root`, or a made-up one.
    pub fn make(dir: &Path, boot: &Path, root: Option<&Path>) -> Result<Files, String> {
        let root = match root {
            Some(path) => path.to_path_buf(),
            None => labelled_root(dir, LABEL, 32)?,
        };
        Ok(Files {
            boot: boot.into(),
            boot_bytes: std::fs::read(boot).map_err(said(boot))?,
            root_bytes: std::fs::read(&root).map_err(said(&root))?,
            root,
        })
    }
}

/// The root of an earlier install: our label, and other bytes than the root to be written, early and late.
fn another_root(root: &[u8]) -> Vec<u8> {
    let mut other = root.to_vec();
    for at in [512 << 10, root.len() / 2] {
        if let Some(byte) = other.get_mut(at) {
            *byte = !*byte;
        }
    }
    other
}

/// A neighbour is filled, so that a byte written over any of it shows, zeros among them: whole, or where it is
/// larger than twice this, this much at its beginning and at its end, where an overrun lands.
const FILLED: u64 = 64 * MIB;

/// Fill a partition that is not a target.
fn fill(file: &File, offset: u64, bytes: u64, name: &str) -> std::io::Result<()> {
    let block = made_up(MIB as usize, name);
    let stretches = if bytes <= 2 * FILLED {
        vec![(offset, bytes)]
    } else {
        vec![(offset, FILLED), (offset + bytes - FILLED, FILLED)]
    };
    for (from, length) in stretches {
        let mut done = 0;
        while done < length {
            let now = (length - done).min(MIB);
            file.write_all_at(&block[..now as usize], from + done)?;
            done += now;
        }
    }
    Ok(())
}

/// Where a partition lies.
#[derive(Debug, Clone)]
pub struct Slot {
    pub lun: usize,
    pub offset: u64,
    pub bytes: u64,
}

pub struct Disks {
    pub luns: Vec<PathBuf>,
    /// the two targets where the phone has them, whatever the case made of their names
    pub boot: Slot,
    pub userdata: Slot,
    /// the partition the table puts just before `boot`; the bytes between the two belong to neither
    pub before_boot: Slot,
    /// what the two held before anything, as far as the files to write reach
    old_boot: Vec<u8>,
    old_userdata: Vec<u8>,
    /// every partition by the name it has on the phone
    named: std::collections::BTreeMap<String, Slot>,
}

/// The layout as the case changes it.
fn changed(luns: &[Lun], disk: DiskAs) -> Vec<Lun> {
    let mut luns = luns.to_vec();
    let boot_lun = luns
        .iter()
        .position(|lun| lun.parts.iter().any(|p| p.name == "boot"));
    for part in luns.iter_mut().flat_map(|lun| &mut lun.parts) {
        if part.name == "userdata" {
            match disk {
                DiskAs::UserdataShort => part.bytes -= MIB,
                DiskAs::UserdataAbsent => part.name = "userdata-gone".into(),
                _ => {}
            }
        }
    }
    if disk == DiskAs::UserdataTwice {
        if let Some(at) = boot_lun {
            luns[at].parts.push(Part {
                name: "userdata".into(),
                bytes: MIB,
                stand_in: true,
            });
        }
    }
    luns
}

/// One LUN's file with its table; where each partition landed, in the table's order.
fn table(file: &Path, lun: &Lun) -> Result<Vec<(u64, u64)>, String> {
    let room: u64 = lun.parts.iter().map(|p| p.bytes.div_ceil(MIB) + 1).sum();
    File::create(file)
        .and_then(|f| f.set_len((room + 4) * MIB))
        .map_err(said(file))?;
    let mut script = String::from("label: gpt\n");
    for part in &lun.parts {
        script.push_str(&format!(
            "size={}, name=\"{}\"\n",
            part.bytes.div_ceil(SECTOR),
            part.name
        ));
    }
    let sector = SECTOR.to_string();
    let mut sfdisk = Command::new("sfdisk")
        .args(["--quiet", "--sector-size", &sector])
        .arg(file)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("sfdisk: {e}"))?;
    sfdisk
        .stdin
        .take()
        .expect("piped")
        .write_all(script.as_bytes())
        .map_err(|e| format!("sfdisk: {e}"))?;
    if !sfdisk.wait().map_err(|e| format!("sfdisk: {e}"))?.success() {
        return Err(format!("sfdisk refused the table of {}", file.display()));
    }
    let json = run(Command::new("sfdisk")
        .args(["--json", "--sector-size", &sector])
        .arg(file))?;
    let json: serde_json::Value =
        serde_json::from_slice(&json).map_err(|e| format!("sfdisk --json: {e}"))?;
    json["partitiontable"]["partitions"]
        .as_array()
        .ok_or("sfdisk --json lists no partition")?
        .iter()
        .map(|p| match (p["start"].as_u64(), p["size"].as_u64()) {
            (Some(start), Some(size)) => Ok((start * SECTOR, size * SECTOR)),
            _ => Err("sfdisk --json: a partition without start or size".to_string()),
        })
        .collect()
}

/// The stretches of the file that hold data; the rest are holes, which read as zeros.
fn extents(file: &File, from: u64, to: u64) -> Result<Vec<(u64, u64)>, String> {
    let mut found = Vec::new();
    let mut at = from;
    while at < to {
        let data = match seek(file, SeekFrom::Data(at)) {
            Ok(data) => data,
            Err(rustix::io::Errno::NXIO) => break,
            Err(e) => return Err(format!("seek: {e}")),
        };
        if data >= to {
            break;
        }
        let hole = seek(file, SeekFrom::Hole(data)).map_err(|e| format!("seek: {e}"))?;
        found.push((data, hole.min(to)));
        at = hole;
    }
    Ok(found)
}

/// Each block of 4 KiB in `from..to` that is not all zeros.
fn blocks(path: &Path, from: u64, to: u64, mut each: impl FnMut(u64, &[u8])) -> Result<(), String> {
    let file = File::open(path).map_err(said(path))?;
    let mut block = [0u8; SECTOR as usize];
    for (start, end) in extents(&file, from, to)? {
        let mut at = start - start % SECTOR;
        while at < end {
            let low = at.max(from);
            let len = (at + SECTOR).min(to).saturating_sub(low) as usize;
            file.read_exact_at(&mut block[..len], low)
                .map_err(said(path))?;
            if block[..len].iter().any(|b| *b != 0) {
                each(low, &block[..len]);
            }
            at += SECTOR;
        }
    }
    Ok(())
}

/// One sum over every byte of the stretch of `bytes` from `offset`.
pub fn sum_of(path: &Path, offset: u64, bytes: u64) -> Result<String, String> {
    let mut sum = Sha256::new();
    blocks(path, offset, offset + bytes, |at, block| {
        sum.update(at.to_le_bytes());
        sum.update(block);
    })?;
    Ok(sum.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

impl Disks {
    pub fn make(dir: &Path, layout: &[Lun], as_: DiskAs, files: &Files) -> Result<Disks, String> {
        let layout_as = changed(layout, as_);
        let (mut luns, mut boot, mut userdata) = (Vec::new(), None, None);
        let mut before_boot = None;
        let mut named = std::collections::BTreeMap::new();
        for (number, (lun, was)) in layout_as.iter().zip(layout).enumerate() {
            let file = dir.join(format!("lun{number}.img"));
            let places = table(&file, lun)?;
            let open = OpenOptions::new()
                .write(true)
                .open(&file)
                .map_err(said(&file))?;
            let put = |bytes: &[u8], at: u64| open.write_all_at(bytes, at).map_err(said(&file));
            let mut previous = None;
            for (index, (part, (offset, bytes))) in lun.parts.iter().zip(places).enumerate() {
                let slot = Slot {
                    lun: number,
                    offset,
                    bytes,
                };
                let before = previous.replace(slot.clone());
                // the name it has on the phone, whatever the case renamed it to
                let name = was.parts.get(index).map(|p| p.name.as_str());
                if let Some(name) = name {
                    named.insert(name.to_string(), slot.clone());
                }
                if !matches!(name, Some("boot" | "userdata")) {
                    fill(&open, offset, bytes, &part.name).map_err(said(&file))?;
                }
                match name {
                    Some("boot") => {
                        let mut old = made_up(OLD_BOOT.min(bytes as usize), "old boot");
                        old[..8].copy_from_slice(b"ANDROID!");
                        put(&old, offset)?;
                        boot = Some(slot);
                        before_boot = before;
                    }
                    Some("userdata") => {
                        if as_.userdata_holds_a_root() {
                            // a second install: what lies there is a root of ours, not the one to be written
                            put(&another_root(&files.root_bytes), offset)?;
                        } else {
                            let mut head = made_up(MIB as usize, "old userdata");
                            head[..OLD_USERDATA_HEAD.len()].copy_from_slice(OLD_USERDATA_HEAD);
                            put(&head, offset)?;
                        }
                        put(
                            &made_up(MIB as usize, "old backup table"),
                            offset + bytes - MIB,
                        )?;
                        userdata = Some(slot);
                    }
                    _ => {}
                }
            }
            luns.push(file);
        }
        let mut disks = Disks {
            luns,
            boot: boot.ok_or("the layout holds no boot")?,
            userdata: userdata.ok_or("the layout holds no userdata")?,
            before_boot: before_boot.ok_or("no partition lies before boot")?,
            old_boot: Vec::new(),
            old_userdata: Vec::new(),
            named,
        };
        disks.old_boot = disks.head(&disks.boot, files.boot_bytes.len())?;
        disks.old_userdata = disks.head(&disks.userdata, files.root_bytes.len())?;
        Ok(disks)
    }

    /// Where the partition of that name on the phone lies.
    pub fn slot(&self, name: &str) -> Result<Slot, String> {
        self.named
            .get(name)
            .cloned()
            .ok_or_else(|| format!("the layout holds no {name}"))
    }

    /// The partition's first bytes are these.
    pub fn lay(&self, slot: &Slot, bytes: &[u8]) -> Result<(), String> {
        let path = &self.luns[slot.lun];
        OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|f| f.write_all_at(bytes, slot.offset))
            .map_err(said(path))
    }

    pub(crate) fn head(&self, slot: &Slot, len: usize) -> Result<Vec<u8>, String> {
        let path = &self.luns[slot.lun];
        let mut bytes = vec![0; len.min(slot.bytes as usize)];
        File::open(path)
            .and_then(|f| f.read_exact_at(&mut bytes, slot.offset))
            .map_err(said(path))?;
        Ok(bytes)
    }

    /// Whether the last bytes the order writes to a target are there: the new header of `boot`, the new first MiB of
    /// `userdata`. A look cheap enough to be taken without pause, where the next step follows at once.
    pub fn new_head(&self, slot: &Slot, new: &[u8], head: usize) -> Result<bool, String> {
        let head = head.min(new.len());
        Ok(self.head(slot, head)? == new[..head])
    }

    /// Whether the partition's block of 4 KiB of that number is all zeros.
    pub fn block_is_zero(&self, slot: &Slot, number: u64) -> Result<bool, String> {
        let path = &self.luns[slot.lun];
        let mut block = [0u8; SECTOR as usize];
        File::open(path)
            .and_then(|f| f.read_exact_at(&mut block, slot.offset + number * SECTOR))
            .map_err(said(path))?;
        Ok(block.iter().all(|b| *b == 0))
    }

    /// A disk that reads back something else than was written: one byte of the partition is changed.
    pub fn flip(&self, slot: &Slot, at: u64) -> Result<(), String> {
        let path = &self.luns[slot.lun];
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(said(path))?;
        let mut byte = [0u8; 1];
        file.read_exact_at(&mut byte, slot.offset + at)
            .and_then(|()| file.write_all_at(&[!byte[0]], slot.offset + at))
            .map_err(said(path))
    }

    /// What the first MiB of a target holds, block by block of 4 KiB, against what was to be written there.
    pub fn first_mib(&self, slot: &Slot, new: &[u8]) -> Result<String, String> {
        let block = SECTOR as usize;
        let now = self.head(slot, MIB as usize)?;
        let kind = |number: usize| {
            let is = &now[number * block..(number + 1) * block];
            if is.iter().all(|b| *b == 0) {
                "zeros"
            } else if new.get(number * block..(number + 1) * block) == Some(is) {
                "the new image's"
            } else {
                "something else"
            }
        };
        let count = |what: &str| (0..now.len() / block).filter(|n| kind(*n) == what).count();
        Ok(format!(
            "block 0 holds {}; of the {} blocks of the first MiB: {} zeros, {} the new image's, {} something else",
            kind(0),
            now.len() / block,
            count("zeros"),
            count("the new image's"),
            count("something else")
        ))
    }

    /// What the two targets hold now.
    pub fn state(&self, files: &Files) -> Result<State, String> {
        Ok(State {
            boot: boot_holds(
                &self.head(&self.boot, files.boot_bytes.len())?,
                &self.old_boot,
                &files.boot_bytes,
            ),
            userdata: userdata_holds(
                &self.head(&self.userdata, files.root_bytes.len())?,
                &self.old_userdata,
                &files.root_bytes,
            ),
        })
    }

    /// One sum over everything on both LUNs but the two targets: the neighbours, the gaps, the tables.
    pub fn outside(&self) -> Result<String, String> {
        let mut sum = Sha256::new();
        for (number, path) in self.luns.iter().enumerate() {
            let end = std::fs::metadata(path).map_err(said(path))?.len();
            let mut targets: Vec<&Slot> = [&self.boot, &self.userdata]
                .into_iter()
                .filter(|slot| slot.lun == number)
                .collect();
            targets.sort_by_key(|slot| slot.offset);
            let mut from = 0;
            for (to, next) in targets
                .iter()
                .map(|slot| (slot.offset, slot.offset + slot.bytes))
                .chain([(end, end)])
            {
                blocks(path, from, to, |at, block| {
                    sum.update((number as u64).to_le_bytes());
                    sum.update(at.to_le_bytes());
                    sum.update(block);
                })?;
                from = next;
            }
        }
        Ok(sum.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }

    /// One sum over every byte of `userdata`.
    pub fn userdata_sum(&self) -> Result<String, String> {
        let slot = &self.userdata;
        sum_of(&self.luns[slot.lun], slot.offset, slot.bytes)
    }

    /// Whether `userdata` holds nothing past its first `len` bytes.
    pub fn nothing_past(&self, len: u64) -> Result<bool, String> {
        let slot = &self.userdata;
        let mut nothing = true;
        blocks(
            &self.luns[slot.lun],
            slot.offset + len,
            slot.offset + slot.bytes,
            |_, _| nothing = false,
        )?;
        Ok(nothing)
    }

    /// What blkid says of `userdata`, read past nothing but the file itself.
    pub fn blkid(&self) -> Result<String, String> {
        let slot = &self.userdata;
        let said = Command::new("blkid")
            .args(["-p", "-o", "export", "-O", &slot.offset.to_string()])
            .args(["-S", &slot.bytes.to_string()])
            .arg(&self.luns[slot.lun])
            .output()
            .map_err(|e| format!("blkid: {e}"))?;
        Ok(String::from_utf8_lossy(&said.stdout).into_owned())
    }
}
