use serde::Deserialize;

/// Where a session's agent works now (status bar): its folder and the branch checked out there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionLocationQuery {
    pub session_id: String,
}
