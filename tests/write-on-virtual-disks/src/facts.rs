//! What device.toml says that the harness needs, and the files on the lab machine it names, each held to its
//! declared sha256. Nothing is typed here that device.toml owns.

use crate::states::LABEL;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The repository this harness lies in.
pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `~/` is the home of whoever runs.
fn home(path: &str) -> Result<PathBuf, String> {
    match path.strip_prefix("~/") {
        Some(rest) => std::env::var_os("HOME")
            .map(|h| Path::new(&h).join(rest))
            .ok_or_else(|| "HOME is not set".into()),
        None => Ok(path.into()),
    }
}

/// One file that puts back what a write overwrites, with the sum device.toml declares of it. The tool checks it.
#[derive(Debug, Clone)]
pub struct WayBack {
    pub file: PathBuf,
    pub sha256: String,
    /// the partition it goes back into (device.toml `[images]`' own words for it)
    pub partlabel: &'static str,
}

#[derive(Debug, Clone)]
pub struct Facts {
    /// `[boot] partition_size`, held against the read-off's size of `boot`
    pub boot_partition_size: u64,
    /// the second small image: the writer is started from its ramdisk
    pub writer_image: PathBuf,
    pub writer_sha256: String,
    /// the image that shows the way to fastboot: it stands for D, and it is the file written to `boot`
    pub d_image: PathBuf,
    pub kernel: PathBuf,
    pub modules: PathBuf,
    /// `[boot] cmdline`, the images' own
    pub cmdline: String,
    /// where the writer answers, and its shell's port
    pub address: String,
    pub shell_port: u16,
    pub d_port: u16,
    pub d_word: String,
    /// seconds after which a lease not taken has lapsed (`[install.lease.surya-root] reach`)
    pub lease_reach: u64,
    pub way_back: Vec<WayBack>,
    pub read_off: PathBuf,
    /// device.toml as it is: the tool is given a copy of it with the write's tables
    pub declaration: String,
}

struct Device(toml::Value);

impl Device {
    fn get(&self, key: &str) -> Result<&toml::Value, String> {
        key.split('.')
            .try_fold(&self.0, |table, part| table.get(part))
            .ok_or_else(|| format!("device.toml says no {key}"))
    }

    fn text(&self, key: &str) -> Result<String, String> {
        self.get(key)?
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| format!("device.toml: {key} is not a string"))
    }

    fn number(&self, key: &str) -> Result<i64, String> {
        self.get(key)?
            .as_integer()
            .ok_or_else(|| format!("device.toml: {key} is not a number"))
    }

    /// The file at `path`, only if it has the sha256 `sum_key` declares.
    fn declared(&self, path: PathBuf, sum_key: &str) -> Result<PathBuf, String> {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if sha256_hex(&bytes) != self.text(sum_key)? {
            return Err(format!(
                "{} has not the sha256 of {sum_key}",
                path.display()
            ));
        }
        Ok(path)
    }

    fn image(&self, table: &str) -> Result<PathBuf, String> {
        let path = home(&self.text(&format!("procedures.{table}.image"))?)?;
        self.declared(path, &format!("procedures.{table}.image_sha256"))
    }
}

/// D, the default boot image, held to the sum device.toml declares (`[procedures.surya-default-boot]`).
pub fn default_boot_image() -> Result<PathBuf, String> {
    let file = repository().join("device.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    Device(toml::from_str(&text).map_err(|e| format!("device.toml: {e}"))?)
        .image("surya-default-boot")
}

/// The newest read-off: the folders are named by their date.
fn newest_read_off(codename: &str) -> Result<PathBuf, String> {
    let root = home(&format!("~/.local/share/devlab/{codename}/read-off"))?;
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&root)
        .map_err(|e| format!("{}: {e}", root.display()))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.join("system.txt").is_file())
        .collect();
    folders.sort();
    folders
        .pop()
        .map(|folder| folder.join("system.txt"))
        .ok_or_else(|| format!("{}: no read-off with a system.txt", root.display()))
}

impl Facts {
    pub fn from_device() -> Result<Facts, String> {
        let file = repository().join("device.toml");
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let device = Device(toml::from_str(&text).map_err(|e| format!("device.toml: {e}"))?);

        let packing = "procedures.surya-pack-small-image";
        let kernel_dir = home(&device.text(&format!("{packing}.root_kernel_dir"))?)?;
        let built = |key: &str| -> Result<PathBuf, String> {
            let path = kernel_dir.join(device.text(&format!("{packing}.{key}"))?);
            device.declared(path, &format!("{packing}.root_{key}_sha256"))
        };

        let d = "procedures.surya-way-to-fastboot";
        for (key, must) in [("partition", "userdata"), ("label", LABEL)] {
            let is = device.text(&format!("{d}.{key}"))?;
            if is != must {
                return Err(format!("{d}.{key} is {is}, the harness judges {must}"));
            }
        }

        let port = |key: &str| -> Result<u16, String> {
            u16::try_from(device.number(key)?).map_err(|_| format!("device.toml: {key} is no port"))
        };
        let codename = device.text("device.codename")?;
        let kept = home(&format!("~/.local/share/devlab/{codename}/way-back"))?;
        let way_back = [
            ("images.u-boot-huaxing", "boot"),
            ("images.nura-stock", "userdata"),
        ]
        .into_iter()
        .map(|(image, partlabel)| {
            Ok(WayBack {
                file: kept.join(device.text(&format!("{image}.path"))?),
                sha256: device.text(&format!("{image}.sha256"))?,
                partlabel,
            })
        })
        .collect::<Result<_, String>>()?;
        Ok(Facts {
            boot_partition_size: u64::try_from(device.number("boot.partition_size")?)
                .map_err(|_| "boot.partition_size is negative".to_string())?,
            writer_image: device.image("surya-start-root-from-memory")?,
            writer_sha256: device.text("procedures.surya-start-root-from-memory.image_sha256")?,
            d_image: device.image("surya-way-to-fastboot")?,
            kernel: built("kernel")?,
            modules: built("modules")?,
            cmdline: device.text("boot.cmdline")?,
            address: device.text("install.connection.address")?,
            shell_port: port("install.connection.shell_port")?,
            d_port: port(&format!("{d}.port"))?,
            d_word: device.text(&format!("{d}.word"))?,
            lease_reach: u64::try_from(device.number("install.lease.surya-root.reach")?)
                .map_err(|_| "the lease's reach is negative".to_string())?,
            way_back,
            read_off: newest_read_off(&codename)?,
            declaration: text,
        })
    }
}
