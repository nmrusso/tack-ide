//! A port that fails keeps its cause: the module error's `source()` chain reaches the I/O error,
//! and the message the command logs (its command error's, the chain rendered by
//! `shared::error_chain`) names it exactly once; the error's own `Display` does not.

use std::error::Error;
use std::io;
use std::sync::Arc;

use agents::{
    AgentCommandError, AgentError, ReadAgentTranscriptQuery, WatchAgentTranscriptCommand,
};

use crate::fakes::{AGENT, RecordingLines, fixture};

/// The first `io::Error` in `error`'s `source()` chain.
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    let mut next = error.source();
    while let Some(cause) = next {
        if let Some(io) = cause.downcast_ref::<io::Error>() {
            return Some(io);
        }
        next = cause.source();
    }
    None
}

/// Asserts `cause` is in the message the command logs exactly once, and not in `error`'s own
/// `Display` (the cause is reachable only through `source()`).
fn logged_once(error: AgentError, cause: &str) {
    assert!(!error.to_string().contains(cause), "{error}");
    let message = AgentCommandError::from(error).message;
    assert_eq!(message.matches(cause).count(), 1, "{message}");
}

#[test]
fn a_transcript_that_cannot_be_read_keeps_the_io_error_as_its_cause() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    *fixture.transcripts.failure.lock().expect("lock") = Some(io::ErrorKind::PermissionDenied);

    let error = fixture
        .handlers
        .read_agent_transcript
        .handle(ReadAgentTranscriptQuery {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
            from_line: None,
        })
        .expect_err("unreadable");

    assert!(
        matches!(error, AgentError::TranscriptUnreadable(_)),
        "{error:?}"
    );
    assert_eq!(
        io_cause(&error).map(io::Error::kind),
        Some(io::ErrorKind::PermissionDenied)
    );
    logged_once(error, "fake read failure");
}

#[test]
fn a_watch_that_cannot_start_keeps_the_io_error_as_its_cause() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    *fixture.watcher.failure.lock().expect("lock") = Some(io::ErrorKind::OutOfMemory);

    let error = fixture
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
        .expect_err("not watched");

    assert!(matches!(error, AgentError::WatchFailed(_)), "{error:?}");
    assert_eq!(
        io_cause(&error).map(io::Error::kind),
        Some(io::ErrorKind::OutOfMemory)
    );
    logged_once(error, "fake watch failure");
}

#[test]
fn a_subagent_that_is_not_known_is_named_by_its_typed_ids() {
    let fixture = fixture();

    let error = fixture
        .handlers
        .read_agent_transcript
        .handle(ReadAgentTranscriptQuery {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
            from_line: None,
        })
        .expect_err("not found");

    let AgentError::AgentNotFound { session, agent } = error else {
        panic!("not a not-found error: {error:?}");
    };
    assert_eq!(session, fixture.session);
    assert_eq!(agent.as_str(), AGENT);
}
