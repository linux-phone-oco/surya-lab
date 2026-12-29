use super::*;
use crate::keep::sha256_hex;

fn must() -> Vec<String> {
    vec!["boot".into(), "userdata".into(), "vbmeta".into()]
}

const LISTED: &str = "part persist sda2 65536 1\npart boot sde4 262144 1\npart userdata sda16 219836184 1\n\
                      part vbmeta sde28 128 1\npart xbl sdb1 7168 1\npart xbl sdc1 7168 1\n@whole\n";

#[test]
fn a_whole_listing_of_read_only_partitions_is_taken() {
    let listed = partitions(LISTED, &must()).unwrap();
    assert_eq!(listed.len(), 6);
    assert_eq!(named(&listed, "userdata").unwrap().node, "sda16");
}

#[test]
fn a_cut_off_listing_a_writable_partition_and_a_missing_or_doubled_one_are_refused() {
    assert!(partitions(&LISTED.replace("@whole\n", ""), &must()).is_err());
    assert!(partitions(&LISTED.replace("262144 1", "262144 0"), &must())
        .unwrap_err()
        .contains("not read-only"));
    assert!(partitions(&LISTED.replace("part vbmeta", "part other"), &must()).is_err());
    assert!(partitions(&LISTED.replace("part xbl sdc1", "part boot sdc1"), &must()).is_err());
    assert!(partitions("part sde9 64 1\n@whole\n", &[]).is_err());
}

#[test]
fn an_unread_partition_is_no_sum() {
    let good = "a".repeat(64);
    assert_eq!(sum(&format!("@sum={good}\n")).unwrap(), good);
    assert!(sum("@sum=unread\n").is_err());
    assert!(sum("").is_err());
    assert!(sum("@sum=\n").is_err());
}

/// The header as `od` shows the vbmeta of the read-off of 2026-12-23.
#[test]
fn vbmeta_is_told_by_its_magic_and_its_flags() {
    assert!(vbmeta("@magic=AVB0\n@flags= 00 00 00 03\n", 3).is_ok());
    assert!(vbmeta("@magic=AVB0\n@flags= 00 00 00 00\n", 3)
        .unwrap_err()
        .contains("are 0"));
    assert!(vbmeta("@magic=\n@flags= 00 00 00 03\n", 3).is_err());
    assert!(vbmeta("@magic=AVB0\n@flags=\n", 3).is_err());
}

#[test]
fn an_erased_partition_sums_as_that_many_zeroes() {
    assert_eq!(zeroes_sha256(0), sha256_hex(b""));
    assert_eq!(
        zeroes_sha256(3 << 20 | 5),
        sha256_hex(&vec![0; (3 << 20 | 5) as usize])
    );
    assert_ne!(zeroes_sha256(4096), zeroes_sha256(4097));
}

fn taken() -> Vec<Sum> {
    sums_read("persist 65536 aa\nxbl 7168 bb\nxbl 7168 cc\n").unwrap()
}

#[test]
fn the_sums_are_compared_by_name_and_size_whatever_the_node_order() {
    let mut again = taken();
    again.reverse();
    assert!(not_equal(&taken(), &again).is_empty());
    let changed = sums_read("persist 65536 aa\nxbl 7168 bb\nxbl 7168 dd\n").unwrap();
    assert_eq!(not_equal(&taken(), &changed), ["xbl"]);
    let gone = &taken()[1..];
    assert_eq!(not_equal(&taken(), gone), ["persist"]);
    assert_eq!(not_equal(gone, &taken()), ["persist"]);
    assert_eq!(sums_read(&sums_text(&taken())).unwrap(), taken());
    assert!(sums_read("persist 65536\n").is_err());
}

#[test]
fn a_partition_that_differs_from_the_baseline_fails_and_is_named() {
    unchanged(&taken(), &taken()).unwrap();
    let changed = sums_read("persist 65536 dd\nxbl 7168 bb\nxbl 7168 cc\n").unwrap();
    let why = unchanged(&taken(), &changed).unwrap_err();
    assert!(why.contains("persist") && !why.contains("dd"), "{why}");
}

#[test]
fn a_proof_that_was_not_read_is_told_from_one_that_differs() {
    let (image, other) = ("a".repeat(64), "b".repeat(64));
    let proof = |said: Option<&str>| Proof::of(said, &image);
    assert_eq!(proof(Some(&format!("@sum={image}\n"))), Proof::Equal);
    assert_eq!(proof(Some(&format!("@sum={other}\n"))), Proof::Different);
    for unheard in [Some("@sum=unread\n"), Some(""), None] {
        assert_eq!(proof(unheard), Proof::Unheard);
    }
}

/// The question itself, in a shell whose `head` hands on two bytes and then ends well or, as on a disk error, not.
#[test]
fn a_read_that_breaks_off_is_no_sum() {
    let asked = |head_ends: u8| {
        let question = proof_question("sda16", 4096);
        let script = format!(
            "fsync() {{ :; }}; blockdev() {{ :; }}; head() {{ printf ab; return {head_ends}; }}; {question}"
        );
        let said = std::process::Command::new("bash")
            .args(["-c", &script])
            .output()
            .unwrap();
        Proof::of(
            Some(&String::from_utf8_lossy(&said.stdout)),
            &sha256_hex(b"ab"),
        )
    };
    assert_eq!(asked(0), Proof::Equal);
    assert_eq!(asked(1), Proof::Unheard);
}

#[test]
fn a_written_partition_that_is_not_equal_or_not_read_is_not_proven() {
    let judged = |proof| proven(&[("userdata".into(), proof)]);
    assert_eq!(judged(Proof::Equal), Ok(()));
    assert!(judged(Proof::Different).is_err());
    assert!(judged(Proof::Unheard).is_err());
    assert!(proven(&[]).is_err());
}

/// image-install's own log of a write of `userdata`, written by its code against its stand-in device (lab-tools
/// 3ae7416b, `tests/partition_write.rs`, `run_partition_logged`): it clears by 1 MiB where 0.6.0 clears the first block
/// alone, and discards, zeroes and writes the head last as 0.6.0 does.
const WRITE_LOG: &str = include_str!("../tests/fixtures/write-userdata.cap");

#[test]
fn a_log_of_a_write_shows_it_and_one_without_it_does_not() {
    assert_eq!(shows_a_write(WRITE_LOG), Ok(()));
    let without = |what: &str| {
        let lines: Vec<&str> = WRITE_LOG.lines().filter(|l| !l.contains(what)).collect();
        shows_a_write(&lines.join("\n"))
    };
    assert!(without("blkdiscard").unwrap_err().contains("discard"));
    assert!(without("bs=4096 count=1 ")
        .unwrap_err()
        .contains("first block"));
    assert!(without("PARTITION /dev/sda16").is_err());
    // a discard the writer did not end with status 0 is none
    let failed = WRITE_LOG.replacen(
        "> blkdiscard /dev/sda16\n[    0.2 s] < (up to 299 s) shell status 0",
        "> blkdiscard /dev/sda16\n[    0.2 s] < (up to 299 s) shell status 1",
        1,
    );
    assert_ne!(failed, WRITE_LOG);
    assert!(shows_a_write(&failed).is_err());
    assert!(shows_a_write("").is_err());
    // a run again that stopped before it wrote leaves the last run without a write
    let again = format!("{WRITE_LOG}[    0.1 s] > open a second connection\n");
    assert!(shows_a_write(&again).is_err());
}

/// The restart after a proof that held, which lets surya start from its storage, carries no word: with one surya would
/// stay at the bootloader.
#[test]
fn the_restart_after_the_proof_carries_no_word() {
    let device: toml::Table = toml::from_str(include_str!("../../../device.toml")).unwrap();
    let restart = device["procedures"]["surya-start-from-memory"]["restart"]
        .as_str()
        .unwrap();
    assert!(!restart.contains("bootloader") && !restart.contains("restart2"));
}

#[test]
fn a_start_is_told_from_another_by_its_boot_id() {
    let id = "0b8c3f1e-6d0a-4c55-9a5e-2f4a1c9d7e10";
    assert_eq!(boot_id(&format!("{id}\n")).as_deref(), Some(id));
    assert_eq!(boot_id("cat: no such file\n"), None);
    assert_eq!(boot_id(""), None);
}

/// The questions say `unread` for a read that fails, and nothing but a read.
#[test]
fn the_questions_only_read() {
    for q in [
        PARTITIONS.to_string(),
        sum_question("sda2"),
        vbmeta_question("sde28"),
        proof_question("sde4", 4096),
        crate::speaks::QUESTION.to_string(),
    ] {
        assert!(
            !q.contains("of=") && !q.contains("> /dev/") && !q.contains("blkdiscard"),
            "{q}"
        );
    }
    assert!(sum_question("sda2").contains("unread"));
}
