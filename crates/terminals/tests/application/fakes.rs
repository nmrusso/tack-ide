use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use shared::{BroadcastEventBus, EventBus, EventSubscription, SessionId};
use terminals::wiring::{TerminalHandlers, TerminalPorts};
use terminals::{
    PtyExitListener, PtyHost, ShellPreference, StartTerminalCommand, Terminal, TerminalError,
    TerminalExited, TerminalId, TerminalLaunch, TerminalOutput, TerminalSize,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PtyCall {
    Write(TerminalId, Vec<u8>),
    Resize(TerminalId, u16, u16),
    Kill(TerminalId),
    KillAll,
}

/// Records every call; `spawn` keeps the terminal and its exit listener.
#[derive(Default)]
pub struct FakePtyHost {
    pub spawned: Mutex<Vec<(Terminal, Arc<dyn PtyExitListener>)>>,
    /// The output each spawned terminal writes to, in spawn order.
    pub outputs: Mutex<Vec<Arc<dyn TerminalOutput>>>,
    pub calls: Mutex<Vec<PtyCall>>,
    pub fail_spawn: Mutex<Option<TerminalError>>,
    /// The folder each spawned terminal's process works in, by spawn index.
    pub directories: Mutex<HashMap<usize, PathBuf>>,
    /// The pid each spawned terminal's process runs as, by spawn index.
    pub pids: Mutex<HashMap<usize, u32>>,
}

impl FakePtyHost {
    pub fn calls(&self) -> Vec<PtyCall> {
        self.calls.lock().expect("lock").clone()
    }

    pub fn spawned_terminals(&self) -> Vec<Terminal> {
        let spawned = self.spawned.lock().expect("lock");
        spawned
            .iter()
            .map(|(terminal, _)| terminal.clone())
            .collect()
    }

    /// Reports the exit of the `index`-th spawned terminal, as the real host's waiter does.
    pub fn exit(&self, index: usize, code: u32) {
        let (id, listener) = {
            let spawned = self.spawned.lock().expect("lock");
            let (terminal, listener) = &spawned[index];
            (terminal.id(), listener.clone())
        };
        listener.exited(id, code);
    }

    /// The `index`-th spawned terminal's process changes its folder to `dir`.
    pub fn move_to(&self, index: usize, dir: &str) {
        self.directories
            .lock()
            .expect("lock")
            .insert(index, PathBuf::from(dir));
    }

    /// The `index`-th spawned terminal's process runs as `pid`.
    pub fn run_as(&self, index: usize, pid: u32) {
        self.pids.lock().expect("lock").insert(index, pid);
    }

    /// The `index`-th spawned terminal prints `chunk`, as the real host's reader does.
    pub fn print(&self, index: usize, chunk: &[u8]) {
        let output = self.outputs.lock().expect("lock")[index].clone();
        output.send(chunk.to_vec());
    }

    fn record(&self, call: PtyCall) {
        self.calls.lock().expect("lock").push(call);
    }
}

impl PtyHost for FakePtyHost {
    fn spawn(
        &self,
        terminal: &Terminal,
        output: Arc<dyn TerminalOutput>,
        exits: Arc<dyn PtyExitListener>,
    ) -> Result<(), TerminalError> {
        let planned = self.fail_spawn.lock().expect("lock").take();
        if let Some(error) = planned {
            return Err(error);
        }
        self.outputs.lock().expect("lock").push(output);
        self.spawned
            .lock()
            .expect("lock")
            .push((terminal.clone(), exits));
        Ok(())
    }

    fn write(&self, terminal_id: TerminalId, bytes: Vec<u8>) -> Result<(), TerminalError> {
        self.record(PtyCall::Write(terminal_id, bytes));
        Ok(())
    }

    fn resize(&self, terminal_id: TerminalId, size: TerminalSize) -> Result<(), TerminalError> {
        self.record(PtyCall::Resize(terminal_id, size.cols(), size.rows()));
        Ok(())
    }

    fn kill(&self, terminal_id: TerminalId) -> Result<(), TerminalError> {
        self.record(PtyCall::Kill(terminal_id));
        Ok(())
    }

    fn current_directory(&self, terminal_id: TerminalId) -> Option<PathBuf> {
        let index = self
            .spawned
            .lock()
            .expect("lock")
            .iter()
            .position(|(terminal, _)| terminal.id() == terminal_id)?;
        self.directories.lock().expect("lock").get(&index).cloned()
    }

    fn process_id(&self, terminal_id: TerminalId) -> Option<u32> {
        let index = self
            .spawned
            .lock()
            .expect("lock")
            .iter()
            .position(|(terminal, _)| terminal.id() == terminal_id)?;
        self.pids.lock().expect("lock").get(&index).copied()
    }

    fn kill_all(&self) -> usize {
        self.record(PtyCall::KillAll);
        self.spawned.lock().expect("lock").len()
    }
}

/// Collects the output chunks.
#[derive(Default)]
pub struct RecordingOutput {
    pub chunks: Mutex<Vec<Vec<u8>>>,
}

impl TerminalOutput for RecordingOutput {
    fn send(&self, chunk: Vec<u8>) {
        self.chunks.lock().expect("lock").push(chunk);
    }
}

pub struct Fixture {
    pub host: Arc<FakePtyHost>,
    pub handlers: TerminalHandlers,
    pub exits: EventSubscription<TerminalExited>,
}

/// Settings → General's shell, changeable while the app runs (`None`: no shell chosen).
#[derive(Default)]
pub struct ChosenShell(pub Mutex<Option<String>>);

impl ChosenShell {
    pub fn of(shell: &str) -> Self {
        Self(Mutex::new(Some(shell.to_owned())))
    }

    pub fn choose(&self, shell: &str) {
        *self.0.lock().expect("lock") = Some(shell.to_owned());
    }
}

impl ShellPreference for ChosenShell {
    fn shell(&self) -> Option<String> {
        self.0.lock().expect("lock").clone()
    }
}

/// Terminals on a fake PTY host, no shell chosen in Settings.
pub fn fixture() -> Fixture {
    fixture_with_shell(Arc::new(ChosenShell::default()))
}

/// Terminals on a fake PTY host, plain terminals running the shell `shell` says.
pub fn fixture_with_shell(shell: Arc<dyn ShellPreference>) -> Fixture {
    let host = Arc::new(FakePtyHost::default());
    let bus = Arc::new(BroadcastEventBus::<TerminalExited>::default());
    let exits = bus.subscribe();
    let handlers = TerminalHandlers::build(TerminalPorts {
        pty_host: host.clone(),
        shell,
        exits: bus,
    });
    Fixture {
        host,
        handlers,
        exits,
    }
}

pub const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";

pub fn session_id() -> SessionId {
    SessionId::parse(SESSION_ID).expect("uuid")
}

pub fn start_command() -> StartTerminalCommand {
    StartTerminalCommand {
        session_id: session_id(),
        cwd: test_support::abs("/tmp"),
        cols: 80,
        rows: 24,
        launch: TerminalLaunch::DefaultShell,
    }
}

pub fn output() -> Arc<RecordingOutput> {
    Arc::new(RecordingOutput::default())
}

/// Spawns one terminal and returns its id as the UI holds it.
pub fn spawned(fixture: &Fixture) -> String {
    fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect("spawned")
        .id
}

/// `NotFound` for the terminal the UI calls `id`.
pub fn not_found(id: &str) -> TerminalError {
    TerminalError::NotFound(TerminalId::parse(id).expect("uuid"))
}

/// `NotRunning` for the terminal the UI calls `id`.
pub fn not_running(id: &str) -> TerminalError {
    TerminalError::NotRunning(TerminalId::parse(id).expect("uuid"))
}
