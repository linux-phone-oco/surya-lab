//! The steps of `procedures/pack-small-image.rs`: surya's small image packed on the lab machine, twice, from the
//! kept kernel and lab-tools' `lpoco bringup`. No phone is asked anything. Values come from device.toml.

use crate::keep::sha256_hex;
use crate::ramdisk::{
    declares_the_start, holds_what_its_name_says, image_name, modules_list, petter_line, spec,
    Module, PETTER, RESTART2,
};
use crate::reach::{base, declared_path, run};
use lpoco_attended::proc;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// One file of the kernel's build, held to its sha256.
#[derive(Clone)]
struct Kept {
    file: String,
    sha256: String,
}

impl Kept {
    fn declared(key: &str) -> Kept {
        Kept {
            file: proc(key).text(),
            sha256: proc(&format!("{key}_sha256")).text(),
        }
    }

    fn read(&self, dir: &Path) -> Result<PathBuf, String> {
        let path = dir.join(&self.file);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if sha256_hex(&bytes) != self.sha256 {
            return Err(format!(
                "{} has not the sha256 device.toml declares",
                path.display()
            ));
        }
        Ok(path)
    }
}

/// What device.toml says of the image; read at the top of main, where a dry run finds a missing key.
struct Facts {
    name: String,
    kernel_dir: String,
    kernel: Kept,
    dtb: Kept,
    modules: Kept,
    release: String,
    load: String,
    net: i64,
    out: String,
    tools_dir: String,
    petter: Kept,
    restart2: Kept,
    /// the petter's line, and whether device.toml's [[boot.start]] runs exactly it
    line: Vec<String>,
    starts: Result<bool, String>,
}

/// device.toml as the tables it says: `[[boot.start]]` is a list, which the runner's values do not give.
fn manifest() -> toml::Value {
    std::fs::read_to_string(base().join("device.toml"))
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_else(|| toml::Value::Table(Default::default()))
}

#[derive(Clone)]
pub struct SmallImage(Rc<Facts>);

impl SmallImage {
    pub fn from_device() -> SmallImage {
        SmallImage(Rc::new(Facts {
            name: proc("name").text(),
            kernel_dir: proc("kernel_dir").text(),
            kernel: Kept::declared("kernel"),
            dtb: Kept::declared("dtb"),
            modules: Kept::declared("modules"),
            release: proc("release").text(),
            load: proc("load").text(),
            net: proc("net").int(),
            out: proc("out").text(),
            tools_dir: proc("tools_dir").text(),
            petter: Kept::declared("petter"),
            restart2: Kept::declared("restart2"),
            line: petter_line(&manifest()).unwrap_or_default(),
            starts: declares_the_start(&manifest()),
        }))
    }

    fn out(&self) -> Result<PathBuf, String> {
        declared_path(&self.0.out)
    }

    /// Whether device.toml starts the petter by the init, as the one set of values says.
    fn starts(&self) -> Result<bool, String> {
        self.0.starts.clone()
    }

    fn image_file(&self) -> Result<String, String> {
        Ok(format!(
            "boot-{}.img",
            image_name(&self.0.name, self.starts()?)
        ))
    }

    fn ramdisk_file(&self) -> Result<String, String> {
        Ok(format!(
            "ramdisk-{}.gz",
            image_name(&self.0.name, self.starts()?)
        ))
    }
    /// The two folders the image is packed into, one after the other.
    fn packings(&self) -> Result<[PathBuf; 2], String> {
        let work = self.out()?.join(".packing");
        Ok([work.join("a"), work.join("b")])
    }

    /// The released tools' folder: a link in the lab's folder, kept out of git.
    fn tools(&self) -> Result<PathBuf, String> {
        let dir = base().join(declared_path(&self.0.tools_dir)?);
        dir.is_dir().then_some(dir.clone()).ok_or_else(|| {
            format!(
                "{} is not there: link it to the folder the releases are kept in (ln -s \
                 ~/.local/share/devlab/xiaomi-surya/tools {})",
                dir.display(),
                dir.display()
            )
        })
    }

    pub fn the_inputs_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let dir = declared_path(&v.0.kernel_dir)?;
            [&v.0.kernel, &v.0.dtb, &v.0.modules]
                .into_iter()
                .try_for_each(|k| k.read(&dir).map(drop))?;
            let tools = v.tools()?;
            [&v.0.petter, &v.0.restart2]
                .into_iter()
                .try_for_each(|k| k.read(&tools).map(drop))
        }
    }

    /// Ramdisk and boot image, packed from nothing into each of two folders.
    pub fn pack_twice(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let busybox = v.busybox()?;
            v.packings()?.iter().try_for_each(|dir| {
                v.lay_the_ramdisk_files(dir, &busybox)?;
                v.pack(dir)
            })
        }
    }

    /// The static busybox `[static_builds.NAME]` declares, from the Nix store (built there where it is not).
    fn busybox(&self) -> Result<PathBuf, String> {
        let name = proc("busybox").text();
        let said = lpoco(&["bringup", "image", "ensure", &name])?;
        said.lines()
            .rev()
            .find(|l| l.starts_with("/nix/store/"))
            .map(PathBuf::from)
            .ok_or_else(|| format!("lpoco said no store path for {name}:\n{said}"))
    }

    fn lay_the_ramdisk_files(&self, dir: &Path, busybox: &Path) -> Result<(), String> {
        let f = &self.0;
        let modules = Module::list(&f.load)?;
        let root = dir.join("root");
        if dir.exists() {
            std::fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        std::fs::copy(busybox, root.join("busybox")).map_err(|e| format!("busybox: {e}"))?;
        for (tool, name) in [(&f.petter, PETTER), (&f.restart2, RESTART2)] {
            std::fs::copy(tool.read(&self.tools()?)?, root.join(name))
                .map_err(|e| format!("{name}: {e}"))?;
        }
        lpoco(&[
            "bringup",
            "initramfs",
            "init",
            "--out",
            utf8(&root.join("init"))?,
        ])?;
        let files = dir.join("files");
        lpoco(&["bringup", "initramfs", "files", "--out", utf8(&files)?])?;
        std::fs::copy(files.join("udhcpd.conf"), root.join("udhcpd.conf"))
            .map_err(|e| format!("udhcpd.conf: {e}"))?;
        self.unpack_modules(&modules, &root)?;
        put(
            &root.join("image-name"),
            &(image_name(&f.name, self.starts()?) + "\n"),
        )?;
        put(&root.join("modules.list"), &modules_list(&modules))?;
        put(&root.join("spec"), &spec(&modules))
    }

    fn unpack_modules(&self, modules: &[Module], root: &Path) -> Result<(), String> {
        let f = &self.0;
        let archive = f.modules.read(&declared_path(&f.kernel_dir)?)?;
        for m in modules {
            let out = std::fs::File::create(root.join(m.file())).map_err(|e| format!("{e}"))?;
            let done = Command::new("tar")
                .arg("-xzOf")
                .arg(&archive)
                .arg(m.member(&f.release))
                .stdout(out)
                .status()
                .map_err(|e| format!("tar: {e}"))?;
            if !done.success() {
                return Err(format!(
                    "{} is not in {}",
                    m.member(&f.release),
                    archive.display()
                ));
            }
        }
        Ok(())
    }

    fn pack(&self, dir: &Path) -> Result<(), String> {
        let f = &self.0;
        let kernel_dir = declared_path(&f.kernel_dir)?;
        let ramdisk = dir.join(self.ramdisk_file()?);
        let net = f.net.to_string();
        lpoco(&[
            "bringup",
            "initramfs",
            "build",
            "--spec",
            utf8(&dir.join("root/spec"))?,
            "--net",
            &net,
            "--out",
            utf8(&ramdisk)?,
        ])?;
        lpoco(&[
            "bringup",
            "image",
            "pack",
            "--kernel",
            utf8(&f.kernel.read(&kernel_dir)?)?,
            "--dtb",
            utf8(&f.dtb.read(&kernel_dir)?)?,
            "--ramdisk",
            utf8(&ramdisk)?,
            "--out",
            utf8(&dir.join(self.image_file()?))?,
        ])
        .map(drop)
    }

    /// The name is earned: the packed ramdisk is read back.
    pub fn the_ramdisk_holds_what_its_name_says(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let [a, _] = v.packings()?;
            let ramdisk = a.join(v.ramdisk_file()?);
            let unpacked = Command::new("gzip")
                .arg("-dc")
                .arg(&ramdisk)
                .output()
                .map_err(|e| format!("gzip: {e}"))?;
            if !unpacked.status.success() {
                return Err(format!("gzip could not unpack {}", ramdisk.display()));
            }
            let f = &v.0;
            holds_what_its_name_says(
                &unpacked.stdout,
                &f.line,
                v.starts()?,
                [(PETTER, &f.petter.sha256), (RESTART2, &f.restart2.sha256)],
            )
        }
    }

    pub fn the_header_is_what_boot_declares(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let [a, _] = v.packings()?;
            let said = lpoco(&["bringup", "image", "check", utf8(&a.join(v.image_file()?))?])?;
            println!("{said}");
            Ok(())
        }
    }

    pub fn both_packings_are_the_same_bytes(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let [a, b] = v.packings()?;
            [v.ramdisk_file()?, v.image_file()?]
                .iter()
                .try_for_each(|name| same_bytes(&a.join(name), &b.join(name)))
        }
    }

    /// The ramdisk and the image beside their sha256, out of any repository; the packing folders removed.
    pub fn keep_them_with_their_sums(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let out = v.out()?;
            let [a, _] = v.packings()?;
            let mut sums = String::new();
            for name in [v.image_file()?, v.ramdisk_file()?] {
                let bytes = std::fs::read(a.join(&name)).map_err(|e| format!("{name}: {e}"))?;
                sums.push_str(&format!("{}  {name}\n", sha256_hex(&bytes)));
                std::fs::write(out.join(&name), bytes).map_err(|e| format!("{name}: {e}"))?;
            }
            put(&out.join("SHA256SUMS"), &sums)?;
            std::fs::remove_dir_all(out.join(".packing")).map_err(|e| format!("{e}"))?;
            println!(
                "  in {}:\n{sums}  {}",
                out.display(),
                if v.starts()? {
                    "Its init starts the petter: enter the image's sha256 as [procedures.surya-start-from-memory] image_sha256."
                } else {
                    "NOT to be started on the phone: the petter is in it, but its init does not start it."
                }
            );
            Ok(())
        }
    }
}

fn same_bytes(a: &Path, b: &Path) -> Result<(), String> {
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    (read(a)? == read(b)?)
        .then_some(())
        .ok_or_else(|| format!("{} and {} differ", a.display(), b.display()))
}

fn put(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn utf8(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{} is not UTF-8", path.display()))
}

/// `lpoco ARGS` in the lab's folder, where it reads device.toml: what it said, or why not.
fn lpoco(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("lpoco");
    cmd.args(args).current_dir(base());
    let said = run(cmd, "")?;
    if said.ok {
        Ok(said.out)
    } else {
        Err(format!(
            "lpoco {} failed: {}{}",
            args.join(" "),
            said.out,
            said.err
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_bases_device_toml_holds_what_the_packing_reads() {
        let text = std::fs::read_to_string(base().join("device.toml")).unwrap();
        let file: toml::Value = toml::from_str(&text).unwrap();
        let p = &file["procedures"]["surya-pack-small-image"];
        for key in [
            "name",
            "kernel_dir",
            "kernel",
            "kernel_sha256",
            "dtb",
            "dtb_sha256",
            "modules",
            "modules_sha256",
            "release",
            "load",
            "busybox",
            "tools_dir",
            "petter",
            "petter_sha256",
            "restart2",
            "restart2_sha256",
            "out",
        ] {
            assert!(p[key].as_str().is_some(), "{key}");
        }
        Module::list(p["load"].as_str().unwrap()).unwrap();
        // never the old system's address, so that a phone that fell back cannot answer as the image
        assert_eq!(p["net"].as_integer(), Some(44));
        assert_eq!(
            file["connection"]["addresses"][0].as_str(),
            Some("172.16.42.1")
        );
        // the name the lab machine sees is not the old system's
        let gadget = &file["boot"]["gadget"];
        // the old system's serial is `postmarketOS` (research surya-fastboot-serial-read)
        assert_ne!(gadget["serial"].as_str(), Some("postmarketOS"));
    }
}
