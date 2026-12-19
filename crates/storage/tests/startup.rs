//! The startup sequence on temporary database files, with migration sets built in code:
//! fresh install, upgrade with backup, backup rotation, a failed migration restoring the backup,
//! a database newer than the app (read-only) and an unreadable file.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod support;

use std::fs;
use std::path::Path;
use test_support::unix::PermissionsExt;

use storage::{BACKUPS_KEPT, Database, StorageStatus};
use support::{
    applied_versions, backups, connect, database_in, migration, migrations_up_to, migrator,
    note_bodies, tables,
};
use test_support::scratch_dir;

async fn insert_note(database: &Database, body: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO notes (body) VALUES (?)")
        .bind(body)
        .execute(database.pool())
        .await
        .map(|_| ())
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

#[tokio::test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
async fn a_new_database_its_wal_and_its_folder_are_private_to_the_user() {
    let scratch = scratch_dir();
    let path = scratch.path().join("tack-ide").join("state.db");

    let database = Database::open_with(&path, &migrator(migrations_up_to(1))).await;

    insert_note(&database, "in the WAL")
        .await
        .expect("writable");
    assert_eq!(mode(path.parent().expect("folder")), 0o700);
    for file in ["state.db", "state.db-wal", "state.db-shm"] {
        assert_eq!(mode(&path.with_file_name(file)), 0o600, "{file}");
    }
    database.close().await;
}

#[tokio::test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
async fn the_backup_taken_before_migrating_is_private_to_the_user() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let old = Database::open_with(&path, &migrator(migrations_up_to(1))).await;
    old.close().await;

    let database = Database::open_with(&path, &migrator(migrations_up_to(2))).await;

    assert!(database.is_writable());
    assert_eq!(mode(&path.with_file_name("state.db.bak-1")), 0o600);
    database.close().await;
}

#[tokio::test]
async fn a_fresh_install_creates_the_file_and_applies_every_migration_without_backup() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);

    let database = Database::open_with(&path, &migrator(migrations_up_to(2))).await;

    assert_eq!(
        database.status(),
        &StorageStatus::Ready {
            schema_version: 2,
            migrated_from: Some(0),
            backup: None,
        }
    );
    assert!(database.is_writable());
    assert_eq!(database.path(), Some(path.as_path()));
    insert_note(&database, "first").await.expect("writable");
    database.close().await;
    assert!(path.is_file());
    assert_eq!(applied_versions(&path).await, vec![1, 2]);
    assert!(backups(&path).is_empty());
}

#[tokio::test]
async fn an_up_to_date_database_opens_without_migrating_or_backing_up() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let migrations = migrator(migrations_up_to(2));
    Database::open_with(&path, &migrations).await.close().await;

    let database = Database::open_with(&path, &migrations).await;

    assert_eq!(
        database.status(),
        &StorageStatus::Ready {
            schema_version: 2,
            migrated_from: None,
            backup: None,
        }
    );
    database.close().await;
    assert!(backups(&path).is_empty());
}

#[tokio::test]
async fn an_upgrade_backs_up_the_old_file_then_migrates_keeping_the_data() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let old = Database::open_with(&path, &migrator(migrations_up_to(1))).await;
    insert_note(&old, "kept").await.expect("seed");
    old.close().await;

    let database = Database::open_with(&path, &migrator(migrations_up_to(3))).await;

    let backup = path.with_file_name("state.db.bak-1");
    assert_eq!(
        database.status(),
        &StorageStatus::Ready {
            schema_version: 3,
            migrated_from: Some(1),
            backup: Some(backup.clone()),
        }
    );
    database.close().await;
    assert_eq!(note_bodies(&path).await, vec!["kept"]);
    assert_eq!(
        tables(&path).await,
        ["_sqlx_migrations", "notes", "t2", "t3"]
    );
    // The backup is the database as it was before migrating.
    assert_eq!(note_bodies(&backup).await, vec!["kept"]);
    assert_eq!(applied_versions(&backup).await, vec![1]);
}

#[tokio::test]
async fn only_the_last_three_backups_are_kept() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    for version in 1..=6 {
        Database::open_with(&path, &migrator(migrations_up_to(version)))
            .await
            .close()
            .await;
    }

    assert_eq!(BACKUPS_KEPT, 3);
    // Upgrades from 1, 2, 3, 4 and 5 each left a backup; the oldest two were removed.
    assert_eq!(
        backups(&path),
        ["state.db.bak-3", "state.db.bak-4", "state.db.bak-5"]
    );
}

#[tokio::test]
async fn backups_rotate_by_version_not_by_name() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    Database::open_with(&path, &migrator(migrations_up_to(1)))
        .await
        .close()
        .await;
    let folder = path.parent().expect("folder");
    // `bak-10` sorts before `bak-9` as text; it is the newer one.
    for stale in [
        "state.db.bak-9",
        "state.db.bak-10",
        "state.db.bak-0",
        "other.bak-1",
    ] {
        fs::write(folder.join(stale), b"").expect("seed backup");
    }

    Database::open_with(&path, &migrator(migrations_up_to(2)))
        .await
        .close()
        .await;

    assert_eq!(
        backups(&path),
        ["state.db.bak-1", "state.db.bak-10", "state.db.bak-9"]
    );
    assert!(folder.join("other.bak-1").exists(), "foreign files stay");
}

#[tokio::test]
async fn a_failed_migration_restores_the_backup_and_reports_it() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let old = Database::open_with(&path, &migrator(migrations_up_to(2))).await;
    insert_note(&old, "kept").await.expect("seed");
    old.close().await;
    let mut broken = migrations_up_to(2);
    // 3 succeeds (and commits), then 4 fails: the file must come back as it was at 2.
    broken.push(migration(
        3,
        "CREATE TABLE t3 (id INTEGER PRIMARY KEY); INSERT INTO notes (body) VALUES ('from 3');",
    ));
    broken.push(migration(4, "CREATE TABLE notes (id INTEGER);"));

    let database = Database::open_with(&path, &migrator(broken)).await;

    let backup = path.with_file_name("state.db.bak-2");
    match database.status() {
        StorageStatus::Failed {
            error,
            restored_backup,
        } => {
            assert!(
                error.contains('4'),
                "the error names the migration: {error}"
            );
            assert_eq!(restored_backup.as_ref(), Some(&backup));
        }
        other => panic!("expected a failure, got {other:?}"),
    }
    assert!(!database.is_writable());
    assert!(
        insert_note(&database, "lost").await.is_err(),
        "nothing is written after a failed startup"
    );
    database.close().await;
    assert_eq!(applied_versions(&path).await, vec![1, 2]);
    assert_eq!(tables(&path).await, ["_sqlx_migrations", "notes", "t2"]);
    assert_eq!(note_bodies(&path).await, vec!["kept"]);
}

#[tokio::test]
async fn a_failed_migration_on_a_fresh_install_leaves_no_file_behind() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let mut broken = migrations_up_to(1);
    broken.push(migration(2, "NOT SQL AT ALL;"));

    let database = Database::open_with(&path, &migrator(broken)).await;

    assert!(matches!(
        database.status(),
        StorageStatus::Failed {
            restored_backup: None,
            ..
        }
    ));
    database.close().await;
    assert!(!path.exists(), "a half-migrated new file is removed");
    assert!(backups(&path).is_empty());
}

#[tokio::test]
async fn a_database_newer_than_the_app_is_opened_read_only() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let newer = Database::open_with(&path, &migrator(migrations_up_to(3))).await;
    insert_note(&newer, "from the newer app")
        .await
        .expect("seed");
    newer.close().await;

    let database = Database::open_with(&path, &migrator(migrations_up_to(2))).await;

    assert_eq!(
        database.status(),
        &StorageStatus::NewerThanApp {
            database_version: 3,
            app_version: 2,
            unknown_migrations: vec![3],
        }
    );
    assert!(!database.is_writable());
    let read: Vec<String> = sqlx::query_scalar("SELECT body FROM notes")
        .fetch_all(database.pool())
        .await
        .expect("reads still work");
    assert_eq!(read, ["from the newer app"]);
    assert!(insert_note(&database, "refused").await.is_err());
    database.close().await;
    assert_eq!(applied_versions(&path).await, vec![1, 2, 3]);
    assert_eq!(note_bodies(&path).await, vec!["from the newer app"]);
    assert!(backups(&path).is_empty(), "nothing to back up");
}

#[tokio::test]
async fn a_file_that_is_not_a_database_is_reported_and_left_untouched() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    let garbage = vec![0x42_u8; 8192];
    fs::write(&path, &garbage).expect("garbage file");

    let database = Database::open_with(&path, &migrator(migrations_up_to(1))).await;

    assert!(matches!(database.status(), StorageStatus::Failed { .. }));
    database.close().await;
    assert_eq!(fs::read(&path).expect("still there"), garbage);
}

#[tokio::test]
async fn a_folder_that_cannot_be_created_is_reported() {
    let scratch = scratch_dir();
    let blocker = scratch.path().join("data");
    fs::write(&blocker, b"a file where the folder should be").expect("blocker");

    let database =
        Database::open_with(&database_in(&scratch), &migrator(migrations_up_to(1))).await;

    assert!(matches!(database.status(), StorageStatus::Failed { .. }));
    assert!(!database.is_writable());
    database.close().await;
}

#[tokio::test]
async fn an_unavailable_database_is_failed_and_not_writable() {
    let database = Database::unavailable("no data directory");

    assert_eq!(
        database.status(),
        &StorageStatus::Failed {
            error: "no data directory".to_owned(),
            restored_backup: None,
        }
    );
    assert!(!database.is_writable());
    assert_eq!(database.path(), None);
    database.close().await;
}

#[tokio::test]
async fn the_database_is_in_wal_mode_with_foreign_keys_on() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let database = Database::open_with(&path, &migrator(migrations_up_to(1))).await;

    let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(database.pool())
        .await
        .expect("journal mode");
    let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(database.pool())
        .await
        .expect("foreign keys");

    assert_eq!(journal, "wal");
    assert_eq!(foreign_keys, 1);
    database.close().await;
    // Checkpointed and released on close: a plain connection sees everything.
    let mut connection = connect(&path).await;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM notes")
        .fetch_one(&mut connection)
        .await
        .expect("count");
    assert_eq!(count, 0);
}
