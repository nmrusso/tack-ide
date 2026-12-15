use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use projects::wiring::ProjectHandlers;
use projects::{
    CloseProjectCommand, ListOpenProjectsQuery, ListRecentProjectsQuery, OpenProjectCommand,
    ProjectError, ProjectView,
};
use shared::{FixedClock, Timestamp};
use sqlx::Row;
use storage::{Database, block_on_storage};
use test_support::{close_database, open_migrated_database, reopen_newer_than_app, scratch_dir};

use crate::support::{data_dir, failed_database};

struct App {
    clock: Arc<FixedClock>,
    handlers: ProjectHandlers,
}

/// The module as the app builds it on `database`, with its clock at `at` milliseconds.
fn start(database: &Database, at: i64) -> App {
    let clock = Arc::new(FixedClock::new(Timestamp::from_millis(at)));
    let handlers = ProjectHandlers::new(database.pool().clone(), clock.clone());
    App { clock, handlers }
}

impl App {
    fn open(&self, folder: &Path) -> Result<ProjectView, ProjectError> {
        self.clock.advance(Duration::from_secs(1));
        self.handlers.open_project.handle(OpenProjectCommand {
            path: folder.display().to_string(),
        })
    }

    fn close(&self, project: &ProjectView) -> Result<(), ProjectError> {
        self.handlers.close_project.handle(CloseProjectCommand {
            project_id: project.id.clone(),
        })
    }

    fn open_names(&self) -> Vec<String> {
        self.handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .map(|project| project.name)
            .collect()
    }

    fn recent(&self) -> Vec<(String, bool)> {
        self.handlers
            .list_recent_projects
            .handle(ListRecentProjectsQuery {})
            .into_iter()
            .map(|project| (project.name, project.is_open))
            .collect()
    }
}

/// `(is_open, created_at, last_opened_at)` of every row for `id`.
fn rows(database: &Database, id: &str) -> Vec<(i64, i64, i64)> {
    block_on_storage({
        let pool = database.pool().clone();
        let id = id.to_owned();
        async move {
            sqlx::query("SELECT is_open, created_at, last_opened_at FROM projects WHERE id = ?")
                .bind(id)
                .fetch_all(&pool)
                .await
        }
    })
    .expect("rows")
    .iter()
    .map(|row| (row.get(0), row.get(1), row.get(2)))
    .collect()
}

#[test]
fn the_projects_open_when_the_app_quit_are_open_after_a_restart() {
    let scratch = scratch_dir();
    let database = open_migrated_database(&data_dir(&scratch));
    let app = start(&database, 1_000);
    let alpha = app.open(&scratch.folder("alpha")).expect("opened");
    let beta = app.open(&scratch.folder("beta")).expect("opened");
    app.close(&alpha).expect("closed");
    drop(app);
    close_database(database);

    let database = open_migrated_database(&data_dir(&scratch));
    let app = start(&database, 9_000);

    assert_eq!(app.open_names(), ["beta"]);
    let listed = app
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {});
    assert_eq!(listed, vec![beta]);
}

#[test]
fn closing_keeps_the_row_marked_closed() {
    let scratch = scratch_dir();
    let database = open_migrated_database(&data_dir(&scratch));
    let app = start(&database, 1_000);
    let alpha = app.open(&scratch.folder("alpha")).expect("opened");

    app.close(&alpha).expect("closed");

    assert_eq!(rows(&database, &alpha.id), vec![(0, 2_000, 2_000)]);
}

#[test]
fn reopening_after_a_restart_keeps_the_id_and_created_at_and_moves_last_opened_at() {
    let scratch = scratch_dir();
    let database = open_migrated_database(&data_dir(&scratch));
    let folder = scratch.folder("alpha");
    let app = start(&database, 1_000);
    let first = app.open(&folder).expect("opened");
    app.close(&first).expect("closed");
    drop(app);

    let app = start(&database, 50_000);
    let again = app.open(&folder).expect("reopened");

    assert_eq!(again.id, first.id);
    assert_eq!(rows(&database, &first.id), vec![(1, 2_000, 51_000)]);
}

#[test]
fn recent_projects_survive_a_restart_most_recent_first_with_open_ones_flagged() {
    let scratch = scratch_dir();
    let database = open_migrated_database(&data_dir(&scratch));
    let app = start(&database, 1_000);
    let alpha = app.open(&scratch.folder("alpha")).expect("opened");
    app.open(&scratch.folder("beta")).expect("opened");
    let gamma = app.open(&scratch.folder("gamma")).expect("opened");
    app.close(&alpha).expect("closed");
    app.close(&gamma).expect("closed");
    drop(app);

    let app = start(&database, 9_000);

    assert_eq!(
        app.recent(),
        [
            ("gamma".to_owned(), false),
            ("beta".to_owned(), true),
            ("alpha".to_owned(), false),
        ]
    );
}

#[test]
fn a_database_newer_than_the_app_lists_its_projects_but_refuses_every_change() {
    let scratch = scratch_dir();
    let data = data_dir(&scratch);
    let database = open_migrated_database(&data);
    let app = start(&database, 1_000);
    let alpha = app.open(&scratch.folder("alpha")).expect("opened");
    drop(app);
    close_database(database);

    let database = reopen_newer_than_app(&data);
    let app = start(&database, 9_000);

    assert_eq!(app.open_names(), ["alpha"]);
    assert_eq!(app.close(&alpha), Err(ProjectError::StorageReadOnly));
    assert_eq!(
        app.open(&scratch.folder("beta")),
        Err(ProjectError::StorageReadOnly)
    );
    assert_eq!(app.open_names(), ["alpha"], "nothing changed in memory");
    assert_eq!(rows(&database, &alpha.id), vec![(1, 2_000, 2_000)]);
}

#[test]
fn a_failed_database_refuses_every_change() {
    let scratch = scratch_dir();
    let database = failed_database();
    let app = start(&database, 1_000);

    assert_eq!(
        app.open(&scratch.folder("alpha")),
        Err(ProjectError::StorageReadOnly)
    );
    assert!(app.open_names().is_empty());
    assert!(app.recent().is_empty());
}
