use super::*;
use crate::domain::model::activity_hook::{ActivityHook, HookRun};
use crate::domain::types::claude_hook::ClaudeHook;

const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";

fn claude(session_id: Option<&str>, name: Option<&str>) -> Result<PlannedLaunch, ProviderError> {
    new_session(
        ProviderKind::Claude,
        PathBuf::from("/usr/bin/claude"),
        PathBuf::from("/home/someone/project"),
        session_id,
        name,
        None,
    )
}

/// A hook Claude runs through a shell, whatever the platform.
fn hook() -> ActivityHook {
    ActivityHook::new(
        PathBuf::from("/opt/tack ide/tack-hook"),
        PathBuf::from("/run/user/1000/tack-ide/hooks.sock"),
    )
    .expect("valid hook")
    .run_as(HookRun::Shell)
}

/// `unix` or `windows`, whichever is an absolute path here.
fn absolute(unix: &str, windows: &str) -> PathBuf {
    PathBuf::from(if cfg!(windows) { windows } else { unix })
}

/// With a settings file, `--settings` names it: no JSON, no `"`, on the command line.
#[test]
fn a_hook_with_a_settings_file_names_it_after_settings() {
    let file = absolute(
        "/home/someone/.local/share/tack-ide/hooks/claude-7.json",
        r"C:\Users\ann\AppData\Roaming\tack-ide\hooks\claude-7.json",
    );
    let hook = ActivityHook::new(
        absolute("/opt/tack-hook", r"C:\Tack IDE\tack-hook.exe"),
        absolute("/run/h.sock", r"\\.\pipe\tack-ide-hooks"),
    )
    .expect("valid hook")
    .with_settings_file(file.clone())
    .expect("valid file");
    let cwd = absolute("/home/someone/project", r"C:\work\project");

    let new = new_session(
        ProviderKind::Claude,
        PathBuf::from("claude"),
        cwd.clone(),
        Some(SESSION_ID),
        None,
        Some(&hook),
    )
    .expect("planned");
    let resumed = resume_session(
        ProviderKind::Claude,
        PathBuf::from("claude"),
        cwd,
        SESSION_ID,
        None,
        Some(&hook),
    )
    .expect("planned");

    let file = file.display().to_string();
    assert_eq!(new.args, ["--session-id", SESSION_ID, "--settings", &file]);
    assert_eq!(resumed.args, ["--resume", SESSION_ID, "--settings", &file]);
    assert!(
        claude_hook_settings(&hook).contains("PermissionRequest"),
        "what goes in the file"
    );
}

#[test]
fn a_settings_file_must_be_an_absolute_path() {
    let hook = ActivityHook::new(
        absolute("/opt/tack-hook", r"C:\Tack IDE\tack-hook.exe"),
        absolute("/run/h.sock", r"\\.\pipe\tack-ide-hooks"),
    )
    .expect("valid hook");

    assert_eq!(
        hook.with_settings_file(PathBuf::from("hooks.json")),
        Err(ProviderError::InvalidHookPath("hooks.json".to_owned()))
    );
}

fn claude_with_hooks(name: Option<&str>) -> PlannedLaunch {
    new_session(
        ProviderKind::Claude,
        PathBuf::from("/usr/bin/claude"),
        PathBuf::from("/home/someone/project"),
        Some(SESSION_ID),
        name,
        Some(&hook()),
    )
    .expect("planned")
}

fn codex(session_id: Option<&str>, name: Option<&str>) -> Result<PlannedLaunch, ProviderError> {
    new_session(
        ProviderKind::Codex,
        PathBuf::from("/usr/bin/codex"),
        PathBuf::from("/home/someone/project"),
        session_id,
        name,
        None,
    )
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_runs_with_the_apps_session_id_and_the_name() {
    let launch = claude(Some(SESSION_ID), Some("Fix login")).expect("planned");

    assert_eq!(
        launch,
        PlannedLaunch {
            program: PathBuf::from("/usr/bin/claude"),
            args: vec![
                "--session-id".to_owned(),
                SESSION_ID.to_owned(),
                "--name".to_owned(),
                "Fix login".to_owned(),
            ],
            env: Vec::new(),
            cwd: PathBuf::from("/home/someone/project"),
        }
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_without_a_name_gets_only_the_session_id() {
    let launch = claude(Some(SESSION_ID), None).expect("planned");

    assert_eq!(launch.args, ["--session-id", SESSION_ID]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_blank_name_is_left_out_and_a_name_is_trimmed() {
    let blank = claude(Some(SESSION_ID), Some("   ")).expect("planned");
    assert_eq!(blank.args, ["--session-id", SESSION_ID]);

    let padded = claude(Some(SESSION_ID), Some("  my session ")).expect("planned");
    assert_eq!(
        padded.args,
        ["--session-id", SESSION_ID, "--name", "my session"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_session_id_is_written_in_canonical_form() {
    let launch = claude(Some("01890A5D-AC96-774B-BCCE-B302099A8057"), None).expect("planned");

    assert_eq!(launch.args, ["--session-id", SESSION_ID]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_needs_a_session_id() {
    assert_eq!(
        claude(None, Some("x")),
        Err(ProviderError::MissingSessionId(ProviderKind::Claude))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_rejects_a_session_id_that_is_not_a_uuid() {
    assert_eq!(
        claude(Some("not-a-uuid"), None),
        Err(ProviderError::InvalidSessionId("not-a-uuid".to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codex_runs_plain_and_ignores_the_name() {
    let launch = codex(None, Some("Fix login")).expect("planned");

    assert_eq!(launch.program, PathBuf::from("/usr/bin/codex"));
    assert!(launch.args.is_empty());
    assert!(launch.env.is_empty());
    assert_eq!(launch.cwd, PathBuf::from("/home/someone/project"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codex_does_not_take_a_session_id() {
    assert_eq!(
        codex(Some(SESSION_ID), None),
        Err(ProviderError::SessionIdNotSupported(ProviderKind::Codex))
    );
}

#[test]
fn rejects_a_relative_working_directory() {
    let result = new_session(
        ProviderKind::Codex,
        PathBuf::from("/usr/bin/codex"),
        PathBuf::from("project"),
        None,
        None,
        None,
    );

    assert_eq!(
        result,
        Err(ProviderError::RelativeWorkingDirectory(
            "project".to_owned()
        ))
    );
}

fn resume(
    kind: ProviderKind,
    session_id: &str,
    name: Option<&str>,
) -> Result<PlannedLaunch, ProviderError> {
    resume_session(
        kind,
        PathBuf::from(format!("/usr/bin/{}", kind.binary_name())),
        PathBuf::from("/home/someone/project"),
        session_id,
        name,
        None,
    )
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_resumes_its_session_by_id_with_the_name() {
    let launch = resume(ProviderKind::Claude, SESSION_ID, Some(" Fix login ")).expect("planned");

    assert_eq!(
        launch,
        PlannedLaunch {
            program: PathBuf::from("/usr/bin/claude"),
            args: vec![
                "--resume".to_owned(),
                SESSION_ID.to_owned(),
                "--name".to_owned(),
                "Fix login".to_owned(),
            ],
            env: Vec::new(),
            cwd: PathBuf::from("/home/someone/project"),
        }
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_resumes_without_a_name_and_rejects_an_id_that_is_not_a_uuid() {
    let launch = resume(ProviderKind::Claude, SESSION_ID, Some("  ")).expect("planned");
    assert_eq!(launch.args, ["--resume", SESSION_ID]);

    assert_eq!(
        resume(ProviderKind::Claude, "not-a-uuid", None),
        Err(ProviderError::InvalidSessionId("not-a-uuid".to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codex_resumes_with_its_subcommand_and_ignores_the_name() {
    let launch = resume(
        ProviderKind::Codex,
        " 0199a213-81c0-7800-8aa1-bbab2a035a53 ",
        Some("x"),
    )
    .expect("planned");

    assert_eq!(launch.program, PathBuf::from("/usr/bin/codex"));
    assert_eq!(
        launch.args,
        ["resume", "0199a213-81c0-7800-8aa1-bbab2a035a53"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codex_needs_an_id_to_resume() {
    assert_eq!(
        resume(ProviderKind::Codex, "  ", None),
        Err(ProviderError::MissingSessionId(ProviderKind::Codex))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn plan_picks_new_or_resume_and_resume_needs_an_id() {
    let plan = |mode, session_id| {
        plan(
            mode,
            ProviderKind::Claude,
            PathBuf::from("/usr/bin/claude"),
            PathBuf::from("/home/someone/project"),
            session_id,
            None,
            None,
        )
    };

    assert_eq!(
        plan(LaunchMode::New, Some(SESSION_ID)).expect("new").args,
        ["--session-id", SESSION_ID]
    );
    assert_eq!(
        plan(LaunchMode::Resume, Some(SESSION_ID))
            .expect("resume")
            .args,
        ["--resume", SESSION_ID]
    );
    assert_eq!(
        plan(LaunchMode::Resume, None),
        Err(ProviderError::MissingSessionId(ProviderKind::Claude))
    );
}

#[test]
fn resuming_rejects_a_relative_working_directory() {
    let result = resume_session(
        ProviderKind::Codex,
        PathBuf::from("/usr/bin/codex"),
        PathBuf::from("project"),
        "id",
        None,
        None,
    );

    assert_eq!(
        result,
        Err(ProviderError::RelativeWorkingDirectory(
            "project".to_owned()
        ))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_with_hooks_gets_the_hook_settings_after_its_other_arguments() {
    let launch = claude_with_hooks(Some("Fix login"));

    assert_eq!(
        launch.args[..5],
        [
            "--session-id",
            SESSION_ID,
            "--name",
            "Fix login",
            "--settings"
        ]
    );
    assert_eq!(launch.args.len(), 6);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_hook_settings_run_the_hook_program_on_every_subscribed_event() {
    let launch = claude_with_hooks(None);
    let settings: Value =
        serde_json::from_str(launch.args.last().expect("settings")).expect("JSON settings");

    let hooks = settings["hooks"].as_object().expect("hooks object");
    let mut events: Vec<&str> = hooks.keys().map(String::as_str).collect();
    events.sort_unstable();
    let mut expected = ClaudeHook::SUBSCRIBED_EVENTS;
    expected.sort_unstable();
    assert_eq!(events, expected);
    for (event, groups) in hooks
        .iter()
        .filter(|(event, _)| *event != "PermissionRequest")
    {
        assert_eq!(
            groups,
            &serde_json::json!([{
                "hooks": [{
                    "type": "command",
                    "command": "'/opt/tack ide/tack-hook' claude",
                    "timeout": HOOK_TIMEOUT_SECS,
                }]
            }]),
            "{event}"
        );
    }
    assert_eq!(settings.as_object().map(Map::len), Some(1), "only hooks");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_permission_request_hook_matches_every_tool_and_may_wait_for_the_user() {
    let launch = claude_with_hooks(None);
    let settings: Value =
        serde_json::from_str(launch.args.last().expect("settings")).expect("JSON settings");

    assert_eq!(
        settings["hooks"]["PermissionRequest"],
        serde_json::json!([{
            "matcher": "*",
            "hooks": [{
                "type": "command",
                "command": "'/opt/tack ide/tack-hook' claude",
                "timeout": DECISION_HOOK_TIMEOUT_SECS,
            }]
        }])
    );
    // Outlasts the hook's own wait for a decision (1 h).
    const { assert!(DECISION_HOOK_TIMEOUT_SECS > ClaudePermissionRequest::DECISION_WAIT.as_secs()) };
}

#[test]
fn without_a_shell_the_hook_settings_give_the_program_and_its_provider_apart() {
    let program = absolute(
        "/opt/tack ide/tack-hook",
        r"C:\Program Files\Tack IDE\tack-hook.exe",
    );
    let hook = ActivityHook::new(
        program.clone(),
        absolute(
            "/run/user/1000/tack-ide/hooks.sock",
            r"\\.\pipe\tack-ide-hooks-0123",
        ),
    )
    .expect("valid hook")
    .run_as(HookRun::Exec);
    let launch = new_session(
        ProviderKind::Claude,
        absolute("/usr/bin/claude", r"C:\tools\claude.exe"),
        absolute("/home/someone/project", r"C:\work\project"),
        Some(SESSION_ID),
        None,
        Some(&hook),
    )
    .expect("planned");
    let settings: Value =
        serde_json::from_str(launch.args.last().expect("settings")).expect("JSON settings");

    let command = |timeout: u64| {
        serde_json::json!({
            "type": "command",
            "command": program.to_str().expect("utf-8"),
            "args": ["claude"],
            "timeout": timeout,
        })
    };
    for (event, groups) in settings["hooks"].as_object().expect("hooks object") {
        let expected = if event == "PermissionRequest" {
            serde_json::json!([{ "matcher": "*", "hooks": [command(DECISION_HOOK_TIMEOUT_SECS)] }])
        } else {
            serde_json::json!([{ "hooks": [command(HOOK_TIMEOUT_SECS)] }])
        };
        assert_eq!(groups, &expected, "{event}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn claude_with_hooks_gets_the_hook_socket_in_its_environment() {
    let launch = claude_with_hooks(None);

    assert_eq!(
        launch.env,
        [(
            "TACK_HOOK_SOCKET".to_owned(),
            "/run/user/1000/tack-ide/hooks.sock".to_owned()
        )]
    );
}

fn codex_with_hooks(program: &str) -> PlannedLaunch {
    let hook = ActivityHook::new(
        PathBuf::from(program),
        absolute(
            "/run/user/1000/tack-ide/hooks.sock",
            r"\\.\pipe\tack-ide-hooks",
        ),
    )
    .expect("valid hook");
    new_session(
        ProviderKind::Codex,
        PathBuf::from("/usr/bin/codex"),
        absolute("/home/someone/project", r"C:\work\project"),
        None,
        None,
        Some(&hook),
    )
    .expect("planned")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codex_with_hooks_notifies_the_hook_program_with_its_provider() {
    let launch = codex_with_hooks("/opt/tack ide/tack-hook");

    assert_eq!(
        launch.args,
        ["-c", "notify=['/opt/tack ide/tack-hook','codex']"]
    );
    assert_eq!(
        launch.env,
        [(
            "TACK_HOOK_SOCKET".to_owned(),
            "/run/user/1000/tack-ide/hooks.sock".to_owned()
        )]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_notify_program_is_a_valid_toml_string_whatever_its_path() {
    let literal = codex_with_hooks(r#"/home/o"neil/a\b/tack-hook"#);
    let basic = codex_with_hooks(r"/home/o'neil/a\b/tack-hook");

    assert_eq!(
        literal.args[1],
        r#"notify=['/home/o"neil/a\b/tack-hook','codex']"#
    );
    assert_eq!(
        basic.args[1],
        r#"notify=["/home/o'neil/a\\b/tack-hook",'codex']"#
    );
}

/// npm's `codex.cmd` runs through `cmd.exe`: the override holds no `"` nor space for it.
#[test]
fn a_windows_hook_programs_notify_keeps_its_backslashes_without_a_double_quote() {
    let program = absolute(
        "/opt/tack/tack-hook",
        r"C:\Users\ann\AppData\Local\Tack IDE\tack-hook.exe",
    );
    let launch = codex_with_hooks(program.to_str().expect("UTF-8"));

    assert_eq!(
        launch.args[1],
        format!("notify=['{}','codex']", program.display())
    );
    assert!(!launch.args[1].contains('"'));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn control_characters_in_the_notify_program_are_escaped() {
    let launch = codex_with_hooks("/opt/a\tb/tack-hook");

    assert_eq!(
        launch.args[1],
        r#"notify=["/opt/a\u0009b/tack-hook",'codex']"#
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_resumed_session_reports_its_activity_too() {
    let hook = hook();
    let resume = |kind, session_id| {
        resume_session(
            kind,
            PathBuf::from(format!("/usr/bin/{}", ProviderKind::binary_name(kind))),
            PathBuf::from("/home/someone/project"),
            session_id,
            None,
            Some(&hook),
        )
        .expect("planned")
    };

    let claude = resume(ProviderKind::Claude, SESSION_ID);
    assert_eq!(claude.args[..3], ["--resume", SESSION_ID, "--settings"]);
    assert_eq!(claude.env, [hook.env()]);

    let codex = resume(ProviderKind::Codex, "0199a213-81c0-7800-8aa1-bbab2a035a53");
    assert_eq!(
        codex.args,
        [
            "-c",
            "notify=['/opt/tack ide/tack-hook','codex']",
            "resume",
            "0199a213-81c0-7800-8aa1-bbab2a035a53"
        ]
    );
    assert_eq!(codex.env, [hook.env()]);
}
