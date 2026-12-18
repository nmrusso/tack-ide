//! `LoginEnvironment` that asks the user's shell:
//! `$SHELL -l -i -c '<print a marker; env -0; print an end marker>'`.
//!
//! Login + interactive, so both profile and rc files run (nvm is usually set up in `.bashrc` /
//! `.zshrc`). Whatever the start-up files print comes before the marker and is ignored; `env -0`
//! separates variables with NUL, so values may hold newlines. The shell is a `BoundedCommand`
//! with no stdin and its stderr discarded.
//!
//! It starts from the app's environment without what the tools that started the app left there
//! (`launcher_traces`): as a terminal opened from the desktop would.
//!
//! It runs in a session of its own, without a terminal. When the app is started from a
//! terminal, an interactive shell in the app's session finds it (`/dev/tty`), sees another
//! program in front and stops itself until it is brought there, which never happens. Without
//! one it starts without job control, and a start-up file that asks something gets no answer
//! at once instead of waiting for it.
//!
//! Its output is complete at the end marker: a shell still running after it (a slow logout
//! file), or something the start-up files left holding the output open (a daemon), does not
//! hold the probe up: it is killed with the group. What they started in the background with its
//! output elsewhere keeps running. Without the end marker within the timeout, the whole group
//! is killed.

use std::path::PathBuf;
use std::time::Duration;

use process::{BoundedCommand, BoundedCommandError};

use crate::login_environment::{LoginEnvironment, LoginEnvironmentError, UserEnvironment};

const MARKER: &str = "__TACK_LOGIN_ENVIRONMENT__";
const END_MARKER: &str = "__TACK_LOGIN_ENVIRONMENT_END__";
/// Prints the markers around the environment. Each is written in two halves, so a shell that
/// echoes the commands it runs (a `DEBUG` trap setting the terminal's title) never prints one
/// before its time.
const SCRIPT: &str = "printf '%s%s' '__TACK_LOGIN_' 'ENVIRONMENT__'; \
     env -0 && printf '%s%s' '__TACK_LOGIN_' 'ENVIRONMENT_END__'";
/// Describe the probe shell itself, not the user's environment.
const DROPPED: [&str; 4] = ["PWD", "OLDPWD", "SHLVL", "_"];

pub struct LoginShellEnvironment {
    shell: PathBuf,
    timeout: Duration,
    /// What the shell starts from.
    base: UserEnvironment,
}

impl LoginShellEnvironment {
    /// How long the user's shell start-up may take before the app gives up on it (it runs
    /// off the startup path, and processes wait for it much less: some profiles take seconds).
    pub const TIMEOUT: Duration = Duration::from_secs(15);

    pub fn new(shell: impl Into<PathBuf>, timeout: Duration) -> Self {
        Self {
            shell: shell.into(),
            timeout,
            base: UserEnvironment::of_this_process(),
        }
    }

    /// The user's login shell: `$SHELL`, else the one of their account (the directory service
    /// on macOS: an app opened from Finder or the Dock may have no `$SHELL`). `None` when
    /// neither names one.
    pub fn of_user(timeout: Duration) -> Option<Self> {
        process::user_shell().map(|shell| Self::new(shell, timeout))
    }
}

impl LoginEnvironment for LoginShellEnvironment {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
        let output = BoundedCommand::in_new_session(&self.shell, self.timeout)
            .environment(self.base.variables())
            .args(["-l", "-i", "-c", SCRIPT])
            .discard_stderr()
            .stdout_complete_at(END_MARKER)
            .run()
            .map_err(|error| match error {
                BoundedCommandError::TimedOut(timeout) => {
                    LoginEnvironmentError::TimedOut { timeout }
                }
                BoundedCommandError::Start(error) => {
                    LoginEnvironmentError::Failed(format!("cannot start: {error}"))
                }
                BoundedCommandError::Output(error) => {
                    LoginEnvironmentError::Failed(format!("cannot read its output: {error}"))
                }
            })?;
        // Printed whole: how the shell ended after that (a logout file that fails, killed for
        // not ending) does not matter.
        if let Some(printed) = output.stdout.strip_suffix(END_MARKER.as_bytes()) {
            return parse(printed);
        }
        Err(LoginEnvironmentError::Failed(if output.status.success() {
            "it did not print its environment".to_owned()
        } else {
            format!("exited with {}", output.status)
        }))
    }
}

/// The variables after the marker (`NAME=value`, NUL-separated), minus the probe's own.
fn parse(output: &[u8]) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
    let start = find(output, MARKER.as_bytes()).ok_or_else(|| {
        LoginEnvironmentError::Failed("it did not print its environment".to_owned())
    })? + MARKER.len();
    let variables = output[start..]
        .split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok())
        .filter_map(|entry| entry.split_once('='))
        // What the shell printed between the marker and the first variable (a title, a line)
        // ends in a control character; no name holds one.
        .map(|(name, value)| (name.rsplit(char::is_control).next().unwrap_or(name), value))
        .filter(|(name, _)| !name.is_empty() && !DROPPED.contains(name))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    Ok(variables)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
