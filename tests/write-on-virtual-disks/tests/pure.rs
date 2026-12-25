//! The parts that decide, held without a virtual machine: the disk's layout from the read-off's text, the case
//! table, what a partition holds, and the judging of what was seen. The writer in them is the stand-in (standin/):
//! it writes files of the test's own folder and nothing else.

mod standin;

use write_vm::cases::{Case, Expect, CASES};
use write_vm::disk::sum_of;
use write_vm::judge::{judge, Files, Machine, Ran, Seen};
use write_vm::layout::layout;
use write_vm::relay::{self, Meddling};
use write_vm::states::{boot_holds, moment, userdata_holds, Holds, Moment, State};

const READ_OFF: &str = include_str!("fixtures/stand-in-read-off.txt");

/// A folder of this test's own, under the build's scratch folder.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn each_target_comes_with_its_real_neighbours_on_its_own_lun() {
    let luns = layout(READ_OFF, &["boot", "userdata"]).unwrap();
    let named: Vec<Vec<(&str, u64, bool)>> = luns
        .iter()
        .map(|lun| {
            lun.parts
                .iter()
                .map(|p| (p.name.as_str(), p.bytes, p.stand_in))
                .collect()
        })
        .collect();
    assert_eq!(
        named,
        vec![
            vec![
                ("vbmeta", 64 * 1024, false),
                ("boot", 16384 * 1024, false),
                ("dtbo", 2048 * 1024, false),
            ],
            // userdata is the last partition of its LUN: a stand-in is put after it, and said
            vec![
                ("super", 4096 * 1024, false),
                ("userdata", 200000 * 1024, false),
                ("stand-in-after", 1024 * 1024, true),
            ],
        ]
    );
}

#[test]
fn a_read_off_without_a_target_is_refused() {
    let said = layout(READ_OFF, &["boot", "modem"]).unwrap_err();
    assert!(said.contains("modem"), "{said}");
}

#[test]
fn the_table_holds_every_case_asked_for() {
    let names: Vec<&str> = CASES.iter().map(|c| c.name).collect();
    for asked in [
        "node-name",
        "name-not-allowed",
        "third-partition",
        "userdata-before-boot",
        "wrong-size",
        "no-label",
        "two-of-one-name",
        "no-way-back",
        "writer-as-boot",
        "other-label",
        "write-refused-by-the-disk",
        "moment-0",
        "moment-1",
        "moment-2",
        "moment-3",
        "moment-4",
        "moment-5",
        "lease-lapses",
        "late-answer-boot",
        "late-answer-userdata",
        "cut-inside-clearing-boot",
        "cut-inside-clearing-userdata",
        "read-back-mismatch-boot",
        "count-answer-late-5s",
        "count-answer-late-15s",
        "count-answer-late-60s",
        "count-answer-late-14s",
        "count-answer-late-20s",
        "cut-after-block-0-boot",
        "cut-after-block-0-userdata",
        "cut-while-block-0-is-cleared-again",
        "empty-boot",
        "not-android-boot",
        "first-lease-write-lost",
        "dd-without-fullblock",
    ] {
        assert!(names.contains(&asked), "no case {asked}");
    }
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), names.len());
}

#[test]
fn only_the_look_before_any_write_needs_no_tool() {
    let without: Vec<&str> = CASES
        .iter()
        .filter(|c| !c.needs_the_tool())
        .map(|c| c.name)
        .collect();
    assert_eq!(without, ["moment-0"]);
}

const OLD_BOOT: &[u8] = b"ANDROID!old-old-old-old-";
const NEW_BOOT: &[u8] = b"ANDROID!new-new-new-new-";

#[test]
fn a_boot_partition_holds_a_whole_image_or_none() {
    assert_eq!(boot_holds(OLD_BOOT, OLD_BOOT, NEW_BOOT), Holds::Old);
    assert_eq!(boot_holds(NEW_BOOT, OLD_BOOT, NEW_BOOT), Holds::Whole);
    // the first block cleared: no image, whatever lies behind it
    assert_eq!(
        boot_holds(b"\0\0\0\0\0\0\0\0new-old-old-old-", OLD_BOOT, NEW_BOOT),
        Holds::Partial
    );
    // a good header over a body that is neither: the one thing that may never be seen
    assert_eq!(
        boot_holds(b"ANDROID!new-new-old-old-", OLD_BOOT, NEW_BOOT),
        Holds::Broken
    );
}

/// A root of 2 MiB with the label where ext4 keeps it, and what userdata held before.
fn roots() -> (Vec<u8>, Vec<u8>) {
    (standin::old_userdata(2 << 20), standin::root_image(2 << 20))
}

#[test]
fn a_userdata_with_our_label_is_a_whole_root_or_broken() {
    let (old, new) = roots();
    assert_eq!(userdata_holds(&old, &old, &new), Holds::Old);
    assert_eq!(userdata_holds(&new, &old, &new), Holds::Whole);
    let mut unlabelled = new.clone();
    unlabelled[..1 << 20].fill(0);
    assert_eq!(userdata_holds(&unlabelled, &old, &new), Holds::Partial);
    let mut label_first = new.clone();
    label_first[1 << 20..].fill(0);
    assert_eq!(userdata_holds(&label_first, &old, &new), Holds::Broken);
}

fn state(boot: Holds, userdata: Holds) -> State {
    State { boot, userdata }
}

#[test]
fn the_moment_is_read_off_what_the_two_partitions_hold() {
    use Holds::{Broken, Old, Partial, Whole};
    assert_eq!(moment(state(Old, Old), false), Some(Moment::M0));
    assert_eq!(moment(state(Partial, Old), false), Some(Moment::M1));
    assert_eq!(moment(state(Whole, Old), false), Some(Moment::M2));
    assert_eq!(moment(state(Whole, Partial), false), Some(Moment::M3));
    assert_eq!(moment(state(Whole, Whole), false), Some(Moment::M4));
    assert_eq!(moment(state(Whole, Whole), true), Some(Moment::M5));
    // userdata touched before boot holds its image is the refused order
    assert_eq!(moment(state(Old, Partial), false), None);
    assert_eq!(moment(state(Partial, Partial), false), None);
    assert_eq!(moment(state(Broken, Old), false), None);
}

fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).unwrap()
}

const FILES: Files = Files {
    boot: 1000,
    userdata: 3000,
};

fn d_says(verdict: &str) -> lpoco_root_finder::Report {
    serde_json::from_str(&format!(
        r#"{{"partition":"userdata",{verdict},"sectors":{{"written":0,"discarded":0}}}}"#
    ))
    .unwrap()
}

fn no_root() -> Option<lpoco_root_finder::Report> {
    Some(d_says(
        r#""verdict":"no-root","reason":"no-ext-filesystem""#,
    ))
}

fn ran(ok: bool, writes: u64) -> Ran {
    let said = if ok {
        "the run is done"
    } else {
        "writing failed: not proven"
    };
    Ran {
        ok,
        said: said.into(),
        writes,
    }
}

/// What a whole and good write shows: the run of `boot`, then the run of `userdata`.
fn a_good_write() -> Seen {
    use Holds::{Old, Partial, Whole};
    Seen {
        ran: vec![ran(true, 8), ran(true, 40)],
        path: vec![
            state(Old, Old),
            state(Partial, Old),
            state(Whole, Old),
            state(Whole, Partial),
            state(Whole, Whole),
        ],
        end: state(Whole, Whole),
        outside_unchanged: true,
        left_targets: false,
        machine: Some(Machine::Killed),
        tail_empty: true,
        blkid: Some("LABEL=debian\nTYPE=ext4\n".into()),
        read_back: Some(Files {
            boot: 1000,
            userdata: 3000,
        }),
        asked_of_fastboot: vec![],
        booted_other: vec![],
        d: Some(d_says(r#""verdict":"root","device":"sda2""#)),
        d_left_userdata: Some(true),
    }
}

fn failing(name: &str, seen: Seen, word: &str) {
    let said = judge(case(name), FILES, &seen);
    assert!(
        said.iter().any(|s| s.contains(word)),
        "{name}: expected a failure saying {word:?}, got {said:?}"
    );
}

fn passing(name: &str, seen: &Seen) {
    assert_eq!(judge(case(name), FILES, seen), Vec::<String>::new());
}

#[test]
fn a_good_write_passes() {
    passing("moment-5", &a_good_write());
}

#[test]
fn each_thing_that_must_be_seen_is_missed_when_it_is_not() {
    let changed = |change: fn(&mut Seen)| {
        let mut seen = a_good_write();
        change(&mut seen);
        seen
    };
    let table: [(Seen, &str); 11] = [
        (
            changed(|s| s.d_left_userdata = Some(false)),
            "D's start changed userdata",
        ),
        (changed(|s| s.outside_unchanged = false), "outside"),
        (changed(|s| s.tail_empty = false), "discarded"),
        (
            changed(|s| s.blkid = Some("PTTYPE=gpt\nTYPE=ext4\n".into())),
            "blkid",
        ),
        (
            changed(|s| {
                s.read_back = Some(Files {
                    boot: 1000,
                    userdata: 0,
                })
            }),
            "page cache",
        ),
        (
            changed(|s| s.asked_of_fastboot = vec!["flash boot x".into()]),
            "fastboot",
        ),
        (
            changed(|s| s.booted_other = vec!["boot.img".into()]),
            "started from memory",
        ),
        (changed(|s| s.ran[1].ok = false), "moment"),
        (changed(|s| s.d = no_root()), "D"),
        (
            changed(|s| s.path.insert(1, state(Holds::Old, Holds::Partial))),
            "order",
        ),
        (
            changed(|s| s.ran[1].said = "it failed; nothing was written; back".into()),
            "said nothing was written",
        ),
    ];
    for (seen, word) in table {
        failing("moment-5", seen, word);
    }
}

/// What a run that was cut, or failed, leaves: the state and D's answer to it.
fn stopped_at(userdata: Holds, ran: Vec<Ran>) -> Seen {
    let end = state(Holds::Whole, userdata);
    Seen {
        ran,
        path: vec![state(Holds::Old, Holds::Old), end],
        end,
        outside_unchanged: true,
        left_targets: false,
        machine: Some(Machine::Killed),
        tail_empty: false,
        blkid: None,
        read_back: None,
        asked_of_fastboot: vec![],
        booted_other: vec![],
        d: no_root(),
        d_left_userdata: Some(true),
    }
}

#[test]
fn a_refusal_leaves_the_disk_as_it_was() {
    // the run of `boot` went through; the run of `userdata` refused
    let mut refused = Seen {
        left_targets: true,
        d: None,
        d_left_userdata: None,
        ..stopped_at(Holds::Old, vec![ran(true, 8), ran(false, 0)])
    };
    refused.ran[1].said = "the partition holds 1 bytes, the plan says 2".into();
    passing("wrong-size", &refused);
    let mut wrote = refused.clone();
    wrote.ran[1].writes = 1;
    failing("wrong-size", wrote, "written");
    let mut changed = refused.clone();
    changed.left_targets = false;
    failing("wrong-size", changed, "written");
    let mut claimed = refused.clone();
    claimed.ran[1].ok = true;
    failing("wrong-size", claimed, "done");
    // refused, but for another reason than the one the case made: the case has tried nothing
    let mut other = refused.clone();
    other.ran[1].said = "a way back puts back a partition which is not written".into();
    failing("wrong-size", other, "another reason");
    let mut too_early = refused;
    too_early.ran = vec![ran(false, 0)];
    failing("wrong-size", too_early, "before the last");
}

#[test]
fn a_cut_that_was_not_made_at_its_moment_is_not_a_pass() {
    let late = stopped_at(Holds::Partial, vec![ran(true, 8), ran(false, 9)]);
    failing("moment-1", late.clone(), "moment 1");
    passing("moment-3", &late);
}

#[test]
fn moment_2_is_after_the_run_of_boot_ended_well() {
    passing("moment-2", &stopped_at(Holds::Old, vec![ran(true, 8)]));
}

#[test]
fn a_lapse_is_seen_only_when_the_writer_restarts_itself_in_the_middle() {
    let lapsed = Seen {
        machine: Some(Machine::Lapsed),
        ..stopped_at(Holds::Partial, vec![ran(true, 8), ran(false, 9)])
    };
    passing("lease-lapses", &lapsed);
    let mut stayed = lapsed;
    stayed.machine = Some(Machine::Killed);
    failing("lease-lapses", stayed, "lapse");
}

#[test]
fn a_late_answer_is_a_failure_that_never_says_nothing_was_written() {
    let late = stopped_at(Holds::Partial, vec![ran(true, 8), ran(false, 9)]);
    passing("late-answer-userdata", &late);
    let mut denied = late.clone();
    denied.ran[1].said = "the send ended; nothing written".into();
    failing("late-answer-userdata", denied, "said nothing was written");
    let mut taken = late;
    taken.ran[1].ok = true;
    failing("late-answer-userdata", taken, "said done");
}

#[test]
fn a_fault_leaves_a_whole_image_or_none_at_the_end() {
    // what a fault of the harness's own made in between is not the tool's: the end alone is judged
    let mut mended = stopped_at(Holds::Old, vec![ran(false, 9)]);
    mended.path = vec![
        state(Holds::Old, Holds::Old),
        state(Holds::Broken, Holds::Old),
        state(Holds::Partial, Holds::Old),
    ];
    mended.end = state(Holds::Partial, Holds::Old);
    passing("read-back-mismatch-boot", &mended);
    let mut broken = mended.clone();
    broken.end = state(Holds::Broken, Holds::Old);
    failing("read-back-mismatch-boot", broken, "good header");
    let mut taken = mended;
    taken.ran[0].ok = true;
    failing("read-back-mismatch-boot", taken, "said done");
}

#[test]
fn an_old_root_left_untouched_is_a_root_to_d() {
    let untouched = Seen {
        d: Some(d_says(r#""verdict":"root","device":"sda2""#)),
        ..stopped_at(Holds::Old, vec![ran(true, 8), ran(false, 0)])
    };
    // a second install: what userdata held before is a whole root of ours
    passing("cut-inside-clearing-userdata", &untouched);
    // a first install: what it held before is no root
    failing("moment-2", untouched, "D says");
}

#[test]
fn a_count_that_is_answered_late_still_writes() {
    let written = Seen {
        d: no_root(),
        ..stopped_at(Holds::Old, vec![ran(true, 8)])
    };
    passing("count-answer-late-15s", &written);
    let mut refused = written.clone();
    refused.ran[0].ok = false;
    failing("count-answer-late-15s", refused, "a good write");
    let mut headless = written;
    headless.end = state(Holds::Partial, Holds::Old);
    failing("count-answer-late-15s", headless, "a good write");
}

#[test]
fn every_case_says_what_must_be_seen_and_what_the_machine_cannot_show() {
    for c in CASES {
        assert!(
            !c.must_see.is_empty() && !c.not_shown.is_empty(),
            "{}",
            c.name
        );
        if let Expect::At(m) = c.expect {
            assert_eq!(c.name, format!("moment-{}", m as u8));
        }
    }
}

#[test]
fn the_stand_in_writer_leaves_each_moment_on_files_of_its_own_folder_only() {
    let dir = folder("moments");
    let files = standin::Disk::new(&dir);
    for (at, done) in [
        (Moment::M0, false),
        (Moment::M1, false),
        (Moment::M2, false),
        (Moment::M3, false),
        (Moment::M4, false),
        (Moment::M5, true),
    ] {
        files.leave_at(at);
        assert_eq!(moment(files.state(), done), Some(at), "{at:?}");
    }
    // the order turned round: a good header over half an image, seen as broken
    files.leave_header_first();
    assert_eq!(files.state().boot, Holds::Broken);
    std::fs::remove_dir_all(dir).unwrap();
}

/// The sum that holds D's start to reading only: it moves with one byte anywhere in the stretch, and with none
/// outside it.
#[test]
fn a_byte_written_into_a_partition_is_seen_in_its_sum() {
    let dir = folder("sum");
    let file = dir.join("lun.img");
    std::fs::File::create(&file)
        .unwrap()
        .set_len(8 << 20)
        .unwrap();
    let (offset, bytes) = (1 << 20, 4 << 20);
    standin::write_at(&dir, &file, offset, b"a root");
    let sum = || sum_of(&file, offset, bytes).unwrap();
    let before = sum();
    // past its end: a neighbour's
    standin::write_at(&dir, &file, offset + bytes, b"x");
    assert_eq!(sum(), before);
    standin::write_at(&dir, &file, offset + bytes / 2, b"x");
    assert_ne!(sum(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[should_panic(expected = "stand-in")]
fn the_stand_in_writer_refuses_anything_but_a_file_of_its_folder() {
    standin::write_at(
        &folder("refuses"),
        std::path::Path::new("/dev/null"),
        0,
        b"x",
    );
}

/// A writer that says back every line it gets, behind the relay: what a line was answered with.
fn through_the_relay(meddling: Meddling) -> std::net::TcpStream {
    let writer = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let to = writer.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in writer.incoming().map_while(Result::ok) {
            let mut back = stream.try_clone().unwrap();
            let mut from = stream;
            std::thread::spawn(move || std::io::copy(&mut from, &mut back));
        }
    });
    let port = relay::start("127.0.0.1:0", to, meddling).unwrap();
    let tool = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    tool.set_read_timeout(Some(std::time::Duration::from_secs(1)))
        .unwrap();
    tool
}

fn answer(tool: &mut std::net::TcpStream, line: &str) -> Option<String> {
    use std::io::{Read, Write};
    tool.write_all(line.as_bytes()).unwrap();
    let mut some = [0u8; 256];
    let got = tool.read(&mut some).ok()?;
    Some(String::from_utf8_lossy(&some[..got]).into_owned())
}

#[test]
fn the_relay_loses_the_first_marked_line_and_no_other() {
    let mut tool = through_the_relay(Meddling::Lose { marked: "lease" });
    assert_eq!(answer(&mut tool, "a lease\n"), None);
    assert_eq!(answer(&mut tool, "a lease\n"), Some("a lease\n".into()));
}

#[test]
fn the_relay_rewrites_every_marked_word() {
    let mut tool = through_the_relay(Meddling::Rewrite {
        from: "iflag=fullblock",
        to: "iflag=nosuch",
    });
    for _ in 0..2 {
        assert_eq!(
            answer(&mut tool, "dd iflag=fullblock x\n"),
            Some("dd iflag=nosuch x\n".into())
        );
    }
}

/// The relay holds back one answer, the first to a marked line, and passes all after it as they come: a slow answer,
/// not a slow phone.
#[test]
fn the_relay_holds_back_one_answer_only() {
    use std::io::{Read, Write};
    let by = std::time::Duration::from_millis(600);
    let mut tool = through_the_relay(Meddling::Hold {
        marked: "count",
        by,
    });
    tool.set_read_timeout(None).unwrap();
    let mut answered_after = |line: &str| {
        let asked = std::time::Instant::now();
        tool.write_all(line.as_bytes()).unwrap();
        let mut answer = vec![0; line.len()];
        tool.read_exact(&mut answer).unwrap();
        assert_eq!(answer, line.as_bytes());
        asked.elapsed()
    };
    assert!(answered_after("cat status\n") < by);
    assert!(answered_after("cat count\n") >= by);
    assert!(answered_after("cat count\n") < by);
}
