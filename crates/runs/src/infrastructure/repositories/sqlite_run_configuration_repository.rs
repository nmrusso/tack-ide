use projects::ProjectId;
use shared::FailureCause;
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::repositories::run_configuration_repository::RunConfigurationRepository;
use crate::domain::types::run_error::RunError;
use crate::infrastructure::mappers::run_configuration_row::RunConfigurationRow;

/// Run configurations in the `run_configurations` table, read on demand. Rows that cannot be
/// read (written by a newer app) are skipped. When the database only accepts reads, saves fail
/// with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteRunConfigurationRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

impl SqliteRunConfigurationRepository {
    /// Blocking (asks the database whether it takes writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }
}

/// `error` classified, logged unless the database only accepts reads.
fn failed(error: sqlx::Error) -> StorageFailure {
    classify(&error).logged("run configurations storage failed")
}

impl From<StorageFailure> for RunError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(FailureCause::new(failure)),
        }
    }
}

impl RunConfigurationRepository for SqliteRunConfigurationRepository {
    fn list(&self, project_id: ProjectId) -> Result<Vec<RunConfiguration>, RunError> {
        let pool = self.pool.clone();
        let rows = block_on_storage(async move {
            sqlx::query(
                "SELECT project_id, key, name, command, cwd, env_json, port_var, default_port,
                        url_pattern, origin
                 FROM run_configurations WHERE project_id = ? ORDER BY rowid",
            )
            .bind(project_id.to_string())
            .fetch_all(&pool)
            .await
        })
        .map_err(failed)?;
        let mut configurations = Vec::with_capacity(rows.len());
        for row in &rows {
            let row = RunConfigurationRow::read(row).map_err(failed)?;
            let key = row.key.clone();
            match row.into_configuration() {
                Ok(configuration) => configurations.push(configuration),
                Err(error) => {
                    tracing::warn!(
                        %key,
                        error = %shared::error_chain(&error),
                        "skipping an unreadable run configuration row"
                    );
                }
            }
        }
        Ok(configurations)
    }

    fn save(&self, configuration: &RunConfiguration) -> Result<(), RunError> {
        self.gate.ensure()?;
        let row = RunConfigurationRow::of(configuration);
        let pool = self.pool.clone();
        block_on_storage(async move {
            sqlx::query(
                "INSERT INTO run_configurations (project_id, key, name, command, cwd, env_json,
                                                 port_var, default_port, url_pattern, origin)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT (project_id, key) DO UPDATE SET
                     name = excluded.name,
                     command = excluded.command,
                     cwd = excluded.cwd,
                     env_json = excluded.env_json,
                     port_var = excluded.port_var,
                     default_port = excluded.default_port,
                     url_pattern = excluded.url_pattern,
                     origin = excluded.origin",
            )
            .bind(row.project_id)
            .bind(row.key)
            .bind(row.name)
            .bind(row.command)
            .bind(row.cwd)
            .bind(row.env_json)
            .bind(row.port_var)
            .bind(row.default_port)
            .bind(row.url_pattern)
            .bind(row.origin)
            .execute(&pool)
            .await
        })
        .map_err(failed)?;
        Ok(())
    }

    fn delete(&self, project_id: ProjectId, key: &RunConfigurationKey) -> Result<bool, RunError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        let key = key.as_str().to_owned();
        let done = block_on_storage(async move {
            sqlx::query("DELETE FROM run_configurations WHERE project_id = ? AND key = ?")
                .bind(project_id.to_string())
                .bind(key)
                .execute(&pool)
                .await
        })
        .map_err(failed)?;
        Ok(done.rows_affected() > 0)
    }
}
