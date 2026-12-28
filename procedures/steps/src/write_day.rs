//! The day surya's `boot` and `userdata` are written: what the writer W is asked before the first write and after the
//! last, what the system on storage is asked, and how each answer is judged (procedures/write-day.rs). Nothing here
//! touches a phone; write_day_rig.rs does. Nothing said here carries a partition's sum: only the private files do.
//! shell-logic: phone-side (the questions below run in the writer and in the written system)

use crate::keep::sha256_hex;
use std::collections::BTreeMap;

/// What W is asked first: every block device set read-only before anything is read, then one line a partition: its
/// name (the sdX letters are not the same from one start to the next), node, size in 512-byte sectors and whether it
/// reads as read-only. `@whole` says the listing came to its end.
pub const PARTITIONS: &str = "for n in /sys/class/block/*; do d=${n##*/}; case $d in ram*|loop*|zram*) continue;; esac; \
blockdev --setro /dev/$d; if [ -e $n/partition ]; then echo \"part $(sed -n 's/^PARTNAME=//p' $n/uevent) $d $(cat $n/size) $(blockdev --getro /dev/$d)\"; fi; done; echo @whole";

/// The id the kernel gives one start, as `/proc/sys/kernel/random/boot_id` says it.
pub fn boot_id(said: &str) -> Option<String> {
    said.lines()
        .map(str::trim)
        .find(|l| l.len() == 36 && l.bytes().filter(|b| *b == b'-').count() == 4)
        .map(String::from)
}

/// The sum of a whole partition. A read that fails says `unread`, never a sum.
pub fn sum_question(node: &str) -> String {
    format!(
        "if s=$(sha256sum < /dev/{node}); then echo \"@sum=${{s%% *}}\"; else echo @sum=unread; fi"
    )
}

/// The header of vbmeta: its magic at byte 0 and its flags, a big-endian u32 at byte 120 (libavb
/// avb_vbmeta_image.h, AvbVBMetaImageHeader).
pub fn vbmeta_question(node: &str) -> String {
    format!(
        "echo \"@magic=$(head -c 4 /dev/{node})\"; echo \"@flags=$(dd if=/dev/{node} bs=1 skip=120 count=4 2>/dev/null | od -An -tx1)\""
    )
}

/// image-install's own proof of a written image: its length read past the cache, and summed
/// (image-install 0.3.0 partition_run.rs). Reading only. A read that breaks off says `unread`, not the sum of what came.
pub fn proof_question(node: &str, length: u64) -> String {
    format!("fsync /dev/{node} && blockdev --flushbufs /dev/{node} && s=$(set -o pipefail; head -c {length} /dev/{node} | sha256sum)&& echo \"@sum=${{s%% *}}\" || echo @sum=unread")
}

/// What the root on storage is asked: that `/` is the overlay D lays over the ext4 of the partition named
/// `userdata`, and which set it is: the sums of its own composition and package list.
pub const ON_STORAGE: &str = "echo \"@root=$(findmnt -rno FSTYPE /)\"\n\
echo \"@ext4=$(for d in /sys/fs/ext4/*; do n=${d##*/}; if [ -e /sys/class/block/$n ]; then sed -n 's/^PARTNAME=//p' /sys/class/block/$n/uevent; fi; done | tr '\\n' ' ')\"\n\
echo \"@composition=$(sha256sum < /usr/share/osfact/composition | cut -d' ' -f1)\"\n\
echo \"@packages=$(sha256sum < /usr/share/osfact/packages | cut -d' ' -f1)\"\n\
echo @whole";

/// The value of the line `@key=value`; none where it was not said.
fn said_as<'a>(said: &'a str, key: &str) -> Option<&'a str> {
    said.lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix('@')?
                .strip_prefix(key)?
                .strip_prefix('=')
        })
        .map(str::trim)
}

fn whole(said: &str) -> Result<(), String> {
    said.lines()
        .any(|l| l.trim() == "@whole")
        .then_some(())
        .ok_or_else(|| "the answer did not come to its end".into())
}

/// One partition as W lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    pub name: String,
    pub node: String,
    pub sectors: u64,
}

/// W's answer to [`PARTITIONS`]. A listing cut off, a partition with no name or not read-only, or one of
/// `must_be_there` not there exactly once, is a failure.
pub fn partitions(said: &str, must_be_there: &[String]) -> Result<Vec<Partition>, String> {
    whole(said)?;
    let listed = said
        .lines()
        .filter_map(|l| l.trim().strip_prefix("part "))
        .map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [name, node, sectors, "1"] => Ok(Partition {
                name: name.into(),
                node: node.into(),
                sectors: sectors
                    .parse()
                    .map_err(|_| format!("{node}: size {sectors}"))?,
            }),
            [.., ro] if ro != "1" => Err(format!("not read-only: {l}")),
            _ => Err(format!("a partition without a name or a size: {l}")),
        })
        .collect::<Result<Vec<_>, String>>()?;
    for name in must_be_there {
        let n = listed.iter().filter(|p| &p.name == name).count();
        if n != 1 {
            return Err(format!("{n} partitions are named {name}, not one"));
        }
    }
    Ok(listed)
}

/// The partition of that name; [`partitions`] saw it there once.
pub fn named<'a>(listed: &'a [Partition], name: &str) -> Result<&'a Partition, String> {
    listed
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("no partition is named {name}"))
}

/// The sum in the answer to [`sum_question`] or [`proof_question`]; `unread` or anything else is a failure.
pub fn sum(said: &str) -> Result<String, String> {
    said_as(said, "sum")
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_string)
        .ok_or_else(|| "it could not be read".into())
}

/// Whether the answer to [`vbmeta_question`] is a vbmeta header whose flags are `flags`.
pub fn vbmeta(said: &str, flags: u32) -> Result<(), String> {
    if said_as(said, "magic") != Some("AVB0") {
        return Err("vbmeta does not begin as a vbmeta header".into());
    }
    let bytes: Vec<u8> = said_as(said, "flags")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|b| u8::from_str_radix(b, 16).ok())
        .collect();
    match <[u8; 4]>::try_from(bytes).map(u32::from_be_bytes) {
        Ok(is) if is == flags => Ok(()),
        Ok(is) => Err(format!("vbmeta's flags are {is}, not {flags}")),
        Err(_) => Err("vbmeta's flags could not be read".into()),
    }
}

/// The sum of `bytes` zero bytes: what an erased partition of that size sums to.
pub fn zeroes_sha256(bytes: u64) -> String {
    use sha2::{Digest, Sha256};
    let chunk = vec![0u8; 1 << 20];
    let mut hash = Sha256::new();
    let mut left = bytes;
    while left > 0 {
        let take = left.min(chunk.len() as u64) as usize;
        hash.update(&chunk[..take]);
        left -= take as u64;
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// A partition's name, size and sum, as one line of a private file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sum {
    pub name: String,
    pub sectors: u64,
    pub sha256: String,
}

pub fn sums_text(sums: &[Sum]) -> String {
    sums.iter()
        .map(|s| format!("{} {} {}\n", s.name, s.sectors, s.sha256))
        .collect()
}

pub fn sums_read(text: &str) -> Result<Vec<Sum>, String> {
    text.lines()
        .map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [name, sectors, sha256] => Ok(Sum {
                name: name.into(),
                sectors: sectors
                    .parse()
                    .map_err(|_| "a line has no size".to_string())?,
                sha256: sha256.into(),
            }),
            _ => Err("a line of the sums is not whole".to_string()),
        })
        .collect()
}

/// Passes where every partition that must stay is as it was; else they are named.
pub fn unchanged(before: &[Sum], after: &[Sum]) -> Result<(), String> {
    let different = not_equal(before, after);
    different.is_empty().then_some(()).ok_or_else(|| {
        format!(
            "partitions that must stay are not equal: {}",
            different.join(" ")
        )
    })
}

/// The names of the partitions that are not as they were: a sum that differs, or one more or one less of a name and
/// size. Nothing is said of the sums themselves.
pub fn not_equal(before: &[Sum], after: &[Sum]) -> Vec<String> {
    let by = |sums: &[Sum]| {
        let mut map: BTreeMap<(String, u64), Vec<String>> = BTreeMap::new();
        for s in sums {
            map.entry((s.name.clone(), s.sectors))
                .or_default()
                .push(s.sha256.clone());
        }
        map.values_mut().for_each(|v| v.sort());
        map
    };
    let (before, after) = (by(before), by(after));
    let mut names: Vec<String> = before
        .keys()
        .chain(after.keys())
        .filter(|k| before.get(k) != after.get(k))
        .map(|k| k.0.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// How a written partition's read-back stands against the image the day's set names for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    Equal,
    Different,
    /// the read failed, or its answer did not come
    Unheard,
}

impl Proof {
    /// The answer to [`proof_question`], where one came, against the image's sum.
    pub fn of(answer: Option<&str>, sha256: &str) -> Proof {
        match answer.and_then(|said| sum(said).ok()) {
            Some(is) if is == sha256 => Proof::Equal,
            Some(_) => Proof::Different,
            None => Proof::Unheard,
        }
    }
}

impl std::fmt::Display for Proof {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Proof::Equal => "equal",
            Proof::Different => "NOT equal",
            Proof::Unheard => "not heard",
        })
    }
}

/// What the proofs come to, where they come to anything the day goes on from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proven {
    Whole,
    /// `boot` holds the day's image and `userdata` was read and does not: how surya stands between the two writes. A
    /// `userdata` half written reads the same.
    BootAlone,
}

/// The exit of a `prove` that finds [`Proven::BootAlone`]: neither passed (0) nor failed (1). The library's own exits
/// are 0 to 3, and 128 and more for a signal.
pub const BETWEEN_THE_WRITES: i32 = 4;

/// How that `prove` ends, in its own words.
pub const BETWEEN_THE_WRITES_SAYS: &str = "between the two writes, as expected: boot is proven, userdata is not yet \
     the day's root, nothing else differs, surya is in fastboot. After a write of userdata this is a failed write";

/// `boot` alone is enough only where the stage may stand between the two writes; else every partition must be equal.
pub fn proven(proofs: &[(String, Proof)], may_be_between: bool) -> Result<Proven, String> {
    let not_equal: Vec<&str> = proofs
        .iter()
        .filter(|(_, p)| *p != Proof::Equal)
        .map(|(name, _)| name.as_str())
        .collect();
    let is = |name: &str, proof| proofs.iter().any(|(n, p)| n == name && *p == proof);
    if proofs.is_empty() {
        Err("no partition was proven".into())
    } else if not_equal.is_empty() {
        Ok(Proven::Whole)
    } else if may_be_between
        && not_equal == ["userdata"]
        && is("boot", Proof::Equal)
        && is("userdata", Proof::Different)
    {
        Ok(Proven::BootAlone)
    } else {
        Err(format!(
            "not proven: {}. A partition that was to be written is written again",
            not_equal.join(" ")
        ))
    }
}

/// What the root on storage said against the declared set; nothing where it runs from `userdata` and is that set.
pub fn on_storage(said: &str, composition: &str, packages: &str) -> Result<(), String> {
    whole(said)?;
    let is = |key: &str| said_as(said, key).unwrap_or_default();
    let mut wrong = Vec::new();
    if is("root") != "overlay" {
        wrong.push(format!("/ is {:?}, not D's overlay", is("root")));
    }
    if is("ext4").split_whitespace().collect::<Vec<_>>() != ["userdata"] {
        wrong.push(format!(
            "the mounted ext4 is on {:?}, not userdata alone",
            is("ext4")
        ));
    }
    if is("composition") != sha256_hex(composition.as_bytes()) {
        wrong.push("its composition is not the set's".into());
    }
    if is("packages") != sha256_hex(packages.as_bytes()) {
        wrong.push("its packages are not the set's".into());
    }
    wrong
        .is_empty()
        .then_some(())
        .ok_or_else(|| wrong.join("; "))
}

#[cfg(test)]
#[path = "write_day_tests.rs"]
mod tests;
