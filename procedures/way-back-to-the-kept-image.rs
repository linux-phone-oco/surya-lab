#!/usr/bin/env -S rust-script --force
//! surya back on the system it has today, over fastboot, from the lab machine
//! (procedures/way-back-to-the-kept-image.md says why). Nobody types a flash command.
//!   --stage files (also with no stage)   the files by their sums; no phone is asked
//!   --stage read                         surya in fastboot says what it is, by getvar alone
//!   --stage put-back-boot                writes boot; userdata was never touched
//!   --stage put-back-boot-and-userdata   writes userdata, then boot: it erases what is in userdata
//! The two writing stages need the phone's lease (`lpoco lab keeper`) and surya at its fastboot screen; they are run
//! by the coordinator's go only. `--dry-run` lists every write of a stage and does nothing. The values: device.toml
//! [procedures.surya-way-back], [images], [fastboot]; the steps: procedures/steps (way_back.rs, way_back_rig.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::way_back::{whole, Form, Target};
use surya_steps::way_back_rig::WayBack;

fn main() {
    let _run = procedure("surya way back", "xiaomi-surya");
    let back = WayBack::from_device();
    match stage().as_deref() {
        None | Some("files") => the_files(&back),
        Some("read") => {
            the_files(&back);
            the_phone_is_read_and_left_where_it_was(&back);
        }
        Some("put-back-boot") => put_back(&back, Form::Boot),
        Some("put-back-boot-and-userdata") => put_back(&back, Form::BootAndUserdata),
        Some(other) => unknown_stage(
            other,
            &[
                "files",
                "read",
                "put-back-boot",
                "put-back-boot-and-userdata",
            ],
        ),
    }
}

fn the_files(back: &WayBack) {
    step(
        "the way back's files are the declared ones",
        back.the_files_are_the_declared_ones(),
    );
    step(
        "where the second copy lies",
        back.say_where_the_second_copy_lies(),
    );
}

fn the_phone_is_read(back: &WayBack) {
    step(
        "surya in fastboot says what it is and what it holds, by getvar alone",
        back.surya_in_fastboot_is_as_declared(),
    );
}

/// The read: surya is brought to its fastboot screen by itself and sent home again, so that no hand sends a command.
fn the_phone_is_read_and_left_where_it_was(back: &WayBack) {
    const HOME: &str = "leave surya where this run found it";
    run_group(
        group(
            "read surya in fastboot",
            [
                Step::new(
                    Kind::Do,
                    "the lease is held; surya is at its fastboot screen, or goes there from its kept Debian by the word",
                    back.surya_is_brought_to_fastboot(),
                ),
                Step::new(
                    Kind::Do,
                    "surya in fastboot says what it is and what it holds, by getvar alone",
                    back.surya_in_fastboot_is_as_declared(),
                ),
            ],
        )
        .way_back(Step::new(Kind::Do, HOME, back.surya_is_left_where_it_was())),
    );
    step(HOME, back.surya_is_left_where_it_was());
}

fn put_back(back: &WayBack, form: Form) {
    if let Err(why) = whole(std::env::args()) {
        eprintln!("surya way back: {why}; nothing was run");
        std::process::exit(2);
    }
    the_files(back);
    if form == Form::BootAndUserdata {
        step(
            "surya's old system is gone by our own write: it does not answer, and the write's log says userdata was cleared",
            back.userdata_may_be_erased(form),
        );
    }
    step("the phone's lease is held", back.the_lease_is_held());
    the_phone_is_read(back);
    step(
        "nothing answers at the old system's address yet",
        back.nothing_answers_at_the_old_address(form),
    );
    for target in form.writes() {
        write_one(back, form, *target);
    }
    step(&back.restart_name(), back.restart());
    step("the old system is seen", back.the_old_system_is_seen(form));
}

fn write_one(back: &WayBack, form: Form, target: Target) {
    step(&back.write_name(target), back.write(form, target));
}
