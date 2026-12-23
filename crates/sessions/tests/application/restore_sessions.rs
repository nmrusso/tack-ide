//! Restoring the sessions a run left open (TECHNICAL.md §4.2). In memory, "the previous run"
//! is the same handlers after `InterruptSessions` (what quitting does): its live sessions then
//! await restore exactly as the ones loaded on the next start.

use providers::{LaunchMode, ProviderKindView};
use serde_json::json;
use sessions::{
    CloseSessionCommand, DiscardRestorableSessionsCommand, ListRestorableSessionsQuery,
    RestorableSessionView, RestoreBlocker, RestoreSessionCommand, SessionActivity, SessionError,
    SessionEvent, SessionStatus, SessionView,
};

use crate::fakes::{Fixture, ROOT, fixture, output, status_json, terminal};

fn restore(id: &str) -> RestoreSessionCommand {
    RestoreSessionCommand {
        session_id: id.to_owned(),
        cols: 120,
        rows: 40,
    }
}

impl Fixture {
    fn restorable(&self) -> Vec<RestorableSessionView> {
        self.handlers
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
    }

    fn restore(&self, id: &str) -> Result<SessionView, SessionError> {
        self.handlers.restore_session.handle(restore(id), output())
    }

    fn discard(&self, ids: &[&str]) -> Result<(), SessionError> {
        self.handlers
            .discard_restorable_sessions
            .handle(DiscardRestorableSessionsCommand {
                session_ids: ids.iter().map(|id| (*id).to_owned()).collect(),
            })
    }
}

fn not_restorable(id: &str, reason: RestoreBlocker) -> SessionError {
    SessionError::NotRestorable {
        session_id: id.to_owned(),
        reason,
    }
}

#[test]
fn the_sessions_left_open_are_listed_with_their_project_and_whether_they_can_be_restored() {
    let fixture = fixture();
    let claude = fixture.create(Some("Fix login"));
    let codex = fixture.create_of(ProviderKindView::Codex, None);
    let closed = fixture.create(None);
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: closed.id,
        })
        .expect("closed");

    fixture.quit();
    let listed = fixture.restorable();

    let as_json: Vec<serde_json::Value> = listed
        .iter()
        .map(|view| serde_json::to_value(view).expect("json"))
        .collect();
    assert_eq!(
        as_json,
        [
            json!({
                "id": claude.id,
                "name": "Fix login",
                "provider": "claude",
                "projectId": fixture.project.to_string(),
                "projectName": "app",
                "projectRoot": ROOT,
                "projectOpen": true,
                "cwd": ROOT,
                "status": { "state": "interrupted" },
                "lastActiveAt": 1_000,
                "restorable": true,
                "notRestorableReason": null,
            }),
            json!({
                "id": codex.id,
                "name": "Codex 1",
                "provider": "codex",
                "projectId": fixture.project.to_string(),
                "projectName": "app",
                "projectRoot": ROOT,
                "projectOpen": true,
                "cwd": ROOT,
                "status": { "state": "interrupted" },
                "lastActiveAt": 1_000,
                "restorable": false,
                "notRestorableReason": "providerSessionUnknown",
            }),
        ]
    );
}

#[test]
fn sessions_of_this_run_are_not_offered() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.exit(&session, &terminal(1), 0);

    assert!(fixture.restorable().is_empty());
}

#[test]
fn restoring_a_claude_session_resumes_its_cli_session_by_id_with_its_name() {
    let mut fixture = fixture();
    let session = fixture.create(Some("Fix login"));
    fixture.quit();
    fixture.drain();

    let view = fixture.restore(&session.id).expect("restored");

    let started = fixture.terminals.started();
    assert_eq!(started.len(), 2);
    let resumed = &started[1];
    assert_eq!(resumed.mode, LaunchMode::Resume);
    assert_eq!(resumed.provider_session_id, session.provider_session_id);
    assert_eq!(resumed.name.as_deref(), Some("Fix login"));
    assert_eq!(resumed.cwd.to_str(), Some(ROOT));
    assert_eq!((resumed.cols, resumed.rows), (120, 40));
    assert_eq!(view.provider_session_id, session.provider_session_id);
    assert_eq!(status_json(&view), json!({ "state": "running" }));
    let statuses: Vec<SessionStatus> = fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::StatusChanged(changed) => Some(changed.status),
            _ => None,
        })
        .collect();
    assert_eq!(statuses, [SessionStatus::Starting, SessionStatus::Running]);
    assert!(fixture.restorable().is_empty(), "restored once");
    assert_eq!(
        fixture.restore(&session.id),
        Err(not_restorable(
            &session.id,
            RestoreBlocker::NothingToRestore
        ))
    );
    assert_eq!(fixture.terminals.started().len(), 2);
}

#[test]
fn a_session_somebody_wrote_to_is_restored_saying_so_and_an_empty_one_is_not() {
    let fixture = fixture();
    let written = fixture.create(Some("Written"));
    let empty = fixture.create(Some("Empty"));
    fixture.report(&written, SessionActivity::Working);
    fixture.report(&empty, SessionActivity::Started);
    fixture.quit();

    fixture.restore(&written.id).expect("restored");
    fixture.restore(&empty.id).expect("restored");

    let started = fixture.terminals.started();
    assert!(started[2].conversation_seen);
    assert!(!started[3].conversation_seen);
}

#[test]
fn a_codex_session_resumes_with_its_bound_id_and_one_without_is_refused() {
    let fixture = fixture();
    fixture.discovery.will_find(&["codex-rollout-id"]);
    let bound = fixture.create_of(ProviderKindView::Codex, None);
    fixture
        .handlers
        .bind_provider_session
        .handle(sessions::BindProviderSessionCommand {
            session_id: sessions::SessionId::parse(&bound.id).expect("uuid"),
        })
        .expect("bound");
    let unbound = fixture.create_of(ProviderKindView::Codex, None);
    fixture.quit();

    fixture.restore(&bound.id).expect("restored");
    let refused = fixture.restore(&unbound.id);

    let started = fixture.terminals.started();
    assert_eq!(started.len(), 3, "the unbound one did not start");
    assert_eq!(started[2].mode, LaunchMode::Resume);
    assert_eq!(
        started[2].provider_session_id.as_deref(),
        Some("codex-rollout-id")
    );
    assert_eq!(
        refused,
        Err(not_restorable(
            &unbound.id,
            RestoreBlocker::ProviderSessionUnknown
        ))
    );
    assert_eq!(
        fixture.restorable().len(),
        1,
        "the unbound one is still offered"
    );
}

#[test]
fn a_session_whose_project_folder_is_gone_cannot_be_restored() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.quit();
    fixture.projects.remove_folder(ROOT);

    let listed = fixture.restorable();
    let refused = fixture.restore(&session.id);

    assert!(!listed[0].restorable);
    assert_eq!(
        serde_json::to_value(&listed[0]).expect("json")["notRestorableReason"],
        "projectRootMissing"
    );
    assert_eq!(
        refused,
        Err(not_restorable(
            &session.id,
            RestoreBlocker::ProjectRootMissing
        ))
    );
    assert_eq!(fixture.terminals.started().len(), 1);
}

#[test]
fn restoring_a_session_of_a_closed_project_opens_the_project_again() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.quit();
    fixture.projects.close(fixture.project);

    assert!(!fixture.restorable()[0].project_open);
    let view = fixture.restore(&session.id).expect("restored");

    assert!(fixture.projects.is_open(fixture.project));
    assert_eq!(
        fixture
            .projects
            .reopened
            .lock()
            .expect("lock")
            .iter()
            .map(|root| root.display().to_string())
            .collect::<Vec<_>>(),
        [ROOT]
    );
    assert_eq!(status_json(&view), json!({ "state": "running" }));
}

#[test]
fn a_session_whose_project_is_unknown_is_listed_by_its_folder_and_not_resumed_elsewhere() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.quit();
    fixture.projects.forget(fixture.project);

    let listed = fixture.restorable();
    let result = fixture.restore(&session.id);

    assert_eq!(listed[0].project_name, "app");
    assert_eq!(listed[0].project_root, ROOT);
    assert!(!listed[0].project_open);
    assert_eq!(
        result,
        Err(SessionError::ProjectNotOpen(fixture.project.to_string()))
    );
    assert_eq!(fixture.terminals.started().len(), 1);
    assert_eq!(fixture.restorable().len(), 1, "still offered");
}

#[test]
fn a_resumed_cli_that_cannot_start_leaves_the_session_failed_and_no_longer_offered() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.quit();
    *fixture.terminals.fail_next_start.lock().expect("lock") = Some(SessionError::launch_failed(
        sessions::LaunchFailure::spawn_failed("claude is gone"),
    ));

    let view = fixture.restore(&session.id).expect("returned");

    assert_eq!(
        status_json(&view),
        json!({ "state": "failed", "failure": { "kind": "spawnFailed", "reason": "claude is gone" } })
    );
    assert!(fixture.restorable().is_empty());
}

#[test]
fn restoring_an_unknown_or_closed_session_is_refused() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.quit();
    fixture.discard(&[&session.id]).expect("discarded");

    assert_eq!(
        fixture.restore(&session.id),
        Err(SessionError::SessionClosed(session.id.clone()))
    );
    assert_eq!(
        fixture.restore("not-an-id"),
        Err(SessionError::InvalidId("not-an-id".to_owned()))
    );
}

#[test]
fn discarding_closes_the_sessions_so_they_are_not_offered_again() {
    let mut fixture = fixture();
    let first = fixture.create(None);
    let second = fixture.create(None);
    let kept = fixture.create(None);
    fixture.quit();
    fixture.drain();

    fixture
        .discard(&[&first.id, &second.id])
        .expect("discarded");

    let closed: Vec<String> = fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::Closed(closed) => Some(closed.session_id.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(closed, [first.id, second.id]);
    assert_eq!(fixture.open_ids(), std::slice::from_ref(&kept.id));
    let offered: Vec<String> = fixture
        .restorable()
        .into_iter()
        .map(|view| view.id)
        .collect();
    assert_eq!(offered, [kept.id]);
    assert_eq!(fixture.terminals.stopped().len(), 0, "nothing ran them");
}

#[test]
fn discarding_refuses_the_whole_list_when_one_cannot_be_discarded() {
    let fixture = fixture();
    let left = fixture.create(None);
    fixture.quit();
    let running = fixture.create(None);

    assert_eq!(
        fixture.discard(&[&left.id, &running.id]),
        Err(not_restorable(
            &running.id,
            RestoreBlocker::NothingToRestore
        ))
    );
    assert_eq!(
        fixture.discard(&[&left.id, &left.id]),
        Err(SessionError::DuplicateSession(left.id.clone()))
    );
    assert_eq!(fixture.open_ids(), [left.id, running.id]);
    assert_eq!(fixture.restorable().len(), 1);
}
