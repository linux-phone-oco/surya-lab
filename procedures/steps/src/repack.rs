//! The steps of `procedures/repack-proven-equal.rs`: the gate on a new `lpoco bringup`. The small images are packed
//! again by the packer's own steps into a scratch folder, and each must be byte for byte the image its start declares.

use crate::keep::sha256_hex;
use crate::reach::{base, run};
use crate::small_image::{Packed, SmallImage};
use std::path::PathBuf;
use std::process::Command;

/// A packed image beside what is declared of it.
#[derive(Debug, Clone, PartialEq)]
struct Weighed {
    name: String,
    declared: Option<String>,
    packed: String,
}

/// The names of the images compared, where each is the declared one; else the first that is not, with both sums.
/// Every image packed here is a proven one, so one without a declared sum fails too, and so does comparing nothing.
fn judge(images: &[Weighed]) -> Result<Vec<&str>, String> {
    let mut equal = Vec::new();
    for image in images {
        let Some(declared) = &image.declared else {
            return Err(format!(
                "{} has no declared sha256: it cannot be held to anything",
                image.name
            ));
        };
        if *declared != image.packed {
            return Err(format!(
                "{} is not the declared image: declared sha256 {declared}, packed {}",
                image.name, image.packed
            ));
        }
        equal.push(image.name.as_str());
    }
    if equal.is_empty() {
        return Err("there is no image: nothing was compared".into());
    }
    Ok(equal)
}

fn weigh(image: Packed) -> Result<Weighed, String> {
    let bytes = std::fs::read(&image.file).map_err(|e| format!("{}: {e}", image.file.display()))?;
    Ok(Weighed {
        name: image.name,
        declared: image.declared,
        packed: sha256_hex(&bytes),
    })
}

/// The gate's packer: surya's small image packer writing into a scratch folder that is this run's alone.
#[derive(Clone)]
pub struct Repack {
    pub image: SmallImage,
    scratch: PathBuf,
}

impl Repack {
    /// The runner reads device.toml from the folder the caller stands in; the gate judges the tree it lies in.
    pub fn stand_in_its_own_tree() {
        let tree = base();
        std::env::set_current_dir(&tree).unwrap_or_else(|e| panic!("{}: {e}", tree.display()));
    }

    pub fn from_device() -> Repack {
        let scratch = std::env::temp_dir().join(format!("surya-repack-{}", std::process::id()));
        let image = SmallImage::from_device().writing_to(&scratch.to_string_lossy());
        Repack { image, scratch }
    }

    /// This run and what it starts yield the machine to everything else.
    pub fn run_at_nice_19(&self) -> impl FnOnce() -> Result<(), String> {
        || {
            let mut cmd = Command::new("renice");
            cmd.args(["-n", "19", "-p", &std::process::id().to_string()]);
            let said = run(cmd, "")?;
            said.ok
                .then_some(())
                .ok_or_else(|| format!("renice: {}", said.err))
        }
    }

    /// A folder that was not there: what it holds afterwards is this run's, and may be removed.
    pub fn make_the_scratch_folder(&self) -> impl FnOnce() -> Result<(), String> {
        let scratch = self.scratch.clone();
        move || std::fs::create_dir(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))
    }

    pub fn the_packed_images_are_the_declared_ones(&self) -> impl FnOnce() -> Result<(), String> {
        let v = self.clone();
        move || {
            let weighed = v
                .image
                .packed()?
                .into_iter()
                .map(weigh)
                .collect::<Result<Vec<_>, _>>()?;
            for name in judge(&weighed)? {
                println!("  {name} is byte for byte the declared image");
            }
            println!("  left out: the ramdisks and [images] of others' making, which no packing here declares a sum of");
            Ok(())
        }
    }

    pub fn remove_the_scratch_folder(&self) -> impl FnOnce() -> Result<(), String> {
        let scratch = self.scratch.clone();
        move || match std::fs::remove_dir_all(&scratch) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("{}: {e}", scratch.display()))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::manifest;

    /// The sum `[procedures.TABLE] image_sha256` declares in this base.
    fn declared(table: &str) -> String {
        manifest()["procedures"][table]["image_sha256"]
            .as_str()
            .expect("image_sha256")
            .to_string()
    }

    fn weighed(name: &str, declared: Option<String>, packed: &str) -> Weighed {
        Weighed {
            name: name.into(),
            declared,
            packed: packed.into(),
        }
    }

    fn both() -> [Weighed; 2] {
        let small = declared("surya-start-from-memory");
        let root = declared("surya-start-root-from-memory");
        [
            weighed("boot-surya-small.img", Some(small.clone()), &small),
            weighed("boot-surya-root.img", Some(root.clone()), &root),
        ]
    }

    #[test]
    fn images_equal_to_the_declared_ones_pass_by_name() {
        assert_eq!(
            judge(&both()),
            Ok(vec!["boot-surya-small.img", "boot-surya-root.img"])
        );
    }

    #[test]
    fn a_declared_sum_changed_by_one_digit_fails_with_its_name_and_both_sums() {
        let mut images = both();
        let packed = images[1].packed.clone();
        let digit = if packed.starts_with('0') { "1" } else { "0" };
        let changed = format!("{digit}{}", &packed[1..]);
        images[1].declared = Some(changed.clone());
        let why = judge(&images).unwrap_err();
        for part in ["boot-surya-root.img", &changed, &packed] {
            assert!(why.contains(part), "{part}: {why}");
        }
    }

    #[test]
    fn a_gate_that_compared_nothing_has_not_passed() {
        assert!(judge(&[]).is_err());
    }

    #[test]
    fn an_image_with_no_declared_sum_fails_by_name_among_equal_ones() {
        let [small, root] = both();
        let word = weighed("boot-surya-word.img", None, "aa");
        let why = judge(&[small, word, root]).unwrap_err();
        assert!(why.contains("boot-surya-word.img"), "{why}");
    }
}
