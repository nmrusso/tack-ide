use serde::Deserialize;

/// Open a folder as a project (or get the project already rooted there).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenProjectCommand {
    /// Absolute path of the folder; symlinks and `..` are resolved.
    pub path: String,
}
