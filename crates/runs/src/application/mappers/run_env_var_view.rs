use serde::{Deserialize, Serialize};

/// A variable of a run configuration (both ways).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunEnvVarView {
    pub name: String,
    pub value: String,
}
