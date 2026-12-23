//! The two ways this lab reaches programs: the phone's root shell through `lpoco lab` (never ssh of its own),
//! and a program on the lab machine. Behind traits, so the decisions above them are tested without a phone.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// What a program said on each of its two streams.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Said {
    pub ok: bool,
    pub out: String,
    pub err: String,
}

/// A root script on the phone. `Ok` with `ok = false` is a script that ran and failed.
pub trait Phone {
    fn root(&self, script: &str) -> Result<Said, String>;
}

/// The phone through `lpoco lab phone root`, run in the lab's folder so that it reads its device.toml. What it
/// answers is handed back and never printed: a file off the phone can be a secret.
pub struct Lab {
    pub base: PathBuf,
}

/// The longest one call may take: the journal and the largest partition go over USB as text.
const CALL_LIMIT: &str = "1800";

impl Phone for Lab {
    fn root(&self, script: &str) -> Result<Said, String> {
        let mut cmd = Command::new("timeout");
        cmd.args([CALL_LIMIT, "lpoco", "lab", "phone", "root"])
            .current_dir(&self.base);
        run(cmd, script)
    }
}

/// Run a program with `input` on its standard input; both streams are kept.
pub fn run(mut cmd: Command, input: &str) -> Result<Said, String> {
    let name = format!("{cmd:?}");
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{name}: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        // a program that ends before it has read its input is judged by its exit, not by this write
        let _ = stdin.write_all(input.as_bytes());
    }
    let done = child
        .wait_with_output()
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(Said {
        ok: done.status.success(),
        out: String::from_utf8_lossy(&done.stdout).into_owned(),
        err: String::from_utf8_lossy(&done.stderr).into_owned(),
    })
}
