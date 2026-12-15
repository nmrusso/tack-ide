use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::domain::model::at_risk_file::AtRiskFile;
use crate::domain::model::base_branch::BaseBranch;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::model::worktree_changes::WorktreeChanges;

/// The changes of every worktree of one repository, all against the same base branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryOverview {
    pub repository: PathBuf,
    pub base: BaseBranch,
    pub worktrees: Vec<WorktreeChanges>,
}

impl RepositoryOverview {
    /// Files changed (uncommitted or on the branch) in two or more worktrees, by path.
    ///
    /// All worktrees share the repository's layout, so the same relative path is the same file.
    pub fn at_risk_files(&self) -> Vec<AtRiskFile> {
        let mut changed_in: BTreeMap<&RepoPath, Vec<PathBuf>> = BTreeMap::new();
        for entry in &self.worktrees {
            let Some(changes) = &entry.changes else {
                continue;
            };
            for path in changes.touched_paths() {
                changed_in
                    .entry(path)
                    .or_default()
                    .push(entry.worktree.root.clone());
            }
        }
        changed_in
            .into_iter()
            .filter(|(_, worktrees)| worktrees.len() >= 2)
            .map(|(path, worktrees)| AtRiskFile {
                path: path.clone(),
                worktrees,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::change_set::ChangeSet;
    use crate::domain::model::file_change::FileChange;
    use crate::domain::model::worktree::Worktree;
    use crate::domain::types::change_status::ChangeStatus;

    fn path(p: &str) -> RepoPath {
        RepoPath::new(p).expect("valid")
    }

    fn worktree(root: &str, uncommitted: &[&str], on_branch: &[&str]) -> WorktreeChanges {
        let changes = |paths: &[&str]| {
            paths
                .iter()
                .map(|p| FileChange::new(ChangeStatus::Modified, path(p), None, None))
                .collect()
        };
        WorktreeChanges {
            worktree: Worktree {
                root: PathBuf::from(root),
                head: Some("abc".to_owned()),
                branch: None,
                main: false,
                bare: false,
                locked: false,
                prunable: false,
            },
            changes: Some(ChangeSet {
                root: PathBuf::from(root),
                branch: None,
                head: Some("abc".to_owned()),
                base: BaseBranch::default(),
                merge_base: None,
                uncommitted: changes(uncommitted),
                on_branch: changes(on_branch),
            }),
        }
    }

    #[test]
    fn a_file_changed_in_two_worktrees_is_at_risk() {
        let overview = RepositoryOverview {
            repository: PathBuf::from("/repo/.git"),
            base: BaseBranch::default(),
            worktrees: vec![
                worktree("/repo", &["shared.rs", "only-main.rs"], &[]),
                worktree("/wt/a", &[], &["shared.rs", "a.rs"]),
                worktree("/wt/b", &["a.rs", "shared.rs"], &[]),
            ],
        };

        let at_risk = overview.at_risk_files();

        assert_eq!(
            at_risk,
            vec![
                AtRiskFile {
                    path: path("a.rs"),
                    worktrees: vec![PathBuf::from("/wt/a"), PathBuf::from("/wt/b")],
                },
                AtRiskFile {
                    path: path("shared.rs"),
                    worktrees: vec![
                        PathBuf::from("/repo"),
                        PathBuf::from("/wt/a"),
                        PathBuf::from("/wt/b"),
                    ],
                },
            ]
        );
    }

    #[test]
    fn a_file_changed_twice_in_one_worktree_is_not_at_risk() {
        let overview = RepositoryOverview {
            repository: PathBuf::from("/repo/.git"),
            base: BaseBranch::default(),
            worktrees: vec![
                worktree("/wt/a", &["x.rs"], &["x.rs"]),
                WorktreeChanges {
                    changes: None,
                    ..worktree("/wt/gone", &[], &[])
                },
            ],
        };
        assert!(overview.at_risk_files().is_empty());
    }
}
