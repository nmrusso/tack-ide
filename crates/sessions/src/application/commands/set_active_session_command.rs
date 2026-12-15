use serde::Deserialize;

/// The session the user is looking at (its tab is active), or `null` (or absent) when none
/// is: it gets no OS notifications.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetActiveSessionCommand {
    #[specta(optional)]
    pub session_id: Option<String>,
}
