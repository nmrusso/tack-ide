use agents::{AgentError, ReadAgentTranscriptQuery, TranscriptPage, TranscriptStart};
use providers::ClaudeHook;
use serde_json::json;

use crate::fakes::{AGENT, agent_transcript, fixture, subagent, text_entry};

fn query(
    fixture: &crate::fakes::Fixture,
    agent: &str,
    from_line: Option<u32>,
) -> ReadAgentTranscriptQuery {
    ReadAgentTranscriptQuery {
        session_id: fixture.session.to_string(),
        agent_id: agent.to_owned(),
        from_line,
    }
}

#[test]
fn the_transcript_is_read_next_to_the_session_transcript() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.transcripts.pages.lock().expect("lock").insert(
        agent_transcript(AGENT),
        TranscriptPage {
            from_line: 3,
            next_line: 5,
            entries: vec![text_entry(4, "Hay 2 archivos")],
        },
    );

    let page = fixture
        .handlers
        .read_agent_transcript
        .handle(query(&fixture, AGENT, None))
        .expect("read");

    assert_eq!(
        serde_json::to_value(&page).expect("json"),
        json!({
            "fromLine": 3,
            "nextLine": 5,
            "entries": [{ "kind": "assistantText", "line": 4, "text": "Hay 2 archivos" }]
        })
    );
    let reads = fixture.transcripts.reads.lock().expect("lock").clone();
    assert_eq!(
        reads,
        [(agent_transcript(AGENT), TranscriptStart::Tail, 200)]
    );
}

#[test]
fn a_page_starts_at_the_line_asked_for() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture
        .handlers
        .read_agent_transcript
        .handle(query(&fixture, AGENT, Some(200)))
        .expect("read");
    let reads = fixture.transcripts.reads.lock().expect("lock").clone();
    assert_eq!(reads[0].1, TranscriptStart::Line(200));
}

#[test]
fn the_path_the_stop_hook_gives_wins() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.hook(ClaudeHook::SubagentStop {
        subagent: subagent(AGENT, "general-purpose"),
        last_assistant_message: None,
        agent_transcript_path: Some("/elsewhere/agent-x.jsonl".into()),
    });
    fixture
        .handlers
        .read_agent_transcript
        .handle(query(&fixture, AGENT, None))
        .expect("read");
    let reads = fixture.transcripts.reads.lock().expect("lock").clone();
    assert_eq!(
        reads[0].0,
        std::path::PathBuf::from("/elsewhere/agent-x.jsonl")
    );
}

#[test]
fn an_unknown_subagent_or_a_bad_id_is_rejected() {
    let fixture = fixture();
    let read = |agent: &str| {
        fixture
            .handlers
            .read_agent_transcript
            .handle(query(&fixture, agent, None))
    };
    assert!(matches!(
        read("nobody"),
        Err(AgentError::AgentNotFound { .. })
    ));
    let refused = read("../x");
    assert!(
        matches!(&refused, Err(AgentError::InvalidAgentId(raw)) if raw == "../x"),
        "{refused:?}"
    );
}
