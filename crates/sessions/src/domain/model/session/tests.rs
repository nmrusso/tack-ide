use std::time::Duration;

use super::*;

use crate::domain::types::report_order::ReportOrder;
use crate::domain::types::wait_reason::WaitReason;
use crate::domain::types::worktree_kind::WorktreeKind;

const AT: Timestamp = Timestamp::from_millis(1_000);

const LATER: Timestamp = Timestamp::from_millis(2_000);

fn session(provider: ProviderKind) -> Session {
    let name = SessionName::new("Fix login").expect("valid");
    Session::create(
        ProjectId::new(),
        provider,
        PathBuf::from("/work/app"),
        name,
        LaunchOptions::default_for(provider),
        3,
        AT,
    )
    .expect("created")
    .0
}

fn running() -> Session {
    let mut session = session(ProviderKind::Claude);
    session.attach_terminal(TerminalRef::new("t1"), AT);
    session
}

fn exited(code: u32) -> SessionStatus {
    SessionStatus::Exited { code }
}

#[test]
fn a_set_entry_comes_back_as_a_new_open_session_awaiting_restore_in_its_conversation() {
    let mut saved = session(ProviderKind::Claude);
    saved.close(AT);
    let entry = SessionSetEntry::of(&saved);

    let (restored, created) = Session::from_set_entry(
        SessionId::new(),
        saved.project_id(),
        &entry,
        PathBuf::from("/work/app/.claude/worktrees/x"),
        7,
        LATER,
    );

    assert_ne!(restored.id(), saved.id());
    assert_eq!(created.session, restored.snapshot());
    assert!(restored.is_open());
    assert!(restored.was_interrupted());
    assert!(restored.is_awaiting_restore());
    assert_eq!(restored.restore_blocker(), None);
    assert_eq!(restored.provider_session_id(), saved.provider_session_id());
    assert_eq!(restored.name(), saved.name());
    assert_eq!(restored.launch_options(), saved.launch_options());
    assert_eq!(restored.cwd(), Path::new("/work/app/.claude/worktrees/x"));
    assert_eq!((restored.tab_order(), restored.created_at()), (7, LATER));
}

#[test]
fn a_set_entry_without_a_conversation_can_only_start_fresh() {
    let codex = session(ProviderKind::Codex);
    let entry = SessionSetEntry::of(&codex);
    assert!(!entry.resumes_conversation());

    let (mut restored, _) = Session::from_set_entry(
        SessionId::new(),
        codex.project_id(),
        &entry,
        PathBuf::from("/work/app"),
        0,
        LATER,
    );

    assert_eq!(
        restored.restore_blocker(),
        Some(RestoreBlocker::ProviderSessionUnknown)
    );
    assert!(restored.restart(LATER).is_ok(), "a new CLI session instead");
}

#[test]
fn a_new_session_is_starting_and_open_with_the_event_carrying_it() {
    let (session, created) = Session::create(
        ProjectId::new(),
        ProviderKind::Codex,
        PathBuf::from("/work/app"),
        SessionName::new("Codex 1").expect("valid"),
        LaunchOptions::default_for(ProviderKind::Codex),
        0,
        AT,
    )
    .expect("created");

    assert!(session.is_starting());
    assert!(session.is_open());
    assert_eq!(session.terminal(), None);
    assert_eq!(session.created_at(), AT);
    assert_eq!(created.session, session.snapshot());
}

#[test]
fn options_of_another_provider_are_refused_and_its_own_reach_its_launch() {
    let refused = Session::create(
        ProjectId::new(),
        ProviderKind::Claude,
        PathBuf::from("/work/app"),
        SessionName::new("Claude 1").expect("valid"),
        LaunchOptions::default_for(ProviderKind::Codex),
        0,
        AT,
    );
    assert!(matches!(
        refused,
        Err(SessionError::InvalidLaunchOptions(_))
    ));

    let mut session = session(ProviderKind::Codex);
    assert_eq!(
        session.launch(80, 24).options,
        LaunchOptions::default_for(ProviderKind::Codex)
    );
    session.attach_terminal(TerminalRef::new("t1"), AT);
    session.restart(LATER).expect("restartable");
    assert_eq!(
        session.launch(80, 24).options,
        LaunchOptions::default_for(ProviderKind::Codex),
        "a restart keeps them"
    );
}

#[test]
fn an_unnamed_session_gets_a_name_once() {
    let mut unnamed = Session::from_previous_run(SessionSnapshot {
        name: None,
        ..saved(SessionStatus::Running, None)
    });
    let name = SessionName::new("Claude 2").expect("valid");

    assert_eq!(
        unnamed.name_if_unnamed(name.clone()),
        Some(SessionRenamed {
            session_id: unnamed.id(),
            name: name.clone(),
        })
    );
    assert_eq!(unnamed.name_if_unnamed(name), None);
    assert_eq!(unnamed.name().map(SessionName::as_str), Some("Claude 2"));
}

#[test]
fn claude_gets_a_provider_session_id_and_codex_does_not() {
    assert!(
        session(ProviderKind::Claude)
            .provider_session_id()
            .is_some()
    );
    assert!(session(ProviderKind::Codex).provider_session_id().is_none());
}

#[test]
fn its_launch_carries_the_provider_cwd_ids_and_name() {
    let session = session(ProviderKind::Claude);

    let launch = session.launch(120, 40);

    assert_eq!(launch.session_id, session.id());
    assert_eq!(launch.provider, ProviderKind::Claude);
    assert_eq!(launch.cwd, PathBuf::from("/work/app"));
    assert_eq!(
        launch.provider_session_id.as_deref(),
        session.provider_session_id().map(ProviderSessionId::as_str)
    );
    assert_eq!(launch.name.as_deref(), Some("Fix login"));
    assert_eq!((launch.cols, launch.rows), (120, 40));
}

#[test]
fn attaching_its_terminal_makes_it_running() {
    let mut session = session(ProviderKind::Claude);

    let attachment = session.attach_terminal(TerminalRef::new("t1"), LATER);

    assert_eq!(
        attachment,
        TerminalAttachment::Attached(SessionStatusChanged {
            session_id: session.id(),
            status: SessionStatus::Running,
            terminal: Some(TerminalRef::new("t1")),
        })
    );
    assert!(session.is_running());
    assert_eq!(session.terminal(), Some(&TerminalRef::new("t1")));
    assert_eq!(session.last_active_at(), LATER);
}

#[test]
fn a_failed_launch_marks_it_failed() {
    let mut session = session(ProviderKind::Claude);

    let failure = LaunchFailure::ProviderNotInstalled {
        provider: ProviderKind::Claude,
    };

    let changed = session.fail_launch(failure.clone(), LATER);

    assert_eq!(
        changed.map(|changed| changed.status),
        Some(SessionStatus::Failed { failure })
    );
    assert!(session.has_failed());
}

#[test]
fn the_exit_of_its_terminal_marks_it_exited_with_the_code() {
    let mut session = running();

    let changed = session.change_status(exited(3), Some(&TerminalRef::new("t1")), LATER);

    assert_eq!(changed.map(|changed| changed.status), Some(exited(3)));
    assert!(session.has_exited());
}

#[test]
fn the_exit_of_another_terminal_is_ignored() {
    let mut session = running();

    let changed = session.change_status(exited(3), Some(&TerminalRef::new("other")), LATER);

    assert_eq!(changed, None);
    assert!(session.is_running());
}

#[test]
fn an_exit_that_arrives_before_the_start_finishes_is_kept() {
    let mut session = session(ProviderKind::Claude);
    let terminal = TerminalRef::new("t1");

    let changed = session.change_status(exited(0), Some(&terminal), LATER);
    let attachment = session.attach_terminal(terminal.clone(), LATER);

    assert_eq!(changed.map(|changed| changed.status), Some(exited(0)));
    assert_eq!(attachment, TerminalAttachment::AlreadyExited);
    assert!(session.has_exited());
    assert_eq!(session.terminal(), Some(&terminal));
}

#[test]
fn a_closed_session_does_not_change_status() {
    let mut session = running();
    session.close(LATER);

    let changed = session.change_status(exited(0), Some(&TerminalRef::new("t1")), LATER);

    assert_eq!(changed, None);
    assert!(session.is_running());
}

#[test]
fn a_closed_session_cannot_be_renamed_or_restarted() {
    let mut session = running();
    session.close(LATER);
    let closed = Err(SessionError::SessionClosed(session.id().to_string()));

    assert_eq!(
        session.rename(SessionName::new("Other").expect("valid")),
        closed.clone().map(|(): ()| None)
    );
    assert_eq!(session.restart(LATER).map(|_| ()), closed);
    assert_eq!(session.name().map(SessionName::as_str), Some("Fix login"));
}

#[test]
fn a_closed_session_refuses_a_terminal() {
    let mut session = session(ProviderKind::Claude);
    session.close(LATER);

    let attachment = session.attach_terminal(TerminalRef::new("t1"), LATER);

    assert_eq!(attachment, TerminalAttachment::Refused);
    assert!(session.is_starting());
}

#[test]
fn renaming_to_the_same_name_changes_nothing() {
    let mut session = running();

    let same = session.rename(SessionName::new(" Fix login ").expect("valid"));
    let other = session.rename(SessionName::new("Review").expect("valid"));

    assert_eq!(same, Ok(None));
    assert_eq!(
        other.map(|renamed| renamed.map(|renamed| renamed.name)),
        Ok(Some(SessionName::new("Review").expect("valid")))
    );
    assert_eq!(session.name().map(SessionName::as_str), Some("Review"));
}

#[test]
fn closing_returns_the_running_terminal_to_stop_once() {
    let mut session = running();

    let closed = session.close(LATER);

    assert_eq!(
        closed,
        Some((
            SessionClosed {
                session_id: session.id(),
                project_id: session.project_id(),
            },
            Some(TerminalRef::new("t1")),
        ))
    );
    assert!(session.is_closed());
    assert_eq!(session.closed_at(), Some(LATER));
    assert_eq!(session.close(LATER), None);
}

#[test]
fn closing_an_exited_session_has_no_terminal_to_stop() {
    let mut session = running();
    session.change_status(exited(0), Some(&TerminalRef::new("t1")), LATER);

    let closed = session.close(LATER);

    assert_eq!(closed.and_then(|(_, to_stop)| to_stop), None);
}

#[test]
fn restarting_an_exited_session_starts_over_with_a_new_provider_session_id() {
    let mut session = running();
    session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER);
    let first_id = session.provider_session_id().cloned();

    let (to_stop, changed) = session.restart(LATER).expect("restartable");

    assert_eq!(to_stop, None);
    assert_eq!(changed.status, SessionStatus::Starting);
    assert!(session.is_starting());
    assert_eq!(session.terminal(), None);
    assert!(session.provider_session_id().is_some());
    assert_ne!(session.provider_session_id().cloned(), first_id);
}

#[test]
fn restarting_a_running_session_stops_its_terminal_and_ignores_its_exit() {
    let mut session = running();

    let (to_stop, _) = session.restart(LATER).expect("restartable");
    let stale = session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER);

    assert_eq!(to_stop, Some(TerminalRef::new("t1")));
    assert_eq!(stale, None);
    assert!(session.is_starting());
}

#[test]
fn a_starting_session_cannot_restart() {
    let mut session = session(ProviderKind::Claude);

    assert_eq!(
        session.restart(LATER).map(|_| ()),
        Err(SessionError::StillStarting(session.id().to_string()))
    );
}

#[test]
fn an_unchanged_status_yields_no_event() {
    let mut session = running();

    let changed =
        session.change_status(SessionStatus::Running, Some(&TerminalRef::new("t1")), LATER);

    assert_eq!(changed, None);
}

// --- Activity ---

const SECOND: i64 = 1_000;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_millis(AT.as_millis() + seconds * SECOND)
}

fn timings() -> ActivityTimings {
    ActivityTimings::default()
}

fn report(session: &Session, activity: SessionActivity, seconds: i64) -> ReportedActivity {
    ReportedActivity {
        session_id: session.id(),
        provider_session_id: session
            .provider_session_id()
            .map(|id| id.as_str().to_owned()),
        cwd: None,
        tool: None,
        at: at(seconds),
        fired: None,
        activity,
    }
}

fn reported(
    session: &mut Session,
    activity: SessionActivity,
    seconds: i64,
) -> Option<StatusUpdate> {
    let report = report(session, activity, seconds);
    session.report_activity(&report, &timings()).update
}

fn running_codex() -> Session {
    let mut session = session(ProviderKind::Codex);
    session.attach_terminal(TerminalRef::new("t1"), AT);
    session
}

fn waiting(reason: WaitReason) -> SessionStatus {
    SessionStatus::Waiting { reason }
}

fn attention(session: &Session, reason: AttentionReason) -> SessionAttentionRequested {
    SessionAttentionRequested {
        session_id: session.id(),
        reason,
    }
}

#[test]
fn reports_set_working_waiting_and_idle() {
    let mut session = running();

    let working = reported(&mut session, SessionActivity::Working, 1);
    assert_eq!(
        working.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
    assert!(session.is_working() && session.is_running());

    reported(
        &mut session,
        SessionActivity::Waiting(WaitReason::Permission),
        2,
    );
    assert_eq!(session.status(), &waiting(WaitReason::Permission));
    assert!(session.is_waiting_for_user() && session.is_running());

    reported(&mut session, SessionActivity::Idle, 3);
    assert!(session.is_idle() && session.is_running());
    assert_eq!(session.status_since(), at(3));
}

#[test]
fn waiting_asks_for_attention_with_its_reason() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);

    let update = reported(
        &mut session,
        SessionActivity::Waiting(WaitReason::Question),
        2,
    )
    .expect("changed");

    assert_eq!(
        update.attention,
        Some(attention(
            &session,
            AttentionReason::Waiting(WaitReason::Question)
        ))
    );
}

#[test]
fn idle_after_a_long_turn_asks_for_attention_and_after_a_short_one_does_not() {
    let mut long = running();
    reported(&mut long, SessionActivity::Working, 1);
    let finished = reported(&mut long, SessionActivity::Idle, 31).expect("changed");
    assert_eq!(
        finished.attention,
        Some(attention(&long, AttentionReason::Finished))
    );

    let mut short = running();
    reported(&mut short, SessionActivity::Working, 1);
    let quick = reported(&mut short, SessionActivity::Idle, 30).expect("changed");
    assert_eq!(quick.attention, None);
}

#[test]
fn idle_from_something_else_than_working_asks_for_nothing() {
    let mut session = running();

    let update = reported(&mut session, SessionActivity::Idle, 100).expect("changed");

    assert_eq!(update.attention, None);
}

#[test]
fn the_same_status_again_changes_nothing() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);

    assert_eq!(reported(&mut session, SessionActivity::Working, 2), None);
    assert_eq!(session.status_since(), at(1));
}

#[test]
fn a_report_older_than_the_last_applied_one_is_ignored() {
    let mut session = running();
    reported(&mut session, SessionActivity::Idle, 5);

    assert_eq!(reported(&mut session, SessionActivity::Working, 4), None);
    assert!(session.is_idle());
    assert!(reported(&mut session, SessionActivity::Working, 5).is_some());
}

#[test]
fn reports_for_a_starting_exited_failed_or_closed_session_are_ignored() {
    let mut starting = session(ProviderKind::Claude);
    assert_eq!(reported(&mut starting, SessionActivity::Working, 1), None);
    assert!(starting.is_starting());

    let mut exited = running();
    exited.change_status(SessionStatus::Exited { code: 0 }, None, AT);
    assert_eq!(reported(&mut exited, SessionActivity::Working, 1), None);
    assert!(exited.has_exited());

    let mut failed = session(ProviderKind::Claude);
    failed.fail_launch(LaunchFailure::spawn_failed("no claude"), AT);
    assert_eq!(reported(&mut failed, SessionActivity::Idle, 1), None);

    let mut closed = running();
    closed.close(AT);
    assert_eq!(reported(&mut closed, SessionActivity::Working, 1), None);
    assert!(closed.is_running());
}

#[test]
fn its_cli_ending_marks_it_exited_until_the_terminal_brings_the_code() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);

    let ended = reported(&mut session, SessionActivity::Ended, 2).expect("changed");
    assert_eq!(ended.changed.status, exited(0));
    let code = session.change_status(exited(1), Some(&TerminalRef::new("t1")), at(3));

    assert_eq!(code.map(|changed| changed.status), Some(exited(1)));
    assert_eq!(reported(&mut session, SessionActivity::Working, 4), None);
}

#[test]
fn the_end_of_another_cli_session_is_ignored() {
    let mut session = running();
    let mut old = report(&session, SessionActivity::Ended, 1);
    old.provider_session_id = Some("00000000-0000-4000-8000-000000000000".to_owned());

    assert_eq!(
        session.report_activity(&old, &timings()),
        ActivityOutcome {
            applied: true,
            ..ActivityOutcome::default()
        }
    );
    assert!(session.is_running());
}

fn reported_by_cli(
    session: &mut Session,
    activity: SessionActivity,
    cli_session: &str,
    seconds: i64,
) -> ActivityOutcome {
    let report = ReportedActivity {
        provider_session_id: Some(cli_session.to_owned()),
        ..report(session, activity, seconds)
    };
    session.report_activity(&report, &timings())
}

fn bound(session: &Session, id: &str) -> ProviderSessionBound {
    ProviderSessionBound {
        session_id: session.id(),
        provider_session_id: ProviderSessionId::reported(id),
    }
}

#[test]
fn a_cleared_conversation_gives_it_the_new_cli_session_id_and_announces_it() {
    let mut session = running();
    let old = session.provider_session_id().cloned().expect("claude id");
    reported(&mut session, SessionActivity::Working, 1);

    let cleared = reported_by_cli(&mut session, SessionActivity::Started, "new-cli-id", 2);

    assert_eq!(
        cleared.update.map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
    assert_eq!(cleared.bound, Some(bound(&session, "new-cli-id")));
    assert_eq!(
        session.provider_session_id().map(ProviderSessionId::as_str),
        Some("new-cli-id")
    );
    assert_eq!(
        reported_by_cli(&mut session, SessionActivity::Ended, old.as_str(), 3),
        ActivityOutcome {
            applied: true,
            ..ActivityOutcome::default()
        },
        "the old conversation's end is not this CLI's"
    );
    reported_by_cli(&mut session, SessionActivity::Ended, "new-cli-id", 4);
    assert!(session.has_exited());
}

#[test]
fn a_start_of_the_same_claude_conversation_announces_nothing() {
    let mut session = running();
    let own = session.provider_session_id().cloned().expect("claude id");

    let started = reported_by_cli(&mut session, SessionActivity::Started, own.as_str(), 1);

    assert_eq!(started.bound, None);
    assert!(session.is_idle());
}

#[test]
fn only_a_claude_start_changes_its_cli_session_id() {
    let mut session = running();
    let own = session.provider_session_id().cloned();

    let working = reported_by_cli(&mut session, SessionActivity::Working, "other-id", 1);

    assert_eq!(working.bound, None);
    assert_eq!(session.provider_session_id(), own.as_ref());
}

#[test]
fn a_codex_report_naming_its_thread_binds_it() {
    let mut codex = running_codex();
    assert!(codex.needs_provider_session_id());

    let first = reported_by_cli(&mut codex, SessionActivity::Idle, "thread-1", 1);

    assert_eq!(first.bound, Some(bound(&codex, "thread-1")));
    assert_eq!(
        codex.provider_session_id().map(ProviderSessionId::as_str),
        Some("thread-1")
    );
    assert!(!codex.needs_provider_session_id());
    assert_eq!(
        reported_by_cli(&mut codex, SessionActivity::Noted, "thread-1", 2).bound,
        None,
        "the same thread again changes nothing"
    );
}

#[test]
fn a_codex_report_naming_another_thread_replaces_the_one_it_had() {
    let mut codex = running_codex();
    codex
        .bind_provider_session(ProviderSessionId::existing("from-rollout"))
        .expect("bound");

    let moved = reported_by_cli(&mut codex, SessionActivity::Idle, "thread-2", 1);

    assert_eq!(moved.bound, Some(bound(&codex, "thread-2")));
    assert_eq!(
        codex.provider_session_id().map(ProviderSessionId::as_str),
        Some("thread-2")
    );
}

#[test]
fn a_stale_or_ignored_report_binds_nothing() {
    let mut codex = running_codex();
    reported(&mut codex, SessionActivity::Idle, 5);

    assert_eq!(
        reported_by_cli(&mut codex, SessionActivity::Idle, "thread-1", 4),
        ActivityOutcome::default()
    );
    let mut starting = session(ProviderKind::Codex);
    assert_eq!(
        reported_by_cli(&mut starting, SessionActivity::Idle, "thread-1", 1),
        ActivityOutcome::default()
    );
    assert!(codex.provider_session_id().is_none());
    assert!(starting.provider_session_id().is_none());
}

#[test]
fn a_start_without_an_id_keeps_the_one_it_has() {
    let mut session = running();
    let own = session.provider_session_id().cloned();
    let report = ReportedActivity {
        provider_session_id: None,
        ..report(&session, SessionActivity::Started, 1)
    };

    let started = session.report_activity(&report, &timings());

    assert_eq!(started.bound, None);
    assert_eq!(session.provider_session_id(), own.as_ref());
    assert!(session.is_idle());
}

#[test]
fn reports_are_ordered_by_when_their_hooks_fired_not_by_arrival() {
    let mut session = running();
    let fired = |seconds: i64, seq: u32| {
        Some(ReportOrder {
            at: at(seconds),
            seq,
        })
    };
    let idle = ReportedActivity {
        fired: fired(2, 5),
        ..report(&session, SessionActivity::Idle, 3)
    };
    let late_working = ReportedActivity {
        fired: fired(2, 4),
        ..report(&session, SessionActivity::Working, 4)
    };

    session.report_activity(&idle, &timings());
    let applied = session.report_activity(&late_working, &timings());

    assert_eq!(
        applied,
        ActivityOutcome::default(),
        "fired before the last one"
    );
    assert!(session.is_idle());
    let next = ReportedActivity {
        fired: fired(2, 6),
        ..report(&session, SessionActivity::Working, 4)
    };
    assert!(session.report_activity(&next, &timings()).update.is_some());
}

#[test]
fn after_lost_reports_a_claude_session_follows_its_output_until_its_cli_reports_again() {
    let mut trusting = running();
    reported(&mut trusting, SessionActivity::Idle, 1);
    let mut resynced = running();
    reported(&mut resynced, SessionActivity::Idle, 1);

    assert!(resynced.forget_reported_activity());
    assert!(!resynced.forget_reported_activity(), "once");
    assert_eq!(
        trusting.observe_output(10, at(30), &timings()),
        None,
        "its reports say idle"
    );
    assert_eq!(
        resynced
            .observe_output(10, at(30), &timings())
            .map(|update| update.changed.status),
        Some(SessionStatus::Working),
        "a lost UserPromptSubmit no longer leaves it idle while it prints"
    );
    reported(&mut resynced, SessionActivity::Idle, 31);
    assert!(resynced.forget_reported_activity(), "it reports again");
}

#[test]
fn a_report_slightly_older_than_the_last_is_stale_but_a_clock_step_back_is_not() {
    let mut session = running();
    let fired = |seconds: i64| ReportedActivity {
        fired: Some(ReportOrder::at(at(seconds))),
        ..report(&session, SessionActivity::Working, 1_000)
    };
    let latest = fired(1_000);
    let out_of_order = ReportedActivity {
        activity: SessionActivity::Idle,
        ..fired(998)
    };
    let after_the_step = ReportedActivity {
        activity: SessionActivity::Idle,
        ..fired(1_000 - 3_600)
    };
    let next = fired(1_000 - 3_599);

    assert!(session.report_activity(&latest, &timings()).applied);
    assert!(
        !session.report_activity(&out_of_order, &timings()).applied,
        "frames out of order: stale"
    );
    assert!(
        session.report_activity(&after_the_step, &timings()).applied,
        "the clock went back an hour: not stale"
    );
    assert!(session.is_idle());
    assert!(
        session.report_activity(&next, &timings()).applied,
        "ordered from the step on"
    );
}

#[test]
fn a_report_fired_before_a_restart_is_stale() {
    let mut session = running();
    session.restart(at(5)).expect("restartable");
    session.attach_terminal(TerminalRef::new("t2"), at(5));
    let old_cli = ReportedActivity {
        fired: Some(ReportOrder::at(at(4))),
        ..report(&session, SessionActivity::Working, 6)
    };

    assert_eq!(
        session.report_activity(&old_cli, &timings()),
        ActivityOutcome::default()
    );
}

#[test]
fn a_report_from_another_folder_says_it_moved_and_the_same_folder_does_not() {
    let mut session = running();
    let worktree = PathBuf::from("/work/app/.claude/worktrees/x");
    let moved = ReportedActivity {
        cwd: Some(worktree.clone()),
        ..report(&session, SessionActivity::Working, 1)
    };
    let again = ReportedActivity {
        cwd: Some(worktree.clone()),
        ..report(&session, SessionActivity::Idle, 2)
    };
    let back = ReportedActivity {
        cwd: Some(PathBuf::from("/work/app")),
        ..report(&session, SessionActivity::Working, 3)
    };

    assert_eq!(
        session.report_activity(&moved, &timings()).moved,
        Some(SessionLocationChanged {
            session_id: session.id(),
            cwd: worktree,
        })
    );
    assert_eq!(session.report_activity(&again, &timings()).moved, None);
    assert_eq!(
        session
            .report_activity(&back, &timings())
            .moved
            .map(|moved| moved.cwd),
        Some(PathBuf::from("/work/app"))
    );
}

#[test]
fn work_landing_in_another_worktree_changes_its_active_worktree_once() {
    let mut session = running();
    let alpha = Path::new("/work/app/.claude/worktrees/alpha");
    assert_eq!(session.active_worktree(), None);

    assert_eq!(
        session.attribute_work(alpha, WorktreeKind::Linked),
        Some(SessionWorkContextChanged {
            session_id: session.id(),
            worktree: alpha.to_path_buf(),
            work_worktree: Some(alpha.to_path_buf()),
        })
    );
    assert_eq!(
        session.attribute_work(alpha, WorktreeKind::Linked),
        None,
        "already there"
    );
    assert_eq!(session.active_worktree(), Some(alpha));
    assert_eq!(
        session.current_cwd(),
        Path::new("/work/app"),
        "the session itself did not move"
    );
    assert!(
        session
            .attribute_work(Path::new("/work/app"), WorktreeKind::Main)
            .is_some()
    );
}

#[test]
fn a_closed_session_gets_no_work_attributed() {
    let mut session = running();
    session.close(at(5));

    assert_eq!(
        session.attribute_work(Path::new("/work/app"), WorktreeKind::Main),
        None
    );
}

/// The worktree it works in (`work_worktree`): the linked worktree its main agent last moved
/// into, kept while the hooks report the main checkout again or a folder of no worktree.
const BETA: &str = "/work/app/.claude/worktrees/beta";

fn working_in(worktree: &str) -> Session {
    let mut session = running();
    session.attribute_work(Path::new(worktree), WorktreeKind::Linked);
    session
}

#[test]
fn it_works_in_no_worktree_until_its_main_agent_moves_into_a_linked_one() {
    let mut session = running();
    assert_eq!(session.work_worktree(), None);

    session.attribute_work(Path::new("/work/app"), WorktreeKind::Main);
    assert_eq!(
        session.work_worktree(),
        None,
        "the main checkout is not one"
    );

    session.attribute_work(Path::new(BETA), WorktreeKind::Linked);
    assert_eq!(session.work_worktree(), Some(Path::new(BETA)));
}

#[test]
fn moving_back_to_the_main_worktree_keeps_the_worktree_it_works_in() {
    let mut session = working_in(BETA);

    let changed = session.attribute_work(Path::new("/work/app"), WorktreeKind::Main);

    assert_eq!(
        changed,
        Some(SessionWorkContextChanged {
            session_id: session.id(),
            worktree: PathBuf::from("/work/app"),
            work_worktree: Some(PathBuf::from(BETA)),
        })
    );
    assert_eq!(session.active_worktree(), Some(Path::new("/work/app")));
    assert_eq!(session.work_worktree(), Some(Path::new(BETA)));
}

#[test]
fn back_and_forth_between_the_main_worktree_and_its_own_keeps_it_all_along() {
    let mut session = working_in(BETA);

    for _ in 0..3 {
        session.attribute_work(Path::new("/work/app"), WorktreeKind::Main);
        assert_eq!(session.work_worktree(), Some(Path::new(BETA)));
        session.attribute_work(Path::new(BETA), WorktreeKind::Linked);
        assert_eq!(session.work_worktree(), Some(Path::new(BETA)));
    }
}

#[test]
fn moving_into_another_linked_worktree_replaces_the_worktree_it_works_in() {
    let mut session = working_in(BETA);
    session.attribute_work(Path::new("/work/app"), WorktreeKind::Main);

    let changed = session.attribute_work(Path::new(WORKTREE), WorktreeKind::Linked);

    assert_eq!(
        changed.and_then(|changed| changed.work_worktree),
        Some(PathBuf::from(WORKTREE))
    );
    assert_eq!(session.work_worktree(), Some(Path::new(WORKTREE)));
}

#[test]
fn closing_it_drops_the_worktree_it_works_in() {
    let mut session = working_in(BETA);

    session.close(at(5));

    assert_eq!(session.work_worktree(), None);
    assert_eq!(session.snapshot().work_worktree, None);
}

#[test]
fn a_restart_or_a_resume_keeps_the_worktree_it_works_in() {
    let mut restarted = working_in(BETA);
    restarted.restart(at(2)).expect("restartable");
    assert_eq!(
        restarted.active_worktree(),
        None,
        "its location is forgotten"
    );
    assert_eq!(restarted.work_worktree(), Some(Path::new(BETA)));

    let mut resumed = working_in(BETA);
    resumed.suspend(at(2)).expect("suspended");
    resumed.resume(at(3)).expect("resumed");
    assert_eq!(resumed.work_worktree(), Some(Path::new(BETA)));
}

#[test]
fn the_worktree_it_works_in_is_kept_between_runs_but_not_its_location() {
    let mut session = working_in(BETA);
    session.attribute_work(Path::new("/work/app"), WorktreeKind::Main);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.work_worktree, Some(PathBuf::from(BETA)));

    let restored = Session::from_previous_run(snapshot);

    assert_eq!(restored.work_worktree(), Some(Path::new(BETA)));
    assert_eq!(restored.active_worktree(), None);
    assert_eq!(restored.current_cwd(), Path::new("/work/app"));
    assert_eq!(restored.location_source(), &LocationSource::Restored);
}

#[test]
fn a_closed_session_of_a_previous_run_works_in_no_worktree() {
    let restored = Session::from_previous_run(SessionSnapshot {
        work_worktree: Some(PathBuf::from(BETA)),
        ..saved(SessionStatus::Exited { code: 0 }, Some(LATER))
    });

    assert_eq!(restored.work_worktree(), None);
}

#[test]
fn a_set_keeps_the_worktree_it_works_in_and_brings_it_back() {
    let mut saved = working_in(BETA);
    saved.attribute_work(Path::new("/work/app"), WorktreeKind::Main);
    let entry = SessionSetEntry::of(&saved);
    assert_eq!(entry.worktree.as_deref(), Some(Path::new(BETA)));
    saved.close(at(5));

    let (restored, created) = Session::from_set_entry(
        saved.id(),
        saved.project_id(),
        &entry,
        PathBuf::from("/work/app"),
        0,
        LATER,
    );

    assert_eq!(restored.work_worktree(), Some(Path::new(BETA)));
    assert_eq!(restored.active_worktree(), None);
    assert_eq!(created.session.work_worktree, Some(PathBuf::from(BETA)));
}

#[test]
fn a_polled_folder_moves_a_running_cli_like_a_reported_one() {
    let mut session = running_codex();
    let worktree = Path::new("/work/app/.claude/worktrees/x");

    assert_eq!(
        session.observe_location(worktree, AT),
        Some(SessionLocationChanged {
            session_id: session.id(),
            cwd: worktree.to_path_buf(),
        })
    );
    assert_eq!(session.observe_location(worktree, AT), None);
    assert_eq!(session.current_cwd(), worktree);
}

#[test]
fn a_cli_that_is_not_running_does_not_move() {
    let mut session = session(ProviderKind::Codex);

    assert_eq!(session.observe_location(Path::new("/elsewhere"), AT), None);
    assert!(!session.follows_process_directory(), "still starting");
}

#[test]
fn only_a_running_codex_session_is_followed_through_its_process_folder() {
    assert!(running_codex().follows_process_directory());
    assert!(
        !running().follows_process_directory(),
        "Claude reports its cwd in every hook"
    );
}

#[test]
fn its_current_cwd_is_the_launch_one_until_its_cli_reports_another() {
    let mut session = running();
    assert_eq!(session.current_cwd(), Path::new("/work/app"));
    let moved = ReportedActivity {
        cwd: Some(PathBuf::from("/work/app/.claude/worktrees/x")),
        ..report(&session, SessionActivity::Working, 1)
    };

    session.report_activity(&moved, &timings());

    assert_eq!(
        session.current_cwd(),
        Path::new("/work/app/.claude/worktrees/x")
    );
    assert_eq!(
        session.cwd(),
        Path::new("/work/app"),
        "it still launches there"
    );
    reported(&mut session, SessionActivity::Idle, 2);
    assert_eq!(
        session.current_cwd(),
        Path::new("/work/app/.claude/worktrees/x"),
        "a report without a cwd keeps the last one"
    );
    session.restart(at(3)).expect("restartable");
    assert_eq!(
        session.current_cwd(),
        Path::new("/work/app"),
        "a new CLI starts at the launch cwd"
    );
}

const WORKTREE: &str = "/work/app/.claude/worktrees/x";

fn moved_by(session: &Session, tool: &str, seconds: i64) -> ReportedActivity {
    ReportedActivity {
        cwd: Some(PathBuf::from(WORKTREE)),
        tool: Some(tool.to_owned()),
        ..report(session, SessionActivity::Working, seconds)
    }
}

#[test]
fn a_new_session_is_located_where_it_was_launched() {
    let session = session(ProviderKind::Claude);

    assert_eq!(session.current_cwd(), Path::new("/work/app"));
    assert_eq!(session.location_source(), &LocationSource::Launched);
    assert_eq!(session.located_at(), AT);
}

#[test]
fn its_main_agent_moving_it_is_recorded_with_the_tool_and_when() {
    let mut session = running();

    session.report_activity(&moved_by(&session, "Bash", 1), &timings());

    assert_eq!(session.current_cwd(), Path::new(WORKTREE));
    assert_eq!(
        session.location_source(),
        &LocationSource::Agent {
            tool: Some("Bash".to_owned())
        }
    );
    assert_eq!(session.located_at(), at(1));
    let again = ReportedActivity {
        tool: Some("Read".to_owned()),
        ..moved_by(&session, "Read", 2)
    };
    session.report_activity(&again, &timings());
    assert_eq!(
        (session.location_source(), session.located_at()),
        (
            &LocationSource::Agent {
                tool: Some("Bash".to_owned())
            },
            at(1)
        ),
        "the same folder again is no move"
    );
}

#[test]
fn a_polled_move_is_recorded_as_its_process_folder() {
    let mut session = running_codex();

    session.observe_location(Path::new(WORKTREE), AT);

    assert_eq!(session.location_source(), &LocationSource::ProcessDirectory);
}

#[test]
fn a_session_of_a_previous_run_comes_back_at_its_launch_folder() {
    let restored = Session::from_previous_run(saved(SessionStatus::Working, None));

    assert_eq!(restored.current_cwd(), restored.cwd());
    assert_eq!(restored.active_worktree(), None);
    assert_eq!(restored.location_source(), &LocationSource::Restored);
}

#[test]
fn a_set_entry_with_a_stale_worktree_comes_back_at_its_launch_folder() {
    let mut saved = running();
    saved.report_activity(&moved_by(&saved, "Bash", 1), &timings());
    saved.attribute_work(Path::new(WORKTREE), WorktreeKind::Linked);
    let entry = SessionSetEntry::of(&saved);
    assert_eq!(entry.worktree.as_deref(), Some(Path::new(WORKTREE)));

    let (restored, _) = Session::from_set_entry(
        SessionId::new(),
        saved.project_id(),
        &entry,
        PathBuf::from("/work/app"),
        0,
        LATER,
    );

    assert_eq!(restored.current_cwd(), Path::new("/work/app"));
    assert_eq!(restored.active_worktree(), None);
    assert_eq!(restored.location_source(), &LocationSource::Restored);
    assert_eq!(restored.located_at(), LATER);
}

#[test]
fn a_restart_puts_it_back_where_it_launches_and_forgets_its_worktree() {
    let mut session = running();
    session.report_activity(&moved_by(&session, "EnterWorktree", 1), &timings());
    session.attribute_work(Path::new(WORKTREE), WorktreeKind::Linked);

    session.restart(at(2)).expect("restartable");

    assert_eq!(session.current_cwd(), Path::new("/work/app"));
    assert_eq!(session.active_worktree(), None);
    assert_eq!(session.location_source(), &LocationSource::Launched);
    assert_eq!(session.located_at(), at(2));
}

#[test]
fn resuming_keeps_where_its_own_agent_moved_it() {
    let mut session = running();
    session.report_activity(&moved_by(&session, "EnterWorktree", 1), &timings());
    session.attribute_work(Path::new(WORKTREE), WorktreeKind::Linked);
    session.suspend(at(2)).expect("suspended");

    session.resume(at(3)).expect("resumed");

    assert_eq!(session.current_cwd(), Path::new(WORKTREE));
    assert_eq!(session.active_worktree(), Some(Path::new(WORKTREE)));
    assert_eq!(
        session.location_source(),
        &LocationSource::Agent {
            tool: Some("EnterWorktree".to_owned())
        }
    );
}

#[test]
fn a_noted_report_changes_nothing() {
    let mut session = running();

    assert_eq!(reported(&mut session, SessionActivity::Noted, 1), None);
    assert_eq!(session.status(), &SessionStatus::Running);
}

#[test]
fn after_a_restart_the_old_clis_reports_are_stale() {
    let mut session = running();
    session.restart(at(10)).expect("restartable");
    session.attach_terminal(TerminalRef::new("t2"), at(11));

    assert_eq!(reported(&mut session, SessionActivity::Working, 9), None);
    assert!(reported(&mut session, SessionActivity::Working, 12).is_some());
}

#[test]
fn codex_works_while_it_prints_and_turns_idle_after_a_quiet_spell() {
    let mut session = running_codex();

    let working = session.observe_output(120, at(1), &timings());
    assert_eq!(
        working.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
    assert_eq!(session.observe_output(300, at(2), &timings()), None);
    assert_eq!(session.observe_output(300, at(4), &timings()), None);

    let idle = session.observe_output(300, at(5), &timings());
    assert_eq!(
        idle.map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
    let again = session.observe_output(310, at(9), &timings());
    assert_eq!(
        again.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
}

#[test]
fn a_long_codex_turn_that_goes_quiet_asks_for_attention() {
    let mut session = running_codex();
    session.observe_output(1, at(1), &timings());
    session.observe_output(2, at(40), &timings());

    let idle = session
        .observe_output(2, at(43), &timings())
        .expect("changed");

    assert_eq!(
        idle.attention,
        Some(attention(&session, AttentionReason::Finished))
    );
}

#[test]
fn a_quiet_session_that_never_worked_stays_as_it_was() {
    let mut session = running_codex();

    assert_eq!(session.observe_output(0, at(60), &timings()), None);
    assert_eq!(session.status(), &SessionStatus::Running);
}

#[test]
fn codex_turn_complete_is_idle_and_its_redraw_right_after_is_not_work() {
    let mut session = running_codex();
    session.observe_output(100, at(1), &timings());

    let idle = reported(&mut session, SessionActivity::Idle, 2);
    assert_eq!(
        idle.map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
    assert_eq!(session.observe_output(180, at(3), &timings()), None);
    assert!(session.is_idle());
    let next_turn = session.observe_output(200, at(6), &timings());
    assert_eq!(
        next_turn.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
}

#[test]
fn claude_follows_its_output_only_until_its_first_hook() {
    let mut session = running();

    let banner = session.observe_output(500, at(1), &timings());
    assert_eq!(
        banner.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
    reported(&mut session, SessionActivity::Idle, 2);

    assert_eq!(session.observe_output(900, at(10), &timings()), None);
    assert!(session.is_idle());
    reported(&mut session, SessionActivity::Working, 11);
    assert_eq!(session.observe_output(950, at(12), &timings()), None);
    assert!(
        session.is_working(),
        "Claude's output does not drive it once it has hooks"
    );
}

#[test]
fn a_working_claude_whose_spinner_stops_turns_idle() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);
    session.observe_output(100, at(2), &timings());
    session.observe_output(200, at(5), &timings());

    assert_eq!(session.observe_output(200, at(14), &timings()), None);
    assert!(session.is_working(), "9 s without output is still working");
    let interrupted = session.observe_output(200, at(15), &timings());

    assert_eq!(
        interrupted.map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
}

#[test]
fn claude_silence_counts_from_its_last_hook_too() {
    let mut session = running();
    session.observe_output(100, at(1), &timings());
    reported(&mut session, SessionActivity::Working, 20);

    assert_eq!(session.observe_output(100, at(29), &timings()), None);
    assert_eq!(
        session
            .observe_output(100, at(30), &timings())
            .map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
}

#[test]
fn hooks_still_win_over_the_silent_spinner() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);
    session.observe_output(0, at(11), &timings());
    assert!(session.is_idle());

    let next_turn = reported(&mut session, SessionActivity::Working, 12);
    assert_eq!(
        next_turn.map(|update| update.changed.status),
        Some(SessionStatus::Working)
    );
    reported(
        &mut session,
        SessionActivity::Waiting(WaitReason::Permission),
        13,
    );
    assert_eq!(session.observe_output(0, at(60), &timings()), None);
    assert!(session.is_waiting_for_user(), "a silent wait stays a wait");
}

#[test]
fn the_claude_spinner_silence_is_configurable() {
    let mut session = running();
    let quick = ActivityTimings {
        spinner_quiet_before_idle: Duration::from_secs(2),
        ..ActivityTimings::default()
    };
    let report = report(&session, SessionActivity::Working, 1);
    session.report_activity(&report, &quick);

    assert_eq!(
        session
            .observe_output(0, at(3), &quick)
            .map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
}

#[test]
fn output_never_overrides_a_wait() {
    let mut session = running_codex();
    reported(
        &mut session,
        SessionActivity::Waiting(WaitReason::Unknown),
        1,
    );

    assert_eq!(session.observe_output(50, at(10), &timings()), None);
    assert!(session.is_waiting_for_user());
}

#[test]
fn output_of_a_session_that_is_not_running_is_ignored() {
    let mut starting = session(ProviderKind::Codex);
    assert_eq!(starting.observe_output(10, at(1), &timings()), None);

    let mut closed = running_codex();
    closed.close(AT);
    assert_eq!(closed.observe_output(10, at(1), &timings()), None);
    assert_eq!(closed.status(), &SessionStatus::Running);
}

/// What a `sessions` row keeps of `session` (TECHNICAL.md §6).
type SavedState = (
    Option<SessionName>,
    PathBuf,
    Option<ProviderSessionId>,
    LaunchOptions,
    SessionStatus,
    u32,
    Timestamp,
    Option<Timestamp>,
);

fn saved_state(session: &Session) -> SavedState {
    (
        session.name().cloned(),
        session.cwd().to_path_buf(),
        session.provider_session_id().cloned(),
        session.launch_options().clone(),
        session.status().clone(),
        session.tab_order(),
        session.last_active_at(),
        session.closed_at(),
    )
}

#[test]
fn observing_output_reports_a_change_exactly_when_what_is_saved_of_it_changed() {
    let mut session = running_codex();
    let outputs = [
        (0, 1),
        (120, 2),
        (300, 3),
        (300, 4),
        (300, 6),
        (310, 9),
        (310, 20),
    ];

    for (bytes, seconds) in outputs {
        let before = saved_state(&session);
        let update = session.observe_output(bytes, at(seconds), &timings());

        assert_eq!(
            update.is_some(),
            saved_state(&session) != before,
            "{bytes} bytes at {seconds} s"
        );
    }
}

#[test]
fn it_runs_only_in_its_current_live_terminal() {
    let mut session = running_codex();
    assert!(session.runs_in(&TerminalRef::new("t1")));
    assert!(!session.runs_in(&TerminalRef::new("t2")));

    session.restart(at(1)).expect("restartable");
    assert!(!session.runs_in(&TerminalRef::new("t1")), "starting again");
    session.attach_terminal(TerminalRef::new("t2"), at(2));
    assert!(session.runs_in(&TerminalRef::new("t2")));

    session.close(at(3));
    assert!(!session.runs_in(&TerminalRef::new("t2")), "closed");
}

#[test]
fn the_quiet_spell_is_configurable() {
    let mut session = running_codex();
    let quick = ActivityTimings {
        quiet_before_idle: Duration::from_millis(500),
        ..ActivityTimings::default()
    };
    session.observe_output(10, at(1), &quick);

    let idle = session.observe_output(10, Timestamp::from_millis(at(1).as_millis() + 500), &quick);

    assert_eq!(
        idle.map(|update| update.changed.status),
        Some(SessionStatus::Idle)
    );
}

use crate::domain::events::provider_session_bound::ProviderSessionBound;

use crate::domain::types::restore_blocker::RestoreBlocker;

use providers::LaunchMode;

fn saved(status: SessionStatus, closed_at: Option<Timestamp>) -> SessionSnapshot {
    SessionSnapshot {
        id: SessionId::new(),
        project_id: ProjectId::new(),
        provider: ProviderKind::Claude,
        name: Some(SessionName::new("Fix login").expect("valid")),
        cwd: PathBuf::from("/work/app"),
        provider_session_id: Some(ProviderSessionId::existing("abc")),
        conversation_seen: false,
        launch_options: LaunchOptions::default_for(ProviderKind::Claude),
        status,
        tab_order: 4,
        created_at: AT,
        last_active_at: LATER,
        closed_at,
        work_worktree: None,
    }
}

#[test]
fn a_session_running_when_the_app_quit_comes_back_interrupted_with_everything_else_kept() {
    let snapshot = saved(SessionStatus::Running, None);

    let session = Session::from_previous_run(snapshot.clone());

    assert!(session.was_interrupted());
    assert!(session.is_open());
    assert_eq!(session.terminal(), None);
    assert_eq!(session.id(), snapshot.id);
    assert_eq!(session.project_id(), snapshot.project_id);
    assert_eq!(session.provider(), ProviderKind::Claude);
    assert_eq!(session.name().map(SessionName::as_str), Some("Fix login"));
    assert_eq!(session.cwd(), Path::new("/work/app"));
    assert_eq!(
        session.provider_session_id().map(ProviderSessionId::as_str),
        Some("abc")
    );
    assert_eq!(session.tab_order(), 4);
    assert_eq!(session.created_at(), AT);
    assert_eq!(session.last_active_at(), LATER, "its last activity is kept");
}

#[test]
fn a_session_still_starting_when_the_app_quit_comes_back_interrupted() {
    let session = Session::from_previous_run(saved(SessionStatus::Starting, None));

    assert!(session.was_interrupted());
}

#[test]
fn an_exited_failed_or_interrupted_session_keeps_its_status() {
    for status in [
        exited(3),
        SessionStatus::Failed {
            failure: LaunchFailure::spawn_failed("no claude"),
        },
        SessionStatus::Interrupted,
    ] {
        let session = Session::from_previous_run(saved(status.clone(), None));
        assert_eq!(session.status(), &status);
    }
}

#[test]
fn a_session_the_user_closed_stays_closed_with_its_status() {
    let session = Session::from_previous_run(saved(SessionStatus::Running, Some(LATER)));

    assert!(session.is_closed());
    assert_eq!(session.closed_at(), Some(LATER));
    assert!(session.is_running(), "a closed session changes no more");
}

#[test]
fn an_interrupted_session_ignores_terminal_reports_restarts_and_closes_without_a_terminal() {
    let mut session = Session::from_previous_run(saved(SessionStatus::Running, None));

    let stale = session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER);
    assert_eq!(stale, None);

    let (to_stop, changed) = session.clone().restart(LATER).expect("restartable");
    assert_eq!(to_stop, None);
    assert_eq!(changed.status, SessionStatus::Starting);

    let closed = session.close(LATER);
    assert_eq!(closed.and_then(|(_, to_stop)| to_stop), None);
}

#[test]
fn only_a_running_open_session_has_a_live_terminal() {
    let mut session = session(ProviderKind::Claude);
    assert_eq!(session.live_terminal(), None, "starting");

    session.attach_terminal(TerminalRef::new("t1"), AT);
    assert_eq!(session.live_terminal(), Some(&TerminalRef::new("t1")));

    session.change_status(exited(0), Some(&TerminalRef::new("t1")), LATER);
    assert_eq!(session.live_terminal(), None, "exited");

    let mut closed = running();
    closed.close(LATER);
    assert_eq!(closed.live_terminal(), None, "closed");
}

#[test]
fn a_status_change_carries_the_live_terminal_of_that_moment() {
    let mut session = running();

    let (_, restarting) = session.restart(LATER).expect("restartable");
    let attached = session.attach_terminal(TerminalRef::new("t2"), LATER);
    let exited_change = session.change_status(exited(0), Some(&TerminalRef::new("t2")), LATER);

    assert_eq!(restarting.terminal, None);
    let TerminalAttachment::Attached(running_change) = attached else {
        panic!("not attached: {attached:?}");
    };
    assert_eq!(running_change.terminal, Some(TerminalRef::new("t2")));
    assert_eq!(exited_change.map(|changed| changed.terminal), Some(None));
}

#[test]
fn a_failed_launch_has_no_terminal() {
    let mut session = session(ProviderKind::Claude);

    let changed = session.fail_launch(LaunchFailure::spawn_failed("boom"), LATER);

    assert_eq!(changed.map(|changed| changed.terminal), Some(None));
}

fn from_previous_run(provider: ProviderKind, id: Option<&str>) -> Session {
    Session::from_previous_run(SessionSnapshot {
        provider,
        provider_session_id: id.map(ProviderSessionId::existing),
        ..saved(SessionStatus::Running, None)
    })
}

#[test]
fn only_an_open_session_left_by_a_previous_run_awaits_restore() {
    assert!(from_previous_run(ProviderKind::Claude, Some("abc")).is_awaiting_restore());
    assert!(
        !Session::from_previous_run(saved(SessionStatus::Running, Some(LATER)))
            .is_awaiting_restore()
    );
    assert!(!session(ProviderKind::Claude).is_awaiting_restore());
}

#[test]
fn a_session_without_its_cli_session_id_cannot_be_restored() {
    let claude = from_previous_run(ProviderKind::Claude, Some("abc"));
    let codex = from_previous_run(ProviderKind::Codex, None);

    assert_eq!(claude.restore_blocker(), None);
    assert_eq!(
        codex.restore_blocker(),
        Some(RestoreBlocker::ProviderSessionUnknown)
    );
    assert_eq!(
        running().restore_blocker(),
        Some(RestoreBlocker::NothingToRestore)
    );
}

#[test]
fn resuming_starts_its_cli_session_again_with_the_same_id() {
    let mut session = from_previous_run(ProviderKind::Claude, Some("abc"));

    let changed = session.resume(LATER).expect("resumable");

    assert_eq!(changed.status, SessionStatus::Starting);
    assert!(session.is_starting());
    assert!(!session.is_awaiting_restore());
    assert_eq!(session.launched_at(), Some(LATER));
    assert_eq!(session.last_active_at(), LATER);
    let launch = session.launch(100, 30);
    assert_eq!(launch.mode, LaunchMode::Resume);
    assert_eq!(launch.provider_session_id.as_deref(), Some("abc"));
    assert_eq!(launch.name.as_deref(), Some("Fix login"));

    session.attach_terminal(TerminalRef::new("t9"), LATER);
    assert!(session.is_running());
    assert_eq!(
        session.resume(LATER).map(|_| ()),
        Err(SessionError::NotRestorable {
            session_id: session.id().to_string(),
            reason: RestoreBlocker::NothingToRestore,
        }),
        "resumed once"
    );
}

#[test]
fn a_session_that_cannot_be_restored_refuses_to_resume_and_stays_as_it_was() {
    let mut codex = from_previous_run(ProviderKind::Codex, None);
    let before = codex.clone();

    assert_eq!(
        codex.resume(LATER).map(|_| ()),
        Err(SessionError::NotRestorable {
            session_id: codex.id().to_string(),
            reason: RestoreBlocker::ProviderSessionUnknown,
        })
    );
    assert_eq!(codex, before);

    let mut closed = from_previous_run(ProviderKind::Claude, Some("abc"));
    closed.close(LATER);
    assert_eq!(
        closed.resume(LATER).map(|_| ()),
        Err(SessionError::SessionClosed(closed.id().to_string()))
    );
}

#[test]
fn new_and_restarted_sessions_launch_new_cli_sessions() {
    let mut session = from_previous_run(ProviderKind::Claude, Some("abc"));
    session.restart(LATER).expect("restartable");

    assert!(!session.is_awaiting_restore());
    assert_eq!(session.launch(80, 24).mode, LaunchMode::New);
    assert_eq!(session.launched_at(), Some(LATER));
    assert_eq!(
        Session::create(
            ProjectId::new(),
            ProviderKind::Codex,
            PathBuf::from("/work/app"),
            SessionName::new("Codex 1").expect("valid"),
            LaunchOptions::default_for(ProviderKind::Codex),
            0,
            AT
        )
        .expect("created")
        .0
        .launch(80, 24)
        .mode,
        LaunchMode::New
    );
}

#[test]
fn discarding_closes_only_a_session_awaiting_restore() {
    let mut session = from_previous_run(ProviderKind::Codex, None);

    let closed = session.discard(LATER).expect("discarded");

    assert_eq!(closed.session_id, session.id());
    assert!(session.is_closed());
    assert!(!session.is_awaiting_restore());
    assert_eq!(
        session.discard(LATER).map(|_| ()),
        Err(SessionError::SessionClosed(session.id().to_string()))
    );
    let mut live = running();
    assert_eq!(
        live.discard(LATER).map(|_| ()),
        Err(SessionError::NotRestorable {
            session_id: live.id().to_string(),
            reason: RestoreBlocker::NothingToRestore,
        })
    );
    assert!(live.is_open());
}

#[test]
fn a_codex_session_launched_in_this_run_needs_its_cli_session_id_until_bound() {
    let mut codex = session(ProviderKind::Codex);
    assert!(codex.needs_provider_session_id());
    assert_eq!(codex.launched_at(), Some(AT));
    assert!(!session(ProviderKind::Claude).needs_provider_session_id());
    assert!(
        !from_previous_run(ProviderKind::Codex, None).needs_provider_session_id(),
        "nothing of it runs in this run"
    );

    let bound = codex
        .bind_provider_session(ProviderSessionId::existing("rollout-id"))
        .expect("bound");

    assert_eq!(
        bound,
        Some(ProviderSessionBound {
            session_id: codex.id(),
            provider_session_id: ProviderSessionId::existing("rollout-id"),
        })
    );
    assert!(!codex.needs_provider_session_id());
    assert_eq!(
        codex.provider_session_id().map(ProviderSessionId::as_str),
        Some("rollout-id")
    );
}

#[test]
fn binding_the_same_id_again_changes_nothing_and_another_id_is_refused() {
    let mut codex = session(ProviderKind::Codex);
    codex
        .bind_provider_session(ProviderSessionId::existing("one"))
        .expect("bound");

    assert_eq!(
        codex.bind_provider_session(ProviderSessionId::existing("one")),
        Ok(None)
    );
    assert_eq!(
        codex.bind_provider_session(ProviderSessionId::existing("two")),
        Err(SessionError::ProviderSessionAlreadyBound(
            codex.id().to_string()
        ))
    );
    codex.close(LATER);
    assert_eq!(
        codex.bind_provider_session(ProviderSessionId::existing("one")),
        Err(SessionError::SessionClosed(codex.id().to_string()))
    );
}

#[test]
fn a_failed_or_closed_codex_session_needs_no_id() {
    let mut failed = session(ProviderKind::Codex);
    failed.fail_launch(LaunchFailure::spawn_failed("no codex"), LATER);
    assert!(!failed.needs_provider_session_id());

    let mut closed = session(ProviderKind::Codex);
    closed.close(LATER);
    assert!(!closed.needs_provider_session_id());
}

#[test]
fn quitting_the_app_interrupts_a_live_session_and_its_terminal_exit_is_ignored() {
    let mut session = running();

    let changed = session.interrupt(LATER);

    assert_eq!(
        changed.map(|changed| changed.status),
        Some(SessionStatus::Interrupted)
    );
    assert!(session.was_interrupted());
    assert!(session.is_open(), "quitting does not close it");
    assert_eq!(session.terminal(), None);
    let exit = session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER);
    assert_eq!(exit, None);
    assert!(session.was_interrupted());
}

#[test]
fn quitting_the_app_interrupts_a_starting_session_whose_terminal_is_then_refused() {
    let mut session = session(ProviderKind::Claude);

    assert!(session.interrupt(LATER).is_some());
    let attachment = session.attach_terminal(TerminalRef::new("t1"), LATER);

    assert_eq!(attachment, TerminalAttachment::Refused);
    assert!(session.was_interrupted());
}

#[test]
fn suspending_interrupts_a_live_session_stops_its_terminal_and_offers_it_for_restore() {
    let mut session = running();

    let suspension = session.suspend(LATER).expect("suspended");

    assert_eq!(
        suspension.interrupted.map(|changed| changed.status),
        Some(SessionStatus::Interrupted)
    );
    assert_eq!(suspension.to_stop, Some(TerminalRef::new("t1")));
    assert_eq!(suspension.suspended.session_id, session.id());
    assert!(session.is_open(), "not closed");
    assert_eq!(session.closed_at(), None);
    assert!(session.is_awaiting_restore());
    assert_eq!(
        session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER),
        None,
        "its terminal's exit is stale"
    );
    assert_eq!(session.suspend(LATER), None, "once");
}

#[test]
fn suspending_an_exited_session_keeps_its_status_and_a_closed_one_is_left_alone() {
    let mut exited_session = running();
    exited_session.change_status(exited(0), Some(&TerminalRef::new("t1")), LATER);
    let mut closed = running();
    closed.close(LATER);

    let suspension = exited_session.suspend(LATER).expect("suspended");

    assert_eq!(suspension.interrupted, None);
    assert_eq!(suspension.to_stop, None);
    assert!(exited_session.has_exited());
    assert!(exited_session.is_awaiting_restore());
    assert_eq!(closed.suspend(LATER), None);
}

#[test]
fn quitting_the_app_leaves_exited_failed_and_closed_sessions_as_they_are() {
    let mut exited_session = running();
    exited_session.change_status(exited(0), Some(&TerminalRef::new("t1")), LATER);
    let mut closed = running();
    closed.close(LATER);

    assert_eq!(exited_session.interrupt(LATER), None);
    assert_eq!(closed.interrupt(LATER), None);
    assert!(exited_session.has_exited());
    assert!(closed.is_running());
}

#[test]
fn a_running_session_takes_a_message_now_and_a_working_one_queues_it() {
    let mut session = running();
    assert_eq!(
        session.input_delivery(),
        Ok((TerminalRef::new("t1"), InputDelivery::Delivered))
    );

    session.change_status(SessionStatus::Working, None, LATER);
    assert_eq!(
        session.input_delivery(),
        Ok((TerminalRef::new("t1"), InputDelivery::Queued))
    );

    session.change_status(SessionStatus::Idle, None, LATER);
    assert_eq!(
        session.input_delivery(),
        Ok((TerminalRef::new("t1"), InputDelivery::Delivered))
    );
}

#[test]
fn a_session_whose_cli_does_not_run_or_waits_for_an_answer_refuses_a_message() {
    let refused = |session: &Session| match session.input_delivery() {
        Err(SessionError::InputRefused { blocker, .. }) => Some(blocker),
        _ => None,
    };
    let starting = session(ProviderKind::Claude);
    let mut exited_session = running();
    exited_session.change_status(exited(1), Some(&TerminalRef::new("t1")), LATER);
    let mut failed = session(ProviderKind::Claude);
    failed.fail_launch(LaunchFailure::spawn_failed("boom"), LATER);
    let mut interrupted = running();
    interrupted.interrupt(LATER);
    let mut waiting_session = running();
    waiting_session.change_status(waiting(WaitReason::Permission), None, LATER);

    assert_eq!(refused(&starting), Some(InputBlocker::Starting));
    assert_eq!(refused(&exited_session), Some(InputBlocker::Exited));
    assert_eq!(refused(&failed), Some(InputBlocker::Failed));
    assert_eq!(refused(&interrupted), Some(InputBlocker::NotRunning));
    assert_eq!(
        refused(&waiting_session),
        Some(InputBlocker::AwaitingAnswer)
    );
}

#[test]
fn a_closed_session_takes_no_message() {
    let mut closed = running();
    closed.close(LATER);

    assert_eq!(
        closed.input_delivery(),
        Err(SessionError::SessionClosed(closed.id().to_string()))
    );
}

// --- The conversation of its CLI session ---

#[test]
fn a_turn_started_shows_its_cli_session_has_a_conversation() {
    let mut session = running();
    assert!(!session.conversation_seen(), "nobody wrote to it yet");
    // Its prompt shows, and waits for the user: still empty.
    for (seconds, activity) in [
        SessionActivity::Started,
        SessionActivity::Idle,
        SessionActivity::Waiting(WaitReason::Unknown),
        SessionActivity::Noted,
    ]
    .into_iter()
    .enumerate()
    {
        reported(
            &mut session,
            activity,
            i64::try_from(seconds).expect("small"),
        );
        assert!(!session.conversation_seen(), "{activity:?}");
    }

    reported(&mut session, SessionActivity::Working, 10);

    assert!(session.conversation_seen());
    assert!(session.launch(80, 24).conversation_seen);
    assert!(session.snapshot().conversation_seen);
    reported(&mut session, SessionActivity::Idle, 11);
    reported(&mut session, SessionActivity::Ended, 12);
    assert!(session.conversation_seen(), "kept once seen");
}

#[test]
fn terminal_output_shows_no_conversation() {
    let mut session = running();

    session.observe_output(10, at(1), &timings());

    assert!(session.is_working(), "its banner");
    assert!(!session.conversation_seen());
}

#[test]
fn a_turn_of_another_cli_session_or_of_none_shows_nothing_of_its_own() {
    let mut session = running();

    reported_by_cli(&mut session, SessionActivity::Working, "other-id", 1);
    let nameless = ReportedActivity {
        provider_session_id: None,
        ..report(&session, SessionActivity::Working, 2)
    };
    session.report_activity(&nameless, &timings());

    assert!(!session.conversation_seen());
}

#[test]
fn a_cleared_conversation_is_empty_until_its_first_turn() {
    let mut session = running();
    reported(&mut session, SessionActivity::Working, 1);

    reported_by_cli(&mut session, SessionActivity::Started, "after-clear", 2);
    assert!(!session.conversation_seen());

    reported_by_cli(&mut session, SessionActivity::Working, "after-clear", 3);
    assert!(session.conversation_seen());
}

#[test]
fn a_conversation_its_cli_resumed_is_seen_and_becomes_its_own() {
    let mut session = running();

    let resumed = reported_by_cli(&mut session, SessionActivity::Resumed, "an-old-one", 1);

    assert_eq!(resumed.bound, Some(bound(&session, "an-old-one")));
    assert!(session.is_idle());
    assert!(session.conversation_seen());
}

#[test]
fn a_restart_starts_an_empty_conversation_and_a_resume_keeps_the_seen_one() {
    let seen = SessionSnapshot {
        conversation_seen: true,
        ..saved(SessionStatus::Running, None)
    };
    let mut resumed = Session::from_previous_run(seen.clone());
    let mut restarted = Session::from_previous_run(seen);

    resumed.resume(LATER).expect("resumable");
    restarted.restart(LATER).expect("restartable");

    assert!(resumed.launch(80, 24).conversation_seen);
    assert!(!restarted.launch(80, 24).conversation_seen);
}
