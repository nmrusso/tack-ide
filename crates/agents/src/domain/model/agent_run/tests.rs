use serde_json::json;

use super::*;

const MINUTE: i64 = 60_000;
const T: StallThresholds = StallThresholds::DEFAULT;

fn at(minutes: i64) -> Timestamp {
    Timestamp::from_millis(1_000_000 + minutes * MINUTE)
}

fn at_ms(millis: i64) -> Timestamp {
    Timestamp::from_millis(1_000_000 + millis)
}

fn agent() -> AgentRef {
    AgentRef {
        id: AgentId::parse("a1").expect("id"),
        agent_type: Some("general-purpose".to_owned()),
        transcript: None,
        launch: None,
    }
}

fn run() -> AgentRun {
    AgentRun::start(SessionId::new(), agent(), None, at(0))
}

fn bash(command: &str) -> ToolCall {
    ToolCall::new("Bash", &json!({ "command": command }))
}

#[test]
fn a_run_starts_running_with_what_its_launch_asked_for() {
    let parent = AgentId::parse("p1").expect("id");
    let launch = PendingLaunch {
        tool_use_id: Some("toolu_1".to_owned()),
        description: Some("Count files".to_owned()),
        agent_type: Some("Explore".to_owned()),
        parent: AgentParent::Agent(parent.clone()),
        requested_at: at(0),
    };
    let mut started = agent();
    started.agent_type = None;
    let run = AgentRun::start(SessionId::new(), started, Some(launch), at(1));

    assert_eq!(run.description(), Some("Count files"));
    assert_eq!(run.agent_type(), Some("Explore"));
    assert_eq!(run.parent(), &AgentParent::Agent(parent));
    assert_eq!(run.started_at(), at(1));
    assert_eq!(run.status(), &AgentStatus::Running);
    assert!(run.is_active());
}

#[test]
fn without_its_launch_the_parent_is_the_session() {
    let run = run();
    assert_eq!(run.parent(), &AgentParent::Session);
    assert_eq!(run.description(), None);
}

#[test]
fn a_tool_start_sets_the_current_tool_and_counts_it() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("pnpm test"), at(1), &T);

    let current = run.current_tool().expect("a tool runs");
    assert_eq!(current.call, bash("pnpm test"));
    assert_eq!(current.since, at(1));
    assert_eq!(run.tool_count(), 1);
    assert_eq!(run.last_activity_at(), at(1));
}

#[test]
fn a_tool_finish_clears_the_current_tool() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("ls"), at(1), &T);
    run.tool_finished(Some("t1"), "Bash", at(2), &T);
    assert_eq!(run.current_tool(), None);
    assert_eq!(run.tool_count(), 1);
    assert_eq!(run.last_activity_at(), at(2));
}

#[test]
fn without_an_id_the_oldest_call_of_that_tool_finishes() {
    let mut run = run();
    let read = ToolCall::new("Read", &json!({ "file_path": "/a" }));
    run.tool_started(None, bash("ls"), at_ms(0), &T);
    run.tool_started(None, read.clone(), at_ms(10), &T);
    run.tool_finished(None, "Bash", at_ms(20), &T);
    assert_eq!(run.current_tool().map(|tool| &tool.call), Some(&read));
}

#[test]
fn parallel_calls_are_kept_and_the_oldest_is_current() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("a"), at_ms(0), &T);
    run.tool_started(Some("t2".to_owned()), bash("b"), at_ms(500), &T);
    assert_eq!(run.current_tool().map(|tool| tool.since), Some(at_ms(0)));
    run.tool_finished(Some("t1"), "Bash", at_ms(900), &T);
    assert_eq!(run.current_tool().map(|tool| tool.since), Some(at_ms(500)));
    assert_eq!(run.tool_count(), 2);
}

#[test]
fn a_new_batch_drops_calls_whose_finish_never_came() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("fails"), at(1), &T);
    run.tool_started(Some("t2".to_owned()), bash("next"), at(2), &T);
    let current = run.current_tool().expect("a tool runs");
    assert_eq!(current.tool_use_id.as_deref(), Some("t2"));
}

#[test]
fn a_tool_running_longer_than_n_is_stalled_with_that_tool() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("pnpm test"), at(1), &T);

    assert!(!run.review(at(5), &T), "4 min is not 5");
    assert_eq!(run.status(), &AgentStatus::Running);

    assert!(run.review(at(6), &T));
    assert_eq!(
        run.status(),
        &AgentStatus::Stalled {
            tool: bash("pnpm test"),
            since: at(1)
        }
    );
    assert!(run.is_stalled());
    assert!(!run.review(at(40), &T), "still the same stall");
}

#[test]
fn a_running_tool_never_makes_it_silent() {
    let mut run = run();
    run.tool_started(None, bash("sleep 240"), at(0), &T);
    run.review(at(4), &T);
    assert_eq!(run.status(), &AgentStatus::Running);
}

#[test]
fn the_stall_ends_when_the_tool_returns() {
    let mut run = run();
    run.tool_started(Some("t1".to_owned()), bash("x"), at(0), &T);
    run.review(at(6), &T);
    run.tool_finished(Some("t1"), "Bash", at(7), &T);
    assert_eq!(run.status(), &AgentStatus::Running);
}

#[test]
fn no_hooks_and_no_transcript_writes_for_m_is_silent() {
    let mut run = run();
    assert!(!run.review(at(2), &T));
    assert!(run.review(at(3), &T));
    assert_eq!(run.status(), &AgentStatus::Silent { since: at(0) });
    assert!(run.is_silent());
}

#[test]
fn transcript_writes_keep_it_from_being_silent() {
    let mut run = run();
    run.transcript_written_at(at(2));
    assert!(!run.review(at(4), &T));
    assert_eq!(run.status(), &AgentStatus::Running);
    assert!(run.review(at(5), &T));
    assert_eq!(run.status(), &AgentStatus::Silent { since: at(2) });
}

#[test]
fn an_older_transcript_write_does_not_move_its_activity_back() {
    let mut run = run();
    run.transcript_written_at(at(2));
    run.transcript_written_at(at(1));
    assert_eq!(run.last_activity_at(), at(2));
}

#[test]
fn a_silent_run_runs_again_on_new_activity() {
    let mut run = run();
    run.review(at(4), &T);
    run.transcript_written_at(at(5));
    assert!(run.review(at(5), &T));
    assert_eq!(run.status(), &AgentStatus::Running);

    run.review(at(9), &T);
    run.tool_started(None, bash("ls"), at(10), &T);
    assert_eq!(run.status(), &AgentStatus::Running);
}

#[test]
fn finishing_keeps_the_last_message_and_ends_it() {
    let mut run = run();
    run.tool_started(None, bash("ls"), at(1), &T);
    run.finish(Some("2 files".to_owned()), at(2));

    assert_eq!(run.status(), &AgentStatus::Done);
    assert_eq!(run.last_message(), Some("2 files"));
    assert_eq!(run.finished_at(), Some(at(2)));
    assert_eq!(run.current_tool(), None);
    assert!(run.has_ended());
    assert!(!run.review(at(60), &T), "an ended run is never flagged");
}

#[test]
fn an_ended_run_changes_no_more() {
    let mut run = run();
    run.fail("session ended", at(1));
    run.tool_started(None, bash("ls"), at(2), &T);
    run.finish(Some("late".to_owned()), at(3));

    assert_eq!(
        run.status(),
        &AgentStatus::Failed {
            reason: "session ended".to_owned()
        }
    );
    assert_eq!(run.tool_count(), 0);
    assert_eq!(run.last_message(), None);
    assert_eq!(run.finished_at(), Some(at(1)));
}

#[test]
fn an_ended_run_can_be_cleared_once() {
    let mut run = run();
    run.finish(None, at(1));

    assert!(run.dismiss(at(2)).expect("cleared"));
    assert!(run.is_dismissed());
    assert_eq!(run.dismissed_at(), Some(at(2)));
    assert!(
        !run.dismiss(at(3)).expect("cleared already"),
        "clearing again changes nothing"
    );
    assert_eq!(run.dismissed_at(), Some(at(2)));
}

#[test]
fn a_running_run_cannot_be_cleared() {
    let mut run = run();
    run.tool_started(None, bash("ls"), at(1), &T);

    let refused = run.dismiss(at(2));
    assert!(
        matches!(
            &refused,
            Err(AgentError::AgentStillRunning { session, agent })
                if *session == run.session_id() && agent.as_str() == "a1"
        ),
        "{refused:?}"
    );
    assert!(!run.is_dismissed());
}

#[test]
fn its_label_is_the_description_else_the_type_else_the_id() {
    let mut started = agent();
    started.agent_type = None;
    assert_eq!(
        AgentRun::start(SessionId::new(), started, None, at(0)).label(),
        "a1"
    );
    assert_eq!(run().label(), "general-purpose");
    let launch = PendingLaunch {
        tool_use_id: None,
        description: Some("Count files".to_owned()),
        agent_type: None,
        parent: AgentParent::Session,
        requested_at: at(0),
    };
    let described = AgentRun::start(SessionId::new(), agent(), Some(launch), at(0));
    assert_eq!(described.label(), "Count files");
}

#[test]
fn it_knows_how_long_it_has_been_silent() {
    let mut run = run();
    assert_eq!(run.silent_for(at(1)), None);
    run.review(at(3), &T);
    assert_eq!(run.silent_for(at(12)), Some(Duration::from_secs(12 * 60)));
}

#[test]
fn learning_fills_in_the_type_and_the_transcript() {
    let mut started = agent();
    started.agent_type = None;
    let mut run = AgentRun::start(SessionId::new(), started, None, at(0));
    let mut later = agent();
    later.transcript = Some(PathBuf::from("/t/agent-a1.jsonl"));
    run.learn(&later);
    assert_eq!(run.agent_type(), Some("general-purpose"));
    assert_eq!(run.transcript(), Some(Path::new("/t/agent-a1.jsonl")));
}

#[test]
fn its_active_worktree_is_where_its_last_tool_call_in_one_worked() {
    let mut run = AgentRun::start(SessionId::new(), agent(), None, at(0));
    assert_eq!(run.active_worktree(), None);

    assert!(run.work_in(PathBuf::from("/r/.claude/worktrees/a")));
    assert!(
        !run.work_in(PathBuf::from("/r/.claude/worktrees/a")),
        "same one"
    );
    assert!(run.work_in(PathBuf::from("/r")));

    assert_eq!(run.active_worktree(), Some(Path::new("/r")));
}

#[test]
fn an_ended_subagent_keeps_the_worktree_it_had() {
    let mut run = AgentRun::start(SessionId::new(), agent(), None, at(0));
    run.work_in(PathBuf::from("/r/.claude/worktrees/a"));
    run.finish(None, at(1));

    assert!(!run.work_in(PathBuf::from("/r")));
    assert_eq!(
        run.active_worktree(),
        Some(Path::new("/r/.claude/worktrees/a"))
    );
}
