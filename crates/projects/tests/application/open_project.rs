use projects::{ListOpenProjectsQuery, ProjectError, ProjectId};
use test_support::drain;

use crate::fakes::{fixture, open};
use test_support::{abs, abs_path};

#[test]
fn opens_a_directory_as_a_project_named_after_its_folder() {
    let mut fixture = fixture();
    fixture.inspector.directory(
        &abs("/home/someone/code/app"),
        &abs("/home/someone/code/app"),
    );

    let view = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("opened");

    assert_eq!(view.name, "app");
    assert_eq!(view.root, abs("/home/someone/code/app"));
    let id = ProjectId::parse(&view.id).expect("a project id");
    let events = drain(&mut fixture.opened);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].project_id, id);
    assert_eq!(
        events[0].root.as_path(),
        &abs_path("/home/someone/code/app")
    );
    assert_eq!(events[0].name, "app");
}

#[test]
fn the_root_is_the_canonical_path() {
    let fixture = fixture();
    fixture
        .inspector
        .directory(&abs("/home/someone/link/"), &abs("/home/someone/code/app"));

    let view = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/link/")))
        .expect("opened");

    assert_eq!(view.root, abs("/home/someone/code/app"));
    assert_eq!(view.name, "app");
}

#[test]
fn opening_the_same_root_twice_returns_the_existing_project() {
    let mut fixture = fixture();
    fixture.inspector.directory(
        &abs("/home/someone/code/app"),
        &abs("/home/someone/code/app"),
    );
    fixture
        .inspector
        .directory(&abs("/home/someone/link"), &abs("/home/someone/code/app"));

    let first = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("opened");
    let second = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/link")))
        .expect("opened again");

    assert_eq!(first, second);
    let listed = fixture
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {});
    assert_eq!(listed, vec![first]);
    assert_eq!(drain(&mut fixture.opened).len(), 1);
}

#[test]
fn reopening_a_closed_project_keeps_its_id() {
    let mut fixture = fixture();
    fixture.inspector.directory(
        &abs("/home/someone/code/app"),
        &abs("/home/someone/code/app"),
    );
    let first = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("opened");
    fixture
        .handlers
        .close_project
        .handle(projects::CloseProjectCommand {
            project_id: first.id.clone(),
        })
        .expect("closed");

    let again = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("reopened");

    assert_eq!(again.id, first.id);
    assert_eq!(
        fixture
            .handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {}),
        vec![again]
    );
    assert_eq!(drain(&mut fixture.opened).len(), 2);
}

#[test]
fn the_filesystem_root_is_named_after_its_path() {
    let fixture = fixture();
    fixture.inspector.directory(&abs("/"), &abs("/"));

    let view = fixture
        .handlers
        .open_project
        .handle(open(&abs("/")))
        .expect("opened");

    assert_eq!(view.name, abs("/"));
}

#[test]
fn a_file_is_rejected() {
    let mut fixture = fixture();
    fixture.inspector.file(&abs("/home/someone/notes.txt"));

    let result = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/notes.txt")));

    assert_eq!(
        result,
        Err(ProjectError::NotADirectory(abs("/home/someone/notes.txt")))
    );
    assert!(
        fixture
            .handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .is_empty()
    );
    assert!(drain(&mut fixture.opened).is_empty());
}

#[test]
fn a_missing_path_is_rejected() {
    let fixture = fixture();

    let result = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/gone")));

    assert_eq!(
        result,
        Err(ProjectError::PathNotFound(abs("/home/someone/gone")))
    );
}

#[test]
fn a_relative_or_empty_path_is_rejected_without_touching_the_filesystem() {
    let fixture = fixture();

    assert_eq!(
        fixture.handlers.open_project.handle(open("code/app")),
        Err(ProjectError::RelativePath("code/app".to_owned()))
    );
    assert_eq!(
        fixture.handlers.open_project.handle(open("  ")),
        Err(ProjectError::RelativePath("  ".to_owned()))
    );
    assert_eq!(fixture.inspector.calls(), 0);
}

/// Settings → General's default worktree mode, as a fake.
struct DefaultMode(projects::WorktreeMode);

impl projects::NewProjectDefaults for DefaultMode {
    fn worktree_mode(&self) -> projects::WorktreeMode {
        self.0
    }
}

#[test]
fn a_new_project_takes_the_default_worktree_mode_of_settings() {
    let mut fixture = fixture();
    fixture.handlers = fixture
        .handlers
        .clone()
        .with_new_project_defaults(std::sync::Arc::new(DefaultMode(
            projects::WorktreeMode::Ask,
        )));
    fixture.inspector.directory(
        &abs("/home/someone/code/app"),
        &abs("/home/someone/code/app"),
    );

    let view = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("opened");

    assert_eq!(view.worktree_mode, projects::WorktreeModeView::Ask);
}

#[test]
fn a_known_project_keeps_its_own_worktree_mode_when_reopened() {
    let mut fixture = fixture();
    fixture.inspector.directory(
        &abs("/home/someone/code/app"),
        &abs("/home/someone/code/app"),
    );
    let first = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("opened");
    fixture
        .handlers
        .close_project
        .handle(projects::CloseProjectCommand {
            project_id: first.id.clone(),
        })
        .expect("closed");
    fixture.handlers = fixture
        .handlers
        .clone()
        .with_new_project_defaults(std::sync::Arc::new(DefaultMode(
            projects::WorktreeMode::Create,
        )));

    let reopened = fixture
        .handlers
        .open_project
        .handle(open(&abs("/home/someone/code/app")))
        .expect("reopened");

    assert_eq!(reopened.id, first.id);
    assert_eq!(reopened.worktree_mode, projects::WorktreeModeView::Off);
}
