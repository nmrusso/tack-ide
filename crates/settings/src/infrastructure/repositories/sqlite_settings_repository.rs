use sqlx::{Row, SqliteExecutor};
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::stored_setting::StoredSetting;
use crate::domain::repositories::settings_repository::SettingsRepository;
use crate::domain::types::settings_error::SettingsError;

/// Settings in the `settings` table (`key`, `value_json`, `schema_version`), read and written
/// on each call (no runtime state to keep). When the database only accepts reads, saves fail
/// with `StorageReadOnly`.
pub(crate) struct SqliteSettingsRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

impl SqliteSettingsRepository {
    /// Blocking (asks the database whether it accepts writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }
}

const UPSERT: &str = "INSERT INTO settings (key, value_json, schema_version) VALUES (?, ?, ?)
     ON CONFLICT (key) DO UPDATE SET
         value_json = excluded.value_json,
         schema_version = excluded.schema_version";

async fn upsert<'e>(
    executor: impl SqliteExecutor<'e>,
    setting: &StoredSetting,
) -> Result<(), sqlx::Error> {
    sqlx::query(UPSERT)
        .bind(setting.key.clone())
        .bind(setting.value.to_string())
        .bind(i64::from(setting.schema_version))
        .execute(executor)
        .await
        .map(|_| ())
}

async fn upsert_all(pool: &SqlitePool, settings: &[StoredSetting]) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    for setting in settings {
        upsert(&mut *transaction, setting).await?;
    }
    transaction.commit().await
}

/// `error` classified; logged with the `keys` saved unless the database only accepts reads
/// (expected).
fn save_failed(error: &sqlx::Error, keys: &str) -> StorageFailure {
    let failure = classify(error);
    if !failure.is_read_only() {
        tracing::error!(%error, keys, "cannot save the settings");
    }
    failure
}

impl From<StorageFailure> for SettingsError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(failure.to_string()),
        }
    }
}

impl SettingsRepository for SqliteSettingsRepository {
    fn get(&self, key: &str) -> Result<Option<StoredSetting>, SettingsError> {
        let pool = self.pool.clone();
        let bound = key.to_owned();
        let row = block_on_storage(async move {
            sqlx::query("SELECT value_json, schema_version FROM settings WHERE key = ?")
                .bind(bound)
                .fetch_optional(&pool)
                .await
        })
        .map_err(StorageFailure::from)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let value_json: String = row.try_get(0).map_err(StorageFailure::from)?;
        let schema_version: i64 = row.try_get(1).map_err(StorageFailure::from)?;
        let value =
            serde_json::from_str(&value_json).map_err(|error| SettingsError::InvalidValue {
                key: key.to_owned(),
                reason: error.to_string(),
            })?;
        let schema_version =
            u32::try_from(schema_version).map_err(|_| SettingsError::InvalidSchemaVersion {
                key: key.to_owned(),
                version: u32::MAX,
            })?;
        Ok(Some(StoredSetting {
            key: key.to_owned(),
            value,
            schema_version,
        }))
    }

    fn save(&self, setting: &StoredSetting) -> Result<(), SettingsError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        let saved = setting.clone();
        block_on_storage(async move { upsert(&pool, &saved).await })
            .map_err(|error| save_failed(&error, &setting.key).into())
    }

    fn save_all(&self, settings: &[StoredSetting]) -> Result<(), SettingsError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        let saved = settings.to_vec();
        block_on_storage(async move { upsert_all(&pool, &saved).await }).map_err(|error| {
            let keys: Vec<&str> = settings
                .iter()
                .map(|setting| setting.key.as_str())
                .collect();
            save_failed(&error, &keys.join(", ")).into()
        })
    }
}
