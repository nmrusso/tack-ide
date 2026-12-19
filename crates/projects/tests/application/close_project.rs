use projects::{CloseProjectCommand, ListOpenProjectsQuery, ProjectError, ProjectId};
use test_support::drain;

use crate::fakes::{fixture, open};

fn close(project_id: &str) -> CloseProjectCommand {
    CloseProjectCommand {
        project_id: project_id.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_removes_it_from_the_open_projects_and_publishes_project_closed() {
    let mut fixture = fixture();
    fixture.inspector.directory("/work/app", "/work/app");
    let view = fixture
        .handlers
        .open_project
        .handle(open("/work/app"))
        .expect("opened");

    fixture
        .handlers
        .close_project
        .handle(close(&view.id))
        .expect("closed");

    assert!(
        fixture
            .handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .is_empty()
    );
    let events = drain(&mut fixture.closed);
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].project_id,
        ProjectId::parse(&view.id).expect("a project id")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_a_closed_project_does_nothing() {
    let mut fixture = fixture();
    fixture.inspector.directory("/work/app", "/work/app");
    let view = fixture
        .handlers
        .open_project
        .handle(open("/work/app"))
        .expect("opened");
    fixture
        .handlers
        .close_project
        .handle(close(&view.id))
        .expect("closed");

    fixture
        .handlers
        .close_project
        .handle(close(&view.id))
        .expect("no-op");

    assert_eq!(drain(&mut fixture.closed).len(), 1);
}

#[test]
fn an_unknown_project_is_not_found() {
    let fixture = fixture();
    let unknown = ProjectId::new().to_string();

    assert_eq!(
        fixture.handlers.close_project.handle(close(&unknown)),
        Err(ProjectError::ProjectNotFound(unknown))
    );
}

#[test]
fn a_malformed_id_is_rejected() {
    let fixture = fixture();

    assert_eq!(
        fixture.handlers.close_project.handle(close("not-an-id")),
        Err(ProjectError::InvalidId("not-an-id".to_owned()))
    );
}
