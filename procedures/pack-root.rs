#!/usr/bin/env -S rust-script --force
//! surya's Debian root, packed on the lab machine from device.toml and `parts/`. No phone is asked anything.
//!   rust-script --force procedures/pack-root.rs
//! `--stage parts` stops before anything is built: the declaration reads and the parts carry rootfs/'s own files (CI
//! runs it). `--dry-run` walks every step and does nothing. The values: device.toml [[composition]] and
//! [procedures.surya-pack-root]; the steps: procedures/steps (root.rs). The root and its sums go to
//! [procedures.surya-pack-root] out, in a folder named by the image's sum, never into a repository.
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::root::Root;

fn main() {
    let _run = procedure("surya pack root", "xiaomi-surya");
    let root = Root::from_device();
    match stage().as_deref() {
        None => {
            the_parts_hold(&root);
            the_root_is_packed_and_kept(&root);
        }
        Some("parts") => the_parts_hold(&root),
        Some(other) => unknown_stage(other, &["parts"]),
    }
}

fn the_parts_hold(root: &Root) {
    step(
        "fetch the pinned osfact and its Debian",
        root.fetch_the_pinned_osfact(),
    );
    step(
        "osfact reads the declaration and its parts",
        root.osfact_reads_the_declaration_and_its_parts(),
    );
    step(
        "the parts carry rootfs/'s own files",
        root.the_parts_carry_rootfs_own_files(),
    );
}

fn the_root_is_packed_and_kept(root: &Root) {
    step("pack the root, built twice", root.pack_the_root());
    step(
        "read the root out of its image",
        root.read_the_root_out_of_its_image(),
    );
    step(
        "the root is its composition",
        root.the_root_is_its_composition(),
    );
    step(
        "its kernel is the boot image's, and installing it wrote no boot partition",
        root.the_kernel_in_the_root_is_the_boot_images(),
    );
    step("keep it with its sums", root.keep_it_with_its_sums());
}
