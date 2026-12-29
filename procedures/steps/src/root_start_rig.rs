//! The real rig of `procedures/start-root-from-memory.rs` and its steps: the bootloader and the kept Debian through
//! the start from memory's own rig, image-install for the start, the push and the hand-over, the kernel log read
//! over the cable, the root over ssh. What is decided with what they say is in root_start.rs. Values come from
//! device.toml.

use crate::cable;
use crate::cpio;
use crate::default_set;
use crate::ending::{self, Tale};
use crate::from_memory::{
    await_base, conditions, kept_reading, left, nothing_answers, phone_is_this, AtFastboot, Facts,
    Reached, Rig as _,
};
use crate::from_memory_rig::{image_of, lab_machine_is_ready, Bench};
use crate::hour_notes::latest_hour;
use crate::keep::sha256_hex;
use crate::proof::{self, declared, proven, Declared};
use crate::ramdisk::DEFAULT_BOOT;
use crate::reach::{base, declared_path, manifest, run, Said};
use crate::root_ending::Letter;
use crate::root_hang;
use crate::root_hour;
use crate::root_hung;
use crate::root_power_key;
use crate::root_rebind;
use crate::root_start::{self, Held, Installed, RootFacts, RootRig, RootTale, QUESTION_S};
use crate::root_storage;
use crate::root_way_out;
use crate::to_fastboot::bring_to_fastboot;
use lpoco_attended::dev;
use std::cell::{OnceCell, RefCell};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Seconds image-install's run may take. The second image lives longer (root_hard_limit), to hold its root.
const INSTALL_S: &str = "900";

/// The sender of the kernel log, started in the image's shell. `< /dev/kmsg` is also why it lives on: the image's
/// hand-over ends every process whose standard input is a telnet terminal or the serial port.
fn sender(port: u16) -> String {
    format!("setsid nc -l -p {port} < /dev/kmsg > /dev/null 2>&1 &")
}

/// What device.toml says of this run's files and of the tools it calls.
struct Files {
    /// the second image's ramdisk, beside `image`: the image the plan boots must hold it
    ramdisk: PathBuf,
    /// the pack of the root, and the set the run copies to plan from: the pack itself, or one made beside it
    pack: PathBuf,
    set: PathBuf,
    /// the boot image of a set the run makes itself (default_set.rs); none: the pack's own
    boot: Option<PathBuf>,
    image_install: PathBuf,
    image_install_sha256: String,
    address: String,
    user: String,
    key: String,
}

/// Which image a run starts and pushes the root to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Started {
    /// the pack's own: the second image
    Second,
    /// the second image's kind under D's petter line, which falls back to the bootloader
    UnderD,
}

fn path_of(text: &str) -> PathBuf {
    declared_path(text).unwrap_or_else(|_| PathBuf::from(text))
}

impl Files {
    fn from_device(root: &Declared, started: Started) -> Files {
        let path = path_of;
        let own = |key: &str| dev(&format!("procedures.{DEFAULT_BOOT}.{key}")).text();
        let (image, name, boot) = match started {
            Started::Second => (
                // by name: procedures/check-host.rs reads it under its own
                path(&dev("procedures.surya-start-root-from-memory.image").text()),
                dev("procedures.surya-pack-small-image.root_name").text(),
                None,
            ),
            Started::UnderD => {
                let image = path(&own("root_image"));
                (image.clone(), own("root_name"), Some(image))
            }
        };
        let version = dev("procedures.surya-pack-root.image_install").text();
        Files {
            ramdisk: image.with_file_name(format!("ramdisk-{name}.gz")),
            set: match &boot {
                Some(_) => default_set::folder(&path(&root.set), &own("root_image_sha256")),
                None => path(&root.set),
            },
            pack: path(&root.set),
            boot,
            image_install: path(&dev("procedures.surya-pack-root.out").text())
                .join(".tools")
                .join(format!("image-install-{version}"))
                .join("image-install"),
            image_install_sha256: dev("procedures.surya-pack-root.image_install_sha256").text(),
            address: dev("install.root_connection.address").text(),
            user: dev("install.root_connection.user").text(),
            key: dev("install.root_connection.key").text(),
        }
    }
}

/// The proven root, or the candidate declared beside it.
pub(crate) fn declared_root() -> Declared {
    declared(&manifest()["procedures"]["surya-start-root-from-memory"])
        .unwrap_or_else(|why| panic!("{why}"))
}

/// Read from the start's own table by name, never by the running procedure's (`proc`): compare-starts reads it too.
pub(crate) fn root_facts() -> RootFacts {
    facts_of(declared_root())
}

/// The same for the proven root, whatever candidate is declared beside it.
fn proven_root() -> Declared {
    proven(&manifest()["procedures"]["surya-start-root-from-memory"])
        .unwrap_or_else(|why| panic!("{why}"))
}

fn facts_of(root: Declared) -> RootFacts {
    let file = manifest();
    let lease = &file["install"]["lease"]["surya-root"];
    let start = &file["procedures"]["surya-start-root-from-memory"];
    let text = |key: &str| {
        start[key]
            .as_str()
            .unwrap_or_else(|| panic!("[procedures.surya-start-root-from-memory] says no {key}"))
            .to_string()
    };
    let sha256 = text("image_sha256");
    RootFacts {
        image_sha256: (sha256 != "none").then_some(sha256),
        root_sha256: root.root_sha256,
        log_port: start["log_port"]
            .as_integer()
            .and_then(|p| u16::try_from(p).ok())
            .unwrap_or_else(|| {
                panic!("[procedures.surya-start-root-from-memory] says no log_port")
            }),
        lease_path: lease["path"].as_str().unwrap_or_default().to_string(),
        reach: lease["reach"]
            .as_integer()
            .and_then(|r| u64::try_from(r).ok())
            .unwrap_or_default(),
        period: lease["period"]
            .as_integer()
            .and_then(|p| u64::try_from(p).ok())
            .unwrap_or_else(|| panic!("[install.lease.surya-root] says no period")),
        set: root.set.rsplit('/').next().unwrap_or_default().to_string(),
        kept: crate::from_memory_rig::kept_sums(),
        falls_back: false,
        own_reach: None,
        gaps: crate::health::declared_gaps().unwrap_or_else(|why| panic!("{why}")),
        hold: start["hold"]
            .as_integer()
            .and_then(|h| u64::try_from(h).ok())
            .unwrap_or_else(|| panic!("[procedures.surya-start-root-from-memory] says no hold")),
    }
}

/// The second image's facts where D's petter line is the one in the started image.
fn under_d(second: RootFacts) -> RootFacts {
    let own = |key: &str| dev(&format!("procedures.{DEFAULT_BOOT}.{key}"));
    let sha256 = own("root_image_sha256").text();
    let renews = composes(&manifest(), root_start::RENEWER);
    RootFacts {
        image_sha256: (sha256 != "none").then_some(sha256),
        falls_back: true,
        own_reach: renews.then(|| u64::try_from(own("renewer_reach").int()).unwrap_or_default()),
        hold: u64::try_from(own("hold").int()).unwrap_or_default(),
        ..second
    }
}

/// Whether device.toml's composition, the one the declared root is packed from, names this part.
fn composes(device: &toml::Value, part: &str) -> bool {
    device["composition"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.get("part")?.as_array())
        .flatten()
        .any(|p| p.get("name").and_then(toml::Value::as_str) == Some(part))
}

/// The kernel log as it comes over the cable, read on a thread of its own from the image's first answer on.
struct Follower {
    log: Arc<Mutex<Vec<u8>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Follower {
    fn start(facts: Facts, port: u16) -> Follower {
        Follower::reading(move |log, stop| follow(&facts, port, log, stop))
    }

    fn of_the_hook(address: String) -> Follower {
        Follower::reading(move |log, stop| follow_the_hook(&address, log, stop))
    }

    fn reading(read: impl FnOnce(&Mutex<Vec<u8>>, &AtomicBool) + Send + 'static) -> Follower {
        let log = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (into, stopped) = (log.clone(), stop.clone());
        let thread = std::thread::spawn(move || read(&into, &stopped));
        Follower {
            log,
            stop,
            thread: Some(thread),
        }
    }

    fn so_far(&self) -> String {
        let log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&log).into_owned()
    }

    fn end(&mut self) -> String {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.so_far()
    }
}

/// The hook's sender listens once the root's shutdown has killed the image's: tried until it answers, then read to its
/// end. Its log starts at the kernel log's beginning.
fn follow_the_hook(address: &str, log: &Mutex<Vec<u8>>, stop: &AtomicBool) {
    let Ok(address) = address.parse() else {
        return;
    };
    while !stop.load(Ordering::Relaxed) {
        if let Ok(stream) = TcpStream::connect_timeout(&address, Duration::from_secs(1)) {
            read_the_log(stream, log, stop);
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn follow(facts: &Facts, port: u16, log: &Mutex<Vec<u8>>, stop: &AtomicBool) {
    let stopped = || stop.load(Ordering::Relaxed);
    let image = image_of(facts);
    while !stopped() {
        if image.answers(3).is_ok() && image.shell(&sender(port), 10).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    let address = format!("172.16.{}.1", dev_net());
    // a run that ended with no image has no link to it: each try is bounded and the end of the run stops them
    let Ok(address) = format!("{address}:{port}").parse() else {
        return;
    };
    let Some(stream) = (0..30).take_while(|_| !stopped()).find_map(|_| {
        std::thread::sleep(Duration::from_millis(500));
        TcpStream::connect_timeout(&address, Duration::from_secs(1)).ok()
    }) else {
        return;
    };
    read_the_log(stream, log, stop);
}

fn read_the_log(mut stream: TcpStream, log: &Mutex<Vec<u8>>, stop: &AtomicBool) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let mut buffer = [0u8; 4096];
    while !stop.load(Ordering::Relaxed) {
        match stream.read(&mut buffer) {
            Ok(0) => return,
            Ok(n) => log
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(&buffer[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return,
        }
    }
}

fn dev_net() -> i64 {
    manifest()["procedures"]["surya-pack-small-image"]["net"]
        .as_integer()
        .unwrap_or_default()
}

/// This run on the lab machine.
struct Real {
    bench: Rc<Bench>,
    facts: RootFacts,
    files: Files,
    /// the variable the plan takes the serial from, once the plan is made
    serial_env: OnceCell<String>,
    follower: RefCell<Option<Follower>>,
    /// of the sender the root's shutdown hook starts (`--stage hang`)
    hook_follower: RefCell<Option<Follower>>,
    /// the lab machine's time of day, in seconds, when the run began
    began: u64,
}

impl Real {
    /// The set of this run, the pack's own files under links: image-install writes its plan and its log beside the
    /// set it is given, and a pack named by its content does not change.
    fn plan_folder(&self) -> Result<PathBuf, String> {
        Ok(self.bench.folder()?.path().join("set"))
    }

    fn plan_file(&self) -> Result<PathBuf, String> {
        Ok(self.plan_folder()?.join("install.toml"))
    }

    /// The pinned image-install, only while it is the pinned one.
    fn image_install(&self) -> Result<Command, String> {
        let program = &self.files.image_install;
        let bytes = std::fs::read(program).map_err(|e| {
            format!(
                "{}: {e} (procedures/pack-root.rs fetches it)",
                program.display()
            )
        })?;
        if sha256_hex(&bytes) != self.files.image_install_sha256 {
            return Err(format!("{} is not the pinned release", program.display()));
        }
        Ok(Command::new(program))
    }

    fn said(&self, mut command: Command) -> Result<String, String> {
        command.current_dir(base()).env(
            self.serial_env.get().map_or("IMAGE_INSTALL_UNUSED", |v| v),
            &self.bench.facts.serial,
        );
        let said = run(command, "")?;
        said.ok
            .then_some(said.out)
            .ok_or_else(|| said.err.trim().to_string())
    }

    fn plan(&self) -> Result<String, String> {
        if let Some(boot) = &self.files.boot {
            let made = default_set::made(&self.files.pack, boot)?;
            if made != self.files.set {
                return Err(format!(
                    "{}: not the declared image (root_image_sha256)",
                    boot.display()
                ));
            }
        }
        let own = self.plan_folder()?;
        std::fs::create_dir_all(&own).map_err(|e| format!("{}: {e}", own.display()))?;
        let image = self.files.set.join("boot.img");
        let image = std::fs::read(&image).map_err(|e| format!("{}: {e}", image.display()))?;
        default_set::put(&self.files.set, &image, &own)?;
        let mut command = self.image_install()?;
        command
            .args(["plan", "now", "--device", "device.toml", "--set"])
            .arg(own.join("image-set.json"));
        self.said(command)?;
        let plan = std::fs::read_to_string(self.plan_file()?).map_err(|e| e.to_string())?;
        let env = toml::from_str::<toml::Value>(&plan)
            .ok()
            .and_then(|p| {
                let env = p.get("install")?.get("serial_env")?;
                env.as_str().map(String::from)
            })
            .ok_or("the plan names no variable for the serial")?;
        let _ = self.serial_env.set(env);
        Ok(plan)
    }

    fn dry_run(&self) -> Result<String, String> {
        let mut command = self.image_install()?;
        command
            .args(["run", "now", "--dry-run", "--plan"])
            .arg(self.plan_file()?);
        self.said(command)
    }

    /// The image's ramdisk is the one in the image, so that what is read of it is read of what is started.
    fn init(&self, image: &[u8]) -> Result<String, String> {
        let path = &self.files.ramdisk;
        let ramdisk = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !image.windows(ramdisk.len()).any(|w| w == ramdisk) {
            return Err(format!(
                "{} is not the second image's ramdisk",
                path.display()
            ));
        }
        let mut gzip = Command::new("gzip");
        gzip.arg("-dc").arg(path);
        let unpacked = gzip.output().map_err(|e| format!("gzip: {e}"))?;
        let init = cpio::file(&unpacked.stdout, "init")?.ok_or("the ramdisk holds no /init")?;
        Ok(String::from_utf8_lossy(init).into_owned())
    }

    fn put(&self, name: &str, text: &str) {
        if let Err(why) = self.bench.keep(name, text) {
            self.bench.say(&format!("  {name} was not kept: {why}"));
        }
    }

    /// The lab machine's own word on the cable for the time of the run.
    fn usb_log(&self) -> String {
        let mut command = Command::new("journalctl");
        command.args([
            "-k",
            "--no-pager",
            "-o",
            "short-precise",
            &format!("--since=@{}", self.began),
        ]);
        match run(command, "") {
            Ok(said) if said.ok => said.out,
            Ok(said) => said.err,
            Err(why) => why,
        }
    }
}

impl RootRig for Real {
    fn cable(&self) -> Result<cable::Cable, String> {
        let phone = self.files.address.clone();
        let route = cable::over_usb(&phone).ok_or_else(|| {
            format!("the cable is gone: no way to {phone} over a USB interface at the hold's end")
        })?;
        let mut command = Command::new("journalctl");
        command.args([
            "-u",
            "NetworkManager",
            "--no-pager",
            "-o",
            "short-precise",
            &format!("--since=@{}", self.began),
        ]);
        let said = run(command, "")?;
        said.ok
            .then_some(cable::Cable {
                journal: said.out,
                phone,
                interface: route.interface,
                own: route.own,
            })
            .ok_or_else(|| {
                format!(
                    "it cannot be told whether the cable was kept: the lab machine's journal was not read: {}",
                    said.err.trim()
                )
            })
    }

    fn seconds(&self) -> u64 {
        self.bench.seconds()
    }

    fn pause(&self, seconds: u64) {
        self.bench.pause(seconds);
    }

    fn time_of_day(&self) -> u64 {
        // a lab machine set before 1970 gives 0, which the root's answer then does not match
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    fn say(&self, line: &str) {
        self.bench.say(line);
    }

    fn keep(&self, name: &str, text: &str) {
        self.put(name, text);
    }

    fn add(&self, name: &str, text: &str) {
        if let Err(why) = self
            .bench
            .folder()
            .and_then(|folder| folder.append(name, text))
        {
            self.bench.say(&format!("  {name} was not kept: {why}"));
        }
    }

    fn renew_keeper(&self) -> Result<(), String> {
        let mut command = Command::new("timeout");
        command
            .args([
                "30",
                "lpoco",
                "lab",
                "keeper",
                "renew",
                &self.bench.facts.keeper,
            ])
            .current_dir(base());
        let said = run(command, "")?;
        said.ok
            .then_some(())
            .ok_or_else(|| format!("{}{}", said.out, said.err).trim().to_string())
    }

    fn held(&self) -> Held {
        let plan = self.plan();
        let image = plan.as_ref().map_err(Clone::clone).and_then(|plan| {
            root_start::started_image(plan, |file| {
                std::fs::read(file).map_err(|e| format!("{file}: {e}"))
            })
        });
        let archive = self.files.set.join("root.tar.gz");
        let root_sha256 = std::fs::read(&archive)
            .map(|b| sha256_hex(&b))
            .map_err(|e| format!("{}: {e}", archive.display()));
        let mut tar = Command::new("tar");
        tar.arg("-xzOf")
            .arg(&archive)
            .arg("./usr/share/osfact/composition");
        let composition = self.said(tar);
        let mut tar = Command::new("tar");
        tar.arg("-xzOf")
            .arg(&archive)
            .arg("./usr/share/osfact/packages");
        let packages = self.said(tar);
        let init = match &image {
            Ok(bytes) => self.init(bytes),
            Err(why) => Err(why.clone()),
        };
        let dry_run = match &plan {
            Ok(_) => self.dry_run(),
            Err(why) => Err(why.clone()),
        };
        Held {
            image,
            init,
            root_sha256,
            composition,
            packages,
            plan,
            dry_run,
        }
    }

    fn to_fastboot(&self, tale: &mut Tale) -> Result<(), ending::Ending> {
        bring_to_fastboot(self.bench.as_ref(), &self.bench.facts, tale)
    }

    fn conditions(&self, tale: &mut Tale) -> Result<(), ending::Ending> {
        conditions(self.bench.as_ref(), &self.bench.facts, tale)
    }

    fn install(&self) -> Installed {
        let port = self.facts.log_port;
        *self.follower.borrow_mut() = Some(Follower::start(self.bench.facts.clone(), port));
        let done = self.image_install().and_then(|install| {
            let plan = self.plan_file()?;
            let mut command = Command::new("timeout");
            command
                .args(["-k", "10", INSTALL_S, "sh", "-c"])
                .arg("exec \"$0\" run now --plan \"$1\" 2>&1")
                .arg(install.get_program())
                .arg(plan)
                .env(
                    self.serial_env.get().ok_or("no plan was made")?,
                    &self.bench.facts.serial,
                )
                .stdout(Stdio::piped());
            let mut child = command.spawn().map_err(|e| format!("image-install: {e}"))?;
            let mut output = String::new();
            if let Some(out) = child.stdout.take() {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    println!("  {line}");
                    output.push_str(&line);
                    output.push('\n');
                }
            }
            let status = child.wait().map_err(|e| format!("image-install: {e}"))?;
            Ok((status.success(), output))
        });
        let (ok, output) = done.unwrap_or_else(|why| (false, why));
        let kernel_log = self
            .follower
            .borrow()
            .as_ref()
            .map_or_else(String::new, Follower::so_far);
        let _ = std::io::stdout().flush();
        Installed {
            ok,
            output,
            kernel_log,
        }
    }

    fn in_fastboot(&self) -> bool {
        self.bench
            .serials()
            .is_ok_and(|s| s.contains(&self.bench.facts.serial))
    }

    fn phone_is_this(&self) -> Result<(), String> {
        phone_is_this(self.bench.as_ref(), &self.bench.facts)
    }

    fn restart2(&self) -> Result<Vec<u8>, String> {
        let tool = self.bench.tool();
        self.bench
            .facts
            .tool_is_declared(tool.as_deref())
            .map(<[u8]>::to_vec)
    }

    fn ask(&self, script: &str) -> Result<Said, String> {
        let mut command = Command::new("timeout");
        command
            .arg(QUESTION_S.to_string())
            .args(["ssh", "-F", "/dev/null", "-i", &self.files.key])
            .args([
                "-o",
                "IdentitiesOnly=yes",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=5",
                "-o",
                "StrictHostKeyChecking=no",
                "-o",
                "UserKnownHostsFile=/dev/null",
                "-o",
                "LogLevel=ERROR",
                "-o",
                "IdentityAgent=none",
                "-o",
                "ServerAliveInterval=2",
                "-o",
                "ServerAliveCountMax=2",
            ])
            .arg(format!("{}@{}", self.files.user, self.files.address))
            .arg("sh");
        let said = run(command, script)?;
        if said.ok {
            Ok(said)
        } else {
            Err(format!("ssh: {}", said.err.trim()))
        }
    }

    fn password_login(&self, user: &str) -> Result<(bool, String), String> {
        let mut command = Command::new("timeout");
        command
            .arg(QUESTION_S.to_string())
            .args(["ssh", "-F", "/dev/null"])
            .args([
                "-o",
                "PreferredAuthentications=password,keyboard-interactive",
                "-o",
                "PubkeyAuthentication=no",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=5",
                "-o",
                "StrictHostKeyChecking=no",
                "-o",
                "UserKnownHostsFile=/dev/null",
                "-o",
                "IdentityAgent=none",
            ])
            .arg(format!("{user}@{}", self.files.address))
            .arg("true");
        let said = run(command, "")?;
        Ok((said.ok, said.err))
    }

    fn await_base(&self, tale: &mut Tale) -> Reached {
        let facts = &self.bench.facts;
        // a root that writes its own lease lapses that far on, not as far as the run's own writes reach
        let bound = facts.back_wait + self.facts.reach.max(self.facts.own_reach.unwrap_or(0));
        await_base(self.bench.as_ref(), facts, tale, bound, true)
    }

    fn kept_uptime(&self) -> Result<u64, String> {
        let base = kept_reading(self.bench.as_ref(), &self.bench.facts)
            .ok_or("the kept Debian does not answer as itself")?;
        let said = self.bench.base(&format!(
            "{}cut -d. -f1 /proc/uptime",
            crate::speaks::guard(&base.boot)
        ))?;
        said.out
            .trim()
            .parse()
            .map_err(|_| format!("no uptime: {} {}", said.out.trim(), said.err.trim()))
    }

    fn hung_module(&self) -> Result<root_hung::Module, String> {
        let own = |key: &str| dev(&format!("procedures.surya-hung-shutdown.{key}"));
        let seconds = |key: &str| {
            u64::try_from(own(key).int()).map_err(|_| format!("{key} is no number of seconds"))
        };
        let path = path_of(&own("module").text());
        let sha256 = own("module_sha256").text();
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let is = sha256_hex(&bytes);
        if is != sha256 {
            return Err(format!(
                "the module at {} is {is}, not the declared {sha256}",
                path.display()
            ));
        }
        Ok(root_hung::Module {
            bytes,
            sha256,
            backstop_s: seconds("backstop_s")?,
            alarm_s: seconds("alarm_s")?,
        })
    }

    fn kept_runs(&self) -> Result<Vec<root_hung::KeptRun>, String> {
        let folder = self.bench.folder()?.path().to_path_buf();
        root_hung::kept_runs_in(folder.parent().ok_or("the run's folder has no parent")?)
    }

    fn ask_kept(&self, script: &str) -> Result<Said, String> {
        let base = kept_reading(self.bench.as_ref(), &self.bench.facts)
            .ok_or("the kept Debian does not answer as itself")?;
        self.bench
            .base(&format!("{}{script}", crate::speaks::guard(&base.boot)))
    }

    fn nothing_answers(&self, tale: &Tale) -> ending::Ending {
        let facts = &self.bench.facts;
        nothing_answers(self.bench.as_ref(), facts, tale, facts.back_wait)
    }

    fn leave(&self, tale: &mut Tale) -> String {
        // never sent home from fastboot: nothing on the storage is to start
        left(
            self.bench.as_ref(),
            &self.bench.facts,
            tale,
            AtFastboot::Stay,
        )
    }

    fn proven_hour(&self) -> Option<(String, String)> {
        let root = declared_root();
        let proven = root.before.map_or(root.root_sha256, |b| b.root_sha256);
        let folder = self.bench.folder().ok()?.path().to_path_buf();
        let runs = proof::kept(folder.parent()?).ok()?;
        let this = folder.file_name()?.to_string_lossy();
        latest_hour(&runs, &proven, &this).map(|(name, held)| (name.to_string(), held.to_string()))
    }

    fn hook_log(&self) -> String {
        let mut follower = self.hook_follower.borrow_mut();
        let address = format!("{}:{}", self.files.address, self.facts.log_port);
        follower
            .get_or_insert_with(|| Follower::of_the_hook(address))
            .so_far()
    }

    fn kernel_log(&self) -> String {
        self.follower
            .borrow()
            .as_ref()
            .map_or_else(String::new, Follower::so_far)
    }

    fn answers(&self) -> bool {
        // sshd is gone by then: a refused connection is the kernel's own answer
        let Ok(address) = format!("{}:22", self.files.address).parse() else {
            return false;
        };
        TcpStream::connect_timeout(&address, Duration::from_secs(1)).map_or_else(
            |e| e.kind() == std::io::ErrorKind::ConnectionRefused,
            |_| true,
        )
    }

    fn keep_the_logs(&self) {
        if let Some(follower) = self.follower.borrow_mut().as_mut() {
            self.put("kernel-stream.txt", &follower.end());
        }
        if let Some(follower) = self.hook_follower.borrow_mut().as_mut() {
            self.put("hang-stream.txt", &follower.end());
        }
        let log = self.plan_folder().map(|own| own.join("install.log"));
        if let Ok(log) = log.and_then(|log| std::fs::read_to_string(log).map_err(|e| e.to_string()))
        {
            self.put("install.log", &log);
        }
        self.put("usb.txt", &self.usb_log());
    }
}

/// The nice value in a `/proc/PID/stat` line (proc_pid_stat(5): field 19, after the name in its parentheses).
fn nice_of(stat: &str) -> Option<i32> {
    let (_, after_the_name) = stat.rsplit_once(')')?;
    after_the_name.split_whitespace().nth(16)?.parse().ok()
}

/// The host's lease writes and questions must not wait for the machine's other work: a run started under `nice` is
/// refused. image-install and ssh inherit this process's value.
fn runs_at_normal_priority(rig: &dyn RootRig) -> Result<(), String> {
    let nice = std::fs::read_to_string("/proc/self/stat")
        .ok()
        .as_deref()
        .and_then(nice_of)
        .ok_or("this run's nice value could not be read")?;
    rig.say(&format!("  this run's nice value: {nice}"));
    (nice <= 0).then_some(()).ok_or_else(|| {
        format!("the run has nice {nice}: start it without nice, the lease's writes must not wait")
    })
}

/// The steps of the entry file, and what the run has done so far.
#[derive(Clone)]
pub struct RootStart {
    real: Rc<Real>,
    tale: Rc<RefCell<RootTale>>,
    ended: Rc<OnceCell<Letter>>,
}

impl RootStart {
    /// Read at the top of main, where a dry run finds a missing key.
    pub fn from_device() -> RootStart {
        RootStart::of(declared_root(), Started::Second)
    }

    /// The three starts the stages make, for the check on the lab machine alone (procedures/check-host.rs): the
    /// declared root, the proven one, and the declared one under D's petter line. Their folder is not one
    /// compare-starts.rs reads.
    pub fn for_the_host_check() -> [RootStart; 3] {
        [
            (declared_root(), Started::Second),
            (proven_root(), Started::Second),
            (declared_root(), Started::UnderD),
        ]
        .map(|(root, started)| RootStart::in_folder(root, started, "check-host"))
    }

    /// The pack this start pushes and the image it starts, as the host check says them.
    pub fn what(&self) -> String {
        let pack = self.real.files.pack.file_name().unwrap_or_default();
        // the image started: the second image, or D: not the small one, whose sum the bench holds
        let image = self.real.facts.image_sha256.as_deref();
        let image = image.unwrap_or("none");
        let image = image.get(..12).unwrap_or(image);
        format!("set {}, image {image}", pack.to_string_lossy())
    }

    /// The run of the proven root, whatever candidate is declared beside it (`--stage hang-control`).
    pub fn of_the_proven_root() -> RootStart {
        RootStart::of(proven_root(), Started::Second)
    }

    /// The proofs of D from memory (`--stage default-...`): the declared root, a candidate where one is declared,
    /// pushed to the image of the second image's kind under D's petter line, held `[procedures.surya-default-boot]
    /// hold` seconds.
    pub fn under_the_default_petter() -> RootStart {
        RootStart::of(declared_root(), Started::UnderD)
    }

    fn of(root: Declared, started: Started) -> RootStart {
        // D's proofs keep their own folder: compare-starts.rs takes the latest starts of a root from the other one
        let folder = match started {
            Started::Second => "start-root-from-memory",
            Started::UnderD => "start-default-root-from-memory",
        };
        RootStart::in_folder(root, started, folder)
    }

    fn in_folder(root: Declared, started: Started, folder: &str) -> RootStart {
        let mut bench = Bench::from_device(folder);
        // the run waits for the kept Debian as long as the second image may live, not the small one's
        bench.facts.lease.hard_limit = manifest()["install"]["lease"]["surya-root"]["hard_limit"]
            .as_integer()
            .and_then(|s| u64::try_from(s).ok())
            .unwrap_or(bench.facts.lease.hard_limit);
        RootStart {
            real: Rc::new(Real {
                bench: Rc::new(bench),
                files: Files::from_device(&root, started),
                facts: match started {
                    Started::Second => facts_of(root),
                    Started::UnderD => under_d(facts_of(root)),
                },
                serial_env: OnceCell::new(),
                follower: RefCell::new(None),
                hook_follower: RefCell::new(None),
                began: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs()),
            }),
            tale: Rc::default(),
            ended: Rc::default(),
        }
    }

    fn step(
        &self,
        part: impl FnOnce(&dyn RootRig, &RootFacts, &mut RootTale) -> Result<(), String> + 'static,
    ) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || part(s.real.as_ref(), &s.real.facts, &mut s.tale.borrow_mut())
    }

    pub fn the_files_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_start::files_are_declared)
    }

    pub fn the_lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        let key = self.real.files.key.clone();
        let bench = self.real.bench.clone();
        self.step(move |rig, _, tale| {
            runs_at_normal_priority(rig)
                .and_then(|()| lab_machine_is_ready(bench.folder()))
                .and_then(|()| {
                    // without it the root would only be seen not to answer, after it was entered
                    std::fs::metadata(&key)
                        .map(drop)
                        .map_err(|e| format!("the root's ssh key {key}: {e}"))
                })
                .inspect_err(|why| tale.found.push((Letter::G, why.clone())))
        })
    }

    pub fn surya_is_brought_to_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _, tale| root_start::brought_to_fastboot(rig, tale))
    }

    pub fn the_phone_may_be_started(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _, tale| root_start::may_be_started(rig, tale))
    }

    pub fn the_root_is_started_and_entered(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_start::started_and_entered)
    }

    pub fn the_root_is_read(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_start::read)
    }

    pub fn the_health_check_is_run(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_start::health)
    }

    pub fn the_root_restarts_by_the_word_into_fastboot(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(root_way_out::restarted)
    }

    pub fn the_storage_is_looked_at(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_storage::looked_at)
    }

    pub fn the_power_key_is_pressed_short(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_power_key::short)
    }

    /// `with_part`: the stage is about the root that has the part.
    pub fn the_root_is_the_one_the_hang_stage_asks(
        &self,
        with_part: bool,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |_, _, tale| root_hang::root_fits(tale, with_part))
    }

    pub fn the_hook_is_put_into_the_root(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hang::hook_put)
    }

    pub fn the_restart_hangs_and_the_kept_debian_is_back(
        &self,
        with_part: bool,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts, tale| root_hang::restarted(rig, facts, tale, with_part))
    }

    pub fn the_known_case_is_seen(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(|rig, _, tale| root_hung::the_known_case_is_seen(rig, tale))
    }

    pub fn the_module_is_armed_in_the_root(
        &self,
        verb: root_hung::Course,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts, tale| root_hung::armed(rig, facts, tale, verb))
    }

    pub fn the_shutdown_hangs_and_the_kept_debian_is_back(
        &self,
        verb: root_hung::Course,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts, tale| root_hung::shutdown_hangs(rig, facts, tale, verb))
    }

    pub fn the_touch_driver_is_bound_again_and_again(
        &self,
        control: bool,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(move |rig, facts, tale| root_rebind::rebound(rig, facts, tale, control))
    }

    pub fn the_root_is_held_for_the_hour(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::held)
    }

    pub fn the_health_check_is_run_again_at_the_end(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::health_at_the_end)
    }

    pub fn the_cable_kept_its_address(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::cable_kept)
    }

    pub fn a_password_login_is_refused(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::passwords_refused)
    }

    pub fn the_lease_lapses_and_surya_is_in_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::lapsed_into_fastboot)
    }

    pub fn the_petter_is_killed_and_surya_is_in_fastboot(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(root_way_out::petter_killed)
    }

    pub fn the_lease_lapses_and_the_kept_debian_is_back(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        self.step(root_hour::lapsed)
    }

    fn end(&self) -> Letter {
        *self.ended.get_or_init(|| {
            let mut tale = self.tale.borrow_mut();
            root_way_out::renewing_stopped(self.real.as_ref(), &self.real.facts, &mut tale);
            root_start::end_of_run(self.real.as_ref(), &mut tale)
        })
    }

    /// The last step of a run whose steps all passed: it passes only when the outcome is (a).
    pub fn the_phone_is_left_and_the_outcome_written(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || match s.end() {
            Letter::A => Ok(()),
            letter => Err(format!(
                "the run ended with ({}), said above",
                letter.letter()
            )),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nice_value_is_read_from_the_stat_line() {
        // /proc/self/stat of `cat`, on the lab machine, 2026-12-23: from its shell, and under `nice -n 40`
        let shell = "298691 (cat) R 298653 298653 298653 0 -1 4194304 137 0 0 0 0 0 0 0 12 -8 1 0 7622226 7118848 612";
        let niced = "298692 (cat) R 298653 298653 298653 0 -1 4194304 465 0 0 0 0 0 0 0 39 19 1 0 7622226 7118848 601";
        assert_eq!(nice_of(shell), Some(-8));
        assert_eq!(nice_of(niced), Some(19));
        assert_eq!(nice_of("1 (a) b) S 0"), None);
    }

    #[test]
    fn the_sender_of_the_log_is_not_ended_by_the_hand_over() {
        // the hand-over ends what reads a terminal (lab-tools bringup/src/handover/pid1.sh): this reads the log
        assert!(sender(9002).contains("< /dev/kmsg "));
        assert!(sender(9002).starts_with("setsid "));
    }
}
