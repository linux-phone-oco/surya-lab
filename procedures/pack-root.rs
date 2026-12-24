#!/usr/bin/env -S rust-script --force
//! surya's Debian root and its images, packed on the lab machine from device.toml and `parts/`, and their install
//! planned. No phone is asked anything. NOT for the phone while the root has no health check.
//!   rust-script --force procedures/pack-root.rs
//! `--stage parts` stops before anything is built: the declaration reads, `[install]` reads and the parts carry
//! surya's health checks, and the rootfs/ files of any part that still has them (CI runs it). `--dry-run` walks every step and does nothing. The values: device.toml
//! [[composition]], [install] and [procedures.surya-pack-root]; the steps: procedures/steps (root.rs, storage.rs). The
//! images and their sums go to [procedures.surya-pack-root] out, in a folder named by the root image's sum, never into
//! a repository. The boot image in them is the second small image, whose petter is told where the root is mounted.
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
        "fetch the pinned image-install",
        root.fetch_the_pinned_image_install(),
    );
    step(
        "osfact reads the declaration and its parts",
        root.osfact_reads_the_declaration_and_its_parts(),
    );
    step(
        "image-install reads [install]",
        root.image_install_reads_the_install(),
    );
    step(
        "the parts carry rootfs/'s own files",
        root.the_parts_carry_rootfs_own_files(),
    );
}

fn the_root_is_packed_and_kept(root: &Root) {
    step(
        "lay out the boot image's kernel and ramdisk",
        root.lay_out_the_boot_images_files(),
    );
    step("pack the images, built twice", root.pack_the_images());
    step(
        "read the root out of its pushed archive",
        root.read_the_root_out_of_its_archive(),
    );
    step(
        "the root is its composition",
        root.the_root_is_its_composition(),
    );
    step(
        "its kernel is the boot image's, and installing it wrote no boot partition",
        root.the_kernel_in_the_root_is_the_boot_images(),
    );
    step(
        "the root touches no storage",
        root.the_root_touches_no_storage(),
    );
    step(
        "the root carries the phone's firmware named, and no other",
        root.the_root_carries_the_firmware_named(),
    );
    step(
        "the root stays as built: no timer changes it, and sshd takes no password",
        root.the_root_stays_as_built(),
    );
    step("keep them with their sums", root.keep_it_with_its_sums());
    step(
        "plan the install of the kept images",
        root.plan_the_install_of_the_kept_set(),
    );
}
