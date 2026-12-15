use serde::Deserialize;

/// Every run of this app's run (all projects), oldest first: live ones and ended ones not
/// forgotten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListRunsQuery {}
