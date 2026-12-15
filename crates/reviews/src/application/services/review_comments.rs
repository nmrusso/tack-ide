use std::sync::{Arc, Mutex, MutexGuard};

use shared::{Clock, EventBus, MutexExt, Timestamp};

use crate::domain::events::review_comments_changed::ReviewCommentsChanged;
use crate::domain::model::review_comment::{ReviewComment, ReviewCommentId};
use crate::domain::repositories::review_comment_repository::ReviewCommentRepository;
use crate::domain::types::review_error::ReviewError;

/// What every handler that changes review comments shares: the repository, the clock, the bus
/// and one lock, so a send and a re-anchor never interleave on the same comments.
#[derive(Clone)]
pub(crate) struct ReviewComments {
    repository: Arc<dyn ReviewCommentRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<ReviewCommentsChanged>>,
    changing: Arc<Mutex<()>>,
}

impl ReviewComments {
    pub(crate) fn new(
        repository: Arc<dyn ReviewCommentRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ReviewCommentsChanged>>,
    ) -> Self {
        Self {
            repository,
            clock,
            events,
            changing: Arc::new(Mutex::new(())),
        }
    }

    /// Held while a handler changes comments: the others wait.
    pub(crate) fn one_change_at_a_time(&self) -> MutexGuard<'_, ()> {
        self.changing.lock_unpoisoned()
    }

    pub(crate) fn now(&self) -> Timestamp {
        self.clock.now()
    }

    pub(crate) fn repository(&self) -> &dyn ReviewCommentRepository {
        self.repository.as_ref()
    }

    pub(crate) fn find(&self, id: ReviewCommentId) -> Result<ReviewComment, ReviewError> {
        self.repository
            .get(id)?
            .ok_or_else(|| ReviewError::CommentNotFound(id.to_string()))
    }

    /// Announces that the comments of `comment`'s context changed.
    pub(crate) fn publish_changed(&self, comment: &ReviewComment) {
        self.events.publish(ReviewCommentsChanged {
            session_id: comment.session_id(),
            worktree: comment.worktree().to_path_buf(),
        });
    }
}
