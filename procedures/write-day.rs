#!/usr/bin/env -S rust-script --force
//! A write of surya's root, `userdata` alone (procedures/root-write.md): what is done before and after image-install's
//! run, each stage one command, run by the keeper with the lease held and the phone on USB. `boot` keeps D and is one of
//! the partitions that must stay.
//!   lpoco lab keeper take surya-keeper && WRITE-DAY --stage NAME
//! WRITE-DAY is one file, built with the lock the virtual runs had (root-write.md, the day's commands): rust-script
//! resolves the crates anew and would run a build no run has seen. `rust-script --force procedures/write-day.rs --stage
//! NAME --dry-run` is for developing.
//! Without the phone:
//! `--stage folder`: the declared sums of the proven root are checked, its folder is made under
//! [procedures.surya-way-back] write_runs and made the current one, and image-install makes its plan in it.
//! `--stage folder-back`: the same for the root `userdata` holds now ([procedures.surya-on-userdata]), marked as the way
//! back's and planned with `--put-back` (install-write-put-back.toml, which asks the bootloader of the battery and goes
//! on where the floor is not passed). It is made, planned and dry-run before the write and is not the current folder.
//! `--stage back`: the latest way back's folder becomes the current one; image-install is then run on its plan.
//! On the phone:
//! `--stage before` (from fastboot, right before the write): `boot` begins with D and `userdata` with the declared root,
//! then W from memory sums every partition but `userdata`, reads vbmeta's flags and that dtbo is zero; W leaves by the
//! word for fastboot. Nothing is written. It keeps the day's baseline and never writes over it: a write that was cut is
//! run again, or taken back, on the same baseline.
//! `--stage compare` (from fastboot, ahead of a write): the sums, vbmeta and dtbo are held against the baseline, with no
//! proof of `userdata`. It passes where nothing differs and names what does; either way W leaves by the word for
//! fastboot. It names what a restart alone changes, fastboot to a start from memory only.
//! `--stage after` (started in a second shell before image-install's run, and before any run of it again): it waits for
//! D and answers its wait with `bootloader`, however the run ends, then W from memory compares the sums, proves
//! `userdata` (reading only) and reads in image-install's log that it was written. Only where all is equal does W restart
//! plainly, so that D enters the written root; anything else leaves surya in fastboot.
//! `--stage prove` (surya in fastboot): the same without the wait, for a comparison made again.
//! `--stage home` (surya in a system of ours on storage, or in fastboot already): to fastboot by the word, the way there
//! ahead of the way back's write.
//! `--stage leave` (W running, image-install gone): W is told to restart to fastboot. A W left alone restarts when its
//! lease has lapsed (115 s) and its petter's window of 180 s from the start is over, so it is run at once.
//! `--stage health` (surya in the written system): it runs from `userdata`, is the set of the current folder, and its
//! health check passes: status 0, a report, and no test failed but in a gap device.toml declares (`[health] gaps`).
//! `--stage reboot` (surya in the written system, after `health`): one reboot is asked of it; it comes back by itself
//! and `health` passes again. A start from switched off is not shown.
//! Every stage but the folder's appends its verdicts to record.txt in the current folder. The sums stay in private files,
//! mode 600, never in git or a message: the baselines beside the folders, a comparison's in the folder.
//! `--dry-run` walks the steps and touches nothing.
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
A write of surya's root, one stage. This program writes nothing to a partition: image-install does, between the stages.
  --stage folder, folder-back, back: a folder and image-install's plan, on the lab machine alone.
  --stage before, compare, after, prove: the writer started from memory and asked, reading only. surya ends in
  fastboot; only after or prove, on a write proven equal, restarts it into the written system.
  --stage home: surya brought from the system it runs to fastboot.
  --stage leave: a writer still running is told to restart to fastboot.
  --stage health: the written system asked through the lab's door.
  --stage reboot: the written system restarted once, and asked again.
";

const STAGES: [&str; 11] = [
    "folder",
    "folder-back",
    "back",
    "home",
    "before",
    "compare",
    "after",
    "prove",
    "leave",
    "health",
    "reboot",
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
            "the writer and restart2 are the declared ones, the lab machine is ready and the current folder is there",
            day.the_lab_machine_and_the_writer_are_ready(),
        )
    };
    let writer = || {
        step(
            "surya to fastboot and the writer started from memory",
            day.surya_is_brought_to_fastboot_and_the_writer_started(),
        )
    };
    let plan = || {
        step(
            "image-install makes its plan from it",
            day.image_install_makes_its_plan_from_the_folder(),
        )
    };
    let steps = match stage().as_deref() {
        Some("folder") => vec![
            step(
                "the proven root and D are the declared ones, and a new folder holds their set",
                day.the_images_are_the_declared_ones_and_a_new_folder_holds_them(),
            ),
            plan(),
        ],
        Some("folder-back") => vec![
            step(
                "the root userdata holds now and D are the declared ones, and a new folder holds their set",
                day.a_new_folder_holds_the_root_userdata_has_now(),
            ),
            plan(),
        ],
        Some("back") => vec![step(
            "the way back's folder is made the current one",
            day.the_way_back_s_folder_is_made_the_current_one(),
        )],
        Some("before") => vec![
            ready(),
            writer(),
            step(
                "vbmeta, dtbo and the sum of every partition that must stay, kept as the day's baseline",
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
            let proof = step(
                "the sums are compared, userdata proven and the write read in the log; only then does surya start D",
                day.the_partitions_are_compared_and_the_written_one_proven(),
            );
            first
                .into_iter()
                .chain([ready(), writer(), proof])
                .collect()
        }
        Some("home") => vec![step(
            "surya is brought to fastboot from the system it runs",
            day.surya_is_brought_to_fastboot(),
        )],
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
        // a writer left to its lapse restarts into the root, which is not wanted here
        Some("before" | "compare") => day_group.way_back(step(
            "a writer this run started is told bootloader; surya is in fastboot, or a hand is asked for",
            day.surya_is_sent_home_after_a_reading(),
        )),
        _ => day_group,
    });
}
