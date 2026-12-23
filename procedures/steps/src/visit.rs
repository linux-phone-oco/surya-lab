//! The steps of `procedures/read-off-before-the-wipe.rs`: one visit of the phone, what each step learns kept for
//! the next. Values of the device come from device.toml.

use crate::from_memory::{begins_with, choose, in_fastboot, verdict, Chosen, Verdict};
use crate::keep::{sha256_hex, Folder, Report};
use crate::reach::{run, Lab, Phone, Said};
use crate::read_off::{chip_serial, is_this_phone, missing, pieces, read_off, words, Places};
use lpoco_attended::{dev, proc, retry};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

/// What device.toml says of this visit; read at the top of main, where a dry run finds a missing key.
#[derive(Clone)]
pub struct Facts {
    codename: String,
    compatible: String,
    product: String,
    declared_serial: Option<String>,
    images_dir: String,
    image: String,
    image_sha256: String,
}

fn base() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Facts {
    pub fn from_device() -> Facts {
        let declared = std::fs::read_to_string(base().join("device.toml"))
            .ok()
            .and_then(|t| declared_serial(&t));
        Facts {
            codename: dev("device.codename").text(),
            compatible: proc("compatible").text(),
            product: proc("fastboot_product").text(),
            declared_serial: declared,
            images_dir: dev("images.dir").text(),
            image: dev("images.u-boot-huaxing.path").text(),
            image_sha256: dev("images.u-boot-huaxing.sha256").text(),
        }
    }
}

/// `[fastboot] serial` of a device.toml, when it says one.
fn declared_serial(manifest: &str) -> Option<String> {
    let table: toml::Table = manifest.parse().ok()?;
    Some(table.get("fastboot")?.get("serial")?.as_str()?.to_string())
}

fn places() -> Places {
    let list = |key: &str| words(&proc(key).text());
    Places {
        own_number: proc("own_number").text(),
        connections: list("connections"),
        host_keys: list("host_keys"),
        sensor_registry: list("sensor_registry"),
        health_reports: list("health_reports"),
        journal: list("journal"),
        crash_logs: list("crash_logs"),
        partitions: list("partitions"),
    }
}

/// What the run has learned so far. Empty in a dry run, which runs no step.
#[derive(Default)]
struct Learned {
    folder: Option<Folder>,
    chip: Option<u64>,
    /// none: not looked yet; some(false): the boot partition does not begin with the kept image, or was not read
    boot_is_the_image: Option<bool>,
    chosen: Option<Chosen>,
    boot_said: Option<String>,
    /// what is still only on the phone
    missing: Vec<String>,
    restarted: bool,
}

#[derive(Clone)]
pub struct Visit {
    facts: Rc<Facts>,
    places: Rc<Places>,
    learned: Rc<RefCell<Learned>>,
}

const NOT_READ_HERE: &str =
    "this run did not read the phone's boot partition: run the whole command, without --from";

impl Visit {
    pub fn new() -> Visit {
        Visit {
            facts: Rc::new(Facts::from_device()),
            places: Rc::new(places()),
            learned: Rc::default(),
        }
    }

    fn lab() -> Lab {
        Lab { base: base() }
    }

    /// Whether the start from memory is still to be walked: it is left out only once the boot partition was seen
    /// not to hold the kept image.
    pub fn may_start_from_memory(&self) -> bool {
        self.learned.borrow().boot_is_the_image != Some(false)
    }

    fn folder(&self) -> Result<Folder, String> {
        self.learned
            .borrow()
            .folder
            .clone()
            .ok_or_else(|| NOT_READ_HERE.to_string())
    }

    fn image_path(&self) -> Result<PathBuf, String> {
        let f = &self.facts;
        let kept = home()?
            .join(".local/share/devlab")
            .join(&f.codename)
            .join("way-back");
        [base().join(&f.images_dir), kept.clone()]
            .into_iter()
            .map(|d| d.join(&f.image))
            .find(|p| p.is_file())
            .ok_or_else(|| {
                format!(
                    "the kept image {} is neither in {} nor in {}",
                    f.image,
                    f.images_dir,
                    kept.display()
                )
            })
    }

    /// The kept image, its checksum the declared one.
    fn image(&self) -> Result<(PathBuf, Vec<u8>), String> {
        let path = self.image_path()?;
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let got = sha256_hex(&bytes);
        if got != self.facts.image_sha256 {
            return Err(format!(
                "{} has sha256 {got}, device.toml declares {}",
                path.display(),
                self.facts.image_sha256
            ));
        }
        Ok((path, bytes))
    }

    /// The lab machine has what the visit needs, before the phone is asked anything.
    pub fn lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            for program in ["lpoco", "fastboot", "timeout", "sh", "date"] {
                which(program)?;
            }
            v.image().map(|_| ())
        }
    }

    pub fn the_phone_answers_and_is_this_one(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let phone = Visit::lab();
            retry(12, 5, || is_this_phone(&phone, &v.facts.compatible))
        }
    }

    /// Read everything into a new folder, compare the boot partition with the kept image, write the report.
    pub fn read_everything(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let root = home()?
                .join(".local/share/devlab")
                .join(&v.facts.codename)
                .join("read-off");
            let folder = Folder::new_in(&root, &today()?)?;
            println!("  into {}", folder.path().display());
            let phone = Visit::lab();
            let mut report = read_off(&phone, &pieces(&v.places), &folder, |line| {
                println!("  {line}")
            })?;
            let (_, image) = v.image()?;
            let same = std::fs::read(folder.path().join("boot.img"))
                .map(|boot| begins_with(&boot, image.len(), &v.facts.image_sha256));
            report.notes.push(match &same {
                Ok(true) => format!(
                    "the boot partition begins with the kept image {} ({} bytes, sha256 equal)",
                    v.facts.image,
                    image.len()
                ),
                Ok(false) => format!(
                    "the boot partition does NOT begin with the kept image {}: nothing is started from memory",
                    v.facts.image
                ),
                Err(_) => "the boot partition was not read: nothing is started from memory".into(),
            });
            report.notes.push(panel_note(&folder));
            let missing = missing(&report);
            if !missing.is_empty() {
                report.notes.push(format!(
                    "NOT everything was read off: {}",
                    missing.join(", ")
                ));
            }
            let chip = chip_serial(&phone);
            folder.put("report.txt", report.text().as_bytes())?;
            println!("{}", indented(&report));

            let mut learned = v.learned.borrow_mut();
            learned.folder = Some(folder);
            learned.chip = chip;
            learned.boot_is_the_image = Some(same.unwrap_or(false));
            learned.missing = missing;
            Ok(())
        }
    }

    pub fn no_phone_is_in_fastboot_yet(&self) -> impl FnOnce() -> Result<(), String> {
        move || match fastboot_serials()?.as_slice() {
            [] => Ok(()),
            there => Err(format!(
                "already in fastboot: {} - unplug every other phone, then run again",
                there.join(", ")
            )),
        }
    }

    /// A clean restart into the bootloader (`mode-bootloader` of the pm6150 PON, linux-phone-oco/linux
    /// arch/arm64/boot/dts/qcom/pm6150.dtsi), which writes nothing on storage; not yet tried on this phone, so
    /// the person holds volume down as well.
    pub fn restart_into_the_bootloader(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            if v.learned.borrow().boot_is_the_image != Some(true) {
                return Err(NOT_READ_HERE.into());
            }
            let said = Visit::lab().root(
                "systemd-run --on-active=2 systemctl reboot --reboot-argument=bootloader >/dev/null && echo restarting\n",
            )?;
            if !said.ok {
                return Err(format!(
                    "the phone did not take the restart: {}",
                    said.err.trim()
                ));
            }
            v.learned.borrow_mut().restarted = true;

            println!("  the phone restarts: HOLD VOLUME DOWN until it shows FASTBOOT (waiting up to 5 minutes;");
            println!("  if it came back to the old system, hold volume down and power together until FASTBOOT)");
            retry(150, 2, || Ok::<_, String>(!fastboot_serials()?.is_empty()))
                .map_err(|e| format!("no phone came to fastboot: {e}"))
        }
    }

    pub fn read_the_phone_in_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let serials = fastboot_serials()?;
            let product = match serials.as_slice() {
                [one] => getvar(one, "product")?,
                _ => None,
            };
            let chip = v.learned.borrow().chip;
            let f = &v.facts;
            let chosen = choose(
                &serials,
                product.as_deref(),
                &f.product,
                f.declared_serial.as_deref(),
                chip,
            )?;
            println!("  fastboot serial: {}", chosen.serial);
            v.folder()?.append(
                "report.txt",
                &format!(
                    "fastboot serial: {} (product {}; {})\n",
                    chosen.serial,
                    f.product,
                    if chosen.differs_from_chip {
                        "NOT the chip's serial number in hex"
                    } else {
                        "the chip's serial number in hex"
                    }
                ),
            )?;
            if chosen.differs_from_chip {
                println!("  note: it is not the chip's serial number in hex, as was expected");
            }
            v.learned.borrow_mut().chosen = Some(chosen);
            Ok(())
        }
    }

    /// One `fastboot boot` of the kept image through `lpoco lab`, which reaches a phone only by the serial a
    /// manifest names: a copy of device.toml with the serial just read, kept beside what was read.
    pub fn start_the_kept_image_from_memory(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            if v.learned.borrow().boot_is_the_image != Some(true) {
                return Err(NOT_READ_HERE.into());
            }
            let serial = v
                .learned
                .borrow()
                .chosen
                .as_ref()
                .map(|c| c.serial.clone())
                .ok_or("the phone in fastboot was not read")?;
            if fastboot_serials()? != [serial.as_str()] {
                return Err("the phones in fastboot changed: nothing is started".into());
            }
            let (image, _) = v.image()?;
            let manifest = std::fs::read_to_string(base().join("device.toml"))
                .map_err(|e| format!("device.toml: {e}"))?;
            let folder = v.folder()?;
            folder.put(
                "device-with-serial.toml",
                with_serial(&manifest, &serial).as_bytes(),
            )?;
            let mut cmd = Command::new("timeout");
            cmd.args(["600", "lpoco", "lab", "fastboot", "boot", "now"])
                .arg(&image)
                .arg("--device")
                .arg(folder.path().join("device-with-serial.toml"))
                .current_dir(base());
            let said = run(cmd, "")?;
            let printed = printed(&said);
            folder.put("fastboot-boot.txt", printed.as_bytes())?;
            println!("{printed}");
            if !said.ok {
                return Err(
                    "lpoco lab did not start the image (above); hold the power key: the phone starts what is on its storage"
                        .into(),
                );
            }
            v.learned.borrow_mut().boot_said = Some(said.out);
            Ok(())
        }
    }

    /// Wait for the old system on USB (not for a phone that stayed in fastboot), and say what the phone did.
    pub fn say_what_the_phone_did(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let said = v
                .learned
                .borrow()
                .boot_said
                .clone()
                .ok_or("nothing was started")?;
            let refused = matches!(verdict(&said, false), Verdict::Refused(_));
            let answered = !refused
                && retry(60, 5, || is_this_phone(&Visit::lab(), &v.facts.compatible)).is_ok();
            let what = verdict(&said, answered).text();
            println!("  {what}");
            v.folder()?.append("report.txt", &format!("{what}\n"))
        }
    }

    /// The way back of the start from memory: nothing was written, so a restart is all it takes. Said only once the
    /// phone was told to restart.
    pub fn say_the_way_back(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            if !v.learned.borrow().restarted {
                println!("  nothing to undo: the phone was not restarted");
                return Ok(());
            }
            let text = "the way back: hold the power key until the phone restarts; it starts what is on its storage";
            println!("  {text}");
            if let Ok(folder) = v.folder() {
                folder.append(
                    "report.txt",
                    &format!("start from memory: the run stopped before an answer. {text}\n"),
                )?;
            }
            Ok(())
        }
    }

    /// The whole report once more, and where it is. It fails the run when something is still only on the phone.
    pub fn the_report(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let path = v.folder()?.path().join("report.txt");
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("\n{text}\nall of it: {}", path.display());
            match v.learned.borrow().missing.as_slice() {
                [] => Ok(()),
                missing => Err(format!(
                    "NOT everything was read off: {}. Run the command again before any wipe",
                    missing.join(", ")
                )),
            }
        }
    }
}

impl Default for Visit {
    fn default() -> Visit {
        Visit::new()
    }
}

fn with_serial(manifest: &str, serial: &str) -> String {
    if declared_serial(manifest).is_some() {
        manifest.to_string()
    } else {
        format!("{manifest}\n[fastboot]\nserial = \"{serial}\"\n")
    }
}

/// Both streams of a program, as a person would have seen them.
fn printed(said: &Said) -> String {
    format!("{}{}", said.out, said.err)
}

fn indented(report: &Report) -> String {
    report
        .text()
        .lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn panel_note(folder: &Folder) -> String {
    let said = std::fs::read_to_string(folder.path().join("panel.txt")).unwrap_or_default();
    match said
        .lines()
        .find(|l| l.contains(",nt36672c") || l.contains("Huaxing") || l.contains("Tianma"))
    {
        Some(line) => format!("panel: {}", line.trim_matches('\0')),
        None => "panel: not read".into(),
    }
}

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".into())
}

fn which(program: &str) -> Result<(), String> {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
        .then_some(())
        .ok_or_else(|| format!("{program} is not on the path"))
}

fn today() -> Result<String, String> {
    let mut date = Command::new("date");
    date.arg("+%F");
    let said = run(date, "")?;
    let day = said.out.trim().to_string();
    (said.ok && day.len() == 10)
        .then_some(day)
        .ok_or_else(|| "date said no day".into())
}

/// `fastboot devices`, which only reads.
fn fastboot_serials() -> Result<Vec<String>, String> {
    let mut cmd = Command::new("timeout");
    cmd.args(["30", "fastboot", "devices"]);
    let said = run(cmd, "")?;
    if !said.ok {
        return Err(format!("fastboot devices: {}", said.err.trim()));
    }
    Ok(in_fastboot(&said.out))
}

/// `fastboot getvar`, which only reads; it answers on standard error.
fn getvar(serial: &str, name: &str) -> Result<Option<String>, String> {
    let mut cmd = Command::new("timeout");
    cmd.args(["30", "fastboot", "-s", serial, "getvar", name]);
    let said = run(cmd, "")?;
    Ok(printed(&said)
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{name}:")))
        .map(|v| v.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_of_the_manifest_names_the_serial_once() {
        let plain = "[device]\ncodename = \"xiaomi-surya\"\n";
        assert_eq!(declared_serial(plain), None);
        let with = with_serial(plain, "dc21014b");
        assert_eq!(declared_serial(&with).as_deref(), Some("dc21014b"));
        assert_eq!(with_serial(&with, "dc21014b"), with);
    }

    #[test]
    fn this_bases_device_toml_holds_what_the_visit_reads() {
        let text = std::fs::read_to_string(base().join("device.toml")).unwrap();
        let at = text
            .find("[procedures.surya-read-off]")
            .expect("device.toml has no [procedures.surya-read-off]");
        for key in [
            "compatible",
            "fastboot_product",
            "own_number",
            "connections",
            "host_keys",
            "sensor_registry",
            "health_reports",
            "journal",
            "crash_logs",
            "partitions",
        ] {
            assert!(
                text[at..]
                    .lines()
                    .any(|l| l.starts_with(&format!("{key} "))),
                "{key}"
            );
        }
        // docs research surya-on-debian lists these; recovery is named by the item surya-read-off-before-the-wipe
        for part in [
            "persist", "modemst1", "modemst2", "fsg", "fsc", "dtbo", "vbmeta", "boot", "recovery",
        ] {
            assert!(text[at..].contains(part), "{part}");
        }
    }
}
