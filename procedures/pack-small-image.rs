#!/usr/bin/env -S rust-script --force
//! surya's small image (procedures/small-image.md), packed on the lab machine. No phone is asked anything.
//!   rust-script --force procedures/pack-small-image.rs
//! `--stage default` packs D alone, the default boot image ([procedures.surya-default-boot]): it stops while the
//! releases it needs are not pinned there.
//! `--dry-run` walks every step and does nothing. The values: device.toml [boot], [boot.gadget],
//! [static_builds.busybox], [procedures.surya-pack-small-image]; the steps: procedures/steps (small_image.rs).
//! The image and its sums go to [procedures.surya-pack-small-image] out, never into a repository.
//! The petter and restart2 are lab-tools' releases, read from `tools_dir`, a folder on the lab machine.
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::small_image::SmallImage;

fn main() {
    let _run = procedure("surya pack small image", "xiaomi-surya");
    let image = match stage().as_deref() {
        None => SmallImage::from_device(),
        Some("default") => SmallImage::the_default_boot(),
        Some(other) => unknown_stage(other, &["default"]),
    };
    step(
        "the releases it is made with are pinned",
        image.what_it_is_made_with_is_pinned(),
    );
    step(
        "the kernel's files and the released tools are the declared ones",
        image.the_inputs_are_the_declared_ones(),
    );
    step(
        "pack the ramdisk and the boot image, twice",
        image.pack_twice(),
    );
    step(
        "the packed ramdisk holds what the image's name says",
        image.the_ramdisk_holds_what_its_name_says(),
    );
    step(
        "the header is what [boot] declares",
        image.the_header_is_what_boot_declares(),
    );
    step(
        "both packings are the same bytes",
        image.both_packings_are_the_same_bytes(),
    );
    step(
        "keep them with their sums",
        image.keep_them_with_their_sums(),
    );
}
