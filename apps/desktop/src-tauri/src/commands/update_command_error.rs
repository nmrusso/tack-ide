use serde::Serialize;

use crate::updater::UpdateError;

/// What `check_for_update` / `install_update` reject with, for the UI: `{ kind, message }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[error("{message}")]
pub struct UpdateCommandError {
    pub kind: UpdateErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdateErrorKind {
    /// In-app updates are off: no updater key/endpoint in this build, or not an AppImage.
    Disabled,
    /// There is no newer release to install.
    NoUpdate,
    /// An update is already being installed (a second `install_update` while one runs).
    Busy,
    /// The check, the download, the signature or the install failed (network, server, disk).
    Failed,
}

/// Expected answers, not failures: updates off in this build, nothing newer, an install already running.
impl shared::CommandFailureKind for UpdateErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::Disabled | Self::NoUpdate | Self::Busy)
    }
}

impl From<UpdateError> for UpdateCommandError {
    #[track_caller]
    fn from(error: UpdateError) -> Self {
        let kind = match error {
            UpdateError::Disabled => UpdateErrorKind::Disabled,
            UpdateError::NoUpdate => UpdateErrorKind::NoUpdate,
            UpdateError::Busy => UpdateErrorKind::Busy,
            UpdateError::Updater(_) => UpdateErrorKind::Failed,
        };
        let failure = Self {
            kind,
            message: error.to_string(),
        };
        shared::report_command_failure(&failure.kind, &failure.message);
        failure
    }
}
