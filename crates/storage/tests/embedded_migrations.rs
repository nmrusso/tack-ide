//! The migrations embedded in the binary (repo-root `migrations/`): naming, a fresh install with
//! the tables of TECHNICAL.md §6, and every migration applied on a database seeded with the
//! previous schema keeps its data.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

#[expect(
    dead_code,
    reason = "shared by the storage test binaries; each uses only part of it"
)]
mod support;

use std::fs;
use std::path::Path;

use sqlx::Row;
use sqlx::migrate::Migrator;
use storage::{Database, StorageStatus, block_on_storage, database_path_in, embedded_migrations};
use support::{connect, database_in, tables};
use test_support::{close_database, open_migrated_database, scratch_dir};

const MODULES: [&str; 7] = [
    "projects",
    "sessions",
    "settings",
    "reviews",
    "workflows",
    "runs",
    "documents",
];

fn migrations_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations")
}

/// The first `count` embedded migrations: the schema as an older release shipped it.
fn first(count: usize) -> Migrator {
    Migrator::with_migrations(embedded_migrations().iter().take(count).cloned().collect())
}

async fn columns(path: &Path, table: &str) -> Vec<String> {
    let mut connection = connect(path).await;
    let rows = sqlx::query("SELECT name FROM pragma_table_info(?) ORDER BY cid")
        .bind(table)
        .fetch_all(&mut connection)
        .await
        .expect("columns");
    rows.iter().map(|row| row.get::<String, _>(0)).collect()
}

#[test]
fn every_migration_file_is_named_timestamp_module_what() {
    let mut names: Vec<String> = fs::read_dir(migrations_dir())
        .expect("migrations folder")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(!names.is_empty());
    for name in &names {
        let stem = name
            .strip_suffix(".sql")
            .unwrap_or_else(|| panic!("{name}: not a .sql file"));
        let mut parts = stem.splitn(3, '_');
        let timestamp = parts.next().unwrap_or_default();
        let module = parts.next().unwrap_or_default();
        let what = parts.next().unwrap_or_default();
        assert!(
            timestamp.len() == 14 && timestamp.bytes().all(|b| b.is_ascii_digit()),
            "{name}: the prefix must be a YYYYMMDDHHMMSS timestamp"
        );
        assert!(
            MODULES.contains(&module),
            "{name}: `{module}` is not a module owning tables ({MODULES:?})"
        );
        assert!(
            !what.is_empty()
                && what
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
            "{name}: `<what>` must be snake_case"
        );
    }
    assert_eq!(
        names.len(),
        embedded_migrations().iter().count(),
        "every file is embedded (rebuild after adding one)"
    );
}

/// The columns of each module table after every embedded migration, in order.
const COLUMNS: &[(&str, &[&str])] = &[
    (
        "projects",
        &[
            "id",
            "path",
            "name",
            "is_open",
            "created_at",
            "last_opened_at",
            "worktree_mode",
            "worktree_name_template",
            "trusted",
        ],
    ),
    (
        "sessions",
        &[
            "id",
            "project_id",
            "provider",
            "name",
            "cwd",
            "provider_session_id",
            "status",
            "exit_code",
            "failure_message",
            "tab_order",
            "created_at",
            "last_active_at",
            "closed_at",
            "launch_options",
            "work_worktree",
            "conversation_seen",
        ],
    ),
    (
        "session_sets",
        &[
            "id",
            "project_id",
            "name",
            "entries",
            "layout",
            "created_at",
            "updated_at",
            "kind",
        ],
    ),
    ("settings", &["key", "value_json", "schema_version"]),
    (
        "review_comments",
        &[
            "id",
            "project_id",
            "session_id",
            "subagent_id",
            "worktree_path",
            "file",
            "side",
            "start_line",
            "end_line",
            "snippet",
            "body",
            "state",
            "created_at",
            "sent_at",
        ],
    ),
    (
        "workflow_profiles",
        &["project_id", "mode", "preset", "profile_toml"],
    ),
    (
        "run_configurations",
        &[
            "project_id",
            "key",
            "name",
            "command",
            "cwd",
            "env_json",
            "port_var",
            "default_port",
            "url_pattern",
            "origin",
        ],
    ),
    (
        "session_documents",
        &[
            "project_id",
            "session_id",
            "path",
            "kind",
            "origin",
            "first_at",
            "last_at",
        ],
    ),
];

#[tokio::test]
async fn a_fresh_install_creates_the_tables_of_every_module() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    let latest = embedded_migrations()
        .iter()
        .map(|migration| migration.version)
        .max()
        .expect("at least one migration");

    let database = Database::open(&path).await;

    assert_eq!(
        database.status(),
        &StorageStatus::Ready {
            schema_version: latest,
            migrated_from: Some(0),
            backup: None,
        }
    );
    database.close().await;
    assert_eq!(
        tables(&path).await,
        [
            "_sqlx_migrations",
            "projects",
            "review_comments",
            "run_configurations",
            "session_documents",
            "session_sets",
            "sessions",
            "settings",
            "workflow_profiles"
        ]
    );
    for (table, expected) in COLUMNS {
        assert_eq!(
            columns(&path, table).await,
            *expected,
            "columns of `{table}`"
        );
    }
}

#[tokio::test]
async fn each_migration_keeps_the_data_of_the_schema_before_it() {
    let total = embedded_migrations().iter().count();
    for applied in 1..total {
        let scratch = scratch_dir();
        let path = database_in(&scratch);
        Database::open_with(&path, &first(applied))
            .await
            .close()
            .await;
        let mut connection = connect(&path).await;
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('0192f0c0-0000-7000-8000-000000000001', '/work/app', 'app', 1, 10, 20)",
        )
        .execute(&mut connection)
        .await
        .expect("seed a project");
        drop(connection);

        let database = Database::open(&path).await;

        assert!(
            matches!(
                database.status(),
                StorageStatus::Ready {
                    backup: Some(_),
                    ..
                }
            ),
            "upgrade from {applied} migration(s): {:?}",
            database.status()
        );
        let (name, opened): (String, i64) =
            sqlx::query_as("SELECT name, last_opened_at FROM projects WHERE path = '/work/app'")
                .fetch_one(database.pool())
                .await
                .expect("the seeded project survives");
        assert_eq!((name.as_str(), opened), ("app", 20));
        database.close().await;
    }
}

#[test]
fn sessions_belong_to_a_project() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        let pool = &pool;
        let orphan = sqlx::query(
            "INSERT INTO sessions (id, project_id, provider, cwd, status, tab_order, created_at, last_active_at)
             VALUES ('s1', 'missing', 'claude', '/work/app', 'running', 0, 1, 1)",
        )
        .execute(pool)
        .await;

        assert!(orphan.is_err(), "foreign keys are enforced");
    });
    close_database(database);
}

#[test]
fn a_project_workflow_belongs_to_a_project_and_goes_with_it() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        let pool = &pool;
        let orphan = sqlx::query(
            "INSERT INTO workflow_profiles (project_id, mode) VALUES ('missing', 'off')",
        )
        .execute(pool)
        .await;
        assert!(orphan.is_err(), "foreign keys are enforced");

        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('p1', '/work/app', 'app', 1, 10, 20)",
        )
        .execute(pool)
        .await
        .expect("project");
        sqlx::query(
            "INSERT INTO workflow_profiles (project_id, mode, preset) VALUES ('p1', 'preset', 'sdd')",
        )
        .execute(pool)
        .await
        .expect("workflow");
        sqlx::query("DELETE FROM projects WHERE id = 'p1'")
            .execute(pool)
            .await
            .expect("project deleted");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM workflow_profiles")
            .fetch_one(pool)
            .await
            .expect("count");
        assert_eq!(left, 0);
    });
    close_database(database);
}

#[test]
fn a_document_belongs_to_a_session_and_goes_with_it() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();

    let (listed_twice, left) = block_on_storage(async move {
        for statement in [
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('p1', '/work/app', 'app', 1, 1, 1)",
            "INSERT INTO sessions (id, project_id, provider, cwd, status, tab_order, created_at,
                                   last_active_at)
             VALUES ('s1', 'p1', 'claude', '/work/app', 'running', 0, 1, 1)",
        ] {
            sqlx::query(statement).execute(&pool).await.expect("seed");
        }
        let document = "INSERT INTO session_documents (project_id, session_id, path, kind, origin,
                                                       first_at, last_at)
                        VALUES ('p1', 's1', '/tmp/a.png', 'image', 'named', 1, 1)";
        sqlx::query(document).execute(&pool).await.expect("saved");
        let listed_twice = sqlx::query(document).execute(&pool).await.is_ok();
        sqlx::query("DELETE FROM sessions WHERE id = 's1'")
            .execute(&pool)
            .await
            .expect("deleted");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM session_documents")
            .fetch_one(&pool)
            .await
            .expect("count");
        (listed_twice, left)
    });

    assert!(!listed_twice, "a session has a path once");
    assert_eq!(left, 0);
    close_database(database);
}

#[test]
fn review_comments_belong_to_a_session_and_go_with_it() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        let pool = &pool;
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('p1', '/work/app', 'app', 1, 1, 1)",
        )
        .execute(pool)
        .await
        .expect("project");
        sqlx::query(
            "INSERT INTO sessions (id, project_id, provider, cwd, status, tab_order, created_at, last_active_at)
             VALUES ('s1', 'p1', 'claude', '/work/app', 'running', 0, 1, 1)",
        )
        .execute(pool)
        .await
        .expect("session");
        let comment = |id: &'static str, session: &'static str| {
            sqlx::query(
                "INSERT INTO review_comments (id, project_id, session_id, worktree_path, file, side,
                                              start_line, end_line, snippet, body, state, created_at)
                 VALUES (?, 'p1', ?, '/work/app', 'a.rs', 'new', 1, 1, 'x', 'why', 'draft', 1)",
            )
            .bind(id)
            .bind(session)
        };

        let orphan = comment("c0", "missing").execute(pool).await;
        comment("c1", "s1")
            .execute(pool)
            .await
            .expect("a comment of the session");
        sqlx::query("DELETE FROM sessions WHERE id = 's1'")
            .execute(pool)
            .await
            .expect("session deleted");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM review_comments")
            .fetch_one(pool)
            .await
            .expect("count");

        assert!(orphan.is_err(), "foreign keys are enforced");
        assert_eq!(left, 0, "a session's comments go with it");
    });
    close_database(database);
}

#[test]
fn session_sets_belong_to_a_project_and_go_with_it() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        let pool = &pool;
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('p1', '/work/app', 'app', 1, 1, 1)",
        )
        .execute(pool)
        .await
        .expect("project");
        let set = |id: &'static str, project: &'static str| {
            sqlx::query(
                "INSERT INTO session_sets (id, project_id, name, entries, layout, created_at, updated_at)
                 VALUES (?, ?, 'Billing', '{\"schema_version\":1,\"entries\":[]}', '{}', 1, 1)",
            )
            .bind(id)
            .bind(project)
        };

        let orphan = set("x0", "missing").execute(pool).await;
        set("x1", "p1")
            .execute(pool)
            .await
            .expect("a set of the project");
        sqlx::query("DELETE FROM projects WHERE id = 'p1'")
            .execute(pool)
            .await
            .expect("project deleted");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM session_sets")
            .fetch_one(pool)
            .await
            .expect("count");

        assert!(orphan.is_err(), "foreign keys are enforced");
        assert_eq!(left, 0, "a project's sets go with it");
    });
    close_database(database);
}

#[test]
fn run_configurations_belong_to_a_project_and_go_with_it() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        let pool = &pool;
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('p1', '/work/app', 'app', 1, 1, 1)",
        )
        .execute(pool)
        .await
        .expect("project");
        let configuration = |project: &'static str| {
            sqlx::query(
                "INSERT INTO run_configurations (project_id, key, name, command, cwd, env_json,
                                                 port_var, default_port, url_pattern, origin)
                 VALUES (?, 'user:1', 'web', 'pnpm dev', '', '[]', 'PORT', 5173, NULL, 'user')",
            )
            .bind(project)
        };

        let orphan = configuration("missing").execute(pool).await;
        configuration("p1")
            .execute(pool)
            .await
            .expect("a configuration of the project");
        let duplicate = configuration("p1").execute(pool).await;
        sqlx::query("DELETE FROM projects WHERE id = 'p1'")
            .execute(pool)
            .await
            .expect("project deleted");
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM run_configurations")
            .fetch_one(pool)
            .await
            .expect("count");

        assert!(orphan.is_err(), "foreign keys are enforced");
        assert!(duplicate.is_err(), "one configuration per (project, key)");
        assert_eq!(left, 0, "a project's run configurations go with it");
    });
    close_database(database);
}

#[test]
fn the_default_database_lives_in_the_app_data_folder() {
    let path = database_path_in(Path::new("/home/someone/.local/share"));
    assert_eq!(
        path,
        Path::new("/home/someone/.local/share/tack-ide/state.db")
    );
}

/// Each migration and the checksum of its file, as it was first applied. Only add to this list: a
/// database that already applied a migration is not opened once the file differs, not even in a
/// comment. A change to the schema is a new migration.
const APPLIED: &[(i64, &str)] = &[
    (
        20261213120000,
        "96950a6e85466662e352b412657542da42d2402d87fa6d09346f2e0f8e03f67383416b652f5c0ca49aab3981d4d35467",
    ),
    (
        20261213120100,
        "f3752c9b7bc9b22f6a8cc8ada841e0067f112fec3971fd76afbff65ccd2271198dc02167cb43f81f817b4e147f73b72f",
    ),
    (
        20261213120200,
        "1eb9b35a0744c14dea4dcbd8962572250ddb9a22bb16614b44d30683178acb066630ca88af270bd3a379201751198a9c",
    ),
    (
        20261214120000,
        "42ca4cf1c9522def183bc046216b39476f93639a1aedc4e907fc72e7586cde4a51095ee93eb280988d1096d40591d276",
    ),
    (
        20261215120000,
        "d117306411bd66aae144e74e4bc1460c0d5c7eea245ad54918ca9a1319ba0dc9cf78bc9fd0e637dc2581935c98d70a8e",
    ),
    (
        20261216120000,
        "6968ecabf8219b5faaa4f09f95f1e8d5eeec51a6a2963f565b8fb951db84207f1641c81bafcf5427eea5c0eca4926500",
    ),
    (
        20261216130000,
        "1fcbeb0ae18d1d541a9c8a7659f54480f3312d38265385144eb6c35aa1c1c77d404189d45c096952d24e95fc2cbf5b29",
    ),
    (
        20261216140000,
        "743a954d2ae495da7125194870e438fa8dc31c8f3307a2c9d74ee46894de4cd33ceba285d0eac92f5e446e5695ae6347",
    ),
    (
        20261217120000,
        "4248a18a73c4473631134cacccc5da686f0746eda5102aec27264ab8066a98bfa27b53cd922976d7e08e27d993cfcd47",
    ),
    (
        20261218120000,
        "e96a38284fe8178fdee0cbd4aedfbddbd371a2603de09769e278f034879ea19e8b31b853d74f1d0df25248d9724c7e8a",
    ),
    (
        20261219120000,
        "02bd1a4cf7ad2ea957359974a76b4c44ee4ce74b26e761ef2fc5338fc213598e5fd323027c0087b7db0a5ab0488b5e2a",
    ),
    (
        20261220120000,
        "0219e494c75cf0350a18f487f2c7132ce5e7a00cccc01dabd696d8da15c8bf760b5fb08b5b3933c1b394093c46639b47",
    ),
    (
        20261222120000,
        "b286353bef0f1ae1d778417aa619d7023d05a399c1ab67eb0b911ad19131ac894e0c6c480196788d92add76e82776f4d",
    ),
    (
        20261222130000,
        "f220c88f98fc75c361fefeb8b314162a5140b88ab0bc2518e2c4ca0d42c9d1d590902897c1dc351306802d5a6298ad22",
    ),
];

#[test]
fn a_migration_already_applied_never_changes() {
    let embedded: Vec<(i64, String)> = embedded_migrations()
        .iter()
        .map(|migration| {
            let checksum = migration.checksum.iter();
            (
                migration.version,
                checksum.map(|byte| format!("{byte:02x}")).collect(),
            )
        })
        .collect();

    let applied: Vec<(i64, String)> = APPLIED
        .iter()
        .map(|(version, checksum)| (*version, (*checksum).to_owned()))
        .collect();
    assert_eq!(embedded, applied);
}
