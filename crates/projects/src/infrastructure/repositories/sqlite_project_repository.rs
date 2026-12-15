use std::collections::HashMap;
use std::sync::Mutex;

use shared::MutexExt;
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::project::{Project, ProjectId};
use crate::domain::model::project_root::ProjectRoot;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;
use crate::infrastructure::mappers::project_row::ProjectRow;

/// Projects in the `projects` table. Every row is loaded once, when it is built; after that
/// reads come from memory and every save writes the row first (insert, or update keeping
/// `created_at`), then memory. This run is the database's only writer.
///
/// When the database only accepts reads (newer than the app, or a failed startup) or the rows
/// cannot be loaded, saves fail with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteProjectRepository {
    pool: SqlitePool,
    projects: Mutex<HashMap<ProjectId, Project>>,
    gate: WriteGate,
}

impl SqliteProjectRepository {
    /// Loads every project of `pool`. Blocking. Never fails: see the type's docs.
    pub(crate) fn load(pool: SqlitePool) -> Self {
        let loading = pool.clone();
        let (projects, loaded) = match block_on_storage(async move { select_all(&loading).await }) {
            Ok(projects) => (projects, true),
            Err(error) => {
                tracing::error!(%error, "cannot load the projects: nothing will be saved");
                (HashMap::new(), false)
            }
        };
        let gate = if loaded {
            WriteGate::probe(&pool)
        } else {
            WriteGate::closed()
        };
        tracing::info!(
            projects = projects.len(),
            writable = gate.accepts_writes(),
            "projects loaded"
        );
        Self {
            pool,
            projects: Mutex::new(projects),
            gate,
        }
    }
}

async fn select_all(pool: &SqlitePool) -> Result<HashMap<ProjectId, Project>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, path, name, is_open, created_at, last_opened_at, worktree_mode,
                    worktree_name_template, trusted
             FROM projects",
    )
    .fetch_all(pool)
    .await?;
    let mut projects = HashMap::new();
    for row in &rows {
        let row = ProjectRow::read(row)?;
        let id = row.id.clone();
        match row.into_project() {
            Ok(project) => {
                projects.insert(project.id(), project);
            }
            Err(reason) => {
                tracing::warn!(project_id = %id, %reason, "skipping an unreadable project row");
            }
        }
    }
    Ok(projects)
}

async fn upsert(pool: &SqlitePool, row: ProjectRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at,
                               worktree_mode, worktree_name_template, trusted)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (id) DO UPDATE SET
             path = excluded.path,
             name = excluded.name,
             is_open = excluded.is_open,
             last_opened_at = excluded.last_opened_at,
             worktree_mode = excluded.worktree_mode,
             worktree_name_template = excluded.worktree_name_template,
             trusted = excluded.trusted",
    )
    .bind(row.id)
    .bind(row.path)
    .bind(row.name)
    .bind(i64::from(row.is_open))
    .bind(row.created_at)
    .bind(row.last_opened_at)
    .bind(row.worktree_mode)
    .bind(row.worktree_name_template)
    .bind(i64::from(row.trusted))
    .execute(pool)
    .await
    .map(|_| ())
}

impl From<StorageFailure> for ProjectError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(failure.to_string()),
        }
    }
}

impl ProjectRepository for SqliteProjectRepository {
    fn save(&self, project: Project) -> Result<(), ProjectError> {
        self.gate.ensure()?;
        let row = ProjectRow::from(&project);
        let pool = self.pool.clone();
        block_on_storage(async move { upsert(&pool, row).await }).map_err(|error| {
            let failure = classify(&error);
            if !failure.is_read_only() {
                tracing::error!(%error, project_id = %project.id(), "cannot save the project");
            }
            failure
        })?;
        self.projects
            .lock_unpoisoned()
            .insert(project.id(), project);
        Ok(())
    }

    fn get(&self, id: ProjectId) -> Option<Project> {
        self.projects.lock_unpoisoned().get(&id).cloned()
    }

    fn find_by_root(&self, root: &ProjectRoot) -> Option<Project> {
        self.projects
            .lock_unpoisoned()
            .values()
            .find(|project| project.is_rooted_at(root))
            .cloned()
    }

    fn all(&self) -> Vec<Project> {
        self.projects.lock_unpoisoned().values().cloned().collect()
    }
}
