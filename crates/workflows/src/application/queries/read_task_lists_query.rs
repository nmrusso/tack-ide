use serde::Deserialize;

/// Task lists of one place: the tasks of some files of its `tasks` artifacts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadTaskListsQuery {
    pub root: String,
    pub branch: Option<String>,
    pub session_name: Option<String>,
    /// Which ones, as `listArtifacts` names them.
    pub files: Vec<TaskListFile>,
    /// The feature folder picked (the Artifacts header's picker); the profile's rule decides
    /// when absent.
    #[serde(default)]
    #[specta(optional)]
    pub feature: Option<String>,
    /// The ticket to resolve with (the one `resolveSessionWorkflow` answered, or picked); detected
    /// again when absent or when its folder is gone.
    #[serde(default)]
    #[specta(optional)]
    pub ticket: Option<String>,
}

/// A file of a `tasks` artifact.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskListFile {
    pub artifact_id: String,
    /// Relative to the root; must be one of the artifact's files.
    pub path: String,
}
