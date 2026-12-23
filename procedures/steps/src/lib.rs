//! surya's own steps for the procedures in `procedures/`: what only this phone needs (the pmicwdt kernel, the
//! bite, the standby current). Whatever a second device would need too lives in lpoco-attended's step library.
//! Nothing here reads like a procedure; the procedure file does.

pub mod checks;
pub mod session;

/// The runner the entry files are written on, at the one release this crate's Cargo.toml pins.
pub use lpoco_attended;
