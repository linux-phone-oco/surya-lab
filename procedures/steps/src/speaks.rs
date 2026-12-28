//! Which system answers over ssh. surya has our Debian on its storage and a candidate is started from memory beside
//! it: both answer at one address with one key, so every reading says first which one speaks. The one question and its
//! two judgements are here and nowhere else, so that lpoco-health's typed reading can take their place.
//! shell-logic: phone-side (the question and the guard run in the system that is asked)

use crate::keep::sha256_hex;
use crate::write_day::{boot_id, said_as, whole};

/// What a system is asked: the id of this start, what `/` is, the partitions whose ext4 is mounted, and which set it
/// is by the sums of its own composition and package list.
pub const QUESTION: &str = "echo \"@boot=$(cat /proc/sys/kernel/random/boot_id)\"\n\
echo \"@root=$(findmnt -rno FSTYPE /)\"\n\
echo \"@ext4=$(for d in /sys/fs/ext4/*; do n=${d##*/}; if [ -e /sys/class/block/$n ]; then sed -n 's/^PARTNAME=//p' /sys/class/block/$n/uevent; fi; done | tr '\\n' ' ')\"\n\
echo \"@composition=$(sha256sum < /usr/share/osfact/composition | cut -d' ' -f1)\"\n\
echo \"@packages=$(sha256sum < /usr/share/osfact/packages | cut -d' ' -f1)\"\n\
echo @whole";

/// The exit of a script whose [`guard`] found another system than the one it is for.
pub const ANOTHER_SYSTEM: i32 = 97;

/// What goes before a script that is for the start `boot` and no other: nothing after it runs on another system.
pub fn guard(boot: &str) -> String {
    format!(
        "b=$(cat /proc/sys/kernel/random/boot_id); [ \"$b\" = '{boot}' ] || {{ echo \"another system answers: boot id $b, not {boot}: nothing was run on it\" >&2; exit {ANOTHER_SYSTEM}; }}\n"
    )
}

/// A set by the sums of the two lists a root of it carries in /usr/share/osfact.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetSums {
    pub composition: String,
    pub packages: String,
}

impl SetSums {
    pub fn of(composition: &str, packages: &str) -> SetSums {
        SetSums {
            composition: sha256_hex(composition.as_bytes()),
            packages: sha256_hex(packages.as_bytes()),
        }
    }
}

/// A system's whole answer to [`QUESTION`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaking {
    pub boot: String,
    root: String,
    ext4: Vec<String>,
    set: SetSums,
}

/// A cut answer, or one without a boot id, tells no system from another.
pub fn read(said: &str) -> Result<Speaking, String> {
    whole(said)?;
    let is = |key: &str| said_as(said, key).unwrap_or_default().to_string();
    let boot = boot_id(&is("boot"))
        .filter(|id| id.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit()))
        .ok_or("no boot id is said")?;
    Ok(Speaking {
        boot,
        root: is("root"),
        ext4: is("ext4").split_whitespace().map(String::from).collect(),
        set: SetSums {
            composition: is("composition"),
            packages: is("packages"),
        },
    })
}

impl Speaking {
    /// The Debian kept on the storage: `/` is the overlay D lays over the ext4 of `userdata` alone, and it is `set`.
    pub fn kept_base(&self, set: &SetSums) -> Result<(), String> {
        let mut wrong = Vec::new();
        if self.root != "overlay" {
            wrong.push(format!("/ is {:?}, not D's overlay", self.root));
        }
        if self.ext4 != ["userdata"] {
            wrong.push(format!(
                "the mounted ext4 is on {:?}, not userdata alone",
                self.ext4
            ));
        }
        self.is_the_set(set, wrong)
    }

    /// A root started from memory: `/` is the tmpfs it was unpacked into, nothing of `userdata` is mounted, and it is
    /// `set`.
    pub fn from_memory(&self, set: &SetSums) -> Result<(), String> {
        let mut wrong = Vec::new();
        if self.root != "tmpfs" {
            wrong.push(format!("/ is {:?}, not a tmpfs in memory", self.root));
        }
        if self.ext4.iter().any(|p| p == "userdata") {
            wrong.push("it stands on userdata".into());
        }
        self.is_the_set(set, wrong)
    }

    fn is_the_set(&self, set: &SetSums, mut wrong: Vec<String>) -> Result<(), String> {
        if self.set.composition != set.composition {
            wrong.push("its composition is not the set's".into());
        }
        if self.set.packages != set.packages {
            wrong.push("its packages are not the set's".into());
        }
        wrong
            .is_empty()
            .then_some(())
            .ok_or_else(|| wrong.join("; "))
    }
}

#[cfg(test)]
#[path = "speaks_tests.rs"]
mod tests;
