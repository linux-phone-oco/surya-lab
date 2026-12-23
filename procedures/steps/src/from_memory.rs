//! One start from memory of the image the phone already holds: which phone in fastboot may be told to, and what
//! its answer was. Decisions only, on text; nothing here flashes, erases or switches a slot.

/// The serials `fastboot devices` lists in fastboot (`SERIAL<tab>fastboot`, lab-tools devlab/src/fastboot.rs).
pub fn in_fastboot(devices: &str) -> Vec<String> {
    devices
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let serial = w.next()?;
            (w.next() == Some("fastboot")).then(|| serial.to_string())
        })
        .collect()
}

/// The phone in fastboot that may be told to start the image.
#[derive(Debug, PartialEq)]
pub struct Chosen {
    pub serial: String,
    /// the serial is not the chip's own number in hex: the person is told
    pub differs_from_chip: bool,
}

/// Exactly one phone in fastboot, its bootloader naming this product, and not another serial than the one
/// device.toml declares. `chip` is the number the old system read off the chip.
pub fn choose(
    serials: &[String],
    product: Option<&str>,
    want_product: &str,
    declared: Option<&str>,
    chip: Option<u64>,
) -> Result<Chosen, String> {
    let serial = match serials {
        [one] => one,
        [] => return Err("no phone is in fastboot".into()),
        many => {
            return Err(format!(
                "{} phones are in fastboot ({}): unplug every one but this phone",
                many.len(),
                many.join(", ")
            ))
        }
    };
    if serial.is_empty() || !serial.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("not a fastboot serial: {serial:?}"));
    }
    if product != Some(want_product) {
        return Err(format!(
            "the phone in fastboot says product {}, not {want_product}: nothing is started",
            product.unwrap_or("nothing")
        ));
    }
    if let Some(d) = declared {
        if d != serial {
            return Err(format!(
                "the phone in fastboot is {serial}, device.toml declares {d}: nothing is started"
            ));
        }
    }
    let differs_from_chip = chip.is_none_or(|n| u64::from_str_radix(serial, 16) != Ok(n));
    Ok(Chosen {
        serial: serial.clone(),
        differs_from_chip,
    })
}

/// Whether the phone's boot partition begins with the kept image.
pub fn begins_with(partition: &[u8], image_len: usize, image_sha256: &str) -> bool {
    partition
        .get(..image_len)
        .is_some_and(|head| crate::keep::sha256_hex(head) == image_sha256)
}

/// What the phone did with the one start from memory.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Took,
    /// with the bootloader's words
    Refused(String),
    NotSeen(String),
}

/// From what `lpoco lab fastboot boot now` printed (devlab/src/fastboot.rs, `boot`) and whether the old system
/// answered afterwards.
pub fn verdict(boot: &str, system_answered: bool) -> Verdict {
    if let Some(at) = boot.find("fastboot said: ") {
        let words = &boot[at + "fastboot said: ".len()..];
        let words = words.split("\nafter:").next().unwrap_or(words);
        return Verdict::Refused(words.trim().trim_end_matches(')').to_string());
    }
    if boot.contains("back in fastboot after") {
        return Verdict::Refused("it left fastboot and came back to it".into());
    }
    if !boot.contains("left fastboot after") {
        return Verdict::NotSeen("lpoco lab did not see the phone leave fastboot".into());
    }
    if system_answered {
        Verdict::Took
    } else {
        Verdict::NotSeen("it left fastboot and the old system did not answer".into())
    }
}

impl Verdict {
    pub fn text(&self) -> String {
        match self {
            Verdict::Took => "start from memory: took it. The bootloader accepted the image, the phone left \
                fastboot and the old system answered. Not told apart by this: a start from memory that failed \
                silently and fell back to the same image on storage."
                .into(),
            Verdict::Refused(words) => format!(
                "start from memory: refused. The bootloader's words: {words}\nHold the power key until the phone \
                 restarts: it starts what is on its storage."
            ),
            Verdict::NotSeen(what) => format!(
                "start from memory: not seen ({what}).\nHold the power key until the phone restarts: it starts \
                 what is on its storage."
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keep::sha256_hex;

    fn list(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| s.to_string()).collect()
    }

    // the serial the backlog item surya-fastboot-serial expects and the chip number it is the hex of
    const SERIAL: &str = "dc21014b";
    const CHIP: u64 = 3_693_150_539;

    fn pick(
        serials: &[&str],
        product: Option<&str>,
        declared: Option<&str>,
    ) -> Result<Chosen, String> {
        choose(&list(serials), product, "surya", declared, Some(CHIP))
    }

    #[test]
    fn only_a_single_surya_is_told_to_start() {
        let devices = "dc21014b\tfastboot\nFA81N1A00790\tfastboot\nx\tsideload\n";
        assert_eq!(in_fastboot(devices), list(&["dc21014b", "FA81N1A00790"]));
        let e = pick(&["dc21014b", "FA81N1A00790"], Some("surya"), None).unwrap_err();
        assert!(e.starts_with("2 phones are in fastboot"), "{e}");
        assert!(pick(&[], Some("surya"), None).is_err());
        let e = pick(&["FA81N1A00790"], Some("walleye"), None).unwrap_err();
        assert!(e.contains("walleye"), "{e}");
        assert!(pick(&[SERIAL], None, None).is_err());
        let e = pick(&[SERIAL], Some("surya"), Some("00000000")).unwrap_err();
        assert!(e.contains("declares 00000000"), "wrong serial: {e}");
        let ok = pick(&[SERIAL], Some("surya"), Some(SERIAL)).unwrap();
        assert!(!ok.differs_from_chip);
        assert!(
            pick(&["0badc0de"], Some("surya"), None)
                .unwrap()
                .differs_from_chip
        );
    }

    #[test]
    fn the_boot_partition_is_compared_over_the_length_of_the_image() {
        let image = b"ANDROID!u-boot";
        let mut partition = image.to_vec();
        partition.extend_from_slice(&[0; 100]);
        assert!(begins_with(&partition, image.len(), &sha256_hex(image)));
        partition[9] ^= 1;
        assert!(!begins_with(&partition, image.len(), &sha256_hex(image)));
        assert!(!begins_with(b"AN", image.len(), &sha256_hex(image)));
    }

    // captured from lpoco lab on the Pixel 2: research/surya-read-off-before-the-wipe, README.md there
    const TOOK: &str =
        include_str!("../../../research/surya-read-off-before-the-wipe/2026-12-23/walleye-boot-left-fastboot.txt");
    const REFUSED: &str = include_str!(
        "../../../research/surya-read-off-before-the-wipe/2026-12-23/walleye-boot-refused.txt"
    );

    #[test]
    fn the_answer_is_read_off_what_lpoco_lab_printed() {
        assert_eq!(verdict(TOOK, true), Verdict::Took);
        assert!(matches!(verdict(TOOK, false), Verdict::NotSeen(_)));
        let Verdict::Refused(words) = verdict(REFUSED, false) else {
            panic!("not refused: {:?}", verdict(REFUSED, false));
        };
        assert!(
            words.contains("Failed to load/authenticate boot image: Load Error"),
            "{words}"
        );
        assert!(!words.contains("after:"), "{words}");
        assert!(Verdict::Refused(words)
            .text()
            .contains("Hold the power key"));
        assert!(matches!(verdict("", true), Verdict::NotSeen(_)));
    }
}
