#!/usr/bin/env -S rust-script --force
//! surya, before the wipe (step 8 of docs' research surya-on-debian; item surya-read-off-before-the-wipe): everything
//! only the phone holds is read off it, then it starts once from memory the U-Boot image its boot partition holds.
//! One command, by a person with the phone on USB, running its old system, no other phone plugged in:
//!   rust-script --force procedures/read-off-before-the-wipe.rs
//! `--force` builds it anew: rust-script 0.36 does not see a change in steps/ and would run an older build.
//! `--dry-run` walks every step and touches nothing. Reading writes nothing on the phone, mounts nothing and stops
//! nothing; no flash, no erase, no slot change anywhere. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/read-off/DATE/ (mode 700, files 600), never into a repository.
//! The values: device.toml [procedures.surya-read-off]; the steps: procedures/steps (visit.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::lpoco_attended::steps::confirm as ask;
use surya_steps::visit::Visit;

const WHAT_WILL_HAPPEN: &str = "\
surya, read off before the wipe. Phone on USB, old system running, every other phone unplugged.
  1. Read only: its number file, saved connections, ssh keys, sensor registry, health reports, journal and crash
     logs, package and unit lists, the EFI partition's kernels, panel, addresses, and copies of the partitions
     persist, modemst1, modemst2, fsg, fsc, dtbo, vbmeta, boot, recovery. Nothing on the phone is written.
     About 5 to 20 minutes (not measured on this phone).
  2. Only if the boot partition holds the kept U-Boot image: you are asked to go on, the phone restarts into its
     bootloader, and starts that image once from memory. About 5 minutes. Nothing is flashed or erased.
     The way back at any point: hold the power key; the phone starts what is on its storage.
";

fn main() {
    let _run = procedure("surya read-off", "xiaomi-surya");
    println!("{WHAT_WILL_HAPPEN}");
    let visit = Visit::new();
    step(
        "the lab machine has the programs and the kept image",
        visit.lab_machine_is_ready(),
    );
    step(
        "the phone answers and is surya",
        visit.the_phone_answers_and_is_this_one(),
    );
    step(
        "read off everything only the phone holds (reading only)",
        visit.read_everything(),
    );
    if visit.may_start_from_memory() {
        start_once_from_memory(&visit);
    }
    step("the report", visit.the_report());
}

fn start_once_from_memory(visit: &Visit) {
    run_group(
        group(
            "one start from memory of the image the phone already holds",
            [
                Step::new(
                    Kind::Check,
                    "no phone is in fastboot yet",
                    visit.no_phone_is_in_fastboot_yet(),
                ),
                ask("be ready to hold VOLUME DOWN from the moment the screen goes dark until it shows FASTBOOT / \
                     you want to go on: the phone will restart into its bootloader"),
                Step::new(
                    Kind::Do,
                    "restart the phone into its bootloader",
                    visit.restart_into_the_bootloader(),
                ),
                Step::new(
                    Kind::Check,
                    "the only phone in fastboot is surya; its serial",
                    visit.read_the_phone_in_fastboot(),
                ),
                Step::new(
                    Kind::Do,
                    "start the kept U-Boot image from memory (fastboot boot, once)",
                    visit.start_the_kept_image_from_memory(),
                ),
                Step::new(
                    Kind::Check,
                    "what the phone did",
                    visit.say_what_the_phone_did(),
                ),
            ],
        )
        .way_back(Step::new(
            Kind::Do,
            "hold the power key: the phone starts what is on its storage",
            visit.say_the_way_back(),
        ))
        // passed whole, it owes no way back: a failing report after it says only its own
        .settling(),
    );
}
