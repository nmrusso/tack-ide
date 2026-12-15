use std::path::Path;
use std::sync::Arc;

use crate::application::ports::worktree_change_listener::WorktreeChangeListener;
use crate::domain::model::project::ProjectId;
use crate::domain::types::project_error::ProjectError;

/// Port: follows a repository's worktree registry on disk (`<git-common-dir>/worktrees` and
/// `HEAD`), so a worktree added or removed outside the app is seen.
pub trait WorktreeWatcher: Send + Sync {
    /// Starts (or replaces) watching the repository whose common git dir is `repository` for
    /// `project_id`; changes are reported to `listener`, debounced.
    ///
    /// # Errors
    ///
    /// A `ProjectError` when the watch cannot be started.
    fn watch(
        &self,
        project_id: ProjectId,
        repository: &Path,
        listener: Arc<dyn WorktreeChangeListener>,
    ) -> Result<(), ProjectError>;

    /// Stops watching `project_id` (nothing happens when it is not watched).
    fn unwatch(&self, project_id: ProjectId);

    /// The projects watched now.
    fn watched(&self) -> Vec<ProjectId>;
}
