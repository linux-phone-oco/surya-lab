#!/usr/bin/env -S rust-script --force
//! What the lab machine can check for a start from memory, with no phone and no lease: run it before a lease is taken.
//!   rust-script --force procedures/check-host.rs
//! It runs the very first steps of start-from-memory.rs and start-root-from-memory.rs, the real image-install's plan and
//! dry run among them, and stops there. Nothing is sent to any phone: none is asked anything. A dry run of those
//! programs checks none of this. What it reads goes to ~/.local/share/devlab/xiaomi-surya/check-host/DATE/.
//! The values: as those two programs'; the steps: procedures/steps (root_start.rs, from_memory_rig.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::from_memory_rig::Start;
use surya_steps::lpoco_attended::prelude::*;
use surya_steps::root_start_rig::RootStart;

fn main() {
    let _run = procedure("surya check on the lab machine", "xiaomi-surya");
    let small = Start::for_the_host_check();
    let [declared, proven, under_d] = RootStart::for_the_host_check();
    step(
        "the small image and restart2 are the declared ones",
        small.the_image_and_the_tool_are_the_declared_ones(),
    );
    for (of, start) in [
        ("the declared root", &declared),
        ("the proven root (--stage hang-control)", &proven),
        ("the declared root under D (--stage default-...)", &under_d),
    ] {
        step(
            &format!(
                "files and image-install's plan are the declared ones: {of}, {}",
                start.what()
            ),
            start.the_files_are_the_declared_ones(),
        );
    }
    step(
        "the lab machine has the programs and the keys",
        declared.the_lab_machine_is_ready(),
    );
}
