#!/usr/bin/env -S rust-script --force
//! Whether the declared root is proven: the last three starts of it that the keeper's runs kept, each ended on (a),
//! and every test of each health report held against the first one's. Reads this machine's run folders only; no
//! phone is asked anything.
//!   rust-script --force procedures/compare-starts.rs
//! Ends with status 1, saying each difference, where the root is not proven. The values: device.toml
//! [procedures.surya-start-root-from-memory] root_sha256; the step: procedures/steps (proof.rs).
//!
//! ```cargo
//! [dependencies]
//! surya-steps = { path = "steps" }
//! ```

use surya_steps::lpoco_attended::prelude::*;
use surya_steps::proof::the_last_three_starts_agree;

fn main() {
    let _run = procedure("surya compare starts", "xiaomi-surya");
    step(
        "the last three starts of the root agree",
        the_last_three_starts_agree,
    );
}
