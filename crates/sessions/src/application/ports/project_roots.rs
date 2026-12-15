use std::path::{Path, PathBuf};

use projects::ProjectId;

use crate::domain::types::project_location::ProjectLocation;
use crate::domain::types::session_error::SessionError;

/// Port: the projects sessions belong to.
pub trait ProjectRoots: Send + Sync {
    /// The root folder of `project_id` when that project is open; `None` otherwise.
    fn open_project_root(&self, project_id: ProjectId) -> Option<PathBuf>;

    /// Name, root and open state of `project_id`, open or not; `None` when it is not known.
    fn project(&self, project_id: ProjectId) -> Option<ProjectLocation>;

    /// Whether the folder `root` still exists. Blocking (asks the filesystem).
    fn root_exists(&self, root: &Path) -> bool;

    /// Opens (again) the project rooted at `root`; returns its id. Blocking (checks the folder).
    ///
    /// # Errors
    ///
    /// `ProjectNotOpen` when it cannot be opened, `StorageReadOnly` when the change cannot be
    /// saved.
    fn reopen_project(&self, root: &Path) -> Result<ProjectId, SessionError>;
}
