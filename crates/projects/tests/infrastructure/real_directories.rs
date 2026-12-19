use std::fs;
use std::path::Path;
use std::sync::Arc;

use projects::wiring::ProjectHandlers;
use projects::{ListOpenProjectsQuery, OpenProjectCommand, ProjectError};
use shared::SystemClock;
use test_support::{ScratchDir, open_migrated_database, scratch_dir};

use crate::support::data_dir;

/// The module as the app builds it, on a database in `scratch` (it is loaded once: the
/// database can close right away).
fn handlers_in(scratch: &ScratchDir) -> ProjectHandlers {
    let database = open_migrated_database(&data_dir(scratch));
    ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock))
}

fn open(path: &Path) -> OpenProjectCommand {
    OpenProjectCommand {
        path: path.display().to_string(),
    }
}

#[test]
fn opens_a_real_directory_at_its_canonical_root() {
    let scratch = scratch_dir();
    let app = scratch.path().join("my-app");
    fs::create_dir(&app).expect("project dir");
    let handlers = handlers_in(&scratch);

    let view = handlers.open_project.handle(open(&app)).expect("opened");

    let canonical = dunce::canonicalize(&app).expect("canonical");
    assert_eq!(view.root, canonical.display().to_string());
    assert_eq!(view.name, "my-app");
}

#[test]
fn a_dotted_path_and_a_symlink_open_the_same_project() {
    let scratch = scratch_dir();
    let app = scratch.path().join("my-app");
    fs::create_dir_all(app.join("src")).expect("project dir");
    let link = scratch.path().join("link-to-app");
    test_support::unix::symlink(&app, &link).expect("symlink");
    let handlers = handlers_in(&scratch);

    let direct = handlers.open_project.handle(open(&app)).expect("opened");
    let dotted = handlers
        .open_project
        .handle(open(&app.join("src/..")))
        .expect("opened via ..");
    let linked = handlers
        .open_project
        .handle(open(&link))
        .expect("opened via symlink");

    assert_eq!(dotted, direct);
    assert_eq!(linked, direct);
    assert_eq!(
        handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .len(),
        1
    );
}

#[test]
fn a_regular_file_is_rejected() {
    let scratch = scratch_dir();
    let file = scratch.path().join("notes.txt");
    fs::write(&file, "not a project").expect("file");

    let result = handlers_in(&scratch).open_project.handle(open(&file));

    assert_eq!(
        result,
        Err(ProjectError::NotADirectory(file.display().to_string()))
    );
}

#[test]
fn a_missing_path_is_rejected() {
    let scratch = scratch_dir();
    let missing = scratch.path().join("gone");

    let result = handlers_in(&scratch).open_project.handle(open(&missing));

    assert_eq!(
        result,
        Err(ProjectError::PathNotFound(missing.display().to_string()))
    );
}
