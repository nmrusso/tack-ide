use std::path::PathBuf;
use std::sync::Arc;

use providers::{
    ClaudePermissionModeView, LaunchOptions, LaunchOptionsView, ProviderKind, ProviderKindView,
};
use serde_json::json;
use sessions::{
    ChangeSessionStatusCommand, CloseSessionCommand, LaunchFailure, SessionError, SessionEvent,
    SessionName, SessionStatus, SessionStatusChanged, TerminalRef,
};
use uuid::Uuid;

use crate::fakes::{ROOT, create_command, fixture, output, status_json, terminal};

#[test]
fn a_claude_session_starts_in_the_project_root_with_its_session_id_and_name() {
    let mut fixture = fixture();

    let view = fixture
        .handlers
        .create_session
        .handle(
            create_command(
                fixture.project,
                ProviderKindView::Claude,
                Some(" Fix login "),
            ),
            output(),
        )
        .expect("created");

    let started = fixture.terminals.started();
    assert_eq!(started.len(), 1);
    let launch = &started[0];
    assert_eq!(launch.session_id.to_string(), view.id);
    assert_eq!(launch.provider, ProviderKind::Claude);
    assert_eq!(launch.cwd, PathBuf::from(ROOT));
    assert_eq!(launch.name.as_deref(), Some("Fix login"));
    assert_eq!((launch.cols, launch.rows), (80, 24));
    let provider_session_id = launch.provider_session_id.clone().expect("claude id");
    assert!(Uuid::parse_str(&provider_session_id).is_ok());

    assert_eq!(view.project_id, fixture.project.to_string());
    assert_eq!(view.provider, ProviderKindView::Claude);
    assert_eq!(view.name.as_deref(), Some("Fix login"));
    assert_eq!(view.cwd, ROOT);
    assert_eq!(view.provider_session_id, Some(provider_session_id));
    assert_eq!(status_json(&view), json!({ "state": "running" }));
    assert_eq!(view.terminal_id, Some(terminal(1)));
    assert_eq!(view.tab_order, 0);

    let events = fixture.drain();
    assert_eq!(events.len(), 2, "{events:?}");
    let SessionEvent::Created(created) = &events[0] else {
        panic!("first event: {events:?}");
    };
    assert_eq!(created.session.id.to_string(), view.id);
    assert_eq!(created.session.status, SessionStatus::Starting);
    assert_eq!(
        created.session.name.as_ref().map(SessionName::as_str),
        Some("Fix login")
    );
    assert_eq!(
        events[1],
        SessionEvent::StatusChanged(SessionStatusChanged {
            session_id: created.session.id,
            status: SessionStatus::Running,
            terminal: Some(TerminalRef::new(terminal(1))),
        })
    );
}

#[test]
fn a_codex_session_has_no_provider_session_id() {
    let fixture = fixture();

    let view = fixture
        .handlers
        .create_session
        .handle(
            create_command(fixture.project, ProviderKindView::Codex, None),
            output(),
        )
        .expect("created");

    assert_eq!(view.provider, ProviderKindView::Codex);
    assert_eq!(view.provider_session_id, None);
    assert_eq!(fixture.terminals.started()[0].provider_session_id, None);
}

#[test]
fn a_blank_name_gets_the_default_name() {
    let fixture = fixture();

    let view = fixture.create(Some("   "));

    assert_eq!(view.name.as_deref(), Some("Claude 1"));
    assert_eq!(
        fixture.terminals.started()[0].name.as_deref(),
        Some("Claude 1")
    );
}

#[test]
fn a_name_over_sixty_characters_is_rejected_before_anything_starts() {
    let mut fixture = fixture();
    let long = "a".repeat(61);

    let result = fixture.handlers.create_session.handle(
        create_command(fixture.project, ProviderKindView::Claude, Some(&long)),
        output(),
    );

    assert_eq!(result, Err(SessionError::NameTooLong { max: 60 }));
    assert!(fixture.terminals.started().is_empty());
    assert!(fixture.drain().is_empty());
}

#[test]
fn a_project_that_is_not_open_is_rejected() {
    let fixture = fixture();
    let unknown = projects::ProjectId::new();

    let result = fixture.handlers.create_session.handle(
        create_command(unknown, ProviderKindView::Claude, None),
        output(),
    );

    assert_eq!(
        result,
        Err(SessionError::ProjectNotOpen(unknown.to_string()))
    );
    assert!(fixture.open_ids().is_empty());
}

#[test]
fn a_malformed_project_id_is_invalid() {
    let fixture = fixture();
    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.project_id = "nope".to_owned();

    let result = fixture.handlers.create_session.handle(command, output());

    assert_eq!(result, Err(SessionError::InvalidId("nope".to_owned())));
}

#[test]
fn a_cli_that_cannot_start_leaves_the_session_failed_with_the_reason() {
    let mut fixture = fixture();
    *fixture.terminals.fail_next_start.lock().expect("lock") = Some(SessionError::launch_failed(
        LaunchFailure::ProviderNotInstalled {
            provider: ProviderKind::Claude,
        },
    ));

    let view = fixture.create(None);

    assert_eq!(
        status_json(&view),
        json!({ "state": "failed", "failure": { "kind": "providerNotInstalled", "provider": "claude" } })
    );
    assert_eq!(view.terminal_id, None);
    assert_eq!(fixture.open_ids(), vec![view.id]);
    let events = fixture.drain();
    assert!(matches!(
        events.last(),
        Some(SessionEvent::StatusChanged(SessionStatusChanged {
            status: SessionStatus::Failed { .. },
            ..
        }))
    ));
}

#[test]
fn another_failure_reason_becomes_a_spawn_failure() {
    let fixture = fixture();
    *fixture.terminals.fail_next_start.lock().expect("lock") = Some(SessionError::StopFailed(
        shared::FailureCause::new(std::io::Error::other("boom")),
    ));

    let view = fixture.create(None);

    assert_eq!(status_json(&view)["failure"]["kind"], json!("spawnFailed"));
}

#[test]
fn a_session_without_a_name_gets_the_next_free_default_name_of_its_provider() {
    let fixture = fixture();

    let first = fixture.create(None);
    let second = fixture.create(None);
    let codex = fixture.create_codex(None);
    let named = fixture.create(Some("Fix login"));
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: first.id.clone(),
        })
        .expect("closed");
    let third = fixture.create(None);

    assert_eq!(first.name.as_deref(), Some("Claude 1"));
    assert_eq!(second.name.as_deref(), Some("Claude 2"));
    assert_eq!(codex.name.as_deref(), Some("Codex 1"));
    assert_eq!(named.name.as_deref(), Some("Fix login"));
    assert_eq!(third.name.as_deref(), Some("Claude 1"), "freed when closed");
    assert_eq!(
        fixture.terminals.started()[0].name.as_deref(),
        Some("Claude 1"),
        "passed to the CLI"
    );
}

#[test]
fn launch_options_given_are_used_shown_and_remembered_for_the_next_session() {
    let fixture = fixture();
    let bypass = LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::BypassPermissions,
        model: Some("opus".to_owned()),
        effort: None,
        extra_args: vec!["--verbose".to_owned()],
    };
    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.launch_options = Some(bypass.clone());

    let view = fixture
        .handlers
        .create_session
        .handle(command, output())
        .expect("created");
    let next = fixture.create(None);

    assert_eq!(view.launch_options, bypass);
    assert!(view.dangerous);
    assert_eq!(next.launch_options, bypass, "the project's last options");
    assert_eq!(
        fixture.terminals.started()[0].options,
        LaunchOptions::try_from(bypass).expect("valid")
    );
    let codex = fixture.create_codex(None);
    assert!(!codex.dangerous, "another provider has its own");
}

#[test]
fn invalid_launch_options_or_another_providers_are_refused() {
    let fixture = fixture();
    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.launch_options = Some(LaunchOptionsView::Codex {
        sandbox: None,
        approval: None,
        model: None,
        bypass_approvals_and_sandbox: false,
        extra_args: Vec::new(),
    });

    let result = fixture.handlers.create_session.handle(command, output());

    assert!(matches!(result, Err(SessionError::InvalidLaunchOptions(_))));
    assert!(fixture.open_ids().is_empty());

    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.launch_options = Some(LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::Default,
        model: None,
        effort: None,
        extra_args: vec!["a\0b".to_owned()],
    });
    assert!(matches!(
        fixture.handlers.create_session.handle(command, output()),
        Err(SessionError::InvalidLaunchOptions(_))
    ));
}

#[test]
fn an_extra_argument_that_repeats_the_apps_own_flag_is_refused_with_its_own_error() {
    let fixture = fixture();
    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.launch_options = Some(LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::Default,
        model: None,
        effort: None,
        extra_args: vec!["--settings".to_owned(), "{}".to_owned()],
    });

    let result = fixture.handlers.create_session.handle(command, output());

    assert_eq!(
        result,
        Err(SessionError::ReservedLaunchArgument(
            "--settings".to_owned()
        ))
    );
    assert!(fixture.open_ids().is_empty());
    assert!(fixture.terminals.started().is_empty());
}

#[test]
fn a_dangerous_flag_among_the_extra_arguments_flags_the_session_dangerous() {
    let fixture = fixture();
    let mut command = create_command(fixture.project, ProviderKindView::Claude, None);
    command.launch_options = Some(LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::Default,
        model: None,
        effort: None,
        extra_args: vec!["--dangerously-skip-permissions".to_owned()],
    });

    let view = fixture
        .handlers
        .create_session
        .handle(command, output())
        .expect("created");

    assert!(view.dangerous);
}

#[test]
fn new_sessions_get_the_next_tab() {
    let fixture = fixture();

    let first = fixture.create(None);
    let second = fixture.create(None);

    assert_eq!((first.tab_order, second.tab_order), (0, 1));
    assert_eq!(fixture.open_ids(), vec![first.id, second.id]);
}

#[test]
fn an_exit_before_the_start_finishes_leaves_the_session_exited() {
    let fixture = fixture();
    let handlers = fixture.handlers.clone();
    *fixture.terminals.on_start.lock().expect("lock") = Some(Box::new(move |launch, terminal| {
        handlers
            .change_session_status
            .handle(ChangeSessionStatusCommand {
                session_id: launch.session_id,
                status: SessionStatus::Exited { code: 0 },
                terminal_id: Some(terminal.as_str().to_owned()),
            })
            .expect("reported");
    }));

    let view = fixture.create(None);

    assert_eq!(status_json(&view), json!({ "state": "exited", "code": 0 }));
    assert_eq!(view.terminal_id, None);
}

#[test]
fn a_session_closed_while_starting_gets_its_terminal_stopped() {
    let fixture = fixture();
    let handlers = Arc::clone(&fixture.handlers);
    *fixture.terminals.on_start.lock().expect("lock") = Some(Box::new(move |launch, _| {
        handlers
            .close_session
            .handle(CloseSessionCommand {
                session_id: launch.session_id.to_string(),
            })
            .expect("closed");
    }));

    fixture.create(None);

    assert_eq!(fixture.terminals.stopped_ids(), [terminal(1)]);
    assert!(fixture.open_ids().is_empty());
}
