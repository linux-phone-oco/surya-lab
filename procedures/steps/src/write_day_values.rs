//! Every value of device.toml the write day's steps use, read once and whole before the first step: one that is
//! missing or of the wrong kind stops a stage with nothing started, never with the writer up.

use crate::reach::declared_path;
use std::path::PathBuf;
use toml::Value;

/// A file and the sum device.toml declares for it.
pub struct Declared {
    pub file: PathBuf,
    pub sha256: String,
}

pub struct Values {
    pub write_runs: PathBuf,
    /// the image `boot` held before any write
    pub kept_boot: Declared,
    pub pack_set: PathBuf,
    pub rootfs_sha256: String,
    pub root_tar_sha256: String,
    /// the parts the proven root waits for before it is written that have no run on this phone yet
    pub unproven: Vec<String>,
    pub d_image: Declared,
    pub image_install: Declared,
    pub serial: String,
    pub net: u64,
    pub d_port: u64,
    pub word: String,
    pub fastboot_wait: u64,
    pub lease_reach: u64,
    pub root_key: String,
    pub root_user: String,
    pub root_address: String,
    /// the partitions image-install may write, from its own declaration: all others must be as they were
    pub written: Vec<String>,
    pub must_be_there: Vec<String>,
    pub vbmeta_flags: u32,
    pub to_fastboot: String,
    pub ask_wait: u64,
    pub sum_wait: u64,
    pub word_wait: u64,
    pub health_wait: u64,
}

/// The values of one declaration, asked by their dotted names.
struct Asked<'a>(&'a mut dyn FnMut(&str) -> Option<Value>);

impl Asked<'_> {
    fn value(&mut self, key: &str) -> Result<Value, String> {
        (self.0)(key).ok_or_else(|| format!("device.toml has no {key}"))
    }

    fn text(&mut self, key: &str) -> Result<String, String> {
        self.value(key)?
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .ok_or_else(|| format!("device.toml: {key} is no text"))
    }

    fn number(&mut self, key: &str) -> Result<u64, String> {
        self.value(key)?
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(|| format!("device.toml: {key} is no number"))
    }

    fn path(&mut self, key: &str) -> Result<PathBuf, String> {
        declared_path(&self.text(key)?)
    }

    /// Words apart, in one string or in an array; none at all is refused, for it would ask for nothing.
    fn words(&mut self, key: &str) -> Result<Vec<String>, String> {
        let words: Vec<String> = match self.value(key)? {
            Value::String(s) => s.split_whitespace().map(str::to_string).collect(),
            Value::Array(a) => a
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        (!words.is_empty())
            .then_some(words)
            .ok_or_else(|| format!("device.toml: {key} names nothing"))
    }
}

/// `dotted` (`a.b.c`) in a table of tables.
pub fn find(root: &Value, dotted: &str) -> Option<Value> {
    dotted
        .split('.')
        .try_fold(root, |at, part| at.get(part))
        .cloned()
}

/// The parts named in `needs` that no `[[composition.part]]` with a `run` is.
fn without_a_run(needs: Vec<String>, composition: &Value) -> Vec<String> {
    let has_run = |name: &str| {
        composition
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c.get("part")?.as_array())
            .flatten()
            .any(|part| {
                part.get("name").and_then(Value::as_str) == Some(name) && part.get("run").is_some()
            })
    };
    needs.into_iter().filter(|name| !has_run(name)).collect()
}

/// Refuses a write of the proven root while it waits for a part.
pub fn may_be_written(unproven: &[String]) -> Result<(), String> {
    unproven.is_empty().then_some(()).ok_or_else(|| {
        format!(
            "the proven root is not to be written yet: {} has no run on this phone (device.toml \
             [procedures.surya-start-root-from-memory] write_needs_proven)",
            unproven.join(", ")
        )
    })
}

impl Values {
    pub fn read(get: &mut dyn FnMut(&str) -> Option<Value>) -> Result<Values, String> {
        let mut a = Asked(get);
        let way_back = a.path("procedures.surya-way-back.files")?;
        Ok(Values {
            write_runs: a.path("procedures.surya-way-back.write_runs")?,
            kept_boot: Declared {
                file: way_back.join(a.text("images.u-boot-huaxing.path")?),
                sha256: a.text("images.u-boot-huaxing.sha256")?,
            },
            pack_set: a.path("procedures.surya-start-root-from-memory.set")?,
            rootfs_sha256: a.text("procedures.surya-start-root-from-memory.rootfs_sha256")?,
            root_tar_sha256: a.text("procedures.surya-start-root-from-memory.root_sha256")?,
            unproven: without_a_run(
                a.words("procedures.surya-start-root-from-memory.write_needs_proven")?,
                &a.value("composition")?,
            ),
            d_image: Declared {
                file: a.path("procedures.surya-default-boot.image")?,
                sha256: a.text("procedures.surya-default-boot.image_sha256")?,
            },
            image_install: Declared {
                file: a.path("procedures.surya-write-day.image_install")?,
                sha256: a.text("procedures.surya-pack-root.image_install_sha256")?,
            },
            serial: a.text("fastboot.serial")?,
            net: a.number("procedures.surya-pack-small-image.net")?,
            d_port: a.number("procedures.surya-way-to-fastboot.port")?,
            word: a.text("procedures.surya-way-to-fastboot.word")?,
            fastboot_wait: a.number("procedures.surya-way-to-fastboot.fastboot_wait")?,
            lease_reach: a.number("install.lease.surya-root.reach")?,
            root_key: a.text("install.root_connection.key")?,
            root_user: a.text("install.root_connection.user")?,
            root_address: a.text("install.root_connection.address")?,
            written: a.words("install.partition_write.allow")?,
            must_be_there: a.words("procedures.surya-write-day.must_be_there")?,
            vbmeta_flags: u32::try_from(a.number("procedures.surya-write-day.vbmeta_flags")?)
                .map_err(|e| e.to_string())?,
            to_fastboot: a.text("procedures.surya-write-day.to_fastboot")?,
            ask_wait: a.number("procedures.surya-write-day.ask_wait")?,
            sum_wait: a.number("procedures.surya-write-day.sum_wait")?,
            word_wait: a.number("procedures.surya-write-day.word_wait")?,
            health_wait: a.number("procedures.surya-write-day.health_wait")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way back of `userdata` is what is on the phone: neither a candidate's pack (`[images.surya-root]`) nor a
    /// candidate taken as the proven root, which a next write takes, moves it.
    #[test]
    fn neither_a_pack_nor_a_new_proven_root_moves_the_way_back() {
        let mut declared = crate::write_declaration::of_the_lab().unwrap();
        declared["images"]["surya-root"]["root_sha256"] = "a candidate's".into();
        declared["procedures"]["surya-start-root-from-memory"]["rootfs_sha256"] =
            "the next proven root's".into();
        let read = Values::read(&mut |key| find(&declared, key)).unwrap();
        let way_back = declared["install"]["partition_write"]["way_back_files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["partlabel"].as_str() == Some("userdata"))
            .unwrap();
        let there = &declared["procedures"]["surya-on-userdata"];
        assert_eq!(read.rootfs_sha256, "the next proven root's");
        assert_eq!(way_back["sha256"], there["rootfs_sha256"]);
        let folder = there["set"].as_str().unwrap().rsplit('/').next().unwrap();
        let file = way_back["file"].as_str().unwrap();
        assert!(file.ends_with(&format!("/{folder}/rootfs.img")), "{file}");
    }

    /// A root is written only where each part the declaration says it waits for has had its run on this phone.
    #[test]
    fn a_root_is_not_written_before_the_parts_it_waits_for_have_their_run() {
        let mut declared = crate::write_declaration::of_the_lab().unwrap();
        declared["procedures"]["surya-start-root-from-memory"]["write_needs_proven"] =
            "boot/restart-word a/part".into();
        let read = Values::read(&mut |key| find(&declared, key)).unwrap();
        let why = may_be_written(&read.unproven).unwrap_err();
        assert!(
            why.contains("a/part") && !why.contains("restart-word"),
            "{why}"
        );
        assert_eq!(may_be_written(&[]), Ok(()));
    }

    #[test]
    fn a_declaration_without_any_value_of_the_day_is_refused() {
        let declared = crate::write_declaration::of_the_lab().unwrap();
        let mut asked = Vec::new();
        let read = Values::read(&mut |key| {
            asked.push(key.to_string());
            find(&declared, key)
        })
        .unwrap();
        assert_eq!(read.written, ["boot", "userdata"]);
        for name in [
            "persist", "modemst1", "modemst2", "fsg", "fsc", "dtbo", "vbmeta", "boot", "userdata",
        ] {
            assert!(read.must_be_there.iter().any(|n| n == name), "{name}");
        }
        assert!(read.to_fastboot.ends_with("--command bootloader"));
        for missing in asked {
            let refused =
                Values::read(&mut |key| (key != missing).then(|| find(&declared, key)).flatten());
            assert!(
                refused.is_err_and(|why| why.contains(&missing)),
                "{missing}"
            );
        }
    }
}
