use std::time::Duration;

use projects::{CloseProjectCommand, ListOpenProjectsQuery};

use crate::fakes::{fixture, open};

#[test]
fn nothing_is_open_at_start() {
    let fixture = fixture();

    assert!(
        fixture
            .handlers
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .is_empty()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_open_projects_in_the_order_they_were_opened() {
    let fixture = fixture();
    for name in ["zeta", "alpha", "mid"] {
        let path = format!("/work/{name}");
        fixture.inspector.directory(&path, &path);
    }
    let mut opened = Vec::new();
    for name in ["zeta", "alpha", "mid"] {
        opened.push(
            fixture
                .handlers
                .open_project
                .handle(open(&format!("/work/{name}")))
                .expect("opened"),
        );
        fixture.clock.advance(Duration::from_secs(1));
    }
    fixture
        .handlers
        .close_project
        .handle(CloseProjectCommand {
            project_id: opened[1].id.clone(),
        })
        .expect("closed");

    let names: Vec<String> = fixture
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {})
        .into_iter()
        .map(|view| view.name)
        .collect();

    assert_eq!(names, ["zeta", "mid"]);
}
