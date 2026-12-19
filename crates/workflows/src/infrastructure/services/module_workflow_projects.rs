use std::path::{Path, PathBuf};

use projects::wiring::ProjectHandlers;
use projects::{KnownProjectWorktreesQuery, ListOpenProjectsQuery, ProjectId};

use crate::application::ports::workflow_projects::WorkflowProjects;

/// `WorkflowProjects` over the Project module's contract: the open projects
/// (`ListOpenProjects`) and their worktrees as last listed (`KnownProjectWorktrees`). Paths are
/// compared resolved (symlinks, `..`) when they exist.
pub(crate) struct ModuleWorkflowProjects {
    projects: ProjectHandlers,
}

impl ModuleWorkflowProjects {
    pub(crate) fn new(projects: ProjectHandlers) -> Self {
        Self { projects }
    }

    fn worktrees_of(&self, project_id: &str) -> Vec<PathBuf> {
        let Ok(id) = ProjectId::parse(project_id) else {
            return Vec::new();
        };
        self.projects
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery { project_id: id })
            .into_iter()
            .map(|worktree| resolved(Path::new(&worktree.path)))
            .collect()
    }
}

impl WorkflowProjects for ModuleWorkflowProjects {
    fn root_of(&self, project_id: &str) -> Option<PathBuf> {
        self.projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .find(|project| project.id == project_id)
            .map(|project| PathBuf::from(project.root))
    }

    fn project_of(&self, root: &Path) -> Option<String> {
        let root = resolved(root);
        let open = self
            .projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {});
        open.iter()
            .find(|project| shared::is_within(&root, &resolved(Path::new(&project.root))))
            .or_else(|| {
                open.iter().find(|project| {
                    self.worktrees_of(&project.id)
                        .iter()
                        .any(|worktree| shared::is_within(&root, worktree))
                })
            })
            .map(|project| project.id.clone())
    }
}

/// `path` with its symlinks and `..` resolved; as given when it cannot be.
fn resolved(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
