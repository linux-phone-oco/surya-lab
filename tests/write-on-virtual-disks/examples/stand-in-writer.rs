//! THE STAND-IN WRITER, as a program the harness can be given with `--tool`. It is NOT the write tool and proves
//! nothing about it: it proves that the harness's machinery (the cuts, the lapse, the refusals, the read-back seen)
//! does its work. Used only by tests/machine.rs. It takes the tool's words (`plan now`, `run now --partition`).
//!
//! It writes ONLY the virtual disk files `lun*.img` of the folder it is run in, from the host, and refuses anything
//! that is not such a file: it holds no command that could write a device or a phone. Of the virtual machine it
//! asks only reads, over the writer's shell: the partition past the page cache, as a read-back does.

#[path = "../tests/standin/mod.rs"]
mod standin;

use rustix::fs::{fallocate, FallocateFlags};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use write_vm::disk::SECTOR;
use write_vm::facts::sha256_hex;
use write_vm::states::labelled;

const CHUNK: usize = 1 << 20;
/// Between two chunks, so that a moment lasts long enough to be caught.
const PAUSE: Duration = Duration::from_millis(150);

struct Write_ {
    name: String,
    file: Vec<u8>,
    lun: PathBuf,
    offset: u64,
    bytes: u64,
    discard: bool,
}

struct Writer {
    dir: PathBuf,
    address: SocketAddr,
}

fn text<'a>(table: &'a toml::Value, key: &str) -> Result<&'a str, String> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("no {key}"))
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

/// The file a table names, if it has the sum it says.
fn named_file(table: &toml::Value) -> Result<Vec<u8>, String> {
    let path = text(table, "file")?;
    let bytes = read(path)?;
    if sha256_hex(&bytes) != text(table, "sha256")? {
        return Err(format!("{path} is not the file named"));
    }
    Ok(bytes)
}

/// Every partition of that name on the virtual disks of this folder: the disk, where, how long.
fn partitions(dir: &Path, name: &str) -> Result<Vec<(PathBuf, u64, u64)>, String> {
    let mut found = Vec::new();
    for number in 0.. {
        let lun = dir.join(format!("lun{number}.img"));
        if !lun.is_file() {
            break;
        }
        let said = Command::new("sfdisk")
            .args(["--json", "--sector-size", &SECTOR.to_string()])
            .arg(&lun)
            .output()
            .map_err(|e| format!("sfdisk: {e}"))?;
        let json: serde_json::Value =
            serde_json::from_slice(&said.stdout).map_err(|e| format!("sfdisk: {e}"))?;
        for p in json["partitiontable"]["partitions"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if p["name"] == name {
                let at = |key: &str| p[key].as_u64().map(|n| n * SECTOR).ok_or("sfdisk");
                found.push((lun.clone(), at("start")?, at("size")?));
            }
        }
    }
    Ok(found)
}

/// The declared partition as it lies on the disks, with the set's image for it: one of the name, of the size.
fn target(dir: &Path, set: &Path, declared: &toml::Value) -> Result<Write_, String> {
    let name = text(declared, "partlabel")?;
    let write = text(declared, "write")?;
    let size = declared
        .get("size")
        .and_then(toml::Value::as_integer)
        .and_then(|n| u64::try_from(n).ok())
        .ok_or("no size")?;
    let found = partitions(dir, name)?;
    let [(lun, offset, bytes)] = &found[..] else {
        return Err(format!("{} partitions are named {name}", found.len()));
    };
    if *bytes != size {
        return Err(format!("{name} is {bytes} bytes, not {size}"));
    }
    let listed: serde_json::Value = serde_json::from_slice(&read(&set.display().to_string())?)
        .map_err(|e| format!("the set: {e}"))?;
    let image = listed["files"]
        .as_array()
        .and_then(|files| files.iter().find(|f| f["name"] == write))
        .ok_or_else(|| format!("the set has no {write}"))?;
    let path = set.with_file_name(image["filename"].as_str().ok_or("no filename")?);
    let file = read(&path.display().to_string())?;
    if image["sha256"].as_str() != Some(&sha256_hex(&file)) {
        return Err(format!("{} is not the set's", path.display()));
    }
    if file.len() as u64 > *bytes {
        return Err(format!("the file does not fit {name}"));
    }
    if let Some(label) = declared.get("ext4_label").and_then(toml::Value::as_str) {
        if !labelled(&file, label) {
            return Err(format!(
                "{write} is not an ext4 filesystem labelled {label}"
            ));
        }
    }
    Ok(Write_ {
        name: name.into(),
        file,
        lun: lun.clone(),
        offset: *offset,
        bytes: *bytes,
        discard: declared
            .get("discard")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false),
    })
}

impl Writer {
    /// Like a tool on a cable: nothing more is written once the writer does not answer.
    fn still_answers(&self) -> Result<(), String> {
        TcpStream::connect_timeout(&self.address, Duration::from_secs(2))
            .map(|_| ())
            .map_err(|e| format!("the writer is gone: {e}"))
    }

    fn put(&self, write: &Write_, at: u64, bytes: &[u8]) {
        standin::write_at(&self.dir, &write.lun, write.offset + at, bytes);
    }

    fn write(&self, write: &Write_) -> Result<(), String> {
        self.still_answers()?;
        let head = CHUNK.min(write.file.len());
        self.put(write, 0, &vec![0; head]);
        if write.discard {
            let lun = std::fs::OpenOptions::new()
                .write(true)
                .open(&write.lun)
                .map_err(|e| format!("{}: {e}", write.lun.display()))?;
            fallocate(
                &lun,
                FallocateFlags::PUNCH_HOLE | FallocateFlags::KEEP_SIZE,
                write.offset,
                write.bytes,
            )
            .map_err(|e| format!("discard: {e}"))?;
        }
        for (number, chunk) in write.file[head..].chunks(CHUNK).enumerate() {
            std::thread::sleep(PAUSE);
            self.still_answers()?;
            self.put(write, (head + number * CHUNK) as u64, chunk);
        }
        std::thread::sleep(PAUSE);
        self.still_answers()?;
        self.put(write, 0, &write.file[..head]);
        Ok(())
    }

    /// One line of the writer's shell, answered; only ever a read.
    fn ask(&self, line: &str) -> Result<String, String> {
        let gone = |e: std::io::Error| format!("the writer's shell: {e}");
        let mut shell =
            TcpStream::connect_timeout(&self.address, Duration::from_secs(5)).map_err(gone)?;
        shell
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(gone)?;
        // the word that ends the answer is written apart, so that the shell's echo of the line is not it
        shell
            .write_all(format!("{line}; echo AN''SWERED\n").as_bytes())
            .map_err(gone)?;
        let (mut said, mut some) = (String::new(), [0u8; 4096]);
        let until = Instant::now() + Duration::from_secs(120);
        while !said.contains("ANSWERED") {
            if Instant::now() > until {
                return Err(format!("no answer to {line}: {said}"));
            }
            match shell.read(&mut some) {
                Ok(0) => return Err(format!("the shell closed: {said}")),
                Ok(n) => said.push_str(&String::from_utf8_lossy(&some[..n])),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(gone(e)),
            }
        }
        Ok(said)
    }

    /// The written length of the partition read from the disk itself.
    fn read_back(&self, write: &Write_) -> Result<(), String> {
        let (name, len) = (&write.name, write.file.len());
        self.ask(&format!(
            "sync; echo 3 > /proc/sys/vm/drop_caches; \
             d=$(grep -lx PARTNAME={name} /sys/class/block/*/uevent); d=${{d%/uevent}}; \
             head -c {len} /dev/${{d##*/}} > /dev/null"
        ))
        .map(|_| ())
    }
}

fn parsed(path: &str) -> Result<toml::Value, String> {
    toml::from_str(&String::from_utf8_lossy(&read(path)?)).map_err(|e| format!("{path}: {e}"))
}

/// `plan now`: what was handed, noted beside the set.
fn plan(device: &str, set: &str) -> Result<(), String> {
    let file = Path::new(set).with_file_name("install-write.toml");
    let mut made = toml::Table::new();
    made.insert("device".into(), toml::Value::String(device.into()));
    made.insert("set".into(), toml::Value::String(set.into()));
    std::fs::write(&file, made.to_string()).map_err(|e| format!("{}: {e}", file.display()))
}

/// `run now --partition`: every check before any write, then that one partition.
fn run(plan: &str, asked: &str) -> Result<(), String> {
    let made = parsed(plan)?;
    let device = parsed(text(&made, "device")?)?;
    let set = PathBuf::from(text(&made, "set")?);
    let write = &device["install"]["partition_write"];
    let connection = &device["install"]["connection"];
    let port = connection["shell_port"]
        .as_integer()
        .ok_or("no shell_port")?;
    let writer = Writer {
        dir: std::env::current_dir().map_err(|e| e.to_string())?,
        address: format!("{}:{port}", text(connection, "address")?)
            .parse()
            .map_err(|e| format!("the writer's address: {e}"))?,
    };
    for way_back in write["way_back_files"].as_array().ok_or("no way back")? {
        named_file(way_back)?;
    }
    let allowed = write["allow"].as_array().ok_or("no allow-list")?;
    let declared = write["partition"].as_array().ok_or("no partition")?;
    for partition in declared {
        let name = text(partition, "partlabel")?;
        if !allowed.iter().any(|a| a.as_str() == Some(name)) {
            return Err(format!("{name} is not on the allow-list"));
        }
    }
    let at = declared
        .iter()
        .position(|p| text(p, "partlabel") == Ok(asked))
        .ok_or_else(|| format!("no partition {asked} is declared"))?;
    let this = target(&writer.dir, &set, &declared[at])?;
    let writer_file = text(&write["writer"], "file")?;
    if this.file == read(writer_file)? {
        return Err("the writer's own image is not written".into());
    }
    for earlier in &declared[..at] {
        let before = target(&writer.dir, &set, earlier)?;
        let there = std::fs::File::open(&before.lun)
            .and_then(|f| {
                use std::os::unix::fs::FileExt;
                let mut bytes = vec![0; before.file.len()];
                f.read_exact_at(&mut bytes, before.offset).map(|()| bytes)
            })
            .map_err(|e| format!("{}: {e}", before.lun.display()))?;
        if there != before.file {
            return Err(format!("{} does not hold its image", before.name));
        }
    }
    // as the tool does: the start from memory, which the harness's stand-in fastboot takes as done
    let serial = std::env::var("XIAOMI_SURYA_SERIAL").map_err(|e| e.to_string())?;
    Command::new("fastboot")
        .args(["-s", &serial, "boot", writer_file])
        .status()
        .map_err(|e| format!("fastboot: {e}"))?;
    writer
        .write(&this)
        .and_then(|()| writer.read_back(&this))
        .map_err(|why| format!("writing {asked} failed, it is not proven: {why}"))
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["plan", "now", "--device", device, "--set", set] => plan(device, set),
        ["run", "now", "--plan", plan, "--partition", partition] => run(plan, partition),
        _ => Err("stand-in-writer plan now|run now".into()),
    };
    if let Err(why) = done {
        eprintln!("stand-in writer: {why}");
        std::process::exit(1);
    }
}
