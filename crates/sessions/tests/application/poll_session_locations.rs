//! A Codex session (no `cwd` with every step) is followed through its process's folder, with
//! the same rules as a hook's `cwd`.

use std::path::Path;

use sessions::{PollSessionLocationsCommand, SessionEvent};

use crate::fakes::{ROOT, fixture, terminal};

const ALPHA: &str = "/work/app/.claude/worktrees/alpha";

fn poll(fixture: &crate::fakes::Fixture) {
    fixture
        .handlers
        .poll_session_locations
        .handle(PollSessionLocationsCommand {});
}

#[test]
fn a_codex_session_moving_into_a_worktree_is_followed_and_attributed() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create_codex(None);
    fixture.drain();

    fixture.terminals.move_to(&terminal(1), ALPHA);
    poll(&fixture);

    let events = fixture.drain();
    assert!(
        events.iter().any(|event| matches!(
            event,
            SessionEvent::LocationChanged(moved) if moved.cwd == Path::new(ALPHA)
        )),
        "{events:?}"
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SessionEvent::WorkContextChanged(changed) if changed.worktree == Path::new(ALPHA)
    )));
    assert_eq!(
        fixture.view(&session.id).active_worktree.as_deref(),
        Some(ALPHA)
    );

    poll(&fixture);
    assert!(fixture.drain().is_empty(), "it did not move again");
}

#[test]
fn claude_sessions_are_not_polled() {
    let mut fixture = fixture();
    fixture.create(None);
    fixture.drain();

    fixture.terminals.move_to(&terminal(1), ALPHA);
    poll(&fixture);

    assert!(fixture.drain().is_empty());
}

#[test]
fn a_process_whose_folder_cannot_be_told_changes_nothing() {
    let mut fixture = fixture();
    fixture.create_codex(None);
    fixture.drain();

    poll(&fixture);

    assert!(fixture.drain().is_empty());
}
