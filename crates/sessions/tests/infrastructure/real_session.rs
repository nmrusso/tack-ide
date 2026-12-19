use std::sync::Arc;

use projects::CloseProjectCommand;
use providers::{ClaudePermissionModeView, LaunchOptionsView, ProviderKindView};
use sessions::{
    CreateSessionCommand, ListRestorableSessionsQuery, RestoreSessionCommand, SessionEvent,
    SessionStatus,
};
use test_support::{TIMEOUT, eventually};

use crate::support::{App, CollectedOutput, is_gone};

fn create(
    app: &App,
    provider: ProviderKindView,
    name: Option<&str>,
) -> (sessions::SessionView, Arc<CollectedOutput>) {
    let output = Arc::new(CollectedOutput::default());
    let view = app
        .sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider,
                name: name.map(str::to_owned),
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            output.clone(),
        )
        .expect("created");
    (view, output)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn a_claude_session_runs_its_cli_in_the_project_root_with_the_planned_args_and_exits() {
    let mut app = App::start();

    let (view, output) = create(&app, ProviderKindView::Claude, Some("Fix login"));

    let provider_session_id = view.provider_session_id.clone().expect("claude id");
    assert_eq!(
        std::fs::canonicalize(output.wait_for_line_starting("cwd=")).ok(),
        Some(app.root.path().to_path_buf())
    );
    assert_eq!(
        output.wait_for_line_starting("args="),
        format!("--session-id {provider_session_id} --name Fix login")
    );
    assert_eq!(output.wait_for_line_starting("tack="), view.id);

    let code = app.wait_for_event(|event| match event {
        SessionEvent::StatusChanged(changed) if changed.session_id.to_string() == view.id => {
            match changed.status {
                SessionStatus::Exited { code } => Some(code),
                _ => None,
            }
        }
        _ => None,
    });
    assert_eq!(code, 7);
    assert!(app.bin.path().is_dir());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn closing_the_project_suspends_its_session_for_restore_and_kills_its_cli() {
    let app = App::start();
    let (view, output) = create(&app, ProviderKindView::Codex, None);
    let started = output.wait_for_line_starting("pid=");
    let (pid, args) = started.split_once(" args=").expect("pid and args");
    let pid: u32 = pid.parse().expect("pid");
    assert_eq!(args, "", "codex runs plain");

    app.projects
        .close_project
        .handle(CloseProjectCommand {
            project_id: app.project_id.clone(),
        })
        .expect("project closed");

    assert!(
        eventually(TIMEOUT, || app
            .sessions
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
            .iter()
            .any(|session| session.id == view.id)),
        "the session is not offered for restore"
    );
    assert!(
        eventually(TIMEOUT, || is_gone(pid)),
        "the CLI {pid} is still running"
    );
}

#[test]
fn a_provider_missing_from_the_search_path_leaves_the_session_failed() {
    let app = App::start();
    std::fs::remove_file(
        app.bin
            .path()
            .join(test_support::program_file_name("claude")),
    )
    .expect("claude removed");

    let (view, _) = create(&app, ProviderKindView::Claude, None);

    assert_eq!(
        serde_json::to_value(&view.status).expect("json"),
        serde_json::json!({ "state": "failed",
                            "failure": { "kind": "providerNotInstalled", "provider": "claude" } })
    );
}

#[test]
fn a_project_folder_gone_leaves_the_session_failed_with_the_missing_folder() {
    let app = App::start();
    std::fs::remove_dir_all(app.root.path()).expect("folder removed");

    let (view, _) = create(&app, ProviderKindView::Claude, None);

    assert_eq!(
        serde_json::to_value(&view.status).expect("json"),
        serde_json::json!({ "state": "failed", "failure": {
            "kind": "cwdMissing", "path": app.root.path().display().to_string() } })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn launch_options_reach_the_cli_after_its_flags_and_again_when_it_resumes() {
    let mut app = App::start();
    let output = Arc::new(CollectedOutput::default());
    let view = app
        .sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider: ProviderKindView::Claude,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: Some(LaunchOptionsView::Claude {
                    permission_mode: ClaudePermissionModeView::AcceptEdits,
                    model: Some("opus".to_owned()),
                    effort: None,
                    extra_args: vec!["--add-dir".to_owned(), "/tmp/a b".to_owned()],
                }),
            },
            output.clone(),
        )
        .expect("created");
    let provider_session_id = view.provider_session_id.clone().expect("claude id");
    assert_eq!(
        output.wait_for_line_starting("args="),
        format!(
            "--session-id {provider_session_id} --name Claude 1 --permission-mode acceptEdits \
             --model opus --add-dir /tmp/a b"
        )
    );
    app.wait_for_event(|event| match event {
        SessionEvent::StatusChanged(changed)
            if changed.session_id.to_string() == view.id
                && matches!(changed.status, SessionStatus::Exited { .. }) =>
        {
            Some(())
        }
        _ => None,
    });

    let app = app.restart();
    let (_, output) = restore(&app, &view.id);

    assert_eq!(
        output.wait_for_line_starting("args="),
        format!(
            "--resume {provider_session_id} --name Claude 1 --permission-mode acceptEdits \
             --model opus --add-dir /tmp/a b"
        )
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn the_sessions_terminal_id_addresses_its_pty_for_input_and_resize() {
    let app = App::start();
    let (view, output) = create(&app, ProviderKindView::Codex, None);
    output.wait_for_line_starting("pid=");
    let terminal_id = view.terminal_id.expect("a running session has a terminal");

    let written = app
        .terminals
        .write_terminal
        .handle(terminals::WriteTerminalCommand {
            terminal_id: terminal_id.clone(),
            data: "typed\r".to_owned(),
        });
    let resized = app
        .terminals
        .resize_terminal
        .handle(terminals::ResizeTerminalCommand {
            terminal_id,
            cols: 100,
            rows: 30,
        });

    assert_eq!(written, Ok(()));
    assert_eq!(resized, Ok(()));
    output.wait_for_line_starting("typed");
}

fn restore(app: &App, session_id: &str) -> (sessions::SessionView, Arc<CollectedOutput>) {
    let output = Arc::new(CollectedOutput::default());
    let view = app
        .sessions
        .restore_session
        .handle(
            RestoreSessionCommand {
                session_id: session_id.to_owned(),
                cols: 80,
                rows: 24,
            },
            output.clone(),
        )
        .expect("restored");
    (view, output)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn after_a_restart_a_claude_session_resumes_its_conversation_with_its_name() {
    let mut app = App::start();
    let (view, _) = create(&app, ProviderKindView::Claude, Some("Fix login"));
    app.wait_for_event(|event| match event {
        SessionEvent::StatusChanged(changed)
            if changed.session_id.to_string() == view.id
                && matches!(changed.status, SessionStatus::Exited { .. }) =>
        {
            Some(())
        }
        _ => None,
    });

    let app = app.restart();
    let offered = app
        .sessions
        .list_restorable_sessions
        .handle(ListRestorableSessionsQuery {});
    assert_eq!(offered.len(), 1);
    assert!(offered[0].restorable);
    let (restored, output) = restore(&app, &view.id);

    let provider_session_id = view.provider_session_id.clone().expect("claude id");
    assert_eq!(restored.provider_session_id, view.provider_session_id);
    assert_eq!(
        std::fs::canonicalize(output.wait_for_line_starting("cwd=")).ok(),
        Some(app.root.path().to_path_buf())
    );
    assert_eq!(
        output.wait_for_line_starting("args="),
        format!("--resume {provider_session_id} --name Fix login")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: it waits for a PTY process to end, which hung on the Windows runner"
)]
fn a_codex_session_gets_the_id_of_its_rollout_file_and_resumes_it_after_a_restart() {
    let mut app = App::start();
    let (view, output) = create(&app, ProviderKindView::Codex, None);
    output.wait_for_line_starting("pid=");

    let bound = app.wait_for_event(|event| match event {
        SessionEvent::ProviderSessionBound(bound) if bound.session_id.to_string() == view.id => {
            Some(bound.provider_session_id.as_str().to_owned())
        }
        _ => None,
    });
    assert!(bound.starts_with("0199a213-81c0-7800-8aa1-"), "{bound}");

    let app = app.restart();
    let offered = app
        .sessions
        .list_restorable_sessions
        .handle(ListRestorableSessionsQuery {});
    assert_eq!(offered.len(), 1);
    assert!(offered[0].restorable, "{:?}", offered[0]);
    let (restored, output) = restore(&app, &view.id);

    assert_eq!(
        restored.provider_session_id.as_deref(),
        Some(bound.as_str())
    );
    let started = output.wait_for_line_starting("pid=");
    let (_, args) = started.split_once(" args=").expect("pid and args");
    assert_eq!(args, format!("resume {bound}"));
}
