//! surya's own steps for the procedures in `procedures/`: the small image and its start from memory, the Debian
//! root, what is read off the phone before the wipe. Whatever a second device would need too lives in
//! lpoco-attended's step library. Nothing here reads like a procedure; the procedure file does.

pub mod as_built;
pub mod cpio;
pub mod ending;
pub mod from_memory;
pub mod from_memory_rig;
pub mod keep;
pub mod kernel_in_root;
pub mod petter;
pub mod proof;
pub mod ramdisk;
pub mod reach;
pub mod read_off;
pub mod root;
pub mod root_ending;
pub mod root_hour;
pub mod root_start;
pub mod root_start_rig;
pub mod small_image;
pub mod storage;
pub mod to_fastboot;
pub mod visit;

/// The runner the entry files are written on, at the one release this crate's Cargo.toml pins.
pub use lpoco_attended;
