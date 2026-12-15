use serde::Deserialize;

/// What a pushed branch changes against its base, as pushed (a pull request's files).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListPushedChangesQuery {
    /// Absolute path of any folder inside a worktree of the repository.
    pub directory: String,
    /// The pushed branch.
    pub branch: String,
    /// The branch it would be merged into.
    pub base: String,
    /// The last commit the host says the branch has; `null` when not known (then nothing is said to
    /// be out of date).
    pub head_commit: Option<String>,
    /// Whether its files are asked for; without them, only how it stands against the local branch
    /// and the host, which takes half the git calls.
    pub with_files: bool,
}
