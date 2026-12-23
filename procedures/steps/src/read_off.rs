//! What only the phone holds, read off it: every script only reads, and every answer travels as base64 so that
//! bytes arrive as they are. A partition is hashed on the phone and here, and kept as read only when the two are equal.

use crate::keep::{sha256_hex, Folder, Report};
use crate::reach::{Phone, Said};
use base64::Engine;

/// One thing to read off.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// one file, byte for byte
    File { name: String, path: String },
    /// files and folders, as a gzipped tar; those that are not there are left out
    Tree { name: String, paths: Vec<String> },
    /// what a few reading commands print
    Text { name: String, commands: String },
    /// a partition by its name in the partition table, byte for byte
    Partition { name: String },
}

impl Piece {
    pub fn file_name(&self) -> String {
        match self {
            Piece::File { name, .. } => name.clone(),
            Piece::Tree { name, .. } => format!("{name}.tar.gz"),
            Piece::Text { name, .. } => format!("{name}.txt"),
            Piece::Partition { name } => format!("{name}.img"),
        }
    }
}

/// The places on the old system, as device.toml says them.
pub struct Places {
    pub own_number: String,
    pub connections: Vec<String>,
    pub host_keys: Vec<String>,
    pub sensor_registry: Vec<String>,
    pub health_reports: Vec<String>,
    pub journal: Vec<String>,
    pub crash_logs: Vec<String>,
    pub partitions: Vec<String>,
}

pub fn words(list: &str) -> Vec<String> {
    list.split_whitespace().map(str::to_string).collect()
}

/// Everything docs' research surya-on-debian ("What the wipe would lose, read off first") lists.
pub fn pieces(p: &Places) -> Vec<Piece> {
    let tree = |name: &str, paths: &[String]| Piece::Tree {
        name: name.into(),
        paths: paths.to_vec(),
    };
    let text = |name: &str, commands: &str| Piece::Text {
        name: name.into(),
        commands: commands.into(),
    };
    // the calibration partitions first: they are what a cut link or a full memory must not cost
    let mut all = vec![Piece::File {
        name: "own-number".into(),
        path: p.own_number.clone(),
    }];
    all.extend(
        p.partitions
            .iter()
            .map(|n| Piece::Partition { name: n.clone() }),
    );
    all.extend([
        tree("connections", &p.connections),
        tree("ssh", &p.host_keys),
        tree("sensor-registry", &p.sensor_registry),
        tree("health-reports", &p.health_reports),
        tree("journal", &p.journal),
        tree("crash-logs", &p.crash_logs),
        text(
            "packages",
            "apk info -v 2>/dev/null || dpkg-query -W 2>/dev/null\necho '== world'\ncat /etc/apk/world 2>/dev/null",
        ),
        text(
            "enabled-units",
            "systemctl list-unit-files --state=enabled --no-pager\necho '== user units'\n\
             systemctl --global list-unit-files --state=enabled --no-pager",
        ),
        // only what is mounted already is read: this program mounts nothing
        text(
            "efi-partition",
            "awk '$3 == \"vfat\" { print $2 }' /proc/mounts | while read -r m; do\n\
             echo \"== $m\"\nfind \"$m\" -type f -exec sha256sum {} +\ncat \"$m/loader/loader.conf\" 2>/dev/null\ndone",
        ),
        text(
            "panel",
            "tr '\\0' '\\n' < /proc/device-tree/model\necho\n\
             find /proc/device-tree/ -path '*panel@*' -name compatible | while read -r f; do tr '\\0' '\\n' < \"$f\"; done",
        ),
        // every command that could read standard input is kept off it: the script arrives there
        text(
            "addresses",
            "for d in /sys/class/net/*; do echo \"${d##*/} $(cat $d/address)\"; done\n\
             for f in /sys/class/ieee80211/*/macaddress; do echo \"$f $(cat $f)\"; done\n\
             timeout 10 bluetoothctl show </dev/null 2>/dev/null",
        ),
        text(
            "system",
            "uname -a\ncat /etc/os-release /proc/cmdline /proc/partitions /proc/mounts /etc/fstab\n\
             ls -l /dev/disk/by-partlabel",
        ),
    ]);
    all
}

/// A word put into a script: device.toml's paths and names are plain, and one that is not is refused.
fn plain(word: &str) -> Result<&str, String> {
    let ok = !word.is_empty()
        && !word.starts_with('-')
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c));
    ok.then_some(word)
        .ok_or_else(|| format!("not a plain path or name: {word:?}"))
}

fn file_script(path: &str) -> Result<String, String> {
    let path = plain(path)?;
    Ok(format!(
        "[ -f {path} ] || {{ echo {ABSENT} >&2; exit 3; }}\nbase64 < {path}\n"
    ))
}

fn tree_script(paths: &[String]) -> Result<String, String> {
    let mut rel = Vec::new();
    for p in paths {
        rel.push(plain(p)?.trim_start_matches('/'));
    }
    Ok(format!(
        "cd / || exit 1\nset --\nfor p in {}; do [ -e \"$p\" ] && set -- \"$@\" \"$p\"; done\n\
         [ $# -gt 0 ] || {{ echo {ABSENT} >&2; exit 3; }}\n\
         {{ tar -cf - \"$@\"; echo \"{TAR_STATUS}$?\" >&2; }} | gzip -1 | base64\n",
        rel.join(" ")
    ))
}

fn partition_script(name: &str, command: &str) -> Result<String, String> {
    let name = plain(name)?;
    let dev = format!("/dev/disk/by-partlabel/{name}");
    Ok(format!(
        "[ -b {dev} ] || {{ echo {ABSENT} >&2; exit 3; }}\n{command} < {dev}\n"
    ))
}

const ABSENT: &str = "not-there";
const TAR_STATUS: &str = "tar-status=";

/// Why a piece was not kept: said without what the phone wrote, which goes to errors.txt.
const NOT_THERE: &str = "not on the phone";
const FAILED: &str = "the phone's command failed (errors.txt)";

fn answered(phone: &dyn Phone, script: &str) -> Result<Said, Failure> {
    let said = phone.root(script).map_err(|e| Failure::of(FAILED, &e))?;
    if said.ok {
        Ok(said)
    } else if said.err.lines().any(|l| l.trim() == ABSENT) {
        Err(Failure::of(NOT_THERE, ""))
    } else {
        Err(Failure::of(FAILED, &said.err))
    }
}

struct Failure {
    why: String,
    detail: String,
    unverified: Option<Vec<u8>>,
}

impl Failure {
    fn of(why: &str, detail: &str) -> Failure {
        Failure {
            why: why.into(),
            detail: detail.into(),
            unverified: None,
        }
    }
}

fn decode(text: &str) -> Result<Vec<u8>, Failure> {
    let joined: String = text.split_whitespace().collect();
    base64::engine::general_purpose::STANDARD
        .decode(joined)
        .map_err(|e| Failure::of("what came back is not whole", &e.to_string()))
}

/// The bytes of one piece, and a partition's hash; a warning is kept beside what was read.
struct Got {
    bytes: Vec<u8>,
    hash: Option<String>,
    warning: Option<String>,
}

fn read(phone: &dyn Phone, piece: &Piece) -> Result<Got, Failure> {
    let bad = |e: String| Failure::of("device.toml's value is refused", &e);
    let got = |bytes: Vec<u8>| Got {
        bytes,
        hash: None,
        warning: None,
    };
    match piece {
        Piece::File { path, .. } => {
            let said = answered(phone, &file_script(path).map_err(bad)?)?;
            Ok(got(decode(&said.out)?))
        }
        Piece::Tree { paths, .. } => {
            let said = answered(phone, &tree_script(paths).map_err(bad)?)?;
            let status = said
                .err
                .lines()
                .find_map(|l| l.trim().strip_prefix(TAR_STATUS))
                .ok_or_else(|| Failure::of("tar did not finish (errors.txt)", &said.err))?;
            let mut g = got(decode(&said.out)?);
            if status != "0" {
                g.warning = Some(said.err.clone());
            }
            Ok(g)
        }
        Piece::Text { commands, .. } => {
            let said = answered(phone, &format!("{{\n{commands}\n}} | base64\n"))?;
            let bytes = decode(&said.out)?;
            if bytes.iter().all(u8::is_ascii_whitespace) {
                return Err(Failure::of("the phone said nothing", &said.err));
            }
            Ok(got(bytes))
        }
        Piece::Partition { name } => read_partition(phone, name),
    }
}

/// Twice at most: a partition the modem writes can change between the hash and the copy. A copy that never matched
/// is kept apart, as unverified: before a wipe it is better than none.
fn read_partition(phone: &dyn Phone, name: &str) -> Result<Got, Failure> {
    let bad = |e: String| Failure::of("device.toml's value is refused", &e);
    let hash_script = partition_script(name, "sha256sum").map_err(bad)?;
    let copy_script = partition_script(name, "base64").map_err(bad)?;
    let mut last = None;
    for _ in 0..2 {
        let there = answered(phone, &hash_script)?;
        let there = there
            .out
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        let bytes = decode(&answered(phone, &copy_script)?.out)?;
        let here = sha256_hex(&bytes);
        if here == there {
            return Ok(Got {
                bytes,
                hash: Some(here),
                warning: None,
            });
        }
        last = Some(bytes);
    }
    Err(Failure {
        unverified: last,
        ..Failure::of(
            "the hash on the phone and the hash of the copy differ, twice: it changes while it is in use; the last copy is kept as .unverified",
            "",
        )
    })
}

/// What is still only on the phone after a read: everything that failed, and every partition not copied (a file or
/// a folder the old system simply has not is nothing missing).
pub fn missing(report: &Report) -> Vec<String> {
    report
        .not_read
        .iter()
        .filter(|(file, why)| why != NOT_THERE || file.ends_with(".img"))
        .map(|(file, _)| file.clone())
        .collect()
}

/// Read every piece into the folder; one that cannot be read is said and the rest still is read. Only the lab
/// machine failing to keep a file ends it. SHA256SUMS grows as the pieces arrive, so a run cut short keeps it.
pub fn read_off(
    phone: &dyn Phone,
    pieces: &[Piece],
    folder: &Folder,
    mut say: impl FnMut(&str),
) -> Result<Report, String> {
    let mut report = Report::default();
    for piece in pieces {
        let file = piece.file_name();
        say(&format!("reading {file}"));
        match read(phone, piece) {
            Ok(got) => {
                folder.put(&file, &got.bytes)?;
                folder.append(
                    "SHA256SUMS",
                    &format!("{}  {file}\n", sha256_hex(&got.bytes)),
                )?;
                if let Some(w) = got.warning {
                    folder.append("errors.txt", &format!("== {file}\n{w}\n"))?;
                    report
                        .notes
                        .push(format!("{file} was read with warnings (errors.txt)"));
                }
                report.read.push((file, got.bytes.len(), got.hash));
            }
            Err(f) => {
                if let Some(bytes) = f.unverified {
                    folder.put(&format!("{file}.unverified"), &bytes)?;
                }
                if f.why != NOT_THERE {
                    let detail = if f.detail.trim().is_empty() {
                        "nothing was said (a call is cut after 1800 s)"
                    } else {
                        &f.detail
                    };
                    folder.append("errors.txt", &format!("== {file}\n{detail}\n"))?;
                }
                report.not_read.push((file, f.why));
            }
        }
    }
    Ok(report)
}

/// The phone's serial as its chip says it, a decimal number.
pub fn chip_serial(phone: &dyn Phone) -> Option<u64> {
    let said = phone.root("cat /sys/devices/soc0/serial_number\n").ok()?;
    said.out.trim().parse().ok()
}

/// The phone that answers is the one this lab is for: another can sit on the same USB address.
pub fn is_this_phone(phone: &dyn Phone, compatible: &str) -> Result<(), String> {
    let said = phone.root("tr '\\0' '\\n' < /proc/device-tree/compatible\n")?;
    if !said.ok {
        return Err(format!("the phone does not answer: {}", said.err.trim()));
    }
    if said.out.lines().any(|l| l.trim() == compatible) {
        Ok(())
    } else {
        Err(format!(
            "the phone that answers is not {compatible}: its device tree says {}",
            said.out.lines().collect::<Vec<_>>().join(", ")
        ))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A phone that answers by what the script asks: a stand-in for the transport only.
    pub(crate) struct Fake(pub Box<dyn Fn(&str) -> Said>, pub RefCell<Vec<String>>);

    impl Fake {
        pub(crate) fn new(f: impl Fn(&str) -> Said + 'static) -> Fake {
            Fake(Box::new(f), RefCell::new(Vec::new()))
        }
    }

    impl Phone for Fake {
        fn root(&self, script: &str) -> Result<Said, String> {
            self.1.borrow_mut().push(script.to_string());
            Ok((self.0)(script))
        }
    }

    pub(crate) fn said(out: &str, err: &str, ok: bool) -> Said {
        Said {
            ok,
            out: out.into(),
            err: err.into(),
        }
    }

    fn b64(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    fn folder(name: &str) -> Folder {
        let root = std::env::temp_dir().join(format!("surya-read-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Folder::new_in(&root, "2026-12-23").unwrap()
    }

    fn partitions(names: &[&str]) -> Vec<Piece> {
        names
            .iter()
            .map(|n| Piece::Partition {
                name: n.to_string(),
            })
            .collect()
    }

    #[test]
    fn a_partition_is_kept_when_the_hashes_are_equal_and_one_that_cannot_be_read_does_not_stop_the_rest(
    ) {
        let phone = Fake::new(|s| {
            if s.contains("by-partlabel/persist") {
                said("", "not-there\n", false)
            } else if s.contains("by-partlabel/fsg") {
                said("", "dd: I/O error\n", false)
            } else if s.contains("sha256sum") {
                said(&format!("{}  -\n", sha256_hex(b"bytes\0\xff")), "", true)
            } else {
                said(&b64(b"bytes\0\xff"), "", true)
            }
        });
        let f = folder("partitions");
        let r = read_off(&phone, &partitions(&["persist", "fsg", "boot"]), &f, |_| {}).unwrap();
        assert_eq!(
            std::fs::read(f.path().join("boot.img")).unwrap(),
            b"bytes\0\xff"
        );
        assert_eq!(r.read.len(), 1);
        assert_eq!(r.read[0].2, Some(sha256_hex(b"bytes\0\xff")));
        assert_eq!(r.not_read[0], ("persist.img".into(), NOT_THERE.into()));
        assert_eq!(r.not_read[1], ("fsg.img".into(), FAILED.into()));
        assert_eq!(missing(&r), ["persist.img", "fsg.img"]);
        let mut absent = Report::default();
        absent
            .not_read
            .push(("sensor-registry.tar.gz".into(), NOT_THERE.into()));
        assert!(missing(&absent).is_empty(), "a folder it has not");
        assert!(!r.text().contains("I/O error"), "{}", r.text());
        assert!(std::fs::read_to_string(f.path().join("errors.txt"))
            .unwrap()
            .contains("I/O error"));
        let sums = std::fs::read_to_string(f.path().join("SHA256SUMS")).unwrap();
        assert_eq!(sums, format!("{}  boot.img\n", sha256_hex(b"bytes\0\xff")));
    }

    #[test]
    fn unequal_hashes_keep_only_an_unverified_copy_and_count_as_missing() {
        let phone = Fake::new(|s| {
            if s.contains("sha256sum") {
                said(&format!("{}  -\n", sha256_hex(b"before")), "", true)
            } else {
                said(&b64(b"after"), "", true)
            }
        });
        let f = folder("unequal");
        let r = read_off(&phone, &partitions(&["modemst1"]), &f, |_| {}).unwrap();
        assert!(r.read.is_empty());
        assert!(r.not_read[0].1.contains("differ"), "{}", r.not_read[0].1);
        assert!(!f.path().join("modemst1.img").exists());
        assert_eq!(
            std::fs::read(f.path().join("modemst1.img.unverified")).unwrap(),
            b"after"
        );
        assert!(!f.path().join("SHA256SUMS").exists());
        assert_eq!(missing(&r), ["modemst1.img"]);
        assert_eq!(phone.1.borrow().len(), 4, "tried twice");
    }

    fn places() -> Places {
        Places {
            own_number: "/etc/devlab/private/own-number".into(),
            connections: words("/etc/NetworkManager/system-connections"),
            host_keys: words("/etc/ssh"),
            sensor_registry: words("/var/lib/hexagonrpcd-sensors"),
            health_reports: words("/var/lib/lpoco-health"),
            journal: words("/var/log/journal"),
            crash_logs: words("/sys/fs/pstore"),
            partitions: words("persist boot"),
        }
    }

    /// Whether a script holds a command that writes to the phone.
    fn writes(script: &str) -> bool {
        let words: Vec<&str> = script
            .split(|c: char| c.is_whitespace() || ";|{}()".contains(c))
            .collect();
        let writing = [
            "dd", "rm", "mv", "cp", "mount", "umount", "mkdir", "touch", "tee", "reboot", "stop",
            "disable", "install",
        ];
        let redirected = words.iter().any(|w| {
            w.starts_with('>') && *w != ">&2" || w.starts_with("2>") && *w != "2>/dev/null"
        });
        redirected || words.iter().any(|w| writing.contains(w))
    }

    #[test]
    fn no_script_of_the_read_off_writes_to_the_phone() {
        assert!(writes("echo x > /etc/y") && writes("dd of=/dev/sda"));
        let phone = Fake::new(|_| said("", "", false));
        let f = folder("readonly");
        read_off(&phone, &pieces(&places()), &f, |_| {}).unwrap();
        let scripts = phone.1.borrow();
        assert_eq!(scripts.len(), pieces(&places()).len());
        for s in scripts.iter() {
            assert!(!writes(s), "{s}");
        }
    }

    #[test]
    fn the_scripts_are_shell_a_posix_shell_accepts() {
        let phone = Fake::new(|_| said("", "", false));
        let f = folder("syntax");
        read_off(&phone, &pieces(&places()), &f, |_| {}).unwrap();
        for s in phone.1.borrow().iter() {
            let mut sh = std::process::Command::new("sh");
            sh.arg("-n");
            let checked = crate::reach::run(sh, s).unwrap();
            assert!(checked.ok, "{}\n{s}", checked.err);
        }
    }

    #[test]
    fn a_tree_and_a_file_run_on_a_real_shell_and_come_back_byte_for_byte() {
        // this machine's own shell, tar, gzip and base64 stand for the phone's
        let dir = std::env::temp_dir().join(format!("surya-tree-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("t")).unwrap();
        std::fs::write(dir.join("t/a"), b"a\0\xff\n").unwrap();
        let path = dir.join("t/a").to_string_lossy().into_owned();
        let sh =
            |script: &str| crate::reach::run(std::process::Command::new("sh"), script).unwrap();
        let file = sh(&file_script(&path).unwrap());
        assert!(file.ok);
        assert_eq!(decode(&file.out).ok().unwrap(), b"a\0\xff\n");
        let tree = sh(&tree_script(&[
            dir.join("t").to_string_lossy().into_owned(),
            "/no/such/place".into(),
        ])
        .unwrap());
        assert!(tree.err.contains("tar-status=0"), "{}", tree.err);
        assert!(decode(&tree.out).ok().unwrap().starts_with(&[0x1f, 0x8b]));
        let none = sh(&tree_script(&["/no/such/place".into()]).unwrap());
        assert!(!none.ok && none.err.contains(ABSENT));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_value_that_is_not_plain_reaches_no_script() {
        for bad in ["/etc/x; reboot", "$(reboot)", "-rf", "a b", ""] {
            assert!(plain(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn another_phone_on_the_usb_address_is_refused() {
        let walleye = Fake::new(|_| said("google,walleye\nqcom,msm8998\n", "", true));
        let e = is_this_phone(&walleye, "xiaomi,surya").unwrap_err();
        assert!(e.contains("google,walleye"), "{e}");
        // the compatible line of linux-phone-oco/linux, sm7150-xiaomi-surya-huaxing.dts
        let surya = Fake::new(|_| {
            said(
                "xiaomi,surya-huaxing\nxiaomi,surya\nqcom,sm7150\n",
                "",
                true,
            )
        });
        assert!(is_this_phone(&surya, "xiaomi,surya").is_ok());
    }
}
