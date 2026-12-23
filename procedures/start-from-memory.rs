#!/usr/bin/env -S rust-script --force
//! surya's small image started from memory (procedures/first-start-from-memory.md), twice, by a person at the lab
//! machine with the phone on USB at its fastboot screen. Nothing is written to the phone.
//!   rust-script --force procedures/start-from-memory.rs
//! `--force` builds it anew: rust-script 0.36 does not see a change in steps/ and would run an older build.
//! `--dry-run` walks every step and touches nothing. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/start-from-memory/DATE/ (mode 700, files 600), never into a repository.
//! The values: device.toml [procedures.surya-start-from-memory]; the steps: procedures/steps (from_memory.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::from_memory_rig::Start;
use surya_steps::lpoco_attended::prelude::*;

const WHAT_WILL_HAPPEN: &str = "\
surya, its own small image started from memory, twice. The phone is on USB at its fastboot screen. Nothing is
written to the phone: no boot partition, no userdata. Another phone may sit in fastboot beside it: only the one
with device.toml's serial is spoken to, and only if its bootloader names itself surya.
  First start: the image answers on 172.16.44.1 (at most 60 s), is read, and is restarted by command. Then the
  old system is awaited on 172.16.42.1 (at most 240 s) and the last start's words are read from it.
  Between: the old system sends the phone back to fastboot (at most 60 s).
  Second start: the image is held past its 180 s window by a lease, then the lease is let go: it must restart by
  itself. The old system is awaited again. In all about 10 minutes when everything answers.
  If the image's petter says no watchdog guards the start, the second start renews nothing and waits for the
  image to end at its window: that stops the run and is no pass of the lease.
  You are asked for a key only when one of these bounds has run out. The image restarts by itself at most 900 s
  after it began, whatever happens to this program.
";

fn main() {
    let _run = procedure("surya start from memory", "xiaomi-surya");
    println!("{WHAT_WILL_HAPPEN}");
    let start = Start::from_device();
    step(
        "the image is built and is the declared one",
        start.the_image_is_built_and_declared(),
    );
    step(
        "the lab machine has the programs",
        start.the_lab_machine_is_ready(),
    );
    step(
        "the phone in fastboot is surya, by product and serial",
        start.the_phone_in_fastboot_is_this_one(),
    );
    step(
        "start it once from memory, read it, end it, see the old system back",
        start.start_once_and_read(),
    );
    step(
        "send the phone back to fastboot",
        start.back_to_the_bootloader(),
    );
    step(
        "start it again and let the lease go",
        start.start_again_and_let_the_lease_go(),
    );
    step("the report", start.the_report());
}
