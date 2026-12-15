use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::file_status::FileStatus;

/// A file of a worktree that is not clean: its path (relative to the worktree root), how it
/// differs and whether some of that is staged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStatusEntry {
    path: RepoPath,
    status: FileStatus,
    staged: bool,
}

impl FileStatusEntry {
    pub fn new(path: RepoPath, status: FileStatus, staged: bool) -> Self {
        Self {
            path,
            status,
            staged,
        }
    }

    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    pub fn status(&self) -> FileStatus {
        self.status
    }

    /// Some of its change is in the index.
    pub fn is_staged(&self) -> bool {
        self.staged
    }

    /// It is git's own data (a `.git` folder or file anywhere on its path), never listed.
    pub fn is_git_metadata(&self) -> bool {
        self.path.as_str().split('/').any(|part| part == ".git")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> FileStatusEntry {
        FileStatusEntry::new(
            RepoPath::new(path).expect("path"),
            FileStatus::Untracked,
            false,
        )
    }

    #[test]
    fn git_metadata_is_any_path_through_a_dot_git() {
        assert!(entry(".git/index").is_git_metadata());
        assert!(entry("vendor/lib/.git").is_git_metadata());
        assert!(!entry(".github/workflows/ci.yml").is_git_metadata());
        assert!(!entry("src/git.rs").is_git_metadata());
    }
}
