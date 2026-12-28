//! The real rig of `procedures/way-back-to-the-kept-image.rs`: `fastboot` by the declared serial, the files on the
//! lab machine, the keeper's lease and the old system through `lpoco lab`. What is decided is in way_back.rs.

use crate::ending::Tale;
use crate::from_memory::{kept_answers, leave_home};
use crate::from_memory_rig::Bench;
use crate::reach::{base, declared_path, run, Said};
use crate::to_fastboot::bring_to_fastboot;
use crate::way_back::{self, Facts, Form, Kept, Rig, Target};
use lpoco_attended::dev;
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::Instant;

/// Seconds one `getvar` or `reboot` may take.
const ASK_S: &str = "60";
/// Seconds one write may take: the whole image over USB.
const FLASH_S: &str = "1800";

/// A value of the way back's own table, by whatever procedure it is read.
fn own(key: &str) -> lpoco_attended::Val {
    dev(&format!("procedures.surya-way-back.{key}"))
}

struct Real {
    serial: String,
    /// the folder the two files and their `SHA256SUMS` lie in
    files: PathBuf,
    keeper: String,
    address: String,
    /// where our write is run from: its logs say whether it has cleared `userdata`
    write_runs: PathBuf,
    began: Instant,
}

/// Every `*.log` under `folder`; none where the folder is not there.
fn logs_under(folder: &std::path::Path, found: &mut Vec<String>) -> Result<(), String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", folder.display())),
    };
    for entry in entries {
        let path = entry
            .map_err(|e| format!("{}: {e}", folder.display()))?
            .path();
        if path.is_dir() {
            logs_under(&path, found)?;
        } else if path.extension().is_some_and(|e| e == "log") {
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            found.push(String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    Ok(())
}

impl Rig for Real {
    fn fastboot(&self, args: &[String]) -> Said {
        let limit = if args.first().is_some_and(|a| a == "flash") {
            FLASH_S
        } else {
            ASK_S
        };
        let mut command = Command::new("timeout");
        command
            .args([limit, "fastboot", "-s", &self.serial])
            .args(args);
        run(command, "").unwrap_or_else(|why| Said {
            ok: false,
            out: String::new(),
            err: why,
        })
    }

    fn file(&self, path: &str) -> Result<(u64, String), String> {
        let bytes = std::fs::metadata(path)
            .map_err(|e| format!("{path}: {e}"))?
            .len();
        // the image is 2.8 GB: the system's own sha256sum, not this script's build
        let mut command = Command::new("sha256sum");
        command.arg(path);
        let said = run(command, "")?;
        said.out
            .split_whitespace()
            .next()
            .filter(|_| said.ok)
            .map(|sum| (bytes, sum.to_string()))
            .ok_or_else(|| format!("sha256sum {path}: {}", said.err))
    }

    fn sums(&self) -> Result<String, String> {
        let path = self.files.join("SHA256SUMS");
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn lease(&self) -> Result<(), String> {
        let mut command = Command::new("timeout");
        command
            .args(["30", "lpoco", "lab", "keeper", "renew", &self.keeper])
            .current_dir(base());
        let said = run(command, "")?;
        said.ok
            .then_some(())
            .ok_or_else(|| format!("{}{}", said.out, said.err).trim().to_string())
    }

    fn ssh_answers(&self) -> bool {
        let mut command = Command::new("timeout");
        command
            .args([
                "30", "lpoco", "lab", "--device", OLD_SYSTEM, "phone", "root",
            ])
            .current_dir(base());
        run(command, "true\n").is_ok_and(|said| said.ok)
    }

    /// Only over a USB network interface: the same address routed to the LAN is no phone.
    fn pings(&self) -> bool {
        let mut route = Command::new("ip");
        route.args(["-o", "route", "get", &self.address]);
        let Some(interface) = run(route, "").ok().and_then(|said| interface_of(&said.out)) else {
            return false;
        };
        let device = std::fs::canonicalize(format!("/sys/class/net/{interface}/device"));
        if !device.is_ok_and(|d| d.to_string_lossy().contains("/usb")) {
            return false;
        }
        let mut command = Command::new("ping");
        command.args(["-c", "1", "-W", "2", "-I", &interface, &self.address]);
        run(command, "").is_ok_and(|said| said.ok)
    }

    fn seconds(&self) -> u64 {
        self.began.elapsed().as_secs()
    }

    fn pause(&self, seconds: u64) {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
    }

    fn say(&self, line: &str) {
        println!("{line}");
    }

    fn write_logs(&self) -> Result<(String, Vec<String>), String> {
        let mut logs = Vec::new();
        logs_under(&self.write_runs, &mut logs)?;
        Ok((self.write_runs.display().to_string(), logs))
    }
}

/// The manifest the restored system is asked with: its login and address, not device.toml's, which are our Debian's.
const OLD_SYSTEM: &str = "old-system.device.toml";

fn old_address() -> Result<String, String> {
    let path = base().join(OLD_SYSTEM);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: toml::Value = toml::from_str(&text).map_err(|e| format!("{OLD_SYSTEM}: {e}"))?;
    file["connection"]["addresses"][0]
        .as_str()
        .map(String::from)
        .ok_or_else(|| format!("{OLD_SYSTEM} says no address"))
}

/// The interface `ip -o route get ADDRESS` names (`... dev NAME ...`).
fn interface_of(route: &str) -> Option<String> {
    let mut words = route.split_whitespace();
    words.find(|w| *w == "dev")?;
    words.next().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_routes_interface_is_read_from_its_line() {
        // `ip -o route get` as iproute2 prints it
        let line = "192.0.2.1 dev enp10s0f3u2 src 192.0.2.2 uid 1000 \\    cache ";
        assert_eq!(interface_of(line).as_deref(), Some("enp10s0f3u2"));
        assert_eq!(
            interface_of("RTNETLINK answers: Network is unreachable"),
            None
        );
    }
}

/// The declared file of `[images.NAME]` in the way back's folder.
fn kept(folder: &str, image: &str) -> Kept {
    let name = dev(&format!("images.{image}.path")).text();
    Kept {
        path: format!("{}/{name}", folder.trim_end_matches('/')),
        sha256: dev(&format!("images.{image}.sha256")).text(),
        name,
    }
}

/// device.toml's words of the way back, and the rig; read at the top of main, where a dry run finds a missing key.
#[derive(Clone)]
pub struct WayBack {
    own: Rc<(Facts, Real, String)>,
    /// the lab's way to surya's fastboot screen and home, the start from memory's own
    bench: Rc<Bench>,
    tale: Rc<RefCell<Tale>>,
}

impl WayBack {
    pub fn from_device() -> WayBack {
        let secs = |key: &str| {
            u64::try_from(own(key).int()).unwrap_or_else(|_| panic!("{key} is negative"))
        };
        let folder = own("files").text();
        let folder = declared_path(&folder)
            .unwrap_or_else(|why| panic!("{why}"))
            .to_string_lossy()
            .into_owned();
        let serial = dev("fastboot.serial").text();
        let facts = Facts {
            serial: serial.clone(),
            product: dev("procedures.surya-start-from-memory.product").text(),
            boot: kept(&folder, "u-boot-huaxing"),
            userdata: kept(&folder, "nura-stock"),
            boot_size: u64::try_from(dev("boot.partition_size").int())
                .unwrap_or_else(|_| panic!("boot.partition_size is negative")),
            userdata_size: secs("userdata_size"),
            battery_floor: u64::try_from(dev("health.battery_floor_mv").int())
                .unwrap_or_else(|_| panic!("health.battery_floor_mv is no voltage")),
            back_wait: secs("back_wait"),
        };
        let real = Real {
            serial,
            files: PathBuf::from(folder),
            keeper: dev("procedures.surya-start-from-memory.keeper").text(),
            address: old_address().unwrap_or_else(|why| panic!("{why}")),
            write_runs: declared_path(&own("write_runs").text())
                .unwrap_or_else(|why| panic!("{why}")),
            began: Instant::now(),
        };
        WayBack {
            own: Rc::new((facts, real, own("second_copy").text())),
            bench: Rc::new(Bench::from_device("way-back-runs")),
            tale: Rc::default(),
        }
    }

    fn step(
        &self,
        step: impl FnOnce(&dyn Rig, &Facts) -> Result<(), String> + 'static,
    ) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || step(&v.own.1, &v.own.0)
    }

    pub fn the_files_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(way_back::files)
    }

    /// The second copy is on another lane's phone: said, not read.
    pub fn say_where_the_second_copy_lies(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            println!("  not read here: {}", v.own.2);
            Ok(())
        }
    }

    pub fn the_lease_is_held(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _| way_back::leased(rig))
    }

    pub fn surya_in_fastboot_is_as_declared(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(way_back::phone)
    }

    pub fn nothing_answers_at_the_old_address(
        &self,
        form: Form,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, _| way_back::silent(rig, form))
    }

    pub fn write_name(&self, target: Target) -> String {
        self.own.0.write_name(target)
    }

    pub fn write(&self, form: Form, target: Target) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts| way_back::write(rig, facts, form, target))
    }

    pub fn restart_name(&self) -> String {
        format!("restart: fastboot -s {} reboot", self.own.0.serial)
    }

    pub fn restart(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _| way_back::restart(rig))
    }

    pub fn the_old_system_is_seen(&self, form: Form) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts| way_back::old_system_seen(rig, facts, form))
    }

    pub fn userdata_may_be_erased(&self, form: Form) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, _| way_back::may_erase(rig, form))
    }

    /// For the read: surya is at its fastboot screen after this, sent there from its old system by `restart2` where it
    /// stood on it, as the other programs do it.
    pub fn surya_is_brought_to_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            bring_to_fastboot(v.bench.as_ref(), &v.bench.facts, &mut v.tale.borrow_mut())
                .map_err(|ending| format!("OUTCOME (g): {}", ending.text()))
        }
    }

    /// Home again where this run sent it away: a phone found at its fastboot screen is left there, since what its
    /// `boot` starts is not ours to guess.
    pub fn surya_is_left_where_it_was(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let mut tale = v.tale.borrow_mut();
            let left = if tale.sent_by_restart2 {
                leave_home(v.bench.as_ref(), &v.bench.facts, &mut tale)
            } else {
                "at its fastboot screen, where this run found it".into()
            };
            println!("  surya is left: {left}");
            // a run that sent surya away and does not see it home has not passed
            // home is our Debian where nothing was written, the restored system where it was
            let home = || kept_answers(v.bench.as_ref(), &v.bench.facts) || v.own.1.ssh_answers();
            if tale.sent_by_restart2 && !home() {
                return Err(format!("surya was sent away and is not seen home: {left}"));
            }
            Ok(())
        }
    }
}
