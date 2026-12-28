//! `--stage storage`: a look at the phone's storage, reading only, after the health check and before the way out. The
//! UFS health and errors, and whether the old system's filesystem (the second partition inside userdata) is damaged:
//! through a read-only loop device, `dumpe2fs -h` and `e2fsck -n -f`. Nothing is mounted and nothing is written; the
//! node is found by its PARTLABEL. What is found is kept (storage.txt) and said, and ends no run on a letter.
//! It was written for the old system, whose userdata held partitions of its own; userdata is our ext4 since 2026-12-28,
//! so the filesystem half no longer reads what it names.

use crate::root_ending::Letter;
use crate::root_start::{ask, RootFacts, RootRig, RootTale, HEALTH_EVERY_S};

/// The partition that holds the old system's own partition table.
const PARTLABEL: &str = "userdata";

/// Where the root has the script and what it wrote; the look runs apart from the connection, which one question
/// would not outlive.
const FOLDER: &str = "/run/surya";

/// Seconds `dumpe2fs -h` and `e2fsck -n -f` are given at most, and the look as a whole is waited for.
const DUMPE2FS_S: u64 = 120;
const E2FSCK_S: u64 = 480;
const LOOK_S: u64 = DUMPE2FS_S + E2FSCK_S + 120;

/// Seconds before a question that was not answered is asked the second time.
const RETRY_AFTER_S: u64 = 5;

/// Lines of e2fsck's output that are kept: a badly damaged filesystem says far more than a run needs.
const E2FSCK_LINES: u64 = 500;

/// Where the look reads: the root's own, or stand-ins.
struct Places {
    class: String,
    devices: String,
    ufs_stats: String,
    dev: String,
}

impl Places {
    fn root() -> Places {
        Places {
            class: "/sys/class/block".into(),
            devices: "/sys/devices".into(),
            ufs_stats: "/sys/kernel/debug/ufshcd/*/stats".into(),
            dev: "/dev".into(),
        }
    }
}

/// The whole look, one script. It ends with `@done`; where it cannot go on it says `@stop=` first.
fn look_script(places: &Places) -> String {
    let Places {
        class,
        devices,
        ufs_stats,
        dev,
    } = places;
    format!(
        "echo @health; find {devices} -path '*/health_descriptor/*' \\( -name 'life_time_estimation_*' -o -name eol_info \\) -exec grep -H . {{}} + 2>&1\n\
         echo @ufs-stats; cat {ufs_stats} 2>&1\n\
         echo @dmesg; dmesg | grep -iE 'ufshc|ufs-qcom|ufs_qcom|I/O error|critical medium|medium error|hardware error|unrecovered|sd[a-z][0-9]*.*(error|fail)' | tail -n 300\n\
         {{ command -v blockdev && command -v losetup && command -v dumpe2fs && command -v e2fsck && command -v timeout; }} > /dev/null || {{ echo '@stop=a program of the look is not in the root'; echo @done; exit 0; }}\n\
         found=$(grep -lx 'PARTNAME={PARTLABEL}' {class}/*/uevent 2>/dev/null)\n\
         [ -n \"$found\" ] || {{ echo '@stop=no partition with PARTLABEL {PARTLABEL}'; echo @done; exit 0; }}\n\
         node={dev}/$(basename $(dirname $found))\n\
         echo \"@node-ro=$(blockdev --getro $node)\"\n\
         [ \"$(blockdev --getro $node)\" = 1 ] || {{ echo '@stop=the partition is not locked read-only: it is not looked into'; echo @done; exit 0; }}\n\
         loop=$(losetup --read-only --find --show --partscan --sector-size $(blockdev --getss $node) $node) || {{ echo '@stop=no read-only loop device'; echo @done; exit 0; }}\n\
         command -v udevadm > /dev/null && udevadm settle\n\
         if [ -e ${{loop}}p2 ]; then\n\
         echo @dumpe2fs; timeout -k 10 {DUMPE2FS_S} dumpe2fs -h ${{loop}}p2 2>&1; echo \"@dumpe2fs-exit=$?\"\n\
         echo @e2fsck; timeout -k 10 {E2FSCK_S} e2fsck -n -f ${{loop}}p2 > {FOLDER}/e2fsck.txt 2>&1; code=$?\n\
         head -n {E2FSCK_LINES} {FOLDER}/e2fsck.txt; echo \"@e2fsck-exit=$code\"\n\
         else echo \"@stop=no second partition inside {PARTLABEL}\"; fi\n\
         losetup -d $loop\n\
         echo @done\n"
    )
}

/// The look put into the root and started apart from the connection.
fn start_script(look: &str) -> String {
    format!(
        "mkdir -p {FOLDER}\n\
         cat > {FOLDER}/storage-look.sh <<'END_OF_LOOK'\n{look}END_OF_LOOK\n\
         systemd-run -q --collect --unit=surya-storage-look sh -c 'sh {FOLDER}/storage-look.sh > {FOLDER}/storage.txt 2>&1' && echo @look=on\n"
    )
}

/// What one line of the look tells the outcome: a health value (`…/health_descriptor/NAME:VALUE`, as grep says
/// it), an exit status or why it stopped.
fn told_of(line: &str) -> Option<String> {
    if let Some((_, value)) = line.split_once("/health_descriptor/") {
        return value
            .split_once(':')
            .map(|(name, is)| format!("{name}={is}"));
    }
    ["@dumpe2fs-exit=", "@e2fsck-exit=", "@stop="]
        .iter()
        .any(|key| line.starts_with(key))
        .then(|| line.trim_start_matches('@').to_string())
}

/// What the run says of the look in its outcome: the health values, the exit statuses, and why it stopped short.
fn summary(said: &str) -> String {
    let told: Vec<String> = said.lines().map(str::trim).filter_map(told_of).collect();
    format!("storage, read only (storage.txt): {}", told.join(", "))
}

/// The look, waited for with the lease renewed; a look that does not end in its time is kept as far as it came.
pub fn looked_at(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let gone = |tale: &mut RootTale, why: String| {
        Err(tale.end_on(
            Letter::M,
            format!("the root ended under the look at its storage: {why}"),
        ))
    };
    let look = look_script(&Places::root());
    match ask(rig, facts, tale, &start_script(&look)) {
        Ok(said) if said.out.lines().any(|l| l.trim() == "@look=on") => {}
        Ok(said) => {
            tale.shared.notes.push(format!(
                "the look at the storage was not started: {}{}",
                said.out.trim(),
                said.err.trim()
            ));
            return Ok(());
        }
        Err(why) => return gone(tale, why),
    }
    // one dropped link is no dead root: asked once more
    let asked = |tale: &RootTale, script: &str| {
        ask(rig, facts, tale, script).or_else(|_| {
            rig.pause(RETRY_AFTER_S);
            ask(rig, facts, tale, script)
        })
    };
    let began = rig.seconds();
    let read = format!("grep -qx @done {FOLDER}/storage.txt && echo @ended; true");
    loop {
        rig.pause(HEALTH_EVERY_S);
        if let Err(why) = rig.renew_keeper() {
            return Err(tale.end_on(
                Letter::I,
                format!("under the look at the storage the phone's lease was not renewed: {why}"),
            ));
        }
        let ended = match asked(tale, &read) {
            Ok(said) => said.out.lines().any(|l| l.trim() == "@ended"),
            Err(why) => return gone(tale, why),
        };
        if ended || rig.seconds().saturating_sub(began) >= LOOK_S {
            if !ended {
                tale.shared.notes.push(format!(
                    "the look at the storage did not end within {LOOK_S} s: kept as far as it came"
                ));
            }
            break;
        }
    }
    let said = match asked(tale, &format!("cat {FOLDER}/storage.txt")) {
        Ok(said) => said.out,
        Err(why) => return gone(tale, why),
    };
    rig.keep("storage.txt", &said);
    let told = summary(&said);
    rig.say(&format!("  {told}"));
    tale.shared.notes.push(told);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    /// The look run by `sh` over stand-ins of /sys and of the programs, `ro` what the partition says of its lock.
    fn looked(ro: &str, label: &str) -> (String, String) {
        let dir = std::env::temp_dir().join(format!(
            "surya-storage-look-{}-{ro}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let at = |path: &str| dir.join(path);
        let write = |path: &str, text: &str| {
            std::fs::create_dir_all(at(path).parent().unwrap()).unwrap();
            std::fs::write(at(path), text).unwrap();
        };
        write("class/sda7/uevent", "PARTNAME=modem\n");
        write("class/sda9/uevent", &format!("PARTNAME={label}\n"));
        write(
            "devices/x/health_descriptor/life_time_estimation_a",
            "0x01\n",
        );
        write(
            "devices/x/health_descriptor/life_time_estimation_b",
            "0x01\n",
        );
        write("devices/x/health_descriptor/eol_info", "0x01\n");
        write("loop0p2", "");
        let calls = at("calls");
        let stub = |name: &str, body: &str| {
            write(
                &format!("bin/{name}"),
                &format!(
                    "#!/bin/sh\necho \"{name} $*\" >> {}\n{body}\n",
                    calls.display()
                ),
            );
            let path = at(&format!("bin/{name}"));
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        stub(
            "blockdev",
            &format!("case $1 in --getro) echo {ro} ;; *) echo 4096 ;; esac"),
        );
        stub("losetup", &format!("echo {}", at("loop0").display()));
        stub("dumpe2fs", "echo 'Filesystem state: clean'");
        stub("e2fsck", "echo 'Pass 1'; exit 4");
        stub("dmesg", "echo 'ufshcd-qcom: an error'; echo other");
        stub("udevadm", "true");
        let places = Places {
            class: at("class").display().to_string(),
            devices: at("devices").display().to_string(),
            ufs_stats: at("none").display().to_string(),
            dev: "/dev".into(),
        };
        let script = look_script(&places).replace(FOLDER, dir.to_str().unwrap());
        let path = format!("{}:{}", at("bin").display(), std::env::var("PATH").unwrap());
        let out = std::process::Command::new("sh")
            .args(["-c", &script])
            .env("PATH", path)
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        let ran = std::fs::read_to_string(Path::new(&calls)).unwrap_or_default();
        std::fs::remove_dir_all(dir).unwrap();
        (said, ran)
    }

    #[test]
    fn the_old_filesystem_is_checked_through_a_read_only_loop_of_the_labelled_partition() {
        let (said, ran) = looked("1", "userdata");
        assert!(said.ends_with("@done\n"), "{said}");
        assert!(
            ran.contains(
                "losetup --read-only --find --show --partscan --sector-size 4096 /dev/sda9"
            ),
            "{ran}"
        );
        assert!(ran.contains("e2fsck -n -f "), "{ran}");
        assert!(ran.contains("losetup -d "), "{ran}");
        let told = summary(&said);
        for word in [
            "life_time_estimation_a=0x01",
            "dumpe2fs-exit=0",
            "e2fsck-exit=4",
        ] {
            assert!(told.contains(word), "{told}");
        }
    }

    #[test]
    fn a_partition_not_locked_or_not_there_is_not_looked_into() {
        for (ro, label, word) in [
            ("0", "userdata", "not locked"),
            ("1", "cache", "no partition"),
        ] {
            let (said, ran) = looked(ro, label);
            assert!(summary(&said).contains(word), "{said}");
            assert!(!ran.contains("losetup"), "{ran}");
        }
    }
}
