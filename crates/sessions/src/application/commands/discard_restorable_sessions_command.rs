use serde::Deserialize;

/// Close sessions the previous run left open that the user chose not to restore.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DiscardRestorableSessionsCommand {
    pub session_ids: Vec<String>,
}
