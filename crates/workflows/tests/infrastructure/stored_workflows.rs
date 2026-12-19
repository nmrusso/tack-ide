//! The workflows set in the app, in SQLite (`workflow_profiles`), per project of the Project
//! module (real database, real folders and `git`).

use std::fs;
use std::path::Path;
use std::sync::Arc;
use test_support::unix::symlink;

use projects::wiring::ProjectHandlers;
use projects::{ListProjectWorktreesQuery, OpenProjectCommand};
use shared::SystemClock;
use sqlx::Row;
use storage::{Database, block_on_storage};
use workflows::wiring::WorkflowHandlers;
use workflows::{
    ExportWorkflowToRepoCommand, GetWorkflowSetupQuery, ResolveSessionWorkflowQuery,
    SaveWorkflowProfileCommand, SetWorkflowOffCommand, WorkflowError, WorkflowPresetView,
    WorkflowSourceView,
};

use test_support::{
    close_database, git, open_migrated_database, reopen_newer_than_app, scratch_dir,
};

use crate::support::repo;

struct App {
    projects: ProjectHandlers,
    workflows: WorkflowHandlers,
}

/// The two modules as the app builds them on `database`.
fn start(database: &Database) -> App {
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let workflows = WorkflowHandlers::new(
        database.pool().clone(),
        projects.clone(),
        files::wiring::entry_watcher(),
    );
    App {
        projects,
        workflows,
    }
}

impl App {
    fn open(&self, folder: &Path) -> String {
        self.projects
            .open_project
            .handle(OpenProjectCommand {
                path: folder.display().to_string(),
            })
            .expect("opened")
            .id
    }

    fn save(&self, project_id: &str, preset: WorkflowPresetView) -> Result<(), WorkflowError> {
        self.workflows
            .save_workflow_profile
            .handle(SaveWorkflowProfileCommand {
                project_id: project_id.to_owned(),
                preset: Some(preset),
                profile: None,
            })
            .map(|_| ())
    }

    fn source_at(&self, root: &Path) -> Option<WorkflowSourceView> {
        self.workflows
            .resolve_session_workflow
            .handle(ResolveSessionWorkflowQuery {
                root: root.display().to_string(),
                branch: Some("main".to_owned()),
                session_name: None,
                feature: None,
                ticket: None,
            })
            .expect("resolved")
            .source
    }
}

fn stored(database: &Database, project_id: &str) -> Option<(String, Option<String>)> {
    block_on_storage({
        let pool = database.pool().clone();
        let project_id = project_id.to_owned();
        async move {
            sqlx::query("SELECT mode, preset FROM workflow_profiles WHERE project_id = ?")
                .bind(project_id)
                .fetch_optional(&pool)
                .await
        }
    })
    .expect("row")
    .map(|row| (row.get(0), row.get(1)))
}

#[test]
fn a_saved_workflow_is_stored_per_project_and_survives_a_restart() {
    let data = scratch_dir();
    let project = repo(&[]);
    let database = open_migrated_database(data.path());
    let app = start(&database);
    let id = app.open(project.path());

    app.save(&id, WorkflowPresetView::SpecKit).expect("saved");
    assert_eq!(
        stored(&database, &id),
        Some(("preset".to_owned(), Some("specKit".to_owned())))
    );
    assert!(
        !project.path().join(".tack").exists(),
        "nothing written to the repository"
    );
    close_database(database);

    let database = open_migrated_database(data.path());
    let app = start(&database);
    let setup = app
        .workflows
        .get_workflow_setup
        .handle(GetWorkflowSetupQuery {
            project_id: id.clone(),
        })
        .expect("setup");
    assert_eq!(setup.source, WorkflowSourceView::App);
    assert_eq!(setup.preset, Some(WorkflowPresetView::SpecKit));
    assert_eq!(app.source_at(project.path()), Some(WorkflowSourceView::App));

    app.workflows
        .set_workflow_off
        .handle(SetWorkflowOffCommand {
            project_id: id.clone(),
            off: true,
        })
        .expect("off");
    assert_eq!(stored(&database, &id), Some(("off".to_owned(), None)));
    app.workflows
        .set_workflow_off
        .handle(SetWorkflowOffCommand {
            project_id: id.clone(),
            off: false,
        })
        .expect("forgotten");
    assert_eq!(stored(&database, &id), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_of_the_project_uses_its_workflow() {
    let data = scratch_dir();
    let project = repo(&[]);
    let elsewhere = scratch_dir();
    let worktree = elsewhere.path().join("feature-x");
    git(
        project.path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature-x",
            &worktree.display().to_string(),
        ],
    );
    let database = open_migrated_database(data.path());
    let app = start(&database);
    let id = app.open(project.path());
    app.projects
        .list_project_worktrees
        .handle(ListProjectWorktreesQuery {
            project_id: id.clone(),
        })
        .expect("worktrees listed");
    app.save(&id, WorkflowPresetView::Kiro).expect("saved");

    assert_eq!(app.source_at(&worktree), Some(WorkflowSourceView::App));
    assert_eq!(
        app.source_at(elsewhere.path()),
        Some(WorkflowSourceView::None),
        "not the project's"
    );
}

#[test]
fn a_workflow_is_not_exported_through_a_folder_that_links_out_of_the_root() {
    let data = scratch_dir();
    let outside = scratch_dir();
    let project = repo(&[]);
    symlink(outside.path(), project.path().join(".tack")).expect("link");
    let database = open_migrated_database(data.path());
    let app = start(&database);
    let project_id = app.open(project.path());
    app.save(&project_id, WorkflowPresetView::Sdd)
        .expect("saved");

    let exported = app
        .workflows
        .export_workflow_to_repo
        .handle(ExportWorkflowToRepoCommand { project_id });

    assert!(
        matches!(exported, Err(WorkflowError::PathOutsideRoot(_))),
        "{exported:?}"
    );
    assert_eq!(fs::read_dir(outside.path()).expect("outside").count(), 0);
}

#[test]
fn a_read_only_database_refuses_to_save() {
    let data = scratch_dir();
    let project = repo(&[]);
    let database = open_migrated_database(data.path());
    let id = start(&database).open(project.path());
    close_database(database);
    let database = reopen_newer_than_app(data.path());

    let app = start(&database);
    assert!(matches!(
        app.save(&id, WorkflowPresetView::Sdd),
        Err(WorkflowError::StorageReadOnly)
    ));
}
