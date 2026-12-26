//! The virtual machine an image of ours is started on, as research/surya-starts-from-boot/2026-12-24-way-to-fastboot
//! rehearsed it: the kept kernel, the image's ramdisk, the disks as USB (UAS, 4096-byte sectors, discard), an e1000
//! card as `usb0` and a PCI serial port as the watchdog. The case's folder is the working folder, so that the control
//! socket's path stays short.

use crate::facts::Facts;
use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const QEMU_STORE: &str = "-qemu-11.1.2";
/// What the machine lacks and the phone has, laid over the ramdisk; the rehearsal's own file.
const PETTER_WRAPPER: &str = include_str!(
    "../../../research/surya-starts-from-boot/2026-12-24-way-to-fastboot/petter-wrapper"
);

/// The pinned QEMU of the rehearsal.
pub fn qemu() -> Result<PathBuf, String> {
    std::fs::read_dir("/nix/store")
        .map_err(|e| format!("/nix/store: {e}"))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .find(|path| {
            path.to_string_lossy().ends_with(QEMU_STORE)
                && path.join("bin/qemu-system-aarch64").is_file()
        })
        .map(|path| path.join("bin/qemu-system-aarch64"))
        .ok_or_else(|| format!("no QEMU in /nix/store/*{QEMU_STORE}"))
}

/// The ramdisk inside an Android boot image of header version 0.
pub fn ramdisk_of(image: &[u8]) -> Result<&[u8], String> {
    let word = |at: usize| -> Option<usize> {
        Some(u32::from_le_bytes(image.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    let found = || -> Option<&[u8]> {
        if !image.starts_with(b"ANDROID!") || word(40)? != 0 {
            return None;
        }
        let (kernel, ramdisk, page) = (word(8)?, word(16)?, word(36)?);
        let from = page.checked_mul(1 + kernel.div_ceil(page.max(1)))?;
        image.get(from..from.checked_add(ramdisk)?)
    };
    found().ok_or_else(|| "not a boot image of header version 0".into())
}

fn done(command: &mut Command) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{command:?}: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{command:?}: {status}"))
}

/// `command` with `input` on its standard input and its output into `out`.
fn filtered(command: &mut Command, input: &Path, out: &Path) -> Result<(), String> {
    let read = File::open(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let write = File::create(out).map_err(|e| format!("{}: {e}", out.display()))?;
    done(command.stdin(read).stdout(write))
}

/// Programs laid over the image's own of the same name, in the harness's copy alone: the image file is untouched.
#[derive(Default, Clone, Copy)]
pub struct Others<'a> {
    pub petter: Option<&'a Path>,
    pub finder: Option<&'a Path>,
    /// the gadget's `UDC` reads as bound: the machine has no USB controller, and D enters no root without one
    pub gadget_stands_in: bool,
}

/// Laid before the wrapper's own lines: once the init has made the gadget, its `UDC` holds a name.
const GADGET_STAND_IN: &str = "( u=/sys/kernel/config/usb_gadget/g1/UDC; while [ ! -e $u ]; do sleep 1; done
echo stand-in > /tmp/udc && mount --bind /tmp/udc $u && echo 'VM: the gadget reads as bound, a stand-in' > /dev/kmsg ) &
";

/// The image's own ramdisk with the machine's part laid over it: `NAME.ramdisk` in `dir`.
pub fn ramdisk(
    dir: &Path,
    name: &str,
    image: &Path,
    modules: &Path,
    others: Others,
) -> Result<PathBuf, String> {
    let io = |e: std::io::Error| format!("{name}'s ramdisk: {e}");
    let bytes = std::fs::read(image).map_err(io)?;
    let base = dir.join(format!("{name}.base"));
    std::fs::write(&base, ramdisk_of(&bytes)?).map_err(io)?;

    let over = dir.join(format!("{name}.over"));
    let lib = over.join("lib/modules");
    std::fs::create_dir_all(&lib).map_err(io)?;
    std::fs::create_dir_all(over.join("bin")).map_err(io)?;
    let cpio = dir.join(format!("{name}.cpio"));
    filtered(Command::new("gzip").arg("-dc"), &base, &cpio)?;
    let read = File::open(&cpio).map_err(io)?;
    done(
        Command::new("cpio")
            .args(["-i", "--quiet", "modules.list", "bin/lpoco-lease-petter"])
            .current_dir(&over)
            .stdin(read),
    )?;
    // the released petter stays as it is, behind the wrapper that gives it its stand-ins
    std::fs::rename(
        over.join("bin/lpoco-lease-petter"),
        over.join("bin/petter.real"),
    )
    .map_err(io)?;
    let wrapper = over.join("bin/lpoco-lease-petter");
    let text = match PETTER_WRAPPER.split_once('\n') {
        Some((shebang, rest)) if others.gadget_stands_in => {
            format!("{shebang}\n{GADGET_STAND_IN}{rest}")
        }
        _ => PETTER_WRAPPER.to_string(),
    };
    std::fs::write(&wrapper, text).map_err(io)?;
    let mut programs = vec!["bin/lpoco-lease-petter", "bin/petter.real"];
    if let Some(petter) = others.petter {
        std::fs::copy(petter, over.join("bin/petter.real")).map_err(io)?;
    }
    if let Some(finder) = others.finder {
        std::fs::copy(finder, over.join("bin/lpoco-root-finder")).map_err(io)?;
        programs.push("bin/lpoco-root-finder");
    }
    for program in &programs {
        done(Command::new("chmod").arg("755").arg(over.join(program)))?;
    }
    // the disks' driver: the kept kernel has it as modules
    let extra = ["usb-storage.ko.zst", "uas.ko.zst"];
    done(
        Command::new("tar")
            .arg("-xzf")
            .arg(modules)
            .args(["--transform", "s,.*/,,", "--wildcards", "-C"])
            .arg(&lib)
            .args(extra.map(|m| format!("*/{m}"))),
    )?;
    let list = over.join("modules.list");
    let mut text = std::fs::read_to_string(&list).map_err(io)?;
    for module in extra {
        text.push_str(&format!("/lib/modules/{module}\n"));
    }
    std::fs::write(&list, text).map_err(io)?;

    let names = dir.join(format!("{name}.names"));
    let mut listed = programs.join("\n");
    listed.push_str("\nmodules.list\nlib/modules/usb-storage.ko.zst\nlib/modules/uas.ko.zst\n");
    std::fs::write(&names, listed).map_err(io)?;
    let overlay = dir.join(format!("{name}.overlay"));
    filtered(
        Command::new("cpio")
            .args(["-o", "-H", "newc", "--quiet", "-R", "0:0"])
            .current_dir(&over),
        &names,
        &overlay,
    )?;
    let packed = dir.join(format!("{name}.overlay.gz"));
    filtered(Command::new("gzip").arg("-c"), &overlay, &packed)?;

    let mut whole = std::fs::read(&base).map_err(io)?;
    whole.extend(std::fs::read(&packed).map_err(io)?);
    let out = dir.join(format!("{name}.ramdisk"));
    std::fs::write(&out, whole).map_err(io)?;
    std::fs::remove_dir_all(&over).map_err(io)?;
    for part in [base, cpio, names, overlay, packed] {
        std::fs::remove_file(part).map_err(io)?;
    }
    Ok(out)
}

/// One LUN as the machine serves it.
pub struct Drive {
    pub file: PathBuf,
    /// bytes a second both ways, none for as fast as it goes
    pub rate: Option<u64>,
    /// the write that touches this byte of the file is answered with an error
    pub refuses_at: Option<u64>,
}

impl Drive {
    /// QEMU's `-drive` for it as the drive of that number.
    pub fn argument(&self, number: usize) -> String {
        let file = self.file.display();
        let mut argument = format!("if=none,id=d{number},format=raw,discard=unmap");
        match self.refuses_at {
            Some(at) => argument.push_str(&format!(
                ",file.driver=blkdebug,file.image.driver=file,file.image.filename={file},file.inject-error.0.event=write_aio,file.inject-error.0.sector={},file.inject-error.0.errno=5",
                at / 512
            )),
            None => argument.push_str(&format!(",file={file}")),
        }
        if let Some(rate) = self.rate {
            argument.push_str(&format!(",throttling.bps-total={rate}"));
        }
        argument
    }
}

/// What one LUN was asked since the machine started.
#[derive(Debug, Default, Clone, Copy)]
pub struct Counters {
    pub read_bytes: u64,
    pub written_bytes: u64,
    pub write_requests: u64,
    pub discard_requests: u64,
}

struct Control {
    socket: BufReader<UnixStream>,
}

impl Control {
    fn open(path: &str) -> Result<Control, String> {
        let until = Instant::now() + Duration::from_secs(30);
        let stream = loop {
            match UnixStream::connect(path) {
                Ok(stream) => break stream,
                Err(e) if Instant::now() > until => return Err(format!("QEMU's control: {e}")),
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .map_err(|e| format!("QEMU's control: {e}"))?;
        let mut control = Control {
            socket: BufReader::new(stream),
        };
        control.ask(&json!({"execute": "qmp_capabilities"}))?;
        Ok(control)
    }

    fn ask(&mut self, what: &Value) -> Result<Value, String> {
        let gone = |e: std::io::Error| format!("QEMU's control: {e}");
        self.socket
            .get_mut()
            .write_all(format!("{what}\n").as_bytes())
            .map_err(gone)?;
        loop {
            let mut line = String::new();
            if self.socket.read_line(&mut line).map_err(gone)? == 0 {
                return Err("QEMU's control is closed".into());
            }
            let mut answer: Value =
                serde_json::from_str(&line).map_err(|e| format!("QEMU's control: {e}"))?;
            // the greeting and events are not answers
            if answer.get("return").is_some() {
                return Ok(answer["return"].take());
            }
            if answer.get("error").is_some() {
                return Err(format!("QEMU refused: {answer}"));
            }
        }
    }
}

/// A started machine; dropped, it is killed.
pub struct Machine {
    child: Child,
    control: Control,
    console: PathBuf,
    drives: usize,
}

impl Machine {
    /// Start `NAME` from `ramdisk` on the drives, in the current folder.
    pub fn start(
        facts: &Facts,
        name: &str,
        ramdisk: &Path,
        drives: &[Drive],
    ) -> Result<Machine, String> {
        let console = PathBuf::from(format!("{name}.console"));
        let control = format!("{name}.qmp");
        let mut command = Command::new(qemu()?);
        command
            .args([
                "-M",
                "virt",
                "-cpu",
                "cortex-a76",
                "-smp",
                "4",
                "-m",
                "2048",
            ])
            .args(["-no-reboot", "-display", "none", "-monitor", "none"])
            .arg("-kernel")
            .arg(&facts.kernel)
            .arg("-initrd")
            .arg(ramdisk)
            .args(["-append", &format!("console=ttyAMA0 {}", facts.cmdline)])
            .args(["-serial", &format!("file:{}", console.display())])
            .args(["-chardev", &format!("file,id=w,path={name}.pets")])
            .args(["-device", "pci-serial,chardev=w"])
            .args(["-netdev", "tap,id=n,ifname=tap0,script=no,downscript=no"])
            .args(["-device", "e1000,netdev=n"])
            .args(["-qmp", &format!("unix:{control},server=on,wait=off")])
            .args(["-device", "qemu-xhci", "-device", "usb-uas,id=uas"]);
        for (number, drive) in drives.iter().enumerate() {
            command.args(["-drive", &drive.argument(number)]).args([
                "-device",
                &format!(
                    "scsi-hd,bus=uas.0,lun={number},drive=d{number},logical_block_size=4096,physical_block_size=4096"
                ),
            ]);
        }
        let errors = File::create(format!("{name}.qemu")).map_err(|e| format!("{name}: {e}"))?;
        let child = command
            .stdin(Stdio::null())
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("QEMU: {e}"))?;
        let control = Control::open(&control);
        let mut machine = match control {
            Ok(control) => Machine {
                child,
                control,
                console,
                drives: drives.len(),
            },
            Err(why) => {
                let mut child = child;
                let _ = child.kill();
                let _ = child.wait();
                let said = std::fs::read_to_string(format!("{name}.qemu")).unwrap_or_default();
                return Err(format!("{why}: {said}"));
            }
        };
        if machine.ended() {
            return Err(format!("{name}'s machine ended at once"));
        }
        Ok(machine)
    }

    pub fn ended(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    /// Stand still (processors, clocks and disks), or go on.
    pub fn stands_still(&mut self, still: bool) -> Result<(), String> {
        let word = if still { "stop" } else { "cont" };
        self.control.ask(&json!({ "execute": word })).map(|_| ())
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Whether it ends by itself within the time.
    pub fn ends_within(&mut self, time: Duration) -> bool {
        let until = Instant::now() + time;
        while !self.ended() {
            if Instant::now() > until {
                return false;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        true
    }

    /// Each drive's counters; none once the machine is gone.
    pub fn counters(&mut self) -> Option<Vec<Counters>> {
        let stats = self
            .control
            .ask(&json!({"execute": "query-blockstats"}))
            .ok()?;
        let mut found = vec![Counters::default(); self.drives];
        for drive in stats.as_array()? {
            let number: Option<usize> = drive["device"]
                .as_str()
                .and_then(|d| d.strip_prefix('d'))
                .and_then(|n| n.parse().ok());
            let Some(counters) = number.and_then(|n| found.get_mut(n)) else {
                continue;
            };
            let value = |key: &str| drive["stats"][key].as_u64().unwrap_or(0);
            *counters = Counters {
                read_bytes: value("rd_bytes"),
                written_bytes: value("wr_bytes"),
                write_requests: value("wr_operations"),
                discard_requests: value("unmap_operations"),
            };
        }
        Some(found)
    }

    pub fn console(&self) -> String {
        std::fs::read(&self.console)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default()
    }

    /// Wait until `found` finds it in the console, the machine still running.
    pub fn console_shows<T>(
        &mut self,
        time: Duration,
        found: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let until = Instant::now() + time;
        loop {
            let ended = self.ended();
            if let Some(it) = found(&self.console()) {
                return Some(it);
            }
            if ended || Instant::now() > until {
                return None;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        self.kill();
    }
}
