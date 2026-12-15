use agents::{
    AgentId, DetectStalledAgentsCommand, ForgetSessionAgentsCommand, MarkWaitingAgentsCommand,
    WaitingAgent,
};
use providers::ClaudeHook;
use serde_json::{Value, json};
use shared::Timestamp;

use crate::fakes::{AGENT, Fixture, MINUTE, START, fixture, tool_in};

fn mark(fixture: &Fixture, waiting: &[(&str, i64)]) {
    fixture
        .handlers
        .mark_waiting_agents
        .handle(MarkWaitingAgentsCommand {
            session_id: fixture.session,
            waiting: waiting
                .iter()
                .map(|(agent, since)| WaitingAgent {
                    agent_id: AgentId::parse(agent).expect("id"),
                    since: Timestamp::from_millis(*since),
                })
                .collect(),
        });
}

fn status(fixture: &Fixture) -> Value {
    serde_json::to_value(&fixture.only_agent().status).expect("status json")
}

fn detect(fixture: &Fixture) -> usize {
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand)
}

#[test]
fn a_subagent_waits_for_the_user_until_its_answer_and_is_not_flagged_meanwhile() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Tests", "general-purpose");
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "pnpm test" }),
    )));
    fixture.event_kinds();

    mark(&fixture, &[(AGENT, START)]);
    assert_eq!(
        status(&fixture),
        json!({ "state": "waiting", "since": START as f64 })
    );
    assert!(fixture.only_agent().status.is_live());
    assert_eq!(fixture.event_kinds(), ["waiting"]);

    fixture.advance(MINUTE * 50);
    assert_eq!(detect(&fixture), 0, "the user's time is not the tool's");
    assert_eq!(fixture.event_kinds(), Vec::<&str>::new());

    mark(&fixture, &[]);
    assert_eq!(status(&fixture), json!({ "state": "running" }));
    assert_eq!(
        fixture.only_agent().current_tool.map(|tool| tool.since),
        Some((START + 50 * 60_000) as f64),
        "its tool counts from the answer"
    );
    assert_eq!(fixture.event_kinds(), ["updated"]);
}

#[test]
fn a_closed_session_keeps_nothing_of_its_waiting_subagents() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Tests", "general-purpose");
    mark(&fixture, &[(AGENT, START)]);
    fixture
        .handlers
        .forget_session_agents
        .handle(ForgetSessionAgentsCommand {
            session_id: fixture.session,
        });
    fixture.event_kinds();

    mark(&fixture, &[]);

    assert!(fixture.agents().is_empty());
    assert_eq!(fixture.event_kinds(), Vec::<&str>::new());
}
