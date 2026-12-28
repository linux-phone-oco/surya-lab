//! The steps of `procedures/pack-small-image.rs`: surya's small images packed on the lab machine, each twice,
//! from the kept kernel and lab-tools' `lpoco bringup`. No phone is asked anything. Values come from device.toml.
//!
//! Three of them by default. The first is the start from memory's own; the second (`root_name`) is the one a pushed
//! root is entered from, the same but for its name and its petter told where that root is mounted; the third shows
//! the way to fastboot: the first's petter, the second's kernel, and our `root-finder` in it. With `--stage default`,
//! D alone: the default boot image, whose init enters the root of ours by itself. An image that is kept with the
//! sha256 its start declares is neither packed again nor written over.

use crate::keep::sha256_hex;
use crate::ramdisk::{
    declares_the_start, default_line, default_load, finder_line, hands_over,
    holds_what_its_name_says, image_name, modules_list, petter_line, second_line, spec, Init,
    Module, DEFAULT_BOOT, FINDER, PETTER, RESTART2,
};
use crate::reach::{base, declared_path, manifest, run};
use lpoco_attended::{dev, Val};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// The packer's own table, and the image that shows the way to fastboot's.
const PACKING: &str = "surya-pack-small-image";
const WAY: &str = "surya-way-to-fastboot";

/// A value of the packer's own table, by whatever procedure it is read.
fn packing(key: &str) -> Val {
    dev(&format!("procedures.{PACKING}.{key}"))
}

/// One image as it was packed: what its start declares of it, and where the first packing left it.
pub(crate) struct Packed {
    pub name: String,
    pub declared: Option<String>,
    pub file: PathBuf,
}

/// One file of the kernel's build, held to its sha256.
#[derive(Clone)]
struct Kept {
    file: String,
    sha256: String,
}

impl Kept {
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

/// One kept build of the kernel: its folder, the three files an image is made of, its release.
struct Build {
    dir: String,
    kernel: Kept,
    dtb: Kept,
    modules: Kept,
    release: String,
}

impl Build {
    /// The keys of `[procedures.surya-pack-small-image]` behind `prefix`: none for the start from memory's image,
    /// `root_` for the second. The files' names are the same in both.
    fn declared(prefix: &str) -> Build {
        let kept = |key: &str| Kept {
            file: packing(key).text(),
            sha256: packing(&format!("{prefix}{key}_sha256")).text(),
        };
        Build {
            dir: packing(&format!("{prefix}kernel_dir")).text(),
            kernel: kept("kernel"),
            dtb: kept("dtb"),
            modules: kept("modules"),
            release: packing(&format!("{prefix}release")).text(),
        }
    }
}

/// A released tool in an image's /bin, from the folder its release's file is kept in.
struct Tool {
    /// its name in /bin
    name: &'static str,
    /// the `[procedures.TABLE] KEY` that names the file, its sum at `KEY_sha256`
    table: &'static str,
    key: &'static str,
    /// the folder, as the `tools_dir` it is taken from says it
    dir: String,
    kept: Kept,
}

impl Tool {
    /// `tools_of`: the table whose `tools_dir` holds the file.
    fn declared(
        name: &'static str,
        table: &'static str,
        key: &'static str,
        tools_of: &str,
    ) -> Tool {
        let of = |key: &str| dev(&format!("procedures.{table}.{key}")).text();
        Tool {
            name,
            table,
            key,
            dir: dev(&format!("procedures.{tools_of}.tools_dir")).text(),
            kept: Kept {
                file: of(key),
                sha256: of(&format!("{key}_sha256")),
            },
        }
    }

    fn read(&self) -> Result<PathBuf, String> {
        self.kept.read(&the_tools_folder(&self.dir)?)
    }
}

/// One of the images.
struct Image {
    name: String,
    /// the kernel it is made of
    build: Build,
    /// the modules its init loads, in order
    load: String,
    /// the version of `lpoco bringup` it is made with, and the table that says it
    bringup: String,
    table: &'static str,
    tools: Vec<Tool>,
    /// what its init does beside starting the petter
    kind: Init,
    /// the petter's line its init must run
    line: Vec<String>,
    /// the sha256 the program that starts it declares (`none` until the image is packed)
    declared: Option<String>,
}

impl Image {
    /// One of the three small images: the packer's own `bringup`, load list and released tools. `prefix` names its
    /// kernel, `start` the table of the program that starts it.
    fn small(name: String, prefix: &str, start: &str, line: Vec<String>, kind: Init) -> Image {
        let mut tools = vec![
            Tool::declared(PETTER, PACKING, "petter", PACKING),
            Tool::declared(RESTART2, PACKING, "restart2", PACKING),
        ];
        if kind.finder().is_some() {
            tools.push(Tool::declared(FINDER, WAY, "finder", PACKING));
        }
        Image {
            name,
            build: Build::declared(prefix),
            load: packing("load").text(),
            bringup: packing("bringup").text(),
            table: PACKING,
            tools,
            kind,
            line,
            declared: declared_sum(start),
        }
    }

    /// D: the second image's kernel with the overlay loaded too, made with releases of its own; restart2 is the small
    /// images'.
    fn default_boot() -> Image {
        let own = |key: &str| dev(&format!("procedures.{DEFAULT_BOOT}.{key}")).text();
        let file = manifest();
        let said = |read: Result<String, String>| read.unwrap_or_else(|why| panic!("{why}"));
        Image {
            name: own("name"),
            build: Build::declared("root_"),
            load: said(default_load(&file)),
            bringup: own("bringup"),
            table: DEFAULT_BOOT,
            tools: vec![
                Tool::declared(PETTER, DEFAULT_BOOT, "petter", DEFAULT_BOOT),
                Tool::declared(RESTART2, PACKING, "restart2", PACKING),
                Tool::declared(FINDER, DEFAULT_BOOT, "finder", DEFAULT_BOOT),
            ],
            kind: Init::default_of(&file).unwrap_or_else(|why| panic!("{why}")),
            line: default_line(&file).unwrap_or_else(|why| panic!("{why}")),
            declared: declared_sum(DEFAULT_BOOT),
        }
    }

    /// The second image's kind under D's petter line, made with D's releases: D takes no pushed root, so its proofs
    /// from memory are made on this one.
    fn default_root() -> Image {
        let own = |key: &str| dev(&format!("procedures.{DEFAULT_BOOT}.{key}")).text();
        let file = manifest();
        let sum = own("root_image_sha256");
        Image {
            name: own("root_name"),
            build: Build::declared("root_"),
            load: packing("load").text(),
            bringup: own("bringup"),
            table: DEFAULT_BOOT,
            tools: vec![
                Tool::declared(PETTER, DEFAULT_BOOT, "petter", DEFAULT_BOOT),
                Tool::declared(RESTART2, PACKING, "restart2", PACKING),
            ],
            kind: Init::PushedUnderD,
            line: default_line(&file).unwrap_or_else(|why| panic!("{why}")),
            declared: (sum != UNFILLED).then_some(sum),
        }
    }

    /// The keys it is made with that are not filled.
    fn unfilled(&self) -> Vec<String> {
        let bringup =
            (self.bringup == UNFILLED).then(|| format!("[procedures.{}] bringup", self.table));
        let tools = self
            .tools
            .iter()
            .filter(|t| t.kept.sha256 == UNFILLED)
            .map(|t| format!("[procedures.{}] {}_sha256", t.table, t.key));
        bringup.into_iter().chain(tools).collect()
    }
}

/// What device.toml says of a value that waits for its release, and of an image not yet packed.
const UNFILLED: &str = "none";

fn pinned(unfilled: Vec<String>) -> Result<(), String> {
    if unfilled.is_empty() {
        return Ok(());
    }
    Err(format!(
        "not filled: {}. Each waits for the lab-tools release device.toml says beside it; nothing is packed",
        unfilled.join(", ")
    ))
}

fn declared_sum(table: &str) -> Option<String> {
    let said = dev(&format!("procedures.{table}.image_sha256")).text();
    (said != UNFILLED).then_some(said)
}

/// What device.toml says of the images; read at the top of main, where a dry run finds a missing key.
struct Facts {
    images: Vec<Image>,
    net: i64,
    out: String,
    /// whether device.toml's [[boot.start]] runs the petter as its values say
    starts: Result<bool, String>,
}

#[derive(Clone)]
pub struct SmallImage(Rc<Facts>);

impl SmallImage {
    /// The three small images.
    pub fn from_device() -> SmallImage {
        let line = petter_line(&manifest()).unwrap_or_default();
        let mount = packing("root_mount").text();
        SmallImage::of(vec![
            Image::small(
                packing("name").text(),
                "",
                "surya-start-from-memory",
                line.clone(),
                Init::AsDeclared,
            ),
            Image::small(
                packing("root_name").text(),
                "root_",
                "surya-start-root-from-memory",
                second_line(&manifest(), &mount).unwrap_or_default(),
                Init::Pushed {
                    mount,
                    hands_over: hands_over(&manifest()),
                },
            ),
            Image::small(
                dev(&format!("procedures.{WAY}.name")).text(),
                "root_",
                WAY,
                line,
                Init::ShowsTheWay {
                    finder: finder_line(&manifest()).unwrap_or_else(|why| panic!("{why}")),
                },
            ),
        ])
    }

    /// D, the default boot image, and the image its proofs from memory are made on (`[procedures.surya-default-boot]`).
    pub fn the_default_boot() -> SmallImage {
        SmallImage::of(vec![Image::default_boot(), Image::default_root()])
    }

    fn of(images: Vec<Image>) -> SmallImage {
        SmallImage(Rc::new(Facts {
            images,
            net: packing("net").int(),
            out: packing("out").text(),
            starts: declares_the_start(&manifest()),
        }))
    }

    /// The same packing into `out`, a folder of its own: no image is kept there yet, so every one is packed.
    pub(crate) fn writing_to(self, out: &str) -> SmallImage {
        let mut facts = Rc::into_inner(self.0).expect("a packer no step holds yet");
        facts.out = out.to_string();
        SmallImage(Rc::new(facts))
    }

    /// Every image, packed or not: the caller packs them first.
    pub(crate) fn packed(&self) -> Result<Vec<Packed>, String> {
        self.0
            .images
            .iter()
            .map(|image| {
                let [a, _] = self.packings(image)?;
                Ok(Packed {
                    name: self.image_file(image)?,
                    declared: image.declared.clone(),
                    file: a.join(self.image_file(image)?),
                })
            })
            .collect()
    }

    fn out(&self) -> Result<PathBuf, String> {
        declared_path(&self.0.out)
    }

    /// Whether device.toml starts the petter by the init, as the one set of values says.
    fn starts(&self) -> Result<bool, String> {
        self.0.starts.clone()
    }

    fn image_file(&self, image: &Image) -> Result<String, String> {
        Ok(format!(
            "boot-{}.img",
            image_name(&image.name, self.starts()?)
        ))
    }

    fn ramdisk_file(&self, image: &Image) -> Result<String, String> {
        Ok(format!(
            "ramdisk-{}.gz",
            image_name(&image.name, self.starts()?)
        ))
    }

    /// Kept already, with the sum its start declares.
    fn is_kept(&self, image: &Image) -> Result<bool, String> {
        let file = self.out()?.join(self.image_file(image)?);
        Ok(image
            .declared
            .as_ref()
            .is_some_and(|sum| std::fs::read(&file).is_ok_and(|b| sha256_hex(&b) == *sum)))
    }

    fn to_pack(&self) -> Result<Vec<&Image>, String> {
        let mut out = Vec::new();
        for image in &self.0.images {
            if !self.is_kept(image)? {
                out.push(image);
            }
        }
        Ok(out)
    }

    /// The two folders an image is packed into, one after the other.
    fn packings(&self, image: &Image) -> Result<[PathBuf; 2], String> {
        let work = self.out()?.join(".packing").join(&image.name);
        Ok([work.join("a"), work.join("b")])
    }

    /// What each image is made with is pinned: a version or sum still `none` waits for its release, and stops here.
    pub fn what_it_is_made_with_is_pinned(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || pinned(v.0.images.iter().flat_map(Image::unfilled).collect())
    }

    pub fn the_inputs_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            for build in v.0.images.iter().map(|i| &i.build) {
                let dir = declared_path(&build.dir)?;
                [&build.kernel, &build.dtb, &build.modules]
                    .into_iter()
                    .try_for_each(|k| k.read(&dir).map(drop))?;
            }
            v.0.images
                .iter()
                .flat_map(|i| &i.tools)
                .try_for_each(|t| t.read().map(drop))
        }
    }

    pub fn the_hosts_packer_is_the_pinned_one(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let said = lpoco(&["bringup", "--version"])?;
            v.0.images
                .iter()
                .try_for_each(|image| the_declared_bringup(&said, &image.bringup))
        }
    }

    /// Ramdisk and boot image of each image that is not kept, packed from nothing into each of two folders.
    pub fn pack_twice(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            for image in &v.0.images {
                if v.is_kept(image)? {
                    println!(
                        "  {} is kept with its declared sha256: not packed again",
                        v.image_file(image)?
                    );
                }
            }
            let images = v.to_pack()?;
            if images.is_empty() {
                return Ok(());
            }
            v.the_hosts_packer_is_the_pinned_one()()?;
            let busybox = v.busybox()?;
            images.iter().try_for_each(|image| {
                v.packings(image)?.iter().try_for_each(|dir| {
                    v.lay_the_ramdisk_files(image, dir, &busybox)?;
                    v.pack(image, dir)
                })
            })
        }
    }

    /// The static busybox `[static_builds.NAME]` declares, from the Nix store (built there where it is not).
    fn busybox(&self) -> Result<PathBuf, String> {
        let name = packing("busybox").text();
        let said = lpoco(&["bringup", "image", "ensure", &name])?;
        said.lines()
            .rev()
            .find(|l| l.starts_with("/nix/store/"))
            .map(PathBuf::from)
            .ok_or_else(|| format!("lpoco said no store path for {name}:\n{said}"))
    }

    fn lay_the_ramdisk_files(
        &self,
        image: &Image,
        dir: &Path,
        busybox: &Path,
    ) -> Result<(), String> {
        let modules = Module::list(&image.load)?;
        let root = dir.join("root");
        if dir.exists() {
            std::fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        std::fs::copy(busybox, root.join("busybox"))
            .map_err(|e| format!("busybox, from {}: {e}", busybox.display()))?;
        for tool in &image.tools {
            std::fs::copy(tool.read()?, root.join(tool.name))
                .map_err(|e| format!("{}: {e}", tool.name))?;
        }
        self.write_the_init(image, dir, &root.join("init"))?;
        let files = dir.join("files");
        lpoco(&["bringup", "initramfs", "files", "--out", utf8(&files)?])?;
        std::fs::copy(files.join("udhcpd.conf"), root.join("udhcpd.conf"))
            .map_err(|e| format!("udhcpd.conf: {e}"))?;
        self.unpack_modules(&image.build, &modules, &root)?;
        put(
            &root.join("image-name"),
            &(image_name(&image.name, self.starts()?) + "\n"),
        )?;
        put(&root.join("modules.list"), &modules_list(&modules))?;
        put(
            &root.join("spec"),
            &spec(&modules, image.kind.finder().is_some()),
        )
    }

    /// lab-tools' init, from device.toml or from the copy of it this image's kind is made from.
    fn write_the_init(&self, image: &Image, dir: &Path, init: &Path) -> Result<(), String> {
        let mut args = vec!["bringup", "initramfs", "init", "--out", utf8(init)?];
        let device = dir.join("device.toml");
        if let Some(changed) = image.kind.declaration(&manifest())? {
            put(
                &device,
                &toml::to_string(&changed).map_err(|e| format!("device.toml: {e}"))?,
            )?;
            args.extend(["--device", utf8(&device)?]);
        }
        lpoco(&args).map(drop)
    }

    fn unpack_modules(&self, build: &Build, modules: &[Module], root: &Path) -> Result<(), String> {
        let archive = build.modules.read(&declared_path(&build.dir)?)?;
        for m in modules {
            let out = std::fs::File::create(root.join(m.file())).map_err(|e| format!("{e}"))?;
            let done = Command::new("tar")
                .arg("-xzOf")
                .arg(&archive)
                .arg(m.member(&build.release))
                .stdout(out)
                .status()
                .map_err(|e| format!("tar: {e}"))?;
            if !done.success() {
                return Err(format!(
                    "{} is not in {}",
                    m.member(&build.release),
                    archive.display()
                ));
            }
        }
        Ok(())
    }

    fn pack(&self, image: &Image, dir: &Path) -> Result<(), String> {
        let f = &self.0;
        let kernel_dir = declared_path(&image.build.dir)?;
        let ramdisk = dir.join(self.ramdisk_file(image)?);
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
            utf8(&image.build.kernel.read(&kernel_dir)?)?,
            "--dtb",
            utf8(&image.build.dtb.read(&kernel_dir)?)?,
            "--ramdisk",
            utf8(&ramdisk)?,
            "--out",
            utf8(&dir.join(self.image_file(image)?))?,
        ])
        .map(drop)
    }

    /// The name is earned: the packed ramdisk is read back.
    pub fn the_ramdisk_holds_what_its_name_says(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            v.to_pack()?.iter().try_for_each(|image| {
                let [a, _] = v.packings(image)?;
                let ramdisk = a.join(v.ramdisk_file(image)?);
                let unpacked = Command::new("gzip")
                    .arg("-dc")
                    .arg(&ramdisk)
                    .output()
                    .map_err(|e| format!("gzip: {e}"))?;
                if !unpacked.status.success() {
                    return Err(format!("gzip could not unpack {}", ramdisk.display()));
                }
                let tools: Vec<(&str, &str)> = image
                    .tools
                    .iter()
                    .map(|t| (t.name, t.kept.sha256.as_str()))
                    .collect();
                holds_what_its_name_says(
                    &unpacked.stdout,
                    &image.line,
                    v.starts()?,
                    &image.kind,
                    &tools,
                )
            })
        }
    }

    pub fn the_header_is_what_boot_declares(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            v.to_pack()?.iter().try_for_each(|image| {
                let [a, _] = v.packings(image)?;
                let file = a.join(v.image_file(image)?);
                let said = lpoco(&["bringup", "image", "check", utf8(&file)?])?;
                println!("{said}");
                Ok(())
            })
        }
    }

    pub fn both_packings_are_the_same_bytes(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            v.to_pack()?.iter().try_for_each(|image| {
                let [a, b] = v.packings(image)?;
                [v.ramdisk_file(image)?, v.image_file(image)?]
                    .iter()
                    .try_for_each(|name| same_bytes(&a.join(name), &b.join(name)))
            })
        }
    }

    /// The ramdisk and the image beside their sha256, out of any repository; the packing folders removed. An image
    /// whose bytes are not the declared ones is kept nowhere: nothing is written over what is there.
    pub fn keep_them_with_their_sums(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let out = v.out()?;
            let mut files: Vec<(String, Vec<u8>)> = Vec::new();
            for image in v.to_pack()? {
                let [a, _] = v.packings(image)?;
                for name in [v.image_file(image)?, v.ramdisk_file(image)?] {
                    let bytes = std::fs::read(a.join(&name)).map_err(|e| format!("{name}: {e}"))?;
                    let boot = name.ends_with(".img");
                    if let (true, Some(declared)) = (boot, &image.declared) {
                        if sha256_hex(&bytes) != *declared {
                            return Err(format!(
                                "{name} was packed with sha256 {}, not the declared {declared}: nothing is written. \
                                 Where it is meant to change, set that image_sha256 to \"none\" first",
                                sha256_hex(&bytes)
                            ));
                        }
                    }
                    files.push((name, bytes));
                }
            }
            let sums = out.join("SHA256SUMS");
            let mut told = std::fs::read_to_string(&sums).unwrap_or_default();
            for (name, bytes) in &files {
                std::fs::write(out.join(name), bytes).map_err(|e| format!("{name}: {e}"))?;
                told = with_sum(&told, name, &sha256_hex(bytes));
            }
            put(&sums, &told)?;
            let packing = out.join(".packing");
            if packing.exists() {
                std::fs::remove_dir_all(&packing).map_err(|e| format!("{e}"))?;
            }
            println!("  in {}:\n{told}", out.display());
            if !v.starts()? {
                println!("  NOT to be started on the phone: the petter is in them, but their init does not start it.");
            }
            Ok(())
        }
    }
}

/// The folder `tools_dir` declares (`~/` the lab user's home), or why nothing can be packed.
fn the_tools_folder(declared: &str) -> Result<PathBuf, String> {
    let dir = base().join(declared_path(declared)?);
    dir.is_dir().then_some(dir.clone()).ok_or_else(|| {
        format!(
            "{} is not there (the tools_dir device.toml declares): the lab-tools releases are kept in it",
            dir.display()
        )
    })
}

/// Another `lpoco bringup` writes another init and another image: `said` is what it answers to `--version`.
fn the_declared_bringup(said: &str, declared: &str) -> Result<(), String> {
    let want = format!("lpoco-bringup {declared}");
    (said.trim() == want).then_some(()).ok_or_else(|| {
        format!(
            "lpoco bringup says '{}', not '{want}': nothing is packed",
            said.trim()
        )
    })
}

/// A `sha256sum` list with `name`'s line set to `sum`, the others as they were.
fn with_sum(list: &str, name: &str, sum: &str) -> String {
    let end = format!("  {name}");
    let mut lines: Vec<String> = list
        .lines()
        .filter(|l| !l.ends_with(&end))
        .map(String::from)
        .collect();
    lines.push(format!("{sum}{end}"));
    lines.into_iter().map(|l| l + "\n").collect()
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

/// `lpoco ARGS` in the lab's folder, where it reads device.toml: what it said, or why not. Each call ends within ten
/// minutes.
fn lpoco(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("timeout");
    cmd.args(["-k", "10", "600", "lpoco"])
        .args(args)
        .current_dir(base());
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

    /// The small image that has started on the phone (research surya-first-from-ram; the go of item
    /// surya-small-image-started names it). It is neither packed again nor renamed.
    const STARTED: &str = "1bff0dfc5597e2d62d39883601a109bbfc80c396dce6f992dcf74b17b7aed7ca";

    #[test]
    fn another_bringup_than_the_declared_one_packs_nothing() {
        the_declared_bringup("lpoco-bringup 0.65.0\n", "0.65.0").unwrap();
        assert!(the_declared_bringup("lpoco-bringup 0.66.0\n", "0.65.0")
            .unwrap_err()
            .contains("nothing is packed"));
    }

    #[test]
    fn the_small_image_that_has_started_is_still_the_declared_one() {
        let file = manifest();
        let declared = &file["procedures"]["surya-start-from-memory"];
        assert_eq!(declared["image_sha256"].as_str(), Some(STARTED));
        assert_eq!(
            declared["image"].as_str(),
            Some("~/.local/share/devlab/xiaomi-surya/small-image/boot-surya-small.img")
        );
        assert_eq!(
            file["procedures"]["surya-pack-small-image"]["name"].as_str(),
            Some("surya-small")
        );
    }

    #[test]
    fn an_image_whose_releases_are_not_pinned_says_which_and_is_not_packed() {
        pinned(Vec::new()).unwrap();
        let why = pinned(vec![
            "[procedures.surya-default-boot] bringup".into(),
            "[procedures.surya-default-boot] petter_sha256".into(),
        ])
        .unwrap_err();
        assert!(
            why.contains("bringup, [procedures.surya-default-boot] petter_sha256"),
            "{why}"
        );
        assert!(why.contains("nothing is packed"), "{why}");
    }

    /// D is read by these keys; the ones a release fills say `none` until then, and the image is not packed.
    #[test]
    fn this_bases_device_toml_holds_what_the_default_image_is_packed_by() {
        let file = manifest();
        let own = &file["procedures"][DEFAULT_BOOT];
        for key in [
            "name",
            "image",
            "image_sha256",
            "overlay",
            "bringup",
            "tools_dir",
            "petter",
            "petter_sha256",
            "finder",
            "finder_sha256",
        ] {
            assert!(own[key].as_str().is_some(), "{key}");
        }
        let small = &file["procedures"][PACKING];
        // releases of its own, kept apart from the ones the small images are made with
        assert_ne!(own["tools_dir"], small["tools_dir"]);
        assert_ne!(own["name"], small["name"]);
        let out = small["out"].as_str().unwrap();
        assert_eq!(
            own["image"].as_str().unwrap(),
            format!("{out}/boot-{}.img", own["name"].as_str().unwrap())
        );
    }

    #[test]
    fn a_packed_image_changes_its_own_lines_of_the_sums_and_no_others() {
        let list = "aa  boot-surya-small.img\nbb  ramdisk-surya-small.gz\n";
        let with = with_sum(list, "boot-surya-root.img", "cc");
        assert_eq!(with, format!("{list}cc  boot-surya-root.img\n"));
        assert_eq!(
            with_sum(&with, "boot-surya-root.img", "dd"),
            format!("{list}dd  boot-surya-root.img\n")
        );
    }

    #[test]
    fn no_image_is_started_as_the_old_system_or_writes_the_boot_partition() {
        // qcom-phone-utils' kernel hook writes the boot partition where the command line names the model
        let cmdline = manifest()["boot"]["cmdline"].as_str().unwrap().to_string();
        assert!(!cmdline.contains("mobile.model="), "{cmdline}");
    }

    #[test]
    fn the_tools_are_found_without_a_link_and_a_missing_folder_is_refused() {
        let declared = manifest()["procedures"]["surya-pack-small-image"]["tools_dir"]
            .as_str()
            .unwrap()
            .to_string();
        // the folder itself, not a path through the checkout: a fresh worktree has no links
        assert!(declared.starts_with("~/"), "{declared}");
        let why = the_tools_folder("~/no-such-surya-tools").unwrap_err();
        assert!(why.contains("no-such-surya-tools is not there"), "{why}");
        assert!(why.contains("tools_dir"), "{why}");
    }

    #[test]
    fn this_bases_device_toml_holds_what_the_packing_reads() {
        let file = manifest();
        let p = &file["procedures"]["surya-pack-small-image"];
        for key in [
            "name",
            "root_name",
            "root_mount",
            "kernel_dir",
            "kernel",
            "kernel_sha256",
            "dtb",
            "dtb_sha256",
            "modules",
            "modules_sha256",
            "release",
            "root_kernel_dir",
            "root_kernel_sha256",
            "root_dtb_sha256",
            "root_modules_sha256",
            "root_release",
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
        assert_ne!(p["name"].as_str(), p["root_name"].as_str());
        Module::list(p["load"].as_str().unwrap()).unwrap();
        // the image's address is the kept Debian's too: which system answers is asked of it (speaks.rs), never taken
        // from the address
        assert_eq!(p["net"].as_integer(), Some(44));
        assert_eq!(
            file["connection"]["addresses"][0].as_str(),
            Some("172.16.44.1")
        );
        // the name the lab machine sees is not the old system's
        let gadget = &file["boot"]["gadget"];
        // the old system's serial is `postmarketOS` (research surya-fastboot-serial-read)
        assert_ne!(gadget["serial"].as_str(), Some("postmarketOS"));
    }
}
