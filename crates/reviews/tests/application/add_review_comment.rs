use std::path::PathBuf;

use reviews::{DiffSideView, ReviewCommentStateView, ReviewCommentsChanged, ReviewError};
use sessions::SessionId;

use crate::fakes::{SUBAGENT_WORKTREE, WORKTREE, comment_on, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_comment_is_a_draft_on_its_lines_in_its_sessions_project_and_is_announced() {
    let mut fixture = fixture();

    let view = fixture.add(comment_on(
        fixture.session,
        3,
        "let a = 1;\nlet b = 2;",
        " Name them. ",
    ));

    assert_eq!(view.project_id, fixture.project.to_string());
    assert_eq!(view.session_id, fixture.session.to_string());
    assert_eq!(view.subagent_id, None);
    assert_eq!(view.worktree_path, WORKTREE);
    assert_eq!(view.file, "src/lib.rs");
    assert_eq!(view.side, DiffSideView::New);
    assert_eq!((view.start_line, view.end_line), (3, 4));
    assert_eq!(view.snippet, "let a = 1;\nlet b = 2;");
    assert_eq!(view.body, "Name them.");
    assert_eq!(view.state, ReviewCommentStateView::Draft);
    assert_eq!(view.created_at, 1_000.0);
    assert_eq!(view.sent_at, None);
    assert_eq!(fixture.list(WORKTREE), vec![view]);
    assert_eq!(
        fixture.drain(),
        vec![ReviewCommentsChanged {
            session_id: fixture.session,
            worktree: PathBuf::from(WORKTREE),
        }]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_subagents_comment_is_listed_in_its_own_worktree_context() {
    let fixture = fixture();
    let mut command = comment_on(fixture.session, 1, "x", "why");
    command.subagent_id = Some("a4a24bec287c0acb5".to_owned());
    command.worktree_path = SUBAGENT_WORKTREE.to_owned();
    command.side = DiffSideView::Old;

    let view = fixture.add(command);

    assert_eq!(view.subagent_id.as_deref(), Some("a4a24bec287c0acb5"));
    assert_eq!(view.side, DiffSideView::Old);
    assert_eq!(fixture.list(SUBAGENT_WORKTREE), vec![view]);
    assert!(fixture.list(WORKTREE).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn every_spelling_of_the_worktree_is_one_context() {
    let fixture = fixture();
    let mut command = comment_on(fixture.session, 1, "x", "why");
    command.worktree_path = format!("{WORKTREE}/./");

    let view = fixture.add(command);

    assert_eq!(view.worktree_path, WORKTREE);
    assert_eq!(fixture.list(&format!("{WORKTREE}/")), vec![view]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn bad_input_is_refused_and_nothing_is_saved() {
    let fixture = fixture();
    let refused = |mutate: &dyn Fn(&mut reviews::AddReviewCommentCommand)| {
        let mut command = comment_on(fixture.session, 2, "a\nb", "why");
        mutate(&mut command);
        fixture.handlers.add_review_comment.handle(command)
    };

    assert_eq!(
        refused(&|command| command.body = "  ".to_owned()),
        Err(ReviewError::EmptyBody)
    );
    assert_eq!(
        refused(&|command| command.end_line = 5),
        Err(ReviewError::SnippetMismatch {
            expected: 4,
            got: 2
        })
    );
    assert_eq!(
        refused(&|command| command.start_line = 0),
        Err(ReviewError::InvalidLines { start: 0, end: 3 })
    );
    assert!(matches!(
        refused(&|command| command.worktree_path = "relative/app".to_owned()),
        Err(ReviewError::InvalidPath { ref reason, .. }) if reason == "must be absolute"
    ));
    assert!(matches!(
        refused(&|command| command.worktree_path = "/work/../etc".to_owned()),
        Err(ReviewError::InvalidPath { ref reason, .. }) if reason == "must not contain `.` or `..`"
    ));
    assert!(matches!(
        refused(&|command| command.worktree_path = "/work/a\nb".to_owned()),
        Err(ReviewError::InvalidPath { ref reason, .. })
            if reason == "must not contain control characters"
    ));
    assert!(matches!(
        refused(&|command| command.file = "../outside.rs".to_owned()),
        Err(ReviewError::InvalidPath { .. })
    ));
    assert_eq!(
        refused(&|command| command.subagent_id = Some("../x".to_owned())),
        Err(ReviewError::InvalidId("../x".to_owned()))
    );
    let unknown = SessionId::new().to_string();
    assert_eq!(
        refused(&|command| command.session_id = unknown.clone()),
        Err(ReviewError::SessionNotFound(unknown.clone()))
    );
    assert!(fixture.list(WORKTREE).is_empty());
}
