//! The day's write rehearsed on a disk that lives in the phone's memory (procedures/rehearse-the-write.rs): its
//! values, its letters, what is asked of the writer image W and how each answer is judged. Every bound is one of the
//! judges here and stops the run; the course that asks them is try_write_course.rs.

use sha2::{Digest, Sha256};

/// The partition names of the phone that nothing handed to the write tool may carry.
pub const REAL_NAMES: [&str; 2] = ["boot", "userdata"];
/// Where W's tmpfs for the try disk is mounted; its backing file is below it.
pub const TRY_DIR: &str = "/tmp/try";
/// The logical block of surya's storage, which the try disk has too (procedures/first-write.md).
pub const BLOCK: u64 = 4096;
pub const MIB: u64 = 1024 * 1024;

/// How a run ends. Declared in the order in which they are decided: of all that fit one run, the first here is its
/// outcome. f, h, i, g and a mean what they mean for the start from memory (ending.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Letter {
    F,
    H,
    W,
    L,
    N,
    M,
    T,
    G,
    U,
    I,
    A,
}

impl Letter {
    pub fn letter(self) -> char {
        "fhwlnmtguia".chars().nth(self as usize).unwrap_or('?')
    }

    /// Nothing more is sent to the phone after this letter: what it shows is for a person to read first. Its own lease
    /// still runs out, and W then restarts by itself (but at h, where that is what failed).
    pub fn leaves_the_phone(self) -> bool {
        matches!(self, Letter::F | Letter::H | Letter::W)
    }

    pub fn words(self) -> &'static str {
        match self {
            Letter::A => "the run went as this stage says it should, and W is gone from the phone",
            Letter::F => "nothing answers within all bounds",
            Letter::H => "the image outlives its lapsed lease",
            Letter::W => "a sector of the real storage was written or discarded, or whether one was cannot be read",
            Letter::L => "a real block device would not go read-only, or was not read-only when read again",
            Letter::N => "a name or a target was refused: a real partition name in what the tool is handed, a try name on a real disk, or a target that is not a loop device over a file in a tmpfs",
            Letter::M => "too little memory: the run did not make its disk",
            Letter::T => "a temperature at or over the bound, or none readable",
            Letter::G => "a condition not met: the start was not made",
            Letter::U => "the write tool failed, or the try disk does not hold what it must",
            Letter::I => "the run did not go as planned: it was cut short or ended another way than the letters here",
        }
    }

    pub fn next(self) -> &'static str {
        match self {
            Letter::A => "the stage is done. On the phone only good is run: write-day's before and compare come next, in a visit of their own right before the write",
            Letter::F => "stop, touch nothing, tell the lane coordinator: the author is asked for one key press",
            Letter::H => "STOP AND LEAVE THE PHONE: the petter's fault; no other start, nothing more is sent; the lane coordinator is told at once",
            Letter::W => "STOP AND LEAVE THE PHONE: no other run, no write, nothing more is sent; the lane coordinator is told with the run's folder",
            Letter::L => "no other run: the lane coordinator decides how the real storage is held before anything is written to the try disk",
            Letter::N => "no other run until the name or target that was refused is explained",
            Letter::M => "read memory.txt: the sizes in device.toml or what W holds in memory",
            Letter::T => "read the run's folder; the phone cools; the lane coordinator decides",
            Letter::G => "put right what the run says was not met, then the run may be made",
            Letter::U => "read the tool's log in the run's folder; no other run until the step that failed is explained",
            Letter::I => "read the run's folder; no other run until it is explained",
        }
    }
}

/// Why a run stopped.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub letter: Letter,
    pub why: String,
}

pub fn stop(letter: Letter, why: impl Into<String>) -> Stop {
    Stop {
        letter,
        why: why.into(),
    }
}

/// The sizes and bounds of the rehearsal (device.toml [procedures.surya-rehearse-the-write]).
#[derive(Debug, Clone)]
pub struct Bounds {
    pub try_boot: String,
    pub try_data: String,
    pub boot_mib: u64,
    pub data_mib_most: u64,
    pub data_mib_least: u64,
    pub reserve_mib: u64,
    /// millidegrees; the run ends at or over it
    pub hot: u64,
    pub speed_read_mib: u64,
}

impl Bounds {
    pub fn names(&self) -> [&str; 2] {
        [&self.try_boot, &self.try_data]
    }

    /// The memory without which the run does not begin, MiB.
    pub fn floor_mib(&self) -> u64 {
        self.boot_mib + self.data_mib_least + self.reserve_mib + DISK_EDGES_MIB
    }
}

/// The MiB before the first partition and after the last, where the GPT lies.
pub const DISK_EDGES_MIB: u64 = 2;

/// Every block device W lists but those that are no storage (loop, ram, zram), each with its read-only flag and
/// partition name. With `set`, each is first told to be read-only.
pub fn lock_question(class: &str, set: bool) -> String {
    let set = if set {
        "blockdev --setro /dev/$n 2>&1; "
    } else {
        ""
    };
    format!(
        "for b in {class}/*; do n=${{b##*/}}; case $n in loop*|ram*|zram*|'*') continue;; esac; {set}\
         echo \"@\"\"dev $n ro=$(cat $b/ro) name=$(sed -n 's/^PARTNAME=//p' $b/uevent)\"; done; echo @\"\"whole"
    )
}

/// One real block device as W showed it.
#[derive(Debug, Clone, PartialEq)]
pub struct Real {
    pub node: String,
    pub read_only: bool,
    pub name: String,
}

/// The real block devices of the answer to [`lock_question`]: all of them read-only, or the run ends.
pub fn judge_locked(said: &str) -> Result<Vec<Real>, Stop> {
    let lines = || said.lines().map(str::trim);
    if !lines().any(|l| l == "@whole") {
        return Err(stop(Letter::L, "the list of block devices is not whole"));
    }
    let all: Vec<Real> = lines()
        .filter_map(|l| l.strip_prefix("@dev "))
        .filter_map(|l| {
            let (node, rest) = l.split_once(" ro=")?;
            let (ro, name) = rest.split_once(" name=").unwrap_or((rest, ""));
            Some(Real {
                node: node.into(),
                read_only: ro == "1",
                name: name.into(),
            })
        })
        .collect();
    if all.is_empty() {
        return Err(stop(Letter::L, "no real block device was listed"));
    }
    let open: Vec<&str> = all
        .iter()
        .filter(|r| !r.read_only)
        .map(|r| r.node.as_str())
        .collect();
    if open.is_empty() {
        Ok(all)
    } else {
        Err(stop(
            Letter::L,
            format!("not read-only when read back: {}", open.join(" ")),
        ))
    }
}

/// No real disk carries a try name.
pub fn judge_no_try_name(real: &[Real], bounds: &Bounds) -> Result<(), Stop> {
    match real
        .iter()
        .find(|r| bounds.names().contains(&r.name.as_str()))
    {
        Some(r) => Err(stop(
            Letter::N,
            format!("the real disk {} carries the try name {}", r.node, r.name),
        )),
        None => Ok(()),
    }
}

/// Every place of `value` that names a partition the tool may write or read and holds one of [`REAL_NAMES`].
pub fn real_names_in(value: &toml::Value) -> Vec<String> {
    fn walk(at: &str, key: &str, value: &toml::Value, found: &mut Vec<String>) {
        match value {
            toml::Value::Table(table) => {
                for (key, value) in table {
                    walk(&format!("{at}.{key}"), key, value, found);
                }
            }
            toml::Value::Array(all) => {
                for value in all {
                    walk(at, key, value, found);
                }
            }
            toml::Value::String(said) => {
                let names_partitions = matches!(key, "partlabel" | "partition" | "allow");
                let real = REAL_NAMES.iter().any(|name| {
                    (names_partitions && said == name)
                        || said.contains(&format!("by-name/{name}"))
                        || said.contains(&format!("by-partlabel/{name}"))
                        || said.contains(&format!("PARTNAME={name}"))
                }) || said == "userdata";
                if real {
                    found.push(format!("{at} = {said}"));
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk("", "", value, &mut found);
    found
}

/// What the tool is handed names no real partition.
pub fn judge_handed(what: &str, text: &str) -> Result<(), Stop> {
    let value: toml::Table = toml::from_str(text)
        .map_err(|e| stop(Letter::N, format!("{what} does not read as TOML: {e}")))?;
    let found = real_names_in(&toml::Value::Table(value));
    if found.is_empty() {
        Ok(())
    } else {
        Err(stop(
            Letter::N,
            format!("{what} holds a real partition name: {}", found.join("; ")),
        ))
    }
}

/// Every partition W shows under a try name, with what its disk really is: the file behind it, if it is a loop
/// device, and the file system that file lies in.
pub fn target_question(class: &str, bounds: &Bounds) -> String {
    let [boot, data] = bounds.names();
    format!(
        "for b in {class}/*; do l=$(sed -n 's/^PARTNAME=//p' $b/uevent 2>/dev/null); case $l in {boot}|{data}) \
         d=$(readlink -f $b); d=${{d%/*}}; d=${{d##*/}}; f=$(cat {class}/$d/loop/backing_file 2>/dev/null); \
         t=; [ -z \"$f\" ] || t=$(stat -f -c %T \"$f\"); \
         echo \"@\"\"part $l ${{b##*/}} disk=$d sectors=$(cat $b/size) block=$(cat {class}/$d/queue/logical_block_size) \
         fs=${{t:--}} file=${{f:--}}\";; esac; done; echo @\"\"whole"
    )
}

/// The nodes of the two try partitions.
#[derive(Debug, Clone, PartialEq)]
pub struct Targets {
    pub boot: String,
    pub data: String,
}

/// The try partitions are what they must be: one of each name, on a loop device whose backing file lies in a tmpfs
/// below [`TRY_DIR`], of 4096-byte blocks and the declared size. Read from the device, never taken from its name.
pub fn judge_target(said: &str, bounds: &Bounds, data_mib: u64) -> Result<Targets, Stop> {
    let refused = |why: String| stop(Letter::N, why);
    if !said.lines().any(|l| l.trim() == "@whole") {
        return Err(refused("the try partitions' list is not whole".into()));
    }
    let node = |name: &str, mib: u64| {
        let all: Vec<Vec<&str>> = said
            .lines()
            .filter_map(|l| l.trim().strip_prefix("@part "))
            .map(|l| l.split_whitespace().collect())
            .filter(|w: &Vec<&str>| w.first() == Some(&name))
            .collect();
        let [words] = all.as_slice() else {
            return Err(refused(format!(
                "{} partitions are named {name}, not one",
                all.len()
            )));
        };
        let value = |key: &str| {
            words
                .iter()
                .find_map(|w| w.strip_prefix(key))
                .unwrap_or_default()
        };
        let (node, disk) = (words.get(1).copied().unwrap_or_default(), value("disk="));
        let is_loop = disk
            .strip_prefix("loop")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !is_loop || value("file=") == "-" {
            return Err(refused(format!(
                "{name} is {node} on {disk}, which is no loop device with a backing file"
            )));
        }
        if value("fs=") != "tmpfs" || !value("file=").starts_with(&format!("{TRY_DIR}/")) {
            return Err(refused(format!(
                "{name}'s disk {disk} is backed by {} on {}, not by a file of the run's tmpfs",
                value("file="),
                value("fs=")
            )));
        }
        if value("block=") != BLOCK.to_string() {
            return Err(refused(format!(
                "{disk} has blocks of {} bytes, not {BLOCK}",
                value("block=")
            )));
        }
        if value("sectors=").parse() != Ok(mib * MIB / 512) {
            return Err(refused(format!(
                "{name} has {} sectors of 512 bytes, not the {mib} MiB declared",
                value("sectors=")
            )));
        }
        Ok(node.to_string())
    };
    Ok(Targets {
        boot: node(&bounds.try_boot, bounds.boot_mib)?,
        data: node(&bounds.try_data, data_mib)?,
    })
}

/// The data partition's size in MiB, from what /proc/meminfo says; under the floor the run does not begin. What the
/// disk does not take is left to: the files of the disk as the page cache of the loop device holds them a second
/// time until written back, the tool's staged first MiB and its receiver, sockets, and W's own programs (lease,
/// petter, shell) growing while the run lasts; a tmpfs cannot be reclaimed and W has no swap.
pub fn data_mib(meminfo: &str, bounds: &Bounds) -> Result<u64, Stop> {
    let available = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemAvailable:"))
        .and_then(|l| l.split_whitespace().next())
        .and_then(|kb| kb.parse::<u64>().ok())
        .map(|kb| kb / 1024)
        .ok_or_else(|| stop(Letter::M, "MemAvailable was not read"))?;
    if available < bounds.floor_mib() {
        return Err(stop(
            Letter::M,
            format!(
                "MemAvailable {available} MiB is under the floor of {} MiB ({} boot + {} data at least + {} kept \
                 free + {DISK_EDGES_MIB})",
                bounds.floor_mib(),
                bounds.boot_mib,
                bounds.data_mib_least,
                bounds.reserve_mib
            ),
        ));
    }
    Ok(
        (available - bounds.boot_mib - bounds.reserve_mib - DISK_EDGES_MIB)
            .min(bounds.data_mib_most),
    )
}

/// Every temperature the kernel names, millidegrees, one a line.
pub const TEMPERATURES: &str =
    "for z in /sys/class/thermal/thermal_zone*; do cat $z/temp 2>/dev/null; done; true";

/// The highest of them: under the bound, or the run ends.
pub fn judge_temperature(said: &str, hot: u64) -> Result<u64, Stop> {
    let highest = said
        .lines()
        .filter_map(|l| l.trim().parse::<u64>().ok())
        // a zone with no sensor answers with a number no chip has
        .filter(|t| *t < 200_000)
        .max()
        // nothing over nought is a sensor that was not read, not a cold phone
        .filter(|t| *t > 0)
        .ok_or_else(|| stop(Letter::T, "no temperature was read"))?;
    if highest >= hot {
        return Err(stop(
            Letter::T,
            format!("{highest} millidegrees is at or over the bound of {hot}"),
        ));
    }
    Ok(highest)
}

/// The closing line's part for the temperature: what was read, or that nothing was.
pub fn says_hottest(hottest: Option<u64>) -> String {
    hottest.map_or_else(
        || "temperature not measured".into(),
        |t| format!("highest temperature {t} millidegrees"),
    )
}

/// Whether a line of a shell's answer, which holds the command echoed too, is `sha256sum`'s with this sum.
pub fn says_sum(said: &str, sum: &str) -> bool {
    said.lines()
        .any(|l| l.split_whitespace().next() == Some(sum))
}

/// Every byte received over the network since W started, from /proc/net/dev.
pub fn received(said: &str) -> u64 {
    said.lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(name, _)| name.trim() != "lo")
        .filter_map(|(_, counts)| counts.split_whitespace().next()?.parse::<u64>().ok())
        .sum()
}

/// A bounded read of one real device, nothing of it kept, timed by the uptime.
pub fn speed_question(node: &str, mib: u64) -> String {
    format!(
        "echo 3 > /proc/sys/vm/drop_caches; read a _ < /proc/uptime; \
         dd if=/dev/{node} of=/dev/null bs=1M count={mib} 2>/dev/null && {{ read b _ < /proc/uptime; echo \"@\"\"speed $a $b\"; }}"
    )
}

/// The seconds that read took.
pub fn speed_seconds(said: &str) -> Option<f64> {
    let line = said
        .lines()
        .find_map(|l| l.trim().strip_prefix("@speed "))?;
    let (from, to) = line.split_once(' ')?;
    Some(to.parse::<f64>().ok()? - from.parse::<f64>().ok()?)
}

pub fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
#[path = "try_write_tests.rs"]
mod tests;
