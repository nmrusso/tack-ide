use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agents::wiring::{AgentHandlers, AgentPorts};
use agents::{
    AgentError, AgentEvent, AgentLaunch, AgentRunView, AgentTranscriptReader,
    AgentTranscriptWatcher, FindSessionAgentsQuery, RecordAgentActivityCommand, SilenceNotice,
    SilenceNotifier, TranscriptEntry, TranscriptLines, TranscriptPage, TranscriptStart,
    TranscriptWatch,
};
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
};
use serde_json::{Value, json};
use shared::{
    BroadcastEventBus, Clock, EventBus, EventSubscription, FixedClock, SessionId, Timestamp,
};
use test_support::{drain, fixed_clock};

/// Claude's session transcript in the fixtures (paths anonymized).
pub const SESSION_TRANSCRIPT: &str =
    "/home/user/.claude/projects/-tmp-spike-repo/3f1c2a4e-5b6d-4e7f-8a9b-0c1d2e3f4a5b.jsonl";
pub const AGENT: &str = "a4a24bec287c0acb5";
pub const START: i64 = 1_800_000_000_000;
pub const MINUTE: Duration = Duration::from_secs(60);

/// The runtime event subscribers run on (the app runs them on Tauri's).
pub fn subscribers_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

pub fn agent_transcript(agent: &str) -> PathBuf {
    PathBuf::from(format!(
        "/home/user/.claude/projects/-tmp-spike-repo/3f1c2a4e-5b6d-4e7f-8a9b-0c1d2e3f4a5b/subagents/agent-{agent}.jsonl"
    ))
}

/// Pages, last writes and recorded launches by transcript path; records what was read.
#[derive(Default)]
pub struct FakeTranscripts {
    pub pages: Mutex<HashMap<PathBuf, TranscriptPage>>,
    pub writes: Mutex<HashMap<PathBuf, Timestamp>>,
    pub launches: Mutex<HashMap<PathBuf, AgentLaunch>>,
    pub reads: Mutex<Vec<(PathBuf, TranscriptStart, u32)>>,
    pub launch_reads: Mutex<Vec<PathBuf>>,
    /// When Claude recorded that each finished, by transcript path.
    pub finishes: Mutex<HashMap<PathBuf, Timestamp>>,
    pub finish_reads: Mutex<Vec<PathBuf>>,
    /// Set: every read fails with an I/O error of that kind.
    pub failure: Mutex<Option<io::ErrorKind>>,
}

impl FakeTranscripts {
    pub fn written(&self, path: PathBuf, at: Timestamp) {
        self.writes.lock().expect("lock").insert(path, at);
    }

    /// Claude recorded the launch of `agent` (its `agent-<id>.meta.json`).
    pub fn launched(&self, agent: &str, tool_use_id: &str, description: &str) {
        self.launches.lock().expect("lock").insert(
            agent_transcript(agent),
            AgentLaunch {
                tool_use_id: tool_use_id.to_owned(),
                description: Some(description.to_owned()),
                agent_type: Some("general-purpose".to_owned()),
            },
        );
    }

    /// Claude recorded at `at` that `agent` finished (its `agent-<id>.meta.json`).
    pub fn finished(&self, agent: &str, at: Timestamp) {
        self.finishes
            .lock()
            .expect("lock")
            .insert(agent_transcript(agent), at);
    }

    /// The transcripts whose end was looked for, since the last call.
    pub fn take_finish_reads(&self) -> Vec<PathBuf> {
        std::mem::take(&mut self.finish_reads.lock().expect("lock"))
    }

    pub fn launch_reads(&self) -> usize {
        self.launch_reads.lock().expect("lock").len()
    }
}

impl AgentTranscriptReader for FakeTranscripts {
    fn read(
        &self,
        path: &Path,
        start: TranscriptStart,
        max_lines: u32,
    ) -> Result<TranscriptPage, AgentError> {
        self.reads
            .lock()
            .expect("lock")
            .push((path.to_path_buf(), start, max_lines));
        let failure = *self.failure.lock().expect("lock");
        if let Some(kind) = failure {
            return Err(AgentError::TranscriptUnreadable(io::Error::new(
                kind,
                "fake read failure",
            )));
        }
        Ok(self
            .pages
            .lock()
            .expect("lock")
            .get(path)
            .cloned()
            .unwrap_or_default())
    }

    fn last_write(&self, path: &Path) -> Option<Timestamp> {
        self.writes.lock().expect("lock").get(path).copied()
    }

    fn launch_of(&self, transcript: &Path) -> Option<AgentLaunch> {
        self.launch_reads
            .lock()
            .expect("lock")
            .push(transcript.to_path_buf());
        self.launches.lock().expect("lock").get(transcript).cloned()
    }

    fn finished_at(&self, transcript: &Path) -> Option<Timestamp> {
        self.finish_reads
            .lock()
            .expect("lock")
            .push(transcript.to_path_buf());
        self.finishes.lock().expect("lock").get(transcript).copied()
    }
}

/// One watch the fake watcher started.
pub struct Watched {
    pub path: PathBuf,
    pub from_line: Option<u32>,
    pub stopped: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct FakeWatcher {
    pub watches: Mutex<Vec<Watched>>,
    /// Set: every watch fails to start with an I/O error of that kind.
    pub failure: Mutex<Option<io::ErrorKind>>,
}

impl FakeWatcher {
    pub fn stopped(&self) -> Vec<bool> {
        self.watches
            .lock()
            .expect("lock")
            .iter()
            .map(|watch| watch.stopped.load(Ordering::SeqCst))
            .collect()
    }
}

struct FakeWatch(Arc<AtomicBool>);

impl TranscriptWatch for FakeWatch {
    fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl AgentTranscriptWatcher for FakeWatcher {
    fn watch(
        &self,
        path: &Path,
        from_line: Option<u32>,
        _lines: Arc<dyn TranscriptLines>,
    ) -> Result<Box<dyn TranscriptWatch>, AgentError> {
        let failure = *self.failure.lock().expect("lock");
        if let Some(kind) = failure {
            return Err(AgentError::WatchFailed(Box::new(io::Error::new(
                kind,
                "fake watch failure",
            ))));
        }
        let stopped = Arc::new(AtomicBool::new(false));
        self.watches.lock().expect("lock").push(Watched {
            path: path.to_path_buf(),
            from_line,
            stopped: stopped.clone(),
        });
        Ok(Box::new(FakeWatch(stopped)))
    }
}

/// Pages sent to the UI.
#[derive(Default)]
pub struct RecordingLines {
    pub pages: Mutex<Vec<TranscriptPage>>,
}

impl TranscriptLines for RecordingLines {
    fn send(&self, page: TranscriptPage) -> bool {
        self.pages.lock().expect("lock").push(page);
        true
    }
}

#[derive(Default)]
pub struct FakeNotifier {
    pub notices: Mutex<Vec<SilenceNotice>>,
}

impl FakeNotifier {
    pub fn notices(&self) -> Vec<SilenceNotice> {
        self.notices.lock().expect("lock").clone()
    }
}

impl SilenceNotifier for FakeNotifier {
    fn notify(&self, notice: SilenceNotice) {
        self.notices.lock().expect("lock").push(notice);
    }
}

pub struct Fixture {
    pub handlers: AgentHandlers,
    pub clock: Arc<FixedClock>,
    pub bus: Arc<BroadcastEventBus<AgentEvent>>,
    pub events: EventSubscription<AgentEvent>,
    pub transcripts: Arc<FakeTranscripts>,
    pub watcher: Arc<FakeWatcher>,
    pub session: SessionId,
}

pub fn fixture() -> Fixture {
    fixture_with(|ports| ports)
}

/// `fixture` with its ports changed by `adjust` (the test defaults otherwise).
pub fn fixture_with(adjust: impl FnOnce(AgentPorts) -> AgentPorts) -> Fixture {
    let clock = fixed_clock(START);
    let bus = Arc::new(BroadcastEventBus::<AgentEvent>::default());
    let events = bus.subscribe();
    let transcripts = Arc::new(FakeTranscripts::default());
    let watcher = Arc::new(FakeWatcher::default());
    let handlers = AgentHandlers::build(adjust(AgentPorts::with_defaults(
        transcripts.clone(),
        watcher.clone(),
        clock.clone(),
        bus.clone(),
    )));
    Fixture {
        handlers,
        clock,
        bus,
        events,
        transcripts,
        watcher,
        session: SessionId::new(),
    }
}

impl Fixture {
    /// The hook, reported now by this fixture's session.
    pub fn hook(&self, hook: ClaudeHook) {
        self.handlers
            .record_agent_activity
            .handle(RecordAgentActivityCommand {
                activity: reported(self.session, self.clock.now(), hook),
            });
    }

    pub fn agents(&self) -> Vec<AgentRunView> {
        self.handlers
            .find_session_agents
            .handle(FindSessionAgentsQuery {
                session_id: self.session,
            })
    }

    pub fn only_agent(&self) -> AgentRunView {
        let mut agents = self.agents();
        assert_eq!(agents.len(), 1, "{agents:?}");
        agents.remove(0)
    }

    /// The kinds of the events published since the last call.
    pub fn event_kinds(&mut self) -> Vec<&'static str> {
        drain(&mut self.events)
            .iter()
            .map(AgentEvent::kind)
            .collect()
    }

    pub fn advance(&self, by: Duration) {
        self.clock.advance(by);
    }

    /// The main agent launches a subagent (`description`, `subagent_type`) and it starts.
    pub fn launch(&self, tool_use_id: &str, agent: &str, description: &str, agent_type: &str) {
        self.hook(ClaudeHook::PreToolUse(agent_tool(
            tool_use_id,
            description,
            agent_type,
            None,
        )));
        self.hook(ClaudeHook::SubagentStart(subagent(agent, agent_type)));
    }
}

pub fn reported(session: SessionId, at: Timestamp, hook: ClaudeHook) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at,
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: Some("3f1c2a4e-5b6d-4e7f-8a9b-0c1d2e3f4a5b".to_owned()),
            transcript_path: Some(PathBuf::from(SESSION_TRANSCRIPT)),
            cwd: Some(PathBuf::from("/tmp/spike/repo")),
            hook,
        }),
    }
}

pub fn subagent(agent: &str, agent_type: &str) -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: agent.to_owned(),
        agent_type: Some(agent_type.to_owned()),
    }
}

/// The `Agent` tool call that launches a subagent, as `pre_tool_use_agent.json`.
pub fn agent_tool(
    tool_use_id: &str,
    description: &str,
    agent_type: &str,
    from: Option<ClaudeSubagent>,
) -> ClaudeToolUse {
    ClaudeToolUse {
        tool_name: "Agent".to_owned(),
        tool_use_id: Some(tool_use_id.to_owned()),
        tool_input: json!({
            "description": description,
            "prompt": "Use the Glob tool with pattern *.txt and reply with the count.",
            "subagent_type": agent_type,
            "run_in_background": false
        }),
        subagent: from,
        paths: Vec::new(),
    }
}

/// A tool call made inside subagent `agent`, as `pre_tool_use_in_subagent.json`.
pub fn tool_in(agent: &str, tool_use_id: &str, tool_name: &str, input: Value) -> ClaudeToolUse {
    ClaudeToolUse {
        tool_name: tool_name.to_owned(),
        tool_use_id: Some(tool_use_id.to_owned()),
        tool_input: input,
        subagent: Some(subagent(agent, "general-purpose")),
        paths: Vec::new(),
    }
}

pub fn text_entry(line: u32, text: &str) -> TranscriptEntry {
    TranscriptEntry::AssistantText {
        line,
        text: text.to_owned(),
    }
}
