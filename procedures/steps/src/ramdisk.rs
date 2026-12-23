//! What the small image's ramdisk holds, as text: the module list the init loads and the archive's spec. Decisions
//! only; the files are made by lab-tools (`lpoco bringup`) in small_image.rs.

/// The released tools in the ramdisk's /bin, by the names they are run by.
pub const PETTER: &str = "lpoco-lease-petter";
pub const RESTART2: &str = "restart2";

/// The mark of an image that cannot restart itself, so it is never started on the phone: the petter lies in it, and
/// `lpoco bringup initramfs init` has no line that starts it yet.
pub const NOT_STARTABLE: &str = "-petter-not-started";

/// The image's name: the declared one, marked while its init starts no petter.
pub fn image_name(declared: &str) -> String {
    format!("{declared}{NOT_STARTABLE}")
}

/// Whether an image's file name says that it cannot restart itself.
pub fn cannot_be_started(name: &str) -> bool {
    name.contains(NOT_STARTABLE)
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
/// it: `busybox`, `init`, `udhcpd.conf`, `image-name`, `modules.list`, `lpoco-lease-petter` and the modules.
pub fn spec(modules: &[Module]) -> String {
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
            // in the image, but no line of the generated init starts the petter yet
            "file /bin/lpoco-lease-petter lpoco-lease-petter 755 0 0",
            "file /bin/restart2 restart2 755 0 0",
        ]
        .map(String::from),
    );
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
        let spec = spec(&Module::list(WORDS).unwrap());
        assert!(spec.contains("file /lib/modules/qcom-wdt.ko.zst qcom-wdt.ko.zst 644 0 0\n"));
        assert!(spec.contains("dir /lib/modules 755 0 0\n"));
        // the kernel drops an entry whose folder comes after it
        let at = |s: &str| spec.find(s).unwrap();
        assert!(at("dir /lib/modules ") < at("file /lib/modules/"));
        assert!(!spec.contains("sd"), "{spec}");
    }

    #[test]
    fn an_image_whose_init_does_not_start_the_petter_says_so_in_its_name() {
        assert_eq!(image_name("surya-small"), "surya-small-petter-not-started");
        assert!(cannot_be_started("boot-surya-small-petter-not-started.img"));
        assert!(!cannot_be_started("boot-surya-small.img"));
    }

    #[test]
    fn the_petter_is_in_the_archive_as_a_program() {
        let spec = spec(&Module::list(WORDS).unwrap());
        assert!(spec.contains("file /bin/lpoco-lease-petter lpoco-lease-petter 755 0 0\n"));
        assert!(spec.contains("file /bin/restart2 restart2 755 0 0\n"));
    }
}
