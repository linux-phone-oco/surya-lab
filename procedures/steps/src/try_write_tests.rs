use super::*;

// W's answers as captured from W in the virtual machine (tests/write-on-virtual-disks, rehearse-vm), echo included
const LOCKED: &str = "~ # for b in /sys/class/block/*; do ... echo @\"\"whole\"\n\
@dev sda ro=1 name=\n@dev sda1 ro=1 name=super\n@dev sda2 ro=1 name=userdata\n@dev sdb ro=1 name=\n\
@dev sdb2 ro=1 name=boot\n@whole\n~ # printf '\\n__OS''FACT %s\\n' \"$?\"\n";
const TARGETS_SEEN: &str = "@part surya-try-boot loop0p1 disk=loop0 sectors=262144 block=4096 fs=tmpfs file=/tmp/try/disk\n\
@part surya-try-data loop0p2 disk=loop0 sectors=1521664 block=4096 fs=tmpfs file=/tmp/try/disk\n@whole\n";
const DATA_MIB: u64 = 743;

fn bounds() -> Bounds {
    Bounds {
        try_boot: "surya-try-boot".into(),
        try_data: "surya-try-data".into(),
        boot_mib: 128,
        data_mib_most: 1536,
        data_mib_least: 600,
        reserve_mib: 1024,
        hot: 90_000,
        speed_read_mib: 512,
    }
}

fn letter<T: std::fmt::Debug>(judged: Result<T, Stop>) -> Letter {
    judged.unwrap_err().letter
}

#[test]
fn every_real_device_is_read_back_read_only_or_the_run_ends() {
    let all = judge_locked(LOCKED).unwrap();
    assert_eq!(all.len(), 5);
    assert_eq!(all[2].name, "userdata");
    let open = LOCKED.replace("sda2 ro=1", "sda2 ro=0");
    assert_eq!(letter(judge_locked(&open)), Letter::L);
    assert_eq!(letter(judge_locked("@dev sda ro=1 name=\n")), Letter::L);
    assert_eq!(letter(judge_locked("@whole\n")), Letter::L);
}

#[test]
fn the_question_names_every_listed_device_and_skips_what_is_no_storage() {
    let asked = lock_question("/sys/class/block", true);
    assert!(asked.contains("loop*|ram*|zram*"));
    assert!(asked.contains("blockdev --setro /dev/$n"));
    assert!(!lock_question("/sys/class/block", false).contains("setro"));
    // the command's own echo must not read as an answer
    assert!(!asked.contains("@dev "));
    assert!(!asked.contains("@whole"));
}

#[test]
fn a_try_name_on_a_real_disk_is_refused() {
    let real = judge_locked(&LOCKED.replace("name=super", "name=surya-try-data")).unwrap();
    assert_eq!(letter(judge_no_try_name(&real, &bounds())), Letter::N);
    assert!(judge_no_try_name(&judge_locked(LOCKED).unwrap(), &bounds()).is_ok());
}

#[test]
fn what_the_tool_is_handed_may_name_no_real_partition() {
    assert!(judge_handed(
        "x",
        "[install.a]\nwrite = \"boot\"\npartlabel = \"surya-try-boot\""
    )
    .is_ok());
    for text in [
        "[a]\npartlabel = \"userdata\"",
        "[a]\npartlabel = \"boot\"",
        "[a]\nallow = [\"surya-try-boot\", \"boot\"]",
        "[a]\nanything = \"/dev/disk/by-partlabel/userdata\"",
        "[a]\nanything = \"PARTNAME=boot\"",
        "not toml [",
    ] {
        assert_eq!(letter(judge_handed("x", text)), Letter::N, "{text}");
    }
}

#[test]
fn the_target_is_read_from_the_device_and_never_taken_from_its_name() {
    let said = |from: &str, to: &str| TARGETS_SEEN.replacen(from, to, 1);
    let targets = judge_target(TARGETS_SEEN, &bounds(), DATA_MIB).unwrap();
    assert_eq!(
        targets,
        Targets {
            boot: "loop0p1".into(),
            data: "loop0p2".into()
        }
    );
    for (from, to) in [
        // a real partition carrying a try name
        ("disk=loop0 sectors=262144", "disk=sda sectors=262144"),
        ("file=/tmp/try/disk", "file=-"),
        ("fs=tmpfs", "fs=ramfs"),
        ("file=/tmp/try/disk", "file=/data/disk"),
        ("block=4096", "block=512"),
        ("sectors=262144", "sectors=262145"),
        ("@whole", ""),
        ("@part surya-try-boot", "@part other"),
    ] {
        let judged = judge_target(&said(from, to), &bounds(), DATA_MIB);
        assert_eq!(letter(judged), Letter::N, "{from} -> {to}");
    }
    let twice = TARGETS_SEEN.replace("surya-try-data", "surya-try-boot");
    assert_eq!(letter(judge_target(&twice, &bounds(), DATA_MIB)), Letter::N);
}

#[test]
fn the_run_does_not_begin_under_the_floor_of_memory() {
    let said = |mib: u64| format!("MemTotal: 2025416 kB\nMemAvailable:    {} kB\n", mib * 1024);
    let floor = bounds().floor_mib();
    assert_eq!(floor, 128 + 600 + 1024 + 2);
    assert_eq!(letter(data_mib(&said(floor - 1), &bounds())), Letter::M);
    assert_eq!(data_mib(&said(floor), &bounds()), Ok(600));
    assert_eq!(data_mib(&said(100_000), &bounds()), Ok(1536));
    assert_eq!(letter(data_mib("MemFree: 1 kB", &bounds())), Letter::M);
}

#[test]
fn a_temperature_at_the_bound_or_none_ends_the_run() {
    assert_eq!(judge_temperature("40000\n89999\n", 90_000), Ok(89_999));
    // a zone with no sensor
    assert_eq!(judge_temperature("40000\n4294967256\n", 90_000), Ok(40_000));
    assert_eq!(letter(judge_temperature("90000\n", 90_000)), Letter::T);
    assert_eq!(
        letter(judge_temperature("cat $z/temp\n", 90_000)),
        Letter::T
    );
    // nought is a sensor not read; a warm zone beside one is read
    assert_eq!(letter(judge_temperature("0\n0\n", 90_000)), Letter::T);
    assert_eq!(judge_temperature("0\n40000\n", 90_000), Ok(40_000));
}

#[test]
fn a_run_that_read_no_temperature_says_so_and_no_number() {
    assert_eq!(says_hottest(None), "temperature not measured");
    assert_eq!(
        says_hottest(Some(40_000)),
        "highest temperature 40000 millidegrees"
    );
}

#[test]
fn the_answers_are_read_past_the_echoed_command() {
    let sum = sha256_of(b"x");
    assert!(says_sum(
        &format!("~ # sha256sum /tmp/f\n{sum}  /tmp/f\n"),
        &sum
    ));
    assert!(!says_sum("sha256sum /tmp/f\n", &sum));
    assert_eq!(received(" face |bytes\n  lo: 900 1\n usb0: 1200 3\n"), 1200);
    assert_eq!(speed_seconds("@speed 10.5 23.0\n"), Some(12.5));
    assert_eq!(speed_seconds("dd: fails\n"), None);
}

#[test]
fn the_letters_are_declared_in_the_order_they_are_decided_in() {
    use Letter::*;
    let all = [F, H, W, L, N, M, T, G, U, I, A];
    assert_eq!(
        all.map(Letter::letter).iter().collect::<String>(),
        "fhwlnmtguia"
    );
    assert!(all.windows(2).all(|p| p[0] < p[1]));
}
