use serde::Deserialize;

/// The next open session that waits for the user, in tab order after `activeSessionId` (and
/// wrapping around), never the active one itself; from the first tab when there is no active
/// session. `Ctrl+Shift+J`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NextWaitingSessionQuery {
    #[specta(optional)]
    pub active_session_id: Option<String>,
}
