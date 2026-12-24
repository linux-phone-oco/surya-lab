//! The real rig of `procedures/way-back-to-the-kept-image.rs`: `fastboot` by the declared serial, the files on the
//! lab machine, the keeper's lease and the old system through `lpoco lab`. What is decided is in way_back.rs.

use crate::reach::{base, declared_path, manifest, run, Lab, Phone, Said};
use crate::way_back::{self, Facts, Form, Kept, Rig, Target};
use lpoco_attended::dev;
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
    began: Instant,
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
        Lab {
            base: base(),
            limit: "30",
        }
        .root("true\n")
        .is_ok_and(|said| said.ok)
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
pub struct WayBack(Rc<(Facts, Real, String)>);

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
            address: manifest()["connection"]["addresses"][0]
                .as_str()
                .unwrap_or_else(|| panic!("connection.addresses is empty"))
                .to_string(),
            began: Instant::now(),
        };
        WayBack(Rc::new((facts, real, own("second_copy").text())))
    }

    fn step(
        &self,
        step: impl FnOnce(&dyn Rig, &Facts) -> Result<(), String> + 'static,
    ) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || step(&v.0 .1, &v.0 .0)
    }

    pub fn the_files_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(way_back::files)
    }

    /// The second copy is on another lane's phone: said, not read.
    pub fn say_where_the_second_copy_lies(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            println!("  not read here: {}", v.0 .2);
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
        self.0 .0.write_name(target)
    }

    pub fn write(&self, form: Form, target: Target) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts| way_back::write(rig, facts, form, target))
    }

    pub fn restart_name(&self) -> String {
        format!("restart: fastboot -s {} reboot", self.0 .0.serial)
    }

    pub fn restart(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _| way_back::restart(rig))
    }

    pub fn the_old_system_is_seen(&self, form: Form) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts| way_back::old_system_seen(rig, facts, form))
    }
}
