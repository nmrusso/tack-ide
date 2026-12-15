use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use sessions::SessionId;
use shared::MutexExt;

use crate::domain::model::review_comment::{ReviewComment, ReviewCommentId};
use crate::domain::repositories::review_comment_repository::ReviewCommentRepository;
use crate::domain::types::review_error::ReviewError;

/// Review comments in memory only (the application tests); never fails.
#[derive(Default)]
pub(crate) struct InMemoryReviewCommentRepository {
    comments: Mutex<BTreeMap<ReviewCommentId, ReviewComment>>,
}

impl InMemoryReviewCommentRepository {
    fn comments(&self) -> MutexGuard<'_, BTreeMap<ReviewCommentId, ReviewComment>> {
        self.comments.lock_unpoisoned()
    }

    fn matching(&self, keep: impl Fn(&ReviewComment) -> bool) -> Vec<ReviewComment> {
        let mut found: Vec<ReviewComment> = self
            .comments()
            .values()
            .filter(|comment| keep(comment))
            .cloned()
            .collect();
        found.sort_by_key(|comment| (comment.created_at(), comment.id()));
        found
    }
}

impl ReviewCommentRepository for InMemoryReviewCommentRepository {
    fn save_all(&self, comments: &[ReviewComment]) -> Result<(), ReviewError> {
        let mut stored = self.comments();
        for comment in comments {
            stored.insert(comment.id(), comment.clone());
        }
        Ok(())
    }

    fn get(&self, id: ReviewCommentId) -> Result<Option<ReviewComment>, ReviewError> {
        Ok(self.comments().get(&id).cloned())
    }

    fn delete(&self, id: ReviewCommentId) -> Result<(), ReviewError> {
        self.comments().remove(&id);
        Ok(())
    }

    fn of_context(
        &self,
        session_id: SessionId,
        worktree: &Path,
    ) -> Result<Vec<ReviewComment>, ReviewError> {
        Ok(self.matching(|comment| comment.is_in(session_id, worktree)))
    }

    fn unsent_in(&self, worktree: &Path) -> Result<Vec<ReviewComment>, ReviewError> {
        Ok(self.matching(|comment| comment.worktree() == worktree && comment.is_unsent()))
    }
}
