use agents::{
    AgentError, DetectStalledAgentsCommand, DismissAgentCommand, DismissFinishedAgentsCommand,
};
use providers::ClaudeHook;
use serde_json::json;
use shared::SessionId;

use crate::fakes::{Fixture, MINUTE, agent_transcript, fixture, subagent, tool_in};

fn stop(fixture: &Fixture, agent: &str) {
    fixture.hook(ClaudeHook::SubagentStop {
        subagent: subagent(agent, "general-purpose"),
        last_assistant_message: Some("Done".to_owned()),
        agent_transcript_path: Some(agent_transcript(agent)),
    });
}

fn dismiss(fixture: &Fixture, agent: &str) -> Result<(), AgentError> {
    fixture.handlers.dismiss_agent.handle(DismissAgentCommand {
        session_id: fixture.session.to_string(),
        agent_id: agent.to_owned(),
    })
}

fn dismiss_finished(fixture: &Fixture) -> Vec<String> {
    fixture
        .handlers
        .dismiss_finished_agents
        .handle(DismissFinishedAgentsCommand {
            session_id: fixture.session.to_string(),
        })
        .expect("cleared")
}

fn listed_ids(fixture: &Fixture) -> Vec<String> {
    fixture.agents().into_iter().map(|agent| agent.id).collect()
}

#[test]
fn a_cleared_finished_subagent_is_no_longer_listed() {
    let mut fixture = fixture();
    fixture.launch("t1", "a1", "One", "general-purpose");
    fixture.launch("t2", "a2", "Two", "general-purpose");
    stop(&fixture, "a1");
    fixture.event_kinds();

    dismiss(&fixture, "a1").expect("cleared");

    assert_eq!(listed_ids(&fixture), ["a2"]);
    assert_eq!(fixture.event_kinds(), ["dismissed"]);
}

#[test]
fn a_cleared_subagent_stays_cleared_when_listed_again_and_on_later_hooks() {
    let mut fixture = fixture();
    fixture.launch("t1", "a1", "One", "general-purpose");
    stop(&fixture, "a1");
    dismiss(&fixture, "a1").expect("cleared");
    fixture.event_kinds();

    // The UI reloads: it lists the session again; a late hook names the subagent.
    stop(&fixture, "a1");
    assert!(listed_ids(&fixture).is_empty());
    assert!(fixture.event_kinds().is_empty());
    assert!(
        dismiss(&fixture, "a1").is_ok(),
        "clearing it again is harmless"
    );
    assert!(fixture.event_kinds().is_empty());
}

#[test]
fn a_running_subagent_cannot_be_cleared() {
    let mut fixture = fixture();
    fixture.launch("t1", "a1", "One", "general-purpose");
    fixture.event_kinds();

    let refused = dismiss(&fixture, "a1");
    assert!(
        matches!(
            &refused,
            Err(AgentError::AgentStillRunning { session, agent })
                if *session == fixture.session && agent.as_str() == "a1"
        ),
        "{refused:?}"
    );
    assert_eq!(listed_ids(&fixture), ["a1"]);
    assert!(fixture.event_kinds().is_empty());
}

#[test]
fn a_silent_subagent_can_be_cleared_until_it_works_again() {
    let mut fixture = fixture();
    fixture.launch("t1", "a1", "One", "general-purpose");
    fixture.advance(MINUTE * 4);
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand);
    assert!(
        dismiss_finished(&fixture).is_empty(),
        "it did not finish: only its own clearing takes it"
    );
    fixture.event_kinds();

    dismiss(&fixture, "a1").expect("cleared");
    assert!(listed_ids(&fixture).is_empty());
    assert_eq!(fixture.event_kinds(), ["dismissed"]);

    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        "a1",
        "t2",
        "Bash",
        json!({ "command": "ls" }),
    )));
    assert_eq!(listed_ids(&fixture), ["a1"]);
    assert_eq!(fixture.event_kinds(), ["updated"]);
}

#[test]
fn clearing_the_finished_ones_keeps_the_running_ones() {
    let mut fixture = fixture();
    fixture.launch("t1", "a1", "One", "general-purpose");
    fixture.launch("t2", "a2", "Two", "general-purpose");
    fixture.launch("t3", "a3", "Three", "general-purpose");
    stop(&fixture, "a1");
    stop(&fixture, "a3");
    fixture.event_kinds();

    assert_eq!(dismiss_finished(&fixture), ["a1", "a3"]);

    assert_eq!(listed_ids(&fixture), ["a2"]);
    assert_eq!(fixture.event_kinds(), ["dismissed", "dismissed"]);
    assert!(
        dismiss_finished(&fixture).is_empty(),
        "nothing left to clear"
    );
}

#[test]
fn an_unknown_subagent_or_session_cannot_be_cleared() {
    let fixture = fixture();
    let unknown = dismiss(&fixture, "nobody");
    assert!(
        matches!(
            &unknown,
            Err(AgentError::AgentNotFound { session, agent })
                if *session == fixture.session && agent.as_str() == "nobody"
        ),
        "{unknown:?}"
    );
    let cleared = fixture
        .handlers
        .dismiss_finished_agents
        .handle(DismissFinishedAgentsCommand {
            session_id: SessionId::new().to_string(),
        })
        .expect("an unknown session has nothing to clear");
    assert!(cleared.is_empty());
    let refused = fixture.handlers.dismiss_agent.handle(DismissAgentCommand {
        session_id: "nope".to_owned(),
        agent_id: "a1".to_owned(),
    });
    assert!(
        matches!(&refused, Err(AgentError::InvalidSessionId(raw)) if raw == "nope"),
        "{refused:?}"
    );
}
