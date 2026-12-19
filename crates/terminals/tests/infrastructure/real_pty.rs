use std::sync::Arc;

use settings::wiring::SettingsHandlers;
use shared::{FixedProcessEnvironment, Id, SessionId};
use terminals::wiring::TerminalHandlers;
use terminals::{
    KillTerminalCommand, ResizeTerminalCommand, StartTerminalCommand, TerminalError,
    TerminalExited, TerminalLaunch, WriteTerminalCommand,
};
use test_support::{TIMEOUT, next_event, scratch_dir};

use crate::support::{CollectedOutput, SESSION_ID, Shell};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_real_shell_echoes_hi_resizes_and_is_killed() {
    let mut shell = Shell::spawn();

    shell.type_line("echo hi");
    shell.output.wait_for_line("hi");

    shell
        .handlers
        .resize_terminal
        .handle(ResizeTerminalCommand {
            terminal_id: shell.id.clone(),
            cols: 100,
            rows: 30,
        })
        .expect("resized");
    shell.type_line("stty size");
    shell.output.wait_for_line("30 100");

    shell
        .handlers
        .kill_terminal
        .handle(KillTerminalCommand {
            terminal_id: shell.id.clone(),
        })
        .expect("killed");
    let exit = shell.next_exit();
    assert_eq!(exit.terminal_id.to_string(), shell.id);
    assert_eq!(exit.session_id, Id::parse(SESSION_ID).expect("uuid"));

    let write_after_exit = shell.handlers.write_terminal.handle(WriteTerminalCommand {
        terminal_id: shell.id.clone(),
        data: "echo late\r".to_owned(),
    });
    assert_eq!(
        write_after_exit,
        Err(TerminalError::NotRunning(
            Id::parse(&shell.id).expect("uuid")
        ))
    );
}

/// Keystrokes, pastes and split escape sequences arrive as many small writes: the PTY must get
/// them in the order they were sent.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn many_small_writes_reach_the_pty_in_order() {
    let shell = Shell::spawn();
    let text: String = ('a'..='z').chain('A'..='Z').chain('0'..='9').collect();

    for character in format!("echo {text}\r").chars() {
        shell.write(&character.to_string());
    }

    shell.output.wait_for_line(&text);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_shell_starts_in_the_cwd_with_the_session_id_and_term_in_its_env() {
    let shell = Shell::spawn();

    shell.type_line("pwd");
    shell.output.wait_for_line(&shell.cwd.display().to_string());

    shell.type_line("echo \"$TACK_SESSION_ID $TERM\"");
    shell
        .output
        .wait_for_line(&format!("{SESSION_ID} xterm-256color"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_shell_that_exits_by_itself_publishes_terminal_exited_with_its_code() {
    let mut shell = Shell::spawn();

    shell.type_line("exit 3");

    let exit = shell.next_exit();
    assert_eq!(
        exit,
        TerminalExited {
            terminal_id: Id::parse(&shell.id).expect("uuid"),
            session_id: Id::parse(SESSION_ID).expect("uuid"),
            exit_code: 3,
        }
    );
}

#[test]
fn a_missing_cwd_fails_to_spawn() {
    let handlers = TerminalHandlers::with_shell("/bin/sh");
    let scratch = scratch_dir();
    let missing = scratch.path().join("missing");

    let result = handlers.start_terminal.handle(
        StartTerminalCommand {
            session_id: SessionId::parse(SESSION_ID).expect("uuid"),
            cwd: missing.display().to_string(),
            cols: 80,
            rows: 24,
            launch: TerminalLaunch::DefaultShell,
        },
        Arc::new(CollectedOutput::default()),
    );

    assert!(matches!(result, Err(TerminalError::Pty(_))), "{result:?}");
}

#[test]
fn a_program_that_cannot_start_fails_with_the_cause_from_the_pty_library() {
    let handlers = TerminalHandlers::with_shell("/bin/sh");
    let scratch = scratch_dir();

    let failed = handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                cwd: scratch.path().display().to_string(),
                cols: 80,
                rows: 24,
                launch: TerminalLaunch::Program {
                    program: scratch.path().join("no-such-program").display().to_string(),
                    args: Vec::new(),
                    env: Vec::new(),
                },
            },
            Arc::new(CollectedOutput::default()),
        )
        .expect_err("nothing to run");

    assert!(matches!(failed, TerminalError::Pty(_)), "{failed:?}");
    let cause = std::error::Error::source(&failed).expect("the PTY's failure is kept");
    assert_eq!(cause.to_string(), "cannot start the process");
    let library = cause.source().expect("the library's own cause");
    assert_eq!(
        shared::error_chain(&failed),
        format!(
            "pty failure: cannot start the process: {}",
            shared::error_chain(library)
        )
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_program_runs_with_its_args_and_env_in_the_cwd_and_its_exit_is_published() {
    let handlers = TerminalHandlers::with_shell("/bin/sh");
    let mut exits = handlers.exits().subscribe();
    let output = Arc::new(CollectedOutput::default());
    let scratch = scratch_dir();
    let cwd = scratch.path();

    handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                cwd: cwd.display().to_string(),
                cols: 80,
                rows: 24,
                launch: TerminalLaunch::Program {
                    program: "/bin/sh".to_owned(),
                    args: vec![
                        "-c".to_owned(),
                        "echo \"ran $0 $1 in $(pwd) with $EXTRA\"; exit 4".to_owned(),
                        "first".to_owned(),
                        "second arg".to_owned(),
                    ],
                    env: vec![("EXTRA".to_owned(), "extra-value".to_owned())],
                },
            },
            output.clone(),
        )
        .expect("program spawned");

    output.wait_for_line(&format!(
        "ran first second arg in {} with extra-value",
        cwd.display()
    ));
    let exit = next_event(&mut exits, TIMEOUT).expect("no exit within the timeout");
    assert_eq!(exit.exit_code, 4);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_given_environment_replaces_the_apps_own() {
    // As the app builds them (its login-shell environment, Settings' shell).
    let handlers = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![
            ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
            ("FROM_LOGIN_SHELL".to_owned(), "yes".to_owned()),
        ])),
        &SettingsHandlers::in_memory(),
    );
    let output = Arc::new(CollectedOutput::default());
    let scratch = scratch_dir();
    let cwd = scratch.path();
    // A variable of this process however it runs (cargo, an IDE, the binary by hand) that
    // neither the base environment nor the terminal sets (`SHELL` is the PTY library's: the
    // user's shell from the password database): it must not get through.
    // (`std::env::set_var` is `unsafe`, which the workspace forbids.)
    let (leaked, _) = std::env::vars()
        .find(|(name, _)| {
            ![
                "PATH",
                "FROM_LOGIN_SHELL",
                "TERM",
                "TACK_SESSION_ID",
                "SHELL",
            ]
            .contains(&name.as_str())
        })
        .expect("the test process has an environment of its own");
    let mut exits = handlers.exits().subscribe();

    handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                cwd: cwd.display().to_string(),
                cols: 80,
                rows: 24,
                // Not a shell: it adds no variable of its own. It prints them all (BSD's
                // `printenv` reads one name only).
                launch: TerminalLaunch::Program {
                    program: "/usr/bin/env".to_owned(),
                    args: Vec::new(),
                    env: Vec::new(),
                },
            },
            output.clone(),
        )
        .expect("program spawned");

    let exit = next_event(&mut exits, TIMEOUT).expect("no exit within the timeout");
    assert_eq!(exit.exit_code, 0);
    let text = output.text();
    let printed: Vec<&str> = text
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    let value = |name: &str| {
        printed
            .iter()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
    };
    assert_eq!(value("FROM_LOGIN_SHELL"), Some("yes"), "{printed:?}");
    assert_eq!(value("PATH"), Some("/usr/bin:/bin"), "{printed:?}");
    assert_eq!(value("TACK_SESSION_ID"), Some(SESSION_ID), "{printed:?}");
    assert_eq!(value(&leaked), None, "{leaked} got through");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_folder_its_process_works_in_follows_cd() {
    let shell = Shell::spawn();
    let sub = shell.cwd.join("sub");
    std::fs::create_dir(&sub).expect("sub folder");
    let find = || {
        shell
            .handlers
            .find_terminal_directory
            .handle(terminals::FindTerminalDirectoryQuery {
                terminal_id: shell.id.clone(),
            })
            .expect("known terminal")
    };
    assert_eq!(find(), Some(shell.cwd.clone()));

    shell.type_line("cd sub && echo moved");
    shell.output.wait_for_line("moved");

    assert_eq!(find(), Some(sub));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn its_process_is_named_by_pid_while_it_runs() {
    let shell = Shell::spawn();
    let pid = shell
        .handlers
        .find_terminal_process
        .handle(terminals::FindTerminalProcessQuery {
            terminal_id: shell.id.clone(),
        })
        .expect("known terminal")
        .expect("a pid while it runs");

    // The shell leads its own process session.
    let session = test_support::unix::process_session(pid).expect("a live process");
    assert_eq!(session, pid);

    let listed = shell
        .handlers
        .list_terminal_processes
        .handle(terminals::ListTerminalProcessesQuery {});
    assert!(
        listed
            .iter()
            .any(|process| process.terminal_id == shell.id && process.pid == pid),
        "{listed:?}"
    );
}
