use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use providers::{LaunchMode, PlanLaunchQuery, ProviderError, ProviderKind};
use serde_json::json;
use test_support::{TIMEOUT, eventually};

use crate::support::{BinDir, VERSION_TIMEOUT, handlers_on, list, process_is_gone};

const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn lists_claude_and_codex_found_on_path_with_their_versions() {
    let bin = BinDir::new();
    let claude = bin.link("claude", "claude_version.sh");
    let codex = bin.link("codex", "codex_version.sh");

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(
        providers,
        vec![
            json!({
                "kind": "claude",
                "status": {
                    "state": "available",
                    "binaryPath": claude.display().to_string(),
                    "version": "2.1.346 (Claude Code)",
                },
                "cliCompatibility": { "state": "tested", "testedRange": "2.1.x" },
            }),
            json!({
                "kind": "codex",
                "status": {
                    "state": "available",
                    "binaryPath": codex.display().to_string(),
                    "version": "codex-cli 0.169.0",
                },
                "cliCompatibility": { "state": "tested", "testedRange": "0.169.x" },
            }),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_provider_missing_from_path_is_not_installed() {
    let bin = BinDir::new();
    bin.link("claude", "claude_version.sh");

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(providers[0]["status"]["state"], json!("available"));
    assert_eq!(
        providers[1],
        json!({
            "kind": "codex",
            "status": { "state": "notInstalled" },
            "cliCompatibility": { "state": "unknown", "testedRange": "0.169.x" },
        })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_that_is_not_executable_is_not_a_provider() {
    let bin = BinDir::new();
    bin.plain_file("codex");

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(providers[1]["status"], json!({ "state": "notInstalled" }));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_first_match_on_path_wins() {
    let first = BinDir::new();
    let second = BinDir::new();
    let claude = first.link("claude", "claude_version.sh");
    second.link("claude", "fails.sh");

    let providers = list(&handlers_on(&[&first, &second]));

    assert_eq!(providers[0]["status"]["state"], json!("available"));
    assert_eq!(
        providers[0]["status"]["binaryPath"],
        json!(claude.display().to_string())
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_hanging_version_times_out_as_unresponsive_and_its_processes_are_killed() {
    let bin = BinDir::new();
    let claude = bin.link("claude", "hangs.sh");
    let started = Instant::now();

    let providers = list(&handlers_on(&[&bin]));

    // Far below the fake's 30 s hang, and loose enough for a loaded machine.
    assert!(
        started.elapsed() < VERSION_TIMEOUT + TIMEOUT,
        "took {:?}",
        started.elapsed()
    );
    assert_eq!(
        providers[0],
        json!({
            "kind": "claude",
            "status": { "state": "unresponsive", "binaryPath": claude.display().to_string() },
            "cliCompatibility": { "state": "unknown", "testedRange": "2.1.x" },
        })
    );
    let pid: u32 = fs::read_to_string(bin.path().join("sleep.pid"))
        .expect("the fake wrote its child's pid")
        .trim()
        .parse()
        .expect("pid");
    assert!(
        eventually(TIMEOUT, || process_is_gone(pid)),
        "the `--version` child {pid} is still running"
    );
}

#[test]
fn a_failing_version_is_unresponsive() {
    let bin = BinDir::new();
    let codex = bin.link("codex", "fails.sh");

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(
        providers[1],
        json!({
            "kind": "codex",
            "status": { "state": "unresponsive", "binaryPath": codex.display().to_string() },
            "cliCompatibility": { "state": "unknown", "testedRange": "0.169.x" },
        })
    );
}

#[test]
fn a_version_that_prints_nothing_is_unresponsive() {
    let bin = BinDir::new();
    bin.link("codex", "silent.sh");

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(providers[1]["status"]["state"], json!("unresponsive"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn plans_a_launch_with_the_binary_found_on_path() {
    let bin = BinDir::new();
    let claude = bin.link("claude", "claude_version.sh");

    let launch = handlers_on(&[&bin])
        .plan_launch
        .handle(PlanLaunchQuery {
            mode: LaunchMode::New,
            kind: ProviderKind::Claude,
            cwd: PathBuf::from("/home/someone/project"),
            provider_session_id: Some(SESSION_ID.to_owned()),
            name: None,
            options: None,
        })
        .expect("planned");

    assert_eq!(launch.program, claude);
    assert_eq!(launch.args, ["--session-id", SESSION_ID]);
}

#[test]
fn cannot_plan_a_launch_for_a_provider_missing_from_path() {
    let bin = BinDir::new();

    let result = handlers_on(&[&bin]).plan_launch.handle(PlanLaunchQuery {
        mode: LaunchMode::New,
        kind: ProviderKind::Codex,
        cwd: PathBuf::from("/home/someone/project"),
        provider_session_id: None,
        name: None,
        options: None,
    });

    assert_eq!(
        result,
        Err(ProviderError::NotInstalled(ProviderKind::Codex))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_version_probe_runs_with_the_search_path_as_its_path() {
    let bin = BinDir::new();
    bin.link("claude", "prints_path.sh");
    let search_path = bin.path().display().to_string();

    let providers = list(&handlers_on(&[&bin]));

    assert_eq!(
        providers[0]["status"]["version"],
        json!(format!("path={search_path}"))
    );
}

/// An environment whose `PATH` the test changes, as the login shell's resolves after startup.
struct ChangingEnvironment(std::sync::Mutex<Vec<(String, String)>>);

impl shared::ProcessEnvironment for ChangingEnvironment {
    fn variables(&self) -> std::sync::Arc<[(String, String)]> {
        self.0.lock().expect("lock").clone().into()
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_search_path_is_the_environments_path_at_each_lookup() {
    let bin = BinDir::new();
    bin.link("claude", "claude_version.sh");
    let environment = std::sync::Arc::new(ChangingEnvironment(std::sync::Mutex::new(vec![(
        "PATH".to_owned(),
        "/nonexistent".to_owned(),
    )])));
    // Production wiring: the environment is the only search path it is given.
    let handlers = providers::wiring::ProviderHandlers::new(environment.clone(), None, None);
    assert_eq!(list(&handlers)[0]["status"]["state"], json!("notInstalled"));

    *environment.0.lock().expect("lock") =
        vec![("PATH".to_owned(), bin.path().display().to_string())];

    assert_eq!(list(&handlers)[0]["status"]["state"], json!("available"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_production_module_plans_with_the_hook_it_is_given() {
    let bin = BinDir::new();
    bin.link("claude", "claude_version.sh");
    let hook = providers::ActivityHook::new(
        PathBuf::from("/opt/tack-ide/tack-hook"),
        PathBuf::from("/run/user/1000/tack-ide/hooks.sock"),
    )
    .expect("valid hook");

    let handlers = providers::wiring::ProviderHandlers::new(
        crate::support::path_environment(&[&bin]),
        None,
        Some(hook),
    );
    let launch = handlers
        .plan_launch
        .handle(PlanLaunchQuery {
            mode: LaunchMode::New,
            kind: ProviderKind::Claude,
            cwd: PathBuf::from("/home/someone/project"),
            provider_session_id: Some(SESSION_ID.to_owned()),
            name: None,
            options: None,
        })
        .expect("planned");

    assert!(
        launch.args.iter().any(|arg| arg == "--settings"),
        "{launch:?}"
    );
}
