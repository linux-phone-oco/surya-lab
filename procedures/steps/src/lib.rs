//! surya's own steps for the procedures in `procedures/`: what only this phone needs (the pmicwdt kernel, the
//! bite, the standby current; what is read off it before the wipe). Whatever a second device would need too lives
//! in lpoco-attended's step library. Nothing here reads like a procedure; the procedure file does.

pub mod checks;
pub mod cpio;
pub mod from_memory;
pub mod from_memory_rig;
pub mod keep;
pub mod petter;
pub mod ramdisk;
pub mod reach;
pub mod read_off;
pub mod root;
pub mod session;
pub mod small_image;
pub mod visit;

/// The runner the entry files are written on, at the one release this crate's Cargo.toml pins.
pub use lpoco_attended;
