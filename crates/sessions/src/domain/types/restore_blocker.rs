use std::fmt;

/// Why a session cannot be restored (resumed in its CLI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RestoreBlocker {
    /// It was not left open by a previous run of the app, or it was already restored,
    /// restarted or closed in this one.
    NothingToRestore,
    /// Its CLI session id is not known (a Codex session whose rollout file was never found):
    /// there is nothing to resume.
    ProviderSessionUnknown,
    /// Its project's folder is gone.
    ProjectRootMissing,
}

impl fmt::Display for RestoreBlocker {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NothingToRestore => "there is nothing to restore",
            Self::ProviderSessionUnknown => "its CLI session id is not known",
            Self::ProjectRootMissing => "its project folder is gone",
        })
    }
}
