use std::collections::BTreeSet;

use sqlx::SqliteConnection;
use sqlx::migrate::Migrator;

static EMBEDDED: Migrator = sqlx::migrate!("../../migrations");

/// The migrations of the repo-root `migrations/`, embedded at compile time
/// (`<timestamp>_<module>_<what>.sql`, forward-only).
pub fn embedded_migrations() -> &'static Migrator {
    &EMBEDDED
}

/// The versions `migrator` knows (forward migrations only).
pub(crate) fn known_versions(migrator: &Migrator) -> BTreeSet<i64> {
    migrator
        .iter()
        .filter(|migration| !migration.migration_type.is_down_migration())
        .map(|migration| migration.version)
        .collect()
}

/// The versions applied to the database (empty for a new one), from sqlx's bookkeeping table.
pub(crate) async fn applied_versions(
    connection: &mut SqliteConnection,
) -> Result<BTreeSet<i64>, sqlx::Error> {
    let exists: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'",
    )
    .fetch_one(&mut *connection)
    .await?;
    if exists == 0 {
        return Ok(BTreeSet::new());
    }
    let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations")
        .fetch_all(&mut *connection)
        .await?;
    Ok(versions.into_iter().collect())
}
