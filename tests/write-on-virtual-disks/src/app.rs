//! A command of the day as a keeper's session starts it, and the death of the app that holds the session.
//!
//! In life a real run leaves the session for a scope of its own (lpoco-attended and image-install step outside the
//! app's), so the app's death kills the session and not the run; the run keeps the session's stdin, stdout and stderr.
//! Here the run is a process the app's death does not touch, and the session is the one process that holds the far end
//! of what the run says: its death is SIGKILL to that process. Whether the stepping out succeeds on the lab machine is
//! not shown by this: a run that stayed in the app's scope dies with it.
//!
//! [`Stdio::Files`] is the bridge (`CMD > run.out 2>&1 < /dev/null`, then `tail -f run.out` from a second call);
//! [`Stdio::Pipes`] is the same without it, the session reading the run through a pipe.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stdio {
    Files,
    Pipes,
}

/// A run and the session that reads it.
pub struct Session {
    run: Child,
    /// the app's part: `tail -f` of the file, or the far end of the pipe, which writes the file as it reads
    reader: Child,
}

/// An error on the way ends the reader too: `tail -f` would else stay.
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.reader.kill();
        let _ = self.reader.wait();
    }
}

impl Session {
    /// `run`, with the environment and folder the caller gave it, and its session. `NAME.out` in `dir` holds what the
    /// run said (without the bridge: what the app had read before it died).
    pub fn start(
        stdio: Stdio,
        mut run: Command,
        dir: &Path,
        name: &str,
    ) -> Result<Session, String> {
        let said = dir.join(format!("{name}.out"));
        let io = |e: std::io::Error| format!("{name}: {e}");
        let file = std::fs::File::create(&said).map_err(io)?;
        run.stdin(std::process::Stdio::null());
        let mut reader;
        match stdio {
            Stdio::Files => {
                run.stdout(file.try_clone().map_err(io)?).stderr(file);
                reader = Command::new("tail");
                reader.arg("-f").arg(&said);
            }
            Stdio::Pipes => {
                let (read, write) = std::io::pipe().map_err(io)?;
                run.stdout(write.try_clone().map_err(io)?).stderr(write);
                reader = Command::new("tee");
                reader.arg(&said).stdin(read);
            }
        }
        reader.stdout(std::process::Stdio::null());
        let reader = reader.spawn().map_err(io)?;
        // the `Command` holds the pipe's write ends until this returns; then the run alone holds them
        let run = run.spawn().map_err(io)?;
        Ok(Session { run, reader })
    }

    /// The app dies: what reads the run is killed at once. An error where it was not there to die.
    pub fn app_dies(&mut self) -> Result<(), String> {
        self.reader.kill().map_err(|e| format!("kill: {e}"))?;
        let ended = self.reader.wait().map_err(|e| e.to_string())?;
        (ended.signal() == Some(9))
            .then_some(())
            .ok_or_else(|| format!("the session did not die by the kill: {ended}"))
    }

    /// The run's exit status, once the run has ended, as a shell says it.
    pub fn status(&mut self) -> Result<Option<i32>, String> {
        let ended = self.run.try_wait().map_err(|e| e.to_string())?;
        Ok(ended.map(as_a_shell_says))
    }
}

/// A process ended by a signal is 128 and the signal.
fn as_a_shell_says(ended: ExitStatus) -> i32 {
    ended
        .code()
        .unwrap_or_else(|| 128 + ended.signal().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// A run that says a line after the app has died, then says whether it could.
    fn said_after_the_death(stdio: Stdio) -> i32 {
        let dir = std::env::temp_dir().join(format!("app-dies-{}-{stdio:?}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut run = Command::new("sh");
        run.args(["-c", "echo first; sleep 2; echo second"]);
        let mut session = Session::start(stdio, run, &dir, "run").unwrap();
        let said = dir.join("run.out");
        let until = Instant::now() + Duration::from_secs(20);
        while !std::fs::read_to_string(&said).is_ok_and(|s| s.contains("first")) {
            assert!(Instant::now() < until, "the run said nothing");
            std::thread::sleep(Duration::from_millis(50));
        }
        session.app_dies().unwrap();
        let status = loop {
            if let Some(status) = session.status().unwrap() {
                break status;
            }
            assert!(Instant::now() < until, "the run did not end");
            std::thread::sleep(Duration::from_millis(50));
        };
        std::fs::remove_dir_all(&dir).unwrap();
        status
    }

    #[test]
    fn a_run_over_the_bridge_outlives_the_app_and_a_run_on_a_pipe_loses_its_words() {
        assert_eq!(said_after_the_death(Stdio::Files), 0);
        // `echo` into a pipe with no reader: the shell is ended by SIGPIPE (13)
        assert_eq!(said_after_the_death(Stdio::Pipes), 141);
    }
}
