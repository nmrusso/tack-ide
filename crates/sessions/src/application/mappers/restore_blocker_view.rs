use serde::Serialize;

use crate::domain::types::restore_blocker::RestoreBlocker;

/// Why a session cannot be restored, for the UI: `"nothingToRestore"`,
/// `"providerSessionUnknown"` (a Codex session whose id was never found) or
/// `"projectRootMissing"` (its project's folder is gone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RestoreBlockerView {
    NothingToRestore,
    ProviderSessionUnknown,
    ProjectRootMissing,
}

impl From<RestoreBlocker> for RestoreBlockerView {
    fn from(blocker: RestoreBlocker) -> Self {
        match blocker {
            RestoreBlocker::NothingToRestore => Self::NothingToRestore,
            RestoreBlocker::ProviderSessionUnknown => Self::ProviderSessionUnknown,
            RestoreBlocker::ProjectRootMissing => Self::ProjectRootMissing,
        }
    }
}
