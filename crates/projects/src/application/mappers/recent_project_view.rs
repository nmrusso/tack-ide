use serde::Serialize;

use crate::domain::model::project::Project;

/// A recent project as the welcome screen lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RecentProjectView {
    pub id: String,
    /// The folder's name.
    pub name: String,
    /// Canonical absolute path of the folder.
    pub root: String,
    /// Whether it is open now (the list includes open projects, flagged).
    pub is_open: bool,
    /// When it was last opened, in milliseconds since the Unix epoch (UTC). A plain `number`
    /// (exact: milliseconds stay far below 2^53).
    #[specta(type = specta_typescript::Number)]
    pub last_opened_at: i64,
}

impl From<&Project> for RecentProjectView {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id().to_string(),
            name: project.name().to_owned(),
            root: project.root().as_path().display().to_string(),
            is_open: project.is_open(),
            last_opened_at: project.last_opened_at().as_millis(),
        }
    }
}
