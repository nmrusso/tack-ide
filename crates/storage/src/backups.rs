//! Copies of the database taken before migrating: `state.db.bak-<from_version>` next to it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sqlx::SqliteConnection;

use crate::private_files::create_private_file;
use crate::storage_error::StorageError;

/// How many backups are kept (the most recent versions).
pub const BACKUPS_KEPT: usize = 3;

/// `<database>.bak-<from_version>`.
pub(crate) fn backup_path(database: &Path, from_version: i64) -> PathBuf {
    let mut name = database.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".bak-{from_version}"));
    database.with_file_name(name)
}

/// Writes a consistent copy of the open database to `backup` (`VACUUM INTO`, so pages still in
/// the WAL are included), private to the user, replacing an older copy of the same version. A copy
/// that failed leaves nothing.
pub(crate) async fn back_up(
    connection: &mut SqliteConnection,
    backup: &Path,
) -> Result<(), StorageError> {
    remove_if_present(backup).map_err(|source| StorageError::RemoveBackup {
        backup: backup.to_path_buf(),
        source,
    })?;
    // `VACUUM INTO` takes an empty file, and no mode for the one it would create.
    create_private_file(backup).map_err(|source| backup_error(backup, source.into()))?;
    let copied = sqlx::query("VACUUM INTO ?")
        .bind(backup.to_string_lossy().into_owned())
        .execute(&mut *connection)
        .await;
    if let Err(source) = copied {
        remove_if_present(backup).ok();
        return Err(backup_error(backup, source));
    }
    Ok(())
}

fn backup_error(backup: &Path, source: sqlx::Error) -> StorageError {
    StorageError::Backup {
        backup: backup.to_path_buf(),
        source,
    }
}

/// Removes every backup of `database` but the [`BACKUPS_KEPT`] of the highest versions (never
/// `keep`, the one just taken). Returns the removed ones.
pub(crate) fn rotate(database: &Path, keep: &Path) -> Result<Vec<PathBuf>, StorageError> {
    let mut backups = backups_of(database);
    // Newest (highest version) first.
    backups.sort_by(|(a, _), (b, _)| b.cmp(a));
    let mut removed = Vec::new();
    for (_, backup) in backups.into_iter().skip(BACKUPS_KEPT) {
        if backup == keep {
            continue;
        }
        remove_if_present(&backup).map_err(|source| StorageError::RemoveBackup {
            backup: backup.clone(),
            source,
        })?;
        removed.push(backup);
    }
    Ok(removed)
}

/// Puts `backup` back in place of `database` (closed), dropping its WAL and shared-memory files.
pub(crate) fn restore(database: &Path, backup: &Path) -> Result<(), StorageError> {
    let restore = || -> io::Result<()> {
        remove_sidecars(database)?;
        fs::copy(backup, database)?;
        Ok(())
    };
    restore().map_err(|source| StorageError::Restore {
        backup: backup.to_path_buf(),
        source,
    })
}

/// Removes a database file this start created (with its WAL and shared-memory files).
pub(crate) fn discard(database: &Path) -> io::Result<()> {
    remove_sidecars(database)?;
    remove_if_present(database)
}

fn backups_of(database: &Path) -> Vec<(i64, PathBuf)> {
    let Some(folder) = database.parent() else {
        return Vec::new();
    };
    let prefix = format!(
        "{}.bak-",
        database.file_name().unwrap_or_default().to_string_lossy()
    );
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let version = name.to_str()?.strip_prefix(&prefix)?.parse::<i64>().ok()?;
            Some((version, entry.path()))
        })
        .collect()
}

fn remove_sidecars(database: &Path) -> io::Result<()> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut name = database.file_name().unwrap_or_default().to_os_string();
        name.push(suffix);
        remove_if_present(&database.with_file_name(name))?;
    }
    Ok(())
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
