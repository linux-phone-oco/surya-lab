//! The steps of `procedures/read-off-before-the-wipe.rs`: one visit of the phone, which only reads. Values of the
//! device come from device.toml.

use crate::keep::{begins_with, sha256_hex, Folder, Report};
use crate::reach::{run, Lab};
use crate::read_off::{is_this_phone, missing, pieces, read_off, words, Places};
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
    images_dir: String,
    image: String,
    image_sha256: String,
}

fn base() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Facts {
    pub fn from_device() -> Facts {
        Facts {
            codename: dev("device.codename").text(),
            compatible: proc("compatible").text(),
            images_dir: dev("images.dir").text(),
            image: dev("images.u-boot-huaxing.path").text(),
            image_sha256: dev("images.u-boot-huaxing.sha256").text(),
        }
    }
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
    /// what is still only on the phone
    missing: Vec<String>,
}

#[derive(Clone)]
pub struct Visit {
    facts: Rc<Facts>,
    places: Rc<Places>,
    learned: Rc<RefCell<Learned>>,
}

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

    /// The kept image, its checksum the declared one.
    fn image(&self) -> Result<Vec<u8>, String> {
        let f = &self.facts;
        let kept = home()?
            .join(".local/share/devlab")
            .join(&f.codename)
            .join("way-back");
        let path = [base().join(&f.images_dir), kept.clone()]
            .into_iter()
            .map(|d| d.join(&f.image))
            .find(|p| p.is_file())
            .ok_or_else(|| {
                format!(
                    "{} is neither in {} nor in {}",
                    f.image,
                    f.images_dir,
                    kept.display()
                )
            })?;
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if sha256_hex(&bytes) != f.image_sha256 {
            return Err(format!(
                "{} has not the sha256 device.toml declares",
                path.display()
            ));
        }
        Ok(bytes)
    }

    /// The boot partition as read, beside the kept image: said in the report, and nothing hangs on it.
    fn boot_note(&self, folder: &Folder) -> String {
        let name = &self.facts.image;
        let image = match self.image() {
            Ok(image) => image,
            Err(why) => return format!("the boot partition was not compared: {why}"),
        };
        match std::fs::read(folder.path().join("boot.img")) {
            Ok(boot) if begins_with(&boot, image.len(), &self.facts.image_sha256) => format!(
                "the boot partition begins with the kept image {name} ({} bytes, sha256 equal)",
                image.len()
            ),
            Ok(_) => format!("the boot partition does NOT begin with the kept image {name}"),
            Err(_) => "the boot partition was not compared: it was not read".into(),
        }
    }

    /// The lab machine has what the visit needs, before the phone is asked anything.
    pub fn lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        || ["lpoco", "timeout", "date"].into_iter().try_for_each(which)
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
            let mut report = read_off(&Visit::lab(), &pieces(&v.places), &folder, |line| {
                println!("  {line}")
            })?;
            report.notes.push(v.boot_note(&folder));
            report.notes.push(panel_note(&folder));
            let missing = missing(&report);
            if !missing.is_empty() {
                report.notes.push(format!(
                    "NOT everything was read off: {}",
                    missing.join(", ")
                ));
            }
            folder.put("report.txt", report.text().as_bytes())?;
            println!("{}", indented(&report));
            let mut learned = v.learned.borrow_mut();
            learned.folder = Some(folder);
            learned.missing = missing;
            Ok(())
        }
    }

    /// The whole report once more, and where it is. It fails the run when something is still only on the phone.
    pub fn the_report(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let learned = v.learned.borrow();
            let folder = learned
                .folder
                .as_ref()
                .ok_or("this run did not read the phone: run the whole command, without --from")?;
            let path = folder.path().join("report.txt");
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("\n{text}\nall of it: {}", path.display());
            match learned.missing.as_slice() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_bases_device_toml_holds_what_the_visit_reads() {
        let text = std::fs::read_to_string(base().join("device.toml")).unwrap();
        let at = text
            .find("[procedures.surya-read-off]")
            .expect("device.toml has no [procedures.surya-read-off]");
        for key in [
            "compatible",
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
