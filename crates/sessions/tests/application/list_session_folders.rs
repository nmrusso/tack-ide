use std::path::PathBuf;

use sessions::{
    CloseSessionCommand, ListSessionFoldersQuery, ReportSessionActivityCommand, ReportedActivity,
    SessionActivity, SessionId,
};

use crate::fakes::{ROOT, fixture};

#[test]
fn the_open_sessions_work_in_their_launch_folder_and_where_their_cli_went() {
    let fixture = fixture();
    let moved = fixture.create(None);
    let closed = fixture.create(None);
    let worktree = PathBuf::from("/work/app/.claude/worktrees/m1");
    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&moved.id).expect("id"),
                provider_session_id: None,
                cwd: Some(worktree.clone()),
                at: shared::Clock::now(fixture.clock.as_ref()),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: closed.id,
        })
        .expect("closed");

    let mut folders = fixture
        .handlers
        .list_session_folders
        .handle(ListSessionFoldersQuery {});
    folders.sort();

    assert_eq!(folders, [PathBuf::from(ROOT), worktree]);
}

#[test]
fn a_suspended_session_works_nowhere() {
    let fixture = fixture();
    fixture.create(None);
    fixture
        .handlers
        .suspend_project_sessions
        .handle(sessions::SuspendProjectSessionsCommand {
            project_id: fixture.project.to_string(),
        })
        .expect("suspended");

    assert!(
        fixture
            .handlers
            .list_session_folders
            .handle(ListSessionFoldersQuery {})
            .is_empty()
    );
}

/// `session`'s CLI reports it works in `cwd`.
fn moved_to(fixture: &crate::fakes::Fixture, session: &sessions::SessionView, cwd: &str) {
    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: None,
                cwd: Some(PathBuf::from(cwd)),
                at: shared::Clock::now(fixture.clock.as_ref()),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
}

#[test]
fn where_a_cli_went_counts_only_inside_its_project_or_one_of_its_worktrees() {
    let fixture = fixture();
    let sibling = "/work/app-beta";
    fixture.worktrees.list(fixture.project, &[ROOT, sibling]);
    let into_a_sibling_worktree = fixture.create(None);
    let out_of_the_project = fixture.create(None);
    let into_the_parent = fixture.create(None);
    moved_to(&fixture, &into_a_sibling_worktree, "/work/app-beta/src");
    moved_to(&fixture, &out_of_the_project, "/home/someone/.ssh");
    moved_to(&fixture, &into_the_parent, "/work");

    let mut folders = fixture
        .handlers
        .list_session_folders
        .handle(ListSessionFoldersQuery {});
    folders.sort();

    assert_eq!(
        folders,
        [PathBuf::from(ROOT), PathBuf::from("/work/app-beta/src")]
    );
}
