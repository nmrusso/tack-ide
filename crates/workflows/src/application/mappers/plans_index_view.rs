use serde::Serialize;

use crate::application::mappers::plan_view::PlanView;

/// The plans of a repository and its worktrees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PlansIndexView {
    pub plans: Vec<PlanView>,
    /// The repository and its worktrees have more than one index holds: some plans are missing.
    pub is_cut: bool,
}
