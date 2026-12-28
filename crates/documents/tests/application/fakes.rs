use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use documents::wiring::{DocumentHandlers, DocumentPorts, DocumentStore};
use documents::{
    DocumentDesktop, DocumentError, DocumentFiles, DocumentReader, DocumentSession,
    DocumentSessions, DocumentView, DocumentsChanged, FolderWatch, ListDocumentsQuery,
    RecordReportedDocumentsCommand,
};
use files::FileContentView;
use projects::ProjectId;
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse,
    CodexNotification, CodexNotifyEvent, ProviderActivity,
};
use serde_json::Value;
use sessions::SessionId;
use shared::{BroadcastEventBus, Clock, EventBus, EventSubscription, FixedClock};
use test_support::{TIMEOUT, abs, abs_path, drain, fixed_clock};

/// Where the session's CLI started.
pub const CWD: &str = "/work/app";

/// What is at a path.
#[derive(Clone)]
pub enum Node {
    File(Vec<u8>),
    /// The path of what it points at.
    Link(&'static str),
    /// A folder, a device or a pipe.
    Other,
}

/// A disk in memory, by Unix path. Every path asked about is recorded.
#[derive(Default)]
pub struct FakeFiles {
    nodes: Mutex<HashMap<PathBuf, Node>>,
    pub asked: Mutex<Vec<PathBuf>>,
    /// The files whose first bytes were read.
    pub heads: Mutex<Vec<PathBuf>>,
}

impl FakeFiles {
    pub fn put(&self, path: &str, node: Node) {
        self.nodes
            .lock()
            .expect("lock")
            .insert(abs_path(path), node);
    }

    pub fn file(&self, path: &str) {
        self.bytes(path, b"\x89PNG");
    }

    pub fn bytes(&self, path: &str, bytes: &[u8]) {
        self.put(path, Node::File(bytes.to_vec()));
    }

    pub fn remove(&self, path: &str) {
        self.nodes.lock().expect("lock").remove(&abs_path(path));
    }

    fn at(&self, path: &Path) -> Result<Node, DocumentError> {
        self.asked.lock().expect("lock").push(path.to_path_buf());
        self.nodes
            .lock()
            .expect("lock")
            .get(path)
            .cloned()
            .ok_or_else(|| DocumentError::NotFound(path.display().to_string()))
    }
}

/// `path` without `.` and `..`.
fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                plain.pop();
            }
            std::path::Component::CurDir => {}
            component => plain.push(component),
        }
    }
    plain
}

impl DocumentFiles for FakeFiles {
    fn home(&self) -> Option<PathBuf> {
        Some(abs_path("/home/ana"))
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf, DocumentError> {
        let path = plain(path);
        match self.at(&path)? {
            Node::File(_) => Ok(path),
            Node::Link(target) => self.resolve(&abs_path(target)),
            Node::Other => Err(DocumentError::NotAFile(path.display().to_string())),
        }
    }

    fn ensure_unmoved(&self, path: &Path) -> Result<(), DocumentError> {
        match self.at(path)? {
            Node::File(_) => Ok(()),
            Node::Link(_) | Node::Other => Err(DocumentError::NotAFile(path.display().to_string())),
        }
    }

    fn head(&self, path: &Path, _: u64) -> Result<Vec<u8>, DocumentError> {
        self.heads.lock().expect("lock").push(path.to_path_buf());
        match self.at(path)? {
            Node::File(bytes) => Ok(bytes),
            Node::Link(_) | Node::Other => Err(DocumentError::NotAFile(path.display().to_string())),
        }
    }
}

/// Answers every file as an image that says its path, but those the test gives another answer.
#[derive(Default)]
pub struct FakeReader {
    answers: Mutex<HashMap<PathBuf, Result<FileContentView, DocumentError>>>,
    pub asked: Mutex<Vec<PathBuf>>,
}

impl FakeReader {
    pub fn answer(&self, path: &str, answer: Result<FileContentView, DocumentError>) {
        self.answers
            .lock()
            .expect("lock")
            .insert(abs_path(path), answer);
    }
}

impl DocumentReader for FakeReader {
    fn read(&self, path: &Path) -> Result<FileContentView, DocumentError> {
        self.asked.lock().expect("lock").push(path.to_path_buf());
        let answer = self.answers.lock().expect("lock").get(path).cloned();
        answer.unwrap_or_else(|| {
            Ok(FileContentView::Image {
                data: path.display().to_string(),
            })
        })
    }
}

#[derive(Default)]
pub struct FakeDesktop {
    /// `open <path>` / `reveal <path>`.
    pub asked: Mutex<Vec<String>>,
}

impl DocumentDesktop for FakeDesktop {
    fn open(&self, path: &Path) -> Result<(), DocumentError> {
        self.asked
            .lock()
            .expect("lock")
            .push(format!("open {}", path.display()));
        Ok(())
    }

    fn reveal(&self, path: &Path) -> Result<(), DocumentError> {
        self.asked
            .lock()
            .expect("lock")
            .push(format!("reveal {}", path.display()));
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeSessions {
    pub open: Mutex<HashMap<SessionId, DocumentSession>>,
    pub in_a_set: Mutex<HashSet<SessionId>>,
    pub subagents: Mutex<HashMap<String, PathBuf>>,
}

impl FakeSessions {
    pub fn change(&self, session: SessionId, change: impl FnOnce(&mut DocumentSession)) {
        change(
            self.open
                .lock()
                .expect("lock")
                .get_mut(&session)
                .expect("open"),
        );
    }

    pub fn close(&self, session: SessionId) {
        self.open.lock().expect("lock").remove(&session);
    }
}

impl DocumentSessions for FakeSessions {
    fn find(&self, session_id: SessionId) -> Option<DocumentSession> {
        self.open.lock().expect("lock").get(&session_id).cloned()
    }

    fn subagent_folder(&self, _: SessionId, agent_id: &str) -> Option<PathBuf> {
        self.subagents.lock().expect("lock").get(agent_id).cloned()
    }

    fn is_kept(&self, session_id: SessionId, _: ProjectId) -> bool {
        self.find(session_id).is_some() || self.in_a_set.lock().expect("lock").contains(&session_id)
    }
}

/// Holds folders as they are named; lists what the test says is in each.
#[derive(Default)]
pub struct FakeWatch {
    pub held: Mutex<Vec<PathBuf>>,
    pub calls: Mutex<Vec<String>>,
    pub listed: Mutex<HashMap<PathBuf, Vec<PathBuf>>>,
    /// The next hold says here that it started, and waits here to go on.
    slow: Mutex<Option<(Sender<()>, Receiver<()>)>>,
}

impl FakeWatch {
    /// The next hold takes long: it tells the receiver when it starts and ends when the sender
    /// says so.
    pub fn next_hold_is_slow(&self) -> (Receiver<()>, Sender<()>) {
        let (started, has_started) = channel();
        let (go_on, waits) = channel();
        *self.slow.lock().expect("lock") = Some((started, waits));
        (has_started, go_on)
    }
}

impl FolderWatch for FakeWatch {
    fn hold(&self, folder: &Path) -> Result<PathBuf, DocumentError> {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("hold {}", folder.display()));
        let slow = self.slow.lock().expect("lock").take();
        if let Some((started, waits)) = slow {
            started.send(()).expect("the test listens");
            // Goes on by itself in the end, so what waits for it fails instead of hanging.
            let _ = waits.recv_timeout(TIMEOUT);
        }
        self.held.lock().expect("lock").push(folder.to_path_buf());
        Ok(folder.to_path_buf())
    }

    fn let_go(&self, root: &Path) {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("let go {}", root.display()));
        let mut held = self.held.lock().expect("lock");
        let position = held.iter().position(|held| held == root).expect("held");
        held.remove(position);
    }

    fn files_in(&self, _: &Path, folder: &Path) -> Result<Vec<PathBuf>, DocumentError> {
        Ok(self
            .listed
            .lock()
            .expect("lock")
            .get(folder)
            .cloned()
            .unwrap_or_default())
    }
}

pub struct Fixture {
    pub handlers: DocumentHandlers,
    pub files: Arc<FakeFiles>,
    pub reader: Arc<FakeReader>,
    pub sessions: Arc<FakeSessions>,
    pub watch: Arc<FakeWatch>,
    pub desktop: Arc<FakeDesktop>,
    pub clock: Arc<FixedClock>,
    pub changes: EventSubscription<DocumentsChanged>,
    /// An open Claude session at `CWD`.
    pub session: SessionId,
}

pub fn fixture() -> Fixture {
    let files = Arc::new(FakeFiles::default());
    let reader = Arc::new(FakeReader::default());
    let sessions = Arc::new(FakeSessions::default());
    let watch = Arc::new(FakeWatch::default());
    let desktop = Arc::new(FakeDesktop::default());
    let clock = fixed_clock(1_000);
    let events = Arc::new(BroadcastEventBus::<DocumentsChanged>::default());
    let changes = events.subscribe();
    let handlers = DocumentHandlers::build(DocumentPorts {
        documents: DocumentStore::in_memory(),
        sessions: sessions.clone(),
        files: files.clone(),
        reader: reader.clone(),
        watch: watch.clone(),
        desktop: desktop.clone(),
        clock: clock.clone(),
        events,
    });
    let session = SessionId::new();
    sessions.open.lock().expect("lock").insert(
        session,
        DocumentSession {
            project_id: ProjectId::new(),
            folders: vec![abs_path(CWD)],
            followed_folder: None,
            working: false,
        },
    );
    Fixture {
        handlers,
        files,
        reader,
        sessions,
        watch,
        desktop,
        clock,
        changes,
        session,
    }
}

impl Fixture {
    pub fn list(&self) -> Vec<DocumentView> {
        self.handlers
            .list_documents
            .handle(&ListDocumentsQuery {
                session_id: self.session.to_string(),
            })
            .expect("listed")
    }

    pub fn paths(&self) -> Vec<String> {
        self.list()
            .into_iter()
            .map(|document| document.path)
            .collect()
    }

    /// The `added` of every change published since the last call.
    pub fn added(&mut self) -> Vec<Vec<PathBuf>> {
        drain(&mut self.changes)
            .into_iter()
            .map(|change| {
                assert_eq!(change.session_id, self.session);
                change.added
            })
            .collect()
    }

    fn report(&self, activity: ProviderActivity) {
        self.handlers
            .record_reported_documents
            .handle(RecordReportedDocumentsCommand {
                activity: ActivityReported {
                    session_id: self.session,
                    at: self.clock.now(),
                    fired: None,
                    activity,
                },
            })
            .expect("recorded");
    }

    fn claude(&self, cwd: &str, hook: ClaudeHook) {
        self.report(ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: None,
            transcript_path: None,
            cwd: Some(abs_path(cwd)),
            hook,
        }));
    }

    /// The tool `name` ended with `path`, in `subagent` or the main agent.
    pub fn tool(&self, name: &str, path: &str, subagent: Option<&str>) {
        self.claude(
            CWD,
            ClaudeHook::PostToolUse {
                tool: ClaudeToolUse {
                    tool_name: name.to_owned(),
                    tool_use_id: None,
                    tool_input: Value::Null,
                    subagent: subagent.map(|id| subagent_of(id, Some("Explore"))),
                    paths: vec![abs_path(path)],
                },
                duration_ms: None,
                agent: None,
            },
        );
    }

    /// The main agent, working at `cwd`, ended its turn with `answer`.
    pub fn answer(&self, cwd: &str, answer: &str) {
        self.claude(
            cwd,
            ClaudeHook::Stop {
                last_assistant_message: Some(answer.to_owned()),
            },
        );
    }

    /// A subagent of type `agent_type` ended with `answer`.
    pub fn subagent_answer(&self, id: &str, agent_type: Option<&str>, answer: &str) {
        self.claude(
            CWD,
            ClaudeHook::SubagentStop {
                subagent: subagent_of(id, agent_type),
                last_assistant_message: Some(answer.to_owned()),
                agent_transcript_path: None,
            },
        );
    }

    /// Codex, working at `cwd`, ended its turn with `answer`.
    pub fn codex_answer(&self, cwd: &str, answer: &str) {
        self.report(ProviderActivity::Codex(CodexNotifyEvent {
            thread_id: None,
            turn_id: None,
            cwd: Some(abs_path(cwd)),
            notification: CodexNotification::AgentTurnComplete {
                last_assistant_message: Some(answer.to_owned()),
            },
        }));
    }
}

fn subagent_of(id: &str, agent_type: Option<&str>) -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: id.to_owned(),
        agent_type: agent_type.map(str::to_owned),
    }
}

/// `paths` as this system writes them.
pub fn spelled(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| abs(path)).collect()
}
