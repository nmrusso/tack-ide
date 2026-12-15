use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::domain::model::base_branch::BaseBranch;
use crate::domain::model::file_change::FileChange;
use crate::domain::model::repo_path::RepoPath;

/// What changed in one worktree, in two groups:
/// - **uncommitted**: the working tree vs `HEAD` (untracked files included);
/// - **on the branch**: `HEAD` vs its merge-base with the base branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSet {
    pub root: PathBuf,
    /// The branch checked out; `None` when `HEAD` is detached.
    pub branch: Option<String>,
    /// The commit checked out; `None` before the first commit.
    pub head: Option<String>,
    pub base: BaseBranch,
    /// Where the branch left the base; `None` when the base does not exist or shares no history.
    pub merge_base: Option<String>,
    pub uncommitted: Vec<FileChange>,
    pub on_branch: Vec<FileChange>,
}

impl ChangeSet {
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether the "on the branch" group could be computed (the base was found).
    pub fn has_merge_base(&self) -> bool {
        self.merge_base.is_some()
    }

    /// Every path changed in either group (old paths of renames included).
    pub fn touched_paths(&self) -> BTreeSet<&RepoPath> {
        self.uncommitted
            .iter()
            .chain(&self.on_branch)
            .flat_map(FileChange::touched_paths)
            .collect()
    }

    /// Every path changed in the working tree, uncommitted (old paths of renames included).
    pub fn uncommitted_paths(&self) -> BTreeSet<&RepoPath> {
        self.uncommitted
            .iter()
            .flat_map(FileChange::touched_paths)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::change_status::ChangeStatus;

    fn change(status: ChangeStatus, path: &str) -> FileChange {
        FileChange::new(status, RepoPath::new(path).expect("valid"), None, None)
    }

    #[test]
    fn touched_paths_merge_both_groups_without_duplicates() {
        let set = ChangeSet {
            root: PathBuf::from("/repo"),
            branch: Some("feature".to_owned()),
            head: Some("abc".to_owned()),
            base: BaseBranch::default(),
            merge_base: Some("def".to_owned()),
            uncommitted: vec![change(ChangeStatus::Modified, "a.rs")],
            on_branch: vec![
                change(ChangeStatus::Modified, "a.rs"),
                change(ChangeStatus::Added, "b.rs"),
            ],
        };
        let touched: Vec<_> = set
            .touched_paths()
            .into_iter()
            .map(RepoPath::as_str)
            .collect();
        assert_eq!(touched, ["a.rs", "b.rs"]);
        let uncommitted: Vec<_> = set
            .uncommitted_paths()
            .into_iter()
            .map(RepoPath::as_str)
            .collect();
        assert_eq!(uncommitted, ["a.rs"]);
        assert!(set.has_merge_base());
    }
}
