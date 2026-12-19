use reviews::{DeleteReviewCommentCommand, ReviewError, UpdateReviewCommentCommand};

use crate::fakes::{WORKTREE, comment_on, fixture};

fn update(id: &str, body: &str) -> UpdateReviewCommentCommand {
    UpdateReviewCommentCommand {
        comment_id: id.to_owned(),
        body: body.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_draft_can_be_edited_and_the_change_is_announced() {
    let mut fixture = fixture();
    let comment = fixture.add(comment_on(fixture.session, 1, "x", "first"));
    fixture.drain();

    let edited = fixture
        .handlers
        .update_review_comment
        .handle(update(&comment.id, " second "))
        .expect("edited");
    let same = fixture
        .handlers
        .update_review_comment
        .handle(update(&comment.id, "second"))
        .expect("unchanged");

    assert_eq!(edited.body, "second");
    assert_eq!(same, edited);
    assert_eq!(fixture.drain().len(), 1, "only a real change is announced");
    assert_eq!(fixture.list(WORKTREE)[0].body, "second");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_sent_comment_cannot_be_edited_but_can_be_deleted() {
    let mut fixture = fixture();
    let comment = fixture.add(comment_on(fixture.session, 1, "x", "first"));
    fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None))
        .expect("sent");
    fixture.drain();

    let edited = fixture
        .handlers
        .update_review_comment
        .handle(update(&comment.id, "again"));
    let deleted = fixture
        .handlers
        .delete_review_comment
        .handle(DeleteReviewCommentCommand {
            comment_id: comment.id.clone(),
        });

    assert_eq!(edited, Err(ReviewError::AlreadySent(comment.id)));
    assert_eq!(deleted, Ok(()));
    assert!(fixture.list(WORKTREE).is_empty());
    assert_eq!(fixture.drain().len(), 1);
}

#[test]
fn an_unknown_or_malformed_comment_id_is_refused() {
    let fixture = fixture();
    let unknown = shared::Id::<()>::new().to_string();

    let missing = fixture
        .handlers
        .delete_review_comment
        .handle(DeleteReviewCommentCommand {
            comment_id: unknown.clone(),
        });
    let malformed = fixture
        .handlers
        .update_review_comment
        .handle(update("nope", "x"));

    assert_eq!(missing, Err(ReviewError::CommentNotFound(unknown)));
    assert_eq!(malformed, Err(ReviewError::InvalidId("nope".to_owned())));
}
