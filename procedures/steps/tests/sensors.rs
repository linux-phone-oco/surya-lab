//! The part sensors without a phone, read from `parts/sensors.toml`: the sensor files the DSP is served are made anew at
//! each start in memory, nothing of the phone's storage is named, and no rule turns the accelerometer (the firmware at
//! 971dfbf does; a second turn would undo it).

const PART: &str = include_str!("../../../parts/sensors.toml");

fn placed() -> Vec<(String, String)> {
    let part: toml::Value = toml::from_str(PART).expect("a part");
    part["file"]
        .as_array()
        .expect("files")
        .iter()
        .map(|f| {
            let word = |key: &str| f[key].as_str().expect(key).to_string();
            (word("path"), word("content"))
        })
        .collect()
}

fn text(path: &str) -> String {
    placed()
        .into_iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("the part places no {path}"))
        .1
}

/// The lines that are not comments, of every file the part places.
fn lines() -> Vec<String> {
    placed()
        .iter()
        .flat_map(|(_, text)| text.lines())
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(String::from)
        .collect()
}

#[test]
fn what_the_dsp_is_served_is_made_anew_at_each_start_in_memory() {
    let unit = text("etc/systemd/system/hexagonrpcd-adsp-sensorspd.service");
    let root = unit
        .lines()
        .find_map(|l| l.strip_prefix("ExecStart="))
        .and_then(|l| l.split_whitespace().skip_while(|w| *w != "-R").nth(1))
        .expect("the daemon's -R");
    assert!(root.starts_with("/run/"), "{root}");
    let made = text("etc/tmpfiles.d/surya-sensors.conf");
    let copy = format!("C {root} ");
    assert!(made.lines().any(|l| l.starts_with(&copy)), "{made}");
}

/// iio-sensor-proxy asks polkit before any claim of a sensor; without polkit's daemon it denies each, root's too, and
/// no proximity is ever read.
#[test]
fn the_part_brings_the_daemon_the_sensor_claims_are_asked_of() {
    let part: toml::Value = toml::from_str(PART).unwrap();
    let packages = part["packages"].as_array().unwrap();
    for name in ["iio-sensor-proxy", "polkitd"] {
        assert!(packages.iter().any(|p| p.as_str() == Some(name)), "{name}");
    }
}

/// An ADSP started before the PD mapper is loaded can come up without its audio services (8 of 42 starts, 0 of 21
/// with the order held).
/// The same for qrtr-smd: loaded after the DSP opened its channel, it can miss the DSP's greeting, and no service of the
/// DSP is known for that start (5 of 37 starts without a sensor).
#[test]
fn the_pd_mapper_and_qrtr_are_loaded_before_the_signal_processors() {
    let conf = text("etc/modprobe.d/surya-pd-mapper.conf");
    assert!(
        conf.lines()
            .any(|l| l == "softdep qcom_q6v5_pas pre: qcom_pd_mapper qrtr-smd"),
        "{conf}"
    );
}

/// At multi-user the daemon's condition can be asked before the device is there, and it is then skipped for the whole start
/// (1 of 37): the device itself asks for it.
#[test]
fn the_device_starts_the_daemon_that_serves_the_sensor_files() {
    let rules = text("etc/udev/rules.d/90-surya-sensors.rules");
    assert!(
        rules
            .lines()
            .any(|l| l.contains(r#"KERNEL=="fastrpc-adsp""#)
                && l.contains(r#"TAG+="systemd""#)
                && l.contains(r#"ENV{SYSTEMD_WANTS}+="hexagonrpcd-adsp-sensorspd.service""#)),
        "{rules}"
    );
}

/// A firmware request is looked up in the root the kernel then stands in (init's): in the ramdisk until it hands over,
/// which holds no firmware, and the ADSP asks once. So the ramdisk loads no processor's driver: the root's udev does.
#[test]
fn the_ramdisk_loads_no_signal_processors_driver() {
    let device: toml::Value = toml::from_str(include_str!("../../../device.toml")).unwrap();
    let load = device["procedures"]["surya-pack-small-image"]["load"]
        .as_str()
        .expect("the ramdisk's modules");
    assert!(load.contains("qcom-wdt"), "{load}");
    for word in ["remoteproc", "q6v5"] {
        assert!(!load.contains(word), "{word}: {load}");
    }
}

#[test]
fn nothing_of_the_phones_storage_is_named_and_nothing_turns_the_accelerometer() {
    for line in lines() {
        for word in [
            "/var/lib/",
            "/mnt/",
            "/dev/disk",
            "partlabel",
            "ACCEL_MOUNT_MATRIX",
        ] {
            assert!(!line.contains(word), "{word}: {line}");
        }
    }
}

/// Captured: the old system's ADSP lines; a module's load line and a probe line of a virtual machine running surya's
/// kernel with the two switches on. NOT CAPTURED: the phone's own mapper lines, so its names and times are put into the
/// captured lines here; the first start with this part shows them.
const ADSP: &str = include_str!("fixtures/adsp-boot.cap");
const SWITCHES: &str = include_str!("fixtures/initcall-debug-vm.cap");

/// The captured line that holds `words`, at `time` and with `from` said as `to`.
fn captured(words: &str, time: &str, from: &str, to: &str) -> String {
    let line = SWITCHES.lines().find(|l| l.contains(words)).expect(words);
    let rest = &line[line.find(']').expect("a time")..];
    format!("[{time:>12}{}\n", rest.replace(from, to))
}

/// A start's kernel log with the mapper loaded at `loaded` and probed at `served`, beside the ADSP's own lines.
fn start_log(loaded: &str, served: &str) -> String {
    ADSP.to_string()
        + &captured("allocation order", loaded, "", "")
        + &captured(
            "allocation order",
            "10.950000",
            "qcom_pd_mapper",
            "qcom_q6v5_pas",
        )
        + &captured(
            "probe of",
            served,
            "0000:00:02.0",
            "qcom_common.pd-mapper.0",
        )
}

fn says(log: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "surya-mapper-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("klog"), log).unwrap();
    std::fs::write(
        dir.join("journalctl"),
        format!("#!/bin/sh\ncat '{}'\n", dir.join("klog").display()),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        dir.join("journalctl"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::process::Command::new("sh")
        .arg(base.join("../../tests/health/base/adsp-mapper-first.sh"))
        .env(
            "LPOCO_HEALTH_LIB",
            base.join("tests/fixtures/lpoco-health-0.65.6-lib.sh.cap"),
        )
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_mapper_is_first_only_when_it_was_loaded_before_the_boot_and_serves_before_the_adsp_is_up() {
    // the ADSP is told to boot at 11.118 s and is up at 11.320 s
    let line = says(&start_log("10.900000", "11.200000"));
    assert!(
        line.starts_with("pass adsp-mapper-first sensors")
            && line.contains("loaded at 10.900000 s, the processors' driver at 10.950000 s, ADSP told to boot at 11.117981 s"),
        "{line}"
    );
    // without the order the processors' driver is loaded first, and another processor's start may load the mapper in
    // time for the ADSP only by luck
    let late = ADSP.to_string()
        + &captured(
            "allocation order",
            "10.000000",
            "qcom_pd_mapper",
            "qcom_q6v5_pas",
        )
        + &captured("allocation order", "10.900000", "", "")
        + &captured(
            "probe of",
            "11.200000",
            "0000:00:02.0",
            "qcom_common.pd-mapper.0",
        );
    let line = says(&late);
    assert!(line.starts_with("fail "), "{line}");
    // loaded while the ADSP already boots, though registered before it is up: an order the card may survive
    let line = says(&start_log("11.200000", "11.250000"));
    assert!(line.starts_with("fail "), "{line}");
    // loaded in time, registered only after the ADSP is up
    let line = says(&start_log("10.900000", "11.400000"));
    assert!(line.starts_with("fail "), "{line}");
    // the switches were not on: the two moments are not said, and that is no pass
    let line = says(ADSP);
    assert!(
        line.starts_with("fail ") && line.contains("loaded at never said"),
        "{line}"
    );
}
