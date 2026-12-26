//! Whether the packed root stays as it was built and lets no password in: the timers its targets want, and what sshd
//! is told, read in the tree. Part `stays-as-built` masks the timers; part `lab/usb-access` places sshd's file.

use std::collections::BTreeMap;
use std::path::Path;

/// The timers that may run, the health check's own first: it must be on. systemd's cleaning of /tmp is static in its
/// package. `surya-up.timer` (parts/up.toml) is ours and declared by name: every 30 s it writes the petter's lease in
/// memory while the phone is well, without which the default boot falls back at its window.
const TIMERS: [&str; 3] = [
    "lpoco-health.timer",
    "systemd-tmpfiles-clean.timer",
    "surya-up.timer",
];
/// Where a timer is switched on: a link in a target's `.wants`.
const UNIT_DIRS: [&str; 2] = ["etc/systemd/system", "usr/lib/systemd/system"];

/// What sshd must answer, by its lower-case key.
const SSHD: [(&str, &str); 4] = [
    ("passwordauthentication", "no"),
    ("kbdinteractiveauthentication", "no"),
    ("x11forwarding", "no"),
    ("permitrootlogin", "prohibit-password"),
];
const SSHD_CONFIG: &str = "etc/ssh/sshd_config";
const SSHD_DROPINS: &str = "etc/ssh/sshd_config.d";
const LOCALE: &str = "etc/locale.conf";

fn at(path: &Path, why: impl std::fmt::Display) -> String {
    format!("{}: {why}", path.display())
}

fn entries(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = std::fs::read_dir(dir)
        .map_err(|e| at(dir, e))?
        .map(|e| {
            e.map(|e| e.file_name().to_string_lossy().into_owned())
                .map_err(|e| at(dir, e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    Ok(names)
}

/// systemd's mask of a unit under /etc: a link to /dev/null, or an empty file.
fn masked(tree: &Path, unit: &str) -> bool {
    let path = tree.join(UNIT_DIRS[0]).join(unit);
    match std::fs::read_link(&path) {
        Ok(to) => to == Path::new("/dev/null"),
        Err(_) => path.metadata().is_ok_and(|m| m.is_file() && m.len() == 0),
    }
}

/// The timers a target of the root wants and no mask keeps off.
fn timers_on(tree: &Path) -> Result<Vec<String>, String> {
    let mut on = Vec::new();
    for dir in UNIT_DIRS.map(|d| tree.join(d)) {
        for wants in entries(&dir)?
            .iter()
            .filter(|n| n.ends_with(".target.wants"))
        {
            on.extend(
                entries(&dir.join(wants))?
                    .into_iter()
                    .filter(|n| n.ends_with(".timer") && !masked(tree, n)),
            );
        }
    }
    on.sort();
    on.dedup();
    Ok(on)
}

/// What sshd takes for each key: the first value it reads (sshd_config(5)), the drop-ins read where the `Include`
/// line stands, in name order. A `Match` block ends what holds for every login.
fn sshd_says(tree: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut said = BTreeMap::new();
    let main = tree.join(SSHD_CONFIG);
    let text = std::fs::read_to_string(&main).map_err(|e| at(&main, e))?;
    take(tree, &text, &mut said)?;
    Ok(said)
}

fn take(tree: &Path, text: &str, said: &mut BTreeMap<String, String>) -> Result<(), String> {
    for line in text.lines().map(str::trim) {
        let mut words = line.split_whitespace();
        let Some(key) = words.next().map(str::to_ascii_lowercase) else {
            continue;
        };
        if key.starts_with('#') {
            continue;
        }
        if key == "match" {
            break;
        }
        let value = words.collect::<Vec<_>>().join(" ");
        if key == "include" {
            if value != format!("/{SSHD_DROPINS}/*.conf") {
                return Err(format!("sshd includes {value}, which is not read here"));
            }
            let dir = tree.join(SSHD_DROPINS);
            for name in entries(&dir)?.iter().filter(|n| n.ends_with(".conf")) {
                let file = dir.join(name);
                let text = std::fs::read_to_string(&file).map_err(|e| at(&file, e))?;
                take(tree, &text, said)?;
            }
            continue;
        }
        said.entry(key).or_insert(value);
    }
    Ok(())
}

/// Every way the root at `tree` would change by itself or let a password in, one line each.
fn findings(tree: &Path) -> Result<Vec<String>, String> {
    let on = timers_on(tree)?;
    let mut found: Vec<String> = on
        .iter()
        .filter(|t| !TIMERS.contains(&t.as_str()))
        .map(|t| format!("timer {t} is switched on"))
        .collect();
    if !on.iter().any(|t| t == TIMERS[0]) {
        found.push(format!("timer {} is not switched on", TIMERS[0]));
    }
    let said = sshd_says(tree)?;
    for (key, want) in SSHD {
        let is = said.get(key).map_or("not said", String::as_str);
        if is != want {
            found.push(format!("sshd {key}: {is}, not {want}"));
        }
    }
    // /etc/default/locale is a link to it, and pam_env reads it at every login
    let locale = std::fs::read_to_string(tree.join(LOCALE)).unwrap_or_default();
    if !locale.lines().any(|l| l == "LANG=C.UTF-8") {
        found.push(format!("{LOCALE} does not say LANG=C.UTF-8"));
    }
    Ok(found)
}

pub(crate) fn holds(tree: &Path) -> Result<(), String> {
    let found = findings(tree)?;
    if !found.is_empty() {
        return Err(found.join("\n"));
    }
    println!(
        "the root stays as built: no timer on but {}; sshd takes no password and forwards no X11",
        TIMERS.join(", ")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // both read out of the kept root f83094bc77fd (root.tar.gz), 2026-12-24: Debian's own file, and the names of the
    // timers its targets want
    const SSHD_CAP: &str = include_str!("../tests/fixtures/sshd_config.cap");
    const WANTS_CAP: &str = include_str!("../tests/fixtures/timer-wants.cap");
    const PART: &str = include_str!("../../../parts/stays-as-built.toml");
    const USB_ACCESS: &str = include_str!("../../../parts/lab/usb-access.toml");
    const CHECK: &str = include_str!("../../../tests/health/base/stays-as-built.sh");

    fn put(tree: &Path, path: &str, text: &str) {
        let path = tree.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// The kept root as it was: the wanted timers and Debian's sshd_config.
    fn as_packed(name: &str) -> std::path::PathBuf {
        let tree = std::env::temp_dir().join(format!("surya-built-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        for line in WANTS_CAP.lines() {
            put(&tree, line.trim_start_matches("./"), "[Timer]\n");
        }
        put(&tree, SSHD_CONFIG, SSHD_CAP);
        tree
    }

    /// What our two parts add: the masks as the init writes them, and sshd's file as the part has it.
    fn with_the_parts(tree: &Path) {
        let part: toml::Value = toml::from_str(PART).unwrap();
        for unit in part["services_off"].as_array().unwrap() {
            let path = tree.join(UNIT_DIRS[0]).join(unit.as_str().unwrap());
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink("/dev/null", path).unwrap();
        }
        let access: toml::Value = toml::from_str(USB_ACCESS).unwrap();
        for file in access["file"].as_array().unwrap() {
            let path = file["path"].as_str().unwrap();
            if path.starts_with(SSHD_DROPINS) || path == LOCALE {
                put(tree, path, file["content"].as_str().unwrap());
            }
        }
    }

    #[test]
    fn the_kept_root_is_refused_by_name_and_with_the_parts_it_holds() {
        let tree = as_packed("parts");
        let before = findings(&tree).unwrap().join("\n");
        for word in [
            "apt-daily.timer",
            "apt-daily-upgrade.timer",
            "fstrim.timer",
            "e2scrub_all.timer",
            "dpkg-db-backup.timer",
            "passwordauthentication: not said",
            "x11forwarding: yes",
        ] {
            assert!(before.contains(word), "{word}: {before}");
        }
        with_the_parts(&tree);
        assert_eq!(findings(&tree).unwrap(), Vec::<String>::new());
        std::fs::remove_dir_all(tree).unwrap();
    }

    #[test]
    fn the_declared_timer_is_allowed_and_no_other_of_ours() {
        let tree = as_packed("up");
        with_the_parts(&tree);
        let wants = "etc/systemd/system/timers.target.wants";
        put(&tree, &format!("{wants}/surya-up.timer"), "[Timer]\n");
        assert_eq!(findings(&tree).unwrap(), Vec::<String>::new());
        put(&tree, &format!("{wants}/surya-other.timer"), "[Timer]\n");
        assert_eq!(
            findings(&tree).unwrap(),
            ["timer surya-other.timer is switched on"]
        );
        std::fs::remove_dir_all(tree).unwrap();

        let said = check(
            "undeclared",
            &["lpoco-health.timer", "surya-up.timer", "surya-other.timer"],
            OURS,
        );
        assert!(said.starts_with("root-stays-as-built fail"), "{said}");
        assert!(said.contains("surya-other.timer"), "{said}");
        assert!(!said.contains("surya-up.timer"), "{said}");
    }

    #[test]
    fn a_drop_in_read_after_debians_lines_does_not_count() {
        let tree = as_packed("late");
        with_the_parts(&tree);
        let late: String = SSHD_CAP
            .lines()
            .filter(|l| !l.starts_with("Include"))
            .map(|l| format!("{l}\n"))
            .collect::<String>()
            + "Include /etc/ssh/sshd_config.d/*.conf\n";
        put(&tree, SSHD_CONFIG, &late);
        assert_eq!(
            findings(&tree).unwrap(),
            ["sshd x11forwarding: yes, not no"]
        );
        std::fs::remove_dir_all(tree).unwrap();
    }

    // `sshd -T` of the lab machine's OpenSSH 10.6p2 on the part's four lines, and on Debian's two that matter
    // (sshd-T-debian): the lines of these keys, 2026-12-24
    const OURS: &str = include_str!("../tests/fixtures/sshd-T-ours.cap");
    const DEBIANS: &str = include_str!("../tests/fixtures/sshd-T-debian.cap");

    fn program(dir: &Path, path: &str, text: &str) {
        put(dir, path, text);
        std::fs::set_permissions(dir.join(path), std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The phone's check, run with a `systemctl` that lists these units and an `sshd` that answers `-T` with this.
    fn check(name: &str, units: &[&str], sshd: &str) -> String {
        let dir = std::env::temp_dir().join(format!("surya-check-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let list: String = units
            .iter()
            .map(|u| format!("{u} loaded active waiting words\\n"))
            .collect();
        program(&dir, "systemctl", &format!("#!/bin/sh\nprintf '{list}'\n"));
        program(
            &dir,
            "usr/sbin/sshd",
            &format!("#!/bin/sh\ncat <<'END'\n{sshd}END\n"),
        );
        put(
            &dir,
            "lib.sh",
            "check() { if [ \"$3\" = true ]; then echo \"$1 pass $4\"; else echo \"$1 fail $4\"; fi; }\nsay() { echo \"$1 $3 $4\"; }\n",
        );
        put(&dir, "check.sh", CHECK);
        let path = format!("{}:/usr/bin:/bin", dir.display());
        let out = std::process::Command::new("sh")
            .arg(dir.join("check.sh"))
            .env("PATH", path)
            .env("LPOCO_HEALTH_LIB", dir.join("lib.sh"))
            .env("LPOCO_HEALTH_ROOT", &dir)
            .output()
            .unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        String::from_utf8(out.stdout).unwrap()
    }

    #[test]
    fn the_phones_check_passes_the_two_and_names_another() {
        let two = check("two", &TIMERS, OURS);
        assert!(two.starts_with("root-stays-as-built pass"), "{two}");
        assert!(two.contains("\nsshd-takes-no-password pass"), "{two}");
        let said = check("more", &["lpoco-health.timer", "apt-daily.timer"], DEBIANS);
        assert!(said.starts_with("root-stays-as-built fail"), "{said}");
        assert!(said.contains("apt-daily.timer"), "{said}");
        assert!(
            said.contains("sshd-takes-no-password fail sshd offers: passwordauthentication yes"),
            "{said}"
        );
    }
}
