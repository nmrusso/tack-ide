use providers::{
    ClaudeHook, ClaudeSubagent, CodexNotification, CodexNotifyEvent, ProviderActivity,
};
use serde_json::{Value, json};

use crate::fakes::{
    AGENT, MINUTE, START, agent_tool, agent_transcript, fixture, reported, subagent, tool_in,
};

fn status(view: &agents::AgentRunView) -> Value {
    serde_json::to_value(&view.status).expect("status json")
}

#[test]
fn a_launched_subagent_shows_its_type_and_description() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Contar archivos .txt", "general-purpose");

    let agent = fixture.only_agent();
    assert_eq!(agent.id, AGENT);
    assert_eq!(agent.session_id, fixture.session.to_string());
    assert_eq!(agent.parent_id, None);
    assert_eq!(agent.agent_type.as_deref(), Some("general-purpose"));
    assert_eq!(agent.description.as_deref(), Some("Contar archivos .txt"));
    assert!((agent.started_at - START as f64).abs() < f64::EPSILON);
    assert!(agent.has_transcript);
    assert_eq!(status(&agent), json!({ "state": "running" }));
    assert_eq!(fixture.event_kinds(), ["started"]);
}

#[test]
fn its_tools_show_as_the_current_tool_with_a_summary_and_count() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.advance(MINUTE);
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "shopt -s nullglob && echo *.txt", "description": "Count" }),
    )));

    let agent = fixture.only_agent();
    let tool = agent.current_tool.expect("a tool runs");
    assert_eq!(tool.name, "Bash");
    assert_eq!(tool.summary, "shopt -s nullglob && echo *.txt");
    assert!((tool.since - (START + 60_000) as f64).abs() < f64::EPSILON);
    assert_eq!(agent.tool_count, 1);

    fixture.hook(ClaudeHook::PostToolUse {
        tool: tool_in(AGENT, "toolu_2", "Bash", json!({ "command": "x" })),
        duration_ms: Some(39),
        agent: None,
    });
    let agent = fixture.only_agent();
    assert_eq!(agent.current_tool, None);
    assert_eq!(agent.tool_count, 1);
    assert_eq!(fixture.event_kinds(), ["started", "updated", "updated"]);
}

#[test]
fn a_stop_finishes_it_with_its_last_message() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.advance(MINUTE);
    fixture.hook(ClaudeHook::SubagentStop {
        subagent: subagent(AGENT, "general-purpose"),
        last_assistant_message: Some("Hay **2** archivos".to_owned()),
        agent_transcript_path: Some(agent_transcript(AGENT)),
    });
    fixture.hook(ClaudeHook::PostToolUse {
        tool: agent_tool("toolu_1", "Count", "general-purpose", None),
        duration_ms: Some(5233),
        agent: None,
    });

    let agent = fixture.only_agent();
    assert_eq!(status(&agent), json!({ "state": "done" }));
    assert_eq!(agent.last_message.as_deref(), Some("Hay **2** archivos"));
    assert_eq!(agent.finished_at, Some((START + 60_000) as f64));
    assert_eq!(fixture.event_kinds(), ["started", "finished"]);
}

#[test]
fn the_session_ending_fails_running_subagents() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.hook(ClaudeHook::SessionEnd {
        reason: Some("prompt_input_exit".to_owned()),
    });
    assert_eq!(
        status(&fixture.only_agent()),
        json!({ "state": "failed", "reason": "session ended" })
    );
    assert_eq!(fixture.event_kinds(), ["started", "finished"]);
}

#[test]
fn a_subagent_launched_by_a_subagent_is_nested_under_it() {
    let fixture = fixture();
    fixture.launch("toolu_1", "outer1", "Outer", "general-purpose");
    fixture.hook(ClaudeHook::PreToolUse(agent_tool(
        "toolu_2",
        "Inner",
        "Explore",
        Some(subagent("outer1", "general-purpose")),
    )));
    fixture.hook(ClaudeHook::SubagentStart(subagent("inner1", "Explore")));

    let agents = fixture.agents();
    assert_eq!(agents.len(), 2);
    assert_eq!(agents[1].id, "inner1");
    assert_eq!(agents[1].parent_id.as_deref(), Some("outer1"));
    assert_eq!(agents[1].description.as_deref(), Some("Inner"));
    assert_eq!(
        agents[0].tool_count, 1,
        "launching is a tool of the outer one"
    );
}

#[test]
fn hooks_of_the_main_agent_and_unknown_hooks_change_nothing() {
    let mut fixture = fixture();
    fixture.hook(ClaudeHook::UserPromptSubmit);
    fixture.hook(ClaudeHook::PreToolUse(providers::ClaudeToolUse {
        tool_name: "Bash".to_owned(),
        tool_use_id: Some("toolu_9".to_owned()),
        tool_input: json!({ "command": "ls" }),
        subagent: None,
        paths: Vec::new(),
    }));
    fixture.hook(ClaudeHook::Notification {
        message: None,
        notification_type: Some("permission_prompt".to_owned()),
    });
    fixture.hook(ClaudeHook::Stop {
        last_assistant_message: None,
    });
    fixture.hook(ClaudeHook::Other {
        event_name: "PreCompact".to_owned(),
    });
    assert!(fixture.agents().is_empty());
    assert!(fixture.event_kinds().is_empty());
}

#[test]
fn a_subagent_id_that_could_name_another_file_is_ignored() {
    let fixture = fixture();
    fixture.hook(ClaudeHook::SubagentStart(ClaudeSubagent {
        agent_id: "../../secrets".to_owned(),
        agent_type: None,
    }));
    assert!(fixture.agents().is_empty());
}

#[test]
fn codex_activity_has_no_subagents() {
    let fixture = fixture();
    let mut activity = reported(
        fixture.session,
        shared::Timestamp::from_millis(START),
        ClaudeHook::Stop {
            last_assistant_message: None,
        },
    );
    activity.activity = ProviderActivity::Codex(CodexNotifyEvent {
        thread_id: Some("thread-1".to_owned()),
        turn_id: Some("turn-1".to_owned()),
        cwd: None,
        notification: CodexNotification::AgentTurnComplete {
            last_assistant_message: Some("done".to_owned()),
        },
    });
    fixture
        .handlers
        .record_agent_activity
        .handle(agents::RecordAgentActivityCommand { activity });
    assert!(fixture.agents().is_empty());
}

#[test]
fn the_launch_claude_recorded_correlates_a_subagent_exactly() {
    let fixture = fixture();
    for (tool_use_id, description) in [("toolu_1", "First"), ("toolu_2", "Second")] {
        fixture.hook(ClaudeHook::PreToolUse(agent_tool(
            tool_use_id,
            description,
            "general-purpose",
            None,
        )));
    }
    fixture.transcripts.launched("a2", "toolu_2", "Second");

    fixture.hook(ClaudeHook::SubagentStart(subagent("a2", "general-purpose")));
    fixture.hook(ClaudeHook::SubagentStart(subagent("a1", "general-purpose")));

    let agents = fixture.agents();
    assert_eq!(agents[0].id, "a2");
    assert_eq!(agents[0].description.as_deref(), Some("Second"));
    assert_eq!(agents[1].description.as_deref(), Some("First"), "the guess");
}

#[test]
fn a_launch_recorded_after_the_start_corrects_the_description() {
    let mut fixture = fixture();
    for (tool_use_id, description) in [("toolu_1", "First"), ("toolu_2", "Second")] {
        fixture.hook(ClaudeHook::PreToolUse(agent_tool(
            tool_use_id,
            description,
            "general-purpose",
            None,
        )));
    }
    fixture.hook(ClaudeHook::SubagentStart(subagent("a2", "general-purpose")));
    assert_eq!(fixture.only_agent().description.as_deref(), Some("First"));

    fixture.transcripts.launched("a2", "toolu_2", "Second");
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        "a2",
        "toolu_3",
        "Bash",
        json!({ "command": "ls" }),
    )));

    assert_eq!(fixture.only_agent().description.as_deref(), Some("Second"));
    assert_eq!(fixture.event_kinds(), ["started", "updated", "updated"]);
}

#[test]
fn the_recorded_launch_is_not_read_again_once_known() {
    let fixture = fixture();
    fixture.transcripts.launched(AGENT, "toolu_1", "Count");
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    let reads = fixture.transcripts.launch_reads();

    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "ls" }),
    )));

    assert_eq!(reads, 1);
    assert_eq!(fixture.transcripts.launch_reads(), reads);
}

#[test]
fn a_failed_tool_of_a_subagent_is_over() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.hook(ClaudeHook::PreToolUse(tool_in(
        AGENT,
        "toolu_2",
        "Bash",
        json!({ "command": "cat missing.txt" }),
    )));

    fixture.hook(ClaudeHook::PostToolUseFailure {
        tool: tool_in(
            AGENT,
            "toolu_2",
            "Bash",
            json!({ "command": "cat missing.txt" }),
        ),
        error: Some("Exit code 1".to_owned()),
        is_interrupt: false,
    });

    let agent = fixture.only_agent();
    assert_eq!(agent.current_tool, None);
    assert_eq!(status(&agent), json!({ "state": "running" }));
}

#[test]
fn an_interrupted_agent_call_fails_its_subagent() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");

    fixture.hook(ClaudeHook::PostToolUseFailure {
        tool: agent_tool("toolu_1", "Count", "general-purpose", None),
        error: None,
        is_interrupt: true,
    });

    assert_eq!(
        status(&fixture.only_agent()),
        json!({ "state": "failed", "reason": "interrupted" })
    );
    assert_eq!(fixture.event_kinds(), ["started", "finished"]);
}

/// Claude's own run (a conversation compaction) ends with a `SubagentStop` that no
/// `SubagentStart` preceded, with a blank `agent_type` and no `agent-<id>.meta.json`; its last
/// message is the compaction summary (synthetic, on the shape of `subagent_stop.json`).
fn internal_stop(agent: &str) -> ClaudeHook {
    ClaudeHook::SubagentStop {
        subagent: ClaudeSubagent {
            agent_id: agent.to_owned(),
            agent_type: Some(String::new()),
        },
        last_assistant_message: Some("Summary:\n1. Primary Request and Intent: …".to_owned()),
        agent_transcript_path: Some(agent_transcript(agent)),
    }
}

#[test]
fn claudes_own_runs_are_not_subagents() {
    let mut fixture = fixture();
    fixture.hook(ClaudeHook::PreToolUse(agent_tool(
        "toolu_1",
        "Count",
        "general-purpose",
        None,
    )));
    fixture.hook(internal_stop("acompact1"));

    assert!(fixture.agents().is_empty());
    assert!(fixture.event_kinds().is_empty());

    // The pending launch was left for its own subagent.
    fixture.hook(ClaudeHook::SubagentStart(subagent(
        AGENT,
        "general-purpose",
    )));
    assert_eq!(fixture.only_agent().description.as_deref(), Some("Count"));
}

#[test]
fn a_subagent_whose_launch_claude_recorded_counts_even_if_only_its_stop_is_heard() {
    let fixture = fixture();
    fixture
        .transcripts
        .launched("arecorded1", "toolu_9", "Recorded");
    fixture.hook(internal_stop("arecorded1"));

    let agent = fixture.only_agent();
    assert_eq!(agent.description.as_deref(), Some("Recorded"));
    assert_eq!(status(&agent), json!({ "state": "done" }));
}

#[test]
fn a_blank_type_or_description_names_nothing() {
    let fixture = fixture();
    fixture.hook(ClaudeHook::PreToolUse(agent_tool("toolu_1", " ", "", None)));
    fixture.hook(ClaudeHook::SubagentStart(ClaudeSubagent {
        agent_id: AGENT.to_owned(),
        agent_type: Some(String::new()),
    }));

    let agent = fixture.only_agent();
    assert_eq!(agent.agent_type, None);
    assert_eq!(agent.description, None);
}
