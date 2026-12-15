//! Helpers for the storage tests: where the database goes in a scratch directory (never the real
//! data dir) and migration sets built in code.

use std::fs;
use std::path::{Path, PathBuf};

use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection, Row, SqlSafeStr, SqliteConnection};
use test_support::ScratchDir;

/// `<scratch>/data/state.db`: the database file a fresh install creates (its folder does not
/// exist yet).
pub fn database_in(scratch: &ScratchDir) -> PathBuf {
    scratch.path().join("data").join("state.db")
}

/// The backup files next to `database`, sorted by name.
pub fn backups(database: &Path) -> Vec<String> {
    let prefix = format!(
        "{}.bak-",
        database.file_name().expect("file").to_string_lossy()
    );
    let mut names: Vec<String> = fs::read_dir(database.parent().expect("folder"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with(&prefix))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Migrations 1..=n of a sample schema: 1 creates `notes`, every later one adds a table `t<n>`.
pub fn migrations_up_to(n: i64) -> Vec<Migration> {
    (1..=n)
        .map(|version| {
            let sql = if version == 1 {
                "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);".to_owned()
            } else {
                format!("CREATE TABLE t{version} (id INTEGER PRIMARY KEY);")
            };
            migration(version, &sql)
        })
        .collect()
}

pub fn migration(version: i64, sql: &str) -> Migration {
    Migration::new(
        version,
        format!("sample step {version}").into(),
        MigrationType::Simple,
        sqlx::AssertSqlSafe(sql.to_owned()).into_sql_str(),
        false,
    )
}

pub fn migrator(migrations: Vec<Migration>) -> Migrator {
    Migrator::with_migrations(migrations)
}

/// A direct connection to `path`, outside `Database` (to seed or inspect a file).
pub async fn connect(path: &Path) -> SqliteConnection {
    SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .connect()
        .await
        .expect("connect")
}

pub async fn tables(path: &Path) -> Vec<String> {
    let mut connection = connect(path).await;
    let rows = sqlx::query(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )
    .fetch_all(&mut connection)
    .await
    .expect("tables");
    connection.close().await.ok();
    rows.iter().map(|row| row.get::<String, _>(0)).collect()
}

pub async fn applied_versions(path: &Path) -> Vec<i64> {
    let mut connection = connect(path).await;
    let rows = sqlx::query("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(&mut connection)
        .await
        .expect("applied versions");
    connection.close().await.ok();
    rows.iter().map(|row| row.get::<i64, _>(0)).collect()
}

pub async fn note_bodies(path: &Path) -> Vec<String> {
    let mut connection = connect(path).await;
    let rows = sqlx::query("SELECT body FROM notes ORDER BY id")
        .fetch_all(&mut connection)
        .await
        .expect("notes");
    connection.close().await.ok();
    rows.iter().map(|row| row.get::<String, _>(0)).collect()
}
