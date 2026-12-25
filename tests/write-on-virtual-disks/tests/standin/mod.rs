//! THE STAND-IN WRITER. Not the write tool and never used by the harness's run: it lays down on plain files what a
//! writer would leave at each moment of procedures/first-write.md, so that the harness's own machinery (what a
//! partition holds, the moment, the judging, D in the virtual machine) is proven without the tool. It writes only
//! regular files inside the folder it is given: never a device node, never a phone.

#![allow(dead_code)] // each test file takes its part of it

use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use write_vm::states::{boot_holds, userdata_holds, Moment, State};

/// Write `bytes` at `offset` of `file`, which must be a regular file inside `dir`.
pub fn write_at(dir: &Path, file: &Path, offset: u64, bytes: &[u8]) {
    let inside = match (file.canonicalize(), dir.canonicalize()) {
        (Ok(file), Ok(dir)) => file.is_file() && file.starts_with(dir),
        _ => false,
    };
    assert!(
        inside,
        "the stand-in writes only files of its own folder, not {}",
        file.display()
    );
    let mut f = std::fs::OpenOptions::new().write(true).open(file).unwrap();
    f.seek(SeekFrom::Start(offset)).unwrap();
    f.write_all(bytes).unwrap();
}

fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed) | 1)
        .collect()
}

pub fn old_boot(len: usize) -> Vec<u8> {
    let mut bytes = pattern(len, 7);
    bytes[..8].copy_from_slice(b"ANDROID!");
    bytes
}

pub fn new_boot(len: usize) -> Vec<u8> {
    let mut bytes = pattern(len, 99);
    bytes[..8].copy_from_slice(b"ANDROID!");
    bytes
}

pub fn old_userdata(len: usize) -> Vec<u8> {
    pattern(len, 3)
}

/// The shape a whole root of ours has where it matters here: the ext4 superblock's magic and its label.
pub fn root_image(len: usize) -> Vec<u8> {
    let mut bytes = pattern(len, 55);
    bytes[0x438..0x43a].copy_from_slice(&[0x53, 0xef]);
    bytes[0x478..0x488].copy_from_slice(b"debian\0\0\0\0\0\0\0\0\0\0");
    bytes
}

const BOOT: usize = 64 << 10;
const ROOT: usize = 2 << 20;
const MIB: usize = 1 << 20;

/// Two plain files standing for the two partitions.
pub struct Disk {
    dir: PathBuf,
}

impl Disk {
    pub fn new(dir: &Path) -> Disk {
        Disk { dir: dir.into() }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn reset(&self) {
        std::fs::write(self.file("boot"), old_boot(BOOT)).unwrap();
        std::fs::write(self.file("userdata"), old_userdata(ROOT)).unwrap();
    }

    fn put(&self, name: &str, offset: usize, bytes: &[u8]) {
        write_at(&self.dir, &self.file(name), offset as u64, bytes);
    }

    /// The write in the decided order, stopped at the moment.
    pub fn leave_at(&self, at: Moment) {
        self.reset();
        let (boot, root) = (new_boot(BOOT), root_image(ROOT));
        if at == Moment::M0 {
            return;
        }
        self.put("boot", 0, &[0; 4096]);
        if at == Moment::M1 {
            return self.put("boot", 4096, &boot[4096..BOOT / 2]);
        }
        self.put("boot", 4096, &boot[4096..]);
        self.put("boot", 0, &boot[..4096]);
        if at == Moment::M2 {
            return;
        }
        self.put("userdata", 0, &vec![0; ROOT]);
        if at == Moment::M3 {
            return self.put("userdata", MIB, &root[MIB..MIB + MIB / 2]);
        }
        self.put("userdata", MIB, &root[MIB..]);
        self.put("userdata", 0, &root[..MIB]);
    }

    /// The order turned round: the header first.
    pub fn leave_header_first(&self) {
        self.reset();
        self.put("boot", 0, &new_boot(BOOT)[..4096]);
    }

    pub fn state(&self) -> State {
        let read = |name: &str| std::fs::read(self.file(name)).unwrap();
        State {
            boot: boot_holds(&read("boot"), &old_boot(BOOT), &new_boot(BOOT)),
            userdata: userdata_holds(&read("userdata"), &old_userdata(ROOT), &root_image(ROOT)),
        }
    }
}
