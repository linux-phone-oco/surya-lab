#!/usr/bin/env -S rust-script --force
//! surya's Debian root started from memory (procedures/first-root-from-memory.md), by a keeper with the phone on USB,
//! at its fastboot screen or on its kept Debian. Nothing is written to the phone and no person is asked anything.
//!   lpoco lab keeper take surya-keeper && rust-script --force procedures/start-root-from-memory.rs
//! `--force` builds it anew: rust-script 0.36 does not see a change in steps/ and would run an older build.
//! A start that passed ends by the word: restart2 run in the root, surya left in fastboot, nothing on its storage
//! started. `--stage storage` looks at the UFS health and at the second partition inside userdata, reading only.
//! `--stage hour` holds the root for [procedures.surya-start-root-from-memory] `hold` seconds after its check, runs
//! the check again at the end and tries a password login before the restart; `--stage lapse` lets the lease lapse
//! inside Debian instead and goes through the kept Debian, as the hang stages do. `--stage hang` makes the restart of a root with the part hung-restart-ends
//! hang and sees the watchdog end it; `--stage hang-control` does the same to the proven root, without the part, where
//! only the hook's own 60 s end it. `--stage rebind` binds the touch driver 2000 times under load and wants no fault;
//! `--stage power-key` writes one short press of the power key to its node and wants logind to see it and the root up.
//! `--stage rebind-control` does it up to 400 times on the old kernel, which must fault: that run needs a declaration
//! naming the old image and root (item surya-touch-fault-fixed). `procedures/compare-starts.rs` judges three starts.
//! `--stage default-lapse`, `default-kill` and `default-hour` are D's proofs from memory: the declared root (a
//! candidate where one is declared) under D's petter line ([procedures.surya-default-boot] root_image, hold), which
//! leaves surya in fastboot however the root ends.
//! `--dry-run` walks every step and touches nothing. What is read goes to
//! ~/.local/share/devlab/xiaomi-surya/start-root-from-memory/DATE/ (mode 700, files 600), never into a repository.
//! The values: device.toml [install], [procedures.surya-start-root-from-memory] and
//! [procedures.surya-start-from-memory]; the steps: procedures/steps (root_start.rs, root_start_rig.rs); the letters
//! a run ends on: procedures/steps (root_ending.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::root_hung::Course;
use surya_steps::root_start_rig::RootStart;

const WHAT_WILL_HAPPEN: &str = "\
surya, its Debian root started from memory, read, and restarted into fastboot. The phone is on USB at its fastboot
screen or on its kept Debian (the one on its storage). Nothing is written to a partition by us: no flash, erase,
format, slot or oem command. Another phone may sit in fastboot beside it: only the one with device.toml's serial is
spoken to.
  Before anything is sent: the second image, the pushed root, image-install's plan and restart2 are the declared
  ones, and the root carries the health check: a trial root is given to no phone.
  Only where it is not at its fastboot screen already: restart2 is put into the kept Debian's memory and run with
  the word bootloader; where it is not taken, a plain restart and the word to D within its 45 s.
  The start: image-install boots the image from memory, keeps its lease, pushes the root once the petter says
  GUARDED, unpacks it into memory and hands over to it. The kernel log is read over the cable from the first answer.
  Both Debians answer at one address with one key: the root is first asked which of them speaks, and nothing more is
  run unless it is the one from memory with the declared set's sums. Then it is asked what it shows, and its health
  check, run by its own timer, is waited for (at most 360 s).
  Then the way out: the word bootloader, given by the root's own /usr/bin/restart2 where it composes
  boot/restart-word; into a root without it the released restart2 is put, in memory, its sum checked there. The run
  says which of the two it used, and a root whose own fails is said to have failed: ours is not sent after it.
  surya is LEFT in fastboot, no `fastboot reboot` is sent, and nothing on its storage starts. (A start the bootloader
  refuses is still sent home by image-install itself: then the kept Debian starts.)
  --stage storage, before the way out: the UFS health and errors, and dumpe2fs -h and e2fsck -n of the second
  partition inside userdata through a read-only loop device; nothing is mounted or written.
  --stage power-key, before the way out: one short press of the power key, written to its event node with no finger,
  and only where logind holds that a short press does nothing (poweroff.target masked in memory around it): logind's
  journal says it saw it and the root stays up. No long press is ever sent.
  --stage lapse and the hang stages end without the word on purpose and go THROUGH THE KEPT DEBIAN: in the hang
  stages the restart is held 60 s by a hook put into the root's memory; with the part the watchdog ends it at about
  30 s, without it the hook ends by itself.
  --stage hung-reboot, hung-poweroff, hung-poweroff-a-person-by: a test module of lab-tools, loaded into the root's
  memory, makes the kernel's shutdown of its devices never end; then a plain reboot, or a poweroff. The reboot is the
  known case, ended by the watchdog at about 30 s; the two poweroffs are refused until such a run with the same module
  ended (a). In hung-poweroff the power key's driver is first unbound from the power key and volume down, so that it
  cannot tell the PMIC to switch off: the watchdog's end is then a restart. hung-poweroff-a-person-by is the poweroff
  as in life, the driver bound: surya may switch OFF and stay off, so a person MUST BE AT THE PHONE to hold its power
  key; give it only when that is so: before the module is loaded it asks that person to say they are there. Every verb is sent only where the root says the module is armed with its own
  restart after 90 s and takes an RTC alarm 240 s on. All end through the kept Debian. In the rebind stages a fault of the kernel ends the root: nothing is told
  to restart then, the lease lapses and surya starts its kept Debian by itself.
  --stage default-lapse, default-kill, default-hour are D's proofs from memory: the declared root (a candidate
  where one is declared) is pushed to the second image's kind under D's petter line (window 300 s, no hard limit,
  --fall-back bootloader), from a set made beside the pack. A root that ends there leaves surya in FASTBOOT by the
  word, and nobody has to act. It is on its kept Debian only where the word is lost (o) or the root was never entered
  (j, k). default-lapse: the lease is renewed no more. A root with the part `up` writes its own lease: the run
  writes none, makes it unwell instead (stops the unit it calls well), and does the same where such a run ends
  otherwise, so that the lease lapses. default-kill: the petter's petting process is killed; the other one restarts
  the phone at once. default-hour: the hour stage held 4600 s, past the old hard limit.
  No person is asked anything. However the run ends, the last lines and outcome.txt give its letter, what was seen
  and where the phone is left. No image of the other stages lives past 4500 s.
";

fn restart(run: &RootStart) -> Step {
    Step::new(
        Kind::Do,
        "restart the root by the word, by its own restart2 where it has one, and see surya in fastboot",
        run.the_root_restarts_by_the_word_into_fastboot(),
    )
}

/// What stands between the health check and the way out in the hour stages.
fn the_hour(run: &RootStart) -> Vec<Step> {
    vec![
        Step::new(
            Kind::Do,
            "hold the root by the lease for the declared hold, noting memory, temperature, battery and uptime",
            run.the_root_is_held_for_the_hour(),
        ),
        Step::new(
            Kind::Do,
            "run the health check again at the hold's end",
            run.the_health_check_is_run_again_at_the_end(),
        ),
        Step::new(
            Kind::Do,
            "judge the cable: link and address stayed (the lab machine's journal), and the phone answers over it",
            run.the_cable_kept_its_address(),
        ),
        Step::new(
            Kind::Do,
            "try a password login, as root and as a made-up user: both refused",
            run.a_password_login_is_refused(),
        ),
        restart(run),
    ]
}

/// The storage stage: a look that only reads, before the way out.
fn looked_at(run: &RootStart) -> Step {
    Step::new(
        Kind::Do,
        "read the UFS health and errors, and dumpe2fs and e2fsck -n of userdata's second partition through a read-only loop",
        run.the_storage_is_looked_at(),
    )
}

/// The power key's stage: one short press without a finger, before the way out.
fn the_key_is_pressed(run: &RootStart) -> Step {
    Step::new(
        Kind::Do,
        "where logind holds that a short press does nothing, write one to the power key's node; the root stays up",
        run.the_power_key_is_pressed_short(),
    )
}

/// The hang stages: the root must be the one the stage is about, asked before anything is sent.
fn the_root_fits(run: &RootStart, with_part: bool) -> Step {
    Step::new(
        Kind::Do,
        "the root is the one this hang stage asks: with the part, or without it",
        run.the_root_is_the_one_the_hang_stage_asks(with_part),
    )
}

fn hung_restart(run: &RootStart, with_part: bool) -> Vec<Step> {
    vec![
        Step::new(
            Kind::Do,
            "put into the running root the hook that holds its restart for 60 s",
            run.the_hook_is_put_into_the_root(),
        ),
        Step::new(
            Kind::Do,
            "restart the root plainly, see what ends the hung restart and see the kept Debian back (goes through it)",
            run.the_restart_hangs_and_the_kept_debian_is_back(with_part),
        ),
    ]
}

/// The hung shutdown's stages: the known case first, which the poweroff one asks to have been seen.
fn hung_shutdown(run: &RootStart, verb: Course) -> Vec<Step> {
    let arm = Step::new(
        Kind::Do,
        if verb.unbinds() {
            "load into the running root the test module and its hook, armed with its guards, and unbind the power key's driver"
        } else {
            "load into the running root the test module that hangs its shutdown, armed with its guards, and its hook"
        },
        run.the_module_is_armed_in_the_root(verb),
    );
    let hang = Step::new(
        Kind::Do,
        "ask the root the verb, see what ends the hung shutdown and see the kept Debian back (goes through it)",
        run.the_shutdown_hangs_and_the_kept_debian_is_back(verb),
    );
    let mut steps = vec![arm, hang];
    if verb == Course::PoweroffBound {
        steps.insert(
            0,
            surya_steps::lpoco_attended::steps::ask("be at surya: it may switch OFF and stay off; hold its power key if nothing brings it back in 10 minutes / you are there"),
        );
    }
    steps
}

fn rebound(run: &RootStart, control: bool) -> Step {
    Step::new(
        Kind::Do,
        "bind the touch driver again and again under load, then restart by the word (a fault: lapse, kept Debian)",
        run.the_touch_driver_is_bound_again_and_again(control),
    )
}

fn main() {
    let _run = procedure("surya start root from memory", "xiaomi-surya");
    println!("{WHAT_WILL_HAPPEN}");
    let stage = stage();
    let hang_with_part = match stage.as_deref() {
        Some("hang") => Some(true),
        Some("hang-control") => Some(false),
        _ => None,
    };
    let run = if hang_with_part == Some(false) {
        RootStart::of_the_proven_root()
    } else if stage.as_deref().is_some_and(|s| s.starts_with("default-")) {
        RootStart::under_the_default_petter()
    } else {
        RootStart::from_device()
    };
    // the hung poweroff is refused before anything is sent until the known case was seen
    let fits = hang_with_part
        .map(|with_part| the_root_fits(&run, with_part))
        .or_else(|| {
            matches!(
                stage.as_deref(),
                Some("hung-poweroff" | "hung-poweroff-a-person-by")
            )
            .then(|| {
                Step::new(
                    Kind::Do,
                    "a run of --stage hung-reboot with this module ended by the watchdog",
                    run.the_known_case_is_seen(),
                )
            })
        });
    // what stands between the health check and the phone being left, by --stage
    let after_the_check = match stage.as_deref() {
        None => vec![restart(&run)],
        Some("hour" | "default-hour") => the_hour(&run),
        Some("default-lapse") => vec![Step::new(
            Kind::Do,
            "stop renewing the lease inside Debian and see surya in fastboot by the word",
            run.the_lease_lapses_and_surya_is_in_fastboot(),
        )],
        Some("default-kill") => vec![Step::new(
            Kind::Do,
            "kill the petter's petting process inside Debian and see surya in fastboot by the word",
            run.the_petter_is_killed_and_surya_is_in_fastboot(),
        )],
        Some("lapse") => vec![Step::new(
            Kind::Do,
            "stop renewing the lease inside Debian and see surya start its kept Debian by itself (goes through it)",
            run.the_lease_lapses_and_the_kept_debian_is_back(),
        )],
        Some("storage") => vec![looked_at(&run), restart(&run)],
        Some("power-key") => vec![the_key_is_pressed(&run), restart(&run)],
        Some("hang") => hung_restart(&run, true),
        Some("hang-control") => hung_restart(&run, false),
        Some("hung-reboot") => hung_shutdown(&run, Course::Reboot),
        Some("hung-poweroff") => hung_shutdown(&run, Course::Poweroff),
        Some("hung-poweroff-a-person-by") => hung_shutdown(&run, Course::PoweroffBound),
        Some("rebind") => vec![rebound(&run, false)],
        Some("rebind-control") => vec![rebound(&run, true)],
        Some(other) => unknown_stage(
            other,
            &[
                "hour",
                "storage",
                "power-key",
                "lapse",
                "hang",
                "hang-control",
                "hung-reboot",
                "hung-poweroff",
                "hung-poweroff-a-person-by",
                "rebind",
                "rebind-control",
                "default-lapse",
                "default-kill",
                "default-hour",
            ],
        ),
    };
    run_group(
        group(
            "surya's Debian root from memory",
            [Step::new(
                Kind::Do,
                "the image, the root and the plan are the declared ones",
                run.the_files_are_the_declared_ones(),
            )]
            .into_iter()
            .chain(fits)
            .chain([
                Step::new(
                    Kind::Do,
                    "the lab machine has the programs",
                    run.the_lab_machine_is_ready(),
                ),
                Step::new(
                    Kind::Do,
                    "the lease is held; surya is at its fastboot screen, or goes there from its kept Debian by the word",
                    run.surya_is_brought_to_fastboot(),
                ),
                Step::new(
                    Kind::Do,
                    "in fastboot it is surya and its battery is enough",
                    run.the_phone_may_be_started(),
                ),
                Step::new(
                    Kind::Do,
                    "start the image from memory, push the root and hand over to it",
                    run.the_root_is_started_and_entered(),
                ),
                Step::new(Kind::Do, "ask the root what it shows", run.the_root_is_read()),
                Step::new(
                    Kind::Do,
                    "run the root's health check and keep its report",
                    run.the_health_check_is_run(),
                ),
            ])
            .chain(after_the_check)
            .chain([Step::new(
                Kind::Do,
                "leave surya where the run leaves it, nothing sent over fastboot, and write the outcome",
                run.the_phone_is_left_and_the_outcome_written(),
            )]),
        )
        .way_back(Step::new(
            Kind::Do,
            "leave surya where it is, nothing sent over fastboot, and write the outcome",
            run.the_same_after_a_stop(),
        )),
    );
}
