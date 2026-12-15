use std::path::{Path, PathBuf};

use projects::wiring::ProjectHandlers;
use projects::{
    ListOpenProjectsQuery, ListRecentProjectsQuery, OpenProjectCommand, ProjectError, ProjectId,
};

use crate::application::ports::project_roots::ProjectRoots;
use crate::domain::types::project_location::ProjectLocation;
use crate::domain::types::session_error::SessionError;

/// `ProjectRoots` on the Project module, through its contract: the `ListOpenProjects` and
/// `ListRecentProjects` queries and the `OpenProject` command. Folders are checked on the local
/// filesystem.
pub(crate) struct ModuleProjectRoots {
    projects: ProjectHandlers,
}

impl ModuleProjectRoots {
    pub(crate) fn new(projects: ProjectHandlers) -> Self {
        Self { projects }
    }
}

impl ProjectRoots for ModuleProjectRoots {
    fn open_project_root(&self, project_id: ProjectId) -> Option<PathBuf> {
        let wanted = project_id.to_string();
        self.projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .find(|project| project.id == wanted)
            .map(|project| PathBuf::from(project.root))
    }

    fn project(&self, project_id: ProjectId) -> Option<ProjectLocation> {
        let wanted = project_id.to_string();
        let open = self
            .projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .find(|project| project.id == wanted)
            .map(|project| ProjectLocation {
                name: project.name,
                root: PathBuf::from(project.root),
                is_open: true,
            });
        // A closed project is only known among the recent ones.
        open.or_else(|| {
            self.projects
                .list_recent_projects
                .handle(ListRecentProjectsQuery {})
                .into_iter()
                .find(|project| project.id == wanted)
                .map(|project| ProjectLocation {
                    name: project.name,
                    root: PathBuf::from(project.root),
                    is_open: project.is_open,
                })
        })
    }

    fn root_exists(&self, root: &Path) -> bool {
        root.is_dir()
    }

    fn reopen_project(&self, root: &Path) -> Result<ProjectId, SessionError> {
        let opened = self
            .projects
            .open_project
            .handle(OpenProjectCommand {
                path: root.display().to_string(),
            })
            .map_err(|error| match error {
                ProjectError::StorageReadOnly => SessionError::StorageReadOnly,
                other => {
                    tracing::warn!(error = %other, root = %root.display(), "cannot reopen a session's project");
                    SessionError::ProjectNotOpen(root.display().to_string())
                }
            })?;
        ProjectId::parse(&opened.id).map_err(|_| SessionError::InvalidId(opened.id))
    }
}
