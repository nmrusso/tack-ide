use serde_json::json;
use sessions::{
    AttentionReason, ReportSessionActivityCommand, ReportedActivity, SessionActivity,
    SessionAttentionRequested, SessionError, SessionEvent, SessionId, SessionStatus, WaitReason,
};
use shared::Clock;

use crate::fakes::{fixture, status_json, terminal};

fn statuses(events: &[SessionEvent]) -> Vec<SessionStatus> {
    events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::StatusChanged(changed) => Some(changed.status.clone()),
            _ => None,
        })
        .collect()
}

fn attentions(events: &[SessionEvent]) -> Vec<SessionAttentionRequested> {
    events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::AttentionRequested(requested) => Some(*requested),
            _ => None,
        })
        .collect()
}

#[test]
fn reports_move_a_session_through_working_waiting_and_idle() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    fixture.report(&session, SessionActivity::Working);
    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "working" })
    );
    fixture.report(&session, SessionActivity::Waiting(WaitReason::PlanApproval));
    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "waiting", "reason": "planApproval" })
    );
    fixture.report(&session, SessionActivity::Idle);
    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "idle" })
    );

    assert_eq!(
        statuses(&fixture.drain()),
        [
            SessionStatus::Working,
            SessionStatus::Waiting {
                reason: WaitReason::PlanApproval
            },
            SessionStatus::Idle,
        ]
    );
}

#[test]
fn a_wait_publishes_the_attention_it_asks_for_right_after_the_status() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.report(&session, SessionActivity::Working);
    fixture.drain();

    fixture.report(&session, SessionActivity::Waiting(WaitReason::Permission));

    let events = fixture.drain();
    assert!(matches!(events[0], SessionEvent::StatusChanged(_)));
    assert_eq!(
        attentions(&events),
        [SessionAttentionRequested {
            session_id: SessionId::parse(&session.id).expect("id"),
            reason: AttentionReason::Waiting(WaitReason::Permission),
        }]
    );
}

#[test]
fn a_prompt_the_terminal_shows_is_news_only_when_the_session_did_not_wait_yet() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    let id = SessionId::parse(&session.id).expect("id");
    fixture.drain();

    // A subagent's: the main agent did not ask.
    fixture.report(&session, SessionActivity::Prompted);
    assert_eq!(
        attentions(&fixture.drain()),
        [SessionAttentionRequested {
            session_id: id,
            reason: AttentionReason::Prompted,
        }]
    );

    // The main agent's: its own request came first.
    fixture.report(&session, SessionActivity::Working);
    fixture.report(&session, SessionActivity::Waiting(WaitReason::Permission));
    fixture.drain();
    fixture.report(&session, SessionActivity::Prompted);
    assert!(fixture.drain().is_empty());
}

#[test]
fn idle_after_more_than_30_seconds_of_work_asks_for_attention() {
    let mut fixture = fixture();
    let short = fixture.create(Some("short"));
    let long = fixture.create(Some("long"));
    fixture.report(&short, SessionActivity::Working);
    fixture.report(&long, SessionActivity::Working);
    fixture.drain();

    fixture.advance(10);
    fixture.report(&short, SessionActivity::Idle);
    fixture.advance(25);
    fixture.report(&long, SessionActivity::Idle);

    let attentions = attentions(&fixture.drain());
    assert_eq!(attentions.len(), 1);
    assert_eq!(attentions[0].session_id.to_string(), long.id);
    assert_eq!(attentions[0].reason, AttentionReason::Finished);
}

#[test]
fn a_report_older_than_the_last_one_is_ignored() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    let earlier = fixture.clock.now();
    fixture.advance(1);
    fixture.report(&session, SessionActivity::Idle);
    fixture.drain();

    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: None,
                cwd: None,
                at: earlier,
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("handled");

    assert!(fixture.drain().is_empty());
    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "idle" })
    );
}

#[test]
fn reports_for_a_closed_or_exited_session_change_nothing() {
    let mut fixture = fixture();
    let exited = fixture.create(None);
    let closed = fixture.create(None);
    fixture.exit(&exited, &terminal(1), 0);
    fixture
        .handlers
        .close_session
        .handle(sessions::CloseSessionCommand {
            session_id: closed.id.clone(),
        })
        .expect("closed");
    fixture.drain();

    fixture.report(&exited, SessionActivity::Working);
    fixture.report(&closed, SessionActivity::Working);

    assert!(statuses(&fixture.drain()).is_empty());
    assert_eq!(
        status_json(&fixture.view(&exited.id)),
        json!({ "state": "exited", "code": 0 })
    );
}

#[test]
fn the_end_of_its_cli_marks_it_exited() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    fixture.report(&session, SessionActivity::Ended);

    assert_eq!(
        statuses(&fixture.drain()),
        [SessionStatus::Exited { code: 0 }]
    );
}

#[test]
fn a_report_for_an_unknown_session_is_an_error() {
    let fixture = fixture();
    let unknown = SessionId::new();

    let result = fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: unknown,
                provider_session_id: None,
                cwd: None,
                at: fixture.clock.now(),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        });

    assert_eq!(result, Err(SessionError::SessionNotFound(unknown)));
}

fn bound_ids(events: &[SessionEvent]) -> Vec<(String, String)> {
    events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::ProviderSessionBound(bound) => Some((
                bound.session_id.to_string(),
                bound.provider_session_id.as_str().to_owned(),
            )),
            _ => None,
        })
        .collect()
}

fn report_naming(
    fixture: &crate::fakes::Fixture,
    session: &sessions::SessionView,
    activity: SessionActivity,
    cli_session: &str,
) {
    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: Some(cli_session.to_owned()),
                cwd: None,
                at: fixture.clock.now(),
                fired: None,
                tool: None,
                activity,
            },
        })
        .expect("handled");
}

#[test]
fn a_codex_notify_naming_its_thread_binds_it_and_announces_it() {
    let mut fixture = fixture();
    let codex = fixture.create_codex(None);
    assert_eq!(codex.provider_session_id, None);
    fixture.drain();

    report_naming(&fixture, &codex, SessionActivity::Idle, "thread-1");

    assert_eq!(
        bound_ids(&fixture.drain()),
        [(codex.id.clone(), "thread-1".to_owned())]
    );
    assert_eq!(
        fixture.view(&codex.id).provider_session_id.as_deref(),
        Some("thread-1")
    );
    report_naming(&fixture, &codex, SessionActivity::Idle, "thread-1");
    assert!(bound_ids(&fixture.drain()).is_empty(), "the same id again");
}

#[test]
fn a_cleared_claude_conversation_announces_its_new_id() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.report(&session, SessionActivity::Working);
    fixture.drain();

    report_naming(&fixture, &session, SessionActivity::Started, "after-clear");

    let events = fixture.drain();
    assert_eq!(
        bound_ids(&events),
        [(session.id.clone(), "after-clear".to_owned())]
    );
    assert_eq!(statuses(&events), [SessionStatus::Idle]);
    assert_eq!(
        fixture.view(&session.id).provider_session_id.as_deref(),
        Some("after-clear")
    );
}
