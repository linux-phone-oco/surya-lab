//! What the small image's ramdisk holds, as text: the module list the init loads and the archive's spec. Decisions
//! only; the files are made by lab-tools (`lpoco bringup`) in small_image.rs.

use crate::cpio::file;
use crate::keep::sha256_hex;

/// The released tools in the ramdisk's /bin, by the names they are run by.
pub const PETTER: &str = "lpoco-lease-petter";
pub const RESTART2: &str = "restart2";
/// lab-tools' root finder, in the ramdisk of the image that shows the way to fastboot (procedures/way-to-fastboot.md).
pub const FINDER: &str = "lpoco-root-finder";

/// The mark of an image that cannot restart itself, so it is never started on the phone: the petter lies in it, and
/// its init has no line that starts it (`[[boot.start]]`, lpoco 0.63).
pub const NOT_STARTABLE: &str = "-petter-not-started";

/// The image's name: the declared one, marked while its init starts no petter.
pub fn image_name(declared: &str, starts_the_petter: bool) -> String {
    if starts_the_petter {
        declared.into()
    } else {
        format!("{declared}{NOT_STARTABLE}")
    }
}

/// Whether an image's file name says that it cannot restart itself.
pub fn cannot_be_started(name: &str) -> bool {
    name.contains(NOT_STARTABLE)
}

/// The petter's line, from the one set of values the start program holds the image to
/// (`[procedures.surya-start-from-memory]`).
pub fn petter_line(device: &toml::Value) -> Result<Vec<String>, String> {
    let values = &device["procedures"]["surya-start-from-memory"];
    let value = |key: &str| {
        values
            .get(key)
            .and_then(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or_else(|| v.as_integer().map(|n| n.to_string()))
            })
            .ok_or_else(|| format!("device.toml says no {key} for the petter's line"))
    };
    let mut line = vec![format!("/bin/{PETTER}")];
    for (option, key) in [
        ("--window", "window"),
        ("--hard-limit", "hard_limit"),
        ("--lease-ahead", "lease_ahead"),
        ("--lease", "lease"),
        ("--watchdog", "watchdog"),
        ("--watchdog-driver", "watchdog_driver"),
    ] {
        line.push(option.into());
        line.push(value(key)?);
    }
    Ok(line)
}

/// Whether device.toml's `[[boot.start]]` starts the petter. An entry that runs it otherwise than the one set of
/// values says, not after the watchdog's module, or without the restart when it ends, is refused.
pub fn declares_the_start(device: &toml::Value) -> Result<bool, String> {
    let program = format!("/bin/{PETTER}");
    let entries = device
        .get("boot")
        .and_then(|b| b.get("start"))
        .and_then(|s| s.as_array());
    let words = |entry: &toml::Value| -> Vec<String> {
        entry
            .get("run")
            .and_then(|r| r.as_array())
            .into_iter()
            .flatten()
            .filter_map(|w| w.as_str().map(str::to_string))
            .collect()
    };
    let Some(entry) = entries
        .into_iter()
        .flatten()
        .find(|e| words(e).first() == Some(&program))
    else {
        return Ok(false);
    };
    let line = petter_line(device)?;
    let said = |key: &str| entry.get(key).and_then(|v| v.as_str());
    if words(entry) != line {
        return Err(format!(
            "[[boot.start]] runs the petter as {:?}, device.toml's values make {line:?}",
            words(entry)
        ));
    }
    if said("after") != Some("qcom-wdt") || said("on_exit") != Some("restart") {
        return Err(
            "the petter's [[boot.start]] is after = \"qcom-wdt\", on_exit = \"restart\"".into(),
        );
    }
    Ok(true)
}

/// The second image's petter line as device.toml makes it: the start's one line with the second image's own hard
/// limit (`[procedures.surya-pack-small-image] root_hard_limit`; the root is held for an hour, the small image's
/// start is not), told where the root will be mounted.
pub fn second_line(device: &toml::Value, mount: &str) -> Result<Vec<String>, String> {
    let limit = device
        .get("procedures")
        .and_then(|p| p.get("surya-pack-small-image"))
        .and_then(|p| p.get("root_hard_limit"))
        .and_then(toml::Value::as_integer)
        .ok_or("device.toml says no root_hard_limit for the second image's petter")?;
    let mut line = petter_line(device)?;
    let at = line
        .iter()
        .position(|w| w == "--hard-limit")
        .ok_or("the petter's line has no --hard-limit")?;
    line[at + 1] = limit.to_string();
    Ok(root_line(&line, mount))
}

/// A petter line told where the pushed root will be mounted (lab-tools lease-petter/README.md `--root`: it enters it
/// once something is mounted there and reads the lease there too).
pub fn root_line(line: &[String], mount: &str) -> Vec<String> {
    let mut with = line.to_vec();
    with.extend(["--root".to_string(), mount.to_string()]);
    with
}

/// What an init with a hand-over holds (lab-tools bringup/src/handover.rs: the folder its shell's `switch_root` asks in).
pub const HANDOVER: &str = "/run/handover";

/// Whether the second image's init hands over to the pushed root (`root_hand_over`): the lab host's lpoco knows the
/// key then, and device.toml itself never holds it.
pub fn hands_over(device: &toml::Value) -> bool {
    device
        .get("procedures")
        .and_then(|p| p.get("surya-pack-small-image"))
        .and_then(|p| p.get("root_hand_over"))
        .and_then(|v| v.as_str())
        == Some("yes")
}

/// device.toml as the second image's init is made from it: the petter's `[[boot.start]]` entry runs
/// [`root_line`], everything else as declared. One list in device.toml starts every program it names, so the second
/// line cannot stand in it beside the first.
pub fn device_for_the_root(device: &toml::Value, mount: &str) -> Result<toml::Value, String> {
    let line = second_line(device, mount)?;
    let program = format!("/bin/{PETTER}");
    let mut changed = device.clone();
    let entry = changed
        .get_mut("boot")
        .and_then(|b| b.get_mut("start"))
        .and_then(|s| s.as_array_mut())
        .into_iter()
        .flatten()
        .find(|e| {
            e.get("run")
                .and_then(|r| r.as_array())
                .and_then(|r| r.first())
                .and_then(|w| w.as_str())
                == Some(program.as_str())
        })
        .and_then(|e| e.as_table_mut())
        .ok_or("device.toml's [[boot.start]] starts no petter")?;
    entry.insert(
        "run".into(),
        toml::Value::Array(line.into_iter().map(toml::Value::String).collect()),
    );
    // the key only where the lpoco that reads it is installed: an older one refuses the whole file
    if hands_over(device) {
        changed
            .get_mut("boot")
            .and_then(|b| b.as_table_mut())
            .ok_or("device.toml has no [boot]")?
            .insert("hand_over".into(), true.into());
    }
    Ok(changed)
}

/// The finder's line in the image that shows the way to fastboot: `[procedures.surya-way-to-fastboot]`.
pub fn finder_line(device: &toml::Value) -> Result<Vec<String>, String> {
    let values = &device["procedures"]["surya-way-to-fastboot"];
    let value = |key: &str| {
        values
            .get(key)
            .and_then(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or_else(|| v.as_integer().map(|n| n.to_string()))
            })
            .ok_or_else(|| format!("device.toml says no {key} for the finder's line"))
    };
    let mut line = vec![format!("/bin/{FINDER}")];
    for (option, key) in [
        ("--partition", "partition"),
        ("--label", "label"),
        ("--port", "port"),
        ("--listen-for", "listen_for"),
    ] {
        line.push(option.into());
        line.push(value(key)?);
    }
    line.extend([
        "--restart".into(),
        format!("/bin/{RESTART2}"),
        "--word".into(),
        value("word")?,
    ]);
    Ok(line)
}

/// device.toml as that image's init is made from it: every `[[boot.start]]` entry as declared, and one more that
/// runs the finder, started when the modules are in.
pub fn device_for_the_way_to_fastboot(device: &toml::Value) -> Result<toml::Value, String> {
    let line = finder_line(device)?;
    let mut changed = device.clone();
    let entries = changed
        .get_mut("boot")
        .and_then(|b| b.get_mut("start"))
        .and_then(|s| s.as_array_mut())
        .ok_or("device.toml has no [[boot.start]]")?;
    let mut entry = toml::map::Map::new();
    entry.insert(
        "run".into(),
        toml::Value::Array(line.into_iter().map(toml::Value::String).collect()),
    );
    // it restarts the phone itself; where it does not, the petter's window still ends the boot
    entry.insert("on_exit".into(), "nothing".into());
    entries.push(entry.into());
    Ok(changed)
}

/// The packed ramdisk holds what its name says: the released tools by their sha256, and the init that starts the
/// petter by exactly that line and restarts when it ends, or an init that says nothing of it. Its init hands over to a
/// root when `hands_over`, and speaks of no hand-over otherwise. It starts the finder by `finder`'s line, or says
/// nothing of one.
pub fn holds_what_its_name_says(
    archive: &[u8],
    line: &[String],
    starts_the_petter: bool,
    hands_over: bool,
    tools: &[(&str, &str)],
    finder: Option<&[String]>,
) -> Result<(), String> {
    for &(name, sha256) in tools {
        let held = file(archive, &format!("bin/{name}"))?
            .ok_or_else(|| format!("the ramdisk holds no /bin/{name}"))?;
        if sha256_hex(held) != sha256 {
            return Err(format!(
                "/bin/{name} in the ramdisk has not the sha256 device.toml declares"
            ));
        }
    }
    let init = file(archive, "init")?.ok_or("the ramdisk holds no /init")?;
    let init = String::from_utf8_lossy(init);
    match finder {
        Some(finder) if !init.contains(&format!("{} &", finder.join(" "))) => {
            return Err(format!(
                "the packed /init does not start the finder by {finder:?}"
            ))
        }
        None if init.contains(FINDER) => {
            return Err("the packed /init speaks of the finder, though it is to hold none".into())
        }
        _ => {}
    }
    if init.contains(HANDOVER) != hands_over {
        return Err(match hands_over {
            true => "the packed /init has no hand-over, though its root is to be entered".into(),
            false => "the packed /init has a hand-over, though it enters no root".into(),
        });
    }
    // with a hand-over the restart's own line holds the kernel log and the sysrq trigger open from before, so it works
    // in the root too, and the program is started without them
    let run = match hands_over {
        true => format!("{} 8>&- 9>&-; ", line.join(" ")),
        false => format!("( {}; ", line.join(" ")),
    };
    let whole = [
        format!(" runs /bin/{PETTER}\n"),
        run,
        "ended ($?): self-reboot now".into(),
    ];
    match starts_the_petter {
        true => whole.iter().try_for_each(|part| {
            init.contains(part.as_str()).then_some(()).ok_or_else(|| {
                format!("the packed /init lacks {part:?}: its petter is not started as declared")
            })
        }),
        false if init.contains(PETTER) => {
            Err("the packed /init speaks of the petter, though none is declared to start".into())
        }
        false => Ok(()),
    }
}

/// A module of the kernel's `modules.tgz`, by its path under `kernel/`, without the `.ko.zst`.
#[derive(Debug, Clone, PartialEq)]
pub struct Module(String);

impl Module {
    /// The declared words in their order; the order is the order of loading.
    pub fn list(words: &str) -> Result<Vec<Module>, String> {
        let modules = words
            .split_whitespace()
            .map(|w| {
                let plain = !w.starts_with('/') && !w.contains("..") && !w.ends_with('/');
                plain
                    .then(|| Module(w.to_string()))
                    .ok_or_else(|| format!("{w:?} is not a module's path under kernel/"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        match modules.first() {
            Some(first) if first.file() == "qcom-wdt.ko.zst" => Ok(modules),
            _ => Err("the watchdog's module (qcom-wdt) is loaded first: until then nothing watches the start".into()),
        }
    }

    /// The file name, as it lies in the ramdisk: still compressed, the ramdisk's insmod reads `.zst`.
    pub fn file(&self) -> String {
        let name = self.0.rsplit('/').next().unwrap_or(&self.0);
        format!("{name}.ko.zst")
    }

    /// The member of `modules.tgz`.
    pub fn member(&self, release: &str) -> String {
        format!("lib/modules/{release}/kernel/{}.ko.zst", self.0)
    }
}

/// `/modules.list`: what the init insmods, one line each, in order.
pub fn modules_list(modules: &[Module]) -> String {
    modules
        .iter()
        .map(|m| format!("/lib/modules/{}\n", m.file()))
        .collect()
}

const FOLDERS: [&str; 16] = [
    "bin",
    "sbin",
    "etc",
    "dev",
    "proc",
    "sys",
    "tmp",
    "run",
    "usr",
    "usr/bin",
    "usr/sbin",
    "var",
    "var/lib",
    // udhcpd writes its leases here
    "var/lib/misc",
    "lib",
    "lib/modules",
];

/// The archive's spec in gen_init_cpio's words, for `lpoco bringup initramfs build`. The files it names lie beside
/// it: `busybox`, `init`, `udhcpd.conf`, `image-name`, `modules.list`, `lpoco-lease-petter`, `restart2`, the modules
/// and, where `finder`, `root-finder`.
pub fn spec(modules: &[Module], finder: bool) -> String {
    let mut lines: Vec<String> = FOLDERS
        .iter()
        .map(|d| format!("dir /{d} 755 0 0"))
        .collect();
    lines.extend(
        [
            "nod /dev/console 600 0 0 c 5 1",
            "nod /dev/null 666 0 0 c 1 3",
            "file /bin/busybox busybox 755 0 0",
            "slink /bin/sh busybox 777 0 0",
            "file /init init 755 0 0",
            "file /etc/udhcpd.conf udhcpd.conf 644 0 0",
            "file /etc/image-name image-name 644 0 0",
            "file /modules.list modules.list 644 0 0",
            // the init starts the petter where device.toml's [[boot.start]] says so
            "file /bin/lpoco-lease-petter lpoco-lease-petter 755 0 0",
            "file /bin/restart2 restart2 755 0 0",
        ]
        .map(String::from),
    );
    if finder {
        lines.push(format!("file /bin/{FINDER} {FINDER} 755 0 0"));
    }
    lines.extend(modules.iter().map(|m| {
        let file = m.file();
        format!("file /lib/modules/{file} {file} 644 0 0")
    }));
    lines.into_iter().map(|l| l + "\n").collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // the paths as `tar tzf modules.tgz` lists them for the kernel of research surya-kernel-topics-built
    const WORDS: &str = "drivers/watchdog/qcom-wdt drivers/usb/gadget/libcomposite";

    #[test]
    fn the_watchdog_is_loaded_first_or_nothing_is_packed() {
        let modules = Module::list(WORDS).unwrap();
        assert_eq!(
            modules_list(&modules),
            "/lib/modules/qcom-wdt.ko.zst\n/lib/modules/libcomposite.ko.zst\n"
        );
        assert_eq!(
            modules[0].member("7.1.0-sm7150-calls+"),
            "lib/modules/7.1.0-sm7150-calls+/kernel/drivers/watchdog/qcom-wdt.ko.zst"
        );
        let e = Module::list("drivers/usb/gadget/libcomposite drivers/watchdog/qcom-wdt");
        assert!(e.unwrap_err().contains("loaded first"));
        assert!(Module::list("").is_err());
        assert!(Module::list("drivers/watchdog/qcom-wdt ../etc/x").is_err());
    }

    #[test]
    fn the_spec_holds_each_module_and_nothing_of_the_storage() {
        let spec = spec(&Module::list(WORDS).unwrap(), false);
        assert!(spec.contains("file /lib/modules/qcom-wdt.ko.zst qcom-wdt.ko.zst 644 0 0\n"));
        assert!(spec.contains("dir /lib/modules 755 0 0\n"));
        // the kernel drops an entry whose folder comes after it
        let at = |s: &str| spec.find(s).unwrap();
        assert!(at("dir /lib/modules ") < at("file /lib/modules/"));
        assert!(!spec.contains("sd"), "{spec}");
    }

    #[test]
    fn an_image_whose_init_does_not_start_the_petter_says_so_in_its_name() {
        assert_eq!(
            image_name("surya-small", false),
            "surya-small-petter-not-started"
        );
        assert_eq!(image_name("surya-small", true), "surya-small");
        assert!(cannot_be_started("boot-surya-small-petter-not-started.img"));
        assert!(!cannot_be_started("boot-surya-small.img"));
    }

    fn device(start: &str) -> toml::Value {
        let text = format!(
            "[procedures.surya-start-from-memory]\nwindow = 180\nhard_limit = 900\nlease_ahead = 120\n\
             lease = \"/run/surya/lease\"\nwatchdog = \"/dev/watchdog0\"\nwatchdog_driver = \"qcom_wdt\"\n{start}"
        );
        toml::from_str(&text).unwrap()
    }

    // the table as orchestration gave it for surya (docs item init-starts-a-program; lpoco 0.63)
    const START: &str = r#"
[[boot.start]]
after = "qcom-wdt"
run = ["/bin/lpoco-lease-petter", "--window", "180", "--hard-limit", "900", "--lease-ahead", "120", "--lease", "/run/surya/lease", "--watchdog", "/dev/watchdog0", "--watchdog-driver", "qcom_wdt"]
on_exit = "restart"
"#;

    #[test]
    fn the_start_is_declared_only_by_the_one_set_of_values() {
        assert_eq!(declares_the_start(&device("")), Ok(false));
        assert_eq!(declares_the_start(&device(START)), Ok(true));
        for wrong in [
            START.replace("\"180\"", "\"200\""),
            START.replace(
                "\"--watchdog-driver\", \"qcom_wdt\"",
                "\"--watchdog-driver\", \"qcom-wdt\"",
            ),
            START.replace("after = \"qcom-wdt\"\n", ""),
            START.replace("\"restart\"", "\"nothing\""),
        ] {
            assert!(declares_the_start(&device(&wrong)).is_err(), "{wrong}");
        }
    }

    /// The init lab-tools' own generator writes for this entry, captured: research surya-petter-started.
    const INIT: &str = include_str!(
        "../../../research/surya-bare-root-first-boot/2026-12-23-petter-started/init-as-packed.txt"
    );
    /// The second image's /init as it was packed with the hand-over.
    const HANDING_INIT: &str = include_str!(
        "../../../research/surya-bare-root-first-boot/2026-12-23-hand-over-init/init-as-packed.txt"
    );
    const UNSTARTED_INIT: &str = "#!/bin/busybox sh\nsay \"ready\"\n";

    fn archive(init: &str, petter: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, data) in [
            ("init", init.as_bytes()),
            ("bin/lpoco-lease-petter", petter.as_bytes()),
            ("bin/restart2", b"restart2".as_slice()),
        ] {
            let header = format!(
                "070701{}{:08x}{}{:08x}{}",
                "00000000".repeat(5),
                0,
                "",
                0,
                ""
            );
            // newc: 13 fields of 8 hex digits after the magic; the file's size is the 7th, the name's the 12th
            let mut fields = [0usize; 13];
            fields[6] = data.len();
            fields[11] = name.len() + 1;
            let mut entry = String::from(&header[..6]);
            for field in fields {
                entry.push_str(&format!("{field:08x}"));
            }
            let mut bytes = entry.into_bytes();
            bytes.extend(name.as_bytes());
            bytes.push(0);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            bytes.extend(data);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            out.extend(bytes);
        }
        out
    }

    /// `device(START)` with the second image's table as given.
    fn with_the_second(table: &str) -> toml::Value {
        let mut file = device(START);
        let table = toml::from_str(table).unwrap();
        file["procedures"]
            .as_table_mut()
            .unwrap()
            .insert("surya-pack-small-image".into(), table);
        file
    }

    #[test]
    fn the_second_images_init_is_told_where_the_root_is_and_nothing_else_changes() {
        let declared = with_the_second("root_hard_limit = 4500");
        let changed = device_for_the_root(&declared, "/mm").unwrap();
        let run: Vec<&str> = changed["boot"]["start"][0]["run"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|w| w.as_str())
            .collect();
        let mut start = petter_line(&declared).unwrap();
        assert_eq!(start[3..5], ["--hard-limit", "900"]);
        start[4] = "4500".into();
        assert_eq!(run, root_line(&start, "/mm"));
        assert_eq!(&run[run.len() - 2..], ["--root", "/mm"]);
        assert!(device_for_the_root(&device(START), "/mm")
            .unwrap_err()
            .contains("root_hard_limit"));
        assert_eq!(changed["procedures"], declared["procedures"]);
        // the init hands over only where it is said that the installed lpoco knows the key
        assert!(changed["boot"].get("hand_over").is_none());
        let released = with_the_second("root_hand_over = \"yes\"\nroot_hard_limit = 4500");
        let changed = device_for_the_root(&released, "/mm").unwrap();
        assert_eq!(changed["boot"]["hand_over"].as_bool(), Some(true));
        assert!(device_for_the_root(&device(""), "/mm").is_err());
    }

    /// The key that hands over is in what the second image's init is made from, and nowhere in device.toml: the pinned
    /// reader would refuse it, and the kept small image's init is made from device.toml as it is.
    #[test]
    fn the_hand_over_is_in_the_second_images_declaration_alone() {
        let text = std::fs::read_to_string(crate::reach::base().join("device.toml")).unwrap();
        let file: toml::Value = toml::from_str(&text).unwrap();
        assert!(file["boot"].get("hand_over").is_none());
        let second = device_for_the_root(&file, "/mm").unwrap();
        assert_eq!(second["boot"]["hand_over"].as_bool(), Some(true));
    }

    #[test]
    fn this_bases_device_toml_starts_the_petter_by_the_one_set_of_values() {
        let text = std::fs::read_to_string(crate::reach::base().join("device.toml")).unwrap();
        let file: toml::Value = toml::from_str(&text).unwrap();
        assert_eq!(declares_the_start(&file), Ok(true));
    }

    #[test]
    fn an_image_is_startable_only_with_the_line_and_both_tools_in_it() {
        let line = petter_line(&device("")).unwrap();
        let (petter, restart2) = (sha256_hex(b"petter"), sha256_hex(b"restart2"));
        let tools = [(PETTER, petter.as_str()), (RESTART2, restart2.as_str())];
        let held = |init: &str, petter: &str, starts| {
            holds_what_its_name_says(&archive(init, petter), &line, starts, false, &tools, None)
        };
        // an init that hands over, as lpoco-bringup 0.65.0 made surya's second one (captured)
        let handing = |hands_over| {
            holds_what_its_name_says(
                &archive(HANDING_INIT, "petter"),
                &root_line(&line, "/mm"),
                true,
                hands_over,
                &tools,
                None,
            )
        };
        handing(true).unwrap();
        assert!(handing(false).unwrap_err().contains("enters no root"));
        assert!(holds_what_its_name_says(
            &archive(INIT, "petter"),
            &line,
            true,
            true,
            &tools,
            None
        )
        .unwrap_err()
        .contains("no hand-over"));
        held(INIT, "petter", true).unwrap();
        held(UNSTARTED_INIT, "petter", false).unwrap();
        assert!(held(UNSTARTED_INIT, "petter", true).is_err());
        assert!(held(INIT, "petter", false).is_err());
        assert!(held(INIT, "another", true).is_err());
        assert!(held(
            &INIT.replace("--window 180", "--window 1800"),
            "petter",
            true
        )
        .is_err());
    }

    #[test]
    fn the_petter_is_in_the_archive_as_a_program() {
        let modules = Module::list(WORDS).unwrap();
        let without = spec(&modules, false);
        assert!(without.contains("file /bin/lpoco-lease-petter lpoco-lease-petter 755 0 0\n"));
        assert!(without.contains("file /bin/restart2 restart2 755 0 0\n"));
        assert!(!without.contains(FINDER));
        assert!(spec(&modules, true)
            .contains("file /bin/lpoco-root-finder lpoco-root-finder 755 0 0\n"));
    }

    /// The image that shows the way to fastboot: its init as `lpoco bringup initramfs init` 0.65.6 wrote it from
    /// [`device_for_the_way_to_fastboot`] of this base's device.toml, captured (research surya-way-to-fastboot-image).
    const FINDING_INIT: &str = include_str!(
        "../../../research/surya-starts-from-boot/2026-12-24-way-to-fastboot/init-as-generated.txt"
    );

    #[test]
    fn the_image_that_shows_the_way_starts_the_petter_and_the_finder() {
        let file = crate::reach::manifest();
        let changed = device_for_the_way_to_fastboot(&file).unwrap();
        let start = |d: &toml::Value| d["boot"]["start"].as_array().unwrap().clone();
        let (before, after) = (start(&file), start(&changed));
        assert_eq!(after.len(), before.len() + 1);
        assert_eq!(after[..before.len()], before[..]);

        let line = petter_line(&file).unwrap();
        let finder = finder_line(&file).unwrap();
        let held = |init: &str, finder: Option<&[String]>| {
            holds_what_its_name_says(&archive(init, "petter"), &line, true, false, &[], finder)
        };
        held(FINDING_INIT, Some(&finder)).unwrap();
        assert!(held(FINDING_INIT, None)
            .unwrap_err()
            .contains("to hold none"));
        assert!(held(INIT, Some(&finder))
            .unwrap_err()
            .contains("does not start the finder"));
    }

    /// The finder's line is one the finder itself takes, and every way of it ends in the word for the bootloader.
    #[test]
    fn the_finders_line_ends_in_the_bootloader() {
        let line = finder_line(&crate::reach::manifest()).unwrap();
        let after = |option: &str| {
            let at = line.iter().position(|w| w == option).unwrap();
            line[at + 1].clone()
        };
        assert_eq!(after("--partition"), "userdata");
        assert_eq!(after("--restart"), "/bin/restart2");
        assert_eq!(after("--word"), "bootloader");
    }
}
