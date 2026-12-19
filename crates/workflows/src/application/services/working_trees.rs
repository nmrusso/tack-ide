use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::application::ports::worktree_inspector::WorktreeInspector;
use crate::domain::model::worktree::Worktree;

/// What git says about the working trees of a repository, with one rule for when it cannot
/// tell: a git failure is logged and treated as no answer (outside git, the branch is unknown
/// and `root` is the only working tree).
pub(crate) struct WorkingTrees {
    inspector: Arc<dyn WorktreeInspector>,
}

impl WorkingTrees {
    pub(crate) fn new(inspector: Arc<dyn WorktreeInspector>) -> Self {
        Self { inspector }
    }

    /// The branch checked out at `root`; `None` when git cannot tell (not a repository,
    /// detached, failing).
    pub(crate) fn branch(&self, root: &Path) -> Option<String> {
        self.inspector
            .current_branch(root)
            .inspect_err(|error| {
                tracing::warn!(error = %shared::error_chain(error), root = %root.display(), "cannot read the branch");
            })
            .ok()
            .flatten()
    }

    /// Every working tree of the repository `root` belongs to, the main one first. When git
    /// lists none, `root` alone, as the main one: outside git on its branch; when git failed
    /// (logged), on no branch (asking again would fail the same way).
    pub(crate) fn list(&self, root: &Path) -> Vec<Worktree> {
        let branch = match self.inspector.worktrees(root) {
            Ok(worktrees) if !worktrees.is_empty() => return worktrees,
            Ok(_) => self.branch(root),
            Err(error) => {
                tracing::warn!(error = %shared::error_chain(&error), root = %root.display(), "cannot list the worktrees");
                None
            }
        };
        vec![Worktree {
            path: root.to_path_buf(),
            branch,
            is_main: true,
        }]
    }

    /// The folders to tell about a change of the repository `root` belongs to: every working
    /// tree (`list`) and `root` itself, first when git does not list it.
    pub(crate) fn roots(&self, root: &Path) -> Vec<PathBuf> {
        let mut roots: Vec<PathBuf> = self
            .list(root)
            .into_iter()
            .map(|worktree| worktree.path)
            .collect();
        if !roots.iter().any(|known| shared::is_same_path(known, root)) {
            roots.insert(0, root.to_path_buf());
        }
        roots
    }
}
