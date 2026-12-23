//! image-install says where its run failed only in words (no result as data), and the run's letter is read from
//! them (root_ending.rs `of_install`). Here the pinned release is run into each failure, on this machine and nowhere
//! else: stand-ins for `fastboot`, `ssh`, `nc`, `mount` and `switch_root` on its path, the image's shell a `sh` behind
//! a local port, the way back a `true`. A later release that says it otherwise fails here, not on the phone.
//!
//! Skipped where the pinned binary is not there (procedures/pack-root.rs fetches it); CI fetches it first and sets
//! IMAGE_INSTALL_REQUIRED.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use surya_steps::root_ending::{of_install, Letter};

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn device() -> toml::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
    toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn said<'a>(file: &'a toml::Value, table: &[&str], key: &str) -> &'a str {
    let mut at = file;
    for part in table {
        at = at.get(part).unwrap();
    }
    at.get(key).and_then(|v| v.as_str()).unwrap()
}

/// The pinned binary, or none where it was not fetched.
fn pinned() -> Option<PathBuf> {
    let file = device();
    let pack = ["procedures", "surya-pack-root"];
    let out = said(&file, &pack, "out");
    let home = std::env::var("HOME").unwrap();
    let path = PathBuf::from(out.replacen('~', &home, 1))
        .join(".tools")
        .join(format!(
            "image-install-{}",
            said(&file, &pack, "image_install")
        ))
        .join("image-install");
    match std::fs::read(&path) {
        Ok(bytes) if sha256(&bytes) == said(&file, &pack, "image_install_sha256") => Some(path),
        _ => {
            assert!(
                std::env::var_os("IMAGE_INSTALL_REQUIRED").is_none(),
                "{} is not the pinned image-install",
                path.display()
            );
            eprintln!("skipped: {} is not there", path.display());
            None
        }
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[derive(Clone, Copy, PartialEq)]
enum Fails {
    Nothing,
    Refused,
    NoShell,
    WrongBytes,
    NoHandOver,
    NoSshd,
    Check,
}

fn script(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    let probe = "if [ \"${1:-}\" = probe ]; then echo stand-in; exit 0; fi";
    std::fs::write(&path, format!("#!/bin/sh\n{probe}\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Each name resolves to its stand-in and runs: else the machine's own program would be called, and nothing is run.
fn stand_ins_answer(path: &str, names: &[&str]) {
    for name in names {
        let said = Command::new("sh")
            .args(["-c", "\"$0\" probe", name])
            .env("PATH", path)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&said.stdout),
            "stand-in\n",
            "{name} is not the stand-in"
        );
    }
}

/// A serial no phone has: whatever went wrong with the stand-ins, no device answers to it.
const NO_PHONE: &str = "no-phone";

/// What the pinned image-install prints when its run fails in this way.
fn run(program: &Path, fails: Fails) -> String {
    let file = device();
    let dir = std::env::temp_dir().join(format!(
        "surya-words-{}-{}",
        std::process::id(),
        fails as u8
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    std::fs::create_dir_all(dir.join("tree/sbin")).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    let at = |name: &str| dir.join(name).display().to_string();

    std::fs::write(dir.join("tree/sbin/init"), "init").unwrap();
    let tar = Command::new("tar")
        .args(["-C", &at("tree"), "-czf", &at("root.tar.gz"), "."])
        .status()
        .unwrap();
    assert!(tar.success());
    std::fs::write(dir.join("boot.img"), "ANDROID!").unwrap();
    let root = std::fs::read(dir.join("root.tar.gz")).unwrap();

    let refused =
        "echo \"Sending 'boot.img' OKAY\" >&2; echo \"Booting FAILED (remote: 'x')\" >&2; \
                   echo 'fastboot: error: Command failed' >&2; exit 1";
    script(
        &bin,
        "fastboot",
        if fails == Fails::Refused {
            refused
        } else {
            "exit 0"
        },
    );
    // the receiver's stand-in: what the server below took from the push, once it has it
    script(
        &bin,
        "nc",
        &format!(
            "n=0; while [ ! -f {0} ] && [ $n -lt 300 ]; do sleep 0.1; n=$((n+1)); done; cat {0}",
            at("received")
        ),
    );
    script(
        &bin,
        "dmesg",
        "echo 'lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt stand-in'",
    );
    // the lab machine reading the kernel log, as busybox's netstat lists it
    script(
        &bin,
        "netstat",
        "echo 'tcp 0 0 172.16.44.1:9002 172.16.44.2:40000 ESTABLISHED'",
    );
    script(&bin, "mount", "exit 0");
    script(&bin, "mountpoint", "exit 1");
    let hands_over = if fails == Fails::NoHandOver {
        "echo 'switch_root: this init stays: a reason' >&2; exit 2"
    } else {
        "exit 0"
    };
    script(&bin, "switch_root", hands_over);
    let state = if fails == Fails::Check {
        "starting"
    } else {
        "degraded"
    };
    script(&bin, "systemctl", &format!("echo {state}"));
    let ssh = if fails == Fails::NoSshd {
        "exit 255"
    } else {
        "while [ \"$1\" != -- ]; do shift; done; exec sh -c \"$3\""
    };
    script(&bin, "ssh", ssh);

    let (shell_port, push_port) = (free_port(), free_port());
    let path = format!("{}:/usr/bin:/bin", bin.display());
    stand_ins_answer(
        &path,
        &[
            "fastboot",
            "nc",
            "dmesg",
            "netstat",
            "mount",
            "mountpoint",
            "switch_root",
            "systemctl",
            "ssh",
        ],
    );
    if fails != Fails::NoShell {
        let shell = TcpListener::bind(("127.0.0.1", shell_port)).unwrap();
        let (path, cwd) = (path.clone(), dir.clone());
        std::thread::spawn(move || {
            for stream in shell.incoming().map_while(Result::ok) {
                let fd = || Stdio::from(std::os::fd::OwnedFd::from(stream.try_clone().unwrap()));
                let _ = Command::new("sh")
                    .env("PATH", &path)
                    .current_dir(&cwd)
                    .stdin(fd())
                    .stdout(fd())
                    .stderr(fd())
                    .spawn();
            }
        });
        let receiver = TcpListener::bind(("127.0.0.1", push_port)).unwrap();
        let (part, received) = (dir.join("part"), dir.join("received"));
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = receiver.accept() {
                let mut bytes = Vec::new();
                let _ = stream.read_to_end(&mut bytes);
                if fails == Fails::WrongBytes {
                    bytes.push(0);
                }
                std::fs::write(&part, bytes).unwrap();
                std::fs::rename(&part, &received).unwrap();
            }
        });
    }

    // the two lines that are declared, so that what image-install makes of them is run too
    let install = ["install", "root"];
    let receive = said(&file, &install, "receive").replace("9001", &push_port.to_string());
    let check = said(&file, &install, "check");
    let quoted = |text: &str| toml::Value::String(text.into()).to_string();
    let plan = format!(
        "[install]\ndevice = \"xiaomi-surya\"\nserial_env = \"XIAOMI_SURYA_SERIAL\"\n\
         [install.connection]\naddress = \"127.0.0.1\"\nshell_port = {shell_port}\nwait = 3\n\
         [install.root_connection]\naddress = \"127.0.0.1\"\nport = 22\nuser = \"root\"\nkey = \"/none\"\nwait = 3\n\
         [[install.image]]\nname = \"boot\"\nfile = {boot}\nsha256 = \"{boot_sum}\"\n\
         [[install.image]]\nname = \"root\"\nfile = {archive}\nsha256 = \"{root_sum}\"\ncompression = \"gzip\"\n\
         [[install.step]]\ndo = \"boot-from-ram\"\nwrite = \"boot\"\nvia = \"fastboot\"\n\
         [[install.step]]\ndo = \"push\"\nwrite = \"root\"\nvia = \"network\"\nport = {push_port}\n\
         receive = {receive}\nto = {to}\nwait = 5\n\
         [[install.step]]\ndo = \"enter\"\nwrite = \"root\"\nvia = \"shell\"\nhow = \"switch-root\"\n\
         root = {mm}\nsize_mib = 1\ncommand = \"/sbin/init\"\ncheck = {check}\ncheck_wait = 2\n\
         [install.way_back]\nvia = \"shell\"\ndo = \"reboot\"\nwait = 2\ncommand = \"true\"\n\
         root_command = \"true\"\nback_on = [\"true\"]\n",
        boot = quoted(&at("boot.img")),
        boot_sum = sha256(b"ANDROID!"),
        archive = quoted(&at("root.tar.gz")),
        root_sum = sha256(&root),
        receive = quoted(&receive),
        to = quoted(&at("pushed.tar.gz")),
        mm = quoted(&at("mm")),
        check = quoted(check),
    );
    std::fs::write(dir.join("install.toml"), plan).unwrap();
    let done = Command::new("timeout")
        .arg("60")
        .arg(program)
        .args(["run", "now", "--plan", &at("install.toml")])
        .env("PATH", &path)
        .env("XIAOMI_SURYA_SERIAL", NO_PHONE)
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(done.status.success(), fails == Fails::Nothing, "{said}");
    said
}

#[test]
fn what_the_pinned_image_install_says_is_read_to_the_letter() {
    let Some(program) = pinned() else { return };
    assert_eq!(of_install(&run(&program, Fails::Nothing)), None);
    for (fails, letter) in [
        (Fails::Refused, Letter::D),
        (Fails::NoShell, Letter::E),
        (Fails::WrongBytes, Letter::J),
        (Fails::NoHandOver, Letter::K),
        (Fails::NoSshd, Letter::L),
        (Fails::Check, Letter::N),
    ] {
        let said = run(&program, fails);
        assert_eq!(of_install(&said), Some(letter), "{said}");
    }
}
