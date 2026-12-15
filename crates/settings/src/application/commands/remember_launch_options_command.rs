use providers::LaunchOptions;

/// Remember the options a session of a project was just created with, so the next one of the
/// same provider there starts from them. Not exposed to the UI (the Session module sends it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RememberLaunchOptionsCommand {
    pub project_id: String,
    pub options: LaunchOptions,
}
