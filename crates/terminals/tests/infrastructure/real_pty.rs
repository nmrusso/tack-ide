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

/// A search path the base environment holds (nothing is looked up on it).
const SEARCH_PATH: &str = if cfg!(windows) {
    r"C:\Windows\system32;C:\Windows"
} else {
    "/usr/bin:/bin"
};

/// `test_support`'s fake program in its `steps` role: it does what its arguments say.
fn steps_program() -> String {
    test_support::fake_program_playing("steps")
        .display()
        .to_string()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY (Windows' default shell has a test of its own)"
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
    ignore = "Unix only: it types POSIX shell commands into the PTY (Windows' default shell has a test of its own)"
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
    ignore = "Unix only: it types POSIX shell commands into the PTY (Windows' default shell has a test of its own)"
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
    ignore = "Unix only: it types POSIX shell commands into the PTY (Windows' default shell has a test of its own)"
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
                // Each argument is a step of the fake program: an argument with a space stays one.
                launch: TerminalLaunch::Program {
                    program: steps_program(),
                    args: vec![
                        "print:ran first ".to_owned(),
                        "print:second arg in ".to_owned(),
                        "pwd".to_owned(),
                        "env:EXTRA".to_owned(),
                        "exit:4".to_owned(),
                    ],
                    env: vec![("EXTRA".to_owned(), "extra-value".to_owned())],
                },
            },
            output.clone(),
        )
        .expect("program spawned");

    let folder = output.wait_for(|text| {
        text.lines()
            .find_map(|line| {
                line.trim_end_matches('\r')
                    .strip_prefix("ran first second arg in ")
            })
            .map(str::to_owned)
    });
    assert_eq!(
        std::fs::canonicalize(&folder).ok(),
        // Both canonicalized alike: on Windows the scratch folder is the plain form (`dunce`).
        std::fs::canonicalize(cwd).ok(),
        "{folder}"
    );
    output.wait_for_line("EXTRA=extra-value");
    let exit = next_event(&mut exits, TIMEOUT).expect("no exit within the timeout");
    assert_eq!(exit.exit_code, 4);
}

/// Nobody answers anything here: on Windows the PTY answers the pseudo console's cursor query
/// itself, and the page never sees it. What the program printed is all there when its exit is
/// published (on Windows once the pseudo console is closed, which ends its output).
#[test]
fn a_program_that_prints_and_exits_at_once_has_all_its_output_before_its_exit() {
    let handlers = TerminalHandlers::with_shell("/bin/sh");
    let mut exits = handlers.exits().subscribe();
    let output = Arc::new(CollectedOutput::default());
    let scratch = scratch_dir();

    handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                cwd: scratch.path().display().to_string(),
                cols: 80,
                rows: 24,
                launch: TerminalLaunch::Program {
                    program: steps_program(),
                    args: vec![
                        "line:first".to_owned(),
                        "line:last".to_owned(),
                        "exit:5".to_owned(),
                    ],
                    env: Vec::new(),
                },
            },
            output.clone(),
        )
        .expect("program spawned");

    let exit = next_event(&mut exits, TIMEOUT).expect("no exit within the timeout");
    assert_eq!(exit.exit_code, 5);
    let text = output.text();
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    assert!(
        lines.contains(&"first") && lines.contains(&"last"),
        "{text:?}"
    );
    let raw = output.raw();
    assert!(
        !raw.windows(4).any(|window| window == b"\x1b[6n"),
        "the cursor query reached the page: {raw:?}"
    );
}

#[test]
fn the_given_environment_replaces_the_apps_own() {
    // As the app builds them (its login-shell environment, Settings' shell).
    let handlers = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![
            ("PATH".to_owned(), SEARCH_PATH.to_owned()),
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
                // Not a shell: it adds no variable of its own. It prints them all.
                launch: TerminalLaunch::Program {
                    program: steps_program(),
                    args: vec!["environment".to_owned()],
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
    assert_eq!(value("PATH"), Some(SEARCH_PATH), "{printed:?}");
    assert_eq!(value("TACK_SESSION_ID"), Some(SESSION_ID), "{printed:?}");
    assert_eq!(value(&leaked), None, "{leaked} got through");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY (Windows' default shell has a test of its own)"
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
    ignore = "Unix only: sessions and controlling terminals (`setsid`)"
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

/// Windows' default shell is PowerShell (or `cmd.exe` without it): it starts in the PTY and
/// its exit code is published.
#[test]
#[cfg_attr(not(windows), ignore = "Windows only: its default shell")]
fn on_windows_the_default_shell_starts_in_the_pty_and_exits_with_its_code() {
    let handlers = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let mut exits = handlers.exits().subscribe();
    let scratch = scratch_dir();
    let view = handlers
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                cwd: scratch.path().display().to_string(),
                cols: 80,
                rows: 24,
                launch: TerminalLaunch::DefaultShell,
            },
            Arc::new(CollectedOutput::default()),
        )
        .expect("shell spawned");

    handlers
        .write_terminal
        .handle(WriteTerminalCommand {
            terminal_id: view.id,
            data: "exit 3\r".to_owned(),
        })
        .expect("input written");

    let exit = next_event(&mut exits, std::time::Duration::from_secs(60))
        .expect("no exit within the timeout");
    assert_eq!(exit.exit_code, 3);
}

/// The folder of `scratch` as `cmd.exe` takes it: without the `\\?\` a canonical path has on
/// Windows.
fn plain_folder(scratch: &test_support::ScratchDir) -> std::path::PathBuf {
    let folder = scratch.path().display().to_string();
    std::path::PathBuf::from(folder.trim_start_matches(r"\\?\"))
}

/// A batch file in `scratch` that prints its arguments.
fn echoing_batch_file(scratch: &test_support::ScratchDir) -> std::path::PathBuf {
    scratch.write("bin/echoes.cmd", "@echo off\r\necho %*\r\n");
    plain_folder(scratch).join("bin").join("echoes.cmd")
}

fn start_program(
    handlers: &TerminalHandlers,
    cwd: &std::path::Path,
    program: &std::path::Path,
    args: &[&str],
    output: Arc<CollectedOutput>,
) -> Result<terminals::TerminalView, TerminalError> {
    handlers.start_terminal.handle(
        StartTerminalCommand {
            session_id: SessionId::parse(SESSION_ID).expect("uuid"),
            cwd: cwd.display().to_string(),
            cols: 80,
            rows: 24,
            launch: TerminalLaunch::Program {
                program: program.display().to_string(),
                args: args.iter().map(|arg| (*arg).to_owned()).collect(),
                env: Vec::new(),
            },
        },
        output,
    )
}

/// npm's `claude.cmd` runs in a PTY with plain arguments, a space in one included.
#[test]
#[cfg_attr(not(windows), ignore = "Windows only: batch files run through cmd.exe")]
fn on_windows_a_batch_file_runs_in_the_pty_with_plain_arguments() {
    let handlers = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let scratch = scratch_dir();
    let output = Arc::new(CollectedOutput::default());

    start_program(
        &handlers,
        &plain_folder(&scratch),
        &echoing_batch_file(&scratch),
        &["--name", "Fix login", "C:\\work\\app"],
        output.clone(),
    )
    .expect("started");

    output.wait_for_line(r#"--name "Fix login" C:\work\app"#);
}

/// The PTY library quotes for C programs only: what `cmd.exe` would run is refused, never run.
#[test]
#[cfg_attr(not(windows), ignore = "Windows only: batch files run through cmd.exe")]
fn on_windows_a_batch_file_is_not_started_in_the_pty_with_an_argument_cmd_would_run() {
    let handlers = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let scratch = scratch_dir();
    let marker = scratch.path().join("injected");

    for argument in [
        format!("a & echo x > \"{}\"", marker.display()),
        "%PATH%".to_owned(),
        r#"{"hooks":{}}"#.to_owned(),
    ] {
        let refused = start_program(
            &handlers,
            &plain_folder(&scratch),
            &echoing_batch_file(&scratch),
            &["--settings", &argument],
            Arc::new(CollectedOutput::default()),
        )
        .expect_err("refused");

        assert!(
            shared::error_chain(&refused).contains("argument 2 holds characters cmd.exe would run"),
            "{refused:?}"
        );
    }
    assert!(!marker.exists(), "cmd.exe ran what the argument held");
}
