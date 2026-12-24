//! The ext superblock, read from a node opened for reading only and first set read-only in the kernel.
//! The offsets: linux fs/ext4/ext4.h, `struct ext4_super_block`, at byte 1024.

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

const AT: usize = 1024;
const MAGIC: (usize, [u8; 2]) = (AT + 0x38, [0x53, 0xef]);
const FEATURE_INCOMPAT: usize = AT + 0x60;
const INCOMPAT_RECOVER: u8 = 0x4;
const VOLUME_NAME: std::ops::Range<usize> = AT + 0x78..AT + 0x88;
const HEAD: usize = AT + 1024;

/// linux include/uapi/linux/fs.h: `_IO(0x12, 93)` and `_IO(0x12, 94)`.
const BLKROSET: u32 = 0x125d;
const BLKROGET: u32 = 0x125e;

pub struct Superblock {
    pub label: String,
    /// the journal holds what the filesystem does not yet: it was not left whole
    pub needs_recovery: bool,
}

/// None: the node holds no ext filesystem. An error: it could not be read.
pub fn superblock(node: &Path) -> Result<Option<Superblock>, String> {
    let head = head(node).map_err(|e| format!("{}: {e}", node.display()))?;
    if head[MAGIC.0..MAGIC.0 + 2] != MAGIC.1 {
        return Ok(None);
    }
    let label: Vec<u8> = head[VOLUME_NAME]
        .iter()
        .copied()
        .take_while(|b| *b != 0)
        .collect();
    let label = String::from_utf8(label)
        .map_err(|e| format!("{}: the volume label is not UTF-8: {e}", node.display()))?;
    Ok(Some(Superblock {
        label,
        needs_recovery: head[FEATURE_INCOMPAT] & INCOMPAT_RECOVER != 0,
    }))
}

fn head(node: &Path) -> io::Result<[u8; HEAD]> {
    let mut file = File::open(node)?;
    if file.metadata()?.file_type().is_block_device() {
        set_read_only(&file)?;
    }
    let mut head = [0; HEAD];
    file.read_exact(&mut head)?;
    Ok(head)
}

/// `blockdev --setro`, and asked back: a node that stays writable is not read.
fn set_read_only(file: &File) -> io::Result<()> {
    let one: libc::c_int = 1;
    let mut now: libc::c_int = 0;
    // SAFETY: both ioctls take a pointer to one int, which lives over the call, on an open descriptor.
    let done = unsafe {
        libc::ioctl(file.as_raw_fd(), BLKROSET as _, &one) == 0
            && libc::ioctl(file.as_raw_fd(), BLKROGET as _, &mut now) == 0
    };
    if !done {
        return Err(io::Error::last_os_error());
    }
    if now != 1 {
        return Err(io::Error::other("the node did not become read-only"));
    }
    Ok(())
}
