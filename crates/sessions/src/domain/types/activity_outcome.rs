use crate::domain::events::provider_session_bound::ProviderSessionBound;
use crate::domain::events::session_location_changed::SessionLocationChanged;
use crate::domain::types::status_update::StatusUpdate;

/// What a report of a session's CLI changed: its status (and the attention that asks for),
/// the CLI session id it follows from now on and the folder it works in. `None` for what it
/// did not change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActivityOutcome {
    /// Whether the report was taken (`false`: stale, or its CLI is not running).
    pub applied: bool,
    pub update: Option<StatusUpdate>,
    pub bound: Option<ProviderSessionBound>,
    pub moved: Option<SessionLocationChanged>,
}
