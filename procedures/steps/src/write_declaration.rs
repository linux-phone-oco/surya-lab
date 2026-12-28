//! The declaration a write is planned from: device.toml with write.toml's [install.partition_write] in it. image-install
//! reads one file and plans every write it declares beside an install, so device.toml holds no words for a write: what
//! only starts from memory plans from it alone, and a write brings its own.

use crate::reach::base;
use toml::Value;

/// The write's own file, beside device.toml.
pub const FILE: &str = "write.toml";

/// `[install.partition_write]` of `write` put into `device`, both as their texts. device.toml holding one of its own is
/// refused: there is one declaration of the write.
pub fn composed(device: &str, write: &str) -> Result<Value, String> {
    let read = |name: &str, text: &str| -> Result<Value, String> {
        toml::from_str(text).map_err(|e| format!("{name}: {e}"))
    };
    let mut device = read("device.toml", device)?;
    let mut write = read(FILE, write)?;
    let declared = write
        .get_mut("install")
        .and_then(Value::as_table_mut)
        .and_then(|install| install.remove("partition_write"))
        .ok_or_else(|| format!("{FILE} declares no [install.partition_write]"))?;
    let install = device
        .get_mut("install")
        .and_then(Value::as_table_mut)
        .ok_or("device.toml has no [install]")?;
    match install.insert("partition_write".into(), declared) {
        None => Ok(device),
        Some(_) => Err(format!(
            "device.toml declares [install.partition_write]: it is {FILE}'s alone"
        )),
    }
}

/// The write's declaration from the lab's two files.
pub(crate) fn of_the_lab() -> Result<Value, String> {
    let read = |name: &str| {
        let path = base().join(name);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    composed(&read("device.toml")?, &read(FILE)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// write.toml names the device for its schema; it is the one device.toml is of.
    #[test]
    fn both_files_are_of_one_device() {
        let device = |name: &str| {
            let text = std::fs::read_to_string(base().join(name)).unwrap();
            toml::from_str::<Value>(&text).unwrap()["device"]["codename"].clone()
        };
        assert_eq!(device(FILE), device("device.toml"));
    }
}
