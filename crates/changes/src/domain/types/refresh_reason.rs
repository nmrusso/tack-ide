use std::fmt;

/// Why the changes of a followed worktree may be different now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefreshReason {
    /// Its index was written (`git add`, `git commit`, `git reset`, a checkout).
    Index,
    /// Its `HEAD` moved to another branch or commit.
    Head,
    /// A ref of the repository changed (a commit on a branch, a fetch, `packed-refs`).
    Refs,
    /// Files of its working tree changed on disk.
    WorkingTree,
    /// The user asked to read them again, or chose another base branch.
    OnDemand,
}

impl fmt::Display for RefreshReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Index => "index",
            Self::Head => "HEAD",
            Self::Refs => "refs",
            Self::WorkingTree => "working tree",
            Self::OnDemand => "on demand",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_as_what_changed() {
        let reasons: Vec<String> = [
            RefreshReason::Index,
            RefreshReason::Head,
            RefreshReason::Refs,
            RefreshReason::WorkingTree,
            RefreshReason::OnDemand,
        ]
        .iter()
        .map(ToString::to_string)
        .collect();
        assert_eq!(
            reasons,
            ["index", "HEAD", "refs", "working tree", "on demand"]
        );
    }
}
