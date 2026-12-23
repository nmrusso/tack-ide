use std::ffi::{OsStr, OsString};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use shared::FixedProcessEnvironment;

use crate::app_image::leave_app_image_out;
use crate::bounded_command_error::BoundedCommandError;
use crate::bounded_output::BoundedOutput;
use crate::git_config_pins::{GIT_CONFIG_PINS, git_config_variables};
use crate::git_restrictions::{NO_FETCH, NO_HOOKS, restricted_git_variables};
use crate::output_drain::drain_in_background;
use crate::process_group_child::ProcessGroupChild;
use crate::resolve_on_path::resolve_on_path;

/// How often the leader is checked while the deadline runs.
const POLL: Duration = Duration::from_millis(5);
/// How long, once it exited with its output complete at the marker, its output may take to
/// close: past it, something it started holds the output open.
const CLOSE_GRACE: Duration = Duration::from_millis(100);
/// How long it may keep running once its output is complete at the marker.
const EXIT_GRACE: Duration = Duration::from_millis(500);

/// Variables that would point git (or a CLI that runs git) at another repository than the
/// folder it runs in (set when the app itself is started from a git hook, for instance).
const GIT_REPOSITORY_OVERRIDES: [&str; 8] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
];

/// A program that starts a session of its own (`setsid`) and then runs, in its place, the one
/// named after `args`, exiting with 127 when that one cannot run.
struct SessionStarter {
    program: &'static str,
    args: &'static [&'static str],
}

/// The programs that start a session, the first one found used: util-linux's (or busybox's)
/// `setsid` on Linux; macOS has none, but has `perl`, whose `POSIX::setsid` is the call.
const SESSION_STARTERS: [SessionStarter; 2] = [
    SessionStarter {
        program: "setsid",
        args: &[],
    },
    SessionStarter {
        program: "/usr/bin/perl",
        args: &[
            "-e",
            "use POSIX (); POSIX::setsid() or die qq(setsid: $!\\n); exec { $ARGV[0] } @ARGV or exit 127;",
        ],
    },
];

/// A short command run to its end within a deadline.
///
/// - No stdin; stdout and stderr are drained on their own threads (it never blocks on a full
///   pipe) and returned whole.
/// - It runs in its own process group. If it, or something it started that still holds its
///   output, runs past the deadline, the whole group is killed and the leader reaped; the
///   leader is never reaped before that (its pid cannot be reused meanwhile).
/// - The environment is the app's without what an AppImage's launcher added
///   ([`leave_app_image_out`]), changed with [`env`](Self::env) and friends.
/// - With [`stdout_complete_at`](Self::stdout_complete_at), its stdout is complete at a marker:
///   something it started that keeps the output open is then killed with its group, not waited
///   for, and so is the command itself if it does not exit soon. What it started that let the
///   output go keeps running.
/// - With [`in_new_session`](Self::in_new_session), it has no controlling terminal.
#[derive(Debug)]
pub struct BoundedCommand {
    command: Command,
    timeout: Duration,
    stdout_complete_at: Option<Vec<u8>>,
    /// Whether `command` is a session starter running the one asked for.
    in_new_session: bool,
    /// Whether the app's environment was replaced.
    replaced_environment: bool,
}

impl BoundedCommand {
    /// `program` killed `timeout` after [`run`](Self::run) starts it.
    pub fn new(program: impl AsRef<OsStr>, timeout: Duration) -> Self {
        let mut command = Command::new(program);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        leave_app_image_out(&mut command);
        Self {
            command,
            timeout,
            stdout_complete_at: None,
            in_new_session: false,
            replaced_environment: false,
        }
    }

    /// `program` run as the leader of a session of its own, without a controlling terminal,
    /// even when the app has one (it was started from a terminal). In a process group of the
    /// app's session it would be a background job of that terminal: a program that reads it or
    /// wants to own it (an interactive shell does, at its start) is stopped, forever.
    ///
    /// Started through a program that starts the session and then runs `program` in its place
    /// ([`SESSION_STARTERS`]): the standard library cannot start a session, and calling `setsid`
    /// in the child needs `unsafe`. So a missing `program` is an exit status (127), not a start
    /// error. Where there is none, it only leads a process group, as with [`new`](Self::new).
    ///
    /// On Windows every command already runs without the app's console (in a hidden console of
    /// its own, `CREATE_NO_WINDOW`): `program` is started as with [`new`](Self::new), and a
    /// missing one is a start error.
    pub fn in_new_session(program: impl AsRef<OsStr>, timeout: Duration) -> Self {
        if cfg!(windows) {
            let mut session = Self::new(program, timeout);
            session.in_new_session = true;
            return session;
        }
        // An environment without variables: looked up on the app's own `PATH`.
        let app_path = FixedProcessEnvironment::new(Vec::new());
        let starter = SESSION_STARTERS.iter().find_map(|starter| {
            resolve_on_path(Path::new(starter.program), &app_path)
                .ok()
                .filter(|found| found.is_file())
                .map(|found| (found, starter.args))
        });
        match starter {
            Some((starter, args)) => {
                let mut session = Self::new(starter, timeout);
                session.command.args(args).arg(program);
                session.in_new_session = true;
                session
            }
            None => {
                tracing::warn!("no program starts a session here: a command runs in the app's");
                Self::new(program, timeout)
            }
        }
    }

    pub fn arg(&mut self, arg: impl AsRef<OsStr>) -> &mut Self {
        self.command.arg(arg);
        self
    }

    pub fn args<I, S>(&mut self, args: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.command.args(args);
        self
    }

    pub fn current_dir(&mut self, directory: impl AsRef<Path>) -> &mut Self {
        self.command.current_dir(directory);
        self
    }

    /// It gets `variables` instead of the app's environment; the app's when there are none (a
    /// login environment not known yet). Before any other change of the environment.
    pub fn environment(&mut self, variables: &[(String, String)]) -> &mut Self {
        if !variables.is_empty() {
            self.command
                .env_clear()
                .envs(variables.iter().map(|(name, value)| (name, value)));
            self.replaced_environment = true;
        }
        self
    }

    pub fn env(&mut self, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> &mut Self {
        self.command.env(name, value);
        self
    }

    pub fn env_remove(&mut self, name: impl AsRef<OsStr>) -> &mut Self {
        self.command.env_remove(name);
        self
    }

    /// Removes the variables that point git at another repository (`GIT_DIR`, `GIT_WORK_TREE`,
    /// `GIT_INDEX_FILE`…): git runs on the folder it is started in.
    pub fn without_git_repository_overrides(&mut self) -> &mut Self {
        for variable in GIT_REPOSITORY_OVERRIDES {
            self.command.env_remove(variable);
        }
        self
    }

    /// The git it runs, if any, gets [`GIT_CONFIG_PINS`](crate::GIT_CONFIG_PINS), whatever the
    /// repository's config says. Added to the `GIT_CONFIG_COUNT` config its
    /// environment already holds. Not the default: what a shell of the user's prints as its
    /// environment must stay the user's.
    pub fn with_git_config_pins(&mut self) -> &mut Self {
        self.with_git_config(GIT_CONFIG_PINS)
    }

    /// The git it runs, if any, runs no hook of the repository's: for reads, which may still
    /// rewrite the index and call `post-index-change`.
    pub fn without_git_hooks(&mut self) -> &mut Self {
        self.with_git_config([NO_HOOKS])
    }

    /// The git it runs, if any, fetches nothing: an object a partial clone lacks is missing.
    pub fn without_git_fetches(&mut self) -> &mut Self {
        self.command.envs(NO_FETCH);
        self
    }

    /// The git it runs, if any, runs nothing the repository names
    /// ([`restricted_git_variables`](crate::restricted_git_variables)), `undo` being what
    /// [`undoing_repository_commands`](crate::undoing_repository_commands) says.
    pub fn with_restricted_git(&mut self, undo: &[(OsString, OsString)]) -> &mut Self {
        let variables = restricted_git_variables(undo, |name| self.variable(name));
        self.command.envs(variables);
        self
    }

    /// The git it runs, if any, gets `entries` (key, value) over every config file, after the
    /// `GIT_CONFIG_COUNT` config its environment already holds.
    fn with_git_config<K: AsRef<OsStr>, V: AsRef<OsStr>>(
        &mut self,
        entries: impl IntoIterator<Item = (K, V)>,
    ) -> &mut Self {
        let variables = git_config_variables(entries, |name| self.variable(name));
        self.command.envs(variables);
        self
    }

    /// The value `name` has for the command: as set or removed here, else the app's own (none
    /// once [`environment`](Self::environment) replaced it).
    fn variable(&self, name: &str) -> Option<OsString> {
        match self.command.get_envs().find(|(set, _)| {
            set.to_str()
                .is_some_and(|set| shared::is_same_variable(set, name))
        }) {
            Some((_, value)) => value.map(OsStr::to_os_string),
            None if self.replaced_environment => None,
            None => std::env::var_os(name),
        }
    }

    /// Its stderr is thrown away instead of returned.
    pub fn discard_stderr(&mut self) -> &mut Self {
        self.command.stderr(Stdio::null());
        self
    }

    /// Its stdout is complete as soon as it holds `marker` (cut right after it). If it does not
    /// exit soon after that, or something it started still holds the output open, the whole
    /// group is killed (its status then says so: the marker is what tells it did its work).
    /// When it exits and the output closes, what it started is left running. Without the
    /// marker, stdout ends when it closes, as usual.
    pub fn stdout_complete_at(&mut self, marker: impl Into<Vec<u8>>) -> &mut Self {
        self.stdout_complete_at = Some(marker.into());
        self
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Starts it and waits, at most until the deadline, for it to exit and close its output.
    ///
    /// # Errors
    ///
    /// [`BoundedCommandError::Start`] if it cannot start, [`BoundedCommandError::TimedOut`] past
    /// the deadline (its group killed), [`BoundedCommandError::Output`] if its output cannot be
    /// read.
    pub fn run(&mut self) -> Result<BoundedOutput, BoundedCommandError> {
        let deadline = Instant::now() + self.timeout;
        let mut child = if self.in_new_session {
            ProcessGroupChild::spawn_session_leader(&mut self.command)
        } else {
            ProcessGroupChild::spawn(&mut self.command)
        }
        .map_err(BoundedCommandError::Start)?;
        let drains = drain_in_background(child.take_stdout(), self.stdout_complete_at.clone())
            .and_then(|stdout| {
                drain_in_background(child.take_stderr(), None).map(|stderr| (stdout, stderr))
            });
        // Dropping `child` on any early return kills its group and reaps it.
        let (stdout_drain, stderr_drain) = drains.map_err(BoundedCommandError::Output)?;
        // What it printed, once known: at the marker, or when its output closed.
        let mut printed: Option<Vec<u8>> = None;
        let mut at_marker = false;
        let mut exit_by = deadline;
        while !child.leader_exited() {
            if Instant::now() >= exit_by {
                if !at_marker {
                    return Err(BoundedCommandError::TimedOut(self.timeout));
                }
                // It printed all that was asked of it and still runs: not waited for.
                child.kill_group();
                break;
            }
            if printed.is_none()
                && let Some(marker) = &self.stdout_complete_at
                && let Ok(read) = stdout_drain.output.try_recv()
            {
                let read = read.map_err(BoundedCommandError::Output)?;
                at_marker = read.ends_with(marker);
                if at_marker {
                    exit_by = deadline.min(Instant::now() + EXIT_GRACE);
                }
                printed = Some(read);
            }
            thread::sleep(POLL);
        }
        // Something it started may keep a pipe open after it exits: bounded by the deadline.
        let stdout = match printed {
            Some(stdout) => stdout,
            None => self.collect(&stdout_drain.output, deadline)?,
        };
        let grace = CLOSE_GRACE.min(deadline.saturating_duration_since(Instant::now()));
        if self.stdout_complete_at.is_some() && !stdout_drain.closes_within(grace) {
            // Complete, yet something it started still holds the output: not waited for.
            child.kill_group();
        }
        let stderr = self.collect(&stderr_drain.output, deadline)?;
        let status = child.reap().map_err(BoundedCommandError::Output)?;
        Ok(BoundedOutput {
            status,
            stdout,
            stderr,
        })
    }

    fn collect(
        &self,
        drained: &Receiver<io::Result<Vec<u8>>>,
        deadline: Instant,
    ) -> Result<Vec<u8>, BoundedCommandError> {
        match drained.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(read) => read.map_err(BoundedCommandError::Output),
            Err(RecvTimeoutError::Timeout) => Err(BoundedCommandError::TimedOut(self.timeout)),
            Err(RecvTimeoutError::Disconnected) => Err(BoundedCommandError::Output(
                io::Error::other("the output reader stopped"),
            )),
        }
    }
}
