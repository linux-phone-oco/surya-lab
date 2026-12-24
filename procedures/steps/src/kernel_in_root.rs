//! What the kernel in surya's root must hold, read from the files osfact built (`root.rs` reads the tree out of the pushed
//! archive): the root's one module release is the one in the boot image's kernel, and its modules are that build's; the
//! kernel package ran nothing when it was installed, and the only kernel hook is our empty one. Installing a kernel
//! package on this phone must never write the boot partition: one slot, and Debian's hook writes it when the command
//! line holds `mobile.model=`.

use crate::keep::sha256_hex;
use crate::reach::{base, declared_path, manifest};
use std::path::Path;
use std::process::Command;

/// The package the root takes its kernel from, as `[package_files.debian]` names it.
const PACKAGE: &str = "linux-xiaomi-surya";

/// The one hook the root may hold where kernel packages look for hooks: ours, which does nothing.
const HOOK: &str = "zz-qcom-bootimg";

/// Debian's word on the command line that makes its hook write the boot partition.
pub(crate) const WRITES_BOOT: &str = "mobile.model=";

/// The files of a package that dpkg runs, or that make it run another's.
const RUN_AT_INSTALL: [&str; 6] = [
    "preinst", "postinst", "prerm", "postrm", "config", "triggers",
];

/// The release a kernel says of itself (`Linux version RELEASE (...)`, in its uncompressed Image).
fn banner_release(image: &[u8]) -> Option<&str> {
    const BANNER: &[u8] = b"Linux version ";
    let at = image.windows(BANNER.len()).position(|w| w == BANNER)?;
    let rest = &image[at + BANNER.len()..];
    let word = &rest[..rest.iter().position(|b| *b == b' ')?];
    std::str::from_utf8(word).ok()
}

fn one_release(modules: &[String], kernel: &str) -> Result<(), String> {
    match modules {
        [one] if one == kernel => Ok(()),
        _ => Err(format!(
            "the root holds modules for {modules:?}; the boot image's kernel is {kernel}, and its release alone"
        )),
    }
}

/// `info`: the names in the root's `var/lib/dpkg/info`.
fn ran_nothing(info: &[String]) -> Result<(), String> {
    let listed = format!("{PACKAGE}.list");
    if !info.contains(&listed) {
        return Err(format!("{PACKAGE} is not installed in the root ({listed})"));
    }
    let runs: Vec<&String> = info
        .iter()
        .filter(|name| {
            name.split_once('.')
                .is_some_and(|(of, kind)| of == PACKAGE && RUN_AT_INSTALL.contains(&kind))
        })
        .collect();
    runs.is_empty()
        .then_some(())
        .ok_or_else(|| format!("the kernel package runs something when installed: {runs:?}"))
}

/// `hooks`: the names in the root's `etc/kernel/postinst.d`; `text`: what stands in our hook's place there.
fn only_our_hook(hooks: &[String], text: &str) -> Result<(), String> {
    if hooks != [HOOK] {
        return Err(format!(
            "etc/kernel/postinst.d holds {hooks:?}, not our {HOOK} alone"
        ));
    }
    does_nothing(text).map_err(|why| format!("{HOOK} in the root is not an empty hook: {why}"))
}

/// A shell script of comments and `exit 0` alone: whoever runs it, nothing is written.
fn does_nothing(script: &str) -> Result<(), String> {
    let mut lines = script.lines();
    if lines.next() != Some("#!/bin/sh") {
        return Err("its first line is not #!/bin/sh".into());
    }
    lines
        .map(str::trim)
        .find(|l| !(l.is_empty() || l.starts_with('#') || *l == "exit 0"))
        .map_or(Ok(()), |l| Err(format!("it would run `{l}`")))
}

fn never_writes_boot(cmdline: &str) -> Result<(), String> {
    (!cmdline.contains(WRITES_BOOT))
        .then_some(())
        .ok_or_else(|| {
            format!("[boot] cmdline holds {WRITES_BOOT}: Debian's hook would write boot")
        })
}

/// A string of device.toml, or which one is missing.
pub(crate) fn said<'a>(
    file: &'a toml::Value,
    table: &[&str],
    key: &str,
) -> Result<&'a str, String> {
    table
        .iter()
        .try_fold(file, |at, name| at.get(name))
        .and_then(|at| at.get(key))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            format!(
                "{}/device.toml: no [{}] {key}",
                base().display(),
                table.join(".")
            )
        })
}

/// The kernel of the boot image (the second small image's, `root_*` of `[procedures.surya-pack-small-image]`), held to
/// its sha256 and unpacked.
fn boot_images_kernel(file: &toml::Value) -> Result<Vec<u8>, String> {
    let table = ["procedures", "surya-pack-small-image"];
    let kernel =
        declared_path(said(file, &table, "root_kernel_dir")?)?.join(said(file, &table, "kernel")?);
    if sha256_hex(&read(&kernel)?) != said(file, &table, "root_kernel_sha256")? {
        return Err(format!(
            "{} has not the sha256 device.toml declares",
            kernel.display()
        ));
    }
    let unpacked = Command::new("gzip")
        .arg("-dc")
        .arg(&kernel)
        .output()
        .map_err(|e| format!("gzip: {e}"))?;
    unpacked
        .status
        .success()
        .then_some(unpacked.stdout)
        .ok_or_else(|| String::from_utf8_lossy(&unpacked.stderr).into_owned())
}

fn names(dir: &Path) -> Result<Vec<String>, String> {
    let mut names = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .map(|entry| {
            entry
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .map_err(|e| format!("{}: {e}", dir.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    Ok(names)
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The root at `tree` against the boot image's uncompressed kernel; the release both hold.
fn tree_holds(tree: &Path, image: &[u8]) -> Result<String, String> {
    let release = banner_release(image).ok_or("the boot image's kernel says no release")?;
    let modules = tree.join("usr/lib/modules");
    one_release(&names(&modules)?, release)?;
    let modules = modules.join(release);
    // the package's copy of its own kernel: modules of another build with the same release would differ here
    if read(&modules.join("vmlinuz"))? != image {
        return Err(
            "the root's vmlinuz is not the boot image's kernel: its modules are another build's"
                .into(),
        );
    }
    // the package runs nothing at install, so what modprobe reads must come with it
    read(&modules.join("modules.dep"))?;
    ran_nothing(&names(&tree.join("var/lib/dpkg/info"))?)?;
    let hooks = tree.join("etc/kernel/postinst.d");
    let text = read(&hooks.join(HOOK))?;
    only_our_hook(&names(&hooks)?, &String::from_utf8_lossy(&text))?;
    Ok(release.into())
}

/// The root read out of its archive at `tree`, against the boot image's kernel and command line.
pub(crate) fn holds(tree: &Path) -> Result<(), String> {
    let file = manifest();
    never_writes_boot(said(&file, &["boot"], "cmdline")?)?;
    let release = tree_holds(tree, &boot_images_kernel(&file)?)?;
    println!("the root's modules and the boot image's kernel: {release}; {PACKAGE} ran nothing; the one kernel hook is our empty one");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The banner as the kept kernel holds it, captured 2026-12-23
    /// (`zcat Image.gz | grep -a -o "Linux version [^ ]* ([^)]*)"`, running-fd78d17954a8-1).
    const BANNER: &[u8] = b"\0Linux version 7.1.0-sm7150-calls+ (surya-lab@lab) \0";
    const RELEASE: &str = "7.1.0-sm7150-calls+";

    fn words(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).into()).collect()
    }

    const PART: &str = include_str!("../../../parts/kernel.toml");

    /// The hook as the part places it.
    fn our_hook() -> String {
        crate::placed(PART, &format!("etc/kernel/postinst.d/{HOOK}"))
    }

    /// A root with what the check reads, at the paths the packed root has them.
    fn root(name: &str, vmlinuz: &[u8]) -> std::path::PathBuf {
        let hook = our_hook();
        let tree = std::env::temp_dir().join(format!("surya-kernel-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        for (path, bytes) in [
            (format!("usr/lib/modules/{RELEASE}/vmlinuz"), vmlinuz),
            (
                format!("usr/lib/modules/{RELEASE}/modules.dep"),
                b"".as_slice(),
            ),
            (format!("var/lib/dpkg/info/{PACKAGE}.list"), b""),
            (format!("etc/kernel/postinst.d/{HOOK}"), hook.as_bytes()),
        ] {
            let path = tree.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        tree
    }

    #[test]
    fn the_release_is_what_the_kernel_says_of_itself() {
        assert_eq!(banner_release(BANNER), Some(RELEASE));
        assert_eq!(banner_release(b"no banner"), None);
    }

    #[test]
    fn a_root_with_this_kernel_holds_and_another_builds_modules_do_not() {
        let good = root("good", BANNER);
        assert_eq!(tree_holds(&good, BANNER), Ok(RELEASE.into()));
        let other = root("other", b"another build");
        assert!(tree_holds(&other, BANNER)
            .unwrap_err()
            .contains("another build"));
        std::fs::remove_file(good.join(format!("usr/lib/modules/{RELEASE}/modules.dep"))).unwrap();
        assert!(tree_holds(&good, BANNER)
            .unwrap_err()
            .contains("modules.dep"));
        for tree in [good, other] {
            std::fs::remove_dir_all(tree).unwrap();
        }
    }

    #[test]
    fn one_release_and_the_kernels_passes() {
        assert!(one_release(&words(&[RELEASE]), RELEASE).is_ok());
        for wrong in [&[][..], &["6.12.57+deb13-arm64"], &[RELEASE, "6.12.57"]] {
            assert!(one_release(&words(wrong), RELEASE).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_kernel_package_with_a_script_is_refused_and_an_absent_one_too() {
        let plain = words(&["linux-xiaomi-surya.list", "linux-xiaomi-surya.md5sums"]);
        assert!(ran_nothing(&plain).is_ok());
        for kind in RUN_AT_INSTALL {
            let mut with = plain.clone();
            with.push(format!("linux-xiaomi-surya.{kind}"));
            assert!(ran_nothing(&with).is_err(), "{kind}");
        }
        // another package's script is not the kernel's
        let mut other = plain.clone();
        other.push("openssh-server.postinst".into());
        assert!(ran_nothing(&other).is_ok());
        assert!(ran_nothing(&words(&["openssh-server.list"])).is_err());
    }

    #[test]
    fn our_hook_stands_alone_and_does_nothing() {
        let ours = our_hook();
        assert!(only_our_hook(&words(&[HOOK]), &ours).is_ok());
        assert!(only_our_hook(&words(&[HOOK, "zz-update"]), &ours).is_err());
        assert!(only_our_hook(&words(&[]), &ours).is_err());
        for (script, why) in [
            ("#!/bin/sh\nmkbootimg --kernel x\nexit 0\n", "mkbootimg"),
            ("#!/bin/sh\nexit 0; mkbootimg\n", "mkbootimg"),
            ("#!/usr/bin/python3\nexit 0\n", "first line"),
            ("", "first line"),
        ] {
            let said = only_our_hook(&words(&[HOOK]), script).unwrap_err();
            assert!(said.contains(why), "{script:?}: {said}");
        }
    }

    #[test]
    fn this_bases_command_line_never_makes_debian_write_boot() {
        let file = manifest();
        let cmdline = said(&file, &["boot"], "cmdline").unwrap();
        assert!(never_writes_boot(cmdline).is_ok());
        assert!(never_writes_boot("panic=5 mobile.model=surya").is_err());
        assert!(said(&file, &["procedures", "none"], "kernel")
            .unwrap_err()
            .contains("no [procedures.none] kernel"));
    }

    #[test]
    fn the_part_that_names_the_package_places_our_hook() {
        let part: toml::Value = toml::from_str(PART).expect("parts/kernel.toml");
        assert_eq!(part["packages"][0].as_str(), Some(PACKAGE));
        assert_eq!(only_our_hook(&words(&[HOOK]), &our_hook()), Ok(()));
        let file = manifest();
        assert!(file["package_files"]["debian"][PACKAGE]["sha256"].is_str());
    }
}
