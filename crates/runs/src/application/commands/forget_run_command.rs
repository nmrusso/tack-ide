use serde::Deserialize;

/// Drop an ended run from the list (and its kept output).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForgetRunCommand {
    pub run_id: String,
}
