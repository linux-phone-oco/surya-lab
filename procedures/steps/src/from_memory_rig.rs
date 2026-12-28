//! The real rig of `procedures/start-from-memory.rs` and its steps: the bootloader through `lpoco lab fastboot` (by
//! the declared serial), the started image through osfact's shell and lease keeper, the old system through
//! `lpoco lab`. What is decided with what they say is in from_memory.rs. Values come from device.toml.

use crate::ending::{Ending, Letter, Tale};
use crate::from_memory::{
    conditions, end_of_run, getvar_answer, start_and_let_go, Answer, Facts, Lease, Rig,
};

use crate::keep::Folder;
use crate::reach::{base, declared, declared_path, home, run, Lab, Phone, Said};
use crate::speaks::SetSums;
use crate::to_fastboot::bring_to_fastboot;
use crate::way_to_fastboot::Cable;
use crate::way_to_fastboot_rig::Port;
use lpoco_attended::dev;
use osfact::device::Live;
use osfact::install::{Connection, Device};
use osfact::lease::{HandedOver, Keeper};
use std::cell::{Cell, OnceCell, RefCell};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Seconds one script on the kept Debian may take while it is waited for.
const KEPT_S: &str = "60";
/// Seconds `lpoco lab fastboot boot` may take: it watches the phone for up to 180 s itself.
const BOOT_S: &str = "300";

impl Facts {
    /// Read at the top of main, where a dry run finds a missing key. What another table owns is read from it.
    pub fn from_device() -> Facts {
        // the table by its name, not the running procedure's: the root's run reads it too
        let proc = |key: &str| dev(&format!("procedures.surya-start-from-memory.{key}"));
        let secs = |key: &str| {
            u64::try_from(proc(key).int()).unwrap_or_else(|_| panic!("{key} is negative"))
        };
        let image = proc("image").text();
        let sha256 = proc("image_sha256").text();
        Facts {
            serial: dev("fastboot.serial").text(),
            product: proc("product").text(),
            kept: kept_sums(),
            image: declared_path(&image).unwrap_or_else(|_| PathBuf::from(&image)),
            image_sha256: (sha256 != "none").then_some(sha256),
            name: dev("procedures.surya-pack-small-image.name").text(),
            release: dev("procedures.surya-pack-small-image.release").text(),
            label: dev("boot.gadget.label").text(),
            lease: Lease {
                window: secs("window"),
                hard_limit: secs("hard_limit"),
                lease_ahead: secs("lease_ahead"),
                reach: secs("reach"),
                period: secs("period"),
            },
            watchdog_driver: proc("watchdog_driver").text(),
            answer_wait: secs("answer_wait"),
            hold_until: secs("hold_until"),
            lapse_wait: secs("lapse_wait"),
            window_slack: secs("window_slack"),
            restart: proc("restart").text(),
            restart2: tool_path(
                &dev("procedures.surya-pack-small-image.tools_dir").text(),
                &dev("procedures.surya-pack-small-image.restart2").text(),
            ),
            restart2_sha256: dev("procedures.surya-pack-small-image.restart2_sha256").text(),

            bootloader_wait: secs("bootloader_wait"),
            back_wait: secs("back_wait"),
            battery_floor: u32::try_from(dev("health.battery_floor_mv").int())
                .unwrap_or_else(|_| panic!("health.battery_floor_mv is no voltage")),
            keeper: proc("keeper").text(),
        }
    }
}

/// The released tool in the folder device.toml declares (`~/` the lab user's home).
fn tool_path(tools_dir: &str, name: &str) -> PathBuf {
    let dir = declared_path(tools_dir).unwrap_or_else(|why| panic!("tools_dir: {why}"));
    base().join(dir).join(name)
}

/// The started image's address: the net the image was packed for.
pub fn image_connection(net: i64, shell_port: u16, wait: u32) -> Connection {
    Connection {
        address: format!("172.16.{net}.1"),
        shell_port,
        wait,
        started_slot: None,
    }
}

/// The image's shell and the lease kept on it, over osfact.
pub struct Image {
    serial: String,
    connection: Connection,
    lease: osfact::lease::Lease,
    live: RefCell<Live>,
    keeper: RefCell<Option<Keeper>>,
}

impl Image {
    pub fn new(serial: &str, connection: Connection, lease: osfact::lease::Lease) -> Image {
        Image {
            live: RefCell::new(Live::new(serial.into(), Some(connection.clone()))),
            serial: serial.into(),
            connection,
            lease,
            keeper: RefCell::new(None),
        }
    }

    pub fn answers(&self, wait: u64) -> Result<(), String> {
        let mut live = Live::new(self.serial.clone(), Some(self.connection.clone()));
        live.connect(u32::try_from(wait).map_err(|e| e.to_string())?)?;
        *self.live.borrow_mut() = live;
        Ok(())
    }

    /// One command; a shell that was lost is opened once more, so that a dropped line is not read as a dead image.
    pub fn shell(&self, command: &str, wait: u64) -> Result<String, String> {
        let wait = u32::try_from(wait).map_err(|e| e.to_string())?;
        let first = self.live.borrow_mut().shell(command, wait);
        let said = match first {
            Ok(said) => said,
            Err(why) => {
                self.answers(3).map_err(|again| format!("{why}; {again}"))?;
                self.live.borrow_mut().shell(command, wait)?
            }
        };
        match said.status {
            0 => Ok(said.text),
            status => Err(format!(
                "`{command}` ended with status {status}: {}",
                said.text.trim()
            )),
        }
    }

    pub fn hold(&self) -> Result<(), String> {
        self.lease.check()?;
        let mut keeper = Keeper::of(Some(&self.lease), &mut *self.live.borrow_mut())?;
        keeper.start(&HandedOver::default())?;
        *self.keeper.borrow_mut() = Some(keeper);
        Ok(())
    }

    pub fn let_go(&self) -> String {
        self.keeper
            .borrow_mut()
            .take()
            .and_then(|mut k| k.end())
            .unwrap_or_else(|| "no lease was being kept".into())
    }
}

/// The released petter on an emulated machine, asked with this program's own reader and lease keeper.
#[cfg(test)]
#[path = "petter_emulated.rs"]
mod petter_emulated;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_memory::{identity, WHO};
    use crate::petter::{last_word, Word};

    #[test]
    fn the_lab_is_held_awake_only_while_the_run_lives() {
        // a process of our own to be held for: the hold ends when it does
        let mut run = Command::new("sleep").arg("2").spawn().unwrap();
        let mut hold = awake_command(run.id()).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        // where the lock is refused (CI's runner is no local session) systemd-inhibit has ended by now
        let held = hold.try_wait().unwrap().is_none();
        let listed = Command::new("systemd-inhibit")
            .arg("--list")
            .output()
            .unwrap();
        let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
        run.wait().unwrap();
        let start = Instant::now();
        while hold.try_wait().unwrap().is_none() {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the hold outlived the run"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!held || listed.contains("surya start"), "{listed}");
    }

    #[test]
    fn a_run_that_cannot_keep_its_folder_is_refused_before_anything_else_is_asked() {
        let file = std::env::temp_dir().join(format!("surya-no-folder-{}", std::process::id()));
        std::fs::write(&file, "").unwrap();
        let folder = Folder::new_in(&file.join("runs"), "2026-12-26");
        let why = lab_machine_is_ready(folder.as_ref().map_err(String::clone)).unwrap_err();
        assert!(why.contains("surya-no-folder"), "{why}");
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn only_serials_in_fastboot_are_listed() {
        let devices = "fcbd04b4\tfastboot\nFA81N1A00790\tfastboot\nx\tsideload\n";
        assert_eq!(in_fastboot(devices), ["fcbd04b4", "FA81N1A00790"]);
        assert!(in_fastboot("").is_empty());
    }

    /// The real shell and the real lease keeper against a running ramdisk, never a phone:
    /// `SURYA_IMAGE_SHELL=127.0.0.1:PORT cargo test -- --ignored`, the ramdisk started as
    /// research surya-start-shell-emulated says.
    #[test]
    #[ignore = "needs the ramdisk running under QEMU"]
    fn the_shell_and_the_lease_on_the_running_ramdisk() {
        let at = std::env::var("SURYA_IMAGE_SHELL").unwrap();
        let (address, port) = at.split_once(':').unwrap();
        assert_eq!(address, "127.0.0.1", "an emulated machine only");
        let connection = Connection {
            address: address.into(),
            shell_port: port.parse().unwrap(),
            wait: 60,
            started_slot: None,
        };
        let lease = osfact::lease::Lease {
            path: "/run/surya/lease".into(),
            reach: 90,
            period: 30,
            hard_limit: 900,
        };
        let image = Image::new("no-phone", connection, lease);
        image.answers(120).unwrap();
        let said = image.shell(WHO, 10).unwrap();
        println!("@@who\n{said}@@end");
        let before = identity(&said).unwrap();
        assert_eq!(before.name, "surya-small-nopetter");
        image.hold().unwrap();
        std::thread::sleep(Duration::from_secs(35));
        let read = image
            .shell("echo \"@lease=$(cat /run/surya/lease)\"", 10)
            .unwrap();
        println!("@@lease\n{read}@@end");
        let deadline: u64 = read
            .lines()
            .find_map(|l| l.trim().strip_prefix("@lease="))
            .unwrap()
            .parse()
            .unwrap();
        // the petter's lines through this kernel's log and this shell: none yet, then each written as the petter
        // writes it (lab-tools lease-petter/tests/klog.rs at a9110915); the petter itself is not released
        let log = image.shell("dmesg", 10).unwrap();
        println!("@@dmesg-without\n{log}@@end");
        assert_eq!(last_word(&log), None);
        for record in [
            "<4>lpoco-lease-petter: UNGUARDED: no watchdog at /dev/watchdog0: there is no such device - no watchdog guards the boot and the lease is not read: it ends at the window unless a watchdog is taken first; asked again every beat",
            "<4>lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog",
        ] {
            image
                .shell(&format!("echo '{record}' > /dev/kmsg"), 10)
                .unwrap();
        }
        let log = image.shell("dmesg", 10).unwrap();
        let tail: Vec<&str> = log
            .lines()
            .filter(|l| l.contains("lpoco-lease-petter"))
            .collect();
        println!("@@dmesg-petter\n{}\n@@end", tail.join("\n"));
        assert!(
            matches!(last_word(&log), Some(Ok(Word::Guarded { .. }))),
            "{tail:?}"
        );
        // renewed after the first write: further ahead than the first deadline was
        assert!(deadline > before.uptime + 90 + 20, "{deadline} {before:?}");
        let said = image.let_go();
        println!("{said}");
        assert!(said.contains("was written 2 times"), "{said}");
        assert!(image.shell("false", 10).is_err());
    }
}

/// This run on the lab machine.
pub(crate) struct Bench {
    pub(crate) facts: Facts,
    pub(crate) image: Image,
    start: Instant,
    root: PathBuf,
    folder: OnceCell<Folder>,
}

/// The started image's shell at the address the image was packed for, with the lease of the start from memory.
pub(crate) fn image_of(facts: &Facts) -> Image {
    let net = dev("procedures.surya-pack-small-image.net").int();
    let proc = |key: &str| dev(&format!("procedures.surya-start-from-memory.{key}"));
    let port =
        u16::try_from(proc("shell_port").int()).unwrap_or_else(|_| panic!("shell_port is no port"));
    let wait = u32::try_from(facts.answer_wait).unwrap_or(u32::MAX);
    let seconds = |v: u64| u32::try_from(v).unwrap_or(u32::MAX);
    let lease = osfact::lease::Lease {
        path: proc("lease").text(),
        reach: seconds(facts.lease.reach),
        period: seconds(facts.lease.period),
        hard_limit: seconds(facts.lease.hard_limit),
    };
    Image::new(&facts.serial, image_connection(net, port, wait), lease)
}

impl Bench {
    /// A run whose folders lie in `~/.local/share/devlab/CODENAME/NAME/`.
    pub(crate) fn from_device(name: &str) -> Bench {
        let facts = Facts::from_device();
        let image = image_of(&facts);
        let root = home()
            .unwrap_or_default()
            .join(".local/share/devlab")
            .join(dev("device.codename").text())
            .join(name);
        Bench {
            facts,
            image,
            start: Instant::now(),
            root,
            folder: OnceCell::new(),
        }
    }

    pub(crate) fn folder(&self) -> Result<&Folder, String> {
        if let Some(folder) = self.folder.get() {
            return Ok(folder);
        }
        let mut date = Command::new("date");
        date.arg("+%F");
        let day = run(date, "")?.out.trim().to_string();
        let folder = Folder::new_in(&self.root, &day)?;
        println!("  what is read goes to {}", folder.path().display());
        Ok(self.folder.get_or_init(|| folder))
    }
}

/// `lpoco lab fastboot ARGS` in the lab's folder, within `limit` seconds: both of its streams.
fn lab_fastboot(limit: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("timeout");
    cmd.args([limit, "lpoco", "lab", "fastboot"])
        .args(args)
        .current_dir(base());
    let said = run(cmd, "")?;
    let text = format!("{}{}", said.out, said.err);
    said.ok.then_some(text.clone()).ok_or_else(|| {
        format!(
            "lpoco lab fastboot {} failed: {}",
            args.join(" "),
            text.trim()
        )
    })
}

/// The command that holds the lab machine awake while the process `pid` runs: a suspended lab machine stops renewing
/// the lease and seeing the phone, and the run is lost. It ends by itself when that process does.
pub fn awake_command(pid: u32) -> Command {
    let mut cmd = Command::new("systemd-inhibit");
    cmd.args([
        "--what=sleep:idle",
        "--who=surya start from memory",
        "--why=a phone is being started",
        "tail",
        &format!("--pid={pid}"),
        "-f",
        "/dev/null",
    ]);
    // a group of its own: Ctrl-C or a closed terminal must not end the hold while the run is still ending
    cmd.process_group(0);
    cmd
}

/// Held for this run; where it cannot be, it is said and the run goes on.
fn keep_the_lab_awake(pid: u32) {
    let not_held = |why: String| {
        println!(
            "  the lab machine is NOT held awake ({why}): do not let it suspend during the run"
        )
    };
    // what systemd-inhibit says when it is refused stays on the terminal
    let mut hold = awake_command(pid);
    hold.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null());
    match hold.spawn() {
        Err(e) => not_held(e.to_string()),
        Ok(mut child) => {
            std::thread::sleep(Duration::from_millis(500));
            if let Ok(Some(status)) = child.try_wait() {
                not_held(format!("systemd-inhibit ended: {status}"));
            }
        }
    }
}

/// The serials `fastboot devices` lists in fastboot.
pub fn in_fastboot(devices: &str) -> Vec<String> {
    devices
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let serial = words.next()?;
            (words.next() == Some("fastboot")).then(|| serial.to_string())
        })
        .collect()
}

impl Rig for Bench {
    fn seconds(&self) -> u64 {
        self.start.elapsed().as_secs()
    }
    fn pause(&self, seconds: u64) {
        std::thread::sleep(Duration::from_secs(seconds));
    }
    fn say(&self, line: &str) {
        println!("{line}");
    }
    fn keep(&self, name: &str, text: &str) -> Result<(), String> {
        self.folder()?.put(name, text.as_bytes())
    }
    fn serials(&self) -> Result<Vec<String>, String> {
        let mut cmd = Command::new("timeout");
        cmd.args(["30", "fastboot", "devices"]);
        Ok(in_fastboot(&run(cmd, "")?.out))
    }
    /// Standard output alone is the value: a warning on the other stream is no part of it.
    fn getvar(&self, name: &str) -> Result<Answer, String> {
        let mut cmd = Command::new("timeout");
        cmd.args(["90", "lpoco", "lab", "fastboot", "getvar", name])
            .current_dir(base());
        let said = run(cmd, "")?;
        getvar_answer(said.ok, &said.out, &format!("{}{}", said.out, said.err))
    }
    fn boot(&self) -> Result<String, String> {
        let image = self.facts.image.to_str().ok_or("the image's path")?;
        lab_fastboot(BOOT_S, &["boot", "now", image]).map_err(|why| {
            format!("{why}\nIf the image did start, it ends by its own window; the phone then comes back to the old system.")
        })
    }
    fn answers(&self, wait: u64) -> Result<(), String> {
        self.image.answers(wait)
    }
    fn shell(&self, command: &str, wait: u64) -> Result<String, String> {
        self.image.shell(command, wait)
    }
    fn hold(&self) -> Result<(), String> {
        self.image.hold()
    }
    fn let_go(&self) -> String {
        self.image.let_go()
    }
    fn base(&self, script: &str) -> Result<Said, String> {
        Lab {
            base: base(),
            limit: KEPT_S,
        }
        .root(script)
    }
    fn say_word(&self) -> Result<String, String> {
        let net = dev("procedures.surya-pack-small-image.net").int();
        let port = dev("procedures.surya-way-to-fastboot.port").int();
        let word = dev("procedures.surya-way-to-fastboot.word").text();
        Port::at(format!("172.16.{net}.1:{port}")).exchange(Some(&word))
    }
    fn reboot(&self) -> Result<String, String> {
        lab_fastboot("120", &["reboot", "now"])
    }
    fn lease_status(&self) -> Result<String, String> {
        let mut cmd = Command::new("timeout");
        cmd.args(["30", "lpoco", "lab", "keeper", "status"])
            .current_dir(base());
        let said = run(cmd, "")?;
        said.ok
            .then_some(said.out.clone())
            .ok_or_else(|| format!("`lpoco lab keeper status` failed: {}{}", said.out, said.err))
    }
    fn time(&self) -> String {
        let mut date = Command::new("date");
        date.arg("+%T");
        run(date, "").map_or_else(|why| why, |said| said.out.trim().to_string())
    }
    fn can_see_base(&self) -> Result<(), String> {
        kept_base_can_be_seen()
    }
    fn image(&self) -> Option<Vec<u8>> {
        std::fs::read(&self.facts.image).ok()
    }
    fn tool(&self) -> Option<Vec<u8>> {
        std::fs::read(&self.facts.restart2).ok()
    }
}

/// The steps of the entry file, and what the run has done so far.
#[derive(Clone)]
pub struct Start {
    bench: Rc<Bench>,
    tale: Rc<RefCell<Tale>>,
    ended: Rc<Cell<bool>>,
}

impl Start {
    pub fn from_device() -> Start {
        Start::in_folder("start-from-memory")
    }

    /// The start as the check on the lab machine alone takes it (procedures/check-host.rs).
    pub fn for_the_host_check() -> Start {
        Start::in_folder("check-host")
    }

    fn in_folder(folder: &str) -> Start {
        Start {
            bench: Rc::new(Bench::from_device(folder)),
            tale: Rc::default(),
            ended: Rc::default(),
        }
    }

    pub fn the_image_and_the_tool_are_the_declared_ones(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || {
            let facts = &s.bench.facts;
            s.not_met(
                facts
                    .check()
                    .and_then(|()| facts.image_is_declared(|| std::fs::read(&facts.image).ok()))
                    .and_then(|()| {
                        let tool = std::fs::read(&facts.restart2).ok();
                        facts.tool_is_declared(tool.as_deref()).map(drop)
                    }),
            )
        }
    }

    pub fn the_lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.not_met(lab_machine_is_ready(s.bench.folder()))
    }

    /// The lease held: surya at its fastboot screen, or sent there from its old system with restart2.
    pub fn surya_is_brought_to_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.phase(bring_to_fastboot)
    }

    /// Before anything is started, by reading only: the lease, the phone and its battery.
    pub fn the_phone_may_be_started(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.phase(conditions)
    }

    pub fn start_and_let_the_lease_go(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || {
            s.phase(|rig, facts, tale| {
                let passed = start_and_let_go(rig, facts, tale)?;
                tale.found.push(Ending::new(Letter::A, passed));
                Ok(())
            })
        }
    }

    /// The last step of a run whose steps all passed: it passes only when the outcome is (a).
    pub fn the_phone_is_left_and_the_outcome_written(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || match s.end() {
            Some(ending) if ending.letter != Letter::A => Err(format!(
                "the run ended with ({}), said above",
                ending.letter.letter()
            )),
            _ => Ok(()),
        }
    }

    /// The way back of a run that stopped: the same end, whatever stopped it.
    pub fn the_same_after_a_stop(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || {
            s.end();
            Ok(())
        }
    }

    /// One part of the run: what it ends on is noted for the outcome, and stops the run.
    fn phase(
        &self,
        part: impl FnOnce(&dyn Rig, &Facts, &mut Tale) -> Result<(), Ending>,
    ) -> Result<(), String> {
        let mut tale = self.tale.borrow_mut();
        part(self.bench.as_ref(), &self.bench.facts, &mut tale).map_err(|ending| {
            let why = ending.why.clone();
            tale.found.push(ending);
            why
        })
    }

    /// A part that is checked on the lab machine alone: not met, nothing is started (g).
    fn not_met(&self, held: Result<(), String>) -> Result<(), String> {
        self.phase(|_, _, _| held.map_err(|why| Ending::new(Letter::G, why)))
    }

    /// Done once: the second call finds it done.
    fn end(&self) -> Option<Ending> {
        if self.ended.replace(true) {
            return None;
        }
        let ending = end_of_run(
            self.bench.as_ref(),
            &self.bench.facts,
            &mut self.tale.borrow_mut(),
        );
        if let Ok(folder) = self.bench.folder() {
            println!("all of it: {}", folder.path().display());
        }
        Some(ending)
    }
}

/// The programs on the path, or which is not.
fn on_the_path(programs: &[&str]) -> Result<(), String> {
    programs.iter().try_for_each(|program| {
        std::env::var_os("PATH")
            .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
            .then_some(())
            .ok_or_else(|| format!("{program} is not on the path"))
    })
}

/// The kept Debian is reached by ssh with the key of device.toml [connection].
fn kept_base_can_be_seen() -> Result<(), String> {
    on_the_path(&["ssh"])?;
    let key = dev("connection.identity").text();
    declared_path(&key)?.is_file().then_some(()).ok_or_else(|| {
        format!("{key} is not there: without the key the kept Debian cannot be seen coming back")
    })
}

/// The set of the Debian kept on the storage, which is the phone's own system (device.toml [own_system]).
pub(crate) fn kept_sums() -> SetSums {
    // read from the manifest itself: compare-starts reads the root's facts too, with no procedure of its own
    let own = declared()
        .and_then(|m| {
            m.own_system
                .ok_or_else(|| "device.toml declares no [own_system]".into())
        })
        .unwrap_or_else(|why| panic!("{why}"));
    SetSums {
        composition: own.composition_sha256.as_str().into(),
        packages: own.packages_sha256.as_str().into(),
    }
}

/// The run's folder is made, and everything on the lab machine that would otherwise fail a run half way is there: the
/// programs, a `lpoco lab` that reads this device.toml, and the kept Debian's key. A run that cannot keep what it
/// reads asks the phone nothing.
pub(crate) fn lab_machine_is_ready(folder: Result<&Folder, String>) -> Result<(), String> {
    folder?;
    on_the_path(&["lpoco", "fastboot", "timeout", "date"])?;
    kept_base_can_be_seen()?;
    let mut check = Command::new("timeout");
    check
        .args(["60", "lpoco", "lab", "manifest", "check"])
        .current_dir(base());
    let said = run(check, "")?;
    if !said.ok {
        return Err(format!(
            "`lpoco lab` here does not read this device.toml (it must be as new as the file asks: `lpoco --version`): \
             {}{}",
            said.out, said.err
        ));
    }
    keep_the_lab_awake(std::process::id());
    Ok(())
}
