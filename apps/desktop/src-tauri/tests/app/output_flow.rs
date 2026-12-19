//! Processes that print faster than the page reads, through the app's own commands, channels and
//! acknowledgements on Tauri's mock runtime: what is unread stays bounded, also with several at
//! once, and a page that goes away holds nobody back.
//!
//! The page is a thread that gets what Tauri would queue for the webview (`channel_interceptor`)
//! and acknowledges as the UI does. Memory is measured in a child process with little address
//! space and a deadline: growing without an end fails that child and never the machine.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on an unexpected body"
)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use test_support::unix::symlink;

use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use serde_json::{Value, json};
use sessions::wiring::SessionHandlers;
use shared::{FixedProcessEnvironment, OutputFlow, OutputFlows, SystemClock};
use tack_ide_lib::bindings::specta_builder;
use tack_ide_lib::webview_reload::{close_output_flows, release_page_resources};
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponseBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;
use terminals::{CountTerminalOutputQuery, UNREAD_OUTPUT_LIMIT};
use test_support::{
    ScratchDir, TIMEOUT, eventually, eventually_progressing, open_migrated_database, scratch_dir,
};

use crate::terminal_commands::terminal_handlers;

const MIB: usize = 1024 * 1024;
/// The most a terminal's reader takes in at once.
const CHUNK: usize = 16 * 1024;

/// What one channel brought and how much of it the page took.
#[derive(Default)]
struct Arrived {
    bytes: usize,
    messages: u32,
    /// Its last bytes (all of them when `kept_whole`).
    text: Vec<u8>,
    taken: u32,
    bytes_at_taken: usize,
    /// The messages not read yet, whole: Tauri's queue holds them until the page gets to them.
    queued: Vec<Vec<u8>>,
}

/// What the channels carried to the page, by channel id.
#[derive(Clone, Default)]
struct Inbox {
    channels: Arc<Mutex<HashMap<u32, Arrived>>>,
    kept_whole: Arc<Mutex<HashSet<u32>>>,
}

impl Inbox {
    fn receive(&self, channel: u32, body: &InvokeResponseBody) {
        let InvokeResponseBody::Raw(bytes) = body else {
            panic!("a terminal's output travels as raw bytes");
        };
        let whole = self.kept_whole.lock().expect("lock").contains(&channel);
        let mut channels = self.channels.lock().expect("lock");
        let arrived = channels.entry(channel).or_default();
        arrived.bytes += bytes.len();
        arrived.messages += 1;
        arrived.queued.push(bytes.clone());
        arrived.text.extend_from_slice(bytes);
        if !whole && arrived.text.len() > 4096 {
            arrived.text.drain(..arrived.text.len() - 4096);
        }
    }

    fn bytes(&self, channel: u32) -> usize {
        let channels = self.channels.lock().expect("lock");
        channels.get(&channel).map_or(0, |arrived| arrived.bytes)
    }

    fn text(&self, channel: u32) -> String {
        let channels = self.channels.lock().expect("lock");
        let text = channels
            .get(&channel)
            .map(|arrived| arrived.text.as_slice());
        String::from_utf8_lossy(text.unwrap_or_default()).into_owned()
    }

    /// How far the page is with `channel`, for a failure: a process that waits although
    /// everything was taken is a lost wake-up.
    fn unread(&self, channel: u32) -> String {
        let channels = self.channels.lock().expect("lock");
        channels.get(&channel).map_or_else(
            || "no message arrived".to_owned(),
            |arrived| format!("{} of {} messages taken", arrived.taken, arrived.messages),
        )
    }
}

/// The app with a page, its terminals running `/bin/sh` and its sessions a flooding `claude`.
struct App {
    window: WebviewWindow<MockRuntime>,
    inbox: Inbox,
    root: ScratchDir,
}

impl Drop for App {
    fn drop(&mut self) {
        self.window.state::<TerminalHandlers>().shutdown();
    }
}

impl App {
    fn start() -> Self {
        let root = scratch_dir();
        let bin = root.folder("bin");
        root.folder("project");
        symlink(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flooding_claude.sh"),
            bin.join("claude"),
        )
        .expect("fake claude");
        let database = open_migrated_database(root.path());
        let clock = Arc::new(SystemClock);
        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let providers = ProviderHandlers::new(
            Arc::new(FixedProcessEnvironment::new(vec![(
                "PATH".to_owned(),
                bin.display().to_string(),
            )])),
            None,
            None,
        );
        let terminals = terminal_handlers();
        let sessions = SessionHandlers::new(
            database.pool().clone(),
            &projects,
            &providers,
            &terminals,
            &settings::wiring::SettingsHandlers::in_memory(),
            clock,
        );
        let inbox = Inbox::default();
        let page = inbox.clone();
        let app = mock_builder()
            .manage(OutputFlows::default())
            .manage(projects)
            .manage(terminals)
            .manage(sessions)
            .channel_interceptor(move |_, callback, _, body| {
                page.receive(callback.0, body);
                true
            })
            .invoke_handler(specta_builder::<MockRuntime>().invoke_handler())
            .build(mock_context(noop_assets()))
            .expect("mock app builds");
        let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .build()
            .expect("mock webview builds");
        Self {
            window,
            inbox,
            root,
        }
    }

    fn invoke(&self, command: &str, args: Value) -> Value {
        get_ipc_response(
            &self.window,
            InvokeRequest {
                cmd: command.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "tauri://localhost".parse().expect("valid url"),
                body: InvokeBody::Json(args),
                headers: tauri::http::HeaderMap::default(),
                invoke_key: INVOKE_KEY.to_owned(),
            },
        )
        .map(|body| body.deserialize().expect("json reply"))
        .expect("accepted")
    }

    /// A terminal whose output goes to `channel` and which runs `line`; its id.
    fn terminal(&self, channel: u32, line: &str) -> String {
        let view = self.invoke(
            "spawn_terminal",
            json!({
                "command": {
                    "sessionId": "01890a5d-ac96-774b-bcce-b302099a8057",
                    "cwd": self.root.path().display().to_string(),
                    "cols": 80,
                    "rows": 24
                },
                "onOutput": format!("__CHANNEL__:{channel}")
            }),
        );
        let id = view["id"].as_str().expect("terminal id").to_owned();
        self.invoke(
            "write_terminal",
            json!({ "command": { "terminalId": id, "data": format!("{line}\r") } }),
        );
        id
    }

    /// The page takes what arrived on `channel`, if it is enough to say so.
    fn read(&self, channel: u32) {
        let taken = {
            let mut channels = self.inbox.channels.lock().expect("lock");
            let arrived = channels.entry(channel).or_default();
            arrived.queued.clear();
            let due = arrived.messages - arrived.taken >= OutputFlow::TAKE_EVERY_MESSAGES
                || arrived.bytes - arrived.bytes_at_taken >= OutputFlow::TAKE_EVERY_BYTES;
            if !due {
                return;
            }
            (arrived.taken, arrived.bytes_at_taken) = (arrived.messages, arrived.bytes);
            arrived.taken
        };
        self.invoke(
            "acknowledge_output",
            json!({ "command": { "channelId": channel, "taken": taken } }),
        );
    }

    /// Reads `channel` until its output ends with `text` (no prompt comes after it), however
    /// long that takes while something arrives.
    fn read_until(&self, channel: u32, text: &str) {
        self.read_until_with(channel, text, || self.read(channel));
    }

    /// `read_until`, each round of reading being `read`.
    fn read_until_with(&self, channel: u32, text: &str, mut read: impl FnMut()) {
        let ended = eventually_progressing(
            || {
                read();
                self.inbox.bytes(channel)
            },
            || {
                let ended = self.inbox.text(channel).trim_end().ends_with(text);
                ended.then_some(())
            },
        );
        if let Err(why) = ended {
            let output = self.inbox.text(channel);
            let end = output.char_indices().rev().nth(79).map_or(0, |(at, _)| at);
            panic!(
                "no {text:?} in channel {channel}, bytes {why}; {}; it ends with {:?}",
                self.inbox.unread(channel),
                &output[end..]
            );
        }
    }

    /// Waits until `channel` is full: its process waits for the page.
    fn wait_until_full(&self, channel: u32) {
        let full = eventually(TIMEOUT, || {
            let channels = self.inbox.channels.lock().expect("lock");
            channels.get(&channel).is_some_and(|arrived| {
                let messages = usize::try_from(arrived.messages + 1).expect("few");
                arrived.bytes + messages * OutputFlow::MESSAGE_OVERHEAD >= UNREAD_OUTPUT_LIMIT
            })
        });
        assert!(full, "{} bytes arrived", self.inbox.bytes(channel));
    }

    fn has_ended(&self, terminal_id: &str) -> bool {
        let query = CountTerminalOutputQuery {
            terminal_id: terminal_id.to_owned(),
        };
        let terminals = self.window.state::<TerminalHandlers>();
        terminals.count_terminal_output.handle(query).is_err()
    }
}

/// Checks that `text` is the lines `first` to `last`, none missing nor moved.
fn assert_numbered(text: &str, first: u32, last: u32) {
    let mut expected = first..=last;
    for line in text.lines() {
        // A macOS PTY whose output is full may write a line's `\r` twice.
        let line = line.trim_end_matches('\r');
        assert_eq!(line.parse().ok(), expected.next(), "a line lost or moved");
    }
    assert_eq!(expected.next(), None, "the end is missing");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_page_that_reads_gets_a_flood_whole_and_in_order() {
    let app = App::start();
    app.inbox.kept_whole.lock().expect("lock").insert(7);
    app.terminal(
        7,
        "stty -echo; echo rea''dy; seq 1 900000; echo do''ne; read end",
    );

    app.read_until(7, "done");

    let text = app.inbox.text(7);
    let (_, lines) = text.split_once("ready\r\n").expect("the flood's start");
    let (lines, _) = lines.split_once("done").expect("the flood's end");
    assert_numbered(lines, 1, 900_000);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn several_floods_nobody_reads_hold_no_more_than_their_limits_while_one_is_read() {
    let app = App::start();
    for channel in 1..=6 {
        app.terminal(channel, "yes flood");
    }
    for channel in 1..=6 {
        app.wait_until_full(channel);
    }

    app.terminal(7, "yes read | head -c 8388608; echo do''ne; read end");
    app.read_until(7, "done");

    for channel in 1..=6 {
        let unread = app.inbox.bytes(channel);
        assert!(unread <= UNREAD_OUTPUT_LIMIT + CHUNK, "{unread} unread");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn killing_a_terminal_the_page_never_read_ends_it() {
    let app = App::start();
    let id = app.terminal(1, "yes flood");
    app.wait_until_full(1);

    app.invoke("kill_terminal", json!({ "command": { "terminalId": id } }));

    assert!(eventually(TIMEOUT, || app.has_ended(&id)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_page_that_goes_away_holds_no_terminal_back() {
    let app = App::start();
    let reloaded = app.terminal(1, "yes flood | head -c 4194304; exit");
    app.wait_until_full(1);

    release_page_resources(app.window.app_handle());

    assert!(eventually(TIMEOUT, || app.has_ended(&reloaded)));

    // Its window closed for good, with another one still open.
    let closed = app.terminal(2, "yes flood | head -c 4194304; exit");
    app.wait_until_full(2);

    close_output_flows(app.window.app_handle());

    assert!(eventually(TIMEOUT, || app.has_ended(&closed)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_reloaded_page_gets_the_output_of_a_session_that_waited_for_the_one_before() {
    let app = App::start();
    let project = app.invoke(
        "open_project",
        json!({ "command": { "path": app.root.path().join("project").display().to_string() } }),
    );
    let session = app.invoke(
        "create_session",
        json!({
            "command": {
                "projectId": project["id"], "provider": "claude", "name": null,
                "cols": 80, "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    );
    assert_eq!(session["status"], json!({ "state": "running" }));
    app.wait_until_full(1);

    release_page_resources(app.window.app_handle());
    app.inbox.kept_whole.lock().expect("lock").insert(2);
    app.invoke(
        "attach_session_output",
        json!({ "command": { "sessionId": session["id"] }, "onOutput": "__CHANNEL__:2" }),
    );
    app.read_until(2, "flood ends");

    let text = app.inbox.text(2);
    let (lines, _) = text.split_once("flood ends").expect("the end");
    // Its recent output may start in the middle of a line.
    let (_, lines) = lines.split_once('\n').expect("lines");
    let first = lines.lines().next().and_then(|line| line.parse().ok());
    assert_numbered(lines, first.expect("a number"), 2_000_000);
    let before = app.inbox.bytes(1);
    assert!(before <= UNREAD_OUTPUT_LIMIT + CHUNK, "{before} unread");
}

// --- Memory ---

/// The address space the child gets, in KiB (1 GiB): what four floods fill in seconds when
/// nothing holds them back.
const CHILD_ADDRESS_SPACE: &str = "1048576";
/// How long the child may take, its start included: more than it waits itself, so it is the one
/// that says what went wrong.
const DEADLINE: Duration = Duration::from_secs(90);
/// The most the app may grow by with four terminals nobody reads: their limits and what it
/// costs to run them.
const GROWTH: usize = 48 * MIB;

/// This process's resident memory, in bytes.
fn resident() -> usize {
    let status = fs::read_to_string("/proc/self/status").expect("status");
    let line = status.lines().find_map(|line| line.strip_prefix("VmRSS:"));
    let kib = line.and_then(|line| line.split_whitespace().next()?.parse::<usize>().ok());
    kib.expect("VmRSS") * 1024
}

#[test]
#[ignore = "run by the other tests, in a child process with little address space"]
fn flooding_child() {
    let app = App::start();
    let before = resident();
    for channel in 1..=4 {
        app.terminal(
            channel,
            "yes 'a line nobody reads, over and over and over again'",
        );
    }
    for channel in 1..=4 {
        app.wait_until_full(channel);
    }

    // The time this one takes is the time the others would have to fill the address space.
    app.terminal(
        7,
        "yes 'a line the page reads' | head -c 104857600; echo do''ne; read end",
    );
    let mut most = 0;
    app.read_until_with(7, "done", || {
        for _ in 0..200 {
            app.read(7);
        }
        most = most.max(resident());
    });

    let growth = most.saturating_sub(before);
    assert!(growth < GROWTH, "grew {} MiB", growth / MIB);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bounds memory with ulimit -v, Linux only"
)]
#[test]
fn memory_stays_bounded_while_four_terminals_flood_a_page_that_does_not_read_them() {
    let output = scratch_dir();
    let log = output.path().join("output");
    fs::write(&log, "").expect("log");
    let to = || Stdio::from(fs::File::options().append(true).open(&log).expect("log"));
    let mut child = Command::new("sh")
        .args(["-c", "ulimit -v \"$0\" && exec \"$@\"", CHILD_ADDRESS_SPACE])
        .arg(std::env::current_exe().expect("test binary"))
        .args([
            "output_flow::flooding_child",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        // Each thread and arena reserves address space, and there are as many as processors.
        .env("TOKIO_WORKER_THREADS", "2")
        .env("MALLOC_ARENA_MAX", "2")
        .stdout(to())
        .stderr(to())
        .spawn()
        .expect("child test");
    let finished = eventually(DEADLINE, || {
        child.try_wait().expect("child status").is_some()
    });
    if !finished {
        child.kill().expect("child killed");
    }
    let status = child.wait().expect("child status");
    let shown = fs::read_to_string(&log).expect("child output");
    assert!(finished, "the child never finished:\n{shown}");
    assert!(status.success(), "the child failed:\n{shown}");
    assert!(
        shown.contains("1 passed"),
        "the child did not run:\n{shown}"
    );
}
