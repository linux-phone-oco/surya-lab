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

/// An ADSP started before the PD mapper is loaded can come up without its audio services (8 of 42 starts, 0 of 21
/// with the order held).
#[test]
fn the_pd_mapper_is_loaded_before_the_signal_processors() {
    let conf = text("etc/modprobe.d/surya-pd-mapper.conf");
    assert!(
        conf.lines()
            .any(|l| l == "softdep qcom_q6v5_pas pre: qcom_pd_mapper"),
        "{conf}"
    );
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
