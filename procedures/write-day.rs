#!/usr/bin/env -S rust-script --force
//! The day surya's `boot` and `userdata` are written (procedures/first-write.md): what is done before and after
//! image-install's two runs, each stage one command, run by the keeper with the lease held and the phone on USB.
//!   lpoco lab keeper take surya-keeper && WRITE-DAY --stage NAME
//! WRITE-DAY is one file, built with the lock the virtual runs had (first-write.md, the day's commands):
//! rust-script resolves the crates anew and would run a build no run has seen. `rust-script --force
//! procedures/write-day.rs --stage NAME --dry-run` is for developing.
//! `--stage folder` (no phone): the declared sums are checked, the day's folder is made under
//! [procedures.surya-way-back] write_runs, and image-install makes its plan in it; it prints the two write commands.
//! On the phone, `before` and `compare` have a visit of their own, right before the write; after the baseline surya
//! stays at fastboot until the write.
//! While `boot` still holds U-Boot (before, compare, and a prove run ahead of the first write), a W left alone
//! restarts plainly into U-Boot and the old system, which has hung on this phone before: nothing is lost, but it may
//! take a hand (Volume Down and Power). On the day that window lasts until image-install has cleared `boot`'s first
//! block, its first write.
//! `--stage leave` (W running, image-install gone): W is told to restart to fastboot. A W left alone restarts when its
//! lease has lapsed (115 s) and its petter's window of 180 s from the start is over, so it is run at once.
//! `--stage before` (from fastboot): W from memory sums every partition but `boot` and `userdata`, reads vbmeta's
//! flags and that dtbo is zero; W leaves by the word for fastboot. Nothing is written.
//! `--stage compare` (from fastboot; run once right after `before`, ahead of any write): the sums, vbmeta and dtbo are
//! held against the baseline, with no proof of `boot` or `userdata`. It passes where nothing differs and names what
//! does; either way W leaves by the word for fastboot. It names what a restart alone changes, fastboot to a start from
//! memory only: a normal start of `boot`, D's start and the writes are not covered.
//! `--stage after` (started in a second shell before image-install's run of `userdata`, and before any run of it
//! again): it waits for D and answers its wait with `bootloader`, however the run ends, then W from memory compares
//! the sums and proves both written partitions (reading only). Only where all is equal does W restart plainly, so that
//! D enters the written root; anything else leaves surya in fastboot.
//! `--stage prove` (surya in fastboot): the same without the wait, for a comparison made again. On the day it is also
//! run once between the two writes, while `userdata` is still the old one, so that what a start from `boot` changes
//! shows before the point of no return: there it ends with a word and an exit of its own, 4, "between the two writes, as
//! expected". It does so only where `boot` is proven, `userdata` was read and is not the day's root, nothing else
//! differs and surya is in fastboot; a `userdata` half written reads the same (procedures/first-write.md, step 7).
//! `--stage health` (surya in the written system): it runs from `userdata`, is the declared set, and its health check
//! passes: status 0, a report, and no test failed but in a gap device.toml declares (`[health] gaps`).
//! `--stage reboot` (surya in the written system, after `health`): one reboot is asked of it; it comes back by itself
//! and `health` passes again. That surya starts from its storage is shown by the plain restart after the proof and by
//! this reboot; a start from switched off is not shown.
//! Every stage appends its verdicts to record.txt in the day's folder. The sums stay in private files, mode 600,
//! never in git or a message: the baseline beside the days' folders, one for the phone, a comparison's in the day's
//! folder. `--dry-run` walks the steps and touches nothing.
//! The values: write.toml [install.partition_write], device.toml [procedures.surya-write-day]; the steps: procedures/steps
//! (write_day.rs judges, write_day_rig.rs reaches).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::write_day_rig::Day;

const WHAT_WILL_HAPPEN: &str = "\
surya's write day, one stage. This program writes nothing to a partition: image-install does, between the stages.
  --stage folder: the day's folder and image-install's plan, on the lab machine alone.
  --stage before, compare, after, prove: the writer started from memory and asked, reading only. surya ends in
  fastboot; only after or prove, on a write proven equal, restarts it into the written system.
  --stage leave: a writer still running is told to restart to fastboot.
  --stage health: the written system asked over ssh.
  --stage reboot: the written system restarted once, and asked again.
";

const STAGES: [&str; 8] = [
    "folder", "before", "compare", "after", "prove", "leave", "health", "reboot",
];

fn step(what: &str, f: impl FnOnce() -> Result<(), String> + 'static) -> Step {
    Step::new(Kind::Do, what, f)
}

fn main() {
    let _run = procedure("surya write day", "xiaomi-surya");
    print!("{WHAT_WILL_HAPPEN}");
    let day = Day::from_device();
    let ready = || {
        step(
            "the writer and restart2 are the declared ones, the lab machine is ready and the day's folder is there",
            day.the_lab_machine_and_the_writer_are_ready(),
        )
    };
    let writer = || {
        step(
            "surya to fastboot and the writer started from memory",
            day.surya_is_brought_to_fastboot_and_the_writer_started(),
        )
    };
    let steps = match stage().as_deref() {
        Some("folder") => vec![
            step(
                "the root and D are the declared ones, and a new folder holds the day's set",
                day.the_images_are_the_declared_ones_and_a_new_folder_holds_them(),
            ),
            step(
                "image-install makes its plan from it",
                day.image_install_makes_its_plan_from_the_folder(),
            ),
        ],
        Some("before") => vec![
            ready(),
            writer(),
            step(
                "vbmeta, dtbo and the sum of every partition that must stay, kept as the phone's baseline",
                day.every_other_partition_is_summed_before_the_first_write(),
            ),
        ],
        Some("compare") => vec![
            ready(),
            writer(),
            step(
                "the sums, vbmeta and dtbo are held against the baseline; surya goes to fastboot",
                day.the_partitions_that_must_stay_are_compared(),
            ),
        ],
        // answering D needs nothing of the lab machine's checks, and D waits 45 s: it comes first
        Some(stage @ ("after" | "prove")) => {
            let first = (stage == "after").then(|| {
                step(
                    "D is waited for and told bootloader, beside the write",
                    day.d_is_waited_for_and_answered_beside_the_write(),
                )
            });
            let proof = if stage == "after" {
                step(
                    "the sums are compared and boot and userdata proven; only then does surya start D",
                    day.the_partitions_are_compared_and_the_written_ones_proven(),
                )
            } else {
                step(
                    "the sums are compared and what is written so far proven; surya starts D only where all is equal",
                    day.the_partitions_are_compared_and_what_is_written_so_far_proven(),
                )
            };
            first
                .into_iter()
                .chain([ready(), writer(), proof])
                .collect()
        }
        Some("leave") => vec![step(
            "a writer left running is told to restart to fastboot",
            day.a_writer_left_running_is_told_to_restart_to_fastboot(),
        )],
        Some("health") => vec![step(
            "the written system runs from userdata, is the set and passes its health check",
            day.the_system_on_storage_is_asked(),
        )],
        Some("reboot") => vec![step(
            "one reboot asked of the written system, which comes back by itself and is asked again",
            day.the_written_system_is_restarted_once_and_asked_again(),
        )],
        Some(other) => unknown_stage(other, &STAGES),
        // with no stage nothing is done: CI walks every procedure so, and a person is told the stages
        None => {
            println!(
                "no stage was named: nothing was done. The stages are: {}",
                STAGES.join(", ")
            );
            return;
        }
    };
    let day_group = group("surya's write day", steps);
    run_group(match stage().as_deref() {
        // a run stopped here leaves D to start on its own: it is still answered
        Some("after" | "prove") => day_group.way_back(step(
            "a writer this run started is told bootloader; D is answered, or surya is in fastboot already",
            day.surya_is_sent_home_beside_a_write(),
        )),
        // a writer left to its lapse restarts into the old system, which may hang
        Some("before" | "compare") => day_group.way_back(step(
            "a writer this run started is told bootloader; surya is in fastboot, or a hand is asked for",
            day.surya_is_sent_home_after_a_reading(),
        )),
        _ => day_group,
    });
    day.a_proof_between_the_two_writes_ends_with_its_own_word();
}
