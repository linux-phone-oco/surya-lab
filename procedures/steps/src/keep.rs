//! The folder on the lab machine that holds what was read off: mode 700, its files 600, never an older one
//! written over, and the report a person reads. Nothing here touches the phone.

use sha2::{Digest, Sha256};
use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Whether a partition begins with an image of this length and checksum.
pub fn begins_with(partition: &[u8], image_len: usize, image_sha256: &str) -> bool {
    partition
        .get(..image_len)
        .is_some_and(|head| sha256_hex(head) == image_sha256)
}

/// A read-off folder of its own.
#[derive(Debug, Clone)]
pub struct Folder(PathBuf);

impl Folder {
    /// `ROOT/DATE`, or `ROOT/DATE-2`, `-3`, ... where that is there already: an existing folder is never used.
    pub fn new_in(root: &Path, date: &str) -> Result<Folder, String> {
        private_dir(root, true)?;
        for n in 1..100 {
            let name = if n == 1 {
                date.to_string()
            } else {
                format!("{date}-{n}")
            };
            let path = root.join(name);
            if path.exists() {
                continue;
            }
            private_dir(&path, false)?;
            return Ok(Folder(path));
        }
        Err(format!(
            "{}: every folder for {date} is taken",
            root.display()
        ))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Write a new file, mode 600; a file that is there already is not written over.
    pub fn put(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let path = self.0.join(name);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .and_then(|mut f| f.write_all(bytes))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Add to a file of this run (the report, the errors), mode 600.
    pub fn append(&self, name: &str, text: &str) -> Result<(), String> {
        let path = self.0.join(name);
        OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(&path)
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn private_dir(path: &Path, may_exist: bool) -> Result<(), String> {
    DirBuilder::new()
        .recursive(may_exist)
        .mode(0o700)
        .create(path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// What was read and what was not, said without any value off the phone beyond the panel and partition hashes.
#[derive(Debug, Default, Clone)]
pub struct Report {
    /// (file name, bytes, sha256 where it is a partition: a hash of a secret could be guessed back)
    pub read: Vec<(String, usize, Option<String>)>,
    pub not_read: Vec<(String, String)>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn text(&self) -> String {
        let mut t = String::from("read:\n");
        for (name, bytes, hash) in &self.read {
            let hash = hash.as_deref().map_or(String::new(), |h| {
                format!("  sha256 {h} (equal on the phone and here)")
            });
            t.push_str(&format!("  {name}  {bytes} bytes{hash}\n"));
        }
        t.push_str("could not be read:\n");
        if self.not_read.is_empty() {
            t.push_str("  nothing\n");
        }
        for (name, why) in &self.not_read {
            t.push_str(&format!("  {name}: {why}\n"));
        }
        for note in &self.notes {
            t.push_str(&format!("{note}\n"));
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("surya-keep-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn mode(p: &Path) -> u32 {
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn a_partition_is_compared_over_the_length_of_the_image() {
        let image = b"ANDROID!u-boot";
        let mut partition = image.to_vec();
        partition.extend_from_slice(&[0; 100]);
        assert!(begins_with(&partition, image.len(), &sha256_hex(image)));
        partition[9] ^= 1;
        assert!(!begins_with(&partition, image.len(), &sha256_hex(image)));
        assert!(!begins_with(b"AN", image.len(), &sha256_hex(image)));
    }

    #[test]
    fn an_existing_folder_is_left_as_it_is_and_the_new_one_is_private() {
        let root = scratch("folder");
        let first = Folder::new_in(&root, "2026-12-23").unwrap();
        first.put("a", b"first").unwrap();
        let second = Folder::new_in(&root, "2026-12-23").unwrap();
        assert_eq!(second.path(), root.join("2026-12-23-2"));
        assert_eq!(std::fs::read(first.path().join("a")).unwrap(), b"first");
        assert!(first.put("a", b"again").is_err(), "written over");
        assert_eq!(mode(&root), 0o700);
        assert_eq!(mode(second.path()), 0o700);
        assert_eq!(mode(&first.path().join("a")), 0o600);
        first.append("report.txt", "x").unwrap();
        assert_eq!(mode(&first.path().join("report.txt")), 0o600);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
