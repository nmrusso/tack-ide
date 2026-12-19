use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

use shared::{MutexExt, ProcessEnvironment};

use crate::application::ports::pty_exit_listener::PtyExitListener;
use crate::application::ports::pty_host::PtyHost;
use crate::application::ports::terminal_output::TerminalOutput;
use crate::domain::model::startup_cursor_query::StartupCursorQuery;
use crate::domain::model::terminal::{Terminal, TerminalId};
use crate::domain::model::terminal_size::TerminalSize;
use crate::domain::types::terminal_error::TerminalError;
use crate::domain::types::terminal_launch::TerminalLaunch;
#[cfg(windows)]
use crate::infrastructure::services::batch_file_arguments;
use crate::infrastructure::services::process_session::ProcessSession;
use crate::infrastructure::services::pty_error::PtyError;

type PtyChild = Box<dyn Child + Send + Sync>;

/// The process session of a running PTY, while it may still be signalled. `None` once someone
/// took over ending it. Whoever signals it holds the lock, and the waiter only reaps the leader
/// after taking it, so a session is never signalled after its leader's pid was freed.
type SessionSlot = Arc<Mutex<Option<ProcessSession>>>;

/// `PtyHost` on `portable-pty` (native PTYs).
///
/// Per terminal, three threads keep callers free of blocking I/O:
/// - **reader**: reads the PTY into a fixed buffer and hands each chunk to the `TerminalOutput`
///   synchronously, so at most one buffer is in flight here; while the output waits for its
///   reader the PTY is not read and the child blocks on its writes (kernel PTY buffer = the
///   bound). On Windows it answers the pseudo console's first cursor query itself
///   (`StartupCursorQuery`): the program runs only once it is answered;
/// - **writer**: drains the input queue into the PTY, in order (a child that does not read
///   cannot block the caller);
/// - **waiter**: waits for the shell to exit (without reaping it), ends whatever is left of its
///   session (background jobs), reaps it, tells the output (a reader that waits goes on), lets
///   the reader drain, drops the PTY and reports the exit. On macOS a shell's exit waits until
///   its output is read (its terminal is drained, then revoked): seen exiting, the reader goes
///   on as when it has exited. On Windows the output reaches its end only once the pseudo
///   console is closed (its host keeps the pipe open meanwhile), so the waiter closes it first,
///   then lets the reader drain to that end, so the exit still comes after the last output.
pub(crate) struct PortablePtyHost {
    default_shell: String,
    /// The environment every process starts from, instead of the app's own (`None`: the app's).
    /// Read at each start: it may be resolved after the app started.
    base_env: Option<Arc<dyn ProcessEnvironment>>,
    ptys: Arc<Mutex<HashMap<TerminalId, RunningPty>>>,
}

struct RunningPty {
    master: Box<dyn MasterPty + Send>,
    input: mpsc::Sender<Vec<u8>>,
    session: SessionSlot,
}

impl PortablePtyHost {
    /// Hang-up to forced kill.
    const GRACE: Duration = Duration::from_millis(500);
    /// How long the waiter lets the reader drain the last output after the session ended.
    #[cfg(unix)]
    const DRAIN: Duration = Duration::from_millis(250);
    /// On Windows the reader drains to the end the closed pseudo console gives, which comes once
    /// its host painted the last frame and exited.
    #[cfg(windows)]
    const DRAIN: Duration = Duration::from_secs(2);
    const READ_BUFFER: usize = 16 * 1024;
    #[cfg(unix)]
    const FALLBACK_SHELL: &'static str = "/bin/sh";
    #[cfg(windows)]
    const FALLBACK_SHELL: &'static str = "cmd.exe";

    pub(crate) fn new(default_shell: impl Into<String>) -> Self {
        Self {
            default_shell: default_shell.into(),
            base_env: None,
            ptys: Arc::default(),
        }
    }

    /// Processes start from `environment`'s variables as they are when each one starts.
    pub(crate) fn with_process_environment(
        mut self,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        self.base_env = Some(environment);
        self
    }

    /// The user's shell: `$SHELL`, else their account's (`process::user_shell`), else
    /// `/bin/sh`. On Windows PowerShell 7, else Windows PowerShell, else `cmd.exe`.
    pub(crate) fn user_shell() -> String {
        process::user_shell()
            .and_then(|shell| shell.into_os_string().into_string().ok())
            .filter(|shell| !shell.trim().is_empty())
            .unwrap_or_else(|| Self::FALLBACK_SHELL.to_owned())
    }

    fn command_for(&self, terminal: &Terminal) -> Result<CommandBuilder, PtyError> {
        let (program, args): (&str, &[String]) = match terminal.launch() {
            TerminalLaunch::DefaultShell => (&self.default_shell, &[]),
            TerminalLaunch::Program { program, args, .. } => (program, args),
        };
        let startable = self.startable(program, args)?;
        // A batch file's folder without `\\?\` where it reads the same: `cmd.exe` cannot use
        // one. Other programs keep the folder as given (it is the session's, compared with what
        // they report).
        #[cfg(windows)]
        let cwd = if batch_file_arguments::is_batch_file(&startable) {
            process::start_path(terminal.cwd().as_path())
        } else {
            terminal.cwd().as_path().to_path_buf()
        };
        #[cfg(not(windows))]
        let cwd = terminal.cwd().as_path();
        let mut command = CommandBuilder::new(startable);
        command.args(args);
        if let Some(base_env) = &self.base_env {
            command.env_clear();
            for (key, value) in base_env.variables().iter() {
                command.env(key, value);
            }
        }
        if let TerminalLaunch::Program { env, .. } = terminal.launch() {
            for (key, value) in env {
                command.env(key, value);
            }
        }
        command.cwd(cwd);
        command.env("TACK_SESSION_ID", terminal.session_id().to_string());
        command.env("TERM", "xterm-256color");
        Ok(command)
    }

    /// The program to start for `program`: as given on Unix (found on the `PATH` by the PTY
    /// library).
    #[cfg(unix)]
    #[expect(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "the same contract as on Windows, where it is looked up and may be refused"
    )]
    fn startable(&self, program: &str, _args: &[String]) -> Result<String, PtyError> {
        Ok(program.to_owned())
    }

    /// On Windows, looked up here (`process::resolve_on_path`: `PATHEXT`, `Path` whatever its
    /// case) on the processes' environment: the PTY library would take an extensionless file
    /// first, such as the shell script npm puts beside `claude.cmd`. A batch file is refused
    /// when an argument holds what `cmd.exe` would run (`batch_file_arguments`); its path loses
    /// `\\?\` where it reads the same (`process::start_path`).
    #[cfg(windows)]
    fn startable(&self, program: &str, args: &[String]) -> Result<String, PtyError> {
        use std::path::Path;

        use shared::FixedProcessEnvironment;

        let resolved = match &self.base_env {
            Some(environment) => process::resolve_on_path(Path::new(program), environment.as_ref()),
            None => process::resolve_on_path(
                Path::new(program),
                &FixedProcessEnvironment::new(Vec::new()),
            ),
        }
        .map_err(|error| PtyError::Spawn(error.into()))?;
        let resolved = resolved.to_string_lossy().into_owned();
        if !batch_file_arguments::is_batch_file(&resolved) {
            return Ok(resolved);
        }
        if let Some(position) = args
            .iter()
            .position(|argument| !batch_file_arguments::is_plain(argument))
        {
            return Err(PtyError::UnsafeBatchArgument {
                program: resolved,
                position: position + 1,
            });
        }
        // Its own folder (`%~dp0`) must be one `cmd.exe` can use.
        Ok(process::start_path(Path::new(&resolved))
            .to_string_lossy()
            .into_owned())
    }

    fn with_pty<T>(
        &self,
        terminal_id: TerminalId,
        action: impl FnOnce(&RunningPty) -> Result<T, TerminalError>,
    ) -> Result<T, TerminalError> {
        let ptys = self.ptys.lock_unpoisoned();
        let pty = ptys
            .get(&terminal_id)
            .ok_or(TerminalError::NotRunning(terminal_id))?;
        action(pty)
    }

    /// A started PTY whose threads could not all start: end it and forget it. The waiter
    /// (already running) reaps the child and reports the exit.
    fn abort_started(&self, terminal_id: TerminalId, error: TerminalError) -> TerminalError {
        // Taken out in its own statement: the map's lock is released before the (slow) ending.
        let started = self.ptys.lock_unpoisoned().remove(&terminal_id);
        if let Some(pty) = started {
            end_session(&pty.session);
        }
        error
    }
}

impl PtyHost for PortablePtyHost {
    fn spawn(
        &self,
        terminal: &Terminal,
        output: Arc<dyn TerminalOutput>,
        exits: Arc<dyn PtyExitListener>,
    ) -> Result<(), TerminalError> {
        let cwd = terminal.cwd().as_path();
        if !cwd.is_dir() {
            return Err(PtyError::MissingWorkingDirectory(cwd.to_path_buf()).into());
        }
        let size = terminal.size();
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: size.rows(),
                cols: size.cols(),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| PtyError::Open(error.into()))?;
        let child = pair
            .slave
            .spawn_command(self.command_for(terminal)?)
            .map_err(|error| PtyError::Spawn(error.into()))?;
        // Only the child keeps the slave open: EOF on the master then means it is gone.
        drop(pair.slave);
        let leader = leader_of(child.as_ref());
        let session: SessionSlot = Arc::new(Mutex::new(leader.clone()));

        let io = pair
            .master
            .try_clone_reader()
            .and_then(|reader| Ok((reader, pair.master.take_writer()?)));
        let (reader, writer) = match io {
            Ok(io) => io,
            Err(error) => {
                abandon(&session, child);
                return Err(PtyError::Connect(error.into()).into());
            }
        };

        // The waiter starts first and receives the child only once the PTY is registered, so
        // it cannot report an exit for a PTY that is not in the map yet.
        let id = terminal.id();
        let (child_tx, child_rx) = mpsc::channel::<PtyChild>();
        let (drained_tx, drained_rx) = mpsc::channel::<()>();
        let ending = output.clone();
        let waiter = {
            let ptys = self.ptys.clone();
            let session = session.clone();
            move || {
                let Ok(mut child) = child_rx.recv() else {
                    return;
                };
                // Background jobs outliving the shell would keep the PTY open and escape
                // `kill_all`: end them while the shell is a zombie (its pid still reserved).
                // On macOS the shell's exit waits until its output is read: the reader goes on.
                let exited = leader
                    .is_some_and(|leader| leader.wait_for_leader_exit(|| ending.process_ended()));
                if exited {
                    end_session(&session);
                }
                let exit_code = wait_exit_code(child.as_mut());
                if cfg!(windows) {
                    // Windows has no reaping: the child's handle (held until `child` drops) keeps
                    // its pid, and its exit could only be seen by waiting for it. End what it left.
                    end_session(&session);
                } else {
                    // Reaped: its pid may be reused, so nobody may signal the session any more.
                    session.lock_unpoisoned().take();
                }
                // A reader waiting for the page goes on: only what the PTY still holds is left.
                ending.process_ended();
                // Dropping the master hangs the PTY up; dropping the input queue ends the writer.
                // Taken out in its own statement: the map's lock (which every terminal's calls
                // take) is released before the PTY is closed. On Windows the output ends only
                // once the pseudo console is closed: closed before the drain, after it elsewhere.
                if cfg!(windows) {
                    let ended = ptys.lock_unpoisoned().remove(&id);
                    drop(ended);
                    drained_rx.recv_timeout(Self::DRAIN).ok();
                } else {
                    drained_rx.recv_timeout(Self::DRAIN).ok();
                    let ended = ptys.lock_unpoisoned().remove(&id);
                    drop(ended);
                }
                exits.exited(id, exit_code);
            }
        };
        if let Err(error) = spawn_thread(format!("pty-waiter-{id}"), waiter) {
            abandon(&session, child);
            return Err(error);
        }

        let (input, queued) = mpsc::channel();
        self.ptys.lock_unpoisoned().insert(
            id,
            RunningPty {
                master: pair.master,
                input: input.clone(),
                session,
            },
        );
        if let Err(mpsc::SendError(child)) = child_tx.send(child) {
            let error = TerminalError::from(PtyError::WaiterStopped);
            // Taken out in its own statement: the map's lock is released before abandoning it.
            let registered = self.ptys.lock_unpoisoned().remove(&id);
            if let Some(pty) = registered {
                abandon(&pty.session, child);
            }
            return Err(error);
        }
        let answers = cfg!(windows).then(|| input.clone());
        spawn_thread(format!("pty-reader-{id}"), move || {
            read_output(reader, output.as_ref(), answers);
            drop(drained_tx);
        })
        .map_err(|error| self.abort_started(id, error))?;
        spawn_thread(format!("pty-writer-{id}"), move || {
            write_input(writer, queued);
        })
        .map_err(|error| self.abort_started(id, error))?;
        Ok(())
    }

    fn write(&self, terminal_id: TerminalId, bytes: Vec<u8>) -> Result<(), TerminalError> {
        self.with_pty(terminal_id, |pty| {
            pty.input
                .send(bytes)
                .map_err(|_| TerminalError::NotRunning(terminal_id))
        })
    }

    fn resize(&self, terminal_id: TerminalId, size: TerminalSize) -> Result<(), TerminalError> {
        self.with_pty(terminal_id, |pty| {
            pty.master
                .resize(PtySize {
                    rows: size.rows(),
                    cols: size.cols(),
                    pixel_width: 0,
                    pixel_height: 0,
                })
                .map_err(|error| PtyError::Resize(error.into()).into())
        })
    }

    fn kill(&self, terminal_id: TerminalId) -> Result<(), TerminalError> {
        let session = self.with_pty(terminal_id, |pty| Ok(pty.session.clone()))?;
        spawn_thread(format!("pty-killer-{terminal_id}"), move || {
            // Holding the slot keeps the waiter from reaping the leader meanwhile.
            let slot = session.lock_unpoisoned();
            if let Some(session) = slot.as_ref() {
                session.terminate(Self::GRACE);
            }
        })
    }

    fn current_directory(&self, terminal_id: TerminalId) -> Option<std::path::PathBuf> {
        let session = self
            .ptys
            .lock_unpoisoned()
            .get(&terminal_id)?
            .session
            .clone();
        // Read while holding the slot: the leader is not reaped (its pid not reused) meanwhile.
        let slot = session.lock_unpoisoned();
        slot.as_ref().and_then(ProcessSession::current_directory)
    }

    fn process_id(&self, terminal_id: TerminalId) -> Option<u32> {
        let session = self
            .ptys
            .lock_unpoisoned()
            .get(&terminal_id)?
            .session
            .clone();
        // `None` once someone took over ending it (its pid may be freed soon).
        let slot = session.lock_unpoisoned();
        slot.as_ref().map(ProcessSession::leader_pid)
    }

    fn kill_all(&self) -> usize {
        let drained: Vec<RunningPty> = self
            .ptys
            .lock_unpoisoned()
            .drain()
            .map(|(_, pty)| pty)
            .collect();
        let mut slots: Vec<MutexGuard<'_, Option<ProcessSession>>> = drained
            .iter()
            .map(|pty| pty.session.lock_unpoisoned())
            .collect();
        let sessions: Vec<ProcessSession> =
            slots.iter_mut().filter_map(|slot| slot.take()).collect();
        ProcessSession::terminate_all(&sessions, Self::GRACE);
        drop(slots);
        drained.len()
    }
}

/// The process session `child` leads (Unix: it called `setsid`, so its pid is the session id).
#[cfg(unix)]
fn leader_of(child: &(dyn Child + Send + Sync)) -> Option<ProcessSession> {
    child.process_id().and_then(ProcessSession::led_by)
}

/// The job `child` is put in (Windows has no process sessions).
#[cfg(windows)]
fn leader_of(child: &(dyn Child + Send + Sync)) -> Option<ProcessSession> {
    ProcessSession::of_child(child)
}

/// Takes the session out of its slot and ends it (no-op when someone already took it). The
/// slot stays locked meanwhile, so the waiter cannot reap the leader in the middle.
fn end_session(slot: &SessionSlot) {
    let mut slot = slot.lock_unpoisoned();
    if let Some(session) = slot.take() {
        session.terminate(PortablePtyHost::GRACE);
    }
}

/// A child no waiter will look after: end its session, make sure it dies, reap it.
fn abandon(slot: &SessionSlot, mut child: PtyChild) {
    end_session(slot);
    if let Err(error) = child.kill() {
        tracing::debug!(%error, "abandoned pty child already gone");
    }
    child.wait().ok();
}

/// Reads the PTY to its end into `output`. With `answers` (Windows), the pseudo console's first
/// cursor query is answered there and left out of the output (`StartupCursorQuery`); the
/// sender is let go once it answered, so it does not keep the writer alive.
fn read_output(
    mut reader: Box<dyn Read + Send>,
    output: &dyn TerminalOutput,
    mut answers: Option<mpsc::Sender<Vec<u8>>>,
) {
    let mut query = StartupCursorQuery::default();
    let mut buffer = vec![0_u8; PortablePtyHost::READ_BUFFER];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let chunk = &buffer[..read];
                if answers.is_none() {
                    output.send(chunk.to_vec());
                    continue;
                }
                let (shown, asked) = query.take(chunk);
                if asked && let Some(input) = answers.take() {
                    input.send(StartupCursorQuery::ANSWER.to_vec()).ok();
                }
                if !shown.is_empty() {
                    output.send(shown);
                }
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            // Linux reports EIO once every slave fd is closed; Windows a broken pipe once the
            // pseudo console is closed.
            Err(_) => break,
        }
    }
    let held_back = query.finish();
    if !held_back.is_empty() {
        output.send(held_back);
    }
}

fn write_input(mut writer: Box<dyn Write + Send>, queued: Receiver<Vec<u8>>) {
    for bytes in queued {
        if let Err(error) = writer.write_all(&bytes).and_then(|()| writer.flush()) {
            tracing::debug!(%error, "pty input closed");
            break;
        }
    }
}

fn wait_exit_code(child: &mut (dyn Child + Send + Sync)) -> u32 {
    match child.wait() {
        Ok(status) => status.exit_code(),
        Err(error) => {
            tracing::warn!(%error, "cannot wait for the pty child");
            1
        }
    }
}

fn spawn_thread(name: String, body: impl FnOnce() + Send + 'static) -> Result<(), TerminalError> {
    thread::Builder::new()
        .name(name)
        .spawn(body)
        .map(drop)
        .map_err(|error| PtyError::Thread(error).into())
}
