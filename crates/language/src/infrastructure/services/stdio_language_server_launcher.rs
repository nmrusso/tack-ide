use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::thread;
use std::time::{Duration, Instant};

use process::ProcessGroupChild;
use shared::{MutexExt, ProcessEnvironment};

use crate::application::ports::language_server_launcher::LanguageServerLauncher;
use crate::application::ports::language_server_listener::LanguageServerListener;
use crate::domain::model::language_server::{LanguageServer, LanguageServerId};
use crate::domain::types::language_error::LanguageError;
use crate::infrastructure::services::json_rpc_framing;

/// A running server's process (the leader of its group) while its group may still be
/// signalled; `None` once the waiter took it to reap it. The waiter waits for the leader's exit
/// and a stopper kills the group under the read lock; the leader is reaped only after being
/// taken out under the write lock, so a group is never signalled after its leader's pid was
/// freed.
type GroupSlot = Arc<RwLock<Option<ProcessGroupChild>>>;

/// `LanguageServerLauncher` over child processes and their stdio pipes.
///
/// Per server, four threads keep callers free of blocking I/O:
/// - **writer**: drains the message queue into stdin, framed, in order; when the queue is
///   dropped (stop) it closes stdin after the last queued message;
/// - **reader**: splits stdout into messages (`Content-Length`) and hands each to the
///   listener; after a malformed frame it only drains (the stream cannot be resynchronised);
/// - **stderr**: the server's log, to `tracing` at debug level;
/// - **waiter**: waits for the server to exit (without reaping it), kills what is left of its
///   process group (helpers it started), reaps it, tells the listener (a reader waiting for the
///   editor goes on), lets the reader drain and reports the exit.
///
/// All four start before the server is registered: if one cannot, the server is dropped
/// unregistered (`ProcessGroupChild` kills its group and reaps it) and nothing else is left.
///
/// A stopped server stays registered, with its input closed, until the waiter sees it exit: a
/// `stop_all` while a `stop` still waits out its grace ends it too, so it never outlives the app.
///
/// Servers start from the base environment when one is given (the user's login shell's: a
/// `#!/usr/bin/env node` server needs its `PATH`, nvm's variables…), else from the app's.
pub(crate) struct StdioLanguageServerLauncher {
    servers: Arc<Mutex<HashMap<LanguageServerId, RunningServer>>>,
    base_env: Option<Arc<dyn ProcessEnvironment>>,
}

struct RunningServer {
    /// `None` once it is being stopped: nothing more is sent to it.
    input: Option<mpsc::Sender<Vec<u8>>>,
    group: GroupSlot,
    exit: Arc<ExitSignal>,
}

/// A server whose input was closed, until it exits or its group is killed.
struct EndingServer {
    exit: Arc<ExitSignal>,
    group: GroupSlot,
}

impl StdioLanguageServerLauncher {
    /// From closing a server's input (after `shutdown` + `exit`) to killing its group.
    const GRACE: Duration = Duration::from_secs(1);
    /// How long the waiter lets the reader drain the last messages after the exit.
    const DRAIN: Duration = Duration::from_millis(250);
    const MAX_LOG_LINE: usize = 1_000;

    pub(crate) fn new() -> Self {
        Self {
            servers: Arc::default(),
            base_env: None,
        }
    }

    /// Servers start from `environment`'s variables as they are when each one starts.
    pub(crate) fn with_process_environment(
        mut self,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        self.base_env = Some(environment);
        self
    }

    /// Closes `id`'s input, leaving it registered (its waiter unregisters it once it exits);
    /// `None` if it is unknown or already being stopped. The map's lock is released on return,
    /// so ending the server (which may wait out the grace) never stalls the other servers.
    fn close_input(&self, id: LanguageServerId) -> Option<EndingServer> {
        let mut servers = self.servers.lock_unpoisoned();
        let server = servers.get_mut(&id)?;
        server.input.take()?;
        Some(EndingServer {
            exit: server.exit.clone(),
            group: server.group.clone(),
        })
    }
}

impl LanguageServerLauncher for StdioLanguageServerLauncher {
    fn start(
        &self,
        server: &LanguageServer,
        listener: Arc<dyn LanguageServerListener>,
    ) -> Result<(), LanguageError> {
        let root = server.root().as_path();
        if !root.is_dir() {
            return Err(LanguageError::Process(format!(
                "the root {} does not exist",
                root.display()
            )));
        }
        let mut command = Command::new(server.binary());
        if let Some(base_env) = &self.base_env {
            command
                .env_clear()
                .envs(base_env.variables().iter().map(|(key, value)| (key, value)));
        }
        command
            .args(server.spec().args())
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = ProcessGroupChild::spawn(&mut command).map_err(|error| {
            LanguageError::Process(format!(
                "cannot start {}: {error}",
                server.binary().display()
            ))
        })?;
        // From here on, an early return drops `child`: its group is killed and it is reaped.
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.take_stdin(), child.take_stdout(), child.take_stderr())
        else {
            return Err(LanguageError::Process("no stdio pipes".to_owned()));
        };
        let group: GroupSlot = Arc::new(RwLock::new(Some(child)));

        // The waiter starts waiting only once the server is registered, so it cannot report an
        // exit for a server that is not in the map yet.
        let id = server.id();
        let exit = Arc::new(ExitSignal::default());
        let (registered_tx, registered_rx) = mpsc::channel::<()>();
        let (drained_tx, drained_rx) = mpsc::channel::<()>();
        let (input, queued) = mpsc::channel();
        let waiter = {
            let servers = self.servers.clone();
            let group = group.clone();
            let exit = exit.clone();
            let listener = listener.clone();
            move || {
                if registered_rx.recv().is_err() {
                    // Not registered: whoever started it ends it.
                    return;
                }
                let exit_code = wait_and_end_group(&group);
                exit.set();
                listener.process_ended();
                drained_rx.recv_timeout(Self::DRAIN).ok();
                servers.lock_unpoisoned().remove(&id);
                listener.exited(exit_code);
            }
        };
        let name = server.spec().name().to_owned();
        let started = spawn_thread(format!("lsp-waiter-{id}"), waiter)
            .and_then(|()| {
                spawn_thread(format!("lsp-reader-{id}"), move || {
                    read_messages(stdout, listener.as_ref());
                    drop(drained_tx);
                })
            })
            .and_then(|()| {
                spawn_thread(format!("lsp-writer-{id}"), move || {
                    write_messages(stdin, queued);
                })
            })
            .and_then(|()| {
                spawn_thread(format!("lsp-stderr-{id}"), move || {
                    log_stderr(stderr, &name);
                })
            });
        if let Err(error) = started {
            // The started threads end with it: its output closes, its input is dropped.
            abandon(&group);
            return Err(error);
        }

        self.servers.lock_unpoisoned().insert(
            id,
            RunningServer {
                input: Some(input),
                group: group.clone(),
                exit,
            },
        );
        if registered_tx.send(()).is_err() {
            self.servers.lock_unpoisoned().remove(&id);
            abandon(&group);
            return Err(LanguageError::Process(
                "the language server waiter stopped".to_owned(),
            ));
        }
        Ok(())
    }

    fn send(&self, id: LanguageServerId, message: &str) -> Result<(), LanguageError> {
        let servers = self.servers.lock_unpoisoned();
        let server = servers
            .get(&id)
            .ok_or_else(|| LanguageError::NotRunning(id.to_string()))?;
        server
            .input
            .as_ref()
            .ok_or_else(|| LanguageError::NotRunning(id.to_string()))?
            .send(json_rpc_framing::encode(message))
            .map_err(|_| LanguageError::NotRunning(id.to_string()))
    }

    fn stop(&self, id: LanguageServerId) {
        let Some(server) = self.close_input(id) else {
            return;
        };
        let group = server.group.clone();
        if let Err(error) = spawn_thread(format!("lsp-stopper-{id}"), move || {
            end(vec![server], Self::GRACE);
        }) {
            tracing::warn!(%error, "killing the language server at once");
            kill_group(&group);
        }
    }

    fn stop_all(&self) -> usize {
        // Those already being stopped too: their stopper's grace may outlast the app.
        let servers: Vec<EndingServer> = self
            .servers
            .lock_unpoisoned()
            .drain()
            .map(|(_, server)| server.ending())
            .collect();
        let count = servers.len();
        end(servers, Self::GRACE);
        count
    }
}

impl RunningServer {
    /// Closes its input: its writer finishes the queue, then closes stdin (the server exits
    /// after `exit` or at end of input).
    fn ending(self) -> EndingServer {
        let Self { input, group, exit } = self;
        drop(input);
        EndingServer { exit, group }
    }
}

/// Kills the groups of the servers (input closed) still running after `grace`, then waits
/// (bounded) until they are gone.
fn end(servers: Vec<EndingServer>, grace: Duration) {
    let deadline = Instant::now() + grace;
    let running: Vec<&EndingServer> = servers
        .iter()
        .filter(|server| !server.exit.wait_until(deadline))
        .collect();
    for server in &running {
        kill_group(&server.group);
    }
    let deadline = Instant::now() + grace;
    for server in running {
        server.exit.wait_until(deadline);
    }
}

/// `SIGKILL` to the group, unless the waiter already took it out to reap it. The read lock
/// keeps the waiter from reaping the leader meanwhile.
fn kill_group(slot: &GroupSlot) {
    if let Some(child) = read(slot).as_ref() {
        child.kill_group();
    }
}

/// Waits for the server to exit, kills the helpers it left behind, then reaps it. Returns its
/// exit code (`None`: killed by a signal).
fn wait_and_end_group(slot: &GroupSlot) -> Option<i32> {
    let leader_exited = read(slot)
        .as_ref()
        .is_some_and(ProcessGroupChild::wait_for_leader_exit);
    // Taken out: once reaped its pid may be reused, so nobody may signal the group any more.
    let mut child = write(slot).take()?;
    if leader_exited {
        child.kill_group();
    }
    match child.reap() {
        Ok(status) => status.code(),
        Err(error) => {
            tracing::warn!(%error, "cannot wait for a language server");
            None
        }
    }
}

/// A server no waiter will look after: dropping its child kills its group and reaps it.
fn abandon(slot: &GroupSlot) {
    let child = write(slot).take();
    drop(child);
}

fn read_messages(stdout: impl Read, listener: &dyn LanguageServerListener) {
    let mut reader = BufReader::new(stdout);
    loop {
        match json_rpc_framing::read_message(&mut reader) {
            Ok(Some(message)) => listener.received(message),
            Ok(None) => return,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                tracing::warn!(%error, "malformed message from a language server; ignoring the rest of its output");
                // Keep reading so the server never blocks on a full pipe.
                io::copy(&mut reader, &mut io::sink()).ok();
                return;
            }
            Err(error) => {
                tracing::debug!(%error, "language server output closed");
                return;
            }
        }
    }
}

fn write_messages(mut stdin: ChildStdin, queued: Receiver<Vec<u8>>) {
    for frame in queued {
        if let Err(error) = stdin.write_all(&frame).and_then(|()| stdin.flush()) {
            tracing::debug!(%error, "language server input closed");
            return;
        }
    }
}

fn log_stderr(stderr: impl Read, server: &str) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                let text = String::from_utf8_lossy(&line);
                let text: String = text
                    .trim_end()
                    .chars()
                    .take(StdioLanguageServerLauncher::MAX_LOG_LINE)
                    .collect();
                tracing::debug!(server, "{text}");
            }
        }
    }
}

/// Set once when the server's process has exited.
#[derive(Default)]
struct ExitSignal {
    exited: Mutex<bool>,
    changed: Condvar,
}

impl ExitSignal {
    fn set(&self) {
        *self.exited.lock_unpoisoned() = true;
        self.changed.notify_all();
    }

    /// Whether it exited before `deadline`.
    fn wait_until(&self, deadline: Instant) -> bool {
        let mut exited = self.exited.lock_unpoisoned();
        while !*exited {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            exited = self
                .changed
                .wait_timeout(exited, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        true
    }
}

fn spawn_thread(name: String, body: impl FnOnce() + Send + 'static) -> Result<(), LanguageError> {
    thread::Builder::new()
        .name(name)
        .spawn(body)
        .map(drop)
        .map_err(|error| {
            LanguageError::Process(format!("cannot start a language server thread: {error}"))
        })
}

fn read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

fn write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(PoisonError::into_inner)
}
