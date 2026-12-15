use std::path::Path;
use std::sync::Arc;

use shared::TrustedRoots;

use crate::application::ports::directory_inspector::DirectoryInspector;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::domain::model::project::Project;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::services::folder_trust;
use crate::domain::types::trust_scope::TrustScope;
use crate::domain::types::unlisted_worktree_hint::UnlistedWorktreeHint;

/// Which folders are trusted (`folder_trust`), over every saved project and the worktrees of the
/// open ones: the `TrustedRoots` other modules ask. The folder asked about is resolved first
/// (symlinks, `..`); one that does not exist is untrusted. A folder in no project lists the open
/// projects' worktrees again (at most once a second each), so a worktree just created is covered
/// before the watcher reports it. Blocking (filesystem, sometimes git).
#[derive(Clone)]
pub(crate) struct FolderTrustRules {
    projects: Arc<dyn ProjectRepository>,
    worktrees: WorktreeCatalog,
    inspector: Arc<dyn DirectoryInspector>,
}

impl FolderTrustRules {
    pub(crate) fn new(
        projects: Arc<dyn ProjectRepository>,
        worktrees: WorktreeCatalog,
        inspector: Arc<dyn DirectoryInspector>,
    ) -> Self {
        Self {
            projects,
            worktrees,
            inspector,
        }
    }

    /// The project that decides about `folder` (absolute); `None` when no project does.
    pub(crate) fn deciding(&self, folder: &Path) -> Option<TrustScope> {
        if !folder.is_absolute() {
            return None;
        }
        let folder = self
            .inspector
            .canonical_directory(folder)
            .inspect_err(|error| tracing::debug!(%error, "an unreadable folder is untrusted"))
            .ok()?;
        let decided = self.deciding_now(&folder);
        if decided.is_none() && self.list_worktrees_again() {
            return self.deciding_now(&folder);
        }
        decided
    }

    fn deciding_now(&self, folder: &Path) -> Option<TrustScope> {
        let scopes: Vec<TrustScope> = self
            .projects
            .all()
            .iter()
            .map(|project| self.scope_of(project))
            .collect();
        folder_trust::deciding(folder, &scopes).cloned()
    }

    /// A closed project decides for its own folder only: its worktrees are not followed.
    fn scope_of(&self, project: &Project) -> TrustScope {
        let worktrees = if project.is_open() {
            self.worktrees
                .known(project)
                .inspect_err(|error| {
                    tracing::debug!(%error, project_id = %project.id(), "no worktrees known");
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        TrustScope {
            project_id: project.id(),
            root: project.root().as_path().to_path_buf(),
            worktrees: worktrees
                .into_iter()
                .filter(|worktree| !worktree.prunable)
                .filter_map(|worktree| self.inspector.canonical_directory(&worktree.path).ok())
                .collect(),
            trusted: project.is_trusted(),
        }
    }

    /// Whether any open project's worktrees were listed again.
    fn list_worktrees_again(&self) -> bool {
        self.projects
            .all()
            .iter()
            .filter(|project| project.is_open())
            .filter_map(|project| {
                self.worktrees
                    .relist_for(project, UnlistedWorktreeHint::OutsideEveryWorktree)
            })
            .filter(Result::is_ok)
            .count()
            > 0
    }
}

impl TrustedRoots for FolderTrustRules {
    fn trusts(&self, path: &Path) -> bool {
        self.deciding(path).is_some_and(|scope| scope.trusted)
    }

    fn distrusts(&self, path: &Path) -> bool {
        self.deciding(path).is_some_and(|scope| !scope.trusted)
    }
}
