use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use language::wiring::{LanguageConfig, LanguageHandlers, LanguagePorts};
use language::{
    CloseLanguageDocumentCommand, ConnectLanguageServerCommand, LanguageClient, LanguageError,
    LanguageServer, LanguageServerCatalog, LanguageServerId, LanguageServerLauncher,
    LanguageServerLimits, LanguageServerListener, LanguageServerLocator, ListLanguageServersQuery,
    OpenLanguageDocumentCommand, StopUnusedLanguageServersCommand,
};
use serde_json::Value;
use shared::FixedClock;
use test_support::{FakeTrustedRoots, TIMEOUT, abs, fixed_clock, trusting_everything};

// Unix spellings: the fixture's methods and `open_command` make them this system's (`abs`).
pub const ROOT: &str = "/work/repo";
pub const OTHER_ROOT: &str = "/work/other";
pub const MAIN_RS: &str = "/work/repo/src/main.rs";
pub const LIB_RS: &str = "/work/repo/src/lib.rs";
pub const GRACE: Duration = Duration::from_secs(30);
pub const SHUTDOWN: &str = r#"{"jsonrpc":"2.0","id":"tack-shutdown","method":"shutdown"}"#;
pub const EXIT: &str = r#"{"jsonrpc":"2.0","method":"exit"}"#;

/// Programs "installed" at `/usr/bin/<program>`; looking one up can be held (a slow login
/// shell).
#[derive(Default)]
pub struct FakeLocator {
    installed: Mutex<HashMap<String, PathBuf>>,
    held: Mutex<HashMap<String, Arc<Gate>>>,
}

impl FakeLocator {
    pub fn install(&self, program: &str) {
        self.installed.lock().expect("lock").insert(
            program.to_owned(),
            test_support::abs_path(&format!("/usr/bin/{program}")),
        );
    }

    /// Looking `program` up waits until the returned gate opens (or is dropped).
    pub fn hold(&self, program: &str) -> HeldLocate {
        let gate = Arc::new(Gate::default());
        self.held
            .lock()
            .expect("lock")
            .insert(program.to_owned(), gate.clone());
        HeldLocate(gate)
    }
}

impl LanguageServerLocator for FakeLocator {
    fn locate(&self, program: &str) -> Option<PathBuf> {
        let gate = self.held.lock().expect("lock").get(program).cloned();
        if let Some(gate) = gate {
            gate.pass();
        }
        self.installed.lock().expect("lock").get(program).cloned()
    }
}

#[derive(Default)]
struct GateState {
    entered: usize,
    open: bool,
}

/// Lets callers through only once opened; counts who came.
#[derive(Default)]
pub struct Gate {
    state: Mutex<GateState>,
    changed: Condvar,
}

impl Gate {
    /// Never poisoned: a test failing while it holds the state must still open the gate when its
    /// `HeldLocate` drops, or the panic in that drop aborts the whole test program.
    fn state(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pass(&self) {
        let mut state = self.state();
        state.entered += 1;
        self.changed.notify_all();
        while !state.open {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn open(&self) {
        self.state().open = true;
        self.changed.notify_all();
    }
}

/// A held `locate`; opens when dropped, so a failing test never leaves a thread stuck on it.
pub struct HeldLocate(Arc<Gate>);

impl HeldLocate {
    /// Waits until `count` lookups reached the gate.
    pub fn wait_entered(&self, count: usize) {
        let deadline = Instant::now() + TIMEOUT;
        let mut state = self.0.state();
        while state.entered < count {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                drop(state);
                panic!("the locator was not asked {count} times");
            }
            state = self
                .0
                .changed
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// How many lookups reached the gate.
    pub fn entered(&self) -> usize {
        self.0.state().entered
    }

    pub fn release(&self) {
        self.0.open();
    }
}

impl Drop for HeldLocate {
    fn drop(&mut self) {
        self.release();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherCall {
    Send(LanguageServerId, String),
    Stop(LanguageServerId),
    StopAll,
}

/// Records every call; `start` keeps the server and its listener so tests can play the server.
#[derive(Default)]
pub struct FakeLauncher {
    pub started: Mutex<Vec<(LanguageServer, Arc<dyn LanguageServerListener>)>>,
    pub calls: Mutex<Vec<LauncherCall>>,
    pub fail_start: Mutex<Option<LanguageError>>,
    /// The started server's process ends before `start` returns (as a server that crashes at
    /// once can, from the real launcher's waiter thread).
    pub exit_on_start: AtomicBool,
}

impl FakeLauncher {
    pub fn calls(&self) -> Vec<LauncherCall> {
        self.calls.lock().expect("lock").clone()
    }

    pub fn started_servers(&self) -> Vec<LanguageServer> {
        let started = self.started.lock().expect("lock");
        started.iter().map(|(server, _)| server.clone()).collect()
    }

    /// Messages sent to `id`, in order.
    pub fn sent_to(&self, id: LanguageServerId) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                LauncherCall::Send(to, message) if to == id => Some(message),
                _ => None,
            })
            .collect()
    }

    fn listener(&self, index: usize) -> Arc<dyn LanguageServerListener> {
        self.started.lock().expect("lock")[index].1.clone()
    }

    /// The `index`-th started server sends `message` to the editor.
    pub fn server_says(&self, index: usize, message: &str) {
        self.listener(index).received(message.to_owned());
    }

    /// The `index`-th started server's process ends, as the real launcher reports it.
    pub fn server_exits(&self, index: usize, code: Option<i32>) {
        self.listener(index).exited(code);
    }

    fn record(&self, call: LauncherCall) {
        self.calls.lock().expect("lock").push(call);
    }
}

impl LanguageServerLauncher for FakeLauncher {
    fn start(
        &self,
        server: &LanguageServer,
        listener: Arc<dyn LanguageServerListener>,
    ) -> Result<(), LanguageError> {
        let planned = self.fail_start.lock().expect("lock").take();
        if let Some(error) = planned {
            return Err(error);
        }
        self.started
            .lock()
            .expect("lock")
            .push((server.clone(), listener.clone()));
        if self.exit_on_start.load(Ordering::SeqCst) {
            listener.exited(Some(1));
        }
        Ok(())
    }

    fn send(&self, id: LanguageServerId, message: &str) -> Result<(), LanguageError> {
        self.record(LauncherCall::Send(id, message.to_owned()));
        Ok(())
    }

    fn stop(&self, id: LanguageServerId) {
        self.record(LauncherCall::Stop(id));
    }

    fn stop_all(&self) -> usize {
        self.record(LauncherCall::StopAll);
        self.started.lock().expect("lock").len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientEvent {
    Message(String),
    Exited(Option<i32>),
}

/// The editor's end of a server connection.
#[derive(Default)]
pub struct FakeClient {
    events: Mutex<Vec<ClientEvent>>,
}

impl FakeClient {
    pub fn events(&self) -> Vec<ClientEvent> {
        self.events.lock().expect("lock").clone()
    }
}

impl LanguageClient for FakeClient {
    fn message(&self, message: String) {
        self.events
            .lock()
            .expect("lock")
            .push(ClientEvent::Message(message));
    }

    fn reply(&self, message: String) {
        self.message(message);
    }

    fn exited(&self, exit_code: Option<i32>) {
        self.events
            .lock()
            .expect("lock")
            .push(ClientEvent::Exited(exit_code));
    }
}

pub struct Fixture {
    pub handlers: LanguageHandlers,
    pub locator: Arc<FakeLocator>,
    pub launcher: Arc<FakeLauncher>,
    pub clock: Arc<FixedClock>,
    /// Everything is trusted until a test revokes it (`revoke("/")`).
    pub trusted: Arc<FakeTrustedRoots>,
}

impl Fixture {
    /// Opens `path` (a `language` document under `root`, Unix spellings); returns the reply as
    /// JSON.
    pub fn open(&self, root: &str, language: &str, path: &str) -> Value {
        let view = self
            .handlers
            .open_language_document
            .handle(open_command(root, language, path))
            .expect("opened");
        serde_json::to_value(view).expect("json")
    }

    /// Opens a document whose server must be ready; returns the server id.
    pub fn ready(&self, root: &str, language: &str, path: &str) -> LanguageServerId {
        let view = self.open(root, language, path);
        assert_eq!(view["status"], "ready", "{view}");
        server_id(&view)
    }

    /// Connects a new editor client to `id`.
    pub fn connect(&self, id: LanguageServerId) -> Arc<FakeClient> {
        let client = Arc::new(FakeClient::default());
        self.handlers
            .connect_language_server
            .handle(
                ConnectLanguageServerCommand {
                    server_id: id.to_string(),
                },
                client.clone(),
            )
            .expect("connected");
        client
    }

    pub fn close(&self, id: LanguageServerId, path: &str) {
        self.handlers
            .close_language_document
            .handle(CloseLanguageDocumentCommand {
                server_id: id.to_string(),
                path: abs(path),
            })
            .expect("closed");
    }

    /// Runs the periodic check once; returns how many servers it stopped.
    pub fn stop_unused(&self) -> usize {
        self.handlers
            .stop_unused_language_servers
            .handle(StopUnusedLanguageServersCommand)
    }

    /// Ids of the live servers, oldest first.
    pub fn live(&self) -> Vec<LanguageServerId> {
        self.handlers
            .list_language_servers
            .handle(ListLanguageServersQuery)
            .into_iter()
            .map(|view| LanguageServerId::parse(&view.id).expect("uuid"))
            .collect()
    }
}

pub fn fixture() -> Fixture {
    fixture_with(LanguageServerLimits::new(GRACE, 6))
}

pub fn fixture_with(limits: LanguageServerLimits) -> Fixture {
    let locator = Arc::new(FakeLocator::default());
    let launcher = Arc::new(FakeLauncher::default());
    let clock = fixed_clock(1_000_000);
    let trusted = trusting_everything();
    let handlers = LanguageHandlers::build(LanguagePorts {
        locator: locator.clone(),
        launcher: launcher.clone(),
        clock: clock.clone(),
        trusted_roots: trusted.clone(),
        config: LanguageConfig {
            catalog: LanguageServerCatalog::defaults(),
            limits,
            unused_check_every: Duration::from_secs(3600),
        },
    });
    Fixture {
        handlers,
        locator,
        launcher,
        clock,
        trusted,
    }
}

/// The command opening `path` under `root`, both made this system's paths (`abs`; a relative
/// one stays relative).
pub fn open_command(root: &str, language: &str, path: &str) -> OpenLanguageDocumentCommand {
    OpenLanguageDocumentCommand {
        root: abs(root),
        language_id: language.to_owned(),
        path: abs(path),
    }
}

pub fn server_id(view: &Value) -> LanguageServerId {
    let id = view["server"]["id"].as_str().expect("server id");
    LanguageServerId::parse(id).expect("uuid")
}

/// The calls that stop `id` politely.
pub fn stop_calls(id: LanguageServerId) -> Vec<LauncherCall> {
    vec![
        LauncherCall::Send(id, SHUTDOWN.to_owned()),
        LauncherCall::Send(id, EXIT.to_owned()),
        LauncherCall::Stop(id),
    ]
}
