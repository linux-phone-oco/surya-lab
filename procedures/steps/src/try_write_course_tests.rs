//! The order of the course, asked of a phone that only answers: what has happened on W and to the tool when a bound
//! stops the run. The whole run on a kernel is the virtual machine's (tests/write-on-virtual-disks, rehearse-vm).

use super::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

const MEMINFO: &str = "MemTotal:        2025416 kB\nMemAvailable:    1942564 kB\n";
const LOCKED: &str =
    "@dev sda ro=1 name=\n@dev sda1 ro=1 name=super\n@dev sda2 ro=1 name=userdata\n\
@dev sdb2 ro=1 name=boot\n@whole\n";

#[derive(Default)]
struct Fake {
    work: PathBuf,
    locked: String,
    written: String,
    /// what the counters show from the second reading on
    written_later: Option<String>,
    readings: Cell<u32>,
    meminfo: String,
    temperature: Option<String>,
    pushes: Cell<u32>,
    tools: Cell<u32>,
    restarts: Cell<u32>,
    /// where the phone shows once W is gone; fastboot where not said
    shows: Option<Where>,
    /// W still answers when its way out is watched
    stays: bool,
    /// the run's folder writes no file over
    kept: RefCell<BTreeSet<String>>,
}

impl TryRig for Fake {
    fn say(&self, _: &str) {}
    fn keep(&self, name: &str, _: &str) -> Result<(), String> {
        self.kept
            .borrow_mut()
            .insert(name.to_string())
            .then_some(())
            .ok_or_else(|| format!("{name} is there already"))
    }
    fn conditions(&self) -> Result<(), Stop> {
        Ok(())
    }
    fn start_writer(&self) -> Result<(), String> {
        Ok(())
    }
    fn shell(&self, command: &str, _: u64) -> Result<String, String> {
        Ok(if command.contains("echo \"@\"\"dev") {
            self.locked.clone()
        } else if command.contains("@written=") {
            self.readings.set(self.readings.get() + 1);
            let shown = self
                .written_later
                .as_ref()
                .filter(|_| self.readings.get() > 1)
                .unwrap_or(&self.written);
            format!("@written={shown}\n")
        } else if command == "cat /proc/meminfo" {
            self.meminfo.clone()
        } else if command == TEMPERATURES {
            self.temperature.clone().unwrap_or_default()
        } else {
            String::new()
        })
    }
    fn address(&self) -> String {
        "127.0.0.1".into()
    }
    fn push(&self, _: &[u8], _: &str, _: u16) -> Result<(), String> {
        self.pushes.set(self.pushes.get() + 1);
        Ok(())
    }
    fn hold(&self) -> Result<(), String> {
        Ok(())
    }
    fn let_go(&self) -> String {
        String::new()
    }
    fn work(&self) -> &Path {
        &self.work
    }
    fn tool(&self, _: &[&str], _: &str) -> Result<Child, String> {
        self.tools.set(self.tools.get() + 1);
        Err("not run here".into())
    }
    fn has_thermometer(&self) -> bool {
        self.temperature.is_some()
    }
    fn restart(&self) {
        self.restarts.set(self.restarts.get() + 1);
    }
    fn come_home(&self, _: u64) -> Result<(u64, Where), String> {
        if self.stays {
            return Err("W still answers".into());
        }
        Ok((0, self.shows.unwrap_or(Where::Fastboot)))
    }
}

/// A folder of the test's own with the files a run needs, and the plan naming them.
fn ready(test: &str) -> (Fake, Plan) {
    let work = std::env::temp_dir().join(format!("surya-try-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = |name: &str| {
        let path = work.join(name);
        std::fs::write(&path, name).unwrap();
        (path, sha256_of(name.as_bytes()))
    };
    let (writer, writer_sha256) = file("writer");
    let (d_image, d_sha256) = file("d");
    let (tool, tool_sha256) = file("tool");
    let (rootfs, rootfs_sha256) = file("rootfs");
    let plan = Plan {
        bounds: Bounds {
            try_boot: "surya-try-boot".into(),
            try_data: "surya-try-data".into(),
            boot_mib: 128,
            data_mib_most: 1536,
            data_mib_least: 600,
            reserve_mib: 1024,
            hot: 90_000,
            speed_read_mib: 512,
        },
        declaration: include_str!("../../../device.toml").into(),
        back_on: None,
        writer,
        writer_sha256,
        d_image,
        d_sha256,
        rootfs,
        rootfs_sha256,
        tool,
        tool_sha256,
        losetup: file("losetup").0,
        ext4_label: "debian".into(),
        reach: 115,
        back_wait: 0,
        tool_port: 9001,
        push_port: 9002,
        half_wait: 1,
        tool_wait: 300,
    };
    let fake = Fake {
        work,
        locked: LOCKED.into(),
        meminfo: MEMINFO.into(),
        ..Fake::default()
    };
    (fake, plan)
}

/// The letter of the run, and what was sent to W and how often the tool was started.
fn ran(fake: Fake, plan: &Plan) -> (Letter, u32, u32, u32) {
    let (letter, _) = run(&fake, plan, Stage::Good);
    std::fs::remove_dir_all(&fake.work).unwrap();
    (
        letter,
        fake.pushes.get(),
        fake.tools.get(),
        fake.restarts.get(),
    )
}

#[test]
fn a_device_that_will_not_lock_ends_the_run_before_anything_is_sent() {
    let (mut fake, plan) = ready("lock");
    fake.locked = LOCKED.replace("sda1 ro=1", "sda1 ro=0");
    assert_eq!(ran(fake, &plan), (Letter::L, 0, 0, 1));
}

#[test]
fn a_stopped_run_keeps_its_letter_on_the_old_system_and_takes_f_when_the_phone_is_not_seen() {
    for (shows, letter) in [(Where::OldSystem, Letter::L), (Where::Unseen, Letter::F)] {
        let (mut fake, plan) = ready(if letter == Letter::L { "old" } else { "unseen" });
        fake.locked = LOCKED.replace("sda1 ro=1", "sda1 ro=0");
        fake.shows = Some(shows);
        assert_eq!(ran(fake, &plan), (letter, 0, 0, 1));
    }
}

#[test]
fn a_w_that_stays_is_h_and_the_lock_read_twice_is_kept_twice() {
    let (mut fake, plan) = ready("stays");
    fake.stays = true;
    fake.locked = LOCKED.replace("sda1 ro=1", "sda1 ro=0");
    assert_eq!(ran(fake, &plan), (Letter::H, 0, 0, 1));
    let (fake, plan) = ready("kept-twice");
    let mut course = Course {
        rig: &fake,
        plan: &plan,
        began: Instant::now(),
        notes: Notes::default(),
        hottest: None,
        locks: 0,
    };
    assert!(course.the_real_storage_is_locked(true).is_ok());
    assert!(course.the_real_storage_is_locked(false).is_ok());
    std::fs::remove_dir_all(&fake.work).unwrap();
}

#[test]
fn a_sector_found_written_after_a_stop_outranks_it() {
    let (mut fake, plan) = ready("later");
    fake.temperature = Some("91000\n".into());
    fake.written_later = Some("userdata:8/0".into());
    assert_eq!(ran(fake, &plan), (Letter::W, 0, 0, 0));
}

#[test]
fn a_try_name_on_a_real_disk_ends_the_run_before_anything_is_sent() {
    let (mut fake, plan) = ready("name");
    fake.locked = LOCKED.replace("name=super", "name=surya-try-boot");
    assert_eq!(ran(fake, &plan), (Letter::N, 0, 0, 1));
}

#[test]
fn a_written_sector_ends_the_run_and_nothing_more_is_sent() {
    let (mut fake, plan) = ready("written");
    fake.written = "userdata:8/0".into();
    assert_eq!(ran(fake, &plan), (Letter::W, 0, 0, 0));
}

#[test]
fn too_little_memory_or_too_hot_ends_the_run_before_the_disk() {
    let (mut fake, plan) = ready("memory");
    fake.meminfo = "MemAvailable: 1000000 kB\n".into();
    assert_eq!(ran(fake, &plan), (Letter::M, 0, 0, 1));
    let (mut fake, plan) = ready("hot");
    fake.temperature = Some("91000\n".into());
    assert_eq!(ran(fake, &plan), (Letter::T, 0, 0, 1));
}

#[test]
fn a_real_name_as_a_try_name_is_refused_before_the_start() {
    let (fake, mut plan) = ready("real-name");
    plan.bounds.try_data = "userdata".into();
    assert_eq!(ran(fake, &plan), (Letter::N, 0, 0, 0));
}

#[test]
fn a_file_that_is_not_the_declared_one_ends_the_run_before_the_start() {
    let (fake, mut plan) = ready("sum");
    plan.d_sha256 = sha256_of(b"another");
    assert_eq!(ran(fake, &plan), (Letter::G, 0, 0, 0));
}

#[test]
fn the_declaration_made_of_the_device_names_the_try_partitions_alone() {
    let (fake, plan) = ready("declaration");
    let declared = declaration(&plan, 700).unwrap();
    std::fs::remove_dir_all(&fake.work).unwrap();
    judge_handed("the declaration", &declared).unwrap();
    assert!(declared.contains("surya-try-boot") && declared.contains("surya-try-data"));
    assert!(!declared.contains("userdata"));
    let stray = format!("{declared}\n[install.stray]\npartlabel = \"userdata\"\n");
    assert_eq!(judge_handed("x", &stray).unwrap_err().letter, Letter::N);
}

#[test]
fn the_letters_that_leave_the_phone_are_f_h_and_w() {
    use Letter::*;
    let left: String = [F, H, W, L, N, M, T, G, U, I, A]
        .into_iter()
        .filter(|l| l.leaves_the_phone())
        .map(Letter::letter)
        .collect();
    assert_eq!(left, "fhw");
}

#[test]
fn a_tool_let_go_of_is_ended() {
    let child = Command::new("sleep").arg("600").spawn().unwrap();
    let id = child.id();
    drop(Tool(child));
    assert!(!Path::new(&format!("/proc/{id}")).exists());
}
