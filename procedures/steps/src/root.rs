//! The steps of `procedures/pack-root.rs`: surya's Debian root and its images packed on the lab machine by the pinned
//! osfact, from device.toml and `parts/`, checked against its composition and against touching the storage, kept with
//! their sums, and their install planned by the pinned image-install. No phone is asked anything. What the composition
//! holds is asked of osfact (`compose --format json`), never read from the parts' TOML.

use crate::keep::sha256_hex;
use crate::reach::{base, declared_path, manifest, run};
use lpoco_attended::proc;
use lpoco_manifest::Manifest;
use serde::Deserialize;
use std::cell::OnceCell;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

pub(crate) const RELEASES: &str = "https://github.com/linux-phone-oco/lab-tools/releases/download";
const SOURCES: &str = "https://raw.githubusercontent.com/linux-phone-oco/lab-tools";

/// What osfact says the composition holds: the part of its answer read here (schema/composition.schema.json).
#[derive(Debug, Deserialize)]
pub struct Composed {
    parts: Vec<Named>,
    files: Vec<Placed>,
}

#[derive(Debug, Deserialize)]
struct Named {
    name: String,
    /// the paths this part places
    files: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Placed {
    path: String,
    /// octal, as osfact writes it: "644"
    mode: String,
    content: String,
}

/// A file of `rootfs/PART/`, at the path it has on the phone.
#[derive(Debug, Clone, PartialEq)]
pub struct Ours {
    pub part: String,
    pub path: String,
    pub text: String,
    pub executable: bool,
}

/// Where the composition and our files disagree, one line each; none where they agree. A composed part we hold files
/// of places each of them, with the same text and executable where ours is, and no other file.
pub fn disagreements(composed: &Composed, ours: &[Ours]) -> Vec<String> {
    let stale = composed
        .parts
        .iter()
        .filter(|p| ours.iter().any(|f| f.part == p.name))
        .flat_map(|p| {
            p.files
                .iter()
                .filter(|path| !ours.iter().any(|f| f.part == p.name && f.path == **path))
                .map(|path| format!("part {}: it places {path}, which we have not", p.name))
        });
    ours.iter()
        .filter(|f| composed.parts.iter().any(|p| p.name == f.part))
        .filter_map(|f| {
            let name = format!("rootfs/{}/{}", f.part, f.path);
            let Some(placed) = composed.files.iter().find(|c| c.path == f.path) else {
                return Some(format!("{name}: no part places it"));
            };
            if placed.content != f.text {
                return Some(format!("{name}: its part places another text"));
            }
            let executable = u32::from_str_radix(&placed.mode, 8).map(|m| m & 0o111 != 0);
            (executable != Ok(f.executable)).then(|| {
                format!(
                    "{name}: its part gives mode {}, ours is {}executable",
                    placed.mode,
                    if f.executable { "" } else { "not " }
                )
            })
        })
        .chain(stale)
        .collect()
}

/// Every file under `rootfs/PART/` for each part folder there.
fn our_files(rootfs: &Path) -> Result<Vec<Ours>, String> {
    let mut found = Vec::new();
    for part in entries(rootfs)?.into_iter().filter(|p| p.is_dir()) {
        walk(&part, &part, &mut found)?;
    }
    Ok(found)
}

fn walk(part: &Path, dir: &Path, found: &mut Vec<Ours>) -> Result<(), String> {
    for path in entries(dir)? {
        if path.is_dir() {
            walk(part, &path, found)?;
        } else if path.parent() != Some(part) {
            // a file directly in the part's folder (its README) is not of the phone
            let meta = path.metadata().map_err(|e| at(&path, e))?;
            found.push(Ours {
                part: utf8(part.file_name().map(Path::new).unwrap_or(part))?.into(),
                path: utf8(path.strip_prefix(part).map_err(|e| at(&path, e))?)?.into(),
                text: std::fs::read_to_string(&path).map_err(|e| at(&path, e))?,
                executable: meta.permissions().mode() & 0o111 != 0,
            });
        }
    }
    Ok(())
}

/// The part that carries the health check, surya's own checks and `health.env`. Every root has it from its first start.
const HEALTH: &str = "lab/health";

fn carries_the_health_check(composed: &Composed) -> Result<(), String> {
    composed
        .parts
        .iter()
        .any(|p| p.name == HEALTH)
        .then_some(())
        .ok_or_else(|| {
            format!("the composition has no part {HEALTH}: the root has no health check")
        })
}

/// The reference distribution, and after it the packages taken from another suite of Debian, `[procedures.surya-pack-root]
/// from_suite` and `from_suite_packages` (words): only those names, at the reference's date (osfact's `[[from_suite]]`,
/// decision 2026-12-23-surya-takes-rmtfs-from-testing). Without the two keys the reference as it is.
fn with_from_suite(reference: &str, device: &toml::Value) -> Result<String, String> {
    let word = |key: &str| {
        device
            .get("procedures")
            .and_then(|t| t.get("surya-pack-root"))
            .and_then(|t| t.get(key))
            .and_then(toml::Value::as_str)
    };
    let (suite, packages) = match (word("from_suite"), word("from_suite_packages")) {
        (None, None) => return Ok(reference.into()),
        (Some(suite), Some(packages)) => (suite, packages),
        _ => return Err("from_suite and from_suite_packages go together".into()),
    };
    let only: Vec<toml::Value> = packages.split_whitespace().map(Into::into).collect();
    Ok(format!(
        "{reference}\n[[from_suite]]\nsuite = {}\ncomponents = [\"main\"]\nonly = {}\n",
        toml::Value::from(suite),
        toml::Value::from(only)
    ))
}

/// `pack`'s words for the root image's size, `[procedures.surya-pack-root] size_mib` in MiB; without the key none, and
/// osfact's own size stands. The image is not what is pushed to the phone: root.tar.gz is the same whatever it says.
fn size_args(device: &toml::Value) -> Result<Vec<String>, String> {
    let Some(size) = device
        .get("procedures")
        .and_then(|t| t.get("surya-pack-root"))
        .and_then(|t| t.get("size_mib"))
    else {
        return Ok(Vec::new());
    };
    let size = size
        .as_integer()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("size_mib is a number of MiB, not {size}"))?;
    Ok(vec!["--size-mib".into(), size.to_string()])
}

/// The folder a pack that was stopped left behind, removed. Its root trees hold files of the build's user namespace,
/// which the lab user alone may not remove: then it is removed in such a namespace.
fn remove_a_stopped_pack(out: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(out) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            let mut rm = Command::new("unshare");
            rm.args(["--map-auto", "--map-root-user", "rm", "-rf", "--"])
                .arg(out);
            said(rm).map(drop)
        }
        Err(e) => Err(at(out, e)),
    }
}

/// The checks of `[health] checks` that are in the root (`[procedures.surya-pack-root] root_checks`, `LAYER/NAME.sh`).
fn root_checks(device: &str) -> Result<Vec<String>, String> {
    let file: toml::Value = toml::from_str(device).map_err(|e| e.to_string())?;
    file.get("procedures")
        .and_then(|t| t.get("surya-pack-root"))
        .and_then(|t| t.get("root_checks"))
        .and_then(toml::Value::as_str)
        .map(|words| words.split_whitespace().map(String::from).collect())
        .ok_or_else(|| "device.toml has no [procedures.surya-pack-root] root_checks".into())
}

/// What `lab/health` must place: each of the root's checks where the suite looks for a device's own, and
/// `health.env` as lpoco-manifest writes device.toml's `[health]` and `[hear]` (PIECE_FILES: the checks, as
/// lab-tools' `suite put` lists them; this root has no other piece).
fn health_files(lab: &Path) -> Result<Vec<Ours>, String> {
    let device = lab.join("device.toml");
    let text = std::fs::read_to_string(&device).map_err(|e| at(&device, e))?;
    let manifest = Manifest::parse(&text).map_err(|e| at(&device, e))?;
    let codename = &manifest
        .device
        .as_ref()
        .ok_or("device.toml has no [device]")?
        .codename;
    let checks = manifest
        .health
        .checks
        .as_ref()
        .ok_or("device.toml has no [health] checks")?;
    let mut files = Vec::new();
    for check in root_checks(&text)? {
        let path = lab.join(checks).join(&check);
        files.push(Ours {
            part: HEALTH.into(),
            path: format!("usr/lib/lpoco-health/device/{check}"),
            text: std::fs::read_to_string(&path).map_err(|e| at(&path, e))?,
            executable: false,
        });
    }
    let mut pieces: Vec<String> = files.iter().map(|f| format!("/{}", f.path)).collect();
    pieces.sort();
    let env = format!(
        "{}{}PIECE_FILES='{}'\n",
        manifest.health.env(codename),
        manifest.hear.env(),
        pieces.join(" ")
    );
    files.push(Ours {
        part: HEALTH.into(),
        path: "etc/lpoco-health/health.env".into(),
        text: env,
        executable: false,
    });
    Ok(files)
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = std::fs::read_dir(dir)
        .map_err(|e| at(dir, e))?
        .map(|e| e.map(|e| e.path()).map_err(|e| at(dir, e)))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

fn at(path: &Path, why: impl std::fmt::Display) -> String {
    format!("{}: {why}", path.display())
}

fn utf8(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{} is not UTF-8", path.display()))
}

/// What device.toml says of the root; read at the top of main, where a dry run finds a missing key.
struct Facts {
    osfact: String,
    osfact_sha256: String,
    distribution_sha256: String,
    /// lab-tools' commons parts the composition takes, `parts/health/awake.toml` and `suite.toml` at the osfact tag
    awake_sha256: String,
    suite_sha256: String,
    /// and `parts/console/readable.toml`
    console_sha256: String,
    /// and `parts/boot/restart-word.toml`
    restart_word_sha256: String,
    image_install: String,
    image_install_sha256: String,
    /// the image's name in the set, the one whose lease `[install.lease]` declares
    image: String,
    out: String,
    note: String,
    /// what of the phone's own firmware the root carries (`firmware.rs`), words apart
    root_firmware: String,
    /// the folder the pack was kept in, once it is
    kept: OnceCell<PathBuf>,
}

#[derive(Clone)]
pub struct Root(Rc<Facts>);

impl Root {
    pub fn from_device() -> Root {
        Root(Rc::new(Facts {
            osfact: proc("osfact").text(),
            osfact_sha256: proc("osfact_sha256").text(),
            distribution_sha256: proc("distribution_sha256").text(),
            awake_sha256: proc("awake_sha256").text(),
            suite_sha256: proc("suite_sha256").text(),
            console_sha256: proc("console_sha256").text(),
            restart_word_sha256: proc("restart_word_sha256").text(),
            image_install: proc("image_install").text(),
            image_install_sha256: proc("image_install_sha256").text(),
            image: proc("image").text(),
            out: proc("out").text(),
            note: proc("note").text(),
            root_firmware: proc("root_firmware").text(),
            kept: OnceCell::new(),
        }))
    }

    fn out(&self) -> Result<PathBuf, String> {
        declared_path(&self.0.out)
    }

    /// Where the pinned osfact and its distribution file are kept, named by the release.
    fn tools(&self) -> Result<PathBuf, String> {
        Ok(self.out()?.join(".tools").join(&self.0.osfact))
    }

    fn program(&self) -> Result<PathBuf, String> {
        Ok(self.tools()?.join("osfact"))
    }

    fn reference_distribution(&self) -> Result<PathBuf, String> {
        Ok(self.tools()?.join("debian.toml"))
    }

    /// The distribution osfact is given: the pinned reference, with device.toml's packages of another suite.
    fn distribution(&self) -> Result<PathBuf, String> {
        Ok(self.tools()?.join("surya-debian.toml"))
    }

    /// The commons folder: `parts/` with the parts of lab-tools the composition takes, fetched at the osfact tag.
    fn commons(&self) -> Result<PathBuf, String> {
        Ok(self.tools()?.join("commons"))
    }

    fn packing(&self) -> Result<PathBuf, String> {
        Ok(self.out()?.join(".packing"))
    }

    fn image_install(&self) -> Result<PathBuf, String> {
        Ok(self
            .out()?
            .join(".tools")
            .join(format!("image-install-{}", self.0.image_install))
            .join("image-install"))
    }

    /// The folder `osfact pack --built` reads: the boot image's kernel and ramdisk.
    fn built(&self) -> Result<PathBuf, String> {
        Ok(self.out()?.join(".built"))
    }

    pub fn fetch_the_pinned_osfact(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let f = &v.0;
            let tools = v.tools()?;
            std::fs::create_dir_all(&tools).map_err(|e| at(&tools, e))?;
            fetch(
                &format!("{RELEASES}/osfact-v{}/osfact-x86_64", f.osfact),
                &f.osfact_sha256,
                &v.program()?,
            )?;
            std::fs::set_permissions(v.program()?, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{e}"))?;
            fetch(
                &format!(
                    "{SOURCES}/osfact-v{}/osfact/distributions/debian/distribution.toml",
                    f.osfact
                ),
                &f.distribution_sha256,
                &v.reference_distribution()?,
            )?;
            let reference = v.reference_distribution()?;
            let reference = std::fs::read_to_string(&reference).map_err(|e| at(&reference, e))?;
            let ours = v.distribution()?;
            std::fs::write(&ours, with_from_suite(&reference, &manifest())?)
                .map_err(|e| at(&ours, e))?;

            let commons = v.commons()?;
            for (part, sha256) in [
                ("health/awake", &f.awake_sha256),
                ("health/suite", &f.suite_sha256),
                ("console/readable", &f.console_sha256),
                ("boot/restart-word", &f.restart_word_sha256),
            ] {
                let part = format!("parts/{part}.toml");
                let file = commons.join(&part);
                if let Some(folder) = file.parent() {
                    std::fs::create_dir_all(folder).map_err(|e| at(folder, e))?;
                }
                fetch(
                    &format!("{SOURCES}/osfact-v{}/{part}", f.osfact),
                    sha256,
                    &file,
                )?;
            }
            let mut ask = Command::new(v.program()?);
            ask.arg("--version");
            let said = said(ask)?;
            let want = format!("osfact {}", f.osfact);
            (said.trim() == want)
                .then_some(())
                .ok_or_else(|| format!("the program says '{}', not '{want}'", said.trim()))
        }
    }

    pub fn fetch_the_pinned_image_install(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let f = &v.0;
            let program = v.image_install()?;
            let tools = program.parent().ok_or("no folder for image-install")?;
            std::fs::create_dir_all(tools).map_err(|e| at(tools, e))?;
            fetch(
                &format!(
                    "{RELEASES}/image-install-v{}/image-install-x86_64",
                    f.image_install
                ),
                &f.image_install_sha256,
                &program,
            )?;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| at(&program, e))?;
            let mut ask = Command::new(&program);
            ask.arg("--version");
            let said = said(ask)?;
            let want = format!("image-install {}", f.image_install);
            (said.trim() == want)
                .then_some(())
                .ok_or_else(|| format!("the program says '{}', not '{want}'", said.trim()))
        }
    }

    /// The pinned image-install, run in the lab's folder on the lab's declaration.
    fn planner(&self, verb: &[&str]) -> Result<String, String> {
        let mut cmd = Command::new(self.image_install()?);
        cmd.current_dir(base())
            .args(verb)
            .args(["--device", "device.toml"]);
        said(cmd)
    }

    pub fn image_install_reads_the_install(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            v.planner(&["check", "--image", &v.0.image])
                .map(|s| println!("{s}"))
        }
    }

    /// The boot image's kernel (its device tree appended) and the small image's ramdisk, each held to its sha256: what
    /// the pack makes the boot image of. NOT the image the root is entered from: its petter enters no root.
    pub fn lay_out_the_boot_images_files(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || lay_out(&manifest(), &v.built()?)
    }

    /// The pinned osfact, run in the lab's folder on the lab's declaration and the pinned distribution.
    fn osfact(&self, verb: &[&str]) -> Result<String, String> {
        let mut cmd = Command::new(self.program()?);
        cmd.current_dir(base())
            .args(verb)
            .args(["--device", "device.toml", "--distro"])
            .arg(self.distribution()?)
            .arg("--commons")
            .arg(self.commons()?);
        said(cmd)
    }

    pub fn osfact_reads_the_declaration_and_its_parts(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || v.osfact(&["check"]).map(|s| println!("{s}"))
    }

    pub fn the_parts_carry_rootfs_own_files(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let answer = v.osfact(&["compose", "--format", "json"])?;
            let composed: Composed =
                serde_json::from_str(&answer).map_err(|e| format!("osfact compose: {e}"))?;
            carries_the_health_check(&composed)?;
            let mut ours = our_files(&base().join("rootfs"))?;
            ours.extend(health_files(&base())?);
            let found = disagreements(&composed, &ours);
            found
                .is_empty()
                .then_some(())
                .ok_or_else(|| found.join("\n"))
        }
    }

    /// The root image, the boot image and root.tar.gz, the root as it is pushed into the phone's memory. osfact builds
    /// the root twice from nothing and gzips it twice, and refuses two that differ.
    pub fn pack_the_images(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let out = v.packing()?;
            remove_a_stopped_pack(&out)?;
            let built = v.built()?;
            let mut verb = vec![
                "pack",
                "now",
                "--built",
                utf8(&built)?,
                "--out",
                utf8(&out)?,
                "--image",
                &v.0.image,
            ];
            let size = size_args(&manifest())?;
            verb.extend(size.iter().map(String::as_str));
            let said = v.osfact(&verb)?;
            println!("{said}");
            take_the_pack_folder(&said, &out)
        }
    }

    /// The files of the archive that is pushed to the phone.
    fn tree(&self) -> Result<PathBuf, String> {
        Ok(self.packing()?.join("tree"))
    }

    fn archive(&self) -> Result<PathBuf, String> {
        Ok(self.packing()?.join("root.tar.gz"))
    }

    pub fn read_the_root_out_of_its_archive(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let tree = v.tree()?;
            std::fs::create_dir(&tree).map_err(|e| at(&tree, e))?;
            let mut tar = Command::new("tar");
            tar.arg("-xzf").arg(v.archive()?).arg("-C").arg(&tree);
            said(tar).map(drop)
        }
    }

    /// osfact asks the files of the pushed archive; what it answered is kept beside the images.
    pub fn the_root_is_its_composition(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let answers = v.osfact(&["verify", "--root", utf8(&v.archive()?)?])?;
            println!("{answers}");
            let kept = v.packing()?.join("verify.txt");
            std::fs::write(&kept, answers).map_err(|e| at(&kept, e))
        }
    }

    pub fn the_kernel_in_the_root_is_the_boot_images(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || crate::kernel_in_root::holds(&v.tree()?)
    }

    pub fn the_root_touches_no_storage(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || crate::storage::holds(&v.tree()?, &v.packing()?.join("packages"))
    }

    pub fn the_root_carries_the_firmware_named(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || crate::firmware::holds(&v.tree()?, &v.0.root_firmware)
    }

    pub fn the_root_stays_as_built(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || crate::as_built::holds(&v.tree()?)
    }

    /// `out/VERSION/`, VERSION the start of image-set.json's sha256, which names every image's sum: the same images are
    /// kept once, and another boot image over the same root is another folder. osfact's build folder is not kept;
    /// `kept/` (the package files) is, so the root can be packed again with no network.
    pub fn keep_it_with_its_sums(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let packing = v.packing()?;
            for read in [packing.join("work"), v.tree()?, v.built()?] {
                std::fs::remove_dir_all(&read).map_err(|e| at(&read, e))?;
            }
            let note = packing.join("NOTE");
            std::fs::write(&note, format!("{}\n", v.0.note)).map_err(|e| at(&note, e))?;
            let names = entries(&packing)?
                .into_iter()
                .filter(|p| p.is_file())
                .map(|p| {
                    p.file_name()
                        .map(Path::new)
                        .ok_or_else(|| "no file name".to_string())
                        .and_then(utf8)
                        .map(String::from)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let mut sha256sum = Command::new("sha256sum");
            sha256sum.current_dir(&packing).args(&names);
            let sums = said(sha256sum)?;
            let version = v.out()?.join(version_of(&sums)?);
            std::fs::write(packing.join("SHA256SUMS"), &sums).map_err(|e| at(&packing, e))?;
            if version.exists() {
                let kept = std::fs::read_to_string(version.join("SHA256SUMS"))
                    .map_err(|e| at(&version, e))?;
                println!(
                    "{} is kept already{}",
                    version.display(),
                    if kept == sums {
                        ", with the same sums"
                    } else {
                        "; this pack's note or other files beside the images differ and are not kept"
                    }
                );
                std::fs::remove_dir_all(&packing).map_err(|e| at(&packing, e))?;
            } else {
                std::fs::rename(&packing, &version).map_err(|e| at(&version, e))?;
                println!("kept: {}", version.display());
            }
            v.0.kept
                .set(version)
                .map_err(|_| "the pack was kept twice".to_string())
        }
    }

    /// image-install's plan of the install of the kept set, from what device.toml says now; it names each file by path
    /// and sha256, so it is made where the files stay. Made only: nothing is run.
    pub fn plan_the_install_of_the_kept_set(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let kept = v.0.kept.get().ok_or("nothing is kept")?;
            v.planner(&["plan", "now", "--set", utf8(&kept.join("image-set.json"))?])
                .map(|s| println!("{s}"))
        }
    }
}

/// osfact lays a pack in a folder of `out` named by the root image's sum, and says it as `pack folder: PATH`. What it holds
/// becomes `out` itself: our own name for a kept set comes from the sums of all its files (`keep_it_with_its_sums`).
fn take_the_pack_folder(said: &str, out: &Path) -> Result<(), String> {
    let folder = said
        .lines()
        .find_map(|line| line.trim().strip_prefix("pack folder: "))
        .map(PathBuf::from)
        .ok_or("osfact pack named no `pack folder: PATH`")?;
    if folder.parent() != Some(out) {
        return Err(format!(
            "osfact's pack folder {} is not in {}",
            folder.display(),
            out.display()
        ));
    }
    for path in entries(&folder)? {
        let name = path.file_name().ok_or("no file name")?;
        let to = out.join(name);
        if to.exists() {
            return Err(format!("{} is there already", to.display()));
        }
        std::fs::rename(&path, &to).map_err(|e| at(&path, e))?;
    }
    std::fs::remove_dir(&folder).map_err(|e| at(&folder, e))
}

/// The boot image's kernel with its device tree appended and the ramdisk of the second small image (`root_name`, the
/// one a pushed root is entered from), as `built/kernel` and `built/ramdisk`: the kernel and the tree held to the
/// sums `[procedures.surya-pack-small-image]` declares, the ramdisk to the sum its packer kept beside it.
fn lay_out(file: &toml::Value, built: &Path) -> Result<(), String> {
    let table = ["procedures", "surya-pack-small-image"];
    let small = |key: &str| crate::kernel_in_root::said(file, &table, key);
    let held = |path: &Path, sum: &str| -> Result<Vec<u8>, String> {
        let bytes = std::fs::read(path).map_err(|e| at(path, e))?;
        (sha256_hex(&bytes) == sum)
            .then_some(bytes)
            .ok_or_else(|| format!("{} has not the sha256 declared for it", path.display()))
    };
    let kernel_dir = declared_path(small("root_kernel_dir")?)?;
    let mut kernel = held(
        &kernel_dir.join(small("kernel")?),
        small("root_kernel_sha256")?,
    )?;
    kernel.extend(held(
        &kernel_dir.join(small("dtb")?),
        small("root_dtb_sha256")?,
    )?);
    let out = declared_path(small("out")?)?;
    let name = format!("ramdisk-{}.gz", small("root_name")?);
    let sums = out.join("SHA256SUMS");
    let sums = std::fs::read_to_string(&sums).map_err(|e| at(&sums, e))?;
    let sum = sum_of(&sums, &name).ok_or_else(|| format!("no sum of {name} is kept"))?;
    let ramdisk = held(&out.join(&name), sum)?;
    std::fs::create_dir_all(built).map_err(|e| at(built, e))?;
    for (name, bytes) in [("kernel", kernel), ("ramdisk", ramdisk)] {
        let path = built.join(name);
        std::fs::write(&path, bytes).map_err(|e| at(&path, e))?;
    }
    Ok(())
}

/// The kept folder's name, from the pack's SHA256SUMS.
fn version_of(sums: &str) -> Result<&str, String> {
    sum_of(sums, "image-set.json")
        .and_then(|sum| sum.get(..12))
        .ok_or_else(|| "osfact made no image-set.json".into())
}

/// The sum `sha256sum` wrote for `name`.
fn sum_of<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines()
        .find_map(|l| l.strip_suffix(name)?.strip_suffix("  "))
}

/// URL into FILE, held to its sha256; a file that has it already is not fetched again.
pub(crate) fn fetch(url: &str, sha256: &str, file: &Path) -> Result<(), String> {
    let holds = |f: &Path| std::fs::read(f).is_ok_and(|b| sha256_hex(&b) == sha256);
    if holds(file) {
        return Ok(());
    }
    let mut curl = Command::new("curl");
    curl.args(["-fsSL", "--retry", "3", "-o"])
        .arg(file)
        .arg(url);
    said(curl)?;
    if holds(file) {
        return Ok(());
    }
    std::fs::remove_file(file).map_err(|e| at(file, e))?;
    Err(format!("{url} has not the sha256 device.toml declares"))
}

/// A program's standard output; a program that fails is an error with both its streams.
fn said(cmd: Command) -> Result<String, String> {
    let done = run(cmd, "")?;
    if done.ok {
        Ok(done.out)
    } else {
        Err(format!("{}{}", done.out, done.err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the pinned osfact's `compose --format json` said of this lab's device.toml and parts/; renewed with the pin.
    const COMPOSED: &str = include_str!("../tests/fixtures/compose.cap");

    #[test]
    fn the_pack_folder_osfact_names_becomes_the_packing_folder() {
        let out = std::env::temp_dir().join(format!("surya-pack-folder-{}", std::process::id()));
        let folder = out.join("6b7dbae2bbff");
        std::fs::create_dir_all(folder.join("work")).unwrap();
        std::fs::write(folder.join("root.tar.gz"), "root").unwrap();
        let said = format!("built twice: equal\npack folder: {}\n", folder.display());
        assert!(take_the_pack_folder("built twice: equal\n", &out).is_err());
        assert!(take_the_pack_folder("pack folder: /elsewhere/6b7dbae2bbff", &out).is_err());
        take_the_pack_folder(&said, &out).unwrap();
        assert_eq!(
            std::fs::read_to_string(out.join("root.tar.gz")).unwrap(),
            "root"
        );
        assert!(out.join("work").is_dir() && !folder.exists());
        std::fs::remove_dir_all(&out).unwrap();
    }

    fn composed() -> Composed {
        serde_json::from_str(COMPOSED).expect("osfact's answer")
    }

    /// The text osfact's answer says the composition places at `SYSCTL`, way-back's one file.
    fn sysctl_text() -> String {
        composed()
            .files
            .into_iter()
            .find(|f| f.path == SYSCTL)
            .expect("way-back's file in the answer")
            .content
    }

    #[test]
    fn packages_of_testing_are_named_one_by_one_after_the_reference() {
        let of =
            |device: &str| with_from_suite("[distro]\n", &toml::from_str(device).expect("toml"));
        assert_eq!(of("").unwrap(), "[distro]\n");
        let with = of("[procedures.surya-pack-root]\nfrom_suite = \"forky\"\nfrom_suite_packages = \"rmtfs tqftpserv\"\n").unwrap();
        let read: toml::Value = toml::from_str(&with).unwrap();
        let suite = &read["from_suite"][0];
        assert_eq!(suite["suite"].as_str(), Some("forky"));
        assert_eq!(suite["only"].as_array().unwrap().len(), 2, "{with}");
        assert!(of("[procedures.surya-pack-root]\nfrom_suite = \"forky\"\n").is_err());
    }

    #[test]
    fn the_images_size_is_said_to_pack_only_where_the_device_says_one() {
        let of = |device: &str| size_args(&toml::from_str(device).expect("toml"));
        assert_eq!(of(""), Ok(vec![]));
        assert_eq!(
            of("[procedures.surya-pack-root]\nsize_mib = 768\n"),
            Ok(vec!["--size-mib".into(), "768".into()])
        );
        assert!(of("[procedures.surya-pack-root]\nsize_mib = \"768\"\n").is_err());
    }

    #[test]
    fn what_a_stopped_pack_left_is_removed_and_nothing_there_is_no_fault() {
        let out = std::env::temp_dir().join(format!("surya-stopped-{}", std::process::id()));
        std::fs::create_dir_all(out.join("work/tree-1/etc")).unwrap();
        std::fs::write(out.join("work/tree-1/etc/x"), "x").unwrap();
        remove_a_stopped_pack(&out).unwrap();
        assert!(!out.exists());
        remove_a_stopped_pack(&out).unwrap();
    }

    #[test]
    fn the_root_keeps_the_phone_awake_and_has_its_health_check() {
        let names: Vec<String> = composed().parts.iter().map(|p| p.name.clone()).collect();
        assert!(names.iter().any(|n| n == "health/awake"), "{names:?}");
        carries_the_health_check(&composed()).unwrap();
    }

    fn way_back(text: &str, path: &str, executable: bool) -> Ours {
        Ours {
            part: "way-back".into(),
            path: path.into(),
            text: text.into(),
            executable,
        }
    }

    const SYSCTL: &str = "usr/lib/sysctl.d/90-lpoco-way-back.conf";

    /// The small image's SHA256SUMS as its packer kept it, 2026-12-23.
    const SUMS: &str = "1bff0dfc5597e2d62d39883601a109bbfc80c396dce6f992dcf74b17b7aed7ca  boot-surya-small.img\n75ebf631740e9dcbf060675703ff6a47024ca8b3dd1ba9527452f7375d1b198e  ramdisk-surya-small.gz\n";

    #[test]
    fn the_ramdisks_sum_is_read_from_its_packers_list() {
        assert_eq!(
            sum_of(SUMS, "ramdisk-surya-small.gz"),
            Some("75ebf631740e9dcbf060675703ff6a47024ca8b3dd1ba9527452f7375d1b198e")
        );
        assert_eq!(sum_of(SUMS, "surya-small.gz"), None);
        assert_eq!(sum_of(SUMS, "ramdisk-surya-root.gz"), None);
    }

    /// Two lines of the SHA256SUMS kept with the pack of 2026-12-23.
    const PACK_SUMS: &str = "c6120bb17c78fbc009b7e31b71f258774f2d81233f6dfcd6d8b7987838f7b93a  image-set.json\nd9377c01c2fb94cda4513f72e2534106f3c568425a6df579b24b55dbe4b78b94  rootfs.img\n";

    #[test]
    fn the_kept_folder_is_named_by_the_set_and_so_by_every_image() {
        assert_eq!(version_of(PACK_SUMS), Ok("c6120bb17c78"));
        assert!(version_of(SUMS).is_err());
    }

    #[test]
    fn a_kernel_with_another_sum_is_not_laid_out() {
        let dir = std::env::temp_dir().join(format!("surya-built-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Image.gz"), b"another kernel").unwrap();
        let text = format!(
            "[procedures.surya-pack-small-image]\nroot_kernel_dir = {:?}\nkernel = \"Image.gz\"\nroot_kernel_sha256 = \"00\"\n",
            dir.display().to_string()
        );
        let said = lay_out(&toml::from_str(&text).unwrap(), &dir.join("built"));
        assert!(said.unwrap_err().contains("has not the sha256"));
        assert!(!dir.join("built").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// `[install]` says again what the start from memory and the small image say: held equal here.
    #[test]
    fn the_install_says_what_the_start_and_the_image_say() {
        let file = manifest();
        let install = &file["install"];
        let start = &file["procedures"]["surya-start-from-memory"];
        let lease = &install["lease"]["surya-root"];
        assert_eq!(lease["path"], start["lease"]);
        // the second image's hard limit is its own: the root is held for an hour
        assert_eq!(
            lease["hard_limit"],
            file["procedures"]["surya-pack-small-image"]["root_hard_limit"]
        );
        // the image declared for the lease is the one the run is given (its root_sha256 is the root image's, rootfs.img,
        // which the packer holds; the run's is the pushed root.tar.gz's)
        assert_eq!(
            file["images"]["surya-root"]["sha256"],
            file["procedures"]["surya-start-root-from-memory"]["image_sha256"]
        );
        // the new root's own reach and period: the petter takes no deadline further ahead than its lease_ahead, and
        // image-install does not ask that one lost write (10 s) and two periods fit short of the reach
        let secs = |key: &str| lease[key].as_integer().unwrap();
        assert!(secs("reach") < start["lease_ahead"].as_integer().unwrap());
        assert!(secs("reach") > 2 * secs("period") + 10);
        let net = file["procedures"]["surya-pack-small-image"]["net"]
            .as_integer()
            .unwrap();
        let address = format!("172.16.{net}.1");
        for table in ["connection", "root_connection"] {
            assert_eq!(install[table]["address"].as_str(), Some(address.as_str()));
        }
        assert_eq!(install["connection"]["shell_port"], start["shell_port"]);
        assert_eq!(install["way_back"]["command"], start["restart"]);
        assert_eq!(file["boot"]["back_wait"], start["back_wait"]);
        // the root is read before it is restarted, by the run and not by image-install
        assert_eq!(install["after"].as_str(), Some("stay"));
        assert_eq!(
            install["root"]["path"],
            file["procedures"]["surya-pack-small-image"]["root_mount"]
        );
        // nothing is pushed to an image whose petter holds no watchdog, by the petter's own words
        let receive = install["root"]["receive"].as_str().unwrap();
        assert!(receive.contains(crate::petter::GUARDED), "{receive}");
        // nor before the lab machine reads the kernel log: the hand-over is not asked of an image nobody would read
        let log_port = &file["procedures"]["surya-start-root-from-memory"]["log_port"];
        assert!(
            receive.contains(&format!("\":{log_port} .*ESTABLISHED\"")),
            "{receive}"
        );
        // a degraded root goes through, to be judged by what it says
        let check = install["root"]["check"].as_str().unwrap();
        assert!(check.contains("degraded"), "{check}");
    }

    #[test]
    fn the_same_text_at_the_same_path_agrees() {
        let ours = [way_back(&sysctl_text(), SYSCTL, false)];
        assert_eq!(disagreements(&composed(), &ours), Vec::<String>::new());
    }

    #[test]
    fn another_text_a_missing_file_and_another_mode_are_each_said() {
        let text = sysctl_text();
        let ours = [
            way_back("kernel.panic = 6\n", SYSCTL, false),
            way_back(&text, "etc/none.conf", false),
            way_back(&text, SYSCTL, true),
        ];
        let found = disagreements(&composed(), &ours);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].ends_with("its part places another text"));
        assert!(found[1].ends_with("no part places it"));
        assert!(found[2].ends_with("ours is executable"));
    }

    #[test]
    fn a_file_a_part_places_that_we_no_longer_have_is_said() {
        let ours = [way_back(&sysctl_text(), "etc/renamed.conf", false)];
        let found = disagreements(&composed(), &ours);
        assert!(
            found
                .iter()
                .any(|f| f.ends_with(&format!("{SYSCTL}, which we have not"))),
            "{found:?}"
        );
    }

    #[test]
    fn a_part_the_image_does_not_take_is_not_asked_of_it() {
        let mut sound = way_back("x", "usr/libexec/x", true);
        sound.part = "sound".into();
        assert!(disagreements(&composed(), &[sound]).is_empty());
    }

    #[test]
    fn health_is_the_roots_checks_and_the_env_of_device_toml() {
        let files = health_files(&base()).expect("health");
        let env = &files.last().expect("health.env").text;
        assert!(env.contains("DEVICE='xiaomi-surya'\n"), "{env}");
        assert!(env.contains("GAPS='fingerprint camera-rear camera-front'\n"));
        // nothing is expected of parts this root has not
        assert!(env.contains("ABSENT='wifi modem bluetooth sensors jack'\n"));
        assert!(env.contains("SOUND_CARDS=''\nREMOTEPROCS=''\n"));
        assert!(env.contains("/usr/lib/lpoco-health/device/base/boot-basics.sh"));
        assert!(!env.contains("amplifiers.sh"));
        assert_eq!(files.len(), 13, "twelve checks and health.env");
    }

    #[test]
    fn a_composition_without_the_health_check_is_refused() {
        let mut without = composed();
        without.parts.retain(|p| p.name != HEALTH);
        assert!(carries_the_health_check(&without)
            .unwrap_err()
            .contains("lab/health"));
    }

    #[test]
    fn a_parts_folder_is_read_with_each_files_path_on_the_phone() {
        let rootfs = std::env::temp_dir().join(format!("surya-rootfs-{}", std::process::id()));
        let part = rootfs.join("way-back");
        std::fs::create_dir_all(part.join("usr/lib/sysctl.d")).unwrap();
        std::fs::write(part.join(SYSCTL), sysctl_text()).unwrap();
        std::fs::write(part.join("README.md"), "not of the phone\n").unwrap();
        let ours = our_files(&rootfs);
        std::fs::remove_dir_all(&rootfs).unwrap();
        assert_eq!(ours, Ok(vec![way_back(&sysctl_text(), SYSCTL, false)]));
    }
}
