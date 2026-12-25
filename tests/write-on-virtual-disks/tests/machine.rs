//! The harness's own machinery, proven on the virtual machine with the STAND-IN writer (examples/stand-in-writer.rs),
//! not with the write tool. On the lab machine only, where the kept images, the read-off and QEMU are; about ten
//! minutes:
//!
//! ```text
//! cargo test --test machine -- --ignored
//! ```

use std::path::PathBuf;
use std::process::Command;

fn harness() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_surya-write-on-virtual-disks"))
}

fn stand_in() -> PathBuf {
    harness()
        .parent()
        .expect("the build's folder")
        .join("examples/stand-in-writer")
}

/// One case run with the stand-in: what the harness said of it.
fn case(name: &str) -> String {
    let said = Command::new("timeout")
        .arg("1800")
        .arg(harness())
        .args(["run", "--case", name, "--tool"])
        .arg(stand_in())
        .arg("--work")
        .arg(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("machine"))
        .output()
        .expect("the harness");
    format!(
        "{}{}",
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    )
}

fn passes(names: &[&str]) {
    for name in names {
        let said = case(name);
        assert!(said.contains(&format!("{name}: passed")), "{said}");
    }
}

#[test]
#[ignore = "virtual machine, lab machine only"]
fn a_cut_at_each_moment_is_caught_and_d_says_what_it_finds() {
    passes(&["moment-1", "moment-2", "moment-3", "moment-4"]);
}

#[test]
#[ignore = "virtual machine, lab machine only"]
fn a_whole_write_read_back_from_the_disk_is_seen() {
    passes(&["moment-5"]);
}

#[test]
#[ignore = "virtual machine, lab machine only"]
fn a_refusal_is_seen_as_one() {
    passes(&[
        "node-name",
        "name-not-allowed",
        "wrong-size",
        "no-label",
        "two-of-one-name",
        "no-way-back",
    ]);
}

#[test]
#[ignore = "virtual machine, lab machine only"]
fn the_writer_restarts_itself_once_the_cable_is_pulled() {
    passes(&["lease-lapses"]);
}

/// The stand-in writes the disk's file from the host, past the machine, so the disk's refusal never meets it: the
/// harness must not pass what it did not see. The injection itself is asked of `qemu-io` below.
#[test]
#[ignore = "virtual machine, lab machine only"]
fn a_write_that_was_not_refused_does_not_pass_as_one_that_was() {
    let said = case("write-refused-by-the-disk");
    assert!(said.contains("said done though a write failed"), "{said}");
}

#[test]
#[ignore = "QEMU, lab machine only"]
fn the_disks_injection_refuses_the_write_at_its_byte() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("inject");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("disk.img");
    std::fs::File::create(&file)
        .unwrap()
        .set_len(8 << 20)
        .unwrap();
    let argument = write_vm::machine::Drive {
        file: file.clone(),
        rate: None,
        refuses_at: Some(2 << 20),
    }
    .argument(0);
    let options: Vec<&str> = argument
        .split(',')
        .filter(|option| {
            !["if=", "id=", "format="]
                .iter()
                .any(|k| option.starts_with(k))
        })
        .collect();
    let qemu_io = write_vm::machine::qemu().unwrap().with_file_name("qemu-io");
    let wrote = |at: &str| {
        let said = Command::new(&qemu_io)
            .args(["-c", &format!("aio_write {at} 4096"), "-c", "aio_flush"])
            .args(["--image-opts", &format!("driver=raw,{}", options.join(","))])
            .output()
            .unwrap();
        format!(
            "{}{}",
            String::from_utf8_lossy(&said.stdout),
            String::from_utf8_lossy(&said.stderr)
        )
    };
    assert!(
        wrote("2M").contains("Input/output error"),
        "{}",
        wrote("2M")
    );
    assert!(wrote("4M").contains("wrote 4096"), "{}", wrote("4M"));
    std::fs::remove_dir_all(dir).unwrap();
}
