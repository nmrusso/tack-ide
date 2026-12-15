use std::path::{Path, PathBuf};

use crate::domain::model::base_branch::BaseBranch;

/// Port: the base branch chosen for each repository (keyed by its common git dir, so every
/// worktree of a repo shares it). In memory until the Settings module persists it.
pub(crate) trait BaseBranchRepository: Send + Sync {
    fn get(&self, repository: &Path) -> Option<BaseBranch>;
    fn save(&self, repository: PathBuf, base: BaseBranch);
}
