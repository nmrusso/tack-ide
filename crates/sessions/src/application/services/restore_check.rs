use std::sync::Arc;

use crate::application::ports::project_roots::ProjectRoots;
use crate::domain::model::session::Session;
use crate::domain::types::project_location::ProjectLocation;
use crate::domain::types::restore_blocker::RestoreBlocker;

/// Whether a session can be restored now: its own rule (`Session::restore_blocker`) and its
/// project's folder. Shared by listing and restoring.
#[derive(Clone)]
pub(crate) struct RestoreCheck {
    projects: Arc<dyn ProjectRoots>,
}

impl RestoreCheck {
    pub(crate) fn new(projects: Arc<dyn ProjectRoots>) -> Self {
        Self { projects }
    }

    /// Its project (when the Project module does not know it: its cwd, closed) and why it
    /// cannot be restored, if it cannot. Blocking (asks the filesystem).
    pub(crate) fn check(&self, session: &Session) -> (ProjectLocation, Option<RestoreBlocker>) {
        let project = self
            .projects
            .project(session.project_id())
            .unwrap_or_else(|| ProjectLocation {
                name: session.cwd().file_name().map_or_else(
                    || session.cwd().display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                ),
                root: session.cwd().to_owned(),
                is_open: false,
            });
        let blocker = session.restore_blocker().or_else(|| {
            (!self.projects.root_exists(&project.root))
                .then_some(RestoreBlocker::ProjectRootMissing)
        });
        (project, blocker)
    }
}
