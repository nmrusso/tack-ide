//! A subagent that ended and works again, and late hooks of its past (each hook is a process of
//! its own: they can arrive out of order).

use agents::{DismissAgentCommand, RecordAgentActivityCommand};
use providers::{ActivityReported, ClaudeHook, HookStamp};
use serde_json::json;
use shared::Timestamp;

use crate::fakes::{AGENT, Fixture, MINUTE, START, fixture, reported, subagent, tool_in};

/// `hook`, fired `seconds` after the start (it arrives now).
fn fired(fixture: &Fixture, seconds: i64, hook: ClaudeHook) {
    fixture
        .handlers
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: ActivityReported {
                fired: Some(HookStamp {
                    fired_at: Timestamp::from_millis(START + seconds * 1_000),
                    seq: 0,
                }),
                ..reported(fixture.session, START_OF_ARRIVAL, hook)
            },
        });
}

const START_OF_ARRIVAL: Timestamp = Timestamp::from_millis(START + 600_000);

fn bash(tool_use_id: &str) -> ClaudeHook {
    ClaudeHook::PreToolUse(tool_in(
        AGENT,
        tool_use_id,
        "Bash",
        json!({ "command": "pnpm test" }),
    ))
}

fn stop() -> ClaudeHook {
    ClaudeHook::SubagentStop {
        subagent: subagent(AGENT, "general-purpose"),
        last_assistant_message: Some("Done".to_owned()),
        agent_transcript_path: None,
    }
}

#[test]
fn a_tool_call_fired_before_the_stop_does_not_bring_it_back() {
    let mut fixture = fixture();
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "general-purpose")),
    );
    fired(&fixture, 10, stop());
    fixture.event_kinds();

    fired(&fixture, 9, bash("toolu_late"));
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "general-purpose")),
    );

    assert!(!fixture.only_agent().status.is_live());
    assert_eq!(fixture.event_kinds(), Vec::<&str>::new());
}

#[test]
fn a_tool_call_fired_after_the_stop_makes_it_run_again() {
    let mut fixture = fixture();
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "general-purpose")),
    );
    fired(&fixture, 10, stop());
    fixture.event_kinds();

    fired(&fixture, 11, bash("toolu_new"));

    let run = fixture.only_agent();
    assert!(run.status.is_live());
    assert_eq!(run.finished_at, None);
    assert_eq!(run.last_message, None);
    assert_eq!(fixture.event_kinds(), ["started", "updated"]);
}

#[test]
fn a_cleared_subagent_that_works_again_is_listed() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Review", "general-purpose");
    fixture.hook(stop());
    fixture
        .handlers
        .dismiss_agent
        .handle(DismissAgentCommand {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
        })
        .expect("cleared");
    assert!(fixture.agents().is_empty());
    fixture.event_kinds();

    fixture.advance(MINUTE);
    fixture.hook(ClaudeHook::SubagentStart(subagent(
        AGENT,
        "general-purpose",
    )));

    let run = fixture.only_agent();
    assert!(run.status.is_live());
    assert_eq!(run.description.as_deref(), Some("Review"));
    assert_eq!(fixture.event_kinds(), ["started"]);
}
