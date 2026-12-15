use sessions::{
    ListRestorableSessionsQuery, RestoreSessionCommand, SessionEvent, SessionStatus,
    SuspendProjectSessionsCommand,
};

use crate::fakes::{Fixture, create_command, fixture, output, terminal};

fn suspend(fixture: &Fixture) -> usize {
    fixture
        .handlers
        .suspend_project_sessions
        .handle(SuspendProjectSessionsCommand {
            project_id: fixture.project.to_string(),
        })
        .expect("suspended")
}

#[test]
fn closing_a_project_suspends_its_sessions_stops_the_live_ones_and_keeps_them_open() {
    let mut fixture = fixture();
    let first = fixture.create(None);
    let exited = fixture.create(None);
    fixture.exit(&exited, &terminal(2), 0);
    let other_project = fixture.projects.open("/work/other");
    let elsewhere = fixture
        .handlers
        .create_session
        .handle(
            create_command(other_project, providers::ProviderKindView::Codex, None),
            output(),
        )
        .expect("created");
    fixture.drain();

    let suspended = suspend(&fixture);

    assert_eq!(suspended, 2);
    assert_eq!(
        fixture.open_ids(),
        vec![first.id.clone(), exited.id.clone(), elsewhere.id],
        "still open: nothing is closed"
    );
    assert_eq!(fixture.terminals.stopped_ids(), [terminal(1)]);
    let events = fixture.drain();
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SessionEvent::Closed(_)))
    );
    let interrupted: Vec<String> = events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::StatusChanged(changed)
                if changed.status == SessionStatus::Interrupted =>
            {
                Some(changed.session_id.to_string())
            }
            _ => None,
        })
        .collect();
    assert_eq!(interrupted, vec![first.id.clone()]);
    let suspended_ids: Vec<String> = events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::Suspended(suspended) => Some(suspended.session_id.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(suspended_ids, vec![first.id, exited.id]);
    assert_eq!(suspend(&fixture), 0, "already suspended");
}

#[test]
fn a_suspended_session_is_offered_and_restored_with_its_project_opened_again() {
    let fixture = fixture();
    let session = fixture.create(Some("Fix login"));
    fixture.projects.close(fixture.project);
    suspend(&fixture);

    let offered = fixture
        .handlers
        .list_restorable_sessions
        .handle(ListRestorableSessionsQuery {});
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].id, session.id);
    assert!(offered[0].restorable);
    assert!(!offered[0].project_open);

    let restored = fixture
        .handlers
        .restore_session
        .handle(
            RestoreSessionCommand {
                session_id: session.id.clone(),
                cols: 80,
                rows: 24,
            },
            output(),
        )
        .expect("restored");

    assert!(fixture.projects.is_open(fixture.project));
    assert_eq!(restored.provider_session_id, session.provider_session_id);
    assert!(
        fixture
            .handlers
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
            .is_empty()
    );
}
