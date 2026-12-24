//! The verdict on captured bytes (tests/fixtures/SOURCES.md), over a tree in the shape of sysfs and files standing for
//! the partitions.

use lpoco_root_finder::{look, written, Reason, Report, Verdict, Wanted};
use std::fs;
use std::path::PathBuf;

const UEVENT: &str = include_str!("fixtures/uevent-partition.txt");
const ROOT_HEAD: &[u8] = include_bytes!("fixtures/superblock-osfact-root.bin");
const OLD_HEAD: &[u8] = include_bytes!("fixtures/head-old-userdata.bin");

/// A sysfs and a /dev of their own, gone when the test ends.
struct Phone {
    at: PathBuf,
}

impl Phone {
    fn new(name: &str) -> Phone {
        let at = std::env::temp_dir().join(format!("root-finder-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(at.join("sys/class/block")).unwrap();
        fs::create_dir_all(at.join("dev")).unwrap();
        Phone { at }
    }

    /// The captured partition (PARTNAME=root) under this kernel name, with these first bytes.
    fn partition(&self, dev: &str, head: &[u8]) -> &Phone {
        let sys = self.at.join("sys/class/block").join(dev);
        fs::create_dir_all(&sys).unwrap();
        fs::write(sys.join("uevent"), UEVENT.replace("nvme0n1p2", dev)).unwrap();
        fs::write(sys.join("partition"), "2\n").unwrap();
        fs::write(self.at.join("dev").join(dev), head).unwrap();
        self
    }

    fn disk(&self, dev: &str, stat: &str) -> &Phone {
        let sys = self.at.join("sys/class/block").join(dev);
        fs::create_dir_all(&sys).unwrap();
        fs::write(sys.join("uevent"), format!("DEVNAME={dev}\nDEVTYPE=disk\n")).unwrap();
        fs::write(sys.join("stat"), stat).unwrap();
        self
    }

    fn look(&self, partition: &str, label: &str) -> Verdict {
        look(&Wanted {
            partition: partition.into(),
            label: label.into(),
            sys: self.at.join("sys"),
            dev: self.at.join("dev"),
        })
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.at);
    }
}

fn none(reason: Reason) -> Verdict {
    Verdict::NoRoot { reason }
}

#[test]
fn a_root_of_ours_is_found_by_partition_name_and_label() {
    let phone = Phone::new("ours");
    phone.partition("sda16", ROOT_HEAD);
    assert_eq!(
        phone.look("root", "debian"),
        Verdict::Root {
            device: "sda16".into()
        }
    );
}

#[test]
fn the_old_systems_userdata_is_no_root_of_ours() {
    let phone = Phone::new("old");
    phone.partition("sda16", OLD_HEAD);
    assert_eq!(
        phone.look("root", "debian"),
        none(Reason::NoExtFilesystem {})
    );
}

#[test]
fn another_label_is_no_root_of_ours() {
    let phone = Phone::new("label");
    phone.partition("sda16", ROOT_HEAD);
    assert_eq!(
        phone.look("root", "other"),
        none(Reason::OtherLabel {
            label: "debian".into()
        })
    );
}

#[test]
fn a_root_that_needs_its_journal_replayed_is_not_whole() {
    let mut head = ROOT_HEAD.to_vec();
    head[1024 + 0x60] |= 0x4; // EXT4_FEATURE_INCOMPAT_RECOVER, fs/ext4/ext4.h
    let phone = Phone::new("journal");
    phone.partition("sda16", &head);
    assert_eq!(phone.look("root", "debian"), none(Reason::NeedsRecovery {}));
}

#[test]
fn a_name_no_partition_has_or_two_have_is_no_root() {
    let phone = Phone::new("names");
    phone.partition("sda16", ROOT_HEAD);
    assert_eq!(
        phone.look("userdata", "debian"),
        none(Reason::NoPartition {})
    );
    phone.partition("sdb1", ROOT_HEAD);
    assert_eq!(
        phone.look("root", "debian"),
        none(Reason::SeveralPartitions { count: 2 })
    );
}

#[test]
fn what_cannot_be_read_is_not_said_to_be_no_root() {
    // only memory devices listed, no partition has a name: the storage driver is not there
    let phone = Phone::new("nothing");
    phone
        .disk("loop0", "0 0 0 0 0 0 0 0\n")
        .disk("ram0", "0 0 0 0 0 0 0 0\n");
    assert!(matches!(
        phone.look("root", "debian"),
        Verdict::Unread { .. }
    ));
    assert_eq!(written(&phone.at.join("sys")), None);
    // the partition is listed and cannot be opened
    phone.partition("sda16", ROOT_HEAD);
    fs::remove_file(phone.at.join("dev/sda16")).unwrap();
    assert!(matches!(
        phone.look("root", "debian"),
        Verdict::Unread { .. }
    ));
    // and too short to hold a superblock
    fs::write(phone.at.join("dev/sda16"), [0u8; 100]).unwrap();
    assert!(matches!(
        phone.look("root", "debian"),
        Verdict::Unread { .. }
    ));
}

/// What is kept or passed on is read strictly: a label that is not text is an error, not a label with marks in it.
#[test]
fn a_label_that_is_not_utf_8_is_not_read() {
    let mut head = ROOT_HEAD.to_vec();
    head[1024 + 0x78] = 0xff;
    let phone = Phone::new("utf8");
    phone.partition("sda16", &head);
    let Verdict::Unread { why } = phone.look("root", "debian") else {
        panic!("read all the same");
    };
    assert!(why.contains("not UTF-8"), "{why}");
}

#[test]
fn the_sectors_written_and_discarded_are_the_disks_own() {
    let phone = Phone::new("counters");
    let stat = include_str!("fixtures/stat-lab-disk.txt");
    phone
        .disk("sda", stat)
        .disk("sdb", stat)
        .disk("loop0", stat)
        .partition("sda16", ROOT_HEAD);
    let got = written(&phone.at.join("sys")).unwrap();
    assert_eq!((got.written, got.discarded), (2 * 2_597_560_544, 0));
}

#[test]
fn the_line_is_one_json_line_and_reads_back() {
    let report = Report {
        partition: "userdata".into(),
        verdict: none(Reason::NoExtFilesystem {}),
        sectors: None,
    };
    let line = report.line();
    assert_eq!(
        line,
        r#"{"partition":"userdata","verdict":"no-root","reason":"no-ext-filesystem","sectors":null}"#
    );
    assert_eq!(serde_json::from_str::<Report>(&line).unwrap(), report);
}

#[test]
fn the_committed_schema_is_the_types() {
    let schema = schemars::generate::SchemaSettings::draft07()
        .into_generator()
        .into_root_schema_for::<Report>();
    let made = serde_json::to_string_pretty(&schema).unwrap() + "\n";
    let kept = concat!(env!("CARGO_MANIFEST_DIR"), "/schema/report.schema.json");
    if std::env::var_os("ROOT_FINDER_WRITE_SCHEMA").is_some() {
        fs::write(kept, &made).unwrap();
    }
    assert_eq!(fs::read_to_string(kept).unwrap_or_default(), made);
}
