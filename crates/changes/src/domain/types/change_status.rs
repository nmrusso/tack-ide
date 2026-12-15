/// How a file changed between two states (git's A/M/D/R).
///
/// An untracked file is `Added`; a copy is `Added` too (its source did not change); a type
/// change (file ↔ symlink) and an unmerged path are `Modified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
}

impl ChangeStatus {
    /// The status of a `git diff --name-status` letter (`R100` → `R`); `None` if unknown.
    pub fn from_git_letter(letter: char) -> Option<Self> {
        match letter {
            'A' | 'C' => Some(Self::Added),
            'M' | 'T' | 'U' | 'X' | 'B' => Some(Self::Modified),
            'D' => Some(Self::Deleted),
            'R' => Some(Self::Renamed),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_git_letters() {
        assert_eq!(
            ChangeStatus::from_git_letter('A'),
            Some(ChangeStatus::Added)
        );
        assert_eq!(
            ChangeStatus::from_git_letter('C'),
            Some(ChangeStatus::Added)
        );
        assert_eq!(
            ChangeStatus::from_git_letter('M'),
            Some(ChangeStatus::Modified)
        );
        assert_eq!(
            ChangeStatus::from_git_letter('T'),
            Some(ChangeStatus::Modified)
        );
        assert_eq!(
            ChangeStatus::from_git_letter('D'),
            Some(ChangeStatus::Deleted)
        );
        assert_eq!(
            ChangeStatus::from_git_letter('R'),
            Some(ChangeStatus::Renamed)
        );
        assert_eq!(ChangeStatus::from_git_letter('?'), None);
    }
}
