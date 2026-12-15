use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::application::commands::reanchor_review_comments_command::ReanchorReviewCommentsCommand;
use crate::application::ports::worktree_files::WorktreeFiles;
use crate::application::services::review_comments::ReviewComments;
use crate::domain::types::review_error::ReviewError;

/// The unsent comments of a worktree follow their lines in its files as they are now (each file
/// read once), or become outdated; the ones that changed are saved and their contexts announced
/// (`ReviewCommentsChanged`). A file that cannot be read leaves its comments as they are.
/// Returns how many comments changed.
///
/// Blocking (reads files): `Clone` for async entry points.
#[derive(Clone)]
pub struct ReanchorReviewCommentsHandler {
    comments: ReviewComments,
    files: Arc<dyn WorktreeFiles>,
}

impl ReanchorReviewCommentsHandler {
    pub(crate) fn new(comments: ReviewComments, files: Arc<dyn WorktreeFiles>) -> Self {
        Self { comments, files }
    }

    pub fn handle(&self, command: ReanchorReviewCommentsCommand) -> Result<usize, ReviewError> {
        let _changing = self.comments.one_change_at_a_time();
        let unsent = self.comments.repository().unsent_in(&command.worktree)?;
        let mut texts = BTreeMap::new();
        let mut changed = Vec::new();
        for mut comment in unsent {
            let file = comment.file().clone();
            if !texts.contains_key(&file) {
                let text = self
                    .files
                    .current_text(&command.worktree, &file)
                    .inspect_err(|error| {
                        tracing::debug!(%error, %file, "a commented file could not be read");
                    })
                    .ok();
                texts.insert(file.clone(), text);
            }
            let Some(current) = texts.get(&file).and_then(Option::as_ref) else {
                continue;
            };
            if comment.reanchor(current.as_deref()) {
                changed.push(comment);
            }
        }
        if changed.is_empty() {
            return Ok(0);
        }
        self.comments.repository().save_all(&changed)?;
        let mut announced = BTreeSet::new();
        for comment in &changed {
            if announced.insert(comment.session_id()) {
                self.comments.publish_changed(comment);
            }
        }
        tracing::info!(
            worktree = %command.worktree.display(),
            comments = changed.len(),
            "review comments re-anchored"
        );
        Ok(changed.len())
    }
}
