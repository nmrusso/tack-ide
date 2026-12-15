use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::domain::model::tool_call::ToolCall;
use crate::domain::types::agent_launch::AgentLaunch;
use crate::domain::types::agent_status::AgentStatus;

const MINUTE: i64 = 60_000;
const T: StallThresholds = StallThresholds::DEFAULT;

fn at(minutes: i64) -> Timestamp {
    Timestamp::from_millis(5_000_000 + minutes * MINUTE)
}

fn id(raw: &str) -> AgentId {
    AgentId::parse(raw).expect("id")
}

fn agent(raw: &str, agent_type: Option<&str>) -> AgentRef {
    AgentRef {
        id: id(raw),
        agent_type: agent_type.map(str::to_owned),
        transcript: Some(PathBuf::from(format!("/t/agent-{raw}.jsonl"))),
        launch: None,
    }
}

/// `agent` with the launch Claude recorded for it (`agent-<id>.meta.json`).
fn recorded(raw: &str, tool_use_id: &str, description: &str) -> AgentRef {
    AgentRef {
        launch: Some(AgentLaunch {
            tool_use_id: tool_use_id.to_owned(),
            description: Some(description.to_owned()),
            agent_type: Some("general-purpose".to_owned()),
        }),
        ..agent(raw, Some("general-purpose"))
    }
}

fn pending_ids(agents: &SessionAgents) -> Vec<&str> {
    agents
        .pending_launches()
        .iter()
        .filter_map(|launch| launch.tool_use_id.as_deref())
        .collect()
}

#[test]
fn a_subagent_whose_launch_claude_recorded_takes_exactly_that_launch() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(
        launch("toolu_1", "First", Some("general-purpose")),
        at(0),
        &T,
    );
    agents.record(
        launch("toolu_2", "Second", Some("general-purpose")),
        at(0),
        &T,
    );

    agents.record(
        AgentSignal::Started(recorded("a2", "toolu_2", "Second")),
        at(0),
        &T,
    );

    let run = agents.run(&id("a2")).expect("run");
    assert_eq!(run.description(), Some("Second"));
    assert_eq!(run.launched_by(), Some("toolu_2"));
    assert!(agents.knows_launch_of(&id("a2")));
    assert_eq!(pending_ids(&agents), ["toolu_1"]);
}

#[test]
fn a_launch_recorded_after_the_start_corrects_the_guess() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(
        launch("toolu_1", "First", Some("general-purpose")),
        at(0),
        &T,
    );
    agents.record(
        launch("toolu_2", "Second", Some("general-purpose")),
        at(0),
        &T,
    );
    agents.record(
        AgentSignal::Started(agent("a2", Some("general-purpose"))),
        at(0),
        &T,
    );
    assert_eq!(
        agents.run(&id("a2")).and_then(AgentRun::description),
        Some("First"),
        "the oldest launch of its type, a guess"
    );
    assert!(!agents.knows_launch_of(&id("a2")));

    agents.record(
        AgentSignal::ToolStarted {
            agent: recorded("a2", "toolu_2", "Second"),
            tool_use_id: Some("t1".to_owned()),
            call: bash("ls"),
            worktree: None,
        },
        at(1),
        &T,
    );

    let run = agents.run(&id("a2")).expect("run");
    assert_eq!(run.description(), Some("Second"));
    assert!(agents.knows_launch_of(&id("a2")));
    assert_eq!(pending_ids(&agents), ["toolu_1"], "the guess is free again");
}

#[test]
fn a_recorded_launch_never_heard_of_still_describes_the_subagent() {
    let mut agents = SessionAgents::new(SessionId::new());

    agents.record(
        AgentSignal::Started(recorded("a1", "toolu_9", "Count files")),
        at(0),
        &T,
    );

    let run = agents.run(&id("a1")).expect("run");
    assert_eq!(run.description(), Some("Count files"));
    assert_eq!(run.parent(), &AgentParent::Session);
}

#[test]
fn a_failed_agent_call_fails_the_subagent_it_launched() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(
        launch("toolu_1", "First", Some("general-purpose")),
        at(0),
        &T,
    );
    agents.record(
        launch("toolu_2", "Second", Some("general-purpose")),
        at(0),
        &T,
    );
    agents.record(
        AgentSignal::Started(recorded("a1", "toolu_1", "First")),
        at(0),
        &T,
    );

    let events = agents.record(
        AgentSignal::LaunchFailed {
            tool_use_id: "toolu_1".to_owned(),
            error: Some("boom".to_owned()),
            interrupted: false,
        },
        at(1),
        &T,
    );
    agents.record(
        AgentSignal::LaunchFailed {
            tool_use_id: "toolu_2".to_owned(),
            error: None,
            interrupted: true,
        },
        at(1),
        &T,
    );

    assert_eq!(kinds(&events), ["finished"]);
    let run = agents.run(&id("a1")).expect("run");
    assert_eq!(
        run.status(),
        &AgentStatus::Failed {
            reason: "boom".to_owned()
        }
    );
    assert_eq!(run.finished_at(), Some(at(1)));
    assert!(
        agents.pending_launches().is_empty(),
        "a failed call launches nothing"
    );
}

#[test]
fn an_interrupted_agent_call_fails_its_subagent_as_interrupted() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(
        AgentSignal::Started(recorded("a1", "toolu_1", "First")),
        at(0),
        &T,
    );

    agents.record(
        AgentSignal::LaunchFailed {
            tool_use_id: "toolu_1".to_owned(),
            error: Some("ignored".to_owned()),
            interrupted: true,
        },
        at(1),
        &T,
    );

    assert_eq!(
        agents.run(&id("a1")).map(AgentRun::status),
        Some(&AgentStatus::Failed {
            reason: SessionAgents::INTERRUPTED.to_owned()
        })
    );
}

fn launch(tool_use_id: &str, description: &str, agent_type: Option<&str>) -> AgentSignal {
    AgentSignal::LaunchRequested {
        tool_use_id: Some(tool_use_id.to_owned()),
        description: Some(description.to_owned()),
        agent_type: agent_type.map(str::to_owned),
        by: None,
    }
}

fn bash(command: &str) -> ToolCall {
    ToolCall::new("Bash", &json!({ "command": command }))
}

fn kinds(events: &[AgentEvent]) -> Vec<&'static str> {
    events.iter().map(AgentEvent::kind).collect()
}

#[test]
fn a_started_subagent_takes_the_description_of_its_launch() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(
        launch("toolu_1", "Count files", Some("general-purpose")),
        at(0),
        &T,
    );
    let events = agents.record(
        AgentSignal::Started(agent("a1", Some("general-purpose"))),
        at(0),
        &T,
    );

    assert_eq!(kinds(&events), ["started"]);
    let run = agents.run(&id("a1")).expect("run");
    assert_eq!(run.description(), Some("Count files"));
    assert_eq!(run.parent(), &AgentParent::Session);
    assert!(agents.pending_launches().is_empty());
}

#[test]
fn parallel_launches_match_in_order_and_by_type() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "First explore", Some("Explore")), at(0), &T);
    agents.record(launch("t2", "A plan", Some("Plan")), at(0), &T);
    agents.record(launch("t3", "Second explore", Some("Explore")), at(0), &T);

    agents.record(AgentSignal::Started(agent("b", Some("Plan"))), at(0), &T);
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);
    agents.record(AgentSignal::Started(agent("c", Some("Explore"))), at(0), &T);

    let description = |raw| agents.run(&id(raw)).and_then(AgentRun::description);
    assert_eq!(description("a"), Some("First explore"));
    assert_eq!(description("b"), Some("A plan"));
    assert_eq!(description("c"), Some("Second explore"));
}

#[test]
fn a_launch_without_a_type_is_the_default_subagent() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "Default one", None), at(0), &T);
    agents.record(
        AgentSignal::Started(agent("a", Some("general-purpose"))),
        at(0),
        &T,
    );
    let run = agents.run(&id("a")).expect("run");
    assert_eq!(run.description(), Some("Default one"));
    assert_eq!(run.agent_type(), Some("general-purpose"));
}

#[test]
fn a_subagent_of_another_type_does_not_take_a_typed_launch() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "Plan it", Some("Plan")), at(0), &T);
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);
    assert_eq!(agents.run(&id("a")).and_then(AgentRun::description), None);
    assert_eq!(agents.pending_launches().len(), 1);
}

#[test]
fn a_launch_from_a_subagent_makes_a_nested_run() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("outer", None)), at(0), &T);
    agents.record(
        AgentSignal::LaunchRequested {
            tool_use_id: Some("t9".to_owned()),
            description: Some("Inner".to_owned()),
            agent_type: None,
            by: Some(id("outer")),
        },
        at(1),
        &T,
    );
    agents.record(AgentSignal::Started(agent("inner", None)), at(1), &T);
    assert_eq!(
        agents.run(&id("inner")).map(AgentRun::parent),
        Some(&AgentParent::Agent(id("outer")))
    );
}

#[test]
fn launches_that_never_started_are_dropped() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "Returned", None), at(0), &T);
    agents.record(
        AgentSignal::LaunchEnded {
            tool_use_id: "t1".to_owned(),
        },
        at(1),
        &T,
    );
    assert!(agents.pending_launches().is_empty());

    agents.record(launch("t2", "Denied", None), at(2), &T);
    agents.record(
        AgentSignal::LaunchRequested {
            tool_use_id: Some("t3".to_owned()),
            description: Some("Nested".to_owned()),
            agent_type: None,
            by: Some(id("x")),
        },
        at(2),
        &T,
    );
    agents.record(AgentSignal::TurnEnded, at(3), &T);
    let left: Vec<_> = agents
        .pending_launches()
        .iter()
        .filter_map(|launch| launch.description.as_deref())
        .collect();
    assert_eq!(left, ["Nested"], "only the main agent's turn ended");
}

#[test]
fn a_tool_call_in_a_worktree_makes_it_the_subagents_active_one() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    let tool = |worktree: Option<&str>| AgentSignal::ToolStarted {
        agent: agent("a", None),
        tool_use_id: None,
        call: bash("cargo test"),
        worktree: worktree.map(PathBuf::from),
    };

    agents.record(tool(Some("/r/.claude/worktrees/x")), at(1), &T);
    agents.record(tool(None), at(2), &T);

    assert_eq!(
        agents.run(&id("a")).and_then(AgentRun::active_worktree),
        Some(Path::new("/r/.claude/worktrees/x")),
        "a call outside every worktree leaves it"
    );
}

#[test]
fn tool_signals_update_the_run() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    let events = agents.record(
        AgentSignal::ToolStarted {
            agent: agent("a", None),
            tool_use_id: Some("t1".to_owned()),
            call: bash("ls"),
            worktree: None,
        },
        at(1),
        &T,
    );
    assert_eq!(kinds(&events), ["updated"]);
    let run = agents.run(&id("a")).expect("run");
    assert_eq!(run.current_tool().map(|tool| &tool.call), Some(&bash("ls")));

    let events = agents.record(
        AgentSignal::ToolFinished {
            agent: agent("a", None),
            tool_use_id: Some("t1".to_owned()),
            tool_name: "Bash".to_owned(),
        },
        at(1),
        &T,
    );
    assert_eq!(kinds(&events), ["updated"]);
    assert_eq!(agents.run(&id("a")).and_then(AgentRun::current_tool), None);
}

#[test]
fn a_subagent_first_heard_of_through_a_tool_starts_then() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "Late", None), at(0), &T);
    let events = agents.record(
        AgentSignal::ToolStarted {
            agent: agent("a", None),
            tool_use_id: None,
            call: bash("ls"),
            worktree: None,
        },
        at(1),
        &T,
    );
    assert_eq!(kinds(&events), ["started", "updated"]);
    assert_eq!(
        agents.run(&id("a")).and_then(AgentRun::description),
        Some("Late")
    );

    let again = agents.record(AgentSignal::Started(agent("a", Some("Plan"))), at(1), &T);
    assert!(again.is_empty(), "a known subagent does not start twice");
    assert_eq!(agents.runs().len(), 1);
    assert_eq!(
        agents.run(&id("a")).and_then(AgentRun::agent_type),
        Some("Plan")
    );
}

#[test]
fn a_stop_finishes_the_run_once() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    let stop = AgentSignal::Stopped {
        agent: agent("a", None),
        last_message: Some("done".to_owned()),
    };
    assert_eq!(kinds(&agents.record(stop.clone(), at(1), &T)), ["finished"]);
    assert!(agents.record(stop, at(2), &T).is_empty());
    let run = agents.run(&id("a")).expect("run");
    assert_eq!(run.status(), &AgentStatus::Done);
    assert_eq!(run.last_message(), Some("done"));
}

#[test]
fn the_session_ending_fails_what_still_runs() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    agents.record(AgentSignal::Started(agent("b", None)), at(0), &T);
    agents.record(
        AgentSignal::Stopped {
            agent: agent("b", None),
            last_message: None,
        },
        at(1),
        &T,
    );
    agents.record(launch("t1", "Never", None), at(1), &T);

    let events = agents.record(AgentSignal::SessionEnded, at(2), &T);
    assert_eq!(kinds(&events), ["finished"]);
    assert_eq!(
        agents.run(&id("a")).map(AgentRun::status),
        Some(&AgentStatus::Failed {
            reason: SessionAgents::SESSION_ENDED.to_owned()
        })
    );
    assert!(agents.pending_launches().is_empty());
    assert!(!agents.has_active_runs());
}

#[test]
fn review_flags_stalls_and_silences_once() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("tool", None)), at(0), &T);
    agents.record(AgentSignal::Started(agent("quiet", None)), at(0), &T);
    agents.record(
        AgentSignal::ToolStarted {
            agent: agent("tool", None),
            tool_use_id: None,
            call: bash("pnpm test"),
            worktree: None,
        },
        at(0),
        &T,
    );

    let no_writes = |_: &Path| None;
    assert_eq!(kinds(&agents.review(at(3), &T, no_writes)), ["stalled"]);
    assert!(agents.run(&id("quiet")).is_some_and(AgentRun::is_silent));

    assert_eq!(kinds(&agents.review(at(5), &T, no_writes)), ["stalled"]);
    assert!(agents.run(&id("tool")).is_some_and(AgentRun::is_stalled));

    assert!(agents.review(at(20), &T, no_writes).is_empty());
}

#[test]
fn review_reads_the_transcript_writes() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    let written = |path: &Path| (path == Path::new("/t/agent-a.jsonl")).then_some(at(2));

    assert!(agents.review(at(4), &T, written).is_empty());
    assert_eq!(
        agents.run(&id("a")).map(AgentRun::last_activity_at),
        Some(at(2))
    );

    let events = agents.review(at(5), &T, written);
    assert_eq!(kinds(&events), ["stalled"]);
}

#[test]
fn activity_after_a_silence_is_an_update() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    agents.review(at(3), &T, |_| None);
    let events = agents.review(at(4), &T, |_| Some(at(4)));
    assert_eq!(kinds(&events), ["updated"]);
    assert_eq!(
        agents.run(&id("a")).map(AgentRun::status),
        Some(&AgentStatus::Running)
    );
}

#[test]
fn a_report_fired_before_the_last_one_applied_is_stale() {
    let mut agents = SessionAgents::new(SessionId::new());
    let fired = |millis: i64, seq: u32| HookStamp {
        fired_at: Timestamp::from_millis(millis),
        seq,
    };

    assert!(agents.takes_report(fired(10, 5)));
    assert!(!agents.takes_report(fired(10, 4)));
    assert!(!agents.takes_report(fired(9, 9)));
    assert!(
        agents.takes_report(fired(10, 5)),
        "the same one again is not older"
    );
    assert!(agents.takes_report(fired(11, 0)));
}

#[test]
fn a_report_slightly_older_than_the_last_is_stale_but_a_clock_step_back_is_not() {
    let mut agents = SessionAgents::new(SessionId::new());
    let fired = |seconds: i64| HookStamp {
        fired_at: Timestamp::from_millis(seconds * 1_000),
        seq: 0,
    };

    assert!(agents.takes_report(fired(1_000)));
    assert!(
        !agents.takes_report(fired(998)),
        "frames out of order: stale"
    );
    assert!(
        agents.takes_report(fired(1_000 - 3_600)),
        "the clock went back an hour: not stale"
    );
    assert!(
        agents.takes_report(fired(1_000 - 3_599)),
        "ordered from the step on"
    );
    assert!(
        !agents.takes_report(fired(1_000 - 3_600)),
        "the step is the new last report"
    );
}

fn stopped(agent: AgentRef) -> AgentSignal {
    AgentSignal::Stopped {
        agent,
        last_message: Some("Summary".to_owned()),
    }
}

fn listed(agents: &SessionAgents) -> Vec<&str> {
    agents.listed_runs().map(|run| run.id().as_str()).collect()
}

#[test]
fn a_stop_of_an_unknown_untyped_unrecorded_subagent_is_claudes_own_run() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(launch("t1", "Pending", None), at(0), &T);

    let events = agents.record(stopped(agent("compact", None)), at(1), &T);

    assert!(events.is_empty(), "{events:?}");
    assert!(agents.runs().is_empty());
    assert_eq!(pending_ids(&agents), ["t1"], "it takes no pending launch");
}

#[test]
fn a_stop_of_a_known_or_typed_or_recorded_subagent_still_counts() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("known", None)), at(0), &T);
    agents.record(stopped(agent("known", None)), at(1), &T);
    agents.record(stopped(agent("typed", Some("Explore"))), at(1), &T);
    agents.record(stopped(recorded("rec", "t9", "Recorded")), at(1), &T);

    assert_eq!(listed(&agents), ["known", "typed", "rec"]);
    assert!(agents.runs().iter().all(AgentRun::has_ended));
}

#[test]
fn clearing_a_finished_subagent_hides_it_and_reports_it_once() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);
    agents.record(AgentSignal::Started(agent("b", Some("Explore"))), at(0), &T);
    agents.record(stopped(agent("a", Some("Explore"))), at(1), &T);

    let events = agents.dismiss(&id("a"), at(2)).expect("cleared");

    assert_eq!(kinds(&events), ["dismissed"]);
    assert_eq!(listed(&agents), ["b"]);
    assert!(
        agents
            .dismiss(&id("a"), at(3))
            .expect("cleared already")
            .is_empty(),
        "clearing again changes nothing"
    );
}

#[test]
fn a_running_or_unknown_subagent_cannot_be_cleared() {
    let session = SessionId::new();
    let mut agents = SessionAgents::new(session);
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);

    let running = agents.dismiss(&id("a"), at(1));
    assert!(
        matches!(
            &running,
            Err(AgentError::AgentStillRunning { session: of, agent }) if *of == session && *agent == id("a")
        ),
        "{running:?}"
    );
    let unknown = agents.dismiss(&id("nope"), at(1));
    assert!(
        matches!(
            &unknown,
            Err(AgentError::AgentNotFound { session: of, agent }) if *of == session && *agent == id("nope")
        ),
        "{unknown:?}"
    );
    assert_eq!(listed(&agents), ["a"]);
}

#[test]
fn clearing_the_finished_ones_keeps_the_running_ones() {
    let mut agents = SessionAgents::new(SessionId::new());
    for raw in ["done", "failed", "running", "cleared"] {
        agents.record(AgentSignal::Started(agent(raw, Some("Explore"))), at(0), &T);
    }
    agents.record(stopped(agent("done", None)), at(1), &T);
    agents.record(stopped(agent("cleared", None)), at(1), &T);
    agents.dismiss(&id("cleared"), at(1)).expect("cleared");
    agents.runs[1].fail("boom", at(1));

    let events = agents.dismiss_finished(at(2));

    let cleared: Vec<_> = events
        .iter()
        .map(|event| event.run().id().as_str())
        .collect();
    assert_eq!(cleared, ["done", "failed"]);
    assert_eq!(kinds(&events), ["dismissed", "dismissed"]);
    assert_eq!(listed(&agents), ["running"]);
}

#[test]
fn a_cleared_subagent_is_no_longer_reported() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);
    agents.record(stopped(agent("a", None)), at(1), &T);
    agents.dismiss(&id("a"), at(2)).expect("cleared");

    let late = agents.record(
        AgentSignal::ToolFinished {
            agent: recorded("a", "t1", "Late record"),
            tool_use_id: Some("t2".to_owned()),
            tool_name: "Bash".to_owned(),
        },
        at(3),
        &T,
    );

    assert!(late.is_empty(), "{late:?}");
    assert_eq!(listed(&agents), Vec::<&str>::new());
}

fn bash_started(agent: AgentRef, tool_use_id: &str) -> AgentSignal {
    AgentSignal::ToolStarted {
        agent,
        tool_use_id: Some(tool_use_id.to_owned()),
        call: ToolCall {
            name: "Bash".to_owned(),
            summary: "pnpm test".to_owned(),
        },
        worktree: None,
    }
}

fn waiting(raw: &str, since: Timestamp) -> WaitingAgent {
    WaitingAgent {
        agent_id: id(raw),
        since,
    }
}

fn status(agents: &SessionAgents, raw: &str) -> AgentStatus {
    agents.run(&id(raw)).expect("run").status().clone()
}

#[test]
fn an_ended_subagent_that_starts_again_is_running_with_nothing_of_its_end_left() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", Some("Explore"))), at(0), &T);
    agents.record(stopped(agent("a", None)), at(1), &T);

    let events = agents.record(AgentSignal::Started(agent("a", None)), at(5), &T);

    assert_eq!(kinds(&events), ["started"]);
    let run = agents.run(&id("a")).expect("run");
    assert_eq!(run.status(), &AgentStatus::Running);
    assert_eq!(run.finished_at(), None);
    assert_eq!(run.last_message(), None);
    assert_eq!(run.started_at(), at(0));
    assert_eq!(agents.runs().len(), 1);
}

#[test]
fn a_cleared_subagent_that_starts_a_tool_is_listed_again_with_its_worktree() {
    let mut agents = SessionAgents::new(SessionId::new());
    let mut first = bash_started(agent("a", Some("Explore")), "t1");
    first.attribute_to(Path::new("/repo/wt"));
    agents.record(first, at(0), &T);
    agents.record(stopped(agent("a", None)), at(1), &T);
    agents.dismiss(&id("a"), at(2)).expect("cleared");

    let events = agents.record(bash_started(agent("a", None), "t2"), at(5), &T);

    assert_eq!(kinds(&events), ["started", "updated"]);
    assert_eq!(listed(&agents), ["a"]);
    let run = agents.run(&id("a")).expect("run");
    assert_eq!(run.active_worktree(), Some(Path::new("/repo/wt")));
    assert_eq!(
        run.current_tool()
            .and_then(|tool| tool.tool_use_id.as_deref()),
        Some("t2")
    );
}

#[test]
fn a_tool_that_only_finished_does_not_bring_an_ended_subagent_back() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(bash_started(agent("a", None), "t1"), at(0), &T);
    agents.record(stopped(agent("a", None)), at(1), &T);

    let events = agents.record(
        AgentSignal::ToolFinished {
            agent: agent("a", None),
            tool_use_id: Some("t1".to_owned()),
            tool_name: "Bash".to_owned(),
        },
        at(2),
        &T,
    );

    assert!(events.is_empty(), "{events:?}");
    assert_eq!(status(&agents, "a"), AgentStatus::Done);
}

#[test]
fn a_waiting_subagent_is_never_stalled_and_counts_again_from_its_answer() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(bash_started(agent("a", None), "t1"), at(0), &T);

    let asked = agents.wait_for_user(vec![waiting("a", at(0))], at(0), &T);
    assert_eq!(kinds(&asked), ["waiting"]);
    assert!(agents.review(at(50), &T, |_| None).is_empty());
    assert_eq!(status(&agents, "a"), AgentStatus::Waiting { since: at(0) });

    let answered = agents.wait_for_user(Vec::new(), at(50), &T);
    assert_eq!(kinds(&answered), ["updated"]);
    assert_eq!(status(&agents, "a"), AgentStatus::Running);
    assert!(agents.review(at(54), &T, |_| None).is_empty());
    assert_eq!(kinds(&agents.review(at(55), &T, |_| None)), ["stalled"]);
    assert!(
        matches!(status(&agents, "a"), AgentStatus::Stalled { since, .. } if since == at(50)),
        "{:?}",
        status(&agents, "a")
    );
}

#[test]
fn a_waiting_subagent_without_a_tool_is_never_silent_and_counts_again_from_its_answer() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    agents.wait_for_user(vec![waiting("a", at(1))], at(1), &T);

    assert!(agents.review(at(50), &T, |_| None).is_empty());
    agents.wait_for_user(Vec::new(), at(50), &T);

    assert!(agents.review(at(52), &T, |_| None).is_empty());
    assert_eq!(kinds(&agents.review(at(53), &T, |_| None)), ["stalled"]);
    assert_eq!(status(&agents, "a"), AgentStatus::Silent { since: at(50) });
}

#[test]
fn a_request_wins_over_a_stall() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(bash_started(agent("a", None), "t1"), at(0), &T);
    agents.review(at(6), &T, |_| None);

    let events = agents.wait_for_user(vec![waiting("a", at(6))], at(6), &T);

    assert_eq!(kinds(&events), ["waiting"]);
    assert_eq!(status(&agents, "a"), AgentStatus::Waiting { since: at(6) });
}

#[test]
fn it_waits_since_its_first_request_until_none_is_left() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(bash_started(agent("a", None), "t1"), at(0), &T);
    agents.record(bash_started(agent("b", None), "t2"), at(0), &T);
    agents.wait_for_user(vec![waiting("a", at(1))], at(1), &T);

    // The first one is answered, a second one still waits; `b` is another subagent.
    let still = agents.wait_for_user(vec![waiting("a", at(2))], at(3), &T);
    assert!(still.is_empty(), "{still:?}");
    // Its other tools go on meanwhile: it still waits.
    agents.record(bash_started(agent("a", None), "t3"), at(3), &T);
    assert_eq!(status(&agents, "a"), AgentStatus::Waiting { since: at(1) });
    assert_eq!(status(&agents, "b"), AgentStatus::Running);

    assert_eq!(
        kinds(&agents.wait_for_user(Vec::new(), at(4), &T)),
        ["updated"]
    );
}

#[test]
fn a_request_known_before_its_subagent_makes_it_wait_once_it_is_heard_of() {
    let mut agents = SessionAgents::new(SessionId::new());
    let unknown = agents.wait_for_user(vec![waiting("a", at(1))], at(1), &T);
    assert!(unknown.is_empty(), "{unknown:?}");

    let events = agents.record(bash_started(agent("a", None), "t1"), at(1), &T);

    assert_eq!(kinds(&events), ["started", "waiting", "updated"]);
    assert_eq!(status(&agents, "a"), AgentStatus::Waiting { since: at(1) });
}

#[test]
fn an_ended_subagent_waits_for_nothing() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(bash_started(agent("a", None), "t1"), at(0), &T);
    agents.wait_for_user(vec![waiting("a", at(0))], at(0), &T);

    assert_eq!(
        kinds(&agents.record(stopped(agent("a", None)), at(1), &T)),
        ["finished"]
    );
    assert_eq!(status(&agents, "a"), AgentStatus::Done);
    let settled = agents.wait_for_user(Vec::new(), at(1), &T);
    assert!(settled.is_empty(), "{settled:?}");
}

#[test]
fn a_resumed_subagent_whose_request_waits_is_waiting() {
    let mut agents = SessionAgents::new(SessionId::new());
    agents.record(AgentSignal::Started(agent("a", None)), at(0), &T);
    agents.record(stopped(agent("a", None)), at(1), &T);
    agents.wait_for_user(vec![waiting("a", at(5))], at(5), &T);

    let events = agents.record(bash_started(agent("a", None), "t1"), at(5), &T);

    assert_eq!(kinds(&events), ["started", "waiting", "updated"]);
    assert_eq!(status(&agents, "a"), AgentStatus::Waiting { since: at(5) });
}
