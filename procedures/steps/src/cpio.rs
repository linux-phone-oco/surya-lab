//! The files of a packed ramdisk, read back from its newc archive (linux Documentation/driver-api/early-userspace/
//! buffer-format.rst): what an image is named after is what it holds, not what was meant to be packed.

/// The data of the last entry named `name` (no leading slash) in the archive: the kernel's later entry wins.
pub fn file<'a>(archive: &'a [u8], name: &str) -> Result<Option<&'a [u8]>, String> {
    const HEADER: usize = 110;
    let mut found = None;
    let mut at = 0;
    while at + HEADER <= archive.len() {
        // an archive is padded to 512 after its trailer
        if archive[at] == 0 {
            at += 4;
            continue;
        }
        let header = &archive[at..at + HEADER];
        if &header[..6] != b"070701" {
            return Err(format!("no newc header at byte {at}"));
        }
        let field = |n: usize| {
            let from = 6 + 8 * n;
            std::str::from_utf8(&header[from..from + 8])
                .ok()
                .and_then(|s| usize::from_str_radix(s, 16).ok())
                .ok_or_else(|| format!("a header field at byte {at} is no number"))
        };
        let (size, name_size) = (field(6)?, field(11)?);
        let data = (at + HEADER + name_size).next_multiple_of(4);
        let cut = || format!("the archive is cut at byte {at}");
        let entry = archive
            .get(at + HEADER..at + HEADER + name_size.saturating_sub(1))
            .ok_or_else(cut)?;
        let bytes = archive.get(data..data + size).ok_or_else(cut)?;
        if entry == name.as_bytes() {
            found = Some(bytes);
        }
        at = (data + size).next_multiple_of(4);
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Read back what lab-tools' own packer wrote: `lpoco bringup initramfs build` is on the lab machine, not in CI,
    /// so the archive here is one of the same form from the host's `cpio`.
    #[test]
    fn a_file_is_read_back_from_an_archive_and_the_later_one_wins() {
        let at = std::env::temp_dir().join(format!("surya-cpio-{}", std::process::id()));
        std::fs::create_dir_all(at.join("bin")).unwrap();
        std::fs::write(at.join("init"), "#!/bin/sh\n").unwrap();
        std::fs::write(at.join("bin/tool"), [0u8, 1, 2, 3, 4]).unwrap();
        let mut cpio = Command::new("sh");
        cpio.arg("-c")
            .arg("printf 'init\\nbin\\nbin/tool\\n' | cpio -o -H newc --quiet")
            .current_dir(&at);
        let one = cpio.output().unwrap();
        assert!(one.status.success(), "{one:?}");
        std::fs::write(at.join("init"), "later\n").unwrap();
        let two = cpio.output().unwrap();
        std::fs::remove_dir_all(&at).unwrap();
        let archive = [one.stdout, two.stdout].concat();
        assert_eq!(file(&archive, "init").unwrap(), Some(b"later\n".as_slice()));
        assert_eq!(
            file(&archive, "bin/tool").unwrap(),
            Some([0u8, 1, 2, 3, 4].as_slice())
        );
        assert_eq!(file(&archive, "bin/none").unwrap(), None);
        assert!(file(&archive[..50], "init").unwrap().is_none());
        assert!(file(b"not an archive".repeat(20).as_slice(), "init").is_err());
    }
}
