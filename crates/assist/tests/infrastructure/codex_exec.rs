use std::time::Duration;

use assist::wiring::codex_exec;
use assist::{AssistFailureKind, EngineEvent, EngineRun, RootTrust};

use crate::support::{FakeRun, Recorder, fake_cli, gone};

const MINUTE: Duration = Duration::from_secs(60);

fn start(
    fake: &FakeRun,
    scenario: Option<&str>,
    stderr: &str,
    exit: i32,
    run: EngineRun,
) -> Recorder {
    let recorder = Recorder::default();
    codex_exec(fake_cli(), fake.environment(scenario, stderr, exit))
        .start(run, recorder.report())
        .expect("started");
    recorder
}

fn failure_kind(event: &EngineEvent) -> AssistFailureKind {
    match event {
        EngineEvent::Failed(failure) => failure.kind,
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn it_runs_in_the_read_only_sandbox_unsaved_with_the_prompt_on_stdin_and_the_last_message_answers()
{
    let fake = FakeRun::new();

    let events = start(
        &fake,
        Some("codex_ask.jsonl"),
        "",
        0,
        fake.run("why?", MINUTE),
    )
    .events();

    assert_eq!(
        events,
        vec![
            EngineEvent::Tool {
                tool: "shell".to_owned(),
                target: Some("bash -lc 'rg -n util src'".to_owned()),
            },
            EngineEvent::Text("It calls **util**.".to_owned()),
            EngineEvent::Finished("It calls **util**.".to_owned()),
        ]
    );
    let root = fake.project.path().display().to_string();
    assert_eq!(
        fake.args(),
        [
            "exec",
            "--json",
            "--color",
            "never",
            "--sandbox",
            "read-only",
            "--skip-git-repo-check",
            "--ephemeral",
            "--cd",
            root.as_str(),
            "-",
        ]
    );
    assert_eq!(fake.recorded("cwd").trim(), root);
    assert_eq!(fake.recorded("stdin"), "why?");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_model_and_no_project_context_are_passed() {
    let fake = FakeRun::new();
    let run = EngineRun {
        model: Some("gpt-5-codex".to_owned()),
        root_trust: RootTrust::Trusted {
            load_project_context: false,
        },
        ..fake.run("x", MINUTE)
    };

    start(&fake, Some("codex_ask.jsonl"), "", 0, run).last();

    let args = fake.args();
    let tail: Vec<&str> = args[args.len() - 5..].iter().map(String::as_str).collect();
    assert_eq!(
        tail,
        [
            "--model",
            "gpt-5-codex",
            "-c",
            "project_doc_max_bytes=0",
            "-"
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_transient_error_does_not_fail_a_turn_that_completes_and_messages_are_separated() {
    let fake = FakeRun::new();

    let events = start(
        &fake,
        Some("codex_retried.jsonl"),
        "",
        0,
        fake.run("x", MINUTE),
    )
    .events();

    assert_eq!(events[0], EngineEvent::Text("Looking.".to_owned()));
    assert!(matches!(&events[1], EngineEvent::Text(text) if text.starts_with("\n\n")));
    assert!(
        matches!(events.last(), Some(EngineEvent::Finished(answer)) if answer.contains("let x = 1;") && !answer.starts_with("\n\n"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_failed_turn_and_a_missing_login_say_what_to_do() {
    let fake = FakeRun::new();

    let limited = start(
        &fake,
        Some("codex_rate_limited.jsonl"),
        "",
        1,
        fake.run("x", MINUTE),
    )
    .last();
    assert_eq!(failure_kind(&limited), AssistFailureKind::RateLimited);

    let login = start(
        &fake,
        None,
        "Error: Not logged in. Please run `codex login`.",
        1,
        fake.run("x", MINUTE),
    )
    .last();
    assert_eq!(failure_kind(&login), AssistFailureKind::NotAuthenticated);
    let EngineEvent::Failed(failure) = login else {
        unreachable!()
    };
    assert!(
        failure.message.contains("codex login"),
        "{}",
        failure.message
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn cancelling_kills_codex_and_what_it_started() {
    let fake = FakeRun::new();
    let run = fake.run("x", MINUTE);
    let cancellation = run.cancellation.clone();
    let recorder = start(&fake, Some("hang.jsonl"), "", 0, run);
    fake.wait_for("child");

    cancellation.cancel();

    assert_eq!(failure_kind(&recorder.last()), AssistFailureKind::Cancelled);
    assert!(gone(fake.pid("child").expect("child pid")));
}
