use std::sync::Arc;

use agents::{ForgetSessionAgentsCommand, WatchAgentTranscriptCommand};
use shared::SessionId;

use crate::fakes::{AGENT, Fixture, RecordingLines, fixture};

fn forget(fixture: &Fixture, session_id: SessionId) {
    fixture
        .handlers
        .forget_session_agents
        .handle(ForgetSessionAgentsCommand { session_id });
}

#[test]
fn a_closed_session_forgets_its_subagents_and_stops_their_watches() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture
        .handlers
        .watch_agent_transcript
        .handle(
            WatchAgentTranscriptCommand {
                session_id: fixture.session.to_string(),
                agent_id: AGENT.to_owned(),
                from_line: None,
            },
            Arc::new(RecordingLines::default()),
        )
        .expect("watching");
    fixture.event_kinds();

    forget(&fixture, fixture.session);

    assert!(fixture.agents().is_empty());
    assert_eq!(fixture.watcher.stopped(), [true]);
    assert!(fixture.event_kinds().is_empty(), "nothing to tell the UI");
    forget(&fixture, fixture.session); // idempotent
}

#[test]
fn another_session_keeps_its_subagents() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");

    forget(&fixture, SessionId::new());

    assert_eq!(fixture.agents().len(), 1);
}
