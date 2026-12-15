//! Use cases of the Reviews module against in-memory fakes of its ports (`ReviewSessions`,
//! `SubagentDirectory`, `WorktreeFiles`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod add_review_comment;
mod edit_and_delete;
mod fakes;
mod reanchor_review_comments;
mod send_review;
