use sessions::{CloseSessionCommand, ListSessionProcessesQuery, SessionProcessView};

use crate::fakes::{fixture, terminal};

fn listed(fixture: &crate::fakes::Fixture) -> Vec<SessionProcessView> {
    fixture
        .handlers
        .list_session_processes
        .handle(ListSessionProcessesQuery {})
}

#[test]
fn each_open_session_with_its_project_and_the_pid_of_its_cli() {
    let fixture = fixture();
    let first = fixture.create(Some("api"));
    let second = fixture.create_codex(None);
    fixture.terminals.run_as(&terminal(1), 4100);
    fixture.terminals.run_as(&terminal(2), 4200);

    assert_eq!(
        listed(&fixture),
        vec![
            SessionProcessView {
                session_id: first.id,
                name: "api".to_owned(),
                provider: "claude".to_owned(),
                project_id: fixture.project.to_string(),
                project_name: Some("app".to_owned()),
                terminal_id: Some(terminal(1)),
                pid: Some(4100),
            },
            SessionProcessView {
                session_id: second.id,
                name: second.name.expect("default name"),
                provider: "codex".to_owned(),
                project_id: fixture.project.to_string(),
                project_name: Some("app".to_owned()),
                terminal_id: Some(terminal(2)),
                pid: Some(4200),
            },
        ]
    );
}

#[test]
fn a_session_whose_process_is_unknown_has_no_pid() {
    let fixture = fixture();
    fixture.create(Some("api"));

    let sessions = listed(&fixture);

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].terminal_id, Some(terminal(1)));
    assert_eq!(sessions[0].pid, None);
}

#[test]
fn closed_sessions_are_left_out() {
    let fixture = fixture();
    let first = fixture.create(Some("one"));
    fixture.create(Some("two"));
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: first.id,
        })
        .expect("closed");

    let names: Vec<String> = listed(&fixture)
        .into_iter()
        .map(|session| session.name)
        .collect();

    assert_eq!(names, vec!["two".to_owned()]);
}

#[test]
fn a_project_it_does_not_know_has_no_name() {
    let fixture = fixture();
    fixture.create(Some("api"));
    fixture.projects.forget(fixture.project);

    assert_eq!(listed(&fixture)[0].project_name, None);
}
