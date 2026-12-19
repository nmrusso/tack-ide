use std::path::PathBuf;

use reviews::{DiffSideView, ReanchorReviewCommentsCommand, ReviewCommentStateView};

use crate::fakes::{WORKTREE, comment_on, fixture};

fn reanchor() -> ReanchorReviewCommentsCommand {
    ReanchorReviewCommentsCommand {
        worktree: PathBuf::from(WORKTREE),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn drafts_follow_their_lines_and_vanished_ones_become_outdated_but_stay_sendable() {
    let mut fixture = fixture();
    let moved = fixture.add(comment_on(fixture.session, 2, "b", "Moved."));
    let gone = fixture.add(comment_on(fixture.session, 3, "c", "Gone."));
    let kept = fixture.add(comment_on(fixture.session, 1, "a", "Kept."));
    fixture
        .files
        .put(WORKTREE, "src/lib.rs", Some("a\nnew\nb\n"));
    fixture.drain();

    let changed = fixture
        .handlers
        .reanchor_review_comments
        .handle(reanchor())
        .expect("re-anchored");

    assert_eq!(changed, 2);
    assert_eq!(
        *fixture.files.reads.lock().expect("lock"),
        1,
        "each file is read once"
    );
    let listed = fixture.list(WORKTREE);
    let find = |id: &str| {
        listed
            .iter()
            .find(|comment| comment.id == id)
            .expect("listed")
    };
    assert_eq!(
        (find(&moved.id).start_line, find(&moved.id).state),
        (3, ReviewCommentStateView::Draft)
    );
    assert_eq!(find(&gone.id).state, ReviewCommentStateView::Outdated);
    assert_eq!(find(&gone.id).snippet, "c");
    assert_eq!(find(&kept.id), &kept);
    assert_eq!(fixture.drain().len(), 1);

    let sent = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None))
        .expect("sent");
    assert_eq!(sent.comments.len(), 3);
    assert!(
        sent.message.contains(
            "`src/lib.rs:3`\n\nThese lines changed since this comment; they are quoted as they \
             were.\n\n```\nc\n```"
        ),
        "{}",
        sent.message
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_deleted_file_makes_its_comments_outdated_and_an_unreadable_one_leaves_them() {
    let fixture = fixture();
    let deleted = fixture.add(comment_on(fixture.session, 1, "a", "x"));
    let mut elsewhere = comment_on(fixture.session, 1, "a", "y");
    elsewhere.file = "src/other.rs".to_owned();
    let unreadable = fixture.add(elsewhere);
    fixture.files.put(WORKTREE, "src/lib.rs", None);

    fixture
        .handlers
        .reanchor_review_comments
        .handle(reanchor())
        .expect("re-anchored");

    let listed = fixture.list(WORKTREE);
    assert_eq!(listed[0].id, deleted.id);
    assert_eq!(listed[0].state, ReviewCommentStateView::Outdated);
    assert_eq!(listed[1], unreadable);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn old_side_and_sent_comments_and_other_worktrees_are_left_alone() {
    let mut fixture = fixture();
    let mut old = comment_on(fixture.session, 1, "a", "x");
    old.side = DiffSideView::Old;
    let old = fixture.add(old);
    let mut other = comment_on(fixture.session, 1, "a", "y");
    other.worktree_path = "/work/other".to_owned();
    fixture.add(other);
    fixture.files.put(WORKTREE, "src/lib.rs", Some("z\n"));
    fixture.drain();

    let changed = fixture
        .handlers
        .reanchor_review_comments
        .handle(reanchor())
        .expect("re-anchored");

    assert_eq!(changed, 0);
    assert_eq!(fixture.list(WORKTREE), vec![old]);
    assert!(fixture.drain().is_empty());
}
