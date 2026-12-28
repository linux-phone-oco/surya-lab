//! The real rig of `procedures/rehearse-the-write.rs`: the phone's bootloader, and an old system that answers,
//! through the start from memory's own rig, W's shell and lease through osfact, and the released write tool as a program of the lab machine
//! with a stand-in `fastboot` in its reach. Values come from device.toml.

use crate::ending::{self, Ending, Tale};
use crate::from_memory::{await_base, conditions, Facts, Reached, Rig};
use crate::from_memory_rig::{image_connection, lab_machine_is_ready, Bench, Image};
use crate::reach::{base, declared_path, manifest, run, Said};
use crate::to_fastboot::bring_to_fastboot;
use crate::try_write::{stop, Bounds, Letter, Stop};
use crate::try_write_course::{self as course, Plan, Stage, TryRig, Where};
use lpoco_attended::{dev, say};
use std::cell::{Cell, OnceCell, RefCell};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::rc::Rc;

const TABLE: &str = "procedures.surya-rehearse-the-write";
/// Whose release of the write tool the rehearsal runs: the one the root's packing pins.
const PINNED: &str = "surya-pack-root";
/// The environment the stand-in reads: the one file it takes a start of, and the serial it answers for.
const WRITER_ENV: &str = "SURYA_TRY_WRITER";
const SERIAL_ENV: &str = "XIAOMI_SURYA_SERIAL";
/// What W is told so that it ends at the fastboot screen: its ramdisk carries `/bin/restart2` (ramdisk.rs).
const TO_FASTBOOT: &str = "sync; /bin/restart2 --command bootloader";

/// How the way to the start ended, in the rehearsal's letters: a phone that does not answer, or an image that
/// outlives its lease, stays that; anything else is a condition not met.
fn stopped(end: Ending) -> Stop {
    let letter = match end.letter {
        ending::Letter::F => Letter::F,
        ending::Letter::H => Letter::H,
        _ => Letter::G,
    };
    stop(letter, end.text())
}

/// device.toml's value at `path`, read from the file: the virtual machine's program runs no procedure, whose reader
/// takes its arguments.
fn value(path: &str) -> toml::Value {
    path.split('.')
        .try_fold(&manifest(), |at, key| at.get(key))
        .unwrap_or_else(|| panic!("device.toml has no {path}"))
        .clone()
}

fn text(value: &toml::Value) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("device.toml: {value} is no text"))
        .to_string()
}

fn int(value: &toml::Value) -> i64 {
    value
        .as_integer()
        .unwrap_or_else(|| panic!("device.toml: {value} is no number"))
}

/// The values of the rehearsal, from the tables that own them.
pub fn plan_from_device() -> Plan {
    let own = |key: &str| value(&format!("{TABLE}.{key}"));
    let number =
        |key: &str| u64::try_from(int(&own(key))).unwrap_or_else(|_| panic!("{key} is negative"));
    let port =
        |key: &str| u16::try_from(int(&own(key))).unwrap_or_else(|_| panic!("{key} is no port"));
    let of = |table: &str, key: &str| text(&value(&format!("procedures.{table}.{key}")));
    let path = |text: String| declared_path(&text).unwrap_or_else(|why| panic!("{text}: {why}"));
    Plan {
        bounds: Bounds {
            try_boot: text(&own("try_boot")),
            try_data: text(&own("try_data")),
            boot_mib: number("boot_mib"),
            data_mib_most: number("data_mib_most"),
            data_mib_least: number("data_mib_least"),
            reserve_mib: number("reserve_mib"),
            hot: number("hot_millidegrees"),
            speed_read_mib: number("speed_read_mib"),
        },
        declaration: std::fs::read_to_string(base().join("device.toml")).unwrap_or_default(),
        back_on: None,
        writer: path(of("surya-start-root-from-memory", "image")),
        writer_sha256: of("surya-start-root-from-memory", "image_sha256"),
        d_image: path(of("surya-default-boot", "image")),
        d_sha256: of("surya-default-boot", "image_sha256"),
        rootfs: path(of("surya-start-root-from-memory", "set")).join("rootfs.img"),
        rootfs_sha256: of("surya-start-root-from-memory", "rootfs_sha256"),
        tool: path(of("surya-pack-small-image", "tools_dir"))
            .join(format!("image-install-{}", of(PINNED, "image_install"))),
        tool_sha256: of(PINNED, "image_install_sha256"),
        // known once built: see fetch_the_programs
        losetup: PathBuf::new(),
        ext4_label: of("surya-way-to-fastboot", "label"),
        reach: u64::try_from(int(&value("install.lease.surya-root.reach"))).unwrap_or(115),
        back_wait: u64::try_from(int(&value("procedures.surya-start-from-memory.back_wait")))
            .unwrap_or(240),
        tool_port: port("tool_port"),
        push_port: port("push_port"),
        half_wait: number("half_wait"),
        tool_wait: 300,
    }
}

/// The released write tool, held to its declared sum, and the static losetup built from its recipe.
pub fn fetch_the_programs(plan: &mut Plan) -> Result<(), String> {
    let version = text(&value(&format!("procedures.{PINNED}.image_install")));
    let folder = plan.tool.parent().ok_or("no folder for the tool")?;
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    crate::root::fetch(
        &format!(
            "{}/image-install-v{version}/image-install-x86_64",
            crate::root::RELEASES
        ),
        &plan.tool_sha256,
        &plan.tool,
    )?;
    std::fs::set_permissions(
        &plan.tool,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .map_err(|e| format!("{}: {e}", plan.tool.display()))?;
    let mut ensure = Command::new("lpoco");
    ensure
        .args(["bringup", "image", "ensure", "losetup"])
        .current_dir(base());
    let said: Said = run(ensure, "")?;
    plan.losetup = said
        .out
        .lines()
        .rev()
        .find(|l| l.starts_with('/'))
        .map(PathBuf::from)
        .ok_or_else(|| format!("losetup was not built: {}{}", said.out, said.err))?;
    Ok(())
}

/// The `fastboot` the write tool finds: it takes a start of W as done, since this program has started it, says who
/// the phone is, and does nothing else. `None`: this program was not asked as `fastboot`.
pub fn stand_in() -> Option<ExitCode> {
    let mut args = std::env::args();
    if Path::new(&args.next()?).file_name()? != "fastboot" {
        return None;
    }
    let mut words: Vec<String> = args.collect();
    if words.first().is_some_and(|w| w == "-s") {
        words.drain(..words.len().min(2));
    }
    let serial = std::env::var(SERIAL_ENV).unwrap_or_default();
    let writer = std::env::var(WRITER_ENV).unwrap_or_default();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["getvar", "product"] => eprintln!("product: surya\nFinished."),
        ["getvar", "serialno"] => eprintln!("serialno: {serial}\nFinished."),
        ["devices"] => println!("{serial}\tfastboot"),
        ["boot", file] if file == writer => eprintln!("OKAY\nFinished."),
        _ => {
            eprintln!("this fastboot is a stand-in and does no such thing");
            return Some(ExitCode::FAILURE);
        }
    }
    Some(ExitCode::SUCCESS)
}

/// The write tool in `work`, its words into `log`, with this program as the only `fastboot` it finds first.
pub fn tool_in(
    plan: &Plan,
    work: &Path,
    serial: &str,
    args: &[&str],
    log: &str,
) -> Result<Child, String> {
    let at = |e: std::io::Error| format!("the tool's start: {e}");
    let bin = work.join("bin");
    std::fs::create_dir_all(&bin).map_err(at)?;
    let fastboot = bin.join("fastboot");
    if !fastboot.exists() {
        let itself = std::env::current_exe().map_err(at)?;
        std::os::unix::fs::symlink(itself, &fastboot).map_err(at)?;
    }
    let log = File::create(work.join(log)).map_err(at)?;
    let home = std::env::var("HOME").unwrap_or_default();
    Command::new(&plan.tool)
        .args(args)
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", home)
        .env(SERIAL_ENV, serial)
        .env(WRITER_ENV, &plan.writer)
        .current_dir(work)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(at)?)
        .stderr(log)
        .spawn()
        .map_err(at)
}

/// W's shell and lease, with the lease of the root's start (`[install.lease.surya-root]`).
pub fn writer_image(serial: &str, address: (i64, u16)) -> Image {
    let lease = |key: &str| value(&format!("install.lease.surya-root.{key}"));
    let seconds = |key: &str| u32::try_from(int(&lease(key))).unwrap_or_default();
    Image::new(
        serial,
        image_connection(address.0, address.1, 60),
        osfact::lease::Lease {
            path: text(&lease("path")),
            reach: seconds("reach"),
            period: seconds("period"),
            hard_limit: seconds("hard_limit"),
        },
    )
}

struct Phone {
    bench: Bench,
    facts: Facts,
    image: Image,
    plan: RefCell<Plan>,
    tale: RefCell<Tale>,
    work: OnceCell<PathBuf>,
}

impl Phone {
    fn from_device(stage: Stage) -> Phone {
        let plan = plan_from_device();
        let mut bench = Bench::from_device(&format!("rehearse-the-write-{}", stage.name()));
        // the start is W, and nothing lives past W's own hard limit
        bench.facts.image = plan.writer.clone();
        bench.facts.image_sha256 = Some(plan.writer_sha256.clone());
        bench.facts.lease.hard_limit =
            u64::try_from(dev("install.lease.surya-root.hard_limit").int()).unwrap_or(4500);
        let net = dev("procedures.surya-pack-small-image.net").int();
        let port =
            u16::try_from(dev("procedures.surya-start-from-memory.shell_port").int()).unwrap_or(23);
        Phone {
            facts: bench.facts.clone(),
            image: writer_image(&bench.facts.serial, (net, port)),
            bench,
            plan: RefCell::new(plan),
            tale: RefCell::default(),
            work: OnceCell::new(),
        }
    }
}

impl TryRig for Phone {
    fn say(&self, line: &str) {
        say!("{line}");
    }
    fn keep(&self, name: &str, text: &str) -> Result<(), String> {
        self.bench.keep(name, text)
    }
    fn conditions(&self) -> Result<(), Stop> {
        let tale = &mut self.tale.borrow_mut();
        bring_to_fastboot(&self.bench, &self.facts, tale).map_err(stopped)?;
        conditions(&self.bench, &self.facts, tale).map_err(stopped)
    }
    fn start_writer(&self) -> Result<(), String> {
        self.tale.borrow_mut().started_at = Some(self.bench.seconds());
        let said = self.bench.boot()?;
        self.bench.keep("boot.txt", &said)?;
        self.image.answers(60)
    }
    fn shell(&self, command: &str, wait: u64) -> Result<String, String> {
        self.image.shell(command, wait)
    }
    fn address(&self) -> String {
        image_connection(dev("procedures.surya-pack-small-image.net").int(), 0, 0).address
    }
    fn hold(&self) -> Result<(), String> {
        self.image.hold()
    }
    fn let_go(&self) -> String {
        self.image.let_go()
    }
    fn work(&self) -> &Path {
        self.work.get_or_init(|| {
            let dir = self
                .bench
                .folder()
                .map(|f| f.path().join("work"))
                .unwrap_or_default();
            let _ = std::fs::create_dir_all(&dir);
            dir
        })
    }
    fn tool(&self, args: &[&str], log: &str) -> Result<Child, String> {
        tool_in(
            &self.plan.borrow(),
            self.work(),
            &self.facts.serial,
            args,
            log,
        )
    }
    fn has_thermometer(&self) -> bool {
        true
    }
    fn restart(&self) {
        let _ = self.image.shell(TO_FASTBOOT, 10);
    }
    fn come_home(&self, bound: u64) -> Result<(u64, Where), String> {
        let began = self.bench.seconds();
        let tale = &mut self.tale.borrow_mut();
        let at = match await_base(&self.bench, &self.facts, tale, bound, true) {
            Reached::Kept => Where::OldSystem,
            Reached::Fastboot => Where::Fastboot,
            Reached::Nothing if self.image.shell("true", 10).is_err() => Where::Unseen,
            Reached::Nothing => return Err(format!("W still answers after {bound} s")),
        };
        Ok((self.bench.seconds() - began, at))
    }
}

/// The steps of the entry file.
#[derive(Clone)]
pub struct Rehearsal {
    phone: Rc<Phone>,
    stage: Stage,
    /// nothing more may be sent to the phone
    let_be: Rc<Cell<bool>>,
}

impl Rehearsal {
    pub fn from_device(stage: Stage) -> Rehearsal {
        Rehearsal {
            phone: Rc::new(Phone::from_device(stage)),
            stage,
            let_be: Rc::default(),
        }
    }

    pub fn the_programs_are_there(&self) -> impl FnOnce() -> Result<(), String> {
        let phone = self.phone.clone();
        move || fetch_the_programs(&mut phone.plan.borrow_mut())
    }

    pub fn the_lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        let phone = self.phone.clone();
        move || lab_machine_is_ready(phone.bench.folder())
    }

    pub fn the_stage_is_walked(&self) -> impl FnOnce() -> Result<(), String> {
        let this = self.clone();
        move || {
            let plan = this.phone.plan.borrow().clone();
            let (letter, _) = course::run(this.phone.as_ref(), &plan, this.stage);
            // at g no start was made: the way to fastboot was tried, or the files were not as declared and the phone
            // is as it was. In neither does the leave step send anything
            this.let_be
                .set(letter.leaves_the_phone() || letter == Letter::G);
            (letter == Letter::A)
                .then_some(())
                .ok_or_else(|| format!("the stage ended with the letter {}", letter.letter()))
        }
    }

    /// Left at the fastboot screen, sent there by the word from an old system that answers, unless nothing more may
    /// be sent; the copies of the images are removed, what was said is kept.
    pub fn the_phone_is_left(&self) -> impl FnOnce() -> Result<(), String> {
        let this = self.clone();
        move || {
            let phone = &this.phone;
            // once only: a failed step runs this again as the way back, and nothing is sent a second time
            let left = if this.let_be.replace(true) {
                say!("  nothing is sent to the phone");
                Ok(())
            } else {
                let tale = &mut phone.tale.borrow_mut();
                bring_to_fastboot(&phone.bench, &phone.facts, tale)
                    .map(|()| say!("  the phone: at its fastboot screen, left there"))
                    .map_err(|why| format!("the phone: {}", why.why))
            };
            let set = phone.work().join("set");
            for name in ["boot.img", "rootfs.img"] {
                let _ = std::fs::remove_file(set.join(name));
            }
            left
        }
    }
}
