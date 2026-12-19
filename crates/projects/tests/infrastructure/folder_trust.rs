//! Folder trust on real resources: saved in SQLite across restarts, the migration that adds it
//! keeps the projects an older app saved trusted, and real worktrees follow their project.

use std::sync::Arc;

use projects::wiring::ProjectHandlers;
use projects::{
    ListOpenProjectsQuery, OpenProjectCommand, ProjectError, ProjectView, SetProjectTrustCommand,
};
use shared::SystemClock;
use sqlx::migrate::Migrator;
use storage::{Database, embedded_migrations};
use test_support::{
    close_database, database_file, git, open_migrated_database, reopen_newer_than_app, scratch_dir,
};

use crate::support::data_dir;

fn handlers_on(database: &Database) -> ProjectHandlers {
    ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock))
}

fn open_at(handlers: &ProjectHandlers, folder: &std::path::Path) -> ProjectView {
    handlers
        .open_project
        .handle(OpenProjectCommand {
            path: folder.display().to_string(),
        })
        .expect("opened")
}

fn set_trust(
    handlers: &ProjectHandlers,
    project: &ProjectView,
    trusted: bool,
) -> Result<ProjectView, ProjectError> {
    handlers.set_project_trust.handle(SetProjectTrustCommand {
        project_id: project.id.clone(),
        trusted,
    })
}

#[test]
fn the_decision_survives_a_restart_both_ways() {
    let scratch = scratch_dir();
    let data = data_dir(&scratch);
    let folder = scratch.folder("app");
    let database = open_migrated_database(&data);
    let handlers = handlers_on(&database);
    let project = open_at(&handlers, &folder);
    assert!(!project.trusted, "a new project");
    set_trust(&handlers, &project, true).expect("saved");
    close_database(database);

    let database = open_migrated_database(&data);
    let handlers = handlers_on(&database);
    assert!(handlers.trusted_roots().trusts(&folder));
    set_trust(&handlers, &project, false).expect("saved");
    close_database(database);

    let database = open_migrated_database(&data);
    let handlers = handlers_on(&database);
    assert!(!handlers.trusted_roots().trusts(&folder));
    close_database(database);
}

#[test]
fn projects_saved_before_the_migration_stay_trusted_and_new_ones_are_not() {
    let scratch = scratch_dir();
    let data = data_dir(&scratch);
    let before: Vec<_> = embedded_migrations()
        .iter()
        .filter(|migration| migration.version < 20261218120000)
        .cloned()
        .collect();
    assert!(
        before.len() < embedded_migrations().iter().count(),
        "the migration is embedded"
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let older =
            Database::open_with(&database_file(&data), &Migrator::with_migrations(before)).await;
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES ('0192f0c0-0000-7000-8000-000000000001', ?, 'app', 1, 10, 20)",
        )
        .bind(scratch.folder("app").display().to_string())
        .execute(older.pool())
        .await
        .expect("seeded by an older app");
        older.close().await;
    });

    let database = open_migrated_database(&data);
    let handlers = handlers_on(&database);
    let listed = handlers.list_open_projects.handle(ListOpenProjectsQuery {});
    let fresh = open_at(&handlers, &scratch.folder("fresh"));
    let trusted = handlers.trusted_roots();

    assert_eq!(listed.len(), 1, "the project survives");
    assert!(listed[0].trusted);
    assert!(trusted.trusts(&scratch.folder("app")));
    assert!(!fresh.trusted);
    assert!(!trusted.trusts(&scratch.folder("fresh")));
    close_database(database);
}

#[test]
fn a_database_that_only_accepts_reads_changes_no_decision() {
    let scratch = scratch_dir();
    let data = data_dir(&scratch);
    let folder = scratch.folder("app");
    let database = open_migrated_database(&data);
    let project = open_at(&handlers_on(&database), &folder);
    close_database(database);
    let database = reopen_newer_than_app(&data);
    let handlers = handlers_on(&database);

    let refused = set_trust(&handlers, &project, true);

    assert_eq!(refused, Err(ProjectError::StorageReadOnly));
    assert!(!handlers.trusted_roots().trusts(&folder));
    close_database(database);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_real_worktree_beside_the_project_follows_it() {
    let scratch = scratch_dir();
    let folder = scratch.folder("app");
    git(&folder, &["init", "--quiet"]);
    git(
        &folder,
        &["commit", "--quiet", "--allow-empty", "-m", "start"],
    );
    let sibling = scratch.path().join("app-fix");
    git(
        &folder,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            sibling.to_str().expect("utf-8"),
        ],
    );
    let database = open_migrated_database(&data_dir(&scratch));
    let handlers = handlers_on(&database);
    let project = open_at(&handlers, &folder);
    let trusted = handlers.trusted_roots();
    assert!(!trusted.trusts(&sibling));

    set_trust(&handlers, &project, true).expect("saved");

    assert!(trusted.trusts(&sibling));
    assert!(!trusted.trusts(&scratch.folder("stranger")));
    close_database(database);
}
