use serde::Deserialize;

/// A project's session sets, most recently saved first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListSessionSetsQuery {
    pub project_id: String,
}
