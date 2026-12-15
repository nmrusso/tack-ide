//! Reviews module (TECHNICAL.md §3.5 Reviews, Changes, Project "Subagents in the sidebar" and
//! "Context"): comments on lines of a diff, sent to the agent that made the changes as one
//! message, so it applies them.
//!
//! - A comment is anchored to a file of a worktree, a side of the diff (`old` / `new`) and a
//!   line range, and quotes those lines (its snippet). It belongs to a session (and its
//!   project) and, when the work is a subagent's, to that subagent. Comments are saved in
//!   SQLite (`review_comments`) and survive restarts.
//! - A context is a session's comments on one worktree (the session's own work, or a
//!   subagent's in its worktree). `ListReviewComments` lists them; `Add` / `Update` / `Delete`
//!   change them (a sent comment is not edited any more).
//! - `SendReview` composes every unsent comment of a context into one Markdown message
//!   (per comment `path:lines`, the quoted lines and the comment; plus an optional overall
//!   note) and writes it to the session through the Session module's `SendToSession` (a
//!   bracketed paste, then Enter), then marks them sent with the time. A subagent cannot be
//!   written to: its review goes to its parent session, names the subagent (type and
//!   description from the Agents module, while the app knows it) and its worktree, and asks to
//!   pass it on while it runs or to apply it otherwise. A working agent's CLI queues the
//!   message (`queued`); a session whose CLI cannot take it refuses it and nothing is marked.
//!   `PreviewReview` returns the message without sending it, with what its quoted text holds
//!   that the user should know of (`@path`-like references, invisible characters); `SendReview`
//!   takes that message back and refuses a review that reads differently now.
//! - Re-anchoring: `ChangesUpdated` (a shown worktree's files or git state changed) makes the
//!   worktree's unsent new-side comments follow their lines (same place, else the nearest
//!   place the snippet appears whole), or marks them outdated (still sendable, quoting their
//!   original lines). Files are read through the Changes module's `Git` port.
//! - Every change is published as `ReviewCommentsChanged` and reaches the UI as
//!   `review-comments-changed` (`{ sessionId, worktreePath }`).
//! - Handlers are synchronous and blocking (SQLite, files, the terminal): Tauri commands run
//!   them on a blocking thread.
//!
//! Contract: the event, the ports, the commands/queries, the views, the domain model and types
//! the ports name, the Tauri commands and `wiring`.
//! `ReanchorReviewCommentsCommand` (the `ChangesUpdated` handler's) is exported only with the
//! `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::add_review_comment_command::AddReviewCommentCommand;
pub use application::commands::delete_review_comment_command::DeleteReviewCommentCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::reanchor_review_comments_command::ReanchorReviewCommentsCommand;
pub use application::commands::send_review_command::SendReviewCommand;
pub use application::commands::update_review_comment_command::UpdateReviewCommentCommand;
pub use application::mappers::diff_side_view::DiffSideView;
pub use application::mappers::input_delivery_view::InputDeliveryView;
pub use application::mappers::quoted_text_warnings_view::QuotedTextWarningsView;
pub use application::mappers::review_comment_state_view::ReviewCommentStateView;
pub use application::mappers::review_comment_view::ReviewCommentView;
pub use application::mappers::review_target_view::ReviewTargetView;
pub use application::ports::review_sessions::ReviewSessions;
pub use application::ports::subagent_directory::SubagentDirectory;
pub use application::ports::worktree_files::WorktreeFiles;
pub use application::queries::list_review_comments_query::ListReviewCommentsQuery;
pub use application::queries::preview_review_query::PreviewReviewQuery;
pub use domain::events::review_comments_changed::ReviewCommentsChanged;
pub use domain::types::review_error::ReviewError;
pub use domain::types::review_target::ReviewTarget;
pub use presentation::commands::add_review_comment::add_review_comment;
pub use presentation::commands::delete_review_comment::delete_review_comment;
pub use presentation::commands::list_review_comments::list_review_comments;
pub use presentation::commands::preview_review::preview_review;
pub use presentation::commands::send_review::send_review;
pub use presentation::commands::update_review_comment::update_review_comment;
