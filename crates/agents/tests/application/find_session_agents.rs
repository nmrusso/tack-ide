use agents::{AgentError, AgentStatusView, FindSessionAgentsQuery, ListSessionAgentsQuery};
use providers::ClaudeHook;
use shared::{SessionId, Timestamp};

use crate::fakes::{agent_transcript, fixture, subagent};

#[test]
fn subagents_are_listed_in_the_order_they_started() {
    let fixture = fixture();
    fixture.launch("t1", "first", "One", "general-purpose");
    fixture.launch("t2", "second", "Two", "Explore");
    let ids: Vec<String> = fixture.agents().into_iter().map(|agent| agent.id).collect();
    assert_eq!(ids, ["first", "second"]);
}

#[test]
fn a_session_without_subagents_lists_none() {
    let fixture = fixture();
    let listed = fixture
        .handlers
        .find_session_agents
        .handle(FindSessionAgentsQuery {
            session_id: SessionId::new(),
        });
    assert!(listed.is_empty());
}

#[test]
fn the_ui_form_names_the_same_session() {
    let session_id = SessionId::new();

    let query = FindSessionAgentsQuery::try_from(ListSessionAgentsQuery {
        session_id: session_id.to_string(),
    })
    .expect("valid");

    assert_eq!(query, FindSessionAgentsQuery { session_id });
}

#[test]
fn the_ui_form_refuses_a_malformed_session_id() {
    let query = FindSessionAgentsQuery::try_from(ListSessionAgentsQuery {
        session_id: "nope".to_owned(),
    });

    assert!(
        matches!(&query, Err(AgentError::InvalidSessionId(raw)) if raw == "nope"),
        "{query:?}"
    );
}

#[test]
fn a_running_subagent_is_live_until_it_stops() {
    let fixture = fixture();
    fixture.launch("t1", "worker", "Fix it", "general-purpose");
    assert!(fixture.only_agent().status.is_live());

    fixture.hook(ClaudeHook::SubagentStop {
        subagent: subagent("worker", "general-purpose"),
        last_assistant_message: Some("Done".to_owned()),
        agent_transcript_path: Some(agent_transcript("worker")),
    });

    let stopped = fixture.only_agent().status;
    assert_eq!(stopped, AgentStatusView::Done);
    assert!(!stopped.is_live());
}

#[test]
fn a_silent_subagent_is_live_a_failed_one_is_not() {
    let since = Timestamp::from_millis(1).as_ui_millis();
    assert!(AgentStatusView::Silent { since }.is_live());
    assert!(
        !AgentStatusView::Failed {
            reason: "its session ended".to_owned()
        }
        .is_live()
    );
}
