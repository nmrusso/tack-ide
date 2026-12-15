use std::path::Path;

use serde::Serialize;
use storage::{Database, StorageStatus};
use tauri::State;

use crate::logging;

/// How the database startup went, for the UI: `ready`, `newerThanApp` (opened read-only: the
/// app must say nothing is saved) or `failed` (blocking: the error and where the logs are).
/// Versions are migration timestamps, sent as text (they do not fit a JS number safely).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum StorageStatusView {
    Ready {
        schema_version: String,
        /// The version migrated from on this start (`"0"`: a new database); `null` when it was
        /// already up to date.
        migrated_from: Option<String>,
        /// The copy taken before migrating.
        backup_path: Option<String>,
    },
    NewerThanApp {
        database_version: String,
        app_version: String,
        database_path: Option<String>,
    },
    Failed {
        error: String,
        /// The backup put back after a failed migration.
        restored_backup_path: Option<String>,
        database_path: Option<String>,
        log_dir: Option<String>,
    },
}

impl StorageStatusView {
    pub fn of(database: &Database, log_dir: Option<&Path>) -> Self {
        let text = |path: &Path| path.display().to_string();
        let database_path = database.path().map(text);
        match database.status() {
            StorageStatus::Ready {
                schema_version,
                migrated_from,
                backup,
            } => Self::Ready {
                schema_version: schema_version.to_string(),
                migrated_from: migrated_from.map(|version| version.to_string()),
                backup_path: backup.as_deref().map(text),
            },
            StorageStatus::NewerThanApp {
                database_version,
                app_version,
                ..
            } => Self::NewerThanApp {
                database_version: database_version.to_string(),
                app_version: app_version.to_string(),
                database_path,
            },
            StorageStatus::Failed {
                error,
                restored_backup,
            } => Self::Failed {
                error: error.clone(),
                restored_backup_path: restored_backup.as_deref().map(text),
                database_path,
                log_dir: log_dir.map(text),
            },
        }
    }
}

/// The outcome of the database startup (backup → migrate → downgrade guard). The UI asks once
/// at launch and blocks on `failed`.
#[tauri::command]
pub fn get_storage_status(database: State<'_, Database>) -> StorageStatusView {
    let log_dir = logging::default_log_dir().ok();
    StorageStatusView::of(&database, log_dir.as_deref())
}
