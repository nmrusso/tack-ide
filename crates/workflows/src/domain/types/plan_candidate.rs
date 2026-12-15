/// A copy of a plan found in one working tree, before the plans index picks one per plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlanCandidate {
    pub(crate) artifact_id: String,
    /// Relative to the working tree.
    pub(crate) path: String,
    /// Index of the working tree it was found in.
    pub(crate) worktree: usize,
    pub(crate) is_main: bool,
    /// The working tree's own branch resolves the artifact to this very path (it is that
    /// worktree's plan, not a copy inherited from another branch).
    pub(crate) owned: bool,
    /// The ticket (or branch) the path names, when the artifact path has one.
    pub(crate) ticket: Option<String>,
}
