use shared::Timestamp;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::project::{Project, ProjectId};
use crate::domain::model::project_root::ProjectRoot;
use crate::domain::model::worktree_name_template::WorktreeNameTemplate;
use crate::domain::types::worktree_mode::WorktreeMode;
use crate::domain::types::worktree_settings::WorktreeSettings;

/// A `projects` row (TECHNICAL.md §6): ids are UUID text, timestamps milliseconds, `is_open`
/// and `trusted` 0/1, `worktree_mode` `off` / `create` / `ask`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectRow {
    pub(crate) id: String,
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) is_open: bool,
    pub(crate) created_at: i64,
    pub(crate) last_opened_at: i64,
    pub(crate) worktree_mode: String,
    pub(crate) worktree_name_template: String,
    pub(crate) trusted: bool,
}

impl ProjectRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            path: row.try_get("path")?,
            name: row.try_get("name")?,
            is_open: row.try_get::<i64, _>("is_open")? != 0,
            created_at: row.try_get("created_at")?,
            last_opened_at: row.try_get("last_opened_at")?,
            worktree_mode: row.try_get("worktree_mode")?,
            worktree_name_template: row.try_get("worktree_name_template")?,
            trusted: row.try_get::<i64, _>("trusted")? == 1,
        })
    }

    /// The project it holds; `Err` with the reason when the row cannot be one (it is skipped).
    /// Worktree settings it cannot read (a mode of a newer app) fall back to the defaults.
    pub(crate) fn into_project(self) -> Result<Project, String> {
        let id = ProjectId::parse(&self.id).map_err(|error| error.to_string())?;
        let root = ProjectRoot::new(self.path).map_err(|error| error.to_string())?;
        let worktree_settings = WorktreeSettings {
            mode: WorktreeMode::parse(&self.worktree_mode).unwrap_or_default(),
            name_template: WorktreeNameTemplate::new(self.worktree_name_template)
                .unwrap_or_default(),
        };
        Ok(Project::rehydrate(
            id,
            root,
            self.name,
            Timestamp::from_millis(self.created_at),
            Timestamp::from_millis(self.last_opened_at),
            self.is_open,
            worktree_settings,
            self.trusted,
        ))
    }
}

impl From<&Project> for ProjectRow {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id().to_string(),
            path: project.root().as_path().display().to_string(),
            name: project.name().to_owned(),
            is_open: project.is_open(),
            created_at: project.created_at().as_millis(),
            last_opened_at: project.last_opened_at().as_millis(),
            worktree_mode: project.worktree_settings().mode.as_str().to_owned(),
            worktree_name_template: project
                .worktree_settings()
                .name_template
                .as_str()
                .to_owned(),
            trusted: project.is_trusted(),
        }
    }
}
