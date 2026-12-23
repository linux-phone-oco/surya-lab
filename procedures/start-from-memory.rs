#!/usr/bin/env -S rust-script --force
//! surya's small image started from memory with its lease let go (procedures/first-start-from-memory.md), by a
//! keeper with the phone on USB, at its fastboot screen or on its old system. Nothing is written to the phone and no
//! person is asked anything.
//!   lpoco lab keeper take surya-keeper && rust-script --force procedures/start-from-memory.rs
//! `--force` builds it anew: rust-script 0.36 does not see a change in steps/ and would run an older build.
//! `--dry-run` walks every step and touches nothing. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/start-from-memory/DATE/ (mode 700, files 600), never into a repository.
//! The values: device.toml [procedures.surya-start-from-memory] and [health]; the steps: procedures/steps
//! (to_fastboot.rs, from_memory.rs); the letters a run ends on: procedures/steps (ending.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::from_memory_rig::Start;
use surya_steps::lpoco_attended::prelude::*;

const WHAT_WILL_HAPPEN: &str = "\
surya, its own small image started from memory, its lease held past the window and let go. The phone is on USB at
its fastboot screen or on its old system. Nothing is written to a partition by us: no flash, erase, format, slot or
oem command. Another phone may sit in fastboot beside it: only the one with device.toml's serial is spoken to, and
only if its bootloader names itself surya.
  Before anything: the run holds the phone's lease, and the battery is at or above [health] battery_floor_mv.
  On its old system: the released restart2 is put into its tmpfs, its sha256 and dry run checked, the SoC watchdog
  found, the disks synced, the root made read-only and read back, PMIC 0x88f read, then a 30 s fuse lit on that
  watchdog and `restart2 --command bootloader`. If the phone is not in fastboot within 60 s the old system is waited
  for and read again (boot id, when its kernel began, 0x88f), and the run ends.
  The start: the image answers on 172.16.44.1 (at most 60 s), its log is taken, it is held past its 180 s window by
  a lease, then the lease is let go: it must restart by itself. The old system is awaited on 172.16.42.1. In all
  about 7 minutes when everything answers.
  If the image's petter says no watchdog guards the start, nothing is renewed and the image ends at its window.
  No person is asked anything. However the run ends, the last lines and outcome.txt give its letter, what was
  seen and where the phone is left. No image lives past 900 s; the longest wait after a start is 1140 s.
";

fn main() {
    let _run = procedure("surya start from memory", "xiaomi-surya");
    println!("{WHAT_WILL_HAPPEN}");
    let start = Start::from_device();
    run_group(
        group(
            "surya's start from memory",
            [
                Step::new(
                    Kind::Do,
                    "the image and restart2 are the declared ones",
                    start.the_image_and_the_tool_are_the_declared_ones(),
                ),
                Step::new(
                    Kind::Do,
                    "the lab machine has the programs",
                    start.the_lab_machine_is_ready(),
                ),
                Step::new(
                    Kind::Do,
                    "the lease is held; surya is at its fastboot screen, or goes there from its old system by restart2",
                    start.surya_is_brought_to_fastboot(),
                ),
                Step::new(
                    Kind::Do,
                    "in fastboot it is surya and its battery is enough",
                    start.the_phone_may_be_started(),
                ),
                Step::new(
                    Kind::Do,
                    "start it from memory, hold it past its window, let the lease go, see the old system back",
                    start.start_and_let_the_lease_go(),
                ),
                Step::new(
                    Kind::Do,
                    "leave surya on its old system and write the outcome",
                    start.the_phone_is_left_and_the_outcome_written(),
                ),
            ],
        )
        .way_back(Step::new(
            Kind::Do,
            "leave surya on its old system and write the outcome",
            start.the_same_after_a_stop(),
        )),
    );
}
