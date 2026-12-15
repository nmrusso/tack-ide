use std::fmt;
use std::path::PathBuf;

use providers::ProviderKind;

/// Why a session's CLI could not be started. The UI words it in the user's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchFailure {
    /// The folder it starts in does not exist (any more).
    CwdMissing { path: PathBuf },
    /// Its provider's CLI is not on the user's `PATH`.
    ProviderNotInstalled { provider: ProviderKind },
    /// Its terminal or its command line could not be set up; `reason` is technical detail.
    SpawnFailed { reason: String },
}

impl LaunchFailure {
    pub fn spawn_failed(reason: impl Into<String>) -> Self {
        Self::SpawnFailed {
            reason: reason.into(),
        }
    }
}

impl fmt::Display for LaunchFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CwdMissing { path } => {
                write!(formatter, "the folder {} does not exist", path.display())
            }
            Self::ProviderNotInstalled { provider } => {
                write!(
                    formatter,
                    "`{provider}` is not installed (not found on PATH)"
                )
            }
            Self::SpawnFailed { reason } => formatter.write_str(reason),
        }
    }
}
