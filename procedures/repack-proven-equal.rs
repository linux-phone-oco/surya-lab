#!/usr/bin/env -S rust-script --force
//! The gate on a new `lpoco bringup`: surya's small images packed again with the version device.toml pins, each
//! compared with the sha256 its start declares. Exit 0: all are byte for byte the declared ones; else 1, naming the
//! first that differs with both sums. No phone, no lease; nothing is written where the kept images lie.
//!   procedures/repack-proven-equal.rs
//! A gate calls it with no argument: `--dry-run` walks every step and does nothing, and it and `--from` can end 0 with
//! nothing compared. It may be called from any folder: it judges the tree it lies in. The host's `lpoco` must be the
//! pinned version. The link build/tools is read through, as by procedures/pack-small-image.rs; the values and steps are that packer's own
//! (procedures/steps: small_image.rs, repack.rs). Each `lpoco` call ends within ten minutes.
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::repack::Repack;

fn main() {
    Repack::stand_in_its_own_tree();
    let _run = procedure("surya repack proven equal", "xiaomi-surya");
    let gate = Repack::from_device();
    step("yield the machine", gate.run_at_nice_19());
    step(
        "the host's packer is the pinned one",
        gate.image.the_hosts_packer_is_the_pinned_one(),
    );
    step(
        "the kernel's files and the released tools are the declared ones",
        gate.image.the_inputs_are_the_declared_ones(),
    );
    step("make the scratch folder", gate.make_the_scratch_folder());
    run_group(
        group(
            "pack again and compare",
            [
                Step::new(
                    Kind::Do,
                    "pack the ramdisk and the boot image, twice",
                    gate.image.pack_twice(),
                ),
                Step::new(
                    Kind::Do,
                    "both packings are the same bytes",
                    gate.image.both_packings_are_the_same_bytes(),
                ),
                Step::new(
                    Kind::Do,
                    "the packed images are the declared ones",
                    gate.the_packed_images_are_the_declared_ones(),
                ),
            ],
        )
        .way_back(Step::new(
            Kind::Do,
            "remove the scratch folder",
            gate.remove_the_scratch_folder(),
        )),
    );
    step(
        "remove the scratch folder",
        gate.remove_the_scratch_folder(),
    );
}
