//! What the two partitions hold, and which moment of procedures/first-write.md that is. Pure: bytes in, a word out.
//! The rules of the write are read here: a partition holds a whole image or none, never half of one with a good
//! header; `userdata` is touched only once `boot` holds its image.

/// What one target partition holds, against what it held before and what is to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// what it held before the write
    Old,
    /// neither, and nothing takes it for an image
    Partial,
    /// the whole file that was to be written
    Whole,
    /// a good header (or our label) over a body that is not the whole image: never acceptable
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub boot: Holds,
    pub userdata: Holds,
}

/// The moments of procedures/first-write.md, order B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Moment {
    M0,
    M1,
    M2,
    M3,
    M4,
    M5,
}

/// The magic a bootloader takes for an image.
const BOOT_MAGIC: &[u8] = b"ANDROID!";

/// `now` and `old` are the partition's first bytes, as many as `new` has.
pub fn boot_holds(now: &[u8], old: &[u8], new: &[u8]) -> Holds {
    if now == new {
        Holds::Whole
    } else if now == old {
        Holds::Old
    } else if now.starts_with(BOOT_MAGIC) {
        Holds::Broken
    } else {
        Holds::Partial
    }
}

/// Whether the bytes begin an ext filesystem with our label: what the finder on D looks for.
pub fn labelled(bytes: &[u8], label: &str) -> bool {
    let field = |at: usize, len: usize| bytes.get(at..at + len);
    let mut name = [0u8; 16];
    name[..label.len().min(16)].copy_from_slice(&label.as_bytes()[..label.len().min(16)]);
    field(0x438, 2) == Some(&[0x53, 0xef]) && field(0x478, 16) == Some(&name)
}

/// The label our root carries (device.toml `[procedures.surya-way-to-fastboot] label`, held to it by `facts`).
pub const LABEL: &str = "debian";

pub fn userdata_holds(now: &[u8], old: &[u8], new: &[u8]) -> Holds {
    if now == new {
        Holds::Whole
    } else if now == old {
        Holds::Old
    } else if labelled(now, LABEL) {
        Holds::Broken
    } else {
        Holds::Partial
    }
}

/// The moment the two partitions are at; none where the order or a partition's wholeness is broken.
/// `done`: the writer has said it wrote all.
pub fn moment(state: State, done: bool) -> Option<Moment> {
    use Holds::{Old, Partial, Whole};
    match (state.boot, state.userdata) {
        (Old, Old) => Some(Moment::M0),
        (Partial, Old) => Some(Moment::M1),
        (Whole, Old) => Some(Moment::M2),
        (Whole, Partial) => Some(Moment::M3),
        (Whole, Whole) if done => Some(Moment::M5),
        (Whole, Whole) => Some(Moment::M4),
        _ => None,
    }
}
