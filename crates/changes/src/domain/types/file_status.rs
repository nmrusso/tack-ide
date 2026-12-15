/// How a file of a worktree differs from `HEAD` and the index, as the file tree colors it.
///
/// Unlike `ChangeStatus` (a diff between two states), it tells untracked files from added ones
/// and flags unmerged paths as conflicted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileStatus {
    /// New in the index (`git add` of a new file).
    Added,
    /// Changed content or type, staged or not.
    Modified,
    /// Gone from the working tree or the index.
    Deleted,
    /// Renamed in the index (its old path is gone).
    Renamed,
    /// Not tracked and not ignored.
    Untracked,
    /// Unmerged: a merge, rebase or cherry-pick left conflicts in it.
    Conflicted,
}

impl FileStatus {
    /// The status of a tracked, changed file from its two porcelain letters: `index` (staged) and
    /// `worktree` (not staged), `.` meaning unchanged on that side. Gone from disk wins over what
    /// the index says (the tree cannot show it); then a new file in the index is added.
    pub fn of_tracked(index: char, worktree: char) -> Self {
        match (index, worktree) {
            (_, 'D') | ('D', _) => Self::Deleted,
            ('R', _) => Self::Renamed,
            ('A', _) => Self::Added,
            _ => Self::Modified,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_index_and_worktree_letters() {
        assert_eq!(FileStatus::of_tracked('.', 'M'), FileStatus::Modified);
        assert_eq!(FileStatus::of_tracked('M', '.'), FileStatus::Modified);
        assert_eq!(FileStatus::of_tracked('T', '.'), FileStatus::Modified);
        assert_eq!(FileStatus::of_tracked('A', '.'), FileStatus::Added);
        assert_eq!(FileStatus::of_tracked('A', 'M'), FileStatus::Added);
        assert_eq!(FileStatus::of_tracked('R', 'M'), FileStatus::Renamed);
        assert_eq!(FileStatus::of_tracked('.', 'D'), FileStatus::Deleted);
        assert_eq!(FileStatus::of_tracked('D', '.'), FileStatus::Deleted);
        assert_eq!(FileStatus::of_tracked('A', 'D'), FileStatus::Deleted);
    }
}
