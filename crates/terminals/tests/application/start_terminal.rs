use std::path::Path;
use std::sync::Arc;

use terminals::{
    SpawnTerminalCommand, StartTerminalCommand, TerminalError, TerminalExited, TerminalLaunch,
};

use crate::fakes::{
    ChosenShell, SESSION_ID, fixture, fixture_with_shell, output, session_id, start_command,
};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn spawns_the_default_shell_for_the_session_in_its_cwd() {
    let fixture = fixture();

    let view = fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect("spawned");

    let spawned = fixture.host.spawned_terminals();
    assert_eq!(spawned.len(), 1);
    let terminal = &spawned[0];
    assert_eq!(view.id, terminal.id().to_string());
    assert_eq!(terminal.session_id().to_string(), SESSION_ID);
    assert_eq!(terminal.cwd().as_path(), Path::new("/tmp"));
    assert_eq!(terminal.launch(), &TerminalLaunch::DefaultShell);
    assert_eq!((terminal.size().cols(), terminal.size().rows()), (80, 24));
    assert!(terminal.is_running());

    assert_eq!(view.session_id, SESSION_ID);
    assert_eq!(view.cwd, "/tmp");
    assert_eq!((view.cols, view.rows), (80, 24));
    assert_eq!(
        serde_json::to_value(view.status).expect("json"),
        serde_json::json!({ "state": "running" })
    );
}

#[test]
fn rejects_an_invalid_size_without_spawning() {
    let fixture = fixture();
    let command = StartTerminalCommand {
        cols: 0,
        ..start_command()
    };

    let result = fixture.handlers.start_terminal.handle(command, output());

    assert!(matches!(
        result,
        Err(TerminalError::InvalidSize { cols: 0, .. })
    ));
    assert!(fixture.host.spawned_terminals().is_empty());
}

#[test]
fn rejects_a_relative_cwd() {
    let fixture = fixture();
    let command = StartTerminalCommand {
        cwd: "relative/dir".to_owned(),
        ..start_command()
    };

    let result = fixture.handlers.start_terminal.handle(command, output());

    assert_eq!(
        result,
        Err(TerminalError::RelativeWorkingDirectory(
            "relative/dir".to_owned()
        ))
    );
}

/// What the UI sends (`spawn_terminal`): the session id as text, no launch.
fn ui_command(session_id: &str) -> SpawnTerminalCommand {
    SpawnTerminalCommand {
        session_id: session_id.to_owned(),
        cwd: "/tmp".to_owned(),
        cols: 80,
        rows: 24,
    }
}

#[test]
fn the_ui_form_starts_the_default_shell_for_the_same_session() {
    let command = StartTerminalCommand::try_from(ui_command(SESSION_ID)).expect("valid");

    assert_eq!(command, start_command());
}

#[test]
fn the_ui_form_refuses_a_session_id_that_is_not_a_uuid() {
    let refused = StartTerminalCommand::try_from(ui_command("nope"));

    assert_eq!(refused, Err(TerminalError::InvalidId("nope".to_owned())));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_failed_spawn_is_reported() {
    let fixture = fixture();
    *fixture.host.fail_spawn.lock().expect("lock") =
        Some(TerminalError::pty(std::io::Error::other("boom")));

    let result = fixture
        .handlers
        .start_terminal
        .handle(start_command(), output());

    assert_eq!(
        result,
        Err(TerminalError::pty(std::io::Error::other("boom")))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_process_exit_publishes_terminal_exited_once() {
    let mut fixture = fixture();
    fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect("spawned");
    let terminal = fixture.host.spawned_terminals().remove(0);

    fixture.host.exit(0, 7);
    fixture.host.exit(0, 9);

    assert_eq!(
        fixture.exits.try_recv().expect("open bus"),
        Some(TerminalExited {
            terminal_id: terminal.id(),
            session_id: session_id(),
            exit_code: 7,
        })
    );
    assert_eq!(fixture.exits.try_recv().expect("open bus"), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn spawns_the_program_of_the_launch_with_its_args_and_env() {
    let fixture = fixture();
    let launch = TerminalLaunch::Program {
        program: "/usr/bin/claude".to_owned(),
        args: vec!["--session-id".to_owned(), SESSION_ID.to_owned()],
        env: vec![("HOOK".to_owned(), "1".to_owned())],
    };
    let command = StartTerminalCommand {
        launch: launch.clone(),
        ..start_command()
    };

    fixture
        .handlers
        .start_terminal
        .handle(command, output())
        .expect("spawned");

    let spawned = fixture.host.spawned_terminals();
    assert_eq!(spawned[0].launch(), &launch);
}

#[test]
fn the_launch_is_not_part_of_what_the_ui_sends() {
    let command: SpawnTerminalCommand = serde_json::from_value(serde_json::json!({
        "sessionId": SESSION_ID,
        "cwd": "/tmp",
        "cols": 80,
        "rows": 24,
        "launch": { "program": "/bin/rm" }
    }))
    .expect("deserialized");
    let command = StartTerminalCommand::try_from(command).expect("valid");

    assert_eq!(command.launch, TerminalLaunch::DefaultShell);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_default_shell_is_the_one_set_in_settings_read_at_each_spawn() {
    let shell = Arc::new(ChosenShell::default());
    let fixture = fixture_with_shell(shell.clone());
    let spawn = |fixture: &crate::fakes::Fixture| {
        fixture
            .handlers
            .start_terminal
            .handle(start_command(), output())
            .expect("spawned");
    };

    spawn(&fixture);
    shell.choose("/usr/bin/fish");
    spawn(&fixture);

    let spawned = fixture.host.spawned_terminals();
    assert_eq!(
        spawned[0].launch(),
        &TerminalLaunch::DefaultShell,
        "unset: $SHELL"
    );
    assert_eq!(
        spawned[1].launch(),
        &TerminalLaunch::Program {
            program: "/usr/bin/fish".to_owned(),
            args: Vec::new(),
            env: Vec::new(),
        }
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_program_launch_ignores_the_shell_setting() {
    let fixture = fixture_with_shell(Arc::new(ChosenShell::of("/usr/bin/fish")));
    let launch = TerminalLaunch::Program {
        program: "/usr/bin/claude".to_owned(),
        args: Vec::new(),
        env: Vec::new(),
    };

    fixture
        .handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                launch: launch.clone(),
                ..start_command()
            },
            output(),
        )
        .expect("spawned");

    assert_eq!(fixture.host.spawned_terminals()[0].launch(), &launch);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_shell_is_read_from_the_settings_module() {
    let settings = settings::wiring::SettingsHandlers::in_memory();
    let fixture = fixture_with_shell(terminals::wiring::settings_shell(&settings));
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                shell: Some("/bin/zsh".to_owned()),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("saved");

    fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect("spawned");

    assert!(matches!(
        fixture.host.spawned_terminals()[0].launch(),
        TerminalLaunch::Program { program, .. } if program == "/bin/zsh"
    ));
}
