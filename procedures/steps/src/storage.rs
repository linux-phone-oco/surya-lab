//! The root touches no storage: it runs from memory, and nothing in it may look for, mount or swap on the phone's
//! disk (research surya-way-into-root). Read from the files of the pushed root and osfact's list of its packages:
//! no device line in fstab, no unit that mounts or swaps on a block device, systemd's generator that mounts
//! partitions by their type masked, none of the tools that open disks of their own, the PMIC watchdog blacklisted
//! and Debian's word that makes its hook write the boot partition nowhere.

use crate::kernel_in_root::WRITES_BOOT;
use std::path::{Path, PathBuf};

/// Where systemd reads units (lib is a link to usr/lib in trixie).
const UNIT_DIRS: [&str; 4] = [
    "etc/systemd/system",
    "run/systemd/system",
    "usr/local/lib/systemd/system",
    "usr/lib/systemd/system",
];

/// Mounts the partitions of the disk it finds, by their GPT type, with no line anywhere asking for it.
const GPT_GENERATOR: &str = "etc/systemd/system-generators/systemd-gpt-auto-generator";

/// Packages that bring tools or services which open, assemble or swap on disks of their own, and the tools that send
/// SCSI commands past the read-only flag. The modem's two servers are not of them: [`modem_locks`] holds those.
const DISK_PACKAGES: [&str; 19] = [
    "udisks",
    "udisks2",
    "lvm2",
    "mdadm",
    "dmraid",
    "multipath-tools",
    "cryptsetup",
    "cryptsetup-bin",
    "cryptsetup-initramfs",
    "systemd-cryptsetup",
    "btrfs-progs",
    "zram-tools",
    "zram-config",
    "systemd-zram-generator",
    "dphys-swapfile",
    "systemd-repart",
    "qbootctl",
    "sg3-utils",
    "ufs-utils",
];

/// Sets every block device read-only as it appears (part no-storage). Its place in the root, and the line that does it.
const READ_ONLY_RULE: &str = "etc/udev/rules.d/60-surya-storage-read-only.rules";
const SET_READ_ONLY: &str = r#"ACTION!="remove", SUBSYSTEM=="block", KERNEL!="ram*|loop*|zram*", RUN+="/usr/sbin/blockdev --setro $devnode""#;

const PMIC_WATCHDOG: &str = "pm8916_wdt";

fn at(path: &Path, why: impl std::fmt::Display) -> String {
    format!("{}: {why}", path.display())
}

/// Every file and link under `dir`, links not followed.
fn files(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| at(dir, e))? {
        let entry = entry.map_err(|e| at(dir, e))?;
        let kind = entry.file_type().map_err(|e| at(&entry.path(), e))?;
        if kind.is_dir() {
            files(&entry.path(), found)?;
        } else if kind.is_file() || kind.is_symlink() {
            found.push(entry.path());
        }
    }
    Ok(())
}

fn under(tree: &Path, dir: &str) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let dir = tree.join(dir);
    if dir.is_dir() {
        files(&dir, &mut found)?;
    }
    found.sort();
    Ok(found)
}

/// systemd's mask: an empty file, or a link to /dev/null.
fn masked(path: &Path) -> Result<bool, String> {
    let meta = path.symlink_metadata().map_err(|e| at(path, e))?;
    if meta.is_symlink() {
        let to = std::fs::read_link(path).map_err(|e| at(path, e))?;
        return Ok(to == Path::new("/dev/null"));
    }
    Ok(meta.len() == 0)
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| at(path, e))
}

/// A source that names a disk: a path, or a tag of one (LABEL=, UUID=, PARTUUID=, PARTLABEL=).
fn names_a_disk(source: &str) -> bool {
    source.starts_with('/') || source.contains('=')
}

fn fstab_lines(fstab: &str) -> Vec<String> {
    fstab
        .lines()
        .filter(|line| {
            let mut fields = line.split_whitespace();
            match fields.next() {
                Some(spec) if !spec.starts_with('#') => {
                    names_a_disk(spec) || fields.nth(1) == Some("swap")
                }
                _ => false,
            }
        })
        .map(|line| format!("etc/fstab has a device line: {line}"))
        .collect()
}

/// What a mount unit or a drop-in of one says it mounts, where that is a disk.
fn disk_sources(unit: &str) -> impl Iterator<Item = &str> {
    // systemd takes spaces around the `=`
    unit.lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(key, _)| key.trim() == "What")
        .map(|(_, what)| what.trim())
        .filter(|what| names_a_disk(what))
}

/// The unit's name a file is of: its own, or the folder's for a drop-in (`data.mount.d/x.conf`).
fn unit_of(path: &Path) -> Option<&str> {
    let name = path.file_name()?.to_str()?;
    if !name.ends_with(".conf") {
        return Some(name);
    }
    path.parent()?.file_name()?.to_str()?.strip_suffix(".d")
}

/// The text of a unit; a link is followed inside the tree. One that points to nothing says nothing.
fn unit_text(tree: &Path, path: &Path) -> Result<Option<String>, String> {
    let meta = path.symlink_metadata().map_err(|e| at(path, e))?;
    if !meta.is_symlink() {
        return read_text(path).map(Some);
    }
    let to = std::fs::read_link(path).map_err(|e| at(path, e))?;
    let to = match to.strip_prefix("/") {
        Ok(inside) => tree.join(inside),
        Err(_) => path.parent().unwrap_or(tree).join(to),
    };
    if to.is_file() {
        read_text(&to).map(Some)
    } else {
        Ok(None)
    }
}

/// An `.automount` mounts what its `.mount` says, so the mount and swap units are all there is to read.
fn units(tree: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for dir in UNIT_DIRS {
        for path in under(tree, dir)? {
            let Some(unit) = unit_of(&path) else { continue };
            // `mount.d/` and `swap.d/` are drop-ins of every unit of the kind
            let swap = unit == "swap" || unit.ends_with(".swap");
            if !(swap || unit == "mount" || unit.ends_with(".mount")) || masked(&path)? {
                continue;
            }
            let shown = path.strip_prefix(tree).unwrap_or(&path).display();
            if swap {
                found.push(format!("{shown}: a swap unit"));
            } else if let Some(text) = unit_text(tree, &path)? {
                found.extend(disk_sources(&text).map(|what| format!("{shown}: it mounts {what}")));
            }
        }
    }
    Ok(found)
}

fn generator(tree: &Path) -> Result<Vec<String>, String> {
    let path = tree.join(GPT_GENERATOR);
    if path.symlink_metadata().is_ok() && masked(&path)? {
        Ok(Vec::new())
    } else {
        Ok(vec![format!("{GPT_GENERATOR} does not mask the generator")])
    }
}

/// The rule that sets block devices read-only is there, its line whole, and the program it runs is in the root.
fn read_only(tree: &Path) -> Result<Vec<String>, String> {
    let rule = tree.join(READ_ONLY_RULE);
    if !(rule.is_file() && read_text(&rule)?.lines().any(|l| l == SET_READ_ONLY)) {
        return Ok(vec![format!(
            "{READ_ONLY_RULE} does not set every block device read-only"
        )]);
    }
    if !tree.join("usr/sbin/blockdev").is_file() {
        return Ok(vec![format!("{READ_ONLY_RULE}: the root has no blockdev")]);
    }
    Ok(Vec::new())
}

/// `packages`: osfact's list of what the root has installed, `package NAME VERSION` a line.
fn packages(list: &str) -> Result<Vec<String>, String> {
    let installed: Vec<&str> = list
        .lines()
        .filter_map(|line| line.strip_prefix("package "))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect();
    if installed.is_empty() {
        return Err("osfact's packages file names no package".into());
    }
    Ok(installed
        .into_iter()
        .filter(|name| DISK_PACKAGES.contains(name))
        .map(|name| format!("the package {name} is installed"))
        .collect())
}

fn blacklisted(tree: &Path) -> Result<Vec<String>, String> {
    for dir in ["etc/modprobe.d", "usr/lib/modprobe.d"] {
        for path in under(tree, dir)? {
            if path.extension().is_none_or(|e| e != "conf") || masked(&path)? {
                continue;
            }
            if read_text(&path)?
                .lines()
                .any(|l| l.split_whitespace().eq(["blacklist", PMIC_WATCHDOG]))
            {
                return Ok(Vec::new());
            }
        }
    }
    Ok(vec![format!("{PMIC_WATCHDOG} is not blacklisted")])
}

fn writes_boot_word(tree: &Path) -> Result<Vec<String>, String> {
    let mut all = Vec::new();
    files(tree, &mut all)?;
    all.sort();
    let word = WRITES_BOOT.as_bytes();
    let mut found = Vec::new();
    for path in all {
        if path.symlink_metadata().map_err(|e| at(&path, e))?.is_file()
            && std::fs::read(&path)
                .map_err(|e| at(&path, e))?
                .windows(word.len())
                .any(|w| w == word)
        {
            let shown = path.strip_prefix(tree).unwrap_or(&path).display();
            found.push(format!("{shown} holds {WRITES_BOOT}"));
        }
    }
    Ok(found)
}

/// The modem's file server and its TFTP server (part wifi), the one way of the root to the phone's partitions.
const MODEM_SERVERS: [&str; 2] = ["rmtfs", "tqftpserv"];

/// What holds the line where they are installed, each file as parts/wifi.toml places it: rmtfs with -r in a unit of
/// /etc, which no package upgrade changes, every block device read-only before either server starts, and the radio's
/// partitions read-only as they appear.
const MODEM_PART: &str = include_str!("../../../parts/wifi.toml");
const MODEM_LOCKS: [&str; 5] = [
    "etc/systemd/system/rmtfs.service",
    "etc/systemd/system/tqftpserv.service.d/surya.conf",
    "etc/systemd/system/surya-storage-read-only.service",
    "usr/libexec/surya-storage-read-only",
    "etc/udev/rules.d/61-surya-radio-partitions-read-only.rules",
];

/// Units that would mount persist, or serve copies in place of the partitions.
const MODEM_MASKED: [&str; 2] = [
    "etc/systemd/system/tqftpserv-populate-readwrite.service",
    "etc/systemd/system/rmtfs-dir.service",
];

fn modem_locks(tree: &Path, list: &str) -> Result<Vec<String>, String> {
    let installed = list
        .lines()
        .filter_map(|line| line.strip_prefix("package "))
        .filter_map(|rest| rest.split_whitespace().next())
        .any(|name| MODEM_SERVERS.contains(&name));
    if !installed {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for path in MODEM_LOCKS {
        let file = tree.join(path);
        if !(file.is_file() && read_text(&file)? == crate::placed(MODEM_PART, path)) {
            found.push(format!("{path} is not as parts/wifi.toml places it"));
        }
    }

    // a drop-in would change what our unit runs
    for dir in UNIT_DIRS {
        for path in under(tree, &format!("{dir}/rmtfs.service.d"))? {
            let shown = path.strip_prefix(tree).unwrap_or(&path).display();
            found.push(format!("{shown}: a drop-in of rmtfs.service"));
        }
    }
    for path in MODEM_MASKED {
        let unit = tree.join(path);
        if !(unit.symlink_metadata().is_ok() && masked(&unit)?) {
            found.push(format!("{path} is not masked"));
        }
    }
    Ok(found)
}

/// The radio's own partitions, which only the modem's servers may name.
const RADIO_PARTITIONS: [&str; 5] = ["persist", "modemst1", "modemst2", "fsg", "fsc"];

/// The files that name one of them by its path and are let be: Debian's tqftpserv's unit that mounts persist and its
/// script, the unit masked ([`MODEM_MASKED`]).
const NAMES_A_RADIO_PARTITION: [&str; 2] = [
    "usr/lib/systemd/system/tqftpserv-populate-readwrite.service",
    "usr/libexec/tqftpserv/populate-readwrite.sh",
];

/// Every file of the root that names a radio partition by its path or its tag: a unit, a udev rule, a generator, a
/// script or a program that would find it to open or mount it.
fn radio_partition_names(tree: &Path) -> Result<Vec<String>, String> {
    let needles: Vec<String> = RADIO_PARTITIONS
        .iter()
        .flat_map(|p| [format!("by-partlabel/{p}"), format!("PARTLABEL={p}")])
        // a unit's own name says the path with systemd's escape
        .chain(
            RADIO_PARTITIONS
                .iter()
                .map(|p| format!("by\\x2dpartlabel-{p}")),
        )
        .collect();
    let mut all = Vec::new();
    files(tree, &mut all)?;
    all.sort();
    let mut found = Vec::new();
    for path in all {
        if !path.symlink_metadata().map_err(|e| at(&path, e))?.is_file() {
            continue;
        }
        let shown = path.strip_prefix(tree).unwrap_or(&path);
        if NAMES_A_RADIO_PARTITION
            .iter()
            .any(|a| shown == Path::new(a))
        {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| at(&path, e))?;
        if let Some(word) = needles
            .iter()
            .find(|n| bytes.windows(n.len()).any(|w| w == n.as_bytes()))
        {
            found.push(format!("{} names {word}", shown.display()));
        }
        // a udev rule says a partition's label by ENV{PARTNAME}; but for our own, which locks them
        let rule = shown.extension().is_some_and(|e| e == "rules");
        if rule && shown != Path::new(MODEM_LOCKS[4]) {
            if let Some(p) = String::from_utf8_lossy(&bytes)
                .lines()
                .filter(|l| l.contains("PARTNAME") && !l.trim_start().starts_with('#'))
                .find_map(|l| RADIO_PARTITIONS.iter().find(|p| l.contains(**p)))
            {
                found.push(format!("{} names PARTNAME {p}", shown.display()));
            }
        }
    }

    Ok(found)
}

/// Every way the root at `tree` would touch the storage, one line each.
fn findings(tree: &Path, list: &str) -> Result<Vec<String>, String> {
    let mut found = fstab_lines(&read_text(&tree.join("etc/fstab"))?);
    found.extend(units(tree)?);
    found.extend(generator(tree)?);
    found.extend(read_only(tree)?);
    found.extend(packages(list)?);
    found.extend(modem_locks(tree, list)?);
    found.extend(radio_partition_names(tree)?);
    found.extend(blacklisted(tree)?);
    found.extend(writes_boot_word(tree)?);
    Ok(found)
}

pub(crate) fn holds(tree: &Path, list: &Path) -> Result<(), String> {
    let found = findings(tree, &read_text(list)?)?;
    if !found.is_empty() {
        return Err(found.join("\n"));
    }
    println!("the root touches no storage: no device line, no unit for a disk, no path to a radio partition but a masked unit's, the GPT generator masked, no disk tools, {PMIC_WATCHDOG} blacklisted, no {WRITES_BOOT}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // both read out of the kept root bf2c0587b745 with `debugfs -R 'cat PATH'`, 2026-12-23; of the unit, from [Unit] on
    const FSTAB: &str = include_str!("../tests/fixtures/fstab.cap");
    const HUGEPAGES: &str = include_str!("../tests/fixtures/dev-hugepages.mount.cap");
    /// Lines of osfact's `packages` of the same root.
    const PACKAGES: &str = "date 20261218T000000Z\npackage adduser 3.152\npackage apt 3.0.4\n";

    fn put(tree: &Path, path: &str, text: &str) {
        let path = tree.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    const NO_STORAGE: &str = include_str!("../../../parts/no-storage.toml");

    /// A root that touches nothing, at the paths the packed root has these files.
    fn clean(name: &str) -> PathBuf {
        let tree =
            std::env::temp_dir().join(format!("surya-storage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        put(&tree, "etc/fstab", FSTAB);
        put(
            &tree,
            "usr/lib/systemd/system/dev-hugepages.mount",
            HUGEPAGES,
        );
        put(&tree, GPT_GENERATOR, "");
        let watchdog = "etc/modprobe.d/surya-no-pmic-watchdog.conf";
        let kernel = include_str!("../../../parts/kernel.toml");
        put(&tree, watchdog, &crate::placed(kernel, watchdog));
        put(
            &tree,
            READ_ONLY_RULE,
            &crate::placed(NO_STORAGE, READ_ONLY_RULE),
        );
        put(&tree, "usr/sbin/blockdev", "");
        tree
    }

    #[test]
    fn a_root_that_leaves_block_devices_writable_is_said() {
        let tree = clean("writable");
        std::fs::remove_file(tree.join("usr/sbin/blockdev")).unwrap();
        assert!(findings(&tree, PACKAGES).unwrap()[0].contains("no blockdev"));
        // the rule commented out is no rule
        put(&tree, "usr/sbin/blockdev", "");
        put(&tree, READ_ONLY_RULE, &format!("# {SET_READ_ONLY}\n"));
        assert!(findings(&tree, PACKAGES).unwrap()[0].contains("does not set"));
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn a_root_from_memory_has_no_finding() {
        let tree = clean("clean");
        // a unit masked, and a mount of a virtual file system, are not a disk's
        std::fs::create_dir_all(tree.join("etc/systemd/system")).unwrap();
        std::os::unix::fs::symlink("/dev/null", tree.join("etc/systemd/system/x.swap")).unwrap();
        assert_eq!(findings(&tree, PACKAGES), Ok(vec![]));
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn a_device_line_a_disk_unit_and_a_swap_are_each_said() {
        let tree = clean("disk");
        put(
            &tree,
            "etc/fstab",
            &format!(
                "{FSTAB}PARTLABEL=userdata /data ext4 defaults 0 2\n/swapfile none swap sw 0 0\n"
            ),
        );
        put(
            &tree,
            "etc/systemd/system/persist.mount",
            "[Mount]\nWhat=/dev/disk/by-partlabel/persist\nWhere=/persist\n",
        );
        put(
            &tree,
            "usr/lib/systemd/system/dev-hugepages.mount.d/x.conf",
            "[Mount]\nWhat=UUID=abc\n",
        );
        put(
            &tree,
            "usr/lib/systemd/system/dev-zram0.swap",
            "[Swap]\nWhat=/dev/zram0\n",
        );
        put(
            &tree,
            "etc/systemd/system/spaced.mount",
            "[Mount]\nWhat = /dev/sda1\n",
        );
        put(
            &tree,
            "etc/systemd/system/mount.d/all.conf",
            "[Mount]\nWhat=LABEL=all\n",
        );
        std::os::unix::fs::symlink(
            "/etc/systemd/system/persist.mount",
            tree.join("etc/systemd/system/alias.mount"),
        )
        .unwrap();
        let found = findings(&tree, PACKAGES).unwrap();
        for word in [
            "PARTLABEL=userdata",
            "/swapfile",
            "persist.mount: it mounts /dev/disk/by-partlabel/persist",
            "alias.mount: it mounts",
            "x.conf: it mounts UUID=abc",
            "dev-zram0.swap: a swap unit",
            "spaced.mount: it mounts /dev/sda1",
            "all.conf: it mounts LABEL=all",
        ] {
            assert!(found.iter().any(|f| f.contains(word)), "{word}: {found:?}");
        }
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn an_unmasked_generator_a_disk_package_a_missing_blacklist_and_the_word_are_each_said() {
        let tree = clean("rest");
        put(&tree, GPT_GENERATOR, "#!/bin/sh\n");
        std::fs::remove_file(tree.join("etc/modprobe.d/surya-no-pmic-watchdog.conf")).unwrap();
        put(&tree, "usr/share/x", "linux mobile.model=surya\n");
        let found = findings(&tree, &format!("{PACKAGES}package udisks2 2.10\n")).unwrap();
        assert_eq!(found.len(), 4, "{found:?}");
        assert!(
            findings(&tree, "date x\n").is_err(),
            "an empty list is no answer"
        );
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn the_part_places_the_mask_and_the_composition_takes_it() {
        let part: toml::Value = toml::from_str(NO_STORAGE).expect("parts/no-storage.toml");
        assert_eq!(part["file"][0]["path"].as_str(), Some(GPT_GENERATOR));
        assert_eq!(part["file"][0]["content"].as_str(), Some(""));
        let device = crate::reach::manifest();
        let parts = device["composition"][0]["part"].as_array().unwrap();
        assert!(parts
            .iter()
            .any(|p| p["name"].as_str() == Some("no-storage")));
    }

    /// A clean root with the modem's two servers, each lock in place; the list of its packages.
    fn with_modem(name: &str) -> (PathBuf, String) {
        let tree = clean(name);
        for path in MODEM_LOCKS {
            put(&tree, path, &crate::placed(MODEM_PART, path));
        }

        for path in MODEM_MASKED {
            std::os::unix::fs::symlink("/dev/null", tree.join(path)).unwrap();
        }
        (
            tree,
            format!("{PACKAGES}package rmtfs 1.3-1\npackage tqftpserv 1.3-1\n"),
        )
    }

    #[test]
    fn the_modems_servers_are_let_in_only_with_every_lock() {
        let (tree, list) = with_modem("modem");
        assert_eq!(findings(&tree, &list), Ok(vec![]));
        // Debian's own unit would do, but no upgrade may be what decides it
        put(
            &tree,
            "etc/systemd/system/rmtfs.service",
            "[Service]\nExecStart=/usr/bin/rmtfs -P -s\n",
        );
        put(
            &tree,
            "usr/lib/systemd/system/rmtfs.service.d/x.conf",
            "[Service]\nExecStart=\n",
        );
        std::fs::remove_file(tree.join("usr/libexec/surya-storage-read-only")).unwrap();
        std::fs::remove_file(tree.join(MODEM_MASKED[0])).unwrap();
        // a unit that is there and no link to /dev/null masks nothing
        std::fs::remove_file(tree.join(MODEM_MASKED[1])).unwrap();
        put(&tree, MODEM_MASKED[1], "[Service]\n");
        let found = findings(&tree, &list).unwrap();
        for word in [
            "etc/systemd/system/rmtfs.service is not as parts/wifi.toml places it",
            "x.conf: a drop-in of rmtfs.service",
            "usr/libexec/surya-storage-read-only is not",
            "tqftpserv-populate-readwrite.service is not masked",
            "rmtfs-dir.service is not masked",
        ] {
            assert!(found.iter().any(|f| f.contains(word)), "{word}: {found:?}");
        }
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn our_rmtfs_unit_writes_nothing_and_waits_for_the_read_only_devices() {
        let unit = crate::placed(MODEM_PART, MODEM_LOCKS[0]);
        let line = |key: &str| {
            unit.lines()
                .find_map(|l| l.strip_prefix(key))
                .unwrap_or_else(|| panic!("no {key}"))
        };
        assert!(line("ExecStart=").split_whitespace().any(|w| w == "-r"));
        assert_eq!(line("Requires="), "surya-storage-read-only.service");
        assert!(line("After=")
            .split_whitespace()
            .any(|w| w == "surya-storage-read-only.service"));
        // a lock skipped by a condition still satisfies Requires= (systemd.unit(5)): it has none
        assert!(!crate::placed(MODEM_PART, MODEM_LOCKS[2])
            .lines()
            .any(|l| l.starts_with("Condition") || l.starts_with("Assert")));
    }

    #[test]
    fn a_file_that_names_a_radio_partition_is_said_but_for_the_masked_units() {
        let (tree, list) = with_modem("names");
        // Debian's tqftpserv 1.3-1's own line (its populate-readwrite.sh), at its own path: the unit is masked
        put(
            &tree,
            "usr/libexec/tqftpserv/populate-readwrite.sh",
            "PERSIST_DEV=\"/dev/disk/by-partlabel/persist\"\n",
        );
        assert_eq!(findings(&tree, &list), Ok(vec![]));
        put(
            &tree,
            "usr/lib/udev/rules.d/90-x.rules",
            "ACTION==\"add\", RUN+=\"/bin/mount -o ro /dev/disk/by-partlabel/modemst2 /mnt\"\n",
        );
        put(
            &tree,
            "usr/lib/systemd/system/y.service",
            "[Unit]\nRequires=dev-disk-by\\x2dpartlabel-persist.device\n",
        );
        put(&tree, "usr/libexec/z", "mount PARTLABEL=fsg /mnt\n");
        put(
            &tree,
            "etc/udev/rules.d/99-w.rules",
            "ENV{PARTNAME}==\"fsc\", RUN+=\"/bin/mount $devnode /mnt\"\n",
        );
        let found = findings(&tree, &list).unwrap();
        assert_eq!(found.len(), 4, "{found:?}");
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn a_tool_that_sends_past_the_read_only_flag_is_said() {
        let tree = clean("scsi");
        let found = findings(&tree, &format!("{PACKAGES}package sg3-utils 1.48\n")).unwrap();
        assert_eq!(found, ["the package sg3-utils is installed"]);
        std::fs::remove_dir_all(tree).unwrap();
    }
}
