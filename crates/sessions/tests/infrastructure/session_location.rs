use std::sync::Arc;

use providers::ProviderKindView;
use sessions::{CreateSessionCommand, SessionLocationQuery};
use test_support::git;

use crate::support::{App, CollectedOutput};

fn location(app: &App, session_id: &str) -> serde_json::Value {
    let view = app
        .sessions
        .session_location
        .handle(SessionLocationQuery {
            session_id: session_id.to_owned(),
        })
        .expect("located");
    serde_json::to_value(view).expect("json")
}

fn create(app: &App) -> String {
    app.sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider: ProviderKindView::Claude,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            Arc::new(CollectedOutput::default()),
        )
        .expect("created")
        .id
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn a_session_in_a_git_repository_is_located_on_its_branch() {
    let app = App::start();
    git(app.root.path(), &["init", "-q", "-b", "feature-x"]);
    let id = create(&app);

    let location = location(&app, &id);
    assert_eq!(
        (&location["cwd"], &location["branch"], &location["source"]),
        (
            &serde_json::json!(app.root.path().display().to_string()),
            &serde_json::json!("feature-x"),
            &serde_json::json!({ "kind": "launched" }),
        )
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn a_session_outside_git_has_no_branch() {
    let app = App::start();
    let id = create(&app);

    assert_eq!(location(&app, &id)["branch"], serde_json::Value::Null);
}
