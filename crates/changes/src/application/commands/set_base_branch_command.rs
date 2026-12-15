use serde::Deserialize;

/// Choose the branch "on the branch" compares against, for the whole repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetBaseBranchCommand {
    /// Absolute path of any folder inside the repository.
    pub directory: String,
    /// A local branch, or one only on `origin` (`main` finds `origin/main` too).
    pub branch: String,
}
