use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use language::wiring::{LanguageConfig, LanguageHandlers, UnusedServerCheck};
use language::{
    CloseLanguageDocumentCommand, ConnectLanguageServerCommand, LanguageClient, LanguageId,
    LanguageServerCatalog, LanguageServerLimits, LanguageServerSpec, OpenLanguageDocumentCommand,
    SendToLanguageServerCommand, StopAllLanguageServersCommand,
};
use serde_json::{Value, json};
use shared::{FixedProcessEnvironment, SystemClock};
use test_support::{
    ScratchDir, TIMEOUT, eventually, eventually_some, process_is_gone, scratch_dir,
    trusting_everything,
};

/// The fake language server: `test_support`'s fake program in its `lsp` role, alone in its
/// folder ([`fake_server_dir`]).
const PROGRAM: &str = "tack-fake";

/// The folder of the fake language server, as a search path.
pub fn fake_server_dir() -> PathBuf {
    test_support::fake_program_playing("lsp")
        .parent()
        .expect("its folder")
        .to_path_buf()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Received {
    Message(Value),
    Exited(Option<i32>),
}

/// The editor's end: everything the server sent, parsed.
#[derive(Default)]
pub struct Client {
    received: Mutex<Vec<Received>>,
}

impl Client {
    pub fn received(&self) -> Vec<Received> {
        self.received.lock().expect("lock").clone()
    }

    pub fn messages(&self) -> Vec<Value> {
        self.received()
            .into_iter()
            .filter_map(|received| match received {
                Received::Message(message) => Some(message),
                Received::Exited(_) => None,
            })
            .collect()
    }

    /// Waits until a received message satisfies `found`.
    pub fn wait_for(&self, what: &str, found: impl Fn(&Value) -> bool) -> Value {
        wait_until(what, || {
            self.messages().into_iter().find(|message| found(message))
        })
    }

    /// Waits for the answer to request `id`.
    pub fn response(&self, id: Value) -> Value {
        self.wait_for(&format!("the response to {id}"), |message| {
            message.get("id") == Some(&id) && message.get("method").is_none()
        })
    }

    pub fn exit(&self) -> Option<i32> {
        wait_until("the server's exit", || {
            self.received()
                .into_iter()
                .find_map(|received| match received {
                    Received::Exited(code) => Some(code),
                    Received::Message(_) => None,
                })
        })
    }
}

impl LanguageClient for Client {
    fn message(&self, message: String) {
        let parsed = serde_json::from_str(&message).expect("the server sent JSON");
        self.received
            .lock()
            .expect("lock")
            .push(Received::Message(parsed));
    }

    fn reply(&self, message: String) {
        self.message(message);
    }

    fn exited(&self, exit_code: Option<i32>) {
        self.received
            .lock()
            .expect("lock")
            .push(Received::Exited(exit_code));
    }
}

/// Handlers whose `fake` language runs the fake server (with `args`), plus a scratch root and
/// the server's method log.
///
/// Dropped (also when a test fails), it stops every server it started and waits until they and
/// their helpers are gone: a stubborn server still inside its stop grace would otherwise outlive
/// the test binary, orphaned.
pub struct Bridge {
    pub handlers: LanguageHandlers,
    pub root: PathBuf,
    pub log: PathBuf,
    /// The unused-server check, when started (`with_limits`); stopped on drop.
    check: Option<UnusedServerCheck>,
    /// Holds `root` (removed on drop).
    _scratch: ScratchDir,
}

impl Bridge {
    pub fn new(args: &[&str]) -> Self {
        Self::build(args, LanguageServerLimits::default(), None, None)
    }

    /// With `limits`, and the unused-server check started, every `check_every`.
    pub fn with_limits(args: &[&str], limits: LanguageServerLimits, check_every: Duration) -> Self {
        Self::build(args, limits, Some(check_every), None)
    }

    /// With `limits` and the unused-server check set to `check_every`, not started.
    pub fn without_unused_check(limits: LanguageServerLimits, check_every: Duration) -> Self {
        Self::build_unchecked(&[], limits, check_every, None)
    }

    /// Servers start from `environment` alone (as from the user's login shell), found on its
    /// `PATH`.
    pub fn with_environment(environment: Vec<(String, String)>) -> Self {
        Self::build(
            &[],
            LanguageServerLimits::default(),
            None,
            Some(environment),
        )
    }

    /// With the unused-server check started when `check_every` is given (none otherwise).
    fn build(
        args: &[&str],
        limits: LanguageServerLimits,
        check_every: Option<Duration>,
        environment: Option<Vec<(String, String)>>,
    ) -> Self {
        let Some(every) = check_every else {
            return Self::build_unchecked(args, limits, Duration::from_secs(3600), environment);
        };
        let mut bridge = Self::build_unchecked(args, limits, every, environment);
        bridge.check = Some(
            bridge
                .handlers
                .start_unused_server_check()
                .expect("the unused-server check starts"),
        );
        bridge
    }

    fn build_unchecked(
        args: &[&str],
        limits: LanguageServerLimits,
        check_every: Duration,
        environment: Option<Vec<(String, String)>>,
    ) -> Self {
        let scratch = scratch_dir();
        let root = scratch.path().to_path_buf();
        // The fake server logs the methods it receives to `methods.log` in its cwd (the root).
        let log = root.join("methods.log");
        let catalog = LanguageServerCatalog::empty().with_server(LanguageServerSpec::new(
            vec![LanguageId::new("fake").expect("id")],
            PROGRAM,
            args.iter().map(|arg| (*arg).to_owned()).collect(),
            "pip install fake-lsp",
        ));
        let config = LanguageConfig {
            catalog,
            limits,
            unused_check_every: check_every,
        };
        let handlers = match environment {
            Some(environment) => LanguageHandlers::with_process_environment(
                Arc::new(SystemClock),
                config,
                Arc::new(FixedProcessEnvironment::new(environment)),
                trusting_everything(),
            ),
            None => LanguageHandlers::with_search_path(
                Arc::new(SystemClock),
                config,
                fake_server_dir(),
                trusting_everything(),
            ),
        };
        Self {
            handlers,
            root,
            log,
            check: None,
            _scratch: scratch,
        }
    }

    /// The absolute path of `name` in the root.
    pub fn document(&self, name: &str) -> String {
        self.root.join(name).display().to_string()
    }

    /// Opens document `name` of `language`; returns the reply as JSON.
    pub fn open(&self, language: &str, name: &str) -> Value {
        let view = self
            .handlers
            .open_language_document
            .handle(OpenLanguageDocumentCommand {
                root: self.root.display().to_string(),
                language_id: language.to_owned(),
                path: self.document(name),
            })
            .expect("opened");
        serde_json::to_value(view).expect("json")
    }

    pub fn close(&self, server_id: &str, name: &str) {
        self.handlers
            .close_language_document
            .handle(CloseLanguageDocumentCommand {
                server_id: server_id.to_owned(),
                path: self.document(name),
            })
            .expect("closed");
    }

    /// Connects a new client to `server_id`.
    pub fn connect(&self, server_id: &str) -> Arc<Client> {
        let client = Arc::new(Client::default());
        self.handlers
            .connect_language_server
            .handle(
                ConnectLanguageServerCommand {
                    server_id: server_id.to_owned(),
                },
                client.clone(),
            )
            .expect("connected");
        client
    }

    /// Opens `main.fake` on the fake server and connects a client; returns the id and client.
    pub fn start(&self) -> (String, Arc<Client>) {
        let view = self.open("fake", "main.fake");
        assert_eq!(view["status"], "ready", "{view}");
        let id = view["server"]["id"].as_str().expect("id").to_owned();
        let client = self.connect(&id);
        (id, client)
    }

    pub fn send(&self, server_id: &str, message: &Value) {
        self.handlers
            .send_to_language_server
            .handle(SendToLanguageServerCommand {
                server_id: server_id.to_owned(),
                message: message.to_string(),
            })
            .expect("sent");
    }

    /// Sends request `id` with `method` and waits for its answer.
    pub fn request(&self, server_id: &str, client: &Client, id: i64, method: &str) -> Value {
        self.send(
            server_id,
            &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": {} }),
        );
        client.response(json!(id))
    }

    /// The server's pid (`test/info`).
    pub fn server_pid(&self, server_id: &str, client: &Client) -> u32 {
        let info = self.request(server_id, client, 900, "test/info");
        pid_of(&info)
    }

    /// The methods the server received, in order.
    pub fn methods(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.handlers
            .stop_all_language_servers
            .handle(StopAllLanguageServersCommand);
    }
}

pub fn pid_of(response: &Value) -> u32 {
    let pid = response["result"]["pid"].as_u64().expect("pid");
    u32::try_from(pid).expect("pid fits")
}

/// Waits for `found` to return a value; fails the test naming `what` past `TIMEOUT`.
pub fn wait_until<T>(what: &str, found: impl FnMut() -> Option<T>) -> T {
    eventually_some(TIMEOUT, found).unwrap_or_else(|| panic!("timed out waiting for {what}"))
}

/// Whether `pid` is a live process (not gone, not a zombie waiting to be reaped).
pub fn is_alive(pid: u32) -> bool {
    !process_is_gone(pid)
}

/// Waits (bounded) until `pid` is gone: a `SIGKILL` is delivered shortly after it is sent.
pub fn is_gone_soon(pid: u32) -> bool {
    eventually(TIMEOUT, || process_is_gone(pid))
}
