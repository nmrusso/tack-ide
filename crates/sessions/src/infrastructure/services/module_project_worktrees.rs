use std::path::{Path, PathBuf};

use projects::wiring::ProjectHandlers;
use projects::{
    CreateProjectWorktreeCommand, FindContainingWorktreeQuery, KnownProjectWorktreesQuery,
    ListOpenProjectsQuery, ProjectError, ProjectId, WorktreeMode, WorktreeName,
    WorktreeNameTemplate, WorktreeSettings,
};

use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::worktree_kind::WorktreeKind;
use shared::FailureCause;

/// `ProjectWorktrees` on the Project module, through its contract: `FindContainingWorktree`
/// and `KnownProjectWorktrees` (over the last listing), the projects' views for their
/// settings, and `CreateProjectWorktree`.
pub(crate) struct ModuleProjectWorktrees {
    projects: ProjectHandlers,
}

impl ModuleProjectWorktrees {
    pub(crate) fn new(projects: ProjectHandlers) -> Self {
        Self { projects }
    }
}

impl ProjectWorktrees for ModuleProjectWorktrees {
    fn worktree_containing(&self, project_id: ProjectId, paths: &[PathBuf]) -> Option<PathBuf> {
        self.projects
            .find_containing_worktree
            .handle(FindContainingWorktreeQuery {
                project_id,
                paths: paths.to_vec(),
            })
    }

    /// Linked unless the listing names it the main one (a worktree it no longer lists was
    /// linked: the main one is the repository itself).
    fn kind_of(&self, project_id: ProjectId, worktree: &Path) -> WorktreeKind {
        let main = self
            .projects
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery { project_id })
            .into_iter()
            .any(|listed| listed.is_main && Path::new(&listed.path) == worktree);
        if main {
            WorktreeKind::Main
        } else {
            WorktreeKind::Linked
        }
    }

    fn settings(&self, project_id: ProjectId) -> Option<WorktreeSettings> {
        let wanted = project_id.to_string();
        let (mode, template) = self
            .projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .find(|project| project.id == wanted)
            .map(|project| (project.worktree_mode, project.worktree_name_template))?;
        // A project's template was checked when it was saved; a bad one falls back.
        let name_template = WorktreeNameTemplate::new(template).unwrap_or_default();
        Some(WorktreeSettings {
            mode: WorktreeMode::from(mode),
            name_template,
        })
    }

    fn create(
        &self,
        project_id: ProjectId,
        name: &WorktreeName,
    ) -> Result<Option<PathBuf>, SessionError> {
        match self
            .projects
            .create_project_worktree
            .handle(CreateProjectWorktreeCommand {
                project_id: project_id.to_string(),
                name: name.to_string(),
            }) {
            Ok(created) => Ok(Some(PathBuf::from(created.path))),
            Err(ProjectError::NotAGitRepository(_)) => Ok(None),
            Err(ProjectError::WorktreeNameTaken(name)) => {
                Err(SessionError::WorktreeNameTaken(name))
            }
            Err(ProjectError::InvalidWorktreeName(name)) => {
                Err(SessionError::InvalidWorktreeName(name))
            }
            Err(ProjectError::WorktreesFolderLinked(link)) => {
                Err(SessionError::WorktreesFolderLinked(link))
            }
            Err(ProjectError::WorktreeOutsideProject(folder)) => {
                Err(SessionError::WorktreeOutsideProject(folder))
            }
            Err(other) => Err(SessionError::WorktreeFailed(FailureCause::new(other))),
        }
    }
}
