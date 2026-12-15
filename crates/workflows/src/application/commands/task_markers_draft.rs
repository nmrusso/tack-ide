use serde::Deserialize;

/// The checkbox markers of a `tasks` artifact as the settings form sends them, and optionally
/// the heading its tasks are under.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskMarkersDraft {
    pub pending: String,
    pub in_progress: String,
    pub done: String,
    pub blocked: String,
    pub section: Option<String>,
}
