use std::sync::Arc;

use agents::{
    AgentError, UnwatchAgentTranscriptCommand, UnwatchAllAgentTranscriptsCommand,
    WatchAgentTranscriptCommand,
};

use crate::fakes::{AGENT, RecordingLines, agent_transcript, fixture};

fn watch(fixture: &crate::fakes::Fixture, from_line: Option<u32>) -> Result<(), AgentError> {
    fixture.handlers.watch_agent_transcript.handle(
        WatchAgentTranscriptCommand {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
            from_line,
        },
        Arc::new(RecordingLines::default()),
    )
}

fn unwatch(fixture: &crate::fakes::Fixture) {
    fixture
        .handlers
        .unwatch_agent_transcript
        .handle(UnwatchAgentTranscriptCommand {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
        })
        .expect("unwatched");
}

#[test]
fn watching_follows_the_subagent_transcript_from_the_line_given() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    watch(&fixture, Some(12)).expect("watching");

    let watches = fixture.watcher.watches.lock().expect("lock");
    assert_eq!(watches.len(), 1);
    assert_eq!(watches[0].path, agent_transcript(AGENT));
    assert_eq!(watches[0].from_line, Some(12));
}

#[test]
fn watching_again_replaces_the_previous_watch() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    watch(&fixture, None).expect("watching");
    watch(&fixture, None).expect("watching again");
    assert_eq!(fixture.watcher.stopped(), [true, false]);
}

#[test]
fn unwatching_stops_the_watch_and_is_idempotent() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    watch(&fixture, None).expect("watching");
    unwatch(&fixture);
    unwatch(&fixture);
    assert_eq!(fixture.watcher.stopped(), [true]);
}

#[test]
fn an_unknown_subagent_cannot_be_watched() {
    let fixture = fixture();
    assert!(matches!(
        watch(&fixture, None),
        Err(AgentError::AgentNotFound { .. })
    ));
    assert!(fixture.watcher.watches.lock().expect("lock").is_empty());
}

#[test]
fn unwatching_all_stops_every_watch() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    watch(&fixture, None).expect("watching");

    let stopped = fixture
        .handlers
        .unwatch_all_agent_transcripts
        .handle(UnwatchAllAgentTranscriptsCommand);

    assert_eq!(stopped, 1);
    assert_eq!(fixture.watcher.stopped(), [true]);
    assert_eq!(
        fixture
            .handlers
            .unwatch_all_agent_transcripts
            .handle(UnwatchAllAgentTranscriptsCommand),
        0
    );
}
