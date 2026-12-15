use serde::Serialize;

use crate::domain::types::host_availability::HostAvailability;

/// `HostAvailability` for the UI: anything but `ok` is one hint with the command that fixes it
/// (install `gh`, `gh auth login`, a GitHub remote).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum HostAvailabilityView {
    Ok,
    GhMissing,
    NotAuthenticated,
    UnsupportedRemote,
}

impl From<HostAvailability> for HostAvailabilityView {
    fn from(availability: HostAvailability) -> Self {
        match availability {
            HostAvailability::Ok => Self::Ok,
            HostAvailability::GhMissing => Self::GhMissing,
            HostAvailability::NotAuthenticated => Self::NotAuthenticated,
            HostAvailability::UnsupportedRemote => Self::UnsupportedRemote,
        }
    }
}
