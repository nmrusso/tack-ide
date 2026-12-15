//! A session's active worktree: the worktree of its project its own folder is in. Only its main
//! agent moves it (a hook's `cwd`, `EnterWorktree` / `ExitWorktree`); a subagent's work, or the
//! paths its tool calls touch, never do (TECHNICAL.md §3.5 Project, "The session owns the
//! worktree"). The worktree it works in (`workWorktree`, TECHNICAL.md §3.5 Session, "Location"):
//! the linked worktree it last moved into, kept while its hooks report the main checkout again
//! and when it comes back from a set.

use std::path::PathBuf;

use sessions::{
    ReportSessionActivityCommand, ReportedActivity, RestoreSessionSetCommand,
    SaveSessionForLaterCommand, SessionActivity, SessionEvent, SessionId, SessionView,
    SessionWorkContextChanged,
};
use shared::Clock;

use crate::fakes::{Fixture, ROOT, fixture};

const ALPHA: &str = "/work/app/.claude/worktrees/alpha";
const BETA: &str = "/work/app/.claude/worktrees/beta";

/// `session`'s CLI reports working, from `cwd` (`None`: the report names no folder of the
/// session, as a subagent's hook does).
fn report(fixture: &Fixture, session: &SessionView, cwd: Option<&str>) {
    fixture.advance(1);
    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: session.provider_session_id.clone(),
                cwd: cwd.map(PathBuf::from),
                at: fixture.clock.now(),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
}

fn work_contexts(fixture: &mut Fixture) -> Vec<PathBuf> {
    fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::WorkContextChanged(SessionWorkContextChanged { worktree, .. }) => {
                Some(worktree)
            }
            _ => None,
        })
        .collect()
}

fn moves(events: &[SessionEvent]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, SessionEvent::LocationChanged(_)))
        .count()
}

#[test]
fn its_main_agent_moving_into_a_worktree_makes_it_active() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    assert_eq!(session.active_worktree, None);
    fixture.drain();

    report(&fixture, &session, Some(ALPHA));

    let events = fixture.drain();
    let moved = events
        .iter()
        .position(|event| matches!(event, SessionEvent::LocationChanged(_)));
    let attributed = events
        .iter()
        .position(|event| matches!(event, SessionEvent::WorkContextChanged(_)));
    assert!(moved.is_some() && attributed.is_some(), "{events:?}");
    assert!(moved < attributed, "the move, then the work context");
    assert_eq!(
        fixture.view(&session.id).active_worktree.as_deref(),
        Some(ALPHA)
    );
}

#[test]
fn its_main_agent_moving_back_to_the_root_makes_the_main_worktree_active() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    fixture.drain();

    report(&fixture, &session, Some(ROOT));

    assert_eq!(work_contexts(&mut fixture), [PathBuf::from(ROOT)]);
}

#[test]
fn a_report_naming_no_folder_of_the_session_leaves_it_where_it_is() {
    // A subagent working in a worktree: its hooks name no folder of the session.
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    fixture.drain();

    report(&fixture, &session, None);
    report(&fixture, &session, None);

    let events = fixture.drain();
    assert_eq!(moves(&events), 0, "{events:?}");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SessionEvent::WorkContextChanged(_))),
        "{events:?}"
    );
    assert_eq!(fixture.view(&session.id).active_worktree, None);
}

#[test]
fn reporting_the_same_folder_again_changes_nothing() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    fixture.drain();

    report(&fixture, &session, Some(ALPHA));

    assert!(work_contexts(&mut fixture).is_empty());
}

#[test]
fn a_project_without_worktrees_attributes_nothing() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    report(&fixture, &session, Some("/work/app/src"));

    assert!(work_contexts(&mut fixture).is_empty());
    assert_eq!(fixture.view(&session.id).active_worktree, None);
}

#[test]
fn a_stale_report_attributes_nothing() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, None);
    fixture.drain();
    let stale = ReportedActivity {
        session_id: SessionId::parse(&session.id).expect("id"),
        provider_session_id: session.provider_session_id.clone(),
        cwd: Some(PathBuf::from(ALPHA)),
        at: shared::Timestamp::from_millis(0),
        fired: None,
        tool: None,
        activity: SessionActivity::Working,
    };

    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand { report: stale })
        .expect("reported");

    assert!(work_contexts(&mut fixture).is_empty());
}

/// The worktree each `workContextChanged` says the session works in.
fn worked_in(fixture: &mut Fixture) -> Vec<Option<PathBuf>> {
    fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::WorkContextChanged(SessionWorkContextChanged {
                work_worktree, ..
            }) => Some(work_worktree),
            _ => None,
        })
        .collect()
}

#[test]
fn going_back_and_forth_to_the_main_checkout_keeps_the_worktree_it_works_in() {
    // The hooks' `cwd` of a real run: the worktree, the main checkout, again and again.
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    fixture.drain();

    for cwd in [ALPHA, ROOT, ALPHA, ROOT] {
        report(&fixture, &session, Some(cwd));
    }

    assert_eq!(
        worked_in(&mut fixture),
        vec![Some(PathBuf::from(ALPHA)); 4],
        "every change says it still works in its worktree"
    );
    let view = fixture.view(&session.id);
    assert_eq!(view.active_worktree.as_deref(), Some(ROOT), "where it is");
    assert_eq!(
        view.work_worktree.as_deref(),
        Some(ALPHA),
        "what it works on"
    );
}

#[test]
fn a_folder_of_no_worktree_keeps_the_worktree_it_works_in() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    fixture.drain();

    report(&fixture, &session, Some("/tmp/elsewhere"));

    assert!(worked_in(&mut fixture).is_empty());
    assert_eq!(
        fixture.view(&session.id).work_worktree.as_deref(),
        Some(ALPHA)
    );
}

#[test]
fn moving_into_another_worktree_replaces_the_worktree_it_works_in() {
    let mut fixture = fixture();
    fixture
        .worktrees
        .list(fixture.project, &[ROOT, ALPHA, BETA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    report(&fixture, &session, Some(ROOT));
    fixture.drain();

    report(&fixture, &session, Some(BETA));

    assert_eq!(worked_in(&mut fixture), [Some(PathBuf::from(BETA))]);
    assert_eq!(
        fixture.view(&session.id).work_worktree.as_deref(),
        Some(BETA)
    );
}

#[test]
fn the_main_checkout_alone_is_no_worktree_it_works_in() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    report(&fixture, &session, Some(ROOT));
    fixture.drain();

    report(&fixture, &session, Some("/work/app/src"));

    assert!(worked_in(&mut fixture).is_empty(), "still in the main one");
    assert_eq!(
        fixture.view(&session.id).work_worktree.as_deref(),
        Some(ALPHA)
    );
}

#[test]
fn a_session_saved_for_later_comes_back_working_in_its_worktree_without_any_hook() {
    let mut fixture = fixture();
    fixture.worktrees.list(fixture.project, &[ROOT, ALPHA]);
    let session = fixture.create(None);
    report(&fixture, &session, Some(ALPHA));
    report(&fixture, &session, Some(ROOT));
    let saved = fixture
        .handlers
        .save_session_for_later
        .handle(SaveSessionForLaterCommand {
            session_id: session.id.clone(),
        })
        .expect("saved");
    fixture.drain();

    fixture
        .handlers
        .restore_session_set
        .handle(RestoreSessionSetCommand {
            set_id: saved.id,
            forget: false,
        })
        .expect("restored");

    let created = fixture.drain().into_iter().find_map(|event| match event {
        SessionEvent::Created(created) => Some(SessionView::from(&created.session)),
        _ => None,
    });
    assert_eq!(
        created.and_then(|view| view.work_worktree),
        Some(ALPHA.to_owned()),
        "announced with it"
    );
    let view = fixture.view(&session.id);
    assert_eq!(view.work_worktree.as_deref(), Some(ALPHA));
    assert_eq!(view.cwd, ROOT, "restored at its launch folder");
    assert_eq!(view.active_worktree, None);
}
