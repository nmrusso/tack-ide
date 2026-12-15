use serde::Serialize;

use crate::domain::model::provider::Provider;
use crate::domain::types::cli_compatibility::CliCompatibility;

/// Whether the detected CLI is a release the app was tested with, for the UI:
/// `{ state: "tested", testedRange }`, `{ state: "untested", version, testedRange }` (the app
/// works, but shows a non-blocking "untested CLI version" notice; `version` is the one it
/// runs, e.g. `2.2.0`) or `{ state: "unknown", testedRange }` (no version: not installed or
/// unresponsive). `testedRange` reads like `2.1.x`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CliCompatibilityView {
    Tested {
        tested_range: String,
    },
    Untested {
        version: String,
        tested_range: String,
    },
    Unknown {
        tested_range: String,
    },
}

impl From<&Provider> for CliCompatibilityView {
    fn from(provider: &Provider) -> Self {
        let tested_range = provider.tested_versions().to_string();
        match provider.cli_compatibility() {
            CliCompatibility::Tested => Self::Tested { tested_range },
            CliCompatibility::Untested { version } => Self::Untested {
                version,
                tested_range,
            },
            CliCompatibility::Unknown => Self::Unknown { tested_range },
        }
    }
}
