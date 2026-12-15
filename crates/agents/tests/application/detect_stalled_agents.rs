use agents::DetectStalledAgentsCommand;
use providers::ClaudeHook;
use serde_json::{Value, json};
use shared::Timestamp;

use crate::fakes::{AGENT, MINUTE, START, agent_transcript, fixture, fixture_with, tool_in};

fn status(fixture: &crate::fakes::Fixture) -> Value {
    serde_json::to_value(&fixture.only_agent().status).expect("status json")
}

fn detect(fixture: &crate::fakes::Fixture) -> usize {
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand)
}

#[test]
fn a_tool_running_more_than_five_minutes_is_stalled_with_that_tool() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Tests", "general-purpose");
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "pnpm test" }),
    )));
    fixture.event_kinds();

    fixture.advance(MINUTE * 4);
    assert_eq!(detect(&fixture), 0);
    assert_eq!(status(&fixture), json!({ "state": "running" }));

    fixture.advance(MINUTE);
    assert_eq!(detect(&fixture), 1);
    assert_eq!(
        status(&fixture),
        json!({
            "state": "stalled",
            "tool": { "name": "Bash", "summary": "pnpm test" },
            "since": START as f64
        })
    );
    assert_eq!(fixture.event_kinds(), ["stalled"]);

    fixture.advance(MINUTE * 40);
    assert_eq!(detect(&fixture), 0, "flagged once");
}

#[test]
fn no_hooks_and_no_transcript_writes_for_three_minutes_is_silent() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Think", "general-purpose");
    fixture.event_kinds();

    fixture.advance(MINUTE * 2);
    fixture.transcripts.written(
        agent_transcript(AGENT),
        Timestamp::from_millis(START + 2 * 60_000),
    );
    assert_eq!(detect(&fixture), 0);

    fixture.advance(MINUTE * 3);
    assert_eq!(detect(&fixture), 1);
    assert_eq!(
        status(&fixture),
        json!({ "state": "silent", "since": (START + 2 * 60_000) as f64 })
    );
    assert_eq!(fixture.event_kinds(), ["stalled"]);
}

#[test]
fn a_silent_subagent_that_acts_again_is_running() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Think", "general-purpose");
    fixture.advance(MINUTE * 3);
    detect(&fixture);
    fixture.event_kinds();

    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Read",
        json!({ "file_path": "/repo/a.rs" }),
    )));
    assert_eq!(status(&fixture), json!({ "state": "running" }));
    assert_eq!(fixture.event_kinds(), ["updated"]);
}

#[test]
fn finished_subagents_are_never_flagged() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Done", "general-purpose");
    fixture.hook(ClaudeHook::SubagentStop {
        subagent: crate::fakes::subagent(AGENT, "general-purpose"),
        last_assistant_message: None,
        agent_transcript_path: None,
    });
    fixture.advance(MINUTE * 60);
    assert_eq!(detect(&fixture), 0);
    assert_eq!(status(&fixture), json!({ "state": "done" }));
}

/// Settings → General's thresholds, changeable while the app runs.
struct UserThresholds(std::sync::Mutex<agents::StallThresholds>);

impl agents::StallThresholdsSource for UserThresholds {
    fn current(&self) -> agents::StallThresholds {
        *self.0.lock().expect("lock")
    }
}

#[test]
fn the_thresholds_are_read_from_settings_on_every_check() {
    let thresholds = std::sync::Arc::new(UserThresholds(std::sync::Mutex::new(
        agents::StallThresholds {
            tool_after: MINUTE * 10,
            silent_after: MINUTE * 10,
        },
    )));
    let mut fixture = fixture_with(|ports| agents::wiring::AgentPorts {
        thresholds: thresholds.clone(),
        ..ports
    });
    fixture.launch("toolu_1", AGENT, "Tests", "general-purpose");
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "cargo build" }),
    )));
    fixture.event_kinds();

    fixture.advance(MINUTE * 6);
    assert_eq!(detect(&fixture), 0, "under the user's ten minutes");

    *thresholds.0.lock().expect("lock") = agents::StallThresholds {
        tool_after: MINUTE * 2,
        silent_after: MINUTE * 10,
    };
    assert_eq!(detect(&fixture), 1, "the new threshold applies at once");
    assert_eq!(fixture.event_kinds(), ["stalled"]);
}
