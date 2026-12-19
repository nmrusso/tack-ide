use std::time::Duration;

use projects::{CloseProjectCommand, ListRecentProjectsQuery, ProjectView, RecentProjectView};

use crate::fakes::{Fixture, fixture, open};

/// Opens `/work/<name>` one second after the previous open.
fn open_named(fixture: &Fixture, name: &str) -> ProjectView {
    let path = format!("/work/{name}");
    fixture.inspector.directory(&path, &path);
    fixture.clock.advance(Duration::from_secs(1));
    fixture
        .handlers
        .open_project
        .handle(open(&path))
        .expect("opened")
}

fn close(fixture: &Fixture, project: &ProjectView) {
    fixture
        .handlers
        .close_project
        .handle(CloseProjectCommand {
            project_id: project.id.clone(),
        })
        .expect("closed");
}

fn recents(fixture: &Fixture) -> Vec<RecentProjectView> {
    fixture
        .handlers
        .list_recent_projects
        .handle(ListRecentProjectsQuery {})
}

fn names(recent: &[RecentProjectView]) -> Vec<&str> {
    recent.iter().map(|project| project.name.as_str()).collect()
}

#[test]
fn nothing_is_recent_at_first() {
    assert!(recents(&fixture()).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_most_recently_opened_comes_first_open_or_closed_and_flagged() {
    let fixture = fixture();
    let alpha = open_named(&fixture, "alpha");
    open_named(&fixture, "beta");
    close(&fixture, &alpha);
    open_named(&fixture, "gamma");

    let recent = recents(&fixture);

    assert_eq!(names(&recent), ["gamma", "beta", "alpha"]);
    let open: Vec<bool> = recent.iter().map(|project| project.is_open).collect();
    assert_eq!(open, [true, true, false]);
    assert_eq!(recent[2].id, alpha.id);
    assert_eq!(recent[2].root, "/work/alpha");
    assert!(recent[0].last_opened_at > recent[1].last_opened_at);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reopening_a_project_moves_it_to_the_top() {
    let fixture = fixture();
    let alpha = open_named(&fixture, "alpha");
    open_named(&fixture, "beta");
    close(&fixture, &alpha);

    open_named(&fixture, "alpha");

    assert_eq!(names(&recents(&fixture)), ["alpha", "beta"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn only_the_ten_most_recent_are_listed() {
    let fixture = fixture();
    for n in 0..12 {
        let project = open_named(&fixture, &format!("p{n:02}"));
        close(&fixture, &project);
    }

    let recent = recents(&fixture);

    assert_eq!(recent.len(), ListRecentProjectsQuery::LIMIT);
    assert_eq!(recent.first().map(|p| p.name.as_str()), Some("p11"));
    assert_eq!(recent.last().map(|p| p.name.as_str()), Some("p02"));
}
