use shared::Timestamp;

use crate::domain::types::hook_stamp::HookStamp;
use crate::domain::types::provider_activity::ProviderActivity;
use shared::SessionId;

/// A session's CLI reported activity (a Claude hook fired), received by the app at `at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityReported {
    pub session_id: SessionId,
    pub at: Timestamp,
    /// When its hook fired; `None` from a hook that does not say (an older `tack-hook`).
    /// Reports of a session are ordered by it: one older than the last applied is stale.
    pub fired: Option<HookStamp>,
    pub activity: ProviderActivity,
}
