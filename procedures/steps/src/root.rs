//! The steps of `procedures/pack-root.rs`: surya's Debian root packed on the lab machine by the pinned osfact, from
//! device.toml and `parts/`, checked against its composition and kept with its sums. No phone is asked anything.
//! What the composition holds is asked of osfact (`compose --format json`), never read from the parts' TOML.

use crate::keep::sha256_hex;
use crate::reach::{base, declared_path, run};
use lpoco_attended::proc;
use lpoco_manifest::Manifest;
use serde::Deserialize;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

const RELEASES: &str = "https://github.com/linux-phone-oco/lab-tools/releases/download";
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

/// The part that carries the phone's own health checks and `health.env`. Not in the composition until a root can be
/// built with lpoco-health (device.toml says why); it is composed here so that its files are held all the same.
const HEALTH: &str = "lab/health";

/// What `lab/health` must place: each check of `[health] checks` where the suite looks for a device's own, and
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
    for layer in ["base", "shell", "telephony"] {
        let dir = lab.join(checks).join(layer);
        // as `suite put` takes them
        for path in entries(&dir)?
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "sh"))
        {
            let name = utf8(path.file_name().map(Path::new).unwrap_or(&path))?;
            files.push(Ours {
                part: HEALTH.into(),
                path: format!("usr/lib/lpoco-health/device/{layer}/{name}"),
                text: std::fs::read_to_string(&path).map_err(|e| at(&path, e))?,
                executable: false,
            });
        }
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
    out: String,
    note: String,
}

#[derive(Clone)]
pub struct Root(Rc<Facts>);

impl Root {
    pub fn from_device() -> Root {
        Root(Rc::new(Facts {
            osfact: proc("osfact").text(),
            osfact_sha256: proc("osfact_sha256").text(),
            distribution_sha256: proc("distribution_sha256").text(),
            out: proc("out").text(),
            note: proc("note").text(),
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

    fn distribution(&self) -> Result<PathBuf, String> {
        Ok(self.tools()?.join("debian.toml"))
    }

    fn packing(&self) -> Result<PathBuf, String> {
        Ok(self.out()?.join(".packing"))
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
                &v.distribution()?,
            )?;
            let mut ask = Command::new(v.program()?);
            ask.arg("--version");
            let said = said(ask)?;
            let want = format!("osfact {}", f.osfact);
            (said.trim() == want)
                .then_some(())
                .ok_or_else(|| format!("the program says '{}', not '{want}'", said.trim()))
        }
    }

    /// The pinned osfact, run in the lab's folder on the lab's declaration and the pinned distribution.
    fn osfact(&self, verb: &[&str]) -> Result<String, String> {
        let mut cmd = Command::new(self.program()?);
        cmd.current_dir(base())
            .args(verb)
            .args(["--device", "device.toml", "--distro"])
            .arg(self.distribution()?);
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
            let answer = v.osfact(&["compose", "--with", HEALTH, "--format", "json"])?;
            let composed: Composed =
                serde_json::from_str(&answer).map_err(|e| format!("osfact compose: {e}"))?;
            let mut ours = our_files(&base().join("rootfs"))?;
            ours.extend(health_files(&base())?);
            let found = disagreements(&composed, &ours);
            found
                .is_empty()
                .then_some(())
                .ok_or_else(|| found.join("\n"))
        }
    }

    /// osfact builds the root twice from nothing and refuses two builds that differ.
    pub fn pack_the_root(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let out = v.packing()?;
            if out.exists() {
                std::fs::remove_dir_all(&out).map_err(|e| at(&out, e))?;
            }
            v.osfact(&["rootfs", "now", "--out", utf8(&out)?])
                .map(|s| println!("{s}"))
        }
    }

    /// The files as they stand in the image that is kept, read out of it (debugfs, e2fsprogs: no mount, no root).
    fn tree(&self) -> Result<PathBuf, String> {
        Ok(self.packing()?.join("tree"))
    }

    pub fn read_the_root_out_of_its_image(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let packing = v.packing()?;
            let tree = v.tree()?;
            std::fs::create_dir(&tree).map_err(|e| at(&tree, e))?;
            // debugfs says on stderr that it cannot give the files their owners; osfact does not ask for owners
            let mut debugfs = Command::new("debugfs");
            debugfs
                .current_dir(&packing)
                .args(["-R", "rdump / tree", "rootfs.img"]);
            said(debugfs)?;
            // debugfs ends with 0 also when it read nothing
            let release = tree.join("etc/os-release");
            release
                .symlink_metadata()
                .map(|_| ())
                .map_err(|e| at(&release, e))
        }
    }

    /// osfact asks the files of the image; what it answered is kept beside the image.
    pub fn the_root_is_its_composition(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let answers = v.osfact(&["verify", "--root", utf8(&v.tree()?)?])?;
            println!("{answers}");
            let kept = v.packing()?.join("verify.txt");
            std::fs::write(&kept, answers).map_err(|e| at(&kept, e))
        }
    }

    pub fn the_kernel_in_the_root_is_the_boot_images(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || crate::kernel_in_root::holds(&v.tree()?)
    }

    /// `out/VERSION/`, VERSION the start of rootfs.img's sha256: the same root is kept once. osfact's build folder is
    /// not kept; `kept/` (the package files) is, so the root can be packed again with no network.
    pub fn keep_it_with_its_sums(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let packing = v.packing()?;
            for read in [packing.join("work"), v.tree()?] {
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
            let image = sums
                .lines()
                .find_map(|l| l.strip_suffix("  rootfs.img"))
                .ok_or("osfact made no rootfs.img")?;
            let version = v.out()?.join(&image[..12]);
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
                        "; this pack's other files differ and are not kept"
                    }
                );
                return std::fs::remove_dir_all(&packing).map_err(|e| at(&packing, e));
            }
            std::fs::rename(&packing, &version).map_err(|e| at(&version, e))?;
            println!("kept: {}", version.display());
            Ok(())
        }
    }
}

/// URL into FILE, held to its sha256; a file that has it already is not fetched again.
fn fetch(url: &str, sha256: &str, file: &Path) -> Result<(), String> {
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
    const WAY_BACK: &str =
        include_str!("../../../rootfs/way-back/usr/lib/sysctl.d/90-lpoco-way-back.conf");

    fn composed() -> Composed {
        serde_json::from_str(COMPOSED).expect("osfact's answer")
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

    #[test]
    fn the_same_text_at_the_same_path_agrees() {
        let ours = [way_back(WAY_BACK, SYSCTL, false)];
        assert_eq!(disagreements(&composed(), &ours), Vec::<String>::new());
    }

    #[test]
    fn another_text_a_missing_file_and_another_mode_are_each_said() {
        let ours = [
            way_back("kernel.panic = 6\n", SYSCTL, false),
            way_back(WAY_BACK, "etc/none.conf", false),
            way_back(WAY_BACK, SYSCTL, true),
        ];
        let found = disagreements(&composed(), &ours);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].ends_with("its part places another text"));
        assert!(found[1].ends_with("no part places it"));
        assert!(found[2].ends_with("ours is executable"));
    }

    #[test]
    fn a_file_a_part_places_that_we_no_longer_have_is_said() {
        let ours = [way_back(WAY_BACK, "etc/renamed.conf", false)];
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
    fn health_is_every_check_and_the_env_of_device_toml() {
        let files = health_files(&base()).expect("health");
        let env = &files.last().expect("health.env").text;
        assert!(env.contains("DEVICE='xiaomi-surya'\n"), "{env}");
        assert!(env.contains("GAPS='fingerprint camera-rear camera-front'\n"));
        assert!(env.contains("TEST_VOLUME='20%'\n"));
        assert!(env.contains("/usr/lib/lpoco-health/device/base/amplifiers.sh"));
        assert!(files
            .iter()
            .any(|f| f.path == "usr/lib/lpoco-health/device/telephony/call-echo.sh"));
    }

    #[test]
    fn rootfs_way_back_is_read_with_its_path_on_the_phone() {
        let ours = our_files(&base().join("rootfs")).expect("rootfs/");
        assert!(ours.contains(&way_back(WAY_BACK, SYSCTL, false)));
        assert!(ours.iter().all(|f| f.path != "README.md"));
    }
}
