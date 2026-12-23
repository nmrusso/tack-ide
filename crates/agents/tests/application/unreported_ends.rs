//! A subagent that ended without its `SubagentStop` applied: its `Agent` call says that it
//! completed, Claude recorded on the disk that it finished, or the stop arrives late.

use agents::{DetectStalledAgentsCommand, RecordAgentActivityCommand};
use providers::{ActivityReported, ClaudeAgentAnswer, ClaudeHook, HookStamp};
use serde_json::{Value, json};
use shared::Timestamp;

use crate::fakes::{
    AGENT, Fixture, MINUTE, START, agent_tool, agent_transcript, fixture, reported, subagent,
    tool_in,
};

fn minutes(count: i64) -> Timestamp {
    Timestamp::from_millis(START + count * 60_000)
}

/// The `Agent` call `toolu_1` answered `status`, naming `agent`.
fn answered(status: &str, agent: Option<&str>) -> ClaudeHook {
    ClaudeHook::PostToolUse {
        tool: agent_tool("toolu_1", "Fetch", "web-fetch", None),
        duration_ms: Some(60_000),
        agent: Some(ClaudeAgentAnswer {
            status: Some(status.to_owned()),
            agent_id: agent.map(str::to_owned),
        }),
    }
}

fn stop() -> ClaudeHook {
    ClaudeHook::SubagentStop {
        subagent: subagent(AGENT, "web-fetch"),
        last_assistant_message: Some("Fetched".to_owned()),
        agent_transcript_path: Some(agent_transcript(AGENT)),
    }
}

fn state(fixture: &Fixture) -> Value {
    serde_json::to_value(&fixture.only_agent().status).expect("status json")["state"].clone()
}

fn detect(fixture: &Fixture) -> usize {
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand)
}

/// `hook`, fired `millis` after the start (it arrives now).
fn fired(fixture: &Fixture, millis: i64, hook: ClaudeHook) {
    fixture
        .handlers
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: ActivityReported {
                fired: Some(HookStamp {
                    fired_at: Timestamp::from_millis(START + millis),
                    seq: 0,
                }),
                ..reported(fixture.session, minutes(1), hook)
            },
        });
}

#[test]
fn its_agent_call_completed_so_it_is_done_and_never_silent() {
    for named in [Some(AGENT), None, Some("../not-an-id")] {
        let mut fixture = fixture();
        fixture.transcripts.launched(AGENT, "toolu_1", "Fetch");
        fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
        fixture.advance(MINUTE);
        fixture.hook(answered("completed", named));

        assert_eq!(state(&fixture), "done", "{named:?}");
        fixture.advance(MINUTE * 180);
        assert_eq!(detect(&fixture), 0);
        assert_eq!(
            fixture.only_agent().finished_at,
            Some((START + 60_000) as f64)
        );
        assert_eq!(fixture.event_kinds(), ["started", "finished"]);
    }
}

#[test]
fn an_agent_call_that_names_none_ends_none_when_its_launch_was_not_recorded() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
    fixture.hook(answered("completed", None));
    assert_eq!(state(&fixture), "running");
}

#[test]
fn its_agent_call_only_launched_it_so_it_goes_on() {
    for status in ["async_launched", "forked", "something_new"] {
        let fixture = fixture();
        fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
        fixture.hook(answered(status, Some(AGENT)));
        assert_eq!(state(&fixture), "running", "{status}");
    }
}

#[test]
fn its_stop_arriving_after_a_later_hook_still_ends_it() {
    let mut fixture = fixture();
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "web-fetch")),
    );
    // The main agent goes on before the stop's process reached the app.
    fired(
        &fixture,
        1_020,
        ClaudeHook::PreToolUse(agent_tool("toolu_2", "Next", "Explore", None)),
    );
    fired(&fixture, 1_000, stop());

    let run = fixture.only_agent();
    assert_eq!(state(&fixture), "done");
    assert_eq!(run.last_message.as_deref(), Some("Fetched"));
    assert_eq!(fixture.event_kinds(), ["started", "finished"]);
}

#[test]
fn its_stop_arriving_after_its_agent_call_adds_its_last_message_once() {
    let mut fixture = fixture();
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "web-fetch")),
    );
    fired(&fixture, 1_020, answered("completed", Some(AGENT)));
    fired(&fixture, 1_000, stop());
    fired(&fixture, 1_000, stop());

    assert_eq!(
        fixture.only_agent().last_message.as_deref(),
        Some("Fetched")
    );
    assert_eq!(fixture.event_kinds(), ["started", "finished", "updated"]);
}

#[test]
fn a_late_stop_of_an_earlier_round_does_not_end_one_that_was_resumed() {
    let fixture = fixture();
    fired(
        &fixture,
        0,
        ClaudeHook::SubagentStart(subagent(AGENT, "web-fetch")),
    );
    fired(&fixture, 1_020, answered("completed", Some(AGENT)));
    fired(
        &fixture,
        2_000,
        ClaudeHook::SubagentStart(subagent(AGENT, "web-fetch")),
    );
    fired(&fixture, 1_000, stop());

    assert_eq!(state(&fixture), "running");
    assert_eq!(fixture.only_agent().last_message, None);
}

#[test]
fn claude_recorded_that_it_finished_so_it_ended_with_its_last_write() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
    fixture
        .transcripts
        .written(agent_transcript(AGENT), minutes(2));
    fixture.transcripts.finished(AGENT, minutes(2));
    fixture.advance(MINUTE * 180);

    assert_eq!(detect(&fixture), 1);

    assert_eq!(state(&fixture), "done");
    assert_eq!(
        fixture.only_agent().finished_at,
        Some((START + 120_000) as f64)
    );
    assert_eq!(fixture.event_kinds(), ["started", "finished"]);
    assert_eq!(detect(&fixture), 0, "reported once");

    fixture.hook(stop());
    assert_eq!(
        fixture.only_agent().last_message.as_deref(),
        Some("Fetched")
    );
    assert_eq!(fixture.event_kinds(), ["updated"]);
}

#[test]
fn only_a_stuck_one_is_asked_whether_it_finished() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
    fixture.launch("toolu_2", "busy", "Work", "Explore");
    fixture.advance(MINUTE * 2);
    detect(&fixture);
    assert!(fixture.transcripts.take_finish_reads().is_empty());

    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        "busy",
        "toolu_3",
        "Bash",
        json!({ "command": "pnpm test" }),
    )));
    fixture.advance(MINUTE);
    detect(&fixture);
    assert_eq!(
        fixture.transcripts.take_finish_reads(),
        [agent_transcript(AGENT)]
    );
}

#[test]
fn an_old_record_does_not_end_one_that_works_again() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Fetch", "web-fetch");
    fixture.transcripts.finished(AGENT, minutes(1));
    fixture.advance(MINUTE * 5);
    fixture.hook(ClaudeHook::SubagentStart(subagent(AGENT, "web-fetch")));
    fixture.advance(MINUTE * 5);
    detect(&fixture);

    assert_eq!(state(&fixture), "silent");
}
