use std::path::Path;

use sessions::SessionId;

use crate::domain::model::review_comment::{ReviewComment, ReviewCommentId};
use crate::domain::types::review_error::ReviewError;

/// Port: where review comments live, across restarts. A save that cannot be persisted changes
/// nothing and fails with `StorageReadOnly` (the database only accepts reads) or `Storage`.
pub(crate) trait ReviewCommentRepository: Send + Sync {
    /// Inserts or replaces each comment, all or none.
    fn save_all(&self, comments: &[ReviewComment]) -> Result<(), ReviewError>;
    fn get(&self, id: ReviewCommentId) -> Result<Option<ReviewComment>, ReviewError>;
    /// Removes it; one that is not there is not an error.
    fn delete(&self, id: ReviewCommentId) -> Result<(), ReviewError>;
    /// The comments session `session_id` has on the worktree at `worktree`, oldest first.
    fn of_context(
        &self,
        session_id: SessionId,
        worktree: &Path,
    ) -> Result<Vec<ReviewComment>, ReviewError>;
    /// The comments not sent yet (draft or outdated) on the worktree at `worktree`, of any
    /// session, oldest first.
    fn unsent_in(&self, worktree: &Path) -> Result<Vec<ReviewComment>, ReviewError>;
}
