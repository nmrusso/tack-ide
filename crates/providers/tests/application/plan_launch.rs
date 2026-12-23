use std::path::PathBuf;

use providers::wiring::{ProviderHandlers, ProviderPorts};
use providers::{
    ActivityHook, ClaudeEffort, ClaudeLaunchOptions, ClaudePermissionMode, CodexLaunchOptions,
    CodexSandbox, ConversationPresence, LaunchMode, LaunchOptions, PlanLaunchQuery, PlannedLaunch,
    ProviderError, ProviderKind,
};
use test_support::{abs, abs_path};

use crate::fakes::{Fixture, fixture};

const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";

fn query(kind: ProviderKind, session_id: Option<&str>, name: Option<&str>) -> PlanLaunchQuery {
    PlanLaunchQuery {
        mode: LaunchMode::New,
        kind,
        cwd: abs_path("/home/someone/project"),
        provider_session_id: session_id.map(str::to_owned),
        conversation_seen: false,
        name: name.map(str::to_owned),
        options: None,
    }
}

#[test]
fn plans_claude_with_the_binary_on_path_the_session_id_and_the_name() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));

    let launch = fixture
        .handlers
        .plan_launch
        .handle(query(
            ProviderKind::Claude,
            Some(SESSION_ID),
            Some("Fix login"),
        ))
        .expect("planned");

    assert_eq!(
        launch,
        PlannedLaunch {
            program: abs_path("/fake/bin/claude"),
            args: vec![
                "--session-id".to_owned(),
                SESSION_ID.to_owned(),
                "--name".to_owned(),
                "Fix login".to_owned(),
            ],
            env: Vec::new(),
            cwd: abs_path("/home/someone/project"),
        }
    );
}

#[test]
fn plans_codex_plain() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));

    let launch = fixture
        .handlers
        .plan_launch
        .handle(query(ProviderKind::Codex, None, Some("ignored")))
        .expect("planned");

    assert_eq!(launch.program, abs_path("/fake/bin/codex"));
    assert!(launch.args.is_empty());
}

#[test]
fn does_not_run_the_version_probe() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));

    fixture
        .handlers
        .plan_launch
        .handle(query(ProviderKind::Codex, None, None))
        .expect("planned");

    assert!(fixture.locator.version_calls().is_empty());
}

#[test]
fn a_provider_not_on_path_cannot_be_launched() {
    let fixture = fixture();

    let result =
        fixture
            .handlers
            .plan_launch
            .handle(query(ProviderKind::Claude, Some(SESSION_ID), None));

    assert_eq!(
        result,
        Err(ProviderError::NotInstalled(ProviderKind::Claude))
    );
}

#[test]
fn launch_rules_reach_the_caller() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let plan = |query| fixture.handlers.plan_launch.handle(query);

    assert_eq!(
        plan(query(ProviderKind::Claude, None, None)),
        Err(ProviderError::MissingSessionId(ProviderKind::Claude))
    );
    assert_eq!(
        plan(query(ProviderKind::Claude, Some("nope"), None)),
        Err(ProviderError::InvalidSessionId("nope".to_owned()))
    );
    assert_eq!(
        plan(query(ProviderKind::Codex, Some(SESSION_ID), None)),
        Err(ProviderError::SessionIdNotSupported(ProviderKind::Codex))
    );
    assert_eq!(
        plan(PlanLaunchQuery {
            cwd: PathBuf::from("relative"),
            ..query(ProviderKind::Codex, None, None)
        }),
        Err(ProviderError::RelativeWorkingDirectory(
            "relative".to_owned()
        ))
    );
}

#[test]
fn plans_the_resume_of_a_claude_session_and_of_a_codex_one() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let resume = |kind, session_id: Option<&str>, name: Option<&str>| {
        fixture.handlers.plan_launch.handle(PlanLaunchQuery {
            mode: LaunchMode::Resume,
            ..query(kind, session_id, name)
        })
    };

    let claude =
        resume(ProviderKind::Claude, Some(SESSION_ID), Some("Fix login")).expect("planned");
    assert_eq!(claude.program, abs_path("/fake/bin/claude"));
    assert_eq!(claude.args, ["--resume", SESSION_ID, "--name", "Fix login"]);

    let codex = resume(ProviderKind::Codex, Some(SESSION_ID), Some("ignored")).expect("planned");
    assert_eq!(codex.program, abs_path("/fake/bin/codex"));
    assert_eq!(codex.args, ["resume", SESSION_ID]);

    assert_eq!(
        resume(ProviderKind::Codex, None, None),
        Err(ProviderError::MissingSessionId(ProviderKind::Codex))
    );
}

/// What Claude has of every conversation, and the ids it was asked about.
struct FakeConversations {
    presence: ConversationPresence,
    asked: std::sync::Mutex<Vec<String>>,
}

impl FakeConversations {
    fn all(presence: ConversationPresence) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            presence,
            asked: std::sync::Mutex::default(),
        })
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("lock").clone()
    }
}

impl providers::ClaudeConversationLocator for FakeConversations {
    fn presence(&self, session_id: &str) -> ConversationPresence {
        self.asked.lock().expect("lock").push(session_id.to_owned());
        self.presence
    }
}

/// The hooked module, with `conversations` as Claude's.
fn with_conversations(
    fixture: &Fixture,
    conversations: std::sync::Arc<FakeConversations>,
) -> ProviderHandlers {
    ProviderHandlers::build(ProviderPorts {
        conversations,
        hook: Some(hook()),
        ..ProviderPorts::with_defaults(fixture.locator.clone())
    })
}

/// A Claude session launched in `mode`, with every setting it was created with.
fn configured_claude(mode: LaunchMode) -> PlanLaunchQuery {
    PlanLaunchQuery {
        mode,
        options: Some(LaunchOptions::Claude(ClaudeLaunchOptions {
            permission_mode: ClaudePermissionMode::Plan,
            model: Some("opus".to_owned()),
            effort: Some(ClaudeEffort::High),
            extra_args: vec!["--add-dir".to_owned(), "/tmp/x y".to_owned()],
        })),
        ..query(ProviderKind::Claude, Some(SESSION_ID), Some("Fix login"))
    }
}

#[test]
fn resuming_a_missing_claude_conversation_starts_it_anew_as_it_was_created() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.356"));
    let conversations = FakeConversations::all(ConversationPresence::Missing);
    let plan_launch = with_conversations(&fixture, conversations.clone()).plan_launch;

    let resumed = plan_launch
        .handle(configured_claude(LaunchMode::Resume))
        .expect("planned");
    assert_eq!(conversations.asked(), [SESSION_ID]);

    let created = plan_launch
        .handle(configured_claude(LaunchMode::New))
        .expect("planned");
    assert_eq!(resumed, created);
    assert_eq!(
        resumed.args[..5],
        [
            "--session-id",
            SESSION_ID,
            "--name",
            "Fix login",
            "--settings"
        ]
    );
    assert_eq!(resumed.args.last().map(String::as_str), Some("/tmp/x y"));
    assert_eq!(resumed.env, [hook().env()]);
}

#[test]
fn a_claude_conversation_that_exists_or_cannot_be_looked_up_is_resumed() {
    for presence in [ConversationPresence::Exists, ConversationPresence::Unknown] {
        let fixture = fixture();
        fixture.locator.install("claude", Ok("2.1.356"));
        let plan_launch =
            with_conversations(&fixture, FakeConversations::all(presence)).plan_launch;

        let launch = plan_launch
            .handle(configured_claude(LaunchMode::Resume))
            .expect("planned");

        assert_eq!(launch.args[..2], ["--resume", SESSION_ID], "{presence:?}");
    }
}

/// A `claude` wrapper that sets `CLAUDE_CONFIG_DIR` keeps its conversations where the app does not
/// look: `--session-id` of an existing one is refused by Claude.
#[test]
fn a_claude_conversation_the_app_saw_is_resumed_without_looking_for_it() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.356"));
    let conversations = FakeConversations::all(ConversationPresence::Missing);
    let plan_launch = with_conversations(&fixture, conversations.clone()).plan_launch;

    let launch = plan_launch
        .handle(PlanLaunchQuery {
            conversation_seen: true,
            ..configured_claude(LaunchMode::Resume)
        })
        .expect("planned");

    assert_eq!(launch.args[..2], ["--resume", SESSION_ID]);
    assert!(conversations.asked().is_empty());
}

#[test]
fn only_a_claude_resume_asks_for_its_conversation() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.356"));
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let conversations = FakeConversations::all(ConversationPresence::Missing);
    let plan_launch = with_conversations(&fixture, conversations.clone()).plan_launch;

    plan_launch
        .handle(configured_claude(LaunchMode::New))
        .expect("planned");
    let codex = plan_launch
        .handle(PlanLaunchQuery {
            mode: LaunchMode::Resume,
            ..query(ProviderKind::Codex, Some(SESSION_ID), None)
        })
        .expect("planned");

    assert!(conversations.asked().is_empty());
    assert_eq!(codex.args[2..], ["resume", SESSION_ID]);
}

/// The module on the fixture's locator, built with an activity hook.
fn hooked(fixture: &Fixture) -> ProviderHandlers {
    ProviderHandlers::build(ProviderPorts {
        hook: Some(hook()),
        ..ProviderPorts::with_defaults(fixture.locator.clone())
    })
}

fn hook() -> ActivityHook {
    ActivityHook::new(
        abs_path("/opt/tack-ide/tack-hook"),
        abs_path("/run/user/1000/tack-ide/hooks.sock"),
    )
    .expect("valid hook")
}

#[test]
fn with_an_activity_hook_claude_reports_its_hooks_to_the_app() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    let plan_launch = hooked(&fixture).plan_launch;

    let launch = plan_launch
        .handle(query(ProviderKind::Claude, Some(SESSION_ID), None))
        .expect("planned");

    assert_eq!(launch.args[..3], ["--session-id", SESSION_ID, "--settings"]);
    let settings: serde_json::Value = serde_json::from_str(&launch.args[3]).expect("JSON settings");
    let hook = &settings["hooks"]["Stop"][0]["hooks"][0];
    if cfg!(windows) {
        // Without a shell (Windows' default): the program, and the provider apart.
        assert_eq!(hook["command"], abs("/opt/tack-ide/tack-hook"));
        assert_eq!(hook["args"], serde_json::json!(["claude"]));
    } else {
        assert_eq!(hook["command"], "'/opt/tack-ide/tack-hook' claude");
    }
    assert_eq!(
        launch.env,
        [(
            "TACK_HOOK_SOCKET".to_owned(),
            abs("/run/user/1000/tack-ide/hooks.sock")
        )]
    );
}

#[test]
fn without_an_activity_hook_claude_gets_no_settings() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));

    let launch = fixture
        .handlers
        .plan_launch
        .handle(query(ProviderKind::Claude, Some(SESSION_ID), None))
        .expect("planned");

    assert!(!launch.args.iter().any(|arg| arg == "--settings"));
    assert!(launch.env.is_empty());
}

#[test]
fn with_an_activity_hook_codex_notifies_the_app_after_each_turn() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let plan_launch = hooked(&fixture).plan_launch;

    let launch = plan_launch
        .handle(query(ProviderKind::Codex, None, None))
        .expect("planned");

    // A TOML literal string: a Windows path's `\` as it is.
    let program = abs("/opt/tack-ide/tack-hook");
    assert_eq!(
        launch.args,
        ["-c", &format!("notify=['{program}','codex']")]
    );
    assert_eq!(
        launch.env,
        [(
            "TACK_HOOK_SOCKET".to_owned(),
            abs("/run/user/1000/tack-ide/hooks.sock")
        )]
    );
}

#[test]
fn claude_launch_options_go_after_its_own_arguments_and_extra_args_last() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    let options = LaunchOptions::Claude(ClaudeLaunchOptions {
        permission_mode: ClaudePermissionMode::Plan,
        model: Some("opus".to_owned()),
        effort: Some(ClaudeEffort::High),
        extra_args: vec!["--add-dir".to_owned(), "/tmp/x y".to_owned()],
    });

    for (mode, first) in [
        (LaunchMode::New, "--session-id"),
        (LaunchMode::Resume, "--resume"),
    ] {
        let launch = fixture
            .handlers
            .plan_launch
            .handle(PlanLaunchQuery {
                mode,
                options: Some(options.clone()),
                ..query(ProviderKind::Claude, Some(SESSION_ID), Some("Claude 1"))
            })
            .expect("planned");

        assert_eq!(
            launch.args,
            [
                first,
                SESSION_ID,
                "--name",
                "Claude 1",
                "--permission-mode",
                "plan",
                "--model",
                "opus",
                "--effort",
                "high",
                "--add-dir",
                "/tmp/x y",
            ]
        );
    }
}

#[test]
fn codex_launch_options_go_after_resume_and_before_its_session_id() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let options = LaunchOptions::Codex(CodexLaunchOptions {
        sandbox: Some(CodexSandbox::ReadOnly),
        model: Some("gpt-5".to_owned()),
        extra_args: vec!["--search".to_owned()],
        ..CodexLaunchOptions::default()
    });
    let plan = |mode, session_id: Option<&str>| {
        fixture
            .handlers
            .plan_launch
            .handle(PlanLaunchQuery {
                mode,
                options: Some(options.clone()),
                ..query(ProviderKind::Codex, session_id, None)
            })
            .expect("planned")
            .args
    };

    assert_eq!(
        plan(LaunchMode::New, None),
        ["-s", "read-only", "-m", "gpt-5", "--search"]
    );
    assert_eq!(
        plan(LaunchMode::Resume, Some(SESSION_ID)),
        [
            "resume",
            "-s",
            "read-only",
            "-m",
            "gpt-5",
            SESSION_ID,
            "--search"
        ]
    );
}

#[test]
fn launch_options_of_another_provider_are_refused() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));

    let result = fixture.handlers.plan_launch.handle(PlanLaunchQuery {
        options: Some(LaunchOptions::default_for(ProviderKind::Codex)),
        ..query(ProviderKind::Claude, Some(SESSION_ID), None)
    });

    assert_eq!(
        result,
        Err(ProviderError::LaunchOptionsOfAnotherProvider {
            provider: ProviderKind::Claude,
            options: ProviderKind::Codex,
        })
    );
}

/// Records what Claude's hook settings file is made to hold; fails when told to.
#[derive(Default)]
struct FakeSettingsFile {
    written: std::sync::Mutex<Vec<(PathBuf, String)>>,
    fails: bool,
}

impl providers::HookSettingsFile for FakeSettingsFile {
    fn write(&self, file: &std::path::Path, settings: &str) -> Result<(), ProviderError> {
        if self.fails {
            return Err(ProviderError::HookSettings(file.display().to_string()));
        }
        self.written
            .lock()
            .expect("lock")
            .push((file.to_path_buf(), settings.to_owned()));
        Ok(())
    }
}

/// `unix` or `windows`, whichever is an absolute path here.
fn absolute(unix: &str, windows: &str) -> PathBuf {
    PathBuf::from(if cfg!(windows) { windows } else { unix })
}

fn with_settings_file(
    fixture: &Fixture,
    settings: std::sync::Arc<FakeSettingsFile>,
) -> (ProviderHandlers, PathBuf) {
    let file = absolute(
        "/home/someone/.local/share/tack-ide/hooks/claude-7.json",
        r"C:\Users\ann\AppData\Roaming\tack-ide\hooks\claude-7.json",
    );
    let hook = ActivityHook::new(
        absolute("/opt/tack-ide/tack-hook", r"C:\Tack IDE\tack-hook.exe"),
        absolute("/run/h.sock", r"\\.\pipe\tack-ide-hooks"),
    )
    .expect("valid hook")
    .with_settings_file(file.clone())
    .expect("valid file");
    let handlers = ProviderHandlers::build(ProviderPorts {
        hook: Some(hook),
        hook_settings: settings,
        ..ProviderPorts::with_defaults(fixture.locator.clone())
    });
    (handlers, file)
}

fn query_in(kind: ProviderKind, session_id: Option<&str>) -> PlanLaunchQuery {
    PlanLaunchQuery {
        cwd: absolute("/home/someone/project", r"C:\work\project"),
        ..query(kind, session_id, None)
    }
}

#[test]
fn a_claude_launch_writes_the_hook_settings_to_their_file_and_names_it() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    let settings = std::sync::Arc::new(FakeSettingsFile::default());
    let (handlers, file) = with_settings_file(&fixture, settings.clone());

    let launch = handlers
        .plan_launch
        .handle(query_in(ProviderKind::Claude, Some(SESSION_ID)))
        .expect("planned");

    let file_text = file.display().to_string();
    assert_eq!(
        launch.args,
        ["--session-id", SESSION_ID, "--settings", &file_text]
    );
    let written = settings.written.lock().expect("lock").clone();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].0, file);
    let json: serde_json::Value = serde_json::from_str(&written[0].1).expect("JSON settings");
    assert!(json["hooks"]["PermissionRequest"].is_array(), "{json}");
}

#[test]
fn a_codex_launch_writes_no_settings_file() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));
    let settings = std::sync::Arc::new(FakeSettingsFile::default());
    let (handlers, _) = with_settings_file(&fixture, settings.clone());

    handlers
        .plan_launch
        .handle(query_in(ProviderKind::Codex, None))
        .expect("planned");

    assert!(settings.written.lock().expect("lock").is_empty());
}

#[test]
fn a_settings_file_that_cannot_be_written_fails_the_launch() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.346"));
    let settings = std::sync::Arc::new(FakeSettingsFile {
        fails: true,
        ..FakeSettingsFile::default()
    });
    let (handlers, file) = with_settings_file(&fixture, settings);

    let failed = handlers
        .plan_launch
        .handle(query_in(ProviderKind::Claude, Some(SESSION_ID)));

    assert_eq!(
        failed,
        Err(ProviderError::HookSettings(file.display().to_string()))
    );
}
