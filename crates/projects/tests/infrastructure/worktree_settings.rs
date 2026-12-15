//! Worktree settings in SQLite: saved with the project, read back after a restart, and the
//! migration that adds them keeps the projects an older app saved (as `off`, `{session}`).

use std::sync::Arc;

use projects::wiring::ProjectHandlers;
use projects::{
    ListOpenProjectsQuery, OpenProjectCommand, UpdateProjectSettingsCommand, WorktreeModeView,
};
use shared::SystemClock;
use sqlx::migrate::Migrator;
use storage::{Database, block_on_storage, embedded_migrations};
use test_support::{close_database, database_file, git, open_migrated_database, scratch_dir};

use crate::support::data_dir;

fn handlers_on(database: &Database) -> ProjectHandlers {
    ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock))
}

#[test]
fn worktree_settings_survive_a_restart() {
    let scratch = scratch_dir();
    let folder = scratch.folder("app");
    // `create` is only for a project in git.
    git(&folder, &["init", "--quiet"]);
    let database = open_migrated_database(&data_dir(&scratch));
    let handlers = handlers_on(&database);
    let project = handlers
        .open_project
        .handle(OpenProjectCommand {
            path: folder.display().to_string(),
        })
        .expect("opened");
    handlers
        .update_project_settings
        .handle(UpdateProjectSettingsCommand {
            project_id: project.id,
            worktree_mode: WorktreeModeView::Create,
            worktree_name_template: "wt-{session}".to_owned(),
        })
        .expect("updated");
    close_database(database);

    let database = open_migrated_database(&data_dir(&scratch));
    let listed = handlers_on(&database)
        .list_open_projects
        .handle(ListOpenProjectsQuery {});
    close_database(database);

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].worktree_mode, WorktreeModeView::Create);
    assert_eq!(listed[0].worktree_name_template, "wt-{session}");
}

#[test]
fn projects_saved_before_the_worktree_settings_create_no_worktrees() {
    let scratch = scratch_dir();
    let data = data_dir(&scratch);
    let before: Vec<_> = embedded_migrations()
        .iter()
        .filter(|migration| migration.version < 20261215120000)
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
    let listed = handlers_on(&database)
        .list_open_projects
        .handle(ListOpenProjectsQuery {});
    let stored: (String, String) = block_on_storage({
        let pool = database.pool().clone();
        async move {
            sqlx::query_as("SELECT worktree_mode, worktree_name_template FROM projects")
                .fetch_one(&pool)
                .await
        }
    })
    .expect("row");
    close_database(database);

    assert_eq!(listed.len(), 1, "the project survives");
    assert_eq!(listed[0].name, "app");
    assert_eq!(listed[0].worktree_mode, WorktreeModeView::Off);
    assert_eq!(listed[0].worktree_name_template, "{session}");
    assert_eq!(stored, ("off".to_owned(), "{session}".to_owned()));
}

#[test]
fn a_new_project_takes_the_default_worktree_mode_saved_in_settings() {
    let scratch = scratch_dir();
    let database = open_migrated_database(&data_dir(&scratch));
    let settings = settings::wiring::SettingsHandlers::in_memory();
    let handlers = handlers_on(&database).reading_defaults_from(&settings);
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                default_worktree_mode: Some(settings::DefaultWorktreeModeView::Ask),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("setting saved");

    let project = handlers
        .open_project
        .handle(OpenProjectCommand {
            path: scratch.folder("fresh").display().to_string(),
        })
        .expect("opened");

    assert_eq!(project.worktree_mode, WorktreeModeView::Ask);
}
