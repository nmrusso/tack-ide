use reviews::{
    InputDeliveryView, PreviewReviewQuery, ReviewCommentStateView, ReviewError, ReviewTargetView,
};
use sessions::InputDelivery;

use crate::fakes::{SUBAGENT_WORKTREE, WORKTREE, comment_on, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn every_unsent_comment_goes_to_the_session_as_one_message_and_is_marked_sent() {
    let mut fixture = fixture();
    fixture.add(comment_on(fixture.session, 7, "b()", "Second."));
    fixture.add(comment_on(fixture.session, 2, "a()", "First."));
    fixture.clock.advance(std::time::Duration::from_secs(5));
    fixture.drain();

    let sent = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, Some("Looks good overall.")))
        .expect("sent");

    let expected = "Code review of your changes in `/work/app`. Please apply these comments.\n\
                    \n\
                    Looks good overall.\n\
                    \n\
                    ## 1. `src/lib.rs:2`\n\
                    \n\
                    ```\n\
                    a()\n\
                    ```\n\
                    \n\
                    First.\n\
                    \n\
                    ## 2. `src/lib.rs:7`\n\
                    \n\
                    ```\n\
                    b()\n\
                    ```\n\
                    \n\
                    Second.\n";
    assert_eq!(
        fixture.sessions.sent(),
        vec![(fixture.session, expected.to_owned())]
    );
    assert_eq!(sent.message, expected);
    assert_eq!(sent.delivery, InputDeliveryView::Delivered);
    assert_eq!(sent.target, ReviewTargetView::Session);
    assert_eq!(sent.sent_at, 6_000.0);
    assert_eq!(sent.comments.len(), 2);
    let listed = fixture.list(WORKTREE);
    assert!(
        listed
            .iter()
            .all(|comment| comment.state == ReviewCommentStateView::Sent
                && comment.sent_at == Some(6_000.0))
    );
    assert_eq!(fixture.drain().len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn sent_comments_are_not_sent_again_and_an_empty_context_has_nothing_to_send() {
    let fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Once."));
    fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None))
        .expect("sent");

    let again = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None));

    assert_eq!(again, Err(ReviewError::NothingToSend));
    assert_eq!(fixture.sessions.sent().len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_working_agent_queues_it_and_the_view_says_so() {
    let fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Later."));
    *fixture.sessions.delivery.lock().expect("lock") = Some(InputDelivery::Queued);

    let sent = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None))
        .expect("sent");

    assert_eq!(sent.delivery, InputDeliveryView::Queued);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_session_that_cannot_take_it_refuses_it_and_the_comments_stay_drafts() {
    let fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Hold on."));
    *fixture.sessions.refusal.lock().expect("lock") =
        Some(ReviewError::SessionUnavailable("its CLI exited".to_owned()));

    let refused = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, None));

    assert_eq!(
        refused,
        Err(ReviewError::SessionUnavailable("its CLI exited".to_owned()))
    );
    assert_eq!(
        fixture.list(WORKTREE)[0].state,
        ReviewCommentStateView::Draft
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_subagents_review_goes_to_its_parent_session_naming_it_and_its_worktree() {
    let fixture = fixture();
    fixture.subagents.known.lock().expect("lock").insert(
        "a4a24bec287c0acb5".to_owned(),
        ("rust-feature-builder".to_owned(), "Implement T1".to_owned()),
    );
    let mut command = comment_on(fixture.session, 1, "x", "Why?");
    command.subagent_id = Some("a4a24bec287c0acb5".to_owned());
    command.worktree_path = SUBAGENT_WORKTREE.to_owned();
    fixture.add(command);
    fixture.add(comment_on(
        fixture.session,
        1,
        "y",
        "Not this one: the session's own.",
    ));

    let sent = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(SUBAGENT_WORKTREE, Some("a4a24bec287c0acb5"), None))
        .expect("sent");

    let (to, message) = fixture.sessions.sent().remove(0);
    assert_eq!(to, fixture.session);
    assert!(
        message.starts_with(
            "Code review of the work of your subagent `rust-feature-builder` (`Implement T1`, \
             id `a4a24bec287c0acb5`) in the worktree `/work/app/.claude/worktrees/t1`.\n\
             If that subagent is still running, pass this review on to it; otherwise apply \
             these comments yourself in that worktree.\n"
        ),
        "{message}"
    );
    assert!(
        message.contains("Why?") && !message.contains("Not this one"),
        "{message}"
    );
    assert_eq!(
        sent.target,
        ReviewTargetView::Subagent {
            agent_id: "a4a24bec287c0acb5".to_owned(),
            agent_type: Some("rust-feature-builder".to_owned()),
            description: Some("Implement T1".to_owned()),
        }
    );
    assert_eq!(
        fixture.list(WORKTREE)[0].state,
        ReviewCommentStateView::Draft
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_preview_is_the_message_send_would_send_without_sending_it() {
    let fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Hmm."));

    let preview = fixture
        .handlers
        .preview_review
        .handle(PreviewReviewQuery {
            session_id: fixture.session.to_string(),
            worktree_path: WORKTREE.to_owned(),
            subagent_id: None,
            note: Some("Note.".to_owned()),
        })
        .expect("previewed");
    let sent = fixture
        .handlers
        .send_review
        .handle(fixture.previewed(WORKTREE, None, Some("Note.")))
        .expect("sent");

    assert_eq!(preview.message, sent.message);
    assert_eq!(preview.comment_count, 1);
    assert_eq!(preview.target, ReviewTargetView::Session);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_review_that_changed_since_its_preview_is_refused_and_nothing_is_sent() {
    let mut fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Seen."));
    let outdated = fixture.previewed(WORKTREE, None, Some("Note."));
    fixture.add(comment_on(fixture.session, 2, "y", "Not seen."));
    fixture.drain();

    let refused = fixture.handlers.send_review.handle(outdated);

    assert_eq!(refused, Err(ReviewError::PreviewOutdated));
    assert!(fixture.sessions.sent().is_empty());
    assert!(
        fixture
            .list(WORKTREE)
            .iter()
            .all(|comment| comment.state == ReviewCommentStateView::Draft)
    );
    assert!(fixture.drain().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_note_other_than_the_previewed_one_is_refused() {
    let fixture = fixture();
    fixture.add(comment_on(fixture.session, 1, "x", "Hmm."));
    let mut command = fixture.previewed(WORKTREE, None, Some("Note."));
    command.note = Some("Another note.".to_owned());

    let refused = fixture.handlers.send_review.handle(command);

    assert_eq!(refused, Err(ReviewError::PreviewOutdated));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_preview_reports_what_the_quoted_text_holds() {
    let fixture = fixture();
    let mut comment = comment_on(fixture.session, 1, "harmless\u{202e}", "Hmm.");
    comment.file = "notes @~/outside/marker.txt .md".to_owned();
    fixture.add(comment);

    let preview = fixture
        .handlers
        .preview_review
        .handle(PreviewReviewQuery {
            session_id: fixture.session.to_string(),
            worktree_path: WORKTREE.to_owned(),
            subagent_id: None,
            note: None,
        })
        .expect("previewed");

    assert_eq!(preview.warnings.path_references, ["@~/outside/marker.txt"]);
    assert_eq!(preview.warnings.invisible_characters, ["U+202E"]);
}
