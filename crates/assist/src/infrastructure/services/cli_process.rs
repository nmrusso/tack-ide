use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use process::{
    GitConfigListingError, ProcessGroupChild, ResolveError, git_config_pin_variables,
    repository_commands_undone, resolve_on_path, restricted_git_variables,
};
use shared::ProcessEnvironment;

use crate::domain::model::assist_cancellation::AssistCancellation;

const POLL: Duration = Duration::from_millis(20);
/// How long output is still read after the CLI exited (a helper it started may hold the pipe).
const DRAIN_GRACE: Duration = Duration::from_millis(500);
/// How long reading the repository's git config may take.
const GIT_CONFIG_TIMEOUT: Duration = Duration::from_secs(5);
/// The most of its stderr kept (the end of it says why it failed).
const MAX_STDERR: usize = 64 * 1024;

/// Variables that would make the CLI think it runs inside another agent session, or report to
/// the app as one of its sessions.
const SESSION_VARIABLES: [&str; 5] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CODEX_SANDBOX",
    "TACK_SESSION_ID",
    "TACK_HOOK_SOCKET",
];

/// One run of an agent CLI: its arguments, the text written to its stdin (then closed), the
/// folder it runs in, and when it is stopped.
pub(crate) struct CliRun {
    pub(crate) cwd: PathBuf,
    pub(crate) args: Vec<String>,
    /// The git it runs takes no command from the repository (the root is not trusted).
    pub(crate) restrict_git: bool,
    pub(crate) stdin: String,
    pub(crate) timeout: Duration,
    pub(crate) cancellation: AssistCancellation,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CliEnd {
    Exited {
        success: bool,
        code: Option<i32>,
        stderr: String,
    },
    TimedOut,
    Cancelled,
}

/// Why a run did not start; the error that stopped it is its `source()`.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CliStartError {
    /// No such program (not on the login-shell `PATH`).
    #[error("it is not on the login shell's PATH")]
    Missing,
    /// The program found cannot be run by its path (not UTF-8).
    #[error("cannot resolve the program")]
    Unresolvable(#[source] ResolveError),
    /// What the repository's git config names could not be read, so it cannot be kept from
    /// running.
    #[error("cannot read the repository's git config")]
    GitConfig(#[source] GitConfigListingError),
    /// The program could not be spawned.
    #[error("cannot run {}", program.display())]
    Spawn {
        program: PathBuf,
        #[source]
        source: io::Error,
    },
    /// The thread that follows it could not start (the CLI is killed).
    #[error("cannot follow the CLI")]
    Follow(#[source] io::Error),
}

/// Receives a run's stdout, line by line, then how it ended (on the run's own thread).
pub(crate) trait CliListener: Send {
    fn line(&mut self, line: &str);
    fn end(self: Box<Self>, end: CliEnd);
}

/// Runs an agent CLI non-interactively, in the background, bounded in time.
///
/// - The program is looked up on the `PATH` of the user's login environment at each run (a
///   desktop launch may lack `~/.local/bin`), unless it is a path. The CLI gets that
///   environment (the app's own when it is unknown) without the variables of an agent session,
///   with `NO_COLOR=1`. The git it runs gets the process kernel's git config pins (no
///   fsmonitor command of the repository's, no bare repository taken from inside a project); with
///   `restrict_git`, neither filter drivers, hooks nor transports of the repository's
///   (`process::restricted_git_variables`), read from its config before the CLI starts.
/// - It runs in its own process group (`ProcessGroupChild`). Cancelled or past its timeout, the
///   whole group is killed; after it exits, helpers it left behind are killed too. Its leader is
///   never reaped before the group is signalled (its pid cannot be reused meanwhile).
pub(crate) struct CliProcess {
    program: PathBuf,
    environment: Arc<dyn ProcessEnvironment>,
}

impl CliProcess {
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        Self {
            program: program.into(),
            environment,
        }
    }

    /// Starts `run`; `listener` then gets its output and its end from another thread.
    pub(crate) fn start(
        &self,
        run: CliRun,
        listener: Box<dyn CliListener>,
    ) -> Result<(), CliStartError> {
        let program = self.resolve().map_err(|error| match error {
            ResolveError::NotFound(_) => CliStartError::Missing,
            ResolveError::NotUtf8(_) => CliStartError::Unresolvable(error),
        })?;
        let variables = self.environment.variables();
        let git_variables = self.git_variables(&run, &variables)?;
        let mut command = Command::new(&program);
        if !variables.is_empty() {
            command
                .env_clear()
                .envs(variables.iter().map(|(name, value)| (name, value)));
        }
        for variable in SESSION_VARIABLES {
            command.env_remove(variable);
        }
        command
            .args(&run.args)
            .current_dir(&run.cwd)
            .env("NO_COLOR", "1")
            .envs(git_variables)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match ProcessGroupChild::spawn(&mut command) {
            Ok(child) => child,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(CliStartError::Missing);
            }
            Err(source) => return Err(CliStartError::Spawn { program, source }),
        };
        let deadline = Instant::now() + run.timeout;
        write_in_background(child.take_stdin(), run.stdin);
        let lines = lines_in_background(child.take_stdout());
        let stderr = tail_in_background(child.take_stderr());
        let supervisor = Supervisor {
            child,
            deadline,
            cancellation: run.cancellation,
        };
        // A thread that cannot start drops the supervisor unstarted: its `ProcessGroupChild`
        // kills the CLI's group and reaps it.
        thread::Builder::new()
            .name("assist-cli".to_owned())
            .spawn(move || supervisor.run(&lines, &stderr, listener))
            .map(|_| ())
            .map_err(CliStartError::Follow)
    }

    /// What the git the CLI runs in `run`'s folder gets, over the config in `variables`.
    fn git_variables(
        &self,
        run: &CliRun,
        variables: &[(String, String)],
    ) -> Result<Vec<(String, OsString)>, CliStartError> {
        let already = |name: &str| inherited(variables, name);
        if !run.restrict_git {
            return Ok(git_config_pin_variables(already));
        }
        let undo =
            repository_commands_undone(&run.cwd, self.environment.as_ref(), GIT_CONFIG_TIMEOUT)
                .map_err(CliStartError::GitConfig)?;
        Ok(restricted_git_variables(&undo, already))
    }

    /// The program to run: as given when it is a path, else the first one on the login `PATH`
    /// (the app's own when the login environment has none).
    fn resolve(&self) -> Result<PathBuf, ResolveError> {
        resolve_on_path(&self.program, self.environment.as_ref())
    }
}

/// The value of `name` in the environment the CLI gets: the login one, the app's own when empty.
fn inherited(variables: &[(String, String)], name: &str) -> Option<OsString> {
    if variables.is_empty() {
        return std::env::var_os(name);
    }
    variables
        .iter()
        .find(|(set, _)| set == name)
        .map(|(_, value)| value.into())
}

/// Follows one running CLI until it ends. Dropped before it reaped the CLI (its thread could
/// not start, or it stopped on the way), its `ProcessGroupChild` kills the CLI's group and
/// reaps it: no CLI is left running, or as a zombie, with nobody following it.
struct Supervisor {
    child: ProcessGroupChild,
    deadline: Instant,
    cancellation: AssistCancellation,
}

impl Supervisor {
    fn run(
        mut self,
        lines: &Receiver<String>,
        stderr: &Receiver<String>,
        mut listener: Box<dyn CliListener>,
    ) {
        let mut exited_at: Option<Instant> = None;
        loop {
            if let Some(stopped) = self.stopped() {
                return listener.end(stopped);
            }
            match lines.recv_timeout(POLL) {
                Ok(line) => listener.line(&line),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if exited_at.is_none() && self.child.leader_exited() {
                        exited_at = Some(Instant::now());
                    }
                    if exited_at.is_some_and(|at| at.elapsed() >= DRAIN_GRACE) {
                        break;
                    }
                }
            }
        }
        while !self.child.leader_exited() {
            if let Some(stopped) = self.stopped() {
                return listener.end(stopped);
            }
            thread::sleep(POLL);
        }
        // Whatever it started and left running (a shell, an MCP server) goes with it.
        let status = self.child.end();
        let stderr = stderr.recv_timeout(DRAIN_GRACE).unwrap_or_default();
        let end = match status {
            Ok(status) => CliEnd::Exited {
                success: status.success(),
                code: exit_code(status),
                stderr,
            },
            Err(error) => CliEnd::Exited {
                success: false,
                code: None,
                stderr: format!("cannot wait for the CLI: {error}"),
            },
        };
        listener.end(end);
    }

    /// `Cancelled` or `TimedOut` (the group killed and the leader reaped), else `None`.
    fn stopped(&mut self) -> Option<CliEnd> {
        let end = if self.cancellation.is_cancelled() {
            CliEnd::Cancelled
        } else if Instant::now() >= self.deadline {
            CliEnd::TimedOut
        } else {
            return None;
        };
        let _ = self.child.end();
        Some(end)
    }
}

/// Writes `text` to `stdin` on its own thread, then closes it (the CLI reads its prompt to the
/// end). A CLI that exits first makes the write fail quietly.
fn write_in_background(stdin: Option<impl Write + Send + 'static>, text: String) {
    let Some(mut stdin) = stdin else {
        return;
    };
    let spawned = thread::Builder::new()
        .name("assist-cli-stdin".to_owned())
        .spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "cannot write an assist prompt");
    }
}

/// Sends each line of `stdout` (lossy UTF-8, without its line break) until it closes.
fn lines_in_background(stdout: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let Some(stdout) = stdout else {
        return receiver;
    };
    let spawned = thread::Builder::new()
        .name("assist-cli-stdout".to_owned())
        .spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = Vec::new();
            loop {
                line.clear();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let text = String::from_utf8_lossy(&line);
                        let text = text.trim_end_matches(['\n', '\r']);
                        if sender.send(text.to_owned()).is_err() {
                            break;
                        }
                    }
                }
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "cannot read an assist CLI's output");
    }
    receiver
}

/// Reads `stderr` to its end on its own thread and sends its last `MAX_STDERR` bytes.
fn tail_in_background(stderr: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let Some(mut stderr) = stderr else {
        let _ = sender.send(String::new());
        return receiver;
    };
    let spawned = thread::Builder::new()
        .name("assist-cli-stderr".to_owned())
        .spawn(move || {
            let mut kept: Vec<u8> = Vec::new();
            let mut chunk = [0_u8; 8192];
            while let Ok(read) = stderr.read(&mut chunk) {
                if read == 0 {
                    break;
                }
                kept.extend_from_slice(&chunk[..read]);
                if kept.len() > MAX_STDERR {
                    kept.drain(..kept.len() - MAX_STDERR);
                }
            }
            let _ = sender.send(String::from_utf8_lossy(&kept).trim().to_owned());
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "cannot read an assist CLI's errors");
    }
    receiver
}

/// The CLI's exit code; one killed by a signal (Unix) gets 128 plus the signal, as a shell reports
/// it.
fn exit_code(status: ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status
            .code()
            .or_else(|| status.signal().map(|signal| 128 + signal))
    }
    #[cfg(not(unix))]
    {
        status.code()
    }
}
