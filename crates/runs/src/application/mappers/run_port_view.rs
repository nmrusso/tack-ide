use serde::{Deserialize, Serialize};

/// A run configuration's port variable and default port (both ways).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunPortView {
    /// The variable the program reads its port from (`PORT`).
    pub var: String,
    pub default_port: u16,
}
