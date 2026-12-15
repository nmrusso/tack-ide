use serde::Deserialize;

/// Turn a project's workflow off in the app (`off: true`: Artifacts disabled even when a
/// convention is detected), or forget the app's setting (`off: false`: back to the detected
/// convention).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetWorkflowOffCommand {
    pub project_id: String,
    pub off: bool,
}
