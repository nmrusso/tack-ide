use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use assist::{
    AssistError, AssistFailure, AssistFailureKind, AssistFollowUpView, AssistModeView,
    AssistOutcome, AssistProgress, AssistStartedView, AssistTargetView, AssistantDefaults,
    EngineEvent, StartAssistCommand,
};
use providers::{ProviderKind, ProviderKindView};
use serde_json::json;
use shared::KnownRoots;

use test_support::drain;

use crate::fakes::{FakeFiles, ROOT, TWO_MINUTES, World};

pub fn edit(instruction: &str) -> StartAssistCommand {
    StartAssistCommand {
        mode: AssistModeView::Edit,
        root: ROOT.to_owned(),
        file_path: "src/lib.rs".to_owned(),
        language: Some("rust".to_owned()),
        target: AssistTargetView::Selection {
            start_line: 3,
            end_line: 4,
            text: "    let a = 1;\n    let b = a;\n".to_owned(),
        },
        context_before: "fn main() {\n".to_owned(),
        context_after: "}\n".to_owned(),
        instruction: instruction.to_owned(),
        mentions: Vec::new(),
        follow_up: None,
        provider: None,
        model: None,
    }
}

fn start(world: &World, command: StartAssistCommand) -> AssistStartedView {
    world
        .handlers
        .start_assist
        .handle(command)
        .expect("started")
}

fn refused(world: &World, command: StartAssistCommand) -> AssistError {
    world
        .handlers
        .start_assist
        .handle(command)
        .expect_err("refused")
}

/// The markers of the last run's prompt (the code goes between them).
fn markers_of(prompt: &str) -> (String, String) {
    let line = |prefix: &str| {
        prompt
            .lines()
            .find(|line| line.starts_with(prefix))
            .expect("marker line")
            .to_owned()
    };
    (line("<<<TACK-CODE-BEGIN-"), line("<<<TACK-CODE-END-"))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_edit_runs_read_only_context_on_the_settings_provider_in_the_root() {
    let world = World::new();
    world.preferences.set(AssistantDefaults {
        claude_model: Some("haiku".to_owned()),
        load_project_context: false,
        timeout: Duration::from_secs(45),
        ..AssistantDefaults::default()
    });

    let started = start(&world, edit("rename a to x"));

    assert_eq!(started.request_id.len(), 36, "a uuid");
    assert!(world.codex.runs().is_empty());
    let run = world.claude.last_run();
    assert_eq!(run.cwd, PathBuf::from(ROOT));
    assert_eq!(run.model.as_deref(), Some("haiku"));
    assert!(!run.loads_project_context());
    assert_eq!(run.timeout, Duration::from_secs(45));
    assert!(!run.cancellation.is_cancelled());
    assert!(run.prompt.contains("`src/lib.rs` (rust)"));
    assert!(run.prompt.contains("## Selected code (lines 3-4)"));
    assert!(run.prompt.contains("    let a = 1;\n    let b = a;\n"));
    assert!(run.prompt.contains("## Instruction\n\nrename a to x\n"));
    assert!(
        run.prompt
            .contains("Never create, change or delete any file")
    );
    let (begin, end) = markers_of(&run.prompt);
    assert!(begin.ends_with(">>>") && end.ends_with(">>>"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_project_context_loads_only_in_a_trusted_root_whatever_settings_say() {
    let world = World::new();
    assert!(AssistantDefaults::default().load_project_context);
    start(&world, edit("x"));
    assert!(world.claude.last_run().loads_project_context(), "trusted");

    world.trusted.revoke("/");
    world.trusted.trust("/work/other");
    for provider in [ProviderKindView::Claude, ProviderKindView::Codex] {
        start(
            &world,
            StartAssistCommand {
                provider: Some(provider),
                ..edit("x")
            },
        );
    }
    assert!(!world.claude.last_run().loads_project_context());
    assert!(!world.codex.last_run().loads_project_context());

    world.trusted.trust(ROOT);
    start(&world, edit("x"));
    assert!(
        world.claude.last_run().loads_project_context(),
        "trusted again"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_request_can_override_provider_and_model_and_each_provider_has_its_model() {
    let world = World::new();
    world.preferences.set(AssistantDefaults {
        claude_model: Some("haiku".to_owned()),
        codex_model: Some("gpt-5-codex".to_owned()),
        ..AssistantDefaults::default()
    });

    start(
        &world,
        StartAssistCommand {
            provider: Some(ProviderKindView::Codex),
            ..edit("x")
        },
    );
    assert_eq!(world.codex.last_run().model.as_deref(), Some("gpt-5-codex"));
    assert_eq!(world.codex.last_run().timeout, TWO_MINUTES);

    start(
        &world,
        StartAssistCommand {
            provider: Some(ProviderKindView::Claude),
            model: Some("sonnet".to_owned()),
            ..edit("x")
        },
    );
    assert_eq!(world.claude.last_run().model.as_deref(), Some("sonnet"));

    world.preferences.set(AssistantDefaults {
        provider: ProviderKind::Codex,
        ..AssistantDefaults::default()
    });
    start(&world, edit("x"));
    assert_eq!(world.codex.runs().len(), 2, "the settings' provider");
    assert_eq!(world.codex.last_run().model, None, "the CLI's default");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn progress_streams_with_the_request_id_and_an_edit_ends_with_the_code_between_the_markers() {
    let world = World::new();
    let mut progress = world.progress();
    let started = start(&world, edit("rename a to x"));
    let (begin, end) = markers_of(&world.claude.last_run().prompt);

    world
        .claude
        .report(EngineEvent::Text("Reading…".to_owned()));
    world.claude.report(EngineEvent::Tool {
        tool: "Read".to_owned(),
        target: Some("src/util.rs".to_owned()),
    });
    world.claude.report(EngineEvent::Finished(format!(
        "Here:\n{begin}\n    let x = 1;\n    let b = x;\n{end}\n"
    )));

    let events = drain(&mut progress);
    assert!(
        events
            .iter()
            .all(|event| event.request_id.to_string() == started.request_id)
    );
    let steps: Vec<AssistProgress> = events.into_iter().map(|event| event.progress).collect();
    assert_eq!(
        steps,
        vec![
            AssistProgress::Text("Reading…".to_owned()),
            AssistProgress::Tool {
                tool: "Read".to_owned(),
                target: Some("src/util.rs".to_owned()),
            },
            AssistProgress::Done(AssistOutcome::Replacement(
                "    let x = 1;\n    let b = x;".to_owned()
            )),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_edit_answer_without_the_markers_is_bad_output() {
    let world = World::new();
    let mut progress = world.progress();
    start(&world, edit("rename"));

    world
        .claude
        .report(EngineEvent::Finished("let x = 1;".to_owned()));

    let events = drain(&mut progress);
    assert!(matches!(
        &events[..],
        [event] if matches!(&event.progress, AssistProgress::Failed(failure) if failure.kind == AssistFailureKind::BadOutput)
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_question_ends_with_markdown() {
    let world = World::new();
    let mut progress = world.progress();
    start(
        &world,
        StartAssistCommand {
            mode: AssistModeView::Ask,
            target: AssistTargetView::Cursor { line: 1, column: 4 },
            ..edit("what does main do?")
        },
    );
    let prompt = world.claude.last_run().prompt;
    assert!(prompt.contains("Answer in Markdown"));
    assert!(prompt.contains("Line 1, column 4."));

    world
        .claude
        .report(EngineEvent::Finished("It does **nothing**.\n".to_owned()));

    assert_eq!(
        drain(&mut progress)
            .into_iter()
            .map(|event| event.progress)
            .collect::<Vec<_>>(),
        vec![AssistProgress::Done(AssistOutcome::Markdown(
            "It does **nothing**.".to_owned()
        ))]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_engine_failure_is_published_and_nothing_after_the_last_step() {
    let world = World::new();
    let mut progress = world.progress();
    start(&world, edit("x"));
    let limit = AssistFailure::new(AssistFailureKind::RateLimited, "usage limit reached");

    world.claude.report(EngineEvent::Failed(limit.clone()));
    world.claude.report(EngineEvent::Text("late".to_owned()));
    world
        .claude
        .report(EngineEvent::Finished("late".to_owned()));

    assert_eq!(
        drain(&mut progress)
            .into_iter()
            .map(|event| event.progress)
            .collect::<Vec<_>>(),
        vec![AssistProgress::Failed(limit)]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_cli_that_cannot_start_refuses_the_request_and_nothing_is_published() {
    let world = World::new();
    let mut progress = world.progress();
    world.claude.refuse(AssistFailure::new(
        AssistFailureKind::CliMissing,
        "Claude Code is not installed",
    ));

    let error = refused(&world, edit("x"));

    assert!(matches!(
        error,
        AssistError::NotStarted { ref failure, .. } if failure.kind == AssistFailureKind::CliMissing
    ));
    assert!(drain(&mut progress).is_empty());
    assert_eq!(
        world
            .handlers
            .cancel_all_assists
            .handle(assist::CancelAllAssistsCommand {
                wait_for_end: Duration::ZERO,
            }),
        0,
        "nothing left running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn mentioned_files_are_read_once_from_the_root_and_given_as_context() {
    let world = World::new();

    start(
        &world,
        StartAssistCommand {
            mentions: vec![
                "@src/util.rs".to_owned(),
                "README.md".to_owned(),
                "src/util.rs".to_owned(),
            ],
            ..edit("use util")
        },
    );

    let prompt = world.claude.last_run().prompt;
    assert!(
        prompt.contains("### `src/util.rs`\n```\npub fn util() {}\n```\n"),
        "{prompt}"
    );
    assert!(prompt.contains("### `README.md`\n```\n# App\n```\n"));
    assert_eq!(prompt.matches("### `src/util.rs`").count(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_mention_that_is_missing_binary_outside_or_too_many_refuses_the_request() {
    let files = FakeFiles::with(&[("src/lib.rs", "fn main() {}\n")]);
    files.binary("logo.png");
    let world = World::with_files(files);
    let with_mentions = |mentions: Vec<&str>| StartAssistCommand {
        mentions: mentions.into_iter().map(str::to_owned).collect(),
        ..edit("x")
    };

    assert!(matches!(
        refused(&world, with_mentions(vec!["nope.rs"])),
        AssistError::NotFound(_)
    ));
    assert!(matches!(
        refused(&world, with_mentions(vec!["logo.png"])),
        AssistError::UnusableMention { .. }
    ));
    assert!(matches!(
        refused(&world, with_mentions(vec!["../secret"])),
        AssistError::OutsideRoot(_)
    ));
    let many: Vec<String> = (0..11).map(|i| format!("f{i}.rs")).collect();
    assert!(matches!(
        refused(&world, StartAssistCommand { mentions: many, ..edit("x") }),
        AssistError::InvalidInput { ref field, .. } if field == "mentions"
    ));
    assert!(world.claude.runs().is_empty());
}

struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_root_must_be_absolute_known_and_hold_the_file() {
    let world = World::new();

    assert!(matches!(
        refused(&world, StartAssistCommand { root: "work/app".to_owned(), ..edit("x") }),
        AssistError::InvalidInput { ref field, .. } if field == "root"
    ));
    assert!(matches!(
        refused(
            &world,
            StartAssistCommand {
                file_path: "../other/x.rs".to_owned(),
                ..edit("x")
            }
        ),
        AssistError::OutsideRoot(_)
    ));
    assert!(matches!(
        refused(
            &world,
            StartAssistCommand {
                file_path: "src/missing.rs".to_owned(),
                ..edit("x")
            }
        ),
        AssistError::NotFound(_)
    ));

    world
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));
    assert!(matches!(
        refused(&world, edit("x")),
        AssistError::UnknownRoot(_)
    ));
    assert!(world.claude.runs().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_blank_instruction_or_a_flag_as_model_is_refused_before_anything_runs() {
    let world = World::new();

    assert!(matches!(
        refused(&world, edit("  ")),
        AssistError::InvalidInput { ref field, .. } if field == "instruction"
    ));
    assert!(matches!(
        refused(&world, StartAssistCommand { model: Some("--bypass".to_owned()), ..edit("x") }),
        AssistError::InvalidInput { ref field, .. } if field == "model"
    ));
    assert!(world.claude.runs().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_follow_up_gives_the_previous_attempt() {
    let world = World::new();

    start(
        &world,
        StartAssistCommand {
            follow_up: Some(AssistFollowUpView {
                previous_instruction: "rename a to x".to_owned(),
                previous_answer: "let x = 1;".to_owned(),
            }),
            ..edit("use y instead")
        },
    );

    let prompt = world.claude.last_run().prompt;
    assert!(prompt.contains("The user first asked: rename a to x"));
    assert!(prompt.contains("Your answer was:\n```\nlet x = 1;\n```\n"));
    assert!(prompt.contains("## Instruction\n\nuse y instead\n"));
}

#[test]
fn the_ui_sends_camel_case_with_a_tagged_target_and_optional_fields() {
    let command: StartAssistCommand = serde_json::from_value(json!({
        "mode": "ask",
        "root": "/work/app",
        "filePath": "src/lib.rs",
        "target": { "kind": "selection", "startLine": 2, "endLine": 5, "text": "x" },
        "instruction": "why?",
        "provider": "codex"
    }))
    .expect("command");

    assert_eq!(command.mode, AssistModeView::Ask);
    assert_eq!(
        command.target,
        AssistTargetView::Selection {
            start_line: 2,
            end_line: 5,
            text: "x".to_owned()
        }
    );
    assert_eq!(command.provider, Some(ProviderKindView::Codex));
    assert!(command.mentions.is_empty());
    assert_eq!(command.context_before, "");
    assert_eq!(command.language, None);

    let cursor: AssistTargetView =
        serde_json::from_value(json!({ "kind": "cursor", "line": 3, "column": 1 }))
            .expect("cursor");
    assert_eq!(cursor, AssistTargetView::Cursor { line: 3, column: 1 });
    let started = serde_json::to_value(AssistStartedView {
        request_id: "id".to_owned(),
    })
    .expect("json");
    assert_eq!(started, json!({ "requestId": "id" }));
}
