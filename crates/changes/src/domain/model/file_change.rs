use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::change_status::ChangeStatus;
use crate::domain::types::line_counts::LineCounts;

/// One changed file: its status, where it was before a rename, and `+n −m` (none for binary).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    status: ChangeStatus,
    path: RepoPath,
    previous_path: Option<RepoPath>,
    lines: Option<LineCounts>,
}

impl FileChange {
    pub fn new(
        status: ChangeStatus,
        path: RepoPath,
        previous_path: Option<RepoPath>,
        lines: Option<LineCounts>,
    ) -> Self {
        Self {
            status,
            path,
            previous_path,
            lines,
        }
    }

    pub fn status(&self) -> ChangeStatus {
        self.status
    }

    /// Where the file is now (where it was, for a deletion).
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// Where it was before a rename.
    pub fn previous_path(&self) -> Option<&RepoPath> {
        self.previous_path.as_ref()
    }

    /// `+n −m`; `None` for binary content.
    pub fn lines(&self) -> Option<LineCounts> {
        self.lines
    }

    /// Every path this change writes to: the path, and the old one of a rename (another
    /// worktree touching either conflicts with it).
    pub fn touched_paths(&self) -> impl Iterator<Item = &RepoPath> {
        std::iter::once(&self.path).chain(self.previous_path.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(p: &str) -> RepoPath {
        RepoPath::new(p).expect("valid")
    }

    #[test]
    fn a_rename_touches_both_paths() {
        let renamed = FileChange::new(
            ChangeStatus::Renamed,
            path("new.rs"),
            Some(path("old.rs")),
            Some(LineCounts::new(1, 0)),
        );
        let touched: Vec<_> = renamed.touched_paths().map(RepoPath::as_str).collect();
        assert_eq!(touched, ["new.rs", "old.rs"]);

        let modified = FileChange::new(ChangeStatus::Modified, path("a.rs"), None, None);
        assert_eq!(modified.touched_paths().count(), 1);
        assert_eq!(modified.lines(), None);
    }
}
