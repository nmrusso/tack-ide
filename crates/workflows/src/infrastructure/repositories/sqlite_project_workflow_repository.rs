use shared::FailureCause;
use sqlx::Row;
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::repositories::project_workflow_repository::ProjectWorkflowRepository;
use crate::domain::types::workflow_choice::WorkflowChoice;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_preset::WorkflowPreset;

/// Project workflows in the `workflow_profiles` table (`project_id`, `mode`: `preset` | `custom`
/// | `off`, `preset`, `profile_toml`), read and written on each call. When the database only
/// accepts reads, saves fail with `StorageReadOnly`. A row this app cannot read (a preset or
/// mode of a newer app) reads as no setting, logged.
pub(crate) struct SqliteProjectWorkflowRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

impl SqliteProjectWorkflowRepository {
    /// Blocking (asks the database whether it accepts writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }
}

impl From<StorageFailure> for WorkflowError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(FailureCause::new(failure)),
        }
    }
}

/// The row's columns for a choice: `(mode, preset, profile_toml)`.
fn columns(choice: &WorkflowChoice) -> (&'static str, Option<String>, Option<String>) {
    match choice {
        WorkflowChoice::Preset(preset) => ("preset", Some(preset.id().to_owned()), None),
        WorkflowChoice::Custom(text) => ("custom", None, Some(text.clone())),
        WorkflowChoice::Off => ("off", None, None),
    }
}

fn choice(mode: &str, preset: Option<&str>, text: Option<String>) -> Option<WorkflowChoice> {
    match (mode, preset, text) {
        ("preset", Some(id), _) => WorkflowPreset::from_id(id).map(WorkflowChoice::Preset),
        ("custom", _, Some(text)) => Some(WorkflowChoice::Custom(text)),
        ("off", _, _) => Some(WorkflowChoice::Off),
        _ => None,
    }
}

impl ProjectWorkflowRepository for SqliteProjectWorkflowRepository {
    fn find(&self, project_id: &str) -> Result<Option<ProjectWorkflow>, WorkflowError> {
        let pool = self.pool.clone();
        let bound = project_id.to_owned();
        let row = block_on_storage(async move {
            sqlx::query(
                "SELECT mode, preset, profile_toml FROM workflow_profiles WHERE project_id = ?",
            )
            .bind(bound)
            .fetch_optional(&pool)
            .await
        })
        .map_err(StorageFailure::from)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let mode: String = row.try_get(0).map_err(StorageFailure::from)?;
        let preset: Option<String> = row.try_get(1).map_err(StorageFailure::from)?;
        let text: Option<String> = row.try_get(2).map_err(StorageFailure::from)?;
        match choice(&mode, preset.as_deref(), text) {
            Some(choice) => Ok(Some(ProjectWorkflow::restored(project_id, choice))),
            None => {
                tracing::warn!(
                    project_id,
                    mode,
                    ?preset,
                    "unknown stored workflow setting; ignored"
                );
                Ok(None)
            }
        }
    }

    fn save(&self, workflow: &ProjectWorkflow) -> Result<(), WorkflowError> {
        self.gate.ensure()?;
        let (mode, preset, text) = columns(workflow.choice());
        let pool = self.pool.clone();
        let project_id = workflow.project_id().to_owned();
        block_on_storage(async move {
            sqlx::query(
                "INSERT INTO workflow_profiles (project_id, mode, preset, profile_toml)
                 VALUES (?, ?, ?, ?)
                 ON CONFLICT (project_id) DO UPDATE SET
                     mode = excluded.mode,
                     preset = excluded.preset,
                     profile_toml = excluded.profile_toml",
            )
            .bind(project_id)
            .bind(mode)
            .bind(preset)
            .bind(text)
            .execute(&pool)
            .await
        })
        .map(|_| ())
        .map_err(|error| {
            let failure = classify(&error);
            if !failure.is_read_only() {
                tracing::error!(%error, project_id = workflow.project_id(), "cannot save the workflow");
            }
            failure.into()
        })
    }

    fn remove(&self, project_id: &str) -> Result<(), WorkflowError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        let project_id = project_id.to_owned();
        block_on_storage(async move {
            sqlx::query("DELETE FROM workflow_profiles WHERE project_id = ?")
                .bind(project_id)
                .execute(&pool)
                .await
        })
        .map(|_| ())
        .map_err(|error| classify(&error).into())
    }
}
