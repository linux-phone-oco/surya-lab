#!/usr/bin/env -S rust-script --force
//! Our image, started from memory with the old system in place, finds no root of ours and reaches the bootloader by
//! the word, by itself, `starts` times in a row (procedures/way-to-fastboot.md), by a keeper with the phone on USB.
//! Nothing is written to the phone and no person is asked anything.
//!   lpoco lab keeper take surya-keeper && rust-script --force procedures/show-the-way-to-fastboot.rs; lpoco lab keeper release surya-keeper
//! `--stage default` starts D, the default boot image ([procedures.surya-default-boot]), in its place: its own starts.
//! `--dry-run` walks every step and touches nothing. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/way-to-fastboot/DATE/ (D's: default-boot-way-to-fastboot/), never into a
//! repository.
//! The values: device.toml [procedures.surya-way-to-fastboot]; the steps: procedures/steps (way_to_fastboot.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::way_to_fastboot_rig::Show;

fn main() {
    let _run = procedure("surya show the way to fastboot", "xiaomi-surya");
    // D's own starts begin at the fastboot screen and leave surya there: its old system is not started
    let (show, begins, ends) = match stage().as_deref() {
        None => (
            Show::from_device(),
            "the lease is held; surya is at its fastboot screen, or goes there from its old system by restart2",
            "leave surya on its old system and write the outcome",
        ),
        Some("default") => (
            Show::of_the_default_boot(),
            "the lease is held; surya is at its fastboot screen",
            "leave surya at its fastboot screen and write the outcome",
        ),
        Some(other) => unknown_stage(other, &["default"]),
    };
    run_group(
        group(
            "surya's way to fastboot from our image",
            [
                Step::new(
                    Kind::Do,
                    "the image and restart2 are the declared ones",
                    show.the_image_and_the_tool_are_the_declared_ones(),
                ),
                Step::new(
                    Kind::Do,
                    "the lab machine has the programs",
                    show.the_lab_machine_is_ready(),
                ),
                Step::new(Kind::Do, begins, show.surya_is_brought_to_fastboot()),
                Step::new(
                    Kind::Do,
                    "start it from memory in a row: its line read on the cable, and surya in fastboot by itself",
                    show.the_starts_in_a_row(),
                ),
                Step::new(Kind::Do, ends, show.surya_is_left_and_the_outcome_written()),
            ],
        )
        .way_back(Step::new(
            Kind::Do,
            ends,
            show.surya_is_left_and_the_outcome_written(),
        )),
    );
}
