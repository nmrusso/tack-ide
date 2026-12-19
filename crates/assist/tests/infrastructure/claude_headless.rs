use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use test_support::unix::symlink;

use assist::wiring::claude_headless;
use assist::{AssistError, AssistFailureKind, EngineEvent, EngineRun, RootTrust};

use test_support::{TIMEOUT, scratch_dir};

use crate::support::{FakeRun, Recorder, alive, fake_cli, gone};

const MINUTE: Duration = Duration::from_secs(60);

fn failure_kind(event: &EngineEvent) -> AssistFailureKind {
    match event {
        EngineEvent::Failed(failure) => failure.kind,
        other => panic!("expected a failure, got {other:?}"),
    }
}

fn start(fake: &FakeRun, scenario: &str, stderr: &str, exit: i32, run: EngineRun) -> Recorder {
    let recorder = Recorder::default();
    claude_headless(fake_cli(), fake.environment(Some(scenario), stderr, exit))
        .start(run, recorder.report())
        .expect("started");
    recorder
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn it_runs_read_only_in_the_root_with_the_prompt_on_stdin_and_streams_until_the_result() {
    let fake = FakeRun::new();

    let recorder = start(
        &fake,
        "claude_edit.jsonl",
        "",
        0,
        fake.run(
            "change it\n<<<TACK-CODE-BEGIN-abc>>>\n<<<TACK-CODE-END-abc>>>\n",
            MINUTE,
        ),
    );
    let events = recorder.events();

    assert_eq!(
        events,
        vec![
            EngineEvent::Tool {
                tool: "Read".to_owned(),
                target: Some("src/util.rs".to_owned()),
            },
            EngineEvent::Text("<<<TACK-CODE-BEGIN-abc>>>\n".to_owned()),
            EngineEvent::Text("let x = util();\n<<<TACK-CODE-END-abc>>>".to_owned()),
            EngineEvent::Finished(
                "<<<TACK-CODE-BEGIN-abc>>>\nlet x = util();\n<<<TACK-CODE-END-abc>>>".to_owned()
            ),
        ]
    );
    assert_eq!(
        fake.args(),
        [
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--no-session-persistence",
            "--permission-mode",
            "dontAsk",
            "--tools",
            "Read,Grep,Glob,Skill",
            "--allowedTools",
            "Read,Grep,Glob,Skill",
            "--disallowedTools",
            "Edit,Write,NotebookEdit,Bash",
            "--strict-mcp-config",
        ]
    );
    assert_eq!(
        fake.recorded("cwd").trim(),
        fake.project.path().display().to_string()
    );
    assert!(fake.recorded("stdin").starts_with("change it\n"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn it_gets_the_login_environment_without_agent_session_variables() {
    let fake = FakeRun::new();

    start(
        &fake,
        "claude_rate_limited.jsonl",
        "",
        0,
        fake.run("x", MINUTE),
    )
    .last();

    let env = fake.env();
    assert!(env.contains(&"USER_LOGIN_VARIABLE=kept".to_owned()));
    assert!(env.contains(&"PATH=/usr/bin:/bin".to_owned()));
    assert!(env.contains(&"NO_COLOR=1".to_owned()));
    assert!(!env.iter().any(|line| line.starts_with("CLAUDECODE=")));
    assert!(!env.iter().any(|line| line.starts_with("TACK_SESSION_ID=")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_git_it_runs_gets_the_git_config_pins() {
    let fake = FakeRun::new();

    start(
        &fake,
        "claude_rate_limited.jsonl",
        "",
        0,
        fake.run("x", MINUTE),
    )
    .last();

    let env = fake.env();
    for expected in [
        "GIT_CONFIG_COUNT=2",
        "GIT_CONFIG_KEY_0=core.fsmonitor",
        "GIT_CONFIG_VALUE_0=false",
        "GIT_CONFIG_KEY_1=safe.bareRepository",
        "GIT_CONFIG_VALUE_1=explicit",
    ] {
        assert!(env.contains(&expected.to_owned()), "{expected}: {env:?}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn without_project_context_it_runs_in_safe_mode_and_a_model_is_passed() {
    let fake = FakeRun::new();
    let run = EngineRun {
        model: Some("haiku".to_owned()),
        root_trust: RootTrust::Trusted {
            load_project_context: false,
        },
        ..fake.run("x", MINUTE)
    };

    start(&fake, "claude_rate_limited.jsonl", "", 0, run).last();

    let args = fake.args();
    assert!(args.contains(&"--safe-mode".to_owned()));
    assert_eq!(args[args.len() - 2..], ["--model", "haiku"]);
    let tools = args.iter().position(|arg| arg == "--tools").expect("tools");
    assert_eq!(args[tools + 1], "Read,Grep,Glob");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn text_streams_as_it_comes_before_the_result() {
    let fake = FakeRun::new();

    let events = start(&fake, "claude_edit.jsonl", "", 0, fake.run("x", MINUTE)).until_final();

    let (tool_at, _) = events.first().expect("the tool use");
    let (final_at, _) = events.last().expect("the result");
    assert!(
        final_at.duration_since(*tool_at) >= Duration::from_millis(250),
        "the tool use arrived before the slow rest"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn complete_messages_give_the_text_when_there_are_no_deltas_and_subagents_and_noise_are_ignored() {
    let fake = FakeRun::new();

    let events = start(
        &fake,
        "claude_without_deltas.jsonl",
        "",
        0,
        fake.run("x", MINUTE),
    )
    .events();

    assert_eq!(
        events,
        vec![
            EngineEvent::Text("It does nothing.".to_owned()),
            EngineEvent::Tool {
                tool: "Grep".to_owned(),
                target: Some("fn main".to_owned()),
            },
            EngineEvent::Finished("It does nothing.".to_owned()),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn not_logged_in_rate_limited_and_execution_errors_say_what_happened() {
    let fake = FakeRun::new();

    let auth = start(
        &fake,
        "claude_not_logged_in.jsonl",
        "",
        1,
        fake.run("x", MINUTE),
    )
    .last();
    assert_eq!(failure_kind(&auth), AssistFailureKind::NotAuthenticated);
    let EngineEvent::Failed(failure) = auth else {
        unreachable!()
    };
    assert!(failure.message.contains("/login"), "{}", failure.message);

    let limited = start(
        &fake,
        "claude_rate_limited.jsonl",
        "",
        1,
        fake.run("x", MINUTE),
    )
    .last();
    assert_eq!(failure_kind(&limited), AssistFailureKind::RateLimited);

    let failed = start(
        &fake,
        "claude_execution_error.jsonl",
        "",
        1,
        fake.run("x", MINUTE),
    )
    .last();
    assert_eq!(failure_kind(&failed), AssistFailureKind::Failed);
    let EngineEvent::Failed(failure) = failed else {
        unreachable!()
    };
    assert!(failure.message.contains("The model stopped unexpectedly"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_cli_that_exits_without_a_result_fails_with_what_it_said() {
    let fake = FakeRun::new();
    let recorder = Recorder::default();
    claude_headless(
        fake_cli(),
        fake.environment(
            None,
            "Error: When using --print, --output-format=stream-json requires --verbose",
            1,
        ),
    )
    .start(fake.run("x", MINUTE), recorder.report())
    .expect("started");

    let EngineEvent::Failed(failure) = recorder.last() else {
        panic!("expected a failure");
    };
    assert_eq!(failure.kind, AssistFailureKind::Failed);
    assert!(
        failure.message.contains("requires --verbose"),
        "{}",
        failure.message
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_cli_that_cannot_be_spawned_keeps_the_io_error_as_its_cause() {
    let fake = FakeRun::new();
    let bin = scratch_dir();
    bin.write("claude", "#!/bin/sh\n");
    let not_executable = bin.path().join("claude");

    let refused = claude_headless(not_executable, fake.environment(None, "", 0))
        .start(fake.run("x", MINUTE), Recorder::default().report())
        .expect_err("not executable");

    let io = std::iter::successors(Some(&refused as &(dyn Error + 'static)), |error| {
        (*error).source()
    })
    .find_map(|error| error.downcast_ref::<io::Error>())
    .expect("the spawn's I/O error is in the cause chain");
    assert_eq!(io.kind(), io::ErrorKind::PermissionDenied);
    let AssistError::NotStarted { failure, .. } = &refused else {
        panic!("not started: {refused:?}");
    };
    assert_eq!(failure.kind, AssistFailureKind::Failed);
    assert!(
        failure.message.contains("could not be started"),
        "{}",
        failure.message
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_missing_cli_does_not_start_and_a_bare_name_is_found_on_the_login_path() {
    let fake = FakeRun::new();
    let empty = scratch_dir();
    let missing = claude_headless(
        PathBuf::from("claude"),
        fake.environment_with_path(None, "", 0, &empty.path().display().to_string()),
    )
    .start(fake.run("x", MINUTE), Recorder::default().report())
    .expect_err("missing");
    let AssistError::NotStarted {
        failure: missing, ..
    } = missing
    else {
        panic!("not started: {missing:?}");
    };
    assert_eq!(missing.kind, AssistFailureKind::CliMissing);
    assert!(missing.message.contains("`claude`"));

    let bin = scratch_dir();
    symlink(fake_cli(), bin.path().join("claude")).expect("symlink");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let recorder = Recorder::default();
    claude_headless(
        PathBuf::from("claude"),
        fake.environment_with_path(Some("claude_without_deltas.jsonl"), "", 0, &path),
    )
    .start(fake.run("x", MINUTE), recorder.report())
    .expect("found on the login PATH");
    assert_eq!(
        recorder.last(),
        EngineEvent::Finished("It does nothing.".to_owned())
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: the environment is read the Unix way (login shell, `:` in PATH)"
)]
fn a_login_environment_without_a_path_falls_back_to_the_apps_own() {
    let fake = FakeRun::new();
    let recorder = Recorder::default();

    // `true` is on the app's PATH: it runs (and fails, printing no result) instead of missing.
    claude_headless(
        PathBuf::from("true"),
        fake.environment_without_path(None, "", 0),
    )
    .start(fake.run("x", MINUTE), recorder.report())
    .expect("found on the app's PATH");

    assert_eq!(failure_kind(&recorder.last()), AssistFailureKind::Failed);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn cancelling_kills_the_whole_process_group_and_ends_cancelled() {
    let fake = FakeRun::new();
    let run = fake.run("x", MINUTE);
    let cancellation = run.cancellation.clone();
    let recorder = start(&fake, "hang.jsonl", "", 0, run);
    fake.wait_for("child");
    let (cli, child) = (
        fake.pid("pid").expect("cli pid"),
        fake.pid("child").expect("child pid"),
    );
    assert!(alive(cli) && alive(child));

    let asked = Instant::now();
    cancellation.cancel();

    assert_eq!(failure_kind(&recorder.last()), AssistFailureKind::Cancelled);
    assert!(asked.elapsed() < Duration::from_secs(2));
    assert!(gone(cli), "the CLI is gone");
    assert!(gone(child), "what it started is gone");
}

/// The timeout counts from the start, so on a loaded machine it can fire before the fake has
/// even started its child; the run is then tried again with twice the timeout, until it fires
/// while the child is running (what this test is about).
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn past_its_timeout_it_is_killed_and_ends_timed_out() {
    let mut timeout = Duration::from_millis(600);
    loop {
        let fake = FakeRun::new();
        let recorder = start(&fake, "hang.jsonl", "", 0, fake.run("x", timeout));

        assert_eq!(failure_kind(&recorder.last()), AssistFailureKind::Timeout);
        // The CLI records its pid before it starts the child: once it is gone, `child` is final.
        if let Some(cli) = fake.pid("pid") {
            assert!(gone(cli), "the CLI is gone");
            if let Some(child) = fake.pid("child") {
                assert!(gone(child), "what it started is gone");
                return;
            }
        }
        assert!(
            timeout < TIMEOUT,
            "the timeout never fired after the fake started its child"
        );
        timeout *= 2;
    }
}
