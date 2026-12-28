//! surya's own steps for the procedures in `procedures/`: the small image and its start from memory, the Debian
//! root, what is read off the phone before the wipe. Whatever a second device would need too lives in
//! lpoco-attended's step library. Nothing here reads like a procedure; the procedure file does.

pub mod as_built;
pub mod cable;
pub mod cpio;
pub mod default_set;
pub mod ending;
pub mod firmware;
pub mod from_memory;
pub mod from_memory_rig;
pub mod health;
pub mod hour_notes;
pub mod keep;
pub mod kernel_in_root;
pub mod petter;
pub mod proof;
pub mod ramdisk;
pub mod reach;
pub mod read_off;
pub mod repack;
pub mod root;
pub mod root_ending;
pub mod root_hang;
pub mod root_hour;
pub mod root_hung;
pub mod root_power_key;
pub mod root_rebind;
pub mod root_start;
pub mod root_start_rig;
pub mod root_storage;
pub mod root_way_out;
pub mod small_image;
pub mod speaks;
pub mod storage;
pub mod to_fastboot;
pub mod try_write;
pub mod try_write_course;
pub mod try_write_rig;
pub mod visit;
pub mod way_back;
pub mod way_back_rig;
pub mod way_to_fastboot;
pub mod way_to_fastboot_rig;
pub mod write_day;
pub mod write_day_rig;
pub mod write_day_values;
pub mod write_declaration;

/// The text a part places at `path`, read from the part itself: there is no copy of it elsewhere.
pub(crate) fn placed(part: &str, path: &str) -> String {
    let part: toml::Value = toml::from_str(part).expect("a part");
    part["file"]
        .as_array()
        .and_then(|files| files.iter().find(|f| f["path"].as_str() == Some(path)))
        .and_then(|f| f["content"].as_str())
        .unwrap_or_else(|| panic!("the part places no {path}"))
        .to_string()
}

/// The runner the entry files are written on, at the one release this crate's Cargo.toml pins.
pub use lpoco_attended;
