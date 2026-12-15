use serde_json::json;
use sessions::{ResyncSessionActivityCommand, SessionActivity};

use crate::fakes::{Fixture, fixture, status_json, terminal};

fn resync(fixture: &Fixture) -> usize {
    fixture
        .handlers
        .resync_session_activity
        .handle(ResyncSessionActivityCommand { skipped: 3 })
        .expect("resynced")
}

#[test]
fn after_lost_reports_an_idle_session_that_prints_is_working() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.report(&session, SessionActivity::Idle);

    assert_eq!(resync(&fixture), 1);
    fixture.advance(30);
    fixture.terminals.print(&terminal(1), 10);
    fixture.track_output();

    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "working" })
    );
}

#[test]
fn a_session_that_never_reported_has_nothing_to_resync() {
    let fixture = fixture();
    fixture.create(None);

    assert_eq!(resync(&fixture), 0);
}
