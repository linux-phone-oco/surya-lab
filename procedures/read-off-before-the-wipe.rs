#!/usr/bin/env -S rust-script --force
//! surya, before the wipe (step 8 of docs' research surya-on-debian; item surya-read-off-before-the-wipe): everything
//! only the phone holds is read off it. It only reads: nothing on the phone is written, mounted, stopped or restarted.
//! One command, by a person with the phone on USB, running its old system:
//!   rust-script --force procedures/read-off-before-the-wipe.rs
//! `--force` builds it anew: rust-script 0.36 does not see a change in steps/ and would run an older build.
//! `--dry-run` walks every step and touches nothing. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/read-off/DATE/ (mode 700, files 600), never into a repository.
//! The values: device.toml [procedures.surya-read-off]; the steps: procedures/steps (visit.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::visit::Visit;

const WHAT_WILL_HAPPEN: &str = "\
surya, read off before the wipe. Phone on USB, old system running. It only reads: the phone is not restarted
and nothing on it is written.
  Another phone may stay plugged in unless it uses the same USB network address as surya: a run that reaches
  another phone stops before reading. Plug none in while it runs.
  Read: its number file, saved connections, ssh keys, sensor registry, health reports, journal and crash logs,
  package and unit lists, the EFI partition's kernels, panel, addresses, and copies of the partitions persist,
  modemst1, modemst2, fsg, fsc, dtbo, vbmeta, boot, recovery. The boot partition is compared with the kept
  U-Boot image. A few minutes (the run of 2026-12-23 took about 2).
";

fn main() {
    let _run = procedure("surya read-off", "xiaomi-surya");
    println!("{WHAT_WILL_HAPPEN}");
    let visit = Visit::new();
    step(
        "the lab machine has the programs",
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
    step("the report", visit.the_report());
}
