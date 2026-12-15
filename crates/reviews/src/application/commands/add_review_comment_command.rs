use serde::Deserialize;

use crate::application::mappers::diff_side_view::DiffSideView;

/// Comment lines of a diff: `startLine`–`endLine` (1-based, inclusive) of `file` on `side`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AddReviewCommentCommand {
    /// The session whose work it is (a subagent's parent session).
    pub session_id: String,
    /// The subagent whose work it is; `null`: the session's own.
    pub subagent_id: Option<String>,
    /// The root of the worktree the diff is of (absolute).
    pub worktree_path: String,
    /// Relative to the worktree root, as the change lists give it.
    pub file: String,
    pub side: DiffSideView,
    pub start_line: u32,
    pub end_line: u32,
    /// The commented lines as shown, joined with `\n` (one per line of the range).
    pub snippet: String,
    /// What it says (trimmed; 1–10000 characters).
    pub body: String,
}
