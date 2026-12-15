use crate::domain::model::file_status_entry::FileStatusEntry;

/// Every file of a worktree that is not clean, sorted by path, `.git` never among them. Past
/// `MAX_ENTRIES` the rest is dropped and the status says it is `truncated` (a huge repository
/// with thousands of untracked files must not flood the UI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeFileStatus {
    entries: Vec<FileStatusEntry>,
    truncated: bool,
}

impl WorktreeFileStatus {
    /// How many entries are kept at most.
    pub const MAX_ENTRIES: usize = 5000;

    pub fn new(entries: Vec<FileStatusEntry>) -> Self {
        Self::capped(entries, Self::MAX_ENTRIES)
    }

    /// The status with at most `max` entries.
    pub fn capped(entries: Vec<FileStatusEntry>, max: usize) -> Self {
        let mut entries: Vec<FileStatusEntry> = entries
            .into_iter()
            .filter(|entry| !entry.is_git_metadata())
            .collect();
        entries.sort_by(|a, b| a.path().cmp(b.path()));
        let truncated = entries.len() > max;
        entries.truncate(max);
        Self { entries, truncated }
    }

    pub fn entries(&self) -> &[FileStatusEntry] {
        &self.entries
    }

    /// Entries were left out (more than the cap).
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::repo_path::RepoPath;
    use crate::domain::types::file_status::FileStatus;

    fn entry(path: &str) -> FileStatusEntry {
        FileStatusEntry::new(
            RepoPath::new(path).expect("path"),
            FileStatus::Modified,
            false,
        )
    }

    fn paths(status: &WorktreeFileStatus) -> Vec<&str> {
        status
            .entries()
            .iter()
            .map(|entry| entry.path().as_str())
            .collect()
    }

    #[test]
    fn sorted_by_path_without_git_metadata() {
        let status =
            WorktreeFileStatus::new(vec![entry("b.rs"), entry(".git/HEAD"), entry("a.rs")]);
        assert_eq!(paths(&status), ["a.rs", "b.rs"]);
        assert!(!status.is_truncated());
    }

    #[test]
    fn past_the_cap_the_rest_is_dropped_and_flagged() {
        let status = WorktreeFileStatus::capped(vec![entry("c"), entry("a"), entry("b")], 2);
        assert_eq!(paths(&status), ["a", "b"]);
        assert!(status.is_truncated());

        let exact = WorktreeFileStatus::capped(vec![entry("a"), entry("b")], 2);
        assert!(!exact.is_truncated());
    }
}
