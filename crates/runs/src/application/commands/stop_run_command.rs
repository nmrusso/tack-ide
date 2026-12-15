use serde::Deserialize;

/// Stop a run: its whole process group gets the hang-up (then a forced kill).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopRunCommand {
    pub run_id: String,
}
