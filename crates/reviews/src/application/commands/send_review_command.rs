use serde::Deserialize;

/// Send every unsent comment (drafts and outdated ones) the session has on the worktree as one
/// message to the session, and mark them sent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SendReviewCommand {
    pub session_id: String,
    pub worktree_path: String,
    /// The subagent whose work it is (the message asks the session to pass it on); `null`: the
    /// session's own.
    pub subagent_id: Option<String>,
    /// An overall note before the comments; `null` or blank: none.
    pub note: Option<String>,
    /// The `message` of the preview the user saw. Only that message is sent: when the review
    /// reads differently now, it is refused (`previewOutdated`).
    pub previewed_message: String,
}
