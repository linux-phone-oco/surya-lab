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

/// A root of ours a write of `userdata` may take: its pack's folder and the sums of its two files.
pub struct Root {
    pub set: PathBuf,
    pub rootfs_sha256: String,
    pub root_tar_sha256: String,
}

pub struct Values {
    pub write_runs: PathBuf,
    /// the proven root ([procedures.surya-start-root-from-memory]), what a write puts on `userdata`
    pub proven: Root,
    /// what `userdata` holds now ([procedures.surya-on-userdata]), what the way back writes
    pub on_userdata: Root,
    pub d_image: Declared,
    pub image_install: Declared,
    pub serial: String,
    pub net: u64,
    pub d_port: u64,
    pub word: String,
    pub fastboot_wait: u64,
    pub lease_reach: u64,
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

    /// The root the table `at` names.
    fn root(&mut self, at: &str) -> Result<Root, String> {
        Ok(Root {
            set: self.path(&format!("{at}.set"))?,
            rootfs_sha256: self.text(&format!("{at}.rootfs_sha256"))?,
            root_tar_sha256: self.text(&format!("{at}.root_sha256"))?,
        })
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

impl Values {
    pub fn read(get: &mut dyn FnMut(&str) -> Option<Value>) -> Result<Values, String> {
        let mut a = Asked(get);
        Ok(Values {
            write_runs: a.path("procedures.surya-way-back.write_runs")?,
            proven: a.root("procedures.surya-start-root-from-memory")?,
            on_userdata: a.root("procedures.surya-on-userdata")?,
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
        assert_eq!(read.proven.rootfs_sha256, "the next proven root's");
        assert_eq!(way_back["sha256"], there["rootfs_sha256"]);
        assert_eq!(
            read.on_userdata.rootfs_sha256,
            there["rootfs_sha256"].as_str().unwrap()
        );

        let folder = there["set"].as_str().unwrap().rsplit('/').next().unwrap();
        let file = way_back["file"].as_str().unwrap();
        assert!(file.ends_with(&format!("/{folder}/rootfs.img")), "{file}");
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
        assert_eq!(read.written, ["userdata"]);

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
