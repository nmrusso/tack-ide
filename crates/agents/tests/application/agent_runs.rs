//! A slow transcript (its meta file, its last write) is read before the module lock is taken:
//! hooks of other sessions are recorded meanwhile.

use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use agents::wiring::{AgentHandlers, AgentPorts};
use agents::{
    AgentError, AgentEvent, AgentLaunch, AgentTranscriptReader, DetectStalledAgentsCommand,
    FindSessionAgentsQuery, RecordAgentActivityCommand, TranscriptPage, TranscriptStart,
};
use providers::ClaudeHook;
use shared::{BroadcastEventBus, SessionId, Timestamp};
use test_support::{TIMEOUT, fixed_clock};

use crate::fakes::{FakeWatcher, START, agent_transcript, reported, subagent};

/// The one transcript that is slow to read.
const SLOW: &str = "aslow";

/// Which read of the slow transcript blocks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlowRead {
    Launch,
    LastWrite,
}

/// A transcript reader whose `slow` read of `agent-aslow.jsonl` tells the test it started, then
/// blocks until the test releases it (or drops the release).
struct GatedTranscripts {
    slow: SlowRead,
    entered: Mutex<Sender<()>>,
    release: Mutex<Receiver<()>>,
}

impl GatedTranscripts {
    fn wait_if_slow(&self, read: SlowRead, path: &Path) {
        if read != self.slow || path != agent_transcript(SLOW) {
            return;
        }
        self.entered.lock().expect("lock").send(()).ok();
        self.release
            .lock()
            .expect("lock")
            .recv_timeout(TIMEOUT * 3)
            .ok();
    }
}

impl AgentTranscriptReader for GatedTranscripts {
    fn read(
        &self,
        _path: &Path,
        _start: TranscriptStart,
        _max_lines: u32,
    ) -> Result<TranscriptPage, AgentError> {
        Ok(TranscriptPage::default())
    }

    fn last_write(&self, path: &Path) -> Option<Timestamp> {
        self.wait_if_slow(SlowRead::LastWrite, path);
        None
    }

    fn launch_of(&self, transcript: &Path) -> Option<AgentLaunch> {
        self.wait_if_slow(SlowRead::Launch, transcript);
        None
    }

    fn finished_at(&self, _transcript: &Path) -> Option<Timestamp> {
        None
    }
}

struct Gate {
    handlers: AgentHandlers,
    entered: Receiver<()>,
    release: Sender<()>,
}

fn gate(slow: SlowRead) -> Gate {
    let (entered, entered_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        Arc::new(GatedTranscripts {
            slow,
            entered: Mutex::new(entered),
            release: Mutex::new(release_rx),
        }),
        Arc::new(FakeWatcher::default()),
        fixed_clock(START),
        Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    ));
    Gate {
        handlers,
        entered: entered_rx,
        release,
    }
}

fn start_subagent(handlers: &AgentHandlers, session: SessionId, agent: &str) {
    handlers
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: reported(
                session,
                Timestamp::from_millis(START),
                ClaudeHook::SubagentStart(subagent(agent, "general-purpose")),
            ),
        });
}

fn agents_of(handlers: &AgentHandlers, session: SessionId) -> Vec<String> {
    handlers
        .find_session_agents
        .handle(FindSessionAgentsQuery {
            session_id: session,
        })
        .into_iter()
        .map(|agent| agent.id)
        .collect()
}

/// Records a subagent of `session` on a thread of its own; `true` once it is recorded, `false`
/// if that did not happen in time.
fn recorded_meanwhile(handlers: &AgentHandlers, session: SessionId) -> bool {
    let (done, recorded) = mpsc::channel();
    let quick = handlers.clone();
    thread::spawn(move || {
        start_subagent(&quick, session, "bquick");
        done.send(()).ok();
    });
    recorded.recv_timeout(TIMEOUT).is_ok()
}

#[test]
fn a_slow_launch_read_of_one_session_does_not_delay_a_hook_of_another() {
    let gate = gate(SlowRead::Launch);
    let (slow_session, quick_session) = (SessionId::new(), SessionId::new());
    let slow = gate.handlers.clone();
    let reading = thread::spawn(move || start_subagent(&slow, slow_session, SLOW));
    gate.entered
        .recv_timeout(TIMEOUT)
        .expect("the slow launch read started");

    let recorded = recorded_meanwhile(&gate.handlers, quick_session);
    gate.release.send(()).ok();
    reading.join().expect("the slow hook ended");

    assert!(
        recorded,
        "the other session's hook waited for the slow read"
    );
    assert_eq!(agents_of(&gate.handlers, quick_session), ["bquick"]);
    assert_eq!(agents_of(&gate.handlers, slow_session), [SLOW]);
}

#[test]
fn a_slow_transcript_stat_during_a_review_does_not_delay_a_hook() {
    let gate = gate(SlowRead::LastWrite);
    let (slow_session, quick_session) = (SessionId::new(), SessionId::new());
    start_subagent(&gate.handlers, slow_session, SLOW);
    let reviewer = gate.handlers.clone();
    let reviewing = thread::spawn(move || {
        reviewer
            .detect_stalled_agents
            .handle(DetectStalledAgentsCommand)
    });
    gate.entered
        .recv_timeout(TIMEOUT)
        .expect("the slow stat started");

    let recorded = recorded_meanwhile(&gate.handlers, quick_session);
    gate.release.send(()).ok();
    reviewing.join().expect("the review ended");

    assert!(recorded, "the hook waited for the review's slow stat");
    assert_eq!(agents_of(&gate.handlers, quick_session), ["bquick"]);
}
