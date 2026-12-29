//! surya's write of `boot` and `userdata` on a virtual machine laid out as the phone (item surya-write-read-back;
//! what must be seen: procedures/first-write.md). No phone is asked anything. README.md says how it is run.
//!
//! What decides is apart from what runs: `layout`, `states`, `cases` and `judge` are pure; `facts`, `disk`,
//! `machine`, `tool` and `isolation` reach files and processes.

pub mod app;
pub mod cases;
pub mod day;
pub mod disk;
pub mod facts;
pub mod isolation;
pub mod judge;
pub mod layout;
pub mod machine;
pub mod one_case;
pub mod relay;
pub mod starts;
pub mod states;
pub mod tool;
