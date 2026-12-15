use std::sync::Arc;

use crate::application::commands::create_project_worktree_command::CreateProjectWorktreeCommand;
use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::application::ports::directory_inspector::DirectoryInspector;
use crate::application::ports::project_git::ProjectGit;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::application::validations::project_id::project_id;
use crate::domain::model::worktree_name::WorktreeName;
use crate::domain::types::project_error::ProjectError;

/// Creates a worktree at `<root>/.claude/worktrees/<name>` on a new branch `name` from the
/// root's `HEAD`, then lists the worktrees again (`ProjectWorktreesChanged`) and returns the
/// new one. Fails with `InvalidWorktreeName`, `NotAGitRepository`, `WorktreesFolderLinked`
/// (`.claude` or `.claude/worktrees` is a link: the repository would choose where its files go),
/// `WorktreeNameTaken` (that folder or branch exists) or `Git`; nothing is created then. A folder
/// swapped for a link while git runs is found afterwards: `WorktreeOutsideProject` says where the
/// worktree is, and it is left there. Blocking (runs git).
#[derive(Clone)]
pub struct CreateProjectWorktreeHandler {
    catalog: WorktreeCatalog,
    git: Arc<dyn ProjectGit>,
    inspector: Arc<dyn DirectoryInspector>,
}

impl CreateProjectWorktreeHandler {
    pub(crate) fn new(
        catalog: WorktreeCatalog,
        git: Arc<dyn ProjectGit>,
        inspector: Arc<dyn DirectoryInspector>,
    ) -> Self {
        Self {
            catalog,
            git,
            inspector,
        }
    }

    pub fn handle(
        &self,
        command: CreateProjectWorktreeCommand,
    ) -> Result<ProjectWorktreeView, ProjectError> {
        let project = self.catalog.project(project_id(&command.project_id)?)?;
        let name = WorktreeName::new(command.name)?;
        let root = project.root().as_path();
        if self.catalog.repository_of(&project)?.is_none() {
            return Err(ProjectError::NotAGitRepository(root.display().to_string()));
        }
        for folder in project.worktree_parent_folders() {
            if self.inspector.is_link(&folder)? {
                return Err(ProjectError::WorktreesFolderLinked(
                    folder.display().to_string(),
                ));
            }
        }
        let path = project.worktrees_folder().join(name.as_str());
        let folder_taken = match self.inspector.canonical_directory(&path) {
            Ok(_) | Err(ProjectError::NotADirectory(_)) => true,
            Err(ProjectError::PathNotFound(_)) => false,
            Err(error) => return Err(error),
        };
        // A link to nothing has no canonical form, and still takes the name.
        let taken = folder_taken || self.inspector.is_link(&path)?;
        if taken || self.git.branch_exists(root, &name)? {
            return Err(ProjectError::WorktreeNameTaken(name.to_string()));
        }
        self.git.add_worktree(root, &path, &name)?;
        let worktrees = self.catalog.refresh_after_change(&project)?;
        let created = worktrees
            .iter()
            .find(|worktree| worktree.path == path)
            .or_else(|| {
                worktrees
                    .iter()
                    .find(|worktree| worktree.branch.as_deref() == Some(name.as_str()))
            })
            .ok_or_else(|| ProjectError::Git(format!("{} is not listed", path.display())))?;
        // Git tells the real path; the root may be reached through a link.
        if !created
            .path
            .starts_with(self.inspector.canonical_directory(root)?)
        {
            return Err(ProjectError::WorktreeOutsideProject(
                created.path.display().to_string(),
            ));
        }
        tracing::info!(project_id = %project.id(), worktree = %created.path.display(), "worktree created");
        Ok(ProjectWorktreeView::from(created))
    }
}
