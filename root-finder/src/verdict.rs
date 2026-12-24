use crate::{ext4, partition, Sectors};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What is looked for, and where the machine lists its partitions and their nodes.
pub struct Wanted {
    pub partition: String,
    pub label: String,
    pub sys: PathBuf,
    pub dev: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "verdict", rename_all = "kebab-case")]
pub enum Verdict {
    /// a whole filesystem with our label, on the partition's node of this name
    Root { device: String },
    /// read, and it is not a root of ours
    NoRoot {
        #[serde(flatten)]
        reason: Reason,
    },
    /// not known: something could not be read
    Unread { why: String },
}

// the variants are braced so that each is an object in the flattened line
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum Reason {
    NoPartition {},
    SeveralPartitions { count: usize },
    NoExtFilesystem {},
    OtherLabel { label: String },
    NeedsRecovery {},
}

/// The one line the finder says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// the partition's name that was looked for
    pub partition: String,
    #[serde(flatten)]
    pub verdict: Verdict,
    /// the whole disks' counters since the machine started; null: they could not be read
    pub sectors: Option<Sectors>,
}

impl Report {
    pub fn line(&self) -> String {
        serde_json::to_string(self).expect("strings and numbers only")
    }
}

pub fn look(wanted: &Wanted) -> Verdict {
    let found = match partition::named(&wanted.sys, &wanted.partition) {
        Ok(found) => found,
        Err(why) => return Verdict::Unread { why },
    };
    match found.as_slice() {
        [] => no_root(Reason::NoPartition {}),
        [device] => on(wanted, device),
        more => no_root(Reason::SeveralPartitions { count: more.len() }),
    }
}

fn on(wanted: &Wanted, device: &str) -> Verdict {
    match ext4::superblock(&wanted.dev.join(device)) {
        Err(why) => Verdict::Unread { why },
        Ok(None) => no_root(Reason::NoExtFilesystem {}),
        Ok(Some(found)) if found.label != wanted.label => {
            no_root(Reason::OtherLabel { label: found.label })
        }
        Ok(Some(found)) if found.needs_recovery => no_root(Reason::NeedsRecovery {}),
        Ok(Some(_)) => Verdict::Root {
            device: device.into(),
        },
    }
}

fn no_root(reason: Reason) -> Verdict {
    Verdict::NoRoot { reason }
}
