//! The two ways this lab reaches programs: the phone's root shell through `lpoco lab` (never ssh of its own),
//! and a program on the lab machine. Behind traits, so the decisions above them are tested without a phone.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The lab's folder, where device.toml and every relative path lie, whatever the cwd.
pub(crate) fn base() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// device.toml as the tables it says, for what the runner's values do not give (lists, another procedure's table).
/// One that does not read is an empty table: each reader says which key is missing.
pub(crate) fn manifest() -> toml::Value {
    std::fs::read_to_string(base().join("device.toml"))
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_else(|| toml::Value::Table(Default::default()))
}

/// device.toml read and checked by the type that owns the format, for the tables that type reads itself.
pub(crate) fn declared() -> Result<lpoco_manifest::Manifest, String> {
    let file = base().join("device.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    lpoco_manifest::Manifest::parse(&text).map_err(|e| format!("{}: {e}", file.display()))
}

/// The lab user's home.
pub(crate) fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".into())
}

/// A declared folder or file, `~/` the lab user's home.
pub(crate) fn declared_path(text: &str) -> Result<PathBuf, String> {
    match text.strip_prefix("~/") {
        Some(rest) => home().map(|h| h.join(rest)),
        None => Ok(PathBuf::from(text)),
    }
}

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
    /// the seconds one call may take, as `timeout` reads them
    pub limit: &'static str,
}

/// The longest a call of the read-off may take: the journal and the largest partition go over USB as text.
pub const READ_OFF_LIMIT: &str = "1800";

impl Phone for Lab {
    fn root(&self, script: &str) -> Result<Said, String> {
        let mut cmd = Command::new("timeout");
        cmd.args([self.limit, "lpoco", "lab", "phone", "root"])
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
