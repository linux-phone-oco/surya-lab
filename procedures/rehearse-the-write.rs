#!/usr/bin/env -S rust-script --force
//! The day's write (procedures/first-write.md) rehearsed on surya itself with nothing real touched: W is started
//! from memory, every real block device is told to be read-only, a disk is made in the phone's memory, and the
//! released write tool writes to that disk. By a keeper, with the phone on USB at its fastboot screen (from an old
//! system that answers it is first sent there by the word).
//!   lpoco lab keeper take surya-keeper && rust-script --force procedures/rehearse-the-write.rs --stage good
//! Only `good` is run on the phone. `cut` and `lapse` end in W's plain restart, which leads into the old system, and
//! that has hung there with the phone needing a hand: they are run on the virtual machine. `--dry-run` walks every step and touches
//! nothing. What is read goes to ~/.local/share/devlab/xiaomi-surya/rehearse-the-write-STAGE/DATE/, never into a
//! repository. The values: device.toml [procedures.surya-rehearse-the-write]; the steps: procedures/steps
//! (try_write_course.rs, try_write.rs, try_write_rig.rs). The same course runs on a virtual machine:
//! tests/write-on-virtual-disks (bin rehearse-vm).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use std::process::ExitCode;
use surya_steps::lpoco_attended::prelude::*;
use surya_steps::lpoco_attended::say;
use surya_steps::try_write_course::Stage;
use surya_steps::try_write_rig::{stand_in, Rehearsal};

const WHAT_WILL_HAPPEN: &str = "\
surya's write rehearsed on a disk in its memory. Nothing is flashed, erased or slotted, and no real partition is
written: every real block device is set read-only and read back before anything is put on the phone, again before
each write, and the sectors written on them must be none at the start and at the end.
  --stage good: both try partitions written by the released tool as on the day, read back, and the real userdata's
  reading speed measured (read only). The cut and lapsed runs are virtual only: here they are refused.
  The stage takes some minutes. It begins at the fastboot screen and ends there by the word wherever the phone
  answers (files not as declared end a run at g with nothing sent: the phone is as it was). W's own lease is W's petter line, which restarts plainly: after w, the phone can come to its old system, and
  a hung old system leaves it unseen. However it ends the last lines and outcome-good.txt give its letter. At w (a real sector written), f and h nothing more is sent: leave the phone.
";

fn the_programs_only(run: &Rehearsal) {
    run_group(group(
        "what the write's rehearsal needs on the lab machine",
        [
            Step::new(
                Kind::Do,
                "the released write tool and a static losetup are there, by their sums",
                run.the_programs_are_there(),
            ),
            Step::new(
                Kind::Do,
                "the lab machine has the programs",
                run.the_lab_machine_is_ready(),
            ),
        ],
    ));
}

fn main() -> ExitCode {
    // the write tool finds this program as its only `fastboot`
    if let Some(code) = stand_in() {
        return code;
    }
    let _run = procedure("surya rehearse the write", "xiaomi-surya");
    say!("{WHAT_WILL_HAPPEN}");
    let name = stage();
    // with no stage only the lab machine's part is walked: no phone is asked (CI walks every procedure so)
    let Some(name) = name else {
        the_programs_only(&Rehearsal::from_device(Stage::Good));
        return ExitCode::SUCCESS;
    };
    // `cut` and `lapse` run on the virtual machine only (bin rehearse-vm): never here, on the phone
    let Some(stage) = Stage::of(&name).filter(|s| *s == Stage::Good) else {
        unknown_stage(&name, &["good"])
    };
    let run = Rehearsal::from_device(stage);
    run_group(
        group(
            "surya's write rehearsed",
            [
                Step::new(
                    Kind::Do,
                    "the released write tool and a static losetup are there, by their sums",
                    run.the_programs_are_there(),
                ),
                Step::new(
                    Kind::Do,
                    "the lab machine has the programs",
                    run.the_lab_machine_is_ready(),
                ),
                Step::new(
                    Kind::Do,
                    "start W, lock the real storage, make the disk in memory, run the stage",
                    run.the_stage_is_walked(),
                ),
                Step::new(Kind::Do, "leave the phone", run.the_phone_is_left()),
            ],
        )
        .way_back(Step::new(
            Kind::Do,
            "leave the phone",
            run.the_phone_is_left(),
        )),
    );
    ExitCode::SUCCESS
}
